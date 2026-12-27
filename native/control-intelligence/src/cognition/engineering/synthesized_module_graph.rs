//! Partition a newly synthesized pure program into executable source modules.
//! Boundaries arise from the actual output roles and repeated closed expression
//! DAG, not a catalog of application architectures or source templates.
use super::*;
use std::collections::{BTreeMap,BTreeSet};

#[derive(Clone)]
struct Stage {name:String,body:Value,role:Value}
fn calls(v:&Value,out:&mut BTreeSet<String>){
 if v["op"]=="const"{return;}
 if v["op"]=="call"{if let Some(n)=v["name"].as_str(){out.insert(n.into());}}
 match v{Value::Object(o)=>for x in o.values(){calls(x,out)},Value::Array(a)=>for x in a{calls(x,out)},_=>{}}
}
fn closure(body:&Value,defs:&BTreeMap<String,Value>)->Result<BTreeMap<String,Value>,String>{
 let mut todo=BTreeSet::new();calls(body,&mut todo);let mut out=BTreeMap::new();
 while let Some(n)=todo.pop_first(){if out.contains_key(&n){continue;}let f=defs.get(&n).ok_or("E_INTEGRITY: module dependency missing")?;calls(&f["body"],&mut todo);out.insert(n,f.clone());}
 Ok(out)
}
fn call_stage(name:&str)->Value{json!({"op":"call","name":name,"args":[{"op":"input","path":""}]})}
fn replace(v:&Value,selected:&BTreeMap<String,String>,skip:&str)->Value{
 if v["op"].is_string(){let k=v.to_string();if k!=skip{if let Some(n)=selected.get(&k){return call_stage(n);}}}
 if v["op"]=="const"{return v.clone();}
 match v{Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|(k.clone(),replace(x,selected,skip))).collect()),Value::Array(a)=>Value::Array(a.iter().map(|x|replace(x,selected,skip)).collect()),_=>v.clone()}
}
fn collect(v:&Value,role:&str,counts:&mut BTreeMap<String,(Value,BTreeSet<String>)>,limit:usize){
 if v["op"].is_string()&&!matches!(v["op"].as_str(),Some("const"|"var"|"input")){
  let k=v.to_string();if counts.len()<limit||counts.contains_key(&k){counts.entry(k).or_insert_with(||(v.clone(),BTreeSet::new())).1.insert(role.into());}
 }
 if v["op"]=="const"{return;}
 match v{Value::Object(o)=>for x in o.values(){collect(x,role,counts,limit)},Value::Array(a)=>for x in a{collect(x,role,counts,limit)},_=>{}}
}
fn projected_paths(p:&Value)->Result<Vec<String>,String>{
 let (nodes,_)=analysis::inspect_nodes(p,None)?;Ok(nodes.iter().filter(|n|n.operation=="input").filter_map(|n|p.pointer(&n.path)?.get("path")?.as_str().map(str::to_owned)).collect::<BTreeSet<_>>().into_iter().collect())
}
fn source_module(body:&Value,defs:&BTreeMap<String,Value>,dependencies:&BTreeSet<String>)->Result<String,String>{
 let mut p=program(body.clone(),defs);
 let (nodes,_)=analysis::inspect_nodes(&p,None)?;
 for n in nodes.iter().filter(|n|n.operation=="input"){
  let slot=p.pointer_mut(&n.path).ok_or("E_INTEGRITY: exact module input projection")?;
  let path=slot["path"].as_str().unwrap_or("");*slot=json!({"op":"input","path":format!("/argument{path}")});
 }
 let ports=dependencies.iter().map(|n|(n.clone(),n.clone())).collect::<BTreeMap<_,_>>();
 let (expr,prelude)=super::super::python_backend::compile_with_ports("",&json!({"parameters":["argument"]}),&p,&ports)?;
 // Static source imports, no objective-controlled module path or execution.
 let imports=dependencies.iter().map(|n|format!("from {n} import solve as _dep_{n}\n")).collect::<String>();
 let entries=dependencies.iter().map(|n|format!("{n:?}: _dep_{n}")).collect::<Vec<_>>().join(", ");
 Ok(format!("{imports}\n_module_dependencies = {{{entries}}}\ndef _asterion_local_port(name, value):\n    return _module_dependencies[name](value)\n\n{prelude}\ndef solve(argument):\n    return {expr}\n"))
}
fn target_source(target:&str,module:&str,body:&Value,defs:&BTreeMap<String,Value>,dependencies:&BTreeSet<String>,root_modules:&[String],entry:bool)->Result<Value,String>{
 let p=program(body.clone(),defs);let ports=dependencies.iter().map(|n|(n.clone(),n.clone())).collect::<BTreeMap<_,_>>();
 let (extension,text)=match target{
  "python"=>("py",source_module(body,defs,dependencies)?),
  "java"=>("java",super::super::mechanism_java::compile_ports(&p,module,&ports)?),
  "kotlin"=>("kt",super::super::mechanism_kotlin::compile_ports(&p,module,&ports)?),
  "javascript"=>("js",super::super::mechanism_javascript::compile_ports(&p,false,&ports)?),
  "typescript"=>("ts",super::super::mechanism_javascript::compile_ports(&p,true,&ports)?),
  "rust"=>("rs",super::super::mechanism_rust::compile_partition(&p,&ports,!entry,root_modules)?),
  "go"=>("go",super::super::mechanism_go::compile_partition(&p,(!entry).then_some(module),&ports)?),
  "c"=>("c",super::super::mechanism_c::compile_partition(&p,(!entry).then_some(module),&ports,true)?),
  "cpp"=>("cpp",super::super::mechanism_cpp::compile_partition(&p,(!entry).then_some(module),&ports,true)?),
  _=>return Err("E_UNSUPPORTED: direct synthesized module graph target".into())
 };
 Ok(file(&format!("{module}.{extension}"),text))
}
fn toolchain(target:&str,files:&mut Vec<Value>)->Result<Value,String>{
 let paths=files.iter().filter_map(|f|f["path"].as_str().map(str::to_owned)).collect::<Vec<_>>();
 let mut commands=vec![];
 let command=|executable:&str,args:Vec<String>|json!({"executable":executable,"argv":args,"workingDirectory":".","networkRequired":false,"actualExecutionAuthorized":false});
 let mut artifact=Value::Null;
 match target{
  "python"=>{let mut args=vec!["-m".into(),"py_compile".into()];args.extend(paths);commands.push(command("python3",args));files.push(file("pyproject.toml",r#"[project]
name = "synthesized-source-modules"
version = "0.1.0"
requires-python = ">=3.10"
"#.into()));},
  "javascript"=>{for p in paths{commands.push(command("node",vec!["--check".into(),p]));}files.push(file("package.json",json!({"private":true,"type":"module"}).to_string()));artifact=json!("source_program.js");},
  "typescript"=>{
   files.push(file("package.json",json!({"private":true,"type":"module"}).to_string()));
   files.push(file("tsconfig.json",json!({"compilerOptions":{"target":"ES2022","module":"NodeNext","moduleResolution":"NodeNext","strict":true,"outDir":"dist"},"include":["*.ts"]}).to_string()));
   commands.push(command("tsc",vec!["--project".into(),"tsconfig.json".into()]));artifact=json!("dist/source_program.js");
  },
  "java"=>{let mut args=vec!["-d".into(),".".into()];args.extend(paths);commands.push(command("javac",args));artifact=json!("source_program.class");},
  "kotlin"=>{let mut args=paths;args.extend(["-d".into(),"source_modules.jar".into()]);commands.push(command("kotlinc",args));artifact=json!("source_modules.jar");},
  "rust"=>{commands.push(command("rustc",vec!["--edition=2021".into(),"--crate-type=lib".into(),"source_program.rs".into(),"-o".into(),"libsource_program.rlib".into()]));artifact=json!("libsource_program.rlib");files.push(file("Cargo.toml",r#"[package]
name = "synthesized-source-modules"
version = "0.1.0"
edition = "2021"
[lib]
path = "source_program.rs"
"#.into()));},
  "go"=>{files.push(file("go.mod","module control.local/synthesized\n\ngo 1.18\n".into()));commands.push(command("go",vec!["test".into(),"./...".into()]));},
  "c"|"cpp"=>{
   let (compiler,standard,header,runtime)=if target=="c"{("cc","-std=c11","source_runtime.h",super::super::mechanism_c::partition_runtime())}else{("c++","-std=c++17","source_runtime.hpp",super::super::mechanism_cpp::partition_runtime())};
   let mut public=runtime;public.push_str(if target=="c"{"\nV solve(Ctx*,V);\n"}else{"\nV solve(const V&);\n"});files.push(file(header,public));
   let cmake=format!("cmake_minimum_required(VERSION 3.16)\nproject(synthesized_source_modules {})\nset(CMAKE_{}_STANDARD {})\nadd_library(source_modules STATIC {})\n",if target=="c"{"C"}else{"CXX"},if target=="c"{"C"}else{"CXX"},if target=="c"{11}else{17},paths.join(" "));
   files.push(file("CMakeLists.txt",cmake));
   let mut objects=vec![];for p in paths{let stem=p.rsplit_once('.').ok_or("E_INTEGRITY: generated C family source extension")?.0;let object=format!("{stem}.o");commands.push(command(compiler,vec![standard.into(),"-c".into(),p,"-o".into(),object.clone()]));objects.push(object);}
   let mut args=vec!["rcs".into(),"libsource_modules.a".into()];args.extend(objects);commands.push(command("ar",args));artifact=json!("libsource_modules.a");
  },
  _=>return Err("E_UNSUPPORTED: native module graph compiler descriptor".into())
 }
 Ok(json!({"schema":"asterion.control.synthesized-module-toolchain-descriptor/1","targetLanguage":target,"actualCompilerOrInterpreterSteps":commands,"expectedEntryArtifact":artifact,"actualCompilerAvailabilityEstablished":false,"actualCompilationEstablished":false,"actualIndependentSourceExecutionEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
fn target_abi(target:&str)->&'static str{match target{
 "python"=>"Python complete native JSON value, static in-process imports",
 "java"=>"JVM Object value algebra with exact Long, List and Map; static class calls",
 "kotlin"=>"JVM Any? value algebra with exact Long, List and Map; static object calls",
 "javascript"|"typescript"=>"ES module structural value algebra with exact BigInt signed integer",
 "rust"=>"one shared Rust V enum, borrowed input and Result<V,String>",
 "go"=>"one package shared V value algebra and root error boundary",
 "c"=>"one shared C V/Ctx header, same arena and error context across translation units",
 "cpp"=>"one shared C++ V value variant, const input reference and exception boundary",
 _=>"unresolved"
}}
fn local(body:&Value,defs:&BTreeMap<String,Value>,all:&BTreeSet<String>)->Result<(BTreeMap<String,Value>,BTreeSet<String>),String>{
 let mut available=defs.clone();for n in all{available.insert(n.clone(),json!({"parameters":["argument"],"body":{"op":"var","name":"argument"}}));}
 let f=closure(body,&available)?;let d=f.keys().filter(|n|all.contains(*n)).cloned().collect();Ok((f,d))
}
/// Source partition is derived before any independent acceptance is opened.
/// Only pure public record synthesis with at least two nontrivial role bodies
/// or one genuinely shared closed calculation is admitted.
pub(super) fn derive(p:&Value,fit:&[Example],objective:&str,target:&str,b:&mut Budget,c:&AtomicBool)->Result<Option<(Vec<Value>,Value)>,String>{
 let Some(fields)=p["body"]["fields"].as_object().filter(|_|p["body"]["op"]=="record")else{return Ok(None);};
 if !(1..=12).contains(&fields.len()){return Ok(None);}
 let defs=p["functions"].as_object().ok_or("E_INTEGRITY: source function inventory")?.iter().map(|(k,v)|(k.clone(),v.clone())).collect::<BTreeMap<_,_>>();
 let mut counts=BTreeMap::new();for (k,v) in fields{collect(v,k,&mut counts,512);}
 let root_expressions=fields.values().map(Value::to_string).collect::<BTreeSet<_>>();
 let mut shared=counts.into_iter().filter(|(k,(v,roles))|roles.len()>=2||(!root_expressions.contains(k)&&matches!(v["op"].as_str(),Some("map"|"filter"|"fold"|"iterate"|"sort"|"call"))&&k.len()>100)).collect::<Vec<_>>();
 // Smallest first establishes a topological order; later modules may consume
 // an earlier module but cannot recursively refer to themselves or parent.
 shared.sort_by_key(|(k,_)|(k.len(),k.clone()));
 let mut selected=BTreeMap::new();let mut stages=vec![];
 for (key,(body,roles)) in shared.into_iter().take(24){
  if stages.len()>=4{break;}if c.load(Ordering::Acquire){return Err("E_CANCELLED: source module boundary derivation".into());}
  // A lexical closure is mandatory: a repeated expression inside a loop
  // with a free item/accumulator is not a standalone source procedure.
  let f=closure(&body,&defs)?;let original=program(body.clone(),&f);
  if analysis::pure_closed(&original).is_err(){continue;}
  let mut valid=true;for row in fit{match b.run(&original,&row.input,c){Ok(_)=>{},Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>{valid=false;break;},Err(e)=>return Err(e)}}if !valid{continue;}
  let name=format!("synth_shared_{}",&digest("control.source-module-expression",&body)?[..16]);
  if defs.contains_key(&name){continue;}
  let rewritten=replace(&body,&selected,&key);
  selected.insert(key,name.clone());stages.push(Stage{name,body:rewritten,role:json!({"derivedFromClosedProducerExpression":body,"consumedByPublicOutputRoles":roles})});
 }
 let shared_count=stages.len();let mut coordinator=BTreeMap::new();let mut role_count=0;
 for (role,body) in fields{
  let rewritten=replace(body,&selected,"");
  if matches!(body["op"].as_str(),Some("const"|"input"|"var")){coordinator.insert(role.clone(),rewritten);continue;}
  let name=format!("synth_role_{}",&digest("control.source-module-role",&json!({"role":role,"body":body}))?[..16]);
  if defs.contains_key(&name)||stages.iter().any(|s|s.name==name){return Ok(None);}
  coordinator.insert(role.clone(),call_stage(&name));role_count+=1;
  stages.push(Stage{name,body:rewritten,role:json!({"originalOutputField":role,"originalSynthesizedExpression":body})});
 }
 if role_count<2&&shared_count==0{return Ok(None);}
 let coord=json!({"op":"record","fields":coordinator});let names=stages.iter().map(|s|s.name.clone()).collect::<BTreeSet<_>>();
 let mut global=defs.clone();
 for s in &stages{global.insert(s.name.clone(),json!({"parameters":["argument"],"body":s.body}));}
 let rewritten=program(coord.clone(),&global);analysis::pure_closed(&rewritten)?;
 let mut full_replays=vec![];
 for row in fit{let r=b.run(&rewritten,&row.input,c)?;if r["output"]!=row.output{return Err("E_INTEGRITY: extracted module architecture altered frozen original fit".into());}full_replays.push(json!({"input":row.input,"actual":r["output"],"matchedFrozenOriginalFit":true,"independentOriginalEvidence":false}));}
 let mut files=vec![]; let mut interfaces=vec![];
 for s in &stages{
  let (f,dependencies)=local(&s.body,&defs,&names)?;
  files.push(target_source(target,&s.name,&s.body,&f,&dependencies,&[],false)?);
  // Infer exact observed return type from the real dependency-connected
  // native procedure, not from its role label or independent holdout.
  let actual=program(s.body.clone(),&closure(&s.body,&global)?);
  let mut returns=vec![];for row in fit{returns.push(b.run(&actual,&row.input,c)?["output"].clone());}
  interfaces.push(json!({"module":s.name,"roleEvidence":s.role,"typedObservedInput":shape(&fit.iter().map(|e|e.input.clone()).collect::<Vec<_>>()),"actualNativeInputAndForwardingPaths":projected_paths(&actual)?,"typedObservedOutput":shape(&returns),"calls":dependencies,"frozenNativeProcedureDigest":digest("control.source-module-procedure",&actual)?,"independentComponentEvaluationEstablished":false}));
 }
 let (f,deps)=local(&coord,&defs,&names)?;
 let root_modules=names.iter().cloned().collect::<Vec<_>>();
 files.push(target_source(target,"source_program",&coord,&f,&deps,&root_modules,true)?);
 let toolchain=toolchain(target,&mut files)?;
 let report=json!({"schema":"asterion.control.synthesized-source-module-graph/1","originalObjectiveSha256":asterion_store::persistence::hash(objective.as_bytes()),"originalSynthesizedProgramDigest":digest("control.target-source-program",p)?,"moduleReassembledNativeProgramDigest":digest("control.target-source-program",&rewritten)?,"moduleReassembledNativeProgram":rewritten,"modules":interfaces,"targetLanguage":target,"entryModule":"source_program","entryDependencies":deps,"actualTargetToolchainDescriptor":toolchain,"boundaryRuntimeAbi":target_abi(target),"actualExtractedClosedProducerCount":shared_count,"actualIndependentOutputRoleProcedureCount":role_count,"fullNativeFitReplays":full_replays,"independentEvidenceUsedForPartition":false,"actualGeneratedModuleExecutionEstablished":false,"sourceBodyEmittedDirectlyFromSynthesizedIR":true,"applicationTemplateUsed":false,"boundaryAbi":"same originally inferred typed public input record, with exact transitive projection inventory; in-process call, no ambient execution","staticLanguageSpecificInputRecordTypesEstablished":false});
 files.push(file("source_module_graph.json",report.to_string()));
 Ok(Some((files,report)))
}
/// Materialize an actual already-synthesized checked contract architecture
/// as separate static source modules. Each boundary comes from a distinct
/// executable one-record function in the frozen native program, not from a
/// component name or a guessed app structure. No host execution is implied.
pub(super) fn derive_contract(p:&Value,modules:&[String],target:&str,objective:&str)->Result<(Vec<Value>,Value),String>{
 analysis::pure_closed(p)?;if !(2..=8).contains(&modules.len()){return Err("E_SCOPE: actual separate contract mechanism boundaries required".into());}let all=modules.iter().cloned().collect::<BTreeSet<_>>();if all.len()!=modules.len(){return Err("E_INTEGRITY: duplicate checked architecture module identity".into());}
 let global=p["functions"].as_object().ok_or("E_SCOPE: exact frozen contract function inventory")?.iter().map(|(k,v)|(k.clone(),v.clone())).collect::<BTreeMap<_,_>>();let defs=global.iter().filter(|(k,_)|!all.contains(*k)).map(|(k,v)|(k.clone(),v.clone())).collect::<BTreeMap<_,_>>();let mut files=vec![];let mut reports=vec![];
 for module in modules{if !module.bytes().next().is_some_and(|b|b.is_ascii_alphabetic()||b==b'_')||!module.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){return Err("E_SCOPE: exact static source module name".into());}let f=global.get(module).ok_or("E_INTEGRITY: frozen module boundary missing")?;if f["parameters"]!=json!(["argument"])||f["body"]["op"]!="call"||f["body"]["args"]!=json!([{"op":"var","name":"argument"}]){return Err("E_SCOPE: actual single-record native role call boundary required".into());}let mut body=f["body"].clone();body["args"][0]=json!({"op":"input","path":""});let (local_defs,deps)=local(&body,&defs,&all)?;if deps.contains(module){return Err("E_SCOPE: cyclic source contract role module".into());}let exact=program(body.clone(),&closure(&body,&global)?);analysis::pure_closed(&exact)?;files.push(target_source(target,module,&body,&local_defs,&deps,&[],false)?);reports.push(json!({"module":module,"actualOriginalNativeRoleDefinition":f,"actualStaticModuleDependencies":deps,"actualNativeRoleClosureDigest":digest("control.source-contract-role-closure",&exact)?,"actualFunctionInputABI":"one original JSON value record","actualTargetModuleHostExecuted":false}));}
 let (coord,deps)=local(&p["body"],&defs,&all)?;if deps!=all{return Err("E_INTEGRITY: checked public source entry does not statically invoke all required mechanism boundaries".into());}files.push(target_source(target,"source_program",&p["body"],&coord,&deps,modules,true)?);let toolchain=toolchain(target,&mut files)?;let report=json!({"schema":"asterion.control.checked-source-contract-module-graph/1","originalObjectiveSha256":asterion_store::persistence::hash(objective.as_bytes()),"frozenCheckedSourceProgramDigest":digest("control.target-source-program",p)?,"actualComponentModules":reports,"actualPublicCoordinatorDependencies":deps,"actualPublicCoordinatorRole":"frozen executable native coordination of all static source module boundaries","actualFrozenPublicCoordinatorProgram":p["body"],"entryModule":"source_program","targetLanguage":target,"actualTargetToolchainDescriptor":toolchain,"boundaryRuntimeAbi":target_abi(target),"actualGeneratedModuleExecutionEstablished":false,"sourceBodyEmittedDirectlyFromSynthesizedIR":true,"applicationTemplateUsed":false,"externalEffectsAuthorized":false});files.push(file("checked_contract_source_graph.json",report.to_string()));Ok((files,report))
}
