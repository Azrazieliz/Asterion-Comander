//! Re-associate separated original source tracklets across an actually
//! sampled but unlocalized interval. Earlier-only projected dynamics,
//! independent original-resolution structure, and distinct competing source
//! roles remain separate witnesses. A qualified alternative is a native
//! conditional source-role reference, not recovered hidden pixels, physical
//! identity, verified occlusion or a modification of scene recurrence.
use super::*;

#[path="source_native_role_reobservation_chain.rs"] mod role_chain;
const VERSION:&str="asterion.control.native-original-tracklet-reassociation/1";
type FrameKey=(String,String,u64,String);
type ViewKey=(String,String,u64,u64,u64);
#[derive(Clone)]
struct OriginalView<'a>{root:String,fact:String,epoch:u64,role:u64,ordinal:u64,pin:String,raw:&'a Value,receipt:String,structure:Option<String>,landmark:Option<String>,crop:String,refs:Vec<SourceRef>}
struct Views<'a>{rows:Vec<OriginalView<'a>>,by_view:BTreeMap<ViewKey,Vec<usize>>,by_frame:BTreeMap<FrameKey,Vec<usize>>,complete:bool}
fn key(o:&OriginalView)->FrameKey{(o.root.clone(),o.fact.clone(),o.ordinal,o.pin.clone())}
fn view_summary(o:&OriginalView)->Value{json!({"actualOriginalSourceRoot":o.root,"actualOriginalSourceFactId":o.fact,"actualDerivedEpochAndRole":[o.epoch,o.role],"actualOriginalSourceOrdinal":o.ordinal,"actualOriginalSourceRasterPin":o.pin,"actualOriginalDirectViewReceiptDigest":o.receipt,"actualOriginalDirectStructureReceiptDigest":o.structure,"actualOriginalDirectLandmarkReceiptDigest":o.landmark,"actualOriginalCropPin":o.crop})}
fn views<'a>(s:&'a Interaction,endpoint_frames:&BTreeSet<FrameKey>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Views<'a>,String>{
    let mut out=Views{rows:vec![],by_view:BTreeMap::new(),by_frame:BTreeMap::new(),complete:true};let mut bytes=0u64;let facts=Facts::new(s);
    for(root,fs) in s.evidence.original_visual_facts().filter(|(r,_)|r.starts_with("reviewed-highres-projected-video:")){
        for f in fs{
            stop(c)?;
            if f.atom.negative||f.epistemic!=Epistemic::Hypothesis||!f.valid.contains(s.time)||f.sources.len()!=1||f.sources[0]!=root||f.atom.predicate!="recording_highres_projected_scene_context"||f.atom.arguments.first().and_then(Value::as_str)!=Some(root){continue;}
            let Some(body)=f.atom.arguments.get(1)else{continue;};
            let refs=facts.refs([f.id.clone()],&BTreeSet::from([root.to_owned()]));if refs.is_empty(){continue;}
            for role_row in body["actualOriginalHighResolutionRoleSemantics"].as_array().into_iter().flatten(){
                let(Some(epoch),Some(role))=(role_row["derivedEpochId"].as_u64(),role_row["derivedRoleId"].as_u64())else{out.complete=false;continue;};
                for raw in role_row["actualOriginalHighResolutionSourceRoleViewReceipts"].as_array().into_iter().flatten(){
                    stop(c)?;
                    let(Some(ordinal),Some(pin),Some(crop))=(raw["originalOrdinal"].as_u64(),raw["actualOriginalHighResolutionRasterSha256"].as_str().filter(|p|valid_pin(p)),raw["actualOriginalHighResolutionCropSha256"].as_str().filter(|p|valid_pin(p)))else{out.complete=false;continue;};
                    if !endpoint_frames.contains(&(root.to_owned(),f.id.clone(),ordinal,pin.into())){continue;}if !charge(work,1){out.complete=false;return Ok(out);}
                    if raw["physicalIdentityOrObjectExtentEstablished"]!=false||box4(&raw["normalizedSourceBoxFromConditionalDerivedGeometry"]).is_none()||
                        !body["actualOriginalToDerivedSourceFrameProjections"].as_array().into_iter().flatten().any(|r|r["sourceOrdinal"]==ordinal&&r["actualOriginalHighResolutionRasterSha256"]==pin&&r["derivedBoundedTrackingRasterSha256"]==raw["derivedTrackingRasterSha256"]){out.complete=false;continue;}
                    // Direct structures are admitted by the original evidence
                    // contract; keep uninspected role views as unresolved
                    // competitors, not falsely low-scoring negatives.
                    let direct=&raw["actualDirectOriginalResolutionRegionStructure"];
                    let structure=if direct["actualSourceRasterSha256"]==pin&&direct["actualSourcePixelCoordinateAuthority"]=="actual-original-high-resolution-raster"&&
                        direct["actualClassIndependentRegionStructures"].as_array().is_some_and(|r|r.len()==1&&r[0]["actualNativeSourceRegionId"]==role&&r[0]["actualRequestedSourceRegionBox"]==raw["normalizedSourceBoxFromConditionalDerivedGeometry"]){Some(fingerprint(direct))}else{None};
                    let landmark=control_perception_core::source_native_region_correspondence::original_role_landmark_receipt_digest(raw);let receipt=fingerprint(raw);let v=OriginalView{root:root.into(),fact:f.id.clone(),epoch,role,ordinal,pin:pin.into(),raw,receipt,structure,landmark,crop:crop.into(),refs:refs.clone()};
                    let cost=crate::cognition::engineering::resident_bytes(&view_summary(&v))?.saturating_mul(2).saturating_add(384);
                    if bytes.saturating_add(cost)>memory{out.complete=false;continue;}bytes+=cost;
                    let by=(root.to_owned(),f.id.clone(),epoch,role,ordinal);
                    if out.by_view.get(&by).is_some_and(|ids|ids.iter().any(|&i|out.rows[i].receipt==v.receipt)){continue;}
                    let i=out.rows.len();out.by_frame.entry(key(&v)).or_default().push(i);out.by_view.entry(by).or_default().push(i);out.rows.push(v);
                }
            }
        }
    }
    Ok(out)
}
fn source_view(scene:&Scene,id:&str,views:&Views)->Option<usize>{
    let o=scene.occurrences.get(id)?;let f=original_recording_frame(o).filter(|f|f.tracked)?;
    let epoch=f.namespace.strip_prefix(&format!("{}:epoch:",o.source_root))?.parse::<u64>().ok()?;
    let fields=recording_projection_geometry(o)?["actualConditionalNativeOriginalRoleSampleProjection"]["actualSameSampleOriginalHighResolutionCropReinspection"].as_object()?;
    let receipt=fields.get("actualOriginalHighResolutionCropReinspectionReceiptSha256")?.as_str().filter(|s|valid_pin(s))?;
    let structure=fields.get("actualDirectOriginalHighResolutionStructureReceiptDigest")?.as_str().filter(|s|valid_pin(s))?;
    let crop=fields.get("actualOriginalHighResolutionCropSha256")?.as_str().filter(|s|valid_pin(s))?;
    let mut rows=views.by_view.get(&(o.source_root.clone(),f.fact.into(),epoch,f.role,f.ordinal))?.iter().copied().filter(|&i|{
        let v=&views.rows[i];v.pin==f.pin&&v.receipt==receipt&&v.structure.as_deref()==Some(structure)&&v.crop==crop&&
        box4(&v.raw["normalizedSourceBoxFromConditionalDerivedGeometry"])==o.normalized_bounds&&
        v.refs.iter().all(|r|o.source_facts.contains(r))
    });
    let i=rows.next()?;rows.next().is_none().then_some(i)
}
fn endpoint_view(scene:&Scene,o:&Seen,views:&Views)->Option<usize>{
    let ids=o.ids.iter().map(|id|source_view(scene,id,views)).collect::<Option<BTreeSet<_>>>()?;
    // Multiple non-identical source views of one projected slot remain
    // observer alternatives. No traversal-order choice teaches identity.
    (ids.len()==1).then(||*ids.first().unwrap())
}

