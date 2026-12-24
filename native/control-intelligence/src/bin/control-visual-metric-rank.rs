use control_intelligence::cognition::vision_metric::MetricRanker;
use serde_json::{json,Value};
use std::{fs,io::{self,BufRead,Write},sync::atomic::AtomicBool};
fn main(){
 let args=std::env::args().collect::<Vec<_>>();
 let fitted:Value=serde_json::from_slice(&fs::read(&args[1]).unwrap()).unwrap();
 let selection:Value=serde_json::from_slice(&fs::read(&args[2]).unwrap()).unwrap();
 assert_eq!(fitted["modelDigest"],selection["modelDigest"]);
 let ranker=MetricRanker::new(&fitted["model"],fitted["modelDigest"].as_str().unwrap(),&selection["selectedProfile"]).unwrap();
 let memory=args[3].parse().unwrap();let cancel=AtomicBool::new(false);
 for line in io::stdin().lock().lines(){
  let line=line.unwrap();
  let result=(||->Result<Value,String>{
   let q:Value=serde_json::from_str(&line).map_err(|e|e.to_string())?;
   let rgb:Vec<u8>=serde_json::from_value(q["rgb96"].clone()).map_err(|e|e.to_string())?;
   ranker.rank_rgb(&rgb,memory,&cancel)
  })();
  let value=match result{Ok(result)=>json!({"ok":true,"result":result}),Err(error)=>json!({"ok":false,"error":error})};
  println!("{}",value);io::stdout().flush().unwrap();
 }
}
