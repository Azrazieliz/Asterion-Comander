//! Turn any admitted native closed record-input program into a genuine
//! asynchronous local network service with durable job receipts. The generic
//! transport is authored infrastructure; computational source is native.
use super::{analysis,digest,resident_bytes};
use serde_json::{json,Value};use std::collections::BTreeSet;use std::sync::atomic::{AtomicBool,Ordering};
fn add(files:&mut Vec<Value>,name:&str,source:String){files.push(json!({"path":name,"sha256":asterion_store::persistence::hash(source.as_bytes()),"source":source}));}
fn identifier(s:&str)->bool{!s.is_empty()&&s.bytes().next().is_some_and(|c|c.is_ascii_alphabetic()||c==b'_')&&s.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_')&&!matches!(s,"False"|"None"|"True"|"and"|"as"|"assert"|"async"|"await"|"break"|"class"|"continue"|"def"|"del"|"elif"|"else"|"except"|"finally"|"for"|"from"|"global"|"if"|"import"|"in"|"is"|"lambda"|"nonlocal"|"not"|"or"|"pass"|"raise"|"return"|"try"|"while"|"with"|"yield")}
pub(super) fn plan(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native service source".into());}
 let prior=&q["candidate"];let program=&prior["program"];
 if prior["complete"]!=true||prior["externalEffectsAuthorized"]!=false||prior["publicationAuthorized"]!=false{return Err("E_EVIDENCE: exact complete source candidate required".into());}
 analysis::pure_closed(program)?;let pin=digest("control.target-source-program",program)?;if q["programDigest"]!=pin{return Err("E_EVIDENCE: original program identity changed".into());}
 let rows=prior["prospectiveEvaluation"].as_array().ok_or("E_EVIDENCE: source input observations unavailable")?;
 let mut paths=BTreeSet::new();super::program_application::input_paths(program,&mut paths);
 let wrap=paths.iter().filter(|p|!p.is_empty()).all(|p|p=="/problem"||p.starts_with("/problem/"))&&paths.iter().any(|p|!p.is_empty());
 let examples=rows.iter().filter_map(|row|row.get("input")).map(|v|if wrap&&v.get("problem").is_none(){json!({"problem":v})}else{v.clone()}).collect::<Vec<_>>();
 if examples.is_empty(){return Err("E_EVIDENCE: no source input observations".into());}
 let logical=examples.iter().map(|v|if wrap{&v["problem"]}else{v}).collect::<Vec<_>>();
 let observed=rows.iter().filter(|r|r["matched"]==true).filter_map(|r|r.get("actual").or_else(||r.get("expected")).or_else(||r.get("fusedNativeExecution"))).collect::<Vec<_>>();
 let formal=super::integrated_product::source_port_contract::qualify(prior,&logical,&observed)?;
 let mut shape=if let Some((input,_))=&formal{if wrap{super::integrated_product::source_port_contract::record(std::collections::BTreeMap::from([("problem".into(),input.clone())]))}else{input.clone()}}else{super::program_application::shape(&examples.iter().collect::<Vec<_>>())?};
 if shape["kind"]!="record"{return Err("E_UNSUPPORTED: initial native network service expects an original record input".into());}
 let parameters=shape["fields"].as_object().ok_or("E_TYPE: original record fields")?.keys().cloned().collect::<Vec<_>>();
 if parameters.iter().any(|p|!identifier(p)){return Err("E_UNSUPPORTED: source record key requires a target-language binding projection".into());}
 let reads=super::program_application::source_read_projection(program);let mut removed=vec![];super::program_application::project_read_shape(&mut shape,"",&reads,&mut removed);
 let (expression,prelude)=super::python_backend::compile("",&json!({"parameters":parameters}),program)?;
 let mut input_name="_service_original_input".to_owned();while parameters.contains(&input_name){input_name.push('_');}
 let assignments=parameters.iter().map(|p|format!("    {p} = {input_name}.get({})\n",serde_json::to_string(p).unwrap())).collect::<String>();
 let implementation=format!("{prelude}\ndef solve({input_name}):\n{assignments}    return {expression}\n");
 let contract=json!({"schema":"asterion.control.native-program-network-contract/1","programDigest":pin,"originalProgramSource":prior["sourceRoot"],"inputShape":shape,"formalSourcePortShapeUsed":formal.is_some(),"sourceInputExamples":examples.len(),"abstractSourceReadPaths":reads,"unusedOriginalFieldsOmittedFromRequiredShape":removed,"endpoints":[{"method":"GET","path":"/health"},{"method":"GET","path":"/schema"},{"method":"POST","path":"/jobs","input":{"requestId":"string","input":"original record"}},{"method":"GET","path":"/jobs/{requestId}"}],"execution":"asynchronous bounded worker pool and durable exact request identities","persistence":"sqlite","defaultListenAddress":"127.0.0.1","remoteExposureAuthorized":false,"originalBehaviorIndependentlyQualified":false});
 let mut files=vec![];add(&mut files,"source_program.py",implementation);add(&mut files,"service.py",include_str!("program_service_runtime.py").into());add(&mut files,"api-contract.json",serde_json::to_string_pretty(&contract).map_err(|e|e.to_string())?);add(&mut files,"README.md","# Generated native program service\n\nRun `python service.py --port 8765` locally. GET `/schema` for the derived original input contract. POST `/jobs` with an exact `requestId` and `input`; GET `/jobs/{requestId}` for status and retained result. Identical request IDs and input return the existing receipt. Service binds to loopback by default. No automatic remote deployment or source publication.\n".into());
 let result=json!({"schema":"asterion.control.native-program-service/1","state":"native-program-service-source-proposed","complete":true,"originalProgramSource":prior["sourceRoot"],"programDigest":pin,"serviceContract":contract,"generatedFiles":files,"retainsExactSourceProgram":true,"genericTransportInfrastructureReused":true,"domainSpecificServiceGeneratorUsed":false,"actualCompilationEstablished":false,"actualExecutionEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let need=resident_bytes(&result)?.saturating_mul(2);if need>memory{return Ok(json!({"state":"suspended","complete":false,"blocker":{"kind":"memory","minimumMemoryBytes":need}}));}Ok(result)
}
