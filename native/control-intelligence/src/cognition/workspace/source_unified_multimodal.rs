//! Native multimodal observation ingress into the canonical perceptual scene.
//! Actual foreground accepted PCM evidence, reviewed screen samples, and
//! existing source-clock bridges use one work graph. The shared lease clock
//! is a coordinate identity, never an audio file hash or word timestamp.
use super::*;

fn lease(v:&Value,generation_key:&str)->Option<String>{
 let root=v["reviewedFrozenOriginalRasterRoot"].as_str()?;let gen=v[generation_key].as_u64()?;
 let frozen=v["actualFrozenPreviewElapsedMs"].as_u64()?;let width=v["actualNativeWidth"].as_u64()?;let height=v["actualNativeHeight"].as_u64()?;
 if root.is_empty()||width==0||height==0{return None;}
 Some(fingerprint(&("actual-reviewed-source-lease-elapsed-clock/1",root,gen,frozen,width,height)))
}
fn ms_us(v:u64)->Option<i64>{i64::try_from(v.checked_mul(1000)?).ok()}
fn interval_ms(a:u64,b:u64)->Option<Interval>{let a=ms_us(a)?;let b=ms_us(b)?;(a<b).then_some(Interval{start:a,end:b,guard:0})}
fn valid(f:&Fact,root:&str,s:&Interaction)->bool{!f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root&&f.atom.arguments.len()==2&&f.atom.arguments[0]==root}
fn clock_scope(clock:&str)->Scope{Scope::Clock{clock:clock.into(),units:"same-lease-elapsed-us".into()}}
fn make(scene:&mut Scene,root:&str,node:&str,scope:Scope,kind:&str,interval:Option<Interval>,refs:Vec<SourceRef>,attributes:Value,cues:Vec<Cue>)->Option<String>{
 scene.observe(Occurrence{id:String::new(),source_root:root.into(),source_node:node.into(),scope,observation_kind:kind.into(),source_facts:refs,normalized_bounds:None,source_interval:interval,source_attributes:vec![attributes],source_cues:cues});
 scene.by_node.get(node).and_then(|v|v.last()).cloned()
}
/// The same measured signal observer for accepted-language and independent
/// no-transcript foreground sources. Descriptor provenance is checked by
/// the exact evidence admission before this projection.
fn admit_acoustic_structure(scene:&mut Scene,root:&str,pin:&str,rate:u64,frames:u64,pcm_clock:&str,envelope_id:&str,structure:&Value,factid:&str,rr:&[SourceRef],work:&mut u64,deferred:&mut usize,source_bytes:&mut u64,source_memory:u64,c:&AtomicBool)->Result<(),String>{
       let mut partition_work=*work/3;*work=work.saturating_sub(partition_work);
       let mut trajectory=Vec::<(String,Value)>::new();
       let mut prior_span:Option<(String,Value)>=None;
       let receipt_pin=fingerprint(structure);
       for row in structure["actualOriginalAcousticStructureSpans"].as_array().into_iter().flatten(){
        stop(c)?;if *work==0{*deferred+=1;prior_span=None;continue;}*work-=1;
        let (Some(a),Some(b))=(row["actualFirstOriginalAcceptedPcmFrame"].as_u64().and_then(|v|i64::try_from(v).ok()),row["actualEndExclusiveOriginalAcceptedPcmFrame"].as_u64().and_then(|v|i64::try_from(v).ok()))else{continue;};
        let attrs=json!({"actualOriginalPcmSha256":pin,"actualSourceTemporalCoordinateDigest":pcm_clock,"actualSampleRateHz":rate,"actualAcceptedPcmFrameCount":frames,"actualOriginalAcousticStructureReceiptSha256":receipt_pin,"actualOriginalAcousticStructureFactId":factid,"actualOriginalFrequencyBandEdgesHz":structure["actualOriginalFrequencyBandEdgesHz"],"actualOriginalAcousticStructureSpan":row,"actualOriginalNativeSignalDescriptorNotPhysicalSoundEventOrSpeakerIdentity":true});
        let size=crate::cognition::engineering::resident_bytes(&attrs)?.saturating_mul(2);if source_bytes.saturating_add(size)>source_memory{*deferred+=1;prior_span=None;continue;}*source_bytes+=size;
        if let Some(id)=make(scene,root,&format!("{root}:native-original-acoustic-structure-span:{a}:{b}"),Scope::Clock{clock:pcm_clock.to_owned(),units:"accepted-pcm-frame".into()},"reviewed-native-pcm-acoustic-structure-span",Some(Interval{start:a,end:b,guard:0}),rr.to_vec(),attrs,vec![]){
         scene.relation(envelope_id,&id,RelationKind::SourcePart,"original accepted PCM spectral and temporal signal descriptor, no speech or environmental identity",Status::Conditional,rr.to_vec(),vec![]);
         if let Some((prior,prior_row))=prior_span.as_ref(){if prior_row["actualEndExclusiveOriginalAcceptedPcmFrame"].as_i64()==Some(a){
          let (Some(x),Some(y))=(prior_row["actualTotalSpectralPowerSumNanounits"].as_u64(),row["actualTotalSpectralPowerSumNanounits"].as_u64())else{continue;};
          if x>0&&y>0{
           let p=prior_row["actualPerBandSpectralPowerSumNanounits"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<Vec<_>>();let q=row["actualPerBandSpectralPowerSumNanounits"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<Vec<_>>();
           if p.len()==q.len()&&!p.is_empty(){
            let denominator=x as u128*y as u128;let numerator=p.iter().zip(&q).map(|(a,b)|(*a as u128*y as u128).abs_diff(*b as u128*x as u128)).sum::<u128>();
            let difference=(numerator*1_000_000/denominator)as u64;
            if let Some(link)=scene.relation(prior,&id,RelationKind::Other,"successive original acoustic signal spectral distribution difference, independently distinct sound identity unresolved",Status::Conditional,rr.to_vec(),vec![]){if let Some(rel)=scene.relations.get_mut(&link){rel.source_attributes.push(json!({"actualOriginalAcousticStructureReceiptSha256":receipt_pin,"actualOriginalAcousticStructureSpanPair":[prior_row,row],"actualSourceSpectralDistributionDifferenceExactNumerator":numerator.to_string(),"actualSourceSpectralDistributionDifferenceExactDenominator":denominator.to_string(),"actualSourceSpectralDistributionL1DistancePpmRoundedDown":difference,"actualPhysicalSoundCauseOrSpeakerIdentityEstablished":false}));}}
           }
          }
         }}
         trajectory.push((id.clone(),row.clone()));prior_span=Some((id,row.clone()));
        }
       }
       admit_acoustic_regimes(scene,root,pin,rate,frames,pcm_clock,envelope_id,structure,factid,rr,&trajectory,&mut partition_work,deferred,source_bytes,source_memory,c)?;
       *work=work.saturating_add(partition_work);
 Ok(())
}
/// Native acoustic trajectories reuse the generic multivariate source
/// partition. Scale source bands from their actual Hz coordinates; silence
/// has no spectral-shape distribution, and gaps split independent runs.
fn admit_acoustic_regimes(scene:&mut Scene,root:&str,pin:&str,rate:u64,frames:u64,clock:&str,envelope:&str,structure:&Value,factid:&str,refs:&[SourceRef],rows:&[(String,Value)],work:&mut u64,deferred:&mut usize,source_bytes:&mut u64,source_memory:u64,c:&AtomicBool)->Result<(),String>{
 use super::super::source_signal_episode::{self as signal,Sample,Segment};
 if rows.is_empty(){return Ok(());}
 let band_edges=&structure["actualOriginalFrequencyBandEdgesHz"];let band_count=band_edges.as_array().map_or(0,|v|v.len().saturating_sub(1));let fft=structure["actualSpectralFftSize"].as_u64().unwrap_or(0);
 if band_count==0||fft==0{return Ok(());}
 let receipt_pin=fingerprint(structure);let mut runs=Vec::<(Vec<Sample>,Vec<&(String,Value)>,f64)>::new();
 for row in rows{
  stop(c)?;if *work==0{*deferred+=1;break;}*work-=1;
  let v=&row.1;let(Some(start),Some(end),Some(n),Some(total),Some(rms))=(v["actualFirstOriginalAcceptedPcmFrame"].as_i64(),v["actualEndExclusiveOriginalAcceptedPcmFrame"].as_i64(),v["actualCompleteAnalysisWindowCount"].as_u64(),v["actualTotalSpectralPowerSumNanounits"].as_u64(),v["actualDcRemovedMeanSquareSumNanounits"].as_u64())else{continue;};
  let powers=v["actualPerBandSpectralPowerSumNanounits"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<Vec<_>>();if n==0||start>=end||powers.len()!=band_count||powers.iter().sum::<u64>()!=total{continue;}
  // Use normalized Hellinger shape weighted by actual log spectral mass.
  // An absent spectral distribution contributes zero shape confidence,
  // not a fabricated uniform or identifiable silent source class.
  let scale=(1.+total as f64/n as f64).ln()/(1.+4e9_f64).ln();
  let mut coordinates=powers.iter().map(|p|if total==0{0.}else{(*p as f64/total as f64).sqrt()*scale}).collect::<Vec<_>>();
  coordinates.push((1.+rms as f64/n as f64).ln()/(1.+1e9_f64).ln());
  // Quantization residual floor derived from the exact per-bin
  // nanounit rounding precision and actual number of FFT windows.
  let error=0.5*(fft/2+1)as f64*n as f64;let uncertainty=(error/(total as f64+error)).min(1.)*scale;let quantum=(uncertainty.powi(2)+((0.5_f64/n as f64).ln_1p()/(1.+1e9_f64).ln()).powi(2)).max(f64::EPSILON);
  if runs.last().is_none_or(|(samples,_,_)|samples.last().is_none_or(|p|p.end!=start)){runs.push((vec![],vec![],0.));}
  let (samples,source,noise)=runs.last_mut().unwrap();samples.push(Sample{start,end,weight:n as f64,coordinates});source.push(row);*noise+=quantum;
 }
 let mut episodes=Vec::<(String,Segment,f64,f64)>::new();
 for(samples,original,noise)in runs{
  stop(c)?;if samples.is_empty(){continue;}
  let quantum=noise/samples.len()as f64;let Some(result)=signal::segment(&samples,quantum,work,c)?else{*deferred+=samples.len();continue;};
  *deferred+=samples.len().saturating_sub(result.processed);let receipt=result.receipt(samples.len());
  for segment in result.segments{
   stop(c)?;if *work==0{*deferred+=1;continue;}*work-=1;
   let source=&original[segment.first..segment.end];let first=samples[segment.first].start;let last=samples[segment.end-1].end;let mut powers=vec![0u64;band_count];let(mut moment,mut rms,mut n,mut low,mut high)=(0u128,0u64,0u64,u64::MAX,0u64);
   for (_,v)in source.iter().copied(){for(i,p)in v["actualPerBandSpectralPowerSumNanounits"].as_array().into_iter().flatten().filter_map(Value::as_u64).enumerate(){powers[i]+=p;}moment+=v["actualSpectralPowerFrequencyMomentNanoMilliHz"].as_u64().unwrap_or(0)as u128;rms+=v["actualDcRemovedMeanSquareSumNanounits"].as_u64().unwrap_or(0);n+=v["actualCompleteAnalysisWindowCount"].as_u64().unwrap_or(0);low=low.min(v["actualDcRemovedMeanSquareRangeNanounits"][0].as_u64().unwrap_or(0));high=high.max(v["actualDcRemovedMeanSquareRangeNanounits"][1].as_u64().unwrap_or(0));}
   let total=powers.iter().sum::<u64>();let attrs=json!({"actualOriginalPcmSha256":pin,"actualSourceTemporalCoordinateDigest":clock,"actualSampleRateHz":rate,"actualAcceptedPcmFrameCount":frames,"actualOriginalAcousticStructureReceiptSha256":receipt_pin,"actualOriginalAcousticStructureFactId":factid,"actualOriginalFrequencyBandEdgesHz":band_edges,"actualOriginalAcousticStructureSpan":{"actualFirstOriginalAcceptedPcmFrame":first,"actualEndExclusiveOriginalAcceptedPcmFrame":last,"actualCompleteAnalysisWindowCount":n,"actualPerBandSpectralPowerSumNanounits":powers,"actualTotalSpectralPowerSumNanounits":total,"actualSpectralPowerFrequencyMomentNanoMilliHz":u64::try_from(moment).ok(),"actualExactSpectralPowerFrequencyMomentNanoMilliHz":moment.to_string(),"actualSpectralCentroidMilliHz":(total>0).then(||(moment/total as u128)as u64),"actualDcRemovedMeanSquareSumNanounits":rms,"actualDcRemovedMeanSquareRangeNanounits":[low,high]},"actualOriginalNativeSignalDescriptorNotPhysicalSoundEventOrSpeakerIdentity":true,"actualOriginalNativeSignalRegimePartition":receipt,"actualOriginalSignalRegimeMemberOccurrenceIds":source.iter().map(|r|&r.0).collect::<Vec<_>>(),"actualOriginalSignalRegimeFirstAndEndSampleIndices":[segment.first,segment.end],"actualOriginalSignalRegimeWeightedCoordinateMean":segment.mean,"actualOriginalSignalRegimeWeightedResidual":segment.residual,"actualOriginalSignalRegimeCompetingBoundaryMargin":segment.boundary_margin,"actualSignalCoordinateEmbedding":"actual log spectral mass times square-root normalized frequency-band energy, plus log time-domain mean-square; zero mass does not have a known spectral shape","actualSelectedSignalRegimeNotPhysicalSoundEvent":true});
   let size=crate::cognition::engineering::resident_bytes(&attrs)?.saturating_mul(2);if source_bytes.saturating_add(size)>source_memory{*deferred+=1;continue;}*source_bytes+=size;
   if let Some(id)=make(scene,root,&format!("{root}:native-source-signal-regime:{first}:{last}"),Scope::Clock{clock:clock.into(),units:"accepted-pcm-frame".into()},"conditional-native-acoustic-regime-episode",Some(Interval{start:first,end:last,guard:0}),refs.to_vec(),attrs,vec![]){
    scene.relation(envelope,&id,RelationKind::SourcePart,"conditional stationary signal regime from actual contiguous accepted PCM descriptor trajectory",Status::Conditional,refs.to_vec(),vec![]);
    for (member,_)in source.iter().copied(){if *work==0{*deferred+=1;continue;}*work-=1;scene.relation(&id,member,RelationKind::SourcePart,"actual original source-signal analysis group used by native regime partition",Status::Conditional,refs.to_vec(),vec![]);}
    episodes.push((id,segment,result.empirical_adjacent_merge_noise,result.quantum));
   }
  }
 }
 for(i,(a,first,noise,q))in episodes.iter().enumerate(){for (b,second,other,oq)in episodes.iter().skip(i+1){stop(c)?;if *work==0{*deferred+=1;break;}*work-=1;
  let Some(proof)=signal::recurrence(first,second,noise.max(*other),q.max(*oq))else{continue;};let matching=proof["actualCompatibleSignalRegimeRecurrenceCandidate"]==true;
  if let Some(link)=scene.relation(a,b,RelationKind::Other,if matching{"conditional recurrence of comparable measured acoustic signal regimes"}else{"different measured acoustic signal regimes under original coordinate comparison"},Status::Conditional,refs.to_vec(),vec![]){if let Some(row)=scene.relations.get_mut(&link){row.source_attributes.push(proof);}}
 }}
 Ok(())
}
struct Voice{root:String,clock:String,dialogue_clock:String,pcm:String,envelope:String,refs:Vec<SourceRef>}
pub(super) fn admit(scene:&mut Scene,s:&Interaction,goal:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let facts=Facts::new(s);let mut work=grant["work"].as_u64().unwrap_or(10000)/4;let association_reserve=work/2;work=work.saturating_sub(association_reserve);let mut deferred=0usize;let mut source_bytes=0u64;let source_memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;let av=&goal["actualSameLeaseVoiceAndVisualSourceContext"];let timeline=&av["actualSameLeaseAudioVisualEnergyEventTimeline"];
 let mut voices=Vec::<Voice>::new();let mut explicit_interruptions=Vec::<(String,String,Value,Vec<SourceRef>)>::new();let mut visual_clocks=BTreeMap::<String,String>::new();let mut events=BTreeMap::<(String,u64,u64),String>::new();let mut cross=Vec::new();
 let mut sources=s.evidence.original_perceptual_facts().collect::<Vec<_>>();let mut selected=av["actualSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();let requested=&goal["actualOriginalAcousticReadSourceSelections"];let mut requested_audio=BTreeSet::<&str>::new();
 if requested["schema"]=="asterion.control.native-original-audio-read-scope/2"&&requested["actualOriginalObjectiveSource"]==s.source&&requested["actualOriginalObjectiveSha256"]==asterion_store::persistence::hash(s.text.as_bytes()){
  for row in requested["actualOriginalAudioReadScopes"].as_array().into_iter().flatten(){let source=if row["actualOriginalAudioSourceSelection"].is_object(){&row["actualOriginalAudioSourceSelection"]}else{&row["actualConditionalOriginalAudioSourceSelection"]};
   if let Some(root)=source["actualSelectedOriginalVoiceSourceRoot"].as_str().filter(|r|s.evidence.roots().any(|o|o==*r)){selected.insert(root);requested_audio.insert(root);}
  }
 }
 let latest_untranscribed=s.evidence.original_untranscribed_acoustic_facts().filter_map(|(root,fs)|fs.iter().find(|f|valid(f,root,s)&&f.atom.predicate=="elysium_actual_untranscribed_foreground_acoustic_observation").and_then(|f|f.atom.arguments[1]["actualForegroundPcmCaptureReceipt"]["actualCaptureClosedElapsedMs"].as_u64()).map(|t|(t,root))).max().map(|(_,r)|r);
 sources.sort_by_key(|(root,fs)|std::cmp::Reverse((requested_audio.contains(*root),av["actualVoiceSourceRoot"]==*root,fs.iter().any(|f|f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt"&&f.atom.arguments.get(1).is_some_and(|r|r["actualNativeUtteranceSource"]==s.source)),selected.contains(*root),latest_untranscribed==Some(*root))));let mut requested_remaining=requested_audio.len();
 for(root,fs)in sources{stop(c)?;let exact_requested=requested_audio.contains(root);let equal_share=if exact_requested&&requested_remaining>0{let n=requested_remaining;requested_remaining-=1;n}else{1};let roots=BTreeSet::from([root.to_owned()]);
  if root.starts_with("reviewed-elysium-voice:"){
   for f in fs.iter().filter(|f|valid(f,root,s)&&f.epistemic==Epistemic::Observed&&f.atom.predicate=="preview_reviewed_foreground_pcm_capture_receipt"){
    let voice=&f.atom.arguments[1];let visual_clock=lease(voice,"actualCaptureGeneration");
    let(mut clock_refs,dialogue_clock) = if matches!(voice["schema"].as_str(),Some("asterion.control.elysium-reviewed-foreground-voice-source/2"|"asterion.control.elysium-reviewed-attached-voice-source/3")){
     let Some((anchor,opened))=s.evidence.foreground_conversation_anchor(s.time)else{continue;};let Some(t)=opened["actualForegroundConversationOpenedElapsedMs"].as_u64()else{continue;};
     if voice["actualForegroundConversationSourceRoot"]!=anchor||voice["actualForegroundConversationOpenedElapsedMs"]!=t{continue;}
     let Some((_,_,_,_,anchor_facts))=s.evidence.original_elysium_presence_sources().find(|(r,..)|*r==anchor)else{continue;};
     let Some(a)=anchor_facts.iter().find(|f|valid(f,anchor,s)&&f.epistemic==Epistemic::Observed&&f.atom.predicate=="elysium_actual_owner_opened_foreground_conversation")else{continue;};
     let mut ar=facts.refs([a.id.clone()],&BTreeSet::from([anchor.to_owned()]));if ar.is_empty(){continue;}
     if voice["schema"]=="asterion.control.elysium-reviewed-attached-voice-source/3"{
      let Some(attachment)=voice["actualReviewedVisualAttachmentSourceRoot"].as_str()else{continue;};let Some((_,_,_,_,af))=s.evidence.original_elysium_presence_sources().find(|(r,..)|*r==attachment)else{continue;};
      let Some(a)=af.iter().find(|f|valid(f,attachment,s)&&f.epistemic==Epistemic::Observed&&f.atom.predicate=="elysium_actual_owner_attached_reviewed_screen_source")else{continue;};let refs=facts.refs([a.id.clone()],&BTreeSet::from([attachment.to_owned()]));if refs.is_empty(){continue;}ar.extend(refs);
     }
     (ar,fingerprint(&("actual-anchored-foreground-host-elapsed-clock/1",anchor,t)))
    }else if voice["schema"]=="asterion.control.elysium-reviewed-live-voice-source/1"{let Some(clock)=visual_clock.clone()else{continue;};(Vec::new(),clock)}else{continue;};
    let clock=visual_clock.clone().unwrap_or_else(||dialogue_clock.clone());
    let pcm=&voice["actualForegroundPcmCaptureReceipt"];let(Some(pin),Some(open),Some(closed),Some(rate),Some(frames))=(pcm["actualPcm16LittleEndianSha256"].as_str().filter(|v|valid_pin(v)),pcm["actualCaptureOpenedElapsedMs"].as_u64(),pcm["actualCaptureClosedElapsedMs"].as_u64(),pcm["actualSampleRateHz"].as_u64(),pcm["actualAcceptedPcmFrameCount"].as_u64())else{continue;};
    if !(8000..=96000).contains(&rate)||frames==0{continue;}if let Some(anchor)=voice["reviewedFrozenOriginalRasterRoot"].as_str().filter(|r|scene.occurrences.values().any(|o|o.source_root==*r)){if visual_clocks.get(anchor).is_none_or(|v|v==&clock){visual_clocks.insert(anchor.into(),clock.clone());}}let Some(envelope)=interval_ms(open,closed)else{continue;};
    let mut refs=facts.refs([f.id.clone()],&roots);if refs.is_empty(){continue;}refs.append(&mut clock_refs);let mut recognition=Vec::new();
    if let Some(r)=fs.iter().find(|r|valid(r,root,s)&&r.epistemic==Epistemic::Hypothesis&&r.atom.predicate=="preview_reviewed_native_speech_candidate_receipt"&&r.atom.arguments[1]["speechRecognitionTruthOrGeneralCompetenceEstablished"]==false){let body=&r.atom.arguments[1];if body["actualNativeUtteranceSource"]!=s.source||body["actualRecognitionCandidateText"]==s.text{if let Some(text)=body["actualRecognitionCandidateText"].as_str(){let rr=facts.refs([r.id.clone()],&roots);let size=(text.len()as u64).saturating_mul(2);if source_bytes.saturating_add(size)<=source_memory{source_bytes+=size;recognition.push(Cue{text:text.into(),authority:"unverified-native-speech-recognition-candidate".into(),source_facts:rr});}else{deferred+=1;}}}}
    let mut attrs=json!({"actualOriginalPcmSha256":pin,"actualSourceTemporalCoordinateDigest":clock,"actualOriginalDialogueHostClockIdentity":dialogue_clock,"actualAcceptedPcmFrameCount":frames,"actualSampleRateHz":rate,"actualForegroundHostCaptureEnvelopeMs":[open,closed],"hostCaptureEnvelopeNotSpeechTiming":true});
    attrs["actualOriginalNativeVoiceRecognitionCandidateAttached"]=json!(!recognition.is_empty());
    let Some(envelope_id)=make(scene,root,&format!("{root}:native-accepted-foreground-envelope"),clock_scope(&clock),"reviewed-foreground-accepted-audio-envelope",Some(envelope),refs.clone(),attrs,recognition)else{continue;};
    let pcm_clock=fingerprint(&("actual-accepted-pcm-relative-frame-domain/1",root,pin,rate,frames));
    // Whole accepted recording span is independent of host acquire/release
    // envelope and recognition timing. The source clock covers all accepted
    // interleaved frames; one frame, not one channel sample, is one tick.
    if let Ok(end)=i64::try_from(frames){
     let attrs=json!({"actualOriginalPcmSha256":pin,"actualSourceTemporalCoordinateDigest":pcm_clock,"actualSampleRateHz":rate,"actualAcceptedPcmFrameCount":frames,"actualWholeAcceptedPcmSourceExtent":true,"speechOrSpeakerIdentityEstablished":false});
     if let Some(record)=make(scene,root,&format!("{root}:native-accepted-original-pcm-span"),Scope::Clock{clock:pcm_clock.clone(),units:"accepted-pcm-frame".into()},"reviewed-accepted-original-pcm-span",Some(Interval{start:0,end,guard:0}),refs.clone(),attrs,vec![]){scene.relation(&envelope_id,&record,RelationKind::SourcePart,"whole accepted PCM recording belongs to reviewed microphone capture, not host clock alignment",Status::Measured,refs.clone(),vec![]);}
    }

    // Original accepted PCM sample-frame energy observations. No host
    // alignment is guessed when device timestamp bridge is unavailable.
    let mut observed=Vec::new();for r in pcm["actualAcceptedAcousticEnergySpans"].as_array().into_iter().flatten(){if work==0{deferred+=1;continue;}work-=1;
     let(Some(a),Some(b),Some(sum),Some(peak))=(r["actualFirstAcceptedSampleFrame"].as_u64(),r["actualEndExclusiveAcceptedSampleFrame"].as_u64(),r["actualSumSquaredPcm16Samples"].as_u64(),r["actualAbsolutePeakPcm16"].as_u64())else{continue;};if a>=b||b>frames||peak>32768{continue;}
     let channels=pcm["actualInterleavedChannelCount"].as_u64().unwrap_or(0);if channels==0||sum>(b-a).saturating_mul(channels).saturating_mul(32768u64.pow(2)){continue;}
     let (Ok(a),Ok(b))=(i64::try_from(a),i64::try_from(b))else{continue;};
     let i=Interval{start:a,end:b,guard:0};let attrs=json!({"actualOriginalPcmSha256":pin,"actualSourceTemporalCoordinateDigest":pcm_clock,"actualSampleRateHz":rate,"actualAcceptedPcmFrameCount":frames,"actualAcceptedPcmEnergySpan":r,"actualNormalizedRms":(sum as f64/((b-a)as f64*channels as f64)).sqrt()/32768.,"speechOrSpeakerIdentityEstablished":false});
     if let Some(id)=make(scene,root,&format!("{root}:native-pcm-energy-span:{a}:{b}"),Scope::Clock{clock:pcm_clock.clone(),units:"accepted-pcm-frame".into()},"reviewed-accepted-pcm-energy-span",Some(i),refs.clone(),attrs,vec![]){observed.push(id);}
    }
    for id in observed{scene.relation(&envelope_id,&id,RelationKind::SourcePart,"actual accepted PCM sample-span membership (separate source clocks)",Status::Measured,refs.clone(),vec![]);}
    if let Some(recognition)=fs.iter().find(|r|valid(r,root,s)&&r.epistemic==Epistemic::Hypothesis&&r.atom.predicate=="preview_reviewed_native_speech_candidate_receipt"){let r=&recognition.atom.arguments[1];let revision=&r["actualNativeAcousticPrefixRevision"];
     if let Some(v)=r.get("actualPreviousReplyDeliveryInterruption").filter(|v|super::super::super::source_native_voice_revision::interruption_valid(v,pcm)){let mut rr=refs.clone();rr.extend(facts.refs([recognition.id.clone()],&roots));explicit_interruptions.push((root.into(),envelope_id.clone(),v.clone(),rr));}
     if super::super::super::source_native_voice_revision::validated(revision,pcm,r){
      let mut rr=refs.clone();let acoustic_refs=facts.refs([recognition.id.clone()],&roots);rr.extend(acoustic_refs.clone());let mut previous:Option<String>=None;
      // Original short-time signal structure is an observation over the
      // accepted PCM identity, not text recognition or a speaker model.
      // Activate only current/selected source; prior unrelated recordings
      // remain available by original evidence reference, not reprocessed.
      let structure=&revision["actualOriginalAcousticStructureReceipt"];
      if !acoustic_refs.is_empty()&&(av["actualVoiceSourceRoot"]==root||selected.contains(root)||r["actualNativeUtteranceSource"]==s.source)&&structure["schema"]=="asterion.control.native-original-pcm-acoustic-structure/1"{
       let mut local=work/(equal_share.max(1)as u64);work-=local;admit_acoustic_structure(scene,root,pin,rate,frames,&pcm_clock,&envelope_id,structure,&recognition.id,&rr,&mut local,&mut deferred,&mut source_bytes,source_memory,c)?;work+=local;
      }
      let timing=&revision["actualNativeTurnTakingReceipt"];if super::super::super::source_native_voice_revision::turn_timing_valid(timing,pcm){
       for e in timing["actualNativeAcousticActivityEndCandidates"].as_array().into_iter().flatten(){if work==0{deferred+=1;continue;}work-=1;let(Some(a),Some(b))=(e["actualNativeActivityStartSourceFrame"].as_u64().and_then(|v|i64::try_from(v).ok()),e["actualNativeLastActiveEndSourceFrame"].as_u64().and_then(|v|i64::try_from(v).ok()))else{continue;};if a>=b{continue;}
        let attrs=json!({"actualOriginalPcmSha256":pin,"actualSourceTemporalCoordinateDigest":pcm_clock,"actualSampleRateHz":rate,"actualAcceptedPcmFrameCount":frames,"actualOriginalNativeAcousticActivityBoundary":e,"observedAcousticActivityNotRecognizedSpeech":true});
        if let Some(id)=make(scene,root,&format!("{root}:native-source-acoustic-activity:{a}:{b}"),Scope::Clock{clock:pcm_clock.clone(),units:"accepted-pcm-frame".into()},"conditional-native-acoustic-activity-interval",Some(Interval{start:a,end:b,guard:0}),rr.clone(),attrs,vec![]){scene.relation(&envelope_id,&id,RelationKind::SourcePart,"accepted PCM activity interval within actual foreground capture, not speech onset/end",Status::Conditional,rr.clone(),vec![]);}
       }
       if let Some(chosen)=pcm.get("actualSelectedNativeSourceTurnBoundary"){let(Some(a),Some(b))=(chosen["actualNativeAcousticEndCandidateFrame"].as_u64().and_then(|v|i64::try_from(v).ok()),chosen["actualCompleteNativeObservedSourceFrames"].as_u64().and_then(|v|i64::try_from(v).ok()))else{continue;};if a<b{
        let attrs=json!({"actualOriginalPcmSha256":pin,"actualSourceTemporalCoordinateDigest":pcm_clock,"actualSampleRateHz":rate,"actualAcceptedPcmFrameCount":frames,"actualSelectedSourceTurnBoundaryProposal":chosen,"actualBoundaryCandidatesSupersededByLaterActivity":timing["actualBoundaryCandidatesSupersededByLaterActivity"],"actualHostTransportCompletionReason":pcm["actualCaptureCompletionReason"],"speechOrMeaningCompletenessEstablished":false});
        if let Some(id)=make(scene,root,&format!("{root}:native-selected-candidate-turn-boundary:{a}:{b}"),Scope::Clock{clock:pcm_clock.clone(),units:"accepted-pcm-frame".into()},"conditional-native-source-turn-boundary",Some(Interval{start:a,end:b,guard:0}),rr.clone(),attrs,vec![]){scene.relation(&id,&envelope_id,RelationKind::EventParticipation,"host-selected native acoustic quiet-boundary proposal preceding accepted final capture closure, speech completeness unresolved",Status::Conditional,rr.clone(),vec![]);}
       }}
      }
      for row in revision["actualObservedPrefixHypotheses"].as_array().into_iter().flatten(){if work==0{deferred+=1;continue;}work-=1;let Some(n)=row["actualOriginalAcceptedPcmSourceFrames"].as_u64().and_then(|v|i64::try_from(v).ok())else{continue;};let attrs=json!({"actualOriginalPcmSha256":pin,"actualSourceTemporalCoordinateDigest":pcm_clock,"actualSampleRateHz":rate,"actualAcceptedPcmFrameCount":frames,"actualOriginalAcceptedPrefixSha256":row["actualOriginalAcceptedPcmPrefixSha256"],"actualNativeAcousticRevisionObservation":row,"provisionalSpeechCandidateNeverDispatchAuthority":true});
       if let Some(id)=make(scene,root,&format!("{root}:native-provisional-acoustic-hypothesis:{n}"),Scope::Clock{clock:pcm_clock.clone(),units:"accepted-pcm-frame".into()},"conditional-accepted-native-acoustic-prefix",Some(Interval{start:0,end:n,guard:0}),rr.clone(),attrs,vec![]){
        if let Some(p)=previous.as_ref(){scene.relation(p,&id,RelationKind::Other,"successive actual native acoustic-prefix candidate revision, not recognized speech",Status::Conditional,rr.clone(),vec![]);}previous=Some(id);
       }
      }
      if let Some(p)=previous{scene.relation(&p,&envelope_id,RelationKind::SemanticProposition,"final accepted recognition candidate supersedes prior non-final prefix hypotheses",Status::Conditional,rr,vec![]);}
     }
    }
    voices.push(Voice{root:root.into(),clock,dialogue_clock,pcm:pin.into(),envelope:envelope_id,refs});
   }
  }else if root.starts_with("reviewed-elysium-acoustic:"){
   // An original microphone observation remains available even when native
   // speech recognition abstained. It is not a Voice/utterance candidate
   // and supplies no lexical association or source execution authority.
   let Some(f)=fs.iter().find(|f|valid(f,root,s)&&f.epistemic==Epistemic::Observed&&f.atom.predicate=="elysium_actual_untranscribed_foreground_acoustic_observation")else{continue;};
   let b=&f.atom.arguments[1];let pcm=&b["actualForegroundPcmCaptureReceipt"];let observation=&b["actualOriginalUntranscribedAcousticObservation"];
   let Some((anchor,opened))=s.evidence.foreground_conversation_anchor(s.time)else{continue;};let Some(t)=opened["actualForegroundConversationOpenedElapsedMs"].as_u64()else{continue;};
   if b["actualForegroundConversationSourceRoot"]!=anchor||b["actualForegroundConversationOpenedElapsedMs"]!=t||observation["schema"]!="asterion.control.native-untranscribed-acoustic-observation/1"{continue;}
   let Some((_,_,_,_,anchor_facts))=s.evidence.original_elysium_presence_sources().find(|(r,..)|*r==anchor)else{continue;};let Some(af)=anchor_facts.iter().find(|f|valid(f,anchor,s)&&f.epistemic==Epistemic::Observed&&f.atom.predicate=="elysium_actual_owner_opened_foreground_conversation")else{continue;};
   let mut refs=facts.refs([f.id.clone()],&roots);let anchor_refs=facts.refs([af.id.clone()],&BTreeSet::from([anchor.to_owned()]));if refs.is_empty()||anchor_refs.is_empty(){continue;}refs.extend(anchor_refs);
   let (Some(pin),Some(open),Some(closed),Some(rate),Some(frames))=(pcm["actualPcm16LittleEndianSha256"].as_str().filter(|v|valid_pin(v)),pcm["actualCaptureOpenedElapsedMs"].as_u64(),pcm["actualCaptureClosedElapsedMs"].as_u64(),pcm["actualSampleRateHz"].as_u64(),pcm["actualAcceptedPcmFrameCount"].as_u64())else{continue;};
   if !(8000..=96000).contains(&rate)||frames==0{continue;}let Some(envelope)=interval_ms(open,closed)else{continue;};let clock=fingerprint(&("actual-anchored-foreground-host-elapsed-clock/1",anchor,t));let pcm_clock=fingerprint(&("actual-accepted-pcm-relative-frame-domain/1",root,pin,rate,frames));
   let attrs=json!({"actualOriginalPcmSha256":pin,"actualSourceTemporalCoordinateDigest":clock,"actualOriginalDialogueHostClockIdentity":clock,"actualSampleRateHz":rate,"actualAcceptedPcmFrameCount":frames,"actualForegroundHostCaptureEnvelopeMs":[open,closed],"hostCaptureEnvelopeNotSpeechTiming":true,"actualOriginalUntranscribedAcousticObservation":true,"ownerUtteranceOrExternalExecutionAuthorized":false});
   let Some(envelope_id)=make(scene,root,&format!("{root}:native-accepted-foreground-envelope"),clock_scope(&clock),"reviewed-foreground-accepted-audio-envelope",Some(envelope),refs.clone(),attrs,vec![])else{continue;};
   if let Ok(end)=i64::try_from(frames){let attrs=json!({"actualOriginalPcmSha256":pin,"actualSourceTemporalCoordinateDigest":pcm_clock,"actualSampleRateHz":rate,"actualAcceptedPcmFrameCount":frames,"actualWholeAcceptedPcmSourceExtent":true,"speechOrSpeakerIdentityEstablished":false});
    if let Some(record)=make(scene,root,&format!("{root}:native-accepted-original-pcm-span"),Scope::Clock{clock:pcm_clock.clone(),units:"accepted-pcm-frame".into()},"reviewed-accepted-original-pcm-span",Some(Interval{start:0,end,guard:0}),refs.clone(),attrs,vec![]){scene.relation(&envelope_id,&record,RelationKind::SourcePart,"whole accepted PCM recording belongs to reviewed microphone capture, no transcript",Status::Measured,refs.clone(),vec![]);}
   }
   if av["actualVoiceSourceRoot"]==root||selected.contains(root)||latest_untranscribed==Some(root){
    let structure=&observation["actualOriginalAcousticStructureReceipt"];
    if structure["schema"]=="asterion.control.native-original-pcm-acoustic-structure/1"{let mut local=work/(equal_share.max(1)as u64);work-=local;admit_acoustic_structure(scene,root,pin,rate,frames,&pcm_clock,&envelope_id,structure,&f.id,&refs,&mut local,&mut deferred,&mut source_bytes,source_memory,c)?;work+=local;}
   }
  }else if root.starts_with("reviewed-preview:"){
   let Some(f)=fs.iter().find(|f|valid(f,root,s)&&f.epistemic==Epistemic::Observed&&f.atom.predicate=="preview_original_same_lease_clock_receipt")else{continue;};let v=&f.atom.arguments[1];
   let(Some(clock),Some(a),Some(b))=(lease(v,"actualCaptureGeneration"),v["actualEarlierPreviewElapsedMs"].as_u64(),v["actualLaterPreviewElapsedMs"].as_u64())else{continue;};let Some(interval)=interval_ms(a,b)else{continue;};
   let mut refs=facts.refs([f.id.clone()],&roots);let mut delta=None;for f in fs.iter().filter(|f|valid(f,root,s)&&f.epistemic==Epistemic::Hypothesis&&f.atom.predicate=="preview_original_selective_region_delta_hypothesis"){if super::super::super::source_preview_region_delta::validated(&f.atom.arguments[1],v){delta=Some(&f.atom.arguments[1]);refs.extend(facts.refs([f.id.clone()],&roots));break;}}
   let attrs=json!({"actualSourceTemporalCoordinateDigest":clock,"actualEarlierAndLaterSourceEndpointElapsedMs":[a,b],"actualEarlierSourceRasterSha256":v["actualEarlierSampledRgbSha256"],"actualLaterSourceRasterSha256":v["actualLaterSampledRgbSha256"],"actualChangedSourcePixelFraction":delta.map(|d|&d["actualExactChangedSourcePixelFraction"]),"actualChangedSourceTileGroups":delta.map(|d|&d["actualChangedSourceTileGroups"]),"unobservedIntermediateVisualStateNotReconstructed":true});
   if let Some(id)=make(scene,root,&format!("{root}:native-reviewed-preview-clock-pair"),clock_scope(&clock),"reviewed-source-preview-endpoint-interval",Some(interval),refs,attrs,vec![]){events.insert((root.into(),a,b),id);}
   visual_clocks.insert(root.into(),clock);
  }else if root.starts_with("reviewed-screen-tracker:"){
   for f in fs.iter().filter(|f|valid(f,root,s)&&f.epistemic==Epistemic::Observed&&f.atom.predicate=="preview_consented_aggregate_source_timeline"){let v=&f.atom.arguments[1];let Some(clock)=lease(v,"captureGeneration")else{continue;};let refs=facts.refs([f.id.clone()],&roots);
    for r in v["retainedAggregateIntervals"].as_array().into_iter().flatten(){if work==0{deferred+=1;continue;}work-=1;if r["actualComparableSampleInterval"]!=true{continue;}let(Some(a),Some(b))=(r["earlierElapsedMs"].as_u64(),r["laterElapsedMs"].as_u64())else{continue;};let Some(interval)=interval_ms(a,b)else{continue;};
     if let Some(id)=make(scene,root,&format!("{root}:native-aggregate-screen-interval:{a}:{b}"),clock_scope(&clock),"reviewed-source-aggregate-screen-interval",Some(interval),refs.clone(),json!({"actualSourceTemporalCoordinateDigest":clock,"actualOriginalAggregateInterval":r,"aggregateChangeNotSemanticEvent":true}),vec![]){events.insert((root.into(),a,b),id);}
    }visual_clocks.insert(root.into(),clock);
   }
  }
 }
 work=work.saturating_add(association_reserve);let evidence_projection_reserve=work.saturating_mul(2)/3;work=work.saturating_sub(evidence_projection_reserve);
 // Link the actual preview region occurrences to the admitted endpoint
 // interval without fabricating a time of change inside that interval.
 for ((root,_,_),id)in &events{let event=&scene.occurrences[id];let pins=event.source_attributes.iter().flat_map(|a|[a["actualEarlierSourceRasterSha256"].as_str(),a["actualLaterSourceRasterSha256"].as_str()]).flatten().collect::<BTreeSet<_>>();if pins.is_empty(){continue;}let candidates=scene.occurrences.values().filter(|o|o.source_root==*root&&matches!(&o.scope,Scope::Raster{pin,..} if pins.contains(pin.as_str()))).map(|o|(o.id.clone(),o.source_facts.clone())).collect::<Vec<_>>();let event_refs=event.source_facts.clone();for(o,mut refs)in candidates{stop(c)?;if work==0{deferred+=1;continue;}work-=1;refs.extend(event_refs.clone());scene.relation(id,&o,RelationKind::EventParticipation,"source region within reviewed endpoint observation interval, exact change instant unresolved",Status::Conditional,refs,vec![]);}}
 work=work.saturating_add(evidence_projection_reserve);
 // Associate projected acoustic intervals only with existing qualified
 // device-clock bridge operands from the same current foreground source.
 if let Some(voice)=voices.iter().find(|r|av["actualVoiceSourceRoot"]==r.root.as_str()&&av["actualForegroundPcmCaptureReceipt"]["actualPcm16LittleEndianSha256"]==r.pcm.as_str()){
  let mut projected=BTreeMap::<u64,String>::new();
  for e in timeline["actualAcceptedPcmEnergyEventCandidates"].as_array().into_iter().flatten(){stop(c)?;if work==0{deferred+=1;continue;}work-=1;
   let Some(id)=e["acousticEnergyEventId"].as_u64()else{continue;};let p=&e["conditionalHostElapsedAcousticFrameProjection"];let (Ok(start),Ok(end))=(serde_json::from_value::<[u64;2]>(p["conditionalAcceptedPcmStartHostElapsedRangeMs"].clone()),serde_json::from_value::<[u64;2]>(p["conditionalAcceptedPcmEndHostElapsedRangeMs"].clone()))else{continue;};
   if start[0]>start[1]||end[0]>end[1]||end[1]<=start[0]{continue;}let mid=|a:[u64;2]|a[0]+(a[1]-a[0])/2;let Some(mut i)=interval_ms(mid(start),mid(end))else{continue;};i.guard=(start[1]-start[0]).max(end[1]-end[0]).saturating_add(1).div_ceil(2).saturating_mul(1000);
   let attrs=json!({"actualOriginalPcmSha256":voice.pcm,"actualSourceTemporalCoordinateDigest":voice.clock,"actualSourceEnergyEventCandidate":e,"conditionalClockMapping":timeline["conditionalDeviceClockBridge"],"conditionalSourceClockProjectionNotAbsoluteEventTime":true});
   if let Some(p)=make(scene,&voice.root,&format!("{}:native-conditional-energy-projection:{id}",voice.root),clock_scope(&voice.clock),"conditional-accepted-pcm-host-clock-projection",Some(i),voice.refs.clone(),attrs,vec![]){projected.insert(id,p);}
  }
  for r in timeline["actualSelectiveCrossModalEnergyAndVisualIntervalComparisons"].as_array().into_iter().flatten(){if work==0{deferred+=1;continue;}work-=1;let(Some(a),Some(b),Some(root),Some(rel))=(r["actualAcousticEnergyEventId"].as_u64(),r["actualVisualChangeEventId"].as_u64(),r["actualVisualSourceRoot"].as_str(),r["conditionalAudioVisualTemporalRelation"].as_str())else{continue;};
   let Some(a)=projected.get(&a)else{continue;};if visual_clocks.get(root)!=Some(&voice.clock){continue;}
   let Some(v)=timeline["actualObservedVisualChangeEvents"].as_array().into_iter().flatten().find(|v|v["actualVisualChangeEventId"]==b)else{continue;};let Ok([lo,hi])=serde_json::from_value::<[u64;2]>(v["actualObservedSourceIntervalElapsedMs"].clone())else{continue;};let Some(b)=events.get(&(root.into(),lo,hi))else{continue;};
   let mut refs=voice.refs.clone();refs.extend(scene.occurrences[b].source_facts.clone());if let Some(id)=scene.relation(a,b,RelationKind::EventParticipation,rel,Status::Conditional,refs,vec![]){cross.push(id);}
  }
  // The lexical comparison is between two unverified native recognition
  // candidates; preserve competing source occurrences, no verified words.
  for r in av["actualCandidateSpokenAndVisualOcrReferentAgreements"].as_array().into_iter().flatten(){if work==0{deferred+=1;continue;}work-=1;let(Some(root),Some(f),Some(pin),Some(text),Some(rf))=(r["actualVisualSourceRoot"].as_str(),r["actualVisualSourceWitnessFactId"].as_str(),r["actualSampledPreviewRgbSha256"].as_str(),r["actualVisualOcrCandidate"]["actualAdmittedOcrCandidate"].as_str(),av["actualUnverifiedRecognitionWitnessFactId"].as_str())else{continue;};if visual_clocks.get(root)!=Some(&voice.clock){continue;}
   let mut refs=facts.refs([f.into(),rf.into()],&BTreeSet::from([root.into(),voice.root.clone()]));if refs.len()<2{continue;}refs.extend(voice.refs.clone());let os=scene.occurrences.values().filter(|o|o.source_root==root&&matches!(&o.scope,Scope::Raster{pin:p,..} if p==pin)&&o.source_cues.iter().any(|c|c.text==text&&c.source_facts.iter().any(|p|matches!(p,SourceRef::OriginalFact{source_fact_id,..} if source_fact_id==f)))).map(|o|o.id.clone()).collect::<Vec<_>>();
   for o in os{if work==0{deferred+=1;continue;}work-=1;
    let semantic=&r["actualAcquiredOriginalCrossModalRoleConceptAlternatives"];let has_roles=super::super::source_elysium_av_context::exact_crossmodal_role_receipt(semantic,&av["actualNativeRecognitionCandidateReceipt"],text);
    let category=if has_roles{"conditional same-lease acquired cross-language source-role concept correspondence candidate; physical reference unresolved"}else{"conditional same-lease native voice recognition and visual OCR lexical reference candidate"};
    if let Some(id)=scene.relation(&voice.envelope,&o,RelationKind::SemanticProposition,category,Status::Conditional,refs.clone(),vec![]){cross.push(id.clone());if has_roles{if let Some(region)=scene.occurrences.get_mut(&o){let attr=json!({"actualOriginalCrossModalConceptCandidateRelationId":id,"actualOriginalRecognitionSourceRoot":voice.root,"actualOriginalAcousticAndVisualCandidateSourceFacts":refs,"actualOriginalSharedConceptAlternativeProof":semantic,"actualDistinctOriginalOcrOccurrenceIdentityPreserved":true,"physicalReferentWordOrWorldEventIdentityEstablished":false});region.source_attributes.push(attr);}}}
   }
  }
 }
 // The final admitted native candidate arbitrates which incremental
 // lexical cues survive. Prior prefix wording that was superseded must
 // not influence source attention. No partial candidate triggers capture.
 let mut attention_links=Vec::new();
 for voice in &voices{stop(c)?;let Some((_,fs))=s.evidence.original_voice_facts().find(|(root,_)|*root==voice.root)else{continue;};
  let Some(p)=fs.iter().find(|f|valid(f,&voice.root,s)&&f.atom.predicate=="preview_reviewed_foreground_pcm_capture_receipt")else{continue;};
  let Some(f)=fs.iter().find(|f|valid(f,&voice.root,s)&&f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt"&&f.atom.arguments[1]["actualNativeUtteranceSource"]==s.source)else{continue;};let recognition=&f.atom.arguments[1];let revision=&recognition["actualNativeAcousticPrefixRevision"];let pcm=&p.atom.arguments[1]["actualForegroundPcmCaptureReceipt"];
  if !super::super::super::source_native_voice_revision::validated(revision,pcm,recognition){continue;}let Some(rows)=revision["actualObservedPrefixHypotheses"].as_array().filter(|x|x.len()>=2)else{continue;};
  let final_tokens=terms0(recognition["actualRecognitionCandidateText"].as_str().unwrap_or(""));let mut stable=terms0(if rows[rows.len()-1]["actualAcousticClosedLexicalPrefixComposition"]==true{rows[rows.len()-1]["conditionalSharedClosedLexicalPrefixText"].as_str().unwrap_or("")}else{rows[rows.len()-1]["conditionalSharedPrefixText"].as_str().unwrap_or("")});
  stable=stable.intersection(&terms0(if rows[rows.len()-2]["actualAcousticClosedLexicalPrefixComposition"]==true{rows[rows.len()-2]["conditionalSharedClosedLexicalPrefixText"].as_str().unwrap_or("")}else{rows[rows.len()-2]["conditionalSharedPrefixText"].as_str().unwrap_or("")})).cloned().collect();stable=stable.intersection(&final_tokens).cloned().collect();
  if stable.is_empty(){continue;}
  let mut candidates=Vec::new();for o in scene.occurrences.values(){if !matches!(&o.scope,Scope::Raster{..})||visual_clocks.get(&o.source_root)!=Some(&voice.clock){continue;}
   for cue in &o.source_cues{if !cue.authority.contains("class-hypothesis")&&!cue.authority.contains("ocr-hypothesis")&&!cue.authority.contains("recognition-hypothesis"){continue;}
    let shared=terms0(&cue.text).intersection(&stable).cloned().collect::<BTreeSet<_>>();if shared.is_empty(){continue;}candidates.push((shared.len(),o.id.clone(),cue.source_facts.clone(),shared));
   }}
  candidates.sort_by_key(|r|std::cmp::Reverse(r.0));for(_,id,mut refs,shared)in candidates{if work==0{deferred+=1;continue;}work-=1;refs.extend(voice.refs.clone());refs.extend(facts.refs([f.id.clone()],&BTreeSet::from([voice.root.clone()])));if let Some(link)=scene.relation(&voice.envelope,&id,RelationKind::SemanticProposition,"surviving native acoustic-prefix and final candidate agree on source-region attention terms; semantic identity unresolved",Status::Conditional,refs,vec![]){if let Some(r)=scene.relations.get_mut(&link){r.source_attributes.push(json!({"actualSurvivingPrefixAndFinalCueTerms":shared,"actualOriginalAcceptedVoiceSourceRoot":voice.root,"partialSpeechNeverAuthorizedNewObservation":true}));}attention_links.push(link);}}
 }
 // Earlier distinct actual captures can establish host capture order or
 // overlap, not speech interruption, speaker identity or intervening action.
 let mut turns=Vec::new();voices.sort_by_key(|v|(v.dialogue_clock.clone(),scene.occurrences[&v.envelope].source_interval.as_ref().map(|i|i.start).unwrap_or(0)));
 for pair in voices.windows(2){if pair[0].dialogue_clock!=pair[1].dialogue_clock{continue;}let a=&scene.occurrences[&pair[0].envelope];let b=&scene.occurrences[&pair[1].envelope];let(Some(x),Some(y))=(&a.source_interval,&b.source_interval)else{continue;};let gap=y.start.saturating_sub(x.end);let mut refs=pair[0].refs.clone();refs.extend(pair[1].refs.clone());let name=if gap>=0{"distinct admitted host captures ordered; intervening interaction unknown"}else{"distinct admitted host capture envelopes overlap; actual speech interruption unknown"};let relation=if gap>0{RelationKind::EarlierThan}else{RelationKind::EventParticipation};
  if let Some(id)=scene.relation(&pair[0].envelope,&pair[1].envelope,relation,name,Status::Measured,refs,vec![]){turns.push(json!({"actualSourceRelationId":id,"actualEarlierAndLaterAcceptedAudioOccurrences":[pair[0].envelope,pair[1].envelope],"actualHostCaptureSeparationUs":gap,"actualOriginalDialogueHostClockIdentity":pair[0].dialogue_clock,"interruptionOrSpeakerChangeEstablished":false}));}
 }
 let mut interruption_relations=Vec::new();for(root,current,v,mut refs)in explicit_interruptions{let Some(previous)=v["actualPreviousReviewedVoiceSourceRoot"].as_str().and_then(|r|voices.iter().find(|x|x.root==r))else{continue;};let Some(now)=voices.iter().find(|x|x.root==root)else{continue;};if previous.dialogue_clock!=now.dialogue_clock{continue;}let a=&scene.occurrences[&previous.envelope];let b=&scene.occurrences[&current];let(Some(x),Some(y),Some(at))=(&a.source_interval,&b.source_interval,v["actualOwnerInterruptionElapsedMs"].as_u64().and_then(ms_us))else{continue;};if at<x.end||at>y.start{continue;}
 let forming=v["actualNativeInterruptedHostStage"]=="forming-response";
 if forming{
  let Some((_,prior_facts))=s.evidence.original_voice_facts().find(|(root,_)|*root==previous.root.as_str())else{continue;};
  let Some(candidate)=prior_facts.iter().find(|f|valid(f,&previous.root,s)&&f.epistemic==Epistemic::Hypothesis&&f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt"&&f.atom.arguments[1]["actualRecognitionCandidateTextSha256"]==v["actualInterruptedPriorCandidateInputSha256"])else{continue;};
  refs.extend(facts.refs([candidate.id.clone()],&BTreeSet::from([previous.root.clone()])));
 }
 refs.extend(previous.refs.clone());let stage=if forming{"explicit foreground owner interrupted a forming native response before successor capture; prior interpretation and delivered speech unresolved"}else{"explicit foreground owner interrupted prior reply playback before successor capture; heard words unknown"};
 if let Some(id)=scene.relation(&previous.envelope,&current,RelationKind::EventParticipation,stage,Status::Attributed,refs,vec![]){if let Some(r)=scene.relations.get_mut(&id){r.source_attributes.push(v.clone());r.source_attributes.push(json!({"actualOriginalDialogueHostClockIdentity":now.dialogue_clock}));}interruption_relations.push(id);}
 }
 if voices.is_empty()&&events.is_empty(){return Ok(Value::Null);}
 Ok(json!({"schema":"asterion.control.common-perceptual-multimodal-source-update/1","actualAdmittedVoiceOccurrenceIds":voices.iter().map(|v|&v.envelope).collect::<Vec<_>>(),"actualAdmittedScreenIntervalOccurrenceIds":events.values().collect::<Vec<_>>(),"actualConditionalCrossModalRelationIds":cross,"actualSuccessiveForegroundCaptureContexts":turns,"actualExplicitOwnerReplyInterruptionRelationIds":interruption_relations,"actualSurvivingIncrementalSourceAttentionRelationIds":attention_links,"actualResourceDeferredOriginalMultimodalEventOrAssociationCount":deferred,"actualMultimodalSourceWorkRemaining":work,"actualSourceCandidateCueMemoryBytes":source_bytes,"silenceSpeechInterruptionOrSourceIdentityNotIndependentlyEstablished":true,"newCaptureOrExecutionAuthorized":false}))
}
