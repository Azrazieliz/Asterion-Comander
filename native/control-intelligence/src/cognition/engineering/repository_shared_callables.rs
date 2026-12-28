//! First-class source-local callable identities for cross-class shared heaps.
//! Each descriptor captures the exact declaration and receiver at evaluation,
//! not a duplicate member lookup at the later invocation. Dynamic dispatch
//! is confined to source-owned, independently discovered declarations.
use super::*;
use super::super::repository_owned_resources::{Operation,ResourceValueLowering};
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]
pub(super) enum CallableTarget{Method(Key,String),Super(Key,String),Constructor(Key),Root(usize,String),Path(String),File(String)}
impl CallableTarget{
 fn tag(&self,modules:&[Module])->String{match self{Self::Method(class,m)=>format!("method:{}:{m}",class_tag(modules,class)),Self::Super(class,m)=>format!("super:{}:{m}",class_tag(modules,class)),Self::Constructor(class)=>format!("constructor:{}",class_tag(modules,class)),Self::Root(module,m)=>format!("root:{}:{m}",modules[*module].module_name),Self::Path(m)=>format!("virtual-path:{m}"),Self::File(m)=>format!("virtual-file:{m}")}}
 fn role(&self,roles:&Roles)->Role{match self{Self::Method(class,m)|Self::Super(class,m)=>roles.result(class,m),Self::Constructor(class)=>Role::Instance(class.clone()),Self::Root(module,m)=>roles.root_result(*module,m),_=>Role::Scalar}}
}
pub(super) type Callables=BTreeMap<String,BTreeSet<CallableTarget>>;
pub(super) fn merge_callables(a:&Callables,z:&Callables)->Callables{let mut result=a.clone();for(k,v)in z{result.entry(k.clone()).or_default().extend(v.iter().cloned());}result}
fn descriptor(target:&CallableTarget,receiver:&str,modules:&[Module])->String{format!("{{'$asterion-source-callable': {}, 'receiver': {receiver}}}",quote(&target.tag(modules)))}
impl IdentityLower<'_>{
 fn callable_attribute(&self,value:&Value)->Option<CallableTarget>{
  if k(value)!="Attribute"{return None;}let attr=value["attr"].as_str()?;let receiver=&value["value"];
  if let Some(class)=self.role(receiver).instance().cloned(){if self.has_receiver_method(&class,attr,false){return Some(CallableTarget::Method(class,attr.into()));}return None;}
  if self.resource_path_value(receiver)&&matches!(attr,"open"|"read_text"|"write_text"|"exists"|"is_file"|"is_dir"|"mkdir"|"unlink"|"rename"|"replace"|"joinpath"){return Some(CallableTarget::Path(attr.into()));}
  if self.shared_resource_handle(receiver)&&matches!(attr,"read"|"readline"|"readlines"|"write"|"writelines"|"seek"|"tell"|"flush"|"close"|"readable"|"writable"|"seekable"){return Some(CallableTarget::File(attr.into()));}
  None
 }
 pub(super) fn shared_callable_role(&self,call:&Value)->Option<Role>{
  if k(call)!="Call"{return None;}let targets=self.callables.get(name(&call["func"])?)?;Some(targets.iter().fold(Role::Unknown,|a,t|{let role=t.role(self.roles);let declaration=match t{CallableTarget::Method(class,m)|CallableTarget::Super(class,m)=>self.declared_method(class,m).map(|(_,d)|&d.definition),CallableTarget::Root(module,m)=>root_declaration(self.modules,*module,m),_=>None};let role=declaration.map(|d|super::repository_shared_async::call_role(d,role.clone())).unwrap_or(role);self.roles.join(&a,&role)}))
 }
 pub(super) fn shared_callable_opens_file(&self,call:&Value)->bool{if k(call)!="Call"{return false;}name(&call["func"]).and_then(|n|self.callables.get(n)).is_some_and(|targets|!targets.is_empty()&&targets.iter().all(|t|matches!(t,CallableTarget::Path(m) if m=="open")))}
 pub(super) fn shared_callable_path_result(&self,call:&Value)->bool{if k(call)!="Call"{return false;}name(&call["func"]).and_then(|n|self.callables.get(n)).is_some_and(|targets|!targets.is_empty()&&targets.iter().all(|t|matches!(t,CallableTarget::Path(m) if matches!(m.as_str(),"joinpath"|"rename"|"replace"))))}
 pub(super) fn capture_callable(&mut self,value:&Value,pre:&mut Vec<String>)->R<Option<(String,BTreeSet<CallableTarget>)>>{
  if let Some(alias)=name(value){if let Some(targets)=self.callables.get(alias).cloned(){let captured=self.fresh("captured_callable_value");pre.push(format!("{captured} = {alias}"));return Ok(Some((captured,targets)));}}
  if let Some(target)=self.callable_attribute(value){
   let receiver=if matches!(&target,CallableTarget::File(_)){text(self.source(),&value["value"]).ok_or("E_SCOPE: original bound file callable receiver")?.to_owned()}else{self.materialize(&value["value"],pre)?};
   if let CallableTarget::Method(class,m)=&target{self.require_handle(&receiver,pre);self.verify_bound_method(class,m,&receiver,false,pre);}
   let captured=self.fresh("captured_source_callable");pre.push(format!("{captured} = {}",descriptor(&target,&receiver,self.modules)));return Ok(Some((captured,BTreeSet::from([target]))));
  }
  if k(value)=="Attribute"{if let Some((anchor,receiver))=self.super_anchor(&value["value"],pre)?{let m=value["attr"].as_str().ok_or("E_SCOPE: original bound super attribute")?;self.verify_bound_method(&anchor,m,&receiver,true,pre);let target=CallableTarget::Super(anchor,m.into());let captured=self.fresh("captured_mro_super_callable");pre.push(format!("{captured} = {}",descriptor(&target,&receiver,self.modules)));return Ok(Some((captured,BTreeSet::from([target]))));}}
  if source_global_callable(&self.env,value){
   let target=resolve_ctor(self.modules,self.classes,self.module,value).map(CallableTarget::Constructor).or_else(||resolve_root(self.modules,self.module,value).map(|(i,m)|CallableTarget::Root(i,m)));
   if let Some(target)=target{let captured=self.fresh("captured_source_callable");pre.push(format!("{captured} = {}",descriptor(&target,"None",self.modules)));return Ok(Some((captured,BTreeSet::from([target]))));}
  }
  // Ordinary dynamic method lookup. Evaluate receiver then selector,
  // choose from the actual source class declaration at runtime and retain
  // the bound receiver, even when its original member is reassigned.
  if k(value)=="Call"&&name(&value["func"])==Some("getattr")&&self.original_builtin("getattr")&&value["args"].as_array().is_some_and(|a|a.len()==2)&&value["keywords"].as_array().is_some_and(Vec::is_empty){
   if let Some(class)=self.role(&value["args"][0]).instance().cloned(){
    let candidates=self.roles.hierarchy.keys().filter(|actual|self.roles.is_subclass(actual,&class)).flat_map(|actual|self.roles.hierarchy.get(actual).into_iter().flatten()).flat_map(|owner|self.classes[owner].methods.keys()).filter(|m|self.has_receiver_method(&class,m,false)).cloned().collect::<BTreeSet<_>>();
    let exact=literal(&value["args"][1]).and_then(|v|v.as_str().map(str::to_owned));if exact.as_ref().is_some_and(|n|!candidates.contains(n)){return Ok(None);}
    let receiver=self.materialize(&value["args"][0],pre)?;self.require_handle(&receiver,pre);let selector=self.materialize(&value["args"][1],pre)?;
    let captured=self.fresh("selected_source_callable");let mut targets=BTreeSet::new();
    for (i,m) in candidates.into_iter().filter(|m|exact.as_ref().is_none_or(|n|n==m)).enumerate(){let target=CallableTarget::Method(class.clone(),m.clone());pre.push(format!("{} {selector} == {}:",if i==0{"if"}else{"elif"},quote(&m)));let mut branch=vec![];self.verify_bound_method(&class,&m,&receiver,false,&mut branch);pre.extend(branch.into_iter().map(|line|format!("    {line}")));pre.push(format!("    {captured} = {}",descriptor(&target,&receiver,self.modules)));targets.insert(target);}
    if targets.is_empty(){return Ok(None);}pre.push("else:".into());pre.push("    raise AttributeError('original source method is not present')".into());return Ok(Some((captured,targets)));
   }
  }
  Ok(None)
 }
 fn dispatch_captured(&mut self,target:&CallableTarget,captured:&str,call:&Value,pre:&mut Vec<String>)->R<String>{
  match target{
   CallableTarget::Method(class,m)=>{let args=self.arguments_shared(call,pre)?;self.invoke(class,m,Some(&format!("{captured}['receiver']")),args,pre)},
   CallableTarget::Super(class,m)=>{let args=self.arguments_shared(call,pre)?;self.invoke_super(class,m,&format!("{captured}['receiver']"),args,pre)},
   CallableTarget::Constructor(class)=>{let args=self.arguments_shared(call,pre)?;self.invoke(class,"__init__",None,args,pre)},
   CallableTarget::Root(module,m)=>{if self.roles.root_functions.contains(&(*module,m.clone())){let args=self.arguments_shared(call,pre)?;self.invoke_root(*module,m,args,pre)}else{
    // The exact original ordinary value callable remains under the
    // repository linker. A qualified helper may not receive object IDs.
    if call["args"].as_array().into_iter().flatten().chain(call["keywords"].as_array().into_iter().flatten().map(|r|&r["value"])).any(|a|self.role(a).contains_identity()){return Err("E_SCOPE: original callable alias cannot leak class identity into a value-only helper".into());}let names=self.arguments(call,pre)?;let function=if *module==self.module{m.clone()}else{self.imports.insert((self.modules[*module].module_name.clone(),m.clone()));m.clone()};Ok(format!("{function}({})",names.join(", ")))
   }},
   CallableTarget::Path(m)|CallableTarget::File(m)=>{
    let mut synthetic=call.clone();synthetic["func"]=json!({"_type":"Attribute","attr":m,"value":{"_type":"Name","nativeSourceCapturedValue":format!("{captured}['receiver']")}});
    let op=if matches!(target,CallableTarget::File(_)){Operation::File(m.clone())}else if m=="joinpath"{Operation::Path("path".into())}else{Operation::PathMethod(m.clone())};self.lower_resource_operation(op,&synthetic,pre)
   }
  }
 }
 pub(super) fn shared_callable_call(&mut self,call:&Value,pre:&mut Vec<String>)->R<Option<String>>{
  if k(call)!="Call"{return Ok(None);}
  let (captured,targets)=if let Some(alias)=name(&call["func"]){let Some(targets)=self.callables.get(alias).cloned()else{return Ok(None);};let captured=self.fresh("invoked_source_callable");pre.push(format!("{captured} = {alias}"));(captured,targets)}else if k(&call["func"])=="Call"{let Some(pair)=self.capture_callable(&call["func"],pre)?else{return Ok(None);};pair}else{return Ok(None);};
  let out=self.fresh("bound_source_callable_result");
  for (i,target) in targets.iter().enumerate(){let mut branch=vec![];let value=self.dispatch_captured(target,&captured,call,&mut branch)?;branch.push(format!("{out} = {value}"));pre.push(format!("{} {captured}['$asterion-source-callable'] == {}:",if i==0{"if"}else{"elif"},quote(&target.tag(self.modules))));pre.extend(branch.into_iter().map(|line|format!("    {line}")));}
  pre.push("else:".into());pre.push("    raise TypeError('original captured source callable identity unavailable')".into());Ok(Some(out))
 }
}
