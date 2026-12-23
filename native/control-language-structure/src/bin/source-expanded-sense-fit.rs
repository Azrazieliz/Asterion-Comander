//! Native fit of original contextual sense annotations. No external
//! pretrained models or held sentences enter the fit.
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Sha256,Digest};
use std::{collections::{BTreeMap,BTreeSet},fs::File,io::{BufRead,BufReader},path::Path};
#[derive(Deserialize)]struct Example{document:String,sentence:String,target:usize,lemma:String,pos:String,synset:String,words:Vec<String>}
#[derive(Default,Serialize,Deserialize)]struct Sense{count:u32,features:BTreeMap<u64,u32>}
#[derive(Default,Serialize,Deserialize)]struct Lexeme{senses:BTreeMap<String,Sense>,feature_totals:BTreeMap<u64,u32>}
type Model=BTreeMap<String,Lexeme>;
fn hash(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn feature(parts:&[&str])->u64{let mut h=14695981039346656037u64;for p in parts{for b in (p.len()as u64).to_le_bytes().iter().chain(p.as_bytes()){h=(h^*b as u64).wrapping_mul(1099511628211);}}h}
fn normalize(word:&str)->String{word.replace('_'," ").split_whitespace().map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn features(words:&[String],target:usize)->BTreeSet<u64>{
 let mut out=BTreeSet::new();let a=target.saturating_sub(6);let b=words.len().min(target.saturating_add(7));let normal=words.iter().map(|w|normalize(w)).collect::<Vec<_>>();
 for i in a..b{if i==target||normal[i].is_empty(){continue;}
  let w=normal[i].as_str();if w.chars().any(char::is_alphabetic){out.insert(feature(&["bag",w]));}
  let delta=i as isize-target as isize;if delta.abs()<=2{out.insert(feature(&["relative",&delta.to_string(),w]));}
 }
 if target>=2{out.insert(feature(&["left-pair",&normal[target-2],&normal[target-1]]));}
 if target+2<words.len(){out.insert(feature(&["right-pair",&normal[target+1],&normal[target+2]]));}
 if target>0&&target+1<words.len(){out.insert(feature(&["around",&normal[target-1],&normal[target+1]]));}
 out
}
fn key(row:&Example)->String{format!("{}\u{001f}{}",row.lemma,row.pos)}
fn each(path:&Path,mut f:impl FnMut(Example)->Result<(),String>)->Result<(),String>{
 for line in BufReader::new(File::open(path).map_err(|e|e.to_string())?).lines(){
   let row:Example=serde_json::from_str(&line.map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
   if row.target>=row.words.len()||row.lemma.is_empty()||row.synset.is_empty(){return Err("invalid original sense annotation".into());}f(row)?;
 }Ok(())
}
#[derive(Clone,Copy,Debug,Serialize)]struct Param{alpha:f64,beta:f64}
#[derive(Default,Serialize,Clone)]struct Score{total:u64,covered:u64,correct:u64,known_gold:u64}
fn predict(lex:&Lexeme,features:&BTreeSet<u64>,p:Param)->Option<String>{
 let total=lex.senses.values().map(|s|s.count as u64).sum::<u64>()as f64;let k=lex.senses.len()as f64;
 if total==0.0{return None;}
 let mut best:Option<(&str,f64)>=None;
 for (label,sense) in &lex.senses{
  let prior=(sense.count as f64+0.5)/(total+0.5*k);let mut score=prior.ln();
  if p.alpha!=0.0{for fid in features{let Some(&support)=lex.feature_totals.get(fid)else{continue;};
    let own=sense.features.get(fid).copied().unwrap_or(0)as f64;
    let contextual=(own+prior*p.beta)/(support as f64+p.beta);
    score+=p.alpha*(contextual/prior).ln();
  }}
  if best.is_none_or(|(old,v)|score>v||(score==v&&label.as_str()<old)){best=Some((label,score));}
 }best.map(|(label,_)|label.into())
}
fn evaluate(path:&Path,partition:&str,manifest:&Value,model:&Model,params:&[Param])->Result<Vec<Score>,String>{
 let mut scores=vec![Score::default();params.len()];
 each(path,|row|{if manifest["documents"][&row.document]["partition"]!=partition{return Err("original document partition changed".into());}
   let found=model.get(&key(&row));let fs=features(&row.words,row.target);
   for (i,p) in params.iter().enumerate(){let score=&mut scores[i];score.total+=1;
     if let Some(lex)=found{score.covered+=1;if lex.senses.contains_key(&row.synset){score.known_gold+=1;}if predict(lex,&fs,*p).as_deref()==Some(row.synset.as_str()){score.correct+=1;}}
   }Ok(())})?;Ok(scores)
}
type Global=BTreeMap<String,Sense>;
type Candidates=BTreeMap<String,BTreeMap<String,usize>>;
#[derive(Clone,Copy,Debug,Serialize)]struct Mix{lambda:f64,delta:f64,gamma:f64}
struct Candidate<'a>{id:&'a str,ordinal:Option<usize>,local:Option<&'a Sense>,global:Option<&'a Sense>}
fn union_candidates<'a>(local:Option<&'a Lexeme>,source:Option<&'a BTreeMap<String,usize>>,global:&'a Global)->Vec<Candidate<'a>>{
 let mut ids=BTreeSet::<&str>::new();if let Some(row)=local{ids.extend(row.senses.keys().map(String::as_str));}if let Some(row)=source{ids.extend(row.keys().map(String::as_str));}
 ids.into_iter().map(|id|Candidate{id,ordinal:source.and_then(|m|m.get(id)).copied(),local:local.and_then(|m|m.senses.get(id)),global:global.get(id)}).collect()
}
fn ensemble(candidates:&[Candidate],lex:Option<&Lexeme>,features:&BTreeSet<u64>,mix:Mix)->Option<String>{
 if candidates.is_empty(){return None;}
 let source_mass=candidates.iter().map(|c|1.0/(c.ordinal.unwrap_or(candidates.len())as f64+1.0)).sum::<f64>();
 let local_total=candidates.iter().map(|c|c.local.map_or(0,|s|s.count)as u64).sum::<u64>()as f64;
 let global_total=candidates.iter().map(|c|c.global.map_or(0,|s|s.count)as u64).sum::<u64>()as f64;
 let global_features=features.iter().map(|f|(*f,candidates.iter().map(|c|c.global.and_then(|s|s.features.get(f)).copied().unwrap_or(0)as u64).sum::<u64>())).filter(|(_,count)|*count>0).collect::<Vec<_>>();
 let mut best:Option<(&str,f64)>=None;
 for c in candidates{
  let sp=(1.0/(c.ordinal.unwrap_or(candidates.len())as f64+1.0))/source_mass;
  let gp=(c.global.map_or(0,|s|s.count)as f64+4.0*sp)/(global_total+4.0);
  let lp=(c.local.map_or(0,|s|s.count)as f64+mix.lambda*((1.0-mix.delta)*sp+mix.delta*gp))/(local_total+mix.lambda);
  let mut score=lp.ln();
  if let Some(lex)=lex{for f in features{if let Some(&support)=lex.feature_totals.get(f){
    let own=c.local.and_then(|s|s.features.get(f)).copied().unwrap_or(0)as f64;
    let contextual=(own+lp*8.0)/(support as f64+8.0);score+=0.4*(contextual/lp).ln();
  }}}
  if mix.gamma!=0.0{for(f,support)in &global_features{
    let own=c.global.and_then(|s|s.features.get(f)).copied().unwrap_or(0)as f64;
    let contextual=(own+gp*8.0)/(*support as f64+8.0);score+=mix.gamma*(contextual/gp).ln();
  }}
  if best.is_none_or(|(id,old)|score>old||score==old&&c.id<id){best=Some((c.id,score));}
 }
 best.map(|(id,_)|id.to_owned())
}
fn compare(path:&Path,partition:&str,manifest:&Value,local:&Model,global:&Global,source:&Candidates,params:&[Mix])->Result<(Score,Vec<Score>),String>{
 let mut baseline=Score::default();let mut scores=vec![Score::default();params.len()];
 each(path,|row|{
  if manifest["documents"][&row.document]["partition"]!=partition{return Err("original document partition changed".into());}
  let key=key(&row);let prior=local.get(&key);let fs=features(&row.words,row.target);baseline.total+=1;
  if let Some(lex)=prior{baseline.covered+=1;if lex.senses.contains_key(&row.synset){baseline.known_gold+=1;}if predict(lex,&fs,Param{alpha:0.4,beta:8.0}).as_deref()==Some(row.synset.as_str()){baseline.correct+=1;}}
  let candidates=union_candidates(prior,source.get(&key),global);
  for(i,p)in params.iter().enumerate(){let score=&mut scores[i];score.total+=1;if !candidates.is_empty(){score.covered+=1;if candidates.iter().any(|c|c.id==row.synset){score.known_gold+=1;}if ensemble(&candidates,prior,&fs,*p).as_deref()==Some(row.synset.as_str()){score.correct+=1;}}}
  Ok(())
 })?;Ok((baseline,scores))
}
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let base=Path::new(&args[1]);let prior=Path::new(&args[2]);let source=Path::new(&args[3]);let out=Path::new(&args[4]);std::fs::create_dir_all(out).unwrap();
 let manifest_bytes=std::fs::read(base.join("source-partitions.json")).unwrap();let manifest:Value=serde_json::from_slice(&manifest_bytes).unwrap();
 let local:Model=serde_json::from_reader(flate2::read::GzDecoder::new(File::open(prior).unwrap())).unwrap();let candidate_source:Candidates=serde_json::from_reader(BufReader::new(File::open(source).unwrap())).unwrap();
 let mut global=Global::new();let mut fit_count=0u64;
 each(&base.join("fit.jsonl"),|row|{
  if manifest["documents"][&row.document]["partition"]!="fit"{return Err("non-fit original document entered shared sense fit".into());}
  let fs=features(&row.words,row.target);let sense=global.entry(row.synset).or_default();sense.count+=1;for f in fs{*sense.features.entry(f).or_default()+=1;}fit_count+=1;Ok(())
 }).unwrap();
 let mut features_retained=0;for sense in global.values_mut(){sense.features.retain(|_,count|*count>=2);features_retained+=sense.features.len();}
 eprintln!("shared concepts: {}, retained original contextual counts: {features_retained}",global.len());
 let mut params=vec![];for lambda in [0.25,1.0,3.0]{for delta in [0.0,0.5,1.0]{for gamma in [0.0,0.15,0.35,0.6]{params.push(Mix{lambda,delta,gamma});}}}
 let (baseline,selection)=compare(&base.join("selection.jsonl"),"selection",&manifest,&local,&global,&candidate_source,&params).unwrap();
 let best=(0..selection.len()).max_by_key(|&i|(selection[i].correct,std::cmp::Reverse(i))).unwrap();let chosen=params[best];
 let (held_base,held)=compare(&base.join("held.jsonl"),"held",&manifest,&local,&global,&candidate_source,&[chosen]).unwrap();
 let qualified=selection[best].correct>baseline.correct&&held[0].correct>held_base.correct;
 let report=json!({"schema":"asterion.control.original-shared-concept-context-assessment/1","originalSource":manifest["originalSource"],"originalArchiveSha256":manifest["originalArchiveSha256"],"lexicalArchiveSha256":manifest["lexicalArchiveSha256"],
      "partitionSha256":hash(&manifest_bytes),"incumbentSourceSha256":hash(&std::fs::read(prior).unwrap()),"lexicalCandidatesSha256":hash(&std::fs::read(source).unwrap()),"fitAnnotations":fit_count,
      "globalConcepts":global.len(),"retainedGlobalContextCounts":features_retained,"chosen":chosen,"selected":[baseline,selection[best]],"heldRegression":[held_base,held[0]],
      "selectionCandidates":params.into_iter().zip(selection.iter()).map(|(p,s)|json!({"parameters":p,"score":s})).collect::<Vec<_>>(),"independentContextImprovement":qualified,"heldInputsUsedToFit":false,"heldParametersUpdated":false,
      "heldRegressionScope":"same document-disjoint held partition as incumbent; new candidate chosen only on selection partition","rawTextRedistributed":false,"externalModel":false,"generalUnderstandingQualified":false});
 std::fs::write(out.join("assessment.json"),serde_json::to_vec_pretty(&report).unwrap()).unwrap();
 if qualified&&(chosen.delta!=0.0||chosen.gamma!=0.0){use flate2::{write::GzEncoder,Compression};let mut enc=GzEncoder::new(File::create(out.join("original-shared-context-counts.json.gz")).unwrap(),Compression::best());serde_json::to_writer(&mut enc,&global).unwrap();enc.finish().unwrap();}
 println!("{}",report);
}
