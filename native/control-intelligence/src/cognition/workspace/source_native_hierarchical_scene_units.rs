//! Multilevel original-source semantic organization. Keep independent
//! hierarchy families (projected enclosure, structural membership, depicted
//! semantic parts, and actual source event context) rather than collapse
//! every box, visual region or time-aligned role into a physical object.
//! Compose child-level relation evidence through these source contexts with
//! exact witness paths and compatible conditional interpretation identities.
use super::*;
use crate::cognition::semantic::Atom;
use std::collections::VecDeque;
const VERSION:&str="asterion.control.native-source-hierarchical-scene-units/1";
#[derive(Clone,Copy,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="kebab-case")]
enum Family{ProjectedEnclosure,StructuredMembership,DepictedPart,DocumentSection,TableColumn,TableRow,ChartCategory,ChartSeries,EventContext}
#[derive(Clone,Debug,Serialize)]#[serde(rename_all="camelCase")]
struct Membership{
 id:String,parent:String,child:String,family:Family,parent_scope:Scope,child_scope:Scope,
 original_relation_ids:BTreeSet<String>,original_semantic_hypothesis_ids:BTreeSet<String>,source_facts:Vec<SourceRef>,worlds:BTreeSet<String>,
 projected_immediate:bool,conditional:bool,competing_parent_ids:BTreeSet<String>,
}
#[derive(Clone,Debug,Serialize)]#[serde(rename_all="camelCase")]
struct Unit{id:String,anchor:String,family:Family,scope:Scope,member_ids:BTreeSet<String>,membership_ids:BTreeSet<String>,worlds:BTreeSet<String>}
#[derive(Clone,Debug,Serialize)]#[serde(rename_all="camelCase")]
struct Lift{
 id:String,first_context:String,second_context:String,first_original_role:String,second_original_role:String,
 first_context_path:Vec<String>,second_context_path:Vec<String>,original_predicate:String,original_relation_kind:String,
 relation_ids:BTreeSet<String>,original_semantic_hypothesis_ids:BTreeSet<String>,source_facts:Vec<SourceRef>,worlds:BTreeSet<String>,
 original_direction_established:bool,negative:bool,counter:bool,internal_context:bool,conditional:bool,
}
#[derive(Clone,Debug,Serialize)]#[serde(rename_all="camelCase")]
struct ContextAlternative{source_context:String,source_membership_path:Vec<String>,family:Option<Family>,worlds:BTreeSet<String>,conditional:bool}
#[derive(Clone,Debug,Serialize)]#[serde(rename_all="camelCase")]
struct MultiRole{role_ordinal:usize,original_source_role:String,context_alternatives:Vec<ContextAlternative>}
#[derive(Clone,Debug,Serialize)]#[serde(rename_all="camelCase")]
struct MultiRelation{id:String,original_hypothesis:String,original_predicate:String,ordered_roles:Vec<MultiRole>,source_facts:Vec<SourceRef>,relation_ids:BTreeSet<String>,worlds:BTreeSet<String>,negative:bool,counter:bool,complete_contexts:bool}
#[derive(Clone,Debug,Serialize)]#[serde(rename_all="camelCase")]
pub(super) struct Hierarchy{
 schema:&'static str,memberships:Vec<Membership>,units:Vec<Unit>,lifted_relationships:Vec<Lift>,multi_role_relationships:Vec<MultiRelation>,
 original_scene_hierarchy_not_physical_identity:bool,context_connection_not_direct_physical_relation_or_cause:bool,
 deferred_source_memberships:usize,deferred_context_compositions:usize,complete_for_admitted_source:bool,
}
#[derive(Clone)]struct Link{first:String,second:String,predicate:String,kind:String,relations:BTreeSet<String>,hypotheses:BTreeSet<String>,refs:Vec<SourceRef>,worlds:BTreeSet<String>,directed:bool,negative:bool,counter:bool,conditional:bool}
#[derive(Clone)]struct Ancestor{context:String,path:Vec<String>,family:Option<Family>,worlds:BTreeSet<String>,conditional:bool}
fn refs(mut values:Vec<SourceRef>)->Vec<SourceRef>{values.sort();values.dedup();values}
fn strict_parent(a:&Occurrence,b:&Occurrence)->bool{if a.scope!=b.scope{return false;}let(Some(x),Some(y))=(a.normalized_bounds,b.normalized_bounds)else{return false;};x!=y&&x[0]<=y[0]&&x[1]<=y[1]&&x[2]>=y[2]&&x[3]>=y[3]}
fn temporal_parent(a:&Occurrence,b:&Occurrence)->bool{if a.scope!=b.scope{return false;}let(Some(x),Some(y))=(&a.source_interval,&b.source_interval)else{return false;};(x.start<y.start||x.end>y.end)&&x.start<=y.start&&x.end>=y.end}
fn event(o:&Occurrence)->bool{let k=&o.observation_kind;k.contains("event")||k.contains("episode")||k.contains("envelope")||k.contains("narrative")}
fn intersect_worlds(a:&BTreeSet<String>,b:&BTreeSet<String>)->Option<BTreeSet<String>>{if a.is_empty(){return Some(b.clone());}if b.is_empty(){return Some(a.clone());}let same=a.intersection(b).cloned().collect::<BTreeSet<_>>();(!same.is_empty()).then_some(same)}
struct WorldIndex{relations:BTreeMap<String,BTreeSet<String>>,explicit:BTreeSet<String>,hypotheses:BTreeMap<String,BTreeSet<String>>}
fn world_index(joint:&Value,scene:&Scene)->WorldIndex{let mut result=WorldIndex{relations:BTreeMap::new(),explicit:BTreeSet::new(),hypotheses:BTreeMap::new()};
 for w in joint["actualCompetingWholeSceneInterpretations"].as_array().into_iter().flatten(){let Some(wid)=w["conditionalSceneInterpretationId"].as_str()else{continue;};let chosen=w["actualConditionalCrossModalAssignments"].as_array().into_iter().flatten().filter_map(|r|{let id=r["actualSourceRelationId"].as_str()?;result.explicit.insert(id.into());if r["conditionalSourceAssociationSelected"]==true{result.relations.entry(id.into()).or_default().insert(wid.into());Some(id)}else{None}}).collect::<BTreeSet<_>>();
  let recurrence=w["actualConditionalSourceRecurrenceAssignments"].as_array().into_iter().flatten().filter_map(|r|{let id=r["actualSourceRelationId"].as_str()?;result.explicit.insert(id.into());if r["conditionalSharedSourceRecurrenceSelected"]==true{result.relations.entry(id.into()).or_default().insert(wid.into());Some(id)}else{None}}).collect::<BTreeSet<_>>();
  for r in w["actualConditionalMeaningAssignments"].as_array().into_iter().flatten(){let Some(id)=r["conditionalChosenSemanticHypothesisId"].as_str()else{continue;};let Some(h)=scene.hypotheses.iter().find(|h|h.id==id)else{continue;};if h.model_source_evidence_relations.iter().all(|rid|chosen.contains(rid.as_str()))&&h.conditional_reference_relations.iter().all(|rid|recurrence.contains(rid.as_str())){result.hypotheses.entry(id.into()).or_default().insert(wid.into());}}
 }result}
