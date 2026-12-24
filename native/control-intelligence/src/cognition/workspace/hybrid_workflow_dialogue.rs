//! Hybrid workflow construction and explicit invocation in Control's ordinary
//! shared native conversation. Durable graph and completed cursor remain
//! distinct from the host authority required for each live read.
use super::*;
use crate::cognition::{hybrid_workflow,native_skill};
const CATALOG:&str="hybridWorkflowCatalog";
const CURSORS:&str="hybridWorkflowContinuations";
fn key(s:&str)->bool{!s.is_empty()&&s.len()<=72&&s.chars().all(|c|c.is_ascii_lowercase()||c.is_ascii_digit()||matches!(c,'-'|'_'|':'))}
fn index(s:&Interaction,name:&str)->Result<Option<Value>,String>{let Some(v)=s.discourse[CATALOG].get(name).cloned()else{return Ok(None)};if v["digest"]!=digest("control.conversation.hybrid-workflow",&v["body"])?{return Err("E_INTEGRITY: retained workflow definition changed".into())}Ok(Some(v))}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !s.meaning.is_null()||!s.objective_analysis_authorized{return Ok(false);}
 let original=s.text.trim();let lower=original.to_ascii_lowercase();
 if let Some(rest)=lower.strip_prefix("build hybrid workflow ").or_else(||lower.strip_prefix("create hybrid workflow ")){
  if let Some((name,_))=rest.split_once(" to "){
   // A natural objective can itself contain “with”; only a name before
   // the first delimiter is recognized. No user-supplied graph is needed.
   if key(name){
    let objective=&original[lower.len()-rest.len()+rest.find(" to ").unwrap()+4..];
    let result=hybrid_workflow::formulate(&json!({"objective":objective,"catalog":s.integration_catalog,"skills":s.discourse["nativeComputationSkillCatalog"],"grant":grant}),cancel)?;
    s.meaning=json!({"act":"construct-hybrid-native-workflow","composition":"owner-source-hybrid-workflow/1","utteranceSource":s.source,"hostAuthorityGranted":false});
    if result["state"]!="hybrid-workflow-constructed"{
     let missing=result["missingInputs"].as_array().into_iter().flatten().map(|v|format!("{} {}",v["node"].as_str().unwrap_or(""),v["inputPath"].as_str().unwrap_or(""))).collect::<Vec<_>>();let unresolved=result["unresolvedClauses"].as_array().into_iter().flatten().filter_map(|v|v["reason"].as_str()).collect::<Vec<_>>();
     s.answers=json!({"status":"hybrid-workflow-unresolved","candidate":result,"externalEffectsAuthorized":false});
     s.responses.push(json!({"text":format!("I could not complete the task graph from the original objective without inventing values. Missing input ports: {}. Unresolved clauses: {}. No connector was invoked.",missing.join(", "),unresolved.join("; "))}));s.phase="done".into();s.blocker=Value::Null;return Ok(true)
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
  for node in &mut ns{if node["kind"]=="native"{let skill=node["skill"].as_str().ok_or("E_INPUT: name a retained native skill")?;let cap=s.discourse["nativeComputationSkillCatalog"].get(skill).cloned().ok_or("E_EVIDENCE: retained native skill not found")?;native_skill::validate_capsule(&cap)?;node["capsule"]=cap;}}
  let result=hybrid_workflow::compile(&json!({"objective":q["objective"],"catalog":s.integration_catalog,"nodes":ns,"links":q["links"],"grant":grant}),cancel)?;
  s.meaning=json!({"act":"construct-hybrid-native-workflow","composition":"owner-source-hybrid-workflow/1","utteranceSource":s.source,"hostAuthorityGranted":false});
  if result["state"]!="hybrid-workflow-constructed"{s.answers=json!({"status":"hybrid-workflow-unresolved","candidate":result,"externalEffectsAuthorized":false});s.responses.push(json!({"text":"I could not uniquely establish one of the proposed read capabilities from the current catalog. No connector was invoked."}));s.phase="done".into();s.blocker=Value::Null;return Ok(true);}
  let body=json!({"definition":result["definition"],"sourceRoot":s.source});let record=json!({"digest":digest("control.conversation.hybrid-workflow",&body)?,"body":body});
  if let Some(existing)=index(s,name)?{if existing["body"]["definition"]!=record["body"]["definition"]{return Err("E_REVISION: a distinct hybrid workflow already has this name".into());}}
  if !s.discourse.is_object(){s.discourse=json!({});}if !s.discourse[CATALOG].is_object(){s.discourse[CATALOG]=json!({});}s.discourse[CATALOG][name]=record;
  s.answers=json!({"status":"hybrid-workflow-constructed","candidate":result,"name":name,"externalEffectsAuthorized":false});
  s.responses.push(json!({"text":format!("I built and retained hybrid workflow {name}, with {} ordered read or native computation nodes and {} result bindings. Nothing was invoked. ‘Run hybrid workflow {name}’ requests execution through the current authorized host.",ns.len(),q["links"].as_array().map(Vec::len).unwrap_or(0))}));s.phase="done".into();s.blocker=Value::Null;return Ok(true);
 }
 let (name,resume)=if let Some(v)=lower.strip_prefix("run hybrid workflow "){(v.trim(),false)}else if let Some(v)=lower.strip_prefix("resume hybrid workflow "){(v.trim(),true)}else{return Ok(false);};
 if !key(name){return Ok(false);}let Some(record)=index(s,name)?else{return Ok(false);};let def=&record["body"]["definition"];
 let mut plan=json!({"kind":"hybrid-workflow-run","name":name,"definition":def,"originalSource":s.source});
 if resume{let saved=s.discourse[CURSORS].get(name).cloned().ok_or("E_CONTINUATION: no retained hybrid workflow cursor")?;
  if saved["workflowDigest"]!=def["digest"]||saved["checkpoint"]["body"]["definition"]!=*def||saved["requestId"]!=saved["checkpoint"]["body"]["run"]{return Err("E_INTEGRITY: hybrid continuation identity changed".into());}
  plan["request_id"]=saved["requestId"].clone();plan["retainedContinuation"]=saved;
 }else{plan["request_id"]=json!(format!("hybrid-{}",&digest("control.conversation.hybrid-run",&json!({"source":s.source,"workflow":def["digest"]}))?[..32]));}
 s.meaning=json!({"act":"invoke","arguments":plan,"composition":"owner-source-hybrid-workflow/1","utteranceSource":s.source,"hostAuthorityGranted":false});
 s.answers=json!({"status":"hybrid-workflow-run-requested","externalEffectsAuthorized":false});s.plan=plan;s.phase="awaiting-action".into();s.blocker=Value::Null;Ok(true)
}
fn definition_roots(v:&Value)->impl Iterator<Item=&str>{v["body"]["sourceRoot"].as_str().into_iter().chain(v["body"]["definition"]["body"]["nodes"].as_array().into_iter().flatten().filter(|n|n["kind"]=="native").flat_map(|n|n["capsule"]["body"]["creationSource"].as_str().into_iter().chain(n["capsule"]["body"]["stages"].as_array().into_iter().flatten().filter_map(|s|s["sourceRoot"].as_str())).chain(n["capsule"]["body"]["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str))))}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{s.discourse[CATALOG].as_object().into_iter().flat_map(|m|m.values().flat_map(definition_roots)).chain(s.discourse[CURSORS].as_object().into_iter().flat_map(|m|m.values().filter_map(|v|v["sourceRoot"].as_str())))}
pub(super) fn retract(s:&mut Interaction,removed:&BTreeSet<String>){
 if let Some(m)=s.discourse[CATALOG].as_object_mut(){m.retain(|_,v|!definition_roots(v).any(|p|removed.contains(p)));}
 let names=s.discourse[CATALOG].as_object().map(|m|m.keys().cloned().collect::<BTreeSet<_>>()).unwrap_or_default();
 if let Some(m)=s.discourse[CURSORS].as_object_mut(){m.retain(|name,v|names.contains(name)&&!v["sourceRoot"].as_str().is_some_and(|p|removed.contains(p)));}
}
