//! Original-corpus lexical segmentation for languages whose written tokens
//! are not separated by whitespace. Learns a sparse lexicon and transition
//! frequencies from independently annotated source sentences. Decoding uses
//! dynamic search over exact original UTF-8 spans; unknown spans remain
//! explicit and never fabricate characters or semantic identity.
use super::{Corpus,Result};use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
const SCHEMA:&str="asterion.control.source-spelling-segmentation/1";
const MAX_FORMS:usize=48000;const MAX_LENGTH:usize=24;
fn letter(c:char)->bool{c.is_alphabetic()||c.is_numeric()||c=='_'}
fn script(c:char)->&'static str{match c as u32{0x3040..=0x309f=>"hiragana",0x30a0..=0x30ff|0x31f0..=0x31ff|0xff66..=0xff9f=>"katakana",0x3400..=0x4dbf|0x4e00..=0x9fff|0x20000..=0x323af=>"han",0xac00..=0xd7af|0x1100..=0x11ff=>"hangul",0x0e00..=0x0e7f=>"thai",0x0e80..=0x0eff=>"lao",0x1780..=0x17ff=>"khmer",0x1000..=0x109f=>"myanmar",_ if c.is_numeric()=>"number",_ if c.is_alphabetic()=>"other",_=>"punct"}}
fn shape(f:&str)->String{let mut out=Vec::new();for c in f.chars(){let s=script(c);if out.last()!=Some(&s){out.push(s);}}out.join("/")}
fn aligned(text:&str,forms:&[&str])->Option<Vec<(usize,usize)>>{let mut pos=0;let mut out=vec![];for form in forms{while let Some(c)=text.get(pos..)?.chars().next(){if !c.is_whitespace(){break;}pos+=c.len_utf8();}let end=pos.checked_add(form.len())?;if text.get(pos..end)?!=*form{return None;}out.push((pos,end));pos=end;}if !text.get(pos..)?.trim().is_empty(){return None;}Some(out)}
pub fn acquire(corpus:&Corpus)->Result<Option<Value>>{
 let mut aligned_sentences=0usize;let mut adjacent=0usize;let mut joined=0usize;let mut forms=BTreeMap::<String,u64>::new();let mut scripts=BTreeMap::<String,u64>::new();let mut transitions=BTreeMap::<String,u64>::new();let mut shape_lengths=BTreeMap::<String,BTreeMap<usize,u64>>::new();let mut boundary_counts=BTreeMap::<String,[u64;2]>::new();
 for sentence in &corpus.sentences{
  let words=sentence.words.iter().map(|w|w.form.as_str()).collect::<Vec<_>>();let Some(spans)=aligned(&sentence.text,&words)else{continue;};aligned_sentences+=1;
  for i in 1..words.len(){if words[i-1].chars().last().is_some_and(letter)&&words[i].chars().next().is_some_and(letter){adjacent+=1;if spans[i-1].1==spans[i].0{joined+=1;for c in words[i-1].chars().chain(words[i].chars()){*scripts.entry(script(c).into()).or_default()+=1;}}}}
  // Learn the observed raw-character context of every joined letter boundary,
  // including internal non-boundaries, using exact source token spans.
  let ends=spans.iter().map(|(_,b)|*b).collect::<BTreeSet<_>>();let cs=sentence.text.char_indices().collect::<Vec<_>>();
  for i in 1..cs.len(){if !letter(cs[i-1].1)||!letter(cs[i].1){continue;}let is_boundary=usize::from(ends.contains(&cs[i].0));for k in boundary_features(&cs,i){boundary_counts.entry(k).or_default()[is_boundary]+=1;}}
  let mut previous="^".to_owned();for word in words{if word.chars().count()>MAX_LENGTH{continue;}let profile=shape(word);*forms.entry(word.into()).or_default()+=1;*transitions.entry(format!("{previous}>{profile}")).or_default()+=1;*shape_lengths.entry(profile.clone()).or_default().entry(word.chars().count()).or_default()+=1;previous=profile;}
  *transitions.entry(format!("{previous}>$")).or_default()+=1;
 }
 if aligned_sentences<32||adjacent<100||joined*100<adjacent*55{return Ok(None);}
 let mut words=forms.into_iter().collect::<Vec<_>>();words.sort_by(|a,b|b.1.cmp(&a.1).then(a.0.cmp(&b.0)));let omitted=words.len().saturating_sub(MAX_FORMS);words.truncate(MAX_FORMS);let forms=words.into_iter().collect::<BTreeMap<_,_>>();let total=forms.values().sum::<u64>();
 let active=scripts.iter().filter(|(name,n)|name.as_str()!="number"&&name.as_str()!="punct"&&**n*100>=scripts.values().sum::<u64>().saturating_mul(2)).map(|(name,_)|name.clone()).collect::<BTreeSet<_>>();
 if active.is_empty(){return Ok(None);}
 Ok(Some(json!({"schema":SCHEMA,"alignedSentences":aligned_sentences,"adjacentLetterBoundaries":adjacent,"joinedLetterBoundaries":joined,"sourceScripts":active,"forms":forms,"formTokens":total,"shapeTransitions":transitions,"shapeLengths":shape_lengths,"boundaryCounts":boundary_counts,"omittedLowFrequencyForms":omitted,"maximumTokenLength":MAX_LENGTH,"externalModel":false})))
}
#[derive(Clone,Debug)]pub struct SegmentedSpan{pub start:usize,pub end:usize,pub known:bool}
#[derive(Clone)]struct Path{score:f64,last:String,spans:Vec<SegmentedSpan>}
fn count(v:&Value,key:&str)->f64{v[key].as_u64().unwrap_or(0)as f64}
fn transition(profile:&Value,prior:&str,next:&str)->f64{let n=count(&profile["shapeTransitions"],&format!("{prior}>{next}"));(n+1.).ln()*0.13}
fn boundary_features(chars:&[(usize,char)],i:usize)->Vec<String>{
 let a=chars[i-1].1;let b=chars[i].1;let before=chars.get(i.wrapping_sub(2)).map(|p|p.1).unwrap_or('^');let after=chars.get(i+1).map(|p|p.1).unwrap_or('$');
 vec![format!("c:{a}>{b}"),format!("l:{a}"),format!("r:{b}"),format!("s:{}>{}",script(a),script(b)),format!("lc:{before}{a}>{b}"),format!("rc:{a}>{b}{after}")]
}
fn boundary_log(profile:&Value,chars:&[(usize,char)],i:usize,split:bool)->f64{
 if i==0||i>=chars.len()||!letter(chars[i-1].1)||!letter(chars[i].1){return 0.;}
 let mut sum=0.;let mut weight=0.;for (rank,k) in boundary_features(chars,i).iter().enumerate(){let row=&profile["boundaryCounts"][k];let no=row[0].as_u64().unwrap_or(0)as f64;let yes=row[1].as_u64().unwrap_or(0)as f64;let n=no+yes;if n<2.{continue;}let w=(n/(n+5.))*[2.5,0.7,0.7,1.,2.,2.][rank];let p=(if split{yes}else{no})+0.8;sum+=w*(p/(n+1.6)).ln();weight+=w;}
 if weight>0.{sum/weight}else{(0.5f64).ln()}
}
fn unknown_end(chars:&[(usize,char)],i:usize,j:usize)->bool{j==i+1||(j-i<=MAX_LENGTH&&chars[i..j].iter().all(|(_,c)|script(*c)==script(chars[i].1)))}
/// Top bounded search jointly scores source lexical segmentation and source
/// script-shape transitions. All spans cover the original text exactly;
/// whitespace is omitted and unknown word spans are marked explicitly.
pub fn segment(profile:&Value,text:&str,width:usize)->Result<Vec<Vec<SegmentedSpan>>>{segment_with_grant(profile,text,width,128<<20,&AtomicBool::new(false))}
pub fn segment_with_grant(profile:&Value,text:&str,width:usize,memory:u64,cancel:&AtomicBool)->Result<Vec<Vec<SegmentedSpan>>>{
 if profile["schema"]!=SCHEMA||width==0{return Err("E_STRUCTURE: invalid source segmentation profile or search width".into());}
 let chars=text.char_indices().collect::<Vec<_>>();if chars.len()>4096{return Err("E_RESOURCE: source segmentation input exceeds 4096 characters".into());}let n=chars.len();let end=|j:usize|chars.get(j).map(|p|p.0).unwrap_or(text.len());let width=width.min(16);
 let estimated=(n as u64).saturating_mul(width as u64).saturating_mul(MAX_LENGTH as u64).saturating_mul(32).saturating_add(1<<20);if estimated>memory{return Err(format!("E_RESOURCE: native source segmentation estimates {estimated} bytes"));}
 let total=profile["formTokens"].as_u64().unwrap_or(1)as f64;let mut paths=vec![Vec::<Path>::new();n+1];paths[0].push(Path{score:0.,last:"^".into(),spans:vec![]});
 for i in 0..n{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source segmentation".into());}let prior=std::mem::take(&mut paths[i]);if prior.is_empty(){continue;}
  if chars[i].1.is_whitespace(){paths[i+1].extend(prior);continue;}
  let start=chars[i].0;let punctuation=!letter(chars[i].1);let mut choices=vec![];
  for j in i+1..=(i+MAX_LENGTH).min(n){if punctuation&&j>i+1||chars[j-1].1.is_whitespace()||(!punctuation&&!letter(chars[j-1].1)){break;}
   let f=&text[start..end(j)];let number=count(&profile["forms"],f);let known=number>0.;if !known&&!unknown_end(&chars,i,j){continue;}
   let sh=shape(f);let source_length=count(&profile["shapeLengths"][&sh],&(j-i).to_string());let lexical=if known{((number+0.5)/(total+1.)).ln()}else{-(15.+1.7*(j-i)as f64)+0.4*(source_length+1.).ln()};
   let boundary=(i+1..j).map(|k|boundary_log(profile,&chars,k,false)).sum::<f64>()+boundary_log(profile,&chars,j,true);
   choices.push((j,sh,known,lexical+boundary*4.4));
  }
  for p in &prior{for (j,sh,known,score) in &choices{let mut next=p.clone();next.score+=score+transition(profile,&p.last,sh);next.last=sh.clone();next.spans.push(SegmentedSpan{start,end:end(*j),known:*known});let dest=&mut paths[*j];dest.push(next);dest.sort_by(|a,b|b.score.total_cmp(&a.score));dest.truncate(width);}}
 }
 let mut final_paths=std::mem::take(&mut paths[n]);for p in &mut final_paths{p.score+=transition(profile,&p.last,"$");}final_paths.sort_by(|a,b|b.score.total_cmp(&a.score));Ok(final_paths.into_iter().map(|p|p.spans).collect())
}
/// Exact source boundary assessment on original raw strings with no gold
/// tokenization supplied to the decoder. Train and heldout partitions are
/// supplied separately by the caller.
pub fn evaluate(profile:&Value,heldout:&Corpus)->Result<Value>{
 let(mut gold,mut predicted,mut correct,mut complete,mut total,mut unknown)=(0usize,0usize,0usize,0usize,0usize,0usize);
 for s in &heldout.sentences{let words=s.words.iter().map(|w|w.form.as_str()).collect::<Vec<_>>();let Some(spans)=aligned(&s.text,&words)else{continue;};let decoded=segment(profile,&s.text,1)?;let Some(rows)=decoded.first()else{continue;};let a=spans.into_iter().collect::<BTreeSet<_>>();let b=rows.iter().map(|p|(p.start,p.end)).collect::<BTreeSet<_>>();gold+=a.len();predicted+=b.len();correct+=a.intersection(&b).count();complete+=usize::from(a==b);total+=1;unknown+=rows.iter().filter(|p|!p.known).count();}
 let precision=correct as f64/predicted.max(1)as f64;let recall=correct as f64/gold.max(1)as f64;Ok(json!({"evaluatedRawSentences":total,"originalHeldoutSentences":heldout.sentences.len(),"goldSpans":gold,"predictedSpans":predicted,"correctSpans":correct,"precision":precision,"recall":recall,"f1":2.*precision*recall/(precision+recall).max(f64::EPSILON),"exactSentences":complete,"unknownSpans":unknown,"externalModel":false}))
}

