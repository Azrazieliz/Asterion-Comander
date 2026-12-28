//! One shared resource agenda for original-source cognition. The canonical
//! scene is always available to the caller. Optional specialized evidence
//! acquisition is selected by actual original observation families plus
//! acquired native clause operations/atoms and exact retained-reference
//! dependencies, not an English keyword checklist or a fixed mode.
use super::*;

#[derive(Clone,Copy,Debug,Eq,PartialEq,Ord,PartialOrd)]
pub(super) enum Stage{
 OpenConcept,SemanticPropositions,UnlabeledEvents,ConceptContinuity,EventPrinciples,
 LocalCounterfactual,ContextualHypotheses,WholeSceneTracks,CrossScale,ContourComposition,
 DirectHighResolution,TemporalSequence,SemanticArbitration,TaskOutcomes,ContextWorldState,
}
impl Stage{
 fn name(self)->&'static str{match self{
  Self::OpenConcept=>"native-open-source-concept-acquisition",Self::SemanticPropositions=>"original-attributed-source-proposition-acquisition",Self::UnlabeledEvents=>"original-unlabeled-source-event-relations",Self::ConceptContinuity=>"retained-source-concept-continuity",Self::EventPrinciples=>"source-relational-event-principles",Self::LocalCounterfactual=>"source-local-distributed-counterfactual-comparison",Self::ContextualHypotheses=>"source-contextual-hypothesis-solver",Self::WholeSceneTracks=>"original-temporal-role-scene-interpretations",Self::CrossScale=>"original-cross-scale-structure-meaning",Self::ContourComposition=>"actual-original-visible-contour-composition",Self::DirectHighResolution=>"actual-direct-original-resolution-role-meaning",Self::TemporalSequence=>"original-source-temporal-sequence",Self::SemanticArbitration=>"competing-source-semantic-arbitration",Self::TaskOutcomes=>"source-conditioned-task-outcomes",Self::ContextWorldState=>"retained-source-contextual-state",
 }}
}
#[derive(Clone)]
struct Decision{stage:Stage,evidence:bool,demand:bool,reason:&'static str,weight:u64,work:u64,executed:bool}
pub(super) struct Agenda{decisions:Vec<Decision>,pub primary_grant:Value,actual_ops:BTreeSet<String>,native_predicates:BTreeSet<String>,native_clause_intent_revalidated:bool,source_observation_families:BTreeSet<String>,source_count:usize,primary_work:u64}
fn has_any(values:&BTreeSet<String>,f:impl Fn(&str)->bool)->bool{values.iter().any(|id|f(id))}
fn actual_native_intent(s:&Interaction,objective:&str,prepared:&Value)->(BTreeSet<String>,BTreeSet<String>,bool,bool){
 let valid=prepared["schema"]=="asterion.control.prepared-original-native-source-goal-scopes/1"&&prepared["actualOriginalObjectiveSource"]==s.source&&prepared["actualOriginalObjectiveSha256"]==asterion_store::persistence::hash(objective.as_bytes());
 let mut ops=BTreeSet::<String>::new();let mut predicates=BTreeSet::<String>::new();let mut query=false;
 if valid{for row in prepared["actualOriginalSourceNativeClauseScopes"].as_array().into_iter().flatten(){
   let span=&row["actualOriginalObjectiveSpan"];let (Some(a),Some(b),Some(text))=(span[0].as_u64().and_then(|x|usize::try_from(x).ok()),span[1].as_u64().and_then(|x|usize::try_from(x).ok()),row["actualOriginalObjectiveClause"].as_str())else{continue;};
   if objective.get(a..b)!=Some(text)||row["actualOriginalObjectiveClauseSha256"]!=asterion_store::persistence::hash(text.as_bytes())||row["actualOriginalNegativeDirective"]==true{continue;}
   for op in row["actualNativeOperationCandidateWitnesses"].as_array().into_iter().flatten(){if let Some(id)=op["operationId"].as_str(){if op["actualOriginalNativeOperationWitnesses"].as_array().is_some_and(|x|!x.is_empty()){ops.insert(id.into());}}}
   for op in row["actualProvisionalOriginalSourceOperationCandidates"].as_array().into_iter().flatten(){let reading=&op["actualNativeOperationReading"];if let Some(id)=reading["operationId"].as_str(){if reading["originalAcquiredRoleWitnesses"].as_array().into_iter().flatten().any(|w|w["sharedOriginalLexicalConceptIds"].as_array().is_some_and(|v|!v.is_empty())||w["conditionalTaxonomicOperationCandidateOnly"]==true&&w["actualOriginalLexicalHierarchyPath"].as_array().is_some_and(|v|!v.is_empty())){ops.insert(id.into());}}}
   let meaning=&row["actualOriginalNativeClauseMeaning"];query|=meaning["act"].as_str().is_some_and(|a|a.contains("query"));predicates.extend(meaning["atoms"].as_array().into_iter().flatten().filter_map(|a|a["predicate"].as_str()).map(str::to_owned));
 }}
 if s.text==objective{query|=s.meaning["act"].as_str().is_some_and(|a|a.contains("query"));predicates.extend(s.meaning["atoms"].as_array().into_iter().flatten().filter_map(|a|a["predicate"].as_str()).map(str::to_owned));}
 (ops,predicates,valid,query)
}
impl Agenda{
 pub(super) fn plan(s:&Interaction,g:&Graph,objective:&str,prepared:&Value,goal:&Value,grant:&Value,extended:bool)->Self{
  let (ops,predicates,valid,query)=actual_native_intent(s,objective,prepared);
  let source_families=g.nodes.values().flat_map(|node|node.measurements.iter()).filter_map(|m|m["kind"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
  let kinds=|k:&str|source_families.contains(k);let raster_pins=g.nodes.values().flat_map(|node|node.measurements.iter()).filter_map(|m|m["actualOriginalRasterSha256"].as_str()).collect::<BTreeSet<_>>();
  let source_count=raster_pins.len().max(usize::from(!g.source_roots.is_empty()));
  let source_text=g.nodes.values().any(|n|n.labels.iter().any(|l|matches!(l.kind.as_str(),"original-document-text-geometry"|"original-document-reference-text-context"|"native-source-recording-visual-text-recognition-hypothesis")||l.kind.starts_with("exact-original-selected-pdf-text")));
  let role_tracks=kinds("actual-original-source-role-semantic-and-geometry-context");
  let cross_scale=kinds("actual-original-cross-scale-source-scene-grouping");
  let contour=kinds("actual-original-source-visible-contour-completion-comparison")||kinds("actual-original-joint-visible-layer-order-context");
  let highres=kinds("conditional-direct-original-highres-role-structure-continuity");
  let observed_temporal=role_tracks||kinds("source-supported-temporal-interval")||kinds("source-presentation-time-interval-us")||kinds("actual-original-visual-source-projected-event-transition");
  let memory_reference=!s.discourse["sourcePerceptualConceptContinuity"].is_null()||!s.discourse["actualQualifiedOpenSourceConceptReferences"].is_null();
  let semantic_prior=!s.discourse["sourcePerceptualSemanticRelationReferences"].is_null();
  let event_prior=!s.discourse["sourceUnlabeledRelationRuleReferences"].is_null();
  let state_prior=!s.discourse["sourceBoundContextualStateReferences"].is_null();
  let acquisition=s.discourse["actualNativeVisualConceptIntent"]["actualOriginalRequestSha256"]==asterion_store::persistence::hash(objective.as_bytes())&&s.discourse["actualNativeVisualConceptIntent"]["actualOriginalSource"]==s.source&&s.discourse["actualNativeVisualConceptIntent"]["actualAcquisitionIntentEstablished"]==true;
  let reference_intent=s.discourse["actualNativeVisualConceptIntent"]["actualOriginalRequestSha256"]==asterion_store::persistence::hash(objective.as_bytes())&&s.discourse["actualNativeVisualConceptIntent"]["actualOriginalSource"]==s.source&&s.discourse["actualNativeVisualConceptIntent"]["actualReferenceIntentEstablished"]==true;
  let broad=ops.contains("source-overview")||ops.contains("source-meaning-and-uncertainty")||ops.contains("source-contextual-explanation")||query&&ops.is_empty()&&predicates.is_empty();
  let relation=ops.contains("directed-source-connection")||ops.contains("source-topological-consequence")||ops.contains("nested-source-organization")||has_any(&predicates,|p|p.contains("relation")||p.contains("connection")||p.contains("part")||p.contains("contain")||p.contains("event_argument"));
  let compare=ops.contains("source-group-comparison")||has_any(&predicates,|p|p.contains("compare")||p.contains("same_as")||p.contains("difference"));
  let temporal=has_any(&predicates,|p|p.starts_with("event_")||p.contains("before")||p.contains("after")||p.contains("duration")||p.contains("temporal")||p.contains("transition"));
  let consequence=ops.contains("source-topological-consequence")||ops.contains("source-native-counterfactual")||has_any(&predicates,|p|p.contains("cause")||p.contains("counterfactual")||p.contains("depends"));
  let hierarchy=ops.contains("nested-source-organization")||ops.contains("source-dimensional-measurement")||ops.contains("outside-source-boundary");
  let obligations=goal["independentVisualGoalEvidenceObligations"]["sourceDerivedEvaluationObligations"].as_array().is_some_and(|v|!v.is_empty());
  let explicit_context=reference_intent||acquisition||compare||temporal||consequence||relation||broad;
  let mut decisions=Vec::<Decision>::new();let mut add=|stage,evidence,demand,reason,weight|decisions.push(Decision{stage,evidence,demand,reason,weight,work:0,executed:false});
  add(Stage::OpenConcept,!g.nodes.is_empty()&&(source_count>1||memory_reference||acquisition||reference_intent),acquisition||reference_intent||memory_reference&&explicit_context||source_count>1&&(compare||broad),"new original-source concept recurrence or exact retained concept-reference dependence",3);
  add(Stage::SemanticPropositions,source_text||semantic_prior,source_text&&(query||broad||relation||compare||temporal||consequence||hierarchy||acquisition)||semantic_prior&&explicit_context,"actual original attributed text or retained semantic proposition correspondence",3);
  add(Stage::UnlabeledEvents,role_tracks&&(observed_temporal||event_prior),temporal||relation||consequence||broad||event_prior&&reference_intent||acquisition,"actual original temporal role-track observations or retained event concept",2);
  if extended{
   add(Stage::ConceptContinuity,!g.nodes.is_empty()&&(source_count>1||memory_reference||role_tracks),reference_intent||compare||memory_reference&&explicit_context||role_tracks&&(broad||temporal||relation),"original multi-source role recurrence and retained reference context",2);
   add(Stage::EventPrinciples,role_tracks||event_prior,temporal||consequence||acquisition,"actual original temporal event relation evidence or retained relational principle",1);
   add(Stage::LocalCounterfactual,observed_temporal||kinds("actual-original-source-visibility-and-image-plane-registration"),consequence,"original state-change evidence for acquired consequence/counterfactual intent",2);
   add(Stage::ContextualHypotheses,obligations||memory_reference||source_count>1,obligations||compare||acquisition||reference_intent,"independent source obligation or competing cross-source/retained role interpretation",1);
   add(Stage::WholeSceneTracks,role_tracks,broad||temporal||relation||compare,"actual multiple temporal role observations for source scene interpretation",2);
   add(Stage::CrossScale,cross_scale,broad||hierarchy||compare||relation,"actual original nested cross-scale structure relevant to native source reasoning",1);
   add(Stage::ContourComposition,contour,broad||hierarchy||relation||consequence,"actual original visible contour completion comparison",1);
   add(Stage::DirectHighResolution,highres,broad||temporal||compare||relation,"actual original high-resolution role structure continuity",1);
   add(Stage::TemporalSequence,role_tracks,temporal||broad||compare||consequence,"original role-track sequence and qualified temporal/scene intent",2);
   add(Stage::SemanticArbitration,source_count>1||role_tracks||memory_reference||semantic_prior,broad||compare||consequence||acquisition,"possible cross-source or retained semantic interpretations; canonical joint solver remains primary",2);
   add(Stage::TaskOutcomes,obligations,obligations,"independent original source-derived evaluation obligations",1);
   add(Stage::ContextWorldState,memory_reference||state_prior||role_tracks,reference_intent||compare||temporal||state_prior&&broad,"actual retained or temporally corresponding source context",1);
  }
  let full_work=grant["work"].as_u64().unwrap_or(10000);let weight=decisions.iter().filter(|d|d.evidence&&d.demand).map(|d|d.weight).sum::<u64>();
  let optional=if weight==0{0}else if acquisition{full_work*2/5}else{full_work/4};
  let mut assigned=0u64;for d in &mut decisions{if d.evidence&&d.demand&&weight>0{d.work=optional.saturating_mul(d.weight)/weight;assigned=assigned.saturating_add(d.work);}}
  let mut primary=grant.clone();let primary_work=full_work.saturating_sub(assigned);primary["work"]=json!(primary_work);
  Self{decisions,primary_grant:primary,actual_ops:ops,native_predicates:predicates,native_clause_intent_revalidated:valid,source_observation_families:source_families,source_count,primary_work}
 }
 pub(super) fn stage(&mut self,step:Stage,grant:&Value)->Option<Value>{
  let d=self.decisions.iter_mut().find(|r|r.stage==step)?;if !d.evidence||!d.demand||d.work==0{return None;}d.executed=true;let mut local=grant.clone();local["work"]=json!(d.work);Some(local)
 }
 pub(super) fn receipt(&self)->Value{
  json!({"schema":"asterion.control.native-original-source-analysis-agenda/1","actualOriginalNativeClauseIntentRevalidated":self.native_clause_intent_revalidated,"actualAcquiredOriginalNativeSourceOperations":self.actual_ops,"actualOriginalNativeGoalPredicateInventory":self.native_predicates,"actualOriginalSourceObservationFamilyInventory":self.source_observation_families,"actualDistinctOriginalRasterSourceCount":self.source_count,"actualCanonicalScenePrimaryWork":self.primary_work,"actualNativeSourceAnalysisDependencyCoverage":self.decisions.iter().map(|d|json!({"actualOriginalSourceAnalysis":d.stage.name(),"actualOriginalEvidenceDependencyPresent":d.evidence,"actualNativeIntentOrReferenceDependencyRelevant":d.demand,"actualOriginalActivationBasis":d.reason,"actualAssignedStageWork":d.work,"actualSourceAnalysisActivated":d.executed,"actualSourceAnalysisCoverageStatus":if d.executed{"activated-with-original-resource-lease"}else if !d.evidence{"original-evidence-not-present"}else if !d.demand{"no-independent-native-goal-or-reference-dependency"}else{"resource-deferred"},"notExecutedDoesNotEstablishNegativeObservationOrCompetence":true})).collect::<Vec<_>>(),"actualCanonicalSourceAnalysisAlwaysRetained":true,"actualOptionalSourceAcquisitionNotAContentOrCapabilityRestriction":true})
 }
}
