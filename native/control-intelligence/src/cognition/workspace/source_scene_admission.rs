//! Resource-adaptive admission for canonical perceptual source observations.
//! Exact projection, original local measurement body and unlocalized source
//! context are different evidence types. A large witness cannot prevent
//! cheaper independently useful geometry, glyphs or other witnesses from
//! being admitted. Source-node contexts do not invent region locality.
use super::*;
use std::collections::VecDeque;
pub(super) struct Projection<'a>{
 pub node:&'a Node,pub geometry:&'a Value,pub labels:Vec<&'a Label>,pub measurements:Vec<&'a Value>,
}
pub(super) struct Context<'a>{pub node:&'a Node,pub labels:Vec<&'a Label>,pub measurements:Vec<&'a Value>}
#[derive(Clone,Copy)]enum Item<'a>{Label(&'a Label),Measurement(&'a Value)}
fn original_label(l:&Label)->bool{!l.kind.contains("objective")&&!l.kind.contains("user")&&!l.kind.contains("prior-memory")}
fn node_score(n:&Node,q:&BTreeSet<String>)->usize{n.labels.iter().filter(|l|original_label(l)).flat_map(|x|terms0(&x.value)).filter(|x|q.contains(x)).collect::<BTreeSet<_>>().len()}
fn witness(m:&Value)->Option<&str>{m["sourceWitnessFactId"].as_str()}
fn actual_pin(m:&Value)->Option<&str>{
 let keys=["actualSourceRasterSha256","actualOriginalSourceRasterSha256","actualOriginalRasterSha256","actualOriginalSelectedRasterSha256","originalRasterSha256"];
 keys.into_iter().find_map(|k|m[k].as_str().filter(|v|valid_pin(v))).or_else(||m["actualOriginalObserverAttributes"]["actualOriginalSourceRasterSha256"].as_str().filter(|v|valid_pin(v))).or_else(||m["actualCurrentSourceRegionReceipt"]["actualOriginalSourceRasterSha256"].as_str().filter(|v|valid_pin(v))).or_else(||m["actualSourceAppearanceReceipt"]["actualOriginalSourceRasterSha256"].as_str().filter(|v|valid_pin(v)))
}
fn projection_key(n:&Node,m:&Value)->Option<String>{
 let(s,b,t)=scope_of(n,m)?;Some(fingerprint(&(&s,b,t,witness(m))))
}
/// A measurement sharing an original source fact is local only if the
/// projection is independently uniquely bound at that fact/pin/clock, or the
/// actual measurement records the exact projected geometry. Otherwise retain
/// it once as source-node context rather than attaching it to each sample.
fn local(n:&Node,p:&Value,m:&Value,projections:&[&Value])->bool{
 let Some(f)=witness(p)else{return false;};if witness(m)!=Some(f){return false;}
 let Some((scope,b,t))=scope_of(n,p)else{return false;};
 let same=projections.iter().copied().filter(|x|witness(x)==Some(f)).collect::<Vec<_>>();
 match &scope{
  Scope::Raster{pin,..}=>{
   if let Some(mp)=actual_pin(m){if mp!=pin.as_str(){return false;}
    let compatible=same.iter().filter(|g|matches!(scope_of(n,g),Some((Scope::Raster{pin:p,..},_,_))if p==*pin)).count();
    if compatible==1{return true;}
    let explicit=m.get("normalizedBounds").or_else(||m.get("actualOriginalNormalizedSourceRegionBox")).or_else(||m.get("actualNormalizedSourceCropBox")).or_else(||m.get("actualOriginalRoleCropBox"));
    if b.is_some()&&explicit.is_some_and(|v|box4(v)==b){return true;}
    return false;
   }
   if m.get("sourceTimelineReceiptSha256").is_some()||m.get("actualNativeSourceEvent").is_some(){return false;}
  }
  Scope::Clock{clock,units}=>{
   if actual_pin(m).is_some(){return false;}
   if let Some(p)=m["sourceTimelineReceiptSha256"].as_str().or_else(||m["actualSourceTimelineReceiptSha256"].as_str()){
    if p!=clock{return false;}let compatible=same.iter().filter(|g|matches!(scope_of(n,g),Some((Scope::Clock{clock:p,..},_,_))if p==*clock)).count();if compatible==1{return true;}
   }
   if let Some(t)=t.as_ref(){
    let event=&m["actualNativeSourceEvent"];
    let ord=event["sourceStartOrdinal"].as_i64().zip(event["sourceEndOrdinal"].as_i64());
    let us=m["sourceStartUs"].as_i64().zip(m["sourceEndUs"].as_i64());
    if units=="ordinal"&&ord==Some((t.start,t.end))||units=="presentation-us"&&us==Some((t.start,t.end)){return true;}
   }
  }
  Scope::Artifact{..}=>return false,
 }
 same.len()==1
}
fn item_charge(item:Item<'_>)->Result<(u64,u64),String>{
 match item{Item::Label(l)=>Ok((2,(l.value.len()as u64+l.kind.len()as u64+l.witness.len()as u64).saturating_mul(2).saturating_add(384))),Item::Measurement(m)=>{let b=crate::cognition::engineering::resident_bytes(m)?.saturating_mul(2);Ok((2u64.saturating_add(b/4096),b.saturating_add(256)))}}
}
fn item_receipt(n:&Node,item:Item<'_>,scope:Option<&Value>)->Value{let(k,f,d)=match item{Item::Label(l)=>("source-label",Some(l.witness.as_str()),fingerprint(&(l.value.as_str(),l.kind.as_str(),l.witness.as_str()))),Item::Measurement(m)=>(m["kind"].as_str().unwrap_or("original-source-measurement"),witness(m),fingerprint(m))};json!({"actualOriginalSourceRoot":n.source,"actualOriginalSourceNode":n.id,"actualDeferredOriginalMeasurementKind":k,"actualOriginalSourceFactId":f,"actualExactDeferredSourceWitnessDigest":d,"actualDeferredSourceProjectionGeometryDigest":scope.map(fingerprint)})}
// The exact present objective's owned pixel alignment can influence
// attention order, independently of lexical labels. Never treat it as a
// class label, relation proof, or a score for a different request.
fn current_pixel_relevance<'a>(rows:impl IntoIterator<Item=&'a Value>,objective:&str)->f64{
 rows.into_iter().filter(|r|r["kind"]=="source-conditioned-original-objective-alignment"&&r["exactOriginalObjective"]==objective).filter_map(|r|r["actualOriginalSourceRegionEvidence"]["combinedUncalibratedRelevance"].as_f64().filter(|v|v.is_finite())).max_by(f64::total_cmp).unwrap_or(f64::NEG_INFINITY)
}
#[cfg(test)]
#[test]
fn current_pixel_relevance_is_bound_to_exact_objective_and_kind(){
 let row=|kind:&str,objective:&str,score:f64|json!({"kind":kind,"exactOriginalObjective":objective,"actualOriginalSourceRegionEvidence":{"combinedUncalibratedRelevance":score}});
 let rows=vec![row("source-conditioned-original-objective-alignment","present objective",0.2),row("source-conditioned-original-objective-alignment","previous objective",0.9),row("unrelated-kind","present objective",1.0)];
 assert_eq!(current_pixel_relevance(&rows,"present objective"),0.2);assert_eq!(current_pixel_relevance(&rows,"new correction"),f64::NEG_INFINITY);
}
pub(super) fn nodes<'a>(g:&'a Graph,facts:&Facts,objective:&str,grant:&Value,c:&AtomicBool)->Result<(Vec<Projection<'a>>,Vec<Context<'a>>,Value),String>{
 let q=terms0(objective);let work=grant["work"].as_u64().unwrap_or(10000);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let mut remaining_work=work/3;let mut remaining_memory=memory/5;
 let mut groups=BTreeMap::<(String,Scope),Vec<(&Node,&Value,(usize,bool,usize),f64)>>::new();let mut anchors=BTreeSet::new();
 for n in g.nodes.values(){stop(c)?;if node_score(n,&q)>0{anchors.insert(n.id.clone());}}
 let mut neighbor=BTreeSet::new();for l in &g.links{if anchors.contains(&l.from){neighbor.insert(l.to.clone());}if anchors.contains(&l.to){neighbor.insert(l.from.clone());}}
 let mut all_projections=BTreeMap::<String,Vec<&Value>>::new();
 for n in g.nodes.values(){stop(c)?;let roots=BTreeSet::from([n.source.clone()]);let score=node_score(n,&q);let pixel_rank=current_pixel_relevance(&n.measurements,objective);let degree=g.outgoing.get(&n.id).map_or(0,Vec::len)+g.incoming.get(&n.id).map_or(0,Vec::len);let mut seen=BTreeSet::new();
  for m in &n.measurements{let Some((scope,_,_))=scope_of(n,m)else{continue;};let Some(f)=witness(m)else{continue;};if facts.refs([f.into()],&roots).is_empty(){continue;}let Some(key)=projection_key(n,m)else{continue;};if !seen.insert(key){continue;}
   all_projections.entry(n.id.clone()).or_default().push(m);groups.entry((n.source.clone(),scope)).or_default().push((n,m,(score,neighbor.contains(&n.id),degree),pixel_rank));
  }
 }
 let mut queues=Vec::new();for ((root,scope),mut rows)in groups{rows.sort_by(|a,b|b.2.0.cmp(&a.2.0).then(b.3.total_cmp(&a.3)).then(b.2.cmp(&a.2)));let score=rows.first().map_or((0,false,0),|r|r.2);queues.push((score,root,scope,VecDeque::from(rows)));}queues.sort_by_key(|r|std::cmp::Reverse(r.0));let mut queues=VecDeque::from(queues);
 // Reserve the resources for exact semantic and local source witness bodies
 // as well as geometry. Large measurements are considered individually in
 // the next phase; no complete source node is charged as one opaque blob.
 let mut core_work=remaining_work/2;let mut core_mem=remaining_memory/2;let mut selected=Vec::<Projection>::new();let mut pending=Vec::new();let mut pending_count=0usize;let mut deferred_measurement_count=0usize;let mut pending_measurements=Vec::new();
 let mut selected_roots=BTreeSet::new();let mut selected_nodes=BTreeSet::new();
 while let Some((score,root,scope,mut rows))=queues.pop_front(){stop(c)?;let Some((n,m,_,_))=rows.pop_front()else{continue;};
  let cost=6u64;let bytes=crate::cognition::engineering::resident_bytes(m)?.saturating_mul(2).saturating_add(768);
  if cost<=core_work&&bytes<=core_mem{core_work-=cost;core_mem-=bytes;remaining_work-=cost;remaining_memory-=bytes;selected.push(Projection{node:n,geometry:m,labels:vec![],measurements:vec![]});selected_roots.insert(root.clone());selected_nodes.insert(n.id.clone());}
  else{pending_count+=1;if pending.len()as u64*256<memory/80{pending.push(json!({"actualSourceRoot":root,"actualOriginalSourceNode":n.id,"actualOriginalSourceScope":scope,"actualOriginalProjectionGeometryDigest":fingerprint(m),"actualOriginalSourceFactId":witness(m),"actualEstimatedRequiredWork":cost,"actualEstimatedRequiredMemoryBytes":bytes}));}}
  if !rows.is_empty(){queues.push_back((score,root,scope,rows));}
 }
 // Preserve each original graph witness exactly once in its unique local
 // projection, or as distinct unlocalized node context. The same label is
 // not propagated across different frames merely because a track reused an
 // internal node id.
 let mut contexts=Vec::<Context>::new();let mut plans=Vec::<(bool,usize,VecDeque<Item>)>::new();let mut by_node=BTreeMap::<String,Vec<usize>>::new();
 for(i,p)in selected.iter().enumerate(){by_node.entry(p.node.id.clone()).or_default().push(i);}
 for n in g.nodes.values(){stop(c)?;let roots=BTreeSet::from([n.source.clone()]);let admitted=by_node.get(&n.id).map(Vec::as_slice).unwrap_or(&[]);let projection_rows=all_projections.get(&n.id).map(Vec::as_slice).unwrap_or(&[]);
  let mut local_items=BTreeMap::<usize,Vec<Item>>::new();let mut context_items=Vec::<Item>::new();
  for l in n.labels.iter().filter(|l|original_label(l)){if facts.refs([l.witness.clone()],&roots).is_empty(){continue;}let matches=admitted.iter().copied().filter(|i|witness(selected[*i].geometry)==Some(l.witness.as_str())).collect::<Vec<_>>();
   let same_fact=projection_rows.iter().filter(|m|witness(m)==Some(l.witness.as_str())).count();
   if matches.len()==1&&same_fact==1{local_items.entry(matches[0]).or_default().push(Item::Label(l));}else{
    // Match an original glyph/text or event reading receipt itself, with
    // exact current source fact and unique local measurement projection.
    // The label's spelling alone never chooses a frame.
    let supports_label=|m:&Value|{let row=&m["actualOriginalVisualTextCandidate"];let event=&m["actualNativeSourceEvent"];let glyph=&m["actualOriginalObserverAttributes"];[row["actualLocalRecognizedTextCandidate"].as_str(),glyph["actualConditionalOriginalPixelGlyphText"].as_str(),event["kind"].as_str()].into_iter().flatten().any(|v|v==l.value)};
    let bound=matches.iter().copied().filter(|i|n.measurements.iter().filter(|m|witness(m)==Some(l.witness.as_str())&&supports_label(m)).any(|m|local(n,selected[*i].geometry,m,projection_rows))).collect::<Vec<_>>();
    if bound.len()==1{local_items.entry(bound[0]).or_default().push(Item::Label(l));}else{context_items.push(Item::Label(l));}
   }
  }
  for m in n.measurements.iter().filter(|m|scope_of(n,m).is_none()){let Some(f)=witness(m)else{continue;};if facts.refs([f.into()],&roots).is_empty(){continue;}let local_matches=admitted.iter().copied().filter(|i|local(n,selected[*i].geometry,m,projection_rows)).collect::<Vec<_>>();
   if local_matches.len()==1{local_items.entry(local_matches[0]).or_default().push(Item::Measurement(m));}else{context_items.push(Item::Measurement(m));}
  }
  let order=|item:&Item|std::cmp::Reverse(match item{Item::Label(l)=>(terms0(&l.value).intersection(&q).count(),2usize),Item::Measurement(m)=>(terms0(m["kind"].as_str().unwrap_or("")).intersection(&q).count(),1usize)});
  for (i,mut items)in local_items{items.sort_by_key(order);plans.push((false,i,VecDeque::from(items)));}
  if !context_items.is_empty(){context_items.sort_by_key(order);let i=contexts.len();contexts.push(Context{node:n,labels:vec![],measurements:vec![]});plans.push((true,i,VecDeque::from(context_items)));}
 }
 // Local source witness capacity is distributed across all admitted
 // projected roles. Unlocalized original source contexts receive their own
 // fair part, without pretending to be measured region properties.
 let mut plans=VecDeque::from(plans);let mut admitted_measurements=0usize;let mut admitted_labels=0usize;
 while let Some((context,i,mut items))=plans.pop_front(){stop(c)?;
  if remaining_work<2||remaining_memory<256{let mut remaining=VecDeque::from([(context,i,items)]);remaining.append(&mut plans);for (ctx,j,pending) in remaining{deferred_measurement_count=deferred_measurement_count.saturating_add(pending.len());if pending_measurements.len()as u64*384<memory/60{let(n,p)=if ctx{(contexts[j].node,None)}else{(selected[j].node,Some(selected[j].geometry))};pending_measurements.push(json!({"actualOriginalSourceRoot":n.source,"actualOriginalSourceNode":n.id,"actualDeferredSourceProjectionGeometryDigest":p.map(fingerprint),"actualRemainingOriginalSourceWitnessCount":pending.len(),"actualSourceWitnessAdmissionCursorDeferred":true}));}}break;}
  let Some(item)=items.pop_front()else{continue;};let (cost,bytes)=item_charge(item)?;
  if cost<=remaining_work&&bytes<=remaining_memory{remaining_work-=cost;remaining_memory-=bytes;match(context,item){(true,Item::Label(l))=>{contexts[i].labels.push(l);admitted_labels+=1;},(true,Item::Measurement(m))=>{contexts[i].measurements.push(m);admitted_measurements+=1;},(false,Item::Label(l))=>{selected[i].labels.push(l);admitted_labels+=1;},(false,Item::Measurement(m))=>{selected[i].measurements.push(m);admitted_measurements+=1;}}}
  else{deferred_measurement_count+=1;if pending_measurements.len()as u64*384<memory/60{let(n,p)=if context{(contexts[i].node,None)}else{(selected[i].node,Some(selected[i].geometry))};pending_measurements.push(item_receipt(n,item,p));}}
  if !items.is_empty(){plans.push_back((context,i,items));}
 }
 contexts.retain(|v|!v.labels.is_empty()||!v.measurements.is_empty());
 Ok((selected,contexts,json!({"schema":"asterion.control.adaptive-original-source-scene-admission/2","actualAdmittedOriginalGraphNodes":selected_nodes.len(),"actualAdmittedOriginalGraphProjections":by_node.values().map(Vec::len).sum::<usize>(),"actualAdmittedSourceRoots":selected_roots,"actualAdmittedOriginalSourceMeasurementBodies":admitted_measurements,"actualAdmittedOriginalSourceLabels":admitted_labels,"actualResourceDeferredOriginalGraphNodes":pending,"actualResourceDeferredOriginalGraphProjectionCount":pending_count,"actualResourceDeferredOriginalSourceWitnessCount":deferred_measurement_count,"actualResourceDeferredOriginalSourceWitnesses":pending_measurements,"actualSourceNodeAdmissionWorkRemaining":remaining_work,"actualSourceNodeAdmissionMemoryRemaining":remaining_memory,"unadmittedOriginalSourceNodesNotNegativeEvidence":true,"unlocalizedOriginalSourceContextNotProjectedFact":true})))
}
struct Cursor{scope:Scope,ids:Vec<String>,frontier:control_perception_core::vision::RankedPairFrontier}
impl Cursor{
 fn next(&mut self)->Option<(String,String)>{let(i,j)=self.frontier.next_pair()?;Some((self.ids[i].clone(),self.ids[j].clone()))}
 fn left(&self)->usize{self.frontier.remaining()}
}

