//! Retained relational abstractions become hypotheses about new original
//! observations, not recalled facts. Fresh currently scoped sources must be
//! disjoint in content from the exact retained method provenance; semantic
//! ambiguity remains reviewable and no causal inference is certified.
use super::*;
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn words(s:&str)->BTreeSet<String>{s.split(|c:char|!c.is_alphanumeric()).filter(|w|w.len()>2).map(str::to_lowercase).collect()}
/// Evaluate exact current source relation hypotheses with the existing
/// unified knowledge revision engine. No second interpretation of source
/// data is silently substituted for its actual source evidence graph.
pub(super) fn evaluate(s:&Interaction,objective:&str,observations:&Value,scopes:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 let mut methods=Vec::new();let intent=words(objective);
 let observed=observations.as_array().cloned().unwrap_or_default();
 let current_roots=observed.iter().filter_map(|r|r["sourceId"].as_str()).collect::<BTreeSet<_>>();
 let current_pins=observed.iter().filter_map(|r|r["sourceSha256"].as_str()).collect::<BTreeSet<_>>();
 if current_roots.is_empty()||current_pins.is_empty(){return Ok(json!([]));}
 for(name,method)in s.project_competence_catalog["methods"].as_object().into_iter().flatten(){
  let b=&method["body"];
  if b["schema"]!="asterion.control.relational-discriminative-abstraction/1"||b["historicalValuesRetained"]!=false||
    b["externalEffectsAuthorized"]!=false||method["digest"].as_str()!=Some(sha(&b.to_string()).as_str()){continue;}
  let Some(pin)=s.project_competence_catalog["methodPins"].as_array().into_iter().flatten().find(|p|p["artifactDigest"]==method["digest"])else{continue;};
  let historical_roots=pin["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
  let historical_pins=pin["originalSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
  if historical_pins.is_empty()||!current_roots.is_disjoint(&historical_roots)||!current_pins.is_disjoint(&historical_pins){continue;}
  let roles=["leftRole","rightRole","predictedObservedDirectRole"].iter().filter_map(|k|b[*k].as_str()).flat_map(words).collect::<BTreeSet<_>>();
  let rank=roles.intersection(&intent).count();if rank>0{methods.push((rank,name,method,pin));}
 }
 methods.sort_by(|a,b|b.0.cmp(&a.0));
 let mut results=Vec::new();
 if methods.is_empty(){return Ok(json!(results));}
 let graph=match crate::cognition::research_evidence_graph::study(&json!({"objective":objective,"sourceObservations":observations,"sourceScopes":scopes,"externalEffectsAuthorized":false,"grant":grant}),c){
   Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SCOPE")||e.starts_with("E_TYPE")=>return Ok(json!(results)),Err(e)=>return Err(e)};
 for(_,name,method,pin)in methods.into_iter().take(2){
  if c.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: current fresh project knowledge relation".into());}
  // A selected original tool/visual provider may report a claim rather than
  // an independently observed relation. The revision engine keeps that
  // epistemic qualification and cannot promote provider claims to truth.
  let mut q=json!({"objective":objective,"sourceObservations":observations,"sourceScopes":scopes,"fitSourceIds":[],
     "evaluationSourceIds":current_roots,"transferAbstraction":method,"skills":{},"grant":grant,"externalEffectsAuthorized":false});
  let preview=match crate::cognition::knowledge_revision::revise_from_current_graph(&q,&graph,c){
    Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SCOPE")||e.starts_with("E_TYPE")=>continue,Err(e)=>return Err(e)};
  let mappings=&preview["body"]["freshRelationRoleTransfer"];
  let b=&method["body"];
  let exact=mappings["mappingChoices"].as_array().into_iter().flatten().filter(|m|
   [("leftRole","leftRole"),("rightRole","rightRole"),("outcomeRole","predictedObservedDirectRole")].iter()
    .all(|(mkey,bkey)|!canon(m[*mkey].as_str().unwrap_or("")).is_empty()&&canon(m[*mkey].as_str().unwrap_or(""))==canon(b[*bkey].as_str().unwrap_or(""))))
   .collect::<Vec<_>>();
  let qualification=if exact.len()==1{
    q["selectedTransferDigest"]=exact[0]["transferDigest"].clone();q["abstractionTransferScopeDigest"]=mappings["abstractionTransferScopeDigest"].clone();
    crate::cognition::knowledge_revision::revise_from_current_graph(&q,&graph,c)?
  }else{preview};
  results.push(json!({"retainedProjectRelationMethod":name,"retainedMethodDigest":method["digest"],"retainedMethodPin":pin,
    "actualCurrentFreshSourceRoleAnalysis":qualification,"distinctFreshSourceContentFromHistoricalMethod":true,"historicalValuesOrAuthorityReused":false,
    "causalTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false}));
 }
 Ok(json!(results))
}
pub(super) fn dependencies(rows:&Value)->Vec<String>{
 rows.as_array().into_iter().flatten().flat_map(|r|r["retainedMethodPin"]["sourceDependencies"].as_array().into_iter().flatten())
  .filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>().into_iter().collect()
}
pub(super) fn summary(rows:&Value)->String{
 let mut text=String::new();
 for r in rows.as_array().into_iter().flatten(){
  let name=r["retainedProjectRelationMethod"].as_str().unwrap_or("retained relation method");
  let transfer=&r["actualCurrentFreshSourceRoleAnalysis"]["body"]["freshRelationRoleTransfer"];
  if transfer["freshIndependentSupportEstablished"]==true{
   let comparison=&transfer["freshSourceComparison"];
   text.push_str(&format!(" Fresh original observations also support the retained relation method {name} in {} observed episodes; {} competing direct-relation episodes were observed. This does not establish causality.",
     comparison["supportingOriginalEpisodeCount"],comparison["observedAlternativeDirectRelationEpisodeCount"]));
  }else if transfer["mappingChoices"].as_array().is_some_and(|a|!a.is_empty()){
   text.push_str(&format!(" The retained method {name} has candidate fresh role correspondences, but their meaning needs review."));
  }else if transfer.is_object(){text.push_str(&format!(" The retained method {name} has not gained independent support from these fresh observations."));}
 }
 text
}
