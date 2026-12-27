//! Evidence-driven construction of ordinary WP09 programs.
//!
//! This is a Control-specific acquisition/search mechanism, not a second file
//! language. Its learned productions contain the existing `asterion.program/1`
//! AST. Construction cannot execute host effects or promote its own results.
//! Fit observations, independent experiments, and successor authority remain
//! distinct. A finite fit is explicitly not a claim of general competence.
mod analysis;
mod grammar;
mod search;
mod evaluation;
mod python_source;
mod rust_source;
mod rust_source_frontier;
mod rust_repository;
mod typescript_repository;
mod rust_linker;
pub(crate) mod python_syntax;
mod python_frontend;
mod repository;
mod repository_revision;
mod repository_workflow;
mod repository_execution;
mod repository_contracts;
mod repository_probes;
mod repository_input_structure;
mod repository_probe_objective;
mod repository_authored_evidence;
mod repository_rust_authored_evidence;
mod repository_typescript_authored_evidence;
mod repository_authored_repair;
mod repository_objective_repair;
mod repository_repair_competition;
mod repository_semantic_search;
mod repository_system_invention;
mod effect_protocol_invention;
mod self_upgrade_observation;
mod self_source_upgrade;
mod self_evolution_bundle;
mod source_failure_evolution;
mod source_port_inventory;
pub(super) use source_port_inventory::acquisition_operators;
mod android_inferred_system;
mod source_effect_architecture;
mod multi_resource_source_architecture;
mod project_debugging;
mod sequence_algorithm_invention;
mod relational_inductive_invention;
mod inferred_algorithm_component;
mod inferred_state_workflow;
mod repository_algorithm_extension;
mod natural_source_project;
mod ordinary_language_ir;
mod ordinary_variant_ir;
mod typed_program_source_lifting;
mod foreign_source_project_revision;
mod source_effect_history;
mod whole_project_goal;
mod repository_architecture_repair;
mod plain_goal_lifecycle_source;
pub(crate) mod plain_goal_dataflow_source;
mod natural_requirement_frames;
pub(crate) mod plain_goal_state_architecture;
mod plain_state_android_source;
mod plain_dataflow_android_source;
mod plain_source_task_project;
mod original_source_architecture_dag;
mod original_constraint_project;
mod finite_domain_program_synthesis;
mod original_relational_rule_project;
mod compiler_diagnostic_adapter;
mod compiler_source_repair;
mod compiler_repair_continuation;
mod repository_missing_callable;
mod repository_autodiscovery;
mod repository_investigation;
mod repository_api_scenarios;
mod repository_behavioral_compiler;
mod repository_exception_scope;
mod source_role_learning;
mod mechanism_invention;
mod lifecycle_invention;
mod graph_recurrence_invention;
mod index_invention;
mod replica_invention;
mod graph_formula;
mod lifecycle_interface;
mod resource_pipeline_sources;
mod mechanism_linker;
mod mechanism_graph;
mod behavioral_agenda;
mod conditional_project;
mod mechanism_owned_predicate;
mod mechanism_semantic_expression;
mod mechanism_java;
mod mechanism_go;
mod mechanism_cpp;
mod mechanism_c;
mod mechanism_kotlin;
mod mechanism_rust;
mod source_backends;
mod mechanism_javascript;
mod interface_invention;
mod reachable_interface;
mod reachable_interface_source;
#[path="engineering/visual_output/visual_document.rs"] pub(crate) mod visual_document;
mod interface_construction_continuation;
pub(crate) fn quote_revision_source(p:&Value,cancel:&std::sync::atomic::AtomicBool)->Result<Value,String>{mechanism_javascript::quote_revision_program(p,cancel)}
pub(crate) fn compile_revision_source(q:&Value,cancel:&std::sync::atomic::AtomicBool)->Result<Value,String>{mechanism_javascript::lower_revision_program(q,cancel)}

