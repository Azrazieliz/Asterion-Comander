//! Joint original-source recurrence/reference assignment. Multiple evidence
//! paths supporting one conditional occurrence pair are independent proof
//! routes, not independent votes for a duplicated entity. Retain every
//! affordable exact route and its actual antecedents; one internal selector
//! computes the maximum active route preference without suppressing other
//! valid proof routes. Unresolved references remain first-class states.
use super::*;

#[derive(Clone,Copy)] struct Route<'a>{relation:&'a Relation,domain:usize,support:f64}
#[derive(Clone)] struct Exclusion{other:usize,refs:Vec<SourceRef>,relations:Vec<String>,witness:Value}
type Pair=(usize,usize);
fn canonical(a:usize,b:usize)->Pair{(a.min(b),a.max(b))}
fn group_cells(p:&Problem,(a,b):Pair,count:usize)->usize{
 if count==0{return 0;}let role_cells=p.sizes[a].saturating_mul(p.sizes[b]);
 if count==1{2usize.saturating_add(2usize.saturating_mul(role_cells))}else{let states=count.saturating_add(1);states.saturating_add(states.saturating_mul(2).saturating_mul(count)).saturating_add(states.saturating_mul(role_cells))}
}
fn weak_route_role_affinity(r:&Relation)->bool{matches!(r.source_relation.as_str(),"source-conditional-native-held-invariant-cross-epoch-role-recurrence"|"source-conditional-native-held-shared-sample-role-correspondence"|"source-conditional-native-direct-highres-structure-role-reobservation"|"source-conditional-native-preview-exact-source-role-unchanged"|"source-conditional-cross-media-anchor-free-structural-analogy")}
fn role_score(r:Route<'_>,affinity:f64)->f64{if r.support<=0.5{0.0}else if weak_route_role_affinity(r.relation){0.20*affinity.max(0.0)}else if affinity>=0.{0.7*affinity}else{0.45*affinity}}
fn source_pair(a:&str,b:&str)->(String,String){if a<=b{(a.into(),b.into())}else{(b.into(),a.into())}}
fn make_group_factors(p:&mut Problem,scene:&Scene,pair:Pair,routes:&[Route<'_>]){
 let(a,b)=pair;let aa=match &p.vars[a]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};let bb=match &p.vars[b]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};let ca=aa.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();let cb=bb.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();
 if routes.len()==1{let route=routes[0];let z=route.domain;let r=route.relation;p.factor(vec![z],"source-recurrence-structural-evidence",r.source_facts.clone(),vec![r.id.clone()],|v|Some(if v[&z]==0{0.5}else{route.support}));p.factor(vec![a,b,z],"joint-recurrence-role-compatibility",r.source_facts.clone(),vec![r.id.clone()],|v|if v[&z]==0||v[&a]==0||v[&b]==0{Some(0.)}else{Some(role_score(route,phrase_affinity(&ca[v[&a]-1].phrase,&cb[v[&b]-1].phrase)))});return;}
 // A deterministic highest-supported active route is an internal score
 // state. It is not a new identity, alternate source occurrence or basis
 // for discarding different exact route dependencies. Equal-support
 // routes use stable ordinal order only to make this auxiliary state unique.
 let route_ids=routes.iter().map(|r|r.relation.id.clone()).collect::<Vec<_>>();let mut refs=routes.iter().flat_map(|x|x.relation.source_facts.iter().cloned()).collect::<Vec<_>>();refs.sort();refs.dedup();let selector=p.var(Domain::RecurrenceSupportSelector{relations:route_ids.clone()},routes.len()+1);
 p.factor(vec![selector],"source-recurrence-max-active-route-evidence-not-duplicated-votes",refs.clone(),route_ids.clone(),|v|Some(v[&selector].checked_sub(1).map_or(0.5,|i|routes[i].support)));
 for(i,route)in routes.iter().enumerate(){let z=route.domain;p.factor(vec![selector,z],"exact-source-support-selector-requires-active-route-and-dominates-other-active-routes",route.relation.source_facts.clone(),vec![route.relation.id.clone()],|v|{
  let selected=v[&selector].checked_sub(1);let active=v[&z]==1;if selected==Some(i)&&!active{return None;}if !active{return Some(0.);}let j=selected?;let stronger=route.support.total_cmp(&routes[j].support).is_gt()||route.support.total_cmp(&routes[j].support).is_eq()&&i<j;if stronger{None}else{Some(if i==j{0.}else{(route.support-0.5).min(0.)})}
 });}
 p.factor(vec![a,b,selector],"joint-recurrence-role-compatibility-once-per-original-occurrence-pair",refs,route_ids,|v|{let selected=v[&selector].checked_sub(1);if v[&a]==0||v[&b]==0||selected.is_none(){Some(0.)}else{Some(role_score(routes[selected.unwrap()],phrase_affinity(&ca[v[&a]-1].phrase,&cb[v[&b]-1].phrase)))}});
}

