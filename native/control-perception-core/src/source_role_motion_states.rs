//! Source-relative role state inference from actual tracked original pixel
//! correspondences, independent of semantic class hypotheses. A candidate
//! displacement is compared with spatially distinct reference role motion;
//! withheld reference observations measure whether the reference hypothesis
//! generalizes within that exact source interval. No camera model, physical
//! identity, hidden object or intention is asserted.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
type Pt=[f64;2]; type B=[f64;4];
fn check(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: source role state reasoning".into())}else{Ok(())}}
fn xy(v:&Value)->Option<Pt>{let a:Pt=serde_json::from_value(v.clone()).ok()?;a.iter().all(|v|v.is_finite()).then_some(a)}
fn b4(v:&Value)->Option<B>{let a:B=serde_json::from_value(v.clone()).ok()?;(a.iter().all(|v|v.is_finite()&&*v>=0.&&*v<=1.)&&a[0]<a[2]&&a[1]<a[3]).then_some(a)}
fn center(b:B)->Pt{[(b[0]+b[2])/2.,(b[1]+b[3])/2.]}
fn sub(a:Pt,b:Pt)->Pt{[a[0]-b[0],a[1]-b[1]]}
fn plus(a:Pt,b:Pt)->Pt{[a[0]+b[0],a[1]+b[1]]}
fn norm(a:Pt)->f64{(a[0]*a[0]+a[1]*a[1]).sqrt()}
fn overlap(a:B,b:B)->f64{let n=(a[2].min(b[2])-a[0].max(b[0])).max(0.)*(a[3].min(b[3])-a[1].max(b[1])).max(0.);n/((a[2]-a[0])*(a[3]-a[1])+(b[2]-b[0])*(b[3]-b[1])-n).max(1e-8)}
#[derive(Clone)]struct Obs<'a>{ordinal:u64,pin:&'a str,b:B,guard:Pt,row:&'a Value}
fn observed(r:&Value)->BTreeMap<u64,Obs<'_>>{let mut map=BTreeMap::new();for v in r["actualOriginalRoleTrackGeometryReceipts"].as_array().into_iter().flatten(){let(Some(n),Some(pin),Some(b),Some(guard))=(v["actualOriginalSourceOrdinal"].as_u64(),v["actualOriginalSourceRasterSha256"].as_str(),b4(&v["conditionalEstimatedOriginalRegionBox"]),xy(&v["actualSourceCenterLocalizationGuardBandXY"]))else{continue;};if guard.iter().any(|g|*g<0.||*g>1.)||v["actualTrackedSourceInlierCount"].as_u64().unwrap_or(0)<6{continue;}map.insert(n,Obs{ordinal:n,pin,b,guard,row:v});}map}
#[derive(Clone)]struct D<'a>{id:u64,a:Obs<'a>,b:Obs<'a>,delta:Pt,guard:Pt}
fn distinct(a:&D,b:&D)->bool{overlap(a.a.b,b.a.b)<0.20&&overlap(a.b.b,b.b.b)<0.20&&norm(sub(center(a.a.b),center(b.a.b)))>0.065&&norm(sub(center(a.b.b),center(b.b.b)))>0.065}
fn d_receipt(d:&D)->Value{json!({"actualNativeRoleId":d.id,"actualEarlierRoleObservation":d.a.row,"actualLaterRoleObservation":d.b.row,"actualProjectedRoleCenterDisplacementXY":d.delta,"actualCombinedSourceLocalizationGuardXY":d.guard})}
fn median(mut v:Vec<f64>)->f64{v.sort_by(f64::total_cmp);if v.len()%2==0{(v[v.len()/2-1]+v[v.len()/2])/2.}else{v[v.len()/2]}}
fn interval_bounds(d:Pt,g:Pt)->[f64;2]{[norm([(d[0].abs()-g[0]).max(0.),(d[1].abs()-g[1]).max(0.)]),norm([d[0].abs()+g[0],d[1].abs()+g[1]])]}
#[derive(Clone)]struct RefSet<'a>{fit:Vec<D<'a>>,held:Vec<D<'a>>,delta:Pt,guard:Pt,score:f64}
fn reference_hypotheses<'a>(target:&D<'a>,all:&[D<'a>])->Vec<RefSet<'a>>{
 let candidates=all.iter().filter(|d|d.id!=target.id&&distinct(target,d)).collect::<Vec<_>>();let mut result=Vec::new();if candidates.len()<3{return result;}
 // Fit exactly two or three mutually spatially separate references. At least
 // one separately held role must explain the same displacement within its
 // own geometry guard. Enumerate competing consensuses rather than select
 // the slowest region or assume everything apart from the subject is still.
 for i in 0..candidates.len(){for j in i+1..candidates.len(){let a=candidates[i];let b=candidates[j];if !distinct(a,b){continue;}let fit=vec![(*a).clone(),(*b).clone()];let delta=[median(fit.iter().map(|d|d.delta[0]).collect()),median(fit.iter().map(|d|d.delta[1]).collect())];let guard=[fit.iter().map(|d|(d.delta[0]-delta[0]).abs()+d.guard[0]).fold(0.,f64::max),fit.iter().map(|d|(d.delta[1]-delta[1]).abs()+d.guard[1]).fold(0.,f64::max)];
 if norm(guard)>0.095{continue;}let mut held=Vec::<D>::new();for q in &candidates{if q.id==a.id||q.id==b.id||!distinct(a,q)||!distinct(b,q)||held.iter().any(|h|!distinct(h,q)){continue;}let r=sub(q.delta,delta);let bounds=interval_bounds(r,plus(q.guard,guard));if bounds[0]<=0.018&&norm(r)<=0.06{held.push((**q).clone());}}
 if held.is_empty(){continue;}let score=held.len()as f64*1.1-norm(guard)*3.-held.iter().map(|q|norm(sub(q.delta,delta))).sum::<f64>()/held.len()as f64;result.push(RefSet{fit,held,delta,guard,score});}}
 result.sort_by(|a,b|b.score.total_cmp(&a.score));let mut distinct_models=Vec::<RefSet>::new();for model in result{if distinct_models.iter().any(|m|norm(sub(m.delta,model.delta))<0.025){continue;}distinct_models.push(model);if distinct_models.len()>=3{break;}}distinct_models
}
fn qstate(residual:Pt,guard:Pt)->&'static str{let bounds=interval_bounds(residual,guard);if bounds[1]<=0.045{return "relative-position-stable-within-source-guard";}if bounds[0]<0.025{return "relative-motion-unresolved";}let axis=usize::from(residual[1].abs()>residual[0].abs());if residual[axis].abs()<=guard[axis]+0.012{return "relative-motion-unresolved";}match(axis,residual[axis]>0.){(0,true)=>"relative-rightward-displacement",(0,false)=>"relative-leftward-displacement",(1,true)=>"relative-downward-displacement",_=>"relative-upward-displacement"}}
fn role_state<'a>(target:&D<'a>,all:&[D<'a>])->Option<Value>{
 let models=reference_hypotheses(target,all);let Some(first)=models.first()else{return None;};let mut alternatives=Vec::new();let mut states=BTreeSet::new();for m in models.iter(){let r=sub(target.delta,m.delta);let g=plus(target.guard,m.guard);let state=qstate(r,g);states.insert(state);alternatives.push(json!({"actualReferenceFitRoleDisplacementReceipts":m.fit.iter().map(d_receipt).collect::<Vec<_>>(),"actualWithheldReferenceRoleDisplacementReceipts":m.held.iter().map(d_receipt).collect::<Vec<_>>(),"actualFitSourceReferenceTranslationXY":m.delta,"actualReferenceTranslationGuardXY":m.guard,"actualTargetRelativeDisplacementXY":r,"actualTargetRelativeDisplacementGuardXY":g,"actualTargetRelativeDisplacementMagnitudeBounds":interval_bounds(r,g),"conditionalRelativeRoleState":state,"referenceHeldRolesNotUsedForFit":true,"physicalCameraOrRoleMotionEstablished":false}));}
 let state=if states.len()==1{*states.first()?}else{"competing-relative-reference-motion-explanations"};let score=first.held.len()as f64+interval_bounds(sub(target.delta,first.delta),plus(target.guard,first.guard))[0]*3.;Some(json!({"actualTargetRoleDisplacementReceipt":d_receipt(target),"actualEarlierSourceOrdinal":target.a.ordinal,"actualLaterSourceOrdinal":target.b.ordinal,"actualEarlierSourceRasterSha256":target.a.pin,"actualLaterSourceRasterSha256":target.b.pin,"actualCompetingSpatialReferenceMotionAlternatives":alternatives,"conditionalRoleStateAcrossReferenceAlternatives":state,"sourceReferenceEvidenceRankingNotProbability":score,"physicalObjectIdentityCauseOrMotionEstablished":false}))
}
/// Reconstructible from the compact actual source role observation receipts.
/// Compare exact pairs of available original frames, never interpolate a
/// missing correspondence. Endpoints with intervening samples may establish
/// a net projected difference, not a continuous trajectory or event timing.
pub fn infer(roles:&[Value],frames:&[Value],c:&AtomicBool)->R<Value>{
 let known=frames.iter().filter_map(|f|Some((f["ordinal"].as_u64()?,f["rasterSha256"].as_str()?))).collect::<BTreeMap<_,_>>();let ords=known.keys().copied().collect::<Vec<_>>();
 let tracks=roles.iter().filter_map(|r|Some((r["regionId"].as_u64()?,observed(r)))).collect::<BTreeMap<_,_>>();let mut rows=Vec::new();
 // Cover local transitions and long endpoint differences, without computing
 // all quadratically many source spans. Choose exact sampled endpoints only.
 let available=tracks.values().flat_map(|t|t.keys().copied()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();let mut windows=BTreeSet::new();for w in available.windows(2){windows.insert((w[0],w[1]));}for w in available.windows(4){windows.insert((w[0],w[3]));}if let(Some(&a),Some(&b))=(available.first(),available.last()){if a<b{windows.insert((a,b));}}
 for(a,b)in windows{check(c)?;let mut ds=Vec::new();for(&id,t)in &tracks{let(Some(x),Some(y))=(t.get(&a),t.get(&b))else{continue;};if known.get(&a).copied()!=Some(x.pin)||known.get(&b).copied()!=Some(y.pin){return Err("E_REVISION: original role motion reference pin".into());}ds.push(D{id,a:x.clone(),b:y.clone(),delta:sub(center(y.b),center(x.b)),guard:plus(x.guard,y.guard)});}
 for target in &ds{check(c)?;if let Some(mut state)=role_state(target,&ds){state["actualInterveningOriginalSampleCount"]=json!(ords.iter().filter(|&&n|n>a&&n<b).count());state["actualOtherObservedSameEndpointRoleCount"]=json!(ds.len()-1);state["interveningRoleContinuityNotInterpolated"]=json!(true);rows.push(state);}}}
 rows.sort_by(|a,b|{let quality=|v:&Value|{let state=v["conditionalRoleStateAcrossReferenceAlternatives"].as_str().unwrap_or("");let priority=if state.ends_with("displacement"){3}else if state.starts_with("relative-position-stable"){2}else{1};(priority,v["sourceReferenceEvidenceRankingNotProbability"].as_f64().unwrap_or(0.))};let a=quality(a);let b=quality(b);b.0.cmp(&a.0).then(b.1.total_cmp(&a.1))});
 // Keep a diverse set of target-role states across distinct actual intervals,
 // not many overlapping variants of a single well-tracked region.
 let mut retained=Vec::new();let mut role_counts=BTreeMap::<u64,usize>::new();let mut states=BTreeSet::new();for r in rows{let id=r["actualTargetRoleDisplacementReceipt"]["actualNativeRoleId"].as_u64().unwrap_or(0);let state=r["conditionalRoleStateAcrossReferenceAlternatives"].as_str().unwrap_or("").to_owned();let a=r["actualEarlierSourceOrdinal"].as_u64().unwrap_or(0);let b=r["actualLaterSourceOrdinal"].as_u64().unwrap_or(0);if role_counts.get(&id).copied().unwrap_or(0)>=3||!states.insert((id,state,a,b)){continue;}*role_counts.entry(id).or_default()+=1;retained.push(r);if retained.len()>=24{break;}}
 Ok(json!({"schema":"asterion.control.actual-source-relative-role-motion-states/1","actualOriginalSourceRoleObservationCount":tracks.values().map(BTreeMap::len).sum::<usize>(),"actualEvaluatedOriginalSourceSampleCount":available.len(),"actualSourceRelativeRoleStateCandidates":retained,"classLabelsUsedInGeometryInference":false,"heldSpatialReferenceRolesRequired":true,"unobservedContinuityNotInterpolated":true,"physicalCauseOrIdentityEstablished":false}))
}
