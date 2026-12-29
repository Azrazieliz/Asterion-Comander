//! Native higher-level computation acquisition by structural anti-unification
//! of source-disjoint real program fragments. Every concrete leaf (including
//! identical literal/input values) is replaced by a typed reusable operand;
//! the repeated-operand equivalence relation is preserved within each donor.
//! Candidate macros are ordinary grammar terms and receive the same fit-only
//! search, frozen independent evaluation and incumbent competition as any
//! newly constructed native program.
use super::{engineering};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
#[path="goal_program_interpolants.rs"] mod interpolants;
#[path="goal_program_abstraction_frontier.rs"] mod renewable;
#[path="goal_recursive_abstraction.rs"] mod recursive_abstraction;
pub(super) use renewable::advance as advance_renewable;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn concrete(t:&str)->bool{matches!(t,"integer"|"number"|"boolean"|"string"|"array"|"object"|"null")}
pub(super) fn input_types(shape:&Value)->Value{fn walk(v:&Value,p:&str,m:&mut BTreeMap<String,String>){if let Some(k)=v["kind"].as_str(){let k=if k=="record"{"object"}else{k};if concrete(k){m.insert(p.into(),k.into());}}if let Some(fields)=v["fields"].as_object(){for(k,v)in fields{if v["nullable"]!=true&&v["optional"]!=true{walk(v,&format!("{p}/{}",esc(k)),m);}}}}
 let mut out=BTreeMap::new();walk(shape,"",&mut out);json!(out)}
#[derive(Clone,serde::Serialize,serde::Deserialize)]struct Candidate{template:Value,kind:String,operators:usize,holes:usize,witness:Value,roots:BTreeSet<String>,pins:BTreeSet<String>,domain:String,program_digest:String,#[serde(default)] closure:Value}
struct Builder<'a>{nodes:&'a BTreeMap<String,Value>,root:&'a str,holes:BTreeMap<String,(String,String)>,operators:usize,budget:usize}
impl Builder<'_>{
 fn hole(&mut self,v:&Value,p:&str)->Option<Value>{let node=self.nodes.get(p)?;let kind=node["resultType"].as_str()?;if !concrete(kind)||!node["lexicalDefinitions"].as_object().is_none_or(|m|m.is_empty()){return None;}let key=json!([v,node["lexicalDefinitions"]]).to_string();let n=self.holes.len();let(id,t)=self.holes.entry(key).or_insert_with(||(format!("p{n}"),kind.into()));Some(json!({"$hole":id,"type":t,"bind":{}}))}
 fn expr(&mut self,v:&Value,p:&str,depth:usize)->Option<Value>{let node=self.nodes.get(p)?;let op=v["op"].as_str()?;let t=node["resultType"].as_str()?;if !concrete(t){return None;}if !node["lexicalDefinitions"].as_object().is_none_or(|m|m.is_empty()){return None;}
 // Do not preserve a source-specific callable, variable, property, record
 // key, literal, or binder name. Lift the entire typed leaf if it cannot be
 // anonymized. Branches with ordinary explicit dataflow are retained.
 if depth==0||self.budget==0||matches!(op,"const"|"input"|"var"|"call"|"let"|"get"|"record"|"object"|"match"|"map"|"filter"|"fold"|"sort"|"group"|"unique"|"iterate"|"attempt"){return if p==self.root{None}else{self.hole(v,p)};}
 let fields=v.as_object()?;if fields.iter().any(|(k,x)|k!="op"&&!x.is_object()&&!x.is_array()&&!(k=="operator"&&x.is_string())&&!x.is_boolean()){return if p==self.root{None}else{self.hole(v,p)};}
 let has_child=fields.keys().any(|k|self.nodes.keys().any(|q|q.strip_prefix(&format!("{p}/{}",esc(k))).is_some_and(|s|s.is_empty()||s.starts_with('/'))));if !has_child{return if p==self.root{None}else{self.hole(v,p)};}
 self.operators+=1;self.budget-=1;let mut result=serde_json::Map::new();for(k,x)in fields{if k=="op"||k=="operator"||x.is_boolean(){result.insert(k.clone(),x.clone());continue;}let child=self.container(x,&format!("{p}/{}",esc(k)),depth-1)?;result.insert(k.clone(),child);}Some(Value::Object(result))
 }
 fn container(&mut self,v:&Value,p:&str,depth:usize)->Option<Value>{if v.get("op").and_then(Value::as_str).is_some(){return self.expr(v,p,depth);}if let Some(rows)=v.as_array(){return Some(Value::Array(rows.iter().enumerate().map(|(i,x)|self.container(x,&format!("{p}/{i}"),depth)).collect::<Option<Vec<_>>>()?));}
 // Non-expression maps can contain source-specific field names and labels.
 // Do not accidentally preserve them as a generalized computation.
 None}
}

