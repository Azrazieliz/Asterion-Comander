//! Compact typed contract expansion from the ordinary protected native goal
//! evaluator. The actual held cases may originate in several independent
//! reviewed documents/receipts. No held input, expected output or actual
//! value is copied into the retained capability. The exact evaluated pure
//! program differs from its portable stage only by the selected output-role
//! record wrapper, which is proven structurally before transferring types.
use super::*;
const SCHEMA:&str="asterion.control.independently-observed-goal-skill-interface/1";
const DOMAIN:&str="control.native-skill.goal-evaluator-observed-interface";
fn hex(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))}
fn wrapped_program(program:&Value,role:&str)->Value{let mut wrapped=program.clone();let original=wrapped["body"].take();wrapped["body"]=json!({"op":"record","fields":{(role):original}});wrapped}
fn original_program(stage:&Value,role:&str)->Result<Value,String>{let mut original=stage["program"].clone();if original["body"]["op"]!="record"||original["body"]["fields"].as_object().is_none_or(|f|f.len()!=1||!f.contains_key(role)){return Err("E_INTEGRITY: exact portable goal output role wrapper".into());}let body=original["body"]["fields"][role].take();original["body"]=body;Ok(original)}
fn source_pins(row:&Value)->Result<BTreeSet<String>,String>{let mut pins=original_content_pins(&row["originalIndependentWitnessSha256s"])?;let sha=str_field(row,"sourceSha256")?;if !hex(&row["sourceSha256"]){return Err("E_INTEGRITY: original native role source content digest".into());}pins.insert(sha.to_owned());Ok(pins)}
fn qualified_rows<'a>(assessment:&'a Value,program:&Value)->Result<(&'a [Value],&'a [Value],BTreeSet<String>),String>{
 let checkpoint=&assessment["checkpoint"];let state=&checkpoint["state"];
 if assessment["state"]!="evaluated"||assessment["complete"]!=true||assessment["passed"]!=true||state["schema"]!="asterion.control.program-evaluation/1"||checkpoint["digest"]!=pin("control.engineering.evaluation-checkpoint",state)?||
 state["program"]!=*program||state["programDigest"]!=pin("control.engineering.source",program)?||assessment["programDigest"]!=state["programDigest"]||!state["vm"].is_null()||!state["generated"].is_null()||!state["constructionReceipt"].is_null(){return Err("E_INTEGRITY: complete exact original protected native evaluator required".into());}
 let rows=state["observations"].as_array().filter(|r|r.len()>=2).ok_or("E_EVIDENCE: original independently assessed native goal rows required")?;
 let results=state["results"].as_array().filter(|r|r.len()==rows.len()).ok_or("E_INTEGRITY: original actual native goal comparisons missing")?;
 if state["nextCase"].as_u64()!=Some(rows.len()as u64)||assessment["results"]!=state["results"]||state["evidenceDigest"]!=pin("control.engineering.independent-cases",&state["observations"])?||assessment["evidenceDigest"]!=state["evidenceDigest"]||
 assessment["resultDigest"]!=pin("control.engineering.observed-evaluation",&json!({"program":state["programDigest"],"evidence":state["evidenceDigest"],"results":state["results"]}))?{return Err("E_INTEGRITY: original goal evaluator source and outcome digest changed".into());}
 let training=state["trainingRoots"].as_array().ok_or("E_INTEGRITY: original native goal training roots")?.iter().map(|r|r.as_str().map(str::to_owned).ok_or("E_INTEGRITY: original native goal training root".to_owned())).collect::<Result<BTreeSet<_>,_>>()?;
 let mut ids=BTreeSet::new();for(case,result)in rows.iter().zip(results){let id=str_field(case,"id")?;let root=str_field(case,"sourceRoot")?;
  if training.contains(root)||case["partition"]!="evaluation"||case.get("executionInput").is_some()||case.get("executionScope").is_some()||!ids.insert(id)||result["observation"]!=id||result["sourceRoot"]!=root||result["partition"]!="evaluation"||result["passed"]!=true||result["actual"]!=case["output"]||result["receipt"].is_null()||!result["constructionReceipt"].is_null(){return Err("E_PROVENANCE: source-disjoint actual original native goal observations required".into());}}
 Ok((rows.as_slice(),results.as_slice(),training))
}
fn held_source_support(stage:&Value,roots:&BTreeSet<String>)->Result<Vec<Value>,String>{
 let mut represented=BTreeSet::new();let mut support=vec![];
 for row in stage["originalEvidenceSources"].as_array().ok_or("E_PROVENANCE: native goal original evidence support")?{
  if row["supportKind"]=="independent-assessment"&&row["sourceId"].as_str().is_some_and(|id|roots.contains(id)){
   represented.insert(str_field(row,"sourceId")?.to_owned());support.push(evidence_support(row)?);
  }
 }
 if &represented!=roots{return Err("E_PROVENANCE: independently observed native goal source roots not represented".into());}Ok(support)
}
pub(super) fn expand(cap:&Value,assessment:&Value,role:&str,memory:u64)->Result<Value,String>{
 validate_capsule(cap)?;let mut body=cap["body"].clone();let rows=body["stages"].as_array().filter(|a|a.len()==1).ok_or("E_SCOPE: standalone portable acquired goal source required")?;
 if body["links"].as_array().is_none_or(|a|!a.is_empty())||role.is_empty(){return Err("E_SCOPE: exact evaluated portable goal field required".into());}
 let stage=&rows[0];if stage.get("actualIndependentObservedInterfaceExpansion").is_some(){return Err("E_REVISION: preserve existing native goal role observation proof; qualify a new capsule instead".into());}let candidate=original_program(stage,role)?;let (held,results,training)=qualified_rows(assessment,&candidate)?;
 if wrapped_program(&candidate,role)!=stage["program"]{return Err("E_INTEGRITY: independently evaluated program differs from portable output wrapper".into());}
 let fit_input=observed_interface::fit_shape(stage,"input")?;let fit_output=observed_interface::fit_shape(stage,"output")?;
 let outputs=results.iter().map(|r|json!({(role):r["actual"]})).collect::<Vec<_>>();
 let held_input=shape(&held.iter().map(|r|&r["input"]).collect::<Vec<_>>())?;let held_output=shape(&outputs.iter().collect::<Vec<_>>())?;
 let input=observed_interface::join_shapes(&[&fit_input,&held_input],0)?;let output=observed_interface::join_shapes(&[&fit_output,&held_output],0)?;
 for (row,value)in held.iter().zip(&outputs){validate_value(&row["input"],&input,"independent-goal-input")?;validate_value(value,&output,"independent-goal-output")?;}
 let fit_inputs=stage["sourceExamples"].as_array().unwrap().iter().map(|r|pin("control.native-skill.stage-input",&r["input"])).collect::<Result<BTreeSet<_>,_>>()?;
 let mut held_inputs=BTreeSet::new();let mut roots=BTreeSet::new();let mut witnesses=vec![];
 for((row,result),value)in held.iter().zip(results).zip(&outputs){let input_digest=pin("control.native-skill.stage-input",&row["input"])?;
  if fit_inputs.contains(&input_digest)||!held_inputs.insert(input_digest.clone()){return Err("E_PROVENANCE: independently observed native goal interface reused original fit input".into());}
  roots.insert(str_field(row,"sourceRoot")?.to_owned());
  witnesses.push(json!({"originalObservationId":row["id"],"originalSourceId":row["sourceRoot"],"actualIndependentInputDigest":input_digest,"actualIndependentOutputDigest":pin("control.native-skill.stage-output",value)?,"actualOriginalNativeReceiptDigest":pin("control.native-skill.observed-interface.receipt",&result["receipt"])?}));
 }
 let widened=input!=stage["inputShape"]||output!=stage["outputShape"];
 let independent_support=held_source_support(stage,&roots)?;
 let mut construction_pins=original_content_pins(&body["originalSourceContentPins"])?;let mut construction_roots=training;
 for row in stage["originalEvidenceSources"].as_array().unwrap(){if row["supportKind"]!="independent-assessment"{construction_roots.insert(str_field(row,"sourceId")?.to_owned());construction_pins.extend(source_pins(row)?);}}
 for row in &independent_support{if construction_roots.contains(str_field(row,"sourceId")?)||!construction_pins.is_disjoint(&source_pins(row)?){return Err("E_PROVENANCE: independent native goal role type witness overlaps original construction source".into());}}
 let evidence=json!({"schema":SCHEMA,"actualFrozenWrappedProgramDigest":stage["programDigest"],"actualEvaluatedOriginalProgramDigest":assessment["programDigest"],"actualOutputRecordRole":role,
   "actualIndependentEvidenceDigest":assessment["evidenceDigest"],"actualIndependentAssessmentResultDigest":assessment["resultDigest"],"actualIndependentEvaluatorCheckpointDigest":assessment["checkpoint"]["digest"],
   "originalIndependentSourcePins":independent_support,"actualIndependentObservedInputShape":held_input,"actualIndependentObservedOutputShape":held_output,"originalFitInputShape":fit_input,"originalFitOutputShape":fit_output,
   "actualIndependentRowWitnesses":witnesses,"actualObservedInterfaceExpanded":widened,"heldLabelsUsedToConstructProgram":false,"historicalHeldValuesRetained":false,"externalEffectsAuthorized":false});
 body["stages"][0]["inputShape"]=input;
 body["stages"][0]["outputShape"]=output;
 body["stages"][0]["actualIndependentObservedInterfaceExpansion"]=json!({"digest":pin(DOMAIN,&evidence)?,"body":evidence});
 let stages=body["stages"].as_array().unwrap();let links=body["links"].as_array().unwrap();let external=derived_inputs(stages,links)?;let output_contract=json!({"kind":"record","fields":{"step1":body["stages"][0]["outputShape"]}});
 body["externalInputShape"]=external;body["outputShape"]=output_contract;
 let expanded=json!({"digest":pin("control.native-skill.capsule",&body)?,"body":body});validate_capsule(&expanded)?;bound_size(&expanded,memory)?;Ok(expanded)
}
pub(super) fn validate_stage(stage:&Value,fit_input:&Value,fit_output:&Value)->Result<(),String>{
 let evidence=&stage["actualIndependentObservedInterfaceExpansion"];let p=&evidence["body"];
 if p["schema"]!=SCHEMA||evidence["digest"]!=pin(DOMAIN,p)?||p["actualFrozenWrappedProgramDigest"]!=stage["programDigest"]||p["actualEvaluatedOriginalProgramDigest"]!=pin("control.engineering.source",&original_program(stage,str_field(p,"actualOutputRecordRole")?)?)?||
 p["originalFitInputShape"]!=*fit_input||p["originalFitOutputShape"]!=*fit_output||p["actualObservedInterfaceExpanded"].as_bool().is_none()||p["heldLabelsUsedToConstructProgram"]!=false||p["historicalHeldValuesRetained"]!=false||p["externalEffectsAuthorized"]!=false||
 !["actualIndependentEvidenceDigest","actualIndependentAssessmentResultDigest","actualIndependentEvaluatorCheckpointDigest"].iter().all(|k|hex(&p[*k])){return Err("E_INTEGRITY: independently observed goal skill role expansion identity changed".into());}
 let fit_inputs=stage["sourceExamples"].as_array().unwrap().iter().map(|r|pin("control.native-skill.stage-input",&r["input"])).collect::<Result<BTreeSet<_>,_>>()?;
 let mut roots=BTreeSet::new();let mut ids=BTreeSet::new();let mut inputs=BTreeSet::new();
 for row in p["actualIndependentRowWitnesses"].as_array().filter(|r|r.len()>=2).ok_or("E_EVIDENCE: independently observed native goal role witnesses missing")?{
  if !hex(&row["actualIndependentInputDigest"])||!hex(&row["actualIndependentOutputDigest"])||!hex(&row["actualOriginalNativeReceiptDigest"])||!ids.insert(str_field(row,"originalObservationId")?)||fit_inputs.contains(str_field(row,"actualIndependentInputDigest")?)||!inputs.insert(str_field(row,"actualIndependentInputDigest")?){return Err("E_PROVENANCE: original independent goal role witness changed".into());}
  roots.insert(str_field(row,"originalSourceId")?.to_owned());
 }
 let support=held_source_support(stage,&roots)?;if p["originalIndependentSourcePins"]!=json!(support){return Err("E_PROVENANCE: exact original independent native goal role source changed".into());}
 let mut construction_roots=BTreeSet::new();let mut construction_pins=BTreeSet::new();for row in stage["originalEvidenceSources"].as_array().unwrap(){if row["supportKind"]!="independent-assessment"{construction_roots.insert(str_field(row,"sourceId")?.to_owned());construction_pins.extend(source_pins(row)?);}}
 for row in &support{if construction_roots.contains(str_field(row,"sourceId")?)||!construction_pins.is_disjoint(&source_pins(row)?){return Err("E_PROVENANCE: independently observed goal role sources overlap native construction sources".into());}}
 let input=observed_interface::join_shapes(&[fit_input,&p["actualIndependentObservedInputShape"]],0)?;let output=observed_interface::join_shapes(&[fit_output,&p["actualIndependentObservedOutputShape"]],0)?;
 if stage["inputShape"]!=input||stage["outputShape"]!=output||p["actualObservedInterfaceExpanded"]!=json!(input!=*fit_input||output!=*fit_output){return Err("E_INTEGRITY: independently observed goal role join changed".into());}Ok(())
}
