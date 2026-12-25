//! Compact exact original-source case role profile; no external inference.
//! Full source profile is decoded only within its explicit memory bound.
use super::Result;
use serde_json::{json,Value};use sha2::{Digest,Sha256};use std::{io::Read,sync::OnceLock};
const PACKED:&[u8]=include_bytes!("../assets/native-ja-case-role-profile.json.gz");
const MANIFEST:&str=include_str!("../assets/native-ja-case-role-manifest.json");
const EVALUATION:&str=include_str!("../assets/native-ja-case-role-evaluation.json");
static BANK:OnceLock<Result<Value>>=OnceLock::new();
fn hash(data:&[u8])->String{format!("{:x}",Sha256::digest(data))}
pub fn get(memory:u64)->Result<&'static Value>{
 let m:Value=serde_json::from_str(MANIFEST).map_err(|e|e.to_string())?;
 let bytes=m["decodedBytes"].as_u64().ok_or("E_INTEGRITY: native case role profile size")?;
 let need=bytes.saturating_mul(9).saturating_add(4<<20);
 if memory<need{return Err(format!("E_RESOURCE: native original case-role profile requires {need} bytes"));}
 BANK.get_or_init(||{if m["packedSha256"]!=hash(PACKED)||m["independentEvaluationSha256"]!=hash(EVALUATION.as_bytes()){return Err("E_INTEGRITY: original native case-role source profile".into());}
 let mut raw=Vec::new();flate2::read::GzDecoder::new(PACKED).take(bytes+1).read_to_end(&mut raw).map_err(|e|e.to_string())?;
 if raw.len()as u64!=bytes||m["decodedSha256"]!=hash(&raw){return Err("E_INTEGRITY: decoded native case-role profile".into());}
 let p:Value=serde_json::from_slice(&raw).map_err(|e|e.to_string())?;
 if p["revision"]!=m["sourceProfileRevision"]||p["language"]!="ja"||p["externalModel"]!=false{return Err("E_INTEGRITY: original native case role revision".into());}Ok(p)
 }).as_ref().map_err(Clone::clone)
}
pub fn status()->Result<Value>{let m:Value=serde_json::from_str(MANIFEST).map_err(|e|e.to_string())?;let e:Value=serde_json::from_str(EVALUATION).map_err(|e|e.to_string())?;Ok(json!({"schema":"asterion.control.native-case-role-status/1","profile":m,"originalIndependentEvaluation":e,"loaded":BANK.get().is_some(),"externalModel":false,"generalLanguageQualified":false}))}
