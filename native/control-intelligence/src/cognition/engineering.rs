//! Evidence-driven construction of ordinary WP09 programs.
//!
//! This is a Control-specific acquisition/search mechanism, not a second file
//! language. Its learned productions contain the existing `asterion.program/1`
//! AST. Construction cannot execute host effects or promote its own results.
//! Fit observations, independent experiments, and successor authority remain
//! distinct. A finite fit is explicitly not a claim of general competence.
#[path="engineering/analysis.rs"]
mod analysis;
#[path="engineering/grammar.rs"]
mod grammar;
#[path="engineering/search.rs"]
mod search;
#[path="engineering/evaluation.rs"]
mod evaluation;
#[path="engineering/python_source.rs"]
mod python_source;
#[path="engineering/rust_source.rs"]
mod rust_source;
#[path="engineering/rust_source_frontier.rs"]
mod rust_source_frontier;
#[path="engineering/rust_repository.rs"]
mod rust_repository;
#[path="engineering/typescript_repository.rs"]
mod typescript_repository;
#[path="engineering/rust_linker.rs"]
mod rust_linker;
#[path="engineering/python_syntax.rs"]
pub mod python_syntax;
#[path="engineering/python_frontend.rs"]
mod python_frontend;
#[path="engineering/repository.rs"]
mod repository;
#[path="engineering/repository_revision.rs"]
mod repository_revision;
#[path="engineering/repository_workflow.rs"]
mod repository_workflow;
#[path="engineering/repository_execution.rs"]
mod repository_execution;
#[path="engineering/repository_contracts.rs"]
mod repository_contracts;
#[path="engineering/repository_probes.rs"]
mod repository_probes;
#[path="engineering/repository_input_structure.rs"]
mod repository_input_structure;
#[path="engineering/repository_probe_objective.rs"]
mod repository_probe_objective;
#[path="engineering/repository_authored_evidence.rs"]
mod repository_authored_evidence;
#[path="engineering/repository_rust_authored_evidence.rs"]
mod repository_rust_authored_evidence;
#[path="engineering/repository_typescript_authored_evidence.rs"]
mod repository_typescript_authored_evidence;
#[path="engineering/repository_authored_repair.rs"]
mod repository_authored_repair;
#[path="engineering/repository_objective_repair.rs"]
mod repository_objective_repair;
#[path="engineering/repository_repair_competition.rs"]
mod repository_repair_competition;
#[path="engineering/repository_semantic_search.rs"]
mod repository_semantic_search;
#[path="engineering/repository_system_invention.rs"]
mod repository_system_invention;
#[path="engineering/effect_protocol_invention.rs"]
mod effect_protocol_invention;
#[path="engineering/self_upgrade_observation.rs"]
mod self_upgrade_observation;
#[path="engineering/self_source_upgrade.rs"]
mod self_source_upgrade;
#[path="engineering/self_evolution_bundle.rs"]
mod self_evolution_bundle;
#[path="engineering/source_failure_evolution.rs"]
mod source_failure_evolution;
#[path="engineering/source_port_inventory.rs"]
mod source_port_inventory;
pub use source_port_inventory::acquisition_operators;
#[path="engineering/android_inferred_system.rs"]
mod android_inferred_system;
#[path="engineering/source_effect_architecture.rs"]
mod source_effect_architecture;
#[path="engineering/multi_resource_source_architecture.rs"]
mod multi_resource_source_architecture;
#[path="engineering/project_debugging.rs"]
mod project_debugging;
#[path="engineering/sequence_algorithm_invention.rs"]
mod sequence_algorithm_invention;
#[path="engineering/relational_inductive_invention.rs"]
mod relational_inductive_invention;
#[path="engineering/inferred_algorithm_component.rs"]
mod inferred_algorithm_component;
#[path="engineering/inferred_state_workflow.rs"]
mod inferred_state_workflow;
#[path="engineering/repository_algorithm_extension.rs"]
mod repository_algorithm_extension;
#[path="engineering/natural_source_project.rs"]
mod natural_source_project;
#[path="engineering/ordinary_language_ir.rs"]
mod ordinary_language_ir;
#[path="engineering/ordinary_variant_ir.rs"]
mod ordinary_variant_ir;
#[path="engineering/typed_program_source_lifting.rs"]
mod typed_program_source_lifting;
#[path="engineering/foreign_source_project_revision.rs"]
mod foreign_source_project_revision;
#[path="engineering/source_effect_history.rs"]
mod source_effect_history;
#[path="engineering/whole_project_goal.rs"]
mod whole_project_goal;
#[path="engineering/repository_architecture_repair.rs"]
mod repository_architecture_repair;
#[path="engineering/plain_goal_lifecycle_source.rs"]
mod plain_goal_lifecycle_source;
#[path="engineering/plain_goal_dataflow_source.rs"]
pub mod plain_goal_dataflow_source;
#[path="engineering/natural_requirement_frames.rs"]
mod natural_requirement_frames;
#[path="engineering/plain_goal_state_architecture.rs"]
pub mod plain_goal_state_architecture;
#[path="engineering/plain_state_android_source.rs"]
mod plain_state_android_source;
#[path="engineering/plain_dataflow_android_source.rs"]
mod plain_dataflow_android_source;
#[path="engineering/plain_source_task_project.rs"]
mod plain_source_task_project;
#[path="engineering/original_source_architecture_dag.rs"]
mod original_source_architecture_dag;
#[path="engineering/original_constraint_project.rs"]
mod original_constraint_project;
#[path="engineering/finite_domain_program_synthesis.rs"]
mod finite_domain_program_synthesis;
#[path="engineering/recursive_continuation_compiler.rs"]
mod recursive_continuation_compiler;
#[path="engineering/original_relational_rule_project.rs"]
mod original_relational_rule_project;
#[path="engineering/compiler_diagnostic_adapter.rs"]
mod compiler_diagnostic_adapter;
#[path="engineering/compiler_source_repair.rs"]
mod compiler_source_repair;
#[path="engineering/compiler_repair_continuation.rs"]
mod compiler_repair_continuation;
#[path="engineering/repository_missing_callable.rs"]
mod repository_missing_callable;
#[path="engineering/repository_autodiscovery.rs"]
mod repository_autodiscovery;
#[path="engineering/repository_investigation.rs"]
mod repository_investigation;
#[path="engineering/repository_api_scenarios.rs"]
mod repository_api_scenarios;
#[path="engineering/repository_behavioral_compiler.rs"]
mod repository_behavioral_compiler;
#[path="engineering/repository_exception_scope.rs"]
mod repository_exception_scope;
#[path="engineering/source_role_learning.rs"]
mod source_role_learning;
#[path="engineering/mechanism_invention.rs"]
mod mechanism_invention;
#[path="engineering/lifecycle_invention.rs"]
mod lifecycle_invention;
#[path="engineering/graph_recurrence_invention.rs"]
mod graph_recurrence_invention;
#[path="engineering/index_invention.rs"]
mod index_invention;
#[path="engineering/replica_invention.rs"]
mod replica_invention;
#[path="engineering/graph_formula.rs"]
mod graph_formula;
#[path="engineering/lifecycle_interface.rs"]
mod lifecycle_interface;
#[path="engineering/resource_pipeline_sources.rs"]
mod resource_pipeline_sources;
#[path="engineering/mechanism_linker.rs"]
mod mechanism_linker;
#[path="engineering/mechanism_graph.rs"]
mod mechanism_graph;
#[path="engineering/behavioral_agenda.rs"]
mod behavioral_agenda;
#[path="engineering/conditional_project.rs"]
mod conditional_project;
#[path="engineering/mechanism_owned_predicate.rs"]
mod mechanism_owned_predicate;
#[path="engineering/mechanism_semantic_expression.rs"]
mod mechanism_semantic_expression;
#[path="engineering/mechanism_java.rs"]
mod mechanism_java;
#[path="engineering/mechanism_go.rs"]
mod mechanism_go;
#[path="engineering/mechanism_cpp.rs"]
mod mechanism_cpp;
#[path="engineering/mechanism_c.rs"]
mod mechanism_c;
#[path="engineering/mechanism_kotlin.rs"]
mod mechanism_kotlin;
#[path="engineering/mechanism_rust.rs"]
mod mechanism_rust;
#[path="engineering/source_backends.rs"]
mod source_backends;
#[path="engineering/mechanism_javascript.rs"]
mod mechanism_javascript;
#[path="engineering/interface_invention.rs"]
mod interface_invention;
#[path="engineering/reachable_interface.rs"]
mod reachable_interface;
#[path="engineering/reachable_interface_source.rs"]
mod reachable_interface_source;
#[path="engineering/visual_output/visual_document.rs"] pub mod visual_document;
#[path="engineering/interface_construction_continuation.rs"]
mod interface_construction_continuation;
pub fn quote_revision_source(p:&Value,cancel:&std::sync::atomic::AtomicBool)->Result<Value,String>{mechanism_javascript::quote_revision_program(p,cancel)}
pub fn compile_revision_source(q:&Value,cancel:&std::sync::atomic::AtomicBool)->Result<Value,String>{mechanism_javascript::lower_revision_program(q,cancel)}

