use control_language_structure::contextual_sense::Bank;
use serde_json::{json,Value};use std::{io::{BufRead,BufReader},fs::File,sync::atomic::AtomicBool};
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let cancel=AtomicBool::new(false);let mut bank=Bank::new(768<<20);let(mut total,mut covered,mut correct,mut baseline,mut original_covered)=(0,0,0,0,0);
 for line in BufReader::new(File::open(&args[1]).unwrap()).lines(){
  let row:Value=serde_json::from_str(&line.unwrap()).unwrap();let words:Vec<String>=serde_json::from_value(row["words"].clone()).unwrap();
  let lemma=row["lemma"].as_str().unwrap();let pos=row["pos"].as_str().unwrap();let target=row["target"].as_u64().unwrap()as usize;
  let prior=bank.rank_incumbent(lemma,pos,&words,target,&cancel).unwrap();
  let r=bank.rank(lemma,pos,&words,target,&cancel).unwrap();
  total+=1;if prior["state"]=="ranked"{original_covered+=1;if prior["rankings"][0]["synset"]==row["synset"]{baseline+=1;}}
  if r["state"]!="ranked"{continue;}covered+=1;let values=r["rankings"].as_array().unwrap();if values[0]["synset"]==row["synset"]{correct+=1;}
 }
 let result=json!({"held":total,"covered":covered,"correct":correct,"incumbentCoverage":original_covered,"incumbentCorrect":baseline,
  "packedRuntimeParity":total==16906&&covered==16906&&correct==12524&&baseline==11429&&original_covered==15898});
 println!("{result}");assert_eq!(result["packedRuntimeParity"],true);
}
