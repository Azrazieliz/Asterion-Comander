//! Source-only native program lowering. No runtime execution, external
//! effect, source mutation or qualification is performed in this crate.
//! The existing host independently admits the exact closed native program.
use serde_json::Value;
fn required<'a>(value:&'a Value,key:&str)->Result<&'a Value,String>{value.get(key).ok_or_else(||format!("E_INPUT: engineering {key} required"))}
pub mod c;
pub mod cpp;
pub mod go;
pub mod java;
pub mod kotlin;
pub mod javascript;
pub mod rust;
