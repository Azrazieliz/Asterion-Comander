//! Guarded motion and visibility alternatives for actual native original
//! role trajectories. Each model is fitted to earlier exact projected
//! center intervals, assessed on a different earlier source sample, then
//! confronted with the later actual source observation. Between observed
//! samples the source may remain unresolved; no hidden pixels, physical
//! identity, camera model or occlusion cause are invented.
use super::*;
use control_perception_core::source_plane_map::{PlaneMap,projective_support};
#[path="source_native_tracklet_reassociation.rs"]pub(super) mod tracklet_reassociation;

#[derive(Clone,Debug)]
struct Seen{root:String,fact:String,ordinal:u64,pin:String,ids:Vec<String>,lo:[f64;2],hi:[f64;2],half:[f64;2],refs:Vec<SourceRef>}
type SeriesKey=(String,String);
pub(super) type Endpoint=(u64,String,u64,String);
type Box4=[f64;4];
fn charge(work:&mut u64,n:u64)->bool{if n>*work{*work=0;false}else{*work-=n;true}}
fn same_scope(o:&Occurrence,fact:&str)->bool{o.source_facts.iter().any(|r|matches!(r,SourceRef::OriginalFact{source_root,source_fact_id,..}if source_root==&o.source_root&&source_fact_id==fact))}
fn observation(scene:&Scene,ids:&[String])->Option<Seen>{
 let mut out:Option<Seen>=None;for id in ids{let o=scene.occurrences.get(id)?;let Some(f)=original_recording_frame(o).filter(|f|f.tracked)else{continue;};let Some(guard)=f.guard else{continue;};let b=o.normalized_bounds?;if !same_scope(o,f.fact)||guard.iter().any(|v|!v.is_finite()||*v<0.){continue;}
  let center=[(b[0]+b[2])*0.5,(b[1]+b[3])*0.5];let lo=[center[0]-guard[0],center[1]-guard[1]];let hi=[center[0]+guard[0],center[1]+guard[1]];let half=[(b[2]-b[0])*0.5,(b[3]-b[1])*0.5];
  if let Some(v)=out.as_mut(){if v.root!=o.source_root||v.fact!=f.fact||v.ordinal!=f.ordinal||v.pin!=f.pin{return None;}for k in 0..2{v.lo[k]=v.lo[k].min(lo[k]);v.hi[k]=v.hi[k].max(hi[k]);v.half[k]=v.half[k].max(half[k]);}v.ids.push(id.clone());v.refs.extend(o.source_facts.clone());}
  else{out=Some(Seen{root:o.source_root.clone(),fact:f.fact.into(),ordinal:f.ordinal,pin:f.pin.into(),ids:vec![id.clone()],lo,hi,half,refs:o.source_facts.clone()});}
 }out.map(|mut o|{o.refs=proof(o.refs);o})
}
fn gap_dt(a:u64,b:u64)->Option<f64>{let d=b.checked_sub(a)?;(d>0&&d<=(1u64<<53)).then_some(d as f64)}
fn relative_time(origin:u64,target:u64)->Option<f64>{if target==origin{Some(0.)}else if target>origin{gap_dt(origin,target)}else{gap_dt(target,origin).map(|d|-d)}}
#[derive(Clone,Copy)]struct Velocity{lo:[f64;2],hi:[f64;2]}
fn constrain(v:&mut Velocity,a:&Seen,b:&Seen)->bool{let Some(d)=gap_dt(a.ordinal,b.ordinal)else{return false;};for k in 0..2{v.lo[k]=v.lo[k].max((b.lo[k]-a.hi[k])/d);v.hi[k]=v.hi[k].min((b.hi[k]-a.lo[k])/d);}v.lo.iter().zip(v.hi).all(|(&x,y)|x<=y+1e-12)}
fn unbounded()->Velocity{Velocity{lo:[f64::NEG_INFINITY;2],hi:[f64::INFINITY;2]}}
fn finite_velocity(v:Velocity)->bool{v.lo.into_iter().chain(v.hi).all(f64::is_finite)&&(0..2).all(|i|v.lo[i]<=v.hi[i]+1e-12)}
/// The feasible 1D constant-velocity guard interval is the intersection
/// of every pair's interval inequality. The two axes remain separate.
/// Predicted center bounds are conservative projections of those exact
/// constraints; failing an outer guard rules that model out, not an
/// unobserved object or a physical world trajectory.
fn projected(v:Velocity,fit:&[Seen],target:u64,work:&mut u64,c:&AtomicBool)->Result<Option<Box4>,String>{
 if !finite_velocity(v)||fit.is_empty()||!charge(work,fit.len()as u64){return Ok(None);}let mut lo=[f64::NEG_INFINITY;2];let mut hi=[f64::INFINITY;2];for a in fit{stop(c)?;let Some(dt)=relative_time(a.ordinal,target)else{return Ok(None);};for k in 0..2{let l=(v.lo[k]*dt).min(v.hi[k]*dt);let h=(v.lo[k]*dt).max(v.hi[k]*dt);lo[k]=lo[k].max(a.lo[k]+l);hi[k]=hi[k].min(a.hi[k]+h);}}
 if (0..2).any(|k|!lo[k].is_finite()||!hi[k].is_finite()||lo[k]>hi[k]+1e-10){return Ok(None);}Ok(Some([lo[0],lo[1],hi[0],hi[1]]))
}
fn compatible(p:Box4,o:&Seen)->bool{(0..2).all(|k|p[k]<=o.hi[k]+1e-10&&p[k+2]>=o.lo[k]-1e-10)}
fn region(p:Box4,half:[f64;2])->Box4{[p[0]-half[0],p[1]-half[1],p[2]+half[0],p[3]+half[1]]}
fn obs_box(o:&Seen)->Box4{[o.lo[0],o.lo[1],o.hi[0],o.hi[1]]}
fn overlap(a:Box4,b:Box4)->f64{(a[2].min(b[2])-a[0].max(b[0])).max(0.)*(a[3].min(b[3])-a[1].max(b[1])).max(0.)}
fn outside(b:Box4)->bool{b[0]<0.||b[1]<0.||b[2]>1.||b[3]>1.}
pub(super) fn source_catalogue<'a>(scene:&'a Scene)->BTreeMap<(String,String),Vec<(&'a SourceNodeContext,&'a Value)>>{
 let mut out=BTreeMap::<(String,String),Vec<(&SourceNodeContext,&Value)>>::new();for n in &scene.source_contexts{for r in n.source_attributes.iter().filter(|r|r["kind"]=="actual-native-original-recording-role-observability-catalogue"){
  let Some(fact)=r["sourceWitnessFactId"].as_str()else{continue;};if r["schema"]!="asterion.control.native-original-recording-role-observation-catalogue/1"||r["actualOriginalSourceRoot"]!=n.source_root||r["actualOriginalSourceRoleNode"]!=n.source_node||r["actualAllOriginalSourceNarrativeSampleTimesRetained"]!=true||r["actualOriginalSourceRoleCoverageNotPhysicalAbsence"]!=true||r["actualOriginalGraphMeasurementLocalizedToExactProjection"]!=false||!r["actualCanonicalOriginalGraphMeasurementFactId"].as_str().is_some_and(|x|x==fact)||!n.source_facts.iter().any(|r|matches!(r,SourceRef::OriginalFact{source_root,source_fact_id,..}if source_root==&n.source_root&&source_fact_id==fact)){continue;}
  let Some(rows)=r["actualOriginalSourceSampleOutcomes"].as_array()else{continue;};let valid=rows.iter().enumerate().all(|(i,x)|x["actualOriginalSourceSampleCatalogIndex"].as_u64()==Some(i as u64)&&x["actualOriginalSourceOrdinal"].is_u64()&&x["actualOriginalSourceRasterSha256"].as_str().is_some_and(valid_pin)&&x["actualRoleNonlocalizationNotPhysicalAbsenceOrOcclusion"]==true)&&rows.windows(2).all(|w|w[0]["actualOriginalSourceOrdinal"].as_u64()<w[1]["actualOriginalSourceOrdinal"].as_u64());if !valid{continue;}out.entry((n.source_root.clone(),n.source_node.clone())).or_default().push((n,r));
 }}out
}
fn gap_samples(scene:&Scene,nodes:&BTreeSet<String>,catalogue:&BTreeMap<(String,String),Vec<(&SourceNodeContext,&Value)>>,a:&Seen,b:&Seen,work:&mut u64,c:&AtomicBool)->Result<(Vec<Value>,Vec<SourceRef>,bool),String>{
 let mut grouped=BTreeMap::<(u64,String),Vec<Value>>::new();let mut refs=vec![];let mut complete=true;
 for node in nodes{for(n,r)in catalogue.get(&(a.root.clone(),node.clone())).into_iter().flatten(){if r["sourceWitnessFactId"]!=a.fact{continue;}stop(c)?;let mut used=false;let Some(rows)=r["actualOriginalSourceSampleOutcomes"].as_array()else{continue;};let start=rows.partition_point(|x|x["actualOriginalSourceOrdinal"].as_u64().unwrap_or(0)<=a.ordinal);let end=rows.partition_point(|x|x["actualOriginalSourceOrdinal"].as_u64().unwrap_or(0)<b.ordinal);for x in &rows[start..end]{let Some(t)=x["actualOriginalSourceOrdinal"].as_u64()else{continue;};if !charge(work,1){complete=false;break;}let Some(pin)=x["actualOriginalSourceRasterSha256"].as_str()else{continue;};let current=scene.by_node.get(node).into_iter().flatten().any(|id|scene.occurrences.get(id).and_then(original_recording_frame).is_some_and(|f|f.ordinal==t&&f.pin==pin&&f.tracked));grouped.entry((t,pin.into())).or_default().push(json!({"actualOriginalSourceRoleNode":node,"actualOriginalSourceObserverState":x["actualNativeSourceRoleVisibilityEvidenceState"],"actualExactAdmittedCurrentOriginalTrackProjectionAvailable":current,"actualOriginalJointCompetitionAlternatives":x["actualOriginalJointCompetitionAlternatives"],"actualOriginalObserverOutcomeDigest":fingerprint(x),"actualOriginalSourceCatalogueMeasurementDigest":r["actualCanonicalOriginalGraphMeasurementDigest"],"actualSourceNonlocalizationNotObservedPhysicalAbsence":true}));used=true;}if used{refs.extend(n.source_facts.clone());}}}
 let rows=grouped.into_iter().map(|((ord,pin),states)|json!({"actualOriginalSourceSampleOrdinal":ord,"actualOriginalSourceRasterSha256":pin,"actualSourceRoleObserverAlternatives":states,"actualSameSampleMultipleObserverOutcomesNotIndependentTime":true})).collect();Ok((rows,proof(refs),complete))
}
pub(super) fn registration_index(scene:&Scene)->BTreeMap<Endpoint,Vec<(&SourceNodeContext,&Value)>>{
 let mut rows=BTreeMap::<Endpoint,Vec<(&SourceNodeContext,&Value)>>::new();for n in &scene.source_contexts{for v in n.source_attributes.iter().filter(|v|v["kind"]=="actual-original-source-visibility-and-image-plane-registration"){
  let(Some(a),Some(b),Some(p),Some(q),Some(f))=(v["actualEarlierOriginalSourceOrdinal"].as_u64(),v["actualLaterOriginalSourceOrdinal"].as_u64(),v["actualEarlierOriginalSourceRasterSha256"].as_str().filter(|v|valid_pin(v)),v["actualLaterOriginalSourceRasterSha256"].as_str().filter(|v|valid_pin(v)),v["sourceWitnessFactId"].as_str())else{continue;};if a>=b||!n.source_facts.iter().any(|r|matches!(r,SourceRef::OriginalFact{source_root,source_fact_id,..}if source_root==&n.source_root&&source_fact_id==f)){continue;}rows.entry((a,p.into(),b,q.into())).or_default().push((n,v));
 }}rows
}
fn registration(a:&Seen,b:&Seen,index:&BTreeMap<Endpoint,Vec<(&SourceNodeContext,&Value)>>,work:&mut u64,c:&AtomicBool)->Result<(Vec<Value>,Vec<SourceRef>,bool),String>{
 let mut out=vec![];let mut refs=vec![];let mut complete=true;
 for(n,r)in index.get(&(a.ordinal,a.pin.clone(),b.ordinal,b.pin.clone())).into_iter().flatten(){let Ok(size)=serde_json::from_value::<[f64;2]>(r["actualOriginalRasterExtent"].clone())else{continue;};if size.iter().any(|x|!x.is_finite()||*x<=0.){continue;}for m in r["conditionalOriginalSourceImagePlaneRegistrationContext"]["actualConditionalImagePlaneRegistrationAlternatives"].as_array().into_iter().flatten(){stop(c)?;if m["conditionalDistributedImagePlaneRegistrationSupported"]!=true||m["reservedSourcePatchesNotUsedInModelFit"]!=true{continue;}if !charge(work,1){complete=false;break;}
  let Some(map)=PlaneMap::from_receipt(m,size)else{continue;};let Some(e)=m["actualReservedMedianResidualPixels"].as_f64().filter(|v|v.is_finite()&&*v>=0.)else{continue;};let support=projective_support(m,&map);let Some(mut p)=map.normalized_bounds(obs_box(a),size,support.as_deref())else{if map.is_projective(){out.push(json!({"actualOriginalRegistrationSourceContextId":n.id,"actualOriginalRegistrationModelDigest":fingerprint(m),"actualOriginalSourceRegistrationModelFamily":"projective","actualOriginalProjectiveHeldInlierSourceSupportHull":support,"actualEarlierGuardedOriginalRoleCenterOutsideProjectiveHeldSupport":true,"conditionalObservedRoleCenterCompatibleWithSharedImagePlaneRegistration":Value::Null,"actualOriginalSourceRegistrationNotPhysicalCameraMotionOrObjectCause":true}));refs.extend(n.source_facts.clone());}continue;};
  for k in 0..2{let guard=(3.*e+2.)/size[k];p[k]-=guard;p[k+2]+=guard;}if p.iter().any(|v|!v.is_finite()){continue;}
  out.push(json!({"actualOriginalRegistrationSourceContextId":n.id,"actualOriginalRegistrationSourceFactReferences":n.source_facts,"actualOriginalRegistrationModelDigest":fingerprint(m),"actualDistributedSourceRegistrationFitAndHeldModel":m["conditionalOriginalSourceAffinePixelMap"],"actualOriginalSourceRegistrationModelFamily":m["conditionalImagePlaneRegistrationModelFamily"],"actualDistributedSourceProjectiveFitAndHeldModel":map.projective_coefficients(),"actualOriginalProjectiveHeldSupportScopeApplied":map.is_projective(),"actualOriginalProjectiveHeldInlierSourceSupportHull":support,"actualReservedOriginalSourceRegistrationResidualPixels":e,"actualReservedSourceRegistrationPatchCount":m["actualReservedPatchInlierCount"],"conditionalLaterRoleCenterUnderSharedOriginalImagePlaneMap":p,"actualObservedLaterRoleCenterGuardedBounds":obs_box(b),"conditionalObservedRoleCenterCompatibleWithSharedImagePlaneRegistration":compatible(p,b),"actualOriginalSourceRegistrationNotPhysicalCameraMotionOrObjectCause":true}));refs.extend(n.source_facts.clone());
 }}Ok((out,proof(refs),complete))
}
fn foreground_index(scene:&Scene)->BTreeMap<String,Vec<(&Occurrence,&Relation)>>{let mut out=BTreeMap::<String,Vec<(&Occurrence,&Relation)>>::new();for r in scene.relations.values(){if !observed_relation_meaning(scene,r).is_some_and(|m|!m.cross_scope&&m.predicate=="source_visible_foreground_of"){continue;}let Some(o)=scene.occurrences.get(&r.from)else{continue;};let Scope::Raster{pin,..}=&o.scope else{continue;};if o.normalized_bounds.is_none()||o.source_facts.is_empty(){continue;}out.entry(pin.clone()).or_default().push((o,r));}out}
struct Fit<'a>{kind:&'static str,rows:&'a[Seen],v:Velocity}
fn recent_feasible_suffix(a:&[Seen],work:&mut u64,c:&AtomicBool)->Result<Option<(usize,Velocity)>,String>{let mut v=unbounded();let Some(last)=a.len().checked_sub(1)else{return Ok(None);};let mut best=None;for i in(0..last).rev(){stop(c)?;let mut next=v;let mut feasible=true;for p in &a[i+1..]{if !charge(work,1){return Ok(best);}if !constrain(&mut next,&a[i],p){feasible=false;break;}}if !feasible||!finite_velocity(next){break;}v=next;best=Some((i,v));}Ok(best)}
fn predictions(fit:Fit<'_>,earlier:&Seen,later:&Seen,samples:&[Value],work:&mut u64,c:&AtomicBool)->Result<Option<Value>,String>{
 if fit.rows.len()<2{return Ok(None);}let Some(p)=projected(fit.v,fit.rows,earlier.ordinal,work,c)?else{return Ok(None);};let held=compatible(p,earlier);let next=projected(fit.v,fit.rows,later.ordinal,work,c)?;
 let mut gaps=Vec::new();let half=[earlier.half[0].max(later.half[0]),earlier.half[1].max(later.half[1])];if held{for g in samples{let(Some(ord),Some(pin))=(g["actualOriginalSourceSampleOrdinal"].as_u64(),g["actualOriginalSourceRasterSha256"].as_str())else{continue;};let Some(v)=projected(fit.v,fit.rows,ord,work,c)?else{continue;};let b=region(v,half);gaps.push(json!({"actualOriginalInterveningSampleOrdinal":ord,"actualOriginalInterveningRasterSha256":pin,"conditionalUnobservedProjectedRoleCenterEnvelope":v,"conditionalUnobservedProjectedRoleRegionEnvelope":b,"conditionalProjectedRegionEnvelopeMayCrossViewportBoundary":outside(b),"actualPredictedRegionNotObservedPixelsOrPhysicalRole":true}));}}
 let fit_refs=proof(fit.rows.iter().flat_map(|x|x.refs.iter().cloned()).collect());Ok(Some(json!({"conditionalProjectedMotionHypothesis":fit.kind,"actualEarlierFitOriginalSourceObservations":fit.rows.iter().map(|x|json!({"actualOriginalSourceOrdinal":x.ordinal,"actualOriginalSourceRasterSha256":x.pin,"actualOriginalRoleOccurrenceIds":x.ids,"actualOriginalObservedCenterGuard":obs_box(x)})).collect::<Vec<_>>(),"actualOriginalEarlierFitSourceFactReferences":fit_refs,"conditionalProjectedVelocityIntervalPerOriginalSourceOrdinal":[fit.v.lo,fit.v.hi],"actualDifferentHeldEarlierOriginalRoleObservationIds":earlier.ids,"actualHeldEarlierSourceOrdinal":earlier.ordinal,"actualHeldEarlierSampleNotUsedInFit":true,"conditionalHeldEarlierObservedRoleInsideProjectedModelGuard":held,"conditionalHeldEarlierSourceProjectedCenterEnvelope":p,"actualLaterOriginalRoleObservationIds":later.ids,"actualLaterOriginalSourceOrdinal":later.ordinal,"actualLaterOriginalSampleNotUsedInFitOrEarlierQualification":true,"conditionalLaterProjectedRoleCenterEnvelope":next,"conditionalObservedLaterRoleCompatibleWithEarlierMotionHypothesis":next.map(|p|compatible(p,later)),"actualHypotheticalInterveningRoleProjectionEnvelopes":gaps,"physicalVelocityIdentityOcclusionCauseOrActionEstablished":false})))
}
fn role_context(scene:&Scene,world:&Value,a:&Seen,b:&Seen)->Vec<(Value,Vec<SourceRef>)>{
 let mut out=vec![];for (side,obs) in [("earlier",a),("later",b)]{for id in &obs.ids{
  let Some(candidate)=world["actualRoleAssignments"].as_array().into_iter().flatten().find(|r|r["actualSourceOccurrenceId"]==*id).and_then(|r|r["conditionalChosenSourceRoleCandidateId"].as_str())else{continue;};
  let Some(x)=scene.concepts.iter().find(|x|x.id==candidate&&x.occurrence==*id&&!x.source_facts.is_empty())else{continue;};
  if x.authority=="conditional-native-learned-original-source-property-value"{continue;}
  out.push((json!({"actualOriginalRoleObservationEndpoint":side,"actualOriginalRoleObservationId":id,"actualConditionalSourceConceptId":candidate,"actualConditionalRolePhrase":x.phrase,"actualConditionalRoleGroundingAuthority":x.authority,"actualOriginalSourceFactReferences":x.source_facts,"actualRolePhraseNotPhysicalIdentity":true}),x.source_facts.clone()));
 }}out
}
pub(super) fn analyze(scene:&Scene,components:&[Component],world:&Value,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<Value>,bool),String>{
 let catalogue=source_catalogue(scene);let regs=registration_index(scene);let foreground=foreground_index(scene);let mut out=Vec::new();let mut bytes=0u64;let mut complete=true;
 'components:for comp in components.iter().filter(|c|!c.ambiguous){stop(c)?;let mut groups=BTreeMap::<SeriesKey,Vec<Seen>>::new();let mut nodes=BTreeSet::new();for ids in comp.members.values(){if !charge(work,1){complete=false;break 'components;}for id in ids{if let Some(o)=scene.occurrences.get(id){nodes.insert(o.source_node.clone());}}if let Some(o)=observation(scene,ids){groups.entry((o.root.clone(),o.fact.clone())).or_default().push(o);}}
  for mut observations in groups.into_values(){observations.sort_by_key(|x|x.ordinal);if observations.len()<2||observations.windows(2).any(|w|w[0].ordinal==w[1].ordinal){continue;}
   // Maintain global fit constraints incrementally, before any held
   // endpoint used to assess the next competing trajectory.
   let mut global=unbounded();let mut global_ok=true;
   for i in 0..observations.len()-1{stop(c)?;if !charge(work,1){complete=false;break 'components;}let(a,b)=(&observations[i],&observations[i+1]);let Some(dt)=gap_dt(a.ordinal,b.ordinal)else{complete=false;continue;};let(delta_lo,delta_hi)=([b.lo[0]-a.hi[0],b.lo[1]-a.hi[1]],[b.hi[0]-a.lo[0],b.hi[1]-a.lo[1]]);let displacement=(0..2).any(|k|delta_lo[k]>0.||delta_hi[k]<0.);
    let(samples,catalogue_refs,inventory_complete)=gap_samples(scene,&nodes,&catalogue,a,b,work,c)?;complete&=inventory_complete;
    let gap=dt>1.||samples.iter().any(|r|r["actualSourceRoleObserverAlternatives"].as_array().into_iter().flatten().all(|w|w["actualExactAdmittedCurrentOriginalTrackProjectionAvailable"]!=true));let(regs_rows,reg_refs,reg_complete)=registration(a,b,&regs,work,c)?;complete&=reg_complete;
    let mut alternatives=Vec::new();if i>=2{
     let fit=&observations[..i];let stationary=Velocity{lo:[0.;2],hi:[0.;2]};if let Some(r)=predictions(Fit{kind:"stationary-projected-role",rows:fit,v:stationary},a,b,&samples,work,c)?{alternatives.push(r);}
     if global_ok&&finite_velocity(global){if let Some(r)=predictions(Fit{kind:"constant-guarded-projected-role-displacement-per-source-ordinal",rows:fit,v:global},a,b,&samples,work,c)?{alternatives.push(r);}}
     // A changing projected process may invalidate one global linear
     // model. Recover the maximal feasible recent source segment instead
     // of selecting a manually fixed last-N window. The same withheld
     // earlier sample must independently corroborate that alternative.
     if !global_ok&&fit.len()>2{if let Some((start,v))=recent_feasible_suffix(fit,work,c)?{if let Some(r)=predictions(Fit{kind:"conditional-changed-projected-motion-segment",rows:&fit[start..],v},a,b,&samples,work,c)?{alternatives.push(r);}}}
    }
    let mut covers=Vec::new();let mut foreground_refs=vec![];for model in alternatives.iter().filter(|m|m["conditionalHeldEarlierObservedRoleInsideProjectedModelGuard"]==true&&m["conditionalObservedLaterRoleCompatibleWithEarlierMotionHypothesis"]==true){for g in model["actualHypotheticalInterveningRoleProjectionEnvelopes"].as_array().into_iter().flatten(){let(Some(pin),Some(ord),Ok(envelope))=(g["actualOriginalInterveningRasterSha256"].as_str(),g["actualOriginalInterveningSampleOrdinal"].as_u64(),serde_json::from_value::<Box4>(g["conditionalUnobservedProjectedRoleRegionEnvelope"].clone()))else{continue;};let Some(sample)=samples.iter().find(|x|x["actualOriginalSourceSampleOrdinal"]==ord&&x["actualOriginalSourceRasterSha256"]==pin)else{continue;};
     let Some(observers)=sample["actualSourceRoleObserverAlternatives"].as_array()else{continue;};if observers.is_empty()||observers.iter().any(|w|w["actualExactAdmittedCurrentOriginalTrackProjectionAvailable"]==true){continue;}
     for(o,r)in foreground.get(pin).into_iter().flatten(){stop(c)?;if !charge(work,1){complete=false;break;}
      if o.source_root!=a.root||nodes.contains(&o.source_node)||comp.members.values().any(|ids|ids.contains(&o.id)){continue;}
      // A repeated raster digest is not itself a temporal witness. Match
      // the actual original frame ordinal or an independently localized
      // exact original frame scope, not a crop from a different sample.
      if original_frame(o).is_none_or(|t|t.ordinal!=ord||!t.direct){continue;}
      let Some(b)=o.normalized_bounds else{continue;};let overlap_area=overlap(envelope,b);if overlap_area<=0.{continue;}foreground_refs.extend(r.source_facts.clone());foreground_refs.extend(o.source_facts.clone());covers.push(json!({"conditionalMotionHypothesis":model["conditionalProjectedMotionHypothesis"],"actualOriginalInterveningSourceOrdinal":ord,"actualOriginalInterveningRasterSha256":pin,"actualOriginalSourceForegroundOccurrenceId":o.id,"actualIndependentOriginalVisibleLayerRoleRelationId":r.id,"actualOriginalForegroundSourceProjectionBox":b,"conditionalUnobservedRoleProjectionEnvelope":envelope,"actualProjectedEnvelopeForegroundBoxIntersectionArea":overlap_area,"actualOriginalInterveningRoleNonlocalizationWitness":sample,"actualDistinctOriginalForegroundNotCandidateTrajectoryMember":true,"actualProjectedEnvelopeFullyContainedInForegroundBox":b[0]<=envelope[0]&&b[1]<=envelope[1]&&b[2]>=envelope[2]&&b[3]>=envelope[3],"conditionalProjectedCoverCompatibleWithHypothesizedRoleTrajectory":true,"actualProjectedBoxIntersectionNotVerifiedForegroundMaskCoverageOrPhysicalOcclusion":true,"actualOriginalSourceFactReferences":proof(r.source_facts.iter().chain(&o.source_facts).cloned().collect())}));}}}
    let registration_deficit=reg_complete&&!regs_rows.is_empty()&&regs_rows.iter().all(|v|v["conditionalObservedRoleCenterCompatibleWithSharedImagePlaneRegistration"]==false);let registration_possible=regs_rows.iter().any(|v|v["conditionalObservedRoleCenterCompatibleWithSharedImagePlaneRegistration"]==true);
    if gap||displacement||!regs_rows.is_empty(){let mut refs=comp.refs.clone();refs.extend(a.refs.clone());refs.extend(b.refs.clone());refs.extend(catalogue_refs);refs.extend(reg_refs);refs.extend(foreground_refs);
     for alt in &alternatives{refs.extend(alt["actualOriginalEarlierFitSourceFactReferences"].as_array().into_iter().flatten().filter_map(|x|serde_json::from_value::<SourceRef>(x.clone()).ok()));}
     let role_context=role_context(scene,world,a,b);for r in &role_context{refs.extend(r.1.clone());}let role_context=role_context.into_iter().map(|(r,_)|r).collect::<Vec<_>>();let refs=proof(refs);
     let row=json!({"actualConditionalSceneInterpretationId":world["conditionalSceneInterpretationId"],"actualEarlierAndLaterConditionalRoleSemanticContexts":role_context,"actualConditionalSourceRoleTrajectoryComponentId":comp.id,"actualEarlierOriginalRoleObservationIds":a.ids,"actualLaterOriginalRoleObservationIds":b.ids,"actualOriginalRecordingSourceRoot":a.root,"actualEarlierAndLaterOriginalSourceOrdinals":[a.ordinal,b.ordinal],"actualEarlierAndLaterOriginalRasterPins":[a.pin,b.pin],"actualEarlierAndLaterOriginalObservedCenterGuards":[obs_box(a),obs_box(b)],"actualProjectedCenterDisplacementGuardedIntervalXY":[delta_lo,delta_hi],"actualGuardedProjectedCenterChangeSupported":displacement,"actualInterveningSampleObserverInventory":samples,"actualInterveningSourceObserverInventoryCompleteWithinGrant":inventory_complete,"actualOriginalSampleGapOrUnresolvedRoleObservation":gap,"actualConditionalCompetingProjectedTrajectoryAlternatives":alternatives,"actualSharedOriginalSourceImagePlaneRegistrationComparisons":regs_rows,"actualRegisteredRoleDisplacementBeyondAllRetainedDistributedSourceRegistrationAlternatives":registration_deficit,"actualRoleDisplacementCompatibleWithSomeRetainedDistributedSourceRegistration":registration_possible,"actualConditionalPossibleProjectedForegroundObstructionAlternatives":covers,"actualOriginalRoleRecurrenceRelationIds":comp.links,"actualOriginalSourceFactReferences":refs,"actualUnobservedSourceRoleVisibilityOrPhysicalMotionCauseNotEstablished":true,"actualProjectedMotionCounterfactualAlternativesNotObservedPhysicalFuture":true});let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if bytes.saturating_add(cost)<=memory{bytes+=cost;out.push(row);}else{complete=false;}
    }
    // Only *after* assessing alternatives may this actual earlier source
    // endpoint enter the fit prefix used for the next observed transition.
    if global_ok{for p in &observations[..i]{if !charge(work,1){complete=false;global_ok=false;break;}if !constrain(&mut global,p,a){global_ok=false;break;}}}
   }
  }
 }
 Ok((out,complete&&*work>0))
}

