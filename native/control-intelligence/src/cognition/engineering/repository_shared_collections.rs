//! Mutable source containers are actual identities in the same source heap,
//! not copied receiver snapshots. An alias retains the captured container
//! even when the member that originally named it is subsequently rebound.
use super::*;
use super::repository_shared_resources::heap_primitive;
impl IdentityLower<'_>{
 pub(super) fn potential_collection(&self,v:&Value)->bool{
  if matches!(k(v),"List"|"Dict"){return true;}
  if name(v).is_some_and(|n|self.mutable_locals.contains(n)){return true;}
  if self.collection_target(v).is_some()||self.class_field_target(v).is_some()&&self.role(v)==Role::Unknown{return true;}
  matches!(self.role(v),Role::ArrayOfInstances(_)|Role::DictionaryOfInstances(_))
 }
 pub(super) fn materialize_raw(&mut self,v:&Value,pre:&mut Vec<String>)->R<String>{
  let expression=self.expression(v,pre)?;let tmp=self.fresh("raw_source_operand");pre.push(format!("{tmp} = ({expression})"));Ok(tmp)
 }
 pub(super) fn value_projection(&mut self,v:&Value,raw:String,pre:&mut Vec<String>)->String{
  if self.potential_collection(v)||self.role(v)==Role::Unknown&&matches!(k(v),"Name"|"Call"|"Subscript"|"Attribute"){
   let projected=self.fresh("source_collection_value");pre.push(format!("{projected} = {}",heap_primitive("shared_collection_read",&[self.heap.clone(),raw])));projected
  }else{raw}
 }
 fn ensure_alias_value(&mut self,value:&str,pre:&mut Vec<String>)->String{
  let result=self.fresh("shared_container_identity");pre.push(format!("{result} = {}",heap_primitive("shared_maybe_alias",&[self.heap.clone(),value.to_owned()])));
  pre.push(format!("{} = {result}['heap']",self.heap));format!("{result}['reference']")
 }
 fn ensure_field_alias(&mut self,receiver:&Value,field:&str,required:bool,pre:&mut Vec<String>)->R<String>{
  let handle=self.materialize(receiver,pre)?;self.require_handle(&handle,pre);
  let result=self.fresh("original_member_container_identity");
  pre.push(format!("{result} = {}",heap_primitive(if required{"shared_field_alias"}else{"shared_field_maybe_alias"},&[self.heap.clone(),handle,quote(field)])));
  pre.push(format!("{} = {result}['heap']",self.heap));
  Ok(format!("{result}['reference']"))
 }
 fn ensure_local_alias(&mut self,name:&str,pre:&mut Vec<String>)->String{
  let reference=self.ensure_alias_value(name,pre);
  pre.push(format!("{name} = {reference}"));self.mutable_locals.insert(name.into());name.into()
 }
 /// A source direct collection reference is captured before later operand
 /// evaluation. Newly constructed literals are allocated once when their
 /// identity crosses a source assignment/call boundary.
 pub(super) fn materialize_shared_reference(&mut self,v:&Value,pre:&mut Vec<String>)->R<String>{
  if self.role(v).instance().is_some()||matches!(self.role(v),Role::Awaitable(_)|Role::AsyncIterator(_)|Role::SyncIterator(_)){return self.materialize(v,pre);}
  if let Some((receiver,_,field,_))=self.collection_target(v){return self.ensure_field_alias(receiver,&field,true,pre);}
  if self.role(v)==Role::Unknown{if let Some((receiver,_,field))=self.class_field_target(v){return self.ensure_field_alias(receiver,&field,false,pre);} }
  if k(v)=="Subscript"{if let Some(reference)=self.nested_reference(v,pre)?{return Ok(reference);}}
  if let Some(name)=name(v).filter(|n|self.mutable_locals.contains(*n)){
   let reference=self.ensure_local_alias(name,pre);let selected=self.fresh("captured_original_collection_alias");pre.push(format!("{selected} = {reference}"));return Ok(selected);
  }
  let raw=self.materialize_raw(v,pre)?;
  if matches!(k(v),"List"|"Dict")||self.potential_collection(v)||matches!(k(v),"Call"|"Subscript"){
   let reference=self.ensure_alias_value(&raw,pre);let selected=self.fresh("captured_original_mutable_value");pre.push(format!("{selected} = {reference}"));Ok(selected)
  }else{Ok(raw)}
 }
 pub(super) fn arguments_shared(&mut self,v:&Value,pre:&mut Vec<String>)->R<Vec<String>>{
  let mut args=vec![];
  for a in v["args"].as_array().ok_or("E_SCOPE: original shared source call operands")?{
   if k(a)=="Starred"{let value=self.materialize(&a["value"],pre)?;args.push(format!("*{value}"));}
   else{args.push(self.materialize_shared_reference(a,pre)?);}
  }
  for keyword in v["keywords"].as_array().ok_or("E_SCOPE: original shared source call keywords")?{
   if let Some(key)=keyword["arg"].as_str(){let value=self.materialize_shared_reference(&keyword["value"],pre)?;args.push(format!("{key}={value}"));}
   else{let value=self.materialize(&keyword["value"],pre)?;args.push(format!("**{value}"));}
  }
  Ok(args)
 }
 fn reference_target(&mut self,target:&Value,pre:&mut Vec<String>)->R<Option<String>>{
  if let Some((receiver,_,field,_))=self.collection_target(target){return self.ensure_field_alias(receiver,&field,true,pre).map(Some);}
  if self.role(target)==Role::Unknown{if let Some((receiver,_,field))=self.class_field_target(target){return self.ensure_field_alias(receiver,&field,false,pre).map(Some);}}
  if k(target)=="Subscript"{if let Some(reference)=self.nested_reference(target,pre)?{return Ok(Some(reference));}}
  if let Some(name)=name(target).filter(|n|self.mutable_locals.contains(*n)){
   let reference=self.ensure_local_alias(name,pre);let captured=self.fresh("captured_mutable_receiver");pre.push(format!("{captured} = {reference}"));return Ok(Some(captured));
  }
  Ok(None)
 }
 fn nested_reference(&mut self,target:&Value,pre:&mut Vec<String>)->R<Option<String>>{
  let Some(outer)=self.reference_target(&target["value"],pre)?else{return Ok(None);};let index=self.materialize(&target["slice"],pre)?;let result=self.fresh("actual_nested_container_reference");
  pre.push(format!("{result} = {}",heap_primitive("shared_index_alias",&[self.heap.clone(),outer,index])));pre.push(format!("{} = {result}['heap']",self.heap));Ok(Some(format!("{result}['reference']")))
 }
 fn apply_collection(&mut self,reference:&str,action:&str,arguments:Vec<String>,pre:&mut Vec<String>)->String{
  let collection=self.fresh("current_original_collection");pre.push(format!("{collection} = {}",heap_primitive("shared_collection_read",&[self.heap.clone(),reference.into()])));
  let result=self.fresh("original_mutable_collection_operation");let args=format!("[{}]",arguments.join(", "));
  pre.push(format!("{result} = {}",heap_primitive("shared_collection_apply",&[self.heap.clone(),collection,quote(action),args])));
  if action!="get"{pre.push(format!("{} = {}",self.heap,heap_primitive("shared_collection_replace",&[self.heap.clone(),reference.into(),format!("{result}['value']")])));}
  format!("{result}['result']")
 }
 pub(super) fn mutable_collection_call(&mut self,func:&Value,call:&Value,pre:&mut Vec<String>)->R<Option<String>>{
  if k(func)!="Attribute"{return Ok(None);}
  let action=func["attr"].as_str().unwrap_or("");
  if !matches!(action,"append"|"extend"|"remove"|"pop"|"insert"|"clear"|"get"|"setdefault"|"update"|"reverse"|"sort"){return Ok(None);}
  let receiver=&func["value"];
  // A scalar path/string may have a potential lexical reference but the
  // source class shape or a direct local mutation must justify this route.
  if self.collection_target(receiver).is_none()&&!name(receiver).is_some_and(|n|self.mutable_locals.contains(n))&&!(self.class_field_target(receiver).is_some()&&self.role(receiver)==Role::Unknown)&&k(receiver)!="Subscript"{return Ok(None);}
  let Some(reference)=self.reference_target(receiver,pre)?else{return Ok(None);};
  let supplied=call["args"].as_array().ok_or("E_SCOPE: original mutable collection call")?;
  let keywords=call["keywords"].as_array().ok_or("E_SCOPE: original mutable collection keywords")?;
  if supplied.iter().any(|a|k(a)=="Starred")||keywords.iter().any(|a|a["arg"].is_null()){return Err("E_SCOPE: mutable collection expanded call arguments require explicit source invocation binding".into());}
  let mut arguments=vec![];
  for value in supplied{
   // Inserting a mutable collection captures its actual container
   // identity, while key/sequence indices remain projected values.
   let inserted=matches!(action,"append"|"insert"|"setdefault")&&arguments.len()+1==supplied.len()&&self.potential_collection(value);
   arguments.push(if inserted{self.materialize_shared_reference(value,pre)?}else{self.materialize(value,pre)?});
  }
  if action=="update"{
   if arguments.len()>1{return Err("E_TYPE: original dictionary update positional arguments".into());}
   let mut items=vec![];if let Some(value)=arguments.first(){items.push(format!("**({value})"));}
   for kw in keywords{let key=kw["arg"].as_str().ok_or("E_SCOPE: original dictionary update keyword")?;let value=self.materialize_shared_reference(&kw["value"],pre)?;items.push(format!("{}: {value}",quote(key)));}
   arguments=vec![format!("{{{}}}",items.join(", "))];
  }else if action=="sort"{if !arguments.is_empty()||keywords.len()>1||keywords.iter().any(|k|k["arg"]!="reverse"){return Err("E_SCOPE: original shared list sort requires no callable key and optional reverse flag".into());}let reverse=if let Some(keyword)=keywords.first(){let value=self.materialize(&keyword["value"],pre)?;format!("bool({value})")}else{"False".into()};arguments=vec![reverse];}
  else if !keywords.is_empty(){return Err("E_TYPE: original mutable collection method keyword arguments".into());}
  Ok(Some(self.apply_collection(&reference,action,arguments,pre)))
 }
 pub(super) fn mutable_collection_assignment(&mut self,target:&Value,value:&str,pre:&mut Vec<String>)->R<bool>{
  if k(target)!="Subscript"{return Ok(false);}
  let Some(reference)=self.reference_target(&target["value"],pre)?else{return Ok(false);};
  let key=self.materialize(&target["slice"],pre)?;
  self.apply_collection(&reference,"set",vec![key,value.into()],pre);Ok(true)
 }
 pub(super) fn mutable_collection_delete(&mut self,target:&Value,pre:&mut Vec<String>)->R<bool>{
  if k(target)!="Subscript"{return Ok(false);}
  let Some(reference)=self.reference_target(&target["value"],pre)?else{return Ok(false);};
  let key=self.materialize(&target["slice"],pre)?;
  self.apply_collection(&reference,"delete",vec![key],pre);Ok(true)
 }
 pub(super) fn mutable_collection_augmented(&mut self,target:&Value,right:&Value,operator:&str,pre:&mut Vec<String>)->R<bool>{
  // Only actual in-place mutable collection operators preserve alias
  // identity; ordinary assignment constructs a separate value instead.
  if !matches!(operator,"+"|"*"|"|"){return Ok(false);}
  let known=self.collection_target(target).is_some()||name(target).is_some_and(|n|self.mutable_locals.contains(n));
  if !known{return Ok(false);}
  let Some(reference)=self.reference_target(target,pre)?else{return Ok(false);};
  // Scalars have no in-place collection identity. The runtime generic
  // local alias may be a scalar; use its ordinary source augmented
  // assignment when no container marker was captured.
  let right=self.materialize(right,pre)?;
  let raw=self.fresh("source_augmented_collection_before");pre.push(format!("{raw} = {}",heap_primitive("shared_collection_read",&[self.heap.clone(),reference.clone()])));
  let replacement=self.fresh("source_augmented_collection_after");pre.push(format!("{replacement} = ({raw}) {operator} ({right})"));
  if let Some(name)=name(target){
   let result=self.fresh("source_local_augmented_identity");
   pre.push(format!("{result} = {}",heap_primitive("shared_augmented",&[self.heap.clone(),reference,replacement])));
   pre.push(format!("{} = {result}['heap']",self.heap));pre.push(format!("{name} = {result}['reference']"));
  }else{
   pre.push(format!("{} = {}",self.heap,heap_primitive("shared_collection_replace",&[self.heap.clone(),reference,replacement])));
  }
  Ok(true)
 }
}
