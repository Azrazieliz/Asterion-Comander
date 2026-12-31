//! Canonical source-conditioned scene representation. Each occurrence is
//! anchored to a current original fact and coordinate domain. Semantic
//! hypotheses and their alternatives refer to occurrences rather than
//! implicitly turning a detected class or a graph node into a physical object.
//! All query proofs and projections use one typed scene.
use super::*;
#[path="source_native_hierarchical_scene_units.rs"] mod source_native_hierarchical_scene_units;
#[path="source_native_topological_roles.rs"] mod source_native_topological_roles;
#[path="source_native_scene_order_constraints.rs"] mod source_native_scene_order_constraints;
#[path="source_scene_state_resource.rs"] mod source_scene_state_resource;
#[path="source_canonical_scene_agenda.rs"] mod source_canonical_scene_agenda;
#[path="source_unified_scene_memory.rs"]
mod source_unified_scene_memory;
#[path="source_unified_multimodal.rs"]
mod source_unified_multimodal;
#[path="source_unified_auditory.rs"]
mod source_unified_auditory;
#[path="source_unified_scene_inference.rs"]
mod source_unified_scene_inference;
#[path="source_symbol_reference.rs"]
mod source_symbol_reference;
#[path="source_scene_admission.rs"]
mod source_scene_admission;
#[path="source_unified_structural_paths.rs"]
mod source_unified_structural_paths;
#[path="source_crossmodal_relation_memory.rs"]
mod source_crossmodal_relation_memory;
#[path="source_same_raster_panel_correspondence.rs"] mod source_same_raster_panel_correspondence;
#[path="source_unified_structural_roles.rs"]
mod source_unified_structural_roles;
#[path="source_cross_media_structure.rs"] mod source_cross_media_structure;
#[path="source_cross_media_relational_proof.rs"] mod source_cross_media_relational_proof;
#[path="source_cross_media_topology_alignment.rs"] mod source_cross_media_topology_alignment;
#[path="source_native_compositional_relations.rs"] mod source_native_compositional_relations;
#[path="source_same_raster_model_fusion.rs"] mod source_same_raster_model_fusion;
#[path="source_cross_format_concept_learning.rs"] mod source_cross_format_concept_learning;
#[path="source_native_experience_concept.rs"] mod source_native_experience_concept;
#[path="source_native_relational_experience.rs"] mod source_native_relational_experience;
#[path="source_native_visual_organization.rs"] mod source_native_visual_organization;
#[path="source_native_visual_explanation_assembly.rs"] mod source_native_visual_explanation_assembly;
#[path="source_native_anchor_free_structural_analogy.rs"] mod source_native_anchor_free_structural_analogy;
#[path="source_native_measured_semantic_acquisition.rs"] mod source_native_measured_semantic_acquisition;
#[path="source_native_structural_glyph_grounding.rs"] mod source_native_structural_glyph_grounding;
#[path="source_lexical_glyph_reading.rs"]mod source_lexical_glyph_reading;
#[path="source_native_composition_features.rs"] mod source_native_composition_features;
#[path="source_native_observed_role_context.rs"] mod source_native_observed_role_context;
#[path="source_native_concept_graph_coherence.rs"] mod source_native_concept_graph_coherence;
#[path="source_visual_definition_grounding.rs"] mod source_visual_definition_grounding;
#[path="source_native_attributed_joint_learning.rs"] mod source_native_attributed_joint_learning;
#[path="source_unified_unlabeled_events.rs"] mod source_unified_unlabeled_events;
#[path="source_unified_sequence_context.rs"]
mod source_unified_sequence_context;
#[path="source_native_multimodal_context_revision.rs"]
mod source_native_multimodal_context_revision;
#[path="source_scene_owner_roles.rs"]
mod source_scene_owner_roles;
#[path="source_acoustic_role_transfer.rs"]
mod source_acoustic_role_transfer;
#[path="source_scene_semantic_memory.rs"] mod source_scene_semantic_memory;
#[path="source_scene_reference_memory.rs"]
mod source_scene_reference_memory;
#[path="source_scene_goal_attention.rs"]
mod source_scene_goal_attention;
#[path="source_voice_semantic_revision.rs"]
mod source_voice_semantic_revision;
#[path="source_role_identity.rs"] mod source_role_identity;
pub(super) fn source_cue_can_name(o:&Value,c:&Value)->bool{source_role_identity::json_cue_can_name(o,c)}
pub(super) fn original_source_prose_content(o:&Value)->bool{source_role_identity::json_source_prose_content(o)}
#[path="source_learned_property_evidence.rs"] mod source_learned_property_evidence;
pub(super) fn learned_property_atoms(o:&Value)->Vec<Value>{source_learned_property_evidence::json_rows(o)}
pub(super) fn typed_learned_class_bridge(o:&Value,bridge:&Value)->Option<Value>{source_learned_property_evidence::json_typed_class_bridge(o,bridge)}
#[path="source_unified_scene_reasoning.rs"]
mod source_unified_scene_reasoning;
pub(in crate::cognition::workspace) use source_unified_scene_reasoning::SourceRoleConceptAligner;
pub(in crate::cognition::workspace) use source_unified_scene_reasoning::verified_scene_checkpoint;
pub(super) fn owner_role_correction(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{source_scene_owner_roles::handle(s,grant,c)}
pub(super) fn live_goal_role_revision_rows(s:&Interaction)->Vec<Value>{source_scene_owner_roles::live_goal_role_revision_rows(s)}
pub(super) fn owner_role_correction_roots(s:&Interaction)->BTreeSet<String>{source_scene_owner_roles::roots(s)}
pub(super) fn retained_event_concept_roots(s:&Interaction)->BTreeSet<String>{source_unified_scene_reasoning::event_concept_roots(s)}
pub(super) fn retained_visual_experience_roots(s:&Interaction)->BTreeSet<String>{let mut r=source_native_experience_concept::roots(s);r.extend(source_native_relational_experience::retained_signed_source_roots(s));r.extend(source_unified_scene_reasoning::functional_concept_roots(s));r}
pub(super) fn surviving_visual_experience(s:&Interaction,removed:&BTreeSet<String>)->Vec<(&'static str,Value)>{let mut out=Vec::new();if let Some(v)=source_native_experience_concept::surviving(s,removed){out.push(("actualNativeVisualExperienceConceptMemory",v));}if let Some(v)=source_scene_owner_roles::surviving(s,removed){out.push(("nativeOwnerAttributedSourceRoleCorrections",v));}if let Some(v)=source_native_relational_experience::surviving_signed_source_experience(s,removed){out.push(("actualNativeRelationalExperienceMemory",v));}if let Some(v)=source_unified_scene_reasoning::surviving_functional_concepts(s,removed){out.push(v);}out}
pub(in crate::cognition::workspace) fn validate_functional_transfer(s:&Interaction,scene:&Value,row:&Value,rule:&Value,world:&str)->bool{source_unified_scene_reasoning::validate_functional_transfer(s,scene,row,rule,world)}
pub(in crate::cognition::workspace) fn validate_functional_proof(s:&Interaction,scene:&Value,proof:&Value,world:&str)->bool{source_unified_scene_reasoning::validate_functional_proof(s,scene,proof,world)}
pub(in crate::cognition::workspace) fn validate_source_role_transport(s:&Interaction,scene:&Value,path:&Value,world:&str)->bool{source_unified_scene_reasoning::validate_source_role_transport(s,scene,path,world)}
pub(in crate::cognition::workspace) fn validate_source_role_transport_proof(s:&Interaction,scene:&Value,proof:&Value,world:&str)->bool{source_unified_scene_reasoning::validate_source_role_transport_proof(s,scene,proof,world)}

pub(super) fn owner_role_concept_anchors(s:&Interaction)->Vec<Value>{source_scene_owner_roles::anchors(s)}
pub(super) fn remember(s:&mut Interaction,state:&Value){if state["candidateProjectionOnly"]==true||state["actualOriginalSourceSceneResourceProjectionIncomplete"]==true{return;}source_scene_reference_memory::remember(s,state);source_scene_semantic_memory::remember(s,state);source_unified_scene_memory::remember(s,state);source_unified_scene_reasoning::remember(s,state);source_scene_goal_attention::remember(s,state);source_unified_sequence_context::remember(s,state);source_native_multimodal_context_revision::remember(s,state);source_voice_semantic_revision::remember(s,state);source_crossmodal_relation_memory::remember(s,state);source_unified_structural_paths::remember(s,state);source_unified_scene_inference::remember(s,state);source_cross_media_structure::remember(s,state);source_cross_format_concept_learning::remember(s,state);source_native_experience_concept::remember(s,state);source_native_relational_experience::remember(s,state);source_native_concept_graph_coherence::remember(s,state);source_native_anchor_free_structural_analogy::remember(s,state);source_native_attributed_joint_learning::remember(s,state);super::source_unified_artifact_scene::remember(s,state)}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="kind",rename_all="camelCase",rename_all_fields="camelCase")]
enum Scope{Raster{pin:String,coordinates:String},Clock{clock:String,units:String},Artifact{root:String,pin:String,coordinates:String}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="authority",rename_all="camelCase",rename_all_fields="camelCase")]
enum SourceRef{OriginalFact{source_root:String,source_fact_id:String,source_fact_digest:String},SelectedArtifactSpan{source_root:String,source_artifact_sha256:String,source_byte_span_digest:String,source_byte_span:[u64;2],source_selected_scope_digest:String}}
#[derive(Clone,Debug,Serialize)]
#[serde(rename_all="camelCase")]
struct Occurrence{
 id:String,source_root:String,source_node:String,scope:Scope,
 observation_kind:String,source_facts:Vec<SourceRef>,normalized_bounds:Option<[f64;4]>,
 source_interval:Option<Interval>,source_attributes:Vec<Value>,source_cues:Vec<Cue>
}
#[derive(Clone,Debug,Serialize)]
#[serde(rename_all="camelCase")]
struct Interval{start:i64,end:i64,guard:u64}
#[derive(Clone,Debug,Serialize)]
#[serde(rename_all="camelCase")]
struct Cue{text:String,authority:String,source_facts:Vec<SourceRef>}
#[derive(Clone,Debug,Serialize)]#[serde(rename_all="camelCase")]
struct SourceNodeContext{
 id:String,source_root:String,source_node:String,observation_kind:String,
 source_facts:Vec<SourceRef>,source_attributes:Vec<Value>,source_cues:Vec<Cue>,
 related_original_projected_occurrence_ids:BTreeSet<String>,
 source_context_not_local_projected_measurement:bool,
}
#[derive(Clone,Copy,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="camelCase")]
enum Status{Measured,Attributed,Conditional,Derived}
#[derive(Clone,Copy,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="camelCase")]
enum RelationKind{LeftOf,Above,Contains,Overlaps,Disjoint,EarlierThan,SourcePart,SourceConnection,RoleRecurrence,EventParticipation,SemanticProposition,Other}
#[derive(Clone,Debug,Serialize)]
#[serde(rename_all="camelCase")]
struct Relation{id:String,from:String,to:String,relation:RelationKind,source_relation:String,status:Status,source_facts:Vec<SourceRef>,derivation:Vec<String>,source_attributes:Vec<Value>}
#[derive(Clone,Debug,Serialize)]
#[serde(rename_all="camelCase")]
struct ConceptCandidate{id:String,occurrence:String,phrase:String,authority:String,source_facts:Vec<SourceRef>,qualified_prior_reference:Option<String>,alternative_group:String}
#[derive(Clone,Debug,Serialize)]
#[serde(rename_all="camelCase")]
struct SemanticHypothesis{id:String,subjects:Vec<String>,predicate:String,negative:bool,status:Status,source_facts:Vec<SourceRef>,support_relations:Vec<String>,counter_relations:Vec<String>,#[serde(skip_serializing_if="Vec::is_empty")]conditional_reference_relations:Vec<String>,#[serde(skip_serializing_if="Vec::is_empty")]model_source_evidence_relations:Vec<String>,alternative_group:String,prior_transfer_id:Option<String>}
struct Scene{occurrences:BTreeMap<String,Occurrence>,source_contexts:Vec<SourceNodeContext>,by_node:BTreeMap<String,Vec<String>>,relations:BTreeMap<String,Relation>,concepts:Vec<ConceptCandidate>,hypotheses:Vec<SemanticHypothesis>,hierarchy:Option<source_native_hierarchical_scene_units::Hierarchy>,topology:Option<source_native_topological_roles::Topology>,order_model:Value,relation_limit:usize,concept_limit:usize,admission:Value,deferred_relation_count:usize,deferred_concept_count:usize}
struct Facts<'a>{by_id:BTreeMap<String,Vec<(String,&'a Fact)>>,digests:std::cell::RefCell<BTreeMap<(String,String),String>>,original_evidence:Option<&'a super::super::evidence::Evidence>,time:Option<i64>}
fn fingerprint(v:&impl Serialize)->String{
 // Identical serde JSON bytes and SHA-256, streamed rather than copied
 // into another multi-megabyte original-source proof buffer.
 use sha2::{Digest,Sha256};struct Sink(Sha256);impl std::io::Write for Sink{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}
 let mut sink=Sink(Sha256::new());if serde_json::to_writer(&mut sink,v).is_err(){return asterion_store::persistence::hash(&[]);}format!("{:x}",sink.0.finalize())
}
fn valid_pin(v:&str)->bool{v.len()==64&&v.bytes().all(|v|v.is_ascii_hexdigit())}
fn box4(v:&Value)->Option<[f64;4]>{let b:[f64;4]=serde_json::from_value(v.clone()).ok()?;(b.iter().all(|v|v.is_finite()&&*v>=0.&&*v<=1.)&&b[0]<b[2]&&b[1]<b[3]).then_some(b)}
fn terms0(v:&str)->BTreeSet<String>{terms(v).into_iter().filter(|x|!matches!(x.as_str(),"scene"|"current"|"actual"|"original"|"visible"|"observed"|"happening"|"describe")).collect()}
impl<'a> Facts<'a>{
 fn new(s:&'a Interaction)->Self{Self{by_id:BTreeMap::new(),digests:std::cell::RefCell::new(BTreeMap::new()),original_evidence:Some(&s.evidence),time:s.time}}
 fn from_rows(rows:impl IntoIterator<Item=(&'a str,&'a [Fact])>,time:Option<i64>)->Self{let mut by_id=BTreeMap::<String,Vec<(String,&Fact)>>::new();for(root,facts)in rows{for f in facts{if !f.atom.negative&&f.valid.contains(time)&&f.sources.len()==1&&f.sources[0]==root{by_id.entry(f.id.clone()).or_default().push((root.into(),f));}}}Self{by_id,digests:std::cell::RefCell::new(BTreeMap::new()),original_evidence:None,time}}
 fn refs(&self,ids:impl IntoIterator<Item=String>,roots:&BTreeSet<String>)->Vec<SourceRef>{let mut out=BTreeSet::new();for id in ids{if let Some(evidence)=self.original_evidence{for(root,digest)in evidence.original_visual_fact_proofs(&id,roots,self.time){out.insert(SourceRef::OriginalFact{source_root:root,source_fact_id:id.clone(),source_fact_digest:digest});}continue;}for(root,f)in self.by_id.get(&id).into_iter().flatten(){if !roots.contains(root){continue;}let k=(root.clone(),id.clone());let prior=self.digests.borrow().get(&k).cloned();let digest=if let Some(d)=prior{d}else{let d=fingerprint(*f);self.digests.borrow_mut().insert(k,d.clone());d};out.insert(SourceRef::OriginalFact{source_root:root.clone(),source_fact_id:id.clone(),source_fact_digest:digest});}}out.into_iter().collect()}
}
fn scope_of(n:&Node,m:&Value)->Option<(Scope,Option<[f64;4]>,Option<Interval>)>{
 let k=m["kind"].as_str()?;
 if k=="source-relative-image-region-box"{let p=m["actualOriginalRasterSha256"].as_str()?;if !valid_pin(p){return None;}let co=m["exactNativeOriginalSourceRasterCoordinateIdentity"].as_str().or_else(||m["sourceCoordinateSpace"].as_str())?;return Some((Scope::Raster{pin:p.into(),coordinates:co.into()},Some(box4(&m["normalizedBounds"])?),None));}
 if k=="source-presentation-time-interval-us"{let p=m["sourceTimelineReceiptSha256"].as_str()?;if !valid_pin(p){return None;}let a=m["sourceStartUs"].as_i64()?;let b=m["sourceEndUs"].as_i64()?;let guard=m["sourceTimingGuardUs"].as_u64()?;if a>=b{return None;}return Some((Scope::Clock{clock:p.into(),units:"presentation-us".into()},None,Some(Interval{start:a,end:b,guard}))); }
 if k=="source-supported-temporal-interval"{let a=m["firstOrdinal"].as_i64()?;let b=m["lastOrdinal"].as_i64()?;if a>=b{return None;}let co=m["sourceTemporalCoordinateSpace"].as_str()?;return Some((Scope::Clock{clock:format!("{}:{co}",n.source),units:"ordinal".into()},None,Some(Interval{start:a,end:b,guard:0})));}None
}
impl Scene{
 fn new(grant:&Value)->Self{let work=grant["work"].as_u64().unwrap_or(10000);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);Self{occurrences:BTreeMap::new(),source_contexts:vec![],by_node:BTreeMap::new(),relations:BTreeMap::new(),concepts:vec![],hypotheses:vec![],hierarchy:None,topology:None,order_model:Value::Null,relation_limit:usize::try_from((work/3).min(memory/3072)).unwrap_or(usize::MAX),concept_limit:usize::try_from((work/24).min(memory/2048)).unwrap_or(usize::MAX),admission:Value::Null,deferred_relation_count:0,deferred_concept_count:0}}
 fn observe(&mut self,mut o:Occurrence){if o.source_facts.is_empty(){return;}o.id=fingerprint(&(&o.source_root,&o.source_node,&o.scope,&o.source_facts,o.normalized_bounds,&o.source_interval.as_ref().map(|i|(i.start,i.end,i.guard))));
  if let Some(existing)=self.occurrences.get_mut(&o.id){for a in o.source_attributes{if !existing.source_attributes.contains(&a){existing.source_attributes.push(a);}}for cue in o.source_cues{if !existing.source_cues.iter().any(|x|x.text==cue.text&&x.authority==cue.authority&&x.source_facts==cue.source_facts){existing.source_cues.push(cue);}}return;}self.by_node.entry(o.source_node.clone()).or_default().push(o.id.clone());self.occurrences.insert(o.id.clone(),o);
 }
 fn relation(&mut self,from:&str,to:&str,kind:RelationKind,name:&str,status:Status,mut refs:Vec<SourceRef>,mut proof:Vec<String>)->Option<String>{
  if from==to||!self.occurrences.contains_key(from)||!self.occurrences.contains_key(to)||refs.is_empty(){return None;}
  refs.sort();refs.dedup();proof.sort();proof.dedup();let id=fingerprint(&(from,to,kind,name,status,&refs,&proof));if self.relations.len()>=self.relation_limit&&!self.relations.contains_key(&id){self.deferred_relation_count=self.deferred_relation_count.saturating_add(1);return None;}
  self.relations.entry(id.clone()).or_insert_with(||Relation{id:id.clone(),from:from.into(),to:to.into(),relation:kind,source_relation:name.into(),status,source_facts:refs,derivation:proof,source_attributes:vec![]});Some(id)
 }
 fn concept(&mut self,id:&str,phrase:&str,authority:&str,refs:Vec<SourceRef>,prior:Option<String>){
  if refs.is_empty()||phrase.trim().is_empty()||!self.occurrences.contains_key(id){return;}if matches!(authority,"exact-selected-serialized-source-text"|"attributed-original-document-text"|"original-document-text-geometry"|"exact-original-prose-statement-context"|"exact-original-source-property-literal-context")||authority.contains("ocr-hypothesis"){return;}if self.concepts.len()>=self.concept_limit{self.deferred_concept_count=self.deferred_concept_count.saturating_add(1);return;}
  let group=fingerprint(&(id,"source-semantic-role-alternatives"));let key=fingerprint(&(id,phrase,authority,&refs,&prior));if self.concepts.iter().any(|c|c.id==key){return;}
  self.concepts.push(ConceptCandidate{id:key,occurrence:id.into(),phrase:phrase.into(),authority:authority.into(),source_facts:refs,qualified_prior_reference:prior,alternative_group:group});
 }
}
fn geometry(a:[f64;4],b:[f64;4])->Vec<(RelationKind,bool)>{
 let mut out=Vec::new();
 if a[2]<b[0]{out.push((RelationKind::LeftOf,false));}else if b[2]<a[0]{out.push((RelationKind::LeftOf,true));}
 if a[3]<b[1]{out.push((RelationKind::Above,false));}else if b[3]<a[1]{out.push((RelationKind::Above,true));}
 let inside=|x:[f64;4],y:[f64;4]|x[0]<=y[0]&&x[1]<=y[1]&&x[2]>=y[2]&&x[3]>=y[3]&&x!=y;
 if inside(a,b){out.push((RelationKind::Contains,false));}else if inside(b,a){out.push((RelationKind::Contains,true));}
 if a[2].min(b[2])>a[0].max(b[0])&&a[3].min(b[3])>a[1].max(b[1]){out.push((RelationKind::Overlaps,false));}else{out.push((RelationKind::Disjoint,false));}out
}
fn named(k:RelationKind)->&'static str{match k{RelationKind::LeftOf=>"projected left of",RelationKind::Above=>"projected above",RelationKind::Contains=>"projected containment",RelationKind::Overlaps=>"projected overlap",RelationKind::Disjoint=>"projected disjoint",RelationKind::EarlierThan=>"strictly earlier in source clock",RelationKind::SourcePart=>"source part",RelationKind::SourceConnection=>"source connection",RelationKind::RoleRecurrence=>"conditional role recurrence",RelationKind::EventParticipation=>"conditional event role",RelationKind::SemanticProposition=>"source semantic proposition",RelationKind::Other=>"other source relation"}}
fn link_kind(v:&str)->RelationKind{if matches!(v,"conditional_direct_original_structure_persistence_without_unique_correspondence"|"conditional_same_visible_source_membership_recurrence"){RelationKind::Other}else if v.contains("native-compositional-role-relation")||v=="source-conditional-native-semantic-part"{RelationKind::SemanticProposition}else if v.contains("part")||v.contains("subregion")||v.contains("contain"){RelationKind::SourcePart}else if v.contains("recurr")||v.contains("continuity")||v.contains("correspond"){RelationKind::RoleRecurrence}else if v.contains("event_role")||v.contains("participant"){RelationKind::EventParticipation}else if v.contains("connect"){RelationKind::SourceConnection}else{RelationKind::Other}}
fn recording_projection_geometry(o:&Occurrence)->Option<&Value>{
 o.source_attributes.iter().filter_map(|a|a.get("actualOriginalGraphProjectionGeometry")).find(|g|g.get("actualConditionalNativeOriginalRoleSampleProjection").is_some())
}
fn original_recording_frame(o:&Occurrence)->Option<super::source_native_recording_frame_projection::FrameProjection<'_>>{
 let g=recording_projection_geometry(o)?;let f=super::source_native_recording_frame_projection::frame(g,&o.source_root,&o.source_node)?;
 if !matches!(&o.scope,Scope::Raster{pin,coordinates}if pin==f.pin&&coordinates==g["sourceCoordinateSpace"].as_str().unwrap_or(""))||!o.source_facts.iter().any(|r|matches!(r,SourceRef::OriginalFact{source_root,source_fact_id,..}if source_root==&o.source_root&&source_fact_id==f.fact)){return None;}Some(f)
}
/// Original native source role recurrence, not a physical identity. Only
/// independently supported adjacent entries in the actual original sample
/// catalogue connect. Resource omissions, lost roles and unresolved
/// assignment gaps cannot be interpolated into a trajectory.
fn original_recording_recurrence(scene:&mut Scene,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let mut work=grant["work"].as_u64().unwrap_or(10000)/9;let mut pending=0usize;let mut admitted=0usize;let mut groups=BTreeMap::<String,BTreeMap<u64,Vec<String>>>::new();
 for o in scene.occurrences.values(){stop(c)?;if let Some(f)=original_recording_frame(o).filter(|f|f.tracked){groups.entry(o.source_node.clone()).or_default().entry(f.index).or_default().push(o.id.clone());}}
 for slots in groups.into_values(){let ordered=slots.into_iter().collect::<Vec<_>>();
 // Direct original high-resolution source reinspection can reconnect
 // a guarded projected role across an actual unlocalized source gap.
 // Its separately measured structure witness remains distinct from the
 // bounded tracker; neither an equal role ID nor a gap alone qualifies.
 let highres=ordered.first().and_then(|(_,ids)|ids.first()).and_then(|id|scene.occurrences.get(id)).is_some_and(|o|o.source_root.starts_with("reviewed-highres-projected-video:"));
 if highres{let mut by_ordinal=BTreeMap::<u64,Vec<String>>::new();for(_,ids)in &ordered{for id in ids{if let Some(f)=original_recording_frame(&scene.occurrences[id]){by_ordinal.entry(f.ordinal).or_default().push(id.clone());}}}
  let mut accepted=vec![];for (aord,ids)in &by_ordinal{stop(c)?;if ids.len()!=1{continue;}let a=&ids[0];let x=&scene.occurrences[a];let Some(g)=recording_projection_geometry(x)else{continue;};let Some(rows)=g["actualConditionalNativeOriginalRoleSampleProjection"]["actualQualifiedDirectOriginalHighResolutionRoleStructureRecurrences"].as_array()else{continue;};
   for w in rows.iter().filter(|w|w["actualEarlierAndLaterOriginalSourceOrdinals"][0]==*aord){let Some(bord)=w["actualEarlierAndLaterOriginalSourceOrdinals"][1].as_u64()else{continue;};let Some(bs)=by_ordinal.get(&bord).filter(|ids|ids.len()==1)else{continue;};if work==0{pending+=1;break;}work-=1;let b=&bs[0];let y=&scene.occurrences[b];let Some(h)=recording_projection_geometry(y)else{continue;};let Some(row)=super::source_native_highres_recording_projection::direct_recurrence(g,h,&x.source_root,&x.source_node)else{continue;};if row!=*w{continue;}let refs=x.source_facts.iter().chain(&y.source_facts).cloned().collect::<Vec<_>>();accepted.push((a.clone(),b.clone(),refs,row));}
  }
  for(a,b,refs,row)in accepted{if let Some(id)=scene.relation(&a,&b,RelationKind::RoleRecurrence,"source-conditional-native-direct-highres-structure-role-reobservation",Status::Conditional,refs,vec![]){if let Some(r)=scene.relations.get_mut(&id){if !r.source_attributes.contains(&row){r.source_attributes.push(row);}admitted+=1;}}else{pending+=1;}}
 }
 for pair in ordered.windows(2){stop(c)?;if pair[0].0.checked_add(1)!=Some(pair[1].0)||pair[0].1.len()!=1||pair[1].1.len()!=1{continue;}if work==0||scene.relations.len()>=scene.relation_limit{pending+=1;continue;}work-=1;
  let a=&pair[0].1[0];let b=&pair[1].1[0];let x=&scene.occurrences[a];let y=&scene.occurrences[b];if x.source_root!=y.source_root||x.scope==y.scope||x.source_node!=y.source_node{continue;}
  let(Some(g),Some(h))=(recording_projection_geometry(x),recording_projection_geometry(y))else{continue};let Some(w)=super::source_native_recording_frame_projection::adjacent(g,h,&x.source_root,&x.source_node)else{continue;};let refs=x.source_facts.iter().chain(&y.source_facts).cloned().collect::<Vec<_>>();
  if let Some(id)=scene.relation(a,b,RelationKind::RoleRecurrence,"source-conditional-native-adjacent-original-track-role-recurrence",Status::Conditional,refs,vec![]){if let Some(r)=scene.relations.get_mut(&id){if !r.source_attributes.contains(&w){r.source_attributes.push(w);}admitted+=1;}}
 }}
 scene.admission["actualOriginalNativeSampleRoleRecurrenceAdmission"]=json!({"actualAdmittedConditionalAdjacentSourceRoleRecurrences":admitted,"actualResourceDeferredOriginalRoleSampleRecurrences":pending,"actualUnobservedOrContestedSampleNeverInterpolated":true});Ok(())
}
fn observed_relation_meaning(scene:&Scene,r:&Relation)->Option<super::source_observation_relation_semantics::Meaning>{
 if r.status!=Status::Conditional||r.source_facts.is_empty(){return None;}
 let (a,b)=(scene.occurrences.get(&r.from)?,scene.occurrences.get(&r.to)?);
 if a.source_facts.is_empty()||b.source_facts.is_empty(){return None;}
 if a.source_root!=b.source_root{let m=super::super::source_preview_region_delta::qualified_transition(&r.source_relation,&r.source_attributes,&a.source_attributes,&b.source_attributes,&a.source_root,&b.source_root)?;return (a.scope!=b.scope&&m.cross_scope).then_some(m);}
 let meaning=super::source_observation_relation_semantics::qualify(&r.source_relation,&r.source_attributes,&a.source_attributes,&b.source_attributes,&a.source_node,&b.source_node).or_else(||super::source_observation_relation_semantics::qualify_recording(&r.source_relation,&r.source_attributes,recording_projection_geometry(a)?,recording_projection_geometry(b)?,&a.source_root,&a.source_node,&b.source_node))?;
 if (a.scope!=b.scope)!=meaning.cross_scope{return None;}Some(meaning)
}
fn original_graph_attribute(m:&Value,localized:bool)->Value{
 // Direct-pixel projection already has a verified original observer
 // attribute envelope. Preserve its actual body rather than wrapping it in
 // a second opaque object that downstream source proof readers cannot see.
 let mut value=if m["actualOriginalObserverAttributes"].is_object(){m["actualOriginalObserverAttributes"].clone()}else{m.clone()};
 if let Some(fields)=value.as_object_mut(){fields.insert("actualCanonicalOriginalGraphMeasurementKind".into(),m["kind"].clone());fields.insert("actualCanonicalOriginalGraphMeasurementFactId".into(),m["sourceWitnessFactId"].clone());fields.insert("actualCanonicalOriginalGraphMeasurementDigest".into(),json!(fingerprint(m)));fields.insert("actualOriginalGraphMeasurementLocalizedToExactProjection".into(),json!(localized));}
 value
}
fn admit_graph_nodes(scene:&mut Scene,g:&Graph,facts:&Facts,objective:&str,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let(projections,contexts,node_admission)=source_scene_admission::nodes(g,facts,objective,grant,c)?;scene.admission=node_admission;
 for p in projections{stop(c)?;let n=p.node;let m=p.geometry;let roots=BTreeSet::from([n.source.clone()]);let Some((scope,b,interval))=scope_of(n,m)else{continue;};let Some(f)=m["sourceWitnessFactId"].as_str()else{continue;};let refs=facts.refs([f.into()],&roots);if refs.is_empty(){continue;}
  let mut cues=Vec::new();if let Some(name)=super::source_native_recording_frame_projection::leading_sample_name(m,&n.source,&n.id){cues.push(Cue{text:name.into(),authority:"native-source-conditional-class-hypothesis".into(),source_facts:refs.clone()});}for l in p.labels{let r=facts.refs([l.witness.clone()],&roots);if !r.is_empty(){cues.push(Cue{text:l.value.clone(),authority:l.kind.clone(),source_facts:r});}}
  let mut attrs=vec![json!({"actualOriginalGraphProjectionGeometry":m,"actualOriginalGraphProjectionGeometryDigest":fingerprint(m),"actualOriginalSourceProjectionCoordinateNamespace":m["sourceCoordinateSpace"],"actualOriginalGraphProjectionNotPhysicalExtentOrIdentity":true})];
  for body in p.measurements{if body["sourceWitnessFactId"]!=f{continue;}attrs.push(original_graph_attribute(body,true));}
  scene.observe(Occurrence{id:String::new(),source_root:n.source.clone(),source_node:n.id.clone(),scope,observation_kind:n.kind.clone(),source_facts:refs,normalized_bounds:b,source_interval:interval,source_attributes:attrs,source_cues:cues});
 }
 for p in contexts{stop(c)?;let n=p.node;let roots=BTreeSet::from([n.source.clone()]);let mut refs=Vec::new();let mut attrs=Vec::new();let mut cues=Vec::new();
  for l in p.labels{let r=facts.refs([l.witness.clone()],&roots);if !r.is_empty(){refs.extend(r.clone());cues.push(Cue{text:l.value.clone(),authority:l.kind.clone(),source_facts:r});}}
  for body in p.measurements{let Some(f)=body["sourceWitnessFactId"].as_str()else{continue;};let r=facts.refs([f.into()],&roots);if !r.is_empty(){refs.extend(r);attrs.push(original_graph_attribute(body,false));}}
  refs.sort();refs.dedup();if refs.is_empty(){continue;}let id=fingerprint(&(&n.source,&n.id,&refs));
  let projected=scene.by_node.get(&n.id).into_iter().flatten().filter(|id|scene.occurrences.get(*id).is_some_and(|o|o.source_root==n.source)).cloned().collect();
  scene.source_contexts.push(SourceNodeContext{id,source_root:n.source.clone(),source_node:n.id.clone(),observation_kind:n.kind.clone(),source_facts:refs,source_attributes:attrs,source_cues:cues,related_original_projected_occurrence_ids:projected,source_context_not_local_projected_measurement:true});
 }
 Ok(())
}
fn admit_graph_links(scene:&mut Scene,g:&Graph,facts:&Facts,grant:&Value,c:&AtomicBool)->Result<(),String>{
 // Source node links retain their original witness identity. Scope-local
 // projection and unlocalized source-node association are distinct. An
 // actual track linked at source-node level must not create every possible
 // pair of projected regions across its different frames.
 let mut work=grant["work"].as_u64().unwrap_or(10000)/6;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/30;
 let mut unresolved=Vec::new();let mut unresolved_bytes=0u64;let mut deferred=0usize;let mut admitted=0usize;
 for l in &g.links{stop(c)?;let kind=link_kind(&l.relation);let as_=scene.by_node.get(&l.from).cloned().unwrap_or_default();let bs=scene.by_node.get(&l.to).cloned().unwrap_or_default();
  let(Some(na),Some(nb))=(g.nodes.get(&l.from),g.nodes.get(&l.to))else{continue;};let roots=BTreeSet::from([na.source.clone(),nb.source.clone()]);let refs=facts.refs(l.witnesses.clone(),&roots);if refs.is_empty(){continue;}
  // An independently reobserved invariant role is a conditional
  // cross-window association even when intervening track samples are
  // absent. Only the exact different held sample pair enters the role
  // world; the earlier fit comparison remains supporting evidence,
  // not a second recurrence vote or an interpolated trajectory.
  if l.relation=="invariant_source_epoch_role_reobservation_not_physical_identity"&&l.kind=="source-epoch-independent-invariant-reobservation"&&na.source==nb.source{
   let mut second_samples=BTreeMap::<(u64,String),Vec<String>>::new();for id in &bs{if let Some(f)=original_recording_frame(&scene.occurrences[id]).filter(|x|x.tracked){second_samples.entry((f.ordinal,f.pin.into())).or_default().push(id.clone());}}
   let mut matched=0usize;let mut incomplete=false;let mut accepted=Vec::<(String,String,Vec<SourceRef>,Value)>::new();
   for a in &as_{stop(c)?;let x=&scene.occurrences[a];let Some(ga)=recording_projection_geometry(x)else{continue;};let Some(rows)=ga["actualConditionalNativeOriginalRoleSampleProjection"]["actualQualifiedInvariantOriginalEpochRoleRecurrences"].as_array()else{continue;};
    for w in rows.iter().filter(|w|w["actualCurrentComparisonKind"]=="different-independent-held-source-pair"&&w["actualEarlierAndLaterOriginalEpochRoleNodes"]==json!([l.from,l.to])){
     let(Some(ord),Some(pin))=(w["actualEarlierAndLaterOriginalSourceOrdinals"][1].as_u64(),w["actualEarlierAndLaterOriginalRasterPins"][1].as_str())else{continue;};let Some(candidates)=second_samples.get(&(ord,pin.into()))else{continue;};if work<candidates.len()as u64{deferred+=1;incomplete=true;break;}work-=candidates.len()as u64;
     let matches=candidates.iter().filter_map(|b|{let gb=recording_projection_geometry(&scene.occurrences[b])?;let r=super::source_native_recording_frame_projection::invariant_epoch(ga,gb,&na.source,&l.from,&l.to)?;(r==*w).then_some((b.clone(),r))}).collect::<Vec<_>>();if matches.len()!=1{if matches.len()>1{incomplete=true;}continue;}
     let (b,r)=matches.into_iter().next().unwrap();let mut source=refs.clone();source.extend(x.source_facts.clone());source.extend(scene.occurrences[&b].source_facts.clone());let input=(a.clone(),b,source,r); 
     accepted.push(input);break;
    }
   }
   for (a,b,source,receipt) in accepted{
    if let Some(id)=scene.relation(&a,&b,RelationKind::RoleRecurrence,"source-conditional-native-held-invariant-cross-epoch-role-recurrence",Status::Conditional,source,vec![]){if let Some(relation)=scene.relations.get_mut(&id){if !relation.source_attributes.contains(&receipt){relation.source_attributes.push(receipt);}admitted+=1;matched+=1;}}else{deferred+=1;incomplete=true;}
   }
   if matched==0||incomplete{let row=json!({"actualOriginalSourceNodeLinkEndpoints":[l.from,l.to],"actualOriginalGraphLinkKind":l.kind,"actualOriginalGraphLinkRelation":l.relation,"actualOriginalSourceFactReferences":refs,"actualOriginalSourceNodeLinkDigest":fingerprint(l),"actualOriginalFirstProjectedEndpointAlternatives":as_,"actualOriginalSecondProjectedEndpointAlternatives":bs,"actualAdmittedIndependentlyHeldOriginalInvariantRoleRecurrences":matched,"actualOriginalInvariantRoleLocalizationResourceOrBindingIncomplete":incomplete,"actualUnobservedRoleVisibilityNotPhysicalAbsenceOrOcclusion":true});let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if unresolved_bytes.saturating_add(cost)<=memory{unresolved_bytes+=cost;unresolved.push(row);}else{deferred+=1;}}
   continue;
  }
  // A validated native epoch edge is about original sampled roles, not
  // a generic cross-product of source-node projections. Recover only exact
  // shared withheld original samples from both admitted geometry markers.
  if l.relation=="overlapping_source_view_correspondence_not_physical_identity"&&l.kind=="source-epoch-conditional-correspondence"&&na.source==nb.source{
   let mut second_samples=BTreeMap::<(u64,String),Vec<String>>::new();for id in &bs{if let Some(f)=original_recording_frame(&scene.occurrences[id]).filter(|x|x.tracked){second_samples.entry((f.ordinal,f.pin.into())).or_default().push(id.clone());}}
   let mut matched=0usize;let mut incomplete=false;
   for a in &as_{stop(c)?;let x=&scene.occurrences[a];let Some(f)=original_recording_frame(x).filter(|x|x.tracked)else{continue;};let Some(candidates)=second_samples.get(&(f.ordinal,f.pin.into()))else{continue;};
    if work<candidates.len()as u64{deferred+=1;incomplete=true;break;}work-=candidates.len()as u64;
    let Some(ga)=recording_projection_geometry(x)else{continue;};let mut proved=Vec::new();for b in candidates{let y=&scene.occurrences[b];if let Some(w)=recording_projection_geometry(y).and_then(|gb|super::source_native_recording_frame_projection::shared_epoch(ga,gb,&na.source,&l.from,&l.to)){proved.push((b.clone(),w));}}
    if proved.len()!=1{if proved.len()>1{incomplete=true;}continue;}let (b,w)=proved.pop().unwrap();let key=scene.occurrences[&b].source_facts.clone();let mut source=refs.clone();source.extend(x.source_facts.clone());source.extend(key);
    if let Some(id)=scene.relation(a,&b,RelationKind::RoleRecurrence,"source-conditional-native-held-shared-sample-role-correspondence",Status::Conditional,source,vec![]){if let Some(r)=scene.relations.get_mut(&id){if !r.source_attributes.contains(&w){r.source_attributes.push(w);}admitted+=1;matched+=1;}}else{deferred+=1;incomplete=true;}
   }
   if matched==0||incomplete{let row=json!({"actualOriginalSourceNodeLinkEndpoints":[l.from,l.to],"actualOriginalGraphLinkKind":l.kind,"actualOriginalGraphLinkRelation":l.relation,"actualOriginalSourceFactReferences":refs,"actualOriginalSourceNodeLinkDigest":fingerprint(l),"actualOriginalFirstProjectedEndpointAlternatives":as_,"actualOriginalSecondProjectedEndpointAlternatives":bs,"actualAdmittedIndependentlyHeldOriginalSharedSampleCount":matched,"actualOriginalSampleCorrespondenceResourceOrBindingIncomplete":incomplete,"actualOriginalSourceNodeAssociationNotProjectedRelationshipOrPhysicalIdentity":true});let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if unresolved_bytes.saturating_add(cost)<=memory{unresolved_bytes+=cost;unresolved.push(row);}else{deferred+=1;}}
   continue;
  }
  let mut first=BTreeMap::<Scope,Vec<String>>::new();let mut second=BTreeMap::<Scope,Vec<String>>::new();
  for id in &as_{let o=&scene.occurrences[id];first.entry(o.scope.clone()).or_default().push(id.clone());}for id in &bs{let o=&scene.occurrences[id];second.entry(o.scope.clone()).or_default().push(id.clone());}
  let source_supported=|id:&str|scene.occurrences[id].source_facts.iter().any(|r|refs.contains(r));
  let mut pairs=Vec::<(String,String)>::new();let mut alternatives=BTreeMap::<Scope,(Vec<String>,Vec<String>)>::new();
  for(scope,a)in &first{let Some(b)=second.get(scope)else{continue;};
   // When multiple projections represent a node in one coordinate domain,
   // actual original link fact identity may uniquely bind the pair.
   let x=a.iter().filter(|id|source_supported(id)).cloned().collect::<Vec<_>>();let y=b.iter().filter(|id|source_supported(id)).cloned().collect::<Vec<_>>();
   let unsupported_multi=(first.len()>1||second.len()>1)&&(x.is_empty()||y.is_empty());
   let x=if x.is_empty(){a.clone()}else{x};let y=if y.is_empty(){b.clone()}else{y};
   if !unsupported_multi&&x.len()==1&&y.len()==1{pairs.push((x[0].clone(),y[0].clone()));}else{alternatives.insert(scope.clone(),(x,y));}
  }
  // An original cross-scope association may bind distinct samples, but
  // only when the original link evidence selects a unique endpoint in
  // each source node. Otherwise leave its temporal/role localization open.
  if pairs.is_empty()&&alternatives.is_empty()&&(matches!(kind,RelationKind::RoleRecurrence|RelationKind::EventParticipation)||super::source_observation_relation_semantics::cross_scope_relation(&l.relation,&l.kind)){
   let a=as_.iter().filter(|id|source_supported(id)).collect::<Vec<_>>();let b=bs.iter().filter(|id|source_supported(id)).collect::<Vec<_>>();
   if a.len()==1&&b.len()==1{pairs.push((a[0].clone(),b[0].clone()));}
  }
  let mut not_admitted=false;for (a,b) in &pairs{if work==0||scene.relations.len()>=scene.relation_limit{deferred+=1;not_admitted=true;continue;}work-=1;
   let mut source=refs.clone();source.extend(scene.occurrences[a].source_facts.clone());source.extend(scene.occurrences[b].source_facts.clone());
   if let Some(id)=scene.relation(a,b,kind,&l.relation,Status::Conditional,source,vec![]){if let Some(r)=scene.relations.get_mut(&id){let w=json!({"actualOriginalGraphLinkKind":l.kind,"actualOriginalSourceNodeEndpoints":[l.from,l.to],"actualOriginalGraphLinkFactIds":l.witnesses,"actualOriginalNativeSourceGraphLinkDigest":fingerprint(l),"actualSourceNodeLinkNotPhysicalRelation":true});if !r.source_attributes.contains(&w){r.source_attributes.push(w);}admitted+=1;}}
  }
  if not_admitted||pairs.is_empty()||!alternatives.is_empty()||as_.is_empty()||bs.is_empty(){
   let row=json!({"actualOriginalSourceNodeLinkEndpoints":[l.from,l.to],"actualOriginalGraphLinkKind":l.kind,"actualOriginalGraphLinkRelation":l.relation,"actualOriginalSourceFactReferences":refs,"actualOriginalSourceNodeLinkDigest":fingerprint(l),"actualOriginalFirstProjectedEndpointAlternatives":as_,"actualOriginalSecondProjectedEndpointAlternatives":bs,"actualUnresolvedSameScopeSourceEndpointAlternatives":alternatives.into_iter().map(|(scope,(a,b))|json!({"actualSourceScope":scope,"actualFirstProjectedAlternatives":a,"actualSecondProjectedAlternatives":b})).collect::<Vec<_>>(),"actualOriginalSourceNodeAssociationNotProjectedRelationshipOrPhysicalIdentity":true});
   let charge=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if unresolved_bytes.saturating_add(charge)<=memory{unresolved_bytes+=charge;unresolved.push(row);}else{deferred+=1;}
  }
 }
 scene.admission["actualOriginalScopedGraphLinkAdmission"]=json!({"actualAdmittedProjectedGraphLinkCount":admitted,"actualOriginalUnlocalizedOrAmbiguousGraphNodeLinks":unresolved,"actualResourceDeferredOriginalGraphLinks":deferred,"actualOriginalGraphLinkAdmissionWorkRemaining":work,"unadmittedOriginalSourceAssociationNotNegativeEvidence":true});Ok(())
}
fn admitted_scene(s:&Interaction,g:&Graph,goal:&Value,objective:&str,grant:&Value,c:&AtomicBool)->Result<(Scene,source_unified_scene_memory::WorkingRevision,Value,Value),String>{
 let mut scene=Scene::new(grant);let mut revision=source_unified_scene_memory::WorkingRevision::from_interaction(s,grant);let facts=Facts::new(s);
 admit_graph_nodes(&mut scene,g,&facts,objective,grant,c)?;
 let documents=s.evidence.verified_artifact_document_refs()?;
 // A preview-only graph does not imply that an independently selected
 // original document cannot be part of the current multimodal objective.
 if !documents.is_empty()||g.source_roots.is_empty()||g.source_roots.iter().any(|r|!r.starts_with("reviewed-preview:")){let adapter=super::source_unified_artifact_scene::observe(s,objective,grant,c)?;scene.admission["actualAdaptiveOriginalArtifactProjection"]=adapter["actualAdaptiveOriginalArtifactProjection"].clone();admit_artifacts(&mut scene,&documents,&facts,&adapter,c)?;}
 let multimodal=source_unified_multimodal::admit(&mut scene,s,goal,grant,c)?;let auditory=source_unified_auditory::admit(&mut scene,s,c)?;
 for context in &mut scene.source_contexts{context.related_original_projected_occurrence_ids.extend(scene.by_node.get(&context.source_node).into_iter().flatten().filter(|id|scene.occurrences.get(*id).is_some_and(|o|o.source_root==context.source_root)).cloned());}
 admit_graph_links(&mut scene,g,&facts,grant,c)?;original_recording_recurrence(&mut scene,grant,c)?;
 let pair_admission=source_scene_admission::pairs(&mut scene,&mut revision,objective,grant,c)?;scene.admission["actualScopeLocalPairAdmission"]=pair_admission;
 let occurrences=scene.occurrences.values().cloned().collect::<Vec<_>>();for o in &occurrences{for cue in o.source_cues.iter().filter(|v|source_role_identity::cue_can_create_class_role(o,v)){scene.concept(&o.id,&cue.text,&cue.authority,cue.source_facts.clone(),None);}}
 // Revalidated source-disjoint transfer is kept as a hypothesis with exact
 // source occurrence references, never as an observed semantic name.
 for r in goal["actualOpenPerceptualConceptContext"]["conditionalFrozenOpenConceptNewSourceTransfer"].as_array().into_iter().flatten(){if r["priorOriginalSourceEvidenceRevalidated"]!=true{continue;}let(Some(name),Some(prior),Some(pin),Some(scope))=(r["conditionalPriorOriginalSourceConceptPhrase"].as_str(),r["actualPriorQualifiedSourceConceptId"].as_str(),r["actualCurrentOriginalSourceRasterSha256"].as_str(),r["actualCurrentCoordinateScope"].as_str())else{continue;};
  for a in r["actualCurrentConditionalConceptRegionAlternatives"].as_array().into_iter().flatten().take(4){let Some(node)=a["actualCurrentSourceRegionWitness"]["actualSourceNode"].as_str()else{continue;};for id in scene.by_node.get(node).cloned().unwrap_or_default(){let o=&scene.occurrences[&id];if !matches!(&o.scope,Scope::Raster{pin:p,coordinates:k} if p==pin&&k==scope){continue;}scene.concept(&id,name,"prior-source-disjoint-qualified-structural-association",o.source_facts.clone(),Some(prior.into()));}}
 }
 Ok((scene,revision,multimodal,auditory))
}
fn same_raster(o:&Occurrence,pin:&str,scope:&str)->bool{matches!(&o.scope,Scope::Raster{pin:p,coordinates:k} if p==pin&&k==scope)}
fn original_source_statement_group(st:&Value,pin:&str,scope:&str,pred:&str)->String{
 let digest=fingerprint(&(pin,scope,pred,&st["actualExactOriginalSourceStatementAcquisitionPin"],&st["actualOriginalSourceStatement"],&st["nativeSourceSubject"],&st["nativeSourceObject"]));
 if st["actualBinarySourceLocalizationOfOriginalEventFrameOnly"]==true{
  format!("native-source-event-localization-{}:{digest}",if st["actualOriginalTextIsRecognitionCandidate"]==true{"candidate"}else{"anchor"})
 }else{format!("native-original-source-statement:{digest}")}
}
fn semantic_constraints(scene:&mut Scene,s:&Interaction,goal:&Value,c:&AtomicBool)->Result<(),String>{
 let facts=Facts::new(s);let context=&goal["actualPerceptualNativeSemanticPropositionContext"];
 let mut proposals=Vec::new();
 for r in context["actualConditionalNativeSourcePropositionRoleBindings"].as_array().into_iter().flatten(){let p=&r["actualConditionallyBoundSourceParticipantRoleRelationWitness"];let st=&r["actualOriginalSourceNativeStatement"];
  let(Some(a),Some(b),Some(pin),Some(scope),Some(pred),Some(root),Some(fact))=(p["actualFirstSourceRoleNode"].as_str(),p["actualSecondSourceRoleNode"].as_str(),p["actualSharedOriginalRasterSha256"].as_str(),p["actualSharedSourceCoordinateScope"].as_str(),st["nativeSourcePredicate"].as_str(),st["actualOriginalSourceRoot"].as_str(),st["actualOriginalSourceWitnessFactId"].as_str())else{continue;};
  let refs=facts.refs([fact.into()],&BTreeSet::from([root.into()]));if refs.is_empty(){continue;}
  let group=original_source_statement_group(st,pin,scope,pred);
  proposals.push((a,b,pin,scope,pred,st["nativeSourceNegativePolarity"]==true,refs,None,if st["actualOriginalTextIsRecognitionCandidate"]==true||st["actualBinarySourceLocalizationOfOriginalEventFrameOnly"]==true{Status::Conditional}else{Status::Attributed},Some(group)));
 }
 for r in context["conditionalPreviouslyQualifiedNativeSourceRelationTransfer"].as_array().into_iter().flatten(){if r["actualPriorSourceReferencesRevalidated"]!=true{continue;}let(Some(pin),Some(scope),Some(pred),Some(id))=(r["actualCurrentOriginalSourceRasterSha256"].as_str(),r["actualCurrentSourceCoordinateScope"].as_str(),r["nativeSourcePredicate"].as_str(),r["actualPriorQualifiedSourceRelationHypothesisId"].as_str())else{continue;};
  for a in r["conditionalNativeSourcePropositionRoleBindings"].as_array().into_iter().flatten().take(6){let(Some(x),Some(y))=(a["conditionalSubjectSourceRoleNode"].as_str(),a["conditionalObjectSourceRoleNode"].as_str())else{continue;};proposals.push((x,y,pin,scope,pred,false,vec![],Some(id.to_owned()),Status::Conditional,None));}
 }
 for (a,b,pin,scope,pred,negative,mut refs,prior,status,source_group)in proposals{stop(c)?;let ids=scene.by_node.get(a).cloned().unwrap_or_default();let js=scene.by_node.get(b).cloned().unwrap_or_default();
  for i in ids.iter().take(4){for j in js.iter().take(4){let x=&scene.occurrences[i];let y=&scene.occurrences[j];if !same_raster(x,pin,scope)||!same_raster(y,pin,scope)||i==j{continue;}let mut rr=refs.clone();rr.extend(x.source_facts.clone());rr.extend(y.source_facts.clone());rr.sort();rr.dedup();
   // Only exact semantic spatial predicates can be checked against a
   // source-plane relation; arbitrary action predicates remain hypotheses.
   let p=pred.replace('_'," ").replace('-'," ");let (expected,reverse)=match p.as_str(){"left of"|"left"=>(Some(RelationKind::LeftOf),false),"right of"|"right"=>(Some(RelationKind::LeftOf),true),"above"=>(Some(RelationKind::Above),false),"below"=>(Some(RelationKind::Above),true),"contains"|"contain"=>(Some(RelationKind::Contains),false),"inside"|"within"=>(Some(RelationKind::Contains),true),"overlaps"|"overlap"=>(Some(RelationKind::Overlaps),false),"disjoint"=>(Some(RelationKind::Disjoint),false),_=>(None,false)};
   let (u,v)=if reverse{(j,i)}else{(i,j)};let mut support=Vec::new();let mut counter=Vec::new();
   for rel in scene.relations.values().filter(|z|z.status==Status::Measured&&((z.from==*u&&z.to==*v)||(z.from==*v&&z.to==*u))){let Some(k)=expected else{continue;};let match_direction=rel.from==*u&&rel.to==*v||matches!(k,RelationKind::Overlaps|RelationKind::Disjoint);let agrees=rel.relation==k&&match_direction;let contradicts=(rel.relation==k&&!match_direction)||(k==RelationKind::Overlaps&&rel.relation==RelationKind::Disjoint)||(k==RelationKind::Disjoint&&rel.relation==RelationKind::Overlaps);
    if (agrees&&!negative)||(contradicts&&negative){support.push(rel.id.clone());}else if (contradicts&&!negative)||(agrees&&negative){counter.push(rel.id.clone());}
   }
   let group=source_group.clone().unwrap_or_else(||fingerprint(&(pin,scope,pred,&prior)));let id=fingerprint(&(i,j,pred,negative,&rr,&prior,&group));scene.hypotheses.push(SemanticHypothesis{id,subjects:vec![i.clone(),j.clone()],predicate:pred.into(),negative,status,source_facts:rr,support_relations:support,counter_relations:counter,conditional_reference_relations:vec![],model_source_evidence_relations:vec![],alternative_group:group,prior_transfer_id:prior.clone()});
  }}
  refs.clear();
 }
 Ok(())
}
fn closure(scene:&mut Scene,grant:&Value,c:&AtomicBool)->Result<(),String>{
 // Source-coordinate two-edge projection with exact original witnesses.
 // General longer closure remains in shared native ReasonState. Use indexed
 // relation presence and an adaptive resource slice instead of fixed edges.
 let direct=scene.relations.values().filter(|r|r.status==Status::Measured&&matches!(r.relation,RelationKind::LeftOf|RelationKind::Above|RelationKind::Contains|RelationKind::EarlierThan)).cloned().collect::<Vec<_>>();
 let mut outgoing=BTreeMap::<(String,RelationKind),Vec<&Relation>>::new();for r in &direct{outgoing.entry((r.from.clone(),r.relation)).or_default().push(r);}
 let mut present=scene.relations.values().map(|r|(r.from.clone(),r.to.clone(),r.relation)).collect::<BTreeSet<_>>();let mut remaining=grant["work"].as_u64().unwrap_or(10000)/9;let mut pending=0usize;
 for a in &direct{stop(c)?;let Some(edges)=outgoing.get(&(a.to.clone(),a.relation))else{continue;};if remaining==0||scene.relations.len()>=scene.relation_limit{pending=pending.saturating_add(edges.len());continue;}
  for b in edges{if remaining==0||scene.relations.len()>=scene.relation_limit{pending=pending.saturating_add(1);continue;}remaining-=1;if a.from==b.to||scene.occurrences[&a.from].scope!=scene.occurrences[&b.to].scope{continue;}let k=(a.from.clone(),b.to.clone(),a.relation);if present.contains(&k){continue;}let mut refs=a.source_facts.clone();refs.extend(b.source_facts.clone());if scene.relation(&a.from,&b.to,a.relation,named(a.relation),Status::Derived,refs,vec![a.id.clone(),b.id.clone()]).is_some(){present.insert(k);}
 }}
 scene.admission["actualResourceDeferredTwoEdgeSourceClosureComparisons"]=json!(pending);Ok(())
}

