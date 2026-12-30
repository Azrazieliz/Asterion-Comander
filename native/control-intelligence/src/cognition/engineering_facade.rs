//! Single production native engineering implementation, compiled separately
//! to keep code generation within the build-host resource envelope.
pub use control_engineering_core::cognition::engineering::*;

pub(crate) fn initialize_native_shared_services(){
 use control_engineering_core::shared_services::{install,NativeSharedServices};
 use std::sync::Once;
 static INIT:Once=Once::new();
 INIT.call_once(||{
 control_cognitive_execution_core::shared_services::install_services(control_cognitive_execution_core::shared_services::NativeCognitiveServices{
  document_reading:super::workspace::document_open_reading_in_language,
  foreign_document_query:super::workspace::original_foreign_document_query,
  semantic_dispatch:super::semantic::execute_cancelable,
  conditional_query:|k,q,t,cp,g,x,c|super::workspace::query::execute(k,q,t,cp,g,super::workspace::query::Projection::SourceConditional,x,c),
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