/// Rejoin measured/projected event frame structure and guarded same-source
/// cross-modality associations to their original explicit receipts. Neither
/// presentation clock correspondence nor acoustic overlap implies emitting
/// object, physical interaction, speech meaning, or event causality.
#[derive(Default)]struct EventEvidence{memberships:BTreeSet<String>,associations:BTreeMap<String,&'static str>}
fn event_evidence(scene:&Scene)->EventEvidence{let mut evidence=EventEvidence::default();for o in scene.occurrences.values(){for a in &o.source_attributes{
 let frame=&a["actualNativeSourceProjectedEventFrame"];if frame["schema"]=="asterion.control.native-original-source-projected-event-frame/1"&&frame["actualNativeSourceProjectedEventOccurrenceId"]==o.id&&frame["conditionalProjectedRelationNotPhysicalActionOrCausalFact"]==true{for p in frame["actualOriginalSourceProjectedEventRoleBindings"].as_array().into_iter().flatten(){let Some(rid)=p["actualOriginalSourceEventParticipationRelationId"].as_str()else{continue;};if scene.relations.get(rid).is_some_and(|r|r.from==o.id&&p["actualOriginalSourceOccurrenceId"]==r.to&&r.relation==RelationKind::EventParticipation&&!r.source_facts.is_empty()){evidence.memberships.insert(rid.into());}}}
 for rid in a["actualOriginalSourceEpisodeFramePartRelationIds"].as_array().into_iter().flatten().filter_map(Value::as_str){if scene.relations.get(rid).is_some_and(|r|r.from==o.id&&r.relation==RelationKind::SourcePart&&a["actualOriginalNativeProjectedEventFrameOccurrenceIds"].as_array().is_some_and(|v|v.iter().any(|id|id==r.to.as_str()))&&!r.source_facts.is_empty()){evidence.memberships.insert(rid.into());}}
 let av=&a["actualOriginalSourceCrossModalEpisodeAssociations"];if av["physicalEventCauseActionOrSpeechTruthEstablished"]!=false{continue;}
 for p in av["actualOriginalEpisodePresentationAssociations"].as_array().into_iter().flatten(){let Some(rid)=p["actualOriginalClockCorrespondenceRelationId"].as_str()else{continue;};if p["actualOriginalSourceEpisodeOccurrenceId"]==o.id&&p["sourceOrdinalClockNotAutomaticallyInterchangeableWithPresentationTime"]==true&&p["actualExactMatchingOriginalEndpointPins"].as_array().is_some_and(|pins|pins.len()>=2)&&scene.relations.get(rid).is_some_and(|r|r.from==o.id&&p["actualIndependentSourcePresentationIntervalOccurrenceId"]==r.to&&!r.source_facts.is_empty()){evidence.memberships.insert(rid.into());}}
 for p in av["actualOriginalEpisodeAcousticClockAssociations"].as_array().into_iter().flatten(){let Some(rid)=p["actualConditionalSourceClockAssociationRelationId"].as_str()else{continue;};if p["actualOriginalSourceEpisodeOccurrenceId"]==o.id&&p["actualBoundedSourceClockOverlapEstablished"]==true&&p["audioVisualTimingNotActionCauseOrSpeechTruth"]==true&&scene.relations.get(rid).is_some_and(|r|p["actualOriginalVisualPresentationIntervalOccurrenceId"]==r.from&&p["actualOriginalAcousticIntervalOccurrenceId"]==r.to&&!r.source_facts.is_empty()&&scene.occurrences[&r.from].scope==scene.occurrences[&r.to].scope){evidence.associations.insert(rid.into(),"source_guarded_audio_visual_overlap");}}
 for p in av["actualOriginalEpisodeAttributedDocumentAssociations"].as_array().into_iter().flatten(){let Some(rid)=p["actualOriginalAttributedDocumentSourceReferenceRelationId"].as_str()else{continue;};if p["actualOriginalSourceEpisodeOccurrenceId"]==o.id&&p["originalDocumentWordingNotObservedEventTruth"]==true&&scene.relations.get(rid).is_some_and(|r|(p["actualOriginalSourcePresentationOccurrenceId"]==r.from||p["actualOriginalSourcePresentationOccurrenceId"]==r.to)&&!r.source_facts.is_empty()){evidence.associations.insert(rid.into(),"source_document_attributed_event_context");}}
 }}evidence}
fn relation_worlds(r:&Relation,world:&WorldIndex,event:&EventEvidence)->Option<BTreeSet<String>>{if matches!(r.status,Status::Measured|Status::Attributed|Status::Derived){return Some(BTreeSet::new());}if event.memberships.contains(&r.id)||event.associations.contains_key(&r.id){return Some(BTreeSet::new());}if world.explicit.contains(&r.id){return world.relations.get(&r.id).cloned();}
 // Explicit original source topology/membership observations can remain
 // conditional source structure even when no joint model relation variable
 // was admitted. Never grant this exception to inferred physical roles.
 if matches!(r.source_relation.as_str(),"source-conditional-directed-connection"|"source-conditional-undirected-connection"|"observed_arrow_shape_connection_hypothesis_not_causality"|"source-conditional-section-heading-association"|"source-conditional-section-panel-association"|"source-conditional-table-header-membership"|"source-conditional-table-column-field-membership"|"source-conditional-table-row-field-membership"|"source-conditional-chart-category-segment-membership"|"source-conditional-chart-series-segment-membership"){return Some(BTreeSet::new());}None}
