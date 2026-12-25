//! The original source-identity envelope stays in Control. All original AST
//! projection resides in one separately compiled, host-independent crate.
use serde_json::{json,Value};
pub(crate) use control_python_syntax::line_starts;
pub(crate) fn module(source:&str,memory:u64)->Result<Value,String>{control_python_syntax::module(source,memory,super::resident_bytes)}
pub(super) fn definitions(source:&str,memory:u64)->Result<Value,String>{control_python_syntax::definitions(source,memory,super::resident_bytes)}
pub(crate) fn parse(request:&Value)->Result<Value,String> {
    let source=super::required(request,"source")?.as_str().ok_or("E_TYPE: exact Python source")?;
    let syntax=module(source,request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20))?;
    Ok(json!({"state":"parsed","sourceSha256":super::python_source::raw_digest(source),
        "syntax":syntax,"parserAuthority":"native RustPython syntax from exact supplied bytes",
        "ambientCodeExecuted":false,"semanticQualification":false}))
}
