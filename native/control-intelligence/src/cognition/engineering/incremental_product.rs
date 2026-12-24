//! Generate independently executable components and exact typed dependency
//! plans for local incremental product execution. Fused program remains the
//! original reference; cache identity covers full actual component inputs.
use super::{analysis,digest,resident_bytes};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn file(path:&str,source:String)->Value{json!({"path":path,"sha256":asterion_store::persistence::hash(source.as_bytes()),"source":source})}
fn identifier(k:&str)->bool{!k.is_empty()&&k.bytes().next().is_some_and(|c|c.is_ascii_alphabetic()||c==b'_')&&k.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_')}
fn python(program:&Value,parameters:&[String])->Result<String,String>{
 if parameters.iter().any(|k|!identifier(k)){return Err("E_TYPE: source component Python binding requires adaptation".into());}
 let (expr,prelude)=super::python_backend::compile("",&json!({"parameters":parameters}),program)?;
 let mut arg="_component_original_input".to_owned();while parameters.contains(&arg){arg.push('_');}
 let assigns=parameters.iter().map(|k|format!("    {k} = {arg}.get({})\n",serde_json::to_string(k).unwrap())).collect::<String>();
 Ok(format!("{prelude}\ndef solve({arg}):\n{assigns}    return {expr}\n"))
}
pub(super) fn emit(children:&[Value],architecture:&Value,fused:&str,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 let order=architecture["topologicalOrder"].as_array().ok_or("E_EVIDENCE: original component order")?;
 let edges=architecture["inferredEdges"].as_array().ok_or("E_EVIDENCE: original component connections")?;
 let external=architecture["externalInputs"].as_object().ok_or("E_EVIDENCE: original component external inputs")?;
 let mut stages=vec![];let mut files=vec![];
 for item in order{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: incremental product source".into());}
  let name=item.as_str().filter(|n|identifier(n)&&n.len()<=48).ok_or("E_TYPE: original component name")?;
  let child=children.iter().find(|c|c["componentName"]==name).ok_or("E_EVIDENCE: original component source")?;let p=&child["program"];analysis::pure_closed(p)?;
  let mut paths=BTreeSet::new();super::program_application::input_paths(p,&mut paths);
  let wrap=paths.iter().filter(|p|!p.is_empty()).all(|p|p=="/problem"||p.starts_with("/problem/"))&&paths.iter().any(|p|!p.is_empty());
  let rows=child["prospectiveEvaluation"].as_array().ok_or("E_EVIDENCE: component source observations")?;
  let sample=rows.first().and_then(|r|r.get("input")).ok_or("E_EVIDENCE: original component input")?;
  let parameters=if wrap{vec!["problem".into()]}else{sample.as_object().ok_or("E_TYPE: source component parameter record")?.keys().cloned().collect::<Vec<_>>()};
  let source=python(p,&parameters)?;let source_sha=asterion_store::persistence::hash(source.as_bytes());let program_digest=digest("control.target-source-program",p)?;
  let mut ports=BTreeMap::<String,Value>::new();for (label,bindings)in external{for binding in bindings.as_array().into_iter().flatten(){let Some((component,field))=binding.as_str().and_then(|x|x.split_once('.'))else{return Err("E_EVIDENCE: component external role path".into());};if component==name{if ports.insert(field.into(),json!({"field":field,"external":label})).is_some(){return Err("E_EVIDENCE: duplicate external input binding".into());}}}}
  for edge in edges.iter().filter(|e|e["to"]==name){let field=edge["input"].as_str().ok_or("E_EVIDENCE: original target port")?;
   if !edge["projectionPlan"].is_object(){return Err("E_EVIDENCE: source semantic port adapter missing".into());}
   if ports.insert(field.into(),json!({"field":field,"from":edge["from"],"output":edge["output"],"projection":edge["projectionPlan"]})).is_some(){return Err("E_EVIDENCE: original stage port bound twice".into());}
  }
  stages.push(json!({"name":name,"programDigest":program_digest,"originalComponentSource":child["sourceRoot"],"sourceSha256":source_sha,"problemEnvelope":wrap,"inputs":ports.into_values().collect::<Vec<_>>()}));
  files.push(file(&format!("components/{name}.py"),source));
 }
 let mut plan=json!({"schema":"asterion.control.incremental-product-plan/1","fusedProgramDigest":fused,"stages":stages,"invalidation":"exact full original stage input and owned program digest, including all projected upstream values; no guessed dependency omission","cacheReuseRequiresOutputHash":true,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 plan["planDigest"]=json!(digest("control.incremental-product.plan",&plan)?);
 let encoded=serde_json::to_string_pretty(&plan).map_err(|e|e.to_string())?;
 files.push(file("incremental-plan.json",encoded));files.push(file("incremental_runtime.py",include_str!("incremental_product_runtime.py").into()));
 let result=json!({"schema":"asterion.control.incremental-product-source/1","plan":plan,"generatedFiles":files,"sourceDerivedStageImplementations":true,"actualIncrementalExecutionEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 if resident_bytes(&result)?.saturating_mul(2)>memory{return Err("E_RESOURCE: incremental component sources".into());}Ok(result)
}
