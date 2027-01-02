//! Natural-language interaction with one shared semantic working context.
//! Acquired speech acts select computations through typed meaning, not text
//! keywords. All durable storage, source selection and effects remain host-owned.
use super::{language,planning,semantic};
use semantic::{Atom,Bindings,Epistemic,Fact,Interval,ReasonState,Rule};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};

#[path="workspace/query.rs"] pub mod query;
#[path="workspace/dialogue.rs"] mod dialogue;
#[path="workspace/exact_result_transport.rs"] mod exact_result_transport;
#[path="workspace/open_dialogue.rs"] mod open_dialogue;
#[path="workspace/social_act.rs"] mod social_act;
#[path="workspace/visual_topology.rs"] mod visual_topology;
#[path="workspace/visual_chart.rs"] mod visual_chart;
#[path="workspace/source_visual_proof_transfer.rs"] mod source_visual_proof_transfer;
#[path="workspace/visual_line_series.rs"] mod visual_line_series;
#[path="workspace/document_plot_reasoning.rs"] mod document_plot_reasoning;
#[path="workspace/visual_scene_dialogue.rs"] mod visual_scene_dialogue;
#[path="workspace/visual_table_dialogue.rs"] mod visual_table_dialogue;
#[path="workspace/visual_context_graph.rs"] mod visual_context_graph;
#[path="workspace/visual_goal_evaluation.rs"] mod visual_goal_evaluation;
#[path="workspace/visual_scene_motion_dialogue.rs"] mod visual_scene_motion_dialogue;
#[path="workspace/stereo_depth_dialogue.rs"] mod stereo_depth_dialogue;
#[path="workspace/source_layering_dialogue.rs"] mod source_layering_dialogue;
#[path="workspace/source_preview_text_dialogue.rs"] mod source_preview_text_dialogue;
#[path="workspace/source_screen_tracking_dialogue.rs"] mod source_screen_tracking_dialogue;
#[path="workspace/source_preview_current_dialogue.rs"] mod source_preview_current_dialogue;
#[path="workspace/source_preview_continuity_dialogue.rs"] mod source_preview_continuity_dialogue;
#[path="workspace/source_conditioned_task_outcomes.rs"] mod source_conditioned_task_outcomes;
#[path="workspace/source_preview_region_delta.rs"] mod source_preview_region_delta;
#[path="workspace/source_elysium_av_context.rs"] mod source_elysium_av_context;
#[path="workspace/source_native_voice_revision.rs"] mod source_native_voice_revision;
#[path="workspace/source_auditory_scene_admission.rs"] mod source_auditory_scene_admission;
#[path="workspace/source_speech_expression.rs"] mod source_speech_expression;
#[path="workspace/source_presence_state.rs"] mod source_presence_state;
#[path="workspace/source_elysium_event_timeline.rs"] mod source_elysium_event_timeline;
#[path="workspace/source_tracking_semantic_association.rs"] mod source_tracking_semantic_association;
#[path="workspace/source_recording_speech_dialogue.rs"] mod source_recording_speech_dialogue;
#[path="workspace/source_multimodal_goal_synthesis.rs"] mod source_multimodal_goal_synthesis;
#[path="workspace/source_visual_joint_constraint_binding.rs"] mod source_visual_joint_constraint_binding;
#[path="workspace/semantic_visual_scene_dialogue.rs"] mod semantic_visual_scene_dialogue;
#[path="workspace/visual_interface_feedback.rs"] mod visual_interface_feedback;
#[path="workspace/visual_output_dialogue.rs"] mod visual_output_dialogue;
#[path="workspace/event_comparison.rs"] mod event_comparison;
#[path="workspace/screen_scene.rs"] mod screen_scene;
#[path="workspace/adaptation.rs"] mod adaptation;
#[path="workspace/context_model.rs"] mod context_model;
#[path="workspace/calls.rs"] mod calls;
#[path="workspace/calculation.rs"] mod calculation;
#[path="workspace/equations.rs"] mod equations;
#[path="workspace/evidence.rs"] mod evidence;
#[path="workspace/lexical_context.rs"] mod lexical_context;
#[path="workspace/goal_input.rs"] mod goal_input;
#[path="workspace/concept_input.rs"] mod concept_input;
#[path="workspace/work_results.rs"] mod work_results;
#[path="workspace/selection.rs"] mod selection;
#[path="workspace/compound.rs"] mod compound;
#[path="workspace/semantic_choice.rs"] mod semantic_choice;
#[path="workspace/meaning_context.rs"] mod meaning_context;
#[path="workspace/meaning_frontier.rs"] mod meaning_frontier;
#[path="workspace/binary_meaning.rs"] mod binary_meaning;
#[path="workspace/formal_discourse.rs"] mod formal_discourse;
#[path="workspace/joint_meaning.rs"] mod joint_meaning;
#[path="workspace/product_dialogue.rs"] mod product_dialogue;
#[path="workspace/integration_dialogue.rs"] mod integration_dialogue;
#[path="workspace/source_document_authoring.rs"] mod source_document_authoring;
#[path="workspace/observed_relational_dialogue.rs"] mod observed_relational_dialogue;
#[path="workspace/project_source_method_dialogue.rs"] mod project_source_method_dialogue;
#[path="workspace/native_skill_dialogue.rs"] mod native_skill_dialogue;
#[path="workspace/project_competence_dialogue.rs"] mod project_competence_dialogue;
#[path="workspace/autonomous_goal_dialogue.rs"] mod autonomous_goal_dialogue;
#[path="workspace/goal_learning_profile.rs"] mod goal_learning_profile;
#[path="workspace/continual_memory.rs"] mod continual_memory;
#[path="workspace/hybrid_workflow_dialogue.rs"] mod hybrid_workflow_dialogue;
#[path="workspace/research_explanatory_dialogue.rs"] mod research_explanatory_dialogue;
#[path="workspace/document_question_dialogue.rs"] mod document_question_dialogue;
#[path="workspace/research_source_dialogue.rs"] mod research_source_dialogue;
pub fn source_synthesis_work(q:&Value,c:&AtomicBool)->Result<Value,String>{research_source_dialogue::work(q,c)}
#[path="workspace/project_research_transfer.rs"] mod project_research_transfer;
#[path="workspace/research_cohort_partition.rs"] mod research_cohort_partition;
#[path="workspace/project_relational_knowledge_dialogue.rs"] mod project_relational_knowledge_dialogue;
#[path="workspace/operational_self_dialogue.rs"] mod operational_self_dialogue;
#[path="workspace/visual_page_translation.rs"] mod visual_page_translation;
#[path="workspace/visual_augmentation.rs"] mod visual_augmentation;
#[path="workspace/visual_source_atlas.rs"] mod visual_source_atlas;
#[path="workspace/semantic_scene_creation.rs"] mod semantic_scene_creation;
#[path="workspace/semantic_publication.rs"] mod semantic_publication;
#[path="workspace/visual_artifact_dialogue.rs"] mod visual_artifact_dialogue;
#[path="workspace/visual_render_review.rs"] mod visual_render_review;
#[path="workspace/visual_semantic_discourse.rs"] mod visual_semantic_discourse;
#[path="workspace/visual_relation_reasoning.rs"] mod visual_relation_reasoning;
#[path="workspace/visual_practical_context.rs"] mod visual_practical_context;
#[path="workspace/visual_artistic_understanding.rs"] mod visual_artistic_understanding;
#[path="workspace/visual_long_context_synthesis.rs"] mod visual_long_context_synthesis;
#[path="workspace/source_role_scene_semantics.rs"] mod source_role_scene_semantics;
#[path="workspace/source_part_object_representation.rs"] mod source_part_object_representation;
#[path="workspace/source_relational_event_principles.rs"] mod source_relational_event_principles;
#[path="workspace/source_static_object_structure.rs"] mod source_static_object_structure;
#[path="workspace/research_compare.rs"] mod research_compare;
#[path="workspace/original_construction.rs"] mod original_construction;
#[path="workspace/learned_dialogue.rs"] mod learned_dialogue;
#[path="workspace/paraphrase_feedback.rs"] mod paraphrase_feedback;
#[path="workspace/objective_understanding.rs"] mod objective_understanding;

const SCHEMA:&str="asterion.control.interaction/1";
const LEARNED_CONTEXT:&str="native-context-model/1";
const SOURCE_REFERENCE:&str="exact-source-reference/1";
fn read_only_context(meaning:&Value)->bool{matches!(meaning["composition"].as_str(),Some(LEARNED_CONTEXT|SOURCE_REFERENCE|"assessed-paraphrase-candidate/1"|"independently-learned-semantic-frame/1"|"acquired-compound-goal/1"|"owner-selected-acquired-meaning/1"|"asterion.control.reviewed-historical-owner-recall/1"))}
#[derive(Clone,Debug,Serialize,Deserialize,Default)]
struct CapabilityExperience{invocations:u64,work:u64,resolved:u64,unresolved:u64,last_gap:Value,#[serde(default)] local_partial_results:u64,#[serde(default)] objective_fulfilled:u64,#[serde(default)] objective_not_fulfilled:u64,#[serde(default)] dependencies:BTreeSet<String>,#[serde(default,skip_serializing_if="BTreeMap::is_empty")] source_agenda_profiles:BTreeMap<String,source_agenda::ProfileStats>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Interaction{
    schema:String,id:String,text:String,language:String,source:String,model:Value,
    knowledge:ReasonState,operators:Vec<planning::Operator>,phase:String,
    #[serde(default)] discourse:Value,
    #[serde(default)] source_text_origin_offset:u64,
    #[serde(default,skip_serializing_if="Option::is_none")] executive:Option<objective_executive::Executive>,
    #[serde(default,skip_serializing_if="Value::is_null")] project_intent_continuity:Value,
    #[serde(default,skip_serializing_if="Value::is_null")] project_competence_catalog:Value,
    #[serde(default,skip_serializing_if="Value::is_null")] compound:Value,
    #[serde(default)] learning:adaptation::Learning,
    #[serde(default,skip_serializing_if="Option::is_none")] context_feedback_parent:Option<String>,
    #[serde(default,skip_serializing_if="Value::is_null")] context_learning_receipt:Value,
    #[serde(default,skip_serializing_if="Value::is_null")] paraphrase_receipt:Value,
    #[serde(default,skip_serializing_if="Option::is_none")] paraphrase_parent:Option<String>,
    #[serde(default,skip_serializing_if="Value::is_null")] objective_catalog:Value,
    #[serde(default,skip_serializing_if="Value::is_null")] integration_catalog:Value,
    #[serde(default)] objective_analysis_authorized:bool,
    #[serde(default,skip_serializing_if="Value::is_null")] objective_analysis:Value,
    #[serde(default,skip_serializing_if="Option::is_none")] objective_parent:Option<String>,
    #[serde(default,skip_serializing_if="Value::is_null")] learned_dialogue:Value,
    pending:Option<Value>,meaning:Value,interpretations:Value,answers:Value,
    response_meanings:Vec<Value>,response_index:usize,responses:Vec<Value>,
    plan:Value,#[serde(default)] capability_plans:Value,blocker:Value,turn:u64,total_work:u64,
    experiences:BTreeMap<String,CapabilityExperience>,input_bindings:BTreeMap<String,String>,time:Option<i64>,revision_receipt:Value,
    #[serde(default)] context_revisions:BTreeSet<String>,#[serde(default)] latest_context_revision:String,
    #[serde(default,skip_serializing_if="evidence::Evidence::is_empty")] evidence:evidence::Evidence,
    #[serde(default,skip_serializing_if="Option::is_none")] image_projection:Option<String>,
    #[serde(default,skip_serializing_if="Option::is_none")] document_semantic_cursor:Option<Value>,
    #[serde(default,skip_serializing_if="Option::is_none")] document_query_proof:Option<document_native_query_proof::Cursor>,
    #[serde(default)] document_preliminary_scope_attempted:bool,
    #[serde(skip)] model_wire_extent:std::sync::OnceLock<u64>,
    #[serde(skip)] meaning_memory_grant:u64,
    #[serde(skip)] exact_host_context_validation_reused:bool,
    #[serde(skip)] live_acoustic_source:Value,
    #[serde(skip)] acoustic_context_preview_roots:BTreeSet<String>,
    #[serde(skip)] acoustic_context_preview_project:Option<String>,
}
#[path="workspace/source_requested_operation.rs"] mod source_requested_operation;
#[path="workspace/live_ordinary_voice_source.rs"] mod live_ordinary_voice_source;
#[path="workspace/live_acoustic_context.rs"] mod live_acoustic_context;
pub use live_acoustic_context::observe_candidate;
#[path="workspace/objective_executive.rs"] mod objective_executive;
#[path="workspace/ordinary_goal_outcome.rs"] pub mod ordinary_goal_outcome;
#[path="workspace/document_native_query_proof.rs"] mod document_native_query_proof;
#[path="workspace/source_agenda.rs"] mod source_agenda;
#[path="workspace/source_activity_lifecycle_context.rs"] mod source_activity_lifecycle_context;
#[path="workspace/document_foreign_query.rs"] mod document_foreign_query;
#[path="workspace/document_native_attempt_cache.rs"] mod document_native_attempt_cache;
#[path="workspace/source_document_native_relation.rs"] mod source_document_native_relation;
#[path="workspace/source_rule_dialogue.rs"] mod source_rule_dialogue;
#[path="workspace/source_event_proof.rs"] mod source_event_proof;
#[path="workspace/source_document_attributed_scope.rs"] mod source_document_attributed_scope;
/// Ordinary source recall consumes the same native parsed role graph that
/// forms later experience records. The structured literal, if any, remains
/// exact original data rather than another spoken clause. This operation
/// does not execute selected memory or assert a fact.
pub fn typed_retrieval_parse(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let original=q["text"].as_str().ok_or("E_SCOPE: exact retrieval source")?;let linguistic=source_requested_operation::linguistic_source_text(original);let mut parsed=if linguistic==original{language::execute_cancelable(q,c)?}else{let mut query=q.clone();query["text"]=json!(linguistic);language::execute_cancelable(&query,c)?};
 let projection=continual_memory::typed_retrieval_projection(original,linguistic,&q["model"]["revision"],&parsed)?;
 if !projection.is_null(){parsed["actualValueFreeRetrievalProjection"]=projection;}
 if let Some(receipt)=source_requested_operation::structured_literal_receipt(original){parsed["actualOriginalRetrievalStructuredLiteralSource"]=receipt;parsed["actualRetrievalParseIsNotCompleteOriginalObjective"]=json!(true);}
 Ok(parsed)
}
pub fn original_foreign_document_query(q:&Value,c:&AtomicBool)->Result<Value,String>{document_foreign_query::acquire(q,c)}
#[path="workspace/cursor_cache.rs"] mod cursor_cache;
#[path="workspace/host_context_validation_cache.rs"] mod host_context_validation_cache;
pub fn open_source_packet_lease(lease:&str)->bool{evidence::open_packet_scope(lease)}
pub fn source_packet_lease_current(lease:&str)->bool{evidence::packet_scope_current(lease)}
pub fn source_packet_lease_generation(lease:&str)->Option<u64>{evidence::packet_scope_generation(lease)}
pub fn source_packet_root_current(lease:&str,generation:u64,root:&str)->bool{evidence::packet_source_allowed(lease,generation,root)}
pub fn retire_source_packet_roots(lease:&str,expected:u64,removed:&BTreeSet<String>)->Option<u64>{
 let generation=evidence::retire_packet_roots(lease,expected,removed)?;
 // Derived scene and raw transport caches are not proof continuity. Clear
 // their obsolete generation; unaffected exact source allocations can
 // still be remapped and the native semantic graph is independently pruned.
 visual_context_graph::retire_source_lease(lease);super::source_visual_objective::retire_ephemeral_raster_scope(lease);super::source_live_observation_demand::retire_contract(lease);Some(generation)
}

