//! Exact source builtin/ordinary callable composition. Callback bodies are
//! resolved through the native source linker and executed on actual finite
//! input values; no name-driven predicted result or host Python invocation.
use super::*;
fn null()->Value{constant(Value::Null)}
fn integer(n:i64)->Value{constant(json!(n))}
fn boolean(b:bool)->Value{constant(json!(b))}
fn is_none(node:&Value)->bool{kind(node)=="Constant"&&node["value"].is_null()}
impl Compiler<'_>{
 /// Bind source formals after evaluating receiver/actual arguments in
 /// original lexical order. This avoids reordering eager keyword failures.
 pub(super) fn value_actuals(&mut self,args:&[Value],keywords:&[Value],slots:&[(&str,Option<Value>,bool)],scope:&Scope,depth:usize)->Result<(Vec<Value>,Vec<Value>),String>{
  if args.len()>slots.len()||args.iter().any(|a|kind(a)=="Starred"){return Err("E_TYPE: unsupported source value call positional expansion/arity".into());}
  let mut bindings=vec![];let mut values=BTreeMap::new();
  for (node,(formal,_,_)) in args.iter().zip(slots){
   let expression=self.expression(node,scope,depth+1)?;let(b,v)=self.expression_once(expression);bindings.push(b);values.insert(formal.to_string(),v);
  }
  for keyword in keywords{
   let name=name(&keyword["arg"])?;
   if !slots.iter().any(|(n,_,allowed)|*n==name&&*allowed)||values.contains_key(&name){return Err(format!("E_TYPE: unknown/duplicate source builtin keyword {name}"));}
   let expression=self.expression(&keyword["value"],scope,depth+1)?;let(b,v)=self.expression_once(expression);bindings.push(b);values.insert(name,v);
  }
  let values=slots.iter().map(|(name,default,_)|values.remove(*name).or_else(||default.clone()).ok_or_else(||format!("E_TYPE: missing original source builtin operand {name}"))).collect::<Result<Vec<_>,_>>()?;
  Ok((bindings,values))
 }
 pub(super) fn value_method(&mut self,method:&str,node:&Value,args:&[Value],keywords:&[Value],scope:&Scope,depth:usize)->Result<Value,String>{
  let receiver=self.expression(&node["func"]["value"],scope,depth+1)?;let receiver=self.source_read(receiver);let (receive,receiver)=self.expression_once(receiver);
  let slots:Vec<(&str,Option<Value>,bool)>=match method{
   "get"=>vec![("key",None,false),("default",Some(null()),false)],
   "strip"|"lstrip"|"rstrip"=>vec![("chars",Some(null()),false)],
   "split"|"rsplit"=>vec![("sep",Some(null()),true),("maxsplit",Some(integer(-1)),true)],
   "splitlines"=>vec![("keepends",Some(boolean(false)),true)],
   "join"=>vec![("iterable",None,false)],
   "replace"=>vec![("old",None,false),("new",None,false),("count",Some(integer(-1)),true)],
   "startswith"|"endswith"=>vec![("prefix",None,false),("start",Some(null()),false),("end",Some(null()),false)],
   "find"|"rfind"|"index"|"rindex"|"count"=>vec![("sub",None,false),("start",Some(null()),false),("end",Some(null()),false)],
   "copy"|"lower"|"upper"|"capitalize"|"swapcase"|"isascii"|"isdecimal"|"isdigit"|"isnumeric"|"isalpha"|"isalnum"|"isspace"=>vec![],
   _=>return Err("E_SCOPE: original builtin receiver method has no admitted value semantics".into()),
  };
  let (bindings,values)=self.value_actuals(args,keywords,&slots,scope,depth+1)?;
  let args=std::iter::once(receiver).chain(values.into_iter().map(|v|self.source_read(v))).collect();
  let bindings=std::iter::once(receive).chain(bindings).collect();
  Ok(local(bindings,source_value(&format!("method.{method}"),args)))
 }
 pub(super) fn callback_capture(&mut self,node:&Value,scope:&Scope,depth:usize)->Result<(Value,Value,Scope),String>{
  let value=self.expression(node,scope,depth+1)?;let (binding,v)=self.expression_once(value);let mut inner=scope.clone();let mut symbol=format!("__asterion_python_captured_callback_{}",self.next);self.next+=1;while inner.contains_key(&symbol)||self.definitions.contains_key(&symbol){symbol.push('_');}inner.insert(symbol.clone(),v);Ok((binding,json!({"_type":"Name","id":symbol,"ctx":{"_type":"Load"}}),inner))
 }
 fn exact_callback(&mut self,callback:&Value,arguments:Vec<Value>,scope:&Scope,depth:usize)->Result<Value,String>{
  if !matches!(kind(callback),"Name"|"Lambda"|"Call"|"Subscript"){return Err("E_SCOPE: callback requires an admitted source-owned callable value".into());}
  let mut inner=scope.clone();let mut actuals=vec![];
  for value in arguments{
   let mut local=format!("__asterion_python_callback_element_{}",self.next);self.next+=1;
   while inner.contains_key(&local)||self.definitions.contains_key(&local){local.push('_');}
   inner.insert(local.clone(),value);actuals.push(json!({"_type":"Name","id":local,"ctx":{"_type":"Load"}}));
  }
  let call=json!({"_type":"Call","func":callback,"args":actuals,"keywords":[]});
  self.call(&call,&inner,depth+1)
 }
 fn callback_map(&mut self,callback:&Value,sequence:Value,tuple_elements:Option<usize>,scope:&Scope,depth:usize)->Result<Value,String>{
  let item=self.fresh();let ordinal=self.fresh();
  let args=if let Some(n)=tuple_elements{(0..n).map(|i|at(variable(&item),json!(i))).collect()}else{vec![variable(&item)]};
  let result=self.exact_callback(callback,args,scope,depth+1)?;
  Ok(json!({"op":"map","value":sequence,"itemName":item,"indexName":ordinal,"body":result}))
 }
 pub(super) fn decorate_callback(&mut self,callback:&Value,sequence:Value,scope:&Scope,depth:usize)->Result<Value,String>{
  let item=self.fresh();let ordinal=self.fresh();let value=variable(&item);
  let key=self.exact_callback(callback,vec![value.clone()],scope,depth+1)?;let key=self.source_project(key);
  Ok(json!({"op":"map","value":sequence,"itemName":item,"indexName":ordinal,"body":{"op":"record","fields":{"key":key,"value":value}}}))
 }
 fn iterable_zip(&mut self,sequences:Vec<Value>)->Value{
  if sequences.len()==1{return sequences.into_iter().next().unwrap();}
  let lengths=sequences.iter().map(|seq|json!({"op":"length","value":seq})).collect::<Vec<_>>();
  let shortest=source_value("min",vec![json!({"op":"array","items":lengths}),boolean(false),null()]);
  let i=self.fresh();let ordinal=self.fresh();
  let items=sequences.iter().map(|seq|json!({"op":"at","value":seq,"key":variable(&i)})).collect::<Vec<_>>();
  json!({"op":"map","value":{"op":"range","start":integer(0),"end":shortest},"itemName":i,"indexName":ordinal,"body":{"op":"array","items":items}})
 }
 pub(super) fn value_builtin(&mut self,id:&str,args:&[Value],keywords:&[Value],scope:&Scope,depth:usize)->Result<Value,String>{
  if args.iter().any(|a|kind(a)=="Starred"){return Err("E_SCOPE: source value builtin expanded arguments require exact binding".into());}
  if id=="int"||id=="float"{
   let slots=if id=="int"{vec![("x",Some(integer(0)),false),("base",Some(null()),true)]}else{vec![("x",Some(integer(0)),false)]};
   let(bindings,mut values)=self.value_actuals(args,keywords,&slots,scope,depth+1)?;
   if id=="int"{values.push(boolean(args.len()==2||keywords.iter().any(|k|k["arg"]=="base")));}
   return Ok(local(bindings,source_value(id,values)));
  }
  if matches!(id,"map"|"filter"){
   if self.eager_iterators==0{return Err("E_SCOPE: source map/filter iterator must be consumed by an admitted eager or lazy iteration context".into());}
   let minimum=2;let valid=if id=="map"{args.len()>=minimum}else{args.len()==minimum};
   if !valid||!keywords.is_empty(){return Err("E_TYPE: source map/filter call shape".into());}
   let mut bindings=vec![];let mut sequences=vec![];let (callback,callback_scope)=if id=="filter"&&is_none(&args[0]){(args[0].clone(),scope.clone())}else{let(binding,callback,inner)=self.callback_capture(&args[0],scope,depth+1)?;bindings.push(binding);(callback,inner)};
   for node in &args[1..]{
    let value=self.expression(node,scope,depth+1)?;let iterable=self.finite_iterable(value,false);
    let(b,v)=self.expression_once(iterable);bindings.push(b);sequences.push(v);
   }
   if id=="map"{let size=sequences.len();let zipped=self.iterable_zip(sequences);return Ok(local(bindings,self.callback_map(&callback,zipped,(size>1).then_some(size),&callback_scope,depth+1)?));}
   let sequence=sequences.pop().unwrap();let item=self.fresh();let ordinal=self.fresh();let value=variable(&item);
   let predicate=if is_none(&callback){self.source_truth(value)}else{let actual=self.exact_callback(&callback,vec![value],&callback_scope,depth+1)?;self.source_truth(actual)};
   return Ok(local(bindings,json!({"op":"filter","value":sequence,"itemName":item,"indexName":ordinal,"body":predicate})));
  }
  if id=="sorted"&&args.len()!=1||matches!(id,"min"|"max")&&args.is_empty(){return Err("E_TYPE: source ordering builtin positional arity".into());}
  let mut bindings=vec![];let mut values=vec![];
  for node in args{
   if id=="sorted"{self.eager_iterators+=1;}
   let expression=self.expression(node,scope,depth+1);
   if id=="sorted"{self.eager_iterators-=1;}
   let(b,v)=self.expression_once(expression?);bindings.push(b);values.push(v);
  }
  let mut callback=None;let mut callback_scope=scope.clone();let mut reverse=boolean(false);let mut default=null();let mut has_default=false;let mut seen=BTreeSet::new();
  for keyword in keywords{
   let n=name(&keyword["arg"])?;
   if !seen.insert(n.clone()){return Err("E_TYPE: duplicate source ordering keyword".into());}
   match n.as_str(){
    "key"=>if !is_none(&keyword["value"]){let(binding,value,inner)=self.callback_capture(&keyword["value"],scope,depth+1)?;bindings.push(binding);callback=Some(value);callback_scope=inner;},
    "reverse" if id=="sorted"=>{let v=self.expression(&keyword["value"],scope,depth+1)?;let v=self.source_truth(v);let(b,v)=self.expression_once(v);bindings.push(b);reverse=v;},
    "default" if matches!(id,"min"|"max")&&args.len()==1=>{let v=self.expression(&keyword["value"],scope,depth+1)?;let(b,v)=self.expression_once(v);bindings.push(b);default=v;has_default=true;},
    _=>return Err(format!("E_TYPE: unsupported original source ordering option {n}")),
   }
  }
  // A plain sort over represented mapping keys gives a deterministic
  // ordering without observing historical dictionary insertion order.
  // Callback sorting remains strict because callbacks and stable ties
  // can observe original order. Other iterable kinds retain their order.
  let order_independent_mapping_keys=id=="sorted"&&callback.is_none();
  let sequence=if values.len()==1{self.finite_iterable(values.remove(0),order_independent_mapping_keys)}else{json!({"op":"array","items":values})};
  let (operator,sequence)=if let Some(callback)=callback{(format!("{id}_keyed"),self.decorate_callback(&callback,sequence,&callback_scope,depth+1)?)}else if self.mutable_source_values{let item=self.fresh();let ordinal=self.fresh();let value=variable(&item);let key=self.source_project(value.clone());(format!("{id}_keyed"),json!({"op":"map","value":sequence,"itemName":item,"indexName":ordinal,"body":{"op":"record","fields":{"key":key,"value":value}}}))}else{(id.to_owned(),sequence)};
  let values=if id=="sorted"{vec![sequence,reverse]}else{vec![sequence,boolean(has_default),default]};
  let result=source_value(&operator,values);Ok(local(bindings,if id=="sorted"{self.source_new(result)}else{result}))
 }
}
