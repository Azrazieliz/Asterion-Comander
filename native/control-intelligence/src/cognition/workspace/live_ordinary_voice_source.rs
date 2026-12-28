//! Current ordinary canonical accepted acoustic source. Not an Evidence
//! document, not a raster, not a retained source dependency. It is re-opened
//! at each authenticated quantum from the actual live confirmed voice slot.
use super::*;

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
    let b=&live["source"];let p=&b["actualForegroundPcmCaptureReceipt"];let r=&b["actualNativeSpeechRecognitionCandidateReceipt"];let rev=&r["actualNativeAcousticPrefixRevision"];
    if b["schema"]!="asterion.control.reviewed-native-dialogue-acoustic-source/1"||b["newMicrophoneOrScreenCaptureAuthorized"]!=false||b["durableAudioOrConversationRetentionAuthorized"]!=false||!pin(&b["actualCanonicalConversationScopeSha256"])||b["actualForegroundSourceLease"].as_str().is_none_or(|v|v.len()!=36)||!root(&s.source)||
        live["actualOriginalSource"]!=s.source||live["actualOriginalObjective"]!=s.id||live["actualInvocation"]!=q["requestId"]||r["actualNativeUtteranceSource"]!=s.source||r["actualRecognitionCandidateText"]!=s.text||r["actualRecognitionCandidateTextSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||r["actualRecognitionLanguage"]!=s.language||r["actualAcceptedNativeRecognitionDispatch"]!=true||r["speechRecognitionTruthOrGeneralCompetenceEstablished"]!=false||r["wordLevelTimingEstablished"]!=false||r["speakerIdentityEstablished"]!=false||r["additionalExecutionAuthorized"]!=false||r["actualAcceptedBindingGeneration"].as_u64().is_none_or(|v|v==0)||!exact_pcm(p)||!super::source_native_voice_revision::validated(rev,p,r){return Err("E_VOICE_SOURCE: exact current ordinary canonical acoustic scope changed".into());}
    let previous=crate::voice::live_final_source(live,&s.text,p,r)?;
    // The full host envelope, PCM energy rows, original clocks and acoustic
    // candidates never enter the serializable Interaction. Retain only the
    // working conditional semantic comparison and exact source pin here.
    let previous=previous.into_iter().filter(|m|m["actualNativeLanguageModelRevision"]==s.model["revision"]).collect::<Vec<_>>();
    Ok(json!({"actualOrdinaryAcousticSourceEphemeral":true,"actualOriginalPcmSha256":p["actualPcm16LittleEndianSha256"],"actualFinalRecognitionCandidateSha256":r["actualRecognitionCandidateTextSha256"],"actualAcousticPrefixRevisionDigest":digest("control.meaning.voice-prefix-revision",rev)?,"actualCaptureCompletionReason":p["actualCaptureCompletionReason"],"actualPriorCandidateCount":rev["actualObservedPrefixHypotheses"].as_array().map_or(0,Vec::len),"actualNativeAcousticFinalSourceFrames":p["actualAcceptedPcmFrameCount"],"actualNativeAcousticSampleRateHz":p["actualSampleRateHz"],"actualNativeSourceClockWitnessCount":p["actualDeviceMonotonicClockWitnessCount"],"actualPriorConditionalNativeMeaningObservations":previous,"actualCurrentOriginalSource":s.source,"speechCompletionEstablished":false,"actualPriorReplyInterruption":Value::Null,"previousReplyFullyHeardEstablished":false,"nativeSpeechTruthEstablished":false,"partialHypothesesUsedAsMeaning":false,"rawPcmRetained":false,"durableAcousticSourceRetained":false}))
}
/// Compare prior complete lexical-path readings with the actual final
/// independently parsed native meaning. Exact set difference only: partial
/// acoustic hypotheses cannot silently become the final user's intention.
pub(super) fn delivery(s:&Interaction)->Value{
    let mut result=s.live_acoustic_source.clone();if result.is_null(){return result;}
    let previous=result.as_object_mut().and_then(|v|v.remove("actualPriorConditionalNativeMeaningObservations")).unwrap_or(Value::Null);
    let final_meaning=&s.meaning;
    let final_atoms=final_meaning["atoms"].as_array().into_iter().flatten().map(|a|(asterion_store::persistence::hash(a.to_string().as_bytes()),a.clone())).collect::<BTreeMap<_,_>>();
    let final_qualified=final_meaning["act"].is_string()&&!final_atoms.is_empty()&&(final_meaning["utteranceSource"]==s.source||final_meaning["originalUtteranceSource"]==s.source||s.interpretations.as_array().is_some_and(|a|a.iter().any(|r|r["surfaceReplayed"]==true&&r["meaning"]==*final_meaning)));
    let mut revisions=Vec::new();
    for prior in previous.as_array().into_iter().flatten(){
        if prior["actualCompleteSearch"]!=true{continue;}
        let old=prior["actualConditionalSharedAtoms"].as_array().into_iter().flatten().map(|a|(asterion_store::persistence::hash(a.to_string().as_bytes()),a)).collect::<BTreeMap<_,_>>();
        let kept=if final_qualified{old.keys().filter(|k|final_atoms.contains_key(*k)).cloned().collect::<Vec<_>>()}else{vec![]};
        let revised=if final_qualified{old.keys().filter(|k|!final_atoms.contains_key(*k)).cloned().collect::<Vec<_>>()}else{vec![]};
        revisions.push(json!({"actualPrefixObservationSha256":prior["actualPrefixObservationSha256"],"actualSourceFrames":prior["actualSourceFrames"],"actualConditionalSharedAtomCount":old.len(),"actualExactNativeFinalAtomComparisonAvailable":final_qualified,"actualRetainedConditionalAtomDigests":kept,"actualConditionalAtomsNotRetainedByFinalMeaningDigests":revised,"ownerCorrectionOrSpeechTruthEstablished":false}));
    }
    result["actualNativeConditionalSemanticRevisionComparison"]=json!(revisions);result["actualFinalNativeMeaningCompared"]=json!(final_qualified);result
}
