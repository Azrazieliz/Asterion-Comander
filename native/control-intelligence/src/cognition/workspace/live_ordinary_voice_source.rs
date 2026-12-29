//! Current ordinary canonical accepted acoustic source. Not an Evidence
//! document, not a raster, not a retained source dependency. It is re-opened
//! at each authenticated quantum from the actual live confirmed voice slot.
use super::*;
#[path="source_native_acoustic_contrast.rs"] mod source_native_acoustic_contrast;
#[path="source_native_acoustic_correction.rs"] mod source_native_acoustic_correction;
pub(super) fn select_displayed_correction(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{source_native_acoustic_correction::begin(s,grant,c)}
pub(super) fn validated_displayed_correction(s:&Interaction,g:&semantic::meaning_graph::MeaningGraph)->Result<Option<(String,Vec<semantic::meaning_graph::SourcePin>)>,String>{source_native_acoustic_correction::validated(s,g)}

fn pin(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))}
fn root(value:&str)->bool{value.strip_prefix("utterance:").or_else(||value.strip_prefix("transient:")).is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))}
fn uint(v:&Value,k:&str)->Option<u64>{v[k].as_u64()}
fn exact_pcm(p:&Value)->bool{
    let (Some(frames),Some(rate),Some(channels),Some(omega),Some(first),Some(last),Some(closed))=(uint(p,"actualAcceptedPcmFrameCount"),uint(p,"actualSampleRateHz"),uint(p,"actualInterleavedChannelCount"),uint(p,"actualCaptureOpenedElapsedMs"),uint(p,"actualFirstAcceptedChunkElapsedMs"),uint(p,"actualLastAcceptedChunkElapsedMs"),uint(p,"actualCaptureClosedElapsedMs"))else{return false;};
    if !(8000..=96000).contains(&rate)||!(1..=2).contains(&channels)||frames==0||frames>30*rate||omega>first||first>last||last>closed||!pin(&p["actualPcm16LittleEndianSha256"])||p["actualNativeVoiceTurnEpoch"].as_u64().is_none_or(|v|v==0)||p["rawPcmOrAudioFileRetained"]!=false||p["absoluteAcousticWordTimingEstablished"]!=false||p["hostElapsedCaptureEnvelopeNotAcousticWordClock"]!=true||p["acousticEnergyNotSpeechOrSpeakerIdentity"]!=true||p["microphoneClosureConfirmed"]!=true{return false;}
    let Some(witnesses)=uint(p,"actualDeviceMonotonicClockWitnessCount")else{return false;};
    if witnesses==0&&(p["actualLastDeviceFramePosition"]!=-1||p["actualLastDeviceMonotonicNanos"]!=-1)||witnesses>0&&(uint(p,"actualLastDeviceFramePosition").is_none()||uint(p,"actualLastDeviceMonotonicNanos").is_none_or(|v|v==0)){return false;}
    let Some(anchors)=p["actualAcceptedDeviceClockAnchorReceipts"].as_array()else{return false;};if anchors.len()>31||anchors.len()as u64>witnesses||p["deviceClockAnchorsAreConditionalAcousticFrameTimingNotWords"]!=true{return false;}
    let mut previous:Option<(u64,u64,u64)>=None;
    for a in anchors{
        let (Some(read),Some(position),Some(time),Some(mb),Some(ma),Some(eb),Some(ea),Some(buffer))=(uint(a,"actualReadFrameCountAtWitness"),uint(a,"actualDeviceFramePosition"),uint(a,"actualDeviceMonotonicNanos"),uint(a,"actualHostMonotonicBeforeNanos"),uint(a,"actualHostMonotonicAfterNanos"),uint(a,"actualHostElapsedBeforeNanos"),uint(a,"actualHostElapsedAfterNanos"),uint(a,"actualDeviceBufferFrames"))else{return false;};
        if read==0||read>frames||time==0||ma<mb||ea<eb||time>ma||eb/1_000_000<omega||ea/1_000_000>closed||buffer==0||buffer>rate*2||position.abs_diff(read)>buffer||uint(p,"actualLastDeviceFramePosition").is_none_or(|v|position>v)||uint(p,"actualLastDeviceMonotonicNanos").is_none_or(|v|time>v)||previous.is_some_and(|(r,f,t)|read<r||position<=f||time<=t){return false;}previous=Some((read,position,time));
    }
    let Some(reason)=p["actualCaptureCompletionReason"].as_str().filter(|v|matches!(*v,"explicit-owner-finish"|"native-acoustic-boundary-proposal"|"existing-host-utterance-endpoint"))else{return false;};
    let selected=p.get("actualSelectedNativeSourceTurnBoundary");
    if reason=="native-acoustic-boundary-proposal"{let Some(v)=selected else{return false;};if v["schema"]!="asterion.control.native-source-turn-timing/1"||!pin(&v["actualOriginalAcceptedPcmPrefixSha256"])||uint(v,"actualOriginalAcceptedPcmSourceFrames").is_none_or(|n|n==0||n>frames)||v["actualSourceSampleRateHz"]!=rate||v["conditionalTurnBoundaryProposal"]!=true||v["acousticActivityOrQuietNotSpeechOrMeaningCompletion"]!=true||v["newCaptureOrExecutionAuthorized"]!=false{return false;}}else if selected.is_some(){return false;}
    let Some(spans)=p["actualAcceptedAcousticEnergySpans"].as_array().filter(|a|!a.is_empty()&&a.len()<=151)else{return false;};let mut at=0;
    for s in spans{let(Some(a),Some(z),Some(sum),Some(peak))=(uint(s,"actualFirstAcceptedSampleFrame"),uint(s,"actualEndExclusiveAcceptedSampleFrame"),uint(s,"actualSumSquaredPcm16Samples"),uint(s,"actualAbsolutePeakPcm16"))else{return false;};if a!=at||z<=a||z>frames||z-a>(rate/5).max(1)||peak>32768||sum<peak*peak||sum>(z-a)*channels*1073741824{return false;}at=z;}at==frames
}
pub(super) fn admit(s:&Interaction,q:&Value)->Result<Value,String>{
    let Some(live)=q.get("nativeLiveAcousticSource")else{return Ok(Value::Null);};
    let b=&live["source"];let visual=match (b["actualVisualSourcePacketLease"].as_str(),b["actualOriginalVisualRasterRoot"].as_str()){
        (None,None)=>false,(Some(lease),Some(raster)) if s.source.starts_with("transient:")&&raster.starts_with("reviewed-image:")&&evidence::packet_scope_current(lease)&&s.evidence.source_packet_lease()==Some(lease)&&s.evidence.original_image_facts().any(|(r,_)|r==raster)=>true,_=>return Err("E_STALE: reviewed visual acoustic scope retired".into())};
    let anchored=match(b["actualAnchoredForegroundSourcePacketLease"].as_str(),b["actualOriginalForegroundConversationSourceRoot"].as_str()){
        (None,None)=>false,(Some(lease),Some(anchor)) if s.source.starts_with("transient:")&&s.evidence.source_packet_lease()==Some(lease)&&s.evidence.foreground_conversation_anchor(s.time).is_some_and(|(r,_)|r==anchor)&&visual==s.evidence.original_image_facts().next().is_some()=>true,_=>return Err("E_STALE: reviewed anchored foreground acoustic scope retired".into())};
    let p=&b["actualForegroundPcmCaptureReceipt"];let r=&b["actualNativeSpeechRecognitionCandidateReceipt"];let rev=&r["actualNativeAcousticPrefixRevision"];
    if anchored{
      // Match the exact current accepted voice fact in the same foreground
      // packet. Audio-only is never interpreted as an implicit visual lease.
      let matched=s.evidence.original_voice_facts().filter(|(_,fs)|fs.iter().any(|f|f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.valid.contains(s.time)&&f.atom.predicate=="preview_reviewed_foreground_pcm_capture_receipt"&&f.atom.arguments.get(1).is_some_and(|v|v["actualForegroundPcmCaptureReceipt"]==*p&&v["actualForegroundConversationSourceRoot"]==b["actualOriginalForegroundConversationSourceRoot"]&&(!visual||v["reviewedFrozenOriginalRasterRoot"]==b["actualOriginalVisualRasterRoot"])))&&fs.iter().any(|f|f.epistemic==Epistemic::Hypothesis&&!f.atom.negative&&f.valid.contains(s.time)&&f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt"&&f.atom.arguments.get(1).is_some_and(|v|v["actualNativeUtteranceSource"]==s.source&&v["actualRecognitionCandidateTextSha256"]==r["actualRecognitionCandidateTextSha256"]))).count();
      if matched!=1{return Err("E_STALE: exact accepted foreground acoustic receipt no longer available".into());}
    }
    let hint=&s.discourse["actualCurrentSpeechSourceLanguageHint"];
    let exact_locale_hint=hint["actualOriginalSource"]==s.source&&hint["actualOriginalTextSha256"]==asterion_store::persistence::hash(s.text.as_bytes())&&hint["actualHostRecognitionLanguageNotOwnerInstruction"]==true&&hint["actualRecognitionLocaleCandidate"]==r["actualRecognitionLanguage"]&&s.input_bindings.get("language")==Some(&input_hash(&json!("auto"))?);
    if b["schema"]!="asterion.control.reviewed-native-dialogue-acoustic-source/1"||b["newMicrophoneOrScreenCaptureAuthorized"]!=false||b["durableAudioOrConversationRetentionAuthorized"]!=false||!pin(&b["actualCanonicalConversationScopeSha256"])||b["actualForegroundSourceLease"].as_str().is_none_or(|v|v.len()!=36)||!root(&s.source)||
        live["actualOriginalSource"]!=s.source||live["actualOriginalObjective"]!=s.id||live["actualInvocation"]!=q["requestId"]||r["actualNativeUtteranceSource"]!=s.source||r["actualRecognitionCandidateText"]!=s.text||r["actualRecognitionCandidateTextSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||(!visual&&!anchored&&!exact_locale_hint&&r["actualRecognitionLanguage"]!=s.language)||r["actualAcceptedNativeRecognitionDispatch"]!=true||r["speechRecognitionTruthOrGeneralCompetenceEstablished"]!=false||r["wordLevelTimingEstablished"]!=false||r["speakerIdentityEstablished"]!=false||r["additionalExecutionAuthorized"]!=false||r["actualAcceptedBindingGeneration"].as_u64().is_none_or(|v|v==0)||!exact_pcm(p)||!super::source_native_voice_revision::validated(rev,p,r){return Err("E_VOICE_SOURCE: exact current ordinary canonical acoustic scope changed".into());}
    let previous=crate::voice::live_final_source(live,&s.text,p,r)?;
    // The full host envelope, PCM energy rows, original clocks and acoustic
    // candidates never enter the serializable Interaction. Retain only the
    // working conditional semantic comparison and exact source pin here.
    let previous=previous.into_iter().filter(|m|m["actualNativeLanguageModelRevision"]==s.model["revision"]).collect::<Vec<_>>();
    Ok(json!({"actualOrdinaryAcousticSourceEphemeral":true,"actualOriginalPcmSha256":p["actualPcm16LittleEndianSha256"],"actualFinalRecognitionCandidateSha256":r["actualRecognitionCandidateTextSha256"],"actualRecognitionLocaleCandidate":r["actualRecognitionLanguage"],"actualAcousticPrefixRevisionDigest":digest("control.meaning.voice-prefix-revision",rev)?,"actualCaptureCompletionReason":p["actualCaptureCompletionReason"],"actualPriorCandidateCount":rev["actualObservedPrefixHypotheses"].as_array().map_or(0,Vec::len),"actualNativeAcousticFinalSourceFrames":p["actualAcceptedPcmFrameCount"],"actualNativeAcousticSampleRateHz":p["actualSampleRateHz"],"actualNativeSourceClockWitnessCount":p["actualDeviceMonotonicClockWitnessCount"],"actualPriorConditionalNativeMeaningObservations":previous,"actualCurrentOriginalSource":s.source,"speechCompletionEstablished":false,"actualPriorReplyInterruption":Value::Null,"previousReplyFullyHeardEstablished":false,"nativeSpeechTruthEstablished":false,"partialHypothesesUsedAsMeaning":false,"rawPcmRetained":false,"durableAcousticSourceRetained":false}))
}
/// Compare prior complete lexical-path readings with the actual final
/// independently parsed native meaning. Exact set difference only: partial
/// acoustic hypotheses cannot silently become the final user's intention.
/// Final closed alternatives, including ones never present in a streaming
/// prefix, are interpreted against the actual original native context once.
/// The exact native host slot retains the compact semantic comparison and
/// a bounded current lexical difference for actual clarification only. The
/// latter never enters serializable Interaction, receipts or durable memory.
fn install_final_context(s:&mut Interaction,mut result:Value){
 let contrasts=result.as_object_mut().and_then(|v|v.remove("actualEphemeralSamePathLexicalContrasts")).unwrap_or(Value::Null);
 s.live_acoustic_source["actualEphemeralSamePathLexicalContrasts"]=contrasts;
 let cross=result.as_object_mut().and_then(|v|v.remove("actualEphemeralCrossLanguageCandidates")).unwrap_or(Value::Null);
 s.live_acoustic_source["actualEphemeralCrossLanguageCandidates"]=cross;
 s.live_acoustic_source["actualFinalContextualAcousticAlternatives"]=result;
}
fn comparison_context(s:&Interaction)->Result<String,String>{
 // The ordinary observer appends the current accepted utterance before
 // terminal expression/clarification. That is not another owner's context
 // revision. Reopen the exact graph with this source and dependent nodes
 // withdrawn; a genuinely changed earlier graph still invalidates the
 // conditional comparison, while merely admitting this utterance does not.
 let original=&s.discourse["sourceNativeSemanticMeaningContext"]["graph"];
 let prior=if original["alternatives"].as_array().is_none_or(Vec::is_empty){Value::Null}
 else if original["sources"].as_object().is_some_and(|rows|rows.values().any(|r|r["root"]==s.source)){
  let graph=meaning_context::retained(s)?.ok_or("E_SCOPE: native acoustic comparison prior graph withdrawn")?.surviving(&BTreeSet::from([s.source.clone()]))?;
  if graph.alternatives.is_empty(){Value::Null}else{json!(digest("control.live-final-acoustic-prior-graph",&serde_json::to_value(graph).map_err(|e|e.to_string())?)?)}
 }else{json!(digest("control.live-final-acoustic-prior-graph",original)?)};
 digest("control.live-final-acoustic-exact-meaning-scope",&json!([s.knowledge.revision,prior,s.input_bindings.get("discourse"),s.model["revision"],super::live_acoustic_context::original_comparison_language(s),s.time,meaning_context::project_identity(s)]))
}
pub(super) fn acquire_final(s:&mut Interaction,q:&Value,work:u64,memory:u64,c:&AtomicBool)->Result<(),String>{
 if work<4{return Ok(());}let live=&q["nativeLiveAcousticSource"];let source=&live["source"];let pcm=&source["actualForegroundPcmCaptureReceipt"];let recognition=&source["actualNativeSpeechRecognitionCandidateReceipt"];
 let key=digest("control.live-final-acoustic-context",&json!([s.id,s.source,s.input_bindings,live["actualInvocation"],source["actualForegroundSourceLease"]]))?;
 let context=comparison_context(s)?;
 let (snapshot,cache)=match crate::voice::live_final_lexical(live,&s.text,pcm,recognition,&key,&context,work,memory){Ok(v)=>v,Err(e) if e.starts_with("E_STALE")||e.starts_with("E_ACCEPTANCE_STALE")||e.starts_with("E_CANCELLED")=>{s.live_acoustic_source=Value::Null;return Ok(());},Err(e)=>return Err(e)};
 let cross_source=match crate::voice::live_selected_language_alternatives(live,&s.text,pcm,recognition){Ok(v)=>v,Err(e)if e.starts_with("E_STALE")||e.starts_with("E_ACCEPTANCE_STALE")||e.starts_with("E_CANCELLED")=>Value::Null,Err(e)=>return Err(e)};
 if snapshot.is_none(){if let Some(mut v)=cache.clone(){v["actualComparisonContextStillIdentical"]=json!(v["actualComparisonContextDigest"]==context);if cross_source.is_null(){if let Some(obj)=v.as_object_mut(){obj.remove("actualEphemeralCrossLanguageCandidates");obj.insert("actualIndependentlySelectedCrossLanguageCompleteReadingCount".into(),json!(0));}}install_final_context(s,v);return Ok(());}if cross_source.is_null(){return Ok(());}}
 let mut prior=cache.unwrap_or(Value::Null);
 if prior["actualComparisonContextDigest"]!=context{prior=Value::Null;}
 let old_work=prior["actualLargestAttemptedWorkGrant"].as_u64().unwrap_or(0);
 let old_memory=prior["actualLargestAttemptedMemoryGrant"].as_u64().unwrap_or(0);
 let enlarged=work>old_work||memory>old_memory;
 let lattice=if let Some(snapshot)=snapshot{snapshot.compose(true,work/2,memory/4,c)?}else{Value::Null};let charged=lattice["actualWork"].as_u64().unwrap_or(0);if charged>work/2{return Err("E_RESOURCE: final acoustic lattice work".into());}
 let mut remaining=work-charged;
 let (mut alternatives,contrasts)=if !lattice.is_null(){source_native_acoustic_contrast::agenda(&lattice,&s.text,memory,c)?}else{(vec![source_native_acoustic_contrast::Candidate{pin:asterion_store::persistence::hash(s.text.as_bytes()),text:s.text.clone(),priority:0}],vec![])};
 let same_path_inventory=alternatives.iter().map(|a|a.pin.clone()).collect::<BTreeSet<_>>();let mut cross_by_pin=BTreeMap::<String,Value>::new();
 if cross_source["actualOriginalAcceptedPcmSha256"]==pcm["actualPcm16LittleEndianSha256"]&&cross_source["actualPrimaryAcceptedRecognitionConditionalReview"]["actualPrimaryModelAcceptancePreserved"]==true&&cross_source["automaticDialogueDispatchAuthorized"]==false{
  for candidate in cross_source["actualConditionalLanguageCandidates"].as_array().into_iter().flatten(){let(Some(text),Some(pin),Some(locale))=(candidate["actualConditionalCandidateText"].as_str(),candidate["actualConditionalCandidateSha256"].as_str(),candidate["actualAlternateSelectedLanguage"].as_str())else{continue;};
   if text==s.text||pin!=asterion_store::persistence::hash(text.as_bytes())||candidate["speechRecognitionAcquired"]!=false||candidate["ownerIntentEstablished"]!=false||candidate["automaticDialogueDispatchAuthorized"]!=false||!matches!(locale,"en"|"fr"|"de"|"ja"){continue;}
   cross_by_pin.insert(pin.into(),candidate.clone());if !alternatives.iter().any(|a|a.pin==pin){alternatives.push(source_native_acoustic_contrast::Candidate{pin:pin.into(),text:text.into(),priority:1});}
  }
 }
 let inventory=alternatives.iter().map(|r|r.pin.clone()).collect::<BTreeSet<_>>();
 let mut rows=prior["actualExaminedAlternativeMeanings"].as_array().into_iter().flatten().filter_map(|r|Some((r["candidateSha256"].as_str()?.to_owned(),r.clone()))).collect::<BTreeMap<_,_>>();
 let mut contrasts_by_pin=prior["actualEphemeralSamePathLexicalContrasts"].as_array().into_iter().flatten().chain(contrasts.iter()).filter_map(|r|Some((r["actualOtherConditionalCandidateSha256"].as_str()?.to_owned(),r.clone()))).collect::<BTreeMap<_,_>>();
 // Reuse every completed reading from the identical original acoustic,
 // lexical and semantic context. Unexamined alternatives receive work
 // before a prior incomplete reading is retried at the same extent.
 let previous_unexamined=inventory.iter().filter(|pin|!rows.contains_key(*pin)).count();
 let mut pending=alternatives.into_iter().filter(|r|rows.get(&r.pin).is_none_or(|old|old["complete"]!=true&&enlarged)).collect::<Vec<_>>();
 pending.sort_by_key(|r|(r.priority,rows.contains_key(&r.pin)));
 let count=inventory.len();let pending_count=pending.len();let mut attempted=0usize;let mut contrast_started=false;
 let mut extent=0u64;for row in rows.values(){extent=extent.saturating_add(crate::cognition::engineering::resident_bytes(row)?.saturating_mul(2));}
 let context_projection=if pending_count==0{None}else{Some(super::live_acoustic_context::projection_context(s,memory,c)?)};
 for (i,candidate) in pending.into_iter().enumerate(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: final contextual acoustic alternatives".into());}
  if remaining<4{break;}
  let first_relevant=candidate.priority==0||candidate.priority==1&&!contrast_started;
  if candidate.priority==1{contrast_started=true;}
  let left=(pending_count-i)as u64;
  let share=if left==1{remaining}else if first_relevant{(remaining/2).max(4).min(remaining)}else{(remaining/left).max(4).min(remaining)};
  let projection=context_projection.as_ref().ok_or("E_STATE: actual acoustic contextual projection absent")?;
  let v=if let Some(language)=cross_by_pin.get(&candidate.pin).and_then(|r|r["actualAlternateSelectedLanguage"].as_str()){
   if same_path_inventory.contains(&candidate.pin){
    let direct=super::live_acoustic_context::contextual_with_projection(s,&candidate.text,share/2,memory,projection,c)?;
    let used=direct["actualWork"].as_u64().unwrap_or(0);if used>share/2{return Err("E_RESOURCE: cross-language source comparison grant".into());}
    let mut scoped=super::live_acoustic_context::contextual_with_projection_language(s,&candidate.text,share-used,memory,projection,Some(language),c)?;
    let mut meanings=direct["signatures"].as_array().cloned().unwrap_or_default();for m in scoped["signatures"].as_array().into_iter().flatten(){if !meanings.contains(m){meanings.push(m.clone());}}
    scoped["signatures"]=json!(meanings);scoped["complete"]=json!(scoped["complete"]==true&&direct["complete"]==true);scoped["actualWork"]=json!(scoped["actualWork"].as_u64().unwrap_or(0).saturating_add(used));scoped
   }else{super::live_acoustic_context::contextual_with_projection_language(s,&candidate.text,share,memory,projection,Some(language),c)?}
  }else{super::live_acoustic_context::contextual_with_projection(s,&candidate.text,share,memory,projection,c)?};
  let used=v["actualWork"].as_u64().unwrap_or(0);if used>share{return Err("E_RESOURCE: final acoustic contextual grant".into());}
  remaining-=used;attempted+=1;
  let row=json!({"candidateSha256":candidate.pin,"complete":v["complete"],"actualStructuralMeaningSignatures":v["signatures"],"actualContextRootCount":v["actualCurrentContextRoots"],"actualContextRoleMeaningComplete":v["actualContextRoleMeaningComplete"],"actualLexicalMeaningComparisonPriority":candidate.priority,"actualIndependentlySelectedAlternateLanguageEvidence":cross_by_pin.get(&candidate.pin).map(|r|json!({"languageCandidate":r["actualAlternateSelectedLanguage"],"acceptanceId":r["actualAlternateAcceptanceId"],"artifactSha256":r["actualAlternateArtifactSha256"],"actualOriginalSamePcmSource":cross_source["actualOriginalAcceptedPcmSha256"],"newOwnerLanguageInstructionEstablished":false})),"actualWorkGrantUsedForReading":share,"actualMemoryGrantUsedForReading":memory});
  let previous_extent=rows.get(&candidate.pin).map(crate::cognition::engineering::resident_bytes).transpose()?.unwrap_or(0).saturating_mul(2);
  let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);
  let next_extent=extent.saturating_sub(previous_extent).saturating_add(cost);
  if next_extent>memory/12{continue;}
  // Never overwrite a completed represented interpretation; this branch
  // receives only fresh/unresolved readings. Prefer a completed new result
  // or preserve the stronger earlier partial signature inventory.
  if rows.get(&candidate.pin).is_none_or(|old|row["complete"]==true||row["actualStructuralMeaningSignatures"].as_array().map_or(0,Vec::len)>=old["actualStructuralMeaningSignatures"].as_array().map_or(0,Vec::len)){
   extent=next_extent;rows.insert(candidate.pin.clone(),row);
  }
 }
 // Continue the full original lattice only while new candidates remain
 // unexamined. If a candidate could not be retained because the memory
 // budget was full, require a larger grant rather than re-running it forever.
 let unexamined=inventory.iter().filter(|pin|!rows.contains_key(*pin)).count();
 let unresolved=inventory.iter().filter(|pin|rows.get(*pin).is_none_or(|r|r["complete"]!=true)).count();
 let pending_unexamined=if unexamined>0&&(attempted>=pending_count||previous_unexamined==unexamined){0}else{unexamined};
 let complete=lattice["completeSourceSearch"]==true&&count>0&&unresolved==0;
 let qualified=|pin:&Value|pin.as_str().and_then(|id|rows.get(id)).is_some_and(|r|r["complete"]==true&&r["actualStructuralMeaningSignatures"].as_array().is_some_and(|x|x.len()==1));
 contrasts_by_pin.retain(|_,p|qualified(&p["actualAcceptedCandidateSha256"])&&qualified(&p["actualOtherConditionalCandidateSha256"]));
 let this_work=work-remaining;
 s.total_work=s.total_work.saturating_add(this_work);
 let cross_readings=cross_by_pin.into_iter().filter_map(|(pin,mut candidate)|{let row=rows.get(&pin)?;if row["complete"]!=true||row["actualStructuralMeaningSignatures"].as_array().is_none_or(|v|v.len()!=1){return None;}candidate["actualCompleteConditionalNativeReading"]=json!(true);candidate["actualStructuralMeaningSignature"]=row["actualStructuralMeaningSignatures"][0].clone();Some(candidate)}).collect::<Vec<_>>();
 let preserved=rows.into_values().collect::<Vec<_>>();let contrasts=contrasts_by_pin.into_values().collect::<Vec<_>>();
 let result=json!({"schema":"asterion.control.live-final-native-acoustic-meaning-comparison/2","actualComparisonContextDigest":context,"actualComparisonContextStillIdentical":true,
  "actualFinalClosedAlternativeCount":count,"actualExaminedAlternativeMeanings":preserved,"actualCurrentUnresolvedCandidateCount":unresolved,
  "actualPendingUnexaminedCandidateCount":pending_unexamined,"actualResourceDeferredCandidateCount":unexamined.saturating_sub(pending_unexamined),
  "actualLargestAttemptedWorkGrant":old_work.max(work),"actualLargestAttemptedMemoryGrant":old_memory.max(memory),
  "actualSameAcousticPathSemanticContrastCandidateCount":contrasts.len(),"actualEphemeralSamePathLexicalContrasts":contrasts,"actualIndependentlySelectedCrossLanguageCompleteReadingCount":cross_readings.len(),"actualEphemeralCrossLanguageCandidates":cross_readings,
  "complete":complete,"actualWork":prior["actualWork"].as_u64().unwrap_or(0).saturating_add(this_work),"actualWorkThisGrant":this_work,
  "conditionalOnly":true,"candidateTextRetained":false,"actualBoundedLexicalContrastOnlyInCurrentHostVoiceSlot":true,"externalEffectsAuthorized":false});
 if let Err(e)=crate::voice::retain_final_context(live,&s.text,pcm,recognition,&key,&result){if e.starts_with("E_STALE")||e.starts_with("E_ACCEPTANCE_STALE")||e.starts_with("E_CANCELLED"){s.live_acoustic_source=Value::Null;return Ok(());}return Err(e);}
 install_final_context(s,result);Ok(())
}
fn final_signature(s:&Interaction)->Option<Value>{
 let m=&s.meaning;
 let exact=m["utteranceSource"]==s.source||m["originalUtteranceSource"]==s.source||
   s.interpretations.as_array().is_some_and(|a|a.iter().any(|r|r["surfaceReplayed"]==true&&r["meaning"]==*m))||
   m["actualCompleteCurrentSourceFragmentAndInheritedMeaningQualified"]==true&&m["clarifiedBy"]["source"]==s.source;
 if !exact{return None;}
 super::live_acoustic_context::final_signature(m)
}
/// Independently selected models can disagree about a language even when
/// the first model passed its own gate. Never use a candidate as intent or
/// authorize a new effect; ask the owner to supply their intended wording.
fn cross_language_clarification(s:&Interaction,signature:Option<&Value>,answer:&str)->Option<(String,Value)>{
 if s.evidence.source_packet_lease().is_none()||!s.source.starts_with("transient:")||s.plan["kind"].is_string()||answer.trim().is_empty(){return None;}
 let comparison=&s.live_acoustic_source["actualFinalContextualAcousticAlternatives"];if comparison["actualComparisonContextStillIdentical"]!=true{return None;}
 let mut candidates=Vec::new();let mut seen=BTreeSet::new();for row in s.live_acoustic_source["actualEphemeralCrossLanguageCandidates"].as_array().into_iter().flatten(){let text=row["actualConditionalCandidateText"].as_str()?;let pin=row["actualConditionalCandidateSha256"].as_str()?;let meaning=&row["actualStructuralMeaningSignature"];
  if row["actualCompleteConditionalNativeReading"]!=true||row["ownerIntentEstablished"]!=false||row["automaticDialogueDispatchAuthorized"]!=false||text.len()>512||pin!=asterion_store::persistence::hash(text.as_bytes())||signature==Some(meaning)||!seen.insert(pin){continue;}
  candidates.push((text,row));
 }
 if candidates.is_empty(){return None;}let(prefix,suffix)=match (s.language.as_str(),signature.is_some()){
  ("fr",true)=>("Un autre modèle linguistique sélectionné a donné un sens différent pour le même son : « "," ». Peux-tu reformuler ou saisir ce que tu voulais dire ?"),
  ("de",true)=>("Ein anderes ausgewähltes Sprachmodell ergab für dieselbe Aufnahme eine andere Bedeutung: „","“. Kannst du bitte wiederholen oder eingeben, was du gemeint hast?"),
  ("ja",true)=>("同じ音声に対して、別の選択済み言語モデルは異なる意味「","」を示しました。意図した言葉をもう一度話すか入力してください。"),
  ("en",true)=>("Another selected language model yielded a different meaning from the same audio: “","”. Could you repeat or type what you meant?"),
  ("fr",false)=>("Le sens du premier texte reste incertain. Un autre modèle linguistique sélectionné propose « "," » pour le même son. Peux-tu reformuler ou saisir ton intention ?"),
  ("de",false)=>("Die Bedeutung der ersten Erkennung ist noch unklar. Ein anderes ausgewähltes Sprachmodell schlägt für dieselbe Aufnahme „","“ vor. Kannst du bitte wiederholen oder eingeben, was du meinst?"),
  ("ja",false)=>("最初の認識の意味はまだ不明確です。同じ音声から別の選択済み言語モデルは「","」を候補として示しました。意図した言葉をもう一度話すか入力してください。"),
  ("en",false)=>("The first reading is still unclear. Another selected language model proposed “","” from the same audio. Could you repeat or type what you meant?"),_=>return None};
 let mut prompt=prefix.to_owned();let mut quoted=Vec::new();for(i,(text,row))in candidates.iter().enumerate(){if i>0{prompt.push_str(" / ");}let start=prompt.len();prompt.push_str(text);quoted.push((start,prompt.len(),row["actualAlternateSelectedLanguage"].as_str()?));}prompt.push_str(suffix);
 let final_answer=format!("{answer}\n\n{prompt}");let hash=|v:&str|asterion_store::persistence::hash(v.as_bytes());
 let mut at=0;let mut language_units=Vec::new();let mut sow=|a:usize,b:usize,locale:&str|{if a<b{language_units.push(json!({"sourceStartByte":a,"sourceEndByte":b,"language":locale,"actualExactSourceSpanSha256":hash(&prompt[a..b])}));}};
 for(a,b,locale)in quoted{if a<at{return None;}sow(at,a,&s.language);sow(a,b,locale);at=b;}sow(at,prompt.len(),&s.language);
 let receipt=json!({"schema":"asterion.control.native-cross-language-acoustic-meaning-clarification/1","actualOriginalUtteranceSource":s.source,"actualOriginalCoreAnswerSha256":hash(answer),"actualClarificationTextSha256":hash(&prompt),"actualClarificationLanguage":s.language,"actualClarificationExactLanguageUnits":language_units,"actualFinalAnswerSha256":hash(&final_answer),"actualPriorAcceptedTranscriptAnswerPreserved":true,"actualOriginalPcmSha256":s.live_acoustic_source["actualOriginalPcmSha256"],"actualSourceComparedConditionalLanguageAlternatives":candidates.iter().map(|(_,r)|json!({"actualAlternateLanguage":r["actualAlternateSelectedLanguage"],"actualConditionalCandidateSha256":r["actualConditionalCandidateSha256"],"actualStructuralMeaningSignature":r["actualStructuralMeaningSignature"]})).collect::<Vec<_>>(),"actualCurrentOwnerMustRestateOrType":true,"otherCandidateAdmittedAsOwnerIntent":false,"newCaptureOrExternalExecutionAuthorized":false});Some((prompt,receipt))
}
/// Actual native communication repair. The original verified result is
/// preserved; an acoustic alternative can only request a genuinely new
/// owner clarification. It can never become current intent by ranking.
pub(super) fn clarify_final(s:&mut Interaction,answer:&mut String,c:&AtomicBool)->Result<(),String>{
 if !s.answers.is_object()||s.answers["actualNativeConditionalAcousticClarification"].is_object()||s.answers["actualNativeCrossLanguageAcousticMeaningClarification"].is_object(){return Ok(());}
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: native acoustic meaning clarification".into());}
 let signature=final_signature(s);
 if s.live_acoustic_source["actualFinalContextualAcousticAlternatives"].is_object(){
  let current=comparison_context(s)?;
  let identical=s.live_acoustic_source["actualFinalContextualAcousticAlternatives"]["actualComparisonContextDigest"]==current;
  s.live_acoustic_source["actualFinalContextualAcousticAlternatives"]["actualComparisonContextStillIdentical"]=json!(identical);
 }
 if let Some((prompt,receipt))=signature.as_ref().and_then(|signature|source_native_acoustic_contrast::clarify(s,signature,answer,c)){
  answer.push_str("\n\n");answer.push_str(&prompt);
  s.answers["actualNativeConditionalAcousticClarification"]=receipt;
 }else if let Some((prompt,receipt))=cross_language_clarification(s,signature.as_ref(),answer){
  answer.push_str("\n\n");answer.push_str(&prompt);s.answers["actualNativeCrossLanguageAcousticMeaningClarification"]=receipt;
 }
 Ok(())
}
pub(super) fn delivery(s:&Interaction)->Value{
    let mut result=s.live_acoustic_source.clone();if result.is_null(){return result;}
    if let Some(row)=result.as_object_mut(){row.remove("actualEphemeralSamePathLexicalContrasts");row.remove("actualEphemeralCrossLanguageCandidates");}
    if result["actualFinalContextualAcousticAlternatives"].is_object(){
     let identical=comparison_context(s).ok().is_some_and(|pin|result["actualFinalContextualAcousticAlternatives"]["actualComparisonContextDigest"]==pin);
     result["actualFinalContextualAcousticAlternatives"]["actualComparisonContextStillIdentical"]=json!(identical);
    }
    let previous=result.as_object_mut().and_then(|v|v.remove("actualPriorConditionalNativeMeaningObservations")).unwrap_or(Value::Null);
    let final_meaning=&s.meaning;
    let final_atoms=final_meaning["atoms"].as_array().into_iter().flatten().map(|a|(asterion_store::persistence::hash(a.to_string().as_bytes()),a.clone())).collect::<BTreeMap<_,_>>();
    let final_qualified=final_meaning["act"].is_string()&&!final_atoms.is_empty()&&(final_meaning["utteranceSource"]==s.source||final_meaning["originalUtteranceSource"]==s.source||s.interpretations.as_array().is_some_and(|a|a.iter().any(|r|r["surfaceReplayed"]==true&&r["meaning"]==*final_meaning)));
    if let Some(accepted)=final_signature(s){
        let mut comparisons=Vec::new();for row in result["actualFinalContextualAcousticAlternatives"]["actualExaminedAlternativeMeanings"].as_array().into_iter().flatten(){let signatures=row["actualStructuralMeaningSignatures"].as_array();comparisons.push(json!({"candidateSha256":row["candidateSha256"],"actualNativeMeaningEquivalent":signatures.is_some_and(|xs|xs.contains(&accepted)),"actualDistinctConditionalMeanings":signatures.map_or(0,|xs|xs.iter().filter(|x|*x!=&accepted).count()),"actualContextRootCount":row["actualContextRootCount"],"complete":row["complete"]}));}
        result["actualFinalAcousticMeaningComparison"]=json!(comparisons);
    }
    let mut revisions=Vec::new();
    for prior in previous.as_array().into_iter().flatten(){
        if prior["actualCompleteSearch"]!=true{continue;}
        let old=prior["actualConditionalSharedAtoms"].as_array().into_iter().flatten().map(|a|(asterion_store::persistence::hash(a.to_string().as_bytes()),a)).collect::<BTreeMap<_,_>>();
        let kept=if final_qualified{old.keys().filter(|k|final_atoms.contains_key(*k)).cloned().collect::<Vec<_>>()}else{vec![]};
        let revised=if final_qualified{old.keys().filter(|k|!final_atoms.contains_key(*k)).cloned().collect::<Vec<_>>()}else{vec![]};
        revisions.push(json!({"actualPrefixObservationSha256":prior["actualPrefixObservationSha256"],"actualSourceFrames":prior["actualSourceFrames"],"actualConditionalSharedAtomCount":old.len(),"actualExactNativeFinalAtomComparisonAvailable":final_qualified,"actualRetainedConditionalAtomDigests":kept,"actualConditionalAtomsNotRetainedByFinalMeaningDigests":revised,"ownerCorrectionOrSpeechTruthEstablished":false}));
    }
    result["actualNativeConditionalSemanticRevisionComparison"]=json!(revisions);result["actualFinalNativeMeaningCompared"]=json!(result["actualFinalAcousticMeaningComparison"].as_array().is_some_and(|rows|!rows.is_empty()));result
}
