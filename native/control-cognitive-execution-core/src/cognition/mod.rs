//! Compile exact preexisting canonical production modules once.
pub use control_engineering_core::cognition::{engineering,continuation};
pub mod semantic;
mod workspace {
 pub use crate::wire_extent::{serialized_extent,json_wire_extent};
 pub(crate) use crate::shared_services::{document_open_reading_in_language,document_open_reading,original_foreign_document_query};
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
