#![recursion_limit = "512"]
//! Control-specific mechanisms composed with the immutable shared WP09 runtime.
//! Typed computation is not general language or intelligence qualification.
#[cfg(feature = "full-runtime")]
pub mod foundation;
#[cfg(feature = "full-runtime")]
mod character;
#[cfg(all(feature = "full-runtime",test))]
pub mod reasoning;
#[cfg(all(feature = "full-runtime",not(test)))]
#[path="reasoning_facade.rs"] pub mod reasoning;
#[cfg(all(feature = "full-runtime",test))]
pub mod evolution;
#[cfg(all(feature = "full-runtime",not(test)))]
#[path="evolution_facade.rs"] pub mod evolution;
#[cfg(feature = "full-runtime")]
pub mod cognition;
// Production links the canonical voice implementation as an owned
// compilation unit. Offline acoustic tools and original root unit tests
// retain their previous source route and feature behavior.
#[cfg(all(feature = "full-runtime",not(test)))]
pub use control_voice_core::voice;
#[cfg(any(not(feature = "full-runtime"),test))]
pub mod voice;
#[cfg(feature="full-runtime")]
mod voice_host_bootstrap;
#[cfg(all(target_os = "android", not(feature = "full-runtime")))]
compile_error!("Android Control requires the full native runtime");
use serde_json::{json, Value};
#[cfg(all(feature="full-runtime",not(test)))]
fn exact_voice_partition()->bool{control_voice_core::exact_control_build_identity(
    env!("CONTROL_BUILD_REVISION"),env!("CONTROL_BUILD_TREE"),env!("CONTROL_BUILD_INPUTS_SHA256"))&&control_workspace_core::exact_control_build_identity(env!("CONTROL_BUILD_REVISION"),env!("CONTROL_BUILD_TREE"),env!("CONTROL_BUILD_INPUTS_SHA256"))}
