//! Fixed native callbacks supplied once by the owning Control runtime. These
//! are pure existing native operations, not interchangeable models or tools.
use serde_json::Value;
use std::sync::{OnceLock,atomic::AtomicBool};
type R<T>=Result<T,String>;
pub struct NativeSharedServices{
 pub build_revision:fn()->&'static str,
 pub language:fn(&Value,&AtomicBool)->R<Value>,
 pub intrinsic_augment:fn(&Value,&Value)->R<Value>,
 pub goal_abstraction:fn(&Value,&Value,&AtomicBool)->R<(Value,Value)>,
 pub rank_skills:fn(&Value,&Value)->Vec<(String,Value)>,
 pub validate_capsule:fn(&Value)->R<()>,
 pub compatible_shapes:fn(&Value,&Value)->bool,
 pub create_capsule:fn(&Value,&AtomicBool)->R<Value>,
 pub expand_capsule:fn(&Value,&[Value],&Value,u64)->R<Value>,
}
static SERVICES:OnceLock<NativeSharedServices>=OnceLock::new();
/// Initialization is process-local, immutable, and not reachable from a
/// user request. Recursive native calls borrow the same installed services.
pub fn install(services:NativeSharedServices){let _=SERVICES.set(services);}
pub(crate) fn get()->R<&'static NativeSharedServices>{SERVICES.get().ok_or_else(||"E_INVARIANT: Control native engineering shared services not initialized".into())}
