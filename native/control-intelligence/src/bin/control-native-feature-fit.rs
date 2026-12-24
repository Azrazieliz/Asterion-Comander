use control_intelligence::cognition::feature_learning::{FeatureData,start,advance,assess,required_memory,fit_shard,merge_shards};
use serde_json::{json,Value};use std::{fs,sync::atomic::AtomicBool};
fn load(meta:&str,data:&str)->FeatureData{let m:Value=serde_json::from_slice(&fs::read(meta).unwrap()).unwrap();FeatureData::packed(&m,&fs::read(data).unwrap()).unwrap()}
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let cancel=AtomicBool::new(false);
 match args[1].as_str(){
  "fit"=>{let fit=load(&args[2],&args[3]);let sel=load(&args[4],&args[5]);let regs=vec![0.0001,0.001,0.01,0.1,1.0];let grant:u64=args[7].parse().unwrap();let need=required_memory(&fit,&sel,&regs);assert!(need<=grant,"actual native learning memory grant {grant} lower than measured estimate {need}");
   let mut state=start(&fit,&sel,&regs).unwrap();let result=advance(&fit,&sel,&mut state,u64::MAX,&cancel).unwrap().unwrap();assert_eq!(result["heldOpened"],false);fs::write(&args[6],serde_json::to_string_pretty(&result).unwrap()).unwrap();println!("{}",json!({"state":result["state"],"modelDigest":result["model"]["modelDigest"],"selectedRegularization":result["model"]["selectedRegularization"],"physicalMemoryEstimate":need,"nativeFit":true,"heldOpened":false}));
  }
  "fit-shard"=>{let fit=load(&args[2],&args[3]);let sel=load(&args[4],&args[5]);let regs=vec![0.0001,0.001,0.01,0.1,1.0];let part:usize=args[6].parse().unwrap();let lanes:usize=args[7].parse().unwrap();let grant:u64=args[9].parse().unwrap();assert!(required_memory(&fit,&sel,&regs)<=grant&&part<lanes);let n=fit.class_count();let begin=n*part/lanes;let end=n*(part+1)/lanes;
   let result=fit_shard(&fit,&sel,&regs,begin,end,&cancel).unwrap();fs::write(&args[8],serde_json::to_string_pretty(&result).unwrap()).unwrap();println!("{}",json!({"actualNativeFit":true,"classStart":begin,"classEnd":end,"heldOpened":false,"shardDigest":result["shardDigest"]}));
  }
  "merge-fit"=>{let fit=load(&args[2],&args[3]);let sel=load(&args[4],&args[5]);let regs=vec![0.0001,0.001,0.01,0.1,1.0];let shard=args[7..].iter().map(|p|serde_json::from_slice::<Value>(&fs::read(p).unwrap()).unwrap()).collect::<Vec<_>>();
   let result=merge_shards(&fit,&sel,&regs,&shard,&cancel).unwrap();fs::write(&args[6],serde_json::to_string_pretty(&result).unwrap()).unwrap();println!("{}",json!({"state":result["state"],"modelDigest":result["model"]["modelDigest"],"selectedLearnerFamily":result["model"]["selectedLearnerFamily"],"selectedRegularization":result["model"]["selectedRegularization"],"actualNativeFitLanes":shard.len(),"heldOpened":false}));
  }
  "assess"=>{let candidate:Value=serde_json::from_slice(&fs::read(&args[2]).unwrap()).unwrap();let held=load(&args[3],&args[4]);let result=assess(&candidate["model"],&held,&cancel).unwrap();fs::write(&args[5],serde_json::to_string_pretty(&result).unwrap()).unwrap();println!("{}",json!({"state":result["state"],"heldRows":result["heldRows"],"macroAuc":result["held"]["macroRocAuc"],"macroAP":result["held"]["macroAveragePrecision"],"constantAP":result["held"]["macroConstantPriorAveragePrecision"],"nativeFitAssessment":true,"heldParametersUpdated":false}));
  }
  _=>panic!("expected fit or assess"),
 }
}
