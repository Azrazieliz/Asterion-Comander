//! Shared incremental turn-taking state over the existing native input
//! observer and accepted prefix decoder. No new VAD/model and no microphone
//! authority. A candidate boundary proposes transport closure only; observed
//! acoustic activity and candidate sequence stability never prove speech or
//! semantic completeness.
use super::input::{InputBatch,EndpointEvent,EndpointReason};
use serde_json::{json,Value};

#[derive(Default)]
pub(super) struct TurnTiming{
 source_rate:u64,complete_through:u64,active_start:Option<u64>,last_active_end:u64,
 quiet_start:Option<u64>,last_native_end:Option<u64>,onsets:Vec<Value>,ends:Vec<Value>,
 recent_prefix:String,prefix_changed_through:u64,prefix_revision_count:u64,prefix_stable_count:u64,
 last_proposal:Option<Value>,proposals:Vec<Value>,superseded:u64,invalid:bool,
 earlier_quiet_gaps:Vec<u64>,prior_turn_quiet_gaps:Vec<u64>,lexical_revision_key:String,conditional_semantic_observation:Option<Value>
}
impl TurnTiming{
 pub(super) fn new(rate:u32)->Self{Self{source_rate:rate as u64,..Self::default()}}
 pub(super) fn with_prior_turn_gaps(mut self,gaps:Vec<u64>)->Self{self.prior_turn_quiet_gaps=gaps;self}
 /// Retain only measured, bounded timing statistics. No prior audio, speech
 /// candidates or speaker attribution enter the next turn. Clock-invalid
 /// captures cannot modify the working pacing context.
 pub(super) fn continuation_gaps(&self)->Vec<u64>{
  if self.invalid{return vec![];}let mut out=self.prior_turn_quiet_gaps.clone();out.extend(self.earlier_quiet_gaps.iter().copied());if out.len()>48{out.drain(..out.len()-48);}out
 }
 fn lexical_key(v:&Value)->String{
  let surfaces=v["actualRetainedBeamAlternatives"].as_array().into_iter().flatten().map(|a|(a["conditionalCompletedLexicalPrefixText"].as_str().unwrap_or(""),a["actualNativeClosedSourcePhoneTokenSequenceSha256"].as_str().unwrap_or(""))).collect::<std::collections::BTreeSet<_>>();
  serde_json::to_string(&surfaces).unwrap_or_default()
 }
 pub(super) fn semantic_prefix(&mut self,source:&Value,meaning:&Value){
  let key=Self::lexical_key(source);if key!=self.lexical_revision_key||meaning["recognitionAcquired"]!=false||meaning["canonicalWrite"]!=false{return;}
  let Some(frames)=source["actualOriginalAcceptedPcmSourceFrames"].as_u64()else{return;};
  self.conditional_semantic_observation=Some(json!({"actualPrefixObservationSha256":meaning["actualOriginalNativePrefixObservationSha256"],"actualSemanticPrefixSourceFrames":frames,"actualAllConditionalAlternativeSearchesComplete":meaning["allRetainedAlternativeSearchesComplete"],"actualSharedConditionalNativeMeaningCount":meaning["conditionalMeaningsSharedByEveryAcousticAlternative"].as_array().map_or(0,Vec::len),"semanticCompletenessOfSpokenUtteranceEstablished":false}));
 }
 pub(super) fn prefix(&mut self,v:&Value){
  let lexical=Self::lexical_key(v);if lexical!=self.lexical_revision_key{self.lexical_revision_key=lexical;self.conditional_semantic_observation=None;}

  let Some(text)=v["actualRetainedBeamAlternatives"][0]["conditionalPartialText"].as_str()else{return;};if text.trim().is_empty(){return;}
  let Some(n)=v["actualOriginalAcceptedPcmSourceFrames"].as_u64()else{return;};
  if text==self.recent_prefix{self.prefix_stable_count=self.prefix_stable_count.saturating_add(1);}else{self.recent_prefix=text.into();self.prefix_changed_through=n;self.prefix_revision_count=self.prefix_revision_count.saturating_add(1);self.prefix_stable_count=0;}
 }
 pub(super) fn observe(&mut self,b:&InputBatch){
  for f in &b.frames{if !f.complete{continue;}
   if f.start_sample!=self.complete_through&&self.complete_through!=0{self.invalid=true;}
   self.complete_through=f.end_sample;
   if f.candidate_activity{if self.active_start.is_some()&&self.last_active_end>0{if let Some(start)=self.quiet_start{let gap=f.start_sample.saturating_sub(start);if gap>0{if self.earlier_quiet_gaps.len()>=48{self.earlier_quiet_gaps.remove(0);}self.earlier_quiet_gaps.push(gap);}}}if self.last_proposal.take().is_some(){self.superseded=self.superseded.saturating_add(1);}self.last_active_end=f.end_sample;self.quiet_start=None;self.last_native_end=None;}
   else if self.quiet_start.is_none(){self.quiet_start=Some(f.start_sample);}
  }
  for e in &b.events{match e{
   EndpointEvent::Started{start_sample}=>{self.active_start=Some(*start_sample);if self.onsets.len()<48{self.onsets.push(json!({"actualNativeActivityStartSourceFrame":start_sample,"recognizedSpeechEstablished":false}));}},
   EndpointEvent::Ended{start_sample,end_sample,reason}=>{if self.ends.len()<48{self.ends.push(json!({"actualNativeActivityStartSourceFrame":start_sample,"actualNativeLastActiveEndSourceFrame":end_sample,"actualNativeEndpointReason":format!("{reason:?}").to_lowercase(),"recognizedSpeechEstablished":false}));}
    if *reason==EndpointReason::Silence&&self.last_active_end==*end_sample{self.last_native_end=Some(*end_sample);}else if matches!(reason,EndpointReason::Gap|EndpointReason::Truncated|EndpointReason::Cancelled){self.invalid=true;}
   },
   EndpointEvent::Gap{..}=>{self.invalid=true;self.last_proposal=None;}
  }}
 }
 pub(super) fn observation(&mut self,source_frames:u64,prefix_sha:&str,epoch:u64)->Value{
  if self.source_rate==0||self.complete_through>source_frames{return Value::Null;}
  let quiet=self.quiet_start.map_or(0,|a|self.complete_through.saturating_sub(a));
  // Existing automatic endpoint had 900ms silence. Keep that lower
  // bound when the accepted decoder has a stable surviving prefix;
  // extend while candidate composition continues changing, rather than
  // close on the native activity observer's initial 300ms acoustic end.
  let recent_change=source_frames.saturating_sub(self.prefix_changed_through)<self.source_rate*3/4;
  let baseline_ms=if self.recent_prefix.is_empty(){1650}else if recent_change||self.prefix_stable_count<1{1400}else{900};
  // Actual interruptions inside this PCM capture give an observed pause
  // distribution. Preserve longer within-turn rhythms rather than using
  // only an invariant silence timeout. Current complete lexical meaning
  // ambiguity can extend, never independently authorize, a boundary.
  // Current pauses outweigh prior pacing. Prior acoustic statistics
  // provide only a continuation allowance, never evidence of speech.
  let mut gaps=self.prior_turn_quiet_gaps.clone();gaps.extend(self.earlier_quiet_gaps.iter().copied());gaps.extend(self.earlier_quiet_gaps.iter().copied());
  let timing=adaptive_hold(self.source_rate,baseline_ms,&gaps,self.conditional_semantic_observation.as_ref());
  let hold_ms=timing.0;let required=self.source_rate*hold_ms/1000;
  let eligible=!self.invalid&&self.active_start.is_some()&&self.last_native_end.is_some()&&quiet>=required&&self.last_native_end==Some(self.last_active_end);
  let mut current=json!({"schema":"asterion.control.native-source-turn-timing/1","actualNativeSessionEpoch":epoch,"actualOriginalAcceptedPcmPrefixSha256":prefix_sha,"actualOriginalAcceptedPcmSourceFrames":source_frames,"actualCompleteNativeObservedSourceFrames":self.complete_through,"actualSourceSampleRateHz":self.source_rate,"actualNativeAcousticActivityStartFrame":self.active_start,"actualNativeLastActiveEndSourceFrame":self.last_active_end,"actualNativeAcousticEndCandidateFrame":self.last_native_end,"actualCurrentQuietSourceFrameCount":quiet,"conditionalRequiredContinuationPauseMs":hold_ms,"actualAdaptiveContinuationTiming":json!({"baselinePauseMs":baseline_ms,"actualEarlierWithinCaptureQuietGapFrames":self.earlier_quiet_gaps,"actualSameSessionPriorAcceptedTurnQuietGapFrames":self.prior_turn_quiet_gaps,"actualMeasuredQuietGapAllowanceMs":timing.1,"actualCurrentConditionalSemanticObservation":self.conditional_semantic_observation,"acousticPauseNotRecognizedSpeechOrOwnerIntent":true}),"actualObservedPrefixRevisionCount":self.prefix_revision_count,"actualConsecutiveUnchangedPrefixObservations":self.prefix_stable_count,"conditionalTurnBoundaryProposal":eligible,"acousticActivityOrQuietNotSpeechOrMeaningCompletion":true,"newCaptureOrExecutionAuthorized":false});
  if eligible{
   let record=self.last_proposal.as_ref().and_then(|v|v["actualOriginalAcceptedPcmSourceFrames"].as_u64()).is_none_or(|a|source_frames.saturating_sub(a)>=self.source_rate/20);
   if record{self.last_proposal=Some(current.clone());if self.proposals.len()>=8{self.proposals.remove(0);}self.proposals.push(current.clone());}else{current["conditionalTurnBoundaryProposal"]=json!(false);}
  }
  current
 }
 pub(super) fn final_receipt(&self,frames:u64,sha:&str)->Value{
  json!({"schema":"asterion.control.native-acoustic-turn-timing-receipt/1","actualFinalOriginalAcceptedPcmSha256":sha,"actualFinalOriginalAcceptedPcmSourceFrames":frames,"actualSourceSampleRateHz":self.source_rate,"actualCompleteNativeObservedSourceFrames":self.complete_through,"actualNativeAcousticActivityOnsets":self.onsets,"actualNativeAcousticActivityEndCandidates":self.ends,"actualRecentSourceTurnBoundaryProposals":self.proposals,"actualBoundaryCandidatesSupersededByLaterActivity":self.superseded,"actualSourceClockDiscontinuity":self.invalid,"speechOnsetEndOrSemanticCompletionEstablished":false,"newCaptureOrExecutionAuthorized":false})
 }
}

/// Reproducible source-derived hold from exact prior quiet frame extents.
/// The 900ms floor preserves the existing minimum; 2600ms bounds only this
/// automatic endpoint allowance, not the owner's usable utterance duration.
pub(crate) fn adaptive_hold(rate:u64,base:u64,gaps:&[u64],semantic:Option<&Value>)->(u64,u64){
 if rate==0{return (base,0);}
 let mut ordered=gaps.iter().map(|n|n.saturating_mul(1000).div_ceil(rate)).collect::<Vec<_>>();ordered.sort_unstable();
 let allowance=if ordered.is_empty(){0}else{let hi=ordered[(ordered.len()-1)*9/10];let median=ordered[(ordered.len()-1)/2];hi.saturating_add(180.max(hi.saturating_sub(median)/2)).min(2600)};
 let uncertainty=semantic.is_some_and(|v|v["actualAllConditionalAlternativeSearchesComplete"]!=true||v["actualSharedConditionalNativeMeaningCount"]!=1);
 (base.max(allowance).max(if uncertainty{1650}else{0}),allowance)
}
