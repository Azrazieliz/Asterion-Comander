//! An owner-retained replacement does not erase the independent source
//! computations of its exact recoverable predecessor. Admit those pure
//! artifacts only as source acquisition donors, never a current project
//! invocation alias, automatically activated successor, or incumbent
//! replacement target. Destination construction and assessment remain
//! independent of the old source owners' recorded outcomes.
use super::{native_skill,sha,R};
use serde_json::{json,Value};
use std::collections::BTreeSet;
const SCHEMA:&str="asterion.control.project-recoverable-predecessor-synthesis-sources/1";
const PREFIX:&str="source-predecessor:";
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn strings(v:&Value)->Option<BTreeSet<String>>{let rows=v.as_array()?;let result=rows.iter().map(|r|r.as_str().filter(|s|!s.is_empty()).map(str::to_owned)).collect::<Option<BTreeSet<_>>>()?;if result.len()!=rows.len(){None}else{Some(result)}}
pub(in super::super) fn candidate_source_alias(id:&str)->bool{id.starts_with("project:")||id.starts_with("transient-study:")||id.starts_with(PREFIX)}
fn role_graph_pin(cap:&Value)->R<String>{
 let b=&cap["body"];let stages=b["stages"].as_array().ok_or("E_INTEGRITY: original native source role graph stages")?;
 let rows=stages.iter().map(|stage|json!({"id":stage["id"],"programDigest":stage["programDigest"],"inputShape":stage["inputShape"],"outputShape":stage["outputShape"]})).collect::<Vec<_>>();
 Ok(sha(&json!({"stages":rows,"links":b["links"],"externalInputShape":b["externalInputShape"],"outputShape":b["outputShape"]}).to_string()))
}
pub(super) fn reference(q:&Value)->Value{let catalog=&q["actualRecoverablePredecessorSourceCatalog"];if catalog.is_object(){json!({"body":catalog["body"],"digest":catalog["digest"]})}else{Value::Null}}
pub(super) fn merge(q:&Value)->R<Option<Value>>{
 if q["skills"].as_object().into_iter().flatten().any(|(id,_)|id.starts_with(PREFIX)){return Err("E_SCOPE: predecessor construction source must enter through exact reviewed migration manifest".into());}
 let catalog=&q["actualRecoverablePredecessorSourceCatalog"];if catalog.is_null(){return Ok(None);}
 let b=&catalog["body"];let objective=q["objective"].as_str().or_else(||q["goalDraft"]["body"]["originalObjective"].as_str()).ok_or("E_SCOPE: original acquisition objective for predecessor migration")?;
 if catalog["digest"]!=sha(&b.to_string())||b["schema"]!=SCHEMA||b["project"]!=q["actualAcquisitionProject"]||b["project"].as_str().is_none_or(str::is_empty)||b["originalObjectiveSha256"]!=sha(objective)||b["actualAcquisitionOnlyOwnerLineageRevalidated"]!=true||
 b["historicalValuesAreNotInvocationDefaults"]!=true||b["actualFreshIndependentDestinationQualificationRequired"]!=true||b["directInvocationAuthorized"]!=false||b["activationAuthorized"]!=false||b["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: exact owner-retained construction-only predecessor lineage required".into());}
 let mut next=q.clone();let mut unavailable=vec![];let skills=next["skills"].as_object_mut().ok_or("E_SCOPE: current native acquisition skills")?;
 let caps=catalog["capsules"].as_object().ok_or("E_SCOPE: exact original recoverable predecessor source inventory")?;
 let rows=b["actualReopenedRecoverableSourceDonors"].as_array().ok_or("E_SCOPE: original recoverable predecessor lineage receipts")?;
 if caps.len()!=rows.len(){return Err("E_INTEGRITY: original predecessor donor catalog extent changed".into());}
 let mut ids=BTreeSet::new();let mut donated_artifacts=BTreeSet::new();let active_artifacts=skills.values().filter_map(|s|s["digest"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();let mut roots=BTreeSet::new();let mut tasks=BTreeSet::new();
 for r in rows{
  let id=r["nativeSourceAlias"].as_str().ok_or("E_SCOPE: exact predecessor source alias")?;
  let old=r["actualExactRecoverablePredecessorRecordId"].as_str().and_then(|v|v.strip_prefix("project-competence:")).filter(|v|hex(v)).ok_or("E_SCOPE: original inactive predecessor record")?;
  let current=r["actualCurrentActiveSuccessorRecordId"].as_str().and_then(|v|v.strip_prefix("project-competence:")).filter(|v|hex(v)).ok_or("E_SCOPE: current original retained successor record")?;
  let artifact=r["artifactDigest"].as_str().filter(|v|hex(v)).ok_or("E_SCOPE: original qualified predecessor capsule")?;
  if old==current||id!=format!("{PREFIX}{old}")||!ids.insert(id.to_owned())||!donated_artifacts.insert(artifact.to_owned())||r["originalOwnerProject"]!=b["project"]||r["actualCurrentActiveSuccessorArtifactDigest"]==artifact||r["actualOriginalPredecessorRoleGraphPin"]==r["actualCurrentActiveSuccessorRoleGraphPin"]||
   ["actualExactRecoverablePredecessorRecordPin","actualCurrentActiveSuccessorRecordPin","actualCurrentActiveSuccessorArtifactDigest","actualOriginalPredecessorRoleGraphPin","actualCurrentActiveSuccessorRoleGraphPin","originResultPin","qualificationReceiptPin"].iter().any(|k|r[*k].as_str().is_none_or(|v|!hex(v)))||
   r["actualPriorIndependentNativeQualificationReopened"]!=true||r["actualDistinctOriginalExecutableRoleGraph"]!=true||r["actualPredecessorRemainsInactive"]!=true||r["actualSourceOperatorOnly"]!=true||r["directInvocationAuthorized"]!=false||r["activationAuthorized"]!=false||r["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: exact recoverable predecessor source role decision changed".into());}
  let source_roots=strings(&r["sourceDependencies"]).filter(|v|!v.is_empty()).ok_or("E_SCOPE: original predecessor source dependencies")?;
  let original_roots=strings(&r["actualOriginalPredecessorConstructionSourceDependencies"]).filter(|v|!v.is_empty()).ok_or("E_SCOPE: original predecessor computation source dependencies")?;
  let successor_roots=strings(&r["actualCurrentSuccessorRetentionLeaseDependencies"]).filter(|v|!v.is_empty()).ok_or("E_SCOPE: current predecessor retention lease dependencies")?;
  if r["actualCurrentSuccessorLeaseIsNotPredecessorComputationalEvidence"]!=true||source_roots!=original_roots.union(&successor_roots).cloned().collect::<BTreeSet<_>>(){return Err("E_INTEGRITY: predecessor source computation and current lease scope changed".into());}
  let task_roots=strings(&r["hostEvidenceTaskDependencies"]).filter(|v|!v.is_empty()).ok_or("E_SCOPE: original predecessor Work dependencies")?;
  if !r["actualOriginalOwnerPredecessorDecisionSource"].as_str().is_some_and(|s|s.starts_with("project-competence-approval:")&&original_roots.contains(s))||!r["actualCurrentOwnerSuccessorDecisionSource"].as_str().is_some_and(|s|s.starts_with("project-competence-approval:")&&successor_roots.contains(s))||!r["originTaskId"].as_str().is_some_and(|s|task_roots.contains(s)){return Err("E_SCOPE: original owner predecessor and successor source decisions required".into());}
  let cap=caps.get(id).ok_or("E_PROVENANCE: original retained predecessor source capsule missing")?;let native_validation=native_skill::validate_capsule(cap);
  if cap["digest"]!=artifact||r["actualOriginalPredecessorRoleGraphPin"]!=role_graph_pin(cap)?{return Err("E_INTEGRITY: original native predecessor executable role graph changed".into());}
  if let Some(current_cap)=skills.values().find(|c|c["digest"]==r["actualCurrentActiveSuccessorArtifactDigest"]){native_skill::validate_capsule(current_cap)?;if r["actualCurrentActiveSuccessorRoleGraphPin"]!=role_graph_pin(current_cap)?{return Err("E_INTEGRITY: exact available current successor source graph changed".into());}}
  // Whole multi-stage qualification may be supported by an original
  // whole-graph assessment instead of an independent stage-specific test
  // for every component. Never transform that into separate stage claims.
  let stages=cap["body"]["stages"].as_array().filter(|a|!a.is_empty()).ok_or("E_EVIDENCE: original predecessor native stages")?;
  let witnesses=stages.iter().flat_map(|s|s["originalEvidenceSources"].as_array().into_iter().flatten()).chain(cap["body"].get("wholeGraphIndependentAssessmentSource").filter(|v|v.is_object())).collect::<Vec<_>>();
  let evidence=witnesses.iter().filter_map(|w|w["sourceId"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
  let independently_supported=witnesses.iter().any(|w|w["supportKind"]=="independent-assessment"&&w["sourceId"].is_string());
  if !independently_supported||evidence.is_empty()||strings(&r["actualOriginalPredecessorExecutableEvidenceSourceIds"])!=Some(evidence){return Err("E_EVIDENCE: exact independently qualified predecessor executable evidence identities unavailable".into());}
  roots.extend(source_roots);tasks.extend(task_roots);
  // A local exact copy of the old source computation already supplies
  // the same code. Preserve the migration lease without duplicate work.
  if let Err(error)=native_validation{unavailable.push(json!({"nativeSourceAlias":id,"originalPredecessorArtifactDigest":artifact,"actualNativeSourceCompatibilityBlocker":error,"actualOldArtifactNotActivatedOrExecuted":true,"externalEffectsAuthorized":false}));continue;}
  if !active_artifacts.contains(artifact){skills.insert(id.to_owned(),cap.clone());}
 }
 if strings(&b["sourceDependencies"])!=Some(roots)||strings(&b["hostEvidenceTaskDependencies"])!=Some(tasks){return Err("E_INTEGRITY: original source predecessor lease dependencies changed".into());}
 next["actualUnavailableRecoverablePredecessorSources"]=json!(unavailable);Ok(Some(next))
}
pub(super) fn roots(q:&Value,name:&str)->BTreeSet<String>{if !name.starts_with(PREFIX){return BTreeSet::new();}q["actualRecoverablePredecessorSourceCatalog"]["body"]["actualReopenedRecoverableSourceDonors"].as_array().into_iter().flatten().find(|r|r["nativeSourceAlias"]==name).and_then(|r|strings(&r["actualOriginalPredecessorConstructionSourceDependencies"])).unwrap_or_default()}

/// Admission is not use. Record only a particular predecessor capsule
/// selected by the actual frozen source graph or a source grammar
/// production in its actual derivation, never an unused retrieved alias.
pub(super) fn selected(q:&Value,candidate:&Value,grammar:&Value)->Value{
 let lease=reference(q);let body=&lease["body"];if lease.is_null(){return Value::Null;}
 let mut direct=BTreeSet::<String>::new();
 if let Some(id)=candidate["actualFrozenWholeGraphDonor"]["originalCapsuleDigest"].as_str(){direct.insert(id.into());}
 for k in ["actualOriginalProducer","actualOriginalConsumer"]{if let Some(id)=candidate["actualFrozenCrossCapsuleComputation"]["body"][k]["actualFrozenWholeGraphDonor"]["originalCapsuleDigest"].as_str(){direct.insert(id.into());}}
 for node in candidate["actualFrozenCompositionalNativeGraph"]["body"]["actualOriginalTypedComputationNodes"].as_array().into_iter().flatten(){if let Some(id)=node["donor"]["actualFrozenWholeGraphDonor"]["originalCapsuleDigest"].as_str(){direct.insert(id.into());}}
 for node in candidate["actualFrozenPartialProcedureComposition"]["plan"]["body"]["actualSourceDisjointMemberProcedures"].as_array().into_iter().flatten(){if let Some(id)=node["donor"]["actualFrozenWholeGraphDonor"]["originalCapsuleDigest"].as_str(){direct.insert(id.into());}}
 let mut derivation=candidate["productionDerivation"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 for field in candidate["actualFieldFitConstructionReceipts"].as_array().into_iter().flatten(){derivation.extend(field["actualSourceProductionDerivation"].as_array().into_iter().flatten().filter_map(Value::as_str));}
 let mut selected=vec![];
 for r in body["actualReopenedRecoverableSourceDonors"].as_array().into_iter().flatten(){
  let Some(alias)=r["nativeSourceAlias"].as_str()else{continue;};let Some(id)=r["artifactDigest"].as_str()else{continue;};
  if q["skills"][alias]["digest"]!=id{continue;}
  let stage_prefix=format!("acquired-skill:{alias}:{id}:");
  let productions=grammar["productions"].as_array().into_iter().flatten().filter(|p|p["id"].as_str().is_some_and(|id|derivation.contains(id))&&p["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|s|s.starts_with(&stage_prefix))).filter_map(|p|p["id"].as_str()).collect::<BTreeSet<_>>();
  let graph=direct.contains(id);if !graph&&productions.is_empty(){continue;}
  selected.push(json!({"actualOriginalPredecessorRecordId":r["actualExactRecoverablePredecessorRecordId"],"actualOriginalPredecessorCapsuleDigest":id,"actualOriginalPredecessorSourceAlias":alias,"actualFrozenWholeSourceGraphComponentSelected":graph,"actualSelectedOriginalGrammarProductionIds":productions,"actualSourceMigrationNotStandaloneBehaviorQualification":true,"externalEffectsAuthorized":false}));
 }
 let b=json!({"schema":"asterion.control.selected-recoverable-predecessor-native-mechanism/1","actualOriginalConstructionDonorLeaseDigest":lease["digest"],"actualFrozenCandidateProgramDigest":candidate["programDigest"],"actualFrozenCandidateContentSha256":sha(&candidate["program"].to_string()),"actualSelectedPredecessorSourceMechanisms":selected,"actualNewIndependentOutcomeStillRequired":true,"actualNoPredecessorInvocationOrActivationAuthority":true,"externalEffectsAuthorized":false});
 json!({"body":b,"digest":sha(&b.to_string())})
}
pub(super) fn independently_used(proof:&Value,candidate:&Value,assessment:&Value)->Value{
 let b=&proof["body"];if proof["digest"]!=sha(&b.to_string())||b["schema"]!="asterion.control.selected-recoverable-predecessor-native-mechanism/1"||b["actualFrozenCandidateProgramDigest"]!=candidate["programDigest"]||b["actualFrozenCandidateContentSha256"]!=sha(&candidate["program"].to_string())||b["actualNewIndependentOutcomeStillRequired"]!=true||b["externalEffectsAuthorized"]!=false||assessment["state"]!="evaluated"||assessment["passed"]!=true||assessment["programDigest"]!=candidate["programDigest"]||b["actualSelectedPredecessorSourceMechanisms"].as_array().is_none_or(|a|a.is_empty()){return Value::Null;}
 json!({"actualFrozenOriginalSourceMechanismSelection":proof,"actualIndependentWholeProgramResultDigest":assessment["resultDigest"],"actualIndependentWholeProgramEvidenceDigest":assessment["evidenceDigest"],"actualFreshOriginalComputationUsingMigratedSourcePassed":true,"actualStandaloneNewQualificationOfEverySelectedSourceOperatorEstablished":false,"actualExistingRetainedPredecessorReactivated":false,"universalGeneralCompetenceEstablished":false,"externalEffectsAuthorized":false})
}
