//! Actual WP09 computation and immutable package access. Host grants and paths
//! are supplied by Control's trusted application layer, never by file code.
use asterion_store::{self as ast, operative::{Budget, Limits}};
use serde_json::{json, Value};
use std::{collections::BTreeMap, path::Path, sync::{Arc, Mutex, OnceLock, atomic::{AtomicBool, Ordering}}};
pub const WP09_REVISION: &str = "0fdb60ae13975f1c1f4b2d9d5e711a82123082fe";
pub const WP09_TREE: &str = "90f6bac78deae1861d5e96d285b9cf596e1a073e";
struct Signal { stop:Arc<AtomicBool>, active:bool }
type Signals = Mutex<BTreeMap<String, Signal>>;
static SIGNALS:OnceLock<Signals> = OnceLock::new();
fn signals()->&'static Signals { SIGNALS.get_or_init(Default::default) }
fn admit_signal(active:&BTreeMap<String,Signal>,id:&str)->Result<(),String>{
    // Control allocation grant, not a duration or reasoning ceiling. Prepared
    // signals release explicitly; active signals release on return or unwind.
    let bytes=active.keys().try_fold(0usize,|sum,key|sum.checked_add(key.len()+256)).ok_or("E_RESOURCE: native request controls")?;
    if bytes.checked_add(id.len()+256).is_none_or(|n|n>4<<20){return Err("E_RESOURCE: native request control memory grant".into());}
    Ok(())
}
struct WorkSignal { id:Option<String>, stop:Arc<AtomicBool> }
impl WorkSignal {
    fn new(q:&Value)->Result<Self,String> {
        let id=q.get("requestId").map(|v|v.as_str().filter(|s|!s.is_empty()).map(str::to_owned).ok_or("E_TYPE: nonempty requestId")).transpose()?;
        let mut stop=Arc::new(AtomicBool::new(false));
        if let Some(id)=&id {
            let mut active=signals().lock().map_err(|_|"E_INTERNAL: cancellation registry")?;
            if let Some(signal)=active.get_mut(id){
                if signal.active{return Err("E_CONFLICT: request already executing".into());}
                signal.active=true;stop=signal.stop.clone();
            }else{
                admit_signal(&active,id)?;active.insert(id.clone(),Signal{stop:stop.clone(),active:true});
            }
        }
        let signal=Self{id,stop};
        if signal.stop.load(Ordering::Acquire){return Err("E_CANCELLED: native request cancelled before execution".into());}
        Ok(signal)
    }
}
impl Drop for WorkSignal {
    fn drop(&mut self) { if let Some(id)=&self.id { if let Ok(mut active)=signals().lock(){active.remove(id);} } }
}
pub fn with_work<T>(q:&Value,run:impl FnOnce(&AtomicBool)->Result<T,String>)->Result<T,String>{
    let work=WorkSignal::new(q)?;run(&work.stop)
}
fn fail(e:impl std::fmt::Display)->String {e.to_string()}
fn field<'a>(q:&'a Value,k:&str)->Result<&'a str,String>{q[k].as_str().ok_or_else(||format!("E_TYPE: {k}"))}
fn host_limits(q:&Value)->Result<Limits,String>{
    q.get("limits").map(|v|serde_json::from_value(v.clone()).map_err(fail)).unwrap_or_else(||Ok(Limits::default()))
}
pub fn inspect()->Value {
    let mut usage=[0u64;3];let status=unsafe{ast::host::ast_process_memory_usage(usage.as_mut_ptr(),usage.len())};
    json!({"schema":"asterion.control.kernel/1", "nativeAbi":ast::host::ast_abi_version(),
        "controlSourceRevision":env!("CONTROL_BUILD_REVISION"), "sourceDirtyAtBuild":env!("CONTROL_BUILD_DIRTY"),
        "controlSourceTree":env!("CONTROL_BUILD_TREE"),"controlSharedTree":env!("CONTROL_BUILD_SHARED_TREE"),
        "explicitSourceIdentityPin":env!("CONTROL_BUILD_EXPLICIT_PIN")=="true",
        "controlNativeInputs":{"schema":"asterion.control.native-inputs/2",
            "sha256":env!("CONTROL_BUILD_INPUTS_SHA256"),"files":env!("CONTROL_BUILD_INPUTS_COUNT").parse::<u64>().unwrap_or(0),
            "scope":"Control and native language source, embedded runtime templates, owned learned assets, build manifests, integration receipt and owner/design documents; shared machinery additionally pinned by tree"},
        "wp09Revision":WP09_REVISION,"wp09Tree":WP09_TREE,
        "integration":serde_json::from_str::<Value>(include_str!("../wp09-integration.json")).unwrap_or(Value::Null),
        "host":{"os":std::env::consts::OS,"architecture":std::env::consts::ARCH},
        "foundationCapabilities":["strict-portable-programs","typed-source-compiler","contract-checked-execution",
          "immutable-neutral-package-inspection","exact-package-revision-open","native-library-composition","native-cancellation","host-resource-receipts"],
        "processMemory":if status==0{json!({"configured":true,"maximumBytes":usage[0],"admittedBytes":usage[1],"peakAdmittedBytes":usage[2]})}
            else{json!({"configured":false,"status":status})},
        "acceleration":{"sharedMachineryIncluded":true,"actualDeviceQualified":false,
          "diagnostic":"Availability and numerical qualification must be established by real WP09 workload receipts."},
        "generalIntelligenceQualified":false,"languageAcquired":false,"voiceAcquired":false})
}
pub fn execute(q:&Value)->Result<Value,String> {
    match field(q,"operation")? {
        "foundation.inspect"=>Ok(inspect()),"foundation.program.execute"=>run_program(q),"foundation.evaluate"=>evaluate_source(q),
        "foundation.prepare"=>{
            let id=field(q,"requestId")?;if id.is_empty(){return Err("E_TYPE: nonempty requestId".into());}
            let mut active=signals().lock().map_err(|_|"E_INTERNAL: cancellation registry")?;
            if active.contains_key(id){return Err("E_CONFLICT: native request already prepared or active".into());}
            admit_signal(&active,id)?;active.insert(id.into(),Signal{stop:Arc::new(AtomicBool::new(false)),active:false});
            Ok(json!({"requestId":id,"prepared":true}))
        },
        "foundation.release"=>{
            let id=field(q,"requestId")?;let mut active=signals().lock().map_err(|_|"E_INTERNAL: cancellation registry")?;
            if active.get(id).is_some_and(|s|s.active){return Err("E_CONFLICT: executing request owns its cancellation signal".into());}
            Ok(json!({"requestId":id,"released":active.remove(id).is_some()}))
        },
        "foundation.cancel"=>{
            let id=field(q,"requestId")?;let active=signals().lock().map_err(|_|"E_INTERNAL: cancellation registry")?;
            let found=active.get(id);if let Some(signal)=found{signal.stop.store(true,Ordering::Release);}
            Ok(json!({"requestId":id,"signalled":found.is_some()}))
        },
        "foundation.package.inspect"=>inspect_package(q),
        // Host-only operations. Pure programs cannot choose paths or edit grants.
        "foundation.package.open"=>{
            let path=field(q,"path")?;let options=q.get("options").cloned().unwrap_or_else(||json!({"inspectUntrusted":true}));
            let id=ast::host::open(path,&options).map_err(fail)?;
            Ok(json!({"handle":id,"opened":true,"computeGranted":options["compute"]==true,"editGranted":options["edit"]==true}))
        },
        "foundation.package.request"=>{let id=q["handle"].as_u64().ok_or("E_TYPE: package handle")?;ast::host::request(id,&q["request"]).map_err(fail)},
        "foundation.package.close"|"foundation.package.cancel"=>{
            let id=q["handle"].as_u64().ok_or("E_TYPE: package handle")?;
            if q["operation"]=="foundation.package.close"{ast::host::close(id);}else{ast::host::cancel(id);}
            Ok(json!({"handle":id,"signalled":true}))
        },
        "foundation.thermal"=>{let status=u32::try_from(q["status"].as_u64().ok_or("E_TYPE: actual Android thermal status")?).map_err(fail)?;
            ast::native_acceleration::set_thermal_status(status).map_err(fail)?;Ok(json!({"thermalStatus":status,"observationApplied":true}))},
        "foundation.trim"=>{ast::native_acceleration::trim();Ok(json!({"trimRequested":true}))},
        _=>Err("E_UNSUPPORTED: foundation operation".into()),
    }
}
pub fn run_program(q:&Value)->Result<Value,String>{
    let work=WorkSignal::new(q)?;let limits=host_limits(q)?;let mut budget=Budget::new(limits,&work.stop);
    // Pure jobs have no ambient file/network/effect capability. Native
    // composition uses independently authorized package sessions instead.
    let mut no_call=|_:u32,_:&Value,_:u64,_:u64|->ast::Result<(Value,u64)>{Err("E_PERMISSION: undeclared native composition callback".into())};
    let result=ast::native_program::execute(&q["program"],&q["input"],&mut budget,&mut no_call).map_err(fail)?;
    let digest=ast::operative::digest("control.native-program.result",&result).map_err(fail)?;
    Ok(json!({"result":result,"resultDigest":digest,"wp09Revision":WP09_REVISION,
        "receipt":{"work":budget.work,"readBytes":budget.read_bytes,"outputBytes":budget.output_bytes,"branches":budget.branches,"numericPolicy":"strict-reference-v1"}}))
}
fn evaluate_source(q:&Value)->Result<Value,String>{
    let work=WorkSignal::new(q)?;evaluate_source_cancelable(q,&work.stop)
}
/// Evaluate through the original exact source compiler with the caller's active
/// cancellation signal. Nested cognitive work must not create another signal.
pub fn evaluate_source_cancelable(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let budget=ast::execution_budget::ExecutionBudget::from_request(q.get("executionBudget")).map_err(fail)?;
    evaluate_with_budget(q,cancel,budget)
}
/// The conversation scheduler owns these physical grants. Keep the public
/// request decoder and the shared runtime's depth and component limits intact.
pub(crate) fn evaluate_chat_source(q:&Value,cancel:&AtomicBool,steps:u64,memory:u64)->Result<Value,String>{
    let mut budget=ast::execution_budget::ExecutionBudget::default();
    budget.max_steps=u32::try_from(steps).unwrap_or(u32::MAX);
    budget.max_value_bytes=usize::try_from(memory).unwrap_or(usize::MAX);
    evaluate_with_budget(q,cancel,budget)
}
fn evaluate_with_budget(q:&Value,cancel:&AtomicBool,budget:ast::execution_budget::ExecutionBudget)->Result<Value,String>{
    let check=||if cancel.load(Ordering::Acquire){Err("E_CANCELLED: formal source evaluation".to_owned())}else{Ok(())};
    check()?;let source=field(q,"source")?;
    let temp=tempfile::tempdir().map_err(fail)?;let output=temp.path().join("ControlExpression.asterion");
    let inputs=q.get("inputs").cloned().unwrap_or_else(||json!({}));
    let (source,entry)=if source.trim_start().starts_with("asterion 2;") {
        (source.to_owned(),q["entry"].as_str().unwrap_or("Control/result").to_owned())
    }else{
        let mut parameters=Vec::new();
        for(name,value)in inputs.as_object().ok_or("E_TYPE: source inputs record")?{
            if name.is_empty()||!name.bytes().enumerate().all(|(i,c)|if i==0{c.is_ascii_alphabetic()}else{c.is_ascii_alphanumeric()||c==b'_'}){
                return Err("E_TYPE: source parameter identifier".into());
            }
            let ty=if value.is_i64(){"int"}else if value.is_boolean(){"bool"}else if value.is_string(){"string"}else if value.is_array(){"list"}else if value.is_object(){"record"}else{"json"};
            parameters.push(format!("{name}:{ty}"));
        }
        (format!("asterion 2; package Control intelligence; export fn result({}) -> json = {source};",parameters.join(",")),"Control/result".into())
    };
    // The existing compiler receives no external package import authority.
    check()?;let revision=ast::compiler::compile(&source,&output,&[]).map_err(fail)?;check()?;let package=ast::Package::open(&output).map_err(fail)?;
    let environment=ast::executor::Environment::new(&package,&[]).map_err(fail)?;
    check()?;let receipt=environment.run_budget(&entry,&inputs,0,false,cancel,&budget).map_err(fail)?;check()?;
    Ok(json!({"result":receipt["result"],"receipt":receipt,"revision":revision,"sourceProfile":"asterion-2-source-compatibility","wp09Revision":WP09_REVISION}))
}
fn inspect_package(q:&Value)->Result<Value,String>{
    use ast::neutral::{container::{Reader,ReadLimits},identity::Digest};
    let work=WorkSignal::new(q)?;let limits=host_limits(q)?;
    let directory_entries=usize::try_from((limits.memory_bytes/256).max(1)).map_err(fail)?;
    let read_limits=ReadLimits{raw_record_bytes:limits.read_bytes.max(1),stored_record_bytes:limits.read_bytes.max(1),
        live_decode_bytes:limits.memory_bytes,directory_bytes:limits.memory_bytes,directory_entries,
        recovery_scan_bytes:limits.read_bytes.min(8<<20),..Default::default()};
    let path=Path::new(field(q,"path")?);
    let reader=if let Some(revision)=q.get("revision"){
        let revision=revision.as_str().ok_or("E_TYPE: exact package revision")?.parse::<Digest>().map_err(fail)?;
        Reader::inspect_revision_bounded(path,read_limits,revision,limits.read_bytes,&work.stop).map_err(fail)?
    }else{Reader::inspect_bounded(path,read_limits,limits.read_bytes,&work.stop).map_err(fail)?};
    let manifest=ast::native_session::projection(&reader.manifest().manifest.value().map_err(fail)?).map_err(fail)?;let recovery=reader.recovery();
    Ok(json!({"revision":reader.revision().to_string(),"manifest":manifest,"authority":"verified-origin-only","contentExecutionAuthorized":false,"codeExecuted":false,
        "chunks":reader.inventory().len(),"residentBytes":reader.resident_bytes().map_err(fail)?,
        "recovery":{"ignoredTailBytes":recovery.ignored_tail_bytes,"metadataReadBytes":recovery.metadata_read_bytes,"rejectedFooterCandidates":recovery.rejected_footer_candidates}}))
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn real_wp09_source_executes_inputs_and_refuses_undeclared_imports(){
        let result=execute(&json!({"operation":"foundation.evaluate","source":"map(values, x => x * factor)","inputs":{"values":[3,7,-4],"factor":9}})).unwrap();
        assert_eq!(result["result"],json!([27,63,-36]));assert!(execute(&json!({"operation":"foundation.evaluate","source":"read(Unbound/private)","inputs":{}})).is_err());
    }
    #[test]fn strict_portable_program_respects_resource_admission_and_no_native_capability(){
        let p=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":{"op":"integer","operator":"mul","args":[{"op":"input","path":"/x"},{"op":"input","path":"/x"}]}});
        let mut request=json!({"operation":"foundation.program.execute","program":p,"input":{"x":143}});
        assert_eq!(execute(&request).unwrap()["result"],20449);request["limits"]=serde_json::to_value(Limits{work:1,..Default::default()}).unwrap();assert!(execute(&request).is_err());
        request.as_object_mut().unwrap().remove("limits");request["program"]["body"]=json!({"op":"native.query","request":{"op":"input"}});assert!(execute(&request).is_err());
    }
    #[test]fn prepared_request_preserves_cancellation_before_execution_and_releases_on_failure(){
        let id="foundation-test-prepared-cancellation";
        assert_eq!(execute(&json!({"operation":"foundation.prepare","requestId":id})).unwrap()["prepared"],true);
        assert_eq!(execute(&json!({"operation":"foundation.cancel","requestId":id})).unwrap()["signalled"],true);
        let request=json!({"operation":"foundation.program.execute","requestId":id,"input":3,"program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":{"op":"input"}}});
        assert!(execute(&request).is_err());assert_eq!(execute(&json!({"operation":"foundation.release","requestId":id})).unwrap()["released"],false);
    }
    #[test]fn duplicate_live_ids_and_releasing_running_signals_are_rejected(){
        let q=json!({"requestId":"foundation-test-active-request"});let running=WorkSignal::new(&q).unwrap();assert!(WorkSignal::new(&q).is_err());
        assert!(execute(&json!({"operation":"foundation.release","requestId":q["requestId"]})).is_err());drop(running);assert!(WorkSignal::new(&q).is_ok());
    }
}