/// Introduce grounded *conditional* world premises, not world facts. Source
/// role aliases and original sample pins must still be admitted, and the
/// earlier fit and held selection are distinct from the subsequent actual
/// observation. Typed model-family literals are not name references.
pub(super) fn premises(scene:&Scene,wid:&str,rows:&[Value],grounding:&mut super::super::source_native_spatiotemporal_mechanism::Grounding,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(),String>{
 use super::super::source_native_spatiotemporal_mechanism::Premise;
 let mut bytes=0u64;for row in rows{stop(c)?;if !charge(work,1){break;}
  if row["actualConditionalSceneInterpretationId"]!=wid||row["actualUnobservedSourceRoleVisibilityOrPhysicalMotionCauseNotEstablished"]!=true||row["actualProjectedMotionCounterfactualAlternativesNotObservedPhysicalFuture"]!=true{continue;}
  let(Some(root),Some(aord),Some(bord),Some(ap),Some(bp))=(row["actualOriginalRecordingSourceRoot"].as_str(),row["actualEarlierAndLaterOriginalSourceOrdinals"][0].as_u64(),row["actualEarlierAndLaterOriginalSourceOrdinals"][1].as_u64(),row["actualEarlierAndLaterOriginalRasterPins"][0].as_str().filter(|v|valid_pin(v)),row["actualEarlierAndLaterOriginalRasterPins"][1].as_str().filter(|v|valid_pin(v)))else{continue;};if aord>=bord{continue;}
  let endpoint=|field:&str,ord:u64,pin:&str|->Option<Seen>{let ids=serde_json::from_value::<Vec<String>>(row[field].clone()).ok()?;let o=observation(scene,&ids)?;(o.root==root&&o.ordinal==ord&&o.pin==pin&&o.ids==ids).then_some(o)};
  let(Some(a),Some(b),Some(refs))=(endpoint("actualEarlierOriginalRoleObservationIds",aord,ap),endpoint("actualLaterOriginalRoleObservationIds",bord,bp),qualified_refs(&row["actualOriginalSourceFactReferences"]))else{continue;};
  if a.fact!=b.fact||a.refs.iter().chain(&b.refs).any(|r|!refs.contains(r)){continue;}
  let Some(recurrence)=row["actualOriginalRoleRecurrenceRelationIds"].as_array()else{continue;};if recurrence.is_empty()||recurrence.iter().any(|id|!id.as_str().and_then(|id|scene.relations.get(id)).is_some_and(|r|r.relation==RelationKind::RoleRecurrence&&!r.source_facts.is_empty())){continue;}
  let(aid,bid)=(&a.ids[0],&b.ids[0]);let pair=vec![json!(aid),json!(bid)];let subjects=vec![aid.clone(),bid.clone()];let mut candidates=Vec::<(Atom,Vec<String>,Value)>::new();
  let base=json!({"actualConditionalSceneInterpretationId":wid,"actualExactNativeOriginalMotionVisibilityReceiptDigest":fingerprint(row),"actualOriginalRoleRecurrenceRelationIds":recurrence,"actualEarlierAndLaterOriginalRoleObservationIds":[a.ids,b.ids],"actualEarlierAndLaterOriginalSourceOrdinals":[aord,bord],"actualEarlierAndLaterOriginalRasterPins":[ap,bp],"actualOriginalSourceRoleAssociationAndProjectionConditionalNotPhysicalCause":true});
  if row["actualOriginalSampleGapOrUnresolvedRoleObservation"]==true{
   candidates.push((atom("source_original_role_reobservation_with_unresolved_visibility",pair.clone(),false),subjects.clone(),json!({"actualQualifiedNativeRoleObservationTransition":base,"actualInterveningOriginalSourceObserverInventory":row["actualInterveningSampleObserverInventory"]})));
  }
  if row["actualGuardedProjectedCenterChangeSupported"]==true{
   candidates.push((atom("source_original_guarded_role_projected_center_change",pair.clone(),false),subjects.clone(),json!({"actualQualifiedNativeRoleObservationTransition":base,"actualOriginalGuardedProjectedDisplacementInterval":row["actualProjectedCenterDisplacementGuardedIntervalXY"]})));
  }
  for alt in row["actualConditionalCompetingProjectedTrajectoryAlternatives"].as_array().into_iter().flatten(){
   let(Some(kind),Some(compatible),Some(fit_rows))=(alt["conditionalProjectedMotionHypothesis"].as_str(),alt["conditionalObservedLaterRoleCompatibleWithEarlierMotionHypothesis"].as_bool(),alt["actualEarlierFitOriginalSourceObservations"].as_array())else{continue;};
   if alt["actualHeldEarlierSourceOrdinal"]!=aord||alt["actualLaterOriginalSourceOrdinal"]!=bord||alt["conditionalHeldEarlierObservedRoleInsideProjectedModelGuard"]!=true||alt["actualHeldEarlierSampleNotUsedInFit"]!=true||alt["actualLaterOriginalSampleNotUsedInFitOrEarlierQualification"]!=true||fit_rows.len()<2||fit_rows.iter().any(|r|{let Some(ord)=r["actualOriginalSourceOrdinal"].as_u64().filter(|n|*n<aord)else{return true;};let Some(pin)=r["actualOriginalSourceRasterSha256"].as_str()else{return true;};r["actualOriginalRoleOccurrenceIds"].as_array().is_none_or(|ids|ids.is_empty()||ids.iter().any(|id|!id.as_str().and_then(|id|scene.occurrences.get(id)).is_some_and(|o|o.source_root==root&&original_recording_frame(o).is_some_and(|f|f.tracked&&f.pin==pin&&f.ordinal==ord&&f.fact==a.fact))))}){continue;}
   let mut args=pair.clone();args.push(json!(kind));candidates.push((atom("source_original_role_projected_motion_model_compatible",args,!compatible),subjects.clone(),json!({"actualQualifiedNativeRoleObservationTransition":base,"actualConditionalIndependentEarlierFitAndHeldModel":alt,"actualCompatibilityNotPhysicalTrajectoryTruth":true})));
  }
  for (field,predicate) in [("actualRegisteredRoleDisplacementBeyondAllRetainedDistributedSourceRegistrationAlternatives","source_original_role_shared_registration_inadequate"),("actualRoleDisplacementCompatibleWithSomeRetainedDistributedSourceRegistration","source_original_role_shared_registration_compatible")]{if row[field]==true{candidates.push((atom(predicate,pair.clone(),false),subjects.clone(),json!({"actualQualifiedNativeRoleObservationTransition":base,"actualOriginalImagePlaneRegistrationAlternatives":row["actualSharedOriginalSourceImagePlaneRegistrationComparisons"],"actualImagePlaneRegistrationNotPhysicalCameraCause":true})));}}
  for cover in row["actualConditionalPossibleProjectedForegroundObstructionAlternatives"].as_array().into_iter().flatten(){
   let(Some(fg),Some(rid),Some(pin),Some(ord))=(cover["actualOriginalSourceForegroundOccurrenceId"].as_str(),cover["actualIndependentOriginalVisibleLayerRoleRelationId"].as_str(),cover["actualOriginalInterveningRasterSha256"].as_str(),cover["actualOriginalInterveningSourceOrdinal"].as_u64())else{continue;};
   if ord<=aord||ord>=bord||cover["actualDistinctOriginalForegroundNotCandidateTrajectoryMember"]!=true||cover["actualOriginalInterveningRoleNonlocalizationWitness"]["actualOriginalSourceSampleOrdinal"]!=ord||cover["actualOriginalInterveningRoleNonlocalizationWitness"]["actualOriginalSourceRasterSha256"]!=pin||cover["actualOriginalInterveningRoleNonlocalizationWitness"]["actualSourceRoleObserverAlternatives"].as_array().is_none_or(|x|x.is_empty()||x.iter().any(|a|a["actualExactAdmittedCurrentOriginalTrackProjectionAvailable"]==true))||cover["conditionalProjectedCoverCompatibleWithHypothesizedRoleTrajectory"]!=true||cover["actualProjectedBoxIntersectionNotVerifiedForegroundMaskCoverageOrPhysicalOcclusion"]!=true||!scene.occurrences.get(fg).is_some_and(|o|matches!(&o.scope,Scope::Raster{pin:p,..}if p==pin))||!scene.relations.get(rid).is_some_and(|r|r.from==fg&&observed_relation_meaning(scene,r).is_some_and(|m|!m.cross_scope&&m.predicate=="source_visible_foreground_of")){continue;}
   candidates.push((atom("source_original_role_possible_projected_foreground_cover",vec![json!(aid),json!(fg),json!(bid)],false),vec![aid.clone(),fg.into(),bid.clone()],json!({"actualQualifiedNativeRoleObservationTransition":base,"actualConditionalProjectedOcclusionAlternative":cover,"actualPhysicalOcclusionEstablished":false})));
  }
  for (atom,subjects,witness) in candidates{stop(c)?;if !charge(work,1){return Ok(());}if atom.validate(true).is_err(){continue;}let size=crate::cognition::engineering::resident_bytes(&witness)?.saturating_add(crate::cognition::engineering::resident_bytes(&json!(refs))?).saturating_add(384);if bytes.saturating_add(size)>memory{return Ok(());}bytes+=size;
   grounding.cross.entry(wid.into()).or_default().push(Premise{atom,subjects,refs:refs.clone(),witness});
  }
 }
 Ok(())
}
/// Ordinary rendering only of actual admitted source transitions. Every
/// interpretation remains tied to its source-role mapping, independent
/// observed endpoint and tested-in-source comparison, not invented facts.
pub(super) fn statements(v:&Value)->Vec<String>{
 let mut rows=v["actualConditionalMultiviewSourceStateTrajectoryWorlds"].as_array().into_iter().flatten().flat_map(|w|w["actualNativeOriginalRoleMotionAndVisibilityTransitions"].as_array().into_iter().flatten()).collect::<Vec<_>>();
 rows.sort_by_key(|r|std::cmp::Reverse((r["actualConditionalPossibleProjectedForegroundObstructionAlternatives"].as_array().map_or(0,Vec::len),r["actualRegisteredRoleDisplacementBeyondAllRetainedDistributedSourceRegistrationAlternatives"]==true,r["actualConditionalCompetingProjectedTrajectoryAlternatives"].as_array().map_or(0,Vec::len),r["actualInterveningSampleObserverInventory"].as_array().map_or(0,Vec::len),r["actualGuardedProjectedCenterChangeSupported"]==true)));
 let mut out=vec![];let mut handled=BTreeSet::new();for r in rows{
  let Some(component)=r["actualConditionalSourceRoleTrajectoryComponentId"].as_str()else{continue;};let key=fingerprint(&(component,&r["actualEarlierAndLaterOriginalSourceOrdinals"],&r["actualEarlierAndLaterOriginalRasterPins"],&r["actualEarlierAndLaterConditionalRoleSemanticContexts"],&r["actualConditionalCompetingProjectedTrajectoryAlternatives"]));if !handled.insert(key){continue;}
  let labels=r["actualEarlierAndLaterConditionalRoleSemanticContexts"].as_array().into_iter().flatten().filter_map(|x|x["actualConditionalRolePhrase"].as_str()).filter(|x|!x.starts_with("unnamed original source region")).collect::<BTreeSet<_>>();
  let role=if labels.len()==1{format!("the candidate ‘{}’ role",labels.iter().next().unwrap())}else if !labels.is_empty(){format!("the candidate role interpreted as {}",labels.into_iter().map(|x|format!("‘{x}’")).collect::<Vec<_>>().join(" or "))}else{"a conditionally corresponding original source role".into()};
  let(a,b)=(&r["actualEarlierAndLaterOriginalSourceOrdinals"][0],&r["actualEarlierAndLaterOriginalSourceOrdinals"][1]);
  let mut parts=vec![format!("Original sampled views {a} and {b} conditionally reobserve {role}.")];
  if r["actualGuardedProjectedCenterChangeSupported"]==true{parts.push("Its image-projected center changed beyond the retained original localization guards.".into());}
  let missed=r["actualInterveningSampleObserverInventory"].as_array().into_iter().flatten().filter(|g|g["actualSourceRoleObserverAlternatives"].as_array().into_iter().flatten().all(|w|w["actualExactAdmittedCurrentOriginalTrackProjectionAvailable"]!=true)).count();
  if missed>0{parts.push(format!("In {missed} independently specified intervening original sampled view(s), no unique current role track was admitted. That does not establish physical disappearance."));}else if r["actualOriginalSampleGapOrUnresolvedRoleObservation"]==true{parts.push("Intermediate role visibility remains unresolved where original samples or localized observations are missing.".into());}
  let mut supported=vec![];let mut opposed=vec![];for m in r["actualConditionalCompetingProjectedTrajectoryAlternatives"].as_array().into_iter().flatten().filter(|m|m["conditionalHeldEarlierObservedRoleInsideProjectedModelGuard"]==true){let Some(k)=m["conditionalProjectedMotionHypothesis"].as_str()else{continue;};let k=k.replace('-', " ");match m["conditionalObservedLaterRoleCompatibleWithEarlierMotionHypothesis"].as_bool(){Some(true)=>supported.push(k),Some(false)=>opposed.push(k),None=>{}}}
  if !supported.is_empty(){parts.push(format!("Earlier independently held source observations support a conditional {} model compatible with the later observed endpoint.",supported.join(" or ")));}
  if !opposed.is_empty(){parts.push(format!("The later observed endpoint contradicts the earlier independently supported {} model under its projected guards.",opposed.join(" or ")));}
  if r["actualRegisteredRoleDisplacementBeyondAllRetainedDistributedSourceRegistrationAlternatives"]==true{parts.push("The role center change is not explained by any retained independently supported shared image-plane registration; the physical cause is still open.".into());}
  else if r["actualRoleDisplacementCompatibleWithSomeRetainedDistributedSourceRegistration"]==true{parts.push("A shared original image-plane registration could explain the apparent shift; a physical camera or object cause was not established.".into());}
  if !r["actualConditionalPossibleProjectedForegroundObstructionAlternatives"].as_array().is_none_or(Vec::is_empty){parts.push("A measured original foreground projection intersected an independently supported conditional intervening role envelope. It is a possible geometric obstruction, not confirmation of physical occlusion.".into());}
  out.push(parts.join(" "));
 }out
}
