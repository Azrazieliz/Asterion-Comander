//! Protected post-freeze input-identity qualification for an acquired graph
//! adapter. Source tables can change role names/representations without
//! contributing a fresh original computation input. Compare actual mapped
//! graph identities, never independent outcome labels, with exact retained
//! native graph input witnesses. A conflict ends this candidate's study;
//! it does not select a different fit hypothesis using the held partition.
use super::{native_skill,sha,st,esc,R,build_external,build_external_with_optional_modes};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};

fn external_value(shape:&Value,path:&str,stage:&str,bindings:&BTreeMap<String,String>,assembled:&BTreeMap<String,Value>,optional:&BTreeSet<String>,input:&Value,depth:u8)->R<Option<Value>>{
 if depth>64{return Err("E_RESOURCE: original protected graph input role nesting".into());}
 if shape["kind"]=="supplied-by-upstream"{return Ok(None);}
 let full=format!("/{stage}{path}");
 if let Some(selected)=bindings.get(&full){if optional.contains(&full){if shape["optional"]!=true{return Err("E_INTEGRITY: dynamic absence on required original graph role".into());}return Ok(super::optional_binding::raw_record_value(input,selected)?.cloned());}return input.pointer(selected).cloned().map(Some).ok_or("E_EVIDENCE: current original input omits frozen graph role".into());}
 let source_record=if let Some(mode)=assembled.get(&full){
  if mode.is_null()&&shape["kind"]=="record"{shape}
  else if shape["kind"]=="union"{shape["variants"].as_array().and_then(|a|mode.as_u64().and_then(|n|usize::try_from(n).ok()).and_then(|i|a.get(i))).filter(|r|r["kind"]=="record").ok_or("E_INTEGRITY: original graph record variant changed")?}
  else{return Err("E_INTEGRITY: original protected graph assembly variant is not a recorded record".into());}
 }else{
  if shape["optional"]==true{return Ok(None);}
  if shape["nullable"]==true||shape["kind"]=="union"{return Err("E_SCOPE: original graph variant requires frozen complete role".into());}shape
 };
 let fields=source_record["fields"].as_object().ok_or("E_INTEGRITY: original frozen graph external role has no binding")?;
 let mut result=BTreeMap::new();for(key,field)in fields{if let Some(value)=external_value(field,&format!("{path}/{}",esc(key)),stage,bindings,assembled,optional,input,depth+1)?{result.insert(key.clone(),value);}}
 Ok(Some(json!(result)))
}
fn external_inputs(cap:&Value,bindings:&BTreeMap<String,String>,assembled:&BTreeMap<String,Value>,optional:&BTreeSet<String>,input:&Value)->R<Value>{
 let fields=cap["body"]["externalInputShape"]["fields"].as_object().ok_or("E_INTEGRITY: exact original graph external input contract")?;let mut result=BTreeMap::new();
 for(stage,shape)in fields{if let Some(value)=external_value(shape,"",stage,bindings,assembled,optional,input,0)?{result.insert(stage.clone(),value);}}
 Ok(json!(result))
}
/// Exact stage input history is also a complete computational input identity
/// when only one original entry stage receives any variable external role,
/// and no incoming graph link can change that entry input.
fn entry_history(cap:&Value,bindings:&BTreeMap<String,String>)->R<Option<(String,BTreeSet<String>)>>{
 let stages=bindings.keys().filter_map(|path|path.strip_prefix('/').and_then(|s|s.split('/').next())).collect::<BTreeSet<_>>();
 if stages.len()!=1{return Ok(None);}
 let id=*stages.iter().next().unwrap();
 if cap["body"]["links"].as_array().into_iter().flatten().any(|r|r["toStage"]==id)||cap["body"]["externalInputShape"]["fields"].as_object().into_iter().flatten().any(|(other,shape)|other.as_str()!=id&&shape["kind"]!="supplied-by-upstream"){return Ok(None);}
 let stage=cap["body"]["stages"].as_array().into_iter().flatten().find(|r|r["id"]==id).ok_or("E_INTEGRITY: original graph entry stage missing")?;
 Ok(Some((id.to_owned(),native_skill::stage_observed_input_pins(stage)?)))
}
/// All candidate choices have already been frozen from exact fit behavior.
/// The only held cells read here are inputs, for protected identity checking.
/// No alternate candidate is returned if the source cannot distinguish
/// actual mapped original graph computations.
pub(in super::super) fn verify(q:&Value,candidate:&Value,fit:&[Value],held:&[Value],cancel:&AtomicBool)->R<Value>{
 let donor=&candidate["actualFrozenWholeGraphDonor"];if donor.is_null(){return Ok(Value::Null);}
 let Some(cap)=q["skills"].as_object().into_iter().flatten().filter(|(name,_)|name.starts_with("project:")||name.starts_with("transient-study:")).map(|(_,cap)|cap).find(|cap|cap["digest"]==donor["originalCapsuleDigest"])else{return Err("E_PROVENANCE: frozen original graph source unavailable for identity qualification".into());};
 native_skill::validate_capsule(cap)?;
 if donor["exactStageProgramDigests"]!=json!(cap["body"]["stages"].as_array().unwrap().iter().map(|s|&s["programDigest"]).collect::<Vec<_>>())||donor["originalTypedLinkDigest"]!=sha(&cap["body"]["links"].to_string()){return Err("E_INTEGRITY: frozen original native graph source changed".into());}
 let bindings=donor["currentInputRoleCorrespondence"].as_object().ok_or("E_INTEGRITY: frozen original graph input role mapping")?.iter().map(|(k,v)|Ok((k.clone(),v.as_str().ok_or("E_TYPE: original graph input role path")?.to_owned()))).collect::<R<BTreeMap<_,_>>>()?;
 let structural=&donor["actualOriginalStructuralRoleDecomposition"];let target=st(donor,"originalTargetOutputPath")?;
 let assembled=if structural.is_object(){structural["selectedRecordAssemblyVariants"].as_object().ok_or("E_INTEGRITY: frozen graph record variant choices")?.iter().map(|(k,v)|(k.clone(),v.clone())).collect::<BTreeMap<_,_>>()}else{BTreeMap::new()};
 let optional=structural["actualOptionalCurrentRoleBindings"].as_array().into_iter().flatten().map(|v|v.as_str().map(str::to_owned).ok_or_else(||"E_INTEGRITY: original protected graph optional role binding".to_owned())).collect::<R<BTreeSet<_>>>()?;
 let identity=if structural.is_object(){if optional.is_empty(){sha(&json!([cap["digest"],bindings,assembled,target,"renewable-structural-graph-fit"]).to_string())}else{sha(&json!([cap["digest"],bindings,assembled,optional,target,"renewable-optional-structural-graph-fit"]).to_string())}}else{sha(&json!([cap["digest"],bindings,target,"renewable-direct-graph-fit"]).to_string())};
 let source=if structural.is_object(){build_external_with_optional_modes(cap,target,&bindings,&assembled,&optional,&identity)?}else{build_external(cap,target,&bindings,&identity)?};
 if source!=candidate["program"]{return Err("E_INTEGRITY: frozen graph executable does not implement exact selected original graph roles".into());}
 let historic=native_skill::known_independent_graph_input_pins(cap)?;let entry=entry_history(cap,&bindings)?;
 let mut fit_pins=BTreeSet::new();let mut fit_witnesses=vec![];
 for row in fit{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original graph identity qualification".into());}
  if row["partition"]!="fit"{return Err("E_SCOPE: protected graph fit input partition changed".into());}
  let graph=external_inputs(cap,&bindings,&assembled,&optional,&row["input"])?;
  let pin=native_skill::whole_input_witness_digest(&graph)?;fit_pins.insert(pin.clone());
  fit_witnesses.push(json!({"originalCaseId":row["id"],"originalSourceRoot":row["sourceRoot"],"actualMappedGraphInputWitnessDigest":pin}));
 }
 let mut held_pins=BTreeSet::new();let mut held_witnesses=vec![];let mut duplicates=vec![];
 for row in held{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: protected independent graph identity qualification".into());}
  if row["partition"]!="evaluation"{return Err("E_SCOPE: original independent graph input partition changed".into());}
  let graph=external_inputs(cap,&bindings,&assembled,&optional,&row["input"])?;
  let pin=native_skill::whole_input_witness_digest(&graph)?;
  let repeated_entry=if let Some((id,pins))=&entry{let value=graph.get(id).ok_or("E_INTEGRITY: actual original graph entry input omitted")?;pins.contains(&native_skill::stage_input_witness_digest(value)?)}else{false};
  let repeated_fit=fit_pins.contains(&pin);let repeated_history=historic.contains(&pin);let repeated_held=!held_pins.insert(pin.clone());
  let witness=json!({"originalCaseId":row["id"],"originalSourceRoot":row["sourceRoot"],"actualMappedGraphInputWitnessDigest":pin,"repeatedCurrentMappedFitInput":repeated_fit,"repeatedRetainedWholeGraphInput":repeated_history,"repeatedRetainedEquivalentEntryInput":repeated_entry,"repeatedCurrentIndependentMappedInput":repeated_held});
  if repeated_fit||repeated_history||repeated_entry||repeated_held{duplicates.push(witness.clone());}
  held_witnesses.push(witness);
 }
 let sufficient=duplicates.is_empty()&&fit_pins.len()>=2&&held_pins.len()>=2;
 let body=json!({"schema":"asterion.control.protected-original-graph-input-identity/1","originalCapsuleDigest":cap["digest"],"exactFrozenAdapterProgramContentSha256":sha(&candidate["program"].to_string()),"actualOriginalFitGraphInputWitnesses":fit_witnesses,"actualOriginalIndependentGraphInputWitnesses":held_witnesses,
  "actualRetainedWholeGraphInputIdentityCount":historic.len(),"actualRetainedWholeGraphInputIdentitySetDigest":sha(&json!(historic).to_string()),"actualEquivalentEntryStageId":entry.as_ref().map(|(id,_)|id),"actualEquivalentEntryStageHistoricalWitnessCount":entry.as_ref().map_or(0,|(_,pins)|pins.len()),
  "actualHistoricalGraphInputComparisonCoverage":if !historic.is_empty(){"retained-whole-graph-identities"}else if entry.as_ref().is_some_and(|(_,pins)|!pins.is_empty()){"retained-equivalent-single-variable-entry-identities"}else{"prior-complete-input-history-unavailable"},
  "actualMappedFitDistinctCount":fit_pins.len(),"actualMappedIndependentDistinctCount":held_pins.len(),"actualRepeatedOriginalInputWitnesses":duplicates,"actualIndependentMappedInputsSourceNovelWithinRetainedWitnesses":sufficient,"independentOutcomeLabelsRead":false,"heldIdentityUsedToSelectAlternativeMechanism":false,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
 Ok(json!({"body":body,"digest":sha(&body.to_string())}))
}
