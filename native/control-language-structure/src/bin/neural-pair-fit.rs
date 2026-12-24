use control_language_structure::neural_pair::{SourcePair,Example,Weights,NeuralModel,fit,assess};
use serde_json::{json,Value};use sha2::{Digest,Sha256};
use std::{fs,io::{BufRead,BufReader},collections::BTreeSet,sync::atomic::AtomicBool};
fn digest(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn read(path:&str,rows:&mut Vec<Example>,groups:&mut BTreeSet<String>,forbidden:&BTreeSet<String>)->String{
 let raw=fs::read(path).unwrap();for line in BufReader::new(raw.as_slice()).lines(){let r:SourcePair=serde_json::from_str(&line.unwrap()).unwrap();assert!(!forbidden.contains(&r.group),"original source group leakage");groups.insert(r.group.clone());rows.push(Example::from_source(&r).unwrap());}digest(&raw)
}
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let c=AtomicBool::new(false);
 match args[1].as_str(){
 "fit"=>{
  let mut training=vec![];let mut groups=BTreeSet::new();let a=read(&args[2],&mut training,&mut groups,&BTreeSet::new());let b=read(&args[3],&mut training,&mut groups,&BTreeSet::new());
  let mut selection=vec![];let mut selected_groups=BTreeSet::new();let s=read(&args[4],&mut selection,&mut selected_groups,&groups);
  let source=digest(format!("{a}:{b}").as_bytes());let epochs=args[6].parse().unwrap();let grant=args[7].parse().unwrap();let result=fit(&training,&selection,&source,&s,0x6173746572696f6e,epochs,grant,&c,|p|eprintln!("{p}")).unwrap();let text=serde_json::to_vec(&result).unwrap();fs::write(&args[5],&text).unwrap();println!("{}",json!({"actualNativeFit":true,"trainingRows":training.len(),"trainingGroups":groups.len(),"selectionRows":selection.len(),"selectionGroups":selected_groups.len(),"selectedEpoch":result["model"]["selected_epoch"],"parameterCount":result["parameterCount"],"frozenFileSha256":digest(&text),"heldOpened":false,"externalModel":false}));}
 "assess"=>{
  let raw=fs::read(&args[2]).unwrap();let f:Value=serde_json::from_slice(&raw).unwrap();let model:NeuralModel=serde_json::from_value(f["model"].clone()).unwrap();let w=Weights::load(&model).unwrap();let mut cases=vec![];let mut groups=BTreeSet::new();let source=read(&args[3],&mut cases,&mut groups,&BTreeSet::new());let result=assess(&w,&cases,&c).unwrap();let report=json!({"actualNativeAssessment":true,"modelFileSha256":digest(&raw),"originalHeldSourceSha256":source,"sourcePremiseGroups":groups.len(),"metrics":result,"heldParametersUpdated":false,"externalModel":false,"generalLanguageQualified":false});fs::write(&args[4],serde_json::to_vec_pretty(&report).unwrap()).unwrap();println!("{report}");}
 _=>panic!("expected fit or assess")
 }
}
