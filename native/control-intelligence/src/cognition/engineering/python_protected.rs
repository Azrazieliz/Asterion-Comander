//! Native lexical exceptional completion. Source blocks carry actual live
//! variable slots and a completion kind, not a precomputed outcome or a host
//! exception handler. A failed operation retains every earlier completed
//! source statement. A finally block can override or preserve the pending
//! return/exception exactly as Python does.
use super::*;
const ACTIVE_EXCEPTION:&str="$python-active-source-exception";
pub(super) const RUNTIME_SLOT:&str="$python-protected-runtime-slot";
pub(super) const EXCEPTION_VALUE:&str="$python-projected-exception-value";
fn record(fields:impl IntoIterator<Item=(String,Value)>)->Value{json!({"op":"record","fields":fields.into_iter().collect::<BTreeMap<_,_>>()})}
fn tag(n:&str)->Value{constant(json!(n))}
fn field(v:Value,key:&str)->Value{at(v,json!(key))}
fn accepted(v:Value)->Value{field(v,"accepted")}
fn protected(v:Value)->Value{json!({"op":"source.try","value":v})}
// Ordinary closed values have no source-domain exceptional path. Do not
// construct a trap or duplicate a complete lexical environment around
// every constant, record assembly or state-preserving assignment.
fn can_source_raise(v:&Value)->bool{
 if v["op"]=="const"{return false;}
 if v["op"].as_str().is_some_and(|op|op.starts_with("source.container.")||op.starts_with("source.async.")||op.starts_with("source.cell.module-"))||matches!(v["op"].as_str(),Some("source.resource"|"source.value"|"source.raise"|"source.cell.read"|"source.cell.take"|"source.cell.memo"|"source.cell.memo-read"|"call")){return true;}
 if v["op"]=="assert"&&v["code"].as_str().is_some_and(|s|s.starts_with("PYTHON_DECLARED_RAISE:")){return true;}
 match v{Value::Array(a)=>a.iter().any(can_source_raise),Value::Object(o)=>o.values().any(can_source_raise),_=>false}
}

