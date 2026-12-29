//! Reusable native change-point discovery for a contiguous observed
//! multivariate source trajectory. Coordinates are supplied by the actual
//! observer, with explicit scale/quantization. Segments are candidate
//! approximately stationary signal regimes, never physical-event labels.
//! Additive weighted residuals and empirical complexity cost give a
//! productive objective without per-domain transition templates.
use serde_json::{json,Value};
use std::sync::atomic::{AtomicBool,Ordering};

#[derive(Clone)]
pub(crate) struct Sample{pub(crate) start:i64,pub(crate) end:i64,pub(crate) weight:f64,pub(crate) coordinates:Vec<f64>}
#[derive(Clone)]
pub(crate) struct Segment{
 pub(crate) first:usize,pub(crate) end:usize,pub(crate) weight:f64,
 pub(crate) mean:Vec<f64>,pub(crate) residual:f64,pub(crate) boundary_margin:Option<f64>
}
pub(crate) struct Segmentation{
 pub(crate) segments:Vec<Segment>,pub(crate) processed:usize,pub(crate) penalty:f64,
 pub(crate) empirical_adjacent_merge_noise:f64,pub(crate) quantum:f64,pub(crate) evaluated:u64,pub(crate) pruned:u64,
 pub(crate) optimum:f64
}
struct Prefix{weight:Vec<f64>,square:Vec<f64>,sum:Vec<Vec<f64>>}
impl Prefix{
 fn cost(&self,a:usize,b:usize)->f64{
  let w=self.weight[b]-self.weight[a];if w<=0.{return f64::INFINITY;}
  let means=self.sum[b].iter().zip(&self.sum[a]).map(|(x,y)|(x-y).powi(2)/w).sum::<f64>();
  // Floating roundoff at an exactly stationary segment is not evidence
  // of negative dispersion. Differences smaller than precision are zero.
  (self.square[b]-self.square[a]-means).max(0.)
 }
 fn mean(&self,a:usize,b:usize)->Vec<f64>{let w=self.weight[b]-self.weight[a];self.sum[b].iter().zip(&self.sum[a]).map(|(x,y)|(x-y)/w).collect()}
}
fn cancelled(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native source signal episode discovery".into())}else{Ok(())}}
/// Exact squared distance of common source-coordinate embeddings.
pub(crate) fn distance(a:&[f64],b:&[f64])->Option<f64>{if a.len()!=b.len()||a.is_empty(){return None;}let d=a.iter().zip(b).map(|(x,y)|(x-y).powi(2)).sum::<f64>();d.is_finite().then_some(d)}
/// Dynamic programming with additive-residual pruning. Only completed
/// prefixes are returned if work is exhausted; a missing interval is
/// never filled as silence, interpolation, or an inferred stable regime.
pub(crate) fn segment(samples:&[Sample],quantum:f64,work:&mut u64,c:&AtomicBool)->Result<Option<Segmentation>,String>{
 if samples.is_empty()||!quantum.is_finite()||quantum<=0.{return Ok(None);}
 let dimensions=samples[0].coordinates.len();if dimensions==0{return Ok(None);}
 let(mut prefix,mut local_noise)=(Prefix{weight:vec![0.],square:vec![0.],sum:vec![vec![0.;dimensions]]},Vec::new());
 let mut previous:Option<&Sample>=None;
 for sample in samples{
  cancelled(c)?;if *work==0{break;}*work-=1;
  if sample.start>=sample.end||!sample.weight.is_finite()||sample.weight<=0.||sample.coordinates.len()!=dimensions||sample.coordinates.iter().any(|v|!v.is_finite()){break;}
  if let Some(p)=previous{if p.end!=sample.start{break;}let Some(d)=distance(&sample.coordinates,&p.coordinates)else{break;};let w=p.weight*sample.weight/(p.weight+sample.weight);local_noise.push(d*w);}
  let w=prefix.weight.last().copied().unwrap_or(0.)+sample.weight;
  let sq=prefix.square.last().copied().unwrap_or(0.)+sample.weight*sample.coordinates.iter().map(|v|v*v).sum::<f64>();
  let row=prefix.sum.last().unwrap().iter().zip(&sample.coordinates).map(|(a,b)|a+sample.weight*b).collect::<Vec<_>>();
  if !w.is_finite()||!sq.is_finite()||row.iter().any(|v|!v.is_finite()){break;}
  prefix.weight.push(w);prefix.square.push(sq);prefix.sum.push(row);previous=Some(sample);
 }
 let n=prefix.weight.len()-1;if n==0{return Ok(None);}
 local_noise.sort_by(f64::total_cmp);let noise=local_noise.get(local_noise.len()/2).copied().unwrap_or(0.);
 // Two adjacent measurement groups contribute their exact observed
 // merge-residual proxy. Penalizing a new fitted regime by this empirical
 // cost times log sample count retains stationary structure only when
 // supported by the observed trajectory. This is not a statistical CI.
 let penalty=noise.max(quantum)*((n+1)as f64).ln();
 let mut dp=vec![f64::INFINITY;n+1];let mut back=vec![0usize;n+1];let mut margin=vec![None;n+1];dp[0]=-penalty;
 let(mut candidates,mut processed,mut evaluated,mut pruned)=(vec![0usize],0usize,0u64,0u64);
 for end in 1..=n{
  cancelled(c)?;let mut rows=Vec::with_capacity(candidates.len());let mut complete=true;
  for &start in &candidates{
   if *work==0{complete=false;break;}*work-=1;evaluated+=1;
   let cost=dp[start]+prefix.cost(start,end);if cost.is_finite(){rows.push((cost,start));}
  }
  if !complete||rows.is_empty(){break;}
  rows.sort_by(|a,b|a.0.total_cmp(&b.0).then_with(||a.1.cmp(&b.1)));
  dp[end]=rows[0].0+penalty;back[end]=rows[0].1;margin[end]=rows.get(1).map(|r|(r.0-rows[0].0).max(0.));
  // Weighted SSE is superadditive on adjacent intervals. A start whose
  // residual already exceeds the complete best prefix plus the boundary
  // tolerance cannot improve a downstream solution. Retain equality;
  // numerical ambiguity does not justify deleting alternatives.
  let epsilon=1e-10*(1.+dp[end].abs()+prefix.square[end].abs());
  let before=rows.len();candidates=rows.into_iter().filter(|(v,_)|*v<=dp[end]+epsilon).map(|(_,i)|i).collect();
  pruned=pruned.saturating_add((before-candidates.len())as u64);candidates.push(end);processed=end;
 }
 if processed==0{return Ok(None);}
 let mut segments=Vec::new();let mut end=processed;while end>0{let a=back[end];if a>=end{return Err("E_INVARIANT: nonprogressing native signal partition".into());}segments.push(Segment{first:a,end,weight:prefix.weight[end]-prefix.weight[a],mean:prefix.mean(a,end),residual:prefix.cost(a,end),boundary_margin:margin[end]});end=a;}segments.reverse();
 Ok(Some(Segmentation{segments,processed,penalty,empirical_adjacent_merge_noise:noise,quantum,evaluated,pruned,optimum:dp[processed]}))
}
impl Segmentation{
 pub(crate) fn receipt(&self,count:usize)->Value{json!({"schema":"asterion.control.native-multivariate-original-source-signal-partition/1","actualOriginalTrajectorySampleCount":count,"actualCompletedContiguousTrajectorySampleCount":self.processed,"actualDeferredOrDiscontinuousTrajectorySampleCount":count.saturating_sub(self.processed),"actualWeightedWithinRegimeResidualObjective":"sum weighted squared deviations from each regime mean plus empirical complexity penalty for each additional regime","actualEmpiricalAdjacentMergeResidualMedian":self.empirical_adjacent_merge_noise,"actualObserverCoordinateQuantizationResidualFloor":self.quantum,"actualPerRegimeComplexityPenalty":self.penalty,"actualCompletedPrefixObjective":self.optimum,"actualEvaluatedCandidateBoundaries":self.evaluated,"actualAdditiveResidualDominatedCandidateBoundaries":self.pruned,"actualSelectedBoundaryCompetingRetainedStartMargins":self.segments.iter().map(|s|s.boundary_margin).collect::<Vec<_>>(),"actualPartitionConditionalOnNativeObservedCoordinateTrajectory":true,"physicalEventOrIdentityEstablished":false})}
}
/// A local measured recurrence candidate compares like source feature
/// embeddings. Its tolerance comes from actual within-regime residuals and
/// adjacent merge-noise rather than a handcrafted sound-category table.
pub(crate) fn recurrence(a:&Segment,b:&Segment,noise:f64,quantum:f64)->Option<Value>{
 let d=distance(&a.mean,&b.mean)?;if a.weight<=0.||b.weight<=0.{return None;}
 let spread=(a.residual+b.residual)/(a.weight+b.weight);let tolerance=spread.max(noise/(a.weight.min(b.weight))).max(quantum);
 Some(json!({"actualMeasuredSourceCoordinateCentroidSquaredDistance":d,"actualPooledWithinRegimeWeightedResidual":spread,"actualEmpiricalConditionalRecurrenceTolerance":tolerance,"actualCompatibleSignalRegimeRecurrenceCandidate":d<=tolerance,"actualMatchingSignalDescriptorsNotPhysicalSoundIdentity":true}))
}
