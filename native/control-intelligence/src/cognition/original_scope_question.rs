//! Answer the actual private research question against the acquired corpus,
//! not whichever relation has the most lexical overlap. The original source
//! documents retain separate identities. No fetch/worker/effects on this path.
use super::{private_study_sources,research_source_proof,language,source_rows,validate_private,pin,field,stop};
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::AtomicBool;
type R<T>=Result<T,String>;
#[path="research_question_roles.rs"]mod roles;
const KIND:&str="asterion.control.private-research-question-cursor/1";
fn seal(body:Value)->R<Value>{Ok(json!({"schema":KIND,"digest":pin("control.private-research.question",&body)?,"body":body}))}
pub(in crate::cognition) fn begin(q:&Value,c:&AtomicBool)->R<Value>{
 stop(c)?;let research=&q["research"];validate_private(q,research)?;
 // Existing already settled pre-upgrade studies can still be validated, but
 // cannot supply complete original conditional leaves without rereading.
 if research["originalQuestionLeaves"].is_null(){return Ok(json!({"state":"verified-private-original-study","publicationAuthorized":false,"externalEffectsAuthorized":false}));}
 let receipts=q["observations"].as_array().ok_or("E_TYPE: captured originals")?;let (public,_)=source_rows(receipts)?;let pd:Vec<_>=receipts.iter().map(|r|r.get("observation").unwrap_or(r)["payloadSha256"].clone()).collect();let (sources,_,study)=private_study_sources::combine(q,&public,&pd)?;
 let leaves=research["originalQuestionLeaves"].as_array().filter(|a|a.len()<=4096).ok_or("E_RESOURCE: original question leaf extent")?;research_source_proof::checked_leaves(&sources,leaves)?;
 if q["objective"]!=research["originalObjective"]{return Err("E_SCOPE: original private question changed".into());}let original=field(q,"objective")?;
 let originals=sources.iter().map(|s|json!({"sourceRoot":s["sourceRoot"],"sourceRevision":s["sourceRevision"],"sourceSha256":s["sourceSha256"],"receiptSha256":s["receiptSha256"],"url":s["url"]})).collect::<Vec<_>>();
 let scope=json!({"originals":originals,"study":study,"ownerReview":q["localStudy"],"originalQuestion":original,"acquiredLeavesDigest":pin("control.private-research.original-query-leaves",&research["originalQuestionLeaves"])?});
 let model=if !q["model"].is_null(){q["model"].clone()}else{language::execute_cancelable(&json!({"operation":"cognition.language.bootstrap"}),c)?["model"].clone()};
 if model["revision"]!=research["originalQuestionModelRevision"]||research["originalQuestionLanguage"].as_str().is_none(){return Err("E_REVISION: acquired original language model or language is no longer available".into());}
 let child=language::scoped_question::seed(original,&research["originalQuestionLanguage"],&model,&scope,leaves)?;
 let manifest=leaves.iter().map(|r|json!({"leaf":r["hypothesis"]["id"],"sourceRoot":r["sourceRoot"],"kind":r["kind"],"sourceSpan":r["sourceSpan"],"originalSpan":r["originalSpan"],"receiptSha256":r["receiptSha256"]})).collect::<Vec<_>>();
 Ok(json!({"state":"verified-private-original-study","questionCheckpoint":seal(json!({"scope":scope,"witnesses":manifest,"child":child}))?,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
fn evidence_ids(v:&Value,out:&mut BTreeSet<String>){match v{Value::Array(a)=>for i in a{evidence_ids(i,out)},Value::Object(o)=>{if let Some(id)=v["belief"].as_str(){out.insert(id.to_owned());}for i in o.values(){evidence_ids(i,out);}},_=>{}}}
pub(in crate::cognition) fn step(q:&Value,c:&AtomicBool)->R<Value>{
 stop(c)?;let cp=&q["checkpoint"];let mut body=cp["body"].clone();if cp["schema"]!=KIND||cp["digest"]!=pin("control.private-research.question",&body)?||q["objective"]!=body["scope"]["originalQuestion"]||q["localStudy"]!=body["scope"]["ownerReview"]{return Err("E_SCOPE: private original question scope changed".into());}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let held=super::engineering::resident_bytes(&body)?.saturating_mul(2);let Some(remaining)=memory.checked_sub(held).filter(|n|*n>0)else{return Ok(json!({"state":"suspended","checkpoint":cp,"blocker":{"kind":"memory","minimumMemoryBytes":held.saturating_add(1)},"workThisGrant":0,"externalEffectsAuthorized":false}));};
 let child=body["child"].take();let r=language::execute_cancelable(&json!({"operation":"cognition.language.document.question","checkpoint":child,"question":q["objective"],"grant":{"work":q["grant"]["work"].as_u64().unwrap_or(10000),"memoryBytes":remaining}}),c)?;
 if r["state"]=="suspended"{body["child"]=r["checkpoint"].clone();let mut b=r["blocker"].clone();if let Some(n)=b["minimumMemoryBytes"].as_u64(){b["minimumMemoryBytes"]=json!(n.saturating_add(held));}return Ok(json!({"state":"suspended","checkpoint":seal(body)?,"blocker":b,"progress":r["progress"],"externalEffectsAuthorized":false}));}
 if r["state"]=="blocked"&&r["blocker"]["kind"]=="unresolved-or-nonquery-meaning"&&r["checkpoint"]["state"]["questionLanguage"]=="en"&&body["scopedRoleReading"].is_null(){
  let text=field(q,"objective")?;let graph=language::execute_cancelable(&json!({"operation":"cognition.language.general_structure","text":text,"language":"en","grant":{"memoryBytes":remaining}}),c)?;
  if let Some(reading)=roles::read(text,&graph,&r["checkpoint"]["state"]["knowledge"]){body["child"]=language::scoped_question::apply_reading(&r["checkpoint"],&reading)?;body["scopedRoleReading"]=reading;return Ok(json!({"state":"suspended","checkpoint":seal(body)?,"progress":r["progress"],"externalEffectsAuthorized":false}));}
 }
 let completed=r["state"]=="completed"&&r["complete"]==true&&r["proofReplayCompleted"]==true&&r["meaning"]["act"]=="query"&&r["answer"]["closureComplete"]==true&&r["externalEffectsAuthorized"]==false&&r["answer"]["sourceTruthIndependentlyEstablished"]==false;
 if !completed&&r["state"]!="blocked"{return Err("E_EVIDENCE: original question solver did not reach a verified answer or explicit blocker".into());}
 let answer=if completed{r["answer"].clone()}else{Value::Null};let mut used=BTreeSet::new();evidence_ids(&answer,&mut used);
 let labels=body["scope"]["originals"].as_array().unwrap().iter().map(|v|(&v["sourceRoot"],&v["url"])).collect::<Vec<_>>();
 let ws=body["witnesses"].as_array().ok_or("E_TYPE: original witness map")?.iter().map(|w|Ok((field(w,"leaf")?,w))).collect::<R<BTreeMap<_,_>>>()?;
 let mut proofs=Vec::new();for b in r["checkpoint"]["state"]["knowledge"]["beliefs"].as_array().into_iter().flatten(){let Some(id)=b["id"].as_str()else{continue};if !used.remove(id){continue;}let mut originals=Vec::new();for leaf in b["bases"].as_array().into_iter().flatten().chain(b["rules_used"].as_array().into_iter().flatten()){let w=ws.get(leaf.as_str().ok_or("E_TYPE: original question witness")?).ok_or("E_SCOPE: question answer requires unselected source")?;let mut w=(*w).clone();w["url"]=(*labels.iter().find(|(root,_)|**root==w["sourceRoot"]).ok_or("E_EVIDENCE: missing original label")?.1).clone();originals.push(w);}if originals.is_empty(){return Err("E_EVIDENCE: unsupported answer belief".into());}proofs.push(json!({"belief":id,"atom":b["atom"],"originalSupports":originals}));}
 if !used.is_empty(){return Err("E_EVIDENCE: answer belief missing from verified closure".into());}
 let opposite=answer["conditionalSolutions"].as_array().into_iter().flatten().any(|s|s["contraryEvidence"].as_array().is_some_and(|a|!a.is_empty()));
 // In a closed one-relation query a sole contrary original is evidence
 // against the asked polarity, not conditional support from an empty join.
 let one_negative=answer["conjuncts"].as_array().is_some_and(|a|a.len()==1&&a[0]["query"]["arguments"].as_array().is_some_and(|args|args.iter().all(|x|x.is_string()||x.is_boolean()||x.is_number()))&&a[0]["conditional"].as_array().is_some_and(|r|!r.is_empty()&&r.iter().all(|c|c["supportsRequestedPolarity"]==false)));
 Ok(json!({"state":"completed-private-scope-question","schema":"asterion.control.original-scoped-research-answer/1","originalQuestion":q["objective"],"parsedMeaning":r["meaning"],"sourceGroundedRoleReading":body["scopedRoleReading"],"answer":answer,"status":if !completed{"unresolved-question"}else if opposite{"opposing-source-evidence"}else if one_negative{"contrary-source-only"}else{r["answer"]["status"].as_str().unwrap_or("unknown")},"verifiedBeliefOriginals":proofs,"proofReplayCompleted":completed,"sourceScopeDigest":pin("control.source-scope.original-manifest",&body["scope"])?,"sourceTruthIndependentlyEstablished":false,"naturalLanguageEquivalenceIndependentlyEstablished":false,"worldTruthEstablished":false,"absenceIsFalse":false,"completeObjective":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"additionalFetchAuthorized":false}))
}
