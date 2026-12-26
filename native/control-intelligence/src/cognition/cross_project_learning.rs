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
fn fits(v:&Value,s:&Value)->bool{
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
fn flat_input(row:&Value,shape:&Value)->R<Option<(Value,BTreeSet<String>)>>{
 let Some(m)=row.as_object()else{return Ok(None);};let mut expected=Vec::new();
 fn internal(s:&Value)->bool{s["kind"]=="supplied-by-upstream"||s["fields"].as_object().is_some_and(|f|f.values().any(internal))}
 fn select(shape:&Value,path:&str,depth:usize,row:&serde_json::Map<String,Value>,out:&mut Vec<(String,Value)>)->bool{
  if shape["kind"]=="supplied-by-upstream"||shape["optional"]==true{return true;}
  if let Some(fields)=shape["fields"].as_object(){
   if depth>=2&&!internal(shape){let leaf=path.rsplit('/').next().unwrap_or("").replace("~1","/").replace("~0","~");
    let matches=row.iter().filter(|(k,v)|canon(k)==canon(&leaf)&&fits(v,shape)).count();
    if matches>1{return false;}if matches==1{out.push((path.to_owned(),shape.clone()));return true;}}
   return fields.iter().all(|(k,v)|select(v,&format!("{path}/{}",escape(k)),depth+1,row,out));
  }out.push((path.to_owned(),shape.clone()));true
 }
 if !select(shape,"",0,m,&mut expected){return Ok(None);}
 let mut value=json!({});let mut chosen=BTreeSet::new();
 for(path,ty)in expected{
  let leaf=path.rsplit('/').next().unwrap_or("").replace("~1","/").replace("~0","~");
  let matches=m.iter().filter(|(k,v)|canon(k)==canon(&leaf)&&fits(v,&ty)).collect::<Vec<_>>();
  if matches.len()!=1||!chosen.insert(matches[0].0.clone()){return Ok(None);}
  insert(&mut value,&path,matches[0].1.clone())?;
 }
 // Stage wrappers with no remaining external input are represented
 // as empty records; they do not require a fictitious source column.
 fn empty_wrappers(value:&mut Value,shape:&Value){
  if let Some(fields)=shape["fields"].as_object(){if let Some(m)=value.as_object_mut(){
   for(k,s)in fields{if s["optional"]==true||s["kind"]=="supplied-by-upstream"{continue;}
    if !m.contains_key(k)&&s["kind"]=="record"{m.insert(k.clone(),json!({}));}
    if let Some(v)=m.get_mut(k){empty_wrappers(v,s);}
   }
  }}
 }
 empty_wrappers(&mut value,shape);
 Ok(fits(&value,shape).then_some((value,chosen)))
}
fn row_case(row:&Value,input_shape:&Value,target:&str,target_shape:&Value,assessment:bool)->R<Option<(Value,Value)>>{
 let explicit=row.get("input").filter(|v|fits(v,input_shape));
 let (input,used)=if let Some(i)=explicit{(i.clone(),BTreeSet::from(["input".to_owned()]))}
 else{let Some(v)=flat_input(row,input_shape)?else{return Ok(None);};v};
 if !assessment{return Ok(Some((input,Value::Null)));}
 let nested=row.get("expected").or_else(||row.get("observedOutput")).or_else(||row.get("originalOutcome"));
 let expected=if let Some(v)=nested.and_then(|r|r.pointer(target).filter(|v|fits(v,target_shape)).or_else(||fits(r,target_shape).then_some(r))){v.clone()}
 else{
  let leaf=target.rsplit('/').next().unwrap_or("").replace("~1","/").replace("~0","~");
  let choices=row.as_object().into_iter().flatten().filter(|(k,v)|!used.contains(*k)&&canon(k)==canon(&leaf)&&fits(v,target_shape)).collect::<Vec<_>>();
  if choices.len()!=1{return Ok(None);}choices[0].1.clone()
 };
 Ok(Some((input,expected)))
}
fn tables(v:&Value,path:&str,out:&mut Vec<(String,Vec<Value>)>,depth:u8,c:&AtomicBool)->R<()>{
 stop(c)?;if depth>10||out.len()>24{return Err("E_RESOURCE: original destination source case tables".into());}
 if let Some(rows)=v.as_array(){if (2..=128).contains(&rows.len())&&rows.iter().all(Value::is_object){out.push((path.to_owned(),rows.clone()));}}
 if let Some(m)=v.as_object(){for(k,v)in m{tables(v,&format!("{path}/{}",escape(k)),out,depth+1,c)?;}}
 Ok(())
}
fn source_cases(q:&Value,cap:&Value,target:&str,target_shape:&Value,c:&AtomicBool)->R<(Vec<Value>,Vec<Value>,Vec<Value>)>{
 let fit=ids(&q["fitSourceIds"])?;let eval=ids(&q["evaluationSourceIds"])?;
 if !fit.is_disjoint(&eval){return Err("E_SCOPE: destination fit and independent assessment roots intersect".into());}
 let historical=q["originOriginalContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str)
 .chain(cap["body"]["originalSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str))
 .chain(cap["body"]["stages"].as_array().into_iter().flatten().flat_map(|s|s["originalEvidenceSources"].as_array().into_iter().flatten()).flat_map(|r|std::iter::once(r["sourceSha256"].as_str()).flatten().chain(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str))))
 .collect::<BTreeSet<_>>();
 let mut seen=BTreeSet::new();let mut body_pins=BTreeMap::new();let mut fit_cases=Vec::new();let mut eval_cases=Vec::new();let mut witnesses=Vec::new();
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
    tables(doc.pointer(path).ok_or("E_SCOPE: exact selected destination pointer unavailable")?,path,&mut candidates,0,c)?;}
  }else{tables(&doc,"",&mut candidates,0,c)?;}
  let mut compatible=Vec::new();
  for(path,rows)in candidates{
   let mut cases=Vec::new();
   for(i,r)in rows.iter().enumerate(){if let Some((input,expected))=row_case(r,&cap["body"]["externalInputShape"],target,target_shape,assessment)?{
    let proof=json!({"sourceId":id,"sourceSha256":pin,"sourceScopeDigest":scope,"collectionPointer":path,"rowOrdinal":i,"originalRowSha256":sha(&r.to_string())});
    cases.push(json!({"input":input,"expected":expected,"inputPin":sha(&input.to_string()),"originalWitness":proof}));
   }}
   if cases.len()==rows.len()&&cases.len()>=2{compatible.push((path,cases));}
  }
  if compatible.len()!=1{return Err(format!("E_SCOPE: select unique exact original destination case collection for {id}"));}
  let(path,cases)=compatible.pop().unwrap();
  witnesses.push(json!({"sourceId":id,"sourceSha256":pin,"sourceScopeDigest":scope,"originalIndependentWitnessSha256s":upstream,"collectionPointer":path,"partition":if assessment{"independent-assessment"}else{"construction-replay"}}));
  if assessment{eval_cases.extend(cases);}else{fit_cases.extend(cases);}
 }
 if seen.len()!=fit.len()+eval.len(){return Err("E_SCOPE: original destination selected case sources unavailable".into());}
 let fit_pins=fit_cases.iter().filter_map(|r|r["inputPin"].as_str()).collect::<BTreeSet<_>>();
 let historic_inputs=if cap["body"]["stages"].as_array().is_some_and(|a|a.len()==1)&&cap["body"]["links"].as_array().is_some_and(Vec::is_empty){
  cap["body"]["stages"][0]["sourceExamples"].as_array().into_iter().flatten().map(|r|sha(&json!({"step1":r["input"]}).to_string())).collect::<BTreeSet<_>>()
 }else{BTreeSet::new()};
 let mut eval_pins=BTreeMap::new();let mut unique_eval=Vec::new();
 for row in eval_cases{
  let input=st(&row,"inputPin")?.to_owned();
  if fit_pins.contains(input.as_str())||historic_inputs.contains(&input){return Err("E_SCOPE: identical known original input across construction and independent destination outcome assessment".into());}
  if let Some(old)=eval_pins.insert(input,row["expected"].clone()){if old!=row["expected"]{return Err("E_EVIDENCE: contradictory independent destination outcome labels".into());}continue;}
  unique_eval.push(row);
 }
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
pub(super) fn study(q:&Value,c:&AtomicBool)->R<Value>{
 stop(c)?;let objective=st(q,"objective")?;
 if q["externalEffectsAuthorized"]!=false||q["pureDestinationStudyOnly"]!=true||st(q,"originLeaseDigest")?.len()!=64{return Err("E_SCOPE: exact reviewed origin competence and destination local study required".into());}
 let cap=&q["originArtifact"];
 if cap["body"]["schema"]!="asterion.control.native-computation-skill/1"{return super::cross_project_method::study(q,c);}
 native_skill::validate_capsule(cap)?;
 let mut v=if q["checkpoint"].is_null(){
  let(target,shape,contract)=original_target(q,cap,c)?;
  json!({"schema":"asterion.control.cross-project-native-transfer-cursor/1","revision":revision(q),"phase":"fit-replay","targetOutputPath":target,
   "targetShape":shape,"originalDestinationObjectiveContract":contract,"at":0,"child":null,"fitReceipts":[],"assessmentReceipts":[],"destinationCapsule":null})
 }else{unseal(&q["checkpoint"])?};
 if v["schema"]!="asterion.control.cross-project-native-transfer-cursor/1"||v["revision"]!=revision(q){return Err("E_SCOPE: original cross-project source selection or origin capability changed".into());}
 let target=st(&v,"targetOutputPath")?.to_owned();
 let(fit,eval,source_witnesses)=source_cases(q,cap,&target,&v["targetShape"],c)?;
 let at=v["at"].as_u64().unwrap_or(u64::MAX)as usize;
 let fitting=v["phase"]=="fit-replay";
 let cases=if fitting{&fit}else{&eval};
 if at>cases.len()||v[if fitting{"fitReceipts"}else{"assessmentReceipts"}].as_array().is_none_or(|a|a.len()!=at){return Err("E_INTEGRITY: destination original case continuation position changed".into());}
 if at==cases.len(){
  if fitting{
   let destination=native_skill::rebase_from_fresh_executions(cap,objective,&format!("destination-native-transfer:{}",revision(q)),
      v["fitReceipts"].as_array().ok_or("E_INTEGRITY: fresh destination replay receipts")?.as_slice(),&source_witnesses,&q["originOriginalContentPins"],c)?;
   v["destinationCapsule"]=destination;v["phase"]=json!("independent-assessment");v["at"]=json!(0);v["child"]=Value::Null;
   return Ok(suspended(&v));
  }
  let passed=v["assessmentReceipts"].as_array().unwrap().iter().all(|r|r["actualOriginalOutcomeMatched"]==true);
  return Ok(json!({"state":if passed{"cross-project-native-competence-independently-requalified"}else{"cross-project-native-competence-unqualified"},
   "originalDestinationObjective":objective,"originalDestinationObjectiveContract":v["originalDestinationObjectiveContract"],"originArtifactDigest":cap["digest"],"originLeaseDigest":q["originLeaseDigest"],
   "destinationCapsule":if passed{v["destinationCapsule"].clone()}else{Value::Null},"actualFreshDestinationStageReplays":v["fitReceipts"],
   "actualIndependentOriginalOutcomeComparisons":v["assessmentReceipts"],"selectedDestinationOriginalSources":source_witnesses,
   "sourceDisjointEvaluationPassed":passed,"historicalSourceExampleValuesRetained":false,"originExecutionAuthorityTransferred":false,
   "historicalLabelsUsedForFreshAssessment":false,"originalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"activationAuthorized":false,"complete":true}));
 }
 let current=if fitting{cap.clone()}else{v["destinationCapsule"].clone()};let row=&cases[at];
 if v["child"].is_null(){
  let started=native_skill::start(&json!({"capsule":current,"inputs":row["input"],"requestId":format!("fresh-transfer-{}-{at}",if fitting{"fit"}else{"eval"}),"grant":q["grant"]}),c)?;
  v["child"]=portable_child(started["checkpoint"].clone(),fitting);
 }
 let child=hydrated_child(&v["child"],&current,fitting)?;
 let actual=native_skill::resume(&json!({"checkpoint":child,"grant":q["grant"]}),c)?;
 if actual["state"]=="suspended"{v["child"]=portable_child(actual["checkpoint"].clone(),fitting);return Ok(suspended(&v));}
 if actual["state"]!="completed"{return Ok(json!({"state":"cross-project-native-competence-execution-unqualified","actualDestinationExecution":actual,"externalEffectsAuthorized":false,"activationAuthorized":false,"complete":true}));}
 if fitting{
  v["fitReceipts"].as_array_mut().unwrap().push(json!({"freshOriginalInput":row["input"],"originalInputWitness":row["originalWitness"],"actualExecution":actual}));
 }else{
  let actual_value=actual["results"].pointer(&target).ok_or("E_EVIDENCE: actual destination target output missing")?;
  v["assessmentReceipts"].as_array_mut().unwrap().push(json!({"originalInputWitness":row["originalWitness"],"originalInputSha256":row["inputPin"],
   "actualOriginalOutcomeMatched":actual_value==&row["expected"],"actualOutputDigest":sha(&actual_value.to_string()),"independentExpectedOutcomeDigest":sha(&row["expected"].to_string()),
   "actualNativeStageReceipts":actual["stageReceipts"]}));
 }
 v["at"]=json!(at+1);v["child"]=Value::Null;Ok(suspended(&v))
}
