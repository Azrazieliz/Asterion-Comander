//! Ordinary actual execution can improve future native task search without
//! converting previous values or a producer's success claim into a new
//! answer. Profiles retain exact source/skill/receipt identities and only
//! typed goal/dataflow roles, never inputs or outputs.
use super::*;
type R<T>=Result<T,String>;
const KEY:&str="sourceGoalExecutionProfiles";
const PRINCIPLES:&str="sourceRelationalPrincipleProfiles";
const CREDIBILITY:&str="sourceRelationalPrincipleCredibility";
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
 let available=project_competence_dialogue::skills(s);
 let contracts=available.as_object().into_iter().flatten().filter(|(_,capsule)|ids.values().any(|d|capsule["digest"].as_str()==Some(*d))).map(|(_,capsule)|json!({"capabilityDigest":capsule["digest"],"externalInputShape":capsule["body"]["externalInputShape"],"outputShape":capsule["body"]["outputShape"]})).collect::<Vec<_>>();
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
  "actualGraphCapabilityDigests":ids.values().copied().collect::<BTreeSet<_>>(),"typedGoalDependencyRoles":links,"actualCapabilityContracts":contracts,"originalSourceContentPins":original_pins,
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
 s.discourse[KEY].as_array().into_iter().flatten().chain(s.discourse[PRINCIPLES].as_array().into_iter().flatten()).chain(s.discourse[CREDIBILITY].as_array().into_iter().flatten()).flat_map(|p|p["body"]["sourceDependencies"].as_array().into_iter().flatten()).filter_map(Value::as_str)
}
pub(super) fn retract(s:&mut Interaction,removed:&BTreeSet<String>){
 for key in [KEY,PRINCIPLES,CREDIBILITY]{if let Some(history)=s.discourse[key].as_array_mut(){
  history.retain(|p|!p["body"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|r|removed.contains(r)));
 }}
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
 if actual["digest"]!=study["digest"]||actual["portablePrincipleCapsule"]!=*cap{return Err("E_INTEGRITY: independent native principle study replay differed".into());}
 if cap["body"]["rules"].as_array().is_none_or(Vec::is_empty){return Ok(json!({"state":"no-transferable-principle-observed"}));}
 let body=json!({"schema":"asterion.control.retained-original-principle-study-profile/1","actualSourceStudyDigest":study["digest"],"portablePrincipleCapsule":cap,"originalSourcePins":pins,"sourceDependencies":roots,"actualNativeStudyReplayed":true,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
 let sealed=json!({"body":body,"digest":sha(&body.to_string())});if !s.discourse.is_object(){s.discourse=json!({});}
 let mut history=s.discourse[PRINCIPLES].as_array().cloned().unwrap_or_default();history.retain(|r|r["digest"]!=sealed["digest"]);history.push(sealed.clone());if history.len()>8{history.drain(0..history.len()-8);}s.discourse[PRINCIPLES]=json!(history);Ok(sealed)
}
/// Explicitly selected settled Work supplies exact original study observations
/// in a bounded reviewed attachment. Re-run induction locally and retain only
/// its compact rule capsule, with the Work lease as a revocation dependency.
pub(super) fn ingest_reviewed_principle_attachments(s:&mut Interaction,c:&AtomicBool)->R<Value>{
 let attachments=s.evidence.reviewed_work_principle_attachments()?;let mut added=Vec::new();
 for a in attachments{let scope=&a["studyPartitions"];let cap=&a["portablePrincipleCapsule"];
  if s.discourse[PRINCIPLES].as_array().into_iter().flatten().any(|r|r["body"]["originalReviewedWorkRoot"]==a["sourceRoot"]&&r["body"]["portablePrincipleCapsule"]["digest"]==cap["digest"]&&r["digest"].as_str()==Some(sha(&r["body"].to_string()).as_str())){continue;}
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
  if actual["digest"]!=a["originalStudyDigest"]||actual["portablePrincipleCapsule"]!=*cap{return Err("E_INTEGRITY: reviewed Work principle native replay differed".into());}
  if cap["body"]["rules"].as_array().is_none_or(Vec::is_empty){continue;}
  let dependencies=BTreeSet::from([a["sourceRoot"].as_str().ok_or("E_SCOPE: reviewed Work root")?.to_owned()]);
  let body=json!({"schema":"asterion.control.retained-original-principle-study-profile/1","actualSourceStudyDigest":a["originalStudyDigest"],"originalReviewedWorkRoot":a["sourceRoot"],"originalReviewedWorkResultDigest":a["resultDigest"],"portablePrincipleCapsule":cap,"originalSourcePins":pins,"originalStudyTransitiveSourceDependencies":a["sourceDependencies"],"sourceDependencies":dependencies,"actualNativeStudyReplayed":true,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
  let sealed=json!({"body":body,"digest":sha(&body.to_string())});if !s.discourse.is_object(){s.discourse=json!({});}let mut history=s.discourse[PRINCIPLES].as_array().cloned().unwrap_or_default();history.retain(|p|p["digest"]!=sealed["digest"]);history.push(sealed.clone());if history.len()>8{history.drain(0..history.len()-8);}s.discourse[PRINCIPLES]=json!(history);added.push(sealed["digest"].clone());
 }Ok(json!(added))
}
/// Record only fresh witnessed support/contradiction counts for each rule;
/// don't overwrite the original qualified study or use its outcomes as defaults.
/// Repeated review of identical content is one witness, not repeated learning.
pub(super) fn record_principle_outcomes(s:&mut Interaction,priors:&Value,current:&Value)->R<Value>{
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
    if history.iter().any(|r|r["body"]["ruleDigest"]==*rule&&r["body"]["currentIndependentWitnessPins"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|p|witnesses.contains(p))){continue;}
    let mut dependencies=original["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let Some(id)=row["sourceId"].as_str()else{continue;};dependencies.insert(id.into());
    let body=json!({"schema":"asterion.control.actual-current-principle-credibility-witness/1","ruleDigest":rule,"portablePrincipleCapsuleDigest":original["portablePrincipleCapsule"]["digest"],"sourceDependencies":dependencies,"currentSourceId":id,"currentSourceSha256":pin,"currentSourceScopeDigest":row["sourceScopeDigest"],"currentIndependentWitnessPins":witnesses,"currentObservationAssessmentDigest":sha(&evidence.to_string()),"state":status,"historicalValuesRetained":false,"externalEffectsAuthorized":false});let sealed=json!({"body":body,"digest":sha(&body.to_string())});added.push(sealed["digest"].clone());history.push(sealed);
   }
  }
 }
 if !added.is_empty(){if history.len()>512{history.drain(0..history.len()-512);}if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[CREDIBILITY]=json!(history);}
 Ok(json!(added))
}
fn credibility(s:&Interaction,cap:&Value)->Value{
 let mut out=Vec::new();for rule in cap["body"]["rules"].as_array().into_iter().flatten(){let mut supported=0usize;let mut contradicted=0usize;
  for row in s.discourse[CREDIBILITY].as_array().into_iter().flatten(){let b=&row["body"];if b["schema"]!="asterion.control.actual-current-principle-credibility-witness/1"||row["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||b["ruleDigest"]!=rule["digest"]||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false{continue;}
   if b["state"]=="supported-on-current-observations"{supported+=1;}else if b["state"]=="contradicted-on-current-observations"{contradicted+=1;}}
  out.push(json!({"ruleDigest":rule["digest"],"additionalIndependentSupportingSources":supported,"additionalIndependentContradictingSources":contradicted,"state":if contradicted>0{"contested-requires-revision-or-narrower-scope"}else if supported>0{"additional-source-support-observed"}else{"original-study-only"},"universalGeneralizationEstablished":false}));}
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
  let result=crate::cognition::goal_learning_cycle::apply_principle_capsule(&b["portablePrincipleCapsule"],&json!({"sourceObservations":eligible}),&roots,c)?;
  if result["body"]["currentRoleChecks"].as_array().is_some_and(|a|a.iter().any(|r|r["state"]!="current-structural-observation-needed")){
   let body=json!({"schema":"asterion.control.current-goal-principle-planning-profile/1","retainedOriginalStudyProfileDigest":profile["digest"],"currentPrinciplePlanningChecks":result,"retainedPrincipleCredibility":credibility(s,&b["portablePrincipleCapsule"]),"freshOutcomeEstablished":false,"externalEffectsAuthorized":false});out.push(json!({"body":body,"digest":sha(&body.to_string())}));}
 }
 Ok(json!(out))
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
}
