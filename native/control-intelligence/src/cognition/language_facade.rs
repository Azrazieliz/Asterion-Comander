//! Same native language machinery across a compiler partition. Every
//! ordinary caller initializes the authenticated native shared services.
pub use control_cognitive_execution_core::cognition::language::*;
use serde_json::Value;use std::sync::atomic::AtomicBool;
macro_rules! route{($name:ident($($arg:ident:$ty:ty),*)->$ret:ty)=>{pub fn $name($($arg:$ty),*)->Result<$ret,String>{super::engineering::initialize_native_shared_services();control_cognitive_execution_core::cognition::language::$name($($arg),*)}}}
route!(execute_cancelable(request:&Value,cancel:&AtomicBool)->Value);
route!(execute_learning_owned(request:Value,cancel:&AtomicBool)->Value);
route!(acquire(request:&Value,cancel:&AtomicBool)->Value);
route!(parse(request:&Value,cancel:&AtomicBool)->Value);
route!(realize(request:&Value,cancel:&AtomicBool)->Value);
route!(translate(request:&Value,cancel:&AtomicBool)->Value);
route!(bootstrap_model(cancel:&AtomicBool)->Value);
route!(acquire_reviewed_document(q:&Value,retained:&[Value],cancel:&AtomicBool)->Value);
route!(focused_original_document_excerpts(source:&str,question:&str,memory:u64,cancel:&AtomicBool)->Option<Value>);
