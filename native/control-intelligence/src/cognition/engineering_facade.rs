//! Single production native engineering implementation, compiled separately
//! to keep code generation within the build-host resource envelope.
pub use control_engineering_core::cognition::engineering::*;

pub(crate) fn initialize_native_shared_services(){
 use control_engineering_core::shared_services::{install,NativeSharedServices};
 use std::sync::Once;
 static INIT:Once=Once::new();
 INIT.call_once(||{
 control_workspace_core::foundation::install_source_evaluation(crate::foundation::evaluate_chat_source).expect("install single canonical workspace foundation service");
 control_cognitive_execution_core::shared_services::install_services(control_cognitive_execution_core::shared_services::NativeCognitiveServices{
  document_reading:super::workspace::document_open_reading_in_language,
  foreign_document_query:super::workspace::original_foreign_document_query,
  semantic_dispatch:super::semantic::execute_cancelable,
  conditional_query:|k,q,t,cp,g,x,c|super::workspace::query::execute(k,q,t,cp,g,super::workspace::query::Projection::SourceConditional,x,c),
  contains_kanji:crate::voice::pronunciation::contains_kanji,
  supports_kana_reading:crate::voice::pronunciation::supports_kana_reading,
  acquire_reading_candidate:crate::voice::pronunciation::acquire_reading_candidate,
  project_reading_candidate:crate::voice::pronunciation::project_reading_candidate,
  validate_reading_candidate:|v|crate::voice::pronunciation::ReadingModel::parse(v).map(|_|()),
  validate_reading_selection:|v,docs|crate::voice::pronunciation::ReadingModel::parse(v)?.validate_selection_documents(docs),
  evaluate_reading_candidate:|v,obs,c|crate::voice::pronunciation::ReadingModel::parse(v)?.evaluate(obs,c),
  source_synthesis_work:super::workspace::source_synthesis_work,
  transported_role_names:super::workspace::ordinary_goal_outcome::transported_role_names,
  scoped_priority:super::workspace::ordinary_goal_outcome::scoped_priority,
  reopen_ordinary_goal:super::workspace::ordinary_goal_outcome::reopen,
  canonicalize_work_source_scopes:super::workspace::ordinary_goal_outcome::canonicalize_work_source_scopes,
  curricula:super::workspace::ordinary_goal_outcome::curricula,
  reviewed_curriculum:super::workspace::ordinary_goal_outcome::reviewed_curriculum,
  source_acoustic_structure_valid:crate::voice::source_acoustic_structure::valid,
 });
 install(NativeSharedServices{
  build_revision:||env!("CONTROL_BUILD_REVISION"),
  language:super::language::execute_cancelable,
  intrinsic_augment:super::intrinsic_grammar::augment,
  goal_abstraction:super::goal_competence_acquisition::augment_shared_program_abstraction,
  rank_skills:super::experience_kernel::rank_skills,
  validate_capsule:super::native_skill::validate_capsule,
  compatible_shapes:super::native_skill::compatible,
  create_capsule:super::native_skill::create,
  expand_capsule:super::native_skill::expand_independently_observed_source_interface,
 });});
}

pub fn execute_cancelable(q:&serde_json::Value,c:&std::sync::atomic::AtomicBool)->Result<serde_json::Value,String>{
 initialize_native_shared_services();
 control_engineering_core::cognition::engineering::execute_cancelable(q,c)
}