/// Scope-aware anti-unification. The semantic analyzer identifies original
/// declarations by exact source path, even under shadowing; abstract binders
/// use source-independent identities, never original variable names.
#[derive(Clone)]struct LexicalBuilder<'a>{program:&'a Value,nodes:&'a BTreeMap<String,Value>,root:&'a str,definitions:BTreeMap<String,String>,original_definitions:BTreeSet<String>,external_parameters:BTreeSet<String>,actual_external_references:BTreeSet<String>,active_calls:BTreeSet<String>,call_edges:Vec<Value>,next_binder:usize,remaining_source_expansion:usize,unexpanded_callable_count:usize,holes:BTreeMap<String,(String,String)>,operators:usize,references:usize}
impl LexicalBuilder<'_>{
 fn binder(&mut self,definition:String,implicit:Option<&str>)->String{if let Some(name)=self.definitions.get(&definition){return name.clone();}let next=self.next_binder;self.next_binder+=1;let name=implicit.map(str::to_owned).unwrap_or_else(||format!("__abstract_lexical_{next}"));self.original_definitions.insert(definition.clone());self.definitions.insert(definition,name.clone());name}
 fn local_bindings(&self,node:&Value)->Option<BTreeMap<String,String>>{
  let mut out=BTreeMap::new();for(name,definition)in node["lexicalDefinitions"].as_object().into_iter().flatten(){let def=definition.as_str()?;if self.external_parameters.contains(def)&&!self.definitions.contains_key(def){continue;}let canonical=self.definitions.get(def)?;let kind=node["lexicalScope"].get(name)?.as_str()?;out.insert(canonical.clone(),kind.into());}Some(out)
 }
 fn hole(&mut self,value:&Value,path:&str)->Option<Value>{let node=self.nodes.get(path)?;let kind=node["resultType"].as_str()?;if kind!="any"&&!concrete(kind){return None;}let bind=self.local_bindings(node)?;
  // The same spelling under a different declaration or lexical scope is
  // not proof of operand equality; retain the exact original relation.
  let key=json!([value,node["lexicalDefinitions"],bind]).to_string();let n=self.holes.len();let(id,t)=self.holes.entry(key).or_insert_with(||(format!("p{n}"),kind.into()));Some(json!({"$hole":id,"type":t,"bind":bind}))
 }
 fn parameter_hole(&mut self,definition:&str,kind:&str)->Value{self.actual_external_references.insert(definition.into());let key=json!(["original-callable-parameter-identity",definition,kind]).to_string();let n=self.holes.len();let(id,t)=self.holes.entry(key).or_insert_with(||(format!("p{n}"),kind.into()));json!({"$hole":id,"type":t,"bind":{}})}
 fn key_hole(&mut self,original:&str,kind:&str)->Value{let key=json!(["original-schema-role-identity",kind,original]).to_string();let n=self.holes.len();let(id,t)=self.holes.entry(key).or_insert_with(||(format!("p{n}"),kind.into()));json!({"$hole":id,"type":t,"bind":{}})}
 fn child(&mut self,value:&Value,path:&str)->Option<Value>{if value.get("op").and_then(Value::as_str).is_some(){self.expr(value,path)}else if let Some(rows)=value.as_array(){Some(json!(rows.iter().enumerate().map(|(i,r)|self.child(r,&format!("{path}/{i}"))).collect::<Option<Vec<_>>>()?))}else if let Some(fields)=value.as_object(){// Native typed expression paths distinguish syntax containers from opaque original data. No literal leaves or unresolved field values become a new operator.
  if !self.nodes.keys().any(|p|p.strip_prefix(path).is_some_and(|tail|tail.starts_with('/'))){return None;}let mut out=serde_json::Map::new();for(k,v)in fields{out.insert(k.clone(),if v.is_boolean(){v.clone()}else{self.child(v,&format!("{path}/{}",esc(k)))?});}Some(Value::Object(out))
 }else{None}}
 fn expr(&mut self,value:&Value,path:&str)->Option<Value>{
  let node=self.nodes.get(path)?;let operation=value["op"].as_str()?;let kind=node["resultType"].as_str()?;if kind!="any"&&!concrete(kind){return None;}
  if self.remaining_source_expansion==0{self.unexpanded_callable_count+=usize::from(operation=="call");return if path==self.root{None}else{self.hole(value,path)};}self.remaining_source_expansion-=1;
  if operation=="var"{let name=value["name"].as_str()?;let definition=node["lexicalDefinitions"].get(name)?.as_str()?.to_owned();
   if let Some(canonical)=self.definitions.get(&definition).cloned(){self.references+=1;return Some(json!({"op":"var","name":canonical}));}
   if self.external_parameters.contains(&definition){let kind=kind.to_owned();return Some(self.parameter_hole(&definition,&kind));}return None;
  }
  if operation=="call"{
   let name=value["name"].as_str()?.to_owned();let callee=format!("/functions/{}",esc(&name));
   // A closed original helper is represented by its actual ordered
   // argument bindings and original body, not by a fixed callable name.
   // Recursion and resource-frontier call edges remain scoped operands;
   // their complete callable bodies are independently considered below.
   if self.active_calls.contains(&callee){self.unexpanded_callable_count+=1;return if path==self.root{None}else{self.hole(value,path)};}
   let Some(function)=self.program["functions"].get(&name).cloned()else{return if path==self.root{None}else{self.hole(value,path)};};
   let parameters=function["parameters"].as_array()?;let args=value["args"].as_array()?;if parameters.len()!=args.len(){return None;}
   let snapshot=self.clone();let mut argument_programs=Vec::new();for(i,arg)in args.iter().enumerate(){if let Some(p)=self.expr(arg,&format!("{path}/args/{i}")){argument_programs.push(p);}else{*self=snapshot;return if path==self.root{None}else{self.hole(value,path)};}}
   let caller=std::mem::take(&mut self.definitions);self.active_calls.insert(callee.clone());let mut bindings=Vec::new();let mut role_paths=Vec::new();
   for(i,arg)in argument_programs.into_iter().enumerate(){let def=format!("{callee}/parameters/{i}");role_paths.push(def.clone());let canonical=self.binder(def,None);bindings.push(json!({"name":canonical,"value":arg}));}
   let result=self.expr(&function["body"],&format!("{callee}/body"));self.active_calls.remove(&callee);self.definitions=caller;
   let Some(body)=result else{*self=snapshot;self.unexpanded_callable_count+=1;return if path==self.root{None}else{self.hole(value,path)};};
   self.call_edges.push(json!({"originalCallExpressionPointer":path,"originalCalleeBodyPointer":format!("{callee}/body"),"actualOriginalCallableDigest":sha(&function.to_string()),"originalOrderedParameterDefinitionPaths":role_paths,"actualClosedCallableArgumentDataflowRetained":true,"originalCallableNameRetainedInTemplate":false}));self.operators+=1;
   return Some(if bindings.is_empty(){body}else{json!({"op":"let","bindings":bindings,"body":body})});
  }
  // A concrete source field path is a reusable typed *role operand*,
  // not a value to memorize. Express the original selection/record
  // construction topology with computed keys; a new task must discover
  // the actual role bindings from its own original fit source.
  if operation=="get"{let pointer=value["path"].as_str()?;let base_path=format!("{path}/value");let mut expression=self.expr(&value["value"],&base_path)?;if pointer.is_empty(){return Some(expression);}let tail=pointer.strip_prefix('/')?;let mut base_kind=self.nodes.get(&base_path).and_then(|n|n["resultType"].as_str()).unwrap_or("any").to_owned();
   for token in tail.split('/'){let original=token.replace("~1","/").replace("~0","~");let kind=if base_kind=="array"{"integer"}else if matches!(base_kind.as_str(),"object"|"record")||original.parse::<usize>().is_err(){"string"}else{"any"};let key=self.key_hole(&original,kind);expression=json!({"op":"at","value":expression,"key":key});base_kind="any".into();self.operators+=1;}return Some(expression);}
  if operation=="record"{let fields=value["fields"].as_object()?;let mut ordered=fields.iter().collect::<Vec<_>>();ordered.sort_by_key(|(name,v)|{let p=format!("{path}/fields/{}",esc(name));(self.nodes.get(&p).and_then(|n|n["resultType"].as_str()).unwrap_or("any").to_owned(),v["op"].as_str().unwrap_or("").to_owned(),name.as_str().to_owned())});
   let mut entries=Vec::new();for(name,v)in ordered{let key=self.key_hole(name,"string");let child=self.expr(v,&format!("{path}/fields/{}",esc(name)))?;entries.push(json!({"op":"array","items":[key,child]}));}self.operators+=1;return Some(json!({"op":"object","entries":{"op":"array","items":entries}}));}
  if matches!(operation,"const"|"input"|"match"){return if path==self.root{None}else{self.hole(value,path)};}
  if operation=="let"{
   if value.as_object()?.keys().any(|k|!matches!(k.as_str(),"op"|"bindings"|"body")){return None;}let bindings=value["bindings"].as_array()?;let mut result=Vec::new();
   for(i,b)in bindings.iter().enumerate(){let def=format!("{path}/bindings/{i}/value");let expression=self.expr(&b["value"],&def)?;let canonical=self.binder(def,None);result.push(json!({"name":canonical,"value":expression}));}
   let body=self.expr(&value["body"],&format!("{path}/body"))?;self.operators+=1;return Some(json!({"op":"let","bindings":result,"body":body}));
  }
  if matches!(operation,"map"|"filter"|"fold"|"group"|"sort"|"unique"){
   let collection=self.expr(&value["value"],&format!("{path}/value"))?;
   let implicit=matches!(operation,"sort"|"unique");let item=value["itemName"].as_str().unwrap_or("item");let index=value["indexName"].as_str().unwrap_or("index");
   if !implicit&&(item.is_empty()||index.is_empty()||item==index){return None;}
   let mut result=json!({"op":operation,"value":collection});
   let canonical=self.binder(format!("{path}/value/*"),if implicit{Some("item")}else{None});
   if !implicit{result["itemName"]=json!(canonical);result["indexName"]=json!(self.binder(format!("{path}/iteration-index"),None));}
   if operation=="fold"{let acc=value["accumulatorName"].as_str().unwrap_or("acc");if acc.is_empty()||acc==item||acc==index{return None;}result["initial"]=self.expr(&value["initial"],&format!("{path}/initial"))?;result["accumulatorName"]=json!(self.binder(format!("{path}/carried-state"),None));}
   let body=if matches!(operation,"group"|"sort"|"unique"){"key"}else{"body"};if let Some(original)=value.get(body){result[body]=self.expr(original,&format!("{path}/{body}"))?;}
   // Retain exact non-value operation options only when their semantics
   // are explicit Boolean switches rather than authored data or labels.
   for(k,v)in value.as_object()?{if result.get(k).is_none()&&v.is_boolean(){result[k]=v.clone();}else if result.get(k).is_none()&&!matches!(k.as_str(),"itemName"|"indexName"|"accumulatorName"){return None;}}
   self.operators+=1;return Some(result);
  }
  if operation=="iterate"{
   let state=value["stateName"].as_str().unwrap_or("state");let index=value["indexName"].as_str().unwrap_or("iteration");if state.is_empty()||index.is_empty()||state==index{return None;}
   let initial=self.expr(&value["initial"],&format!("{path}/initial"))?;let maximum=self.expr(&value["maximum"],&format!("{path}/maximum"))?;
   let state=self.binder(format!("{path}/carried-state"),None);let index=self.binder(format!("{path}/iteration-index"),None);
   let condition=self.expr(&value["condition"],&format!("{path}/condition"))?;let body=self.expr(&value["body"],&format!("{path}/body"))?;
   if value.as_object()?.keys().any(|k|!matches!(k.as_str(),"op"|"initial"|"maximum"|"stateName"|"indexName"|"condition"|"body")){return None;}
   self.operators+=1;return Some(json!({"op":"iterate","initial":initial,"maximum":maximum,"stateName":state,"indexName":index,"condition":condition,"body":body}));
  }
  let fields=value.as_object()?;if fields.iter().any(|(k,x)|k!="op"&&!x.is_object()&&!x.is_array()&&!(k=="operator"&&x.is_string())&&!x.is_boolean()){return if path==self.root{None}else{self.hole(value,path)};}
  let snapshot=self.clone();let mut result=serde_json::Map::new();for(k,v)in fields{if k=="op"||k=="operator"||v.is_boolean(){result.insert(k.clone(),v.clone());}else if let Some(child)=self.child(v,&format!("{path}/{}",esc(k))){result.insert(k.clone(),child);}else{*self=snapshot;return if path==self.root{None}else{self.hole(value,path)};}}
  self.operators+=1;Some(Value::Object(result))
 }
}
fn namespace_abstract_binders(template:&mut Value){let namespace=sha(&template.to_string());fn walk(v:&mut Value,prefix:&str){match v{Value::String(s)=>{if let Some(rest)=s.strip_prefix("__abstract_lexical_"){*s=format!("__abstract_{}_{}",prefix,rest);}},Value::Array(a)=>for r in a{walk(r,prefix);},Value::Object(o)=>{let mut map=serde_json::Map::new();for(k,mut value)in std::mem::take(o){walk(&mut value,prefix);let key=k.strip_prefix("__abstract_lexical_").map(|r|format!("__abstract_{}_{}",prefix,r)).unwrap_or(k);map.insert(key,value);}*o=map;},_=>{}}}walk(template,&namespace[..20]);}
struct AbstractionResources{work:u64,memory:u64,used:u64,steps:u64,incomplete:bool}
impl AbstractionResources{fn spend(&mut self,n:u64)->bool{if n>self.work{self.incomplete=true;false}else{self.work-=n;self.steps+=n;true}}fn admit(&mut self,template:&Value,witness:&Value)->bool{let bytes=(template.to_string().len().saturating_add(witness.to_string().len())as u64).saturating_mul(3).saturating_add(256);if bytes>self.memory.saturating_sub(self.used){self.incomplete=true;false}else{self.used+=bytes;true}}}
fn programs_window(row:&Value,c:&AtomicBool,resource:&mut AbstractionResources,start:usize)->R<(Vec<Candidate>,usize,bool)>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: source computational abstraction".into());}let pins=row["sourceContentLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit())).map(str::to_owned).collect::<BTreeSet<_>>();let roots=row["sourceLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if pins.is_empty()||roots.is_empty(){return Ok((vec![],start,true));}let program=&row["program"];let Ok(a)=engineering::analyze_program(program,row.get("inputTypes"))else{return Ok((vec![],start,true));};if a["pure"]!=true{return Ok((vec![],start,true));}let nodes=a["nodes"].as_array().into_iter().flatten().filter_map(|n|Some((n["path"].as_str()?.to_owned(),n.clone()))).collect::<BTreeMap<_,_>>();let domain=row["originalComputationDomainIdentity"].as_str().or_else(||row["sourceProgramWitness"]["sourceKind"].as_str()).unwrap_or("original-program").to_owned();let program_digest=sha(&program.to_string());let mut out=Vec::new();let mut position=0usize;let mut next=start;
 for(p,n)in nodes.iter().filter(|(p,_)|p.starts_with("/body")){for depth in [2usize,4]{let current=position;position+=1;if current<start{continue;}if !resource.spend(1){return Ok((out,next,false));}if c.load(Ordering::Acquire){return Err("E_CANCELLED: source computational abstraction".into());}next=position;let Some(kind)=n["resultType"].as_str().filter(|t|concrete(t))else{continue;};let Some(v)=program.pointer(p)else{continue;};let mut b=Builder{nodes:&nodes,root:p,holes:BTreeMap::new(),operators:0,budget:6};let Some(template)=b.expr(v,p,depth)else{continue;};if b.operators<2||b.holes.is_empty(){continue;}let witness=json!({"sourceRoot":row["sourceRoot"],"originalSourceRoots":roots,"originalSourceContentPins":pins,"actualOriginalProgramSha256":program_digest,"originalFragmentPointer":p,"originalFragmentDigest":sha(&v.to_string()),"abstractTemplateDigest":sha(&template.to_string()),"concreteValueLeavesRetained":false});if !resource.admit(&template,&witness){return Ok((out,current,false));}out.push(Candidate{template,kind:kind.into(),operators:b.operators,holes:b.holes.len(),witness,roots:roots.clone(),pins:pins.clone(),domain:domain.clone(),program_digest:program_digest.clone(),closure:Value::Null});}}

 // Closed lexical fragments are analyzed separately; their original
 // declaration paths are source proof, while reusable templates preserve
 // alpha-normalized binder roles and scoped operand abstractions.
 for(p,n)in &nodes{let current=position;position+=1;if current<start{continue;}if !resource.spend(1){return Ok((out,next,false));}next=position;
  if !(p.starts_with("/body")||p.starts_with("/functions/")){continue;}
  let mut function_root=None;let mut external_parameters=BTreeSet::new();
  if p.starts_with("/functions/"){let Some((owner,_))=p.strip_prefix("/functions/").and_then(|r|r.split_once('/'))else{continue;};let callee=format!("/functions/{owner}");function_root=Some(callee.clone());let Some(params)=program.pointer(&format!("{callee}/parameters")).and_then(Value::as_array)else{continue;};for i in 0..params.len(){external_parameters.insert(format!("{callee}/parameters/{i}"));}}
  if n["lexicalDefinitions"].as_object().is_some_and(|m|m.values().any(|d|d.as_str().is_none_or(|d|!external_parameters.contains(d)))){continue;}
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: lexical source computational abstraction".into());}let Some(v)=program.pointer(p)else{continue;};

  let Some(kind)=n["resultType"].as_str().filter(|t|*t=="any"||concrete(t))else{continue;};
  let mut active_calls=BTreeSet::new();if let Some(f)=function_root{active_calls.insert(f);}
  // Bound expansion work by the actually admitted source syntax extent,
  // not a fixed callable count or language family. Every separate original
  // callable remains available even when repeated inlining reaches it.
  let mut builder=LexicalBuilder{program,nodes:&nodes,root:p,definitions:BTreeMap::new(),original_definitions:BTreeSet::new(),external_parameters,actual_external_references:BTreeSet::new(),active_calls,call_edges:vec![],next_binder:0,remaining_source_expansion:nodes.len().saturating_mul(2).max(1),unexpanded_callable_count:0,holes:BTreeMap::new(),operators:0,references:0};
  let Some(mut template)=builder.expr(v,p)else{continue;};if builder.operators<2||builder.holes.is_empty(){continue;}
  namespace_abstract_binders(&mut template);
  let witness=json!({"sourceRoot":row["sourceRoot"],"originalSourceRoots":roots,"originalSourceContentPins":pins,"actualOriginalProgramSha256":program_digest,"originalFragmentPointer":p,"originalFragmentDigest":sha(&v.to_string()),"abstractTemplateDigest":sha(&template.to_string()),"actualOriginalLexicalDefinitionPaths":builder.original_definitions,"actualAbstractBoundRoleCount":builder.next_binder,"actualPreservedBoundRoleReferenceCount":builder.references,"actualOriginalExternalCallableParameterDefinitionPaths":builder.actual_external_references,"actualOriginalCallableDataflowEdges":builder.call_edges,"actualUnexpandedCallableOperands":builder.unexpanded_callable_count,"actualSourceExtentExpansionRemaining":builder.remaining_source_expansion,"actualAlphaNormalizedLexicalDataflow":true,"concreteValueLeavesRetained":false});
  if !resource.admit(&template,&witness){return Ok((out,current,false));}out.push(Candidate{template,kind:kind.into(),operators:builder.operators,holes:builder.holes.len(),witness,roots:roots.clone(),pins:pins.clone(),domain:domain.clone(),program_digest:program_digest.clone(),closure:Value::Null});
 }
 // Recursion is an owned recurrent callable graph, not an opaque
 // expression hole. Each source call-site independently exposes the actual
 // entry signature and its complete reachable recursive closure.
 let reachable=recursive_abstraction::reachable_functions(program).iter().map(|k|format!("/functions/{}/body",esc(k))).collect::<Vec<_>>();
 for(p,_)in nodes.iter().filter(|(p,_)|program.pointer(p).is_some_and(|v|v["op"]=="call")&&(p.starts_with("/body")||reachable.iter().any(|f|p.as_str()==f.as_str()||p.strip_prefix(f.as_str()).is_some_and(|tail|tail.starts_with('/'))))){
  let current=position;position+=1;if current<start{continue;}if !resource.spend((nodes.len()as u64).div_ceil(8).max(1)){return Ok((out,next,false));}next=position;if c.load(Ordering::Acquire){return Err("E_CANCELLED: native recursive callable abstraction".into());}
  let Some(acquired)=recursive_abstraction::acquire(program,&row["inputTypes"],&nodes,p)?else{continue;};let Some(fragment)=program.pointer(p)else{continue;};
  let mut witness=acquired.witness;witness["sourceRoot"]=row["sourceRoot"].clone();witness["originalSourceRoots"]=json!(roots);witness["originalSourceContentPins"]=json!(pins);witness["actualOriginalProgramSha256"]=json!(program_digest);witness["originalFragmentPointer"]=json!(p);witness["originalFragmentDigest"]=json!(sha(&fragment.to_string()));witness["abstractTemplateDigest"]=json!(sha(&acquired.template.to_string()));witness["concreteValueLeavesRetained"]=json!(false);
  if !resource.admit(&json!([acquired.template,acquired.functions]),&witness){return Ok((out,current,false));}
  out.push(Candidate{template:acquired.template,kind:acquired.kind,operators:acquired.operations,holes:acquired.holes,witness,roots:roots.clone(),pins:pins.clone(),domain:domain.clone(),program_digest:program_digest.clone(),closure:acquired.functions});
 }
 Ok((out,next,true))}
