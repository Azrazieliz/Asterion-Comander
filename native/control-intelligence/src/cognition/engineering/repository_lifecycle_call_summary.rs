//! Exact interprocedural receiver-call projections. A separately declared
//! callable may carry an object to another source unit through a transparent
//! forwarding routine. Recover that relationship from original formal roles
//! and import bindings, without pretending to interpret the entire language.
use super::*;

#[derive(Clone)]
pub(super) struct Wrapper { formals:Vec<String>, positional_only:usize, positional:usize, projection:Value,witness:Value }
type Key=(String,String);
type Inventory=BTreeMap<Key,Wrapper>;
pub(super) type Scope=BTreeMap<String,Wrapper>;
fn signature(f:&Value)->Option<(Vec<String>,usize,usize)>{
 let a=&f["args"];if !a["vararg"].is_null()||!a["kwarg"].is_null()||!body(a,"defaults").is_empty()||body(a,"kw_defaults").iter().any(|x|!x.is_null()){return None;}
 let only=body(a,"posonlyargs").len();let pos=only+body(a,"args").len();let formals=body(a,"posonlyargs").iter().chain(body(a,"args")).chain(body(a,"kwonlyargs")).map(|x|x["arg"].as_str().filter(|n|!sensitive(n)).map(str::to_owned)).collect::<Option<Vec<_>>>()?;
 (formals.iter().collect::<BTreeSet<_>>().len()==formals.len()).then_some((formals,only,pos))
}
fn bindings(w:&Wrapper,call:&Value)->Option<BTreeMap<String,Value>>{
 let args=body(call,"args");if args.len()>w.positional{return None;}let mut bound=BTreeMap::new();
 for (i,v) in args.iter().enumerate(){if !matches!(k(v),"Name"|"Constant"){return None;}bound.insert(w.formals[i].clone(),v.clone());}
 for row in body(call,"keywords"){let formal=row["arg"].as_str()?;if !w.formals.iter().skip(w.positional_only).any(|n|n==formal)||!matches!(k(&row["value"]),"Name"|"Constant")||bound.insert(formal.to_owned(),row["value"].clone()).is_some(){return None;}}
 (bound.len()==w.formals.len()).then_some(bound)
}
fn substitute(w:&Wrapper,call:&Value)->Option<Value>{
 let mut bindings=bindings(w,call)?;let mut output=w.projection.clone();let slot=&mut output["func"]["value"];let receiver=name(slot)?.to_owned();*slot=bindings.remove(&receiver)?;if name(slot).is_none(){return None;}
 let mut replace=|v:&mut Value|->Option<()>{if let Some(formal)=name(v).map(str::to_owned){*v=bindings.remove(&formal)?;}else if k(v)!="Constant"{return None;}Some(())};
 for v in output["args"].as_array_mut()?{replace(v)?;}for kw in output["keywords"].as_array_mut()?{replace(&mut kw["value"])?;}
 drop(replace);bindings.is_empty().then_some(output)
}
fn scope_for(unit:&Unit,inventory:&Inventory,declaration_count:&BTreeMap<Key,usize>)->Scope{
 let mut bindings=Scope::new();for row in body(&unit.ast,"body"){match k(row){
  "FunctionDef"=>if let Some(n)=row["name"].as_str(){if let Some(w)=inventory.get(&(unit.module.clone(),n.to_owned())){bindings.insert(n.to_owned(),w.clone());}},
  "ImportFrom"=>if let Some(module)=relative_module(unit,row){for a in body(row,"names"){let Some(n)=a["name"].as_str()else{continue;};if n=="*"{return Scope::new();}let alias=a["asname"].as_str().unwrap_or(n);if declaration_count.get(&(unit.module.clone(),alias.to_owned()))!=Some(&1){continue;}if let Some(w)=inventory.get(&(module.clone(),n.to_owned())){bindings.insert(alias.to_owned(),w.clone());}}},
  "Import"=>for a in body(row,"names"){let Some(module)=a["name"].as_str()else{continue;};let alias=a["asname"].as_str().unwrap_or(module);let local=alias.split('.').next().unwrap_or(alias);if declaration_count.get(&(unit.module.clone(),local.to_owned()))!=Some(&1){continue;}for ((origin,n),w) in inventory{if origin==module{bindings.insert(format!("{alias}.{n}"),w.clone());}}},
  _=>{}
 }}bindings
}
pub(super) fn project(call:&Value,scope:&Scope,locals:&BTreeSet<String>)->Option<(Value,Value)>{
 let callable=dotted(&call["func"])?;let head=callable.split('.').next()?;if locals.contains(head){return None;}let wrapper=scope.get(&callable)?;
 Some((substitute(wrapper,call)?,wrapper.witness.clone()))
}
fn derive(unit:&Unit,f:&Value,scope:&Scope)->Option<Wrapper>{
 if !body(f,"decorator_list").is_empty(){return None;}
 let (formals,only,pos)=signature(f)?;let locals=local_names(f)?;
 let mut rows=body(f,"body");if rows.first().is_some_and(|s|k(s)=="Expr"&&k(&s["value"])=="Constant"&&s["value"]["value"].is_string()){rows=&rows[1..];}
 let [row]=rows else{return None;};if !matches!(k(row),"Expr"|"Return"){return None;}let actual=&row["value"];if k(actual)!="Call"||!simple_call_args(actual){return None;}
 let (projection,prior)=if method_call(actual).is_some_and(|(receiver,_)|formals.iter().any(|n|n==receiver)){(actual.clone(),Value::Null)}else{project(actual,scope,&locals)?};
 let (receiver,method)=method_call(&projection)?;let receiver=receiver.to_owned();if sensitive(method)||method=="__init__"||method.starts_with("__"){return None;}
 let mut used=BTreeSet::from([receiver.clone()]);let mut valid=true;for arg in body(&projection,"args").iter().chain(body(&projection,"keywords").iter().map(|kw|&kw["value"])){if let Some(n)=name(arg){valid&=used.insert(n.to_owned());}else if k(arg)!="Constant"{valid=false;}}
 if !valid||used!=formals.iter().cloned().collect::<BTreeSet<_>>(){return None;}let (start,end)=span(&unit.source,f)?;
 Some(Wrapper{formals,positional_only:only,positional:pos,projection,witness:json!({"actualOriginalForwardingSourcePath":unit.path,"actualOriginalForwardingSourceModule":unit.module,"actualOriginalForwardingDeclaration":f["name"],"actualOriginalForwardingSourceSpan":[start,end],"actualOriginalForwardingSourceSha256":hash(unit.source.get(start..end)?),"actualOriginalForwardedCallAst":actual,"actualOriginalForwardedReceiverRole":receiver,"actualOriginalForwardingReturnsReceiverResult":k(row)=="Return","actualOriginalNestedForwardingSourceWitness":prior,"actualSourceForwardingBindingHypothesisOnly":true})})
}
pub(super) fn discover(units:&[Unit],module_count:&BTreeMap<String,usize>,declaration_count:&BTreeMap<Key,usize>,b:&mut Budget,c:&AtomicBool)->Result<BTreeMap<String,Scope>,String>{
 let mut inventory=Inventory::new();loop{let before=inventory.len();let mut next=Vec::new();for unit in units{if module_count.get(&unit.module)!=Some(&1){continue;}let namespace_closed=body(&unit.ast,"body").iter().all(|row|matches!(k(row),"FunctionDef"|"AsyncFunctionDef"|"ClassDef"|"Import"|"ImportFrom"|"Pass")||k(row)=="Expr"&&k(&row["value"])=="Constant"||k(row)=="Assign"&&k(&row["value"])=="Constant"&&body(row,"targets").iter().all(|x|name(x).is_some()));if !namespace_closed{continue;}
  let scope=scope_for(unit,&inventory,declaration_count);for f in body(&unit.ast,"body").iter().filter(|x|k(x)=="FunctionDef"){check(b,c)?;let Some(n)=f["name"].as_str().filter(|n|!sensitive(n))else{continue;};let key=(unit.module.clone(),n.to_owned());if inventory.contains_key(&key)||declaration_count.get(&key)!=Some(&1){continue;}if let Some(w)=derive(unit,f,&scope){next.push((key,w));}}
 }inventory.extend(next);if inventory.len()==before{break;}}
 let mut result=BTreeMap::new();for unit in units{if module_count.get(&unit.module)==Some(&1){result.insert(unit.path.clone(),scope_for(unit,&inventory,declaration_count));}}
 Ok(result)
}
