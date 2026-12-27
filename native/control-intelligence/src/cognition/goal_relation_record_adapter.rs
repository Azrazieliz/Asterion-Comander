//! Infer exact typed relation-record adapters from actual construction
//! input roles. Original sources need not spell their concept fields
//! predicate/arguments/negative. Competing string/collection/boolean
//! role bindings are pure hypotheses, including explicit polarity
//! orientation; original source fit and held outcomes decide usefulness.
use crate::cognition::semantic::Atom;
use serde::{Serialize,Deserialize};
use serde_json::{json,Value};
use std::collections::BTreeSet;

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase")]
pub(super) struct Encoding{pub predicate_path:String,pub arguments_path:String,pub polarity_path:String,pub invert_polarity:bool}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn paths(v:&Value,path:&str,out:&mut BTreeSet<String>,depth:usize)->Result<(),String>{
 if depth>64{return Err("E_RESOURCE: original relation record role nesting".into());}
 if !path.is_empty(){out.insert(path.to_owned());}
 if let Some(fields)=v.as_object(){for(key,value)in fields{paths(value,&format!("{path}/{}",esc(key)),out,depth+1)?;}}
 Ok(())
}
fn canonical(v:&Value,grounded:bool)->Option<Atom>{
 let a:Atom=serde_json::from_value(v.clone()).ok()?;if a.validate(grounded).is_err()||json!(a)!=*v{return None;}Some(a)
}
impl Encoding{
 pub(super) fn project(&self,row:&Value,grounded:bool)->Option<Atom>{
  let predicate=row.pointer(&self.predicate_path)?.as_str()?.to_owned();
  let arguments=row.pointer(&self.arguments_path)?.as_array()?.clone();
  let negative=row.pointer(&self.polarity_path)?.as_bool()?^self.invert_polarity;
  let atom=Atom{predicate,arguments,negative};atom.validate(grounded).ok()?;Some(atom)
 }
 pub(super) fn expression(&self,value:Value)->Value{
  let select=|path:&str|json!({"op":"get","value":value,"path":path});
  let negative=select(&self.polarity_path);let negative=if self.invert_polarity{json!({"op":"not","value":negative})}else{negative};
  json!({"op":"record","fields":{"predicate":select(&self.predicate_path),"arguments":select(&self.arguments_path),"negative":negative}})
 }
 pub(super) fn facts_expression(&self,value:Value)->Value{
  json!({"op":"map","value":value,"itemName":"actual_original_relation_record","indexName":"actual_original_relation_index","body":self.expression(json!({"op":"var","name":"actual_original_relation_record"}))})
 }
}
/// Return typed candidates only from actual source role paths present
/// in every supplied fit record. Preserve exact canonical encoding as
/// the existing unmodified source method. Alternative raw field paths
/// are not assigned a presumed semantic label, only a native role type.
pub(super) fn discover(rows:&[&Value],grounded:bool,memory:u64)->Result<Vec<Option<Encoding>>,String>{
 if rows.is_empty()||rows.iter().any(|r|!r.is_object()){return Ok(vec![]);}
 let canonical_all=rows.iter().all(|r|canonical(r,grounded).is_some());
 let mut all=BTreeSet::new();paths(rows[0],"",&mut all,0)?;
 let mut predicate=vec![];let mut arguments=vec![];let mut polarity=vec![];
 for path in all{
  if rows.iter().all(|r|r.pointer(&path).and_then(Value::as_str).is_some_and(|s|!s.is_empty())){predicate.push(path.clone());}
  if rows.iter().all(|r|r.pointer(&path).and_then(Value::as_array).is_some_and(|a|Atom{predicate:"source-role-shape".into(),arguments:a.clone(),negative:false}.validate(grounded).is_ok())){arguments.push(path.clone());}
  if rows.iter().all(|r|r.pointer(&path).is_some_and(Value::is_boolean)){polarity.push(path);}
 }
 let mut out=vec![];if canonical_all{out.push(None);}
 let mut bytes=0u64;for p in &predicate{for a in &arguments{for n in &polarity{
  if p==a||p==n||a==n{continue;}
  // Exact canonical fields already explicitly define the native polarity.
  // For an unfamiliar raw field, both orientations remain hypotheses.
  let is_canonical=p=="/predicate"&&a=="/arguments"&&n=="/negative"&&canonical_all;
  if is_canonical{continue;}
  for invert in [false,true]{
   let encoding=Encoding{predicate_path:p.clone(),arguments_path:a.clone(),polarity_path:n.clone(),invert_polarity:invert};
   bytes=bytes.saturating_add((p.len()+a.len()+n.len()+256)as u64);
   if bytes.saturating_mul(4)>memory{return Err(format!("E_RESOURCE: original typed relation record layout inventory requires at least {}",bytes.saturating_mul(4)));}
   out.push(Some(encoding));
  }
 }}}Ok(out)
}
pub(super) fn atom(v:&Value,encoding:Option<&Encoding>,grounded:bool)->Option<Atom>{if let Some(mode)=encoding{mode.project(v,grounded)}else{canonical(v,grounded)}}
pub(super) fn facts(v:&Value,encoding:Option<&Encoding>)->Option<Vec<Atom>>{v.as_array()?.iter().map(|r|atom(r,encoding,true)).collect()}
