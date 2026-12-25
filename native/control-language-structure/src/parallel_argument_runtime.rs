//! Look up independently matched participants from actual original bilingual
//! passages. These are source occurrences, not a universal mapping for every
//! argument of this verb in every context.
use serde_json::{json,Value};use std::sync::OnceLock;
const SOURCE:&[u8]=include_bytes!("../assets/native-parallel-argument-examples.json");
static BANK:OnceLock<Result<Value,String>>=OnceLock::new();
pub fn lookup(language:&str,source:&str,target:&str,grant:u64)->Result<Option<Value>,String>{
 if !matches!(language,"fr"|"de"|"ja")||source.is_empty()||target.is_empty()||source.len()>256||target.len()>256{return Ok(None);}
 if grant<(SOURCE.len()as u64).saturating_mul(16).saturating_add(1<<20){return Err("E_RESOURCE: original bilingual participant evidence".into());}
 let b=BANK.get_or_init(||serde_json::from_slice::<Value>(SOURCE).map_err(|e|e.to_string()).and_then(|v|{
  if v["schema"]!="asterion.control.passage-anchored-original-argument-bank/1"||v["knownExamplesDoNotProveNewContext"]!=true{return Err("E_INTEGRITY: original parallel argument pack".into());}Ok(v)
 })).as_ref().map_err(Clone::clone)?;
 let pair=&b["byLanguage"][language][source.to_lowercase().trim()][target.to_lowercase().trim()];if !pair.is_object(){return Ok(None);}
 Ok(Some(json!({"schema":"asterion.control.actual-parallel-argument-occurrences/1","sourceLanguage":language,"targetLanguage":"en","observedSourcePredicate":source,"observedTargetPredicate":target,"actualSourceExamples":pair,"originalSourceAttribution":b["originalSourceAttribution"][language],"originalEnglishDictionarySha256":b["originalEnglishDictionarySha256"],"interlingualSourcePack":b["interlingualSourcePack"],"sourceRolesComparedOnlyAfterParticipantIdentity":true,"unmatchedSlotsAreNotNegativeFacts":true,"sameRolesOrSenseInCurrentUtteranceEstablished":false,"unconditionalTranslationQualified":false,"externalEffectsAuthorized":false})))
}
