//! Harvest the actual terminal computation of a source-qualified original
//! multi-stage goal as a reusable closed native program. Freeze the exact
//! role mapping before independent outcomes; construction replays are
//! predictions, never independent labels or invocation defaults.
use super::*;
use super::super::{engineering,goal_competence_acquisition};
#[derive(Clone)]
struct Plan{program:Value,bindings:BTreeMap<String,String>,stages:BTreeSet<String>,identity:String,selected_source_role:String}
fn plan(cap:&Value,target:&str,mapping:&Value)->R<Option<Plan>>{
 native_skill::validate_capsule(cap)?;
 let original=&cap["body"];let stages=original["stages"].as_array().ok_or("E_INTEGRITY: harvest source stages")?;
 if stages.len()<2{return Ok(None);}
 let (terminal,_)=parts(target)?;let mut required=BTreeSet::from([terminal.to_owned()]);let links=original["links"].as_array().ok_or("E_INTEGRITY: harvest source links")?;
 let mut frontier=vec![terminal.to_owned()];while let Some(stage)=frontier.pop(){for link in links.iter().filter(|l|l["toStage"]==stage){let from=st(link,"fromStage")?.to_owned();if required.insert(from.clone()){frontier.push(from);}}}
 if required.is_empty()||!required.iter().all(|id|stages.iter().any(|s|s["id"]==*id)){return Err("E_INTEGRITY: terminal dependency closure".into());}
 let mut selected=cap.clone();let body=&mut selected["body"];
 body["stages"]=json!(stages.iter().filter(|s|s["id"].as_str().is_some_and(|id|required.contains(id))).collect::<Vec<_>>());
 body["links"]=json!(links.iter().filter(|l|l["toStage"].as_str().is_some_and(|id|required.contains(id))).collect::<Vec<_>>());
 body["externalInputShape"]["fields"].as_object_mut().ok_or("E_INTEGRITY: original composed external input roles")?.retain(|id,_|required.contains(id));
 let mut bindings=BTreeMap::new();let mut original_output=None;
 for r in mapping["bindings"].as_array().ok_or("E_INTEGRITY: original terminal mapped roles")?{
  if r["expectedOutput"]==true{if r["port"]!=target||original_output.replace(st(r,"field")?.to_owned()).is_some(){return Ok(None);}continue;}
  let port=st(r,"port")?;let(stage,_)=parts(port)?;if !required.contains(stage){continue;}
  if !matches!(r["correspondenceEvidence"].as_str(),Some("exact-label-and-type"|"exact-nested-role-and-type")){return Ok(None);}
  let field=st(r,"sourceFieldPointer")?;if bindings.values().any(|p:&String|overlaps(p,field)){return Ok(None);}
  bindings.insert(port.into(),field.into());
 }
 if bindings.is_empty(){return Ok(None);}let Some(selected_source_role)=original_output else{return Ok(None);};
 let identity=sha(&json!([cap["digest"],target,required,bindings,selected_source_role,mapping["mappingDigest"]]).to_string());
 let mut program=match goal_competence_acquisition::compile_qualified_terminal_harvest(&selected,target,&bindings,&identity){Ok(p)=>p,Err(e)if e.starts_with("E_SCOPE")||e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 // Expose the independently mapped source output role as a real record
 // field. A future planner can now connect this exact named role to a
 // different acquired procedure's typed input, not a generic step number.
 let output=program["body"].clone();let fields=BTreeMap::from([(selected_source_role.clone(),output)]);
 program["body"]=json!({"op":"record","fields":fields});
 engineering::validate_owned_execution(&program)?;
 Ok(Some(Plan{program,bindings,stages:required,identity,selected_source_role}))
}
fn projected(composite:&Value,bindings:&BTreeMap<String,String>)->R<Value>{
 let mut out=json!({});for(port,field)in bindings{let value=composite.pointer(port).ok_or("E_EVIDENCE: exact original harvest input role unavailable")?.clone();insert(&mut out,field,value)?;}Ok(out)
}
pub(super) fn prepare(cap:&Value,target:&str,mapping:&Value,grant:&Value,c:&AtomicBool)->R<Option<Value>>{
 let Some(plan)=plan(cap,target,mapping)?else{return Ok(None);};
 let original=&cap["body"];let stages=original["stages"].as_array().unwrap();
 let mut support=Vec::new();let mut inherited=BTreeSet::new();
 inherited.extend(original["originalSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 for stage in stages.iter().filter(|s|s["id"].as_str().is_some_and(|id|plan.stages.contains(id))){for row in stage["originalEvidenceSources"].as_array().into_iter().flatten(){if !support.contains(row){support.push(row.clone());}if let Some(pin)=row["sourceSha256"].as_str(){inherited.insert(pin.into());}inherited.extend(row["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}}
 let mut examples=Vec::new();let mut known=BTreeSet::new();
 let count=stages.iter().filter(|s|s["id"].as_str().is_some_and(|id|plan.stages.contains(id))).map(|s|s["sourceExamples"].as_array().map(Vec::len).unwrap_or(0)).max().unwrap_or(0);
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["steps"].as_u64().or_else(||grant["work"].as_u64()).unwrap_or(0);
 if work==0||count<2||support.is_empty(){return Ok(None);}
 let mut bytes=0u64;for i in 0..count{stop(c)?;
  let mut input=json!({});let mut witness=Vec::new();let mut complete=true;
  for(port,field)in &plan.bindings{let(stage,path)=parts(port)?;let Some(rows)=stages.iter().find(|r|r["id"]==stage).and_then(|r|r["sourceExamples"].as_array()).filter(|rows|!rows.is_empty())else{complete=false;break;};
   let row=&rows[i%rows.len()];let Some(value)=row["input"].pointer(path)else{complete=false;break;};
   insert(&mut input,field,value.clone())?;witness.push(json!({"actualOriginalStage":stage,"actualSourceExampleDigest":row["sourceRowDigest"],"actualOriginalStagePort":port,"actualSemanticInputRole":field}));
  }
  if !complete{continue;}let digest=sha(&input.to_string());if !known.insert(digest){continue;}
  let sample=json!({"input":input,"matched":true,"evidenceKind":"source-executable-prediction-replay","actualOriginalComponentSourceRoleWitnesses":witness,"actualWholeOriginalOutcomeObserved":false});
  let extent=engineering::resident_bytes(&sample)?.saturating_mul(2);if bytes.saturating_add(extent)>memory/16{break;}bytes+=extent;examples.push(sample);
 }
 if examples.len()<2{return Ok(None);}
 let source=format!("objective-derived-terminal-harvest:{}",plan.identity);
 let objective=format!("{} (terminal source role: {})",original["originalObjective"].as_str().unwrap_or("original source computation"),plan.selected_source_role);
 let candidate=json!({"complete":true,"externalEffectsAuthorized":false,"publicationAuthorized":false,"sourceRoot":source,"originalObjective":objective,"program":plan.program,"prospectiveEvaluation":examples,"sourceExamplesAreExecutablePredictions":true,"originalEvidenceSources":support,"originalSourceContentPins":inherited});
 let create=native_skill::create(&json!({"name":format!("terminal-harvest-{}",&plan.identity[..24]),"objective":objective,"sourceRoot":source,"candidates":[candidate],"grant":grant}),c);
 let made=match create{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_EVIDENCE")||e.starts_with("E_TYPE")||e.starts_with("E_SCOPE")=>return Ok(None),Err(e)=>return Err(e)};
 let capsule=&made["capsule"];if made["state"]!="native-computation-skill-created"{return Ok(None);}native_skill::validate_capsule(capsule)?;
 let known=capsule["body"]["stages"][0]["sourceExamples"].as_array().into_iter().flatten().map(|r|sha(&r["input"].to_string())).collect::<BTreeSet<_>>();
 Ok(Some(json!({"schema":"asterion.control.frozen-terminal-harvest/1","actualOriginalComposedCapsuleDigest":cap["digest"],"actualOriginalTargetPath":target,"actualOriginalMappingDigest":mapping["mappingDigest"],"actualHarvestPlanIdentity":plan.identity,"actualRequiredOriginalStageIds":plan.stages,"actualOriginalStagePortToSemanticInputRole":plan.bindings,"actualSelectedOriginalOutputRole":plan.selected_source_role,"actualPredictionReplayConstructionInputPins":known,"capsule":capsule,"actualIndependentCases":[],"currentChild":null,"actualPreviousWholeReceipt":null,"failed":false,"independentOutcomeValuesConsultedDuringConstruction":false,"externalEffectsAuthorized":false})))
}
pub(super) fn validate(state:&Value,cap:&Value,target:&str,mapping:&Value)->R<()>{
 if state.is_null(){return Ok(());}
 let Some(plan)=plan(cap,target,mapping)?else{return Err("E_INTEGRITY: frozen terminal harvest source plan unavailable".into());};let capsule=&state["capsule"];native_skill::validate_capsule(capsule)?;
 if state["schema"]!="asterion.control.frozen-terminal-harvest/1"||state["actualOriginalComposedCapsuleDigest"]!=cap["digest"]||state["actualOriginalTargetPath"]!=target||state["actualOriginalMappingDigest"]!=mapping["mappingDigest"]||state["actualHarvestPlanIdentity"]!=plan.identity||state["actualOriginalStagePortToSemanticInputRole"]!=json!(plan.bindings)||state["actualRequiredOriginalStageIds"]!=json!(plan.stages)||capsule["body"]["stages"].as_array().is_none_or(|a|a.len()!=1||a[0]["program"]!=plan.program){return Err("E_INTEGRITY: frozen original terminal harvest changed".into());}
 let known=capsule["body"]["stages"][0]["sourceExamples"].as_array().into_iter().flatten().map(|r|sha(&r["input"].to_string())).collect::<BTreeSet<_>>();
 if state["actualPredictionReplayConstructionInputPins"]!=json!(known){return Err("E_INTEGRITY: harvest predictive source inputs changed".into());}
 Ok(())
}
/// Independently execute the harvested source-owned program on the exact
/// original case already being compared against the whole incumbent graph.
pub(super) fn advance(state:&mut Value,row:&Value,whole:&Value,grant:&Value,c:&AtomicBool)->R<bool>{
 if state.is_null()||state["failed"]==true{return Ok(true);}
 let bindings:BTreeMap<String,String>=serde_json::from_value(state["actualOriginalStagePortToSemanticInputRole"].clone()).map_err(|_|"E_INTEGRITY: frozen harvest role binding")?;
 let input=projected(&row["input"],&bindings)?;let digest=sha(&input.to_string());
 if state["actualPredictionReplayConstructionInputPins"].as_array().into_iter().flatten().any(|p|p==&json!(digest)){state["failed"]=json!(true);state["failureReason"]=json!("independent projected input repeats original construction replay");return Ok(true);}
 let cap=state["capsule"].clone();let expected_input=native_skill::whole_input_witness_digest(&json!({"step1":input}))?;let at=state["actualIndependentCases"].as_array().map(Vec::len).unwrap_or(0);
 if state["currentChild"].is_null(){let start=match native_skill::start(&json!({"capsule":cap,"inputs":{"step1":input},"requestId":format!("harvest-{at}"),"grant":grant}),c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_TYPE")=>{state["failed"]=json!(true);return Ok(true);},Err(e)=>return Err(e)};state["currentChild"]=start["checkpoint"].clone();}
 if state["currentChild"]["value"]["capsule"]["digest"]!=cap["digest"]||state["currentChild"]["value"]["externalInputDigest"]!=expected_input{return Err("E_INTEGRITY: harvested independent original input changed".into());}
 let actual=match native_skill::resume(&json!({"checkpoint":state["currentChild"],"grant":grant}),c){Ok(v)=>v,Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_SCOPE")=>{state["failed"]=json!(true);return Ok(true);},Err(e)=>return Err(e)};
 if actual["state"]=="suspended"{state["currentChild"]=actual["checkpoint"].clone();return Ok(false);}
 if actual["state"]!="completed"||actual["skillDigest"]!=cap["digest"]||actual["externalInputDigest"]!=expected_input{state["failed"]=json!(true);state["failureReason"]=actual["blocker"].clone();return Ok(true);}
 let Some(role)=state["actualSelectedOriginalOutputRole"].as_str()else{return Err("E_INTEGRITY: harvested original output role".into());};
 let Some(value)=actual["results"]["step1"].get(role)else{state["failed"]=json!(true);return Ok(true);};let actual_pin=sha(&value.to_string());
 let passed=value==&row["expected"]&&whole["matchedIndependentOriginalOutcome"]==true&&whole["actualOutputSha256"]==actual_pin;
 state["currentChild"]=Value::Null;
 state["actualIndependentCases"].as_array_mut().ok_or("E_INTEGRITY: harvest current assessment cases")?.push(json!({"actualOriginalIndependentInputSha256":row["inputPin"],"actualProjectedSemanticInputSha256":digest,"expectedOutcomeSha256":whole["expectedOutcomeSha256"],"actualIncumbentOutputSha256":whole["actualOutputSha256"],"actualHarvestedOutputSha256":actual_pin,"matchedIndependentOriginalOutcome":passed,"actualIncumbentNativeSteps":whole["actualNativeSteps"],"actualHarvestedNativeSteps":actual["totalSteps"],"actualExecutionReceipts":actual["stageReceipts"]}));
 if !passed{state["failed"]=json!(true);}Ok(true)
}
pub(super) fn qualify(state:&Value,original:&Value,mapping:&Value,cases:usize)->R<Option<Value>>{
 if state.is_null()||state["failed"]!=false{return Ok(None);}
 let rows=state["actualIndependentCases"].as_array().ok_or("E_INTEGRITY: terminal harvest comparison outcomes")?;
 if rows.len()!=cases||rows.len()<2||rows.iter().any(|r|r["matchedIndependentOriginalOutcome"]!=true)||rows.iter().filter_map(|r|r["actualProjectedSemanticInputSha256"].as_str()).collect::<BTreeSet<_>>().len()<2{return Ok(None);}
 let mut old=0u64;let mut new=0u64;let mut no_work_regression=true;
 for row in rows{let(Some(a),Some(b))=(row["actualIncumbentNativeSteps"].as_u64(),row["actualHarvestedNativeSteps"].as_u64())else{return Ok(None);};old=old.saturating_add(a);new=new.saturating_add(b);no_work_regression&=b<=a;}
 let original_inputs=mapping["bindings"].as_array().into_iter().flatten().filter(|r|r["expectedOutput"]!=true).count();
 let harvested_inputs=state["actualOriginalStagePortToSemanticInputRole"].as_object().map_or(0,|m|m.len());
 let original_stage_count=original["body"]["stages"].as_array().map_or(0,Vec::len);
 let closure_count=state["actualRequiredOriginalStageIds"].as_array().map_or(0,Vec::len);
 let scope_gain=closure_count<original_stage_count&&harvested_inputs<original_inputs;
 let work_gain=no_work_regression&&new<old;
 if !scope_gain&&!work_gain{return Ok(None);}
 let capsule=native_skill::with_whole_graph_assessment(&state["capsule"],&json!({"sourceId":mapping["sourceId"],"sourceSha256":mapping["sourceSha256"],"sourceScopeDigest":mapping["sourceScopeDigest"],"originalIndependentWitnessSha256s":mapping["originalIndependentWitnessSha256s"],"supportKind":"independent-assessment"}))?;
 Ok(Some(json!({"schema":"asterion.control.independently-qualified-harvested-terminal-mechanism/1","capsule":capsule,"actualOriginalWholeGraphRecoverablePredecessor":original,"actualOriginalComposedCapsuleDigest":state["actualOriginalComposedCapsuleDigest"],"actualOriginalTargetPath":state["actualOriginalTargetPath"],"actualSelectedOriginalOutputRole":state["actualSelectedOriginalOutputRole"],"actualFrozenNamedInputRoleMapping":state["actualOriginalStagePortToSemanticInputRole"],"actualCompleteOriginalIndependentComparisons":rows,"actualAllOriginalTerminalBehaviorsPreserved":true,"actualOriginalRequiredInputRoleCount":original_inputs,"actualHarvestedRequiredInputRoleCount":harvested_inputs,"actualOriginalStageCount":original_stage_count,"actualRetainedTerminalDependencyStageCount":closure_count,"actualMeasuredIncumbentNativeSteps":old,"actualMeasuredHarvestedNativeSteps":new,"actualReducedTerminalDependencyAndInputScope":scope_gain,"actualMeasuredNativeExecutionBenefit":work_gain,"actualHistoricalOutcomeValuesEmbeddedInProgram":false,"activationAuthorized":false,"externalEffectsAuthorized":false})))
}

/// Rebind the actual compiled original goal's external inputs, never the
/// independent assessment's expected values. Verify that every original
/// stage is the same source-owned computation before projecting the cut.
pub(super) fn current_original_input(harvested:&Value,definition:&Value)->R<Option<Value>>{
 let predecessor=&harvested["actualOriginalWholeGraphRecoverablePredecessor"];native_skill::validate_capsule(predecessor)?;
 let nodes=definition["body"]["nodes"].as_array().ok_or("E_INTEGRITY: actual original closed workflow nodes")?;
 let old=predecessor["body"]["stages"].as_array().ok_or("E_INTEGRITY: harvested predecessor stage graph")?;
 let mut inputs=json!({});let mut offset=0usize;
 for node in nodes{if node["kind"]!="native"{return Ok(None);}let cap=&node["capsule"];native_skill::validate_capsule(cap)?;let stages=cap["body"]["stages"].as_array().unwrap();
  for(i,stage)in stages.iter().enumerate(){if old.get(offset+i).is_none_or(|prior|prior["programDigest"]!=stage["programDigest"]){return Ok(None);}if let Some(value)=node["inputs"].get(st(stage,"id")?){inputs[format!("step{}",offset+i+1)]=value.clone();}}
  offset+=stages.len();
 }
 if offset!=old.len(){return Ok(None);}
 let bindings:BTreeMap<String,String>=serde_json::from_value(harvested["actualFrozenNamedInputRoleMapping"].clone()).map_err(|_|"E_INTEGRITY: frozen harvested semantic role mapping")?;
 Ok(projected(&inputs,&bindings).ok())
}
