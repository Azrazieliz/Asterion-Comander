//! Freeze original typed destination roles across a whole source collection.
//! No per-row remapping, label-accuracy rank or flattening of array elements.
use super::{fits,canon,escape,insert,sha,stop,R};
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::AtomicBool;
#[derive(Clone)]
struct Role{port:String,source:String}
pub(super) struct Binding{roles:Vec<Role>,whole:Option<String>,output:Option<String>,empty_wrappers:Vec<String>}
fn overlap(a:&str,b:&str)->bool{a==b||a.strip_prefix(b).is_some_and(|s|s.starts_with('/'))||b.strip_prefix(a).is_some_and(|s|s.starts_with('/'))}
fn decode(p:&str)->Vec<String>{p.split('/').filter(|s|!s.is_empty()).map(|s|canon(&s.replace("~1","/").replace("~0","~"))).collect()}
fn rank(port:&str,path:&str)->usize{decode(port).iter().rev().zip(decode(path).iter().rev()).take_while(|(a,b)|a==b).count()}
fn candidates(v:&Value,p:&str,depth:usize,out:&mut Vec<String>,c:&AtomicBool)->R<()>{
 stop(c)?;if depth>10||out.len()>512{return Err("E_RESOURCE: original destination role path extent".into());}
 if !p.is_empty(){out.push(p.into());}if let Some(m)=v.as_object(){for(k,v)in m{candidates(v,&format!("{p}/{}",escape(k)),depth+1,out,c)?;}}Ok(())
}
fn allowed(rows:&[Value],path:&str,shape:&Value)->bool{rows.iter().all(|r|r.pointer(path).is_some_and(|v|fits(v,shape)))}
fn output_wrapper(p:&str)->bool{["/expected","/observedOutput","/originalOutcome"].iter().any(|w|overlap(p,w))}
fn unique_role(rows:&[Value],paths:&[String],port:&str,shape:&Value,excluded:&BTreeSet<String>,input:bool)->Option<String>{
 let mut best=0;let mut selected=Vec::new();for p in paths{
  if excluded.iter().any(|x|overlap(p,x))||input&&output_wrapper(p)||!allowed(rows,p,shape){continue;}
  let r=rank(port,p);if r==0{continue;}if r>best{selected.clear();best=r;}if r==best{selected.push(p.clone());}
 }if selected.len()==1{selected.pop()}else{None}
}
fn internal(s:&Value)->bool{s["kind"]=="supplied-by-upstream"||s["fields"].as_object().is_some_and(|f|f.values().any(internal))}
fn input_roles(rows:&[Value],paths:&[String],port:&str,shape:&Value,depth:usize,excluded:&mut BTreeSet<String>,binding:&mut Binding,c:&AtomicBool)->R<bool>{
 stop(c)?;if depth>12{return Err("E_RESOURCE: destination input role nesting".into());}
 if shape["kind"]=="supplied-by-upstream"{return Ok(true);}
 if depth>=2&&!internal(shape){if let Some(p)=unique_role(rows,paths,port,shape,excluded,true){excluded.insert(p.clone());binding.roles.push(Role{port:port.into(),source:p});return Ok(true);}}
 if shape["optional"]==true{
  // Optional absence is fine only if no source row has a plausibly named
  // source role. Mixed presence or ambiguity is not a frozen correspondence.
  if paths.iter().any(|p|rank(port,p)>0&&!output_wrapper(p)&&!excluded.iter().any(|x|overlap(p,x))&&rows.iter().any(|r|r.pointer(p).is_some_and(|v|fits(v,shape)))){return Ok(false);}return Ok(true);
 }
 if let Some(fields)=shape["fields"].as_object(){
  if !port.is_empty(){binding.empty_wrappers.push(port.into());}
  for(k,s)in fields{if !input_roles(rows,paths,&format!("{port}/{}",escape(k)),s,depth+1,excluded,binding,c)?{return Ok(false);}}
  return Ok(true);
 }
 let Some(p)=unique_role(rows,paths,port,shape,excluded,true)else{return Ok(false);};excluded.insert(p.clone());binding.roles.push(Role{port:port.into(),source:p});Ok(true)
}
fn output_path(rows:&[Value],paths:&[String],target:&str,shape:&Value)->Option<String>{
 // The explicit source outcome envelopes are supported as original data
 // contracts; actual nested target pointers are preferred within them.
 let mut explicit=BTreeSet::new();for envelope in ["/expected","/observedOutput","/originalOutcome"]{
  let nested=format!("{envelope}{target}");if allowed(rows,&nested,shape){explicit.insert(nested);}else if allowed(rows,envelope,shape){explicit.insert(envelope.into());}
 }
 if explicit.len()>1{return None;}if let Some(p)=explicit.into_iter().next(){return Some(p);}
 unique_role(rows,paths,target,shape,&BTreeSet::from(["/input".into()]),false)
}
impl Binding{
 pub(super) fn witness(&self)->Value{let body=json!({"schema":"asterion.control.frozen-destination-original-role-mapping/1","wholeOriginalInputPointer":self.whole,"originalInputRolePointers":self.roles.iter().map(|r|json!({"inputPort":r.port,"originalSourcePointer":r.source})).collect::<Vec<_>>(),"emptyOriginalInputWrappers":self.empty_wrappers,"independentOriginalOutcomePointer":self.output,"allRowsUseIdenticalSourceRoles":true,"historicalValuesReused":false,"outcomeAccuracyUsedToChooseRoles":false});json!({"body":body,"digest":sha(&body.to_string())})}
 pub(super) fn apply(&self,row:&Value,shape:&Value)->R<(Value,Value)>{
  let mut input=if let Some(p)=&self.whole{row.pointer(p).ok_or("E_SCOPE: frozen destination input missing")?.clone()}else{json!({})};
  if self.whole.is_none(){for p in &self.empty_wrappers{if input.pointer(p).is_none(){insert(&mut input,p,json!({}))?;}}
   for role in &self.roles{insert(&mut input,&role.port,row.pointer(&role.source).ok_or("E_SCOPE: frozen source input role absent")?.clone())?;}}
  if !fits(&input,shape){return Err("E_SCOPE: frozen source input does not match exact original native interface".into());}
  let expected=if let Some(p)=&self.output{row.pointer(p).ok_or("E_SCOPE: frozen independent original outcome missing")?.clone()}else{Value::Null};Ok((input,expected))
 }
}
pub(super) fn freeze(rows:&[Value],shape:&Value,target:&str,target_shape:&Value,assessment:bool,c:&AtomicBool)->R<Option<Binding>>{
 if rows.len()<2{return Ok(None);}let mut paths=Vec::new();candidates(&rows[0],"",0,&mut paths,c)?;
 // A field appearing only in later rows cannot silently change the mapped
 // interface (particularly optional input presence).
 let mut seen: BTreeSet<String>=paths.iter().cloned().collect();for row in rows.iter().skip(1){let mut other=Vec::new();candidates(row,"",0,&mut other,c)?;seen.extend(other);if seen.len()>512{return Err("E_RESOURCE: destination table role union extent".into());}}paths=seen.into_iter().collect();
 let output=if assessment{let Some(p)=output_path(rows,&paths,target,target_shape)else{return Ok(None);};Some(p)}else{None};
 let mut excluded=output.iter().cloned().collect::<BTreeSet<_>>();let mut result=Binding{roles:Vec::new(),whole:None,output,empty_wrappers:Vec::new()};
 if allowed(rows,"/input",shape)&&!excluded.iter().any(|p|overlap(p,"/input")){result.whole=Some("/input".into());}
 else if !input_roles(rows,&paths,"",shape,0,&mut excluded,&mut result,c)?{return Ok(None);}
 if rows.iter().any(|r|result.apply(r,shape).is_err()){return Ok(None);}Ok(Some(result))
}
