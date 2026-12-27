//! Root host cancellation and authority stay here; native source reasoning
//! and engineering are compiled together once in the owned core.
pub use control_engineering_core::reasoning::source;
use serde_json::Value;
use std::sync::atomic::AtomicBool;
pub fn execute_cancelable(q:&Value,c:&AtomicBool)->Result<Value,String>{
 crate::cognition::engineering::initialize_native_shared_services();
 control_engineering_core::reasoning::execute_cancelable(q,c)
}
pub fn execute(q:&Value)->Result<Value,String>{
 crate::foundation::with_work(q,|c|execute_cancelable(q,c))
}
