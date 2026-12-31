//! Connected Control cognition over the existing shared Asterion foundation.
//! The operation boundary is a trusted host adapter, not a conversational grammar.
#[cfg(test)] pub mod continuation;
#[cfg(not(test))] pub use control_engineering_core::cognition::continuation;
#[cfg(test)] pub mod engineering;
#[cfg(not(test))] #[path="engineering_facade.rs"] pub mod engineering;
mod native_observation_criterion;
pub mod induction;
#[path="local_experimental_skill.rs"]mod local_experimental_skill;
#[cfg(test)] mod protocol_learning;
#[cfg(not(test))] use control_engineering_core::cognition::protocol_learning;
#[cfg(test)] pub mod feature_learning;
#[cfg(not(test))] pub use control_engineering_core::cognition::feature_learning;
pub mod acquisition;
#[cfg(test)] pub mod language;
#[cfg(not(test))] #[path="language_facade.rs"] pub mod language;
mod live_voice_understanding;
pub mod language_pair_learning;
mod neural_pair_query;
mod expert_arbitration_query;
#[cfg(test)] pub mod science;
#[cfg(not(test))] pub use control_engineering_core::cognition::science;
pub mod semantic;
use control_perception_core::factor_graph;
#[cfg(test)] mod compositional_entailment;
#[cfg(not(test))] use control_workspace_core::cognition::compositional_entailment;
#[cfg(test)] pub mod planning;
#[cfg(not(test))] pub use control_cognitive_execution_core::cognition::planning;
#[cfg(test)] pub mod workspace;
#[cfg(not(test))] pub use control_workspace_core::cognition::workspace;
pub use control_perception_core::vision;
pub use control_perception_core::vision_narrative;
use control_perception_core::vision_proposals;
use control_perception_core::vision_hierarchy;
use control_perception_core::vision_localization_learning;
use control_perception_core::vision_spatial_context;
use control_perception_core::vision_grounding;
use control_perception_core::vision_relation_grounding;
use control_perception_core::vision_table;
#[cfg(test)] mod vision_ocr_lexical;
#[cfg(not(test))] use control_workspace_core::cognition::vision_ocr_lexical;
use control_perception_core::vision_active_perception;
use control_perception_core::vision_temporal;
use control_perception_core::vision_raw_encoder;
use control_perception_core::vision_fresh_region;
pub use control_perception_core::vision_metric;
mod visual_temporal;
pub mod context_reference;
pub mod context_copy_edit;

use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;

