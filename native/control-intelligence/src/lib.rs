//! Control-specific mechanisms composed with the immutable shared WP09 runtime.
//! Typed computation is not general language or intelligence qualification.
pub mod foundation;
pub mod reasoning;
pub mod evolution;
pub mod cognition;
use serde_json::{json, Value};
pub fn dispatch(mut request: Value) -> Result<Value, String> {
    if !request.is_object() { return Err("E_TYPE: computation request object required".into()); }
    if request.get("operation").is_none() {
        if let Some(op) = request.get("op").cloned() { request["operation"] = op; }
    }
    let operation = request["operation"].as_str().ok_or("E_TYPE: operation required")?;
    match operation.split('.').next().unwrap_or("") {
        "foundation" => foundation::execute(&request),
        "reasoning" => foundation::with_work(&request,|signal|reasoning::execute_cancelable(&request,signal)),
        "evolution" => foundation::with_work(&request,|signal|evolution::execute_cancel(&request,signal)),
        "cognition" => foundation::with_work(&request,|signal|cognition::execute_cancelable(&request,signal)),
        _ => Err(format!("E_UNSUPPORTED: native operation {operation}")),
    }
}
/// A failure envelope never falls back to another intelligence or a fabricated result.
pub fn invoke_json(input: &str) -> String {
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let value: Value = serde_json::from_str(input).map_err(|e| format!("E_SYNTAX: {e}"))?;
        dispatch(value)
    }));
    let envelope = match outcome {
        Ok(Ok(result)) => json!({"ok":true,"result":result}),
        Ok(Err(error)) => json!({"ok":false,"error":error}),
        Err(_) => json!({"ok":false,"error":"E_INTERNAL: contained native failure"}),
    };
    envelope.to_string()
}
#[no_mangle]
pub extern "system" fn Java_com_asterion_control_NativeControlKernel_invoke(
    mut env: jni::JNIEnv, _class: jni::objects::JClass, request: jni::objects::JString,
) -> jni::sys::jstring {
    let input:String = match env.get_string(&request) {Ok(s) => s.into(),Err(_) => return std::ptr::null_mut()};
    match env.new_string(invoke_json(&input)) {Ok(reply) => reply.into_raw(),Err(_) => std::ptr::null_mut()}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn malformed_and_unknown_calls_fail_explicitly() {
        for value in ["no json", "[]", "{}", "{\"op\":\"unknown\"}"] {
            let result:Value=serde_json::from_str(&invoke_json(value)).unwrap();
            assert_eq!(result["ok"],false);assert!(result.get("result").is_none());
        }
        assert!(dispatch(json!({"op":"foundation.inspect"})).is_ok());
    }
}