fn guarded_recording_pair(scene:&mut Scene,a:&str,b:&str){
 let x=&scene.occurrences[a];let y=&scene.occurrences[b];if x.source_root!=y.source_root||x.scope!=y.scope||x.source_node==y.source_node{return;}
 let (Some(g),Some(h))=(recording_projection_geometry(x),recording_projection_geometry(y))else{return;};let refs=x.source_facts.iter().chain(&y.source_facts).cloned().collect::<Vec<_>>();let mut qualified=Vec::new();
 for(axis,kind,name)in [(0,RelationKind::LeftOf,"source-conditional-native-guarded-projected-role-center-left-of"),(1,RelationKind::Above,"source-conditional-native-guarded-projected-role-center-above")]{let Some(reverse)=super::super::source_native_recording_frame_projection::guarded_center(g,h,&x.source_root,&x.source_node,&y.source_node,axis)else{continue;};let(u,v,first,second,an,bn)=if reverse{(b,a,h,g,y.source_node.as_str(),x.source_node.as_str())}else{(a,b,g,h,x.source_node.as_str(),y.source_node.as_str())};
  if let Some(w)=super::super::source_native_recording_frame_projection::center_receipt(first,second,&x.source_root,an,bn,axis){qualified.push((u,v,kind,name,w));}}
 for(u,v,kind,name,w)in qualified{if let Some(id)=scene.relation(u,v,kind,name,Status::Conditional,refs.clone(),vec![]){if let Some(r)=scene.relations.get_mut(&id){if !r.source_attributes.contains(&w){r.source_attributes.push(w);}}}}
}
fn pair(scene:&mut Scene,revision:&mut source_unified_scene_memory::WorkingRevision,a:&str,b:&str)->bool{
 let x=&scene.occurrences[a];let y=&scene.occurrences[b];if x.source_node==y.source_node{return true;}if recording_projection_geometry(x).is_some()||recording_projection_geometry(y).is_some(){guarded_recording_pair(scene,a,b);return false;}let conditional=x.observation_kind.starts_with("conditional-")||y.observation_kind.starts_with("conditional-");if !conditional&&revision.reuse_pair(scene,a,b){return true;}if !conditional{revision.computed_pairs+=1;}
 let x=&scene.occurrences[a];let y=&scene.occurrences[b];let mut rels=Vec::new();if let (Some(a),Some(b))=(x.normalized_bounds,y.normalized_bounds){rels=geometry(a,b);}else if let(Some(a),Some(b))=(&x.source_interval,&y.source_interval){let ga=i64::try_from(a.guard).unwrap_or(i64::MAX);let gb=i64::try_from(b.guard).unwrap_or(i64::MAX);if a.end.saturating_add(ga)<b.start.saturating_sub(gb){rels.push((RelationKind::EarlierThan,false));}else if b.end.saturating_add(gb)<a.start.saturating_sub(ga){rels.push((RelationKind::EarlierThan,true));}}
 let mut refs=x.source_facts.clone();refs.extend(y.source_facts.clone());let expected=rels.len();let mut current=Vec::new();for(k,reverse)in rels{let(u,v)=if reverse{(b,a)}else{(a,b)};let label=if matches!(&scene.occurrences[u].scope,Scope::Artifact{..}){format!("serialized-source {}",named(k))}else{named(k).to_string()};if let Some(id)=scene.relation(u,v,k,&label,if conditional{Status::Conditional}else{Status::Measured},refs.clone(),vec![]){current.push(source_unified_scene_memory::reference(&scene.relations[&id]));}}
 if !conditional&&current.len()==expected{revision.retain_pair(a,b,current);}false
}
pub(super) fn pairs(scene:&mut Scene,revision:&mut source_unified_scene_memory::WorkingRevision,objective:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let q=terms0(objective);let work=grant["work"].as_u64().unwrap_or(10000);let mut remaining=work/7;let mut scopes=BTreeMap::<Scope,Vec<(String,usize,f64)>>::new();for o in scene.occurrences.values(){if o.normalized_bounds.is_none()&&o.source_interval.is_none(){continue;}let rank=o.source_cues.iter().flat_map(|x|terms0(&x.text)).filter(|x|q.contains(x)).collect::<BTreeSet<_>>().len();scopes.entry(o.scope.clone()).or_default().push((o.id.clone(),rank,current_pixel_relevance(&o.source_attributes,objective)));}
 let mut cursors=Vec::new();for(scope,mut ids)in scopes{ids.sort_by(|a,b|b.1.cmp(&a.1).then(b.2.total_cmp(&a.2)));if ids.len()>=2{cursors.push((ids[0].1,Cursor{scope,frontier:control_perception_core::vision::RankedPairFrontier::new(ids.len()),ids:ids.into_iter().map(|r|r.0).collect()}));}}cursors.sort_by_key(|r|std::cmp::Reverse(r.0));let mut active=VecDeque::from(cursors);let mut compared=0usize;let mut reused=0usize;let mut deferred=Vec::new();
 // Actual source links are already admitted before broad measurement
 // comparison. Resource slices rotate across coordinate domains, so a busy
 // image does not consume all work before a later video frame/document page.
 while let Some((rank,mut x))=active.pop_front(){stop(c)?;if remaining==0||scene.relations.len()>=scene.relation_limit{deferred.push(json!({"actualSourceScope":x.scope,"actualRemainingPotentialSourcePairs":x.left(),"actualCurrentFirstPairIndex":x.frontier.position().map(|p|p.0),"actualCurrentSecondPairIndex":x.frontier.position().map(|p|p.1),"actualPairTraversal":"ascending-rank-position-sum","actualOrderedSourceOccurrenceIds":x.ids}));continue;}if let Some((a,b))=x.next(){if pair(scene,revision,&a,&b){reused+=1;}else{remaining-=1;compared+=1;}if x.left()>0{active.push_back((rank,x));}}}
 Ok(json!({"actualFreshSourcePairComparisons":compared,"actualReusedOrEquivalentSourcePairs":reused,"actualResourceDeferredScopeComparisons":deferred,"actualFreshComparisonWorkRemaining":remaining,"deferredComparisonsNotNegativeEvidence":true}))
}
