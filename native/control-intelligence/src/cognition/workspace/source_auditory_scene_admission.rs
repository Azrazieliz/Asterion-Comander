//! Exact original-PCM auditory scene admission. This validates structural
//! and numerical receipts against the admitted native audiovisual source;
//! original PCM is not reconstructed and no sound type is asserted.
use super::*;
fn pin(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))}
fn range(v:&Value,n:u64)->Option<[u64;2]>{let r:[u64;2]=serde_json::from_value(v.clone()).ok()?;(r[0]<r[1]&&r[1]<=n).then_some(r)}
fn feature(v:&Value)->Option<[f64;7]>{let a:[f64;7]=serde_json::from_value(v.clone()).ok()?;(a.iter().all(|v|v.is_finite())&&(-1.0..=1.0).contains(&a[0])&&a[1..].iter().all(|x|(0.0..=1.00001).contains(x))).then_some(a)}
fn dist(a:[f64;7],b:[f64;7])->f64{let w=[0.6,0.9,1.3,1.3,1.3,0.9,0.8];(a.iter().zip(b).zip(w).map(|((&x,y),w)|(x-y).powi(2)*w).sum::<f64>()/7.).sqrt()}
fn approx(v:&Value,x:f64)->bool{v.as_f64().is_some_and(|v|(v-x).abs()<1e-8)}
pub(super) fn validated(a:&Value)->bool{
 let v=&a["actualNativeSourceAuditoryScene"];if v.is_null(){return true;}
 if v["schema"]!="asterion.control.original-source-auditory-scene-structure/1"||v["actualOriginalPcm16Sha256"]!=a["actualOriginalPcm16Sha256"]||v["actualOriginalSampleRateHz"]!=a["originalSampleRateHz"]||v["actualOriginalChannelCount"]!=a["originalInterleavedChannelCount"]||v["actualOriginalSourceSampleFrameCount"]!=a["actualOriginalSampleFrameCount"]||v["musicMelodySoundSourceOrSpeechIdentityEstablished"]!=false||v["rawAudioReconstructedOrRetained"]!=false{return false;}
 let(Some(n),Some(rate))=(a["actualOriginalSampleFrameCount"].as_u64(),a["originalSampleRateHz"].as_u64())else{return false;};if rate==0{return false;}
 let Some(episodes)=v["actualEpisodeObservations"].as_array().filter(|v|v.len()<=64)else{return false;};let mut last=0;let mut fs=Vec::new();let mut hs=Vec::new();
 for(i,e)in episodes.iter().enumerate(){let(Some(r),Some(f),Some(h))=(range(&e["actualOriginalSampleRange"],n),feature(&e["actualFitCoarseFeatureVector"]),feature(&e["actualHeldCoarseFeatureVector"]))else{return false;};
  if e["actualAuditoryEpisodeOrdinal"]!=i as u64||r[0]<last||!pin(&e["actualSourceSampleRangePcmSha256"])||e["physicalSoundOrMusicIdentityEstablished"]!=false{return false;}last=r[1];fs.push(f);hs.push(h);
  let millis=|n:u64|(n.saturating_mul(1_000_000)/rate)as i64;let times=[millis(r[0]),millis(r[1])];if e["relativeSourcePresentationIntervalUs"]!=json!(times){return false;}
  if let Some(start)=a["suppliedSourcePresentationStartUs"].as_i64(){if e["actualSourcePresentationIntervalUs"]!=json!([start.saturating_add(times[0]),start.saturating_add(times[1])]){return false;}}else if !e["actualSourcePresentationIntervalUs"].is_null(){return false;}
  let mut windows=Vec::new();for(key,count)in [("actualNonoverlappingFitWindowRefs","actualFitWindowCount"),("actualNonoverlappingHeldWindowRefs","actualHeldWindowCount")]{let Some(w)=e[key].as_array().filter(|v|v.len()>=2&&v.len()<=24)else{return false;};if e[count].as_u64().is_none_or(|x|x<w.len()as u64){return false;}for w in w{let Some(q)=range(&w["actualSourceSampleRange"],n)else{return false;};if q[0]<r[0]||q[1]>r[1]||!pin(&w["actualSourceSampleRangePcmSha256"]){return false;}windows.push(q);}}
  windows.sort();if windows.windows(2).any(|p|p[0][1]>p[1][0]){return false;}
 }
 let Some(comparisons)=v["actualSourceDisjointEpisodeRecurrenceComparisons"].as_array().filter(|v|v.len()<=64)else{return false;};
 for r in comparisons{let(Some(a),Some(b))=(r["actualQueryEpisodeOrdinal"].as_u64().and_then(|v|usize::try_from(v).ok()),r["actualLeadingFitSelectedEpisodeOrdinal"].as_u64().and_then(|v|usize::try_from(v).ok()))else{return false;};if a>=fs.len()||b>=fs.len()||a==b||fs.len()<3{return false;}
  let mut fit=(0..fs.len()).filter(|i|*i!=a).map(|i|(dist(fs[a],fs[i]),i)).collect::<Vec<_>>();fit.sort_by(|x,y|x.0.total_cmp(&y.0));if fit[0].1!=b{return false;}let second=fit[1].0;let held=dist(hs[a],hs[b]);let alternate=fit.iter().skip(1).map(|r|dist(hs[a],hs[r.1])).fold(f64::INFINITY,f64::min);let reciprocal=(0..fs.len()).filter(|i|*i!=b).map(|i|(dist(fs[b],fs[i]),i)).min_by(|x,y|x.0.total_cmp(&y.0)).is_some_and(|(_,i)|i==a);
  let supported=reciprocal&&fit[0].0<0.24&&held<0.24&&second-fit[0].0>0.025&&alternate-held>0.025;
  if !approx(&r["actualLeadingFitDistance"],fit[0].0)||!approx(&r["actualDistinctAlternativeFitDistance"],second)||!approx(&r["actualHeldDistanceToFrozenLeadingEpisode"],held)||!approx(&r["actualHeldBestDistinctAlternativeDistance"],alternate)||r["actualReciprocalFitLeadingAssociation"]!=reciprocal||r["conditionalSourceTextureRecurrenceSupported"]!=supported||r["fitRankingFrozenBeforeHeldComparison"]!=true||r["physicalSoundSourceIdentityEstablished"]!=false{return false;}
 }
 let Some(transitions)=v["actualOrderedEpisodeTransitions"].as_array().filter(|v|v.len()==episodes.len().saturating_sub(1))else{return false;};for(i,t)in transitions.iter().enumerate(){if t["actualEarlierAndLaterEpisodeOrdinals"]!=json!([i,i+1])||!approx(&t["actualHeldBroadFeatureDistance"],dist(hs[i],hs[i+1]))||t["unobservedSoundCauseOrSpeakerNotInferred"]!=true{return false;}}
 true
}