#[derive(Clone)]
struct Tracklet{id:String,nodes:BTreeSet<String>,members:BTreeSet<String>,obs:Vec<Seen>,links:Vec<String>,refs:Vec<SourceRef>}
fn tracklets(scene:&Scene,components:&[Component],work:&mut u64,c:&AtomicBool)->Result<(Vec<Tracklet>,bool),String>{
    let mut out=vec![];let mut represented=BTreeSet::new();let mut complete=true;
    for comp in components{
        stop(c)?;represented.extend(comp.members.values().flatten().cloned());
        if comp.ambiguous{if comp.members.values().flatten().any(|id|scene.occurrences.get(id).is_some_and(|o|o.source_root.starts_with("reviewed-highres-projected-video:"))){complete=false;}continue;}
        let mut groups=BTreeMap::<(String,String),BTreeMap<u64,Vec<String>>>::new();
        for id in comp.members.values().flatten(){
            if !charge(work,1){return Ok((out,false));}
            let Some(o)=scene.occurrences.get(id).filter(|o|o.source_root.starts_with("reviewed-highres-projected-video:"))else{continue;};
            let Some(f)=original_recording_frame(o).filter(|f|f.tracked)else{continue;};
            groups.entry((o.source_root.clone(),f.fact.into())).or_default().entry(f.ordinal).or_default().push(id.clone());
        }
        for((root,fact),frames) in groups{
            stop(c)?;let members=frames.values().flatten().cloned().collect::<BTreeSet<_>>();
            let mut adjacency=BTreeMap::<String,Vec<String>>::new();let mut links=vec![];let mut refs=vec![];
            for id in &comp.links{
                if !charge(work,1){return Ok((out,false));}
                let Some(r)=scene.relations.get(id)else{continue;};
                if r.relation!=RelationKind::RoleRecurrence||!members.contains(&r.from)||!members.contains(&r.to)||r.source_facts.is_empty(){continue;}
                adjacency.entry(r.from.clone()).or_default().push(r.to.clone());adjacency.entry(r.to.clone()).or_default().push(r.from.clone());links.push(id.clone());refs.extend(r.source_facts.clone());
            }
            // Do not derive motion through a shortcut via another source
            // coordinate system. The fit tracklet must be connected using
            // its own selected/revalidated original recording role links.
            if members.len()!=comp.members.values().map(Vec::len).sum::<usize>()||links.len()!=comp.links.len(){
                let mut visited=BTreeSet::new();let mut stack=members.first().cloned().into_iter().collect::<Vec<_>>();
                while let Some(id)=stack.pop(){if !charge(work,1){return Ok((out,false));}if visited.insert(id.clone()){stack.extend(adjacency.get(&id).into_iter().flatten().cloned());}}
                if visited!=members{complete=false;continue;}
            }
            let obs=frames.values().map(|ids|observation(scene,ids).filter(|o|o.ids.len()==ids.len())).collect::<Option<Vec<_>>>();
            let Some(obs)=obs.filter(|v|!v.is_empty()&&v.iter().all(|o|o.root==root&&o.fact==fact))else{complete=false;continue;};
            let nodes=members.iter().filter_map(|id|scene.occurrences.get(id)).map(|o|o.source_node.clone()).collect::<BTreeSet<_>>();
            refs.extend(obs.iter().flat_map(|o|o.refs.clone()));let id=fingerprint(&(&comp.id,&root,&fact,&members,&links));
            out.push(Tracklet{id,nodes,members,obs,links,refs:proof(refs)});
        }
    }
    // A genuinely new, independently observed later singleton is a
    // candidate role even when no incoming source recurrence exists.
    for o in scene.occurrences.values().filter(|o|o.source_root.starts_with("reviewed-highres-projected-video:")&&!represented.contains(&o.id)){
        stop(c)?;if !charge(work,1){return Ok((out,false));}
        let Some(v)=observation(scene,&[o.id.clone()])else{continue;};
        let id=fingerprint(&(&o.id,"unlinked-exact-original-role-observation"));
        out.push(Tracklet{id,nodes:BTreeSet::from([o.source_node.clone()]),members:BTreeSet::from([o.id.clone()]),obs:vec![v.clone()],links:vec![],refs:v.refs});
    }
    Ok((out,complete))
}

