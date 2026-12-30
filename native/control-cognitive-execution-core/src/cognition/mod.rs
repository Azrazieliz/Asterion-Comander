//! Compile exact preexisting canonical production modules once.
pub use control_engineering_core::cognition::{engineering,continuation,protocol_learning};
pub mod semantic;
mod workspace {
 pub use crate::wire_extent::{serialized_extent,json_wire_extent};
 pub(crate) use crate::shared_services::{document_open_reading_in_language,document_open_reading,original_foreign_document_query};
 pub fn source_synthesis_work(q:&serde_json::Value,c:&std::sync::atomic::AtomicBool)->Result<serde_json::Value,String>{(crate::shared_services::get()?.source_synthesis_work)(q,c)}
 pub mod ordinary_goal_outcome{
  use serde_json::Value;use std::{collections::{BTreeMap,BTreeSet},sync::atomic::AtomicBool};use crate::shared_services::get;
  pub fn transported_role_names(v:&Value)->Option<(BTreeMap<String,String>,String)>{(get().expect("owning runtime source lifecycle service not initialized").transported_role_names)(v)}
  pub fn scoped_priority(m:&Value,r:&Value,i:&Value,s:&BTreeSet<String>)->Value{(get().expect("owning runtime source lifecycle service not initialized").scoped_priority)(m,r,i,s)}
  pub fn reopen(r:&Value,s:&Value,g:&Value,c:&AtomicBool)->Result<Option<Value>,String>{(get()?.reopen_ordinary_goal)(r,s,g,c)}
  pub fn canonicalize_work_source_scopes(q:&mut Value)->Result<(),String>{(get()?.canonicalize_work_source_scopes)(q)}
  pub fn curricula(q:&Value,g:&Value)->Vec<Value>{(get().expect("owning runtime source lifecycle service not initialized").curricula)(q,g)}
  pub fn reviewed_curriculum(q:&Value)->Result<Value,String>{(get()?.reviewed_curriculum)(q)}
 }

 pub mod query {
  use super::super::semantic::{ReasonState,Atom};use serde_json::Value;use std::sync::atomic::AtomicBool;
  pub enum Projection{SourceConditional}
  pub fn execute(k:&ReasonState,q:&[Atom],time:Option<i64>,cp:Option<&Value>,grant:&Value,_projection:Projection,excluded:Option<&Value>,c:&AtomicBool)->Result<Value,String>{crate::shared_services::conditional_query(k,q,time,cp,grant,excluded,c)}
 }
}
#[path="../../../control-intelligence/src/cognition/language.rs"] pub mod language;
#[path="../../../control-intelligence/src/cognition/planning.rs"] pub mod planning;
#[path="../../../control-intelligence/src/cognition/binary_compatibility.rs"] pub mod binary_compatibility;
#[path="../../../control-intelligence/src/cognition/binary_objective.rs"] pub mod binary_objective;
#[path="../../../control-intelligence/src/cognition/binary_wasm.rs"] pub mod binary_wasm;
#[path="../../../control-intelligence/src/cognition/binary_reconstruction.rs"] pub mod binary_reconstruction;
#[path="../../../control-intelligence/src/cognition/binary_flow.rs"] pub mod binary_flow;
#[path="../../../control-intelligence/src/cognition/upgrade_failure_revision.rs"] pub mod upgrade_failure_revision;
#[path="../../../control-intelligence/src/cognition/source_operator_corpus.rs"] pub mod source_operator_corpus;
#[path="../../../control-intelligence/src/cognition/contract_source.rs"] pub mod contract_source;
#[path="../../../control-intelligence/src/cognition/contract_schema.rs"] pub mod contract_schema;
#[path="../../../control-intelligence/src/cognition/source_native_goal_role_relevance.rs"] pub mod source_native_goal_role_relevance;
#[path="../../../control-intelligence/src/cognition/cross_project_learning.rs"] pub mod cross_project_learning;
#[path="../../../control-intelligence/src/cognition/cross_project_method.rs"] pub mod cross_project_method;
#[path="../../../control-intelligence/src/cognition/discovery_strategy.rs"] pub mod discovery_strategy;
#[path="../../../control-intelligence/src/cognition/experience_acquisition.rs"] pub mod experience_acquisition;
#[path="../../../control-intelligence/src/cognition/experience_kernel.rs"] pub mod experience_kernel;
#[path="../../../control-intelligence/src/cognition/goal_competence_acquisition.rs"] pub mod goal_competence_acquisition;
#[path="../../../control-intelligence/src/cognition/goal_composite_skill.rs"] pub mod goal_composite_skill;
#[path="../../../control-intelligence/src/cognition/goal_learning_cycle.rs"] pub mod goal_learning_cycle;
#[path="../../../control-intelligence/src/cognition/goal_source_discovery.rs"] pub mod goal_source_discovery;
#[path="../../../control-intelligence/src/cognition/goal_workflow_adapter.rs"] pub mod goal_workflow_adapter;
#[path="../../../control-intelligence/src/cognition/goal_workflow_discovery.rs"] pub mod goal_workflow_discovery;
#[path="../../../control-intelligence/src/cognition/hybrid_workflow.rs"] pub mod hybrid_workflow;
#[path="../../../control-intelligence/src/cognition/integration.rs"] pub mod integration;
#[path="../../../control-intelligence/src/cognition/intrinsic_grammar.rs"] pub mod intrinsic_grammar;
#[path="../../../control-intelligence/src/cognition/knowledge_improvement.rs"] pub mod knowledge_improvement;
#[path="../../../control-intelligence/src/cognition/knowledge_revision.rs"] pub mod knowledge_revision;
#[path="../../../control-intelligence/src/cognition/native_skill.rs"] pub mod native_skill;
#[path="../../../control-intelligence/src/cognition/native_workflow_reconfiguration.rs"] pub mod native_workflow_reconfiguration;
#[path="../../../control-intelligence/src/cognition/next_discovery_supervisor.rs"] pub mod next_discovery_supervisor;
#[path="../../../control-intelligence/src/cognition/objective_audit.rs"] pub mod objective_audit;
#[path="../../../control-intelligence/src/cognition/partner_tool_intelligence.rs"] pub mod partner_tool_intelligence;
#[path="../../../control-intelligence/src/cognition/research_evidence_graph.rs"] pub mod research_evidence_graph;
#[path="../../../control-intelligence/src/cognition/research_explanatory_agenda.rs"] pub mod research_explanatory_agenda;
#[path="../../../control-intelligence/src/cognition/research_investigation.rs"] pub mod research_investigation;
#[path="../../../control-intelligence/src/cognition/source_acoustic_workflow_fields.rs"] pub mod source_acoustic_workflow_fields;
#[path="../../../control-intelligence/src/cognition/source_discovery.rs"] pub mod source_discovery;
#[path="../../../control-intelligence/src/cognition/state_trace_synthesis.rs"] pub mod state_trace_synthesis;
#[path="../../../control-intelligence/src/cognition/structured_program_synthesis.rs"] pub mod structured_program_synthesis;
#[path="../../../control-intelligence/src/cognition/integration_report.rs"] pub mod integration_report;
#[path="../../../control-intelligence/src/cognition/integration_office.rs"] pub mod integration_office;
