//! Preserve an actual compiler diagnostic -> exact isolated edit -> later
//! successful worker outcome edge. A proposed compiler suggestion is not
//! itself competence; the edge becomes source learning evidence only after
//! the very next distinct actual compilation and original independent
//! acceptance. Existing host authentication remains required.
use super::{adapter,digest};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
type R<T>=Result<T,String>;
fn hex(v:&Value)->bool{v.as_str().is_some_and(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit()))}
pub(super) fn proposed(generation:u64,normalized:&Value,repaired:&Value,prior:&Value)->R<Option<Value>>{
 if prior["compilerExitCode"].as_i64().is_none_or(|v|v==0)||!hex(&prior["workerReceiptSha256"])||!hex(&prior["approvedPlanSha256"]){return Ok(None);}
 if repaired["originalSourceManifest"]!=prior["sourceManifest"]||normalized["exactSourceManifest"]!=prior["sourceManifest"]{return Err("E_INTEGRITY: compiler revision original source manifest changed".into());}
 let Some(files)=repaired["actualSourceTransaction"].as_array().filter(|a|!a.is_empty()&&a.len()<=16)else{return Ok(None);};
 let Some(edits)=repaired["exactSourceExpressionEdits"].as_array().filter(|a|!a.is_empty()&&a.len()<=32)else{return Ok(None);};
 let bytes=files.iter().map(|r|r["beforeSource"].as_str().map_or(0,str::len)+r["afterSource"].as_str().map_or(0,str::len)).sum::<usize>();
 if bytes>128*1024||normalized.to_string().len()>64*1024{return Ok(None);}
 // Retain original diagnostic/source evidence, not compiler-derived output
 // guesses or candidate acceptance results.
 let edge=json!({"schema":"asterion.control.pending-actual-compiler-revision-edge/1","fromGeneration":generation,
   "actualPriorFailedWorkerReceiptSha256":prior["workerReceiptSha256"],"actualPriorApprovedPlanSha256":prior["approvedPlanSha256"],
   "actualPriorCompilerExitCode":prior["compilerExitCode"],"actualPriorWorkerProfileSha256":prior["workerProfileSha256"],
   "beforeSourceManifest":repaired["originalSourceManifest"],"afterSourceManifest":repaired["candidateSourceManifest"],
   "actualOriginalCompilerDiagnostics":normalized,"actualSourceTransaction":files,"exactSourceExpressionEdits":edits,
   "frozenSourceEditDigest":repaired["frozenCandidateDigest"],"actualSuccessfulCompilerRevisionEstablished":false,"externalEffectsAuthorized":false});
 Ok(Some(json!({"body":edge,"digest":digest("control.pending-actual-compiler-revision-edge",&edge)?})))
}
pub(super) fn qualified(plan:&Value,body:&Value,current:&BTreeMap<String,String>,history:&[Value],independent_witnesses:&BTreeMap<String,String>,matched:&BTreeSet<String>,acceptance_exit:&Value)->R<Option<Value>>{
 let edge=&body["pendingActualCompilerRevisionEdge"];
 if edge.is_null(){return Ok(None);}
 let b=&edge["body"];
 if b["schema"]!="asterion.control.pending-actual-compiler-revision-edge/1"||edge["digest"]!=digest("control.pending-actual-compiler-revision-edge",b)?{return Err("E_INTEGRITY: exact pending observed compiler revision changed".into());}
 let [..,prior,now]=history else{return Ok(None);};
 let generation=body["generation"].as_u64().ok_or("E_SCOPE: compiler revision generation")?;
 if b["fromGeneration"].as_u64().and_then(|v|v.checked_add(1))!=Some(generation)||now["generation"]!=generation||
    prior["generation"]!=b["fromGeneration"]||prior["workerReceiptSha256"]!=b["actualPriorFailedWorkerReceiptSha256"]||
    prior["approvedPlanSha256"]!=b["actualPriorApprovedPlanSha256"]||prior["compilerExitCode"]!=b["actualPriorCompilerExitCode"]||
    prior["compilerExitCode"].as_i64().is_none_or(|v|v==0)||now["compilerExitCode"]!=0||acceptance_exit.as_i64()!=Some(0)||
    now["workerReceiptSha256"]==prior["workerReceiptSha256"]||!hex(&now["workerReceiptSha256"])||
    now["workerProfileSha256"]!=prior["workerProfileSha256"]||now["workerImageDigest"]!=prior["workerImageDigest"]||now["workerImageDigest"].as_str().is_none_or(str::is_empty)||now["approvedPlanSha256"]!=plan["planSha256"]||
    prior["sourceManifest"]!=b["beforeSourceManifest"]||now["sourceManifest"]!=b["afterSourceManifest"]||
    body["candidateSourceManifest"]!=b["afterSourceManifest"]||body["sourceRepairDigest"]!=b["frozenSourceEditDigest"]{return Ok(None);}
 if matched.is_empty()||independent_witnesses.is_empty()||now["actualReportedProbeObservations"].as_array().is_none_or(|a|a.is_empty()||a.iter().any(|r|r["matched"]!=true)){return Ok(None);}
 let Some(probes)=body["independentProbePlan"].as_array()else{return Ok(None);};
 if probes.len()!=matched.len()||probes.iter().any(|p|{
  let e=&p["body"]["originalEvidence"];
  p["id"].as_str().is_none_or(|id|!matched.contains(id))||e["sourceRoot"].as_str().zip(e["sourceSha256"].as_str()).is_none_or(|(root,pin)|independent_witnesses.get(root).map(String::as_str)!=Some(pin))
 }){return Ok(None);}
 let before=b["beforeSourceManifest"].as_object().ok_or("E_SCOPE: actual original compiler revision manifest")?;
 let after=b["afterSourceManifest"].as_object().ok_or("E_SCOPE: actual candidate compiler revision manifest")?;
 if before.keys().ne(after.keys())||adapter::manifest(current)!=after.iter().map(|(k,v)|(k.clone(),v.as_str().unwrap_or("").to_owned())).collect::<BTreeMap<_,_>>(){return Ok(None);}
 let changed=before.iter().filter(|(k,v)|after.get(*k)!=Some(*v)).map(|(k,_)|k.as_str()).collect::<BTreeSet<_>>();
 let files=b["actualSourceTransaction"].as_array().ok_or("E_SCOPE: exact compiler revision transaction")?;
 let mut covered=BTreeSet::new();
 for f in files{
  let Some(path)=f["path"].as_str()else{return Ok(None);};let Some(a)=f["beforeSource"].as_str()else{return Ok(None);};let Some(z)=f["afterSource"].as_str()else{return Ok(None);};
  if !covered.insert(path)||before.get(path)!=Some(&f["beforeSha256"])||after.get(path)!=Some(&f["afterSha256"])||
     f["beforeSha256"]!=adapter::sha(a)||f["afterSha256"]!=adapter::sha(z)||current.get(path).map(String::as_str)!=Some(z){return Err("E_INTEGRITY: actual adjacent compiler revision source bytes changed".into());}
 }
 if changed!=covered{return Err("E_INTEGRITY: actual adjacent compiler revision omitted changed source units".into());}
 let content=json!({"schema":"asterion.control.actual-qualified-compiler-revision-experience/1","pendingRevisionEdge":edge,
   "actualOriginalObjectiveSha256":body["originalObjectiveSha256"],"actualBeforeWorkerReceipt":prior,"actualAfterWorkerReceipt":now,
   "actualIndependentOriginalSourceWitnesses":independent_witnesses,"actualOriginalMatchedProbeIds":matched,"actualIndependentAcceptanceCompilerExitCode":acceptance_exit,
   "actualAdjacentCompilerFailureToSuccessObserved":true,"actualOriginalIndependentBehaviorChecksAllMatched":true,
   "actualHostAuthenticationEstablishedByNative":false,"requiresExactPriorAndCurrentHostWorkerReceiptAuthentication":true,
   "independentDestinationRepairQualificationEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"productionActivationAuthorized":false});
 Ok(Some(json!({"body":content,"digest":digest("control.actual-qualified-compiler-revision-experience",&content)?})))
}
