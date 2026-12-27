//! Same native scoped evolution implementation compiled in the owned core.
use serde_json::Value;
use std::sync::atomic::AtomicBool;
pub fn execute_cancel(q:&Value,c:&AtomicBool)->Result<Value,String>{
 crate::cognition::engineering::initialize_native_shared_services();
 control_engineering_core::evolution::execute_cancel(q,c)
}
pub fn execute(q:&Value)->Result<Value,String>{execute_cancel(q,&AtomicBool::new(false))}
