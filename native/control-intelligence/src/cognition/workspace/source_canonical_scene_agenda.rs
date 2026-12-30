//! Evidence-driven activation of native canonical scene capabilities.
//! Primary source admission, role/world interpretation, exact proof and
//! original-source discourse remain mandatory. Optional learning or transfer
//! cannot run on nonexistent observer operands, nonexistent cross-source
//! domains or an unrelated retained model. This records lack of a current
//! operand/dependency, not a negative scene observation.
use super::*;

pub(super) struct Agenda{
 actual_raster_pins:BTreeSet<String>,actual_artifact_pins:BTreeSet<String>,actual_clock_domains:BTreeSet<String>,
 original_crop_count:usize,comparison_domains:usize,has_glyph:bool,has_original_text:bool,
 original_enrolled_crop:bool,has_original_appearance:bool,has_original_model_relations:bool,
 has_original_structure:bool,has_original_events:bool,has_attributed_source:bool,
 observed_panel_context:bool,provenance_source_roots:BTreeSet<String>,operations:BTreeSet<String>,actual_native_predicates:BTreeSet<String>,
 receipts:Vec<Value>,
}
impl Agenda{
 pub(super) fn new(scene:&Scene,s:&Interaction,goal:&Value,objective:&str)->Self{
  let mut raster=BTreeSet::new();let mut artifacts=BTreeSet::new();let mut clocks=BTreeSet::new();let mut roots=BTreeSet::new();
  let(mut crops,mut glyph,mut text,mut enrolled,mut appearance,mut panels,mut attribution)=(0usize,false,false,false,false,false,false);
  for o in scene.occurrences.values(){
   roots.insert(o.source_root.clone());match &o.scope{Scope::Raster{pin,..}=>{raster.insert(pin.clone());},Scope::Artifact{pin,..}=>{artifacts.insert(pin.clone());},Scope::Clock{clock,..}=>{clocks.insert(clock.clone());}}
   let mut has_crop=false;
   for a in &o.source_attributes{
    has_crop|=a["actualNativeOriginalCropLearnedRepresentation"]["schema"]=="asterion.control.native-original-crop-learned-representation/1";
    glyph|=a["actualOriginalPixelGlyphSequenceEvidence"].is_object();
    enrolled|=a["actualNativeEnrolledClassRankingAlternatives"].as_array().is_some_and(|x|!x.is_empty());
    appearance|=a["actualOriginalMembershipAppearanceAndShapeWitness"].is_object()||a["actualOriginalRectangularSourceAppearanceWitness"].is_object()||a["actualOriginalRectangularSourceAppearance"].is_object()||a["actualSourceAppearanceReceipt"].is_object()||a["actualNativeCompositionalCropRoleCandidates"].as_array().is_some_and(|x|!x.is_empty());
    panels|=a["actualOriginalPixelDiagramFramedRegion"].is_object()||a["actualOriginalSourceVisualPanel"].is_object()||a["actualOriginalDocumentVisualPanel"].is_object()||a["actualOriginalSourcePanelObservation"].is_object();
   }
   crops+=usize::from(has_crop);
   for c in &o.source_cues{let kind=c.authority.as_str();text|=kind.contains("text")||kind.contains("ocr")||kind.contains("glyph")||kind.contains("speech");attribution|=matches!(kind,"exact-selected-serialized-source-text"|"attributed-original-document-text"|"exact-original-prose-statement-context")||kind.contains("owner-attributed")||kind.contains("original-author-caption");}
  }
  attribution|=scene.hypotheses.iter().any(|h|h.status==Status::Attributed&&h.prior_transfer_id.is_none())||!super::source_scene_owner_roles::anchors(s).is_empty();
  let structure=scene.relations.values().any(|r|!r.source_facts.is_empty()&&(matches!(r.relation,RelationKind::SourcePart|RelationKind::SourceConnection|RelationKind::EventParticipation)||observed_relation_meaning(scene,r).is_some_and(|m|!m.cross_scope)));
  let model_relations=scene.relations.values().any(|r|r.source_relation=="source-conditional-native-semantic-part"||r.source_relation.starts_with("source-conditional-native-compositional-role-relation"));
  let events=scene.relations.values().any(|r|matches!(r.relation,RelationKind::EventParticipation|RelationKind::RoleRecurrence))||scene.source_contexts.iter().any(|o|o.source_attributes.iter().any(|m|m["actualNativeSourceEvent"].is_object()));
  let prepared=&goal["actualPreparedOriginalNativeSourceGoalScopes"];let valid=prepared["schema"]=="asterion.control.prepared-original-native-source-goal-scopes/1"&&prepared["actualOriginalObjectiveSource"]==s.source&&prepared["actualOriginalObjectiveSha256"]==asterion_store::persistence::hash(objective.as_bytes());
  let mut operations=BTreeSet::new();let mut predicates=BTreeSet::new();if valid{for row in prepared["actualOriginalSourceNativeClauseScopes"].as_array().into_iter().flatten(){if row["actualOriginalNegativeDirective"]==true{continue;}operations.extend(row["actualNativeOperationCandidateWitnesses"].as_array().into_iter().flatten().filter_map(|v|v["operationId"].as_str()).map(str::to_owned));predicates.extend(row["actualOriginalNativeClauseMeaning"]["atoms"].as_array().into_iter().flatten().filter_map(|v|v["predicate"].as_str()).map(str::to_owned));}}
  if s.text==objective{predicates.extend(s.meaning["atoms"].as_array().into_iter().flatten().filter_map(|a|a["predicate"].as_str()).map(str::to_owned));}
  let comparison_domains=raster.len()+artifacts.len()+clocks.len();
  Self{actual_raster_pins:raster,actual_artifact_pins:artifacts,actual_clock_domains:clocks,original_crop_count:crops,comparison_domains,has_glyph:glyph,has_original_text:text,original_enrolled_crop:enrolled,has_original_appearance:appearance,has_original_model_relations:model_relations,has_original_structure:structure,has_original_events:events,has_attributed_source:attribution,observed_panel_context:panels,provenance_source_roots:roots,operations,actual_native_predicates:predicates,receipts:vec![]}
 }
 pub(super) fn run(&mut self,step:&'static str,scene:&Scene,s:&Interaction)->bool{
  let prior=|key:&str|!s.discourse[key].is_null();
  let multiple=self.comparison_domains>=2;let crop=self.original_crop_count>0;let structure=self.has_original_structure||self.has_original_model_relations;
  let actual_current_attribution=self.has_attributed_source||scene.hypotheses.iter().any(|h|h.status==Status::Attributed&&h.prior_transfer_id.is_none());
  let contextual=self.operations.is_empty()||self.operations.contains("source-overview")||self.operations.contains("source-meaning-and-uncertainty")||self.operations.contains("source-topological-consequence")||self.operations.contains("source-group-comparison")||self.operations.contains("nested-source-organization");
  let compare=self.operations.contains("source-group-comparison")||self.actual_native_predicates.iter().any(|p|p.contains("compare")||p.contains("same_as")||p.contains("difference"));
  let temporal=self.has_original_events||!self.actual_clock_domains.is_empty();
  let (needed,basis)=match step{
   "cross-format-learning"=>(structure&&(multiple||actual_current_attribution||self.has_original_text||prior("actualCrossFormatNativeConceptMemory"))||crop&&prior("actualCrossFormatNativeConceptMemory"),"actual original role structure and attribution/text, distinct source domains or retained original role-cohort evidence"),
   "native-experience-learning"=>((crop||structure||self.has_original_appearance)&&(actual_current_attribution||self.has_original_text||prior("actualNativeVisualExperienceConceptMemory")),"actual original feature crops or measured role appearance/composition/relations with original attribution or retained concept experience"),
   "attributed-joint-learning"=>(crop&&(actual_current_attribution||prior("actualNativeAttributedJointSourceExperienceMemory")),"actual original feature crops and original source text/owner attribution or retained source experience"),
   "native-compositional-relations"=>(self.has_original_model_relations,"actual original current native compositional relation witness"),
   "same-raster-model-fusion"=>(crop&&self.original_enrolled_crop,"actual local original model crop and enrolled source model observation"),
   "cross-media-structure"=>(multiple&&(structure||self.has_original_text||actual_current_attribution),"distinct original source domains with original structural or text operands"),
   "cross-media-topology"=>(multiple&&structure&&scene.relations.values().any(|r|r.source_relation.contains("cross-media")||r.source_relation.contains("cross-source")||r.source_relation.contains("cross-format")),"actual admitted cross-source structural role correspondence"),
   "cross-media-proof"=>(multiple&&scene.relations.values().any(|r|r.source_relation.contains("cross-media")||r.source_relation.contains("cross-source")||r.source_relation.contains("cross-format")),"actual original source-scope role correspondence for native proof"),
   "crossmodal-relation-memory"=>(structure&&(multiple||temporal||prior("nativeCrossModalRelationalConceptReferences")||actual_current_attribution),"original structural relations with cross-source/temporal/attributed pattern evidence or retained relation concept"),
   "native-relational-learning"=>((structure||crop||self.has_original_appearance)&&(crop||temporal||actual_current_attribution||multiple||self.has_original_text||prior("actualNativeRelationalExperienceMemory")),"actual measured/source-attributed property role or original relation network; no dense-class or relation dependency for typed role properties"),
   "visual-definition-grounding"=>(!self.actual_artifact_pins.is_empty()&&!self.actual_raster_pins.is_empty()&&self.has_original_text,"actual original visual and selected document definition operands"),
   "same-raster-panels"=>(!self.actual_raster_pins.is_empty()&&structure&&(self.observed_panel_context||compare),"actual original framed/panel structure or qualified source comparison"),
   "lexical-glyph-reading"=>(self.has_glyph,"actual original pixel glyph sequence evidence"),
   "structural-glyph-grounding"=>(self.has_glyph&&structure,"actual glyph sequence with distinct original structural context"),
   "symbol-references"=>(self.has_glyph||self.has_original_text,"actual original printed, recognized or serialized source text"),
   "voice-revision"=>(self.provenance_source_roots.iter().any(|r|r.starts_with("reviewed-elysium-voice:")),"actual original same-lease voice observation"),
   "semantic-revision"=>(!scene.hypotheses.is_empty()||prior("nativeOriginalSourceSemanticContext"),"actual source propositions or retained semantic correction context"),
   "anchor-free-analogy"=>(structure&&(multiple||contextual||prior("actualNativeAnchorFreeStructuralAnalogyMemory")),"actual original relation structure and source meaning/reference or distinct-scope analogy"),
   "measured-semantic-learning"=>(!s.knowledge.rules.is_empty()&&(crop||self.has_original_appearance||structure),"original measured source property/structure and retained native semantic rules"),
   "visual-organization"=>(!self.actual_raster_pins.is_empty()&&(self.has_original_appearance||structure)&&contextual,"actual original visual appearance/structural evidence and native source context"),
   "native-concept-coherence"=>(actual_current_attribution||structure&&crop||prior("actualNativeSourceConceptGraphCoherenceMemory"),"actual independently attributed source-role evidence, local relational experience or retained graph concepts"),
   "native-explanation"=>(contextual&&(structure||self.has_original_appearance||self.has_original_text),"actual original relationship/appearance/text evidence for native contextual source explanation"),
   "sequence-context"=>(temporal||prior("nativeUnifiedSourceSequenceReferences"),"actual source temporal observations or retained temporal references"),
   "multimodal-context-revision"=>(temporal&&self.provenance_source_roots.iter().any(|r|r.starts_with("reviewed-elysium-voice:")||r.starts_with("reviewed-preview:")||r.starts_with("reviewed-audiovisual")),"actual original multimodal source clock/context"),
   _=>(true,"mandatory canonical source operation"),
  };
  self.receipts.push(json!({"actualNativeCanonicalSourceStage":step,"actualOriginalSourceOperandDependency":basis,"actualOriginalSourceOperandsAdmitted":needed,"actualNativeSourceStageActivated":needed,"unavailableInputDoesNotEstablishNegativeObservationOrCompetence":true}));needed
 }
 pub(super) fn receipt(&self)->Value{json!({"schema":"asterion.control.native-canonical-source-stage-agenda/1","actualAdmittedOriginalRasterCount":self.actual_raster_pins.len(),"actualAdmittedOriginalDocumentCount":self.actual_artifact_pins.len(),"actualAdmittedOriginalClockDomainCount":self.actual_clock_domains.len(),"actualAdmittedOriginalFeatureCropCount":self.original_crop_count,"actualSourceStageDependencyCoverage":self.receipts,"actualPrimarySourceAdmissionWorldInferenceAndProofUnaffected":true})}
}
