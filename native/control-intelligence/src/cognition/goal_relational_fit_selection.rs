//! Direct fit-only competition of source-proven whole conditional native
//! computations. A previously learned concept's actual new role-adapted
//! executable can solve a current objective without rebuilding it from
//! fragments. Renewable actual native execution compares candidates before
//! the existing protected independent outcome evaluator opens.
use super::{sha,R,engineering};
use crate::cognition::continuation;
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool,Ordering};
const SCHEMA:&str="asterion.control.actual-relational-native-fit-selection/1";

fn report(state:&Value,extent:usize)->Value{json!({"actualOriginalRelationalProgramCandidateCount":extent,"actualCompletedCandidateCount":state["at"],"actualOriginalFitMatchingCandidateCount":state["matched"],"actualOriginalFitContradictedCandidateCount":state["contradicted"],"actualBestCompleteOriginalFitProgramContentSha256":state["best"]["programContentSha256"],"actualBestCompleteOriginalFitNativeSteps":state["best"]["actualFitSteps"],"actualBestCompleteOriginalFitPrimitiveWork":state["best"]["actualFitPrimitiveWork"],"actualRemainingAlternativePrograms":(extent as u64).saturating_sub(state["at"].as_u64().unwrap_or(0)),"actualSelectionUsesOnlyCurrentOriginalFitResultsAndExecutionCost":true,"independentOutcomeLabelsConsulted":false,"externalEffectsAuthorized":false})}
fn fresh(state:&mut Value){state["caseAt"]=json!(0);state["vm"]=Value::Null;state["witnesses"]=json!([]);state["currentSteps"]=json!(0);state["currentPrimitiveWork"]=json!(0);}
fn valid_witnesses(witnesses:&Value,rows:&[Value],at:usize)->bool{
 witnesses.as_array().is_some_and(|a|a.len()==at&&a.iter().zip(rows).all(|(w,r)|w["originalFitCaseId"]==r["id"]&&w["originalSourceRoot"]==r["sourceRoot"]&&w["actualOriginalFitOutputContentSha256"]==sha(&r["output"].to_string())&&w["actualCompleteOriginalFitOutcomeMatched"]==true&&w["actualNativeReceipt"].is_object()))
}
fn select(state:&Value,inventory:&[&Value],corpus:&Value,fit:&[Value],reason:&str)->R<Value>{
 let best=&state["best"];let row=inventory.iter().find(|r|r["sourceRoot"]==best["sourceRoot"]&&sha(&r["program"].to_string())==best["programContentSha256"]).ok_or("E_INTEGRITY: exact selected source relational executable unavailable")?;
 if !valid_witnesses(&best["actualOriginalFitWitnesses"],fit,fit.len()){return Err("E_INTEGRITY: selected complete original relational fit receipts changed".into());}
 let mut roots=fit.iter().filter_map(|r|r["sourceRoot"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 // Keep conservative acquired/exposed source roots for held isolation;
 // selecting a small executable does not forget what the learner saw.
 for r in corpus.as_array().into_iter().flatten(){roots.extend(r["sourceRoot"].as_str().map(str::to_owned));roots.extend(r["sourceLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
 let program=&row["program"];let digest=engineering::digest("control.engineering.source",program)?;
 let production=format!("whole-graph-{}",&sha(&program.to_string())[..20]);let mut proof=report(state,inventory.len());proof["actualSelectionStopReason"]=json!(reason);
 let candidate=json!({"schema":"asterion.control.constructed-procedure/1","program":program,"programDigest":digest,"constructedBy":"native-direct-source-qualified-relational-computation-selection","productionDerivation":[production],"trainingRoots":roots,"trainingRootScope":"all actual admitted source construction exposure for independent evaluator isolation",
  "fit":{"allObservedCasesMatched":true,"actualOriginalFitObservationCount":fit.len(),"actualOriginalFitReceipts":best["actualOriginalFitWitnesses"],"actualCompleteOriginalSourceProgramFitEstablished":true},"actualFrozenRelationalDonor":{"sourceRoot":row["sourceRoot"],"programContentSha256":best["programContentSha256"],"sourceWitnessDigest":row["actualFrozenWholeGraphDonor"]["actualOriginalRelationalWitnessDigest"],"actualOriginalRoleAndRepresentationBinding":row["actualFrozenWholeGraphDonor"]},"actualDirectRelationalFitSelection":proof,"independentOutcomeLabelsConsulted":false,"activationAuthorized":false});
 Ok(json!({"state":"candidate","candidate":candidate,"receipt":proof}))
}
pub(super) fn resume(corpus:&Value,fit:&Value,checkpoint:&Value,grant:&Value,excluded:&BTreeSet<String>,composed:bool,cancel:&AtomicBool)->R<Value>{
 let rows=fit.as_array().filter(|r|r.len()>=2&&r.iter().all(|v|v["partition"]=="fit")).ok_or("E_SCOPE: original fit-only relation computation selection")?;
 let mut inventory=corpus.as_array().ok_or("E_INTEGRITY: exact acquired source program corpus")?.iter().filter(|r|r["actualAcquisitionSourceKind"]=="source-qualified-relational-native-computation"&&r["program"].is_object()&&r["actualFrozenWholeGraphDonor"]["actualSourceCompositionBasis"].is_object()==composed&&!excluded.contains(&sha(&r["program"].to_string()))).collect::<Vec<_>>();
 inventory.sort_by_key(|r|(r["program"].to_string().len(),r["sourceRoot"].as_str().unwrap_or("").to_owned(),sha(&r["program"].to_string())));
 let pin=sha(&json!(inventory.iter().map(|r|json!([r["sourceRoot"],sha(&r.to_string())])).collect::<Vec<_>>()).to_string());let fit_pin=sha(&fit.to_string());
 let mut state=if checkpoint.is_null(){json!({"schema":SCHEMA,"originalInventoryDigest":pin,"originalFitDigest":fit_pin,"at":0,"caseAt":0,"vm":null,"witnesses":[],"currentSteps":0,"currentPrimitiveWork":0,"matched":0,"contradicted":0,"best":null})}else{checkpoint.clone()};
 if state["schema"]!=SCHEMA||state["originalInventoryDigest"]!=pin||state["originalFitDigest"]!=fit_pin{return Err("E_REVISION: original relational executable selection source changed".into());}
 let mut work=grant["steps"].as_u64().unwrap_or(4096);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 loop{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: current original relation executable selection".into());}
  let index=state["at"].as_u64().unwrap_or(u64::MAX)as usize;if index>inventory.len(){return Err("E_INTEGRITY: original native relation fit selection position".into());}
  if index==inventory.len(){if state["best"].is_object(){return select(&state,&inventory,corpus,rows,"all-admitted-original-relational-programs-compared");}return Ok(json!({"state":"exhausted","receipt":report(&state,inventory.len())}));}
  if work==0{
   if state["best"].is_object(){return select(&state,&inventory,corpus,rows,"actual-fit-work-grant-reached-best-complete-matching-program");}
   break;
  }
  let row=inventory[index];let program=&row["program"];let case_at=state["caseAt"].as_u64().unwrap_or(u64::MAX)as usize;
  if case_at>=rows.len()||!valid_witnesses(&state["witnesses"],rows,case_at){return Err("E_INTEGRITY: original native relation fit witnesses changed".into());}
  let resident=engineering::resident_bytes(&state)?.saturating_mul(2);
  if resident>=memory{
   if state["best"].is_object(){return select(&state,&inventory,corpus,rows,"actual-memory-grant-reached-best-complete-matching-program");}
   return Ok(json!({"state":"suspended","checkpoint":state,"reason":{"kind":"memory","minimumMemoryBytes":resident.saturating_add(1)},"receipt":report(&state,inventory.len())}));
  }
  if state["vm"].is_null(){state["vm"]=continuation::start(program,&rows[case_at]["input"])?;}
  else if state["vm"]["state"]["program"]!=*program||state["vm"]["state"]["input"]!=rows[case_at]["input"]{return Err("E_INTEGRITY: original native relation fit continuation changed".into());}
  let resident=engineering::resident_bytes(&state)?.saturating_mul(2);
  if resident>=memory{
   if state["best"].is_object(){return select(&state,&inventory,corpus,rows,"actual-memory-grant-reached-best-complete-matching-program");}
   return Ok(json!({"state":"suspended","checkpoint":state,"reason":{"kind":"memory","minimumMemoryBytes":resident.saturating_add(1)},"receipt":report(&state,inventory.len())}));
  }
  let result=continuation::resume(&state["vm"],&json!({"steps":work,"memoryBytes":memory-resident}),cancel)?;
  let used=result["receipt"]["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: actual relation native fit receipt missing")?;
  if used>work{return Err("E_RESOURCE: actual relation native fit exceeded renewable grant".into());}work=work.saturating_sub(used.max(1));
  state["currentSteps"]=json!(state["currentSteps"].as_u64().unwrap_or(0).saturating_add(used));
  state["currentPrimitiveWork"]=json!(state["currentPrimitiveWork"].as_u64().unwrap_or(0).saturating_add(result["receipt"]["nativeWorkThisGrant"].as_u64().ok_or("E_EVIDENCE: actual relation native work receipt missing")?));
  if result["state"]=="suspended"{
   state["vm"]=result["checkpoint"].clone();
   if state["best"].is_object(){return select(&state,&inventory,corpus,rows,"renewable-native-execution-pending-best-complete-matching-program");}
   return Ok(json!({"state":"suspended","checkpoint":state,"reason":result["blocker"],"receipt":report(&state,inventory.len())}));
  }
  if result["state"]!="completed"||result["result"]!=rows[case_at]["output"]{
   state["contradicted"]=json!(state["contradicted"].as_u64().unwrap_or(0).saturating_add(1));state["at"]=json!(index+1);fresh(&mut state);continue;
  }
  state["witnesses"].as_array_mut().unwrap().push(json!({"originalFitCaseId":rows[case_at]["id"],"originalSourceRoot":rows[case_at]["sourceRoot"],"actualOriginalFitOutputContentSha256":sha(&result["result"].to_string()),"actualCompleteOriginalFitOutcomeMatched":true,"actualNativeReceipt":result["receipt"]}));
  state["caseAt"]=json!(case_at+1);state["vm"]=Value::Null;
  if case_at+1==rows.len(){
   state["matched"]=json!(state["matched"].as_u64().unwrap_or(0).saturating_add(1));let steps=state["currentSteps"].as_u64().unwrap_or(u64::MAX);let primitive=state["currentPrimitiveWork"].as_u64().unwrap_or(u64::MAX);let bytes=program.to_string().len()as u64;
   let current_rank=(steps,primitive,bytes,sha(&program.to_string()));
   let best=&state["best"];let best_rank=(best["actualFitSteps"].as_u64().unwrap_or(u64::MAX),best["actualFitPrimitiveWork"].as_u64().unwrap_or(u64::MAX),best["actualProgramBytes"].as_u64().unwrap_or(u64::MAX),best["programContentSha256"].as_str().unwrap_or("").to_owned());
   if best.is_null()||current_rank<best_rank{state["best"]=json!({"sourceRoot":row["sourceRoot"],"programContentSha256":current_rank.3,"actualFitSteps":steps,"actualFitPrimitiveWork":primitive,"actualProgramBytes":bytes,"actualOriginalFitWitnesses":state["witnesses"]});}
   state["at"]=json!(index+1);fresh(&mut state);
  }
 }
 Ok(json!({"state":"suspended","checkpoint":state,"reason":{"kind":"work-grant"},"receipt":report(&state,inventory.len())}))
}