pub(crate) fn advance_source_interface(request:&Value,journal:&Value,grant:&Value,cancel:&std::sync::atomic::AtomicBool)->Result<Value,String>{
 interface_construction_continuation::advance(request,journal,grant,cancel)
}
mod demand_cache_lowering;
mod program_application;
mod program_service;
mod project_dataflow;
mod event_project;
mod transfer_learning;
mod transfer_portfolio;
mod transfer_repository;
mod transfer_reference;
mod transfer_repair_learning;
mod event_workspace;
mod network_application;
mod constrained_scheduler;
mod integrated_product;
mod product_decomposition;
mod semantic_port_projection;
mod product_workspace;
mod active_automaton_invention;
mod symbolic_transducer_invention;
mod declarative_transition_invention;
mod protocol_goal_planner;
mod transfer_behavior_regions;
mod self_source_diagnosis;
mod self_source_abstraction;
mod abstraction_beta;
mod self_source_module;
mod self_source_root_abstraction;
mod source_symbolic_partition;
mod source_architecture_competence;
mod rust_primitive_conversion;
mod self_abstraction_qualification;
mod source_successor;
mod source_project_surface;
mod source_project_component;
mod latent_associative_invention;
mod source_portable_component;
mod rust_structural_source;
mod transfer_value_regions;
mod relational_fixed_point_invention;
mod declarative_interval_optimizer;
mod incremental_product;
mod transfer_authored_evidence;
mod transfer_repertoire;
mod transfer_callable;
mod output_visual_plan;
mod transfer_joint;
mod source_alias_proof;
mod transfer_composition;
mod transfer_causal_learning;
mod relational_report;
mod interface_revision;
mod repository_maintenance;
mod repository_assembly;
mod repository_components;
mod product_workshop_bridge;
mod product_outline;
mod system_contract;
mod system_source;
mod system_workflows;
mod system_inference;
mod primitive_fit_search;
mod element_fit_search;
pub(crate) mod repository_learning;
pub(crate) mod repository_grounding;
mod python_backend;
mod python_scan;
mod hygiene;
mod edit;
pub(crate) mod source_projection;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeMap, sync::atomic::AtomicBool};

pub use analysis::analyze_program;
pub use grammar::{acquire_grammar, Grammar, Production};
pub use search::{start_search, resume_search};
pub use evaluation::{start_evaluation, resume_evaluation};



pub(crate) fn required<'a>(value: &'a Value, key: &str) -> Result<&'a Value, String> {
    value.get(key).ok_or_else(|| format!("E_INPUT: engineering {key} required"))
}
pub(crate) fn nonempty(value: &Value, key: &str) -> Result<String, String> {
    required(value, key)?.as_str().filter(|v| !v.is_empty()).map(str::to_owned)
        .ok_or_else(|| format!("E_TYPE: engineering {key} must be nonempty text"))
}
pub(crate) fn program(body: Value, functions: &BTreeMap<String, Value>) -> Value {
    json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1",
        "functions":functions,"body":body})
}

