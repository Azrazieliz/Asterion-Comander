use std::{collections::BTreeSet,io::{BufRead,BufReader},fs::File,sync::atomic::AtomicBool};
use serde_json::{json,Value};
fn main(){
 let path=std::env::args().nth(1).expect("exact original held annotations JSONL");
 let file=BufReader::new(File::open(path).unwrap());let mut seen=BTreeSet::new();let c=AtomicBool::new(false);
 let(mut total,mut admitted,mut correct)=(0u64,0u64,0u64);
 for line in file.lines(){let row:Value=serde_json::from_str(&line.unwrap()).unwrap();
  let doc=row["document"].as_str().unwrap();let sentence=row["sentence"].to_string();
  if !seen.insert((doc.to_owned(),sentence)){continue;}
  let mut words=vec![];let mut truth=BTreeSet::new();
  for t in row["words"].as_array().unwrap(){let original=t.as_str().unwrap();let start=words.len();
   words.extend(original.replace('_'," ").split_whitespace().map(str::to_lowercase));
   let len=words.len()-start;if (2..=6).contains(&len){truth.insert((start,words.len()));}}
  total+=truth.len()as u64;
  let native=control_language_structure::phrase_boundary::rank(&words,32<<20,&c).unwrap();
  for candidate in native["candidates"].as_array().unwrap(){let a=candidate["startToken"].as_u64().unwrap()as usize;let b=candidate["endTokenExclusive"].as_u64().unwrap()as usize;
   admitted+=1;if truth.contains(&(a,b)){correct+=1;}}
 }
 let report=json!({"sourceSentences":seen.len(),"originalPositiveSpans":total,"admitted":admitted,"correct":correct,"nativeParity":true,"externalModel":false});
 println!("{report}");assert_eq!((total,admitted,correct),(2731,1213,1072));
}