fn programs(row:&Value,c:&AtomicBool,resource:&mut AbstractionResources)->R<Vec<Candidate>>{Ok(programs_window(row,c,resource,0)?.0)}


/// Directly expand the ordinary acquired grammar with common executable
/// kernels of *different* original programs. Admission is source-disjoint,
/// and each source independently specializes the same value-free kernel.
/// Search work scales with the admitted syntax extent; the remaining
/// frontier is explicit rather than claiming that all pairs were explored.
fn heterogeneous_interpolants(groups:&BTreeMap<String,Vec<Candidate>>,c:&AtomicBool,resource:&mut AbstractionResources)->R<(BTreeMap<String,Vec<Candidate>>,Value)> {
 let mut buckets=BTreeMap::<(String,String),Vec<&Vec<Candidate>>>::new();let mut existing=BTreeSet::new();for group in groups.values(){if let Some(row)=group.first(){if row.closure.is_object(){continue;}if let Some(id)=interpolants::structural_identity(&row.template){existing.insert((row.kind.clone(),id));}if let Some(op)=row.template["op"].as_str(){buckets.entry((row.kind.clone(),op.into())).or_default().push(group);}}}
 let pairs=buckets.values().map(|b|b.len().saturating_mul(b.len().saturating_sub(1))/2).fold(0usize,usize::saturating_add);let mut compared=0usize;let mut generated=BTreeMap::<String,Vec<Candidate>>::new();let mut seen=existing.clone();let mut frontier=std::collections::VecDeque::<((String,String),interpolants::Kernel)>::new();for(key,bucket)in &buckets{for group in bucket{if let Some(row)=group.first(){frontier.push_back((key.clone(),interpolants::Kernel{template:row.template.clone(),operations:row.operators,holes:row.holes}));}}}let pair_reservation=resource.work/3;let longest=buckets.values().map(Vec::len).max().unwrap_or(0);
 'pairs:for distance in 1..longest{let mut index=0usize;loop{let mut present=false;for(key,bucket)in &buckets{if index+distance>=bucket.len(){continue;}present=true;if c.load(Ordering::Acquire){return Err("E_CANCELLED: heterogeneous source computation abstraction".into());}if compared as u64>=pair_reservation||!resource.spend(1){resource.incomplete=true;break 'pairs;}compared+=1;
  let(left,right)=(&bucket[index],&bucket[index+distance]);if !left.iter().any(|a|right.iter().any(|b|independent(a,b))){continue;}let Some(first)=left.first()else{continue;};let Some(second)=right.first()else{continue;};let Some(kernel)=interpolants::intersect(&first.template,&second.template,&first.kind)else{continue;};let Some(id)=interpolants::structural_identity(&kernel.template)else{continue;};if seen.insert((key.0.clone(),id)){if !resource.admit(&kernel.template,&Value::Null){break 'pairs;}frontier.push_back((key.clone(),kernel));}
 }if !present{break;}index+=1;}}
 let mut evaluated=0usize;let mut multi=0usize;let mut supported_pairs=0usize;
 // A pair intersection is only the seed. Re-specialize every original
 // independently sourced program, then intersect with further conflicting
 // implementations. Every new kernel must still specialize its *original*
 // witnesses, not merely a previous generalized abstraction.
 while let Some((key,kernel))=frontier.pop_front(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: multi-source structural abstraction".into());}let Some(bucket)=buckets.get(&key)else{continue;};let mut supports=Vec::<Candidate>::new();let mut unsupported=Vec::new();let mut complete=true;
  for group in bucket{if !resource.spend(1){complete=false;break;}let Some(original)=group.first()else{continue;};if interpolants::is_specialization(&kernel.template,&original.template,&key.0){for donor in group.iter(){let mut row=donor.clone();row.witness["actualOriginalValueFreeTemplateDigest"]=json!(sha(&donor.template.to_string()));row.witness["actualOriginalValueFreeTemplate"]=donor.template.clone();row.witness["actualHeterogeneousTemplateSpecializationReplayed"]=json!(true);row.witness["abstractTemplateDigest"]=json!(sha(&kernel.template.to_string()));row.template=kernel.template.clone();row.operators=kernel.operations;row.holes=kernel.holes;if !resource.admit(&row.template,&row.witness){complete=false;break;}supports.push(row);}}else{unsupported.push(original);}if !complete{break;}}
  evaluated+=1;let independent_support=select_disjoint(&supports,resource);if independent_support.len()>=2{supported_pairs+=1;if independent_support.len()>2{multi+=1;}let id=json!([key.0,kernel.template]).to_string();generated.insert(id,independent_support.clone());
   for donor in unsupported{if !resource.spend(1){complete=false;break;}if !independent_support.iter().any(|old|independent(old,donor)){continue;}let Some(next)=interpolants::intersect(&kernel.template,&donor.template,&key.0)else{continue;};if !independent_support.iter().all(|old|interpolants::is_specialization(&next.template,&old.witness["actualOriginalValueFreeTemplate"],&key.0)){continue;}let Some(id)=interpolants::structural_identity(&next.template)else{continue;};if seen.insert((key.0.clone(),id)){if !resource.admit(&next.template,&Value::Null){complete=false;break;}frontier.push_back((key.clone(),next));}}
  }if !complete{resource.incomplete=true;break;}}
 let admitted=generated.len();Ok((generated,json!({"actualHeterogeneousTemplatePairFrontier":pairs,"actualPairsCompared":compared,"actualPairSearchExhausted":compared>=pairs,"actualOriginalDisjointPairsGeneralized":supported_pairs,"actualMultiSourceGeneralizedKernels":multi,"actualDistinctNewExecutableKernels":evaluated,"actualKernelsAdmittedForOrdinaryFit":admitted,"actualRemainingKernelFrontier":frontier.len(),"actualSourceAbstractionResourceExtentIncomplete":resource.incomplete,"actualWorkConsumed":resource.steps,"actualPhysicalCandidateBytesAdmitted":resource.used,"historicalValuesRetained":false,"actualCurrentCompetenceQualified":false})))
}
fn independent(a:&Candidate,b:&Candidate)->bool{a.program_digest!=b.program_digest&&a.roots.is_disjoint(&b.roots)&&a.pins.is_disjoint(&b.pins)}
fn select_disjoint(rows:&[Candidate],resource:&mut AbstractionResources)->Vec<Candidate>{let mut best=Vec::<Candidate>::new();let score=|r:&[Candidate]|(r.iter().map(|x|&x.domain).collect::<BTreeSet<_>>().len(),r.len());let mut roots=BTreeSet::new();let mut pins=BTreeSet::new();let mut programs=BTreeSet::new();if rows.iter().all(|r|{if !roots.is_disjoint(&r.roots)||!pins.is_disjoint(&r.pins)||!programs.insert(r.program_digest.clone()){return false;}roots.extend(r.roots.iter().cloned());pins.extend(r.pins.iter().cloned());true})&&score(rows).0>=2{return rows.to_vec();}
 // Start from every independent cross-domain pair, rather than letting an
 // early overlapping source greedily erase all viable witnesses.
 'outer:for(i,a)in rows.iter().enumerate(){for b in rows.iter().skip(i+1){if !resource.spend(1){break 'outer;}if a.domain==b.domain||!independent(a,b){continue;}let mut selected=vec![a.clone(),b.clone()];for x in rows{if !resource.spend(1){if score(&selected)>score(&best){best=selected;}break 'outer;}if selected.iter().all(|p|independent(p,x)){selected.push(x.clone());}}if score(&selected)>score(&best){best=selected;}}}best
}
fn add_production(productions:&mut Vec<Value>,kind:&str,template:&Value,requires:&Value,source_roots:&BTreeSet<String>)->R<String>{
 let id=engineering::digest("control.engineering.production",&json!({"type":kind,"template":template,"requires":requires}))?;
 if let Some(old)=productions.iter_mut().find(|r|r["id"]==id){if old["resultType"]!=kind||old["template"]!=*template||old["requires"]!=*requires{return Err("E_INTEGRITY: exact abstract production identity collision".into());}let mut combined=roots(&old["sourceRoots"]);combined.extend(source_roots.iter().cloned());old["sourceRoots"]=json!(combined);}else{productions.push(json!({"id":id,"resultType":kind,"template":template,"requires":requires,"sourceRoots":source_roots}));}Ok(id)
}
fn add_scoped_variables(productions:&mut Vec<Value>,template:&Value,source_roots:&BTreeSet<String>)->R<()>{
 fn walk(v:&Value,out:&mut BTreeSet<(String,String)>){if v.get("$hole").is_some(){for(name,t)in v["bind"].as_object().into_iter().flatten(){if let Some(kind)=t.as_str(){out.insert((name.clone(),kind.into()));}}return;}match v{Value::Object(o)=>for x in o.values(){walk(x,out);},Value::Array(a)=>for x in a{walk(x,out);},_=>{}}}
 let mut variables=BTreeSet::new();walk(template,&mut variables);for(name,kind)in variables{add_production(productions,&kind,&json!({"op":"var","name":name}),&json!({(name):kind}),source_roots)?;}Ok(())
}
pub(super) fn augment(grammar:&Value,corpus:&Value,c:&AtomicBool)->R<(Value,Value)>{augment_with_macro_scope(grammar,corpus,&Value::Null,&[],c)}
pub(super) fn augment_with_macro_scope(grammar:&Value,corpus:&Value,models:&Value,current:&[BTreeSet<String>],c:&AtomicBool)->R<(Value,Value)>{augment_granted(grammar,corpus,models,current,&json!({"memoryBytes":64u64<<20,"work":100000}),c)}
pub(super) fn augment_granted(grammar:&Value,corpus:&Value,models:&Value,current:&[BTreeSet<String>],grant:&Value,c:&AtomicBool)->R<(Value,Value)>{augment_with_groups(grammar,corpus,models,current,grant,None,c)}
fn augment_with_groups(grammar:&Value,corpus:&Value,models:&Value,current:&[BTreeSet<String>],grant:&Value,prepared:Option<(BTreeMap<String,Vec<Candidate>>,Value)>,c:&AtomicBool)->R<(Value,Value)>{
 let work=grant["work"].as_u64().or_else(||grant["steps"].as_u64()).unwrap_or(10000);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4;let mut resource=AbstractionResources{work:work/3,memory:memory/2,used:0,steps:0,incomplete:false};
 let mut grouped=BTreeMap::<String,Vec<Candidate>>::new();let mut retained=BTreeMap::<String,(Value,Value,BTreeSet<String>)>::new();
 for row in corpus.as_array().into_iter().flatten(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: source computational abstraction".into());}
  // A prior qualified carrier can contribute its exact original production
  // without rediscovering the same syntax from another pair of sources.
  let manifest=&row["actualRetainedQualifiedAbstractions"];let b=&manifest["body"];let construction=pins(&b["originalConstructionContentPins"]);let held=pins(&b["originalIndependentHeldContentPins"]);let admitted=pins(&row["sourceContentLineage"]);
  if manifest.is_object()&&manifest["digest"]==sha(&b.to_string())&&b["schema"]=="asterion.control.independently-qualified-carrier-abstraction-manifest/1"&&b["actualWholeCarrierIndependentQualificationEstablished"]==true&&b["standaloneAbstractionQualificationEstablished"]==false&&b["historicalValuesRetained"]==false&&b["externalEffectsAuthorized"]==false&&!construction.is_empty()&&!held.is_empty()&&construction.is_disjoint(&held)&&construction.is_subset(&admitted)&&held.is_subset(&admitted)&&b["actualCarrierStageProgramDigest"]==asterion_store::operative::digest("control.target-source-program",&row["program"]).map_err(|e|e.to_string())?{
   for r in b["actualQualifiedReusableProductions"].as_array().into_iter().flatten(){let Some(id)=r["productionDigest"].as_str()else{continue;};if r["actualWholeCarrierIndependentQualificationEstablished"]!=true||r["standaloneAbstractionQualificationEstablished"]!=false||!validate_production(r,&construction,&held)?{continue;}
    let mut support=roots(&r["originalSourceDependencyRoots"]);support.extend(roots(&row["sourceLineage"]));if let Some(root)=row["sourceRoot"].as_str(){support.insert(root.into());}
    let prior=json!({"actualRetainedCarrierManifestDigest":manifest["digest"],"actualPriorCarrierProgramDigest":b["actualQualifiedOriginalWholeProgramDigest"],"actualPriorIndependentWholeAssessmentDigest":b["actualOriginalIndependentAssessmentResultDigest"],"actualPriorIndependentSourceContentPins":held,"actualHistoricalTransferProvenance":row["actualRetainedHistoricalAbstractionTransferProvenance"],"standaloneAbstractionQualificationEstablished":false});
    let strength=r["actualIndependentFragmentWitnesses"].as_array().map_or(0,Vec::len);let replace=retained.get(id).is_none_or(|(old,previous,_)|strength>old["actualIndependentFragmentWitnesses"].as_array().map_or(0,Vec::len)||strength==old["actualIndependentFragmentWitnesses"].as_array().map_or(0,Vec::len)&&prior["actualPriorIndependentSourceContentPins"].as_array().map_or(0,Vec::len)>previous["actualPriorIndependentSourceContentPins"].as_array().map_or(0,Vec::len));
    if replace{retained.insert(id.into(),(r.clone(),prior,support));}
   }
  }
  if prepared.is_none(){for p in programs(row,c,&mut resource)?{grouped.entry(json!([p.kind,p.template]).to_string()) .or_default().push(p);}}
 }
 let exact_reserve=work/3;resource.work=resource.work.saturating_add(work-work/3-exact_reserve);resource.memory=memory;let (new_groups,interpolant_study)=if let Some((groups,study))=prepared{(groups,study)}else{heterogeneous_interpolants(&grouped,c,&mut resource)?};resource.work=resource.work.saturating_add(exact_reserve);resource.incomplete|=interpolant_study["actualSourceAbstractionResourceExtentIncomplete"]==true;for(k,rows)in new_groups{if grouped.get(&k).is_none_or(|old|old.len()<=rows.len()){grouped.insert(k,rows);}}
 let mut ranked=Vec::new();for(_,group)in grouped{if group.len()<2{continue;}let selected=select_disjoint(&group,&mut resource);if selected.len()<2{continue;}let source_roots=selected.iter().flat_map(|x|x.roots.iter().cloned()).collect::<BTreeSet<_>>();let first=&selected[0];if recursive_abstraction::is_template(&first.template)&&(!first.closure.is_object()||selected.iter().any(|r|r.closure!=first.closure)||!recursive_abstraction::valid(&first.template,&first.closure,&first.kind)?){continue;}let priority=first.operators.saturating_mul(selected.len()).saturating_mul(4).saturating_sub(first.holes);ranked.push((priority,selected,source_roots));}
 ranked.sort_by(|a,b|b.0.cmp(&a.0).then_with(||a.1[0].template.to_string().cmp(&b.1[0].template.to_string())));
 let mut out=grammar.clone();
 // A reused recursive production includes its actual closed native
 // function graph; retaining only the call expression would be unbound.
 for closure in retained.values().map(|(row,_,_)|&row["actualRecursiveClosureFunctions"]).chain(ranked.iter().map(|(_,rows,_)|&rows[0].closure)){
  if let Some(functions)=closure.as_object(){if out["functions"].is_null(){out["functions"]=json!({});}let all=out["functions"].as_object_mut().ok_or("E_TYPE: acquired recursive closure destination functions")?;for(k,v)in functions{if all.get(k).is_some_and(|old|old!=v){return Err("E_INTEGRITY: recursive abstraction callable identity collision".into());}all.insert(k.clone(),v.clone());}}
 }
 let productions=out["productions"].as_array_mut().ok_or("E_TYPE: acquired abstraction destination grammar")?;let mut receipts=BTreeMap::<String,Value>::new();
 for(id,(mut row,prior,support))in retained{let kind=row["resultType"].as_str().ok_or("E_TYPE: retained abstract result")?;let template=&row["valueFreeTypedMacroTemplate"];if add_production(productions,kind,template,&json!({}),&support)?!=id{return Err("E_INTEGRITY: retained reusable abstraction identity changed".into());}add_scoped_variables(productions,template,&support)?;
  row["actualPreviouslyQualifiedCarrier"]=prior;row["actualIndependentQualificationEstablished"]=json!(false);row["actualCurrentWholeProgramQualificationRequired"]=json!(true);receipts.insert(id,row);
 }
 for(_,selected,source_roots)in ranked{let first=&selected[0];let id=add_production(productions,&first.kind,&first.template,&json!({}),&source_roots)?;add_scoped_variables(productions,&first.template,&source_roots)?;
  let mut candidate=json!({"productionDigest":id,"resultType":first.kind,"originalSourceDependencyRoots":source_roots,"valueFreeTypedMacroTemplate":first.template,"actualIndependentFragmentWitnesses":selected.iter().map(|p|&p.witness).collect::<Vec<_>>(),"actualHeterogeneousTemplateIntersection":selected.iter().all(|p|p.witness["actualHeterogeneousTemplateSpecializationReplayed"]==true),"sourceIndependentOccurrences":selected.len(),"preservedInteriorOperationCount":first.operators,"typedAbstractOperandCount":first.holes,"actualIndependentQualificationEstablished":false,"concreteHistoricalValuesRetained":false});if first.closure.is_object(){candidate["actualRecursiveClosureFunctions"]=first.closure.clone();candidate["actualRecursiveClosureDigest"]=json!(sha(&first.closure.to_string()));}
  if let Some(prior)=receipts.get_mut(&id){if selected.len()>prior["actualIndependentFragmentWitnesses"].as_array().map_or(0,Vec::len){let retained_proof=prior["actualPreviouslyQualifiedCarrier"].clone();*prior=candidate;prior["actualPreviouslyQualifiedCarrier"]=retained_proof;}}else{receipts.insert(id,candidate);}
 }
 // Historical whole-carrier associations can prioritize which abstract
 // production is explored first on this actual fresh construction input
 // scope. They never remove a production or establish a causal rule.
 let mut scoped=BTreeMap::new();for(id,row)in &mut receipts{let disposition=super::super::experience_kernel::executable_scope_learning::macro_carrier_disposition(models,id,current);if let Some(predicted)=disposition{row["actualCurrentConstructionCarrierAssociationPrior"]=json!({"actualHistoricallyAssociatedCarrierOutcomePredicted":predicted,"standaloneMacroCausalAttributionEstablished":false,"actualCurrentOutcomeEstablished":false,"candidateNotDisqualified":true});scoped.insert(id.clone(),if predicted{0u8}else{2u8});}}
 if !scoped.is_empty(){let positions=productions.iter().enumerate().filter_map(|(i,r)|r["id"].as_str().filter(|id|receipts.contains_key(*id)).map(|_|i)).collect::<Vec<_>>();let mut macros=positions.iter().map(|i|productions[*i].clone()).collect::<Vec<_>>();macros.sort_by_key(|r|r["id"].as_str().and_then(|id|scoped.get(id)).copied().unwrap_or(1));for(i,r)in positions.into_iter().zip(macros){productions[i]=r;}}
 Ok((out,json!({"schema":"asterion.control.source-disjoint-program-abstraction-study/1","actualAcquiredCompositeProductions":receipts.into_values().collect::<Vec<_>>(),"actualHeterogeneousSourceInterpolationStudy":interpolant_study,"actualSourceAbstractionSearchIncomplete":resource.incomplete,"actualSourceAbstractionWorkConsumed":resource.steps,"actualSourceAbstractionCandidateMemoryBytes":resource.used,"heldOutcomeLabelsConsulted":false,"activationAuthorized":false,"externalEffectsAuthorized":false})))
}

/// A source-backed macro is only credited when the actual selected native
/// search derivation names it and the frozen entire program passes held
/// original evaluation. Candidate availability alone is not acquisition.
pub(super) fn qualify(study:&mut Value,candidate:&Value,assessment:&Value){if !study.is_object(){return;}let derivation=candidate["productionDerivation"].as_array().into_iter().flatten().filter_map(Value::as_str).chain(candidate["actualFieldFitConstructionReceipts"].as_array().into_iter().flatten().filter(|r|r["actualOriginalFieldFitMatched"]==true).flat_map(|r|r["actualSourceProductionDerivation"].as_array().into_iter().flatten().filter_map(Value::as_str))).chain(candidate["actualFrozenPartialProcedureComposition"]["actualGuardPrograms"].as_array().into_iter().flatten().filter(|r|r["actualFitRoutingEvidence"]["allObservedCasesMatched"]==true).flat_map(|r|r["productionDerivation"].as_array().into_iter().flatten().filter_map(Value::as_str))).collect::<BTreeSet<_>>();let passed=assessment["state"]=="evaluated"&&assessment["passed"]==true&&assessment["programDigest"]==candidate["programDigest"];
 let mut used=Vec::new();for row in study["actualAcquiredCompositeProductions"].as_array_mut().into_iter().flatten(){let selected=row["productionDigest"].as_str().is_some_and(|p|derivation.contains(p))&&(!row["actualRecursiveClosureFunctions"].is_object()||recursive_abstraction::used(&candidate["program"],&row["valueFreeTypedMacroTemplate"],&row["actualRecursiveClosureFunctions"]));row["actualSelectedNativeConstructionUsedProduction"]=json!(selected);row["actualIndependentQualificationEstablished"]=json!(selected&&passed);if selected&&passed{used.push(row["productionDigest"].clone());}}
 study["actualSourceDisjointQualifiedMacroDigests"]=json!(used);study["actualFrozenWholeProgramAssessmentDigest"]=assessment["resultDigest"].clone();study["actualFrozenProgramDigest"]=candidate["programDigest"].clone();
}

fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn pins(value:&Value)->BTreeSet<String>{value.as_array().into_iter().flatten().filter_map(Value::as_str).filter(|x|hex(x)).map(str::to_owned).collect()}
fn source_pins(row:&Value)->BTreeSet<String>{row["sourceSha256"].as_str().filter(|x|hex(x)).map(str::to_owned).into_iter().chain(pins(&row["originalIndependentWitnessSha256s"])).collect()}
fn roots(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).filter(|x|!x.is_empty()).map(str::to_owned).collect()}
fn validate_production(row:&Value,construction:&BTreeSet<String>,held:&BTreeSet<String>)->R<bool>{
 let Some(kind)=row["resultType"].as_str().filter(|x|*x=="any"||concrete(x))else{return Ok(false);};
 let template=&row["valueFreeTypedMacroTemplate"];if row["productionDigest"]!=engineering::digest("control.engineering.production",&json!({"type":kind,"template":template,"requires":{}}))?||row["concreteHistoricalValuesRetained"]!=false{return Ok(false);}
 let closure=&row["actualRecursiveClosureFunctions"];if recursive_abstraction::is_template(template){if !closure.is_object()||row["actualRecursiveClosureDigest"]!=sha(&closure.to_string())||!recursive_abstraction::valid(template,closure,kind)?{return Ok(false);}}else if closure.is_object(){return Ok(false);}
 let Some(witnesses)=row["actualIndependentFragmentWitnesses"].as_array().filter(|a|a.len()>=2)else{return Ok(false);};
 let mut seen=BTreeSet::new();let mut original_roots=BTreeSet::new();for witness in witnesses{
  let source=pins(&witness["originalSourceContentPins"]);let source_roots=roots(&witness["originalSourceRoots"]);
  if source.is_empty()||source_roots.is_empty()||!source.is_subset(construction)||!source.is_disjoint(held)||!source.is_disjoint(&seen)||!source_roots.is_disjoint(&original_roots)||witness["abstractTemplateDigest"]!=sha(&template.to_string())||witness["concreteValueLeavesRetained"]!=false||!witness["actualOriginalProgramSha256"].as_str().is_some_and(hex)||!witness["originalFragmentDigest"].as_str().is_some_and(hex){return Ok(false);}
  if closure.is_object()&&(witness["actualRecursiveClosureDigest"]!=row["actualRecursiveClosureDigest"]||witness["actualOriginalRecursiveEdgeClosure"]!=true||witness["actualStaticSourceAbstractionOnly"]!=true||witness["actualOriginalCallableNamesOrLiteralValuesRetainedInTemplate"]!=false){return Ok(false);}
  if row["actualHeterogeneousTemplateIntersection"]==true||witness["actualOriginalValueFreeTemplate"].is_object(){
   let original=&witness["actualOriginalValueFreeTemplate"];
   if row["actualHeterogeneousTemplateIntersection"]!=true||witness["actualHeterogeneousTemplateSpecializationReplayed"]!=true||
    witness["actualOriginalValueFreeTemplateDigest"]!=sha(&original.to_string())||!interpolants::is_specialization(template,original,kind){return Ok(false);}
  }
  seen.extend(source);original_roots.extend(source_roots);
 }
 Ok(original_roots==roots(&row["originalSourceDependencyRoots"]))
}
/// Retain only actually used source-disjoint productions from an actual
/// independently assessed whole computation. Qualification is conditional
/// on that exact carrier program, not standalone universal correctness.
pub(super) fn qualified_manifest(stage:&Value,body:&Value,study:&Value,candidate:&Value,assessment:&Value)->R<Value>{
 if study["actualFrozenWholeProgramAssessmentDigest"]!=assessment["resultDigest"]||study["actualFrozenProgramDigest"]!=candidate["programDigest"]||assessment["state"]!="evaluated"||assessment["passed"]!=true||assessment["programDigest"]!=candidate["programDigest"]{return Ok(Value::Null);}
 let proof=&stage["actualIndependentObservedInterfaceExpansion"]["body"];
 if proof["actualEvaluatedOriginalProgramDigest"]!=candidate["programDigest"]||proof["actualIndependentAssessmentResultDigest"]!=assessment["resultDigest"]||proof["actualIndependentEvidenceDigest"]!=assessment["evidenceDigest"]{return Ok(Value::Null);}
 let mut construction=pins(&body["originalSourceContentPins"]);construction.extend(stage["originalEvidenceSources"].as_array().into_iter().flatten().filter(|r|r["supportKind"]!="independent-assessment").flat_map(source_pins));
 let held=proof["originalIndependentSourcePins"].as_array().into_iter().flatten().flat_map(source_pins).collect::<BTreeSet<_>>();if construction.is_empty()||held.is_empty()||!construction.is_disjoint(&held){return Ok(Value::Null);}
 let qualified=study["actualSourceDisjointQualifiedMacroDigests"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();let mut rows=BTreeMap::new();
 for r in study["actualAcquiredCompositeProductions"].as_array().into_iter().flatten(){let Some(id)=r["productionDigest"].as_str().filter(|p|qualified.contains(*p))else{continue;};if r["actualSelectedNativeConstructionUsedProduction"]!=true||r["actualIndependentQualificationEstablished"]!=true||!validate_production(r,&construction,&held)?{continue;}
  let mut row=json!({"productionDigest":id,"resultType":r["resultType"],"originalSourceDependencyRoots":r["originalSourceDependencyRoots"],"valueFreeTypedMacroTemplate":r["valueFreeTypedMacroTemplate"],"actualIndependentFragmentWitnesses":r["actualIndependentFragmentWitnesses"],"actualHeterogeneousTemplateIntersection":r["actualHeterogeneousTemplateIntersection"]==true,"actualWholeCarrierIndependentQualificationEstablished":true,"standaloneAbstractionQualificationEstablished":false,"concreteHistoricalValuesRetained":false});if r["actualRecursiveClosureFunctions"].is_object(){if !recursive_abstraction::used(&candidate["program"],&r["valueFreeTypedMacroTemplate"],&r["actualRecursiveClosureFunctions"]){continue;}row["actualRecursiveClosureFunctions"]=r["actualRecursiveClosureFunctions"].clone();row["actualRecursiveClosureDigest"]=r["actualRecursiveClosureDigest"].clone();}rows.insert(id.to_owned(),row);
 }
 if rows.is_empty(){return Ok(Value::Null);}
 let body=json!({"schema":"asterion.control.independently-qualified-carrier-abstraction-manifest/1","actualCarrierStageProgramDigest":stage["programDigest"],"actualQualifiedOriginalWholeProgramDigest":candidate["programDigest"],"actualOriginalIndependentAssessmentResultDigest":assessment["resultDigest"],"actualOriginalIndependentAssessmentEvidenceDigest":assessment["evidenceDigest"],"originalConstructionContentPins":construction,"originalIndependentHeldContentPins":held,"actualQualifiedReusableProductions":rows.into_values().collect::<Vec<_>>(),"actualWholeCarrierIndependentQualificationEstablished":true,"standaloneAbstractionQualificationEstablished":false,"historicalValuesRetained":false,"activationAuthorized":false,"externalEffectsAuthorized":false});
 Ok(json!({"digest":sha(&body.to_string()),"body":body}))
}
/// Validate the exact original evaluator interface and source-qualified
/// abstraction carrier without consulting any archived invocation values.
fn validate_carrier_manifest(stage:&Value,manifest:&Value,interface:&Value,allowed_construction:&BTreeSet<String>)->R<()>{
 let b=&manifest["body"];let proof=&interface["body"];
 if proof["schema"]!="asterion.control.independently-observed-goal-skill-interface/1"||interface["digest"]!=asterion_store::operative::digest("control.native-skill.goal-evaluator-observed-interface",proof).map_err(|e|e.to_string())?||proof["actualFrozenWrappedProgramDigest"]!=stage["programDigest"]||proof["historicalHeldValuesRetained"]!=false||proof["heldLabelsUsedToConstructProgram"]!=false||proof["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: original abstraction evaluator interface proof changed".into());}
 let role=proof["actualOutputRecordRole"].as_str().ok_or("E_INTEGRITY: original abstraction carrier output role")?;let mut original=stage["program"].clone();
 if original["body"]["op"]!="record"||original["body"]["fields"].as_object().is_none_or(|f|f.len()!=1||!f.contains_key(role)){return Err("E_INTEGRITY: original abstraction carrier exact executable wrapper changed".into());}
 let unwrapped=original["body"]["fields"][role].take();original["body"]=unwrapped;
 if proof["actualEvaluatedOriginalProgramDigest"]!=engineering::digest("control.engineering.source",&original)?{return Err("E_INTEGRITY: original abstraction independently assessed computation changed".into());}
 if b["schema"]!="asterion.control.independently-qualified-carrier-abstraction-manifest/1"||manifest["digest"]!=sha(&b.to_string())||b["actualCarrierStageProgramDigest"]!=stage["programDigest"]||b["actualQualifiedOriginalWholeProgramDigest"]!=proof["actualEvaluatedOriginalProgramDigest"]||b["actualOriginalIndependentAssessmentResultDigest"]!=proof["actualIndependentAssessmentResultDigest"]||b["actualOriginalIndependentAssessmentEvidenceDigest"]!=proof["actualIndependentEvidenceDigest"]||b["actualWholeCarrierIndependentQualificationEstablished"]!=true||b["standaloneAbstractionQualificationEstablished"]!=false||b["historicalValuesRetained"]!=false||b["activationAuthorized"]!=false||b["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: exact independently qualified abstraction carrier changed".into());}
 let qualified_construction=pins(&b["originalConstructionContentPins"]);let held=pins(&b["originalIndependentHeldContentPins"]);let actual_held=proof["originalIndependentSourcePins"].as_array().into_iter().flatten().flat_map(source_pins).collect::<BTreeSet<_>>();
 if qualified_construction.is_empty()||held.is_empty()||!qualified_construction.is_subset(allowed_construction)||held!=actual_held||!qualified_construction.is_disjoint(&held){return Err("E_PROVENANCE: original abstraction qualification source scope changed".into());}
 let mut seen=BTreeSet::new();let rows=b["actualQualifiedReusableProductions"].as_array().filter(|a|!a.is_empty()).ok_or("E_EVIDENCE: original qualified abstraction productions")?;
 for r in rows{if r["actualWholeCarrierIndependentQualificationEstablished"]!=true||r["standaloneAbstractionQualificationEstablished"]!=false||!r["productionDigest"].as_str().is_some_and(|id|seen.insert(id.to_owned()))||!validate_production(r,&qualified_construction,&held)?||r["actualRecursiveClosureFunctions"].is_object()&&!recursive_abstraction::used(&original,&r["valueFreeTypedMacroTemplate"],&r["actualRecursiveClosureFunctions"]){return Err("E_INTEGRITY: original selected abstraction production changed".into());}}
 Ok(())
}
const HISTORY_SCHEMA:&str="asterion.control.historical-requalified-abstraction-carrier/1";
/// The host already authenticated the exact origin lease before this local
/// transfer. Persist one compact original carrier proof, not a growing chain
/// of old examples, invocations, or source permissions.
pub(super) fn rebased_history(stage:&Value,origin:&Value,origin_lease_digest:&str,authorized_content:&Value)->R<Value>{
 let (manifest,interface,original_carrier,first_export)=if let Some(current)=stage.get("actualQualifiedReusableAbstractionManifest"){
  (current,&stage["actualIndependentObservedInterfaceExpansion"],origin["digest"].clone(),json!(origin_lease_digest))
 }else if let Some(history)=stage.get("actualHistoricalQualifiedAbstractionCarrier"){
  let b=&history["body"];(&b["originalQualifiedAbstractionManifest"],&b["originalIndependentCarrierInterfaceProof"],b["actualOriginalCarrierCapsuleDigest"].clone(),b["actualOriginalCarrierFirstExportLeaseDigest"].clone())
 }else{return Ok(Value::Null);};
 let mb=&manifest["body"];let construction=pins(&mb["originalConstructionContentPins"]);let held=pins(&mb["originalIndependentHeldContentPins"]);let all=construction.union(&held).cloned().collect::<BTreeSet<_>>();let authorized=pins(authorized_content);
 if !hex(origin_lease_digest)||!origin["digest"].as_str().is_some_and(hex)||!original_carrier.as_str().is_some_and(hex)||!first_export.as_str().is_some_and(hex)||!all.is_subset(&authorized){return Err("E_PROVENANCE: original historical abstraction carrier is outside the authorized source lease".into());}
 validate_carrier_manifest(stage,manifest,interface,&construction)?;
 let body=json!({"schema":HISTORY_SCHEMA,"actualOriginalCarrierCapsuleDigest":original_carrier,"actualOriginalCarrierFirstExportLeaseDigest":first_export,"actualImmediateAuthorizedOriginCapsuleDigest":origin["digest"],"actualImmediateAuthorizedOriginLeaseDigest":origin_lease_digest,"actualUnchangedCarrierStageProgramDigest":stage["programDigest"],"actualOriginalHistoricalSourceContentPins":all,"originalQualifiedAbstractionManifest":manifest,"originalIndependentCarrierInterfaceProof":interface,"actualHistoricalAbstractionQualificationOnly":true,"actualFreshDestinationQualificationEstablished":false,"historicalSourceExampleValuesRetained":false,"originExecutionAuthorityTransferred":false,"externalEffectsAuthorized":false});
 Ok(json!({"digest":sha(&body.to_string()),"body":body}))
}
pub(super) fn validate_stage_manifest(stage:&Value,capsule_body:&Value)->R<()>{
 let mut construction=pins(&capsule_body["originalSourceContentPins"]);construction.extend(stage["originalEvidenceSources"].as_array().into_iter().flatten().filter(|r|r["supportKind"]!="independent-assessment").flat_map(source_pins));
 if let Some(manifest)=stage.get("actualQualifiedReusableAbstractionManifest"){validate_carrier_manifest(stage,manifest,&stage["actualIndependentObservedInterfaceExpansion"],&construction)?;}
 if let Some(history)=stage.get("actualHistoricalQualifiedAbstractionCarrier"){
  let b=&history["body"];let manifest=&b["originalQualifiedAbstractionManifest"];let interface=&b["originalIndependentCarrierInterfaceProof"];
  if b["schema"]!=HISTORY_SCHEMA||history["digest"]!=sha(&b.to_string())||b["actualUnchangedCarrierStageProgramDigest"]!=stage["programDigest"]||b["actualHistoricalAbstractionQualificationOnly"]!=true||b["actualFreshDestinationQualificationEstablished"]!=false||b["historicalSourceExampleValuesRetained"]!=false||b["originExecutionAuthorityTransferred"]!=false||b["externalEffectsAuthorized"]!=false||!["actualOriginalCarrierCapsuleDigest","actualOriginalCarrierFirstExportLeaseDigest","actualImmediateAuthorizedOriginCapsuleDigest","actualImmediateAuthorizedOriginLeaseDigest"].iter().all(|k|b[*k].as_str().is_some_and(hex)){return Err("E_INTEGRITY: carried historical abstraction origin proof changed".into());}
  if let Some(origin)=capsule_body.get("originProgramArtifactDigest"){if origin!=&b["actualImmediateAuthorizedOriginCapsuleDigest"]{return Err("E_PROVENANCE: carried abstraction immediate origin changed".into());}}
  let historical=pins(&b["actualOriginalHistoricalSourceContentPins"]);let mb=&manifest["body"];let original_fit=pins(&mb["originalConstructionContentPins"]);let original_held=pins(&mb["originalIndependentHeldContentPins"]);
  let inherited=pins(&capsule_body["originalSourceContentPins"]);let fresh=stage["originalEvidenceSources"].as_array().into_iter().flatten().flat_map(source_pins).collect::<BTreeSet<_>>();
  if historical.is_empty()||historical!=original_fit.union(&original_held).cloned().collect::<BTreeSet<_>>()||!historical.is_subset(&inherited)||!historical.is_disjoint(&fresh){return Err("E_PROVENANCE: historical abstraction evidence overlaps destination fresh source or is no longer inherited".into());}
  validate_carrier_manifest(stage,manifest,interface,&original_fit)?;
 }Ok(())
}
/// Old carrier proof is a grammar prior only when the current destination
/// graph really passed its own independent original outcome assessment.
/// Never promote the mere pre-assessment rebased executable.
pub(super) fn active_retained_manifest(stage:&Value)->(Value,Value){
 if let Some(current)=stage.get("actualQualifiedReusableAbstractionManifest"){return (current.clone(),Value::Null);}
 let h=&stage["actualHistoricalQualifiedAbstractionCarrier"];let b=&h["body"];let proof=&stage["actualIndependentObservedInterfaceExpansion"];let p=&proof["body"];
 if h.is_object()&&p["schema"]=="asterion.control.independently-observed-transfer-skill-interface/1"&&p["actualFrozenStageProgramDigest"]==stage["programDigest"]&&p["actualOriginCapabilityDigest"]==b["actualImmediateAuthorizedOriginCapsuleDigest"]&&p["wholeGraphOriginalOutcomeMatched"]==true&&p["individualStageIndependentlyQualified"]==false&&p["historicalHeldValuesRetained"]==false&&p["heldLabelsUsedToConstructProgram"]==false&&p["externalEffectsAuthorized"]==false{
  return (b["originalQualifiedAbstractionManifest"].clone(),json!({"actualHistoricalAbstractionCarrierDigest":h["digest"],"actualOriginalCarrierCapsuleDigest":b["actualOriginalCarrierCapsuleDigest"],"actualImmediateAuthorizedOriginCapsuleDigest":b["actualImmediateAuthorizedOriginCapsuleDigest"],"actualCurrentIndependentDestinationStageProofDigest":proof["digest"],"actualOriginalCarrierMacroStandaloneQualificationEstablished":false}));
 }
 (Value::Null,Value::Null)
}

