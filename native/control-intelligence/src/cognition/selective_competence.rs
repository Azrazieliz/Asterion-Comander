//! Continual source-qualified mechanism competition. Same output/role
//! contract is a retrieval neighbourhood, not a proof of interchangeable
//! behavior. Replacement requires paired original held contexts, no known
//! loss, and a real improvement, or an exact existing Work comparison.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
use super::representation_case_identity as context_case;
fn historical_retention(w:&Value)->bool{if w["kind"]!="native-executable-historical-retention"||w["epistemicState"]!="historically-replayed-native-executable-retention"||w["independentQualificationEstablished"]!=false{return false;}let e=&w["originalEvidenceReceipt"];let mut body=w.clone();let Some(seal)=body.as_object_mut().and_then(|o|o.remove("witnessDigest"))else{return false;};seal==hash(&body)&&e["actualHistoricalCaseComparisonOnly"]==true&&e["historicalRegressionIsNewIndependentGain"]==false&&["actualOriginalHistoricalRegressionReceiptDigest","actualHistoricalRegressionResultDigest","actualPriorFreshIndependentQualificationDigest","actualFrozenCandidateProgramDigest"].iter().all(|k|e[*k].as_str().is_some_and(hex))}
const ORDINARY:&str="native-ordinary-source-conditional-concept";
const ORDINARY_PAIR:&str="native-ordinary-source-conditional-comparison";
fn ordinary_sealed(w:&Value)->bool{
 let e=&w["originalEvidenceReceipt"];let mut body=w.clone();let Some(seal)=body.as_object_mut().and_then(|o|o.remove("witnessDigest"))else{return false;};
 seal==hash(&body)&&e["actualOrdinaryScopedHistoryOnly"]==true&&e["conditionalMechanismNotSemanticTruth"]==true
}
fn ordinary_retention(w:&Value)->bool{
 w["kind"]==ORDINARY_PAIR&&w["epistemicState"]=="historically-replayed-source-bound-dialogue-rule"&&w["independentQualificationEstablished"]==false&&ordinary_sealed(w)&&
 w["originalEvidenceReceipt"]["actualHistoricalCoverageComparisonOnly"]==true&&w["originalEvidenceReceipt"]["actualHistoricalRetentionIsIndependentGain"]==false
}
fn ordinary_exact_primary(w:&Value)->bool{
 if w["kind"]!=ORDINARY||w["epistemicState"]!="independently-observed-source-bound-dialogue-rule"||!ordinary_sealed(w){return false;}
 let e=&w["originalEvidenceReceipt"];let fit=strings(&e["constructionContentPins"]);let held=strings(&e["independentHeldContentPins"]);
 e["actualOriginalNativeHeldCaseComparisons"].as_array().is_some_and(|r|!r.is_empty()&&r.iter().all(|c|{
   let case=&c["actualExactIndependentRelationalCase"];
   crate::cognition::semantic::relational_context_identity::verified_case_pin(case,&fit,&held).is_some()&&c["actualOriginalOutcomeWasExcludedFromInputs"]==true&&
   c["actualPredictionMatched"]==true&&c["actualObservedOutcomePolarity"].is_boolean()&&c["actualObservedOutcomePolarity"]==c["actualFrozenCandidatePrediction"]&&
   case["body"]["actualObservedCompleteOutcomeDigest"]==hash(&c["actualObservedOutcomePolarity"])&&case["body"]["canonicalOriginalFactRelationDigest"]==c["exactOriginalInputRelationDigest"]
 }))
}
fn ordinary_counter(w:&Value)->bool{w["kind"]==ORDINARY&&w["epistemicState"]=="independently-observed-source-bound-dialogue-counterexample"&&ordinary_sealed(w)}
/// A paired replay is admitted only alongside its original qualified
/// mechanism and the exact independently observed destination case.
fn ordinary_pair_link(w:&Value,index:&BTreeMap<&str,&Value>)->bool{
 let e=&w["originalEvidenceReceipt"];
 if !ordinary_sealed(w)||e["actualSameOriginalObservedCaseNotCandidateSelfReport"]!=true||e["actualOwnedProgramIndependentlyQualified"]!=false{return false;}
 let Some(primary)=e["actualPriorQualificationWitnessId"].as_str().and_then(|id|index.get(id)).copied()else{return false;};
 if !ordinary_exact_primary(primary)||primary["artifactIdentity"]!=w["artifactIdentity"]||primary["originalEvidenceReceipt"]["actualExactOrdinaryConceptBasis"]!=e["actualCandidateConceptBasis"]||
    !strings(&primary["originalEvidenceReceipt"]["constructionContentPins"]).is_subset(&strings(&e["constructionContentPins"])){return false;}
 let Some(destination)=e["actualDestinationOriginalWitnessId"].as_str().and_then(|id|index.get(id)).copied()else{return false;};
 let d=&destination["originalEvidenceReceipt"];if d["actualExactOrdinaryConceptBasis"]!=e["actualDestinationConceptBasis"]{return false;}
 let observed=&e["actualPairedExactComparison"];let case=&observed["actualExactIndependentRelationalCase"];
 let mut construction=strings(&d["constructionContentPins"]);let mut held=strings(&d["independentHeldContentPins"]);
 let original=if ordinary_exact_primary(destination){d["actualOriginalNativeHeldCaseComparisons"].as_array().into_iter().flatten().find(|r|r["actualExactIndependentRelationalCase"]==*case&&e["actualDestinationOriginalComparisonDigest"]==hash(r))}
   else if ordinary_counter(destination){construction.extend(held);held=strings(&d["actualOriginalCorrectionContentPins"]);let r=&d["actualOriginalCorrectionExactComparison"];(r["actualExactIndependentRelationalCase"]==*case&&e["actualDestinationOriginalComparisonDigest"]==hash(r)).then_some(r)}
   else{None};
 let Some(original)=original else{return false;};
 if crate::cognition::semantic::relational_context_identity::verified_case_pin(case,&construction,&held).is_none()||
    observed["actualObservedOutcomePolarity"]!=original["actualObservedOutcomePolarity"]||observed["exactOriginalInputRelationDigest"]!=original["exactOriginalInputRelationDigest"]||
    observed["actualOriginalOutcomeWasExcludedFromInputs"]!=true||!observed["actualFrozenCandidatePrediction"].is_boolean()||
    observed["actualPredictionMatched"]!=json!(observed["actualFrozenCandidatePrediction"]==observed["actualObservedOutcomePolarity"]){return false;}
 let content=strings(&e["actualOriginalDestinationCaseContentPins"]);
 if content!=strings(&case["body"]["originalIndependentSourceContentPins"])||!content.is_subset(&strings(&w["originalEvidenceContentPins"])){return false;}
 if ordinary_retention(w){return true;}
 w["epistemicState"]=="independently-compared-source-bound-dialogue-rule"&&w["independentQualificationEstablished"]==true&&
     e["actualHistoricalCoverageComparisonOnly"]==false&&e["actualNewSourceDisjointFromPriorAssessment"]==true&&content.is_disjoint(&strings(&e["actualPriorAssessmentContentPins"]))&&content==strings(&e["independentHeldContentPins"])&&
     crate::cognition::semantic::relational_context_identity::verified_case_pin(case,&strings(&e["constructionContentPins"]),&content).is_some()
}
fn qualified(w:&Value)->bool{(w["independentQualificationEstablished"]==true||historical_retention(w)||ordinary_retention(w)||context_case::historical(w)||matches!(w["kind"].as_str(),Some("native-perception-comparison"|"native-concept-observation")))&&w["historicalValuesRetained"]==false&&w["externalEffectsAuthorized"]==false&&w["artifactIdentity"].as_str().is_some_and(hex)}
fn qualified_set(rows:&[Value])->Vec<&Value>{
 let fresh=rows.iter().filter(|w|qualified(w)&&w["kind"]=="native-executable-outcome"&&w["epistemicState"]=="independent-native-success").map(|w|{let e=&w["originalEvidenceReceipt"];hash(&json!([w["artifactIdentity"],w["sourceDependencies"],e["nativeOutcomeDigest"],e["actualAssessmentDigest"]]))}).collect::<BTreeSet<_>>();
 let index=rows.iter().filter(|w|qualified(w)).filter_map(|w|Some((w["experienceId"].as_str()?,w))).collect::<BTreeMap<_,_>>();
 let upgraded=rows.iter().filter(|w|ordinary_exact_primary(w)).filter_map(|w|w["originalEvidenceReceipt"]["actualExactOrdinaryConceptBasis"].as_str()).collect::<BTreeSet<_>>();
 let context_index=context_case::fresh_index(rows);
 rows.iter().filter(|w|qualified(w)&&(!historical_retention(w)||{let e=&w["originalEvidenceReceipt"];fresh.contains(&hash(&json!([w["artifactIdentity"],w["sourceDependencies"],e["nativeOutcomeDigest"],e["actualPriorFreshIndependentQualificationDigest"]])))}))
  .filter(|w|w["kind"]!="native-context-representation-case-comparison"||context_case::fresh(w)||context_case::historical_prerequisites(w,&context_index).is_some())
  .filter(|w|w["kind"]!=ORDINARY_PAIR||ordinary_pair_link(w,&index))
  .filter(|w|w["kind"]!=ORDINARY||ordinary_sealed(w)&&
   (w["epistemicState"]!="independently-observed-source-bound-dialogue-rule"||ordinary_exact_primary(w)||!w["originalEvidenceReceipt"]["actualExactOrdinaryConceptBasis"].as_str().is_some_and(|p|upgraded.contains(p))))
  .collect()
}
fn normalized_role(v:&Value,slots:&mut BTreeMap<String,usize>)->Value{if let Some(o)=v.as_object(){let mut out=o.clone();if let Some(role)=o.get("equalityRole"){let next=slots.len();let id=*slots.entry(role.to_string()).or_insert(next);out.insert("equalityRole".into(),json!(id));}for(k,x)in o{if k!="equalityRole"{out.insert(k.clone(),normalized_role(x,slots));}}Value::Object(out)}else if let Some(a)=v.as_array(){json!(a.iter().map(|x|normalized_role(x,slots)).collect::<Vec<_>>())}else{v.clone()}}
/// Anonymous full premise shape is not the competition key: a different
/// algorithm or premise graph can establish the same required conclusion.
fn contract(w:&Value)->Option<Value>{let f=&w["typedFamily"];match w["kind"].as_str()?{
 "native-inductive-rule-outcome"|"native-acquired-relational-concept-bridge"|"native-attributed-explanation-mechanism"|"native-ordinary-source-conditional-concept"|"native-ordinary-source-conditional-comparison"=>Some(json!({"kind":"conditional-relation","conclusion":normalized_role(&f["conclusion"],&mut BTreeMap::new())})),
 "native-executable-outcome"|"native-executable-historical-retention"=>Some(json!({"kind":"native-executable-contract","inputRoles":f["inputRoles"],"outputRole":f["outputRole"]})),
 "native-qualified-observed-principle"=>Some(json!({"kind":"portable-observed-principle","qualifiedRelations":f["qualifiedRelations"]})),
 "native-concept-observation"=>Some(json!({"kind":"source-conditional-concept-revision","ruleDigest":f["ruleDigest"]})),
 "native-perception-comparison"=>Some(json!({"kind":"perception-procedure-contract","nativeFamily":f["nativeFamily"],"typedScope":f["typedScope"]})),
 "native-context-representation-case-comparison"=>Some(json!({"kind":"native-context-representation-contract","actualOriginalRepresentationContract":f["predecessorRuleDigest"]})),
 _=>None}}
