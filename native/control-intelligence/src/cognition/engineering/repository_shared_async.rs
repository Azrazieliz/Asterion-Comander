//! Source-defined asynchronous object protocols. Generated adapters retain
//! real original receiver handles, argument bindings and the same execution
//! world cell; coroutine creation does not execute the method body. A
//! method's actual source receipt is consumed when its coroutine completes.
use super::*;
pub(super) fn adapter_symbol(symbol:&str)->String{format!("{symbol}__async_value")}
pub(super) fn world_ref(slot:&str)->String{format!("__asterion_owned_virtual_source_world_ref({slot})")}
fn asynchronous_clause(v:&Value)->bool{v["is_async"]==true||v["is_async"].as_i64().is_some_and(|n|n!=0)}
pub(super) fn asynchronous_comprehension(v:&Value)->bool{if v["generators"].as_array().into_iter().flatten().any(asynchronous_clause){return true;}let mut await_seen=false;walk(v,&mut |node|await_seen|=k(node)=="Await");await_seen}
pub(super) fn generator_body(definition:&Value)->bool{
 fn scan(v:&Value)->bool{if matches!(k(v),"FunctionDef"|"AsyncFunctionDef"|"Lambda"|"ClassDef"){return false;}if matches!(k(v),"Yield"|"YieldFrom"){return true;}match v{Value::Array(a)=>a.iter().any(scan),Value::Object(o)=>o.values().any(scan),_=>false}}
 scan(&definition["body"])
}
pub(super) fn call_role(definition:&Value,result:Role)->Role{if k(definition)=="AsyncFunctionDef"{if generator_body(definition){Role::AsyncIterator(Box::new(result))}else{Role::Awaitable(Box::new(result))}}else if generator_body(definition){Role::SyncIterator(Box::new(result))}else{result}}
pub(super) fn parent_trace(source:&str,symbol:&str)->String{fresh(source,&format!("identity_parent_trace_{symbol}"))}
pub(super) fn finalize_generator_method(lower:&mut IdentityLower<'_>,method:&Method,lines:&mut Vec<String>)->R<()>{
 let done=lower.fresh("source_async_generator_trace_done");let error=lower.fresh("source_async_generator_exception");let receipt=lower.fresh("source_async_generator_receipt");
 IdentityLower::line(lines,1,&format!("{done} = False"));IdentityLower::line(lines,1,"try:");IdentityLower::line(lines,2,"try:");lower.block(&method.definition["body"],3,lines)?;
 IdentityLower::line(lines,2,&format!("except BaseException as {error}:"));IdentityLower::line(lines,3,&format!("{done} = True"));
 let failed=shared_resources::heap_primitive("shared_failure",&[lower.heap.clone(),"[]".into(),format!("{error}['$python-projected-exception-value']"),"None".into(),lower.trace_entry.clone()]);
 IdentityLower::line(lines,3,&format!("{receipt} = {failed}"));IdentityLower::line(lines,3,&format!("{} = {} + {receipt}['trace']",lower.trace,lower.trace));IdentityLower::line(lines,3,"raise");
 IdentityLower::line(lines,1,"finally:");IdentityLower::line(lines,2,&format!("if not {done}:"));
 let complete=shared_resources::heap_primitive("shared_return",&[lower.heap.clone(),"[]".into(),"None".into(),"None".into(),lower.trace_entry.clone()]);
 IdentityLower::line(lines,3,&format!("{receipt} = {complete}"));IdentityLower::line(lines,3,&format!("{} = {} + {receipt}['trace']",lower.trace,lower.trace));Ok(())
}
fn forwarding(definition:&Value,skip:usize)->Vec<String>{let args=&definition["args"];let mut result=args["posonlyargs"].as_array().into_iter().flatten().chain(args["args"].as_array().into_iter().flatten()).skip(skip).filter_map(|a|a["arg"].as_str().map(str::to_owned)).collect::<Vec<_>>();result.extend(args["kwonlyargs"].as_array().into_iter().flatten().filter_map(|a|a["arg"].as_str().map(|n|format!("{n}={n}"))));result}
fn append_adapter(lines:&mut Vec<String>,symbol:&str,heap:&str,receiver:Option<&str>,rest:&str,definition:&Value,source:&str){
 let parent=parent_trace(source,symbol);let receipt=fresh(source,&format!("identity_async_receipt_{symbol}"));let error=fresh(source,&format!("identity_async_error_{symbol}"));
 let mut signature=vec![heap.into(),parent.clone()];if let Some(receiver)=receiver{signature.push(receiver.into());}if !rest.is_empty(){signature.push(rest.into());}
 let mut args=vec![world_ref(heap)];if let Some(receiver)=receiver{args.push(receiver.into());}args.extend(forwarding(definition,usize::from(receiver.is_some())));
 lines.push(String::new());lines.push(format!("async def {}({}):",adapter_symbol(symbol),signature.join(", ")));
 IdentityLower::line(lines,1,&format!("{receipt} = await {symbol}({})",args.join(", ")));
 IdentityLower::line(lines,1,&format!("{parent} = {parent} + {receipt}['trace']"));
 IdentityLower::line(lines,1,&format!("if {receipt}.get('exception', None) is not None:"));IdentityLower::line(lines,2,&format!("{error} = {{'$python-projected-exception-value': {receipt}['exception']}}"));IdentityLower::line(lines,2,&format!("raise {error}"));
 IdentityLower::line(lines,1,&format!("return {receipt}['result']"));
}
pub(super) fn append_method_adapter(lines:&mut Vec<String>,symbol:&str,heap:&str,receiver:&str,method:&Method,source:&str){append_adapter(lines,symbol,heap,Some(receiver),&method.signature,&method.definition,source)}
pub(super) fn append_root_adapter(lines:&mut Vec<String>,symbol:&str,heap:&str,root:&Root,source:&str){append_adapter(lines,symbol,heap,None,&root.signature,&root.definition,source)}
impl IdentityLower<'_>{
 pub(super) fn shared_async_comprehension(&mut self,node:&Value,pre:&mut Vec<String>)->R<String>{
  let clauses=node["generators"].as_array().filter(|a|!a.is_empty()).ok_or("E_SYNTAX: original shared async comprehension clauses")?;
  let source=&clauses[0]["iter"];let role=self.role(source);let value=self.materialize(source,pre)?;
  let (value,role)=if asynchronous_clause(&clauses[0]){self.prepare_comprehension_iterator(value,role,pre)?}else{self.prepare_sync_comprehension_iterator(value,role,pre)?};
  let first=self.fresh("source_async_comprehension_iter");let function=self.fresh("source_async_comprehension_frame");let result=self.fresh("source_async_comprehension_result");
  let asynchronous=asynchronous_comprehension(node);let mut nested=vec![format!("{}def {function}({first}):",if asynchronous{"async "}else{""}),format!("    nonlocal {}, {}",self.heap,self.trace)];
  let lazy=k(node)=="GeneratorExp";if !lazy{Self::line(&mut nested,1,&format!("{result} = {}",if k(node)=="DictComp"{"{}"}else{"[]"}));}
  let prior=self.env.clone();let paths=self.resource_paths.clone();let calls=self.callables.clone();let mutable=self.mutable_locals.clone();
  self.shared_comprehension_level(node,clauses,Some((first,role)),&result,1,&mut nested)?;
  self.env=prior;self.resource_paths=paths;self.callables=calls;self.mutable_locals=mutable;
  if !lazy{Self::line(&mut nested,1,&format!("return {result}"));}
  pre.extend(nested);Ok(if lazy||!asynchronous{format!("{function}({value})")}else{format!("await {function}({value})")})
 }
 fn prepare_comprehension_iterator(&mut self,value:String,role:Role,pre:&mut Vec<String>)->R<(String,Role)>{
  if let Some(class)=role.instance().cloned(){if !self.has_receiver_method(&class,"__aiter__",false){return Err("E_SCOPE: original async comprehension class has no __aiter__".into());}let iterator=self.invoke(&class,"__aiter__",Some(&value),vec![],pre)?;let result=self.fresh("prepared_class_async_iterator");pre.push(format!("{result} = {iterator}"));let role=self.declared_method(&class,"__aiter__").map(|(_,m)|call_role(&m.definition,self.roles.result(&class,"__aiter__"))).unwrap_or(Role::Unknown);if matches!(role,Role::Awaitable(_)){return Err("E_SCOPE: original __aiter__ returned a coroutine rather than an async iterator".into());}Ok((result,role))}
  else{let result=self.fresh("prepared_native_async_iterator");pre.push(format!("{result} = aiter({value})"));Ok((result,role))}
 }
 fn prepare_sync_comprehension_iterator(&mut self,value:String,role:Role,pre:&mut Vec<String>)->R<(String,Role)>{
  if let Some(class)=role.instance().cloned(){self.prepare_class_iter(&value,&class,pre)}else{let iterator=self.fresh("prepared_sync_source_iterator");pre.push(format!("{iterator} = iter({value})"));Ok((iterator,role))}
 }
 fn shared_comprehension_level(&mut self,node:&Value,clauses:&[Value],prepared:Option<(String,Role)>,result:&str,depth:usize,lines:&mut Vec<String>)->R<()>{
  if depth>256{return Err("E_RESOURCE: original shared comprehension nesting".into());}
  let Some((clause,rest))=clauses.split_first()else{let mut pre=vec![];if k(node)=="DictComp"{let key=self.materialize(&node["key"],&mut pre)?;let value=self.materialize_shared_reference(&node["value"],&mut pre)?;for p in pre{Self::line(lines,depth,&p);}Self::line(lines,depth,&format!("{result} = {{**{result}, {key}: {value}}}"));}else{let value=self.materialize_shared_reference(&node["elt"],&mut pre)?;for p in pre{Self::line(lines,depth,&p);}Self::line(lines,depth,&if k(node)=="GeneratorExp"{format!("yield {value}")}else{format!("{result} = {result} + [{value}]")});}return Ok(());};
  let mut pre=vec![];let async_clause=asynchronous_clause(clause);let (value,role)=if let Some(pair)=prepared{pair}else{let role=self.role(&clause["iter"]);let value=self.materialize(&clause["iter"],&mut pre)?;if async_clause{self.prepare_comprehension_iterator(value,role,&mut pre)?}else{self.prepare_sync_comprehension_iterator(value,role,&mut pre)?}};
  let target=name(&clause["target"]).ok_or("E_SCOPE: source shared async comprehension target requires one original lexical name")?.to_owned();
  for p in pre{Self::line(lines,depth,&p);}let element=if async_clause{if let Some(class)=role.instance().cloned(){
   if !self.declared_method(&class,"__anext__").is_some_and(|(_,d)|k(&d.definition)=="AsyncFunctionDef"){return Err("E_SCOPE: original comprehension iterator lacks source async next protocol".into());}
   Self::line(lines,depth,"while True:");Self::line(lines,depth+1,"try:");let mut pull=vec![];let awaited=self.invoke(&class,"__anext__",Some(&value),vec![],&mut pull)?;for p in pull{Self::line(lines,depth+2,&p);}Self::line(lines,depth+2,&format!("{target} = await ({awaited})"));Self::line(lines,depth+1,"except StopAsyncIteration:");Self::line(lines,depth+2,"break");self.roles.result(&class,"__anext__")
   }else{Self::line(lines,depth,&format!("async for {target} in {value}:"));role.element()}}
   else if let Some(class)=role.instance().cloned(){
    if !self.has_receiver_method(&class,"__next__",false){return Err("E_SCOPE: original synchronous comprehension iterator lacks source next protocol".into());}
    Self::line(lines,depth,"while True:");Self::line(lines,depth+1,"try:");let mut pull=vec![];let item=self.invoke(&class,"__next__",Some(&value),vec![],&mut pull)?;for p in pull{Self::line(lines,depth+2,&p);}Self::line(lines,depth+2,&format!("{target} = {item}"));Self::line(lines,depth+1,"except StopIteration:");Self::line(lines,depth+2,"break");self.roles.result(&class,"__next__")
   }else{Self::line(lines,depth,&format!("for {target} in {value}:"));role.element()};
  self.env.insert(target,element);let mut inner_depth=depth+1;
  for filter in clause["ifs"].as_array().ok_or("E_SYNTAX: original comprehension filters")?{let mut pre=vec![];let role=self.role(filter);let value=self.materialize(filter,&mut pre)?;let condition=self.truth(&value,&role,&mut pre)?;for p in pre{Self::line(lines,inner_depth,&p);}Self::line(lines,inner_depth,&format!("if {condition}:"));inner_depth+=1;}
  self.shared_comprehension_level(node,rest,None,result,inner_depth,lines)
 }
 /// Exact special-method dispatch on the actual source class. The ordinary
 /// Python async iterator obtained from an original generator remains a
 /// native generator. A user-defined receiver invokes its actual __aiter__
 /// and asynchronous __anext__ methods once per pull.
 pub(super) fn shared_async_for(&mut self,node:&Value,depth:usize,lines:&mut Vec<String>)->R<()>{
  let source=&node["iter"];let role=self.role(source);let mut pre=vec![];let value=self.materialize(source,&mut pre)?;
  let target=name(&node["target"]).ok_or("E_SCOPE: original async object iterator target must have an independently resolved local binding")?.to_owned();
  let Some(class)=role.instance().cloned()else{
   for line in pre{Self::line(lines,depth,&line);}Self::line(lines,depth,&format!("async for {target} in {value}:"));self.env.insert(target,role.element());self.block(&node["body"],depth+1,lines)?;
   if node["orelse"].as_array().is_some_and(|a|!a.is_empty()){Self::line(lines,depth,"else:");self.block(&node["orelse"],depth+1,lines)?;}return Ok(());
  };
  if !self.has_receiver_method(&class,"__aiter__",false){return Err("E_SCOPE: original class has no source async iterator entry protocol".into());}
  if self.declared_method(&class,"__aiter__").is_some_and(|(_,d)|k(&d.definition)=="AsyncFunctionDef"&&!generator_body(&d.definition)){return Err("E_SCOPE: Python __aiter__ must return an async iterator directly".into());}
  let iterator=self.invoke(&class,"__aiter__",Some(&value),vec![],&mut pre)?;let iterator_role=self.declared_method(&class,"__aiter__").map(|(_,m)|call_role(&m.definition,self.roles.result(&class,"__aiter__"))).unwrap_or(Role::Unknown);
  if let Role::AsyncIterator(element)=iterator_role.clone(){for line in pre{Self::line(lines,depth,&line);}Self::line(lines,depth,&format!("async for {target} in {iterator}:"));self.env.insert(target,*element);self.block(&node["body"],depth+1,lines)?;if node["orelse"].as_array().is_some_and(|a|!a.is_empty()){Self::line(lines,depth,"else:");self.block(&node["orelse"],depth+1,lines)?;}return Ok(());}
  let Some(iterator_class)=iterator_role.instance().cloned()else{return Err("E_SCOPE: original __aiter__ result lacks an admitted source iterator identity".into());};
  if !self.declared_method(&iterator_class,"__anext__").is_some_and(|(_,d)|k(&d.definition)=="AsyncFunctionDef"){return Err("E_SCOPE: original iterator lacks an actual async __anext__ declaration".into());}
  let iterator_handle=self.fresh("source_async_iterator");pre.push(format!("{iterator_handle} = {iterator}"));let exhausted=self.fresh("source_async_exhausted");pre.push(format!("{exhausted} = False"));
  for l in pre{Self::line(lines,depth,&l);}Self::line(lines,depth,"while True:");Self::line(lines,depth+1,"try:");
  let mut pull=vec![];let awaitable=self.invoke(&iterator_class,"__anext__",Some(&iterator_handle),vec![],&mut pull)?;for l in pull{Self::line(lines,depth+2,&l);}Self::line(lines,depth+2,&format!("{target} = await ({awaitable})"));
  Self::line(lines,depth+1,"except StopAsyncIteration:");Self::line(lines,depth+2,&format!("{exhausted} = True"));Self::line(lines,depth+2,"break");
  let prior=self.env.clone();self.env.insert(target,self.roles.result(&iterator_class,"__anext__"));self.block(&node["body"],depth+1,lines)?;
  for (n,r) in prior{let after=self.env.get(&n).cloned().unwrap_or(Role::Unknown);self.env.insert(n,self.roles.join(&r,&after));}
  if node["orelse"].as_array().is_some_and(|a|!a.is_empty()){Self::line(lines,depth,&format!("if {exhausted}:"));self.block(&node["orelse"],depth+1,lines)?;}Ok(())
 }
}
