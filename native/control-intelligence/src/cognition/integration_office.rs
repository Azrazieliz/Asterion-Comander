//! Structured office authoring over verified native observed integration
//! receipts. The portable table model is shared across editable workbook,
//! slide composition and visual summaries; no domain-specific sheet schema.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::{AtomicBool,Ordering};
#[path="integration_office/ooxml.rs"] mod ooxml;
#[derive(Clone,Debug)]
pub(super) struct Table{pub title:String,pub columns:Vec<String>,pub rows:Vec<Vec<Value>>,pub provenance:String}
fn hash(data:&[u8])->String{asterion_store::persistence::hash(data)}
fn flatten(v:&Value,p:&str,depth:usize,out:&mut BTreeMap<String,Value>){
 if depth>6||out.len()>=160{return;}if let Some(row)=v.as_object(){for(k,v)in row{
  if k.to_lowercase().contains("credential")||k.to_lowercase().contains("token")||k.to_lowercase().contains("secret"){continue;}
  let name=if p.is_empty(){k.clone()}else{format!("{p}.{k}")};flatten(v,&name,depth+1,out);
 }}else if !v.is_null()&&(!v.is_array())&&(v.is_number()||v.is_boolean()||v.as_str().is_some_and(|s|s.chars().count()<=2048)){out.insert(if p.is_empty(){"value".into()}else{p.into()},v.clone());}
}
fn collections(v:&Value,p:&str,depth:usize,out:&mut Vec<(String,Vec<Value>)>)->Result<(),String>{
 if depth>5{return Ok(());}if let Some(arr)=v.as_array(){
  if arr.len()>8192{return Err("E_RESOURCE: actual table collection extent".into());}if !arr.is_empty(){out.push((p.to_string(),arr.clone()));}
 }else if let Some(obj)=v.as_object(){for(k,val)in obj{if k=="definition"||k=="payloadJson"{continue;}let name=if p.is_empty(){k.clone()}else{format!("{p}.{k}")};collections(val,&name,depth+1,out)?;if out.len()>50{return Err("E_RESOURCE: actual collection count".into());}}}
 Ok(())
}
fn table(title:String,values:&[Value],digest:&str)->Table{
 let mut all=BTreeSet::new();let mut flattened=vec![];
 for value in values{let mut fields=BTreeMap::new();flatten(value,"",0,&mut fields);all.extend(fields.keys().cloned());flattened.push(fields);}
 let mut columns=all.into_iter().collect::<Vec<_>>();columns.push("sourceReceiptSha256".into());
 let rows=flattened.into_iter().map(|mut fields|columns.iter().map(|k|if k=="sourceReceiptSha256"{json!(digest)}else{fields.remove(k).unwrap_or(Value::Null)}).collect()).collect();
 Table{title,columns,rows,provenance:digest.into()}
}
fn table_model(receipts:&[Value],cancel:&AtomicBool)->Result<Vec<Table>,String>{
 let mut tables=vec![];let mut index=vec![];
 for wrapper in receipts{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native office authoring".into());}
  let receipt=wrapper.get("observation").unwrap_or(wrapper);let raw=receipt["payloadJson"].as_str().ok_or("E_EVIDENCE: exact service body")?;
  let digest=hash(raw.as_bytes());if receipt["payloadSha256"]!=digest||receipt["schema"]!="asterion.control.integration-observation/1"||receipt["observedOnly"]!=true||receipt["externalEffectsAuthorized"]!=false{return Err("E_EVIDENCE: changed exact office source".into());}
  let payload:Value=serde_json::from_str(raw).map_err(|e|e.to_string())?;
  let label=receipt["capability"].as_str().ok_or("E_TYPE: actual service identity")?;
  index.push(vec![json!(label),receipt["requestId"].clone(),receipt["revision"].clone(),json!(digest)]);
  let mut arrays=vec![];collections(&payload,"",0,&mut arrays)?;
  let scalars=table(format!("{label} · overview"),&[payload.clone()],&digest);if scalars.columns.len()>1{tables.push(scalars);}
  for(path,values)in arrays{let t=table(format!("{label} · {path}"),&values,&digest);if t.columns.len()>1{tables.push(t);}}
 }
 tables.insert(0,Table{title:"Source receipts".into(),columns:vec!["capability".into(),"requestId".into(),"revision".into(),"payloadSha256".into()],rows:index,provenance:"source-index".into()});
 if tables.len()>64{return Err("E_RESOURCE: office table count".into());}Ok(tables)
}
pub(super) fn requested(objective:&str)->bool{
 let lower=objective.to_ascii_lowercase();["spreadsheet","workbook","xlsx","slide deck","powerpoint","presentation","pptx"].iter().any(|term|lower.contains(term))
}
pub(super) fn estimate(objective:&str,receipts:&[Value],cancel:&AtomicBool)->Result<u64,String>{
 let tables=table_model(receipts,cancel)?;let mut total=0u64;for parts in [ooxml::workbook(&tables)?,ooxml::presentation(objective,&tables)?]{let extent=parts.iter().map(|(p,b)|p.len()+b.len()+256).sum::<usize>() as u64;if extent>16<<20{return Err("E_RESOURCE: conventional editable package extent".into());}total=total.saturating_add(extent.saturating_mul(6));}Ok(total)
}
pub(super) fn artifacts(objective:&str,receipts:&[Value],budget:&mut asterion_store::owned_inference::Budget,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let tables=table_model(receipts,cancel)?;encode_tables(objective,&tables,budget,cancel)
}
pub(super) fn private_workbook(tables:&[Table],cancel:&AtomicBool)->Result<Vec<u8>,String>{let parts=ooxml::workbook(tables)?;let bytes=parts.iter().map(|(k,z)|k.len()+z.len()).sum::<usize>();if bytes>4<<20{return Err("E_RESOURCE: selected workbook package".into());}let mut budget=asterion_store::owned_inference::Budget::new(64<<20,50_000_000);ooxml::archive(parts,&mut budget,cancel)}
pub(super) fn encode_tables(objective:&str,tables:&[Table],budget:&mut asterion_store::owned_inference::Budget,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mut results=vec![];
 for (filename,mime,package) in [
  ("evidence-workbook.xlsx","application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",ooxml::workbook(tables)?),
  ("evidence-brief.pptx","application/vnd.openxmlformats-officedocument.presentationml.presentation",ooxml::presentation(objective,tables)?)]{
   if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native office encoding".into());}
   let bytes=ooxml::archive(package,budget,cancel)?;results.push(json!({"filename":filename,"mime":mime,"sha256":hash(&bytes),"bytes":bytes}));
 }
 Ok(results)
}
