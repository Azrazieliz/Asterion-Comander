//! Exact source-bound resource operations for the original object protocol.
//! Source aliases are resolved before lowering, not matched by task/domain.
//! Every actual IO effect is a transition of a reserved virtual namespace,
//! carried through the ordinary source object state; no host file is touched.
use super::*;

pub(super) const STORE:&str="$asterion-original-virtual-source-store";
const PREFIX:&str="__asterion_owned_virtual_source_";
#[derive(Clone,Debug,Eq,PartialEq)]
enum Binding { Module(String), Symbol(String,String), Other }
#[derive(Clone,Debug,Eq,PartialEq)]
pub(super) enum Operation { Path(String), File(String), Codec(String), BuiltinOpen, PathMethod(String) }
#[derive(Clone)]
struct OwnedContext{owner:ClassRef,state:String,backing:Option<String>}
#[derive(Clone)]
enum ExitMechanism{File{handle:String},Owned{context:OwnedContext,operation:String}}
#[derive(Clone)]
pub(super) struct ActiveExit{done:String,mechanism:ExitMechanism}
#[derive(Clone)]
pub(super) struct Resources {
 bindings:BTreeMap<String,Binding>,
 locals:BTreeSet<String>,
 path_members:BTreeSet<String>,
 path_locals:BTreeSet<String>,
 handle_locals:BTreeSet<String>,
 pub(super) active:Vec<ActiveExit>,
 contexts:BTreeMap<String,OwnedContext>,
 pub(super) used:bool,
 valid:bool,
}
fn store_name(v:&Value)->Option<&str>{
 (k(v)=="Name"&&matches!(k(&v["ctx"]),"Store"|"Del")).then(||v["id"].as_str()).flatten()
}
fn writes(v:&Value,out:&mut BTreeSet<String>){
 walk(v,&mut |part|{
  if let Some(n)=store_name(part){out.insert(n.to_owned());}
  if matches!(k(part),"FunctionDef"|"AsyncFunctionDef"|"ClassDef"){if let Some(n)=part["name"].as_str(){out.insert(n.into());}}
  if matches!(k(part),"Import"|"ImportFrom"){for a in part["names"].as_array().into_iter().flatten(){if let Some(n)=a["name"].as_str(){out.insert(a["asname"].as_str().unwrap_or_else(||n.split('.').next().unwrap_or(n)).into());}}}
 });
}
fn module_bindings(module:&Module,modules:&[Module])->(BTreeMap<String,Binding>,bool){
 let mut bindings=BTreeMap::new();let mut valid=true;
 let stdlib=|m:&str|matches!(m,"json"|"pathlib"|"io"|"builtins"|"os.path"|"os")&&!modules.iter().any(|u|u.module_name==m);
 let mut insert=|name:String,v:Binding|{if bindings.insert(name.clone(),v).is_some(){bindings.insert(name,Binding::Other);}};
 for part in &module.body{
  match k(part){
   "Import"=>for a in part["names"].as_array().into_iter().flatten(){
    let Some(m)=a["name"].as_str()else{continue;};let local=a["asname"].as_str().unwrap_or_else(||m.split('.').next().unwrap_or(m));
    let identity=if a["asname"].is_null(){m.split('.').next().unwrap_or(m)}else{m};
    insert(local.into(),if stdlib(m)&&stdlib(identity){Binding::Module(identity.into())}else{Binding::Other});
   },
   "ImportFrom"=>for a in part["names"].as_array().into_iter().flatten(){
    let Some(n)=a["name"].as_str()else{continue;};if n=="*"{valid=false;continue;}
    let m=part["module"].as_str().unwrap_or("");let local=a["asname"].as_str().unwrap_or(n);
    insert(local.into(),if part["level"]==0&&stdlib(m){Binding::Symbol(m.into(),n.into())}else{Binding::Other});
   },
   "FunctionDef"|"AsyncFunctionDef"|"ClassDef"=>{if let Some(n)=part["name"].as_str(){insert(n.into(),Binding::Other);}},
   _=>{let mut assigned=BTreeSet::new();writes(part,&mut assigned);for n in assigned{insert(n,Binding::Other);}},
  }
 }
 // A source-side assignment to an imported namespace attribute invalidates
 // its stdlib callable identity; never apply magic semantics behind a patch.
 for part in &module.body{
  walk(part,&mut |n|{
   if k(n)=="Attribute"&&matches!(k(&n["ctx"]),"Store"|"Del"){if let Some(root)=dotted(n).and_then(|p|p.first().cloned()){if bindings.contains_key(&root){bindings.insert(root,Binding::Other);}}}
  });
 }
 (bindings,valid&&!module.source.contains(PREFIX))
}
fn method_locals(m:&Method)->BTreeSet<String>{
 let mut out=m.arguments.iter().cloned().collect::<BTreeSet<_>>();out.insert(m.receiver.clone());writes(&m.definition["body"],&mut out);out
}
fn imported(bindings:&BTreeMap<String,Binding>,locals:&BTreeSet<String>,node:&Value)->Option<(String,String)>{
 let parts=dotted(node)?;let root=parts.first()?;if locals.contains(root){return None;}
 match bindings.get(root){
  Some(Binding::Symbol(m,n)) if parts.len()==1=>Some((m.clone(),n.clone())),
  Some(Binding::Module(m)) if parts.len()==2=>Some((m.clone(),parts[1].clone())),
  Some(Binding::Module(m)) if m=="os"&&parts.len()==3&&parts[1]=="path"=>Some(("os.path".into(),parts[2].clone())),
  None if parts.len()==1&&root=="open"=>Some(("builtins".into(),"open".into())),
  _=>None,
 }
}
fn annotation_path(bindings:&BTreeMap<String,Binding>,locals:&BTreeSet<String>,v:&Value)->bool{
 imported(bindings,locals,v).is_some_and(|(m,n)|m=="pathlib"&&matches!(n.as_str(),"Path"|"PosixPath")) ||
 k(v)=="Subscript"&&annotation_path(bindings,locals,&v["slice"])
}
fn known_path(bindings:&BTreeMap<String,Binding>,locals:&BTreeSet<String>,path_locals:&BTreeSet<String>,path_members:&BTreeSet<String>,receiver:&str,v:&Value)->bool{
 if name(v).is_some_and(|n|path_locals.contains(n))||attr(v,receiver).is_some_and(|n|path_members.contains(n)){return true;}
 if k(v)=="Call"{
  if imported(bindings,locals,&v["func"]).is_some_and(|(m,n)|m=="pathlib"&&matches!(n.as_str(),"Path"|"PosixPath")){return true;}
  if k(&v["func"])=="Attribute"&&matches!(v["func"]["attr"].as_str(),Some("joinpath"|"rename"|"replace"|"with_name"|"with_suffix")){return known_path(bindings,locals,path_locals,path_members,receiver,&v["func"]["value"]);}
 }
 if k(v)=="BinOp"&&k(&v["op"])=="Div"{return known_path(bindings,locals,path_locals,path_members,receiver,&v["left"]);}
 k(v)=="Attribute"&&v["attr"]=="parent"&&known_path(bindings,locals,path_locals,path_members,receiver,&v["value"])
}
fn path_arguments(bindings:&BTreeMap<String,Binding>,m:&Method,locals:&BTreeSet<String>)->BTreeSet<String>{
 let mut paths=BTreeSet::new();
 for p in ["args","posonlyargs","kwonlyargs"]{for a in m.definition["args"][p].as_array().into_iter().flatten(){
  if annotation_path(bindings,locals,&a["annotation"]){if let Some(n)=a["arg"].as_str(){paths.insert(n.to_owned());}}
 }}
 paths
}
fn assignment(v:&Value)->Option<(&Value,&Value)>{
 match k(v){
  "Assign"=>v["targets"].as_array().filter(|a|a.len()==1).map(|a|(&a[0],&v["value"])),
  "AnnAssign" if !v["value"].is_null()=>Some((&v["target"],&v["value"])),
  _=>None,
 }
}
fn operation(bindings:&BTreeMap<String,Binding>,locals:&BTreeSet<String>,path_locals:&BTreeSet<String>,path_members:&BTreeSet<String>,handles:&BTreeSet<String>,receiver:&str,v:&Value)->Option<Operation>{
 let is_path=|v:&Value|known_path(bindings,locals,path_locals,path_members,receiver,v);
 if k(v)=="BinOp"&&k(&v["op"])=="Div"&&is_path(&v["left"]){return Some(Operation::Path("path".into()));}
 if k(v)=="Attribute"{
  let a=v["attr"].as_str()?;if name(&v["value"]).is_some_and(|n|handles.contains(n)){
   return Some(Operation::File(match a{"closed"=>"closed","name"=>"file_name","mode"=>"file_mode",_=>return None}.into()));
  }
  if is_path(&v["value"]){return Some(Operation::Path(match a{"parent"=>"path_parent","name"=>"path_name","suffix"=>"path_suffix","stem"=>"path_stem",_=>return None}.into()));}
 }
 if k(v)!="Call"{return None;}
 let f=&v["func"];
 if let Some((module,symbol))=imported(bindings,locals,f){
  return match module.as_str(){
   "json" if matches!(symbol.as_str(),"load"|"dump"|"loads"|"dumps")=>Some(Operation::Codec(symbol)),
   "pathlib" if matches!(symbol.as_str(),"Path"|"PosixPath")=>Some(Operation::Path("path".into())),
   "io"|"builtins" if symbol=="open"=>Some(Operation::BuiltinOpen),
   "os.path" if matches!(symbol.as_str(),"join"|"dirname"|"basename")=>Some(Operation::Path(match symbol.as_str(){"join"=>"os_path_join","dirname"=>"os_path_dirname",_=>"os_path_basename"}.into())),
   "os.path" if matches!(symbol.as_str(),"exists"|"isfile"|"isdir")=>Some(Operation::PathMethod(match symbol.as_str(){"exists"=>"exists","isfile"=>"is_file",_=>"is_dir"}.into())),
   "os" if matches!(symbol.as_str(),"remove"|"unlink"|"makedirs"|"mkdir"|"rename"|"replace")=>Some(Operation::PathMethod(match symbol.as_str(){"remove"|"unlink"=>"unlink","makedirs"=>"makedirs","mkdir"=>"mkdir",_=>symbol.as_str()}.into())),
   _=>None
  };
 }
 if k(f)=="Attribute"{
  let a=f["attr"].as_str()?;
  if name(&f["value"]).is_some_and(|n|handles.contains(n))&&matches!(a,"read"|"readline"|"readlines"|"write"|"writelines"|"seek"|"tell"|"flush"|"close"|"readable"|"writable"|"seekable"){
   return Some(Operation::File(a.into()));
  }
  if is_path(&f["value"]){
   if a=="joinpath"{return Some(Operation::Path("path".into()));}
   if matches!(a,"exists"|"is_file"|"is_dir"|"open"|"read_text"|"write_text"|"mkdir"|"unlink"|"rename"|"replace"){return Some(Operation::PathMethod(a.into()));}
  }
 }
 None
}
impl Resources{
 pub(super) fn for_method(modules:&[Module],class:&Class,m:&Method)->Self{
  let(bindings,valid)=module_bindings(&modules[class.reference.module],modules);
  let locals=method_locals(m);
  let mut path_members=BTreeSet::new();let mut all_paths=BTreeMap::<String,BTreeSet<String>>::new();
  for method in class.methods.values(){all_paths.insert(method.symbol.clone(),path_arguments(&bindings,method,&method_locals(method)));}
  // Discover Path-valued member/local identities across actual source
  // assignments. No semantic choice depends on spelling of an app field.
  loop{
   let mut changed=false;
   for method in class.methods.values(){
    let ml=method_locals(method);let paths=all_paths.get_mut(&method.symbol).unwrap();
    walk(&method.definition["body"],&mut |n|{
     if let Some((target,value))=assignment(n){
      let typed=k(n)=="AnnAssign"&&annotation_path(&bindings,&ml,&n["annotation"]);
      if typed||known_path(&bindings,&ml,paths,&path_members,&method.receiver,value){
       if let Some(f)=attr(target,&method.receiver){changed|=path_members.insert(f.into());}
       if let Some(f)=name(target){changed|=paths.insert(f.into());}
      }
     }
    });
   }
   if !changed{break;}
  }
  let path_locals=all_paths.remove(&m.symbol).unwrap_or_default();
  let mut handle_locals=BTreeSet::new();
  walk(&m.definition["body"],&mut |n|{
   let pair=if k(n)=="withitem"&&!n["optional_vars"].is_null(){Some((&n["optional_vars"],&n["context_expr"]))}else{assignment(n)};
   if let Some((target,value))=pair{
    if value["func"].is_null(){return;}
    let op=operation(&bindings,&locals,&path_locals,&path_members,&BTreeSet::new(),&m.receiver,value);
    if matches!(&op,Some(Operation::BuiltinOpen))||matches!(&op,Some(Operation::PathMethod(x)) if x=="open"){if let Some(n)=name(target){handle_locals.insert(n.into());}}
   }
  });
  // Alias analysis only admits direct lexical aliases to proven handle
  // names. Non-source or borrowed handles are never treated as resources.
  loop{
   let mut changed=false;
   walk(&m.definition["body"],&mut |n|{if let Some((target,value))=assignment(n){if name(value).is_some_and(|v|handle_locals.contains(v)){if let Some(target)=name(target){changed|=handle_locals.insert(target.into());}}}});
   if !changed{break;}
  }
  Self{bindings,locals,path_members,path_locals,handle_locals,active:vec![],contexts:BTreeMap::new(),used:false,valid}
 }
 pub(super) fn operation(&self,receiver:&str,v:&Value)->Option<Operation>{
  if !self.valid{return None;}
  operation(&self.bindings,&self.locals,&self.path_locals,&self.path_members,&self.handle_locals,receiver,v)
 }
 pub(super) fn builtin_binding(&self,func:&Value)->bool{imported(&self.bindings,&self.locals,func).is_some()}
 pub(super) fn path_member(&self,n:&str)->bool{self.path_members.contains(n)}
 pub(super) fn path_members(&self)->&BTreeSet<String>{&self.path_members}
 pub(super) fn path_names(&self)->&BTreeSet<String>{&self.path_locals}
 pub(super) fn add_handle(&mut self,n:String){self.handle_locals.insert(n);}
 pub(super) fn path_expression(&self,receiver:&str,v:&Value)->bool{known_path(&self.bindings,&self.locals,&self.path_locals,&self.path_members,receiver,v)}
 pub(super) fn for_root(modules:&[Module],module:usize,definition:&Value,arguments:&[String])->Self{
  let m=Method{symbol:"<resource-root>".into(),definition:definition.clone(),receiver:String::new(),arguments:arguments.to_vec(),signature:String::new(),shapes:BTreeMap::new(),defaults:BTreeMap::new(),docstring:None,synthetic:String::new(),property:false};
  let class=Class{reference:ClassRef{module,name:String::new(),import:None},definition:Value::Null,methods:BTreeMap::from([(m.symbol.clone(),m.clone())]),members:BTreeMap::new(),static_values:BTreeMap::new(),state_name:String::new()};
  Self::for_method(modules,&class,&m)
 }
 pub(super) fn unshadowed_builtin(&self,name:&str)->bool{self.valid&&!self.locals.contains(name)&&!self.bindings.contains_key(name)}
 pub(super) fn handles(&self,v:&Value)->bool{name(v).is_some_and(|n|self.handle_locals.contains(n))}
 pub(super) fn candidate(&self,receiver:&str,v:&Value)->bool{self.operation(receiver,v).is_some()}
 pub(super) fn is_open(&self,receiver:&str,v:&Value)->bool{
  match self.operation(receiver,v){Some(Operation::BuiltinOpen)=>true,Some(Operation::PathMethod(s))=>s=="open",_=>false}
 }
 pub(super) fn path_parameter(&self,n:&str)->bool{self.path_locals.contains(n)}
}
fn primitive(op:&str,args:&[String])->String{format!("{PREFIX}{op}({})",args.join(", "))}
impl Lower<'_>{
 pub(super) fn resource_candidate(&self,v:&Value)->bool{self.resources.candidate(&self.method.receiver,v)||self.custom_context_receiver(v).is_some()||self.bound_callback_candidate(v)}
 pub(super) fn custom_context_alias(&self,v:&Value)->bool{name(v).is_some_and(|n|self.resources.contexts.contains_key(n))}
 fn custom_context_receiver(&self,v:&Value)->Option<(OwnedContext,String,bool)>{
  let target=if k(v)=="Call"{&v["func"]}else{v};if k(target)!="Attribute"{return None;}
  let alias=name(&target["value"])?;let context=self.resources.contexts.get(alias)?.clone();let member=target["attr"].as_str()?.to_owned();
  Some((context,member,k(v)=="Call"))
 }
 pub(super) fn resource_context_target(&self,v:&Value)->bool{k(v)=="Attribute"&&self.custom_context_alias(&v["value"])}
 pub(super) fn write_context_target(&mut self,v:&Value,value:&str,depth:usize,lines:&mut Vec<String>)->R<bool>{
  if !self.resource_context_target(v){return Ok(false);}
  let (context,field,_)=self.custom_context_receiver(v).ok_or("E_SCOPE: original custom context target identity")?;
  let class=self.class_at(&context.owner).ok_or("E_SCOPE: original source context class")?;
  if class.methods.get(&field).is_some_and(|m|m.property){return Err("E_SCOPE: original custom context property setter semantics".into());}
  let mut pre=vec![];let state=self.context_current_state(&context,&mut pre);
  pre.push(format!("{} = {{**{state}, {}: ({value})}}",context.state,quote(&field)));
  self.context_sync(&context,&mut pre);
  for line in pre{Self::indent(lines,depth,&line);}Ok(true)
 }
 fn context_current_state(&mut self,context:&OwnedContext,pre:&mut Vec<String>)->String{
  let state=context.backing.as_ref().map(|field|self.state_field(field)).unwrap_or_else(||context.state.clone());
  let current=self.temp("custom_context_current_state");pre.push(format!("{current} = {state}"));
  pre.push(format!("if {} in {}:",quote(STORE),self.state));
  pre.push(format!("    {current} = {{**{current}, {}: {}}}",quote(STORE),self.state_field(STORE)));
  current
 }
 fn context_sync(&mut self,context:&OwnedContext,pre:&mut Vec<String>){
  if let Some(field)=&context.backing{pre.push(self.update_field(field,&context.state));}
  pre.push(format!("if {} in {}:",quote(STORE),context.state));
  pre.push(format!("    {}",self.update_field(STORE,&format!("{}[{}]",context.state,quote(STORE)))));
 }
 pub(super) fn propagate_owned_exception(&mut self,result:&str,pre:&mut Vec<String>){
  let error=self.temp("original_source_call_exception");
  pre.push(format!("if {result}.get('exception', None) is not None:"));
  pre.push(format!("    {error} = {{'$python-projected-exception-value': {result}['exception']}}"));
  pre.push(format!("    raise {error}"));
 }
 fn invoke_context(&mut self,context:&OwnedContext,operation:&str,args:Vec<String>,pre:&mut Vec<String>)->String{
  let state=self.context_current_state(context,pre);
  let args=std::iter::once(state).chain(args).collect::<Vec<_>>().join(", ");
  let result=self.temp("actual_custom_context_call");
  pre.push(format!("{result} = {operation}({args})"));
  pre.push(format!("{} = {result}['state']",context.state));
  self.context_sync(context,pre);
  self.propagate_owned_exception(&result,pre);
  format!("{result}['result']")
 }
 fn context_expression(&mut self,v:&Value,pre:&mut Vec<String>)->R<Option<String>>{
  let Some((context,member,called))=self.custom_context_receiver(v)else{return Ok(None);};
  let class=self.class_at(&context.owner).ok_or("E_SCOPE: original custom context source class identity")?;
  let method=class.methods.get(&member).cloned();
  if let Some(method)=method{
   if method.property&&called||!method.property&&!called{return Err("E_SCOPE: custom context bound method/property escapes explicit identity".into());}
   let operation=self.operation_name(&context.owner,&member)?;
   let args=if called{self.args(v,pre)?}else{vec![]};
   return Ok(Some(self.invoke_context(&context,&operation,args,pre)));
  }
  if called{return Err("E_SCOPE: custom context method lacks original source declaration".into());}
  if !class.members.contains_key(&member)&&!class.static_values.contains_key(&member){return Err("E_SCOPE: custom context attribute lacks actual original source identity".into());}
  let state=self.context_current_state(&context,pre);Ok(Some(format!("{state}[{}]",quote(&member))))
 }

 fn resource_store(&self)->String{self.state_field(STORE)}
 fn resource_transition(&mut self,operation:&str,mut args:Vec<String>,pre:&mut Vec<String>)->String{
  self.resources.used=true;
  args.insert(0,format!("{}.get({}, None)",self.state,quote(STORE)));
  let result=self.temp("resource_transition");
  pre.push(format!("{result} = {}",primitive(operation,&args)));
  pre.push(self.update_field(STORE,&format!("{result}['store']")));
  format!("{result}['result']")
 }
 pub(super) fn resource_expression(&mut self,v:&Value,pre:&mut Vec<String>)->R<Option<String>>{
  if let Some(value)=self.context_expression(v,pre)?{return Ok(Some(value));}
  if let Some(value)=self.bound_callback_expression(v,pre)?{return Ok(Some(value));}
  let Some(op)=self.resources.operation(&self.method.receiver,v)else{return Ok(None);};
  Ok(Some(self.lower_resource_operation(op,v,pre)?))
 }
 pub(super) fn handle_alias_assignment(&self,target:&Value,value:&Value)->R<bool>{
  if self.custom_context_alias(target)||self.custom_context_alias(value){return Err("E_SCOPE: custom context identity escapes/rebinds its original lexical alias".into());}
  if self.resources.handles(target){
   if self.resources.handles(value)||self.resources.is_open(&self.method.receiver,value){return Ok(self.resources.handles(value));}
   return Err("E_SCOPE: original lexical file handle is rebound to a different source value".into());
  }
  if self.resources.handles(value)||self.resources.is_open(&self.method.receiver,value){return Err("E_SCOPE: file handle escapes original lexical resource identity".into());}
  Ok(false)
 }
 fn enter_custom_context(&mut self,item:&Value,body:&Value,depth:usize,lines:&mut Vec<String>)->R<ActiveExit>{
  let source=&item["context_expr"];
  let (owner,backing)=if let Some(field)=attr(source,&self.method.receiver){
   let reference=self.class.members.get(field).and_then(|m|m.nested.clone()).ok_or("E_SCOPE: original manager member type identity")?;
   // A with expression captures an object, not the later contents of a
   // receiver slot. Refuse a directly rebound slot instead of silently
   // redirecting the outstanding context manager to a different object.
   let mut rebound=false;walk(body,&mut |n|{if attr(n,&self.method.receiver)==Some(field)&&matches!(k(&n["ctx"]),"Store"|"Del"){rebound=true;}});
   if rebound{return Err("E_SCOPE: original context receiver member is rebound while its entered identity is live".into());}
   (reference,Some(field.to_owned()))
  }else if k(source)=="Call"{
   let reference=resolve_class(self.modules,self.class.reference.module,&source["func"]).ok_or("E_SCOPE: exact source-defined context manager constructor")?;
   (reference,None)
  }else{return Err("E_SCOPE: original custom context manager identity is not a source-owned constructor or member".into());};
  let class=self.class_at(&owner).ok_or("E_SCOPE: original custom context manager declaration")?;
  let enter=class.methods.get("__enter__").cloned().ok_or("E_SCOPE: original source context has no admitted __enter__")?;
  let exit=class.methods.get("__exit__").cloned().ok_or("E_SCOPE: original source context has no admitted __exit__")?;
  if !enter.arguments.is_empty()||exit.arguments.len()!=3{return Err("E_SCOPE: original source context lifecycle signature".into());}
  let total_self=context_returns_self(&enter);
  let mut some_self=false;walk(&enter.definition["body"],&mut |n|{if k(n)=="Return"&&name(&n["value"])==Some(enter.receiver.as_str()){some_self=true;}});
  if some_self&&!total_self{return Err("E_SCOPE: conditional self/value context entry needs dynamic object identity sum".into());}
  let default_state=class.static_values.iter().map(|(k,v)|format!("{}: ({v})",quote(k))).collect::<Vec<_>>().join(", ");
  let has_constructor=class.methods.contains_key("__init__");
  let mut pre=vec![];
  let initial=if let Some(field)=&backing{self.state_field(field)}else if has_constructor{self.expression(source,&mut pre)?}else{
   if source["args"].as_array().is_none_or(|a|!a.is_empty())||source["keywords"].as_array().is_none_or(|a|!a.is_empty()){return Err("E_SCOPE: source context default constructor received arguments".into());}
   format!("{{{default_state}}}")
  };
  let context=OwnedContext{owner:owner.clone(),state:self.temp("original_custom_context_identity"),backing};
  pre.push(format!("{} = ({initial})",context.state));
  // Constructor effects occurred before enter. The actual __enter__ is
  // invoked exactly once and only a successful return creates an exit.
  let enter_name=self.operation_name(&owner,"__enter__")?;
  let returned=self.invoke_context(&context,&enter_name,vec![],&mut pre);
  let exit_name=self.operation_name(&owner,"__exit__")?;
  let done=self.temp("original_context_exit_entered");pre.push(format!("{done} = False"));
  if !item["optional_vars"].is_null(){
   let alias=name(&item["optional_vars"]).ok_or("E_SCOPE: original custom context target must retain lexical identity")?.to_owned();
   if total_self{self.resources.contexts.insert(alias,context.clone());}
   else{pre.push(format!("{alias} = ({returned})"));}
  }
  for p in pre{Self::indent(lines,depth,&p);}
  Ok(ActiveExit{done,mechanism:ExitMechanism::Owned{context,operation:exit_name}})
 }
 fn enter_file_context(&mut self,item:&Value,depth:usize,lines:&mut Vec<String>)->R<ActiveExit>{
  let mut pre=vec![];
  let opened=self.resource_expression(&item["context_expr"],&mut pre)?.ok_or("E_SCOPE: original source file context enter expression")?;
  for p in pre{Self::indent(lines,depth,&p);}
  let handle=self.temp("lexical_context_handle");Self::indent(lines,depth,&format!("{handle} = {opened}"));
  let done=self.temp("original_file_exit_entered");Self::indent(lines,depth,&format!("{done} = False"));
  if !item["optional_vars"].is_null(){
   let n=name(&item["optional_vars"]).ok_or("E_SCOPE: original file context target must retain lexical identity")?.to_owned();
   self.resources.handle_locals.insert(n.clone());
   Self::indent(lines,depth,&format!("{n} = {handle}"));
  }
  Ok(ActiveExit{done,mechanism:ExitMechanism::File{handle}})
 }
 fn exit_context(&mut self,exit:&ActiveExit,error:Option<&str>,depth:usize,lines:&mut Vec<String>)->R<Option<String>>{
  // Mark the exit before entering it: if the source exit itself raises,
  // the enclosing context must unwind, but this manager is never re-exited.
  Self::indent(lines,depth,&format!("{} = True",exit.done));
  let mut pre=vec![];
  let result=match &exit.mechanism{
   ExitMechanism::File{handle}=>{self.resource_transition("close",vec![handle.clone()],&mut pre);None},
   ExitMechanism::Owned{context,operation}=>{
    let args=if let Some(error)=error{
     vec![primitive("exception_type",&[error.into()]),error.into(),format!("{{'$python-source-traceback': {error}}}")]
    }else{vec!["None".into(),"None".into(),"None".into()]};
    Some(self.invoke_context(context,operation,args,&mut pre))
   }
  };
  for p in pre{Self::indent(lines,depth,&p);}
  if self.resources.used||matches!(&exit.mechanism,ExitMechanism::Owned{..}){
   Self::indent(lines,depth,&format!("if {} in {}:",quote(STORE),self.state));
   let mut cleanup=vec![];self.resource_transition("seal",vec![],&mut cleanup);
   for p in cleanup{Self::indent(lines,depth+1,&p);}
  }
  Ok(result)
 }
 fn resource_with_items(&mut self,items:&[Value],body:&Value,depth:usize,lines:&mut Vec<String>)->R<()>{
  let Some((item,rest))=items.split_first()else{return self.block(body,depth,lines);};
  let exit=if self.resources.is_open(&self.method.receiver,&item["context_expr"]){self.enter_file_context(item,depth,lines)?}else{self.enter_custom_context(item,body,depth,lines)?};
  let active=self.resources.active.len();self.resources.active.push(exit.clone());
  // Nested source entries are inside the preceding entered manager's
  // protected region, so a failed second entry still unwinds the first.
  Self::indent(lines,depth,"try:");
  Self::indent(lines,depth+1,"try:");
  self.resource_with_items(rest,body,depth+2,lines)?;
  let error=self.temp("actual_context_exception");
  Self::indent(lines,depth+1,&format!("except BaseException as {error}:"));
  Self::indent(lines,depth+2,&format!("if {}:",exit.done));
  Self::indent(lines,depth+3,"raise");
  let suppressed=self.exit_context(&exit,Some(&error),depth+2,lines)?;
  if let Some(result)=suppressed{
   Self::indent(lines,depth+2,&format!("if not ({result}):"));Self::indent(lines,depth+3,"raise");
  }else{Self::indent(lines,depth+2,"raise");}
  Self::indent(lines,depth,"finally:");
  Self::indent(lines,depth+1,&format!("if not {}:",exit.done));
  self.exit_context(&exit,None,depth+2,lines)?;
  self.resources.active.truncate(active);
  Ok(())
 }
 pub(super) fn resource_with(&mut self,v:&Value,depth:usize,lines:&mut Vec<String>)->R<()>{
  let items=v["items"].as_array().filter(|a|!a.is_empty()).ok_or("E_SCOPE: original context manager items")?;
  self.resource_with_items(items,&v["body"],depth,lines)
 }
 pub(super) fn resource_cleanup(&mut self,depth:usize,lines:&mut Vec<String>)->R<()>{
  // Actual with/finally control owns context exit. A return inside
  // a nested source try first executes that try's finally, then its
  // enclosing managers, then the native method boundary is packaged.
  if !self.resources.active.is_empty(){return Ok(());}
  if self.resources.used{
   Self::indent(lines,depth,&format!("if {} in {}:",quote(STORE),self.state));
   let mut pre=vec![];self.resource_transition("seal",vec![],&mut pre);
   for p in pre{Self::indent(lines,depth+1,&p);}
  }
  Ok(())
 }
 pub(super) fn resource_member_path(&self,v:&Value)->bool{
  known_path(&self.resources.bindings,&self.resources.locals,&self.resources.path_locals,&self.resources.path_members,&self.method.receiver,v)
 }
}
/// One exact source-owned value/resource lowering kernel shared by the
/// carried receiver state and the actual cross-class identity heap. Only
/// the state carrier differs; stream calls and lexical binder semantics do
/// not diverge into two separately guessed application frameworks.
pub(super) trait ResourceValueLowering {
 fn resource_source(&self)->&str;
 fn resource_handle(&self,v:&Value)->bool;
 fn resource_file_identity(&self,v:&Value)->Option<String>{text(self.resource_source(),v).map(str::to_owned)}
 fn resource_builtin_binding(&self,v:&Value)->bool;
 fn resource_eager(&mut self,v:&Value,pre:&mut Vec<String>)->R<String>;
 fn resource_effect(&mut self,op:&str,args:Vec<String>,pre:&mut Vec<String>)->String;
 fn resource_args(&mut self,call:&Value,slots:&[(&str,Option<&str>)],pre:&mut Vec<String>)->R<Vec<String>>{
  let arguments=call["args"].as_array().ok_or("E_SCOPE: original resource call positional arguments")?;
  if arguments.len()>slots.len(){return Err("E_TYPE: too many original resource positional operands".into());}
  let mut bound=BTreeMap::new();
  for(a,(formal,_))in arguments.iter().zip(slots){
   if k(a)=="Starred"{return Err("E_SCOPE: resource argument unpacking requires source binding evidence".into());}
   bound.insert(*formal,self.resource_eager(a,pre)?);
  }
  for keyword in call["keywords"].as_array().ok_or("E_SCOPE: original resource call keyword operands")?{
   let name=keyword["arg"].as_str().ok_or("E_SCOPE: resource keyword unpacking requires source binding evidence")?;
   if !slots.iter().any(|(f,_)|*f==name)||bound.contains_key(name){return Err(format!("E_TYPE: duplicate or unsupported original resource keyword {name}"));}
   bound.insert(name,self.resource_eager(&keyword["value"],pre)?);
  }
  slots.iter().map(|(n,d)|bound.remove(n).or_else(||d.map(str::to_owned)).ok_or_else(||format!("E_TYPE: missing original resource operand {n}"))).collect()
 }
 fn resource_positional(&mut self,call:&Value,pre:&mut Vec<String>)->R<Vec<String>>{
  if call["keywords"].as_array().is_none_or(|a|!a.is_empty()){return Err("E_SCOPE: path composition requires exact positional arguments".into());}
  call["args"].as_array().ok_or("E_SCOPE: path operands")?.iter().map(|a|{if k(a)=="Starred"{return Err("E_SCOPE: path argument unpacking".into());}self.resource_eager(a,pre)}).collect()
 }
 fn codec_args(&mut self,call:&Value,op:&str,pre:&mut Vec<String>)->R<Vec<String>>{
  let a=call["args"].as_array().ok_or("E_SCOPE: original JSON codec operands")?;let arity=if op=="dump"{2}else{1};
  if a.len()!=arity||a.iter().any(|r|k(r)=="Starred"){return Err("E_SCOPE: JSON codec currently needs original positional data and file handle".into());}
  let mut args=vec![];
  for (i,v) in a.iter().enumerate(){
   if op=="load"||op=="dump"&&i==1{
    if !self.resource_handle(v){return Err("E_SCOPE: JSON codec stream is not a proven original lexical file handle".into());}
    args.push(text(self.resource_source(),v).ok_or("E_SCOPE: exact source file handle text")?.into());
   }else{args.push(self.resource_eager(v,pre)?);}
  }
  let kwargs=call["keywords"].as_array().ok_or("E_SCOPE: original JSON codec options")?;
  if matches!(op,"load"|"loads"){
   if !kwargs.is_empty(){return Err("E_SCOPE: JSON source decoder hook/option requires an executable callable profile".into());}
  }else{
   let mut options=vec![];let mut keys=BTreeSet::new();
   for kw in kwargs{
    let key=kw["arg"].as_str().filter(|key|matches!(*key,"ensure_ascii"|"indent"|"sort_keys"|"separators"|"allow_nan"|"skipkeys")).ok_or("E_SCOPE: original JSON codec option uses unresolved custom behavior")?;
    if !keys.insert(key){return Err("E_TYPE: duplicate original JSON codec keyword".into());}
    let value=self.resource_eager(&kw["value"],pre)?;options.push(format!("{}: {value}",quote(key)));
   }
   args.push(format!("{{{}}}",options.join(", ")));
  }
  Ok(args)
 }
 fn lower_resource_operation(&mut self,op:Operation,v:&Value,pre:&mut Vec<String>)->R<String>{
  let result=match op{
   Operation::Path(operation)=>{
    let args=match k(v){
     "BinOp"=>vec![self.resource_eager(&v["left"],pre)?,self.resource_eager(&v["right"],pre)?],
     "Attribute"=>vec![self.resource_eager(&v["value"],pre)?],
     "Call"=>{
      let f=&v["func"];let mut args=vec![];
      if k(f)=="Attribute"&&f["attr"]=="joinpath"{args.push(self.resource_eager(&f["value"],pre)?);}
      args.extend(self.resource_positional(v,pre)?);args
     },
     _=>return Err("E_SCOPE: original lexical path expression".into()),
    };
    primitive(&operation,&args)
   },
   Operation::Codec(op)=>{
    let args=self.codec_args(v,&op,pre)?;
    let op=format!("json_{op}");
    if matches!(op.as_str(),"json_loads"|"json_dumps"){primitive(&op,&args)}else{self.resource_effect(&op,args,pre)}
   },
   Operation::BuiltinOpen=>{
    let args=self.resource_args(v,&[("file",None),("mode",Some("'r'")),("buffering",Some("-1")),("encoding",Some("None")),("errors",Some("None")),("newline",Some("None"))],pre)?;
    // Buffering affects host flush timing only; unsupported error handlers
    // are not silently ignored. Text codecs are strict UTF-8.
    pre.push(format!("if {} != -1 and {} != 1:",args[2],args[2]));pre.push("    raise ValueError('unsupported explicit text buffering')".into());
    pre.push(format!("if {} is not None and {} != 'strict':",args[4],args[4]));pre.push("    raise ValueError('unresolved text error handler')".into());
    self.resource_effect("open",vec![args[0].clone(),args[1].clone(),args[3].clone(),args[5].clone()],pre)
   },
   Operation::File(op)=>{
    let receiver=if k(v)=="Attribute"{&v["value"]}else{&v["func"]["value"]};
    let identity=self.resource_file_identity(receiver).ok_or("E_SCOPE: exact lexical file handle")?;
    let mut args=vec![identity];
    if k(v)=="Call"{
     let slots:&[(&str,Option<&str>)]=match op.as_str(){
      "read"|"readline"=>&[("size",Some("-1"))],
      "readlines"=>&[("hint",Some("-1"))],
      "write"=>&[("s",None)],
      "writelines"=>&[("lines",None)],
      "seek"=>&[("cookie",None),("whence",Some("0"))],
      _=>&[],
     };
     args.extend(self.resource_args(v,slots,pre)?);
    }
    self.resource_effect(&op,args,pre)
   },
   Operation::PathMethod(mut op)=>{
    let f=&v["func"];
    let builtin=self.resource_builtin_binding(f);
    let mut args=vec![];
    if !builtin{args.push(self.resource_eager(&f["value"],pre)?);}
    let slots:&[(&str,Option<&str>)]=match(op.as_str(),builtin){
     ("open",false)=>&[("mode",Some("'r'")),("buffering",Some("-1")),("encoding",Some("None")),("errors",Some("None")),("newline",Some("None"))],
     ("read_text",false)=>&[("encoding",Some("None")),("errors",Some("None"))],
     ("write_text",false)=>&[("data",None),("encoding",Some("None")),("errors",Some("None"))],
     ("mkdir",false)=>&[("mode",Some("511")),("parents",Some("False")),("exist_ok",Some("False"))],
     ("unlink",false)=>&[("missing_ok",Some("False"))],
     ("rename"|"replace",false)=>&[("target",None)],
     ("exists"|"is_file"|"is_dir",false)=>&[],
     ("exists"|"is_file"|"is_dir",true)=>&[("path",None)],
     ("unlink",true)=>&[("path",None)],
     ("mkdir",true)=>&[("path",None),("mode",Some("511"))],
     ("makedirs",true)=>&[("name",None),("mode",Some("511")),("exist_ok",Some("False"))],
     ("rename"|"replace",true)=>&[("src",None),("dst",None)],
     _=>return Err("E_SCOPE: original path operation binding".into()),
    };
    args.extend(self.resource_args(v,slots,pre)?);
    match(op.as_str(),builtin){
     ("open",false)=>{
      pre.push(format!("if {} != -1 and {} != 1:",args[2],args[2]));pre.push("    raise ValueError('unsupported explicit text buffering')".into());
      pre.push(format!("if {} is not None and {} != 'strict':",args[4],args[4]));pre.push("    raise ValueError('unresolved text error handler')".into());
      args=vec![args[0].clone(),args[1].clone(),args[3].clone(),args[5].clone()];
     },
     ("read_text"|"write_text",false)=>{
      let errors=args.pop().ok_or("E_SCOPE: original text codec error handler binding")?;
      pre.push(format!("if {errors} is not None and {errors} != 'strict':"));pre.push("    raise ValueError('unresolved text error handler')".into());
     },
     ("mkdir",false)=>{args.remove(1);},
     ("mkdir",true)=>{args.remove(1);args.extend(["False".into(),"False".into()]);},
     ("makedirs",true)=>{op="mkdir".into();args.remove(1);args.insert(1,"True".into());},
     ("unlink",true)=>args.push("False".into()),
     _=>{},
    }
    self.resource_effect(&op,args,pre)
   }
  };
  Ok(result)
 }
}
impl ResourceValueLowering for Lower<'_>{
 fn resource_source(&self)->&str{self.source()}
 fn resource_handle(&self,v:&Value)->bool{self.resources.handles(v)}
 fn resource_builtin_binding(&self,v:&Value)->bool{self.resources.builtin_binding(v)}
 fn resource_eager(&mut self,v:&Value,pre:&mut Vec<String>)->R<String>{self.eager_value(v,pre)}
 fn resource_effect(&mut self,op:&str,args:Vec<String>,pre:&mut Vec<String>)->String{self.resource_transition(op,args,pre)}
}

