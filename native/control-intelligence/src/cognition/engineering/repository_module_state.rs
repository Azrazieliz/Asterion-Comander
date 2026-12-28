//! Source module state is reconstructed from actual original declarations,
//! assignments and import edges. Ordinary bindings are not substituted by a
//! repeated literal, and from-import captures differ from live module slots.
use super::*;
const MARKER:&str="_asterionSourceModuleBinding";
pub(super) fn marked(node:&Value)->bool{node.get(MARKER).is_some()}
fn named_binding(node:&Value,module:&str,symbol:&str,context:&str)->Value{
 let identity=qualified(module,symbol);let mut result=json!({"_type":"Name","id":identity,"ctx":{"_type":context},MARKER:{"module":module,"symbol":symbol,"qualifiedBinding":identity,"actualOriginalSourceBinding":true}});
 for key in ["lineno","end_lineno","col_offset","end_col_offset"]{if let Some(value)=node.get(key){result[key]=value.clone();}}result
}
pub(super) fn resolved_binding(node:&Value,resolved:&ResolvedSymbol)->Value{
 let (module,symbol)=resolved.route.first().unwrap_or_else(||unreachable!("source module route is nonempty"));named_binding(node,module,symbol,node["ctx"]["_type"].as_str().unwrap_or("Load"))
}
fn global_names(v:&Value,out:&mut BTreeSet<String>,lexical_only:bool){
 if lexical_only&&matches!(kind(v),"FunctionDef"|"AsyncFunctionDef"|"Lambda"|"ClassDef"){return;}
 if kind(v)=="Global"{out.extend(v["names"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));return;}
 match v{Value::Array(a)=>for n in a{global_names(n,out,lexical_only)},Value::Object(o)=>for n in o.values(){global_names(n,out,lexical_only)},_=>{}}
}
/// Static string-set membership remains on its original exact immutable
/// projection. Every other module value has a runtime declaration slot;
/// repeated writes and explicitly global function writes demand the live
/// representation even in contexts that previously inlined literals.
pub(super) fn inventory(body:&[Value])->(BTreeSet<String>,BTreeSet<String>){
 let mut states=BTreeSet::new();let mut dynamic=BTreeSet::new();let mut counts=BTreeMap::<String,usize>::new();
 for(site,row)in body.iter().enumerate(){if matches!(kind(row),"FunctionDef"|"AsyncFunctionDef"|"ClassDef"|"Import"|"ImportFrom"){continue;}
  let mut names=vec![];module_bindings(row,&mut names);
  for name in names{let set=kind(row)=="Assign"&&kind(&row["value"])=="Set"&&body.iter().enumerate().all(|(other,n)|other==site||static_set_uses(n,&name,false));if set{continue;}
   states.insert(name.clone());let count=counts.entry(name.clone()).or_default();*count+=1;
   let simple=kind(row)=="Assign"&&row["targets"].as_array().is_some_and(|a|a.len()==1&&kind(&a[0])=="Name")&&(immutable_literal(&row["value"])||source_name(&row["value"]).is_some());
   if !simple||*count>1{dynamic.insert(name);}
  }
 }
 let mut globals=BTreeSet::new();for row in body{global_names(row,&mut globals,false);}states.extend(globals.iter().cloned());dynamic.extend(globals);(states,dynamic)
}
pub(super) fn mark_function_globals(linker:&mut Linker<'_,'_>,module:&str,function:&mut Value)->Result<(),String>{
 let mut globals=BTreeSet::new();global_names(&function["body"],&mut globals,true);if globals.is_empty(){return Ok(());}
 if !linker.module_state_enabled{return Err("E_SCOPE: original module-global mutation needs the native module namespace route".into());}
 fn unsupported_global_declaration(node:&Value,names:&BTreeSet<String>)->bool{if matches!(kind(node),"FunctionDef"|"AsyncFunctionDef"|"ClassDef"){return node["name"].as_str().is_some_and(|n|names.contains(n));}if kind(node)=="Lambda"{return false;}if kind(node)=="ExceptHandler"&&node["name"].as_str().is_some_and(|n|names.contains(n)){return true;}match node{Value::Array(a)=>a.iter().any(|v|unsupported_global_declaration(v,names)),Value::Object(o)=>o.values().any(|v|unsupported_global_declaration(v,names)),_=>false}}
 if unsupported_global_declaration(&function["body"],&globals){return Err("E_SCOPE: original global exception or callable declaration requires temporal global binding of that source value".into());}
 for name in &globals{let bindings=linker.units[module].bindings(module,linker.cancel)?;if bindings.functions.contains_key(name)||bindings.classes.contains_key(name)||bindings.modules.contains_key(name)||bindings.unaliased_modules.contains_key(name){return Err("E_SCOPE: source global rebinding of callable/class/module identity is not yet a represented declaration".into());}linker.module_bindings.insert((module.into(),name.clone()));linker.used_modules.insert(module.into());}
 fn walk(node:&mut Value,module:&str,names:&BTreeSet<String>){
  if matches!(kind(node),"FunctionDef"|"AsyncFunctionDef"|"Lambda"|"ClassDef"){return;}
  if kind(node)=="Global"{node["_asterionSourceGlobalsResolved"]=json!(true);if let Some(items)=node["names"].as_array_mut(){for item in items{if let Some(name)=item.as_str(){if names.contains(name){*item=json!(qualified(module,name));}}}}return;}
  // Comprehension targets are a separate lexical frame; do not capture
  // a module name merely because the same spelling is iterated locally.
  if matches!(kind(node),"ListComp"|"DictComp"|"SetComp"|"GeneratorExp"){
   let mut remaining=names.clone();if let Some(clauses)=node["generators"].as_array_mut(){for clause in clauses{walk(&mut clause["iter"],module,&remaining);let mut targets=BTreeSet::new();add_target(&clause["target"],&mut targets);remaining.retain(|name|!targets.contains(name));walk(&mut clause["ifs"],module,&remaining);}}
   for field in ["elt","key","value"]{if let Some(v)=node.get_mut(field){walk(v,module,&remaining);}}return;
  }
  if kind(node)=="Name"&&node["id"].as_str().is_some_and(|n|names.contains(n)){let symbol=node["id"].as_str().unwrap().to_owned();let context=node["ctx"]["_type"].as_str().unwrap_or("Load").to_owned();*node=named_binding(node,module,&symbol,&context);return;}
  match node{Value::Array(a)=>for n in a{walk(n,module,names)},Value::Object(o)=>for n in o.values_mut(){walk(n,module,names)},_=>{}}
 }
 walk(&mut function["body"],module,&globals);Ok(())
}
fn mark_module_targets(node:&mut Value,module:&str,owned:&BTreeSet<String>)->Result<(),String>{
 if matches!(kind(node),"FunctionDef"|"AsyncFunctionDef"|"ClassDef"){return Err("E_SCOPE: dynamic module declaration inside initialization control requires distinct temporal callable identities".into());}
 if matches!(kind(node),"Lambda"|"ListComp"|"DictComp"|"SetComp"|"GeneratorExp"){return Ok(());}
 if kind(node)=="Global"{node["_asterionSourceGlobalsResolved"]=json!(true);return Ok(());}
 if kind(node)=="Name"&&matches!(node["ctx"]["_type"].as_str(),Some("Store"|"Del")){
  let symbol=node["id"].as_str().ok_or("E_SYNTAX: module binding target")?.to_owned();if !owned.contains(&symbol){return Err(format!("E_SCOPE: source module assignment target {symbol} lacks runtime slot authority"));}
  let context=node["ctx"]["_type"].as_str().unwrap().to_owned();*node=named_binding(node,module,&symbol,&context);return Ok(());
 }
 match node{Value::Array(a)=>for n in a{mark_module_targets(n,module,owned)?;},Value::Object(o)=>for n in o.values_mut(){mark_module_targets(n,module,owned)?;},_=>{}}Ok(())
}
fn imported_main_guard(row:&Value,module:&str)->bool{
 if module=="__main__"||kind(row)!="If"{return false;}let test=&row["test"];if kind(test)!="Compare"||test["ops"].as_array().is_none_or(|a|a.len()!=1||kind(&a[0])!="Eq")||test["comparators"].as_array().is_none_or(|a|a.len()!=1){return false;}
 let a=&test["left"];let z=&test["comparators"][0];(source_name(a)==Some("__name__")&&kind(z)=="Constant"&&z["value"]=="__main__")||(source_name(z)==Some("__name__")&&kind(a)=="Constant"&&a["value"]=="__main__")
}
fn touches_owned(v:&Value,owned:&BTreeSet<String>)->bool{
 if matches!(kind(v),"FunctionDef"|"AsyncFunctionDef"|"ClassDef"){return false;}
 if kind(v)=="Name"&&v["id"].as_str().is_some_and(|n|owned.contains(n)){return true;}
 match v{Value::Array(a)=>a.iter().any(|v|touches_owned(v,owned)),Value::Object(o)=>o.values().any(|v|touches_owned(v,owned)),_=>false}
}
/// Recognize actual source-owned execution in module initialization, even
/// when its return is discarded. External initializers are not fabricated;
/// they enter the slice when an admitted live binding actually needs them.
fn source_call(v:&Value,module:&str,units:&BTreeMap<String,Unit>,cancel:&AtomicBool)->bool{
 if matches!(kind(v),"FunctionDef"|"AsyncFunctionDef"|"ClassDef"|"Lambda"){return false;}
 if kind(v)=="Call"{
  let func=&v["func"];
  if let Ok(bindings)=units[module].bindings(module,cancel){
   let target=if let Some(name)=source_name(func){Some((module.to_owned(),name.to_owned()))}else if let Some((root,parts))=attribute_path(func){
     if parts.len()==1{bindings.modules.get(root).map(|target|(target.clone(),parts[0].to_owned())).or_else(||bindings.unaliased_modules.get(root).and_then(|imports|imports.iter().find(|m|m.as_str()==root)).map(|target|(target.clone(),parts[0].to_owned())))}else{None}
    }else{None};
   if let Some((target,name))=target{if resolve_symbol_mode(units,&target,&name,cancel,false).is_ok_and(|r|!r.constant){return true;}}
  }
 }
 match v{Value::Array(a)=>a.iter().any(|v|source_call(v,module,units,cancel)),Value::Object(o)=>o.values().any(|v|source_call(v,module,units,cancel)),_=>false}
}
impl Linker<'_,'_>{
 pub(super) fn required_module_names(&self,module:&str)->BTreeSet<String>{self.module_bindings.iter().filter(|(m,_)|m==module).map(|(_,n)|n.clone()).collect()}
 pub(super) fn module_state_pending(&self,module:&str)->bool{
  let required=self.required_module_names(module);self.prepared_module_required.get(module).is_none_or(|prior|!required.is_subset(prior))||!self.module_bindings.is_empty()&&!self.prepared_global_activation.contains(module)
 }
 pub(super) fn prepare_module_state(&mut self,module:&str)->Result<(),String>{
  if !self.module_state_enabled||!self.module_state_pending(module){return Ok(());}
  let units=self.units;let unit=&units[module];let bindings=unit.bindings(module,self.cancel)?;let mut owned=self.required_module_names(module);
  let syntax=if let Some(syntax)=unit.syntax{syntax}else{unit.native_syntax.get().ok_or("E_INTEGRITY: original module initialization syntax unavailable")?.as_ref().map_err(Clone::clone)?};
  let mut body=syntax["body"].as_array().ok_or("E_SYNTAX: original module initialization body")?.clone();if !bindings.declarations.contains("__name__"){for row in &mut body{if imported_main_guard(row,module){row["test"]=json!({"_type":"Constant","value":false});row["body"]=json!([]);}}}
  let active=!self.module_bindings.is_empty();let mut selected=BTreeSet::<usize>::new();
  // Backward-close the original module statements over the live slots.
  // Source calls are included when the module participates in a live
  // initialization, because they can mutate an imported/shared variable.
  loop{let before=owned.len();for(site,row)in body.iter().enumerate(){
   if matches!(kind(row),"Import"|"ImportFrom"|"FunctionDef"|"AsyncFunctionDef"|"ClassDef"|"Pass"){continue;}
   if kind(row)=="Expr"&&kind(&row["value"])=="Constant"&&row["value"]["value"].is_string(){continue;}
   let mut names=vec![];module_bindings(row,&mut names);
   if names.iter().any(|n|owned.contains(n))||touches_owned(row,&owned)||active&&source_call(row,module,units,self.cancel){
    selected.insert(site);owned.extend(names.into_iter().filter(|name|bindings.runtime_states.contains(name)));
   }
  }if owned.len()==before{break;}}
  let mut captures=BTreeMap::<usize,Vec<Value>>::new();
  for(site,row)in body.iter().enumerate(){if kind(row)!="ImportFrom"{continue;}
   let requested=row["module"].as_str().unwrap_or("");let level=row["level"].as_u64().unwrap_or(0);if level==0&&requested=="__future__"{continue;}let target=resolve_module(module,&unit.path,requested,level)?;
   for alias in row["names"].as_array().into_iter().flatten(){let Some(original)=alias["name"].as_str()else{continue;};let local=alias["asname"].as_str().unwrap_or(original);
    if !owned.contains(local){continue;}
    if !units.contains_key(&target){return Err("E_SCOPE: original live module binding requires an unmodeled external import value".into());}
    let resolved=self.reference(&target,original)?;let target_node=named_binding(alias,module,local,"Store");let mut value=alias.clone();value["ctx"]=json!({"_type":"Load"});self.load_constant(&mut value,&resolved)?;
    self.module_bindings.insert((module.into(),local.into()));captures.entry(site).or_default().push(json!({"_type":"Assign","targets":[target_node],"value":value}));
   }
  }
  self.module_bindings.extend(owned.iter().map(|name|(module.into(),name.clone())));
  let mut events=vec![];for(site,mut statement)in body.into_iter().enumerate(){
   if let Some(assignments)=captures.remove(&site){events.push((site,assignments));}
   if !selected.contains(&site){continue;}
   mark_module_targets(&mut statement,module,&owned)?;self.rewrite(&mut statement,module,&BTreeSet::new(),0)?;events.push((site,vec![statement]));
  }
  // Source rewriting can discover additional module globals. Leave those
  // unmarked in this preparation ledger so the next closure pass adds the
  // declarations needed by the actually reached initializer.
  self.prepared_module_required.insert(module.into(),owned);if active{self.prepared_global_activation.insert(module.into());}
  self.prepared_module_state.insert(module.into(),events);Ok(())
 }
}