fn descriptions(scene:&Scene,objective:&str)->Value{
 let q=terms0(objective);
 let mut candidates=scene.concepts.iter().map(|x|{let matched=terms0(&x.phrase).intersection(&q).count();(matched,x)}).collect::<Vec<_>>();
 candidates.sort_by_key(|(hit,x)|std::cmp::Reverse((*hit,x.qualified_prior_reference.is_some())));
 let mut selected=BTreeSet::<String>::new();for(hit,x)in candidates.iter().take(20){if *hit>0{selected.insert(x.occurrence.clone());}}
 let audio_requested=token(objective).iter().any(|w|matches!(w.as_str(),"audio"|"sound"|"sounds"|"hear"|"heard"|"recording"|"speech"|"happening"|"meaning"|"describe"));let mut temporal=scene.occurrences.values().filter(|o|audio_requested&&o.observation_kind.contains("audio-")||o.observation_kind.contains("audio-envelope")||o.observation_kind.contains("preview-endpoint")||o.observation_kind.contains("pcm-host-clock")).map(|o|(o.source_cues.iter().flat_map(|x|terms0(&x.text)).filter(|x|q.contains(x)).count(),o.source_interval.as_ref().map(|i|i.end).unwrap_or(0),o)).collect::<Vec<_>>();temporal.sort_by_key(|(hit,t,_)|std::cmp::Reverse((*hit,*t)));for(_,_,o)in temporal.into_iter().take(6){selected.insert(o.id.clone());}
 if selected.is_empty(){for (_,x)in candidates.iter().take(8){selected.insert(x.occurrence.clone());}}
 let mut edges=scene.relations.values().filter(|r|selected.contains(&r.from)||selected.contains(&r.to)).collect::<Vec<_>>();
 edges.sort_by_key(|r|std::cmp::Reverse((selected.contains(&r.from)&&selected.contains(&r.to),r.status==Status::Measured,r.status==Status::Derived)));
 let hypotheses=scene.hypotheses.iter().filter(|h|h.subjects.iter().any(|x|selected.contains(x))||!terms0(&h.predicate).is_disjoint(&q)).take(12).collect::<Vec<_>>();
 let mut unresolved=Vec::new();let mut alternatives=BTreeMap::<String,Vec<&ConceptCandidate>>::new();for(_,x)in candidates{if selected.contains(&x.occurrence){alternatives.entry(x.alternative_group.clone()).or_default().push(x);}}
 for(id,alts)in &alternatives{let values=alts.iter().map(|x|token(&x.phrase).join(" ")).collect::<BTreeSet<_>>();if values.len()>1{unresolved.push(json!({"alternativeGroup":id,"sourceOccurrence":alts[0].occurrence,"competingConceptCandidateIds":alts.iter().map(|x|&x.id).collect::<Vec<_>>(),"evidenceNeed":"A distinctive source-supported region or independent source-language anchor must distinguish these alternative meanings."}));}}
 let mut answer_rows=Vec::new();
 for h in &hypotheses{if !h.counter_relations.is_empty(){answer_rows.push(json!({"conditionalHypothesisId":h.id,"status":"counterevidence-retained","actualCounterEvidenceRelationIds":h.counter_relations,"actualSupportingRelationIds":h.support_relations}));}else if !h.support_relations.is_empty(){answer_rows.push(json!({"conditionalHypothesisId":h.id,"status":"source-plane-geometry-consistent","actualSupportingRelationIds":h.support_relations}));}else{answer_rows.push(json!({"conditionalHypothesisId":h.id,"status":"semantic-proposal-without-independent-relation-proof"}));}}
 json!({"selectedOccurrenceIds":selected,"actualRelevantRelationIds":edges.into_iter().take(20).map(|r|&r.id).collect::<Vec<_>>(),"actualRelevantSemanticHypothesisAssessments":answer_rows,"actualCompetingRoleMeaningGroups":unresolved,"conditionalRoleCandidates":alternatives.values().flatten().map(|x|&x.id).take(16).collect::<Vec<_>>(),"objectiveTermsForRelevanceOnly":q})
}
pub(super) fn analyze(s:&Interaction,g:&Graph,goal:&Value,objective:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let(mut scene,revision,multimodal,auditory)=admitted_scene(s,g,goal,objective,grant,c)?;if scene.occurrences.is_empty(){return Ok(Value::Null);}
 let timeline=source_unified_scene_memory::preview_revision(&mut scene,s,grant,c)?;semantic_constraints(&mut scene,s,goal,c)?;let unlabeled_events=source_unified_unlabeled_events::admit(&mut scene,s,&goal["actualSourceUnlabeledEventRelations"],grant,c)?;let structural_roles=source_unified_structural_roles::analyze(&mut scene,objective,grant,c)?;let role_context=source_native_observed_role_context::analyze(&mut scene,grant,c)?;scene.admission["actualNativeObservedSourceRoleContextAdmission"]=role_context;let mut stage_agenda=source_canonical_scene_agenda::Agenda::new(&scene,s,goal,objective);let cross_format_enabled=stage_agenda.run("cross-format-learning",&scene,s);let mut cross_format_learning=if cross_format_enabled{source_cross_format_concept_learning::analyze(&mut scene,s,&structural_roles,objective,grant,c)?}else{Value::Null};let native_experience_learning=if stage_agenda.run("native-experience-learning",&scene,s){source_native_experience_concept::analyze(&mut scene,s,&structural_roles,objective,grant,c)?}else{Value::Null};let attributed_joint_learning=if stage_agenda.run("attributed-joint-learning",&scene,s){source_native_attributed_joint_learning::analyze(&mut scene,s,&structural_roles,objective,grant,c)?}else{Value::Null};let native_composition=if stage_agenda.run("native-compositional-relations",&scene,s){source_native_compositional_relations::analyze(&mut scene,objective,grant,c)?}else{Value::Null};let model_fusion=if stage_agenda.run("same-raster-model-fusion",&scene,s){source_same_raster_model_fusion::analyze(&mut scene,objective,grant,c)?}else{Value::Null};let native_original_lexical_glyph_reading=if stage_agenda.run("lexical-glyph-reading",&scene,s){source_lexical_glyph_reading::analyze(&mut scene,grant,c)?}else{Value::Null};let native_structural_glyph_grounding=if stage_agenda.run("structural-glyph-grounding",&scene,s){source_native_structural_glyph_grounding::analyze(&mut scene,grant,c)?}else{Value::Null};let symbol_references=if stage_agenda.run("symbol-references",&scene,s){source_symbol_reference::analyze(&mut scene,s,objective,grant,c)?}else{Value::Null};let cross_media_structure=if stage_agenda.run("cross-media-structure",&scene,s){source_cross_media_structure::analyze(&mut scene,objective,grant,source_cross_media_structure::prior(s),c)?}else{Value::Null};let cross_media_topology=if stage_agenda.run("cross-media-topology",&scene,s){source_cross_media_topology_alignment::analyze(&mut scene,objective,grant,c)?}else{Value::Null};let cross_media_proof=if stage_agenda.run("cross-media-proof",&scene,s){source_cross_media_relational_proof::analyze(&mut scene,objective,grant,c)?}else{Value::Null};let relation_memory=if stage_agenda.run("crossmodal-relation-memory",&scene,s){source_crossmodal_relation_memory::analyze(&mut scene,s,objective,grant,c)?}else{Value::Null};let native_relational_learning=if stage_agenda.run("native-relational-learning",&scene,s){source_native_relational_experience::analyze(&mut scene,s,&attributed_joint_learning,&goal["actualPreparedOriginalNativeSourceGoalScopes"],objective,grant,c)?}else{Value::Null};let visual_definition_grounding=if stage_agenda.run("visual-definition-grounding",&scene,s){source_visual_definition_grounding::analyze(&mut scene,objective,grant,c)?}else{Value::Null};let same_raster_panels=if stage_agenda.run("same-raster-panels",&scene,s){source_same_raster_panel_correspondence::analyze(&mut scene,objective,grant,c)?}else{Value::Null};let voice_revision=if stage_agenda.run("voice-revision",&scene,s){source_voice_semantic_revision::analyze(&mut scene,s,grant,c)?}else{Value::Null};let owner_roles=source_scene_owner_roles::apply(&mut scene,s,grant,c)?;if cross_format_enabled{source_cross_format_concept_learning::complete_role_cohorts(&mut scene,s,&structural_roles,&attributed_joint_learning,&mut cross_format_learning,objective,grant,c)?;}let acoustic_role_context=source_acoustic_role_transfer::apply(&mut scene,s,goal,grant,c)?;let semantic_revision=if stage_agenda.run("semantic-revision",&scene,s){source_scene_semantic_memory::analyze(&mut scene,s,objective,grant,c)?}else{Value::Null};closure(&mut scene,grant,c)?;let native_anchor_free_analogy=if stage_agenda.run("anchor-free-analogy",&scene,s){source_native_anchor_free_structural_analogy::analyze(&mut scene,s,objective,&goal["actualPreparedOriginalNativeSourceGoalScopes"],grant,c)?}else{Value::Null};let native_measured_semantic=if stage_agenda.run("measured-semantic-learning",&scene,s){source_native_measured_semantic_acquisition::analyze(&mut scene,s,objective,grant,c)?}else{Value::Null};let native_visual_organization=if stage_agenda.run("visual-organization",&scene,s){source_native_visual_organization::analyze(&mut scene,objective,grant,c)?}else{Value::Null};let native_concept_coherence=if stage_agenda.run("native-concept-coherence",&scene,s){source_native_concept_graph_coherence::analyze(&mut scene,s,&attributed_joint_learning,&native_relational_learning,objective,grant,c)?}else{Value::Null};let mut response=descriptions(&scene,objective);let joint=source_unified_scene_inference::analyze(&scene,s,goal,&response,objective,grant,c)?;let semantic_revision=source_scene_semantic_memory::qualify(semantic_revision,&joint);
 response["actualConditionalJointInterpretationId"]=joint["actualCompetingWholeSceneInterpretations"][0]["conditionalSceneInterpretationId"].clone();
 response["actualJointInterpretationEvidenceNeeds"]=joint["actualCompetingInterpretationEvidenceNeeds"].clone();
 scene.hierarchy=Some(source_native_hierarchical_scene_units::analyze(&scene,&joint,objective,grant,c)?);scene.topology=Some(source_native_topological_roles::analyze(&scene,&joint,objective,grant,c)?);
 scene.order_model=source_native_scene_order_constraints::analyze(&scene,grant,c)?;
 let higher_order=source_unified_scene_reasoning::analyze(&scene,s,&joint,objective,&goal["actualPreparedOriginalNativeSourceGoalScopes"],&goal["actualPerceptualNativeSemanticPropositionContext"],grant,c)?;
 response["actualSourceConditionedProofPendingWorlds"]=higher_order["actualPendingSourceWorlds"].clone();
 response["actualSourceConditionedProofConflicts"]=json!(higher_order["actualConditionalSourceWorldProofs"].as_array().into_iter().flatten().flat_map(|w|w["actualConditionalHigherOrderConclusions"].as_array().into_iter().flatten().filter(|r|r["actualOpposingProofInSameConditionalWorld"]==true)).map(|r|json!({"actualConditionalNativeProofBeliefId":r["actualConditionalNativeProofBeliefId"],"actualBoundSourceOccurrenceIds":r["actualBoundSourceOccurrenceIds"],"actualConditionalInferredAtom":r["actualConditionalInferredAtom"],"actualOriginalProofSourceRoots":r["actualOriginalProofSourceRoots"]})).collect::<Vec<_>>());
 let reference_context=source_scene_reference_memory::context(&scene,s,grant,c)?;let goal_attention=source_scene_goal_attention::analyze(&scene,s,objective,&higher_order,&joint,&goal["actualPreparedOriginalNativeSourceGoalScopes"],&reference_context,grant,c)?;let structural_paths=source_unified_structural_paths::analyze(&scene,s,&goal_attention,objective,grant,c)?;let native_visual_explanation=if stage_agenda.run("native-explanation",&scene,s){source_native_visual_explanation_assembly::analyze(&scene,&joint,&native_visual_organization,&native_relational_learning,&higher_order,&response,&goal_attention,&structural_paths,&goal["actualPreparedOriginalNativeSourceGoalScopes"],objective,grant,c)?}else{Value::Null};let sequence_context=if stage_agenda.run("sequence-context",&scene,s){source_unified_sequence_context::analyze(&scene,s,&goal_attention,&higher_order,objective,grant,c)?}else{Value::Null};let mut multimodal_context_revision=if stage_agenda.run("multimodal-context-revision",&scene,s){source_native_multimodal_context_revision::analyze(&scene,&joint,&multimodal,&timeline,&goal_attention,grant,c)?}else{Value::Null};if multimodal_context_revision.is_object(){multimodal_context_revision["actualNativeOriginalAudioVisualSourceIntent"]=goal["actualSameLeaseVoiceAndVisualSourceContext"]["actualNativeOriginalAudioVisualSourceIntent"].clone();multimodal_context_revision["actualSelectedNativeVoiceSourceRoot"]=goal["actualSameLeaseVoiceAndVisualSourceContext"]["actualVoiceSourceRoot"].clone();source_native_multimodal_context_revision::annotate(s,&mut multimodal_context_revision);}let mut attention=source_unified_scene_memory::attention(&scene,&response,&timeline,objective,grant,c)?;if let Some(rows)=goal_attention["actualPrioritizedSourceEvidenceNeeds"].as_array(){if let Some(existing)=attention["actualPrioritizedSourceEvidenceNeeds"].as_array_mut(){let mut combined=rows.clone();combined.append(existing);combined.sort_by_key(|r|std::cmp::Reverse(r["priorityIsHeuristicNotConfidence"].as_u64().unwrap_or(0)));*existing=combined;}}
 let mut roots=scene.occurrences.values().map(|o|o.source_root.clone()).collect::<BTreeSet<_>>();for o in scene.occurrences.values(){for p in source_learned_property_evidence::typed(o){for r in p.source_facts{match r{SourceRef::OriginalFact{source_root,..}|SourceRef::SelectedArtifactSpan{source_root,..}=>{roots.insert(source_root);}}}}}for f in scene.hypotheses.iter().flat_map(|h|h.source_facts.iter()).chain(scene.concepts.iter().flat_map(|h|h.source_facts.iter())).chain(scene.relations.values().flat_map(|h|h.source_facts.iter())){match f{SourceRef::OriginalFact{source_root,..}|SourceRef::SelectedArtifactSpan{source_root,..}=>{roots.insert(source_root.clone());}}}
 for w in higher_order["actualConditionalSourceWorldProofs"].as_array().into_iter().flatten(){for r in w["actualConditionalHigherOrderConclusions"].as_array().into_iter().flatten().chain(w["actualCurrentGoalConditionedNativePremiseProofs"].as_array().into_iter().flatten()){roots.extend(r["actualOriginalProofSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}}
 let working_revision=revision.receipt(&scene);let mut state=json!({"actualNativeCanonicalSourceStageAgenda":stage_agenda.receipt(),"actualJointSceneInference":joint,"actualNativeHierarchicalSceneUnits":scene.hierarchy,"actualNativeOriginalUnlocalizedSourceNodeContexts":scene.source_contexts,"actualNativeOriginalSourceTopologicalRoles":scene.topology,"actualNativeOriginalSceneOrderConstraintModel":scene.order_model,"actualUnifiedSymbolReferenceInterpretation":symbol_references,"actualSameOriginalRasterPanelCorrespondence":same_raster_panels,"actualUnifiedSourceStructuralPaths":structural_paths,"actualCrossModalRelationConceptContinuity":relation_memory,"actualNativeRelationalExperienceConceptLearning":native_relational_learning,"actualNativeVisualOrganization":native_visual_organization,"actualNativeAnchorFreeStructuralAnalogy":native_anchor_free_analogy,"actualNativeSourceMeasuredRuleSemanticAcquisition":native_measured_semantic,"actualNativeOriginalLexicalGlyphReading":native_original_lexical_glyph_reading,"actualNativeStructuralGlyphGrounding":native_structural_glyph_grounding,"actualNativeVisualExplanationAssembly":native_visual_explanation,"actualNativeSourceConceptGraphCoherence":native_concept_coherence,"actualNativeVisualDefinitionGrounding":visual_definition_grounding,"actualUnifiedStructuralRoleAssociations":structural_roles,"actualNativeCrossFormatVisualConceptLearning":cross_format_learning,"actualNativeVisualExperienceConceptLearning":native_experience_learning,"actualNativeAttributedJointVisualLearning":attributed_joint_learning,"actualNativeCompositionalSourceSemanticHypotheses":native_composition,"actualSameOriginalSourceModelSemanticFusion":model_fusion,"actualCrossMediaHierarchicalSourceReferences":cross_media_structure,"actualCrossMediaNativeRelationalProof":cross_media_proof,"actualCrossMediaTopologicalRoleAlignment":cross_media_topology,"actualUnifiedSourceSequenceContext":sequence_context,"actualUnifiedClassIndependentSourceEventContext":unlabeled_events,"actualSourceConditionedGoalAttention":goal_attention,"actualSourceDiscourseReferenceContinuity":reference_context,"actualOriginalSourceSemanticRevisionContinuity":semantic_revision,"actualOwnerAttributedSourceRoleRevisionContext":owner_roles,"actualEphemeralAcousticRolePatternContext":acoustic_role_context,"actualSourceScopedVoiceSemanticRevision":voice_revision,"actualSourceConditionedHigherOrderReasoning":higher_order});if let Value::Object(extension)=json!({"actualUnifiedAuditorySourceContext":auditory,"actualMultimodalSourceUpdate":multimodal,"actualNativeMultimodalContextRevision":multimodal_context_revision,"actualPerceptualWorkingMemoryRevision":working_revision,"actualAdaptiveOriginalSourceAdmission":scene.admission,"actualDeferredSourceRelationCount":scene.deferred_relation_count,"actualDeferredSourceRoleConceptCount":scene.deferred_concept_count,"actualSourceScopedTemporalRevision":timeline,"actualAttentionAgenda":attention,"schema":"asterion.control.native-unified-perceptual-scene/1","actualSourceRoots":roots,"occurrences":scene.occurrences,"relations":scene.relations,"conceptCandidates":scene.concepts,"semanticHypotheses":scene.hypotheses,"objectiveInterpretation":response,"sourceScopePreserved":true,"physicalIdentityOrCauseNotEstablished":true,"newCaptureOrExecutionAuthorized":false}){state.as_object_mut().ok_or("E_INVARIANT: native scene state is not an object")?.extend(extension);}
 // The original canonical Scene is now represented by the result Value.
 // Free its duplicate construction body before measuring the resident
 // output lease. A resource-limited original scene remains a meaningful
 // exact subgraph rather than being erased by an all-or-nothing size test.
 drop(scene);
 let mut state=source_scene_state_resource::fit(state,grant["memoryBytes"].as_u64().unwrap_or(64<<20),c)?;
 state["actualCanonicalMeaningGraphProof"]=if state["actualOriginalSourceSceneResourceProjectionIncomplete"]==true{json!({"status":"original-source-scope-resource-deferred","actualOriginalPartialProjectedEvidenceRetained":true,"actualWholeSceneProofCompletenessEstablished":false,"physicalWorldTruthEstablished":false})}else{super::super::meaning_context::canonical_scene_proof(s,&state).unwrap_or_else(|_|json!({"status":"source-graph-proof-unresolved","physicalWorldTruthEstablished":false}))};Ok(state)
}
/// Ordinary accepted foreground audio needs the same perceptual evidence
/// graph even when the owner deliberately selected no image. Admit actual
/// microphone capture/clock and native conditional revision evidence using
/// the common scene machinery, without running unrelated visual solvers or
/// interpreting an audio envelope as a picture, word timestamp or speaker.
pub(super) fn foreground_audio_scene(s:&Interaction,current:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{foreground_audio_scene_with_requested_sources(s,current,&Value::Null,grant,c)}
pub(super) fn foreground_audio_scene_with_requested_sources(s:&Interaction,current:&str,requested:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 if s.evidence.original_image_facts().next().is_some()||s.evidence.foreground_conversation_without_screen(s.time).is_none(){return Ok(Value::Null);}
 stop(c)?;let mut scene=Scene::new(grant);let goal=json!({"actualSameLeaseVoiceAndVisualSourceContext":{"actualVoiceSourceRoot":current},"actualOriginalAcousticReadSourceSelections":requested});let multimodal=source_unified_multimodal::admit(&mut scene,s,&goal,grant,c)?;
 let Some(envelope)=scene.occurrences.values().find(|o|o.source_root==current&&o.observation_kind=="reviewed-foreground-accepted-audio-envelope").map(|o|o.id.clone())else{return Ok(Value::Null);};
 let voice_revision=source_voice_semantic_revision::analyze(&mut scene,s,grant,c)?;
 let owner_roles=source_scene_owner_roles::apply(&mut scene,s,grant,c)?;let acoustic_role_context=source_acoustic_role_transfer::apply(&mut scene,s,&goal,grant,c)?;let reference_context=source_scene_reference_memory::context(&scene,s,grant,c)?;
 let mut selected=BTreeSet::from([envelope.clone()]);let mut relevant=BTreeSet::new();for id in multimodal["actualExplicitOwnerReplyInterruptionRelationIds"].as_array().into_iter().flatten().filter_map(Value::as_str).chain(multimodal["actualSuccessiveForegroundCaptureContexts"].as_array().into_iter().flatten().filter_map(|r|r["actualSourceRelationId"].as_str())){
  let Some(relation)=scene.relations.get(id)else{continue;};if relation.from==envelope||relation.to==envelope{selected.insert(relation.from.clone());selected.insert(relation.to.clone());relevant.insert(id.to_owned());}
 }
 // Include the actual current accepted energy span witnesses as source
 // parts, not speech segmentation. Their immutable original audio and the
 // owner-selected foreground clock both survive as proof dependencies.
 for(id,relation)in &scene.relations{if relation.from==envelope&&relation.relation==RelationKind::SourcePart{selected.insert(relation.to.clone());relevant.insert(id.clone());}}
 let mut roots=scene.occurrences.values().map(|o|o.source_root.clone()).collect::<BTreeSet<_>>();for r in scene.occurrences.values().flat_map(|o|o.source_facts.iter()).chain(scene.relations.values().flat_map(|r|r.source_facts.iter())){match r{SourceRef::OriginalFact{source_root,..}|SourceRef::SelectedArtifactSpan{source_root,..}=>{roots.insert(source_root.clone());}}}
 let state=json!({"schema":"asterion.control.native-unified-perceptual-scene/1","actualSourceRoots":roots,"occurrences":scene.occurrences,"relations":scene.relations,"conceptCandidates":scene.concepts,"semanticHypotheses":scene.hypotheses,"actualMultimodalSourceUpdate":multimodal,"actualSourceScopedVoiceSemanticRevision":voice_revision,"actualOwnerAttributedSourceRoleRevisionContext":owner_roles,"actualEphemeralAcousticRolePatternContext":acoustic_role_context,"actualSourceDiscourseReferenceContinuity":reference_context,"actualDeferredSourceRelationCount":scene.deferred_relation_count,"actualDeferredSourceRoleConceptCount":scene.deferred_concept_count,"objectiveInterpretation":{"selectedOccurrenceIds":selected,"actualRelevantRelationIds":relevant,"actualCurrentAcceptedVoiceOccurrenceId":if current.starts_with("reviewed-elysium-voice:"){json!(envelope)}else{Value::Null},"actualSelectedUntranscribedAcousticObservationOccurrenceId":if current.starts_with("reviewed-elysium-acoustic:"){json!(envelope)}else{Value::Null},"actualOriginalAudioContextNotIndependentObjectiveProof":true},"actualNativeCanonicalSourceStageAgenda":{"actualAudioOnlyForegroundProjection":true,"unrelatedVisualAnalysisNotActivated":true},"actualOrdinarySharedPerceptualSourceAcquisition":{"actualReviewedVisualSourcePresent":false,"actualReviewedForegroundAudioSourcePresent":true,"actualOriginalForegroundAudioSourceRoot":current,"actualOrdinaryMeaningRetainedWithoutVisualInference":true},"physicalWorldTruthEstablished":false,"newCaptureOrExecutionAuthorized":false});drop(scene);
 source_scene_state_resource::fit(state,grant["memoryBytes"].as_u64().unwrap_or(64<<20),c)
}
pub(super) fn remember_foreground_audio(s:&mut Interaction,state:&Value){if state["schema"]=="asterion.control.native-unified-perceptual-scene/1"&&state["actualNativeCanonicalSourceStageAgenda"]["actualAudioOnlyForegroundProjection"]==true&&state["actualOriginalSourceSceneResourceProjectionIncomplete"]!=true{source_voice_semantic_revision::remember(s,state);}}
/// Ephemeral canonical scene from current native observer candidate projections.
/// The same source geometry, role hypotheses, relation proof and joint solver
/// are used; no Interaction, host evidence admission, persistent memory, or
/// action authority is fabricated. Only the authenticated host can admit it.
pub(super) fn candidate_scene(g:&Graph,rows:&[(String,Vec<Fact>)],objective:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{let mut identity=BTreeMap::<(String,String),String>::new();for(root,fs)in rows{stop(c)?;for f in fs{if f.atom.negative||f.sources.len()!=1||f.sources[0]!=*root||!matches!(f.epistemic,Epistemic::Observed|Epistemic::Hypothesis){return Err("E_EVIDENCE: inconsistent candidate visual projection source".into());}let digest=fingerprint(f);if identity.insert((root.clone(),f.id.clone()),digest.clone()).is_some_and(|old|old!=digest){return Err("E_EVIDENCE: competing candidate fact identity".into());}}}
 let facts=Facts::from_rows(rows.iter().map(|(root,fs)|(root.as_str(),fs.as_slice())),None);let mut scene=Scene::new(grant);let mut revision=source_unified_scene_memory::WorkingRevision::default();admit_graph_nodes(&mut scene,g,&facts,objective,grant,c)?;let adapter=super::source_unified_artifact_scene::candidate_observe(rows,objective,grant,c)?;scene.admission["actualAdaptiveOriginalArtifactProjection"]=adapter["actualAdaptiveOriginalArtifactProjection"].clone();admit_artifacts(&mut scene,&[],&facts,&adapter,c)?;admit_graph_links(&mut scene,g,&facts,grant,c)?;if scene.occurrences.is_empty(){return Ok(Value::Null);}let pair_admission=source_scene_admission::pairs(&mut scene,&mut revision,objective,grant,c)?;scene.admission["actualScopeLocalPairAdmission"]=pair_admission;
 let occurrences=scene.occurrences.values().cloned().collect::<Vec<_>>();for o in &occurrences{for cue in &o.source_cues{if source_role_identity::cue_can_create_class_role(o,cue){scene.concept(&o.id,&cue.text,&format!("candidate-source-projection:{}",cue.authority),cue.source_facts.clone(),None);}}}let structural_roles=source_unified_structural_roles::analyze(&mut scene,objective,grant,c)?;let native_composition=source_native_compositional_relations::analyze(&mut scene,objective,grant,c)?;let model_fusion=source_same_raster_model_fusion::analyze(&mut scene,objective,grant,c)?;let cross_media_structure=source_cross_media_structure::analyze(&mut scene,objective,grant,&Value::Null,c)?;let cross_media_topology=source_cross_media_topology_alignment::analyze(&mut scene,objective,grant,c)?;let cross_media_proof=source_cross_media_relational_proof::analyze(&mut scene,objective,grant,c)?;let same_raster_panels=source_same_raster_panel_correspondence::analyze(&mut scene,objective,grant,c)?;closure(&mut scene,grant,c)?;let mut response=descriptions(&scene,objective);let joint=source_unified_scene_inference::analyze_candidate(&scene,&response,objective,grant,c)?;scene.hierarchy=Some(source_native_hierarchical_scene_units::analyze(&scene,&joint,objective,grant,c)?);scene.topology=Some(source_native_topological_roles::analyze(&scene,&joint,objective,grant,c)?);response["actualConditionalJointInterpretationId"]=joint["actualCompetingWholeSceneInterpretations"][0]["conditionalSceneInterpretationId"].clone();response["actualJointInterpretationEvidenceNeeds"]=joint["actualCompetingInterpretationEvidenceNeeds"].clone();for o in scene.occurrences.values_mut(){for cue in &mut o.source_cues{cue.authority=format!("candidate-source-projection:{}",cue.authority);}o.source_attributes.push(json!({"candidateProjectionOnly":true,"existingHostSourceReviewRequired":true}));}let roots=scene.occurrences.values().map(|o|o.source_root.clone()).collect::<BTreeSet<_>>();let state=json!({"schema":"asterion.control.native-unified-perceptual-scene/1","candidateProjectionOnly":true,"actualNativeHierarchicalSceneUnits":scene.hierarchy,"actualNativeOriginalUnlocalizedSourceNodeContexts":scene.source_contexts,"actualNativeOriginalSourceTopologicalRoles":scene.topology,"actualCandidateOriginalSourceOnly":true,"existingHostSourceReviewRequiredBeforeSharedGoalDialogueAdmission":true,"actualCandidateSourceFactIdentityCount":identity.len(),"actualSourceRoots":roots,"occurrences":scene.occurrences,"relations":scene.relations,"conceptCandidates":scene.concepts,"semanticHypotheses":scene.hypotheses,"objectiveInterpretation":response,"actualJointSceneInference":joint,"actualUnifiedStructuralRoleAssociations":structural_roles,"actualNativeCompositionalSourceSemanticHypotheses":native_composition,"actualSameOriginalSourceModelSemanticFusion":model_fusion,"actualCrossMediaHierarchicalSourceReferences":cross_media_structure,"actualCrossMediaNativeRelationalProof":cross_media_proof,"actualCrossMediaTopologicalRoleAlignment":cross_media_topology,"actualSameOriginalRasterPanelCorrespondence":same_raster_panels,"actualAdaptiveOriginalSourceAdmission":scene.admission,"actualDeferredSourceRelationCount":scene.deferred_relation_count,"actualDeferredSourceRoleConceptCount":scene.deferred_concept_count,"actualCanonicalMeaningGraphProof":{"status":"candidate-source-only-not-host-admitted","physicalWorldTruthEstablished":false},"sourceScopePreserved":true,"physicalIdentityOrCauseNotEstablished":true,"newCaptureRetentionOrExecutionAuthorized":false,"worldTruthEstablished":false});drop(scene);source_scene_state_resource::fit(state,grant["memoryBytes"].as_u64().unwrap_or(64<<20),c)}
pub(super) fn auditory_statements(v:&Value)->Vec<String>{source_unified_auditory::statements(v)}
pub(super) fn statements(v:&Value)->Vec<String>{
 let mut text=source_unified_auditory::statements(v);text.extend(source_visual_definition_grounding::statements(v));text.extend(source_unified_scene_inference::statements(&v["actualJointSceneInference"]));text.extend(source_unified_scene_reasoning::statements(v));text.extend(source_native_measured_semantic_acquisition::statements(v));text.extend(source_native_structural_glyph_grounding::statements(v));text.extend(source_unified_sequence_context::statements(v));text.extend(source_unified_structural_paths::statements(v));text.extend(source_native_visual_explanation_assembly::statements(&v["actualNativeVisualExplanationAssembly"]));text.extend(source_native_anchor_free_structural_analogy::statements(&v["actualNativeAnchorFreeStructuralAnalogy"]));text.extend(source_symbol_reference::statements(v));let admission=&v["actualAdaptiveOriginalSourceAdmission"];if admission["actualResourceDeferredOriginalGraphNodes"].as_array().is_some_and(|x|!x.is_empty())||admission["actualScopeLocalPairAdmission"]["actualResourceDeferredScopeComparisons"].as_array().is_some_and(|x|!x.is_empty()){text.push("Some original source regions or their relationships remain resource-deferred; the current interpretation does not establish that they are absent or irrelevant.".into());}let response=&v["objectiveInterpretation"];let mut role_groups=BTreeMap::<String,Vec<String>>::new();
 let selected=response["selectedOccurrenceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 for c in v["conceptCandidates"].as_array().into_iter().flatten(){let(Some(id),Some(label))=(c["occurrence"].as_str(),c["phrase"].as_str())else{continue;};if selected.contains(id){let row=role_groups.entry(id.into()).or_default();if !row.contains(&label.to_owned()){row.push(label.into());}}}
 let mut joint_roles=BTreeMap::<String,BTreeSet<String>>::new();for row in v["actualJointSceneInference"]["actualCompetingWholeSceneInterpretations"].as_array().into_iter().flatten().take(4){for r in row["actualRoleAssignments"].as_array().into_iter().flatten(){let Some(id)=r["actualSourceOccurrenceId"].as_str()else{continue;};joint_roles.entry(id.into()).or_default().insert(r["conditionalRolePhrase"].as_str().unwrap_or("unresolved").into());}}
 let label=|id:&str|if let Some(values)=joint_roles.get(id){if values.len()==1&&!values.contains("unresolved"){format!("joint source candidate ‘{}’",values.iter().next().unwrap())}else if values.len()>1{format!("competing source meanings ({})",values.iter().cloned().collect::<Vec<_>>().join(" / "))}else{"unresolved source region".into()}}else{role_groups.get(id).filter(|v|v.len()==1).and_then(|v|v.first()).map(|x|format!("region candidate ‘{x}’")).unwrap_or_else(||"unresolved source region".into())};
 for id in response["actualRelevantRelationIds"].as_array().into_iter().flatten().filter_map(Value::as_str).take(4){let r=&v["relations"][id];let(Some(a),Some(b),Some(rel))=(r["from"].as_str(),r["to"].as_str(),r["sourceRelation"].as_str())else{continue;};if r["status"]=="measured"||r["status"]=="derived"{text.push(format!("{} is {} {} in the same original coordinate domain.",label(a),rel,label(b)));}}
 for row in response["actualRelevantSemanticHypothesisAssessments"].as_array().into_iter().flatten().take(3){let Some(id)=row["conditionalHypothesisId"].as_str()else{continue;};let Some(h)=v["semanticHypotheses"].as_array().into_iter().flatten().find(|h|h["id"]==id)else{continue;};let a=h["subjects"][0].as_str().unwrap_or("");let b=h["subjects"][1].as_str().unwrap_or("");let pred=h["predicate"].as_str().unwrap_or("").replace('_'," ");let status=row["status"].as_str().unwrap_or("");text.push(format!("The proposed source meaning ‘{} — {}{} — {}’ {}.",label(a),if h["negative"]==true{"not "}else{""},pred,label(b),if status=="counterevidence-retained"{"has conflicting measured source evidence"}else if status=="source-plane-geometry-consistent"{"agrees with applicable projected measurements"}else{"remains a semantic hypothesis without independent relation confirmation"}));}
 for(_,alts)in role_groups.into_iter().filter(|(_,r)|r.len()>1).take(1){text.push(format!("A source region has competing role meanings: {}. The source does not establish which is correct.",alts.into_iter().take(4).collect::<Vec<_>>().join(", ")));}
 text
}
fn artifact_ref(row:&Value,root:&str,docs:&BTreeMap<(&str,&str,&str),&str>)->Option<SourceRef>{
 let a=&row["attributes"];let pin=a["actualExactSelectedOriginalArtifactSha256"].as_str()?;let digest=a["actualSelectedSourceScopeDigest"].as_str()?;let w=&a["actualSourceByteSpanWitness"];let span:[u64;2]=serde_json::from_value(w["actualOriginalByteSpan"].clone()).ok()?;let fragment=w["actualOriginalSourceFragmentSha256"].as_str()?;
 if !valid_pin(pin)||!valid_pin(digest)||!valid_pin(fragment)||span[0]>span[1]{return None;}
 let source=docs.get(&(root,pin,digest))?;let lo=usize::try_from(span[0]).ok()?;let hi=usize::try_from(span[1]).ok()?;
 if asterion_store::persistence::hash(source.get(lo..hi)?.as_bytes())!=fragment{return None;}
 Some(SourceRef::SelectedArtifactSpan{source_root:root.into(),source_artifact_sha256:pin.into(),source_byte_span_digest:fragment.into(),source_byte_span:span,source_selected_scope_digest:digest.into()})
}
fn row_ids(row:&Value)->Vec<String>{row["sourceFactIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn admit_artifacts(scene:&mut Scene,documents:&[(&str,&str,String,&str)],facts:&Facts,adapter:&Value,c:&AtomicBool)->Result<(),String>{
 if adapter["schema"]!="asterion.control.native-unified-artifact-source-observation-adapter/1"{return Ok(());}
 let mut docs=BTreeMap::new();for(root,pin,digest,text)in documents{if valid_pin(pin)&&valid_pin(digest)&&asterion_store::persistence::hash(text.as_bytes())==*pin{docs.insert((*root,*pin,digest.as_str()),*text);}}
 let mut ids=BTreeMap::<(String,String),String>::new();
 for row in adapter["actualArtifactSourceObservations"].as_array().into_iter().flatten(){stop(c)?;
  let(Some(root),Some(node),Some(space),Some(kind))=(row["sourceRoot"].as_str(),row["sourceNode"].as_str(),row["sourceScope"].as_str(),row["observationKind"].as_str())else{continue;};
  let mut refs=facts.refs(row_ids(row),&BTreeSet::from([root.into()]));
  let scope=if let Some(pin)=row["sourceRasterSha256"].as_str().filter(|v|valid_pin(v)){if refs.is_empty(){continue;}Scope::Raster{pin:pin.into(),coordinates:space.into()}}else if let Some(proof)=artifact_ref(row,root,&docs){
    let SourceRef::SelectedArtifactSpan{source_artifact_sha256:pin,..}=&proof else{continue;};let scope=Scope::Artifact{root:root.into(),pin:pin.clone(),coordinates:space.into()};refs.push(proof);scope
   }else{continue;};
  let mut cues=Vec::new();if let Some(text)=row["originalText"].as_str().filter(|x|!x.trim().is_empty()){cues.push(Cue{text:text.chars().take(512).collect(),authority:if kind=="exact-selected-original-prose-span"{"exact-original-prose-statement-context"}else if kind=="exact-selected-original-prose-property-value"{"exact-original-source-property-literal-context"}else if matches!(&scope,Scope::Artifact{..}){"exact-selected-serialized-source-text"}else{"attributed-original-document-text"}.into(),source_facts:refs.clone()});}
  let ocr=&row["attributes"]["actualLocalOcrCandidateTextWitness"];if kind=="conditional-original-source-ocr-region-text"&&ocr["actualAdmittedGlyphCount"].as_u64().zip(ocr["actualOriginalCandidateGlyphCount"].as_u64()).is_some_and(|(a,b)|a>0&&a==b){if let Some(text)=ocr["actualConditionalOcrText"].as_str().filter(|x|!x.trim().is_empty()){cues.push(Cue{text:text.chars().take(512).collect(),authority:"native-source-local-ocr-hypothesis".into(),source_facts:refs.clone()});}}
  if matches!(kind,"conditional-original-pixel-glyph-region"|"conditional-original-pixel-diagram-label-region"|"actual-original-pixel-diagram-framed-region"|"conditional-original-source-layout-glyph-region"){if let Some(text)=row["attributes"]["actualConditionalOriginalPixelGlyphText"].as_str().filter(|x|!x.trim().is_empty()){cues.push(Cue{text:text.chars().take(512).collect(),authority:"native-source-original-pixel-ocr-hypothesis".into(),source_facts:refs.clone()});}}
  if kind=="actual-original-source-enrolled-model-region"{for r in row["attributes"]["actualNativeEnrolledClassRankingAlternatives"].as_array().into_iter().flatten(){if let Some(text)=r["label"].as_str().filter(|x|!x.trim().is_empty()){cues.push(Cue{text:text.chars().take(512).collect(),authority:"native-source-enrolled-class-hypothesis".into(),source_facts:refs.clone()});}}}
  if kind=="actual-original-source-model-crop-region"{for r in row["attributes"]["actualNativeCompositionalCropRoleCandidates"].as_array().into_iter().flatten(){if r["actualIndependentFitAnalogueSupportCount"].as_u64().unwrap_or(0)<2{continue;}if let Some(text)=r["conditionalSourceRolePhrase"].as_str().filter(|x|!x.trim().is_empty()){cues.push(Cue{text:text.chars().take(512).collect(),authority:if r["conditionalLocallyDistinguishedSourceRole"]==true{"native-source-compositional-crop-conditional-phrase-hypothesis"}else{"native-source-unlocalized-analogue-context-phrase-hypothesis"}.into(),source_facts:refs.clone()});}}}
  scene.observe(Occurrence{id:String::new(),source_root:root.into(),source_node:node.into(),scope:scope.clone(),observation_kind:kind.into(),source_facts:refs,normalized_bounds:box4(&row["normalizedBounds"]),source_interval:None,source_attributes:vec![row["attributes"].clone()],source_cues:cues});
  if let Some(id)=scene.by_node.get(node).into_iter().flatten().find(|id|scene.occurrences[*id].scope==scope){ids.insert((node.into(),space.into()),id.clone());}
 }
 for r in adapter["actualArtifactSourceRelations"].as_array().into_iter().flatten(){stop(c)?;let(Some(a),Some(b),Some(scope),Some(name))=(r["fromSourceNode"].as_str(),r["toSourceNode"].as_str(),r["sourceScope"].as_str(),r["relation"].as_str())else{continue;};
  let(Some(a),Some(b))=(ids.get(&(a.into(),scope.into())),ids.get(&(b.into(),scope.into())))else{continue;};let x=&scene.occurrences[a];let y=&scene.occurrences[b];if x.scope!=y.scope{continue;}
  let roots=BTreeSet::from([x.source_root.clone(),y.source_root.clone()]);let mut refs=facts.refs(row_ids(r),&roots);if let Scope::Artifact{root,..}=&x.scope{let Some(proof)=artifact_ref(r,root,&docs)else{continue;};refs.push(proof);}
  if refs.is_empty(){continue;}refs.extend(x.source_facts.clone());refs.extend(y.source_facts.clone());
  let status=match r["status"].as_str(){Some("measured")=>Status::Measured,Some("attributed")=>Status::Attributed,_=>Status::Conditional};
  if let Some(id)=scene.relation(a,b,link_kind(name),name,status,refs,vec![]){if let Some(rel)=scene.relations.get_mut(&id){if !rel.source_attributes.contains(&r["attributes"]){rel.source_attributes.push(r["attributes"].clone());}}}
 }
 Ok(())
}
