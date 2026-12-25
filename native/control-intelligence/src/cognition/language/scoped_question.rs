//! Seed the existing document-question machine from already acquired native
//! hypotheses, not a synthetic concatenation with invented source offsets.
//! Internal only: the caller verifies original identity, spans and receipts.
use serde_json::{Value,json};
use crate::cognition::semantic::{Fact,Rule,Epistemic,ReasonState};
pub(crate) const KIND:&str="asterion.control.document-question/1";
pub(crate) const DOMAIN:&str="control-document-question-checkpoint";
fn digest(d:&str,v:&Value)->Result<String,String>{asterion_store::operative::digest(d,v).map_err(|e|e.to_string())}
pub(crate) fn seed(original:&str,language:&Value,model:&Value,scope:&Value,leaves:&[Value])->Result<Value,String>{
 if original.trim().is_empty()||!model["revision"].is_string()||leaves.len()>4096{return Err("E_TYPE: original pooled question scope".into());}
 let mut facts=Vec::new();let mut rules=Vec::new();for row in leaves{let h=row["hypothesis"].clone();match row["kind"].as_str(){
 Some("fact")=>{let f:Fact=serde_json::from_value(h).map_err(|e|e.to_string())?;if f.epistemic!=Epistemic::Hypothesis{return Err("E_SCOPE: original fact is not conditional".into());}facts.push(f);},
 Some("rule")=>{let r:Rule=serde_json::from_value(h).map_err(|e|e.to_string())?;if r.epistemic!=Epistemic::Hypothesis{return Err("E_SCOPE: original rule is not conditional".into());}rules.push(r);},
 _=>return Err("E_TYPE: original pooled evidence leaf".into())}}
 let roots=scope["originals"].as_array().ok_or("E_TYPE: original source identities")?.iter().map(|r|r["sourceRoot"].clone()).collect::<Vec<_>>();
 let question_source=format!("local-research-question:{}",digest("control.source-scope.original-question",&json!([scope,original]))?);
 let pin=digest("control.source-scope.original-manifest",scope)?;
 let state=json!({"schema":KIND,"inputPins":{"question":digest("control-document-question-input",&json!(original))?,"questionSource":digest("control-document-question-input",&json!(question_source))?},
 "source":null,"question":original,"questionSource":question_source,"questionLanguage":language,"time":null,"phase":"interpret","pending":null,"document":{"sourceRoots":roots,"sourceScopeDigest":pin,"model":model},"knowledge":ReasonState::new(facts,rules)?,"meaning":null,"interpretations":null,"answer":null,"work":0,"blocker":null});
 Ok(json!({"schema":KIND,"digest":digest(DOMAIN,&state)?,"state":state}))
}

/// Re-enter the standard reason/verify/query phases after the original chart
/// abstained. The caller supplies only an independently formed scoped reading.
pub(crate) fn apply_reading(cp:&Value,reading:&Value)->Result<Value,String>{
 let mut s=cp["state"].clone();if cp["schema"]!=KIND||cp["digest"]!=digest(DOMAIN,&s)?||s["phase"]!="blocked"||s["blocker"]["kind"]!="unresolved-or-nonquery-meaning"||reading["originalSha256"]!=asterion_store::persistence::hash(s["question"].as_str().ok_or("E_TYPE: original question")?.as_bytes())||reading["completeTokenCoverage"]!=true||reading["meaning"]["act"]!="query"{return Err("E_EVIDENCE: original scoped question recovery lacks complete grounded reading".into());}
 s["phase"]=json!("reason");s["meaning"]=reading["meaning"].clone();s["interpretations"]=json!([reading]);s["pending"]=Value::Null;s["blocker"]=Value::Null;Ok(json!({"schema":KIND,"digest":digest(DOMAIN,&s)?,"state":s}))
}
