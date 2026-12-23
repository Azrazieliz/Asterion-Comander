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
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let base=Path::new(&args[1]);let out=Path::new(&args[2]);std::fs::create_dir_all(out).unwrap();
 let manifest_bytes=std::fs::read(base.join("source-partitions.json")).unwrap();let manifest:Value=serde_json::from_slice(&manifest_bytes).unwrap();
 let mut model=Model::new();let mut fit_count=0u64;let mut unique=BTreeSet::new();
 each(&base.join("fit.jsonl"),|row|{
   if manifest["documents"][&row.document]["partition"]!="fit"{return Err("non-fit original document entered fit".into());}
   if !unique.insert((row.document.clone(),row.sentence.clone(),row.target)){return Err("duplicate original sense annotation".into());}
   let fs=features(&row.words,row.target);let lex=model.entry(key(&row)).or_default();let sense=lex.senses.entry(row.synset).or_default();sense.count+=1;
   for f in fs{*sense.features.entry(f).or_default()+=1;*lex.feature_totals.entry(f).or_default()+=1;}
   fit_count+=1;Ok(())
 }).unwrap();
 let mut retained_features=0u64;let mut retained_rows=0u64;
 for lex in model.values_mut(){if lex.senses.len()<2{lex.feature_totals.clear();for sense in lex.senses.values_mut(){sense.features.clear();}continue;}
   lex.feature_totals.retain(|_,count|*count>=2);
   for sense in lex.senses.values_mut(){sense.features.retain(|f,_|lex.feature_totals.contains_key(f));retained_rows+=sense.features.len()as u64;}
   retained_features+=lex.feature_totals.len()as u64;
 }
 eprintln!("fit {fit_count} original annotations; {} lemma+POS classes; {retained_features} retained context features",model.len());
 // Original most frequent sense is an explicit learned baseline. All
 // tuning uses distinct whole calibration documents, never held inputs.
 let baseline=Param{alpha:0.0,beta:1.0};let mut parameters=vec![baseline];
 for beta in [1.0,3.0,8.0,20.0]{for alpha in [0.1,0.2,0.4,0.75,1.0,1.5]{parameters.push(Param{alpha,beta});}}
 let selection=evaluate(&base.join("selection.jsonl"),"selection",&manifest,&model,&parameters).unwrap();
 let best=(0..selection.len()).max_by_key(|&i|(selection[i].correct,std::cmp::Reverse(i))).unwrap();
 let chosen=parameters[best];
 // Only now open the sealed held document partition for a single frozen
 // candidate comparison. Never feed these labels or contextual features back.
 let held=evaluate(&base.join("held.jsonl"),"held",&manifest,&model,&[baseline,chosen]).unwrap();
 let qualified=best>0&&selection[best].correct>selection[0].correct&&held[1].correct>held[0].correct;
 let receipt=json!({"schema":"asterion.control.original-contextual-sense-assessment/1","originalSource":manifest["originalSource"],"originalCommit":manifest["originalCommit"],
    "originalArchiveSha256":manifest["originalArchiveSha256"],"lexicalArchiveSha256":manifest["lexicalArchiveSha256"],"partitionSha256":hash(&manifest_bytes),
    "fitAnnotations":fit_count,"lemmaPosClasses":model.len(),"retainedContextFeatures":retained_features,"retainedSenseFeatureCounts":retained_rows,
    "baseline":baseline,"calibration":[selection[0],selection[best]],"chosen":chosen,"calibrationCandidates":parameters.into_iter().zip(selection.iter()).map(|(p,s)|json!({"parameters":p,"score":s})).collect::<Vec<_>>(),
    "held":[held[0],held[1]],"independentContextImprovement":qualified,"heldInputsUsedToFit":false,"heldParametersUpdated":false,"externalModel":false,"generalUnderstandingQualified":false});
 std::fs::write(out.join("assessment.json"),serde_json::to_vec_pretty(&receipt).unwrap()).unwrap();
 if qualified{
    use flate2::{write::GzEncoder,Compression};
    let mut encoder=GzEncoder::new(File::create(out.join("original-contextual-sense-counts.json.gz")).unwrap(),Compression::best());
    serde_json::to_writer(&mut encoder,&model).unwrap();encoder.finish().unwrap();
 }
 println!("{}",receipt);
}
