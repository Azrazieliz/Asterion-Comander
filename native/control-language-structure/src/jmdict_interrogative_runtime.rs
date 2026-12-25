//! Runtime evidence is a projection of two independently attributed sources.
//! Held-out Japanese observations never select meanings or update the pack.
use serde_json::{json,Value};use std::sync::OnceLock;use sha2::{Digest,Sha256};
const DATA:&str=include_str!("../assets/jmdict-interrogative-witnesses.json");
static BANK:OnceLock<Result<Value,String>>=OnceLock::new();
fn bank()->Option<&'static Value>{BANK.get_or_init(||{
 let p:Value=serde_json::from_str(DATA).map_err(|e|e.to_string())?;
 if p["schema"]!="asterion.control.projected-source-interrogative-witnesses/1"||p["externalModel"]!=false||p["heldoutParametersUpdated"]!=false{return Err("E_INTEGRITY: original interrogative witness inventory".into());}
 let mut original=p.clone();original.as_object_mut().ok_or("E_INTEGRITY: source inventory root")?.remove("digest");
 if p["digest"]!=format!("{:x}",Sha256::digest(serde_json::to_vec(&original).map_err(|e|e.to_string())?)){return Err("E_INTEGRITY: source interrogative inventory altered".into());}Ok(p)
 }).as_ref().ok()}
/// Many dictionary words have other senses. A context cannot be made
/// unambiguous by dropping inconvenient evidence: only a single compatible
/// gloss is projected; original form, role and case all remain independent.
pub fn evidence(surface:&str,role:&str)->Option<Value>{
 if !matches!(role,"nsubj"|"obj"){return None;}let p=bank()?;let fit=p["forms"].get(surface)?;let senses=fit.as_array()?;
 let mut lemmas=std::collections::BTreeSet::new();let mut witnesses=vec![];
 for sense in senses{for g in sense["glosses"].as_array()?{let lemma=g["lemma"].as_str()?;lemmas.insert(lemma);if g["roles"][role].as_u64().unwrap_or(0)>=2{witnesses.push(json!({"entry":sense["entry"],"sense":sense["sense"],"gloss":lemma,"englishOriginalRoleWitnessCount":g["roles"][role],"englishOriginalRoleExampleIds":g["examples"][role]}));}}}
 if lemmas.len()!=1||witnesses.is_empty(){return None;}
 Some(json!({"originalJapaneseForm":surface,"caseRole":role,"independentSourceSenses":witnesses,"jmdictAcquisitionRevision":p["jmdictAcquisitionRevision"],"englishSourceSha256":p["englishSourceSha256"],"lexicalCandidateNotStandaloneMeaning":true,"heldoutUsedForInference":false}))
}
pub fn has_candidate(surface:&str)->bool{bank().and_then(|b|b["forms"].get(surface)).is_some()}
