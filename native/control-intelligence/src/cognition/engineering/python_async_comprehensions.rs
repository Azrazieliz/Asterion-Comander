//! Comprehension scopes and source async iteration are lowered compositionally
//! from the original expressions. Nested clauses become actual loops and
//! filters in a new lexical source frame, not eager precomputed examples.
use super::*;
fn asynchronous_clause(v:&Value)->bool{v["is_async"]==true||v["is_async"].as_i64().is_some_and(|x|x!=0)}
pub(super) fn required(node:&Value)->bool{
 if node["generators"].as_array().into_iter().flatten().any(asynchronous_clause){return true;}
 fn scan(v:&Value)->bool{if matches!(kind(v),"FunctionDef"|"AsyncFunctionDef"|"Lambda"|"ClassDef"){return false;}if kind(v)=="Await"{return true;}match v{Value::Array(a)=>a.iter().any(scan),Value::Object(o)=>o.values().any(scan),_=>false}}
 scan(node)
}
fn ast_name(name:&str,context:&str)->Value{json!({"_type":"Name","id":name,"ctx":{"_type":context}})}
fn assignment(name:&str,value:Value)->Value{json!({"_type":"Assign","targets":[ast_name(name,"Store")],"value":value})}
impl Compiler<'_>{
 pub(super) fn runtime_async_comprehension(&mut self,node:&Value,scope:&Scope,depth:usize)->Result<Value,String>{
  if !matches!(kind(node),"ListComp"|"DictComp"|"GeneratorExp"){return Err("E_SCOPE: original async comprehension result kind has no represented native data identity".into());}
  let clauses=node["generators"].as_array().filter(|a|!a.is_empty()).ok_or("E_SYNTAX: source async comprehension clauses")?;
  // Python evaluates the outermost iterable and obtains its iterator at
  // expression creation, even though a generator's body remains lazy.
  let first=self.expression(&clauses[0]["iter"],scope,depth+1)?;let prepared=if asynchronous_clause(&clauses[0]){self.source_async_iterator(first)}else if self.mutable_source_values{self.source_iterator(first)}else{self.finite_iterable(first,false)};
  let (prepared_binding,prepared)=self.expression_once(prepared);
  let private=|tag:&str,identity:u64|format!("__asterion_native_private_async_comprehension_{tag}_{identity}");
  let id=self.next;self.next=self.next.checked_add(1).ok_or("E_RESOURCE: source comprehension lexical identity")?;
  let mut first_name=private("iterator",id);while scope.contains_key(&first_name){first_name.push('_');}
  let mut accumulator=private("accumulator",id);while scope.contains_key(&accumulator){accumulator.push('_');}
  let lazy=kind(node)=="GeneratorExp";let dictionary=kind(node)=="DictComp";
  let leaf=if lazy{json!({"_type":"Expr","value":{"_type":"Yield","value":node["elt"]}})}
   else if dictionary&&self.mutable_source_values{json!({"_type":"Assign","targets":[{"_type":"Subscript","value":ast_name(&accumulator,"Load"),"slice":node["key"],"ctx":{"_type":"Store"}}],"value":node["value"]})}
   else if dictionary{assignment(&accumulator,json!({"_type":"Dict","keys":[null,node["key"]],"values":[ast_name(&accumulator,"Load"),node["value"]]}))}
   else if self.mutable_source_values{json!({"_type":"Expr","value":{"_type":"Call","func":{"_type":"Attribute","value":ast_name(&accumulator,"Load"),"attr":"append","ctx":{"_type":"Load"}},"args":[node["elt"]],"keywords":[]}})}
   else{assignment(&accumulator,json!({"_type":"BinOp","left":ast_name(&accumulator,"Load"),"op":{"_type":"Add"},"right":{"_type":"List","elts":[node["elt"]],"ctx":{"_type":"Load"}}}))};
  // Ordered dictionary comprehensions evaluate the key before the value.
  // Normal assignment evaluates RHS first, so explicitly stabilize each
  // original key before constructing the source subscript assignment.
  let mut body=vec![leaf];if dictionary&&self.mutable_source_values{let mut key=private("key",id);while scope.contains_key(&key){key.push('_');}body[0]["targets"][0]["slice"]=ast_name(&key,"Load");body.insert(0,assignment(&key,node["key"].clone()));}
  for (i,clause) in clauses.iter().enumerate().rev(){
   for filter in clause["ifs"].as_array().ok_or("E_SYNTAX: source async comprehension filter sequence")?.iter().rev(){body=vec![json!({"_type":"If","test":filter,"body":body,"orelse":[]})];}
   let mut iterable=if i==0{ast_name(&first_name,"Load")}else{clause["iter"].clone()};
   if i==0&&!asynchronous_clause(clause)&&self.mutable_source_values{iterable["_asterionPreparedSourceIterator"]=json!(true);}
   body=vec![json!({"_type":if asynchronous_clause(clause){"AsyncFor"}else{"For"},"target":clause["target"],"iter":iterable,"body":body,"orelse":[]})];
  }
  if !lazy{body.insert(0,assignment(&accumulator,if dictionary{json!({"_type":"Dict","keys":[],"values":[]})}else{json!({"_type":"List","elts":[],"ctx":{"_type":"Load"}})}));body.push(json!({"_type":"Return","value":ast_name(&accumulator,"Load")}));}
  let declaration=json!({"_type":"AsyncFunctionDef","name":private("frame",id),"args":{"_type":"arguments","posonlyargs":[],"args":[{"_type":"arg","arg":first_name,"annotation":null}],"vararg":null,"kwonlyargs":[],"kw_defaults":[],"kwarg":null,"defaults":[]},"body":body,"decorator_list":[],"returns":null,"actualSourceComprehensionSyntax":node});
  let callable=self.runtime_local_callable(&declaration,scope,depth+1)?;let mut arguments=scope.clone();arguments.insert(first_name.clone(),prepared);
  let result=self.runtime_call(callable,&[ast_name(&first_name,"Load")],&[],&arguments,depth+1)?;
  let result=if lazy{result}else{self.runtime_await(result)?};Ok(local(vec![prepared_binding],result))
 }
}
