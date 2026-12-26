//! Mixed original-artifact operator projections. A declared response role is
//! not a response observation and cannot confer a connector read. Original
//! code is lowered by the shared owned multilingual linker; interface schemas
//! supply only pure local field accessors, never examples or expected values.
use super::{esc,sha,stop,R};
#[path="source_revision_operator_projections.rs"] mod revisions;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::AtomicBool;

fn snapshot(v:&Value)->bool{v["files"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(|f|f["path"].is_string()&&f["source"].is_string()))&&v["repositoryId"].is_string()}
fn refs<'a>(doc:&'a Value,mut shape:&'a Value)->Option<&'a Value>{
 let mut seen=BTreeSet::new();while let Some(reference)=shape["$ref"].as_str(){let p=reference.strip_prefix('#')?;if !p.starts_with('/')||!seen.insert(p)||seen.len()>12{return None;}shape=doc.pointer(p)?;}Some(shape)
}
fn response_fields(doc:&Value,shape:&Value,path:&str,fields:&mut BTreeMap<String,String>,depth:u8){
 if depth>8||fields.len()>=64{return;}let Some(shape)=refs(doc,shape)else{return;};
 if shape["nullable"]==true||shape.get("oneOf").is_some()||shape.get("anyOf").is_some()||shape.get("allOf").is_some(){return;}
 let kind=shape["type"].as_str().unwrap_or(if shape["properties"].is_object(){"object"}else{""});
 if !path.is_empty()&&matches!(kind,"integer"|"number"|"string"|"boolean"|"object"|"array"){fields.insert(path.into(),kind.into());}
 if kind=="object"{if let Some(required)=shape["required"].as_array(){for name in required.iter().filter_map(Value::as_str){if let Some(child)=shape["properties"].get(name){response_fields(doc,child,&format!("{path}/{}",esc(name)),fields,depth+1);}}}}
}
fn openapi(doc:&Value,pointer:&str,c:&AtomicBool)->R<Vec<(String,Value,Value)>>{
 let mut result=Vec::new();let Some(paths)=doc["paths"].as_object()else{return Ok(result)};
 if !doc["openapi"].is_string(){return Ok(result);}
 for(path,methods)in paths{for(method,operation)in methods.as_object().into_iter().flatten(){stop(c)?;if method!="get"&&method!="head"{continue;} // schema accessors may never become action templates
  for(status,response)in operation["responses"].as_object().into_iter().flatten(){
   if !status.starts_with('2')||status.len()!=3{continue;}let Some(response_def)=refs(doc,response)else{continue;};let schema=&response_def["content"]["application/json"]["schema"];if !schema.is_object(){continue;}
   let mut fields=BTreeMap::new();response_fields(doc,schema,"",&mut fields,0);
   let source_pointer=format!("{pointer}/paths/{}/{}/responses/{}",esc(path),esc(method),esc(status));
   for (field,kind) in fields{let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":{},"body":{"op":"input","path":field}});
    let evidence=json!({"declaredInterfaceOnly":true,"originalResponseDeclarationPointer":source_pointer,"declaredResponseFieldPointer":field,"inputTypes":{(field.clone()):kind},"originalResponseSchemaHash":sha(&schema.to_string()),"actualResponseObserved":false,"actualNetworkReadAuthorized":false});
    result.push((source_pointer.clone(),program,evidence));
    if result.len()>128{return Err("E_RESOURCE: narrow selected original service response schema".into());}
   }
  }
 }}Ok(result)
}
pub(super) fn discover(v:&Value,path:&str,grant:&Value,c:&AtomicBool)->R<Vec<(String,Value,Value)>>{
 stop(c)?;let actual_revisions=revisions::discover(v,path,grant,c)?;if !actual_revisions.is_empty(){return Ok(actual_revisions);}
 if snapshot(v){let ports=super::super::engineering::acquisition_operators(v,grant,c)?;return ports.into_iter().map(|mut p|{let program=p["program"].take();Ok((path.into(),program,p))}).collect();}
 if v["openapi"].is_string()&&v["paths"].is_object(){return openapi(v,path,c);}
 Ok(Vec::new())
}
