//! Competing whole-scene correspondence across independently discovered
//! source epochs. A class name or overlap alone does not identify a role.
//! Use original same-raster patch coordinates, establish pairings in one
//! source sample, and check those same independently tracked anchor pairs
//! on later exact shared source samples. Missing tracks are not negatives.
use super::{check,Observation,R};
use serde_json::{json,Value};
use std::{collections::BTreeMap,sync::atomic::AtomicBool};
type Pt=[f64;2];
fn dist(a:Pt,b:Pt)->f64{(a[0]-b[0]).hypot(a[1]-b[1])}
fn sub(a:Pt,b:Pt)->Pt{[a[0]-b[0],a[1]-b[1]]}
fn spread(points:&[Pt],b:[f64;4],w:usize,h:usize)->f64{
 if points.len()<2{return 0.;}
 (0..2).map(|k|{let low=points.iter().map(|p|p[k]).fold(f64::INFINITY,f64::min);let high=points.iter().map(|p|p[k]).fold(f64::NEG_INFINITY,f64::max);(high-low)/((b[k+2]-b[k])*if k==0{w as f64}else{h as f64}).max(1.)}).fold(f64::INFINITY,f64::min)
}
#[derive(Clone,Copy)]struct Pair{a:u64,b:u64,delta:Pt,d:f64}
fn nearest(p:Pt,peers:&BTreeMap<u64,Pt>,radius:f64)->Option<(u64,f64)>{
 let mut best=None::<(u64,f64)>;let mut rival=f64::INFINITY;
 for(&id,&q)in peers{let d=dist(p,q);if d<best.map_or(f64::INFINITY,|x|x.1){if let Some((_,prior))=best{rival=prior;}best=Some((id,d));}else if d<rival{rival=d;}}
 let (id,d)=best?;(d<=radius&&(rival-d)>0.15).then_some((id,d))
}
fn paired(a:&Observation,b:&Observation,radius:f64)->Vec<Pair>{
 a.points.iter().filter_map(|(&i,&p)|{let(j,d)=nearest(p,&b.points,radius)?;let q=*b.points.get(&j)?;let(k,_)=nearest(q,&a.points,radius)?;(i==k).then_some(Pair{a:i,b:j,delta:sub(p,q),d})}).collect()
}
pub(super) struct AnchorEvidence{pub quality:f64,pub qualified:bool,pub actual:Value}
/// Fit on a single earlier shared source raster. A later source raster must
/// retain the same pairing of independently seeded anchor identities. Do not
/// count repeated pair samples as separately acquired independent identities.
pub(super) fn anchor_evidence(a:&BTreeMap<u64,Observation>,b:&BTreeMap<u64,Observation>,w:usize,h:usize,c:&AtomicBool)->R<AnchorEvidence>{
 let mut best:Option<(f64,bool,Value)>=None;
 let common=a.iter().filter_map(|(&n,l)|{let r=b.get(&n)?;(!l.points.is_empty()&&!r.points.is_empty()&&l.pin==r.pin).then_some((n,l,r))}).collect::<Vec<_>>();
 // The common source support is a finite set of actual paired samples. Use
 // the earliest source sample with enough distributed fit anchors. Do not
 // choose the fit sample retrospectively based on its withheld outcome.
 let mut chosen=None;
 for (i,&(n,l,r)) in common.iter().enumerate(){check(c)?;if i+1>=common.len(){break;}let min_extent=[(l.box_[2]-l.box_[0])*w as f64,(l.box_[3]-l.box_[1])*h as f64,(r.box_[2]-r.box_[0])*w as f64,(r.box_[3]-r.box_[1])*h as f64].into_iter().fold(f64::INFINITY,f64::min);let radius=(min_extent*0.08).clamp(2.0,5.0);let pairs=paired(l,r,radius);if pairs.len()<5{continue;}
  let lp=pairs.iter().filter_map(|p|l.points.get(&p.a).copied()).collect::<Vec<_>>();let rp=pairs.iter().filter_map(|p|r.points.get(&p.b).copied()).collect::<Vec<_>>();let cov=spread(&lp,l.box_,w,h).min(spread(&rp,r.box_,w,h));if cov<0.20{continue;}chosen=Some((i,n,l,r,radius,pairs,cov));break;}
 if let Some((i,n,l,r,radius,pairs,cov))=chosen{let mut views=Vec::new();let mut fit_pairs=Vec::new();let mut total_compared=0usize;let mut total_supported=0usize;let mut any_counter_frame=false;let mut distinct_good=BTreeMap::<(u64,u64),usize>::new();for p in &pairs{fit_pairs.push(json!({"firstAnchorId":p.a,"secondAnchorId":p.b,"firstOriginalSourcePixelXY":l.points[&p.a],"secondOriginalSourcePixelXY":r.points[&p.b],"initialActualPixelDistance":p.d}));}
  for &(ord,x,y) in common.iter().skip(i+1){check(c)?;let mut good=Vec::new();let mut compared=0usize;let mut lp=Vec::new();let mut rp=Vec::new();for p in &pairs{let(Some(&xp),Some(&yp))=(x.points.get(&p.a),y.points.get(&p.b))else{continue;};compared+=1;let separation=dist(xp,yp);let delta_change=dist(sub(xp,yp),p.delta);let consistent=separation<=radius+2.0&&delta_change<=radius.max(3.0);if consistent{*distinct_good.entry((p.a,p.b)).or_default()+=1;lp.push(xp);rp.push(yp);}good.push(json!({"firstAnchorId":p.a,"secondAnchorId":p.b,"actualFirstSourcePixelXY":xp,"actualSecondSourcePixelXY":yp,"actualPixelPairDistance":separation,"actualDifferenceFromEarlierAnchorDisplacement":delta_change,"actualEarlierEstablishedAnchorPairCompatible":consistent}));}
   let support=lp.len();let coverage=spread(&lp,x.box_,w,h).min(spread(&rp,y.box_,w,h));if compared>=4&&support*2<compared{any_counter_frame=true;}total_compared+=compared;total_supported+=support;views.push(json!({"actualLaterSharedSourceOrdinal":ord,"actualLaterSharedRasterSha256":x.pin,"actualHeldAnchorCoordinateComparisons":good,"actualHeldComparableAnchorPairCount":compared,"actualHeldSupportedAnchorPairCount":support,"actualHeldPairSpatialCoverage":coverage,"actualFirstSourceRoleBox":x.box_,"actualSecondSourceRoleBox":y.box_}));}
  let fit_fraction=pairs.len()as f64/l.points.len().max(r.points.len()).max(1)as f64;let support=total_supported as f64/total_compared.max(1)as f64;let held_good=views.iter().filter(|v|v["actualHeldSupportedAnchorPairCount"].as_u64().unwrap_or(0)>=4&&v["actualHeldPairSpatialCoverage"].as_f64().unwrap_or(0.)>=0.18).count();let qualified=held_good>=1&&distinct_good.len()>=4&&support>=0.72&&fit_fraction>=0.22&&!any_counter_frame;let quality=(fit_fraction*0.45+support*0.35+cov.min(1.)*0.20).clamp(0.,1.);
  best=Some((quality,qualified,json!({"actualFitOriginalSharedSourceOrdinal":n,"actualFitOriginalSharedRasterSha256":l.pin,"actualFitMatchingRadiusPixels":radius,"actualFitFirstAndSecondPatchCounts":[l.points.len(),r.points.len()],"actualFitFirstAndSecondSourceRoleBoxes":[l.box_,r.box_],"actualSourceRasterExtent":[w,h],"actualFirstFitSourcePatchPointInventory":l.points.iter().map(|(id,xy)|json!([id,xy])).collect::<Vec<_>>(),"actualSecondFitSourcePatchPointInventory":r.points.iter().map(|(id,xy)|json!([id,xy])).collect::<Vec<_>>(),"actualOriginalFitAnchorPairs":fit_pairs,"actualFitAnchorSymmetricCoverageFraction":fit_fraction,"actualFitAnchorSpatialCoverage":cov,"actualLaterSourceHeldAnchorViews":views,"actualDistinctHeldCompatibleAnchorPairCount":distinct_good.len(),"actualHeldAnchorConsistencyFraction":support,"actualCounterexampleFramePresent":any_counter_frame,"actualHeldSourceViewsUnusedForPairing":true,"conditionalSharedPixelTrajectorySupported":qualified,"sourcePatchTrajectoryNotPhysicalIdentityEstablished":true})));
 }
 let(quality,qualified,actual)=best.unwrap_or((0.,false,Value::Null));Ok(AnchorEvidence{quality,qualified,actual})
}
/// Exact maximum-weight optional one-to-one association. Every left node
/// has an unmatched alternative; no forced total correspondence. The
/// rectangular Hungarian solver is polynomial and keeps all real rivals.
/// Excluding a selected edge yields the best complete alternative explanation.
pub(super) struct Assignment{pub score:f64,pub pairs:Vec<(usize,usize)>}
pub(super) fn optimum(weights:&[Vec<f64>],right:usize,excluded:Option<(usize,usize)>,c:&AtomicBool)->R<Assignment>{
 let n=weights.len();if n==0{return Ok(Assignment{score:0.,pairs:vec![]});}let m=right+n;
 if weights.iter().any(|r|r.len()!=right||r.iter().any(|v|!v.is_finite()||*v<0.)){return Err("E_INVARIANT: invalid native epoch correspondence weights".into());}
 let cost=|i:usize,j:usize|if j>=right{0.}else if excluded==Some((i,j))||weights[i][j]<=0.{1_000.}else{-weights[i][j]};
 let mut u=vec![0.;n+1];let mut v=vec![0.;m+1];let mut p=vec![0usize;m+1];let mut way=vec![0usize;m+1];
 for i in 1..=n{check(c)?;p[0]=i;let mut j0=0;let mut minv=vec![f64::INFINITY;m+1];let mut used=vec![false;m+1];loop{used[j0]=true;let i0=p[j0];let mut delta=f64::INFINITY;let mut j1=0;for j in 1..=m{if used[j]{continue;}let cur=cost(i0-1,j-1)-u[i0]-v[j];if cur<minv[j]{minv[j]=cur;way[j]=j0;}if minv[j]<delta{delta=minv[j];j1=j;}}if j1==0||!delta.is_finite(){return Err("E_INVARIANT: source epoch optional association".into());}for j in 0..=m{if used[j]{u[p[j]]+=delta;v[j]-=delta;}else{minv[j]-=delta;}}j0=j1;if p[j0]==0{break;}}loop{let j1=way[j0];p[j0]=p[j1];j0=j1;if j0==0{break;}}}
 let mut pairs=Vec::new();let mut score=0.;for j in 1..=right{if p[j]==0{continue;}let i=p[j]-1;let k=j-1;if excluded!=Some((i,k))&&weights[i][k]>0.{pairs.push((i,k));score+=weights[i][k];}}pairs.sort_unstable();Ok(Assignment{score,pairs})
}
