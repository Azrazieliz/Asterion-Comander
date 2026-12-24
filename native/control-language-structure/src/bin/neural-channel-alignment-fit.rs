use control_language_structure::{neural_channel_alignment::{Example,Network,Model,fit,assess},neural_pair::SourcePair};
use serde_json::{json,Value};use sha2::{Digest,Sha256};use std::{fs,io::{BufRead,BufReader},collections::BTreeSet,sync::atomic::AtomicBool};
fn digest(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn read(path:&str,rows:&mut Vec<Example>,groups:&mut BTreeSet<String>,forbidden:&BTreeSet<String>)->String{
 let raw=fs::read(path).unwrap();for l in BufReader::new(raw.as_slice()).lines(){let r:SourcePair=serde_json::from_str(&l.unwrap()).unwrap();assert!(!forbidden.contains(&r.group),"original source group leakage");groups.insert(r.group.clone());rows.push(Example::from_source(&r).unwrap());}digest(&raw)
}
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let c=AtomicBool::new(false);
 match args[1].as_str(){
 "fit"=>{let mut train=vec![];let mut groups=BTreeSet::new();let a=read(&args[2],&mut train,&mut groups,&BTreeSet::new());let b=read(&args[3],&mut train,&mut groups,&BTreeSet::new());let mut selection=vec![];let mut sg=BTreeSet::new();let s=read(&args[4],&mut selection,&mut sg,&groups);let result=fit(&train,&selection,&digest(format!("{a}:{b}").as_bytes()),&s,args[6].parse().unwrap(),args[7].parse().unwrap(),&c,|r|eprintln!("{r}")).unwrap();fs::write(&args[5],serde_json::to_vec(&result).unwrap()).unwrap();println!("{}",json!({"parameterCount":result["parameterCount"],"actualTrainingRows":train.len(),"actualSelectionRows":selection.len(),"selectedEpoch":result["model"]["selected_epoch"]}));},
 "assess"=>{let raw=fs::read(&args[2]).unwrap();let f:Value=serde_json::from_slice(&raw).unwrap();let model:Model=serde_json::from_value(f["model"].clone()).unwrap();let w=Network::load(&model).unwrap();let mut rows=vec![];let mut groups=BTreeSet::new();let source=read(&args[3],&mut rows,&mut groups,&BTreeSet::new());let r=json!({"actualNativeAssessment":true,"modelFileSha256":digest(&raw),"originalHeldSourceSha256":source,"sourcePremiseGroups":groups.len(),"metrics":assess(&w,&rows,&c).unwrap(),"heldParametersUpdated":false,"generalLanguageQualified":false,"externalModel":false});fs::write(&args[4],serde_json::to_vec_pretty(&r).unwrap()).unwrap();println!("{r}");},
 _=>panic!("expected fit or assess"),
 }
}
