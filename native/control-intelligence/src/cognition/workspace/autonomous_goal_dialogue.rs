//! Ordinary source-bound objective discovery and revision. The shared
//! structural language path is authoritative; this module enters only when
//! earlier meanings or more specific conversations did not resolve a
//! source-backed goal. Current source values are always reloaded, never
//! retained as defaults in a follow-up objective record.
use super::*;
use crate::cognition::{goal_workflow_adapter,hybrid_workflow,next_discovery_supervisor};
type R<T>=Result<T,String>;
#[path="principle_inference_dialogue.rs"] mod principle_inference_dialogue;
#[path="principle_proof_plans.rs"] mod principle_proof_plans;
#[path="adaptive_concept_repair.rs"] pub(super) mod adaptive_concept_repair;
#[path="source_process_transfer.rs"] mod source_process_transfer;
const KEY:&str="pendingAutonomousSourceGoal";
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn original_read_seed_query(s:&Interaction,body:&Value,seed:&Value)->R<Value>{
 let reviewed=s.evidence.roots().map(str::to_owned).collect::<BTreeSet<_>>();let mut selected=BTreeSet::new();let mut walk=vec![seed];while let Some(v)=walk.pop(){match v{Value::String(root)if reviewed.contains(root)=>{selected.insert(root.clone());},Value::Array(a)=>walk.extend(a),Value::Object(o)=>walk.extend(o.values()),_=>{}}}if selected.is_empty(){selected.extend(body["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|r|reviewed.contains(*r)).map(str::to_owned));}
 let mut atoms=BTreeMap::<String,Value>::new();for field in ["atoms","assumptions","queries","originalReadOnlyConditionAtoms"]{for row in seed[field].as_array().into_iter().flatten(){if let Ok(atom)=decode::<Atom>(row,"actual original pure read seed condition"){if atom.validate(false).is_ok(){atoms.insert(atom.key(),json!(atom));}}}}
 let foreground=super::meaning_context::ephemeral_elysium_context(s).is_some();let source=s.evidence.original_source_snapshot().pure_read_seed_source_pins(&selected,None,foreground)?;
 Ok(json!({"schema":"asterion.control.native-pure-read-seed-dependency-query/1","actualOriginalReadSeedMeaningDigest":digest("control.native-original-selected-read-meaning",seed)?,"actualSelectedOriginalReadSourceRoots":selected,"actualRelativeForegroundReadFamilies":source["actualRelativeForegroundReadFamilies"],"actualOriginalNativeReadConditionPatterns":atoms.into_values().collect::<Vec<_>>(),"actualForegroundLease":super::meaning_context::ephemeral_elysium_context(s),"actualProjectIdentity":super::meaning_context::project_identity(s),"externalEffectsAuthorized":false}))
}
fn read_seed_current_projection(s:&Interaction,query:&Value)->R<Value>{
 if query["schema"]!="asterion.control.native-pure-read-seed-dependency-query/1"||query["externalEffectsAuthorized"]!=false||query["actualForegroundLease"]!=json!(super::meaning_context::ephemeral_elysium_context(s))||query["actualProjectIdentity"]!=json!(super::meaning_context::project_identity(s))||!s.evidence.source_packet_generation_current(){return Ok(Value::Null);}
 let roots=query["actualSelectedOriginalReadSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let families=query["actualRelativeForegroundReadFamilies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if !roots.is_disjoint(&s.evidence.current_scope_revoked_roots()){return Ok(Value::Null);}
 let source=s.evidence.original_source_snapshot().pure_read_seed_source_pins(&roots,Some(&families),query["actualForegroundLease"].is_string())?;if source["actualMissingSelectedOriginalReadRoots"].as_array().is_none_or(|v|!v.is_empty()){return Ok(Value::Null);}
 // Query-indexed actual positive, negative and conditional support for
 // the original role patterns. Unrelated knowledge revisions do not
 // invalidate an unchanged read interpretation. No historical values
 // enter the retained objective; only the identity of current evidence.
 let mut proof_rows=Vec::new();let memory=if s.meaning_memory_grant>0{s.meaning_memory_grant}else{64<<20};let mut used=0u64;for row in query["actualOriginalNativeReadConditionPatterns"].as_array().into_iter().flatten(){let atom=decode::<Atom>(row,"exact pending native read dependency")?;let capacity=memory.saturating_div(16).saturating_sub(used);if s.knowledge.live_relation_beliefs(&atom.predicate,atom.arguments.len(),s.time).count()as u64>capacity.saturating_div(512){return Ok(Value::Null);}let mut proof=s.knowledge.query(&atom,s.time)?;for key in ["positive","negative","conditional"]{if let Some(v)=proof[key].as_array_mut(){v.sort_by_key(Value::to_string);}}let extent=super::serialized_extent(&proof)?.saturating_mul(2);if used.saturating_add(extent)>memory/8{return Ok(Value::Null);}used=used.saturating_add(extent);proof_rows.push(json!({"actualNativeReadConditionPatternDigest":digest("control.native-pure-read-condition-pattern",row)?,"actualExactCurrentNativeReadEvidenceDigest":digest("control.native-pure-read-current-condition-evidence",&proof)?,"actualNativeReadEvidenceClosureComplete":proof["closureComplete"]}));}
 let mut body=json!({"schema":"asterion.control.native-pure-read-seed-current-dependency-projection/1","actualOriginalReadSeedDependencyQueryDigest":digest("control.native-pure-read-dependency-query",query)?,"actualCurrentOriginalSourceIdentityProjection":source,"actualCurrentNativeReadEvidenceIdentityProjection":proof_rows,"actualNoHistoricalValuesOrNewEffectsRetained":true,"externalEffectsAuthorized":false});let pin=digest("control.native-pure-read-current-dependency-projection",&body)?;body["digest"]=json!(pin);Ok(body)
}
fn current_read_role_review_query(s:&Interaction,body:&Value,prior:&Value)->R<Value>{
 let reviewed=s.evidence.roots().map(str::to_owned).collect::<BTreeSet<_>>();let mut selected=body["selectedOriginalSourcePins"].as_array().into_iter().flatten().filter_map(|v|v["sourceId"].as_str()).filter(|v|reviewed.contains(*v)).map(str::to_owned).collect::<BTreeSet<_>>();if selected.is_empty(){selected.extend(body["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|r|reviewed.contains(*r)).map(str::to_owned));}
 let foreground=super::meaning_context::ephemeral_elysium_context(s);let source=s.evidence.original_source_snapshot().pure_read_seed_source_pins(&selected,None,foreground.is_some())?;let mut relatives=prior["actualRelativeForegroundReadFamilies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();relatives.extend(source["actualRelativeForegroundReadFamilies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 Ok(json!({"schema":"asterion.control.native-pure-read-seed-dependency-query/1","actualOriginalReadSeedMeaningDigest":prior["actualOriginalReadSeedMeaningDigest"],"actualSelectedOriginalReadSourceRoots":selected,"actualRelativeForegroundReadFamilies":relatives,"actualOriginalNativeReadConditionPatterns":prior["actualOriginalNativeReadConditionPatterns"],"actualForegroundLease":foreground,"actualProjectIdentity":super::meaning_context::project_identity(s),"externalEffectsAuthorized":false}))
}
fn current_review_read_role_valid(s:&Interaction,b:&Value)->bool{
 if b["actualOriginalAcceptedReadMeaning"].is_object()&&compound::is_read_only(&b["actualOriginalAcceptedReadMeaning"]){return current_original_read_seed(s,b).is_some();}
 if b["actualPriorReadRoleRequiresFreshSemanticBinding"]==true{let projection=read_seed_current_projection(s,&b["actualOriginalReadSeedDependencyQuery"]).unwrap_or_default();return !projection.is_null()&&projection==b["actualCurrentReadRoleReviewDependencyProjection"];}true
}
fn original_read_role_requires_review(b:&Value)->bool{b["actualPriorReadRoleRequiresFreshSemanticBinding"]==true||b["actualOriginalAcceptedReadMeaning"].is_object()&&compound::is_read_only(&b["actualOriginalAcceptedReadMeaning"])}
fn prepare_read_seed_for_continuation(s:&mut Interaction,b:&Value){
 let seed=current_original_read_seed(s,b);if let Some(seed)=seed{s.meaning=seed;return;}
 if original_read_role_requires_review(b){
  let query=b["actualOriginalReadSeedDependencyQuery"].clone();let current=read_seed_current_projection(s,&query).unwrap_or_default();s.meaning=json!({"act":"source-grounded-pure-goal-read-role-required","actualPriorReadRoleRequiresFreshSemanticBinding":true,"actualOriginalReadSeedDependencyQuery":query,"actualPriorReadSeedDependencyProjectionDigest":b["actualOriginalReadSeedDependencyProjection"]["digest"],"actualCurrentReadSeedDependencyProjectionDigest":current["digest"],"actualOriginalReadMeaningNotReused":true,"externalEffectsAuthorized":false});
 }else{s.meaning=Value::Null;}
}
fn retain_pending_original_goal(s:&mut Interaction,mut body:Value){
 if let Some(lease)=super::meaning_context::ephemeral_elysium_context(s).map(str::to_owned){
  let prior=&s.discourse[KEY]["body"];let same=prior["originalSource"]==body["originalSource"]&&prior["originalObjectiveSha256"]==body["originalObjectiveSha256"];
  let language=(if same{prior["actualOriginalObjectiveLanguage"].as_str().map(str::to_owned)}else{None}).or_else(||(body["originalSource"]==s.source).then(||s.language.clone()));
  body["actualEphemeralPureGoalSourcePacketLease"]=json!(lease);body["actualVolatileOriginalGoalContextOnly"]=json!(true);
  if let Some(language)=language{body["actualOriginalObjectiveLanguage"]=json!(language);}
 }
 if let Some(seed)=body.get("actualOriginalAcceptedReadMeaning").filter(|v|v.is_object()&&compound::is_read_only(v)).cloned(){if let Ok(query)=original_read_seed_query(s,&body,&seed){let projection=read_seed_current_projection(s,&query).unwrap_or_default();body["actualOriginalReadSeedDependencyQuery"]=query;body["actualOriginalReadSeedDependencyProjection"]=projection;}}
 else{let prior=&s.discourse[KEY]["body"];let same=prior["originalSource"]==body["originalSource"]&&prior["originalObjectiveSha256"]==body["originalObjectiveSha256"];if body["actualPriorReadRoleRequiresFreshSemanticBinding"]==true||s.meaning["actualPriorReadRoleRequiresFreshSemanticBinding"]==true||same&&original_read_role_requires_review(prior){let inherited=if body.get("actualOriginalReadSeedDependencyQuery").is_some(){&body["actualOriginalReadSeedDependencyQuery"]}else if s.meaning["actualPriorReadRoleRequiresFreshSemanticBinding"]==true{&s.meaning["actualOriginalReadSeedDependencyQuery"]}else{&prior["actualOriginalReadSeedDependencyQuery"]};let query=if body["exactPureSourceCandidateDigest"].is_string(){current_read_role_review_query(s,&body,inherited).unwrap_or_default()}else{inherited.clone()};body["actualPriorReadRoleRequiresFreshSemanticBinding"]=json!(true);body["actualOriginalReadSeedDependencyQuery"]=query.clone();body["actualCurrentReadRoleReviewDependencyProjection"]=read_seed_current_projection(s,&query).unwrap_or_default();}}
 if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[KEY]=json!({"body":body,"digest":sha(&body.to_string())});
}
fn valid_pending_original_goal(r:&Value)->bool{let b=&r["body"];b.is_object()&&r["digest"].as_str()==Some(sha(&b.to_string()).as_str())&&b["originalObjective"].as_str().is_some_and(|text|b["originalObjectiveSha256"].as_str()==Some(sha(text).as_str()))&&b["historicalValuesRetained"]==false&&b["externalEffectsAuthorized"]==false}
/// A volatile objective must never follow a retired lease into ordinary
/// registered history. The same guard applies to the older exact command
/// routes and the common multilingual contextual selector.
fn pending_scope_current(s:&Interaction,b:&Value)->bool{
 match super::meaning_context::ephemeral_elysium_context(s){
  Some(lease)=>b["actualEphemeralPureGoalSourcePacketLease"]==lease&&b["actualVolatileOriginalGoalContextOnly"]==true&&b["originalSource"].as_str().is_some_and(|source|super::meaning_context::contextual_owner_source(s,source)&&!s.evidence.current_scope_revoked_roots().contains(source)),
  None=>b["actualEphemeralPureGoalSourcePacketLease"].is_null()&&b["actualVolatileOriginalGoalContextOnly"]!=true,
 }
}
fn current_original_read_seed(s:&Interaction,b:&Value)->Option<Value>{
 let seed=b.get("actualOriginalAcceptedReadMeaning").filter(|v|v.is_object()&&compound::is_read_only(v))?;
 let revoked=s.evidence.current_scope_revoked_roots();let mut active=s.evidence.roots().map(str::to_owned).collect::<BTreeSet<_>>();active.extend(super::meaning_context::roots(s));active.insert(s.source.clone());if let Some(source)=b["originalSource"].as_str(){active.insert(source.to_owned());}
 // The old interpretation can guide the freshly validated computation
 // only while all of its original operand pins remain current. Otherwise
 // original text survives, but source-specific assumptions are not reused.
 let dependencies=b["sourceDependencies"].as_array()?;if dependencies.iter().filter_map(Value::as_str).any(|root|revoked.contains(root)||!active.contains(root)){return None;}
 let query=&b["actualOriginalReadSeedDependencyQuery"];if query["actualOriginalReadSeedMeaningDigest"]!=digest("control.native-original-selected-read-meaning",seed).ok()?{return None;}let projection=read_seed_current_projection(s,query).ok()?;if projection.is_null()||projection!=b["actualOriginalReadSeedDependencyProjection"]{return None;}Some(seed.clone())
}
/// A pending source-derived objective is an original conversational target
/// even if its computation did not create a durable semantic task record.
/// Only its source statement is projected: a previous plan/approval is not
/// restored and a current owner continuation still needs exact selection.
pub(super) fn live_pending_pure_goal_projection(s:&Interaction)->Option<Value>{
 let lease=super::meaning_context::ephemeral_elysium_context(s)?;let r=&s.discourse[KEY];if !valid_pending_original_goal(r){return None;}let b=&r["body"];
 if !pending_scope_current(s,b){return None;}
 let source=b["originalSource"].as_str()?;let text=b["originalObjective"].as_str()?;if source==s.source||!super::meaning_context::contextual_owner_source(s,source)||s.evidence.current_scope_revoked_roots().contains(source){return None;}
 let identity=digest("control.exact-live-pending-original-source-objective",&json!([source,b["originalObjectiveSha256"],lease])).ok()?;
 Some(json!({"kind":"task","identity":identity,"originalSource":source,"originalText":text,"originalTextSha256":b["originalObjectiveSha256"],"originalSourceLanguage":b["actualOriginalObjectiveLanguage"],"actualOriginalProjectIdentity":super::meaning_context::project_identity(s),"actualLivePendingPureGoalLease":lease,"actualPendingPureGoalRecordDigest":r["digest"],"actualPendingPureGoalProjectionOnly":true,"actualCurrentPurpose":true,"actualVolatileSourceGoalProjectionOnly":true,"originalSourceObligationContract":b["originalObjectiveAnalysis"]["sourceObligationContract"],"sourceRoots":[source],"conditions":[],"worldFactsAsserted":false,"externalEffectsAuthorized":false}))
}
fn live_lifecycle_blocked(s:&Interaction,b:&Value)->bool{
 let Some(lease)=super::meaning_context::ephemeral_elysium_context(s)else{return false;};let Some(source)=b["originalSource"].as_str()else{return false;};let Some(text_sha)=b["originalObjectiveSha256"].as_str()else{return false;};
 let Ok(id)=digest("control.exact-live-pending-original-source-objective",&json!([source,b["originalObjectiveSha256"],lease]))else{return true;};super::dialogue::live_intent_lifecycle_blocked(s,"task",&id,source,Some(text_sha))
}
/// A selected original pure goal may stop without deleting its original
/// source. Retire only old computation search/plan/approval state; a later
/// explicitly reactivated continuation must derive current inputs afresh.
pub(super) fn retire_live_lifecycle_preparation(s:&mut Interaction,target:&Value)->R<()>{
 let prior=s.discourse[KEY].clone();if !valid_pending_original_goal(&prior){return Ok(());}let b=&prior["body"];let Some(lease)=super::meaning_context::ephemeral_elysium_context(s).map(str::to_owned)else{return Ok(());};
 if !pending_scope_current(s,b)||target["originalSource"]!=b["originalSource"]||target["originalTextSha256"]!=b["originalObjectiveSha256"]||!live_lifecycle_blocked(s,b){return Ok(());}
 let body=json!({"originalObjective":b["originalObjective"],"originalSource":b["originalSource"],"originalObjectiveSha256":b["originalObjectiveSha256"],"actualOriginalObjectiveLanguage":b["actualOriginalObjectiveLanguage"],"originalObjectiveAnalysis":Value::Null,"actualOriginalAcceptedReadMeaning":Value::Null,"sourceDependencies":[b["originalSource"]],"actualEphemeralPureGoalSourcePacketLease":lease,"actualVolatileOriginalGoalContextOnly":true,"actualOwnerIntentLifecycleRetiredPriorComputationPreparation":true,"actualPriorReadRoleRequiresFreshSemanticBinding":original_read_role_requires_review(b),"actualOriginalReadSeedDependencyQuery":b["actualOriginalReadSeedDependencyQuery"],"actualSourceContinuationRequiresNewExactEvidence":true,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
 retain_pending_original_goal(s,body);super::objective_executive::retain_source_work(s,PREPARATION,None);source_process_transfer::clear(s);Ok(())
}
pub(super) fn live_explicit_pure_continuation(witness:&Value)->bool{
 witness["operation"]=="continue"&&witness["actualPositiveMatrixOperation"]=="continue"&&witness["actualMatrixTokenScopeComplete"]==true&&witness["actualMatrixNegated"]!=true&&witness["actualMatrixNegationScopeUnresolved"]!=true&&witness["actualOriginalContextImperativeForce"]==true&&witness["actualOriginalContextQuestionForce"]!=true&&witness["actualImplicitFragmentOperationUnchosen"]!=true&&witness["actualMatrixOperationMeaningUnresolved"]!=true&&witness["conditional"].is_null()&&witness["acquiredOperationWitnesses"]["continue"]["originalSenseOverlap"].as_array().is_some_and(|v|!v.is_empty())&&witness["acquiredOperationWitnesses"]["continue"]["sourceSpan"].is_array()
}
/// Only a current explicitly expressed and uniquely selected continuation
/// may resume the earlier same-lease objective. The shared planner still
/// validates fresh inputs, semantic confirmation and purely native nodes;
/// no action resolver, connector, project mutation or remote effect is added.
pub(super) fn resume_selected_live_pure(s:&mut Interaction,target:&Value,witness:&Value,grant:&Value,c:&AtomicBool)->R<bool>{
 if !s.meaning.is_null()||!s.objective_analysis_authorized||!live_explicit_pure_continuation(witness)||!s.integration_catalog.is_null(){return Ok(false);}
 let Some(lease)=super::meaning_context::ephemeral_elysium_context(s).map(str::to_owned)else{return Ok(false);};let prior=s.discourse[KEY].clone();if !valid_pending_original_goal(&prior){return Ok(false);}let b=&prior["body"];
 if target["actualPendingPureGoalProjectionOnly"]!=true||target["actualPendingPureGoalRecordDigest"]!=prior["digest"]||target["actualLivePendingPureGoalLease"]!=lease||b["actualEphemeralPureGoalSourcePacketLease"]!=lease||target["originalSource"]!=b["originalSource"]||target["originalText"]!=b["originalObjective"]||target["originalTextSha256"]!=b["originalObjectiveSha256"]||target["externalEffectsAuthorized"]!=false{return Ok(false);}
 let objective=b["originalObjective"].as_str().ok_or("E_INTEGRITY: original selected pure objective")?.to_owned();let root=b["originalSource"].as_str().ok_or("E_INTEGRITY: original selected pure source")?.to_owned();
 if root==s.source||!super::meaning_context::contextual_owner_source(s,&root)||s.evidence.current_scope_revoked_roots().contains(&root)||live_lifecycle_blocked(s,b){return Ok(false);}
 let original_analysis=b.get("originalObjectiveAnalysis").filter(|r|r.is_object());prepare_read_seed_for_continuation(s,b);let read_context=s.meaning.clone();
 // A continuation is not the exact semantic confirmation of an ambiguous
 // proposed computation. Pass no confirmation; the existing planner may
 // re-offer a focused review if current bindings or meaning still differ.
 if !plan(s,&objective,&root,original_analysis,None,grant,c)?{s.meaning=Value::Null;return Ok(false);}
 let receipt=json!({"actualOriginalPendingGoalSource":root,"actualOriginalPendingGoalIdentity":target["identity"],"actualOriginalPendingGoalTextSha256":b["originalObjectiveSha256"],"actualOriginalPendingGoalRecordDigest":prior["digest"],"actualCurrentOwnerContinuationSource":s.source,"actualCurrentOwnerContinuationTextSha256":sha(&s.text),"actualCurrentExactSourceOperationWitness":witness,"actualSameLiveSourcePacketLease":lease,"actualOriginalGoalResumedNotReplaced":true,"actualNewMeaningConfirmationNotInferred":true,"actualPriorReadRoleDependencyRevalidated":read_context["actualPriorReadRoleRequiresFreshSemanticBinding"]!=true&&!read_context.is_null(),"actualChangedReadRoleRequiresFreshSemanticBinding":read_context["actualPriorReadRoleRequiresFreshSemanticBinding"]==true,"externalEffectsAuthorized":false});
 s.meaning["actualNativeContextualPureGoalContinuation"]=receipt.clone();s.answers["actualNativeContextualPureGoalContinuation"]=receipt;Ok(true)
}

fn cue(text:&str)->bool{matches!(text.trim().trim_end_matches(['.','!','?']).to_ascii_lowercase().as_str(),
 "continue the objective"|"continue with the new sources"|"continue with the evidence"|"reassess the objective"|"complete the original objective"|"continue the project goal")}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{
 let b=&s.discourse[KEY]["body"];b["originalSource"].as_str().into_iter()
  .chain(b["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str))
  .chain(b["actualOriginalReadSeedDependencyQuery"]["actualSelectedOriginalReadSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str))
  .chain(["actualOriginalReadSeedDependencyProjection","actualCurrentReadRoleReviewDependencyProjection"].into_iter().flat_map(move|key|b[key]["actualCurrentOriginalSourceIdentityProjection"]["actualCurrentRelevantForegroundSourceInventory"].as_array().into_iter().flatten().filter_map(|v|v["sourceRoot"].as_str())))
}
/// Keep the same active objective after an unrelated source retraction.
/// Any original owner source, current evidence or supporting acquired
/// mechanism dependency being retired invalidates the search and review.
pub(super) fn after_retraction(s:&Interaction,removed:&BTreeSet<String>)->Option<Value>{
 let record=&s.discourse[KEY];let b=&record["body"];if !valid_pending_original_goal(record)||!pending_scope_current(s,b){return None;}if !roots(s).any(|root|removed.contains(root)){return Some(record.clone());}
 let lease=super::meaning_context::ephemeral_elysium_context(s)?;let source=b["originalSource"].as_str()?;
 if removed.contains(source)||b["actualEphemeralPureGoalSourcePacketLease"]!=lease||b["actualVolatileOriginalGoalContextOnly"]!=true||!super::meaning_context::contextual_owner_source(s,source){return None;}
 // Keep only the original owner statement. Retired input values, old
 // workflow/confirmation digests, search cursors and error assumptions
 // cannot silently survive. A later exact continuation must derive anew.
 let body=json!({"originalObjective":b["originalObjective"],"originalSource":source,"originalObjectiveSha256":b["originalObjectiveSha256"],"actualOriginalObjectiveLanguage":b["actualOriginalObjectiveLanguage"],"originalObjectiveAnalysis":Value::Null,"actualOriginalAcceptedReadMeaning":Value::Null,"actualPriorReadRoleRequiresFreshSemanticBinding":original_read_role_requires_review(b),"actualOriginalReadSeedDependencyQuery":Value::Null,"sourceDependencies":[source],"actualEphemeralPureGoalSourcePacketLease":lease,"actualVolatileOriginalGoalContextOnly":true,"actualRetiredSourceSpecificPlanInvalidated":true,"actualSourceContinuationRequiresNewExactEvidence":true,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
 Some(json!({"body":body,"digest":sha(&body.to_string())}))
}
const PREPARATION:&str="ordinary-native-goal-search-preparation";
pub(super) fn clear(s:&mut Interaction){if let Some(d)=s.discourse.as_object_mut(){d.remove(KEY);}super::objective_executive::retain_source_work(s,PREPARATION,None);source_process_transfer::clear(s);}
pub(super) fn actual_original_observations(s:&Interaction)->R<(Value,Value)>{
 let memory=if s.meaning_memory_grant==0{8<<20}else{s.meaning_memory_grant};let (mut original,mut scopes)=s.evidence.goal_workflow_sources_with_memory(memory)?;
 // An earlier authorized connector read already admitted its exact payload
 // and scoped native observed facts. Reuse that original, not a generated
 // summary or a second external fetch.
 let actual=observed_relational_dialogue::actual_inputs(s,false);
 let mut seen=original.as_array().into_iter().flatten().filter_map(|r|r["sourceId"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 let mut candidates=Vec::new();let last=&s.discourse["lastIntegrationObservation"];
 if last.is_object(){candidates.push(&last["receipt"]);}
 for row in s.discourse["lastIntegrationSkillRun"]["run"]["observations"].as_array().into_iter().flatten(){candidates.push(&row["observation"]);}
 for row in s.discourse["projectSourceAcquisitionObservations"].as_array().into_iter().flatten().take(12){candidates.push(&row["receipt"]);}
 for (source,_) in actual{
  if seen.contains(&source.root){continue;}
  let Some(receipt)=candidates.iter().find(|r|r["requestId"]==source.id&&r["payloadSha256"]==source.sha&&r["capability"]==source.capability)else{continue;};
  let raw=receipt["payloadJson"].as_str().ok_or("E_EVIDENCE: exact current observed source payload")?;
  if sha(raw)!=source.sha||serde_json::from_str::<Value>(raw).ok().is_none_or(|v|v!=source.payload){return Err("E_INTEGRITY: current observed source payload changed".into());}
  seen.insert(source.root.clone());
  let source_scope=sha(&json!([source.root,source.id,source.sha,receipt["revision"]]).to_string());
  original.as_array_mut().unwrap().push(json!({"sourceId":source.root,"sourceKind":"reviewed-connector-observation","sourceSha256":source.sha,"sourceScopeDigest":source_scope,
    "sourceJson":raw,"originalSourceSelected":true,"externalEffectsAuthorized":false,"actualAdmittedReadReceipt":true}));
  scopes.as_array_mut().unwrap().push(json!({"sourceId":source.root,"sourceKind":"reviewed-connector-observation","scopeDigest":source_scope,
    "name":source.capability,"description":"Exact current previously authorized original read observation.","ownerSelected":true,"externalEffectsAuthorized":false}));
 }
 Ok((original,scopes))
}
fn original_directive(analysis:&Value)->bool{
 let b=&analysis["sourceObligationContract"];
 b["candidateObligations"].as_array().into_iter().flatten().any(|r|r["directiveMorphology"]==true)||
 analysis["structure"]["tokens"].as_array().into_iter().flatten().any(|t|t["head"]==0&&t["tag"].as_str().is_some_and(|x|x.contains("Mood=Imp")))
}
fn source_relevant(goal:&Value)->bool{
 goal["body"]["selectedGoal"].is_object()&&goal["body"]["selectedGoal"]["selectionWitness"]["literalOutputRoleEstablished"]==true&&
 goal["body"]["selectedGoal"]["selectionWitness"]["matchedOutputTerms"].as_array().is_some_and(|a|!a.is_empty())
}
fn acquired_output_relevant(goal:&Value)->bool{
 let witness=&goal["body"]["selectedGoal"]["selectionWitness"];
 goal["body"]["actualAcquiredRoleTransferMeaningReviewRequired"]==true&&witness["actualOriginalOutputMeaningReviewRequired"]==true&&witness["actualAcquiredOutputRoleAssociations"].as_array().is_some_and(|v|!v.is_empty())&&witness["actualAcquiredOriginalOutputRoleTerms"].as_array().is_some_and(|v|!v.is_empty())
}
fn exact_pure_candidate(goal:&Value)->bool{
 let b=&goal["body"];
 b["status"]=="review-source-derived-workflow"&&b["selectedGoal"].is_object()&&b["sourceObligationContract"].is_object()&&
 !b["independentOriginalObjectiveCoverageReview"]["candidateUnrepresentedModifierSignals"].as_array().into_iter().flatten()
  .any(|m|m["negativePolaritySignal"]==true||m["quantitySignal"]==true)&&
 b["sharedObjectiveAnalysis"]["constraintClauses"].as_array().is_none_or(Vec::is_empty)
}
fn multiple_scope_review_required(goal:&Value)->bool{goal["body"]["selectedOriginalGoalScopes"].as_array().is_some_and(|v|v.len()>1)&&goal["body"]["actualMultiGoalOriginalInterpretationEstablished"]!=true}
pub(super) fn original_permitted_pure_plan(goal:&Value)->bool{source_relevant(goal)&&exact_pure_candidate(goal)&&!multiple_scope_review_required(goal)&&goal["body"]["originalObservedTransitionRecurrence"].is_null()&&goal["body"]["actualAcquiredRoleTransferMeaningReviewRequired"]!=true}
pub(super) fn semantic_pure_candidate(goal:&Value)->bool{
 let witness=&goal["body"]["selectedGoal"]["selectionWitness"];
 if multiple_scope_review_required(goal){return exact_pure_candidate(goal)&&(source_relevant(goal)||acquired_output_relevant(goal));}
 exact_pure_candidate(goal)&&(goal["body"]["actualAcquiredRoleTransferMeaningReviewRequired"]==true&&(source_relevant(goal)||acquired_output_relevant(goal))||witness["sharedLanguageCapabilityWitness"].as_array().is_some_and(|v|!v.is_empty())||
   goal["body"]["originalObservedTransitionRecurrence"]["requiresExactMeaningConfirmation"]==true&&source_relevant(goal))&&
 (goal["body"]["actualAcquiredRoleTransferMeaningReviewRequired"]==true&&(source_relevant(goal)||acquired_output_relevant(goal))||witness["matchedIntentTerms"].as_array().is_some_and(|v|!v.is_empty()))
}
fn confirmation(text:&str)->bool{matches!(text.trim().trim_end_matches(['.','!','?']).to_ascii_lowercase().as_str(),"confirm objective"|"confirm the computation"|"run the proposed computation")}
pub(super) fn project_binding(s:&Interaction,goal:&Value)->Value{
 let used=goal["body"]["nodes"].as_array().into_iter().flatten().filter_map(|n|n["capabilityDigest"].as_str()).collect::<BTreeSet<_>>();
 let pins=s.project_competence_catalog["capsulePins"].as_array().into_iter().flatten()
    .filter(|p|p["artifactDigest"].as_str().is_some_and(|d|used.contains(d))).cloned().collect::<Vec<_>>();
 let mut deps=pins.iter().flat_map(|p|p["sourceDependencies"].as_array().into_iter().flatten()).filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let mut local_pins=Vec::new();
 for (name,cap)in s.discourse["nativeComputationSkillCatalog"].as_object().into_iter().flatten(){
   if !cap["digest"].as_str().is_some_and(|id|used.contains(id)){continue;}let b=&cap["body"];
   let roots=b["stages"].as_array().into_iter().flatten().filter_map(|r|r["sourceRoot"].as_str()).chain(b["creationSource"].as_str()).chain(b["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect::<BTreeSet<_>>();
   deps.extend(roots.iter().copied());local_pins.push(json!({"localSkillName":name,"capsuleDigest":cap["digest"],"sourceDependencies":roots,"reviewedWorkAuthorityGranted":false}));
 }

 deps.extend(goal["body"]["actualCompleteAcquiredRoleTransfers"].as_array().into_iter().flatten().flat_map(|r|r["body"]["actualReviewedHistoricalInterfaceHypothesis"]["body"]["actualSourceDisjointOriginalSupportWitnesses"].as_array().into_iter().flatten()).flat_map(|w|w["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str)));
 deps.extend(goal["body"]["actualCompleteAcquiredRoleTransfers"].as_array().into_iter().flatten().flat_map(|r|r["body"]["actualAllProducerAndAdapterSourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str)));
 // A learned output interpretation may be the only alternate role in a
 // graph with otherwise exact current inputs. Its original evidence is a
 // dependency of the reviewed meaning too, not just of input adapters.
 let output_targets=goal["body"]["selectedOriginalGoalScopes"].as_array().filter(|rows|!rows.is_empty()).map(|r|r.iter().collect::<Vec<_>>()).unwrap_or_else(||vec![&goal["body"]["selectedGoal"]]);
 deps.extend(output_targets.into_iter().flat_map(|r|r["selectionWitness"]["actualAcquiredOutputRoleAssociations"].as_array().into_iter().flatten()).flat_map(|p|p["body"]["actualSourceDisjointOriginalSupportWitnesses"].as_array().into_iter().flatten()).flat_map(|w|w["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str)));
 json!({"selectedProjectCapsulePins":pins,"selectedLocalNativeCapsulePins":local_pins,"sourceDependencies":deps,"historicalValuesReused":false,"externalEffectsAuthorized":false})
}
fn plan(s:&mut Interaction,objective:&str,root:&str,analysis:Option<&Value>,confirmed:Option<&Value>,grant:&Value,c:&AtomicBool)->R<bool>{
 let read_seed=compound::is_read_only(&s.meaning).then(||s.meaning.clone());let read_rebinding_required=s.meaning["actualPriorReadRoleRequiresFreshSemanticBinding"]==true;
 let (observations,scopes)=actual_original_observations(s)?;let documents=s.evidence.explanatory_documents()?;
 let skills=project_competence_dialogue::skills(s);
 let has_sources=scopes.as_array().is_some_and(|a|!a.is_empty())||documents.as_array().is_some_and(|a|!a.is_empty());
 let has_skills=skills.as_object().is_some_and(|m|!m.is_empty());
 let has_methods=s.project_competence_catalog["methods"].as_object().is_some_and(|m|!m.is_empty());
 if !has_sources&&!has_skills&&!has_methods&&s.meaning.is_null(){return Ok(false);}
 let start_work=s.total_work;
 let source_identity=|r:&Value|json!([r["sourceId"],r["sourceSha256"],r["sourceScopeDigest"],r["originalIndependentWitnessSha256s"]]);
 let preparation_pin=digest("control.exact-current-native-goal-search-preparation",&json!([root,sha(objective),s.source,s.knowledge.revision,s.model["revision"],observations.as_array().into_iter().flatten().map(source_identity).collect::<Vec<_>>(),documents.as_array().into_iter().flatten().map(source_identity).collect::<Vec<_>>(),skills.as_object().into_iter().flatten().map(|(k,v)|json!([k,v["digest"]])).collect::<Vec<_>>(),s.project_competence_catalog["capsulePins"],analysis,goal_learning_profile::strategy_evidence_revision(s)]))?;
 let prepared=super::objective_executive::source_work(s,PREPARATION).filter(|r|r["body"]["actualExactCurrentSourcePreparationIdentity"]==preparation_pin&&r["body"]["actualOriginalGoalSource"]==root&&r["body"]["externalEffectsAuthorized"]==false&&digest("control.native-goal-current-preparation-receipt",&r["body"]).ok().as_deref()==r["digest"].as_str()).map(|r|r["body"].clone());
 let prep=if let Some(mut existing)=prepared{
    if existing["adaptiveRepairs"]["body"]["actualRepresentationEvolutionSearchComplete"]==false{
        let mut adaptive_grant=grant.clone();adaptive_grant["work"]=json!(grant["work"].as_u64().unwrap_or(0).saturating_sub(s.total_work.saturating_sub(start_work)));
        let repairs=adaptive_concept_repair::resume_representation_only(s,&existing["principleChecks"],&observations,&adaptive_grant,&existing["adaptiveRepairs"],c)?;
        existing["adaptiveRepairs"]=repairs;existing["unifiedExperience"]=goal_learning_profile::unified_experience(s,objective,root,&observations,&skills,&existing["principleChecks"],c)?;
        if super::serialized_extent(&existing)?.saturating_mul(16)<=grant["memoryBytes"].as_u64().unwrap_or(64<<20){let pin=digest("control.native-goal-current-preparation-receipt",&existing)?;super::objective_executive::retain_source_work(s,PREPARATION,Some(json!({"body":existing,"digest":pin})));}
    }
    let mut strategy_grant=grant.clone();strategy_grant["work"]=json!(grant["work"].as_u64().unwrap_or(0).saturating_sub(s.total_work.saturating_sub(start_work)));
    if goal_learning_profile::strategy_recall_can_resume(&existing["strategyChecks"],&strategy_grant){
        existing["strategyChecks"]=goal_learning_profile::strategy_priors(s,&observations,&skills,&strategy_grant,c);
        if super::serialized_extent(&existing)?.saturating_mul(16)<=grant["memoryBytes"].as_u64().unwrap_or(64<<20){let pin=digest("control.native-goal-current-preparation-receipt",&existing)?;super::objective_executive::retain_source_work(s,PREPARATION,Some(json!({"body":existing,"digest":pin})));}
    }
    existing
 }else{
    let profiles=goal_learning_profile::priors(s,objective,&observations,&skills);
    let mut principle_checks=goal_learning_profile::principle_planning_priors(s,&observations,c)?;
    let principle_credibility=goal_learning_profile::record_principle_outcomes(s,&principle_checks,&observations,grant,c)?;
    if principle_credibility.as_array().is_some_and(|rows|!rows.is_empty()){goal_learning_profile::rebind_current_principle_scopes(s,&mut principle_checks,&observations)?;}
    let composed_proofs=principle_proof_plans::evaluate(s,&principle_checks,&observations,grant,c)?;
    let mut adaptive_grant=grant.clone();adaptive_grant["work"]=json!(grant["work"].as_u64().unwrap_or(0).saturating_sub(s.total_work.saturating_sub(start_work)));
    let adaptive_repairs=adaptive_concept_repair::evaluate(s,&principle_checks,&observations,&adaptive_grant,c)?;
    let mut strategy_grant=grant.clone();strategy_grant["work"]=json!(grant["work"].as_u64().unwrap_or(0).saturating_sub(s.total_work.saturating_sub(start_work)));
    let strategy_checks=goal_learning_profile::strategy_priors(s,&observations,&skills,&strategy_grant,c);
    let unified_experience=goal_learning_profile::unified_experience(s,objective,root,&observations,&skills,&principle_checks,c)?;
    let body=json!({"actualExactCurrentSourcePreparationIdentity":preparation_pin,"actualOriginalGoalSource":root,"profiles":profiles,"principleChecks":principle_checks,"principleCredibility":principle_credibility,"composedProofs":composed_proofs,"adaptiveRepairs":adaptive_repairs,"strategyChecks":strategy_checks,"unifiedExperience":unified_experience,"actualCurrentInteractionOnly":true,"externalEffectsAuthorized":false});
    if super::serialized_extent(&body)?.saturating_mul(16)<=grant["memoryBytes"].as_u64().unwrap_or(64<<20){
        let pin=digest("control.native-goal-current-preparation-receipt",&body)?;super::objective_executive::retain_source_work(s,PREPARATION,Some(json!({"body":body,"digest":pin})));
    }
    body
 };
 let profiles=&prep["profiles"];let principle_checks=&prep["principleChecks"];let principle_credibility=&prep["principleCredibility"];
 let composed_proofs=&prep["composedProofs"];let adaptive_repairs=&prep["adaptiveRepairs"];let strategy_checks=&prep["strategyChecks"];let unified_experience=&prep["unifiedExperience"];
 // The common source-proof agenda compares acquired native process
 // mechanisms only for one exact read-only original source objective.
 // Reserve real computation before generic dependency discovery so a
 // renewable pure transition comparison cannot be starved indefinitely.
 let process_work=grant["work"].as_u64().unwrap_or(0).saturating_sub(s.total_work.saturating_sub(start_work));
 let process_study=if source_process_transfer::applicable(s,objective,root,analysis,&observations){
    let mut pg=grant.clone();let reservation=(process_work/3).max(1).min(process_work);pg["work"]=json!(reservation);pg["steps"]=json!(reservation);
    source_process_transfer::study(s,objective,root,analysis,&observations,&pg,c)?
 }else{Value::Null};
 let mut planning_grant=grant.clone();let work=grant["work"].as_u64().unwrap_or(0).saturating_sub(s.total_work.saturating_sub(start_work));planning_grant["work"]=json!(work);planning_grant["steps"]=json!(work.min(grant["steps"].as_u64().unwrap_or(work)));
 let mut q=json!({"objective":objective,"skills":skills,"catalog":s.integration_catalog,"actualCurrentRetainedProjectCapabilityPins":s.project_competence_catalog["capsulePins"],"sourceObservations":observations,"sourceScopes":scopes,
    "originalExplanatoryDocuments":documents,"grant":planning_grant,"externalEffectsAuthorized":false,"priorStrategyPlanningChecks":strategy_checks,"priorUnifiedExperienceGraph":unified_experience,"acceptedMeaningExperienceProjection":unified_experience["body"]["acceptedMeaningExperienceProjection"],"actualContinualExperienceMemory":super::continual_memory::snapshot(s)});
 // In a mixed source objective, exact user-declared literals and selected
 // current document/connector fields can both feed the same closed graph.
 // Parse the immutable original objective on continuation, not the words
 // of a later resume command. No historical default is retained.
 let (values,literal_witnesses)=project_competence_dialogue::named_literals(objective,&skills)?;
 if values.as_object().is_some_and(|m|!m.is_empty()){
    q["publicInputs"]=values;q["publicInputsDeclared"]=json!(true);
 }
 // The existing active-objective record owns the value-free native search
 // frontier. Only the exact original objective/source may supply it; the
 // underlying planner independently checks current source/capability and
 // acquired mapping pins before reopening any cached computation.
 let retained=&s.discourse[KEY];let old=&retained["body"];let cursor_draft=&old["activeNativeDependencySearchDraft"];
 let actual_recovery=&old["actualBlockedRecovery"];
 if old["originalObjective"]==objective&&old["originalSource"]==root&&old["originalObjectiveSha256"]==sha(objective)&&old["historicalValuesRetained"]==false&&old["externalEffectsAuthorized"]==false&&retained["digest"].as_str()==Some(sha(&old.to_string()).as_str())&&actual_recovery["sameFailedInputsMayNotBeReplayed"]==true{
  let current=recovery_scope_stamp(s)?;
  if actual_recovery["originalUnchangedRecoveryScopeDigest"]==sha(&current.to_string()){
   q["actualUnchangedPureGoalFailureExclusions"]=actual_recovery["actualFailedExactClosureDigests"].clone();
  }
 }

 if old["originalObjective"]==objective&&old["originalSource"]==root&&old["originalObjectiveSha256"]==sha(objective)&&old["historicalValuesRetained"]==false&&old["externalEffectsAuthorized"]==false&&retained["digest"].as_str()==Some(sha(&old.to_string()).as_str())&&cursor_draft["digest"].as_str()==Some(sha(&cursor_draft["body"].to_string()).as_str())&&cursor_draft["body"]["actualRenewableDependencySearchCursor"]["historicalValuesRetained"]==false{q["priorDraft"]=cursor_draft.clone();}
 let discovery=match analysis{
  Some(a)=>goal_workflow_adapter::discover_from_understood_objective(&q,a,profiles,c)?,
  None=>goal_workflow_adapter::discover_with_source_profiles(&q,c,false,profiles)?
 };
 let unavailable_goal=json!({"body":{"status":"no-native-dependency-candidate","externalEffectsAuthorized":false},"digest":sha("no-native-dependency-candidate")});
 let goal=if discovery["draft"]["body"].is_object(){&discovery["draft"]}else if matches!(process_study["state"].as_str(),Some("pending"|"unique-conditional-outcome"|"competing-conditional-outcomes")){&unavailable_goal}else{return Ok(false);};
 let search_work=goal["body"]["actualNativeDependencySearchWorkConsumed"].as_u64().or_else(||goal["body"]["actualRenewableDependencySearchCursor"]["actualGrantStepsConsumed"].as_u64()).unwrap_or(0);
 if search_work>work{return Err("E_RESOURCE: native original dependency search exceeded remaining work grant".into());}s.total_work=s.total_work.saturating_add(search_work);
 let after_search=work.saturating_sub(search_work);q["grant"]["work"]=json!(after_search);q["grant"]["steps"]=json!(after_search);

 let strong=source_relevant(goal);
 let directive=analysis.is_some_and(original_directive)||root!=s.source;
 let audit=&goal["body"]["independentOriginalObjectiveCoverageReview"];
 let exact_read_role=read_seed.is_none()&&!read_rebinding_required||strong&&goal["body"]["selectedGoal"]["selectionWitness"]["sharedLanguageCapabilityWitness"].as_array().is_some_and(|v|!v.is_empty())&&
   audit["candidateKeptExactOriginalObjective"]==true&&audit["candidateUnrepresentedModifierSignals"].as_array().is_some_and(Vec::is_empty)&&
   audit["obligationCoverage"].as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|r|r["candidateTracePreservesPredicate"]==true&&r["candidateUnrepresentedArgumentSpans"].as_array().is_some_and(Vec::is_empty)));
 let stale_read_confirmation=confirmed.is_some_and(|p|!current_review_read_role_valid(s,p));let read_review=((read_seed.is_some()||read_rebinding_required)&&!exact_read_role||stale_read_confirmation)&&exact_pure_candidate(goal);
 let semantic=semantic_pure_candidate(goal)||read_review;
 if goal["body"]["status"]!="review-source-derived-workflow"&&adaptive_concept_repair::answer(s,objective,root,analysis,&adaptive_repairs)?{if s.discourse[KEY]["body"]["originalObjective"]==objective&&s.discourse[KEY]["body"]["originalSource"]==root{clear(s);}super::objective_executive::retain_source_work(s,PREPARATION,None);return Ok(true);}
 if goal["body"]["status"]!="review-source-derived-workflow"&&principle_proof_plans::answer(s,objective,root,analysis,&composed_proofs)?{if s.discourse[KEY]["body"]["originalObjective"]==objective&&s.discourse[KEY]["body"]["originalSource"]==root{clear(s);}super::objective_executive::retain_source_work(s,PREPARATION,None);return Ok(true);}
 if goal["body"]["status"]!="review-source-derived-workflow"&&principle_inference_dialogue::answer(s,objective,root,analysis,&principle_checks,&observations)?{if s.discourse[KEY]["body"]["originalObjective"]==objective&&s.discourse[KEY]["body"]["originalSource"]==root{clear(s);}super::objective_executive::retain_source_work(s,PREPARATION,None);return Ok(true);}
 // A previously acquired process can answer a missing observed state
 // conditionally, but cannot supersede a stronger original proof or an
 // independently reviewable requested workflow.
 if goal["body"]["status"]!="review-source-derived-workflow"&&source_process_transfer::present(s,&process_study)?{clear(s);return Ok(true);}
 if goal["body"]["status"]!="review-source-derived-workflow"&&process_study["state"]=="pending"{
    let mut roots=BTreeSet::<String>::from([root.to_owned()]);roots.extend(observations.as_array().into_iter().flatten().filter_map(|r|r["sourceId"].as_str()).map(str::to_owned));roots.extend(s.project_competence_catalog["capsulePins"].as_array().into_iter().flatten().flat_map(|p|p["sourceDependencies"].as_array().into_iter().flatten()).filter_map(Value::as_str).map(str::to_owned));
    let body=json!({"originalObjective":objective,"originalSource":root,"originalObjectiveSha256":sha(objective),"currentGoalDraftDigest":goal["digest"],"sourceDependencies":roots,"originalObjectiveAnalysis":analysis,"actualNativeSearchStillInProgress":true,"actualOriginalAcceptedReadMeaning":read_seed,"actualContinuationOwnerSource":s.source,"actualContinuationUtteranceSha256":sha(&s.text),"actualCurrentNativeSourceProcessTransferPending":true,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
    retain_pending_original_goal(s,body);
    s.meaning=json!({"act":"source-grounded-objective-discovery","composition":"ordinary-source-goal-discovery/1","utteranceSource":s.source,"operandSources":roots,"originalGoalSource":root});
    s.answers=json!({"status":"ordinary-original-source-goal-search-suspended","actualNativeGoalPlan":discovery,"actualCurrentNativeSourceProcessTransferStudy":process_study,"actualObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false});
    let blocker=&process_study["actualCurrentProcessResourceBlocker"];let memory_limited=blocker["kind"]=="memory";let current_memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    s.phase="source-goal-dependency-search".into();s.pending=None;s.blocker=json!({"kind":if memory_limited{"memory"}else{"renewable-work-grant"},"minimumMemoryBytes":if memory_limited{Some(blocker["actualMinimumHostMemoryBytes"].as_u64().or_else(||blocker["minimumMemoryBytes"].as_u64().map(|n|n.saturating_mul(4))).unwrap_or(current_memory.saturating_add(current_memory/4).saturating_add(1)).max(current_memory.saturating_add(1)))}else{None},"minimumWork":1,"actualOriginalDependencySearchContinuationRetained":true,"actualOwnerReconfirmationNeededForPhysicalWork":false,"externalEffectsAuthorized":false});return Ok(true);
 }
 if !process_study.is_null(){source_process_transfer::clear(s);}
 let frontier=&goal["body"]["actualRenewableDependencySearchCursor"];
 if (directive||read_seed.is_some())&&frontier.is_object()&&frontier["historicalValuesRetained"]==false&&frontier["exactOriginalInputsRehydratedBeforeSearchReuse"]==true{
  let mut roots=BTreeSet::<String>::from([root.to_owned()]);roots.extend(scopes.as_array().into_iter().flatten().filter_map(|r|r["sourceId"].as_str()).map(str::to_owned));roots.extend(documents.as_array().into_iter().flatten().filter_map(|r|r["sourceId"].as_str()).map(str::to_owned));roots.extend(unified_experience["body"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));roots.extend(frontier["actualCurrentSourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));roots.extend(s.project_competence_catalog["capsulePins"].as_array().into_iter().flatten().flat_map(|p|p["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned));
  let original_pins=observations.as_array().into_iter().flatten().chain(documents.as_array().into_iter().flatten()).map(|r|json!({"sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],"sourceScopeDigest":r["sourceScopeDigest"],"originalIndependentWitnessSha256s":r["originalIndependentWitnessSha256s"]})).collect::<Vec<_>>();
  let draft_body=json!({"schema":"asterion.control.goal-backward-workflow-draft/1","originalObjective":objective,"status":"workflow-architecture-search-incomplete","actualRenewableDependencySearchCursor":frontier,"missingEvidence":[],"externalEffectsAuthorized":false,"historicalValuesRetained":false});let active=json!({"body":draft_body,"digest":sha(&draft_body.to_string())});
  let body=json!({"originalObjective":objective,"originalSource":root,"originalObjectiveSha256":sha(objective),"currentGoalDraftDigest":goal["digest"],"selectedOriginalSourcePins":original_pins,"sourceDependencies":roots,"originalObjectiveAnalysis":analysis,"activeNativeDependencySearchDraft":active,"actualNativeSearchStillInProgress":true,"actualOriginalAcceptedReadMeaning":read_seed,"actualContinuationOwnerSource":s.source,"actualContinuationUtteranceSha256":sha(&s.text),"historicalValuesRetained":false,"externalEffectsAuthorized":false});
  retain_pending_original_goal(s,body);
  s.meaning=json!({"act":"source-grounded-objective-discovery","composition":"ordinary-source-goal-discovery/1","utteranceSource":s.source,"operandSources":roots,"originalGoalSource":root});
  s.answers=json!({"status":"ordinary-original-source-goal-search-suspended","actualNativeGoalPlan":discovery,"actualExactSourceSearchContinuationRetained":true,"actualObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false});
  // This is the same already-authorized pure original objective and
  // a computational continuation, not a new task requiring another owner
  // utterance. Preserve the exact source cursor and request only the
  // actual renewable physical reservation; no external action is dispatched.
  let previous_work=frontier["actualLastReservation"]["steps"].as_u64().unwrap_or(work).max(1);let previous_memory=frontier["actualLastReservation"]["memoryBytes"].as_u64().unwrap_or(grant["memoryBytes"].as_u64().unwrap_or(64<<20));
  let memory_limited=frontier["actualLastReservationMemoryLimited"]==true;
  s.phase="source-goal-dependency-search".into();s.pending=None;s.blocker=json!({"kind":if memory_limited{"memory"}else{"renewable-work-grant"},
    "minimumMemoryBytes":if memory_limited{Some(previous_memory.saturating_add(previous_memory/4).saturating_add(1))}else{None},
    "minimumWork":if frontier["actualNeedsRenewedReservation"]==true&&!memory_limited{previous_work.saturating_add(previous_work/2).saturating_add(1)}else{1},
    "actualOriginalDependencySearchContinuationRetained":true,"actualOwnerReconfirmationNeededForPhysicalWork":false,"externalEffectsAuthorized":false});return Ok(true);
 }
 if directive&&(goal["body"]["actualSearchProgressRequiresRenewedComputationalReservation"]==true||goal["body"]["actualSearchMemoryReservationLimited"]==true){clear(s);s.meaning=json!({"act":"source-grounded-objective-discovery","composition":"ordinary-source-goal-discovery/1","utteranceSource":s.source,"originalGoalSource":root});s.answers=json!({"status":"ordinary-original-source-goal-search-resource-unresolved","actualNativeGoalPlan":discovery,"actualObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false});s.responses.push(json!({"text":"The current computational reservation was insufficient to finish comparing the dependency alternatives. I cannot yet identify an unambiguous complete solution."}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;return Ok(true);}
 if !directive&&!strong&&!semantic{super::objective_executive::retain_source_work(s,PREPARATION,None);return Ok(false);}
 let source_review_pins=observations.as_array().into_iter().flatten().map(|r|json!({"sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],"sourceScopeDigest":r["sourceScopeDigest"],"originalIndependentWitnessSha256s":r["originalIndependentWitnessSha256s"]}))
 .chain(documents.as_array().into_iter().flatten().map(|r|json!({"sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],"sourceScopeDigest":r["sourceScopeDigest"]}))).collect::<Vec<_>>();
 let reviewed=confirmed.is_some_and(|p|p["exactPureSourceCandidateDigest"]==goal["digest"]&&p["selectedOriginalSourcePins"]==json!(source_review_pins)&&p["exactPureProjectCapsulePins"]==project_binding(s,goal)["selectedProjectCapsulePins"]&&current_review_read_role_valid(s,p));
 // A paraphrased semantic goal is reviewable without inventing a literal
 // synonym. The same sealed pure candidate and its current sources must
 // be reconstructed after an explicit confirmation; changed evidence
 // simply earns a new focused review.
 let repeated_observed_error=super::ordinary_goal_outcome::same_observed_error(s,goal)?;
 let recurrence=&goal["body"]["originalObservedTransitionRecurrence"];
 if !repeated_observed_error&&semantic&&(!strong||recurrence["requiresExactMeaningConfirmation"]==true||goal["body"]["actualAcquiredRoleTransferMeaningReviewRequired"]==true||multiple_scope_review_required(goal)||read_review)&&!reviewed{
   let binding=project_binding(s,goal);let mut roots=scopes.as_array().into_iter().flatten().filter_map(|r|r["sourceId"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
   roots.extend(binding["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
   let body=json!({"originalObjective":objective,"originalSource":root,"originalObjectiveSha256":sha(objective),"exactPureSourceCandidateDigest":goal["digest"],"exactPureProjectCapsulePins":binding["selectedProjectCapsulePins"],"selectedOriginalSourcePins":source_review_pins,"sourceDependencies":roots,"originalObjectiveAnalysis":analysis,"actualOriginalAcceptedReadMeaning":read_seed,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
   retain_pending_original_goal(s,body);
   let role=goal["body"]["selectedGoal"]["outputPath"].as_str().unwrap_or("original result").rsplit('/').next().unwrap_or("original result").replace('~',"");
   s.meaning=json!({"act":"source-grounded-objective-discovery","composition":"ordinary-source-goal-meaning-review/1","utteranceSource":s.source,"operandSources":roots,"originalGoalSource":root});
   s.answers=json!({"status":"source-grounded-original-computation-confirmation-required","actualNativeGoalPlan":discovery,"actualOriginalAcceptedReadMeaning":read_seed,"projectCompetenceBinding":binding,"exactSourceCandidateDigest":goal["digest"],"currentSourceScopeValidated":true,"externalEffectsAuthorized":false});
   let reply=if multiple_scope_review_required(goal){
    let scopes=goal["body"]["selectedOriginalGoalScopes"].as_array().into_iter().flatten().map(|r|format!("{} → {}",r["actualOriginalScope"]["originalClause"].as_str().unwrap_or("original requirement"),r["outputPath"].as_str().unwrap_or("native result"))).collect::<Vec<_>>().join("; ");
    format!("I derived separate closed computations for your original objectives: {scopes}. Is that the intended set of results? Say ‘confirm the computation’ to run only this local graph.")
   }else if acquired_output_relevant(goal){
    let roles=goal["body"]["selectedGoal"]["selectionWitness"]["actualCompetingAcquiredOutputRoleLabels"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(" / ");
    format!("An independently assessed retained computation associates its native output {role} with {roles} in original source contexts. I propose this current interpretation, rather than assuming the terms always mean the same thing. Is that your intended result? Say ‘confirm the computation’ to run only this closed local computation.")
   }else if goal["body"]["actualAcquiredRoleTransferMeaningReviewRequired"]==true{
    let bindings=goal["body"]["actualCompleteAcquiredRoleTransfers"].as_array().into_iter().flatten().flat_map(|r|r["body"]["actualCompleteCurrentSourceRoleBindings"].as_array().into_iter().flatten()).filter_map(|r|Some(format!("{} as {}",r["currentOriginalFieldRole"].as_str()?,r["nativeInputPath"].as_str()?.rsplit('/').next()?))).collect::<Vec<_>>().join(", ");
    format!("The retained computation previously succeeded with an alternate source interface. For these current records I propose interpreting {bindings}, to compute {role}. Is that the intended interpretation? Say ‘confirm the computation’ to run this local computation.")
   }else if recurrence["requiresExactMeaningConfirmation"]==true{
    format!("I can apply the independently assessed transition to all {} selected {} items in their original order, passing each actual state result into the next step. Is the final {role} the intended result? Say ‘confirm the computation’ to run only this local sequence.",recurrence["originalSequenceCount"].as_u64().unwrap_or(0),recurrence["originalSequenceRole"].as_str().unwrap_or("source"))
   }else{format!("I can compute the {role} result using the selected original evidence and retained native computation. Is that the result you mean? Say ‘confirm the computation’ to run only this closed local computation.")};
   s.responses.push(json!({"text":reply}));super::objective_executive::retain_source_work(s,PREPARATION,None);
   s.phase="done".into();s.blocker=Value::Null;s.pending=None;return Ok(true);
 }
 // Existing original-source authority is sufficient for a completely bound
 // local pure computation, not a signature, external read, mutation or new
 // interpretation of an unresolved constraint.
 if !repeated_observed_error&&(strong&&original_permitted_pure_plan(goal)&&exact_read_role||semantic&&reviewed&&exact_pure_candidate(goal))&&confirmed.is_none_or(|_|reviewed){
  if reviewed{q["reviewedDraftDigest"]=goal["digest"].clone();}
  let compiled=goal_workflow_adapter::compile_reviewed_goal(&q,goal,c)?;
  let def=&compiled["definition"];
  if def["body"]["nodes"].as_array().is_some_and(|ns|!ns.is_empty()&&ns.iter().all(|n|n["kind"]=="native")){
   let request=format!("source-goal-{}",&sha(&json!([root,s.source,def["digest"]]).to_string())[..32]);
   let start=hybrid_workflow::start(&json!({"definition":def,"requestId":request,"grant":q["grant"]}),c)?;
   let mut binding=project_binding(s,goal);binding["originalFreshInputWitnesses"]=Value::Array(literal_witnesses.clone());let selected=&goal["body"]["selectedGoal"];
   let mut operands=scopes.as_array().into_iter().flatten().filter_map(|r|r["sourceId"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
   operands.insert(root.to_owned());
   s.meaning=json!({"act":"source-grounded-native-goal","composition":"ordinary-original-source-pure-goal/1","utteranceSource":s.source,"operandSources":operands});
   let profile=goal_learning_profile::candidate(s,goal,objective,root,&observations)?;
   s.answers=json!({"status":"source-grounded-native-goal-running","selectedGoal":selected,"selectedOriginalGoalScopes":goal["body"]["selectedOriginalGoalScopes"],"actualOriginalAcceptedReadMeaning":read_seed,"actualOriginalReadRoleInterpretationEstablished":exact_read_role||reviewed,"actualMultiGoalOriginalInterpretationEstablished":goal["body"]["actualMultiGoalOriginalInterpretationEstablished"],"projectCompetenceBinding":binding,"actualGoalDraftDigest":goal["digest"],
     "actualOriginalObjective":objective,"actualExactSemanticIntentConfirmation":reviewed,"originalFreshInputWitnesses":literal_witnesses,"valueFreeGoalProfileCandidate":profile,"sourcePrinciplePlanningChecks":principle_checks,"currentUnifiedNativeExperience":unified_experience,"sourceComposedPrincipleProofPlans":composed_proofs,"sourceAdaptiveConceptRepairs":adaptive_repairs,"retainedPrincipleCredibility":principle_credibility,"sourceStrategyPlanningChecks":strategy_checks,"externalEffectsAuthorized":false});
   clear(s);s.pending=Some(start["checkpoint"].clone());s.phase="project-competence-workflow".into();s.blocker=Value::Null;return Ok(true);
  }
 }
 q["goalDraft"]=goal.clone();
 // A current capability boundary is original source reasoning evidence,
 // never a dispatch or a substitute for the requested production goal.
 let boundary_budget=q["grant"]["work"].as_u64().unwrap_or(0)/8;if boundary_budget>0&&q["objective"]==s.text{let mut boundary_grant=q["grant"].clone();boundary_grant["work"]=json!(boundary_budget);
  match dialogue::own_capability_boundary(s,&boundary_grant,c){Ok((boundary,used))=>{s.total_work=s.total_work.saturating_add(used);q["grant"]["work"]=json!(q["grant"]["work"].as_u64().unwrap_or(0).saturating_sub(used));let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);if boundary.is_object()&&super::serialized_extent(&q)?.saturating_mul(3).saturating_add(super::serialized_extent(&boundary)?.saturating_mul(4))<=memory{q["actualOwnCapabilityBoundary"]=boundary;}},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{}}
 }
 q["priorPrinciplePlanningChecks"]=principle_checks.clone();
 // The next-discovery engine analyzes actual selected source relations,
 // missing competence, independently required outcomes and live available
 // mechanisms using shared role contracts. Never execute these proposals.
 let next=match next_discovery_supervisor::propose(&q,c){
  Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)
 };
 let proposal=&next["body"]["recommendedNextDiscovery"];
 if proposal.is_null(){return Ok(false);}
 let mut roots=scopes.as_array().into_iter().flatten().filter_map(|r|r["sourceId"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 roots.extend(unified_experience["body"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 roots.extend(project_binding(s,goal)["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 let source_pins=observations.as_array().into_iter().flatten().map(|r|json!({"sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],"sourceScopeDigest":r["sourceScopeDigest"]}))
  .chain(documents.as_array().into_iter().flatten().map(|r|json!({"sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],"sourceScopeDigest":r["sourceScopeDigest"]}))).collect::<Vec<_>>();
 let b=json!({"originalObjective":objective,"originalSource":root,"originalObjectiveSha256":sha(objective),"currentGoalDraftDigest":goal["digest"],"originalObjectiveAnalysis":analysis,"actualOriginalAcceptedReadMeaning":read_seed,
  "originalObjectiveObligationDigest":sha(&goal["body"]["sourceObligationContract"].to_string()),"currentDiscoveryDigest":next["digest"],
  "selectedOriginalSourcePins":source_pins,"sourceDependencies":roots,"priorActionProposalDigest":proposal["actionDigest"],
  "historicalValuesRetained":false,"externalEffectsAuthorized":false});
 let previous=&s.discourse[KEY]["body"];
 let same=previous["originalObjective"]==objective&&previous["currentGoalDraftDigest"]==goal["digest"]&&previous["priorActionProposalDigest"]==proposal["actionDigest"]&&
   previous["selectedOriginalSourcePins"]==json!(source_pins);
 retain_pending_original_goal(s,b);
 let title=proposal["title"].as_str().unwrap_or("original source evidence review");
 let text=if same{format!("The original goal still needs {title}. No newly selected source or capability changed the plan, so I have not repeated its execution.")}else{format!("For the original objective, the next useful step is: {title}. I derived this from the currently available source and capability requirements. If you add the missing original evidence, say “continue the objective”; I will replan without reusing old values or permissions.")};
 s.meaning=json!({"act":"source-grounded-objective-discovery","composition":"ordinary-source-goal-discovery/1","utteranceSource":s.source,"operandSources":roots,"originalGoalSource":root});
 s.answers=json!({"status":"ordinary-original-source-goal-discovery","actualNativeGoalPlan":discovery,
  "candidateNextDiscovery":next,"sourcePrinciplePlanningChecks":principle_checks,"currentUnifiedNativeExperience":unified_experience,"sourceComposedPrincipleProofPlans":composed_proofs,"sourceAdaptiveConceptRepairs":adaptive_repairs,"retainedPrincipleCredibility":principle_credibility,"sourceStrategyPlanningChecks":strategy_checks,"sameCurrentProposalIsNotOutcome":same,"projectCompetenceBinding":project_binding(s,goal),"externalEffectsAuthorized":false});
 if process_study["state"]=="no-supported-process-transfer"{s.answers["actualCurrentNativeSourceProcessTransferStudy"]=process_study;}
 s.responses.push(json!({"text":text}));super::objective_executive::retain_source_work(s,PREPARATION,None);s.phase="done".into();s.blocker=Value::Null;s.pending=None;
 Ok(true)
}
pub(super) fn advance_search(s:&mut Interaction,grant:&Value,c:&AtomicBool)->R<()>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: current original dependency search".into());}
 let record=s.discourse[KEY].clone();let b=&record["body"];
 if !pending_scope_current(s,b)||live_lifecycle_blocked(s,b)||b["actualNativeSearchStillInProgress"]!=true||b["actualContinuationOwnerSource"]!=s.source||b["actualContinuationUtteranceSha256"]!=sha(&s.text)||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||record["digest"].as_str()!=Some(sha(&b.to_string()).as_str()){
    return Err("E_REVISION: original pure native dependency search continuation changed".into());
 }
 let objective=b["originalObjective"].as_str().ok_or("E_INTEGRITY: exact continued original objective")?;
 let root=b["originalSource"].as_str().ok_or("E_INTEGRITY: exact continued original source")?;
 if b["originalObjectiveSha256"]!=sha(objective){return Err("E_INTEGRITY: continued original owner objective changed".into());}
 prepare_read_seed_for_continuation(s,b);
 let analysis=b.get("originalObjectiveAnalysis").filter(|v|v.is_object());
 if !plan(s,objective,root,analysis,None,grant,c)?{
    s.answers=json!({"status":"source-grounded-native-dependency-search-unresolved","actualOriginalObjectiveSource":root,"actualOriginalObjectiveSha256":sha(objective),"actualCurrentExactSourceSearchRetained":true,"externalEffectsAuthorized":false});
    s.responses.push(json!({"text":"No complete native dependency closure is established for the original objective with the currently admitted evidence."}));super::objective_executive::retain_source_work(s,PREPARATION,None);s.phase="done".into();s.blocker=Value::Null;s.pending=None;
 }
 Ok(())
}

pub(super) fn review_current_ununderstood(s:&mut Interaction,grant:&Value,c:&AtomicBool)->R<bool>{
 let objective=s.text.clone();let root=s.source.clone();plan(s,&objective,&root,None,None,grant,c)
}
pub(super) fn consider(s:&mut Interaction,analysis:&Value,grant:&Value,c:&AtomicBool)->R<bool>{
 if !analysis["sourceObligationContract"].is_object(){return Ok(false);}
 let objective=s.text.clone();let root=s.source.clone();
 plan(s,&objective,&root,Some(analysis),None,grant,c)
}
/// A failed pure graph is actual experience, not a result or a standing
/// permission to retry it. Preserve only current evidence/capability identity
/// pins and the original objective; a new turn must reopen the actual sources.
fn recovery_scope_stamp(s:&Interaction)->R<Value>{
 let (observations,scopes)=actual_original_observations(s)?;let documents=s.evidence.explanatory_documents()?;let skills=project_competence_dialogue::skills(s);
 let mut sources=observations.as_array().into_iter().flatten().chain(documents.as_array().into_iter().flatten()).map(|r|json!({
  "sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],"sourceScopeDigest":r["sourceScopeDigest"],"originalIndependentWitnessSha256s":r["originalIndependentWitnessSha256s"]
 })).collect::<Vec<_>>();sources.sort_by_key(Value::to_string);
 let skill_pins=skills.as_object().into_iter().flatten().map(|(name,cap)|json!({"role":name,"capsuleDigest":cap["digest"]})).collect::<Vec<_>>();
 Ok(json!({"currentOriginalSourcePins":sources,"currentSelectedSourceScopeDigest":sha(&scopes.to_string()),"currentNativeCapabilityPins":skill_pins,
  "hostCurrentProjectCapabilityPins":s.project_competence_catalog["capsulePins"],"historicalValuesRetained":false,"externalEffectsAuthorized":false}))
}
pub(super) fn remember_observed_outcome_error(s:&mut Interaction)->R<bool>{let witness=&s.answers["actualOrdinarySourceOutcomeWitness"];let e=&witness["originalEvidenceReceipt"];let original=&s.answers["valueFreeGoalProfileCandidate"]["body"];if witness["kind"]!="native-ordinary-source-procedure-observation"||e["actualContraryOriginalOutcomeEvidence"]!=true||e["actualComparisonUsesSeparateOriginalSourceOnly"]!=true{return Ok(false);}let objective=original["originalObjective"].as_str().ok_or("E_SCOPE: original observed failure objective")?;let root=original["originalSource"].as_str().ok_or("E_SCOPE: original observed failure source")?;let stamp=recovery_scope_stamp(s)?;let mut roots=witness["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();roots.insert(root.to_owned());let body=json!({"originalObjective":objective,"originalSource":root,"originalObjectiveSha256":sha(objective),"currentGoalDraftDigest":original["originalGoalDraftDigest"],"sourceDependencies":roots,"selectedOriginalSourcePins":stamp["currentOriginalSourcePins"],"originalObjectiveAnalysis":if s.objective_analysis["originalObjective"]==objective{s.objective_analysis.clone()}else{Value::Null},"actualPriorOrdinarySourceOutcomeErrorWitnessDigest":witness["witnessDigest"],"actualPriorObservedFailureBoundary":e["actualObservedFailureBoundary"],"historicalValuesRetained":false,"externalEffectsAuthorized":false});retain_pending_original_goal(s,body);Ok(true)}
pub(super) fn remember_actual_blocked_goal(s:&mut Interaction,actual:&Value)->R<()>{
 if actual["state"]!="blocked"||actual["externalEffectsAuthorized"]!=false||actual["actualNativeBlocker"]["executionEstablished"]!=false{return Err("E_EVIDENCE: actual blocked pure source goal required".into());}
 let profile=s.answers["valueFreeGoalProfileCandidate"].clone();let b=&profile["body"];
 if profile["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||b["historicalInputOrOutputValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: original blocked goal profile changed".into());}
 let objective=b["originalObjective"].as_str().ok_or("E_SCOPE: original blocked objective")?;
 let root=b["originalSource"].as_str().ok_or("E_SCOPE: original blocked objective source")?;
 let stamp=recovery_scope_stamp(s)?;
 let mut failed=b["actualPriorFailedClosureDigests"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())).map(str::to_owned).collect::<BTreeSet<_>>();
 let exact=b["originalExactCandidateClosureDigest"].as_str().filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit()));
 if let Some(pin)=exact{failed.insert(pin.to_owned());}
 let mut roots=b["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 roots.extend(stamp["currentOriginalSourcePins"].as_array().into_iter().flatten().filter_map(|r|r["sourceId"].as_str()).map(str::to_owned));roots.insert(root.to_owned());
 let body=json!({"originalObjective":objective,"originalSource":root,"originalObjectiveSha256":sha(objective),
  "currentGoalDraftDigest":b["originalGoalDraftDigest"],"sourceDependencies":roots,
  "selectedOriginalSourcePins":stamp["currentOriginalSourcePins"],"originalObjectiveAnalysis":if s.objective_analysis["originalObjective"]==objective{s.objective_analysis.clone()}else{Value::Null},
  "actualBlockedRecovery":{"actualBlockedReceiptDigest":sha(&actual.to_string()),"actualBlockedNode":actual["node"],"actualFailedCapabilityDigest":actual["actualNativeBlocker"]["skillDigest"],
   "actualCompletedPrefixReceiptDigest":sha(&actual["completedReceipts"].to_string()),"originalUnchangedRecoveryScopeDigest":sha(&stamp.to_string()),"actualFailedExactClosureDigests":failed,"actualExactBlockedClosureAvailable":exact.is_some(),"sameFailedInputsMayNotBeReplayed":true},
  "historicalValuesRetained":false,"externalEffectsAuthorized":false});
 retain_pending_original_goal(s,body);Ok(())
}
pub(super) fn resume(s:&mut Interaction,grant:&Value,c:&AtomicBool)->R<bool>{
 if !(cue(&s.text)||confirmation(&s.text))||!s.objective_analysis_authorized||!s.meaning.is_null(){return Ok(false);}
 let prior=s.discourse[KEY].clone();let b=&prior["body"];if b.is_null()||!pending_scope_current(s,b)||live_lifecycle_blocked(s,b){return Ok(false);}
 if prior["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||b["originalObjectiveSha256"].as_str()!=Some(sha(b["originalObjective"].as_str().unwrap_or("")).as_str())||
   b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: retained original source objective changed".into());}
 let objective=b["originalObjective"].as_str().ok_or("E_INTEGRITY: retained exact original objective")?.to_owned();
 let root=b["originalSource"].as_str().ok_or("E_INTEGRITY: retained original objective source")?.to_owned();
 // Previous goal source pins are context only. A changed or missing original
 // evidence source cannot restore old input values; goal discovery recomputes.
 let confirm=confirmation(&s.text);
 if confirm&&b["exactPureSourceCandidateDigest"].is_null(){return Ok(false);}
 if b["actualBlockedRecovery"].is_object()&&b["actualPriorOrdinarySourceOutcomeErrorWitnessDigest"].is_null(){
  let current=recovery_scope_stamp(s)?;
  if b["actualBlockedRecovery"]["originalUnchangedRecoveryScopeDigest"].as_str()==Some(sha(&current.to_string()).as_str())&&b["actualBlockedRecovery"]["actualExactBlockedClosureAvailable"]!=true{
   s.meaning=json!({"act":"source-grounded-objective-discovery","composition":"actual-blocked-source-goal-unchanged-recovery/1","utteranceSource":s.source,"originalGoalSource":root,"operandSources":b["sourceDependencies"]});
   s.answers=json!({"status":"source-grounded-original-goal-unchanged-blocker","actualPriorBlockedRecovery":b["actualBlockedRecovery"],"unchangedFailedInputsReplayed":false,"externalEffectsAuthorized":false});
   s.responses.push(json!({"text":"The original source and retained capability identities are unchanged since the actual failed computation. I have not repeated it. Supply the corrected original input or a newly qualified mechanism, and I can reconsider the objective."}));
   s.phase="done".into();s.pending=None;s.blocker=Value::Null;return Ok(true);
  }
 }
 let original_analysis=b.get("originalObjectiveAnalysis").filter(|r|r.is_object());prepare_read_seed_for_continuation(s,b);
 let result=plan(s,&objective,&root,original_analysis,if confirm{Some(b)}else{None},grant,c)?;if !result{s.meaning=Value::Null;}Ok(result)
}

/// The original, already admitted pure native objective may try a
/// different exact dependency closure after a genuine failure. The failed
/// recipe itself is excluded under the unchanged source/capability stamp.
/// This does not authorize effects or run a newly proposed/ambiguous goal.
pub(super) fn retry_original_pure(s:&mut Interaction,grant:&Value,c:&AtomicBool)->R<bool>{
 if c.load(Ordering::Acquire)||!s.objective_analysis_authorized||s.meaning["act"]!="source-grounded-native-goal"||grant["work"].as_u64().unwrap_or(0)==0{return Ok(false);}
 let record=s.discourse[KEY].clone();let b=&record["body"];let recovery=&b["actualBlockedRecovery"];
 if b["originalSource"]!=s.source||b["originalObjectiveSha256"]!=sha(&s.text)||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||record["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||recovery["actualExactBlockedClosureAvailable"]!=true||recovery["actualFailedExactClosureDigests"].as_array().is_none_or(|v|v.is_empty()){return Ok(false);}
 let Some(original)=b["originalObjective"].as_str()else{return Ok(false);};let root=s.source.clone();
 if recovery["originalUnchangedRecoveryScopeDigest"]!=sha(&recovery_scope_stamp(s)?.to_string()){return Ok(false);}
 let available=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if super::interaction_admission_extent(s)?.saturating_mul(8)>available/2{return Ok(false);}
 let analysis=b.get("originalObjectiveAnalysis").filter(|a|a.is_object());
 if plan(s,original,&root,analysis,None,grant,c)?{
  if s.answers.is_object(){s.answers["actualPriorPureFailureRecovery"]=recovery.clone();}return Ok(true)
 }
 Ok(false)
}

/// Ordinary unresolved native questions use the same conceptual
/// investigation as Work. The existing typed semantic evidence gap is
/// preserved; this supplements it with exact current role/claim contrasts,
/// without granting a public read or inventing a source answer.
pub(super) fn observe_conceptual_investigation(s:&mut Interaction,c:&AtomicBool,budget:u64)->R<()>{
 if budget<64||c.load(Ordering::Acquire){return Ok(());}
 let state=s.answers["status"].as_str().unwrap_or("");let unresolved=matches!(state,"unknown"|"planning-evidence-required"|"ordinary-original-source-goal-discovery")||s.phase=="blocked";
 if !unresolved{return Ok(());}
 let accepted=super::meaning_context::accepted_context_projection(s)?;let projection=crate::cognition::experience_acquisition::project_accepted(&accepted,&s.text);
 let studies=s.evidence.reviewed_work_research_studies()?;if projection.is_null()&&studies.is_empty(){return Ok(());}
 let(observations,scopes)=actual_original_observations(s)?;
 let q=json!({"objective":s.text,"acceptedMeaningExperienceProjection":projection,"sourceObservations":observations,"sourceScopes":scopes,"catalog":s.integration_catalog,"sourceResearchStudies":studies,"actualContinualExperienceMemory":super::continual_memory::snapshot(s),"grant":{"work":budget},"externalEffectsAuthorized":false});
 let mut goal=s.answers["actualNativeGoalPlan"]["draft"].clone();if goal.is_null(){goal=s.answers["candidateNextDiscovery"]["goalDraft"].clone();}
 if goal.is_null(){let e=&s.answers["evidenceGap"];if e["observationEstablished"]==false&&e["externalEffectsAuthorized"]==false{if let Some(role)=e["candidateObservation"]["predicate"].as_str(){goal=json!({"body":{"missingEvidence":[{"logicalRole":role,"requiredShape":{"kind":"source-qualified-query-answer"},"reason":"actual native unresolved evidence gap","actualOriginalGapDigest":sha(&e.to_string())}]},"digest":sha(&e.to_string())});}}}
 let investigation=match crate::cognition::research_investigation::derive(&q,&goal,&Value::Null,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE:")=>{s.answers["actualSharedConceptualInvestigationResourceBlocker"]=json!({"actualResourceReason":e,"originalQuestionRemainsUnresolved":true,"externalEffectsAuthorized":false});return Ok(());},Err(e)=>return Err(e)};
 if investigation.is_object(){s.answers["actualSharedConceptualInvestigation"]=investigation;}Ok(())
}
