//! Live service intent is a native conversational operation. A catalog
//! describes capabilities but never grants the worker or partner authority.
use super::*;
#[path="observed_source_field_query.rs"]mod observed_source_field_query;
const PENDING:&str="pendingIntegrationIntent";
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{
 s.discourse[PENDING]["body"]["sourceRoot"].as_str().into_iter()
  .chain(s.discourse["lastIntegrationObservation"]["sourceRoot"].as_str()).chain(s.discourse["lastIntegrationObservation"]["originalSource"].as_str()).chain(s.discourse["lastIntegrationSkillRun"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str))
}
pub(super) fn clear(s:&mut Interaction){if let Some(row)=s.discourse.as_object_mut(){row.remove(PENDING);row.remove("lastIntegrationObservation");row.remove("lastIntegrationSkillRun");row.remove("lastEvidenceObservationKind");row.remove("projectSourceMethodPending");row.remove("projectSourceAcquisition");row.remove("projectSourceAcquisitionObservations");}}
fn catalog_ready(s:&Interaction)->bool{s.integration_catalog["schema"]=="asterion.control.integration-catalog/1"&&s.integration_catalog["externalEffectsAuthorized"]==false}
pub(super) fn choose(s:&mut Interaction)->Result<bool,String>{
 let original=s.text.trim();
 let text=original.trim_end_matches(['.','!']).to_ascii_lowercase();
 let clarification=text.find(" with ").map(|i|(&text[..i],original[i+6..].trim()));
 let command=clarification.map(|c|c.0).unwrap_or(&text);
 let Some(record)=s.discourse.get(PENDING).cloned()else{return Ok(false);};
 let body=&record["body"];let Some(options)=body["options"].as_array()else{return Ok(false);};
 let index=if command=="confirm integration"&&options.len()==1{Some(0)}else{command.strip_prefix("integration ").and_then(|v|v.parse::<usize>().ok()).and_then(|v|v.checked_sub(1))};
 let Some(index)=index else{return Ok(false);};
 let Some(chosen)=options.get(index)else{return Ok(false);};let mut row=chosen.clone();
 if record["digest"]!=digest("control.integration.pending",body)?||!catalog_ready(s)||body["catalogRevision"]!=s.integration_catalog["catalogRevision"]{
  reject(s,"integration-contract-changed",json!("The original live capability is no longer available. Ask me to discover it again."));return Ok(true);
 }
 let Some(descriptor)=s.integration_catalog["descriptors"].as_array().into_iter().flatten().find(|d|d["id"]==row["capability"]&&d["revision"]==row["revision"]&&d["access"]==row["access"]).cloned()else{
  reject(s,"integration-contract-changed",json!("The original live capability is no longer available."));return Ok(true);
 };
 let (sources,_)=s.evidence.goal_workflow_sources()?;
 let c=std::sync::atomic::AtomicBool::new(false);
 if descriptor["typedContract"].is_object(){
  if let Some((_,clarification))=clarification{
   let explicit:Value=match serde_json::from_str(clarification){Ok(v)=>v,Err(_)=>{reject(s,"integration-input-missing",json!("Supply the exact named typed payload JSON."));return Ok(true);}};
   let proposed=super::super::partner_tool_intelligence::prepare_payload(&json!({"sourceObservations":sources}),&descriptor,body["originalObjective"].as_str().unwrap_or(""),Some(&explicit),&c)?;
   row["inputs"]=json!({"payload":proposed["body"]["payload"]});
   row["readyForOwnerReview"]=proposed["body"]["exactPayloadReadyForOwnerReview"].clone();
   row["missingInputs"]=json!(proposed["body"]["missingArguments"].as_array().into_iter().flatten().map(|m|m["inputPath"].as_str().or_else(||m["reason"].as_str()).unwrap_or("typed argument")).collect::<Vec<_>>());
   row["typedPayloadProposal"]=proposed;
  }
  if row["readyForOwnerReview"]!=true{reject(s,"integration-input-missing",row["missingInputs"].clone());return Ok(true);}
  if super::super::partner_tool_intelligence::revalidate_payload(&json!({"sourceObservations":sources}),&row["typedPayloadProposal"],&c).is_err(){
   reject(s,"integration-original-argument-source-changed",json!("Select the exact original data source again or supply the named typed payload explicitly. Nothing was sent."));return Ok(true);
  }
 }else if clarification.is_some(){reject(s,"integration-input-missing",json!("That legacy capability requires a new exact original request."));return Ok(true);}
 if row["readyForOwnerReview"]!=true{reject(s,"integration-input-missing",row["missingInputs"].clone());return Ok(true);}
 let plan=if row["access"]=="reviewed-action"{json!({"kind":"signed-action","partner":row["partner"],"action":row["action"],"payload":row["inputs"]["payload"],"expected_authority_revision":row["authorityRevision"]})}else{json!({"kind":"integration-read","capability":row["capability"],"revision":row["revision"],"access":row["access"],"inputs":row["inputs"],
  "request_id":format!("integration-{}",&digest("control.integration.request",&json!({"source":s.source,"proposal":record["digest"],"index":index}))?[..32]),
  "originalSource":body["sourceRoot"],"catalogRevision":s.integration_catalog["workerCatalogRevision"].as_str().unwrap_or(body["catalogRevision"].as_str().unwrap_or("")),"originalObjective":body["originalObjective"]})};
 let mut operands=vec![body["sourceRoot"].clone()];
 operands.extend(row["typedPayloadProposal"]["body"]["sourceBindings"].as_array().into_iter().flatten().filter_map(|b|b["source"].get("sourceId")).cloned());
 s.meaning=json!({"act":"invoke","arguments":plan,"composition":"source-pinned-integration-intent/1","utteranceSource":s.source,"operandSources":operands,"hostAuthorityGranted":false});
 s.plan=plan;s.phase="awaiting-action".into();s.pending=None;s.blocker=Value::Null;
 s.answers=json!({"status":"integration-intent-confirmed","typedPayloadEvidence":row["typedPayloadProposal"],
    "originalObjectiveContract":body["sourceObligationContract"],"externalEffectsAuthorized":false});
 if let Some(r)=s.discourse.as_object_mut(){r.remove(PENDING);}
 experience(s,"integration.intent",1,Some(true),Value::Null);Ok(true)
}
pub(super) fn offer(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !catalog_ready(s)||!s.objective_analysis_authorized||!s.meaning.is_null(){return Ok(false);}
 let (sources,_)=s.evidence.goal_workflow_sources()?;
 let result=super::super::integration::execute(&json!({"objective":s.text,"language":s.language,"catalog":s.integration_catalog,"sourceObservations":sources,"grant":grant}),cancel);
 let result=match result{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
 if result["state"]!="hypotheses"{return Ok(false);}
 let options=result["options"].as_array().into_iter().flatten().filter(|v|v["score"].as_f64().unwrap_or(0.)>0.0&&v["catalogSpecificity"]["distinctOriginalCatalogTerms"].as_array().is_some_and(|r|!r.is_empty())).cloned().collect::<Vec<_>>();
 if options.is_empty(){return Ok(false);}
 let body=json!({"sourceRoot":s.source,"originalObjective":s.text,"catalogRevision":result["catalogRevision"],"options":options,
  "sourceObligationContract":result["sourceObligationContract"]});
 let pin=digest("control.integration.pending",&body)?;
 if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[PENDING]=json!({"body":body,"digest":pin});
 let mut answer=String::from("These existing tools may help with that objective:");
 for (i,row) in options.iter().enumerate(){answer.push_str(&format!("\n{}. {}",i+1,row["title"].as_str().unwrap_or("Available capability")));
  if row["readyForOwnerReview"]!=true{answer.push_str(&format!(" (requires {})",row["missingInputs"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")));}}
 answer.push_str("\nSelect an integration by saying “integration 1”, or confirm the single offered integration. No service has been invoked.");
 s.answers=json!({"status":"integration-intent-proposal","options":options,"sourceObjectivePreserved":true,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":answer}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;
 experience(s,"integration.discovery",1,None,Value::Null);Ok(true)
}

/// Provide the same existing exact read selection path for a missing
/// evidence role discovered during a larger ordinary objective. The
/// underlying objective is retained verbatim; declared outputs only
/// nominate a mechanism, never supply a missing observation.
pub(super) fn offer_acquisition(s:&mut Interaction,objective:&str,root:&str,eligible:&BTreeSet<(String,String)>,grant:&Value,cancel:&AtomicBool)->Result<Option<(String,Value)>,String>{
 if !catalog_ready(s)||eligible.is_empty(){return Ok(None);}
 let (sources,_)=s.evidence.goal_workflow_sources()?;
 let result=match super::super::integration::execute(&json!({"objective":objective,"catalog":s.integration_catalog,"sourceObservations":sources,"grant":grant}),cancel){
  Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let options=result["options"].as_array().into_iter().flatten().filter(|v|{
  matches!(v["access"].as_str(),Some("public-source-read"|"local-read"))&&v["readyForOwnerReview"]==true&&
  eligible.contains(&(v["capability"].as_str().unwrap_or("").to_owned(),v["revision"].as_str().unwrap_or("").to_owned()))
 }).cloned().collect::<Vec<_>>();
 if options.is_empty(){return Ok(None);}
 let body=json!({"sourceRoot":root,"originalObjective":objective,"catalogRevision":result["catalogRevision"],"options":options,
  "sourceObligationContract":result["sourceObligationContract"]});
 let pin=digest("control.integration.pending",&body)?;
 if !s.discourse.is_object(){s.discourse=json!({});}
 s.discourse[PENDING]=json!({"body":body,"digest":pin});
 let mut answer=String::from("These existing read mechanisms may provide the missing originals:");
 for(i,opt)in options.iter().enumerate(){answer.push_str(&format!("\n{}. {}",i+1,opt["title"].as_str().unwrap_or("Available read")));}
 answer.push_str("\nChoose an integration explicitly. After it returns, say “continue” to assess the original objective against actual new evidence.");
 Ok(Some((answer,json!(options.iter().map(|r|json!({"capability":r["capability"],"revision":r["revision"]})).collect::<Vec<_>>()))))
}
fn path_label(path:&str)->String{path.rsplit('/').next().unwrap_or("").replace("~1","/").replace("~0","~").replace(['_','-']," ").to_lowercase()}
pub(super) fn recall(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let previous_blocker=s.blocker.clone();if observed_source_field_query::answer(s,grant,c)?{return Ok(true);}
 if s.blocker!=previous_blocker&&matches!(s.blocker["kind"].as_str(),Some("memory"|"resource"|"renewable-work-grant"))||s.blocker["actualSourceFieldRoleInventoryIncomplete"]==true{return Ok(true);}
 let Some(observation)=s.discourse.get("lastIntegrationObservation").cloned().filter(Value::is_object)else{return Ok(false);};
 let receipt=&observation["receipt"];
 let text=s.text.trim().to_lowercase();let Some(raw)=receipt["payloadJson"].as_str()else{return Ok(false);};
 if receipt["observedOnly"]!=true||receipt["payloadSha256"]!=asterion_store::persistence::hash(raw.as_bytes()){return Ok(false);}
 let Some(source)=observation["sourceRoot"].as_str()else{return Ok(false);};
 let Some(id)=receipt["requestId"].as_str()else{return Ok(false);};
 let facts=s.knowledge.bases.iter().filter(|f|f.sources.iter().any(|v|v==source)&&f.atom.arguments.first().and_then(Value::as_str)==Some(id)&&f.valid.contains(s.time)).collect::<Vec<_>>();
 if facts.is_empty(){return Ok(false);}
 let payload:Value=serde_json::from_str(raw).map_err(|e|e.to_string())?;
 let mut rows=vec![];
 if (text.starts_with("how many ")||text.starts_with("what is the number of "))&&text.ends_with('?'){
  let capability=receipt["capability"].as_str().unwrap_or("");
  let category=capability.split('.').next().unwrap_or("");
  if text.contains(category.trim_end_matches('s'))||text.contains("records")||text.contains("items")||text.contains("sources"){
   let candidates=facts.iter().copied().filter(|f|f.atom.predicate=="tool_observed_collection_count"&&matches!(f.atom.arguments.get(1).and_then(Value::as_str),Some("/items"|"/candidates"|"/sources"))).collect::<Vec<_>>();
   if let [fact]=candidates.as_slice(){rows.push(*fact);}
  }
 }else if text.ends_with('?'){
  for f in &facts{
   if f.atom.predicate!="tool_observed_field"{continue;}
   let Some(path)=f.atom.arguments.get(1).and_then(Value::as_str)else{continue;};let label=path_label(path);
   if label.is_empty()||!text.split(|c:char|!c.is_alphanumeric()).any(|word|word==label){continue;}
   if let Some((parent,_))=path.rsplit_once('/'){
    if let Some(record)=payload.pointer(parent).filter(|v|v.is_object()){
     if let Some(entity)=record["id"].as_str(){if text.contains(&entity.to_lowercase()){rows.push(*f);continue;}}
     if let Some(entity)=record["repo"].as_str(){if text.contains(&entity.to_lowercase()){rows.push(*f);continue;}}
    }
   }
  }
 }
 let [fact]=rows.as_slice()else{return Ok(false);};
 let value=fact.atom.arguments.get(2).cloned().unwrap_or(Value::Null);let rendered=value.as_str().map(str::to_owned).unwrap_or_else(||value.to_string());
 s.meaning=json!({"act":"query","composition":"integration-observation-reference","atoms":[fact.atom],"operandSources":[source],"utteranceSource":s.source});
 s.answers=json!({"status":"integration-observation-supported","sourceRoot":source,"requestId":id,"observedField":fact.atom.arguments[1],"observedValue":value,"originalReceiptSha256":receipt["payloadSha256"],"worldTruthEstablished":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":format!("The observed {} result reported: {}.",receipt["capability"].as_str().unwrap_or("tool"),rendered.trim_end_matches('.'))}));
 s.phase="done".into();s.pending=None;s.blocker=Value::Null;experience(s,"integration.observed-field-recall",1,Some(true),Value::Null);Ok(true)
}

pub(super) fn create_skill(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !catalog_ready(s)||!s.objective_analysis_authorized||!s.meaning.is_null(){return Ok(false);}
 let lower=s.text.trim_start().to_ascii_lowercase();
 if !["create a skill","build a skill","design a skill","invent a skill","create a reusable skill","build a reusable skill"].iter().any(|prefix|lower.starts_with(prefix)){return Ok(false);}
 let observations=if s.discourse["lastEvidenceObservationKind"]=="skill"{s.discourse["lastIntegrationSkillRun"]["run"]["observations"].as_array().cloned().unwrap_or_default()}else{s.discourse["lastIntegrationObservation"].get("receipt").cloned().map(|r|vec![r]).unwrap_or_default()};
 let candidate=super::super::integration::create_skill(&json!({"objective":s.text,"catalog":s.integration_catalog,"observations":observations,"grant":grant}),cancel)?;
 if candidate["state"]!="typed-workflow-source-proposed"{
  s.answers=json!({"status":"integration-skill-creator-unresolved","candidate":candidate,"externalEffectsAuthorized":false});s.responses.push(json!({"text":"I did not establish the complete reusable skill workflow from those source capabilities. The original objective and alternatives are retained."}));s.phase="done".into();s.blocker=Value::Null;return Ok(true);
 }
 let digest=candidate["workflowDigest"].as_str().ok_or("E_EVIDENCE: created workflow identity")?;
 let id=format!("control:skill-{}",&digest[..16]);
 let description=s.text.chars().take(180).collect::<String>();
 let plan=json!({"kind":"integration-skill-draft","skill_id":id,"description":description,"workflow":candidate["workflow"],"workflowDigest":digest,"originalSource":s.source});
 s.meaning=json!({"act":"invoke","arguments":plan,"composition":"source-typed-skill-creator/1","utteranceSource":s.source,"hostAuthorityGranted":false});
 s.answers=json!({"status":"native-integration-skill-source-created","candidate":candidate,"externalEffectsAuthorized":false});s.plan=plan;s.phase="awaiting-action".into();s.blocker=Value::Null;
 experience(s,"integration.skill-creator",1,Some(true),Value::Null);Ok(true)
}

pub(super) fn run_skill(s:&mut Interaction)->Result<bool,String>{
 let text=s.text.trim();let lower=text.to_ascii_lowercase();
 let Some(rest)=lower.strip_prefix("run integration skill ").or_else(||lower.strip_prefix("execute integration skill "))else{return Ok(false);};
 let (name,inputs)=if let Some(at)=rest.find(" with "){let original=&text[text.len()-rest.len()+at+6..];let input:Value=serde_json::from_str(original.trim_end_matches('.').trim()).map_err(|_|"E_TYPE: typed skill invocation JSON object")?;(&rest[..at],input)}else{(rest.trim_end_matches('.'),json!({}))};
 if !inputs.is_object()||name.len()<4||name.len()>72||!name.chars().all(|c|c.is_ascii_lowercase()||c.is_ascii_digit()||matches!(c,'_'|':'|'-')){return Ok(false);}
 let plan=json!({"kind":"integration-skill-run","skill_id":name,"inputs":inputs,"originalSource":s.source,"request_id":format!("integration-skill-{}",&digest("control.skill.run",&json!({"source":s.source,"inputs":inputs,"skill":name}))?[..32])});
 s.meaning=json!({"act":"invoke","arguments":plan,"composition":"source-typed-skill-invocation/1","utteranceSource":s.source,"hostAuthorityGranted":false});
 s.plan=plan;s.phase="awaiting-action".into();s.blocker=Value::Null;s.answers=json!({"status":"integration-skill-run-requested","externalEffectsAuthorized":false});
 Ok(true)
}

pub(super) fn report(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if super::source_document_authoring::attempt(s,grant,cancel)?{return Ok(true);}
 let lower=s.text.trim_start().to_ascii_lowercase();
 if !["create a report","write a report","generate a report","make a report","create a document","generate a document","visualize the evidence","create a spreadsheet","make a spreadsheet","create a workbook","create a presentation","create a slide deck","generate a presentation"].iter().any(|prefix|lower.starts_with(prefix)){return Ok(false);}
 let receipts=if s.discourse["lastEvidenceObservationKind"]=="skill"{s.discourse["lastIntegrationSkillRun"]["run"]["observations"].as_array().cloned().unwrap_or_default()}
  else{s.discourse["lastIntegrationObservation"].get("receipt").cloned().map(|r|vec![r]).unwrap_or_default()};
 if receipts.is_empty(){return Ok(false);}
 let original=json!({"objective":s.text,"observations":receipts,"sourceRoot":s.source});let identity=digest("control.integration.direct-document-objective",&original)?;
 if s.phase=="integration-document-report"&&s.answers["documentObjectiveDigest"]!=identity{return Err("E_INTEGRITY: retained report objective or actual source receipt changed".into());}
 let retained=s.pending.as_ref().filter(|v|v["body"]["schema"]=="asterion.control.source-evidence-document-plan/1");
 let mut report=super::super::integration_report::create_with_retained(&json!({"objective":s.text,"sourceRoot":s.source,"observations":receipts,"hybridRetainedCursor":true,"grant":{"memoryBytes":grant["memoryBytes"],"work":grant["primitiveWork"].as_u64().or_else(||grant["work"].as_u64()).unwrap_or(20000)}}),retained,cancel)?;
 if report["state"]=="suspended"{s.answers=json!({"status":"original-native-document-resource-suspended","documentObjectiveDigest":identity,"externalEffectsAuthorized":false,"publicationAuthorized":false});s.blocker=report["blocker"].clone();s.pending=report.get("nativeReportPlan").filter(|v|v.is_object()).cloned();s.phase="integration-document-report".into();return Ok(true);}
 if report["state"]!="native-document-created"||report["actualConventionalDocumentEncoded"]!=true{return Err("E_EVIDENCE: actual native document encoding did not complete".into());}
 report["sourceRoot"]=json!(s.source);
 s.meaning=json!({"act":"construct-original-native-document","composition":"source-evidence-document/1","utteranceSource":s.source,"operandSources":roots(s).collect::<Vec<_>>(),"externalEffectsAuthorized":false});
 let office=report["actualEditableOfficeArtifactsEncoded"]==true;
 s.answers=json!({"status":"original-native-document-created","candidate":report,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 s.responses.push(json!({"text":if office{"I created an editable spreadsheet, presentation, Word document, Markdown report and visual evidence map from the actual retained source observations. Exact source provenance is preserved; no publication was authorized."}else{"I created an editable Word document, Markdown report and visual evidence map from the actual retained source observations. The document preserves provenance, missing evidence and source attribution. No publication was authorized."}}));
 s.phase="done".into();s.blocker=Value::Null;s.pending=None;
 experience(s,"integration.source-evidence-document",1,Some(true),Value::Null);Ok(true)
}
