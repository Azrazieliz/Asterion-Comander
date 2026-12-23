//! Source-bound, executable product contracts. Independent state oracle and
//! prospective workflow cases are derived from exact user requirement clauses,
//! not from generated implementation code. The current supported typed state
//! algebra is deliberately explicit; other clauses remain unresolved.
use super::{digest,nonempty,resident_bytes};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Field{pub name:String,pub kind:String,pub unique:bool,pub source:String,#[serde(default,skip_serializing_if="Option::is_none")]pub initial:Option<Value>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Entity{pub name:String,pub fields:BTreeMap<String,Field>,pub key:String,pub source:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Relation{pub entity:String,pub field:String,pub target:String,pub target_key:String,pub source:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
pub(super) struct Operation{pub kind:String,pub entity:String,pub field:Option<String>,pub source:String,#[serde(default,skip_serializing_if="Option::is_none")]pub aggregate:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Spec{pub entities:BTreeMap<String,Entity>,pub relations:Vec<Relation>,pub operations:Vec<Operation>,pub workflows:BTreeMap<String,super::system_workflows::Workflow>,pub persistent:bool,pub persistence_source:Option<String>,pub original_root:String,pub original_sha:String,pub requirements:Vec<Value>,pub unresolved:Vec<Value>,#[serde(default,skip_serializing_if="Vec::is_empty")]pub assumptions:Vec<Value>}
fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn ident(s:&str)->bool{!s.is_empty()&&s.chars().enumerate().all(|(i,c)|if i==0{c.is_ascii_alphabetic()}else{c.is_ascii_alphanumeric()||c=='_'})}
fn words(s:&str)->Vec<String>{s.split(|c:char|!c.is_alphanumeric()&&c!='_').filter(|v|!v.is_empty()).map(str::to_lowercase).collect()}
fn source_clauses(original:&str)->Vec<(usize,usize,&str)>{
 let mut result=vec![];let mut start=0;
 for (i,c) in original.char_indices(){if matches!(c,'.'|';'|'\n'){
  let part=&original[start..i];let trim=part.trim();if !trim.is_empty(){let a=start+part.len()-part.trim_start().len();result.push((a,a+trim.len(),trim));}start=i+c.len_utf8();
 }}let part=&original[start..];let trim=part.trim();if !trim.is_empty(){let a=start+part.len()-part.trim_start().len();result.push((a,a+trim.len(),trim));}result
}
fn entity_key(s:&str,entities:&BTreeMap<String,Entity>)->Option<String>{
 if entities.contains_key(s){return Some(s.to_owned());}
 if let Some(base)=s.strip_suffix("ies"){let x=format!("{base}y");if entities.contains_key(&x){return Some(x);}}
 if let Some(base)=s.strip_suffix('s'){if entities.contains_key(base){return Some(base.to_owned());}}
 None
}
fn field_type(s:&str)->Option<&'static str>{match s{"string"|"text"=>Some("string"),"integer"|"int"|"number"=>Some("integer"),"boolean"|"bool"=>Some("boolean"),_=>None}}
fn entity_declaration(w:&[String],source:&str)->Option<Entity>{
 let i=if matches!(w.first()?.as_str(),"each"|"every"|"a"|"an"|"entity"){1}else{0};
 let name=w.get(i)?.clone();if !ident(&name)||!matches!(w.get(i+1)?.as_str(),"has"|"have"|"contains"|"with"){return None;}
 let mut fields=BTreeMap::new();let mut j=i+2;while j<w.len(){
  while w.get(j).is_some_and(|s|matches!(s.as_str(),"a"|"an"|"and"|"required")){j+=1;}
  if j==w.len(){break;}let unique=w[j]=="unique";if unique{j+=1;}
  let kind=field_type(w.get(j)?)?.to_owned();let field=w.get(j+1)?.clone();j+=2;
  if !ident(&field)||fields.insert(field.clone(),Field{name:field,kind,unique,source:source.into(),initial:None}).is_some(){return None;}
 }
 let keys=fields.values().filter(|f|f.unique).map(|f|f.name.clone()).collect::<Vec<_>>();
 // A primary identity is required for mutable state. Multiple unique
 // fields need an explicit key designation; do not silently pick one.
 if fields.is_empty()||keys.len()!=1{return None;}
 Some(Entity{name,fields,key:keys[0].clone(),source:source.into()})
}
fn operation_word(w:&str)->Option<&'static str>{match w{"create"|"add"|"register"=>Some("create"),"update"|"edit"|"modify"=>Some("update"),"delete"|"remove"=>Some("delete"),"list"|"show"=>Some("list"),"find"|"lookup"|"retrieve"=>Some("find"),_=>None}}
fn operation_clause(w:&[String],entities:&BTreeMap<String,Entity>,source:&str)->Option<Vec<Operation>>{
 let mut i=0;if w.get(i).is_some_and(|v|v=="allow"){i+=1;}let mut kinds=vec![operation_word(w.get(i)?)?];i+=1;
 while let Some(word)=w.get(i){if word=="and"&&w.get(i+1).and_then(|v|operation_word(v)).is_some(){i+=1;continue;}
  if let Some(op)=operation_word(word){kinds.push(op);i+=1;}else{break;}
 }
 let mut names=vec![];while let Some(word)=w.get(i){
  if word=="by"{break;}if word=="and"||word=="the"||word=="a"||word=="an"{i+=1;continue;}
  names.push(entity_key(word,entities)?);i+=1;
 }
 if names.is_empty(){return None;}
 let field=if w.get(i).is_some_and(|s|s=="by"){i+=1;let field=w.get(i)?.clone();i+=1;Some(field)}else{None};
 if i!=w.len(){return None;}
 let mut out=vec![];for entity in names{for kind in &kinds{
  if field.is_some()&&!matches!(*kind,"list"|"find"){return None;}
  let field=if *kind=="find"&&field.is_none(){Some(entities[&entity].key.clone())}else{field.clone()};
  if field.as_ref().is_some_and(|f|!entities[&entity].fields.contains_key(f)){return None;}
  out.push(Operation{kind:(*kind).into(),entity:entity.clone(),field,source:source.into(),aggregate:None});
 }}Some(out)
}
// Aggregate contracts use an explicitly requested typed field and optional
// group filter. No sum is inferred from an unidentified numeric attribute.
fn aggregate_clause(w:&[String],entities:&BTreeMap<String,Entity>,source:&str)->Option<Operation>{
 let kind=w.first()?.as_str();if !matches!(kind,"count"|"sum"){return None;}
 let by=w.iter().position(|v|v=="by").unwrap_or(w.len());
 let (entity,aggregate)=if kind=="count"{
  if by!=2{return None;}(entity_key(&w[1],entities)?,None)
 }else{
  if by!=4||!matches!(w[2].as_str(),"in"|"of"){return None;}
  let entity=entity_key(&w[3],entities)?;
  if entities[&entity].fields.get(&w[1])?.kind!="integer"{return None;}
  (entity,Some(w[1].clone()))
 };
 let field=if by<w.len(){if by+2!=w.len()||!entities[&entity].fields.contains_key(&w[by+1]){return None;}Some(w[by+1].clone())}else{None};
 Some(Operation{kind:kind.into(),entity,field,source:source.into(),aggregate})
}
pub(super) fn derive(original:&str,root:&str,c:&AtomicBool)->Result<Spec,String>{
 let mut spec=Spec{entities:BTreeMap::new(),relations:vec![],operations:vec![],workflows:BTreeMap::new(),persistent:false,persistence_source:None,original_root:root.into(),original_sha:hash(original),requirements:vec![],unresolved:vec![],assumptions:vec![]};
 let mut pending=vec![];
 for (a,b,text) in source_clauses(original){if c.load(Ordering::Acquire){return Err("E_CANCELLED: product system requirement".into());}
  let source=digest("control.system.original-requirement",&json!({"root":root,"start":a,"end":b,"text":text}))?;
  let w=words(text);let row=json!({"id":source,"sourceRoot":root,"sourceSpan":[a,b],"text":text});
  if let Some(entity)=entity_declaration(&w,&source){
   if spec.entities.insert(entity.name.clone(),entity).is_some(){return Err("E_PRODUCT: conflicting original entity declarations".into());}
   spec.requirements.push(json!({"source":row,"role":"entity-schema"}));
  }else if let Some(workflow)=super::system_workflows::declaration(&w,&source){
   if spec.workflows.insert(workflow.name.clone(),workflow).is_some(){return Err("E_PRODUCT: conflicting original workflow declarations".into());}
   spec.requirements.push(json!({"source":row,"role":"typed-workflow-contract"}));
  }else{pending.push((w,row,source));}
 }
 pending.sort_by_key(|(w,_,_)|if w.len()==5&&w[2]=="references"&&spec.workflows.contains_key(&w[0]){0}else if w.first().is_some_and(|v|matches!(v.as_str(),"require"|"on")){2}else{1});
 for (w,row,source) in pending{if c.load(Ordering::Acquire){return Err("E_CANCELLED: product relation or operation".into());}
  match super::system_workflows::attach(&w,&spec.entities,&mut spec.workflows,&source){
   Ok(Some(role))=>{spec.requirements.push(json!({"source":row,"role":role}));continue;},
   Ok(None)=>{},Err(error)=>{spec.unresolved.push(json!({"source":row,"reason":error}));continue;},
  }
  let i=if w.first().is_some_and(|v|matches!(v.as_str(),"each"|"every"|"a"|"an")){1}else{0};
  if w.len()==i+5&&w.get(i+2).is_some_and(|v|v=="references"){
   let Some(entity)=entity_key(&w[i],&spec.entities)else{spec.unresolved.push(row);continue;};
   let Some(target)=entity_key(&w[i+3],&spec.entities)else{spec.unresolved.push(row);continue;};
   let field=&w[i+1];let target_key=&w[i+4];
   if target_key!=&spec.entities[&target].key||spec.entities[&entity].fields.get(field).zip(spec.entities[&target].fields.get(target_key)).is_none_or(|(a,b)|a.kind!=b.kind){spec.unresolved.push(row);continue;}
   spec.relations.push(Relation{entity,field:field.clone(),target,target_key:target_key.clone(),source});spec.requirements.push(json!({"source":row,"role":"referential-integrity"}));continue;
  }
  if let Some(op)=aggregate_clause(&w,&spec.entities,&source){
   if !spec.operations.iter().any(|old|old.kind==op.kind&&old.entity==op.entity&&old.field==op.field&&old.aggregate==op.aggregate){spec.operations.push(op);}
   spec.requirements.push(json!({"source":row,"role":"derived-state-summary"}));continue;
  }
  if let Some(ops)=operation_clause(&w,&spec.entities,&source){
   for op in ops{if !spec.operations.iter().any(|old|old.kind==op.kind&&old.entity==op.entity&&old.field==op.field){spec.operations.push(op);}}
   spec.requirements.push(json!({"source":row,"role":"state-operation"}));continue;
  }
  if w.first().is_some_and(|v|matches!(v.as_str(),"persist"|"save"|"store"))&&w.iter().any(|v|matches!(v.as_str(),"restart"|"restarts"|"disk"|"durably"|"persistent")){
   let names=w.iter().skip(1).filter_map(|v|entity_key(v,&spec.entities)).collect::<BTreeSet<_>>();
   if w.iter().any(|v|v=="all")||names.len()==spec.entities.len(){spec.persistent=true;spec.persistence_source=Some(source);spec.requirements.push(json!({"source":row,"role":"durable-store"}));continue;}
  }
  if w.first().is_some_and(|v|matches!(v.as_str(),"build"|"design"|"make"|"create"))&&w.iter().any(|v|matches!(v.as_str(),"app"|"application"|"software"|"system"))&&w.len()<=8{
   spec.requirements.push(json!({"source":row,"role":"product-target"}));continue;
  }
  spec.unresolved.push(row);
 }
 Ok(spec)
}
pub(super) fn order(spec:&Spec)->Result<Vec<String>,String>{
 let mut ready=vec![];let mut remaining=spec.entities.keys().cloned().collect::<BTreeSet<_>>();
 while !remaining.is_empty(){
  let Some(next)=remaining.iter().find(|name|spec.relations.iter().filter(|r|&r.entity==*name).all(|r|ready.contains(&r.target))).cloned()else{return Err("E_PRODUCT: required referential cycle needs a reviewed initialization strategy".into());};
  remaining.remove(&next);ready.push(next);
 }Ok(ready)
}
pub(super) type State=BTreeMap<String,BTreeMap<String,Value>>;
fn empty_state(spec:&Spec)->State{spec.entities.keys().map(|n|(n.clone(),BTreeMap::new())).collect()}
pub(super) fn key(v:&Value)->String{match v{Value::String(s)=>format!("s:{s}"),Value::Bool(b)=>format!("b:{b}"),Value::Number(n)=>format!("i:{n}"),_=>v.to_string()}}
pub(super) fn valid(field:&Field,v:&Value)->bool{match field.kind.as_str(){"string"=>v.is_string(),"integer"=>v.as_i64().is_some_and(|n|i32::try_from(n).is_ok()),"boolean"=>v.is_boolean(),_=>false}}
fn snapshot(s:&State)->Value{json!(s.iter().map(|(name,rows)|(name.clone(),rows.values().cloned().collect::<Vec<_>>())).collect::<BTreeMap<_,_>>())}
pub(super) fn error(code:&str)->Value{json!({"ok":false,"error":code})}
fn matching_operation(spec:&Spec,entity:&str,kind:&str,filter:Option<&str>)->bool{spec.operations.iter().any(|r|r.entity==entity&&r.kind==kind&&r.field.as_deref()==filter)}
fn oracle(spec:&Spec,state:&mut State,command:&Value)->Value{
 if command["action"]=="workflow"{return super::system_workflows::execute(spec,state,command);}
 if command["action"]=="restart"{return if spec.persistent{json!({"ok":true,"restarted":true})}else{error("persistence-unavailable")};}
 let Some(entity)=command["entity"].as_str().and_then(|n|spec.entities.get(n))else{return error("unknown-entity");};let action=command["action"].as_str().unwrap_or("");let field=command["field"].as_str();
 if !matching_operation(spec,&entity.name,action,field){return error("unknown-operation");}
 let rows=&state[&entity.name];
 if matches!(action,"count"|"sum"){
  let aggregate=command["aggregateField"].as_str();
  if !spec.operations.iter().any(|op|op.entity==entity.name&&op.kind==action&&op.field.as_deref()==field&&op.aggregate.as_deref()==aggregate){return error("unknown-operation");}
  if let Some(f)=field{if !entity.fields.get(f).is_some_and(|d|valid(d,&command["value"])){return error("invalid-type");}}
  let mut total=0i64;for record in rows.values().filter(|r|field.is_none_or(|f|r[f]==command["value"])){
   let value=if action=="count"{1}else{record[aggregate.unwrap()].as_i64().unwrap()};let Some(sum)=total.checked_add(value)else{return error("aggregate-overflow");};total=sum;
  }
  return json!({"ok":true,"value":total});
 }
 if matches!(action,"list"|"find"){
  if let Some(f)=field{if !entity.fields.get(f).is_some_and(|d|valid(d,&command["value"])){return error("invalid-type");}}
  let found=rows.values().filter(|r|field.is_none_or(|f|r[f]==command["value"])).cloned().collect::<Vec<_>>();
  return json!({"ok":true,"records":found});
 }
 let mut next=state.clone();
 if action=="create"{
  let Some(input)=command["values"].as_object()else{return error("invalid-values");};let mut values=input.clone();
  if values.keys().any(|k|!entity.fields.contains_key(k)){return error("invalid-field");}
  for field in entity.fields.values(){if let Some(initial)=&field.initial{
   if values.get(&field.name).is_some_and(|v|v!=initial){return error("fixed-initial-field");}
   values.entry(field.name.clone()).or_insert_with(||initial.clone());
  }}
  if entity.fields.keys().any(|k|!values.contains_key(k)){return error("missing-field");}
  if entity.fields.values().any(|f|!valid(f,&values[&f.name])){return error("invalid-type");}
  let k=key(&values[&entity.key]);if rows.contains_key(&k){return error("duplicate-key");}
  for r in spec.relations.iter().filter(|r|r.entity==entity.name){if !state[&r.target].contains_key(&key(&values[&r.field])){return error("foreign-key");}}
  next.get_mut(&entity.name).unwrap().insert(k,Value::Object(values.clone()));
 }else{
  let key_value=&command["key"];if !valid(&entity.fields[&entity.key],key_value){return error("invalid-type");}
  let k=key(key_value);let Some(original)=rows.get(&k)else{return error("not-found");};
  if action=="delete"{
   for r in spec.relations.iter().filter(|r|r.target==entity.name){if state[&r.entity].values().any(|v|v[&r.field]==*key_value){return error("referenced");}}
   next.get_mut(&entity.name).unwrap().remove(&k);
  }else if action=="update"{
   let Some(values)=command["values"].as_object()else{return error("invalid-values");};let mut changed=original.clone();
   for (name,value) in values{let Some(field)=entity.fields.get(name)else{return error("invalid-field");};
    if name==&entity.key{return error("immutable-key");}if !valid(field,value){return error("invalid-type");}changed[name]=value.clone();}
   for r in spec.relations.iter().filter(|r|r.entity==entity.name){if !state[&r.target].contains_key(&key(&changed[&r.field])){return error("foreign-key");}}
   next.get_mut(&entity.name).unwrap().insert(k,changed);
  }else{return error("unknown-operation");}
 }
 *state=next;json!({"ok":true})
}
fn sample(f:&Field,seed:u64)->Value{match f.kind.as_str(){"string"=>json!(format!("{}_{}",f.name,seed)),"integer"=>json!((seed%7000+1)as i64),"boolean"=>json!(seed%2==0),_=>Value::Null}}
fn case(spec:&Spec,ordered:&[String],part:&str,serial:u64,c:&AtomicBool)->Result<Value,String>{
 let identity=digest("control.system.spec-derived-scenario",&json!({"source":spec.original_sha,"partition":part,"ordinal":serial}))?;
 let seed=u64::from_str_radix(&identity[..12],16).map_err(|e|e.to_string())?;
 let mut state=empty_state(spec);let mut commands=vec![];let mut rows=BTreeMap::<String,Value>::new();
 for (i,name) in ordered.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: prospective workflow generation".into());}
  let entity=&spec.entities[name];let ordinal=seed.saturating_add(i as u64*19);let mut record=json!(entity.fields.iter().map(|(k,f)|(k.clone(),f.initial.clone().unwrap_or_else(||sample(f,ordinal)))).collect::<BTreeMap<_,_>>());
  for r in spec.relations.iter().filter(|r|&r.entity==name){if let Some(parent)=rows.get(&r.target){record[&r.field]=parent[&r.target_key].clone();}}
  rows.insert(name.clone(),record.clone());
  if matching_operation(spec,name,"create",None){
   let mut create_values=record.clone();for f in entity.fields.values().filter(|f|f.initial.is_some()){create_values.as_object_mut().unwrap().remove(&f.name);}
   commands.push(json!({"action":"create","entity":name,"values":create_values}));
   commands.push(json!({"action":"create","entity":name,"values":create_values}));
   let mut missing=create_values.clone();missing.as_object_mut().unwrap().remove(&entity.key);
   commands.push(json!({"action":"create","entity":name,"values":missing}));
   if let Some(r)=spec.relations.iter().find(|r|&r.entity==name){
    let mut invalid=create_values.clone();invalid[&entity.key]=sample(&entity.fields[&entity.key],ordinal+7);invalid[&r.field]=sample(&entity.fields[&r.field],ordinal+999);
    if invalid[&r.field]!=record[&r.field]{commands.push(json!({"action":"create","entity":name,"values":invalid}));}
   }
  }
  if matching_operation(spec,name,"create",None){for f in entity.fields.values().filter(|f|f.initial.is_some()){
   let mut invalid=record.clone();let original=f.initial.as_ref().unwrap();let value=match original{Value::Bool(b)=>json!(!b),Value::Number(n)=>json!(n.as_i64().unwrap_or(0)+1),Value::String(s)=>json!(format!("{s}_different")),_=>continue};invalid[&f.name]=value;
   commands.push(json!({"action":"create","entity":name,"values":invalid}));
  }}
  if matching_operation(spec,name,"update",None){
   let mut patch=serde_json::Map::new();for (field,definition)in &entity.fields{if field!=&entity.key&&!spec.relations.iter().any(|r|r.entity==*name&&r.field==*field){patch.insert(field.clone(),sample(definition,ordinal+33));}}
   if !patch.is_empty(){commands.push(json!({"action":"update","entity":name,"key":record[&entity.key],"values":patch}));}
   commands.push(json!({"action":"update","entity":name,"key":sample(&entity.fields[&entity.key],ordinal+55),"values":{}}));
   commands.push(json!({"action":"update","entity":name,"key":record[&entity.key],"values":{(entity.key.clone()):sample(&entity.fields[&entity.key],ordinal+6)}}));
  }
  for op in spec.operations.iter().filter(|op|op.entity==*name&&matches!(op.kind.as_str(),"find"|"list")){
   let mut query=json!({"action":op.kind,"entity":name});if let Some(field)=&op.field{query["field"]=json!(field);query["value"]=record[field].clone();}commands.push(query);
  }
 }
 // Evaluate actual derived summaries against a second record in the same
 // grouping, another group when a referential target exists, and no match.
 for (index,op) in spec.operations.iter().filter(|op|matches!(op.kind.as_str(),"count"|"sum")).enumerate(){
  let entity=&spec.entities[&op.entity];let row=&rows[&op.entity];let mut same=row.clone();
  same[&entity.key]=sample(&entity.fields[&entity.key],seed+4000+index as u64*13);
  if let Some(a)=&op.aggregate{same[a]=sample(&entity.fields[a],seed+4100+index as u64);}
  let mut query=json!({"action":op.kind,"entity":op.entity});if let Some(a)=&op.aggregate{query["aggregateField"]=json!(a);}
  if let Some(f)=&op.field{query["field"]=json!(f);query["value"]=row[f].clone();}
  commands.push(query.clone());
  if matching_operation(spec,&entity.name,"create",None){
   commands.push(json!({"action":"create","entity":entity.name,"values":same}));commands.push(query.clone());
  }
  if let Some(f)=&op.field{
   if let Some(rel)=spec.relations.iter().find(|r|r.entity==entity.name&&r.field==*f){
    let target=&spec.entities[&rel.target];let mut group=rows[&rel.target].clone();
    group[&rel.target_key]=sample(&target.fields[&rel.target_key],seed+6000+index as u64*19);
    let mut other=row.clone();other[&entity.key]=sample(&entity.fields[&entity.key],seed+7000+index as u64*19);other[f]=group[&rel.target_key].clone();
    if let Some(a)=&op.aggregate{other[a]=sample(&entity.fields[a],seed+8000+index as u64);}
    if group[&rel.target_key]!=rows[&rel.target][&rel.target_key]&&other[&entity.key]!=row[&entity.key]&&other[&entity.key]!=same[&entity.key]{
     commands.push(json!({"action":"create","entity":target.name,"values":group}));
     commands.push(json!({"action":"create","entity":entity.name,"values":other}));
     commands.push(query.clone());let mut alternative=query.clone();alternative["value"]=group[&rel.target_key].clone();commands.push(alternative);
    }
   }
   let mut no_match=query.clone();no_match["value"]=sample(&entity.fields[f],seed+5000+index as u64);
   if no_match["value"]!=row[f]{commands.push(no_match);}
   let mut bad=query.clone();bad["value"]=Value::Null;commands.push(bad);
  }
  if op.kind=="sum"{let mut bad=query.clone();bad["aggregateField"]=json!(entity.key);if bad!=query{commands.push(bad);}}
 }
 // Generate prospective multi-record workflows from the source bindings
 // and preconditions. Secondary referenced records are distinct original
 // spec-derived values, and all final expected states come from the oracle.
 let mut secondary=BTreeMap::<String,Value>::new();
 for flow in spec.workflows.values(){
  let mut seen=BTreeMap::<String,usize>::new();let mut args=serde_json::Map::new();
  for (i,(name,field)) in flow.inputs.iter().enumerate(){args.insert(name.clone(),sample(field,seed+500+i as u64));}
  for binding in flow.bindings.values(){
   let entity=&spec.entities[&binding.entity];let selected=seen.entry(binding.entity.clone()).or_insert(0);
   let reference=if *selected==0{rows[&binding.entity].clone()}else{
    if !secondary.contains_key(&binding.entity){
     let mut row=json!(entity.fields.iter().map(|(k,f)|(k.clone(),f.initial.clone().unwrap_or_else(||sample(f,seed+2000+entity.name.len()as u64)))).collect::<BTreeMap<_,_>>());
     for r in spec.relations.iter().filter(|r|r.entity==binding.entity){row[&r.field]=rows[&r.target][&r.target_key].clone();}
     if row[&entity.key]==rows[&binding.entity][&entity.key]{let old=&rows[&binding.entity][&entity.key];row[&entity.key]=match old{Value::Bool(b)=>json!(!b),Value::Number(n)=>json!(n.as_i64().unwrap_or(0).saturating_add(1)),Value::String(s)=>json!(format!("{s}_next")),_=>old.clone()};}
     if row[&entity.key]!=rows[&binding.entity][&entity.key]{
      commands.push(json!({"action":"create","entity":binding.entity,"values":row}));secondary.insert(binding.entity.clone(),row.clone());
     }else{secondary.insert(binding.entity.clone(),rows[&binding.entity].clone());}
    }secondary[&binding.entity].clone()
   };*selected+=1;args.insert(binding.parameter.clone(),reference[&binding.key].clone());
  }
  let mut predicted=empty_state(spec);for command in &commands{let _=oracle(spec,&mut predicted,command);}
  for guard in &flow.guards{match guard.kind.as_str(){
    "positive"|"nonnegative"=>{args.insert(guard.left.clone(),json!(1));},
    "at-least"=>{args.insert(guard.right.as_ref().unwrap().clone(),json!(1));},
    "at-most"=>{args.insert(guard.right.as_ref().unwrap().clone(),json!(7001));},
    "field-equals"=>{let binding=&flow.bindings[&guard.left];if let Some(row)=predicted[&binding.entity].get(&key(&args[&guard.left])){args.insert(guard.right.as_ref().unwrap().clone(),row[guard.field.as_ref().unwrap()].clone());}},
    "distinct"=>{let right=guard.right.as_ref().unwrap();if args[&guard.left]==args[right]&&!flow.bindings.contains_key(right){let f=&flow.inputs[right];args.insert(right.clone(),if f.kind=="boolean"{json!(!args[&guard.left].as_bool().unwrap_or(false))}else{sample(f,seed+777)});}},
    _=>{},
  }}
  commands.push(json!({"action":"workflow","workflow":flow.name,"values":args}));
  for guard in &flow.guards{let mut broken=args.clone();match guard.kind.as_str(){
   "positive"=>{broken.insert(guard.left.clone(),json!(0));},"nonnegative"=>{broken.insert(guard.left.clone(),json!(-1));},
   "distinct"=>{broken.insert(guard.right.as_ref().unwrap().clone(),args[&guard.left].clone());},
   "at-least"=>{broken.insert(guard.right.as_ref().unwrap().clone(),json!(i32::MAX));},
   "at-most"=>{broken.insert(guard.right.as_ref().unwrap().clone(),json!(i32::MIN));},
   "field-equals"=>{let right=guard.right.as_ref().unwrap();let f=&flow.inputs[right];let v=sample(f,seed+9876);if v==args[right]{continue;}broken.insert(right.clone(),v);},_=>continue,
  }commands.push(json!({"action":"workflow","workflow":flow.name,"values":broken}));}
  // Construct an overflow-boundary trial from the reviewed effect
  // algebra. If the source allows updating the destination, temporarily
  // set the exact involved field to its integer boundary, attempt the
  // transaction, then restore the prior value. The oracle decides the
  // outcome; no generated source behavior is consulted.
  for effect in &flow.effects{
   if !matches!(effect.kind.as_str(),"add"|"subtract"){continue;}
   let binding=&flow.bindings[&effect.reference];if !matching_operation(spec,&binding.entity,"update",None){continue;}
   let identity=args[&binding.parameter].clone();let mut predicted=empty_state(spec);for cmd in &commands{let _=oracle(spec,&mut predicted,cmd);}
   let Some(record)=predicted[&binding.entity].get(&key(&identity))else{continue;};
   let restore=record[&effect.field].clone();let bound=if effect.kind=="add"{i32::MAX}else{i32::MIN};
   commands.push(json!({"action":"update","entity":binding.entity,"key":identity,"values":{(effect.field.clone()):bound}}));
   commands.push(json!({"action":"workflow","workflow":flow.name,"values":args}));
   commands.push(json!({"action":"update","entity":binding.entity,"key":identity,"values":{(effect.field.clone()):restore}}));
  }
  let mut missing=args.clone();if let Some(parameter)=flow.inputs.keys().next(){missing.remove(parameter);commands.push(json!({"action":"workflow","workflow":flow.name,"values":missing}));}
  for binding in flow.bindings.values(){let mut invalid=args.clone();let field=&flow.inputs[&binding.parameter];let candidate=sample(field,seed+3333);
   if candidate!=args[&binding.parameter]&&candidate!=rows[&binding.entity][&binding.key]&&secondary.get(&binding.entity).is_none_or(|r|candidate!=r[&binding.key]){
    invalid.insert(binding.parameter.clone(),candidate);commands.push(json!({"action":"workflow","workflow":flow.name,"values":invalid}));break;
   }}
 }
 if spec.persistent{commands.push(json!({"action":"restart"}));}
 for op in spec.operations.iter().filter(|op|matches!(op.kind.as_str(),"count"|"sum")){
  let mut query=json!({"action":op.kind,"entity":op.entity});
  if let Some(a)=&op.aggregate{query["aggregateField"]=json!(a);}
  if let Some(f)=&op.field{query["field"]=json!(f);query["value"]=rows[&op.entity][f].clone();}
  commands.push(query);
 }
 for r in &spec.relations{if matching_operation(spec,&r.target,"delete",None){let row=&rows[&r.target];commands.push(json!({"action":"delete","entity":r.target,"key":row[&r.target_key]}));}}
 for name in ordered.iter().rev(){let entity=&spec.entities[name];let row=&rows[name];
  if matching_operation(spec,name,"delete",None){if let Some(extra)=secondary.get(name){if extra[&entity.key]!=row[&entity.key]{commands.push(json!({"action":"delete","entity":name,"key":extra[&entity.key]}));}}
   commands.push(json!({"action":"delete","entity":name,"key":row[&entity.key]}));commands.push(json!({"action":"delete","entity":name,"key":row[&entity.key]}));}
  if matching_operation(spec,name,"list",None){commands.push(json!({"action":"list","entity":name}));}
 }
 if spec.persistent{commands.push(json!({"action":"restart"}));}
 let steps=commands.into_iter().map(|command|{
  let before=snapshot(&state);let expected=oracle(spec,&mut state,&command);let after=snapshot(&state);
  let changed=spec.entities.keys().filter(|name|before.get(*name)!=after.get(*name)).collect::<Vec<_>>();
  let before_sha=hash(&before.to_string());let after_sha=hash(&after.to_string());
  json!({"command":command,"expected":expected,"stateBeforeSha256":before_sha,"stateAfterSha256":after_sha,"changedEntities":changed})
 }).collect::<Vec<_>>();
 Ok(json!({"id":identity,"partition":part,"sourceRoot":spec.original_root,"derivation":"executable-original-requirement-contract","steps":steps,"independentlyAuthored":false,"generatedImplementationUsedAsOracle":false}))
}
pub(super) fn design(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let original=nonempty(q,"idea")?;let root=nonempty(q,"sourceRoot")?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 if original.len()as u64*128>memory{return Err("E_RESOURCE: system requirement source".into());}
 let mut spec=derive(&original,&root,c)?;
 if !spec.unresolved.is_empty()||spec.entities.is_empty(){if let Some(inferred)=super::system_inference::infer(&original,&root,c)?{
   if inferred.unresolved.len()<spec.unresolved.len()||spec.entities.is_empty(){spec=inferred;}
 }}
 for name in spec.entities.keys(){if !spec.operations.iter().any(|op|op.entity==*name&&op.kind=="create"){spec.unresolved.push(json!({"entity":name,"reason":"no original creation or initial-state semantics for this state owner"}));}}let ordered=order(&spec);
 for workflow in spec.workflows.values(){if !super::system_workflows::validate(workflow){spec.unresolved.push(json!({"workflow":workflow.name,"reason":"original workflow has no complete typed reference/effect contract"}));}}
 let mut complete=!spec.entities.is_empty()&&!spec.operations.is_empty()&&spec.unresolved.is_empty()&&ordered.is_ok();
 let mut architecture=json!({"components":[],"dependencyGraph":[]});
 if complete{
  let mut components=vec![json!({"id":"schema","responsibility":"typed domain model and exact constraints"}),json!({"id":"state-engine","responsibility":"validated state transitions and queries"}),json!({"id":"application-service","responsibility":"transactional execution and error handling"}),json!({"id":"android-interface","responsibility":"generated form and result presentation"})];
  let mut links=vec![json!(["state-engine","schema"]),json!(["application-service","state-engine"]),json!(["android-interface","application-service"])];
  if !spec.workflows.is_empty(){components.push(json!({"id":"workflow-engine","responsibility":"typed multi-record transactions, preconditions and atomic effects"}));links.push(json!(["application-service","workflow-engine"]));links.push(json!(["workflow-engine","state-engine"]));}
  if spec.persistent{components.push(json!({"id":"durable-store","responsibility":"atomic persistence and restart recovery"}));links.push(json!(["application-service","durable-store"]));links.push(json!(["durable-store","schema"]));}
  architecture=json!({"components":components,"dependencyGraph":links,"entityCreationOrder":ordered.as_ref().unwrap(),"sourceRequirements":spec.requirements,"engineeringAssumptions":spec.assumptions,"architectureEstablished":false});
 }
 let mut scenarios=vec![];if complete{for (part,n)in [("fit",2),("candidate-selection",2),("final-evaluation",3)]{for i in 0..n{scenarios.push(case(&spec,ordered.as_ref().unwrap(),part,i,c)?);}}}
 for workflow in spec.workflows.keys(){
   if complete&&!scenarios.iter().filter(|case|case["partition"]=="final-evaluation").any(|case|case["steps"].as_array().into_iter().flatten().any(|step|step["command"]["workflow"]==*workflow&&step["expected"]["ok"]==true)){
    spec.unresolved.push(json!({"workflow":workflow,"reason":"no satisfying prospective workflow scenario found from the original contract; requires further reasoning"}));complete=false;
   }
 }
 let platform=super::system_source::platform(q.get("platformSource"))?;
 let body=json!({"schema":"asterion.control.complete-system-contract/1","originalIdea":original,"sourceRoot":root,"specification":spec,"architecture":architecture,"scenarioSuite":scenarios,"platformSource":q["platformSource"],"platform":platform,
  "contractComplete":complete,"blocked":ordered.err(),"caseOrigin":"prospective specification-derived cases, not independently authored original observations",
  "generatedImplementationUsedAsOracle":false,"stateEvidence":"canonical SHA-256 per step and exact changed entity set; no repeated whole state copies retained","ownerReviewRequired":true,"publicationAuthorized":false,"externalEffectsAuthorized":false,"generalEngineeringQualified":false});
 let needed=resident_bytes(&body)?.saturating_mul(2);
 if needed>memory{return Ok(json!({"state":"suspended","complete":false,"blocker":{"kind":"memory","minimumMemoryBytes":needed,"requestBasis":"measured retained complete-system architecture and prospective scenario evidence"},"externalEffectsAuthorized":false,"publicationAuthorized":false}));}
 Ok(json!({"state":if complete{"executable-system-contract-proposed"}else{"system-contract-incomplete"},"designDigest":digest("control.system.contract",&body)?,"body":body}))
}
pub(super) enum Reviewed{Ready(Spec,Value),NeedMemory(u64)}
pub(super) fn read_reviewed(q:&Value,c:&AtomicBool)->Result<Reviewed,String>{
 let approved=q.get("design").ok_or("E_PRODUCT: source system contract design required")?;let body=&approved["body"];
 if q["ownerApprovedDesign"]!=true||body["schema"]!="asterion.control.complete-system-contract/1"||body["contractComplete"]!=true||approved["designDigest"]!=digest("control.system.contract",body)?{return Err("E_SCOPE: exact source-derived system architecture approval required".into());}
 let spec:Spec=serde_json::from_value(body["specification"].clone()).map_err(|e|e.to_string())?;
 if body["originalIdea"].as_str().map(hash)!=Some(spec.original_sha.clone()){return Err("E_REVISION: original system objective changed".into());}
 let replay=design(&json!({"idea":body["originalIdea"],"sourceRoot":body["sourceRoot"],"grant":q["grant"],"platformSource":body["platformSource"]}),c)?;
 if replay["state"]=="suspended"&&replay["blocker"]["kind"]=="memory"{return Ok(Reviewed::NeedMemory(replay["blocker"]["minimumMemoryBytes"].as_u64().ok_or("E_RESOURCE: complete system replay grant")?));}
 if replay["designDigest"]!=approved["designDigest"]||replay["body"]!=*body{return Err("E_REVISION: original system contract did not independently replay".into());}
 Ok(Reviewed::Ready(spec,body.clone()))
}