fn represented_membership(r:&Relation,scene:&Scene,event_evidence:&EventEvidence)->Option<(Family,String,String)>{let a=scene.occurrences.get(&r.from)?;let b=scene.occurrences.get(&r.to)?;let name=r.source_relation.as_str();
 let same=a.scope==b.scope;let original=matches!(r.status,Status::Measured|Status::Attributed|Status::Derived);let make=|k,a:&Occurrence,b:&Occurrence|Some((k,a.id.clone(),b.id.clone()));
 if event_evidence.memberships.contains(&r.id){return make(Family::EventContext,a,b);}if r.relation==RelationKind::Contains&&original&&strict_parent(a,b){return make(Family::ProjectedEnclosure,a,b);}
 if same{match name{"source-conditional-section-heading-association"|"source-conditional-section-panel-association"=>return make(Family::DocumentSection,a,b),"source-conditional-table-header-membership"|"source-conditional-table-column-field-membership"=>return make(Family::TableColumn,a,b),"source-conditional-table-row-field-membership"=>return make(Family::TableRow,a,b),"source-conditional-chart-category-segment-membership"=>return make(Family::ChartCategory,a,b),"source-conditional-chart-series-segment-membership"=>return make(Family::ChartSeries,a,b),_=>{}}
  if r.relation==RelationKind::SourcePart&&original{if strict_parent(a,b)||temporal_parent(a,b){return make(Family::StructuredMembership,a,b);}if strict_parent(b,a)||temporal_parent(b,a){return make(Family::StructuredMembership,b,a);}}
 }
 // An actual explicit event/context-to-participant relation may span
 // modality/coordinate scopes. The scope bridge is relation evidence, not
 // an inference that two region observations are the same physical role.
 if matches!(r.relation,RelationKind::EventParticipation|RelationKind::SourcePart)&&event(a)!=event(b){if event(a){return make(Family::EventContext,a,b);}return make(Family::EventContext,b,a);}
 None}
fn membership(scene:&Scene,parent:String,child:String,family:Family,rels:BTreeSet<String>,hypotheses:BTreeSet<String>,source_facts:Vec<SourceRef>,worlds:BTreeSet<String>,conditional:bool)->Option<Membership>{if parent==child||source_facts.is_empty(){return None;}let a=scene.occurrences.get(&parent)?;let b=scene.occurrences.get(&child)?;
 let id=fingerprint(&(&parent,&child,&family,&rels,&hypotheses,&worlds));Some(Membership{id,parent,child,family,parent_scope:a.scope.clone(),child_scope:b.scope.clone(),original_relation_ids:rels,original_semantic_hypothesis_ids:hypotheses,source_facts:refs(source_facts),worlds,projected_immediate:family==Family::ProjectedEnclosure,conditional,competing_parent_ids:BTreeSet::new()})}
fn projected_immediacy(scene:&Scene,rows:&mut[Membership],work:&mut u64,c:&AtomicBool)->Result<usize,String>{let mut children=BTreeMap::<String,BTreeSet<String>>::new();let mut parents=BTreeMap::<String,Vec<usize>>::new();for(i,m)in rows.iter().enumerate(){if m.family==Family::ProjectedEnclosure{children.entry(m.parent.clone()).or_default().insert(m.child.clone());parents.entry(m.child.clone()).or_default().push(i);}}
 let mut deferred=0usize;let area=|id:&str|scene.occurrences[id].normalized_bounds.map(|b|(b[2]-b[0])*(b[3]-b[1])).unwrap_or(1.0);
 // Strict original projected containment gives a partial order by area.
 // Reduce the *admitted* source graph by intersecting each parent's actual
 // child-edge index with the current occurrence's parent set. Do not rely
 // on a transitive closure which may itself have source-resource gaps.
 for ids in parents.values_mut(){ids.sort_by(|&i,&j|area(&rows[i].parent).total_cmp(&area(&rows[j].parent)).then(rows[i].parent.cmp(&rows[j].parent)));let parent_set=ids.iter().map(|&i|rows[i].parent.clone()).collect::<BTreeSet<_>>();let mut known=BTreeMap::<String,bool>::new();for &i in ids.iter(){stop(c)?;let parent=rows[i].parent.clone();if let Some(immediate)=known.get(&parent){rows[i].projected_immediate=*immediate;continue;}
  let mut immediate=true;let mut complete=true;let actual_children=&children[&parent];let scan=if actual_children.len()<=parent_set.len(){actual_children}else{&parent_set};let other=if actual_children.len()<=parent_set.len(){&parent_set}else{actual_children};for q in scan{if *work==0{complete=false;deferred+=1;break;}*work-=1;if other.contains(q){immediate=false;break;}}
  rows[i].projected_immediate=complete&&immediate;known.insert(parent,rows[i].projected_immediate);}
  let alternatives=ids.iter().filter(|&&i|rows[i].projected_immediate).map(|&i|rows[i].parent.clone()).collect::<BTreeSet<_>>();for &i in ids.iter(){if rows[i].projected_immediate{let mut rest=alternatives.clone();rest.remove(&rows[i].parent);rows[i].competing_parent_ids=rest;}}
 }Ok(deferred)}
fn ancestry(start:&str,by_child:&BTreeMap<String,Vec<usize>>,members:&[Membership],worlds:&BTreeSet<String>,work:&mut u64,c:&AtomicBool)->Result<(Vec<Ancestor>,bool),String>{let initial=Ancestor{context:start.into(),path:vec![],family:None,worlds:worlds.clone(),conditional:false};let mut out=vec![initial.clone()];let mut queue=VecDeque::from([(initial,BTreeSet::from([start.to_owned()]))]);let mut seen=BTreeSet::<(String,Option<Family>,BTreeSet<String>)>::new();let mut complete=true;
 while let Some((a,visited))=queue.pop_front(){stop(c)?;for &i in by_child.get(&a.context).into_iter().flatten(){if *work==0{complete=false;break;}*work-=1;let p=&members[i];if a.family.is_some_and(|x|x!=p.family)||p.family==Family::ProjectedEnclosure&&!p.projected_immediate||visited.contains(&p.parent){continue;}let Some(worlds)=intersect_worlds(&a.worlds,&p.worlds)else{continue;};let key=(p.parent.clone(),Some(p.family),worlds.clone());if !seen.insert(key){continue;}let mut path=a.path.clone();path.push(p.id.clone());let next=Ancestor{context:p.parent.clone(),path,family:Some(p.family),worlds,conditional:a.conditional||p.conditional||!p.competing_parent_ids.is_empty()};let mut next_visited=visited.clone();next_visited.insert(p.parent.clone());out.push(next.clone());queue.push_back((next,next_visited));}
 if !complete{break;}}
 Ok((out,complete))}
