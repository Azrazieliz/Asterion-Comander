use control_language_structure::expert_arbitration::{Experts,rank_frozen};
use serde_json::{json,Value};use std::{fs,io::{self,BufRead,Write}};
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let experts=Experts::load(&args[1..4]);let receipt=fs::read(&args[4]).unwrap();
 for line in io::stdin().lock().lines(){let r:Value=serde_json::from_str(&line.unwrap()).unwrap();let result=rank_frozen(&experts,&receipt,r["premise"].as_str().unwrap(),r["hypothesis"].as_str().unwrap());println!("{}",match result{Ok(v)=>json!({"ok":true,"id":r["id"],"result":v}),Err(e)=>json!({"ok":false,"id":r["id"],"error":e})});io::stdout().flush().unwrap();}
}