pub fn advance_source_interface(request:&Value,journal:&Value,grant:&Value,cancel:&std::sync::atomic::AtomicBool)->Result<Value,String>{
 interface_construction_continuation::advance(request,journal,grant,cancel)
}
#[path="engineering/demand_cache_lowering.rs"]
mod demand_cache_lowering;
#[path="engineering/program_application.rs"]
mod program_application;
#[path="engineering/program_service.rs"]
mod program_service;
#[path="engineering/project_dataflow.rs"]
mod project_dataflow;
#[path="engineering/event_project.rs"]
mod event_project;
#[path="engineering/transfer_learning.rs"]
mod transfer_learning;
#[path="engineering/transfer_portfolio.rs"]
mod transfer_portfolio;
#[path="engineering/transfer_repository.rs"]
mod transfer_repository;
#[path="engineering/transfer_reference.rs"]
mod transfer_reference;
#[path="engineering/transfer_repair_learning.rs"]
mod transfer_repair_learning;
#[path="engineering/event_workspace.rs"]
mod event_workspace;
#[path="engineering/network_application.rs"]
mod network_application;
#[path="engineering/constrained_scheduler.rs"]
mod constrained_scheduler;
#[path="engineering/integrated_product.rs"]
mod integrated_product;
#[path="engineering/product_decomposition.rs"]
mod product_decomposition;
#[path="engineering/semantic_port_projection.rs"]
mod semantic_port_projection;
#[path="engineering/product_workspace.rs"]
mod product_workspace;
#[path="engineering/active_automaton_invention.rs"]
mod active_automaton_invention;
#[path="engineering/symbolic_transducer_invention.rs"]
mod symbolic_transducer_invention;
#[path="engineering/declarative_transition_invention.rs"]
mod declarative_transition_invention;
#[path="engineering/protocol_goal_planner.rs"]
mod protocol_goal_planner;
#[path="engineering/transfer_behavior_regions.rs"]
mod transfer_behavior_regions;
#[path="engineering/self_source_diagnosis.rs"]
mod self_source_diagnosis;
#[path="engineering/self_source_abstraction.rs"]
mod self_source_abstraction;
#[path="engineering/abstraction_beta.rs"]
mod abstraction_beta;
#[path="engineering/self_source_module.rs"]
mod self_source_module;
#[path="engineering/self_source_root_abstraction.rs"]
mod self_source_root_abstraction;
#[path="engineering/source_symbolic_partition.rs"]
mod source_symbolic_partition;
#[path="engineering/source_architecture_competence.rs"]
mod source_architecture_competence;
#[path="engineering/rust_primitive_conversion.rs"]
mod rust_primitive_conversion;
#[path="engineering/self_abstraction_qualification.rs"]
mod self_abstraction_qualification;
#[path="engineering/source_successor.rs"]
mod source_successor;
#[path="engineering/source_project_surface.rs"]
mod source_project_surface;
#[path="engineering/source_project_component.rs"]
mod source_project_component;
#[path="engineering/latent_associative_invention.rs"]
mod latent_associative_invention;
#[path="engineering/source_portable_component.rs"]
mod source_portable_component;
#[path="engineering/rust_structural_source.rs"]
mod rust_structural_source;
#[path="engineering/transfer_value_regions.rs"]
mod transfer_value_regions;
#[path="engineering/relational_fixed_point_invention.rs"]
mod relational_fixed_point_invention;
#[path="engineering/declarative_interval_optimizer.rs"]
mod declarative_interval_optimizer;
#[path="engineering/incremental_product.rs"]
mod incremental_product;
#[path="engineering/transfer_authored_evidence.rs"]
mod transfer_authored_evidence;
#[path="engineering/transfer_repertoire.rs"]
mod transfer_repertoire;
#[path="engineering/transfer_callable.rs"]
mod transfer_callable;
#[path="engineering/output_visual_plan.rs"]
mod output_visual_plan;
#[path="engineering/transfer_joint.rs"]
mod transfer_joint;
#[path="engineering/source_alias_proof.rs"]
mod source_alias_proof;
#[path="engineering/transfer_composition.rs"]
mod transfer_composition;
#[path="engineering/transfer_causal_learning.rs"]
mod transfer_causal_learning;
#[path="engineering/relational_report.rs"]
mod relational_report;
#[path="engineering/interface_revision.rs"]
mod interface_revision;
#[path="engineering/repository_maintenance.rs"]
mod repository_maintenance;
#[path="engineering/repository_assembly.rs"]
mod repository_assembly;
#[path="engineering/repository_components.rs"]
mod repository_components;
#[path="engineering/product_workshop_bridge.rs"]
mod product_workshop_bridge;
#[path="engineering/product_outline.rs"]
mod product_outline;
#[path="engineering/system_contract.rs"]
mod system_contract;
#[path="engineering/system_source.rs"]
mod system_source;
#[path="engineering/system_workflows.rs"]
mod system_workflows;
#[path="engineering/system_inference.rs"]
mod system_inference;
#[path="engineering/primitive_fit_search.rs"]
mod primitive_fit_search;
#[path="engineering/element_fit_search.rs"]
mod element_fit_search;
#[path="engineering/repository_learning.rs"]
pub mod repository_learning;
#[path="engineering/repository_grounding.rs"]
pub mod repository_grounding;
#[path="engineering/python_backend.rs"]
mod python_backend;
#[path="engineering/python_scan.rs"]
mod python_scan;
#[path="engineering/hygiene.rs"]
mod hygiene;
#[path="engineering/edit.rs"]
mod edit;
#[path="engineering/source_projection.rs"]
pub mod source_projection;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeMap, sync::atomic::AtomicBool};