pub(in crate::cognition) fn retention_contract(w:&Value)->Option<String>{contract(w).map(|c|hash(&c))}
#[derive(Default)]
struct Candidate{witnesses:BTreeSet<String>,pass:BTreeSet<String>,fail:BTreeSet<String>,contexts:BTreeMap<String,bool>,conflict:BTreeSet<String>,exact_case_sources:BTreeMap<String,BTreeSet<String>>,exact_case_witnesses:BTreeMap<String,BTreeSet<String>>,predecessors:BTreeMap<String,Value>,retention_contexts:BTreeMap<String,bool>,retention_sources:BTreeMap<String,BTreeSet<String>>,retention_witnesses:BTreeMap<String,BTreeSet<String>>,fresh_context_cohorts:BTreeMap<String,BTreeMap<String,BTreeSet<String>>>}
fn record(c:&mut Candidate,key:String,passed:bool){if c.contexts.get(&key).is_some_and(|p|*p!=passed)||c.retention_contexts.get(&key).is_some_and(|p|*p!=passed){c.conflict.insert(key.clone());}c.contexts.entry(key.clone()).or_insert(passed);if passed{c.pass.insert(key);}else{c.fail.insert(key);}}
fn exact_case(c:&mut Candidate,r:&Value,fit:&BTreeSet<String>,held:&BTreeSet<String>,passed:bool,witness_id:&str)->bool{
 if !hex(witness_id){return false;}let case=&r["actualExactIndependentRelationalCase"];
 let Some(key)=crate::cognition::semantic::relational_context_identity::verified_case_pin(case,fit,held)else{return false;};
 let body=&case["body"];
 if let Some(expected)=r["actualObservedOutcomePolarity"].as_bool(){if body["actualObservedCompleteOutcomeDigest"]!=hash(&json!(expected))||body["canonicalOriginalFactRelationDigest"]!=r["exactOriginalInputRelationDigest"]{return false;}}
 else if r["actualObservedCompleteOutcomeDigest"]!=body["actualObservedCompleteOutcomeDigest"]||r["actualMappedNativeRelationInputDigest"]!=hash(&json!([body["canonicalOriginalFactRelationDigest"],body["canonicalOriginalQueryRoleDigest"]])){return false;}

 c.exact_case_sources.entry(key.clone()).or_default().extend(strings(&case["body"]["originalIndependentSourceContentPins"]));c.exact_case_witnesses.entry(key.clone()).or_default().insert(witness_id.into());record(c,key,passed);true
}
fn cumulative_eligible(w:&Value)->bool{matches!(w["kind"].as_str(),Some("native-inductive-rule-outcome"|"native-acquired-relational-concept-bridge"|"native-attributed-explanation-mechanism"|"native-executable-outcome"|"native-executable-historical-retention"|"native-ordinary-source-conditional-concept"|"native-ordinary-source-conditional-comparison"|"native-context-representation-case-comparison"))}
fn evidence(w:&Value,c:&mut Candidate){
 let e=&w["originalEvidenceReceipt"];let fit=strings(&e["constructionContentPins"]);let held=strings(&e["independentHeldContentPins"]);let witness_id=w["experienceId"].as_str().unwrap_or("");
 c.witnesses.extend(w["experienceId"].as_str().map(str::to_owned));
 if w["kind"]=="native-context-representation-case-comparison"{
  let Some(receipt)=context_case::receipt(w)else{return;};let Some(artifact)=w["artifactIdentity"].as_str()else{return;};if !hex(witness_id){return;}
  for row in receipt["actualCompactIndependentContextRepresentationCases"].as_array().into_iter().flatten(){let Some((key,sources,passed))=context_case::verified_pin(row,artifact,&fit,&held)else{continue;};
   if context_case::historical(w){if c.contexts.get(&key).is_some_and(|p|*p!=passed)||c.retention_contexts.get(&key).is_some_and(|p|*p!=passed){c.conflict.insert(key.clone());}c.retention_contexts.entry(key.clone()).or_insert(passed);c.retention_sources.entry(key.clone()).or_default().extend(sources);c.retention_witnesses.entry(key).or_default().insert(witness_id.into());}
   else{c.exact_case_sources.entry(key.clone()).or_default().extend(sources);c.exact_case_witnesses.entry(key.clone()).or_default().insert(witness_id.into());if let Some(cohort)=context_case::verified_fresh_cohort(w,row){c.fresh_context_cohorts.entry(key.clone()).or_default().entry(cohort).or_default().insert(witness_id.into());}record(c,key,passed);}
  }return;
 }
 if w["kind"]==ORDINARY{
  if ordinary_exact_primary(w){for row in e["actualOriginalNativeHeldCaseComparisons"].as_array().into_iter().flatten(){let Some(passed)=row["actualPredictionMatched"].as_bool()else{continue;};exact_case(c,row,&fit,&held,passed,witness_id);}}
  else if ordinary_counter(w){
   let mut prior=fit.clone();prior.extend(held.iter().cloned());let correction=strings(&e["actualOriginalCorrectionContentPins"]);let row=&e["actualOriginalCorrectionExactComparison"];
   if row["actualPredictionMatched"]==false{exact_case(c,row,&prior,&correction,false,witness_id);}
  }else if w["epistemicState"]=="independently-observed-source-bound-dialogue-rule"{
   // Old qualified source observations are retained, but do not
   // establish a common comparable case until their exact identity is
   // reopened by the ordinary source-comparison acquisition.
   for r in e["actualOriginalNativeHeldCaseComparisons"].as_array().into_iter().flatten(){if r["actualPredictionMatched"]==true&&r["actualIndependentObservedOutcomeProofDigest"].as_str().is_some_and(hex){
    record(c,hash(&json!(["ordinary-legacy-case",r["actualOriginalInputRelationDigest"],r["actualIndependentObservedOutcomeProofDigest"],r["actualOriginalSourceRoots"]])),true);
   }}
  }
  return;
 }
 if w["kind"]==ORDINARY_PAIR{
  let row=&e["actualPairedExactComparison"];let Some(passed)=row["actualPredictionMatched"].as_bool()else{return;};
  if ordinary_retention(w){
   let case=&row["actualExactIndependentRelationalCase"];let Some(key)=case["digest"].as_str().filter(|p|hex(p))else{return;};
   let source=strings(&case["body"]["originalIndependentSourceContentPins"]);if !hex(witness_id)||source.is_empty(){return;}
   if c.contexts.get(key).is_some_and(|p|*p!=passed)||c.retention_contexts.get(key).is_some_and(|p|*p!=passed){c.conflict.insert(key.into());}
   c.retention_contexts.entry(key.into()).or_insert(passed);c.retention_sources.entry(key.into()).or_default().extend(source);c.retention_witnesses.entry(key.into()).or_default().insert(witness_id.into());
  }else{exact_case(c,row,&fit,&held,passed,witness_id);}
  return;
 }
 if historical_retention(w){
  let all=strings(&w["originalEvidenceContentPins"]);if !hex(witness_id){return;}
  for r in e["actualHistoricalRetentionCases"].as_array().into_iter().flatten(){let Some(key)=r["actualOriginalHistoricalCasePin"].as_str().filter(|x|hex(x))else{continue;};let content=strings(&r["actualOriginalHistoricalContentPins"]);let Some(passed)=r["actualFrozenCandidateHistoricalCaseMatched"].as_bool()else{continue;};if content.is_empty()||!content.is_subset(&all)||!content.iter().all(|p|hex(p)){continue;}
   if c.contexts.get(key).is_some_and(|p|*p!=passed)||c.retention_contexts.get(key).is_some_and(|p|*p!=passed){c.conflict.insert(key.into());}
   c.retention_contexts.entry(key.into()).or_insert(passed);c.retention_sources.entry(key.into()).or_default().extend(content);c.retention_witnesses.entry(key.into()).or_default().insert(witness_id.into());
  }return;
 }
 if w["kind"]=="native-concept-observation"&&e["actualSourceScopeDigest"].as_str().is_some_and(hex){let pins=strings(&w["originalEvidenceContentPins"]);if !pins.is_empty(){let k=hash(&json!([e["actualSourceScopeDigest"],pins]));match w["epistemicState"].as_str(){Some("supported-on-current-observations")=>record(c,k,true),Some("contradicted-on-current-observations")=>record(c,k,false),_=>{}}}}
 if w["kind"]=="native-perception-comparison"{let x=&e["exactScopedMeasuredComparison"];if x["actualSourceCoverageAndRasterObligationsPreserved"]==true&&x["actualCompleteDistinctMatchedRasterScope"]==true&&x["actualMeasuredResourceComparisonOnly"]==true&&x["actualOriginalSourceCopyPin"].as_str().is_some_and(hex)&&matches!((x["actualBetterSourceBearingPageCount"].as_u64(),x["actualOtherSourceBearingPageCount"].as_u64()),(Some(a),Some(b))if a<b){if let Some(old)=x["comparedArtifact"].as_str().filter(|x|hex(x)){let k=hash(&json!([x["actualOriginalSourceCopyPin"],x["actualOriginalObjectivePin"],x["actualProjectionDigestPair"]]));record(c,k,true);c.predecessors.insert(old.into(),json!({"actualComparisonDigest":x["actualOriginalComparisonDigest"],"actualMatchedPerceptionScope":true,"actualMeasuredResourceComparisonOnly":true,"actualKnownHistoricalCoverageEstablished":false}));}}}

 if !fit.is_empty()&&!held.is_empty()&&fit.is_disjoint(&held){
  if let Some((key,sources,passed))=super::relational_application_contract::verified_scope_comparison(w){if hex(witness_id){c.exact_case_sources.entry(key.clone()).or_default().extend(sources);c.exact_case_witnesses.entry(key.clone()).or_default().insert(witness_id.into());record(c,key,passed);}}
  for r in e["actualCompactIndependentOutcomeComparisons"].as_array().into_iter().flatten(){let Some(source)=r["sourceSha256"].as_str().filter(|x|held.contains(*x))else{continue;};let Some(input)=r["exactOriginalInputRelationDigest"].as_str().filter(|x|hex(x))else{continue;};let Some(observed)=r["actualObservedOutcomePolarity"].as_bool()else{continue;};let Some(predicted)=r["actualFrozenCandidatePrediction"].as_bool()else{continue;};if r["actualPredictionMatched"]!=json!(observed==predicted){continue;}if exact_case(c,r,&fit,&held,observed==predicted,witness_id){continue;}let key=hash(&json!([source,input,observed,r["actualContextualRoleBindingDigest"],r["actualFieldRoleBindingDigest"]]));record(c,key,observed==predicted);}
  if w["kind"]=="native-acquired-relational-concept-bridge"&&e["actualIndependentWrapperBehaviorPassed"]==true{
   // Exact structured outcome hashes are not reduced to truth polarity.
   // Shared comparison scope requires the same original source, logical
   // inputs and full expected output; no equivalence from similar shapes.
   for r in e["actualCompactIndependentWrapperComparisons"].as_array().into_iter().flatten(){
    if !r["sourceSha256"].as_str().is_some_and(|x|held.contains(x))||!r["actualMappedNativeRelationInputDigest"].as_str().is_some_and(hex)||!r["actualObservedCompleteOutcomeDigest"].as_str().is_some_and(hex)||r["actualFullOutcomeMatched"]!=true{continue;}
    if !exact_case(c,r,&fit,&held,true,witness_id){record(c,hash(&json!(["native-complete-relation-wrapper",r["sourceSha256"],r["actualMappedNativeRelationInputDigest"],r["actualObservedCompleteOutcomeDigest"]])),true);}
   }
  }
  if w["kind"]=="native-executable-outcome"{
   for r in e["actualCompactIndependentExecutableCaseComparisons"].as_array().into_iter().flatten(){
    if let Some((key,sources,passed))=super::executable_case_identity::verified_pin(r,&fit,&held){if hex(witness_id){c.exact_case_sources.entry(key.clone()).or_default().extend(sources);c.exact_case_witnesses.entry(key.clone()).or_default().insert(witness_id.into());record(c,key,passed);}}
   }
   if e["actualExactExecutableCaseCoverageEstablished"]!=true{if let Some(d)=e["actualFrozenAssessmentEvidenceDigest"].as_str().filter(|x|hex(x)){let k=hash(&json!([d,held]));match w["epistemicState"].as_str(){Some("independent-native-success")=>record(c,k,true),Some("independent-native-counterexample")=>record(c,k,false),_=>{}}}}
  }
 }
 // Exact independent comparison metadata is preserved by existing native
 // acquisition, not inferred from a numerical similarity score.
 let x=&e["exactNativeIncumbentComparison"];if w["kind"]=="native-executable-outcome"&&w["epistemicState"]=="independent-native-success"&&x["schema"]=="asterion.control.actual-fresh-executable-competence-competition/1"&&x["candidatePassedAllFreshOriginalCases"]==true&&x["newIndependentBehavioralOrMeasuredExecutionBenefitEstablished"]==true&&x["activationAuthorized"]==false&&x["externalEffectsAuthorized"]==false&&x["freshIndependentEvidenceDigest"]==e["actualFrozenAssessmentEvidenceDigest"]&&e["actualIndependentIncumbentCompetitionDigest"]==x["actualOriginalCompetitionDigest"]{
  if let Some(old)=x["exactImprovedIncumbentCapsuleDigest"].as_str().filter(|p|hex(p)){if x["actualSameFreshSourceCompetitorComparisons"].as_array().is_some_and(|a|a.iter().any(|r|r["retainedCapsuleDigest"]==old&&r["exactSameExternalRoleContract"]==true&&r["actualOriginalFitAllMatched"]==true)){c.predecessors.insert(old.into(),json!({"actualComparisonDigest":e["actualIndependentIncumbentCompetitionDigest"],"actualSameIndependentHeldEvidenceDigest":x["freshIndependentEvidenceDigest"],"actualExistingNativeWorkComparison":true,"actualKnownHistoricalCoverageEstablished":false}));}}
 }
}
/// Compare actual identical independently assessed destination cases
/// across historical retrieval families. A source kind or role vocabulary
/// is not a barrier to comparison, but similar types or unrelated source
/// cohorts can never create substitution evidence.
fn cross_context_competition(rows:&[Value])->Value{
 let mut cs=BTreeMap::<String,Candidate>::new();let mut contracts=BTreeMap::<String,BTreeSet<String>>::new();
 for w in qualified_set(rows).into_iter().filter(|w|cumulative_eligible(w)){let Some(id)=w["artifactIdentity"].as_str()else{continue;};evidence(w,cs.entry(id.into()).or_default());if let Some(contract)=retention_contract(w){contracts.entry(id.into()).or_default().insert(contract);}}
 let mut by_case=BTreeMap::<String,Vec<String>>::new();for(id,c)in &cs{for k in c.exact_case_sources.keys(){by_case.entry(k.clone()).or_default().push(id.clone());}}
 let mut pairs=BTreeSet::<(String,String)>::new();for ids in by_case.values(){for(i,a)in ids.iter().enumerate(){for b in ids.iter().skip(i+1){pairs.insert((a.clone(),b.clone()));pairs.insert((b.clone(),a.clone()));}}}
 let by_witness=rows.iter().filter_map(|w|Some((w["experienceId"].as_str()?,w))).collect::<BTreeMap<_,_>>();let context_index=context_case::fresh_index(rows);
 let mut dominated=BTreeSet::<String>::new();let mut effective=BTreeMap::<String,Vec<(String,Value)>>::new();let mut comparisons=Vec::new();
 for(candidate,incumbent)in pairs{let a=&cs[&candidate];let b=&cs[&incumbent];
  let shared=a.exact_case_sources.keys().filter(|k|b.exact_case_sources.contains_key(*k)&&!a.conflict.contains(*k)&&!b.conflict.contains(*k)).cloned().collect::<BTreeSet<_>>();
  let gains=shared.iter().filter(|k|a.pass.contains(*k)&&b.fail.contains(*k)).cloned().collect::<BTreeSet<_>>();
  let mut previously_passed=b.pass.iter().filter(|k|b.exact_case_sources.contains_key(*k)).cloned().collect::<BTreeSet<_>>();
  previously_passed.extend(b.retention_contexts.iter().filter_map(|(k,p)|p.then_some(k.clone())));
  let losses=previously_passed.iter().filter(|k|a.fail.contains(*k)||a.retention_contexts.get(*k)==Some(&false)).cloned().collect::<BTreeSet<_>>();
  let legacy=b.pass.difference(&previously_passed).cloned().collect::<BTreeSet<_>>();
  let missing=previously_passed.iter().filter(|k|!(a.exact_case_sources.contains_key(*k)&&a.pass.contains(*k)||a.retention_contexts.get(*k)==Some(&true))).cloned().collect::<BTreeSet<_>>();
  let historical_success_sources=previously_passed.iter().flat_map(|k|b.exact_case_sources.get(k).into_iter().flatten().chain(b.retention_sources.get(k).into_iter().flatten()).cloned()).collect::<BTreeSet<_>>();
  let mut simultaneous=BTreeMap::<String,String>::new();
  let independent_gains=gains.iter().filter(|k|{
   let source=&a.exact_case_sources[*k];if source.is_disjoint(&historical_success_sources){return true;}
   // A genuinely fresh original source cohort can evaluate many cases
   // together. Successes by the old mechanism within that same newly
   // opened cohort are not historical successes observed before it.
   let Some(ac)=a.fresh_context_cohorts.get(*k)else{return false;};let Some(bc)=b.fresh_context_cohorts.get(*k)else{return false;};
   for cohort in ac.keys().filter(|cohort|bc.contains_key(*cohort)){
    let prior=previously_passed.iter().filter(|case|!b.fresh_context_cohorts.get(*case).is_some_and(|cs|cs.contains_key(cohort))||b.retention_sources.contains_key(*case)).flat_map(|case|b.exact_case_sources.get(case).into_iter().flatten().chain(b.retention_sources.get(case).into_iter().flatten())).cloned().collect::<BTreeSet<_>>();
    if source.is_disjoint(&prior){simultaneous.insert((*k).clone(),cohort.clone());return true;}
   }false
  }).cloned().collect::<BTreeSet<_>>();
  let complete=!previously_passed.is_empty()&&legacy.is_empty()&&missing.is_empty()&&a.conflict.is_empty()&&b.conflict.is_empty()&&losses.is_empty();
  let improvement=complete&&!independent_gains.is_empty()&&a.fail.is_empty()&&!a.retention_contexts.values().any(|p|!*p);
  // One exact admitted comparison witness per required case and
  // mechanism is enough; preserve all formerly successful cases and
  // at least one separate independent gain before proposing replacement.
  let mut required_witnesses=BTreeSet::<String>::new();if improvement{
   let required_cases=previously_passed.iter().chain(independent_gains.iter().take(1));
   for case in required_cases{for mechanism in [a,b]{
    if let Some(cohort)=simultaneous.get(case){if let Some(row)=mechanism.fresh_context_cohorts.get(case).and_then(|cs|cs.get(cohort)).and_then(|ids|ids.first()){required_witnesses.insert(row.clone());}}
    else if let Some(row)=mechanism.exact_case_witnesses.get(case).and_then(|ids|ids.first()).or_else(||mechanism.retention_witnesses.get(case).and_then(|ids|ids.first())){required_witnesses.insert(row.clone());}
   }}
   let mut prerequisites=Vec::new();for id in &required_witnesses{if let Some(w)=by_witness.get(id.as_str()).filter(|w|w["kind"]==ORDINARY_PAIR){
    for field in ["actualPriorQualificationWitnessId","actualDestinationOriginalWitnessId"]{if let Some(p)=w["originalEvidenceReceipt"][field].as_str().filter(|v|hex(v)){prerequisites.push(p.to_owned());}}
   }if let Some(w)=by_witness.get(id.as_str()){if let Some(ids)=context_case::historical_prerequisites(w,&context_index){prerequisites.extend(ids);}}}required_witnesses.extend(prerequisites);
  }
  let mut basis=json!({"candidateArtifact":candidate,"incumbentArtifact":incumbent,"actualSameIndependentlyObservedDestinationCasePins":shared,"actualCandidateGainCasePins":gains,"actualNewIndependentSourceGainCasePins":independent_gains,"actualObservedRegressionCasePins":losses,"actualPreviouslyValidatedIncumbentSuccessCasePins":previously_passed,"actualHistoricalRetentionCasePins":a.retention_contexts.iter().filter_map(|(k,p)|p.then_some(k)).collect::<Vec<_>>(),"actualHistoricalRetentionIsIndependentGain":false,"actualMissingPreviouslyValidatedIncumbentCases":missing,"actualLegacySuccessScopesRequireExactComparableRevalidation":legacy,"actualFullPreviouslyValidatedSuccessCoveragePreserved":complete,"actualRequiredCumulativeComparisonWitnessIds":required_witnesses,"actualObservedCrossContextBehavioralDominance":improvement,"actualSourceKindsOrHistoricalContractsCanDiffer":true,"globalReplacementEstablished":false,"existingOwnerReviewRequired":true});
  if !simultaneous.is_empty(){basis["actualFreshSimultaneousContextCohortGainPins"]=json!(simultaneous);}
  if improvement{dominated.insert(incumbent.clone());effective.entry(candidate.clone()).or_default().push((incumbent.clone(),basis.clone()));}
  comparisons.push(basis);
 }
 let mut predecessors=Vec::new();for(candidate,incumbents)in effective{
  if dominated.contains(&candidate){continue;}
  // Keep exactly one recoverable predecessor when its actual validated
  // success-set subsumes every other directly improved prior candidate.
  // Incomparable predecessors retain their scopes; no scalar score or
  // lexical tie can manufacture a decision.
  let eligible=incumbents.iter().filter(|(id,_)|incumbents.iter().all(|(other,_)|{let a=&cs[other];let b=&cs[id];a.pass.iter().chain(a.retention_contexts.iter().filter_map(|(k,p)|p.then_some(k))).all(|k|b.pass.contains(k)||b.retention_contexts.get(k)==Some(&true))})).collect::<Vec<_>>();
  if eligible.len()==1{let(incumbent,basis)=eligible[0];predecessors.push(json!({"candidateArtifact":candidate,"recoverablePredecessorArtifact":incumbent,"actualCumulativeNonRegressionBasis":basis,"automaticActivationAuthorized":false}));}
 }
 let candidates=cs.iter().map(|(id,c)|json!({"artifactIdentity":id,"actualOriginalRetrievalContractDigests":contracts.get(id),"actualCumulativeIndependentSupportedCasePins":c.pass.iter().filter(|k|c.exact_case_sources.contains_key(*k)).collect::<Vec<_>>(),"actualCumulativeIndependentCounterexampleCasePins":c.fail.iter().filter(|k|c.exact_case_sources.contains_key(*k)).collect::<Vec<_>>(),"actualHistoricallyPreservedCasePins":c.retention_contexts.iter().filter_map(|(k,p)|p.then_some(k)).collect::<Vec<_>>(),"actualHistoricalRegressionCasePins":c.retention_contexts.iter().filter_map(|(k,p)|(!*p).then_some(k)).collect::<Vec<_>>(),"actualHistoricalRetentionCountsAsNewIndependentGain":false,"actualConflictingSameCasePins":c.conflict,"actualDirectlyDominatedOnRecordedCrossContextScope":dominated.contains(id),"actualKnownContradictionsRequireScopeRevision":!c.fail.is_empty()||!c.conflict.is_empty()||c.retention_contexts.values().any(|p|!*p)})).collect::<Vec<_>>();
 json!({"schema":"asterion.control.cumulative-exact-source-mechanism-competition/1","actualMechanismCandidates":candidates,"actualPairedCrossContextComparisons":comparisons,"actualRecoverablePredecessorProposals":predecessors,"actualPreviouslySupportedSourceScopesNeverReplacedWithoutExactCoverage":true,"globalReplacementAuthorized":false,"externalEffectsAuthorized":false})
}
/// Value-free, independently verified coverage components. Each component
/// retains the alternative exact source dependency cohorts that established
/// it. Unlike an opaque aggregate digest, this inventory supports recovery
/// of previously deferred evidence and precise retirement after deletion.
/// Conflicts are represented by their distinct observed outcome components;
/// reopening both automatically restores the original competing evidence.
/// Reuse the same cumulative exact-case competition for proved native
/// representational successors, without recomputing unrelated mechanism
/// applicability models during ordinary source cognition.
pub(in crate::cognition) fn context_representation_competition(rows:&[Value])->Value{cross_context_competition(rows)}
pub(in crate::cognition) fn cumulative_case_coverage_components(rows:&[Value])->BTreeMap<String,BTreeSet<BTreeSet<String>>>{
 let mut out=BTreeMap::<String,BTreeSet<BTreeSet<String>>>::new();
 for w in qualified_set(rows){
    let Some(id)=w["artifactIdentity"].as_str().filter(|v|hex(v))else{continue;};let roots=strings(&w["sourceDependencies"]);if roots.is_empty(){continue;}
    let mut keys=BTreeSet::new();
    if cumulative_eligible(w){let mut c=Candidate::default();evidence(w,&mut c);
      for key in &c.pass{keys.insert(hash(&json!([id,"supported",key])));}for key in &c.fail{keys.insert(hash(&json!([id,"opposed",key])));}
      for(key,sources)in &c.exact_case_sources{for source in sources{keys.insert(hash(&json!([id,"original-exact-case",key,source])));}}
      for(key,passed)in &c.retention_contexts{keys.insert(hash(&json!([id,"historical-retention",key,passed])));}
      for(key,sources)in &c.retention_sources{for source in sources{keys.insert(hash(&json!([id,"historical-retention-source",key,source])));}}for(key,cohorts)in &c.fresh_context_cohorts{for cohort in cohorts.keys(){keys.insert(hash(&json!([id,"fresh-simultaneous-context-cohort",key,cohort])));}}
    }
    for key in super::executable_scope_learning::macro_case_coverage_components(std::slice::from_ref(w)){keys.insert(hash(&json!(["carrier-case",key])));}
    for key in keys{out.entry(key).or_default().insert(roots.clone());}
 }out
}
pub(in crate::cognition) fn cumulative_case_coverage_pin(rows:&[Value])->String{
 let mut cs=BTreeMap::<String,Candidate>::new();for w in qualified_set(rows).into_iter().filter(|w|cumulative_eligible(w)){if let Some(id)=w["artifactIdentity"].as_str(){evidence(w,cs.entry(id.into()).or_default());}}
 hash(&json!([cs.into_iter().map(|(id,c)|{let mut row=json!([id,c.pass,c.fail,c.conflict,c.exact_case_sources,c.retention_contexts,c.retention_sources]);if !c.fresh_context_cohorts.is_empty(){row.as_array_mut().unwrap().push(json!(c.fresh_context_cohorts.into_iter().map(|(key,cohorts)|(key,cohorts.into_keys().collect::<BTreeSet<_>>())).collect::<BTreeMap<_,_>>()));}row}).collect::<Vec<_>>(),super::executable_scope_learning::macro_case_coverage_pin(rows)]))
}
pub(in crate::cognition) fn cumulative_predecessor_witnesses(rows:&[Value])->BTreeMap<String,(String,BTreeSet<String>)>{
 let graph=cross_context_competition(rows);let mut out=BTreeMap::new();for row in graph["actualRecoverablePredecessorProposals"].as_array().into_iter().flatten(){
  if let(Some(candidate),Some(incumbent))=(row["candidateArtifact"].as_str(),row["recoverablePredecessorArtifact"].as_str()){
   let required=strings(&row["actualCumulativeNonRegressionBasis"]["actualRequiredCumulativeComparisonWitnessIds"]);if !required.is_empty(){out.insert(candidate.into(),(incumbent.into(),required));}
  }
 }out
}
pub(in crate::cognition) fn build(rows:&[Value])->Value{
 let mut families=BTreeMap::<String,(Value,BTreeMap<String,Candidate>)>::new();for w in qualified_set(rows){let(Some(contract),Some(id))=(contract(w),w["artifactIdentity"].as_str())else{continue;};let(_,cs)=families.entry(hash(&contract)).or_insert_with(||(contract,BTreeMap::new()));evidence(w,cs.entry(id.into()).or_default());}
 let mut profiles=Vec::new();for(id,(contract,cs))in families{
  let mut comparisons=Vec::new();let mut dominated=BTreeSet::<String>::new();let mut effective=BTreeMap::<String,Vec<(String,Value)>>::new();
  let mut by_context=BTreeMap::<String,Vec<String>>::new();let mut pairs=BTreeSet::<(String,String)>::new();for(id,candidate)in &cs{for k in candidate.contexts.keys(){by_context.entry(k.clone()).or_default().push(id.clone());}for incumbent in candidate.predecessors.keys(){if cs.contains_key(incumbent)&&incumbent!=id{pairs.insert((id.clone(),incumbent.clone()));}}}for ids in by_context.values(){for(i,a)in ids.iter().enumerate(){for b in ids.iter().skip(i+1){pairs.insert((a.clone(),b.clone()));pairs.insert((b.clone(),a.clone()));}}}
  for(candidate,incumbent)in &pairs{let a=&cs[candidate];let b=&cs[incumbent];
   let common=a.contexts.keys().filter(|k|b.contexts.contains_key(*k)&&!a.conflict.contains(*k)&&!b.conflict.contains(*k)).cloned().collect::<BTreeSet<_>>();
   let gains=common.iter().filter(|k|a.contexts[*k]&&!b.contexts[*k]).cloned().collect::<BTreeSet<_>>();let losses=common.iter().filter(|k|!a.contexts[*k]&&b.contexts[*k]).cloned().collect::<BTreeSet<_>>();
   let missing=b.pass.difference(&a.pass).cloned().collect::<BTreeSet<_>>();let complete=!b.pass.is_empty()&&missing.is_empty()&&a.conflict.is_empty()&&b.conflict.is_empty();let observed_improvement=contract["kind"]!="conditional-relation"&&contract["kind"]!="native-executable-contract"&&contract["kind"]!="native-context-representation-contract"&&!gains.is_empty()&&losses.is_empty()&&complete&&a.fail.is_empty();
   let native=a.predecessors.get(incumbent);let scoped_native=native.is_some()&&losses.is_empty()&&a.conflict.is_empty();
   if common.is_empty()&&!scoped_native{continue;}
   let basis=json!({"candidateArtifact":candidate,"incumbentArtifact":incumbent,"actualSameHeldContextPins":common,"actualStrictBehavioralImprovementContextPins":gains,"actualRegressionContextPins":losses,"actualPreviouslySuccessfulIncumbentContextsNotPreserved":missing,"actualKnownIncumbentSuccessCoveragePreserved":complete,"actualObservedNonregressiveBehavioralDominance":observed_improvement,"actualScopedNativeWorkCompetition":native,"globalReplacementEstablished":false,"existingOwnerReviewRequired":true});
   if observed_improvement{dominated.insert(incumbent.clone());effective.entry(candidate.clone()).or_default().push((incumbent.clone(),basis.clone()));}
   comparisons.push(basis);
  }
  let preferred=cs.iter().filter(|(k,c)|!dominated.contains(*k)&&!c.pass.is_empty()&&c.conflict.is_empty()).map(|(k,_)|k.clone()).collect::<Vec<_>>();
  // Only an unambiguous directly dominated incumbent becomes a proposed
  // recoverable predecessor. Scope-specific evidence is never discarded.
  let predecessor=if preferred.len()==1{effective.get(&preferred[0]).and_then(|v|if v.len()==1{Some(json!({"candidateArtifact":preferred[0],"recoverablePredecessorArtifact":v[0].0,"actualNonregressionBasis":v[0].1,"automaticActivationAuthorized":false}))}else{None}).unwrap_or(Value::Null)}else{Value::Null};
  let candidates=cs.iter().map(|(k,c)|json!({"artifactIdentity":k,"actualIndependentWitnessIds":c.witnesses,"actualIndependentSupportedContextPins":c.pass,"actualIndependentCounterexampleContextPins":c.fail,"actualConflictingSameContextPins":c.conflict,"actualDirectlyDominatedOnRecordedScope":dominated.contains(k),"actualKnownContradictionsRequireScopeRevision":!c.fail.is_empty()||!c.conflict.is_empty()||c.retention_contexts.values().any(|p|!*p),"actualScopedExistingComparisonPredecessor":if c.predecessors.len()==1{json!({"artifactIdentity":c.predecessors.keys().next(),"basis":c.predecessors.values().next(),"globalReplacementEstablished":false,"existingOwnerReviewRequired":true})}else{Value::Null}})).collect::<Vec<_>>();
  profiles.push(json!({"contractDigest":id,"typedCompetitionContract":contract,"actualCandidates":candidates,"actualPairedCompetitionComparisons":comparisons,"actualPreferredSourceConditionedCandidateArtifacts":preferred,"actualRecoverablePredecessorProposal":predecessor,"unmatchedScopeEvidenceNotReplaced":true,"sourceTruthEstablished":false,"automaticActivationAuthorized":false,"externalEffectsAuthorized":false}));
 }
 let body=json!({"schema":"asterion.control.selective-source-competence-competition/1","actualCompetitionProfiles":profiles,"actualCumulativeExactSourceMechanismCompetition":cross_context_competition(rows),"actualExecutableStructuralScopeModels":super::executable_scope_learning::learn(rows),"actualAbstractProductionCarrierScopeAssociations":super::executable_scope_learning::learn_macro_carrier_associations(rows),"historicalValuesRetained":false,"globalReplacementAuthorized":false,"externalEffectsAuthorized":false});json!({"digest":hash(&body),"body":body})
}
/// Return a current research ordering, never a global ban: failed evidence
/// remains relevant for scope revision and fresh contrasting assessment.
pub(in crate::cognition) fn priority(ledger:&Value,artifact:&str)->(bool,bool){let b=&ledger["body"];if ledger["digest"]!=hash(b)||b["schema"]!="asterion.control.selective-source-competence-competition/1"{return(false,false);}let mut dominated=false;let mut contradicted=false;let transport_incomplete=b["actualCoverageTransportIncomplete"]==true;
 for f in b["actualCompetitionProfiles"].as_array().into_iter().flatten(){for c in f["actualCandidates"].as_array().into_iter().flatten(){if c["artifactIdentity"]==artifact{dominated|=c["actualDirectlyDominatedOnRecordedScope"]==true;contradicted|=c["actualKnownContradictionsRequireScopeRevision"]==true;}}}for c in b["actualCumulativeExactSourceMechanismCompetition"]["actualMechanismCandidates"].as_array().into_iter().flatten(){if c["artifactIdentity"]==artifact{dominated|=c["actualDirectlyDominatedOnRecordedCrossContextScope"]==true;contradicted|=c["actualKnownContradictionsRequireScopeRevision"]==true;}}(!transport_incomplete&&dominated,contradicted)
}
