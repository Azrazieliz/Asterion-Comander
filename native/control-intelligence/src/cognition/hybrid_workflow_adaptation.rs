//! Conservative, opt-in repair of a missing connector result path. The
//! read observation, exact field identity and target type must establish
//! a unique replacement. It cannot change a native program or expand the
//! set of tool invocations. Ambiguity is a real unresolved input.
use serde_json::{json,Value};
use super::{accepts,parts,pin,field};
fn escape(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn locate<'a>(root:&'a Value,key:&str,target:&Value)->Result<Vec<(String,&'a Value)>,String>{
 let mut pending=vec![(String::new(),root,0usize)];let mut candidates=vec![];let mut visited=0usize;
 while let Some((path,node,depth))=pending.pop(){
  visited+=1;if visited>100000||depth>32{return Err("E_RESOURCE: adaptive source path discovery scope".into());}
  match node{
   Value::Object(m)=>for (name,value) in m{let p=format!("{path}/{}",escape(name));if name==key&&accepts(value,target){candidates.push((p.clone(),value));if candidates.len()>1{return Ok(candidates);}}if value.is_object()||value.is_array(){pending.push((p,value,depth+1));}},
   Value::Array(a)=>for(i,item)in a.iter().enumerate(){if item.is_object()||item.is_array(){pending.push((format!("{path}/{i}"),item,depth+1));}},
   _=>{}
  }
 }Ok(candidates)
}
pub(super) fn resolve(edge:&Value,source_node:&Value,output:&Value,target:&Value)->Result<(Value,Value),String>{
 let expected=edge["fromPath"].as_str().ok_or("E_TYPE: expected output path")?;
 let policy=edge["bindingPolicy"].as_str().unwrap_or("exact-path");
 let (actual,value,origin)=if let Some(value)=output.pointer(expected).filter(|v|accepts(v,target)){
  (expected.to_owned(),value,"exact-observed-output-path")
 }else{
  if policy!="unique-same-field-type"||!matches!(source_node["kind"].as_str(),Some("read"|"conditional-read")){return Err("E_EVIDENCE: exact observed producer output field unavailable or incompatible".into());}
  let names=parts(expected)?;let key=names.last().filter(|s|!s.is_empty()).ok_or("E_TYPE: adaptive binding requires an original named output field")?;
  let candidates=locate(output,key,target)?;
  if candidates.len()!=1{return Err(format!("E_EVIDENCE: adaptive connector field {key} has {} compatible paths; a unique field identity is required",candidates.len()));}
  let (path,value)=candidates.into_iter().next().unwrap();(path,value,"unique-compatible-observed-field-relocation")
 };
 let witness=json!({"producerNode":field(edge,"fromNode")?,"producerCapabilityRevision":source_node["descriptor"]["revision"],"producerOutputDigest":pin("control.hybrid-workflow.node-output",output)?,
  "expectedPath":expected,"actualPath":actual,"consumerNode":field(edge,"toNode")?,"consumerPath":edge["toPath"],"valueDigest":pin("control.hybrid-workflow.bound-value",value)?,
  "bindingOrigin":origin,"bindingPolicy":policy,"nativeProgramChanged":false,"additionalInvocationAuthorized":false,"semanticEquivalenceIndependentlyEstablished":false});
 Ok((value.clone(),witness))
}
