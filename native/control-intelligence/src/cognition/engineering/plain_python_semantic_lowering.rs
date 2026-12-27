//! Direct ordinary Python source lowering uses the same independent native
//! compiler. Source reimport and actual candidate qualification remain here.
use serde_json::Value;
use std::collections::BTreeMap;
use crate::reasoning::source::c_values::NativeSourceHost;
pub(super) fn lower(p:&Value,ports:&BTreeMap<String,String>,imports:&str,adapters:&str)->Result<String,String>{control_source_compiler::plain_python_lowering::lower(&NativeSourceHost,p,ports,imports,adapters)}
