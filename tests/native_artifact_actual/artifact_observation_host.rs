#[path="../../native/control-intelligence/src/cognition/artifact_evidence.rs"]mod artifact_evidence;
use serde_json::{json,Value};use std::io::{BufRead,Write};use std::sync::atomic::AtomicBool;
fn main(){let cancel=AtomicBool::new(false);for line in std::io::stdin().lock().lines(){let request:Value=serde_json::from_str(&line.unwrap()).unwrap();let reply=match artifact_evidence::execute(&request,&cancel){Ok(v)=>json!({"ok":true,"result":v}),Err(e)=>json!({"ok":false,"error":e})};println!("{}",serde_json::to_string(&reply).unwrap());std::io::stdout().flush().unwrap();}}
