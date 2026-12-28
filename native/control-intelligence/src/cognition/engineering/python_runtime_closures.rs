//! Source-owned lexical functions as actual execution values. Captures are
//! references to lexical cells in the isolated native continuation engine,
//! so escaping, mutually recursive and nonlocal closures retain identity.
//! Every dynamic dispatch is a finite set of exact original source bodies.
use super::*;
const CALLABLE_SCHEMA:&str="asterion.native.source-closure/1";
const COROUTINE_SCHEMA:&str="asterion.native.source-coroutine/1";
const DISPATCH:&str="$python-source-runtime-call-dispatch/1";
const AWAIT:&str="$python-source-runtime-await-dispatch/1";
pub(super) const CELL:&str="$python-lexical-cell";
#[derive(Clone)]
pub(super) struct RuntimeCallable{signature:Signature,captures:Vec<String>,asynchronous:bool}
fn record(fields:impl IntoIterator<Item=(String,Value)>)->Value{json!({"op":"record","fields":fields.into_iter().collect::<BTreeMap<_,_>>()})}
fn field(value:Value,key:&str)->Value{at(value,json!(key))}
fn get_field(value:Value,key:&str,default:Value)->Value{json!({"op":"get","value":value,"path":format!("/{}",analysis::escape(key)),"default":default})}
fn null()->Value{constant(Value::Null)}
fn typed_failure(class:&str,message:&str)->Value{json!({"op":"source.raise","value":constant(json!({"constructor":class,"arguments":[message],"keywords":{},"sourceDeclaredExceptionalExit":false,"ambientConstructorExecuted":false}))})}
pub(super) fn cell_read(reference:Value)->Value{json!({"op":"source.cell.read","value":reference})}
pub(super) fn cell_write(reference:Value,replacement:Value)->Value{json!({"op":"source.cell.write","value":reference,"replacement":replacement})}
pub(super) fn cell_clear(reference:Value)->Value{json!({"op":"source.cell.clear","value":reference})}
fn cell_new(value:Value,initialized:bool)->Value{json!({"op":"source.cell.new","value":value,"initialized":initialized})}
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
  for field in ["defaults","kw_defaults"]{for default in node["args"][field].as_array().into_iter().flatten(){scan_free(default,bound,out);}}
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
 fn scan(n:&Value,owned:&BTreeSet<String>,out:&mut BTreeSet<String>){if matches!(kind(n),"FunctionDef"|"AsyncFunctionDef"|"Lambda"){out.extend(free_names(n).into_iter().filter(|n|owned.contains(n)));for field in ["defaults","kw_defaults"]{for default in n["args"][field].as_array().into_iter().flatten(){scan(default,owned,out);}}return;}if kind(n)=="ClassDef"{return;}match n{Value::Array(a)=>for n in a{scan(n,owned,out)},Value::Object(o)=>for n in o.values(){scan(n,owned,out)},_=>{}}}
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
 pub(super) fn runtime_named_callable(&mut self,id:&str,depth:usize)->Result<Value,String>{
  let definition=self.definitions.get(id).ok_or("E_SCOPE: original callable declaration unavailable")?.clone();let signature=Signature::read(&definition)?;self.runtime_callables.entry(id.into()).or_insert_with(||RuntimeCallable{signature:signature.clone(),captures:vec![],asynchronous:kind(&definition)=="AsyncFunctionDef"});self.function(id)?;
  let defaults=self.defaults_at_definition(&signature,&Scope::new(),Some(id),depth+1)?;Ok(descriptor(id,vec![],defaults))
 }
 pub(super) fn runtime_local_callable(&mut self,definition:&Value,scope:&Scope,depth:usize)->Result<Value,String>{
  if depth>256{return Err("E_RESOURCE: source lexical capture nesting".into());}let signature=Signature::read(definition)?;
  let mut names=vec![];let mut captures=vec![];let mut kinds=vec![];
  for n in free_names(definition){if let Some(value)=scope.get(&n){if let Some(cell)=value.get(CELL){names.push(n);captures.push(cell.clone());kinds.push(true);}else if value.get(UNBOUND).is_some(){return Err("E_SCOPE: lexical capture of an unbound name lacks allocated source cell".into());}else if let Some(original)=value.get(CALLABLE).and_then(Value::as_str){names.push(n);captures.push(self.runtime_named_callable(original,depth+1)?);kinds.push(false);}else if value.get(CLOSURE).is_some(){return Err("E_SCOPE: obsolete non-cell closure capture cannot preserve escaping identity".into());}else{names.push(n);captures.push(ordinary_binding(value)?);kinds.push(false);}}}
  let mut declared_nonlocal=BTreeSet::new();declaration_names(&definition["body"],"Nonlocal",&mut declared_nonlocal);if declared_nonlocal.iter().any(|n|!scope.get(n).is_some_and(|v|v.get(CELL).is_some())){return Err("E_SCOPE: nonlocal name has no actual enclosing lexical cell".into());}
  let source_identity=json!({"definition":definition,"capturedNames":names,"captureCells":kinds});let id=format!("$python-source-closure:{}",digest("control.python.source-closure-declaration",&source_identity)?);
  let capture_params=(0..names.len()).map(|i|format!("$python-capture:{i}")).collect::<Vec<_>>();let defaults=self.defaults_at_definition(&signature,scope,None,depth+1)?;
  if !self.functions.contains_key(&id)&&!self.active.contains(&id){
   self.runtime_callables.insert(id.clone(),RuntimeCallable{signature:signature.clone(),captures:capture_params.clone(),asynchronous:kind(definition)=="AsyncFunctionDef"});self.active.insert(id.clone());
   let mut inner=Scope::new();for ((n,p),cell) in names.iter().zip(&capture_params).zip(&kinds){inner.insert(n.clone(),if *cell{json!({CELL:variable(p)})}else{variable(p)});}
   let inner=self.function_scope(&signature,&definition["body"],inner,false);let (inner,prelude)=self.prepare_runtime_frame(&signature,&definition["body"],inner)?;
   let body=if kind(definition)=="Lambda"{self.expression(&definition["body"],&inner,depth+1)?}else{self.owned_function_body(definition["body"].as_array().ok_or("E_SYNTAX: original nested function statements")?,inner)?};
   let params=capture_params.iter().cloned().chain(signature.parameters()).collect::<Vec<_>>();self.functions.insert(id.clone(),json!({"parameters":params,"body":local(prelude,body)}));self.active.remove(&id);self.specializations.insert(id.clone(),source_identity);
  }
  Ok(descriptor(&id,captures,defaults))
 }
 pub(super) fn runtime_define_statement(&mut self,definition:&Value,scope:&mut Scope,owned:&mut BTreeSet<String>,depth:usize)->Result<Vec<Value>,String>{let name=name(&definition["name"])?;let value=self.runtime_local_callable(definition,scope,depth+1)?;self.bind_target(&json!({"_type":"Name","id":name,"ctx":{"_type":"Store"}}),value,scope,owned)}
 pub(super) fn runtime_call(&mut self,callee:Value,args:&[Value],keywords:&[Value],scope:&Scope,depth:usize)->Result<Value,String>{
  self.runtime_dispatch_used=true;let (first,callee)=self.expression_once(callee);let mut bindings=vec![first];let mut positional=constant(json!([]));let mut named=constant(json!({}));
  for node in args{let value=if kind(node)=="Starred"{let value=self.expression(&node["value"],scope,depth+1)?;self.finite_iterable(value,false)}else{json!({"op":"array","items":[self.expression(node,scope,depth+1)?]})};let(b,v)=self.expression_once(json!({"op":"concat","args":[positional,value]}));bindings.push(b);positional=v;}
  for kw in keywords{let value=self.expression(&kw["value"],scope,depth+1)?;let part=if let Some(name)=kw["arg"].as_str(){record([(name.to_owned(),value)])}else{self.source_read(value)};let(b,v)=self.expression_once(source_value("merge_keywords",vec![named,part]));bindings.push(b);named=v;}
  Ok(local(bindings,json!({"op":"call","name":DISPATCH,"args":[callee,positional,named]})))
 }
 pub(super) fn runtime_await(&mut self,coroutine:Value)->Result<Value,String>{
  self.runtime_await_used=true;let (binding,coroutine)=self.expression_once(coroutine);let valid=choose(is_type(coroutine.clone(),"object"),raw_equal(get_field(coroutine.clone(),"schema",null()),constant(json!(COROUTINE_SCHEMA))),constant(json!(false)));
  let task=json!({"op":"source.cell.take","value":field(coroutine,"cell")});Ok(local(vec![binding],choose(valid,json!({"op":"call","name":AWAIT,"args":[task]}),typed_failure("TypeError","source object is not an admitted awaitable"))))
 }
 pub(super) fn finish_runtime_dispatch(&mut self){
  let targets=self.runtime_callables.clone();
  if self.runtime_dispatch_used{
   let callee=variable("closure");let positional=variable("positional");let named=variable("named");let failure=typed_failure("TypeError","source callable is not an admitted original declaration");let mut branches=vec![];
   for (id,target) in &targets{let bound_name=self.fresh();let bound=variable(&bound_name);let signature=json!({"op":"merge","replace":true,"args":[constant(signature_layout(&target.signature)),record([("defaults".into(),field(callee.clone(),"defaults"))])]});let binding=json!({"name":bound_name,"value":source_value("bind_call",vec![positional.clone(),named.clone(),signature])});
    let captures=field(callee.clone(),"captures");let args=target.captures.iter().enumerate().map(|(i,_)|at(captures.clone(),json!(i))).chain(target.signature.parameters().iter().enumerate().map(|(i,_)|at(bound.clone(),json!(i)))).collect::<Vec<_>>();
    let branch=if target.asynchronous{let task=record([("target".into(),constant(json!(id))),("arguments".into(),json!({"op":"array","items":args}))]);record([("schema".into(),constant(json!(COROUTINE_SCHEMA))),("cell".into(),cell_new(task,true))])}else{json!({"op":"call","name":id,"args":args})};
    branches.push((id.clone(),local(vec![binding],branch)));
   }
   let body=dispatch_tree(&branches,&field(callee.clone(),"target"),&failure);
   let valid=choose(is_type(callee.clone(),"object"),raw_equal(get_field(callee,"schema",null()),constant(json!(CALLABLE_SCHEMA))),constant(json!(false)));
   self.functions.insert(DISPATCH.into(),json!({"parameters":["closure","positional","named"],"body":choose(valid,body,typed_failure("TypeError","source value is not callable"))}));
  }
  if self.runtime_await_used{
   let task=variable("task");let failure=typed_failure("TypeError","source coroutine has no original asynchronous declaration");let mut branches=vec![];
   for (id,target) in targets.iter().filter(|(_,r)|r.asynchronous){let actuals=field(task.clone(),"arguments");let args=(0..target.captures.len()+target.signature.parameters().len()).map(|i|at(actuals.clone(),json!(i))).collect::<Vec<_>>();branches.push((id.clone(),json!({"op":"call","name":id,"args":args})));}
   let body=dispatch_tree(&branches,&field(task,"target"),&failure);
   self.functions.insert(AWAIT.into(),json!({"parameters":["task"],"body":body}));
  }
 }
}
