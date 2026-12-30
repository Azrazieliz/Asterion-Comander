//! Source value/reference lowering. Python assignment and argument binding
//! retain actual list/dictionary identities; arithmetic, indexing and
//! iteration explicitly choose the correct value or reference operation.
use super::*;
fn op(name:&str,value:Value)->Value{json!({"op":format!("source.container.{name}"),"value":value})}
fn method(value:Value,name:&str,arguments:Vec<Value>)->Value{json!({"op":"source.container.method","value":value,"method":name,"arguments":{"op":"array","items":arguments}})}
fn binary(value:Value,name:&str,right:Value,inplace:bool)->Value{json!({"op":if inplace{"source.container.augment"}else{"source.container.binary"},"value":value,"operator":name,"replacement":right})}
pub(super) fn requires_set_values(node:&Value)->bool{
 if matches!(kind(node),"Set"|"SetComp")||kind(node)=="Call"&&node["func"]["id"]=="set"{return true;}
 match node{Value::Array(a)=>a.iter().any(requires_set_values),Value::Object(o)=>o.values().any(requires_set_values),_=>false}
}
pub(super) fn requires_mutable_source(node:&Value)->bool{
 if matches!(kind(node),"Set"|"SetComp")||kind(node)=="Call"&&node["func"]["id"]=="set"{return true;}
 if matches!(kind(node),"AsyncFunctionDef"|"AsyncFor"|"AsyncWith"|"Await"|"Yield"|"YieldFrom"|"GeneratorExp")||kind(node)=="Call"&&matches!(node["func"]["id"].as_str(),Some("iter"|"next"))||node.get("_asterionSourceAsyncIdentity").is_some(){return true;}
 if kind(node)=="AugAssign"&&matches!(kind(&node["op"]),"Add"|"Mult"|"BitOr"){return true;}
 if kind(node)=="Delete"&&node["targets"].as_array().into_iter().flatten().any(|t|kind(t)=="Subscript"){return true;}
 if kind(node)=="Assign"&&node["targets"].as_array().into_iter().flatten().any(|t|kind(t)=="Subscript"){return true;}
 if kind(node)=="AnnAssign"&&kind(&node["target"])=="Subscript"{return true;}
 if kind(node)=="Call"&&kind(&node["func"])=="Attribute"&&matches!(node["func"]["attr"].as_str(),Some("add"|"discard"|"union"|"intersection"|"difference"|"symmetric_difference"|"intersection_update"|"difference_update"|"symmetric_difference_update"|"issubset"|"issuperset"|"isdisjoint"|"append"|"extend"|"insert"|"pop"|"remove"|"reverse"|"sort"|"clear"|"setdefault"|"update"|"popitem"|"keys"|"values"|"items"|"copy")){return true;}
 if kind(node)=="Compare"&&node["ops"].as_array().into_iter().flatten().any(|op|matches!(kind(op),"Is"|"IsNot"))&&!(kind(&node["left"])=="Constant"&&node["left"]["value"].is_null())&&!node["comparators"].as_array().into_iter().flatten().any(|v|kind(v)=="Constant"&&v["value"].is_null()){return true;}
 match node{Value::Array(a)=>a.iter().any(requires_mutable_source),Value::Object(o)=>o.values().any(requires_mutable_source),_=>false}
}
impl Compiler<'_>{
 pub(super) fn source_read(&self,value:Value)->Value{if self.mutable_source_values{op("read",value)}else{value}}
 pub(super) fn source_project(&self,value:Value)->Value{if self.mutable_source_values{op("project",value)}else{value}}
 pub(super) fn source_default(&self,owner:&str,formal:&str,node:&Value)->Result<Value,String>{
  fn literal_term(node:&Value)->Result<Value,String>{match kind(node){"List"|"Tuple"=>{let value=json!({"op":"array","items":node["elts"].as_array().ok_or("E_SYNTAX: literal source container default")?.iter().map(literal_term).collect::<Result<Vec<_>,_>>()?});Ok(if kind(node)=="List"{op("new",value)}else{value})},"Dict"=>{let keys=node["keys"].as_array().ok_or("E_SYNTAX: literal default dictionary keys")?;let values=node["values"].as_array().filter(|a|a.len()==keys.len()).ok_or("E_SYNTAX: literal default dictionary arity")?;let mut rows=vec![];for(k,v)in keys.iter().zip(values){if k.is_null(){return Err("E_SCOPE: nonliteral dictionary default expansion".into());}rows.push(json!({"op":"record","fields":{"key":constant(literal_default(k)?),"value":literal_term(v)?}}));}Ok(op("dictionary",json!({"op":"array","items":rows})))},_=>Ok(constant(literal_default(node)?))}}
  if self.mutable_source_values&&matches!(kind(node),"List"|"Dict"|"Tuple"){let value=json!({"op":"source.container.default","value":literal_term(node)?,"identity":format!("{owner}::{formal}")});Ok(if kind(node)=="Tuple"{self.source_read(value)}else{value})}else{Ok(constant(literal_default(node)?))}
 }
 pub(super) fn source_dict(&self,value:Value)->Value{op("construct_dict",value)}
 pub(super) fn source_set(&self,value:Value)->Value{method(value,"__source_set_construct",vec![])}
 pub(super) fn source_length(&self,value:Value)->Value{method(value,"__source_length",vec![])}
 pub(super) fn source_index(&self,value:Value,key:Value)->Value{method(value,"__source_index",vec![key])}
 pub(super) fn source_empty_dict(&self)->Value{op("dictionary",constant(json!([])))}
 pub(super) fn source_new(&self,value:Value)->Value{if self.mutable_source_values{op("new",value)}else{value}}
 pub(super) fn source_import(&self,value:Value)->Value{if self.mutable_source_values{op("import",value)}else{value}}
 pub(super) fn source_truth(&self,value:Value)->Value{if self.mutable_source_values{method(value,"__source_truth",vec![])}else{truth(value)}}
 pub(super) fn source_type_is(&self,value:Value,kind:&str)->Value{if self.mutable_source_values&&matches!(kind,"list"|"dict"|"tuple"|"set"){raw_equal(op("kind",value),constant(json!(kind)))}else if self.mutable_source_values{let bound=variable("$python-source-type:value");local(vec![json!({"name":"$python-source-type:value","value":value})],choose(raw_equal(op("kind",bound.clone()),constant(json!("set"))),constant(json!(false)),is_type(self.source_read(bound),kind)))}else{is_type(value,kind)}}
 pub(super) fn source_compare(&self,a:Value,operator:&str,z:Value)->Value{json!({"op":"source.container.compare","value":a,"operator":operator,"replacement":z})}
 pub(super) fn source_same(&self,a:Value,z:Value)->Value{json!({"op":"source.container.same","value":a,"replacement":z})}
 pub(super) fn source_binary_mutable(&self,a:Value,operator:&str,z:Value)->Value{binary(a,operator,z,false)}
 pub(super) fn source_augment(&mut self,a:Value,operator:&str,z:Value)->Result<Value,String>{if self.mutable_source_values{Ok(binary(a,operator,z,true))}else{self.binary(operator,a,z)}}
 pub(super) fn source_iterable(&self,value:Value,unordered:bool)->Value{json!({"op":"source.container.iterable","value":value,"unordered":unordered})}
 pub(super) fn source_iterator(&self,value:Value)->Value{op("iterator",value)}
 pub(super) fn source_next(&self,iterator:Value,index:Value)->Value{json!({"op":"source.container.next","value":iterator,"replacement":index})}
 pub(super) fn source_slice(&self,value:Value,args:Vec<Value>)->Value{json!({"op":"source.container.slice","value":value,"arguments":{"op":"array","items":args}})}
 pub(super) fn source_dictionary(&mut self,node:&Value,scope:&Scope,depth:usize)->Result<Value,String>{
  let keys=node["keys"].as_array().ok_or("E_SYNTAX: source dictionary keys")?;let values=node["values"].as_array().filter(|v|v.len()==keys.len()).ok_or("E_SYNTAX: source dictionary arity")?;let mut rows=vec![];
  for(k,v)in keys.iter().zip(values){if k.is_null(){rows.push(json!({"op":"record","fields":{"spread":self.expression(v,scope,depth+1)?}}));}else{let key=self.expression(k,scope,depth+1)?;let value=self.expression(v,scope,depth+1)?;rows.push(json!({"op":"record","fields":{"key":key,"value":value}}));}}
  Ok(op("dictionary",json!({"op":"array","items":rows})))
 }
 pub(super) fn source_mutation_target(&mut self,target:&Value,value:Value,scope:&Scope,depth:usize)->Result<Vec<Value>,String>{
  if kind(target)!="Subscript"{return Err("E_SCOPE: source mutable assignment target is not an index".into());}
  // Python evaluates the assignment RHS before its receiver/index target.
  let (rhs,value)=self.expression_once(value);let receiver=self.expression(&target["value"],scope,depth+1)?;let action=if kind(&target["slice"])=="Slice"{let mut args=self.source_slice_terms(&target["slice"],scope,depth+1)?;args.push(value);method(receiver,"slice_set",args)}else{let index=self.expression(&target["slice"],scope,depth+1)?;method(receiver,"set",vec![index,value])};let(assignment,_)=self.expression_once(action);Ok(vec![rhs,assignment])
 }
 fn source_slice_terms(&mut self,slice:&Value,scope:&Scope,depth:usize)->Result<Vec<Value>,String>{let mut out=vec![];for field in ["lower","upper","step"]{out.push(if slice[field].is_null(){constant(Value::Null)}else{self.expression(&slice[field],scope,depth+1)?});}Ok(out)}
 pub(super) fn source_delete_target(&mut self,target:&Value,scope:&Scope,depth:usize)->Result<Vec<Value>,String>{
  if super::python_module_state::marked(target){let actual=self.module_delete(target)?;let(b,_)=self.expression_once(actual);return Ok(vec![b]);}
  if kind(target)=="Subscript"&&self.mutable_source_values{let receiver=self.expression(&target["value"],scope,depth+1)?;let action=if kind(&target["slice"])=="Slice"{let args=self.source_slice_terms(&target["slice"],scope,depth+1)?;method(receiver,"slice_delete",args)}else{let index=self.expression(&target["slice"],scope,depth+1)?;method(receiver,"delete",vec![index])};let(binding,_)=self.expression_once(action);return Ok(vec![binding]);}
  let n=name(&target["id"])?;let cell=scope.get(&n).and_then(|v|v.get(CELL)).ok_or("E_SCOPE: source delete requires original lexical cell or mutable index")?.clone();let (binding,_)=self.expression_once(cell_clear(cell));Ok(vec![binding])
 }
 pub(super) fn source_augmented_index(&mut self,statement:&Value,scope:&Scope,depth:usize)->Result<Vec<Value>,String>{
  let target=&statement["target"];if kind(&target["slice"])=="Slice"{let receiver=self.expression(&target["value"],scope,depth+1)?;let(r,receiver)=self.expression_once(receiver);let mut bindings=vec![r];let mut actual=vec![];for term in self.source_slice_terms(&target["slice"],scope,depth+1)?{let(b,v)=self.expression_once(term);bindings.push(b);actual.push(v);}let old=self.source_slice(receiver.clone(),actual.clone());let(b,old)=self.expression_once(old);bindings.push(b);let rhs=self.expression(&statement["value"],scope,depth+1)?;let value=self.source_augment(old,kind(&statement["op"]),rhs)?;actual.push(value);let(write,_)=self.expression_once(method(receiver,"slice_set",actual));bindings.push(write);return Ok(bindings);}
  let receiver=self.expression(&target["value"],scope,depth+1)?;let (r,receiver)=self.expression_once(receiver);let key=self.expression(&target["slice"],scope,depth+1)?;let (k,key)=self.expression_once(key);let old=source_value("index",vec![self.source_read(receiver.clone()),key.clone()]);let (read,old)=self.expression_once(old);let rhs=self.expression(&statement["value"],scope,depth+1)?;let value=self.source_augment(old,kind(&statement["op"]),rhs)?;let (write,_)=self.expression_once(method(receiver,"set",vec![key,value]));Ok(vec![r,k,read,write])
 }
 pub(super) fn source_mutable_method(&mut self,node:&Value,name:&str,args:&[Value],keywords:&[Value],scope:&Scope,depth:usize)->Result<Option<Value>,String>{
  if !self.mutable_source_values{return Ok(None);}let slots:Vec<(&str,Option<Value>,bool)>=match name{
   "add"|"discard"=>vec![("object",None,false)],"union"|"intersection"|"difference"|"symmetric_difference"|"intersection_update"|"difference_update"|"symmetric_difference_update"|"issubset"|"issuperset"|"isdisjoint"=>{if !keywords.is_empty(){return Err("E_TYPE: source set method keyword arguments unsupported".into());}vec![]},"append"=>vec![("object",None,false)],"extend"=>vec![("iterable",None,false)],"insert"=>vec![("index",None,false),("object",None,false)],"remove"=>vec![("value",None,false)],
   "pop"=>{if !keywords.is_empty()||args.len()>2{return Err("E_TYPE: source container pop arity".into());}vec![]},
   "setdefault"=>vec![("key",None,false),("default",Some(constant(Value::Null)),false)],
   "get"=>vec![("key",None,false),("default",Some(constant(Value::Null)),false)],
   "sort"=>{if !args.is_empty()||keywords.iter().any(|k|k["arg"]!="reverse"&&k["arg"]!="key"){return Err("E_TYPE: original list.sort keyword-only signature".into());}if keywords.iter().any(|k|k["arg"]=="key"&&!(kind(&k["value"])=="Constant"&&k["value"]["value"].is_null())){return self.source_keyed_sort(node,keywords,scope,depth+1).map(Some);}vec![("reverse",Some(constant(json!(false))),true)]},
   "update"=>vec![],
   "reverse"|"clear"|"keys"|"values"|"items"|"copy"|"popitem"=>vec![],
   "count"=>vec![("value",None,false),("start",Some(constant(Value::Null)),false),("stop",Some(constant(Value::Null)),false)],
   "index"=>vec![("value",None,false),("start",Some(constant(Value::Null)),false),("stop",Some(constant(Value::Null)),false)],
   _=>return Ok(None)
  };
  let receiver=self.expression(&node["func"]["value"],scope,depth+1)?;let (binding,receiver)=self.expression_once(receiver);let mut bindings=vec![binding];
  let actual=if name=="update"{
   let mut positional=vec![];for arg in args{let value=self.expression(arg,scope,depth+1)?;let(b,v)=self.expression_once(value);bindings.push(b);positional.push(v);}
   let mut named=constant(json!({}));for kw in keywords{let value=self.expression(&kw["value"],scope,depth+1)?;let part=if let Some(key)=kw["arg"].as_str(){json!({"op":"record","fields":BTreeMap::from([(key.to_owned(),value)])})}else{self.source_read(value)};let(b,v)=self.expression_once(source_value("merge_keywords",vec![named,part]));bindings.push(b);named=v;}
   return Ok(Some(local(bindings,method(receiver,"__source_update",vec![json!({"op":"array","items":positional}),named,constant(json!(!keywords.is_empty()))]))));
  }else if matches!(name,"pop"|"union"|"intersection"|"difference"|"symmetric_difference"|"intersection_update"|"difference_update"|"symmetric_difference_update"|"issubset"|"issuperset"|"isdisjoint"){args.iter().map(|arg|self.expression(arg,scope,depth+1)).collect::<Result<Vec<_>,_>>()?}else{let filtered=keywords.iter().filter(|kw|kw["arg"]!="key"||name!="sort").cloned().collect::<Vec<_>>();let(b,a)=self.value_actuals(args,&filtered,&slots,scope,depth+1)?;bindings.extend(b);a};
  Ok(Some(local(bindings,method(receiver,name,actual))))
 }
 fn source_keyed_sort(&mut self,node:&Value,keywords:&[Value],scope:&Scope,depth:usize)->Result<Value,String>{
  // Use the ordinary original-source key callback and stable ordering, then
  // replace the same mutable list identity rather than rebinding its owner.
  let receiver=self.expression(&node["func"]["value"],scope,depth+1)?;let (binding,receiver)=self.expression_once(receiver);let mut bindings=vec![binding];let mut reverse=constant(json!(false));let mut callback=None;let mut callback_scope=scope.clone();
  for kw in keywords{match kw["arg"].as_str(){Some("reverse")=>{let v=self.expression(&kw["value"],scope,depth+1)?;let(b,v)=self.expression_once(self.source_truth(v));bindings.push(b);reverse=v;},Some("key")=>{let(b,v,inner)=self.callback_capture(&kw["value"],scope,depth+1)?;bindings.push(b);callback=Some(v);callback_scope=inner;},_=>return Err("E_TYPE: original list.sort keyword".into())}}
  let callback=callback.ok_or("E_TYPE: source keyed list sort callback")?;let sequence=self.source_iterable(receiver.clone(),false);let decorated=self.decorate_callback(&callback,sequence,&callback_scope,depth+1)?;let ordered=source_value("sorted_keyed",vec![decorated,reverse]);let (b,ordered)=self.expression_once(ordered);bindings.push(b);Ok(local(bindings,method(receiver,"replace_all",vec![ordered])))
 }
}