fn links(scene:&Scene,world:&WorldIndex,event:&EventEvidence)->Vec<Link>{let mut result=Vec::new();for r in scene.relations.values(){let external=event.associations.get(&r.id).copied();if (!matches!(r.relation,RelationKind::SourceConnection|RelationKind::EventParticipation)&&external.is_none())||r.source_facts.is_empty(){continue;}let Some(worlds)=relation_worlds(r,world,event)else{continue;};let name=r.source_relation.as_str();let directed=r.relation==RelationKind::SourceConnection&&!name.contains("undirected")&&(name.contains("directed-source")||name.contains("directed-connection")||name=="observed_arrow_shape_connection_hypothesis_not_causality"||r.source_attributes.iter().any(|a|matches!(a["conditionalEffectiveSourceDirection"].as_str(),Some("first"|"second"))));result.push(Link{first:r.from.clone(),second:r.to.clone(),predicate:if let Some(v)=external{v.into()}else if r.relation==RelationKind::SourceConnection{"depicted_source_connection".into()}else{"source_event_participation".into()},kind:name.into(),relations:BTreeSet::from([r.id.clone()]),hypotheses:BTreeSet::new(),refs:r.source_facts.clone(),worlds,directed,negative:false,counter:false,conditional:r.status==Status::Conditional});}
 for h in &scene.hypotheses{if h.subjects.len()!=2||h.source_facts.is_empty()||matches!(h.predicate.as_str(),"has_part"|"part_of"|"contains"|"inside"){continue;}let Some(worlds)=world.hypotheses.get(&h.id).cloned()else{continue;};let mut relation_ids=h.support_relations.iter().chain(&h.counter_relations).chain(&h.model_source_evidence_relations).chain(&h.conditional_reference_relations).cloned().collect::<BTreeSet<_>>();relation_ids.retain(|r|scene.relations.contains_key(r));let mut source=h.source_facts.clone();for id in &relation_ids{source.extend(scene.relations[id].source_facts.clone());}result.push(Link{first:h.subjects[0].clone(),second:h.subjects[1].clone(),predicate:h.predicate.clone(),kind:"selected-source-semantic-proposition".into(),relations:relation_ids,hypotheses:BTreeSet::from([h.id.clone()]),refs:refs(source),worlds,directed:false,negative:h.negative,counter:!h.counter_relations.is_empty(),conditional:true});}
 result}
