//! Source-derived shared receiver identity protocol. Every original class
//! instance has a distinct durable handle into a native explicit object heap;
//! aliases and class-typed members carry that handle rather than copying the
//! instance record. Original constructors and methods return the same heap
//! across calls. No ambient Python execution, host mutation or authorization
//! expansion is performed. Thread-level concurrent atomicity and arbitrary
//! dynamic Python object protocols are not implied by interleaved trajectories.
use super::*;
#[path="repository_shared_resources.rs"]mod repository_shared_resources;
#[path="repository_shared_collections.rs"]mod repository_shared_collections;
#[path="repository_shared_callables.rs"]mod repository_shared_callables;
#[path="repository_shared_dispatch.rs"]mod repository_shared_dispatch;
#[path="repository_shared_async.rs"]mod repository_shared_async;
#[path="repository_shared_sync.rs"]mod repository_shared_sync;
use repository_shared_resources as shared_resources;
use super::repository_owned_resources::Resources;
use super::repository_source_inheritance as inheritance;

type Key=(usize,String);
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]
enum Role{Scalar,Null,Instance(Key),OptionalInstance(Key),ArrayOfInstances(Key),DictionaryOfInstances(Key),Awaitable(Box<Role>),AsyncIterator(Box<Role>),SyncIterator(Box<Role>),Unknown,Conflict}
impl Role{
 fn instance(&self)->Option<&Key>{match self{Self::Instance(k)|Self::OptionalInstance(k)=>Some(k),_=>None}}
 fn protocol_value(&self)->bool{matches!(self,Self::Awaitable(_)|Self::AsyncIterator(_)|Self::SyncIterator(_))}
 fn contains_identity(&self)->bool{matches!(self,Self::Instance(_)|Self::OptionalInstance(_)|Self::ArrayOfInstances(_)|Self::DictionaryOfInstances(_))}
 fn evidence(&self,modules:&[Module])->Value{match self{Self::Instance(k)=>json!({"kind":"owned-instance-reference","sourceModule":modules[k.0].module_name,"sourceClass":k.1}),Self::OptionalInstance(k)=>json!({"kind":"optional-owned-instance-reference","sourceModule":modules[k.0].module_name,"sourceClass":k.1}),Self::ArrayOfInstances(k)=>json!({"kind":"array-of-owned-instance-references","sourceModule":modules[k.0].module_name,"sourceClass":k.1}),Self::DictionaryOfInstances(k)=>json!({"kind":"dictionary-of-owned-instance-references","sourceModule":modules[k.0].module_name,"sourceClass":k.1}),Self::Awaitable(value)=>json!({"kind":"source-owned-awaitable","sourceAwaitedRole":value.evidence(modules)}),Self::AsyncIterator(value)=>json!({"kind":"source-owned-async-iterator","sourceYieldedRole":value.evidence(modules)}),Self::SyncIterator(value)=>json!({"kind":"source-owned-sync-iterator","sourceYieldedRole":value.evidence(modules)}),Self::Scalar=>json!({"kind":"non-instance-value"}),Self::Null=>json!({"kind":"null-value"}),Self::Unknown=>json!({"kind":"unresolved"}),Self::Conflict=>json!({"kind":"conflicting-source-identity-roles"})}}
 fn join(&self,other:&Self)->Self{if self==other{return self.clone();}match(self,other){(Self::Unknown,r)|(r,Self::Unknown)=>r.clone(),(Self::Instance(k),Self::Null)|(Self::Null,Self::Instance(k))|(Self::OptionalInstance(k),Self::Null)|(Self::Null,Self::OptionalInstance(k))=>Self::OptionalInstance(k.clone()),(Self::OptionalInstance(a),Self::Instance(z))|(Self::Instance(z),Self::OptionalInstance(a))if a==z=>Self::OptionalInstance(a.clone()),(Self::Scalar,Self::Null)|(Self::Null,Self::Scalar)=>Self::Scalar,(Self::Awaitable(a),Self::Awaitable(z))=>Self::Awaitable(Box::new(a.join(z))),(Self::AsyncIterator(a),Self::AsyncIterator(z))=>Self::AsyncIterator(Box::new(a.join(z))),(Self::SyncIterator(a),Self::SyncIterator(z))=>Self::SyncIterator(Box::new(a.join(z))),_=>Self::Conflict}}
 fn join_in(&self,other:&Self,h:&inheritance::Hierarchy)->Self{
  if let (Self::Awaitable(a),Self::Awaitable(z))=(self,other){return Self::Awaitable(Box::new(a.join_in(z,h)));}if let (Self::AsyncIterator(a),Self::AsyncIterator(z))=(self,other){return Self::AsyncIterator(Box::new(a.join_in(z,h)));}if let (Self::SyncIterator(a),Self::SyncIterator(z))=(self,other){return Self::SyncIterator(Box::new(a.join_in(z,h)));}let ordinary=self.join(other);if ordinary!=Self::Conflict{return ordinary;}
  match(self,other){
   (Self::Instance(a),Self::Instance(z))=>inheritance::common_source_class(h,a,z).map(Self::Instance).unwrap_or(Self::Conflict),
   (Self::Instance(a)|Self::OptionalInstance(a),Self::Instance(z)|Self::OptionalInstance(z))=>inheritance::common_source_class(h,a,z).map(Self::OptionalInstance).unwrap_or(Self::Conflict),
   (Self::ArrayOfInstances(a),Self::ArrayOfInstances(z))=>inheritance::common_source_class(h,a,z).map(Self::ArrayOfInstances).unwrap_or(Self::Conflict),
   (Self::DictionaryOfInstances(a),Self::DictionaryOfInstances(z))=>inheritance::common_source_class(h,a,z).map(Self::DictionaryOfInstances).unwrap_or(Self::Conflict),_=>Self::Conflict
  }
 }
 fn awaited(&self)->Self{match self{Self::Awaitable(value)=>*value.clone(),_=>Self::Unknown}}
 fn element(&self)->Self{match self{Self::ArrayOfInstances(k)|Self::DictionaryOfInstances(k)=>Self::Instance(k.clone()),Self::AsyncIterator(role)|Self::SyncIterator(role)=>*role.clone(),Self::Scalar=>Self::Scalar,_=>Self::Unknown}}
}
fn key(reference:&ClassRef)->Key{(reference.module,reference.name.clone())}
fn class_role(modules:&[Module],module:usize,v:&Value)->Role{
 if k(v)=="Constant"&&v["value"].is_null(){return Role::Null;}
 if k(v)=="BinOp"&&k(&v["op"])=="BitOr"{let a=class_role(modules,module,&v["left"]);let z=class_role(modules,module,&v["right"]);return a.join(&z);}
 if let Some(reference)=resolve_class(modules,module,v){return Role::Instance(key(&reference));}
 if k(v)=="Subscript"{
  let base=v["value"]["id"].as_str().or_else(||v["value"]["attr"].as_str()).unwrap_or("");
  if base=="Optional"{if let Role::Instance(class)=class_role(modules,module,&v["slice"]){return Role::OptionalInstance(class);}}
  if base=="Union"{if let Some(values)=v["slice"]["elts"].as_array(){return values.iter().fold(Role::Unknown,|a,v|a.join(&class_role(modules,module,v)));}}
  if matches!(base,"list"|"List"|"Sequence"|"MutableSequence"){
   if let Role::Instance(r)=class_role(modules,module,&v["slice"]){return Role::ArrayOfInstances(r);}
  }else if matches!(base,"dict"|"Dict"|"Mapping"|"MutableMapping"){
   if let Some(values)=v["slice"]["elts"].as_array().filter(|a|a.len()==2){if let Role::Instance(r)=class_role(modules,module,&values[1]){return Role::DictionaryOfInstances(r);}}
  }
 }
 if source_projection::python_annotation(v,0).is_some_and(|s|matches!(s["kind"].as_str(),Some("integer"|"unsignedInteger"|"number"|"boolean"|"string"|"null"))){Role::Scalar}else{Role::Unknown}
}
#[derive(Clone,Default)]
struct Roles{
 fields:BTreeMap<(Key,String),Role>,args:BTreeMap<(Key,String,String),Role>,returns:BTreeMap<(Key,String),Role>,root_args:BTreeMap<(usize,String,String),Role>,root_returns:BTreeMap<(usize,String),Role>,root_functions:BTreeSet<(usize,String)>,evidence:Vec<Value>,path_fields:BTreeSet<(Key,String)>,hierarchy:inheritance::Hierarchy,
}
impl Roles{
 fn field(&self,class:&Key,field:&str)->Role{self.hierarchy.get(class).into_iter().flatten().find_map(|owner|self.fields.get(&(owner.clone(),field.into())).cloned()).or_else(||self.fields.get(&(class.clone(),field.into())).cloned()).unwrap_or(Role::Unknown)}
 fn arg(&self,class:&Key,m:&str,arg:&str)->Role{self.args.get(&(class.clone(),m.into(),arg.into())).cloned().unwrap_or(Role::Unknown)}
 fn result(&self,class:&Key,m:&str)->Role{self.hierarchy.get(class).into_iter().flatten().find_map(|owner|self.returns.get(&(owner.clone(),m.into())).cloned()).or_else(||self.returns.get(&(class.clone(),m.into())).cloned()).unwrap_or(Role::Unknown)}
 fn join(&self,a:&Role,z:&Role)->Role{a.join_in(z,&self.hierarchy)}
 fn is_subclass(&self,actual:&Key,expected:&Key)->bool{inheritance::is_subclass(&self.hierarchy,actual,expected)}
 fn root_arg(&self,module:usize,name:&str,arg:&str)->Role{self.root_args.get(&(module,name.into(),arg.into())).cloned().unwrap_or(Role::Unknown)}
 fn root_result(&self,module:usize,name:&str)->Role{self.root_returns.get(&(module,name.into())).cloned().unwrap_or(Role::Unknown)}
}
fn refine<K:Ord+Clone>(map:&mut BTreeMap<K,Role>,id:K,role:Role,h:&inheritance::Hierarchy)->bool{
 if role==Role::Unknown{return false;}let prior=map.get(&id).cloned().unwrap_or(Role::Unknown);let joined=prior.join_in(&role,h);if joined==prior{return false;}map.insert(id,joined);true
}
fn parameter_nodes(def:&Value)->Vec<&Value>{let a=&def["args"];["posonlyargs","args","kwonlyargs"].into_iter().flat_map(|key|a[key].as_array().into_iter().flatten()).collect()}
fn method_symbol(modules:&[Module],class:&Key,m:&str)->String{let identity=sha(&format!("{}::{}::{m}",modules[class.0].module_name,class.1));fresh(&modules[class.0].source,&format!("identity_{}_{}_{}",class.1,m,&identity[..12]))}
fn initializer_symbol(modules:&[Module],class:&Key)->String{let identity=sha(&format!("{}::{}::__init__::body",modules[class.0].module_name,class.1));fresh(&modules[class.0].source,&format!("identity_initializer_{}_{}",class.1,&identity[..12]))}
fn root_symbol(module:&Module,name:&str)->String{fresh(&module.source,&format!("identity_root_{name}"))}
fn root_declaration<'a>(modules:&'a[Module],module:usize,symbol:&str)->Option<&'a Value>{let rows=modules.get(module)?.body.iter().filter(|r|matches!(k(r),"FunctionDef"|"AsyncFunctionDef")&&r["name"]==symbol).collect::<Vec<_>>();match rows.as_slice(){[row]=>Some(*row),_=>None}}
fn resolve_root(modules:&[Module],current:usize,expression:&Value)->Option<(usize,String)>{
 let parts=dotted(expression)?;let first=parts.first()?;let mut candidates=BTreeSet::new();
 if parts.len()==1&&root_declaration(modules,current,first).is_some(){candidates.insert((current,first.clone()));}
 for row in &modules[current].body{match k(row){
  "ImportFrom"=>{let unresolved=row["module"].as_str().unwrap_or("");let level=row["level"].as_u64().unwrap_or(0);let Ok(import)=repository::resolve_module(&modules[current].module_name,&modules[current].path,unresolved,level)else{continue;};
   for a in row["names"].as_array().into_iter().flatten(){let Some(symbol)=a["name"].as_str()else{continue;};if a["asname"].as_str().unwrap_or(symbol)!=first.as_str(){continue;}
    if parts.len()==1{if let Some(module)=module_for(modules,&import){if root_declaration(modules,module,symbol).is_some(){candidates.insert((module,symbol.into()));}}}
    else if parts.len()==2{let child=format!("{import}.{symbol}");if let Some(module)=module_for(modules,&child){if root_declaration(modules,module,&parts[1]).is_some(){candidates.insert((module,parts[1].clone()));}}}
   }
  },
  "Import"=>for a in row["names"].as_array().into_iter().flatten(){let Some(import)=a["name"].as_str()else{continue;};let prefix=if let Some(alias)=a["asname"].as_str(){vec![alias]}else{import.split('.').collect::<Vec<_>>()};if parts.len()!=prefix.len()+1||!parts.iter().zip(prefix).all(|(x,z)|x.as_str()==z){continue;}let Some(module)=module_for(modules,import)else{continue;};let symbol=parts.last()?;if root_declaration(modules,module,symbol).is_some(){candidates.insert((module,symbol.clone()));}},
  _=>{}
 }}if candidates.len()==1{candidates.pop_first()}else{None}
}
fn source_global_callable(env:&BTreeMap<String,Role>,func:&Value)->bool{dotted(func).and_then(|p|p.first().cloned()).is_some_and(|root|!env.contains_key(&root))}
fn local_role_slots(definition:&Value,env:&mut BTreeMap<String,Role>){walk(&definition["body"],&mut |n|{if k(&n["ctx"])=="Store"{if let Some(local)=name(n){env.entry(local.to_owned()).or_insert(Role::Unknown);}}});}
fn resolve_ctor(modules:&[Module],classes:&BTreeMap<Key,Class>,module:usize,func:&Value)->Option<Key>{let r=key(&resolve_class(modules,module,func)?);classes.contains_key(&r).then_some(r)}
fn plain_literal(v:&Value)->bool{matches!(k(v),"Constant"|"UnaryOp")&&literal(v).is_some()}
fn aggregate_role(values:&[Value],kind:&str,env:&BTreeMap<String,Role>,module:usize,modules:&[Module],classes:&BTreeMap<Key,Class>,roles:&Roles)->Role{
 let mut ty=Role::Unknown;for value in values{ty=roles.join(&ty,&expr_role(value,env,module,modules,classes,roles));}
 match ty{Role::Instance(class)=>if kind=="array"{Role::ArrayOfInstances(class)}else{Role::DictionaryOfInstances(class)},Role::Scalar=>Role::Scalar,_=>Role::Unknown}
}
fn original_iterator_element(role:&Role,asynchronous:bool,roles:&Roles,classes:&BTreeMap<Key,Class>)->Role{
 let Some(class)=role.instance()else{return role.element();};let entry=if asynchronous{"__aiter__"}else{"__iter__"};let next=if asynchronous{"__anext__"}else{"__next__"};
 let result=roles.result(class,entry);let iterator=inheritance::method(&roles.hierarchy,classes,class,entry).map(|(_,m)|repository_shared_async::call_role(&m.definition,result.clone())).unwrap_or(result);
 if let Some(actual)=iterator.instance(){roles.result(actual,next)}else{iterator.element()}
}
fn expr_role(v:&Value,env:&BTreeMap<String,Role>,module:usize,modules:&[Module],classes:&BTreeMap<Key,Class>,roles:&Roles)->Role{
 match k(v){
  "Name"=>v["id"].as_str().and_then(|n|env.get(n)).cloned().unwrap_or(Role::Unknown),
  "Constant" if v["value"].is_null()=>Role::Null,
  "Attribute"=>{
   let parent=expr_role(&v["value"],env,module,modules,classes,roles);let Some(class)=parent.instance()else{return Role::Unknown;};let field=v["attr"].as_str().unwrap_or("");
   if inheritance::method(&roles.hierarchy,classes,class,field).is_some_and(|(_,m)|m.property){roles.result(class,field)}else{roles.field(class,field)}
  },
  "Await"=>expr_role(&v["value"],env,module,modules,classes,roles).awaited(),
  "Call"=>{
   if source_global_callable(env,&v["func"]){if let Some(class)=resolve_ctor(modules,classes,module,&v["func"]){return Role::Instance(class);}if let Some((source,name))=resolve_root(modules,module,&v["func"]){let result=roles.root_result(source,&name);return root_declaration(modules,source,&name).map(|d|repository_shared_async::call_role(d,result.clone())).unwrap_or(result);}}
   if k(&v["func"])=="Attribute"{let receiver=expr_role(&v["func"]["value"],env,module,modules,classes,roles);if let Some(class)=receiver.instance(){let method=v["func"]["attr"].as_str().unwrap_or("");let result=roles.result(class,method);return inheritance::method(&roles.hierarchy,classes,class,method).map(|(_,d)|repository_shared_async::call_role(&d.definition,result.clone())).unwrap_or(result);}
    if matches!(v["func"]["attr"].as_str(),Some("get"|"setdefault")){let element=receiver.element();if let Some(class)=element.instance(){return Role::OptionalInstance(class.clone());}return element;}
    if v["func"]["attr"]=="pop"{let element=receiver.element();if matches!(receiver,Role::DictionaryOfInstances(_))&&v["args"].as_array().is_some_and(|a|a.len()>1){if let Some(class)=element.instance(){return Role::OptionalInstance(class.clone());}}return element;}
   }
   Role::Unknown
  },
  "Subscript"=>expr_role(&v["value"],env,module,modules,classes,roles).element(),
  "ListComp"|"DictComp"|"GeneratorExp"=>{let mut nested=env.clone();for g in v["generators"].as_array().into_iter().flatten(){let sequence=expr_role(&g["iter"],&nested,module,modules,classes,roles);let element=original_iterator_element(&sequence,g["is_async"]==true||g["is_async"].as_i64().is_some_and(|n|n!=0),roles,classes);if let Some(target)=name(&g["target"]){nested.insert(target.into(),element);}}
   let value=expr_role(if k(v)=="DictComp"{&v["value"]}else{&v["elt"]},&nested,module,modules,classes,roles);
   if k(v)=="GeneratorExp"{if repository_shared_async::asynchronous_comprehension(v){Role::AsyncIterator(Box::new(value))}else{Role::SyncIterator(Box::new(value))}}else if let Role::Instance(class)=value{if k(v)=="DictComp"{Role::DictionaryOfInstances(class)}else{Role::ArrayOfInstances(class)}}else{Role::Unknown}
  },
  "List"|"Tuple"=>aggregate_role(v["elts"].as_array().map(Vec::as_slice).unwrap_or(&[]),"array",env,module,modules,classes,roles),
  "Dict"=>aggregate_role(v["values"].as_array().map(Vec::as_slice).unwrap_or(&[]),"record",env,module,modules,classes,roles),
  "IfExp"=>roles.join(&expr_role(&v["body"],env,module,modules,classes,roles),&expr_role(&v["orelse"],env,module,modules,classes,roles)),
  "BoolOp"=>v["values"].as_array().into_iter().flatten().fold(Role::Unknown,|a,x|roles.join(&a,&expr_role(x,env,module,modules,classes,roles))),
  _=>if plain_literal(v)||matches!(k(v),"Compare"|"BinOp"|"UnaryOp"|"JoinedStr"){Role::Scalar}else{Role::Unknown}
 }
}
fn call_target(v:&Value,env:&BTreeMap<String,Role>,module:usize,modules:&[Module],classes:&BTreeMap<Key,Class>,roles:&Roles)->Option<(Key,String)> {
 if k(v)!="Call"{return None;}
 if source_global_callable(env,&v["func"]){if let Some(class)=resolve_ctor(modules,classes,module,&v["func"]){return Some((class,"__init__".into()));}}
 if k(&v["func"])!="Attribute"{return None;}let class=expr_role(&v["func"]["value"],env,module,modules,classes,roles).instance()?.clone();let method=v["func"]["attr"].as_str()?.to_owned();inheritance::method(&roles.hierarchy,classes,&class,&method).filter(|(_,m)|!m.property)?;Some((class,method))
}
fn seed_roles(modules:&[Module],classes:&BTreeMap<Key,Class>)->Roles{
 let mut roles=Roles{hierarchy:inheritance::hierarchy(modules,classes),..Roles::default()};for(class,c)in classes{
  for(field,m)in &c.members{if let Some(r)=&m.nested{roles.fields.insert((class.clone(),field.clone()),Role::Instance(key(r)));}}
  for(method,m)in &c.methods{
   for a in parameter_nodes(&m.definition){if let Some(arg)=a["arg"].as_str(){if arg==m.receiver{continue;}let role=class_role(modules,class.0,&a["annotation"]);refine(&mut roles.args,(class.clone(),method.clone(),arg.into()),role,&roles.hierarchy);}}
   let result=class_role(modules,class.0,&m.definition["returns"]);refine(&mut roles.returns,(class.clone(),method.clone()),result,&roles.hierarchy);
   walk(&m.definition["body"],&mut |node|{if k(node)=="AnnAssign"{if let Some(field)=attr(&node["target"],&m.receiver){let role=class_role(modules,class.0,&node["annotation"]);refine(&mut roles.fields,(class.clone(),field.into()),role,&roles.hierarchy);}}});
  }
 }
 for(i,module)in modules.iter().enumerate(){for n in module.body.iter().filter(|n|matches!(k(n),"FunctionDef"|"AsyncFunctionDef")){let Some(symbol)=n["name"].as_str()else{continue;};for parameter in parameter_nodes(n){if let Some(arg)=parameter["arg"].as_str(){let role=class_role(modules,i,&parameter["annotation"]);refine(&mut roles.root_args,(i,symbol.into(),arg.into()),role,&roles.hierarchy);}}let role=class_role(modules,i,&n["returns"]);refine(&mut roles.root_returns,(i,symbol.into()),role,&roles.hierarchy);}}
 roles
}
struct Inference<'a>{modules:&'a[Module],classes:&'a BTreeMap<Key,Class>,roles:&'a mut Roles,module:usize,context:Option<(Key,String)>,root_context:Option<(usize,String)>,changed:bool}
impl Inference<'_>{
 fn role(&self,v:&Value,env:&BTreeMap<String,Role>)->Role{expr_role(v,env,self.module,self.modules,self.classes,self.roles)}
 fn evidence(&mut self,relation:&str,node:&Value,roles:Value){let source=&self.modules[self.module];self.roles.evidence.push(json!({"actualOriginalSourcePath":source.path,"actualOriginalSourceSpan":span(&source.source,node),"actualIdentityRoleRelation":relation,"roles":roles}));}
 fn infer_call(&mut self,v:&Value,env:&BTreeMap<String,Role>){
  let mut declarations=BTreeSet::<(Key,String,usize)>::new();
  if let Some((class,method))=call_target(v,env,self.module,self.modules,self.classes,self.roles){
   let direct_constructor=resolve_ctor(self.modules,self.classes,self.module,&v["func"]).is_some();
   if direct_constructor{if let Some((declaring,_))=inheritance::method(&self.roles.hierarchy,self.classes,&class,&method){declarations.insert((declaring,method,0));}}
   else{for actual in self.roles.hierarchy.keys().filter(|a|self.roles.is_subclass(a,&class)){if let Some((declaring,_))=inheritance::method(&self.roles.hierarchy,self.classes,actual,&method){declarations.insert((declaring,method.clone(),0));}}}
  }
  if k(v)=="Call"&&k(&v["func"])=="Attribute"{let func=&v["func"];if let Some(method)=func["attr"].as_str(){
   if let Some(class)=resolve_ctor(self.modules,self.classes,self.module,&func["value"]){if let Some((declaring,_))=inheritance::method(&self.roles.hierarchy,self.classes,&class,method){declarations.insert((declaring,method.into(),1));}}
   let super_expr=&func["value"];if k(super_expr)=="Call"&&name(&super_expr["func"])==Some("super"){
    let anchor=if super_expr["args"].as_array().is_some_and(Vec::is_empty){self.context.as_ref().map(|(class,_)|class.clone())}else{super_expr["args"].as_array().and_then(|a|a.first()).and_then(|a|resolve_ctor(self.modules,self.classes,self.module,a))};
    if let Some(anchor)=anchor{for actual in self.roles.hierarchy.keys().filter(|a|self.roles.is_subclass(a,&anchor)){if let Some((declaring,_))=inheritance::super_method(&self.roles.hierarchy,self.classes,actual,&anchor,method){declarations.insert((declaring,method.into(),0));}}}
   }
  }}
  for (class,method,skip) in declarations{if let Some(m)=self.classes.get(&class).and_then(|c|c.methods.get(&method)){
   let mut bound=vec![];for (arg,parameter)in v["args"].as_array().into_iter().flatten().skip(skip).zip(&m.arguments){bound.push((parameter.clone(),self.role(arg,env)));}for a in v["keywords"].as_array().into_iter().flatten(){if let Some(arg)=a["arg"].as_str(){if m.arguments.iter().any(|p|p==arg){bound.push((arg.to_owned(),self.role(&a["value"],env)));}}}
   for(parameter,role)in bound{if role.contains_identity()||role.protocol_value()||matches!(role,Role::Scalar|Role::Null){if refine(&mut self.roles.args,(class.clone(),method.clone(),parameter.clone()),role.clone(),&self.roles.hierarchy){self.changed=true;self.evidence("original-call-argument-instance-role",v,json!({"callee":class,"method":method,"parameter":parameter,"role":role.evidence(self.modules)}));}}}
  }}
  if k(v)=="Call"&&source_global_callable(env,&v["func"]){if let Some((module,name))=resolve_root(self.modules,self.module,&v["func"]){if let Some(target)=root_declaration(self.modules,module,&name){let mut bound=vec![];let positional=target["args"]["posonlyargs"].as_array().into_iter().flatten().chain(target["args"]["args"].as_array().into_iter().flatten());for (arg,parameter)in v["args"].as_array().into_iter().flatten().zip(positional){if let Some(p)=parameter["arg"].as_str(){bound.push((p.to_owned(),self.role(arg,env)));}}for a in v["keywords"].as_array().into_iter().flatten(){if let Some(p)=a["arg"].as_str(){if parameter_nodes(target).iter().any(|r|r["arg"]==p){bound.push((p.to_owned(),self.role(&a["value"],env)));}}}
   for(parameter,role)in bound{if role.contains_identity()||role.protocol_value()||matches!(role,Role::Scalar|Role::Null){if refine(&mut self.roles.root_args,(module,name.clone(),parameter.clone()),role.clone(),&self.roles.hierarchy){self.changed=true;self.evidence("original-helper-call-argument-instance-role",v,json!({"calleeModule":self.modules[module].module_name,"callee":name,"parameter":parameter,"role":role.evidence(self.modules)}));}}}
  }}}
  if k(v)=="Call"&&k(&v["func"])=="Attribute"&&matches!(v["func"]["attr"].as_str(),Some("append"|"insert")){
   let target=&v["func"]["value"];if k(target)=="Attribute"{let parent=self.role(&target["value"],env);if let Some(class)=parent.instance(){if let Some(argument)=v["args"].as_array().and_then(|a|a.last()){if let Role::Instance(item)=self.role(argument,env){let field=target["attr"].as_str().unwrap_or("");let next=Role::ArrayOfInstances(item);let prior=self.roles.field(class,field);if matches!(prior,Role::Unknown|Role::Scalar)||prior==next{
    // Empty list/dict source initialization does not itself establish a
    // scalar item role. Actual appended original instance arguments do.
    if prior!=next{let assigned=if prior==Role::Scalar{Role::Conflict}else{next.clone()};self.roles.fields.insert((class.clone(),field.into()),assigned);self.changed=true;self.evidence("original-member-collection-instance-role",v,json!({"member":field,"role":next.evidence(self.modules)}));}
   }}}}}
  }
 }
 fn scan_expr(&mut self,v:&Value,env:&BTreeMap<String,Role>){if !v.is_object(){return;}let mut children_nodes=children(v,&self.modules[self.module].source);for child in children_nodes.drain(..){self.scan_expr(child,env);}if k(v)=="Call"{self.infer_call(v,env);}if matches!(k(v),"Yield"|"YieldFrom"){let role=if v["value"].is_null(){Role::Null}else{let role=self.role(&v["value"],env);if k(v)=="YieldFrom"{role.element()}else{role}};if let Some((class,method))=&self.context{if refine(&mut self.roles.returns,(class.clone(),method.clone()),role.clone(),&self.roles.hierarchy){self.changed=true;}}if let Some((module,name))=&self.root_context{if refine(&mut self.roles.root_returns,(*module,name.clone()),role,&self.roles.hierarchy){self.changed=true;}}}}
 fn assign(&mut self,target:&Value,role:Role,env:&mut BTreeMap<String,Role>){
  if let Some(n)=name(target){env.insert(n.into(),role);return;}
  if k(target)=="Attribute"{if let Some(class)=self.role(&target["value"],env).instance().cloned(){if let Some(field)=target["attr"].as_str(){if (role.contains_identity()||role.protocol_value()||matches!(role,Role::Scalar|Role::Null))&&refine(&mut self.roles.fields,(class.clone(),field.into()),role.clone(),&self.roles.hierarchy){self.changed=true;self.evidence("original-receiver-assignment-instance-role",target,json!({"receiver":class,"member":field,"role":role.evidence(self.modules)}));}}}}
  if k(target)=="Subscript"&&k(&target["value"])=="Attribute"{let receiver=&target["value"];if let Some(class)=self.role(&receiver["value"],env).instance().cloned(){if let Some(field)=receiver["attr"].as_str(){if let Role::Instance(item)=role{if inheritance::member(&self.roles.hierarchy,self.classes,&class,field).and_then(|r|r.shape.as_ref()).is_some_and(|s|s["kind"]=="record"){let next=Role::DictionaryOfInstances(item);let prior=self.roles.field(&class,field);if prior!=next&&matches!(prior,Role::Unknown|Role::Scalar){let assigned=if prior==Role::Scalar{Role::Conflict}else{next};self.roles.fields.insert((class,field.into()),assigned);self.changed=true;}}}}}}
 }
 fn block(&mut self,nodes:&Value,env:&mut BTreeMap<String,Role>){
  for node in nodes.as_array().into_iter().flatten(){match k(node){
   "Assign"|"AnnAssign"=>{let v=&node["value"];self.scan_expr(v,env);let role=self.role(v,env);let targets=if k(node)=="Assign"{node["targets"].as_array().map(|a|a.iter().collect::<Vec<_>>()).unwrap_or_default()}else{vec![&node["target"]]};for target in targets{self.assign(target,role.clone(),env);}},
   "Return"=>{let value=&node["value"];self.scan_expr(value,env);if self.context.as_ref().and_then(|(class,method)|self.classes.get(class)?.methods.get(method)).is_some_and(|m|repository_shared_async::generator_body(&m.definition))||self.root_context.as_ref().and_then(|(module,name)|root_declaration(self.modules,*module,name)).is_some_and(repository_shared_async::generator_body){continue;}let role=if value.is_null(){Role::Null}else{self.role(value,env)};if let Some((class,method))=&self.context{if role.contains_identity()||role.protocol_value()||matches!(role,Role::Scalar|Role::Null){if refine(&mut self.roles.returns,(class.clone(),method.clone()),role.clone(),&self.roles.hierarchy){self.changed=true;let context=json!({"class":class,"method":method,"role":role.evidence(self.modules)});self.evidence("original-method-return-instance-role",node,context);}}}if let Some((module,name))=&self.root_context{if role.contains_identity()||role.protocol_value()||matches!(role,Role::Scalar|Role::Null){if refine(&mut self.roles.root_returns,(*module,name.clone()),role.clone(),&self.roles.hierarchy){self.changed=true;let context=json!({"module":self.modules[*module].module_name,"function":name,"role":role.evidence(self.modules)});self.evidence("original-helper-return-instance-role",node,context);}}}},
   "If"=>{self.scan_expr(&node["test"],env);let mut yes=env.clone();let mut no=env.clone();self.block(&node["body"],&mut yes);self.block(&node["orelse"],&mut no);for n in yes.keys().chain(no.keys()).cloned().collect::<BTreeSet<_>>(){let a=yes.get(&n).unwrap_or(&Role::Unknown);let z=no.get(&n).unwrap_or(&Role::Unknown);env.insert(n,self.roles.join(a,z));}},
   "For"|"AsyncFor"=>{self.scan_expr(&node["iter"],env);let role=self.role(&node["iter"],env);let mut body=env.clone();if let Some(n)=name(&node["target"]){let item=original_iterator_element(&role,k(node)=="AsyncFor",self.roles,self.classes);body.insert(n.into(),item);}self.block(&node["body"],&mut body);for n in env.keys().cloned().collect::<Vec<_>>(){if let Some(r)=body.get(&n){let next=self.roles.join(&env[&n],r);env.insert(n,next);}}},
   "With"|"AsyncWith"=>{for item in node["items"].as_array().into_iter().flatten(){let source=&item["context_expr"];self.scan_expr(source,env);if let Some(n)=name(&item["optional_vars"]){let method=if k(node)=="AsyncWith"{"__aenter__"}else{"__enter__"};let source_role=self.role(source,env);let role=source_role.instance().map(|class|self.roles.result(class,method)).unwrap_or_else(||source_role.element());env.insert(n.into(),role);}}self.block(&node["body"],env);},
   "Expr"=>self.scan_expr(&node["value"],env),
   _=>for child in children(node,&self.modules[self.module].source){self.scan_expr(child,env);}
  }}
 }
}
fn guaranteed_exit(body:&Value)->bool{body.as_array().is_some_and(|rows|rows.iter().any(|n|matches!(k(n),"Return"|"Raise")||k(n)=="If"&&guaranteed_exit(&n["body"])&&guaranteed_exit(&n["orelse"])))}
fn acquire_roles(modules:&[Module],classes:&BTreeMap<Key,Class>,b:&mut Budget,c:&AtomicBool)->R<Roles>{
 let mut roles=seed_roles(modules,classes);loop{let mut changed=false;
  for(class,cl)in classes{for(m,method)in &cl.methods{halt(b,c)?;let mut env=BTreeMap::from([(method.receiver.clone(),Role::Instance(class.clone()))]);for parameter in &method.arguments{env.insert(parameter.clone(),roles.arg(class,m,parameter));}local_role_slots(&method.definition,&mut env);
   let mut scan=Inference{modules,classes,roles:&mut roles,module:class.0,context:Some((class.clone(),m.clone())),root_context:None,changed:false};scan.block(&method.definition["body"],&mut env);changed|=scan.changed;
   if roles.result(class,m).contains_identity()&&!repository_shared_async::generator_body(&method.definition)&&!guaranteed_exit(&method.definition["body"]){changed|=refine(&mut roles.returns,(class.clone(),m.clone()),Role::Null,&roles.hierarchy);}
  }}
  for(i,module)in modules.iter().enumerate(){for node in module.body.iter().filter(|n|matches!(k(n),"FunctionDef"|"AsyncFunctionDef")){halt(b,c)?;let Some(symbol)=node["name"].as_str()else{continue;};let mut env=BTreeMap::new();for a in parameter_nodes(node){if let Some(arg)=a["arg"].as_str(){env.insert(arg.into(),roles.root_arg(i,symbol,arg));}}local_role_slots(node,&mut env);
   let mut scan=Inference{modules,classes,roles:&mut roles,module:i,context:None,root_context:Some((i,symbol.into())),changed:false};scan.block(&node["body"],&mut env);changed|=scan.changed;
   if roles.root_result(i,symbol).contains_identity()&&!repository_shared_async::generator_body(node)&&!guaranteed_exit(&node["body"]){changed|=refine(&mut roles.root_returns,(i,symbol.into()),Role::Null,&roles.hierarchy);}
  }}
  if !changed{break;}
 }
 for(i,module)in modules.iter().enumerate(){for node in module.body.iter().filter(|n|matches!(k(n),"FunctionDef"|"AsyncFunctionDef")){let Some(name)=node["name"].as_str()else{continue;};let mut identity=roles.root_result(i,name).contains_identity()||parameter_nodes(node).iter().any(|a|a["arg"].as_str().is_some_and(|p|roles.root_arg(i,name,p).contains_identity()));walk(&node["body"],&mut |n|{if k(n)=="Call"&&resolve_ctor(modules,classes,i,&n["func"]).is_some(){identity=true;}});if identity{roles.root_functions.insert((i,name.into()));}}}
 loop{let mut added=vec![];for(i,module)in modules.iter().enumerate(){for node in module.body.iter().filter(|n|matches!(k(n),"FunctionDef"|"AsyncFunctionDef")){let Some(name)=node["name"].as_str()else{continue;};if roles.root_functions.contains(&(i,name.into())){continue;}let mut uses=false;walk(&node["body"],&mut |n|{if k(n)=="Call"&&resolve_root(modules,i,&n["func"]).is_some_and(|r|roles.root_functions.contains(&r)){uses=true;}});if uses{added.push((i,name.to_owned()));}}}if added.is_empty(){break;}roles.root_functions.extend(added);}
 for(class,owner)in classes{if let Some(method)=owner.methods.values().next(){let profile=Resources::for_method(modules,owner,method);for field in profile.path_members(){roles.path_fields.insert((class.clone(),field.clone()));}}}
 Ok(roles)
}

