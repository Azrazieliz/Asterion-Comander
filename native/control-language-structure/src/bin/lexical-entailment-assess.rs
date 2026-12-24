use control_language_structure::{embedded,lexical_entailment,lexical_knowledge};
use serde_json::{json,Value};use std::{io::{self,BufRead,Write},sync::atomic::AtomicBool};
fn main(){
 let memory=std::env::args().nth(1).unwrap().parse::<u64>().unwrap();let c=AtomicBool::new(false);let model=embedded::model(memory).unwrap();let mut bank=lexical_knowledge::Bank::new(memory/2);
 let mut output=io::BufWriter::new(io::stdout().lock());
 for line in io::stdin().lock().lines(){let r:Value=serde_json::from_str(&line.unwrap()).unwrap();let result=match(lexical_entailment::parse(model,r["premise"].as_str().unwrap(),memory/2,&c),lexical_entailment::parse(model,r["hypothesis"].as_str().unwrap(),memory/2,&c)){
  (Ok(a),Ok(b))=>lexical_entailment::compare(&a,&b,&mut bank,&c).unwrap_or_else(|e|json!({"strict":"unresolved","contextual":"unresolved","error":e})),
  _=>json!({"strict":"unresolved","contextual":"unresolved","error":"dependency parse unavailable"}),
 };writeln!(output,"{}",json!({"id":r["id"],"result":result})).unwrap();}
}
