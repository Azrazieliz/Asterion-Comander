use control_language_structure::{embedded,structural_pair,neural_pair::{SourcePair,NeuralModel,Weights,LABELS}};
use serde_json::{json,Value};use sha2::{Digest,Sha256};
use std::{fs,io::{BufRead,BufReader,Write},collections::BTreeMap,sync::{Arc,atomic::AtomicBool}};
fn digest(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let cancel=AtomicBool::new(false);let memory=args[5].parse().unwrap();
 let neural_raw=fs::read(&args[1]).unwrap();let fit:Value=serde_json::from_slice(&neural_raw).unwrap();let model:NeuralModel=serde_json::from_value(fit["model"].clone()).unwrap();let weights=Weights::load(&model).unwrap();
 let structure=embedded::model(memory).unwrap();let raw=fs::read(&args[2]).unwrap();let profile=&args[3];let out=&args[4];
 let mut x=vec![];let mut y=vec![];let mut ids=vec![];let mut width=0;let mut cache=BTreeMap::<String,Arc<structural_pair::PairStructure>>::new();let mut cache_bytes=0u64;let mut parser_runs=0usize;
 let mut parse=|text:&str|{
  let key=digest(text.as_bytes());if let Some(row)=cache.get(&key){return row.clone();}
  let row=Arc::new(structural_pair::analyze_structure(structure,text,memory,&cancel).unwrap());parser_runs+=1;let need=row.byte_estimate().saturating_add(256);
  if cache_bytes.saturating_add(need)<=memory/2{cache_bytes+=need;cache.insert(key,row.clone());}row
 };
 for line in BufReader::new(raw.as_slice()).lines(){let r:SourcePair=serde_json::from_str(&line.unwrap()).unwrap();let mut f=weights.classify(&r.premise,&r.hypothesis).unwrap().to_vec();
  if profile=="neural-structural"{let a=parse(&r.premise);let b=parse(&r.hypothesis);f.extend(structural_pair::compare_structure(&a,&b).unwrap());}else{assert_eq!(profile,"neural-only");}
  if width==0{width=f.len();}assert_eq!(f.len(),width);for v in f{x.extend(v.to_le_bytes());}
  let idx=LABELS.iter().position(|v|*v==r.label).unwrap();for i in 0..3{y.push(u8::from(i==idx));}ids.push(r.id);
  if ids.len()%1000==0{eprintln!("actual native {profile} source pairs {}",ids.len());}
 }
 drop(parse);x.extend(y);let pin=digest(&x);fs::File::create(format!("{out}.bin")).unwrap().write_all(&x).unwrap();
 let meta=json!({"schema":"asterion.control.original-packed-feature-source/1","sourceRoot":format!("original-sentence-pair:{}",digest(&raw)),"featureIdentity":format!("asterion.owned.neural-structural-pair:{}:{}:{profile}",digest(&neural_raw),embedded::MODEL_REVISION),"featureCount":width,"labels":LABELS,"groupIds":ids,"packedSha256":pin,"unknownLabelValue":-1,"labelScope":"original relation annotation, not verified meaning"});fs::write(format!("{out}.json"),serde_json::to_vec_pretty(&meta).unwrap()).unwrap();println!("{}",json!({"actualNativeStructuralFeatureExtraction":profile=="neural-structural","sourceRows":ids.len(),"featureCount":width,"featureSha256":pin,"actualNativeParserRuns":parser_runs,"retainedExactSourceGraphCacheEntries":cache.len(),"estimatedCacheBytes":cache_bytes,"externalModel":false}));
}