#[cfg(any(not(feature="full-runtime"),test))]
fn exact_voice_partition()->bool{true}
/// Public requests cannot introduce continuation state. A content digest detects
/// changed bytes but does not authenticate a candidate-created proof or result.
#[cfg(feature = "full-runtime")]
pub fn dispatch(request:Value)->Result<Value,String>{dispatch_with_authority(request,false)}
/// Trusted host entry for freshly produced or authenticated retained continuations.
/// The host must not route a caller-supplied checkpoint here merely because the
/// caller put it in a durable task. Authority is outside the request JSON.
#[cfg(feature = "full-runtime")]
pub fn dispatch_host(request:Value)->Result<Value,String>{dispatch_with_authority(request,true)}
#[cfg(feature = "full-runtime")]
fn dispatch_with_authority(mut request: Value, host_continuation:bool) -> Result<Value, String> {
    if !exact_voice_partition(){return Err("E_INTEGRITY: native compiled partition source identity differs from Control".into());}
    #[cfg(not(test))] cognition::engineering::initialize_native_shared_services();
    if !request.is_object() { return Err("E_TYPE: computation request object required".into()); }
    control_language_structure::causal_sequence::retire_idle_local_fit();
    if request.get("operation").is_none() {
        if let Some(op) = request.get("op").cloned() { request["operation"] = op; }
    }
    let operation = request["operation"].as_str().ok_or("E_TYPE: operation required")?;
    if operation.starts_with("cognition.")&&!host_continuation&&["checkpoint","checkpointReference","cacheContinuation","generationCheckpoint","rebaseContext","nativeLearning","discourse","reviewedSources","retainedWorkingSourceLaws","appendReviewedObservation","objectiveCatalog","objectiveAnalysisAuthorized","nativeFitSourceRowsPin","nativeFitTransportCachePin","sourcePacketLease","sourceVisualLease","sourceVisualReference"].iter().any(|key|request.get(*key).is_some()){
        return Err("E_PERMISSION: cognitive continuations require authenticated host storage; request payloads cannot grant that authority".into());
    }
    if request.get("nativeLiveAcousticSource").is_some()&&(!host_continuation||operation!="cognition.interact"){return Err("E_PERMISSION: current authenticated foreground acoustic scope required".into());}
    if matches!(operation,"cognition.voice.live_prefix_understanding"|"cognition.elysium.live_observation_demand")&&!host_continuation{return Err("E_PERMISSION: authenticated live accepted acoustic source required".into());}
    // Native source caches are an optional, host-authenticated acceleration
    // of an already consented ephemeral Elysium source lease. Opening one
    // supplies no observations or sensor/action authority; retiring it drops
    // the immutable retained packet and prevents late worker reinsertion.
    if matches!(operation,"cognition.elysium.open_source_lease"|"cognition.elysium.retire_source_lease"|"cognition.elysium.retire_source_roots"){
        if !host_continuation{return Err("E_PERMISSION: authenticated foreground Elysium source lease required".into());}
        let lease=request["sourcePacketLease"].as_str().ok_or("E_SCOPE: exact source packet lease required")?;
        if operation=="cognition.elysium.retire_source_roots"{
            let rows=request["retiredOriginalSourceRoots"].as_array().ok_or("E_SCOPE: exact retired original source roots required")?;
            let removed=rows.iter().map(|r|r.as_str().map(str::to_owned).ok_or("E_SCOPE: retired original source identity required")).collect::<Result<std::collections::BTreeSet<_>,_>>()?;
            if removed.len()!=rows.len(){return Err("E_SCOPE: duplicate original source retirement".into());}
            let expected=request["actualExpectedSourcePacketGeneration"].as_u64().filter(|n|*n>0).ok_or("E_SCOPE: exact source retirement generation required")?;
            let generation=cognition::workspace::retire_source_packet_roots(lease,expected,&removed).ok_or("E_SCOPE: source-specific retirement requires current exact foreground lease")?;
            return Ok(json!({"schema":"asterion.control.ephemeral-elysium-source-root-retirement/1","sourcePacketLease":lease,"actualSourcePacketGeneration":generation,"actualRetiredOriginalSourceRoots":removed,"foregroundLeaseRemainsActive":true,"externalEffectsAuthorized":false,"newCaptureAuthorized":false}));
        }
        let opened=operation=="cognition.elysium.open_source_lease";
        let changed=if opened{cognition::workspace::open_source_packet_lease(lease)}else{cognition::workspace::retire_source_packet_lease(lease)};
        return Ok(json!({"schema":"asterion.control.ephemeral-elysium-source-cache-lease/1","sourcePacketLease":lease,"actualSourcePacketGeneration":cognition::workspace::source_packet_lease_generation(lease),"opened":opened&&changed,"retired":!opened&&changed,"externalEffectsAuthorized":false,"newCaptureAuthorized":false}));
    }
    if request.get("sourcePacketLease").is_some()&&operation!="cognition.interact"{return Err("E_SCOPE: ephemeral source packet cache applies only to original interactions".into());}
    if (request.get("sourceVisualLease").is_some()||request.get("sourceVisualReference").is_some())&&operation!="cognition.vision.resolve_source_objective"{return Err("E_SCOPE: original frozen raster transport applies only to native source visual objectives".into());}
    // The existing host continuation authorization above is deliberately
    // unchanged. A learning request uniquely owns its potentially large
    // checkpoint; transfer it to native fitting instead of cloning it.
    if operation=="cognition.language.learn"{
        let mut work=json!({});
        if let Some(id)=request.get("requestId"){work["requestId"]=id.clone();}
        return foundation::with_work(&work,|signal|cognition::language::execute_learning_owned(request,signal));
    }
    match operation.split('.').next().unwrap_or("") {
        "voice" => voice::execute(&request, false),
        "foundation" => {if operation=="foundation.cancel"{if let Some(id)=request["requestId"].as_str(){cognition::workspace::retire_host_continuations(id);control_language_structure::causal_sequence::retire_local_fit(id);}}foundation::execute(&request)},
        "reasoning" => foundation::with_work(&request,|signal|reasoning::execute_cancelable(&request,signal)),
        "evolution" => foundation::with_work(&request,|signal|evolution::execute_cancel(&request,signal)),
        "cognition" => foundation::with_work(&request,|signal|cognition::execute_cancelable(&request,signal)),
        _ => Err(format!("E_UNSUPPORTED: native operation {operation}")),
    }
}
/// A separate trusted audio-host boundary. It admits transient PCM work only;
/// it cannot grant a microphone, load a speaker identity, or run cognition.
/// Android permission and active capture checks remain in the host controller.
pub fn invoke_voice_host_json(input: &str) -> String {
    if !exact_voice_partition(){return json!({"ok":false,"error":"E_INTEGRITY: native compiled partition source identity differs from Control"}).to_string();}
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
    if !exact_voice_partition(){return json!({"ok":false,"error":"E_INTEGRITY: native compiled partition source identity differs from Control"}).to_string();}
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
#[cfg(feature = "full-runtime")]
#[no_mangle]
pub extern "system" fn Java_com_asterion_control_NativeControlKernel_invokeVoiceHost(
    mut env: jni::JNIEnv, _class: jni::objects::JClass, request: jni::objects::JString,
) -> jni::sys::jstring {
    let input: String = match env.get_string(&request) { Ok(s) => s.into(), Err(_) => return std::ptr::null_mut() };
    match env.new_string(invoke_voice_host_json(&input)) { Ok(reply) => reply.into_raw(), Err(_) => std::ptr::null_mut() }
}
/// A failure envelope never falls back to another intelligence or a fabricated result.
#[cfg(feature = "full-runtime")]
pub fn invoke_json(input:&str)->String{invoke_with_authority(input,false)}
/// The same failure envelope through the separately authorized host boundary.
#[cfg(feature = "full-runtime")]
pub fn invoke_host_json(input:&str)->String{invoke_with_authority(input,true)}
#[cfg(feature = "full-runtime")]
fn invoke_with_authority(input: &str, host_continuation:bool) -> String {
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let value: Value = serde_json::from_str(input).map_err(|e| format!("E_SYNTAX: {e}"))?;
        if host_continuation{dispatch_host(value)}else{dispatch(value)}
    }));
    let envelope = match outcome {
        Ok(Ok(result)) => {let mut envelope=json!({"ok":true});envelope["result"]=result;envelope},
        Ok(Err(error)) => json!({"ok":false,"error":error}),
        Err(_) => json!({"ok":false,"error":"E_INTERNAL: contained native failure"}),
    };
    envelope.to_string()
}
#[cfg(feature = "full-runtime")]
#[no_mangle]
pub extern "system" fn Java_com_asterion_control_NativeControlKernel_invoke(
    mut env: jni::JNIEnv, _class: jni::objects::JClass, request: jni::objects::JString,
) -> jni::sys::jstring {
    let input:String = match env.get_string(&request) {Ok(s) => s.into(),Err(_) => return std::ptr::null_mut()};
    match env.new_string(invoke_json(&input)) {Ok(reply) => reply.into_raw(),Err(_) => std::ptr::null_mut()}
}
/// Invoked only by the package-private host bridge after encrypted-task or live
/// transient continuation provenance has been established by trusted Java code.
#[cfg(feature = "full-runtime")]
#[no_mangle]
pub extern "system" fn Java_com_asterion_control_NativeControlKernel_invokeAuthenticatedContinuation(
    mut env: jni::JNIEnv, _class: jni::objects::JClass, request: jni::objects::JString,
) -> jni::sys::jstring {
    let input:String = match env.get_string(&request) {Ok(s) => s.into(),Err(_) => return std::ptr::null_mut()};
    match env.new_string(invoke_host_json(&input)) {Ok(reply) => reply.into_raw(),Err(_) => std::ptr::null_mut()}
}

