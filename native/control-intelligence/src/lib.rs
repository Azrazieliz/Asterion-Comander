//! Control-specific mechanisms composed with the immutable shared WP09 runtime.
//! Typed computation is not general language or intelligence qualification.
pub mod foundation;
mod character;
pub mod reasoning;
pub mod evolution;
pub mod cognition;
pub mod voice;
pub mod perception;
pub mod compatibility;
use serde_json::{json, Value};
/// Public requests cannot introduce continuation state. A content digest detects
/// changed bytes but does not authenticate a candidate-created proof or result.
pub fn dispatch(request:Value)->Result<Value,String>{dispatch_with_authority(request,false)}
/// Trusted host entry for freshly produced or authenticated retained continuations.
/// The host must not route a caller-supplied checkpoint here merely because the
/// caller put it in a durable task. Authority is outside the request JSON.
pub fn dispatch_host(request:Value)->Result<Value,String>{dispatch_with_authority(request,true)}
fn dispatch_with_authority(mut request: Value, host_continuation:bool) -> Result<Value, String> {
    if !request.is_object() { return Err("E_TYPE: computation request object required".into()); }
    if request.get("operation").is_none() {
        if let Some(op) = request.get("op").cloned() { request["operation"] = op; }
    }
    let operation = request["operation"].as_str().ok_or("E_TYPE: operation required")?;
    if (operation.starts_with("cognition.")||operation=="reasoning.analyze_binary")&&!host_continuation&&["checkpoint","generationCheckpoint","rebaseContext"].iter().any(|key|request.get(*key).is_some()){
        return Err("E_PERMISSION: cognitive continuations require authenticated host storage; request payloads cannot grant that authority".into());
    }
    match operation.split('.').next().unwrap_or("") {
        "voice" => voice::execute(&request, false),
        "perception" if operation == "perception.inspect" => Ok(json!({
            "schema":"asterion.control.native-perception/1", "nativePixelGeometry":true,
            "nativeOcr":false, "generalVisualUnderstanding":false, "capturesSensors":false,
            "nativeRuledDocumentStructure":true,
            "nativeTiledMultiscaleFeatures":true,"acquiredVisualSymbolOperations":true,
            "supportedDocumentQueries":["table_summary","cell","cell_at"],
            "retainsRawFrames":false, "targetDeviceTested":false,
            "hostBoundary":"dedicated fresh transient raster; authorization outside request JSON",
            "scope":"contrast-supported regions, spatial relationships, derived layout changes and bounded ruled-table cell topology"
        })),
        "perception" => Err("E_PERMISSION: transient pixels require the dedicated perception host boundary".into()),
        "artifact" if operation == "artifact.inspect" => Ok(compatibility::inspect()),
        "artifact" => Err("E_PERMISSION: borrowed artifact bytes require the dedicated artifact host boundary".into()),
        "foundation" => foundation::execute(&request),
        "reasoning" => foundation::with_work(&request,|signal|reasoning::execute_cancelable(&request,signal)),
        "evolution" => foundation::with_work(&request,|signal|evolution::execute_cancel(&request,signal)),
        "cognition" => foundation::with_work(&request,|signal|cognition::execute_cancelable(&request,signal)),
        _ => Err(format!("E_UNSUPPORTED: native operation {operation}")),
    }
}
/// Transient pixels from the existing permission-aware capture host only. This
/// entry neither grants capture nor accepts durable cognitive continuations.
/// The host must recheck the same capture generation and freshness before using
/// a result; a digest or a JSON permission flag is never an authorization.
pub fn invoke_perception_host_json(input: &str) -> String {
    if input.len() > 1_048_576 {
        return json!({"ok":false,"error":"E_RESOURCE: native perception request exceeds 1 MiB"}).to_string();
    }
    let outcome = std::panic::catch_unwind(|| {
        let value: Value = serde_json::from_str(input).map_err(|e| format!("E_SYNTAX: {e}"))?;
        perception::invoke_host(&value)
    });
    match outcome {
        Ok(Ok(result)) => json!({"ok":true,"result":result}),
        Ok(Err(error)) => json!({"ok":false,"error":error}),
        Err(_) => json!({"ok":false,"error":"E_INTERNAL: contained native perception failure"}),
    }.to_string()
}
#[no_mangle]
pub extern "system" fn Java_com_asterion_control_NativeControlKernel_invokePerceptionHost(
    mut env: jni::JNIEnv, _class: jni::objects::JClass, request: jni::objects::JString,
) -> jni::sys::jstring {
    let input: String = match env.get_string(&request) { Ok(s) => s.into(), Err(_) => return std::ptr::null_mut() };
    match env.new_string(invoke_perception_host_json(&input)) { Ok(reply) => reply.into_raw(), Err(_) => std::ptr::null_mut() }
}
/// A separate trusted audio-host boundary. It admits transient PCM work only;
/// it cannot grant a microphone, load a speaker identity, or run cognition.
/// Android permission and active capture checks remain in the host controller.
pub fn invoke_voice_host_json(input: &str) -> String {
    // Bound the bytes before parsing, not only the resulting PCM/text arrays.
    // 1 MiB covers the largest admitted signed-PCM16 chunk plus metadata.
    if input.len() > 1_048_576 {
        return json!({"ok":false,"error":"E_RESOURCE: native voice request exceeds 1 MiB"}).to_string();
    }
    let outcome = std::panic::catch_unwind(|| {
        let value: Value = serde_json::from_str(input).map_err(|e| format!("E_SYNTAX: {e}"))?;
        voice::execute(&value, true)
    });
    match outcome {
        Ok(Ok(result)) => json!({"ok":true,"result":result}),
        Ok(Err(error)) => json!({"ok":false,"error":error}),
        Err(_) => json!({"ok":false,"error":"E_INTERNAL: contained native voice failure"}),
    }.to_string()
}
/// Bounded offline fitting only. It cannot open a voice session, capture or play
/// audio. The live audio boundary retains its smaller original request limit.
pub fn invoke_acoustic_fit_host_json(input:&str)->String{
    if input.len()>4_194_304{return json!({"ok":false,"error":"E_RESOURCE: native acoustic fit request exceeds 4 MiB"}).to_string();}
    let outcome=std::panic::catch_unwind(||{
        let value:Value=serde_json::from_str(input).map_err(|e|format!("E_SYNTAX: {e}"))?;
        if !matches!(value["operation"].as_str(),Some("voice.sequence.fit"|"voice.sequence.profile")){
            return Err("E_PERMISSION: acoustic fit host accepts sequence fitting/profile only".into());
        }
        voice::execute(&value,true)
    });
    match outcome{Ok(Ok(result))=>json!({"ok":true,"result":result}),Ok(Err(error))=>json!({"ok":false,"error":error}),
        Err(_)=>json!({"ok":false,"error":"E_INTERNAL: contained native acoustic fitting failure"})}.to_string()
}
#[no_mangle]
pub extern "system" fn Java_com_asterion_control_NativeControlKernel_invokeVoiceHost(
    mut env: jni::JNIEnv, _class: jni::objects::JClass, request: jni::objects::JString,
) -> jni::sys::jstring {
    let input: String = match env.get_string(&request) { Ok(s) => s.into(), Err(_) => return std::ptr::null_mut() };
    match env.new_string(invoke_voice_host_json(&input)) { Ok(reply) => reply.into_raw(), Err(_) => std::ptr::null_mut() }
}
/// A failure envelope never falls back to another intelligence or a fabricated result.
pub fn invoke_json(input:&str)->String{invoke_with_authority(input,false)}
/// The same failure envelope through the separately authorized host boundary.
pub fn invoke_host_json(input:&str)->String{invoke_with_authority(input,true)}
fn invoke_with_authority(input: &str, host_continuation:bool) -> String {
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let value: Value = serde_json::from_str(input).map_err(|e| format!("E_SYNTAX: {e}"))?;
        if host_continuation{dispatch_host(value)}else{dispatch(value)}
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
/// Invoked only by the package-private host bridge after encrypted-task or live
/// transient continuation provenance has been established by trusted Java code.
#[no_mangle]
pub extern "system" fn Java_com_asterion_control_NativeControlKernel_invokeAuthenticatedContinuation(
    mut env: jni::JNIEnv, _class: jni::objects::JClass, request: jni::objects::JString,
) -> jni::sys::jstring {
    let input:String = match env.get_string(&request) {Ok(s) => s.into(),Err(_) => return std::ptr::null_mut()};
    match env.new_string(invoke_host_json(&input)) {Ok(reply) => reply.into_raw(),Err(_) => std::ptr::null_mut()}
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
