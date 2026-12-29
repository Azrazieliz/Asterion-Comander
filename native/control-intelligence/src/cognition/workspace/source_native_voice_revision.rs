//! Final accepted source-bound acoustic prefix history, never a dispatch
//! candidate. Previous partial text can be revised or discarded; source
//! authority remains the independently admitted final PCM/recognition pair.
use super::*;
/// Compare two exact foreground acoustic sources without inventing image
/// identities for a conversation which never selected a screen.
pub(super) fn same_foreground_scope(a:&Value,b:&Value)->bool{
 let anchored=|v:&Value|matches!(v["schema"].as_str(),Some("asterion.control.elysium-reviewed-foreground-voice-source/2"|"asterion.control.elysium-reviewed-attached-voice-source/3"));
 if anchored(a)||anchored(b){
  // Dialogue continuity crosses an explicitly changed visual attachment;
  // this never establishes a same visual-source or physical-world scope.
  return anchored(a)&&anchored(b)&&["actualForegroundConversationSourceRoot","actualForegroundConversationOpenedElapsedMs"].iter().all(|k|!a[*k].is_null()&&a[*k]==b[*k]);
 }
 ["actualCaptureGeneration","reviewedFrozenOriginalRasterRoot","actualFrozenPreviewElapsedMs","actualNativeWidth","actualNativeHeight"].iter().all(|k|!a[*k].is_null()&&a[*k]==b[*k])
}
fn pin(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|v|v.is_ascii_hexdigit()))}
/// Revalidate candidate-text byte ranges, actual accepted-model alignment
/// spans and exact rational PCM projection. These are conditional acoustic
/// paths, never independently observed word timestamps or physical intent.
fn constituent_projection_valid(v:&Value,p:&Value,r:&Value)->bool{
 if v["schema"]!="asterion.control.native-final-acoustic-constituent-projection/1"||v["actualFinalCandidateTextSha256"]!=r["actualRecognitionCandidateTextSha256"]||v["acousticAlignmentNotIndependentlyObservedWordTiming"]!=true||v["speechTruthOrAdditionalExecutionAuthorized"]!=false{return false;}
 let clock=&v["actualAcceptedSourceClock"];let(Some(rate),Some(frames),Some(analysis),Some(origin),Some(radius),Some(tokens))=(clock["sourceRate"].as_u64(),clock["observedSourceFrames"].as_u64(),clock["analysisSamples"].as_u64(),clock["firstAbsoluteTargetSample"].as_u64(),clock["filterRadiusSourceFrames"].as_u64(),v["actualObservedAcousticTokenCount"].as_u64())else{return false;};
 if rate==0||frames==0||clock["analysisRate"]!=16000||clock["complete"]!=true||clock["truncated"]!=false||p["actualAcceptedPcmFrameCount"]!=frames||p["actualSampleRateHz"]!=rate||clock["sourceChannels"]!=p["actualInterleavedChannelCount"]||tokens==0||tokens>1024{return false;}
 let Some(text)=r["actualRecognitionCandidateText"].as_str()else{return false;};let Some(rows)=v["actualConditionalLexicalConstituents"].as_array().filter(|x|!x.is_empty()&&x.len()<=1024)else{return false;};
 let(mut previous_byte,mut previous_token,mut previous_sample)=(0usize,0u64,0u64);
 for row in rows{
  let(Some(lo),Some(hi),Some(ta),Some(tb),Some(a),Some(b))=(row["actualFinalCandidateByteSpan"][0].as_u64().and_then(|v|usize::try_from(v).ok()),row["actualFinalCandidateByteSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok()),row["actualObservedAcousticTokenOrdinalRange"][0].as_u64(),row["actualObservedAcousticTokenOrdinalRange"][1].as_u64(),row["conditionalBestAcousticAlignmentAnalysisSampleRange"][0].as_u64(),row["conditionalBestAcousticAlignmentAnalysisSampleRange"][1].as_u64())else{return false;};
  let Some(word)=text.get(lo..hi).filter(|x|!x.is_empty()&&!x.chars().any(char::is_whitespace))else{return false;};
  if lo<previous_byte||ta<previous_token||a<previous_sample||ta>=tb||tb>tokens||a>=b||b>analysis||text.get(previous_byte..lo).is_none_or(|x|!x.chars().all(char::is_whitespace))||row["actualCandidateConstituentSha256"]!=asterion_store::persistence::hash(word.as_bytes())||row["actualExactLexicalSourceAlternativeCount"].as_u64().is_none_or(|x|x==0)||row["conditionalAlignmentNotGoldWordTiming"]!=true{return false;}
  let frame=&row["conditionalOriginalAcceptedPcmFrameClock"];let(Some(start),Some(end))=(origin.checked_add(a).and_then(|x|x.checked_mul(rate)),origin.checked_add(b).and_then(|x|x.checked_mul(rate)))else{return false;};
  if frame["startNumerator"]!=start||frame["endNumerator"]!=end||frame["denominator"]!=16000||frame["filterRadiusSourceFrames"]!=radius||end>frames.saturating_mul(16000).saturating_add(rate){return false;}
  previous_byte=hi;previous_token=tb;previous_sample=b;
 }
 text.get(previous_byte..).is_some_and(|x|x.chars().all(char::is_whitespace))
}
pub(super) fn validated(v:&Value,p:&Value,r:&Value)->bool{
 if v["schema"]!="asterion.control.native-accepted-acoustic-revision/1"||v["partialHypothesesNeverAuthorizedDispatch"]!=true||v["rawAudioRetained"]!=false||v["wordTimingOrSpeechTruthEstablished"]!=false{return false;}
 let f=&v["actualFinalSourceIdentity"];let Some(frames)=p["actualAcceptedPcmFrameCount"].as_u64()else{return false;};
 if f["actualOriginalAcceptedPcmSha256"]!=p["actualPcm16LittleEndianSha256"]||f["actualOriginalAcceptedPcmSourceFrames"]!=frames||f["actualSpeechAcceptanceId"]!=r["actualAcceptedModelBindingId"]||f["actualAcceptedModelArtifactSha256"]!=r["actualAcceptedModelArtifactSha256"]||v["actualConfirmedTranscriptSha256"]!=r["actualRecognitionCandidateTextSha256"]||f["actualNativeSessionEpoch"].as_u64().is_none_or(|x|x==0){return false;}
 if let Some(t)=v.get("actualNativeTurnTakingReceipt"){if !turn_timing_valid(t,p){return false;}}else if p.get("actualSelectedNativeSourceTurnBoundary").is_some(){return false;}
 if let Some(alignment)=v.get("actualFinalNativeAcousticConstituentProjection"){if !constituent_projection_valid(alignment,p,r){return false;}}
 if let Some(structure)=v.get("actualOriginalAcousticStructureReceipt"){if !crate::voice::source_acoustic_structure::valid(structure,p,f){return false;}}
 let Some(rows)=v["actualObservedPrefixHypotheses"].as_array().filter(|x|x.len()<=12)else{return false;};let(mut last,mut analysis)=(0,0);let mut prior=None::<&Value>;
 for o in rows{let(Some(n),Some(a),Some(scored))=(o["actualOriginalAcceptedPcmSourceFrames"].as_u64(),o["actualCurrentAnalysisSamples"].as_u64(),o["actualScoredAnalysisFrames"].as_u64())else{return false;};
  if o["schema"]!="asterion.control.native-accepted-acoustic-prefix-observation/1"||n<=last||n>frames||a<analysis||scored==0||scored>1500||scored.saturating_mul(320)>a||!pin(&o["actualOriginalAcceptedPcmPrefixSha256"])||o["actualSpeechAcceptanceId"]!=f["actualSpeechAcceptanceId"]||o["actualAcceptedModelArtifactSha256"]!=f["actualAcceptedModelArtifactSha256"]||o["actualNativeSessionEpoch"]!=f["actualNativeSessionEpoch"]||o["prefixMayBeRevised"]!=true||o["speechRecognitionAcquired"]!=false||o["finalSegment"]!=false||o["wordTimingEstablished"]!=false{return false;}
  if o["actualAcousticClosedLexicalPrefixComposition"]==true{
   let(Some(raw),Some(closed),Some(n))=(o["conditionalSharedPrefixText"].as_str(),o["conditionalSharedClosedLexicalPrefixText"].as_str(),o["actualSharedClosedLexicalPrefixTokenCount"].as_u64())else{return false;};
   if n>o["actualSharedSurvivingTokenPrefix"].as_array().map_or(0,Vec::len)as u64||!raw.starts_with(closed)||(!closed.is_empty()&&!raw.get(closed.len()..).is_some_and(|s|s.is_empty()||s.starts_with(char::is_whitespace))){return false;}
  }
  let Some(candidates)=o["actualRetainedBeamAlternatives"].as_array().filter(|v|!v.is_empty()&&v.len()<=3)else{return false;};
  for a in candidates{if a["conditionalPartialText"].as_str().is_none_or(|x|x.len()>24000)||a["actualRetainedAcousticTokenSequence"].as_array().is_none_or(|x|x.len()>1024)||!a["actualRetainedBeamLogMass"].as_f64().is_some_and(|x|x.is_finite()){return false;}if o["actualAcousticClosedLexicalPrefixComposition"]==true{let raw=a["conditionalPartialText"].as_str().unwrap_or("");let Some(closed)=a["conditionalCompletedLexicalPrefixText"].as_str()else{return false;};if a["unfinishedAcousticLexicalTailNotSemanticInput"]!=true||a["actualCompletedLexicalPrefixTokenCount"].as_u64().is_none_or(|n|n>a["actualRetainedAcousticTokenSequence"].as_array().map_or(0,Vec::len)as u64)||!raw.starts_with(closed)||(!closed.is_empty()&&!raw.get(closed.len()..).is_some_and(|s|s.is_empty()||s.starts_with(char::is_whitespace))){return false;}}}
  if let Some(old)=prior{let x=old["actualRetainedBeamAlternatives"][0]["conditionalPartialText"].as_str().unwrap_or("");let y=o["actualRetainedBeamAlternatives"][0]["conditionalPartialText"].as_str().unwrap_or("");let common=x.chars().zip(y.chars()).take_while(|(a,b)|a==b).count();
   if o["actualPriorObservationSha256"]!=asterion_store::persistence::hash(old.to_string().as_bytes())||o["actualPriorLeadingCandidateCommonUnicodePrefixLength"]!=common as u64||o["actualPreviousLeadingCandidateChanged"]!=(!x.is_empty()&&x!=y){return false;}
  }
  prior=Some(o);last=n;analysis=a;
 }
 // The selected version-2 boundary must reopen the actual retained
 // original prefix observation and reconstruct its all-beam evidence.
 if let Some(chosen)=p.get("actualSelectedNativeSourceTurnBoundary"){let adaptive=&chosen["actualAdaptiveContinuationTiming"];
  if adaptive["schema"]=="asterion.control.native-source-turn-timing-policy/2"{if let Some(expected)=adaptive.get("actualCurrentClosedLexicalBoundaryEvidence").filter(|v|!v.is_null()){
   let Some(key)=expected["actualOriginalPrefixObservationSha256"].as_str()else{return false;};
   if !rows.iter().any(|o|asterion_store::persistence::hash(o.to_string().as_bytes())==key&&crate::voice::lexical_boundary_evidence(o).as_ref()==Some(expected)){return false;}
  }}
 }
 let last=prior.and_then(|x|x["actualRetainedBeamAlternatives"][0]["conditionalPartialText"].as_str()).unwrap_or("");let final_text=r["actualRecognitionCandidateText"].as_str().unwrap_or("");let common=last.chars().zip(final_text.chars()).take_while(|(a,b)|a==b).count();
 v["actualLastCandidateFinalCommonUnicodePrefixLength"]==common as u64
}

fn original_context_pin_valid(pin_value:&Value,interruption:&Value)->bool{
 let roots=|key:&str|->Option<BTreeSet<String>>{let rows=pin_value[key].as_array()?;let result=rows.iter().map(|r|r.as_str().filter(|v|!v.is_empty()&&v.len()<=1024&&!v.chars().any(char::is_control)).map(str::to_owned)).collect::<Option<BTreeSet<_>>>()?;(rows.len()==result.len()).then_some(result)};
 let (Some(graph),Some(proofs),Some(allowed))=(roots("actualOriginalGraphSourceRoots"),roots("actualOriginalGraphProofSourceRoots"),roots("actualOriginalAllowedContextSourceRoots"))else{return false;};
 pin_value["schema"]=="asterion.control.elysium-original-interrupted-context-pin/1"&&pin_value["actualOriginalSourcePacketLease"].as_str().is_some_and(|r|r.starts_with("elysium-screen:")&&r.len()==51)&&pin_value["actualOriginalSourcePacketGeneration"].as_u64().is_some_and(|g|g>0)&&pin_value["actualOriginalInterruptedCandidateSha256"]==interruption["actualInterruptedPriorCandidateInputSha256"]&&pin(&pin_value["actualOriginalNativeGraphSha256"])&&pin_value["actualOriginalContextLastSemanticTurnPosition"].as_u64().is_some_and(|v|v>0)&&!graph.is_empty()&&graph.is_subset(&allowed)&&proofs.is_subset(&allowed)&&pin_value["actualPriorContextOnlyNotSelectedMeaning"]==true&&pin_value["externalEffectsAuthorized"]==false
}
pub(super) fn drained_progressive_segment(v:&Value,epoch:&Value,sha:&Value,expression:&Value,extent:u64)->bool{
 let frames=v["actualPlayedPcmFrames"].as_u64().unwrap_or(0);
 if v["schema"]!="asterion.control.native-observed-complete-expression-device-delivery/1"||v["actualPlaybackSourceHostTurnEpoch"]!=*epoch||v["actualSpeakableTextSha256"]!=*sha||v["actualNativeExpressionReceiptSha256"]!=*expression||frames==0||v["actualAcceptedPcmFrames"]!=frames||v["actualWrittenPcmFrames"]!=frames||v["actualDroppedPcmFrames"]!=0||v["actualNativePlannedDeviceStreamDrained"]!=true||v["actualPlaybackDeviceClosed"]!=true||v["heardWordsOrUnderstandingEstablished"]!=false||v["rawPcmOrAnswerRetained"]!=false||v["newCaptureOrExternalExecutionAuthorized"]!=false||v["actualRenderedSourceByteBoundary"]!=extent{return false;}
 let Some(spans)=v["actualCompletedPlannedPhraseSourceByteSpans"].as_array().filter(|v|!v.is_empty())else{return false;};let mut last=0;
 for span in spans{let(Some(a),Some(b))=(span[0].as_u64(),span[1].as_u64())else{return false;};if a<last||a>=b||b>extent{return false;}last=b;}last==extent
}
fn progressive_interruption_valid(v:&Value)->bool{
 let p=&v["actualProgressiveProofDeliveryAtInterruption"];let Some(extent)=p["actualExactPrefixUtf8Bytes"].as_u64().filter(|v|*v>0)else{return false;};
 if p["schema"]!="asterion.control.observed-progressive-proof-host-interruption/1"||!pin(&p["actualOriginalProofPrefixDigest"])||!pin(&p["actualExactPrefixSha256"])||!pin(&p["actualPrefixExpressionSha256"])||p["actualOriginalInputSha256"]!=v["actualInterruptedPriorCandidateInputSha256"]||p["actualOriginalOwnerSource"].as_str().is_none_or(|v|!v.starts_with("transient:"))||p["actualOriginalSourcePacketLease"].as_str().is_none_or(|v|!v.starts_with("elysium-screen:"))||p["actualOriginalSourcePacketGeneration"].as_u64().is_none_or(|v|v==0)||p["actualOriginalProofSourceRoots"].as_array().is_none_or(|v|v.is_empty()||v.iter().any(|r|r.as_str().is_none()))||p["actualNativeObjectiveOrOwnerUnderstandingEstablished"]!=false||p["newCaptureOrExternalExecutionAuthorized"]!=false{return false;}
 let prefix=&p["actualEarlierPrefixDeviceReceipt"];let boundary=&p["actualCurrentSegmentDeviceBoundary"];let binding=&p["actualOriginalNativeFinalBinding"];
 if prefix.is_null()&&boundary.is_null(){return false;}
 if !prefix.is_null()&&!drained_progressive_segment(prefix,&v["actualPreviousHostVoiceTurnEpoch"],&p["actualExactPrefixSha256"],&p["actualPrefixExpressionSha256"],extent){return false;}
 let Some(segment)=p["actualCurrentProgressiveSegment"].as_str().filter(|v|matches!(*v,"prefix"|"remainder"|"between-segments"))else{return false;};
 if boundary.is_null(){return !prefix.is_null()&&v["actualPlayedFramesAtOwnerInterruption"]==0&&v["actualPlaybackSampleRateHz"]==0;}
 if !pin(&boundary["actualNativeExpressionReceiptSha256"])||!pin(&boundary["actualSpeakableTextSha256"])||boundary["actualPlaybackFramePosition"]!=v["actualPlayedFramesAtOwnerInterruption"]||v["actualPlaybackSampleRateHz"]!=p["actualCurrentSegmentSampleRateHz"]||v["actualPlaybackSampleRateHz"].as_u64().is_none_or(|v|v==0)||boundary["actualCompletePlannedPhraseFrameCount"].as_u64().is_none()||boundary["actualRenderedSourceByteBoundary"].as_u64().is_none()||boundary["heardWordsOrUnderstandingEstablished"]!=false{return false;}
 if segment=="prefix"{return boundary["actualSpeakableTextSha256"]==p["actualExactPrefixSha256"]&&boundary["actualNativeExpressionReceiptSha256"]==p["actualPrefixExpressionSha256"]&&boundary["actualRenderedSourceByteBoundary"].as_u64().is_some_and(|v|v<=extent);}
 if segment!="remainder"||prefix.is_null()||binding["schema"]!="asterion.control.native-progressive-speech-final-binding/1"||binding["actualOriginalProofPrefixDigest"]!=p["actualOriginalProofPrefixDigest"]||binding["actualOriginalOwnerSource"]!=p["actualOriginalOwnerSource"]||binding["actualSourcePacketLease"]!=p["actualOriginalSourcePacketLease"]||binding["actualRemainderTextSha256"]!=boundary["actualSpeakableTextSha256"]||binding["actualRemainderExpressionSha256"]!=boundary["actualNativeExpressionReceiptSha256"]||binding["actualPlaybackOrOwnerUnderstandingEstablished"]!=false||binding["newCaptureOrExternalExecutionAuthorized"]!=false{return false;}
 let(Some(end),Some(start),Some(rendered))=(binding["actualFullFinalSourceByteExtent"].as_u64(),binding["actualExactFinalRemainderFromByte"].as_u64(),boundary["actualRenderedSourceByteBoundary"].as_u64())else{return false;};start>=extent&&end.checked_sub(start).is_some_and(|n|rendered<=n)
}
pub(super) fn interruption_observation_valid(v:&Value)->bool{
 let root=v["actualPreviousReviewedVoiceSourceRoot"].as_str().and_then(|v|v.strip_prefix("reviewed-elysium-voice:")).is_some_and(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit()));
 let(Some(before),Some(_at),Some(_frames),Some(_rate))=(v["actualPreviousHostVoiceTurnEpoch"].as_u64(),v["actualOwnerInterruptionElapsedMs"].as_u64(),v["actualPlayedFramesAtOwnerInterruption"].as_u64(),v["actualPlaybackSampleRateHz"].as_u64())else{return false;};
 if v.get("actualNativeInterruptedHostStage").is_some_and(|x|!x.is_string()){return false;}let stage=v["actualNativeInterruptedHostStage"].as_str().unwrap_or("speaking");
 let forming=matches!(stage,"forming-response"|"forming-with-progressive-delivery");
 if !forming&&stage!="speaking"||stage=="forming-response"&&(v.get("actualNativeSemanticExpressionDelivery").is_some()||_frames!=0||_rate!=0||!pin(&v["actualInterruptedPriorCandidateInputSha256"]))||stage=="forming-with-progressive-delivery"&&(v.get("actualNativeSemanticExpressionDelivery").is_some()||!pin(&v["actualInterruptedPriorCandidateInputSha256"])||!progressive_interruption_valid(v)){return false;}
 if let Some(p)=v.get("actualInterruptedOriginalContextPin"){if !forming||!original_context_pin_valid(p,v){return false;}}
 if v.get("actualPriorNativeSelectedFrontierNotCarried").is_some_and(|p|!forming||p!=&json!(true)||v.get("actualInterruptedNativeSemanticFrontier").is_some()){return false;}
 if let Some(f)=v.get("actualInterruptedNativeSemanticFrontier"){
  if !forming||f["schema"]!="asterion.control.interrupted-native-semantic-frontier/1"||f.to_string().len()>32768||f["actualOriginalSource"].as_str().is_none_or(|r|!r.starts_with("transient:"))||f["actualOriginalInvocation"].as_str().is_none_or(str::is_empty)||f["actualOriginalInvocation"]!=f["actualOriginalObjective"]||f["actualOriginalInputSha256"]!=v["actualInterruptedPriorCandidateInputSha256"]||!pin(&f["actualOriginalNativeCheckpointDigest"])||!pin(&f["actualSelectedNativeMeaningSha256"])||f["actualOriginalNativeModelRevision"].as_str().is_none_or(str::is_empty)||f["actualOriginalSourcePacketLease"].as_str().is_none_or(|r|!r.starts_with("elysium-screen:"))||f["actualOriginalSourceDependencies"].as_array().is_none_or(Vec::is_empty)||f["actualConditionalTypedNativeMeaning"]["atoms"].as_array().is_none_or(Vec::is_empty)||f["actualNativeMeaningWitnessedInCheckpoint"]!=true||f["actualPriorAnswerCompletedOrAuthorized"]!=false||f["newCaptureOrExternalExecutionAuthorized"]!=false{return false;}
 }
 let expression=v.get("actualNativeSemanticExpressionDelivery").is_none_or(|x|pin(&x["actualNativeExpressionReceiptSha256"])&&pin(&x["actualSpeakableTextSha256"])&&x["actualPlaybackFramePosition"].as_u64().is_some()&&x["actualCompletePlannedPhraseFrameCount"].as_u64().is_some_and(|v|v<=96)&&x["actualRenderedSourceByteBoundary"].as_u64().is_some_and(|v|v<=16384)&&x["heardWordsOrUnderstandingEstablished"]==false);
 root&&before>0&&v["actualForegroundOwnerInterruptionTap"]==true&&v["actualPreviousReplyFullyHeardEstablished"]==false&&v["wordLevelPlaybackTimingEstablished"]==false&&expression
}

/// The independently observed interruption and the subsequent acoustic
/// capture are separate events; a typed continuation has no capture clock.
pub(super) fn interruption_valid(v:&Value,p:&Value)->bool{
 if !interruption_observation_valid(v){return false;}
 let(Some(before),Some(current),Some(at),Some(open))=(v["actualPreviousHostVoiceTurnEpoch"].as_u64(),p["actualNativeVoiceTurnEpoch"].as_u64(),v["actualOwnerInterruptionElapsedMs"].as_u64(),p["actualCaptureOpenedElapsedMs"].as_u64())else{return false;};
 before<current&&at<=open
}

pub(super) fn turn_timing_valid(t:&Value,p:&Value)->bool{
 if t["schema"]!="asterion.control.native-acoustic-turn-timing-receipt/1"||t["actualFinalOriginalAcceptedPcmSha256"]!=p["actualPcm16LittleEndianSha256"]||t["actualFinalOriginalAcceptedPcmSourceFrames"]!=p["actualAcceptedPcmFrameCount"]||t["actualSourceSampleRateHz"]!=p["actualSampleRateHz"]||t["speechOnsetEndOrSemanticCompletionEstablished"]!=false||t["newCaptureOrExecutionAuthorized"]!=false{return false;}
 let(Some(frames),Some(rate),Some(through))=(p["actualAcceptedPcmFrameCount"].as_u64(),p["actualSampleRateHz"].as_u64(),t["actualCompleteNativeObservedSourceFrames"].as_u64())else{return false;};if through>frames||rate==0{return false;}
 let Some(onsets)=t["actualNativeAcousticActivityOnsets"].as_array().filter(|v|v.len()<=48)else{return false;};let Some(ends)=t["actualNativeAcousticActivityEndCandidates"].as_array().filter(|v|v.len()<=48)else{return false;};let Some(proposals)=t["actualRecentSourceTurnBoundaryProposals"].as_array().filter(|v|v.len()<=8)else{return false;};
 if onsets.iter().any(|r|r["actualNativeActivityStartSourceFrame"].as_u64().is_none_or(|v|v>through)||r["recognizedSpeechEstablished"]!=false){return false;}
 for r in ends{let(Some(a),Some(b))=(r["actualNativeActivityStartSourceFrame"].as_u64(),r["actualNativeLastActiveEndSourceFrame"].as_u64())else{return false;};if a>=b||b>through||r["recognizedSpeechEstablished"]!=false||r["actualNativeEndpointReason"].as_str().is_none_or(|v|!matches!(v,"silence"|"limit"|"gap"|"complete"|"truncated"|"cancelled")){return false;}}
 let mut prior=0;for r in proposals{let(Some(n),Some(c),Some(q),Some(hold),Some(end))=(r["actualOriginalAcceptedPcmSourceFrames"].as_u64(),r["actualCompleteNativeObservedSourceFrames"].as_u64(),r["actualCurrentQuietSourceFrameCount"].as_u64(),r["conditionalRequiredContinuationPauseMs"].as_u64(),r["actualNativeAcousticEndCandidateFrame"].as_u64())else{return false;};
  if r["schema"]!="asterion.control.native-source-turn-timing/1"||n<=prior||n>frames||c>n||end>c||q>c||q<rate.saturating_mul(hold)/1000||!valid_source_hold(r,rate,hold,n)||r["actualSourceSampleRateHz"]!=rate||r["conditionalTurnBoundaryProposal"]!=true||r["acousticActivityOrQuietNotSpeechOrMeaningCompletion"]!=true||r["newCaptureOrExecutionAuthorized"]!=false||!pin(&r["actualOriginalAcceptedPcmPrefixSha256"]){return false;}prior=n;
 }
 if let Some(chosen)=p.get("actualSelectedNativeSourceTurnBoundary"){if p["actualCaptureCompletionReason"]!="native-acoustic-boundary-proposal"||!proposals.contains(chosen){return false;}}
 true
}

fn valid_source_hold(r:&Value,rate:u64,hold:u64,frames:u64)->bool{
 let Some(adaptive)=r.get("actualAdaptiveContinuationTiming")else{return matches!(hold,900|1400|1650);};
 let Some(base)=adaptive["baselinePauseMs"].as_u64().filter(|v|matches!(*v,900|1400|1650))else{return false;};
 if adaptive["acousticPauseNotRecognizedSpeechOrOwnerIntent"]!=true{return false;}
 let parse=|v:&Value,max:u64|->Option<Vec<u64>>{v.as_array().filter(|r|r.len()<=48)?.iter().map(|r|r.as_u64().filter(|n|*n>0&&*n<=max)).collect()};
 let Some(gaps)=parse(&adaptive["actualEarlierWithinCaptureQuietGapFrames"],frames)else{return false;};
 if gaps.iter().copied().try_fold(0u64,u64::checked_add).is_none_or(|n|n>frames){return false;}
 let prior=if let Some(v)=adaptive.get("actualSameSessionPriorAcceptedTurnQuietGapFrames"){let Some(p)=parse(v,rate.saturating_mul(30))else{return false;};p}else{vec![]};
 let semantic=adaptive.get("actualCurrentConditionalSemanticObservation").filter(|v|!v.is_null());
 if semantic.is_some_and(|v|!pin(&v["actualPrefixObservationSha256"])||v["actualSemanticPrefixSourceFrames"].as_u64().is_none_or(|n|n==0||n>frames)||v["actualAllConditionalAlternativeSearchesComplete"].as_bool().is_none()||v["actualSharedConditionalNativeMeaningCount"].as_u64().is_none()||v["semanticCompletenessOfSpokenUtteranceEstablished"]!=false){return false;}
 if adaptive["schema"]=="asterion.control.native-source-turn-timing-policy/2"{
  let Some(cadence)=parse(&adaptive["actualMeasuredOriginalPrefixChangeIntervals"],frames)else{return false;};if cadence.iter().copied().try_fold(0u64,u64::checked_add).is_none_or(|n|n>frames){return false;}
  let Some(last)=adaptive["actualLastObservedAllBeamShapeChangeSourceFrame"].as_u64().filter(|v|*v<=frames)else{return false;};
  let Some(stable)=r["actualConsecutiveUnchangedPrefixObservations"].as_u64()else{return false;};
  let lexical=adaptive.get("actualCurrentClosedLexicalBoundaryEvidence").filter(|v|!v.is_null());
  if let Some(l)=lexical{
   let Some(beam)=l["actualRetainedBeamAlternativeCount"].as_u64().filter(|v|(1..=3).contains(v))else{return false;};
   if l["schema"]!="asterion.control.native-acoustic-lexical-boundary-evidence/1"||!pin(&l["actualOriginalPrefixObservationSha256"])||!pin(&l["actualClosedLexicalScopeSha256"])||!pin(&l["actualAllBeamShapeSha256"])||l["actualSourceFrames"].as_u64().is_none_or(|n|n==0||n>frames||last>n)||l["actualNonemptyClosedLexicalAlternativeCount"].as_u64().is_none_or(|n|n>beam)||l["actualOpenOrUnresolvedLexicalTailCount"].as_u64().is_none_or(|n|n>beam)||l["closedLexicalPathsNotVerifiedSpokenTurnCompleteness"]!=true{return false;}
  }else if last!=0||stable!=0||!cadence.is_empty(){return false;}
  if let Some(m)=semantic{
   if !pin(&m["actualSemanticLexicalScopeSha256"])||m["actualEveryClosedLexicalAlternativeHasUniqueNativeReading"].as_bool().is_none()||m["actualEveryClosedLexicalAlternativeHasUniqueContextRoleReading"].as_bool().is_none()||m["actualUnresolvedNativeSourceMeaningCount"].as_u64().is_none()||lexical.is_none_or(|l|m["actualSemanticLexicalScopeSha256"]!=l["actualClosedLexicalScopeSha256"]||l["actualSourceFrames"].as_u64().is_none_or(|n|m["actualSemanticPrefixSourceFrames"].as_u64().unwrap_or(u64::MAX)>n)){return false;}
  }
  if crate::voice::base_hold(frames,rate,last,stable,lexical)!=base{return false;}
  let(expected,allowance,decision)=crate::voice::adaptive_hold_v2(rate,frames,base,last,stable,&gaps,&prior,&cadence,lexical,semantic);
  return hold==expected&&adaptive["actualMeasuredQuietGapAllowanceMs"]==allowance&&adaptive["actualSourceTurnPolicyDecision"]==decision;
 }
 if adaptive.get("schema").is_some(){return false;}
 // Legacy producer already weighted current source gaps twice and
 // carried a same-session prior distribution. Reopen that exact policy
 // when the receipt includes the prior field; never reject valid
 // adaptive PCM just because the validator used a different weighting.
 let mut weighted=prior;weighted.extend(gaps.iter().copied());if adaptive.get("actualSameSessionPriorAcceptedTurnQuietGapFrames").is_some(){weighted.extend(gaps);}
 let(expected,allowance)=crate::voice::adaptive_hold(rate,base,&weighted,semantic);hold==expected&&adaptive["actualMeasuredQuietGapAllowanceMs"]==allowance
}