pub(super) fn analyze(scene:&Scene,joint:&Value,objective:&str,grant:&Value,c:&AtomicBool)->Result<Hierarchy,String>{let world=world_index(joint,scene);let event=event_evidence(scene);let mut work=grant["work"].as_u64().unwrap_or(10000)/6;let mem=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/16;let mut bytes=0u64;let mut deferred=0usize;let mut member_index=BTreeMap::<String,Membership>::new();let q=terms0(objective);
 for r in scene.relations.values(){stop(c)?;let Some((family,parent,child))=represented_membership(r,scene,&event)else{continue;};let Some(worlds)=relation_worlds(r,&world,&event)else{continue;};let Some(m)=membership(scene,parent,child,family,BTreeSet::from([r.id.clone()]),BTreeSet::new(),r.source_facts.clone(),worlds,r.status==Status::Conditional)else{continue;};let charge=crate::cognition::engineering::resident_bytes(&json!(m))?.saturating_mul(2);if bytes.saturating_add(charge)>mem/2{deferred+=1;continue;}bytes+=charge;member_index.insert(m.id.clone(),m);}
 // Only the actual selected source part proposition contributes in a
 // particular conditional semantic structure. Projected enclosure does
 // not prove this semantic part relation, so keep its different family.
 for h in &scene.hypotheses{stop(c)?;if h.negative||!h.counter_relations.is_empty()||h.subjects.len()!=2||!matches!(h.predicate.as_str(),"has_part"|"part_of"){continue;}let Some(worlds)=world.hypotheses.get(&h.id).cloned()else{continue;};let(parent,child)=if h.predicate=="part_of"{(&h.subjects[1],&h.subjects[0])}else{(&h.subjects[0],&h.subjects[1])};let mut relations=h.support_relations.iter().chain(&h.model_source_evidence_relations).chain(&h.conditional_reference_relations).cloned().collect::<BTreeSet<_>>();relations.retain(|id|scene.relations.contains_key(id));let Some(m)=membership(scene,parent.clone(),child.clone(),Family::DepictedPart,relations,BTreeSet::from([h.id.clone()]),h.source_facts.clone(),worlds,true)else{continue;};let charge=crate::cognition::engineering::resident_bytes(&json!(m))?.saturating_mul(2);if bytes.saturating_add(charge)>mem/2{deferred+=1;continue;}bytes+=charge;member_index.insert(m.id.clone(),m);}
 let mut members=member_index.into_values().collect::<Vec<_>>();deferred+=projected_immediacy(scene,&mut members,&mut work,c)?;
 let mut unit_map=BTreeMap::<(String,Family,Option<String>),Unit>::new();let mut by_child=BTreeMap::<String,Vec<usize>>::new();for(i,m)in members.iter().enumerate(){if m.family==Family::ProjectedEnclosure&&!m.projected_immediate{continue;}by_child.entry(m.child.clone()).or_default().push(i);
  // Members selected in different conditional interpretation worlds do not
  // become a single apparently coherent object. Unconditional projection
  // units are separate and may be composed with a compatible world later.
  let worlds=if m.worlds.is_empty(){vec![None]}else{m.worlds.iter().map(|w|Some(w.clone())).collect::<Vec<_>>()};for world in worlds{let key=(m.parent.clone(),m.family,world.clone());let unit=unit_map.entry(key).or_insert_with(||Unit{id:fingerprint(&(&m.parent,&m.family,&world)),anchor:m.parent.clone(),family:m.family,scope:m.parent_scope.clone(),member_ids:BTreeSet::new(),membership_ids:BTreeSet::new(),worlds:world.into_iter().collect()});unit.member_ids.insert(m.child.clone());unit.membership_ids.insert(m.id.clone());}}
 let member_by_id=members.iter().map(|m|(m.id.as_str(),m)).collect::<BTreeMap<_,_>>();// General n-ary source propositions retain the contextual alternatives
 // of every ordered source role. Keep them factored by participant instead
 // of enumerating all cross-products or collapsing into binary pairs.
 let mut multi_role_relationships=Vec::new();let mut multi_work=work/3;work-=multi_work;let mut multi_deferred=0usize;
 for h in scene.hypotheses.iter().filter(|h|h.subjects.len()>2){stop(c)?;let Some(worlds)=world.hypotheses.get(&h.id).cloned()else{continue;};let mut rows=Vec::new();let mut source=h.source_facts.clone();let mut relation_ids=h.support_relations.iter().chain(&h.counter_relations).chain(&h.model_source_evidence_relations).chain(&h.conditional_reference_relations).cloned().collect::<BTreeSet<_>>();let mut complete=true;let mut contextual=false;
  for (ordinal,id) in h.subjects.iter().enumerate(){if !scene.occurrences.contains_key(id){complete=false;break;}let(paths,done)=ancestry(id,&by_child,&members,&worlds,&mut multi_work,c)?;complete&=done;let mut alternatives=Vec::new();for a in paths{if a.path.is_empty(){continue;}contextual=true;for membership in &a.path{if let Some(m)=member_by_id.get(membership.as_str()){source.extend(m.source_facts.clone());relation_ids.extend(m.original_relation_ids.iter().cloned());}}alternatives.push(ContextAlternative{source_context:a.context,source_membership_path:a.path,family:a.family,worlds:a.worlds,conditional:a.conditional});}rows.push(MultiRole{role_ordinal:ordinal,original_source_role:id.clone(),context_alternatives:alternatives});}
  if !complete{multi_deferred+=1;}if rows.len()!=h.subjects.len()||!contextual||source.is_empty(){continue;}let row=MultiRelation{id:fingerprint(&(&h.id,&h.subjects,&worlds)),original_hypothesis:h.id.clone(),original_predicate:h.predicate.clone(),ordered_roles:rows,source_facts:refs(source),relation_ids,worlds,negative:h.negative,counter:!h.counter_relations.is_empty(),complete_contexts:complete};let charge=crate::cognition::engineering::resident_bytes(&json!(row))?.saturating_mul(2);if bytes.saturating_add(charge)>mem{multi_deferred+=1;continue;}bytes+=charge;multi_role_relationships.push(row);
 }work=work.saturating_add(multi_work);
 let mut links=links(scene,&world,&event);links.sort_by_key(|r|std::cmp::Reverse((terms0(&r.predicate).intersection(&q).count(),usize::from(r.kind=="selected-source-semantic-proposition"),usize::from(r.directed))));let mut lifted=Vec::new();let mut seen=BTreeSet::<String>::new();let mut deferred_lifts=0usize;let mut ancestor_cache=BTreeMap::<(String,BTreeSet<String>),Vec<Ancestor>>::new();let mut ancestor_cache_bytes=0u64;
 // A source role may belong to more than one context. Preserve distinct
 // alternatives and their exact path; only combine same-world memberships.
 for link in links{stop(c)?;if work==0{deferred_lifts+=1;continue;}
  let mut cached_ancestors=|id:&str|->Result<(Vec<Ancestor>,bool),String>{let key=(id.to_owned(),link.worlds.clone());if let Some(rows)=ancestor_cache.get(&key){return Ok((rows.clone(),true));}let(rows,complete)=ancestry(id,&by_child,&members,&link.worlds,&mut work,c)?;let cost=rows.iter().map(|r|256u64+(r.path.len()+r.worlds.len())as u64*96).fold(0u64,u64::saturating_add);if complete&&ancestor_cache_bytes.saturating_add(cost)<=mem/6{ancestor_cache_bytes+=cost;ancestor_cache.insert(key,rows.clone());}Ok((rows,complete))};
  let(a,ac)=cached_ancestors(&link.first)?;let(b,bc)=cached_ancestors(&link.second)?;drop(cached_ancestors);if !ac||!bc{deferred_lifts+=1;}
  for x in &a{for y in &b{if work==0{deferred_lifts+=1;break;}work-=1;if x.path.is_empty()&&y.path.is_empty(){continue;}if x.context==link.second||y.context==link.first{continue;}let Some(worlds)=intersect_worlds(&x.worlds,&y.worlds)else{continue;};let key=fingerprint(&(&x.context,&y.context,&link.first,&link.second,&link.predicate,&link.negative,&x.path,&y.path,&worlds));if !seen.insert(key.clone()){continue;}
   let mut source=link.refs.clone();let mut relation_ids=link.relations.clone();let mut hypothesis_ids=link.hypotheses.clone();for path in x.path.iter().chain(&y.path){let Some(m)=member_by_id.get(path.as_str())else{continue;};source.extend(m.source_facts.clone());relation_ids.extend(m.original_relation_ids.iter().cloned());hypothesis_ids.extend(m.original_semantic_hypothesis_ids.iter().cloned());}
   let lift=Lift{id:key,first_context:x.context.clone(),second_context:y.context.clone(),first_original_role:link.first.clone(),second_original_role:link.second.clone(),first_context_path:x.path.clone(),second_context_path:y.path.clone(),original_predicate:link.predicate.clone(),original_relation_kind:link.kind.clone(),relation_ids,original_semantic_hypothesis_ids:hypothesis_ids,source_facts:refs(source),worlds,original_direction_established:link.directed,negative:link.negative,counter:link.counter,internal_context:x.context==y.context,conditional:link.conditional||x.conditional||y.conditional};let charge=crate::cognition::engineering::resident_bytes(&json!(lift))?.saturating_mul(2);if bytes.saturating_add(charge)>mem{deferred_lifts+=1;continue;}bytes+=charge;lifted.push(lift);}
  }
 }
 Ok(Hierarchy{schema:VERSION,memberships:members,units:unit_map.into_values().collect(),lifted_relationships:lifted,multi_role_relationships,original_scene_hierarchy_not_physical_identity:true,context_connection_not_direct_physical_relation_or_cause:true,deferred_source_memberships:deferred,deferred_context_compositions:deferred_lifts.saturating_add(multi_deferred),complete_for_admitted_source:deferred==0&&deferred_lifts==0&&multi_deferred==0})
}
/// Reusable native state candidates for an independently solved depiction
/// trajectory. Parent/child and ordered participant/context identities
/// stay canonical; no label, class guess or rounded geometry is used as
/// identity. The trajectory consumer decides whether all roles have
/// independently grounded correspondences in one selected source world.
pub(super) struct TrajectoryState{
 pub(super) predicate:String,pub(super) occurrence_ids:Vec<String>,pub(super) state:String,
 pub(super) source_facts:Vec<SourceRef>,pub(super) witness:Value,pub(super) projected_membership:bool,
}
fn trajectory_family(family:&Family)->&'static str{match family{
 Family::ProjectedEnclosure=>"source_hierarchical_projected_enclosure_membership",
 Family::StructuredMembership=>"source_hierarchical_structured_membership",
 Family::DepictedPart=>"source_hierarchical_depicted_part_membership",
 Family::DocumentSection=>"source_hierarchical_document_section_membership",
 Family::TableColumn=>"source_hierarchical_table_column_membership",
 Family::TableRow=>"source_hierarchical_table_row_membership",
 Family::ChartCategory=>"source_hierarchical_chart_category_membership",
 Family::ChartSeries=>"source_hierarchical_chart_series_membership",
 Family::EventContext=>"source_hierarchical_event_context_membership"
}}
/// Independent source membership receipts whose child roles can help
/// propose a higher-order contextual correspondence. This does not imply
/// that matching groups are physically identical or that missing members
/// are unobserved, absent, or unchanged.
pub(super) struct ContextMember{
 pub(super) parent:String,pub(super) child:String,pub(super) predicate:String,pub(super) refs:Vec<SourceRef>,pub(super) relation_ids:BTreeSet<String>,pub(super) witness:Value,
}
pub(super) fn context_members(scene:&Scene,world:&Value,eligible:&BTreeSet<&str>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<ContextMember>,bool),String>{
 let Some(h)=scene.hierarchy.as_ref()else{return Ok((vec![],true));};let wid=world["conditionalSceneInterpretationId"].as_str().unwrap_or("");let mut out=Vec::new();let mut complete=h.complete_for_admitted_source;let mut resident=0u64;
 for m in &h.memberships{stop(c)?;if *work==0{complete=false;break;}*work-=1;if !eligible.contains(m.child.as_str())||m.parent==m.child||m.parent_scope!=m.child_scope||m.source_facts.is_empty()||!m.worlds.is_empty()&&!m.worlds.contains(wid)||m.family==Family::EventContext{continue;}
  // Exclude alternate chosen or indirectly enclosing parents as a basis
  // for *independent* higher-order identity proposals. Exact original
  // represented structure is the source of the proposal, not a prior
  // inferred identity or a selected semantic-only part relation.
  if m.conditional||!m.original_semantic_hypothesis_ids.is_empty()||!m.competing_parent_ids.is_empty()||m.family==Family::ProjectedEnclosure&&!m.projected_immediate{continue;}
  let original=m.original_relation_ids.iter().all(|id|scene.relations.get(id).is_some_and(|r|matches!(r.status,Status::Measured|Status::Attributed|Status::Derived)&&!r.source_facts.is_empty()));
  if !original||m.original_relation_ids.is_empty(){continue;}
  let witness=json!({"actualIndependentOriginalContextMembership":m,"actualOriginalSourceRelationIds":m.original_relation_ids,"originalSourceMembershipNotPhysicalIdentityEstablished":true});
  let charge=crate::cognition::engineering::resident_bytes(&witness)?.saturating_mul(2);if resident.saturating_add(charge)>memory{complete=false;continue;}resident+=charge;
  out.push(ContextMember{parent:m.parent.clone(),child:m.child.clone(),predicate:if m.family==Family::ProjectedEnclosure{"source_hierarchical_immediate_projected_parent".into()}else{trajectory_family(&m.family).into()},refs:m.source_facts.clone(),relation_ids:m.original_relation_ids.clone(),witness});
 }
 Ok((out,complete))
}
pub(super) fn trajectory_states(scene:&Scene,world:&Value,roles:&BTreeSet<&str>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<TrajectoryState>,bool),String>{
 let Some(h)=scene.hierarchy.as_ref()else{return Ok((vec![],true));};let wid=world["conditionalSceneInterpretationId"].as_str().unwrap_or("");let active=|w:&BTreeSet<String>|w.is_empty()||w.contains(wid);
 let mut out=Vec::new();let mut complete=h.complete_for_admitted_source;let mut resident=0u64;
 for m in &h.memberships{stop(c)?;if *work==0{complete=false;break;}*work-=1;
  if !active(&m.worlds)||!roles.contains(m.parent.as_str())||!roles.contains(m.child.as_str())||m.parent==m.child||m.source_facts.is_empty(){continue;}
  let projected=m.family==Family::ProjectedEnclosure;
  // A non-immediate enclosure can coexist with a different immediate
  // parent. Keep it as a different structural property instead of
  // silently treating an ancestor as the same parent.
  let predicate=if projected&&m.projected_immediate{"source_hierarchical_immediate_projected_parent"}else{trajectory_family(&m.family)};
  let state=if projected&&m.projected_immediate&&!m.competing_parent_ids.is_empty(){"conditional-state-with-source-opposition"}else{"positive"};
  let witness=json!({"actualOriginalHierarchyMembership":m,"actualOriginalSourceRelationIds":m.original_relation_ids,"actualOriginalHierarchySemanticHypothesisIds":m.original_semantic_hypothesis_ids,"actualOrderedSourceParentAndChildOccurrences":[m.parent,m.child],"actualOriginalConditionalSceneInterpretationId":wid,"originalSourceMembershipNotPhysicalIdentityEstablished":true});
  let charge=crate::cognition::engineering::resident_bytes(&witness)?.saturating_mul(2);if resident.saturating_add(charge)>memory{complete=false;continue;}resident+=charge;
  out.push(TrajectoryState{predicate:predicate.into(),occurrence_ids:vec![m.parent.clone(),m.child.clone()],state:state.into(),source_facts:m.source_facts.clone(),witness,projected_membership:projected});
 }
 for r in &h.lifted_relationships{stop(c)?;if *work==0{complete=false;break;}*work-=1;if !active(&r.worlds)||r.source_facts.is_empty(){continue;}
  let ordered=[&r.first_context,&r.first_original_role,&r.second_original_role,&r.second_context];if ordered.iter().any(|id|!roles.contains(id.as_str())){continue;}
  // Alias positions in a lifted relation are legitimate (a participant
  // may itself be its context). Keep their positions in the witness and
  // use the distinct ordered canonical participant identities for the
  // trajectory's common source-time alignment.
  let mut seen=BTreeSet::new();let ids=ordered.iter().filter(|id|seen.insert(id.as_str())).map(|id|(*id).to_string()).collect::<Vec<_>>();if ids.len()<3{continue;}
  let witness=json!({"actualOriginalLiftedHierarchicalSourceRelation":r,"actualOriginalSourceRelationIds":r.relation_ids,"actualOriginalHierarchySemanticHypothesisIds":r.original_semantic_hypothesis_ids,"actualOriginalOrderedContextAndParticipantOccurrences":ordered,"actualOriginalContextParticipantPositionsMayAlias":true,"actualOriginalConditionalSceneInterpretationId":wid,"sourceContextRelationNotDirectPhysicalRelationOrCause":true});
  let charge=crate::cognition::engineering::resident_bytes(&witness)?.saturating_mul(2);if resident.saturating_add(charge)>memory{complete=false;continue;}resident+=charge;
  out.push(TrajectoryState{predicate:format!("source_hierarchical_contextual_{}",r.original_predicate),occurrence_ids:ids,state:(if r.counter{"conditional-state-with-source-opposition"}else if r.negative{"negative"}else{"positive"}).into(),source_facts:r.source_facts.clone(),witness,projected_membership:false});
 }
 // A higher-order event or relation can have more than two ordered roles.
 // Do not flatten its context alternatives into a single invented world.
 // Only individually unique, world-compatible role context choices are
 // emitted, and unresolved alternatives remain visible in the shared scene.
 for r in &h.multi_role_relationships{stop(c)?;if *work==0{complete=false;break;}*work-=1;if !active(&r.worlds)||r.source_facts.is_empty()||!r.complete_contexts{continue;}
  let mut ordered=Vec::new();let mut witnesses=Vec::new();let mut all_refs=r.source_facts.clone();let mut valid=true;
  for role in &r.ordered_roles{if *work==0{complete=false;valid=false;break;}*work-=1;
   let available=role.context_alternatives.iter().filter(|a|active(&a.worlds)).collect::<Vec<_>>();let [context]=available.as_slice()else{valid=false;break;};
   if !roles.contains(role.original_source_role.as_str())||!roles.contains(context.source_context.as_str()){valid=false;break;}
   let mut path_complete=true;for membership_id in &context.source_membership_path{let Some(m)=h.memberships.iter().find(|m|m.id==*membership_id&&active(&m.worlds))else{path_complete=false;break;};all_refs.extend(m.source_facts.clone());}
   if !path_complete{valid=false;break;}ordered.push(role.original_source_role.clone());ordered.push(context.source_context.clone());witnesses.push(json!({"originalRoleOrdinal":role.role_ordinal,"actualOriginalSourceRole":role.original_source_role,"actualUniqueConditionalRoleContext":context}));
  }
  if !valid{continue;}let mut seen=BTreeSet::new();let ids=ordered.iter().filter(|id|seen.insert(id.as_str())).cloned().collect::<Vec<_>>();if ids.len()<3{continue;}
  let witness=json!({"actualOriginalHigherOrderHierarchicalRelation":r,"actualOriginalSourceRelationIds":r.relation_ids,"actualOriginalOrderedRoleContextOccurrences":ordered,"actualOriginalDistinctNativeRoleContextWitnesses":witnesses,"actualOriginalConditionalSceneInterpretationId":wid,"sourceContextRelationNotDirectPhysicalRelationOrCause":true});
  let charge=crate::cognition::engineering::resident_bytes(&witness)?.saturating_mul(2);if resident.saturating_add(charge)>memory{complete=false;continue;}resident+=charge;
  out.push(TrajectoryState{predicate:format!("source_hierarchical_multirole_{}",r.original_predicate),occurrence_ids:ids,state:(if r.counter{"conditional-state-with-source-opposition"}else if r.negative{"negative"}else{"positive"}).into(),source_facts:refs(all_refs),witness,projected_membership:false});
 }
 Ok((out,complete))
}
/// Native conditional source premises keep hierarchy and context-connection
/// predicates distinct from the ordinary physical part/connected predicates.
/// Exact source scopes and compatible interpretation choices remain required.
/// Distinct original source membership operands in the same source fact
/// are valid structural context for conditional native role abstraction.
/// Selected conditional model part interpretations are not independent.
pub(super) fn original_membership_witness(scene:&Scene,r:&Relation)->Option<Value>{
 let hierarchy=scene.hierarchy.as_ref()?;for m in &hierarchy.memberships{
  if m.conditional||!m.original_relation_ids.contains(&r.id)||m.original_semantic_hypothesis_ids.len()>0||m.source_facts.is_empty()||m.parent==m.child{continue;}
  if !matches!(m.family,Family::StructuredMembership|Family::DocumentSection|Family::TableColumn|Family::TableRow|Family::ChartCategory|Family::ChartSeries|Family::ProjectedEnclosure){continue;}
  if !((m.parent==r.from&&m.child==r.to)||(m.parent==r.to&&m.child==r.from)){continue;}
  return Some(json!({"actualOriginalStructuralMeasurementChannel":"revalidated-original-canonical-source-membership","actualOriginalMembershipWitness":m,"actualOriginalStructuralRelationId":r.id,"actualSourceMembershipNotPhysicalIdentity":true}));
 }None
}
pub(super) fn premises(scene:&Scene,scope:&Scope,world:&Value,vocabulary:&BTreeSet<String>)->Vec<(Atom,Vec<SourceRef>,Value)>{let Some(h)=scene.hierarchy.as_ref()else{return vec![];};let includes=|id:&str|scene.occurrences.get(id).is_some_and(|o|&o.scope==scope);let wid=world["conditionalSceneInterpretationId"].as_str().unwrap_or("");let active=|w:&BTreeSet<String>|w.is_empty()||w.contains(wid);let mut out=Vec::new();
 for m in &h.memberships{if !includes(&m.parent)||!includes(&m.child)||!active(&m.worlds){continue;}let p=match m.family{Family::ProjectedEnclosure if m.projected_immediate=>"source_scene_immediate_projected_parent",Family::ProjectedEnclosure=>continue,Family::DepictedPart=>"source_scene_depicted_part_membership",Family::EventContext=>"source_scene_event_context_member",_=>"source_scene_structured_context_member"};if vocabulary.contains(p){out.push((Atom{predicate:p.into(),arguments:vec![json!(m.parent),json!(m.child)],negative:false},m.source_facts.clone(),json!({"actualNativeSourceHierarchyMembership":m,"physicalPartOrClassEstablished":false})));}}
 for r in &h.lifted_relationships{if !active(&r.worlds)||r.counter{continue;}if r.original_predicate=="source_guarded_audio_visual_overlap"&&includes(&r.first_original_role)&&includes(&r.second_original_role)&&vocabulary.contains("source_scene_guarded_audio_visual_overlap"){out.push((Atom{predicate:"source_scene_guarded_audio_visual_overlap".into(),arguments:vec![json!(r.first_original_role),json!(r.second_original_role)],negative:false},r.source_facts.clone(),json!({"actualOriginalSourceHierarchicalRelationship":r,"originalSameGuardedPresentationClockNotActionCauseOrSpeechTruth":true})));}
  if ![&r.first_context,&r.second_context,&r.first_original_role,&r.second_original_role].iter().all(|id|includes(id)){continue;}let p="source_scene_contextual_relation_through_parts";if vocabulary.contains(p){out.push((Atom{predicate:p.into(),arguments:vec![json!(r.first_context),json!(r.first_original_role),json!(r.original_predicate),json!(r.second_original_role),json!(r.second_context)],negative:r.negative},r.source_facts.clone(),json!({"actualOriginalSourceHierarchicalRelationship":r,"sourceContextsNotDirectOrPhysicalRelation":true})));}
  if r.original_predicate=="depicted_source_connection"&&!r.internal_context&&!r.negative&&vocabulary.contains("source_scene_contextual_connection"){out.push((Atom{predicate:"source_scene_contextual_connection".into(),arguments:vec![json!(r.first_context),json!(r.second_context)],negative:false},r.source_facts.clone(),json!({"actualOriginalSourceHierarchicalRelationship":r,"sourceContextsNotDirectOrPhysicalRelation":true})));}}
 if vocabulary.contains("source_scene_multirole_relation_with_contexts"){for r in &h.multi_role_relationships{if !active(&r.worlds)||r.counter||!r.ordered_roles.iter().all(|role|includes(&role.original_source_role)){continue;}let role_ids=r.ordered_roles.iter().map(|role|json!(role.original_source_role)).collect::<Vec<_>>();let contexts=r.ordered_roles.iter().map(|role|json!(role.context_alternatives.iter().filter(|a|active(&a.worlds)&&includes(&a.source_context)).map(|a|&a.source_context).collect::<Vec<_>>())).collect::<Vec<_>>();if contexts.iter().any(|v|v.as_array().is_some_and(|x|!x.is_empty())){out.push((Atom{predicate:"source_scene_multirole_relation_with_contexts".into(),arguments:vec![json!(r.original_predicate),json!(role_ids),json!(contexts)],negative:r.negative},r.source_facts.clone(),json!({"actualOriginalSourceHierarchicalMultiRoleRelation":r,"sourceRoleOrderAndContextAlternativesRetained":true,"sourceContextsNotPhysicalIdentityOrCausation":true})));}}}
 out}

