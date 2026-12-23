use control_language_structure::contextual_sense::Bank;
use serde_json::{json,Value};use std::{io::{BufRead,BufReader},fs::File,sync::atomic::AtomicBool};
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let cancel=AtomicBool::new(false);let mut bank=Bank::new(512<<20);let(mut total,mut covered,mut correct,mut baseline)=(0,0,0,0);
 for line in BufReader::new(File::open(&args[1]).unwrap()).lines(){
  let row:Value=serde_json::from_str(&line.unwrap()).unwrap();let words:Vec<String>=serde_json::from_value(row["words"].clone()).unwrap();
  let r=bank.rank(row["lemma"].as_str().unwrap(),row["pos"].as_str().unwrap(),&words,row["target"].as_u64().unwrap()as usize,&cancel).unwrap();
  total+=1;if r["state"]!="ranked"{continue;}covered+=1;let values=r["rankings"].as_array().unwrap();if values[0]["synset"]==row["synset"]{correct+=1;}
  if values.iter().max_by(|a,b|a["fitAnnotations"].as_u64().cmp(&b["fitAnnotations"].as_u64()).then_with(||b["synset"].as_str().cmp(&a["synset"].as_str()))).is_some_and(|x|x["synset"]==row["synset"]){baseline+=1;}
 }
 let result=json!({"held":total,"covered":covered,"correct":correct,"baseline":baseline,"packedRuntimeParity":total==16906&&covered==15898&&correct==11429&&baseline==11125});
 println!("{result}");assert_eq!(result["packedRuntimeParity"],true);
}
