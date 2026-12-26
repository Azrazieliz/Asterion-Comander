//! Ordinary actual execution can improve future native task search without
//! converting previous values or a producer's success claim into a new
//! answer. Profiles retain exact source/skill/receipt identities and only
//! typed goal/dataflow roles, never inputs or outputs.
use super::*;
type R<T>=Result<T,String>;
const KEY:&str="sourceGoalExecutionProfiles";
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn words(v:&str)->BTreeSet<String>{v.split(|c:char|!c.is_alphanumeric()).filter(|w|w.len()>2&&!matches!(*w,"the"|"and"|"for"|"from"|"with")).map(str::to_lowercase).collect()}
pub(super) fn candidate(s:&Interaction,goal:&Value,objective:&str,root:&str,observations:&Value)->R<Value>{
 let b=&goal["body"];
 if goal["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||b["status"]!="review-source-derived-workflow"||b["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: exact native source-derived goal for execution profile".into());}
 let nodes=b["nodes"].as_array().ok_or("E_INTEGRITY: source-derived goal nodes")?;
 let mut ids=BTreeMap::new();for n in nodes{
  let id=n["id"].as_str().ok_or("E_INTEGRITY: original native goal node")?;
  let digest=n["capabilityDigest"].as_str().ok_or("E_INTEGRITY: original native capability digest")?;
  ids.insert(id,digest);
 }
 let mut links=Vec::new();for l in b["links"].as_array().into_iter().flatten(){
  let producer=l["fromNode"].as_str().and_then(|id|ids.get(id)).ok_or("E_INTEGRITY: original goal producer identity")?;
  let consumer=l["toNode"].as_str().and_then(|id|ids.get(id)).ok_or("E_INTEGRITY: original goal consumer identity")?;
  links.push(json!({"producerCapabilityDigest":producer,"producerOutputRole":l["fromPath"],"consumerCapabilityDigest":consumer,"consumerInputRole":l["toPath"]}));
 }
 let selected=&b["selectedGoal"];let digest=selected["node"].as_str().and_then(|id|ids.get(id)).ok_or("E_INTEGRITY: selected original output goal identity")?;
 let original_pins=observations.as_array().into_iter().flatten().map(|r|json!({"sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],"sourceScopeDigest":r["sourceScopeDigest"]})).collect::<Vec<_>>();
 let mut roots=original_pins.iter().filter_map(|r|r["sourceId"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();roots.insert(root.to_owned());
 for p in s.project_competence_catalog["capsulePins"].as_array().into_iter().flatten(){
  if ids.values().any(|d|p["artifactDigest"].as_str()==Some(*d)){
   roots.extend(p["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
  }
 }
 let payload=json!({"schema":"asterion.control.original-goal-execution-role-profile-candidate/1","originalObjective":objective,"originalSource":root,
  "originalObjectiveSha256":sha(objective),"originalGoalDraftDigest":goal["digest"],"selectedCapabilityDigest":digest,"selectedOutputRole":selected["outputPath"],"selectedOutputShape":selected["shape"],
  "actualGraphCapabilityDigests":ids.values().copied().collect::<BTreeSet<_>>(),"typedGoalDependencyRoles":links,"originalSourceContentPins":original_pins,
  "sourceDependencies":roots,"historicalInputOrOutputValuesRetained":false,"actualExecutionEstablished":false,"externalEffectsAuthorized":false});
 Ok(json!({"body":payload,"digest":sha(&payload.to_string())}))
}
pub(super) fn record(s:&mut Interaction,actual:&Value,output:&Value)->R<()>{
 let profile=&s.answers["valueFreeGoalProfileCandidate"];let b=&profile["body"];
 if b.is_null(){return Ok(());}
 if profile["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||b["schema"]!="asterion.control.original-goal-execution-role-profile-candidate/1"||
  b["historicalInputOrOutputValuesRetained"]!=false||actual["state"]!="completed"||actual["externalEffectsAuthorized"]!=false||
  actual["receipts"].as_array().is_none_or(|a|a.is_empty()||a.iter().any(|r|r["kind"]!="native"||r["receipt"]["state"]!="completed"||r["receipt"]["executionEstablished"]!=true)){
  return Err("E_INTEGRITY: actual ordinary native goal execution profile provenance changed".into());
 }
 let mut learned=b.clone();
 learned["schema"]=json!("asterion.control.actual-native-goal-execution-role-profile/1");
 learned["actualExecutionEstablished"]=json!(true);
 learned["actualNativeWorkflowDigest"]=actual["workflowDigest"].clone();
 learned["actualNativeExecutionReceiptDigest"]=json!(sha(&actual["receipts"].to_string()));
 learned["actualRequestedOutputDigest"]=json!(sha(&output.to_string()));
 learned["independentOriginalOutcomeEvidenceEstablished"]=json!(false);
 let sealed=json!({"body":learned,"digest":sha(&learned.to_string())});
 if !s.discourse.is_object(){s.discourse=json!({});}
 let mut history=s.discourse[KEY].as_array().cloned().unwrap_or_default();
 history.retain(|p|p["digest"]!=sealed["digest"]);
 history.push(sealed.clone());if history.len()>8{history.drain(0..history.len()-8);}
 s.discourse[KEY]=json!(history);
 s.answers["actualValueFreeExecutionProfile"]=sealed;Ok(())
}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{
 s.discourse[KEY].as_array().into_iter().flatten().flat_map(|p|p["body"]["sourceDependencies"].as_array().into_iter().flatten()).filter_map(Value::as_str)
}
pub(super) fn retract(s:&mut Interaction,removed:&BTreeSet<String>){
 if let Some(history)=s.discourse[KEY].as_array_mut(){
  history.retain(|p|!p["body"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|r|removed.contains(r)));
 }
}
pub(super) fn priors(s:&Interaction,objective:&str,current:&Value,skills:&Value)->Value{
 let intent=words(objective);let current_hashes=current.as_array().into_iter().flatten().filter_map(|r|r["sourceSha256"].as_str()).collect::<BTreeSet<_>>();
 let skill_digests=skills.as_object().into_iter().flatten().filter_map(|(_,r)|r["digest"].as_str()).collect::<BTreeSet<_>>();
 let mut out=Vec::new();
 for p in s.discourse[KEY].as_array().into_iter().flatten().rev(){
  let b=&p["body"];
  if b["schema"]!="asterion.control.actual-native-goal-execution-role-profile/1"||p["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||
   b["actualExecutionEstablished"]!=true||b["historicalInputOrOutputValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false{continue;}
  let historical=b["originalSourceContentPins"].as_array().into_iter().flatten().filter_map(|r|r["sourceSha256"].as_str()).collect::<BTreeSet<_>>();
  if current_hashes.is_empty()||historical.is_empty()||!current_hashes.is_disjoint(&historical)||
   b["actualGraphCapabilityDigests"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|d|!skill_digests.contains(d)){continue;}
  let role=words(b["selectedOutputRole"].as_str().unwrap_or(""));
  if intent.is_disjoint(&role){continue;}
  out.push(p.clone());
 }
 json!(out)
}
