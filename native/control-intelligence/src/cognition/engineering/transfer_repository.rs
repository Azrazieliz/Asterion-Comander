//! Reify an independently acquired, behaviorally selected transformation at
//! exact original repository declarations. No general source code is rewritten
//! just to fit a lowered program: the existing owned source emitter must
//! re-link the precise isolated source set and reproduce the frozen candidate.
use super::{digest,nonempty,repository,repository_objective_repair,resident_bytes,transfer_learning,transfer_portfolio};
use crate::cognition::continuation;
use serde_json::{json,Value};
use std::sync::atomic::{AtomicBool,Ordering};

pub(super) fn propose(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native repository transfer".into());}
 let snapshot=&q["snapshot"];let entry=&q["entry"];
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);if resident_bytes(q)?.saturating_mul(2)>memory{return Err("E_RESOURCE: source transfer repository input exceeds memory grant".into());}
 let original=repository::import(&json!({"snapshot":snapshot,"entry":entry,"grant":{"memoryBytes":memory}}),cancel)?;
 if original["state"]!="linked"{return Err("E_EVIDENCE: exact original repository entry could not be linked".into());}
 let root=q["targetSourceRoot"].as_str().filter(|v|!v.is_empty()).map(str::to_owned).unwrap_or(format!("repository-source:{}",nonempty(&original,"snapshotDigest")?));
 let use_portfolio=q["portfolio"].is_object();if use_portfolio&&q["rule"].is_object(){return Err("E_SCOPE: choose learned portfolio or one explicitly supplied rule, not both".into());}
 let (evaluation,portfolio_outcome)=if use_portfolio{
  let result=transfer_portfolio::propose(&json!({"portfolio":q["portfolio"],"originalObjective":nonempty(q,"originalObjective")?,"targetSourceRoot":root,"targetProgram":original["program"],"selectionCases":q["selectionCases"],"evaluationCases":q["evaluationCases"],"grant":q["grant"]}),cancel)?;
  if result["state"]!="portfolio-experiment-observed"{return Ok(json!({"state":"repository-transfer-not-qualified","originalSnapshotDigest":original["snapshotDigest"],"portfolioOutcome":result,"originalSnapshotModified":false,"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));}
  (result["actualTransfer"].clone(),Some(result))
 }else{(transfer_learning::propose(&json!({"rule":q["rule"],"targetSourceRoot":root,"targetProgram":original["program"],"selectionCases":q["selectionCases"],"evaluationCases":q["evaluationCases"],"grant":q["grant"]}),cancel)?,None)};
 if evaluation["state"]!="source-transfer-candidate-heldout-verified"{return Ok(json!({"state":"repository-transfer-not-qualified","originalSnapshotDigest":original["snapshotDigest"],"nativeTransfer":evaluation,"portfolioOutcome":portfolio_outcome,"originalSnapshotModified":false,"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));}
 let intended=&evaluation["candidateProgram"];let source=repository_objective_repair::materialize_verified_transfer(snapshot,entry,&original,intended,memory,cancel)?;
 if source["exactCandidateRelinked"]!=true{return Err("E_EVIDENCE: native transferred candidate did not re-link to exact original source patch".into());}
 let linked=&source["relinkedProgram"];let mut observations=vec![];
 let mut steps=q["grant"]["steps"].as_u64().unwrap_or(100000).checked_sub(evaluation["receipt"]["nativeSteps"].as_u64().ok_or("E_EVIDENCE: transfer work receipt")?).ok_or("E_RESOURCE: transfer evaluation exceeded native grant")?;
 let mut primitive=q["grant"]["primitiveWork"].as_u64().unwrap_or(10000000).checked_sub(evaluation["receipt"]["nativePrimitiveWork"].as_u64().ok_or("E_EVIDENCE: transfer native-work receipt")?).ok_or("E_RESOURCE: transfer evaluation exceeded primitive grant")?;
 // Check the separately re-imported source representation, not the pre-
 // emission program again. This is source reproduction of the frozen
 // held-out cases; it neither changes the edit nor creates new holdout data.
 for row in q["evaluationCases"].as_array().ok_or("E_EVIDENCE: original heldout cases")?{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native transferred source replay".into());}
  if steps==0||primitive==0{return Err("E_RESOURCE: transferred source replay needs a larger grant".into());}
  let actual=continuation::run(linked,&row["input"],&json!({"steps":steps,"primitiveWork":primitive,"memoryBytes":memory/2}),cancel)?;
  if actual["state"]!="completed"{return Err(format!("E_EXECUTION: native transferred original source replay: {}",actual["blocker"]));}
  let receipt=&actual["receipt"];steps=steps.checked_sub(receipt["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: source replay steps")?.max(1)).ok_or("E_RESOURCE: source replay exceeded native grant")?;
  primitive=primitive.checked_sub(receipt["nativeWorkThisGrant"].as_u64().ok_or("E_EVIDENCE: source replay primitive work")?).ok_or("E_RESOURCE: source replay exceeded native grant")?;
  observations.push(json!({"sourceRoot":row["sourceRoot"],"inputDigest":digest("control.engineering.transfer.input",&row["input"])?,"actual":actual["result"],"expected":row["expected"],"passed":actual["result"]==row["expected"],"nativeReceipt":receipt}));
 }
 let passed=observations.iter().all(|r|r["passed"]==true);
 Ok(json!({"schema":"asterion.control.repository-transfer-source-candidate/1","state":if passed{"learned-repository-transfer-source-proposed"}else{"learned-repository-transfer-source-rejected"},"originalSnapshotDigest":original["snapshotDigest"],"originalRepositoryEntry":entry,"originalSourceRoot":root,"acquiredRuleDigest":evaluation["ruleDigest"],"nativeTransfer":evaluation,"portfolioOutcome":portfolio_outcome,"candidate":source["sourceProposal"],"relinkedProgramDigest":source["actualRelinkedProgramDigest"],"sourceCandidateRelinkedToFrozenProgram":true,"actualSourceReproduction":observations,"actualHostCompileNotEstablished":true,"originalSnapshotModified":false,"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