/// Conservative resident allocation estimate for the actual JSON profile.
pub fn resident_bytes(profile:&Value)->u64{fn cost(v:&Value)->u64{match v{Value::Object(rows)=>rows.iter().map(|(k,v)|128+k.capacity()as u64+cost(v)).sum::<u64>(),Value::Array(rows)=>64+rows.iter().map(|v|32+cost(v)).sum::<u64>(),Value::String(s)=>32+s.capacity()as u64,_=>32}}cost(profile)}

/// End-to-end frozen raw-text evaluation of the actual structural model,
/// including acquired segmentation. A token must match an exact original
/// source span before its tag or dependency can receive credit; both heads
/// must map to correct original source spans. Gold token boundaries are never
/// supplied to the model's inference call.
pub fn evaluate_raw_structure(model:&super::StructureModel,heldout:&Corpus,memory:u64,cancel:&AtomicBool)->Result<Value>{
 let(mut sentences,mut gold,mut predicted,mut matching,mut tag,mut unlabeled,mut labeled,mut root)=(0usize,0usize,0usize,0usize,0usize,0usize,0usize,0usize);
 for s in &heldout.sentences{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native raw structural evaluation".into());}
  let words=s.words.iter().map(|w|w.form.as_str()).collect::<Vec<_>>();let Some(spans)=aligned(&s.text,&words)else{continue;};
  let graph=super::analyze(model,&s.text,memory,cancel)?;let rows=graph["tokens"].as_array().ok_or("E_STRUCTURE: native raw token graph")?;
  let index=spans.iter().copied().enumerate().map(|(i,v)|(v,i+1)).collect::<BTreeMap<_,_>>();let ids=rows.iter().map(|row|{let a=row["byteSpan"][0].as_u64()?as usize;let b=row["byteSpan"][1].as_u64()?as usize;index.get(&(a,b)).copied()}).collect::<Vec<_>>();
  let expected_root=s.words.iter().position(|w|w.head==0).map(|p|p+1);let actual_root=graph["root"].as_u64().and_then(|n|n.checked_sub(1)).and_then(|n|ids.get(n as usize).copied().flatten());root+=usize::from(expected_root.is_some()&&actual_root==expected_root);
  gold+=s.words.len();predicted+=rows.len();sentences+=1;
  for (i,row) in rows.iter().enumerate(){let Some(id)=ids[i]else{continue;};let w=&s.words[id-1];matching+=1;tag+=usize::from(row["partOfSpeech"].as_str()==w.tag.split('|').next());let head=row["head"].as_u64().and_then(|n|if n==0{Some(0)}else{ids.get(n as usize-1).copied().flatten()});if head==Some(w.head){unlabeled+=1;labeled+=usize::from(row["relation"].as_str()==Some(w.relation.as_str()));}}
 }
 let precision=matching as f64/predicted.max(1)as f64;let recall=matching as f64/gold.max(1)as f64;
 Ok(json!({"evaluatedRawSentences":sentences,"goldSpans":gold,"predictedSpans":predicted,"matchedSpans":matching,"boundaryPrecision":precision,"boundaryRecall":recall,"boundaryF1":2.*precision*recall/(precision+recall).max(f64::EPSILON),"posRecall":tag as f64/gold.max(1)as f64,"unlabeledAttachmentRecall":unlabeled as f64/gold.max(1)as f64,"labeledAttachmentRecall":labeled as f64/gold.max(1)as f64,"exactRootRecall":root as f64/sentences.max(1)as f64,"goldTokenBoundariesProvided":false,"originalSpanProjection":true}))
}
