//! Continual source-qualified mechanism competition. Same output/role
//! contract is a retrieval neighbourhood, not a proof of interchangeable
//! behavior. Replacement requires paired original held contexts, no known
//! loss, and a real improvement, or an exact existing Work comparison.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn qualified(w:&Value)->bool{(w["independentQualificationEstablished"]==true||matches!(w["kind"].as_str(),Some("native-perception-comparison"|"native-concept-observation")))&&w["historicalValuesRetained"]==false&&w["externalEffectsAuthorized"]==false&&w["artifactIdentity"].as_str().is_some_and(hex)}
fn normalized_role(v:&Value,slots:&mut BTreeMap<String,usize>)->Value{if let Some(o)=v.as_object(){let mut out=o.clone();if let Some(role)=o.get("equalityRole"){let next=slots.len();let id=*slots.entry(role.to_string()).or_insert(next);out.insert("equalityRole".into(),json!(id));}for(k,x)in o{if k!="equalityRole"{out.insert(k.clone(),normalized_role(x,slots));}}Value::Object(out)}else if let Some(a)=v.as_array(){json!(a.iter().map(|x|normalized_role(x,slots)).collect::<Vec<_>>())}else{v.clone()}}
/// Anonymous full premise shape is not the competition key: a different
/// algorithm or premise graph can establish the same required conclusion.
fn contract(w:&Value)->Option<Value>{let f=&w["typedFamily"];match w["kind"].as_str()?{
 "native-inductive-rule-outcome"|"native-acquired-relational-concept-bridge"=>Some(json!({"kind":"conditional-relation","conclusion":normalized_role(&f["conclusion"],&mut BTreeMap::new())})),
 "native-attributed-explanation-mechanism"=>Some(json!({"kind":"source-attributed-conditional-relation","conclusion":normalized_role(&f["conclusion"],&mut BTreeMap::new())})),
 "native-executable-outcome"=>Some(json!({"kind":"native-executable-contract","inputRoles":f["inputRoles"],"outputRole":f["outputRole"]})),
 "native-qualified-observed-principle"=>Some(json!({"kind":"portable-observed-principle","qualifiedRelations":f["qualifiedRelations"]})),
 "native-concept-observation"=>Some(json!({"kind":"source-conditional-concept-revision","ruleDigest":f["ruleDigest"]})),
 "native-perception-comparison"=>Some(json!({"kind":"perception-procedure-contract","nativeFamily":f["nativeFamily"],"typedScope":f["typedScope"]})),
 _=>None}}
