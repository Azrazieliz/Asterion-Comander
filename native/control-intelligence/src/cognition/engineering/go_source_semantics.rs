//! Original Go syntax and lowering live in the independent native compiler;
//! its host retains exact semantic admission and source identity.
use serde_json::Value;
use std::sync::atomic::AtomicBool;
use crate::reasoning::source::c_values::NativeSourceHost;
pub(super) fn analyze(path:&str,source:&str,revision:&str,c:&AtomicBool)->Result<Value,String>{control_source_compiler::go_semantics::analyze(path,source,revision,c)}
pub(super) fn import(q:&Value,c:&AtomicBool)->Result<Value,String>{control_source_compiler::go_semantics::import(&NativeSourceHost,q,c)}
