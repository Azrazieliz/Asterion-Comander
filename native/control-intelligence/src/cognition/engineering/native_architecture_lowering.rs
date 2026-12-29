//! Lower arbitrary frozen native callable graphs into source modules. Preserve
//! the original implicit root input explicitly across module boundaries. A
//! strongly connected set of selected callables becomes one local module,
//! retaining recursive calls rather than creating circular source imports.
use super::*;

#[path="native_architecture_partition.rs"] mod partition;
#[derive(Clone)]
struct Group{name:String,members:BTreeSet<String>,owned:BTreeSet<String>,kind:&'static str}
// Inspect only executable source nodes. A match pattern or constant may
// contain arbitrary literal fields named `op`, `call`, or `input`.
fn calls(v:&Value,out:&mut BTreeSet<String>){let mut pending=vec![v];while let Some(node)=pending.pop(){if node["op"]=="const"{continue;}if node["op"]=="call"{if let Some(name)=node["name"].as_str(){out.insert(name.to_owned());}}match node{Value::Object(o)=>for(key,x)in o{if node["op"]!="match"||key!="pattern"{pending.push(x);}},Value::Array(a)=>pending.extend(a),_=>{}}}}
fn closure(body:&Value,defs:&BTreeMap<String,Value>)->Result<BTreeMap<String,Value>,String>{let mut pending=BTreeSet::new();calls(body,&mut pending);let mut out=BTreeMap::new();while let Some(n)=pending.pop_first(){if out.contains_key(&n){continue;}let f=defs.get(&n).ok_or("E_INTEGRITY: exact owned source-module dependency missing")?;calls(&f["body"],&mut pending);out.insert(n,f.clone());}Ok(out)}
fn input(path:&str,inside:bool)->Value{json!({"op":"input","path":if inside{format!("/context{path}")}else{path.to_owned()}})}
fn rewrite(v:&Value,inside:bool,owner:Option<usize>,membership:&BTreeMap<String,usize>,ports:&[String])->Result<Value,String>{
 if v["op"]=="const"{return Ok(v.clone());}
 if v["op"]=="input"{return Ok(input(v["path"].as_str().unwrap_or(""),inside));}
 if v["op"]=="call"{let name=v["name"].as_str().ok_or("E_TYPE: actual scoped callable")?;let args=v["args"].as_array().ok_or("E_TYPE: actual scoped operands")?.iter().map(|x|rewrite(x,inside,owner,membership,ports)).collect::<Result<Vec<_>,_>>()?;
  if let Some(i)=membership.get(name).filter(|i|Some(**i)!=owner){return Ok(json!({"op":"call","name":ports[*i],"args":[{"op":"record","fields":{"context":input("",inside),"entry":{"op":"const","value":name},"arguments":{"op":"array","items":args}}}]}));}
  let mut out=v.clone();out["args"]=json!(args);return Ok(out);
 }
 Ok(match v{Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|Ok((k.clone(),if v["op"]=="match"&&k=="pattern"{x.clone()}else{rewrite(x,inside,owner,membership,ports)?}))).collect::<Result<serde_json::Map<String,Value>,String>>()?),Value::Array(a)=>Value::Array(a.iter().map(|x|rewrite(x,inside,owner,membership,ports)).collect::<Result<Vec<_>,_>>()?),_=>v.clone()})
}
fn available(body:&Value,defs:&BTreeMap<String,Value>,owner:Option<usize>,membership:&BTreeMap<String,usize>,owned:&BTreeSet<String>,ports:&[String])->Result<BTreeMap<String,Value>,String>{
 let mut out=BTreeMap::new();let mut required_ports=BTreeSet::new();calls(body,&mut required_ports);for name in owned{let mut f=defs.get(name).ok_or("E_INTEGRITY: original owned callable definition absent")?.clone();f["body"]=rewrite(&f["body"],owner.is_some(),owner,membership,ports)?;calls(&f["body"],&mut required_ports);out.insert(name.clone(),f);}
 for(i,port)in ports.iter().enumerate(){if Some(i)!=owner&&required_ports.contains(port){out.insert(port.clone(),json!({"parameters":["packet"],"body":{"op":"var","name":"packet"}}));}}
 Ok(out)
}
fn dispatch(entries:&[(String,Value)])->Result<Value,String>{if entries.is_empty(){return Err("E_INTEGRITY: source-module cannot dispatch an empty original entry inventory".into());}if let [(entry,body)]=entries{return Ok(json!({"op":"assert","condition":{"op":"compare","operator":"eq","args":[{"op":"input","path":"/entry"},{"op":"const","value":entry}]},"code":"E_ORIGINAL_SOURCE_MODULE_ENTRY_IDENTITY","value":body}));}let mid=entries.len()/2;let(left,right)=entries.split_at(mid);let names=left.iter().map(|(n,_)|n).collect::<Vec<_>>();Ok(json!({"op":"if","condition":{"op":"compare","operator":"in","args":[{"op":"input","path":"/entry"},{"op":"const","value":names}]},"then":dispatch(left)?,"else":dispatch(right)?}))}
fn entry_body(group:&Group,defs:&BTreeMap<String,Value>)->Result<Value,String>{
 let mut entries=vec![];for n in &group.members{let params=defs[n]["parameters"].as_array().ok_or("E_TYPE: actual grouped native signature")?;let args=(0..params.len()).map(|i|json!({"op":"input","path":format!("/arguments/{i}")})).collect::<Vec<_>>();let call=json!({"op":"call","name":n,"args":args});let checked=json!({"op":"assert","condition":{"op":"compare","operator":"eq","args":[{"op":"length","value":{"op":"input","path":"/arguments"}},{"op":"const","value":params.len()}]},"code":"E_ORIGINAL_SOURCE_MODULE_ARGUMENT_ARITY","value":call});entries.push((n.clone(),checked));}dispatch(&entries)
}
fn local(body:&Value,available:&BTreeMap<String,Value>,ports:&[String],groups:&[Group])->Result<(BTreeMap<String,Value>,BTreeSet<String>,BTreeMap<String,String>),String>{
 let defs=closure(body,available)?;let mut targets=BTreeMap::new();for (i,p)in ports.iter().enumerate(){if defs.contains_key(p){targets.insert(p.clone(),groups[i].name.clone());}}
 let dependencies=targets.values().cloned().collect();analysis::pure_closed(&program(body.clone(),&defs))?;Ok((defs,dependencies,targets))
}
fn emit(target:&str,module:&str,body:&Value,defs:&BTreeMap<String,Value>,ports:&BTreeMap<String,String>,root_modules:&[String],entry:bool)->Result<Value,String>{
 let p=program(body.clone(),defs);let (extension,text)=match target{
 "python"=>{let mut p=p;let(nodes,_)=analysis::inspect_nodes(&p,None)?;for n in nodes.iter().filter(|n|n.operation=="input"){let node=p.pointer_mut(&n.path).ok_or("E_INTEGRITY: original scoped module input")?;*node=json!({"op":"input","path":format!("/argument{}",node["path"].as_str().unwrap_or(""))});}
 let(expr,prelude)=super::super::super::python_backend::compile_with_ports("",&json!({"parameters":["argument"]}),&p,ports)?;let imports=ports.values().map(|n|format!("from {n} import solve as _dep_{n}\n")).collect::<String>();let entries=ports.values().map(|n|format!("{n:?}: _dep_{n}")).collect::<Vec<_>>().join(", ");("py",format!("{imports}\n_module_dependencies = {{{entries}}}\ndef _asterion_local_port(name, value):\n    return _module_dependencies[name](value)\n\n{prelude}\ndef solve(argument):\n    return {expr}\n"))},
 "java"=>("java",super::super::super::mechanism_java::compile_ports(&p,module,ports)?),
 "kotlin"=>("kt",super::super::super::mechanism_kotlin::compile_ports(&p,module,ports)?),
 "javascript"=>("js",super::super::super::mechanism_javascript::compile_ports(&p,false,ports)?),
 "typescript"=>("ts",super::super::super::mechanism_javascript::compile_ports(&p,true,ports)?),
 "rust"=>("rs",super::super::super::mechanism_rust::compile_partition(&p,ports,!entry,root_modules)?),
 "go"=>("go",super::super::super::mechanism_go::compile_partition(&p,(!entry).then_some(module),ports)?),
 "c"=>("c",super::super::super::mechanism_c::compile_partition(&p,(!entry).then_some(module),ports,true)?),
 "cpp"=>("cpp",super::super::super::mechanism_cpp::compile_partition(&p,(!entry).then_some(module),ports,true)?),
 _=>return Err("E_UNSUPPORTED: full native scoped module lowering target".into())};Ok(file(&format!("{module}.{extension}"),text))
}
/// Reassemble the actual lowered local module programs in the same native
/// executor. The mechanically linked boundary stub is changed only into an
/// explicit call to the exact downstream module's owned source program.
/// This is the candidate for independent cross-boundary behavior replay.
fn reassemble(parts:&BTreeMap<String,(Value,BTreeMap<String,String>)>)->Result<Value,String>{
 let mut linked=BTreeMap::<String,Value>::new();let mut roots=BTreeMap::<String,String>::new();let mut reverse=BTreeMap::<String,BTreeSet<String>>::new();let mut remaining=BTreeMap::<String,usize>::new();for(name,(_,ports))in parts{let dependencies=ports.values().cloned().collect::<BTreeSet<_>>();for dep in &dependencies{if !parts.contains_key(dep){return Err("E_INTEGRITY: original native source-module dependency absent".into());}reverse.entry(dep.clone()).or_default().insert(name.clone());}remaining.insert(name.clone(),dependencies.len());}let mut ready=remaining.iter().filter(|(_,count)|**count==0).map(|(name,_)|name.clone()).collect::<BTreeSet<_>>();
 while let Some(name)=ready.pop_first(){let (p,ports)=&parts[&name];let(mut functions,root)=mechanism_linker::link(p,&format!("actual-scoped-module-reassembly:{name}"))?;let prefix=root.strip_suffix("_root").ok_or("E_INTEGRITY: actual module linker namespace")?;
 for(i,original)in p["functions"].as_object().ok_or("E_SCOPE: actual local function definitions")?.keys().enumerate(){if let Some(dep)=ports.get(original){let name=format!("{prefix}_f{i}");let f=functions.get_mut(&name).ok_or("E_INTEGRITY: actual linked port definition")?;let param=f["parameters"][0].as_str().ok_or("E_INTEGRITY: exact native port packet parameter")?.to_owned();f["body"]=json!({"op":"call","name":roots[dep],"args":[{"op":"var","name":param}]});}}
 for(k,v)in functions{if linked.insert(k,v).is_some(){return Err("E_INTEGRITY: actual native module link collision".into());}}roots.insert(name.clone(),root);for caller in reverse.get(&name).into_iter().flatten(){let count=remaining.get_mut(caller).ok_or("E_INTEGRITY: original module reassembly dependency count absent")?;*count=count.checked_sub(1).ok_or("E_INTEGRITY: original module dependency underflow")?;if *count==0{ready.insert(caller.clone());}}
 }if roots.len()!=parts.len(){return Err("E_INTEGRITY: native local reassembly dependency cycle".into());}let root=roots.get("source_program").ok_or("E_INTEGRITY: actual public module root")?;let p=program(json!({"op":"call","name":root,"args":[{"op":"input","path":""}]}),&linked);analysis::pure_closed(&p)?;Ok(p)
}
pub(super) fn lower(p:&Value,modules:&[String],target:&str,objective:&str)->Result<(Vec<Value>,Value),String>{
 analysis::pure_closed(p)?;if modules.len()<2{return Err("E_SCOPE: native callable architecture requires multiple original roles".into());}let selected=modules.iter().cloned().collect::<BTreeSet<_>>();if selected.len()!=modules.len(){return Err("E_INTEGRITY: duplicate source architecture callable".into());}
 let defs=p["functions"].as_object().ok_or("E_SCOPE: frozen callable inventory")?.iter().map(|(k,v)|(k.clone(),v.clone())).collect::<BTreeMap<_,_>>();let partition=partition::derive(&p["body"],&defs,&selected)?;let groups=partition.groups;let membership=partition.membership;let root_owned=partition.root_owned;let ownership_evidence=partition.evidence;let mut prefix="native_scope_port_".to_owned();while defs.keys().any(|n|n.starts_with(&prefix)){prefix.push('_');}let ports=(0..groups.len()).map(|i|format!("{prefix}{i}")).collect::<Vec<_>>();
 let mut reports=vec![];let mut files=vec![];let mut parts=BTreeMap::new();for(i,g)in groups.iter().enumerate(){let body=entry_body(g,&defs)?;let avail=available(&body,&defs,Some(i),&membership,&g.owned,&ports)?;let(local_defs,deps,targets)=local(&body,&avail,&ports,&groups)?;parts.insert(g.name.clone(),(program(body.clone(),&local_defs),targets.clone()));files.push(emit(target,&g.name,&body,&local_defs,&targets,&[],false)?);reports.push(json!({"module":g.name,"originalCallableIdentities":g.members,"actualUniqueOwnedSourceCallableIdentities":g.owned,"actualSourceComponentKind":g.kind,"actualOriginalNativeRoleDefinitions":g.owned.iter().map(|n|(n,&defs[n])).collect::<BTreeMap<_,_>>(),"actualStaticModuleDependencies":deps,"actualNativeRoleClosureDigest":digest("control.scoped-native-source-module",&program(body,&local_defs))?,"actualFunctionInputABI":"context, exact original callable identity, ordered original lexical argument values","actualOriginalRecursiveClosureKeptUnderUniqueComponentOwner":true,"actualTargetModuleHostExecuted":false}));}
 // The exact source SCC partition and topological native reassembly below
 // jointly reject accidental cross-module recursive cuts.
 let body=rewrite(&p["body"],false,None,&membership,&ports)?;let avail=available(&body,&defs,None,&membership,&root_owned,&ports)?;let(local_defs,deps,targets)=local(&body,&avail,&ports,&groups)?;let root_modules=groups.iter().map(|g|g.name.clone()).collect::<Vec<_>>();files.push(emit(target,"source_program",&body,&local_defs,&targets,&root_modules,true)?);parts.insert("source_program".into(),(program(body.clone(),&local_defs),targets));let reassembled=reassemble(&parts)?;let descriptor=toolchain(target,&mut files)?;
 let report=json!({"schema":"asterion.control.checked-source-contract-module-graph/1","originalObjectiveSha256":asterion_store::persistence::hash(objective.as_bytes()),"frozenCheckedSourceProgramDigest":digest("control.target-source-program",p)?,"actualComponentModules":reports,"actualPublicCoordinatorDependencies":deps,"actualPublicCoordinatorRole":"actual frozen public native program with scope-preserving module call packet conversion","actualFrozenPublicCoordinatorProgram":p["body"],"actualLoweredPublicCoordinatorProgram":body,"actualReassembledNativeModuleProgramDigest":digest("control.target-source-program",&reassembled)?,"actualReassembledNativeModuleProgram":reassembled,"actualNativeReassembledBehaviorIndependentlyEstablished":false,"actualSelectedCallableCount":selected.len(),"actualDerivedSourceModuleCount":groups.len(),"actualStronglyConnectedSourceModuleCount":groups.iter().filter(|g|g.kind=="original-selected-architecture-component").count(),"actualCompleteSourceStrongComponentOwnership":ownership_evidence,"actualOriginalRootInputPreservedAcrossBoundaries":true,"entryModule":"source_program","targetLanguage":target,"actualTargetToolchainDescriptor":descriptor,"boundaryRuntimeAbi":target_abi(target),"actualGeneratedModuleExecutionEstablished":false,"sourceBodyEmittedDirectlyFromSynthesizedIR":true,"applicationTemplateUsed":false,"externalEffectsAuthorized":false});
 files.push(file("checked_contract_source_graph.json",report.to_string()));Ok((files,report))
}
