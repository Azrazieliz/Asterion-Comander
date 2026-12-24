use control_intelligence::cognition::{vision::{automatic_scene_rgb,automatic_scene_rgb_hierarchical},vision_metric::SupervisedRanker};
use serde_json::{json,Value};use std::{fs,io::{self,BufRead,Write},sync::atomic::AtomicBool};
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let fitted:Value=serde_json::from_slice(&fs::read(&args[1]).unwrap()).unwrap();let pin=SupervisedRanker::identity(&fitted["model"]).unwrap();let ranker=SupervisedRanker::new(&fitted["model"],&pin).unwrap();
 if args[2]=="--inspect"{println!("{}",json!({"modelDigest":pin,"originalSourceModelValidated":true,"externalModel":false}));return;}
 let selection:Value=serde_json::from_slice(&fs::read(&args[2]).unwrap()).unwrap();assert_eq!(selection["modelDigest"],pin);let memory=args[3].parse().unwrap();let c=AtomicBool::new(false);
 for line in io::stdin().lock().lines(){let line=line.unwrap();let result=(||->Result<Value,String>{let q:Value=serde_json::from_str(&line).map_err(|e|e.to_string())?;
  if q["pooled"].is_array(){
   let pool:Vec<f32>=serde_json::from_value(q["pooled"].clone()).map_err(|e|e.to_string())?;let local:Vec<f32>=serde_json::from_value(q["local"].clone()).map_err(|e|e.to_string())?;let baseline:Vec<f32>=serde_json::from_value(q["baselineLogits"].clone()).map_err(|e|e.to_string())?;let ids:Vec<String>=serde_json::from_value(q["classIds"].clone()).map_err(|e|e.to_string())?;
   return ranker.rank_descriptor(&pool,&local,&baseline,&ids,q["rasterSha256"].as_str().unwrap_or("original"),q["baselineHeadSha256"].as_str().unwrap_or("original"));
  }
  let number=|k:&str|q[k].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or(format!("E_VISUAL_INPUT: {k}"));let rgb:Vec<u8>=serde_json::from_value(q["rgb"].clone()).map_err(|_|"E_VISUAL_INPUT: original complete raster")?;
  let w=number("width")?;let h=number("height")?;let weight=q["proposalWeight"].as_f64().ok_or("E_VISUAL_INPUT: original proposal weight")?;let limit=number("regionLimit")?;let choices=number("classChoices")?;let edges=number("edgeLimit")?;
  if let Some(profile)=q.get("hierarchicalProfile").filter(|v|v.is_object()){automatic_scene_rgb_hierarchical(&ranker,&rgb,w,h,weight,limit,choices,edges,profile,memory,&c)}else{automatic_scene_rgb(&ranker,&rgb,w,h,weight,limit,choices,edges,memory,&c)}
 })();println!("{}",match result{Ok(r)=>json!({"ok":true,"result":r}),Err(error)=>json!({"ok":false,"error":error})});io::stdout().flush().unwrap();}
}
