//! Original C/C++ exact typed source through the independent owned source
//! compiler. Semantic validation continues to use Control's native runtime.
use serde_json::Value;
use std::sync::atomic::AtomicBool;
use crate::cognition::engineering;
pub(crate) struct NativeSourceHost;
impl control_source_compiler::HostSemantics for NativeSourceHost {
    fn digest(&self,domain:&str,v:&Value)->Result<String,String>{engineering::digest(domain,v)}
    fn resident_bytes(&self,v:&Value)->Result<u64,String>{engineering::resident_bytes(v)}
    fn validate_projection(&self,p:&Value)->Result<(),String>{engineering::source_projection::validate(p)}
    fn pure_closed(&self,p:&Value)->Result<(),String>{engineering::validate_owned_execution(p)}
    fn analyze_program(&self,p:&Value)->Result<Value,String>{engineering::analyze_program(p,None)}
}
pub(crate) fn declarations(path:&str,source:&str,language:&str,c:&AtomicBool)->Result<Value,String>{
    control_source_compiler::c_values::declarations(path,source,language,c)
}
pub(crate) fn import(q:&Value,c:&AtomicBool)->Result<Value,String>{
    control_source_compiler::c_values::import(&NativeSourceHost,q,c)
}
