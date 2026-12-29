//! An independently observed foreground owner tap can carry an exact
//! interrupted voice objective into an ordinary *typed* native turn.
//! There is no current microphone receipt, acoustic candidate or speech
//! time in this route. The event is lease-only, never durable owner evidence.
use super::super::*;
use semantic::Epistemic;

fn exact(v:&str)->String{asterion_store::persistence::hash(v.as_bytes())}
fn fact_ref(root:&str,f:&Fact)->Option<Value>{Some(json!({"sourceRoot":root,"sourceFactId":f.id,"sourceFactDigest":asterion_store::persistence::hash(&serde_json::to_vec(f).ok()?)}))}
fn voice_fact<'a>(s:&'a Interaction,root:&str,predicate:&str,epistemic:Epistemic)->Option<&'a Fact>{
 let(_,facts)=s.evidence.original_voice_facts().find(|(k,_)|*k==root)?;
 let mut rows=facts.iter().filter(|f|!f.atom.negative&&f.valid.contains(s.time)&&f.sources.as_slice()==[root]&&f.epistemic==epistemic&&f.atom.predicate==predicate&&f.atom.arguments.len()==2&&f.atom.arguments[0]==root);
 let first=rows.next()?;rows.next().is_none().then_some(first)
}
/// Reopen the independently admitted host event and prior real voice source.
/// Historical target identity is a host-bound typed dispatch pin, not a
/// claim that the target's meaning was admitted or any action completed.
pub(super) fn reopen(s:&Interaction,root:&str)->Option<Value>{
 let lease=meaning_context::ephemeral_elysium_context(s)?;let generation=s.evidence.source_packet_generation()?;
 if !evidence::packet_source_allowed(lease,generation,root){return None;}
 let(_,pin,kind,text,facts)=s.evidence.original_elysium_presence_sources().find(|(r,_,_,_,_)|*r==root)?;
 if kind!="typed-observation"||root.strip_prefix("reviewed-elysium-presence:")!=Some(pin)||exact(text)!=pin||facts.len()!=1{return None;}
 let body:Value=serde_json::from_str(text).ok()?;let f=&facts[0];
 if f.id!=format!("{root}:source:fact")||f.epistemic!=Epistemic::Observed||f.atom.negative||!f.valid.contains(s.time)||f.atom.predicate!="elysium_actual_owner_native_dialogue_interruption"||f.sources.as_slice()!=[root]||f.atom.arguments.as_slice()!=[json!(root),body.clone()]||
 body["schema"]!="asterion.control.elysium-native-owner-interruption/1"||body["actualOriginalSourcePacketLease"]!=lease||body["actualOrdinaryTextContinuationNotSpeech"]!=true||body["ownerReadOrUnderstoodEstablished"]!=false||body["ownerApprovalOrNewExecutionEstablished"]!=false||body["externalEffectsAuthorized"]!=false{return None;}
 let owner=body["actualOriginalUtteranceSource"].as_str()?;let voice=body["actualOriginalReviewedVoiceSourceRoot"].as_str()?;let target=body["actualTargetOrdinaryTextSource"].as_str()?;let target_pin=body["actualTargetOrdinaryTextSha256"].as_str()?;
 if !meaning_context::contextual_owner_source(s,owner)||!meaning_context::contextual_owner_source(s,target)||owner==target||target_pin.len()!=64||!target_pin.bytes().all(|b|b.is_ascii_hexdigit())||body["actualSourceRoots"]!=json!([voice,owner,target])||!evidence::packet_source_allowed(lease,generation,voice)||!evidence::packet_source_allowed(lease,generation,owner)||!evidence::packet_source_allowed(lease,generation,target){return None;}
 if target==s.source&&exact(&s.text)!=target_pin{return None;}
 // Reject substitution of an actual current accepted acoustic dispatch
 // even if its transcript happens to match a formerly typed objective.
 if s.evidence.original_voice_facts().any(|(_,facts)|facts.iter().any(|f|f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt"&&f.atom.arguments.get(1).is_some_and(|r|r["actualNativeUtteranceSource"]==target))){return None;}
 let tap=&body["actualOwnerInterruption"];let at=tap["actualOwnerInterruptionElapsedMs"].as_u64()?;
 if tap["actualPreviousReviewedVoiceSourceRoot"]!=voice||!source_native_voice_revision::interruption_observation_valid(tap){return None;}
 let p=voice_fact(s,voice,"preview_reviewed_foreground_pcm_capture_receipt",Epistemic::Observed)?;
 let r=voice_fact(s,voice,"preview_reviewed_native_speech_candidate_receipt",Epistemic::Hypothesis)?;
 let pcm=&p.atom.arguments[1]["actualForegroundPcmCaptureReceipt"];let rec=&r.atom.arguments[1];
 let candidate_text=rec["actualRecognitionCandidateText"].as_str().filter(|v|!v.trim().is_empty())?;
 if pcm["actualNativeVoiceTurnEpoch"]!=tap["actualPreviousHostVoiceTurnEpoch"]||pcm["actualCaptureClosedElapsedMs"].as_u64().is_none_or(|v|v>at)||pcm["microphoneClosureConfirmed"]!=true||rec["actualNativeUtteranceSource"]!=owner||rec["actualRecognitionCandidateTextSha256"]!=exact(candidate_text)||rec["actualAcceptedNativeRecognitionDispatch"]!=true||rec["speechRecognitionTruthOrGeneralCompetenceEstablished"]!=false||rec["speakerIdentityEstablished"]!=false{return None;}
 if matches!(tap["actualNativeInterruptedHostStage"].as_str(),Some("forming-response"|"forming-with-progressive-delivery"))&&tap["actualInterruptedPriorCandidateInputSha256"]!=rec["actualRecognitionCandidateTextSha256"]{return None;}
 Some(json!({"actualHostInterruptionBody":body,"actualHostInterruptionSourceRoot":root,"actualPriorReviewedPcm":pcm,"actualPriorAcceptedRecognition":rec,"actualOriginalSourceFactReferences":[fact_ref(voice,p)?,fact_ref(voice,r)?,fact_ref(root,f)?]}))
}
pub(super) fn current(s:&Interaction)->Option<Value>{
 let mut rows=s.evidence.original_elysium_presence_sources().filter_map(|(root,_,_,text,_)|{
  if !text.contains("asterion.control.elysium-native-owner-interruption/1"){return None;}
  let row=reopen(s,root)?;
  (row["actualHostInterruptionBody"]["actualTargetOrdinaryTextSource"]==s.source).then_some(row)
 });
 let first=rows.next()?;rows.next().is_none().then_some(first)
}
pub(super) fn current_delivery(s:&Interaction)->Value{
 if let Ok(voice)=meaning_context::current_voice_delivery(s){if voice["actualPriorReplyInterruption"].is_object(){return voice;}}
 let Some(row)=current(s)else{return Value::Null;};let body=&row["actualHostInterruptionBody"];
 json!({"actualVoiceSourceRoot":Value::Null,"actualPriorReplyInterruption":body["actualOwnerInterruption"],"actualCurrentHostInterruptionSourceRoot":row["actualHostInterruptionSourceRoot"],"actualCurrentOrdinaryTextSource":body["actualTargetOrdinaryTextSource"],"actualCurrentOrdinaryTextSha256":body["actualTargetOrdinaryTextSha256"]})
}
