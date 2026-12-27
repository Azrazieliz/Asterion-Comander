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
fn refs<'a>(doc:&'a Value,mut shape:&'a Value,work:&mut u64,c:&AtomicBool)->R<Option<&'a Value>>{
 let mut seen=BTreeSet::new();while let Some(reference)=shape["$ref"].as_str(){stop(c)?;if *work==0{return Err("E_RESOURCE: original local response reference continuation required".into());}*work-=1;let Some(p)=reference.strip_prefix('#')else{return Ok(None);};if !p.starts_with('/')||!seen.insert(p){return Ok(None);}let Some(next)=doc.pointer(p)else{return Ok(None);};shape=next;}Ok(Some(shape))
}
fn openapi(doc:&Value,pointer:&str,grant:&Value,c:&AtomicBool)->R<Vec<(String,Value,Value)>>{
 let mut result=Vec::new();let mut remaining_work=grant["work"].as_u64().unwrap_or(10000);let mut remaining_memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut retained_bytes=0u64;let Some(paths)=doc["paths"].as_object()else{return Ok(result)};
 if !doc["openapi"].is_string(){return Ok(result);}
 for(path,methods)in paths{for(method,operation)in methods.as_object().into_iter().flatten(){stop(c)?;if method!="get"&&method!="head"{continue;} // schema accessors may never become action templates
  for(status,response)in operation["responses"].as_object().into_iter().flatten(){
   if !status.starts_with('2')||status.len()!=3{continue;}let Some(response_def)=refs(doc,response,&mut remaining_work,c)?else{continue;};let schema=&response_def["content"]["application/json"]["schema"];if !schema.is_object(){continue;}
   let (fields,used,retained)=super::super::contract_schema::declared_response_projections(doc,schema,&json!({"work":remaining_work,"memoryBytes":remaining_memory}),c)?;remaining_work=remaining_work.checked_sub(used).ok_or("E_RESOURCE: original service operator work")?;remaining_memory=remaining_memory.checked_sub(retained).ok_or("E_RESOURCE: original service operator source extent")?;
   let source_pointer=format!("{pointer}/paths/{}/{}/responses/{}",esc(path),esc(method),esc(status));
   for projection in fields{let field=projection.path;let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":{},"body":projection.body});
    let evidence=json!({"declaredInterfaceOnly":true,"originalResponseDeclarationPointer":source_pointer,"declaredResponseFieldPointer":field,"inputTypes":{(field.clone()):projection.input_kind},"declaredOutputType":projection.output_kind,"actualOriginalSchemaReferences":projection.refs,"declaredOutputStructuralShape":projection.declared_shape,"originalResponseSchemaHash":sha(&schema.to_string()),"actualResponseObserved":false,"actualNetworkReadAuthorized":false});
    retained_bytes=retained_bytes.saturating_add(super::super::engineering::resident_bytes(&program)?).saturating_add(super::super::engineering::resident_bytes(&evidence)?);if retained_bytes.saturating_mul(2)>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4{return Err("E_RESOURCE: exact selected original service operator projection grant".into());}result.push((source_pointer.clone(),program,evidence));
   }
  }
 }}Ok(result)
}
pub(super) fn discover(v:&Value,path:&str,grant:&Value,c:&AtomicBool)->R<Vec<(String,Value,Value)>>{
 stop(c)?;let actual_revisions=revisions::discover(v,path,grant,c)?;if !actual_revisions.is_empty(){return Ok(actual_revisions);}
 if snapshot(v){let ports=super::super::engineering::acquisition_operators(v,grant,c)?;return ports.into_iter().map(|mut p|{let program=p["program"].take();Ok((path.into(),program,p))}).collect();}
 if v["openapi"].is_string()&&v["paths"].is_object(){return openapi(v,path,grant,c);}
 Ok(Vec::new())
}