fn context_returns_self(method:&Method)->bool{
 fn complete(rows:&Value,receiver:&str)->bool{
  let Some(last)=rows.as_array().and_then(|a|a.last())else{return false;};
  if k(last)=="Return"{return name(&last["value"])==Some(receiver);}
  k(last)=="If"&&complete(&last["body"],receiver)&&complete(&last["orelse"],receiver)
 }
 complete(&method.definition["body"],&method.receiver)
}
/// Source-defined path arguments are represented as POSIX lexical UTF-8 names
/// rather than invented opaque JSON records, permitting independent probes.
fn record_roles(node:&Value,parameter:&str)->(BTreeMap<String,Value>,BTreeSet<String>,bool){
 let mut fields=BTreeMap::new();let mut optional=BTreeSet::new();let mut record=false;
 walk(node,&mut |v|{
  if k(v)=="Subscript"&&name(&v["value"])==Some(parameter){
   if let Some(key)=literal(&v["slice"]).and_then(|v|v.as_str().map(str::to_owned)){record=true;fields.insert(key.clone(),json!({"kind":"any"}));optional.insert(key);}
  }
  if k(v)=="Call"&&k(&v["func"])=="Attribute"&&name(&v["func"]["value"])==Some(parameter){
   match v["func"]["attr"].as_str(){
    Some("get"|"setdefault"|"pop")=>if let Some(key)=v["args"].as_array().and_then(|a|a.first()).and_then(literal).and_then(|v|v.as_str().map(str::to_owned)){record=true;fields.insert(key.clone(),json!({"kind":"any"}));optional.insert(key);},
    Some("keys"|"values"|"items")=>record=true,_=>{},
   }
  }
 });
 (fields,optional,record)
}
fn input_shape(m:&Method,r:&Resources,p:&str)->Option<Value>{
 let (fields,optional,record)=record_roles(&m.definition["body"],p);
 let mut sequence=false;let mut item_fields=BTreeMap::new();let mut item_optional=BTreeSet::new();let mut path=false;
 walk(&m.definition["body"],&mut |n|{
  if k(n)=="For"&&name(&n["iter"])==Some(p){
   if let Some(item)=name(&n["target"]){let(f,o,seen)=record_roles(&n["body"],item);if seen{sequence=true;item_fields.extend(f);item_optional.extend(o);}}
  }
  if k(n)=="Subscript"&&name(&n["value"])==Some(p)&&literal(&n["slice"]).is_some_and(|v|v.is_i64()||v.is_u64()){sequence=true;}
  if k(n)=="Call"&&k(&n["func"])=="Attribute"&&name(&n["func"]["value"])==Some(p)&&matches!(n["func"]["attr"].as_str(),Some("append"|"extend"|"insert"|"reverse")){sequence=true;}
  if k(n)=="Call"{
   match r.operation(&m.receiver,n){
    Some(Operation::BuiltinOpen)=>{path|=arguments_node(n,0,"file").and_then(name)==Some(p);},
    Some(Operation::Path(ref op))if op=="path"=>{path|=n["args"].as_array().into_iter().flatten().any(|a|name(a)==Some(p));},
    _=>{},
   }
  }
 });
 if path&&!record&&!sequence{return Some(json!({"kind":"string"}));}
 if record&&!sequence&&!path{return Some(json!({"kind":"record","fields":fields,"optionalFields":optional,"additional":true}));}
 if sequence&&!record&&!path{
  let items=if item_fields.is_empty(){json!({"kind":"any"})}else{json!({"kind":"record","fields":item_fields,"optionalFields":item_optional,"additional":true})};
  return Some(json!({"kind":"array","items":items}));
 }
 None
}
pub(super) fn enrich_shapes(modules:&[Module],class:&mut Class){
 let gathered=class.methods.iter().map(|(n,m)|(n.clone(),Resources::for_method(modules,class,m))).collect::<BTreeMap<_,_>>();
 for(n,m)in &mut class.methods{if let Some(r)=gathered.get(n){for p in &m.arguments{
  if m.shapes.get(p).is_none_or(|v|v["kind"]=="any"){
   if r.path_parameter(p){m.shapes.insert(p.clone(),json!({"kind":"string"}));}
   else if let Some(shape)=input_shape(m,r,p){m.shapes.insert(p.clone(),shape);}
  }
 }}}
 for(n,member)in &mut class.members{
  if gathered.values().any(|r|r.path_members.contains(n)){member.shape=Some(json!({"kind":"string"}));continue;}
  if member.shape.as_ref().is_some_and(|s|s["kind"]!="any"){continue;}
  let mut array=false;let mut record=false;let mut fields=BTreeMap::new();
  for method in class.methods.values(){walk(&method.definition["body"],&mut |node|{
   if k(node)=="Subscript"&&attr(&node["value"],&method.receiver)==Some(n.as_str()){
    if let Some(key)=literal(&node["slice"]){if let Some(key)=key.as_str(){record=true;fields.insert(key.to_owned(),json!({"kind":"any"}));}else if key.is_i64()||key.is_u64(){array=true;}}
   }
   if k(node)=="Call"&&k(&node["func"])=="Attribute"&&attr(&node["func"]["value"],&method.receiver)==Some(n.as_str()){
    match node["func"]["attr"].as_str(){Some("append"|"extend"|"insert"|"reverse")=>array=true,Some("get"|"setdefault"|"update"|"keys"|"items"|"values")=>record=true,_=>{}}
   }
  });}
  if array&&!record{member.shape=Some(json!({"kind":"array","items":{"kind":"any"}}));}
  else if record&&!array{let optional=fields.keys().cloned().collect::<Vec<_>>();member.shape=Some(json!({"kind":"record","fields":fields,"optionalFields":optional,"additional":true}));}
 }
}

