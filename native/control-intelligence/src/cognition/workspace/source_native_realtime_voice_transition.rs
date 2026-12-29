//! An interruption is a native event in the *same* dialogue and perception
//! state, including the period before a response exists. A canceled native
//! computation is not a completed interpretation, and a final accepted
//! acoustic input remains an independently admitted candidate, not an
//! asserted speech fact or a command to repeat.
use super::*;
#[path="source_interrupted_original_visual.rs"] mod source_interrupted_original_visual;
const SCHEMA:&str="asterion.control.native-forming-response-transition/1";
const RETAINED:&str="nativeLiveInterruptedReadOnlyObjectives";
fn digest(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn exact(v:&str)->String{asterion_store::persistence::hash(v.as_bytes())}
fn stopped(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native forming-response transition".into())}else{Ok(())}}
fn row_live(f:&Fact,root:&str,s:&Interaction)->bool{!f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root&&f.atom.arguments.len()==2&&f.atom.arguments[0]==root}
fn reference(root:&str,f:&Fact)->Option<Value>{Some(json!({"sourceRoot":root,"sourceFactId":f.id,"sourceFactDigest":asterion_store::persistence::hash(&serde_json::to_vec(f).ok()?)}))}
/// The host projects only a selected, source-bound native meaning from its
/// already validated volatile checkpoint. Reopen all original dependencies
/// and the exact still-active source/model scope before treating this as a
/// conditional earlier meaning. No prior computation or answer is complete.
fn accepted_frontier(s:&Interaction,interruption:&Value,prior:&Value)->Option<Value>{
 let f=&interruption["actualInterruptedNativeSemanticFrontier"];if f["schema"]!="asterion.control.interrupted-native-semantic-frontier/1"||f["actualOriginalSource"]!=prior["actualNativeUtteranceSource"]||f["actualOriginalInputSha256"]!=prior["actualRecognitionCandidateTextSha256"]||f["actualOriginalNativeModelRevision"]!=s.model["revision"]||f["actualOriginalSourcePacketLease"].as_str()!=s.evidence.source_packet_lease()||f["actualNativeMeaningWitnessedInCheckpoint"]!=true||f["actualPriorAnswerCompletedOrAuthorized"]!=false||f["newCaptureOrExternalExecutionAuthorized"]!=false{return None;}
 let mut roots=meaning_context::roots(s);roots.extend(s.evidence.roots().map(str::to_owned));roots.insert(prior["actualNativeUtteranceSource"].as_str()?.into());
 let dependencies=f["actualOriginalSourceDependencies"].as_array()?;if dependencies.is_empty()||dependencies.iter().any(|r|r.as_str().is_none_or(|r|!roots.contains(r))){return None;}
 let meaning=&f["actualConditionalTypedNativeMeaning"];let atoms:Vec<Atom>=serde_json::from_value(meaning["atoms"].clone()).ok()?;if atoms.is_empty()||!meaning["act"].is_string()||atoms.iter().any(|a|a.validate(false).is_err()){return None;}
 Some(json!({"actualEarlierNativeCheckpointDigest":f["actualOriginalNativeCheckpointDigest"],"actualEarlierNativeSelectedMeaningSha256":f["actualSelectedNativeMeaningSha256"],"actualEarlierNativeSourceDependencies":dependencies,"actualEarlierNativeModelRevision":f["actualOriginalNativeModelRevision"],"actualConditionalTypedNativeMeaning":meaning,"actualCompleteEarlierReadOnlyObjectiveCandidate":f["actualCompleteEarlierReadOnlyObjectiveCandidate"],"actualHostProjectedPreviouslySelectedMeaningNotReparsedTranscript":true,"priorAnswerOrExecutionEstablished":false}))
}
/// Exact original accepted candidate pair and host clock, distinct from
/// the inferred meaning. The current recognition remains the only input
/// accepted for ordinary dispatch, and the previous candidate only context.
/// Reopen only the observed progressive source provenance. A retired
/// semantic dependency cannot survive as currently valid proof merely
/// because the earlier physical device event really happened.
fn progressive_source_roots(s:&Interaction,tap:&Value,prior:&Value)->Option<BTreeSet<String>>{
 if tap["actualNativeInterruptedHostStage"]!="forming-with-progressive-delivery"{return Some(BTreeSet::new());}
 let p=&tap["actualProgressiveProofDeliveryAtInterruption"];let lease=s.evidence.source_packet_lease()?;let gen=s.evidence.source_packet_generation()?;
 if p["actualOriginalOwnerSource"]!=prior["actualNativeUtteranceSource"]||p["actualOriginalInputSha256"]!=prior["actualRecognitionCandidateTextSha256"]||p["actualOriginalSourcePacketLease"]!=lease||p["actualOriginalSourcePacketGeneration"].as_u64().is_none_or(|v|v==0||v>gen){return None;}
 let roots=p["actualOriginalProofSourceRoots"].as_array()?.iter().map(|r|r.as_str().map(str::to_owned)).collect::<Option<BTreeSet<_>>>()?;
 (!roots.is_empty()&&roots.iter().all(|r|evidence::packet_source_allowed(lease,gen,r))).then_some(roots)
}
fn preserve_progressive_source(s:&Interaction,tap:&Value,prior:&Value,normalized:&mut Value,roots:&mut BTreeSet<String>){
 if let Some(actual)=progressive_source_roots(s,tap,prior){roots.extend(actual);}else if let Some(r)=normalized.as_object_mut(){r.remove("actualProgressiveProofDeliveryAtInterruption");r.insert("actualProgressiveProofScopeRetiredOrUnresolved".into(),json!(true));}
}
fn current_text_context(s:&Interaction,host:&Value)->Value{
 let body=&host["actualHostInterruptionBody"];let prior=&host["actualPriorAcceptedRecognition"];let pcm=&host["actualPriorReviewedPcm"];let tap=&body["actualOwnerInterruption"];
 if !matches!(tap["actualNativeInterruptedHostStage"].as_str(),Some("forming-response"|"forming-with-progressive-delivery")){return Value::Null;}
 let frontier=accepted_frontier(s,tap,prior);let mut normalized=tap.clone();if frontier.is_none()&&tap["actualInterruptedNativeSemanticFrontier"].is_object(){if let Some(row)=normalized.as_object_mut(){row.remove("actualInterruptedNativeSemanticFrontier");row.insert("actualPriorNativeSelectedFrontierNotCarried".into(),json!(true));}}
 let mut roots=body["actualSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 if let Some(root)=host["actualHostInterruptionSourceRoot"].as_str(){roots.insert(root.to_owned());}preserve_progressive_source(s,tap,prior,&mut normalized,&mut roots);
 if let Some(f)=&frontier{roots.extend(f["actualEarlierNativeSourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
 let mut out=json!({"schema":SCHEMA,"actualOriginalInterruptedGoalSource":prior["actualNativeUtteranceSource"],"actualPreviousReviewedVoiceSourceRoot":body["actualOriginalReviewedVoiceSourceRoot"],"actualCurrentReviewedVoiceSourceRoot":Value::Null,
  "actualCurrentHostInterruptionSourceRoot":host["actualHostInterruptionSourceRoot"],"actualCurrentOrdinaryTextSource":body["actualTargetOrdinaryTextSource"],"actualCurrentOrdinaryTextSha256":body["actualTargetOrdinaryTextSha256"],
  "actualExactPreviousRecognitionCandidateSha256":prior["actualRecognitionCandidateTextSha256"],"actualExactCurrentRecognitionCandidateSha256":Value::Null,
  "actualCurrentForegroundInterruptionReceipt":normalized,"actualAuthenticatedInterruptedNativeSemanticFrontier":frontier,"actualOriginalAcceptedCandidateMeaningNotAcquired":tap.get("actualInterruptedNativeSemanticFrontier").is_none()&&tap["actualPriorNativeSelectedFrontierNotCarried"]!=true,"actualEarlierCandidateReadOnlyQualifiedAtRetention":frontier.as_ref().is_some_and(|f|f["actualCompleteEarlierReadOnlyObjectiveCandidate"]==true),
  "actualOriginalSourceFactReferences":host["actualOriginalSourceFactReferences"],"actualOriginalSourceRoots":roots,"actualRelevantReviewedVisualEndpointTransitions":[],"actualOriginalSameLeaseHostEventOrderMs":[pcm["actualCaptureClosedElapsedMs"],tap["actualOwnerInterruptionElapsedMs"]],
  "actualTypedContinuationNotAnAcousticObservation":true,"actualInterruptedPriorInterpretationOrAnswerCompletionEstablished":false,"actualInterruptingPersonOrSpokenWordsEstablished":false,"newCaptureOrExternalExecutionAuthorized":false});
 out["actualInterruptedNativeSemanticFrontierDigest"]=json!(digest(&out));out
}
pub(super) fn current_context(s:&Interaction)->Value{
 let delivery=super::source_host_interruption_observation::current_delivery(s);
 if delivery["actualPriorReplyInterruption"]["actualNativeInterruptedHostStage"]=="forming-with-progressive-delivery"&&super::source_native_delivery_continuity::immediate(s).is_object(){return Value::Null;}
 if let Some(root)=delivery["actualCurrentHostInterruptionSourceRoot"].as_str(){return super::source_host_interruption_observation::reopen(s,root).map(|host|current_text_context(s,&host)).unwrap_or(Value::Null);}
 let interruption=&delivery["actualPriorReplyInterruption"];
 if !matches!(interruption["actualNativeInterruptedHostStage"].as_str(),Some("forming-response"|"forming-with-progressive-delivery")){return Value::Null;}
 let(Some(a),Some(b),Some(at))=(interruption["actualPreviousReviewedVoiceSourceRoot"].as_str(),delivery["actualVoiceSourceRoot"].as_str(),interruption["actualOwnerInterruptionElapsedMs"].as_u64())else{return Value::Null;};
 if a==b{return Value::Null;}
 let mut records=Vec::new();
 for root in [a,b]{
  let Some((_,facts))=s.evidence.original_voice_facts().find(|(k,_)|*k==root)else{return Value::Null;};
  let Some(p)=facts.iter().find(|f|row_live(f,root,s)&&f.epistemic==crate::cognition::semantic::Epistemic::Observed&&f.atom.predicate=="preview_reviewed_foreground_pcm_capture_receipt")else{return Value::Null;};
  let Some(r)=facts.iter().find(|f|row_live(f,root,s)&&f.epistemic==crate::cognition::semantic::Epistemic::Hypothesis&&f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt")else{return Value::Null;};
  let body=&p.atom.arguments[1];let pcm=&body["actualForegroundPcmCaptureReceipt"];let rec=&r.atom.arguments[1];
  let Some(text)=rec["actualRecognitionCandidateText"].as_str().filter(|v|!v.trim().is_empty())else{return Value::Null;};
  if rec["actualRecognitionCandidateTextSha256"]!=exact(text)||rec["speechRecognitionTruthOrGeneralCompetenceEstablished"]!=false||rec["speakerIdentityEstablished"]!=false||rec["actualAcceptedNativeRecognitionDispatch"]!=true{return Value::Null;}
  let(Some(pr),Some(rr))=(reference(root,p),reference(root,r))else{return Value::Null;};
  records.push((body,pcm,rec,pr,rr));
 }
 let (ap,ac,ar,arp,arr)=&records[0];let(bp,bc,br,brp,brr)=&records[1];
 if !super::super::source_native_voice_revision::same_foreground_scope(ap,bp)||
  ac["actualNativeVoiceTurnEpoch"]!=interruption["actualPreviousHostVoiceTurnEpoch"]||ar["actualRecognitionCandidateTextSha256"]!=interruption["actualInterruptedPriorCandidateInputSha256"]||
  ar["actualNativeUtteranceSource"]==s.source||br["actualNativeUtteranceSource"]!=s.source||br["actualRecognitionCandidateText"]!=s.text||
  ac["actualCaptureClosedElapsedMs"].as_u64().is_none_or(|t|t>at)||bc["actualCaptureOpenedElapsedMs"].as_u64().is_none_or(|t|t<at){return Value::Null;}
 // Only independently reviewed endpoint measurements within the
 // same exact host-source lease can revise the temporal visual context.
 // A changed pair proves sampled endpoints, not the instant/cause or
 // what either candidate speaker was referring to.
 let mut visual=Vec::new();let mut roots=BTreeSet::from([a.to_owned(),b.to_owned()]);
 let earlier_closed=ac["actualCaptureClosedElapsedMs"].as_u64().unwrap_or(at);let current_closed=bc["actualCaptureClosedElapsedMs"].as_u64().unwrap_or(at);
 for(root,fs)in s.evidence.original_visual_facts(){
  if !root.starts_with("reviewed-preview:"){continue;}
  let Some(f)=fs.iter().find(|f|row_live(f,root,s)&&f.epistemic==crate::cognition::semantic::Epistemic::Observed&&f.atom.predicate=="preview_original_same_lease_clock_receipt")else{continue;};
  let body=&f.atom.arguments[1];if !["actualCaptureGeneration","reviewedFrozenOriginalRasterRoot","actualFrozenPreviewElapsedMs","actualNativeWidth","actualNativeHeight"].iter().all(|k|body[*k]==ap[*k]){continue;}
  let(Some(lo),Some(hi),Some(x),Some(y))=(body["actualEarlierPreviewElapsedMs"].as_u64(),body["actualLaterPreviewElapsedMs"].as_u64(),body["actualEarlierSampledRgbSha256"].as_str(),body["actualLaterSampledRgbSha256"].as_str())else{continue;};
  if lo>=hi||hi<earlier_closed||lo>current_closed{continue;}
  let Some(r)=reference(root,f)else{continue;};roots.insert(root.to_owned());
  visual.push(json!({"actualReviewedVisualSourceRoot":root,"actualExactSameLeaseEndpointSourceReference":r,"actualOriginalEarlierAndLaterSampledRasterSha256":[x,y],"actualOriginalEndpointHostElapsedMs":[lo,hi],
   "actualEndpointRasterPinChanged":x!=y,"actualInterruptionWithinObservedEndpointInterval":lo<=at&&at<=hi,
   "physicalEventCauseIdentityOrChangeInstantEstablished":false}));
 }
 let native_frontier=accepted_frontier(s,interruption,ar);if let Some(f)=&native_frontier{roots.extend(f["actualEarlierNativeSourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
 let mut normalized_interruption=interruption.clone();preserve_progressive_source(s,interruption,ar,&mut normalized_interruption,&mut roots);if native_frontier.is_none()&&interruption["actualInterruptedNativeSemanticFrontier"].is_object(){if let Some(r)=normalized_interruption.as_object_mut(){r.remove("actualInterruptedNativeSemanticFrontier");r.insert("actualPriorNativeSelectedFrontierNotCarried".into(),json!(true));}}
 let mut out=json!({"schema":SCHEMA,"actualOriginalInterruptedGoalSource":ar["actualNativeUtteranceSource"],"actualPreviousReviewedVoiceSourceRoot":a,"actualCurrentReviewedVoiceSourceRoot":b,
  "actualExactPreviousRecognitionCandidateSha256":ar["actualRecognitionCandidateTextSha256"],"actualExactCurrentRecognitionCandidateSha256":br["actualRecognitionCandidateTextSha256"],
  "actualCurrentForegroundInterruptionReceipt":normalized_interruption,"actualAuthenticatedInterruptedNativeSemanticFrontier":native_frontier,"actualOriginalAcceptedCandidateMeaningNotAcquired":interruption.get("actualInterruptedNativeSemanticFrontier").is_none()&&interruption["actualPriorNativeSelectedFrontierNotCarried"]!=true,"actualEarlierCandidateReadOnlyQualifiedAtRetention":native_frontier.as_ref().is_some_and(|f|f["actualCompleteEarlierReadOnlyObjectiveCandidate"]==true),"actualOriginalSourceFactReferences":[arp,arr,brp,brr],
  "actualOriginalSourceRoots":roots,"actualRelevantReviewedVisualEndpointTransitions":visual,"actualOriginalSameLeaseHostEventOrderMs":[ac["actualCaptureClosedElapsedMs"],at,bc["actualCaptureOpenedElapsedMs"]],
  "actualInterruptedPriorInterpretationOrAnswerCompletionEstablished":false,"actualInterruptingPersonOrSpokenWordsEstablished":false,"newCaptureOrExternalExecutionAuthorized":false});
 out["actualInterruptedNativeSemanticFrontierDigest"]=json!(digest(&out));out
}
/// Retain the actual accepted candidate, not an earlier cached answer.
/// A selected proof that lost a dependency remains an unresolved source
/// objective, never authority to reinterpret against a later scope.
fn retained_scope(w:&Value)->(bool,bool,bool){
 let frontier=&w["actualAuthenticatedInterruptedNativeSemanticFrontier"];let receipt=&w["actualCurrentForegroundInterruptionReceipt"];
 let typed=frontier["actualCompleteEarlierReadOnlyObjectiveCandidate"]==true&&canonical(&frontier["actualConditionalTypedNativeMeaning"]).is_some();
 let pending=w["actualOriginalAcceptedCandidateMeaningNotAcquired"]==true&&frontier.is_null()&&receipt.get("actualInterruptedNativeSemanticFrontier").is_none()&&receipt["actualPriorNativeSelectedFrontierNotCarried"]!=true&&receipt["actualPriorOriginalContextPinRetired"]!=true;
 let lost=receipt["actualPriorNativeSelectedFrontierNotCarried"]==true||receipt["actualPriorOriginalContextPinRetired"]==true;
 (typed,pending,lost)
}
fn surviving_record(row:&Value,removed:&BTreeSet<String>,model:&Value)->Option<Value>{
 let mut body=row["body"].clone();let mut w=body["context"].clone();
 if w["actualOriginalSourceFactReferences"].as_array().is_none_or(|rows|rows.len()!=(if w["actualCurrentHostInterruptionSourceRoot"].is_string(){3}else{4})||rows.iter().any(|r|r["sourceRoot"].as_str().is_none_or(|v|removed.contains(v))))||w["actualOriginalInterruptedGoalSource"].as_str().is_none_or(|v|removed.contains(v))||w["actualCurrentOrdinaryTextSource"].as_str().is_some_and(|v|removed.contains(v)){return None;}
 let receipt=&w["actualCurrentForegroundInterruptionReceipt"];let frontier=&w["actualAuthenticatedInterruptedNativeSemanticFrontier"];
 let stale_frontier=(frontier.is_object()||receipt["actualInterruptedNativeSemanticFrontier"].is_object())&&(!super::super::source_presence_state::value_disjoint(frontier,removed)||!super::super::source_presence_state::value_disjoint(&receipt["actualInterruptedNativeSemanticFrontier"],removed)||body["actualOriginalNativeModelRevision"]!=model["revision"]);
 let stale_context=receipt["actualInterruptedOriginalContextPin"].is_object()&&!super::super::source_presence_state::value_disjoint(&receipt["actualInterruptedOriginalContextPin"],removed);
 if stale_frontier{w["actualAuthenticatedInterruptedNativeSemanticFrontier"]=Value::Null;if let Some(r)=w["actualCurrentForegroundInterruptionReceipt"].as_object_mut(){r.remove("actualInterruptedNativeSemanticFrontier");r.insert("actualPriorNativeSelectedFrontierNotCarried".into(),json!(true));}w["actualOriginalAcceptedCandidateMeaningNotAcquired"]=json!(false);w["actualEarlierCandidateReadOnlyQualifiedAtRetention"]=json!(false);}
 if stale_context{if let Some(r)=w["actualCurrentForegroundInterruptionReceipt"].as_object_mut(){r.remove("actualInterruptedOriginalContextPin");r.insert("actualPriorOriginalContextPinRetired".into(),json!(true));}w["actualOriginalAcceptedCandidateMeaningNotAcquired"]=json!(false);}
 let progressive=w["actualCurrentForegroundInterruptionReceipt"]["actualProgressiveProofDeliveryAtInterruption"].clone();
 if progressive.is_object()&&!super::super::source_presence_state::value_disjoint(&progressive,removed){if let Some(r)=w["actualCurrentForegroundInterruptionReceipt"].as_object_mut(){r.remove("actualProgressiveProofDeliveryAtInterruption");r.insert("actualProgressiveProofScopeRetiredOrUnresolved".into(),json!(true));}}
 if let Some(rows)=w["actualRelevantReviewedVisualEndpointTransitions"].as_array_mut(){rows.retain(|v|super::super::source_presence_state::value_disjoint(v,removed));}
 let mut roots=w["actualOriginalSourceFactReferences"].as_array()?.iter().filter_map(|r|r["sourceRoot"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 if let Some(target)=w["actualCurrentOrdinaryTextSource"].as_str(){roots.insert(target.to_owned());}
 if let Some(owner)=w["actualOriginalInterruptedGoalSource"].as_str().filter(|_|w["actualCurrentHostInterruptionSourceRoot"].is_string()){roots.insert(owner.to_owned());}
 roots.extend(w["actualCurrentForegroundInterruptionReceipt"]["actualProgressiveProofDeliveryAtInterruption"]["actualOriginalProofSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 roots.extend(w["actualRelevantReviewedVisualEndpointTransitions"].as_array().into_iter().flatten().filter_map(|r|r["actualReviewedVisualSourceRoot"].as_str()).map(str::to_owned));
 roots.extend(w["actualAuthenticatedInterruptedNativeSemanticFrontier"]["actualEarlierNativeSourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 w["actualOriginalSourceRoots"]=json!(roots);if let Some(o)=w.as_object_mut(){o.remove("actualInterruptedNativeSemanticFrontierDigest");}w["actualInterruptedNativeSemanticFrontierDigest"]=json!(digest(&w));
 let (typed,pending,lost)=retained_scope(&w);if !typed&&!pending&&!lost{return None;}
 body["schema"]=json!("asterion.control.live-interrupted-original-objective/2");body["actualUninterpretedOriginalCandidateRetainedOnlyForExplicitUnderstanding"]=json!(pending);body["actualReadOnlyScopeAlreadyIndependentlyQualified"]=json!(typed);body["actualPreviouslySelectedScopeNowUnresolved"]=json!(lost);body["context"]=w;body["actualOriginalNativeModelRevision"]=model["revision"].clone();Some(json!({"digest":digest(&body),"body":body}))
}
fn retained_records(s:&Interaction)->Vec<Value>{
 let Some(lease)=s.evidence.source_packet_lease()else{return vec![];};if !s.source.starts_with("transient:"){return vec![];}
 let mut live=meaning_context::roots(s);live.extend(s.evidence.roots().map(str::to_owned));live.insert(s.source.clone());
 let mut records=vec![];
 for row in s.discourse[RETAINED].as_array().into_iter().flatten(){let body=&row["body"];let w=&body["context"];
  let (typed,pending,lost)=retained_scope(w);
  if row["digest"]!=digest(body)||body["actualLiveSourcePacketLease"]!=lease||body["actualProjectIdentity"]!=json!(meaning_context::project_identity(s))||body["previousAnswerOrExecutionEstablished"]!=false||w["schema"]!=SCHEMA||(!typed&&!pending&&!lost)||!matches!(body["schema"].as_str(),Some("asterion.control.live-interrupted-read-only-objective/1"|"asterion.control.live-interrupted-original-objective/2")){continue;}
  let mut exact=w.clone();if let Some(o)=exact.as_object_mut(){o.remove("actualInterruptedNativeSemanticFrontierDigest");}if w["actualInterruptedNativeSemanticFrontierDigest"]!=digest(&exact){continue;}
  // Earlier interrupted input may never have reached the common graph;
  // only its actual independently accepted source receipt can supply that
  // source identity, not caller-provided historical text.
  let mut current_roots=live.clone();let host=if let Some(root)=w["actualCurrentHostInterruptionSourceRoot"].as_str(){
   let Some(h)=super::source_host_interruption_observation::reopen(s,root)else{continue;};let b=&h["actualHostInterruptionBody"];
   let saved=&w["actualCurrentForegroundInterruptionReceipt"];let original=&b["actualOwnerInterruption"];
   if w["actualCurrentOrdinaryTextSource"]!=b["actualTargetOrdinaryTextSource"]||w["actualCurrentOrdinaryTextSha256"]!=b["actualTargetOrdinaryTextSha256"]||w["actualOriginalInterruptedGoalSource"]!=b["actualOriginalUtteranceSource"]||w["actualPreviousReviewedVoiceSourceRoot"]!=b["actualOriginalReviewedVoiceSourceRoot"]||
    saved["actualPreviousHostVoiceTurnEpoch"]!=original["actualPreviousHostVoiceTurnEpoch"]||saved["actualOwnerInterruptionElapsedMs"]!=original["actualOwnerInterruptionElapsedMs"]||w["actualOriginalSourceFactReferences"]!=h["actualOriginalSourceFactReferences"]{continue;}
   current_roots.extend(b["actualSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));Some(h)
  }else{None};
  let Some(references)=w["actualOriginalSourceFactReferences"].as_array().filter(|v|v.len()==(if host.is_some(){3}else{4}))else{continue;};let mut valid=true;
  for r in references{let Some(root)=r["sourceRoot"].as_str()else{valid=false;break;};if host.as_ref().is_some_and(|h|h["actualHostInterruptionSourceRoot"]==root){continue;}let Some((_,facts))=s.evidence.original_voice_facts().find(|(k,_)|*k==root)else{valid=false;break;};let Some(f)=facts.iter().find(|f|row_live(f,root,s)&&reference(root,f).as_ref()==Some(r))else{valid=false;break;};
   if f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt"{let rec=&f.atom.arguments[1];if let Some(source)=rec["actualNativeUtteranceSource"].as_str().filter(|v|v.starts_with("transient:")&&rec["actualAcceptedNativeRecognitionDispatch"]==true){current_roots.insert(source.to_owned());}}
  }
  if let(Some(lease),Some(gen))=(s.evidence.source_packet_lease(),s.evidence.source_packet_generation()){current_roots.extend(w["actualCurrentForegroundInterruptionReceipt"]["actualProgressiveProofDeliveryAtInterruption"]["actualOriginalProofSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|r|evidence::packet_source_allowed(lease,gen,r)).map(str::to_owned));}
  if !valid||w["actualOriginalSourceRoots"].as_array().is_none_or(|v|v.is_empty()||v.iter().any(|r|r.as_str().is_none())){continue;}
  let absent=w["actualOriginalSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|r|!current_roots.contains(*r)).map(str::to_owned).collect::<BTreeSet<_>>();
  if absent.is_empty()&&(!typed||body["actualOriginalNativeModelRevision"]==s.model["revision"]){records.push(row.clone());}else if let Some(recovered)=surviving_record(row,&absent,&s.model){records.push(recovered);}
 }
 records
}
fn store_retained(s:&mut Interaction,w:&Value,grant:&Value)->Result<(),String>{
 let Some(lease)=s.evidence.source_packet_lease().map(str::to_owned)else{return Ok(());};let (typed,pending,lost)=retained_scope(w);
 if !s.source.starts_with("transient:")||(!typed&&!pending&&!lost){return Ok(());}
 let mut rows=retained_records(s);rows.retain(|r|r["body"]["context"]["actualOriginalInterruptedGoalSource"]!=w["actualOriginalInterruptedGoalSource"]);
 let body=json!({"schema":"asterion.control.live-interrupted-original-objective/2","actualUninterpretedOriginalCandidateRetainedOnlyForExplicitUnderstanding":pending,"actualReadOnlyScopeAlreadyIndependentlyQualified":typed,"actualPreviouslySelectedScopeNowUnresolved":lost,"actualLiveSourcePacketLease":lease,"actualProjectIdentity":meaning_context::project_identity(s),"actualOriginalNativeModelRevision":s.model["revision"],"context":w,"previousAnswerOrExecutionEstablished":false});rows.push(json!({"digest":digest(&body),"body":body}));
 let budget=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/48;
 // Retain original existing records rather than silently erase another
 // outstanding objective to make this latest one appear unique.
 if crate::cognition::engineering::resident_bytes(&json!(rows))?.saturating_mul(2)<=budget{s.discourse[RETAINED]=json!(rows);}Ok(())
}
fn forget_retained(s:&mut Interaction,w:&Value){let mut rows=retained_records(s);rows.retain(|r|r["body"]["context"]["actualOriginalInterruptedGoalSource"]!=w["actualOriginalInterruptedGoalSource"]);s.discourse[RETAINED]=json!(rows);}
pub(super) fn surviving_after_retraction(s:&Interaction,removed:&BTreeSet<String>)->BTreeMap<String,Value>{let rows=retained_records(s).into_iter().filter_map(|r|surviving_record(&r,removed,&s.model)).collect::<Vec<_>>();let mut out=BTreeMap::new();if !rows.is_empty(){out.insert(RETAINED.into(),json!(rows));}out}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut out=BTreeSet::new();for row in retained_records(s){let w=&row["body"]["context"];out.extend(w["actualOriginalSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));if let Some(source)=w["actualOriginalInterruptedGoalSource"].as_str(){out.insert(source.into());}}out}
pub(super) fn pending_contexts(s:&Interaction)->Vec<Value>{retained_records(s).into_iter().map(|row|row["body"]["context"].clone()).collect()}
pub(super) fn context(s:&Interaction)->Value{
 let current=current_context(s);if current.is_object(){return current;}
 let rows=retained_records(s);if rows.len()==1{return rows[0]["body"]["context"].clone();}
 if rows.len()>1{let mut body=json!({"schema":"asterion.control.competing-live-interrupted-objectives/1","actualCompetingInterruptedOriginalObjectives":rows.iter().map(|r|&r["body"]["context"]).collect::<Vec<_>>(),"actualCompetingOriginalSourceObjectivesNotPreQualifiedReadOnly":rows.iter().any(|r|r["body"]["actualReadOnlyScopeAlreadyIndependentlyQualified"]!=true),"newCaptureOrExternalExecutionAuthorized":false});body["actualInterruptedNativeSemanticFrontierDigest"]=json!(digest(&body));return body;}
 Value::Null
}
fn prior_text<'a>(s:&'a Interaction,w:&Value)->Option<(&'a str,&'a str)>{
 let root=w["actualPreviousReviewedVoiceSourceRoot"].as_str()?;
 let(_,facts)=s.evidence.original_voice_facts().find(|(k,_)|*k==root)?;
 let f=facts.iter().find(|f|row_live(f,root,s)&&f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt")?;
 let body=&f.atom.arguments[1];let text=body["actualRecognitionCandidateText"].as_str()?;
 if w["actualExactPreviousRecognitionCandidateSha256"]!=exact(text){return None;}Some((text,body["actualRecognitionLanguage"].as_str().unwrap_or("auto")))
}
fn canonical(m:&Value)->Option<Value>{
 let act=m["act"].as_str()?;
 if !compound::is_read_only(m)||m["unresolvedReferences"].as_array().is_some_and(|v|!v.is_empty())||m["unresolvedReferences"].as_object().is_some_and(|v|!v.is_empty())||m["externalEffectsAuthorized"]==true{return None;}
 let mut q=json!({"act":act});if act=="scoped-quantified-query"{let rows=m["readings"].as_array()?;if rows.is_empty(){return None;}for row in rows{let premises:Vec<Atom>=serde_json::from_value(row["premises"].clone()).ok()?;let conclusion:Atom=serde_json::from_value(row["conclusion"].clone()).ok()?;if premises.is_empty()||premises.iter().any(|a|a.validate(false).is_err())||conclusion.validate(false).is_err()||row["quantifierScope"]["boundVariable"]["var"].as_str().is_none_or(str::is_empty){return None;}}q["readings"]=m["readings"].clone();}
 else{let atoms=serde_json::from_value::<Vec<Atom>>(m["atoms"].clone()).ok()?;if atoms.is_empty()||atoms.iter().any(|a|a.validate(false).is_err()){return None;}q["atoms"]=json!(atoms);}
 // Preserve actual native operators, scope, polarity, typed answer
 // projection and constraints. The earlier lexical span is not a span in
 // the current short continuation request.
 for k in ["explain","excludedBinding","queryExcluded","queryProjection","aggregate","countVariable","countDistinct","alternatives","projection","requestedBindings","queryScope","scopedQuantifier","quantifier","choice","sourceTypedAnswerConstraints","classConstraints","queryClassConstraints","actualRelativeQueryProjection","dependencyAtomsNotConjoined","temporalScope","evaluationTime","answerProjection","answerVariables"]{if let Some(v)=m.get(k).filter(|v|!v.is_null()){q[k]=v.clone();}}
 Some(q)
}
fn parse_prior(s:&Interaction,w:&Value,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 stopped(c)?;
 if let Some(meaning)=w["actualAuthenticatedInterruptedNativeSemanticFrontier"].get("actualConditionalTypedNativeMeaning").filter(|v|v.is_object()){return Ok(vec![meaning.clone()]);}
 // A formerly selected frontier that no longer has current original
 // dependencies must not silently degrade into a new grammar-selected
 // reading of only part of the old objective.
 if w["actualCurrentForegroundInterruptionReceipt"]["actualInterruptedNativeSemanticFrontier"].is_object()||w["actualCurrentForegroundInterruptionReceipt"]["actualPriorNativeSelectedFrontierNotCarried"]==true||w["actualCurrentForegroundInterruptionReceipt"]["actualPriorOriginalContextPinRetired"]==true{return Ok(vec![]);}
 let Some((text,_recognized_language))=prior_text(s,w)else{return Ok(vec![]);};let mut work=grant["work"].as_u64().unwrap_or(0)/4;if work<512{return Ok(vec![]);}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 // Earlier-context interpretation uses the same native role composer, but
 // only when the exact original pre-interruption semantic graph can be
 // reconstructed; later unrelated turns cannot supply a new referent.
 let mut unique=BTreeMap::new();let pin=&w["actualCurrentForegroundInterruptionReceipt"]["actualInterruptedOriginalContextPin"];
 if pin.is_object(){let allocation=work/2;work=work.saturating_sub(allocation);if let Some(mut r)=super::super::live_acoustic_context::interrupted_original_contextual_reading(s,text,pin,allocation,memory,c)?{let mut meaning=r.as_object_mut().and_then(|o|o.remove("actualCompleteOriginalContextRoleReading")).unwrap_or(Value::Null);if canonical(&meaning).is_some(){meaning["actualInterruptedOriginalContextReading"]=r;unique.insert(digest(&meaning),meaning);}}}
 // Independently decode the accepted earlier source as an ordinary auto-
 // language candidate, not a new asserted owner statement. Preserve actual
 // competing complete readings rather than choosing an apparent query.
 let q=json!({"model":s.model,"text":text,"grant":{"work":work,"memoryBytes":memory},"compoundComprehension":false});
 let r=match crate::cognition::language::parse(&q,c){Ok(r)=>r,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>return Ok(unique.into_values().collect())};
 if matches!(r["state"].as_str(),Some("understood"|"ambiguous"))&&r["completeSearch"]==true{
  for row in r["interpretations"].as_array().into_iter().flatten(){let m=&row["meaning"];if m["act"].is_string()&&row["surfaceReplayed"]==true{unique.entry(digest(m)).or_insert_with(||m.clone());}}
 }
 Ok(unique.into_values().collect())
}
/// Native acquired continuation, after a forming answer was interrupted,
/// activates a uniquely decoded previous read-only goal on *current*
/** evidence. No cached answer, no prior factual assertion and no old task
 * authorization is transported. */
pub(super) fn resume(s:&mut Interaction,witness:&Value,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if witness["operation"]!="continue"||witness["acquiredOperationWitnesses"]["continue"].is_null()||!witness["conditional"].is_null()||
   !matches!(witness["temporalReferenceScope"].as_str(),Some("unspecified"|"current"))||
   witness["sourceNominalSpans"].as_array().into_iter().flatten().any(|v|v["genericContextReference"]!=true&&!v["actualNominalContentLabel"].as_str().unwrap_or("").is_empty()){return Ok(false);}
 let w=context(s);if w.is_null()||witness["actualInterruptedNativeSemanticDelivery"]["actualInterruptedNativeSemanticFrontierDigest"]!=w["actualInterruptedNativeSemanticFrontierDigest"]{return Ok(false);}
 if w["schema"]=="asterion.control.competing-live-interrupted-objectives/1"{
  let language=witness["sourceLanguage"].as_str().unwrap_or("en");let labels=w["actualCompetingInterruptedOriginalObjectives"].as_array().into_iter().flatten().filter_map(|row|prior_text(s,row).map(|(text,_)|text)).collect::<Vec<_>>();
  let intro=match language{"fr"=>"Plusieurs questions interrompues restent possibles. Laquelle souhaitez-vous reprendre ?","de"=>"Mehrere unterbrochene Fragen sind noch offen. Welche möchtest du fortsetzen?","ja"=>"中断された質問が複数あります。どの質問を再開しますか？",_=>"Several interrupted questions are still possible. Which would you like to continue?"};
  let text=if labels.is_empty(){intro.to_owned()}else{format!("{intro}\n{}",labels.iter().map(|text|format!("• {text}")).collect::<Vec<_>>().join("\n"))};
  s.language=language.into();s.meaning=json!({"act":"source-conversation-clarification","actualCompetingInterruptedObjectiveSources":w,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text}));reject(s,"live-interrupted-objective-ambiguous",json!({"actualCompetingOriginalSourceObjectivesPreserved":true}));return Ok(true);
 }
 // An unparsed interrupted perceptual objective is reopened against the
 // exact earlier observation, not silently redirected to a later screen or
 // to an unrelated symbolic query. Previously selected native meanings
 // retain their own independent frontier and cannot be displaced here.
 let mut visual_spent=0;
 if w["actualOriginalAcceptedCandidateMeaningNotAcquired"]==true{
  let allocation=grant["work"].as_u64().unwrap_or(0)/2;let mut local=grant.clone();local["work"]=json!(allocation);let (attempt,spent)=source_interrupted_original_visual::read_accounted(s,&w,witness,&local,c)?;visual_spent=spent.min(allocation);s.total_work=s.total_work.saturating_add(visual_spent);
  match attempt{
   source_interrupted_original_visual::Attempt::NotVisual=>{},
   source_interrupted_original_visual::Attempt::Unresolved(detail)=>{
    store_retained(s,&w,grant)?;let language=witness["sourceLanguage"].as_str().unwrap_or("en");s.language=language.into();
    let message=match language{"fr"=>"J’ai conservé la question visuelle interrompue, mais je ne dispose pas encore de son observation originale vérifiée ou de sa portée complète. Je n’ai pas substitué un écran plus récent.","de"=>"Ich habe die unterbrochene visuelle Frage behalten. Ihre ursprüngliche überprüfte Beobachtung oder der vollständige Umfang fehlt noch. Ich habe sie nicht durch einen neueren Bildschirm ersetzt.","ja"=>"中断された視覚的な質問は保持していますが、元の観測または質問全体の範囲がまだ確定していません。後の画面で置き換えてはいません。",_=>"I still have the interrupted visual question, but its original reviewed observation or complete scope is unavailable. I haven't substituted a later screen."};
    s.meaning=json!({"act":"source-conversation-clarification","actualOriginalInterruptedInputContext":w,"actualInterruptedOriginalVisualReadUnresolved":detail,"externalEffectsAuthorized":false});s.responses.push(json!({"text":message}));reject(s,"interrupted-original-visual-source-unresolved",detail);return Ok(true);
   },
   source_interrupted_original_visual::Attempt::Answered{body,answer,complete}=>{
    let mut roots=body["body"]["actualOriginalSourceRootSubset"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();roots.extend(w["actualOriginalSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));if let Some(source)=w["actualOriginalInterruptedGoalSource"].as_str(){roots.insert(source.into());}roots.insert(s.source.clone());
    s.language=body["body"]["actualOriginalSourceResponseLanguage"].as_str().unwrap_or("en").into();
    s.meaning=json!({"act":"source-interrupted-original-visual-read","contextualResumeWitness":witness,"sourceRoots":roots,"actualResumedInterruptedNativeSourceInput":{"actualOriginalInterruptedInputContext":w,"actualCurrentContinuationSource":s.source,"actualCurrentContinuationRequestedNewInference":true,"actualOriginalReadOnlySourceReplay":true,"newExternalExecutionAuthorized":false},"externalEffectsAuthorized":false});
    s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"retainedOriginalInterruptedCandidateGoalSource":w["actualOriginalInterruptedGoalSource"],"sourceMeaningReevaluated":true}]);
    s.answers=json!({"status":"native-interrupted-original-visual-read","actualInterruptedOriginalVisualContinuation":body,"actualInterruptedOriginalReadProofComplete":complete,"closureComplete":complete,"externalEffectsAuthorized":false});s.responses.push(json!({"text":answer}));s.pending=None;
    if complete&&source_interrupted_original_visual::validated(s,true){s.phase="done".into();s.blocker=Value::Null;}else{s.answers["closureComplete"]=json!(false);s.answers["actualAllOriginalSourceObligationsFulfilled"]=json!(false);s.phase="blocked".into();s.blocker=json!({"kind":"interrupted-original-visual-scope-incomplete","actualOriginalSourceReadStillUnresolved":true});store_retained(s,&w,grant)?;}return Ok(true);
   }
  }
 }
 let mut remainder=grant.clone();remainder["work"]=json!(grant["work"].as_u64().unwrap_or(0).saturating_sub(visual_spent));
 let meanings=if w["actualAuthenticatedInterruptedNativeSemanticFrontier"].is_object()&&w["actualAuthenticatedInterruptedNativeSemanticFrontier"]["actualCompleteEarlierReadOnlyObjectiveCandidate"]!=true{vec![]}else{parse_prior(s,&w,&remainder,c)?};
 let mut candidates=BTreeMap::new();let mut unresolved=false;for m in &meanings{let Some(q)=canonical(m)else{unresolved=true;continue;};let key=digest(&q);let entry=candidates.entry(key).or_insert((q,m.clone()));if m["actualInterruptedOriginalContextReading"].is_object(){entry.1=m.clone();}}
 if unresolved||candidates.len()!=1{
  let language=witness["sourceLanguage"].as_str().unwrap_or("en");let source=prior_text(s,&w).map(|(t,_)|t).unwrap_or("");
  let message=match language{"fr"=>format!("J’ai conservé la demande interrompue « {source} », mais sa portée de lecture n’est pas encore suffisamment établie. Quelle partie voulez-vous reprendre ?"),"de"=>format!("Ich habe die unterbrochene Eingabe „{source}“ behalten, aber ihr lesender Umfang ist noch nicht eindeutig. Welchen Teil möchtest du fortsetzen?"),"ja"=>format!("中断された入力「{source}」は保持していますが、読み取りの意図がまだ確定していません。どの部分を再開しますか？"),_=>format!("I still have the interrupted input, “{source}”, but its intended read-only scope isn't established yet. Which part would you like to continue?")};
  store_retained(s,&w,grant)?;s.language=language.into();s.meaning=json!({"act":"source-conversation-clarification","actualOriginalInterruptedInputContext":w,"externalEffectsAuthorized":false});s.responses.push(json!({"text":message}));reject(s,"interrupted-original-candidate-read-scope-unresolved",json!({"actualEarlierAcceptedInputPreserved":true,"actualCompetingReadOnlyInterpretationCount":candidates.len(),"actualOtherSourceActNotAuthorized":unresolved,"newExternalExecutionAuthorized":false}));return Ok(true);
 }
 let Some((mut q,carrier))=candidates.into_values().next()else{return Ok(false);};
 let mut roots=w["actualOriginalSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 if let Some(prior)=w["actualOriginalInterruptedGoalSource"].as_str(){roots.insert(prior.into());}roots.insert(s.source.clone());
 let contextual=&carrier["actualInterruptedOriginalContextReading"];roots.extend(contextual["actualReopenedOriginalContextSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 if carrier["actualSourceScopedPredication"]["schema"]=="asterion.control.complete-source-scoped-predication/1"{
  let mut scoped=carrier["actualSourceScopedPredication"].clone();scoped["actualOriginalSource"]=w["actualOriginalInterruptedGoalSource"].clone();scoped["actualOriginalSourceTextSha256"]=w["actualExactPreviousRecognitionCandidateSha256"].clone();scoped["actualOriginalSourceOffset"]=json!(0);scoped["actualExplicitCurrentContinuationSource"]=json!(s.source);scoped["actualOriginalFragmentAndPriorRoleScopeKeptSeparate"]=json!(true);scoped["actualPriorRoleScopeNotReconstructedAsCurrentOriginalWords"]=json!(true);q["actualSourceScopedPredication"]=scoped;
 }

 let requested=witness["sourceLanguage"].as_str().unwrap_or("en").to_owned();
 // The ordinary native interpret phase derives proof using current
 // source/knowledge. The earlier hypothesis is identified as the target
 // of the current explicit continuation, not a verified transcript.
 q["sourceRoots"]=json!(roots);q["requestedResponseLanguage"]=json!(requested);q["contextualResumeWitness"]=witness.clone();
 let exact_query=q.clone();q["actualResumedInterruptedNativeSourceInput"]=json!({"actualOriginalInterruptedInputContext":w,"actualUniqueEarlierReadOnlyNativeCandidateQuery":exact_query,"actualCurrentContinuationSource":s.source,"actualCurrentContinuationRequestedNewInference":true,"earlierNativeRecognitionCandidateNotVerifiedTranscript":true,"actualEarlierNativeCheckpointMeaningReused":w["actualAuthenticatedInterruptedNativeSemanticFrontier"].is_object(),"actualEarlierOriginalContextReading":contextual,"actualEarlierAcceptedCandidateReacquiredAsReadOnly":!w["actualAuthenticatedInterruptedNativeSemanticFrontier"].is_object(),"newExternalExecutionAuthorized":false});
 s.language=requested;s.meaning=q;s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"retainedOriginalInterruptedCandidateGoalSource":w["actualOriginalInterruptedGoalSource"],"sourceMeaningReevaluated":true}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;Ok(true)
}
fn atoms(m:&Value)->Vec<Atom>{m["atoms"].as_array().into_iter().flatten().filter_map(|a|serde_json::from_value::<Atom>(a.clone()).ok()).collect()}
fn state_for(previous:&Atom,now:&[Atom])->(&'static str,Vec<Atom>){
 let matches=now.iter().filter(|a|a.predicate==previous.predicate&&a.arguments==previous.arguments).cloned().collect::<Vec<_>>();
 if matches.iter().any(|a|a.negative!=previous.negative)&&matches.iter().any(|a|a.negative==previous.negative){return("competing-current-polarity",matches);}
 if matches.iter().any(|a|a.negative!=previous.negative){return("opposite-current-candidate-proposition",matches);}
 if !matches.is_empty(){return("unchanged-current-candidate-proposition",matches);}
 // Predicate-only similarity doesn't prove same referent or changed role.
 ("earlier-candidate-not-carried-by-current-reading",vec![])
}
/// Current ordinary answer and initiative update. Compare signed native
/// propositions rather than word overlap. A changed source never replays
/// the canceled output, and unresolved earlier intent remains separate.
fn mark_host_consumption(out:&mut Value,w:&Value,settled:bool,retained:bool){
 let receipt=&w["actualCurrentForegroundInterruptionReceipt"];
 out["actualOriginalHostInterruptionReceiptConsumed"]=json!(settled||retained);
 out["actualHostInterruptionSettledWithoutFurtherRetention"]=json!(settled);
 out["actualConsumedPreviousHostVoiceTurnEpoch"]=receipt["actualPreviousHostVoiceTurnEpoch"].clone();
 out["actualConsumedOwnerInterruptionElapsedMs"]=receipt["actualOwnerInterruptionElapsedMs"].clone();
 out["actualConsumedPreviousReviewedVoiceSourceRoot"]=w["actualPreviousReviewedVoiceSourceRoot"].clone();
}
pub(super) fn revise(s:&mut Interaction,answer:&mut String,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let immediate=current_context(s);let resumed=s.meaning["actualResumedInterruptedNativeSourceInput"].clone();let w=if resumed["actualOriginalInterruptedInputContext"].is_object(){resumed["actualOriginalInterruptedInputContext"].clone()}else if immediate.is_object(){immediate}else{return Ok(Value::Null);};if w.is_null()||w["schema"]!=SCHEMA{return Ok(Value::Null);}stopped(c)?;
 let mut out=w.clone();
 if resumed["actualOriginalInterruptedInputContext"]["actualInterruptedNativeSemanticFrontierDigest"]==w["actualInterruptedNativeSemanticFrontierDigest"]{
  let visual=s.meaning["act"]=="source-interrupted-original-visual-read";out["actualCurrentNativeTransitionDisposition"]=json!(if visual{"current-owner-continuation-reopened-earlier-reviewed-visual-scope"}else{"current-owner-continuation-reran-earlier-read-only-native-query"});out["actualCurrentNativeReadOnlyResultStatus"]=s.answers["status"].clone();
  let settled=s.phase=="done"&&s.answers["closureComplete"]==true&&!objective_executive::actual_partial(&s.answers)&&(!visual||source_interrupted_original_visual::validated(s,true));if settled{forget_retained(s,&w);}else{store_retained(s,&w,grant)?;}out["actualInterruptedReadOnlyObjectiveRetiredAfterSettledProof"]=json!(settled);let retained=retained_records(s).iter().any(|r|r["body"]["context"]["actualInterruptedNativeSemanticFrontierDigest"]==w["actualInterruptedNativeSemanticFrontierDigest"]);mark_host_consumption(&mut out,&w,settled,retained);
  if !answer.trim().is_empty(){let prefix=if visual{match s.language.as_str(){"fr"=>"Je reprends la question interrompue à partir de son observation originale vérifiée :","de"=>"Ich setze die unterbrochene Frage anhand ihrer ursprünglichen überprüften Beobachtung fort:","ja"=>"元の確認済み観測に基づいて、中断された質問に答えます：",_=>"Continuing the interrupted question using its original reviewed observation:"}}else{match s.language.as_str(){"fr"=>"Je reprends la question interrompue telle que la reconnaissance locale l'a interprétée :","de"=>"Ich beantworte die unterbrochene Frage entsprechend der lokalen Erkennung neu:","ja"=>"中断された質問について、ローカル認識の候補に基づいて改めて答えます：",_=>"Continuing the interrupted question as the local recognition interpreted it:"}};*answer=format!("{prefix} {answer}");}
  return Ok(out);
 }
 let earlier=parse_prior(s,&w,grant,c)?;
 let now=atoms(&s.meaning);let mut common=BTreeMap::<String,Atom>::new();
 if let Some(first)=earlier.first(){for a in atoms(first){common.insert(digest(&json!(a)),a);}}
 for m in earlier.iter().skip(1){let keys=atoms(m).iter().map(|a|digest(&json!(a))).collect::<BTreeSet<_>>();common.retain(|k,_|keys.contains(k));}
 let mut transitions=Vec::new();let mut unresolved=Vec::new();let mut work=grant["work"].as_u64().unwrap_or(0)/32;
 for a in common.into_values(){stopped(c)?;if work<now.len() as u64{unresolved.push(json!(a));continue;}work-=now.len() as u64;
  let (state,current)=state_for(&a,&now);
  if state=="earlier-candidate-not-carried-by-current-reading"||state=="competing-current-polarity"{unresolved.push(json!(a));}
  transitions.push(json!({"actualOriginalEarlierNativeCandidateProposition":a,"actualCurrentNativeCandidateCounterpartAlternatives":current,"actualCandidateTransition":state,"speakerIdentityOrVerifiedOwnerCorrectionEstablished":false}));
 }
 let any_opposite=transitions.iter().any(|r|r["actualCandidateTransition"]=="opposite-current-candidate-proposition");
 let any_retained=transitions.iter().any(|r|r["actualCandidateTransition"]=="unchanged-current-candidate-proposition");
 out["actualEarlierUnderstoodNativeCandidateReadings"]=json!(earlier.len());out["actualEarlierSelectedNativeCheckpointMeaningReused"]=json!(w["actualAuthenticatedInterruptedNativeSemanticFrontier"].is_object());out["actualSelectiveSignedNativePropositionTransitions"]=json!(transitions);out["actualEarlierUnsettledNativeCandidatePropositions"]=json!(unresolved);
 out["actualCurrentNativeTransitionDisposition"]=json!(if any_opposite{"current-candidate-opposes-earlier-candidate-no-canceled-output-replay"}else if any_retained{"current-candidate-retains-native-proposition"}else{"earlier-and-current-candidate-goals-remain-separate"});
 let same_settled=s.phase=="done"&&s.answers["closureComplete"]==true&&!objective_executive::actual_partial(&s.answers)&&canonical(&s.meaning).is_some_and(|q|earlier.iter().filter_map(canonical).any(|p|p==q));
 if same_settled{forget_retained(s,&w);}else{store_retained(s,&w,grant)?;}
 // A different polarity alone is not an explicit correction or cancellation
 // of the earlier objective. Both original scopes remain attributed.
 let retained=retained_records(s);out["actualEarlierReadOnlyObjectiveRetainedForExplicitContinuation"]=json!(retained.iter().any(|r|r["body"]["actualReadOnlyScopeAlreadyIndependentlyQualified"]==true&&r["body"]["context"]["actualOriginalInterruptedGoalSource"]==w["actualOriginalInterruptedGoalSource"]));out["actualEarlierOriginalCandidateRetainedForExplicitUnderstanding"]=json!(retained.iter().any(|r|r["body"]["context"]["actualOriginalInterruptedGoalSource"]==w["actualOriginalInterruptedGoalSource"]));mark_host_consumption(&mut out,&w,same_settled,retained.iter().any(|r|r["body"]["context"]["actualInterruptedNativeSemanticFrontierDigest"]==w["actualInterruptedNativeSemanticFrontierDigest"]));
 // When a current response is otherwise blocked, communicate the exact
 // earlier decoded proposition via the same native realization grammar.
 // Never present it as a verified previous request or silently substitute.
 if s.phase=="blocked"&&!any_opposite&&out["actualEarlierUnsettledNativeCandidatePropositions"].as_array().is_some_and(|v|v.len()==1){
  let a=&out["actualEarlierUnsettledNativeCandidatePropositions"][0];
  if let Some(phrase)=dialogue::realize_document_conclusion(s,a,grant,c)?{
   let phrase=phrase.trim().trim_end_matches(['.','。','?','？']);if !phrase.is_empty()&&!answer.contains(phrase){
    let text=match s.language.as_str(){"fr"=>format!("La reconnaissance de l'entrée interrompue portait peut-être sur « {phrase} ». S'agit-il toujours de cette question ?"),"de"=>format!("Die Erkennung der unterbrochenen Eingabe betraf möglicherweise „{phrase}“. Ist das weiterhin die Frage?"),"ja"=>format!("中断された入力の認識候補は「{phrase}」です。その質問を続けますか？"),_=>format!("The interrupted input may have concerned ‘{phrase}’. Is that still the question?")};
    out["actualCurrentSourceGroundedClarificationText"]=json!(text);if !answer.is_empty(){answer.push(' ');}answer.push_str(&text);
   }
  }
 }
 Ok(out)
}

pub(super) fn verified_interrupted_visual_read(s:&Interaction)->bool{source_interrupted_original_visual::validated(s,true)}
pub(super) fn interrupted_visual_read_evidence(s:&Interaction)->bool{source_interrupted_original_visual::validated(s,false)}
