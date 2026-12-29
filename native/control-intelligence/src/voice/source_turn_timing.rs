//! Shared incremental turn-taking state over the existing native input
//! observer and accepted prefix decoder. No new VAD/model and no microphone
//! authority. A candidate boundary proposes transport closure only; observed
//! acoustic activity and candidate sequence stability never prove speech or
//! semantic completeness.
use super::input::{InputBatch,EndpointEvent,EndpointReason};
use serde_json::{json,Value};
use super::scorer;
use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct TurnTiming{
 source_rate:u64,complete_through:u64,active_start:Option<u64>,last_active_end:u64,
 quiet_start:Option<u64>,last_native_end:Option<u64>,onsets:Vec<Value>,ends:Vec<Value>,
 prefix_changed_through:u64,prefix_revision_count:u64,prefix_stable_count:u64,
 last_proposal:Option<Value>,proposals:Vec<Value>,superseded:u64,invalid:bool,
 earlier_quiet_gaps:Vec<u64>,prior_turn_quiet_gaps:Vec<u64>,lexical_revision_key:String,conditional_semantic_observation:Option<Value>,
 latest_lexical_boundary:Option<Value>,prefix_change_intervals:Vec<u64>
}
impl TurnTiming{
 pub(super) fn new(rate:u32)->Self{Self{source_rate:rate as u64,..Self::default()}}
 pub(super) fn with_prior_turn_gaps(mut self,gaps:Vec<u64>)->Self{self.prior_turn_quiet_gaps=gaps;self}
 /// Retain only measured, bounded timing statistics. No prior audio, speech
 /// candidates or speaker attribution enter the next turn. Clock-invalid
 /// captures cannot modify the working pacing context.
 pub(super) fn continuation_gaps(&self)->Vec<u64>{
  if self.invalid{return vec![];}let mut out=self.prior_turn_quiet_gaps.clone();
  // A genuinely accepted fluent turn supplies evidence that stale
  // continuation pauses need not dominate every subsequent conversation
  // forever. Age only the oldest prior observations after actual extended
  // lexical progression, not after a short phrase or unaccepted input.
  if self.earlier_quiet_gaps.is_empty()&&self.prefix_change_intervals.len()>=2&&self.complete_through>=self.source_rate&&self.prefix_stable_count>0&&self.latest_lexical_boundary.as_ref().is_some_and(|v|v["actualOpenOrUnresolvedLexicalTailCount"]==0){
   let age=out.len().div_ceil(4);if age>0{out.drain(..age);}
  }
  out.extend(self.earlier_quiet_gaps.iter().copied());if out.len()>48{out.drain(..out.len()-48);}out
 }
 fn lexical_key(v:&Value)->String{lexical_key(v)}
 pub(super) fn semantic_prefix(&mut self,source:&Value,meaning:&Value){
  let key=Self::lexical_key(source);if key!=self.lexical_revision_key||meaning["recognitionAcquired"]!=false||meaning["canonicalWrite"]!=false{return;}
  let Some(frames)=source["actualOriginalAcceptedPcmSourceFrames"].as_u64()else{return;};
  let Some(beam_count)=source["actualRetainedBeamAlternatives"].as_array().filter(|v|!v.is_empty()&&v.len()<=3).map(|v|v.len()as u64)else{return;};let lexical_scope=scorer::sha256(key.as_bytes());
  // Every exact closed lexical path must have a single independently
  // replayed native reading. One intersection among other unsolved
  // alternatives is not a reliable turn boundary. No owner intent,
  // speech completeness or dispatch follows from this observation.
  let shared=meaning["conditionalMeaningsSharedByEveryAcousticAlternative"].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut represented=BTreeSet::new();let mut uncertain=0u64;let mut unique=true;let mut context_unique=true;let mut context_signatures=BTreeSet::new();
  let rows=meaning["actualNativeConditionalReadings"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  for row in rows{
   let readings=row["exactNativeMeaningCandidates"].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut ids=BTreeSet::new();
   for proof in readings{if proof["nativeExactSurfaceReplay"]!=true{unique=false;continue;}let m=&proof["nativeMeaning"];if let Some(id)=proof["meaningSha256"].as_str(){ids.insert(id.to_owned());}else{unique=false;}
    let unresolved=m.get("unresolvedReferences").is_some_and(|v|!v.is_null()&&v.as_array().is_none_or(|a|!a.is_empty())&&v.as_object().is_none_or(|a|!a.is_empty()));
    if !m["act"].is_string()||unresolved||m["actualCompleteCurrentSourceFragmentAndInheritedMeaningQualified"]==false||m["actualOriginalSourceScopeUnresolved"]==true{uncertain+=1;}
   }
   unique&=row["completeNativeSearch"]==true&&ids.len()==1&&!readings.is_empty();represented.extend(row["actualOriginalBeamAlternativeIndices"].as_array().into_iter().flatten().filter_map(Value::as_u64));
   let contextual=&row["actualConditionalContextualNativeReading"];let signatures=contextual["signatures"].as_array().map(Vec::as_slice).unwrap_or(&[]);
   context_unique&=contextual["complete"]==true&&contextual["actualContextRoleMeaningComplete"]==true&&contextual["actualContextComparisonDeferred"]==false&&signatures.len()==1&&contextual["actualCurrentContextRoots"].as_u64().unwrap_or(0)>0;
   if let [v]=signatures{context_signatures.insert(scorer::sha256(v.to_string().as_bytes()));}
  }
  let coverage=represented.len()as u64==beam_count&&represented.iter().all(|i|*i<beam_count);
  let lattice=&meaning["actualNativeSourcePhoneticLexicalLattice"];let lexical_complete=meaning["actualDeferredConditionalLexicalAlternatives"].as_array().is_some_and(Vec::is_empty)&&(lattice.is_null()||lattice["completeSourceSearch"]==true);
  self.conditional_semantic_observation=Some(json!({"actualPrefixObservationSha256":meaning["actualOriginalNativePrefixObservationSha256"],"actualSemanticPrefixSourceFrames":frames,"actualSemanticLexicalScopeSha256":lexical_scope,"actualAllConditionalAlternativeSearchesComplete":meaning["allRetainedAlternativeSearchesComplete"],"actualSharedConditionalNativeMeaningCount":shared.len(),"actualEveryClosedLexicalAlternativeHasUniqueNativeReading":!rows.is_empty()&&unique&&coverage&&shared.len()==1,"actualUnresolvedNativeSourceMeaningCount":uncertain,"actualEveryClosedLexicalAlternativeHasUniqueContextRoleReading":lexical_complete&&!rows.is_empty()&&context_unique&&coverage&&context_signatures.len()==1,"semanticCompletenessOfSpokenUtteranceEstablished":false}));
 }
 pub(super) fn prefix(&mut self,v:&Value){
  let lexical=Self::lexical_key(v);if lexical!=self.lexical_revision_key{self.lexical_revision_key=lexical;self.conditional_semantic_observation=None;}
  let Some(boundary)=lexical_boundary_evidence(v)else{return;};let Some(n)=boundary["actualSourceFrames"].as_u64()else{return;};let Some(shape)=boundary["actualAllBeamShapeSha256"].as_str()else{return;};
  if self.latest_lexical_boundary.as_ref().and_then(|b|b["actualAllBeamShapeSha256"].as_str())==Some(shape){self.prefix_stable_count=self.prefix_stable_count.saturating_add(1);}
  else{
   if self.prefix_changed_through>0&&n>self.prefix_changed_through{self.prefix_change_intervals.push(n-self.prefix_changed_through);if self.prefix_change_intervals.len()>48{self.prefix_change_intervals.remove(0);}}
   self.prefix_changed_through=n;self.prefix_revision_count=self.prefix_revision_count.saturating_add(1);self.prefix_stable_count=0;
  }
  self.latest_lexical_boundary=Some(boundary);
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
  // The actual all-beam closed-lexical frontier and native conditional
  // meaning constrain the measured pause distribution. Early or still
  // evolving prefixes preserve the previous conservative transport hold.
  let baseline_ms=base_hold(source_frames,self.source_rate,self.prefix_changed_through,self.prefix_stable_count,self.latest_lexical_boundary.as_ref());
  let timing=adaptive_hold_v2(self.source_rate,source_frames,baseline_ms,self.prefix_changed_through,self.prefix_stable_count,&self.earlier_quiet_gaps,&self.prior_turn_quiet_gaps,&self.prefix_change_intervals,self.latest_lexical_boundary.as_ref(),self.conditional_semantic_observation.as_ref());
  let hold_ms=timing.0;let required=self.source_rate*hold_ms/1000;
  let eligible=!self.invalid&&self.active_start.is_some()&&self.last_native_end.is_some()&&quiet>=required&&self.last_native_end==Some(self.last_active_end);
  let mut current=json!({"schema":"asterion.control.native-source-turn-timing/1","actualNativeSessionEpoch":epoch,"actualOriginalAcceptedPcmPrefixSha256":prefix_sha,"actualOriginalAcceptedPcmSourceFrames":source_frames,"actualCompleteNativeObservedSourceFrames":self.complete_through,"actualSourceSampleRateHz":self.source_rate,"actualNativeAcousticActivityStartFrame":self.active_start,"actualNativeLastActiveEndSourceFrame":self.last_active_end,"actualNativeAcousticEndCandidateFrame":self.last_native_end,"actualCurrentQuietSourceFrameCount":quiet,"conditionalRequiredContinuationPauseMs":hold_ms,"actualAdaptiveContinuationTiming":json!({"schema":"asterion.control.native-source-turn-timing-policy/2","baselinePauseMs":baseline_ms,"actualEarlierWithinCaptureQuietGapFrames":self.earlier_quiet_gaps,"actualSameSessionPriorAcceptedTurnQuietGapFrames":self.prior_turn_quiet_gaps,"actualMeasuredOriginalPrefixChangeIntervals":self.prefix_change_intervals,"actualLastObservedAllBeamShapeChangeSourceFrame":self.prefix_changed_through,"actualCurrentClosedLexicalBoundaryEvidence":self.latest_lexical_boundary,"actualMeasuredQuietGapAllowanceMs":timing.1,"actualCurrentConditionalSemanticObservation":self.conditional_semantic_observation,"actualSourceTurnPolicyDecision":timing.2,"acousticPauseNotRecognizedSpeechOrOwnerIntent":true}),"actualObservedPrefixRevisionCount":self.prefix_revision_count,"actualConsecutiveUnchangedPrefixObservations":self.prefix_stable_count,"conditionalTurnBoundaryProposal":eligible,"acousticActivityOrQuietNotSpeechOrMeaningCompletion":true,"newCaptureOrExecutionAuthorized":false});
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

fn lexical_key(v:&Value)->String{
 let surfaces=v["actualRetainedBeamAlternatives"].as_array().into_iter().flatten().map(|a|(a["conditionalCompletedLexicalPrefixText"].as_str().unwrap_or(""),a["actualNativeClosedSourcePhoneTokenSequenceSha256"].as_str().unwrap_or(""))).collect::<BTreeSet<_>>();
 serde_json::to_string(&surfaces).unwrap_or_default()
}
/// Compact replayable all-beam boundary evidence. Closed semantic source
/// prefixes and still-open acoustic tails have different identities. No
/// candidate text or token sequence is retained in the timing receipt.
pub(crate) fn lexical_boundary_evidence(v:&Value)->Option<Value>{
 let rows=v["actualRetainedBeamAlternatives"].as_array().filter(|v|!v.is_empty()&&v.len()<=3)?;let n=v["actualOriginalAcceptedPcmSourceFrames"].as_u64().filter(|n|*n>0)?;let mut open=0usize;let mut closed_count=0usize;let mut shape=BTreeSet::new();
 for a in rows{
  let raw=a["conditionalPartialText"].as_str()?;let closed=a["conditionalCompletedLexicalPrefixText"].as_str()?;let tokens=a["actualRetainedAcousticTokenSequence"].as_array()?;let through=a["actualCompletedLexicalPrefixTokenCount"].as_u64()?;
  if through>tokens.len()as u64||!raw.starts_with(closed)||a["unfinishedAcousticLexicalTailNotSemanticInput"]!=true{return None;}
  let tail=raw.get(closed.len()..)?.trim();if !closed.trim().is_empty(){closed_count+=1;}if closed.trim().is_empty()||!tail.is_empty()||tokens.len()as u64>through.saturating_add(1){open+=1;}
  shape.insert((scorer::sha256(raw.as_bytes()),scorer::sha256(closed.as_bytes()),scorer::sha256(a["actualRetainedAcousticTokenSequence"].to_string().as_bytes()),through));
 }
 Some(json!({"schema":"asterion.control.native-acoustic-lexical-boundary-evidence/1","actualOriginalPrefixObservationSha256":scorer::sha256(v.to_string().as_bytes()),"actualSourceFrames":n,"actualClosedLexicalScopeSha256":scorer::sha256(lexical_key(v).as_bytes()),"actualAllBeamShapeSha256":scorer::sha256(serde_json::to_string(&shape).ok()?.as_bytes()),"actualRetainedBeamAlternativeCount":rows.len(),"actualNonemptyClosedLexicalAlternativeCount":closed_count,"actualOpenOrUnresolvedLexicalTailCount":open,"closedLexicalPathsNotVerifiedSpokenTurnCompleteness":true}))
}
pub(crate) fn base_hold(frames:u64,rate:u64,last_change:u64,stable:u64,lexical:Option<&Value>)->u64{
 let present=lexical.is_some_and(|l|l["actualNonemptyClosedLexicalAlternativeCount"].as_u64().unwrap_or(0)>0);let recent=frames.saturating_sub(last_change)<rate.saturating_mul(3)/4;
 if !present{1650}else if recent||stable<1{1400}else{900}
}
fn observed_ms(rate:u64,frames:&[u64])->Vec<u64>{let mut a=frames.iter().map(|n|n.saturating_mul(1000).div_ceil(rate.max(1))).collect::<Vec<_>>();a.sort_unstable();a}
/// The exact same policy is replayed by the production source consumer.
/// Its floor is driven by actual lexical revision cadence only when all
/// retained acoustic alternatives have a closed and unique native reading.
/// Longer measured intra-turn silences still dominate that floor. The
/// allowance is bounded by the existing admitted PCM extent/schema, not a
/// permanent linguistic or reasoning limit.
pub(crate) fn adaptive_hold_v2(rate:u64,frames:u64,base:u64,last_change:u64,stable:u64,current:&[u64],prior:&[u64],cadence:&[u64],lexical:Option<&Value>,semantic:Option<&Value>)->(u64,u64,Value){
 let observed=observed_ms(rate,cadence);let cadence_ms=observed.get(observed.len().saturating_sub(1)/2).copied().unwrap_or(250);
 let fresh=lexical.is_some_and(|l|l["actualSourceFrames"].as_u64().is_some_and(|n|n<=frames&&frames-n<=rate.max(1)/2));
 let closed=lexical.is_some_and(|l|l["actualRetainedBeamAlternativeCount"].as_u64().is_some_and(|n|n>0&&l["actualNonemptyClosedLexicalAlternativeCount"]==n&&l["actualOpenOrUnresolvedLexicalTailCount"]==0));
 let context_closed=semantic.zip(lexical).is_some_and(|(m,l)|m["actualSemanticLexicalScopeSha256"]==l["actualClosedLexicalScopeSha256"]&&m["actualEveryClosedLexicalAlternativeHasUniqueContextRoleReading"]==true);
 let semantic_closed=context_closed||semantic.zip(lexical).is_some_and(|(m,l)|m["actualSemanticLexicalScopeSha256"]==l["actualClosedLexicalScopeSha256"]&&m["actualAllConditionalAlternativeSearchesComplete"]==true&&m["actualSharedConditionalNativeMeaningCount"]==1&&m["actualEveryClosedLexicalAlternativeHasUniqueNativeReading"]==true&&m["actualUnresolvedNativeSourceMeaningCount"]==0);
 let stable_through=stable>0&&frames.saturating_sub(last_change)>=rate.saturating_mul(cadence_ms)/1000;let strong=rate>0&&stable_through&&fresh&&closed&&semantic_closed;
 let unresolved=lexical.is_some_and(|l|l["actualOpenOrUnresolvedLexicalTailCount"].as_u64().unwrap_or(1)>0)||!context_closed&&semantic.is_some_and(|m|m["actualAllConditionalAlternativeSearchesComplete"]!=true||m["actualEveryClosedLexicalAlternativeHasUniqueNativeReading"]!=true||m["actualUnresolvedNativeSourceMeaningCount"].as_u64().unwrap_or(1)>0);
 // A fast boundary is a variable latency target, not semantic completion:
 // base it on the measured native revision cadence and preserve a floor
 // above the actual acoustic endpoint observer's basic silence event.
 let floor=if strong{cadence_ms.saturating_mul(2).clamp(400,900)}else if unresolved{base.max(1650)}else{base};
 let mut gaps=prior.to_vec();gaps.extend(current.iter().copied());gaps.extend(current.iter().copied());let ordered=observed_ms(rate,&gaps);
 let quantile=if strong{8}else{9};let allowance=if ordered.is_empty(){0}else{let hi=ordered[(ordered.len()-1)*quantile/10];let median=ordered[(ordered.len()-1)/2];hi.saturating_add((cadence_ms/2).max(1)).saturating_add(hi.saturating_sub(median)/2).min(30_000)};
 (floor.max(allowance),allowance,json!({"actualMeasuredNativePrefixCadenceMs":cadence_ms,"actualFreshClosedLexicalFrontier":fresh&&closed,"actualAllBeamCadenceStableThrough":stable_through,"actualEveryExactNativeReadingBoundaryEvidence":semantic_closed,"actualExactSharedContextRoleBoundaryEvidence":context_closed,"actualConditionalStrongBoundaryEvidence":strong,"actualObservedContinuationUncertainty":unresolved,"actualWeightedContinuationQuantileTenths":quantile,"actualCurrentAcousticTimingFloorMs":floor,"actualPolicyBoundaryNotVerifiedSpeechCompletion":true}))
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