/// These qualified bridges explicitly carry original scope identities and
/// relation paths. Separate source coordinate systems remain separate; the
/// shared native cross-scope rule engine may use the contextual predicates
/// without inventing a coordinate conversion or physical relationship.
pub(super) fn cross_scope_premises(scene:&Scene,world:&Value,vocabulary:&BTreeSet<String>)->Vec<(Atom,Vec<String>,Vec<SourceRef>,Value)>{let Some(h)=scene.hierarchy.as_ref()else{return vec![];};let wid=world["conditionalSceneInterpretationId"].as_str().unwrap_or("");let active=|w:&BTreeSet<String>|w.is_empty()||w.contains(wid);let distinct=|ids:&[String]|ids.iter().filter_map(|id|scene.occurrences.get(id).map(|o|&o.scope)).collect::<BTreeSet<_>>().len()>1;let mut out=Vec::new();
 for m in &h.memberships{if !active(&m.worlds)||m.parent_scope==m.child_scope||m.family!=Family::EventContext{continue;}let p="source_scene_event_context_member";if vocabulary.contains(p){out.push((Atom{predicate:p.into(),arguments:vec![json!(m.parent),json!(m.child)],negative:false},vec![m.parent.clone(),m.child.clone()],m.source_facts.clone(),json!({"actualNativeSourceHierarchyMembership":m,"sourceCoordinateDomainsRetainedSeparately":true})));}}
 for r in &h.lifted_relationships{if !active(&r.worlds)||r.counter{continue;}let ids=BTreeSet::from([r.first_context.clone(),r.second_context.clone(),r.first_original_role.clone(),r.second_original_role.clone()]).into_iter().collect::<Vec<_>>();if !distinct(&ids){continue;}
  if vocabulary.contains("source_scene_contextual_relation_through_parts"){out.push((Atom{predicate:"source_scene_contextual_relation_through_parts".into(),arguments:vec![json!(r.first_context),json!(r.first_original_role),json!(r.original_predicate),json!(r.second_original_role),json!(r.second_context)],negative:r.negative},ids.clone(),r.source_facts.clone(),json!({"actualOriginalSourceHierarchicalRelationship":r,"sourceCoordinateDomainsRetainedSeparately":true,"sourceContextNotPhysicalIdentityOrCausation":true})));}
  if r.original_predicate=="source_document_attributed_event_context"&&vocabulary.contains("source_scene_attributed_document_event_context"){let roles=vec![r.first_original_role.clone(),r.second_original_role.clone()];if distinct(&roles){out.push((Atom{predicate:"source_scene_attributed_document_event_context".into(),arguments:roles.iter().map(|id|json!(id)).collect(),negative:false},roles,r.source_facts.clone(),json!({"actualOriginalSourceHierarchicalRelationship":r,"originalDocumentWordingNotObservedEventTruth":true})));}}
 }
 if vocabulary.contains("source_scene_multirole_relation_with_contexts"){for r in &h.multi_role_relationships{if !active(&r.worlds)||r.counter{continue;}let role_ids=r.ordered_roles.iter().map(|role|json!(role.original_source_role)).collect::<Vec<_>>();let contexts=r.ordered_roles.iter().map(|role|json!(role.context_alternatives.iter().filter(|a|active(&a.worlds)).map(|a|&a.source_context).collect::<Vec<_>>())).collect::<Vec<_>>();let ids=r.ordered_roles.iter().flat_map(|role|std::iter::once(role.original_source_role.clone()).chain(role.context_alternatives.iter().filter(|a|active(&a.worlds)).map(|a|a.source_context.clone()))).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();if distinct(&ids){out.push((Atom{predicate:"source_scene_multirole_relation_with_contexts".into(),arguments:vec![json!(r.original_predicate),json!(role_ids),json!(contexts)],negative:r.negative},ids,r.source_facts.clone(),json!({"actualOriginalSourceHierarchicalMultiRoleRelation":r,"sourceRoleOrderAndContextAlternativesRetained":true,"sourceCoordinateDomainsRetainedSeparately":true})));}}}
 out}
