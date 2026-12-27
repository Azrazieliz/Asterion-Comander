//! Final accepted source-bound acoustic prefix history, never a dispatch
//! candidate. Previous partial text can be revised or discarded; source
//! authority remains the independently admitted final PCM/recognition pair.
use super::*;
fn pin(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|v|v.is_ascii_hexdigit()))}
pub(super) fn validated(v:&Value,p:&Value,r:&Value)->bool{
 if v["schema"]!="asterion.control.native-accepted-acoustic-revision/1"||v["partialHypothesesNeverAuthorizedDispatch"]!=true||v["rawAudioRetained"]!=false||v["wordTimingOrSpeechTruthEstablished"]!=false{return false;}
 let f=&v["actualFinalSourceIdentity"];let Some(frames)=p["actualAcceptedPcmFrameCount"].as_u64()else{return false;};
 if f["actualOriginalAcceptedPcmSha256"]!=p["actualPcm16LittleEndianSha256"]||f["actualOriginalAcceptedPcmSourceFrames"]!=frames||f["actualSpeechAcceptanceId"]!=r["actualAcceptedModelBindingId"]||f["actualAcceptedModelArtifactSha256"]!=r["actualAcceptedModelArtifactSha256"]||v["actualConfirmedTranscriptSha256"]!=r["actualRecognitionCandidateTextSha256"]||f["actualNativeSessionEpoch"].as_u64().is_none_or(|x|x==0){return false;}
 if let Some(t)=v.get("actualNativeTurnTakingReceipt"){if !turn_timing_valid(t,p){return false;}}else if p.get("actualSelectedNativeSourceTurnBoundary").is_some(){return false;}
 let Some(rows)=v["actualObservedPrefixHypotheses"].as_array().filter(|x|x.len()<=12)else{return false;};let(mut last,mut analysis)=(0,0);let mut prior=None::<&Value>;
 for o in rows{let(Some(n),Some(a),Some(scored))=(o["actualOriginalAcceptedPcmSourceFrames"].as_u64(),o["actualCurrentAnalysisSamples"].as_u64(),o["actualScoredAnalysisFrames"].as_u64())else{return false;};
  if o["schema"]!="asterion.control.native-accepted-acoustic-prefix-observation/1"||n<=last||n>frames||a<analysis||scored==0||scored>1500||scored.saturating_mul(320)>a||!pin(&o["actualOriginalAcceptedPcmPrefixSha256"])||o["actualSpeechAcceptanceId"]!=f["actualSpeechAcceptanceId"]||o["actualAcceptedModelArtifactSha256"]!=f["actualAcceptedModelArtifactSha256"]||o["actualNativeSessionEpoch"]!=f["actualNativeSessionEpoch"]||o["prefixMayBeRevised"]!=true||o["speechRecognitionAcquired"]!=false||o["finalSegment"]!=false||o["wordTimingEstablished"]!=false{return false;}
  let Some(candidates)=o["actualRetainedBeamAlternatives"].as_array().filter(|v|!v.is_empty()&&v.len()<=3)else{return false;};
  for a in candidates{if a["conditionalPartialText"].as_str().is_none_or(|x|x.len()>24000)||a["actualRetainedAcousticTokenSequence"].as_array().is_none_or(|x|x.len()>1024)||!a["actualRetainedBeamLogMass"].as_f64().is_some_and(|x|x.is_finite()){return false;}}
  if let Some(old)=prior{let x=old["actualRetainedBeamAlternatives"][0]["conditionalPartialText"].as_str().unwrap_or("");let y=o["actualRetainedBeamAlternatives"][0]["conditionalPartialText"].as_str().unwrap_or("");let common=x.chars().zip(y.chars()).take_while(|(a,b)|a==b).count();
   if o["actualPriorObservationSha256"]!=asterion_store::persistence::hash(old.to_string().as_bytes())||o["actualPriorLeadingCandidateCommonUnicodePrefixLength"]!=common as u64||o["actualPreviousLeadingCandidateChanged"]!=(!x.is_empty()&&x!=y){return false;}
  }
  prior=Some(o);last=n;analysis=a;
 }
 let last=prior.and_then(|x|x["actualRetainedBeamAlternatives"][0]["conditionalPartialText"].as_str()).unwrap_or("");let final_text=r["actualRecognitionCandidateText"].as_str().unwrap_or("");let common=last.chars().zip(final_text.chars()).take_while(|(a,b)|a==b).count();
 v["actualLastCandidateFinalCommonUnicodePrefixLength"]==common as u64
}

