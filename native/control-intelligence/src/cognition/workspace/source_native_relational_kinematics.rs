//! Original multi-role relational kinematics. Independently tracked source
//! roles contribute exact same-sample guarded positions to a shared
//! relative-coordinate system. Relative motion removes common translation,
//! not arbitrary viewpoint/scale change. The source can support conditional
//! formation, convergence, separation and model change, not physical impact.
use super::*;
use control_perception_core::source_plane_map::{PlaneMap,projective_support};
use super::role_dynamics::{self,Endpoint};

const VERSION:&str="asterion.control.native-original-relational-kinematics/1";
type Bounds=[f64;4];
type PairKey=(String,String,String,String);
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]
struct Frame{root:String,fact:String,ordinal:u64,pin:String}
#[derive(Clone)]
struct Member{component:String,ids:Vec<String>,node_roles:BTreeSet<(String,u64)>,frame:Frame,center:Bounds,half:[f64;2],refs:Vec<SourceRef>,links:Vec<String>,witnesses:Vec<Value>}
#[derive(Clone)]
struct Pair{frame:Frame,a:Member,b:Member,relative:Bounds,distance:[f64;2],overlap:&'static str,refs:Vec<SourceRef>}
fn charge(work:&mut u64,n:u64)->bool{if *work<n{*work=0;false}else{*work-=n;true}}
fn interval(lo:[f64;2],hi:[f64;2])->Bounds{[lo[0],lo[1],hi[0],hi[1]]}
fn low(b:Bounds,k:usize)->f64{b[k]}
fn high(b:Bounds,k:usize)->f64{b[k+2]}
fn relative(a:Bounds,b:Bounds)->Bounds{[b[0]-a[2],b[1]-a[3],b[2]-a[0],b[3]-a[1]]}
fn min_abs(a:f64,b:f64)->f64{if a<=0.&&b>=0.{0.}else{a.abs().min(b.abs())}}
fn distance(b:Bounds)->[f64;2]{[min_abs(b[0],b[2]).hypot(min_abs(b[1],b[3])),b[0].abs().max(b[2].abs()).hypot(b[1].abs().max(b[3].abs()))]}
fn compatible(a:Bounds,b:Bounds)->bool{(0..2).all(|k|a[k]<=b[k+2]&&b[k]<=a[k+2])}
fn sample_member(scene:&Scene,component:&Component,ids:&[String])->Option<Member>{
 if component.ambiguous||component.links.is_empty(){return None;}
 let mut member:Option<Member>=None;
 for id in ids{
    let o=scene.occurrences.get(id)?;let Some(frame)=original_recording_frame(o).filter(|f|f.tracked)else{continue;};
    let Some(guard)=frame.guard.filter(|g|g.iter().all(|v|v.is_finite()&&*v>=0.))else{continue;};
    let b=o.normalized_bounds?;let center=[(b[0]+b[2])/2.,(b[1]+b[3])/2.];let center=interval([center[0]-guard[0],center[1]-guard[1]],[center[0]+guard[0],center[1]+guard[1]]);
    let half=[(b[2]-b[0])/2.,(b[3]-b[1])/2.];let key=Frame{root:o.source_root.clone(),fact:frame.fact.into(),ordinal:frame.ordinal,pin:frame.pin.into()};
    let exact=json!({"actualOriginalSourceOccurrenceId":id,"actualOriginalSourceRoleNode":o.source_node,"actualExactNativeOriginalRoleGeometryReceiptDigest":frame.geometry_digest,"actualOriginalSourceSampleCatalogIndex":frame.index,"actualOriginalTrackedNativeRoleId":frame.role,"actualOriginalSourceRoleNamespace":frame.namespace,"actualGuardedOriginalProjectedCenter":center,"actualOriginalEstimatedProjectedRegionBounds":b,"actualOriginalSourceFactReferences":o.source_facts,"actualOriginalProjectedGuardNotPhysicalPosition":true});
    if let Some(m)=member.as_mut(){
        if m.frame!=key{return None;}
        for k in 0..2{m.center[k]=m.center[k].min(center[k]);m.center[k+2]=m.center[k+2].max(center[k+2]);m.half[k]=m.half[k].max(half[k]);}
        m.ids.push(id.clone());m.node_roles.insert((frame.namespace.into(),frame.role));m.refs.extend(o.source_facts.clone());m.witnesses.push(exact);
    }else{
        member=Some(Member{component:component.id.clone(),ids:vec![id.clone()],node_roles:BTreeSet::from([(frame.namespace.into(),frame.role)]),frame:key,center,half,refs:o.source_facts.clone(),links:component.links.clone(),witnesses:vec![exact]});
    }
 }
 member.map(|mut m|{m.refs=proof(m.refs);m.ids.sort();m.ids.dedup();m})
}
fn pair(a:&Member,b:&Member)->Option<Pair>{
 if a.component==b.component||a.frame!=b.frame||!a.node_roles.is_disjoint(&b.node_roles)||a.ids.iter().any(|id|b.ids.contains(id)){return None;}
 let (a,b)=if a.component<b.component{(a,b)}else{(b,a)};
 let r=relative(a.center,b.center);let dist=distance(r);
 let overlap=if(0..2).any(|k|min_abs(low(r,k),high(r,k))>a.half[k]+b.half[k]){"guarded-separated-estimated-source-projection-boxes"}else if(0..2).all(|k|low(r,k).abs().max(high(r,k).abs())<a.half[k]+b.half[k]){"guarded-overlapping-estimated-source-projection-boxes"}else{"projected-box-overlap-unresolved-within-guard"};
 let refs=proof(a.refs.iter().chain(&b.refs).cloned().collect());Some(Pair{frame:a.frame.clone(),a:a.clone(),b:b.clone(),relative:r,distance:dist,overlap,refs})
}
fn receipt(p:&Pair)->Value{json!({"actualOriginalSourceRoot":p.frame.root,"actualOriginalSourceFactId":p.frame.fact,"actualOriginalSameSourceSampleOrdinal":p.frame.ordinal,"actualOriginalSameSourceRasterSha256":p.frame.pin,"actualOrderedConditionalSourceRoleTrajectoryIds":[p.a.component,p.b.component],
 "actualOriginalSourceRoleOccurrenceGroups":[p.a.ids,p.b.ids],"actualOriginalSourceRoleCenterGuards":[p.a.center,p.b.center],"actualOriginalSourceRelativeCenterGuard":p.relative,"actualOriginalSourceNormalizedCoordinateDistanceInterval":p.distance,"actualOriginalSourceEstimatedProjectedBoxOverlapState":p.overlap,"actualOriginalExactSourceRoleTrackerWitnesses":[p.a.witnesses,p.b.witnesses],"actualOriginalSourceFactReferences":p.refs,"actualDifferentOriginalSourceTrackerRolesNotPhysicalObjectIdentity":true,"actualProjectedCoordinateMetricNotPhysicalDistanceOrContact":true})}
fn dt(a:u64,b:u64)->Option<f64>{let d=b.checked_sub(a)?;(d>0&&d<=(1u64<<53)).then_some(d as f64)}
#[derive(Clone,Copy)]struct Velocity{lo:[f64;2],hi:[f64;2]}
fn constrain(v:&mut Velocity,a:&Pair,b:&Pair)->bool{
 let Some(delta)=dt(a.frame.ordinal,b.frame.ordinal)else{return false;};for k in 0..2{
    v.lo[k]=v.lo[k].max((low(b.relative,k)-high(a.relative,k))/delta);v.hi[k]=v.hi[k].min((high(b.relative,k)-low(a.relative,k))/delta);
 }(0..2).all(|k|v.lo[k]<=v.hi[k]&&v.lo[k].is_finite()&&v.hi[k].is_finite())
}
fn project(fit:&[Pair],v:Velocity,ordinal:u64,work:&mut u64)->Option<Bounds>{
 if !charge(work,fit.len()as u64){return None;}let mut p=[f64::NEG_INFINITY,f64::NEG_INFINITY,f64::INFINITY,f64::INFINITY];
 for r in fit{let d=if ordinal==r.frame.ordinal{0.}else{dt(r.frame.ordinal,ordinal)?};for k in 0..2{p[k]=p[k].max(low(r.relative,k)+v.lo[k]*d);p[k+2]=p[k+2].min(high(r.relative,k)+v.hi[k]*d);}}
 p.iter().all(|x|x.is_finite()).then_some(p).filter(|p|(0..2).all(|k|p[k]<=p[k+2]))
}
fn model(name:&str,fit:&[Pair],v:Velocity,held:&Pair,later:&Pair,work:&mut u64)->Option<Value>{
 let p=project(fit,v,held.frame.ordinal,work)?;let q=project(fit,v,later.frame.ordinal,work)?;
 Some(json!({"actualConditionalRelativeSourceMotionModel":name,"actualOriginalEarlierFitPairSamples":fit.iter().map(|r|json!({"actualOriginalSourceSampleOrdinal":r.frame.ordinal,"actualOriginalSourceRasterSha256":r.frame.pin,"actualOriginalSourceRoleOccurrenceGroups":[r.a.ids,r.b.ids],"actualOriginalRelativeCenterGuard":r.relative})).collect::<Vec<_>>(),
   "actualConditionalRelativeProjectedDisplacementPerOriginalOrdinal":[v.lo,v.hi],"actualDifferentHeldOriginalRelativeSampleOrdinal":held.frame.ordinal,
   "actualHeldOriginalRelativeSampleNotUsedInFit":true,"actualHeldOriginalRelativeSampleGuardCompatible":compatible(p,held.relative),"actualEarlierFitHeldRelativePredictionGuard":p,
   "actualLaterOriginalRelativeSampleNotUsedInFitOrQualification":true,"actualLaterOriginalRelativeSampleOrdinal":later.frame.ordinal,"actualLaterOriginalRelativePredictionGuard":q,
   "actualObservedLaterRelativeSourceGuardCompatible":compatible(q,later.relative),"actualRelativeModelNotPhysicalMotionOrInteractionMechanismTruth":true}))
}
fn model_candidates(history:&[Pair],held:&Pair,later:&Pair,work:&mut u64,c:&AtomicBool)->Result<Vec<Value>,String>{
 if history.len()<2{return Ok(vec![]);}
 let mut out=vec![];let mut v=Velocity{lo:[f64::NEG_INFINITY;2],hi:[f64::INFINITY;2]};let mut stable=Velocity{lo:[0.;2],hi:[0.;2]};let(mut linear,mut constant)=(true,true);
 for i in 0..history.len(){for j in i+1..history.len(){stop(c)?;if !charge(work,1){return Ok(out);}
    if linear{linear=constrain(&mut v,&history[i],&history[j]);}if constant{constant=constrain(&mut stable,&history[i],&history[j]);}
 }}
 if constant{if let Some(row)=model("constant-relative-projected-offset",history,stable,held,later,work){out.push(row);}}
 if linear{if let Some(row)=model("constant-relative-projected-drift",history,v,held,later,work){out.push(row);}}
 // An earlier change may invalidate the global regime. Learn a most
 // recent consistent suffix, using only observations strictly before the
 // held sample; do not fit retrospectively to the later outcome.
 if !linear&&history.len()>2{
    let mut v=Velocity{lo:[f64::NEG_INFINITY;2],hi:[f64::INFINITY;2]};let mut begin=history.len()-1;
    for i in(0..history.len()-1).rev(){let mut next=v;let mut valid=true;for j in i+1..history.len(){stop(c)?;if !charge(work,1){return Ok(out);}if !constrain(&mut next,&history[i],&history[j]){valid=false;break;}}if !valid{break;}v=next;begin=i;}
    if history.len()-begin>=2{if let Some(row)=model("recent-consistent-relative-projected-drift",&history[begin..],v,held,later,work){out.push(row);}}
 }Ok(out)
}
/// The exact supported shared image-plane affine map can act on the two
/// role centers' relative vector. Common translation cancels; linear map
/// rotation/scale/shear remains a competing explanation. Compare against
/// independent reserved original patch residual bounds used by the same
/// source registration mechanism.
fn registration(a:&Pair,b:&Pair,index:&BTreeMap<Endpoint,Vec<(&SourceNodeContext,&Value)>>,work:&mut u64,c:&AtomicBool)->Result<(Vec<Value>,Vec<SourceRef>,bool),String>{
 let mut out=vec![];let mut refs=vec![];let mut complete=true;
 for(n,r)in index.get(&(a.frame.ordinal,a.frame.pin.clone(),b.frame.ordinal,b.frame.pin.clone())).into_iter().flatten(){
    if n.source_root!=a.frame.root{continue;}
    let Ok(size)=serde_json::from_value::<[f64;2]>(r["actualOriginalRasterExtent"].clone())else{continue;};if size.iter().any(|x|!x.is_finite()||*x<=0.){continue;}
    for m in r["conditionalOriginalSourceImagePlaneRegistrationContext"]["actualConditionalImagePlaneRegistrationAlternatives"].as_array().into_iter().flatten(){
        if m["conditionalDistributedImagePlaneRegistrationSupported"]!=true||m["reservedSourcePatchesNotUsedInModelFit"]!=true{continue;}stop(c)?;if !charge(work,1){complete=false;break;}
        let Some(map)=PlaneMap::from_receipt(m,size)else{continue;};let Some(error)=m["actualReservedMedianResidualPixels"].as_f64().filter(|v|v.is_finite()&&*v>=0.)else{continue;};
        let support=projective_support(m,&map);let mut p=if let Some(affine)=map.affine_coefficients(){
            // The common affine translation genuinely cancels.
            let mut p=[f64::INFINITY,f64::INFINITY,f64::NEG_INFINITY,f64::NEG_INFINITY];for x in [a.relative[0],a.relative[2]]{for y in [a.relative[1],a.relative[3]]{let v=[(affine[0]*x*size[0]+affine[1]*y*size[1])/size[0],(affine[3]*x*size[0]+affine[4]*y*size[1])/size[1]];for k in 0..2{p[k]=p[k].min(v[k]);p[k+2]=p[k+2].max(v[k]);}}}p
        }else{
            // A projective transformation couples translation and position
            // through its denominator. Map each absolute guarded member
            // inside independent held support; only then form the interval.
            let (Some(first),Some(second))=(map.normalized_bounds(a.a.center,size,support.as_deref()),map.normalized_bounds(a.b.center,size,support.as_deref()))else{out.push(json!({"actualOriginalSharedImagePlaneRegistrationSourceContextId":n.id,"actualOriginalRegistrationModelDigest":fingerprint(m),"actualOriginalProjectiveHeldInlierSourceSupportHull":support,"actualEarlierGuardedOriginalRoleEndpointsOutsideProjectiveHeldSupport":true,"actualLaterRelativeProjectionCompatibleWithSharedImagePlaneMapWithinObservedResidualGuard":Value::Null,"actualRegistrationResidualGuardNotCompletePhysicalCameraModel":true}));refs.extend(n.source_facts.clone());continue;};relative(first,second)
        };
        // Two independently guarded role positions contribute uncertainty.
        for k in 0..2{let guard=(6.*error+4.)/size[k];p[k]-=guard;p[k+2]+=guard;}if p.iter().any(|x|!x.is_finite()){continue;}
        out.push(json!({"actualOriginalSharedImagePlaneRegistrationSourceContextId":n.id,"actualOriginalRegistrationModelDigest":fingerprint(m),"actualOriginalRegistrationSourceFactReferences":n.source_facts,"actualIndependentlySupportedOriginalSourceAffineMap":map.affine_coefficients(),"actualIndependentlySupportedOriginalSourceProjectiveMap":map.projective_coefficients(),"actualOriginalProjectiveHeldInlierSourceSupportHull":support,"actualAbsoluteGuardedMemberEndpointsTransformedBeforeRelativeVector":map.is_projective(),"actualOriginalRegistrationReservedMedianResidualPixels":error,"actualRelativeVectorTranslationTermCancelled":!map.is_projective(),"actualPossibleLaterRelativeProjectedGuardUnderSharedImagePlaneMap":p,"actualObservedLaterOriginalRelativeGuard":b.relative,"actualLaterRelativeProjectionCompatibleWithSharedImagePlaneMapWithinObservedResidualGuard":compatible(p,b.relative),"actualRegistrationResidualGuardNotCompletePhysicalCameraModel":true}));refs.extend(n.source_facts.clone());
    }
 }Ok((out,proof(refs),complete))
}
fn motion_label(scene:&Scene,member:&Member,world:&Value)->Vec<String>{
 let chosen=world["actualRoleAssignments"].as_array().into_iter().flatten().filter_map(|r|r["conditionalChosenSourceRoleCandidateId"].as_str()).collect::<BTreeSet<_>>();
 let mut labels=BTreeSet::new();for id in &member.ids{if let Some(o)=scene.occurrences.get(id){for cue in &o.source_cues{if !cue.text.trim().is_empty(){labels.insert(cue.text.clone());}}for c in scene.concepts.iter().filter(|c|c.occurrence==*id&&chosen.contains(c.id.as_str())){if !c.phrase.trim().is_empty(){labels.insert(c.phrase.clone());}}}}
 labels.into_iter().collect()
}
type RelationContext<'a>=BTreeMap<(String,String),Vec<(&'a Relation,&'static str)>>;
fn observer_context<'a>(scene:&'a Scene,wanted:&BTreeSet<(String,String)>,work:&mut u64,c:&AtomicBool)->Result<(RelationContext<'a>,bool),String>{
 let mut out=RelationContext::new();for r in scene.relations.values().filter(|r|wanted.contains(&(r.from.clone(),r.to.clone()))||wanted.contains(&(r.to.clone(),r.from.clone()))){stop(c)?;if !charge(work,1){return Ok((out,false));}
    let Some(m)=observed_relation_meaning(scene,r).filter(|m|!m.cross_scope)else{continue;};
    if r.source_facts.is_empty(){continue;}
    out.entry((r.from.clone(),r.to.clone())).or_default().push((r,m.predicate));out.entry((r.to.clone(),r.from.clone())).or_default().push((r,m.inverse));
 }Ok((out,true))
}
fn pair_context(p:&Pair,index:&RelationContext)->(Vec<Value>,Vec<SourceRef>){
 let mut rows=vec![];let mut refs=vec![];
 for a in &p.a.ids{for b in &p.b.ids{for(r,pred)in index.get(&(a.clone(),b.clone())).into_iter().flatten(){let row=json!({"actualOriginalSourceRelationId":r.id,"actualOrderedOriginalSourceRoleOperands":[a,b],"actualIndependentlyQualifiedSourceObserverRelationPredicate":pred,"actualOriginalObserverRelationEvidence":r,"actualObserverRelationNotPhysicalInteractionCause":true});if !rows.contains(&row){rows.push(row);refs.extend(r.source_facts.clone());}}}}
 (rows,proof(refs))
}
fn transition(scene:&Scene,a:&Pair,b:&Pair,models:Vec<Value>,maps:Vec<Value>,map_refs:Vec<SourceRef>,map_complete:bool,history_refs:Vec<SourceRef>,world:&Value,context:&RelationContext)->Value{
 let wid=world["conditionalSceneInterpretationId"].as_str().unwrap_or("");let (before_context,before_refs)=pair_context(a,context);let (after_context,after_refs)=pair_context(b,context);
 let d_a=distance(relative(a.a.center,b.a.center));let d_b=distance(relative(a.b.center,b.b.center));let differential=distance(relative(a.relative,b.relative));
 let relation=if b.distance[1]<a.distance[0]{"guarded-projected-relative-separation-decreased"}else if b.distance[0]>a.distance[1]{"guarded-projected-relative-separation-increased"}else{"relative-projected-separation-change-unresolved-within-guards"};
 let co_move=differential[1]<d_a[0].min(d_b[0])&&d_a[0]>0.&&d_b[0]>0.;
 let change=if maps.is_empty(){"no-independently-supported-shared-image-plane-registration"}else if maps.iter().any(|m|m["actualLaterRelativeProjectionCompatibleWithSharedImagePlaneMapWithinObservedResidualGuard"]==true){"relative-change-compatible-with-at-least-one-retained-registration"}else if maps.iter().any(|m|m["actualLaterRelativeProjectionCompatibleWithSharedImagePlaneMapWithinObservedResidualGuard"].is_null()){"registration-comparison-outside-original-held-source-support"}else if map_complete{"relative-change-not-explained-by-retained-registrations-within-observed-residual-guards"}else{"registration-comparison-resource-deferred"};
 let predicted=models.iter().filter(|m|m["actualHeldOriginalRelativeSampleGuardCompatible"]==true).collect::<Vec<_>>();let regime_changed=!predicted.is_empty()&&predicted.iter().all(|m|m["actualObservedLaterRelativeSourceGuardCompatible"]==false);
 let mut refs=a.refs.clone();refs.extend(b.refs.clone());refs.extend(map_refs);refs.extend(history_refs);refs.extend(before_refs);refs.extend(after_refs);refs.extend(a.a.links.iter().chain(&a.b.links).filter_map(|id|scene.relations.get(id)).flat_map(|r|r.source_facts.iter().cloned()));let refs=proof(refs);
 let id=fingerprint(&(wid,&a.a.component,&a.b.component,a.frame.ordinal,b.frame.ordinal,&a.frame.pin,&b.frame.pin,&a.a.ids,&a.b.ids,&b.a.ids,&b.b.ids));
 json!({"actualConditionalOriginalRelativeMotionTransitionId":id,"actualConditionalSceneInterpretationId":wid,"actualOrderedConditionalSourceRoleTrajectoryIds":[a.a.component,a.b.component],
    "actualEarlierOriginalRelativeRoleSample":receipt(a),"actualLaterOriginalRelativeRoleSample":receipt(b),"actualOriginalSourceRoleMotionCandidateLabels":[motion_label(scene,&b.a,world),motion_label(scene,&b.b,world)],
    "actualEarlierLaterOriginalSourceOrdinals":[a.frame.ordinal,b.frame.ordinal],"actualGuardedIndividualProjectedDisplacementMagnitudeIntervals":[d_a,d_b],"actualGuardedDifferentialProjectedDisplacementMagnitudeInterval":differential,
    "actualGuardedOriginalRelativeProjectedSeparationState":relation,"actualBothOriginalRolesHaveCommonProjectedDisplacementStrongerThanDifferentialMotion":co_move,"actualOriginalRelativeProjectedBoxOverlapTransition":[a.overlap,b.overlap],
    "actualCompetingIndependentlyHeldOriginalRelativeMotionModels":models,"actualEarlierAndLaterQualifiedOriginalPairObserverRelationContexts":[before_context,after_context],"actualRetainedRelativeMotionModelsNotExhaustivePhysicalMotionHypotheses":true,"actualEarlierHeldCompatibleRelativeModelsAllOpposedByLaterOriginalSample":regime_changed,
    "actualSharedSourceImagePlaneLinearTransformAlternatives":maps,"actualOriginalRelativeRegistrationComparisonState":change,"actualCompleteCurrentOriginalRelativeRegistrationComparisonWithinGrant":map_complete,
    "actualOriginalSourceRoleRecurrenceRelationIds":a.a.links.iter().chain(&a.b.links).cloned().collect::<BTreeSet<_>>(),"actualOriginalSourceFactReferences":refs,
    "actualSourceRelativeProjectionCancelsCommonImageTranslationNotArbitraryViewpointChange":true,"actualNoPhysicalIdentityContactCouplingOrCauseEstablished":true})
}

