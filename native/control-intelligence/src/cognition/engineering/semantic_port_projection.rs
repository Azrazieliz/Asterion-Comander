//! Typed source-interface adaptation across independently named mechanisms.
//! Source semantics are established by exact structural roles or unambiguous
//! generic role aliases, never by positional coincidence or numeric-only shape.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
fn ptr(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn get(base:Value,k:&str)->Value{json!({"op":"get","value":base,"path":format!("/{}",ptr(k))})}
fn words(s:&str)->Vec<String>{let mut out=vec![];let mut word=String::new();for c in s.chars(){if !c.is_alphanumeric(){if !word.is_empty(){out.push(std::mem::take(&mut word));}}else{if c.is_uppercase()&&!word.is_empty(){out.push(std::mem::take(&mut word));}word.extend(c.to_lowercase());}}if !word.is_empty(){out.push(word);}out}
/// A role is recognized only by explicit common semantic identifiers. Generic
/// numeric words such as amount or measure are deliberately not aliases.
fn role(s:&str)->Option<&'static str>{
 let w=words(s);let terms=w.iter().map(String::as_str).collect::<Vec<_>>();
 let hits=[("identity",&["id","identifier","identity","key"][..]),("interval-start",&["start","begin","commence"][..]),("interval-end",&["end","finish","completion"][..]),("duration",&["duration","elapsed"][..]),("reference",&["reference","ref"][..]),("label",&["label","name","title"][..]),("capacity",&["capacity","limit"][..])].into_iter().filter(|(_,values)|terms.iter().any(|w|values.contains(w))).map(|(r,_)|r).collect::<Vec<_>>();
 if let [r]=hits.as_slice(){Some(*r)}else{None}
}
#[derive(Clone,Debug)]
pub(super) struct Projection {pub plan:Value,pub exact:usize,pub aliased:usize,pub leaves:usize}
fn recursive(from:&Value,to:&Value,depth:usize)->Option<Projection>{
 if depth>16||from["nullable"]==true&&to["nullable"]!=true||from["optional"]==true&&to["optional"]!=true{return None;}
 let f=from["kind"].as_str()?;let t=to["kind"].as_str()?;
 if f=="record"&&t=="record"{
  let source=from["fields"].as_object()?;let target=to["fields"].as_object()?;
  if target.is_empty()||((from["optional"]==true||to["optional"]==true||from["nullable"]==true||to["nullable"]==true)&&from!=to){return None;}
  let mut fields=BTreeMap::new();let mut used=BTreeSet::new();let mut exact=0;let mut aliases=0;let mut leaves=0;
  // Exact field mapping is preferred and reserved before any role aliases.
  for (name,t)in target{if let Some(f)=source.get(name){let projection=recursive(f,t,depth+1)?;used.insert(name.clone());exact+=1+projection.exact;aliases+=projection.aliased;leaves+=projection.leaves;fields.insert(name.clone(),json!({"sourceField":name,"basis":"exact field identity","projection":projection.plan}));}}
  for (name,t)in target{if fields.contains_key(name){continue;}let target_role=role(name)?;
   let candidates=source.iter().filter(|(k,_)|!used.contains(*k)&&role(k)==Some(target_role)).filter_map(|(k,f)|recursive(f,t,depth+1).map(|p|(k,p))).collect::<Vec<_>>();
   let [(selected,projection)]=candidates.as_slice()else{return None;};used.insert((*selected).clone());exact+=projection.exact;aliases+=1+projection.aliased;leaves+=projection.leaves;fields.insert(name.clone(),json!({"sourceField":selected,"basis":"unique exact semantic role alias","role":target_role,"projection":projection.plan}));
  }
  Some(Projection{plan:json!({"kind":"record","fields":fields}),exact,aliased:aliases,leaves})
 }else if f=="array"&&t=="array"{
  if (from["optional"]==true||to["optional"]==true||from["nullable"]==true||to["nullable"]==true)&&from!=to{return None;}
  let p=recursive(&from["item"],&to["item"],depth+1)?;Some(Projection{plan:json!({"kind":"array","item":p.plan}),exact:p.exact,aliased:p.aliased,leaves:p.leaves})
 }else if (f==t&&f!="unobserved")||f=="integer"&&t=="number"{Some(Projection{plan:json!({"kind":"identity"}),exact:0,aliased:0,leaves:1})}else{None}
}
pub(super) fn derive(from:&Value,to:&Value)->Option<Projection>{
 if from==to{let mut projection=recursive(from,to,0)?;projection.plan=json!({"kind":"identity"});Some(projection)}else{recursive(from,to,0)}
}
/// Without an exact port name, structural evidence must cover a meaningful
/// heterogeneous record. Three leaves and at least two exact field anchors
/// distinguish an interface more strongly than a scalar or collection type.
pub(super) fn distinctive(p:&Projection)->bool{p.leaves>=3&&p.exact>=2&&p.exact>=p.aliased}
pub(super) fn expression(plan:&Value,base:Value,depth:usize)->Result<Value,String>{
 if depth>16{return Err("E_RESOURCE: semantic projection depth".into());}
 match plan["kind"].as_str(){
  Some("identity")=>Ok(base),
  Some("record")=>{let mut fields=BTreeMap::new();for (k,v)in plan["fields"].as_object().ok_or("E_TYPE: semantic projection fields")?{let source=v["sourceField"].as_str().ok_or("E_TYPE: semantic source field")?;fields.insert(k.clone(),expression(&v["projection"],get(base.clone(),source),depth+1)?);}Ok(json!({"op":"record","fields":fields}))},
  Some("array")=>{let item=format!("semantic_item_{depth}");Ok(json!({"op":"map","value":base,"itemName":item,"indexName":format!("semantic_index_{depth}"),"body":expression(&plan["item"],json!({"op":"var","name":item}),depth+1)?}))},
  _=>Err("E_TYPE: semantic projection plan".into())
 }
}
pub(super) fn value(plan:&Value,source:&Value)->Result<Value,String>{
 match plan["kind"].as_str(){
  Some("identity")=>Ok(source.clone()),
  Some("record")=>{let mut fields=BTreeMap::new();for(k,v)in plan["fields"].as_object().ok_or("E_TYPE: semantic projection fields")?{let source_field=v["sourceField"].as_str().ok_or("E_TYPE: semantic source field")?;fields.insert(k.clone(),value(&v["projection"],source.get(source_field).ok_or("E_EVIDENCE: source semantic port field absent")?)?);}Ok(json!(fields))},
  Some("array")=>Ok(Value::Array(source.as_array().ok_or("E_TYPE: semantic projection array")?.iter().map(|x|value(&plan["item"],x)).collect::<Result<Vec<_>,_>>()?)),
  _=>Err("E_TYPE: semantic projection plan".into())
 }
}
