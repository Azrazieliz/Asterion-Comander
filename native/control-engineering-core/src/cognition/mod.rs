//! Compilation boundary preserving original owned module paths.
#[path="../../../control-intelligence/src/cognition/engineering.rs"]
pub mod engineering;
#[path="../../../control-intelligence/src/cognition/continuation.rs"]
pub mod continuation;
#[path="../../../control-intelligence/src/cognition/science.rs"]
pub mod science;
#[path="../../../control-intelligence/src/cognition/feature_learning.rs"]
pub mod feature_learning;
#[path="../../../control-intelligence/src/cognition/protocol_learning.rs"]
pub mod protocol_learning;
#[path="../../../control-intelligence/src/cognition/native_observation_criterion.rs"]
mod native_observation_criterion;
pub mod induction {pub use super::native_observation_criterion::{observed_matches,tolerances};}
pub(crate) mod semantic;
pub(crate) mod language{
 pub fn execute_cancelable(q:&serde_json::Value,c:&std::sync::atomic::AtomicBool)->Result<serde_json::Value,String>{(crate::shared_services::get()?.language)(q,c)}
}
pub(crate) mod intrinsic_grammar{
 pub fn augment(grammar:&serde_json::Value,mapping:&serde_json::Value)->Result<serde_json::Value,String>{(crate::shared_services::get()?.intrinsic_augment)(grammar,mapping)}
}
pub(crate) mod goal_competence_acquisition{
 pub fn augment_shared_program_abstraction(grammar:&serde_json::Value,corpus:&serde_json::Value,c:&std::sync::atomic::AtomicBool)->Result<(serde_json::Value,serde_json::Value),String>{(crate::shared_services::get()?.goal_abstraction)(grammar,corpus,c)}
}
pub(crate) mod experience_kernel{
 pub fn rank_skills(skills:&serde_json::Value,mapping:&serde_json::Value)->Vec<(String,serde_json::Value)>{crate::shared_services::get().map(|s|(s.rank_skills)(skills,mapping)).unwrap_or_default()}
}
pub(crate) mod native_skill{
 use serde_json::Value;use std::sync::atomic::AtomicBool;
 pub fn validate_capsule(cap:&Value)->Result<(),String>{(crate::shared_services::get()?.validate_capsule)(cap)}
 // Keep the exact owned native type algebra across the engineering compilation boundary.
 pub fn compatible(source:&Value,target:&Value)->bool{crate::shared_services::get().map(|services|(services.compatible_shapes)(source,target)).unwrap_or(false)}
 pub fn create(q:&Value,c:&AtomicBool)->Result<Value,String>{(crate::shared_services::get()?.create_capsule)(q,c)}
 pub fn expand_independently_observed_source_interface(cap:&Value,held:&[Value],source:&Value,memory:u64)->Result<Value,String>{(crate::shared_services::get()?.expand_capsule)(cap,held,source,memory)}
}