#[derive(Clone)]
struct Root{module:usize,name:String,definition:Value,arguments:Vec<String>,signature:String,shapes:BTreeMap<String,Value>,defaults:BTreeMap<String,Value>}
fn parse_root(module:&Module,index:usize,node:&Value)->Option<Root>{
 if !matches!(k(node),"FunctionDef"|"AsyncFunctionDef")||node["decorator_list"].as_array().is_none_or(|a|!a.is_empty())&&source_context_decorator(module,node).is_none(){return None;}
 let args=&node["args"];if !args["vararg"].is_null()||!args["kwarg"].is_null(){return None;}
 let posonly=args["posonlyargs"].as_array()?;let position=posonly.iter().chain(args["args"].as_array()?.iter()).collect::<Vec<_>>();let defaults=args["defaults"].as_array()?;if defaults.len()>position.len(){return None;}
 let mut names=vec![];let mut signature=vec![];let mut shapes=BTreeMap::new();let mut known_defaults=BTreeMap::new();
 for(i,a)in position.iter().enumerate(){let n=a["arg"].as_str()?.to_owned();let mut term=n.clone();if let Some(v)=source_projection::python_annotation(&a["annotation"],0){shapes.insert(n.clone(),v);}
  if i>=position.len()-defaults.len(){let d=&defaults[i-(position.len()-defaults.len())];term.push_str(" = ");term.push_str(text(&module.source,d)?);if let Some(v)=literal(d){known_defaults.insert(n.clone(),v);}}
  names.push(n);signature.push(term);if i+1==posonly.len(){signature.push("/".into());}
 }
 let kw=args["kwonlyargs"].as_array()?;let kw_defaults=args["kw_defaults"].as_array()?;if kw.len()!=kw_defaults.len(){return None;}if !kw.is_empty(){signature.push("*".into());}
 for(a,d)in kw.iter().zip(kw_defaults){let n=a["arg"].as_str()?.to_owned();let mut term=n.clone();if let Some(v)=source_projection::python_annotation(&a["annotation"],0){shapes.insert(n.clone(),v);}if !d.is_null(){term.push_str(" = ");term.push_str(text(&module.source,d)?);if let Some(v)=literal(d){known_defaults.insert(n.clone(),v);}}names.push(n);signature.push(term);}
 Some(Root{module:index,name:node["name"].as_str()?.into(),definition:node.clone(),arguments:names,signature:signature.join(", "),shapes,defaults:known_defaults})
}
fn root_inventory(modules:&[Module],_classes:&BTreeMap<Key,Class>,roles:&Roles)->Vec<Root>{
 roles.root_functions.iter().filter_map(|(i,name)|parse_root(&modules[*i],*i,root_declaration(modules,*i,name)?)).collect()
}
#[derive(Clone)]
struct Lowered{module:usize,symbol:String,source:String,imports:BTreeSet<(String,String)>,heap:String,receiver:Option<String>}
struct IdentityLower<'a>{
 modules:&'a[Module],classes:&'a BTreeMap<Key,Class>,roles:&'a Roles,module:usize,owner:Option<&'a Key>,method:Option<&'a Method>,root:Option<&'a Root>,
 env:BTreeMap<String,Role>,heap:String,receiver:Option<String>,serial:usize,imports:BTreeSet<(String,String)>,constructor:bool,trace:String,entry_receiver:Option<String>,entry_arguments:Option<String>,entry_fields:Option<String>,
 trace_entry:String,resource_profile:Resources,resource_paths:BTreeSet<String>,mutable_locals:BTreeSet<String>,callables:repository_shared_callables::Callables,
}
impl IdentityLower<'_>{
 fn source(&self)->&str{&self.modules[self.module].source}
 fn original_builtin(&self,symbol:&str)->bool{
  if self.env.contains_key(symbol){return false;}let mut shadowed=false;
  for statement in &self.modules[self.module].body{match k(statement){
   "FunctionDef"|"AsyncFunctionDef"|"ClassDef"=>shadowed|=statement["name"]==symbol,
   "Import"|"ImportFrom"=>for a in statement["names"].as_array().into_iter().flatten(){let source=a["name"].as_str().unwrap_or("");let local=a["asname"].as_str().unwrap_or_else(||if k(statement)=="Import"{source.split('.').next().unwrap_or(source)}else{source});shadowed|=source=="*"||local==symbol;},
   _=>walk(statement,&mut |part|{if name(part)==Some(symbol)&&k(&part["ctx"])=="Store"{shadowed=true;}}),
  }}!shadowed
 }
 fn fresh(&mut self,tag:&str)->String{self.serial+=1;fresh(self.source(),&format!("shared_identity_{tag}_{}",self.serial))}
 fn role(&self,v:&Value)->Role{if k(v)=="Await"{return self.role(&v["value"]).awaited();}self.shared_callable_role(v).unwrap_or_else(||expr_role(v,&self.env,self.module,self.modules,self.classes,self.roles))}
 fn line(lines:&mut Vec<String>,depth:usize,text:&str){lines.push(format!("{}{text}","    ".repeat(depth)));}
 fn block_lines(pre:&mut Vec<String>,condition:&str,yes:Vec<String>,no:Vec<String>){pre.push(format!("if {condition}:"));if yes.is_empty(){pre.push("    pass".into());}else{pre.extend(yes.into_iter().map(|line|format!("    {line}")));}if !no.is_empty(){pre.push("else:".into());pre.extend(no.into_iter().map(|line|format!("    {line}")));}}
 fn materialize(&mut self,v:&Value,pre:&mut Vec<String>)->R<String>{let raw=self.materialize_raw(v,pre)?;Ok(self.value_projection(v,raw,pre))}
 fn state(&self,handle:&str)->String{format!("{}[{handle}]['fields']",self.heap)}
 fn get_field(&self,handle:&str,field:&str)->String{format!("{}[{}]",self.state(handle),quote(field))}
 fn require_handle(&self,handle:&str,pre:&mut Vec<String>){Self::block_lines(pre,&format!("({handle}) is None"),vec!["raise AttributeError('original null instance has no requested member')".into()],vec![]);}
 fn checked_field(&mut self,handle:&str,field:&str,pre:&mut Vec<String>)->String{
  self.require_handle(handle,pre);let fields=self.state(handle);Self::block_lines(pre,&format!("{} not in {fields}",quote(field)),vec!["raise AttributeError('original object member not initialized')".into()],vec![]);self.get_field(handle,field)
 }
 fn set_fields(&mut self,handle:&str,fields:&str)->String{
  let i=self.fresh("heap_ordinal");format!("{} = [{{**{}[{i}], 'fields': ({fields})}} if {i} == ({handle}) else {}[{i}] for {i} in range(len({}))]",self.heap,self.heap,self.heap,self.heap)
 }
 fn set_field(&mut self,handle:&str,field:&str,value:&str)->String{let fields=format!("{{**{}, {}: ({value})}}",self.state(handle),quote(field));self.set_fields(handle,&fields)}
 fn method_name(&mut self,class:&Key,m:&str)->R<String>{
  if !self.classes.contains_key(class){return Err("E_SCOPE: original class identity missing from repository".into());}
  let symbol=method_symbol(self.modules,class,m);if class.0!=self.module{self.imports.insert((self.modules[class.0].module_name.clone(),symbol.clone()));}Ok(symbol)
 }
 fn invoke(&mut self,class:&Key,m:&str,receiver:Option<&str>,args:Vec<String>,pre:&mut Vec<String>)->R<String>{
  if let Some(receiver)=receiver{self.invoke_dynamic(class,m,receiver,args,pre)}else if m=="__init__"{self.invoke_constructor(class,args,pre)}else{Err("E_SCOPE: original non-constructor missing actual receiver".into())}
 }
 fn invoke_root(&mut self,module:usize,name:&str,args:Vec<String>,pre:&mut Vec<String>)->R<String>{
  let function=root_symbol(&self.modules[module],name);let asynchronous=root_declaration(self.modules,module,name).is_some_and(|d|k(d)=="AsyncFunctionDef"||repository_shared_async::generator_body(d));
  let function=if asynchronous{repository_shared_async::adapter_symbol(&function)}else{function};if module!=self.module{self.imports.insert((self.modules[module].module_name.clone(),function.clone()));}
  let mut values=vec![repository_shared_async::world_ref(&self.heap)];if asynchronous{values.push(repository_shared_async::world_ref(&self.trace));}values.extend(args);if asynchronous{return Ok(format!("{function}({})",values.join(", ")));}let result=self.fresh("helper_call_receipt");pre.push(format!("{result} = {function}({})",values.join(", ")));pre.push(format!("{} = {} + {result}['trace']",self.trace,self.trace));self.propagate_shared_exception(&result,pre);Ok(format!("{result}['result']"))
 }
 fn arguments(&mut self,v:&Value,pre:&mut Vec<String>)->R<Vec<String>>{
  let mut out=vec![];for a in v["args"].as_array().ok_or("E_SCOPE: original shared object call arguments")?{if k(a)=="Starred"{let value=self.materialize(&a["value"],pre)?;out.push(format!("*{value}"));}else{out.push(self.materialize(a,pre)?);}}
  for a in v["keywords"].as_array().ok_or("E_SCOPE: original shared object call keywords")?{let value=self.materialize(&a["value"],pre)?;out.push(if let Some(key)=a["arg"].as_str(){format!("{key}={value}")}else{format!("**{value}")});}Ok(out)
 }
 fn known_literal_or_plain(&self,v:&Value)->bool{matches!(self.role(v),Role::Scalar|Role::Unknown)&&!self.role(v).contains_identity()}
 fn operator(node:&Value)->Option<&'static str>{match k(node){"Add"=>Some("+"),"Sub"=>Some("-"),"Mult"=>Some("*"),"Div"=>Some("/"),"FloorDiv"=>Some("//"),"Mod"=>Some("%"),"BitOr"=>Some("|"),"Eq"=>Some("=="),"NotEq"=>Some("!="),"Lt"=>Some("<"),"LtE"=>Some("<="),"Gt"=>Some(">"),"GtE"=>Some(">="),"In"=>Some("in"),"NotIn"=>Some("not in"),"Is"=>Some("is"),"IsNot"=>Some("is not"),_=>None}}
 fn compare(&self,a:&str,z:&str,ar:&Role,zr:&Role,operation:&str)->R<String>{
  if ar.instance().is_some()||zr.instance().is_some(){
   if matches!(operation,"is"|"is not"|"=="|"!="){
    if matches!(operation,"=="|"!=")&&[ar,zr].iter().filter_map(|r|r.instance()).any(|class|self.classes.get(class).is_some_and(|c|c.methods.contains_key("__eq__")||c.methods.contains_key("__ne__"))){return Err("E_SCOPE: custom source object equality requires actual special-method dispatch".into());}
    let negative=matches!(operation,"is not"|"!=");
    if ar.instance().is_some()&&zr.instance().is_some(){return Ok(format!("({a}) {} ({z})",if negative{"!="}else{"=="}));}
    let (reference,other,handle)=if ar.instance().is_some(){(ar,zr,a)}else{(zr,ar,z)};
    if *other==Role::Null{return Ok(if matches!(reference,Role::OptionalInstance(_)){format!("({handle}) is {}None",if negative{"not "}else{""})}else if negative{"True".into()}else{"False".into()});}
    if *other==Role::Scalar{if matches!(reference,Role::OptionalInstance(_)){let scalar=if ar.instance().is_some(){z}else{a};let both=format!("({handle}) is None and ({scalar}) is None");return Ok(if negative{format!("not ({both})")}else{both});}return Ok(if negative{"True"}else{"False"}.into());}
    return Err("E_SCOPE: object identity compared with unresolved source value role".into());
   }
   if ar.instance().is_some()&&matches!(zr,Role::ArrayOfInstances(_))&&matches!(operation,"in"|"not in"){return Ok(format!("({a}) {operation} ({z})"));}
   return Err("E_SCOPE: source custom object ordering or arithmetic is outside identity projection".into());
  }
  if ar.contains_identity()||zr.contains_identity(){if matches!(operation,"is"|"is not"){return Err("E_SCOPE: container identity is not yet a shared instance handle".into());}}
  Ok(format!("({a}) {operation} ({z})"))
 }
 fn class_field_target<'a>(&self,target:&'a Value)->Option<(&'a Value,Key,String)>{if k(target)!="Attribute"{return None;}let class=self.role(&target["value"]).instance()?.clone();let field=target["attr"].as_str()?.to_owned();Some((&target["value"],class,field))}
 fn collection_target<'a>(&self,target:&'a Value)->Option<(&'a Value,Key,String,Role)>{
  if k(target)!="Attribute"{return None;}let owner=self.role(&target["value"]).instance()?.clone();let field=target["attr"].as_str()?.to_owned();let role=self.roles.field(&owner,&field);let shape=inheritance::member(&self.roles.hierarchy,self.classes,&owner,&field)?.shape.as_ref().and_then(|s|s["kind"].as_str());
  if matches!(role,Role::ArrayOfInstances(_)|Role::DictionaryOfInstances(_))||matches!(shape,Some("array"|"record")){Some((&target["value"],owner,field,role))}else{None}
 }
 fn collection_kind(&self,owner:&Key,field:&str,role:&Role)->Option<&str>{match role{Role::ArrayOfInstances(_)=>Some("array"),Role::DictionaryOfInstances(_)=>Some("record"),_=>inheritance::member(&self.roles.hierarchy,self.classes,owner,field)?.shape.as_ref()?["kind"].as_str()}}
 fn collection_index(&mut self,values:&str,raw:&str,pre:&mut Vec<String>,clamp:bool)->String{
  let numeric=self.fresh("collection_numeric_index");Self::block_lines(pre,&format!("type({raw}) is bool"),vec![format!("{numeric} = 1 if {raw} else 0")],vec![format!("if type({raw}) is not int:"),"    raise TypeError('original shared collection index not integer')".into(),format!("{numeric} = {raw}")]);
  let index=self.fresh("collection_index");pre.push(format!("{index} = {numeric} if {numeric} >= 0 else len({values}) + {numeric}"));
  if clamp{pre.push(format!("{index} = 0 if {index} < 0 else (len({values}) if {index} > len({values}) else {index})"));}else{Self::block_lines(pre,&format!("{index} < 0 or {index} >= len({values})"),vec!["raise IndexError('original shared collection index out of range')".into()],vec![]);}index
 }
 fn collection_without(&mut self,values:&str,index:&str,array:bool)->String{let i=self.fresh("collection_remaining");if array{format!("[{values}[{i}] for {i} in range(len({values})) if {i} != {index}]")}else{format!("{{{i}: {values}[{i}] for {i} in {values} if {i} != {index}}}")}}
 fn collection_call(&mut self,func:&Value,call:&Value,pre:&mut Vec<String>)->R<Option<String>>{
  self.mutable_collection_call(func,call,pre)
 }
 fn expression(&mut self,v:&Value,pre:&mut Vec<String>)->R<String>{
  // Resource calls and path roles come from the original imported
  // callable and receiver source, independently of class-handle roles.
  if let Some(value)=self.shared_resource_expression(v,pre)?{return Ok(value);}
  if let Some(value)=self.shared_callable_call(v,pre)?{return Ok(value);}
  if let Some(value)=self.source_type_comparison(v,pre)?{return Ok(value);}
  if let Some(value)=self.source_iterator_builtin(v,pre)?{return Ok(value);}
  if self.shared_resource_handle(v){return Err("E_SCOPE: original file handle escapes admitted source resource operations".into());}
  if self.role(v)==Role::Conflict{return Err("E_SCOPE: original expression has contradictory acquired instance/value identity roles".into());}
  match k(v){
   "ListComp"|"DictComp"|"GeneratorExp"=>self.shared_async_comprehension(v,pre),
   "Await"=>{let awaitable=self.materialize(&v["value"],pre)?;Ok(format!("await ({awaitable})"))},
   "Yield"=>{let value=if v["value"].is_null(){"None".into()}else{self.materialize_shared_reference(&v["value"],pre)?};Ok(format!("yield ({value})"))},
   "YieldFrom"=>self.shared_yield_from(&v["value"],pre),
   "Name"|"Constant"=>text(self.source(),v).map(str::to_owned).ok_or("E_SCOPE: exact source identity operand bytes".into()),
   "Attribute"=>{
    let target=self.role(&v["value"]);if let Some(class)=target.instance().cloned(){let field=v["attr"].as_str().ok_or("E_SCOPE: original instance attribute name")?.to_owned();let receiver=self.materialize(&v["value"],pre)?;
     if let Some((_,method))=self.declared_method(&class,&field){if method.property{return self.invoke(&class,&field,Some(&receiver),vec![],pre);}return Err("E_SCOPE: escaped original bound method requires a first-class identity callable".into());}
     return Ok(self.checked_field(&receiver,&field,pre));
    }
    if target.contains_identity(){return Err("E_SCOPE: original dynamic attribute of reference collection unresolved".into());}
    // Preserve module-qualified original helper names; the repository
    // linker owns source import resolution and will reject unavailable code.
    if dotted(v).is_some(){return text(self.source(),v).map(str::to_owned).ok_or("E_SCOPE: exact original qualified source value".into());}Err("E_SCOPE: original dynamic attribute receiver role unresolved".into())
   },
   "Call"=>{
    if let Some(value)=self.super_call(v,pre)?{return Ok(value);}if let Some(value)=self.explicit_class_call(v,pre)?{return Ok(value);}if let Some(value)=self.source_isinstance(v,pre)?{return Ok(value);}
    if source_global_callable(&self.env,&v["func"]){if let Some(class)=resolve_ctor(self.modules,self.classes,self.module,&v["func"]){let args=self.arguments_shared(v,pre)?;return self.invoke(&class,"__init__",None,args,pre);}if let Some((module,name))=resolve_root(self.modules,self.module,&v["func"]){if self.roles.root_functions.contains(&(module,name.clone())){let args=self.arguments_shared(v,pre)?;return self.invoke_root(module,&name,args,pre);}}}
    if k(&v["func"])=="Attribute"{
     let action=v["func"]["attr"].as_str().ok_or("E_SCOPE: original method name")?.to_owned();let receiver_node=&v["func"]["value"];
     if let Some(class)=self.role(receiver_node).instance().cloned(){if !self.has_receiver_method(&class,&action,false){return Err("E_SCOPE: unresolved original instance method dispatch".into());}if self.declared_method(&class,&action).is_some_and(|(_,method)|method.property){return Err("E_SCOPE: original property result requires callable identity".into());}
      // Receiver identity is evaluated and captured before arguments. A
      // later argument may mutate or replace a member pointing at it; the
      // captured handle still names the original object, exactly as Python.
      let receiver=self.materialize(receiver_node,pre)?;self.require_handle(&receiver,pre);let args=self.arguments_shared(v,pre)?;return self.invoke(&class,&action,Some(&receiver),args,pre);
     }
     if matches!(action.as_str(),"cancel"|"done"|"cancelled"|"result"|"exception"|"get_name"|"set_name"|"__aiter__"|"__anext__"|"asend"|"athrow"|"aclose"|"__iter__"|"__next__"|"send"|"throw"){
      let receiver=self.materialize(receiver_node,pre)?;let args=self.arguments(v,pre)?;return Ok(format!("{receiver}.{action}({})",args.join(", ")));
     }
     if let Some(result)=self.collection_call(&v["func"],v,pre)?{return Ok(result);}
    }
    // Ordinary source-owned value functions may be retained by the exact
    // repository linker. Do not pass reference handles into a helper whose
    // original object dispatch was not qualified by this mechanism.
    if name(&v["func"])==Some("bool")&&v["args"].as_array().is_some_and(|a|a.len()==1)&&v["keywords"].as_array().is_some_and(Vec::is_empty){let r=self.role(&v["args"][0]);if r.instance().is_some(){let a=self.materialize(&v["args"][0],pre)?;return self.truth(&a,&r,pre);}}
    if name(&v["func"])==Some("len")&&v["args"].as_array().is_some_and(|a|a.len()==1)&&v["keywords"].as_array().is_some_and(Vec::is_empty){if let Some(class)=self.role(&v["args"][0]).instance().cloned(){if self.has_receiver_method(&class,"__len__",false){let receiver=self.materialize(&v["args"][0],pre)?;return self.source_length(&receiver,&class,pre);}return Err("E_SCOPE: original instance does not establish a length protocol".into());}}
    let has_refs=v["args"].as_array().into_iter().flatten().chain(v["keywords"].as_array().into_iter().flatten().map(|r|&r["value"])).any(|a|self.role(a).contains_identity());
    let original_name=dotted(&v["func"]).ok_or("E_SCOPE: original shared object dynamic callable unresolved")?;if !source_global_callable(&self.env,&v["func"]){return Err("E_SCOPE: original lexical value shadows an unresolved callable".into());}
    if has_refs&&!(original_name.len()==1&&matches!(original_name[0].as_str(),"len"|"bool")){return Err("E_SCOPE: unresolved source helper accepts class identity handles without a native source boundary".into());}
    let args=self.arguments(v,pre)?;Ok(format!("{}({})",original_name.join("."),args.join(", ")))
   },
   "BinOp"=>{let left=self.role(&v["left"]);let right=self.role(&v["right"]);let op=Self::operator(&v["op"]).ok_or("E_SCOPE: unsupported original shared object binary operator")?;
    if left.instance().is_some()||right.instance().is_some(){return Err("E_SCOPE: original overloaded instance arithmetic needs exact special method semantics".into());}
    let a=self.materialize(&v["left"],pre)?;let z=self.materialize(&v["right"],pre)?;Ok(format!("({a}) {op} ({z})"))},
   "UnaryOp"=>{if self.role(&v["operand"]).instance().is_some(){if k(&v["op"])=="Not"{let value=self.materialize(&v["operand"],pre)?;let role=self.role(&v["operand"]);let truth=self.truth(&value,&role,pre)?;return Ok(format!("not ({truth})"));}return Err("E_SCOPE: unsupported original instance unary operator".into());}
    let value=self.materialize(&v["operand"],pre)?;let op=match k(&v["op"]){"Not"=>"not ","USub"=>"-","UAdd"=>"+",_=>return Err("E_SCOPE: unsupported original unary source operator".into())};Ok(format!("{op}({value})"))},
   "Compare"=>{let comparisons=v["comparators"].as_array().filter(|a|!a.is_empty()).ok_or("E_SCOPE: original comparison operands")?;let ops=v["ops"].as_array().filter(|a|a.len()==comparisons.len()).ok_or("E_SCOPE: original comparator sequence")?;
    let mut left=self.materialize(&v["left"],pre)?;let mut left_role=self.role(&v["left"]);let result=self.fresh("comparison_result");
    for (i,(right,op))in comparisons.iter().zip(ops).enumerate(){let mut branch=vec![];let right_role=self.role(right);let rendered=self.materialize(right,&mut branch)?;let operator=Self::operator(op).ok_or("E_SCOPE: unsupported original comparison operator")?;let test=self.compare(&left,&rendered,&left_role,&right_role,operator)?;branch.push(format!("{result} = ({test})"));if i==0{pre.extend(branch);}else{pre.push(format!("{}if {result}:","    ".repeat(i-1)));pre.extend(branch.into_iter().map(|line|format!("{}{line}","    ".repeat(i))));}left=rendered;left_role=right_role;}
    Ok(result)},
   "BoolOp"=>{
    let rows=v["values"].as_array().filter(|a|a.len()>=2).ok_or("E_SCOPE: original lazy expression operands")?;let and=match k(&v["op"]){"And"=>true,"Or"=>false,_=>return Err("E_SCOPE: invalid original Boolean connective".into())};let result=self.fresh("boolean_result");let first=self.materialize(&rows[0],pre)?;pre.push(format!("{result} = {first}"));
    let mut role=self.role(&rows[0]);for(i,row)in rows[1..].iter().enumerate(){let mut truth_pre=vec![];let truth=self.truth(&result,&role,&mut truth_pre)?;let mut body=vec![];let value=self.materialize(row,&mut body)?;body.push(format!("{result} = {value}"));let indent="    ".repeat(i);pre.extend(truth_pre.into_iter().map(|line|format!("{indent}{line}")));pre.push(format!("{indent}if {}:",if and{truth}else{format!("not ({truth})")}));pre.extend(body.into_iter().map(|line|format!("{indent}    {line}")));role=self.role(row);}
    Ok(result)},
   "IfExp"=>{let role=self.role(&v["test"]);let condition=self.materialize(&v["test"],pre)?;let test=self.truth(&condition,&role,pre)?;let result=self.fresh("conditional_result");let mut yes=vec![];let a=self.materialize(&v["body"],&mut yes)?;yes.push(format!("{result} = {a}"));let mut no=vec![];let z=self.materialize(&v["orelse"],&mut no)?;no.push(format!("{result} = {z}"));Self::block_lines(pre,&test,yes,no);Ok(result)},
   "Subscript"=>{if self.role(&v["value"]).instance().is_some(){return Err("E_SCOPE: original custom object subscript requires exact special method".into());}let a=self.materialize(&v["value"],pre)?;let z=self.materialize(&v["slice"],pre)?;Ok(format!("{a}[{z}]"))},
   "List"|"Tuple"=>{let mut items=vec![];for row in v["elts"].as_array().ok_or("E_SCOPE: original collection operands")?{if k(row)=="Starred"{return Err("E_SCOPE: dynamic shared object collection expansion unresolved".into());}items.push(self.materialize_shared_reference(row,pre)?);}Ok(if k(v)=="List"{format!("[{}]",items.join(", "))}else if items.is_empty(){"()".into()}else{format!("({},)",items.join(", "))})},
   "Dict"=>{let keys=v["keys"].as_array().ok_or("E_SCOPE: original dictionary keys")?;let values=v["values"].as_array().filter(|a|a.len()==keys.len()).ok_or("E_SCOPE: original dictionary values")?;let result=self.fresh("dictionary_value");pre.push(format!("{result} = {{}}"));for(key,value)in keys.iter().zip(values){if key.is_null(){let value=self.materialize(value,pre)?;pre.push(format!("{result} = {{**{result}, **({value})}}"));}else{if self.role(key).contains_identity(){return Err("E_SCOPE: original object reference as dictionary key requires a non-JSON key representation".into());}let key=self.materialize(key,pre)?;let value=self.materialize_shared_reference(value,pre)?;pre.push(format!("{result} = {{**{result}, {key}: {value}}}"));}}Ok(result)},
   _=>{
    // Preserve only expressions with no reachable class identity operands
    // or constructor/instance calls. Native source linker will independently
    // admit or reject the exact original pure value expression.
    let mut has_object=false;walk(v,&mut |n|{if self.role(n).contains_identity()||call_target(n,&self.env,self.module,self.modules,self.classes,self.roles).is_some(){has_object=true;}});
    if has_object{return Err(format!("E_SCOPE: original shared identity expression {} requires explicit source lowering",k(v)));}text(self.source(),v).map(str::to_owned).ok_or("E_SCOPE: exact original expression span".into())
   }
  }
 }
 fn truth(&mut self,value:&str,role:&Role,pre:&mut Vec<String>)->R<String>{
  if let Some(class)=role.instance(){self.source_truth(value,class,pre)}else if *role==Role::Conflict{Err("E_SCOPE: conflicting source truthiness identity role".into())}else{Ok(value.into())}
 }
 fn assign_target(&mut self,target:&Value,value:&str,role:Role,pre:&mut Vec<String>)->R<()> {
  if let Some(name)=name(target){self.callables.remove(name);if role.instance().is_none(){self.mutable_locals.insert(name.into());}else{self.mutable_locals.remove(name);}self.env.insert(name.into(),role);pre.push(format!("{name} = ({value})"));return Ok(());}
  if let Some((receiver,class,field))=self.class_field_target(target){if self.declared_method(&class,&field).is_some_and(|(_,m)|m.property){return Err("E_SCOPE: source property assignment requires actual setter identity dispatch".into());}
   let expected=self.roles.field(&class,&field);if expected.contains_identity()&&self.roles.join(&expected,&role)!=expected&&role!=Role::Unknown{return Err("E_SCOPE: source identity member assignment conflicts with acquired original role".into());}
   let handle=self.materialize(receiver,pre)?;self.require_handle(&handle,pre);let update=self.set_field(&handle,&field,value);pre.push(update);return Ok(());
  }
  if self.mutable_collection_assignment(target,value,pre)?{return Ok(());}
  if role.contains_identity(){return Err("E_SCOPE: original shared reference assignment target requires exact identity shape".into());}
  if !matches!(k(target),"Name"|"Tuple"|"List"){return Err("E_SCOPE: original mutable alias assignment is not independently owned".into());}
  pre.push(format!("{} = ({value})",text(self.source(),target).ok_or("E_SCOPE: original assignment bytes")?));Ok(())
 }
 fn returned(&self,value:&str)->String{self.returned_with(value,None)}
 fn returned_with(&self,value:&str,provenance:Option<&str>)->String{
  let result=if self.constructor{self.entry_receiver.as_deref().unwrap_or("None")}else{value};
  let original_method=if let (Some(class),Some(receiver))=(&self.owner,&self.entry_receiver){Some(format!("{{'kind':'original-root-method-result','class':{},'method':{},'receiver':{receiver}}}",quote(&class_tag(self.modules,class)),quote(self.method.map(|m|m.symbol.as_str()).unwrap_or("__init__"))))}else{None};
  let provenance=provenance.or(original_method.as_deref()).unwrap_or("None");
  let result=if self.root.is_some(){shared_resources::heap_primitive("shared_collection_project",&[self.heap.clone(),result.into()])}else{result.into()};
  format!("return {}",shared_resources::heap_primitive("shared_return",&[self.heap.clone(),self.trace.clone(),result,provenance.into(),self.trace_entry.clone()]))
 }
 fn statement(&mut self,node:&Value,depth:usize,lines:&mut Vec<String>)->R<()> {
  match k(node){
    "Assign"|"AnnAssign"=>{let v=&node["value"];if v.is_null(){return Ok(());}let role=self.role(v);let mut pre=vec![];
    let targets=if k(node)=="Assign"{node["targets"].as_array().ok_or("E_SCOPE: original identity assignment targets")?.iter().collect::<Vec<_>>()}else{vec![&node["target"]]};
    if targets.iter().all(|t|name(t).is_some()){if let Some((captured,callables))=self.capture_callable(v,&mut pre)?{for target in &targets{let name=name(target).ok_or("E_SCOPE: exact source callable assignment target")?;self.callables.insert(name.into(),callables.clone());self.mutable_locals.remove(name);self.env.insert(name.into(),Role::Scalar);pre.push(format!("{name} = {captured}"));}for p in pre{Self::line(lines,depth,&p);}return Ok(());}}
    let stream=self.shared_resource_handle(v);
    if stream&&targets.iter().any(|target|k(target)!="Name"){return Err("E_SCOPE: original resource handle escapes lexical stream alias".into());}
    let value=if stream{text(self.source(),v).ok_or("E_SCOPE: exact shared file alias")?.to_owned()}
        else if targets.iter().any(|target|matches!(k(target),"Tuple"|"List")){self.materialize(v,&mut pre)?}
        else{self.materialize_shared_reference(v,&mut pre)?};
    for target in targets{self.set_resource_alias(target,v);self.assign_target(target,&value,role.clone(),&mut pre)?;}for p in pre{Self::line(lines,depth,&p);}},
   "AugAssign"=>{let op=Self::operator(&node["op"]).ok_or("E_SCOPE: original augmented source operator")?;let target=&node["target"];let mut pre=vec![];
    if self.mutable_collection_augmented(target,&node["value"],op,&mut pre)?{}
    else if let Some((receiver,_,field))=self.class_field_target(target){let handle=self.materialize(receiver,&mut pre)?;let before=self.fresh("previous_member");let old=self.checked_field(&handle,&field,&mut pre);pre.push(format!("{before} = {old}"));let right=self.materialize(&node["value"],&mut pre)?;let update=self.set_field(&handle,&field,&format!("{before} {op} ({right})"));pre.push(update);}
    else if let Some(name)=name(target){let before=self.materialize(target,&mut pre)?;let right=self.materialize(&node["value"],&mut pre)?;pre.push(format!("{name} = ({before}) {op} ({right})"));}else{return Err("E_SCOPE: original augmented indexed shared member needs exact index ownership".into());}for p in pre{Self::line(lines,depth,&p);}},
   "Return"=>{let mut pre=vec![];let value=&node["value"];let generator=self.method.is_some_and(|m|repository_shared_async::generator_body(&m.definition))||self.root.is_some_and(|r|repository_shared_async::generator_body(&r.definition));if generator{if !value.is_null(){return Err("E_SCOPE: source async generator return cannot carry a value".into());}Self::line(lines,depth,"return");return Ok(());}if (self.constructor||self.method.is_some_and(|m|m.symbol=="__init__"))&&!value.is_null()&&!(k(value)=="Constant"&&value["value"].is_null()){return Err("E_SCOPE: original constructor returned non-None source value".into());}
    let mut provenance=None;let result=if value.is_null(){"None".into()}else if self.root.is_some()&&k(value)=="Attribute"{
     let role=self.role(&value["value"]);if let Some(class)=role.instance().cloned(){let field=value["attr"].as_str().ok_or("E_SCOPE: original root returned member name")?.to_owned();
      if self.declared_method(&class,&field).is_none(){let handle=self.materialize(&value["value"],&mut pre)?;let selected=self.checked_field(&handle,&field,&mut pre);let result=self.fresh("direct_returned_member");pre.push(format!("{result} = {selected}"));provenance=Some(format!("{{'kind':'original-direct-instance-member-result','receiver':{handle},'field':{},'sourceSpan':{}}}",quote(&field),span(self.source(),value).map(|(a,z)|format!("[{a}, {z}]")).unwrap_or("None".into())));result}
      else{let result=self.materialize(value,&mut pre)?;provenance=Some(format!("{{'kind':'original-direct-instance-method-result','class':{},'method':{},'sourceSpan':{}}}",quote(&class_tag(self.modules,&class)),quote(&field),span(self.source(),value).map(|(a,z)|format!("[{a}, {z}]")).unwrap_or("None".into())));result}
     }else{self.materialize(value,&mut pre)?}
    }else if self.root.is_some()&&k(value)=="Call"{
     let direct=call_target(value,&self.env,self.module,self.modules,self.classes,self.roles);let result=self.materialize(value,&mut pre)?;if let Some((class,method))=direct{provenance=Some(format!("{{'kind':'original-direct-instance-method-result','class':{},'method':{},'sourceSpan':{}}}",quote(&class_tag(self.modules,&class)),quote(&method),span(self.source(),value).map(|(a,z)|format!("[{a}, {z}]")).unwrap_or("None".into())));}result
    }else{self.materialize_shared_reference(value,&mut pre)?};for p in pre{Self::line(lines,depth,&p);}Self::line(lines,depth,&self.returned_with(&result,provenance.as_deref()));},
   "If"=>{let mut pre=vec![];let role=self.role(&node["test"]);let value=self.materialize(&node["test"],&mut pre)?;let condition=self.truth(&value,&role,&mut pre)?;for p in pre{Self::line(lines,depth,&p);}Self::line(lines,depth,&format!("if {condition}:"));let prior=self.env.clone();let prior_calls=self.callables.clone();let prior_paths=self.resource_paths.clone();let prior_mutable=self.mutable_locals.clone();self.block(&node["body"],depth+1,lines)?;let yes=self.env.clone();let yes_calls=self.callables.clone();let yes_paths=self.resource_paths.clone();let yes_mutable=self.mutable_locals.clone();self.env=prior;self.callables=prior_calls;self.resource_paths=prior_paths;self.mutable_locals=prior_mutable;if node["orelse"].as_array().is_some_and(|r|!r.is_empty()){Self::line(lines,depth,"else:");self.block(&node["orelse"],depth+1,lines)?;}let no=self.env.clone();self.callables=repository_shared_callables::merge_callables(&yes_calls,&self.callables);self.resource_paths=self.resource_paths.intersection(&yes_paths).cloned().collect();self.mutable_locals.extend(yes_mutable);for n in yes.keys().chain(no.keys()).cloned().collect::<BTreeSet<_>>(){self.env.insert(n.clone(),self.roles.join(yes.get(&n).unwrap_or(&Role::Unknown),no.get(&n).unwrap_or(&Role::Unknown)));}},
   "With"=>self.shared_with(node,depth,lines)?,
   "AsyncWith"=>self.shared_async_with(node,depth,lines)?,
   "AsyncFor"=>self.shared_async_for(node,depth,lines)?,
   "Try"=>self.shared_try(node,depth,lines)?,
   "For" if self.role(&node["iter"]).instance().is_some()=>self.shared_sync_for(node,depth,lines)?,
   "For"=>{let target=name(&node["target"]).ok_or("E_SCOPE: original shared lifecycle loop target identity shape")?.to_owned();let role=self.role(&node["iter"]);let mut pre=vec![];let values=self.materialize(&node["iter"],&mut pre)?;for p in pre{Self::line(lines,depth,&p);}Self::line(lines,depth,&format!("for {target} in ({values}):"));let prior=self.env.clone();self.env.insert(target,role.element());self.block(&node["body"],depth+1,lines)?;for(n,r)in prior{let next=self.roles.join(&r,self.env.get(&n).unwrap_or(&Role::Unknown));self.env.insert(n,next);}if node["orelse"].as_array().is_some_and(|a|!a.is_empty()){Self::line(lines,depth,"else:");self.block(&node["orelse"],depth+1,lines)?;}},
   "While"=>{
    let mut pre=vec![];let role=self.role(&node["test"]);let value=self.materialize(&node["test"],&mut pre)?;let condition=self.truth(&value,&role,&mut pre)?;
    let exhausted=self.fresh("shared_source_while_exhaustion");Self::line(lines,depth,&format!("{exhausted} = False"));Self::line(lines,depth,"while True:");
    for p in pre{Self::line(lines,depth+1,&p);}Self::line(lines,depth+1,&format!("if not ({condition}):"));Self::line(lines,depth+2,&format!("{exhausted} = True"));Self::line(lines,depth+2,"break");
    self.block(&node["body"],depth+1,lines)?;if node["orelse"].as_array().is_some_and(|a|!a.is_empty()){Self::line(lines,depth,&format!("if {exhausted}:"));self.block(&node["orelse"],depth+1,lines)?;}
   },
   "Break"=>Self::line(lines,depth,"break"),"Continue"=>Self::line(lines,depth,"continue"),
   "Delete"=>{
    let mut pre=vec![];for target in node["targets"].as_array().ok_or("E_SCOPE: original shared deletion targets")?{
     if !self.mutable_collection_delete(target,&mut pre)?{return Err("E_SCOPE: original shared deletion target lacks an admitted mutable identity".into());}
    }
    for p in pre{Self::line(lines,depth,&p);}
   },
   "Expr"=>{if k(&node["value"])=="Constant"&&node["value"]["value"].is_string(){return Ok(());}let mut pre=vec![];let _=self.materialize(&node["value"],&mut pre)?;for p in pre{Self::line(lines,depth,&p);}},
   "Assert"=>{let mut pre=vec![];let role=self.role(&node["test"]);let value=self.materialize(&node["test"],&mut pre)?;let condition=self.truth(&value,&role,&mut pre)?;for p in pre{Self::line(lines,depth,&p);}Self::line(lines,depth,&format!("if not ({condition}):"));Self::line(lines,depth+1,"raise AssertionError('original source assertion')");},
   "Raise"=>{
    if !node["cause"].is_null(){return Err("E_SCOPE: original shared source exception cause chain unresolved".into());}
    if node["exc"].is_null(){Self::line(lines,depth,"raise");}
    else if k(&node["exc"])=="Call"{let exception=&node["exc"];let function=text(self.source(),&exception["func"]).ok_or("E_SCOPE: exact source exception type")?.to_owned();let mut pre=vec![];let args=self.arguments(exception,&mut pre)?;for p in pre{Self::line(lines,depth,&p);}Self::line(lines,depth,&format!("raise {function}({})",args.join(", ")));}
    else{let mut pre=vec![];let value=self.materialize(&node["exc"],&mut pre)?;for p in pre{Self::line(lines,depth,&p);}Self::line(lines,depth,&format!("raise {value}"));}
   },
   "Pass"=>Self::line(lines,depth,"pass"),
   _=>return Err(format!("E_SCOPE: original shared lifecycle source statement {} requires deeper source semantics",k(node)))
  }Ok(())
 }
 fn block(&mut self,nodes:&Value,depth:usize,lines:&mut Vec<String>)->R<()> {let before=lines.len();for node in nodes.as_array().ok_or("E_SCOPE: original shared lifecycle statements")?{self.statement(node,depth,lines)?;}if before==lines.len(){Self::line(lines,depth,"pass");}Ok(())}
}