pub(in crate::cognition) fn retention_contract(w:&Value)->Option<String>{contract(w).map(|c|hash(&c))}
#[derive(Default)]
struct Candidate{witnesses:BTreeSet<String>,pass:BTreeSet<String>,fail:BTreeSet<String>,contexts:BTreeMap<String,bool>,conflict:BTreeSet<String>,predecessors:BTreeMap<String,Value>}
fn record(c:&mut Candidate,key:String,passed:bool){if c.contexts.get(&key).is_some_and(|p|*p!=passed){c.conflict.insert(key.clone());}c.contexts.entry(key.clone()).or_insert(passed);if passed{c.pass.insert(key);}else{c.fail.insert(key);}}
fn evidence(w:&Value,c:&mut Candidate){
 let e=&w["originalEvidenceReceipt"];let fit=strings(&e["constructionContentPins"]);let held=strings(&e["independentHeldContentPins"]);
 c.witnesses.extend(w["experienceId"].as_str().map(str::to_owned));
 if w["kind"]=="native-concept-observation"&&e["actualSourceScopeDigest"].as_str().is_some_and(hex){let pins=strings(&w["originalEvidenceContentPins"]);if !pins.is_empty(){let k=hash(&json!([e["actualSourceScopeDigest"],pins]));match w["epistemicState"].as_str(){Some("supported-on-current-observations")=>record(c,k,true),Some("contradicted-on-current-observations")=>record(c,k,false),_=>{}}}}
 if w["kind"]=="native-perception-comparison"{let x=&e["exactScopedMeasuredComparison"];if x["actualSourceCoverageAndRasterObligationsPreserved"]==true&&x["actualCompleteDistinctMatchedRasterScope"]==true&&x["actualMeasuredResourceComparisonOnly"]==true&&x["actualOriginalSourceCopyPin"].as_str().is_some_and(hex)&&matches!((x["actualBetterSourceBearingPageCount"].as_u64(),x["actualOtherSourceBearingPageCount"].as_u64()),(Some(a),Some(b))if a<b){if let Some(old)=x["comparedArtifact"].as_str().filter(|x|hex(x)){let k=hash(&json!([x["actualOriginalSourceCopyPin"],x["actualOriginalObjectivePin"],x["actualProjectionDigestPair"]]));record(c,k,true);c.predecessors.insert(old.into(),json!({"actualComparisonDigest":x["actualOriginalComparisonDigest"],"actualMatchedPerceptionScope":true,"actualMeasuredResourceComparisonOnly":true,"actualKnownHistoricalCoverageEstablished":false}));}}}

 if !fit.is_empty()&&!held.is_empty()&&fit.is_disjoint(&held){
  for r in e["actualCompactIndependentOutcomeComparisons"].as_array().into_iter().flatten(){let Some(source)=r["sourceSha256"].as_str().filter(|x|held.contains(*x))else{continue;};let Some(input)=r["exactOriginalInputRelationDigest"].as_str().filter(|x|hex(x))else{continue;};let Some(observed)=r["actualObservedOutcomePolarity"].as_bool()else{continue;};let Some(predicted)=r["actualFrozenCandidatePrediction"].as_bool()else{continue;};if r["actualPredictionMatched"]!=json!(observed==predicted){continue;}let key=hash(&json!([source,input,observed,r["actualContextualRoleBindingDigest"],r["actualFieldRoleBindingDigest"]]));record(c,key,observed==predicted);}
  if w["kind"]=="native-acquired-relational-concept-bridge"&&e["actualIndependentWrapperBehaviorPassed"]==true{
   // Exact structured outcome hashes are not reduced to truth polarity.
   // Shared comparison scope requires the same original source, logical
   // inputs and full expected output; no equivalence from similar shapes.
   for r in e["actualCompactIndependentWrapperComparisons"].as_array().into_iter().flatten(){
    if !r["sourceSha256"].as_str().is_some_and(|x|held.contains(x))||!r["actualMappedNativeRelationInputDigest"].as_str().is_some_and(hex)||!r["actualObservedCompleteOutcomeDigest"].as_str().is_some_and(hex)||r["actualFullOutcomeMatched"]!=true{continue;}
    record(c,hash(&json!(["native-complete-relation-wrapper",r["sourceSha256"],r["actualMappedNativeRelationInputDigest"],r["actualObservedCompleteOutcomeDigest"]])),true);
   }
  }
  if w["kind"]=="native-executable-outcome"{if let Some(d)=e["actualFrozenAssessmentEvidenceDigest"].as_str().filter(|x|hex(x)){let k=hash(&json!([d,held]));match w["epistemicState"].as_str(){Some("independent-native-success")=>record(c,k,true),Some("independent-native-counterexample")=>record(c,k,false),_=>{}}}}
 }
 // Exact independent comparison metadata is preserved by existing native
 // acquisition, not inferred from a numerical similarity score.
 let x=&e["exactNativeIncumbentComparison"];if w["kind"]=="native-executable-outcome"&&w["epistemicState"]=="independent-native-success"&&x["schema"]=="asterion.control.actual-fresh-executable-competence-competition/1"&&x["candidatePassedAllFreshOriginalCases"]==true&&x["newIndependentBehavioralOrMeasuredExecutionBenefitEstablished"]==true&&x["activationAuthorized"]==false&&x["externalEffectsAuthorized"]==false&&x["freshIndependentEvidenceDigest"]==e["actualFrozenAssessmentEvidenceDigest"]&&e["actualIndependentIncumbentCompetitionDigest"]==x["actualOriginalCompetitionDigest"]{
  if let Some(old)=x["exactImprovedIncumbentCapsuleDigest"].as_str().filter(|p|hex(p)){if x["actualSameFreshSourceCompetitorComparisons"].as_array().is_some_and(|a|a.iter().any(|r|r["retainedCapsuleDigest"]==old&&r["exactSameExternalRoleContract"]==true&&r["actualOriginalFitAllMatched"]==true)){c.predecessors.insert(old.into(),json!({"actualComparisonDigest":e["actualIndependentIncumbentCompetitionDigest"],"actualSameIndependentHeldEvidenceDigest":x["freshIndependentEvidenceDigest"],"actualExistingNativeWorkComparison":true,"actualKnownHistoricalCoverageEstablished":false}));}}
 }
}
pub(in crate::cognition) fn build(rows:&[Value])->Value{
 let mut families=BTreeMap::<String,(Value,BTreeMap<String,Candidate>)>::new();for w in rows.iter().filter(|w|qualified(w)){let(Some(contract),Some(id))=(contract(w),w["artifactIdentity"].as_str())else{continue;};let(_,cs)=families.entry(hash(&contract)).or_insert_with(||(contract,BTreeMap::new()));evidence(w,cs.entry(id.into()).or_default());}
 let mut profiles=Vec::new();for(id,(contract,cs))in families{
  let mut comparisons=Vec::new();let mut dominated=BTreeSet::<String>::new();let mut effective=BTreeMap::<String,Vec<(String,Value)>>::new();
  let mut by_context=BTreeMap::<String,Vec<String>>::new();let mut pairs=BTreeSet::<(String,String)>::new();for(id,candidate)in &cs{for k in candidate.contexts.keys(){by_context.entry(k.clone()).or_default().push(id.clone());}for incumbent in candidate.predecessors.keys(){if cs.contains_key(incumbent)&&incumbent!=id{pairs.insert((id.clone(),incumbent.clone()));}}}for ids in by_context.values(){for(i,a)in ids.iter().enumerate(){for b in ids.iter().skip(i+1){pairs.insert((a.clone(),b.clone()));pairs.insert((b.clone(),a.clone()));}}}
  for(candidate,incumbent)in &pairs{let a=&cs[candidate];let b=&cs[incumbent];
   let common=a.contexts.keys().filter(|k|b.contexts.contains_key(*k)&&!a.conflict.contains(*k)&&!b.conflict.contains(*k)).cloned().collect::<BTreeSet<_>>();
   let gains=common.iter().filter(|k|a.contexts[*k]&&!b.contexts[*k]).cloned().collect::<BTreeSet<_>>();let losses=common.iter().filter(|k|!a.contexts[*k]&&b.contexts[*k]).cloned().collect::<BTreeSet<_>>();
   let missing=b.pass.difference(&a.pass).cloned().collect::<BTreeSet<_>>();let complete=!b.pass.is_empty()&&missing.is_empty()&&a.conflict.is_empty()&&b.conflict.is_empty();let observed_improvement=!gains.is_empty()&&losses.is_empty()&&complete&&a.fail.is_empty();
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
  let candidates=cs.iter().map(|(k,c)|json!({"artifactIdentity":k,"actualIndependentWitnessIds":c.witnesses,"actualIndependentSupportedContextPins":c.pass,"actualIndependentCounterexampleContextPins":c.fail,"actualConflictingSameContextPins":c.conflict,"actualDirectlyDominatedOnRecordedScope":dominated.contains(k),"actualKnownContradictionsRequireScopeRevision":!c.fail.is_empty()||!c.conflict.is_empty(),"actualScopedExistingComparisonPredecessor":if c.predecessors.len()==1{json!({"artifactIdentity":c.predecessors.keys().next(),"basis":c.predecessors.values().next(),"globalReplacementEstablished":false,"existingOwnerReviewRequired":true})}else{Value::Null}})).collect::<Vec<_>>();
  profiles.push(json!({"contractDigest":id,"typedCompetitionContract":contract,"actualCandidates":candidates,"actualPairedCompetitionComparisons":comparisons,"actualPreferredSourceConditionedCandidateArtifacts":preferred,"actualRecoverablePredecessorProposal":predecessor,"unmatchedScopeEvidenceNotReplaced":true,"sourceTruthEstablished":false,"automaticActivationAuthorized":false,"externalEffectsAuthorized":false}));
 }
 let body=json!({"schema":"asterion.control.selective-source-competence-competition/1","actualCompetitionProfiles":profiles,"historicalValuesRetained":false,"globalReplacementAuthorized":false,"externalEffectsAuthorized":false});json!({"digest":hash(&body),"body":body})
}
/// Return a current research ordering, never a global ban: failed evidence
/// remains relevant for scope revision and fresh contrasting assessment.
pub(in crate::cognition) fn priority(ledger:&Value,artifact:&str)->(bool,bool){let b=&ledger["body"];if ledger["digest"]!=hash(b)||b["schema"]!="asterion.control.selective-source-competence-competition/1"{return(false,false);}let mut dominated=false;let mut contradicted=false;
 for f in b["actualCompetitionProfiles"].as_array().into_iter().flatten(){for c in f["actualCandidates"].as_array().into_iter().flatten(){if c["artifactIdentity"]==artifact{dominated|=c["actualDirectlyDominatedOnRecordedScope"]==true;contradicted|=c["actualKnownContradictionsRequireScopeRevision"]==true;}}}(dominated,contradicted)
}
