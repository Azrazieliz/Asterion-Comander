//! Lower arbitrary frozen native callable graphs into source modules. Preserve
//! the original implicit root input explicitly across module boundaries. A
//! strongly connected set of selected callables becomes one local module,
//! retaining recursive calls rather than creating circular source imports.
use super::*;

#[derive(Clone)]
struct Group{name:String,members:BTreeSet<String>}
fn reachable(start:&str,defs:&BTreeMap<String,Value>)->Result<BTreeSet<String>,String>{let f=defs.get(start).ok_or("E_INTEGRITY: original selected callable missing")?;Ok(closure(&f["body"],defs)?.into_keys().collect())}
fn groups(selected:&BTreeSet<String>,defs:&BTreeMap<String,Value>)->Result<Vec<Group>,String>{
 let reach=selected.iter().map(|n|Ok((n.clone(),reachable(n,defs)?))).collect::<Result<BTreeMap<_,_>,String>>()?;
 let mut remaining=selected.clone();let mut result=vec![];while let Some(n)=remaining.pop_first(){let members=remaining.iter().filter(|x|reach[&n].contains(*x)&&reach[*x].contains(&n)).cloned().chain(std::iter::once(n.clone())).collect::<BTreeSet<_>>();for m in &members{remaining.remove(m);}result.push(Group{name:format!("native_scope_{}",result.len()),members});}Ok(result)
}
fn input(path:&str,inside:bool)->Value{json!({"op":"input","path":if inside{format!("/context{path}")}else{path.to_owned()}})}
fn rewrite(v:&Value,inside:bool,owner:Option<usize>,membership:&BTreeMap<String,usize>,ports:&[String])->Result<Value,String>{
 if v["op"]=="const"{return Ok(v.clone());}
 if v["op"]=="input"{return Ok(input(v["path"].as_str().unwrap_or(""),inside));}
 if v["op"]=="call"{let name=v["name"].as_str().ok_or("E_TYPE: actual scoped callable")?;let args=v["args"].as_array().ok_or("E_TYPE: actual scoped operands")?.iter().map(|x|rewrite(x,inside,owner,membership,ports)).collect::<Result<Vec<_>,_>>()?;
  if let Some(i)=membership.get(name).filter(|i|Some(**i)!=owner){return Ok(json!({"op":"call","name":ports[*i],"args":[{"op":"record","fields":{"context":input("",inside),"entry":{"op":"const","value":name},"arguments":{"op":"array","items":args}}}]}));}
  let mut out=v.clone();out["args"]=json!(args);return Ok(out);
 }
 Ok(match v{Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|Ok((k.clone(),rewrite(x,inside,owner,membership,ports)?))).collect::<Result<serde_json::Map<String,Value>,String>>()?),Value::Array(a)=>Value::Array(a.iter().map(|x|rewrite(x,inside,owner,membership,ports)).collect::<Result<Vec<_>,_>>()?),_=>v.clone()})
}
fn available(defs:&BTreeMap<String,Value>,owner:Option<usize>,membership:&BTreeMap<String,usize>,ports:&[String])->Result<BTreeMap<String,Value>,String>{
 let mut out=BTreeMap::new();for(name,f)in defs{if membership.get(name).is_some_and(|i|Some(*i)!=owner){continue;}let mut f=f.clone();f["body"]=rewrite(&f["body"],owner.is_some(),owner,membership,ports)?;out.insert(name.clone(),f);}
 for(i,port)in ports.iter().enumerate(){if Some(i)!=owner{out.insert(port.clone(),json!({"parameters":["packet"],"body":{"op":"var","name":"packet"}}));}}
 Ok(out)
}
fn entry_body(group:&Group,defs:&BTreeMap<String,Value>)->Result<Value,String>{
 let mut entries=vec![];for n in &group.members{let params=defs[n]["parameters"].as_array().ok_or("E_TYPE: actual grouped native signature")?;let args=(0..params.len()).map(|i|json!({"op":"input","path":format!("/arguments/{i}")})).collect::<Vec<_>>();entries.push((n,json!({"op":"call","name":n,"args":args})));}
 let (_,mut body)=entries.pop().ok_or("E_INTEGRITY: empty native callable group")?;for(n,call)in entries.into_iter().rev(){body=json!({"op":"if","condition":{"op":"compare","operator":"eq","args":[{"op":"input","path":"/entry"},{"op":"const","value":n}]},"then":call,"else":body});}Ok(body)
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
 let mut linked=BTreeMap::<String,Value>::new();let mut roots=BTreeMap::<String,String>::new();let mut pending=parts.keys().cloned().collect::<BTreeSet<_>>();
 while !pending.is_empty(){let Some(name)=pending.iter().find(|n|parts[*n].1.values().all(|d|roots.contains_key(d))).cloned()else{return Err("E_INTEGRITY: native local reassembly dependency cycle".into());};pending.remove(&name);let (p,ports)=&parts[&name];let(mut functions,root)=mechanism_linker::link(p,&format!("actual-scoped-module-reassembly:{name}"))?;let prefix=root.strip_suffix("_root").ok_or("E_INTEGRITY: actual module linker namespace")?;
 for(i,original)in p["functions"].as_object().ok_or("E_SCOPE: actual local function definitions")?.keys().enumerate(){if let Some(dep)=ports.get(original){let name=format!("{prefix}_f{i}");let f=functions.get_mut(&name).ok_or("E_INTEGRITY: actual linked port definition")?;let param=f["parameters"][0].as_str().ok_or("E_INTEGRITY: exact native port packet parameter")?.to_owned();f["body"]=json!({"op":"call","name":roots[dep],"args":[{"op":"var","name":param}]});}}
 for(k,v)in functions{if linked.insert(k,v).is_some(){return Err("E_INTEGRITY: actual native module link collision".into());}}roots.insert(name,root);
 }let root=roots.get("source_program").ok_or("E_INTEGRITY: actual public module root")?;let p=program(json!({"op":"call","name":root,"args":[{"op":"input","path":""}]}),&linked);analysis::pure_closed(&p)?;Ok(p)
}
pub(super) fn lower(p:&Value,modules:&[String],target:&str,objective:&str)->Result<(Vec<Value>,Value),String>{
 analysis::pure_closed(p)?;if !(2..=24).contains(&modules.len()){return Err("E_SCOPE: native callable architecture extent".into());}let selected=modules.iter().cloned().collect::<BTreeSet<_>>();if selected.len()!=modules.len(){return Err("E_INTEGRITY: duplicate source architecture callable".into());}
 let defs=p["functions"].as_object().ok_or("E_SCOPE: frozen callable inventory")?.iter().map(|(k,v)|(k.clone(),v.clone())).collect::<BTreeMap<_,_>>();let reached=closure(&p["body"],&defs)?;if selected.iter().any(|n|!reached.contains_key(n)){return Err("E_SCOPE: selected architectural callable is unreachable from actual public program".into());}
 let groups=groups(&selected,&defs)?;let membership=groups.iter().enumerate().flat_map(|(i,g)|g.members.iter().map(move |n|(n.clone(),i))).collect::<BTreeMap<_,_>>();let mut prefix="native_scope_port_".to_owned();while defs.keys().any(|n|n.starts_with(&prefix)){prefix.push('_');}let ports=(0..groups.len()).map(|i|format!("{prefix}{i}")).collect::<Vec<_>>();
 let mut reports=vec![];let mut files=vec![];let mut parts=BTreeMap::new();let mut graph=BTreeMap::<String,BTreeSet<String>>::new();for(i,g)in groups.iter().enumerate(){let body=entry_body(g,&defs)?;let avail=available(&defs,Some(i),&membership,&ports)?;let(local_defs,deps,targets)=local(&body,&avail,&ports,&groups)?;graph.insert(g.name.clone(),deps.clone());parts.insert(g.name.clone(),(program(body.clone(),&local_defs),targets.clone()));files.push(emit(target,&g.name,&body,&local_defs,&targets,&[],false)?);reports.push(json!({"module":g.name,"originalCallableIdentities":g.members,"actualOriginalNativeRoleDefinitions":g.members.iter().map(|n|(n,&defs[n])).collect::<BTreeMap<_,_>>(),"actualStaticModuleDependencies":deps,"actualNativeRoleClosureDigest":digest("control.scoped-native-source-module",&program(body,&local_defs))?,"actualFunctionInputABI":"context, exact original callable identity, ordered original lexical argument values","recursiveStronglyConnectedCallablesRetainedLocally":g.members.len()>1,"actualTargetModuleHostExecuted":false}));}
 // A cross-module cycle would require an incomplete SCC and is an integrity
 // error, not a reason to silently change the original recursion.
 for n in graph.keys(){let mut todo=graph[n].clone();let mut seen=BTreeSet::new();while let Some(dep)=todo.pop_first(){if &dep==n{return Err("E_INTEGRITY: incomplete native module recursion closure".into());}if seen.insert(dep.clone()){todo.extend(graph.get(&dep).ok_or("E_INTEGRITY: missing native module")?.iter().cloned());}}}
 let body=rewrite(&p["body"],false,None,&membership,&ports)?;let avail=available(&defs,None,&membership,&ports)?;let(local_defs,deps,targets)=local(&body,&avail,&ports,&groups)?;let root_modules=groups.iter().map(|g|g.name.clone()).collect::<Vec<_>>();files.push(emit(target,"source_program",&body,&local_defs,&targets,&root_modules,true)?);parts.insert("source_program".into(),(program(body.clone(),&local_defs),targets));let reassembled=reassemble(&parts)?;let descriptor=toolchain(target,&mut files)?;
 let report=json!({"schema":"asterion.control.checked-source-contract-module-graph/1","originalObjectiveSha256":asterion_store::persistence::hash(objective.as_bytes()),"frozenCheckedSourceProgramDigest":digest("control.target-source-program",p)?,"actualComponentModules":reports,"actualPublicCoordinatorDependencies":deps,"actualPublicCoordinatorRole":"actual frozen public native program with scope-preserving module call packet conversion","actualFrozenPublicCoordinatorProgram":p["body"],"actualLoweredPublicCoordinatorProgram":body,"actualReassembledNativeModuleProgramDigest":digest("control.target-source-program",&reassembled)?,"actualReassembledNativeModuleProgram":reassembled,"actualNativeReassembledBehaviorIndependentlyEstablished":false,"actualSelectedCallableCount":selected.len(),"actualStronglyConnectedSourceModuleCount":groups.len(),"actualOriginalRootInputPreservedAcrossBoundaries":true,"entryModule":"source_program","targetLanguage":target,"actualTargetToolchainDescriptor":descriptor,"boundaryRuntimeAbi":target_abi(target),"actualGeneratedModuleExecutionEstablished":false,"sourceBodyEmittedDirectlyFromSynthesizedIR":true,"applicationTemplateUsed":false,"externalEffectsAuthorized":false});
 files.push(file("checked_contract_source_graph.json",report.to_string()));Ok((files,report))
}