fn generated_primitives_unshadowed(module:&Module,definition:Option<&Value>)->bool{
 let names=["len","range","type","int","bool","aiter","iter","next","StopIteration","StopAsyncIteration","AttributeError","IndexError","KeyError","TypeError","ValueError","AssertionError","BaseException"];
 let mut shadowed=false;let relevant=|n:&str|names.contains(&n);
 if let Some(def)=definition{for a in parameter_nodes(def){if a["arg"].as_str().is_some_and(relevant){shadowed=true;}}walk(&def["body"],&mut |n|{if name(n).is_some_and(relevant)&&k(&n["ctx"])=="Store"{shadowed=true;}});}
 for n in &module.body{match k(n){
  "FunctionDef"|"AsyncFunctionDef"|"ClassDef"=>if n["name"].as_str().is_some_and(relevant){shadowed=true;},
  "Import"|"ImportFrom"=>for a in n["names"].as_array().into_iter().flatten(){let source=a["name"].as_str().unwrap_or("");let local=a["asname"].as_str().unwrap_or_else(||if k(n)=="Import"{source.split('.').next().unwrap_or(source)}else{source});if source=="*"||relevant(local){shadowed=true;}},
  _=>walk(n,&mut |part|{if name(part).is_some_and(relevant)&&k(&part["ctx"])=="Store"{shadowed=true;}})
 }}!shadowed
}
fn lower_method(modules:&[Module],classes:&BTreeMap<Key,Class>,roles:&Roles,class:&Key,method:&Method)->R<Lowered>{
 let owner=classes.get(class).ok_or("E_SCOPE: original shared class definition")?;
 if owner.definition["body"].as_array().into_iter().flatten().any(|n|k(n)=="FunctionDef"&&matches!(n["name"].as_str(),Some("__new__"|"__getattribute__"|"__getattr__"|"__setattr__"|"__delattr__"|"__del__"))){return Err("E_SCOPE: original class overrides identity allocation/attribute/lifetime protocol".into());}
 if !generated_primitives_unshadowed(&modules[class.0],Some(&method.definition)){return Err("E_SCOPE: generated heap carrier primitive is shadowed by original source binding".into());}
 let method_name=method.symbol.as_str();let initializer=method_name=="__init__";
 let heap=fresh(&modules[class.0].source,&format!("identity_heap_{}_{}",class.1,method_name));let receiver=method.receiver.clone();
 let original_symbol=if initializer{initializer_symbol(modules,class)}else{method_symbol(modules,class,method_name)};let asynchronous=k(&method.definition)=="AsyncFunctionDef";let generator=repository_shared_async::generator_body(&method.definition);
 let symbol=if generator{repository_shared_async::adapter_symbol(&original_symbol)}else{original_symbol};let rest=method.signature.as_str();let parent=repository_shared_async::parent_trace(&modules[class.0].source,&symbol);let mut formals=vec![heap.clone()];if generator{formals.push(parent.clone());}formals.push(receiver.clone());if !rest.is_empty(){formals.push(rest.into());}let signature=formals.join(", ");
 let mut env=BTreeMap::from([(receiver.clone(),Role::Instance(class.clone()))]);for arg in &method.arguments{let role=roles.arg(class,method_name,arg);if role==Role::Conflict{return Err(format!("E_SCOPE: conflicting original instance role for argument {arg}"));}env.insert(arg.clone(),role);}local_role_slots(&method.definition,&mut env);
 let trace=if generator{parent}else{fresh(&modules[class.0].source,&format!("identity_trace_{}_{}",class.1,method_name))};let entry_receiver=fresh(&modules[class.0].source,&format!("identity_entry_receiver_{}_{}",class.1,method_name));let entry_arguments=fresh(&modules[class.0].source,&format!("identity_entry_arguments_{}_{}",class.1,method_name));let entry_fields=fresh(&modules[class.0].source,&format!("identity_entry_fields_{}_{}",class.1,method_name));let trace_entry=fresh(&modules[class.0].source,&format!("identity_trace_entry_{}_{}",class.1,method_name));
 let resource_profile=Resources::for_method(modules,owner,method);let resource_paths=resource_profile.path_names().clone();
 let mut lower=IdentityLower{modules,classes,roles,module:class.0,owner:Some(class),method:Some(method),root:None,env,heap:heap.clone(),receiver:Some(receiver.clone()),serial:0,imports:BTreeSet::new(),constructor:false,trace:trace.clone(),entry_receiver:Some(entry_receiver.clone()),entry_arguments:Some(entry_arguments.clone()),entry_fields:Some(entry_fields.clone()),trace_entry:trace_entry.clone(),resource_profile,resource_paths,callables:BTreeMap::new(),mutable_locals:method.arguments.iter().filter(|n|roles.arg(class,method_name,n).instance().is_none()).cloned().collect()};
 let mut lines=vec![];if let Some(decorator)=source_context_decorator(&modules[class.0],&method.definition){if modules.iter().any(|module|module.module_name=="contextlib"){return Err("E_SCOPE: original class context decorator is not the standard contextlib binding".into());}if !generator{return Err("E_SCOPE: original contextlib declaration does not own a generator body".into());}lines.push(format!("@{decorator}"));}lines.push(format!("{}def {symbol}({signature}):",if asynchronous{"async "}else{""}));if !generator{IdentityLower::line(&mut lines,1,&format!("{trace} = []"));}
 let arguments=method.arguments.iter().map(|a|format!("{}: {a}",quote(a))).collect::<Vec<_>>().join(", ");
 IdentityLower::line(&mut lines,1,&format!("{entry_receiver} = {receiver}"));IdentityLower::line(&mut lines,1,&format!("{entry_arguments} = {{{arguments}}}"));IdentityLower::line(&mut lines,1,&format!("{entry_fields} = {}",shared_resources::heap_primitive("shared_state",&[heap.clone(),entry_receiver.clone()])));
 IdentityLower::line(&mut lines,1,&format!("{trace_entry} = {{'class': {}, 'runtimeClass': {heap}[{entry_receiver}]['class'], 'method': {}, 'receiver': {entry_receiver}, 'arguments': {entry_arguments}, 'before': {entry_fields}, 'allocation': False, 'initializerBody': {}}}",quote(&class_tag(modules,class)),quote(method_name),if initializer{"True"}else{"False"}));
 if generator{repository_shared_async::finalize_generator_method(&mut lower,method,&mut lines)?;}else{lower.block(&method.definition["body"],1,&mut lines)?;IdentityLower::line(&mut lines,1,&lower.returned("None"));if asynchronous{repository_shared_async::append_method_adapter(&mut lines,&symbol,&heap,&receiver,method,modules[class.0].source.as_str());}}
 Ok(Lowered{module:class.0,symbol,source:lines.join("\n")+"\n",imports:lower.imports,heap,receiver:Some(receiver)})
}
fn forwarded_arguments(method:&Method)->Vec<String>{
 let args=&method.definition["args"];let mut result=args["posonlyargs"].as_array().into_iter().flatten().chain(args["args"].as_array().into_iter().flatten()).skip(1).filter_map(|a|a["arg"].as_str().map(str::to_owned)).collect::<Vec<_>>();
 if let Some(var)=args["vararg"]["arg"].as_str(){result.push(format!("*{var}"));}
 result.extend(args["kwonlyargs"].as_array().into_iter().flatten().filter_map(|a|a["arg"].as_str().map(|n|format!("{n}={n}"))));
 if let Some(var)=args["kwarg"]["arg"].as_str(){result.push(format!("**{var}"));}result
}
fn lower_constructor(modules:&[Module],classes:&BTreeMap<Key,Class>,roles:&Roles,class:&Key)->R<Lowered>{
 let owner=classes.get(class).ok_or("E_SCOPE: original constructor class unavailable")?;
 if roles.hierarchy.get(class).into_iter().flatten().any(|ancestor|classes.get(ancestor).is_some_and(|c|c.definition["body"].as_array().into_iter().flatten().any(|n|k(n)=="FunctionDef"&&matches!(n["name"].as_str(),Some("__new__"|"__getattribute__"|"__getattr__"|"__setattr__"|"__delattr__"|"__del__"))))){return Err("E_SCOPE: original inherited class overrides allocation/attribute/lifetime protocol".into());}
 let initializer=inheritance::method(&roles.hierarchy,classes,class,"__init__");let method=initializer.as_ref().map(|(_,m)|*m);
 if !generated_primitives_unshadowed(&modules[class.0],method.map(|m|&m.definition)){return Err("E_SCOPE: generated constructor primitive shadowed by original binding".into());}
 // The inherited initializer still owns its exact original signature. A
 // nonliteral default in another module cannot be re-bound by copying text.
 if let Some((declaring,m))=&initializer{if declaring.0!=class.0&&m.definition["args"]["defaults"].as_array().into_iter().flatten().chain(m.definition["args"]["kw_defaults"].as_array().into_iter().flatten().filter(|v|!v.is_null())).any(|v|literal(v).is_none()){return Err("E_SCOPE: inherited initializer default requires its defining-module value".into());}}
 let source=&modules[class.0].source;let heap=fresh(source,&format!("identity_constructor_heap_{}",class.1));let receiver=fresh(source,&format!("identity_allocated_receiver_{}",class.1));let trace=fresh(source,&format!("identity_constructor_trace_{}",class.1));let trace_entry=fresh(source,&format!("identity_constructor_entry_{}",class.1));let receipt=fresh(source,&format!("identity_initializer_receipt_{}",class.1));let error=fresh(source,&format!("identity_constructor_error_{}",class.1));
 let symbol=method_symbol(modules,class,"__init__");let rest=method.map(|m|m.signature.as_str()).unwrap_or("");let signature=if rest.is_empty(){heap.clone()}else{format!("{heap}, {rest}")};let mut lines=vec![format!("def {symbol}({signature}):")];let mut imports=BTreeSet::new();
 // The immutable literal class attributes inherit C3 precedence; each
 // allocated receiver still owns all subsequently assigned member state.
 let fields=inheritance::static_values(&roles.hierarchy,classes,class).iter().map(|(field,value)|format!("{}: ({value})",quote(field))).collect::<Vec<_>>().join(", ");
 IdentityLower::line(&mut lines,1,&format!("{trace} = []"));IdentityLower::line(&mut lines,1,&format!("{receiver} = len({heap})"));IdentityLower::line(&mut lines,1,&format!("{heap} = {heap} + [{{'class': {}, 'fields': {{{fields}}}}}]",quote(&class_tag(modules,class))));
 let arguments=method.map(|m|m.arguments.iter().map(|a|format!("{}: {a}",quote(a))).collect::<Vec<_>>().join(", ")).unwrap_or_default();let declaration=initializer.as_ref().map(|(declaring,_)|quote(&class_tag(modules,declaring))).unwrap_or_else(||quote("builtins.object"));
 IdentityLower::line(&mut lines,1,&format!("{trace_entry} = {{'class': {}, 'runtimeClass': {}, 'initializerDeclaration': {declaration}, 'method': '__init__', 'receiver': {receiver}, 'arguments': {{{arguments}}}, 'before': {}, 'allocation': True}}",quote(&class_tag(modules,class)),quote(&class_tag(modules,class)),shared_resources::heap_primitive("shared_state",&[heap.clone(),receiver.clone()])));
 if let Some((declaring,method))=initializer{
  let body=initializer_symbol(modules,&declaring);if declaring.0!=class.0{imports.insert((modules[declaring.0].module_name.clone(),body.clone()));}
  let mut args=vec![repository_shared_async::world_ref(&heap),receiver.clone()];args.extend(forwarded_arguments(method));
  IdentityLower::line(&mut lines,1,&format!("{receipt} = {body}({})",args.join(", ")));IdentityLower::line(&mut lines,1,&format!("{trace} = {trace} + {receipt}['trace']"));
  IdentityLower::line(&mut lines,1,&format!("if {receipt}.get('exception', None) is not None:"));IdentityLower::line(&mut lines,2,&format!("{error} = {{'$python-projected-exception-value': {receipt}['exception']}}"));IdentityLower::line(&mut lines,2,&format!("raise {error}"));
 }
 let provenance=format!("{{'kind':'original-root-method-result','class':{},'method':'__init__','receiver':{receiver}}}",quote(&class_tag(modules,class)));
 IdentityLower::line(&mut lines,1,&format!("return {}",shared_resources::heap_primitive("shared_return",&[heap.clone(),trace,receiver,provenance,trace_entry])));
 let _=owner;Ok(Lowered{module:class.0,symbol,source:lines.join("\n")+"\n",imports,heap,receiver:None})
}
fn lower_root(modules:&[Module],classes:&BTreeMap<Key,Class>,roles:&Roles,root:&Root)->R<Lowered>{
 if !generated_primitives_unshadowed(&modules[root.module],Some(&root.definition)){return Err("E_SCOPE: original root shadows a generated shared heap carrier primitive".into());}
 let heap=fresh(&modules[root.module].source,&format!("identity_root_heap_{}",root.name));let original_symbol=root_symbol(&modules[root.module],&root.name);let asynchronous=k(&root.definition)=="AsyncFunctionDef";let generator=repository_shared_async::generator_body(&root.definition);let symbol=if generator{repository_shared_async::adapter_symbol(&original_symbol)}else{original_symbol};let parent=repository_shared_async::parent_trace(&modules[root.module].source,&symbol);let mut formals=vec![heap.clone()];if generator{formals.push(parent.clone());}if !root.signature.is_empty(){formals.push(root.signature.clone());}let signature=formals.join(", ");
 let mut env=parameter_nodes(&root.definition).into_iter().filter_map(|a|{let arg=a["arg"].as_str()?;Some((arg.to_owned(),roles.root_arg(root.module,&root.name,arg)))}).collect::<BTreeMap<_,_>>();local_role_slots(&root.definition,&mut env);
 let trace=if generator{parent}else{fresh(&modules[root.module].source,&format!("identity_root_trace_{}",root.name))};let trace_entry=fresh(&modules[root.module].source,&format!("identity_root_trace_entry_{}",root.name));let resource_profile=Resources::for_root(modules,root.module,&root.definition,&root.arguments);let resource_paths=resource_profile.path_names().clone();
 let mut lower=IdentityLower{modules,classes,roles,module:root.module,owner:None,method:None,root:Some(root),env,heap:heap.clone(),receiver:None,serial:0,imports:BTreeSet::new(),constructor:false,trace:trace.clone(),entry_receiver:None,entry_arguments:None,entry_fields:None,trace_entry:trace_entry.clone(),resource_profile,resource_paths,callables:BTreeMap::new(),mutable_locals:root.arguments.iter().filter(|n|roles.root_arg(root.module,&root.name,n).instance().is_none()).cloned().collect()};let mut lines=vec![];if let Some(decorator)=source_context_decorator(&modules[root.module],&root.definition){if modules.iter().any(|module|module.module_name=="contextlib"){return Err("E_SCOPE: original helper context decorator is not the standard contextlib binding".into());}if !generator{return Err("E_SCOPE: original contextlib declaration does not own a generator body".into());}lines.push(format!("@{decorator}"));}lines.push(format!("{}def {symbol}({signature}):",if asynchronous{"async "}else{""}));if !generator{IdentityLower::line(&mut lines,1,&format!("{trace} = []"));IdentityLower::line(&mut lines,1,&format!("{trace_entry} = None"));}lower.block(&root.definition["body"],1,&mut lines)?;if !generator{IdentityLower::line(&mut lines,1,&lower.returned("None"));if asynchronous{repository_shared_async::append_root_adapter(&mut lines,&symbol,&heap,root,modules[root.module].source.as_str());}}Ok(Lowered{module:root.module,symbol,source:lines.join("\n")+"\n",imports:lower.imports,heap,receiver:None})
}
struct IdentityProtocol{snapshot:Value,methods:BTreeMap<(Key,String),Lowered>,roots:BTreeMap<(usize,String),Lowered>,blockers:Vec<Value>}
fn compile_protocol(snapshot:&Value,modules:&[Module],classes:&BTreeMap<Key,Class>,roles:&Roles,roots:&[Root],memory:u64,b:&mut Budget,c:&AtomicBool)->R<IdentityProtocol>{
 let mut methods=BTreeMap::new();let mut root_sources=BTreeMap::new();let mut initializer_bodies=vec![];let mut blockers=vec![];
 for (class,owner)in classes{halt(b,c)?;
  match lower_constructor(modules,classes,roles,class){Ok(lowered)=>{methods.insert((class.clone(),"__init__".into()),lowered);},Err(e)=>blockers.push(json!({"actualOriginalClass":class.1,"actualOriginalSourcePath":modules[class.0].path,"actualOriginalMethod":"__init__","actualSharedIdentityLoweringGap":e}))}
  for (m,method)in &owner.methods{halt(b,c)?;match lower_method(modules,classes,roles,class,method){Ok(lowered)=>{if m=="__init__"{initializer_bodies.push(lowered);}else{methods.insert((class.clone(),m.clone()),lowered);}},Err(e)=>blockers.push(json!({"actualOriginalClass":class.1,"actualOriginalSourcePath":modules[class.0].path,"actualOriginalMethod":m,"actualSharedIdentityLoweringGap":e}))}}
 }
 for root in roots{halt(b,c)?;match lower_root(modules,classes,roles,root){Ok(lowered)=>{root_sources.insert((root.module,root.name.clone()),lowered);},Err(e)=>blockers.push(json!({"actualOriginalRootFunction":root.name,"actualOriginalSourcePath":modules[root.module].path,"actualSharedIdentityLoweringGap":e}))}}
 let mut groups=BTreeMap::<usize,Vec<&Lowered>>::new();for lowered in methods.values().chain(root_sources.values()).chain(&initializer_bodies){groups.entry(lowered.module).or_default().push(lowered);}
 let mut revised=snapshot.clone();let mut retained=0u64;for (module,rows)in groups{
  let original=&modules[module];let mut bytes=original.source.clone();bytes.push_str("\n\n");let mut imports=BTreeSet::new();for row in &rows{imports.extend(row.imports.clone());}for (module,symbol)in imports{bytes.push_str(&format!("from {module} import {symbol}\n"));}
  for row in rows{bytes.push_str(&row.source);bytes.push('\n');}retained=retained.saturating_add(bytes.len() as u64);if retained>memory/3{return Err("E_RESOURCE: shared source identity overlay memory".into());}
  let file=revised["files"].as_array_mut().ok_or("E_SCOPE: original shared identity repository files")?.iter_mut().find(|f|f["path"]==original.path).ok_or("E_INTEGRITY: original shared identity module disappeared")?;file["source"]=json!(bytes);if file.get("sha256").is_some(){file["sha256"]=json!(sha(&bytes));}if let Some(row)=file.as_object_mut(){row.remove("syntax");row.remove("ast");}
 }
 revised["revision"]=json!(format!("isolated-original-shared-receiver-identity:{}",digest("control.repository.shared-object-identity",&json!({"methods":methods.values().map(|x|&x.symbol).collect::<Vec<_>>(),"roots":root_sources.values().map(|x|&x.symbol).collect::<Vec<_>>()}))?));
 revised["nativeSourceResourceOverlay"]=json!(true);
 Ok(IdentityProtocol{snapshot:revised,methods,roots:root_sources,blockers})
}
struct IdentityMethod{class:Key,name:String,entry:Value,program:Value,linked:Value,heap:String,receiver:Option<String>,args:Vec<String>,shapes:BTreeMap<String,Value>,defaults:BTreeMap<String,Value>,roles:BTreeMap<String,Role>,return_role:Role,state_contracts:Vec<Value>,source_contracts:Vec<Value>}
struct IdentityRoot{name:String,module:usize,entry:Value,program:Value,heap:String,args:Vec<String>,shapes:BTreeMap<String,Value>,defaults:BTreeMap<String,Value>,roles:BTreeMap<String,Role>}
fn actual_link(protocol:&IdentityProtocol,modules:&[Module],lowered:&Lowered,memory:u64,c:&AtomicBool)->R<Value>{let entry=json!({"language":"python","module":modules[lowered.module].module_name,"path":modules[lowered.module].path,"symbol":lowered.symbol});let linked=repository::import(&json!({"snapshot":protocol.snapshot,"entry":entry,"grant":{"memoryBytes":memory}}),c)?;if linked["state"]!="linked"{return Err("E_SCOPE: original shared identity source linkage incomplete".into());}analysis::pure_closed(&linked["program"])?;Ok(linked)}
fn link_protocol(protocol:&IdentityProtocol,modules:&[Module],classes:&BTreeMap<Key,Class>,roles:&Roles,roots:&[Root],objective:&str,memory:u64,b:&mut Budget,c:&AtomicBool)->R<(BTreeMap<(Key,String),IdentityMethod>,Vec<IdentityRoot>,Vec<Value>)>{
 let mut result=BTreeMap::new();let mut root_result=vec![];let mut blockers=vec![];
 for ((class,name),lowered)in &protocol.methods{halt(b,c)?;let owner=&classes[class];let declaration=if name=="__init__"{inheritance::method(&roles.hierarchy,classes,class,name)}else{owner.methods.get(name).map(|m|(class.clone(),m))};let method=declaration.as_ref().map(|(_,m)|*m);
  match actual_link(protocol,modules,lowered,memory,c){
   Ok(linked)=>{let args=method.map(|m|m.arguments.clone()).unwrap_or_default();let shapes=method.map(|m|m.shapes.clone()).unwrap_or_default();let defaults=method.map(|m|m.defaults.clone()).unwrap_or_default();let parameter_roles=args.iter().map(|a|(a.clone(),roles.arg(declaration.as_ref().map(|(k,_)|k).unwrap_or(class),name,a))).collect::<BTreeMap<_,_>>();
    let mut state_contracts=if let Some((declaring,m))=&declaration{if declaring==class{state_contracts::derive(objective,&modules[class.0],owner,m)?}else{vec![]}}else{vec![]};
    if let Some((declaring,m))=&declaration{if declaring==class{state_contracts.extend(super::repository_owned_resources::persistence_contracts(modules,owner,m,objective)?);}}
    // Raw numeric handles are not domain scalar data. Only independently
    // interpreted state relations over value members are admitted here.
    state_contracts.retain(|rule|rule["member"].as_str().is_some_and(|f|!roles.field(class,f).contains_identity()));
    let source_contracts=if let Some((declaring,m))=&declaration{if declaring==class{method_contracts(objective,&modules[class.0],owner,m)?}else{vec![]}}else{vec![]};let return_role=roles.result(class,name);
    let source_contracts=if name=="__init__"||return_role.contains_identity()||parameter_roles.values().any(Role::contains_identity){vec![]}else{source_contracts};
    result.insert((class.clone(),name.clone()),IdentityMethod{class:class.clone(),name:name.clone(),entry:linked["entry"].clone(),program:linked["program"].clone(),linked,heap:lowered.heap.clone(),receiver:lowered.receiver.clone(),args,shapes,defaults,roles:parameter_roles,return_role,state_contracts,source_contracts});
   },Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>blockers.push(json!({"actualOriginalClass":class.1,"actualOriginalMethod":name,"actualOriginalSourcePath":modules[class.0].path,"actualSharedIdentityLinkageGap":e}))
  }
 }
 for root in roots{let Some(lowered)=protocol.roots.get(&(root.module,root.name.clone()))else{continue;};halt(b,c)?;match actual_link(protocol,modules,lowered,memory,c){Ok(linked)=>{
  let parameter_roles=parameter_nodes(&root.definition).into_iter().filter_map(|r|{let arg=r["arg"].as_str()?;Some((arg.to_owned(),roles.root_arg(root.module,&root.name,arg)))}).collect();root_result.push(IdentityRoot{name:root.name.clone(),module:root.module,entry:linked["entry"].clone(),program:linked["program"].clone(),heap:lowered.heap.clone(),args:root.arguments.clone(),shapes:root.shapes.clone(),defaults:root.defaults.clone(),roles:parameter_roles});
 },Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>blockers.push(json!({"actualOriginalRootFunction":root.name,"actualOriginalSourcePath":modules[root.module].path,"actualSharedIdentityLinkageGap":e}))}}
 Ok((result,root_result,blockers))
}