/// Rebase both a measured lower bound and an adaptive requested grant from
/// the child's remaining memory to the enclosing computation's total grant.
/// Keeping the distinction avoids declaring a child-relative number already
/// satisfied by the parent's larger reservation.
/// A direct original software objective may enter the same pure native
/// invention pipeline from ordinary language, without forcing a repository
/// selection or a special UI mode. A typed source-derived contract is the
/// admission evidence; no external effects or publication are requested.
pub(crate) fn source_target(language:&str)->Option<&'static str>{source_backends::canonical(language)}
pub(crate) fn source_targets()->&'static [&'static str]{source_backends::TARGETS}
pub(crate) fn probe_network_application(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{network_application::probe(original,root,projects)}
pub(crate) fn probe_event_workspace(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{event_workspace::probe(original,root,projects)}
pub(crate) fn probe_event_project(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{event_project::probe(original,root,projects)}
pub(crate) fn probe_project_dataflow(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{project_dataflow::probe(original,root,projects)}
pub(crate) fn probe_conditional_project(original:&str,root:&str,projects:&Value,grammar:&Value)->Result<Option<Value>,String>{conditional_project::probe(original,root,projects,grammar)}
pub(crate) fn probe_protocol_goal_planning(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{protocol_goal_planner::probe(original,root,projects)}
pub(crate) fn probe_multi_skill_planning(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{declarative_transition_invention::probe_multi_skill_planning(original,root,projects)}
pub(crate) fn probe_learned_state_planning(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{declarative_transition_invention::probe_learned_state_planning(original,root,projects)}
pub(crate) fn probe_whole_project_intent(original:&str,root:&str,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 whole_project_goal::probe_ordinary_intent(original,root,memory,cancel)
}
pub(crate) fn probe_original_construction(original:&str,root:&str,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if let Some(contract)=declarative_transition_invention::probe_planning(original,root)?{return Ok(Some(json!({"operation":"cognition.engineering.project.minimum-cost-planning","contract":contract,"publicationAuthorized":false,"externalEffectsAuthorized":false})));}
 if let Some(contract)=relational_fixed_point_invention::probe(original,root)?{return Ok(Some(json!({"operation":"cognition.engineering.project.relational-fixed-point","contract":contract,"publicationAuthorized":false,"externalEffectsAuthorized":false})));}
 if let Some(contract)=declarative_transition_invention::probe(original,root)?{return Ok(Some(json!({"operation":"cognition.engineering.project.declarative-transition","contract":contract,"publicationAuthorized":false,"externalEffectsAuthorized":false})));}
 if let Some(contract)=integrated_product::probe(original,root,memory,cancel)?{return Ok(Some(json!({"operation":"cognition.engineering.project.integrated-product","contract":contract,"publicationAuthorized":false,"externalEffectsAuthorized":false})));}
 if let Some(contract)=constrained_scheduler::probe(original,root)?{return Ok(Some(json!({"operation":"cognition.engineering.project.constrained-scheduler","contract":contract,"publicationAuthorized":false,"externalEffectsAuthorized":false})));}
 if let Some(contract)=relational_report::probe(original,root)?{return Ok(Some(json!({"operation":"cognition.engineering.project.relational-report","contract":contract,"publicationAuthorized":false,"externalEffectsAuthorized":false})));}
 if let Some(contract)=mechanism_graph::probe(original,root)?{
  return Ok(Some(json!({"operation":"cognition.engineering.mechanism.compose","contract":contract,"publicationAuthorized":false,"externalEffectsAuthorized":false})));
 }
 if let Some(contract)=replica_invention::conversational_contract(original,root)?{
  return Ok(Some(json!({"operation":"cognition.engineering.mechanism.invent","contract":contract,"publicationAuthorized":false,"externalEffectsAuthorized":false})));
 }
 if let Some(contract)=index_invention::conversational_contract(original,root)?{
  return Ok(Some(json!({"operation":"cognition.engineering.mechanism.invent","contract":contract,"publicationAuthorized":false,"externalEffectsAuthorized":false})));
 }
 if let Some(contract)=graph_recurrence_invention::conversational_contract(original,root)?{
  return Ok(Some(json!({"operation":"cognition.engineering.mechanism.invent","contract":contract,"publicationAuthorized":false,"externalEffectsAuthorized":false})));
 }
 if let Some(contract)=lifecycle_invention::conversational_contract(original,root)?{
  return Ok(Some(json!({"operation":"cognition.engineering.mechanism.invent","contract":contract,"publicationAuthorized":false,"externalEffectsAuthorized":false})));
 }
 if let Some(contract)=mechanism_invention::conversational_contract(original,root,memory,cancel)?{
  return Ok(Some(json!({"operation":"cognition.engineering.mechanism.invent","contract":contract,"publicationAuthorized":false,"externalEffectsAuthorized":false})));
 }
 Ok(None)
}
pub(crate) fn include_parent_memory(blocker:&mut Value,reserved:u64){
    for field in ["minimumMemoryBytes","requestedMemoryBytes"]{
        if let Some(needed)=blocker[field].as_u64(){blocker[field]=json!(needed.saturating_add(reserved));}
    }
}
pub(crate) fn memory_need(blocker:&Value)->Option<u64>{
    ["minimumMemoryBytes","requestedMemoryBytes"].into_iter().filter_map(|field|blocker[field].as_u64()).max()
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
pub struct Observation {
    pub id: String,
    pub source_root: String,
    pub input: Value,
    pub output: Value,
    /// When present, the procedure constructs a WP09 expression/program which
    /// is then executed on this separately supplied input. The constructor
    /// cannot inspect this context or its expected output.
    #[serde(default, skip_serializing_if="Option::is_none",deserialize_with="present_value")]
    pub execution_input: Option<Value>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub execution_scope: Option<BTreeMap<String,Value>>,
    #[serde(default="fit_partition")]
    pub partition: String,
}
fn fit_partition() -> String { "fit".into() }
fn present_value<'de,D:serde::Deserializer<'de>>(deserializer:D)->Result<Option<Value>,D::Error>{
    Value::deserialize(deserializer).map(Some)
}
pub(crate) fn generated_program(value:&Value,observation:&Observation)->Result<Value,String>{
    let mut result=if value["schema"]=="asterion.program/1"{value.clone()}else{program(value.clone(),&BTreeMap::new())};
    if let Some(scope)=&observation.execution_scope{
        let body=result["body"].take();result["body"]=json!({"op":"let","bindings":scope.iter().map(|(name,value)|
            json!({"name":name,"value":{"op":"const","value":value}})).collect::<Vec<_>>(),"body":body});
    }Ok(result)
}

pub(crate) fn observations(value: &Value, fit_only: bool) -> Result<Vec<Observation>, String> {
    let rows: Vec<Observation> = serde_json::from_value(value.clone()).map_err(|e| format!("E_TYPE: engineering observations: {e}"))?;
    if rows.is_empty() { return Err("E_EVIDENCE: nonempty actual observations required".into()); }
    let mut ids = std::collections::BTreeSet::new();
    for row in &rows {
        if row.id.is_empty() || row.source_root.is_empty() || !ids.insert(&row.id) {
            return Err("E_EVIDENCE: unique observations with original source roots required".into());
        }
        if fit_only && row.partition != "fit" {
            return Err("E_SCOPE: protected evaluation observations cannot enter construction".into());
        }
        if row.execution_scope.is_some()&&row.execution_input.is_none(){return Err("E_SCOPE: constructor caller scope requires explicit executionInput".into());}
        if !matches!(row.partition.as_str(), "fit" | "evaluation" | "retention") {
            return Err("E_TYPE: explicit observation partition required".into());
        }
    }
    Ok(rows)
}

/// The native conversational runner may invoke only closed, pure owned programs.
pub(crate) fn validate_owned_execution(program:&Value)->Result<(),String>{analysis::pure_closed(program)}
/// Internal native graph lift uses the same observed source contract guard
/// as repository construction; it does not add a runtime/tool authority.
pub(super) fn guard_original_native_stage_call(stage:&Value,entry:&str,input:Value)->Result<Value,String>{
    repository_system_invention::guarded_original_native_stage(stage,entry,input)
}
/// Link an actual acquired pure source computation into a new owned
/// lexical mechanism without interpreting old examples as defaults.
pub(crate) fn link_pure_mechanism(program:&Value,namespace:&str)->Result<(std::collections::BTreeMap<String,Value>,String),String>{
    mechanism_linker::link(program,namespace)
}

pub fn execute_cancelable(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    let operation = request["operation"].as_str().unwrap_or("");
    match operation {
        "cognition.engineering.inspect" => Ok(json!({
            "schema":"asterion.control.engineering.capabilities/1",
            "programFormat":"asterion.program/1",
            "mechanisms":["source-grounded typed production acquisition","lexical-scope and control/data-flow analysis",
                "persistent version-space program construction","type-directed source repair","independent experiment execution",
                "exact candidate/source provenance","continuation of individual program trials",
                "native pure-Python constructor semantics and source reconstruction","source-wide conditional generated-binding discovery",
                "source-inferred interface correspondence through record-field data flow","native repair of exact original repository module with re-linked caller assessment"],
            "limitations":["search completeness is relative to acquired productions and physical resources",
                "source profiles are WP09 term programs and admitted pure Python constructors; generic host AST parsing is required",
                "source scan hypotheses require independent behavior evidence; unsupported source stays unresolved",
                "fit and evaluation receipts do not grant publication or successor authority"],
            "generalEngineeringQualified":false,"generalSelfEvolutionQualified":false
        })),
        "cognition.engineering.analyze" => analyze_program(required(request, "program")?, request.get("inputTypes")),
        "cognition.engineering.edit" => edit::edit(request,cancel),
        "cognition.engineering.acquire" => acquire_grammar(request, cancel),
        "cognition.engineering.python.parse" => python_syntax::parse(request),
        "cognition.engineering.python.import" => python_source::import(request),
        "cognition.engineering.rust.import" => rust_source::import(request,cancel),
        "cognition.engineering.rust.propose_repair" => rust_source::propose(request,cancel),
        "cognition.engineering.python.arguments" => python_frontend::arguments(request),
        "cognition.engineering.repository.import" => repository::import(request,cancel),
        "cognition.engineering.repository.construct_missing_callable" => repository_missing_callable::run(request,cancel),
        "cognition.engineering.repository.index" => repository::index(request,cancel),
        "cognition.engineering.repository.investigate" => repository_investigation::run(request,cancel),
        "cognition.engineering.repository.api_scenarios" => repository_api_scenarios::run(request,cancel),
        "cognition.engineering.repository.api_trace_candidate" => repository_api_scenarios::trace_candidate(request,cancel),
        "cognition.engineering.repository.api_trace_repair" => repository_api_scenarios::trace_repair(request,cancel),
        "cognition.engineering.repository.propose_repair" => repository_revision::propose(request,cancel),
        "cognition.engineering.repository.repair_workflow" => repository_workflow::run(request,cancel),
        "cognition.engineering.repository.execute_workflow" => repository_execution::run(request,cancel),
        "cognition.engineering.repository.contracts" => repository_contracts::run(request,cancel),
        "cognition.engineering.repository.probe_behavior" if request["observeSourceBehavior"]==true => {
            if request["diagnoseOnly"]!=true||request.get("entries").is_some(){Err("E_SCOPE: broad source observation requires read-only autonomous entry discovery".into())}
            else{repository_autodiscovery::run(request,cancel)}
        },
        "cognition.engineering.repository.probe_behavior" => repository_probes::run(request,cancel),
        "cognition.engineering.repository.role_fit" | "cognition.engineering.repository.role_assess" => source_role_learning::execute(request,cancel),
        "cognition.engineering.repository.behavioral_compiler_assess" => repository_behavioral_compiler::assess(request,cancel),
        "cognition.engineering.repository.exception_scope_assess" => repository_exception_scope::assess(request,cancel),
        "cognition.engineering.self.source_upgrade.propose" => self_source_upgrade::run(request,cancel),
        "cognition.engineering.repository.objective_repair" if repository_exception_scope::recognizes(request) => repository_exception_scope::propose(request,cancel),
        "cognition.engineering.repository.objective_repair" if request["priorCompilerCandidate"].is_object() => crate::reasoning::source::java_api_repair::continue_candidate(request,cancel),
        "cognition.engineering.repository.objective_repair" if request["compilerObservation"].is_object() => crate::reasoning::source::java_api_repair::propose(request,cancel),
        "cognition.engineering.repository.objective_repair" if repository_semantic_search::documented::eligible(request) => match repository_semantic_search::documented::try_run(request,cancel)? {Some(result)=>Ok(result),None=>repository_autodiscovery::run(request,cancel)},
        "cognition.engineering.repository.objective_repair" if request.get("entries").is_none() => repository_autodiscovery::run(request,cancel),
        "cognition.engineering.repository.objective_repair" => repository_objective_repair::run(request,cancel),
        "cognition.engineering.mechanism.invent" | "cognition.engineering.mechanism.invent_from_source" => mechanism_invention::invent(request,cancel),
        "cognition.engineering.mechanism.compose" => mechanism_graph::construct(request,cancel),
        "cognition.engineering.mechanism.emit" => source_backends::emit(request),
        "cognition.engineering.behavioral.agenda" => behavioral_agenda::run(request,cancel),
        "cognition.engineering.behavioral.target_seed" => behavioral_agenda::target_seed(request,cancel),
        "cognition.engineering.behavioral.conditional_seed" => behavioral_agenda::conditional_seed(request,cancel),
        "cognition.engineering.mechanism.conditional_project" => conditional_project::construct(request,cancel),
        "cognition.engineering.project.dataflow" => project_dataflow::construct(request,cancel),
        "cognition.engineering.project.events" => event_project::construct(request,cancel),
        "cognition.engineering.transfer.learn" => transfer_learning::learn(request,cancel),
        "cognition.engineering.transfer.propose" => transfer_learning::propose(request,cancel),
        "cognition.engineering.transfer.portfolio.create" => transfer_portfolio::create(request,cancel),
        "cognition.engineering.transfer.portfolio.observe" => transfer_portfolio::observe(request,cancel),
        "cognition.engineering.transfer.portfolio.propose" => transfer_portfolio::propose(request,cancel),
        "cognition.engineering.transfer.repository" => transfer_repository::propose(request,cancel),
        "cognition.engineering.transfer.reference" => transfer_reference::derive(request,cancel),
        "cognition.engineering.transfer.learn_repository_repairs" => transfer_repair_learning::learn(request,cancel),
        "cognition.engineering.project.event-workspace" => event_workspace::construct(request,cancel),
        "cognition.engineering.project.network-application" => network_application::construct(request,cancel),
        "cognition.engineering.project.relational-fixed-point" => relational_fixed_point_invention::construct(request,cancel),
        "cognition.engineering.project.minimum-cost-planning" => declarative_transition_invention::construct_planning(request,cancel),
        "cognition.engineering.project.protocol-goal-planning" => protocol_goal_planner::construct(request,cancel),
        "cognition.engineering.project.multi-skill-goal-planning" => declarative_transition_invention::construct_multi_skill_planning(request,cancel),
        "cognition.engineering.self.source_abstraction.qualify" => self_abstraction_qualification::qualify(request,cancel),
        "cognition.engineering.self.source_abstraction" => self_source_abstraction::propose(request,cancel),
        "cognition.engineering.self.source_abstraction.generalize" => self_source_abstraction::generalize(request,cancel),
        "cognition.engineering.self.source_abstraction.cross_module" => self_source_abstraction::cross_module(request,cancel),
        "cognition.engineering.self.source_abstraction.independent_roots" => self_source_root_abstraction::propose(request,cancel),
        "cognition.engineering.self.source_abstraction.semantic_roots" => self_source_root_abstraction::semantic_roots(request,cancel),
        "cognition.engineering.self.source_abstraction.symbolic_roots" => self_source_root_abstraction::symbolic_roots(request,cancel),
        "cognition.engineering.self.source_algorithm.qualify_stream_projection" => self_source_root_abstraction::stream::verify_projection(request,cancel),
        "cognition.engineering.self.source_algorithm.streaming_architecture" => self_source_root_abstraction::stream::learn(request,cancel),
        "cognition.engineering.self.learning.compose_source_operators_for_hidden_state" => latent_associative_invention::composition::run(request,cancel),
        "cognition.engineering.self.learning.invent_hidden_associative_state" => latent_associative_invention::run(request,cancel),
        "cognition.engineering.self.learning.actively_reconstruct_hidden_state" => latent_associative_invention::active::run(request,cancel),
        "cognition.engineering.self.source_algorithm.evaluate_open_public_question"|"cognition.engineering.self.source_algorithm.repair_after_observation" => self_source_root_abstraction::decision::role_laws::joint::diagnosis::run(request,cancel),
        "cognition.engineering.self.source_algorithm.repair_reviewed_project" => self_source_root_abstraction::decision::role_laws::project_repair(request,cancel),
        "cognition.engineering.self.source_algorithm.diagnose_working_components" => self_source_root_abstraction::decision::role_laws::joint::diagnosis::run(request,cancel),
        "cognition.engineering.self.source_algorithm.joint_missing_components" => self_source_root_abstraction::decision::role_laws::joint::run(request,cancel),
        "cognition.engineering.self.source_algorithm.acquire_working_laws" => self_source_root_abstraction::decision::role_laws::remember(request,cancel),
        "cognition.engineering.self.source_algorithm.transfer_working_laws" => self_source_root_abstraction::decision::role_laws::run(request,cancel),
        "cognition.engineering.self.source_algorithm.learn" => self_source_root_abstraction::decision::learn(request,cancel),
        "cognition.engineering.self.source_algorithm.transduce" => self_source_root_abstraction::decision::transducer::learn(request,cancel),
        "cognition.engineering.self.source_algorithm.qualify_transducer" => self_source_root_abstraction::decision::transducer::verify(request,cancel),
        "cognition.engineering.self.architecture.acquire" => source_architecture_competence::acquire(request,cancel),
        "cognition.engineering.self.architecture.orchestrate" => source_architecture_competence::orchestrate(request,cancel),
        "cognition.engineering.self.architecture.plan" => source_architecture_competence::plan(request,cancel),
        "cognition.engineering.source_successor.portable" => source_portable_component::construct(request,cancel),
        "cognition.engineering.source_successor.qualify" if request["componentMode"]=="whole-reviewed-project" => source_project_component::qualify(request,cancel),
        "cognition.engineering.source_successor.qualify" => source_successor::qualify(request,cancel),
        "cognition.engineering.source_successor.invoke"|"cognition.engineering.source_successor.verify" if request["qualifiedComponent"]["body"]["schema"]==source_project_component::SCHEMA => source_project_component::execute(request,cancel),
        "cognition.engineering.source_successor.invoke"|"cognition.engineering.source_successor.verify" => source_successor::execute(request,cancel),
        "cognition.engineering.self.source_repair" => self_source_diagnosis::run(request,cancel),
        "cognition.engineering.repository.differential_semantic_repair" => repository_semantic_search::run(request,cancel),
        "cognition.engineering.project.compiler_repair_continuation" => compiler_repair_continuation::run(request,cancel),
        "cognition.engineering.project.solve_original_goal" => whole_project_goal::run(request,cancel),
        "cognition.engineering.project.construct_ordinary_source" => natural_source_project::run(request,cancel),
        "cognition.engineering.repository.extend_with_algorithm" => repository_algorithm_extension::run(request,cancel),
        "cognition.engineering.project.invent_relational_algorithm" => relational_inductive_invention::run(request,cancel),
        "cognition.engineering.project.invent_sequence_algorithm" => sequence_algorithm_invention::run(request,cancel),
        "cognition.engineering.project.debug" => project_debugging::run(request,cancel),
        "cognition.engineering.project.invent_source_system" => repository_system_invention::run(request,cancel),
        "cognition.engineering.self.evolution_bundle.qualify" => self_evolution_bundle::qualify(request,cancel),
        "cognition.engineering.self.source_failure_evolution" => source_failure_evolution::run(request,cancel),
        "cognition.engineering.self.source_upgrade.assess_worker" => self_upgrade_observation::assess(request),
        "cognition.engineering.self.evolution_bundle.runtime_transition" => self_evolution_bundle::runtime_transition(request,cancel),
        "cognition.engineering.self.evolution_bundle.rollback" => self_evolution_bundle::rollback(request,cancel),
        "cognition.engineering.project.learned-state-goal-planning" => declarative_transition_invention::construct_learned_state_planning(request,cancel),
        "cognition.engineering.project.declarative-transition" => declarative_transition_invention::construct(request,cancel),
        "cognition.engineering.project.integrated-product" => integrated_product::construct(request,cancel),
        "cognition.engineering.source.lexical_equivalence" => source_alias_proof::run(request,cancel),
        "cognition.engineering.project.constrained-scheduler" => constrained_scheduler::construct(request,cancel),
        "cognition.engineering.transfer.compose" => transfer_composition::propose(request,cancel),
        "cognition.engineering.mechanism.symbolic-transducer" => symbolic_transducer_invention::construct(request,cancel),
        "cognition.engineering.mechanism.active-automaton" => active_automaton_invention::construct(request,cancel),
        "cognition.engineering.transfer.authored_reference" => transfer_authored_evidence::derive(request,cancel),
        "cognition.engineering.transfer.repertoire.observe" => transfer_repertoire::observe(request,cancel),
        "cognition.engineering.transfer.repertoire.solve" => transfer_repertoire::solve(request,cancel),
        "cognition.engineering.transfer.repertoire.inspect" => transfer_repertoire::inspect(request,cancel),
        "cognition.engineering.transfer.invent_callable" => transfer_callable::propose(request,cancel),
        "cognition.engineering.transfer.learn_joint" => transfer_joint::learn(request,cancel),
        "cognition.engineering.transfer.learn_joint_source_pairs" => transfer_joint::learn_source_pairs(request,cancel),
        "cognition.engineering.transfer.learn_joint_repository_repairs" => transfer_joint::learn_repository(request,cancel),
        "cognition.engineering.transfer.propose_joint" => transfer_joint::propose(request,cancel),
        "cognition.engineering.transfer.learn_causal" => transfer_causal_learning::learn(request,cancel),
        "cognition.engineering.transfer.learn_causal_repository_repairs" => transfer_causal_learning::learn_repository(request,cancel),
        "cognition.engineering.transfer.learn_causal_source_pairs" => transfer_causal_learning::learn_source_pairs(request,cancel),
        "cognition.engineering.project.relational-report" => relational_report::construct(request,cancel),
        "cognition.engineering.program.application" => program_application::plan(request,cancel),
        "cognition.engineering.program.service" => program_service::plan(request,cancel),
        "cognition.engineering.interface.invent" => interface_invention::invent(request,cancel),
        "cognition.engineering.interface.reachable" => reachable_interface::invent(request,cancel),
        "cognition.engineering.visual.compose" => visual_document::compose(request,cancel),
        "cognition.engineering.incremental.lower-host" => compile_revision_source(request,cancel),
        "cognition.engineering.interface.from-application-source" => reachable_interface_source::acquire(request,cancel),
        "cognition.engineering.recursive.lower-host" => demand_cache_lowering::lower(request,cancel),
        "cognition.engineering.interface.revise" => interface_revision::revise(request,cancel),
        "cognition.engineering.interface.plan" => interface_invention::plan(required(request,"mechanism")?,request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20),cancel),
        "cognition.engineering.repository.maintain" => repository_maintenance::run(request,cancel),
        "cognition.engineering.repository.assemble" => repository_assembly::run(request,cancel),
        "cognition.engineering.product.outline" => product_outline::outline(request,cancel),
        "cognition.engineering.system.design" => system_contract::design(request,cancel),
        "cognition.engineering.system.construct" => system_source::construct(request,cancel),
        "cognition.engineering.product.design" => repository_components::design(request,cancel),
        "cognition.engineering.product.workshop_design" => product_workshop_bridge::propose(request,cancel),
        "cognition.engineering.product.construct" if request["systemDesign"].is_object()=> {
            let mut system=request.clone();system["design"]=request["systemDesign"].clone();
            system_source::construct(&system,cancel)
        },
        "cognition.engineering.product.construct" => repository_components::run(request,cancel),
        "cognition.engineering.python.emit" => python_source::emit(request),
        "cognition.engineering.python.scan" => python_scan::scan(request,cancel),
        "cognition.engineering.hygienize" => hygiene::propose(request),
        "cognition.engineering.construct" | "cognition.engineering.repair" => {
            let state = start_search(request, operation.ends_with("repair"))?;
            resume_search(&state, request.get("grant").unwrap_or(&Value::Null), cancel)
        },
        "cognition.engineering.prioritize_acquired_construction"|"cognition.engineering.prioritize_acquired_collection_construction" => {
            let grammar=required(request,"grammar")?;let fit=required(request,"observations")?;
            let original=if let Some(cursor)=request.get("searchCheckpoint"){cursor.clone()}else{
                start_search(&json!({"grammar":grammar,"observations":fit}),false)?
            };
            search::verify_original_search_scope(&original,grammar,fit)?;
            // Compact fitting vectors are a priority proposal only. The
            // original complete search and every previous trial remain.
            let reserved=resident_bytes(&original)?.saturating_mul(2);
            let mut grant=request.get("grant").cloned().unwrap_or_else(||json!({}));
            let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
            let Some(available)=memory.checked_sub(reserved).filter(|v|*v>0)else{return Ok(json!({
                "state":"suspended","searchCheckpoint":original,"checkpoint":request["checkpoint"],
                "blocker":{"kind":"memory","minimumMemoryBytes":reserved.saturating_add(1)},"completeSearchPreserved":true
            }));};
            grant["memoryBytes"]=json!(available);
            let cursor=request.get("checkpoint").filter(|v|v.is_object());
            let mut seed=if operation.ends_with("collection_construction"){element_fit_search::resume(grammar,fit,cursor,&grant,cancel)?}
                else{primitive_fit_search::resume(grammar,fit,cursor,&grant,cancel)?};
            if seed["state"]=="seed"{let prioritized=search::prioritize_primitive_seed(&original,&seed)?;seed["searchCheckpoint"]=prioritized;}
            else{seed["searchCheckpoint"]=original;}
            if let Some(b)=seed.get_mut("blocker"){include_parent_memory(b,reserved);}
            seed["completeSearchPreserved"]=json!(true);seed["independentQualification"]=json!(false);seed["publicationAuthorized"]=json!(false);Ok(seed)
        },
        "cognition.engineering.resume" => resume_search(required(request, "checkpoint")?, request.get("grant").unwrap_or(&Value::Null), cancel),
        "cognition.engineering.refine" => search::refine(request),
        "cognition.engineering.evaluate" => {
            let state = start_evaluation(request)?;
            resume_evaluation(&state, request.get("grant").unwrap_or(&Value::Null), cancel)
        },
        "cognition.engineering.evaluate.resume" => resume_evaluation(required(request, "checkpoint")?, request.get("grant").unwrap_or(&Value::Null), cancel),
        "cognition.engineering.discriminate" => evaluation::discriminate(request, cancel),
        _ => Err("E_OPERATION: unknown engineering cognition operation".into())
    }
}

#[cfg(test)]
mod tests;

pub(crate) use control_perception_core::resource::{digest,resident_bytes,encode};
