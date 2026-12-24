#[path="../../native/control-intelligence/src/cognition/integration_office.rs"]mod integration_office;
#[path="../../native/control-intelligence/src/cognition/relational_observation.rs"]mod relational_observation;
#[path="../../native/control-intelligence/src/cognition/office_observation.rs"]mod office_observation;
use serde_json::{json,Value};use std::io::{BufRead,Write};use std::sync::atomic::AtomicBool;
fn main(){let cancel=AtomicBool::new(false);for line in std::io::stdin().lock().lines(){let request:Value=serde_json::from_str(&line.unwrap()).unwrap();let reply=match office_observation::execute(&request,&cancel){Ok(v)=>json!({"ok":true,"result":v}),Err(e)=>json!({"ok":false,"error":e})};println!("{}",serde_json::to_string(&reply).unwrap());std::io::stdout().flush().unwrap();}}
