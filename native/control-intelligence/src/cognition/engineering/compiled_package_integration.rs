//! Attach generated source modules to the existing target-language typed
//! entry and state lifecycle. No application behavior is authored here:
//! the only executable domain mechanism is the newly synthesized program.
use super::*;
fn replace(files:&mut Vec<Value>,row:Value){if let Some(i)=files.iter().position(|f|f["path"]==row["path"]){files[i]=row;}else{files.push(row);}}
fn source(files:&[Value],path:&str)->Result<String,String>{files.iter().find(|f|f["path"]==path).and_then(|r|r["source"].as_str()).map(str::to_owned).ok_or_else(||format!("E_SCOPE: actual typed package source {path} unavailable"))}
pub(super) fn integrate(files:&mut Vec<Value>,graph_files:Vec<Value>,target:&str,report:&Value)->Result<Value,String>{
 let mut out=files.clone();let mut mappings=vec![];match target{
 "rust"=>{
  source(&out,"src/lib.rs")?;source(&out,"src/engine.rs")?;source(&out,"src/interfaces.rs")?;
  for row in graph_files{let path=row["path"].as_str().ok_or("E_INTEGRITY: exact native source module path")?;let dest=if path=="source_program.rs"{"src/engine.rs".into()}else if path.ends_with(".rs"){format!("src/engine/{path}")}else if path=="checked_contract_source_graph.json"{path.into()}else{continue;};let text=row["source"].as_str().ok_or("E_INTEGRITY: actual module source text")?;replace(&mut out,file(&dest,text.into()));mappings.push(json!({"originalModulePath":path,"integratedModulePath":dest}));}
 }
 "javascript"=>{
  let interfaces=source(&out,"interfaces.js")?;let store=source(&out,"state_store.js")?.replace("require('./interfaces')","require('./interfaces.cjs')");let system=source(&out,"system.js")?.replace("const {solve}=require('./engine'),{shape}=require('./interfaces');","import {solve} from './source_program.js';\nimport interfaces from './interfaces.cjs';\nconst {shape}=interfaces;").replace("module.exports={run,stateField};","export {run,stateField};");
  let cli=source(&out,"cli.js")?.replace("const fs=require('node:fs'),{parse,stringify}=require('./interfaces'),{run,stateField}=require('./system'),{step}=require('./state_store');","import fs from 'node:fs';\nimport interfaces from './interfaces.cjs';\nimport {run,stateField} from './system.js';\nimport store from './state_store.cjs';\nconst {parse,stringify}=interfaces,{step}=store;");
  if system.contains("require(")||system.contains("module.exports")||cli.contains("require("){return Err("E_INTEGRITY: actual JS package entry does not match the reviewed native source ABI".into());}out.retain(|f|!matches!(f["path"].as_str(),Some("engine.js"|"interfaces.js"|"state_store.js")));
  replace(&mut out,file("interfaces.cjs",interfaces));replace(&mut out,file("state_store.cjs",store));replace(&mut out,file("system.js",system));replace(&mut out,file("cli.js",cli));
  let mut package:Value=serde_json::from_str(&source(&out,"package.json")?).map_err(|e|e.to_string())?;package["type"]=json!("module");replace(&mut out,file("package.json",package.to_string()));
  for row in graph_files{let path=row["path"].as_str().ok_or("E_INTEGRITY: actual module path")?;if path.ends_with(".js")||path=="checked_contract_source_graph.json"{mappings.push(json!({"originalModulePath":path,"integratedModulePath":path}));replace(&mut out,row);}}
 }
 _=>return Err("E_UNSUPPORTED: existing typed lifecycle package cannot integrate this source module target".into())
 }let compiler=if target=="rust"{json!({"executable":"cargo","argv":["build","--offline"],"workingDirectory":".","networkRequired":false,"actualExecutionAuthorized":false})}else{json!({"executable":"node","argv":["--check","cli.js"],"workingDirectory":".","networkRequired":false,"actualExecutionAuthorized":false})};let manifest=out.iter().map(|r|json!({"path":r["path"],"sha256":r["sha256"]})).collect::<Vec<_>>();let integration=json!({"schema":"asterion.control.compiled-module-lifecycle-package-integration/1","originalCheckedSourceModuleGraphDigest":report["actualReassembledNativeModuleProgramDigest"],"actualTargetLanguage":target,"actualIntegratedModulePaths":mappings,"actualExistingTypedInterfacePreserved":true,"actualExistingExplicitStateLifecyclePreserved":true,"actualStateStoreSemanticsChanged":false,"actualGeneratedPackageManifestDigest":digest("control.integrated-compiled-lifecycle-package",&json!(manifest))?,"actualTargetPackageCompilerDescriptor":compiler,"actualTargetHostExecutionEstablished":false,"externalEffectsAuthorized":false});replace(&mut out,file("compiled_lifecycle_integration.json",integration.to_string()));*files=out;Ok(integration)
}