fn class_tag(modules:&[Module],class:&Key)->String{format!("{}.{}",modules[class.0].module_name,class.1)}
fn handle_class(heap:&Value,handle:u64,modules:&[Module],classes:&BTreeMap<Key,Class>)->Option<Key>{let tag=heap.as_array()?.get(handle as usize)?["class"].as_str()?;let found=classes.keys().filter(|class|class_tag(modules,class)==tag).collect::<Vec<_>>();match found.as_slice(){[class]=>Some((*class).clone()),_=>None}}
fn object_fields(heap:&Value,handle:u64)->Option<&Value>{heap.as_array()?.get(handle as usize)?.get("fields").filter(|v|v.is_object())}
fn available_handles(heap:&Value,modules:&[Module],class:&Key)->Vec<Value>{let tag=class_tag(modules,class);heap.as_array().into_iter().flatten().enumerate().filter(|(_,r)|r["class"]==tag).map(|(i,_)|json!(i)).collect()}
fn subtype_handles(heap:&Value,modules:&[Module],class:&Key,h:&inheritance::Hierarchy)->Vec<Value>{let tags=h.keys().filter(|actual|inheritance::is_subclass(h,actual,class)).map(|k|class_tag(modules,k)).collect::<BTreeSet<_>>();heap.as_array().into_iter().flatten().enumerate().filter(|(_,r)|r["class"].as_str().is_some_and(|tag|tags.contains(tag))).map(|(i,_)|json!(i)).collect()}
fn role_values(role:&Role,heap:&Value,modules:&[Module],h:&inheritance::Hierarchy)->Option<Vec<Value>>{match role{
 Role::Instance(class)=>{let r=subtype_handles(heap,modules,class,h);(!r.is_empty()).then_some(r)},
 Role::OptionalInstance(class)=>{let mut r=vec![Value::Null];r.extend(subtype_handles(heap,modules,class,h));Some(r)},
 Role::ArrayOfInstances(class)=>{let h=subtype_handles(heap,modules,class,h);let mut out=vec![json!([])];for x in &h{out.push(json!([x]));out.push(json!([x,x]));}if h.len()>1{out.push(json!(h));out.push(json!(h.iter().rev().collect::<Vec<_>>()));}Some(out)},
 Role::DictionaryOfInstances(class)=>{let h=subtype_handles(heap,modules,class,h);let mut rows=vec![json!({})];for x in &h{rows.push(json!({"a":x}));rows.push(json!({"a":x,"b":x}));}if h.len()>1{rows.push(json!(h.iter().enumerate().map(|(i,v)|(format!("key_{i}"),v.clone())).collect::<BTreeMap<_,_>>()));}Some(rows)},
 Role::Conflict=>None,_=>Some(vec![])
}}
fn input_rows(args:&[String],shapes:&BTreeMap<String,Value>,defaults:&BTreeMap<String,Value>,roles:&BTreeMap<String,Role>,identity:&Value,heap:&Value,modules:&[Module],hierarchy:&inheritance::Hierarchy,limit:usize,memory:u64,fresh:bool,c:&AtomicBool)->R<Vec<Value>>{
 if limit==0{return Ok(vec![]);}let fields=args.iter().filter(|a|!roles.get(*a).is_some_and(Role::contains_identity)).map(|a|(a.clone(),shapes.get(a).cloned().unwrap_or_else(||json!({"kind":"any"})))).collect::<BTreeMap<_,_>>();let shape=json!({"kind":"record","fields":fields,"additional":false});
 let probes=repository_probes::probes(&shape,identity,&[],memory,c)?;let mut base=vec![];
 if fields.keys().all(|n|defaults.contains_key(n)){base.push(json!(fields.keys().map(|n|(n.clone(),defaults[n].clone())).collect::<BTreeMap<_,_>>()));}
 for row in probes.iter().filter(|r|if fresh{r["partition"]=="final-evaluation"||r["partition"]=="finite-domain-probe"}else{r["partition"]!="final-evaluation"}).take(limit){let x=row["input"].clone();if !base.contains(&x){base.push(x);}}
 if base.is_empty(){return Ok(vec![]);}let mut reference_domains=BTreeMap::new();for arg in args{let role=roles.get(arg).unwrap_or(&Role::Unknown);if role.contains_identity(){let Some(domain)=role_values(role,heap,modules,hierarchy)else{return Ok(vec![]);};if domain.is_empty(){return Ok(vec![]);}reference_domains.insert(arg.clone(),domain);}else if *role==Role::Conflict{return Ok(vec![]);}}
 for row in &mut base{for(arg,domain)in &reference_domains{row[arg]=domain[0].clone();}}
 let mut rows=vec![];let mut seen=BTreeSet::new();let add=|out:&mut Vec<Value>,seen:&mut BTreeSet<String>,value:Value|{if seen.insert(value.to_string()){out.push(value);}};
 // Generate alias and non-alias topology variations from existing live
 // handles before spending the remaining space on independent scalar input
 // variety. The first object ID is never invented as an arbitrary label.
 let first=base[0].clone();add(&mut rows,&mut seen,first.clone());
 for (arg,domain)in &reference_domains{for value in domain{let mut x=first.clone();x[arg]=value.clone();add(&mut rows,&mut seen,x);}}
 let domains=reference_domains.iter().collect::<Vec<_>>();for i in 0..domains.len(){for j in i+1..domains.len(){for a in domains[i].1{for z in domains[j].1{halt_ref(c)?;let mut row=first.clone();row[domains[i].0]=a.clone();row[domains[j].0]=z.clone();add(&mut rows,&mut seen,row);if rows.len()>=limit.saturating_mul(4){break;} }if rows.len()>=limit.saturating_mul(4){break;}}if rows.len()>=limit.saturating_mul(4){break;}}if rows.len()>=limit.saturating_mul(4){break;}}
 for x in base{add(&mut rows,&mut seen,x);}
 if fresh{rows.reverse();}rows.truncate(limit);Ok(rows)
}
fn halt_ref(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native shared identity argument topology".into())}else{Ok(())}}
fn method_input(method:&IdentityMethod,heap:&Value,receiver:Option<u64>,args:&Value)->Option<Value>{let mut fields=args.as_object()?.clone();fields.insert(method.heap.clone(),heap.clone());match(&method.receiver,receiver){(Some(name),Some(handle))=>{fields.insert(name.clone(),json!(handle));},(None,None)=>{},_=>return None};Some(Value::Object(fields))}
fn root_input(root:&IdentityRoot,heap:&Value,args:&Value)->Option<Value>{let mut fields=args.as_object()?.clone();fields.insert(root.heap.clone(),heap.clone());Some(Value::Object(fields))}
fn validate_heap(heap:&Value,prior:&Value,modules:&[Module],classes:&BTreeMap<Key,Class>,roles:&Roles)->bool{
 fn live_execution_identity(v:&Value)->bool{if v["schema"].as_str().is_some_and(|s|matches!(s,"asterion.native.source-coroutine/1"|"asterion.native.source-task/1"|"asterion.native.source-task-group/1"|"asterion.native.source-async-generator/1"|"asterion.native.source-generator/1"|"asterion.native.source-sync-iterator/1"|"asterion.native.source-context/1"|"asterion.native.source-async-context/1"|"asterion.native.source-closure/1"|"asterion.native.source-container/1")){return true;}match v{Value::Array(a)=>a.iter().any(live_execution_identity),Value::Object(o)=>o.values().any(live_execution_identity),_=>false}}
 if live_execution_identity(heap){return false;}
 let Some(rows)=heap.as_array()else{return false;};let Some(before)=prior.as_array()else{return false;};if rows.len()<before.len(){return false;}
 for(i,row)in rows.iter().enumerate(){if !row["fields"].is_object()||row["class"].as_str().is_none(){return false;}if i<before.len()&&row["class"]!=before[i]["class"]{return false;}
  if shared_resources::is_metadata(row){
   match row["class"].as_str(){
    Some(shared_resources::RESOURCE_TAG) if rows.iter().filter(|r|r["class"]==shared_resources::RESOURCE_TAG).count()==1&&row["fields"]["store"]["schema"]=="asterion.source-text-store/1"=>{},
    Some(shared_resources::ARRAY_TAG) if row["fields"]["value"].is_array()=>{},
    Some(shared_resources::RECORD_TAG) if row["fields"]["value"].is_object()=>{},
    _=>return false,
   };continue;
  }
  let Some(class)=handle_class(heap,i as u64,modules,classes)else{return false;};
  for(field,raw)in row["fields"].as_object().into_iter().flatten(){let Some(value)=shared_resources::contents(heap,raw)else{return false;};let role=roles.field(&class,field);let valid=|id:&Value,class:&Key|id.as_u64().and_then(|n|handle_class(heap,n,modules,classes)).is_some_and(|actual|roles.is_subclass(&actual,class));
   let okay=match role{Role::Instance(class)=>valid(value,&class),Role::OptionalInstance(class)=>value.is_null()||valid(value,&class),Role::ArrayOfInstances(class)=>value.as_array().is_some_and(|a|a.iter().all(|v|valid(v,&class))),Role::DictionaryOfInstances(class)=>value.as_object().is_some_and(|a|a.values().all(|v|valid(v,&class))),Role::Conflict=>false,_=>true};if !okay{return false;}
  }
 }true
}
fn heap_aliases(heap:&Value,modules:&[Module],classes:&BTreeMap<Key,Class>,roles:&Roles)->Value{
 let mut references=BTreeMap::<u64,Vec<Value>>::new();for(i,row)in heap.as_array().into_iter().flatten().enumerate(){let Some(class)=handle_class(heap,i as u64,modules,classes)else{continue;};for(field,raw)in row["fields"].as_object().into_iter().flatten(){let Some(v)=shared_resources::contents(heap,raw)else{continue;};let role=roles.field(&class,field);match role{
  Role::Instance(_)|Role::OptionalInstance(_)=>if let Some(id)=v.as_u64(){references.entry(id).or_default().push(json!({"receiver":i,"member":field}));},
  Role::ArrayOfInstances(_)=>for(j,x)in v.as_array().into_iter().flatten().enumerate(){if let Some(id)=x.as_u64(){references.entry(id).or_default().push(json!({"receiver":i,"member":field,"ordinal":j}));}},
  Role::DictionaryOfInstances(_)=>for(key,x)in v.as_object().into_iter().flatten(){if let Some(id)=x.as_u64(){references.entry(id).or_default().push(json!({"receiver":i,"member":field,"key":key}));}},
  _=>{}
 }}}
 json!(references.into_iter().map(|(handle,locations)|json!({"actualTargetInstanceIdentity":handle,"actualOriginalMemberReferenceLocations":locations,"actualSharedAlias":locations.len()>1})).collect::<Vec<_>>())
}
fn original_instance_count(heap:&Value)->usize{heap.as_array().into_iter().flatten().filter(|row|!shared_resources::is_metadata(row)).count()}
fn actual_affected_instances(before:&Value,after:&Value)->Vec<Value>{
 let a=before.as_array().map(Vec::as_slice).unwrap_or(&[]);let z=after.as_array().map(Vec::as_slice).unwrap_or(&[]);
 (0..a.len().max(z.len())).filter(|i|!a.get(*i).is_some_and(shared_resources::is_metadata)&&!z.get(*i).is_some_and(shared_resources::is_metadata)).filter_map(|i|{
  let old=shared_resources::member_fields(before,i as u64);let new=shared_resources::member_fields(after,i as u64);
  if old==new&&a.get(i)==z.get(i){None}else{Some(json!({"actualInstanceHandle":i,"before":a.get(i),"after":z.get(i),"actualProjectedMemberStateBefore":old,"actualProjectedMemberStateAfter":new,"actualInstanceAllocated":i>=a.len()}))}
 }).collect()
}
fn mutable_aliases(heap:&Value)->Value{
 let mut aliases=BTreeMap::<u64,Vec<Value>>::new();
 for(i,row)in heap.as_array().into_iter().flatten().enumerate(){if shared_resources::is_metadata(row){continue;}for(field,value)in row["fields"].as_object().into_iter().flatten(){if let Some(id)=shared_resources::marker(value){aliases.entry(id).or_default().push(json!({"receiver":i,"member":field}));}}}
 json!(aliases.into_iter().map(|(id,locations)|json!({"actualMutableContainerIdentity":id,"actualOriginalMemberLocations":locations,"actualSharedMutableAlias":locations.len()>1})).collect::<Vec<_>>())
}
fn return_evidence(role:&Role,value:&Value,heap:&Value,modules:&[Module],classes:&BTreeMap<Key,Class>,roles:&Roles)->Value{let valid=if let Some(class)=role.instance(){matches!(role,Role::OptionalInstance(_))&&value.is_null()||value.as_u64().and_then(|h|handle_class(heap,h,modules,classes)).is_some_and(|actual|roles.is_subclass(&actual,class))}else{true};json!({"actualOriginalSourceReturnRole":role.evidence(modules),"actualOriginalSourceReturnedValueOrReferenceHandle":value,"actualReturnedInstanceHandleValid":valid})}
#[derive(Clone,Default)]
struct IdentityStudy{initial:Vec<Value>,roots:Vec<Value>,transitions:Vec<Value>,pending:usize}
fn constructor_heaps(q:&Value,modules:&[Module],classes:&BTreeMap<Key,Class>,roles:&Roles,linked:&BTreeMap<(Key,String),IdentityMethod>,memory:u64,b:&mut Budget,c:&AtomicBool,fresh:bool)->R<Vec<Value>>{
 let per_class=q["grant"]["maxOwnedIdentityInstancesPerClass"].as_u64().unwrap_or(3) as usize;let total=q["grant"]["maxOwnedIdentityInitialHeaps"].as_u64().unwrap_or(12) as usize;let argument_limit=q["grant"]["maxOwnedIdentityConstructorArgumentTopologies"].as_u64().unwrap_or(4) as usize;
 let mut frontier=std::collections::VecDeque::from([json!({"heap":[],"constructorTrajectory":[]})]);let mut seen=BTreeSet::from(["[]".to_owned()]);let mut results=vec![];let mut steps=0usize;
 let constructor_order=linked.values().filter(|m|m.receiver.is_none()&&m.name=="__init__").collect::<Vec<_>>();
 while !frontier.is_empty(){let position=frontier.iter().enumerate().max_by_key(|(_,r)|{let heap=&r["heap"];let distinct=heap.as_array().into_iter().flatten().filter(|row|!shared_resources::is_metadata(row)).filter_map(|x|x["class"].as_str()).collect::<BTreeSet<_>>().len();let shared=heap_aliases(heap,modules,classes,roles).as_array().into_iter().flatten().filter(|x|x["actualSharedAlias"]==true).count();(distinct,shared,heap.as_array().map_or(0,Vec::len))}).map(|(i,_)|i).unwrap_or(0);let Some(row)=frontier.remove(position)else{break;};let heap=&row["heap"];if original_instance_count(heap)>0{results.push(row.clone());}
  if results.len()>=total{break;}
  for method in &constructor_order{
   if original_instance_count(heap)>=per_class.saturating_mul(classes.len())||available_handles(heap,modules,&method.class).len()>=per_class{continue;}
   let args=match input_rows(&method.args,&method.shapes,&method.defaults,&method.roles,&method.entry,heap,modules,&roles.hierarchy,argument_limit,memory/8,fresh,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};
   for args in args{match halt(b,c){Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")=>return Ok(results),Err(e)=>return Err(e)};steps+=1;
    let Some(input)=method_input(method,heap,None,&args)else{continue;};match b.run(&method.program,&input,c){
     Ok(actual)=>{let output=&actual["output"];let next=&output["heap"];let id=output["result"].as_u64();if !output["exception"].is_null()||!validate_heap(next,heap,modules,classes,roles)||id.and_then(|i|handle_class(next,i,modules,classes)).as_ref()!=Some(&method.class)||id!=Some(heap.as_array().map_or(0,Vec::len)as u64){continue;}
      if seen.insert(next.to_string()){let mut trajectory=row["constructorTrajectory"].as_array().cloned().unwrap_or_default();trajectory.push(json!({"actualOriginalClass":method.class.1,"actualOriginalSourceModule":modules[method.class.0].module_name,"actualOriginalMethod":"__init__","actualAllocatedInstanceHandle":id,"actualOriginalReceiverInstanceHandle":Value::Null,"actualOriginalConstructorArgs":args,"actualMethodArguments":args,"actualOriginalPreHeap":heap,"actualOriginalPostHeap":next,"actualOriginalMethodResult":id,"actualOriginalNativeSourceStateOperationSucceeded":true,"actualConstructorSourceReceipt":actual["receipt"],"actualOriginalIdentityInvocationTrace":output["trace"],"actualOriginalSourceReturnProvenance":output["returnProvenance"],"actualAliasedMemberReferencesAfterConstructor":heap_aliases(next,modules,classes,roles)}));frontier.push_back(json!({"heap":next,"constructorTrajectory":trajectory}));}
     },Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(results),_=>{}
    }
   }
  }
  b.memory(&json!({"actualReachableSharedHeaps":frontier,"actualInitialSharedHeaps":results}))?;
  if steps>=total.saturating_mul(argument_limit.max(1)).saturating_mul(classes.len().max(1)){break;}
 }
 // Breadth-first construction discovers smaller heaps first. Study richer
 // reachable alias topologies before simple single-object states.
 results.sort_by_key(|r|(std::cmp::Reverse(r["heap"].as_array().map_or(0,Vec::len)),std::cmp::Reverse(heap_aliases(&r["heap"],modules,classes,roles).as_array().into_iter().flatten().filter(|a|a["actualSharedAlias"]==true).count())));Ok(results)
}
fn class_has_resource_protocol(modules:&[Module],classes:&BTreeMap<Key,Class>,roles:&Roles,class:&Key)->bool{roles.hierarchy.get(class).into_iter().flatten().any(|owner|classes.get(owner).is_some_and(|c|super::repository_owned_resources::has_file_protocol(modules,c)))}
fn study_identity(q:&Value,objective:&str,modules:&[Module],classes:&BTreeMap<Key,Class>,roles:&Roles,linked:&BTreeMap<(Key,String),IdentityMethod>,roots:&[IdentityRoot],initial:Vec<Value>,memory:u64,b:&mut Budget,c:&AtomicBool,fresh:bool)->R<IdentityStudy>{
 let max=q["grant"]["maxOwnedIdentityProtocolTransitions"].as_u64().unwrap_or(96) as usize;let argument_limit=q["grant"]["maxOwnedIdentityMethodArgumentTopologies"].as_u64().unwrap_or(6) as usize;
 let mut result=IdentityStudy{initial,..IdentityStudy::default()};let mut frontier=std::collections::VecDeque::new();let mut seen=BTreeSet::new();for row in &result.initial{let heap=row["heap"].clone();if seen.insert(heap.to_string()){frontier.push_back(heap);}}let wanted=words(objective);
 // Actual source-authored root orchestration may independently allocate
 // several instances and pass aliases; it is not generated as a benchmark
 // family. Observe those exact source paths as well as native trajectories.
 for root in roots{let mut root_heaps=vec![json!([])];if root.roles.values().any(Role::contains_identity){root_heaps=result.initial.iter().map(|r|r["heap"].clone()).collect();}
  for heap in root_heaps{let args=match input_rows(&root.args,&root.shapes,&root.defaults,&root.roles,&root.entry,&heap,modules,&roles.hierarchy,argument_limit,memory/8,fresh,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};
   for args in args{match halt(b,c){Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")=>{result.pending=frontier.len();return Ok(result);},Err(e)=>return Err(e)}
    let Some(input)=root_input(root,&heap,&args)else{continue;};match b.run(&root.program,&input,c){Ok(v)if validate_heap(&v["output"]["heap"],&heap,modules,classes,roles)=>{let next=v["output"]["heap"].clone();let exception=&v["output"]["exception"];let succeeded=exception.is_null();result.roots.push(json!({"actualOriginalRootFunction":root.name,"actualOriginalSourcePath":modules[root.module].path,"actualOriginalRootArguments":args,"actualOriginalPreHeap":heap,"actualOriginalPostHeap":next,"actualOriginalSourceRootResult":v["output"]["result"],"actualOriginalSourceException":exception,"actualNativeSourceFailure":if succeeded{Value::Null}else{json!(format!("PYTHON_DECLARED_RAISE:{}",exception))},"actualNativeSourceExecutionReceipt":v["receipt"],"actualOriginalIdentityInvocationTrace":v["output"]["trace"],"actualOriginalSourceReturnProvenance":v["output"]["returnProvenance"],"actualOriginalSharedReferences":heap_aliases(&next,modules,classes,roles),"actualOriginalMutableCollectionAliasTopology":mutable_aliases(&next),"actualOriginalSourceNamespaceChanged":shared_resources::namespace(&heap)!=shared_resources::namespace(&next),"actualNativeOriginalRootOperationSucceeded":succeeded}));if seen.insert(next.to_string()){frontier.push_front(next);}},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)if e.starts_with("E_RESOURCE")=>{result.pending=frontier.len();return Ok(result);},Err(e)=>result.roots.push(json!({"actualOriginalRootFunction":root.name,"actualOriginalSourcePath":modules[root.module].path,"actualOriginalRootArguments":args,"actualOriginalPreHeap":heap,"actualNativeOriginalRootOperationSucceeded":false,"actualNativeSourceFailure":e})),_=>{}}
    if result.roots.len()>=max/3{break;}
   }if result.roots.len()>=max/3{break;}
  }if result.roots.len()>=max/3{break;}
 }
 let mut spent=0usize;
 let mut reopened=BTreeSet::new();
 let mut reopen_arguments=BTreeMap::<(Key,String),Value>::new();
 for row in result.initial.iter().flat_map(|r|r["constructorTrajectory"].as_array().into_iter().flatten()){
  if let Some(class)=resolved_class(row,modules,classes){if class_has_resource_protocol(modules,classes,roles,&class){let args=row["actualMethodArguments"].clone();reopen_arguments.insert((class,args.to_string()),args);}}
 }
 for row in &result.roots{for event in trace_cases(&row["actualOriginalIdentityInvocationTrace"],linked,modules){if event["actualOriginalConstructorIdentityAllocation"]==true{if let Some(class)=resolved_class(&event,modules,classes){if class_has_resource_protocol(modules,classes,roles,&class){let args=event["actualMethodArguments"].clone();reopen_arguments.insert((class,args.to_string()),args);}}}}}
 'outer:while let Some(heap)=frontier.pop_front(){
  // Reopen the exact original constructor from a separate receiver, but
  // keep the actual source-world files and directories. No copied state,
  // invented file fixtures, or access to the operating system is used.
  if let Some(store)=shared_resources::namespace(&heap).filter(|s|s["files"].as_object().is_some_and(|f|!f.is_empty())&&s["handles"].as_object().is_some_and(|h|h.is_empty())){
   for ((class,_),args) in &reopen_arguments{
    let key=json!([class.0,class.1,args,store["files"],store["directories"]]).to_string();if !reopened.insert(key){continue;}
    if spent>=max{frontier.push_front(heap.clone());break 'outer;}
    match halt(b,c){Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")=>{frontier.push_front(heap.clone());break 'outer;},Err(e)=>return Err(e)}
    let Some(method)=linked.get(&(class.clone(),"__init__".into()))else{continue;};let Some(input)=method_input(method,&heap,None,args)else{continue;};spent+=1;
    match b.run(&method.program,&input,c){
     Ok(actual)if actual["output"]["exception"].is_null()&&validate_heap(&actual["output"]["heap"],&heap,modules,classes,roles)=>{
      let out=&actual["output"];let next=out["heap"].clone();let Some(handle)=out["result"].as_u64()else{continue;};if (handle as usize)<heap.as_array().map_or(0,Vec::len)||handle_class(&next,handle,modules,classes).as_ref()!=Some(class){continue;}
      result.transitions.push(json!({"actualOriginalClass":class.1,"actualOriginalSourceModule":modules[class.0].module_name,"actualOriginalMethod":"__init__","actualOriginalReceiverInstanceHandle":Value::Null,"actualMethodArguments":args,"actualOriginalPreHeap":heap,"actualOriginalPostHeap":next,"actualAllocatedInstanceHandle":handle,"actualOriginalMethodResult":handle,"actualOriginalPostState":shared_resources::contract_fields(&next,handle),"actualReopenedFromPersistentNamespace":true,"actualOriginalSourceNamespaceBefore":store,"actualOriginalSourceNamespaceAfter":shared_resources::namespace(&next),"actualOriginalSourceNamespaceChanged":Some(store)!=shared_resources::namespace(&next),"actualNativeSourceExecutionReceipt":actual["receipt"],"actualOriginalIdentityInvocationTrace":out["trace"],"actualOriginalSourceReturnProvenance":out["returnProvenance"],"actualOriginalNativeSourceStateOperationSucceeded":true}));if seen.insert(next.to_string()){frontier.push_front(next);}
     },Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)if e.starts_with("E_RESOURCE")=>{frontier.push_front(heap.clone());break 'outer;},_=>{}
    }
   }
  }
  let mut order=vec![];for (i,_)in heap.as_array().into_iter().flatten().enumerate(){let Some(class)=handle_class(&heap,i as u64,modules,classes)else{continue;};for((owner,name),method)in linked{if method.receiver.is_none()||name.starts_with("__")||inheritance::method(&roles.hierarchy,classes,&class,name).is_none_or(|(declaring,_)|declaring!=*owner){continue;}let declaration=classes[owner].methods.get(name);let score=words(name).intersection(&wanted).count()+declaration.and_then(|m|m.docstring.as_deref()).map_or(0,|t|words(t).intersection(&wanted).count());order.push((std::cmp::Reverse(score),i as u64,owner.clone(),name.clone()));}}
  order.sort();if fresh{order.reverse();}
  for(_,handle,class,name)in order{let method=&linked[&(class.clone(),name.clone())];let args=match input_rows(&method.args,&method.shapes,&method.defaults,&method.roles,&method.entry,&heap,modules,&roles.hierarchy,argument_limit,memory/8,fresh,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};
   let Some(pre_state)=shared_resources::contract_fields(&heap,handle)else{continue;};let shape=json!({"kind":"record","fields":method.args.iter().map(|a|(a.clone(),method.shapes.get(a).cloned().unwrap_or_else(||json!({"kind":"any"})))).collect::<BTreeMap<_,_>>(),"additional":false});
   let args=if method.roles.values().any(Role::contains_identity){args}else{state_contracts::argument_witnesses(&method.state_contracts,&pre_state,&args,&shape,fresh)};
   for args in args{if spent>=max{frontier.push_front(heap);break 'outer;}match halt(b,c){Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")=>{frontier.push_front(heap);break 'outer;},Err(e)=>return Err(e)};spent+=1;
    let Some(input)=method_input(method,&heap,Some(handle),&args)else{continue;};match b.run(&method.program,&input,c){
     Ok(actual)if actual["output"]["exception"].is_null()&&validate_heap(&actual["output"]["heap"],&heap,modules,classes,roles)=>{let next=actual["output"]["heap"].clone();let Some(post_state)=shared_resources::contract_fields(&next,handle)else{continue;};let state_assessments={let projected=shared_resources::project(&next,&actual["output"]["result"],&mut BTreeSet::new()).ok_or("E_SCOPE: original return contains non-projectable collection cycle")?;state_contracts::assess_with_result(&method.state_contracts,&pre_state,&args,&post_state,&projected)};let projected_result=shared_resources::project(&next,&actual["output"]["result"],&mut BTreeSet::new()).ok_or("E_SCOPE: original return contains non-projectable collection cycle")?;let source_assessments=super::super::super::repository_probe_objective::assess(&method.source_contracts,&json!({"state":"observed-completion","input":contract_input(&pre_state,&args),"output":projected_result}));
      result.transitions.push(json!({"actualOriginalClass":class.1,"actualOriginalReceiverRuntimeClass":handle_class(&heap,handle,modules,classes).map(|k|class_tag(modules,&k)),"actualOriginalSourceModule":modules[class.0].module_name,"actualOriginalMethod":name,"actualOriginalReceiverInstanceHandle":handle,"actualMethodArguments":args,"actualOriginalPreHeap":heap,"actualOriginalPostHeap":next,"actualOriginalPreState":pre_state,"actualOriginalPostState":post_state,"actualOriginalMethodResult":projected_result,"actualOriginalRawReturnIdentity":actual["output"]["result"],"actualOriginalReturnRoleEvidence":return_evidence(&method.return_role,&actual["output"]["result"],&next,modules,classes,roles),"actualOriginalAffectedSharedInstances":actual_affected_instances(&heap,&next),"actualOriginalSharedAliasTopology":heap_aliases(&next,modules,classes,roles),"actualOriginalMutableCollectionAliasTopology":mutable_aliases(&next),"actualOriginalSourceNamespaceChanged":shared_resources::namespace(&heap)!=shared_resources::namespace(&next),"actualNativeSourceExecutionReceipt":actual["receipt"],"actualOriginalIdentityInvocationTrace":actual["output"]["trace"],"actualOriginalSourceReturnProvenance":actual["output"]["returnProvenance"],"actualOriginalSourceContractAssessments":source_assessments,"actualOriginalStateTransitionContractAssessments":state_assessments,"actualOriginalNativeSourceStateOperationSucceeded":true}));if next!=heap&&seen.insert(next.to_string()){frontier.push_back(next);}
     },Ok(actual)if !actual["output"]["exception"].is_null()&&validate_heap(&actual["output"]["heap"],&heap,modules,classes,roles)=>{
      let next=actual["output"]["heap"].clone();let exception=actual["output"]["exception"].clone();
      result.transitions.push(json!({"actualOriginalClass":class.1,"actualOriginalReceiverRuntimeClass":handle_class(&heap,handle,modules,classes).map(|k|class_tag(modules,&k)),"actualOriginalSourceModule":modules[class.0].module_name,"actualOriginalMethod":name,"actualOriginalReceiverInstanceHandle":handle,"actualMethodArguments":args,"actualOriginalPreHeap":heap,"actualOriginalPreState":pre_state,"actualOriginalPostHeap":next,"actualOriginalStateAtExceptionalUnwind":shared_resources::contract_fields(&next,handle),"actualOriginalSourceException":exception,"actualOriginalNativeSourceFailure":format!("PYTHON_DECLARED_RAISE:{}",exception),"actualOriginalNativeSourceStateOperationSucceeded":false,"actualOriginalIdentityInvocationTrace":actual["output"]["trace"],"actualNativeSourceExecutionReceipt":actual["receipt"]}));
      if next!=heap&&seen.insert(next.to_string()){frontier.push_back(next);}
     },Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)if e.starts_with("E_RESOURCE")=>{frontier.push_front(heap);break 'outer;},Err(e)=>result.transitions.push(json!({"actualOriginalClass":class.1,"actualOriginalReceiverRuntimeClass":handle_class(&heap,handle,modules,classes).map(|k|class_tag(modules,&k)),"actualOriginalSourceModule":modules[class.0].module_name,"actualOriginalMethod":name,"actualOriginalReceiverInstanceHandle":handle,"actualMethodArguments":args,"actualOriginalPreHeap":heap,"actualOriginalPreState":pre_state,"actualOriginalNativeSourceStateOperationSucceeded":false,"actualOriginalNativeSourceFailure":e})),_=>{}
    }
    if let Err(e)=b.memory(&json!({"actualNativeSharedIdentityFrontier":frontier,"actualNativeSharedIdentityTransitions":result.transitions})){if e.starts_with("E_RESOURCE"){frontier.push_front(heap);break 'outer;}return Err(e);}
   }
  }
 }
 result.pending=frontier.len();Ok(result)
}

fn trace_cases(trace:&Value,linked:&BTreeMap<(Key,String),IdentityMethod>,modules:&[Module])->Vec<Value>{
 let mut rows=vec![];for event in trace.as_array().into_iter().flatten(){let Some(tag)=event["class"].as_str()else{continue;};let Some(name)=event["method"].as_str()else{continue;};let Some(method)=linked.values().find(|m|m.name==name&&class_tag(modules,&m.class)==tag)else{continue;};let before=&event["before"];let after=&event["after"];let args=&event["arguments"];if !before.is_object()||!after.is_object()||!args.is_object(){continue;}
  let succeeded=event["exception"].is_null();
  let state_assessments=if succeeded&&event["allocation"]!=true{state_contracts::assess_with_result(&method.state_contracts,before,args,after,&event["result"])}else{vec![]};
  let source_assessments=super::super::super::repository_probe_objective::assess(&method.source_contracts,&if succeeded{json!({"state":"observed-completion","input":contract_input(before,args),"output":event["result"]})}else{json!({"state":"observed-noncompletion","input":contract_input(before,args),"blocker":{"detail":format!("PYTHON_DECLARED_RAISE:{}",event["exception"])}})});
  rows.push(json!({"actualOriginalClass":method.class.1,"actualOriginalSourceModule":modules[method.class.0].module_name,"actualOriginalMethod":name,"actualOriginalReceiverInstanceHandle":event["receiver"],"actualMethodArguments":args,"actualOriginalPreState":before,"actualOriginalPostState":after,"actualOriginalMethodResult":event["result"],"actualOriginalSourceContractAssessments":source_assessments,"actualOriginalStateTransitionContractAssessments":state_assessments, "actualOriginalNativeSourceStateOperationSucceeded":succeeded,"actualOriginalSourceException":event["exception"],"actualOriginalConstructorIdentityAllocation":name=="__init__"&&succeeded&&event["allocation"]==true,"actualOriginalReceiverRuntimeClass":event["runtimeClass"],"actualOriginalInitializerBody":event["initializerBody"]==true,"actualNestedOriginalSourceInvocationTrace":true}));
 }rows
}
fn collect_trace_cases(study:&IdentityStudy,linked:&BTreeMap<(Key,String),IdentityMethod>,modules:&[Module])->Vec<Value>{
 let mut result=vec![];let mut seen=BTreeSet::new();for row in study.roots.iter().chain(&study.transitions){for case in trace_cases(&row["actualOriginalIdentityInvocationTrace"],linked,modules){let key=json!([case["actualOriginalSourceModule"],case["actualOriginalClass"],case["actualOriginalMethod"],case["actualOriginalReceiverInstanceHandle"],case["actualMethodArguments"],case["actualOriginalPreState"],case["actualOriginalPostState"],case["actualOriginalMethodResult"]]).to_string();if seen.insert(key){result.push(case);}}}
 for row in &study.initial{for event in row["constructorTrajectory"].as_array().into_iter().flatten(){for case in trace_cases(&event["actualOriginalIdentityInvocationTrace"],linked,modules){let key=json!([case["actualOriginalSourceModule"],case["actualOriginalClass"],case["actualOriginalMethod"],case["actualOriginalReceiverInstanceHandle"],case["actualMethodArguments"],case["actualOriginalPreState"],case["actualOriginalPostState"],case["actualOriginalMethodResult"]]).to_string();if seen.insert(key){result.push(case);}}}}
 result
}
fn proposed_repairs(study:&IdentityStudy,linked:&BTreeMap<(Key,String),IdentityMethod>,modules:&[Module],classes:&BTreeMap<Key,Class>)->Vec<SourceEdit>{
 let traced=collect_trace_cases(study,linked,modules);let mut out=vec![];
 for (class,owner)in classes{let mut rows=traced.iter().filter(|r|r["actualOriginalClass"]==class.1&&r["actualOriginalSourceModule"]==modules[class.0].module_name).cloned().collect::<Vec<_>>();
  rows.extend(study.transitions.iter().filter(|r|r["actualOriginalClass"]==class.1&&r["actualOriginalSourceModule"]==modules[class.0].module_name&&r["actualOriginalNativeSourceStateOperationSucceeded"]==false).cloned());
  let direct=Study{initial:vec![],transitions:rows,pending:0};let qualified=linked.iter().filter(|((k,_),_)|k==class).map(|((_,m),l)|(m.clone(),LinkedMethod{original:m.clone(),entry:l.entry.clone(),linked:l.linked.clone(),program:l.program.clone(),argument_shape:json!({"kind":"record","fields":l.shapes}),source_contracts:l.source_contracts.clone(),state_contracts:l.state_contracts.clone()})).collect::<BTreeMap<_,_>>();
  // Reify only independently attributed contradictions witnessed by native
  // execution of actual original receiver operations. The exact original
  // member assignment sites remain the source patch authority.
  out.extend(repository_object_state_reify::candidates(owner,&modules[class.0],&qualified,&direct));
  out.extend(super::repository_owned_resources::persistence_candidates(owner,&modules[class.0],&qualified,&direct));
  out.extend(member_repairs(owner,&modules[class.0],&direct));
 }
 out
}
fn event_key(row:&Value)->String{json!([row["actualOriginalSourceModule"],row["actualOriginalClass"],row["actualOriginalMethod"],row["actualOriginalReceiverInstanceHandle"],row["actualMethodArguments"]]).to_string()}
fn resolved_class(row:&Value,modules:&[Module],classes:&BTreeMap<Key,Class>)->Option<Key>{let module=module_for(modules,row["actualOriginalSourceModule"].as_str()?)?;let class=(module,row["actualOriginalClass"].as_str()?.to_owned());classes.contains_key(&class).then_some(class)}
fn direct_return_member(class:&Class,method:&str)->Option<String>{let m=class.methods.get(method)?;let mut fields=BTreeSet::new();let mut other=false;walk(&m.definition["body"],&mut |n|{if k(n)=="Return"{if let Some(field)=attr(&n["value"],&m.receiver){fields.insert(field.to_owned());}else{other=true;}}});if other||fields.len()!=1{None}else{fields.pop_first()}}
fn known_return_repaired(old:&[Value],new:&[Value])->(bool,bool){let repaired=old.iter().any(|r|r["matched"]==false)&&old.iter().filter(|r|r["matched"]==false).all(|r|new.iter().any(|n|n["contractId"]==r["contractId"]&&n["matched"]==true));let regression=old.iter().filter(|r|r["matched"]==true).any(|r|!new.iter().any(|n|n["contractId"]==r["contractId"]&&n["matched"]==true));(repaired,regression)}
struct Difference{preserved:bool,improvements:usize,allowed:BTreeSet<(u64,String)>,allowed_resources:BTreeSet<String>,allowed_containers:BTreeSet<u64>,observations:Vec<Value>}
fn collect_container_refs(heap:&Value,value:&Value,found:&mut BTreeSet<u64>){
 if let Some(id)=shared_resources::marker(value){if found.insert(id){if let Some(contents)=shared_resources::contents(heap,value){collect_container_refs(heap,contents,found);}}return;}
 if let Some(rows)=value.as_array(){for row in rows{collect_container_refs(heap,row,found);}}
 if let Some(fields)=value.as_object(){for row in fields.values(){collect_container_refs(heap,row,found);}}
}
fn allowed_alias_change(prior:&Value,candidate:&Value,receiver:u64,field:&str,permitted:&BTreeSet<u64>)->bool{
 let mut old=BTreeSet::new();let mut new=BTreeSet::new();if let Some(v)=object_fields(prior,receiver).and_then(|r|r.get(field)){collect_container_refs(prior,v,&mut old);}if let Some(v)=object_fields(candidate,receiver).and_then(|r|r.get(field)){collect_container_refs(candidate,v,&mut new);}old==new&&old.iter().any(|id|permitted.contains(id))
}
fn namespace_difference(before:&Value,after:&Value,allowed:&BTreeSet<String>)->bool{
 if before==after{return true;}if allowed.is_empty(){return false;}
 let empty=json!({"schema":"asterion.source-text-store/1","files":{},"directories":["/"],"handles":{},"next":0});
 super::repository_owned_resources::unrelated_namespace_preserved(if before.is_null(){&empty}else{before},if after.is_null(){&empty}else{after},allowed)
}
fn compare_execution(prior:&Value,candidate:&Value,prior_linked:&BTreeMap<(Key,String),IdentityMethod>,new_linked:&BTreeMap<(Key,String),IdentityMethod>,modules:&[Module],classes:&BTreeMap<Key,Class>)->Difference{
 let old=trace_cases(&prior["trace"],prior_linked,modules);let new=trace_cases(&candidate["trace"],new_linked,modules);let mut matching=BTreeMap::<String,std::collections::VecDeque<&Value>>::new();for row in &new{matching.entry(event_key(row)).or_default().push_back(row);}
 let mut result=Difference{preserved:true,improvements:0,allowed:BTreeSet::new(),allowed_resources:BTreeSet::new(),allowed_containers:BTreeSet::new(),observations:vec![]};let mut pairs=vec![];
 for row in &old{let Some(candidate_row)=matching.get_mut(&event_key(row)).and_then(|r|r.pop_front())else{result.preserved=false;continue;};pairs.push((row,candidate_row));
  let Some(handle)=row["actualOriginalReceiverInstanceHandle"].as_u64()else{result.preserved=false;continue;};let old_contracts=row["actualOriginalStateTransitionContractAssessments"].as_array().map(Vec::as_slice).unwrap_or(&[]);let new_contracts=candidate_row["actualOriginalStateTransitionContractAssessments"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  for contract in old_contracts.iter().filter(|r|r["active"]==true&&r["matched"].is_boolean()){
   if contract["matched"]==true&&new_contracts.iter().any(|r|r["contractId"]==contract["contractId"]&&r["active"]==true&&r["matched"]==false){result.preserved=false;}
   if contract["matched"]==false&&new_contracts.iter().any(|r|r["contractId"]==contract["contractId"]&&r["matched"]==true){if let Some(member)=contract["member"].as_str(){if member==shared_resources::STORE{if let Some(path)=contract["actualResourcePath"].as_str(){result.allowed_resources.insert(path.into());result.improvements+=1;}else{result.preserved=false;}}else{result.allowed.insert((handle,member.to_owned()));result.improvements+=1;}}}
  }
  if new_contracts.iter().any(|r|r["active"]==true&&r["matched"]==false&&!old_contracts.iter().any(|o|o["contractId"]==r["contractId"]&&o["matched"]==false)){result.preserved=false;}
  let old_returns=row["actualOriginalSourceContractAssessments"].as_array().map(Vec::as_slice).unwrap_or(&[]);let new_returns=candidate_row["actualOriginalSourceContractAssessments"].as_array().map(Vec::as_slice).unwrap_or(&[]);let(fixed,regression)=known_return_repaired(old_returns,new_returns);if fixed{result.improvements+=1;}if regression{result.preserved=false;}
 }
 // New/removed source invocation paths are not silently treated as valid
 // merely because an aggregate output fits the original objective.
 if matching.values().any(|r|!r.is_empty()){result.preserved=false;}
 if prior["exception"]!=candidate["exception"]{result.preserved=false;}
 for (handle,field) in &result.allowed{for heap in [&prior["heap"],&candidate["heap"]]{if let Some(raw)=object_fields(heap,*handle).and_then(|r|r.get(field)){collect_container_refs(heap,raw,&mut result.allowed_containers);}}}
 for(old,new)in pairs{let Some(handle)=old["actualOriginalReceiverInstanceHandle"].as_u64()else{continue;};
  let changed=actual_member_changes(&old["actualOriginalPostState"],&new["actualOriginalPostState"]);let unchanged=changed.iter().all(|r|r["actualMember"].as_str().is_some_and(|field|if field==shared_resources::STORE{namespace_difference(&old["actualOriginalPostState"][field],&new["actualOriginalPostState"][field],&result.allowed_resources)}else{result.allowed.contains(&(handle,field.to_owned()))||allowed_alias_change(&prior["heap"],&candidate["heap"],handle,field,&result.allowed_containers)}));if !unchanged{result.preserved=false;}
  if old["actualOriginalSourceException"]!=new["actualOriginalSourceException"]{result.preserved=false;}
  let return_changed=old["actualOriginalMethodResult"]!=new["actualOriginalMethodResult"];
  let old_returns=old["actualOriginalSourceContractAssessments"].as_array().map(Vec::as_slice).unwrap_or(&[]);let new_returns=new["actualOriginalSourceContractAssessments"].as_array().map(Vec::as_slice).unwrap_or(&[]);let(return_fixed,_)=known_return_repaired(old_returns,new_returns);
  // If a corrected member is returned directly by original source, its
  // changed observable return is attributable to that same authorized
  // state difference, including a getter through another shared alias.
  let direct=resolved_class(old,modules,classes).and_then(|class|direct_return_member(&classes[&class],old["actualOriginalMethod"].as_str()?)).is_some_and(|member|(result.allowed.contains(&(handle,member.clone()))||allowed_alias_change(&prior["heap"],&candidate["heap"],handle,&member,&result.allowed_containers))&&old["actualOriginalPostState"].get(&member)==old.get("actualOriginalMethodResult")&&new["actualOriginalPostState"].get(&member)==new.get("actualOriginalMethodResult"));
  if return_changed&&!return_fixed&&!direct{result.preserved=false;}
  result.observations.push(json!({"actualOriginalInvocation":old,"actualCandidateInvocation":new,"actualAllowedSharedStateMemberDifferences":unchanged,"actualDirectOriginalReturnOfCorrectedSharedMember":direct,"actualReturnContractRepaired":return_fixed}));
 }
 let old_heap=prior["heap"].as_array();let new_heap=candidate["heap"].as_array();match(old_heap,new_heap){(Some(a),Some(z))if a.len()==z.len()=>for(i,(a,z))in a.iter().zip(z).enumerate(){
  if a["class"]!=z["class"]{result.preserved=false;continue;}
  if a["class"]==shared_resources::RESOURCE_TAG{if !namespace_difference(&a["fields"]["store"],&z["fields"]["store"],&result.allowed_resources){result.preserved=false;}continue;}
  if shared_resources::is_metadata(a){if a!=z&&!result.allowed_containers.contains(&(i as u64)){result.preserved=false;}continue;}
  if actual_member_changes(&a["fields"],&z["fields"]).iter().any(|r|r["actualMember"].as_str().is_none_or(|f|!result.allowed.contains(&(i as u64,f.to_owned())))){result.preserved=false;}
 },_=>result.preserved=false}
 let old_result=shared_resources::project(&prior["heap"],&prior["result"],&mut BTreeSet::new());let new_result=shared_resources::project(&candidate["heap"],&candidate["result"],&mut BTreeSet::new());
 if old_result.is_none()||new_result.is_none(){result.preserved=false;}
 if old_result!=new_result{
  // The top-level method's final trace event is its actual returned
  // value. For a root without an owned-method event at the return, there
  // is no license to invent an expected root result from a nested change.
  let before=&prior["returnProvenance"];let after=&candidate["returnProvenance"];
  let direct_member=before["kind"]=="original-direct-instance-member-result"&&after["kind"]==before["kind"]&&before["receiver"]==after["receiver"]&&before["field"]==after["field"]&&before["receiver"].as_u64().zip(before["field"].as_str()).is_some_and(|(handle,field)|(result.allowed.contains(&(handle,field.to_owned()))||allowed_alias_change(&prior["heap"],&candidate["heap"],handle,field,&result.allowed_containers))&&shared_resources::contract_fields(&prior["heap"],handle).and_then(|r|r.get(field).cloned())==old_result&&shared_resources::contract_fields(&candidate["heap"],handle).and_then(|r|r.get(field).cloned())==new_result);
  let direct_method=matches!(before["kind"].as_str(),Some("original-root-method-result"|"original-direct-instance-method-result"))&&after["kind"]==before["kind"]&&after["class"]==before["class"]&&after["method"]==before["method"]&&old.last().zip(new.last()).is_some_and(|(o,n)|o["actualOriginalMethod"]==before["method"]&&n["actualOriginalMethod"]==after["method"]&&Some(&o["actualOriginalMethodResult"])==old_result.as_ref()&&Some(&n["actualOriginalMethodResult"])==new_result.as_ref()&&result.observations.last().is_some_and(|r|r["actualDirectOriginalReturnOfCorrectedSharedMember"]==true||r["actualReturnContractRepaired"]==true));
  if !direct_member&&!direct_method{result.preserved=false;}
 }
 result
}
fn study_input(row:&Value,linked:&BTreeMap<(Key,String),IdentityMethod>,roots:&[IdentityRoot],modules:&[Module])->Option<(Value,Value)>{
 if let Some(name)=row["actualOriginalRootFunction"].as_str(){let root=roots.iter().find(|r|r.name==name&&row["actualOriginalSourcePath"].as_str()==Some(modules[r.module].path.as_str()))?;let args=&row["actualOriginalRootArguments"];return Some((root.program.clone(),root_input(root,&row["actualOriginalPreHeap"],args)?));}
 let module=module_for(modules,row["actualOriginalSourceModule"].as_str()?)?;let class=(module,row["actualOriginalClass"].as_str()?.to_owned());let name=row["actualOriginalMethod"].as_str()?;let method=linked.get(&(class,name.to_owned()))?;Some((method.program.clone(),method_input(method,&row["actualOriginalPreHeap"],row["actualOriginalReceiverInstanceHandle"].as_u64(),&row["actualMethodArguments"])?))
}
fn all_study_rows(study:&IdentityStudy)->Vec<&Value>{let mut out=vec![];let mut seen=BTreeSet::new();for row in study.initial.iter().flat_map(|r|r["constructorTrajectory"].as_array().into_iter().flatten()).chain(study.transitions.iter()).chain(study.roots.iter()){if seen.insert(study_key(row)){out.push(row);}}out}
fn study_output(row:&Value)->Value{json!({"heap":row["actualOriginalPostHeap"],"result":row.get("actualOriginalRawReturnIdentity").or_else(||row.get("actualOriginalMethodResult")).unwrap_or(&row["actualOriginalSourceRootResult"]),"trace":row["actualOriginalIdentityInvocationTrace"],"returnProvenance":row["actualOriginalSourceReturnProvenance"]})}
fn study_succeeded(row:&Value)->bool{row["actualOriginalNativeSourceStateOperationSucceeded"]==true||row["actualNativeOriginalRootOperationSucceeded"]==true}
fn study_key(row:&Value)->String{json!([row["actualOriginalSourcePath"],row["actualOriginalSourceModule"],row["actualOriginalClass"],row["actualOriginalMethod"],row["actualOriginalRootFunction"],row["actualOriginalReceiverInstanceHandle"],row["actualOriginalPreHeap"],row["actualMethodArguments"],row["actualOriginalRootArguments"]]).to_string()}
fn validate_identity_repair(q:&Value,objective:&str,original:&Value,old_modules:&[Module],old_classes:&BTreeMap<Key,Class>,old_linked:&BTreeMap<(Key,String),IdentityMethod>,old_roots:&[IdentityRoot],study:&IdentityStudy,edit:&SourceEdit,memory:u64,b:&mut Budget,c:&AtomicBool)->R<Option<Value>>{
 let transaction=joint_repair::Transaction{edits:vec![edit.clone()],reason:edit.reason.clone()};let revised=joint_repair::apply(original,&transaction)?;let modules=read_modules(&revised,memory,b,c)?;let classes=inventory(&modules,b,c)?;let roles=acquire_roles(&modules,&classes,b,c)?;let roots=root_inventory(&modules,&classes,&roles);let protocol=compile_protocol(&revised,&modules,&classes,&roles,&roots,memory,b,c)?;let(linked,root_linked,_)=link_protocol(&protocol,&modules,&classes,&roles,&roots,objective,memory/2,b,c)?;
 let mut observations=vec![];let mut improvements=0usize;let mut regressions=0usize;
 // Replay all previously observed top-level original calls through exact
 // candidate source. Every nested invocation exposes its actual receiver
 // and independently attributed state contracts, so alias effects are not
 // treated as changes to unrelated copied records.
 for row in all_study_rows(study){halt(b,c)?;let before=study_succeeded(row);let Some((program,input))=study_input(row,&linked,&root_linked,&modules)else{if before{regressions+=1;}continue;};
  match b.run(&program,&input,c){
   Ok(actual)if actual["output"]["exception"].is_null()&&validate_heap(&actual["output"]["heap"],&row["actualOriginalPreHeap"],&modules,&classes,&roles)=>{
    if before{let prior=study_output(row);let difference=compare_execution(&prior,&actual["output"],old_linked,&linked,&modules,&classes);if !difference.preserved{regressions+=1;}improvements+=difference.improvements;observations.push(json!({"actualOriginalCall":row,"actualReopenedCandidateHeapOutput":actual["output"],"actualCandidateExecutionReceipt":actual["receipt"],"actualIndependentSourceStateRelationsRepaired":difference.improvements,"actualEveryPreviouslyObservedUnrelatedIdentityPreserved":difference.preserved,"actualRepairedInvocationComparisons":difference.observations}));}
    else{let trace=trace_cases(&actual["output"]["trace"],&linked,&modules);if trace.iter().any(|r|r["actualOriginalSourceContractAssessments"].as_array().into_iter().flatten().any(|a|a["matched"]==false)||r["actualOriginalStateTransitionContractAssessments"].as_array().into_iter().flatten().any(|a|a["matched"]==false)){regressions+=1;}else{improvements+=1;}observations.push(json!({"actualOriginalCall":row,"actualReopenedCandidateHeapOutput":actual["output"],"actualCandidateExecutionReceipt":actual["receipt"],"actualPreviouslyFailedSourceInvocationReopened":true}));}
   },Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),_=>if before{regressions+=1;}
  }
 }
 if improvements==0||regressions>0{return Ok(None);}
 let mut fresh_budget=b.investigation_slice(2)?;let fresh_result=(||->R<IdentityStudy>{let initial=constructor_heaps(q,&modules,&classes,&roles,&linked,memory/2,&mut fresh_budget,c,true)?;study_identity(q,objective,&modules,&classes,&roles,&linked,&root_linked,initial,memory/2,&mut fresh_budget,c,true)})();b.settle_investigation(&fresh_budget)?;let fresh=fresh_result?;
 let fit=all_study_rows(study).into_iter().map(study_key).collect::<BTreeSet<_>>();let mut fresh_observations=vec![];let mut fresh_regressions=0usize;let mut fresh_improvements=0usize;
 for row in all_study_rows(&fresh){if fit.contains(&study_key(row)){continue;}halt(b,c)?;let Some((program,input))=study_input(row,old_linked,old_roots,old_modules)else{continue;};
  match b.run(&program,&input,c){Ok(actual)if study_succeeded(row)&&actual["output"]["exception"].is_null()=>{let difference=compare_execution(&actual["output"],&study_output(row),old_linked,&linked,&modules,&classes);if !difference.preserved{fresh_regressions+=1;}fresh_improvements+=difference.improvements;fresh_observations.push(json!({"actualIndependentCandidateReachableHeapInvocation":row,"actualOriginalExecutionAtFreshHeap":actual["output"],"actualOriginalSourceExecutionReceipt":actual["receipt"],"actualFreshSourceRelationsRepaired":difference.improvements,"actualSharedIdentityPreservation":difference.preserved}));},Ok(actual)if study_succeeded(row)&&!actual["output"]["exception"].is_null()=>{let trace=trace_cases(&row["actualOriginalIdentityInvocationTrace"],&linked,&modules);if trace.iter().any(|r|r["actualOriginalStateTransitionContractAssessments"].as_array().into_iter().flatten().any(|a|a["matched"]==false)||r["actualOriginalSourceContractAssessments"].as_array().into_iter().flatten().any(|a|a["matched"]==false)){fresh_regressions+=1;}else{fresh_improvements+=1;fresh_observations.push(json!({"actualIndependentCandidateReachableHeapInvocation":row,"actualOriginalSourceFailureAtFreshHeap":actual["output"]["exception"],"actualOriginalSourceExecutionReceipt":actual["receipt"]}));}},Ok(actual)if !study_succeeded(row)&&actual["output"]["exception"].is_null()=>fresh_regressions+=1,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(e)if study_succeeded(row)=>{let trace=trace_cases(&row["actualOriginalIdentityInvocationTrace"],&linked,&modules);if trace.iter().any(|r|r["actualOriginalStateTransitionContractAssessments"].as_array().into_iter().flatten().any(|a|a["matched"]==false)||r["actualOriginalSourceContractAssessments"].as_array().into_iter().flatten().any(|a|a["matched"]==false)){fresh_regressions+=1;}else{fresh_improvements+=1;}fresh_observations.push(json!({"actualIndependentCandidateReachableHeapInvocation":row,"actualOriginalSourceFailureAtFreshHeap":e}));},_=>{}}
 }
 let persistence_repair=edit.reason["actualIndependentStateRelation"]["operation"]=="source-json-persistence";
 if fresh_regressions>0||persistence_repair&&!fresh.transitions.iter().any(|r|r["actualReopenedFromPersistentNamespace"]==true&&study_succeeded(r)){return Ok(None);}let old=original["files"].as_array().into_iter().flatten().find(|r|r["path"]==edit.path).ok_or("E_SCOPE: original object identity source repair file")?;let new=revised["files"].as_array().into_iter().flatten().find(|r|r["path"]==edit.path).ok_or("E_SCOPE: candidate object identity source repair file")?;
 let transaction=json!({"path":edit.path,"beforeSha256":sha(old["source"].as_str().unwrap_or("")),"afterSha256":sha(new["source"].as_str().unwrap_or("")),"replacementSource":new["source"],"patch":{"startByte":edit.start,"endByte":edit.end,"before":edit.before,"after":edit.after},"actualExactOriginalSourceRepair":true,"actualReopenedSharedIdentityCandidate":true,"actualActivationAuthorized":false});
 let _=old_classes;
 Ok(Some(json!({"actualNativeSharedIdentitySourceRepair":edit.reason,"actualSourceRepairCandidateDigest":digest("control.repository.shared-identity-source-repair",&transaction)?,"actualSourceTransaction":transaction,"actualOriginalSourceBehaviorImprovementObservations":observations,"actualOriginalSharedIdentityContradictionsResolved":improvements,"actualOriginalSharedIdentityRegressions":regressions,"actualFreshProspectiveSourceTrajectoryObservations":fresh_observations,"actualFreshProspectiveSharedIdentityImprovements":fresh_improvements,"actualFreshProspectiveSharedIdentityRegressions":fresh_regressions,"actualFreshProspectiveSourceTrajectoryIndependentFromFitInputs":!fresh_observations.is_empty(),"actualHostCompilationEstablished":false,"actualOwnerIntentIndependentlyEstablished":false,"actualExistingAuthoredTestsOpened":false})))
}

fn qualifies(modules:&[Module],classes:&BTreeMap<Key,Class>,roles:&Roles,roots:&[Root])->bool{
 if classes.values().any(|class|class.methods.values().any(|method|k(&method.definition)=="AsyncFunctionDef"||repository_shared_async::generator_body(&method.definition))){return true;}
 if classes.values().any(|class|super::repository_owned_resources::has_file_protocol(modules,class)){return true;}
 if classes.values().any(|class|class.members.values().any(|member|member.shape.as_ref().is_some_and(|s|matches!(s["kind"].as_str(),Some("array"|"record"))))&&class.methods.values().any(|method|{let mut aliases=false;walk(&method.definition["body"],&mut |n|{if matches!(k(n),"Assign"|"AnnAssign")&&attr(&n["value"],&method.receiver).is_some(){aliases=true;}});aliases})){return true;}
 if roles.hierarchy.values().any(|order|order.len()>1){return true;}
 if roles.fields.values().chain(roles.args.values()).chain(roles.returns.values()).chain(roles.root_args.values()).chain(roles.root_returns.values()).any(Role::contains_identity){return true;}
 for root in roots{let mut constructors=0usize;let mut aliases=false;walk(&root.definition["body"],&mut |n|{if k(n)=="Call"&&resolve_ctor(modules,classes,root.module,&n["func"]).is_some(){constructors+=1;}
  if k(n)=="Assign"&&name(&n["value"]).is_some()&&n["targets"].as_array().is_some_and(|a|a.iter().any(|x|name(x).is_some())){aliases=true;}});
  if constructors>=2||constructors>=1&&aliases||parameter_nodes(&root.definition).iter().any(|a|class_role(modules,root.module,&a["annotation"]).contains_identity()){return true;}
 }false
}
fn candidate_signature(candidate:&Value)->R<String>{
 let mut earlier=candidate["actualOriginalSourceBehaviorImprovementObservations"].as_array().into_iter().flatten().map(|r|json!([study_key(&r["actualOriginalCall"]),r["actualReopenedCandidateHeapOutput"]["heap"],r["actualReopenedCandidateHeapOutput"]["result"]]).to_string()).collect::<Vec<_>>();earlier.sort();let mut fresh=candidate["actualFreshProspectiveSourceTrajectoryObservations"].as_array().into_iter().flatten().map(|r|{let row=&r["actualIndependentCandidateReachableHeapInvocation"];json!([study_key(row),row["actualOriginalPostHeap"],row["actualOriginalMethodResult"],row["actualOriginalSourceRootResult"]]).to_string()}).collect::<Vec<_>>();fresh.sort();digest("control.repository.shared-identity-observed-repair-equivalence",&json!({"earlier":earlier,"fresh":fresh}))
}
fn choose(candidates:&[Value])->R<Option<Value>>{if candidates.is_empty(){return Ok(None);}let signatures=candidates.iter().map(candidate_signature).collect::<R<BTreeSet<_>>>()?;if signatures.len()!=1{return Ok(None);}let mut rows=candidates.iter().collect::<Vec<_>>();rows.sort_by_key(|r|{let p=&r["actualSourceTransaction"]["patch"];let a=p["before"].as_str().unwrap_or("");let z=p["after"].as_str().unwrap_or("");(edit_distance(a,z),a.len(),z.len(),p["startByte"].as_u64().unwrap_or(u64::MAX))});let mut selected=(*rows[0]).clone();selected["actualObservationallyEquivalentSharedIdentitySourceAlternatives"]=json!(candidates.len());selected["actualGeneralSemanticEquivalenceProven"]=json!(false);Ok(Some(selected))}
pub(super) fn investigate(q:&Value,objective:&str,discovery:&Value,modules:&[Module],classes:&BTreeMap<Key,Class>,memory:u64,b:&mut Budget,c:&AtomicBool)->R<Option<Value>>{
 let roles=acquire_roles(modules,classes,b,c)?;let roots=root_inventory(modules,classes,&roles);if !qualifies(modules,classes,&roles,&roots){return Ok(None);}
 let snapshot=&q["snapshot"];let protocol=compile_protocol(snapshot,modules,classes,&roles,&roots,memory,b,c)?;let(linked,root_linked,link_blockers)=link_protocol(&protocol,modules,classes,&roles,&roots,objective,memory/2,b,c)?;
 let mut exploration=b.investigation_slice(if q["diagnoseOnly"]==true{1}else{3})?;
 let observation_result=(||->R<IdentityStudy>{let initial=constructor_heaps(q,modules,classes,&roles,&linked,memory/2,&mut exploration,c,false)?;study_identity(q,objective,modules,classes,&roles,&linked,&root_linked,initial,memory/2,&mut exploration,c,false)})();b.settle_investigation(&exploration)?;
 let mut unresolved=None;let observed=match observation_result{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{unresolved=Some(e);IdentityStudy::default()},Err(e)=>return Err(e)};
 let traced=collect_trace_cases(&observed,&linked,modules);let mut report=json!({"schema":"asterion.control.repository-shared-object-identity-investigation/1","state":"native-original-shared-receiver-identity-investigated","originalObjective":objective,"entryDiscovery":discovery,
 "actualOriginalIdentityRoleAcquisitionEvidence":roles.evidence,"actualOriginalSourceClassLinearization":roles.hierarchy.iter().map(|(class,order)|json!({"class":class_tag(modules,class),"actualC3MethodResolutionOrder":order.iter().map(|k|class_tag(modules,k)).collect::<Vec<_>>(),"originalSourcePath":modules[class.0].path})).collect::<Vec<_>>(),"actualOriginalClassIdentityMemberRoles":roles.fields.iter().map(|((class,field),role)|json!({"sourceModule":modules[class.0].module_name,"sourceClass":class.1,"member":field,"actualSourceIdentityRole":role.evidence(modules)})).collect::<Vec<_>>(),
 "actualOriginalMethodIdentityArgumentRoles":roles.args.iter().map(|((class,method,arg),role)|json!({"sourceModule":modules[class.0].module_name,"sourceClass":class.1,"method":method,"argument":arg,"actualSourceIdentityRole":role.evidence(modules)})).collect::<Vec<_>>(),
 "actualOriginalMethodIdentityReturnRoles":roles.returns.iter().map(|((class,method),role)|json!({"sourceModule":modules[class.0].module_name,"sourceClass":class.1,"method":method,"actualSourceIdentityRole":role.evidence(modules)})).collect::<Vec<_>>(),
 "actualOriginalSharedIdentityMethodBoundaries":linked.values().map(|m|json!({"sourceClass":m.class.1,"sourceModule":modules[m.class.0].module_name,"method":m.name,"actualExplicitSharedHeapInput":m.heap,"actualOriginalReceiverHandleInput":m.receiver,"actualOriginalSourceEntry":m.entry,"actualNativeOriginalProgramDigest":m.linked["programDigest"],"actualOriginalIndependentStateTransitionContracts":m.state_contracts})).collect::<Vec<_>>(),
 "actualOriginalSharedIdentityRootBoundaries":root_linked.iter().map(|r|json!({"sourcePath":modules[r.module].path,"root":r.name,"actualOriginalSourceEntry":r.entry,"actualExplicitSharedHeapInput":r.heap})).collect::<Vec<_>>(),
 "actualSourceSharedIdentityLoweringBlockers":protocol.blockers,"actualSourceSharedIdentityLinkageBlockers":link_blockers,
 "actualOriginalSourceConstructorHeapTrajectories":observed.initial,"actualOriginalNativeRootOrchestrations":observed.roots,"actualOriginalNativeInterleavedInstanceTransitions":observed.transitions,"actualOriginalNestedInvocationTransitionAssessments":traced,"actualPendingOriginalSharedIdentityFrontier":observed.pending,
 "actualSourceReferenceHandleIdentityReconstructionImplemented":true,"actualMultipleDistinctInstancesObserved":observed.initial.iter().any(|r|original_instance_count(&r["heap"])>1)||observed.roots.iter().any(|r|original_instance_count(&r["actualOriginalPostHeap"])>1),
 "actualOneInstanceReferencedFromMultipleSourceMemberLocationsObserved":observed.initial.iter().any(|r|heap_aliases(&r["heap"],modules,classes,&roles).as_array().into_iter().flatten().any(|a|a["actualSharedAlias"]==true))||observed.transitions.iter().any(|r|r["actualOriginalSharedAliasTopology"].as_array().into_iter().flatten().any(|a|a["actualSharedAlias"]==true)),
 "actualCooperativeSourceSharedWorldReferenceImplemented":true,"actualThreadLevelConcurrencyAndSynchronizationEstablished":false, "actualGeneralMutableCollectionContainerIdentityEstablished":observed.transitions.iter().any(|r|r["actualOriginalMutableCollectionAliasTopology"].as_array().into_iter().flatten().any(|a|a["actualSharedMutableAlias"]==true)),"actualSharedVirtualSourceNamespaceImplemented":true,"actualSourceResourceNamespaceTransitionsObserved":observed.transitions.iter().chain(&observed.roots).any(|r|r["actualOriginalSourceNamespaceChanged"]==true),"actualFreshOriginalResourceConstructorReopenObserved":observed.transitions.iter().any(|r|r["actualReopenedFromPersistentNamespace"]==true),"actualHostCompilationEstablished":false,"actualExistingAuthoredTestsOpened":false,"actualOriginalRepositoryModified":false,"actualOwnerIntentIndependentlyEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 if let Some(e)=unresolved{report["actualSharedIdentityExplorationResourceBoundary"]=json!(e);}
 if q["diagnoseOnly"]!=true{
  let mut edits=proposed_repairs(&observed,&linked,modules,classes);edits.sort_by_key(|e|(std::cmp::Reverse(e.reason["actualStateRelationContradictionsObserved"].as_u64().unwrap_or(0)),edit_distance(&e.before,&e.after),e.start));let count=edits.len();let mut seen=BTreeSet::new();let mut candidates=vec![];
  for (i,edit)in edits.into_iter().enumerate(){if !seen.insert((edit.path.clone(),edit.start,edit.end,edit.after.clone())){continue;}let mut child=match b.investigation_slice(if i+1<count{2}else{1}){Ok(v)=>v,Err(e)=>{report["actualSharedIdentityRepairResourceBoundary"]=json!(e);break;}};
   let result=validate_identity_repair(q,objective,snapshot,modules,classes,&linked,&root_linked,&observed,&edit,memory/2,&mut child,c);b.settle_investigation(&child)?;
   match result{Ok(Some(v))=>candidates.push(v),Ok(None)=>{},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)if e.starts_with("E_RESOURCE")=>report["actualSharedIdentityRepairResourceBoundary"]=json!(e),Err(e)=>report["actualSharedIdentityLastRejectedSourceRepair"]=json!(e)}
  }
  report["actualOriginalSharedIdentityRepairHypotheses"]=json!(count);report["actualNativeSharedIdentitySourceRepairCandidates"]=json!(candidates);
  if let Some(candidate)=choose(&candidates)?{report["state"]="native-frozen-original-owned-object-source-repair-candidate".into();report["actualNativeObjectSourceRepairCandidate"]=candidate;}
 }
 report["receipt"]=b.receipt();Ok(Some(report))
}