fn raise(v:Value)->Value{json!({"op":"source.raise","value":v})}
fn is_completion(v:Value,kind:&str)->Value{raw_equal(field(v,"kind"),tag(kind))}
fn reserved(name:&str,value:&Value)->bool{
 matches!(name,FRAME|ACTIVE_EXCEPTION)||value.get(CLOSURE).is_some()||value.get(CALLABLE).is_some()||value.get(OPTIONAL).is_some()||value.get(CELL).is_some()
}
fn slot(value:&Value)->Value{
 if let Some(slot)=value.get(RUNTIME_SLOT){slot.clone()}
 else if value.get(UNBOUND).is_some(){constant(json!([false,null]))}
 else{json!({"op":"array","items":[constant(json!(true)),value]})}
}
fn environment(scope:&Scope)->Value{
 record(scope.iter().filter(|(n,v)|!reserved(n,v)&&v.get(UNBOUND).is_none()).map(|(n,v)|(n.clone(),slot(v))))
}
fn restore(base:&Scope,completion:Value)->Scope{
 let env=field(completion,"environment");
 base.iter().map(|(n,value)|{
  if reserved(n,value){(n.clone(),value.clone())}
  else{let slot=json!({"op":"get","value":env.clone(),"path":format!("/{}",analysis::escape(n)),"default":constant(json!([false,null]))});(n.clone(),json!({RUNTIME_SLOT:slot}))}
 }).collect()
}
fn completion(kind:&str,value:Value,exception:Value,scope:&Scope)->Value{
 record([("kind".into(),tag(kind)),("value".into(),value),("exception".into(),exception),("environment".into(),environment(scope))])
}
fn normal(scope:&Scope)->Value{completion("normal",constant(Value::Null),constant(Value::Null),scope)}
fn raised(exception:Value,scope:&Scope)->Value{completion("raise",constant(Value::Null),exception,scope)}
fn preserve_with_environment(prior:Value,env:Value)->Value{
 record([("kind".into(),field(prior.clone(),"kind")),("value".into(),field(prior.clone(),"value")),("exception".into(),field(prior,"exception")),("environment".into(),env)])
}
fn clear_local(completed:Value,name:&str)->Value{
 let env=field(completed.clone(),"environment");
 let replacement=record([(name.to_owned(),constant(json!([false,null])))]);
 let env=json!({"op":"merge","replace":true,"args":[env,replacement]});
 preserve_with_environment(completed,env)
}
fn local_exception_type(node:&Value,scope:&Scope,definitions:&BTreeMap<String,Value>)->Result<Vec<String>,String>{
 if node.is_null(){return Ok(vec!["BaseException".into()]);}
 if kind(node)=="Tuple"{let mut out=vec![];for element in node["elts"].as_array().ok_or("E_SYNTAX: source exception tuple")?{out.extend(local_exception_type(element,scope,definitions)?);}return Ok(out);}
 if kind(node)!="Name"{return Err("E_SCOPE: original exception handler class identity requires an exact static source binding".into());}
 let name=name(&node["id"])?;
 if scope.contains_key(&name)||definitions.contains_key(&name){return Err("E_SCOPE: dynamically rebound source exception type".into());}
 if !exception_class_name(&name)&&node.get("_asterionSourceExceptionIdentity").is_none(){return Err("E_SCOPE: source exception handler is not an admitted exception identity".into());}
 Ok(vec![name])
}
pub(super) fn exception_class_name(name:&str)->bool{
 name=="BaseException"||name=="Exception"||name=="KeyboardInterrupt"||name=="SystemExit"||name=="GeneratorExit"||name=="StopIteration"||name=="StopAsyncIteration"||name=="UnsupportedOperation"||name.ends_with("Error")||name.ends_with("Exception")
}
/// An isolated source-object method has an exact emitted state/result
/// boundary. Retain the state slot itself, not the pre-finally copy contained
/// in a return expression. This lets a source finally/exit mutate its
/// original receiver and namespace before the boundary is published.
pub(super) fn owned_state_slot(statements:&Value)->Option<String>{
 fn scan(node:&Value,names:&mut BTreeSet<String>,bad:&mut bool){
  if matches!(kind(node),"FunctionDef"|"AsyncFunctionDef"|"Lambda"|"ClassDef"){return;}
  if kind(node)=="Return"{
   let value=&node["value"];
   let Some(keys)=value["keys"].as_array().filter(|a|a.len()==2)else{*bad=true;return;};
   let Some(values)=value["values"].as_array().filter(|a|a.len()==2)else{*bad=true;return;};
   let Some(index)=keys.iter().position(|k|kind(k)=="Constant"&&k["value"]=="state")else{*bad=true;return;};
   if !keys.iter().any(|k|kind(k)=="Constant"&&k["value"]=="result")||kind(&values[index])!="Name"{*bad=true;return;}
   let Some(name)=values[index]["id"].as_str().filter(|n|n.starts_with("__asterion_owned_")&&n.contains("_state"))else{*bad=true;return;};
   names.insert(name.to_owned());return;
  }
  match node{Value::Array(a)=>for n in a{scan(n,names,bad)},Value::Object(o)=>for n in o.values(){scan(n,names,bad)},_=>{}}
 }
 let mut names=BTreeSet::new();let mut bad=false;scan(statements,&mut names,&mut bad);
 if bad||names.len()!=1{None}else{names.pop_first()}
}
#[derive(Clone,Eq,PartialEq,Ord,PartialOrd)]
struct SharedBoundary{heap:String,trace:String,entry:String}
fn shared_return_arguments(statement:&Value)->Option<&Vec<Value>>{
 if kind(statement)!="Return"{return None;}
 let value=&statement["value"];
 if kind(value)!="Call"||value["func"]["id"]!="__asterion_owned_virtual_source_value_shared_return"{return None;}
 value["args"].as_array().filter(|a|a.len()==5)
}
fn shared_boundary(statements:&Value)->Option<SharedBoundary>{
 fn scan(node:&Value,found:&mut BTreeSet<SharedBoundary>,bad:&mut bool){
  if matches!(kind(node),"FunctionDef"|"AsyncFunctionDef"|"Lambda"|"ClassDef"){return;}
  if kind(node)=="Return"{
   let Some(args)=shared_return_arguments(node)else{*bad=true;return;};
   let slot=|i:usize|args[i]["id"].as_str().filter(|n|kind(&args[i])=="Name"&&n.starts_with("__asterion_owned_")).map(str::to_owned);
   let (Some(heap),Some(trace),Some(entry))=(slot(0),slot(1),slot(4))else{*bad=true;return;};
   found.insert(SharedBoundary{heap,trace,entry});return;
  }
  match node{Value::Array(a)=>for n in a{scan(n,found,bad)},Value::Object(o)=>for n in o.values(){scan(n,found,bad)},_=>{}}
 }
 let mut found=BTreeSet::new();let mut bad=false;scan(statements,&mut found,&mut bad);if bad||found.len()!=1{None}else{found.pop_first()}
}
pub(super) fn shared_world_slots(body:&Value)->Option<(String,String)>{let boundary=shared_boundary(body)?;Some((boundary.heap,boundary.trace))}
fn contains_virtual_resource_call(v:&Value)->bool{
 if kind(v)=="Call"&&v["func"]["id"].as_str().is_some_and(|n|n.starts_with("__asterion_owned_virtual_source_")&&!matches!(n,"__asterion_owned_virtual_source_value_shared_return"|"__asterion_owned_virtual_source_value_shared_state")){return true;}
 match v{Value::Array(a)=>a.iter().any(contains_virtual_resource_call),Value::Object(o)=>o.values().any(contains_virtual_resource_call),_=>false}
}
fn completed_slot(done:&Value,name:&str,fallback:Value)->Value{
 let slot=json!({"op":"get","value":field(done.clone(),"environment"),"path":format!("/{}",analysis::escape(name)),"default":constant(json!([false,null]))});
 choose(at(slot.clone(),json!(0)),at(slot,json!(1)),fallback)
}
impl Compiler<'_>{
 pub(super) fn owned_function_body(&mut self,statements:&[Value],scope:Scope)->Result<Value,String>{
  let syntax=Value::Array(statements.to_vec());
  if self.virtual_source_overlay{
   if let Some(boundary)=shared_boundary(&syntax){
    // Shared source roots/methods carry one exact heap and trace across
    // normal return, finally overrides and actual source failure. The
    // emitted ordinary return helper is reconstructed from final slots,
    // never from the stale heap captured before a context exit.
    if node_contains(&syntax,&["Try","Raise","Assert"])||contains_virtual_resource_call(&syntax){
     let heap_cell=scope.get(&boundary.heap).and_then(|v|v.get(CELL)).cloned();let trace_cell=scope.get(&boundary.trace).and_then(|v|v.get(CELL)).cloned();let completed=self.protected_block(statements,scope,BTreeSet::new(),0)?;
     let (binding,completed)=self.expression_once(completed);
     let heap=heap_cell.map(cell_read).unwrap_or_else(||completed_slot(&completed,&boundary.heap,constant(json!([]))));
     let trace=trace_cell.map(cell_read).unwrap_or_else(||completed_slot(&completed,&boundary.trace,constant(json!([]))));
     let entry=completed_slot(&completed,&boundary.entry,constant(Value::Null));
     let packet=field(completed.clone(),"value");
     let returned=source_value("shared_return",vec![heap.clone(),trace.clone(),field(packet.clone(),"result"),field(packet,"returnProvenance"),entry.clone()]);
     let raised=source_value("shared_failure",vec![heap.clone(),trace.clone(),field(completed.clone(),"exception"),constant(Value::Null),entry.clone()]);
     let normal=source_value("shared_return",vec![heap,trace,constant(Value::Null),constant(Value::Null),entry]);
     let invalid=json!({"op":"assert","condition":constant(json!(false)),"value":constant(Value::Null),"code":"E_SCOPE: loop completion escaped original shared method"});
     let result=choose(is_completion(completed.clone(),"normal"),normal,invalid);let result=choose(is_completion(completed.clone(),"return"),returned,result);
     return Ok(local(vec![binding],choose(is_completion(completed,"raise"),raised,result)));
    }
   }
   if let Some(state)=owned_state_slot(&syntax){
    // Plain state-only methods continue through the efficient ordinary
    // SSA compiler; actual resource/call/exception control receives the
    // richer completion semantics.
    let mut resource=false;
    fn resource_call(v:&Value,found:&mut bool){if kind(v)=="Call"&&v["func"]["id"].as_str().is_some_and(|n|n.starts_with("__asterion_owned_virtual_source_")){*found=true;}match v{Value::Array(a)=>for x in a{resource_call(x,found)},Value::Object(o)=>for x in o.values(){resource_call(x,found)},_=>{}}}
    resource_call(&syntax,&mut resource);
    if resource||node_contains(&syntax,&["Try","Raise","Assert"]){
     let completed=self.protected_block(statements,scope,BTreeSet::new(),0)?;
     let (binding,completed)=self.expression_once(completed);
     let slot=json!({"op":"get","value":field(completed.clone(),"environment"),"path":format!("/{}",analysis::escape(&state)),"default":constant(json!([false,null]))});
     let state=choose(at(slot.clone(),json!(0)),at(slot,json!(1)),constant(json!({})));
     let raised=record([("state".into(),state.clone()),("result".into(),constant(Value::Null)),("exception".into(),field(completed.clone(),"exception"))]);
     let returned=record([("state".into(),state.clone()),("result".into(),field(field(completed.clone(),"value"),"result"))]);
     let normal=record([("state".into(),state),("result".into(),constant(Value::Null))]);
     let invalid=json!({"op":"assert","condition":constant(json!(false)),"value":constant(Value::Null),"code":"E_SCOPE: loop completion escaped original method"});
     let result=choose(is_completion(completed.clone(),"normal"),normal,invalid);
     let result=choose(is_completion(completed.clone(),"return"),returned,result);
     return Ok(local(vec![binding],choose(is_completion(completed,"raise"),raised,result)));
    }
   }
  }
  if self.mutable_source_values{
   let completed=self.protected_block(statements,scope,BTreeSet::new(),0)?;let (binding,completed)=self.expression_once(completed);
   let invalid=json!({"op":"assert","condition":constant(json!(false)),"value":constant(Value::Null),"code":"E_SCOPE: original loop completion escaped function boundary"});
   let normal=choose(is_completion(completed.clone(),"normal"),constant(Value::Null),invalid);let result=choose(is_completion(completed.clone(),"return"),field(completed.clone(),"value"),normal);
   return Ok(local(vec![binding],choose(is_completion(completed.clone(),"raise"),raise(field(completed,"exception")),result)));
  }
  self.block(statements,scope,BTreeSet::new(),End::Null,0)
 }
 /// Exact ordinary source raise descriptors. Literal declarations retain
 /// their existing identity; dynamic argument values are computed only by
 /// the native source expressions already admitted by this compiler.
 pub(super) fn protected_raise_value(&mut self,statement:&Value,scope:&Scope,depth:usize)->Result<Value,String>{
  if !statement["cause"].is_null(){return Err("E_SCOPE: original Python exception chaining is not yet a represented causal chain".into());}
  if statement["exc"].is_null(){
   let active=scope.get(ACTIVE_EXCEPTION).cloned().unwrap_or_else(||constant(Value::Null));
   return Ok(choose(raw_equal(active.clone(),constant(Value::Null)),constant(json!({"constructor":"RuntimeError","arguments":["No active exception to reraise"],"keywords":{},"sourceDeclaredExceptionalExit":false,"ambientConstructorExecuted":false})),active));
  }
  if let Ok(descriptor)=declared_raise(statement){return Ok(constant(descriptor));}
  let exception=&statement["exc"];
  if kind(exception)=="Name"&&scope.contains_key(&name(&exception["id"])?){
   let value=self.expression(exception,scope,depth+1)?;let(b,v)=self.expression_once(value);
   let projected=choose(is_type(v.clone(),"object"),compare("in",constant(json!(EXCEPTION_VALUE)),json!({"op":"keys","value":v.clone()})),constant(json!(false)));
   return Ok(local(vec![b],choose(projected,at(v,json!(EXCEPTION_VALUE)),constant(json!({"constructor":"TypeError","arguments":["exceptions must derive from BaseException"],"keywords":{},"sourceDeclaredExceptionalExit":false,"ambientConstructorExecuted":false})))));
  }
  if kind(exception)!="Call"||kind(&exception["func"])!="Name"{return Err("E_SCOPE: source exception requires a directly identified constructor".into());}
  let constructor=name(&exception["func"]["id"])?;
  if !exception_class_name(&constructor)&&exception["func"].get("_asterionSourceExceptionIdentity").is_none()||scope.contains_key(&constructor)||self.definitions.contains_key(&constructor){return Err("E_SCOPE: dynamic custom exception constructor identity unresolved".into());}
  let args=exception["args"].as_array().ok_or("E_SYNTAX: exception arguments")?;
  if args.iter().any(|a|kind(a)=="Starred"){return Err("E_SCOPE: source exception argument unpacking".into());}
  let args=args.iter().map(|v|self.expression(v,scope,depth+1)).collect::<Result<Vec<_>,_>>()?;
  let mut keywords=BTreeMap::new();
  for kw in exception["keywords"].as_array().ok_or("E_SYNTAX: exception keywords")?{
   let n=kw["arg"].as_str().ok_or("E_SCOPE: source exception keyword expansion")?;
   if keywords.insert(n.to_owned(),self.expression(&kw["value"],scope,depth+1)?).is_some(){return Err("E_SYNTAX: duplicate exception keyword".into());}
  }
  let mut fields=BTreeMap::from([("constructor".into(),constant(json!(constructor))),("arguments".into(),json!({"op":"array","items":args})),("keywords".into(),record(keywords)),("sourceDeclaredExceptionalExit".into(),constant(json!(true))),("ambientConstructorExecuted".into(),constant(json!(false)))]);
  if let Some(identity)=exception["func"].get("_asterionSourceExceptionIdentity"){fields.insert("actualOriginalSourceExceptionIdentity".into(),constant(identity.clone()));}
  if let Some(ancestors)=exception["func"].get("_asterionExceptionAncestors"){fields.insert("sourceExceptionAncestors".into(),constant(ancestors.clone()));}
  Ok(record(fields))
 }
 fn protected_finish(&mut self,done:Value,rest:&[Value],scope:&Scope,owned:BTreeSet<String>,depth:usize)->Result<Value,String>{
  let (binding,done)=self.expression_once(done);
  let resumed=restore(scope,done.clone());
  let yes=self.protected_block(rest,resumed,BTreeSet::new(),depth+1)?;
  self.statement_continuation(vec![binding],choose(is_completion(done.clone(),"normal"),yes,done))
 }
 pub(super) fn protected_to_ordinary(&mut self,done:Value,rest:&[Value],scope:&Scope,owned:BTreeSet<String>,end:End,depth:usize)->Result<Value,String>{
  let (binding,done)=self.expression_once(done);
  let resumed=restore(scope,done.clone());
  let yes=self.block(rest,resumed,BTreeSet::new(),end,depth+1)?;
  let returned=field(done.clone(),"value");let exception=field(done.clone(),"exception");
  let invalid=json!({"op":"assert","condition":constant(json!(false)),"value":constant(Value::Null),"code":"E_SCOPE: source loop completion escaped its owner"});
  let result=choose(is_completion(done.clone(),"raise"),raise(exception),invalid);
  let result=choose(is_completion(done.clone(),"return"),returned,result);
  Ok(local(vec![binding],choose(is_completion(done,"normal"),yes,result)))
 }
 pub(super) fn protected_try(&mut self,statement:&Value,scope:Scope,owned:BTreeSet<String>,depth:usize)->Result<Value,String>{
  if depth>256{return Err("E_RESOURCE: native source protected-control nesting".into());}
  let completed=self.protected_block(statement["body"].as_array().ok_or("E_SYNTAX: protected source body")?,scope.clone(),owned.clone(),depth+1)?;
  let (binding,body)=self.expression_once(completed);
  let body_scope=restore(&scope,body.clone());
  let error=field(body.clone(),"exception");
  // Only a raised source outcome considers an except clause. Evaluate
  // handlers in original order and never route errors raised by a handler
  // through sibling handlers of the same try.
  let mut handled=body.clone();
  for handler in statement["handlers"].as_array().ok_or("E_SYNTAX: original source handlers")?.iter().rev(){
   let classes=local_exception_type(&handler["type"],&scope,self.definitions)?;
   let condition=json!({"op":"source.exception-matches","value":error.clone(),"classes":constant(json!(classes))});
   let mut inner=body_scope.clone();inner.insert(ACTIVE_EXCEPTION.into(),error.clone());
   let mut bindings=vec![];let mut handler_owned=BTreeSet::new();let mut handler_cell=None;
   if let Some(name)=handler["name"].as_str(){
    let mark=json!({EXCEPTION_VALUE:error.clone()});
    // A handler name is an actual source exception value, not just its
    // display text. Store the descriptor as a regular lexical binding;
    // type()/str() use the dedicated native projection below.
    handler_cell=inner.get(name).and_then(|v|v.get(CELL)).cloned();
    bindings.extend(self.bind_target(&json!({"_type":"Name","id":name,"ctx":{"_type":"Store"}}),mark_expr(mark)?,&mut inner,&mut handler_owned)?);
   }
   let mut result=self.protected_block(handler["body"].as_array().ok_or("E_SYNTAX: handler body")?,inner,handler_owned,depth+1)?;
   if let Some(name)=handler["name"].as_str(){let (binding,v)=self.expression_once(result);if let Some(cell)=handler_cell{let alias=self.fresh();result=local(vec![binding,json!({"name":alias,"value":cell_clear(cell)})],v);}else{result=local(vec![binding],clear_local(v,name));}}
   handled=choose(condition,local(bindings,result),handled);
  }
  let otherwise=self.protected_block(statement["orelse"].as_array().ok_or("E_SYNTAX: try else body")?,body_scope,BTreeSet::new(),depth+1)?;
  let main=choose(is_completion(body.clone(),"normal"),otherwise,choose(is_completion(body.clone(),"raise"),handled,body));
  let (main_binding,main)=self.expression_once(main);
  let final_statements=statement["finalbody"].as_array().ok_or("E_SYNTAX: try finally body")?;
  if final_statements.is_empty(){return Ok(local(vec![binding,main_binding],main));}
  let mut final_scope=restore(&scope,main.clone());
  // A bare re-raise in finally retains an active pending exception only
  // when the original protected completion was exceptional. The runtime
  // descriptor is otherwise null and source.raise rejects that misuse.
  let pending=field(main.clone(),"exception");
  let active=if let Some(previous)=scope.get(ACTIVE_EXCEPTION){choose(raw_equal(pending.clone(),constant(Value::Null)),previous.clone(),pending)}else{pending};
  final_scope.insert(ACTIVE_EXCEPTION.into(),active);
  let final_result=self.protected_block(final_statements,final_scope,BTreeSet::new(),depth+1)?;
  let (final_binding,final_result)=self.expression_once(final_result);
  let result=choose(is_completion(final_result.clone(),"normal"),preserve_with_environment(main,field(final_result.clone(),"environment")),final_result);
  Ok(local(vec![binding,main_binding,final_binding],result))
 }
 /// Install an exact source recurrence with all lexical captures made
 /// explicit. Its ordinary native tail calls are renewable under the
 /// interpreter's work/memory grant; there is no invented fixed loop bound.
 pub(super) fn recurrence(&mut self,id:String,mut parameters:Vec<String>,mut body:Value,mut initial:Vec<Value>)->Result<Value,String>{
  let report=analysis::analyze_program(&program(body.clone(),&BTreeMap::new()),None)?;
  let free:Vec<String>=serde_json::from_value(report["freeVariables"].clone()).map_err(|_|"E_INVARIANT: source recurrence capture inventory")?;
  let captures=free.into_iter().filter(|n|!parameters.contains(n)).collect::<Vec<_>>();
  fn thread(node:&mut Value,id:&str,captures:&[String]){
   if node["op"]=="const"{return;}
   if node["op"]=="call"&&node["name"]==id{if let Some(args)=node["args"].as_array_mut(){args.extend(captures.iter().map(|n|variable(n)));}return;}
   match node{Value::Array(a)=>for x in a{thread(x,id,captures)},Value::Object(o)=>for x in o.values_mut(){thread(x,id,captures)},_=>{}}
  }
  thread(&mut body,&id,&captures);
  parameters.extend(captures.iter().cloned());initial.extend(captures.iter().map(|n|variable(n)));
  self.functions.insert(id.clone(),json!({"parameters":parameters,"body":body}));self.lifted+=1;
  Ok(json!({"op":"call","name":id,"args":initial}))
 }
 fn normalize_continue(&mut self,done:Value)->Value{
  { let (__original_evaluation_binding, done) = self.expression_once(done); local(vec![__original_evaluation_binding], choose(is_completion(done.clone(),"continue"),record([("kind".into(),tag("normal")),("value".into(),constant(Value::Null)),("exception".into(),constant(Value::Null)),("environment".into(),field(done.clone(),"environment"))]),done)) }
 }
 fn complete_loop_else(&mut self,done:Value,statement:&Value,rest:&[Value],scope:&Scope,owned:BTreeSet<String>,depth:usize)->Result<Value,String>{
  let (binding,end)=self.expression_once(done);
  let after_loop=restore(scope,end.clone());
  let else_done=self.protected_block(statement["orelse"].as_array().ok_or("E_SYNTAX: protected loop else")?,after_loop.clone(),BTreeSet::new(),depth+1)?;
  let completed=choose(is_completion(end.clone(),"normal"),else_done,choose(is_completion(end.clone(),"break"),normal(&after_loop),end));
  let continuation=self.protected_finish(completed,rest,scope,owned,depth+1)?;
  self.statement_continuation(vec![binding],continuation)
 }
 /// Finite iteration carries actual lexical completion in a native
 /// recurrence; break/return/raise stop without scanning unused suffixes.
 /// Every successful iteration is retained if a later one throws.
 fn protected_for_mutable(&mut self,statement:&Value,rest:&[Value],scope:Scope,owned:BTreeSet<String>,depth:usize)->Result<Value,String>{
  let sequence=self.expression(&statement["iter"],&scope,depth+1)?;let iterator=if statement["iter"]["_asterionPreparedSourceIterator"]==true{sequence}else{self.source_sync_iterator(sequence)};let (initial_binding,initial)=self.expression_once(protected(iterator));
  let iterator_name=self.fresh();let carry_name=self.fresh();let iterator=variable(&iterator_name);let prior=variable(&carry_name);let loop_id=format!("$python-source-mutable-for:{}",self.fresh());
  let original=restore(&scope,prior.clone());let mut inner=original.clone();let pull=self.source_sync_next(iterator.clone());let (next_binding,next)=self.expression_once(protected(pull));let item=field(next.clone(),"value");let mut loop_owned=BTreeSet::new();let target=self.bind_target(&statement["target"],item,&mut inner,&mut loop_owned)?;
  let body=self.protected_block(statement["body"].as_array().ok_or("E_SYNTAX: original source iteration body")?,inner,loop_owned,depth+1)?;
  let (body_binding,body_done)=self.expression_once(protected(local(target,body)));let completed=choose(accepted(body_done.clone()),field(body_done.clone(),"value"),raised(field(body_done,"exception"),&original));let normalized=self.normalize_continue(completed);let (done_binding,done)=self.expression_once(normalized);
  let repeat=json!({"op":"call","name":loop_id,"args":[iterator.clone(),done.clone()]});let step=local(vec![body_binding,done_binding],choose(is_completion(done.clone(),"normal"),repeat,done));
  let error=field(next.clone(),"exception");let exhausted=json!({"op":"source.exception-matches","value":error.clone(),"classes":constant(json!(["StopIteration"]))});let failure=choose(exhausted,prior.clone(),raised(error,&original));let next_step=local(vec![next_binding],choose(accepted(next),step,failure));let body=choose(is_completion(prior.clone(),"normal"),next_step,prior);
  let done=self.recurrence(loop_id,vec![iterator_name,carry_name],body,vec![field(initial.clone(),"value"),normal(&scope)])?;let run=self.complete_loop_else(done,statement,rest,&scope,owned,depth+1)?;Ok(local(vec![initial_binding],choose(accepted(initial.clone()),run,raised(field(initial,"exception"),&scope))))
 }
 /// A source async generator is a pull-driven suspended computation, not
 /// a materialized list. Each iteration awaits the next actual value, and
 /// only StopAsyncIteration constitutes normal iterator exhaustion.
 pub(super) fn protected_async_for(&mut self,statement:&Value,rest:&[Value],scope:Scope,owned:BTreeSet<String>,depth:usize)->Result<Value,String>{
  use super::python_runtime_closures::generator_request;
  let source=self.expression(&statement["iter"],&scope,depth+1)?;let iterator=self.source_async_iterator(source);let (initial_binding,initial)=self.expression_once(protected(iterator));
  let iterator_name=self.fresh();let carry_name=self.fresh();let iterator=variable(&iterator_name);let prior=variable(&carry_name);let loop_id=format!("$python-source-async-for:{}",self.fresh());
  let original=restore(&scope,prior.clone());let mut inner=original.clone();
  let (next_binding,next)=self.expression_once(protected(generator_request(iterator.clone(),constant(Value::Null),"next")));
  let mut loop_owned=BTreeSet::new();let target=self.bind_target(&statement["target"],field(next.clone(),"value"),&mut inner,&mut loop_owned)?;
  let body=self.protected_block(statement["body"].as_array().ok_or("E_SYNTAX: source async iteration body")?,inner,loop_owned,depth+1)?;
  let (body_binding,body_done)=self.expression_once(protected(local(target,body)));
  let completed=choose(accepted(body_done.clone()),field(body_done.clone(),"value"),raised(field(body_done,"exception"),&original));
  let normalized=self.normalize_continue(completed);let (done_binding,done)=self.expression_once(normalized);
  let repeat=json!({"op":"call","name":loop_id,"args":[iterator.clone(),done.clone()]});let step=local(vec![body_binding,done_binding],choose(is_completion(done.clone(),"normal"),repeat,done));
  let error=field(next.clone(),"exception");let stop=json!({"op":"source.exception-matches","value":error.clone(),"classes":constant(json!(["StopAsyncIteration"]))});
  let failed=choose(stop,prior.clone(),raised(error,&original));let next_step=local(vec![next_binding],choose(accepted(next),step,failed));
  let loop_body=choose(is_completion(prior.clone(),"normal"),next_step,prior);
  let done=self.recurrence(loop_id,vec![iterator_name,carry_name],loop_body,vec![field(initial.clone(),"value"),normal(&scope)])?;
  let run=self.complete_loop_else(done,statement,rest,&scope,owned,depth+1)?;Ok(local(vec![initial_binding],choose(accepted(initial.clone()),run,raised(field(initial,"exception"),&scope))))
 }
 /// Source contextlib.asynccontextmanager contexts are original generator
 /// bodies suspended at their actual yield. Entry, target binding, nested
 /// context/body completion and exit are composed on the same live state.
 /// Exit can await, suppress the pending exception, or replace it.
 pub(super) fn protected_async_with(&mut self,statement:&Value,scope:Scope,owned:BTreeSet<String>,depth:usize)->Result<Value,String>{
  let items=statement["items"].as_array().filter(|a|!a.is_empty()).ok_or("E_SYNTAX: source async context items")?;
  self.generator_context_items(items,statement["body"].as_array().ok_or("E_SYNTAX: source async context body")?,scope,owned,true,depth+1)
 }
 pub(super) fn protected_sync_with(&mut self,statement:&Value,scope:Scope,owned:BTreeSet<String>,depth:usize)->Result<Value,String>{
  let items=statement["items"].as_array().filter(|a|!a.is_empty()).ok_or("E_SYNTAX: source context items")?;
  self.generator_context_items(items,statement["body"].as_array().ok_or("E_SYNTAX: source context body")?,scope,owned,false,depth+1)
 }
 fn generator_context_items(&mut self,items:&[Value],body:&[Value],scope:Scope,owned:BTreeSet<String>,asynchronous:bool,depth:usize)->Result<Value,String>{
  use super::python_runtime_closures::{generator_request,ASYNC_CONTEXT_SCHEMA};
  let Some((item,remaining))=items.split_first()else{return self.protected_block(body,scope,owned,depth+1);};
  if depth>256{return Err("E_RESOURCE: source context nesting".into());}
  let source=self.expression(&item["context_expr"],&scope,depth+1)?;let (manager_binding,manager_outcome)=self.expression_once(protected(source));let manager=field(manager_outcome.clone(),"value");
  let runtime_error=|message:&str|constant(json!({"constructor":"RuntimeError","arguments":[message],"keywords":{},"sourceDeclaredExceptionalExit":false,"ambientConstructorExecuted":false}));
  let stop_class=if asynchronous{"StopAsyncIteration"}else{"StopIteration"};let context_schema=if asynchronous{ASYNC_CONTEXT_SCHEMA}else{super::python_sync_generators::CONTEXT_SCHEMA};let type_error=constant(json!({"constructor":"TypeError","arguments":["source object does not implement the required source context manager protocol"],"keywords":{},"sourceDeclaredExceptionalExit":false,"ambientConstructorExecuted":false}));
  let generation=field(manager.clone(),"generator");
  let entry_token=field(manager.clone(),"entry");let (token_binding,_)=self.expression_once(json!({"op":"source.cell.take","value":entry_token.clone()}));
  let enter=local(vec![token_binding],generator_request(generation.clone(),constant(Value::Null),"next"));
  let (entry_binding,entry)=self.expression_once(protected(enter));let entry_error=field(entry.clone(),"exception");
  let entry_stopped=json!({"op":"source.exception-matches","value":entry_error.clone(),"classes":constant(json!([stop_class]))});
  let entry_failure=raised(choose(entry_stopped,runtime_error("source generator context did not yield"),entry_error),&scope);
  let mut inner=scope.clone();let mut inner_owned=owned.clone();let bindings=if item["optional_vars"].is_null(){vec![]}else{self.bind_target(&item["optional_vars"],field(entry.clone(),"value"),&mut inner,&mut inner_owned)?};
  let nested=self.generator_context_items(remaining,body,inner,inner_owned,asynchronous,depth+1)?;
  let (body_binding,body_outcome)=self.expression_once(protected(local(bindings,nested)));
  let body_completed=choose(accepted(body_outcome.clone()),field(body_outcome.clone(),"value"),raised(field(body_outcome,"exception"),&scope));
  let (completed_binding,completed)=self.expression_once(body_completed);let after=restore(&scope,completed.clone());
  let exceptional=is_completion(completed.clone(),"raise");let original=field(completed.clone(),"exception");
  // Carry actual manager identity with the original exception while it
  // traverses the generator. A bare reraising of this source exception
  // is distinct from a new exception with coincidentally equal arguments.
  let marked=json!({"op":"merge","replace":true,"args":[original.clone(),record([("sourceAsyncContextExceptionToken".into(),entry_token.clone())])]});
  let exit=choose(exceptional.clone(),generator_request(generation.clone(),marked,"throw"),generator_request(generation.clone(),constant(Value::Null),"next"));
  let (exit_binding,exit_result)=self.expression_once(protected(exit));
  let exit_error=field(exit_result.clone(),"exception");let exited=json!({"op":"source.exception-matches","value":exit_error.clone(),"classes":constant(json!([stop_class]))});
  let observed_token=json!({"op":"get","value":exit_error.clone(),"path":"/sourceAsyncContextExceptionToken","default":constant(Value::Null)});
  let original_again=raw_equal(observed_token,entry_token);let exit_failed=raised(exit_error,&after);
  let normal_exit=choose(exceptional,normal(&after),completed.clone());
  let stopped=choose(original_again,completed.clone(),choose(exited,normal_exit,exit_failed));
  // A second yield is a protocol violation, but the original generator
  // must still be closed and its actual finally code allowed to complete.
  let (close_binding,closed)=self.expression_once(protected(generator_request(generation,constant(Value::Null),"close")));
  let extra_yield=local(vec![close_binding],choose(accepted(closed.clone()),raised(runtime_error("source generator context yielded more than once"),&after),raised(field(closed,"exception"),&after)));
  let exit_completion=local(vec![body_binding,completed_binding,exit_binding],choose(accepted(exit_result),extra_yield,stopped));
  let enter_completion=local(vec![entry_binding],choose(accepted(entry),exit_completion,entry_failure));
  let schema=choose(is_type(manager.clone(),"object"),json!({"op":"get","value":manager,"path":"/schema","default":constant(Value::Null)}),constant(Value::Null));
  let run=choose(raw_equal(schema,constant(json!(context_schema))),enter_completion,raised(type_error,&scope));
  Ok(local(vec![manager_binding],choose(accepted(manager_outcome.clone()),run,raised(field(manager_outcome,"exception"),&scope))))
 }
 pub(super) fn protected_for(&mut self,statement:&Value,rest:&[Value],scope:Scope,owned:BTreeSet<String>,depth:usize)->Result<Value,String>{
  if self.mutable_source_values||self.virtual_source_overlay{return self.protected_for_mutable(statement,rest,scope,owned,depth+1);}
  let sequence=self.expression(&statement["iter"],&scope,depth+1)?;
  let sequence=self.finite_iterable(sequence,false);
  let (sequence_binding,sequence)=self.expression_once(protected(sequence));
  let seq_name=self.fresh();let i_name=self.fresh();let carry_name=self.fresh();
  let seq=variable(&seq_name);let index=variable(&i_name);let prior=variable(&carry_name);
  let loop_id=format!("$python-source-for:{}",self.fresh());
  let mut inner=restore(&scope,prior.clone());let mut loop_owned=BTreeSet::new();
  let item=at(seq.clone(),index.clone());
  let bindings=self.bind_target(&statement["target"],item,&mut inner,&mut loop_owned)?;
  let body=self.protected_block(statement["body"].as_array().ok_or("E_SYNTAX: protected for body")?,inner,loop_owned,depth+1)?;
  let (body_binding,body_done)=self.expression_once(local(bindings,body));
  let normalized=self.normalize_continue(body_done);
  let (done_binding,done)=self.expression_once(normalized);
  let next_index=json!({"op":"integer","operator":"add","args":[index.clone(),constant(json!(1))]});
  let repeat=json!({"op":"call","name":loop_id,"args":[seq.clone(),next_index,done.clone()]});
  let step=local(vec![body_binding,done_binding],choose(is_completion(done.clone(),"normal"),repeat,done));
  let exhausted=numeric_compare("ge",index,json!({"op":"length","value":seq}));
  let body=choose(json!({"op":"or","items":[exhausted,{"op":"not","value":is_completion(prior.clone(),"normal")}]}),prior,step);
  let done=self.recurrence(loop_id,vec![seq_name,i_name,carry_name],body,vec![field(sequence.clone(),"value"),constant(json!(0)),normal(&scope)])?;
  let run=self.complete_loop_else(done,statement,rest,&scope,owned,depth+1)?;
  Ok(local(vec![sequence_binding],choose(accepted(sequence.clone()),run,raised(field(sequence,"exception"),&scope))))
 }
 /// Source while conditions and their side effects are evaluated anew on
 /// each actually reached iteration. Completion is tested before recurring,
 /// so an unfamiliar algorithm is not limited by a predetermined count.
 pub(super) fn protected_while(&mut self,statement:&Value,rest:&[Value],scope:Scope,owned:BTreeSet<String>,depth:usize)->Result<Value,String>{
  let carry_name=self.fresh();let prior=variable(&carry_name);let loop_id=format!("$python-source-while:{}",self.fresh());
  let inner=restore(&scope,prior.clone());
  let condition=self.expression(&statement["test"],&inner,depth+1)?;let condition=self.source_truth(condition);
  let (condition_binding,condition)=self.expression_once(protected(condition));
  let body=self.protected_block(statement["body"].as_array().ok_or("E_SYNTAX: protected while body")?,inner.clone(),BTreeSet::new(),depth+1)?;
  let normalized=self.normalize_continue(body);
  let (done_binding,done)=self.expression_once(normalized);
  let repeat=json!({"op":"call","name":loop_id,"args":[done.clone()]});
  let step=local(vec![done_binding],choose(is_completion(done.clone(),"normal"),repeat,done));
  let body=local(vec![condition_binding],choose(accepted(condition.clone()),choose(field(condition.clone(),"value"),step,prior.clone()),raised(field(condition,"exception"),&inner)));
  let body=choose(is_completion(prior.clone(),"normal"),body,prior);
  let done=self.recurrence(loop_id,vec![carry_name],body,vec![normal(&scope)])?;
  self.complete_loop_else(done,statement,rest,&scope,owned,depth+1)
 }
 fn protected_mutable_targets(&mut self,targets:&[Value],assigned:Value,mut scope:Scope,mut owned:BTreeSet<String>,rest:&[Value],depth:usize)->Result<Value,String>{
  let Some((target,remaining))=targets.split_first()else{return self.protected_block(rest,scope,owned,depth+1);};let before=scope.clone();
  let bindings=self.bind_target(target,assigned.clone(),&mut scope,&mut owned)?;let completion=local(bindings,normal(&scope));let (binding,result)=self.expression_once(protected(completion));let resumed=restore(&scope,field(result.clone(),"value"));
  let next=self.protected_mutable_targets(remaining,assigned,resumed,owned,rest,depth+1)?;let failure=raised(field(result.clone(),"exception"),&before);self.statement_continuation(vec![binding],choose(accepted(result),next,failure))
 }
 pub(super) fn protected_block(&mut self,statements:&[Value],mut scope:Scope,mut owned:BTreeSet<String>,depth:usize)->Result<Value,String>{
  if depth>256{return Err("E_RESOURCE: protected Python statement nesting".into());}
  let Some((statement,rest))=statements.split_first()else{return Ok(normal(&scope));};
  match kind(statement){
   "Pass"|"Nonlocal"=>self.protected_block(rest,scope,owned,depth+1),
   "Global"=>{self.module_global_declaration(statement)?;self.protected_block(rest,scope,owned,depth+1)},
   "FunctionDef"|"AsyncFunctionDef"=>{
    let symbol=name(&statement["name"])?;let target=json!({"_type":"Name","id":symbol,"ctx":{"_type":"Store"}});let value=self.runtime_local_callable(statement,&scope,depth+1)?;
    if !can_source_raise(&value){let bindings=self.bind_target(&target,value,&mut scope,&mut owned)?;let next=self.protected_block(rest,scope,owned,depth+1)?;return self.statement_continuation(bindings,next);}
    let (b,result)=self.expression_once(protected(value));let failure=raised(field(result.clone(),"exception"),&scope);let bindings=self.bind_target(&target,field(result.clone(),"value"),&mut scope,&mut owned)?;let next=self.protected_block(rest,scope,owned,depth+1)?;self.statement_continuation(vec![b],choose(accepted(result),local(bindings,next),failure))
   },
   "Delete"=>{let mut bindings=vec![];for target in statement["targets"].as_array().ok_or("E_SYNTAX: protected deletion targets")?{bindings.extend(self.source_delete_target(target,&scope,depth+1)?);}let (b,result)=self.expression_once(protected(local(bindings,constant(Value::Null))));let failure=raised(field(result.clone(),"exception"),&scope);let next=self.protected_block(rest,scope,owned,depth+1)?;self.statement_continuation(vec![b],choose(accepted(result),next,failure))},
   "Expr" if kind(&statement["value"])=="Constant"&&statement["value"]["value"].is_string()=>self.protected_block(rest,scope,owned,depth+1),
   "Expr"=>{
    let value=self.expression(&statement["value"],&scope,depth+1)?;
    if !can_source_raise(&value){let (binding,_)=self.expression_once(value);let next=self.protected_block(rest,scope,owned,depth+1)?;return self.statement_continuation(vec![binding],next);}
    let (b,result)=self.expression_once(protected(value));
    let failure=raised(field(result.clone(),"exception"),&scope);
    let next=self.protected_block(rest,scope,owned,depth+1)?;
    Ok(local(vec![b],choose(accepted(result),next,failure)))
   },
   "Assign"|"AnnAssign"=>{
    if self.mutable_source_values{if statement["value"].is_null(){return self.protected_block(rest,scope,owned,depth+1);}let targets=if kind(statement)=="Assign"{statement["targets"].as_array().filter(|v|!v.is_empty()).ok_or("E_SYNTAX: original protected assignment targets")?.clone()}else{vec![statement["target"].clone()]};
     let value=self.expression(&statement["value"],&scope,depth+1)?;let (binding,result)=self.expression_once(protected(value));let assigned=field(result.clone(),"value");let failure=raised(field(result.clone(),"exception"),&scope);let next=self.protected_mutable_targets(&targets,assigned,scope,owned,rest,depth+1)?;return self.statement_continuation(vec![binding],choose(accepted(result),next,failure));}
    let target=if kind(statement)=="Assign"{statement["targets"].as_array().filter(|a|a.len()==1).map(|a|&a[0]).ok_or("E_SCOPE: protected chained Python assignment")?}else{&statement["target"]};
    if statement["value"].is_null(){return self.protected_block(rest,scope,owned,depth+1);}
    if kind(target)=="Name"&&target["id"].as_str().and_then(|n|scope.get(n)).is_some_and(|v|v.get(OPTIONAL).is_some()){return Err("E_SCOPE: protected rebind of source omitted-argument slot requires dynamic optional identity".into());}
    let value=self.expression(&statement["value"],&scope,depth+1)?;
    if self.mutable_source_values&&kind(target)=="Subscript"{let bindings=self.source_mutation_target(target,value,&scope,depth+1)?;let(b,result)=self.expression_once(protected(local(bindings,constant(Value::Null))));let failure=raised(field(result.clone(),"exception"),&scope);let next=self.protected_block(rest,scope,owned,depth+1)?;return self.statement_continuation(vec![b],choose(accepted(result),next,failure));}
    let mut references=BTreeSet::new();names_in(&statement["value"],&mut references);owned.retain(|n|!references.contains(n));
    if !can_source_raise(&value){
     let bindings=self.bind_target(target,value,&mut scope,&mut owned)?;
     if kind(target)=="Name"&&kind(&statement["value"])=="Dict"{owned.insert(name(&target["id"])?);}
     let next=self.protected_block(rest,scope,owned,depth+1)?;return self.statement_continuation(bindings,next);
    }
    let (b,result)=self.expression_once(protected(value));
    let failure=raised(field(result.clone(),"exception"),&scope);
    let bindings=self.bind_target(target,field(result.clone(),"value"),&mut scope,&mut owned)?;
    if kind(target)=="Name"&&kind(&statement["value"])=="Dict"{owned.insert(name(&target["id"])?);}
    let next=self.protected_block(rest,scope,owned,depth+1)?;
    self.statement_continuation(vec![b],choose(accepted(result),local(bindings,next),failure))
   },
   "AugAssign" if kind(&statement["target"])=="Name"=>{
    let target=&statement["target"];let n=name(&target["id"])?;
    let left=if super::python_module_state::marked(target){self.module_read(target)?}else{ordinary_binding(scope.get(&n).ok_or("E_SCOPE: protected augmented local assignment")?)?};
    let right=self.expression(&statement["value"],&scope,depth+1)?;
    let value=self.source_augment(left,kind(&statement["op"]),right)?;
    if !can_source_raise(&value){let bindings=self.bind_target(target,value,&mut scope,&mut owned)?;let next=self.protected_block(rest,scope,owned,depth+1)?;return self.statement_continuation(bindings,next);}
    let (b,result)=self.expression_once(protected(value));let failure=raised(field(result.clone(),"exception"),&scope);
    let bindings=self.bind_target(target,field(result.clone(),"value"),&mut scope,&mut owned)?;
    let next=self.protected_block(rest,scope,owned,depth+1)?;
    self.statement_continuation(vec![b],choose(accepted(result),local(bindings,next),failure))
   },
   "AugAssign" if self.mutable_source_values&&kind(&statement["target"])=="Subscript"=>{let bindings=self.source_augmented_index(statement,&scope,depth+1)?;let(b,result)=self.expression_once(protected(local(bindings,constant(Value::Null))));let failure=raised(field(result.clone(),"exception"),&scope);let next=self.protected_block(rest,scope,owned,depth+1)?;self.statement_continuation(vec![b],choose(accepted(result),next,failure))},
   "Assert"=>{
    let condition=self.expression(&statement["test"],&scope,depth+1)?;let condition=self.source_truth(condition);let(b,result)=self.expression_once(protected(condition));let next=self.protected_block(rest,scope.clone(),owned,depth+1)?;
    let arguments=if statement["msg"].is_null(){json!({"op":"array","items":[]})}else{let msg=self.expression(&statement["msg"],&scope,depth+1)?;json!({"op":"array","items":[self.source_project(msg)]})};let descriptor=record([("constructor".into(),constant(json!("AssertionError"))),("arguments".into(),arguments),("keywords".into(),constant(json!({}))),("sourceDeclaredExceptionalExit".into(),constant(json!(true))),("ambientConstructorExecuted".into(),constant(json!(false)))]);let(d,value)=self.expression_once(protected(descriptor));let assertion=local(vec![d],choose(accepted(value.clone()),raised(field(value.clone(),"value"),&scope),raised(field(value,"exception"),&scope)));let failed=raised(field(result.clone(),"exception"),&scope);Ok(local(vec![b],choose(accepted(result.clone()),choose(field(result,"value"),next,assertion),failed)))
   },
   "Return"=>{
    let value=if self.virtual_source_overlay&&shared_return_arguments(statement).is_some(){
      let args=shared_return_arguments(statement).unwrap();
      // The visible result/provenance are evaluated at the real return
      // site; the actual source finally owns heap/trace publication.
      record([("result".into(),self.expression(&args[2],&scope,depth+1)?),("returnProvenance".into(),self.expression(&args[3],&scope,depth+1)?)])
    }else if statement["value"].is_null(){constant(Value::Null)}else{self.expression(&statement["value"],&scope,depth+1)?};
    if !can_source_raise(&value){return Ok(completion("return",value,constant(Value::Null),&scope));}
    let (b,result)=self.expression_once(protected(value));
    Ok(local(vec![b],choose(accepted(result.clone()),completion("return",field(result.clone(),"value"),constant(Value::Null),&scope),raised(field(result,"exception"),&scope))))
   },
   "Raise"=>{
    let descriptor=self.protected_raise_value(statement,&scope,depth+1)?;
    if !can_source_raise(&descriptor){return Ok(raised(descriptor,&scope));}
    let (binding,result)=self.expression_once(protected(descriptor));
    Ok(local(vec![binding],choose(accepted(result.clone()),raised(field(result.clone(),"value"),&scope),raised(field(result,"exception"),&scope))))
   },
   "If"=>{
    let condition=self.expression(&statement["test"],&scope,depth+1)?;
    let condition=self.source_truth(condition);
    // Compile the branch bodies once, then merge their actual lexical
    // slot values before compiling the continuation. Duplicating the
    // entire tail at every source guard is exponential in ordinary
    // resource code and makes larger contexts infeasible.
    let yes=self.protected_block(statement["body"].as_array().ok_or("E_SYNTAX: protected if body")?,scope.clone(),owned.clone(),depth+1)?;
    let no=self.protected_block(statement["orelse"].as_array().ok_or("E_SYNTAX: protected else body")?,scope.clone(),owned.clone(),depth+1)?;
    let merged=if !can_source_raise(&condition){choose(condition,yes,no)}else{
     let (binding,result)=self.expression_once(protected(condition));let success=choose(field(result.clone(),"value"),yes,no);
     local(vec![binding],choose(accepted(result.clone()),success,raised(field(result,"exception"),&scope)))
    };
    if rest.is_empty(){Ok(merged)}else{self.protected_finish(merged,rest,&scope,owned,depth+1)}
   },
   "Match"=>{let mut expanded=self.expand_original_match(statement,&scope)?;expanded.extend_from_slice(rest);self.protected_block(&expanded,scope,owned,depth+1)}
   "Try"=>{let done=self.protected_try(statement,scope.clone(),owned.clone(),depth+1)?;self.protected_finish(done,rest,&scope,owned,depth+1)},
   "For"=>self.protected_for(statement,rest,scope,owned,depth+1),
   "AsyncFor"=>self.protected_async_for(statement,rest,scope,owned,depth+1),
   "AsyncWith"=>{let done=self.protected_async_with(statement,scope.clone(),owned.clone(),depth+1)?;self.protected_finish(done,rest,&scope,owned,depth+1)},
   "With"=>{let done=self.protected_sync_with(statement,scope.clone(),owned.clone(),depth+1)?;self.protected_finish(done,rest,&scope,owned,depth+1)},
   "While"=>self.protected_while(statement,rest,scope,owned,depth+1),
   "Break"|"Continue"=>Ok(completion(if kind(statement)=="Break"{"break"}else{"continue"},constant(Value::Null),constant(Value::Null),&scope)),
   _=>Err(format!("E_SCOPE: protected original Python statement {} needs explicit exceptional completion semantics",kind(statement))),
  }
 }
}
fn mark_expr(marker:Value)->Result<Value,String>{
 let descriptor=marker.get(EXCEPTION_VALUE).cloned().ok_or("E_SCOPE: original source exception binding")?;
 Ok(record([(EXCEPTION_VALUE.into(),descriptor)]))
}
