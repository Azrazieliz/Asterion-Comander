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
    let b=&live["source"];let visual=match (b["actualVisualSourcePacketLease"].as_str(),b["actualOriginalVisualRasterRoot"].as_str()){
        (None,None)=>false,(Some(lease),Some(raster)) if s.source.starts_with("transient:")&&raster.starts_with("reviewed-image:")&&evidence::packet_scope_current(lease)&&s.evidence.source_packet_lease()==Some(lease)&&s.evidence.roots().any(|r|r==raster)=>true,_=>return Err("E_STALE: reviewed visual acoustic scope retired".into())};let p=&b["actualForegroundPcmCaptureReceipt"];let r=&b["actualNativeSpeechRecognitionCandidateReceipt"];let rev=&r["actualNativeAcousticPrefixRevision"];
    let hint=&s.discourse["actualCurrentSpeechSourceLanguageHint"];
    let exact_locale_hint=hint["actualOriginalSource"]==s.source&&hint["actualOriginalTextSha256"]==asterion_store::persistence::hash(s.text.as_bytes())&&hint["actualHostRecognitionLanguageNotOwnerInstruction"]==true&&hint["actualRecognitionLocaleCandidate"]==r["actualRecognitionLanguage"]&&s.input_bindings.get("language")==Some(&input_hash(&json!("auto"))?);
    if b["schema"]!="asterion.control.reviewed-native-dialogue-acoustic-source/1"||b["newMicrophoneOrScreenCaptureAuthorized"]!=false||b["durableAudioOrConversationRetentionAuthorized"]!=false||!pin(&b["actualCanonicalConversationScopeSha256"])||b["actualForegroundSourceLease"].as_str().is_none_or(|v|v.len()!=36)||!root(&s.source)||
        live["actualOriginalSource"]!=s.source||live["actualOriginalObjective"]!=s.id||live["actualInvocation"]!=q["requestId"]||r["actualNativeUtteranceSource"]!=s.source||r["actualRecognitionCandidateText"]!=s.text||r["actualRecognitionCandidateTextSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||(!visual&&!exact_locale_hint&&r["actualRecognitionLanguage"]!=s.language)||r["actualAcceptedNativeRecognitionDispatch"]!=true||r["speechRecognitionTruthOrGeneralCompetenceEstablished"]!=false||r["wordLevelTimingEstablished"]!=false||r["speakerIdentityEstablished"]!=false||r["additionalExecutionAuthorized"]!=false||r["actualAcceptedBindingGeneration"].as_u64().is_none_or(|v|v==0)||!exact_pcm(p)||!super::source_native_voice_revision::validated(rev,p,r){return Err("E_VOICE_SOURCE: exact current ordinary canonical acoustic scope changed".into());}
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
/// Store only structural hashes, never any of the unconfirmed text or audio.
pub(super) fn acquire_final(s:&mut Interaction,q:&Value,work:u64,memory:u64,c:&AtomicBool)->Result<(),String>{
 if work<4{return Ok(());}let live=&q["nativeLiveAcousticSource"];let source=&live["source"];let pcm=&source["actualForegroundPcmCaptureReceipt"];let recognition=&source["actualNativeSpeechRecognitionCandidateReceipt"];
 let key=digest("control.live-final-acoustic-context",&json!([s.id,s.source,s.input_bindings,live["actualInvocation"],source["actualForegroundSourceLease"]]))?;
 let (snapshot,cache)=match crate::voice::live_final_lexical(live,&s.text,pcm,recognition,&key){Ok(v)=>v,Err(e) if e.starts_with("E_STALE")||e.starts_with("E_ACCEPTANCE_STALE")||e.starts_with("E_CANCELLED")=>{s.live_acoustic_source=Value::Null;return Ok(());},Err(e)=>return Err(e)};
 if let Some(v)=cache{s.live_acoustic_source["actualFinalContextualAcousticAlternatives"]=v;return Ok(());}
 let Some(snapshot)=snapshot else{return Ok(());};
 let lattice=snapshot.compose(true,work/2,memory/4,c)?;let charged=lattice["actualWork"].as_u64().unwrap_or(0);if charged>work/2{return Err("E_RESOURCE: final acoustic lattice work".into());}
 let mut remaining=work-charged;let mut alternatives=BTreeMap::<String,String>::new();for row in lattice["conditionalLexicalAlternatives"].as_array().into_iter().flatten(){if let Some(text)=row["conditionalExactSourceLexicalCandidate"].as_str().filter(|v|!v.is_empty()){alternatives.entry(asterion_store::persistence::hash(text.as_bytes())).or_insert_with(||text.into());}}
 let mut rows=Vec::new();let count=alternatives.len();let mut complete=lattice["completeSourceSearch"]==true;
 for (i,(pin,text)) in alternatives.into_iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: final contextual acoustic alternatives".into());}let share=remaining/(count-i)as u64;if share<4{complete=false;break;}
  let v=super::live_acoustic_context::contextual(s,&text,share,memory,c)?;let used=v["actualWork"].as_u64().unwrap_or(0);if used>share{return Err("E_RESOURCE: final acoustic contextual grant".into());}remaining-=used;complete&=v["complete"]==true;rows.push(json!({"candidateSha256":pin,"complete":v["complete"],"actualStructuralMeaningSignatures":v["signatures"],"actualContextRootCount":v["actualCurrentContextRoots"]}));
 }
 s.total_work=s.total_work.saturating_add(work-remaining);
 let result=json!({"actualFinalClosedAlternativeCount":count,"actualExaminedAlternativeMeanings":rows,"complete":complete&&count>0,"actualWork":work-remaining,"conditionalOnly":true,"candidateTextRetained":false,"externalEffectsAuthorized":false});
 if let Err(e)=crate::voice::retain_final_context(live,&s.text,pcm,recognition,&key,&result){if e.starts_with("E_STALE")||e.starts_with("E_ACCEPTANCE_STALE")||e.starts_with("E_CANCELLED"){s.live_acoustic_source=Value::Null;return Ok(());}return Err(e);}
 s.live_acoustic_source["actualFinalContextualAcousticAlternatives"]=result;Ok(())
}
pub(super) fn delivery(s:&Interaction)->Value{
    let mut result=s.live_acoustic_source.clone();if result.is_null(){return result;}
    let previous=result.as_object_mut().and_then(|v|v.remove("actualPriorConditionalNativeMeaningObservations")).unwrap_or(Value::Null);
    let final_meaning=&s.meaning;
    let final_atoms=final_meaning["atoms"].as_array().into_iter().flatten().map(|a|(asterion_store::persistence::hash(a.to_string().as_bytes()),a.clone())).collect::<BTreeMap<_,_>>();
    let final_qualified=final_meaning["act"].is_string()&&!final_atoms.is_empty()&&(final_meaning["utteranceSource"]==s.source||final_meaning["originalUtteranceSource"]==s.source||s.interpretations.as_array().is_some_and(|a|a.iter().any(|r|r["surfaceReplayed"]==true&&r["meaning"]==*final_meaning)));
    if final_qualified||final_meaning["actualCompleteCurrentSourceFragmentAndInheritedMeaningQualified"]==true&&final_meaning["clarifiedBy"]["source"]==s.source{
    if let Some(accepted)=super::live_acoustic_context::final_signature(final_meaning){
        let mut comparisons=Vec::new();for row in result["actualFinalContextualAcousticAlternatives"]["actualExaminedAlternativeMeanings"].as_array().into_iter().flatten(){let signatures=row["actualStructuralMeaningSignatures"].as_array();comparisons.push(json!({"candidateSha256":row["candidateSha256"],"actualNativeMeaningEquivalent":signatures.is_some_and(|xs|xs.contains(&accepted)),"actualDistinctConditionalMeanings":signatures.map_or(0,|xs|xs.iter().filter(|x|*x!=&accepted).count()),"complete":row["complete"]}));}
        result["actualFinalAcousticMeaningComparison"]=json!(comparisons);
    }
    }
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
