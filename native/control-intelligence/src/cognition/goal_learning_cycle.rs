//! A resumable original-objective local learning study: discover the actual
//! native goal graph, acquire missing typed machinery from distinct original
//! fit/evaluation sources, replan using the newly qualified transient
//! capsule, assess the *entire* graph on separately held-out original
//! outcomes, and execute the exact original-input pure candidate.
//! No source mutation, connector invocation, activation or historic answer
//! transfer occurs. A proposal or passed component is not a qualified goal.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
use super::{goal_workflow_adapter,goal_competence_acquisition,goal_composite_skill,hybrid_workflow,native_skill};
type R<T>=Result<T,String>;
#[path="goal_learning_cycle/experience_principles.rs"]
mod experience_principles;
pub use experience_principles::{study as study_experience_principles,apply_principle_capsule,execute_context_revision_law,execute_conditional_applicability_law,revalidate_role_quotient_prediction,execute_obligation_correspondence_law};
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.trim().is_empty()).ok_or_else(||format!("E_INPUT: unified source study {k}"))}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: unified original goal learning cycle".into())}else{Ok(())}}
fn seal(v:&Value)->Value{json!({"body":v,"digest":sha(&v.to_string())})}
fn unseal(v:&Value)->R<Value>{if v["digest"].as_str()!=Some(sha(&v["body"].to_string()).as_str()){return Err("E_INTEGRITY: original goal learning cursor changed".into());}Ok(v["body"].clone())}
fn ids(v:&Value,key:&str)->R<BTreeSet<String>>{
 let list=v[key].as_array().ok_or_else(||format!("E_SCOPE: original separately selected {key} required"))?;
 let mut out=BTreeSet::new();for id in list{let s=id.as_str().filter(|s|!s.is_empty()).ok_or("E_SCOPE: original source id")?;if !out.insert(s.to_owned()){return Err("E_SCOPE: repeated independently partitioned source".into());}}
 Ok(out)
}
#[derive(Clone)]
struct Partitions{goal:BTreeSet<String>,fit:BTreeSet<String>,component:BTreeSet<String>,whole:BTreeSet<String>,operators:BTreeSet<String>}
fn partitions(q:&Value)->R<Partitions>{
 let v=&q["studyPartitions"];
 let p=Partitions{goal:ids(v,"goalSourceIds")?,fit:ids(v,"fitSourceIds")?,component:ids(v,"competenceEvaluationSourceIds")?,whole:ids(v,"wholeGoalEvaluationSourceIds")?,operators:ids(v,"operatorSourceIds")?};
 let mut claimed=BTreeMap::<String,usize>::new();
 for(i,group)in [&p.goal,&p.fit,&p.component,&p.whole,&p.operators].into_iter().enumerate(){for id in group{if claimed.insert(id.clone(),i).is_some(){return Err("E_SCOPE: original fit, assessment and execution roots must be disjoint".into());}}}
 if p.whole.is_empty()||(!p.fit.is_empty()&&p.component.is_empty())||(!p.component.is_empty()&&p.fit.is_empty()){
  return Err("E_SCOPE: separate whole-goal original evaluation and balanced skill acquisition sources required".into());
 }
 let mut available=BTreeSet::new();let mut original_pins=BTreeMap::<String,usize>::new();
 for row in q["sourceObservations"].as_array().into_iter().flatten().chain(q["originalExplanatoryDocuments"].as_array().into_iter().flatten()){
  let id=st(row,"sourceId")?;let pin=st(row,"sourceSha256")?;let raw=row["sourceJson"].as_str().or_else(||row["originalText"].as_str()).ok_or("E_EVIDENCE: exact original source bytes required")?;
  let partition=*claimed.get(id).ok_or("E_SCOPE: unassigned original source extent")?;
  if !available.insert(id.to_owned())||sha(raw)!=pin||row["originalSourceSelected"]!=true||row["externalEffectsAuthorized"]!=false||
     !q["sourceScopes"].as_array().into_iter().flatten().any(|s|s["sourceId"]==id&&s["scopeDigest"]==row["sourceScopeDigest"]&&s["ownerSelected"]==true&&s["externalEffectsAuthorized"]==false){
      return Err("E_SCOPE: current original source study identity or scope changed".into());
  }
  if original_pins.insert(pin.to_owned(),partition).is_some_and(|prior|prior!=partition){return Err("E_SCOPE: identical original bytes cannot cross study partitions".into());}
  let revision=row["sourceKind"]=="reviewed-actual-compiler-revision-experience";
  if revision||row["originalSourceOperatorOnly"]==true{
    if !revision||partition!=4||row["originalSourceOperatorOnly"]!=true||row["actualPairedCompilerRevisionEvidenceRevalidated"]!=true{return Err("E_SCOPE: exact authenticated original compiler revision is construction operator evidence only".into());}
  }
  if revision||row["sourceKind"]=="reviewed-actual-source-experience"||row["actualNativeRelationWorkRevalidated"]==true{
    if row["sourceKind"]=="reviewed-actual-source-experience"&&(row["actualPairedWorkerExecutionEvidenceRevalidated"]!=true||row["independentOutcomeEvidenceEstablished"]!=true)||row["actualNativeRelationWorkRevalidated"]==true&&!matches!(row["sourceKind"].as_str(),Some("reviewed-original-visual-observation"|"reviewed-original-document")){return Err("E_SCOPE: actual original source observation provenance required".into());}
    for witness in row["originalIndependentWitnessSha256s"].as_array().filter(|v|!v.is_empty()).ok_or("E_SCOPE: actual original execution experience source witnesses")?{
      let witness=witness.as_str().filter(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("E_INTEGRITY: original execution experience source witness pin")?;
      if original_pins.insert(witness.to_owned(),partition).is_some_and(|prior|prior!=partition){return Err("E_SCOPE: shared original execution experience source cannot cross study partitions".into());}
    }
  }
  // A fit/evaluation case table must be a selected original observation, not
  // an unresolved text summary or an unverified provider-claimed outcome.
  if partition==1||partition==2||partition==3{
    if row["sourceJson"].is_null()||row["providerReportedOnly"]==true||row["sourceKind"]=="reviewed-partner-outcome-observation"{
      return Err("E_SCOPE: actual separate original case observations required for fit and independent assessment".into());
    }
  }
 }
 if claimed.keys().any(|id|!available.contains(id)){return Err("E_SCOPE: selected study source is currently unavailable".into());}
 Ok(p)
}
fn scoped(q:&Value,selected:&BTreeSet<String>)->Value{
 let rows=|key:&str|q[key].as_array().into_iter().flatten().filter(|v|v["sourceId"].as_str().is_some_and(|id|selected.contains(id))).cloned().collect::<Vec<_>>();
 // Construct fresh request rather than cloning held-out source bodies into
 // discovery or construction requests. No oracle labels are accessible to
 // the original goal planner or original-input execution path.
 json!({"objective":q["objective"],"sourceObservations":rows("sourceObservations"),"sourceScopes":rows("sourceScopes"),
    "originalExplanatoryDocuments":rows("originalExplanatoryDocuments"),"catalog":q["catalog"],"actualCurrentRetainedProjectCapabilityPins":q["actualCurrentRetainedProjectCapabilityPins"],"grant":q["grant"],"externalEffectsAuthorized":false})
}
fn original_revision(q:&Value)->String{
 let mut body=json!({"objective":q["objective"],"studyPartitions":q["studyPartitions"],
  "sourcePins":q["sourceObservations"].as_array().into_iter().flatten().chain(q["originalExplanatoryDocuments"].as_array().into_iter().flatten())
    .map(|r|json!([r["sourceId"],r["sourceSha256"],r["sourceScopeDigest"],r["selectedPointers"],r["originalIndependentWitnessSha256s"]])).collect::<Vec<_>>(),
  "retainedSkills":q["skills"].as_object().into_iter().flatten().map(|(k,r)|json!([k,r["digest"]])).collect::<Vec<_>>(),
  "actualHostRevalidatedDurableExperienceWitnessDigests":q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().into_iter().flatten().map(|r|&r["witnessDigest"]).collect::<Vec<_>>(),
  "catalogRevision":q["catalog"]["catalogRevision"],"actualCurrentRetainedProjectCapabilityPins":q["actualCurrentRetainedProjectCapabilityPins"],"reviewedOriginalStudyScope":q["reviewedOriginalStudyScope"]});
 if q["actualHostRevalidatedNativeOutcomeStudies"].as_array().is_some_and(|a|!a.is_empty())||q["actualHostNativeCaseCoverageTransportComplete"]==false{body["actualHostRevalidatedNativeOutcomeStudyScopeDigest"]=json!(sha(&q["actualHostRevalidatedNativeOutcomeStudies"].to_string()));body["actualHostNativeCaseCoverageTransportComplete"]=q["actualHostNativeCaseCoverageTransportComplete"].clone();}
 sha(&body.to_string())
}
fn initial(q:&Value)->R<Value>{
 let mut skills=BTreeMap::new();for(k,v)in q["skills"].as_object().into_iter().flatten(){native_skill::validate_capsule(v)?;skills.insert(k.clone(),v.clone());}
 Ok(json!({"schema":"asterion.control.unified-original-goal-learning-cursor/1","originalRevision":original_revision(q),
  "phase":"discover","skills":skills,"actualAcquiredCompetences":[],"actualAuxiliaryTransitionCompetences":[],"usedComponentEvaluationSources":[],"goalDraft":null,"replanningHistory":[],
  "acquisition":null,"child":null,"wholeGoalIndependentAssessment":null,"compiledDefinition":null,"actualOriginalExecution":null}))
}
fn validate_cursor(q:&Value,v:&Value)->R<()>{
 if v["schema"]!="asterion.control.unified-original-goal-learning-cursor/1"||v["originalRevision"]!=original_revision(q){
  return Err("E_SCOPE: newly selected original source study or retained competence changed".into());
 }
 let retained=q["skills"].as_object().ok_or("E_TYPE: current retained skill catalog")?;
 let actual=v["skills"].as_object().ok_or("E_INTEGRITY: current transient study skill catalog")?;
 for(k,cap)in retained{if actual.get(k)!=Some(cap){return Err("E_SCOPE: retained original skill changed during study".into());}}
 let learned=v["actualAcquiredCompetences"].as_array().ok_or("E_INTEGRITY: actual acquired competence lineage")?;
 let auxiliary=v["actualAuxiliaryTransitionCompetences"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 if actual.len()!=retained.len()+learned.len()+auxiliary.len(){return Err("E_INTEGRITY: transient acquired original skill count changed".into());}
 for r in learned.iter().chain(auxiliary){
  let id=st(r,"transientSkillId")?;let cap=&r["actualAcquisition"]["capsule"];
  if r["actualAcquisition"]["state"]!="acquired-source-derived-workflow-competence"||r["actualAcquisition"]["sourceDisjointEvaluationPassed"]!=true||
   r["actualAcquisition"]["activationAuthorized"]!=false||actual.get(id)!=Some(cap){return Err("E_INTEGRITY: transient original acquisition was not independently assessed".into());}
  native_skill::validate_capsule(cap)?;
 }
 Ok(())
}
fn suspended(v:&Value,reason:&str)->Value{
 json!({"state":"suspended","checkpoint":seal(v),"currentStudyPhase":v["phase"],"actualAcquiredCompetenceCount":v["actualAcquiredCompetences"].as_array().map(Vec::len).unwrap_or(0),"actualAuxiliaryTransitionCompetenceCount":v["actualAuxiliaryTransitionCompetences"].as_array().map(Vec::len).unwrap_or(0),
  "originalGoalReplanningCount":v["replanningHistory"].as_array().map(Vec::len).unwrap_or(0),"reason":reason,
  "externalEffectsAuthorized":false,"activationAuthorized":false,"publicationAuthorized":false})
}
fn finish(v:&Value,state:&str,detail:Value)->Value{
 let whole=v["wholeGoalIndependentAssessment"]["state"]=="composite-skill-independent-assessment-passed"&&v["wholeGoalIndependentAssessment"]["sourceDisjointEvaluationPassed"]==true;
 let selected=&v["goalDraft"]["body"]["selectedGoal"];
 let selected_result=selected["node"].as_str().and_then(|node|v["actualOriginalExecution"]["outputs"].get(node))
   .and_then(|output|selected["outputPath"].as_str().and_then(|path|output.pointer(path)));
 let executed=v["actualOriginalExecution"]["state"]=="completed"&&selected_result.is_some();
 let mut assessment=v["wholeGoalIndependentAssessment"].clone();
 let harvest=&v["wholeGoalIndependentAssessment"]["actualIndependentlyQualifiedHarvestedTerminalMechanism"];
 let harvested=whole&&executed&&v["actualHarvestedCurrentOriginalExecution"]["matchedActualOriginalGoalResult"]==true&&harvest["actualAllOriginalTerminalBehaviorsPreserved"]==true;
 if harvested{
  assessment["actualOriginalComposedGraphCapsule"]=assessment["capsule"].clone();
  assessment["actualOriginalWholeGraphAssessmentReceipts"]=assessment["originalOutcomeComparisonReceipts"].clone();
  assessment["capsule"]=harvest["capsule"].clone();
  assessment["actualEvaluatedCapsuleDigest"]=harvest["capsule"]["body"]["preAssessmentCapsuleDigest"].clone();
  assessment["originalOutcomeComparisonReceipts"]=json!(harvest["actualCompleteOriginalIndependentComparisons"].as_array().into_iter().flatten().map(|r|json!({"observedInputSha256":r["actualProjectedSemanticInputSha256"],"expectedOutcomeSha256":r["expectedOutcomeSha256"],"actualOutputSha256":r["actualHarvestedOutputSha256"],"matchedIndependentOriginalOutcome":r["matchedIndependentOriginalOutcome"],"actualExecutionReceipts":r["actualExecutionReceipts"]})).collect::<Vec<_>>());
  assessment["actualSelectedHarvestedPortableMechanism"]=json!(true);
 }
 json!({"state":state,"originalGoalDraft":v["goalDraft"],"actualSourceDerivedCompetenceAcquisitions":v["actualAcquiredCompetences"],"actualSourceDerivedTransitionCompetenceAcquisitions":v["actualAuxiliaryTransitionCompetences"],"actualRedundantCompetenceComparisons":v["actualRedundantCompetenceComparisons"],
  "actualOriginalGoalReplanningHistory":v["replanningHistory"],"wholeGoalIndependentAssessment":assessment,
  "portableGoalCapsule":if whole{assessment["capsule"].clone()}else{Value::Null},"actualHarvestedCurrentOriginalExecution":v["actualHarvestedCurrentOriginalExecution"],"actualSelectedHarvestedPortableMechanism":harvested,
  "wholeGoalSourceDisjointAssessmentPassed":whole,"actualOriginalGoalExecutionEstablished":executed,"actualOriginalGoalExecution":v["actualOriginalExecution"],"actualSelectedOriginalGoalResult":selected_result,
  "actualSelectedOriginalGoalResultDigest":selected_result.map(|r|sha(&r.to_string())),
  "sourceRelationalPrincipleEvidence":v["sourceRelationalPrincipleEvidence"],"nextOriginalStudyRequirement":detail,"historicalHoldoutLabelsUsedInGoalDiscoveryOrConstruction":false,"transientCapabilitiesActivated":false,
  "actualObjectiveFulfillmentEstablished":false,"wholeGoalObservedBehaviorQualifiedOnlyForSelectedOriginalAssessment":whole,
  "complete":true,"objectiveComplete":false,"externalEffectsAuthorized":false,"activationAuthorized":false,"publicationAuthorized":false})
}
fn goal_query(q:&Value,p:&Partitions,v:&Value)->Value{
 let mut goal=scoped(q,&p.goal);let mut skills=v["skills"].clone();
 // This is a local current-goal choice only. A directly comparable
 // incumbent that lost on the same fresh original role cases does not
 // compete again for that role in this same study. The host retained
 // incumbent and its predecessor are never mutated or globally disabled.
 let superseded=v["actualAcquiredCompetences"].as_array().into_iter().flatten().filter_map(|row|{
  let a=&row["actualAcquisition"];let cmp=&a["actualIndependentIncumbentCompetition"];
  if a["sourceDisjointEvaluationPassed"]==true&&cmp["recommendedRetention"]=="replace-exact-incumbent-after-owner-review"&&
     cmp["newIndependentBehavioralOrMeasuredExecutionBenefitEstablished"]==true&&cmp["activationAuthorized"]==false{cmp["exactImprovedIncumbentCapsuleDigest"].as_str()}else{None}
 }).collect::<BTreeSet<_>>();
 if let Some(catalog)=skills.as_object_mut(){catalog.retain(|_,cap|cap["digest"].as_str().is_none_or(|d|!superseded.contains(d)));}
 goal["skills"]=skills;
 // Prior acquired competence enters ordinary Work discovery only when its
 // source lineage is disjoint from *every* current partition, including
 // independent evaluation. No held bytes or historical labels are copied.
 let mut current=BTreeSet::<String>::new();let mut roots=BTreeSet::<String>::new();for row in q["sourceObservations"].as_array().into_iter().flatten().chain(q["originalExplanatoryDocuments"].as_array().into_iter().flatten()){if let Some(root)=row["sourceId"].as_str(){roots.insert(root.into());}if let Some(pin)=row["sourceSha256"].as_str(){current.insert(pin.into());}current.extend(row["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
 goal["actualHostRevalidatedDurableExperienceWitnesses"]=json!(q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().into_iter().flatten().filter(|w|{let e=&w["originalEvidenceReceipt"];let lineage=w["originalEvidenceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let source=w["sourceDependencies"].as_array().into_iter().flatten().chain(e["originalSourceDependencies"].as_array().into_iter().flatten()).filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();!lineage.is_empty()&&lineage.is_disjoint(&current)&&!source.is_empty()&&source.is_disjoint(&roots)}).collect::<Vec<_>>());
 goal["actualHostNativeCaseCoverageTransportComplete"]=q["actualHostNativeCaseCoverageTransportComplete"].clone();
 if !v["goalDraft"]["body"]["actualRenewableDependencySearchCursor"].is_null(){goal["priorDraft"]=v["goalDraft"].clone();}goal
}
fn missing_gap(d:&Value)->Option<Value>{
 let b=&d["body"];let impact=|node:&str|{let mut seen=BTreeSet::new();let mut todo=VecDeque::from([node.to_owned()]);while let Some(n)=todo.pop_front(){if !seen.insert(n.clone()){continue;}
  for e in b["links"].as_array().into_iter().flatten().filter(|e|e["fromNode"]==n){if let Some(to)=e["toNode"].as_str(){todo.push_back(to.into());}}
 }seen.len()};
 b["missingEvidence"].as_array().into_iter().flatten().filter(|m|m["reason"]=="no established producer or original observation"&&
  matches!(m["requiredShape"]["kind"].as_str().or_else(||m["requiredShape"]["type"].as_str()),Some("integer"|"number"|"boolean"|"string"|"record"|"object"|"array")))
  .max_by_key(|m|impact(m["node"].as_str().unwrap_or(""))).map(|m|json!({"node":m["node"],"inputPath":m["inputPath"]}))
}
fn acquisition_query(q:&Value,p:&Partitions,v:&Value,gap:&Value)->R<Value>{
 let used=v["usedComponentEvaluationSources"].as_array().ok_or("E_INTEGRITY: consumed independent assessment roots")?.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let evaluation=p.component.iter().filter(|x|!used.contains(x.as_str())).cloned().collect::<BTreeSet<_>>();
 let all=p.fit.union(&evaluation).cloned().chain(p.operators.iter().cloned()).collect::<BTreeSet<_>>();
 let mut a=scoped(q,&all);a["goalDraft"]=v["goalDraft"].clone();a["skills"]=v["skills"].clone();if !gap.is_null(){a["selectedGap"]=gap.clone();}
 a["fitSourceIds"]=json!(p.fit);a["evaluationSourceIds"]=json!(evaluation);a["operatorSourceIds"]=json!(p.operators);
 a["actualHostRevalidatedDurableExperienceWitnesses"]=q["actualHostRevalidatedDurableExperienceWitnesses"].clone();
 a["actualHostRevalidatedNativeOutcomeStudies"]=q["actualHostRevalidatedNativeOutcomeStudies"].clone();a["actualHostNativeCaseCoverageTransportComplete"]=q["actualHostNativeCaseCoverageTransportComplete"].clone();a["actualHostOriginalHistoricalRegressionSources"]=q["actualHostOriginalHistoricalRegressionSources"].clone();
 Ok(a)
}
fn exact_mapping(m:&Value)->bool{
 m["fitOutputField"]==m["evaluationOutputField"]&&m["inputRoles"].as_array().is_some_and(|r|!r.is_empty()&&r.iter().all(|x|x["correspondenceEvidence"]=="exact-label-and-type"))
}
fn exact_composite_mapping(m:&Value)->bool{
 fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
 m["bindings"].as_array().is_some_and(|r|!r.is_empty()&&r.iter().all(|x|{
  let leaf=x["port"].as_str().unwrap_or("").rsplit('/').next().unwrap_or("");
  let field=x["field"].as_str().unwrap_or("");!leaf.is_empty()&&canon(&leaf.replace("~1","/").replace("~0","~"))==canon(field)&&matches!(x["correspondenceEvidence"].as_str(),Some("exact-label-and-type"|"exact-nested-role-and-type"))
 }))
}
fn qualified_choice(preview:&Value,key:&str,check:fn(&Value)->bool)->Option<Value>{
 let exact=preview[key].as_array()?.iter().filter(|x|check(x)).collect::<Vec<_>>();
 // Never use expected outcome values or test success as a mapping rank.
 // More than one original role mapping requires explicit semantic review.
 if exact.len()==1{Some(exact[0].clone())}else{None}
}
pub fn study(q:&Value,c:&AtomicBool)->R<Value>{
 stop(c)?;
 if st(q,"objective")?.len()>4096||q["externalEffectsAuthorized"]!=false||q["pureLocalStudyOnly"]!=true{return Err("E_SCOPE: exact original objective for a reviewed pure local learning study required".into());}
 let p=partitions(q)?;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 if q.to_string().len() as u64>memory/3{return Err("E_RESOURCE: selected original study source extent".into());}
 let mut v=if q["checkpoint"].is_null(){initial(q)?}else{unseal(&q["checkpoint"])?};
 validate_cursor(q,&v)?;if v.to_string().len() as u64>memory/3{return Err("E_RESOURCE: actual acquired competence study continuation extent; preserve checkpoint and renew memory reservation".into());}
 // Principle evidence is discovered from the distinct fitting/holdout sources independently of the goal DAG. It is not passed to goal construction.
 if v["sourceRelationalPrincipleEvidence"].is_null(){v["sourceRelationalPrincipleEvidence"]=study_experience_principles(q,&p.fit,&p.whole,c)?;}
 match v["phase"].as_str(){
  Some("discover")=>{
   let mut goal=goal_query(q,&p,&v);
   goal["priorUnifiedExperienceGraph"]=super::experience_kernel::build(&goal,c)?;
   let discovery=goal_workflow_adapter::discover_with_source_profiles(&goal,c,false,&json!([]))?;
   let draft=discovery["draft"].clone();
   if draft["digest"].as_str().is_none(){return Ok(finish(&v,"original-goal-study-planning-unresolved",discovery));}
   let prior=v["goalDraft"]["digest"].clone();
   let receipt=json!({"previousGoalDraftDigest":prior,"currentGoalDraftDigest":draft["digest"],
    "currentActualSkillDigests":v["skills"].as_object().unwrap().values().map(|x|x["digest"].clone()).collect::<Vec<_>>(),
    "originalGoalSourceOnly":true,"currentMissingEvidence":draft["body"]["missingEvidence"],"currentStatus":draft["state"]});
   v["replanningHistory"].as_array_mut().unwrap().push(receipt);
   v["goalDraft"]=draft.clone();
   if draft["state"]=="review-source-derived-workflow"{
    let b=&draft["body"];let critical=b["independentOriginalObjectiveCoverageReview"]["candidateUnrepresentedModifierSignals"].as_array().into_iter().flatten()
      .any(|m|m["negativePolaritySignal"]==true||m["quantitySignal"]==true);
    if critical||b["sharedObjectiveAnalysis"]["constraintClauses"].as_array().is_some_and(|a|!a.is_empty()){
     return Ok(finish(&v,"original-goal-study-original-constraints-review-required",b["sourceObligationContract"].clone()));
    }
    v["phase"]=json!("whole-assessment-preview");return Ok(suspended(&v,"actual complete typed goal graph ready for independent whole-goal assessment"));
   }
   if !draft["body"]["actualRenewableDependencySearchCursor"].is_null(){let frontier=&draft["body"]["actualRenewableDependencySearchCursor"];if frontier["actualNeedsRenewedReservation"]==true{let mut result=suspended(&v,"native dependency search requires a renewed computation reservation; completed original subproblems retained");let last=&frontier["actualLastReservation"];result["blocker"]=if frontier["actualLastReservationMemoryLimited"]==true{json!({"kind":"memory","minimumMemoryBytes":last["memoryBytes"].as_u64().unwrap_or(memory).saturating_mul(2),"actualSearchFrontierPreserved":true})}else{json!({"kind":"native-work","minimumNativeSteps":last["steps"].as_u64().unwrap_or(8000).saturating_mul(2),"actualSearchFrontierPreserved":true})};return Ok(result);}return Ok(suspended(&v,"continuing exact current native whole dependency discovery without reopening held source labels"));}
   if draft["body"]["actualSearchProgressRequiresRenewedComputationalReservation"]==true||draft["body"]["actualSearchMemoryReservationLimited"]==true{return Ok(finish(&v,"original-goal-study-native-search-resource-unresolved",draft["body"]["actualSearchMemoryReservationLimited"].clone()));}
   if prior==draft["digest"]||p.fit.is_empty(){
    return Ok(finish(&v,"original-goal-study-missing-competence-or-evidence",draft["body"]["missingEvidence"].clone()));
   }
   let gap=missing_gap(&draft).unwrap_or(Value::Null);
   if gap.is_null()&&draft["state"]!="workflow-competence-unresolved"{
    return Ok(finish(&v,"original-goal-study-unresolved-source-role-mapping",draft["body"]["missingEvidence"].clone()));
   }
   let query=acquisition_query(q,&p,&v,&gap)?;
   if query["evaluationSourceIds"].as_array().is_none_or(Vec::is_empty){return Ok(finish(&v,"original-goal-study-fresh-component-assessment-needed",json!({"selectedGap":gap,"newIndependentSourceRequired":true}))); }
   let preview=goal_competence_acquisition::acquire(&query,c)?;
   let Some(mapping)=qualified_choice(&preview,"choices",exact_mapping)else{
    return Ok(finish(&v,"original-goal-study-competence-role-review-required",json!({"selectedGap":gap,"actualMappingPreview":preview})));
   };
   v["acquisition"]=json!({"selectedGap":gap,"scopeDigest":preview["scopeDigest"],"selectedMappingDigest":mapping["mappingDigest"],"originalRoleMapping":mapping});
   v["phase"]=json!("acquire");v["child"]=Value::Null;
   Ok(suspended(&v,"unique exact typed source roles selected for local candidate construction"))
  }
  Some("acquire")=>{
   let a=v["acquisition"].clone();let mut query=acquisition_query(q,&p,&v,&a["selectedGap"])?;
   query["scopeDigest"]=a["scopeDigest"].clone();query["selectedMappingDigest"]=a["selectedMappingDigest"].clone();if !v["child"].is_null(){query["checkpoint"]=v["child"].clone();}
   let result=goal_competence_acquisition::acquire(&query,c)?;
   if result["state"]=="suspended"{v["child"]=result["checkpoint"].clone();return Ok(suspended(&v,"constructing and independently assessing a new original mechanism"));}
   if result["state"]!="acquired-source-derived-workflow-competence"||result["sourceDisjointEvaluationPassed"]!=true{
    return Ok(finish(&v,"original-goal-study-component-acquisition-unqualified",result));
   }
   let cap=&result["capsule"];native_skill::validate_capsule(cap)?;let id=format!("transient-study:{}",st(cap,"digest")?);
   if v["skills"].as_object().unwrap().contains_key(&id){return Ok(finish(&v,"original-goal-study-no-new-mechanism",result));}
   for row in goal_competence_acquisition::mapping_tables(&a["originalRoleMapping"],true){let used=st(row,"sourceId")?.to_owned();v["usedComponentEvaluationSources"].as_array_mut().unwrap().push(json!(used));}
   let competition=&result["actualIndependentIncumbentCompetition"];
   let preferred=competition["preferredExistingCompetenceDigest"].as_str();
   let redundant=competition["recommendedRetention"]=="reuse-existing-equally-qualified-incumbent"&&
    preferred.is_some_and(|digest|v["skills"].as_object().into_iter().flatten().any(|(_,cap)|cap["digest"].as_str()==Some(digest)));
   if !redundant{v["skills"][id.as_str()]=cap.clone();}
   let mut local_added=false;
   let local=&result["actualIndependentlyQualifiedTransitionCompetence"];
   if local["state"]=="acquired-source-derived-workflow-competence"&&local["sourceDisjointEvaluationPassed"]==true&&local["singleStateTransitionCompetence"]==true&&local["activationAuthorized"]==false{
    let local_cap=&local["capsule"];native_skill::validate_capsule(local_cap)?;
    let local_id=format!("transient-study:{}",st(local_cap,"digest")?);
    if local_id!=id&&!v["skills"].as_object().unwrap().contains_key(&local_id){
     if v["actualAuxiliaryTransitionCompetences"].is_null(){v["actualAuxiliaryTransitionCompetences"]=json!([]);}
     if v["actualAuxiliaryTransitionCompetences"].as_array().is_some_and(|a|a.len()<3)&&v["skills"].as_object().unwrap().len()<64{
      v["skills"][local_id.as_str()]=local_cap.clone();
      let auxiliary=json!({"transientSkillId":local_id,"originalPreAcquisitionGoalDigest":v["goalDraft"]["digest"],"actualAcquisition":local,"activationAuthorized":false});
      v["actualAuxiliaryTransitionCompetences"].as_array_mut().unwrap().push(auxiliary);local_added=true;
     }
    }
   }
   if redundant{
    let mut confirmed=v["actualRedundantCompetenceComparisons"].as_array().cloned().unwrap_or_default();
    confirmed.push(competition.clone());v["actualRedundantCompetenceComparisons"]=json!(confirmed);
    if !local_added{return Ok(finish(&v,"original-goal-study-existing-competence-confirmed-but-goal-role-unresolved",result));}
   }else{
    let receipt=json!({"transientSkillId":id,"originalPreAcquisitionGoalDigest":v["goalDraft"]["digest"],"actualAcquisition":result,"activationAuthorized":false});
    v["actualAcquiredCompetences"].as_array_mut().unwrap().push(receipt);
   }
   v["phase"]=json!("discover");v["child"]=Value::Null;v["acquisition"]=Value::Null;
   Ok(suspended(&v,"new actually assessed temporary skill acquired; deriving revised original goal graph"))
  }
  Some("whole-assessment-preview")|Some("whole-assessment")=>{
   // Whole-goal holdout sources are passed only into the independent
   // composite assessment. No original outcome labels enter graph discovery.
   let mut assessment=scoped(q,&p.whole);assessment["goalDraft"]=v["goalDraft"].clone();assessment["skills"]=v["skills"].clone();
   assessment["reviewedGoalDraftDigest"]=v["goalDraft"]["digest"].clone();assessment["evaluationSourceIds"]=json!(p.whole);
   if v["phase"]=="whole-assessment-preview"{
    let preview=goal_composite_skill::acquire_pure_candidate(&assessment,c)?;
    let Some(mapping)=(if preview["exactRoleSearchComplete"]==true{qualified_choice(&preview,"mappingChoices",exact_composite_mapping)}else{None})else{
     return Ok(finish(&v,"original-goal-study-whole-assessment-role-review-required",preview));
    };
    v["wholeAssessmentSelection"]=json!({"scopeDigest":preview["scopeDigest"],"selectedMappingDigest":mapping["mappingDigest"],"actualOriginalMapping":mapping});
    v["phase"]=json!("whole-assessment");v["child"]=Value::Null;
    return Ok(suspended(&v,"whole-goal independent original source role mapping selected"));
   }
   assessment["scopeDigest"]=v["wholeAssessmentSelection"]["scopeDigest"].clone();assessment["selectedMappingDigest"]=v["wholeAssessmentSelection"]["selectedMappingDigest"].clone();
   if !v["child"].is_null(){assessment["checkpoint"]=v["child"].clone();}
   let result=goal_composite_skill::acquire_pure_candidate(&assessment,c)?;
   if result["state"]=="suspended"{v["child"]=result["checkpoint"].clone();return Ok(suspended(&v,"executing whole goal candidate on independent original outcome cases"));}
   v["wholeGoalIndependentAssessment"]=result.clone();
   if result["state"]!="composite-skill-independent-assessment-passed"||result["sourceDisjointEvaluationPassed"]!=true{
    return Ok(finish(&v,"original-goal-study-whole-assessment-unqualified",result));
   }
   // The original-input execution query contains only current actual goal
   // source values. It cannot inherit any held-out expected output.
   let goal=goal_query(q,&p,&v);
   let compiled=goal_workflow_adapter::compile_reviewed_goal(&goal,&v["goalDraft"],c)?;
   let definition=compiled["definition"].clone();
   if definition["body"]["nodes"].as_array().is_none_or(|a|a.is_empty()||a.iter().any(|n|n["kind"]!="native")){
    return Ok(finish(&v,"original-goal-study-pure-original-execution-unresolved",compiled));
   }
   let started=hybrid_workflow::start(&json!({"definition":definition,"requestId":format!("goal-study-{}",&original_revision(q)[..24]),"grant":q["grant"]}),c)?;
   v["compiledDefinition"]=definition;v["child"]=started["checkpoint"].clone();v["phase"]=json!("original-execution");
   Ok(suspended(&v,"whole goal independently assessed; executing exact current original inputs"))
  }
  Some("original-execution")=>{
   let actual=hybrid_workflow::advance(&json!({"checkpoint":v["child"],"grant":q["grant"]}),c)?;
   if actual["state"]=="suspended"{v["child"]=actual["checkpoint"].clone();return Ok(suspended(&v,"executing original local workflow stages"));}
   v["actualOriginalExecution"]=actual.clone();
   let selected=&v["goalDraft"]["body"]["selectedGoal"];
   let terminal=selected["node"].as_str().and_then(|node|actual["outputs"].get(node)).and_then(|out|selected["outputPath"].as_str().and_then(|path|out.pointer(path)));
   if actual["state"]=="completed"&&terminal.is_some(){
    let harvested=&v["wholeGoalIndependentAssessment"]["actualIndependentlyQualifiedHarvestedTerminalMechanism"];
    if harvested["actualAllOriginalTerminalBehaviorsPreserved"]==true{
     match goal_composite_skill::harvested_current_original_input(harvested,&v["compiledDefinition"]){
      Ok(Some(input))=>{
       match native_skill::start(&json!({"capsule":harvested["capsule"],"inputs":{"step1":input},"requestId":format!("harvest-current-{}",&original_revision(q)[..16]),"grant":q["grant"]}),c){
        Ok(start)=>{v["harvestCurrentChild"]=start["checkpoint"].clone();v["phase"]=json!("harvest-original-execution");return Ok(suspended(&v,"checking the independently qualified reusable terminal mechanism on the actual original goal input"));},
        Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_TYPE")||e.starts_with("E_SCOPE")=>{},
        Err(e)=>return Err(e)
       }
      },Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{},Err(e)=>return Err(e)
     }
    }
    Ok(finish(&v,"unified-goal-learning-study-qualified",Value::Null))
   }else{Ok(finish(&v,"original-goal-study-execution-unqualified",actual))}
  }
  Some("harvest-original-execution")=>{
   let harvest=&v["wholeGoalIndependentAssessment"]["actualIndependentlyQualifiedHarvestedTerminalMechanism"];
   let Some(current_input)=goal_composite_skill::harvested_current_original_input(harvest,&v["compiledDefinition"])?else{return Ok(finish(&v,"unified-goal-learning-study-qualified",Value::Null));};
   let input_digest=native_skill::whole_input_witness_digest(&json!({"step1":current_input}))?;
   if v["harvestCurrentChild"]["value"]["capsule"]["digest"]!=harvest["capsule"]["digest"]||v["harvestCurrentChild"]["value"]["externalInputDigest"]!=input_digest{return Err("E_INTEGRITY: exact harvested original execution input changed".into());}
   let result=match native_skill::resume(&json!({"checkpoint":v["harvestCurrentChild"],"grant":q["grant"]}),c){
    Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_TYPE")||e.starts_with("E_SCOPE")=>return Ok(finish(&v,"unified-goal-learning-study-qualified",Value::Null)),Err(e)=>return Err(e)};
   if result["state"]=="suspended"{v["harvestCurrentChild"]=result["checkpoint"].clone();return Ok(suspended(&v,"checking the harvested original terminal mechanism"));}
   let selected=&v["goalDraft"]["body"]["selectedGoal"];
   let original=selected["node"].as_str().and_then(|node|v["actualOriginalExecution"]["outputs"].get(node)).and_then(|out|selected["outputPath"].as_str().and_then(|path|out.pointer(path)));
   let output_role=harvest["actualSelectedOriginalOutputRole"].as_str();
   let matched=result["state"]=="completed"&&original.is_some_and(|expected|output_role.and_then(|role|result["results"]["step1"].get(role))==Some(expected));
   v["actualHarvestedCurrentOriginalExecution"]=json!({"matchedActualOriginalGoalResult":matched,"actualIndependentHarvestedCapsuleDigest":v["wholeGoalIndependentAssessment"]["actualIndependentlyQualifiedHarvestedTerminalMechanism"]["capsule"]["digest"],"actualOriginalResultDigest":original.map(|x|sha(&x.to_string())),"actualNewTerminalExecution":result,"externalEffectsAuthorized":false});
   Ok(finish(&v,"unified-goal-learning-study-qualified",Value::Null))
  }
  _=>Err("E_INTEGRITY: unknown original goal study cursor phase".into())
 }
}
