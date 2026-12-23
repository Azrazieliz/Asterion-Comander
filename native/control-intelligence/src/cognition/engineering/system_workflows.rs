//! Named, typed multi-record transactions extracted from original clauses.
//! References, guards and ordered state effects are separate executable
//! contracts, so a failed precondition or effect cannot partially mutate state.
use super::system_contract::{Entity,Field,State,Spec};
use serde::{Deserialize,Serialize};use serde_json::{json,Value};use std::collections::BTreeMap;
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Binding{pub parameter:String,pub entity:String,pub key:String,pub source:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Guard{pub kind:String,pub left:String,pub field:Option<String>,pub right:Option<String>,pub source:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Effect{pub kind:String,pub reference:String,pub field:String,pub operand:String,#[serde(default,skip_serializing_if="Option::is_none")]pub constant:Option<Value>,pub source:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Workflow{pub name:String,pub inputs:BTreeMap<String,Field>,pub bindings:BTreeMap<String,Binding>,pub guards:Vec<Guard>,pub effects:Vec<Effect>,pub source:String}
fn field_type(s:&str)->Option<&'static str>{match s{"string"|"text"=>Some("string"),"integer"|"int"|"number"=>Some("integer"),"boolean"|"bool"=>Some("boolean"),_=>None}}
fn ident(s:&str)->bool{s.chars().enumerate().all(|(i,c)|if i==0{c.is_ascii_alphabetic()}else{c.is_ascii_alphanumeric()||c=='_'})&&!s.is_empty()}
pub(super) fn declaration(w:&[String],source:&str)->Option<Workflow>{
 if w.first()?.as_str()!="workflow"&&w.first()?.as_str()!="operation"{return None;}
 let name=w.get(1)?.clone();if !ident(&name)||!matches!(w.get(2)?.as_str(),"takes"|"accepts"){return None;}
 let mut inputs=BTreeMap::new();let mut i=3;while i<w.len(){
  while w.get(i).is_some_and(|s|matches!(s.as_str(),"a"|"an"|"and"|"required")){i+=1;}
  if i==w.len(){break;}let kind=field_type(w.get(i)?)?.to_owned();let field=w.get(i+1)?.clone();i+=2;
  if !ident(&field)||inputs.insert(field.clone(),Field{name:field,kind,unique:false,source:source.into(),initial:None}).is_some(){return None;}
 }
 if inputs.is_empty(){return None;}Some(Workflow{name,inputs,bindings:BTreeMap::new(),guards:vec![],effects:vec![],source:source.into()})
}
fn entity_key(s:&str,entities:&BTreeMap<String,Entity>)->Option<String>{
 if entities.contains_key(s){return Some(s.into());}s.strip_suffix('s').filter(|v|entities.contains_key(*v)).map(str::to_owned)
}
pub(super) fn attach(w:&[String],entities:&BTreeMap<String,Entity>,flows:&mut BTreeMap<String,Workflow>,source:&str)->Result<Option<&'static str>,String>{
 if w.len()==5&&w[2]=="references"&&flows.contains_key(&w[0]){
  let f=flows.get_mut(&w[0]).unwrap();let parameter=&w[1];let entity=entity_key(&w[3],entities).ok_or("E_PRODUCT: original workflow reference entity")?;let e=&entities[&entity];let key=&w[4];
  if key!=&e.key||f.inputs.get(parameter).zip(e.fields.get(key)).is_none_or(|(a,b)|a.kind!=b.kind)||f.bindings.contains_key(parameter){return Err("E_PRODUCT: original workflow typed reference owner".into());}
  f.bindings.insert(parameter.clone(),Binding{parameter:parameter.clone(),entity,key:key.clone(),source:source.into()});return Ok(Some("workflow-reference"));
 }
 if w.first().is_some_and(|v|v=="require")&&w.get(1).is_some_and(|n|flows.contains_key(n)){
  let f=flows.get_mut(&w[1]).unwrap();let left=w.get(2).ok_or("E_PRODUCT: original workflow guard left")?.clone();
  let guard=if w.len()==4&&matches!(w[3].as_str(),"positive"|"nonnegative"){
   if f.inputs.get(&left).is_none_or(|p|p.kind!="integer"){return Err("E_PRODUCT: original numeric workflow guard".into());}
   Guard{kind:w[3].clone(),left,field:None,right:None,source:source.into()}
  }else if w.len()==6&&w[3]=="differs"&&w[4]=="from"{
   let right=w[5].clone();if f.inputs.get(&left).zip(f.inputs.get(&right)).is_none_or(|(a,b)|a.kind!=b.kind){return Err("E_PRODUCT: original distinct workflow guard".into());}
   Guard{kind:"distinct".into(),left,field:None,right:Some(right),source:source.into()}
  }else if w.len()==6&&w[4]=="equals"{
   let field=w[3].clone();let right=w[5].clone();let binding=f.bindings.get(&left).ok_or("E_PRODUCT: original workflow equality reference")?;
   if entities[&binding.entity].fields.get(&field).zip(f.inputs.get(&right)).is_none_or(|(a,b)|a.kind!=b.kind){return Err("E_PRODUCT: original workflow equality types".into());}
   Guard{kind:"field-equals".into(),left,field:Some(field),right:Some(right),source:source.into()}
  }else if w.len()==7&&w[4]=="at"&&matches!(w[5].as_str(),"least"|"most"){
   let field=w[3].clone();let right=w[6].clone();let binding=f.bindings.get(&left).ok_or("E_PRODUCT: original workflow guard reference")?;
   if entities[&binding.entity].fields.get(&field).zip(f.inputs.get(&right)).is_none_or(|(a,b)|a.kind!="integer"||b.kind!="integer"){return Err("E_PRODUCT: original workflow comparison types".into());}
   Guard{kind:if w[5]=="least"{"at-least".into()}else{"at-most".into()},left,field:Some(field),right:Some(right),source:source.into()}
  }else{return Err("E_PRODUCT: unsupported original workflow precondition".into());};
  f.guards.push(guard);return Ok(Some("workflow-precondition"));
 }
 if w.first().is_some_and(|v|v=="on")&&w.get(1).is_some_and(|n|flows.contains_key(n)){
  let f=flows.get_mut(&w[1]).unwrap();
  let (kind,reference,field,operand)=if w.len()==7&&matches!(w[2].as_str(),"add"|"subtract")&&((w[2]=="add"&&w[4]=="to")||(w[2]=="subtract"&&w[4]=="from")){
   (w[2].clone(),w[5].clone(),w[6].clone(),w[3].clone())
  }else if w.len()==7&&w[2]=="set"&&w[5]=="to"{("set".into(),w[3].clone(),w[4].clone(),w[6].clone())}
  else{return Err("E_PRODUCT: unsupported original workflow effect".into());};
  let binding=f.bindings.get(&reference).ok_or("E_PRODUCT: original effect reference")?;let entity=&entities[&binding.entity];let target=entity.fields.get(&field).ok_or("E_PRODUCT: original effect field")?;
  let input=f.inputs.get(&operand).ok_or("E_PRODUCT: original effect input operand")?;
  if field==entity.key||target.kind!=input.kind||(kind!="set"&&target.kind!="integer"){return Err("E_PRODUCT: original workflow effect type or immutable identity".into());}
  f.effects.push(Effect{kind,reference,field,operand,constant:None,source:source.into()});return Ok(Some("workflow-state-effect"));
 }
 Ok(None)
}
pub(super) fn validate(f:&Workflow)->bool{!f.bindings.is_empty()&&!f.effects.is_empty()}
pub(super) fn execute(spec:&Spec,state:&mut State,command:&Value)->Value{
 use super::system_contract::{valid,key,error};
 let Some(flow)=command["workflow"].as_str().and_then(|v|spec.workflows.get(v))else{return error("unknown-workflow");};
 let Some(values)=command["values"].as_object()else{return error("invalid-values");};
 if values.keys().any(|k|!flow.inputs.contains_key(k)){return error("invalid-field");}
 if flow.inputs.keys().any(|k|!values.contains_key(k)){return error("missing-field");}
 if flow.inputs.values().any(|f|!valid(f,&values[&f.name])){return error("invalid-type");}
 for binding in flow.bindings.values(){if !state[&binding.entity].contains_key(&key(&values[&binding.parameter])){return error("not-found");}}
 for guard in &flow.guards{
  let left=&values[&guard.left];let pass=match guard.kind.as_str(){
   "positive"=>left.as_i64().is_some_and(|v|v>0),"nonnegative"=>left.as_i64().is_some_and(|v|v>=0),
   "distinct"=>left!=&values[guard.right.as_ref().unwrap()],
   "field-equals"=>{let b=&flow.bindings[&guard.left];let row=&state[&b.entity][&key(left)];row[guard.field.as_ref().unwrap()]==values[guard.right.as_ref().unwrap()]},
   "at-least"|"at-most"=>{let b=&flow.bindings[&guard.left];let row=&state[&b.entity][&key(left)];let a=row[guard.field.as_ref().unwrap()].as_i64().unwrap();let r=values[guard.right.as_ref().unwrap()].as_i64().unwrap();
    if guard.kind=="at-least"{a>=r}else{a<=r}},_=>false};
  if !pass{return error("workflow-precondition");}
 }
 let mut next=state.clone();
 for effect in &flow.effects{
  let binding=&flow.bindings[&effect.reference];let id=key(&values[&binding.parameter]);let row=next.get_mut(&binding.entity).unwrap().get_mut(&id).unwrap();
  let argument=if let Some(constant)=&effect.constant{constant}else{&values[&effect.operand]};
  let value=if effect.kind=="set"{argument.clone()}else{
   let a=row[&effect.field].as_i64().and_then(|v|i32::try_from(v).ok()).unwrap();let b=argument.as_i64().and_then(|v|i32::try_from(v).ok()).unwrap();
   let Some(result)=(if effect.kind=="add"{a.checked_add(b)}else{a.checked_sub(b)})else{return error("integer-overflow");};json!(result)
  };
  row[&effect.field]=value;
 }
 // Multi-record transaction guards and referential integrity are checked
 // against all final proposed records before the entire state is committed.
 for relation in &spec.relations{for row in next[&relation.entity].values(){if !next[&relation.target].contains_key(&key(&row[&relation.field])){return error("foreign-key");}}}
 *state=next;json!({"ok":true,"workflow":flow.name})
}
