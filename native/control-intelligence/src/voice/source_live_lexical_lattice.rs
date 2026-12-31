//! Independent original-phone lexical composition over surviving native CTC
//! alignments. Keep lexical ambiguity (including homophones and connected
//! speech boundaries) separate from the signed accepted acoustic baseline.
//! No invented pronunciations, speech timing, speaker identity or automatic
//! transcript substitution. Only current aggregate PCM measurements remain.
use super::{input::AudioFrame,phonetic_units,prefix_beam::Alternative,scorer,temporal::Model};
use serde_json::{json,Value};
use std::{collections::BTreeMap,sync::{Arc,atomic::{AtomicBool,Ordering}}};

#[derive(Clone,Copy,Debug)]
struct Frame {start:u64,end:u64,log_energy:f32,periodicity:f32,pitch:Option<f32>}
// Preserve immutable observed acoustic measurements once across live
// partial/final snapshots. A bounded current block is copied on observation;
// every sealed block is shared by exact source identity. This changes
// retention/allocation, not the measured waveform or acoustic hypotheses.
const FEATURE_BLOCK:usize=64;
#[derive(Clone,Default)]
struct FrameSeries{blocks:Vec<Arc<Vec<Frame>>>,len:usize}
impl FrameSeries{
 fn window(&self,lo:u64,hi:u64)->FrameWindow<'_>{let a=self.blocks.partition_point(|b|b.last().is_some_and(|f|f.end<=lo));let z=self.blocks.partition_point(|b|b.first().is_some_and(|f|f.start<hi));FrameWindow{blocks:&self.blocks[a.min(z)..z],lo,hi}}
 fn len(&self)->usize{self.len}
}
struct FrameWindow<'a>{blocks:&'a[Arc<Vec<Frame>>],lo:u64,hi:u64}
impl<'a> FrameWindow<'a>{fn iter(&self)->impl Iterator<Item=&Frame>+'_ {
 self.blocks.iter().flat_map(move|b|{let a=b.partition_point(|f|f.end<=self.lo);let z=b.partition_point(|f|f.start<self.hi);b[a.min(z)..z].iter()})
}}
#[derive(Default)]
pub(super) struct ProsodicTrack {sealed:Vec<Arc<Vec<Frame>>>,tail:Vec<Frame>,count:usize,previous:Vec<f32>}
impl ProsodicTrack {
 pub(super) fn push(&mut self,frame:&AudioFrame){
  // Use two contiguous 20ms input frames, decimated at 4kHz. Prior downsampled
  // samples live only in this active stream and are overwritten at every step.
  let now=frame.samples.chunks_exact(4).map(|p|p.iter().sum::<f32>()/4.).collect::<Vec<_>>();
  let contiguous=self.tail.last().or_else(||self.sealed.last().and_then(|b|b.last())).is_some_and(|f|f.end==frame.start_sample);
  let mut signal=if contiguous{self.previous.clone()}else{vec![]};signal.extend_from_slice(&now);
  self.previous.fill(0.);self.previous=now;
  let n=signal.len();let mean=signal.iter().sum::<f32>()/n.max(1)as f32;for x in &mut signal{*x-=mean;}
  let mut pitch=None;let mut best=0f32;
  if frame.rms>0.005&&n>=120{
   let upper=60.min(n/3);let lower=12usize;let mut correlation=vec![0f32;upper+1];
   for lag in lower..=upper{let(mut x,mut a,mut b)=(0f32,0f32,0f32);for j in lag..n{x+=signal[j]*signal[j-lag];a+=signal[j]*signal[j];b+=signal[j-lag]*signal[j-lag];}correlation[lag]=x/(a*b).max(1e-20).sqrt();}
   best=correlation.iter().copied().fold(0.,f32::max);
   if best>=0.58{if let Some(lag)=((lower+1)..upper).find(|&i|correlation[i]>=best*0.91&&correlation[i]>=correlation[i-1]&&correlation[i]>=correlation[i+1]){pitch=Some(4000./lag as f32);}}
  }
  signal.fill(0.);
  self.tail.push(Frame{start:frame.start_sample,end:frame.end_sample,log_energy:frame.rms.max(1e-5).ln(),periodicity:best,pitch});self.count=self.count.saturating_add(1);
  if self.tail.len()==FEATURE_BLOCK{self.sealed.push(Arc::new(std::mem::replace(&mut self.tail,Vec::with_capacity(FEATURE_BLOCK))));}
 }
 pub(super) fn retire(&mut self){self.previous.fill(0.);self.previous.clear();self.tail.clear();self.sealed.clear();self.count=0;}
 pub(super) fn snapshot(&self,model:Arc<Model>,paths:Vec<Alternative>,through:u64)->Snapshot{let mut blocks=self.sealed.clone();if !self.tail.is_empty(){blocks.push(Arc::new(self.tail.clone()));}Snapshot{model,paths:Arc::from(paths),frames:FrameSeries{blocks,len:self.count},through,clock:None}}
}
#[derive(Clone)]
pub struct Snapshot{model:Arc<Model>,paths:Arc<[Alternative]>,frames:FrameSeries,through:u64,clock:Option<super::source_profile::PrefixClock>}
#[derive(Clone)]
struct Unit {symbol:char,ordinal:usize,start:u64,end:u64,boundary_before:Vec<usize>}
#[derive(Clone)]
struct Reading{word:String,mode:&'static str,token_start:usize,token_end:usize,source_start:u64,source_end:u64,source_phone_sequence:String,exact_pronunciation_alternative_count:usize,removed_boundaries:Vec<usize>,boundary:Value,stress:Value}
#[derive(Clone)]
struct Node {previous:Option<Arc<Node>>,reading:Reading}
#[derive(Clone)]
struct Path{last:Option<Arc<Node>>,lexical_score:f64,boundary_score:f64,stress_score:f64,word_count:usize}
impl Path {fn score(&self)->f64{self.lexical_score+self.boundary_score+self.stress_score}}
fn check(cancel:&AtomicBool)->Result<(),String>{if cancel.load(Ordering::Acquire){Err("E_CANCELLED: native acoustic lexical lattice".into())}else{Ok(())}}
fn mean(xs:impl Iterator<Item=f32>)->Option<f32>{let(mut s,mut n)=(0.,0usize);for x in xs{s+=x;n+=1;}(n>0).then(||s/n as f32)}
fn median(mut xs:Vec<f32>)->Option<f32>{if xs.is_empty(){return None;}xs.sort_by(f32::total_cmp);Some(xs[(xs.len()-1)/2])}
fn window(frames:&FrameSeries,lo:u64,hi:u64)->FrameWindow<'_>{frames.window(lo,hi)}
fn units(path:&Alternative,vocabulary:&[String],finalized:bool)->Option<Vec<Unit>>{
 if path.tokens.len()!=path.spans.len()||path.tokens.is_empty(){return None;}
 let end=if finalized{path.tokens.len()}else{path.tokens.iter().rposition(|&i|vocabulary.get(i).is_some_and(|v|v=="\u{e0ff}"))?};
 let mut result=Vec::new();let mut boundary=Vec::new();
 for (i,&id) in path.tokens[..end].iter().enumerate(){let span=&path.spans[i];if id==0||span.token!=id||span.start_sample>=span.end_sample||i>0&&path.spans[i-1].end_sample>span.start_sample{return None;}
  let label=vocabulary.get(id)?;let mut chars=label.chars();let c=chars.next()?;if chars.next().is_some(){return None;}
  if c=='\u{e0ff}'{boundary.push(i);}else{result.push(Unit{symbol:c,ordinal:i,start:span.start_sample,end:span.end_sample,boundary_before:std::mem::take(&mut boundary)});}
 }
 (!result.is_empty()).then_some(result)
}
/// Real observed acoustic support around a possible lexical split. CTC blank
/// gaps and periodicity changes are conditional, not human word boundaries.
fn boundary(frames:&FrameSeries,units:&[Unit],i:usize)->(f64,Value){
 if i==0{return(0.,json!({"kind":"initial-observed-phone-or-grapheme"}));}
 let a=&units[i-1];let b=&units[i];let gap=b.start.saturating_sub(a.end);
 let left=window(frames,a.end.saturating_sub(1280),a.end);let right=window(frames,b.start,b.start.saturating_add(1280));let middle=window(frames,a.end,b.start);
 let reference=mean(left.iter().chain(right.iter()).map(|f|f.log_energy));let valley=middle.iter().map(|f|f.log_energy).min_by(f32::total_cmp).zip(reference).map(|(v,r)|(r-v).max(0.));
 let pitch_left=median(left.iter().filter(|f|f.periodicity>=0.58).filter_map(|f|f.pitch).collect());let pitch_right=median(right.iter().filter(|f|f.periodicity>=0.58).filter_map(|f|f.pitch).collect());
 let reset=pitch_left.zip(pitch_right).map(|(a,b)|(b/a).ln().abs());
 let explicit=!b.boundary_before.is_empty();
 // Delimiters, pauses and contour resets are independent conditional evidence
 // channels. The score is a declared engineering ordering, not probability.
 let geometric=(gap as f64/1600.).min(1.5)+valley.unwrap_or(0.).min(2.)as f64*0.35+reset.unwrap_or(0.).min(0.7)as f64*0.65;
 let score=if explicit{1.35+geometric}else{-0.85+geometric};
 (score,json!({"kind":if explicit{"observed-ctc-delimiter"}else{"conditional-lexical-boundary-without-delimiter"},"actualObservedBoundaryTokenOrdinals":b.boundary_before,"actualAlignmentGapAnalysisSamples":gap,"conditionalLocalEnergyValleyLogRatio":valley,"conditionalRelativeVoicingPeriodReset":reset,"conditionalUncalibratedBoundaryScore":score,"wordBoundaryTruthEstablished":false}))
}
fn stress(frames:&FrameSeries,units:&[Unit],stress:Option<&[u8]>)->(f64,Value){
 let Some(pattern)=stress.filter(|v|v.len()==units.len())else{return(0.,Value::Null);};
 let mut primary=Vec::new();let mut weak=Vec::new();
 for(unit,&label)in units.iter().zip(pattern){if !matches!(label,0|1|2){continue;}
  let energy=mean(window(frames,unit.start,unit.end).iter().map(|v|v.log_energy));
  if let Some(e)=energy{if label==1{primary.push(e);}else if label==0{weak.push(e);}}
 }
 let difference=mean(primary.iter().copied()).zip(mean(weak.iter().copied())).map(|(a,b)|a-b);
 let score=difference.unwrap_or(0.).clamp(-1.5,1.5)as f64*0.12;
 (score,json!({"actualOriginalDictionaryStressPattern":pattern,"actualPrimaryVowelEnergyObservationCount":primary.len(),"actualUnstressedVowelEnergyObservationCount":weak.len(),"conditionalRelativePrimaryEnergyLogRatio":difference,"conditionalUncalibratedStressScore":score,"lexicalStressOrWordTruthEstablished":false}))
}
fn path_to_value(path:Path,acoustic_index:usize,acoustic:&Alternative,clock:Option<&super::source_profile::PrefixClock>)->Option<Value>{
 let mut words=Vec::new();let mut current=path.last.as_ref().map(Arc::as_ref);while let Some(node)=current{words.push(&node.reading);current=node.previous.as_ref().map(Arc::as_ref);}words.reverse();
 let text=words.iter().map(|w|w.word.as_str()).collect::<Vec<_>>().join(" ");if text.is_empty(){return None;}
 let mut at=0usize;let rows=words.into_iter().map(|w|{let start=at;let end=start+w.word.len();at=end+1;json!({"actualOriginalCandidateByteSpan":[start,end],"word":w.word,"sourceLexicalMode":w.mode,"actualObservedAcousticTokenOrdinalRange":[w.token_start,w.token_end],"conditionalObservedAnalysisSampleRange":[w.source_start,w.source_end],"conditionalOriginalAcceptedPcmFrameClock":clock.and_then(|c|c.map(w.source_start,w.source_end)),"actualOriginalPhoneSequenceSha256":scorer::sha256(w.source_phone_sequence.as_bytes()),"actualExactPronunciationAlternativeCount":w.exact_pronunciation_alternative_count,"actualObservedDelimiterOrdinalsJoinedWithinWord":w.removed_boundaries,"conditionalBoundaryEvidence":w.boundary,"conditionalOriginalStressAlignment":w.stress})}).collect::<Vec<_>>();
 Some(json!({"conditionalExactSourceLexicalCandidate":text,"actualCandidateSha256":scorer::sha256(text.as_bytes()),"actualOriginalAcousticAlternativeIndex":acoustic_index,"actualOriginalRetainedAcousticLogMass":acoustic.log_mass,"conditionalSourceLexicalPriorOrdering":path.lexical_score,"conditionalSourceBoundaryOrdering":path.boundary_score,"conditionalSourceRelativeStressOrdering":path.stress_score,"conditionalCombinedSourceOrdering":path.score(),"actualExactOriginalLexicalReadings":rows,"speechRecognitionAcquired":false,"ownerIntentEstablished":false}))
}
fn push(frontier:&mut Vec<Path>,candidate:Path,width:usize,pruned:&mut u64){
 frontier.push(candidate);if frontier.len()>width{frontier.sort_by(|a,b|b.score().total_cmp(&a.score()).then(a.word_count.cmp(&b.word_count)));frontier.pop();*pruned=pruned.saturating_add(1);}
}
impl Snapshot {
 pub(super) fn source_work_reservation(&self,memory:u64)->u64{
  let observed=self.paths.iter().map(|p|p.tokens.len()as u64).fold(0u64,u64::saturating_add);
  let estimated=observed.saturating_mul(self.model.spec.beam_width as u64).saturating_mul(4).max(2048);
  estimated.min(memory.checked_div(96).unwrap_or(0).max(1))
 }
 pub(super) fn with_clock(mut self,clock:super::source_profile::PrefixClock)->Self{self.clock=Some(clock);self}
 pub(crate) fn matches_observation(&self,source:&Value)->bool{
  source["actualScoredAnalysisFrames"].as_u64()==Some(self.through)&&source["actualRetainedBeamAlternatives"].as_array().is_some_and(|rows|rows.len()==self.paths.len()&&rows.iter().zip(self.paths.iter()).all(|(r,p)|r["actualRetainedAcousticTokenSequence"]==json!(p.tokens)&&r["actualRetainedBeamLogMass"].as_f64()==Some(p.log_mass)&&r["conditionalBestAlignmentAnalysisSampleSpans"].as_array().is_some_and(|spans|spans.len()==p.spans.len()&&spans.iter().zip(&p.spans).all(|(a,b)|a["token"]==b.token&&a["startSample"]==b.start_sample&&a["endSample"]==b.end_sample)) ))
 }
 pub fn compose(&self,finalized:bool,work:u64,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
  let mut remaining=work;let mut pruned=0u64;let mut rows=Vec::new();let mut unresolved=Vec::new();let mut complete=true;let mut output_bytes=0u64;let mut deferred_output=0u64;
  let vocabulary=&self.model.spec.vocabulary;let prior=&self.model.spec.lexical_prior;
  let mut prefix_cache=BTreeMap::<String,(bool,Vec<(String,Option<Vec<u8>>)> )>::new();let mut prefix_bytes=0u64;let mut prefix_reuses=0u64;
  let prior_mass=prior.values().map(|n|*n as f64).sum::<f64>()+prior.len()as f64+1.;
  let resident=(self.frames.len()as u64).saturating_mul(64).saturating_add(self.paths.iter().map(|p|p.tokens.len()as u64*40).sum::<u64>());
  if resident>=memory/2{return Ok(json!({"schema":"asterion.control.native-source-phonetic-lexical-lattice/1","completeSourceSearch":false,"actualWork":0,"conditionalLexicalAlternatives":[],"actualResourceBlocked":true,"activationAuthorized":false}));}
  for (index,acoustic) in self.paths.iter().enumerate(){check(cancel)?;
   let Some(units)=units(acoustic,vocabulary,finalized)else{complete=false;unresolved.push(index);continue;};
   let per_path=remaining/(self.paths.len()-index)as u64;let initial=remaining;let mut used=0u64;
   let search_memory=memory.saturating_sub(resident).saturating_sub(memory/16).saturating_sub(output_bytes.saturating_mul(2));
   let width=(self.model.spec.beam_width).min((search_memory/(units.len()as u64+1)/2048).max(1)as usize).max(1);
   let mut agenda=vec![Vec::<Path>::new();units.len()+1];let mut words=BTreeMap::<(usize,usize),Vec<(String,Option<Vec<u8>>)>>::new();let mut boundaries=BTreeMap::new();
   agenda[0].push(Path{last:None,lexical_score:0.,boundary_score:0.,stress_score:0.,word_count:0});let before_pruned=pruned;
   for start in 0..units.len(){check(cancel)?;if agenda[start].is_empty(){continue;}if used>=per_path{complete=false;break;}
    let phone=phonetic_units::is_phone(units[start].symbol);let mut sequence=String::new();let mut options=Vec::new();
    if phone{
      for end in start+1..=units.len(){if !phonetic_units::is_phone(units[end-1].symbol)||used>=per_path{if used>=per_path{complete=false;}break;}sequence.push(units[end-1].symbol);used+=1;
       let(reachable,exact)=if let Some(row)=prefix_cache.get(&sequence){prefix_reuses=prefix_reuses.saturating_add(1);row.clone()}else{
        let row=phonetic_units::source_phone_prefix(&sequence)?;let charge=sequence.len()as u64+256+row.1.iter().map(|(word,stress)|word.len()as u64+stress.as_ref().map_or(0,|v|v.len()as u64)+96).sum::<u64>();
        if prefix_bytes.saturating_add(charge)<=memory/16{prefix_bytes=prefix_bytes.saturating_add(charge);prefix_cache.insert(sequence.clone(),row.clone());}row
       };if !reachable{break;}if !exact.is_empty(){words.insert((start,end),exact);options.push(end);}
      }
    }else{
      let mut end=start;while end<units.len()&&!phonetic_units::is_phone(units[end].symbol)&&(end==start||units[end].boundary_before.is_empty()){sequence.push(units[end].symbol);end+=1;}
      if !sequence.is_empty(){words.insert((start,end),vec![(sequence,None)]);options.push(end);used+=1;}
    }
    let paths=std::mem::take(&mut agenda[start]);let (split_score,split_receipt)=boundaries.entry(start).or_insert_with(||boundary(&self.frames,&units,start)).clone();
    for end in options{
      let exact=words.remove(&(start,end)).unwrap_or_default();let count=exact.len();
      let omitted_delimiters=units[start+1..end].iter().flat_map(|u|u.boundary_before.iter().copied()).collect::<Vec<_>>();let removed=(omitted_delimiters.len()as f64)*1.4;
      let symbols=units[start..end].iter().map(|u|u.symbol).collect::<String>();
      for (word,pattern) in exact{
       let (stress_score,stress_receipt)=stress(&self.frames,&units[start..end],pattern.as_deref());
       // A smoothed source prior ranks exact alternatives without excluding
       // dictionary words absent from acoustic fit. Word-count normalization
       // avoids preferring many tiny homophones merely by their count.
       let lexical=((prior.get(&word).copied().unwrap_or(0)as f64+1.)/prior_mass).ln()*0.13;
       let reading=Reading{word,mode:if phone{"exact-original-source-phone-variant"}else{"literal-original-grapheme-path"},token_start:units[start].ordinal,token_end:units[end-1].ordinal+1,source_start:units[start].start,source_end:units[end-1].end,source_phone_sequence:symbols.clone(),exact_pronunciation_alternative_count:count,removed_boundaries:omitted_delimiters.clone(),boundary:split_receipt.clone(),stress:stress_receipt};
       for path in &paths{if used>=per_path{complete=false;break;}used+=1;let candidate=Path{last:Some(Arc::new(Node{previous:path.last.clone(),reading:reading.clone()})),lexical_score:path.lexical_score+lexical,boundary_score:path.boundary_score+split_score-removed,stress_score:path.stress_score+stress_score,word_count:path.word_count+1};push(&mut agenda[end],candidate,width,&mut pruned);}
       if used>=per_path{break;}
      }
      if used>=per_path{complete=false;break;}
    }
   }
   remaining=initial.saturating_sub(used.min(per_path));if pruned!=before_pruned{complete=false;}
   let paths=std::mem::take(&mut agenda[units.len()]);if paths.is_empty(){complete=false;unresolved.push(index);}
   for row in paths.into_iter().filter_map(|p|path_to_value(p,index,acoustic,self.clock.as_ref())){
      let bytes=row.to_string().len()as u64;if output_bytes.saturating_add(bytes)>memory/4{deferred_output+=1;complete=false;continue;}output_bytes+=bytes;rows.push(row);
   }
  }
  rows.sort_by(|a,b|{let x=a["conditionalCombinedSourceOrdering"].as_f64().unwrap_or(f64::NEG_INFINITY)+a["actualOriginalRetainedAcousticLogMass"].as_f64().unwrap_or(f64::NEG_INFINITY);let y=b["conditionalCombinedSourceOrdering"].as_f64().unwrap_or(f64::NEG_INFINITY)+b["actualOriginalRetainedAcousticLogMass"].as_f64().unwrap_or(f64::NEG_INFINITY);y.total_cmp(&x).then_with(||a["conditionalExactSourceLexicalCandidate"].as_str().cmp(&b["conditionalExactSourceLexicalCandidate"].as_str()))});
  // Source rows never claim the acoustic path's spelling is a recognized
  // utterance. Preserve ambiguity from retained paths and bounded search.
  Ok(json!({"schema":"asterion.control.native-source-phonetic-lexical-lattice/1","actualSourceAcousticPathCount":self.paths.len(),"actualObservedNativeAnalysisFrameCount":self.through,"actualCurrentAggregateAcousticFrames":self.frames.len(),"actualSharedImmutableAcousticFeatureBlocks":self.frames.blocks.len(),"actualExactOriginalDictionaryPrefixReuses":prefix_reuses,"actualRetainedOriginalDictionaryPrefixBytes":prefix_bytes,"conditionalLexicalAlternatives":rows,"actualUnresolvedAcousticPathIndices":unresolved,"actualPrunedCompetingLexicalPaths":pruned,"actualDeferredOutputForMemory":deferred_output,"completeSourceSearch":complete,"actualWork":work-remaining,"conditionalOrderingNotCalibratedProbability":true,"allSourcePhoneSymbolsRetainedWithoutLexicalEdits":true,"unfinishedTrailingPhoneSequenceNotUsedForSemanticInput":!finalized,"recognitionAcquired":false,"activationAuthorized":false,"rawAudioRetained":false}))
 }
}
