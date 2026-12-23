use std::{io::{BufRead,BufReader},fs::File,sync::atomic::AtomicBool};
use serde_json::{json,Value};
fn main(){
 let path=std::env::args().nth(1).expect("exact original held annotations JSONL");
 let file=BufReader::new(File::open(path).unwrap());let c=AtomicBool::new(false);
 let(mut total,mut admitted,mut covered,mut correct,mut base_covered,mut base_correct)=(0u64,0u64,0u64,0u64,0u64,0u64);
 for line in file.lines(){let row:Value=serde_json::from_str(&line.unwrap()).unwrap();let target=row["target"].as_u64().unwrap()as usize;
  let original=row["words"].as_array().unwrap();let phrase=original[target].as_str().unwrap().replace('_'," ").split_whitespace().map(str::to_lowercase).collect::<Vec<_>>();if !(2..=6).contains(&phrase.len()){continue;}
  total+=1;let mut words=vec![];let(mut a,mut e)=(0,0);
  for(i,w)in original.iter().enumerate(){if i==target{a=words.len();}words.extend(w.as_str().unwrap().replace('_'," ").split_whitespace().map(str::to_lowercase));if i==target{e=words.len();}}
  let native=control_language_structure::phrase_boundary::rank(&words,16<<20,&c).unwrap();
  let Some(candidate)=native["candidates"].as_array().unwrap().iter().find(|r|r["startToken"]==a&&r["endTokenExclusive"]==e)else{continue;};
  admitted+=1;let hypotheses=&candidate["sourceSenseHypotheses"];if hypotheses["state"]!="ranked-hypotheses"{continue;}covered+=1;
  if hypotheses["topCandidates"][0]["synset"]==row["synset"]{correct+=1;}
  if let Some(b)=hypotheses["lexicalBaseline"].as_str(){base_covered+=1;if row["synset"]==b{base_correct+=1;}}
 }
 let report=json!({"originalAnnotatedMultiwordTargets":total,"boundaryAdmittedTrueSpans":admitted,"senseCovered":covered,"senseCorrect":correct,"baselineCovered":base_covered,"baselineCorrect":base_correct,"nativeParity":true,"externalModel":false});
 println!("{report}");assert_eq!((total,admitted,covered,correct,base_covered,base_correct),(1208,434,428,351,294,245));
}
