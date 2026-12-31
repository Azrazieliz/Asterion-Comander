//! Compiler partition of the single Control native cognitive workspace.
//! The exact existing Interaction, discourse, original evidence and common
//! executive compile once here. The authenticated root retains host authority.
#![recursion_limit = "512"]
pub mod cognition;
pub use control_voice_core::voice;
pub use control_engineering_core::reasoning;

pub mod foundation {
    use serde_json::Value;
    use std::sync::{OnceLock,atomic::AtomicBool};
    type OriginalSourceEvaluation = fn(&Value, &AtomicBool, u64, u64) -> Result<Value,String>;
    static HOST_EVALUATION: OnceLock<OriginalSourceEvaluation> = OnceLock::new();
    pub fn install_source_evaluation(service: OriginalSourceEvaluation) -> Result<(),String> {
        HOST_EVALUATION.set(service).map_err(|_|"E_SCOPE: workspace foundation service already installed".into())
    }
    pub fn evaluate_chat_source(q:&Value,c:&AtomicBool,steps:u64,memory:u64)->Result<Value,String>{
        HOST_EVALUATION.get().ok_or("E_SCOPE: authenticated Control foundation source evaluation unavailable")?(q,c,steps,memory)
    }
}
/// A compiled workspace cannot be mixed with a different canonical Control
/// revision, including a changed learned model implementation or source tree.
pub fn exact_control_build_identity(revision:&str,tree:&str,inputs:&str)->bool {
    revision==env!("CONTROL_BUILD_REVISION")&&tree==env!("CONTROL_BUILD_TREE")&&inputs==env!("CONTROL_BUILD_INPUTS_SHA256")
}
