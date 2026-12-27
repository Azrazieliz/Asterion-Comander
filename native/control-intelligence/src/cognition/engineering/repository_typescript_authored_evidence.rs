//! Original TypeScript authored assertions are statically extracted by
//! the source compiler with the existing host canonical source identities.
use serde_json::Value;
use std::sync::atomic::AtomicBool;
use crate::reasoning::source::c_values::NativeSourceHost;
pub(super) fn discover(snapshot:&Value,entry:&Value,binding:&Value,memory:u64,c:&AtomicBool)->Result<(Vec<Value>,Value),String>{control_source_compiler::typescript_authored_evidence::discover(&NativeSourceHost,snapshot,entry,binding,memory,c)}
