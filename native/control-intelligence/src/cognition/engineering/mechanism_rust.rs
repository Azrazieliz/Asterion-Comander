//! Source lowering delegated to the separate native source compiler crate.
//! Existing host semantic admission and public engineering API are retained.
use serde_json::Value;use std::collections::BTreeMap;
use crate::reasoning::source::c_values::NativeSourceHost;
use control_source_compiler::native_lowering::rust as native;
pub(super) fn compile(program:&Value)->Result<String,String>{native::compile(&NativeSourceHost,program)}
pub(super) fn compile_partition(program:&Value,ports:&BTreeMap<String,String>,child:bool,root_modules:&[String])->Result<String,String>{native::compile_partition(&NativeSourceHost,program,ports,child,root_modules)}