/// Actual independent outcomes of a carrier using an abstract production
/// are evidence of context applicability, not proof that the abstraction
/// itself caused success or failure. Preserve selected production identity,
/// source lineage and exact complete carrier outcome references even when
/// the new carrier failed and will not be retained as a live skill.
pub(super) fn selected_carrier_outcome(study:&Value,candidate:&Value,assessment:&Value,construction:&BTreeSet<String>,held:&BTreeSet<String>,case_study:&Value)->R<Value>{
 if assessment["state"]!="evaluated"||assessment["complete"]!=true||!assessment["passed"].is_boolean()||assessment["programDigest"]!=candidate["programDigest"]||study["actualFrozenProgramDigest"]!=candidate["programDigest"]||study["actualFrozenWholeProgramAssessmentDigest"]!=assessment["resultDigest"]||construction.is_empty()||held.is_empty()||!construction.is_disjoint(held){return Ok(Value::Null);}
 let cases=&case_study["body"];if case_study["digest"]!=sha(&cases.to_string())||cases["actualEvaluatedProgramDigest"]!=candidate["programDigest"]||cases["actualNativeAssessmentDigest"]!=assessment["resultDigest"]||cases["actualOriginalFrozenAssessmentEvidenceDigest"]!=assessment["evidenceDigest"]||cases["actualFullOutcomePassed"]!=assessment["passed"]{return Ok(Value::Null);}
 let mut selected=BTreeMap::new();for row in study["actualAcquiredCompositeProductions"].as_array().into_iter().flatten(){
  if row["actualSelectedNativeConstructionUsedProduction"]!=true||row["actualIndependentQualificationEstablished"]!=assessment["passed"]||!validate_production(row,construction,held)?{continue;}
  let Some(id)=row["productionDigest"].as_str().filter(|x|hex(x))else{continue;};let original=row["actualIndependentFragmentWitnesses"].as_array().unwrap();let origins=original.iter().flat_map(|w|pins(&w["originalSourceContentPins"])).collect::<BTreeSet<_>>();
  let body=json!({"productionDigest":id,"resultType":row["resultType"],"actualOriginalAbstractTemplateDigest":sha(&row["valueFreeTypedMacroTemplate"].to_string()),"actualOriginalFragmentWitnessSetDigest":sha(&row["actualIndependentFragmentWitnesses"].to_string()),"actualOriginalMacroSourceContentPins":origins,"actualOriginalMacroSourceRoots":row["originalSourceDependencyRoots"],"actualCarrierProgramDigest":candidate["programDigest"],"actualCarrierIndependentAssessmentDigest":assessment["resultDigest"],"actualCarrierIndependentCaseStudyDigest":case_study["digest"],"actualSelectedCarrierUsedProduction":true,"actualWholeCarrierIndependentOutcomePassed":assessment["passed"],"standaloneMacroCausalAttributionEstablished":false,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
  selected.insert(id.to_owned(),json!({"digest":sha(&body.to_string()),"body":body}));
 }
 if selected.is_empty(){return Ok(Value::Null);}let body=json!({"schema":"asterion.control.actual-source-abstract-production-carrier-outcome/1","actualCarrierProgramDigest":candidate["programDigest"],"actualCarrierIndependentAssessmentDigest":assessment["resultDigest"],"actualCarrierIndependentEvidenceDigest":assessment["evidenceDigest"],"actualCarrierIndependentCaseStudyDigest":case_study["digest"],"actualSelectedProductionCarrierComparisons":selected.into_values().collect::<Vec<_>>(),"actualOriginalConstructionSourceContentPins":construction,"actualOriginalIndependentHeldSourceContentPins":held,"standaloneMacroCausalAttributionEstablished":false,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
 Ok(json!({"digest":sha(&body.to_string()),"body":body}))
}

/// Value/name-free executable architecture identity for fit-frontier
/// diversity. This is a conservative structural comparator, not a proof
/// that two programs are equivalent or causally different.
pub(super) fn mechanism_graph_identity(program:&Value)->String{
 fn scalar(v:&Value)->Value{match v{Value::Null=>json!("null"),Value::Bool(_)=>json!("boolean"),Value::Number(n)=>json!(if n.is_i64()||n.is_u64(){"integer"}else{"number"}),Value::String(_)=>json!("string"),Value::Array(a)=>json!(["array",a.iter().map(scalar).collect::<Vec<_>>()]),Value::Object(o)=>{let mut fields=o.values().map(scalar).collect::<Vec<_>>();fields.sort_by_key(Value::to_string);json!(["record",fields])}}}
 struct Walk<'a>{functions:&'a Value,input_roles:BTreeMap<String,usize>,next_binding:usize,active:Vec<String>,memo:BTreeMap<String,Value>}
 impl Walk<'_>{
  fn binding(&mut self,env:&mut BTreeMap<String,usize>,name:&str)->usize{let id=self.next_binding;self.next_binding+=1;env.insert(name.into(),id);id}
  fn expression(&mut self,v:&Value,env:&BTreeMap<String,usize>)->Value{
   let Some(op)=v["op"].as_str()else{return match v{Value::Array(a)=>json!(a.iter().map(|x|self.expression(x,env)).collect::<Vec<_>>()),Value::Object(o)=>{let mut children=o.values().map(|x|self.expression(x,env)).collect::<Vec<_>>();children.sort_by_key(Value::to_string);json!(children)},_=>scalar(v)};};
   match op{
    "const"=>json!(["literal-role",scalar(&v["value"])]),
    "input"=>{let p=v["path"].as_str().unwrap_or("");let n=self.input_roles.len();let id=*self.input_roles.entry(p.into()).or_insert(n);json!(["external-input",id,p.matches('/').count()])},
    "var"=>json!(["bound-role",env.get(v["name"].as_str().unwrap_or("")).copied()]),
    "get"=>json!(["field-selection",v["path"].as_str().unwrap_or("").matches('/').count(),self.expression(&v["value"],env)]),
    "record"=>{let mut fields=v["fields"].as_object().into_iter().flatten().map(|(_,x)|self.expression(x,env)).collect::<Vec<_>>();fields.sort_by_key(Value::to_string);json!(["record-construction",fields])},
    "let"=>{let mut local=env.clone();let mut bindings=Vec::new();for b in v["bindings"].as_array().into_iter().flatten(){let value=self.expression(&b["value"],&local);let id=self.binding(&mut local,b["name"].as_str().unwrap_or(""));bindings.push(json!([id,value]));}json!(["let",bindings,self.expression(&v["body"],&local)])},
    "map"|"filter"|"fold"|"group"|"sort"|"unique"|"iterate"=>{
     let mut local=env.clone();let mut before=Vec::new();for k in ["value","initial","maximum"]{if let Some(source)=v.get(k){before.push(json!([k,self.expression(source,env)]));}}
     let mut roles=Vec::new();if op=="iterate"{for(field,default)in [("stateName","state"),("indexName","iteration")]{roles.push(json!([field,self.binding(&mut local,v[field].as_str().unwrap_or(default))]));}}
     else{let implicit=matches!(op,"sort"|"unique");roles.push(json!(["element",self.binding(&mut local,if implicit{"item"}else{v["itemName"].as_str().unwrap_or("item")})]));if !implicit{roles.push(json!(["index",self.binding(&mut local,v["indexName"].as_str().unwrap_or("index"))]));}if op=="fold"{roles.push(json!(["carried-state",self.binding(&mut local,v["accumulatorName"].as_str().unwrap_or("acc"))]));}}
     let mut after=Vec::new();for k in ["key","condition","body"]{if let Some(child)=v.get(k){after.push(json!([k,self.expression(child,&local)]));}}let flags=v.as_object().into_iter().flatten().filter(|(_,r)|r.is_boolean()).map(|(k,r)|(k,r)).collect::<BTreeMap<_,_>>();json!([op,before,roles,after,flags])
    },
    "call"=>{let args=v["args"].as_array().into_iter().flatten().map(|a|self.expression(a,env)).collect::<Vec<_>>();let name=v["name"].as_str().unwrap_or("").to_owned();
     let callee=if let Some(i)=self.active.iter().position(|f|f==&name){json!(["recursive-call",self.active.len()-i])}
      else if let Some(prior)=self.memo.get(&name){prior.clone()}else if let Some(f)=self.functions.get(&name).cloned(){self.active.push(name.clone());let mut local=BTreeMap::new();let params=f["parameters"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|p|self.binding(&mut local,p)).collect::<Vec<_>>();let body=self.expression(&f["body"],&local);self.active.pop();let shape=json!(["callable-graph",sha(&json!([params,body]).to_string())]);self.memo.insert(name,shape.clone());shape}else{json!("unresolved-callable")};json!(["call",args,callee])
    },
    _=>{let mut fields=Vec::new();for(k,x)in v.as_object().into_iter().flatten(){if k=="op"{continue;}if k=="operator"||x.is_boolean(){fields.push(json!([k,x]));}else if k=="pattern"{fields.push(json!([k,scalar(x)]));}else if x.is_object()||x.is_array(){fields.push(json!([k,self.expression(x,env)]));}else{fields.push(json!([k,scalar(x)]));}}json!([op,fields])}
   }
  }
 }
 let mut w=Walk{functions:&program["functions"],input_roles:BTreeMap::new(),next_binding:0,active:vec![],memo:BTreeMap::new()};let body=w.expression(&program["body"],&BTreeMap::new());sha(&json!([program["numericPolicy"],body]).to_string())
}
