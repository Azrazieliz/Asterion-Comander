use control_intelligence::cognition::{vision::automatic_scene_rgb,vision_metric::MetricRanker};
use serde_json::{json,Value};use std::{fs,io::{self,BufRead,Write},sync::atomic::AtomicBool};
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let fitted:Value=serde_json::from_slice(&fs::read(&args[1]).unwrap()).unwrap();let selection:Value=serde_json::from_slice(&fs::read(&args[2]).unwrap()).unwrap();
 assert_eq!(fitted["modelDigest"],selection["modelDigest"]);let ranker=MetricRanker::new(&fitted["model"],fitted["modelDigest"].as_str().unwrap(),&selection["selectedProfile"]).unwrap();let memory=args[3].parse().unwrap();let c=AtomicBool::new(false);
 for line in io::stdin().lock().lines(){let line=line.unwrap();let result=(||->Result<Value,String>{
  let q:Value=serde_json::from_str(&line).map_err(|e|e.to_string())?;
  let number=|k:&str|q[k].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or(format!("E_VISUAL_INPUT: {k}"));
  let rgb:Vec<u8>=serde_json::from_value(q["rgb"].clone()).map_err(|_|"E_VISUAL_INPUT: original photograph pixel raster")?;
  automatic_scene_rgb(&ranker,&rgb,number("width")?,number("height")?,q["proposalWeight"].as_f64().ok_or("E_VISUAL_INPUT: original proposal weight")?,number("regionLimit")?,number("classChoices")?,number("edgeLimit")?,memory,&c)
 })();println!("{}",match result{Ok(r)=>json!({"ok":true,"result":r}),Err(error)=>json!({"ok":false,"error":error})});io::stdout().flush().unwrap();}
}
