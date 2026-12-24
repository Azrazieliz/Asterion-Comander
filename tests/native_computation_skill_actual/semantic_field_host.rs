use serde_json::{json,Value};use std::collections::BTreeMap;use std::sync::atomic::{AtomicBool,Ordering};
fn parts(path:&str)->Result<Vec<String>,String>{if !path.starts_with('/'){return Err("E_TYPE: path".into());}Ok(path[1..].split('/').map(|s|s.replace("~1","/").replace("~0","~")).collect())}
fn pin(domain:&str,v:&Value)->Result<String,String>{asterion_store::operative::digest(domain,v).map_err(|e|e.to_string())}
fn stop(cancel:&AtomicBool)->Result<(),String>{if cancel.load(Ordering::Acquire){Err("E_CANCELLED".into())}else{Ok(())}}
#[path="../../native/control-intelligence/src/cognition/hybrid_semantic_fields.rs"]mod hybrid_semantic_fields;
fn main(){let fields=BTreeMap::from([("/revisionNumber".into(),json!({"kind":"integer"})),("/serialNumber".into(),json!({"kind":"integer"})),("/capacity".into(),json!({"kind":"integer"}))]);let c=AtomicBool::new(false);let r=hybrid_semantic_fields::select("version number",&fields,768<<20,&c).unwrap().expect("unique original-source meaning transfer");assert_eq!(r["path"],"/revisionNumber");assert_eq!(r["independentSemanticEquivalenceEstablished"],false);println!("{}",serde_json::to_string(&r).unwrap());}
