use control_intelligence::cognition::vision::rank;
use serde_json::{json,Value};use std::{io::{BufRead,BufReader},fs::File,sync::atomic::AtomicBool};
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let cancel=AtomicBool::new(false);let(mut total,mut top1,mut top3)=(0,0,0);
 for line in BufReader::new(File::open(&args[1]).unwrap()).lines(){let r:Value=serde_json::from_str(&line.unwrap()).unwrap();let b1=serde_json::from_value(r["box1"].clone()).unwrap();let b2=serde_json::from_value(r["box2"].clone()).unwrap();
 let result=rank(r["label1"].as_str().unwrap(),r["label2"].as_str().unwrap(),b1,b2,64<<20,&cancel).unwrap();
 let ranks=result["relationCandidates"].as_array().unwrap();let original=r["relations"].as_array().unwrap();total+=1;
 if ranks.first().is_some_and(|x|original.contains(&x["relation"])){top1+=1;}if ranks.iter().take(3).any(|x|original.contains(&x["relation"])){top3+=1;}
 }
 let v=json!({"heldOriginalPairs":total,"top1":top1,"top3":top3,"packedRuntimeParity":total==656&&top1==602&&top3==645});println!("{v}");assert_eq!(v["packedRuntimeParity"],true);
}
