//! Reify an independently acquired, behaviorally selected transformation at
//! exact original repository declarations. No general source code is rewritten
//! just to fit a lowered program: the existing owned source emitter must
//! re-link the precise isolated source set and reproduce the frozen candidate.
use super::{digest,nonempty,repository,repository_objective_repair,resident_bytes,transfer_learning,transfer_portfolio,transfer_reference,transfer_composition,transfer_joint};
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
 let mut effective_grant=q["grant"].as_object().cloned().map(Value::Object).unwrap_or(json!({}));
 let (selection_cases,evaluation_cases,reference_evidence)=if q["referenceSnapshot"].is_object(){
  if q.get("selectionCases").is_some()||q.get("evaluationCases").is_some(){return Err("E_SCOPE: choose original source reference or manually provided evidence partitions, not both".into());}
  let observed=transfer_reference::derive(&json!({"targetSnapshot":snapshot,"targetEntry":entry,"referenceSnapshot":q["referenceSnapshot"],"referenceEntry":q["referenceEntry"],"targetSourceRoot":root,"referenceSourceRoot":nonempty(q,"referenceSourceRoot")?,"parameterMap":q["parameterMap"],"grant":effective_grant}),cancel)?;
  if observed["state"]!="native-generated-source-disjoint-reference-evidence"{return Ok(json!({"state":"repository-transfer-reference-insufficient","referenceEvidence":observed,"originalSnapshotDigest":original["snapshotDigest"],"candidateConstructed":false,"originalSnapshotModified":false,"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));}
  if observed["identity"]["targetProgramDigest"]!=original["programDigest"]||observed["identity"]["targetSnapshotDigest"]!=original["snapshotDigest"]{return Err("E_EVIDENCE: independently observed reference partition original source changed".into());}
  let used=observed["receipt"]["nativeSteps"].as_u64().ok_or("E_EVIDENCE: independent reference execution steps")?;let native=observed["receipt"]["nativePrimitiveWork"].as_u64().ok_or("E_EVIDENCE: independent reference execution work")?;
  let remaining=effective_grant["steps"].as_u64().unwrap_or(100000).checked_sub(used).filter(|n|*n>0).ok_or("E_RESOURCE: differential experiment exhausted shared transfer grant")?;
  let remaining_native=effective_grant["primitiveWork"].as_u64().unwrap_or(10000000).checked_sub(native).filter(|n|*n>0).ok_or("E_RESOURCE: differential experiment exhausted shared primitive grant")?;
  effective_grant["steps"]=json!(remaining);effective_grant["primitiveWork"]=json!(remaining_native);
  (observed["selectionCases"].clone(),observed["evaluationCases"].clone(),Some(observed))
 }else{(q["selectionCases"].clone(),q["evaluationCases"].clone(),None)};
 let use_portfolio=q["portfolio"].is_object();let compose=q["composeLearnedRules"]==true||q["causalBundle"].is_object();let joint=q["jointBundle"].is_object();
 if (use_portfolio||compose||joint)&&q["rule"].is_object()||joint&&(use_portfolio||compose||q["rules"].is_array()){return Err("E_SCOPE: choose one learned repertoire, one joint mechanism or one explicitly supplied rule".into());}
 let (evaluation,portfolio_outcome)=if joint{
  (transfer_joint::propose(&json!({"bundle":q["jointBundle"],"targetSourceRoot":root,"targetProgram":original["program"],"selectionCases":selection_cases,"evaluationCases":evaluation_cases,"grant":effective_grant}),cancel)?,None)
 }else if compose{
  (transfer_composition::propose(&json!({"portfolio":q["portfolio"],"causalBundle":q["causalBundle"],"rules":q["rules"],"targetSourceRoot":root,"targetProgram":original["program"],"selectionCases":selection_cases,"evaluationCases":evaluation_cases,"grant":effective_grant}),cancel)?,None)
 }else if use_portfolio{
  let result=transfer_portfolio::propose(&json!({"portfolio":q["portfolio"],"originalObjective":nonempty(q,"originalObjective")?,"targetSourceRoot":root,"targetProgram":original["program"],"selectionCases":selection_cases,"evaluationCases":evaluation_cases,"grant":effective_grant}),cancel)?;
  if result["state"]!="portfolio-experiment-observed"{return Ok(json!({"state":"repository-transfer-not-qualified","originalSnapshotDigest":original["snapshotDigest"],"portfolioOutcome":result,"referenceEvidence":reference_evidence,"originalSnapshotModified":false,"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));}
  (result["actualTransfer"].clone(),Some(result))
 }else{(transfer_learning::propose(&json!({"rule":q["rule"],"targetSourceRoot":root,"targetProgram":original["program"],"selectionCases":selection_cases,"evaluationCases":evaluation_cases,"grant":effective_grant}),cancel)?,None)};
 if evaluation["state"]!="source-transfer-candidate-heldout-verified"{return Ok(json!({"state":"repository-transfer-not-qualified","originalSnapshotDigest":original["snapshotDigest"],"nativeTransfer":evaluation,"portfolioOutcome":portfolio_outcome,"referenceEvidence":reference_evidence,"originalSnapshotModified":false,"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));}
 let intended=&evaluation["candidateProgram"];let source=repository_objective_repair::materialize_verified_transfer(snapshot,entry,&original,intended,memory,cancel)?;
 if source["exactCandidateRelinked"]!=true&&source["lexicalAliasEquivalent"]!=true{return Err("E_EVIDENCE: native transferred candidate did not re-link to exact original source patch".into());}
 let linked=&source["relinkedProgram"];let mut observations=vec![];
 let mut steps=effective_grant["steps"].as_u64().unwrap_or(100000).checked_sub(evaluation["receipt"]["nativeSteps"].as_u64().ok_or("E_EVIDENCE: transfer work receipt")?).ok_or("E_RESOURCE: transfer evaluation exceeded native grant")?;
 let mut primitive=effective_grant["primitiveWork"].as_u64().unwrap_or(10000000).checked_sub(evaluation["receipt"]["nativePrimitiveWork"].as_u64().ok_or("E_EVIDENCE: transfer native-work receipt")?).ok_or("E_RESOURCE: transfer evaluation exceeded primitive grant")?;
 // Check the separately re-imported source representation, not the pre-
 // emission program again. This is source reproduction of the frozen
 // held-out cases; it neither changes the edit nor creates new holdout data.
 for row in evaluation_cases.as_array().ok_or("E_EVIDENCE: original heldout cases")?{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native transferred source replay".into());}
  if steps==0||primitive==0{return Err("E_RESOURCE: transferred source replay needs a larger grant".into());}
  let actual=continuation::run(linked,&row["input"],&json!({"steps":steps,"primitiveWork":primitive,"memoryBytes":memory/2}),cancel)?;
  if actual["state"]!="completed"{return Err(format!("E_EXECUTION: native transferred original source replay: {}",actual["blocker"]));}
  let receipt=&actual["receipt"];steps=steps.checked_sub(receipt["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: source replay steps")?.max(1)).ok_or("E_RESOURCE: source replay exceeded native grant")?;
  primitive=primitive.checked_sub(receipt["nativeWorkThisGrant"].as_u64().ok_or("E_EVIDENCE: source replay primitive work")?).ok_or("E_RESOURCE: source replay exceeded native grant")?;
  observations.push(json!({"sourceRoot":row["sourceRoot"],"inputDigest":digest("control.engineering.transfer.input",&row["input"])?,"actual":actual["result"],"expected":row["expected"],"passed":actual["result"]==row["expected"],"nativeReceipt":receipt}));
 }
 let passed=observations.iter().all(|r|r["passed"]==true);
 Ok(json!({"schema":"asterion.control.repository-transfer-source-candidate/1","state":if passed{"learned-repository-transfer-source-proposed"}else{"learned-repository-transfer-source-rejected"},"originalSnapshotDigest":original["snapshotDigest"],"originalRepositoryEntry":entry,"originalSourceRoot":root,"acquiredRuleDigest":evaluation["ruleDigest"],"nativeTransfer":evaluation,"portfolioOutcome":portfolio_outcome,"referenceEvidence":reference_evidence,"candidate":source["sourceProposal"],"relinkedProgramDigest":source["actualRelinkedProgramDigest"],"sourceCandidateRelinkedToFrozenProgram":true,"exactSourceCandidateRelinked":source["exactCandidateRelinked"],"lexicalAliasEquivalent":source["lexicalAliasEquivalent"],"lexicalAliasProof":source["lexicalAliasProof"],"actualSourceReproduction":observations,"actualHostCompileNotEstablished":true,"originalSnapshotModified":false,"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