#[derive(Clone)]
struct PersistenceSite{
 method:String,path:Value,member:Option<String>,data:Value,mode:Option<Value>,writer:bool,
}
fn path_role(r:&Resources,m:&Method,v:&Value)->Option<Value>{
 if let Some(field)=attr(v,&m.receiver){return Some(json!({"kind":"member","name":field}));}
 if let Some(value)=literal(v).filter(Value::is_string){return Some(json!({"kind":"literal","value":value}));}
 if k(v)=="Call"&&matches!(r.operation(&m.receiver,v),Some(Operation::Path(ref op)) if op=="path"){
  let args=v["args"].as_array().filter(|a|a.len()==1)?;
  return path_role(r,m,&args[0]);
 }
 None
}
fn arguments_node<'a>(call:&'a Value,position:usize,keyword:&str)->Option<&'a Value>{
 call["args"].as_array().and_then(|a|a.get(position)).or_else(||call["keywords"].as_array()?.iter().find(|k|k["arg"]==keyword).map(|k|&k["value"]))
}
fn open_site(r:&Resources,m:&Method,call:&Value)->Option<(Value,Option<Value>)>{
 match r.operation(&m.receiver,call)?{
  Operation::BuiltinOpen=>Some((path_role(r,m,arguments_node(call,0,"file")?)?,arguments_node(call,1,"mode").cloned())),
  Operation::PathMethod(op)if op=="open"=>Some((path_role(r,m,&call["func"]["value"])?,arguments_node(call,0,"mode").cloned())),
  _=>None,
 }
}
fn codec_load_path(r:&Resources,m:&Method,call:&Value,handles:&BTreeMap<String,(Value,Option<Value>)>)->Option<Value>{
 match r.operation(&m.receiver,call)?{
  Operation::Codec(op) if op=="load"=>{let identifier=name(arguments_node(call,0,"fp")?)?;handles.get(identifier).map(|row|row.0.clone())},
  Operation::Codec(op) if op=="loads"=>{
   let contents=arguments_node(call,0,"s")?;if !matches!(r.operation(&m.receiver,contents),Some(Operation::PathMethod(ref op)) if op=="read_text"){return None;}
   path_role(r,m,&contents["func"]["value"])
  },
  _=>None
 }
}
fn persistence_sites(modules:&[Module],class:&Class)->Vec<PersistenceSite>{
 let mut out=vec![];
 for m in class.methods.values(){
  let r=Resources::for_method(modules,class,m);if !r.valid{continue;}
  let mut handles=BTreeMap::<String,(Value,Option<Value>)>::new();let mut ambiguous=BTreeSet::<String>::new();
  walk(&m.definition["body"],&mut |n|{
   let pair=if k(n)=="withitem"&&!n["optional_vars"].is_null(){Some((&n["optional_vars"],&n["context_expr"]))}else{assignment(n)};
   if let Some((target,call))=pair{if let(Some(id),Some(path))=(name(target),open_site(&r,m,call)){
    if handles.get(id).is_some_and(|prior|prior!=&path){ambiguous.insert(id.into());}else{handles.insert(id.into(),path);}
   }}
  });
  for id in ambiguous{handles.remove(&id);}
  let mut loads=BTreeMap::<String,Value>::new();let mut conflicted=BTreeSet::new();
  walk(&m.definition["body"],&mut |n|{if let Some((target,call))=assignment(n){
   if let(Some(id),Some(path))=(name(target),codec_load_path(&r,m,call,&handles)){
    if loads.get(id).is_some_and(|prior|prior!=&path){conflicted.insert(id.to_owned());}else{loads.insert(id.to_owned(),path);}
   }
  }});
  for id in conflicted{loads.remove(&id);}
  walk(&m.definition["body"],&mut |n|{
   if let Some((target,call))=assignment(n){
    if let Some(member)=attr(target,&m.receiver){
     let path=codec_load_path(&r,m,call,&handles).or_else(||name(call).and_then(|id|loads.get(id).cloned()));
     if let Some(path)=path{out.push(PersistenceSite{method:m.symbol.clone(),path,member:Some(member.into()),data:call.clone(),mode:None,writer:false});}
    }
   }
   if k(n)!="Call"{return;}
   match r.operation(&m.receiver,n){
    Some(Operation::Codec(op))if op=="dump"=>{
     let Some(data)=arguments_node(n,0,"obj")else{return;};let Some(id)=arguments_node(n,1,"fp").and_then(name)else{return;};
     let Some((path,mode))=handles.get(id)else{return;};
     out.push(PersistenceSite{method:m.symbol.clone(),path:path.clone(),member:attr(data,&m.receiver).map(str::to_owned),data:data.clone(),mode:mode.clone(),writer:true});
    },
    Some(Operation::PathMethod(op))if op=="write_text"=>{
     let Some(value)=arguments_node(n,0,"data")else{return;};
     if !matches!(r.operation(&m.receiver,value),Some(Operation::Codec(ref op))if op=="dumps"){return;}
     let Some(data)=arguments_node(value,0,"obj")else{return;};let Some(path)=path_role(&r,m,&n["func"]["value"])else{return;};
     out.push(PersistenceSite{method:m.symbol.clone(),path,member:attr(data,&m.receiver).map(str::to_owned),data:data.clone(),mode:None,writer:true});
    },
    _=>{},
   }
  });
 }
 out
}
fn persistence_text(objective:&str,class:&Class,method:&Method,read:&Method)->Option<Value>{
 let mut evidence=vec![];
 for(kind,text)in [("original-owner-objective",Some(objective.to_owned())),("original-class-docstring",doc(&class.definition)),("original-writer-docstring",method.docstring.clone()),("original-reader-docstring",read.docstring.clone())]{
  let Some(text)=text else{continue;};let tokens=words(&text);
  if tokens.iter().any(|w|matches!(w.as_str(),"persist"|"persistent"|"persistence"|"save"|"saved"|"restore"|"restored"|"reopen"|"reopened"|"reload"|"serialize"|"serialization"|"roundtrip"|"durable"|"storage"|"stored")){
   evidence.push(json!({"kind":kind,"text":text}));
  }
 }
 (!evidence.is_empty()).then(||json!(evidence))
}
/// Pair two independently reached inverse operations at the same exact
/// original member-backed path. A data-transfer requirement is not inferred
/// from the writer's observed output. It comes from the owner's/source
/// documentation plus the reader's actual receiver-assignment identity.
pub(super) fn persistence_contracts(modules:&[Module],class:&Class,m:&Method,objective:&str)->R<Vec<Value>>{
 let module=&modules[class.reference.module];let sites=persistence_sites(modules,class);let mut out=vec![];let mut seen=BTreeSet::new();
 for writer in sites.iter().filter(|s|s.writer&&s.method==m.symbol){
  let reads=sites.iter().filter(|s|!s.writer&&s.path==writer.path&&s.method!=m.symbol).collect::<Vec<_>>();
  let targets=reads.iter().filter_map(|s|s.member.as_ref()).cloned().collect::<BTreeSet<_>>();
  if targets.len()!=1{continue;}let target=targets.iter().next().unwrap();
  // Do not assume complete-store equivalence when the writer transforms
  // a value or modifies the target payload after writing. Only the exact
  // simple member-carrier / inverse reader identity is covered.
  let Some(written)=&writer.member else{continue;};
  let Some(role)=class.members.get(target)else{continue;};
  if role.writes.contains(&m.symbol){continue;}
  let Some(reader)=reads.first().and_then(|r|class.methods.get(&r.method))else{continue;};let Some(evidence)=persistence_text(objective,class,m,reader)else{continue;};
  let id=digest("control.original.source.resource.persistence.contract",&json!({"class":class.reference.name,"writer":m.symbol,"reader":reader.symbol,"path":writer.path,"target":target,"sourcePurpose":evidence}))?;
  if !seen.insert(id.clone()){continue;}
  out.push(json!({"id":id,"member":STORE,"operation":"source-json-persistence","constructive":false,"actualResourcePathRole":writer.path,"actualExpectedSourceMember":target,"actualWriterCurrentMember":written,"actualWriterDataSpan":span(&module.source,&writer.data),"actualWriterModeSpan":writer.mode.as_ref().and_then(|v|span(&module.source,v)),"actualWriterMode":writer.mode.as_ref().and_then(literal),"actualReaderMethod":reader.symbol,"actualReaderSourceSpan":span(&module.source,&reads[0].data),"actualSourcePersistencePurpose":evidence,"actualOriginalOwnerOrDocExpectationIndependentOfObservedExecution":true,"actualOriginalSourcePath":module.path}));
 }
 Ok(out)
}
pub(super) fn persistence_assessment(rule:&Value,before:&Value,after:&Value)->Option<Value>{
 let path=&rule["actualResourcePathRole"];
 let raw=match path["kind"].as_str()?{"member"=>before.get(path["name"].as_str()?)?.as_str()?,"literal"=>path["value"].as_str()?,_=>return None};
 if raw.is_empty()||raw.contains('\0'){return None;}
 // Reconstruct the namespace key independently from the source path
 // relation, then decode the actually stored file. The expected payload
 // is the complementary original reader's intended member, NOT output.
 let mut components=vec![];
 for part in raw.split('/'){match part{""|"."=>{},".."=>{components.pop();},_=>components.push(part)}}
 let path=format!("/{}",components.join("/"));
 let expected=before.get(rule["actualExpectedSourceMember"].as_str()?)?;
 let encoded=after[STORE]["files"].get(&path).and_then(Value::as_str);
 let decoded=encoded.and_then(|s|serde_json::from_str::<Value>(s).ok());
 Some(json!({"contractId":rule["id"],"active":true,"member":STORE,"actualIndependentStateRelation":rule,"actualResourcePath":path,"actualStatePostValue":after[STORE],"actualStoredResourceJsonValue":decoded,"actualExpectedResourceJsonValue":expected,"actualStoredResourceCodecValid":decoded.is_some(),"matched":decoded.as_ref()==Some(expected)}))
}
pub(super) fn unrelated_namespace_preserved(old:&Value,new:&Value,allowed:&BTreeSet<String>)->bool{
 if old==new{return true;}
 let Some(mut old)=old.as_object().cloned()else{return false;};let Some(mut new)=new.as_object().cloned()else{return false;};
 let Some(mut old_files)=old.remove("files").and_then(|v|v.as_object().cloned())else{return false;};
 let Some(mut new_files)=new.remove("files").and_then(|v|v.as_object().cloned())else{return false;};
 for p in allowed{old_files.remove(p);new_files.remove(p);}
 old==new&&old_files==new_files
}
pub(super) fn persistence_candidates(class:&Class,module:&Module,linked:&BTreeMap<String,LinkedMethod>,study:&Study)->Vec<SourceEdit>{
 let mut out=vec![];
 for (method,entry)in linked{
  let Some(m)=class.methods.get(method)else{continue;};
  for rule in entry.state_contracts.iter().filter(|r|r["operation"]=="source-json-persistence"){
   let contradicted=study.transitions.iter().filter(|r|r["actualOriginalMethod"]==*method&&r["actualOriginalNativeSourceStateOperationSucceeded"]==true&&r["actualOriginalStateTransitionContractAssessments"].as_array().into_iter().flatten().any(|s|s["contractId"]==rule["id"]&&s["matched"]==false)).count();
   if contradicted==0{continue;}
   let reason=|kind:&str|json!({"kind":kind,"actualOriginalClass":class.reference.name,"actualOriginalMethod":method,"actualIndependentStateRelation":rule,"actualStateRelationContradictionsObserved":contradicted,"actualOriginalResourceCodecMismatchObserved":true,"actualNativeSourceExecutionStillRequired":true});
   if rule["actualWriterCurrentMember"]!=rule["actualExpectedSourceMember"]{
    if let(Some(a),Some(z),Some(target))=(rule["actualWriterDataSpan"][0].as_u64(),rule["actualWriterDataSpan"][1].as_u64(),rule["actualExpectedSourceMember"].as_str()){
     let(a,z)=(a as usize,z as usize);if let Some(before)=module.source.get(a..z){out.push(SourceEdit{path:module.path.clone(),start:a,end:z,before:before.into(),after:format!("{}.{}",m.receiver,target),reason:reason("original-source-persistence-data-role-reconnection")});}
    }
   }
   if let Some(mode)=rule["actualWriterMode"].as_str().filter(|mode|mode.contains('a')){
    if let(Some(a),Some(z))=(rule["actualWriterModeSpan"][0].as_u64(),rule["actualWriterModeSpan"][1].as_u64()){
     let(a,z)=(a as usize,z as usize);if let Some(before)=module.source.get(a..z){out.push(SourceEdit{path:module.path.clone(),start:a,end:z,before:before.into(),after:quote(&mode.replace('a',"w")),reason:reason("original-source-whole-record-persistence-mode-reconnection")});}
    }
   }
  }
 }
 out
}
pub(super) fn has_file_protocol(modules:&[Module],class:&Class)->bool{
 for m in class.methods.values(){
  let profile=Resources::for_method(modules,class,m);let mut found=false;
  walk(&m.definition["body"],&mut |n|{
   if k(n)=="With"{
    for item in n["items"].as_array().into_iter().flatten(){
     let e=&item["context_expr"];
     let owner=if k(e)=="Call"{resolve_class(modules,class.reference.module,&e["func"])}else{attr(e,&m.receiver).and_then(|f|class.members.get(f)).and_then(|v|v.nested.clone())};
     if owner.is_some(){found=true;}
    }
   }
   match profile.operation(&m.receiver,n){
    Some(Operation::BuiltinOpen|Operation::File(_))=>found=true,
    Some(Operation::PathMethod(op)) if matches!(op.as_str(),"open"|"read_text"|"write_text"|"exists"|"is_file"|"is_dir"|"mkdir"|"makedirs"|"unlink"|"rename"|"replace")=>found=true,
    Some(Operation::Codec(op))if matches!(op.as_str(),"load"|"dump")=>found=true,
    _=>{},
   }
  });
  if found{return true;}
 }
 false
}
