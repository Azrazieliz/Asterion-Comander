use control_intelligence::cognition::vision_narrative::region_logits;
use serde_json::{json,Value};use sha2::{Digest,Sha256};
use std::{io::{BufRead,BufReader,Read,Seek,SeekFrom},fs::File,sync::atomic::AtomicBool};
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let part:usize=args[3].parse().unwrap();let shards:usize=args[4].parse().unwrap();let mut raster=File::open(&args[1]).unwrap();let mut buf=vec![0u8;96*96*3];let c=AtomicBool::new(false);
 let mut total=0;let mut labels=0;let mut max_diff=0f32;let mut top=0;
 for(i,line)in BufReader::new(File::open(&args[2]).unwrap()).lines().enumerate(){if i%shards!=part{continue;}
  let row:Value=serde_json::from_str(&line.unwrap()).unwrap();raster.seek(SeekFrom::Start((i*buf.len())as u64)).unwrap();raster.read_exact(&mut buf).unwrap();
  assert_eq!(format!("{:x}",Sha256::digest(&buf)),row["rasterSha256"].as_str().unwrap());
  let actual=region_logits(&buf,64<<20,&c).unwrap();let expected:Vec<f32>=serde_json::from_value(row["expectedLogits"].clone()).unwrap();assert_eq!(actual.len(),expected.len());
  for(a,e)in actual.iter().zip(&expected){let diff=(a-e).abs();max_diff=max_diff.max(diff);assert!(diff<0.003,"original region score differs {} {} {}",row["imageId"],a,e);labels+=1;}
  let argmax=|v:&[f32]|v.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1).then(b.0.cmp(&a.0))).unwrap().0;
  if argmax(&actual)==argmax(&expected){top+=1;}total+=1;
  if total%25==0{eprintln!("actual original annotated region parity {total}");}
 }
 println!("{}",json!({"actualNativeRegionScoreParity":true,"originalHeldAnnotatedRegions":total,"originalRegionScores":labels,"exactTopRegionSelections":top,"maxAbsoluteScoreDifference":max_diff,"objectDetectionEstablished":false,"generalVisualQualified":false}));
}
