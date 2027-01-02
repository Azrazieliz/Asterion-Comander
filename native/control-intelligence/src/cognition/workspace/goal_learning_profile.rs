//! Ordinary actual execution can improve future native task search without
//! converting previous values or a producer's success claim into a new
//! answer. Profiles retain exact source/skill/receipt identities and only
//! typed goal/dataflow roles, never inputs or outputs.
use super::*;
#[path="goal_learning_profile/concept_revision.rs"] mod concept_revision;
#[path="goal_learning_profile/scope_consolidation.rs"] mod scope_consolidation;
#[path="goal_learning_profile/stage_reliability.rs"] mod stage_reliability;
type R<T>=Result<T,String>;
const KEY:&str="sourceGoalExecutionProfiles";
const PRINCIPLES:&str="sourceRelationalPrincipleProfiles";
const CREDIBILITY:&str="sourceRelationalPrincipleCredibility";
const STRATEGIES:&str="sourceNativeGoalStrategyExperience";
const STRATEGY_WITNESSES:&str="sourceNativeGoalStrategyOutcomeWitnesses";
const PROCEDURAL_LEARNING:&str="sourceProceduralContextLearningFrontier";
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn words(v:&str)->BTreeSet<String>{v.split(|c:char|!c.is_alphanumeric()).filter(|w|w.len()>2&&!matches!(*w,"the"|"and"|"for"|"from"|"with")).map(str::to_lowercase).collect()}
/// A registered full ordinary owner request supplies source lineage only.
/// History-disabled transient turns and scoped sub-requests gain no new
/// retention right. No original text or input/output values are retained.
fn owner_request_lineage(s:&Interaction,root:&str,objective:&str)->Value{
 if root!=s.source||objective!=s.text||!registered_utterance(root)||s.source_text_origin_offset!=0||
 s.evidence.source_packet_lease().is_some()||super::objective_executive::read_only_scope(s){return Value::Null;}
 json!({"schema":"asterion.control.registered-owner-request-lineage/1","sourceRoot":root,"sourceSha256":sha(objective),
        "actualOriginalProjectIdentity":super::meaning_context::project_identity(s),"actualOwnerRequestLineageOnly":true,
        "independentOutcomeEvidenceEstablished":false,"externalEffectsAuthorized":false})
}
/// Cache preparation is valid only for the actual currently retained
/// procedural execution evidence. A native blocked/completed receipt can
/// change useful prior knowledge without changing objective/model/skills.
pub(super) fn strategy_evidence_revision(s:&Interaction)->String{
 sha(&json!([s.discourse[STRATEGIES].as_array().into_iter().flatten().map(|r|json!([r["digest"],sha(&r["body"].to_string())])).collect::<Vec<_>>(),
 s.discourse[STRATEGY_WITNESSES].as_array().into_iter().flatten().map(|r|json!([r["digest"],sha(&r["body"].to_string())])).collect::<Vec<_>>()]).to_string())
}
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
 let available=project_competence_dialogue::skills(s);
 let contracts=available.as_object().into_iter().flatten().filter(|(_,capsule)|ids.values().any(|d|capsule["digest"].as_str()==Some(*d))).map(|(_,capsule)|json!({"capabilityDigest":capsule["digest"],"externalInputShape":capsule["body"]["externalInputShape"],"outputShape":capsule["body"]["outputShape"]})).collect::<Vec<_>>();
 let selected=&b["selectedGoal"];let digest=selected["node"].as_str().and_then(|id|ids.get(id)).ok_or("E_INTEGRITY: selected original output goal identity")?;
 let original_pins=observations.as_array().into_iter().flatten().map(|r|json!({"sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],"sourceScopeDigest":r["sourceScopeDigest"],"originalIndependentWitnessSha256s":r["originalIndependentWitnessSha256s"]})).collect::<Vec<_>>();
 let mut roots=original_pins.iter().filter_map(|r|r["sourceId"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();roots.insert(root.to_owned());
 for p in s.project_competence_catalog["capsulePins"].as_array().into_iter().flatten(){
  if ids.values().any(|d|p["artifactDigest"].as_str()==Some(*d)){
   roots.extend(p["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
  }
 }
 let payload=json!({"schema":"asterion.control.original-goal-execution-role-profile-candidate/1","originalObjective":objective,"originalSource":root,
  "originalObjectiveSha256":sha(objective),"originalGoalDraftDigest":goal["digest"],"originalRequestedOutputScopes":b["selectedOriginalGoalScopes"],"originalExactCandidateClosureDigest":selected["exactCandidateClosureDigest"],"actualPriorFailedClosureDigests":b["actualUnchangedFailedClosureExclusions"],"selectedCapabilityDigest":digest,"selectedOutputRole":selected["outputPath"],"selectedOutputShape":selected["shape"],
  "actualGraphCapabilityDigests":ids.values().copied().collect::<BTreeSet<_>>(),"typedGoalDependencyRoles":links,"actualCapabilityContracts":contracts,"actualStageRoles":nodes.iter().map(|n|json!({"nodeId":n["id"],"capabilityDigest":n["capabilityDigest"]})).collect::<Vec<_>>(),"originalSelectedNode":selected["node"],"originalTypedStageLinks":b["links"],"actualOriginalInputBindingReceipts":b["inputBindings"],"originalSourceContentPins":original_pins,"originalOwnerRequestLineage":owner_request_lineage(s,root,objective),
  "sourceDependencies":roots,"historicalInputOrOutputValuesRetained":false,"actualExecutionEstablished":false,"externalEffectsAuthorized":false});
 Ok(json!({"body":payload,"digest":sha(&payload.to_string())}))
}
/// Rebind only the exact actually recovered remaining graph nodes to the
/// qualified successor. Completed prefix roles and original source scope
/// stay intact. Retain the actual failure and revised definition identities,
/// not a made-up new original objective or old source values.
pub(super) fn revise_after_pure_recovery(s:&mut Interaction,recovery:&Value,cap:&Value,source_pin:&Value,definition_digest:&Value)->R<()>{
 let before=s.answers["valueFreeGoalProfileCandidate"].clone();let mut b=before["body"].clone();
 if b.is_null(){return Ok(());}
 if before["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||b["schema"]!="asterion.control.original-goal-execution-role-profile-candidate/1"||
    b["externalEffectsAuthorized"]!=false||recovery["schema"]!="asterion.control.actual-pure-graph-incumbent-recovery/1"||recovery["externalEffectsAuthorized"]!=false||
    recovery["replacementCapsuleDigest"]!=cap["digest"]||source_pin["artifactDigest"]!=cap["digest"]{return Err("E_INTEGRITY: original native recovery profile identity changed".into());}
 let old=recovery["failedCapsuleDigest"].as_str().ok_or("E_SCOPE: original blocked native capability")?;
 let new=cap["digest"].as_str().ok_or("E_SCOPE: current qualified recovery capability")?;
 // This execution now has a revised suffix; the original planner recipe
 // digest cannot identify the exact recovered candidate.
 b["originalExactCandidateClosureDigest"]=Value::Null;
 let changed=recovery["recoveredRemainingNodeIds"].as_array().ok_or("E_SCOPE: original recovered graph roles")?.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let mut nodes=BTreeMap::new();let mut covered=BTreeSet::new();
 for stage in b["actualStageRoles"].as_array_mut().ok_or("E_SCOPE: original native recovery stage roles")?{
  let id=stage["nodeId"].as_str().ok_or("E_INTEGRITY: native recovery stage identity")?.to_owned();
  if changed.contains(id.as_str()){
   if stage["capabilityDigest"]!=old{return Err("E_INTEGRITY: original recovery stage capability changed".into());}
   stage["capabilityDigest"]=json!(new);covered.insert(id.clone());
  }
  nodes.insert(id,stage["capabilityDigest"].as_str().ok_or("E_INTEGRITY: native recovery capability identity")?.to_owned());
 }
 if covered.len()!=changed.len(){return Err("E_INTEGRITY: original recovered graph role omitted".into());}
 if let Some(selected)=b["originalSelectedNode"].as_str().and_then(|id|nodes.get(id)){b["selectedCapabilityDigest"]=json!(selected);}
 let mut contracts=b["actualCapabilityContracts"].as_array().cloned().unwrap_or_default();
 if !contracts.iter().any(|r|r["capabilityDigest"]==new){contracts.push(json!({"capabilityDigest":new,"externalInputShape":cap["body"]["externalInputShape"],"outputShape":cap["body"]["outputShape"]}));}
 b["actualCapabilityContracts"]=json!(contracts);b["actualGraphCapabilityDigests"]=json!(nodes.values().collect::<BTreeSet<_>>());
 b["typedGoalDependencyRoles"]=json!(b["originalTypedStageLinks"].as_array().into_iter().flatten().map(|l|{
  let producer=l["fromNode"].as_str().and_then(|id|nodes.get(id));let consumer=l["toNode"].as_str().and_then(|id|nodes.get(id));
  json!({"producerCapabilityDigest":producer,"producerOutputRole":l["fromPath"],"consumerCapabilityDigest":consumer,"consumerInputRole":l["toPath"]})
 }).collect::<Vec<_>>());
 let mut roots=b["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 roots.extend(source_pin["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));b["sourceDependencies"]=json!(roots);
 b["originalPreRecoveryProfileDigest"]=before["digest"].clone();b["actualRecoveredDefinitionDigest"]=definition_digest.clone();b["actualPureRecoveryEvidenceDigest"]=json!(sha(&recovery.to_string()));
 s.answers["valueFreeGoalProfileCandidate"]=json!({"body":b,"digest":sha(&b.to_string())});Ok(())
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
 s.discourse[KEY].as_array().into_iter().flatten().chain(s.discourse[PRINCIPLES].as_array().into_iter().flatten()).chain(s.discourse[CREDIBILITY].as_array().into_iter().flatten()).chain(s.discourse[STRATEGIES].as_array().into_iter().flatten()).chain(s.discourse[STRATEGY_WITNESSES].as_array().into_iter().flatten()).chain(s.discourse["sourceComposedPrincipleGraphMemory"].as_array().into_iter().flatten()).flat_map(|p|p["body"]["sourceDependencies"].as_array().into_iter().flatten()).filter_map(Value::as_str)
}
pub(super) fn trim_credibility(history:&mut Vec<Value>){scope_consolidation::trim(history,512);}
pub(super) fn retract(s:&mut Interaction,removed:&BTreeSet<String>){
 for key in [KEY,PRINCIPLES,CREDIBILITY,STRATEGIES,STRATEGY_WITNESSES,"sourceComposedPrincipleGraphMemory"]{if let Some(history)=s.discourse[key].as_array_mut(){
  if key==CREDIBILITY{scope_consolidation::retract_history(history,removed);super::autonomous_goal_dialogue::adaptive_concept_repair::retract_representation_history(history,removed);}
  history.retain(|p|!p["body"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|r|removed.contains(r)));
 }}
 if !removed.is_empty(){if let Some(discourse)=s.discourse.as_object_mut(){discourse.remove(PROCEDURAL_LEARNING);discourse.remove("sourceComposedPrincipleCurrentGraphFrontier");}}
}
/// Abstract a typed interface to its structural constraints, retaining the
/// distinction between scalar, nullable, optional, nested and collection roles.
/// Field names (and any concrete supplied values) are not strategy identities.
fn anonymous_shape(v:&Value,depth:usize)->Option<Value>{crate::cognition::goal_workflow_discovery::procedural_context_learning::anonymous_shape(v,depth)}
fn mechanism_signature(input:&Value,output:&Value)->Option<Value>{Some(json!({"input":anonymous_shape(input,0)?,"output":anonymous_shape(output,0)?}))}
fn abstract_ports(v:&Value,path:&str,depth:usize,out:&mut BTreeMap<String,Value>){if depth>12{return;}if let Some(fields)=v["fields"].as_object().or_else(||v["properties"].as_object()){
 for(k,x)in fields{abstract_ports(x,&format!("{path}/{}",k.replace('~',"~0").replace('/',"~1")),depth+1,out);}
 }else if let Some(shape)=anonymous_shape(v,0){out.insert(path.into(),shape);}}
#[path="goal_learning_profile/canonical_strategy.rs"] mod canonical_strategy;
fn legacy_strategy_shape(body:&Value)->String{
 let roles=body["stageRoles"].as_array().into_iter().flatten().map(|r|json!({"role":r["role"],"mechanismSignature":r["mechanismSignature"],"terminalGoalRole":r["terminalGoalRole"]})).collect::<Vec<_>>();sha(&json!({"roles":roles,"dependencyTopology":body["dependencyTopology"]}).to_string())}
fn legacy_strategy_path(body:&Value)->String{sha(&json!(body["stageRoles"].as_array().into_iter().flatten().map(|r|json!([r["role"],r["observedMechanismDigest"]])).collect::<Vec<_>>()).to_string())}
fn strategy_shape(body:&Value)->String{canonical_strategy::identity(body,false).unwrap_or_else(||legacy_strategy_shape(body))}
fn strategy_mechanism_path(body:&Value)->String{canonical_strategy::identity(body,true).unwrap_or_else(||legacy_strategy_path(body))}
/// Preserve compact per-experience evidence independently from the chosen
/// strategy body. This keeps counterexamples when more redundant procedure
/// bodies are consolidated, without retaining any variable source values.
fn retain_strategy_witness(s:&mut Interaction,profile:&Value){let b=&profile["body"];let body=json!({"schema":"asterion.control.actual-native-strategy-outcome-witness/1","strategyShapeDigest":strategy_shape(b),"mechanismPathDigest":strategy_mechanism_path(b),"typedDependencyTopology":b["dependencyTopology"],"actualStrategyExperienceDigest":profile["digest"],"actualTerminalState":b["actualTerminalState"],"stageRoles":b["stageRoles"].as_array().into_iter().flatten().map(|r|json!({"role":r["role"],"observedMechanismDigest":r["observedMechanismDigest"],"mechanismSignature":r["mechanismSignature"],"terminalGoalRole":r["terminalGoalRole"],"actualStageState":r["actualStageState"],"actualNativeStageExecutionIdentity":r["actualNativeStageExecutionIdentity"]})).collect::<Vec<_>>(),"originalSourcePins":b["originalSourcePins"],"originalOwnerRequestLineage":b["originalOwnerRequestLineage"],"sourceDependencies":b["sourceDependencies"],"historicalValuesRetained":false,"independentObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false});let sealed=json!({"body":body,"digest":sha(&body.to_string())});let mut ledger=s.discourse[STRATEGY_WITNESSES].as_array().cloned().unwrap_or_default();ledger.retain(|p|p["digest"]!=sealed["digest"]);ledger.push(sealed);ledger=crate::cognition::goal_workflow_discovery::procedural_context_learning::consolidate_witnesses(ledger,128);s.discourse[STRATEGY_WITNESSES]=json!(ledger);}
fn consolidate_strategies(history:Vec<Value>,ledger:&Value)->Vec<Value>{
 let mut groups=BTreeMap::<String,Vec<Value>>::new();for p in history{let Some(b)=stage_reliability::valid_profile(&p)else{continue;};if b["schema"]!="asterion.control.actual-native-strategy-experience/1"{continue;}groups.entry(strategy_shape(b)).or_default().push(p);}
 let mut incumbents=vec![];let mut predecessors=vec![];
 for(shape,candidates)in groups{
  let old_identities=candidates.iter().map(|p|((legacy_strategy_shape(&p["body"]),legacy_strategy_path(&p["body"])),strategy_mechanism_path(&p["body"]))).collect::<BTreeMap<_,_>>();
  let mut evidence=BTreeMap::<String,Vec<stage_reliability::Cohort>>::new();for p in ledger.as_array().into_iter().flatten(){let Some(b)=stage_reliability::valid_profile(p)else{continue;};
   if b["schema"]!="asterion.control.actual-native-strategy-outcome-witness/1"{continue;}
   let(Some(witness_shape),Some(witness_path))=(b["strategyShapeDigest"].as_str(),b["mechanismPathDigest"].as_str())else{continue;};
   // Legacy exact-order witnesses remain usable only when their original
   // retained graph proves the correspondence; no guessed old topology.
   let path=if witness_shape==shape{witness_path.to_owned()}else if let Some(path)=old_identities.get(&(witness_shape.to_owned(),witness_path.to_owned())){path.clone()}else{continue;};
   let(Some(roots),Some(witness))=(stage_reliability::source_identity(b),p["digest"].as_str())else{continue;};
   stage_reliability::Cohort::accumulate(evidence.entry(path).or_default(),&roots,witness,b["actualTerminalState"]=="completed",b["actualTerminalState"]=="blocked");
  }
  let mut by_path=BTreeMap::<String,Value>::new();for p in candidates{by_path.insert(strategy_mechanism_path(&p["body"]),p);}
  let mut distinct=by_path.into_iter().map(|(path,p)|{let (completed,blocked)=evidence.get(&path).map_or((0,0),|e|stage_reliability::Cohort::counts(e));
    let coverage=p["body"]["stageRoles"].as_array().map_or(0,|r|r.iter().filter(|x|x["actualStageState"]=="completed").count());
    let rank=(std::cmp::Reverse(completed.saturating_sub(blocked)),blocked,std::cmp::Reverse(completed),std::cmp::Reverse(coverage));(rank,path,p)}).collect::<Vec<_>>();
  distinct.sort_by(|a,b|(&a.0,&a.1).cmp(&(&b.0,&b.1)));
  let mut best=distinct.into_iter();if let Some((rank,_,p))=best.next(){incumbents.push((rank,shape.clone(),p));}
  if let Some((rank,_,p))=best.next(){predecessors.push((rank,shape,p));}
 }
 // Preserve diverse incumbent graphs before optional mechanism
 // predecessors in the existing rich-body working set. Its previous
 // digest-order tail truncation arbitrarily lost unrelated procedures.
 // Exact compact witness recall below is no longer limited by this rich
 // body storage allocation.
 incumbents.sort_by(|a,b|(&a.0,&a.1).cmp(&(&b.0,&b.1)));predecessors.sort_by(|a,b|(&a.0,&a.1).cmp(&(&b.0,&b.1)));
 incumbents.into_iter().chain(predecessors).take(24).map(|(_,_,p)|p).collect()
}
/// Native actual terminal states, including a failed stage, are planning
/// observations, not independent fulfillment or a causal diagnosis.
pub(super) fn record_strategy(s:&mut Interaction,actual:&Value)->R<Value>{let candidate=&s.answers["valueFreeGoalProfileCandidate"];let b=&candidate["body"];if b.is_null(){return Ok(Value::Null);}
 if candidate["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||b["schema"]!="asterion.control.original-goal-execution-role-profile-candidate/1"||b["externalEffectsAuthorized"]!=false||actual["externalEffectsAuthorized"]!=false||!matches!(actual["state"].as_str(),Some("completed"|"blocked")){return Err("E_INTEGRITY: exact native stage strategy outcome required".into());}
 let stages=b["actualStageRoles"].as_array().ok_or("E_SCOPE: original strategy stage roles")?;let contracts=b["actualCapabilityContracts"].as_array().ok_or("E_SCOPE: actual strategy capability contracts")?;
 let receipts=if actual["state"]=="completed"{actual["receipts"].as_array()}else{actual["completedReceipts"].as_array()}.ok_or("E_SCOPE: actual strategy stage receipts")?;
 let mut executed=BTreeMap::<String,usize>::new();for(i,r)in receipts.iter().enumerate(){let id=r["node"].as_str().ok_or("E_SCOPE: actual native strategy stage identity")?;let stage=stages.iter().find(|x|x["nodeId"]==id).ok_or("E_INTEGRITY: stage not found in original draft")?;
  if r["kind"]!="native"||r["receipt"]["state"]!="completed"||r["receipt"]["executionEstablished"]!=true||r["receipt"]["skillDigest"]!=stage["capabilityDigest"]||executed.insert(id.to_owned(),i).is_some(){return Err("E_INTEGRITY: actual strategy native stage receipt changed".into());}}
 let blocked=actual["node"].as_str();if actual["state"]=="completed"&&executed.len()!=stages.len()||actual["state"]=="blocked"&&(blocked.is_none()||!stages.iter().any(|n|n["nodeId"].as_str()==blocked)||blocked.is_some_and(|id|executed.contains_key(id))||actual["actualNativeBlocker"]["state"]!="blocked"){return Err("E_INTEGRITY: actual strategy terminal stage changed".into());}
 let mut nodes=Vec::new();let mut node_index=BTreeMap::new();for stage in stages{let id=stage["nodeId"].as_str().ok_or("E_SCOPE: strategy stage id")?;let digest=stage["capabilityDigest"].as_str().ok_or("E_SCOPE: strategy stage digest")?;
  let contract=contracts.iter().find(|x|x["capabilityDigest"]==digest).ok_or("E_SCOPE: strategy stage contract unavailable")?;let Some(signature)=mechanism_signature(&contract["externalInputShape"],&contract["outputShape"])else{return Ok(Value::Null);};
  let role=nodes.len();node_index.insert(id,role);nodes.push(json!({"role":role,"mechanismSignature":signature,"observedMechanismDigest":digest,"terminalGoalRole":b["originalSelectedNode"]==id,"actualStageState":if executed.contains_key(id){"completed"}else if blocked==Some(id){"blocked"}else{"unreached"},"actualExecutionOrdinal":executed.get(id),"actualReceiptDigest":executed.get(id).map(|i|sha(&receipts[*i].to_string())),"actualNativeStageExecutionIdentity":executed.get(id).map(|i|crate::cognition::goal_workflow_discovery::procedural_context_learning::native_execution_identity(&receipts[*i]["receipt"],digest))}));}
 let mut topology=Vec::new();for edge in b["originalTypedStageLinks"].as_array().into_iter().flatten(){let from=edge["fromNode"].as_str().and_then(|id|node_index.get(id)).ok_or("E_INTEGRITY: strategy producer role")?;let to=edge["toNode"].as_str().and_then(|id|node_index.get(id)).ok_or("E_INTEGRITY: strategy consumer role")?;
  let find=|n:usize,which:&str,path:&str|->Option<Value>{let d=nodes[n]["observedMechanismDigest"].as_str()?;let cap=contracts.iter().find(|x|x["capabilityDigest"]==d)?;let mut ports=BTreeMap::new();abstract_ports(&cap[which],"",0,&mut ports);ports.get(path).cloned()};
  let Some(out)=find(*from,"outputShape",edge["fromPath"].as_str().unwrap_or(""))else{return Ok(Value::Null);};let Some(input)=find(*to,"externalInputShape",edge["toPath"].as_str().unwrap_or(""))else{return Ok(Value::Null);};
  topology.push(json!({"producerRole":from,"consumerRole":to,"producerOutputShape":out,"consumerInputShape":input}));}
 let body=json!({"schema":"asterion.control.actual-native-strategy-experience/1","originalGoalDraftDigest":b["originalGoalDraftDigest"],"actualTerminalReceiptDigest":sha(&actual.to_string()),"originalSourcePins":b["originalSourceContentPins"],"originalOwnerRequestLineage":b["originalOwnerRequestLineage"],"sourceDependencies":b["sourceDependencies"],"stageRoles":nodes,"dependencyTopology":topology,"actualTerminalState":actual["state"],"actualBlockerDigest":if actual["state"]=="blocked"{json!(sha(&actual["actualNativeBlocker"].to_string()))}else{Value::Null},"historicalValuesRetained":false,"independentObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false});
 let sealed=json!({"body":body,"digest":sha(&body.to_string())});if !s.discourse.is_object(){s.discourse=json!({});}retain_strategy_witness(s,&sealed);let mut history=s.discourse[STRATEGIES].as_array().cloned().unwrap_or_default();history.retain(|p|p["digest"]!=sealed["digest"]);history.push(sealed.clone());s.discourse[STRATEGIES]=json!(consolidate_strategies(history,&s.discourse[STRATEGY_WITNESSES]));Ok(sealed)
}
/// Prior native execution outcomes remain conditional search heuristics,
/// not semantic role correspondences or independent task success.
pub(super) fn strategy_priors(s:&mut Interaction,current:&Value,skills:&Value,grant:&Value,cancel:&AtomicBool)->Value{
 let owner=owner_request_lineage(s,&s.source,&s.text);
 let Some(current_identity)=crate::cognition::goal_workflow_discovery::procedural_context_learning::strategy_source_cohort(current,&owner)else{return json!([]);};
 let available=skills.as_object().into_iter().flatten().filter_map(|(_,cap)|Some((cap["digest"].as_str()?,mechanism_signature(&cap["body"]["externalInputShape"],&cap["body"]["outputShape"])?))).collect::<BTreeMap<_,_>>();
 // Owner lineage participates only in existing independent-source filters.
 // It is not a document/measurement/behavioral qualification source.
 let mut current_lineage=json!(current.as_array().cloned().unwrap_or_default());if owner.is_object(){if let Some(rows)=current_lineage.as_array_mut(){rows.push(json!({"sourceId":owner["sourceRoot"],"sourceSha256":owner["sourceSha256"],"actualOwnerRequestLineageOnly":true}));}}
 let histories=s.discourse[STRATEGY_WITNESSES].as_array().into_iter().flatten().chain(s.discourse[STRATEGIES].as_array().into_iter().flatten()).cloned().collect::<Vec<_>>();
 let memory=super::continual_memory::snapshot(s);
 let revision=sha(&json!([strategy_evidence_revision(s),memory["digest"],current_lineage.as_array().into_iter().flatten().map(|r|json!([r["sourceId"],r["sourceSha256"],r["sourceScopeDigest"],r["originalIndependentWitnessSha256s"],r["actualOwnerRequestLineageOnly"]])).collect::<Vec<_>>(),skills.as_object().into_iter().flatten().filter_map(|(_,r)|r["digest"].as_str()).collect::<BTreeSet<_>>()]).to_string());
 let prior=s.discourse[PROCEDURAL_LEARNING].clone();let old=&prior["body"];
 let exact=old["schema"]=="asterion.control.source-procedural-context-learning-frontier/1"&&old["actualOriginalExperienceAndCurrentSourceRevision"]==revision&&prior["digest"].as_str()==Some(sha(&old.to_string()).as_str())&&old["historicalValuesRetained"]==false&&old["externalEffectsAuthorized"]==false;
 let work_grant=grant["work"].as_u64().or_else(||grant["steps"].as_u64()).unwrap_or(10000);let memory_grant=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 // Reuse the existing sealed procedural frontier. An incomplete compact
 // prior resumes at the exact next historical witness rather than
 // repeatedly scanning or pruning unrelated digest-ordered history.
 let start_index=if exact{serde_json::from_value::<stage_reliability::Index>(old["actualStageReliabilityRecallIndex"].clone()).ok().filter(|v|stage_reliability::valid(v,histories.len(),&available)).unwrap_or_default()}else{stage_reliability::Index::default()};
 let project=json!(super::meaning_context::project_identity(s));
 let index=stage_reliability::advance(&histories,&available,&current_identity,&project,start_index,work_grant,memory_grant,cancel);
 let mut stage_prior=stage_reliability::proposal(&index,&available,true);
 if super::serialized_extent(&stage_prior).unwrap_or(u64::MAX).saturating_mul(16)>memory_grant{stage_prior=stage_reliability::proposal(&index,&available,false);}
 if super::serialized_extent(&stage_prior).unwrap_or(u64::MAX).saturating_mul(16)>memory_grant{
  let body=json!({"schema":"asterion.control.current-native-goal-strategy-proposal/1","actualCurrentStageReliabilityRecallComplete":false,
   "actualStageRecallDeferredForPhysicalMemory":true,"actualStageRecallMinimumMemoryBytes":super::serialized_extent(&stage_prior).unwrap_or(u64::MAX).saturating_mul(16),
   "freshLogicalRoleBindingsEstablished":false,"freshOutcomeEstablished":false,"historicalValuesReused":false,"externalEffectsAuthorized":false});
  stage_prior=json!({"body":body,"digest":sha(&body.to_string())});
 }
 s.total_work=s.total_work.saturating_add(index.work);let mut results=vec![stage_prior];
 // Preserve the incumbent set of independently qualified procedure laws
 // and their renewable qualification frontier. Stage execution reliability
 // is neither a fresh behavioral verdict nor a new executable method.
 let work=work_grant.saturating_sub(index.work);
 let start=if exact{old["actualCompletedModeCount"].as_u64().unwrap_or(0).min(4)as usize}else{0};
 let mut models=if exact{old["actualQualifiedModels"].as_array().cloned().unwrap_or_default()}else{Vec::new()};
 let stalled=exact&&start<4&&old["actualLastAttemptMode"].as_u64()==Some(start as u64)&&old["actualMinimumWorkForNextAttempt"].as_u64().is_some_and(|minimum|minimum>work)&&old["actualLastWorkGrant"].as_u64().is_some_and(|previous|previous>=work);
 let memory_stalled=exact&&old["actualMinimumMemoryBytesForNextAttempt"].as_u64().is_some_and(|minimum|minimum>memory_grant);
 let mut body=if exact{old.clone()}else{json!({"schema":"asterion.control.source-procedural-context-learning-frontier/1","actualOriginalExperienceAndCurrentSourceRevision":revision,"actualQualifiedModels":models,"actualCompletedModeCount":start,"actualAllModesConsidered":start==4,"actualMinimumWorkForNextAttempt":0,"actualMinimumMemoryBytesForNextAttempt":0,"historicalValuesRetained":false,"actualCurrentObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false})};
 // The index already respected its actual physical working allocation.
 // Retain it with the same current source scope and existing deletion path.
 body["actualStageReliabilityRecallIndex"]=json!(index);
 if index.complete&&start<4&&work>0&&!stalled&&!memory_stalled&&!cancel.load(std::sync::atomic::Ordering::Acquire){
  let learned=crate::cognition::goal_workflow_discovery::procedural_context_learning::learn(&histories,&memory,&current_lineage,skills,work,start,cancel);
  s.total_work=s.total_work.saturating_add(learned.work_used);
  let mut proposed=models.clone();proposed.extend(learned.models);
  let required_memory=serde_json::to_vec(&proposed).map_or(u64::MAX,|v|v.len()as u64).saturating_add(super::serialized_extent(&index).unwrap_or(u64::MAX).saturating_mul(8));
  let admitted=required_memory<=memory_grant;
  if admitted{models=proposed;}
  body["actualQualifiedModels"]=json!(models);body["actualCompletedModeCount"]=json!(if admitted{learned.next_mode}else{start});
  body["actualAllModesConsidered"]=json!(admitted&&learned.complete);body["actualLastAttemptMode"]=json!(start);body["actualLastWorkGrant"]=json!(work);
  body["actualLastStructuralLearningWorkUsed"]=json!(learned.work_used);body["actualMinimumWorkForNextAttempt"]=json!(if admitted{learned.minimum_work}else{0});
  body["actualMinimumMemoryBytesForNextAttempt"]=json!(if admitted{0}else{required_memory});
 }
 if !s.discourse.is_object(){s.discourse=json!({});}
 s.discourse[PROCEDURAL_LEARNING]=json!({"body":body,"digest":sha(&body.to_string())});
 results.extend(models);
 let b=&s.discourse[PROCEDURAL_LEARNING]["body"];
 let report=json!({"schema":"asterion.control.procedural-context-learning-qualification-status/1","actualEvidenceAndCurrentScopeRevision":revision,"actualCompletedModeCount":b["actualCompletedModeCount"],"actualAllModesConsidered":b["actualAllModesConsidered"],"actualMinimumWorkForNextAttempt":b["actualMinimumWorkForNextAttempt"],"actualMinimumMemoryBytesForNextAttempt":b["actualMinimumMemoryBytesForNextAttempt"],"actualCurrentObjectiveFulfillmentEstablished":false,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
 results.push(json!({"body":report,"digest":sha(&report.to_string())}));
 json!(results)
}
/// Actual insufficient current retrieval grants do not freeze a prepared
/// objective forever. Revisit only when the retained cursor can advance.
pub(super) fn strategy_recall_can_resume(checks:&Value,grant:&Value)->bool{
 let work=grant["work"].as_u64().or_else(||grant["steps"].as_u64()).unwrap_or(10000);
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 checks.as_array().into_iter().flatten().any(|r|{let b=&r["body"];
  (b["schema"]=="asterion.control.current-native-goal-strategy-proposal/1"&&b["actualCurrentStageReliabilityRecallComplete"]==false&&
  work>=b["actualStageRecallMinimumNextWork"].as_u64().unwrap_or(1)&&memory>=b["actualStageRecallMinimumMemoryBytes"].as_u64().unwrap_or(0))||
  (b["schema"]=="asterion.control.procedural-context-learning-qualification-status/1"&&b["actualAllModesConsidered"]==false&&work>0&&
  work>=b["actualMinimumWorkForNextAttempt"].as_u64().unwrap_or(1)&&memory>=b["actualMinimumMemoryBytesForNextAttempt"].as_u64().unwrap_or(0))})
}
/// Retain a different record type from ordinary execution ordering profiles.
/// Verify a supplied study by actually replaying native relation induction over
/// the exact currently admitted source observations, not a result assertion.
pub(super) fn retain_principle_study(s:&mut Interaction,study:&Value,_observations:&Value,c:&AtomicBool)->R<Value>{
 let b=&study["body"];let cap=&study["portablePrincipleCapsule"];
 if b["schema"]!="asterion.control.source-relational-principle-evidence/1"||study["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||b["externalEffectsAuthorized"]!=false||cap["body"]["schema"]!="asterion.control.portable-observed-principle-capsule/1"||cap["digest"].as_str()!=Some(sha(&cap["body"].to_string()).as_str()){
  return Err("E_INTEGRITY: original native principle study and capsule required".into());}
 let ids=|key:&str|->R<BTreeSet<String>>{let rows=b[key].as_array().ok_or("E_SCOPE: original principle partition")?;let set=rows.iter().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if set.len()!=rows.len(){return Err("E_SCOPE: duplicate or invalid source id".into());}Ok(set)};
 let fit=ids("fitSourceIds")?;let heldout=ids("independentEvaluationSourceIds")?;
 if fit.len()<2||heldout.is_empty()||!fit.is_disjoint(&heldout)||fit.len()+heldout.len()>32{return Err("E_SCOPE: separately selected principle fit and evaluation sources".into());}
 let(observations,scopes)=autonomous_goal_dialogue::actual_original_observations(s)?;
 let roots=fit.union(&heldout).cloned().collect::<BTreeSet<_>>();let mut hashes=BTreeSet::new();let mut pins=Vec::new();
 for id in &roots{
  let row=observations.as_array().into_iter().flatten().find(|row|row["sourceId"]==id.as_str()).ok_or("E_SCOPE: original principle source no longer admitted")?;
  let raw=row["sourceJson"].as_str().ok_or("E_SCOPE: original principle source bytes")?;let pin=sha(raw);
  if row["sourceSha256"]!=pin||row["originalSourceSelected"]!=true||row["externalEffectsAuthorized"]!=false||row["providerReportedOnly"]==true||row["sourceKind"]=="reviewed-partner-outcome-observation"||!hashes.insert(pin.clone())||
   !scopes.as_array().into_iter().flatten().any(|scope|scope["sourceId"]==id.as_str()&&scope["scopeDigest"]==row["sourceScopeDigest"]&&scope["ownerSelected"]==true&&scope["externalEffectsAuthorized"]==false){return Err("E_SCOPE: original principle selected extent, identity or independence changed".into());}
  pins.push(json!({"sourceId":id,"sourceSha256":pin,"sourceScopeDigest":row["sourceScopeDigest"],"originalIndependentWitnessSha256s":row["originalIndependentWitnessSha256s"]}));
 }
 let actual=crate::cognition::goal_learning_cycle::study_experience_principles(&json!({"sourceObservations":observations}),&fit,&heldout,c)?;
 if actual["digest"]!=study["digest"]||(actual["portablePrincipleCapsule"]!=*cap&&actual["preConsolidationCapsuleDigest"]!=cap["digest"]){return Err("E_INTEGRITY: independent native principle study replay differed".into());}
 let original_cap_digest=cap["digest"].clone();let cap=&actual["portablePrincipleCapsule"];
 if cap["body"]["rules"].as_array().is_none_or(Vec::is_empty){return Ok(json!({"state":"no-transferable-principle-observed"}));}
 let body=json!({"schema":"asterion.control.retained-original-principle-study-profile/1","actualSourceStudyDigest":study["digest"],"reviewedOriginalPortableCapsuleDigest":original_cap_digest,"portablePrincipleCapsule":cap,"originalSourcePins":pins,"sourceDependencies":roots,"actualNativeStudyReplayed":true,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
 let sealed=json!({"body":body,"digest":sha(&body.to_string())});if !s.discourse.is_object(){s.discourse=json!({});}
 let mut history=s.discourse[PRINCIPLES].as_array().cloned().unwrap_or_default();history.retain(|r|r["digest"]!=sealed["digest"]);history.push(sealed.clone());if history.len()>8{history.drain(0..history.len()-8);}s.discourse[PRINCIPLES]=json!(history);Ok(sealed)
}
/// Explicitly selected settled Work supplies exact original study observations
/// in a bounded reviewed attachment. Re-run induction locally and retain only
/// its compact rule capsule, with the Work lease as a revocation dependency.
pub(super) fn ingest_reviewed_principle_attachments(s:&mut Interaction,c:&AtomicBool)->R<Value>{
 let attachments=s.evidence.reviewed_work_principle_attachments()?;let mut added=Vec::new();
 for a in attachments{let scope=&a["studyPartitions"];let cap=&a["portablePrincipleCapsule"];
  if s.discourse[PRINCIPLES].as_array().into_iter().flatten().any(|r|r["body"]["originalReviewedWorkRoot"]==a["sourceRoot"]&&(r["body"]["portablePrincipleCapsule"]["digest"]==cap["digest"]||r["body"]["reviewedOriginalPortableCapsuleDigest"]==cap["digest"])&&r["digest"].as_str()==Some(sha(&r["body"].to_string()).as_str())){continue;}
  let ids=|key:&str|->R<BTreeSet<String>>{let rows=scope[key].as_array().ok_or("E_SCOPE: reviewed principle partition")?;let set=rows.iter().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if set.len()!=rows.len(){return Err("E_SCOPE: invalid reviewed partition source id".into());}Ok(set)};
  let fit=ids("fitSourceIds")?;let heldout=ids("wholeGoalEvaluationSourceIds")?;if fit.len()<2||heldout.is_empty()||!fit.is_disjoint(&heldout)||fit.len()+heldout.len()>32{return Err("E_SCOPE: reviewed principle fit/holdout partition changed".into());}
  let roots=fit.union(&heldout).cloned().collect::<BTreeSet<_>>();let rows=a["sourceObservations"].as_array().filter(|v|v.len()==roots.len()).ok_or("E_SCOPE: exact reviewed study observations")?;
  let scopes=a["sourceScopes"].as_array().filter(|v|v.len()==roots.len()).ok_or("E_SCOPE: exact reviewed study source scopes")?;let mut pins=Vec::new();let mut unique=BTreeSet::new();let mut witnesses=BTreeMap::<String,bool>::new();let mut seen=BTreeSet::new();
  for row in rows{let id=row["sourceId"].as_str().filter(|id|roots.contains(*id)).ok_or("E_SCOPE: reviewed principle source outside studied role")?;
   let raw=row["sourceJson"].as_str().ok_or("E_SCOPE: original observed study bytes required")?;let pin=sha(raw);if !seen.insert(id.to_owned())||!unique.insert(pin.clone())||row["sourceSha256"]!=pin||row["externalEffectsAuthorized"]!=false||row["originalSourceSelected"]!=true||row["providerReportedOnly"]==true||row["sourceKind"]=="reviewed-partner-outcome-observation"||
    !scopes.iter().any(|scope|scope["sourceId"]==id&&scope["scopeDigest"]==row["sourceScopeDigest"]&&scope["ownerSelected"]==true&&scope["externalEffectsAuthorized"]==false){return Err("E_SCOPE: reviewed original study source identity or independence changed".into());}
   for witness in std::iter::once(pin.as_str()).chain(row["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str)){
    if witness.len()!=64||!witness.bytes().all(|b|b.is_ascii_hexdigit())||witnesses.insert(witness.to_owned(),fit.contains(id)).is_some_and(|prior|prior!=fit.contains(id)){return Err("E_SCOPE: reviewed principle independent witness crosses partitions".into());}}
   pins.push(json!({"sourceId":id,"sourceSha256":pin,"sourceScopeDigest":row["sourceScopeDigest"],"originalIndependentWitnessSha256s":row["originalIndependentWitnessSha256s"]}));
  }
  let actual=crate::cognition::goal_learning_cycle::study_experience_principles(&json!({"sourceObservations":rows}),&fit,&heldout,c)?;
  if actual["digest"]!=a["originalStudyDigest"]||(actual["portablePrincipleCapsule"]!=*cap&&actual["preConsolidationCapsuleDigest"]!=cap["digest"]){return Err("E_INTEGRITY: reviewed Work principle native replay differed".into());}
  let original_cap_digest=cap["digest"].clone();let cap=&actual["portablePrincipleCapsule"];
  if cap["body"]["rules"].as_array().is_none_or(Vec::is_empty){continue;}
  let dependencies=BTreeSet::from([a["sourceRoot"].as_str().ok_or("E_SCOPE: reviewed Work root")?.to_owned()]);
  let body=json!({"schema":"asterion.control.retained-original-principle-study-profile/1","actualSourceStudyDigest":a["originalStudyDigest"],"originalReviewedWorkRoot":a["sourceRoot"],"originalReviewedWorkResultDigest":a["resultDigest"],"reviewedOriginalPortableCapsuleDigest":original_cap_digest,"portablePrincipleCapsule":cap,"originalSourcePins":pins,"originalStudyTransitiveSourceDependencies":a["sourceDependencies"],"sourceDependencies":dependencies,"actualNativeStudyReplayed":true,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
  let sealed=json!({"body":body,"digest":sha(&body.to_string())});if !s.discourse.is_object(){s.discourse=json!({});}let mut history=s.discourse[PRINCIPLES].as_array().cloned().unwrap_or_default();history.retain(|p|p["digest"]!=sealed["digest"]);history.push(sealed.clone());if history.len()>8{history.drain(0..history.len()-8);}s.discourse[PRINCIPLES]=json!(history);added.push(sealed["digest"].clone());
 }Ok(json!(added))
}
/// Record only fresh witnessed support/contradiction counts for each rule;
/// don't overwrite the original qualified study or use its outcomes as defaults.
/// Repeated review of identical content is one witness, not repeated learning.
pub(super) fn record_principle_outcomes(s:&mut Interaction,priors:&Value,current:&Value,grant:&Value,cancel:&AtomicBool)->R<Value>{
 let mut history=s.discourse[CREDIBILITY].as_array().cloned().unwrap_or_default();let mut added=Vec::new();
 for p in priors.as_array().into_iter().flatten(){let b=&p["body"];if p["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||b["schema"]!="asterion.control.current-goal-principle-planning-profile/1"||b["externalEffectsAuthorized"]!=false{continue;}
  let Some(profile)=s.discourse[PRINCIPLES].as_array().into_iter().flatten().find(|r|r["digest"]==b["retainedOriginalStudyProfileDigest"])else{continue;};let original=&profile["body"];
  let checks=&b["currentPrinciplePlanningChecks"];if checks["digest"].as_str()!=Some(sha(&checks["body"].to_string()).as_str())||checks["body"]["originalCapsuleDigest"]!=original["portablePrincipleCapsule"]["digest"]{continue;}
  let old=original["originalSourcePins"].as_array().into_iter().flatten().flat_map(|x|std::iter::once(x["sourceSha256"].as_str()).flatten().chain(x["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str))).collect::<BTreeSet<_>>();
  for check in checks["body"]["currentRoleChecks"].as_array().into_iter().flatten(){let rule=&check["ruleDigest"];if !original["portablePrincipleCapsule"]["body"]["rules"].as_array().into_iter().flatten().any(|r|r["digest"]==*rule){continue;}
   for e in check["currentRelationAssessments"].as_array().into_iter().flatten(){let status=e["state"].as_str().unwrap_or("");if !matches!(status,"supported-on-current-observations"|"contradicted-on-current-observations"){continue;}let evidence=&e["actualCurrentObservationRelationAssessment"];
    let Some(row)=current.as_array().into_iter().flatten().find(|r|r["sourceId"]==evidence["sourceId"]&&r["sourceSha256"]==evidence["sourceSha256"]&&r["sourceScopeDigest"]==evidence["sourceScopeDigest"]&&r["originalSourceSelected"]==true&&r["externalEffectsAuthorized"]==false&&r["providerReportedOnly"]!=true)else{continue;};
    let Some(raw)=row["sourceJson"].as_str()else{continue;};let pin=sha(raw);if row["sourceSha256"]!=pin||old.contains(pin.as_str()){continue;}
    let witnesses=std::iter::once(pin.clone()).chain(row["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect::<BTreeSet<_>>();if witnesses.iter().any(|w|old.contains(w.as_str())){continue;}
    // Any shared upstream witness with an already assessed source does not
    // count twice, even if the derived observation uses a new presentation.
    if let Some(i)=history.iter().position(|r|r["body"]["ruleDigest"]==*rule&&r["body"]["currentIndependentWitnessPins"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|p|witnesses.contains(p))){
     // Existing exact current evidence predating the richer scope feature
     // extractor can be upgraded without counting a second observation.
     let prior=&history[i];let b=&prior["body"];if b["schema"]=="asterion.control.actual-current-principle-credibility-witness/1"&&prior["digest"].as_str()==Some(sha(&b.to_string()).as_str())&&b["scopeConsolidationInputFeatures"].is_null()&&b["currentSourceId"]==row["sourceId"]&&b["currentSourceSha256"]==pin&&b["currentSourceScopeDigest"]==row["sourceScopeDigest"]&&b["currentObservationAssessmentDigest"]==sha(&evidence.to_string())&&b["state"]==status{
      let(features,domain)=scope_consolidation::describe(row,evidence);if features.is_object(){let mut upgraded=b.clone();upgraded["scopeConsolidationInputFeatures"]=features;upgraded["scopeConsolidationSourceDomain"]=json!(domain);let sealed=json!({"body":upgraded,"digest":sha(&upgraded.to_string())});added.push(sealed["digest"].clone());history[i]=sealed;}
     }continue;
    }
    let mut dependencies=original["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let Some(id)=row["sourceId"].as_str()else{continue;};dependencies.insert(id.into());
    let (scope_features,scope_domain)=scope_consolidation::describe(row,evidence);
    let body=json!({"schema":"asterion.control.actual-current-principle-credibility-witness/1","ruleDigest":rule,"portablePrincipleCapsuleDigest":original["portablePrincipleCapsule"]["digest"],"sourceDependencies":dependencies,"currentSourceId":id,"currentSourceSha256":pin,"currentSourceScopeDigest":row["sourceScopeDigest"],"currentIndependentWitnessPins":witnesses,"currentObservationAssessmentDigest":sha(&evidence.to_string()),"valueFreeContextDescriptors":concept_revision::descriptors(row,evidence),"scopeConsolidationInputFeatures":scope_features,"scopeConsolidationSourceDomain":scope_domain,"state":status,"historicalValuesRetained":false,"externalEffectsAuthorized":false});let sealed=json!({"body":body,"digest":sha(&body.to_string())});added.push(sealed["digest"].clone());history.push(sealed);
   }
  }
 }
 let changed=history.iter().filter(|r|added.contains(&r["digest"])).filter_map(|r|r["body"]["ruleDigest"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 let rules=s.discourse[PRINCIPLES].as_array().into_iter().flatten().flat_map(|p|p["body"]["portablePrincipleCapsule"]["body"]["rules"].as_array().into_iter().flatten()).filter(|r|r["digest"].as_str().is_some_and(|id|changed.contains(id))||scope_consolidation::pending(&history,r)).filter_map(|r|Some((r["digest"].as_str()?.to_owned(),r.clone()))).collect::<BTreeMap<_,_>>().into_values().collect::<Vec<_>>();
 let mut work=grant["work"].as_u64().unwrap_or(0).min(grant["steps"].as_u64().unwrap_or(u64::MAX))/4;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/8;let count=rules.len();
 for (i,rule) in rules.into_iter().enumerate(){let share=if work==0{0}else{(work/(count-i).max(1)as u64).max(1)};let (record,used)=scope_consolidation::refresh(&mut history,&rule,share,memory,cancel)?;work=work.saturating_sub(used);s.total_work=s.total_work.saturating_add(used);if let Some(record)=record{added.push(record["digest"].clone());}}
 if !added.is_empty(){scope_consolidation::trim(&mut history,512);if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[CREDIBILITY]=json!(history);}
 Ok(json!(added))
}
fn credibility(s:&Interaction,cap:&Value)->Value{
 let mut out=Vec::new();for rule in cap["body"]["rules"].as_array().into_iter().flatten(){let mut supported=0usize;let mut contradicted=0usize;let mut witnesses=Vec::new();
  for row in s.discourse[CREDIBILITY].as_array().into_iter().flatten(){let b=&row["body"];if b["schema"]!="asterion.control.actual-current-principle-credibility-witness/1"||row["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||b["ruleDigest"]!=rule["digest"]||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false{continue;}
   if b["state"]=="supported-on-current-observations"{supported+=1;witnesses.push(b);}else if b["state"]=="contradicted-on-current-observations"{contradicted+=1;witnesses.push(b);}}
  out.push(json!({"ruleDigest":rule["digest"],"additionalIndependentSupportingSources":supported,"additionalIndependentContradictingSources":contradicted,"candidateConceptScopeRevision":if contradicted>0{concept_revision::propose(&witnesses)}else{Value::Null},"selectivelyConsolidatedApplicabilityBoundary":scope_consolidation::latest(s.discourse[CREDIBILITY].as_array().map(Vec::as_slice).unwrap_or(&[]),rule),"state":if contradicted>0{"contested-requires-revision-or-narrower-scope"}else if supported>0{"additional-source-support-observed"}else{"original-study-only"},"universalGeneralizationEstablished":false}));}
 json!(out)
}
/// A retained profile proposes new checks against current original evidence.
/// Historical examples are never default values or authorization, and an
/// unresolved graph mapping cannot become a native goal execution receipt.
pub(super) fn principle_planning_priors(s:&Interaction,current:&Value,c:&AtomicBool)->R<Value>{
 let roots=current.as_array().into_iter().flatten().filter(|r|r["originalSourceSelected"]==true&&r["externalEffectsAuthorized"]==false).filter_map(|r|r["sourceId"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 if roots.is_empty(){return Ok(json!([]));}
 let mut out=Vec::new();
 for profile in s.discourse[PRINCIPLES].as_array().into_iter().flatten().rev().take(8){let b=&profile["body"];
  if profile["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||b["schema"]!="asterion.control.retained-original-principle-study-profile/1"||b["actualNativeStudyReplayed"]!=true||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false{continue;}
  let historical=b["originalSourcePins"].as_array().into_iter().flatten().flat_map(|x|std::iter::once(x["sourceSha256"].as_str()).flatten().chain(x["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str))).collect::<BTreeSet<_>>();
  let eligible=current.as_array().into_iter().flatten().filter(|row|row["sourceSha256"].as_str().is_some_and(|x|!historical.contains(x))&&row["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).all(|x|!historical.contains(x))).cloned().collect::<Vec<_>>();
  let mut result=crate::cognition::goal_learning_cycle::apply_principle_capsule(&b["portablePrincipleCapsule"],&json!({"sourceObservations":eligible}),&roots,c)?;
  let current=json!(eligible);let history=s.discourse[CREDIBILITY].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut augmented=false;
  for check in result["body"]["currentRoleChecks"].as_array_mut().into_iter().flatten(){let Some(rule)=b["portablePrincipleCapsule"]["body"]["rules"].as_array().into_iter().flatten().find(|r|r["digest"]==check["ruleDigest"])else{continue;};
   let guard=scope_consolidation::current(history,rule,check,&current);if !guard.is_null(){check["sourceDisjointApplicabilityBoundary"]=guard;augmented=true;}}
  if augmented{result["digest"]=json!(sha(&result["body"].to_string()));}
  if result["body"]["currentRoleChecks"].as_array().is_some_and(|a|a.iter().any(|r|r["state"]!="current-structural-observation-needed")){
   let body=json!({"schema":"asterion.control.current-goal-principle-planning-profile/1","retainedOriginalStudyProfileDigest":profile["digest"],"currentPrinciplePlanningChecks":result,"retainedPrincipleCredibility":credibility(s,&b["portablePrincipleCapsule"]),"freshOutcomeEstablished":false,"externalEffectsAuthorized":false});out.push(json!({"body":body,"digest":sha(&body.to_string())}));}
 }
 Ok(json!(out))
}
/// Apply newly evolved or withdrawn scope qualification to the exact
/// already observed native relation report; never repeat source analysis
/// merely because the same turn produced a new independent contradiction.
pub(super) fn rebind_current_principle_scopes(s:&Interaction,profiles:&mut Value,current:&Value)->R<()>{
 let history=s.discourse[CREDIBILITY].as_array().map(Vec::as_slice).unwrap_or(&[]);
 for profile in profiles.as_array_mut().into_iter().flatten(){let body=&profile["body"];if profile["digest"].as_str()!=Some(sha(&body.to_string()).as_str())||body["schema"]!="asterion.control.current-goal-principle-planning-profile/1"||body["externalEffectsAuthorized"]!=false{continue;}let Some(original)=s.discourse[PRINCIPLES].as_array().into_iter().flatten().find(|r|r["digest"]==body["retainedOriginalStudyProfileDigest"])else{continue;};let cap=&original["body"]["portablePrincipleCapsule"];let mut result=body["currentPrinciplePlanningChecks"].clone();if result["digest"].as_str()!=Some(sha(&result["body"].to_string()).as_str())||result["body"]["originalCapsuleDigest"]!=cap["digest"]{continue;}
  for check in result["body"]["currentRoleChecks"].as_array_mut().into_iter().flatten(){let Some(rule)=cap["body"]["rules"].as_array().into_iter().flatten().find(|r|r["digest"]==check["ruleDigest"])else{continue;};let guard=scope_consolidation::current(history,rule,check,current);if guard.is_null(){if let Some(o)=check.as_object_mut(){o.remove("sourceDisjointApplicabilityBoundary");}}else{check["sourceDisjointApplicabilityBoundary"]=guard;}}
  result["digest"]=json!(sha(&result["body"].to_string()));profile["body"]["currentPrinciplePlanningChecks"]=result;profile["body"]["retainedPrincipleCredibility"]=credibility(s,cap);profile["digest"]=json!(sha(&profile["body"].to_string()));
 }Ok(())
}
pub(super) fn remember_causal_competence_gap(s:&mut Interaction,result:&Value,original_sources:&Value,source_roots:&Value)->R<Value>{
 let Some(record)=crate::cognition::experience_kernel::causal_gap_record(result,&s.text,original_sources,source_roots)else{return Ok(Value::Null);};let mut history=s.discourse[CREDIBILITY].as_array().cloned().unwrap_or_default();if !history.iter().any(|r|r["digest"]==record["digest"]){history.push(record.clone());scope_consolidation::trim(&mut history,512);if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[CREDIBILITY]=json!(history);}Ok(record)
}
/// Retain value-free acquisition obligations at actual accepted semantic
/// admission, not when a later goal happens to use matching words.
pub(super) fn retain_current_accepted_meaning(s:&mut Interaction)->R<Value>{
 let accepted=super::meaning_context::accepted_context_projection(s)?;
 let meaning=crate::cognition::experience_acquisition::project_accepted(&accepted,&s.text);
 if !meaning.is_null(){let mut records=s.discourse[CREDIBILITY].as_array().cloned().unwrap_or_default();records.retain(|r|!(r["body"]["schema"]==meaning["body"]["schema"]&&r["body"]["originalObjectiveDigest"]==meaning["body"]["originalObjectiveDigest"]&&r["body"]["actualOriginalOwnerSource"]==meaning["body"]["actualOriginalOwnerSource"]));records.push(meaning.clone());scope_consolidation::trim(&mut records,512);if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[CREDIBILITY]=json!(records);}
 Ok(meaning)
}
pub(super) fn unified_experience(s:&mut Interaction,objective:&str,root:&str,observations:&Value,skills:&Value,principle_checks:&Value,c:&AtomicBool)->R<Value>{
 let mut meaning=retain_current_accepted_meaning(s)?;
 if meaning.is_null()&&!s.meaning.is_null(){if super::meaning_context::admit(s)?{meaning=retain_current_accepted_meaning(s)?;}}
 if !crate::cognition::experience_acquisition::valid_projection(&meaning,objective)||meaning["body"]["actualOriginalOwnerSource"]!=root{meaning=s.discourse[CREDIBILITY].as_array().into_iter().flatten().rev().find(|r|crate::cognition::experience_acquisition::valid_projection(r,objective)&&r["body"]["actualOriginalOwnerSource"]==root).cloned().unwrap_or(Value::Null);}
 let history=s.discourse[CREDIBILITY].as_array().map(Vec::as_slice).unwrap_or(&[]);let outcome_ledger=history.iter().filter(|r|r["body"]["schema"]=="asterion.control.unified-native-experience-outcome/1").cloned().chain(s.project_competence_catalog["descriptors"].as_array().into_iter().flatten().filter_map(|r|r.get("unifiedExperienceOutcome").cloned())).collect::<Vec<_>>();
 let gaps=history.iter().filter(|r|r["body"]["schema"]=="asterion.control.actual-native-unfulfilled-competence-observation/1").cloned().collect::<Vec<_>>();
 let q=json!({"objective":objective,"sourceObservations":observations,"skills":skills,"liveProjectCompetenceCatalog":s.project_competence_catalog,"currentPrincipleChecks":principle_checks,"actualNativeStrategyWitnesses":s.discourse[STRATEGY_WITNESSES],"actualExperienceOutcomeLedger":outcome_ledger,"actualCausalGapLedger":gaps,"acceptedMeaningExperienceProjection":meaning,"actualContinualExperienceMemory":super::continual_memory::snapshot(s)});
 let graph=crate::cognition::experience_kernel::build(&q,c)?;Ok(crate::cognition::experience_kernel::planning_view(&graph))
}
pub(super) fn conditional_scope_allows(check:&Value,source:&Value)->bool{
 let direct=check["currentRelationAssessments"].as_array().into_iter().flatten().find(|r|{let e=&r["actualCurrentObservationRelationAssessment"];e["sourceId"]==source["sourceId"]&&e["sourceSha256"]==source["sourceSha256"]&&e["sourceScopeDigest"]==source["sourceScopeDigest"]});
 if direct.is_some_and(|r|r["state"]=="contradicted-on-current-observations"){return false;}
 if direct.is_some_and(|r|r["state"]=="supported-on-current-observations"){return true;} // observed local support is not erased by a stale scope guard
 let boundary=&check["sourceDisjointApplicabilityBoundary"];if boundary.is_null(){return true;}
 boundary["currentSourceScopeDecisions"].as_array().into_iter().flatten().any(|r|r["sourceId"]==source["sourceId"]&&r["sourceSha256"]==source["sourceSha256"]&&r["sourceScopeDigest"]==source["sourceScopeDigest"]&&r["state"]=="inside-independently-qualified-applicability"&&r["actualCurrentSourceExcludedFromGuardQualification"]==true&&r["guardDoesNotEstablishCurrentOutcome"]==true)
}
pub(super) fn conditional_scope_provenance(check:&Value,source:&Value)->Value{
 if check["currentRelationAssessments"].as_array().into_iter().flatten().any(|r|{let e=&r["actualCurrentObservationRelationAssessment"];r["state"]=="supported-on-current-observations"&&e["sourceId"]==source["sourceId"]&&e["sourceSha256"]==source["sourceSha256"]&&e["sourceScopeDigest"]==source["sourceScopeDigest"]}){return Value::Null;}
 check["sourceDisjointApplicabilityBoundary"]["currentSourceScopeDecisions"].as_array().into_iter().flatten().find(|r|r["sourceId"]==source["sourceId"]&&r["sourceSha256"]==source["sourceSha256"]&&r["sourceScopeDigest"]==source["sourceScopeDigest"]&&r["state"]=="inside-independently-qualified-applicability").cloned().unwrap_or(Value::Null)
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
  if current_hashes.is_empty()||historical.is_empty()||!current_hashes.is_disjoint(&historical){continue;}
  let role=words(b["selectedOutputRole"].as_str().unwrap_or(""));
  if intent.is_disjoint(&role){continue;}
  if b["actualGraphCapabilityDigests"].as_array().into_iter().flatten().filter_map(Value::as_str).all(|d|skill_digests.contains(d)){
   out.push(p.clone());
  }else if let Some(mapped)=structural_transfer(p,skills){out.push(mapped);}

 }
 json!(out)
}

/// A source-independent principle is the typed dependency relationship, not
/// an old answer or an old implementation identity. Substitute only uniquely
/// corresponding complete contracts. This is a search-order hypothesis; the
/// planner still binds fresh observations and executes the current capsules.
fn structural_transfer(profile:&Value,skills:&Value)->Option<Value>{
 let b=&profile["body"];
 let contracts=b["actualCapabilityContracts"].as_array()?;
 let graph=b["actualGraphCapabilityDigests"].as_array()?;
 if graph.is_empty()||contracts.len()!=graph.len(){return None;}
 let mut mapping=BTreeMap::<String,String>::new();let mut used=BTreeSet::new();
 for old in graph{
  let old=old.as_str()?;
  let contract=contracts.iter().find(|c|c["capabilityDigest"]==old)?;
  // Null/unspecified contracts do not establish structural correspondence.
  if !contract["externalInputShape"].is_object()||!contract["outputShape"].is_object(){return None;}
  let matches=skills.as_object()?.values().filter(|c|
   c["body"]["externalInputShape"]==contract["externalInputShape"]&&
   c["body"]["outputShape"]==contract["outputShape"])
   .filter_map(|c|c["digest"].as_str()).collect::<BTreeSet<_>>();
  // Never pick an implementation by iteration order when several share IO.
  let next=if matches.contains(old){old}else if matches.len()==1{*matches.first()?}else{return None;};
  if !used.insert(next.to_owned()){return None;}
  mapping.insert(old.to_owned(),next.to_owned());
 }
 if mapping.iter().all(|(a,b)|a==b){return None;}
 let mut transferred=b.clone();
 transferred["structuralTransferBasis"]=json!({"originalActualExecutionProfileDigest":profile["digest"],
  "completeTypedContractSubstitution":mapping,"freshOutcomeEstablished":false,
  "roleGraphIsSearchHypothesisOnly":true,"historicalValuesReused":false});
 let remap=|v:&Value|mapping.get(v.as_str()?).cloned().map(Value::String);
 transferred["selectedCapabilityDigest"]=remap(&b["selectedCapabilityDigest"])?;
 transferred["actualGraphCapabilityDigests"]=json!(used);
 for edge in transferred["typedGoalDependencyRoles"].as_array_mut()?{
  edge["producerCapabilityDigest"]=remap(&edge["producerCapabilityDigest"])?;
  edge["consumerCapabilityDigest"]=remap(&edge["consumerCapabilityDigest"])?;
 }
 // Retain original evidence separately rather than claiming that the newly
 // substituted graph has already executed successfully.
 transferred["originalObservedCapabilityContracts"]=b["actualCapabilityContracts"].clone();
 transferred["actualCapabilityContracts"]=json!(contracts.iter().map(|c|{
  let mut c=c.clone();if let Some(d)=remap(&c["capabilityDigest"]){c["capabilityDigest"]=d;}c
 }).collect::<Vec<_>>());
 Some(json!({"digest":sha(&transferred.to_string()),"body":transferred}))
}

#[cfg(test)]
mod structural_tests{
 use super::*;
 fn capsule(d:&str)->Value{json!({"digest":d,"body":{"externalInputShape":{"kind":"object","fields":{"observations":{"kind":"array","item":{"kind":"number"}}}},"outputShape":{"kind":"number"}}})}
 fn profile()->Value{let c=capsule("old");json!({"digest":"original","body":{"actualGraphCapabilityDigests":["old"],"selectedCapabilityDigest":"old","typedGoalDependencyRoles":[],"actualCapabilityContracts":[{"capabilityDigest":"old","externalInputShape":c["body"]["externalInputShape"],"outputShape":c["body"]["outputShape"]}]}})}
 #[test]fn transfers_unique_contract_not_values(){let p=structural_transfer(&profile(),&json!({"fresh":capsule("new")})).unwrap();assert_eq!(p["body"]["selectedCapabilityDigest"],"new");assert_eq!(p["body"]["structuralTransferBasis"]["freshOutcomeEstablished"],false);assert_eq!(p["digest"],sha(&p["body"].to_string()));}
 #[test]fn ambiguity_is_not_learning(){assert!(structural_transfer(&profile(),&json!({"a":capsule("new"),"b":capsule("other")})).is_none());}
 #[test]fn changed_contract_is_not_correspondence(){let mut c=capsule("new");c["body"]["outputShape"]=json!({"kind":"string"});assert!(structural_transfer(&profile(),&json!({"fresh":c})).is_none());}
 #[test]fn anonymous_strategy_shapes_abstract_renamed_mechanisms(){let a=json!({"kind":"record","fields":{"observations":{"kind":"array","item":{"kind":"number"}},"reference":{"kind":"string","optional":true}}});let z=json!({"kind":"record","fields":{"tokens":{"kind":"array","item":{"kind":"number"}},"identity":{"kind":"string","optional":true}}});assert_eq!(anonymous_shape(&a,0),anonymous_shape(&z,0));let mut changed=z;changed["fields"]["identity"]["optional"]=json!(false);assert_ne!(anonymous_shape(&a,0),anonymous_shape(&changed,0));}

}
