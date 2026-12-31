//! Requalify the same exact executable graph on a new authorized project's
//! original inputs and independently observed outcomes. The origin remains
//! transient throughout both partitions. The destination capsule retains only
//! its own fit replay and compact independent role/whole-input witness types.
use super::*;
const STAGE_SCHEMA:&str="asterion.control.independently-observed-transfer-skill-interface/1";
const GRAPH_SCHEMA:&str="asterion.control.independently-observed-native-transfer-graph/1";
const STAGE_DOMAIN:&str="control.native-skill.observed-transfer-stage";
const GRAPH_DOMAIN:&str="control.native-skill.observed-transfer-graph";
fn hex(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))}
fn graph_digest(body:&Value)->Result<String,String>{
 let stages=body["stages"].as_array().ok_or("E_INTEGRITY: exact native transfer stages")?;let links=body["links"].as_array().ok_or("E_INTEGRITY: exact native transfer links")?;
 pin("control.native-skill.transfer-program-graph",&json!({"stages":stages.iter().map(|s|json!({"id":s["id"],"programDigest":s["programDigest"]})).collect::<Vec<_>>(),
 "links":links.iter().map(|l|json!([l["fromStage"],l["fromPath"],l["toStage"],l["toPath"]])).collect::<Vec<_>>()}))
}
fn original_support(stage:&Value)->Result<Vec<Value>,String>{stage["originalEvidenceSources"].as_array().ok_or("E_PROVENANCE: destination source support")?.iter().filter(|r|r["supportKind"]=="independent-assessment").map(evidence_support).collect()}
fn source_pins(row:&Value)->Result<BTreeSet<String>,String>{let mut pins=original_content_pins(&row["originalIndependentWitnessSha256s"])?;if !hex(&row["sourceSha256"]){return Err("E_INTEGRITY: transfer original source content pin".into());}pins.insert(str_field(row,"sourceSha256")?.to_owned());Ok(pins)}
fn scopes(support:&[Value])->BTreeSet<String>{support.iter().map(|r|json!([r["sourceId"],r["sourceSha256"],r["sourceScopeDigest"]]).to_string()).collect()}
/// Actual complete native graph execution has just occurred under the
/// reviewed transient origin. Record only its observed destination type
/// evidence and exact native receipt identities, never prior examples.
pub fn observe(origin:&Value,input:&Value,actual:&Value)->Result<Vec<Value>,String>{
 validate_capsule(origin)?;if actual["state"]!="completed"||actual["skillDigest"]!=origin["digest"]||actual["executionEstablished"]!=true||actual["externalEffectsAuthorized"]!=false||actual["externalInputDigest"]!=pin("control.native-skill.inputs",input)?{return Err("E_EVIDENCE: exact complete original destination transfer execution required".into());}
 let body=&origin["body"];let stages=body["stages"].as_array().unwrap();let receipts=actual["stageReceipts"].as_array().filter(|r|r.len()==stages.len()).ok_or("E_INTEGRITY: exact actual destination stage receipts")?;
 let mut observed=vec![];
 for(i,(stage,receipt))in stages.iter().zip(receipts).enumerate(){let id=str_field(stage,"id")?;let output=actual["results"].get(id).ok_or("E_EVIDENCE: original destination stage outcome missing")?;
  let observed_interface=&receipt["actualObservedInterfaceExploration"];let explicit=observed_interface["actualExplicitUnobservedDataExecution"].is_object();
  let recorded_gap=observed_interface["actualNativeUnobservedContainerExecution"].is_object()||observed_interface["actualExplicitUnobservedDataExecution"]["actualExistingExactNativeInputContractAccepted"]==true;
  let(value,exploration)=stage_execution_input(body,input,&actual["results"],i,explicit,recorded_gap)?;
  if receipt["stageId"]!=id||receipt["programDigest"]!=stage["programDigest"]||receipt["inputDigest"]!=stage_input_witness_digest(&value)?||receipt["outputDigest"]!=pin("control.native-skill.stage-output",output)?||
     receipt["actualObservedInterfaceExploration"]!=execution_interface_receipt(stage,exploration,output,id,explicit)?{return Err("E_INTEGRITY: exact independently observed native transfer stage or source interface changed".into());}
  observed.push(json!({"stageId":id,"originalProgramDigest":stage["programDigest"],"actualIndependentInputDigest":receipt["inputDigest"],"actualIndependentOutputDigest":receipt["outputDigest"],"actualOriginalNativeReceiptDigest":pin("control.native-skill.transfer-stage-receipt",receipt)?,
    "actualObservedInputShape":shape(&[&value])?,"actualObservedOutputShape":shape(&[output])?}));
 }
 Ok(observed)
}
pub fn attach(origin:&Value,destination:&Value,fit:&[Value],eval:&[Value],receipts:&[Value],memory:u64)->Result<Value,String>{
 validate_capsule(origin)?;validate_capsule(destination)?;
 let mut body=destination["body"].clone();let original_graph=graph_digest(&origin["body"])?;
 if graph_digest(&body)?!=original_graph||fit.len()<2||eval.len()<2||eval.len()!=receipts.len()||body.get("actualIndependentObservedGraphQualification").is_some(){return Err("E_INTEGRITY: fixed destination transfer program graph or original cohort changed".into());}
 let stages=body["stages"].as_array().unwrap();let support=original_support(&stages[0])?;let declared=scopes(&support);
 let mut construction_pins=original_content_pins(&body["originalSourceContentPins"])?;let mut construction_roots=BTreeSet::new();
 for stage in stages{if scopes(&original_support(stage)?)!=declared{return Err("E_PROVENANCE: original independent transfer source scope differs across destination stages".into());}for row in stage["originalEvidenceSources"].as_array().unwrap(){if row["supportKind"]!="independent-assessment"{construction_roots.insert(str_field(row,"sourceId")?.to_owned());construction_pins.extend(source_pins(row)?);}}}
 for row in &support{if construction_roots.contains(str_field(row,"sourceId")?)||!construction_pins.is_disjoint(&source_pins(row)?){return Err("E_PROVENANCE: independent destination transfer source overlaps construction or historical origin".into());}}
 let mut fit_inputs=BTreeSet::new();for row in fit{let actual=&row["actualExecution"];let input=pin("control.native-skill.inputs",&row["freshOriginalInput"])?;
  if actual["state"]!="completed"||actual["skillDigest"]!=origin["digest"]||actual["externalInputDigest"]!=input||!fit_inputs.insert(input){return Err("E_PROVENANCE: exact original destination fit graph input identity changed".into());}}
 let mut held_inputs=BTreeSet::new();let mut held_order=vec![];let mut actual_scopes=BTreeSet::new();
 let mut by_stage=vec![Vec::<Value>::new();stages.len()];
 for(case,row)in eval.iter().zip(receipts){let witness=&row["originalInputWitness"];let input=pin("control.native-skill.inputs",&case["input"])?;
  if witness!=&case["originalWitness"]||row["originalInputSha256"]!=case["inputPin"]||row["actualCompleteOriginalExternalInputDigest"]!=input||row["actualOriginalOutcomeMatched"]!=true||
   row["actualOutputDigest"]!=row["independentExpectedOutcomeDigest"]||row["independentExpectedOutcomeDigest"]!=asterion_store::persistence::hash(case["expected"].to_string().as_bytes())||fit_inputs.contains(&input)||!held_inputs.insert(input.clone()){return Err("E_PROVENANCE: exact independent original destination graph outcome changed".into());}
  let source=json!([witness["sourceId"],witness["sourceSha256"],witness["sourceScopeDigest"]]).to_string();if !declared.contains(&source){return Err("E_PROVENANCE: actual independent destination source is not reviewed".into());}actual_scopes.insert(source);held_order.push(input.clone());
  let observed=row["actualIndependentObservedStageTypes"].as_array().filter(|r|r.len()==stages.len()).ok_or("E_INTEGRITY: independently observed native stage types")?;
  let actual=row["actualNativeStageReceipts"].as_array().filter(|r|r.len()==stages.len()).ok_or("E_INTEGRITY: actual independently executed native stages")?;
  for(i,(t,r))in observed.iter().zip(actual).enumerate(){let stage=&stages[i];if t["stageId"]!=stage["id"]||r["stageId"]!=stage["id"]||t["originalProgramDigest"]!=stage["programDigest"]||r["programDigest"]!=stage["programDigest"]||t["actualIndependentInputDigest"]!=r["inputDigest"]||t["actualIndependentOutputDigest"]!=r["outputDigest"]||t["actualOriginalNativeReceiptDigest"]!=pin("control.native-skill.transfer-stage-receipt",r)?{return Err("E_INTEGRITY: exact original independent destination stage type witness changed".into());}
   let mut typed=t.clone();typed["actualCompleteOriginalExternalInputDigest"]=json!(input);typed["originalSourceId"]=witness["sourceId"].clone();by_stage[i].push(typed);}
 }
 if actual_scopes!=declared{return Err("E_PROVENANCE: original independent destination graph source coverage changed".into());}
 let outcome_digest=pin("control.native-skill.transfer-independent-outcomes",&json!(receipts))?;
 let graph_body=json!({"schema":GRAPH_SCHEMA,"actualOriginCapabilityDigest":origin["digest"],"actualFrozenDestinationPreAssessmentCapsuleDigest":destination["digest"],"actualFrozenProgramGraphDigest":original_graph,
 "actualIndependentGraphOutcomeReceiptDigest":outcome_digest,"originalIndependentSourcePins":support,"originalDestinationFitExternalInputDigests":fit_inputs,"actualIndependentWholeExternalInputDigests":held_order,
 "actualWholeGraphOriginalOutcomeMatched":true,"historicalSourceExampleValuesRetained":false,"heldLabelsUsedToConstructProgram":false,"externalEffectsAuthorized":false});
 let graph_proof=json!({"digest":pin(GRAPH_DOMAIN,&graph_body)?,"body":graph_body});
 for (i,observed)in by_stage.into_iter().enumerate(){let stage=&body["stages"][i];let fit_input=observed_interface::fit_shape(stage,"input")?;let fit_output=observed_interface::fit_shape(stage,"output")?;
  let held_input=observed_interface::join_shapes(&observed.iter().map(|r|&r["actualObservedInputShape"]).collect::<Vec<_>>(),0)?;
  let held_output=observed_interface::join_shapes(&observed.iter().map(|r|&r["actualObservedOutputShape"]).collect::<Vec<_>>(),0)?;
  let input=observed_interface::join_shapes(&[&fit_input,&held_input],0)?;let output=observed_interface::join_shapes(&[&fit_output,&held_output],0)?;let widened=input!=stage["inputShape"]||output!=stage["outputShape"];
  let proof=json!({"schema":STAGE_SCHEMA,"actualOriginalStageId":stage["id"],"actualFrozenStageProgramDigest":stage["programDigest"],"actualFrozenProgramGraphDigest":original_graph,"actualIndependentGraphOutcomeReceiptDigest":outcome_digest,
   "actualObservedGraphQualificationDigest":graph_proof["digest"],"actualOriginCapabilityDigest":origin["digest"],"originalIndependentSourcePins":support,"originalFitInputShape":fit_input,"originalFitOutputShape":fit_output,
   "actualIndependentObservedInputShape":held_input,"actualIndependentObservedOutputShape":held_output,"actualIndependentRowWitnesses":observed,"actualObservedInterfaceExpanded":widened,
   "wholeGraphOriginalOutcomeMatched":true,"individualStageIndependentlyQualified":false,"historicalHeldValuesRetained":false,"heldLabelsUsedToConstructProgram":false,"externalEffectsAuthorized":false});
  body["stages"][i]["inputShape"]=input;body["stages"][i]["outputShape"]=output;body["stages"][i]["actualIndependentObservedInterfaceExpansion"]=json!({"digest":pin(STAGE_DOMAIN,&proof)?,"body":proof});
 }
 let stages=body["stages"].as_array().unwrap();let mut links=vec![];for link in body["links"].as_array().unwrap(){links.push(link_record(stages,link,"requalified-destination-original-program-link")?);}
 validate_links(stages,&links)?;let external=derived_inputs(stages,&links)?;let output=json!({"kind":"record","fields":stages.iter().map(|s|(s["id"].as_str().unwrap().to_owned(),s["outputShape"].clone())).collect::<BTreeMap<_,_>>()});
 body["links"]=json!(links);body["externalInputShape"]=external;body["outputShape"]=output;body["actualIndependentObservedGraphQualification"]=graph_proof;
 let qualified=json!({"digest":pin("control.native-skill.capsule",&body)?,"body":body});validate_capsule(&qualified)?;bound_size(&qualified,memory)?;Ok(qualified)
}
pub fn validate_stage(stage:&Value,fit_input:&Value,fit_output:&Value)->Result<(),String>{
 let evidence=&stage["actualIndependentObservedInterfaceExpansion"];let p=&evidence["body"];
 if p["schema"]!=STAGE_SCHEMA||evidence["digest"]!=pin(STAGE_DOMAIN,p)?||p["actualFrozenStageProgramDigest"]!=stage["programDigest"]||p["originalFitInputShape"]!=*fit_input||p["originalFitOutputShape"]!=*fit_output||p["wholeGraphOriginalOutcomeMatched"]!=true||p["individualStageIndependentlyQualified"]!=false||p["historicalHeldValuesRetained"]!=false||p["heldLabelsUsedToConstructProgram"]!=false||p["externalEffectsAuthorized"]!=false||
 !["actualFrozenProgramGraphDigest","actualIndependentGraphOutcomeReceiptDigest","actualObservedGraphQualificationDigest","actualOriginCapabilityDigest"].iter().all(|key|hex(&p[*key]))||p["originalIndependentSourcePins"]!=json!(original_support(stage)?){return Err("E_INTEGRITY: exact independent destination stage role qualification changed".into());}
 let rows=p["actualIndependentRowWitnesses"].as_array().filter(|r|r.len()>=2).ok_or("E_EVIDENCE: independent destination stage type witnesses missing")?;let mut external=BTreeSet::new();
 for row in rows{if row["stageId"]!=p["actualOriginalStageId"]||row["originalProgramDigest"]!=stage["programDigest"]||!["actualIndependentInputDigest","actualIndependentOutputDigest","actualOriginalNativeReceiptDigest","actualCompleteOriginalExternalInputDigest"].iter().all(|k|hex(&row[*k]))||!external.insert(str_field(row,"actualCompleteOriginalExternalInputDigest")?)||!p["originalIndependentSourcePins"].as_array().unwrap().iter().any(|r|r["sourceId"]==row["originalSourceId"]){return Err("E_INTEGRITY: independent destination observed role witness changed".into());}}
 let held_input=observed_interface::join_shapes(&rows.iter().map(|r|&r["actualObservedInputShape"]).collect::<Vec<_>>(),0)?;let held_output=observed_interface::join_shapes(&rows.iter().map(|r|&r["actualObservedOutputShape"]).collect::<Vec<_>>(),0)?;
 let input=observed_interface::join_shapes(&[fit_input,&held_input],0)?;let output=observed_interface::join_shapes(&[fit_output,&held_output],0)?;
 if p["actualIndependentObservedInputShape"]!=held_input||p["actualIndependentObservedOutputShape"]!=held_output||stage["inputShape"]!=input||stage["outputShape"]!=output||p["actualObservedInterfaceExpanded"]!=json!(input!=*fit_input||output!=*fit_output){return Err("E_INTEGRITY: independently observed destination role type join changed".into());}Ok(())
}
pub fn validate_graph(body:&Value)->Result<(),String>{
 let Some(graph)=body.get("actualIndependentObservedGraphQualification")else{return Ok(());};let p=&graph["body"];
 if p["schema"]!=GRAPH_SCHEMA||graph["digest"]!=pin(GRAPH_DOMAIN,p)?||p["actualFrozenProgramGraphDigest"]!=graph_digest(body)?||p["actualWholeGraphOriginalOutcomeMatched"]!=true||p["historicalSourceExampleValuesRetained"]!=false||p["heldLabelsUsedToConstructProgram"]!=false||p["externalEffectsAuthorized"]!=false||!["actualOriginCapabilityDigest","actualFrozenDestinationPreAssessmentCapsuleDigest","actualIndependentGraphOutcomeReceiptDigest"].iter().all(|key|hex(&p[*key])){return Err("E_INTEGRITY: exact independently assessed destination native graph identity changed".into());}
 let fit=original_content_pins(&p["originalDestinationFitExternalInputDigests"])?;let held=original_content_pins(&p["actualIndependentWholeExternalInputDigests"])?;
 if fit.len()<2||held.len()<2||fit.len()!=p["originalDestinationFitExternalInputDigests"].as_array().unwrap().len()||held.len()!=p["actualIndependentWholeExternalInputDigests"].as_array().unwrap().len()||!fit.is_disjoint(&held){return Err("E_PROVENANCE: independent original destination graph input identities overlap".into());}
 let independent=p["originalIndependentSourcePins"].as_array().filter(|r|!r.is_empty()).ok_or("E_PROVENANCE: independent destination graph original source support")?;
 let mut prior_pins=original_content_pins(&body["originalSourceContentPins"])?;let mut prior_roots=BTreeSet::new();
 for stage in body["stages"].as_array().unwrap(){for row in stage["originalEvidenceSources"].as_array().into_iter().flatten(){if row["supportKind"]!="independent-assessment"{prior_roots.insert(str_field(row,"sourceId")?.to_owned());prior_pins.extend(source_pins(row)?);}}}
 for row in independent{if prior_roots.contains(str_field(row,"sourceId")?)||!prior_pins.is_disjoint(&source_pins(row)?){return Err("E_PROVENANCE: independent native transfer source overlaps construction or inherited observation".into());}}
 for stage in body["stages"].as_array().unwrap(){let proof=&stage["actualIndependentObservedInterfaceExpansion"]["body"];
  if proof["schema"]!=STAGE_SCHEMA||proof["actualOriginalStageId"]!=stage["id"]||proof["actualObservedGraphQualificationDigest"]!=graph["digest"]||proof["actualOriginCapabilityDigest"]!=p["actualOriginCapabilityDigest"]||proof["actualFrozenProgramGraphDigest"]!=p["actualFrozenProgramGraphDigest"]||proof["actualIndependentGraphOutcomeReceiptDigest"]!=p["actualIndependentGraphOutcomeReceiptDigest"]||proof["originalIndependentSourcePins"]!=p["originalIndependentSourcePins"]||
   proof["actualIndependentRowWitnesses"].as_array().unwrap().iter().map(|r|r["actualCompleteOriginalExternalInputDigest"].clone()).collect::<Vec<_>>()!=p["actualIndependentWholeExternalInputDigests"].as_array().unwrap().clone(){return Err("E_INTEGRITY: independent destination stage roles no longer share exact graph qualification".into());}}
 Ok(())
}
pub fn known_whole_input_pins(cap:&Value)->Result<BTreeSet<String>,String>{let p=&cap["body"]["actualIndependentObservedGraphQualification"]["body"];let mut known=original_content_pins(&p["originalDestinationFitExternalInputDigests"])?;known.extend(original_content_pins(&p["actualIndependentWholeExternalInputDigests"])?);Ok(known)}
