//! Source lowering delegated to the separate native source compiler crate.
//! Existing host semantic admission and public engineering API are retained.
use serde_json::Value;use std::collections::BTreeMap;
use crate::reasoning::source::c_values::NativeSourceHost;
use control_source_compiler::native_lowering::javascript as native;
use native::Emitter;
pub(super) fn compile(program:&Value)->Result<String,String>{native::compile(&NativeSourceHost,program)}
pub(super) fn compile_exact_i64_script(program:&Value)->Result<String,String>{native::compile_exact_i64_script(&NativeSourceHost,program)}
pub(super) fn compile_typescript(program:&Value)->Result<String,String>{native::compile_typescript(&NativeSourceHost,program)}
pub(super) fn compile_ports(program:&Value,typed:bool,ports:&BTreeMap<String,String>)->Result<String,String>{native::compile_ports(&NativeSourceHost,program,typed,ports)}
fn revision_emitter(program:&Value)->Result<Emitter,String>{native::revision_emitter(&NativeSourceHost,program)}
#[path="revision_views_lowering.rs"]mod revision_views_lowering;
pub(super) fn lower_revision_program(q:&serde_json::Value,cancel:&std::sync::atomic::AtomicBool)->Result<serde_json::Value,String>{revision_views_lowering::lower(q,cancel)}

pub(super) fn quote_revision_program(p:&serde_json::Value,cancel:&std::sync::atomic::AtomicBool)->Result<serde_json::Value,String>{revision_views_lowering::quote(p,cancel)}
