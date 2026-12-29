//! The shared object-identity heap and resource protocol are one executable
//! source world. A namespace row is not an original object; its disjoint
//! reserved identity persists across every original class constructor,
//! nested receiver invocation and fresh source root call.
use super::*;
use super::super::repository_owned_resources::{Operation,ResourceValueLowering,Resources};
pub(super) const RESOURCE_TAG:&str="$asterion-source-resource-namespace";
pub(super) const ARRAY_TAG:&str="$asterion-source-array-identity";
pub(super) const RECORD_TAG:&str="$asterion-source-record-identity";
pub(super) const STORE:&str="$asterion-original-virtual-source-store";
pub(super) const REF:&str="$asterion-source-container-reference";
pub(super) const REF_SCHEMA:&str="$asterion-source-container-schema";
pub(super) const CONTAINER_SCHEMA:&str="asterion.original-container-identity/1";

fn primitive(op:&str,args:&[String])->String{format!("__asterion_owned_virtual_source_{op}({})",args.join(", "))}
pub(super) fn heap_primitive(op:&str,args:&[String])->String{primitive(&format!("value_{op}"),args)}
#[derive(Clone)]
enum Entered{File(String),Owned{class:Key,handle:String,asynchronous:bool}}
#[derive(Clone)]
struct Exit{entered:Entered,done:String}
impl IdentityLower<'_>{
 fn source_receiver(&self)->&str{self.method.map(|m|m.receiver.as_str()).unwrap_or("")}
 fn shared_path(&self,v:&Value)->bool{
  if self.shared_callable_path_result(v)||self.resource_profile.path_expression(self.source_receiver(),v)||name(v).is_some_and(|n|self.resource_paths.contains(n)){return true;}
  if k(v)=="Attribute"{
   if let Some(class)=self.role(&v["value"]).instance().cloned(){if v["attr"].as_str().is_some_and(|f|self.roles.hierarchy.get(&class).into_iter().flatten().any(|owner|self.roles.path_fields.contains(&(owner.clone(),f.into())))){return true;}}
   return v["attr"]=="parent"&&self.shared_path(&v["value"]);
  }
  if k(v)=="BinOp"&&k(&v["op"])=="Div"{return self.shared_path(&v["left"]);}
  if k(v)=="Call"&&k(&v["func"])=="Attribute"&&matches!(v["func"]["attr"].as_str(),Some("joinpath"|"rename"|"replace")){return self.shared_path(&v["func"]["value"]);}
  false
 }
 fn shared_operation(&self,v:&Value)->Option<Operation>{
  if let Some(operation)=self.resource_profile.operation(self.source_receiver(),v){return Some(operation);}
  if k(v)=="BinOp"&&k(&v["op"])=="Div"&&self.shared_path(&v["left"]){return Some(Operation::Path("path".into()));}
  if k(v)=="Attribute"&&self.shared_path(&v["value"]){
   return Some(Operation::Path(match v["attr"].as_str()?{"parent"=>"path_parent","name"=>"path_name","suffix"=>"path_suffix","stem"=>"path_stem",_=>return None}.into()));
  }
  if k(v)=="Call"&&k(&v["func"])=="Attribute"&&self.shared_path(&v["func"]["value"]){
   let method=v["func"]["attr"].as_str()?;
   if method=="joinpath"{return Some(Operation::Path("path".into()));}
   if matches!(method,"open"|"read_text"|"write_text"|"exists"|"is_file"|"is_dir"|"mkdir"|"unlink"|"rename"|"replace"){return Some(Operation::PathMethod(method.to_owned()));}
  }
  None
 }
 pub(super) fn shared_resource_expression(&mut self,v:&Value,pre:&mut Vec<String>)->R<Option<String>>{
  let Some(op)=self.shared_operation(v)else{return Ok(None);};
  self.lower_resource_operation(op,v,pre).map(Some)
 }
 pub(super) fn resource_path_value(&self,v:&Value)->bool{self.shared_path(v)}
 pub(super) fn resource_open_value(&self,v:&Value)->bool{if self.shared_callable_opens_file(v){return true;}match self.shared_operation(v){Some(Operation::BuiltinOpen)=>true,Some(Operation::PathMethod(op))=>op=="open",_=>false}}
 pub(super) fn set_resource_alias(&mut self,target:&Value,value:&Value){
  if let Some(alias)=name(target){
   if self.shared_path(value){self.resource_paths.insert(alias.into());}else{self.resource_paths.remove(alias);}
   if self.resource_open_value(value)||self.resource_profile.handles(value){self.resource_profile.add_handle(alias.into());}
  }
 }
 pub(super) fn shared_resource_handle(&self,v:&Value)->bool{self.resource_profile.handles(v)}
 pub(super) fn propagate_shared_exception(&mut self,result:&str,pre:&mut Vec<String>){
  let error=self.fresh("source_shared_exception");
  pre.push(format!("if {result}.get('exception', None) is not None:"));
  pre.push(format!("    {error} = {{'$python-projected-exception-value': {result}['exception']}}"));
  pre.push(format!("    raise {error}"));
 }
 fn enter_shared(&mut self,item:&Value,asynchronous:bool,depth:usize,lines:&mut Vec<String>)->R<Exit>{
  let source=&item["context_expr"];let mut pre=vec![];
  let entered=if !asynchronous&&self.resource_open_value(source){
   let handle_value=if let Some(operation)=self.shared_operation(source){self.lower_resource_operation(operation,source,&mut pre)?}else{self.shared_callable_call(source,&mut pre)?.ok_or("E_SCOPE: original shared file context identity")?};
   let handle=self.fresh("entered_shared_file");pre.push(format!("{handle} = {handle_value}"));
   if !item["optional_vars"].is_null(){
    let alias=name(&item["optional_vars"]).ok_or("E_SCOPE: shared file resource requires lexical context target")?.to_owned();
    self.resource_profile.add_handle(alias.clone());self.env.insert(alias.clone(),Role::Scalar);
    pre.push(format!("{alias} = {handle}"));
   }
   Entered::File(handle)
  }else{
   let class=self.role(source).instance().cloned().or_else(||if k(source)=="Call"{resolve_ctor(self.modules,self.classes,self.module,&source["func"])}else{None}).ok_or("E_SCOPE: shared source context has no exact original class identity")?;
   let enter=if asynchronous{"__aenter__"}else{"__enter__"};let exit=if asynchronous{"__aexit__"}else{"__exit__"};
   if self.declared_method(&class,enter).is_none()||self.declared_method(&class,exit).is_none(){return Err("E_SCOPE: original context class lacks independently admitted lifecycle methods".into());}
   if asynchronous&&[enter,exit].iter().any(|method|self.declared_method(&class,method).is_none_or(|(_,d)|k(&d.definition)!="AsyncFunctionDef"||super::repository_shared_async::generator_body(&d.definition))){return Err("E_SCOPE: source context methods must return actual admitted awaitables".into());}
   let handle=self.materialize(source,&mut pre)?;self.require_handle(&handle,&mut pre);
   let entered=self.invoke(&class,enter,Some(&handle),vec![],&mut pre)?;let entered=if asynchronous{let result=self.fresh("source_async_context_entry");pre.push(format!("{result} = await ({entered})"));result}else{entered};
   if !item["optional_vars"].is_null(){
    let alias=name(&item["optional_vars"]).ok_or("E_SCOPE: shared source context target identity")?.to_owned();
    let role=self.roles.result(&class,enter);
    self.env.insert(alias.clone(),role);pre.push(format!("{alias} = {entered}"));
   }
   Entered::Owned{class,handle,asynchronous}
  };
  let done=self.fresh("shared_context_exit_entered");pre.push(format!("{done} = False"));
  for line in pre{Self::line(lines,depth,&line);}Ok(Exit{entered,done})
 }
 fn exit_shared(&mut self,exit:&Exit,error:Option<&str>,depth:usize,lines:&mut Vec<String>)->R<Option<String>>{
  Self::line(lines,depth,&format!("{} = True",exit.done));let mut pre=vec![];
  let result=match &exit.entered{
   Entered::File(handle)=>{self.resource_effect("close",vec![handle.clone()],&mut pre);None},
   Entered::Owned{class,handle,asynchronous}=>{
    let args=if let Some(error)=error{vec![primitive("exception_type",&[error.into()]),error.into(),format!("{{'$python-source-traceback': {error}}}")]}else{vec!["None".into(),"None".into(),"None".into()]};
    let method=if *asynchronous{"__aexit__"}else{"__exit__"};
    let result=self.invoke(class,method,Some(handle),args,&mut pre)?;let result=if *asynchronous{let value=self.fresh("source_async_context_exit");pre.push(format!("{value} = await ({result})"));value}else{result};
    let role=self.roles.result(class,method);Some(self.truth(&result,&role,&mut pre)?)
   }
  };
  for line in pre{Self::line(lines,depth,&line);}
  // Retire closed handle numbering after the final live file context.
  // This changes only the virtual namespace, never the source object IDs.
  Self::line(lines,depth,&format!("if {} is not None:",heap_primitive("shared_resource_get",&[self.heap.clone()])));
  let mut cleanup=vec![];self.resource_effect("seal",vec![],&mut cleanup);
  for line in cleanup{Self::line(lines,depth+1,&line);}
  Ok(result)
 }
 fn with_items(&mut self,items:&[Value],body:&Value,asynchronous:bool,depth:usize,lines:&mut Vec<String>)->R<()>{
  let Some((item,rest))=items.split_first()else{return self.block(body,depth,lines);};
  if self.role(&item["context_expr"]).instance().is_none()&&(asynchronous||!self.resource_open_value(&item["context_expr"])){
   let mut pre=vec![];let value=self.materialize(&item["context_expr"],&mut pre)?;for p in pre{Self::line(lines,depth,&p);}
   let target=if item["optional_vars"].is_null(){String::new()}else{let alias=name(&item["optional_vars"]).ok_or("E_SCOPE: source async generator context lexical target")?;self.env.insert(alias.into(),self.role(&item["context_expr"]).element());format!(" as {alias}")};Self::line(lines,depth,&format!("{}with {value}{target}:",if asynchronous{"async "}else{""}));
   return self.with_items(rest,body,asynchronous,depth+1,lines);
  }
  let exit=self.enter_shared(item,asynchronous,depth,lines)?;
  Self::line(lines,depth,"try:");Self::line(lines,depth+1,"try:");
  self.with_items(rest,body,asynchronous,depth+2,lines)?;
  let error=self.fresh("actual_shared_context_exception");
  Self::line(lines,depth+1,&format!("except BaseException as {error}:"));
  Self::line(lines,depth+2,&format!("if {}:",exit.done));Self::line(lines,depth+3,"raise");
  let suppressed=self.exit_shared(&exit,Some(&error),depth+2,lines)?;
  if let Some(result)=suppressed{Self::line(lines,depth+2,&format!("if not ({result}):"));Self::line(lines,depth+3,"raise");}else{Self::line(lines,depth+2,"raise");}
  Self::line(lines,depth,"finally:");Self::line(lines,depth+1,&format!("if not {}:",exit.done));self.exit_shared(&exit,None,depth+2,lines)?;Ok(())
 }
 pub(super) fn shared_with(&mut self,node:&Value,depth:usize,lines:&mut Vec<String>)->R<()>{
  let items=node["items"].as_array().filter(|a|!a.is_empty()).ok_or("E_SCOPE: shared source context items")?;
  self.with_items(items,&node["body"],false,depth,lines)
 }
 pub(super) fn shared_async_with(&mut self,node:&Value,depth:usize,lines:&mut Vec<String>)->R<()>{
  let items=node["items"].as_array().filter(|a|!a.is_empty()).ok_or("E_SCOPE: original async context items")?;
  self.with_items(items,&node["body"],true,depth,lines)
 }
 pub(super) fn shared_try(&mut self,node:&Value,depth:usize,lines:&mut Vec<String>)->R<()>{
  Self::line(lines,depth,"try:");let prior=self.env.clone();let paths=self.resource_paths.clone();let calls=self.callables.clone();let mutable=self.mutable_locals.clone();self.block(&node["body"],depth+1,lines)?;
  let mut branches=vec![(self.env.clone(),self.resource_paths.clone(),self.callables.clone(),self.mutable_locals.clone())];
  for handler in node["handlers"].as_array().ok_or("E_SCOPE: original shared source handlers")?{
   self.env=prior.clone();self.resource_paths=paths.clone();self.callables=calls.clone();self.mutable_locals=mutable.clone();
   let header=if handler["type"].is_null(){"except:".to_owned()}else{
    let ty=text(self.source(),&handler["type"]).ok_or("E_SCOPE: original shared exception type bytes")?.to_owned();
    if let Some(name)=handler["name"].as_str(){self.env.insert(name.into(),Role::Scalar);format!("except {ty} as {name}:")}else{format!("except {ty}:")}
   };
   Self::line(lines,depth,&header);self.block(&handler["body"],depth+1,lines)?;branches.push((self.env.clone(),self.resource_paths.clone(),self.callables.clone(),self.mutable_locals.clone()));
  }
  if node["orelse"].as_array().is_some_and(|a|!a.is_empty()){
   self.env=branches[0].0.clone();self.resource_paths=branches[0].1.clone();self.callables=branches[0].2.clone();self.mutable_locals=branches[0].3.clone();Self::line(lines,depth,"else:");self.block(&node["orelse"],depth+1,lines)?;branches[0]=(self.env.clone(),self.resource_paths.clone(),self.callables.clone(),self.mutable_locals.clone());
  }
  self.env=prior;self.resource_paths=paths;self.callables=calls;self.mutable_locals=mutable;
  for (env,paths,calls,mutable) in branches{for(k,v)in env{let old=self.env.get(&k).cloned().unwrap_or(Role::Unknown);self.env.insert(k,self.roles.join(&old,&v));}self.resource_paths=self.resource_paths.intersection(&paths).cloned().collect();self.callables=super::repository_shared_callables::merge_callables(&self.callables,&calls);self.mutable_locals.extend(mutable);}
  if node["finalbody"].as_array().is_some_and(|a|!a.is_empty()){Self::line(lines,depth,"finally:");self.block(&node["finalbody"],depth+1,lines)?;}
  Ok(())
 }
}
impl ResourceValueLowering for IdentityLower<'_>{
 fn resource_source(&self)->&str{self.source()}
 fn resource_handle(&self,v:&Value)->bool{self.resource_profile.handles(v)}
 fn resource_file_identity(&self,v:&Value)->Option<String>{v["nativeSourceCapturedValue"].as_str().map(str::to_owned).or_else(||text(self.source(),v).map(str::to_owned))}
 fn resource_builtin_binding(&self,v:&Value)->bool{self.resource_profile.builtin_binding(v)}
 fn resource_eager(&mut self,v:&Value,pre:&mut Vec<String>)->R<String>{
  let value=if let Some(captured)=v["nativeSourceCapturedValue"].as_str(){captured.to_owned()}else{self.materialize(v,pre)?};
  // JSON source data serializes the original values, not the native heap
  // container reference markers used to preserve mutable identity.
  let projected=self.fresh("actual_shared_resource_operand");pre.push(format!("{projected} = {}",heap_primitive("shared_collection_project",&[self.heap.clone(),value])));Ok(projected)
 }
 fn resource_effect(&mut self,op:&str,mut args:Vec<String>,pre:&mut Vec<String>)->String{
  args.insert(0,heap_primitive("shared_resource_get",&[self.heap.clone()]));
  let result=self.fresh("source_resource_transition");pre.push(format!("{result} = {}",primitive(op,&args)));
  pre.push(format!("{} = {}",self.heap,heap_primitive("shared_resource_put",&[self.heap.clone(),format!("{result}['store']")])));
  format!("{result}['result']")
 }
}
pub(super) fn namespace(heap:&Value)->Option<&Value>{
 heap.as_array()?.iter().find(|row|row["class"]==RESOURCE_TAG)?.get("fields")?.get("store")
}
pub(super) fn is_metadata(row:&Value)->bool{matches!(row["class"].as_str(),Some(RESOURCE_TAG|ARRAY_TAG|RECORD_TAG))}
pub(super) fn marker(v:&Value)->Option<u64>{if v.as_object().is_some_and(|m|m.len()==2)&&v[REF_SCHEMA]==CONTAINER_SCHEMA{v[REF].as_u64()}else{None}}
pub(super) fn contents<'a>(heap:&'a Value,v:&'a Value)->Option<&'a Value>{
 let Some(id)=marker(v)else{return Some(v);};let row=heap.as_array()?.get(id as usize)?;
 if !matches!(row["class"].as_str(),Some(ARRAY_TAG|RECORD_TAG)){return None;}row["fields"].get("value")
}
pub(super) fn project(heap:&Value,v:&Value,active:&mut BTreeSet<u64>)->Option<Value>{
 if let Some(id)=marker(v){if !active.insert(id){return None;}let value=project(heap,contents(heap,v)?,active);active.remove(&id);return value;}
 match v{Value::Array(a)=>Some(Value::Array(a.iter().map(|v|project(heap,v,active)).collect::<Option<Vec<_>>>()?)),Value::Object(o)=>Some(Value::Object(o.iter().map(|(k,v)|Some((k.clone(),project(heap,v,active)?))).collect::<Option<serde_json::Map<_,_>>>()?)),_=>Some(v.clone())}
}
pub(super) fn member_fields(heap:&Value,handle:u64)->Option<Value>{
 let raw=super::object_fields(heap,handle)?;project(heap,raw,&mut BTreeSet::new())
}
pub(super) fn contract_fields(heap:&Value,handle:u64)->Option<Value>{
 let mut fields=member_fields(heap,handle)?;
 if let Some(store)=namespace(heap){fields[STORE]=store.clone();}Some(fields)
}