pub fn retire_source_packet_lease(lease:&str)->bool{let retired=evidence::retire_packet_scope(lease);visual_context_graph::retire_source_lease(lease);super::source_visual_objective::retire_ephemeral_raster_scope(lease);retired}
pub fn retire_host_continuations(request:&str){cursor_cache::retire(request);host_context_validation_cache::retire(request);control_language_structure::joint_structure::clear_host_continuation_cache();}
pub use control_cognitive_execution_core::wire_extent::{serialized_extent,json_wire_extent,json_rows_wire_extent};
/// Repeated native phase admission measures immutable model/source/proof
/// state only when that actual state changes. The remaining small mutable
/// fields retain exact streamed byte accounting. Accounting sums each
/// serialized field and a conservative UTF-8 property-name/object envelope;
/// counting omitted/default fields overestimates the actual wire extent.
pub(super) fn interaction_admission_extent(s:&Interaction)->Result<u64,String>{
    let model=if let Some(bytes)=s.model_wire_extent.get(){*bytes}else{let bytes=json_wire_extent(&s.model);let _=s.model_wire_extent.set(bytes);bytes};
    let mut total=model.saturating_add(s.knowledge.exact_wire_extent()?).saturating_add(s.evidence.admission_extent()?).saturating_add(4096);
    macro_rules! field{($($x:ident),+)=>{$(total=total.saturating_add(serialized_extent(&s.$x)?);)+};}
    macro_rules! value_field{($($x:ident),+)=>{$(total=total.saturating_add(json_wire_extent(&s.$x));)+};}
    field!(schema,id,text,language,source,operators,phase,source_text_origin_offset,learning,context_feedback_parent,paraphrase_parent,objective_analysis_authorized,
      objective_parent,response_index,turn,total_work,experiences,input_bindings,time,context_revisions,latest_context_revision,image_projection,document_query_proof,document_preliminary_scope_attempted,learned_dialogue);
    value_field!(discourse,project_intent_continuity,project_competence_catalog,compound,context_learning_receipt,paraphrase_receipt,objective_catalog,integration_catalog,
      objective_analysis,meaning,interpretations,answers,plan,capability_plans,blocker,revision_receipt);
    for value in [&s.pending,&s.document_semantic_cursor]{total=total.saturating_add(value.as_ref().map(json_wire_extent).unwrap_or(4));}
    total=total.saturating_add(json_rows_wire_extent(&s.response_meanings)).saturating_add(json_rows_wire_extent(&s.responses));
    total=total.saturating_add(match &s.executive{Some(v)=>v.admission_extent()?,None=>4});
    Ok(total)
}
fn encode<T:Serialize>(v:&T)->Result<Value,String>{serde_json::to_value(v).map_err(|e|e.to_string())}
// Deserialize owned native values from the existing borrowed JSON tree.
// This preserves serde validation but avoids copying entire source packets
// and checkpoints before each typed conversion.
fn decode<T:serde::de::DeserializeOwned>(v:&Value,name:&str)->Result<T,String>{T::deserialize(v).map_err(|e|format!("E_TYPE: {name}: {e}"))}
fn digest(domain:&str,v:&Value)->Result<String,String>{asterion_store::operative::digest(domain,v).map_err(|e|e.to_string())}
fn nonempty(q:&Value,key:&str)->Result<String,String>{q[key].as_str().filter(|s|!s.is_empty()).map(str::to_owned).ok_or_else(||format!("E_INPUT: nonempty {key}"))}
fn seal(s:&Interaction)->Result<Value,String>{
    let v=encode(s)?;let pin=digest("control.interaction.checkpoint",&v)?;
    // The exact object already exists and has been hashed. Do not build
    // another deep copy through serde's json! macro before wire encoding.
    Ok(Value::Object(serde_json::Map::from_iter([("value".into(),v),("digest".into(),Value::String(pin))])))
}
fn input_hash(value:&Value)->Result<String,String>{digest("control.interaction.input",value)}
fn validate_resumed_interaction(s:Interaction,q:&Value,host_resident:bool)->Result<Interaction,String>{
        if s.schema!=SCHEMA||!objective_executive::valid(&s)||!document_native_query_proof::valid(&s,host_resident)?||(s.phase=="document-semantic-pending"&&s.document_semantic_cursor.is_none())||!compound::valid(&s)||!open_dialogue::mixed_execution_valid(&s)||!s.evidence.valid_cursor()||s.response_index>s.response_meanings.len()||!matches!(s.phase.as_str(),"source-composed-proof"|"source-structural-analogy"|"source-structural-analogy-inference"|"evidence-acquire"|"document-semantic-pending"|"document-original-query-proof"|"semantic-publication"|"visual-page-translation"|"parse"|"parse-native"|"cross-context-correction-resolve"|"typed-source-query-evaluate"|"source-owner-definition-evaluate"|"source-context-contrast"|"source-proposition-proof"|"source-revision-impact"|"adapt"|"context-adapt"|"joint-context-adapt"|"joint-source-adapt"|"paraphrase-adapt"|"paraphrase-parse"|"objective-understand"|"joint-discourse-acquire"|"mixed-source-acquire"|"original-native-construction"|"learned-native-conversation"|"original-native-program-execution"|"native-computation-skill-execution"|"project-competence-workflow"|"source-goal-dependency-search"|"conversation-sequence"|"integration-document-report"|"research-claim-comparison"|"source-grounded-research-synthesis"|"original-native-acquisition"|"formal"|"translate"|"linguistic-investigate"|"linguistic-ground"|"linguistic-goal-ground"|"concept-catalog"|"grounded-concept"|"grounded-composition"|"grounded-goal"|"counterfactual"|"causal-evaluate"|"interpret"|"reason"|"verify"|"answer"|"answer-reviewed-source"|"semantic-discourse-realize"|"multilingual-event-realize"|"native-source-morphological-realize"|"compound-context-recover"|"formulate"|"explain"|"investigate"|"analogical-investigate"|"plan"|"regress"|"reviewed-prerequisite-admission"|"realize"|"done"|"blocked"|"awaiting-action"|"deleted"){
            return Err("E_REVISION: interaction checkpoint shape".into());
        }
        for key in ["text","sourceId","language","objectiveId","time","model","knowledge","facts","rules","operators","selfModel","discourse","nativeLearning","reviewedSources","objectiveCatalog","integrationCatalog","objectiveAnalysisAuthorized","projectIntentContinuity","projectCompetenceCatalog","sourceTextOriginOffset","sourcePacketLease","speechSourceLanguageHint","nativeConversationModel"]{
            if let Some(value)=q.get(key){if s.input_bindings.get(key)!=Some(&input_hash(value)?){return Err(format!("E_REVISION: interaction {key} changed while resuming"));}}
        }
    // The local native cursor is a moved working object previously emitted
    // by this process, bound to the exact host/source/checkpoint token.
    // Serialized/imported checkpoints still receive the full index replay.
    if !host_resident{s.knowledge.validate_resume()?;}Ok(s)
}
fn open(q:&Value,cancel:&AtomicBool)->Result<Interaction,String>{
    if q.get("checkpointReference").is_some(){return validate_resumed_interaction(cursor_cache::take(q)?,q,true);}
    if let Some(cp)=q.get("checkpoint"){
        if cp["digest"]!=digest("control.interaction.checkpoint",&cp["value"])?{return Err("E_INTEGRITY: interaction checkpoint".into());}
        return validate_resumed_interaction(decode(&cp["value"],"interaction checkpoint")?,q,false);
    }
    let text=nonempty(q,"text")?;let source=nonempty(q,"sourceId")?;
    let language=q.get("language").map(|v|v.as_str().filter(|s|!s.is_empty()).map(str::to_owned).ok_or("E_TYPE: language")).transpose()?.unwrap_or_else(||"en".into());
    let time=q.get("time").map(|v|if v.is_null(){Ok(None)}else{v.as_i64().map(Some).ok_or("E_TYPE: exact interaction time")}).transpose()?.flatten();
    let model=if let Some(model)=q.get("model"){model.clone()}else{language::execute_cancelable(&json!({"operation":"cognition.language.bootstrap"}),cancel)?["model"].clone()};
    let mut exact_host_context_validation_reused=false;let knowledge=if let Some(k)=q.get("knowledge"){let state:ReasonState=decode(k,"host-owned semantic context")?;exact_host_context_validation_reused=host_context_validation_cache::known(k,q["cacheContinuation"]==true);if !exact_host_context_validation_reused{state.validate_resume()?;}state}
        else{ReasonState::new(decode(q.get("facts").unwrap_or(&json!([])),"facts")?,decode(q.get("rules").unwrap_or(&json!([])),"rules")?)?};
    let mut operators:Vec<planning::Operator>=decode(q.get("operators").unwrap_or(&json!([])),"acquired transitions")?;
    for op in &operators{planning::validate_operator(op)?;}
    let experiences=q.get("selfModel").map(|v|decode(v,"capability experiences")).transpose()?.unwrap_or_default();
    let id=q.get("objectiveId").map(|v|v.as_str().filter(|s|!s.is_empty()).map(str::to_owned).ok_or("E_TYPE: objectiveId")).transpose()?
        .unwrap_or(digest("control.interaction.objective",&json!({"source":source,"text":text}))?);
    let mut discourse=q.get("discourse").cloned().unwrap_or(Value::Null);
    let source_text_origin_offset=q.get("sourceTextOriginOffset").map(|v|v.as_u64().ok_or("E_TYPE: source text origin offset")).transpose()?.unwrap_or(0);
    let project_intent_continuity=dialogue::project_intent_projection(q.get("projectIntentContinuity"))?;
    let project_competence_catalog=q["projectCompetenceCatalog"].clone();
    if !project_competence_catalog.is_null(){
        let catalog=&project_competence_catalog;
        if catalog["schema"]!="asterion.control.transient-qualified-project-competence-catalog/1"||catalog["externalEffectsAuthorized"]!=false||
            catalog["historicalValuesAreNotInvocationDefaults"]!=true||catalog["project"].as_str().is_none_or(str::is_empty){
            return Err("E_SCOPE: exact host-revalidated transient project competence catalog required".into());
        }
        if project_intent_continuity["schema"]=="asterion.control.project-work-intent-context/1"&&project_intent_continuity["externalEffectsAuthorized"]==false&&
            project_intent_continuity["project"].as_str().is_some_and(|p|catalog["project"]!=p){return Err("E_SCOPE: project competence catalog crossed the current original project".into());}
        let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let extent=serialized_extent(catalog)?.saturating_mul(8);
        if extent>memory{return Err("E_RESOURCE: actual host-revalidated project competence payload exceeds the current memory grant".into());}
        let mut records=BTreeSet::<String>::new();let mut roots=BTreeSet::<String>::new();
        let descriptors=catalog["descriptors"].as_array().ok_or("E_SCOPE: exact project competence descriptors")?;
        for(artifacts,pins,executable)in [("capsules","capsulePins",true),("methods","methodPins",false)]{
            if !executable&&catalog[artifacts].is_null()&&catalog[pins].is_null(){continue;}
            let map=catalog[artifacts].as_object().ok_or("E_SCOPE: exact retained project competence artifact collection")?;
            let pins=catalog[pins].as_array().ok_or("E_SCOPE: exact retained project competence source pins")?;
            if pins.len()!=map.len(){return Err("E_SCOPE: exact retained project competence pin correspondence".into());}
            let mut used=BTreeSet::new();
            for(name,artifact)in map{
                let alias=name.strip_prefix("project:").filter(|x|!x.is_empty()).ok_or("E_SCOPE: original retained project alias")?;
                let mut candidates=descriptors.iter().filter(|d|d["alias"]==alias&&d["artifactDigest"]==artifact["digest"]&&d["currentProjectScoped"]==true&&d["externalEffectsAuthorized"]==false);
                let desc=candidates.next().ok_or("E_SCOPE: exact current project artifact descriptor")?;
                if candidates.next().is_some(){return Err("E_SCOPE: duplicate current project competence descriptor".into());}
                let pin=&desc["sourceWorkIdentity"];
                let exact=pins.iter().enumerate().filter(|(_,r)|*r==pin&&r["artifactDigest"]==artifact["digest"]).map(|(i,_)|i).collect::<Vec<_>>();
                let [i]=exact.as_slice()else{return Err("E_SCOPE: exact one-to-one retained project competence pin".into());};
                let id=pin["recordId"].as_str().filter(|x|!x.is_empty()).ok_or("E_SCOPE: original retained project record identity")?;
                if !used.insert(*i)||!records.insert(id.to_owned())||pin["originTaskId"].as_str().is_none_or(str::is_empty)||
                    ["recordPin","originResultPin","artifactDigest"].iter().any(|k|pin[*k].as_str().is_none_or(|x|x.len()!=64||!x.bytes().all(|b|b.is_ascii_hexdigit()))){
                    return Err("E_SCOPE: original retained project competence pin changed".into());
                }
                let dependencies=pin["sourceDependencies"].as_array().ok_or("E_SCOPE: exact original retained source dependency roots")?;
                if dependencies.is_empty()||dependencies.iter().any(|x|x.as_str().is_none_or(str::is_empty)){return Err("E_SCOPE: missing original retained project source".into());}
                roots.extend(dependencies.iter().filter_map(Value::as_str).map(str::to_owned));
                if executable{super::native_skill::validate_capsule(artifact)?;}
                else if artifact["digest"]!=asterion_store::persistence::hash(artifact["body"].to_string().as_bytes())||
                    !matches!(artifact["body"]["schema"].as_str(),Some("asterion.control.source-work-skill/1"|"asterion.control.reusable-explanatory-research-skill/1"|"asterion.control.relational-discriminative-abstraction/1"|"asterion.control.portable-source-synthesis-method/1")){
                    return Err("E_INTEGRITY: exact inert retained project method changed".into());
                }
            }
        }
        let declared=decode::<BTreeSet<String>>(&catalog["sourceDependencies"],"exact host retained project source dependencies")?;
        if declared!=roots{return Err("E_SCOPE: exact original retained project artifact source support changed".into());}
    }
    let learning:adaptation::Learning=q.get("nativeLearning").map(|v|decode(v,"retained neural state")).transpose()?.unwrap_or_default();
    let paraphrase_parent=learning.paraphrase.parent(&text)?;
    let objective_parent=objective_understanding::parent(&text,&discourse)?;
    let objective_catalog=q.get("objectiveCatalog").cloned().unwrap_or(Value::Null);
    let integration_catalog=q.get("integrationCatalog").cloned().unwrap_or(Value::Null);
    let objective_analysis_authorized=q["objectiveAnalysisAuthorized"]==true;
    let context_feedback_parent=context_command(&text).and_then(|action|context_feedback_target(&discourse,action)).map(str::to_owned);
    let evidence=evidence::Evidence::open(q.get("reviewedSources"),&source,&model,q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20),q["cacheContinuation"]==true,q["sourcePacketLease"].as_str())?;
    for operator in evidence.operators()?{
        if operators.iter().any(|existing|existing.id==operator.id){return Err("E_EVIDENCE: duplicate reviewed transition identity".into());}
        operators.push(operator);
    }
    // Bind exact current host values directly. Previously the initial
    // input object eagerly encoded an entire knowledge graph twice (also
    // its facts and rules), discourse, model, and every reviewed raster
    // packet even where the original host JSON was already present. The
    // checkpoint retained only hashes. Lazily encode the exact same
    // canonical defaults solely for inputs the host actually omitted.
    let mut input_bindings=BTreeMap::new();
    macro_rules! bind_input {($key:literal,$value:expr)=>{{
        let hash=if let Some(value)=q.get($key){input_hash(value)?}else{input_hash(&encode(&$value)?)?};
        input_bindings.insert($key.to_owned(),hash);
    }}}
    bind_input!("text",text);bind_input!("sourceId",source);bind_input!("language",language);bind_input!("objectiveId",id);
    bind_input!("time",time);bind_input!("model",model);bind_input!("knowledge",knowledge);bind_input!("facts",knowledge.bases);
    bind_input!("rules",knowledge.rules);bind_input!("operators",operators);bind_input!("selfModel",experiences);
    bind_input!("discourse",discourse);bind_input!("nativeLearning",learning);
    for key in ["reviewedSources","objectiveCatalog","integrationCatalog","objectiveAnalysisAuthorized","projectIntentContinuity","projectCompetenceCatalog","sourceTextOriginOffset","sourcePacketLease","speechSourceLanguageHint","nativeConversationModel"]{
        if let Some(value)=q.get(key){input_bindings.insert(key.to_owned(),input_hash(value)?);}
    }
    if let Some(hint)=q.get("speechSourceLanguageHint"){
        let hint=hint.as_str().filter(|v|v.len()>=2&&v.len()<=8&&v.bytes().all(|b|b.is_ascii_lowercase())).ok_or("E_TYPE: source recognition language candidate")?;
        if language!="auto"{return Err("E_SCOPE: host recognition locale is only a candidate, not an explicit native parse instruction".into());}
        if !discourse.is_object(){discourse=json!({});}
        discourse["actualCurrentSpeechSourceLanguageHint"]=json!({"actualOriginalSource":source,"actualOriginalTextSha256":asterion_store::persistence::hash(text.as_bytes()),"actualRecognitionLocaleCandidate":hint,"actualHostRecognitionLanguageNotOwnerInstruction":true,"externalEffectsAuthorized":false});
    }
    let learned_dialogue=learned_dialogue::admit(q)?;
    Ok(Interaction{schema:SCHEMA.into(),id,text,language,source,model,knowledge,operators,discourse,source_text_origin_offset,project_intent_continuity,project_competence_catalog,learning,input_bindings,time,revision_receipt:Value::Null,
        context_feedback_parent,context_learning_receipt:Value::Null,paraphrase_receipt:Value::Null,paraphrase_parent,objective_catalog,integration_catalog,objective_analysis_authorized,objective_analysis:Value::Null,objective_parent,
        executive:None,learned_dialogue,context_revisions:BTreeSet::new(),latest_context_revision:String::new(),phase:if evidence.is_empty(){"parse-native"}else{"evidence-acquire"}.into(),pending:None,meaning:Value::Null,interpretations:Value::Null,answers:Value::Null,
        compound:Value::Null,response_meanings:vec![],response_index:0,responses:vec![],plan:Value::Null,capability_plans:Value::Null,blocker:Value::Null,turn:0,total_work:0,experiences,evidence,image_projection:None,document_semantic_cursor:None,document_query_proof:None,document_preliminary_scope_attempted:false,model_wire_extent:std::sync::OnceLock::new(),meaning_memory_grant:0,exact_host_context_validation_reused,live_acoustic_source:Value::Null,acoustic_context_preview_roots:BTreeSet::new(),acoustic_context_preview_project:None})
}
// Keep reusable source-bound solution hypotheses in the existing durable
// discourse. Recent success affects order, not admission or qualification.
fn goal_template_catalog(discourse:&Value)->Vec<&Value>{
    let mut result=Vec::new();let mut seen=BTreeSet::new();
    for template in std::iter::once(&discourse["lastGoalTemplate"]).chain(discourse["earlierGoalTemplates"].as_array().into_iter().flatten().rev()){
        if matches!(template["schema"].as_str(),Some("asterion.control.grounded-goal-template/1"|"asterion.control.grounded-goal-template/2")){
            if let Some(pin)=template["digest"].as_str(){if !pin.is_empty()&&seen.insert(pin.to_owned()){result.push(template);}}
        }
    }
    result
}
fn same_template_structure(a:&Value,b:&Value)->bool{
    a["inputCount"]==b["inputCount"]&&a["steps"]==b["steps"]&&a["resultPath"]==b["resultPath"]
}
fn retain_goal_template(discourse:&mut Value,template:&Value){
    if !matches!(template["schema"].as_str(),Some("asterion.control.grounded-goal-template/1"|"asterion.control.grounded-goal-template/2")){return;}
    let mut earlier=goal_template_catalog(discourse).into_iter().cloned().collect::<Vec<_>>();
    earlier.retain(|candidate|candidate["digest"]!=template["digest"]&&!same_template_structure(candidate,template));
    // The catalog helper reads older entries newest-first; persist oldest-first.
    earlier.reverse();
    discourse["earlierGoalTemplates"]=json!(earlier);discourse["lastGoalTemplate"]=template.clone();
}
fn latest_native_conversation_source_valid(s:&Interaction,latest:&Value)->bool{
 let Some(root)=latest["actualOriginalSource"].as_str()else{return false;};let exact_pin=latest["actualOriginalSourceSha256"].as_str().is_some_and(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit()));
 let scope=if registered_utterance(root){latest["actualSourcePacketLease"].is_null()&&s.evidence.source_packet_lease().is_none()}else{root.strip_prefix("transient:").is_some_and(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit()))&&latest["actualSourcePacketLease"].as_str().is_some_and(|lease|s.evidence.source_packet_lease()==Some(lease))};
 exact_pin&&scope&&latest["externalEffectsAuthorized"]==false&&latest["actualProjectIdentity"]==json!(meaning_context::project_identity(s))&&matches!(latest["actualOriginalPhase"].as_str(),Some("done"|"blocked"|"awaiting-action"))
}
fn dependencies(s:&Interaction)->BTreeSet<String>{
    let mut sources=s.knowledge.bases.iter().flat_map(|f|f.sources.iter()).chain(s.knowledge.rules.iter().flat_map(|r|r.sources.iter()))
        .chain(s.operators.iter().flat_map(|o|o.sources.iter())).cloned().collect::<BTreeSet<_>>();
    sources.extend(s.learning.sources());
    sources.extend(s.learning.source_semantic.provenance());
    sources.extend(s.evidence.roots().map(str::to_owned));
    if s.learned_dialogue["actualCurrentNativeLanguageRepresentation"].is_object()||matches!(s.learned_dialogue["state"].as_str(),Some("generating"|"settled")){sources.extend(s.learned_dialogue["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
    let latest=&s.discourse["actualLatestNativeConversationSource"];
    if latest_native_conversation_source_valid(s,latest){if let Some(root)=latest["actualOriginalSource"].as_str(){sources.insert(root.to_owned());}}

    sources.extend(goal_input::roots(s).map(str::to_owned));
    sources.extend(lexical_context::roots(s).map(str::to_owned));
    sources.extend(semantic_choice::roots(s).map(str::to_owned));
    sources.extend(source_activity_lifecycle_context::roots(s));
    sources.extend(joint_meaning::roots(s).map(str::to_owned));
    sources.extend(open_dialogue::roots(s).map(str::to_owned));
    sources.extend(product_dialogue::roots(s).map(str::to_owned));
    sources.extend(objective_understanding::roots(s).map(str::to_owned));
    sources.extend(lexical_context::confirmed_roots(s).map(str::to_owned));
    sources.extend(work_results::roots(s).map(str::to_owned));
    if let Some(root)=s.discourse["lastOriginalConstruction"]["sourceRoot"].as_str(){sources.insert(root.to_owned());}
    sources.extend(original_construction::roots(s).map(str::to_owned));
    sources.extend(native_skill_dialogue::roots(s).map(str::to_owned));
    sources.extend(s.answers["projectCompetenceBinding"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
    sources.extend(hybrid_workflow_dialogue::roots(s).map(str::to_owned));
    sources.extend(operational_self_dialogue::roots(s).map(str::to_owned));
    sources.extend(dialogue::discourse_roots(s));
    sources.extend(meaning_context::roots(s));
    sources.extend(source_presence_state::roots(s));sources.extend(visual_context_graph::owner_role_correction_roots(s));sources.extend(visual_context_graph::retained_event_concept_roots(s));sources.extend(visual_context_graph::retained_visual_experience_roots(s));
    sources.extend(dialogue::role_equivalence_roots(s));
    sources.extend(integration_dialogue::roots(s).map(str::to_owned));
    sources.extend(project_source_method_dialogue::roots(s).map(str::to_owned));
    sources.extend(autonomous_goal_dialogue::roots(s).map(str::to_owned));
    sources.extend(goal_learning_profile::roots(s).map(str::to_owned));
    sources.extend(continual_memory::roots(s).map(str::to_owned));
    sources.extend(visual_render_review::competence_roots(s).map(str::to_owned));

    for roots in [&s.meaning["operandSources"],&s.discourse["lastValueSources"],&s.discourse["lastGroundedValue"]["body"]["sourceDependencies"]]{
        sources.extend(roots.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
    }
    for template in goal_template_catalog(&s.discourse){
        sources.extend(template["sourceEvidence"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
    }
    for record in [&s.discourse["clarification"],&s.meaning["clarifiedBy"],&s.discourse["meaning"]["clarifiedBy"]]{
        sources.extend(reference_sources(record).map(str::to_owned));
    }
    // A next-turn correction offer is private evidence, not a trained
    // equivalence. Track each consulted source while the offer is retained.
    for entry in ["contextFailedQuestion","contextCorrectionExample"]{
        let record=&s.discourse[entry];
        for id in [&record["source"],&record["verificationSource"],&record["context"]["source"]]{
            if let Some(id)=id.as_str().filter(|id|registered_utterance(id)){sources.insert(id.to_owned());}
        }
    }
    sources.extend(dialogue::question_agenda_roots(s).map(str::to_owned));
    sources.extend(dialogue::conversation_purpose_roots(s));
    if !s.source.is_empty(){sources.insert(s.source.clone());}
    for key in ["evidence","sourceWorks"]{if let Some(rows)=s.model[key].as_array(){sources.extend(rows.iter().filter_map(Value::as_str).map(str::to_owned));}}
    for e in s.experiences.values(){sources.extend(e.dependencies.iter().cloned());}sources
}
fn reference_sources(record:&Value)->impl Iterator<Item=&str>{
    record["referenceSources"].as_array().into_iter().flatten().filter_map(Value::as_str)
}
fn owner_statement_sources(s:&Interaction)->Vec<String>{
    // The source of the accepted turn is first; selecting a referent does
    // not make the selector a new, independently sufficient assertion.
    let clarified=&s.meaning["clarifiedBy"];
    let mut earlier=reference_sources(clarified).chain(clarified["source"].as_str())
        .filter(|id|!id.is_empty()&&*id!=s.source).map(str::to_owned).collect::<BTreeSet<_>>();
    earlier.extend(dialogue::grounded_reference_sources(s).into_iter().filter(|v|!v.is_empty()&&v!=&s.source));
    std::iter::once(s.source.clone()).chain(earlier).collect()
}
fn owner_statement_id(source:&str,atom:&Atom)->Result<String,String>{
    digest("control.utterance.fact",&json!({"source":source,"atom":atom}))
}
fn owner_statement_fact(s:&Interaction,atom:Atom)->Result<Fact,String>{
    let id=owner_statement_id(&s.source,&atom)?;
    Ok(Fact{id,atom,epistemic:Epistemic::Trusted,sources:owner_statement_sources(s),valid:Interval::default()})
}
fn retract(s:&mut Interaction,q:&Value)->Result<(),String>{
    let revoked=s.evidence.current_scope_revoked_roots();
    if q.get("removeSources").is_none()&&q.get("removeRules").is_none()&&revoked.is_empty(){return Ok(());}
    let mut removed:BTreeSet<String>=decode(q.get("removeSources").unwrap_or(&json!([])),"retracted source identities")?;
    // The host's independently authenticated root retirement is also
    // authoritative for removing surviving exact references in this active
    // ephemeral context, even when the previous dependency list was compact.
    if !revoked.is_empty(){removed.extend(dependencies(s).intersection(&revoked).cloned());
        // Some derived records deliberately omit retired roots from their
        // current dependency view before the ordinary retraction runs.
        // Detect exact nested original identity copies too, so no stale
        // source record can be exported just because it is no longer usable.
        let mut pending=vec![&s.discourse];while let Some(v)=pending.pop(){match v{Value::String(root) if revoked.contains(root)=>{removed.insert(root.clone());},Value::Array(a)=>pending.extend(a),Value::Object(o)=>{for(k,v)in o{if revoked.contains(k){removed.insert(k.clone());}pending.push(v);}},_=>{}}}
    }
    let rules:BTreeSet<String>=decode(q.get("removeRules").unwrap_or(&json!([])),"retracted rule identities")?;
    if removed.is_empty()&&rules.is_empty(){return Ok(());}
    objective_executive::invalidate_proofs(s);s.document_query_proof=None;
    let receipt=s.knowledge.revise(&removed,&rules,vec![],vec![])?;
    let prior_language_revision=s.model["revision"].clone();
    let language=if s.model.is_null(){json!({"invalidated":false,"model":null})}else{language::retract(&json!({"model":s.model,"removeSources":removed}))?};
    s.model_wire_extent.take();s.model=language["model"].clone();s.operators.retain(|op|!op.sources.iter().any(|source|removed.contains(source)));
    let reference_revoked=[&s.discourse["clarification"],&s.meaning["clarifiedBy"],&s.discourse["meaning"]["clarifiedBy"]]
        .into_iter().any(|record|reference_sources(record).any(|source|removed.contains(source)));
    // Every pending computation or cached response can contain copied deleted
    // values. Retain only independently surviving source-backed knowledge.
    if compound::active(s)||s.meaning["act"]=="compound-comprehension"||s.meaning["composition"]=="acquired-compound-goal/1"{compound::clear_restore(s);s.meaning=Value::Null;}
    if s.learned_dialogue["sourceDependencies"].as_array().is_some_and(|roots|roots.iter().filter_map(Value::as_str).any(|root|removed.contains(root))){s.learned_dialogue=Value::Null;}
    s.pending=None;s.interpretations=Value::Null;s.answers=Value::Null;s.response_meanings.clear();s.response_index=0;s.responses.clear();s.plan=Value::Null;s.capability_plans=Value::Null;s.blocker=Value::Null;s.experiences.retain(|_,e|e.dependencies.is_disjoint(&removed));
    let history=dialogue::surviving_history(s,&removed);
    let latest_conversation=s.discourse.get("actualLatestNativeConversationSource").filter(|r|latest_native_conversation_source_valid(s,r)&&r["actualOriginalSource"].as_str().is_some_and(|source|!removed.contains(source))).cloned();
    let source_purposes=dialogue::surviving_conversation_purposes(s,&removed,!rules.is_empty());
    let pragmatic=dialogue::pragmatic_retained(s,&removed);
    let learned_reasoning=dialogue::learned_reasoning_retained(s,&removed);
    let meaning_retained=meaning_context::surviving(s,&removed);
    let presence_retained=if rules.is_empty(){source_presence_state::surviving_after_retraction(s,&removed)}else{BTreeMap::new()};
    let source_reference_retained=if rules.is_empty(){visual_render_review::surviving_reference_continuity(s,&removed)}else{None};
    let delivery_retained=if rules.is_empty(){source_speech_expression::surviving_after_retraction(s,&removed)}else{BTreeMap::new()};
    let visual_experience_retained=visual_context_graph::surviving_visual_experience(s,&removed);
    let retained_project_records=["hybridWorkflowCatalog","hybridWorkflowContinuations","hybridWorkflowPendingObjective","hybridReviewedDrafts","registeredNativeSkillContinuations","nativeComputationSkillCatalog","originalConstructionProjectCatalog","lastOriginalSourceProgram","originalConstructionAcquisition","sourceGoalExecutionProfiles","sourceRelationalPrincipleProfiles","sourceRelationalPrincipleCredibility","sourceNativeGoalStrategyExperience","sourceNativeGoalStrategyOutcomeWitnesses","sourceVisualMechanismCompetence","sourceUnifiedContinualExperience","sourceOrdinaryConceptBridgeContinuations"].iter().filter_map(|&key|s.discourse.get(key).cloned().map(|value|(key,value))).collect::<Vec<_>>();
    let retained_native_goal=autonomous_goal_dialogue::after_retraction(s,&removed);
    let retained_integrations=integration_dialogue::retained_after_retraction(s,&removed);
    s.discourse=lexical_context::retained_confirmed_after_retraction(s,&removed)?;if !s.discourse.is_object(){s.discourse=json!({});}for(key,value)in retained_project_records{s.discourse[key]=value;}if history.as_array().is_some_and(|v|!v.is_empty()){s.discourse["groundedDiscourseHistory"]=history;}semantic_choice::clear(s);joint_meaning::clear(s);open_dialogue::clear(s);dialogue::clear_proof_discourse(s);dialogue::clear_role_transfer_cursors(s);product_dialogue::clear(s);objective_understanding::clear(s);integration_dialogue::clear(s);autonomous_goal_dialogue::clear(s);if let Some(goal)=retained_native_goal{s.discourse["pendingAutonomousSourceGoal"]=goal;}s.integration_catalog=Value::Null;s.objective_parent=None;
    if source_purposes.as_array().is_some_and(|v|!v.is_empty()){s.discourse["sourceDialoguePurposes"]=source_purposes;}
    if let Some(fields)=pragmatic.as_object(){for(key,value)in fields{s.discourse[key]=value.clone();}}
    if let Some(fields)=learned_reasoning.as_object(){for(key,value)in fields{s.discourse[key]=value.clone();}}
    meaning_context::restore_surviving(s,meaning_retained);
    for (key,value) in presence_retained.into_iter().chain(delivery_retained){s.discourse[key]=value;}
    if let Some(reference)=source_reference_retained{s.discourse["nativeVisualSourceQuestionContinuity"]=reference;}
    if let Some(latest)=latest_conversation{s.discourse["actualLatestNativeConversationSource"]=latest;}
    for (key,value) in retained_integrations{s.discourse[key]=value;}
    for (key,value) in visual_experience_retained{s.discourse[key]=value;}
    operational_self_dialogue::retract(s,&removed);
    original_construction::retract(s,&removed);
    native_skill_dialogue::retract(s,&removed);
    hybrid_workflow_dialogue::retract(s,&removed);
    goal_learning_profile::retract(s,&removed);
    visual_render_review::competence_retract(s,&removed);
    continual_memory::retract(s,&removed);
    if s.discourse["lastOriginalConstruction"]["sourceRoot"].as_str().is_some_and(|root|removed.contains(root)){
        if let Some(body)=s.discourse.as_object_mut(){body.remove("lastOriginalConstruction");}
    }
    if s.objective_catalog["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|root|removed.contains(root)){s.objective_catalog=Value::Null;}
    let surviving_semantics=if prior_language_revision==s.model["revision"]&&language["invalidated"]!=true&&rules.is_empty()&&s.learning.source_semantic.provenance().is_disjoint(&removed){
        std::mem::take(&mut s.learning.source_semantic)
    }else{joint_meaning::Feedback::default()};
    s.learning=adaptation::Learning::default();s.learning.source_semantic=surviving_semantics;s.context_learning_receipt=Value::Null;s.paraphrase_receipt=Value::Null;s.paraphrase_parent=None;
    s.context_feedback_parent=None;
    // A computed source may contain a substituted operand copied from a
    // revoked turn. Reparse only the original text, never the expanded form.
    let operand_revoked=s.meaning["operandSources"].as_array().into_iter().flatten()
        .filter_map(Value::as_str).any(|id|removed.contains(id));
    let context_bound=s.meaning.get("selectionBinding").is_some()||matches!(s.meaning["act"].as_str(),Some("formal-computation"|"translate"|"apply-concept"|"compose-concepts"|"discover-composition"|"counterfactual-query"|"causal-query"|"conversation-sequence"|"topic-summary"|"pattern-discovery"|"concept-induction"|"judgment-comparison"|"goal-deliberation"))||read_only_context(&s.meaning)||
        matches!(s.meaning["act"].as_str(),Some("teach-context"|"teach-context-correction"|"rollback-context"|"confirm-equivalent-wording"|"request-source-edit"|"count-query"|"alternative-query"));
    for key in ["model","knowledge","facts","rules","operators","selfModel","discourse","nativeLearning"]{s.input_bindings.remove(key);}
    evidence::revoke_packet_cache(&removed);host_context_validation_cache::clear();document_native_attempt_cache::revoke(&removed);binary_meaning::revoke_cached_roots(&removed);
    let reviewed_revoked=s.evidence.roots().any(|root|removed.contains(root));
    if reviewed_revoked{s.evidence=evidence::Evidence::default();s.input_bindings.remove("reviewedSources");}
    if removed.contains(&s.source){s.executive=None;s.text.clear();s.source.clear();s.meaning=Value::Null;s.input_bindings.clear();s.phase="deleted".into();}
    else if reviewed_revoked{s.meaning=Value::Null;reject(s,"reviewed-source-deleted",json!({"needsNewRequest":true}));}
    else if reference_revoked||operand_revoked{s.meaning=Value::Null;reject(s,"reference-source-deleted",json!({"needsNewRequest":true}));}
    else if language["invalidated"]==true{s.meaning=Value::Null;reject(s,"linguistic-source-deleted",json!({"needsReacquisition":true}));}
    else if context_bound||s.meaning.is_null(){s.meaning=Value::Null;s.phase="parse-native".into();}else{s.phase="reason".into();}
    s.revision_receipt=json!({"semantic":receipt,"languageInvalidated":language["invalidated"]==true,"pendingComputationsDiscarded":true,"deletedSourceCount":removed.len(),"deletedRuleCount":rules.len()});Ok(())
}

/// This input is admitted only by the out-of-payload authenticated host entry.
/// A new world-context revision invalidates dependent reasoning, not the acquired
/// interpretation of the unchanged utterance under the same language model.
fn rebase(s:&mut Interaction,q:&Value)->Result<(),String>{
    let Some(context)=q.get("rebaseContext")else{return Ok(())};
    if s.phase=="deleted"{return Err("E_PROVENANCE: a deleted utterance cannot be rebased".into());}
    if !context.is_object(){return Err("E_TYPE: authenticated rebaseContext".into());}
    if context.get("modelRevision").is_some_and(|r|r!=&s.model["revision"]){return Err("E_REVISION: a changed language model requires a new interpretation".into());}
    let revision=digest("control.interaction.context-rebase",context)?;
    if revision==s.latest_context_revision{return Ok(());}
    if s.context_revisions.contains(&revision){return Err("E_REVISION: stale context cannot replace a later accepted context".into());}
    let knowledge:ReasonState=decode(&context["knowledge"],"latest host-owned knowledge")?;knowledge.validate_resume()?;
    let experiences:BTreeMap<String,CapabilityExperience>=context.get("selfModel").map(|v|decode(v,"latest capability observations")).transpose()?.unwrap_or_default();
    let operators=if let Some(value)=context.get("operators"){let values:Vec<planning::Operator>=decode(value,"latest acquired transitions")?;for op in &values{planning::validate_operator(op)?;}values}else{s.operators.clone()};
    let previous=s.knowledge.revision.clone();let phase=s.phase.clone();objective_executive::invalidate_proofs(s);s.document_query_proof=None;s.knowledge=knowledge;s.operators=operators;s.experiences=experiences;
    s.discourse=context["discourse"].clone();
    if let Some(discourse)=s.discourse.as_object_mut(){
        // A rebase cannot replace an explicit earlier-phrase candidate with
        // a different failed turn from the newly published context.
        discourse.remove("contextFailedQuestion");discourse.remove("contextCorrectionExample");
    }
    s.learning=context.get("nativeLearning").map(|v|decode(v,"rebased parameters")).transpose()?.unwrap_or_default();
    s.context_revisions.insert(revision.clone());s.latest_context_revision=revision.clone();
    // A deictic reading and its correction target are valid for one head.
    if compound::active(s)||s.meaning["act"]=="compound-comprehension"||s.meaning.get("selectionBinding").is_some()||s.meaning["composition"]=="relational-discourse/1"||read_only_context(&s.meaning)||
        matches!(s.meaning["act"].as_str(),Some("formal-computation"|"invoke"|"translate"|"apply-concept"|"compose-concepts"|"discover-composition"|"counterfactual-query"|"causal-query"|"conversation-sequence"|"topic-summary"|"pattern-discovery"|"concept-induction"|"judgment-comparison"|"goal-deliberation"))||matches!(s.phase.as_str(),"adapt"|"paraphrase-adapt"|"paraphrase-parse"|"objective-understand"|"linguistic-ground"|"linguistic-goal-ground"|"linguistic-investigate")||
        matches!(s.meaning["act"].as_str(),Some("teach-relation"|"rollback-learning"|"teach-context"|"teach-context-correction"|"rollback-context"|"confirm-equivalent-wording"|"request-source-edit")){
        s.context_learning_receipt=Value::Null;s.paraphrase_receipt=Value::Null;s.objective_analysis=Value::Null;compound::clear_restore(s);
        s.meaning=Value::Null;s.interpretations=Value::Null;s.pending=None;
        s.answers=Value::Null;s.response_meanings.clear();s.response_index=0;s.responses.clear();
        s.plan=Value::Null;s.blocker=Value::Null;s.phase="parse-native".into();
    }
    let parsed=!s.meaning.is_null();
    if parsed&&s.meaning["act"]!="formal-computation"{
        s.pending=None;s.answers=Value::Null;s.response_meanings.clear();s.response_index=0;s.responses.clear();s.plan=Value::Null;s.capability_plans=Value::Null;s.blocker=Value::Null;
        // Reattach the original attributed assertion or rule to the latest roots.
        // The normal identity check prevents duplicate facts already retained there.
        s.phase=if s.meaning["act"]=="assert"||s.meaning["act"]=="rule"{"interpret"}else{"reason"}.into();
    }
    let evidence_reused=if !s.evidence.is_empty(){
        let retained=previous==s.knowledge.revision&&s.evidence.unchanged_original_acquisition_complete();
        if retained{s.phase="parse-native".into();s.meaning=Value::Null;s.pending=None;s.interpretations=Value::Null;s.answers=Value::Null;s.responses.clear();s.blocker=Value::Null;}
        else{s.evidence.reset();s.phase="evidence-acquire".into();s.meaning=Value::Null;}retained
    }else{false};
    s.revision_receipt=json!({"kind":"context-rebase","previousKnowledgeRevision":previous,"knowledgeRevision":s.knowledge.revision,"contextRevision":revision,
        "previousPhase":phase,"languageInterpretationPreserved":parsed,"parseCursorPreserved":matches!(s.phase.as_str(),"parse"|"parse-native"),"priorObjectiveWorkPreserved":s.total_work,
        "experienceStatisticsFromLatestContext":true,"previousLanguageWorkReplayed":0,"actualUnchangedReviewedSourceAcquisitionReused":evidence_reused});
    experience(s,"context.rebase",0,Some(true),Value::Null);Ok(())
}

fn interpreted_atoms(s:&mut Interaction)->Result<Vec<Atom>,String>{if let Some(atoms)=meaning_context::accepted_atoms(s)?{Ok(atoms)}else{atoms(&s.meaning)}}
fn closed_query_answer_digest(a:&Value)->Result<String,String>{
    let fields=["status","conjuncts","solutions","conflicts","closureComplete","absenceIsFalse","aggregate","queryOperator","alternatives","alternativesSupported","alternativesRefuted","conditionalSolutions","sourceTruthIndependentlyEstablished"];
    let result=fields.iter().filter_map(|k|a.get(*k).map(|v|(*k,v))).collect::<BTreeMap<_,_>>();
    use sha2::{Digest,Sha256};
    struct Sink(Sha256);impl std::io::Write for Sink{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}
    let mut sink=Sink(Sha256::new());sink.0.update(b"control.exact-native-query-result-scope\0");serde_json::to_writer(&mut sink,&result).map_err(|e|e.to_string())?;
    Ok(format!("{:x}",sink.0.finalize()))
}
fn atoms(value:&Value)->Result<Vec<Atom>,String>{
    let rows=value.get("atoms").ok_or("E_SEMANTIC_GAP: acquired speech act lacks compositional atoms")?;
    let a:Vec<Atom>=decode(rows,"interpreted atoms")?;if a.is_empty(){return Err("E_SEMANTIC_GAP: no interpreted proposition".into());}
    for atom in &a{atom.validate(false)?;}Ok(a)
}
/// Resolve an acquired operational composition only to a unique exact
/// grounded concept in the active model. The utterance is never a program
/// transport; arbitrary code or an ungrounded lexical alias cannot run here.
fn concept_reference(model:&Value,meaning:&Value,allow_prior:bool)->Result<(String,String,String,Value),String>{
    let concept=&meaning["concept"];
    if concept["kind"]!="executable-concept"{return Err("E_SEMANTIC_GAP: acquired executable concept required".into());}
    let program=nonempty(concept,"programDigest")?;
    let evidence=nonempty(concept,"evidenceDigest")?;
    let input=meaning.get("input").cloned().ok_or("E_SEMANTIC_GAP: composed concept input missing")?;
    // Bound data has already passed the exact typed input lane. Do not
    // reinterpret a returned JSON record as a semantic variable or command.
    if !allow_prior&&meaning.get("boundConceptInputDigest").is_some(){
        if meaning["boundConceptInputDigest"]!=digest("control.bound-concept-input",&input)?{return Err("E_EVIDENCE: bound concept input changed".into());}
    }else{
        if !semantic::variables(&input).is_empty(){return Err("E_SEMANTIC_GAP: unresolved concept input bindings".into());}
        let mut stack=vec![&input];
        while let Some(value)=stack.pop(){
            if value["kind"]=="prior-concept-result"&&!allow_prior{return Err("E_SEMANTIC_GAP: prior concept result requires composition".into());}
            if value["kind"]=="unresolved-lexical-reference"{return Err("E_SEMANTIC_GAP: unknown lexical concept input".into());}
            match value{Value::Array(v)=>stack.extend(v),Value::Object(v)=>stack.extend(v.values()),_=>{}}
        }
    }
    let mut candidates=BTreeSet::new();
    if let Some(lexical)=model["lexicalMeanings"].as_object(){
        for (id,rows) in lexical{
            if meaning.get("lexeme").is_some_and(|pin|pin!=&json!(id)){continue;}
            for row in rows.as_array().into_iter().flatten(){
                let value=&row["value"];
                if value["kind"]=="executable-concept"&&value["programDigest"]==program&&value["evidenceDigest"]==evidence
                    &&concept.get("program").is_none_or(|p|p==&value["program"]){
                    candidates.insert(id.clone());
                }
            }
        }
    }
    if candidates.len()!=1{return Err("E_SEMANTIC_GAP: absent or ambiguous acquired operational concept".into());}
    Ok((candidates.into_iter().next().unwrap(),program,evidence,input))
}
fn grounded_output(s:&mut Interaction,value:Value,roots:&[Value],mut answers:Value)->Result<(),String>{
    if roots.is_empty(){return Err("E_EVIDENCE: grounded concept has no source evidence".into());}
    let mut dependencies=roots.to_vec();dependencies.extend(concept_input::input_roots(s)?);dependencies.sort_by_key(Value::to_string);dependencies.dedup();
    s.meaning["operandSources"]=json!(dependencies);
    if s.meaning["priorGroundedInput"].is_object()&&s.meaning["act"]=="apply-concept"{answers["priorGroundedInput"]=s.meaning["priorGroundedInput"].clone();}
    if !s.discourse.is_object(){s.discourse=json!({});}
    let mut value_sources=dependencies;value_sources.push(json!(s.source));value_sources.sort_by_key(Value::to_string);value_sources.dedup();
    s.discourse["lastValue"]=value.clone();s.discourse["lastValueSource"]=json!(s.source);
    s.discourse["lastValueSources"]=json!(value_sources);s.discourse["lastInvocation"]=Value::Null;
    concept_input::remember(s,&value,&value_sources)?;
    if let Some(record)=s.discourse.as_object_mut(){record.remove("exactValueSource");record.remove("lastQuantity");}
    let text=value.as_str().map(str::to_owned).unwrap_or_else(||value.to_string());
    s.answers=answers;
    s.responses.push(json!({"state":"computed","text":text,"groundedConcept":true,"externalEffectsAuthorized":false}));
    s.blocker=Value::Null;s.phase="done".into();Ok(())
}
fn known_reference_candidates(s:&Interaction,objectives:&Value)->Vec<Value>{
    let surfaces=objectives.as_array().into_iter().flatten().filter_map(|row|row["surface"].as_str()).collect::<BTreeSet<_>>();
    let mut matches=BTreeMap::new();
    for fact in &s.knowledge.bases{
        for (index,term) in fact.atom.arguments.iter().enumerate(){
            let Some(name)=term.as_str().filter(|v|surfaces.contains(v))else{continue;};
            matches.entry(name.to_owned()).or_insert_with(Vec::new).push(json!({"predicate":fact.atom.predicate,"argumentIndex":index,
                "epistemic":fact.epistemic,"sources":fact.sources,"actualReferenceResolved":false}));
        }
    }
    matches.into_iter().map(|(surface,candidates)|json!({"surface":surface,"candidates":candidates})).collect()
}
fn experience(s:&mut Interaction,mechanism:&str,work:u64,resolved:Option<bool>,gap:Value){
    let partial=resolved==Some(true)&&s.phase=="done"&&objective_executive::actual_partial(&s.answers);
    let gap=if partial{objective_executive::local_partial_experience(s,gap)}else{gap};
    let sources=dependencies(s);let e=s.experiences.entry(mechanism.into()).or_default();e.dependencies.extend(sources);e.invocations=e.invocations.saturating_add(1);e.work=e.work.saturating_add(work);
    if let Some(ok)=resolved{if ok{if partial{e.local_partial_results=e.local_partial_results.saturating_add(1);e.last_gap=gap;}else{e.resolved=e.resolved.saturating_add(1);}}else{e.unresolved=e.unresolved.saturating_add(1);e.last_gap=gap;}}
    s.total_work=s.total_work.saturating_add(work);
}
fn reject(s:&mut Interaction,kind:&str,detail:Value){s.phase="blocked".into();s.blocker=json!({"kind":kind,"detail":detail});}

// A translation is a pure request about explicit source text, not an
// instruction contained in that text. Preserve the source byte-for-byte,
// apart from the delimiters introduced by the request itself.
fn translation_request(raw:&str)->Option<Value>{
    let original=raw.trim();
    let lower=original.to_ascii_lowercase();
    let prefix=["translate ","please translate ","can you translate ","could you translate "]
        .into_iter().find(|p|lower.starts_with(p))?;
    let body=&original[prefix.len()..];
    let folded=body.to_ascii_lowercase();
    let (source,requested)=if let Some(lead)=["into ","to "].into_iter().find(|lead|folded.starts_with(lead)){
        let at=body.find(':')?;
        (&body[at+1..],&folded[lead.len()..at])
    }else{
        let (at,separator)=[" into "," to "].into_iter().filter_map(|separator|folded.rfind(separator).map(|at|(at,separator))).max_by_key(|(at,_)|*at)?;
        (&body[..at],&folded[at+separator.len()..])
    };
    let source=source.trim();
    let source=if let Some(source)=source.strip_prefix('"'){source.strip_suffix('"')?}
        else if let Some(source)=source.strip_prefix('“'){source.strip_suffix('”')?}
        else if let Some(source)=source.strip_prefix('«'){source.strip_suffix('»')?.trim()}
        else{source};
    if source.is_empty()||matches!(source.to_ascii_lowercase().as_str(),"it"|"that"|"the result"|"this"){return None;}
    let requested=requested.trim().trim_end_matches(['.','?','!']).trim();
    let target=match requested{
        "english"=>"en","french"|"français"=>"fr","japanese"=>"ja","german"|"deutsch"=>"de",
        "spanish"=>"es","italian"=>"it","portuguese"=>"pt","chinese"=>"zh","korean"=>"ko",
        tag if (2..=3).contains(&tag.len())&&tag.bytes().all(|b|b.is_ascii_lowercase())=>tag,
        _=>return None,
    };
    Some(json!({"act":"translate","sourceText":source,"targetLanguage":target,"composition":"explicit-source-language-transfer/1"}))
}

// Only normalize the conversational surface. Keep the original text for
// evidence, input binding and formal evaluation. The chart must still replay
// the complete normalized utterance against the acquired grammar.
fn chat_surface(model:&Value,raw:&str)->String{
    if !model["sourceWorks"].as_array().is_some_and(|works|works.iter().any(|w|
        w.as_str().is_some_and(|id|id.starts_with("control-linguistic-bootstrap:")))){
        return raw.to_owned();
    }
    let body=raw.trim().trim_end_matches(['.','?','!']).trim_end();
    if body.is_empty()||body.contains(['.','?','!','\n']){return raw.to_owned();}
    let mut spellings=BTreeMap::<String,BTreeSet<&str>>::new();
    for entry in model["grammar"]["lexemes"].as_array().into_iter().flatten(){
        for form in entry["forms"].as_array().into_iter().flatten(){
            if let Some(word)=form["text"].as_str(){
                spellings.entry(word.to_lowercase()).or_default().insert(word);
            }
        }
    }
    let mut words=Vec::new();
    for token in body.split_whitespace(){
        let key=token.to_lowercase().replace('’',"'");
        match key.as_str(){
            "doesn't" if !words.is_empty()=>{words.extend(["does".to_string(),"not".to_string()]);continue;},
            "does"|"what"|"est-ce"|"quels" if words.is_empty()=>{
                let mut first=key;first[..1].make_ascii_uppercase();words.push(first);continue;
            },
            "does"|"not"|"que"|"objets"|"ne"|"pas"=>{words.push(key);continue;},
            _=>{}
        }
        let Some(forms)=spellings.get(&key)else{words.push(token.to_string());continue;};
        let preferred=forms.iter().copied().filter(|w|forms.len()==1||
            w.chars().next().is_some_and(|c|c.is_uppercase()==words.is_empty())).collect::<Vec<_>>();
        words.push(if preferred.len()==1{preferred[0]}else{token}.to_owned());
    }
    let french=matches!(words[0].as_str(),"Est-ce"|"Quels");
    let question=french||matches!(words[0].as_str(),"Does"|"What")||raw.trim_end().ends_with('?');
    words.join(" ")+if french{" ?"}else if question{"?"}else{"."}
}

// This only admits the old bootstrap normalizer after the raw parser
// finishes. A lexical end may acquire the bootstrap's writing mark, but a
// supplied mark is evidence and cannot be changed. Unsupported punctuation
// and repeated or mixed marks are left on the raw route.
fn compatibility_terminal(text:&str)->Option<Option<char>>{
    let trimmed=text.trim_end();
    let last=trimmed.chars().last()?;
    if matches!(last,'.'|'?'|'!'){
        let before=trimmed[..trimmed.len()-last.len_utf8()].trim_end();
        if !before.chars().last()?.is_alphanumeric(){return None;}
        Some(Some(last))
    }else if last.is_alphanumeric(){Some(None)}else{None}
}
fn can_admit_bootstrap_surface(model:&Value,raw:&str)->bool{
    let Some(written)=compatibility_terminal(raw)else{return false;};
    let candidate=chat_surface(model,raw);
    if candidate==raw{return false;}
    let Some(Some(proposed))=compatibility_terminal(&candidate)else{return false;};
    written.is_none_or(|mark|mark==proposed)
}

fn registered_utterance(source:&str)->bool{
    source.strip_prefix("utterance:").is_some_and(|id|id.len()==64&&id.bytes().all(|c|c.is_ascii_hexdigit()))
}
/// Reuse the same source-role interpreter for original document spans
/// and document questions. The temporary interaction is purely a parser:
/// no interpretation is executed, no tool is invoked, no owner statement
/// is admitted, and the caller assigns the document's conditional sources.
pub(super) fn cached_original_document_reading(text:&str,source:&str,model:&Value,memory:u64)->Option<Option<Value>>{
 let key=document_native_attempt_cache::key(text,source,model)?;
 document_native_attempt_cache::get(&key,memory)
}
pub fn document_open_reading(text:&str,source:&str,model:&Value,knowledge:Option<&Value>,want_query:bool,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{document_open_reading_in_language(text,source,model,knowledge,want_query,None,memory,cancel)}
/// An original document's selected language is a source interpretation
/// route, not a certified language identity or a translation. The same
/// native multilingual role reader must still cover the exact original span.
pub fn document_open_reading_in_language(text:&str,source:&str,model:&Value,knowledge:Option<&Value>,want_query:bool,language_hint:Option<&str>,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let language_hint=language_hint.filter(|v|matches!(*v,"en"|"fr"|"de"|"ja"));
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source assertion reading".into());}
 let key=if !want_query&&knowledge.is_none(){document_native_attempt_cache::key_with_route(text,source,model,language_hint)}else{None};
 if let Some(result)=key.as_ref().and_then(|key|document_native_attempt_cache::get(key,memory)){return Ok(result);}
 let mut completed=false;let result=document_open_reading_inner(text,source,model,knowledge,want_query,language_hint,memory,cancel,&mut completed)?;
 if let Some(key)=key{if completed||result.is_some(){document_native_attempt_cache::retain(key,&result,memory);}}
 Ok(result)
}
fn document_open_reading_inner(text:&str,source:&str,model:&Value,knowledge:Option<&Value>,want_query:bool,language_hint:Option<&str>,memory:u64,cancel:&AtomicBool,completed:&mut bool)->Result<Option<Value>,String>{
 if text.trim().is_empty(){*completed=true;return Ok(None);}
 let minimum=control_language_structure::language_id_runtime::minimum_memory()?;let identifier_memory=if minimum<=memory/2{(memory/4).max(minimum)}else{memory/4};
 let observed=match control_language_structure::language_id_runtime::identify(text,identifier_memory){Ok(value)=>value,Err(e)if e.starts_with("E_RESOURCE")=>Value::Null,Err(e)=>return Err(e)};
 let detected=observed["language"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")&&observed["relativeSourceEvidenceQualified"]==true&&observed["sourceEvidenceQualified"]==true);let language=detected.or(language_hint).unwrap_or("en");
 let identity=json!({"actualIndependentNativeSpanLanguageEvidence":observed,"actualOriginalDocumentLanguageRoute":language_hint,"actualSelectedSourceLanguage":language,"actualDocumentLanguageHintNotIndependentLanguageIdentity":language_hint.is_some()&&detected.is_none(),"actualNativeSourceLanguageDisagreement":detected.zip(language_hint).is_some_and(|(a,b)|a!=b),"translationEstablished":false});
 let mut q=json!({"text":text,"sourceId":format!("utterance:{}",digest("control.document-parser-scope",&json!({"actualSource":source,"text":text}))?),"language":language,"model":model});
 if let Some(known)=knowledge{q["knowledge"]=known.clone();}
 let mut temporary=open(&q,cancel)?;
 if language!="en"{
   let reading=dialogue::document_foreign_reading(&temporary,text,language,&identity,source,want_query,memory,cancel)?;
   if reading.is_some(){*completed=true;return Ok(reading);}
   if !want_query&&knowledge.is_none(){if let Some(pack)=control_language_structure::multilingual_pack::get(language,memory/2)?{let graph=control_language_structure::analyze(&pack.model,text,memory,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(&pack.model,text,6,8,memory/4,cancel)?;if let Some(frame)=source_document_native_relation::acquire_nary(text,source,&pack.model,&graph,&lattice,cancel)?{*completed=frame["actualCompleteOriginalSourceReading"]==true;return Ok(Some(frame));}let reading=source_document_attributed_scope::acquire(text,source,&pack.model,&graph,&lattice,memory/4,cancel)?;*completed=reading.is_some();return Ok(reading);}}
   return Ok(None);
 }
 // In a document a conditional is attributed source evidence, never a
 // command or a fact about the world. Reuse the ordinary language reading
 // only when it reports complete range-restricted source coverage; do not
 // let an ambiguous conditional fall through as an unconditional assertion.
 if !want_query&&open_dialogue::rule_first(&mut temporary,&json!({"memoryBytes":memory}),cancel)? {
  let m=&temporary.meaning;
  if temporary.phase!="interpret"||m["act"]!="rule"||m["openSourceAdmission"]["completeSourceCoverage"]!=true||m["openSourceAdmission"]["rangeRestricted"]!=true{return Ok(None);}
  let premises:Vec<Atom>=decode(&m["premises"],"original document conditional premises")?;let conclusion:Atom=decode(&m["conclusion"],"original document conditional conclusion")?;
  if premises.is_empty(){return Ok(None);}
  return Ok(Some(json!({"meaning":{"act":"rule","premises":premises,"conclusion":conclusion},"sourceRoleEvidence":temporary.interpretations,"actualSource":source,"sharedStructuralInterpreter":true,"actualCompleteOriginalSourceConditionalRuleCoverage":true,"actualOriginalSourceConditionalRuleRangeRestricted":true,"actualOriginalConditionalSourceTextSha256":asterion_store::persistence::hash(text.as_bytes()),"actualOriginalConditionalNativeModelIdentity":asterion_store::persistence::hash(model.to_string().as_bytes()),"actualOriginalConditionalStructuralAdmission":m["openSourceAdmission"],"externalEffectsAuthorized":false,"sourceTruthIndependentlyEstablished":false})));
 }
 if !want_query{if let Some(mut reading)=dialogue::document_grounded_statement(&temporary,text,cancel)?{reading["actualSource"]=json!(source);return Ok(Some(reading));}}
 let structure=control_language_structure::embedded::model(memory)?;
 let graph=control_language_structure::analyze(structure,text,memory,cancel)?;
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(structure,text,6,8,memory/4,cancel)?;
 if !want_query&&knowledge.is_none(){if let Some(frame)=source_document_native_relation::acquire_nary(text,source,structure,&graph,&lattice,cancel)?{if frame["actualCompleteOriginalSourceReading"]==true{*completed=true;return Ok(Some(frame));}}}
 let recovered=open_dialogue::recover(&mut temporary,structure,&graph,&lattice,memory,cancel)?;
 *completed=temporary.pending.is_none()&&temporary.blocker.is_null();
 let act=temporary.meaning["act"].as_str().unwrap_or("");
 let appropriate=if want_query{matches!(act,"query"|"count-query")}else{act=="assert"};
 if !recovered||temporary.phase!="interpret"||temporary.meaning["openSourceAdmission"]["uniqueInterpretableProposition"]!=true||!appropriate{if !want_query&&knowledge.is_none(){if let Some(exact)=source_document_native_relation::acquire(text,source,structure,&graph,&lattice,cancel)?{return Ok(Some(exact));}return source_document_attributed_scope::acquire(text,source,structure,&graph,&lattice,memory/4,cancel);}return Ok(None);}
 let atoms=temporary.meaning["atoms"].as_array().ok_or("E_DOCUMENT: recovered source atoms")?;
 if atoms.is_empty(){return Ok(None);}
 for row in atoms{let atom:Atom=decode(row,"conditional document claim")?;atom.validate(!want_query)?;}
 // The source-specific read cannot erase independently represented
 // exclusion or query projection when passing atoms to the native solver.
 // Uncompiled typed constraints remain unresolved, not dropped from proof.
 if want_query&&["sourceTypedAnswerConstraints","classConstraints","queryClassConstraints","multilingualDiscourseReferences"].iter().any(|k|temporary.meaning[*k].as_array().is_some_and(|v|!v.is_empty())){return Ok(None);}
 let mut meaning=json!({"act":act,"atoms":atoms});
 if want_query{if let Some(excluded)=temporary.meaning.get("excludedBinding"){meaning["excludedBinding"]=excluded.clone();}}
 Ok(Some(json!({"meaning":meaning,"actualCompleteOriginalSourceReading":temporary.meaning["openSourceAdmission"]["completeSourceCoverage"]==true,"sourceRoleEvidence":temporary.interpretations,"actualSource":source,"actualOriginalSourceLanguage":language,"sharedStructuralInterpreter":true,"externalEffectsAuthorized":false,"sourceTruthIndependentlyEstablished":false})))
}

fn context_command(text:&str)->Option<&'static str>{
    // These are explicit consent/undo controls, never patterns for ordinary questions.
    match text.trim().trim_end_matches(['.','!']).trim_end().to_ascii_lowercase().as_str(){
        "remember this interpretation"=>Some("teach-context"),
        "remember the earlier phrasing"=>Some("teach-context-correction"),
        "undo contextual learning"=>Some("rollback-context"),
        _=>None,
    }
}
fn context_feedback_target<'a>(discourse:&'a Value,action:&str)->Option<&'a str>{
    match action{
        "teach-context"=>discourse["contextLearningExample"]["source"].as_str(),
        // The proof turn identifies exactly one paired earlier phrase.
        "teach-context-correction"=>discourse["contextCorrectionExample"]["verificationSource"].as_str(),
        _=>discourse["contextLearningControlSource"].as_str(),
    }
}
fn qualified_query_answers(s:&Interaction)->bool{
    s.meaning["act"]=="query"&&s.answers["closureComplete"]==true&&
        matches!(s.answers["status"].as_str(),Some("supported"|"refuted"))
}
fn context_features(s:&Interaction)->Option<Value>{
    let source=s.discourse["source"].as_str()?;
    if !registered_utterance(source)||s.discourse["independentFocus"]!=true||
        s.discourse["focus"].as_array().is_none_or(|focus|focus.is_empty()){return None;}
    let language=s.discourse["focusLanguage"].as_str().filter(|language|*language!="auto").unwrap_or(&s.language);
    if s.language!="auto"&&s.language!=language{return None;}
    Some(json!({"source":source,"focus":s.discourse["focus"],"labels":s.discourse["labels"],"language":language}))
}
// Connect clauses using exact logical identity. A literal name and a
// variable that happen to have the same spelling are different terms.
fn contextual_term(term:&Value)->Option<(bool,&str)>{
    if let Some(name)=term.as_str().filter(|name|!name.trim().is_empty()){return Some((false,name));}
    let object=term.as_object()?;
    if object.len()!=1{return None;}
    object.get("var")?.as_str().filter(|name|!name.trim().is_empty()).map(|name|(true,name))
}
fn contextual_query_atoms(meaning:&Value)->Option<Vec<Atom>>{
    if meaning["act"]!="query"||meaning.as_object()?.keys().any(|key|
        !matches!(key.as_str(),"act"|"atoms"|"composition"|"contextModel")){return None;}
    let rows=atoms(meaning).ok()?;
    let mut keys=BTreeSet::new();
    let mut variables=BTreeSet::new();
    let mut adjacent=BTreeMap::<(bool,&str),Vec<usize>>::new();
    for (i,atom) in rows.iter().enumerate(){
        let terms=atom.arguments.iter().map(contextual_term).collect::<Option<Vec<_>>>()?;
        if terms.is_empty(){return None;}
        for term in &terms{if term.0{variables.insert(term.1);}}
        if variables.len()>2||atom.predicate.trim().is_empty()||!keys.insert((atom.predicate.as_str(),atom.negative,terms.clone())){return None;}
        for term in terms{adjacent.entry(term).or_default().push(i);}

    }
    if variables.len()==2{
        // Ordered roles must come from one positive head, not from
        // coincidentally named variables in unrelated questions.
        let head=rows.first()?;
        let head_roles=head.arguments.iter().filter_map(contextual_term).filter(|(variable,_)|*variable).map(|(_,name)|name).collect::<BTreeSet<_>>();
        if head.negative||head_roles!=variables{return None;}
    }
    // Consume each term's adjacency list once. Do not silently drop a
    // detached clause, widen to OR, rename variables or reorder evidence.
    let mut reached=vec![false;rows.len()];*reached.first_mut()?=true;
    let mut frontier=vec![0];
    while let Some(i)=frontier.pop(){
        for value in &rows[i].arguments{
            for next in adjacent.remove(&contextual_term(value)?).unwrap_or_default(){
                if !reached[next]{reached[next]=true;frontier.push(next);}
            }
        }
    }
    if reached.into_iter().any(|connected|!connected){return None;}
    Some(rows)
}
const SURFACE_REPLAY:&str="native-surface-replay";
const SYMBOLIC_OFFER:&str="owner-confirmable-symbolic-interpretation";
const SYMBOLIC_LABEL:&str="owner-confirmed-symbolic-interpretation";
const CORRECTION_OFFER:&str="owner-confirmable-phrasing-correction";
const CORRECTION_LABEL:&str="owner-confirmed-phrasing-correction";
fn context_learning_example(s:&Interaction)->Option<Value>{
    if !registered_utterance(&s.source)||!qualified_query_answers(s)||s.phase!="done"||
        read_only_context(&s.meaning)||s.language!="en"||!s.text.trim_end().ends_with('?'){return None;}
    let [reading]=s.interpretations.as_array()?.as_slice() else{return None;};
    if reading["meaning"]!=s.meaning||
        s.meaning.as_object()?.keys().any(|key|!matches!(key.as_str(),"act"|"atoms"|"composition")){return None;}
    let rows=contextual_query_atoms(&s.meaning)?;
    let mut context=context_features(s)?;
    let basis=if reading["surfaceReplayed"]==true&&reading["normalizedSurface"].is_null()&&
        reading["editorialReplay"].is_null()&&reading["grammarRevision"]==s.model["grammar"]["revision"]{
        SURFACE_REPLAY
    }else if s.meaning["composition"]=="relational-discourse/1"&&
        reading["utteranceSource"]==s.source.as_str()&&reading["priorSource"]==context["source"]{
        // Joined proof verifies the answer, not the wording. Expose the
        // entire symbolic reading for the owner to confirm on the next turn.
        // The key allowlist excludes neural candidates and corrected readings.
        SYMBOLIC_OFFER
    }else{return None;};
    context["evidenceSource"]=json!(s.source);
    Some(json!({"source":s.source,"utterance":s.text,"context":context,"meaning":{"act":"query","atoms":rows},
        "basis":basis,"modelRevision":s.model["revision"],"language":s.language}))
}
// Keep only the immediately preceding, actually uninterpreted question.
fn failed_context_question(s:&Interaction)->Option<Value>{
    let no_reading=s.meaning.is_null()&&
        matches!(s.blocker["kind"].as_str(),Some("missing-predicate"|"linguistic-or-formal-evidence"))&&
        s.interpretations.as_array().is_none_or(|readings|readings.is_empty());
    let unproved_candidate=s.meaning["composition"]==LEARNED_CONTEXT&&
        s.blocker["kind"]=="contextual-query-no-provable-answer"&&
        matches!(s.answers["status"].as_str(),Some("unknown"|"conditional"));
    // Retain only the original words and independent context. Neither
    // failed parsing nor an unproved model candidate supplies a label.
    if s.phase!="blocked"||!(no_reading||unproved_candidate)||
        !registered_utterance(&s.source)||!matches!(s.language.as_str(),"en"|"auto")||
        !s.text.trim_end().ends_with('?')||s.text.trim_end().contains(['\n','\r']){return None;}
    let context=context_features(s)?;
    if context["language"]!="en"{return None;}
    Some(json!({"source":s.source,"utterance":s.text,"context":context,"modelRevision":s.model["revision"],"language":"en"}))
}
fn context_correction_example(s:&Interaction,verified:&Value)->Option<Value>{
    let earlier=&s.discourse["contextFailedQuestion"];
    let earlier_source=earlier["source"].as_str()?;
    if !registered_utterance(earlier_source)||earlier_source==s.source||earlier["modelRevision"]!=verified["modelRevision"]||
        earlier["language"]!=verified["language"]||earlier["context"]["source"]!=verified["context"]["source"]{
        return None;
    }
    let utterance=earlier["utterance"].as_str()?;
    if utterance.trim()==s.text.trim(){return None;}
    let mut context=earlier["context"].clone();
    context["evidenceSource"]=json!(earlier_source);
    context["verificationSource"]=json!(s.source);
    // This pairs two attributed inputs for the owner to compare. It does
    // not assert that they are paraphrases or bind the first as a fact.
    Some(json!({"source":earlier_source,"verificationSource":s.source,"utterance":utterance,
        "context":context,"meaning":verified["meaning"],"basis":CORRECTION_OFFER,
        "modelRevision":s.model["revision"],"language":s.language}))
}
fn contextual_receipt(s:&mut Interaction,mut receipt:Value){
    receipt["schema"]=json!("asterion.control.context-learning/1");
    receipt["feedbackSource"]=json!(s.source);
    receipt["feedbackAction"]=s.meaning["act"].clone();
    if let Some(basis)=s.context_learning_receipt["labelBasis"].as_str(){
        receipt["labelBasis"]=json!(basis);
    }
    let earlier_activation_retained=receipt["state"]=="retained-prior"&&
        receipt["activatedRevisionDuringDrain"].as_str().is_some_and(|revision|
            revision.len()==64&&revision.bytes().all(|c|c.is_ascii_hexdigit())&&receipt["activeRevision"]==revision);
    if earlier_activation_retained{receipt["earlierActivationRetained"]=json!(true);}
    let state=receipt["state"].as_str().unwrap_or("");
    if state=="training"{
        s.phase="context-adapt".into();
        s.blocker=if receipt["interrupted"]==true{json!({"kind":"interrupted"})}else{Value::Null};
    }else{
        let (text,updated)=match state{
            "activated"=>("I can use that interpretation pattern in this conversation now. I’ll still check any answer against the available evidence.",true),
            "rolled-back"=>("I restored the previous contextual learning revision.",true),
            "awaiting-independent-evidence"=>("I kept that example. I need another independently verified example before it changes how I interpret questions.",false),
            "retained-prior" if earlier_activation_retained=>
                ("An earlier candidate passed and remains active. The later candidate didn’t pass its independent check.",false),
            "retained-prior"=>("The candidate didn’t pass its independent check. I kept the prior version.",false),
            "no-change"=>("The contextual learning model didn’t change.",false),
            "requires-retained-conversation"=>("Contextual learning needs a conversation with history enabled.",false),
            "no-independent-example"=>("There’s no recent, independently verified question to learn from.",false),
            "example-changed"=>("The recent example changed. Ask the question again before saving its interpretation.",false),
            "correction-not-groundable"=>("I couldn’t match the earlier question’s roles or polarity to that interpretation. The model hasn’t changed.",false),
            _=>("I couldn’t use that example for contextual learning.",false),
        };
        s.answers=json!({"status":if updated{"learning-updated"}else{"context-learning-not-activated"}});
        s.responses.push(json!({"text":text}));s.phase="done".into();s.blocker=Value::Null;
    }
    s.context_learning_receipt=receipt;
}
fn contextual_instruction(s:&mut Interaction)->Result<bool,String>{
    let Some(action)=context_command(&s.text)else{return Ok(false);};
    s.meaning=json!({"act":action});s.pending=None;
    if !registered_utterance(&s.source){
        contextual_receipt(s,json!({"state":"requires-retained-conversation"}));return Ok(true);
    }
    let Some(target)=s.context_feedback_parent.as_deref()else{
        if action=="rollback-context"{
            contextual_receipt(s,json!({"state":"no-change"}));
        }else{contextual_receipt(s,json!({"state":"no-independent-example"}));}
        return Ok(true);
    };
    if !registered_utterance(target)||Some(target)!=context_feedback_target(&s.discourse,action){
        contextual_receipt(s,json!({"state":"example-changed"}));return Ok(true);
    }
    if action=="rollback-context"{
        let rolled_back=s.learning.contextual.rollback();
        contextual_receipt(s,json!({"state":if rolled_back{"rolled-back"}else{"no-change"}}));
    }else{
        let correction=action=="teach-context-correction";
        let example=&s.discourse[if correction{"contextCorrectionExample"}else{"contextLearningExample"}];
        if example["modelRevision"]!=s.model["revision"]||example["language"].as_str().is_none()||
            example["context"]["evidenceSource"]!=example["source"]||contextual_query_atoms(&example["meaning"]).is_none()||
            (correction&&(example["verificationSource"]!=target||example["context"]["verificationSource"]!=target||
                example["source"]==target||example["source"].as_str().is_none_or(|id|!registered_utterance(id)))){
            contextual_receipt(s,json!({"state":"no-independent-example"}));return Ok(true);
        }
        let basis=match (correction,example["basis"].as_str()){
            (true,Some(CORRECTION_OFFER))=>CORRECTION_LABEL,
            (false,Some(SYMBOLIC_OFFER))=>SYMBOLIC_LABEL,
            (false,Some(SURFACE_REPLAY)|None)=>SURFACE_REPLAY, // Existing examples required surface replay.
            _=>{contextual_receipt(s,json!({"state":"no-independent-example"}));return Ok(true);},
        };
        let utterance=example["utterance"].as_str().ok_or("E_STATE: missing contextual learning utterance")?;
        let mut receipt=match s.learning.contextual.learn(utterance,&example["context"],&example["meaning"],&s.source){
            Err(error) if correction&&error.starts_with("E_CONTEXT_EVIDENCE:")=>{
                contextual_receipt(s,json!({"state":"correction-not-groundable"}));
                return Ok(true);
            },
            outcome=>outcome?,
        };
        if receipt["evidenceAccepted"]==true{receipt["labelBasis"]=json!(basis);}
        contextual_receipt(s,receipt);
    }
    Ok(true)
}
fn contextual_infer(s:&mut Interaction)->bool{
    if !registered_utterance(&s.source){return false;}
    let Some(context)=context_features(s)else{return false;};
    let Some(proposed)=s.learning.contextual.infer(&s.text,&context)else{return false;};
    let Some(rows)=contextual_query_atoms(&proposed)else{return false;};
    let coordinated_negation=rows.len()>1&&rows.iter().any(|atom|atom.negative);
    let two_answer_roles=rows.iter().flat_map(|atom|atom.arguments.iter())
        .filter_map(contextual_term).filter(|(variable,_)|*variable).map(|(_,name)|name)
        .collect::<BTreeSet<_>>().len()==2;
    let provenance=&proposed["contextModel"];
    let role_transfer=provenance["groundedRoleTransfer"]==true;
    if role_transfer{
        let grounded=|arg:&Value|{
            let Some(id)=arg.as_str()else{return false;};
            context["labels"].get(id).is_some_and(Value::is_string)||
                context["focus"].as_array().into_iter().flatten().any(|atom|
                    atom["arguments"].as_array().is_some_and(|args|args.contains(arg)))
        };
        if rows.len()!=1||!rows[0].arguments.iter().all(grounded){return false;}
    }
    if proposed["composition"]!=LEARNED_CONTEXT||provenance["readOnly"]!=true||
        provenance["heldOutQualified"]!=true||provenance["priorSource"]!=context["source"]||
        provenance["joinedAtoms"].as_u64()!=u64::try_from(rows.len()).ok()||
        (coordinated_negation&&provenance["coordinatedNegation"]!=true)||
        (two_answer_roles&&provenance["twoAnswerRoles"]!=true){return false;}
    // Do not carry output-controlled instructions or authority-bearing fields.
    let Some(language)=context["language"].as_str().filter(|language|*language!="auto")else{return false;};
    if s.language=="auto"{s.language=language.into();}
    s.meaning=json!({"act":"query","atoms":rows,"composition":LEARNED_CONTEXT,"contextModel":proposed["contextModel"]});
    s.interpretations=json!([{"meaning":s.meaning,"utteranceSource":s.source,"surfaceReplayed":false,
        "interpretationAuthority":"tentative-read-only-proposal"}]);
    s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;
    true
}

fn known_query_terms(s:&Interaction)->impl Iterator<Item=&str>+'_{
    let facts=s.knowledge.bases.iter().filter(move |fact|!fact.epistemic.conditional()&&fact.valid.contains(s.time))
        .flat_map(|fact|fact.atom.arguments.iter()).filter_map(Value::as_str);
    let focus=s.discourse["focus"].as_array().filter(|_|s.discourse["independentFocus"]==true)
        .into_iter().flatten().flat_map(|atom|atom["arguments"].as_array().into_iter().flatten()).filter_map(Value::as_str);
    facts.chain(focus)
}
fn named_query_candidates(s:&Interaction,words:&[&str])->BTreeSet<String>{
    let name=words.join(" ");
    let labels=&s.discourse["labels"];
    let independent=s.discourse["independentFocus"]==true;
    // A surviving spelling is not evidence that its former referent still exists.
    known_query_terms(s).filter(|canonical|canonical.to_lowercase()==name||
        (independent&&labels.get(*canonical).and_then(Value::as_str).is_some_and(|alias|alias.to_lowercase()==name)))
        .map(str::to_owned).collect()
}
fn independently_named_term(s:&Interaction,words:&[&str])->Option<Value>{
    if words.is_empty(){return None;}
    let mut resolved=named_query_candidates(s,words);
    if resolved.len()!=1{return None;}
    resolved.pop_first().map(Value::String)
}
fn english_dual_role_surface(s:&Interaction)->bool{
    if !matches!(s.language.as_str(),"en"|"auto"){return false;}
    let Some(body)=s.text.trim().strip_suffix('?')else{return false;};
    let lower=body.to_lowercase();
    let head=lower.split_whitespace().take_while(|word|*word!="and").collect::<Vec<_>>();
    matches!(head.as_slice(),["who",_,"what"])
}
fn compose_english_answer_roles(s:&mut Interaction)->bool{
    if !english_dual_role_surface(s){return false;}
    let Some(body)=s.text.trim().strip_suffix('?')else{return false;};
    if body.contains(['\n','\r'])||
        !body.chars().all(|c|c.is_alphanumeric()||c.is_whitespace()||matches!(c,'-'|'_'|'\''|'’')){
        return false;
    }
    let lower=body.to_lowercase();
    let words=lower.split_whitespace().collect::<Vec<_>>();
    let mut clauses=words.split(|word|*word=="and");
    // Ordered wh roles introduce independent variables; neither the object
    // word "what" nor a same-spelled variable becomes an entity constant.
    let Some(["who",relation,"what"])=clauses.next()else{return false;};
    let Some(predicate)=dialogue::relation(relation)else{return false;};
    let person=json!({"var":"answer"});
    let thing=json!({"var":"answer2"});
    let mut rows=vec![Atom{predicate:predicate.to_owned(),arguments:vec![person.clone(),thing.clone()],negative:false}];
    for clause in clauses{
        let mut relations=clause.iter().enumerate().filter_map(|(i,word)|dialogue::relation(word).map(|predicate|(i,predicate)));
        let Some((at,predicate))=relations.next()else{return false;};
        if relations.next().is_some(){return false;}
        let (subject,negative)=match &clause[..at]{
            [before @ ..,"do"|"does","not"]=>(before,true),
            [before @ ..,"do"|"does"]=>(before,false),
            before=>(before,false),
        };
        let left=match subject{
            []|["the","same","person"]=>Some(person.clone()),
            ["the","same","object"|"thing"]=>Some(thing.clone()),
            words=>independently_named_term(s,words),
        };
        let right=match &clause[at+1..]{
            // The local object binder supplies "it" only in a coordinated
            // continuation that inherited the starting subject.
            ["it"] if subject.is_empty()=>Some(thing.clone()),
            ["the","same","object"|"thing"]=>Some(thing.clone()),
            ["the","same","person"]=>Some(person.clone()),
            words=>independently_named_term(s,words),
        };
        let (Some(left),Some(right))=(left,right)else{return false;};
        rows.push(Atom{predicate:predicate.to_owned(),arguments:vec![left,right],negative});
    }
    let meaning=json!({"act":"query","atoms":rows,"composition":"relational-discourse/1"});
    if contextual_query_atoms(&meaning).is_none(){return false;}
    s.interpretations=json!([{"meaning":meaning,"utteranceSource":s.source,"priorSource":s.discourse["source"],
        "independentComposition":"english-ordered-wh-roles/1","surfaceReplayed":false}]);
    s.meaning=meaning;s.language="en".into();s.phase="interpret".into();s.blocker=Value::Null;
    true
}

fn source_edit_target(word:&str)->Option<&str>{
    let name=word.trim_matches(|c|matches!(c,'`'|'\''|'"'|'('|')'|'['|']'|','|';'|':'|'?'|'!'|'.'))
        .rsplit(['/', '\\']).next()?;
    let (stem,extension)=name.rsplit_once('.')?;
    if stem.is_empty()||!matches!(extension,"py"|"java")||
        !stem.chars().all(|c|c.is_alphanumeric()||matches!(c,'_'|'-'|'.')){return None;}
    Some(name)
}
fn clarify_source_edit(s:&mut Interaction)->bool{
    if !matches!(s.language.as_str(),"en"|"auto")||s.text.contains(['\n','\r']){return false;}
    let lower=s.text.trim().to_ascii_lowercase();
    let tokens=lower.split_whitespace().collect::<Vec<_>>();
    let mut words=tokens.as_slice();
    // Read a verb and an explicit programming target, never a path for the host.
    // Other speech acts, explicit catalog calls and formal computations keep
    // their existing routes. No file is fetched or assumed selected here.
    if let ["can"|"could"|"would","you",tail @ ..]=words{words=tail;}
    if let ["please",tail @ ..]=words{words=tail;}
    let [verb,tail @ ..]=words else{return false;};
    if !matches!(*verb,"edit"|"fix"|"repair"|"change"|"modify"|"update"|"refactor"|"rename"|"correct"|"implement"|"add"|"remove"){
        return false;
    }
    let names=tail.iter().filter_map(|word|source_edit_target(word)).collect::<BTreeSet<_>>();
    let language=tail.iter().find_map(|word|match word.trim_matches(|c:char|!c.is_alphanumeric()){
        "python"=>Some("Python"),"java"=>Some("Java"),_=>None,
    });
    let code_role=tail.iter().any(|word|matches!(word.trim_matches(|c:char|!c.is_alphanumeric()),
        "code"|"file"|"source"|"module"|"class"|"method"|"function"));
    if names.is_empty()&&!(language.is_some()&&code_role){return false;}
    let detail=if names.len()>1{
        "Select the exact project source revision you want to edit first, then resend that file’s edit request. No files were opened or changed."
    }else{
        "Attach the exact project source revision, then resend the edit request. A filename in the message doesn’t select a revision. No files were opened or changed."
    };
    s.meaning=json!({"schema":"asterion.control.source-edit-intent/1","act":"request-source-edit",
        "utteranceSource":s.source,"sourceSelected":false,"editProposed":false,"effectsAuthorized":false});
    s.answers=json!({"status":"needs-source-selection"});
    s.interpretations=json!([{"meaning":s.meaning,"interpretationAuthority":"source-selection-required"}]);
    s.pending=None;
    reject(s,"invocation",json!(detail));
    true
}

fn advance_original_read_scope(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
    if s.pending.is_none(){
        if source_agenda::run(s,grant,cancel)?{return Ok(());}
        if !objective_executive::source_tried(s,"shared-context-proposition-proof")&&dialogue::proposition_context_first(s,grant,cancel)?{objective_executive::selected(s,"shared-context-proposition-proof");return Ok(());}
        if !objective_executive::source_tried(s,"shared-context-meaning-template")&&dialogue::contextual_template_first(s,grant,cancel)?{objective_executive::selected(s,"shared-context-meaning-template");return Ok(());}
    }
    if objective_executive::active_read_reconsideration(s)&&s.pending.is_none()&&!objective_executive::has_common_source_parse_checkpoint(s)&&objective_executive::common_source_parse_meaning(s).is_none(){
        // All admissible alternate source mechanisms were considered on
        // the same original question. Do not spend another grant deriving
        // the identical already retained ordinary language parse.
        reject(s,"original-read-alternatives-exhausted",json!({"actualOriginalMeaning":s.meaning,"actualNativeSourceAlternativesExhaustedForCurrentEvidence":true,"externalEffectsAuthorized":false}));return Ok(());
    }
    let structured=source_requested_operation::structured_literal_receipt(&s.text);let mut request=json!({"model":s.model,"text":source_requested_operation::linguistic_source_text(&s.text),"grant":grant,"compoundComprehension":true});
    if s.language!="auto"{request["language"]=json!(s.language);}
    if objective_executive::common_source_parse_attempted(s)&&matches!(s.language.as_str(),"auto"|"en"){request["editorialReplay"]=json!(true);}
    if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}else if let Some(cp)=objective_executive::take_common_source_parse_checkpoint(s){request["checkpoint"]=cp;}
    let cached=if request.get("checkpoint").is_none(){objective_executive::take_common_parse(s)}else{None};let reused=cached.is_some();let mut result=if let Some(value)=cached{value}else{language::parse(&request,cancel)?};if let Some(receipt)=&structured{result["actualOriginalStructuredLiteralSource"]=receipt.clone();result["actualFullLinguisticScopeNotClaimedByPrefix"]=json!(true);}let terminal=result["state"]!="suspended";
    experience(s,"language.parse-original-read-scope",if reused{0}else{result["progress"]["grantWork"].as_u64().unwrap_or(0)},terminal.then_some(result["state"]=="understood"),Value::Null);
    s.interpretations=result["interpretations"].clone();
    if !terminal{s.pending=Some(result["checkpoint"].clone());s.blocker=json!({"kind":result["suspension"],"detail":result["verificationDiagnostic"],"policyBoundary":result["policyBoundary"]});return Ok(());}
    s.pending=None;
    if structured.is_none()&&result["state"]=="understood"&&result["interpretations"].as_array().is_some_and(|r|r.len()==1)&&compound::is_read_only(&result["interpretations"][0]["meaning"]){
        s.meaning=result["interpretations"][0]["meaning"].clone();s.phase="interpret".into();s.blocker=Value::Null;objective_executive::selected(s,"shared-native-query-meaning");return Ok(());
    }
    // A structural/context hypothesis may recover an unfamiliar query;
    // the common interpret guard admits only an actual read-only meaning.
    if !objective_executive::source_tried(s,"shared-open-scoped-query")&&open_dialogue::scoped_query_first(s,grant,cancel)?||!objective_executive::source_tried(s,"shared-foreign-factorized-semantic-proof")&&dialogue::foreign_factorized_first(s,grant,cancel)?{return Ok(());}
    reject(s,"original-read-scope-unresolved",json!({"actualOriginalScopeInterpretations":s.interpretations,"actualOriginalScopeMeaningNotEstablished":true,"externalEffectsAuthorized":false}));Ok(())
}

fn step(s:&mut Interaction,grant:&Value,time:Option<i64>,cancel:&AtomicBool)->Result<(),String>{
    match s.phase.as_str(){
        "source-composed-proof"=>dialogue::composed_scope_advance(s,grant,cancel)?,
        "source-structural-analogy"=>dialogue::structural_analogy_advance(s,grant,cancel)?,
        "source-structural-analogy-inference"=>dialogue::structural_transfer_advance(s,grant,cancel)?,
        "visual-page-translation"=>visual_page_translation::advance(s,grant,cancel)?,
        "evidence-acquire"=>evidence::advance(s,grant,cancel)?,
        "cross-context-correction-resolve"=>dialogue::advance_cross_context_correction(s,grant,cancel)?,
        "typed-source-query-evaluate"=>open_dialogue::advance_typed_source_query(s,grant,cancel)?,
        "source-owner-definition-evaluate"=>dialogue::advance_owner_definition(s,grant,cancel)?,
        "source-context-contrast"=>dialogue::advance_context_contrast(s,grant,cancel)?,
        "source-proposition-proof"=>dialogue::advance_contextual_proof(s,grant,cancel)?,
        "source-revision-impact"=>dialogue::advance_source_revision_impact(s,grant,cancel)?,
        "document-semantic-pending"=>document_question_dialogue::advance_deferred(s,grant,cancel)?,
        "document-original-query-proof"=>document_native_query_proof::advance(s,grant,cancel)?,
        "semantic-publication"=>semantic_publication::advance(s,grant,cancel)?,
        "reviewed-prerequisite-admission"=>advance_reviewed_planning(s,grant)?,
        "adapt"=>adaptation::advance(s,grant,cancel)?,
        "paraphrase-adapt"=>paraphrase_feedback::advance(s,grant,cancel)?,
        "paraphrase-parse"=>paraphrase_feedback::advance_candidate(s,grant,cancel)?,
        "objective-understand"=>objective_understanding::advance(s,grant,cancel)?,
        "joint-discourse-acquire"=>open_dialogue::advance_joint_reference(s,grant,cancel)?,
        "mixed-source-acquire"=>open_dialogue::advance_mixed_source(s,grant,cancel)?,
        "original-native-construction"=>original_construction::advance(s,grant,cancel)?,
        "learned-native-conversation"=>learned_dialogue::advance(s,grant,cancel)?,
        "original-native-program-execution"=>original_construction::advance_run(s,grant,cancel)?,
        "native-computation-skill-execution"=>native_skill_dialogue::advance(s,grant,cancel)?,
        "project-competence-workflow"=>project_competence_dialogue::advance(s,grant,cancel)?,
        "source-goal-dependency-search"=>autonomous_goal_dialogue::advance_search(s,grant,cancel)?,
        "conversation-sequence"=>dialogue::sequence_advance(s,grant,cancel)?,
        "research-claim-comparison"=>research_compare::advance(s,grant,cancel)?,
        "source-grounded-research-synthesis"=>research_source_dialogue::advance(s,grant,cancel)?,
        "integration-document-report"=>{integration_dialogue::report(s,grant,cancel)?;},
        "original-native-acquisition"=>original_construction::advance_acquisition(s,grant,cancel)?,
        "joint-context-adapt"=>joint_meaning::advance_learning(s,grant,cancel)?,
        "joint-source-adapt"=>joint_meaning::advance_source_learning(s,grant,cancel)?,
        "context-adapt"=>{
            let receipt=s.learning.contextual.advance(grant["work"].as_u64().unwrap_or(10000),cancel)?;
            let used=receipt["workThisGrant"].as_u64().unwrap_or(0);
            s.total_work=s.total_work.saturating_add(used);
            contextual_receipt(s,receipt);
        },
        "parse-native"|"parse"=>{
            let _exact_visual_graph_scope=visual_context_graph::request_scope();
            objective_executive::ensure(s)?;
            if objective_executive::read_only_scope(s){return advance_original_read_scope(s,grant,cancel);}
            // A source-pinned owner response to an actual earlier meaning
            // distinction is contextual continuation, not a new arithmetic
            // objective. The exact current prompt and source lease must be
            // revalidated by the frontier before it can consume the turn.
            if s.pending.is_none()&&meaning_frontier::choose(s,grant,cancel)?{objective_executive::selected(s,"meaning_frontier::choose");return Ok(());}
            let parse_before=s.total_work;
            // Ordinary text reaches the common native compositional parser
            // before a specialist claims a matching phrase. Source-bound
            // questions and explicit pending choices instead use the common
            // structural contract and their existing reviewed evidence.
            if objective_executive::should_common_parse(s){
                objective_executive::common_parse_started(s);
                let structured=source_requested_operation::structured_literal_receipt(&s.text);let mut request=json!({"model":s.model,"text":source_requested_operation::linguistic_source_text(&s.text),"grant":grant,"compoundComprehension":true});
                if s.language!="auto"{request["language"]=json!(s.language);}
                if matches!(s.language.as_str(),"en"|"auto"){request["editorialReplay"]=json!(true);}
                if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
                let mut result=language::parse(&request,cancel)?;if let Some(receipt)=&structured{result["actualOriginalStructuredLiteralSource"]=receipt.clone();result["actualFullLinguisticScopeNotClaimedByPrefix"]=json!(true);}let terminal=result["state"]!="suspended";
                experience(s,"language.parse",result["progress"]["grantWork"].as_u64().unwrap_or(0),terminal.then_some(matches!(result["state"].as_str(),Some("understood"|"compound-understood"))),Value::Null);
                s.interpretations=result["interpretations"].clone();
                if !terminal{s.pending=Some(result["checkpoint"].clone());s.blocker=json!({"kind":result["suspension"],"detail":result["verificationDiagnostic"],"policyBoundary":result["policyBoundary"]});return Ok(());}
                s.pending=None;s.blocker=Value::Null;
                // Preserve productive shared source representations before
                // adopting a closed-language hypothesis. Existing verified
                // source proof candidates still compete in the common agenda.
                let available=grant["work"].as_u64().unwrap_or(0).saturating_sub(s.total_work.saturating_sub(parse_before));
                if available>0&&source_activity_lifecycle_context::needs_original_contract(s,&result){let mut source_grant=grant.clone();source_grant["work"]=json!(available);objective_executive::prepare(s,&source_grant,cancel)?;}
                let competing_source_proof=source_activity_lifecycle_context::available(s);
                if structured.is_none()&&!competing_source_proof&&result["state"]=="compound-understood"&&result["compoundInterpretation"]["complete"]==true&&result["compoundInterpretation"]["fullyUnderstood"]==true{
                    objective_executive::finish_common_parse(s);objective_executive::selected(s,"ordinary-native-compound-meaning");compound::begin(s,&result)?;return Ok(());
                }
                if structured.is_none()&&!competing_source_proof&&result["state"]=="understood"&&result["interpretations"].as_array().is_some_and(|r|r.len()==1&&r[0]["surfaceReplayed"]==true&&compound::is_read_only(&r[0]["meaning"])){
                    let interpretation=&result["interpretations"][0];let tree=&interpretation["tree"];
                    let language=tree["nodes"].as_array().and_then(|nodes|nodes.iter().find(|node|node["id"]==tree["root"])).and_then(|node|node["features"]["language"].as_str());
                    if s.language!="auto"||language.is_some(){if s.language=="auto"{s.language=language.unwrap().into();}
                        lexical_context::clear_pending(s);s.meaning=interpretation["meaning"].clone();s.phase="interpret".into();objective_executive::finish_common_parse(s);objective_executive::selected(s,"ordinary-native-compositional-language");return Ok(());}
                }
                // The exact partial or unresolved parser result remains
                // available to structural/source specialists and the same
                // fallback logic; no second identical parse is necessary.
                objective_executive::retain_common_parse(s,result);
            }
            let mut remainder=grant.clone();let left=grant["work"].as_u64().unwrap_or(0).saturating_sub(s.total_work.saturating_sub(parse_before));if left==0{return Ok(());}remainder["work"]=json!(left);let grant=&remainder;
            objective_executive::prepare(s,grant,cancel)?;
            // An exact typed literal invocation and retained competence are
            // common source-agenda evidence, before unrelated prose
            // continuation hypotheses. The selected pure capsule still
            // uses the same native objective/qualification path.
            if s.pending.is_none()&&native_skill_dialogue::has_structured_native_computation(s)&&source_agenda::run(s,grant,cancel)?{return Ok(());}
            // A typed source operand is carried through the ordinary shared
            // objective, not interpreted again as independent prose.
            // Exact named skill invocations have already entered the common
            // agenda above. Unfamiliar objectives use the same general
            // semantic acquisition and capability selection as any request.
            if s.pending.is_none()&&!native_skill_dialogue::has_structured_native_computation(s)&&source_requested_operation::structured_literal_receipt(&s.text).is_some()&&objective_understanding::begin(s,false){
                objective_executive::selected(s,"common-native-structured-objective-understanding");return Ok(());
            }
            if s.pending.is_none()&&dialogue::scoped_correction_choice_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::scoped_correction_choice_first");return Ok(());}
            if s.pending.is_none()&&dialogue::contextual_template_resume(s,grant,cancel)?{objective_executive::selected(s,"dialogue::contextual_template_resume");return Ok(());}
            if s.pending.is_none()&&dialogue::contextual_template_choose(s)?{objective_executive::selected(s,"dialogue::contextual_template_choose");return Ok(());}
            if s.pending.is_none()&&s.evidence.is_empty()&&formal_discourse::begin(s,grant,cancel)?{return Ok(());}
            // Exact owner choices and active source continuation have a
            // different authority and meaning from a fresh read request.
            // Resolve them against their retained reviewed scope first.
            if s.pending.is_none()&&integration_dialogue::choose(s,grant,cancel)?{objective_executive::selected(s,"integration_dialogue::choose");return Ok(());}
            if s.pending.is_none()&&autonomous_goal_dialogue::resume(s,grant,cancel)?{objective_executive::selected(s,"autonomous_goal_dialogue::resume");return Ok(());}
            if s.pending.is_none()&&objective_understanding::choose(s,grant,cancel)?{objective_executive::selected(s,"objective_understanding::choose");return Ok(());}
            if s.pending.is_none()&&semantic_choice::choose(s,grant)?{objective_executive::selected(s,"semantic_choice::choose");return Ok(());}
            if s.pending.is_none()&&open_dialogue::choose_joint_reference(s,grant,cancel)?{objective_executive::selected(s,"open_dialogue::choose_joint_reference");return Ok(());}
            if s.pending.is_none()&&open_dialogue::choose(s,grant,cancel)?{objective_executive::selected(s,"open_dialogue::choose");return Ok(());}
            if s.pending.is_none()&&dialogue::conversation_graph_choose(s)?{objective_executive::selected(s,"dialogue::conversation_graph_choose");return Ok(());}
            if s.pending.is_none()&&dialogue::role_transfer_choose(s,grant,cancel)?{objective_executive::selected(s,"dialogue::role_transfer_choose");return Ok(());}
            if s.pending.is_none()&&dialogue::foreign_event_continuation_choose(s,grant,cancel)?{objective_executive::selected(s,"dialogue::foreign_event_continuation_choose");return Ok(());}
            if s.pending.is_none()&&dialogue::foreign_event_choose(s,grant,cancel)?{objective_executive::selected(s,"dialogue::foreign_event_choose");return Ok(());}
            if s.pending.is_none()&&dialogue::foreign_reference_choose(s,grant,cancel)?{objective_executive::selected(s,"dialogue::foreign_reference_choose");return Ok(());}
            if s.pending.is_none()&&dialogue::intent_context_choose(s,grant,cancel)?{objective_executive::selected(s,"dialogue::intent_context_choose");return Ok(());}
            if s.pending.is_none()&&project_source_method_dialogue::explicit_continuation(s)?&&project_source_method_dialogue::answer(s,grant,cancel)?{objective_executive::selected(s,"project-source-method-reviewed-continuation");return Ok(());}
            // The common source agenda selects real source proof mechanisms
            // from the original objective and existing evidence. All of its
            // candidates share this same contribution and continuation path.
            if s.pending.is_none()&&dialogue::prepare_question_agenda(s,grant,cancel)?{objective_executive::selected(s,"dialogue::prepare_question_agenda");return Ok(());}
            if s.pending.is_none()&&source_agenda::run(s,grant,cancel)?{return Ok(());}
            if s.pending.is_none()&&operational_self_dialogue::begin(s,grant,cancel)?{objective_executive::selected(s,"operational_self_dialogue::begin");return Ok(());}
            if s.pending.is_none()&&event_comparison::answer(s,grant,cancel)?{objective_executive::selected(s,"event_comparison::answer");return Ok(());}
            if s.pending.is_none()&&semantic_scene_creation::begin(s,grant,cancel)?{objective_executive::selected(s,"semantic_scene_creation::begin");return Ok(());}
            if s.pending.is_none()&&visual_output_dialogue::begin(s,grant,cancel)?{objective_executive::selected(s,"visual_output_dialogue::begin");return Ok(());}
            if s.pending.is_none()&&matches!(s.language.as_str(),"en"|"auto"){
                if let Some((premises,hypothesis))=super::compositional_entailment::surface(&s.text){
                    let receipt=super::compositional_entailment::execute(&json!({"premises":premises,"hypothesis":hypothesis,"grant":grant}),cancel)?;
                    if let Some(text)=super::compositional_entailment::answer(&receipt){
                        s.meaning=json!({"act":"formal-computation","composition":"explicit-conditional-entailment/1","utteranceSource":s.source});
                        s.answers=json!({"status":"formal-computed","formalEntailment":receipt,"worldFactsAsserted":false,"naturalLanguageAcquired":false});
                        s.responses.push(json!({"state":"computed","text":text,"formalEntailment":receipt,"naturalLanguageAcquired":false}));
                        s.language="en".into();s.phase="done".into();s.blocker=Value::Null;
                        return Ok(());
                    }
                }
            }
            if s.pending.is_none()&&dialogue::explanation_purpose_first(s)?{objective_executive::selected(s,"dialogue::explanation_purpose_first");return Ok(());}
            if s.pending.is_none()&&dialogue::context_resume_choose(s,grant,cancel)?{objective_executive::selected(s,"dialogue::context_resume_choose");return Ok(());}
            if s.pending.is_none()&&dialogue::planned_sequence_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::planned_sequence_first");return Ok(());}
            if s.pending.is_none()&&dialogue::role_equivalence_teach(s,grant,cancel)?{objective_executive::selected(s,"dialogue::role_equivalence_teach");return Ok(());}
            if s.pending.is_none()&&dialogue::pragmatic_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::pragmatic_first");return Ok(());}
            if s.pending.is_none()&&dialogue::interlingual_class_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::interlingual_class_first");return Ok(());}
            if s.pending.is_none()&&dialogue::contrastive_pending(s)&&dialogue::interpret(s,grant,cancel)?{objective_executive::selected(s,"dialogue::contrastive_pending");return Ok(());}
            if s.pending.is_none()&&dialogue::japanese_case_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::japanese_case_first");return Ok(());}
            if s.pending.is_none()&&dialogue::historical_owner_recall_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::historical_owner_recall_first");return Ok(());}
            if s.pending.is_none()&&dialogue::project_intent_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::project_intent_first");return Ok(());}
            if s.pending.is_none()&&dialogue::proposition_context_choose(s,grant,cancel)?{objective_executive::selected(s,"dialogue::proposition_context_choose");return Ok(());}
            if s.pending.is_none()&&open_dialogue::mixed_source_first(s,grant,cancel)?{objective_executive::selected(s,"open_dialogue::mixed_source_first");return Ok(());}
            if s.pending.is_none()&&dialogue::foreign_event_continuation_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::foreign_event_continuation_first");return Ok(());}
            if s.pending.is_none()&&!objective_executive::source_tried(s,"shared-foreign-factorized-semantic-proof")&&dialogue::foreign_factorized_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::foreign_factorized_first");return Ok(());}
            if s.pending.is_none()&&dialogue::cross_context_correction_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::cross_context_correction_first");return Ok(());}
            if s.pending.is_none()&&dialogue::composed_scope_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::composed_scope_first");return Ok(());}
            if s.pending.is_none()&&dialogue::conversation_graph_foreign_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::conversation_graph_foreign_first");return Ok(());}
            if s.pending.is_none()&&dialogue::owner_lexeme_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::owner_lexeme_first");return Ok(());}
            if s.pending.is_none()&&!objective_executive::source_tried(s,"shared-foreign-native-role-query")&&dialogue::foreign_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::foreign_first");return Ok(());}
            if s.pending.is_none()&&!objective_executive::source_tried(s,"shared-open-scoped-query")&&open_dialogue::scoped_query_first(s,grant,cancel)?{objective_executive::selected(s,"open_dialogue::scoped_query_first");return Ok(());}
            if s.pending.is_none()&&dialogue::scenario_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::scenario_first");return Ok(());}
            if s.pending.is_none()&&!objective_executive::source_tried(s,"shared-original-event-reasoning")&&dialogue::source_event_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::source_event_first");return Ok(());}
            if s.pending.is_none()&&!objective_executive::source_tried(s,"shared-original-hypothesis")&&dialogue::general_hypothesis_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::general_hypothesis_first");return Ok(());}
            if s.pending.is_none()&&dialogue::pattern_first(s)?{objective_executive::selected(s,"dialogue::pattern_first");return Ok(());}
            if s.pending.is_none()&&dialogue::narrative_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::narrative_first");return Ok(());}
            if s.pending.is_none()&&dialogue::author_adaptation_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::author_adaptation_first");return Ok(());}
            if s.pending.is_none()&&dialogue::conditional_goal_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::conditional_goal_first");return Ok(());}
            if s.pending.is_none()&&dialogue::goal_deliberation_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::goal_deliberation_first");return Ok(());}
            if s.pending.is_none()&&dialogue::source_revision_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::source_revision_first");return Ok(());}
            if s.pending.is_none()&&dialogue::context_resume_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::context_resume_first");return Ok(());}
            if s.pending.is_none()&&!objective_executive::source_tried(s,"shared-context-proposition-proof")&&dialogue::proposition_context_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::proposition_context_first");return Ok(());}
            if s.pending.is_none()&&!objective_executive::source_tried(s,"shared-retained-concept-context")&&dialogue::concept_context_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::concept_context_first");return Ok(());}
            if s.pending.is_none()&&dialogue::intent_context_review(s,grant,cancel)?{objective_executive::selected(s,"dialogue::intent_context_review");return Ok(());}
            if s.pending.is_none()&&dialogue::judgment_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::judgment_first");return Ok(());}
            if s.pending.is_none()&&!objective_executive::source_tried(s,"shared-structural-analogy")&&dialogue::structural_analogy_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::structural_analogy_first");return Ok(());}
            if s.pending.is_none()&&dialogue::concept_induction_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::concept_induction_first");return Ok(());}
            if s.pending.is_none()&&dialogue::long_form_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::long_form_first");return Ok(());}
            if s.pending.is_none()&&!objective_executive::source_tried(s,"shared-retained-topic-proof")&&dialogue::topic_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::topic_first");return Ok(());}
            // The common original obligations decide whether indivisible
            // construction may compete before conversational segmentation.
            // No new domain vocabulary is consulted. Existing source and
            // pure-construction admission still decides whether it can help.
            // An unrecognized objective keeps the ordinary sequence route.
            let whole_outcome_considered=s.pending.is_none()&&objective_executive::pending_original_directed_outcome(s);
            if whole_outcome_considered&&original_construction::begin(s,grant,cancel)?{objective_executive::selected(s,"original_construction::begin");return Ok(());}
            if s.pending.is_none()&&dialogue::sequence_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::sequence_first");return Ok(());}
            if s.pending.is_none()&&dialogue::modal_context_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::modal_context_first");return Ok(());}
            if s.pending.is_none()&&dialogue::conversation_graph_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::conversation_graph_first");return Ok(());}
            if s.pending.is_none()&&open_dialogue::structural_priority(s,grant,cancel)?{objective_executive::selected(s,"open_dialogue::structural_priority");return Ok(());}
            if s.pending.is_none()&&open_dialogue::rule_first(s,grant,cancel)?{objective_executive::selected(s,"open_dialogue::rule_first");return Ok(());}
            if s.pending.is_none()&&!objective_executive::source_tried(s,"shared-context-meaning-template")&&dialogue::contextual_template_first(s,grant,cancel)?{objective_executive::selected(s,"dialogue::contextual_template_first");return Ok(());}
            if s.pending.is_none()&&open_dialogue::elliptical_query(s)?{objective_executive::selected(s,"open_dialogue::elliptical_query");return Ok(());}
            // A source-derived open predicate must not enter the older
            // ellipsis correction grammar, which can misread a whole new
            // clause as a replacement object and retract a valid fact.
            if s.pending.is_none()&&open_dialogue::correction_requested(s)&&objective_understanding::begin(s,false){
                s.objective_analysis["openCorrectionOnly"]=json!(true);return Ok(());
            }
            if s.pending.is_none()&&joint_meaning::choose(s,grant)?{objective_executive::selected(s,"joint_meaning::choose");return Ok(());}
            if s.pending.is_none()&&product_dialogue::choose(s)?{objective_executive::selected(s,"product_dialogue::choose");return Ok(());}
            if s.pending.is_none()&&product_dialogue::example(s)?{objective_executive::selected(s,"product_dialogue::example");return Ok(());}
            if s.pending.is_none()&&integration_dialogue::report(s,grant,cancel)?{objective_executive::selected(s,"integration_dialogue::report");return Ok(());}
            if s.pending.is_none()&&hybrid_workflow_dialogue::begin(s,grant,cancel)?{objective_executive::selected(s,"hybrid_workflow_dialogue::begin");return Ok(());}
            if s.pending.is_none()&&native_skill_dialogue::begin(s,grant,cancel)?{objective_executive::selected(s,"native_skill_dialogue::begin");return Ok(());}
            if s.pending.is_none()&&project_competence_dialogue::begin(s,grant,cancel)?{objective_executive::selected(s,"project_competence_dialogue::begin");return Ok(());}
            if s.pending.is_none()&&integration_dialogue::run_skill(s)?{objective_executive::selected(s,"integration_dialogue::run_skill");return Ok(());}
            if s.pending.is_none()&&integration_dialogue::create_skill(s,grant,cancel)?{objective_executive::selected(s,"integration_dialogue::create_skill");return Ok(());}
            if s.pending.is_none()&&!whole_outcome_considered&&original_construction::begin(s,grant,cancel)?{objective_executive::selected(s,"original_construction::begin");return Ok(());}
            if s.pending.is_none()&&product_dialogue::try_system(s,grant["memoryBytes"].as_u64().unwrap_or(64<<20),cancel)?{objective_executive::selected(s,"product_dialogue::try_system");return Ok(());}
            if s.pending.is_none()&&lexical_context::interpret_pending(s,grant)?{objective_executive::selected(s,"lexical_context::interpret_pending");return Ok(());}
            if s.pending.is_none()&&paraphrase_feedback::instruction(s)?{goal_input::clear(s);lexical_context::clear_pending(s);return Ok(());}
            if s.pending.is_none()&&contextual_instruction(s)?{goal_input::clear(s);lexical_context::clear_pending(s);return Ok(());}
            if s.pending.is_none()&&goal_input::interpret(s,grant)?{lexical_context::clear_pending(s);return Ok(());}
            if s.pending.is_none()&&concept_input::explicit(s,grant,cancel)?{goal_input::clear(s);lexical_context::clear_pending(s);return Ok(());}
            if s.pending.is_none(){
                if !s.evidence.is_empty()&&formal_discourse::begin(s,grant,cancel)?{return Ok(());}
                if let Some((source,french,explicit))=equations::surface(&s.text,&s.language){
                    // Explicit solve requests are interpreted as formal math.
                    // Bare expressions must first parse completely; prose
                    // containing a digit and '=' cannot preempt acquired meaning.
                    if explicit||equations::parse(&source,cancel,grant["memoryBytes"].as_u64().unwrap_or(64<<20)).is_ok(){
                        goal_input::clear(s);lexical_context::clear_pending(s);
                        if french{s.language="fr".into();}else if s.language=="auto"{s.language="en".into();}
                        s.meaning=json!({"act":"formal-computation","composition":"linear-equations","source":source});
                        s.phase="formal".into();s.blocker=Value::Null;return Ok(());
                    }
                }
            }
            // The original phase name remains the compatibility route; a
            // pre-upgrade checkpoint continues against its original input.
            let exact=s.phase=="parse-native";
            let surface=if exact{s.text.clone()}else{chat_surface(&s.model,&s.text)};
            let mut request=json!({"model":s.model,"text":surface,"grant":grant});if exact{request["compoundComprehension"]=json!(true);}
            if s.language!="auto"{request["language"]=json!(s.language);}
            if exact&&matches!(s.language.as_str(),"en"|"auto"){request["editorialReplay"]=json!(true);}
            if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}else if exact{if let Some(cp)=objective_executive::take_common_source_parse_checkpoint(s){request["checkpoint"]=cp;}}
            let previous=if request.get("checkpoint").is_none(){objective_executive::take_common_parse(s)}else{None};let already_evaluated=previous.is_some();
            let result=if let Some(result)=previous{result}else{language::parse(&request,cancel)?};s.interpretations=result["interpretations"].clone();
            if surface!=s.text{
                for reading in s.interpretations.as_array_mut().into_iter().flatten(){
                    reading["normalizedSurface"]=json!(surface);
                    if reading["surfaceReplayed"]==true{
                        reading["normalizedSurfaceReplayed"]=json!(true);
                        reading["surfaceReplayed"]=json!(false);
                    }
                }
            }
            let terminal=result["state"]!="suspended";
            if !already_evaluated{experience(s,"language.parse",result["progress"]["grantWork"].as_u64().unwrap_or(0),terminal.then_some(matches!(result["state"].as_str(),Some("understood"|"compound-understood"))),result.clone());}
            if exact&&result["state"]=="unresolved"&&result["completeSearch"]==true&&
                s.interpretations.as_array().is_some_and(|readings|readings.is_empty())&&can_admit_bootstrap_surface(&s.model,&s.text){
                // Only an exhausted, meaning-free native reading can
                // admit the old bootstrap normalizer. Advancing the phase
                // preserves this decision across physical grants.
                s.phase="parse".into();s.pending=None;s.blocker=Value::Null;
                return Ok(());
            }
            if !terminal{s.pending=Some(result["checkpoint"].clone());s.blocker=json!({"kind":result["suspension"],"detail":result["verificationDiagnostic"],"policyBoundary":result["policyBoundary"]});}
            else if matches!(result["state"].as_str(),Some("compound-understood"|"compound-partial")){if !visual_render_review::recover_compound_source(s,&result["compoundInterpretation"],grant,cancel)?{compound::begin(s,&result)?;}}
            else if result["state"]=="understood"{
                let interpretation=&result["interpretations"][0];
                if s.language=="auto"{
                    let tree=&interpretation["tree"];let language=tree["nodes"].as_array().and_then(|nodes|nodes.iter().find(|node|node["id"]==tree["root"])).and_then(|node|node["features"]["language"].as_str());
                    let Some(language)=language else{reject(s,"linguistic-language-grounding",result);return Ok(());};s.language=language.into();
                }
                lexical_context::clear_pending(s);s.meaning=interpretation["meaning"].clone();s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;
            }
            else if result["state"]=="unresolved"{
                goal_input::clear(s);lexical_context::clear_pending(s);s.pending=None;
                if let Some(calculation::Calculation{source,inputs,french,percent,quantity})=calculation::source(s,cancel){
                    if french{s.language="fr".into();}
                    s.meaning=json!({"act":"formal-computation","source":source,"composition":"numerical-expression","operandSources":inputs,"percent":percent,"quantity":quantity});
                    s.phase="formal".into();s.blocker=Value::Null;
                }else if let Some(meaning)=translation_request(&s.text){
                    s.meaning=meaning;s.phase="translate".into();s.blocker=Value::Null;
                }else if !calls::interpret(s)&&!clarify_source_edit(s){
                    let composed=if compose_english_answer_roles(s){
                        experience(s,"semantic.english-role-composition",1,Some(true),Value::Null);true
                    }else if english_dual_role_surface(s){
                        // This shape cannot safely fall back to treating the
                        // second question word as an ordinary entity.
                        false
                    }else{dialogue::interpret(s,grant,cancel)?};
                    // A distinct symbolic reading or an explicit ambiguity is never overruled.
                    if (!composed||s.blocker["kind"]=="missing-predicate")&&contextual_infer(s){
                        experience(s,"language.contextual-proposal",1,None,Value::Null);
                    }else if (!composed||s.blocker["kind"]=="missing-predicate")&&paraphrase_feedback::begin_candidate(s){
                        // Assessed local candidate does not change canonical language or action authority.
                    }else if (!composed||s.blocker["kind"]=="missing-predicate")&&integration_dialogue::offer(s,grant,cancel)?{
                        return Ok(());
                    }else if !composed&&dialogue::conceptual_turn(s,grant,cancel)?{return Ok(());
                    }else if !composed&&objective_understanding::begin(s,true){
                        // The reviewed catalog permits only source-bound hypotheses.
                    }else if !composed{
                        s.phase="formal".into();s.blocker=json!({"kind":"linguistic-evidence","detail":result});
                    }
                }
            }
            else if result["state"]=="ambiguous"&&semantic_choice::offer_with_context(s,&result,grant,cancel)?{}
            else{reject(s,"linguistic-evidence",result);}
        },
        "translate"=>{
            let mut request=json!({"model":s.model,"text":s.meaning["sourceText"],
                "targetLanguage":s.meaning["targetLanguage"],"grant":grant});
            if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
            let result=language::translate(&request,cancel)?;
            let used=result["progress"]["grantWork"].as_u64().ok_or("E_LANGUAGE_TRANSLATION: missing native work receipt")?;
            if used>grant["work"].as_u64().unwrap_or(0){return Err("E_RESOURCE: native translation exceeded grant".into());}
            let realized=result["state"]=="realized"&&result["semanticTransfer"]==true&&
                result["source"]["state"]=="understood"&&result["source"]["interpretations"].as_array().is_some_and(|r|r.len()==1)&&
                result["source"]["interpretations"][0]["surfaceReplayed"]==true&&
                result["translation"]["text"].as_str().is_some_and(|text|!text.is_empty())&&result["worldFactsAsserted"]==false;
            experience(s,"language.translate",used,(result["state"]!="suspended").then_some(realized),Value::Null);
            if result["state"]=="suspended"{
                s.pending=Some(result["checkpoint"].clone());
                s.blocker=json!({"kind":result["suspension"],"policyBoundary":result["policyBoundary"]});
            }else if realized{
                s.interpretations=result["source"]["interpretations"].clone();
                // Surface replay proved the selected literal, not the entire
                // surrounding instruction. Make that scope explicit.
                if let Some(reading)=s.interpretations.get_mut(0){
                    reading["surfaceScope"]=json!("explicit-translation-source");
                    reading["surfaceText"]=s.meaning["sourceText"].clone();
                    reading["utteranceSurfaceReplayed"]=json!(false);
                }
                s.responses.push(result["translation"].clone());
                s.answers=json!({"status":"translated","semanticTransfer":true,
                    "sourceLanguage":result["source"]["interpretations"][0]["tree"]["nodes"].as_array()
                        .and_then(|nodes|nodes.iter().find(|node|node["id"]==result["source"]["interpretations"][0]["tree"]["root"]))
                        .map(|node|node["features"]["language"].clone()),
                    "targetLanguage":s.meaning["targetLanguage"],"generalTranslationQualified":false,"worldFactsAsserted":false});
                s.language=nonempty(&s.meaning,"targetLanguage")?;
                s.pending=None;s.blocker=Value::Null;s.phase="done".into();
            }else if dialogue::parallel_lexical_translation(s,grant,cancel)?{}else if dialogue::interlingual_lexical_translation(s,grant,cancel)?{}else{reject(s,"translation-evidence",json!({"state":result["state"],"reason":result["suspension"],
                "generalTranslationQualified":false}));}
        },
        "formal"=>{
            if s.meaning["composition"]=="native-exact-formal-discourse/1"{return formal_discourse::execute(s,grant,cancel);}
            if s.meaning["composition"]=="linear-equations"{return equations::solve(s,grant,cancel);}
            // Preserve the actual WP09 source compiler/evaluator. Successful full
            // formal parsing is the only selection criterion; there is no text
            // keyword classifier and no natural-language acquisition claim.
            let limit=grant["executionSteps"].as_u64().or_else(||grant["work"].as_u64()).unwrap_or(10000);
            let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
            let source=s.meaning["source"].as_str().unwrap_or(&s.text).to_owned();
            let request=json!({"operation":"foundation.evaluate","source":source});
            let exact=s.meaning["composition"]=="numerical-expression"&&(s.meaning["quantity"].is_object()||calculation::needs_exact(&source));
            let evaluation=if exact{calculation::evaluate(&source,cancel,limit,memory)}
                else{crate::foundation::evaluate_chat_source(&request,cancel,limit,memory)};
            match evaluation{
                Ok(result)=>{
                    experience(s,"foundation.formal",result["receipt"]["steps"].as_u64().unwrap_or(1),Some(true),Value::Null);
                    let percent=s.meaning["percent"]==true;
                    let quantity=s.meaning["quantity"].as_object().map(|_|s.meaning["quantity"].clone());
                    let mut roots=s.meaning["operandSources"].as_array().cloned().unwrap_or_default();
                    s.meaning=json!({"act":"formal-computation","source":source,"sourceProfile":result["sourceProfile"],
                        "utteranceSource":s.source,"operandSources":roots});
                    roots.push(json!(s.source));
                    if !s.discourse.is_object(){s.discourse=json!({});}
                    if let Some(unit)=&quantity{
                        // A dimensionless exact ratio remains a legitimate
                        // scalar; quantities with units cannot leak into an
                        // ordinary scalar or skill operand.
                        s.discourse["lastValue"]=if unit["dimension"]==json!([0,0,0])&&unit["unit"]=="1"{result["result"].clone()}else{Value::Null};
                        s.discourse["lastQuantity"]=json!({"source":s.source,"value":result["result"],"unit":unit["unit"],"dimension":unit["dimension"]});
                        if let Some(w)=unit.get("actualSourceUnitDefinitionWitnesses"){s.discourse["lastQuantity"]["actualSourceUnitDefinitionWitnesses"]=w.clone();}
                    }else{
                        s.discourse["lastValue"]=result["result"].clone();
                        if let Some(record)=s.discourse.as_object_mut(){record.remove("lastQuantity");}
                    }
                    if let Some(record)=s.discourse.as_object_mut(){record.remove("lastGroundedValue");}
                    s.discourse["lastValueSources"]=Value::Array(roots);
                    // Only the completed native evaluation binds this value to
                    // an attributed turn for a later scoped skill invocation.
                    s.discourse["lastValueSource"]=json!(s.source);
                    if exact{s.discourse["exactValueSource"]=json!(s.source);}
                    else if let Some(record)=s.discourse.as_object_mut(){record.remove("exactValueSource");}
                    s.discourse["lastInvocation"]=Value::Null;
                    s.answers=json!({"status":"formal-computed","result":result["result"],"receipt":result["receipt"],"sourceProfile":result["sourceProfile"],"naturalLanguageAcquired":false});
                    let mut text=result["result"].as_str().map(str::to_owned).unwrap_or_else(||result["result"].to_string());
                    if let Some(unit)=quantity{
                        s.answers["quantity"]=unit.clone();s.meaning["quantity"]=unit.clone();
                        if let Some(label)=unit["unit"].as_str().filter(|label|*label!="1"){text.push(' ');text.push_str(label);}
                        if unit["actualOriginalSourceUnitMeaningConditional"]==true{text.push_str(if s.language=="fr"{" (selon les conversions de la source)"}else{" (under the source-defined conversions)"});}
                    }
                    if percent{
                        s.answers["unit"]=json!("percent");
                        s.meaning["unit"]=json!("percent");
                        text.push('%');
                    }
                    s.responses.push(json!({"state":"computed","text":text,"formalEvaluation":result,"naturalLanguageAcquired":false}));s.blocker=Value::Null;s.phase="done".into();
                },
                Err(error)=>{
                    if error.starts_with("E_CANCELLED"){return Err(error);}
                    if exact&&error=="E_ARITHMETIC: zero denominator"{
                        if let Some(record)=s.discourse.as_object_mut(){
                            for key in ["lastValue","lastValueSource","lastValueSources","lastGroundedValue","exactValueSource",
                                "lastValueConversation","lastValueProject","lastQuantity"]{record.remove(key);}
                        }
                        reject(s,"undefined-division",json!({"reason":"zero-denominator"}));
                        return Ok(());
                    }
                    if error.starts_with("E_RESOURCE")||error.starts_with("E_LIMIT"){
                        // A failed atomic compatibility evaluation has produced
                        // no durable computational progress. Retain the source
                        // and wait for a different grant instead of retrying it.
                        s.blocker=json!({"kind":"formal-primitive-admission","detail":error,"renewableGrantRequired":true});
                    }else{
                        experience(s,"foundation.formal",1,Some(false),json!({"detail":error}));let linguistic=s.blocker.clone();
                        if linguistic["kind"]=="linguistic-evidence"{
                            s.phase="linguistic-investigate".into();s.pending=None;s.blocker=Value::Null;
                        }else{reject(s,"linguistic-or-formal-evidence",json!({"linguistic":linguistic,"formalDiagnostic":error}));}
                    }
                }
            }
        },
        "linguistic-investigate"=>{
            let limit=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
            let parent=(serialized_extent(s)?).saturating_mul(8);
            if parent>=limit{s.blocker=json!({"kind":"memory","minimumMemoryBytes":parent.saturating_add(1)});return Ok(());}
            let mut local_grant=grant.clone();local_grant["memoryBytes"]=json!(limit-parent);
            let mut request=json!({"operation":"cognition.language.investigate","model":s.model,"text":s.text,
                "sourceWork":s.source,"sourceRoots":[s.source],"grant":local_grant});
            if s.language!="auto"{request["language"]=json!(s.language);}
            if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
            let result=language::execute_cancelable(&request,cancel)?;
            let used=result["progress"]["grantWork"].as_u64().unwrap_or(0);
            let suspended=result["state"]=="suspended";
            experience(s,"language.investigate",used,(!suspended).then_some(false),json!({"structuralSearch":result["state"],"unknowns":result["learningObjectives"].as_array().map_or(0,Vec::len)}));
            if suspended{
                s.pending=Some(result["checkpoint"].clone());
                s.blocker=json!({"kind":result["blocker"],"policyBoundary":result["policyBoundary"],"detail":result["verificationDiagnostic"]});
            }else{
                s.pending=None;
                let objectives=&result["learningObjectives"];
                let references=known_reference_candidates(s,objectives);
                let counts=objectives.as_array().map_or(0,Vec::len);
                s.capability_plans=json!({"kind":"linguistic-acquisition","learningObjectives":objectives,"knownReferenceCandidates":references,
                    "structuralSearchComplete":result["completeStructuralSearch"],"persistentModelChanged":false,"actualMeaningKnown":false,
                    "worldFactsAsserted":false,"externalEffectsAuthorized":false});
                s.answers=json!({"status":"linguistic-acquisition-required","learningObjectiveCount":counts,"actualMeaningKnown":false});
                // The syntactic hypotheses still have no established meaning.
                // Compare their whole relational pattern to retained evidence
                // to propose contextual bindings without installing any lexeme.
                s.pending=Some(lexical_context::start(s,&result["hypotheses"])?);
                s.phase="linguistic-ground".into();s.blocker=Value::Null;
            }
        },
        "linguistic-ground"=>lexical_context::advance(s,grant,cancel)?,
        "linguistic-goal-ground"=>lexical_context::advance_goal(s,grant,cancel)?,
        "concept-catalog"=>concept_input::catalog(s,grant,cancel)?,
        "grounded-concept"=>{
            let (lexeme,program,evidence,input)=concept_reference(&s.model,&s.meaning,false)?;
            let limit=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
            let parent=(serialized_extent(s)?).saturating_mul(8);
            if parent>=limit{s.blocker=json!({"kind":"memory","minimumMemoryBytes":parent.saturating_add(1)});return Ok(());}
            let mut request=json!({"operation":"cognition.language.apply_grounded","model":s.model,"lexeme":lexeme,
                "programDigest":program,"evidenceDigest":evidence,"input":input,
                "grant":{"steps":grant["work"].as_u64().unwrap_or(10000),"memoryBytes":limit-parent}});
            if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
            let result=language::execute_cancelable(&request,cancel)?;
            if result["externalEffectsAuthorized"]==true{return Err("E_PERMISSION: grounded concept attempted external effects".into());}
            let suspended=result["state"]=="suspended";let completed=result["state"]=="completed";
            let used=result["receipt"]["stepsThisGrant"].as_u64().unwrap_or(0);
            experience(s,"language.grounded-concept",if completed{used.max(1)}else{used},(!suspended).then_some(completed),Value::Null);
            if suspended{
                s.pending=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();
                crate::cognition::engineering::include_parent_memory(&mut s.blocker,parent);
            }else if completed&&result["programDigest"]==program&&result["evidenceDigest"]==evidence&&result["externalEffectsAuthorized"]==false{
                s.pending=None;
                let value=result["result"].clone();let roots=result["sourceEvidence"].as_array().ok_or("E_EVIDENCE: grounded concept source evidence")?;
                s.meaning["programDigest"]=json!(program);s.meaning["evidenceDigest"]=json!(evidence);
                let answers=json!({"status":"grounded-concept-computed","result":value,"programDigest":program,"evidenceDigest":evidence,
                    "receipt":result["receipt"],"sourceEvidence":roots,"executionObserved":true,"externalEffectsAuthorized":false});
                grounded_output(s,value,roots,answers)?;
            }else{
                s.pending=None;reject(s,"operational-concept-evidence",json!({"state":result["state"],"alternatives":result["alternatives"],"blocker":result["blocker"],"externalEffectsAuthorized":false}));
            }
        },
        "grounded-composition"=>{
            let limit=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
            let parent=(serialized_extent(s)?).saturating_mul(8);
            if parent>=limit{s.blocker=json!({"kind":"memory","minimumMemoryBytes":parent.saturating_add(1)});return Ok(());}
            let mut steps=Vec::new();
            for step in s.meaning["steps"].as_array().filter(|v|!v.is_empty()).ok_or("E_SEMANTIC_GAP: composed operational steps")?{
                let id=nonempty(step,"id")?;let (lexeme,program,evidence,input)=concept_reference(&s.model,step,true)?;
                steps.push(json!({"id":id,"lexeme":lexeme,"programDigest":program,"evidenceDigest":evidence,"input":input}));
            }
            let mut request=json!({"operation":"cognition.language.compose_grounded","model":s.model,"steps":steps,
                "grant":{"steps":grant["work"].as_u64().unwrap_or(10000),"memoryBytes":limit-parent}});
            if let Some(result)=s.meaning.get("resultStep"){request["resultStep"]=result.clone();}
            if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
            let result=language::execute_cancelable(&request,cancel)?;
            if result["externalEffectsAuthorized"]!=false{return Err("E_PERMISSION: grounded composition external effect boundary".into());}
            let suspended=result["state"]=="suspended";let completed=result["state"]=="completed"&&result["complete"]==true;
            experience(s,"language.grounded-composition",result["progress"]["workThisGrant"].as_u64().unwrap_or(0),(!suspended).then_some(completed),Value::Null);
            s.meaning["operandSources"]=result["sourceEvidence"].clone();
            if suspended{
                s.pending=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();
                if s.blocker.is_null(){s.blocker=json!({"kind":"renewable-work-grant"});}
                crate::cognition::engineering::include_parent_memory(&mut s.blocker,parent);
            }else if completed{
                s.pending=None;let value=result["result"].clone();let roots=result["sourceEvidence"].as_array().ok_or("E_EVIDENCE: composition source evidence")?;
                s.meaning["compositionDigest"]=result["compositionDigest"].clone();
                let answers=json!({"status":"grounded-concept-computed","result":value,"compositionDigest":result["compositionDigest"],
                    "receipts":result["receipts"],"sourceEvidence":roots,"executionObserved":true,"externalEffectsAuthorized":false});
                grounded_output(s,value,roots,answers)?;
            }else{s.pending=None;reject(s,"operational-composition-evidence",json!({"state":result["state"],"blocker":result["blocker"],
                "completedStepResults":result["stepResults"],"externalEffectsAuthorized":false}));}
        },
        "grounded-goal"=>{
            let limit=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
            let parent=(serialized_extent(s)?).saturating_mul(8);
            if parent>=limit{s.blocker=json!({"kind":"memory","minimumMemoryBytes":parent.saturating_add(1)});return Ok(());}
            let mut request=json!({"operation":"cognition.language.solve_grounded_goal","model":s.model,"inputs":s.meaning["inputs"],
                "sourceRoot":goal_input::source(s),"grant":{"steps":grant["work"].as_u64().unwrap_or(10000),"memoryBytes":limit-parent}});
            for field in ["target","criterion","criteria","targets"]{if let Some(value)=s.meaning.get(field){request[field]=value.clone();}}
            let catalog=goal_template_catalog(&s.discourse);
            let reuse_pending=s.pending.as_ref().is_some_and(|p|p["schema"]=="asterion.control.grounded-goal-reuse/1");
            let active=s.meaning["activeGoalTemplate"].as_str();
            let tried=s.meaning["attemptedGoalTemplates"].as_array();
            let multi=s.meaning.get("targets").is_some();let applicable=|t:&Value|if multi{t["schema"]=="asterion.control.grounded-goal-template/2"&&t["outputs"].as_array().map(Vec::len)==s.meaning["targets"].as_array().map(Vec::len)}else{t["schema"]=="asterion.control.grounded-goal-template/1"};
            let template=if reuse_pending{
                catalog.iter().copied().find(|t|active.is_some_and(|pin|t["digest"]==pin))
                    .or_else(||if active.is_none(){catalog.first().copied()}else{None})
            }else if s.pending.is_none()&&s.meaning["reuseAttempted"]!=true{
                catalog.iter().copied().find(|t|applicable(t)&&t["inputCount"].as_u64()==s.meaning["inputs"].as_array().map(|v|v.len()as u64)&&
                    !tried.is_some_and(|pins|pins.contains(&t["digest"])))
            }else{None};
            if reuse_pending&&template.is_none(){return Err("E_REVISION: active source template no longer retained".into());}
            let reuse=template.is_some();
            if let Some(template)=template{
                s.meaning["activeGoalTemplate"]=template["digest"].clone();
                request["operation"]=json!("cognition.language.reuse_grounded_goal");request["template"]=template.clone();
            }
            if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
            let result=language::execute_cancelable(&request,cancel)?;let complete=result["complete"]==true;
            let used=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);
            // An incompatible template can be rejected without executing a
            // program, but checking its identity and bindings is actual work.
            // Count that admission step so a renewed grant advances to the
            // next candidate instead of reporting zero progress.
            experience(s,"language.solve-grounded-goal",if reuse&&result["state"]=="reuse-not-applicable"{used.max(1)}else{used},
                (result["state"]!="suspended").then_some(complete),Value::Null);
            if reuse&&result["state"]=="reuse-not-applicable"{
                let pin=s.meaning["activeGoalTemplate"].clone();
                if s.meaning["attemptedGoalTemplates"].is_null(){s.meaning["attemptedGoalTemplates"]=json!([]);}
                s.meaning["attemptedGoalTemplates"].as_array_mut().ok_or("E_CHECKPOINT: attempted template identities")?.push(pin);
                s.meaning.as_object_mut().unwrap().remove("activeGoalTemplate");
                s.pending=None;s.blocker=Value::Null;return Ok(());
            }
            if result["state"]=="suspended"{
                s.pending=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();
                if s.blocker.is_null(){s.blocker=json!({"kind":"renewable-work-grant"});}
                crate::cognition::engineering::include_parent_memory(&mut s.blocker,parent);
            }else if complete&&result["independentReplayVerified"]==true&&result["externalEffectsAuthorized"]==false{
                s.pending=None;let value=result["result"].clone();
                if result["sourceEvidence"].as_array().is_none(){return Err("E_EVIDENCE: grounded goal source evidence".into());}
                let roots=goal_input::sources(s,&result);
                let answers=json!({"status":"grounded-concept-computed","result":value,"discoveredComposition":result["discoveredComposition"],
                    "replayEvidence":result["replayEvidence"],"sourceEvidence":roots,"resultEstablished":true,"independentReplayVerified":true,
                    "reusedTemplate":result["reusedTemplate"],"reusableTemplate":result["reusableTemplate"],
                    "executionObserved":result["discoveredComposition"].as_array().is_some_and(|p|!p.is_empty()),"externalEffectsAuthorized":false});
                grounded_output(s,value,&roots,answers)?;
                if matches!(result["reusableTemplate"]["schema"].as_str(),Some("asterion.control.grounded-goal-template/1"|"asterion.control.grounded-goal-template/2")){
                    retain_goal_template(&mut s.discourse,&result["reusableTemplate"]);
                }
            }else{
                s.pending=None;
                if result["acquisitionObjective"]["schema"]=="asterion.control.grounded-goal-acquisition/1"{
                    s.meaning["operandSources"]=json!(goal_input::sources(s,&result));
                    goal_input::remember(s,&result["acquisitionObjective"])?;
                    s.answers=json!({"status":"operational-goal-evidence-required","acquisitionObjective":result["acquisitionObjective"],"externalEffectsAuthorized":false});
                    s.capability_plans=json!({"kind":"operational-acquisition","objective":result["acquisitionObjective"]});
                }
                reject(s,"operational-goal-evidence",json!({"state":result["state"],"searchProgress":result["progress"],
                    "acquisitionObjective":result["acquisitionObjective"],"externalEffectsAuthorized":false,"moreMechanismsOrEvidenceRequired":true}));
            }
        },
        "counterfactual"=>{
            let limit=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
            let held=(serialized_extent(s)?).saturating_mul(8);
            if held>=limit{s.blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)});return Ok(());}
            let canonical=meaning_context::accepted_hypothetical(s)?.unwrap_or_else(||json!({"query":s.meaning["atoms"],"assumptions":s.meaning.get("assumptions").cloned().unwrap_or(json!([])),"retract":s.meaning.get("retract").cloned().unwrap_or(json!([])),"replaceOpposites":s.meaning.get("replaceOpposites").cloned().unwrap_or(json!(false))}));
            let mut request=json!({"operation":"cognition.semantic.hypothetical","knowledge":s.knowledge,"query":canonical["query"],
                "assumptions":canonical["assumptions"],"retract":canonical["retract"],"replaceOpposites":canonical["replaceOpposites"],
                "sourceRoot":s.source,"time":time,"grant":{"work":grant["work"],"memoryBytes":limit-held}});
            if let Some(excluded)=s.meaning.get("queryExcluded").filter(|v|!v.is_null()){request["queryExcluded"]=excluded.clone();}
            if let Some(purposes)=s.meaning.get("conversationPurposes").filter(|v|v.as_array().is_some_and(|r|!r.is_empty())){request["conversationPurposes"]=purposes.clone();}
            if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
            let result=semantic::execute_cancelable(&request,cancel)?;
            let complete=result["complete"]==true;
            experience(s,"semantic.hypothetical",result["progress"]["workThisGrant"].as_u64().unwrap_or(0),complete.then_some(true),Value::Null);
            if complete&&result["baseModified"]==false&&result["externalEffectsAuthorized"]==false{
                s.pending=None;
                let factual=&result["factual"];let alternative=&result["alternative"];
                let describe=|answer:&Value|match answer["status"].as_str().unwrap_or("unknown"){
                    "supported"=>"supported by the branch evidence","conditional"=>"supported only under the conditional evidence",
                    "refuted"=>"explicitly refuted by the branch evidence","inconsistent"=>"conflicting evidence",_=>"not established",
                };
                let mut answer=format!("Factual context: {}. With the stated hypothetical changes: {}.",
                    describe(factual),describe(alternative));
                let mut bindings=Vec::new();
                for field in ["solutions","conditionalSolutions"]{
                    for row in alternative[field].as_array().into_iter().flatten(){
                        if let Some(values)=row["bindings"].as_object().filter(|v|!v.is_empty()){
                            let record=json!(values);if !bindings.contains(&record){bindings.push(record);}
                        }
                    }
                }
                if !bindings.is_empty(){answer.push_str(&format!(" Hypothetical bindings: {}.",json!(bindings)));}
                answer.push_str(" This is an evaluated symbolic alternative, not an observed outcome or a proven causal relationship.");
                s.answers=json!({"status":"counterfactual-evaluated","hypotheticalComputationComplete":true,
                    "factual":factual,"alternative":alternative,"assumptions":result["assumptions"],"retractedAtoms":result["retractedAtoms"],"conversationPurposeComparisons":result["conversationPurposeComparisons"],"queryExcluded":s.meaning["queryExcluded"],
                    "baseModified":false,"causalIdentificationEstablished":false,"externalEffectsAuthorized":false});
                if let Some(reply)=dialogue::scenario_complete(s,&result,&canonical,grant,cancel)?{answer=reply;}
                if let Some((proof,conditional))=source_rule_dialogue::for_native_hypothetical(s,&canonical,grant,cancel)?{s.answers["actualOriginalSourceModelHypothetical"]=proof;answer.push_str("
");answer.push_str(&conditional);}
                s.responses.push(json!({"state":"conditional","text":answer}));s.blocker=Value::Null;s.phase="done".into();
            }else if result["state"]=="suspended"{
                s.pending=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();
                if s.blocker.is_null(){s.blocker=json!({"kind":"renewable-work-grant"});}
                crate::cognition::engineering::include_parent_memory(&mut s.blocker,held);
            }else{s.pending=None;reject(s,"hypothetical-proof",result["blocker"].clone());}
        },
        "causal-evaluate"=>{
            let limit=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
            let held=(serialized_extent(s)?).saturating_mul(8);
            if held>=limit{s.blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)});return Ok(());}
            let mut request=json!({"operation":"cognition.semantic.causal","model":s.meaning["causalModel"],"query":s.meaning["query"],
                "evidence":s.meaning.get("evidence").cloned().unwrap_or(json!({})),
                "intervention":s.meaning.get("intervention").cloned().unwrap_or(json!({})),
                "workGrant":grant["work"],"memoryBytes":limit-held,"primitiveWork":grant["primitiveWork"].as_u64().unwrap_or(1000000)});
            if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
            let result=semantic::execute_cancelable(&request,cancel)?;
            let complete=result["complete"]==true;
            experience(s,"semantic.causal",result["progress"]["workThisGrant"].as_u64().unwrap_or(0),complete.then_some(result["state"]=="model-evaluated"),Value::Null);
            if complete&&result["state"]=="model-evaluated"&&result["causalIdentificationEstablished"]==false&&result["interventionIsObservation"]==false{
                s.pending=None;
                let outcomes=result["distribution"].as_array().ok_or("E_CAUSAL: model distribution missing")?.iter()
                    .map(|row|json!({"values":row["values"],"probability":row["probability"]})).collect::<Vec<_>>();
                let factual=result["factualDistribution"].as_array().ok_or("E_CAUSAL: factual model distribution missing")?.iter()
                    .map(|row|json!({"values":row["values"],"probability":row["probability"]})).collect::<Vec<_>>();
                let answer=format!("Under the supplied structural model: factual outcomes {}; after intervention {}. Across the same background cases, changed probabilities are {}. These are conditional model outcomes, not an independently established causal relationship.",json!(factual),json!(outcomes),result["changedProbabilities"]);
                s.answers=json!({"status":"causal-model-evaluated","hypotheticalComputationComplete":true,
                    "distribution":result["distribution"],"factualDistribution":result["factualDistribution"],
                    "pairedContrasts":result["pairedContrasts"],"changedProbabilities":result["changedProbabilities"],
                    "backgroundInterventions":result["backgroundInterventions"],"backgroundCaseIdentityPreserved":result["backgroundCaseIdentityPreserved"],
                    "mechanismSourceRoots":result["mechanismSourceRoots"],"factualEvidenceMass":result["factualEvidenceMass"],
                    "causalIdentificationEstablished":false,"interventionIsObservation":false,"externalEffectsAuthorized":false});
                s.responses.push(json!({"state":"conditional","text":answer}));s.blocker=Value::Null;s.phase="done".into();
            }else if result["state"]=="suspended"{
                s.pending=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();
                if s.blocker.is_null(){s.blocker=json!({"kind":"renewable-work-grant"});}
                crate::cognition::engineering::include_parent_memory(&mut s.blocker,held);
            }else{s.pending=None;reject(s,"causal-model-evidence",result);}
        },
        "interpret"=>{
            if objective_executive::read_only_scope(s)&&!compound::is_read_only(&s.meaning){
                reject(s,"original-read-scope-nonquery",json!({"actualOriginalScopeMeaning":s.meaning,"externalEffectsAuthorized":false}));return Ok(());
            }
            experience(s,"semantic.interpret",1,None,Value::Null);
            if s.meaning["act"]=="provide-goal-input"{goal_input::interpret_meaning(s,grant)?;return Ok(());}
            goal_input::clear(s);
            if !dialogue::role_equivalence_apply(s,grant,cancel)?{return Ok(());}
            let _=dialogue::adopt_repaired_goal_first(s,grant,cancel)?;
            if s.phase!="interpret"{return Ok(());}
            dialogue::annotate_history(s);
            let _=meaning_context::admit(s)?;
            let act=s.meaning["act"].as_str().unwrap_or("").to_owned();
            match act.as_str(){
                "assert"=>{
                    if visual_context_graph::owner_role_correction(s,grant,cancel)?{return Ok(());}
                    let mut facts=Vec::new();for atom in interpreted_atoms(s)?{
                        if let Err(e)=atom.validate(true){reject(s,"reference-resolution",json!({"detail":e,"atom":atom}));return Ok(());}
                        let fact=owner_statement_fact(s,atom)?;
                        if !s.knowledge.bases.iter().any(|f|f.id==fact.id){facts.push(fact);}
                    }
                    dialogue::revise(s,facts)?;s.phase="reason".into();
                },
                "rule"=>{
                    let (premises,conclusion)=if let Some(rule)=meaning_context::accepted_rule(s)?{rule}else{(decode(&s.meaning["premises"],"acquired conditional premises")?,decode(&s.meaning["conclusion"],"acquired conditional conclusion")?)};
                    let r=Rule{id:digest("control.utterance.rule",&json!({"source":s.source,"meaning":s.meaning}))?,
                        premises,conclusion,
                        sources:owner_statement_sources(s),epistemic:Epistemic::Trusted};
                    if !s.knowledge.rules.iter().any(|old|old.id==r.id){s.knowledge.revise(&BTreeSet::new(),&BTreeSet::new(),vec![],vec![r])?;}
                    s.phase="reason".into();
                },
                "goal"=>{let requested=interpreted_atoms(s)?;if evidence::project_image_relations(s,&requested,grant,cancel)?&&selection::ground_goal(s,grant,time,cancel)?{s.meaning["utteranceSource"]=json!(s.source);s.phase="reason".into();}},
                "query"|"count-query"|"alternative-query"=>{let requested=interpreted_atoms(s)?;if evidence::project_image_relations(s,&requested,grant,cancel)?{s.phase="reason".into();}},
                "topic-summary"|"pattern-discovery"|"concept-induction"|"judgment-comparison"|"goal-deliberation"|"scoped-quantified-query"|"semantic-long-form-synthesis"|"general-hypothesis-formation"|"source-event-relation-query"=>s.phase="reason".into(),
                "concept-catalog"=>s.phase="concept-catalog".into(),
                "apply-concept"=>{match concept_input::prepare(s,grant,cancel){
                    Ok(true)=>match concept_reference(&s.model,&s.meaning,false){Ok(_)=>s.phase="grounded-concept".into(),Err(e)=>reject(s,"operational-concept-evidence",json!({"detail":e}))},
                    Ok(false)=>{},Err(e) if e.starts_with("E_CANCELLED:")=>return Err(e),Err(e)=>reject(s,"operational-concept-input-evidence",json!({"detail":e})),
                }},
                "compose-concepts"=>s.phase="grounded-composition".into(),
                "discover-composition"=>s.phase="grounded-goal".into(),
                "invoke"=>calls::interpret_acquired(s,cancel)?,
                "counterfactual-query"=>{atoms(&s.meaning)?;s.phase="counterfactual".into();},
                "causal-query"=>s.phase="causal-evaluate".into(),
                _=>reject(s,"semantic-speech-act",s.meaning.clone()),
            }
        },
        "reason"=>{
            if !dialogue::synchronize_role_projections(s,grant,cancel)?{return Ok(());}
            if s.meaning["act"]=="scoped-quantified-query"&&!dialogue::interlingual_taxonomy_prepare(s,grant,cancel)?{return Ok(());}
            if !s.meaning["purposeExplanation"].is_object()&&s.meaning["act"]!="scoped-quantified-query"{
            if !dialogue::interlingual_taxonomy_prepare(s,grant,cancel)?{return Ok(());}
            if matches!(s.meaning["act"].as_str(),Some("goal"|"query"|"count-query"|"alternative-query")){
                let requested=interpreted_atoms(s)?;
                if !evidence::project_image_relations(s,&requested,grant,cancel)?{return Ok(());}
            }
            if !evidence::prepare_dependency_paths(s,grant,cancel)?{return Ok(());}
            }
            let demand=meaning_context::demand_atoms(s)?.unwrap_or_default();
            let maximum=grant["work"].as_u64().unwrap_or(10000);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
            let result=s.knowledge.advance_native(maximum,memory,&demand,cancel)?;
            experience(s,"semantic.reason",result["progress"]["workThisGrant"].as_u64().unwrap_or(0),(result["complete"]==true).then_some(true),Value::Null);
            if result["state"]=="blocked"{reject(s,"semantic-inference",result);}
            else if result["complete"]==true{s.pending=None;s.phase="verify".into();s.blocker=Value::Null;}
            else{s.blocker=result["suspensionReason"].clone();}

        },
        _=>return continue_step(s,grant,time,cancel),
    }Ok(())
}
/// Acquisition and ordinary dialogue share the same open-world signed
/// information policy. Absence of a prerequisite in one explanation is
/// not negative evidence; all compatible original bindings remain visible.
fn acquisition_gap(s:&Interaction,explanations:&Value)->Result<Value,String>{
    let rows=explanations.as_array().ok_or("E_INVARIANT: abductive explanations")?;
    let original=atoms(&s.meaning)?;
    let policy=dialogue::shared_information_observation_plan(s,explanations)?;
    let (observation,scope,alternatives,count,opposite,unconstrained,distinct)=if let Some(p)=policy.as_ref(){
        let atom=decode::<Atom>(&p["candidateObservation"],"selected signed information observation")?;
        let size=|name:&str|p[name].as_array().map(Vec::len).unwrap_or(0);
        (atom,p["candidateObservationScope"].clone(),p["actualDistinctOriginalLogicalAlternatives"].as_u64().unwrap_or(0)as usize,size("actualAlternativesRequiringPositiveObservation"),size("actualAlternativesRequiringExplicitOppositeObservation"),size("actualAlternativesUnconstrainedByEitherObservation"),p["actualDistinctCandidateObservations"].as_u64().unwrap_or(0)as usize)
    }else{
        // If no informative grounded premise can be identified, the
        // unresolved original relation itself is the evidence objective.
        let Some(atom)=original.first()else{return Ok(Value::Null);};
        let mut logical=BTreeSet::new();for row in rows{logical.insert(digest("control.evidence-gap.logical-alternative",&json!([row["assumptions"],row["valid"],row["queryBindings"]]))?);}
        (atom.clone(),json!({"valid":null,"queryBindings":{},"requestedTime":s.time}),logical.len(),0,0,logical.len(),original.len())
    };
    let proposal=observation_search_proposal(s,&observation,&scope,"typed unresolved semantic observation");
    Ok(json!({"schema":"asterion.control.evidence-gap/1","state":"evidence-required","utteranceSource":s.source,
        "originalGoal":original,"candidateObservation":observation,"candidateObservationScope":scope,"alternativesEnumerated":alternatives,"proofAlternativesRetained":rows.len(),
        "alternativesContainingAssumption":count,"alternativesWithoutAssumption":alternatives.saturating_sub(count),"actualAlternativesRequiringExplicitOpposite":opposite,"actualAlternativesUnconstrainedByEither":unconstrained,"distinctMissingObservations":distinct,
        "selectionCriterion":"maximize worst-case reduction of actual signed unresolved requirements; preserve compatible unconstrained alternatives and original source scope",
        "actualSharedInformationQuestionPolicy":policy,"actualMissingObservationIsNotFalse":true,
        "observationEstablished":false,"sourceTruthEstablished":false,"externalSearchProposal":proposal,"externalEffectsAuthorized":false}))
}

/// The owner has established a scoped reading, not an answer. Missing
/// evidence can become a concrete acquisition objective without claiming a
/// hypothesis, executing an operation or silently researching another query.
fn owner_established_context(s:&Interaction)->bool{
    s.meaning["composition"]==SOURCE_REFERENCE&&s.meaning["act"]=="query"&&
        s.capability_plans["contextualExactReferenceInterpretation"]["referenceAuthorities"].as_array().is_some_and(|rows|
            rows.iter().any(|value|value=="owner-selected-contextual-reference"||value=="owner-confirmed-contextual-alias"))&&
        s.meaning["operandSources"].as_array().is_some_and(|roots|!roots.is_empty()&&roots.iter().all(|root|root.as_str().is_some_and(|v|!v.is_empty())))
}
fn contextual_owner_gap(s:&Interaction)->Result<Value,String>{
    if !owner_established_context(s)||s.answers["status"]!="unknown"||s.answers["closureComplete"]!=true{return Ok(Value::Null);}
    let roots=s.meaning["operandSources"].as_array().unwrap();
    let mut gap=acquisition_gap(s,&json!([]))?;
    if !gap.is_object(){return Ok(Value::Null);}
    use sha2::{Digest,Sha256};
    let question_source=s.meaning["clarifiedBy"]["source"].as_str().unwrap_or(&s.source);
    // Persist only the exact original wording digest. The owner Chat keeps
    // the actual message; a short disambiguation is not a substitute for it.
    let question_digest=if s.meaning["clarifiedBy"].is_object(){
        let Some(pin)=s.meaning["clarifiedBy"]["originalQuestionTextSha256"].as_str().filter(|pin|pin.len()==64&&pin.bytes().all(|b|b.is_ascii_hexdigit()))else{return Ok(Value::Null);};
        pin.to_owned()
    }else{format!("{:x}",Sha256::digest(s.text.as_bytes()))};
    let interpretation=json!({"schema":"asterion.control.contextual-evidence-need/1",
        "originalQuestionSource":question_source,"originalQuestionTextSha256":question_digest,"interpretationSourceRoots":roots,"exactQuestionAtoms":s.meaning["atoms"],
        "excludedBinding":s.meaning["excludedBinding"],"conditionalReading":true,"lexicalMeaningAcquired":false});
    gap["candidateObservationScope"]["contextualInterpretation"]=interpretation.clone();
    if gap["externalSearchProposal"].is_object(){
        gap["externalSearchProposal"]["observationScope"]=gap["candidateObservationScope"].clone();
    }
    Ok(gap)
}

fn finish_unanswered_context(s:&mut Interaction)->Result<(),String>{
    let gap=contextual_owner_gap(s)?;
    if gap.is_object(){s.answers["evidenceGap"]=gap;s.answers["hypothesesAreFacts"]=json!(false);}
    let blocker=json!({"proofStatus":s.answers["status"],"closureComplete":s.answers["closureComplete"],
        "needsIndependentEvidence":true,"worldFactsAsserted":false});
    reject(s,"contextual-query-no-provable-answer",blocker);Ok(())
}
/// Research proposals are pure, owner-reviewable descriptions of one exact
/// grounded evidence need; no URL, action or observation authority is inferred.
fn observation_search_proposal(s:&Interaction,observation:&Atom,scope:&Value,basis:&str)->Value{
    let labels=dialogue::labels(s);let mut terms=Vec::new();let mut reviewable=true;let mut entity_count=0;
    let admissible=|term:&str|!term.trim().is_empty()&&term.chars().count()<=128&&!term.chars().any(|c|c.is_control()||matches!(c,'`'|'@'|'/'|'\\'|'\u{2028}'|'\u{2029}'|'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'));
    let predicate=observation.predicate.replace('_'," ");
    if observation.negative{terms.push("not".into());}
    if admissible(&predicate){terms.push(predicate);}else{reviewable=false;}
    for term in &observation.arguments{
        let text=match term{Value::String(value)=>labels[value.as_str()].as_str().unwrap_or(value).to_owned(),Value::Number(n)=>n.to_string(),Value::Bool(b)=>b.to_string(),_=>continue};
        let lower=text.to_lowercase();
        // Deictic and private identifiers are better investigated locally.
        if ["i","me","my","you","your","we","our"].contains(&lower.split_whitespace().next().unwrap_or(""))||!admissible(&text){reviewable=false;continue;}
        if !terms.contains(&text){terms.push(text);entity_count+=1;}
    }
    let query=terms.join(" ");
    if reviewable&&entity_count>0&&query.chars().count()<=500{
        json!({"query":query,"requiresOwnerReview":true,"externalFetchPerformed":false,"utteranceSource":s.source,"derivedFrom":basis,"observationScope":scope})
    }else{Value::Null}
}

/// Backward requirements are not facts. Select a grounded prerequisite of
/// an actual regressed source mechanism before falling back to the goal
/// itself. Contradictions require reconciliation, not an external search.
fn planning_gap(s:&Interaction,result:&Value)->Result<Value,String>{
    if !matches!(result["state"].as_str(),Some("requirements-regressed"|"source-model-requirement-proposals"))||result["complete"]!=true||result["hostAuthorityGranted"]!=false{return Ok(Value::Null);}
    let rows=result["alternatives"].as_array().ok_or("E_INVARIANT: regressed planning alternatives")?;
    let mut best:Option<((u8,usize,usize,usize),usize,usize,Atom,String,Vec<Value>)>=None;
    for (alternative,row) in rows.iter().enumerate(){
        if row["evidenceRequired"]!=true||row["hypothesesAreFacts"]!=false||row["hostAuthorityGranted"]!=false{continue;}
        let requirements=row["requirements"].as_array().ok_or("E_INVARIANT: regressed requirements")?;
        let actions=row["actions"].as_array().ok_or("E_INVARIANT: regressed actions")?;
        let mut roots=actions.iter().flat_map(|action|action["sources"].as_array().into_iter().flatten()).cloned().collect::<Vec<_>>();
        roots.sort_by_key(Value::to_string);roots.dedup();
        for (requirement,need) in requirements.iter().enumerate(){
            let atom:Atom=decode(&need["atom"],"regressed planning observation")?;
            if atom.validate(true).is_err(){continue;}
            let kind=need["kind"].as_str().unwrap_or("");
            let priority=match kind{"observe-precondition" if !actions.is_empty()=>3,"acquire-transition-or-observation"=>2,"state-change-or-reconciliation"=>1,_=>continue};
            let uncovered=requirements.iter().filter(|r|r["kind"]=="acquire-transition-or-observation").count();
            let score=(priority,usize::MAX-uncovered,usize::MAX-requirements.len(),usize::MAX-actions.len());
            if best.as_ref().is_none_or(|(earlier,..)|score>*earlier){best=Some((score,alternative,requirement,atom,kind.into(),roots.clone()));}
        }
    }
    let Some((_,alternative,requirement,observation,kind,roots))=best else{return Ok(Value::Null);};
    let scope=json!({"requirementKind":kind,"alternativeIndex":alternative,"requirementIndex":requirement,"transitionSources":roots,"requestedTime":s.time});
    let proposal=if kind=="state-change-or-reconciliation"{Value::Null}else{observation_search_proposal(s,&observation,&scope,"typed unresolved planning requirement")};
    Ok(json!({"schema":"asterion.control.planning-evidence-gap/1","state":"evidence-required","utteranceSource":s.source,
        "originalGoal":atoms(&s.meaning)?,"candidateObservation":observation,"candidateObservationScope":scope,
        "alternativesEnumerated":rows.len(),"selectionCriterion":"prefer grounded prerequisites of actual acquired transitions and routes with fewer uncovered goals, then direct acquisition; preserve contradictory states for reconciliation",
        "observationEstablished":false,"sourceTruthEstablished":false,"externalSearchProposal":proposal,"externalEffectsAuthorized":false}))
}

/// A planning world uses only supported observed facts initially. A second,
/// explicitly conditional search may use attributed hypotheses without
/// promoting them into the actual world or silently choosing contradictions.
fn planning_context(s:&Interaction,time:Option<i64>,conditional:bool)->Result<(Vec<Atom>,Value),String>{
    // Grounded belief identities allow a single indexed pass instead of
    // rescanning the entire semantic closure for each planning premise.
    let mut support:BTreeMap<String,(Atom,BTreeSet<String>,BTreeSet<String>)>=BTreeMap::new();
    for belief in s.knowledge.beliefs.iter().flatten(){
        if !belief.valid.contains(time){continue;}
        belief.atom.validate(true)?;
        let entry=support.entry(belief.atom.key()).or_insert_with(||(belief.atom.clone(),BTreeSet::new(),BTreeSet::new()));
        if belief.epistemic.conditional(){entry.2.extend(belief.sources.iter().cloned());}else{entry.1.extend(belief.sources.iter().cloned());}
    }
    let mut initial=Vec::new();let mut evidence=Vec::new();let mut conflicts=Vec::new();
    for (atom,actual,hypothesis) in support.values(){
        let opposite=support.get(&atom.opposite().key());
        let contrary_actual=opposite.is_some_and(|(_,a,_)|!a.is_empty());
        let contrary_conditional=opposite.is_some_and(|(_,_,h)|!h.is_empty());
        let (sources,is_conditional)=if !actual.is_empty(){
            if contrary_actual{conflicts.push(atom.clone());continue;}(actual,false)
        }else if conditional&&!hypothesis.is_empty(){
            if contrary_actual||contrary_conditional{conflicts.push(atom.clone());continue;}(hypothesis,true)
        }else{continue;};
        initial.push(atom.clone());evidence.push(json!({"atom":atom,"sources":sources,"conditional":is_conditional}));
    }
    Ok((initial,json!({"premisesConsidered":evidence,"conflictingPremisesExcluded":conflicts,"sourceConditional":conditional,
        "conditionalPremisesAreObservations":false})))
}
fn continue_step(s:&mut Interaction,grant:&Value,time:Option<i64>,cancel:&AtomicBool)->Result<(),String>{
    match s.phase.as_str(){
        "verify"=>{
            let mut request=json!({"operation":"cognition.semantic.verify","workGrant":grant["work"],"memoryBytes":grant["memoryBytes"]});
            if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}else{request["facts"]=json!(s.knowledge.bases);request["rules"]=json!(s.knowledge.rules);request["beliefs"]=json!(s.knowledge.beliefs);}
            let result=semantic::execute_cancelable(&request,cancel)?;
            experience(s,"semantic.verify",result["progress"]["workThisGrant"].as_u64().unwrap_or(0),(result["complete"]==true).then_some(true),Value::Null);
            if result["state"]=="blocked"{reject(s,"independent-proof",result);}
            else if result["verified"]==true{s.pending=None;s.phase=if s.meaning["act"]=="goal"{"plan"}else{"answer"}.into();s.blocker=Value::Null;}
            else{s.pending=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();}
        },
        "semantic-discourse-realize"=>dialogue::advance_proof_discourse(s,grant,cancel)?,
        "native-source-morphological-realize"=>dialogue::advance_source_morphological_realization(s,grant,cancel)?,
        "compound-context-recover"=>compound::advance_context(s,grant,cancel)?,
        "multilingual-event-realize"=>dialogue::advance_foreign_event_response(s,grant,cancel)?,
        "answer"=>{
            let meaning_pin=digest("control.exact-native-query-accepted-meaning",&s.meaning)?;
            let closed_current_query=s.pending.is_none()&&s.answers["actualNativeQueryComputationComplete"]==true&&s.answers["actualNativeClosedQuerySource"]==s.source&&s.answers["actualNativeClosedQueryKnowledgeRevision"]==s.knowledge.revision&&s.answers["actualNativeClosedQueryMeaningPin"]==meaning_pin&&s.answers["actualNativeClosedQueryResultPin"]==closed_query_answer_digest(&s.answers)?;
            if !closed_current_query{
            if dialogue::scoped_predication_answer(s,grant,cancel)?{return Ok(());}
            if open_dialogue::factorized_answer(s,grant,time,cancel)?{return Ok(());}
            if s.meaning["act"]=="source-reference-under-inquiry"{return open_dialogue::finish_ambiguous_source_reference(s,grant,cancel);}
            if s.meaning["act"]=="goal-deliberation"{return dialogue::goal_deliberation_finish(s,grant,cancel);}
            if s.meaning["act"]=="scoped-quantified-query"{return open_dialogue::quantified_query_finish(s,grant,cancel);}
            if s.meaning["act"]=="judgment-comparison"{return dialogue::judgment_finish(s,grant,cancel);}
            if dialogue::interlingual_source_query(s,grant,cancel)?{return Ok(());}
            if dialogue::interlingual_class_conditional_query(s,grant,cancel)?{return Ok(());}
            if s.meaning["act"]=="concept-induction"{return dialogue::concept_induction_finish(s,grant,cancel);}
            if s.meaning["act"]=="pattern-discovery"{return dialogue::pattern_finish(s,grant,cancel);}
            if s.meaning["act"]=="general-hypothesis-formation"{return dialogue::general_hypothesis_finish(s,grant,cancel);}
            if s.meaning["act"]=="source-event-relation-query"{return dialogue::source_event_finish(s,grant,cancel);}
            if s.meaning["act"]=="topic-summary"{return dialogue::topic_finish(s,grant,cancel);}
            if s.meaning["act"]=="semantic-long-form-synthesis"{return dialogue::long_form_finish(s,grant,cancel);}
            if s.meaning["act"]=="rule"{s.answers=json!({"status":"attributed-rule-retained","source":s.source});s.phase="done".into();experience(s,"semantic.rule-retention",1,Some(true),Value::Null);return Ok(());}
            }
            let queries=interpreted_atoms(s)?;
            let projection=match s.meaning["act"].as_str(){
                Some("count-query")=>query::Projection::DistinctCount,
                Some("alternative-query")=>query::Projection::GroundedAlternatives,
                _=>query::Projection::Bindings,
            };
            let query_basis=digest("control.exact-completed-native-query-basis",&json!([s.source,s.source_text_origin_offset,asterion_store::persistence::hash(s.text.as_bytes()),s.knowledge.revision,time,s.meaning["act"],queries,s.meaning["excludedBinding"]]))?;
            let reuse=closed_current_query&&s.answers["actualNativeClosedQueryBasis"]==query_basis;
            let mut result=if reuse{json!({"complete":true,"answer":std::mem::take(&mut s.answers),"progress":{"workThisGrant":0},"actualIdenticalCompletedQueryReused":true})}
                else{query::execute(&s.knowledge,&queries,time,s.pending.as_ref(),grant,projection,s.meaning.get("excludedBinding"),cancel)?};
            if !reuse{
                let resolved=(result["complete"]==true).then_some(result["answer"]["status"]=="supported"||result["answer"]["status"]=="refuted");
                let gap=if resolved==Some(false){let answer=&result["answer"];json!({"actualOriginalQueryStatus":answer["status"],"actualClosureComplete":answer["closureComplete"],"actualQueryResultDigest":closed_query_answer_digest(answer)?,"actualOriginalConjunctCount":queries.len(),"fullOriginalQueryResultRetainedInInteraction":true})}else{Value::Null};
                experience(s,"semantic.query",result["progress"]["workThisGrant"].as_u64().unwrap_or(0),resolved,gap);
            }
            if result["complete"]==true{
                s.answers=std::mem::take(&mut result["answer"]);s.pending=None;
                s.answers["actualNativeQueryComputationComplete"]=json!(true);
                s.answers["actualNativeClosedQueryBasis"]=json!(query_basis);s.answers["actualNativeClosedQuerySource"]=json!(s.source);s.answers["actualNativeClosedQueryKnowledgeRevision"]=json!(s.knowledge.revision);
                s.answers["actualNativeClosedQueryMeaningPin"]=json!(digest("control.exact-native-query-accepted-meaning",&s.meaning)?);
                s.answers["actualNativeClosedQueryResultPin"]=json!(closed_query_answer_digest(&s.answers)?);
                let query_work=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);
                let subsequent_start=s.total_work;
                let remainder=|s:&Interaction|grant["work"].as_u64().unwrap_or(0).saturating_sub(query_work).saturating_sub(s.total_work.saturating_sub(subsequent_start));
                let mut lexical_grant=grant.clone();lexical_grant["work"]=json!(remainder(s));
                // A retained source condition can add evidence, reveal a
                // contradiction or change a binding set even when the
                // incumbent flat native query was already supported.
                // Qualify that exact same query before any post-query
                // specialist selects a terminal response.
                if dialogue::declared_conditional_query_bridge(s,&lexical_grant,cancel)?{return Ok(());}
                if s.answers["status"]=="unknown"&&remainder(s)>0&&s.answers["actualPostQuerySourceRuleConsidered"]!=true{
                    if source_rule_dialogue::answer(s,&lexical_grant,cancel)?{return Ok(());}
                    if remainder(s)>0&&s.answers.is_object(){s.answers["actualPostQuerySourceRuleConsidered"]=json!(true);}
                }
                lexical_grant["work"]=json!(remainder(s));
                if s.answers["status"]=="unknown"&&remainder(s)>0&&s.answers["actualPostQueryBinarySourceConsidered"]!=true{
                    if binary_meaning::answer(s,&lexical_grant,cancel)?{return Ok(());}
                    let gap=&s.discourse["actualStaticArtifactRoleSearchGap"];
                    if remainder(s)>0&&!(gap["actualOriginalSource"]==s.source&&gap["actualOriginalStaticRoleSearchResourceDeferred"]==true)&&s.answers.is_object(){s.answers["actualPostQueryBinarySourceConsidered"]=json!(true);}
                }
                if dialogue::purpose_explanation_finish(s)?{return Ok(());}
                // A completed original conjunctive scan is an immutable
                // result for the exact current knowledge and meaning. If
                // other source reasoning needs a new grant, resume it
                // without repeating the already closed scan.
                if s.answers["status"]=="unknown"&&remainder(s)==0{s.blocker=json!({"kind":"renewable-work-grant","actualExactCompletedNativeQueryRetained":true,"actualPostQuerySourceReasoningPending":true});return Ok(());}
                lexical_grant["work"]=json!(remainder(s));
                if let Some(reply)=dialogue::owner_lexeme_reply(s,&lexical_grant,cancel)?{s.responses.push(json!({"text":reply,"basis":"source-owner-lexeme-answer"}));s.phase="done".into();s.blocker=Value::Null;return Ok(());}
                lexical_grant["work"]=json!(remainder(s));
                if dialogue::owner_defined_lexeme_query(s,&lexical_grant,cancel)?{return Ok(());}
                if dialogue::existential_context_query(s,&lexical_grant,cancel)?{return Ok(());}
                if dialogue::scoped_predication_bridge(s,&lexical_grant,cancel)?{return Ok(());}
                if dialogue::lexical_relation_explain(s,&lexical_grant,cancel)?{return Ok(());}
                if dialogue::concept_induction_predict(s,&lexical_grant,cancel)?{return Ok(());}
                if dialogue::source_event_perspective_query(s,&lexical_grant,cancel)?{return Ok(());}
                if let Some(reply)=dialogue::foreign_event_continuation_reply(s,&lexical_grant,cancel)?{s.responses.push(json!({"text":reply,"basis":"exact-source-event-continuation-proof"}));s.phase="done".into();s.blocker=Value::Null;return Ok(());}
                if dialogue::foreign_event_response_first(s,&lexical_grant,cancel)?{return Ok(());}
                if dialogue::semantic_communication_finish(s,&lexical_grant,cancel)?{return Ok(());}
                if projection==query::Projection::GroundedAlternatives{
                    if let Some(reply)=dialogue::verified_alternative_reply(s){
                        s.responses.push(json!({"text":reply}));s.phase="done".into();s.blocker=Value::Null;
                    }else{
                        let detail=if s.answers["status"]=="inconsistent"{
                            "The available evidence conflicts for at least one alternative."
                        }else{"I couldn’t verify any alternative or establish that they were all false."};
                        reject(s,"invocation",json!(detail));
                    }
                }else if projection==query::Projection::DistinctCount{
                    if let Some(count)=s.answers["aggregate"]["count"].as_u64(){
                        let suffix=if count==1{"match"}else{"matches"};
                        s.responses.push(json!({"text":format!("I could verify {count} distinct {suffix}.")}));
                        s.phase="done".into();s.blocker=Value::Null;
                    }else{
                        let detail=if s.answers["status"]=="inconsistent"{
                            "The available evidence conflicts, so I couldn’t verify a count."
                        }else{"I couldn’t verify a count. No verified matches does not mean there are none."};
                        reject(s,"invocation",json!(detail));
                    }
                }else if s.answers["status"]=="unknown"&&s.meaning["act"]=="query"&&
                    (!read_only_context(&s.meaning)||owner_established_context(s))&&!s.evidence.is_empty(){
                    // A normal request first seeks established evidence.
                    // If that fails, an attached source can still support a
                    // conditional answer, without granting factual authority.
                    s.phase="answer-reviewed-source".into();s.blocker=Value::Null;
                }else if read_only_context(&s.meaning)&&!qualified_query_answers(s){
                    // The hypothesis earned a read-only query, not an
                    // answer. Preserve the checked outcome without running
                    // abduction or generating text from an unproved premise.
                    // An explicit owner reading can identify the exact missing
                    // observation for separate review, never authorize fetching.
                    finish_unanswered_context(s)?;
                }else if dialogue::evidence_inquiry_needed(s){s.phase="investigate".into();s.blocker=Value::Null;
                }else if let Some(reply)=dialogue::source_event_reply(s){s.responses.push(json!({"text":reply}));s.phase="done".into();s.blocker=Value::Null;
                }else if let Some(reply)=dialogue::interlingual_class_reply(s){s.responses.push(json!({"text":reply}));s.phase="done".into();s.blocker=Value::Null;
                }else if let Some(reply)=dialogue::japanese_case_reply(s){s.responses.push(json!({"text":reply}));s.phase="done".into();s.blocker=Value::Null;
                }else if let Some(reply)=dialogue::foreign_event_reply(s,grant,cancel)?{s.responses.push(json!({"text":reply}));s.phase="done".into();s.blocker=Value::Null;
                }else if let Some(reply)=dialogue::foreign_reply(s,grant,cancel)?{s.responses.push(json!({"text":reply}));s.phase="done".into();s.blocker=Value::Null;
                }else if let Some(reply)=dialogue::role_equivalence_reply(s){s.responses.push(json!({"text":reply}));s.phase="done".into();s.blocker=Value::Null;
                }else if let Some(reply)=open_dialogue::scope_reply(s,grant,cancel)?{s.responses.push(json!({"text":reply}));s.phase="done".into();s.blocker=Value::Null;
                }else if let Some(reply)=dialogue::conversation_graph_reply(s,grant,cancel)?{s.responses.push(json!({"text":reply}));s.phase="done".into();s.blocker=Value::Null;
                }else if let Some(reply)=open_dialogue::reply(s){s.responses.push(json!({"text":reply}));s.phase="done".into();s.blocker=Value::Null;
                }else if s.meaning["composition"]==SOURCE_REFERENCE{
                    // The query was independently verified under a written
                    // source-reference interpretation, not a learned meaning.
                    s.phase=if s.meaning["explain"]==true{"formulate"}else{"done"}.into();s.blocker=Value::Null;
                }else{s.phase="formulate".into();s.blocker=Value::Null;}
            }else{s.pending=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();}
        },
        "answer-reviewed-source"=>{
            let queries=atoms(&s.meaning)?;
            let result=query::execute(&s.knowledge,&queries,time,s.pending.as_ref(),grant,query::Projection::SourceConditional,
                s.meaning.get("excludedBinding"),cancel)?;
            experience(s,"semantic.reviewed-source-query",result["progress"]["workThisGrant"].as_u64().unwrap_or(0),None,Value::Null);
            if result["complete"]==true{
                s.pending=None;
                let rows=s.evidence.reviewed_query_rows(&result["answer"]);
                let opposites=s.evidence.reviewed_query_opposites(&queries,&result["answer"]);
                if !rows.is_empty()||!opposites.is_empty(){
                    s.answers["status"]=json!("conditional");
                    s.answers["conditionalSolutions"]=json!(rows);
                    s.answers["conditionalRefutations"]=json!(opposites);
                    s.answers["reviewedSourceQuery"]=json!({"schema":"asterion.control.reviewed-source-query/1",
                        "sourceTruthIndependentlyEstablished":false,"independentFactualSearch":"unknown"});
                    let historical=s.evidence.historical_owner_answer_sources(&s.answers)?;
                    if !historical.is_empty(){s.answers["reviewedSourceQuery"]["actualHistoricalOwnerSourcePins"]=json!(historical);s.answers["reviewedSourceQuery"]["historicalInstructionsNotCurrentAuthority"]=json!(true);}
                }
                if owner_established_context(s){
                    // The newly selected source contributes independently
                    // checked conditional witnesses. Neither the reading nor
                    // the source claim upgrades to a verified world fact.
                    if s.answers["status"]=="conditional"{s.phase=if s.meaning["explain"]==true{"explain"}else{"done"}.into();s.blocker=Value::Null;}
                    else{finish_unanswered_context(s)?;}
                }else{s.phase="formulate".into();s.blocker=Value::Null;}
            }else{s.pending=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();}
        },
        "explain"=>dialogue::explain(s,grant,cancel)?,
        "formulate"=>{
            if s.meaning["explain"]==true&&s.answers["closureComplete"]==true&&
                (matches!(s.answers["status"].as_str(),Some("supported"|"refuted"))||
                 s.answers["status"]=="conditional"&&s.answers["reviewedSourceQuery"].is_object()){
                s.phase="explain".into();return Ok(());
            }
            if s.meaning["act"]=="rule"{s.answers=json!({"status":"attributed-rule-retained","source":s.source});s.phase="done".into();return Ok(());}
            let queries=atoms(&s.meaning)?;let mut seen=BTreeSet::new();
            if s.answers["status"]=="conditional"&&s.answers["reviewedSourceQuery"].is_object(){
                // Render only the full, joined witness claims. Their scope is
                // conditional and never changes the underlying knowledge.
                for solution in s.answers["conditionalSolutions"].as_array().ok_or("E_INVARIANT: conditional source solutions")?{
                    for evidence in solution["evidence"].as_array().ok_or("E_INVARIANT: conditional source witnesses")?{
                        let atom=evidence["atom"].clone();let key=digest("control.communicated.atom",&atom)?;
                        if seen.insert(key){s.response_meanings.push(json!({"act":"assert","atoms":[atom]}));}
                    }
                }
                for row in s.answers["conditionalRefutations"].as_array().into_iter().flatten(){
                    let atom=row["evidence"]["atom"].clone();let key=digest("control.communicated.atom",&atom)?;
                    if seen.insert(key){s.response_meanings.push(json!({"act":"assert","atoms":[atom]}));}
                }
            }else if s.answers["status"]=="supported"{
                for solution in s.answers["solutions"].as_array().ok_or("E_INVARIANT: query solutions")?{
                    for evidence in solution["evidence"].as_array().ok_or("E_INVARIANT: query evidence")?{
                        let atom=evidence["atom"].clone();let key=digest("control.communicated.atom",&atom)?;
                        if seen.insert(key){s.response_meanings.push(json!({"act":"assert","atoms":[atom]}));}
                    }
                }
            }else if s.answers["status"]=="refuted"{
                for answer in s.answers["conjuncts"].as_array().ok_or("E_INVARIANT: conjuncts")?{
                    if answer["status"]!="refuted"{continue;}
                    for evidence in answer["negative"].as_array().ok_or("E_INVARIANT: negative evidence")?{
                        s.response_meanings.push(json!({"act":"assert","atoms":[evidence["atom"]]}));
                    }
                }
            }else{s.response_meanings.push(json!({"act":s.answers["status"],"atoms":queries}));}
            experience(s,"semantic.formulate",1,None,Value::Null);
            s.phase=if s.answers["status"]=="unknown"{"investigate"}else{"realize"}.into();
        },
        "investigate"=>{
            let mut request=json!({"operation":"cognition.semantic.abduce","query":atoms(&s.meaning)?,"facts":s.knowledge.bases.iter().filter(|f|f.valid.contains(time)).collect::<Vec<_>>(),"rules":s.knowledge.rules,"time":time,
                "workGrant":grant["work"].as_u64().unwrap_or(10000),"memoryBytes":grant["memoryBytes"].as_u64().unwrap_or(64<<20)});
            if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
            let result=semantic::execute_cancelable(&request,cancel)?;
            experience(s,"semantic.abduce",result["progress"]["workThisGrant"].as_u64().unwrap_or(0),(result["complete"]==true).then_some(true),Value::Null);
            s.answers["hypotheses"]=result["explanations"].clone();s.answers["hypothesesAreFacts"]=json!(false);
            if result["state"]=="blocked"{reject(s,"missing-evidence-search",result);}
            else if result["complete"]==true{
                s.pending=None;s.answers["evidenceGap"]=acquisition_gap(s,&result["explanations"])?;
                if dialogue::evidence_inquiry_complete(s,grant,cancel)?{return Ok(());}
                let queries=atoms(&s.meaning)?;
                let usable=queries.len()==1&&queries[0].arguments.iter().any(|a|semantic::variables(a).is_empty())&&
                    queries[0].arguments.iter().any(|a|!semantic::variables(a).is_empty())&&!s.knowledge.bases.is_empty();
                s.phase=if usable{"analogical-investigate"}else{"realize"}.into();s.blocker=Value::Null;
            }else{s.pending=Some(result["checkpoint"].clone());s.blocker=result["reason"].clone();}
        },
        "analogical-investigate"=>{
            let query=atoms(&s.meaning)?.into_iter().next().ok_or("E_STATE: analogical query absent")?;
            let mut cursor=s.pending.take().unwrap_or_else(||json!({"schema":"asterion.control.analogy-scan/1","knowledgeRevision":s.knowledge.revision,
                "query":query,"position":0,"slots":[],"projectedMemory":0}));
            if cursor["schema"]!="asterion.control.analogy-scan/1"||cursor["knowledgeRevision"]!=s.knowledge.revision||cursor["query"]!=json!(query){return Err("E_REVISION: analogical inquiry source changed".into());}
            let mut at=cursor["position"].as_u64().and_then(|n|usize::try_from(n).ok()).filter(|&n|n<=s.knowledge.bases.len()).ok_or("E_CONTINUATION: analogical cursor")?;
            let mut required=cursor["projectedMemory"].as_u64().ok_or("E_CONTINUATION: analogical memory")?;
            let work=grant["work"].as_u64().unwrap_or(10000);let start=at;
            let slots=cursor["slots"].as_array_mut().ok_or("E_CONTINUATION: analogical source slots")?;
            if slots.iter().any(|v|v.as_u64().and_then(|i|usize::try_from(i).ok()).is_none_or(|i|i>=at)){return Err("E_CONTINUATION: analogical source order".into());}
            while at<s.knowledge.bases.len()&&((at-start)as u64)<work&&!cancel.load(Ordering::Acquire){
                let fact=&s.knowledge.bases[at];
                if fact.atom.predicate==query.predicate&&fact.atom.arguments.len()==query.arguments.len()&&fact.valid.contains(time)&&
                    (time.is_some()||fact.valid.from.is_none()&&fact.valid.until.is_none())&&!fact.epistemic.conditional(){
                    required=required.saturating_add((serde_json::to_vec(fact).map_err(|e|e.to_string())?.len()as u64).saturating_mul(16));slots.push(json!(at));
                }
                at+=1;
            }
            if at!=start||cancel.load(Ordering::Acquire){
                cursor["position"]=json!(at);cursor["projectedMemory"]=json!(required);s.pending=Some(cursor);
                experience(s,"semantic.analogy-scan",(at-start)as u64,None,Value::Null);
                s.blocker=if cancel.load(Ordering::Acquire){json!({"kind":"interrupted"})}else{Value::Null};return Ok(());
            }
            let held=(serialized_extent(s)?).saturating_mul(8);
            let limit=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let minimum=held.saturating_add(required).saturating_add(4096);
            if minimum>limit{s.pending=Some(cursor);s.blocker=json!({"kind":"memory","minimumMemoryBytes":minimum});return Ok(());}
            let examples=slots.iter().map(|v|&s.knowledge.bases[v.as_u64().unwrap()as usize]).collect::<Vec<_>>();
            let proposal=semantic::project_relation(&query,&examples,time,cancel,limit.saturating_sub(held))?;
            if cancel.load(Ordering::Acquire){s.pending=Some(cursor);s.blocker=json!({"kind":"interrupted"});return Ok(());}
            if let Some(mut proposal)=proposal{
                proposal["utteranceSource"]=json!(s.source);proposal["knowledgeRevision"]=json!(s.knowledge.revision);
                s.answers["analogicalHypothesis"]=proposal;
            }
            if dialogue::source_structural_analogy(s,grant,cancel)?{return Ok(());}
            experience(s,"semantic.analogy",1,Some(s.answers.get("analogicalHypothesis").is_some()),Value::Null);s.pending=None;s.blocker=Value::Null;s.phase="realize".into();
        },
        "plan"=>{
            let limit=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
            let parent=(serialized_extent(s)?).saturating_mul(8);
            if parent>=limit{s.blocker=json!({"kind":"memory","minimumMemoryBytes":parent.saturating_add(1)});return Ok(());}
            let conditional=s.answers["planningProjection"]=="source-conditional";
            let (initial,evidence)=planning_context(s,time,conditional)?;
            if !conditional&&s.meaning.get("orderedMilestones").is_none()&&s.meaning["sourceProtectedInvariants"].as_array().is_none_or(Vec::is_empty){
                if let Some(observed)=selection::observe_goal(s,&initial,time)?{
                    s.answers=observed;s.plan=Value::Null;s.pending=None;s.blocker=Value::Null;
                    s.responses.push(json!({"text":"The stated selected objective is established by current reviewed observations. No additional Work or project completion is implied.","state":"observed"}));
                    experience(s,"semantic.selected-goal-observed",1,Some(true),Value::Null);
                    s.phase="done".into();return Ok(());
                }
            }
            let goal=interpreted_atoms(s)?;let mut request=json!({"operation":"cognition.plan.search","initial":initial,"goal":goal,"operators":s.operators,
                "workGrant":grant["work"].as_u64().unwrap_or(10000),"memoryBytes":limit-parent});
            if let Some(stages)=meaning_context::accepted_milestones(s)?{request["milestones"]=stages;}else if let Some(stages)=s.meaning.get("orderedMilestones"){request["milestones"]=stages.clone();}
            // Direct source evidence and the exact signed rule program remain
            // separate so a hypothetical transition cannot leave stale inferred facts.
            let source_rules=s.knowledge.rules.iter().filter(|r|conditional||!r.epistemic.conditional()).cloned().collect::<Vec<_>>();
            let source_aware=!source_rules.is_empty();
            if source_aware{
                let direct=s.knowledge.bases.iter().filter(|f|f.valid.contains(time)&&(!f.epistemic.conditional()||conditional)).cloned().collect::<Vec<_>>();
                request["sourceInitialFacts"]=json!(direct);request["sourceRules"]=json!(source_rules);
                request["sourceConditional"]=json!(conditional);request["sourceTime"]=json!(time);
            }
            if let Some(rows)=s.meaning["sourceProtectedInvariants"].as_array(){
                let focus=s.meaning["goalSource"].as_str().unwrap_or(&s.source);let mut invariants=Vec::new();
                for row in rows{
                    if row["originalSource"]!=focus||!row["originalSourceSpan"].is_array(){return Err("E_EVIDENCE: original protected planning condition scope".into());}
                    let atom:Atom=decode(&row["atom"],"protected original planning condition")?;atom.validate(true)?;invariants.push(atom);
                }request["invariants"]=json!(invariants);
            }
            if let Some(cp)=&s.pending{let projected=cp["schema"]=="asterion.control.source-rule-planning-continuation/1";if projected==source_aware{request["checkpoint"]=cp.clone();}}
            let result=planning::execute_cancelable(&request,cancel)?;
            experience(s,"plan.search",result["progress"]["workThisGrant"].as_u64().unwrap_or(0),(result["state"]!="suspended").then_some(result["state"]=="plan_found"),result["missingCompetence"].clone());
            if result["state"]=="suspended"{
                s.pending=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();
                if s.blocker.is_null(){s.blocker=json!({"kind":result["reason"]});}
                crate::cognition::engineering::include_parent_memory(&mut s.blocker,parent);
            }
            else{
                s.pending=None;s.plan=result.clone();s.plan["initialEvidence"]=evidence.clone();
                if result["state"]=="plan_found"{
                    let ids=result["plan"].as_array().into_iter().flatten().filter_map(|step|step["operator"].as_str()).collect::<BTreeSet<_>>();
                    let unqualified=s.operators.iter().filter(|op|ids.contains(op.id.as_str())&&!op.independently_qualified).map(|op|op.id.clone()).collect::<Vec<_>>();
                    let source_conditional=evidence["premisesConsidered"].as_array().is_some_and(|rows|rows.iter().any(|row|row["conditional"]==true));
                    s.answers=json!({"status":"plan-proposal","planningProjection":if conditional{"source-conditional"}else{"observed"},
                        "factualSearchUnresolved":conditional,"conditional":source_conditional||!unqualified.is_empty(),"unqualifiedTransitionHypotheses":unqualified,
                        "predictedGoalIsObserved":false,"externalEffectsAuthorized":false,"symbolicallyVerified":result["verification"]["verified"],"initialEvidence":evidence});
                    if s.meaning["composition"]=="acquired-compound-goal/1"{
                        s.plan["compoundProposalOnly"]=json!(true);s.plan["crossClauseOrderEstablished"]=json!(false);
                        s.answers["compoundProposalOnly"]=json!(true);
                    }
                    s.phase="awaiting-action".into();
                }else if result["state"]=="unresolved"{
                    // Persist only the actual exhausted search's typed acquisition
                    // gap. Its surviving hypothetical state is never a belief or
                    // an observed outcome. Ordinary native goal Work can reuse
                    // the exact missing producer/observation need.
                    let (mut original_sources,_)=autonomous_goal_dialogue::actual_original_observations(s)?;
                    if let Some(rows)=original_sources.as_array_mut(){rows.push(json!({"sourceId":s.source,"sourceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"originalIndependentWitnessSha256s":[]}));}
                    let mut gap_roots=evidence["premisesConsidered"].as_array().into_iter().flatten().flat_map(|r|r["sources"].as_array().into_iter().flatten().filter_map(Value::as_str)).chain(s.meaning["operandSources"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect::<BTreeSet<_>>();
                    gap_roots.insert(s.source.clone());let gap_record=goal_learning_profile::remember_causal_competence_gap(s,&result,&original_sources,&json!(gap_roots))?;
                    if !gap_record.is_null(){s.plan["actualUnifiedExperienceGapWitness"]=gap_record;}
                    // If the actual observations do not support a route, an
                    // attributed document or knowledge hypothesis can support
                    // a separate draft, but never an actual execution claim.
                    let (_,alternative)=planning_context(s,time,true)?;
                    if !conditional&&alternative["premisesConsidered"].as_array().is_some_and(|rows|rows.iter().any(|row|row["conditional"]==true)){
                        s.answers=json!({"planningProjection":"source-conditional","factualSearchUnresolved":true});s.blocker=Value::Null;
                    }else if source_aware{
                        // A flat regression would incorrectly reuse stale inferred
                        // state. Offer grounded source-producer deficiencies only.
                        let proposals=json!({"state":"source-model-requirement-proposals","complete":true,"hostAuthorityGranted":false,"alternatives":result["actualBackwardAcquisitionAlternatives"]});
                        let acquisition=planning_gap(s,&proposals)?;
                        if !acquisition.is_null(){s.answers=json!({"status":"planning-evidence-required","evidenceGap":acquisition,"hypothesesAreFacts":false,"actualSourceRuleProjectedSearchUnresolved":true,"externalEffectsAuthorized":false});}
                        reject(s,"transition-evidence",result["actualCausalCompetenceGaps"].clone());
                    }else{s.phase="regress".into();s.blocker=Value::Null;}
                }else{reject(s,"transition-evidence",result);}
            }
        },
        "regress"=>{
            let limit=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
            let parent=(serialized_extent(s)?).saturating_mul(8);
            if parent>=limit{s.blocker=json!({"kind":"memory","minimumMemoryBytes":parent.saturating_add(1)});return Ok(());}
            let mut request=json!({"operation":"cognition.plan.regress","initial":s.plan["checkpoint"]["initial"],"goal":atoms(&s.meaning)?,"operators":s.operators,
                "workGrant":grant["work"].as_u64().unwrap_or(10000),"memoryBytes":limit-parent});
            if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
            let result=planning::execute_cancelable(&request,cancel)?;
            let gap=json!({"goal":atoms(&s.meaning)?,"acquisitionAlternatives":result["alternatives"],"scope":result["scope"]});
            experience(s,"plan.regress",result["progress"]["workThisGrant"].as_u64().unwrap_or(0),(result["complete"]==true).then_some(false),gap.clone());
            if result["state"]=="suspended"{
                s.pending=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();
                if s.blocker.is_null(){s.blocker=json!({"kind":"renewable-work-grant"});}
                crate::cognition::engineering::include_parent_memory(&mut s.blocker,parent);
                s.capability_plans=json!({"state":result["state"],"complete":false,"progress":result["progress"],"blocker":s.blocker,"objectiveComplete":false,"hostAuthorityGranted":false});
            }
            else{
                s.pending=None;s.capability_plans=result.clone();s.capability_plans.as_object_mut().unwrap().remove("checkpoint");
                let acquisition=planning_gap(s,&result)?;
                if !acquisition.is_null(){s.answers=json!({"status":"planning-evidence-required","evidenceGap":acquisition,"hypothesesAreFacts":false,"externalEffectsAuthorized":false});}
                reject(s,"transition-evidence",gap);
            }
        },
        "realize"=>{
            if s.response_index==s.response_meanings.len(){
                if read_only_context(&s.meaning)||s.answers["reviewedSourceQuery"].is_object(){s.phase="done".into();return Ok(());}
                return adaptation::observe(s);
            }
            if matches!(s.meaning["composition"].as_str(),Some("relational-discourse/1"|LEARNED_CONTEXT)){
                // The English renderer consumes only verified answer atoms,
                // never a guessed predicate or binding from the proposal.
                if let Some(clause)=dialogue::render(s){
                    s.responses.push(clause);s.response_index+=1;s.blocker=Value::Null;
                    experience(s,"semantic.realize",1,Some(true),Value::Null);
                    return Ok(());
                }
            }
            if s.pending.is_none(){
                let active=dialogue::flat_response_active(s);
                if !active{if let Some(clause)=dialogue::render_open(s,grant,cancel)?{s.responses.push(clause);s.response_index+=1;s.blocker=Value::Null;experience(s,"language.open-source-realization",1,Some(true),Value::Null);return Ok(());}}
                if dialogue::advance_flat_response(s,grant,cancel)?{return Ok(());}
            }
            // The canonical language model remains unchanged. A source
            // lexical projection can contribute to the existing native
            // generator without replacing its independently verified grammar.
            let learned_model=if s.pending.as_ref().is_some_and(|cp|cp["modelRevision"]==s.model["revision"]){None}else{joint_meaning::learned_generation_model(s,&s.response_meanings[s.response_index],cancel)?};
            let mut request=json!({"model":learned_model.as_ref().unwrap_or(&s.model),"meaning":s.response_meanings[s.response_index],"language":s.language,"grant":grant});
            if let Some(cp)=&s.pending{request["generationCheckpoint"]=cp.clone();}
            let result=language::realize(&request,cancel)?;
            experience(s,"language.realize",result["progress"]["grantWork"].as_u64().unwrap_or(0),(result["state"]!="suspended").then_some(result["state"]=="realized"),s.response_meanings[s.response_index].clone());
            if result["state"]=="suspended"{s.pending=Some(result["generationCheckpoint"].clone());s.blocker=json!({"kind":result["suspension"],"detail":result["verificationDiagnostic"],"policyBoundary":result["policyBoundary"]});}
            else if result["state"]=="realized"{let mut result=result;if learned_model.is_some(){result["basis"]=json!("source-lexical-projection-native-generation");result["canonicalModelChanged"]=json!(false);}s.responses.push(result);s.pending=None;s.response_index+=1;s.blocker=Value::Null;}
            else if let Some(clause)=dialogue::render(s).or_else(||joint_meaning::render_confirmed_original_statement(s,&s.response_meanings[s.response_index])){
                s.responses.push(clause);s.pending=None;s.response_index+=1;s.blocker=Value::Null;
            }
            else if s.answers["status"]=="unknown"&&s.answers["closureComplete"]==true&&s.meaning["act"]=="query"&&s.language=="en"&&matches!(s.meaning["composition"].as_str(),Some("owner-confirmed-source-semantic-hypothesis/1"|"independently-learned-semantic-frame/1")){
                s.responses.push(json!({"text":"I understand the relationship you're asking about, but I don't have verified evidence for an answer yet.","basis":"completed-source-query-evidence-gap","relationshipEstablished":false}));
                s.pending=None;s.response_index+=1;s.blocker=Value::Null;
            }
            else{reject(s,"expressive-knowledge",json!({"communicativeState":s.response_meanings[s.response_index],"generation":result}));}
        },
        "done"|"blocked"|"awaiting-action"|"deleted"=>{},
        _=>return Err("E_CONTINUATION: unknown cognitive phase".into()),
    }Ok(())
}
// Expose the resource that stopped progress to the Android scheduler. A
// renewable slice has no bearing on the objective's total work or lifetime.
fn resource_hint(s:&mut Interaction,grant:&Value){
    let kind=s.blocker["kind"].as_str().or_else(||s.blocker.as_str()).unwrap_or("");
    let detail=s.blocker["detail"].as_str().unwrap_or("").to_ascii_lowercase();
    let primitive=matches!(kind,"native-realization-resource"|"native-verification-resource"|"native-lexical-preparation-resource"|"primitive-grant");
    let formal=kind=="formal-primitive-admission";
    let memory=matches!(kind,"memory"|"memory-grant")||
        (primitive||formal||kind=="resource")&&["memory","read bytes","output bytes","value budget","read_bytes","output_bytes"].iter().any(|needle|detail.contains(*needle));
    let interrupted=kind=="cancelled"||kind=="interrupted"||detail.starts_with("e_cancelled");
    if interrupted||s.blocker["policyBoundary"]["renewableByPrimitiveGrant"]==false{return;}
    if memory{
        let old=grant["memoryBytes"].as_u64().unwrap_or(0);
        let next=old.saturating_add((old/2).max(1));
        if !s.blocker.is_object(){s.blocker=json!({"kind":"memory"});}
        s.blocker["kind"]=json!("memory");
        if s.blocker["minimumMemoryBytes"].as_u64().unwrap_or(0)<=old{
            s.blocker["requestedMemoryBytes"]=json!(next.min(i64::MAX as u64));
        }
    }else if primitive&&(detail.contains("work")||detail.contains("branch")||detail.contains("budget")){
        let old=grant["primitiveWork"].as_u64().unwrap_or(1_000_000);
        s.blocker["requestedPrimitiveWork"]=json!(old.saturating_mul(2).min(i64::MAX as u64));
    }else if formal&&detail.contains("execution budget"){
        let steps=grant["executionSteps"].as_u64().unwrap_or_else(||grant["work"].as_u64().unwrap_or(1));
        let requested=s.blocker["requestedExecutionSteps"].as_u64().unwrap_or(0);
        s.blocker["requestedExecutionSteps"]=json!(requested.max(steps.saturating_mul(2)).min(i64::MAX as u64));
    }
}

/// Continue the very same interpreted objective with one authenticated
/// observation of its exact independently regressed missing prerequisite.
fn reviewed_planning_requirement(s:&Interaction)->Result<Atom,String>{
    let invalid=||"E_EVIDENCE: original regressed planning requirement changed".to_owned();
    if s.meaning["act"]!="goal"||s.answers["status"]!="planning-evidence-required"||
        s.capability_plans["state"]!="requirements-regressed"||s.capability_plans["complete"]!=true||s.capability_plans["hostAuthorityGranted"]!=false{return Err(invalid());}
    let gap=&s.answers["evidenceGap"];let scope=&gap["candidateObservationScope"];
    if gap["schema"]!="asterion.control.planning-evidence-gap/1"||gap["utteranceSource"]!=s.source||gap["observationEstablished"]!=false||
        gap["externalEffectsAuthorized"]!=false||scope["requirementKind"]!="observe-precondition"||gap["originalGoal"]!=json!(atoms(&s.meaning)?){
        return Err(invalid());
    }
    let alternative=scope["alternativeIndex"].as_u64().and_then(|i|usize::try_from(i).ok()).ok_or_else(invalid)?;
    let index=scope["requirementIndex"].as_u64().and_then(|i|usize::try_from(i).ok()).ok_or_else(invalid)?;
    let plan=&s.capability_plans["alternatives"][alternative];
    let requirement=&plan["requirements"][index];
    if plan["evidenceRequired"]!=true||plan["hostAuthorityGranted"]!=false||plan["hypothesesAreFacts"]!=false||
        requirement["kind"]!="observe-precondition"||requirement["atom"]!=gap["candidateObservation"]{return Err(invalid());}
    decode(&gap["candidateObservation"],"exact regressed planning prerequisite")
}
fn resume_reviewed_planning(s:&mut Interaction,q:&Value)->Result<(),String>{
    let Some(value)=q.get("appendReviewedObservation")else{return Ok(());};
    if q.get("checkpoint").is_none()||q.get("rebaseContext").is_some()||q.get("removeSources").is_some()||q.get("removeRules").is_some()||
        s.phase!="blocked"||s.pending.is_some(){return Err("E_EVIDENCE: original blocked planning checkpoint required".into());}
    reviewed_planning_requirement(s)?;
    s.pending=Some(value.clone());s.phase="reviewed-prerequisite-admission".into();s.blocker=Value::Null;
    Ok(())
}
fn advance_reviewed_planning(s:&mut Interaction,grant:&Value)->Result<(),String>{
    let atom=reviewed_planning_requirement(s)?;
    let value=s.pending.as_ref().ok_or("E_EVIDENCE: reviewed prerequisite observation missing")?;
    let parent=(serialized_extent(s)?).saturating_mul(8);
    let additional=crate::cognition::engineering::resident_bytes(value)?.saturating_mul(8);
    let required=parent.saturating_add(additional).saturating_add(4096);
    if required>grant["memoryBytes"].as_u64().unwrap_or(64<<20){
        s.blocker=json!({"kind":"memory","minimumMemoryBytes":required});return Ok(());
    }
    let previous_work=s.total_work;let value=value.clone();
    let receipt=evidence::append_planning_observation(s,&value,&atom)?;
    s.pending=None;s.answers=Value::Null;s.plan=Value::Null;s.capability_plans=Value::Null;s.blocker=Value::Null;
    s.response_meanings.clear();s.response_index=0;s.responses.clear();s.phase="reason".into();
    s.revision_receipt=json!({"kind":"reviewed-planning-prerequisite","originalObjectivePreserved":true,"previousWorkTotal":previous_work,
        "languageInterpretationPreserved":true,"previousLanguageWorkReplayed":0,"knowledgeRevision":s.knowledge.revision,"observation":receipt});
    experience(s,"plan.reviewed-prerequisite-observed",1,Some(true),Value::Null);
    Ok(())
}
pub fn execute_cancelable(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let native_request_started=std::time::Instant::now();let original_reference_cache_before=control_language_structure::original_reference_cache_metrics();let mut phase_wall_receipts=Vec::new();
    let mut s=open(q,cancel)?;if !s.evidence.source_packet_generation_current(){return Err("E_STALE: retired original Elysium source generation".into());}rebase(&mut s,q)?;retract(&mut s,q)?;resume_reviewed_planning(&mut s,q)?;objective_executive::ensure(&mut s)?;
    // Never recover a capture from a serialized or process-local work cursor;
    // the real current foreground acoustic lease must be presented again.
    s.live_acoustic_source=if s.phase=="deleted"{Value::Null}else{match live_ordinary_voice_source::admit(&s,q){Ok(v)=>v,Err(e)if e.starts_with("E_STALE")||e.starts_with("E_ACCEPTANCE_STALE")||e.starts_with("E_CANCELLED")=>Value::Null,Err(e)=>return Err(e)}};
    let host_identity=if q["cacheContinuation"]==true&&q["requestId"].as_str().is_some_and(|id|!id.is_empty()){Some(digest("control.interaction.native-syntax-scope",&json!([q["requestId"],s.source,s.id,s.input_bindings.get("text"),s.input_bindings.get("model"),s.input_bindings.get("reviewedSources"),s.input_bindings.get("discourse")]))?)}else{None};
    let _native_working_context=dialogue::native_working_context_scope();
    let _local_proof_scope=objective_executive::local_proof_request_scope();
    let _original_lexical_domain_scope=control_language_structure::operation_grounding::request_domain_scope(q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20));
    let mut syntax_scope=if let Some(id)=&host_identity{control_language_structure::joint_structure::exact_host_request_scope(id,q.get("checkpointReference").is_some())}else{control_language_structure::joint_structure::request_scope()};
    let _current_qualified_role_scope=control_language_structure::joint_structure::qualified_role_scope(&s.text,s.evidence.current_qualified_native_role_priors(&s.text)?);
    let _visual_graph_request_scope=visual_context_graph::request_scope();
    let _visual_math_request_scope=control_perception_core::vision_narrative::exact_visual_computation_scope(q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20));
    let mut grant=q.get("grant").cloned().unwrap_or(json!({}));
    if !grant.is_object(){return Err("E_TYPE: cognitive grant object".into());}
    let turns=grant.get("transitions").map(|v|v.as_u64().ok_or("E_TYPE: cognitive transition grant")).transpose()?.unwrap_or(8);
    let limit=grant.get("work").map(|v|v.as_u64().ok_or("E_TYPE: cognitive work grant")).transpose()?.unwrap_or(10000);
    let original_memory=grant.get("memoryBytes").map(|v|v.as_u64().filter(|&n|n>0).ok_or("E_TYPE: cognitive memory grant")).transpose()?.unwrap_or(64<<20);
    let already_admitted=interaction_admission_extent(&s)?.saturating_mul(8);let prior_memory_block=s.blocker["kind"]=="memory"||s.blocker["minimumMemoryBytes"].is_number();let mut reference_reserve=if prior_memory_block{0}else{original_memory.saturating_sub(already_admitted)/8};
    let mut reference_working_set=control_language_structure::original_reference_working_set(reference_reserve);let mut memory=original_memory.saturating_sub(reference_reserve);grant["memoryBytes"]=json!(memory);s.meaning_memory_grant=memory;
    if turns==0{return Err("E_RESOURCE: positive renewable cognitive transition grant".into());}
    let before=s.total_work;
    learned_dialogue::observe_current_representation(&mut s,&grant,cancel)?;
    if !s.live_acoustic_source.is_null(){if let Err(error)=live_ordinary_voice_source::acquire_final(&mut s,q,limit/4,memory,cancel){if error.starts_with("E_CANCELLED")&&cancel.load(Ordering::Acquire){return Err(error);}s.live_acoustic_source=Value::Null;}}
    let _shared_source_graph_request=visual_context_graph::request_scope();
    let mut transitions=0;let mut zero_progress=false;let mut common_proposal_work=if limit>1{(limit/4).max(1)}else{0};let mut common_proposal_renewal_available=true;
    for _ in 0..turns{
        if !s.evidence.source_packet_generation_current(){return Err("E_STALE: original Elysium source generation changed during reasoning".into());}
        if matches!(s.phase.as_str(),"done"|"blocked"|"awaiting-action"|"deleted"){break;}
        if cancel.load(Ordering::Acquire){s.blocker=json!({"kind":"interrupted"});break;}
        // The native learned model contributes an independent proposal before
        // source interpretation or construction finishes. All work is charged
        // once to the same renewable grant; the ordinary structured executive
        // still receives its remaining resources and can retain stronger proof.
        let proposal_remaining=limit.saturating_sub(s.total_work-before);
        let minimum=learned_dialogue::pending_common_minimum(&s);
        let (proposal_grant,borrowed)=learned_dialogue::common_proposal_grant(common_proposal_work,proposal_remaining,minimum,common_proposal_renewal_available);
        if proposal_grant>0{if borrowed{common_proposal_renewal_available=false;}let mut learned_grant=grant.clone();learned_grant["work"]=json!(proposal_grant);let start=s.total_work;
            learned_dialogue::advance_common_proposal(&mut s,&learned_grant,cancel)?;common_proposal_work=common_proposal_work.saturating_sub(s.total_work.saturating_sub(start));}
        let remaining=limit.saturating_sub(s.total_work-before);if remaining==0{s.blocker=json!({"kind":"renewable-work-grant"});break;}grant["work"]=json!(remaining);
        let admitted=interaction_admission_extent(&s)?.saturating_mul(8);
        if admitted>memory&&reference_reserve>0{reference_working_set.release();reference_reserve=0;memory=original_memory;grant["memoryBytes"]=json!(memory);s.meaning_memory_grant=memory;}
        if admitted>memory{s.blocker=json!({"kind":"memory","minimumMemoryBytes":admitted});zero_progress=true;break;}
        let phase=s.phase.clone();let work=s.total_work;let time=s.time;let phase_started=std::time::Instant::now();
        let source_execution=objective_executive::active_source_execution(&s);
        let phase_result=step(&mut s,&grant,time,cancel);
        if !s.evidence.source_packet_generation_current(){return Err("E_STALE: original Elysium source generation changed during source computation".into());}
        let elapsed=phase_started.elapsed();
        if reference_reserve>0&&(s.blocker["kind"]=="memory"||s.blocker["minimumMemoryBytes"].is_number()||phase_result.as_ref().err().is_some_and(|e|e.starts_with("E_RESOURCE")&&e.to_ascii_lowercase().contains("memory"))){reference_working_set.release();reference_reserve=0;memory=original_memory;grant["memoryBytes"]=json!(memory);s.meaning_memory_grant=memory;}
        if let Some((id,features))=source_execution{source_agenda::record_execution_cost(&mut s,&id,&features,elapsed.as_micros().min(u64::MAX as u128)as u64);}
        phase_wall_receipts.push(json!({"originalPhase":phase,"elapsedMs":elapsed.as_secs_f64()*1000.}));
        // Every ordinary child closure and alternative uses the same physical
        // work admission as the preceding step, not a fresh copy of the
        // pre-step quantum. Exact bookkeeping may still finish at zero work.
        let residual=|state:&Interaction|{let mut g=grant.clone();g["work"]=json!(limit.saturating_sub(state.total_work.saturating_sub(before)));g};
        if let Err(error)=phase_result{
            if error.starts_with("E_CANCELLED")||error.starts_with("E_RESOURCE")||error.starts_with("E_LIMIT"){s.blocker=json!({"kind":"resource","detail":error});zero_progress=true;}
            else{
                reject(&mut s,"native-evidence-or-mechanism",json!({"phase":phase,"detail":error}));
                let g=residual(&s);compound::advance(&mut s,&g,cancel)?;
                let g=residual(&s);open_dialogue::advance_mixed_execution(&mut s,&g,cancel)?;
                let g=residual(&s);objective_executive::advance(&mut s,&g,cancel)?;
            }break;
        }
        let g=residual(&s);objective_executive::prepare_terminal_native_proof(&mut s,&g,cancel)?;
        let g=residual(&s);compound::advance(&mut s,&g,cancel)?;
        let g=residual(&s);open_dialogue::advance_mixed_execution(&mut s,&g,cancel)?;
        let g=residual(&s);objective_executive::advance(&mut s,&g,cancel)?;
        if !objective_executive::read_only_scope(&s)&&s.phase=="blocked"&&matches!(s.blocker["kind"].as_str(),Some("linguistic-acquisition-required"|"linguistic-or-formal-evidence"|"missing-predicate")){
            objective_understanding::begin(&mut s,false);
        }else if !objective_executive::read_only_scope(&s)&&s.phase=="blocked"{objective_understanding::begin_reconsideration(&mut s);}
        transitions+=1;
        if s.phase=="document-semantic-pending"{break;}
        if phase==s.phase&&s.total_work==work&&!matches!(s.phase.as_str(),"done"|"blocked"|"awaiting-action"|"deleted"){
            zero_progress=true;break;
        }
        // A compatible acquired profile is separate from physical resources.
        // Keep this current boundary and cursor instead of retrying it in the
        // next phase quantum or replacing it with a generic work-grant marker.
        // A child can make real progress and then hit a physical refusal in
        // the same slice. Preserve that exact diagnosis before the next loop
        // can replace it with an ordinary exhausted work-slice marker.
        if s.blocker["policyBoundary"]["renewableByPrimitiveGrant"]==false||matches!(s.blocker["kind"].as_str(),Some("memory"|"memory-grant"|"primitive-grant"|"native-verification-resource"|"native-realization-resource"|"native-lexical-preparation-resource"|"formal-primitive-admission"|"resource"|"cancelled"|"interrupted")){break;}
    }
    if !matches!(s.phase.as_str(),"done"|"blocked"|"awaiting-action"|"deleted"){
        resource_hint(&mut s,&grant);
    }
    s.turn=s.turn.checked_add(1).ok_or("E_RESOURCE: exact cognitive continuation counter")?;
    if !s.evidence.source_packet_generation_current(){return Err("E_STALE: original Elysium source generation changed before response composition".into());}
    if learned_dialogue::should_begin(&s){
        let mut model_grant=grant.clone();model_grant["work"]=json!(limit.saturating_sub(s.total_work-before));
        learned_dialogue::begin(&mut s,&model_grant,cancel)?;
    }
    let original_delivery=objective_executive::capture_original_delivery(&s);
    let observer_started=std::time::Instant::now();let observe_terminal_turn=matches!(s.phase.as_str(),"done"|"blocked"|"awaiting-action")&&objective_executive::terminal_content_observers_needed(&s);
    if observe_terminal_turn{
    let feedback_budget=limit.saturating_sub(s.total_work-before).min(8192) as usize;
    dialogue::pattern_feedback(&mut s,feedback_budget,cancel);
    dialogue::concept_induction_feedback(&mut s,feedback_budget,cancel);
    let mut pragmatic_grant=grant.clone();pragmatic_grant["work"]=json!(limit.saturating_sub(s.total_work-before));dialogue::pragmatic_finalize(&mut s,&pragmatic_grant,cancel);
    let evidence_feedback_budget=limit.saturating_sub(s.total_work-before).min(8192)as usize;dialogue::evidence_inquiry_feedback(&mut s,&grant,evidence_feedback_budget,cancel);
    let purpose_budget=limit.saturating_sub(s.total_work-before).min(8192);dialogue::conversation_purpose_observe(&mut s,&grant,purpose_budget,cancel);
    let goal_budget=limit.saturating_sub(s.total_work-before).min(8192);dialogue::goal_agenda_observe(&mut s,goal_budget,cancel);
    let task_budget=limit.saturating_sub(s.total_work-before).min(8192);dialogue::task_continuity_observe(&mut s,&grant,task_budget,cancel);
    dialogue::author_adaptation_observe(&mut s);
    let synthesis_budget=limit.saturating_sub(s.total_work-before).min(8192);dialogue::long_form_observe(&mut s,synthesis_budget,cancel);
    let hypothesis_budget=limit.saturating_sub(s.total_work-before).min(8192);dialogue::general_hypothesis_observe(&mut s,&grant,hypothesis_budget,cancel);
    let portfolio_budget=limit.saturating_sub(s.total_work-before).min(32768);dialogue::portfolio_observe(&mut s,&grant,portfolio_budget,cancel);
    dialogue::conversation_graph_observe(&mut s);
    let mut audio_context_grant=grant.clone();audio_context_grant["work"]=json!(limit.saturating_sub(s.total_work-before));
    if let Err(error)=source_elysium_av_context::retain_ordinary_foreground_audio_context(&mut s,&audio_context_grant,cancel){if error.starts_with("E_CANCELLED"){return Err(error);}}
    meaning_context::observe(&mut s,&grant,cancel);
    let investigation_budget=limit.saturating_sub(s.total_work-before).min(8192);let _=autonomous_goal_dialogue::observe_conceptual_investigation(&mut s,cancel,investigation_budget);
    dialogue::source_revision_observe(&mut s);
    let conditional_budget=limit.saturating_sub(s.total_work-before).min(8192);dialogue::conditional_goal_observe(&mut s,conditional_budget,cancel);
    dialogue::source_event_observe(&mut s);
    let modal_budget=limit.saturating_sub(s.total_work-before).min(8192);dialogue::modal_context_observe(&mut s,modal_budget,cancel);
    let argument_budget=limit.saturating_sub(s.total_work-before).min(8192);dialogue::argument_discourse_observe(&mut s,&grant,argument_budget,cancel);
    let intent_budget=limit.saturating_sub(s.total_work-before).min(16384);dialogue::intent_context_observe(&mut s,&grant,intent_budget,cancel);
    dialogue::conversational_gap(&mut s);
    let turn_budget=limit.saturating_sub(s.total_work-before).min(8192);dialogue::turn_synthesis_observe(&mut s,&grant,turn_budget,cancel);
    dialogue::concept_context_observe(&mut s);
    dialogue::existential_context_observe(&mut s);
    dialogue::owner_lexeme_observe(&mut s);
    let visual_budget=limit.saturating_sub(s.total_work-before).min(4096);visual_augmentation::observe(&mut s,visual_budget,cancel);
    visual_artifact_dialogue::observe(&mut s);
    let consolidation_budget=limit.saturating_sub(s.total_work-before).min(8192);continual_memory::observe(&mut s,consolidation_budget,cancel);
    objective_executive::terminal_content_observers_ran(&mut s);
    let publication_budget=limit.saturating_sub(s.total_work-before);let _=semantic_publication::schedule(&mut s,&grant,publication_budget,cancel)?;
    }
    let observer_wall_ms=observer_started.elapsed().as_secs_f64()*1000.;
    let mut answer=s.responses.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join("\n");
    if let Some(text)=dialogue::turn_synthesis_delivery(&s){answer=text;}
    if s.meaning["explain"]==true||s.meaning["purposeExplanation"].is_object()||s.meaning["conversationIntent"]["explanatoryPurpose"]==true||s.answers["status"]=="causal-model-evaluated"{if let Some(text)=s.answers["argumentDiscourse"]["text"].as_str().filter(|v|!v.is_empty()){answer=text.to_owned();}}
    if s.phase=="done"{
        if let Some(summary)=s.answers["purposeExplanation"]["summary"].as_str(){
            let note=if s.answers["purposeExplanation"]["allWitnessesSelected"]==false{" The following proof shows a bounded selection of the available witnesses."}else{""};
            answer=if answer.is_empty(){format!("{summary}{note}")}else{format!("{summary}{note}\n{answer}")};
        }
    }
    // A native conditional mechanism transfer is supplemental to the
    // independently established original proof. An argument or direct
    // response renderer may replace the main answer, but must not silently
    // discard this explicitly unverified conditional evidence.
    if let Some(text)=s.responses.iter().find(|r|r["basis"]=="source-qualified-hypothesis-transfer").and_then(|r|r["text"].as_str()).filter(|v|!v.is_empty()&&!answer.contains(v)){
        if !answer.is_empty(){answer.push('\n');}answer.push_str(text);
    }
    let mut delivery=original_delivery;
    if delivery.as_ref().is_none_or(|d|!d.current_for_delivery(&s)){
        delivery=objective_executive::capture_original_delivery(&s);
    }
    let restored=delivery.as_ref().is_some_and(|d|d.preserve(&s,&mut answer));
    if !answer.is_empty()&&s.answers["reviewedSourceQuery"].is_object(){
        let contrary=s.answers["conditionalSolutions"].as_array().into_iter().flatten().any(|row|
            row["contraryEvidence"].as_array().is_some_and(|e|!e.is_empty()))||
            s.answers["conditionalSolutions"].as_array().is_some_and(|rows|!rows.is_empty())&&
            s.answers["conditionalRefutations"].as_array().is_some_and(|rows|!rows.is_empty());
        answer=format!("{}\n{answer}",if contrary{
            "Reviewed source claims (not independently established; contrary evidence also exists):"
        }else{"Reviewed source claims (not independently established):"});
    }

    let status=match s.phase.as_str(){"done"=>"answered","blocked"=>"unresolved","awaiting-action"=>"awaiting-action","deleted"=>"deleted",_=>"suspended"};
    if let Err(error)=source_presence_state::revise_interrupted_ordinary_response(&mut s,&mut answer,&grant,cancel){
        if error.starts_with("E_CANCELLED"){return Err(error);}
        s.answers["actualNativeRealtimeFormingResponseTransition"]=json!({"state":"native-original-interruption-revision-unresolved","actualBlocker":error,"oldResponseReplayed":false});
    }
    let actual_verified_delivery=delivery.is_some();
    if let Some(d)=delivery{
        let receipt=d.receipt(&s,&answer,restored)?;
        if s.answers.is_object(){s.answers["actualOriginalNativeResponseDelivery"]=receipt;}
    }
    if !actual_verified_delivery{if let Some(exact)=learned_dialogue::exact_unproven_surface(&s){answer=exact;}}
    let original_objective_answer=answer.clone();
    let native_presence_plan=match source_presence_state::plan(&mut s,&mut answer,&grant,cancel){Ok(v)if answer==original_objective_answer||v["actualIntegratedSpokenInitiative"]==true&&answer.starts_with(&original_objective_answer)=>v,_=>{answer=original_objective_answer.clone();Value::Null}};
    let native_speech_expression=if q["nativeSpeechExpressionRequested"]==true{source_speech_expression::plan(&mut s,&answer,&grant,cancel).unwrap_or(Value::Null)}else{Value::Null};
    let native_progressive_speech_delivery=if q["nativeSpeechExpressionRequested"]==true{source_speech_expression::progressive_delivery(&mut s,&answer,&native_speech_expression,&grant,cancel).unwrap_or(Value::Null)}else{Value::Null};
    paraphrase_feedback::observe(&mut s);
    // Record actual conversational recency independently of successful
    // proposition creation, never a new assertion or action authority.
    let current_live_lease=s.evidence.source_packet_lease().map(str::to_owned);
    if matches!(s.phase.as_str(),"done"|"blocked"|"awaiting-action")&&(registered_utterance(&s.source)||s.source.starts_with("transient:")&&current_live_lease.is_some()){
        if !s.discourse.is_object(){s.discourse=json!({});}
        s.discourse["actualLatestNativeConversationSource"]=json!({"actualOriginalSource":s.source,"actualOriginalSourceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualProjectIdentity":meaning_context::project_identity(&s),"actualSourcePacketLease":if registered_utterance(&s.source){None}else{current_live_lease},"actualOriginalPhase":s.phase,"externalEffectsAuthorized":false});
    }
    if matches!(s.phase.as_str(),"done"|"blocked")&&s.learned_dialogue.is_object(){
        dialogue::retain_exact_native_dialogue_reply(&mut s,&answer)?;
    }
    let sources=dependencies(&s);
    if !sources.is_disjoint(&s.evidence.current_scope_revoked_roots()){return Err("E_STALE: retired Elysium source dependency remained in result".into());}
    // A verified answer to a proposed query establishes the answer, not the
    // proposed interpretation. Future references keep the independent focus.
    let updates_discourse=s.phase=="done"&&!read_only_context(&s.meaning)&&!s.answers["reviewedSourceQuery"].is_object()&&
        matches!(s.meaning["act"].as_str(),Some("assert"|"query"|"count-query"|"alternative-query"|"topic-summary"|"scoped-quantified-query"));
    // Owned discourse fields are maintained and revoked by their native
    // modules. Replacing the immediate focus must not discard an unrelated
    // knowledge revision, intent graph, concept or project context.
    // Current operation/lexical acquisition cursors may contain large
    // original-source inventories. The sealed Interaction checkpoint
    // preserves them for exact continuation; retained conversation
    // context contains validated meaning, not transient source work.
    let mut discourse=s.discourse.as_object().map(|fields|Value::Object(fields.iter().filter(|(key,_)|
        !source_requested_operation::ephemeral_current_acquisition_field(key)).map(|(key,value)|(key.clone(),value.clone())).collect())).unwrap_or_else(||json!({}));
    let focus_local=["source","meaning","focus","labels","focusLanguage","independentFocus","compoundFocus","namedReferences","selectedReference","clarification","unresolvedRelation"];
    if updates_discourse{
        let mut focus=Vec::new();let mut seen=BTreeSet::new();
        for solution in s.answers["solutions"].as_array().into_iter().flatten(){
            for evidence in solution["evidence"].as_array().into_iter().flatten(){
                let a=&evidence["atom"];if seen.insert(a.to_string()){focus.push(a.clone());}
            }
        }
        if s.answers["status"]=="refuted"{
            for conjunct in s.answers["conjuncts"].as_array().into_iter().flatten().filter(|v|v["status"]=="refuted"){
                for evidence in conjunct["negative"].as_array().into_iter().flatten(){
                    let a=&evidence["atom"];if seen.insert(a.to_string()){focus.push(a.clone());}
                }
            }
        }
        for alternative in s.answers["alternatives"].as_array().into_iter().flatten(){
            let key=match alternative["status"].as_str(){Some("supported")=>"positive",Some("refuted")=>"negative",_=>continue};
            for witness in alternative[key].as_array().into_iter().flatten(){
                let a=&witness["atom"];if seen.insert(a.to_string()){focus.push(a.clone());}
            }
        }
        let mut focus_query=s.meaning.clone();
        if focus_query["act"]=="count-query"{focus_query["act"]=json!("query");}
        if let Some(body)=discourse.as_object_mut(){for key in focus_local{body.remove(key);}body.insert("source".into(),json!(s.source));body.insert("meaning".into(),focus_query);body.insert("focus".into(),json!(focus));body.insert("labels".into(),dialogue::labels(&s));}
    }
    if s.phase=="done"&&s.meaning["act"]=="compound-comprehension"{
        // A new multi-clause turn must not leave an unrelated earlier
        // referent as its current focus. Only independently supported or
        // refuted clause answers contribute actual grounded entities.
        let mut focus=vec![];let mut seen=BTreeSet::new();
        let clauses=s.answers["clauses"].as_array();
        let independent=s.answers["status"]=="compound-answered"&&clauses.is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|row|row["answer"]["closureComplete"]==true&&matches!(row["answer"]["status"].as_str(),Some("supported"|"refuted"))));
        if independent{for row in clauses.into_iter().flatten(){
            let answer=&row["answer"];
            for solution in answer["solutions"].as_array().into_iter().flatten(){
                for evidence in solution["evidence"].as_array().into_iter().flatten(){let atom=&evidence["atom"];if seen.insert(atom.to_string()){focus.push(atom.clone());}}
            }
            if answer["status"]=="refuted"{
                for conjunct in answer["conjuncts"].as_array().into_iter().flatten().filter(|v|v["status"]=="refuted"){
                    for evidence in conjunct["negative"].as_array().into_iter().flatten(){let atom=&evidence["atom"];if seen.insert(atom.to_string()){focus.push(atom.clone());}}
                }
            }
        }}
        if let Some(body)=discourse.as_object_mut(){for key in focus_local{body.remove(key);}body.insert("source".into(),json!(s.source));body.insert("meaning".into(),json!({"act":"compound-comprehension","clauseCount":s.answers["clauseCount"]}));body.insert("focus".into(),json!(focus));body.insert("labels".into(),dialogue::labels(&s));body.insert("focusLanguage".into(),json!(s.language));body.insert("independentFocus".into(),json!(independent&&!focus.is_empty()));body.insert("compoundFocus".into(),json!(true));}
    }
    // Keep an independent focus for a conditional answer. It is not a
    // factual assertion or a context-learning example. Follow-up explanation
    // must reopen the exact source witnesses, not silently use older facts.
    if s.phase=="done"&&s.answers["status"]=="conditional"&&s.answers["reviewedSourceQuery"].is_object(){
        let current=s.evidence.roots().collect::<BTreeSet<_>>();
        let witnesses=s.answers["conditionalSolutions"].as_array().into_iter().flatten().flat_map(|row|
            row["evidence"].as_array().into_iter().flatten()).chain(
            s.answers["conditionalRefutations"].as_array().into_iter().flatten().map(|row|&row["evidence"]));
        let roots=witnesses.flat_map(|w|w["sources"].as_array().into_iter().flatten()).filter_map(Value::as_str)
            .filter(|root|current.contains(root)).collect::<BTreeSet<_>>();
        if !roots.is_empty(){
            let mut focus=json!({"schema":"asterion.control.conditional-query-focus/1","atoms":s.meaning["atoms"],"sourceRoots":roots});
            if let Some(excluded)=s.meaning.get("excludedBinding"){focus["excludedBinding"]=excluded.clone();}
            discourse["lastConditionalQuery"]=focus;
        }
    }else if matches!(s.phase.as_str(),"done"|"blocked"|"awaiting-action"){
        if let Some(body)=discourse.as_object_mut(){body.remove("lastConditionalQuery");}
    }
    if matches!(s.discourse["lastGoalTemplate"]["schema"].as_str(),Some("asterion.control.grounded-goal-template/1"|"asterion.control.grounded-goal-template/2"))&&discourse.is_object()&&discourse.get("lastGoalTemplate").is_none(){
        discourse["lastGoalTemplate"]=s.discourse["lastGoalTemplate"].clone();
        if let Some(earlier)=s.discourse.get("earlierGoalTemplates"){discourse["earlierGoalTemplates"]=earlier.clone();}
    }
    if let Some(body)=discourse.as_object_mut(){
        if let Some(candidate)=s.discourse.get("lastOriginalConstruction"){body.entry("lastOriginalConstruction").or_insert_with(||candidate.clone());}
        if let Some(candidate)=s.discourse.get("originalConstructionAcquisition"){body.entry("originalConstructionAcquisition").or_insert_with(||candidate.clone());}
        if let Some(confirmed)=s.discourse.get("confirmedContextualReferences"){
            body.entry("confirmedContextualReferences").or_insert_with(||confirmed.clone());
        }
        body.remove("contextLearningExample");
        body.remove("contextFailedQuestion");body.remove("contextCorrectionExample");
        if updates_discourse{
            body.insert("focusLanguage".into(),json!(s.language));
            body.insert("independentFocus".into(),json!(s.answers["closureComplete"]==true&&
                s.meaning.get("neuralCandidates").is_none()&&s.meaning.get("lexicalCorrection").is_none()&&
                s.meaning.get("clarifiedBy").is_none()&&
                matches!(s.answers["status"].as_str(),Some("supported"|"refuted"))));
        }
    }
    dialogue::retain_history(&s,&mut discourse);
    let mut teaching_offer=Value::Null;
    let mut correction_offer=Value::Null;
    if let Some(example)=context_learning_example(&s){
        if let Some(correction)=context_correction_example(&s,&example){
            correction_offer=json!({"schema":"asterion.control.context-correction-offer/1",
                "utteranceSource":s.source,"earlierSource":correction["source"],"earlierPhrasing":correction["utterance"],
                "basis":CORRECTION_OFFER});
            discourse["contextCorrectionExample"]=correction;
        }else if example["basis"]==SYMBOLIC_OFFER&&(example["meaning"]["atoms"].as_array().is_some_and(|atoms|atoms.len()>1)||
            s.interpretations[0]["independentComposition"]=="english-ordered-wh-roles/1"){
            teaching_offer=json!({"schema":"asterion.control.context-teaching-offer/1",
                "utteranceSource":s.source,"basis":SYMBOLIC_OFFER});
            discourse["contextLearningExample"]=example;
        }else if example["basis"]==SURFACE_REPLAY{
            discourse["contextLearningExample"]=example;
        }
    }
    if let Some(failed)=failed_context_question(&s){
        if !discourse.is_object(){discourse=json!({});}
        discourse["contextFailedQuestion"]=failed;
    }
    if registered_utterance(&s.source)&&matches!(s.context_learning_receipt["state"].as_str(),
        Some("training"|"activated"|"awaiting-independent-evidence"|"retained-prior"|"rolled-back")){
        if !discourse.is_object(){discourse=json!({});}
        discourse["contextLearningControlSource"]=json!(s.source);
    }else if let Some(control_source)=s.discourse["contextLearningControlSource"].as_str().filter(|id|registered_utterance(id)){
        if !discourse.is_object(){discourse=json!({});}
        discourse["contextLearningControlSource"]=json!(control_source);
    }
    dialogue::carry_question_agenda(&s,&mut discourse);dialogue::retain_priority_question(&s,&mut discourse);dialogue::retain_conversation_purposes(&s,&mut discourse);
    if s.discourse["record_ids"].is_array(){discourse["record_ids"]=s.discourse["record_ids"].clone();}
    // An ordinary grounded reply updates the entity focus, not the last
    // observed partner outcome. Retain the host's read-only receipt snapshot;
    // a later status request must still match a live scoped receipt record.
    // Do not carry pending invocation inputs onto the new turn.
    if s.discourse["lastPartnerObservation"].is_object(){
        discourse["lastPartnerObservation"]=s.discourse["lastPartnerObservation"].clone();
    }
    if s.discourse["partnerObservations"].is_object(){
        // Values are receipt snapshots, not queued actions. The host revalidates
        // each observed request against the live scoped receipt before use.
        discourse["partnerObservations"]=s.discourse["partnerObservations"].clone();
    }
    let mut objective_outcome=objective_executive::outcome(&mut s,&original_objective_answer,status)?;
    if answer!=original_objective_answer&&native_presence_plan["actualIntegratedSpokenInitiative"]==true&&answer.starts_with(&original_objective_answer){objective_outcome["actualOriginalCoreAnswerSha256"]=json!(asterion_store::persistence::hash(original_objective_answer.as_bytes()));objective_outcome["actualOptionalInitiativeNotUsedAsObjectiveProof"]=json!(true);objective_outcome["answerSha256"]=json!(asterion_store::persistence::hash(answer.as_bytes()));}
    match dialogue::observe_own_objective_process(&mut s,&objective_outcome){Ok(Some(process_graph))=>discourse["sourceConversationIntentGraph"]=process_graph,Ok(None)=>{},Err(detail)=>{if s.answers.is_object(){s.answers["actualOwnProcessObservationDeferred"]=json!({"detail":detail,"ordinaryOutcomePreserved":true});}}}
    let completed=objective_outcome["objectiveComplete"]==true;
    // Once the original objective is independently complete, its
    // retained proof/meaning already owns the exact result. Do not copy
    // renewable lexical frontiers into a settled native checkpoint.
    if completed||s.phase=="deleted"{source_requested_operation::retire_completed_frontiers(&mut s);}
    let compact_host=q["compactHostResult"]==true;
    let sealed_checkpoint=seal(&s)?;
    // Only the updated host opts into this additional exact field reference.
    // The exported conversation discourse sometimes differs from the native
    // cursor, so compare the actual sealed values before sharing the bytes.
    let compact_discourse=compact_host&&q["compactHostContextDiscourse"]==true&&sealed_checkpoint["value"]["discourse"]==discourse;
    // The sealed state is the exact authoritative representation of these
    // serialized fields. With an explicitly negotiated host transport,
    // construct no second potentially multi-megabyte JSON clone.
    fn top_value<'a>(compact:bool,checkpoint:&Value,key:&str,value:&'a Value)->&'a Value{if compact&&checkpoint["value"].get(key).is_some(){&Value::Null}else{value}}
    if !s.evidence.source_packet_generation_current(){return Err("E_STALE: original Elysium source generation changed before response delivery".into());}
    let original_reference_cache_work={let after=control_language_structure::original_reference_cache_metrics();let d=|i:usize|after[i].saturating_sub(original_reference_cache_before[i]);json!({"actualDecodedAssetHits":d(0),"actualDecodedAssetMisses":d(1),"actualOriginalRecordHits":d(2),"actualOriginalRecordMisses":d(3),"actualVerifiedRawIndexHits":d(4),"actualVerifiedRawIndexMisses":d(5),"actualOriginalDecodedBytes":d(6),"actualSameNativeThreadMeasurement":true})};
    let mut result=json!({"schema":"asterion.control.interaction-result/1","state":status,"phase":s.phase,"objectiveId":s.id,"responseLanguage":s.language,"nativeSpeechExpression":native_speech_expression,"nativeSpeechExpressionEncoded":if native_speech_expression.is_null(){Value::Null}else{json!(native_speech_expression.to_string())},"nativeProgressiveSpeechDelivery":native_progressive_speech_delivery,"nativePresencePlan":native_presence_plan,
        "actualLiveAcousticMeaningComparison":if matches!(s.phase.as_str(),"done"|"blocked")&&!s.live_acoustic_source.is_null(){live_ordinary_voice_source::delivery(&s)}else{Value::Null},
        "objectiveComplete":completed,"objectiveOutcome":objective_outcome,"blocked":matches!(s.phase.as_str(),"blocked"|"awaiting-action")||zero_progress,
        "blockKind":if zero_progress{"resource-admission"}else if s.phase=="awaiting-action"{"external-observation"}else{"competence-or-evidence"},
        "checkpoint":null,"answer":if answer.is_empty(){Value::Null}else{json!(answer)},"meaning":top_value(compact_host,&sealed_checkpoint,"meaning",&s.meaning),
        "interpretations":top_value(compact_host,&sealed_checkpoint,"interpretations",&s.interpretations),"answers":top_value(compact_host,&sealed_checkpoint,"answers",&s.answers),
        "explanationSteps":if s.phase=="done"&&s.meaning["explain"]==true&&s.responses.iter().all(|step|step["belief"].is_string()){json!(s.responses)}else{Value::Null},"plan":top_value(compact_host,&sealed_checkpoint,"plan",&s.plan),"capabilityPlans":top_value(compact_host,&sealed_checkpoint,"capabilityPlans",&s.capability_plans),"blocker":top_value(compact_host,&sealed_checkpoint,"blocker",&s.blocker),"revisionReceipt":top_value(compact_host,&sealed_checkpoint,"revisionReceipt",&s.revision_receipt),
        "reviewedEvidence":if s.evidence.is_empty(){Value::Null}else{s.evidence.progress()},
        "adaptation":s.learning.receipt,"contextLearning":s.context_learning_receipt,"contextTeachingOffer":teaching_offer,
        "contextCorrectionOffer":correction_offer,"actualOriginalOwnerSourceIdentity":if s.phase=="done"&&registered_utterance(&s.source){json!({"schema":"asterion.control.native-original-owner-source-identity/1","actualOriginalOwnerSource":s.source,"actualOriginalOwnerTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"originalIdentityOnly":true,"meaningOrAnswerCorrectnessEstablished":false,"externalEffectsAuthorized":false})}else{Value::Null},"actualOriginalOwnerCorrectionLanguageObservation":dialogue::current_owner_correction_language_observation(&s)?,"paraphraseFeedback":s.paraphrase_receipt,"paraphraseFeedbackOffer":paraphrase_feedback::offer(&s),"generalObjectiveAnalysis":top_value(compact_host,&sealed_checkpoint,"objectiveAnalysis",&s.objective_analysis),
        "contextInterpretation":if read_only_context(&s.meaning){
            json!({"schema":"asterion.control.context-interpretation/1","state":"inferred-read-only",
                "utteranceSource":s.source,"symbolicallyVerified":qualified_query_answers(&s),
                "basis":if s.meaning["composition"]==SOURCE_REFERENCE{
                    if s.capability_plans["contextualExactReferenceInterpretation"]["referenceAuthorities"].as_array().is_some_and(|rows|rows.iter().any(|r|r=="owner-selected-contextual-reference")){
                        "owner-selected-contextual-reference"
                    }else if s.capability_plans["contextualExactReferenceInterpretation"]["referenceAuthorities"].as_array().is_some_and(|rows|rows.iter().any(|r|r=="owner-confirmed-contextual-alias")){
                        "owner-confirmed-contextual-alias"
                    }else if s.capability_plans["contextualExactReferenceInterpretation"]["referenceAuthorities"].as_array().is_some_and(|rows|rows.iter().any(|r|r=="explicit-source-alias")){
                        "explicit-source-alias"
                    }else{"exact-source-reference"}
                }else if s.meaning["composition"]=="assessed-paraphrase-candidate/1"{"assessed-local-paraphrase"}else if s.meaning["composition"]=="independently-learned-semantic-frame/1"{"independently-learned-source-frame"}else{"native-context-model"},
                "joinedAtoms":s.meaning["contextModel"]["joinedAtoms"],
                "coordinatedNegation":s.meaning["contextModel"]["coordinatedNegation"]==true,
                "twoAnswerRoles":s.meaning["contextModel"]["twoAnswerRoles"]==true,
                "factorizedComposition":s.meaning["contextModel"]["factorizedComposition"]==true,
                "groundedRoleTransfer":s.meaning["contextModel"]["groundedRoleTransfer"]==true})
        }else{Value::Null},"context":{"knowledge":null,"nativeLearning":null,"discourse":if compact_discourse{Value::Null}else{discourse},"selfModel":null,"modelRevision":s.model["revision"],"sourceDependencies":sources,"sourceSemanticDependencies":s.learning.source_semantic.provenance()},
        "progress":{"workThisGrant":s.total_work-before,"workTotal":s.total_work,"transitions":transitions,"revision":s.turn,"zeroProgress":zero_progress,"previousComputationalWorkReplayed":0,"terminalTurnObserversExecuted":observe_terminal_turn,"actualPhaseWallTimings":phase_wall_receipts,"actualTerminalObserverWallMs":observer_wall_ms,"actualNativeRequestWallMs":native_request_started.elapsed().as_secs_f64()*1000.,"actualOriginalReferenceCacheWork":original_reference_cache_work,"actualExactHostContextValidationReused":s.exact_host_context_validation_reused},
        "grounding":{"utteranceSource":s.source,"worldEffectsExecuted":false,"independentRetentionApproved":false,
            "assertionAuthority":"source-attributed owner statement, not an external observation"},
        "generalLanguageQualified":false,"generalIntelligenceQualified":false});
    if !compact_host||sealed_checkpoint["value"].get("knowledge").is_none(){result["context"]["knowledge"]=encode(&s.knowledge)?;}
    if !compact_host||sealed_checkpoint["value"].get("learning").is_none(){result["context"]["nativeLearning"]=encode(&s.learning)?;}
    if !compact_host||sealed_checkpoint["value"].get("experiences").is_none(){result["context"]["selfModel"]=encode(&s.experiences)?;}
    result["checkpoint"]=sealed_checkpoint;
    if matches!(s.phase.as_str(),"done"|"blocked"|"awaiting-action"){
        if let Some(request)=q["requestId"].as_str(){host_context_validation_cache::retain(&result["checkpoint"]["value"]["knowledge"],request,q["cacheContinuation"]==true);}
    }
    if result["state"]=="suspended"&&q["cacheContinuation"]==true{
        if let Some(reference)=cursor_cache::retain(s,q,&result["checkpoint"],memory){syntax_scope.retain_exact_host_continuation();result["continuationReference"]=reference;}
    }else if let Some(id)=q["requestId"].as_str(){cursor_cache::retire(id);}
    // A native host that explicitly supports this transport can rehydrate
    // equal subtrees from its exact sealed durable checkpoint. Source facts
    // and ordinary context are unchanged; avoid serializing the same large
    // reviewed measurement/knowledge value several times across JNI.
    if compact_host{
        let mut top=Vec::<&str>::new();let mut context_fields=Vec::<&str>::new();
        for (outer,inner) in [("meaning","meaning"),("interpretations","interpretations"),("answers","answers"),("plan","plan"),("capabilityPlans","capabilityPlans"),("blocker","blocker"),("revisionReceipt","revisionReceipt"),("generalObjectiveAnalysis","objectiveAnalysis")]{
            if result.get(outer).is_some()&&result["checkpoint"]["value"].get(inner).is_some(){top.push(outer);}
        }
        for (outer,inner) in [("knowledge","knowledge"),("nativeLearning","learning"),("selfModel","experiences")]{
            if result["context"].get(outer).is_some()&&result["checkpoint"]["value"].get(inner).is_some(){context_fields.push(outer);}
        }
        if compact_discourse{context_fields.push("discourse");}
        if !top.is_empty()||!context_fields.is_empty(){
            let checkpoint_digest=result["checkpoint"]["digest"].clone();
            for key in &top{result.as_object_mut().unwrap().remove(*key);}
            if let Some(context)=result["context"].as_object_mut(){for key in &context_fields{context.remove(*key);}}
            result["exactSharedCheckpointTransport"]=json!({"schema":"asterion.control.exact-shared-interaction-output/1","checkpointDigest":checkpoint_digest,"sharedTopLevelFields":top,"sharedContextFields":context_fields,"originalReviewAuthorityUnchanged":true});
        }
    }
    if q["internExactNativeResult"]==true{exact_result_transport::compact(&mut result,memory,cancel);}
    Ok(result)
}

// Native source coordinator uses the same perception evidence graph before separate host review.
pub fn candidate_source_visual_interpretation(projections:&[Value],objective:&str,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{visual_context_graph::candidate_source_interpretation(projections,objective,grant,c)}
