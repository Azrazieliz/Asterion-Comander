#[path="../../native/control-intelligence/src/cognition/parallel_objective_supervisor.rs"]mod parallel_objective_supervisor;
use serde_json::{json,Value};use std::io::{BufRead,Write};use std::sync::atomic::AtomicBool;
fn main(){let c=AtomicBool::new(false);for l in std::io::stdin().lock().lines(){let request:Value=serde_json::from_str(&l.unwrap()).unwrap();let reply=match parallel_objective_supervisor::execute(&request,&c){Ok(v)=>json!({"ok":true,"result":v}),Err(e)=>json!({"ok":false,"error":e})};println!("{}",serde_json::to_string(&reply).unwrap());std::io::stdout().flush().unwrap();}}
