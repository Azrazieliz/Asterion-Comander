//! An actually frozen source program may pass independently observed values
//! whose types were not present in the fit corpus. Retain the widened observed
//! role contract only after actual execution, and retain held witness hashes
//! and shapes, never held inputs/outputs as examples or construction labels.
use super::*;
const SCHEMA:&str="asterion.control.independently-observed-skill-interface/1";
fn hex(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))}
/// Join the same finite record/collection/union shape algebra used to derive
/// fit contracts, without needing historical held values. Record absence
/// remains optional and empty collections remain unobserved, not arbitrary
/// additional data. Null and numeric promotion match the native shape engine.
pub(super) fn join_shapes(shapes:&[&Value],depth:usize)->Result<Value,String>{
 if depth>64{return Err("E_RESOURCE: observed native skill interface shape nesting".into());}
 let mut groups=BTreeMap::<String,Vec<Value>>::new();let mut nullable=false;let mut optional=false;let mut null=false;
 fn collect(s:&Value,groups:&mut BTreeMap<String,Vec<Value>>,nullable:&mut bool,optional:&mut bool,null:&mut bool,depth:usize)->Result<(),String>{
  if depth>64{return Err("E_RESOURCE: observed native skill variant nesting".into());}
  *nullable|=s["nullable"]==true;*optional|=s["optional"]==true;
  let kind=s["kind"].as_str().ok_or("E_INTEGRITY: observed native skill shape kind")?;
  match kind{
   "unobserved"=>{},
   "null"=>*null=true,
   "union"=>{let variants=s["variants"].as_array().filter(|v|!v.is_empty()).ok_or("E_INTEGRITY: observed native skill union variants")?;for variant in variants{collect(variant,groups,nullable,optional,null,depth+1)?;}},
   "integer"|"number"|"boolean"|"string"|"array"|"record"=>{let mut clean=s.clone();let object=clean.as_object_mut().ok_or("E_INTEGRITY: observed native skill typed shape")?;object.remove("nullable");object.remove("optional");groups.entry(kind.to_owned()).or_default().push(clean);},
   _=>return Err("E_INTEGRITY: unsupported observed native skill shape".into())
  }Ok(())
 }
 for s in shapes{collect(s,&mut groups,&mut nullable,&mut optional,&mut null,depth)?;}
 if groups.contains_key("number"){if let Some(integers)=groups.remove("integer"){groups.get_mut("number").unwrap().extend(integers);}}
 let mut alternatives=vec![];
 for(kind,rows)in groups{
  let merged=match kind.as_str(){
   "record"=>{let mut keys=BTreeSet::new();for row in &rows{keys.extend(row["fields"].as_object().ok_or("E_INTEGRITY: observed native skill record roles")?.keys().cloned());}
    let mut fields=Map::new();for key in keys{let observed=rows.iter().filter_map(|row|row["fields"].get(&key)).collect::<Vec<_>>();let mut field=join_shapes(&observed,depth+1)?;if observed.len()!=rows.len(){field["optional"]=json!(true);}fields.insert(key,field);}json!({"kind":"record","fields":fields})},
   "array"=>{let observed=rows.iter().map(|row|row.get("item").ok_or("E_INTEGRITY: observed native skill collection role".to_owned())).collect::<Result<Vec<_>,String>>()?;json!({"kind":"array","item":join_shapes(&observed,depth+1)?})},
   _=>json!({"kind":kind})
  };alternatives.push(merged);
 }
 let mut joined=match alternatives.len(){0=>json!({"kind":if null||nullable{"null"}else{"unobserved"}}),1=>alternatives.remove(0),_=>json!({"kind":"union","variants":alternatives})};
 if joined["kind"]!="null"&&(nullable||null){joined["nullable"]=json!(true);}if optional{joined["optional"]=json!(true);}Ok(joined)
}
pub(super) fn fit_shape(stage:&Value,key:&str)->Result<Value,String>{let rows=stage["sourceExamples"].as_array().ok_or("E_INTEGRITY: original native skill fit examples")?;shape(&rows.iter().map(|r|&r[key]).collect::<Vec<_>>())}
/// The module is called only by the internal already assessed source-system
/// path, never as a public caller-provided skill creation parameter.
pub(super) fn expand(cap:&Value,held:&[Value],source:&Value,memory:u64)->Result<Value,String>{
 validate_capsule(cap)?;let mut body=cap["body"].clone();let stages=body["stages"].as_array().filter(|rows|rows.len()==1).ok_or("E_SCOPE: observed interface expansion requires one frozen standalone source program")?;
 if body["links"].as_array().is_none_or(|a|!a.is_empty())||held.len()<2{return Err("E_SCOPE: independently assessed standalone source interface required".into());}
 let stage=&stages[0];let source_id=str_field(source,"sourceId")?;let source_sha=str_field(source,"sourceSha256")?;let source_scope=str_field(source,"sourceScopeDigest")?;
 if source["supportKind"]!="independent-assessment"||!hex(&source["sourceSha256"])||!hex(&source["sourceScopeDigest"])||!stage["originalEvidenceSources"].as_array().into_iter().flatten().any(|r|r["sourceId"]==source_id&&r["sourceSha256"]==source_sha&&r["sourceScopeDigest"]==source_scope&&r["supportKind"]=="independent-assessment")||original_content_pins(&body["originalSourceContentPins"])?.contains(source_sha){return Err("E_PROVENANCE: independent observed native skill source overlaps construction or is not supported".into());}
 let fit_inputs=stage["sourceExamples"].as_array().unwrap().iter().map(|r|pin("control.native-skill.stage-input",&r["input"])).collect::<Result<BTreeSet<_>,_>>()?;
 let mut held_inputs=BTreeSet::new();let mut witnesses=vec![];
 for row in held{
  let input=pin("control.native-skill.stage-input",&row["input"])?;
  if row["matched"]!=true||row["actual"]!=row["expected"]||row["sourceSha256"]!=source_sha||row["executionReceipt"].is_null()||row["sourceSpan"].as_array().is_none_or(|a|a.len()!=2)||fit_inputs.contains(&input)||!held_inputs.insert(input.clone()){return Err("E_PROVENANCE: exact independently observed native interface inputs and outcomes required".into());}
  witnesses.push(json!({"actualIndependentInputDigest":input,"actualIndependentOutputDigest":pin("control.native-skill.stage-output",&row["actual"])?,"actualOriginalNativeReceiptDigest":pin("control.native-skill.observed-interface.receipt",&row["executionReceipt"])?,"originalSourceSpan":row["sourceSpan"]}));
 }
 let fit_input=fit_shape(stage,"input")?;let fit_output=fit_shape(stage,"output")?;let held_input=shape(&held.iter().map(|r|&r["input"]).collect::<Vec<_>>())?;let held_output=shape(&held.iter().map(|r|&r["actual"]).collect::<Vec<_>>())?;
 let input=join_shapes(&[&fit_input,&held_input],0)?;let output=join_shapes(&[&fit_output,&held_output],0)?;
 for row in held{validate_value(&row["input"],&input,"independent-observed-input")?;validate_value(&row["actual"],&output,"independent-observed-output")?;}
 let widened=input!=stage["inputShape"]||output!=stage["outputShape"];
 let evidence=json!({"schema":SCHEMA,"actualFrozenProgramDigest":stage["programDigest"],"actualOriginalIndependentSourceId":source_id,"actualOriginalIndependentSourceSha256":source_sha,"actualOriginalIndependentSourceScopeDigest":source_scope,
 "actualIndependentComparisonDigest":pin("control.source-system.independent-outcome",&json!(held))?,"actualIndependentObservedInputShape":held_input,"actualIndependentObservedOutputShape":held_output,
 "originalFitInputShape":fit_input,"originalFitOutputShape":fit_output,"actualIndependentRowWitnesses":witnesses,"actualObservedInterfaceExpanded":widened,"heldLabelsUsedToConstructProgram":false,"historicalHeldValuesRetained":false,"externalEffectsAuthorized":false});
 body["stages"][0]["inputShape"]=input;body["stages"][0]["outputShape"]=output;body["stages"][0]["actualIndependentObservedInterfaceExpansion"]=json!({"digest":pin("control.native-skill.observed-interface",&evidence)?,"body":evidence});
 let stages=body["stages"].as_array().unwrap();let links=body["links"].as_array().unwrap();let external=derived_inputs(stages,links)?;let output_contract=json!({"kind":"record","fields":{"step1":body["stages"][0]["outputShape"]}});
 body["externalInputShape"]=external;body["outputShape"]=output_contract;
 let expanded=json!({"digest":pin("control.native-skill.capsule",&body)?,"body":body});validate_capsule(&expanded)?;bound_size(&expanded,memory)?;Ok(expanded)
}
/// The old fit values remain exact; held values are represented only by
/// their original independently qualified digest and canonical type shape.
pub(super) fn validate_stage(stage:&Value,fit_input:&Value,fit_output:&Value)->Result<(),String>{
 let evidence=&stage["actualIndependentObservedInterfaceExpansion"];if evidence.is_null(){
  if stage["inputShape"]!=*fit_input||stage["outputShape"]!=*fit_output{return Err("E_INTEGRITY: native skill evidence shape changed".into());}return Ok(());
 }
 let body=&evidence["body"];
 if body["schema"]=="asterion.control.independently-observed-goal-skill-interface/1"{return super::observed_evaluation::validate_stage(stage,fit_input,fit_output);}
 if body["schema"]=="asterion.control.independently-observed-transfer-skill-interface/1"{return super::observed_transfer::validate_stage(stage,fit_input,fit_output);}
 if evidence["digest"]!=pin("control.native-skill.observed-interface",body)?||body["schema"]!=SCHEMA||body["actualFrozenProgramDigest"]!=stage["programDigest"]||body["originalFitInputShape"]!=*fit_input||body["originalFitOutputShape"]!=*fit_output||body["actualObservedInterfaceExpanded"].as_bool().is_none()||body["heldLabelsUsedToConstructProgram"]!=false||body["historicalHeldValuesRetained"]!=false||body["externalEffectsAuthorized"]!=false||!hex(&body["actualIndependentComparisonDigest"])||!hex(&body["actualOriginalIndependentSourceSha256"])||!hex(&body["actualOriginalIndependentSourceScopeDigest"]){return Err("E_INTEGRITY: independently observed native role expansion identity changed".into());}
 if !stage["originalEvidenceSources"].as_array().into_iter().flatten().any(|r|r["sourceId"]==body["actualOriginalIndependentSourceId"]&&r["sourceSha256"]==body["actualOriginalIndependentSourceSha256"]&&r["sourceScopeDigest"]==body["actualOriginalIndependentSourceScopeDigest"]&&r["supportKind"]=="independent-assessment"){return Err("E_PROVENANCE: independently observed native role source missing".into());}
 let fit_inputs=stage["sourceExamples"].as_array().unwrap().iter().map(|r|pin("control.native-skill.stage-input",&r["input"])).collect::<Result<BTreeSet<_>,_>>()?;let mut observed=BTreeSet::new();
 let witnesses=body["actualIndependentRowWitnesses"].as_array().filter(|r|r.len()>=2).ok_or("E_EVIDENCE: independently observed native role witnesses missing")?;
 for row in witnesses{if !hex(&row["actualIndependentInputDigest"])||!hex(&row["actualIndependentOutputDigest"])||!hex(&row["actualOriginalNativeReceiptDigest"])||row["originalSourceSpan"].as_array().is_none_or(|a|a.len()!=2||a[0].as_u64().zip(a[1].as_u64()).is_none_or(|(a,z)|a>=z))||fit_inputs.contains(row["actualIndependentInputDigest"].as_str().unwrap())||!observed.insert(row["actualIndependentInputDigest"].as_str().unwrap()){return Err("E_PROVENANCE: independent observed native role witness changed".into());}}
 let input=join_shapes(&[fit_input,&body["actualIndependentObservedInputShape"]],0)?;let output=join_shapes(&[fit_output,&body["actualIndependentObservedOutputShape"]],0)?;
 if stage["inputShape"]!=input||stage["outputShape"]!=output||body["actualObservedInterfaceExpanded"]!=json!(input!=*fit_input||output!=*fit_output){return Err("E_INTEGRITY: independently observed role join changed".into());}Ok(())
}
