//! Discover source-qualified, dimensionally compatible linear conservation
//! candidates from original time series. Observed conservation is a
//! hypothesis, not a purported causal or universal physical law.
use super::*;
#[derive(Clone)]pub(super) struct Invariants{pub basis:Vec<Vec<i32>>,pub projection:Vec<Vec<f64>>,pub evidence:Value}
fn gcd(mut a:i32,mut b:i32)->i32{a=a.abs();b=b.abs();while b!=0{let r=a%b;a=b;b=r;}a}
fn candidates(states:&[Variable])->Vec<Vec<i32>>{
 fn recurse(n:usize,current:&mut Vec<i32>,out:&mut Vec<Vec<i32>>){if current.len()==n{if current.iter().filter(|x|**x!=0).count()>=2&&current.iter().find(|x|**x!=0).is_some_and(|x|*x>0)&&current.iter().fold(0,|a,b|gcd(a,*b))==1{out.push(current.clone());}return;}for value in -4..=4{current.push(value);recurse(n,current,out);current.pop();}}
 let mut out=vec![];recurse(states.len(),&mut vec![],&mut out);out.retain(|a|{let dims=a.iter().zip(states).filter(|(weight,_)|**weight!=0).map(|(_,s)|&s.dimensions).collect::<Vec<_>>();dims.windows(2).all(|w|w[0]==w[1])});out
}
fn residue(coefficient:&[i32],states:&[Variable],trajectory:&Trajectory)->Option<(f64,f64)>{
 let initial=&trajectory.samples[0];let mut sum=0.;let mut max=0.0f64;let mut count=0;for row in trajectory.samples.iter().skip(1){
  let delta=coefficient.iter().zip(states).map(|(a,s)|*a as f64*(row.state[&s.name]-initial.state[&s.name])).sum::<f64>();
  let variance=coefficient.iter().zip(states).map(|(a,s)|(*a as f64).powi(2)*(row.standard_deviations[&s.name].powi(2)+initial.standard_deviations[&s.name].powi(2))).sum::<f64>();
  if variance<=0.||!finite(variance){return None;}sum+=delta*delta/variance;max=max.max(delta.abs());count+=1;
 }let mean=sum/count as f64;finite(mean).then_some((mean,max))
}
fn excited(coefficient:&[i32],states:&[Variable],trajectories:&[Trajectory])->bool{
 coefficient.iter().zip(states).filter(|(a,_)|**a!=0).all(|(_,state)|trajectories.iter().any(|t|{let(min,max,sigma)=t.samples.iter().fold((f64::INFINITY,f64::NEG_INFINITY,0.0f64),|(lo,hi,s),row|(lo.min(row.state[&state.name]),hi.max(row.state[&state.name]),s.max(row.standard_deviations[&state.name])));max-min>8.*sigma}))
}
pub(super) fn discover(states:&[Variable],construction:&[Trajectory],selection:&[Trajectory])->Option<Invariants>{
 if states.len()<2||construction.len()<3||selection.is_empty(){return None;}
 let mut scored=vec![];for a in candidates(states){if !excited(&a,states,construction){continue;}
  let Some(training)=construction.iter().map(|t|residue(&a,states,t)).collect::<Option<Vec<_>>>()else{continue;};let Some(held)=selection.iter().map(|t|residue(&a,states,t)).collect::<Option<Vec<_>>>()else{continue;};
  // Every source group independently supports the candidate; shared
  // initial-state uncertainty is not mistaken for independent time samples.
  if training.iter().chain(&held).any(|(mse,_)|*mse>1.5){continue;}
  let worst=training.iter().chain(&held).map(|(mse,_)|*mse).fold(0.0,f64::max);let complexity=a.iter().map(|x|x.unsigned_abs()as usize).sum::<usize>();
  scored.push((complexity,worst,a,training,held));
 }
 scored.sort_by(|a,b|a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));let mut orthogonal=Vec::<Vec<f64>>::new();let mut basis=vec![];let mut evidence=vec![];
 for(_,_,a,train,held)in scored{let mut vector=a.iter().map(|x|*x as f64).collect::<Vec<_>>();for q in &orthogonal{let coefficient=dot(&vector,q);for(v,q)in vector.iter_mut().zip(q){*v-=coefficient*q;}}let norm=dot(&vector,&vector).sqrt();if norm<1e-8{continue;}for v in &mut vector{*v/=norm;}orthogonal.push(vector);basis.push(a.clone());
  let terms=a.iter().zip(states).filter(|(a,_)|**a!=0).map(|(a,s)|json!({"state":s.name,"coefficient":a,"dimensions":s.dimensions})).collect::<Vec<_>>();
  evidence.push(json!({"terms":terms,"constructionTrajectoryResiduals":construction.iter().zip(train).map(|(t,(mse,max))|json!({"sourceRoot":t.source_root,"normalizedMeanSquaredDrift":mse,"maximumAbsoluteDrift":max})).collect::<Vec<_>>(),"heldConstructionTrajectoryResiduals":selection.iter().zip(held).map(|(t,(mse,max))|json!({"sourceRoot":t.source_root,"normalizedMeanSquaredDrift":mse,"maximumAbsoluteDrift":max})).collect::<Vec<_>>() }));
 }
 if basis.is_empty(){return None;}let n=states.len();let projection=(0..n).map(|i|(0..n).map(|j|(if i==j{1.}else{0.})-orthogonal.iter().map(|q|q[i]*q[j]).sum::<f64>()).collect::<Vec<_>>()).collect::<Vec<_>>();
 Some(Invariants{basis,projection,evidence:json!({"sourceConsistentConservationCandidates":evidence,"dimensionallyCompatibleStateTerms":true,"trajectoryDisjointSupport":true,"physicalConservationProven":false,"projectionMethod":"orthogonal nullspace projection of candidate conserved linear state combinations"})})
}
pub(super) fn drift(states:&[Variable],basis:&[Vec<i32>],trace:&[State])->f64{
 if trace.is_empty(){return 0.;}let initial=&trace[0];let mut maximum=0.0f64;for a in basis{let scale=a.iter().zip(states).map(|(weight,state)|(*weight as f64).abs()*(state.maximum-state.minimum)).sum::<f64>();if scale<=0.{continue;}for row in trace.iter().skip(1){let change=a.iter().zip(states).map(|(weight,state)|*weight as f64*(row[&state.name]-initial[&state.name])).sum::<f64>();maximum=maximum.max(change.abs()/scale);}}maximum
}
