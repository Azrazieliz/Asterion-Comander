use control_language_structure::{embedded,proposition_pair};
use serde_json::{json,Value};
use std::{io::{self,BufRead,Write},collections::BTreeMap,sync::{Arc,atomic::AtomicBool}};
fn main(){
 let memory=std::env::args().nth(1).unwrap().parse::<u64>().unwrap();let c=AtomicBool::new(false);let model=embedded::model(memory).unwrap();
 let mut cache=BTreeMap::<String,Arc<Option<proposition_pair::Proposition>>>::new();let mut output=io::BufWriter::new(io::stdout().lock());
 for line in io::stdin().lock().lines(){let r:Value=serde_json::from_str(&line.unwrap()).unwrap();let mut parse=|text:&str|{
  if let Some(v)=cache.get(text){return v.clone();}
  let v=Arc::new(proposition_pair::analyze(model,text,memory,&c).unwrap_or(None));
  // Original sentences vary in size; cap retained storage by estimated source
  // and graph allocations rather than an arbitrary accepted sentence count.
  if cache.len().saturating_mul(4096)<(memory/4)as usize{cache.insert(text.into(),v.clone());}v
 };
 let a=parse(r["premise"].as_str().unwrap());let b=parse(r["hypothesis"].as_str().unwrap());let v=proposition_pair::compare(a.as_ref().as_ref(),b.as_ref().as_ref());
 writeln!(output,"{}",json!({"id":r["id"],"result":v})).unwrap();
 }
}
