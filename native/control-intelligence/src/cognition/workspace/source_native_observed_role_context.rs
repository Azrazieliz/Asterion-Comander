//! General source-grounded relational role abstraction. Each root gets a
//! typed, direction-sensitive neighborhood and compositional path basis
//! derived from actual original source observer/serialized structure, not
//! class words, an objective, a caption, or a guessed object ontology.
//! Counts and features describe only the observed source graph. Missing
//! evidence, unresolved role identity, and physical cause remain unknown.
use super::*;

const VERSION:&str="asterion.control.native-observed-relational-role-context/1";
#[derive(Clone)]struct Edge{target:String,predicate:String,refs:Vec<SourceRef>,relations:BTreeSet<String>,observer:bool}
#[derive(Default)]struct Motif{instances:BTreeSet<Vec<String>>,targets:BTreeSet<String>,refs:BTreeSet<SourceRef>,relations:BTreeSet<String>,witnesses:Vec<Value>}
fn proof(mut x:Vec<SourceRef>)->Vec<SourceRef>{x.sort();x.dedup();x}
fn projected(o:&Occurrence)->bool{o.normalized_bounds.is_some()&&!o.source_facts.is_empty()&&!o.observation_kind.contains("prose-role-mention")&&!o.source_cues.iter().any(|q|matches!(q.authority.as_str(),"exact-selected-serialized-source-text"|"attributed-original-document-text"|"original-document-text-geometry"))}
fn spatial_projection_key(o:&Occurrence)->String{fingerprint(&(&o.source_root,&o.scope,&o.normalized_bounds))}
/// The schema names are observer evidence predicates, never a vocabulary
/// of anticipated subjects, object types, activities or scenarios.
fn relation(scene:&Scene,r:&Relation)->Option<(&'static str,&'static str,bool)>{
 if r.source_facts.is_empty(){return None;}let a=scene.occurrences.get(&r.from)?;let b=scene.occurrences.get(&r.to)?;if a.scope!=b.scope||!projected(a)||!projected(b)||a.id==b.id||spatial_projection_key(a)==spatial_projection_key(b){return None;}
 if let Some(m)=observed_relation_meaning(scene,r).filter(|m|!m.cross_scope){return Some((m.predicate,m.inverse,true));}
 // Independent qualified serialized membership and visible connectors can
 // compose with original raster observer relationships. Do not treat raw
 // arbitrary conditional graph links or bounding-box density as semantic
 // structure. Dense projected geometry remains its own separate feature.
 if !matches!(r.relation,RelationKind::SourcePart|RelationKind::SourceConnection|RelationKind::Contains){return None;}let support=source_unified_scene_reasoning::structural_role_context_authority(scene,r)?;
 let channel=&support["actualExactOriginalSourceStructuralEvidenceChannel"];
 if r.relation==RelationKind::SourceConnection{
  if channel["actualConditionalOriginalArrowDirectionObserved"]==true{return Some(("source_observed_directed_connector_to","source_observed_directed_connector_from",true));}
  return Some(("source_observed_connector","source_observed_connector",true));
 }
 if r.relation==RelationKind::SourcePart{return Some(("source_observed_structural_member","source_observed_structural_member_of",true));}
 if r.relation==RelationKind::Contains&&r.status==Status::Measured{return Some(("source_projected_encloses","source_projected_enclosed_by",false));}
 None
}
pub(super) fn edge_predicates(scene:&Scene,r:&Relation)->Option<(&'static str,&'static str,bool)>{relation(scene,r)}
fn record(idx:&mut BTreeMap<String,BTreeMap<(String,String),Edge>>,from:&str,to:&str,predicate:&str,r:&Relation,observer:bool){
 let key=(to.to_owned(),predicate.to_owned());let e=idx.entry(from.to_owned()).or_default().entry(key).or_insert_with(||Edge{target:to.into(),predicate:predicate.into(),refs:vec![],relations:BTreeSet::new(),observer});
 e.refs.extend(r.source_facts.clone());e.relations.insert(r.id.clone());e.observer|=observer;
}
fn add_motif(m:&mut Motif,scene:&Scene,participants:Vec<String>,predicates:Vec<String>,edges:&[&Edge],memory:&mut u64)->Result<bool,String>{
 let key=participants.iter().map(|id|spatial_projection_key(&scene.occurrences[id])).collect::<Vec<_>>();if key.iter().collect::<BTreeSet<_>>().len()!=key.len(){return Ok(true);}if m.instances.contains(&key){return Ok(true);}
 let mut refs=participants.iter().flat_map(|id|scene.occurrences[id].source_facts.iter().cloned()).collect::<Vec<_>>();for e in edges{refs.extend(e.refs.clone());}let refs=proof(refs);let relations=edges.iter().flat_map(|e|e.relations.iter().cloned()).collect::<BTreeSet<_>>();
 let w=json!({"actualOriginalRoleContextParticipantOccurrences":participants,"actualSourceRelativeRolePathPredicates":predicates,"actualOriginalSourceRoleContextRelationIds":relations,"actualOriginalSourceFactReferences":refs,"actualPathNotDirectPhysicalActionOrCausalDependency":true});let cost=crate::cognition::engineering::resident_bytes(&w)?.saturating_mul(2);if cost>*memory{return Ok(false);}*memory-=cost;
 if let Some(t)=key.last(){m.targets.insert(t.clone());}m.instances.insert(key);m.relations.extend(relations);m.refs.extend(refs);m.witnesses.push(w);Ok(true)
}
fn context(scene:&Scene,index:&BTreeMap<String,BTreeMap<(String,String),Edge>>,id:&str,work:&mut u64,memory:&mut u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let Some(row)=index.get(id)else{return Ok(None)};let mut motifs=BTreeMap::<Vec<String>,Motif>::new();let mut complete=true;let mut edges=row.values().collect::<Vec<_>>();edges.sort_by_key(|e|std::cmp::Reverse(e.observer));
 for e in &edges{stop(c)?;if *work==0{complete=false;break;}*work-=1;let key=vec![e.predicate.clone()];
  if !add_motif(motifs.entry(key.clone()).or_default(),scene,vec![id.into(),e.target.clone()],key,&[*e],memory)?{complete=false;break;}}
 // The second hop is actual relational composition: two different source
 // edges meeting at a concrete intermediate observed role. A path through
 // two mere bounding-box enclosures is not a new meaningful relation.
 // Work is governed by actual graph edges/resources, not a role count.
 let total_first=motifs.values().map(|m|m.instances.len()).sum::<usize>();if total_first==0{return Ok(None);}
 'paths:for e in &edges{let mut next=index.get(&e.target).into_iter().flat_map(|v|v.values()).collect::<Vec<_>>();next.sort_by_key(|f|std::cmp::Reverse(f.observer));for f in next{stop(c)?;if *work==0{complete=false;break 'paths;}*work-=1;if f.target==id||!e.observer&&!f.observer||!e.relations.is_disjoint(&f.relations){continue;}let key=vec![e.predicate.clone(),f.predicate.clone()];
   if !add_motif(motifs.entry(key.clone()).or_default(),scene,vec![id.into(),e.target.clone(),f.target.clone()],key,&[*e,f],memory)?{complete=false;break 'paths;}}}
 let role=&scene.occurrences[id];let mut features=BTreeMap::new();let mut refs=role.source_facts.clone();let mut rows=vec![];let mut all_rel=BTreeSet::new();let mut all_participants=BTreeSet::from([id.to_owned()]);
 for (predicates,m)in motifs{if m.instances.is_empty(){continue;}let n=m.instances.len()as f64;let targets=m.targets.len()as f64;let key=predicates.join(">");let channel=if predicates.len()==1{"incidence"}else{"composition"};
  // Counts are observed motif support, not inferred nonexistence of other
  // relations. Under deferred inventory omit count/rate features entirely.
  features.insert(format!("composition:source-observed-role-{channel}:{key}:observed-support"),1.);
  if complete{features.insert(format!("composition:source-observed-role-{channel}:{key}:occurrence-count-log"),n.ln_1p().tanh());features.insert(format!("composition:source-observed-role-{channel}:{key}:distinct-target-count-log"),targets.ln_1p().tanh());features.insert(format!("composition:source-observed-role-{channel}:{key}:target-dispersion"),targets/n.max(1.));}
  refs.extend(m.refs);all_rel.extend(m.relations.clone());for w in &m.witnesses{all_participants.extend(w["actualOriginalRoleContextParticipantOccurrences"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
  rows.push(json!({"actualSourceRelativeRolePathPredicates":predicates,"actualObservedSourceRoleMotifOccurrenceCount":m.instances.len(),"actualObservedDistinctSourceProjectedTargetCount":m.targets.len(),"actualOriginalSourceRoleContextRelationIds":m.relations,"actualOriginalQualifiedRoleContextPathWitnesses":m.witnesses}));
 }
 if rows.is_empty(){return Ok(None);}
 let receipt=json!({"schema":VERSION,"actualOriginalSourceOccurrenceId":id,"actualOriginalSourceScope":role.scope,"actualSourceRoleContextFeatures":features,"actualOriginalSourceRoleContextMotifs":rows,"actualOriginalSourceRoleContextRelationIds":all_rel,"actualOriginalSourceRoleContextParticipantOccurrences":all_participants,"actualOriginalSourceFactReferences":proof(refs),"actualSourceContextInventoryCompleteWithinAdmittedOriginalGraph":complete,"actualObservedContextNotPhysicalIdentityClassActionOrCause":true});
 Ok(Some(receipt))
}
/// Source-role neighborhoods are usable even when no retained source label
/// exists. They later become a source-qualified feature basis for acquired
/// concepts and exact scoped native inference, with original proof refs.
pub(super) fn analyze(scene:&mut Scene,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let mut work=grant["work"].as_u64().unwrap_or(10000)/10;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/30;let mut index=BTreeMap::new();let mut index_bytes=0u64;let mut deferred=0usize;
 let mut index_work=work/3;work=work.saturating_sub(index_work);
 let mut candidates=scene.relations.values().filter(|r|r.status==Status::Conditional&&!matches!(r.relation,RelationKind::RoleRecurrence|RelationKind::EventParticipation|RelationKind::SemanticProposition)||matches!(r.relation,RelationKind::SourcePart|RelationKind::SourceConnection|RelationKind::Contains)).collect::<Vec<_>>();candidates.sort_by(|a,b|usize::from(a.status!=Status::Conditional).cmp(&usize::from(b.status!=Status::Conditional)).then(usize::from(!matches!(a.relation,RelationKind::SourcePart|RelationKind::SourceConnection|RelationKind::Other)).cmp(&usize::from(!matches!(b.relation,RelationKind::SourcePart|RelationKind::SourceConnection|RelationKind::Other)))).then(a.id.cmp(&b.id)));
 for r in candidates{stop(c)?;if index_work==0{deferred+=1;break;}index_work-=1;let Some((p,q,observer))=relation(scene,r)else{continue;};let cost=256u64.saturating_add(u64::try_from(r.source_facts.len()).unwrap_or(u64::MAX).saturating_mul(280));if index_bytes.saturating_add(cost)>memory/2{deferred+=1;continue;}index_bytes+=cost;record(&mut index,&r.from,&r.to,p,r,observer);record(&mut index,&r.to,&r.from,q,r,observer);}
 work=work.saturating_add(index_work);let mut updates=vec![];let mut bytes=0u64;let mut remaining=memory.saturating_sub(index_bytes);let mut roles=index.len()as u64;let mut ordered=index.keys().collect::<Vec<_>>();ordered.sort_by_key(|id|std::cmp::Reverse(index[*id].values().filter(|e|e.observer).count()));
 // Fairly distribute actual context acquisition across original roles. An
 // unusually dense source role cannot starve the rest of the scene.
 for id in ordered{stop(c)?;if work==0||remaining==0{deferred+=1;break;}let degree=index[id].len()as u64;let second=index[id].values().map(|e|index.get(&e.target).map_or(0,|v|v.len()as u64)).fold(0u64,u64::saturating_add);let share=(work/roles.max(1)).max(degree.saturating_add(second.min(degree.saturating_mul(2)))).max(1).min(work);let mut local=share;let allocation=(remaining/roles.max(1)).max(1024).min(remaining);let mut local_memory=allocation;roles=roles.saturating_sub(1);
  let row=context(scene,&index,id,&mut local,&mut local_memory,c)?;work=work.saturating_sub(share.saturating_sub(local));if let Some(mut row)=row{if deferred>0{row["actualSourceContextInventoryCompleteWithinAdmittedOriginalGraph"]=false.into();if let Some(f)=row["actualSourceRoleContextFeatures"].as_object_mut(){f.retain(|k,_|k.ends_with(":observed-support"));}}let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if bytes.saturating_add(cost)>memory.saturating_sub(index_bytes){deferred+=1;continue;}bytes+=cost;remaining=remaining.saturating_sub(cost);updates.push((id.clone(),row));}}
 let count=updates.len();for(id,row)in updates{if let Some(o)=scene.occurrences.get_mut(&id){o.source_attributes.push(json!({"actualNativeObservedOriginalSourceRoleContext":row}));}}
 Ok(json!({"schema":VERSION,"actualOriginalSourceRoleContextCount":count,"actualResourceDeferredOriginalRoleContextUnits":deferred,"actualOriginalSourceContextWorkRemaining":work,"actualOriginalSourceObservedRoleContextNotPhysicalClassOrCause":true}))
}
pub(super) fn source_features(scene:&Scene,o:&Occurrence)->Option<(BTreeMap<String,f64>,Vec<SourceRef>)>{
 let r=o.source_attributes.iter().filter_map(|a|a.get("actualNativeObservedOriginalSourceRoleContext")).find(|r|r["schema"]==VERSION&&r["actualOriginalSourceOccurrenceId"]==o.id&&r["actualOriginalSourceScope"]==json!(o.scope)&&r["actualObservedContextNotPhysicalIdentityClassActionOrCause"]==true)?;
 let refs=serde_json::from_value::<Vec<SourceRef>>(r["actualOriginalSourceFactReferences"].clone()).ok()?;if refs.is_empty(){return None;}
 let relations=r["actualOriginalSourceRoleContextRelationIds"].as_array()?;if relations.is_empty()||relations.iter().any(|id|id.as_str().and_then(|id|scene.relations.get(id)).is_none_or(|rel|!rel.source_facts.iter().all(|r|refs.contains(r)))){return None;}
 let f=serde_json::from_value::<BTreeMap<String,f64>>(r["actualSourceRoleContextFeatures"].clone()).ok()?;if f.is_empty()||f.iter().any(|(k,v)|!k.starts_with("composition:source-observed-role-")||!v.is_finite()||*v<0.||*v>1.){return None;}Some((f,refs))
}
pub(super) fn conditional_premises(scene:&Scene,scope:&Scope,vocabulary:&BTreeSet<String>)->Vec<(Atom,Vec<SourceRef>,Value)>{
 if !vocabulary.contains("source_observed_relational_role_path"){return vec![];}let mut out=vec![];
 for o in scene.occurrences.values().filter(|o|&o.scope==scope){if source_features(scene,o).is_none(){continue;}for r in o.source_attributes.iter().filter_map(|a|a.get("actualNativeObservedOriginalSourceRoleContext")){for m in r["actualOriginalSourceRoleContextMotifs"].as_array().into_iter().flatten(){for w in m["actualOriginalQualifiedRoleContextPathWitnesses"].as_array().into_iter().flatten(){let ids=&w["actualOriginalRoleContextParticipantOccurrences"];let p=&w["actualSourceRelativeRolePathPredicates"];let Some(v)=ids.as_array()else{continue};if v.len()<2||v[0]!=o.id||v.iter().any(|id|id.as_str().and_then(|s|scene.occurrences.get(s)).is_none_or(|x|&x.scope!=scope)){continue;}
 let Ok(refs)=serde_json::from_value::<Vec<SourceRef>>(w["actualOriginalSourceFactReferences"].clone())else{continue};if refs.is_empty(){continue;}out.push((Atom{predicate:"source_observed_relational_role_path".into(),arguments:vec![json!(o.id),p.clone(),ids.clone()],negative:false},refs,w.clone()));
 }}}}out
}
