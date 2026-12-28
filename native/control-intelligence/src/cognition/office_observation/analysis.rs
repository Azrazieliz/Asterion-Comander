//! Source-native sparse table region interpretation and exact original cell
//! witnesses for ordinary generic relational computation.
use serde_json::{json,Value};use std::collections::BTreeMap;use std::sync::atomic::AtomicBool;
fn esc(key:&str)->String{key.replace('~',"~0").replace('/',"~1")}
pub(super) fn project(model:&Value)->Result<(Value,BTreeMap<String,Value>,Value),String>{
 if model["kind"]!="spreadsheet"{return Err("E_TYPE: original spreadsheet relational projection required".into());}
 let mut payload=serde_json::Map::new();let mut provenance=BTreeMap::new();let mut regions_report=vec![];let mut ambiguous=vec![];
 let graph=&model["nativePureFormulaGraph"];let graph_pin=if graph["schema"]=="asterion.control.source-spreadsheet-formula-graph/1"{Some(super::hash(graph.to_string().as_bytes()))}else{None};
 let formulas=graph["actualDerivations"].as_array().into_iter().flatten().filter(|row|row["state"]=="derived").filter_map(|row|Some(((row["originalCell"]["sheet"].as_str()?,row["originalCell"]["cell"].as_str()?),row))).collect::<BTreeMap<_,_>>();
 for sheet in model["worksheets"].as_array().into_iter().flatten(){let name=sheet["name"].as_str().ok_or("E_TYPE: original worksheet name")?;
  let mut projected=sheet.clone();if let Some(cells)=projected["cells"].as_array_mut(){for cell in cells{if let Some(address)=cell["address"].as_str(){if let Some(row)=formulas.get(&(name,address)){if row["originalCell"]["partSha256"]==sheet["partSha256"]&&row["actualOriginalFormula"]==cell["formula"]{cell["nativeFormulaDerivation"]=(**row).clone();}}}}}
  let (regions,unresolved)=super::table_regions::infer(&projected)?;
  for uncertainty in unresolved{ambiguous.push(json!({"sheet":name,"actualPartSha256":sheet["partSha256"],"uncertainty":uncertainty}));}
  let multiple=regions.len()>1;
  for region in regions{let collection=if multiple{format!("{name} table row {} column {}",region.header_row,region.left)}else{name.into()};let path=format!("/{}",esc(&collection));let mut typed=vec![];let mut observed_rows=vec![];
   for(r,fields)in &region.rows{let mut record=serde_json::Map::new();let mut addresses=vec![];let ordinal=typed.len();for col in &region.columns{let Some(c)=fields.get(&col.index)else{continue;};
    let v=super::table_regions::value_of(c).clone();if v.is_null(){continue;}let cell_path=format!("{path}/{ordinal}/{}",esc(&col.label));let derived=c["nativeFormulaDerivation"]["state"]=="derived";
    provenance.insert(cell_path,json!({"kind":if derived{"native-derived-formula-cell"}else{"exact-original-cell"},"value":v,"sheet":name,"part":sheet["part"],"partSha256":sheet["partSha256"],"actualRow":r,"headerCell":col.header["address"],"headerValue":col.label,"sourceCell":c,"actualFormulaGraphSha256":if derived{graph_pin.clone()}else{None},"actualTableRegionHypothesis":region.evidence}));addresses.push(c["address"].clone());record.insert(col.label.clone(),v);
   }if !record.is_empty(){typed.push(Value::Object(record));observed_rows.push(json!({"row":r,"actualCells":addresses}));}}
   if !typed.is_empty(){provenance.insert(path.clone(),json!({"kind":"collection-count","value":typed.len(),"sheet":name,"part":sheet["part"],"partSha256":sheet["partSha256"],"headerRow":region.header_row,"actualRecords":observed_rows,"actualTableRegionHypothesis":region.evidence,"projectionCoverage":"nonblank typed original source cells and separately recomputed pure formula derivations; cached formula values are never admitted"}));payload.insert(collection.clone(),json!(typed));regions_report.push(json!({"sheet":name,"collection":collection,"actualPartSha256":sheet["partSha256"],"region":region.evidence}));}
  }
 }
 Ok((Value::Object(payload),provenance,json!({"regionHypotheses":regions_report,"ambiguousOverlappingRegions":ambiguous,"fullWorksheetSemanticsEstablished":false})))
}
pub(super) fn answer(q:&Value,model:&Value,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 let objective=q["objective"].as_str().filter(|v|!v.is_empty()).ok_or("E_TYPE: original workbook analytical objective")?;let root=q["sourceRoot"].as_str().ok_or("E_TYPE: original source root")?;let sha=q["sha256"].as_str().ok_or("E_TYPE: original Office digest")?;
 let(payload,provenance,regions)=project(model)?;
 let mut result=super::super::relational_observation::analyze_office_projection(objective,root,sha,payload,&provenance,memory,cancel)?;
 if result["state"]!="answered"{if let Some(answer)=super::formula_graph::answer(q,model)?{return Ok(answer);}}
 let formula_used=result["observationWitnesses"].as_array().into_iter().flatten().any(|row|row["originalCellOrRowEvidence"]["kind"]=="native-derived-formula-cell");
 result["tableProjectionBasis"]=json!("nonoverlapping original coordinate/typed-row header hypotheses; exact observed source cells and independently recomputed native pure formula results remain distinct");
 result["formulaExecutionEstablished"]=json!(formula_used);
 if formula_used{result["nativeFormulaDependencyGraph"]=model["nativePureFormulaGraph"].clone();}result["actualRegionEvidence"]=regions;
 Ok(result)
}
