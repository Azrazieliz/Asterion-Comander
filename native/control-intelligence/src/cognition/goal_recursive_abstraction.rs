//! Acquire complete recursive native callable graphs from original source.
//! A function name is not an algorithm. Canonical recursive edges, lexical
//! identity, data flow and shared captured operand identity survive; original
//! source names, literal values and global input paths become typed holes.
//! This is static source abstraction, never an independent behavioral result.
use super::{engineering,sha,esc,concrete};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
type R<T>=Result<T,String>;
pub(super) struct Recursive{pub template:Value,pub functions:Value,pub witness:Value,pub kind:String,pub operations:usize,pub holes:usize}
fn typ(v:&Value)->&'static str{match v{Value::Null=>"null",Value::Bool(_)=>"boolean",Value::Number(n)if n.is_i64()||n.is_u64()=>"integer",Value::Number(_)=>"number",Value::String(_)=>"string",Value::Array(_)=>"array",Value::Object(_)=>"object"}}
fn variable(n:&str)->Value{json!({"op":"var","name":n})}
fn hole(n:&str,t:&str)->Value{json!({"$hole":n,"type":t,"bind":{}})}
fn nominal(n:&str)->bool{n=="any"||concrete(n)}
struct Lift<'a>{program:&'a Value,input_types:&'a Value,names:BTreeMap<String,usize>,queue:Vec<String>,functions:BTreeMap<String,Value>,captures:BTreeMap<String,usize>,types:Vec<String>,edges:Vec<BTreeSet<usize>>,owner:usize,next_var:usize,operations:usize}
impl Lift<'_>{
 fn callable(&mut self,original:&str)->Option<usize>{if !self.program["functions"][original].is_object(){return None;}if let Some(i)=self.names.get(original){return Some(*i);}let i=self.queue.len();self.queue.push(original.into());self.names.insert(original.into(),i);self.edges.push(BTreeSet::new());Some(i)}
 fn capture(&mut self,identity:Value,kind:&str)->Option<Value>{if !nominal(kind){return None;}let key=json!([identity,kind]).to_string();let n=if let Some(i)=self.captures.get(&key){*i}else{let i=self.types.len();self.types.push(kind.into());self.captures.insert(key,i);i};Some(variable(&format!("capture_{n}")))}
 fn literal(&mut self,v:&Value)->Option<Value>{self.capture(json!(["literal",v]),typ(v))}
 fn binder(&mut self,env:&mut BTreeMap<String,String>,original:&str)->String{let name=format!("local_{}",self.next_var);self.next_var+=1;env.insert(original.into(),name.clone());name}
 fn container(&mut self,v:&Value,env:&BTreeMap<String,String>)->Option<Value>{match v{Value::Array(a)=>Some(json!(a.iter().map(|x|self.container(x,env)).collect::<Option<Vec<_>>>()?)),Value::Object(o)if o.contains_key("op")=>self.expr(v,env),_=>None}}
 fn expr(&mut self,v:&Value,env:&BTreeMap<String,String>)->Option<Value>{
  let op=v["op"].as_str()?;self.operations+=1;
  match op{
   "const"=>self.literal(v.get("value")?),
   "input"=>{let path=v["path"].as_str().unwrap_or("");let kind=self.input_types.get(path)?.as_str()?;self.capture(json!(["source-input",path]),kind)},
   "var"=>Some(variable(env.get(v["name"].as_str()?)?)),
   "call"=>{let target=self.callable(v["name"].as_str()?)?;self.edges[self.owner].insert(target);let args=v["args"].as_array()?.iter().map(|a|self.expr(a,env)).collect::<Option<Vec<_>>>()?;Some(json!({"op":"call","name":format!("function_{target}"),"args":args}))},
   "get"=>{let value=self.expr(&v["value"],env)?;let path=if let Some(p)=v["path"].as_str(){self.capture(json!(["source-json-pointer",p]),"string")?}else{self.expr(&v["path"],env)?};let mut out=json!({"op":"get","value":value,"path":path});if let Some(default)=v.get("default"){out["default"]=self.expr(default,env)?;}Some(out)},
   "record"=>{let mut items=Vec::new();for(k,x)in v["fields"].as_object()?{let key=self.capture(json!(["source-record-key",k]),"string")?;let value=self.expr(x,env)?;items.push(json!({"op":"array","items":[key,value]}));}Some(json!({"op":"object","entries":{"op":"array","items":items}}))},
   "let"=>{let mut local=env.clone();let mut bindings=Vec::new();for b in v["bindings"].as_array()?{let value=self.expr(&b["value"],&local)?;let name=self.binder(&mut local,b["name"].as_str()?);bindings.push(json!({"name":name,"value":value}));}Some(json!({"op":"let","bindings":bindings,"body":self.expr(&v["body"],&local)?}))},
   "map"|"filter"|"fold"|"group"|"sort"|"unique"|"iterate"=>{
    let mut local=env.clone();let mut out=json!({"op":op});
    if op=="iterate"{let state=v["stateName"].as_str().unwrap_or("state");let index=v["indexName"].as_str().unwrap_or("iteration");if state.is_empty()||index.is_empty()||state==index{return None;}for field in ["initial","maximum"]{out[field]=self.expr(&v[field],env)?;}
     for (field,default)in [("stateName","state"),("indexName","iteration")]{out[field]=json!(self.binder(&mut local,v[field].as_str().unwrap_or(default)));}
     for field in ["condition","body"]{out[field]=self.expr(&v[field],&local)?;}
    }else{
     out["value"]=self.expr(&v["value"],env)?;
     if op=="group"&&v["itemName"].as_str().unwrap_or("item")==v["indexName"].as_str().unwrap_or("index"){return None;}
     if matches!(op,"sort"|"unique"){local.insert("item".into(),"item".into());}
     else{for (field,default)in [("itemName","item"),("indexName","index")]{out[field]=json!(self.binder(&mut local,v[field].as_str().unwrap_or(default)));}}
     if op=="fold"{out["initial"]=self.expr(&v["initial"],env)?;out["accumulatorName"]=json!(self.binder(&mut local,v["accumulatorName"].as_str().unwrap_or("acc")));}
     let code=if matches!(op,"group"|"sort"|"unique"){"key"}else{"body"};if let Some(x)=v.get(code){out[code]=self.expr(x,&local)?;}
    }
    for(k,x)in v.as_object()?{if out.get(k).is_some(){continue;}if x.is_boolean()||matches!(k.as_str(),"order"|"numeric")&&x.is_string(){out[k]=x.clone();}else{return None;}}
    Some(out)
   },
   // Match patterns, free source-specific opaque scalars, host effects,
   // random state and error identifiers are not reproducible pure captures.
   "match"|"random"|"attempt"=>None,
   _=>{let mut out=serde_json::Map::new();for(k,x)in v.as_object()?{if k=="op"||x.is_boolean()||matches!(k.as_str(),"operator"|"numeric"|"order")&&x.is_string(){out.insert(k.clone(),x.clone());}else{out.insert(k.clone(),self.container(x,env)?);}}Some(Value::Object(out))}
  }
 }
 fn close(&mut self,root:&str)->Option<()>{
  self.callable(root)?;let mut at=0;while let Some(original)=self.queue.get(at).cloned(){self.owner=at;let f=self.program["functions"][&original].clone();let mut env=BTreeMap::new();let params=f["parameters"].as_array()?.iter().enumerate().map(|(i,p)|{let name=format!("parameter_{i}");env.insert(p.as_str()?.into(),name.clone());Some(json!(name))}).collect::<Option<Vec<_>>>()?;let body=self.expr(&f["body"],&env)?;self.functions.insert(format!("function_{at}"),json!({"parameters":params,"body":body}));at+=1;}
  // Every original call uses its caller's evaluated captured immutable
  // values. No additional recursive evaluation or source lookup is hidden.
  fn extend(v:&mut Value,captures:usize)->Option<()>{if v["op"]=="const"{return Some(());}if v["op"]=="call"{let args=v["args"].as_array_mut()?;args.extend((0..captures).map(|i|variable(&format!("capture_{i}"))));}
   match v{Value::Array(a)=>for x in a{extend(x,captures)?;},Value::Object(o)=>for x in o.values_mut(){extend(x,captures)?;},_=>{}}Some(())}
  for f in self.functions.values_mut(){f["parameters"].as_array_mut()?.extend((0..self.types.len()).map(|i|json!(format!("capture_{i}"))));extend(&mut f["body"],self.types.len())?;}
  Some(())
 }
 fn cyclic(&self)->bool{let mut incoming=vec![0usize;self.edges.len()];for edges in &self.edges{for &to in edges{incoming[to]+=1;}}let mut ready=incoming.iter().enumerate().filter(|(_,n)|**n==0).map(|(i,_)|i).collect::<Vec<_>>();let mut count=0;while let Some(i)=ready.pop(){count+=1;for &to in &self.edges[i]{incoming[to]-=1;if incoming[to]==0{ready.push(to);}}}count<self.edges.len()}
}
fn native_calls(v:&Value,out:&mut BTreeSet<String>){if v["op"]=="const"{return;}if v["op"]=="call"{out.extend(v["name"].as_str().map(str::to_owned));}match v{Value::Array(a)=>for x in a{native_calls(x,out);},Value::Object(o)=>for x in o.values(){native_calls(x,out);},_=>{}}}
pub(super) fn reachable_functions(program:&Value)->BTreeSet<String>{
 let mut todo=BTreeSet::new();let mut seen=BTreeSet::new();native_calls(&program["body"],&mut todo);while let Some(k)=todo.pop_first(){if !seen.insert(k.clone()){continue;}if let Some(f)=program["functions"].get(&k){native_calls(&f["body"],&mut todo);}}seen
}
fn recursive_graph(rows:&BTreeMap<String,Value>)->bool{
 let mut all=BTreeMap::<String,BTreeSet<String>>::new();for(k,v)in rows{let mut edges=BTreeSet::new();native_calls(&v["body"],&mut edges);if edges.iter().any(|e|!rows.contains_key(e)){return false;}all.insert(k.clone(),edges);}
 let mut todo=BTreeSet::from(["function_0".to_owned()]);let mut seen=BTreeSet::new();while let Some(k)=todo.pop_first(){if !seen.insert(k.clone()){continue;}let Some(edges)=all.get(&k)else{return false;};todo.extend(edges.iter().cloned());}
 if seen.len()!=rows.len(){return false;}let mut incoming=rows.keys().map(|k|(k.clone(),0usize)).collect::<BTreeMap<_,_>>();for edges in all.values(){for k in edges{*incoming.get_mut(k).unwrap()+=1;}}
 let mut ready=incoming.iter().filter(|(_,n)|**n==0).map(|(k,_)|k.clone()).collect::<Vec<_>>();let mut count=0;while let Some(k)=ready.pop(){count+=1;for to in &all[&k]{let n=incoming.get_mut(to).unwrap();*n-=1;if *n==0{ready.push(to.clone());}}}count<rows.len()
}
/// The exact original source call-site carries the entry signature; every
/// reachable original callable is included, including mutual recursion.
pub(super) fn acquire(program:&Value,input_types:&Value,nodes:&BTreeMap<String,Value>,path:&str)->R<Option<Recursive>>{
 let Some(call)=program.pointer(path)else{return Ok(None);};if call["op"]!="call"{return Ok(None);}let Some(root)=call["name"].as_str()else{return Ok(None);};let Some(args)=call["args"].as_array()else{return Ok(None);};
 let Some(kind)=nodes.get(path).and_then(|n|n["resultType"].as_str()).filter(|t|nominal(t))else{return Ok(None);};
 let Some(argument_types)=(0..args.len()).map(|i|nodes.get(&format!("{path}/args/{i}")).and_then(|n|n["resultType"].as_str()).filter(|t|nominal(t)).map(str::to_owned)).collect::<Option<Vec<_>>>()else{return Ok(None);};
 let mut lift=Lift{program,input_types,names:BTreeMap::new(),queue:Vec::new(),functions:BTreeMap::new(),captures:BTreeMap::new(),types:Vec::new(),edges:Vec::new(),owner:0,next_var:0,operations:0};
 if lift.close(root).is_none()||!lift.cyclic(){return Ok(None);}let mut operands=argument_types;operands.extend(lift.types.iter().cloned());if operands.is_empty(){return Ok(None);}
 let graph=sha(&json!([lift.functions,operands,kind]).to_string());let prefix=format!("recursive_{}",&graph[..24]);
 fn rename(v:&mut Value,prefix:&str){if v["op"]=="call"{if let Some(name)=v["name"].as_str(){v["name"]=json!(format!("{prefix}_{name}"));}}match v{Value::Array(a)=>for x in a{rename(x,prefix);},Value::Object(o)=>for x in o.values_mut(){rename(x,prefix);},_=>{}}}
 let functions=lift.functions.into_iter().map(|(k,mut f)|{rename(&mut f,prefix.as_str());(format!("{prefix}_{k}"),f)}).collect::<BTreeMap<_,_>>();
 let entry=format!("{prefix}_function_0");let template=json!({"op":"call","name":entry,"args":operands.iter().enumerate().map(|(i,t)|hole(&format!("operand_{i}"),t)).collect::<Vec<_>>()});let functions=json!(functions);
 if !valid(&template,&functions,kind)?{return Ok(None);}
 let original=lift.queue.iter().map(|k|json!({"originalFunctionPointer":format!("/functions/{}",esc(k)),"originalFunctionDigest":sha(&program["functions"][k].to_string())})).collect::<Vec<_>>();
 let witness=json!({"actualOriginalRecursiveCallableGraph":original,"actualOriginalRecursiveCallGraphDigest":sha(&json!([lift.edges,lift.queue]).to_string()),"actualRecursiveClosureDigest":sha(&functions.to_string()),"actualRecursiveEntryTypeContract":operands,"actualRecursiveGraphAlphaNormalized":true,"actualOriginalCallableNamesOrLiteralValuesRetainedInTemplate":false,"actualOriginalCapturedOperandCount":lift.types.len(),"actualOriginalRecursiveEdgeClosure":true,"actualStaticSourceAbstractionOnly":true});
 Ok(Some(Recursive{template,functions,witness,kind:kind.into(),operations:lift.operations,holes:operands.len()}))
}
pub(super) fn is_template(template:&Value)->bool{template["op"]=="call"&&template["name"].as_str().is_some_and(|s|s.starts_with("recursive_")&&s.ends_with("_function_0"))}
pub(super) fn valid(template:&Value,functions:&Value,kind:&str)->R<bool>{
 let Some(rows)=functions.as_object().filter(|x|!x.is_empty())else{return Ok(false);};let Some(entry)=template["name"].as_str()else{return Ok(false);};if template["op"]!="call"||!rows.contains_key(entry){return Ok(false);}
 let Some(args)=template["args"].as_array()else{return Ok(false);};if args.len()!=rows[entry]["parameters"].as_array().map_or(usize::MAX,Vec::len)||args.iter().enumerate().any(|(i,v)|v["$hole"]!=format!("operand_{i}")||!v["type"].as_str().is_some_and(nominal)||!v["bind"].as_object().is_some_and(|x|x.is_empty())){return Ok(false);}
 let Some(prefix)=entry.strip_suffix("_function_0")else{return Ok(false);};let Some(pin)=prefix.strip_prefix("recursive_").filter(|p|p.len()==24)else{return Ok(false);};if !nominal(kind){return Ok(false);}
 fn unpack(v:&mut Value,prefix:&str)->Option<()>{if matches!(v["op"].as_str(),Some("const"|"input"|"random")){return None;}if v["op"]=="call"{let name=v["name"].as_str()?.strip_prefix(prefix)?.to_owned();if !name.starts_with("function_"){return None;}v["name"]=json!(name);}match v{Value::Array(a)=>for x in a{unpack(x,prefix)?;},Value::Object(o)=>for x in o.values_mut(){unpack(x,prefix)?;},_=>{}}Some(())}
 let namespace=format!("{prefix}_");let mut canonical=BTreeMap::new();for(k,v)in rows{let Some(name)=k.strip_prefix(&namespace)else{return Ok(false);};let mut value=v.clone();if unpack(&mut value,&namespace).is_none(){return Ok(false);}canonical.insert(name.to_owned(),value);}
 let types=args.iter().filter_map(|v|v["type"].as_str()).collect::<Vec<_>>();if !recursive_graph(&canonical)||!sha(&json!([canonical,types,kind]).to_string()).starts_with(pin){return Ok(false);}
 let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,"body":{"op":"call","name":entry,"args":(0..args.len()).map(|i|json!({"op":"input","path":format!("/operand_{i}")})).collect::<Vec<_>>()}});
 Ok(engineering::validate_owned_execution(&program).is_ok())
}
/// Selected source must actually use the exact retained recursive closure,
/// not just carry unused functions emitted with the full grammar inventory.
pub(super) fn used(program:&Value,template:&Value,functions:&Value)->bool{
 let Some(entry)=template["name"].as_str()else{return false;};let Some(rows)=functions.as_object()else{return false;};if rows.iter().any(|(k,v)|program["functions"].get(k)!=Some(v)){return false;}
 reachable_functions(program).contains(entry)
}
