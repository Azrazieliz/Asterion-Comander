//! Requalify exact portable native computation in a different project from
//! genuinely fresh destination original input and separately held-out
//! outcomes. The origin capsule is usable only inside this transient study;
//! destination capsule examples are rebuilt from fresh actual executions.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
use super::{native_skill,goal_workflow_adapter};
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.trim().is_empty()).ok_or_else(||format!("E_INPUT: cross-project learning {k}"))}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: cross-project original learning".into())}else{Ok(())}}
fn seal(v:&Value)->Value{json!({"body":v,"digest":sha(&v.to_string())})}
fn unseal(v:&Value)->R<Value>{if v["digest"].as_str()!=Some(sha(&v["body"].to_string()).as_str()){return Err("E_INTEGRITY: cross-project original study cursor".into());}Ok(v["body"].clone())}
fn ids(v:&Value)->R<BTreeSet<String>>{
 let a=v.as_array().ok_or("E_SCOPE: separately selected destination source identities")?;let mut s=BTreeSet::new();
 for r in a{if !s.insert(r.as_str().ok_or("E_SCOPE: destination source identity")?.to_owned()){return Err("E_SCOPE: duplicate destination source".into());}}
 if s.is_empty(){return Err("E_SCOPE: original destination source selection required".into());}Ok(s)
}
// A previously empty collection does not define the type of every future
// source element. Only an exact, pure standalone program's directly read
// original container may reopen those holes for destination study. This
// is a candidate mapping shape; it is never persisted as qualification.
fn study_unobserved_holes(s:&mut Value){
 if s["kind"]=="unobserved"{*s=json!({"kind":"exact-source-study-unobserved-value","independentQualificationEstablished":false});return;}
 if let Some(fields)=s.get_mut("fields").and_then(Value::as_object_mut){for v in fields.values_mut(){study_unobserved_holes(v);}}
 if let Some(v)=s.get_mut("item"){study_unobserved_holes(v);}
 if let Some(rows)=s.get_mut("variants").and_then(Value::as_array_mut){for v in rows{study_unobserved_holes(v);}}
}
fn exact_stage_shape_path<'a>(s:&'a mut Value,path:&[String])->Option<&'a mut Value>{
 if path.is_empty(){return Some(s);}
 match s["kind"].as_str(){
  Some("record")=>exact_stage_shape_path(s["fields"].as_object_mut()?.get_mut(&path[0])?,&path[1..]),
  Some("array")if path[0].parse::<usize>().is_ok()=>exact_stage_shape_path(s.get_mut("item")?,&path[1..]),
  _=>None
 }
}
fn source_study_shapes(cap:&Value,target:&Value)->(Value,Value){
 let body=&cap["body"];let mut input=body["externalInputShape"].clone();let mut output=target.clone();
 let Some([stage])=body["stages"].as_array().map(Vec::as_slice)else{return(input,output);};
 if body["links"].as_array().is_none_or(|a|!a.is_empty())||body["externalEffectsAuthorized"]!=false||body["ambientCapabilitiesAllowed"]!=false{return(input,output);}
 let Some(id)=stage["id"].as_str()else{return(input,output);};
 for path in stage["sourceInputPaths"].as_array().into_iter().flatten().filter_map(Value::as_str){
  let mut parts=vec![id.to_owned()];parts.extend(path.split('/').skip(1).map(|p|p.replace("~1","/").replace("~0","~")));
  if let Some(value)=exact_stage_shape_path(&mut input,&parts){if matches!(value["kind"].as_str(),Some("record"|"array")){study_unobserved_holes(value);}}
 }
 // The independently selected original outcome remains a separate source
 // and is compared in full with native execution. Reopen only previously
 // unobserved output elements, not the shape of known values.
 study_unobserved_holes(&mut output);
 (input,output)
}
fn fits(v:&Value,s:&Value)->bool{
 if s["kind"]=="exact-source-study-unobserved-value"&&s["independentQualificationEstablished"]==false{return true;}
 if v.is_null(){return s["nullable"]==true||s["kind"]=="null";}
 match s["kind"].as_str(){
  Some("integer")=>v.is_i64()||v.is_u64(),Some("number")=>v.is_number(),Some("boolean")=>v.is_boolean(),Some("string")=>v.is_string(),
  Some("array")=>v.as_array().is_some_and(|a|a.iter().all(|v|fits(v,&s["item"]))),
  Some("record")=>v.as_object().is_some_and(|m|s["fields"].as_object().is_some_and(|fields|
    m.keys().all(|k|fields.contains_key(k))&&fields.iter().all(|(k,f)|m.get(k).map(|v|fits(v,f)).unwrap_or(f["optional"]==true)))),
  _=>false
 }
}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn escape(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn insert(v:&mut Value,path:&str,value:Value)->R<()>{
 let mut cur=v;let mut parts=path.strip_prefix('/').ok_or("E_TYPE: destination external skill input port")?.split('/').peekable();
 while let Some(p)=parts.next(){let k=p.replace("~1","/").replace("~0","~");
  let m=cur.as_object_mut().ok_or("E_TYPE: destination nested original skill input shape")?;
  if parts.peek().is_none(){if m.insert(k,value).is_some(){return Err("E_SCOPE: duplicate destination input role".into());}return Ok(());}
  cur=m.entry(k).or_insert_with(||json!({}));
 }Err("E_TYPE: empty destination input path".into())
}
#[path="cross_project_source_binding.rs"]
mod source_binding;
#[path="cross_project_source_survey.rs"]
mod source_survey;
fn source_cases(q:&Value,cap:&Value,target:&str,target_shape:&Value,c:&AtomicBool)->R<(Vec<Value>,Vec<Value>,Vec<Value>)>{
 let fit=ids(&q["fitSourceIds"])?;let eval=ids(&q["evaluationSourceIds"])?;
 if !fit.is_disjoint(&eval){return Err("E_SCOPE: destination fit and independent assessment roots intersect".into());}
 let historical=q["originOriginalContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str)
 .chain(cap["body"]["originalSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str))
 .chain(cap["body"]["stages"].as_array().into_iter().flatten().flat_map(|s|s["originalEvidenceSources"].as_array().into_iter().flatten()).flat_map(|r|std::iter::once(r["sourceSha256"].as_str()).flatten().chain(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str))))
 .collect::<BTreeSet<_>>();
 let (study_input_shape,study_target_shape)=source_study_shapes(cap,target_shape);
 let mut survey=source_survey::Survey::from_grant(&q["grant"]);let mut seen=BTreeSet::new();let mut body_pins=BTreeMap::new();let mut fit_cases=Vec::new();let mut eval_cases=Vec::new();let mut witnesses=Vec::new();
 for row in q["sourceObservations"].as_array().into_iter().flatten(){
  stop(c)?;let id=st(row,"sourceId")?;let assessment=eval.contains(id);if !assessment&&!fit.contains(id){continue;}
  let raw=st(row,"sourceJson")?;let pin=st(row,"sourceSha256")?;let scope=st(row,"sourceScopeDigest")?;
  if !seen.insert(id.to_owned())||historical.contains(pin)||sha(raw)!=pin||row["originalSourceSelected"]!=true||row["externalEffectsAuthorized"]!=false||
    !q["sourceScopes"].as_array().into_iter().flatten().any(|r|r["sourceId"]==id&&r["scopeDigest"]==scope&&r["ownerSelected"]==true&&r["externalEffectsAuthorized"]==false)||
    (assessment&&row["providerReportedOnly"]==true)||body_pins.insert(pin.to_owned(),assessment).is_some_and(|p|p!=assessment){
   return Err("E_SCOPE: destination original source identity, independence or extent changed".into());
  }
  let upstream=row["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().map(|p|p.as_str().filter(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("E_SCOPE: original destination upstream witness")).collect::<Result<BTreeSet<_>,_>>()?;
  for p in &upstream{if historical.contains(p)||body_pins.insert((*p).to_owned(),assessment).is_some_and(|p|p!=assessment){return Err("E_SCOPE: destination source witness overlaps original history or other assessment partition".into());}}
  let doc:Value=serde_json::from_str(raw).map_err(|_|"E_EVIDENCE: original destination source JSON")?;
  let mut candidates=Vec::new();if let Some(p)=row.get("selectedPointers"){
   for path in p.as_array().ok_or("E_SCOPE: selected destination field scope")?{let path=path.as_str().ok_or("E_TYPE: original selected destination pointer")?;
    source_survey::tables(doc.pointer(path).ok_or("E_SCOPE: exact selected destination pointer unavailable")?,path,&mut candidates,&mut survey,c)?;}
  }else{source_survey::tables(&doc,"",&mut candidates,&mut survey,c)?;}
  let mut compatible=Vec::new();
  for collection in candidates{let path=&collection.path;let rows=&collection.rows;
   let Some(binding)=source_binding::freeze(rows,&study_input_shape,target,&study_target_shape,assessment,&mut survey,c)?else{continue;};
   let mut cases=Vec::new();let mapping=binding.witness();
   for(i,r)in rows.iter().enumerate(){stop(c)?;let(input,expected)=binding.apply(r,&study_input_shape)?;let retained=super::engineering::resident_bytes(&json!([input,expected])).unwrap_or(u64::MAX).saturating_mul(2);survey.charge(1,retained,"retained exact original mapped case")?;
    let proof=json!({"sourceId":id,"sourceSha256":pin,"sourceScopeDigest":scope,"collectionPointer":path,"rowOrdinal":i,"actualOriginalRowPointer":collection.original_row_pointers[i],"actualOriginalCollectionRepresentation":collection.kind,"originalRowSha256":sha(&r.to_string()),"exactOriginalRoleMappingDigest":mapping["digest"]});
    cases.push(json!({"input":input,"expected":expected,"inputPin":sha(&input.to_string()),"originalWitness":proof}));
   }
   if cases.len()==rows.len()&&cases.len()>=2{compatible.push((path.clone(),cases,mapping));}
  }
  if compatible.len()!=1{return Err(format!("E_SCOPE: select unique exact original destination case collection for {id}"));}
  let(path,cases,mapping)=compatible.pop().unwrap();
  let mut witness=json!({"sourceId":id,"sourceSha256":pin,"sourceScopeDigest":scope,"originalIndependentWitnessSha256s":upstream,"collectionPointer":path,"exactOriginalRoleMapping":mapping,"partition":if assessment{"independent-assessment"}else{"construction-replay"}});
  if cases.iter().any(|r|!fits(&r["input"],&cap["body"]["externalInputShape"])||assessment&&!fits(&r["expected"],target_shape)){
   witness["actualSourceStudyInputShapeDigest"]=json!(sha(&study_input_shape.to_string()));witness["actualSourceStudyTargetShapeDigest"]=json!(sha(&study_target_shape.to_string()));witness["actualSourceStudyShapeNotIndependentlyQualified"]=json!(true);
  }
  witnesses.push(witness);
  if assessment{eval_cases.extend(cases);}else{fit_cases.extend(cases);}
 }
 if seen.len()!=fit.len()+eval.len(){return Err("E_SCOPE: original destination selected case sources unavailable".into());}
 let fit_pins=fit_cases.iter().filter_map(|r|r["inputPin"].as_str()).collect::<BTreeSet<_>>();
 let single=cap["body"]["stages"].as_array().is_some_and(|a|a.len()==1)&&cap["body"]["links"].as_array().is_some_and(Vec::is_empty);
 let historic_inputs=if single{native_skill::stage_observed_input_pins(&cap["body"]["stages"][0])?}else{BTreeSet::new()};
 let historic_graph_inputs=native_skill::known_independent_graph_input_pins(cap)?;
 let mut eval_pins=BTreeMap::new();let mut unique_eval=Vec::new();
 for row in eval_cases{
  let input=st(&row,"inputPin")?.to_owned();
  let historic=if single{let effective=row["input"].get("step1").cloned().unwrap_or_else(||if cap["body"]["stages"][0]["inputShape"]["kind"]=="record"{json!({})}else{Value::Null});historic_inputs.contains(&native_skill::stage_input_witness_digest(&effective)?)}else{false};
  if fit_pins.contains(input.as_str())||historic||historic_graph_inputs.contains(&native_skill::whole_input_witness_digest(&row["input"])?){return Err("E_SCOPE: identical known original input across construction and independent destination outcome assessment".into());}
  if let Some(old)=eval_pins.insert(input,row["expected"].clone()){if old!=row["expected"]{return Err("E_EVIDENCE: contradictory independent destination outcome labels".into());}continue;}
  unique_eval.push(row);
 }
 let source_key=|r:&Value|json!([r["sourceId"],r["sourceSha256"],r["sourceScopeDigest"]]).to_string();
 let expected_scopes=witnesses.iter().filter(|r|r["partition"]=="independent-assessment").map(|r|source_key(r)).collect::<BTreeSet<_>>();
 let actual_scopes=unique_eval.iter().map(|r|source_key(&r["originalWitness"])).collect::<BTreeSet<_>>();
 if actual_scopes!=expected_scopes{return Err("E_SCOPE: every selected independent destination source must contribute a distinct original assessment input".into());}
 let mut fit_seen=BTreeSet::new();fit_cases.retain(|r|fit_seen.insert(r["inputPin"].to_string()));
 if fit_cases.len()<2||unique_eval.len()<2||fit_cases.len()>48||unique_eval.len()>96{return Err("E_SCOPE: bounded distinct original destination replay and held-out outcomes required".into());}
 Ok((fit_cases,unique_eval,witnesses))
}
fn original_target(q:&Value,cap:&Value,c:&AtomicBool)->R<(String,Value,Value)>{
 let discovery=goal_workflow_adapter::discover(&json!({"objective":q["objective"],"skills":{"origin-portable-candidate":cap},
  "sourceObservations":[],"sourceScopes":[],"grant":q["grant"]}),c,false)?;
 let body=&discovery["draft"]["body"];let goal=&body["selectedGoal"];
 if body["independentOriginalObjectiveCoverageReview"]["candidateUnrepresentedModifierSignals"].as_array().into_iter().flatten()
    .any(|m|m["negativePolaritySignal"]==true||m["quantitySignal"]==true)||body["sharedObjectiveAnalysis"]["constraintClauses"].as_array().is_some_and(|a|!a.is_empty()){
  return Err("E_SCOPE: original destination constraints need independent review before qualification".into());
 }
 if !goal.is_object()||goal["selectionWitness"]["literalOutputRoleEstablished"]!=true{return Err("E_SCOPE: unique exact new original objective output role required for transfer".into());}
 let path=st(goal,"outputPath")?.to_owned();
 Ok((path,goal["shape"].clone(),discovery["draft"]["body"]["sourceObligationContract"].clone()))
}
fn revision(q:&Value)->String{sha(&json!({"objective":q["objective"],"originLease":q["originLeaseDigest"],"originCapsule":q["originArtifact"]["digest"],
 "fit":q["fitSourceIds"],"assessment":q["evaluationSourceIds"],"historicalPins":q["originOriginalContentPins"],
 "sources":q["sourceObservations"].as_array().into_iter().flatten().map(|r|json!([r["sourceId"],r["sourceSha256"],r["sourceScopeDigest"],r["selectedPointers"],r["originalIndependentWitnessSha256s"]])).collect::<Vec<_>>(),
}).to_string())}
fn portable_child(mut child:Value,fitting:bool)->Value{
 if fitting{if let Some(row)=child["value"].as_object_mut(){row.remove("capsule");}}child
}
fn hydrated_child(v:&Value,cap:&Value,fitting:bool)->R<Value>{
 let mut child=v.clone();
 if fitting{
  if child["value"].get("capsule").is_some(){return Err("E_INTEGRITY: historical origin source examples unexpectedly persisted in destination cursor".into());}
  child["value"]["capsule"]=cap.clone();
 }
 Ok(child)
}
fn suspended(v:&Value)->Value{json!({"state":"suspended","checkpoint":seal(v),"studyPhase":v["phase"],"actualFreshReplayCount":v["fitReceipts"].as_array().map(Vec::len).unwrap_or(0),
 "actualIndependentOutcomeCount":v["assessmentReceipts"].as_array().map(Vec::len).unwrap_or(0),"externalEffectsAuthorized":false,"activationAuthorized":false})}
pub fn study(q:&Value,c:&AtomicBool)->R<Value>{
 stop(c)?;let objective=st(q,"objective")?;
 if q["externalEffectsAuthorized"]!=false||q["pureDestinationStudyOnly"]!=true||st(q,"originLeaseDigest")?.len()!=64{return Err("E_SCOPE: exact reviewed origin competence and destination local study required".into());}
 let cap=&q["originArtifact"];
 if cap["body"]["schema"]!="asterion.control.native-computation-skill/1"{return super::cross_project_method::study(q,c);}
 native_skill::validate_capsule(cap)?;
 let mut v=if q["checkpoint"].is_null(){
  let(target,shape,contract)=original_target(q,cap,c)?;
  json!({"schema":"asterion.control.cross-project-native-transfer-cursor/1","revision":revision(q),"phase":"fit-replay","targetOutputPath":target,
   "targetShape":shape,"originalDestinationObjectiveContract":contract,"independentExecutionBasis":"original-frozen-origin-program-graph","at":0,"child":null,"fitReceipts":[],"assessmentReceipts":[],"destinationCapsule":null})
 }else{unseal(&q["checkpoint"])?};
 if v["schema"]!="asterion.control.cross-project-native-transfer-cursor/1"||v["revision"]!=revision(q){return Err("E_SCOPE: original cross-project source selection or origin capability changed".into());}
 let target=st(&v,"targetOutputPath")?.to_owned();
 let(fit,eval,source_witnesses)=source_cases(q,cap,&target,&v["targetShape"],c)?;
 let binding_revision=sha(&json!(source_witnesses).to_string());
 if v["exactOriginalRoleMappingRevision"].is_null(){if v["at"]!=0||!v["fitReceipts"].as_array().is_some_and(Vec::is_empty){return Err("E_SCOPE: transfer continuation predates frozen original role mapping".into());}v["exactOriginalRoleMappingRevision"]=json!(binding_revision);}
 else if v["exactOriginalRoleMappingRevision"]!=binding_revision{return Err("E_SCOPE: exact original destination role mapping changed".into());}
 let at=v["at"].as_u64().unwrap_or(u64::MAX)as usize;
 let fitting=v["phase"]=="fit-replay";let frozen_origin_graph=match v["independentExecutionBasis"].as_str(){None=>false,Some("original-frozen-origin-program-graph")=>true,Some(_)=>return Err("E_INTEGRITY: unknown frozen destination independent execution basis".into())};let origin_execution=fitting||frozen_origin_graph;
 let cases=if fitting{&fit}else{&eval};
 if at>cases.len()||v[if fitting{"fitReceipts"}else{"assessmentReceipts"}].as_array().is_none_or(|a|a.len()!=at){return Err("E_INTEGRITY: destination original case continuation position changed".into());}
 if at==cases.len(){
  if fitting{
   let destination=native_skill::rebase_from_fresh_executions(cap,objective,&format!("destination-native-transfer:{}",revision(q)),
      v["fitReceipts"].as_array().ok_or("E_INTEGRITY: fresh destination replay receipts")?.as_slice(),&source_witnesses,&q["originOriginalContentPins"],st(q,"originLeaseDigest")?,c)?;
   v["destinationCapsule"]=destination;v["phase"]=json!("independent-assessment");v["at"]=json!(0);v["child"]=Value::Null;
   return Ok(suspended(&v));
  }
  let passed=v["assessmentReceipts"].as_array().unwrap().iter().all(|r|r["actualOriginalOutcomeMatched"]==true);
  let qualified=if passed&&frozen_origin_graph{
   let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
   match native_skill::qualify_independent_destination_graph(cap,&v["destinationCapsule"],v["fitReceipts"].as_array().unwrap(),&eval,v["assessmentReceipts"].as_array().unwrap(),memory){
    Ok(qualified)=>qualified,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)if e.starts_with("E_RESOURCE: native skill requires at least ")=>{let minimum=e.strip_prefix("E_RESOURCE: native skill requires at least ").and_then(|v|v.split_whitespace().next()).and_then(|v|v.parse::<u64>().ok()).unwrap_or(memory.saturating_add(1));let mut pending=suspended(&v);pending["blocker"]=json!({"kind":"memory","minimumMemoryBytes":minimum,"detail":e});return Ok(pending);},
    Err(e)=>return Ok(json!({"state":"cross-project-native-competence-portable-interface-unresolved","actualIndependentOriginalGraphOutcomePassed":true,"actualOriginalDestinationPortableInterfaceQualified":false,"actualOriginalInterfaceProofBlocker":e,"originalDestinationObjective":objective,"originArtifactDigest":cap["digest"],"originLeaseDigest":q["originLeaseDigest"],"actualIndependentOriginalOutcomeComparisons":v["assessmentReceipts"],"selectedDestinationOriginalSources":source_witnesses,"sourceDisjointEvaluationPassed":false,"historicalSourceExampleValuesRetained":false,"originExecutionAuthorityTransferred":false,"externalEffectsAuthorized":false,"activationAuthorized":false,"complete":true}))
   }
  }else if passed{v["destinationCapsule"].clone()}else{Value::Null};
  let graph_proof=qualified["body"]["actualIndependentObservedGraphQualification"].clone();
  return Ok(json!({"state":if passed{"cross-project-native-competence-independently-requalified"}else{"cross-project-native-competence-unqualified"},
   "originalDestinationObjective":objective,"originalDestinationObjectiveContract":v["originalDestinationObjectiveContract"],"originArtifactDigest":cap["digest"],"originLeaseDigest":q["originLeaseDigest"],
   "destinationCapsule":qualified,"actualFrozenDestinationPreAssessmentCapsuleDigest":v["destinationCapsule"]["digest"],"actualIndependentObservedGraphQualification":graph_proof,"actualIndependentlyObservedDestinationGraphContractEstablished":passed&&frozen_origin_graph,"actualFreshDestinationStageReplays":v["fitReceipts"],
   "actualIndependentOriginalOutcomeComparisons":v["assessmentReceipts"],"selectedDestinationOriginalSources":source_witnesses,
   "sourceDisjointEvaluationPassed":passed,"historicalSourceExampleValuesRetained":false,"originExecutionAuthorityTransferred":false,
   "historicalLabelsUsedForFreshAssessment":false,"originalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"activationAuthorized":false,"complete":true}));
 }
 let current=if origin_execution{cap.clone()}else{v["destinationCapsule"].clone()};let row=&cases[at];
 if v["child"].is_null(){
  let started=native_skill::start(&json!({"capsule":current,"inputs":row["input"],"requestId":format!("fresh-transfer-{}-{at}",if fitting{"fit"}else{"eval"}),"grant":q["grant"]}),c)?;
  v["child"]=portable_child(started["checkpoint"].clone(),origin_execution);
 }
 let child=hydrated_child(&v["child"],&current,origin_execution)?;
 let actual=native_skill::resume(&json!({"checkpoint":child,"grant":q["grant"]}),c)?;
 if actual["state"]=="suspended"{v["child"]=portable_child(actual["checkpoint"].clone(),origin_execution);return Ok(suspended(&v));}
 if actual["state"]!="completed"{return Ok(json!({"state":"cross-project-native-competence-execution-unqualified","actualDestinationExecution":actual,"externalEffectsAuthorized":false,"activationAuthorized":false,"complete":true}));}
 if fitting{
  v["fitReceipts"].as_array_mut().unwrap().push(json!({"freshOriginalInput":row["input"],"originalInputWitness":row["originalWitness"],"actualExecution":actual}));
 }else{
  let actual_value=actual["results"].pointer(&target).ok_or("E_EVIDENCE: actual destination target output missing")?;
  let mut receipt=json!({"originalInputWitness":row["originalWitness"],"originalInputSha256":row["inputPin"],
   "actualOriginalOutcomeMatched":actual_value==&row["expected"],"actualOutputDigest":sha(&actual_value.to_string()),"independentExpectedOutcomeDigest":sha(&row["expected"].to_string()),
   "actualNativeStageReceipts":actual["stageReceipts"]});
  if frozen_origin_graph{
   receipt["actualCompleteOriginalExternalInputDigest"]=actual["externalInputDigest"].clone();
   receipt["actualIndependentObservedStageTypes"]=json!(native_skill::observe_independent_destination_stage_types(cap,&row["input"],&actual)?);
  }
  v["assessmentReceipts"].as_array_mut().unwrap().push(receipt);
 }
 v["at"]=json!(at+1);v["child"]=Value::Null;Ok(suspended(&v))
}
