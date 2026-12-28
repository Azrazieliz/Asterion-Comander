//! Source-owned lexical functions as actual execution values. Captures are
//! references to lexical cells in the isolated native continuation engine,
//! so escaping, mutually recursive and nonlocal closures retain identity.
//! Every dynamic dispatch is a finite set of exact original source bodies.
use super::*;
const CALLABLE_SCHEMA:&str="asterion.native.source-closure/1";
const COROUTINE_SCHEMA:&str="asterion.native.source-coroutine/1";
const TASK_SCHEMA:&str="asterion.native.source-task/1";
const GROUP_SCHEMA:&str="asterion.native.source-task-group/1";
pub(super) const GENERATOR_SCHEMA:&str="asterion.native.source-async-generator/1";
pub(super) const ASYNC_CONTEXT_SCHEMA:&str="asterion.native.source-async-context/1";
const GROUP_JOIN:&str="$python-native-source-group-join/1";
const GEN_REQUEST_TARGET:&str="$python-native-source-generator-request/1";
const SLEEP_TARGET:&str="$python-native-source-async-sleep/1";
const DISPATCH:&str="$python-source-runtime-call-dispatch/1";
const AWAIT:&str="$python-source-runtime-await-dispatch/1";
pub(super) const CELL:&str="$python-lexical-cell";
#[derive(Clone)]
pub(super) struct RuntimeCallable{signature:Signature,captures:Vec<String>,asynchronous:bool,generator:bool,context_manager:bool}
fn record(fields:impl IntoIterator<Item=(String,Value)>)->Value{json!({"op":"record","fields":fields.into_iter().collect::<BTreeMap<_,_>>()})}
fn field(value:Value,key:&str)->Value{at(value,json!(key))}
fn get_field(value:Value,key:&str,default:Value)->Value{json!({"op":"get","value":value,"path":format!("/{}",analysis::escape(key)),"default":default})}
fn null()->Value{constant(Value::Null)}
fn typed_failure(class:&str,message:&str)->Value{json!({"op":"source.raise","value":constant(json!({"constructor":class,"arguments":[message],"keywords":{},"sourceDeclaredExceptionalExit":false,"ambientConstructorExecuted":false}))})}
pub(super) fn cell_read(reference:Value)->Value{json!({"op":"source.cell.read","value":reference})}
pub(super) fn cell_write(reference:Value,replacement:Value)->Value{json!({"op":"source.cell.write","value":reference,"replacement":replacement})}
pub(super) fn cell_clear(reference:Value)->Value{json!({"op":"source.cell.clear","value":reference})}
fn cell_new(value:Value,initialized:bool)->Value{json!({"op":"source.cell.new","value":value,"initialized":initialized})}
fn generator_body(definition:&Value)->bool{
 fn yield_in(node:&Value)->bool{if matches!(kind(node),"FunctionDef"|"AsyncFunctionDef"|"Lambda"|"ClassDef"){return false;}if matches!(kind(node),"Yield"|"YieldFrom"){return true;}match node{Value::Array(a)=>a.iter().any(yield_in),Value::Object(o)=>o.values().any(yield_in),_=>false}}
 yield_in(&definition["body"])
}
pub(super) fn async_generator(definition:&Value)->bool{kind(definition)=="AsyncFunctionDef"&&generator_body(definition)}
pub(super) fn sync_generator(definition:&Value)->bool{matches!(kind(definition),"FunctionDef"|"Lambda")&&generator_body(definition)}
pub(super) fn sync_context_declaration(definition:&Value)->bool{
 sync_generator(definition)&&definition["decorator_list"].as_array().is_some_and(|a|a.len()==1&&a[0]["_asterionSourceAsyncIdentity"]["module"]=="contextlib"&&a[0]["_asterionSourceAsyncIdentity"]["symbol"]=="contextmanager"&&a[0]["_asterionSourceAsyncIdentity"]["isolatedVirtualLifecycleOnly"]==true)
}
pub(super) fn async_context_declaration(definition:&Value)->bool{
 async_generator(definition)&&definition["decorator_list"].as_array().is_some_and(|a|a.len()==1&&a[0]["_asterionSourceAsyncIdentity"]["module"]=="contextlib"&&a[0]["_asterionSourceAsyncIdentity"]["symbol"]=="asynccontextmanager"&&a[0]["_asterionSourceAsyncIdentity"]["isolatedVirtualLifecycleOnly"]==true)
}
pub(super) fn general_decorators(definition:&Value)->bool{definition["decorator_list"].as_array().is_some_and(|a|!a.is_empty())&&!sync_context_declaration(definition)&&!async_context_declaration(definition)}
pub(super) fn memoized_definition(definition:&Value)->bool{general_decorators(definition)||super::python_module_state::dynamic_defaults(definition)}
fn decorator_initializer(symbol:&str)->String{format!("$python-native-definition-decorator-init:{symbol}")}
fn decorator_identity(symbol:&str)->String{format!("$python-native-definition-decorated:{symbol}")}
pub(super) fn generator_request(value:Value,argument:Value,mode:&str)->Value{json!({"op":"source.async.generator_request","value":value,"argument":argument,"mode":mode})}
fn parameters(function:&Value)->BTreeSet<String>{Signature::read(function).map(|s|s.parameters().into_iter().collect()).unwrap_or_default()}
/// Nonlocal/global declarations belong only to the immediate lexical frame.
pub(super) fn declaration_names(node:&Value,kind_name:&str,out:&mut BTreeSet<String>){
 if matches!(kind(node),"FunctionDef"|"AsyncFunctionDef"|"Lambda"|"ClassDef"){return;}
 if kind(node)==kind_name{out.extend(node["names"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));return;}
 match node{Value::Array(a)=>for n in a{declaration_names(n,kind_name,out)},Value::Object(o)=>for n in o.values(){declaration_names(n,kind_name,out)},_=>{}}
}
fn own_names(function:&Value)->BTreeSet<String>{let mut owned=parameters(function);declared_locals(&function["body"],&mut owned);let mut outer=BTreeSet::new();declaration_names(&function["body"],"Nonlocal",&mut outer);declaration_names(&function["body"],"Global",&mut outer);owned.retain(|n|!outer.contains(n));owned}
fn scan_free(node:&Value,bound:&BTreeSet<String>,out:&mut BTreeSet<String>){
 if kind(node)=="Name"&&kind(&node["ctx"])=="Load"{if let Some(n)=node["id"].as_str(){if !bound.contains(n){out.insert(n.into());}}return;}
 if matches!(kind(node),"FunctionDef"|"AsyncFunctionDef"|"Lambda"){
  for field in ["defaults","kw_defaults"]{for default in node["args"][field].as_array().into_iter().flatten(){scan_free(default,bound,out);}}for decorator in node["decorator_list"].as_array().into_iter().flatten(){scan_free(decorator,bound,out);}
  for n in free_names(node){if !bound.contains(&n){out.insert(n);}}return;
 }
 if kind(node)=="ClassDef"{return;}
 if matches!(kind(node),"ListComp"|"DictComp"|"SetComp"|"GeneratorExp"){
  let mut inner=bound.clone();for generator in node["generators"].as_array().into_iter().flatten(){scan_free(&generator["iter"],&inner,out);target_names(&generator["target"],&mut inner);for guard in generator["ifs"].as_array().into_iter().flatten(){scan_free(guard,&inner,out);}}
  for field in ["elt","key","value"]{scan_free(&node[field],&inner,out);}return;
 }
 match node{Value::Array(a)=>for n in a{scan_free(n,bound,out)},Value::Object(o)=>for n in o.values(){scan_free(n,bound,out)},_=>{}}
}
fn free_names(function:&Value)->BTreeSet<String>{let mut free=BTreeSet::new();let bound=own_names(function);scan_free(&function["body"],&bound,&mut free);declaration_names(&function["body"],"Nonlocal",&mut free);let mut global=BTreeSet::new();declaration_names(&function["body"],"Global",&mut global);free.retain(|n|!global.contains(n));free}
fn captured_locals(body:&Value,owned:&BTreeSet<String>)->BTreeSet<String>{
 fn scan(n:&Value,owned:&BTreeSet<String>,out:&mut BTreeSet<String>){if matches!(kind(n),"FunctionDef"|"AsyncFunctionDef"|"Lambda"){out.extend(free_names(n).into_iter().filter(|n|owned.contains(n)));for field in ["defaults","kw_defaults"]{for default in n["args"][field].as_array().into_iter().flatten(){scan(default,owned,out);}}for decorator in n["decorator_list"].as_array().into_iter().flatten(){scan(decorator,owned,out);}return;}if kind(n)=="ClassDef"{return;}if matches!(kind(n),"ListComp"|"DictComp"|"GeneratorExp")&&(kind(n)=="GeneratorExp"||super::python_async_comprehensions::required(n)){let mut free=BTreeSet::new();scan_free(n,&BTreeSet::new(),&mut free);out.extend(free.into_iter().filter(|name|owned.contains(name)));return;}match n{Value::Array(a)=>for n in a{scan(n,owned,out)},Value::Object(o)=>for n in o.values(){scan(n,owned,out)},_=>{}}}
 let mut out=BTreeSet::new();scan(body,owned,&mut out);out
}
fn signature_layout(signature:&Signature)->Value{json!({"positional":signature.positional,"positionalOnly":signature.positional_only,"keywordOnly":signature.keyword_only,"vararg":signature.vararg,"kwarg":signature.kwarg,"defaults":{}})}
fn dispatch_tree(rows:&[(String,Value)],selector:&Value,failure:&Value)->Value{
 if rows.is_empty(){return failure.clone();}let middle=rows.len()/2;let (id,branch)=&rows[middle];let key=constant(json!(id));let equal=raw_equal(selector.clone(),key.clone());
 if rows.len()==1{return choose(equal,branch.clone(),failure.clone());}
 let less=source_value("compare.Lt",vec![selector.clone(),key]);choose(equal,branch.clone(),choose(less,dispatch_tree(&rows[..middle],selector,failure),dispatch_tree(&rows[middle+1..],selector,failure)))
}
fn descriptor(target:&str,captures:Vec<Value>,defaults:Value)->Value{record([("schema".into(),constant(json!(CALLABLE_SCHEMA))),("target".into(),constant(json!(target))),("captures".into(),json!({"op":"array","items":captures})),("defaults".into(),defaults)])}
impl Compiler<'_>{
 pub(super) fn prepare_runtime_frame(&mut self,signature:&Signature,body:&Value,mut scope:Scope)->Result<(Scope,Vec<Value>),String>{
  let mut owned=signature.parameters().into_iter().collect::<BTreeSet<_>>();declared_locals(body,&mut owned);let mut outer=BTreeSet::new();declaration_names(body,"Nonlocal",&mut outer);declaration_names(body,"Global",&mut outer);owned.retain(|n|!outer.contains(n));
  let mut bindings=vec![];
  // A shared original object investigation enters with an external heap
  // snapshot only at the selected source boundary. Every reached original
  // source method and its live async adapters retain one lexical world
  // address instead of copying a competing snapshot at coroutine creation.
  if self.virtual_source_overlay{
   for n in signature.parameters().into_iter().filter(|n|n.starts_with("__asterion_owned_identity_heap_")||n.starts_with("__asterion_owned_identity_root_heap_")||n.starts_with("__asterion_owned_identity_constructor_heap_")||n.starts_with("__asterion_owned_identity_parent_trace_")){
    let prior=scope.get(&n).cloned().ok_or("E_INTEGRITY: original shared world argument missing")?;let alias=self.fresh();let value=if prior["op"]=="input"{cell_new(prior,true)}else{prior};bindings.push(json!({"name":alias,"value":value}));scope.insert(n,json!({CELL:variable(&alias)}));
   }
   if let Some((_,trace))=super::python_protected::shared_world_slots(body){if let Some(prior)=scope.get(&trace){if prior.get(CELL).is_none(){let alias=self.fresh();bindings.push(json!({"name":alias,"value":cell_new(constant(json!([])),true)}));scope.insert(trace,json!({CELL:variable(&alias)}));}}}
  }
  if self.mutable_source_values{for n in signature.parameters(){let Some(prior)=scope.get(&n).cloned()else{continue;};let value=if prior["op"]=="input"{let value=self.source_import(prior);if signature.vararg.as_deref()==Some(n.as_str()){self.source_read(value)}else{value}}else if let Some(pair)=prior.get(OPTIONAL).filter(|pair|pair["op"]=="input"){
    let (b,pair)=self.expression_once(pair.clone());bindings.push(b);let present=at(pair.clone(),json!(0));let value=self.source_import(at(pair,json!(1)));let alias=self.fresh();bindings.push(json!({"name":alias,"value":{"op":"array","items":[present,value]}}));scope.insert(n,optional_binding(variable(&alias)));continue;
   }else if signature.kwarg.as_deref()==Some(n.as_str()){self.source_new(prior)}else{continue;};let alias=self.fresh();bindings.push(json!({"name":alias,"value":value}));scope.insert(n,variable(&alias));}}
  for n in captured_locals(body,&owned){let prior=scope.get(&n).cloned().unwrap_or_else(||json!({UNBOUND:true}));if prior.get(CELL).is_some(){continue;}
   if prior.get(OPTIONAL).is_some(){return Err("E_SCOPE: captured omitted-Ellipsis parameter requires exact sentinel cell projection".into());}
   let initialized=prior.get(UNBOUND).is_none();let initial=if initialized{ordinary_binding(&prior)?}else{null()};let alias=self.fresh();bindings.push(json!({"name":alias,"value":cell_new(initial,initialized)}));scope.insert(n,json!({CELL:variable(&alias)}));
  }Ok((scope,bindings))
 }
 fn defaults_at_definition(&mut self,signature:&Signature,scope:&Scope,owner:Option<&str>,depth:usize)->Result<Value,String>{
  let mut bindings=vec![];let mut defaults=BTreeMap::new();
  for formal in signature.positional.iter().chain(&signature.keyword_only){let Some(default)=signature.defaults.get(formal)else{continue;};let value=if ellipsis(default){record([("kind".into(),constant(json!("ellipsis")))])}else{let actual=if let Some(owner)=owner.filter(|_|literal_default(default).is_ok()){self.source_default(owner,formal,default)?}else{self.expression(default,scope,depth+1)?};let(b,v)=self.expression_once(actual);bindings.push(b);record([("kind".into(),constant(json!("json"))),("value".into(),v)])};defaults.insert(formal.clone(),value);}
  Ok(local(bindings,record(defaults)))
 }
 pub(super) fn runtime_signature_metadata(&mut self,signature:&Signature,owner:&str,depth:usize)->Result<Value,String>{let defaults=self.defaults_at_definition(signature,&Scope::new(),Some(owner),depth+1)?;Ok(json!({"op":"merge","replace":true,"args":[constant(signature_layout(signature)),record([("defaults".into(),defaults)])]}))}
 fn apply_original_decorators(&mut self,definition:&Value,scope:&Scope,raw:Value,depth:usize)->Result<Value,String>{
  if !general_decorators(definition){return Ok(raw);}if depth>256{return Err("E_RESOURCE: original source decorator composition nesting".into());}
  self.runtime_dispatch_used=true;
  let mut bindings=vec![];let mut evaluated=vec![];
  // Decorator expressions evaluate in lexical order, before function
  // defaults. The original callable value is then transformed from the
  // innermost decorator outward, retaining actual captured state.
  for decorator in definition["decorator_list"].as_array().ok_or("E_SYNTAX: original decorators")?{let value=self.expression(decorator,scope,depth+1)?;let(b,v)=self.expression_once(value);bindings.push(b);evaluated.push(v);}
  let (binding,mut result)=self.expression_once(raw);bindings.push(binding);
  for decorator in evaluated.into_iter().rev(){let call=json!({"op":"call","name":DISPATCH,"args":[decorator,{"op":"array","items":[result]},constant(json!({}))]});let(b,v)=self.expression_once(call);bindings.push(b);result=v;}
  Ok(local(bindings,result))
 }
 pub(super) fn runtime_named_callable(&mut self,id:&str,depth:usize)->Result<Value,String>{
  let definition=self.definitions.get(id).ok_or("E_SCOPE: original callable declaration unavailable")?.clone();let signature=Signature::read(&definition)?;if (async_context_declaration(&definition)||sync_context_declaration(&definition))&&!self.original_repository_link{return Err("E_SCOPE: context decorator requires exact original repository import authority".into());}
  self.runtime_callables.entry(id.into()).or_insert_with(||RuntimeCallable{signature:signature.clone(),captures:vec![],asynchronous:kind(&definition)=="AsyncFunctionDef",generator:async_generator(&definition)||sync_generator(&definition),context_manager:async_context_declaration(&definition)||sync_context_declaration(&definition)});
  if self.module_initialization||memoized_definition(&definition){
   let initializer=decorator_initializer(id);let identity=decorator_identity(id);
   if !self.functions.contains_key(&initializer)&&!self.active.contains(&initializer){
    self.active.insert(initializer.clone());self.function(id)?;
    let defaults=self.defaults_at_definition(&signature,&Scope::new(),Some(id),depth+1)?;let raw=descriptor(id,vec![],defaults);
    let value=self.apply_original_decorators(&definition,&Scope::new(),raw,depth+1)?;self.functions.insert(initializer.clone(),json!({"parameters":[],"body":value}));self.active.remove(&initializer);
   }
   return Ok(json!({"op":"source.cell.memo-read","identity":identity}));
  }
  self.function(id)?;let defaults=self.defaults_at_definition(&signature,&Scope::new(),Some(id),depth+1)?;Ok(descriptor(id,vec![],defaults))
 }
 /// Initialize each reached original module binding once at declaration
 /// time, before the selected entry executes. A decorator referencing a
 /// later decorated binding observes its actual missing initialization.
 pub(super) fn initialize_original_callable(&mut self,id:&str)->Result<Option<Value>,String>{
  if !self.definitions.get(id).is_some_and(|d|self.module_initialization||memoized_definition(d)){return Ok(None);}
  self.runtime_named_callable(id,0)?;let value=json!({"op":"source.cell.memo","identity":decorator_identity(id),"value":{"op":"call","name":decorator_initializer(id),"args":[]}});let(b,_)=self.expression_once(value);Ok(Some(b))
 }
 pub(super) fn initialize_original_decorators(&mut self,request:&Value)->Result<Vec<Value>,String>{
  let mut order=request["sourceDefinitionOrder"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();
  let mut missing=self.definitions.iter().filter(|(id,d)|memoized_definition(d)&&!order.contains(id)).map(|(id,d)|(d["lineno"].as_u64().unwrap_or(u64::MAX),id.clone())).collect::<Vec<_>>();missing.sort();order.extend(missing.into_iter().map(|(_,id)|id));
  let mut seen=BTreeSet::new();let mut bindings=vec![];
  for id in order{if !seen.insert(id.clone()){continue;}if let Some(binding)=self.initialize_original_callable(&id)?{bindings.push(binding);}}
  Ok(bindings)
 }
 pub(super) fn call_decorated_entry(&mut self,id:&str,signature:&Signature)->Result<Value,String>{
  self.runtime_dispatch_used=true;let callable=self.runtime_named_callable(id,0)?;let (binding,callable)=self.expression_once(callable);let mut bindings=vec![binding];
  let input=|name:&str|json!({"op":"input","path":format!("/{}",analysis::escape(name))});
  let mut positional=constant(json!([]));let mut named=constant(json!({}));let mut gap=constant(json!(false));
  for (index,n) in signature.positional.iter().enumerate(){
   let (b,pair)=self.expression_once(input(n));bindings.push(b);
   let (present,value)=if signature.sentinel(n){(at(pair.clone(),json!(0)),self.source_import(at(pair,json!(1))))}else{(constant(json!(true)),self.source_import(pair))};
   let(b,value)=self.expression_once(value);bindings.push(b);
   let append=json!({"op":"concat","args":[positional.clone(),{"op":"array","items":[value.clone()]}]});
   let gap_append=if index<signature.positional_only{typed_failure("TypeError","original positional-only argument follows an omitted positional-only binding")}else{positional.clone()};
   let next=choose(present.clone(),choose(gap.clone(),gap_append,append),positional);let(b,v)=self.expression_once(next);bindings.push(b);positional=v;
   if index>=signature.positional_only{let part=record([(n.clone(),value)]);let next=choose(json!({"op":"and","items":[gap.clone(),present.clone()]}),source_value("merge_keywords",vec![named.clone(),part]),named);let(b,v)=self.expression_once(next);bindings.push(b);named=v;}
   let next_gap=json!({"op":"or","items":[gap,{"op":"not","value":present}]});let(b,v)=self.expression_once(next_gap);bindings.push(b);gap=v;
  }
  if let Some(vararg)=&signature.vararg{let values=self.source_import(input(vararg));let(b,values)=self.expression_once(self.source_read(values));bindings.push(b);let empty=raw_equal(json!({"op":"length","value":values.clone()}),constant(json!(0)));let invalid=json!({"op":"and","items":[gap,{"op":"not","value":empty}]});let next=choose(invalid,typed_failure("TypeError","extra original positional arguments cannot follow omitted positional binding"),json!({"op":"concat","args":[positional,values]}));let(b,v)=self.expression_once(next);bindings.push(b);positional=v;}
  for n in &signature.keyword_only{let(b,pair)=self.expression_once(input(n));bindings.push(b);let (present,value)=if signature.sentinel(n){(at(pair.clone(),json!(0)),self.source_import(at(pair,json!(1))))}else{(constant(json!(true)),self.source_import(pair))};let part=record([(n.clone(),value)]);let next=choose(present,source_value("merge_keywords",vec![named.clone(),part]),named);let(b,v)=self.expression_once(next);bindings.push(b);named=v;}
  if let Some(kwarg)=&signature.kwarg{let more=self.source_import(input(kwarg));named=source_value("merge_keywords",vec![named,self.source_read(more)]);}
  Ok(local(bindings,json!({"op":"call","name":DISPATCH,"args":[callable,positional,named]})))
 }
 pub(super) fn runtime_local_callable(&mut self,definition:&Value,scope:&Scope,depth:usize)->Result<Value,String>{
  if depth>256{return Err("E_RESOURCE: source lexical capture nesting".into());}let signature=Signature::read(definition)?;if (async_context_declaration(definition)||sync_context_declaration(definition))&&!self.original_repository_link{return Err("E_SCOPE: async context decorator requires exact original repository import authority".into());}
  let mut names=vec![];let mut captures=vec![];let mut kinds=vec![];
  for n in free_names(definition){if let Some(value)=scope.get(&n){if let Some(cell)=value.get(CELL){names.push(n);captures.push(cell.clone());kinds.push(true);}else if value.get(UNBOUND).is_some(){return Err("E_SCOPE: lexical capture of an unbound name lacks allocated source cell".into());}else if let Some(original)=value.get(CALLABLE).and_then(Value::as_str){names.push(n);captures.push(self.runtime_named_callable(original,depth+1)?);kinds.push(false);}else if value.get(CLOSURE).is_some(){return Err("E_SCOPE: obsolete non-cell closure capture cannot preserve escaping identity".into());}else{names.push(n);captures.push(ordinary_binding(value)?);kinds.push(false);}}}
  let mut declared_nonlocal=BTreeSet::new();declaration_names(&definition["body"],"Nonlocal",&mut declared_nonlocal);if declared_nonlocal.iter().any(|n|!scope.get(n).is_some_and(|v|v.get(CELL).is_some())){return Err("E_SCOPE: nonlocal name has no actual enclosing lexical cell".into());}
  let source_identity=json!({"definition":definition,"capturedNames":names,"captureCells":kinds});let id=format!("$python-source-closure:{}",digest("control.python.source-closure-declaration",&source_identity)?);
  let capture_params=(0..names.len()).map(|i|format!("$python-capture:{i}")).collect::<Vec<_>>();let defaults=self.defaults_at_definition(&signature,scope,None,depth+1)?;
  if !self.functions.contains_key(&id)&&!self.active.contains(&id){
   self.runtime_callables.insert(id.clone(),RuntimeCallable{signature:signature.clone(),captures:capture_params.clone(),asynchronous:kind(definition)=="AsyncFunctionDef",generator:async_generator(definition)||sync_generator(definition),context_manager:async_context_declaration(definition)||sync_context_declaration(definition)});self.active.insert(id.clone());
   let mut inner=Scope::new();for ((n,p),cell) in names.iter().zip(&capture_params).zip(&kinds){inner.insert(n.clone(),if *cell{json!({CELL:variable(p)})}else{variable(p)});}
   let inner=self.function_scope(&signature,&definition["body"],inner,false);let (inner,prelude)=self.prepare_runtime_frame(&signature,&definition["body"],inner)?;
   let body=if kind(definition)=="Lambda"{self.expression(&definition["body"],&inner,depth+1)?}else{self.owned_function_body(definition["body"].as_array().ok_or("E_SYNTAX: original nested function statements")?,inner)?};
   let params=capture_params.iter().cloned().chain(signature.parameters()).collect::<Vec<_>>();self.functions.insert(id.clone(),json!({"parameters":params,"body":local(prelude,body)}));self.active.remove(&id);self.specializations.insert(id.clone(),source_identity);
  }
  let raw=descriptor(&id,captures,defaults);self.apply_original_decorators(definition,scope,raw,depth+1)
 }
 pub(super) fn runtime_define_statement(&mut self,definition:&Value,scope:&mut Scope,owned:&mut BTreeSet<String>,depth:usize)->Result<Vec<Value>,String>{let name=name(&definition["name"])?;let value=self.runtime_local_callable(definition,scope,depth+1)?;self.bind_target(&json!({"_type":"Name","id":name,"ctx":{"_type":"Store"}}),value,scope,owned)}
 pub(super) fn runtime_call(&mut self,callee:Value,args:&[Value],keywords:&[Value],scope:&Scope,depth:usize)->Result<Value,String>{
  self.runtime_dispatch_used=true;let (first,callee)=self.expression_once(callee);let mut bindings=vec![first];let mut positional=constant(json!([]));let mut named=constant(json!({}));
  for node in args{let value=if kind(node)=="Starred"{let value=self.expression(&node["value"],scope,depth+1)?;self.finite_iterable(value,false)}else{json!({"op":"array","items":[self.expression(node,scope,depth+1)?]})};let(b,v)=self.expression_once(json!({"op":"concat","args":[positional,value]}));bindings.push(b);positional=v;}
  for kw in keywords{let value=self.expression(&kw["value"],scope,depth+1)?;let part=if let Some(name)=kw["arg"].as_str(){record([(name.to_owned(),value)])}else{self.source_read(value)};let(b,v)=self.expression_once(source_value("merge_keywords",vec![named,part]));bindings.push(b);named=v;}
  Ok(local(bindings,json!({"op":"call","name":DISPATCH,"args":[callee,positional,named]})))
 }
 pub(super) fn runtime_await(&mut self,coroutine:Value)->Result<Value,String>{
  self.runtime_await_used=true;let (binding,coroutine)=self.expression_once(coroutine);let schema=choose(is_type(coroutine.clone(),"object"),get_field(coroutine.clone(),"schema",null()),null());
  let direct=raw_equal(schema.clone(),constant(json!(COROUTINE_SCHEMA)));let group=raw_equal(schema.clone(),constant(json!(GROUP_SCHEMA)));let task=raw_equal(schema,constant(json!(TASK_SCHEMA)));
  let payload=json!({"op":"source.cell.take","value":field(coroutine.clone(),"cell")});let awaited=json!({"op":"call","name":AWAIT,"args":[payload]});let native=json!({"op":"source.async.await","value":coroutine});let grouped=if self.virtual_source_overlay{json!({"op":"source.container.read","value":native.clone()})}else{native.clone()};
  Ok(local(vec![binding],choose(direct,awaited,choose(group,grouped,choose(task,native,typed_failure("TypeError","source object is not an admitted awaitable"))))))
 }
 pub(super) fn source_generator_yield(&mut self,value:Value)->Value{self.runtime_await_used=true;json!({"op":"source.async.generator_yield","value":value})}
 pub(super) fn source_async_iterator(&mut self,value:Value)->Value{self.runtime_await_used=true;let(b,v)=self.expression_once(value);let schema=choose(is_type(v.clone(),"object"),get_field(v.clone(),"schema",null()),null());local(vec![b],choose(raw_equal(schema,constant(json!(GENERATOR_SCHEMA))),v,typed_failure("TypeError","source object does not implement an admitted asynchronous iterator protocol")))}
 pub(super) fn source_generator_request(&mut self,value:Value,argument:Value,mode:&str,default:Option<Value>)->Value{
  self.runtime_await_used=true;let value=self.source_async_iterator(value);let payload=record([("target".into(),constant(json!(GEN_REQUEST_TARGET))),("arguments".into(),json!({"op":"array","items":[value,argument,constant(json!(mode)),constant(json!(default.is_some())),default.unwrap_or_else(null)]}))]);
  record([("schema".into(),constant(json!(COROUTINE_SCHEMA))),("cell".into(),cell_new(payload,true))])
 }
 pub(super) fn runtime_generator_method(&mut self,node:&Value,method:&str,args:&[Value],keywords:&[Value],scope:&Scope,depth:usize)->Result<Option<Value>,String>{
  if !matches!(method,"__aiter__"|"__anext__"|"asend"|"athrow"|"aclose"|"__iter__"|"__next__"|"send"|"throw"|"close"){return Ok(None);}
  let arity=if matches!(method,"asend"|"athrow"|"send"|"throw"){1}else{0};if !keywords.is_empty()||args.len()!=arity{return Err("E_TYPE: source async generator lifecycle method arity".into());}
  let source=self.expression(&node["func"]["value"],scope,depth+1)?;
  if method=="__aiter__"{return Ok(Some(self.source_async_iterator(source)));}
  if method=="__iter__"{return Ok(Some(self.source_sync_iterator(source)));}
  if method=="__next__"{return Ok(Some(self.source_sync_next(source)));}
  let asynchronous=matches!(method,"__anext__"|"asend"|"athrow"|"aclose");
  let mode=match method{"asend"|"send"=>"send","athrow"|"throw"=>"throw","aclose"|"close"=>"close",_=>"next"};
  let argument=if mode=="throw"{
   let raw=&args[0];if kind(raw)=="Name"&&super::python_protected::exception_class_name(raw["id"].as_str().unwrap_or(""))&&!scope.contains_key(raw["id"].as_str().unwrap_or(""))&&!self.definitions.contains_key(raw["id"].as_str().unwrap_or("")){self.protected_raise_value(&json!({"_type":"Raise","exc":{"_type":"Call","func":raw,"args":[],"keywords":[]},"cause":null}),scope,depth+1)?}else if kind(raw)=="Call"&&kind(&raw["func"])=="Name"&&super::python_protected::exception_class_name(raw["func"]["id"].as_str().unwrap_or(""))&&!scope.contains_key(raw["func"]["id"].as_str().unwrap_or(""))&&!self.definitions.contains_key(raw["func"]["id"].as_str().unwrap_or("")){self.protected_raise_value(&json!({"_type":"Raise","exc":raw,"cause":null}),scope,depth+1)?}
   else{let argument=self.expression(raw,scope,depth+1)?;let(b,v)=self.expression_once(argument);local(vec![b],choose(is_type(v.clone(),"object"),get_field(v,EXCEPTION_VALUE,null()),null()))}
  }else if let Some(raw)=args.first(){self.expression(raw,scope,depth+1)?}else{null()};
  if asynchronous{Ok(Some(self.source_generator_request(source,argument,mode,None)))}else{let (binding,v)=self.expression_once(source);let schema=choose(is_type(v.clone(),"object"),get_field(v.clone(),"schema",null()),null());let request=generator_request(v,argument,mode);Ok(Some(local(vec![binding],choose(raw_equal(schema,constant(json!(super::python_sync_generators::GENERATOR_SCHEMA))),request,typed_failure("AttributeError","source object does not implement a synchronous generator method")))))}
 }
 pub(super) fn source_run_lifecycle(&mut self,body:Value)->Value{
  let (enter,_)=self.expression_once(json!({"op":"source.async.enter"}));let (completed,outcome)=self.expression_once(json!({"op":"source.try","value":body}));let (cleanup,_)=self.expression_once(json!({"op":"source.async.close"}));
  let result=choose(field(outcome.clone(),"accepted"),field(outcome.clone(),"value"),json!({"op":"source.raise","value":field(outcome,"exception")}));local(vec![enter,completed,cleanup],result)
 }
 pub(super) fn source_run_shared_lifecycle(&mut self,body:Value,heap:Value,trace:Value)->Value{
  let (enter,_)=self.expression_once(json!({"op":"source.async.enter"}));let (completed,outcome)=self.expression_once(json!({"op":"source.try","value":body}));let (prior_binding,prior)=self.expression_once(json!({"op":"length","value":cell_read(trace.clone())}));
  let (cleanup,_)=self.expression_once(json!({"op":"source.async.close"}));
  let packet=source_value("shared_refresh_return",vec![field(outcome.clone(),"value"),cell_read(heap),cell_read(trace),prior]);let result=choose(field(outcome.clone(),"accepted"),packet,json!({"op":"source.raise","value":field(outcome,"exception")}));
  local(vec![enter,completed,prior_binding,cleanup],result)
 }
 fn source_async_intrinsic(&mut self,symbol:&str,params:Vec<Value>)->Result<Value,String>{
  self.runtime_await_used=true;match symbol{
   "sleep"=>{self.runtime_sleep_used=true;let task=record([("target".into(),constant(json!(SLEEP_TARGET))),("arguments".into(),json!({"op":"array","items":params}))]);Ok(record([("schema".into(),constant(json!(COROUTINE_SCHEMA))),("cell".into(),cell_new(task,true))]))},
   "create_task"|"ensure_future"=>{let awaitable=params.first().cloned().ok_or("E_TYPE: source task awaitable")?;let context=params.get(if symbol=="create_task"{2}else{1}).cloned().unwrap_or_else(null);let name=if symbol=="create_task"{params.get(1).cloned().unwrap_or_else(null)}else{null()};let spawned=json!({"op":"source.async.spawn","value":awaitable,"name":name,"reuse":symbol=="ensure_future"});Ok(choose(raw_equal(context,null()),spawned,typed_failure("TypeError","external event loop or context is not part of original isolated source scheduling")))},
   "gather"=>Ok(json!({"op":"source.async.gather","value":params.get(1).cloned().ok_or("E_TYPE: source gather awaitables")?,"returnExceptions":self.source_truth(params.first().cloned().ok_or("E_TYPE: source gather exception mode")?)})),
   "run"=>{let main=params.first().cloned().ok_or("E_TYPE: source run awaitable")?;let loop_factory=params.get(2).cloned().unwrap_or_else(null);let result=self.runtime_await(main)?;let result=self.source_run_lifecycle(result);Ok(choose(raw_equal(loop_factory,null()),result,typed_failure("TypeError","external event-loop factory is outside isolated source scheduling")))},
   "current_task"=>{let loop_value=params.first().cloned().unwrap_or_else(null);Ok(choose(raw_equal(loop_value,null()),json!({"op":"source.async.current"}),typed_failure("TypeError","external event loop is not part of isolated source scheduling")))},
   _=>Err("E_SCOPE: original asyncio callable has no isolated source lifecycle semantics".into())
  }
 }
 pub(super) fn runtime_async_builtin(&mut self,symbol:&str,depth:usize)->Result<Value,String>{
  let id=format!("$python-native-async-builtin:{symbol}");let definition=match symbol{
   "sleep"=>Signature{positional:vec!["delay".into(),"result".into()],positional_only:0,keyword_only:vec![],vararg:None,kwarg:None,defaults:BTreeMap::from([("result".into(),json!({"_type":"Constant","value":Value::Null}))])},
   "create_task"=>Signature{positional:vec!["coro".into()],positional_only:0,keyword_only:vec!["name".into(),"context".into()],vararg:None,kwarg:None,defaults:BTreeMap::from([("name".into(),json!({"_type":"Constant","value":Value::Null})),("context".into(),json!({"_type":"Constant","value":Value::Null}))])},
   "ensure_future"=>Signature{positional:vec!["coro_or_future".into()],positional_only:0,keyword_only:vec!["loop".into()],vararg:None,kwarg:None,defaults:BTreeMap::from([("loop".into(),json!({"_type":"Constant","value":Value::Null}))])},
   "run"=>Signature{positional:vec!["main".into()],positional_only:0,keyword_only:vec!["debug".into(),"loop_factory".into()],vararg:None,kwarg:None,defaults:BTreeMap::from([("debug".into(),json!({"_type":"Constant","value":Value::Null})),("loop_factory".into(),json!({"_type":"Constant","value":Value::Null}))])},
   "gather"=>Signature{positional:vec![],positional_only:0,keyword_only:vec!["return_exceptions".into()],vararg:Some("awaitables".into()),kwarg:None,defaults:BTreeMap::from([("return_exceptions".into(),json!({"_type":"Constant","value":false}))])},
   "current_task"=>Signature{positional:vec!["loop".into()],positional_only:0,keyword_only:vec![],vararg:None,kwarg:None,defaults:BTreeMap::from([("loop".into(),json!({"_type":"Constant","value":Value::Null}))])},
   _=>return Err("E_SCOPE: no isolated source lifecycle for original async import".into())};
  if !self.functions.contains_key(&id){let params=definition.parameters();let body=self.source_async_intrinsic(symbol,params.iter().map(|n|variable(n)).collect())?;self.functions.insert(id.clone(),json!({"parameters":params,"body":body}));self.runtime_callables.insert(id.clone(),RuntimeCallable{signature:definition.clone(),captures:vec![],asynchronous:false,generator:false,context_manager:false});}
  let defaults=self.defaults_at_definition(&definition,&Scope::new(),None,depth+1)?;Ok(descriptor(&id,vec![],defaults))
 }
 pub(super) fn runtime_task_method(&mut self,node:&Value,method:&str,args:&[Value],keywords:&[Value],scope:&Scope,depth:usize)->Result<Option<Value>,String>{
  if !matches!(method,"cancel"|"done"|"cancelled"|"result"|"exception"|"get_name"|"set_name"){return Ok(None);}if !keywords.is_empty()||args.len()!=if method=="set_name"{1}else{0}{return Err("E_SCOPE: source native task method requires its exact lifecycle binding".into());}let receiver=self.expression(&node["func"]["value"],scope,depth+1)?;let argument=if let Some(value)=args.first(){self.expression(value,scope,depth+1)?}else{null()};Ok(Some(json!({"op":"source.async.task_method","value":receiver,"argument":argument,"method":method})))
 }
 pub(super) fn finish_runtime_dispatch(&mut self){
  let targets=self.runtime_callables.clone();
  if self.runtime_dispatch_used{
   let callee=variable("closure");let positional=variable("positional");let named=variable("named");let failure=typed_failure("TypeError","source callable is not an admitted original declaration");let mut branches=vec![];
   for (id,target) in &targets{let bound_name=self.fresh();let bound=variable(&bound_name);let signature=json!({"op":"merge","replace":true,"args":[constant(signature_layout(&target.signature)),record([("defaults".into(),field(callee.clone(),"defaults"))])]});let binding=json!({"name":bound_name,"value":source_value("bind_call",vec![positional.clone(),named.clone(),signature])});
    let captures=field(callee.clone(),"captures");let args=target.captures.iter().enumerate().map(|(i,_)|at(captures.clone(),json!(i))).chain(target.signature.parameters().iter().enumerate().map(|(i,_)|at(bound.clone(),json!(i)))).collect::<Vec<_>>();
    let branch=if target.asynchronous||target.generator{let task=record([("target".into(),constant(json!(id))),("arguments".into(),json!({"op":"array","items":args}))]);if target.generator{let generator=json!({"op":"source.async.generator_new","value":task,"synchronous":!target.asynchronous});if target.context_manager{record([("schema".into(),constant(json!(if target.asynchronous{ASYNC_CONTEXT_SCHEMA}else{super::python_sync_generators::CONTEXT_SCHEMA}))),("generator".into(),generator),("entry".into(),cell_new(constant(json!(true)),true))])}else{generator}}else{record([("schema".into(),constant(json!(COROUTINE_SCHEMA))),("cell".into(),cell_new(task,true))])}}else{json!({"op":"call","name":id,"args":args})};
    branches.push((id.clone(),local(vec![binding],branch)));
   }
   let body=dispatch_tree(&branches,&field(callee.clone(),"target"),&failure);
   let valid=choose(is_type(callee.clone(),"object"),raw_equal(get_field(callee,"schema",null()),constant(json!(CALLABLE_SCHEMA))),constant(json!(false)));
   self.functions.insert(DISPATCH.into(),json!({"parameters":["closure","positional","named"],"body":choose(valid,body,typed_failure("TypeError","source value is not callable"))}));
  }
  if self.runtime_await_used||targets.values().any(|target|target.asynchronous||target.generator){
   self.functions.insert(GROUP_JOIN.into(),json!({"parameters":["group"],"body":{"op":"source.async.group_join","value":variable("group")}}));
   let task=variable("task");let failure=typed_failure("TypeError","source coroutine has no original asynchronous declaration");let mut branches=vec![];
   for (id,target) in targets.iter().filter(|(_,r)|r.asynchronous||r.generator){let actuals=field(task.clone(),"arguments");let args=(0..target.captures.len()+target.signature.parameters().len()).map(|i|at(actuals.clone(),json!(i))).collect::<Vec<_>>();branches.push((id.clone(),json!({"op":"call","name":id,"args":args})));}
   let actuals=field(task.clone(),"arguments");let generator=at(actuals.clone(),json!(0));let argument=at(actuals.clone(),json!(1));let mode=at(actuals.clone(),json!(2));let has_default=at(actuals.clone(),json!(3));let default=at(actuals,json!(4));
   let mut pull=typed_failure("TypeError","unknown source async generator awaitable");for name in ["next","send","throw","close"]{pull=choose(raw_equal(mode.clone(),constant(json!(name))),generator_request(generator.clone(),argument.clone(),name),pull);}
   let (binding,outcome)=self.expression_once(json!({"op":"source.try","value":pull}));let error=field(outcome.clone(),"exception");let stop=json!({"op":"source.exception-matches","value":error.clone(),"classes":constant(json!(["StopAsyncIteration"]))});let fallback=choose(has_default,choose(stop,default,json!({"op":"source.raise","value":error.clone()})),json!({"op":"source.raise","value":error}));
   branches.push((GEN_REQUEST_TARGET.into(),local(vec![binding],choose(field(outcome.clone(),"accepted"),field(outcome,"value"),fallback))));
   if self.runtime_sleep_used{let args=field(task.clone(),"arguments");branches.push((SLEEP_TARGET.into(),json!({"op":"source.async.sleep","value":at(args.clone(),json!(0)),"result":at(args,json!(1))})));}
   branches.sort_by(|a,z|a.0.cmp(&z.0));
   let body=dispatch_tree(&branches,&field(task,"target"),&failure);
   self.functions.insert(AWAIT.into(),json!({"parameters":["task"],"body":body}));
  }
 }
}