#[cfg(test)] pub(crate) mod integration;
#[cfg(not(test))] pub(crate) use control_cognitive_execution_core::cognition::integration;
#[cfg(test)] mod partner_tool_intelligence;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::partner_tool_intelligence;
#[cfg(test)] pub(crate) mod binary_compatibility;
#[cfg(not(test))] pub(crate) use control_cognitive_execution_core::cognition::binary_compatibility;
#[cfg(test)] mod binary_wasm;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::binary_wasm;
#[cfg(test)] mod binary_reconstruction;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::binary_reconstruction;
#[cfg(test)] mod source_visual_objective;
#[cfg(not(test))] use control_workspace_core::cognition::source_visual_objective;
#[cfg(test)] mod source_live_observation_demand;
#[cfg(not(test))] use control_workspace_core::cognition::source_live_observation_demand;
#[cfg(test)] mod binary_flow;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::binary_flow;
#[cfg(test)] mod binary_objective;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::binary_objective;
#[cfg(test)] mod objective_audit;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::objective_audit;
#[cfg(test)] mod integration_report;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::integration_report;
#[cfg(test)] mod contract_source;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::contract_source;
#[cfg(test)] mod source_native_goal_role_relevance;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::source_native_goal_role_relevance;
#[cfg(test)] mod contract_schema;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::contract_schema;
mod contract_evidence_document;
mod source_work_skill;
mod project_observation_study;
mod project_build_observation;
mod private_evidence_workbook;
#[cfg(test)] mod integration_office;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::integration_office;
#[cfg(test)] mod relational_observation;
#[cfg(not(test))] use control_workspace_core::cognition::relational_observation;
mod office_observation;
mod artifact_evidence;
mod parallel_objective_supervisor;
#[cfg(test)] mod source_discovery;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::source_discovery;
mod operational_self;
mod presence_agenda;
mod presence_initiative;
mod presence_reflection;
#[cfg(test)] mod native_skill;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::native_skill;
#[cfg(test)] mod native_skill_observation;
#[cfg(not(test))] use control_workspace_core::cognition::native_skill_observation;
#[cfg(test)] mod hybrid_workflow;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::hybrid_workflow;
#[cfg(test)] mod source_acoustic_workflow_fields;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::source_acoustic_workflow_fields;
#[cfg(test)] mod goal_workflow_discovery;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::goal_workflow_discovery;
#[cfg(test)] mod experience_kernel;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::experience_kernel;
#[cfg(test)] mod experience_acquisition;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::experience_acquisition;
#[cfg(test)] mod goal_workflow_adapter;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::goal_workflow_adapter;
#[cfg(test)] mod goal_competence_acquisition;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::goal_competence_acquisition;
#[cfg(test)] mod intrinsic_grammar;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::intrinsic_grammar;
#[cfg(test)] mod structured_program_synthesis;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::structured_program_synthesis;
#[cfg(test)] mod state_trace_synthesis;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::state_trace_synthesis;
#[cfg(test)] mod source_operator_corpus;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::source_operator_corpus;
#[cfg(test)] mod goal_composite_skill;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::goal_composite_skill;
#[cfg(test)] mod goal_learning_cycle;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::goal_learning_cycle;
#[cfg(test)] mod cross_project_learning;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::cross_project_learning;
#[cfg(test)] mod cross_project_method;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::cross_project_method;
#[cfg(test)] mod goal_source_discovery;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::goal_source_discovery;
#[cfg(test)] mod research_explanatory_agenda;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::research_explanatory_agenda;
#[cfg(test)] mod research_investigation;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::research_investigation;
#[cfg(test)] mod research_evidence_graph;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::research_evidence_graph;
#[cfg(test)] mod knowledge_revision;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::knowledge_revision;
#[cfg(test)] mod knowledge_improvement;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::knowledge_improvement;
#[cfg(test)] mod native_workflow_reconfiguration;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::native_workflow_reconfiguration;
mod cognition_failure_discovery;
mod independent_intelligence_suite;
mod independent_case_acquisition;
#[cfg(test)] mod upgrade_failure_revision;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::upgrade_failure_revision;
#[cfg(test)] mod next_discovery_supervisor;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::next_discovery_supervisor;
#[cfg(test)] mod discovery_strategy;
#[cfg(not(test))] use control_cognitive_execution_core::cognition::discovery_strategy;
pub fn execute_cancelable(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    #[cfg(not(test))] engineering::initialize_native_shared_services();
    let op=request["operation"].as_str().ok_or("E_TYPE: cognitive operation")?;
    if op=="cognition.inspect"{
        return Ok(json!({"schema":"asterion.control.cognition/1",
            "wp09Revision":crate::foundation::WP09_REVISION,
            "continuation":"asterion.control.program-continuation/3",
            "continuationAuthority":"authenticated host entry; caller-provided hashes do not confer trust",
            "sharedRuntimeReused":true,"externalIntelligence":false,
            "generalIntelligenceQualified":false,"targetDeviceQualified":false,
            "independentRetentionAuthority":"existing host cognition and task stores"}));
    }
    if matches!(op,"cognition.reverse.inspect"|"cognition.reverse.compare"|"cognition.reverse.reconstruct"){return binary_compatibility::execute(request,cancel);}
    if op=="cognition.voice.live_prefix_understanding"{return live_voice_understanding::observe(request,cancel);}
    if op=="cognition.objective.audit"{return objective_audit::execute(request,cancel);}
    if op.starts_with("cognition.program."){return continuation::execute_cancelable(request,cancel);}
    if op=="cognition.vision.original_scene_motion"{return control_perception_core::original_scene_motion::run(request,cancel);}
    if op=="cognition.vision.resolve_source_objective"{return source_visual_objective::resolve(request,cancel);}
    if op=="cognition.elysium.live_observation_demand"{return source_live_observation_demand::run(request,cancel); }
    if op=="cognition.vision.autonomous_scene_events"{return control_perception_core::autonomous_scene_events::run(request,cancel);}
    if op=="cognition.vision.autonomous_scene_continuity"{return control_perception_core::scene_continuity::run(request,cancel);}
    if op=="cognition.vision.original_highres_video_context"{return control_perception_core::highres_video::run(request,cancel);}
    if op=="cognition.vision.original_source_stereo_depth"{return control_perception_core::original_scene_motion::reconstruct_source_stereo(request,cancel);}
    if op=="cognition.vision.original_source_contour_layering"{return control_perception_core::original_scene_motion::analyze_source_occlusion(request,cancel);}
    if op=="cognition.vision.original_source_articulated_part_context"{return control_perception_core::original_scene_motion::analyze_source_articulated_parts(request,cancel);}
    if op=="cognition.vision.original_source_visibility_context"{return control_perception_core::original_scene_motion::analyze_source_visibility(request,cancel);}
    if op=="cognition.vision.original_source_stereo_odometry"{return control_perception_core::original_scene_motion::reconstruct_source_stereo_odometry(request,cancel);}
    if op=="cognition.vision.original_audiovisual_source_context"{return control_perception_core::audio_visual_context::run(request,cancel);}
    if op=="cognition.vision.original_motion_boundary_proposals"{return control_perception_core::original_scene_motion::discover_motion_boundary_regions(request,cancel);}
    if op=="cognition.vision.original_boundary_regions"{return control_perception_core::original_scene_motion::discover_original_boundary_regions(request,cancel);}
    if op=="cognition.vision.original_connected_photo_scene"{let mut source=request.clone();source["nativeConnectedSourceRegions"]=json!(true);return vision::embedded_scene_graph(&source,cancel);}
    if op=="cognition.vision.open_source_visual_language_context"{return control_perception_core::visual_language_context::analyze(request,cancel);}
    if op=="cognition.vision.open_concept_fit"{return control_perception_core::open_visual_concepts::fit(request,cancel);}
    if op=="cognition.vision.discover_open_concept_candidates"{return control_perception_core::open_visual_concepts::discover(request,cancel);}
    if op=="cognition.vision.open_concept_revise"{return control_perception_core::open_visual_concepts::revise(request,cancel);}
    if op=="cognition.vision.open_concept_rank"{return control_perception_core::open_visual_concepts::rank(request,cancel);}
    if op=="cognition.vision.open_concept_assess"{return control_perception_core::open_visual_concepts::assess(request,cancel);}
    if op=="cognition.vision.encode_visual_source_memory"{return control_perception_core::visual_source_memory::encode_source(request,cancel);}
    if op=="cognition.vision.relate_visual_source_memories"{return control_perception_core::visual_source_memory::relate_sources(request,cancel);}
    if op=="cognition.vision.document_viewport"{return control_perception_core::document_viewport::run(request,cancel);}
    if op=="cognition.vision.document_layout"{return control_perception_core::document_layout::analyze(request,cancel);}
    if op=="cognition.vision.document_diagram_topology"{return control_perception_core::document_diagram::analyze(request,cancel);}
    if op=="cognition.vision.document_visual_panels"{return control_perception_core::document_visual_panels::analyze(request,cancel);}
    if op=="cognition.vision.objective_relevance"{return vision::objective_relevance(request,cancel);}
    if op=="cognition.vision.narrative_rank"{return vision_narrative::execute_cancelable(request,cancel);}
    if op=="cognition.vision.source_analogues"{return vision_narrative::analogue_query(request,cancel);}
    if op=="cognition.vision.concept_hypotheses"{return vision_narrative::concept_query(request,cancel);}
    if op=="cognition.vision.region_hypotheses"{return vision_narrative::region_query(request,cancel);}
    if op=="cognition.vision.propose_regions"{return vision_proposals::query(request,cancel);}
    if op=="cognition.vision.metric_descriptor"{return vision_metric::descriptor(request,cancel);}
    if op=="cognition.vision.metric_fit"{return vision_metric::fit(request,cancel);}
    if op=="cognition.vision.metric_assess"{return vision_metric::assess(request,cancel);}
    if op=="cognition.vision.preview_delta"{return control_perception_core::source_stream_delta::run(request,cancel);}
    if op=="cognition.vision.hierarchical_source_observe"{return control_perception_core::source_hierarchical_representation::observe(request,cancel);}
    if op=="cognition.vision.hierarchical_source_fit"{return control_perception_core::source_hierarchical_representation::fit(request,cancel);}
    if op=="cognition.vision.hierarchical_source_assess"{return control_perception_core::source_hierarchical_representation::assess(request,cancel);}
    if op=="cognition.vision.hierarchical_source_associate"{return control_perception_core::source_hierarchical_representation::associate(request,cancel);}
    if op=="cognition.vision.raw_region_candidate"{return vision_raw_encoder::rank(request,cancel);}
    if op=="cognition.vision.fresh_region_candidate"{return vision_fresh_region::rank(request,cancel);}
    if op=="cognition.vision.dense_spatial_fit"{return vision_spatial_context::fit(request,cancel);}
    if op=="cognition.vision.dense_spatial_assess"{return vision_spatial_context::assess(request,cancel);}
    if op=="cognition.vision.dense_spatial_context"{return vision_spatial_context::query(request,cancel);}
    if op=="cognition.vision.localization.extract"{return vision_localization_learning::extract(request,cancel);}
    if op=="cognition.vision.localization.fit"{return vision_localization_learning::fit(request,cancel);}
    if op=="cognition.vision.localization.infer"{return vision_localization_learning::infer(request,cancel);}
    if op=="cognition.vision.hierarchical_proposals"{return vision_hierarchy::query(request,cancel);}
    if op=="cognition.vision.hierarchical_select"{return vision_hierarchy::select(request,cancel);}
    if op=="cognition.vision.supervised_rank"{return vision_metric::supervised_rank_query(request,cancel);}
    if op=="cognition.vision.supervised_scene_hypotheses"{return vision::supervised_scene_query(request,cancel);}
    if op=="cognition.vision.metric_rank"{return vision_metric::rank_query(request,cancel);}
    if op=="cognition.presence.initiative"{return presence_initiative::select(request,cancel);}
    if op=="cognition.presence.reflect"{return presence_reflection::reflect(request,cancel);}
    if op=="cognition.integration.discovery.scope"{return source_discovery::scope(request);}
    if op=="cognition.integration.discovery.plan"{return source_discovery::execute(request,cancel);}
    if op=="cognition.integration.parallel_objective.plan"{return parallel_objective_supervisor::execute(request,cancel);}
    if matches!(op,"cognition.integration.artifact.plan"|"cognition.integration.artifact.observe"){return artifact_evidence::execute(request,cancel);}
    if matches!(op,"cognition.integration.office.observe"|"cognition.integration.office.revise"|"cognition.integration.office.plan"|"cognition.integration.office.analyze"|"cognition.integration.office.report"){return office_observation::execute(request,cancel);}
    if op=="cognition.vision.temporal.compare"{return vision_temporal::query(request,cancel);}
    if op=="cognition.vision.temporal.sequence"{return vision_temporal::stream(request,cancel);}
    if op=="cognition.vision.temporal.sequence_compact"{return vision_temporal::stream_compact(request,cancel);}
    if op=="cognition.vision.active_perception"{return vision_active_perception::query(request,cancel);}
    if op=="cognition.vision.ocr.lexical_candidates"{return vision_ocr_lexical::execute(request,cancel);}
    if op=="cognition.vision.table.reconstruct"{return vision_table::execute(request,cancel);}
    if op=="cognition.vision.relation_grounding.extract"{return vision_relation_grounding::extract(request,cancel);}
    if op=="cognition.vision.relation_grounding.fit"{return vision_relation_grounding::fit(request,cancel);}
    if op=="cognition.vision.relation_grounding.rank"{return vision_relation_grounding::rank(request,cancel);}
    if op=="cognition.vision.relation_grounding.assess"{return vision_relation_grounding::assess(request,cancel);}
    if op=="cognition.vision.grounding.extract"{return vision_grounding::extract(request,cancel);}
    if op=="cognition.vision.grounding.fit"{return vision_grounding::fit(request,cancel);}
    if op=="cognition.vision.grounding.assess"{return vision_grounding::assess(request,cancel);}
    if op=="cognition.vision.grounding.rank"{return vision_grounding::rank(request,cancel);}
    if op=="cognition.vision.embedded_scene_graph"{return vision::embedded_scene_graph(request,cancel);}
    if op=="cognition.vision.automatic_scene_hypotheses"{return vision::automatic_scene_query(request,cancel);}
    if op.starts_with("cognition.vision.temporal."){return visual_temporal::execute_cancelable(request,cancel);}
    if op.starts_with("cognition.vision."){return vision::execute_cancelable(request,cancel);}
    if op=="cognition.language.expert_arbitration.rank"{return expert_arbitration_query::query(request,cancel);}
    if op=="cognition.language.neural_pair.rank"{return neural_pair_query::query(request,cancel);}
    if op=="cognition.language.context_reference"{return context_reference::execute_cancelable(request,cancel);}
    if op=="cognition.language.context_copy_edit"{return context_copy_edit::execute_cancelable(request,cancel);}
    if op=="cognition.language.parse"&&request["actualValueFreeRetrievalProjectionRequested"]==true{return workspace::typed_retrieval_parse(request,cancel);}
    if op.starts_with("cognition.language."){return language::execute_cancelable(request,cancel);}
    if op.starts_with("cognition.engineering."){return engineering::execute_cancelable(request,cancel);}
    if matches!(op,"cognition.induction.feature_fit"|"cognition.induction.feature_assess"){return feature_learning::execute_cancelable(request,cancel);}
    if op=="cognition.induction.protocol_infer"{return protocol_learning::infer(request,cancel);}
    if op=="cognition.induction.protocol_apply"{return protocol_learning::apply(request,cancel);}
    if op=="cognition.induction.protocol_refine"{return protocol_learning::refine(request,cancel);}
    if op=="cognition.induction.protocol_probe"{return protocol_learning::probe(request,cancel);}
    if op=="cognition.induction.protocol_project"{return protocol_learning::project(request,cancel);}
    if op=="cognition.induction.protocol_project_revise"{return protocol_learning::project_revise(request,cancel);}
    if op.starts_with("cognition.induction."){return induction::execute_cancelable(request,cancel);}
    if op.starts_with("cognition.acquire."){return acquisition::execute_cancelable(request,cancel);}
    if op.starts_with("cognition.science."){return science::execute_cancelable(request,cancel);}
    if op=="cognition.semantic.exact_factor_map"{return factor_graph::execute(request,cancel);}
    if op=="cognition.semantic.compositional_entailment"{return compositional_entailment::execute(request,cancel);}
    if op.starts_with("cognition.semantic."){return semantic::execute_cancelable(request,cancel);}
    if op.starts_with("cognition.plan."){return planning::execute_cancelable(request,cancel);}
    if op=="cognition.integration.plan"{return integration::execute(request,cancel);}
    if op=="cognition.integration.observe"{return integration::observe(request,cancel);}
    if op=="cognition.integration.typed_partner.project_outcome"{return partner_tool_intelligence::project_outcome(request,cancel);}
    if op=="cognition.integration.typed_partner.follow_up"{return partner_tool_intelligence::follow_up(request,cancel);}
    if op=="cognition.integration.catalog.compose"{return integration::compose_catalog(request);}
    if op=="cognition.integration.report"{return integration_report::create(request,cancel);}
    if op=="cognition.operational_self.query"{return operational_self::execute(request,cancel);}
    if op=="cognition.integration.private_project.intervene"{return project_observation_study::intervention::step(request,cancel,|q|match q["operation"].as_str(){Some("cognition.engineering.analyze")=>engineering::execute_cancelable(q,cancel),Some("cognition.program.run"|"cognition.program.resume")=>continuation::execute_cancelable(q,cancel),_=>Err("E_SCOPE: closed-project comparison child".into())});}
    if op=="cognition.integration.original_contract.plan"{return contract_source::step(request,cancel);}
    if op=="cognition.integration.original_contract.inspect_schema"{return contract_schema::inspect(request,cancel);}
    if op=="cognition.integration.original_contract_evidence.prepare"{return contract_evidence_document::prepare(request,cancel);}
    if op=="cognition.integration.private_project.observation_study"{return project_observation_study::step(request,cancel,|q|match q["operation"].as_str(){Some("cognition.engineering.analyze")=>engineering::execute_cancelable(q,cancel),Some("cognition.program.run"|"cognition.program.resume")=>continuation::execute_cancelable(q,cancel),_=>Err("E_SCOPE: closed-project comparison child".into())});}
    if op=="cognition.integration.private_evidence.workbook"{return private_evidence_workbook::prepare(request,cancel);}
    if op=="cognition.integration.project.observed_build"{return project_build_observation::verify(request);}
    if op=="cognition.integration.document.read"{return integration_report::read_document(request,cancel);}
    if op=="cognition.integration.skill.create"{return integration::create_skill(request,cancel);}
    if op=="cognition.integration.local_lab.step"{return local_experimental_skill::step(request,cancel,|q|match q["operation"].as_str(){Some("cognition.engineering.self.learning.invent_hidden_associative_state")=>engineering::execute_cancelable(q,cancel),Some("cognition.program.run"|"cognition.program.resume")=>continuation::execute_cancelable(q,cancel),Some("cognition.science.discover_table")=>science::execute_cancelable(q,cancel),Some("cognition.integration.native_skill.create"|"cognition.integration.native_skill.start"|"cognition.integration.native_skill.resume")=>native_skill::execute(q,cancel),_=>Err("E_SCOPE: local experiment native child".into())});}
    if op.starts_with("cognition.integration.hybrid_workflow."){return hybrid_workflow::execute(request,cancel);}
    if op=="cognition.integration.native_skill.bind_observations"{return native_skill_observation::bind(request,cancel);}
    if op=="cognition.integration.native_skill.start_observed"{return native_skill_observation::start(request,cancel);}
    if op=="cognition.integration.self_evolution.capture_failure"{return cognition_failure_discovery::capture(request,cancel);}
    if op=="cognition.integration.self_evolution.discover_failure"{return cognition_failure_discovery::discover(request,cancel);}
    if op=="cognition.integration.self_evolution.replay_failure"{return cognition_failure_discovery::replay(request,cancel);}
    if op=="cognition.integration.self_evolution.qualify_workflow"{return native_workflow_reconfiguration::qualify(request,cancel);}
    if op=="cognition.integration.self_evolution.prepare_behavior_suite"{return independent_intelligence_suite::prepare(request,cancel);}
    if op=="cognition.integration.self_evolution.acquire_behavior_cases"{return independent_case_acquisition::acquire(request,cancel);}
    if op=="cognition.integration.self_evolution.run_behavior_suite"{return independent_intelligence_suite::run(request,cancel);}
    if op=="cognition.integration.self_evolution.project_behavior_inputs"{return independent_intelligence_suite::project_inputs(request,cancel);}
    if op=="cognition.integration.self_evolution.run_behavior_inputs"{return independent_intelligence_suite::run_inputs(request,cancel);}

    if op=="cognition.integration.self_evolution.compare_behavior_suite"{return independent_intelligence_suite::compare_runs(request,cancel);}
    if op=="cognition.integration.self_evolution.discover_upgrade_failure"{return upgrade_failure_revision::discover(request,cancel);}

    if op.starts_with("cognition.integration.native_skill."){return native_skill::execute(request,cancel);}
    if op=="cognition.interact"{return workspace::execute_cancelable(request,cancel);}
    Err(format!("E_UNSUPPORTED: native cognitive operation {op}"))
}
