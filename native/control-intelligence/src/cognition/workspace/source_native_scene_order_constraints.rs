//! Shared partial-order reconstruction from independently qualified original
//! source observations. A scene need not have an identified object class,
//! fixed layer count or complete visibility for its relational constraints
//! to be useful. Local layer evidence may be incompatible with a single
//! global layering (e.g. interleaving surfaces); never resolve such a cycle
//! by deleting an original observation or inventing a depth assignment.
use super::*;
use crate::cognition::semantic::Atom;
use std::collections::VecDeque;

const VERSION:&str="asterion.control.native-original-scene-partial-order-model/1";
#[derive(Clone,Copy,Debug,Eq,PartialEq,Ord,PartialOrd,Serialize)]
#[serde(rename_all="kebab-case")]
enum Family { HorizontalExtent, VerticalExtent, GuardedHorizontalCenter, GuardedVerticalCenter, StrictEnclosure, SourceClock, ConditionalVisibleLayer }
impl Family {
 fn predicate(self)->(&'static str,&'static str){match self{
  Self::HorizontalExtent=>("source_scene_projected_left_of","source_scene_projected_right_of"),
  Self::VerticalExtent=>("source_scene_projected_above","source_scene_projected_below"),
  Self::GuardedHorizontalCenter=>("source_guarded_projected_role_center_left_of","source_guarded_projected_role_center_right_of"),
  Self::GuardedVerticalCenter=>("source_guarded_projected_role_center_above","source_guarded_projected_role_center_below"),
  Self::StrictEnclosure=>("source_scene_projected_contains","source_scene_projected_inside"),
  Self::SourceClock=>("source_scene_strictly_before","source_scene_strictly_after"),
  Self::ConditionalVisibleLayer=>("source_conditional_global_visible_layer_precedes","source_conditional_global_visible_layer_follows"),
 }}
}
#[derive(Clone,Serialize)] #[serde(rename_all="camelCase")]
struct Edge { from:String,to:String,relation_id:String }
fn family(scene:&Scene,r:&Relation)->Option<Family>{
 if r.source_facts.is_empty(){return None;}
 let(a,b)=(scene.occurrences.get(&r.from)?,scene.occurrences.get(&r.to)?);
 if a.scope!=b.scope||a.source_facts.is_empty()||b.source_facts.is_empty()||a.id==b.id{return None;}
 if r.status==Status::Measured{return Some(match r.relation{
  RelationKind::LeftOf=>{let(a,b)=(a.normalized_bounds?,b.normalized_bounds?);if a[2]>=b[0]{return None;}Family::HorizontalExtent},
  RelationKind::Above=>{let(a,b)=(a.normalized_bounds?,b.normalized_bounds?);if a[3]>=b[1]{return None;}Family::VerticalExtent},
  RelationKind::Contains=>{let(a,b)=(a.normalized_bounds?,b.normalized_bounds?);if a==b||a[0]>b[0]||a[1]>b[1]||a[2]<b[2]||a[3]<b[3]{return None;}Family::StrictEnclosure},
  RelationKind::EarlierThan=>{let(a,b)=(a.source_interval.as_ref()?,b.source_interval.as_ref()?);let end=(a.end as i128)+(a.guard as i128);let start=(b.start as i128)-(b.guard as i128);if end>=start{return None;}Family::SourceClock},
  _=>return None,
 });}
 // Never feed previously derived order edges back into model construction.
 if a.source_root!=b.source_root{return None;}
 let m=observed_relation_meaning(scene,r)?;if m.cross_scope{return None;}
 Some(match m.predicate{
  "source_guarded_projected_role_center_left_of"=>Family::GuardedHorizontalCenter,
  "source_guarded_projected_role_center_above"=>Family::GuardedVerticalCenter,
  "source_visible_foreground_of"=>Family::ConditionalVisibleLayer,
  _=>return None,
 })
}
fn charge(work:&mut u64,n:u64)->bool{if *work<n{*work=0;false}else{*work-=n;true}}
fn edge_components(edges:&[Edge])->Vec<(BTreeSet<String>,Vec<Edge>)>{
 let mut incident=BTreeMap::<String,Vec<usize>>::new();for(i,e)in edges.iter().enumerate(){incident.entry(e.from.clone()).or_default().push(i);incident.entry(e.to.clone()).or_default().push(i);}
 let mut remaining=incident.keys().cloned().collect::<BTreeSet<_>>();let mut result=Vec::new();while let Some(root)=remaining.pop_first(){let mut queue=VecDeque::from([root.clone()]);let mut nodes=BTreeSet::from([root]);let mut ids=BTreeSet::new();while let Some(id)=queue.pop_front(){for &i in &incident[&id]{ids.insert(i);let e=&edges[i];let other=if e.from==id{&e.to}else{&e.from};if remaining.remove(other){nodes.insert(other.clone());queue.push_back(other.clone());}}}result.push((nodes,ids.into_iter().map(|i|edges[i].clone()).collect()));}result
}
fn path(from:&str,to:&str,previous:&BTreeMap<String,(String,String)>)->Option<(Vec<String>,Vec<String>)>{
 let mut nodes=vec![to.to_owned()];let mut rels=Vec::new();let mut at=to;while at!=from{let(p,r)=previous.get(at)?;if nodes.contains(p){return None;}rels.push(r.clone());nodes.push(p.clone());at=p;}nodes.reverse();rels.reverse();Some((nodes,rels))
}
fn direct_cycle(left:&BTreeSet<String>,edges:&[Edge])->Option<Value>{
 // Every residual vertex after Kahn elimination has a predecessor in
 // that residual. Follow predecessors until an actual closed walk is
 // witnessed; downstream unresolved vertices are not called cyclic.
 let mut by_to=BTreeMap::<&str,&Edge>::new();for e in edges{if left.contains(&e.from)&&left.contains(&e.to){by_to.entry(&e.to).or_insert(e);}}
 let mut seen=BTreeMap::<&str,usize>::new();let mut chain=Vec::<&Edge>::new();let mut at=left.first()?.as_str();loop{if let Some(&start)=seen.get(at){let mut cycle=chain[start..].to_vec();cycle.reverse();let mut nodes=vec![cycle.first()?.from.clone()];nodes.extend(cycle.iter().map(|e|e.to.clone()));return Some(json!({"actualOrderedCyclicSourceOccurrenceIds":nodes,"actualOriginalSourceRelationIds":cycle.iter().map(|e|&e.relation_id).collect::<Vec<_>>(),"contradictsSingleStrictGlobalOrderNotIndividualOriginalObservation":true}));}seen.insert(at,chain.len());let e=*by_to.get(at)?;chain.push(e);at=&e.from;}
}
fn model(scene:&Scene,scope:&Scope,f:Family,nodes:&BTreeSet<String>,edges:&[Edge],work:&mut u64,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let base=json!({"actualOriginalSourceOrderFamily":f,"actualOriginalSourceCoordinateScope":scope,"actualCompleteAdmittedComponentOccurrenceIds":nodes,"actualCompleteAdmittedOriginalOrderEdges":edges,"actualOrderModelIsConditionalNotPhysicalDepthOrObjectIdentity":true});
 let n=nodes.len();let e=edges.len();let base_work=((n+e)as u64).saturating_mul(3);if base_work>*work{return Ok(None);}*work-=base_work;
 let base_bytes=crate::cognition::engineering::resident_bytes(&base)?.saturating_mul(2);if base_bytes>memory{return Ok(None);}
 let mut indegree=nodes.iter().map(|id|(id.clone(),0usize)).collect::<BTreeMap<_,_>>();let mut outgoing=BTreeMap::<String,Vec<&Edge>>::new();for edge in edges{outgoing.entry(edge.from.clone()).or_default().push(edge);*indegree.get_mut(&edge.to).ok_or("E_INVARIANT: source order endpoint")?+=1;}
 let mut ready=indegree.iter().filter(|(_,count)|**count==0).map(|(id,_)|id.clone()).collect::<BTreeSet<_>>();let mut visited=BTreeSet::new();while let Some(id)=ready.pop_first(){stop(c)?;visited.insert(id.clone());for edge in outgoing.get(&id).into_iter().flatten(){let v=indegree.get_mut(&edge.to).ok_or("E_INVARIANT: source order endpoint")?;*v-=1;if *v==0{ready.insert(edge.to.clone());}}}
 if visited.len()!=n{let left=nodes.difference(&visited).cloned().collect::<BTreeSet<_>>();let mut v=base;v["actualSourceOrderModelState"]=json!("inconsistent-single-strict-global-order");v["actualOriginalDirectedConstraintCycle"]=direct_cycle(&left,edges).unwrap_or(Value::Null);v["actualUnresolvedOrderComponentOccurrenceIds"]=json!(left);v["actualNoGlobalOrderPredictionsEmittedFromInconsistentComponent"]=json!(true);return if crate::cognition::engineering::resident_bytes(&v)?.saturating_mul(2)>memory{Ok(None)}else{Ok(Some(v))};}
 let estimated=(n as u64).saturating_mul((n+e)as u64);if estimated>*work{return Ok(None);}
 let mut all_paths=Vec::new();let mut predecessors=nodes.iter().map(|id|(id.clone(),0usize)).collect::<BTreeMap<_,_>>();let mut successors=BTreeMap::new();let mut bytes=base_bytes;let mut presentation_deferred=0usize;
 for(root_index,root)in nodes.iter().enumerate(){stop(c)?;let mut reached=BTreeSet::from([root.clone()]);let mut previous=BTreeMap::<String,(String,String)>::new();let mut queue=VecDeque::from([root.clone()]);while let Some(at)=queue.pop_front(){if !charge(work,1){return Ok(None);}for edge in outgoing.get(&at).into_iter().flatten(){if !charge(work,1){return Ok(None);}if reached.insert(edge.to.clone()){previous.insert(edge.to.clone(),(at.clone(),edge.relation_id.clone()));queue.push_back(edge.to.clone());}}}
  reached.remove(root);successors.insert(root.clone(),reached.len());for target in reached{*predecessors.get_mut(&target).ok_or("E_INVARIANT: source order endpoint")?+=1;if previous.get(&target).is_some_and(|(p,_)|p==root){continue;}let reserved=(n.saturating_sub(root_index+1)as u64).saturating_mul((n+e)as u64);if work.saturating_sub(reserved)<(n as u64).saturating_mul(2){presentation_deferred+=1;continue;}*work=work.saturating_sub((n as u64).saturating_mul(2));let Some((ordered,relation_ids))=path(root,&target,&previous)else{continue;};if relation_ids.len()<2{continue;}
   let mut refs=relation_ids.iter().flat_map(|id|scene.relations[id].source_facts.iter().cloned()).collect::<Vec<_>>();refs.sort();refs.dedup();let (forward,inverse)=f.predicate();let value=json!({"actualFirstSourceOccurrence":root,"actualSecondSourceOccurrence":target,"actualOriginalOrderedSourceOccurrences":ordered,"actualOriginalSourceRelationIds":relation_ids,"actualOriginalSourceFactReferences":refs,"actualConditionalOrderPredicate":forward,"actualConditionalInverseOrderPredicate":inverse,"actualGlobalLayerAssumptionRequired":f==Family::ConditionalVisibleLayer,"actualSourceConstraintPathNotDirectOcclusionOrPhysicalDepth":true});let cost=crate::cognition::engineering::resident_bytes(&value)?.saturating_mul(2);if bytes.saturating_add(cost)>memory.saturating_mul(3)/4{presentation_deferred+=1;continue;}bytes+=cost;all_paths.push(value);
  }
 }
 // Exact min/max position within all topological linear extensions of
 // this finite admitted component: all ancestors must precede the role,
 // all descendants must follow it. Remaining roles are incomparable.
 let ranks=nodes.iter().map(|id|{let earlier=predecessors[id];let later=successors[id];json!({"actualCanonicalSourceOccurrenceId":id,"actualForcedPredecessorCount":earlier,"actualForcedSuccessorCount":later,"actualIncomparableAdmittedRoleCount":n-1-earlier-later,"actualConditionalZeroBasedRankInterval":[earlier,n-1-later],"rankNotMetricDistanceOrPhysicalLayerCount":true})}).collect::<Vec<_>>();
 let mut v=base;v["actualSourceOrderModelState"]=json!("acyclic-admitted-source-constraints");v["actualConditionalMultiEdgeOrderProofs"]=json!(all_paths);v["actualExactAdmittedConditionalOrderRankBounds"]=json!(ranks);v["actualResourceDeferredOrderProofPresentationCount"]=json!(presentation_deferred);if crate::cognition::engineering::resident_bytes(&v)?.saturating_mul(2)>memory{return Ok(None);}Ok(Some(v))
}
pub(super) fn analyze(scene:&Scene,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;let mut work=grant["work"].as_u64().unwrap_or(10000)/4;let mut used=0u64;let mut groups=BTreeMap::<(Scope,Family),Vec<&Relation>>::new();let mut uninspected=0usize;
 // First partition possible constraints by exact original scope and
 // algebra; an uninspected edge in a different coordinate family cannot
 // close a cycle here. Prioritize scarce local-layer/guarded evidence over
 // already dense direct box ordering. No omitted group is called solved.
 for r in scene.relations.values(){stop(c)?;let proposed=if r.status==Status::Measured{match r.relation{RelationKind::LeftOf=>Some(Family::HorizontalExtent),RelationKind::Above=>Some(Family::VerticalExtent),RelationKind::Contains=>Some(Family::StrictEnclosure),RelationKind::EarlierThan=>Some(Family::SourceClock),_=>None}}else if r.status==Status::Conditional{match r.source_relation.as_str(){"conditional_joint_source_visible_layer_order"=>Some(Family::ConditionalVisibleLayer),"source-conditional-native-guarded-projected-role-center-left-of"=>Some(Family::GuardedHorizontalCenter),"source-conditional-native-guarded-projected-role-center-above"=>Some(Family::GuardedVerticalCenter),_=>None}}else{None};let Some(f)=proposed else{continue;};let Some(a)=scene.occurrences.get(&r.from)else{continue;};groups.entry((a.scope.clone(),f)).or_default().push(r);}
 let mut groups=groups.into_iter().collect::<Vec<_>>();groups.sort_by_key(|((_,f),r)|(match f{Family::ConditionalVisibleLayer=>0,Family::GuardedHorizontalCenter|Family::GuardedVerticalCenter=>1,Family::SourceClock|Family::StrictEnclosure=>2,_=>3},r.len()));
 let mut models=Vec::new();let mut deferred=Vec::new();for((scope,f),possible)in groups{stop(c)?;if possible.len()as u64>work{uninspected+=possible.len();deferred.push(json!({"actualOriginalSourceOrderFamily":f,"actualOriginalSourceCoordinateScope":scope,"actualUninspectedOriginalSourceRelationCount":possible.len(),"actualDeferredRelationshipNotNegativeEvidence":true}));continue;}work-=possible.len()as u64;let mut qualified=Vec::new();for r in possible{stop(c)?;if family(scene,r)==Some(f){qualified.push(Edge{from:r.from.clone(),to:r.to.clone(),relation_id:r.id.clone()});}}
  for(nodes,edges)in edge_components(&qualified){stop(c)?;let available=memory.saturating_sub(used);if let Some(v)=model(scene,&scope,f,&nodes,&edges,&mut work,available,c)?{used=used.saturating_add(crate::cognition::engineering::resident_bytes(&v)?.saturating_mul(2));models.push(v);}else{deferred.push(json!({"actualOriginalSourceOrderFamily":f,"actualOriginalSourceCoordinateScope":scope,"actualDeferredSourceComponentOccurrenceCount":nodes.len(),"actualDeferredOriginalOrderEdgeCount":edges.len(),"actualDeferredRelationshipNotNegativeEvidence":true}));}}}
 Ok(json!({"schema":VERSION,"actualSourcePartialOrderComponents":models,"actualResourceDeferredOrderComponents":deferred,"actualCompleteCanonicalSourceRelationInventoryInspected":uninspected==0,"actualUninspectedSourceRelationCount":uninspected,"actualAdditionalCanonicalSourceRelationsDeferredBeforeOrderAnalysis":scene.deferred_relation_count,"actualOrderModelResourceDeferred":!deferred.is_empty(),"actualIncomparableRolesNotEqualAndUnobservedRolesNotAbsent":true,"newCaptureOrExecutionAuthorized":false}))
}
pub(super) fn premises(scene:&Scene,scope:&Scope,vocabulary:&BTreeSet<String>)->Vec<(Atom,Vec<SourceRef>,Value)>{
 let mut out=Vec::new();for m in scene.order_model["actualSourcePartialOrderComponents"].as_array().into_iter().flatten(){if m["actualSourceOrderModelState"]!="acyclic-admitted-source-constraints"||m["actualOriginalSourceCoordinateScope"]!=json!(scope){continue;}let dependencies=m["actualCompleteAdmittedOriginalOrderEdges"].as_array().into_iter().flatten().filter_map(|e|e["relationId"].as_str()).collect::<Vec<_>>();let component_pin=fingerprint(m);for p in m["actualConditionalMultiEdgeOrderProofs"].as_array().into_iter().flatten(){let(Some(a),Some(b),Some(forward),Some(inverse))=(p["actualFirstSourceOccurrence"].as_str(),p["actualSecondSourceOccurrence"].as_str(),p["actualConditionalOrderPredicate"].as_str(),p["actualConditionalInverseOrderPredicate"].as_str())else{continue;};let Ok(refs)=serde_json::from_value::<Vec<SourceRef>>(p["actualOriginalSourceFactReferences"].clone())else{continue;};if refs.is_empty(){continue;}let witness=json!({"actualOriginalSourceOrderPath":p,"actualRequiredOriginalSourceRelationIds":dependencies,"actualOriginalSourceOrderModelComponentDigest":component_pin,"actualOrderModelRestrictedToAdmittedOriginalRelations":true});for(pred,x,y)in [(forward,a,b),(inverse,b,a)]{if vocabulary.contains(pred){out.push((Atom{predicate:pred.into(),arguments:vec![json!(x),json!(y)],negative:false},refs.clone(),witness.clone()));}}}}
 out
}
