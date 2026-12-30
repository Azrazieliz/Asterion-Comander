//! One shared resource and canonical digest implementation for native cognition.
use serde_json::Value;
use serde::Serialize;
mod serialized_resident;
/// Measure a native source/interaction state before child admission,
/// without constructing and discarding an entire second JSON tree.
pub fn serialized_resident_bytes<T:Serialize+?Sized>(value:&T)->Result<u64,String>{serialized_resident::estimate(value)}
pub fn encode<T: Serialize>(value: &T) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|e| e.to_string())
}
pub fn digest(domain: &str, value: &Value) -> Result<String, String> {
    asterion_store::operative::digest(domain, value).map_err(|e| e.to_string())
}

/// A conservative live-JSON estimate, independent of serialized byte length.
/// Transport and state copies require additional room in the trusted host.
pub fn resident_bytes(value: &Value) -> Result<u64, String> {
    fn walk(v: &Value, depth: u64) -> Result<u64, String> {
        if depth > 256 { return Err("E_RESOURCE: engineering JSON stack admission".into()); }
        let mut bytes = 64u64;
        let mut add = |amount: u64| -> Result<(), String> {
            bytes = bytes.checked_add(amount).ok_or("E_RESOURCE: engineering size overflow")?;
            Ok(())
        };
        match v {
            Value::String(s) => add(s.capacity() as u64)?,
            Value::Array(a) => {
                add((a.capacity() as u64).checked_mul(64).ok_or("E_RESOURCE: engineering array extent")?)?;
                for child in a { add(walk(child, depth + 1)?)?; }
            },
            Value::Object(o) => {
                add(1024)?;
                for (key, child) in o { add(256 + key.capacity() as u64)?; add(walk(child, depth + 1)?)?; }
            },
            _ => {}
        }
        Ok(bytes)
    }
    walk(value, 0)
}
