//! Shared exact event proof route decoding for native source query and
//! explanatory discourse. An event ID alone never licenses merging the
//! participant or predicate alternatives of multiple original frames.
use super::*;

#[derive(Clone,PartialEq,Eq)]pub(super) struct Route{
 pub event:String,pub id:String,pub premises:BTreeSet<String>,pub argument_premises:BTreeSet<String>,pub predicate_premises:BTreeSet<String>,pub bindings:BTreeSet<(String,String,bool)>,pub predicates:BTreeSet<(String,bool)>
}
pub(super) fn decode(v:&Value)->Option<Route>{
 if v["actualRoleAssignmentsNotMergedAcrossSourceProofRoutes"]!=true{return None;}
 let event=v["actualOriginalSourceSemanticEventId"].as_str()?.to_owned();let id=v["actualOriginalEventFrameProofRouteId"].as_str()?.to_owned();if event.is_empty()||id.is_empty(){return None;}
 let premises=serde_json::from_value::<BTreeSet<String>>(v["actualOriginalSourceEventFramePremiseIds"].clone()).ok()?;
 let argument_premises=serde_json::from_value::<BTreeSet<String>>(v["actualOriginalSourceEventArgumentPremiseIds"].clone()).ok()?;
 let predicate_premises=serde_json::from_value::<BTreeSet<String>>(v["actualOriginalSourceEventPredicatePremiseIds"].clone()).ok()?;
 let bindings=serde_json::from_value::<BTreeSet<(String,String,bool)>>(v["actualOriginalSourceEventRoleBindings"].clone()).ok()?;let predicates=serde_json::from_value::<BTreeSet<(String,bool)>>(v["actualOriginalSourceEventPredicateAlternatives"].clone()).ok()?;
 if bindings.is_empty()||predicates.is_empty()||argument_premises.is_empty()||predicate_premises.is_empty()||bindings.len()>argument_premises.len()||predicates.len()>predicate_premises.len()||!argument_premises.is_disjoint(&predicate_premises)||argument_premises.union(&predicate_premises).cloned().collect::<BTreeSet<_>>()!=premises||bindings.iter().any(|(r,id,_)|r.is_empty()||id.is_empty())||predicates.iter().any(|(p,_)|p.is_empty()){return None;}
 Some(Route{event,id,premises,argument_premises,predicate_premises,bindings,predicates})
}
pub(super) fn direct_for(p:&Value)->Option<Route>{
 let atom=&p["actualConditionalInferredAtom"];let eid=atom["arguments"][0].as_str()?;let id=p["actualConditionalNativeProofBeliefId"].as_str()?;let route=decode(&p["actualOriginalSourceEventFrameProofRoute"])?;
 if route.event!=eid||!p["actualConditionalBoundSourceSemanticEventIds"].as_array().is_some_and(|ids|ids.iter().any(|x|x.as_str()==Some(eid))){return None;}
 let admitted=match atom["predicate"].as_str()?{"event_relation"=>route.predicate_premises.contains(id)&&route.predicates.contains(&(atom["arguments"][1].as_str()?.to_owned(),atom["negative"].as_bool()?)),"event_argument"=>route.argument_premises.contains(id)&&route.bindings.contains(&(atom["arguments"][1].as_str()?.to_owned(),atom["arguments"][2].as_str()?.to_owned(),atom["negative"].as_bool()?)),_=>false};admitted.then_some(route)
}
pub(super) fn direct_context_routes(p:&Value,event:&str)->Vec<Route>{
 if !p["actualConditionalBoundSourceSemanticEventIds"].as_array().is_some_and(|ids|ids.iter().any(|x|x.as_str()==Some(event))){return vec![];}
 p["actualOriginalCompetingEventProofRouteReferences"].as_array().into_iter().flatten().filter_map(decode).filter(|r|r.event==event).collect()
}
pub(super) fn derived_routes(p:&Value,event:&str)->Vec<Route>{
 if !p["actualConditionalBoundSourceSemanticEventIds"].as_array().is_some_and(|ids|ids.iter().any(|x|x.as_str()==Some(event))){return vec![];}
 let actual=p["actualOriginalSourceConditionedPremises"].as_array().into_iter().flatten().filter_map(|r|r["actualConditionalScenePremiseId"].as_str()).collect::<BTreeSet<_>>();
 p["actualOriginalBoundEventProofRoutes"].as_array().into_iter().flatten().filter_map(decode).filter(|r|r.event==event&&r.premises.iter().any(|id|actual.contains(id.as_str()))).collect()
}
pub(super) fn routes_from_candidate(proof:&Value,event:&str)->Vec<Route>{let direct=&proof["actualOriginalCurrentGoalNativePremise"];let mut result=if matches!(direct["actualConditionalInferredAtom"]["predicate"].as_str(),Some("event_relation"|"event_argument")){direct_for(direct).filter(|r|r.event==event).into_iter().collect::<Vec<_>>()}else{direct_context_routes(direct,event)};result.extend(derived_routes(&proof["actualOriginalNativeSourceConditionedProof"],event));result}