pub use analysis::analyze_program;
pub use grammar::{acquire_grammar, Grammar, Production};
pub use search::{start_search, resume_search};
pub use evaluation::{start_evaluation, resume_evaluation};



pub fn required<'a>(value: &'a Value, key: &str) -> Result<&'a Value, String> {
    value.get(key).ok_or_else(|| format!("E_INPUT: engineering {key} required"))
}
pub fn nonempty(value: &Value, key: &str) -> Result<String, String> {
    required(value, key)?.as_str().filter(|v| !v.is_empty()).map(str::to_owned)
        .ok_or_else(|| format!("E_TYPE: engineering {key} must be nonempty text"))
}
pub fn program(body: Value, functions: &BTreeMap<String, Value>) -> Value {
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
pub fn source_target(language:&str)->Option<&'static str>{source_backends::canonical(language)}
pub fn source_targets()->&'static [&'static str]{source_backends::TARGETS}
pub fn probe_network_application(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{network_application::probe(original,root,projects)}
pub fn probe_event_workspace(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{event_workspace::probe(original,root,projects)}
pub fn probe_event_project(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{event_project::probe(original,root,projects)}
pub fn probe_project_dataflow(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{project_dataflow::probe(original,root,projects)}
pub fn probe_conditional_project(original:&str,root:&str,projects:&Value,grammar:&Value)->Result<Option<Value>,String>{conditional_project::probe(original,root,projects,grammar)}
pub fn probe_protocol_goal_planning(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{protocol_goal_planner::probe(original,root,projects)}
pub fn probe_multi_skill_planning(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{declarative_transition_invention::probe_multi_skill_planning(original,root,projects)}
pub fn probe_learned_state_planning(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{declarative_transition_invention::probe_learned_state_planning(original,root,projects)}
pub fn probe_whole_project_intent(original:&str,root:&str,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 whole_project_goal::probe_ordinary_intent(original,root,memory,cancel)
}
/// Reuse an exact source graph already acquired by the common ordinary
/// conversation. These entry points are not exposed as request operations;
/// ordinary reviewed Work still uses its existing source admission path.
pub fn probe_whole_project_intent_from_owned_contract(original:&str,root:&str,memory:u64,owned:Option<&Value>,cancel:&AtomicBool)->Result<Option<Value>,String>{whole_project_goal::probe_ordinary_intent_with_contract(original,root,memory,owned,cancel)}
pub fn solve_isolated_whole_project_preview(q:&Value,owned:Option<&Value>,cancel:&AtomicBool)->Result<Value,String>{
 if q["snapshot"].is_object()||q["reviewedSourceRepositories"].as_array().is_none_or(|v|!v.is_empty())||q["reviewedEffectProtocolContract"].is_object()||q["reviewedServiceContractDocument"].is_object()||q["reviewedServiceContractDocuments"].is_array(){return Err("E_SCOPE: ordinary isolated source preview cannot consume reviewed project or effect sources".into());}
 whole_project_goal::run_with_owned_contract(q,owned,cancel)
}
pub fn probe_original_construction(original:&str,root:&str,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 probe_original_construction_excluding(original,root,memory,cancel,&std::collections::BTreeSet::new())
}
/// A recognized incomplete contract must never preempt a complete
/// alternative for the same original goal. Previously the first matching
/// specialist terminated acquisition even if other native mechanisms could
/// derive the complete source contract.
pub fn probe_original_construction_excluding(original:&str,root:&str,memory:u64,cancel:&AtomicBool,excluded:&std::collections::BTreeSet<String>)->Result<Option<Value>,String>{
 let mut incomplete=None;let mut recognized=std::collections::BTreeSet::<&str>::new();
 macro_rules! candidate{($operation:literal,$contract:expr)=>{
  if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: native source construction discovery".into());}
  if !excluded.contains($operation)&&!recognized.contains($operation){if let Some(contract)=$contract?{
   recognized.insert($operation);let complete=contract["complete"]==true;
   let row=json!({"operation":$operation,"contract":contract,"publicationAuthorized":false,"externalEffectsAuthorized":false});
   if complete{return Ok(Some(row));}if incomplete.is_none(){incomplete=Some(row);}
  }}
 }}
 candidate!("cognition.engineering.project.minimum-cost-planning",declarative_transition_invention::probe_planning(original,root));
 candidate!("cognition.engineering.project.relational-fixed-point",relational_fixed_point_invention::probe(original,root));
 candidate!("cognition.engineering.project.declarative-transition",declarative_transition_invention::probe(original,root));
 candidate!("cognition.engineering.project.integrated-product",integrated_product::probe(original,root,memory,cancel));
 candidate!("cognition.engineering.project.constrained-scheduler",constrained_scheduler::probe(original,root));
 candidate!("cognition.engineering.project.relational-report",relational_report::probe(original,root));
 candidate!("cognition.engineering.mechanism.compose",mechanism_graph::probe(original,root));
 candidate!("cognition.engineering.mechanism.invent",replica_invention::conversational_contract(original,root));
 candidate!("cognition.engineering.mechanism.invent",index_invention::conversational_contract(original,root));
 candidate!("cognition.engineering.mechanism.invent",graph_recurrence_invention::conversational_contract(original,root));
 candidate!("cognition.engineering.mechanism.invent",lifecycle_invention::conversational_contract(original,root));
 candidate!("cognition.engineering.mechanism.invent",mechanism_invention::conversational_contract(original,root,memory,cancel));
 Ok(incomplete)
}
pub fn include_parent_memory(blocker:&mut Value,reserved:u64){
    for field in ["minimumMemoryBytes","requestedMemoryBytes"]{
        if let Some(needed)=blocker[field].as_u64(){blocker[field]=json!(needed.saturating_add(reserved));}
    }
}
pub fn memory_need(blocker:&Value)->Option<u64>{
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
pub fn generated_program(value:&Value,observation:&Observation)->Result<Value,String>{
    let mut result=if value["schema"]=="asterion.program/1"{value.clone()}else{program(value.clone(),&BTreeMap::new())};
    if let Some(scope)=&observation.execution_scope{
        let body=result["body"].take();result["body"]=json!({"op":"let","bindings":scope.iter().map(|(name,value)|
            json!({"name":name,"value":{"op":"const","value":value}})).collect::<Vec<_>>(),"body":body});
    }Ok(result)
}

pub fn observations(value: &Value, fit_only: bool) -> Result<Vec<Observation>, String> {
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
pub fn validate_owned_execution(program:&Value)->Result<(),String>{analysis::pure_closed(program)}
/// Internal native graph lift uses the same observed source contract guard
/// as repository construction; it does not add a runtime/tool authority.
pub fn guard_original_native_stage_call(stage:&Value,entry:&str,input:Value)->Result<Value,String>{
    repository_system_invention::guarded_original_native_stage(stage,entry,input)
}
/// Link an actual acquired pure source computation into a new owned
/// lexical mechanism without interpreting old examples as defaults.
pub fn link_pure_mechanism(program:&Value,namespace:&str)->Result<(std::collections::BTreeMap<String,Value>,String),String>{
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
        "cognition.engineering.repository.objective_repair" if repository_semantic_search::documented::eligible(request) => repository_autodiscovery::run_with_documentary(request,cancel),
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
        "cognition.engineering.visual.verify_preview" => visual_document::verify_preview(request,cancel),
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
#[path="engineering/tests.rs"]
mod tests;

pub use control_perception_core::resource::{digest,resident_bytes,serialized_resident_bytes,encode};
