//! Separate signed-release host bootstrap, not a public voice operation.
//! The policy and exact package manifest digest come from the independently
//! authorized native build, never from candidates, settings, or chat requests.
use crate::voice::{scorer,temporal_admission::{self,Acceptance,Registry,RevocationSnapshot,TrustPolicy},temporal_artifact};
use jni::objects::{JByteArray,JClass,JObject,JObjectArray,JString};
use serde::Deserialize;
use serde_json::{json,Value};
use std::sync::Mutex;

const MANIFEST_LIMIT:usize=1024*1024;
const MAX_MODELS:usize=16;
const SCHEMA:&str="asterion.control.release-voice-host/1";
static BOOTSTRAP:Mutex<()>=Mutex::new(());
#[derive(Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
struct ModelRow{acceptance:Acceptance,acceptance_signature:String}
#[derive(Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
struct Manifest{schema:String,revocation_snapshot:RevocationSnapshot,revocation_signature:String,
    models:Vec<ModelRow>,selected_acceptance_ids:Vec<String>,primary_acceptance_id:String}
fn hex<const N:usize>(s:&str)->Result<[u8;N],String>{
    let bytes=s.as_bytes();if bytes.len()!=N*2||!bytes.iter().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(b)){return Err("E_ACCEPTANCE_HOST: exact release pin required".into());}
    let mut out=[0u8;N];for(i,chunk)in bytes.chunks_exact(2).enumerate(){let digit=|c:u8|if c.is_ascii_digit(){c-b'0'}else{c-b'a'+10};out[i]=(digit(chunk[0])<<4)|digit(chunk[1]);}Ok(out)
}
fn compiled_policy()->Result<(&'static str,TrustPolicy),String>{
    let absent=||"E_ACCEPTANCE_HOST: independently pinned release voice authority absent".to_owned();
    let pin=option_env!("ASTERION_CONTROL_VOICE_MANIFEST_SHA256").ok_or_else(absent)?;
    hex::<32>(pin)?;
    let evaluator=hex::<32>(option_env!("ASTERION_CONTROL_VOICE_EVALUATOR_KEY").ok_or_else(absent)?)?;
    let revocations=hex::<32>(option_env!("ASTERION_CONTROL_VOICE_REVOCATION_KEY").ok_or_else(absent)?)?;
    let policy=option_env!("ASTERION_CONTROL_VOICE_POLICY_SHA256").ok_or_else(absent)?;
    let scope=option_env!("ASTERION_CONTROL_VOICE_POLICY_SCOPE").ok_or_else(absent)?;
    Ok((pin,TrustPolicy::new(evaluator,revocations,policy.into(),scope.into())?))
}
fn provision(raw:&[u8],models:&[Vec<u8>],private_dir:&std::path::Path)->Result<Value,String>{
    let _guard=BOOTSTRAP.lock().map_err(|_|"E_ACCEPTANCE_HOST: release bootstrap unavailable")?;
    if !crate::exact_voice_partition(){return Err("E_INTEGRITY: voice partition source identity differs from Control".into());}
    if env!("CONTROL_BUILD_DIRTY")!="false"||env!("CONTROL_BUILD_EXPLICIT_PIN")!="true"{return Err("E_ACCEPTANCE_BUILD: exact clean release source identity required".into());}
    let(pin,policy)=compiled_policy()?;
    if raw.is_empty()||raw.len()>MANIFEST_LIMIT||scorer::sha256(raw)!=pin{return Err("E_ACCEPTANCE_HOST: authorized release voice package manifest changed".into());}
    let manifest:Manifest=serde_json::from_slice(raw).map_err(|_|"E_ACCEPTANCE_HOST: invalid release manifest")?;
    if manifest.schema!=SCHEMA||manifest.models.is_empty()||manifest.models.len()>MAX_MODELS||manifest.models.len()!=models.len()||manifest.selected_acceptance_ids.is_empty()||
        manifest.selected_acceptance_ids.len()>MAX_MODELS||!manifest.selected_acceptance_ids.contains(&manifest.primary_acceptance_id){
        return Err("E_ACCEPTANCE_HOST: invalid exact release language selection".into());
    }
    let mut unique=std::collections::BTreeSet::new();
    if manifest.selected_acceptance_ids.iter().any(|id|hex::<32>(id).is_err()||!unique.insert(id.clone())){
        return Err("E_ACCEPTANCE_HOST: invalid or repeated selected acceptance".into());
    }
    if temporal_admission::host_registry_initialized(){return Err("E_ACCEPTANCE_HOST: release registry already installed".into());}
    let signature=temporal_admission::decode_signature(&manifest.revocation_signature)?;
    let mut registry=Registry::new_persistent(policy,manifest.revocation_snapshot,signature,private_dir)?;
    let mut installed=std::collections::BTreeSet::new();
    for(row,bytes)in manifest.models.into_iter().zip(models){
        if bytes.is_empty(){return Err("E_ACCEPTANCE_LIMIT: release acoustic artifact size invalid".into());}
        if bytes.len()>temporal_artifact::model_file_limit(){return Err("E_RESOURCE: release acoustic artifact exceeds current memory admission".into());}
        let signature=temporal_admission::decode_signature(&row.acceptance_signature)?;
        let id=registry.install(bytes,row.acceptance,signature)?;
        if !installed.insert(id){return Err("E_ACCEPTANCE_HOST: repeated release acceptance".into());}
    }
    if !unique.is_subset(&installed){return Err("E_ACCEPTANCE_HOST: selected acceptance not installed".into());}
    // This is the exact independently pinned release's explicit language
    // selection, not promotion of a fitted candidate or microphone consent.
    registry.select_language_set(&manifest.selected_acceptance_ids,&manifest.primary_acceptance_id)?;
    let bindings=registry.selected_language_bindings()?;
    temporal_admission::initialize_host_registry(registry)?;
    Ok(json!({"schema":"asterion.control.release-voice-bootstrap-receipt/1",
        "state":"exact-release-registry-installed","actualReleaseManifestSha256":pin,
        "actualSelectedLanguageBindings":bindings,"microphoneAuthorized":false,
        "productionActivationGranted":false,"actualDeviceAudioQualified":false}))
}
#[no_mangle]
pub extern "system" fn Java_com_asterion_control_NativeControlKernel_voiceHostModelFileLimit(
    _env:jni::JNIEnv,_class:JClass,available:jni::sys::jlong,
)->jni::sys::jlong{
    if available<0{return 0;}
    crate::voice::resource_admission::observe_platform_memory(available as u64);
    temporal_artifact::model_file_limit().min(i64::MAX as usize) as jni::sys::jlong
}
#[no_mangle]
pub extern "system" fn Java_com_asterion_control_NativeControlKernel_voiceHostManifestPin(
    env:jni::JNIEnv,_class:JClass,
)->jni::sys::jstring{
    // Empty when a development or unprovisioned release has no independent
    // authority. No supplied code or asset can turn it into a trusted pin.
    let pin=compiled_policy().map(|(pin,_)|pin).unwrap_or("");
    env.new_string(pin).map(|s|s.into_raw()).unwrap_or(std::ptr::null_mut())
}
#[no_mangle]
pub extern "system" fn Java_com_asterion_control_NativeControlKernel_provisionVoiceHost(
    mut env:jni::JNIEnv,_class:JClass,manifest:JByteArray,models:JObjectArray,context:JObject,
)->jni::sys::jstring{
    let outcome=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||->Result<Value,String>{
        // This is package-internal JNI, not reachable from voice requests.
        // Check the independently built policy before touching asset bytes.
        let(pin,_)=compiled_policy()?;
        let n=env.get_array_length(&manifest).map_err(|_|"E_ACCEPTANCE_HOST: invalid manifest bytes")? as usize;
        let count=env.get_array_length(&models).map_err(|_|"E_ACCEPTANCE_HOST: invalid model array")? as usize;
        if n==0||n>MANIFEST_LIMIT||count==0||count>MAX_MODELS{return Err("E_ACCEPTANCE_LIMIT: release voice package extent".into());}
        let raw=env.convert_byte_array(&manifest).map_err(|_|"E_ACCEPTANCE_HOST: manifest access failed")?;
        if scorer::sha256(&raw)!=pin{return Err("E_ACCEPTANCE_HOST: authorized release voice package manifest changed".into());}
        let mut total=n;
        for i in 0..count{
            let row=JByteArray::from(env.get_object_array_element(&models,i as i32).map_err(|_|"E_ACCEPTANCE_HOST: invalid release acoustic artifact")?);
            let len=env.get_array_length(&row).map_err(|_|"E_ACCEPTANCE_HOST: invalid release acoustic artifact")? as usize;
            if len==0{return Err("E_ACCEPTANCE_LIMIT: release acoustic artifact extent invalid".into());}
            if len>temporal_artifact::model_file_limit(){return Err("E_RESOURCE: release acoustic artifact extent exceeds current memory admission".into());}
            total=total.checked_add(len).ok_or("E_RESOURCE: aggregate release model extent")?;
            env.delete_local_ref(row).map_err(|_|"E_ACCEPTANCE_HOST: release acoustic artifact reference failed")?;
        }
        crate::voice::resource_admission::require(total.checked_mul(4).ok_or("E_RESOURCE: release voice working set extent")?,"aggregate original release artifacts and decoded parameters")?;
        let mut bytes=Vec::with_capacity(count);
        for i in 0..count{
            let row=JByteArray::from(env.get_object_array_element(&models,i as i32).map_err(|_|"E_ACCEPTANCE_HOST: invalid release acoustic artifact")?);
            let len=env.get_array_length(&row).map_err(|_|"E_ACCEPTANCE_HOST: invalid release acoustic artifact")? as usize;
            if len==0{return Err("E_ACCEPTANCE_LIMIT: release acoustic artifact extent invalid".into());}
            if len>temporal_artifact::model_file_limit(){return Err("E_RESOURCE: release acoustic artifact extent exceeds current memory admission".into());}
            bytes.push(env.convert_byte_array(&row).map_err(|_|"E_ACCEPTANCE_HOST: release acoustic artifact access failed")?);
            env.delete_local_ref(row).map_err(|_|"E_ACCEPTANCE_HOST: release acoustic artifact reference failed")?;
        }
        // The only state location comes from the actual application Context,
        // never the manifest, a candidate, or an arbitrary request file path.
        let directory=env.call_method(&context,"getNoBackupFilesDir","()Ljava/io/File;",&[])
            .and_then(|v|v.l()).map_err(|_|"E_ACCEPTANCE_HOST: private state directory required")?;
        let path=JString::from(env.call_method(&directory,"getCanonicalPath","()Ljava/lang/String;",&[])
            .and_then(|v|v.l()).map_err(|_|"E_ACCEPTANCE_HOST: private state directory required")?);
        let directory:String=env.get_string(&path).map_err(|_|"E_ACCEPTANCE_HOST: private state directory required")?.into();
        provision(&raw,&bytes,std::path::Path::new(&directory))
    }));
    let reply=match outcome{Ok(Ok(result))=>json!({"ok":true,"result":result}),
        Ok(Err(error))=>json!({"ok":false,"error":error}),
        Err(_)=>json!({"ok":false,"error":"E_INTERNAL: contained release voice host failure"})}.to_string();
    env.new_string(reply).map(|s|s.into_raw()).unwrap_or(std::ptr::null_mut())
}