/// Binary owner source transport avoids converting entire APKs to JSON hex on Android.
#[cfg(feature = "full-runtime")]
#[no_mangle]
pub extern "system" fn Java_com_asterion_control_NativeControlKernel_invokeArtifactHost(
 mut env:jni::JNIEnv,_class:jni::objects::JClass,original:jni::objects::JByteArray,original_pin:jni::objects::JString,
 candidate:jni::objects::JByteArray,candidate_pin:jni::objects::JString,objective:jni::objects::JString,request_id:jni::objects::JString,
)->jni::sys::jstring{
 let outcome=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||->Result<Value,String>{
  let get=|env:&mut jni::JNIEnv,v:&jni::objects::JByteArray|->Result<Vec<u8>,String>{
   let n=env.get_array_length(v).map_err(|e|e.to_string())?;
   if n<=0||n>32<<20{return Err("E_RESOURCE: bounded original artifact extent".into());}
   env.convert_byte_array(v).map_err(|e|e.to_string())
  };
  let id:String=env.get_string(&request_id).map_err(|e|e.to_string())?.into();
  let sha:String=env.get_string(&original_pin).map_err(|e|e.to_string())?.into();
  let objective:String=env.get_string(&objective).map_err(|e|e.to_string())?.into();
  let optional=!candidate.is_null();
  let csha=if optional{Some(String::from(env.get_string(&candidate_pin).map_err(|e|e.to_string())?))}else{None};
  let a=get(&mut env,&original)?;
  let b=if optional{Some(get(&mut env,&candidate)?)}else{None};
  foundation::with_work(&json!({"requestId":id}),|signal|
   cognition::binary_compatibility::execute_original(&a,&sha,b.as_deref().zip(csha.as_deref()),&objective,signal))
 }));
 let envelope=match outcome{Ok(Ok(result))=>json!({"ok":true,"result":result}),Ok(Err(e))=>json!({"ok":false,"error":e}),Err(_)=>json!({"ok":false,"error":"E_INTERNAL: contained static analysis failure"})};
 match env.new_string(envelope.to_string()){Ok(reply)=>reply.into_raw(),Err(_)=>std::ptr::null_mut()}
}

#[cfg(all(test, feature = "full-runtime"))]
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

mod control_share_d3c77a5d43c9;

#[cfg(feature="full-runtime")]
mod jmdict_android;
