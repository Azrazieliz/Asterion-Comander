//! Source-native rectangular table interpretation. Infer headers/records from
//! actual worksheet addresses and values, then the ordinary generic
//! relational engine supplies aggregate/filter/group reasoning.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::AtomicBool;
fn esc(key:&str)->String{key.replace('~',"~0").replace('/',"~1")}
fn address(s:&str)->Option<(&str,u64)>{let i=s.find(|c:char|c.is_ascii_digit())?;let(col,row)=s.split_at(i);if col.is_empty()||!col.bytes().all(|b|b.is_ascii_uppercase()){return None;}Some((col,row.parse().ok()?))}
pub(super) fn project(model:&Value)->Result<(Value,BTreeMap<String,Value>),String>{
 if model["kind"]!="spreadsheet"{return Err("E_TYPE: original spreadsheet relational projection required".into());}
 let mut payload=serde_json::Map::new();let mut provenance=BTreeMap::new();
 for sheet in model["worksheets"].as_array().into_iter().flatten(){let name=sheet["name"].as_str().ok_or("E_TYPE: original worksheet name")?;let cells=sheet["cells"].as_array().ok_or("E_TYPE: original worksheet cells")?;let mut rows=BTreeMap::<u64,BTreeMap<String,&Value>>::new();
  for c in cells{let Some((col,row))=c["address"].as_str().and_then(address)else{continue;};rows.entry(row).or_default().insert(col.into(),c);}
  let Some((header_row,headers))=rows.iter().find(|(_,cells)|cells.values().filter(|c|c["kind"]=="text"&&c["formula"].is_null()&&c["value"].as_str().is_some_and(|s|!s.trim().is_empty())).count()>=2)else{continue;};
  let mut columns=BTreeMap::new();let mut distinct=BTreeSet::new();let mut ambiguous=false;
  for (col,c) in headers{if c["formula"].is_null(){if let Some(label)=c["value"].as_str().filter(|v|!v.trim().is_empty()){if !distinct.insert(label.to_lowercase()){ambiguous=true;break;}columns.insert(col.to_owned(),(label.to_owned(),*c));}}}
  if ambiguous||columns.len()<2{continue;}
  let path=format!("/{}",esc(name));let mut typed=vec![];let mut observed_rows=vec![];
  for (r,fields) in rows.range((header_row+1)..){let mut record=serde_json::Map::new();let mut addresses=vec![];let ordinal=typed.len();for(col,(label,header))in &columns{let Some(c)=fields.get(col)else{continue;};if !c["formula"].is_null()||!matches!(c["kind"].as_str(),Some("number"|"boolean"|"text"|"iso-date-text")){continue;}
    let v=c["value"].clone();if v.is_null(){continue;}let cell_path=format!("{path}/{ordinal}/{}",esc(label));provenance.insert(cell_path,json!({"kind":"exact-original-cell","value":v,"sheet":name,"part":sheet["part"],"partSha256":sheet["partSha256"],"actualRow":r,"headerCell":header["address"],"headerValue":label,"sourceCell":c}));addresses.push(c["address"].clone());record.insert(label.clone(),v);
   }if !record.is_empty(){typed.push(Value::Object(record));observed_rows.push(json!({"row":r,"actualCells":addresses}));}}
  if !typed.is_empty(){provenance.insert(path.clone(),json!({"kind":"collection-count","value":typed.len(),"sheet":name,"part":sheet["part"],"partSha256":sheet["partSha256"],"headerRow":header_row,"actualRecords":observed_rows,"projectionCoverage":"nonblank nonformula typed source cells; formulas/cached values not admitted as measured source values"}));payload.insert(name.into(),json!(typed));}
 }
 Ok((Value::Object(payload),provenance))
}
pub(super) fn answer(q:&Value,model:&Value,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 let objective=q["objective"].as_str().filter(|v|!v.is_empty()).ok_or("E_TYPE: original workbook analytical objective")?;let root=q["sourceRoot"].as_str().ok_or("E_TYPE: original source root")?;let sha=q["sha256"].as_str().ok_or("E_TYPE: original Office digest")?;
 let(payload,provenance)=project(model)?;
 let mut result=super::super::relational_observation::analyze_office_projection(objective,root,sha,payload,&provenance,memory,cancel)?;
 result["tableProjectionBasis"]=json!("first unambiguous original header row and actual subsequent nonformula typed records; no inferred cells or executed formula values");
 Ok(result)
}
