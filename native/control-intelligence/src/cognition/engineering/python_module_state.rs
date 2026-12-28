//! Exact repository source module bindings remain live execution-local
//! identities. The compiler never treats a global variable as a repeated
//! literal prediction or allocates an ambient host namespace.
use super::*;
const MARKER:&str="_asterionSourceModuleBinding";
pub(super) fn marked(node:&Value)->bool{node.get(MARKER).is_some()}
pub(super) fn dynamic_defaults(definition:&Value)->bool{
 fn walk(node:&Value)->bool{if marked(node){return true;}match node{Value::Array(a)=>a.iter().any(walk),Value::Object(o)=>o.values().any(walk),_=>false}}
 ["defaults","kw_defaults"].iter().any(|field|definition["args"][*field].as_array().into_iter().flatten().any(|value|!value.is_null()&&!ellipsis(value)&&(walk(value)||literal_default(value).is_err())))
}
impl Compiler<'_>{
 fn module_identity(&self,node:&Value)->Result<String,String>{
  if !self.original_repository_link||!self.mutable_source_values||self.virtual_source_overlay{return Err("E_SCOPE: original module state requires native repository linkage with live source value identities".into());}
  let marker=node.get(MARKER).ok_or("E_SCOPE: source module name lacks original binding authority")?;let identity=marker["qualifiedBinding"].as_str().ok_or("E_TYPE: original source module binding")?;let module=marker["module"].as_str().ok_or("E_TYPE: original source module identity")?;let symbol=marker["symbol"].as_str().ok_or("E_TYPE: original source module symbol")?;
  let expected=format!("_asterion_link_{}_{}",&raw_digest(module)[..20],symbol);
  if identity!=expected||node["id"]!=identity||marker["actualOriginalSourceBinding"]!=true||!self.module_binding_ids.contains(identity){return Err("E_INTEGRITY: source module binding identity changed".into());}Ok(identity.into())
 }
 pub(super) fn module_read(&self,node:&Value)->Result<Value,String>{Ok(json!({"op":"source.cell.module-read","identity":self.module_identity(node)?}))}
 pub(super) fn module_write(&self,node:&Value,value:Value)->Result<Value,String>{Ok(json!({"op":"source.cell.module-write","identity":self.module_identity(node)?,"value":value}))}
 pub(super) fn module_delete(&self,node:&Value)->Result<Value,String>{Ok(json!({"op":"source.cell.module-delete","identity":self.module_identity(node)?}))}
 pub(super) fn module_global_declaration(&self,node:&Value)->Result<(),String>{if !self.original_repository_link||node["_asterionSourceGlobalsResolved"]!=true||!self.mutable_source_values{return Err("E_SCOPE: original module-global declaration lacks actual source namespace authority".into());}Ok(())}
 pub(super) fn compile_module_initialization(&mut self,request:&Value)->Result<Vec<Value>,String>{
  let Some(events)=request["sourceModuleInitialization"].as_array()else{return self.initialize_original_decorators(request);};
  if events.is_empty(){return self.initialize_original_decorators(request);}
  if !self.original_repository_link||self.virtual_source_overlay{return Err("E_SCOPE: original module initialization requires isolated native source repository binding".into());}
  let mut result=vec![];let mut decorated=BTreeSet::new();
  for event in events{match event["kind"].as_str(){
   Some("statement")=>{let statements=event["statements"].as_array().ok_or("E_SYNTAX: original source module initialization statements")?;let body=self.owned_function_body(statements,Scope::new())?;let(b,_)=self.expression_once(body);result.push(b);},
   Some("definition")=>{let id=event["symbol"].as_str().ok_or("E_TYPE: source definition initialization identity")?;if let Some(binding)=self.initialize_original_callable(id)?{result.push(binding);decorated.insert(id.to_owned());}},
   _=>return Err("E_TYPE: original source module initialization event".into()),
  }}
  // Every reached definition-time callable with dynamic defaults or
  // decorators must occur at an actual original declaration site.
  for (id,definition) in self.definitions{if (self.module_initialization||super::python_runtime_closures::memoized_definition(definition))&&!decorated.contains(id){return Err("E_SCOPE: reached source callable initialization lacks actual declaration site".into());}}
  Ok(result)
 }
}