pub(super) fn admit(p:&mut Problem,scene:&Scene,lookup:&BTreeMap<String,usize>,c:&AtomicBool)->Result<BTreeMap<String,usize>,String>{
 let mut links=scene.relations.values().filter(|r|r.relation==RelationKind::RoleRecurrence&&lookup.contains_key(&r.from)&&lookup.contains_key(&r.to)).collect::<Vec<_>>();links.sort_by(|a,b|reference_depth(a).cmp(&reference_depth(b)).then_with(||recurrence_support(b).abs().total_cmp(&recurrence_support(a).abs())).then(a.id.cmp(&b.id)));
 let unique_referential_routes=if links.iter().any(|r|r.source_relation.starts_with("source-conditional-cross-media-")){super::super::source_cross_media_relational_proof::qualified_event_role_mappings(scene).into_values().flatten().map(|(_,id,_)|id).collect::<BTreeSet<_>>()}else{BTreeSet::new()};
 let mut pair_relations=BTreeMap::<(String,String),Vec<&Relation>>::new();for r in scene.relations.values(){pair_relations.entry(source_pair(&r.from,&r.to)).or_default().push(r);}
 let mut groups=BTreeMap::<Pair,Vec<Route<'_>>>::new();let mut reference_domains=BTreeMap::new();let mut reserve=0usize;let mut unique_targets=BTreeMap::<(String,Scope),Vec<(&str,Route<'_>)>>::new();let mut distinct_cache=BTreeMap::<(String,String),Option<(Vec<SourceRef>,Vec<String>,Value)>>::new();
 for r in links{stop(c)?;let a=lookup[&r.from];let b=lookup[&r.to];if a==b{continue;}let pair=canonical(a,b);let deps=reference_dependencies(r);
  if deps.iter().any(|id|!reference_domains.contains_key(id)){p.deferred.push(json!({"kind":"source-recurrence-and-required-anchor-reference","actualOriginalRelationReferences":[r.id],"actualRequiredAnchorReferenceRelationIds":deps,"actualOriginalRouteDependencyNotAdmitted":true}));continue;}
  let existing=groups.get(&pair).map_or(0,Vec::len);let increased=group_cells(p,pair,existing+1).saturating_sub(group_cells(p,pair,existing));let mut excludes=Vec::<Exclusion>::new();
  if unique_referential_routes.contains(&r.id){for(common,target)in [(&r.from,&r.to),(&r.to,&r.from)]{let target_o=&scene.occurrences[target];if !matches!(&target_o.scope,Scope::Raster{..}){continue;}for(other_id,other)in unique_targets.get(&(common.clone(),target_o.scope.clone())).into_iter().flatten(){stop(c)?;if target.as_str()==*other_id{continue;}let key=source_pair(target,other_id);let independent=distinct_cache.entry(key.clone()).or_insert_with(||super::super::source_unified_scene_reasoning::independently_disjoint_original_observer_projections(target_o,&scene.occurrences[*other_id],pair_relations.get(&key).map(Vec::as_slice).unwrap_or(&[])));let Some((refs,ids,witness))=independent.as_ref()else{continue;};let mut evidence=refs.clone();evidence.extend(r.source_facts.clone());evidence.extend(other.relation.source_facts.clone());let mut relation_ids=ids.clone();relation_ids.extend([r.id.clone(),other.relation.id.clone()]);relation_ids.sort();relation_ids.dedup();excludes.push(Exclusion{other:other.domain,refs:evidence,relations:relation_ids,witness:json!({"actualCommonOriginalReferentialRoleOccurrence":common,"actualCompetingUniqueSourceReferenceRelationIds":[r.id,other.relation.id],"actualOriginalIndependentlyDistinctTargetProjectionProof":witness,"actualOnlyOneUniqueReferentialRouteToDistinctTargetProjectionsWithinThisScope":true,"physicalIdentityEstablished":false})});}}}
  excludes.sort_by_key(|x|x.other);excludes.dedup_by_key(|x|x.other);let needed=increased.saturating_add(deps.len().saturating_mul(4)).saturating_add(excludes.len().saturating_mul(4));
  // Reserve the entire group's scoring/assignment factors before adding
  // a route domain. Never leave a resource-deferred route selectable with
  // missing exact antecedents or missing proven incompatibility factors.
  if needed>p.remaining_factor_cells{p.deferred.push(json!({"kind":"source-reference-route-and-joint-assignment-factors-resource-deferred","actualOriginalRelationReferences":[r.id],"actualRequiredAnchorReferenceRelationIds":deps,"actualIndependentIncompatibleSourceAssignmentCount":excludes.len(),"actualRequiredFactorCells":needed,"actualDeferredRouteNotRejectedOrNegativeEvidence":true}));continue;}
  p.remaining_factor_cells-=increased;reserve=reserve.saturating_add(increased);let z=p.var(Domain::Recurrence{relation:r.id.clone()},2);reference_domains.insert(r.id.clone(),z);let route=Route{relation:r,domain:z,support:recurrence_support(r)};groups.entry(pair).or_default().push(route);
  for id in deps{let parent=reference_domains[&id];p.factor(vec![z,parent],"cross-source-topological-reference-requires-original-anchor-reference",r.source_facts.clone(),vec![r.id.clone(),id],|v|if v[&z]==1&&v[&parent]!=1{None}else{Some(0.)});}
  for ex in excludes{let other=ex.other;let n=p.factors.len();p.factor(vec![z,other],"unique-cross-source-reference-cannot-select-independently-disjoint-target-projections-in-one-world",ex.refs,ex.relations,|v|if v[&z]==1&&v[&other]==1{None}else{Some(0.)});if p.factors.len()==n+1{p.factors[n].original_constraint_witness=Some(ex.witness);}}
  if unique_referential_routes.contains(&r.id){for(common,target)in [(&r.from,&r.to),(&r.to,&r.from)]{unique_targets.entry((common.clone(),scene.occurrences[target].scope.clone())).or_default().push((target.as_str(),route));}}
 }
 p.remaining_factor_cells=p.remaining_factor_cells.saturating_add(reserve);for(pair,routes)in groups{stop(c)?;make_group_factors(p,scene,pair,&routes);}Ok(reference_domains)
}
