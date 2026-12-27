//! Renewable resource accounting for exact original nested source roles.
//! A destination source can contain arbitrary object/array nesting and case
//! count within the actual grant. Discovery borrows original rows rather than
//! duplicating them. No partially surveyed source is called an exact fit.
use super::{escape,stop,R};
use serde_json::Value;
use std::collections::BTreeSet;
use std::sync::atomic::AtomicBool;

pub(super) struct Survey{work:u64,bytes:u64}
impl Survey{
 pub(super) fn from_grant(grant:&Value)->Self{let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);Self{work:grant["work"].as_u64().unwrap_or(memory/192),bytes:memory/3}}
 pub(super) fn charge(&mut self,work:u64,bytes:u64,context:&str)->R<()>{if work>self.work||bytes>self.bytes{return Err(format!("E_RESOURCE: exact destination source {context} requires further survey grant (work {work}, bytes {bytes}; remaining {}, {})",self.work,self.bytes));}self.work-=work;self.bytes-=bytes;Ok(())}
 pub(super) fn extent(&mut self,path:&str,context:&str)->R<()>{self.charge(1,path.len().saturating_add(80) as u64,context)}
}
pub(super) fn tables<'a>(root:&'a Value,path:&str,out:&mut Vec<(String,&'a [Value])>,grant:&mut Survey,c:&AtomicBool)->R<()>{
 let mut stack=vec![(path.to_owned(),root)];
 while let Some((path,node))=stack.pop(){
  stop(c)?;grant.extent(&path,"nested collection inventory")?;
  match node {
   Value::Array(rows)=>{
    grant.charge(rows.len()as u64,0,"original collection shape")?;
    if rows.len()>=2&&rows.iter().all(Value::is_object){out.push((path.clone(),rows));}
    // Collections in original records are not invisible just because an
    // outer collection also has a possible case-table interpretation.
    for(i,child)in rows.iter().enumerate().rev(){if child.is_array()||child.is_object(){let p=format!("{path}/{i}");grant.extent(&p,"nested array frontier")?;stack.push((p,child));}}
   }
   Value::Object(fields)=>for(key,child)in fields.iter().rev(){if child.is_array()||child.is_object(){let p=format!("{path}/{}",escape(key));grant.extent(&p,"nested object frontier")?;stack.push((p,child));}},
   _=>{}
  }
 }
 Ok(())
}
pub(super) fn record_paths(row:&Value,paths:&mut BTreeSet<String>,grant:&mut Survey,c:&AtomicBool)->R<()>{
 let mut stack=vec![(String::new(),row)];
 while let Some((path,value))=stack.pop(){stop(c)?;grant.charge(1,0,"original role inventory")?;
  if !path.is_empty()&&!paths.contains(&path){grant.extent(&path,"retained exact role pointer")?;paths.insert(path.clone());}
  // Typed array values stay intact. Array positions are not assumed
  // interchangeable across original rows or projected into named roles.
  if let Value::Object(fields)=value{for(key,child)in fields.iter().rev(){let p=format!("{path}/{}",escape(key));grant.extent(&p,"nested role frontier")?;stack.push((p,child));}}
 }
 Ok(())
}
