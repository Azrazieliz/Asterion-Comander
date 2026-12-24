//! Meaning-to-field selection over actual common typed paths. No field name
//! is invented. Activate semantic evidence only for a unique candidate after
//! direct identity matching failed, using the same local document objective
//! interpreter that selects other live Control capabilities.
use serde_json::{json,Value};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use super::{parts,pin,stop};
fn words(key:&str)->String{let mut out=String::new();let mut lower=false;for c in key.chars(){if c.is_alphanumeric(){if c.is_uppercase()&&lower{out.push(' ');}for lc in c.to_lowercase(){out.push(lc);}lower=c.is_lowercase()||c.is_numeric();}else{if !out.ends_with(' '){out.push(' ');}lower=false;}}out}
pub(super) fn select(meaning:&str,common:&BTreeMap<String,Value>,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if common.is_empty()||meaning.trim().is_empty(){return Ok(None);}
 let mut candidates=Vec::new();let mut paths=BTreeMap::new();for(path,shape)in common{stop(cancel)?;let segments=parts(path)?;let Some(name)=segments.last()else{continue;};let id=pin("control.hybrid.semantic-field-path",&json!({"path":path,"shape":shape}))?;let title=words(name);let description=segments.iter().map(|k|words(k)).collect::<Vec<_>>().join(" ");
  paths.insert(id.clone(),path);candidates.push(json!({"id":id,"title":title,"description":format!("Actual observed record field {description}. Its typed value is {}.",shape["kind"].as_str().or_else(||shape["type"].as_str()).unwrap_or("an observed value")),"sourceKind":"actual-common-typed-field","inputFields":["objective"],"argumentContracts":[{"name":"objective","role":"original-user-meaning"}],"pure":true,"publicationAuthorized":false}));}
 if candidates.is_empty(){return Ok(None);}
 let model=control_language_structure::embedded::model(memory)?;let semantic=control_language_structure::embedded_semantic::model(model,memory)?;let boundary=control_language_structure::embedded_boundary::model(memory)?;
 let evidence=control_language_structure::objective::formulate_document(model,Some(semantic),Some(boundary),meaning,&candidates,memory,cancel)?;
 let mut scores=evidence["hypotheses"].as_array().cloned().unwrap_or_default();scores.retain(|v|v["primaryClauseCoverage"].as_u64().unwrap_or(0)>0&&v["score"].as_f64().unwrap_or(0.)>0.);scores.sort_by(|a,b|b["score"].as_f64().unwrap_or(0.).total_cmp(&a["score"].as_f64().unwrap_or(0.)));
 let Some(best)=scores.first()else{return Ok(None);};let score=best["score"].as_f64().unwrap_or(0.);if scores.get(1).is_some_and(|b|(score-b["score"].as_f64().unwrap_or(0.)).abs()<0.1){return Ok(None);}
 let Some(path)=best["capability"].as_str().and_then(|id|paths.get(id))else{return Ok(None);};Ok(Some(json!({"path":path,"originalMeaning":meaning,"typedCandidateCount":candidates.len(),"nativeSemanticEvidence":best,"independentSemanticEquivalenceEstablished":false,"inputValueFromActualObservationOnly":true})))
}
