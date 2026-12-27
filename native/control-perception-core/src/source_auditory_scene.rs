//! Hierarchical acoustic structure over the existing original PCM observer.
//! Uses its already computed coarse windows, not a second detector or model.
//! Episode recurrence is a conditional similarity of broad nonverbal source
//! features; distinct physical sound sources, speaker identity, music/melody
//! and meaningful action are never reconstructed.
use super::*;
#[derive(Clone)]struct Episode{a:usize,b:usize,fit:[f64;7],held:[f64;7],fit_ranges:Vec<[usize;2]>,held_ranges:Vec<[usize;2]>,kind:String}
fn features(rows:&[&AcousticWindow],baseline:f64)->[f64;7]{
 let mut v=[0.;7];let count=rows.len().max(1)as f64;let level=rows.iter().map(|r|r.level).sum::<f64>()/count;
 v[0]=((level-baseline)/36.).clamp(-1.,1.);
 v[1]=(rows.iter().map(|r|(r.level-level).powi(2)).sum::<f64>()/count).sqrt().min(18.)/18.;
 for r in rows{for i in 0..3{v[2+i]+=r.broad[i]/count;}v[5]+=r.flux/count;v[6]+=r.crossing/count;}v
}
fn distance(a:[f64;7],b:[f64;7])->f64{let w=[0.6,0.9,1.3,1.3,1.3,0.9,0.8];(a.iter().zip(b).zip(w).map(|((&x,y),w)|(x-y).powi(2)*w).sum::<f64>()/7.).sqrt()}
fn channel_summary(bytes:&[u8],channels:usize,ranges:&[[usize;2]],stride:usize)->Value{
 if channels<2{return Value::Null;}let mut n=0usize;let mut sums=vec![0.;channels];let mut power=vec![0.;channels];let mut pair=vec![vec![0.;channels];channels];
 for &[a,b]in ranges{for i in (a..b).step_by(stride.max(1)){if n>=4096{break;}let mut x=[0.;8];for k in 0..channels{let at=(i*channels+k)*2;x[k]=i16::from_le_bytes([bytes[at],bytes[at+1]])as f64/32768.;sums[k]+=x[k];power[k]+=x[k]*x[k];}for k in 0..channels{for l in k+1..channels{pair[k][l]+=x[k]*x[l];}}n+=1;}}
 if n<32{return Value::Null;}let n0=n as f64;let variance=(0..channels).map(|k|(power[k]/n0-(sums[k]/n0).powi(2)).max(0.)).collect::<Vec<_>>();let total=variance.iter().sum::<f64>().max(1e-12);let mut correlations=Vec::new();
 for k in 0..channels{for l in k+1..channels{let denom=(variance[k]*variance[l]).sqrt();if denom>1e-8{let c=((pair[k][l]/n0-sums[k]*sums[l]/(n0*n0))/denom).clamp(-1.,1.);correlations.push(json!({"actualOriginalChannelIndices":[k,l],"actualSameClockCenteredCorrelation":c}));}}}
 json!({"actualSourceFrameSampleCount":n,"actualRelativeChannelEnergy":variance.iter().map(|v|v/total).collect::<Vec<_>>(),"actualChannelPairCorrelations":correlations,"physicalSourceLocationOrChannelSeparationEstablished":false})
}
pub(super) fn analyze(rows:&[AcousticWindow],events:&[Value],bytes:&[u8],rate:u64,channels:usize,pin:&str,start:Option<i64>,baseline:f64,c:&AtomicBool)->R<Value>{
 if rows.len()<12{return Ok(Value::Null);}
 // Existing measured change events and sustained broad-feature
 // differences delineate longer episodes. Avoid over-segmenting overlapping
 // 25-ms windows by comparing separated source windows only.
 let event_points=events.iter().filter_map(|e|e["actualOriginalSampleRange"][0].as_u64()).map(|v|v as usize).collect::<BTreeSet<_>>();
 let mut boundaries=vec![0usize];let mut previous=0usize;let step=((rate as usize/100).max(1)/(rows[1].start-rows[0].start).max(1)).max(3);let minimum=(rate as usize*180/1000).max(1);
 for i in (step..rows.len().saturating_sub(step)).step_by(step){check(c)?;if rows[i].start.saturating_sub(rows[previous].start)<minimum{continue;}
  let left=rows[i-step..i].iter().collect::<Vec<_>>();let right=rows[i..i+step].iter().collect::<Vec<_>>();let delta=distance(features(&left,baseline),features(&right,baseline));
  let event_near=event_points.range(rows[i].start.saturating_sub(rate as usize/20)..=rows[i].end.saturating_add(rate as usize/20)).next().is_some();
  if (delta>0.19&&(event_near||delta>0.31))||rows[i].start.saturating_sub(rows[previous].start)>rate as usize*6{boundaries.push(i);previous=i;if boundaries.len()>=64{break;}}
 }
 boundaries.push(rows.len());let mut episodes=Vec::<Episode>::new();
 for pair in boundaries.windows(2){check(c)?;let ix=pair[0];let end=pair[1];if end<=ix+step*2{continue;}
  let a=rows[ix].start;let b=if end<rows.len(){rows[end].start}else{rows[end-1].end};let mut fit=Vec::new();let mut held=Vec::new();let mut last=a;let mut n=0;
  // Actual non-overlapping source windows assigned before fitting. No
  // adjacent overlapping measurement can count as independent held evidence.
  for r in rows[ix..end].iter().filter(|r|r.end<=b){if r.start<last{continue;}last=r.end;if n%2==0{fit.push(r);}else{held.push(r);}n+=1;}
  if fit.len()<2||held.len()<2{continue;}
  let ft=features(&fit,baseline);let ht=features(&held,baseline);let kind=if ft[0]< -0.22&&ht[0]< -0.22{"relatively-low-energy-source-interval"}else if ft[1]<0.16&&ht[1]<0.16&&ft[5]<0.12&&ht[5]<0.12{"relatively-sustained-coarse-source-texture"}else{"changing-coarse-acoustic-source-texture"};
  episodes.push(Episode{a,b,fit:ft,held:ht,fit_ranges:fit.iter().map(|r|[r.start,r.end]).collect(),held_ranges:held.iter().map(|r|[r.start,r.end]).collect(),kind:kind.into()});
 }
 let mut observations=Vec::new();for(i,e)in episodes.iter().enumerate(){check(c)?;let range=&bytes[e.a*channels*2..e.b*channels*2];let refs=|rs:&[[usize;2]]|rs.iter().take(24).map(|[a,b]|json!({"actualSourceSampleRange":[a,b],"actualSourceSampleRangePcmSha256":sha(&bytes[a*channels*2..b*channels*2])})).collect::<Vec<_>>();
  let fit_channel=channel_summary(bytes,channels,&e.fit_ranges,rate.div_ceil(8000)as usize);let held_channel=channel_summary(bytes,channels,&e.held_ranges,rate.div_ceil(8000)as usize);
  observations.push(json!({"actualAuditoryEpisodeOrdinal":i,"actualOriginalSampleRange":[e.a,e.b],"actualSourceSampleRangePcmSha256":sha(range),"relativeSourcePresentationIntervalUs":[sample_time(0,e.a,rate)?,sample_time(0,e.b,rate)?],"actualSourcePresentationIntervalUs":if let Some(s)=start{json!([sample_time(s,e.a,rate)?,sample_time(s,e.b,rate)?])}else{Value::Null},"conditionalMeasuredAcousticTexture":e.kind,"actualFitCoarseFeatureVector":e.fit,"actualHeldCoarseFeatureVector":e.held,"actualFitWindowCount":e.fit_ranges.len(),"actualHeldWindowCount":e.held_ranges.len(),"actualNonoverlappingFitWindowRefs":refs(&e.fit_ranges),"actualNonoverlappingHeldWindowRefs":refs(&e.held_ranges),"actualIndependentChannelFitSummary":fit_channel,"actualIndependentChannelHeldSummary":held_channel,"physicalSoundOrMusicIdentityEstablished":false}));
 }
 let mut comparisons=Vec::new();for(a,x)in episodes.iter().enumerate(){check(c)?;let mut ranked=episodes.iter().enumerate().filter(|(i,y)|*i!=a&&(x.b<=y.a||y.b<=x.a)).map(|(i,y)|(distance(x.fit,y.fit),i)).collect::<Vec<_>>();ranked.sort_by(|a,b|a.0.total_cmp(&b.0));if ranked.len()<2{continue;}
  let(top,b)=ranked[0];let second=ranked[1];let held=distance(x.held,episodes[b].held);let held_second=ranked.iter().skip(1).map(|(_,i)|distance(x.held,episodes[*i].held)).fold(f64::INFINITY,f64::min);
  let reciprocal=episodes.iter().enumerate().filter(|(i,y)|*i!=b&&(episodes[b].b<=y.a||y.b<=episodes[b].a)).map(|(i,y)|(distance(episodes[b].fit,y.fit),i)).min_by(|a,b|a.0.total_cmp(&b.0)).is_some_and(|(_,i)|i==a);
  let fit_diff=second.0-top;let held_diff=held_second-held;let coherent=reciprocal&&top<0.24&&held<0.24&&fit_diff>0.025&&held_diff>0.025;
  comparisons.push(json!({"actualQueryEpisodeOrdinal":a,"actualLeadingFitSelectedEpisodeOrdinal":b,"actualAlternativeFitEpisodeOrdinals":ranked.iter().skip(1).take(4).map(|r|r.1).collect::<Vec<_>>(),"actualLeadingFitDistance":top,"actualDistinctAlternativeFitDistance":second.0,"actualHeldDistanceToFrozenLeadingEpisode":held,"actualHeldBestDistinctAlternativeDistance":held_second,"actualReciprocalFitLeadingAssociation":reciprocal,"conditionalSourceTextureRecurrenceSupported":coherent,"fitRankingFrozenBeforeHeldComparison":true,"physicalSoundSourceIdentityEstablished":false}));
 }
 let mut temporal=Vec::new();for i in 1..episodes.len(){let a=&episodes[i-1];let b=&episodes[i];temporal.push(json!({"actualEarlierAndLaterEpisodeOrdinals":[i-1,i],"actualOriginalSourceIntervalGapFrames":b.a.saturating_sub(a.b),"actualHeldBroadFeatureDistance":distance(a.held,b.held),"actualConditionalAcousticTextureTransition":[a.kind,b.kind],"unobservedSoundCauseOrSpeakerNotInferred":true}));}
 Ok(json!({"schema":"asterion.control.original-source-auditory-scene-structure/1","actualOriginalPcm16Sha256":pin,"actualOriginalSampleRateHz":rate,"actualOriginalChannelCount":channels,"actualOriginalSourceSampleFrameCount":bytes.len()/(channels*2),"actualFeatureBasis":["relative-broadband-level","broadband-variation","coarse-low-mid-high-energy","coarse-spectral-change","relative-zero-crossing"],"actualEpisodeObservations":observations,"actualSourceDisjointEpisodeRecurrenceComparisons":comparisons,"actualOrderedEpisodeTransitions":temporal,"actualFeatureFitHeldWithinOriginalSourceNotIndependentPhysicalSources":true,"musicMelodySoundSourceOrSpeechIdentityEstablished":false,"rawAudioReconstructedOrRetained":false}))
}
