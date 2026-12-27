//! Append-only acquisition of exact reviewed capture receipts. A new source is
//! interpreted once, before the next frontier choice; prior evidence and work
//! survive a restart and are reused by the final cross-source proof.
use super::{field,seal,source_rows,stop,advance,research_missing_evidence};use crate::cognition::source_discovery;use serde_json::{json,Value};use std::sync::atomic::AtomicBool;
fn scope_error()->String{"E_SCOPE: original reviewed incremental research state changed".into()}
pub(crate) fn step(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 stop(cancel)?;let objective=field(q,"objective")?;let scope=field(q,"reviewedScopeSha256")?;let observed=q["observations"].as_array().ok_or("E_TYPE: actual scoped research receipts")?;
 // Always run the existing scope authority first: exact seeds, paired read
 // receipt identities, original anchors, same origin, depth, cumulative cap.
 let base=source_discovery::execute(q,cancel)?;let digests=observed.iter().map(|r|r["payloadSha256"].clone()).collect::<Vec<_>>();
 let bind=|state:&str,frontier:Value,cp:Value,research:Value,used:u64|json!({"schema":"asterion.control.incremental-scoped-research/1","state":state,"reviewedScopeSha256":scope,"frontier":frontier,"checkpoint":cp,"research":research,"workThisGrant":used,"newAuthorityGranted":false,"externalEffectsAuthorized":false});
 if !observed.iter().any(|r|r["payload"]["ok"]==true){if !q["checkpoint"].is_null(){return Err(scope_error());}let state=if base["state"]=="frontier-exhausted"{"unavailable"}else{"source-read-required"};return Ok(bind(state,base,Value::Null,Value::Null,0));}
 let (ordered,failures)=source_rows(observed)?;let cp=&q["checkpoint"];let mut v=if cp.is_null(){
  json!({"streamScope":scope,"originalObjective":objective,"sources":ordered,"failures":failures,"receiptDigests":digests,"nextSource":0,"proofLeaves":[],"jointProofCursor":null,"claims":[],"coverage":[],"child":null,"totalWork":0,"language":"en","model":null,"acquiredSourceHistory":[]})
 }else{
  if cp["digest"]!=super::pin("control.hybrid-research.cursor",&cp["body"])?{return Err("E_INTEGRITY: retained incremental research checkpoint changed".into());}let mut s=cp["body"].clone();
  if s["streamScope"]!=scope||s["originalObjective"]!=objective{return Err(scope_error());}
  let old=s["receiptDigests"].as_array().ok_or("E_TYPE: previous scoped receipts")?;if old.len()>digests.len()||old!=&digests[..old.len()]{return Err("E_REVISION: original receipt ledger is not an append-only prefix".into());}
  let old_sources=s["sources"].as_array().ok_or("E_TYPE: prior original sources")?;
  for row in old_sources{if !ordered.iter().any(|r|r==row){return Err("E_REVISION: previously interpreted original changed".into());}}
  if old.len()<digests.len(){if old.len()+1!=digests.len()||s["nextSource"]!=old_sources.len()||!s["child"].is_null()||!s["jointProofCursor"].is_null(){return Err("E_SCOPE: new source admitted before previous original was settled".into());}
   let last=&observed[old.len()]["payload"];if !s["expectedNextUrl"].is_string()||s["expectedNextUrl"]!=last["original_url"]{return Err("E_EVIDENCE: new receipt is not the previous source-directed choice".into());}
   let additions=ordered.iter().filter(|r|!old_sources.iter().any(|o|o["sourceRoot"]==r["sourceRoot"])).cloned().collect::<Vec<_>>();if additions.len()>1{return Err(scope_error());}
   s["sources"].as_array_mut().unwrap().extend(additions);s["failures"]=json!(failures);s["receiptDigests"]=json!(digests);s["expectedNextUrl"]=Value::Null;
  }else if old_sources.len()!=ordered.len()||s["failures"]!=json!(failures){return Err(scope_error());}
  s
 };
 let source_count=v["sources"].as_array().ok_or("E_TYPE: scoped sources")?.len();let index=v["nextSource"].as_u64().ok_or("E_TYPE: original source position")? as usize;
 if index>source_count{return Err(scope_error());}if index<source_count{
  let original=v["sources"][index]["sourceRoot"].clone();let result=advance(&json!({"checkpoint":seal(v)?,"grant":q["grant"]}),cancel)?;if result["state"]!="suspended"{return Err("E_INTEGRITY: original acquisition skipped its progress checkpoint".into());}let mut child=result["checkpoint"]["body"].clone();
  if child["nextSource"]==index+1{let history=child["acquiredSourceHistory"].as_array_mut().ok_or("E_INTEGRITY: original acquisition history")?;if history.contains(&original){return Err("E_INTEGRITY: original source unexpectedly reread".into());}history.push(original);}
  let mut out=bind("acquiring-original",Value::Null,seal(child)?,Value::Null,result["workThisGrant"].as_u64().unwrap_or(0));out["blocker"]=result["blocker"].clone();return Ok(out);
 }
 if base["state"]!="frontier-exhausted"{
  let work=q["grant"]["work"].as_u64().unwrap_or(10000);let retained=v["expectedNextUrl"].is_string();let gaps=if retained{v["lastMissingPremiseEvaluation"].clone()}else{let leaves=v["proofLeaves"].as_array().ok_or("E_TYPE: acquired partial-join inputs")?;let mut result=research_missing_evidence::analyze(objective,leaves,work,cancel)?;result["actualSourceConceptAcquisitionFrontier"]=super::document_concept_induction::source_acquisition_frontier(v["sources"].as_array().ok_or("E_TYPE: exact original source inventory")?,leaves);result};
  let choice=source_discovery::execute_ranked(q,cancel,|c|research_missing_evidence::rank(c,&gaps))?;
  let url=choice["nextCandidates"][0]["url"].as_str().ok_or("E_SCOPE: no authorized next source")?;if v["expectedNextUrl"].is_string()&&v["expectedNextUrl"]!=url{return Err("E_EVIDENCE: same retained evidence no longer selects original URL".into());}
  v["expectedNextUrl"]=json!(url);v["lastMissingPremiseEvaluation"]=gaps.clone();
  return Ok(bind("source-read-required",choice,seal(v)?,Value::Null,if retained{0}else{gaps["actualComparisonSteps"].as_u64().unwrap_or(0)}));
 }
 let history=v["acquiredSourceHistory"].clone();let last_gaps=v["lastMissingPremiseEvaluation"].clone();
 let final_result=advance(&json!({"checkpoint":seal(v)?,"grant":q["grant"]}),cancel)?;let used=final_result["workThisGrant"].as_u64().unwrap_or(0);
 if final_result["state"]=="suspended"{let mut out=bind("proving-across-originals",Value::Null,final_result["checkpoint"].clone(),Value::Null,used);out["blocker"]=final_result["blocker"].clone();return Ok(out);}
 if final_result["state"]!="completed"{return Err("E_EVIDENCE: original research proof did not settle".into());}
 let mut out=bind("completed",base,Value::Null,final_result,used);out["actualOriginalAcquisitionHistory"]=history;out["lastOriginalMissingPremiseEvaluation"]=last_gaps;Ok(out)
}