fn formation(rows:&[Value],work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<Value>,bool),String>{
 let mut graphs=BTreeMap::<String,Vec<&Value>>::new();
 for r in rows{
    if r["actualBothOriginalRolesHaveCommonProjectedDisplacementStrongerThanDifferentialMotion"]!=true||!r["actualCompetingIndependentlyHeldOriginalRelativeMotionModels"].as_array().is_some_and(|a|a.iter().any(|m|m["actualConditionalRelativeSourceMotionModel"]=="constant-relative-projected-offset"&&m["actualHeldOriginalRelativeSampleGuardCompatible"]==true&&m["actualObservedLaterRelativeSourceGuardCompatible"]==true)){continue;}
    let a=&r["actualEarlierOriginalRelativeRoleSample"];let b=&r["actualLaterOriginalRelativeRoleSample"];
    graphs.entry(fingerprint(&(&a["actualOriginalSourceRoot"],&a["actualOriginalSourceFactId"],&a["actualOriginalSameSourceSampleOrdinal"],&a["actualOriginalSameSourceRasterSha256"],&b["actualOriginalSameSourceSampleOrdinal"],&b["actualOriginalSameSourceRasterSha256"]))).or_default().push(r);
 }
 let mut out=vec![];let mut resident=0u64;let mut complete=true;
 for (_,rows) in graphs{
    let Some(anchor)=rows.first()else{continue;};let earlier=&anchor["actualEarlierOriginalRelativeRoleSample"];let later=&anchor["actualLaterOriginalRelativeRoleSample"];
    let earlier_frame=json!([earlier["actualOriginalSourceRoot"],earlier["actualOriginalSourceFactId"],earlier["actualOriginalSameSourceSampleOrdinal"],earlier["actualOriginalSameSourceRasterSha256"]]);
    let later_frame=json!([later["actualOriginalSourceRoot"],later["actualOriginalSourceFactId"],later["actualOriginalSameSourceSampleOrdinal"],later["actualOriginalSameSourceRasterSha256"]]);
    let mut edges=BTreeMap::<(String,String),&Value>::new();let mut adjacency=BTreeMap::<String,BTreeSet<String>>::new();
    for row in rows{let keys=strings(&row["actualOrderedConditionalSourceRoleTrajectoryIds"]);if keys.len()!=2||keys[0]==keys[1]{continue;}
        let (a,b)=if keys[0]<keys[1]{(keys[0].clone(),keys[1].clone())}else{(keys[1].clone(),keys[0].clone())};
        edges.entry((a.clone(),b.clone())).or_insert(row);adjacency.entry(a.clone()).or_default().insert(b.clone());adjacency.entry(b).or_default().insert(a);
    }
    let mut visited=BTreeSet::<String>::new();
    for root in adjacency.keys(){let mut stack=vec![root.clone()];let mut component=BTreeSet::new();
        while let Some(id)=stack.pop(){stop(c)?;if !charge(work,1){return Ok((out,false));}if !visited.insert(id.clone()){continue;}component.insert(id.clone());stack.extend(adjacency.get(&id).into_iter().flatten().filter(|x|!visited.contains(*x)).cloned());}
        if component.len()<3{continue;}
        let mut pairwise=vec![];let mut roles=BTreeMap::<String,(Value,Value)>::new();let mut refs=vec![];let mut qualified=true;
        for(i,a)in component.iter().enumerate(){for b in component.iter().skip(i+1){stop(c)?;if !charge(work,1){return Ok((out,false));}
            let Some(r)=edges.get(&(a.clone(),b.clone()))else{qualified=false;continue;};let keys=strings(&r["actualOrderedConditionalSourceRoleTrajectoryIds"]);let x=&r["actualEarlierOriginalRelativeRoleSample"]["actualOriginalSourceRoleOccurrenceGroups"];let y=&r["actualLaterOriginalRelativeRoleSample"]["actualOriginalSourceRoleOccurrenceGroups"];
            for(j,id)in keys.iter().enumerate(){let v=(x[j].clone(),y[j].clone());if roles.get(id).is_some_and(|old|old!=&v){qualified=false;}roles.entry(id.clone()).or_insert(v);}
            if let Some(p)=qualified_refs(&r["actualOriginalSourceFactReferences"]){refs.extend(p);}else{qualified=false;}
            pairwise.push(json!({"actualOriginalRelativeMotionTransitionId":r["actualConditionalOriginalRelativeMotionTransitionId"],"actualExactOriginalRelativeMotionTransitionDigest":fingerprint(*r),"actualOrderedConditionalSourceRoleTrajectoryIds":keys,"actualRelativeCoordinateModelWitnesses":r["actualCompetingIndependentlyHeldOriginalRelativeMotionModels"]}));
        }}
        let role_rows=roles.iter().map(|(id,(a,b))|json!({"actualConditionalRoleTrajectoryComponentId":id,"actualEarlierOriginalRoleOccurrenceGroup":a,"actualLaterOriginalRoleOccurrenceGroup":b})).collect::<Vec<_>>();
        let row=json!({"actualOriginalSourceProjectedFormationCandidateRoles":component,"actualEarlierExactOriginalFormationSample":earlier_frame,"actualLaterExactOriginalFormationSample":later_frame,"actualOriginalSourceProjectedFormationRoleSamples":role_rows,"actualPairwiseHeldOriginalRelativeMotionEvidence":pairwise,"actualAllFormationRolePairsIndependentlySupportedWithinSameOriginalSamplePair":qualified&&roles.len()==component.len(),"actualOriginalSourceFactReferences":proof(refs),"actualFormationNotPhysicalRigidBodyOrInteractionCause":true});
        let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if resident.saturating_add(cost)>memory{complete=false;continue;}resident+=cost;out.push(row);
    }
 }Ok((out,complete))
}

