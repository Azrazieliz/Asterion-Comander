//! Ordinary questions about this intelligence's actual operational state
//! select the existing scoped host inventory operation. The host refreshes
//! actual source/runtime/permission/receipt observations before native model
//! synthesis. No external authority or sensor capture is introduced.
use super::*;
mod own_inquiry;
pub(super) fn own_process_proof(s:&Interaction)->bool{own_inquiry::verified(s)}
const LAST:&str="lastOperationalSelfObservation";
pub(super) fn begin(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if !s.meaning.is_null()||!s.objective_analysis_authorized{return Ok(false);}
 if own_inquiry::answer(s,grant,c)?{return Ok(true);}
 let lower=s.text.trim().to_ascii_lowercase();let words=lower.split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).collect::<BTreeSet<_>>();
 let operational=["capabilities","capability","abilities","voice","recognition","synthesis","elysium","runtime","source","architecture","qualification","qualified","verified","installed","available","permissions","resources","limitations","tools","plugins","connectors","health","memory"].iter().any(|w|words.contains(w));
 let self_reference=["you","your","yourself","asterion","control","elysium"].iter().any(|w|words.contains(w));let question=lower.ends_with('?')||["what ","how ","which ","are ","can ","describe ","explain ","tell me ","show me "].iter().any(|prefix|lower.starts_with(prefix));
 let explicit=["what can you do","what are your capabilities","what are your limitations","what is your current state","what do you know about yourself","what are you capable of"].iter().any(|phrase|lower.starts_with(phrase));
 let followup=s.discourse[LAST]["snapshotDigest"].is_string()&&lower.starts_with("what about ")&&operational;
 let legacy=explicit||operational&&self_reference&&question||followup;
 let mut actual_source_intent=Value::Null;
 if !legacy{
  let language=super::source_requested_operation::language_for_structure(s,grant)?;
  let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
  let model=if language=="en"{control_language_structure::embedded::model(memory/2).ok()}else{control_language_structure::multilingual_pack::get(&language,memory/2).ok().flatten().map(|p|&p.model)};
  let Some(model)=model else{return Ok(false);};
  let contract=super::source_requested_operation::request_contract(s,model,memory,c)?;
  let current_self=contract["sourceTokens"].as_array().into_iter().flatten().any(|token|{
   let tag=token["observedStructuralTag"].as_str().unwrap_or("");let form=token["originalText"].as_str().unwrap_or("").to_ascii_lowercase();
   token["partOfSpeech"]=="PRON"&&tag.contains("Person=2")||matches!(form.as_str(),"asterion"|"elysium")||token["partOfSpeech"]=="PROPN"&&form=="control"
  });
  let retained_self=s.discourse[LAST]["snapshotDigest"].is_string();
  if !current_self&&!retained_self{return Ok(false);}
  let mut anchors=["describe","explain","identify","inspect","know","report","list","show","verify","understand","do","perform","act","suggest","propose","recommend"].iter().map(|lemma|json!({"lemma":lemma,"partOfSpeech":"v","sourceRole":"predicate"})).collect::<Vec<_>>();
  anchors.extend(["capability","ability","architecture","resource","memory","identity","state","permission","voice","tool","qualification","limitation","function","activity","action","work","task","initiative","proposal","reason"].iter().map(|lemma|json!({"lemma":lemma,"partOfSpeech":"n","sourceRole":"argument"})));
  let ontology=json!([{"operationId":"query-current-operational-self-evidence","requiresOriginalArgumentRole":true,"anchorConcepts":anchors}]);
  let proof=super::source_requested_operation::select(s,model,&ontology,grant,c)?;
  if proof["actualOriginalOperationGroundingComplete"]!=true||proof["actualOtherPrimaryRequestedOperationPresent"]!=false||proof["actualQualifiedRequestedOperationScopes"].as_array().is_none_or(|rows|rows.is_empty()||rows.iter().any(|r|r["actualRequestedNativeOperation"]!="query-current-operational-self-evidence")){return Ok(false);}
  actual_source_intent=proof;
 }
 let foreground=super::source_presence_state::current_foreground_operational_context(s,grant,c)?.filter(|v|v["schema"]=="asterion.control.native-foreground-operational-context/1"&&v["actualOriginalQuestionSource"]==s.source&&v["actualOriginalQuestionSha256"]==asterion_store::persistence::hash(s.text.as_bytes())&&v["actualOriginalProjectIdentity"]==json!(super::meaning_context::project_identity(s))&&v["actualSourcePacketLease"]==json!(super::meaning_context::ephemeral_elysium_context(s))&&v["sensorCaptureAuthorized"]==false&&v["externalEffectsAuthorized"]==false);let current_scope=super::source_agenda::current_scope_capability_report(s);let mut boundary_grant=grant.clone();boundary_grant["work"]=json!(grant["work"].as_u64().unwrap_or(0)/6);let(boundary,boundary_used)=match dialogue::own_capability_boundary_with_current(s,&current_scope,&boundary_grant,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>(Value::Null,0)};s.total_work=s.total_work.saturating_add(boundary_used);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let boundary_deferred=boundary.is_null()||crate::cognition::workspace::serialized_extent(&boundary)?.saturating_mul(4)>memory/8;let boundary=if boundary_deferred{Value::Null}else{boundary};let report=if crate::cognition::workspace::serialized_extent(&current_scope)?.saturating_mul(4)<=memory/8{current_scope}else{Value::Null};
 let plan=json!({"kind":"catalog","resource":"capabilities","originalOperationalQuestion":s.text,"actualOriginalOwnerSource":s.source,"actualCurrentNativeScopeCapabilityObservation":report,"actualCurrentOwnCapabilityBoundary":boundary,"actualCurrentOwnCapabilityBoundaryResourceOrEvidenceDeferred":boundary_deferred,"actualCurrentAuthenticatedForegroundOperationalContext":foreground,"actualCurrentNativeScopeReportDeferred":report.is_null(),"actualNativeSourceIntentEvidence":actual_source_intent,"refreshActualObservationRequired":true,"hostAuthorityGranted":false});
 s.meaning=json!({"act":"invoke","composition":"current-operational-self-evidence/1","arguments":plan,"utteranceSource":s.source,"actualOriginalNativeSelfInquiryOperation":actual_source_intent,"hostAuthorityGranted":false});s.plan=plan;s.phase="awaiting-action".into();s.blocker=Value::Null;s.answers=json!({"status":"current-operational-self-observation-requested","externalEffectsAuthorized":false,"sensorCaptureAuthorized":false});Ok(true)
}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{s.discourse[LAST]["sourceRoot"].as_str().into_iter()}
pub(super) fn retract(s:&mut Interaction,removed:&BTreeSet<String>){if roots(s).any(|p|removed.contains(p)){if let Some(m)=s.discourse.as_object_mut(){m.remove(LAST);}}}
