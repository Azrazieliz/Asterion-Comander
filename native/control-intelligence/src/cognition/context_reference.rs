//! Original CANARD-trained contextual term recovery. The learned score ranks
//! exact terms from prior dialogue, not external facts or verified rewrites.
use serde_json::{json,Value};use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},sync::{OnceLock,atomic::{AtomicBool,Ordering}}};
const DIM:usize=65536;
const WEIGHTS:&[u8]=include_bytes!("../../assets/language/original-context-reference-weights.f32");
const FREQUENCY:&str=include_str!("../../assets/language/original-context-reference-frequency.json");
const ASSESSMENT:&str=include_str!("../../assets/language/original-context-reference-assessment.json");
struct Model{weights:Vec<f32>,frequency:BTreeMap<String,u64>,fit_count:u64,threshold:f32,assessment:Value}
static LOADED:OnceLock<Result<Model,String>>=OnceLock::new();
const ORDINARY_WEIGHTS:&[u8]=include_bytes!("../../assets/language/original-ordinary-reference-weights.f32");
const ORDINARY_FREQUENCY:&str=include_str!("../../assets/language/original-ordinary-reference-frequency.json");
const ORDINARY_ASSESSMENT:&str=include_str!("../../assets/language/original-ordinary-reference-assessment.json");
static ORDINARY_LOADED:OnceLock<Result<Model,String>>=OnceLock::new();
fn sha(v:&[u8])->String{format!("{:x}",Sha256::digest(v))}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native contextual antecedent retrieval".into())}else{Ok(())}}
fn load_profile(memory:u64,ordinary:bool)->Result<&'static Model,String>{
 let (packed,frequency_source,assessment_source,slot)=if ordinary{(ORDINARY_WEIGHTS,ORDINARY_FREQUENCY,ORDINARY_ASSESSMENT,&ORDINARY_LOADED)}else{(WEIGHTS,FREQUENCY,ASSESSMENT,&LOADED)};
 let need=(packed.len()as u64).saturating_mul(2).saturating_add((frequency_source.len()as u64).saturating_mul(8)).saturating_add(1<<20);
 if memory<need{return Err(format!("E_RESOURCE: native contextual reference source model requires {need} bytes"));}
 slot.get_or_init(||{
  let a:Value=serde_json::from_str(assessment_source).map_err(|e|e.to_string())?;
  if a["schema"]!="asterion.control.owned-conversation-context-reference/1"||a["weightsSha256"]!=sha(packed)||a["fitFrequencySha256"]!=sha(frequency_source.as_bytes())||a["dimensions"]!=DIM||packed.len()!=DIM*4||a["externalModel"]!=false||
    a["heldOpenedAfterSelectionFrozen"]!=true||a["heldParametersUpdated"]!=false||a["qualifiedSourceContextTermRecovery"]!=true||(ordinary&&a["ordinaryConversationProfile"]!=true){return Err("E_INTEGRITY: original conversation reference qualification and source pins".into());}
  let weights=packed.chunks_exact(4).map(|p|f32::from_le_bytes(p.try_into().unwrap())).collect::<Vec<_>>();if weights.iter().any(|v|!v.is_finite()){return Err("E_INTEGRITY: nonfinite context reference coefficients".into());}
  let frequency:BTreeMap<String,u64>=serde_json::from_str(frequency_source).map_err(|e|e.to_string())?;
  let fit_count=a["fitQuestions"].as_u64().filter(|x|*x>0).ok_or("E_INTEGRITY: original reference fit questions")?;
  let threshold=a["threshold"].as_f64().filter(|x|x.is_finite()).ok_or("E_INTEGRITY: context retrieval threshold")?as f32;
  Ok(Model{weights,frequency,fit_count,threshold,assessment:a})
 }).as_ref().map_err(Clone::clone)
}
fn model(memory:u64)->Result<&'static Model,String>{load_profile(memory,false)}
fn profile(history:&[String],memory:u64)->Result<&'static Model,String>{load_profile(memory,history.get(0).is_some_and(|s|s.trim().is_empty())&&history.get(1).is_some_and(|s|s.trim().is_empty()))}
#[derive(Clone,Debug)]
pub(super) struct Token{pub(super) term:String,pub(super) raw:String}
pub(super) fn tokens(text:&str)->Vec<Token>{
 let chars=text.char_indices().collect::<Vec<_>>();let mut at=0;let mut result=vec![];
 while at<chars.len(){
  if !chars[at].1.is_ascii_alphanumeric(){at+=1;continue;}
  let start=chars[at].0;at+=1;
  while at<chars.len(){
   if chars[at].1.is_ascii_alphanumeric(){at+=1;continue;}
   if matches!(chars[at].1,'\''|'’'|'-')&&chars.get(at+1).is_some_and(|(_,ch)|ch.is_ascii_alphanumeric()){at+=2;continue;}
   break;
  }
  let end=chars.get(at).map_or(text.len(),|r|r.0);let raw=&text[start..end];let mut term=raw.to_ascii_lowercase().replace('’',"'");
  if term.ends_with("'s"){term.truncate(term.len()-2);}
  if !term.is_empty(){result.push(Token{term,raw:raw.to_owned()});}
 }result
}
pub(super) fn ix(feature:&str)->usize{let mut h=2166136261u32;for b in feature.bytes(){h=(h^(b as u32)).wrapping_mul(16777619);}h as usize%DIM}
pub(super) fn bucket(value:f64,edges:&[f64])->usize{edges.iter().filter(|&&e|value>=e).count()}
pub(super) fn role(i:usize)->&'static str{match i{0=>"title",1=>"section",_ if i%2==0=>"previousQuestion",_=>"previousAnswer"}}
pub(super) fn flag(b:bool)->&'static str{if b{"true"}else{"false"}}
#[derive(Debug)]
pub struct Candidate{pub term:String,pub score:f32,pub occurrences:Vec<Value>}
pub fn rank(history:&[String],question:&str,memory:u64,c:&AtomicBool)->Result<Vec<Candidate>,String>{
 let m=profile(history,memory)?;check(c)?;
 let extent=history.iter().map(|x|x.len()as u64).sum::<u64>().saturating_add(question.len()as u64);
 if extent.saturating_mul(32).saturating_add(2<<20)>memory{return Err("E_RESOURCE: exact native contextual history exceeds current physical grant".into());}
 let q=tokens(question);let qset=q.iter().map(|t|t.term.as_str()).collect::<BTreeSet<_>>();
 let steps=history.iter().map(|t|tokens(t)).collect::<Vec<_>>();
 let mut words=BTreeMap::<String,Vec<(usize,usize,String)>>::new();let mut overlap=vec![];
 for(i,turn)in steps.iter().enumerate(){check(c)?;let names=turn.iter().map(|t|t.term.as_str()).collect::<BTreeSet<_>>();overlap.push(names.intersection(&qset).count()as f64/qset.len().max(1)as f64);
  for(j,t)in turn.iter().enumerate(){if !qset.contains(t.term.as_str()){words.entry(t.term.clone()).or_default().push((i,j,t.raw.clone()));}}
 }
 let mut output=vec![];
 for(term,occ)in words{check(c)?;let mut fs=BTreeMap::<usize,f32>::new();let mut add=|feature:String|{*fs.entry(ix(&feature)).or_default()+=1.0;};
  add("bias".into());add(format!("term:{term}"));add(format!("termPrefix:{}",&term[..term.len().min(3)]));add(format!("termSuffix:{}",&term[term.len().saturating_sub(3)..]));
  add(format!("length:{}",bucket(term.len()as f64,&[2.,4.,6.,9.,13.])));add(format!("digit:{}",flag(term.bytes().all(|b|b.is_ascii_digit()))));
  add(format!("containsDigit:{}",flag(term.bytes().any(|b|b.is_ascii_digit()))));
  let turns=occ.iter().map(|(i,_,_)|*i).collect::<BTreeSet<_>>();let first=*turns.first().unwrap();let last=*turns.last().unwrap();let distance=steps.len()-1-last;
  let roles=turns.iter().map(|&i|role(i)).collect::<BTreeSet<_>>();
  add(format!("firstRole:{}",role(first)));add(format!("lastRole:{}",role(last)));add(format!("count:{}",bucket(occ.len()as f64,&[2.,3.,5.,8.])));
  add(format!("turnCount:{}",bucket(turns.len()as f64,&[2.,3.,5.])));add(format!("distance:{}",bucket(distance as f64,&[1.,2.,4.,8.,12.,20.])));
  add(format!("capital:{}",flag(occ.iter().any(|(_,_,raw)|raw.chars().next().is_some_and(|ch|ch.is_ascii_uppercase())))));
  add(format!("allCapital:{}",flag(occ.iter().any(|(_,_,raw)|raw.chars().count()>1&&raw.chars().any(|ch|ch.is_ascii_uppercase())&&!raw.chars().any(|ch|ch.is_ascii_lowercase())))));
  let frequency=m.frequency.get(&term).copied().unwrap_or(0)as f64/m.fit_count as f64;
  add(format!("normalizedFrequency:{}",bucket(frequency,&[0.0001,0.001,0.005,0.02,0.1,0.4])));
  add(format!("questionLength:{}",bucket(q.len()as f64,&[4.,7.,10.,15.])));add(format!("historyLength:{}",bucket(steps.len()as f64,&[3.,6.,10.,16.])));
  let maximum=turns.iter().map(|&i|overlap[i]).fold(0.,f64::max);add(format!("maxOverlap:{}",bucket(maximum,&[0.1,0.25,0.5,0.75])));add(format!("lastOverlap:{}",bucket(overlap[last],&[0.1,0.25,0.5,0.75])));
  for r in roles{add(format!("role:{r}"));add(format!("termRole:{r}:{term}"));}
  for token in &qset{add(format!("question:{token}"));add(format!("questionLastRole:{token}:{}",role(last)));add(format!("questionTerm:{token}:{term}"));add(format!("questionRecency:{token}:{}",bucket(distance as f64,&[1.,2.,4.,8.,12.,20.])));}
  for(i,j,_)in &occ{let turn=&steps[*i];add(format!("position:{}",bucket(*j as f64/turn.len().max(1)as f64,&[0.25,0.5,0.75])));
   if *j>0{add(format!("near:-1:{}:{}",turn[*j-1].term,role(*i)));}if *j+1<turn.len(){add(format!("near:1:{}:{}",turn[*j+1].term,role(*i)));}
  }
  let score=fs.iter().map(|(&idx,&value)|m.weights[idx]*value).sum::<f32>();
  let occurrences=occ.into_iter().map(|(i,j,raw)|json!({"historyIndex":i,"tokenIndex":j,"exactSurface":raw,"sourceRole":role(i)})).collect();
  output.push(Candidate{term,score,occurrences});
 }
 output.sort_by(|a,b|b.score.total_cmp(&a.score).then(a.term.cmp(&b.term)));Ok(output)
}
pub fn threshold(memory:u64)->Result<f32,String>{Ok(model(memory)?.threshold)}
pub fn threshold_for(history:&[String],memory:u64)->Result<f32,String>{Ok(profile(history,memory)?.threshold)}
pub fn execute_cancelable(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let history:Vec<String>=serde_json::from_value(q["history"].clone()).map_err(|_|"E_TYPE: exact contextual history text")?;
 if history.len()<2{return Err("E_TYPE: contextual history requires two optional title slots and exact prior utterances".into());}
 let question=q["question"].as_str().filter(|s|!s.trim().is_empty()).ok_or("E_TYPE: original context-dependent question")?;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let m=profile(&history,memory)?;let candidates=rank(&history,question,memory,c)?;
 let admitted=candidates.iter().filter(|x|x.score>=m.threshold).map(|row|json!({"term":row.term,"score":row.score,"occurrences":row.occurrences})).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.learned-contextual-reference-hypotheses/1","state":"ranked","allCandidateTermCount":candidates.len(),"candidateAntecedentTerms":admitted,"threshold":m.threshold,"modelSha256":m.assessment["weightsSha256"],"originalSource":m.assessment["originalSource"],"heldMetrics":m.assessment["heldMetrics"],"ordinaryConversationProfile":m.assessment["ordinaryConversationProfile"]==true,"originalSourceTermsOnly":true,"externalModel":false,"exactQuestionRewriteEstablished":false,"generalComprehensionQualified":false,"sourceTruthEstablished":false}))
}