pub(super) fn analyze(scene:&Scene,components:&[Component],world:&Value,mapping_complete:bool,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Value,String>{
 let Some(wid)=world["conditionalSceneInterpretationId"].as_str()else{return Ok(Value::Null);};if components.len()<2||*work==0||memory<8192{return Ok(Value::Null);}
 let mut frames=BTreeMap::<Frame,Vec<Member>>::new();let mut bytes=0u64;let mut deferred=0usize;
 for comp in components.iter().filter(|c|!c.ambiguous&&c.members.len()>1){for ids in comp.members.values(){stop(c)?;if !charge(work,1){deferred+=1;break;}
    let Some(m)=sample_member(scene,comp,ids)else{continue;};let size=crate::cognition::engineering::resident_bytes(&json!(&m.witnesses))?.saturating_mul(2).saturating_add(512);
    if bytes.saturating_add(size)>memory/4{deferred+=1;continue;}bytes+=size;frames.entry(m.frame.clone()).or_default().push(m);
 }}
 let mut series=BTreeMap::<PairKey,Vec<Pair>>::new();let mut pair_bytes=0u64;
 'frames:for members in frames.into_values(){for i in 0..members.len(){for b in members.iter().skip(i+1){stop(c)?;if !charge(work,1){deferred+=1;break 'frames;}
    let Some(p)=pair(&members[i],b)else{continue;};let key=(p.a.component.clone(),p.b.component.clone(),p.frame.root.clone(),p.frame.fact.clone());
    let size=crate::cognition::engineering::resident_bytes(&receipt(&p))?.saturating_mul(2).saturating_add(768);if pair_bytes.saturating_add(size)>memory/3{deferred+=1;continue;}pair_bytes+=size;series.entry(key).or_default().push(p);
 }}}
 let registrations=role_dynamics::registration_index(scene);let wanted=series.values().flatten().flat_map(|p|p.a.ids.iter().flat_map(move|a|p.b.ids.iter().map(move|b|(a.clone(),b.clone())))).collect::<BTreeSet<_>>();let mut relation_work=(*work)/8;*work=work.saturating_sub(relation_work);let (context,context_complete)=observer_context(scene,&wanted,&mut relation_work,c)?;*work=work.saturating_add(relation_work);deferred+=usize::from(!context_complete);let mut rows=vec![];let mut resident=0u64;
 for (_,mut samples) in series{stop(c)?;samples.sort_by_key(|x|x.frame.ordinal);if samples.len()<2||samples.windows(2).any(|w|w[0].frame.ordinal==w[1].frame.ordinal){continue;}
    // Fit an incrementally retained model from the original observations.
    // Earlier pairs are never repeatedly fitted for every new sample.
    let mut v=Velocity{lo:[f64::NEG_INFINITY;2],hi:[f64::INFINITY;2]};let mut stable=Velocity{lo:[0.;2],hi:[0.;2]};let(mut linear,mut constant)=(true,true);
    for j in 1..samples.len(){stop(c)?;if !charge(work,1){deferred+=1;break;}
        let a=&samples[j-1];let b=&samples[j];
        let mut models=vec![];let mut fit_refs=vec![];
        if j>=3{
            let added=j-2;for i in 0..added{stop(c)?;if !charge(work,1){deferred+=1;linear=false;constant=false;break;}if linear{linear=constrain(&mut v,&samples[i],&samples[added]);}if constant{constant=constrain(&mut stable,&samples[i],&samples[added]);}}
            let history=&samples[..j-1];if constant{if let Some(row)=model("constant-relative-projected-offset",history,stable,a,b,work){models.push(row);}}
            if linear{if let Some(row)=model("constant-relative-projected-drift",history,v,a,b,work){models.push(row);}}
            // A changed global regime may warrant one independent
            // recent-suffix model comparison at the newest original sample.
            if !linear&&j+1==samples.len(){for r in model_candidates(history,a,b,work,c)?{if !models.contains(&r){models.push(r);}}}
            if !models.is_empty(){fit_refs=proof(history.iter().flat_map(|x|x.refs.iter().cloned()).collect());}
        }
        let(maps,map_refs,map_done)=registration(a,b,&registrations,work,c)?;deferred+=usize::from(!map_done);
        let row=transition(scene,a,b,models,maps,map_refs,map_done,fit_refs,world,&context);
        let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if resident.saturating_add(cost)>memory/2{deferred+=1;continue;}resident+=cost;rows.push(row);
    }
 }
 let (groups,group_complete)=formation(&rows,work,memory.saturating_sub(resident)/3,c)?;deferred+=usize::from(!group_complete);
 if rows.is_empty(){return Ok(Value::Null);}
 Ok(json!({"schema":VERSION,"actualConditionalSceneInterpretationId":wid,"actualOriginalRelativeRoleKinematicTransitions":rows,"actualOriginalProjectedRelationalFormationCandidates":groups,"actualCurrentSourceRoleMappingComplete":mapping_complete,"actualOriginalRelativeKinematicsInventoryCompleteWithinGrant":deferred==0,"actualResourceDeferredOriginalRelativeKinematicsComparisons":deferred,"actualCurrentOriginalSourceSamplesNotInterpolated":true,"physicalIdentityContactMechanismOrEffectEstablished":false}))
}
fn exact_sample(scene:&Scene,v:&Value)->Option<(Vec<Vec<String>>,u64,String)>{
 let (Some(root),Some(fact),Some(pin),Some(ordinal))=(v["actualOriginalSourceRoot"].as_str(),v["actualOriginalSourceFactId"].as_str(),v["actualOriginalSameSourceRasterSha256"].as_str(),v["actualOriginalSameSourceSampleOrdinal"].as_u64())else{return None;};
 let groups=v["actualOriginalSourceRoleOccurrenceGroups"].as_array()?.iter().map(strings).collect::<Vec<_>>();
 if groups.len()!=2||groups.iter().any(Vec::is_empty)||groups[0].iter().any(|id|groups[1].contains(id)){return None;}
 if groups.iter().flatten().any(|id|!scene.occurrences.get(id).is_some_and(|o|o.source_root==root&&original_recording_frame(o).is_some_and(|f|f.tracked&&f.fact==fact&&f.pin==pin&&f.ordinal==ordinal))){return None;}
 Some((groups,ordinal,pin.into()))
}
pub(super) fn premises(scene:&Scene,wid:&str,state:&Value,grounding:&mut super::super::source_native_spatiotemporal_mechanism::Grounding,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(),String>{
 use super::super::source_native_spatiotemporal_mechanism::Premise;
 if state["schema"]!=VERSION||state["actualConditionalSceneInterpretationId"]!=wid{return Ok(());}
 let mut bytes=0u64;
 for r in state["actualOriginalRelativeRoleKinematicTransitions"].as_array().into_iter().flatten(){stop(c)?;if !charge(work,1){return Ok(());}
    if r["actualConditionalSceneInterpretationId"]!=wid||r["actualNoPhysicalIdentityContactCouplingOrCauseEstablished"]!=true{continue;}
    let(Some((a,x,_)),Some((b,y,_)))=(exact_sample(scene,&r["actualEarlierOriginalRelativeRoleSample"]),exact_sample(scene,&r["actualLaterOriginalRelativeRoleSample"]))else{continue;};if x>=y{continue;}
    if strings(&r["actualOriginalSourceRoleRecurrenceRelationIds"]).iter().any(|id|!scene.relations.contains_key(id)){continue;}let Some(refs)=qualified_refs(&r["actualOriginalSourceFactReferences"])else{continue;};
    let subjects=a.iter().chain(&b).flatten().cloned().collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
    let mut propositions=vec![atom("source_original_role_pair_relative_transport",vec![json!(a),json!(b),r["actualGuardedOriginalRelativeProjectedSeparationState"].clone(),r["actualGuardedDifferentialProjectedDisplacementMagnitudeInterval"].clone(),json!([x,y])],false)];
    if r["actualBothOriginalRolesHaveCommonProjectedDisplacementStrongerThanDifferentialMotion"]==true{propositions.push(atom("source_original_role_pair_projected_comovement",vec![json!(a),json!(b),json!([x,y])],false));}
    let overlap=&r["actualOriginalRelativeProjectedBoxOverlapTransition"];if overlap[0]!=overlap[1]&&!overlap.as_array().into_iter().flatten().any(|v|v=="projected-box-overlap-unresolved-within-guard"){
        propositions.push(atom("source_original_role_pair_projected_encounter_transition",vec![json!(a),json!(b),overlap.clone(),json!([x,y])],false));
    }
    if r["actualOriginalRelativeRegistrationComparisonState"]=="relative-change-not-explained-by-retained-registrations-within-observed-residual-guards"{propositions.push(atom("source_original_role_pair_relative_registration_inadequate",vec![json!(a),json!(b),json!([x,y])],false));}
    if r["actualEarlierHeldCompatibleRelativeModelsAllOpposedByLaterOriginalSample"]==true{propositions.push(atom("source_original_role_pair_relative_motion_model_change",vec![json!(a),json!(b),json!([x,y])],false));}
    let ctx=&r["actualEarlierAndLaterQualifiedOriginalPairObserverRelationContexts"];let before=ctx[0].as_array().into_iter().flatten().filter_map(|v|v["actualIndependentlyQualifiedSourceObserverRelationPredicate"].as_str()).collect::<BTreeSet<_>>();let after=ctx[1].as_array().into_iter().flatten().filter_map(|v|v["actualIndependentlyQualifiedSourceObserverRelationPredicate"].as_str()).collect::<BTreeSet<_>>();
    if !before.is_empty()&&!after.is_empty()&&before!=after&&ctx.as_array().into_iter().flatten().flat_map(|v|v.as_array().into_iter().flatten()).all(|v|v["actualOriginalSourceRelationId"].as_str().is_some_and(|id|scene.relations.contains_key(id))){propositions.push(atom("source_original_role_relative_motion_with_observed_relation_transition",vec![json!(a),json!(b),json!(before),json!(after),json!([x,y])],false));}

    for a in propositions{if a.validate(true).is_err(){continue;}let witness=json!({"actualOriginalRelativeMotionTransitionId":r["actualConditionalOriginalRelativeMotionTransitionId"],"actualExactOriginalRelativeMotionTransitionReceiptDigest":fingerprint(r),"actualQualifiedOriginalSourceRelativeRoleMotionTransition":r,"actualConditionalRelativeProjectedMotionNotPhysicalContactOrCause":true});let cost=crate::cognition::engineering::resident_bytes(&witness)?.saturating_add(512);if bytes.saturating_add(cost)>memory{return Ok(());}bytes+=cost;grounding.cross.entry(wid.into()).or_default().push(Premise{atom:a,subjects:subjects.clone(),refs:refs.clone(),witness});}
 }
 for r in state["actualOriginalProjectedRelationalFormationCandidates"].as_array().into_iter().flatten(){
    stop(c)?;if !charge(work,1){return Ok(());}if r["actualAllFormationRolePairsIndependentlySupportedWithinSameOriginalSamplePair"]!=true{continue;}
    let rows=r["actualOriginalSourceProjectedFormationRoleSamples"].as_array().map(Vec::as_slice).unwrap_or(&[]);if rows.len()<3{continue;}
    fn frame(v:&Value)->Option<(&str,&str,u64,&str)>{Some((v[0].as_str()?,v[1].as_str()?,v[2].as_u64()?,v[3].as_str()?))}
    let(Some(a),Some(b))=(frame(&r["actualEarlierExactOriginalFormationSample"]),frame(&r["actualLaterExactOriginalFormationSample"]))else{continue;};if a.0!=b.0||a.1!=b.1||a.2>=b.2{continue;}
    let mut earlier=BTreeSet::<String>::new();let mut later=BTreeSet::<String>::new();let mut valid=true;
    for row in rows{for (group,key,seen) in [(&row["actualEarlierOriginalRoleOccurrenceGroup"],a,&mut earlier),(&row["actualLaterOriginalRoleOccurrenceGroup"],b,&mut later)]{
        let ids=strings(group);if ids.is_empty(){valid=false;break;}for id in ids{if !seen.insert(id.clone())||!scene.occurrences.get(&id).is_some_and(|o|o.source_root==key.0&&original_recording_frame(o).is_some_and(|f|f.tracked&&f.fact==key.1&&f.ordinal==key.2&&f.pin==key.3)){valid=false;break;}}
    }}if !valid{continue;}let subjects=earlier.union(&later).cloned().collect::<Vec<_>>();
    if subjects.iter().any(|id|!scene.occurrences.contains_key(id)){continue;}let Some(refs)=qualified_refs(&r["actualOriginalSourceFactReferences"])else{continue;};
    let operands=rows.iter().map(|r|json!([r["actualConditionalRoleTrajectoryComponentId"],r["actualEarlierOriginalRoleOccurrenceGroup"],r["actualLaterOriginalRoleOccurrenceGroup"]])).collect::<Vec<_>>();let a=atom("source_original_projected_role_formation_relative_motion",vec![json!(operands)],false);if a.validate(true).is_err(){continue;}
    let w=json!({"actualExactOriginalFormationRelativeMotionReceiptDigest":fingerprint(r),"actualOriginalFormationRelativeMotionEvidence":r,"actualPhysicalRigidBodyOrInteractionCauseEstablished":false});let cost=crate::cognition::engineering::resident_bytes(&w)?.saturating_mul(2);if bytes.saturating_add(cost)>memory{return Ok(());}bytes+=cost;grounding.cross.entry(wid.into()).or_default().push(Premise{atom:a,subjects,refs,witness:w});
 }
 Ok(())
}

pub(super) fn statements(state:&Value)->Vec<String>{
 if state["schema"]!=VERSION{return vec![];}let mut out=vec![];
 for r in state["actualOriginalRelativeRoleKinematicTransitions"].as_array().into_iter().flatten(){
    let labels=r["actualOriginalSourceRoleMotionCandidateLabels"].as_array().into_iter().flatten().map(|a|a.as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(" / ")).collect::<Vec<_>>();
    let name=|i:usize|labels.get(i).filter(|x|!x.is_empty()).cloned().unwrap_or_else(||format!("source role {}",i+1));
    let mut parts=vec![];let a=&r["actualEarlierLaterOriginalSourceOrdinals"][0];let b=&r["actualEarlierLaterOriginalSourceOrdinals"][1];
    if r["actualBothOriginalRolesHaveCommonProjectedDisplacementStrongerThanDifferentialMotion"]==true{parts.push("Both separately projected roles moved more than their differential displacement within original localization guards; this supports common image-projected motion, not physical coupling.".into());}
    match r["actualGuardedOriginalRelativeProjectedSeparationState"].as_str(){Some("guarded-projected-relative-separation-decreased")=>parts.push("Their guarded source-projected center separation decreased.".into()),Some("guarded-projected-relative-separation-increased")=>parts.push("Their guarded source-projected center separation increased.".into()),_=>{}}
    let overlap=&r["actualOriginalRelativeProjectedBoxOverlapTransition"];if overlap[0]!=overlap[1]&&!overlap.as_array().into_iter().flatten().any(|v|v=="projected-box-overlap-unresolved-within-guard"){parts.push(format!("Their estimated source-projected box relation changed from {} to {}; this does not establish physical contact.",overlap[0].as_str().unwrap_or("unknown"),overlap[1].as_str().unwrap_or("unknown")));}
    if r["actualEarlierHeldCompatibleRelativeModelsAllOpposedByLaterOriginalSample"]==true{parts.push("The later original relative observation opposes every retained earlier independently held compatible relative motion model.".into());}
    if r["actualOriginalRelativeRegistrationComparisonState"]=="relative-change-compatible-with-at-least-one-retained-registration"{parts.push("A retained independently supported common image-plane linear transform could explain the relative change.".into());}
    else if r["actualOriginalRelativeRegistrationComparisonState"]=="relative-change-not-explained-by-retained-registrations-within-observed-residual-guards"{parts.push("The relative change is not explained by the retained shared registration alternatives within their observed residual guards; physical cause remains unknown.".into());}
    if !parts.is_empty(){out.push(format!("Between original sampled views {a} and {b}, the conditional roles ‘{}’ and ‘{}’: {}",name(0),name(1),parts.join(" ")));}
 }
 for r in state["actualOriginalProjectedRelationalFormationCandidates"].as_array().into_iter().flatten().filter(|r|r["actualAllFormationRolePairsIndependentlySupportedWithinSameOriginalSamplePair"]==true){out.push(format!("{} separately tracked source roles supported a common projected formation, with all pairwise relative motion models independently held and compatible with the same later source sample. This is not a physical rigid-body or coupling claim.",r["actualOriginalSourceProjectedFormationCandidateRoles"].as_array().map_or(0,Vec::len)));}
 out
}
