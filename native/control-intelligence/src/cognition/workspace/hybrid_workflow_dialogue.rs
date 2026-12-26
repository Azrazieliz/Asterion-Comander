//! Hybrid workflow construction and explicit invocation in Control's ordinary
//! shared native conversation. Durable graph and completed cursor remain
//! distinct from the host authority required for each live read.
use super::*;
use crate::cognition::{hybrid_workflow,native_skill};
const CATALOG:&str="hybridWorkflowCatalog";
const CURSORS:&str="hybridWorkflowContinuations";
const PENDING:&str="hybridWorkflowPendingObjective";
const DRAFTS:&str="hybridReviewedDrafts";
fn key(s:&str)->bool{!s.is_empty()&&s.len()<=72&&s.chars().all(|c|c.is_ascii_lowercase()||c.is_ascii_digit()||matches!(c,'-'|'_'|':'))}
fn index(s:&Interaction,name:&str)->Result<Option<Value>,String>{let Some(v)=s.discourse[CATALOG].get(name).cloned()else{return Ok(None)};if v["digest"]!=digest("control.conversation.hybrid-workflow",&v["body"])?{return Err("E_INTEGRITY: retained workflow definition changed".into())}Ok(Some(v))}
fn remember_pending(s:&mut Interaction,name:&str,result:&Value,root:&str,clarifications:Value)->Result<(),String>{
 if !s.discourse.is_object(){s.discourse=json!({});}if !s.discourse[PENDING].is_object(){s.discourse[PENDING]=json!({});}
 let body=json!({"partial":result,"sourceRoot":root,"clarificationRoots":clarifications});s.discourse[PENDING][name]=json!({"digest":digest("control.conversation.hybrid-pending",&body)?,"body":body});Ok(())
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !s.meaning.is_null()||!s.objective_analysis_authorized{return Ok(false);}
 let original=s.text.trim();let lower=original.to_ascii_lowercase();
 if let Some(rest)=lower.strip_prefix("review hybrid draft "){
  let Some((name,approval))=rest.split_once(' ')else{return Ok(false);};if !key(name)||approval.len()!=64||!approval.bytes().all(|b|b.is_ascii_hexdigit()){return Ok(false);}
  let Some(retained)=s.discourse[DRAFTS].get(name).cloned()else{return Ok(false);};let draft=&retained["draft"];let Some(graph)=index(s,name)?else{return Ok(false);};let body=&draft["body"];
  if draft["digest"]!=approval||draft["digest"]!=digest("control.hybrid-proposal.draft",body)?||retained["workflowDigest"]!=graph["body"]["definition"]["digest"]||draft["state"]!="owner-review-required"||body["providerInvoked"]!=false||body["worldEffectsExecuted"]!=false||body["ownerPayloadApprovalRequired"]!=true||body["separateSingleUseActionReviewRequired"]!=true||body["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: exact retained owner-approved review draft required".into());}
  let action=&body["signedAction"];let partner=action["partner"].as_str().ok_or("E_TYPE: exact signed partner")?;let action_name=action["action"].as_str().ok_or("E_TYPE: exact signed action")?;
  let current=s.integration_catalog["descriptors"].as_array().into_iter().flatten().find(|r|r["id"]==format!("partner:{partner}:{action_name}")&&r["access"]=="reviewed-action"&&r["revision"]==body["sourceCapabilityRevision"]&&r["authorityRevision"]==action["expected_authority_revision"]);
  if current.is_none(){reject(s,"integration-contract-changed",json!("The exact action signer or advertised contract changed. Create a new evidence draft; no action was submitted."));return Ok(true);}
  let plan=json!({"kind":"signed-action","partner":partner,"action":action_name,"payload":action["payload"],"expected_authority_revision":action["expected_authority_revision"],"reviewDraftDigest":approval});
  s.meaning=json!({"act":"invoke","arguments":plan,"composition":"owner-approved-exact-hybrid-draft/1","utteranceSource":s.source,"operandSources":[retained["sourceRoot"]],"hostAuthorityGranted":false});s.plan=plan;s.phase="awaiting-action".into();s.blocker=Value::Null;s.answers=json!({"status":"hybrid-draft-owner-payload-approved-for-review","reviewDraftDigest":approval,"providerInvoked":false,"externalEffectsAuthorized":false});return Ok(true);
 }

 if let Some(rest)=lower.strip_prefix("complete hybrid workflow ").or_else(||lower.strip_prefix("continue hybrid workflow ")){
  let Some((name,_))=rest.split_once(" with ")else{return Ok(false);};if !key(name){return Ok(false);}
  let Some(saved)=s.discourse[PENDING].get(name).cloned()else{return Ok(false);};if saved["digest"]!=digest("control.conversation.hybrid-pending",&saved["body"])?{return Err("E_INTEGRITY: partial workflow objective changed".into());}
  let source=saved["body"]["sourceRoot"].as_str().ok_or("E_SCOPE: original partial objective source")?.to_owned();
  let clarification=&original[lower.len()-rest.len()+rest.find(" with ").unwrap()+6..];
  let result=hybrid_workflow::complete_objective(&json!({"partial":saved["body"]["partial"],"catalog":s.integration_catalog,"clarification":clarification,"grant":grant}),cancel)?;
  let mut roots=saved["body"]["clarificationRoots"].as_array().cloned().unwrap_or_default();roots.push(json!(s.source));
  s.meaning=json!({"act":"construct-hybrid-native-workflow","composition":"owner-source-hybrid-workflow/1","utteranceSource":s.source,"hostAuthorityGranted":false});
  if result["state"]!="hybrid-workflow-constructed"{
   let missing=result["missingInputs"].as_array().into_iter().flatten().map(|v|format!("{} {}",v["node"].as_str().unwrap_or(""),v["inputPath"].as_str().unwrap_or(""))).collect::<Vec<_>>();
   remember_pending(s,name,&result,&source,json!(roots))?;
   s.answers=json!({"status":"hybrid-workflow-unresolved","candidate":result,"name":name,"externalEffectsAuthorized":false});s.responses.push(json!({"text":format!("I applied the supplied values to the original task plan. Still missing: {}. No connector was invoked.",missing.join(", "))}));s.phase="done".into();s.blocker=Value::Null;return Ok(true)
  }
  let body=json!({"definition":result["definition"],"sourceRoot":source,"clarificationRoots":roots});let record=json!({"digest":digest("control.conversation.hybrid-workflow",&body)?,"body":body});
  if let Some(existing)=index(s,name)?{if existing["body"]["definition"]!=record["body"]["definition"]{return Err("E_REVISION: a distinct hybrid workflow already has this name".into());}}
  if !s.discourse[CATALOG].is_object(){s.discourse[CATALOG]=json!({});}s.discourse[CATALOG][name]=record;if let Some(m)=s.discourse[PENDING].as_object_mut(){m.remove(name);}
  s.answers=json!({"status":"hybrid-workflow-constructed","candidate":result,"name":name,"externalEffectsAuthorized":false});s.responses.push(json!({"text":format!("I completed the original workflow plan {name} with the supplied missing data, preserving its previously selected operations and result bindings. Run hybrid workflow {name} to request execution.")}));s.phase="done".into();s.blocker=Value::Null;return Ok(true)
 }
 if let Some(rest)=lower.strip_prefix("build hybrid workflow ").or_else(||lower.strip_prefix("create hybrid workflow ")){
  if let Some((name,_))=rest.split_once(" to "){
   // A natural objective can itself contain “with”; only a name before
   // the first delimiter is recognized. No user-supplied graph is needed.
   if key(name){
    let objective=&original[lower.len()-rest.len()+rest.find(" to ").unwrap()+4..];
    let (observations,source_scopes)=s.evidence.goal_workflow_sources()?;
    let result=hybrid_workflow::formulate(&json!({"objective":objective,"catalog":s.integration_catalog,"skills":s.discourse["nativeComputationSkillCatalog"],
        "sourceObservations":observations,"sourceScopes":source_scopes,"grant":grant}),cancel)?;
    s.meaning=json!({"act":"construct-hybrid-native-workflow","composition":"owner-source-hybrid-workflow/1","utteranceSource":s.source,"hostAuthorityGranted":false});
    if result["state"]!="hybrid-workflow-constructed"{
     if result["draft"]["body"]["schema"]=="asterion.control.goal-backward-workflow-draft/1"{
      let d=&result["draft"]["body"];
      let missing=d["missingEvidence"].as_array().into_iter().flatten().filter_map(|m|m["acquisitionObjective"].as_str()).collect::<Vec<_>>();
      let status=result["state"].as_str().unwrap_or("");
      s.answers=json!({"status":"source-derived-goal-workflow-review","candidate":result,"name":name,"externalEffectsAuthorized":false});
      s.responses.push(json!({"text":if status=="review-source-derived-workflow"{format!("I derived a workflow with {} actual native skill operations and {} typed dependencies from the original objective and selected source observations. Review the exact source-bound plan before compilation; no skill or connector has run.",d["nodes"].as_array().map(Vec::len).unwrap_or(0),d["links"].as_array().map(Vec::len).unwrap_or(0))}else if !missing.is_empty(){format!("I found the reusable skill dependency graph, but original evidence is still missing: {}. I can replan after those exact readings are available; I have not invented the values.",missing.join(" "))}else{"The original objective or source binding remains ambiguous; the native draft retains the alternatives and no execution is authorized.".into()}}));
      s.phase="done".into();s.blocker=Value::Null;s.pending=None;return Ok(true);
     }
     let missing=result["missingInputs"].as_array().into_iter().flatten().map(|v|format!("{} {}",v["node"].as_str().unwrap_or(""),v["inputPath"].as_str().unwrap_or(""))).collect::<Vec<_>>();let unresolved=result["unresolvedClauses"].as_array().into_iter().flatten().filter_map(|v|v["reason"].as_str()).collect::<Vec<_>>();
     if result["state"]=="workflow-objective-inputs-unresolved"&&unresolved.is_empty(){let root=s.source.clone();remember_pending(s,name,&result,&root,json!([]))?;}
     s.answers=json!({"status":"hybrid-workflow-unresolved","candidate":result,"name":name,"externalEffectsAuthorized":false});
     s.responses.push(json!({"text":format!("I could not complete the task graph from the original objective without inventing values. Missing input ports: {}. Unresolved clauses: {}. Supply missing data with ‘Complete hybrid workflow {name} with …’. No connector was invoked.",missing.join(", "),unresolved.join("; "))}));s.phase="done".into();s.blocker=Value::Null;return Ok(true)
    }
    let body=json!({"definition":result["definition"],"sourceRoot":s.source});let record=json!({"digest":digest("control.conversation.hybrid-workflow",&body)?,"body":body});
    if let Some(existing)=index(s,name)?{if existing["body"]["definition"]!=record["body"]["definition"]{return Err("E_REVISION: a distinct hybrid workflow already has this name".into());}}
    if !s.discourse.is_object(){s.discourse=json!({});}if !s.discourse[CATALOG].is_object(){s.discourse[CATALOG]=json!({});}s.discourse[CATALOG][name]=record;
    s.answers=json!({"status":"hybrid-workflow-constructed","candidate":result,"name":name,"externalEffectsAuthorized":false});
    s.responses.push(json!({"text":format!("I derived and retained hybrid workflow {name} from the original objective and current executable source contracts: {} operations and {} result bindings. No connector has executed. Run hybrid workflow {name} to request the current authorized host execution.",result["nativeObjectivePlan"]["graphNodeCount"],result["nativeObjectivePlan"]["graphLinkCount"])}));s.phase="done".into();s.blocker=Value::Null;return Ok(true)
   }
  }
  let Some((name,_))=rest.split_once(" with ")else{return Ok(false);};if !key(name){return Ok(false);}
  let raw=&original[lower.len()-rest.len()+rest.find(" with ").unwrap()+6..];let q:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: hybrid workflow objective and graph JSON")?;
  let mut ns=q["nodes"].as_array().cloned().ok_or("E_TYPE: hybrid workflow node list")?;
  for node in &mut ns{if matches!(node["kind"].as_str(),Some("native"|"foreach")){let skill=node["skill"].as_str().ok_or("E_INPUT: name a retained native skill")?;let cap=s.discourse["nativeComputationSkillCatalog"].get(skill).cloned().ok_or("E_EVIDENCE: retained native skill not found")?;native_skill::validate_capsule(&cap)?;node["capsule"]=cap;}}
  let result=hybrid_workflow::compile(&json!({"objective":q["objective"],"catalog":s.integration_catalog,"nodes":ns,"links":q["links"],"grant":grant}),cancel)?;
  s.meaning=json!({"act":"construct-hybrid-native-workflow","composition":"owner-source-hybrid-workflow/1","utteranceSource":s.source,"hostAuthorityGranted":false});
  if result["state"]!="hybrid-workflow-constructed"{s.answers=json!({"status":"hybrid-workflow-unresolved","candidate":result,"externalEffectsAuthorized":false});s.responses.push(json!({"text":"I could not uniquely establish one of the proposed read capabilities from the current catalog. No connector was invoked."}));s.phase="done".into();s.blocker=Value::Null;return Ok(true);}
  let body=json!({"definition":result["definition"],"sourceRoot":s.source});let record=json!({"digest":digest("control.conversation.hybrid-workflow",&body)?,"body":body});
  if let Some(existing)=index(s,name)?{if existing["body"]["definition"]!=record["body"]["definition"]{return Err("E_REVISION: a distinct hybrid workflow already has this name".into());}}
  if !s.discourse.is_object(){s.discourse=json!({});}if !s.discourse[CATALOG].is_object(){s.discourse[CATALOG]=json!({});}s.discourse[CATALOG][name]=record;
  s.answers=json!({"status":"hybrid-workflow-constructed","candidate":result,"name":name,"externalEffectsAuthorized":false});
  s.responses.push(json!({"text":format!("I built and retained hybrid workflow {name}, with {} ordered read or native computation nodes and {} result bindings. Nothing was invoked. ‘Run hybrid workflow {name}’ requests execution through the current authorized host.",ns.len(),q["links"].as_array().map(Vec::len).unwrap_or(0))}));s.phase="done".into();s.blocker=Value::Null;return Ok(true);
 }
 let (name,resume,background,collection_choice)=if let Some(v)=lower.strip_prefix("run hybrid workflow "){if let Some(name)=v.strip_suffix(" in work"){(name.trim(),false,true,None)}else{(v.trim(),false,false,None)}}else if let Some(v)=lower.strip_prefix("resume hybrid workflow "){if let Some((name,_))=v.split_once(" using collection "){let start="resume hybrid workflow ".len()+name.len()+" using collection ".len();let raw=original[start..].trim();let(path,fields)=if let Some(at)=raw.to_ascii_lowercase().find(" with fields "){(&raw[..at],serde_json::from_str::<Value>(raw[at+" with fields ".len()..].trim()).map_err(|_|"E_TYPE: explicit owner collection field mappings")?)}else{(raw,json!({}))};(name.trim(),true,false,Some((path.trim(),fields)))}else{(v.trim(),true,false,None)}}else{return Ok(false);};
 if !key(name){return Ok(false);}let Some(record)=index(s,name)?else{return Ok(false);};let def=&record["body"]["definition"];
 let mut plan=json!({"kind":if background{"hybrid-workflow-background"}else{"hybrid-workflow-run"},"name":name,"definition":def,"originalSource":s.source});
 if resume{let saved=s.discourse[CURSORS].get(name).cloned().ok_or("E_CONTINUATION: no retained hybrid workflow cursor")?;
  if saved["workflowDigest"]!=def["digest"]||saved["checkpoint"]["body"]["definition"]!=*def||saved["requestId"]!=saved["checkpoint"]["body"]["run"]{return Err("E_INTEGRITY: hybrid continuation identity changed".into());}
  plan["request_id"]=saved["requestId"].clone();if let Some((path,fields))=collection_choice{plan["collectionClarification"]=hybrid_workflow::prepare_collection_clarification(&saved["checkpoint"],&s.source,path,fields)?;}plan["retainedContinuation"]=saved;
 }else{plan["request_id"]=json!(format!("hybrid-{}",&digest("control.conversation.hybrid-run",&json!({"source":s.source,"workflow":def["digest"]}))?[..32]));}
 s.meaning=json!({"act":"invoke","arguments":plan,"composition":"owner-source-hybrid-workflow/1","utteranceSource":s.source,"hostAuthorityGranted":false});
 s.answers=json!({"status":"hybrid-workflow-run-requested","externalEffectsAuthorized":false});s.plan=plan;s.phase="awaiting-action".into();s.blocker=Value::Null;Ok(true)
}
fn definition_roots(v:&Value)->impl Iterator<Item=&str>{v["body"]["sourceRoot"].as_str().into_iter().chain(v["body"]["clarificationRoots"].as_array().into_iter().flatten().filter_map(Value::as_str)).chain(v["body"]["definition"]["body"]["nodes"].as_array().into_iter().flatten().filter(|n|matches!(n["kind"].as_str(),Some("native"|"foreach"))).flat_map(|n|n["capsule"]["body"]["creationSource"].as_str().into_iter().chain(n["capsule"]["body"]["stages"].as_array().into_iter().flatten().filter_map(|s|s["sourceRoot"].as_str())).chain(n["capsule"]["body"]["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str))))}
fn pending_roots(v:&Value)->impl Iterator<Item=&str>{v["body"]["sourceRoot"].as_str().into_iter().chain(v["body"]["clarificationRoots"].as_array().into_iter().flatten().filter_map(Value::as_str)).chain(v["body"]["partial"]["partialGraph"]["nodes"].as_array().into_iter().flatten().filter(|n|matches!(n["kind"].as_str(),Some("native"|"foreach"))).flat_map(|n|n["capsule"]["body"]["creationSource"].as_str().into_iter().chain(n["capsule"]["body"]["stages"].as_array().into_iter().flatten().filter_map(|s|s["sourceRoot"].as_str())).chain(n["capsule"]["body"]["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str))))}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{s.discourse[CATALOG].as_object().into_iter().flat_map(|m|m.values().flat_map(definition_roots)).chain(s.discourse[CURSORS].as_object().into_iter().flat_map(|m|m.values().flat_map(|v|v["sourceRoot"].as_str().into_iter().chain(v["checkpoint"]["body"]["foreachClarification"]["ownerSource"].as_str())))).chain(s.discourse[PENDING].as_object().into_iter().flat_map(|m|m.values().flat_map(pending_roots))).chain(s.discourse[DRAFTS].as_object().into_iter().flat_map(|m|m.values().filter_map(|v|v["sourceRoot"].as_str())))}
pub(super) fn retract(s:&mut Interaction,removed:&BTreeSet<String>){
 if let Some(m)=s.discourse[CATALOG].as_object_mut(){m.retain(|_,v|!definition_roots(v).any(|p|removed.contains(p)));}
 let names=s.discourse[CATALOG].as_object().map(|m|m.keys().cloned().collect::<BTreeSet<_>>()).unwrap_or_default();
 if let Some(m)=s.discourse[CURSORS].as_object_mut(){m.retain(|name,v|names.contains(name)&&!v["sourceRoot"].as_str().is_some_and(|p|removed.contains(p))&&!v["checkpoint"]["body"]["foreachClarification"]["ownerSource"].as_str().is_some_and(|p|removed.contains(p)));}
 if let Some(m)=s.discourse[PENDING].as_object_mut(){m.retain(|_,v|!pending_roots(v).any(|p|removed.contains(p)));}
 if let Some(m)=s.discourse[DRAFTS].as_object_mut(){m.retain(|name,v|names.contains(name)&&!v["sourceRoot"].as_str().is_some_and(|p|removed.contains(p)));}
}
