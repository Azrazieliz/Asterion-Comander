//! Native candidate arbitration inference from exact retained model bytes.
//! Raw text is ranked by owned learned source models, not translated into
//! verified world facts or automatically installed as a global successor.
use serde_json::Value;
use std::sync::atomic::{AtomicBool,Ordering};
pub(super) fn query(q:&Value,c:&AtomicBool)->Result<Value,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: native expert arbitration ranking".into());}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
 let held=super::engineering::resident_bytes(q)?.saturating_mul(3).saturating_add(64<<20);
 let models=q["expertModelJson"].as_array().filter(|v|v.len()==3).ok_or("E_INPUT: three exact retained native model source byte strings")?;
 let raw=|i:usize|models[i].as_str().map(str::as_bytes).ok_or("E_INPUT: original native expert model bytes");
 let receipt=q["arbitrationJson"].as_str().ok_or("E_INPUT: original frozen arbitration receipt bytes")?;
 let premise=q["premise"].as_str().ok_or("E_INPUT: original premise text")?;let hypothesis=q["hypothesis"].as_str().ok_or("E_INPUT: original hypothesis text")?;
 let token_count=|v:&str|v.split(|c:char|!c.is_alphanumeric()&&c!='\'').filter(|v|!v.is_empty()).count()as u64;
 let p=token_count(premise);let h=token_count(hypothesis);
 let need=held.saturating_add(p.saturating_mul(h).saturating_mul(16)).saturating_add(p.saturating_add(h).saturating_mul(72*24));
 if memory<need{return Err(format!("E_RESOURCE: native original arbitration physical source requires {need} bytes"));}
 let experts=control_language_structure::expert_arbitration::Experts::load_raw([raw(0)?,raw(1)?,raw(2)?])?;
 control_language_structure::expert_arbitration::rank_frozen(&experts,receipt.as_bytes(),premise,hypothesis)
}
