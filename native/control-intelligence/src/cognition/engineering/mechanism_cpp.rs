//! Source lowering delegated to the separate native source compiler crate.
//! Existing host semantic admission and public engineering API are retained.
use serde_json::Value;use std::collections::BTreeMap;
use crate::reasoning::source::c_values::NativeSourceHost;
use control_source_compiler::native_lowering::cpp as native;
pub(super) fn compile(program:&Value)->Result<String,String>{native::compile(&NativeSourceHost,program)}
pub(super) fn partition_runtime()->String{native::partition_runtime()}
pub(super) fn compile_partition(program:&Value,stage:Option<&str>,ports:&BTreeMap<String,String>,partitioned:bool)->Result<String,String>{native::compile_partition(&NativeSourceHost,program,stage,ports,partitioned)}
