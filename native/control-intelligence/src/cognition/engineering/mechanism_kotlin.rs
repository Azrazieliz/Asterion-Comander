//! Source lowering delegated to the separate native source compiler crate.
//! Existing host semantic admission and public engineering API are retained.
use serde_json::Value;use std::collections::BTreeMap;
use crate::reasoning::source::c_values::NativeSourceHost;
use control_source_compiler::native_lowering::kotlin as native;
pub(super) fn compile(program:&Value,class:&str)->Result<String,String>{native::compile(&NativeSourceHost,program,class)}
pub(super) fn compile_ports(program:&Value,class:&str,ports:&BTreeMap<String,String>)->Result<String,String>{native::compile_ports(&NativeSourceHost,program,class,ports)}
