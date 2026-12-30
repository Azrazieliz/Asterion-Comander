//! Native representational self-development: the source observations
//! expose a deficiency in an existing abstraction, independent fitting
//! contexts discover new coordinates, a frozen candidate is judged on
//! disjoint original scopes, and ordinary inference uses only an
//! independently admitted representation on new source material.
use super::{Interaction,Source,Step,hash,category,sealed,cell};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
#[path="representation_evolution/search.rs"]mod search;

#[path="representation_evolution/archive_binding.rs"]mod archive_binding;
#[path="representation_evolution/computed_relation.rs"]mod computed_relation;
pub(super) fn archived_current_source_bindings(s:&mut Interaction,obs:&Value,history:&[Value],prior:&Value,grant:&Value,c:&AtomicBool)->Result<(Vec<Value>,Value,Value,bool),String>{
 let proofs=s.evidence.reopened_context_representation_archives()?;let mut admitted=Vec::new();for p in proofs{let q=&p["actualIndependentQualification"];let current=history.iter().rev().find(|r|valid(r,STATE)&&r["body"]["predecessorRuleDigest"]==q["recoverablePredecessorRuleDigest"]);
  if current.is_some_and(|state|state["body"]["heldObservations"].as_array().into_iter().flatten().any(|r|valid(r,HELD)&&r["body"]["candidateDigest"]==q["candidateDigest"]&&r["body"]["actualIndependentObservedRepresentationOutcome"]=="counterexample")){continue;}
  // An old archive cannot replace a different explicitly retained current
  // active representation. It may still propose a source binding when the
  // predecessor mechanism is recoverable and no active alternative exists.
  if current.is_some_and(|state|{let b=&state["body"];let id=&b["activeQualifiedCandidateDigest"];!id.is_null()&&id!=&q["candidateDigest"]&&b["recoverablePredecessorCandidateDigest"]!=q["candidateDigest"]}){continue;}
  admitted.push(p);
 }
 let active=admitted.iter().filter(|p|p["actualOriginalRepresentationRetentionRole"]=="activeQualifiedCandidateDigest").filter_map(|p|p["actualIndependentQualification"]["recoverablePredecessorRuleDigest"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 admitted.retain(|p|p["actualOriginalRepresentationRetentionRole"]=="activeQualifiedCandidateDigest"||p["actualIndependentQualification"]["recoverablePredecessorRuleDigest"].as_str().is_some_and(|r|!active.contains(r)));
 // Live independently qualified computed relations are productive reusable
 // concepts even when this conversation has never encountered the old
 // predecessor. The common current-source binder restores original owner
 // references, rather than routing from a fixed historical predicate.
 for state in history.iter().filter(|h|valid(h,STATE)){admitted.extend(computed_relation::current_role_binding_proofs(&state["body"]["computedRelationEvolution"]));}

 // No additional machinery is needed on unrelated turns without a read
 // objective and exact original structured source observations.
 if admitted.is_empty()||obs.as_array().is_none_or(Vec::is_empty)||s.meaning["act"]!="query"&&!s.text.trim_end().ends_with('?')&&!s.objective_analysis["structure"]["tokens"].as_array().into_iter().flatten().any(|t|t["tag"].as_str().is_some_and(|tag|tag.contains("PronType=Int")||tag.contains("Mood=Int"))){return Ok((Vec::new(),json!({"actualArchivedRepresentationSearchComplete":true}),Value::Null,true));}
 let allocation=grant["work"].as_u64().unwrap_or(10000)/3;let mut work=allocation;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4;let found=archive_binding::evaluate(s,obs,&admitted,prior,&mut work,memory,c)?;s.total_work=s.total_work.saturating_add(allocation.saturating_sub(work));Ok((found.reports,found.receipt,found.cursor,found.complete))
}
pub(in crate::cognition::workspace) const STATE:&str="asterion.control.native-representation-evolution-state/1";
const FIT:&str="asterion.control.original-fit-context-invention/1";
const FROZEN:&str="asterion.control.frozen-invented-representation/1";
const HELD:&str="asterion.control.independent-context-representation-comparison/1";
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native contextual representation evolution".into())}else{Ok(())}}
fn seal(body:Value)->Value{json!({"digest":hash(&body.to_string()),"body":body})}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn pins(v:&Value)->BTreeSet<String>{strings(&v["body"]["originalSourceContentPins"])}
fn roots(v:&Value)->BTreeSet<String>{strings(&v["body"]["sourceDependencies"])}
fn source_pin(src:&Source)->Option<String>{serde_json::from_str::<Value>(&src.key).ok()?[1].as_str().map(str::to_owned).filter(|p|src.pins.contains(p))}
fn source_key(src:&Source)->String{hash(&json!([src.key,src.scope,src.pins]).to_string())}
fn source_scope(src:&Source,step:&Step)->Value{
 let dependencies=step.roots.iter().cloned().chain(std::iter::once(src.id.clone())).collect::<BTreeSet<_>>();
 // An independently sourced interface family is more informative than
 // a generic document modality/schema label. Keep its actual original
 // field-role structure but never a concrete historical source value.
 let role_names=src.rows.iter().flat_map(|row|row.as_object().into_iter().flatten().map(|(key,value)|json!([key,category(value)]).to_string())).collect::<BTreeSet<_>>();
 let interface_family=hash(&json!([src.domain,step.input,step.output,role_names]).to_string());
 json!({"originalSourceIdentity":source_key(src),"originalSourceId":src.id,"originalSourceScopeDigest":src.scope,"originalSourceCollectionPointer":src.path,"originalSourceSha256":source_pin(src),"originalSourceContentPins":src.pins,"originalSourceDomain":interface_family,"actualOriginalSourceModalityAndSchema":src.domain,"actualDomainIdentityIsOriginalSourceInterfaceFamily":true,"sourceDependencies":dependencies})
}
fn valid(record:&Value,schema:&str)->bool{sealed(record)&&record["body"]["schema"]==schema&&record["body"]["historicalValuesRetained"]==false&&record["body"]["externalEffectsAuthorized"]==false}
fn same(record:&Value,src:&Source)->bool{record["body"]["originalSourceIdentity"]==source_key(src)}
fn overlap(record:&Value,src:&Source)->bool{record["body"]["originalSourceId"]==src.id||!pins(record).is_disjoint(&src.pins)}
fn fresh_partition(src:&Source,state:&Value)->Option<bool>{
 let (computed_fit,computed_held)=computed_relation::partitions(&state["computedRelationEvolution"],src);
 let old_fit=computed_fit||state["fitObservations"].as_array().into_iter().flatten().chain(state["fitFrontiers"].as_array().into_iter().flatten()).any(|r|overlap(r,src));
 let old_held=computed_held||state["heldObservations"].as_array().into_iter().flatten().any(|r|overlap(r,src));
 if old_fit&&old_held{return None;}if old_fit{return Some(false);}if old_held{return Some(true);}
 let pin=source_pin(src)?;Some(pin.bytes().next().and_then(|b|(b as char).to_digit(16)).is_some_and(|x|x%3==0))
}
fn state_for(history:&[Value],step:&Step)->Value{
 history.iter().rev().find(|r|valid(r,STATE)&&r["body"]["predecessorRuleDigest"]==step.rule).map(|r|r["body"].clone()).unwrap_or_else(||json!({"schema":STATE,"predecessorRuleDigest":step.rule,"fitObservations":[],"fitFrontiers":[],"frozenRepresentations":[],"heldObservations":[],"activeQualifiedCandidateDigest":null,"recoverablePredecessorCandidateDigest":null,"retainedUnchangedOriginalRule":true,"historicalValuesRetained":false,"externalEffectsAuthorized":false,"activationAuthorized":false}))
}
fn dependencies(state:&Value)->BTreeSet<String>{
 ["fitObservations","fitFrontiers","frozenRepresentations","heldObservations"].into_iter().flat_map(|key|state[key].as_array().into_iter().flatten()).flat_map(roots).chain(computed_relation::dependencies(&state["computedRelationEvolution"])).collect()
}
fn persist(history:&mut Vec<Value>,mut state:Value){
 history.retain(|r|!(valid(r,STATE)&&r["body"]["predecessorRuleDigest"]==state["predecessorRuleDigest"]));
 let deps=dependencies(&state);if deps.is_empty(){return;}state["sourceDependencies"]=json!(deps);history.push(seal(state));
}
fn put_source_record(state:&mut Value,key:&str,record:Value){
 let rows=state[key].as_array_mut().expect("native representation state initialized");let b=&record["body"];
 rows.retain(|r|!(r["body"]["originalSourceIdentity"]==b["originalSourceIdentity"]&&r["body"]["candidateDigest"]==b["candidateDigest"]));rows.push(record);
}
fn primary_scope(src:&Source,step:&Step)->Value{let mut b=source_scope(src,step);b["predecessorRuleDigest"]=json!(step.rule);b["historicalValuesRetained"]=json!(false);b["externalEffectsAuthorized"]=json!(false);b["activationAuthorized"]=json!(false);b}
fn gap(src:&Source,step:&Step,p:&search::Problem,state:&str)->Value{
 json!({"originalSourceIdentity":source_key(src),"sourceId":src.id,"sourceScopeDigest":src.scope,"predecessorRuleDigest":step.rule,"actualIncumbentConflictingContextGroups":p.conflict_groups,"actualOriginalObservedOutcomeRows":p.known,"actualMissingOriginalOutcomeRows":p.missing,"actualMissingIncumbentCoordinateObservation":p.observation_gap,"actualIndistinguishableContradictoryOriginalRows":p.indistinguishable,"actualGapClassification":state,"originalSourcePins":src.pins,"actualWorldOutcomeEstablished":false,"externalEffectsAuthorized":false})
}
fn compact(assessment:&Value,include_exact_cases:bool)->Value{
 let mut v=assessment.clone();let object=v.as_object_mut().unwrap();object.remove("currentConditionalRepairedInferences");if !include_exact_cases{object.remove("actualExactContextRepresentationCaseComparisons");}v
}
fn candidate_id(step:&Step,spec:&Value)->String{hash(&json!([step.rule,spec]).to_string())}
/// The exact independent fitting cohort selects one representation from
/// source-bound conflict solutions. Held records are excluded entirely;
/// another candidate can be frozen only from genuinely new fit evidence.
fn freeze_candidate(state:&mut Value,step:&Step){
 let mut by_candidate=BTreeMap::<String,Vec<(&Value,&Value)>>::new();
 for obs in state["fitObservations"].as_array().into_iter().flatten().filter(|r|valid(r,FIT)&&r["body"]["actualFitConflictSearchComplete"]==true){
  for candidate in obs["body"]["actualFitInventedRepresentations"].as_array().into_iter().flatten(){if candidate["actualFitComparison"]["candidateQualifiedOnCurrentOriginalSource"]!=true{continue;}if let Some(id)=candidate["candidateDigest"].as_str(){by_candidate.entry(id.into()).or_default().push((obs,candidate));}}
 }
 let mut choices=Vec::new();for(id,mut evidence)in by_candidate{evidence.sort_by_key(|(r,_)|r["body"]["originalSourceIdentity"].as_str().unwrap_or("").to_owned());let mut content=BTreeSet::<String>::new();let mut sources=BTreeSet::new();let mut domains=BTreeSet::new();let mut deps=BTreeSet::new();let mut witness=Vec::new();let mut repaired=0u64;let mut spec=Value::Null;
  for (r,candidate)in evidence{let b=&r["body"];let p=pins(r);if p.is_empty()||!content.is_disjoint(&p)||b["originalSourceId"].as_str().is_none_or(|id|sources.contains(id)){continue;}if spec.is_null(){spec=candidate["specification"].clone();}else if spec!=candidate["specification"]{continue;}content.extend(p);sources.insert(b["originalSourceId"].as_str().unwrap().to_owned());domains.insert(b["originalSourceDomain"].as_str().unwrap_or("").to_owned());deps.extend(roots(r));repaired+=candidate["actualFitComparison"]["actualRepairedRows"].as_u64().unwrap_or(0);
   witness.push(json!({"actualOriginalFitObservationDigest":r["digest"],"originalSourceIdentity":b["originalSourceIdentity"],"originalSourceId":b["originalSourceId"],"originalSourceSha256":b["originalSourceSha256"],"originalSourceScopeDigest":b["originalSourceScopeDigest"],"originalSourceContentPins":b["originalSourceContentPins"],"originalSourceDomain":b["originalSourceDomain"],"actualFitComparison":candidate["actualFitComparison"],"sourceDependencies":b["sourceDependencies"]}));
  }
  if domains.len()<2||sources.len()<2||spec.is_null(){continue;}
  let width=spec["contextCoordinateDescriptors"].as_array().map_or(usize::MAX,Vec::len);let score=(domains.len(),sources.len(),repaired,std::cmp::Reverse(width));
  let body=json!({"schema":FROZEN,"candidateDigest":id,"predecessorRuleDigest":step.rule,"specification":spec,"actualFrozenFitWitnesses":witness,"actualFitSourceDomains":domains,"actualFitSourceRoots":sources,"actualFitSourceContentPins":content,"actualOriginalPredecessorContentPins":step.history,"sourceDependencies":deps,"actualFrozenBeforeIndependentHeldOutcomeEvaluation":true,"actualRootRepresentationRemainsRecoverable":true,"historicalValuesRetained":false,"externalEffectsAuthorized":false,"activationAuthorized":false});
  choices.push((score,seal(body)));
 }
 choices.sort_by(|a,b|b.0.cmp(&a.0));let Some((score,chosen))=choices.first()else{return;};if choices.iter().filter(|(other,_)|other==score).count()!=1{return;}
 let previous=state["frozenRepresentations"].as_array().cloned().unwrap_or_default();
 if previous.iter().any(|r|r["body"]["candidateDigest"]==chosen["body"]["candidateDigest"]){return;}
 let consumed=previous.iter().flat_map(|r|strings(&r["body"]["actualFitSourceContentPins"])).chain(state["heldObservations"].as_array().into_iter().flatten().flat_map(pins)).collect::<BTreeSet<_>>();
 if !previous.is_empty()&&!chosen["body"]["actualFrozenFitWitnesses"].as_array().into_iter().flatten().any(|r|strings(&r["originalSourceContentPins"]).is_disjoint(&consumed)){return;}
 state["frozenRepresentations"].as_array_mut().unwrap().push(chosen.clone());
}
fn held_class(e:&Value)->&'static str{if e["candidateQualifiedOnCurrentOriginalSource"]==true{"pass"}else if e["actualAugmentedCoordinatesStillContradictory"]==true||e["actualRegressedRows"].as_u64().unwrap_or(0)>0{"counterexample"}else{"observation-coverage-unresolved"}}
fn held_compare(state:&mut Value,src:&Source,step:&Step,problem:&search::Problem,work:&mut u64,memory:u64,c:&AtomicBool)->Result<bool,String>{
 let frozen=state["frozenRepresentations"].as_array().cloned().unwrap_or_default();let earlier=state["heldObservations"].as_array().cloned().unwrap_or_default();let mut all_done=true;
 for(i,candidate)in frozen.iter().enumerate(){stop(c)?;if *work==0{all_done=false;break;}if !valid(candidate,FROZEN){continue;}let b=&candidate["body"];let fit_pins=strings(&b["actualFitSourceContentPins"]);let fit_roots=strings(&b["actualFitSourceRoots"]);
  if !fit_pins.is_disjoint(&src.pins)||fit_roots.contains(&src.id)||earlier.iter().any(|w|same(w,src)&&w["body"]["candidateDigest"]==b["candidateDigest"]&&w["body"]["actualCurrentComparison"]["actualExactContextResolutionCaseCoverageComplete"]==true&&w["body"]["actualCurrentComparison"]["actualExactContextRepresentationCaseComparisons"].is_array()){continue;}
  let selected=match search::instantiate(src,problem,&b["specification"],work,memory,c){Ok(Some(v))=>v,Ok(None)=>continue,Err(e)if e.starts_with("E_RESOURCE")=>{all_done=false;break;},Err(e)=>return Err(e)};
  let assessment_work=(src.rows.len()as u64).saturating_mul((step.input.len()+selected.len()+1)as u64).saturating_mul(4).saturating_add((src.rows.len()as u64).saturating_mul(src.rows.len()as u64).saturating_mul(2));if assessment_work>*work{all_done=false;break;}*work-=assessment_work;
  let assessment=search::assessment(src,step,problem,&selected,b["candidateDigest"].as_str());
  let historical=earlier.iter().any(|r|overlap(r,src)&&frozen[..i].iter().any(|prior|prior["body"]["candidateDigest"]==r["body"]["candidateDigest"]));
  let old_mode=earlier.iter().find(|r|same(r,src)&&r["body"]["candidateDigest"]==b["candidateDigest"]).and_then(|r|r["body"]["actualIndependentHeldComparisonMode"].as_str());
  let exact_historical=earlier.iter().any(|r|same(r,src)&&r["body"]["candidateDigest"]!=b["candidateDigest"]&&frozen[..i].iter().any(|prior|prior["body"]["candidateDigest"]==r["body"]["candidateDigest"]));
  let overlapping_revision=earlier.iter().any(|r|overlap(r,src)&&!same(r,src));
  let mode=old_mode.unwrap_or(if exact_historical{"historical-regression-only"}else if historical||overlapping_revision{"source-revision-overlap-unqualified"}else{"fresh-source-disjoint"});
  let historical_receipts=if mode=="historical-regression-only"{state["heldObservations"].as_array().into_iter().flatten().filter(|r|same(r,src)&&r["body"]["candidateDigest"]!=b["candidateDigest"]&&frozen[..i].iter().any(|prior|prior["body"]["candidateDigest"]==r["body"]["candidateDigest"])).map(|r|r["digest"].clone()).collect::<Vec<_>>()}else{Vec::new()};
  let old_observation=earlier.iter().find(|r|same(r,src)&&r["body"]["candidateDigest"]==b["candidateDigest"]);
  let mut prior_candidate_pins=fit_pins.clone();let mut prior_candidate_roots=fit_roots.clone();let mut prior_baseline_pins=step.history.clone();let mut prior_baseline_roots=step.roots.clone();
  for old in earlier.iter().filter(|r|!same(r,src)){let old_pins=pins(old);prior_baseline_pins.extend(old_pins.iter().cloned());if let Some(root)=old["body"]["originalSourceId"].as_str(){prior_baseline_roots.insert(root.into());}
   if old["body"]["candidateDigest"]==b["candidateDigest"]{prior_candidate_pins.extend(old_pins);if let Some(root)=old["body"]["originalSourceId"].as_str(){prior_candidate_roots.insert(root.into());}}
  }
  if let Some(old)=old_observation.filter(|r|r["body"]["actualPriorCandidateAssessmentContentPins"].is_array()&&r["body"]["actualPriorBaselineAssessmentContentPins"].is_array()){
   prior_candidate_pins=strings(&old["body"]["actualPriorCandidateAssessmentContentPins"]);prior_candidate_roots=strings(&old["body"]["actualPriorCandidateAssessmentSourceRoots"]);prior_baseline_pins=strings(&old["body"]["actualPriorBaselineAssessmentContentPins"]);prior_baseline_roots=strings(&old["body"]["actualPriorBaselineAssessmentSourceRoots"]);
  }
  let mut body=primary_scope(src,step);body["schema"]=json!(HELD);body["candidateDigest"]=b["candidateDigest"].clone();body["actualFrozenRepresentationDigest"]=candidate["digest"].clone();body["actualIndependentHeldComparisonMode"]=json!(mode);body["actualHistoricalPriorSourceComparisonDigests"]=json!(historical_receipts);body["actualPriorCandidateAssessmentContentPins"]=json!(prior_candidate_pins);body["actualPriorCandidateAssessmentSourceRoots"]=json!(prior_candidate_roots);body["actualPriorBaselineAssessmentContentPins"]=json!(prior_baseline_pins);body["actualPriorBaselineAssessmentSourceRoots"]=json!(prior_baseline_roots);body["actualOriginalIncumbentMechanismArtifactIdentity"]=json!(crate::cognition::experience_kernel::representation_case_identity::baseline_artifact(&step.rule));body["actualOriginalIncumbentSourcePins"]=json!(step.history);body["actualCurrentComparison"]=compact(&assessment,true);body["actualIndependentObservedRepresentationOutcome"]=json!(held_class(&assessment));body["actualRoleInstantiationUsedOutcomeLabels"]=json!(false);body["actualFrozenSpecificationUnchanged"]=json!(true);
  put_source_record(state,"heldObservations",seal(body));
 }
 Ok(all_done)
}
fn qualification(state:&Value,candidate:&Value,exclude:Option<&Source>)->Option<Value>{
 if !valid(candidate,FROZEN){return None;}let b=&candidate["body"];let mut content=strings(&b["actualFitSourceContentPins"]);let mut source_ids=strings(&b["actualFitSourceRoots"]);let fit_domains=strings(&b["actualFitSourceDomains"]);
 if content.is_empty()||fit_domains.len()<2||exclude.is_some_and(|src|source_ids.contains(&src.id)||!content.is_disjoint(&src.pins)){return None;}
 let mut portable_inputs=BTreeSet::new();let mut portable_widths=BTreeSet::new();let mut portable_complete=true;let mut portable_sources=Vec::new();
 let portable_source=|r:&Value|->Option<Value>{let primary=r["originalSourceSha256"].as_str().filter(|p|p.len()==64)?;let scope=r["originalSourceScopeDigest"].as_str().filter(|p|p.len()==64)?;let id=r["originalSourceId"].as_str()?;let mut upstream=strings(&r["originalSourceContentPins"]);if !upstream.remove(primary){return None;}Some(json!({"sourceId":id,"sourceSha256":primary,"sourceScopeDigest":scope,"originalIndependentWitnessSha256s":upstream,"supportKind":"source-operator"}))};
 for witness in b["actualFrozenFitWitnesses"].as_array().into_iter().flatten(){let fit=&witness["actualFitComparison"];let pi=strings(&fit["actualPortableContextComputationInputPins"]);if pi.is_empty()||fit["actualOriginalBaseCoordinateCount"].as_u64().is_none(){portable_complete=false;}portable_inputs.extend(pi);if let Some(w)=fit["actualOriginalBaseCoordinateCount"].as_u64(){portable_widths.insert(w);}if let Some(source)=portable_source(witness){portable_sources.push(source);}else{portable_complete=false;}}
 let mut deps=roots(candidate);let mut positive=Vec::new();let mut independent_domains=BTreeSet::new();let mut held_pins=BTreeSet::new();let mut repaired=0u64;
 let mut rows=state["heldObservations"].as_array().into_iter().flatten().filter(|r|valid(r,HELD)&&r["body"]["candidateDigest"]==b["candidateDigest"]&&r["body"]["actualFrozenRepresentationDigest"]==candidate["digest"]).collect::<Vec<_>>();rows.sort_by_key(|r|r["body"]["originalSourceIdentity"].as_str().unwrap_or("").to_owned());
 for row in rows{let r=&row["body"];let p=pins(row);if p.is_empty()||exclude.is_some_and(|src|overlap(row,src)){continue;}
  // A true original outcome contradiction remains relevant even when its
  // source is not independent enough to count as another successful case.
  if r["actualIndependentObservedRepresentationOutcome"]=="counterexample"{return None;}
  let current=&r["actualCurrentComparison"];let pi=strings(&current["actualPortableContextComputationInputPins"]);if pi.is_empty()||current["actualOriginalBaseCoordinateCount"].as_u64().is_none(){portable_complete=false;}portable_inputs.extend(pi);if let Some(w)=current["actualOriginalBaseCoordinateCount"].as_u64(){portable_widths.insert(w);}
  if r["actualIndependentObservedRepresentationOutcome"]!="pass"||r["actualIndependentHeldComparisonMode"]!="fresh-source-disjoint"||!p.is_disjoint(&content)||r["originalSourceId"].as_str().is_none_or(|id|source_ids.contains(id)){continue;}
  source_ids.insert(r["originalSourceId"].as_str().unwrap().to_owned());held_pins.extend(p.iter().cloned());content.extend(p);deps.extend(roots(row));independent_domains.insert(r["originalSourceDomain"].as_str().unwrap_or("").to_owned());repaired+=r["actualCurrentComparison"]["actualRepairedRows"].as_u64().unwrap_or(0);positive.push(row["digest"].clone());if let Some(source)=portable_source(r){portable_sources.push(source);}else{portable_complete=false;}
 }
 if positive.is_empty()||!independent_domains.iter().any(|d|!fit_domains.contains(d)){return None;}
 Some(json!({"candidateDigest":b["candidateDigest"],"actualFrozenRepresentationDigest":candidate["digest"],"actualInventedRepresentation":b["specification"],"recoverablePredecessorRuleDigest":b["predecessorRuleDigest"],"fitOutcomeWitnessDigests":b["actualFrozenFitWitnesses"].as_array().into_iter().flatten().map(|r|r["actualOriginalFitObservationDigest"].clone()).collect::<Vec<_>>(),"independentHeldOutcomeWitnessDigests":positive,"actualFitSourceContentPins":b["actualFitSourceContentPins"],"actualHeldSourceContentPins":held_pins,"actualAllQualificationContentPins":content,"sourceDependencies":deps,"heldActualRepairedRows":repaired,"actualPortableOriginalSourceEvidence":if portable_complete&&portable_widths.len()==1{json!(portable_sources)}else{Value::Null},"actualOriginalPredecessorContentPins":b["actualOriginalPredecessorContentPins"],"actualPortableContextComputationInputPins":if portable_complete&&portable_widths.len()==1{json!(portable_inputs)}else{Value::Null},"actualOriginalBaseCoordinateCount":if portable_complete&&portable_widths.len()==1{json!(portable_widths.first())}else{Value::Null},"fitEligible":true,"qualified":true,"historicalValuesRetained":false,"externalEffectsAuthorized":false,"activationAuthorized":false}))
}
/// Preserve every previous successful scoped comparison when considering
/// a successor. New qualification is not grounds for replacement unless
/// an actual matched independent source establishes a new repair.
fn refresh_active(state:&mut Value){
 let candidates=state["frozenRepresentations"].as_array().cloned().unwrap_or_default();
 let old_id=state["activeQualifiedCandidateDigest"].as_str().map(str::to_owned);
 let basis=hash(&json!([candidates.iter().map(|r|&r["digest"]).collect::<Vec<_>>(),state["heldObservations"].as_array().into_iter().flatten().map(|r|&r["digest"]).collect::<Vec<_>>()]).to_string());
 let cached=&state["actualCommonContextRepresentationCompetition"];
 if !sealed(cached)||cached["body"]["actualExactRepresentationComparisonInventoryDigest"]!=basis{
  let current=seal(state.clone());let rows=retained_exact_case_witnesses(&current);
  let graph=crate::cognition::experience_kernel::selective_competence::context_representation_competition(&rows);
  let body=json!({"schema":"asterion.control.common-representation-cumulative-competition/1","actualExactRepresentationComparisonInventoryDigest":basis,"actualCommonCumulativeGraphDigest":hash(&graph.to_string()),"actualIndependentlyEstablishedDominanceComparisons":graph["actualPairedCrossContextComparisons"].as_array().into_iter().flatten().filter(|r|r["actualObservedCrossContextBehavioralDominance"]==true&&r["actualFullPreviouslyValidatedSuccessCoveragePreserved"]==true).cloned().collect::<Vec<_>>(),"actualRecoverablePredecessorProposals":graph["actualRecoverablePredecessorProposals"],"actualGlobalReplacementAuthorityGranted":false,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
  state["actualCommonContextRepresentationCompetition"]=seal(body);
 }
 let common=state["actualCommonContextRepresentationCompetition"]["body"]["actualIndependentlyEstablishedDominanceComparisons"].as_array().cloned().unwrap_or_default();
 if state["actualMostRecentCommonCumulativeSuccessorComparison"].is_object()&&!common.iter().any(|r|r==&state["actualMostRecentCommonCumulativeSuccessorComparison"]){state["actualMostRecentCommonCumulativeSuccessorComparison"]=Value::Null;}
 if let Some(old)=old_id{
  let Some(prior)=candidates.iter().find(|r|r["body"]["candidateDigest"]==old)else{return;};let prior_held=state["heldObservations"].as_array().into_iter().flatten().filter(|r|valid(r,HELD)&&r["body"]["candidateDigest"]==old).collect::<Vec<_>>();
  let old_success=prior_held.iter().filter(|r|r["body"]["actualIndependentObservedRepresentationOutcome"]=="pass").map(|r|r["body"]["originalSourceIdentity"].as_str().unwrap_or("")).collect::<BTreeSet<_>>();
  let mut successors=Vec::new();
  for challenger in candidates.iter().filter(|r|r["body"]["candidateDigest"]!=old){
   if qualification(state,challenger,None).is_none()||!valid(challenger,FROZEN){continue;}
   let id=&challenger["body"]["candidateDigest"];let now=state["heldObservations"].as_array().into_iter().flatten().filter(|r|valid(r,HELD)&&r["body"]["candidateDigest"]==*id).collect::<Vec<_>>();
   // Older aggregate success scopes remain protected until their exact
   // original case witnesses have been reopened; the shared graph may
   // never silently discard earlier known success because it is legacy.
   let preserved=old_success.iter().all(|scope|now.iter().any(|r|r["body"]["originalSourceIdentity"]==*scope&&r["body"]["actualIndependentObservedRepresentationOutcome"]=="pass"));
   let comparison=common.iter().find(|r|r["candidateArtifact"]==*id&&r["incumbentArtifact"]==old&&r["actualNewIndependentSourceGainCasePins"].as_array().is_some_and(|a|!a.is_empty()));
   let new_fit=challenger["body"]["actualFrozenFitWitnesses"].as_array().into_iter().flatten().any(|w|!strings(&w["originalSourceContentPins"]).is_subset(&strings(&prior["body"]["actualFitSourceContentPins"])));
   if preserved&&new_fit{if let Some(comparison)=comparison{successors.push((id.clone(),comparison.clone()));}}
  }
  let maximal=successors.iter().filter(|(candidate,_)|!successors.iter().any(|(other,_)|other!=candidate&&common.iter().any(|r|r["candidateArtifact"]==*other&&r["incumbentArtifact"]==*candidate))).collect::<Vec<_>>();
  if let [(id,comparison)]=maximal.as_slice(){state["recoverablePredecessorCandidateDigest"]=json!(old);state["activeQualifiedCandidateDigest"]=id.clone();state["actualMostRecentCommonCumulativeSuccessorComparison"]=comparison.clone();}
 }else{
  let qualified=candidates.iter().filter(|r|qualification(state,r,None).is_some()).collect::<Vec<_>>();
  // Without an incumbent, a source-qualified original candidate can be
  // used. Do not rank incomparable independently useful representations
  // by a lexical tie or by raw evidence volume.
  let undominated=qualified.iter().filter(|r|!qualified.iter().any(|other|other["body"]["candidateDigest"]!=r["body"]["candidateDigest"]&&common.iter().any(|c|c["candidateArtifact"]==other["body"]["candidateDigest"]&&c["incumbentArtifact"]==r["body"]["candidateDigest"]))).collect::<Vec<_>>();
  if let [first]=undominated.as_slice(){state["activeQualifiedCandidateDigest"]=first["body"]["candidateDigest"].clone();}
 }
}
fn preferred(state:&Value,src:&Source)->Option<(Value,Value)>{
 for key in ["activeQualifiedCandidateDigest","recoverablePredecessorCandidateDigest"]{let id=&state[key];if id.is_null(){continue;}if let Some(candidate)=state["frozenRepresentations"].as_array().into_iter().flatten().find(|r|r["body"]["candidateDigest"]==*id){if let Some(mut q)=qualification(state,candidate,Some(src)){q["actualCurrentCommonCumulativeCompetitionDigest"]=state["actualCommonContextRepresentationCompetition"]["digest"].clone();q["actualMostRecentCommonCumulativeSuccessorComparison"]=state["actualMostRecentCommonCumulativeSuccessorComparison"].clone();return Some((candidate.clone(),q));}}}None
}
fn advance_computed_state(src:&Source,step:&Step,state:&mut Value,partition:Option<bool>,donors:&[Value],cursors:&mut serde_json::Map<String,Value>,work:&mut u64,memory:u64,reports:&mut Vec<Value>,diagnostics:&mut Vec<Value>,c:&AtomicBool)->Result<bool,String>{
 let key=hash(&json!([source_key(src),step.rule]).to_string());let prior=cursors.get(&key).cloned().unwrap_or(Value::Null);if *work==0&&prior["done"]!=true{return Ok(false);}
 let fresh_source_to_all=!state["heldObservations"].as_array().into_iter().flatten().any(|r|overlap(r,src));let found=computed_relation::advance(src,step,&mut state["computedRelationEvolution"],partition,fresh_source_to_all,donors,&prior,work,memory,c)?;if found.report.is_object(){reports.push(found.report);}diagnostics.push(json!({"sourceId":src.id,"originalSourceIdentity":source_key(src),"predecessorRuleDigest":step.rule,"actualComputedPeerRelationDiscovery":found.diagnostics}));cursors.insert(key,found.cursor);Ok(found.complete)
}
/// Shared retained executable inventory is consulted only when an original
/// fitting source has exposed an actual representational deficiency.
fn composition_operands(s:&Interaction,history:&[Value],work: &mut Option<Vec<Value>>)->Result<Vec<Value>,String>{
 if work.is_none(){let mut found=computed_relation::retained_work_operands(&s.discourse["nativeComputationSkillCatalog"])?;found.extend(computed_relation::retained_work_operands(&s.project_competence_catalog["capsules"])?);*work=Some(found);}
 let mut found=work.as_ref().unwrap().clone();found.extend(computed_relation::retained_peer_operands(history.iter().filter(|h|valid(h,STATE)).filter_map(|h|h["body"].get("computedRelationEvolution")))?);Ok(found)
}
pub(super) fn evaluate(s:&mut Interaction,sources:&BTreeMap<String,(Source,Vec<Step>)>,history:&mut Vec<Value>,prior_computed:&Value,grant:&Value,c:&AtomicBool)->Result<(Vec<Value>,Vec<Value>,bool,Value),String>{
 let allocation=grant["work"].as_u64().unwrap_or(10000)/3;let mut work=allocation;let mut computed_work=allocation;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4;let mut reports=Vec::new();let mut diagnostics=Vec::new();let mut complete=true;
 // Owned executable learning frontiers belong to the exact current objective
 // continuation, never to durable value-free representation evidence.
 let mut computed_cursors=prior_computed.as_object().cloned().unwrap_or_default();let mut work_operands:Option<Vec<Value>>=None;
 for (src,steps) in sources.values(){for step in steps.iter().filter(|r|r.relation=="minimal-joint-context-determines-role"){
  stop(c)?;if steps.iter().filter(|r|r.rule==step.rule).count()!=1{continue;}
  let mut state=state_for(history,step);let partition=fresh_partition(src,&state);let existing_computed=!state["computedRelationEvolution"].is_null();
  let mut donors=Vec::new();if existing_computed&&partition==Some(false){donors=composition_operands(s,history,&mut work_operands)?;}
  if existing_computed&&!advance_computed_state(src,step,&mut state,partition,&donors,&mut computed_cursors,&mut computed_work,memory,&mut reports,&mut diagnostics,c)?{complete=false;}
  if work==0{complete=false;persist(history,state);continue;}
  let construct=partition==Some(false)&&!state["fitObservations"].as_array().into_iter().flatten().any(|r|valid(r,FIT)&&same(r,src));
  let problem=match search::problem(src,step,&mut work,memory,construct,c){Ok(problem)=>problem,Err(e)if e.starts_with("E_RESOURCE")=>{complete=false;diagnostics.push(json!({"originalSourceIdentity":source_key(src),"sourceId":src.id,"predecessorRuleDigest":step.rule,"actualGapClassification":"original-context-representation-analysis-resource-deferred","actualResourceBlocker":e,"externalEffectsAuthorized":false}));persist(history,state);continue;},Err(e)=>return Err(e)};
  let category=if partition==Some(true)&&problem.conflict_groups>0{"held-source-context-representation-comparison-not-construction"}else if problem.indistinguishable{"indistinguishable-observed-outcomes-require-new-information"}else if problem.conflict_groups>0&&!problem.clauses.is_empty(){"missing-distinguishing-representation-coordinates"}else if problem.observation_gap||problem.missing>0{"missing-original-observation-not-representation-failure"}else if !construct&&problem.conflict_groups>0{"previously-observed-representation-conflict"}else{"no-demonstrated-incumbent-representation-conflict"};
  diagnostics.push(gap(src,step,&problem,category));
  // Literal context keys and a genuinely computed peer relation are
  // complementary. A productive relation enters only on a real missing
  // representation gap, or when an existing computed candidate warrants
  // fresh source evaluation. Never replace a successful literal mechanism
  // solely because a deeper program happens to exist.
  if !existing_computed&&partition==Some(false)&&problem.conflict_groups>=2&&(problem.indistinguishable||problem.clauses.is_empty()){
   donors=composition_operands(s,history,&mut work_operands)?;
   if !advance_computed_state(src,step,&mut state,partition,&donors,&mut computed_cursors,&mut computed_work,memory,&mut reports,&mut diagnostics,c)?{complete=false;}
  }
  if let Some(held)=partition{if held{
   if !held_compare(&mut state,src,step,&problem,&mut work,memory,c)?{complete=false;}
  }else if problem.conflict_groups>=2&&!problem.indistinguishable&&!state["fitObservations"].as_array().into_iter().flatten().any(|r|valid(r,FIT)&&same(r,src)){
   let prior_row=state["fitFrontiers"].as_array().into_iter().flatten().find(|r|same(r,src)&&valid(r,FIT)).map(|r|r["body"].clone()).unwrap_or(Value::Null);
   let prior=&prior_row["actualConflictSearchCursor"];let found=search::search(&problem,prior,work,memory,c)?;work=work.saturating_sub(found.used);
   let mut pending=primary_scope(src,step);pending["schema"]=json!(FIT);pending["actualConflictSearchCursor"]=found.cursor;pending["actualFitConflictSearchComplete"]=json!(false);
   if found.complete{
    let mut candidates=prior_row["actualCompletedFitCandidateComparisons"].as_array().cloned().unwrap_or_default();let mut at=prior_row["actualFitAssessmentAt"].as_u64().unwrap_or(0)as usize;
    if at>found.solutions.len(){return Err("E_INTEGRITY: original context representation candidate assessment frontier".into());}
    while let Some(selected)=found.solutions.get(at){
     let cost=(src.rows.len()as u64).saturating_mul((selected.len()+step.input.len()+1+selected.len().saturating_mul(selected.len()))as u64).saturating_mul(5);if cost>work{break;}
     let Some(spec)=search::specification(src,&problem,selected)else{work-=cost;at+=1;continue;};let mut remaining=work.saturating_sub(cost);
     let unique=match search::instantiate(src,&problem,&spec,&mut remaining,memory,c){Ok(Some(v))=>v==*selected,Ok(None)=>false,Err(e)if e.starts_with("E_RESOURCE")=>{work=remaining;break;},Err(e)=>return Err(e)};
     work=remaining;at+=1;if !unique{continue;}
     let assessment=search::assessment(src,step,&problem,selected,None);
     if assessment["candidateQualifiedOnCurrentOriginalSource"]==true{candidates.push(json!({"candidateDigest":candidate_id(step,&spec),"specification":spec,"actualFitComparison":compact(&assessment,false)}));}
    }
    if at==found.solutions.len(){candidates.sort_by_key(Value::to_string);candidates.dedup();let mut body=primary_scope(src,step);body["schema"]=json!(FIT);body["actualFitConflictSearchComplete"]=json!(true);body["actualFitInventedRepresentations"]=json!(candidates);body["actualOriginalConflictGroupCount"]=json!(problem.conflict_groups);put_source_record(&mut state,"fitObservations",seal(body));state["fitFrontiers"].as_array_mut().unwrap().retain(|r|!same(r,src));freeze_candidate(&mut state,step);}else{complete=false;pending["actualFitAssessmentAt"]=json!(at);pending["actualCompletedFitCandidateComparisons"]=json!(candidates);put_source_record(&mut state,"fitFrontiers",seal(pending));}
   }else{complete=false;pending["actualResourceBlocker"]=found.blocker;put_source_record(&mut state,"fitFrontiers",seal(pending));}
  }}
  refresh_active(&mut state);
  if let Some((candidate,qualification))=preferred(&state,src){
   match search::instantiate(src,&problem,&candidate["body"]["specification"],&mut work,memory,c){
    Ok(Some(selected))=>{let cost=(src.rows.len()as u64).saturating_mul((selected.len()+step.input.len()+1)as u64).saturating_mul(4);if cost<=work{work-=cost;let current=search::assessment(src,step,&problem,&selected,None);if current["actualCurrentConditionalSourceRowsCompletelySupported"]==true{
     reports.push(json!({"sourceId":src.id,"sourceScopeDigest":src.scope,"currentSourceCollectionPointer":src.path,"originalCurrentSourcePins":src.pins,"candidateQualification":qualification,"currentCandidateComparison":current,"uniquelyPreferredOnFitEvidence":true,"actualInventedMultiCoordinateRepresentation":true,"actualCurrentSourceExcludedFromPriorQualification":true}));
    }}else{complete=false;}},
    Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")=>complete=false,Err(e)=>return Err(e),
   }
  }
  persist(history,state);
 }if !complete&&work==0&&computed_work==0{break;}}
 reports.retain(|r|r["actualComputedContextPeerRelation"]!=true||history.iter().any(|h|valid(h,STATE)&&h["body"]["predecessorRuleDigest"]==r["actualIndependentPredecessorRuleDigest"]&&computed_relation::still_qualified(&h["body"]["computedRelationEvolution"],&r["candidateQualification"]["candidateDigest"])));
 s.total_work=s.total_work.saturating_add(allocation.saturating_sub(work)).saturating_add(allocation.saturating_sub(computed_work));Ok((reports,diagnostics,complete,json!(computed_cursors)))
}
/// Source withdrawal selectively removes dependent fitting, comparison
/// and frozen records, retaining source-disjoint predecessors and study
/// evidence. No withdrawn source can remain a qualification anchor.
pub(in crate::cognition::workspace) fn retract_history(history:&mut Vec<Value>,removed:&BTreeSet<String>){
 if removed.is_empty(){return;}let old=history.iter().filter(|r|valid(r,STATE)&&!roots(r).is_disjoint(removed)).cloned().collect::<Vec<_>>();
 for state in old{let mut b=state["body"].clone();computed_relation::retract(&mut b["computedRelationEvolution"],removed);for key in ["fitObservations","fitFrontiers","frozenRepresentations","heldObservations"]{if let Some(rows)=b[key].as_array_mut(){rows.retain(|r|roots(r).is_disjoint(removed));}}
  let still=b["frozenRepresentations"].as_array().into_iter().flatten().map(|r|r["body"]["candidateDigest"].as_str().unwrap_or("").to_owned()).collect::<BTreeSet<_>>();
  b["heldObservations"].as_array_mut().unwrap().retain(|r|r["body"]["candidateDigest"].as_str().is_some_and(|id|still.contains(id)));
  for key in ["activeQualifiedCandidateDigest","recoverablePredecessorCandidateDigest"]{if b[key].as_str().is_none_or(|id|!still.contains(id)){b[key]=Value::Null;}}
  if b["activeQualifiedCandidateDigest"].is_null()&&b["recoverablePredecessorCandidateDigest"].is_string(){b["activeQualifiedCandidateDigest"]=b["recoverablePredecessorCandidateDigest"].take();}
  refresh_active(&mut b);persist(history,b);
 }
}

pub(in crate::cognition::workspace) fn retained_qualified_profiles(record:&Value)->Vec<Value>{
 if !valid(record,STATE){return vec![];}let b=&record["body"];let mut result=Vec::new();for mut profile in computed_relation::retained(&b["computedRelationEvolution"]){profile["actualRetainedRepresentationStateDigest"]=record["digest"].clone();profile["actualRetentionRole"]=json!(if profile["actualRetentionRole"]=="active"{"activeComputedPeerRelation"}else{"recoverableComputedPeerRelationPredecessor"});result.push(profile);}for key in ["activeQualifiedCandidateDigest","recoverablePredecessorCandidateDigest"]{
  let id=&b[key];if id.is_null(){continue;}if let Some(candidate)=b["frozenRepresentations"].as_array().into_iter().flatten().find(|r|r["body"]["candidateDigest"]==*id){
   if let Some(q)=qualification(b,candidate,None){result.push(json!({"actualRetainedRepresentationStateDigest":record["digest"],"actualQualifiedRepresentation":q,"actualRetentionRole":key}));}
  }
 }
 // Counterevidence remains visible to the common experience ledger even
 // when the previously active representation is no longer qualified.
 for row in b["heldObservations"].as_array().into_iter().flatten().filter(|r|valid(r,HELD)&&r["body"]["actualIndependentObservedRepresentationOutcome"]=="counterexample"){
  let Some(candidate)=b["frozenRepresentations"].as_array().into_iter().flatten().find(|r|valid(r,FROZEN)&&r["body"]["candidateDigest"]==row["body"]["candidateDigest"]&&r["digest"]==row["body"]["actualFrozenRepresentationDigest"])else{continue;};
  let mut content=strings(&candidate["body"]["actualFitSourceContentPins"]);let held=pins(row);if held.is_empty()||!content.is_disjoint(&held){continue;}content.extend(held);let mut deps=roots(candidate);deps.extend(roots(row));
  result.push(json!({"actualRetainedRepresentationStateDigest":record["digest"],"actualContraryRepresentationComparison":row,"candidateDigest":candidate["body"]["candidateDigest"],"actualInventedRepresentation":candidate["body"]["specification"],"recoverablePredecessorRuleDigest":candidate["body"]["predecessorRuleDigest"],"actualAllQualificationContentPins":content,"sourceDependencies":deps}));
 }
 result
}

/// Expose exact original native comparisons from both the invented and
/// original context-resolution mechanisms. These use the same masked
/// original case identity and retain independent vs historical replay
/// dispositions separately; source values never enter the common ledger.
pub(in crate::cognition::workspace) fn retained_exact_case_profiles(record:&Value)->Vec<Value>{
 use crate::cognition::experience_kernel::representation_case_identity as identity;
 if !valid(record,STATE){return vec![];}let b=&record["body"];let mut result=Vec::new();
 for row in b["heldObservations"].as_array().into_iter().flatten().filter(|r|valid(r,HELD)){
  let rb=&row["body"];let Some(candidate)=b["frozenRepresentations"].as_array().into_iter().flatten().find(|r|valid(r,FROZEN)&&r["body"]["candidateDigest"]==rb["candidateDigest"]&&r["digest"]==rb["actualFrozenRepresentationDigest"])else{continue;};
  let c=&candidate["body"];let held=pins(row);if held.is_empty(){continue;}
  let historical=rb["actualIndependentHeldComparisonMode"]=="historical-regression-only";if !historical&&rb["actualIndependentHeldComparisonMode"]!="fresh-source-disjoint"{continue;}
  let Some(cases)=rb["actualCurrentComparison"]["actualExactContextRepresentationCaseComparisons"].as_array().filter(|r|!r.is_empty())else{continue;};
  let baseline=identity::baseline_artifact(c["predecessorRuleDigest"].as_str().unwrap_or(""));
  if rb["actualOriginalIncumbentMechanismArtifactIdentity"]!=baseline{continue;}
  for (artifact,field,fit,role) in [(c["candidateDigest"].as_str().unwrap_or(""),"actualInventedContextResolutionBehavior",strings(&c["actualFitSourceContentPins"]),"invented-context-representation"),(baseline.as_str(),"actualIncumbentContextResolutionBehavior",strings(&rb["actualOriginalIncumbentSourcePins"]),"original-context-resolution-procedure")]{
   if fit.is_empty()||!fit.is_disjoint(&held){continue;}let mut exact=Vec::new();for case in cases{let row=json!({"actualExactContextRepresentationCase":case["actualExactContextRepresentationCase"],"actualContextResolutionBehavior":case[field]});
    if identity::verified_pin(&row,artifact,&fit,&held).is_some(){exact.push(row);}
   }
   if exact.is_empty(){continue;}
   let mut deps=roots(row);if role=="invented-context-representation"{deps.extend(roots(candidate));}let content=fit.union(&held).cloned().collect::<BTreeSet<_>>();
   let (prior_content,prior_roots)=if role=="invented-context-representation"{(&rb["actualPriorCandidateAssessmentContentPins"],&rb["actualPriorCandidateAssessmentSourceRoots"])}else{(&rb["actualPriorBaselineAssessmentContentPins"],&rb["actualPriorBaselineAssessmentSourceRoots"])};
   let prior_pins=strings(prior_content);let prior_source_roots=strings(prior_roots);let cohort_fresh=!historical&&fit.is_subset(&prior_pins)&&!prior_source_roots.is_empty()&&prior_pins.is_disjoint(&held)&&rb["originalSourceId"].as_str().is_some_and(|root|!prior_source_roots.contains(root));
   let mut shards=Vec::<Vec<Value>>::new();let mut shard=Vec::new();let mut bytes=0usize;for comparison in exact{let cost=comparison.to_string().len();if !shard.is_empty()&&bytes.saturating_add(cost)>32*1024{shards.push(std::mem::take(&mut shard));bytes=0;}bytes=bytes.saturating_add(cost);shard.push(comparison);}if !shard.is_empty(){shards.push(shard);}
   for (ordinal,exact) in shards.into_iter().enumerate(){let receipt_body=json!({"schema":"asterion.control.actual-native-context-representation-case-receipt/1","actualOriginalRepresentationHeldObservationDigest":row["digest"],"actualExactFrozenRepresentationDigest":candidate["digest"],"actualOriginalRepresentationContract":c["predecessorRuleDigest"],"actualMechanismArtifactIdentity":artifact,"actualMechanismRole":role,"constructionContentPins":fit,"independentHeldContentPins":held,"actualIndependentHeldComparisonMode":rb["actualIndependentHeldComparisonMode"],"actualHistoricalCoverageComparisonOnly":historical,"actualHistoricalRetentionIsIndependentGain":false,"actualHistoricalPriorSourceComparisonDigests":rb["actualHistoricalPriorSourceComparisonDigests"],"actualCompactIndependentContextRepresentationCases":exact,"actualSourceComparisonShardOrdinal":ordinal,"actualCurrentSourceCohortIdentity":rb["originalSourceIdentity"],"actualPriorMechanismAssessmentContentPins":prior_content,"actualPriorMechanismAssessmentSourceRoots":prior_roots,"actualCurrentSourceCohortWasFreshToMechanism":cohort_fresh,"actualRoleInstantiationUsedOutcomeLabels":false,"actualOriginalComparisonReceiptIsCandidateSelfReport":false,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
   let receipt=seal(receipt_body);result.push(json!({"artifactIdentity":artifact,"actualOriginalRepresentationContract":c["predecessorRuleDigest"],"actualMechanismRole":role,"actualMechanismComparisonReceipt":receipt,"actualComparisonDigest":receipt["digest"],"constructionContentPins":fit,"independentHeldContentPins":held,"actualAllQualificationContentPins":content,"sourceDependencies":deps,"actualHistoricalCoverageComparisonOnly":historical,"actualIndependentHeldComparisonMode":rb["actualIndependentHeldComparisonMode"],"actualHistoricalPriorSourceComparisonDigests":rb["actualHistoricalPriorSourceComparisonDigests"],"actualOriginalRepresentationHeldObservationDigest":row["digest"],"actualOriginalComparisonReceiptIsCandidateSelfReport":false,"actualRoleInstantiationUsedOutcomeLabels":false,"actualHistoricalRetentionIsIndependentGain":false}));}
  }
 }
 result
}

pub(in crate::cognition::workspace) fn retained_exact_case_witnesses(record:&Value)->Vec<Value>{
 let mut out=Vec::new();for profile in retained_exact_case_profiles(record){let Some(id)=profile["artifactIdentity"].as_str().filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit()))else{continue;};
  let family=json!({"kind":"native-context-representation","predecessorRuleDigest":profile["actualOriginalRepresentationContract"]});let source_roots=strings(&profile["sourceDependencies"]);let content=strings(&profile["actualAllQualificationContentPins"]);let historical=profile["actualHistoricalCoverageComparisonOnly"]==true;
  if let Some(w)=crate::cognition::experience_kernel::source_experience_witness(&family,id,&family,&source_roots,&content,&profile,if historical{"historically-replayed-context-representation-case-coverage"}else{"independently-compared-context-representation-cases"},!historical,"native-context-representation-case-comparison"){out.push(w);}
 }out
}
