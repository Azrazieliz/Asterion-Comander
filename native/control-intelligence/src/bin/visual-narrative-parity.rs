use control_intelligence::cognition::vision_narrative::{encode,prototype_indices};
use serde_json::{json,Value};use sha2::{Digest,Sha256};
use std::sync::atomic::AtomicBool;
fn dot(a:&[f32],b:&[f32])->f32{a.iter().zip(b).map(|(&x,&y)|x*y).sum()}
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let source:Value=serde_json::from_slice(&std::fs::read(&args[1]).unwrap()).unwrap();let rgb=std::fs::read(&args[2]).unwrap();let rows=source["rows"].as_array().unwrap();let size=96*96*3;
 assert_eq!(rgb.len(),rows.len()*size);let workers=std::thread::available_parallelism().map(|n|n.get()).unwrap_or(1).min(6);
 let cancel=AtomicBool::new(false);let mut collected=std::thread::scope(|s|{
  let mut threads=vec![];
  for lane in 0..workers{
   let rgb=&rgb;let cancel=&cancel;threads.push(s.spawn(move||{
    let mut items=vec![];
    for idx in (lane..rows.len()).step_by(workers){
     let row=&rows[idx];let raster=&rgb[idx*size..(idx+1)*size];
     assert_eq!(row["rasterSha256"],format!("{:x}",Sha256::digest(raster)));
     let caption=row["caption"].as_str().unwrap().to_owned();
     let (image,mut texts)=encode(raster,&[caption],64<<20,cancel).unwrap();let text=texts.pop().unwrap();
     let expected_image:Vec<f32>=serde_json::from_value(row["image"].clone()).unwrap();let expected_text:Vec<f32>=serde_json::from_value(row["text"].clone()).unwrap();
     let difference=image.iter().zip(&expected_image).chain(text.iter().zip(&expected_text)).map(|(&v,&e)|(v-e).abs()).fold(0.0,f32::max);
     assert!(difference<0.00015,"source original raster/text embedding difference {idx}: {difference}");
     let nearest=prototype_indices(&image,None,64<<20,cancel).unwrap()[0].0;
     assert_eq!(row["prototypeIndex"],nearest,"native analogue ranking at original held source {idx}");
     items.push((idx,image,text,difference));
     if idx%100<workers{eprintln!("actual native original photo parity row {idx}");}
    }items
   }));
  }
  threads.into_iter().flat_map(|t|t.join().unwrap()).collect::<Vec<_>>()
 });collected.sort_by_key(|r|r.0);
 let mut report=serde_json::Map::new();let max_difference=collected.iter().map(|r|r.3).fold(0.0,f32::max);
 for direction in ["captionToPhoto","photoToCaption"]{
  let(mut top1,mut top3,mut reciprocal)=(0,0,0.0);
  for (i,row)in rows.iter().enumerate(){
   let candidates:Vec<usize>=serde_json::from_value(row["candidates"].clone()).unwrap();assert_eq!(candidates[0],i);
   let query=if direction=="captionToPhoto"{&collected[i].2}else{&collected[i].1};
   let reference=|index:usize|if direction=="captionToPhoto"{&collected[index].1}else{&collected[index].2};
   let target=dot(query,reference(i));let rank=1+candidates[1..].iter().filter(|&&ix|dot(query,reference(ix))>target).count();
   if rank==1{top1+=1;}if rank<=3{top3+=1;}reciprocal+=1.0/rank as f64;
  }
  let expected=&source["expected"][direction];assert_eq!(expected["top1"],top1);assert_eq!(expected["top3"],top3);
  report.insert(direction.into(),json!({"examples":rows.len(),"candidateCount":10,"top1":top1,"top3":top3,"mrr":reciprocal/rows.len()as f64}));
 }
 let receipt=json!({"schema":"asterion.control.owned-visual-narrative-runtime-parity/1","originalFittedModelSha256":source["modelSha256"],"sourceManifestSha256":source["sourceManifestSha256"],"exactOriginalHeldPhotos":rows.len(),"actualNativeEmbeddingParity":true,"actualNativePrototypeTop1Parity":true,"maxAbsoluteEmbeddingDifference":max_difference,"heldRanking":report,"externalModel":false,"generalVisualQualified":false,"androidDeviceExecuted":false});println!("{receipt}");
}
