//! Ordinary questions about this intelligence's actual operational state
//! select the existing scoped host inventory operation. The host refreshes
//! actual source/runtime/permission/receipt observations before native model
//! synthesis. No external authority or sensor capture is introduced.
use super::*;
#[path="operational_self_dialogue/own_inquiry.rs"] mod own_inquiry;
#[path="operational_self_dialogue/scope.rs"] mod scope;
pub(super) fn own_process_proof(s:&Interaction)->bool{own_inquiry::verified(s)}
pub(super) fn own_process_review(s:&Interaction)->Option<Value>{own_inquiry::proof_review(s)}
const LAST:&str="lastOperationalSelfObservation";
pub(super) fn begin(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if !s.meaning.is_null()||!s.objective_analysis_authorized{return Ok(false);}
 if own_inquiry::answer(s,grant,c)?{return Ok(true);}
 // The same exact current original contract is shared with the executive.
 // Do not admit generic operational words or an addressed participant as
 // proof that the owner asked for the inventory rather than an outcome.
 let language=super::source_requested_operation::language_for_structure(s,grant)?;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let model=if language=="en"{control_language_structure::embedded::model(memory/2).ok()}else{control_language_structure::multilingual_pack::get(&language,memory/2).ok().flatten().map(|p|&p.model)};let Some(model)=model else{return Ok(false);};
 let contract=super::source_requested_operation::request_contract(s,model,memory,c)?;let Some(actual_source_intent)=scope::acquire(s,model,&contract,grant,c)?else{return Ok(false);};
 let foreground=super::source_presence_state::current_foreground_operational_context(s,grant,c)?.filter(|v|v["schema"]=="asterion.control.native-foreground-operational-context/1"&&v["actualOriginalQuestionSource"]==s.source&&v["actualOriginalQuestionSha256"]==asterion_store::persistence::hash(s.text.as_bytes())&&v["actualOriginalProjectIdentity"]==json!(super::meaning_context::project_identity(s))&&v["actualSourcePacketLease"]==json!(super::meaning_context::ephemeral_elysium_context(s))&&v["sensorCaptureAuthorized"]==false&&v["externalEffectsAuthorized"]==false);let current_scope=super::source_agenda::current_scope_capability_report(s);let mut boundary_grant=grant.clone();boundary_grant["work"]=json!(grant["work"].as_u64().unwrap_or(0)/6);let(boundary,boundary_used)=match dialogue::own_capability_boundary_with_current(s,&current_scope,&boundary_grant,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>(Value::Null,0)};s.total_work=s.total_work.saturating_add(boundary_used);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let boundary_deferred=boundary.is_null()||crate::cognition::workspace::serialized_extent(&boundary)?.saturating_mul(4)>memory/8;let boundary=if boundary_deferred{Value::Null}else{boundary};let report=if crate::cognition::workspace::serialized_extent(&current_scope)?.saturating_mul(4)<=memory/8{current_scope}else{Value::Null};
 let plan=json!({"kind":"catalog","resource":"capabilities","originalOperationalQuestion":s.text,"actualOriginalOwnerSource":s.source,"actualCurrentNativeScopeCapabilityObservation":report,"actualCurrentOwnCapabilityBoundary":boundary,"actualCurrentOwnCapabilityBoundaryResourceOrEvidenceDeferred":boundary_deferred,"actualCurrentAuthenticatedForegroundOperationalContext":foreground,"actualCurrentNativeScopeReportDeferred":report.is_null(),"actualNativeSourceIntentEvidence":actual_source_intent,"refreshActualObservationRequired":true,"hostAuthorityGranted":false});
 s.meaning=json!({"act":"invoke","composition":"current-operational-self-evidence/1","arguments":plan,"utteranceSource":s.source,"actualOriginalNativeSelfInquiryOperation":actual_source_intent,"hostAuthorityGranted":false});s.plan=plan;s.phase="awaiting-action".into();s.blocker=Value::Null;s.answers=json!({"status":"current-operational-self-observation-requested","externalEffectsAuthorized":false,"sensorCaptureAuthorized":false});Ok(true)
}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{s.discourse[LAST]["sourceRoot"].as_str().into_iter()}
pub(super) fn retract(s:&mut Interaction,removed:&BTreeSet<String>){if roots(s).any(|p|removed.contains(p)){if let Some(m)=s.discourse.as_object_mut(){m.remove(LAST);}}}