#[derive(Clone)]struct Comparison{distance:f64,aligned:bool,persistent:bool,landmark_distance:Option<f64>,receipt:Value}
struct Memo{rows:BTreeMap<(usize,usize),Option<Comparison>>,bytes:u64,complete:bool}
fn compare(views:&Views,a:usize,b:usize,memo:&mut Memo,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Option<Comparison>,String>{
    if let Some(v)=memo.rows.get(&(a,b)){return Ok(v.clone());}
    stop(c)?;let x=&views.rows[a];let y=&views.rows[b];
    // Account for actual independently inspected source parts before
    // invoking the native local transform/held-position comparison.
    let count=|v:&OriginalView|v.raw["actualDirectOriginalResolutionRegionStructure"]["actualClassIndependentRegionStructures"][0]["actualDirectSourceStructureParts"].as_array().map_or(0,Vec::len) as u64;
    let cost=1u64.saturating_add(count(x).saturating_mul(count(y)).saturating_add(31)/32);
    if !charge(work,cost){memo.complete=false;return Ok(None);}
    let mut local_work=*work/3;let local_initial=local_work;let result=control_perception_core::source_native_region_correspondence::compare_independent_original_role_views_granted(x.epoch,x.role,x.raw,y.epoch,y.role,y.raw,&mut local_work,memory/3,c)?;*work=work.saturating_sub(local_initial.saturating_sub(local_work));
    let result=result.and_then(|v|{
        let raw=&v["actualOriginalDirectStructureComparison"];let distance=v["actualClassIndependentDirectOriginalStructureDistance"].as_f64().filter(|x|x.is_finite()&&*x>=0.)?;
        let aligned=raw["actualConditionalLocalGeometryTransform"].is_object();
        let persistent=aligned&&raw["conditionalIndependentOriginalLocalGeometryAlignmentSupported"]==true&&raw["independentCoarsePositionsNotUsedForLocalTransformFit"]==true&&raw["actualIndependentHeldOriginalCoarsePositionCount"].as_u64().unwrap_or(0)>=1&&raw["actualMatchedObservedCoarsePositionCoverage"].as_f64().is_some_and(|x|x>=0.75)&&distance<0.24;
        let landmark=&v["actualIndependentOriginalVisibleLocalLandmarkComparison"];let landmark_distance=if landmark["conditionalIndependentlyHeldOriginalVisibleLandmarkAlignmentSupported"]==true&&landmark["actualAllSelectedLandmarkPairsCompared"]==true{landmark["actualOriginalVisibleLocalCorrespondenceDistance"].as_f64().filter(|x|x.is_finite()&&*x>=0.&&*x<0.7)}else{None};Some(Comparison{distance,aligned,persistent,landmark_distance,receipt:v})
    });
    let cost=match &result{Some(r)=>crate::cognition::engineering::resident_bytes(&r.receipt)?.saturating_mul(2),None=>64};
    if memo.bytes.saturating_add(cost)<=memory{memo.bytes+=cost;memo.rows.insert((a,b),result.clone());}
    Ok(result)
}
fn roster_complete(scene:&Scene,views:&Views,o:&Seen)->bool{
    views.complete&&scene.occurrences.values().filter(|p|p.source_root==o.root&&original_recording_frame(p).is_some_and(|f|f.tracked&&f.fact==o.fact&&f.ordinal==o.ordinal&&f.pin==o.pin)).all(|p|source_view(scene,&p.id,views).is_some())
}
fn competitors(scene:&Scene,views:&Views,a:usize,b:usize,old:&Seen,new:&Seen,target:&Comparison,memo:&mut Memo,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Value,bool),String>{
 let mut forward=vec![];let mut reverse=vec![];let(mut unresolved,mut landmark_unresolved)=(0usize,0usize);
 let initial_complete=roster_complete(scene,views,old)&&roster_complete(scene,views,new);let mut full=initial_complete;
 let earlier=views.by_frame.get(&key(&views.rows[a])).map(Vec::as_slice).unwrap_or(&[]);let later=views.by_frame.get(&key(&views.rows[b])).map(Vec::as_slice).unwrap_or(&[]);
 for(fixed,roster,forward_dir)in [(a,later,true),(b,earlier,false)]{for &i in roster{stop(c)?;if *work==0{full=false;break;}if i==(if forward_dir{b}else{a}){continue;}
  let result=if forward_dir{compare(views,fixed,i,memo,work,memory,c)?}else{compare(views,i,fixed,memo,work,memory,c)?};
  if let Some(v)=result{if !v.aligned{unresolved+=1;}if v.landmark_distance.is_none(){landmark_unresolved+=1;}let row=(v.distance,v.landmark_distance,json!({"actualOriginalCompetingRoleView":view_summary(&views.rows[i]),"actualOriginalCompetingStructureComparisonDigest":fingerprint(&v.receipt),"actualIndependentOriginalStructureDistance":v.distance,"actualOriginalHeldLocalAlignmentAvailable":v.aligned,"actualIndependentOriginalVisibleLandmarkDistance":v.landmark_distance,"actualIndependentVisibleLandmarkAlignmentAvailable":v.landmark_distance.is_some()}));if forward_dir{forward.push(row);}else{reverse.push(row);}}
  else{unresolved+=1;landmark_unresolved+=1;}
 }}
 forward.sort_by(|x,y|x.0.total_cmp(&y.0));reverse.sort_by(|x,y|x.0.total_cmp(&y.0));let fnn=later.len().saturating_sub(1);let rnn=earlier.len().saturating_sub(1);
 let fm=forward.first().map(|r|r.0-target.distance);let rm=reverse.first().map(|r|r.0-target.distance);
 let fl=target.landmark_distance.and_then(|t|forward.iter().filter_map(|r|r.1).min_by(f64::total_cmp).map(|d|d-t));let rl=target.landmark_distance.and_then(|t|reverse.iter().filter_map(|r|r.1).min_by(f64::total_cmp).map(|d|d-t));
 let margin=|v:Option<f64>,count:usize|if count==0{v.is_none()}else{v.is_some_and(|x|x>0.018)};
 let all=full&&memo.complete&&forward.len()==fnn&&reverse.len()==rnn;
 let coarse=all&&unresolved==0&&target.persistent&&margin(fm,fnn)&&margin(rm,rnn);let local=all&&landmark_unresolved==0&&target.landmark_distance.is_some()&&margin(fl,fnn)&&margin(rl,rnn);let qualified=coarse||local;
 Ok((json!({"actualOriginalEarlierAndLaterRoleInspectionInventoryComplete":initial_complete,"actualAllAdmittedDistinctSourceViewCompetitorsCompared":all,
  "actualOriginalForwardCompetingSourceViewCount":fnn,"actualOriginalReverseCompetingSourceViewCount":rnn,"actualOriginalUnresolvedCoarseEndpointComparisonCount":unresolved,"actualOriginalUnresolvedLandmarkEndpointComparisonCount":landmark_unresolved,"actualUnresolvedDistinctSourceViewComparisonCount":if coarse{unresolved}else if local{landmark_unresolved}else{unresolved.max(landmark_unresolved)},
  "actualOriginalForwardStructureDistanceMargin":fm,"actualOriginalReverseStructureDistanceMargin":rm,"actualOriginalForwardLandmarkDistanceMargin":fl,"actualOriginalReverseLandmarkDistanceMargin":rl,
  "actualOriginalForwardCompetingEndpointComparisons":forward.into_iter().map(|r|r.2).collect::<Vec<_>>(),"actualOriginalReverseCompetingEndpointComparisons":reverse.into_iter().map(|r|r.2).collect::<Vec<_>>(),
  "conditionalReciprocalIndependentOriginalCoarseStructurePreference":coarse,"conditionalReciprocalIndependentOriginalVisibleLandmarkPreference":local,"conditionalReciprocalIndependentOriginalStructurePreference":qualified,"actualDistinctObservationMechanismCompetitionNotMixedMetrics":true,"sameClassOrCropDataNotDistinctOrSamePhysicalObjectEvidence":true}),qualified))
}
fn motion(track:&Tracklet,later:&Seen,samples:&[Value],work:&mut u64,c:&AtomicBool)->Result<Vec<Value>,String>{
    if track.obs.len()<3{return Ok(vec![]);}
    let (held,fit)=track.obs.split_last().unwrap();let mut alternatives=vec![];
    if let Some(v)=predictions(Fit{kind:"stationary-projected-role",rows:fit,v:Velocity{lo:[0.,0.],hi:[0.,0.]}},held,later,samples,work,c)?{alternatives.push(v);}
    let mut velocity=unbounded();let mut complete=true;let mut feasible=true;
    'pairs:for (i,a) in fit.iter().enumerate(){for b in fit.iter().skip(i+1){if !charge(work,1){complete=false;break 'pairs;}if !constrain(&mut velocity,a,b){feasible=false;break 'pairs;}}}
    if complete&&feasible&&finite_velocity(velocity){if let Some(v)=predictions(Fit{kind:"earlier-constant-projected-velocity",rows:fit,v:velocity},held,later,samples,work,c)?{alternatives.push(v);}}
    if complete&&!feasible{if let Some((start,v))=recent_feasible_suffix(fit,work,c)?{if start>0{if let Some(row)=predictions(Fit{kind:"recent-earlier-constant-projected-velocity",rows:&fit[start..],v},held,later,samples,work,c)?{alternatives.push(row);}}}}
    Ok(alternatives)
}
fn unresolved_sample(r:&Value)->bool{
    r["actualSourceRoleObserverAlternatives"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(|s|
        s["actualExactAdmittedCurrentOriginalTrackProjectionAvailable"]==false&&matches!(s["actualOriginalSourceObserverState"].as_str(),Some("original-role-association-ambiguous"|"original-role-model-crop-observed-not-tracked"|"no-unique-native-role-localization-in-original-sampled-view"))))
}
fn rejected_world_link(scene:&Scene,world:&Value,a:&Tracklet,b:&Tracklet)->bool{
    world["actualConditionalSourceRecurrenceAssignments"].as_array().into_iter().flatten().filter(|r|r["conditionalSharedSourceRecurrenceSelected"]==false)
        .filter_map(|r|r["actualSourceRelationId"].as_str()).filter_map(|id|scene.relations.get(id)).any(|r|a.members.contains(&r.from)&&b.members.contains(&r.to)||a.members.contains(&r.to)&&b.members.contains(&r.from))
}
struct Candidate{first:usize,second:usize,appearance:bool,motion:bool,unresolved:bool,row:Value}
fn deferred(reason:&str)->Value{json!({"schema":VERSION,"actualOriginalTrackletCandidateRows":[],"actualCompleteOriginalTrackletAndEndpointCandidateInventory":false,"actualResourceDeferredOriginalTrackletCandidateReason":reason,"actualOriginalSourceVisibilityAndIdentityAlternativesRetained":true,"actualOriginalSharedSourceRecurrenceWorldUnmodified":true,"physicalObjectIdentityOrMotionEstablished":false})}
pub(in super::super) fn analyze(scene:&Scene,s:&Interaction,components:&[Component],world:&Value,component_inventory_complete:bool,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Value,String>{
    if !s.evidence.original_visual_facts().any(|(r,_)|r.starts_with("reviewed-highres-projected-video:")){return Ok(Value::Null);}
    if memory<8192||*work<16{return Ok(deferred("original-tracklet-reassociation-working-grant-insufficient"));}
    let (tracks,track_complete)=tracklets(scene,components,work,c)?;let registrations=registration_index(scene);let registration_starts=registrations.keys().map(|(ord,pin,_,_)|(*ord,pin.clone())).collect::<BTreeSet<_>>();let earlier_eligible=|t:&Tracklet|t.obs.len()>=3||t.obs.last().is_some_and(|o|registration_starts.contains(&(o.ordinal,o.pin.clone())));
    if tracks.len()<2||!tracks.iter().any(|t|earlier_eligible(t)){return Ok(if track_complete&&component_inventory_complete{Value::Null}else{deferred("original-tracklet-or-role-candidate-admission-deferred")});}
    // Only exact endpoint frames can participate in reciprocal original
    // structure arbitration. Avoid reconstructing crop receipts of every
    // intervening sample; those samples still enter the independent
    // original role localization catalogue below.
    let mut endpoint_frames=BTreeSet::<FrameKey>::new();
    let mut extrema=BTreeMap::<(&str,&str),(Option<u64>,u64)>::new();
    for t in &tracks{
        stop(c)?;let first=&t.obs[0];let last=t.obs.last().unwrap();
        let entry=extrema.entry((&first.root,&first.fact)).or_insert((None,0));
        entry.1=entry.1.max(first.ordinal);
        if earlier_eligible(t){entry.0=Some(entry.0.map_or(last.ordinal,|x|x.min(last.ordinal)));}
    }
    for t in &tracks{
        stop(c)?;let first=&t.obs[0];let last=t.obs.last().unwrap();let Some((earliest_fit_end,latest_start))=extrema.get(&(first.root.as_str(),first.fact.as_str()))else{continue;};
        if earlier_eligible(t)&&last.ordinal<*latest_start{endpoint_frames.insert((last.root.clone(),last.fact.clone(),last.ordinal,last.pin.clone()));}
        if earliest_fit_end.is_some_and(|x|x<first.ordinal){endpoint_frames.insert((first.root.clone(),first.fact.clone(),first.ordinal,first.pin.clone()));}
    }
    if endpoint_frames.is_empty(){return Ok(if track_complete&&component_inventory_complete{Value::Null}else{deferred("original-tracklet-or-role-candidate-admission-deferred")});}
    let views=views(s,&endpoint_frames,work,memory/4,c)?;
    let catalogue=source_catalogue(scene);let foreground=foreground_index(scene);
    let mut memo=Memo{rows:BTreeMap::new(),bytes:0,complete:true};let mut rows=Vec::<Candidate>::new();let mut bytes=0u64;
    let mut complete=track_complete&&views.complete&&component_inventory_complete&&scene.admission["actualResourceDeferredOriginalGraphNodes"].as_array().is_none_or(Vec::is_empty)&&scene.deferred_relation_count==0;
    // A missing physical resource or source alternative cannot turn a
    // plausible pair into a unique re-observation. Preserve unresolved
    // original candidate domains in both temporal directions.
    let mut uncertain_first=BTreeSet::new();let mut uncertain_second=BTreeSet::new();
    'earlier:for (i,a) in tracks.iter().enumerate(){
        stop(c)?;if !earlier_eligible(a){continue;}
        let old=a.obs.last().unwrap();
        for (j,b) in tracks.iter().enumerate(){
            stop(c)?;if !charge(work,1){complete=false;break 'earlier;}
            let new=&b.obs[0];
            if a.obs.len()<3&&!registrations.contains_key(&(old.ordinal,old.pin.clone(),new.ordinal,new.pin.clone())){continue;}
            if i==j||old.root!=new.root||old.fact!=new.fact||old.ordinal>=new.ordinal||old.pin==new.pin||rejected_world_link(scene,world,a,b){continue;}
            let (samples,sample_refs,sample_complete)=gap_samples(scene,&a.nodes,&catalogue,old,new,work,c)?;
            if !sample_complete{complete=false;uncertain_first.insert(i);uncertain_second.insert(j);continue;}
            let gaps=samples.iter().filter(|r|unresolved_sample(r)).cloned().collect::<Vec<_>>();
            if gaps.is_empty(){continue;}
            let (Some(ai),Some(bi))=(endpoint_view(scene,old,&views),endpoint_view(scene,new,&views))else{uncertain_first.insert(i);uncertain_second.insert(j);continue;};
            let Some(appearance)=compare(&views,ai,bi,&mut memo,work,memory/5,c)?else{uncertain_first.insert(i);uncertain_second.insert(j);continue;};
            let (competition,reciprocal)=competitors(scene,&views,ai,bi,old,new,&appearance,&mut memo,work,memory/5,c)?;
            let alternatives=motion(a,new,&gaps,work,c)?;
            let supported_motion=alternatives.iter().any(|m|m["conditionalHeldEarlierObservedRoleInsideProjectedModelGuard"]==true&&m["conditionalObservedLaterRoleCompatibleWithEarlierMotionHypothesis"]==true);
            let held_motion=alternatives.iter().any(|m|m["conditionalHeldEarlierObservedRoleInsideProjectedModelGuard"]==true&&m["conditionalObservedLaterRoleCompatibleWithEarlierMotionHypothesis"].is_boolean());
            let(regs,reg_refs,reg_complete)=registration(old,new,&registrations,work,c)?;if !reg_complete{complete=false;}
            let registration_support=reg_complete&&regs.iter().any(|r|r["conditionalObservedRoleCenterCompatibleWithSharedImagePlaneRegistration"]==true);
            let supported_trajectory=supported_motion||registration_support;let unresolved=!reciprocal||!held_motion&&!registration_support||*work==0;
            if !appearance.aligned&&appearance.landmark_distance.is_none()||!held_motion&&!registration_support{uncertain_first.insert(i);uncertain_second.insert(j);}
            // Visible source foreground membership may overlap a hypothesis
            // envelope; no hidden pixels or causal obstruction are filled in.
            let mut covers=vec![];let mut cover_refs=vec![];
            for m in alternatives.iter().filter(|m|m["conditionalHeldEarlierObservedRoleInsideProjectedModelGuard"]==true&&m["conditionalObservedLaterRoleCompatibleWithEarlierMotionHypothesis"]==true){
                for g in m["actualHypotheticalInterveningRoleProjectionEnvelopes"].as_array().into_iter().flatten(){
                    let(Some(ord),Some(pin),Some(envelope))=(g["actualOriginalInterveningSampleOrdinal"].as_u64(),g["actualOriginalInterveningRasterSha256"].as_str(),serde_json::from_value::<Box4>(g["conditionalUnobservedProjectedRoleRegionEnvelope"].clone()).ok())else{continue;};
                    let Some(sample)=gaps.iter().find(|r|r["actualOriginalSourceSampleOrdinal"]==ord&&r["actualOriginalSourceRasterSha256"]==pin)else{continue;};
                    for (o,r) in foreground.get(pin).into_iter().flatten(){
                        if !charge(work,1){complete=false;break;}if a.members.contains(&o.id)||b.members.contains(&o.id){continue;}
                        let Some(box_)=o.normalized_bounds else{continue;};let area=overlap(envelope,box_);if area<=0.{continue;}
                        let refs=proof(o.source_facts.iter().chain(&r.source_facts).cloned().collect());cover_refs.extend(refs.clone());
                        covers.push(json!({"actualOriginalInterveningSourceOrdinal":ord,"actualOriginalInterveningRasterSha256":pin,"actualOriginalForegroundSourceOccurrence":o.id,"actualIndependentOriginalVisibleLayerRelationId":r.id,"actualOriginalForegroundProjectionBox":box_,"conditionalUnobservedOriginalRoleEnvelope":envelope,"actualProjectedIntersection":area,"actualOriginalNonlocalizationWitness":sample,"actualOriginalPossibleForegroundCoverFactReferences":refs,"conditionalOriginalProjectedCoverNotPhysicalOcclusionOrUnseenPixelProof":true}));
                    }
                }
            }
            let mut refs=a.refs.clone();refs.extend(b.refs.clone());refs.extend(sample_refs);refs.extend(cover_refs);refs.extend(reg_refs);refs.extend(views.rows[ai].refs.clone());refs.extend(views.rows[bi].refs.clone());let context=role_context(scene,world,old,new).into_iter().map(|(r,p)|{refs.extend(p);r}).collect::<Vec<_>>();let refs=proof(refs);
            let row=json!({"actualConditionalSceneInterpretationId":world["conditionalSceneInterpretationId"],
                "actualEarlierOriginalTrackletId":a.id,"actualLaterOriginalTrackletId":b.id,"actualEarlierOriginalTrackletMemberOccurrences":a.members,"actualLaterOriginalTrackletMemberOccurrences":b.members,
                "actualEarlierOriginalTrackletSourceRecurrenceRelationIds":a.links,"actualLaterOriginalTrackletSourceRecurrenceRelationIds":b.links,
                "actualOriginalRecordingSourceRoot":old.root,"actualOriginalRecordingSourceFactId":old.fact,"actualEarlierAndLaterSourceOrdinals":[old.ordinal,new.ordinal],"actualEarlierAndLaterOriginalRasterPins":[old.pin,new.pin],
                "actualEarlierOriginalRoleObservationIds":old.ids,"actualLaterOriginalRoleObservationIds":new.ids,"actualIndependentlyNamedEndpointRoleContext":context,
                "actualEarlierAndLaterDirectOriginalRoleViews":[view_summary(&views.rows[ai]),view_summary(&views.rows[bi])],
                "actualIndependentlyHeldOriginalResolutionStructureComparison":appearance.receipt,"conditionalDirectOriginalStructurePersistenceSupported":appearance.persistent||appearance.landmark_distance.is_some(),"conditionalDirectOriginalCoarseStructurePersistenceSupported":appearance.persistent,"conditionalDirectOriginalVisibleLandmarkPersistenceSupported":appearance.landmark_distance.is_some(),"actualOriginalCompetingEndpointStructureComparisons":competition,
                "actualEarlierOnlyProjectedMotionModels":alternatives,"conditionalHeldEarlierFitModelSupportsObservedLaterRole":supported_motion,"conditionalQualifiedSharedOriginalRegistrationSupportsObservedLaterRole":registration_support,"conditionalObservedOriginalEndpointGeometricConsistency":supported_trajectory,
                "actualEarlierOriginalInterveningNonlocalizedRoleSamples":gaps,"actualOriginalSampledRoleNonlocalizationInventoryComplete":sample_complete,
                "actualSharedOriginalImagePlaneRegistrationAlternatives":regs,"actualPossibleProjectedForegroundObstructionAlternatives":covers,
                "actualOriginalSourceFactReferences":refs,"actualDerivedTrackerIdentityOrRepeatedClassNotReassociationEvidence":true,"physicalIdentityExtentOcclusionOrUnseenPixelsEstablished":false});
            let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);
            if bytes.saturating_add(cost)>memory/2{complete=false;uncertain_first.insert(i);uncertain_second.insert(j);continue;}bytes+=cost;
            rows.push(Candidate{first:i,second:j,appearance:reciprocal,motion:supported_trajectory,unresolved,row});
        }
    }
    complete&=memo.complete&&*work>0;
    let mut forward=BTreeMap::<usize,BTreeSet<usize>>::new();let mut reverse=BTreeMap::<usize,BTreeSet<usize>>::new();
    for r in &rows{
        // A plausible compatible pair which could not be fully resolved is
        // a competing assignment, rather than a discarded false negative.
        if r.appearance&&r.motion||r.unresolved&&r.row["conditionalDirectOriginalStructurePersistenceSupported"]==true&&r.motion{
            forward.entry(r.first).or_default().insert(r.second);reverse.entry(r.second).or_default().insert(r.first);
        }
    }
    let qualified=rows.iter_mut().filter_map(|r|{
        let unique=complete&&r.appearance&&r.motion&&!r.unresolved&&!uncertain_first.contains(&r.first)&&!uncertain_second.contains(&r.second)&&
            forward.get(&r.first).is_some_and(|a|a.len()==1)&&reverse.get(&r.second).is_some_and(|a|a.len()==1);
        r.row["actualCompleteOriginalTrackletCandidateInventory"]=json!(complete);
        r.row["actualCompetingLaterOriginalTrackletIds"]=json!(forward.get(&r.first).into_iter().flatten().map(|&j|&tracks[j].id).collect::<Vec<_>>());
        r.row["actualCompetingEarlierOriginalTrackletIds"]=json!(reverse.get(&r.second).into_iter().flatten().map(|&i|&tracks[i].id).collect::<Vec<_>>());
        r.row["actualOtherUnresolvedOriginalEndpointAlternativesRemain"]=json!(uncertain_first.contains(&r.first)||uncertain_second.contains(&r.second));
        r.row["conditionalReciprocalOriginalTrackletReassociationSupported"]=json!(unique);
        unique.then(||r.row["actualEarlierOriginalTrackletId"].clone())
    }).count();
    if rows.is_empty(){return Ok(if complete&&uncertain_first.is_empty()&&uncertain_second.is_empty(){Value::Null}else{deferred("original-direct-endpoint-or-role-alternatives-unresolved")});}
    let chain=role_chain::compose(scene,&rows.iter().map(|r|&r.row).collect::<Vec<_>>(),work,memory.saturating_sub(bytes)/2,c)?;
    Ok(json!({"schema":VERSION,"actualOriginalTrackletCandidateRows":rows.into_iter().map(|r|r.row).collect::<Vec<_>>(),"actualOriginalRoleReobservationChainContext":chain,
        "actualCompleteOriginalTrackletAndEndpointCandidateInventory":complete,"actualCandidateInventoryScope":"admitted exact original tracklets with either independently held earlier projected-motion sample support or source-qualified shared image-plane endpoint registration, and independently observed later roles","actualConditionallyQualifiedOriginalSourceReassociationCount":qualified,
        "actualUnresolvedEarlierOriginalTrackletInventoryCount":uncertain_first.len(),"actualUnresolvedLaterOriginalTrackletInventoryCount":uncertain_second.len(),
        "actualOriginalSourceVisibilityAndIdentityAlternativesRetained":true,"actualOriginalSharedSourceRecurrenceWorldUnmodified":true,"physicalObjectIdentityOrMotionEstablished":false}))
}

fn exact_endpoint(scene:&Scene,row:&Value,earlier:bool)->Option<Seen>{
    let i=if earlier{0usize}else{1usize};let field=if earlier{"actualEarlierOriginalRoleObservationIds"}else{"actualLaterOriginalRoleObservationIds"};
    let ids=serde_json::from_value::<Vec<String>>(row[field].clone()).ok()?;
    let o=observation(scene,&ids)?;let v=&row["actualEarlierAndLaterDirectOriginalRoleViews"][i];
    if o.ids!=ids||row["actualOriginalRecordingSourceRoot"]!=o.root||row["actualOriginalRecordingSourceFactId"]!=o.fact||
        row["actualEarlierAndLaterSourceOrdinals"][i]!=o.ordinal||row["actualEarlierAndLaterOriginalRasterPins"][i]!=o.pin||
        v["actualOriginalSourceRoot"]!=o.root||v["actualOriginalSourceFactId"]!=o.fact||v["actualOriginalSourceOrdinal"]!=o.ordinal||v["actualOriginalSourceRasterPin"]!=o.pin{return None;}
    if !ids.iter().all(|id|scene.occurrences.get(id).is_some_and(|p|{
        let Some(g)=recording_projection_geometry(p)else{return false;};let m=&g["actualConditionalNativeOriginalRoleSampleProjection"]["actualSameSampleOriginalHighResolutionCropReinspection"];
        m["actualOriginalHighResolutionCropReinspectionReceiptSha256"]==v["actualOriginalDirectViewReceiptDigest"]&&
        m["actualDirectOriginalHighResolutionStructureReceiptDigest"]==v["actualOriginalDirectStructureReceiptDigest"]&&
        m["actualDirectOriginalHighResolutionLandmarkReceiptDigest"]==v["actualOriginalDirectLandmarkReceiptDigest"]&&
        m["actualOriginalHighResolutionCropSha256"]==v["actualOriginalCropPin"]&&
        original_recording_frame(p).is_some_and(|f|v["actualDerivedEpochAndRole"][1]==f.role&&
            f.namespace.strip_prefix(&format!("{}:epoch:",o.root)).and_then(|e|e.parse::<u64>().ok()).is_some_and(|e|v["actualDerivedEpochAndRole"][0]==e))
    })){return None;}Some(o)
}
fn exact_members(scene:&Scene,row:&Value,refs:&[SourceRef],earlier:bool)->Option<BTreeSet<String>>{
    let (members,links)=if earlier{("actualEarlierOriginalTrackletMemberOccurrences","actualEarlierOriginalTrackletSourceRecurrenceRelationIds")}else{("actualLaterOriginalTrackletMemberOccurrences","actualLaterOriginalTrackletSourceRecurrenceRelationIds")};
    let members=serde_json::from_value::<BTreeSet<String>>(row[members].clone()).ok()?;
    if members.is_empty()||members.iter().any(|id|!scene.occurrences.get(id).is_some_and(|o|row["actualOriginalRecordingSourceRoot"]==o.source_root&&o.source_facts.iter().all(|r|refs.contains(r)))){return None;}
    let links=row[links].as_array()?;
    if earlier&&links.is_empty()&&(members.len()!=1||row["conditionalQualifiedSharedOriginalRegistrationSupportsObservedLaterRole"]!=true)||links.iter().any(|id|!id.as_str().and_then(|id|scene.relations.get(id)).is_some_and(|r|
        r.relation==RelationKind::RoleRecurrence&&members.contains(&r.from)&&members.contains(&r.to)&&!r.source_facts.is_empty()&&r.source_facts.iter().all(|r|refs.contains(r)))){return None;}
    Some(members)
}
fn admitted_fit(scene:&Scene,m:&Value,earlier:&Seen,later:&Seen,members:&BTreeSet<String>,refs:&[SourceRef])->bool{
    if m["actualHeldEarlierSourceOrdinal"]!=earlier.ordinal||m["actualLaterOriginalSourceOrdinal"]!=later.ordinal||
        m["actualDifferentHeldEarlierOriginalRoleObservationIds"]!=json!(earlier.ids)||m["actualLaterOriginalRoleObservationIds"]!=json!(later.ids)||
        m["actualHeldEarlierSampleNotUsedInFit"]!=true||m["actualLaterOriginalSampleNotUsedInFitOrEarlierQualification"]!=true||
        m["conditionalHeldEarlierObservedRoleInsideProjectedModelGuard"]!=true||m["conditionalObservedLaterRoleCompatibleWithEarlierMotionHypothesis"]!=true{return false;}
    let Some(rows)=m["actualEarlierFitOriginalSourceObservations"].as_array().filter(|r|r.len()>=2)else{return false;};
    if !rows.windows(2).all(|p|p[0]["actualOriginalSourceOrdinal"].as_u64()<p[1]["actualOriginalSourceOrdinal"].as_u64()){return false;}
    rows.iter().all(|r|{
        let Ok(ids)=serde_json::from_value::<Vec<String>>(r["actualOriginalRoleOccurrenceIds"].clone())else{return false;};let Some(o)=observation(scene,&ids)else{return false;};
        o.ids==ids&&o.ids.iter().all(|id|members.contains(id))&&o.refs.iter().all(|r|refs.contains(r))&&
        o.root==earlier.root&&o.fact==earlier.fact&&o.ordinal<earlier.ordinal&&r["actualOriginalSourceOrdinal"]==o.ordinal&&r["actualOriginalSourceRasterSha256"]==o.pin
    })
}
/// Re-admit source-bound candidate links as conditional, world-local rule
/// premises. Unlike original upstream tracker recurrence, the two distinct
/// tracklet identities still exist and are never merged. Stronger language
/// requires a complete reciprocal inventory and independently held fit.
pub(in super::super) fn premises(scene:&Scene,wid:&str,receipt:&Value,grounding:&mut super::super::super::source_native_spatiotemporal_mechanism::Grounding,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(),String>{
    use super::super::super::source_native_spatiotemporal_mechanism::Premise;
    if receipt["schema"]!=VERSION||receipt["actualOriginalSharedSourceRecurrenceWorldUnmodified"]!=true{return Ok(());}
    let catalogue=source_catalogue(scene);let registrations=registration_index(scene);let mut bytes=0u64;let mut strong_rows=Vec::<&Value>::new();
    for row in receipt["actualOriginalTrackletCandidateRows"].as_array().into_iter().flatten(){
        stop(c)?;if !charge(work,1){break;}
        if row["actualConditionalSceneInterpretationId"]!=wid||row["conditionalDirectOriginalStructurePersistenceSupported"]!=true||row["conditionalHeldEarlierFitModelSupportsObservedLaterRole"]!=true&&row["conditionalQualifiedSharedOriginalRegistrationSupportsObservedLaterRole"]!=true||row["physicalIdentityExtentOcclusionOrUnseenPixelsEstablished"]!=false{continue;}
        let (Some(a),Some(b),Some(refs))=(exact_endpoint(scene,row,true),exact_endpoint(scene,row,false),qualified_refs(&row["actualOriginalSourceFactReferences"]))else{continue;};
        let (Some(first),Some(second))=(exact_members(scene,row,&refs,true),exact_members(scene,row,&refs,false))else{continue;};
        if a.ordinal>=b.ordinal||a.pin==b.pin||!first.is_disjoint(&second)||a.ids.iter().any(|id|!first.contains(id))||b.ids.iter().any(|id|!second.contains(id))||a.refs.iter().chain(&b.refs).any(|r|!refs.contains(r)){continue;}
        let comparison=&row["actualIndependentlyHeldOriginalResolutionStructureComparison"];let direct=&comparison["actualOriginalDirectStructureComparison"];let endpoints=&row["actualEarlierAndLaterDirectOriginalRoleViews"];
        if comparison["schema"]!="asterion.control.independent-original-role-view-structure-comparison/1"||comparison["actualDerivedTrackerIdentityNotUsedAsComparisonEvidence"]!=true||
            comparison["actualOriginalRoleViewReceiptDigests"]!=json!([endpoints[0]["actualOriginalDirectViewReceiptDigest"],endpoints[1]["actualOriginalDirectViewReceiptDigest"]]){continue;}
        let coarse=direct["actualFirstOriginalDirectStructureEndpoint"]["actualDirectOriginalStructureReceiptSha256"]==endpoints[0]["actualOriginalDirectStructureReceiptDigest"]&&
            direct["actualSecondOriginalDirectStructureEndpoint"]["actualDirectOriginalStructureReceiptSha256"]==endpoints[1]["actualOriginalDirectStructureReceiptDigest"]&&
            direct["conditionalIndependentOriginalLocalGeometryAlignmentSupported"]==true&&direct["independentCoarsePositionsNotUsedForLocalTransformFit"]==true&&
            direct["actualIndependentHeldOriginalCoarsePositionCount"].as_u64().unwrap_or(0)>=1&&direct["actualMatchedObservedCoarsePositionCoverage"].as_f64().is_some_and(|v|v>=0.75)&&
            comparison["actualClassIndependentDirectOriginalStructureDistance"].as_f64().is_some_and(|v|v>=0.&&v<0.24);
        let lm=&comparison["actualIndependentOriginalVisibleLocalLandmarkComparison"];
        let local=lm["schema"]=="asterion.control.original-role-local-landmark-correspondence/1"&&lm["actualLocalLandmarkSupportsNeverOverlapWithinSource"]==true&&lm["actualHeldSourceLandmarksNeverUsedToChooseParameters"]==true&&lm["actualAllSelectedLandmarkPairsCompared"]==true&&lm["physicalIdentityOrCompleteObjectExtentEstablished"]==false&&
            endpoints[0]["actualOriginalDirectLandmarkReceiptDigest"].as_str().is_some_and(valid_pin)&&endpoints[1]["actualOriginalDirectLandmarkReceiptDigest"].as_str().is_some_and(valid_pin)&&lm["actualOriginalLandmarkReceiptDigests"]==json!([endpoints[0]["actualOriginalDirectLandmarkReceiptDigest"],endpoints[1]["actualOriginalDirectLandmarkReceiptDigest"]])&&lm["conditionalIndependentlyHeldOriginalVisibleLandmarkAlignmentSupported"]==true&&lm["actualOriginalVisibleLocalCorrespondenceDistance"].as_f64().is_some_and(|x|x>=0.&&x<0.7)&&{
            let fit=lm["actualOriginalFitPairOrdinals"].as_array();let held=lm["actualIndependentHeldPairOrdinals"].as_array();fit.zip(held).is_some_and(|(f,h)|h.len()>=2&&f.iter().all(|i|!h.contains(i))&&lm["actualCompetingVisibleLocalMapAlternatives"].as_array().into_iter().flatten().any(|m|m["conditionalOriginalVisibleLocalGeometrySupported"]==true&&m["actualOriginalFitLandmarkAnchorOrdinals"].as_array().is_some_and(|v|v.len()>=2&&v.iter().all(|i|f.contains(i)))&&m["actualIndependentHeldLandmarkComparisons"].as_array().is_some_and(|rows|rows.len()==h.len()&&rows.iter().all(|r|h.contains(&r["actualReciprocalLandmarkPairOrdinal"]))&&rows.iter().filter(|r|r["actualHeldPairWithinGuard"]==true&&r["actualHeldNormalizedResidual"].as_f64().zip(r["actualSourceLocalizationGuard"].as_f64()).is_some_and(|(a,b)|a>=0.&&a<=b)).count()>=2)))
        };
        if !coarse&&!local{continue;}
        let models=row["actualEarlierOnlyProjectedMotionModels"].as_array().into_iter().flatten().filter(|m|admitted_fit(scene,m,&a,&b,&first,&refs)).collect::<Vec<_>>();
        let registered=if row["conditionalQualifiedSharedOriginalRegistrationSupportsObservedLaterRole"]==true{let(regs,rrefs,complete)=registration(&a,&b,&registrations,work,c)?;complete&&rrefs.iter().all(|r|refs.contains(r))&&row["actualSharedOriginalImagePlaneRegistrationAlternatives"]==json!(regs)&&regs.iter().any(|r|r["conditionalObservedRoleCenterCompatibleWithSharedImagePlaneRegistration"]==true)}else{false};
        if models.is_empty()&&!registered{continue;}
        let nodes=first.iter().filter_map(|id|scene.occurrences.get(id)).map(|o|o.source_node.clone()).collect::<BTreeSet<_>>();
        let (samples,sample_refs,sample_complete)=gap_samples(scene,&nodes,&catalogue,&a,&b,work,c)?;
        let gaps=samples.iter().filter(|r|unresolved_sample(r)).collect::<Vec<_>>();
        if !sample_complete||gaps.is_empty()||row["actualEarlierOriginalInterveningNonlocalizedRoleSamples"]!=json!(gaps)||sample_refs.iter().any(|r|!refs.contains(r)){continue;}
        let competition=&row["actualOriginalCompetingEndpointStructureComparisons"];
        let margin=|field:&str,count:&str|competition[count].as_u64().is_some_and(|n|if n==0{competition[field].is_null()}else{competition[field].as_f64().is_some_and(|v|v>0.018)});
        let coarse_preference=coarse&&(competition["conditionalReciprocalIndependentOriginalCoarseStructurePreference"]==true||competition["conditionalReciprocalIndependentOriginalCoarseStructurePreference"].is_null()&&competition["conditionalReciprocalIndependentOriginalStructurePreference"]==true)&&margin("actualOriginalForwardStructureDistanceMargin","actualOriginalForwardCompetingSourceViewCount")&&margin("actualOriginalReverseStructureDistanceMargin","actualOriginalReverseCompetingSourceViewCount");
        let local_preference=local&&competition["conditionalReciprocalIndependentOriginalVisibleLandmarkPreference"]==true&&competition["actualOriginalUnresolvedLandmarkEndpointComparisonCount"]==0&&margin("actualOriginalForwardLandmarkDistanceMargin","actualOriginalForwardCompetingSourceViewCount")&&margin("actualOriginalReverseLandmarkDistanceMargin","actualOriginalReverseCompetingSourceViewCount");
        let strong=receipt["actualCompleteOriginalTrackletAndEndpointCandidateInventory"]==true&&row["actualCompleteOriginalTrackletCandidateInventory"]==true&&
            row["conditionalReciprocalOriginalTrackletReassociationSupported"]==true&&row["actualOtherUnresolvedOriginalEndpointAlternativesRemain"]==false&&
            competition["actualOriginalEarlierAndLaterRoleInspectionInventoryComplete"]==true&&competition["actualAllAdmittedDistinctSourceViewCompetitorsCompared"]==true&&
            competition["actualUnresolvedDistinctSourceViewComparisonCount"]==0&&competition["conditionalReciprocalIndependentOriginalStructurePreference"]==true&&(coarse_preference||local_preference)&&
            row["actualCompetingLaterOriginalTrackletIds"]==json!([row["actualLaterOriginalTrackletId"]])&&row["actualCompetingEarlierOriginalTrackletIds"]==json!([row["actualEarlierOriginalTrackletId"]]);
        let (aid,bid)=(&a.ids[0],&b.ids[0]);let pair=vec![json!(aid),json!(bid)];
        let subjects=vec![aid.clone(),bid.clone()];let mut candidates=vec![];
        let proof=json!({"actualConditionalSceneInterpretationId":wid,
            "actualExactNativeOriginalTrackletReassociationReceiptDigest":fingerprint(row),
            "actualEarlierAndLaterOriginalRoleObservationIds":[a.ids,b.ids],
            "actualEarlierAndLaterOriginalSourceOrdinals":[a.ordinal,b.ordinal],
            "actualEarlierAndLaterOriginalRasterPins":[a.pin,b.pin],
            "actualIndependentSourceStructureComparisonDigest":fingerprint(comparison),"actualIndependentOriginalVisibleLandmarkPreference":local_preference,"actualIndependentOriginalCoarseStructurePreference":coarse_preference,
            "actualEarlierSourceTrackletRecurrenceRelationIds":row["actualEarlierOriginalTrackletSourceRecurrenceRelationIds"],
            "actualLaterSourceTrackletRecurrenceRelationIds":row["actualLaterOriginalTrackletSourceRecurrenceRelationIds"],
            "actualOriginalInterveningNonlocalizationWitnesses":gaps,"actualIndependentSharedImagePlaneEndpointRegistrationSupported":registered,"actualIndependentlyNamedEndpointRoleContext":row["actualIndependentlyNamedEndpointRoleContext"],"actualEndpointConceptNamesNotPhysicalIdentityProof":true,
            "actualOriginalSharedSourceRecurrenceWorldUnmodified":true,"physicalIdentityEstablished":false});
        candidates.push((atom(if strong{"source_original_role_reobservation_with_unresolved_visibility"}else{"source_original_role_reassociation_candidate"},pair.clone(),false),subjects.clone(),json!({"actualNativeTrackletReassociation":proof,"actualConditionalIndependentEndpointAlternatives":competition,"actualIndependentEarlierFitAndHeldModels":models,"actualUniqueConditionalSourceRoleAssociation":strong})));
        if strong{
            strong_rows.push(row);
            if registered{candidates.push((atom("source_original_role_shared_image_plane_registers_endpoints",pair.clone(),false),subjects.clone(),json!({"actualNativeTrackletReassociation":proof,"actualIndependentOriginalImagePlaneRegistrationAlternatives":row["actualSharedOriginalImagePlaneRegistrationAlternatives"],"conditionalSourceImagePlaneRegistrationNotPhysicalCameraOrRoleMotion":true})));}
            for m in models{
                let Some(kind)=m["conditionalProjectedMotionHypothesis"].as_str()else{continue;};let mut args=pair.clone();args.push(json!(kind));
                candidates.push((atom("source_original_role_projected_motion_model_compatible",args,false),subjects.clone(),json!({"actualNativeTrackletReassociation":proof,"actualConditionalIndependentEarlierFitAndHeldModel":m,"actualCompatibilityNotPhysicalTrajectoryTruth":true})));
            }
            for cover in row["actualPossibleProjectedForegroundObstructionAlternatives"].as_array().into_iter().flatten(){
                let (Some(fg),Some(rid),Some(ord),Some(pin))=(cover["actualOriginalForegroundSourceOccurrence"].as_str(),cover["actualIndependentOriginalVisibleLayerRelationId"].as_str(),cover["actualOriginalInterveningSourceOrdinal"].as_u64(),cover["actualOriginalInterveningRasterSha256"].as_str())else{continue;};
                if first.contains(fg)||second.contains(fg)||ord<=a.ordinal||ord>=b.ordinal||!gaps.iter().any(|g|g["actualOriginalSourceSampleOrdinal"]==ord&&g["actualOriginalSourceRasterSha256"]==pin&&**g==cover["actualOriginalNonlocalizationWitness"])||
                    !scene.occurrences.get(fg).is_some_and(|o|matches!(&o.scope,Scope::Raster{pin:p,..}if p==pin)&&o.source_facts.iter().all(|r|refs.contains(r)))||
                    !scene.relations.get(rid).is_some_and(|r|r.from==fg&&r.source_facts.iter().all(|r|refs.contains(r))&&observed_relation_meaning(scene,r).is_some_and(|m|!m.cross_scope&&m.predicate=="source_visible_foreground_of"))||
                    !cover["actualProjectedIntersection"].as_f64().is_some_and(|x|x>0.){continue;}
                candidates.push((atom("source_original_role_possible_projected_foreground_cover",vec![json!(aid),json!(fg),json!(bid)],false),vec![aid.clone(),fg.into(),bid.clone()],json!({"actualNativeTrackletReassociation":proof,"actualConditionalProjectedOcclusionAlternative":cover,"actualPhysicalOcclusionEstablished":false})));
            }
        }
        for (atom,subjects,witness) in candidates{stop(c)?;if !charge(work,1){return Ok(());}if atom.validate(true).is_err(){continue;}let size=crate::cognition::engineering::resident_bytes(&witness)?.saturating_add(crate::cognition::engineering::resident_bytes(&json!(refs))?).saturating_add(384);
            if bytes.saturating_add(size)>memory{return Ok(());}bytes+=size;
            grounding.cross.entry(wid.into()).or_default().push(Premise{atom,subjects,refs:refs.clone(),witness});
        }
    }
    // Compose independently revalidated links only. The original source
    // route remains a conditional re-observation, never physical identity.
    let recomposed=role_chain::compose(scene,&strong_rows,work,memory.saturating_sub(bytes)/2,c)?;
    let admitted=&receipt["actualOriginalRoleReobservationChainContext"]["actualConditionalOriginalRoleReobservationChains"];
    for route in recomposed["actualConditionalOriginalRoleReobservationChains"].as_array().into_iter().flatten(){
        stop(c)?;if !charge(work,1){break;}
        if route["actualConditionalSceneInterpretationId"]!=wid||route["actualOrderedOriginalReobservationLinkWitnesses"].as_array().is_none_or(|v|v.len()<2)||!admitted.as_array().is_some_and(|v|v.iter().any(|r|r==route)){continue;}
        let (Some(a),Some(b),Some(refs))=(route["actualOriginalChainFirstAndLastRoleOccurrenceIds"][0][0].as_str(),route["actualOriginalChainFirstAndLastRoleOccurrenceIds"][1][0].as_str(),qualified_refs(&route["actualOriginalSourceFactReferences"]))else{continue;};
        let subjects=vec![a.to_owned(),b.to_owned()];let witness=json!({"actualNativeOriginalRoleReobservationChain":route,"actualIndependentlyQualifiedSourceLinksComposedWithoutPhysicalIdentityMerge":true,"actualAllUnobservedSourceGapsRemainUnresolved":true});
        let cost=crate::cognition::engineering::resident_bytes(&witness)?.saturating_mul(2).saturating_add(384);if bytes.saturating_add(cost)>memory{break;}bytes+=cost;
        let atom=atom("source_original_role_reobservation_with_unresolved_visibility",vec![json!(a),json!(b)],false);if atom.validate(true).is_ok(){grounding.cross.entry(wid.into()).or_default().push(Premise{atom,subjects,refs,witness});}
    }
    Ok(())
}
pub(in super::super) fn statements(receipt:&Value)->Vec<String>{
    if receipt["schema"]!=VERSION{return vec![];}let mut out=vec![];
    for row in receipt["actualOriginalTrackletCandidateRows"].as_array().into_iter().flatten().filter(|r|r["conditionalDirectOriginalStructurePersistenceSupported"]==true&&(r["conditionalHeldEarlierFitModelSupportsObservedLaterRole"]==true||r["conditionalQualifiedSharedOriginalRegistrationSupportsObservedLaterRole"]==true)){
        let Some(a)=row["actualEarlierAndLaterSourceOrdinals"][0].as_u64()else{continue;};let Some(b)=row["actualEarlierAndLaterSourceOrdinals"][1].as_u64()else{continue;};
        let gap=row["actualEarlierOriginalInterveningNonlocalizedRoleSamples"].as_array().map_or(0,Vec::len);let names=row["actualIndependentlyNamedEndpointRoleContext"].as_array().into_iter().flatten().filter_map(|r|r["actualConditionalRolePhrase"].as_str()).collect::<BTreeSet<_>>();
        let role=if names.len()==1{format!("the source role associated with ‘{}’",names.first().unwrap())}else{"a source-observed role".into()};
        let qualification=if row["conditionalReciprocalOriginalTrackletReassociationSupported"]==true{"Both endpoint role inventories support the same conditional correspondence."}else{"Other assignments or unexamined evidence remain possible; a unique correspondence is not established."};
        let geometry=if row["conditionalHeldEarlierFitModelSupportsObservedLaterRole"]==true&&row["conditionalQualifiedSharedOriginalRegistrationSupportsObservedLaterRole"]==true{"earlier projected motion and shared source image-plane registration"}else if row["conditionalQualifiedSharedOriginalRegistrationSupportsObservedLaterRole"]==true{"independently held shared image-plane endpoint alignment"}else{"earlier projected motion"};let feature=if row["conditionalDirectOriginalVisibleLandmarkPersistenceSupported"]==true{"Independently held visible source landmarks"}else{"Independently held original structure"};out.push(format!("In this conditional source interpretation, {role} at original sample {a} may correspond to the separately observed role at sample {b}, across {gap} source samples with unresolved localization. {feature} and {geometry} support this candidate. {qualification} The intervening pixels, physical object identity and cause of nonlocalization remain unobserved."));
    }
    if out.is_empty()&&receipt["actualCompleteOriginalTrackletAndEndpointCandidateInventory"]==false{out.push("Some original role re-association evidence or alternatives remain unresolved or resource-deferred; this does not establish that the earlier role ceased to exist or that the later role is unrelated.".into());}
    out
}