pub(super) fn interruption_valid(v:&Value,p:&Value)->bool{
 let root=v["actualPreviousReviewedVoiceSourceRoot"].as_str().and_then(|v|v.strip_prefix("reviewed-elysium-voice:")).is_some_and(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit()));
 let(Some(before),Some(current),Some(at),Some(open),Some(_frames),Some(_rate))=(v["actualPreviousHostVoiceTurnEpoch"].as_u64(),p["actualNativeVoiceTurnEpoch"].as_u64(),v["actualOwnerInterruptionElapsedMs"].as_u64(),p["actualCaptureOpenedElapsedMs"].as_u64(),v["actualPlayedFramesAtOwnerInterruption"].as_u64(),v["actualPlaybackSampleRateHz"].as_u64())else{return false;};
 let expression=v.get("actualNativeSemanticExpressionDelivery").is_none_or(|x|pin(&x["actualNativeExpressionReceiptSha256"])&&pin(&x["actualSpeakableTextSha256"])&&x["actualPlaybackFramePosition"].as_u64().is_some()&&x["actualCompletePlannedPhraseFrameCount"].as_u64().is_some_and(|v|v<=96)&&x["actualRenderedSourceByteBoundary"].as_u64().is_some_and(|v|v<=16384)&&x["heardWordsOrUnderstandingEstablished"]==false);
 root&&before>0&&before<current&&at<=open&&v["actualForegroundOwnerInterruptionTap"]==true&&v["actualPreviousReplyFullyHeardEstablished"]==false&&v["wordLevelPlaybackTimingEstablished"]==false&&expression
}

pub(super) fn turn_timing_valid(t:&Value,p:&Value)->bool{
 if t["schema"]!="asterion.control.native-acoustic-turn-timing-receipt/1"||t["actualFinalOriginalAcceptedPcmSha256"]!=p["actualPcm16LittleEndianSha256"]||t["actualFinalOriginalAcceptedPcmSourceFrames"]!=p["actualAcceptedPcmFrameCount"]||t["actualSourceSampleRateHz"]!=p["actualSampleRateHz"]||t["speechOnsetEndOrSemanticCompletionEstablished"]!=false||t["newCaptureOrExecutionAuthorized"]!=false{return false;}
 let(Some(frames),Some(rate),Some(through))=(p["actualAcceptedPcmFrameCount"].as_u64(),p["actualSampleRateHz"].as_u64(),t["actualCompleteNativeObservedSourceFrames"].as_u64())else{return false;};if through>frames||rate==0{return false;}
 let Some(onsets)=t["actualNativeAcousticActivityOnsets"].as_array().filter(|v|v.len()<=48)else{return false;};let Some(ends)=t["actualNativeAcousticActivityEndCandidates"].as_array().filter(|v|v.len()<=48)else{return false;};let Some(proposals)=t["actualRecentSourceTurnBoundaryProposals"].as_array().filter(|v|v.len()<=8)else{return false;};
 if onsets.iter().any(|r|r["actualNativeActivityStartSourceFrame"].as_u64().is_none_or(|v|v>through)||r["recognizedSpeechEstablished"]!=false){return false;}
 for r in ends{let(Some(a),Some(b))=(r["actualNativeActivityStartSourceFrame"].as_u64(),r["actualNativeLastActiveEndSourceFrame"].as_u64())else{return false;};if a>=b||b>through||r["recognizedSpeechEstablished"]!=false||r["actualNativeEndpointReason"].as_str().is_none_or(|v|!matches!(v,"silence"|"limit"|"gap"|"complete"|"truncated"|"cancelled")){return false;}}
 let mut prior=0;for r in proposals{let(Some(n),Some(c),Some(q),Some(hold),Some(end))=(r["actualOriginalAcceptedPcmSourceFrames"].as_u64(),r["actualCompleteNativeObservedSourceFrames"].as_u64(),r["actualCurrentQuietSourceFrameCount"].as_u64(),r["conditionalRequiredContinuationPauseMs"].as_u64(),r["actualNativeAcousticEndCandidateFrame"].as_u64())else{return false;};
  if r["schema"]!="asterion.control.native-source-turn-timing/1"||n<=prior||n>frames||c>n||end>c||q>c||q<rate.saturating_mul(hold)/1000||!matches!(hold,900|1400|1650)||r["actualSourceSampleRateHz"]!=rate||r["conditionalTurnBoundaryProposal"]!=true||r["acousticActivityOrQuietNotSpeechOrMeaningCompletion"]!=true||r["newCaptureOrExecutionAuthorized"]!=false||!pin(&r["actualOriginalAcceptedPcmPrefixSha256"]){return false;}prior=n;
 }
 if let Some(chosen)=p.get("actualSelectedNativeSourceTurnBoundary"){if p["actualCaptureCompletionReason"]!="native-acoustic-boundary-proposal"||!proposals.contains(chosen){return false;}}
 true
}
