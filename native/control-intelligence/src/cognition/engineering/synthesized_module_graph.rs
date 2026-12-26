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
fn local(body:&Value,defs:&BTreeMap<String,Value>,all:&BTreeSet<String>)->Result<(BTreeMap<String,Value>,BTreeSet<String>),String>{
 let mut available=defs.clone();for n in all{available.insert(n.clone(),json!({"parameters":["argument"],"body":{"op":"var","name":"argument"}}));}
 let f=closure(body,&available)?;let d=f.keys().filter(|n|all.contains(*n)).cloned().collect();Ok((f,d))
}
/// Source partition is derived before any independent acceptance is opened.
/// Only pure public record synthesis with at least two nontrivial role bodies
/// or one genuinely shared closed calculation is admitted.
pub(super) fn derive(p:&Value,fit:&[Example],objective:&str,b:&mut Budget,c:&AtomicBool)->Result<Option<(Vec<Value>,Value)>,String>{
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
  let text=source_module(&s.body,&f,&dependencies)?;
  files.push(file(&format!("{}.py",s.name),text));
  // Infer exact observed return type from the real dependency-connected
  // native procedure, not from its role label or independent holdout.
  let actual=program(s.body.clone(),&closure(&s.body,&global)?);
  let mut returns=vec![];for row in fit{returns.push(b.run(&actual,&row.input,c)?["output"].clone());}
  interfaces.push(json!({"module":s.name,"roleEvidence":s.role,"typedObservedInput":shape(&fit.iter().map(|e|e.input.clone()).collect::<Vec<_>>()),"actualNativeInputAndForwardingPaths":projected_paths(&actual)?,"typedObservedOutput":shape(&returns),"calls":dependencies,"frozenNativeProcedureDigest":digest("control.source-module-procedure",&actual)?,"independentComponentEvaluationEstablished":false}));
 }
 let (f,deps)=local(&coord,&defs,&names)?;
 files.push(file("source_program.py",source_module(&coord,&f,&deps)?));
 let report=json!({"schema":"asterion.control.synthesized-source-module-graph/1","originalObjectiveSha256":asterion_store::persistence::hash(objective.as_bytes()),"originalSynthesizedProgramDigest":digest("control.target-source-program",p)?,"moduleReassembledNativeProgramDigest":digest("control.target-source-program",&rewritten)?,"moduleReassembledNativeProgram":rewritten,"modules":interfaces,"entryModule":"source_program","entryDependencies":deps,"actualExtractedClosedProducerCount":shared_count,"actualIndependentOutputRoleProcedureCount":role_count,"fullNativeFitReplays":full_replays,"independentEvidenceUsedForPartition":false,"actualGeneratedModuleExecutionEstablished":false,"sourceBodyEmittedDirectlyFromSynthesizedIR":true,"applicationTemplateUsed":false,"boundaryAbi":"same original typed public input record, with exact transitive projection inventory; in-process function call, no process or external effects"});
 files.push(file("source_module_graph.json",report.to_string()));
 Ok(Some((files,report)))
}
