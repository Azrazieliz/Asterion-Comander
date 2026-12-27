//! Exact original source parsing and closed typed program lowering. This crate
//! cannot execute a source module, grant authority, modify a repository, or
//! validate an independently compiled candidate. Its host supplies only the
//! existing immutable native semantic analysis and canonical identity rules.
use serde_json::Value;
use sha2::{Digest,Sha256};
pub mod lexer;
pub mod typescript;
pub mod c_values;
pub trait HostSemantics {
    fn digest(&self, domain:&str, value:&Value)->Result<String,String>;
    fn resident_bytes(&self, value:&Value)->Result<u64,String>;
    fn validate_projection(&self, projection:&Value)->Result<(),String>;
    fn pure_closed(&self, program:&Value)->Result<(),String>;
    fn analyze_program(&self, program:&Value)->Result<Value,String>;
}
fn raw_digest(source:&str)->String{format!("{:x}",Sha256::digest(source.as_bytes()))}
fn nonempty(value:&Value,key:&str)->Result<String,String>{
    value.get(key).ok_or_else(|| format!("E_INPUT: engineering {key} required"))?
        .as_str().filter(|v|!v.is_empty()).map(str::to_owned)
        .ok_or_else(||format!("E_TYPE: engineering {key} must be nonempty text"))
}

pub mod observation_constraints;
pub mod competition;
pub mod missing_callable;

pub mod native_lowering;

pub mod value_projection;
pub mod go_semantics;
pub mod typescript_authored_evidence;
pub mod plain_python_lowering;

pub mod rust_semantics;
pub mod rust_primitive_conversion;
