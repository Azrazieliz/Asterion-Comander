//! Resource-sized continual evidence retention. A successful candidate and
//! its actual counterevidence are kept as a bundle; no source-conditional
//! scope revision is hidden by evidence pressure. Independent obligations,
//! competing mechanisms and one recoverable predecessor compete for the
//! existing context transport grant, not an intelligence-count ceiling.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet,VecDeque};
use crate::cognition::experience_kernel::representation_case_identity as context_case;
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
pub(super) fn negative(r:&Value)->bool{if r["kind"]=="native-context-representation-case-comparison"{return context_case::receipt(r).is_some_and(|b|b["actualCompactIndependentContextRepresentationCases"].as_array().into_iter().flatten().any(|row|row["actualContextResolutionBehavior"]["body"]["actualCompleteOutcomeMatched"]==false));}matches!(r["epistemicState"].as_str(),Some("ordinary-source-procedure-blocked"|"ordinary-source-procedure-counterexample"|"independent-native-counterexample"|"independently-observed-conditional-mechanism-counterexample"|"source-conditional-explanation-counterexample"|"source-attributed-explanation-mechanism-counterexample"|"independently-observed-native-executable-case-counterexample"|"contradicted-on-current-observations"|"independently-observed-source-bound-dialogue-counterexample"|"independently-observed-context-representation-counterexample"))||r["originalEvidenceReceipt"]["actualCompactIndependentOutcomeComparisons"].as_array().is_some_and(|a|a.iter().any(|r|r["actualPredictionMatched"]==false))||r["kind"]=="native-ordinary-source-conditional-comparison"&&r["originalEvidenceReceipt"]["actualPairedExactComparison"]["actualPredictionMatched"]==false||r["kind"]=="native-abstract-production-carrier-outcome"&&r["originalEvidenceReceipt"]["actualWholeCarrierIndependentOutcomePassed"]==false||r["kind"]=="native-executable-historical-retention"&&r["originalEvidenceReceipt"]["actualHistoricalRetentionCases"].as_array().is_some_and(|a|a.iter().any(|r|r["actualFrozenCandidateHistoricalCaseMatched"]==false))}
fn primary(r:&Value)->bool{if r["kind"]=="native-context-representation-case-comparison"{return context_case::fresh(r)&&context_case::receipt(r).is_some_and(|b|b["actualCompactIndependentContextRepresentationCases"].as_array().into_iter().flatten().any(|row|row["actualContextResolutionBehavior"]["body"]["actualCompleteOutcomeMatched"]==true));}if r["kind"]=="native-abstract-production-carrier-outcome"{return r["independentQualificationEstablished"]==true&&r["epistemicState"]=="actual-independent-abstract-carrier-study-index"&&r["originalEvidenceReceipt"]["actualWholeCarrierIndependentOutcomePassed"]==true;}r["independentQualificationEstablished"]==true&&matches!(r["epistemicState"].as_str(),Some("independent-native-success"|"independently-qualified-conditional-relation-mechanism"|"independently-qualified-observed-relational-principles"|"independently-supported-document-explanation-structure"|"independently-supported-source-attributed-explanation-mechanism"|"independently-supported-source-acquired-relational-concept"|"independently-observed-source-bound-dialogue-rule"|"independently-qualified-conditional-context-representation"))}
fn obligation(r:&Value)->bool{matches!(r["kind"].as_str(),Some("native-causal-obligation"|"native-meaning-obligation"))}
fn predecessor(r:&Value)->Option<&str>{let e=&r["originalEvidenceReceipt"];if e["actualIndependentIncumbentCompetitionDigest"].as_str().is_some_and(|s|s.len()==64){e["recoverablePredecessorArtifactDigest"].as_str().filter(|s|s.len()==64)}else{None}}
fn coverage(r:&Value)->BTreeSet<String>{
 let mut out=strings(&r["originalEvidenceContentPins"]);let e=&r["originalEvidenceReceipt"];
 if let Some(b)=context_case::receipt(r){for row in b["actualCompactIndependentContextRepresentationCases"].as_array().into_iter().flatten(){out.insert(hash(&json!([row["actualExactContextRepresentationCase"]["digest"],row["actualContextResolutionBehavior"]["body"]["actualCompleteOutcomeMatched"],b["actualHistoricalCoverageComparisonOnly"]])));}}
for p in e["actualOriginalObservedOutcomeComparisons"].as_array().into_iter().flatten(){out.insert(hash(p));}
 for p in e["actualCompactIndependentOutcomeComparisons"].as_array().into_iter().flatten(){if let Some(pin)=p["actualExactIndependentRelationalCase"]["digest"].as_str(){out.insert(pin.into());}else{out.insert(hash(&json!([p["sourceSha256"],p["exactOriginalInputRelationDigest"],p["actualObservedOutcomePolarity"],p["actualFrozenCandidatePrediction"],p["actualContextualRoleBindingDigest"],p["actualFieldRoleBindingDigest"]])));}}
 for p in e["actualCompactIndependentWrapperComparisons"].as_array().into_iter().flatten(){out.insert(hash(p));}for p in e["actualCompactIndependentExecutableCaseComparisons"].as_array().into_iter().flatten(){if let Some(pin)=p["actualExactIndependentExecutableCase"]["digest"].as_str(){if r["kind"]=="native-abstract-production-carrier-outcome"{out.insert(hash(&json!([e["actualCarrierWholeProgramDigest"],pin,p["actualCompleteOutcomeMatched"]])));}else{out.insert(pin.into());}}else{out.insert(hash(p));}}
 for p in e["actualOriginalNativeHeldCaseComparisons"].as_array().into_iter().flatten(){out.insert(hash(&json!(["ordinary-source-local-conditional-assessment",p])));}
 if r["kind"]=="native-ordinary-source-conditional-comparison"{let paired=&e["actualPairedExactComparison"];if let Some(pin)=paired["actualExactIndependentRelationalCase"]["digest"].as_str(){out.insert(hash(&json!([pin,paired["actualFrozenCandidatePrediction"],paired["actualPredictionMatched"],e["actualHistoricalCoverageComparisonOnly"]])));}}
 if e["actualOrdinaryCounterexampleRequiresScopeRevision"]==true{out.insert(hash(&json!([e["actualOriginalCorrectionInputRelationDigest"],e["actualOriginalCorrectionOutcomeProofDigest"],e["actualFrozenCandidatePrediction"],e["actualOriginalObservedOutcomePolarity"]])));}
 for p in e["actualHistoricalRetentionCases"].as_array().into_iter().flatten(){out.insert(hash(&json!([p["actualOriginalHistoricalCasePin"],p["actualFrozenCandidateHistoricalCaseMatched"],"historical-retention-not-independent-gain"])));}
 if let Some(p)=e["actualFrozenAssessmentEvidenceDigest"].as_str(){out.insert(p.into());}if e["actualCompactIndependentOutcomeComparisons"].as_array().is_none_or(Vec::is_empty){if let Some(p)=e["actualComparisonDigest"].as_str(){out.insert(p.into());}}
 out
}
fn paired_prerequisites(indices:&mut Vec<usize>,rows:&[Value],by_witness:&BTreeMap<String,usize>,context_index:&context_case::FreshIndex,used:&mut BTreeSet<usize>){
 let mut cursor=0;while cursor<indices.len(){let row=&rows[indices[cursor]];cursor+=1;
  if let Some(ids)=context_case::historical_prerequisites(row,context_index){for id in ids{if let Some(i)=by_witness.get(&id){if used.insert(*i){indices.push(*i);}}}}
  if row["kind"]!="native-ordinary-source-conditional-comparison"{continue;}
  for field in ["actualPriorQualificationWitnessId","actualDestinationOriginalWitnessId"]{if let Some(i)=row["originalEvidenceReceipt"][field].as_str().and_then(|id|by_witness.get(id)){if used.insert(*i){indices.push(*i);}}}
 }
}
#[derive(Clone)]struct Unit{indices:Vec<usize>,category:u8,contract:String,artifact:String,paired:bool}
pub(super) struct Selection{pub units:Vec<Vec<Value>>,pub total_rows:usize,pub qualified_artifacts:usize,pub actual_conflicting_artifacts:usize,pub redundant_rows:usize}
pub(super) fn select(rows:Vec<Value>,live:&BTreeSet<String>)->Selection{
 let mut groups=BTreeMap::<String,Vec<usize>>::new();for(i,r)in rows.iter().enumerate(){if !obligation(r){groups.entry(r["artifactIdentity"].as_str().unwrap_or("").into()).or_default().push(i);}}
 let mut primary_by_artifact=BTreeMap::<String,usize>::new();let mut negative_by_artifact=BTreeMap::<String,usize>::new();let mut contracts=BTreeMap::new();let mut artifact_coverage=BTreeMap::<String,BTreeSet<String>>::new();let mut qualified_artifacts=0;
 for(id,indices)in &groups{let mut ranked=indices.clone();ranked.sort_by_key(|i|(!primary(&rows[*i]),rows[*i]["independentQualificationEstablished"]!=true,std::cmp::Reverse(coverage(&rows[*i]).len()),rows[*i].to_string().len(),rows[*i]["experienceId"].to_string()));
 if let Some(i)=ranked.iter().copied().find(|i|primary(&rows[*i])){primary_by_artifact.insert(id.clone(),i);qualified_artifacts+=1;}let mut counters=indices.iter().copied().filter(|i|negative(&rows[*i])).collect::<Vec<_>>();counters.sort_by_key(|i|(rows[*i]["independentQualificationEstablished"]!=true,std::cmp::Reverse(coverage(&rows[*i]).len()),rows[*i].to_string().len()));if let Some(i)=counters.first(){negative_by_artifact.insert(id.clone(),*i);}
 let representative=primary_by_artifact.get(id).copied().or_else(||negative_by_artifact.get(id).copied()).or_else(||indices.first().copied());if let Some(i)=representative{contracts.insert(id.clone(),crate::cognition::experience_kernel::selective_competence::retention_contract(&rows[i]).unwrap_or_else(||rows[i]["familyDigest"].to_string()));}
 }
 let cumulative=crate::cognition::experience_kernel::selective_competence::cumulative_predecessor_witnesses(&rows);
 let by_witness=rows.iter().enumerate().filter_map(|(i,r)|r["experienceId"].as_str().map(|id|(id.to_owned(),i))).collect::<BTreeMap<_,_>>();let context_index=context_case::fresh_index(&rows);
 let conflicting=primary_by_artifact.keys().filter(|id|negative_by_artifact.contains_key(*id)).count();let mut units=Vec::new();let mut used=BTreeSet::<usize>::new();
 // Current exact typed unmet requests precede generic past observations,
 // but do not cause the paired competitor evidence to be silently severed.
 for(i,r)in rows.iter().enumerate().filter(|(_,r)|obligation(r)){if used.insert(i){units.push(Unit{indices:vec![i],category:0,contract:r["familyDigest"].to_string(),artifact:r["artifactIdentity"].to_string(),paired:false});}}
 let mut artifacts=groups.keys().cloned().collect::<Vec<_>>();artifacts.sort_by_key(|id|(!cumulative.contains_key(id),!live.contains(id),!negative_by_artifact.contains_key(id),!primary_by_artifact.contains_key(id),id.clone()));
 for id in artifacts{let mut indices=Vec::new();
 if let Some((old,required))=cumulative.get(&id){
  if let Some(i)=primary_by_artifact.get(&id){if used.insert(*i){indices.push(*i);}}
  if let Some(i)=primary_by_artifact.get(old){if used.insert(*i){indices.push(*i);}}
  if let Some(i)=negative_by_artifact.get(old){if used.insert(*i){indices.push(*i);}}
  for row in required{if let Some(i)=by_witness.get(row){if used.insert(*i){indices.push(*i);}}}
 }if let Some(i)=primary_by_artifact.get(&id){if used.insert(*i){indices.push(*i);}if let Some(old)=predecessor(&rows[*i]){if let Some(j)=primary_by_artifact.get(old){if used.insert(*j){indices.push(*j);}if let Some(k)=negative_by_artifact.get(old){if used.insert(*k){indices.push(*k);}}}}}
 if let Some(i)=negative_by_artifact.get(&id){if used.insert(*i){indices.push(*i);}}
 if indices.is_empty(){continue;}paired_prerequisites(&mut indices,&rows,&by_witness,&context_index,&mut used);let paired=indices.iter().any(|i|primary(&rows[*i]))&&indices.iter().any(|i|negative(&rows[*i]));
 for i in &indices{artifact_coverage.entry(rows[*i]["artifactIdentity"].as_str().unwrap_or("").into()).or_default().extend(coverage(&rows[*i]));}
 let category=if paired{0}else if live.contains(&id){1}else{2};units.push(Unit{indices,category,contract:contracts.get(&id).cloned().unwrap_or_default(),artifact:id,paired});
 }
 // Additional witnesses compete by new exact source/content/outcome scope.
 // Equal prior coverage is redundant; independent new scope is not.
 let mut redundant=0usize;let mut remainder=(0..rows.len()).filter(|i|!used.contains(i)).collect::<Vec<_>>();remainder.sort_by_key(|i|(rows[*i]["independentQualificationEstablished"]!=true,!negative(&rows[*i]),rows[*i].to_string().len(),rows[*i]["experienceId"].to_string()));
 for i in remainder{if used.contains(&i){continue;}let r=&rows[i];let id=r["artifactIdentity"].as_str().unwrap_or("").to_owned();let covered=artifact_coverage.entry(id.clone()).or_default();let actual=coverage(r);let fresh=!actual.is_subset(covered);if !fresh&&r["independentQualificationEstablished"]==true&&!covered.is_empty(){redundant+=1;continue;}covered.extend(actual);let mut indices=vec![i];used.insert(i);paired_prerequisites(&mut indices,&rows,&by_witness,&context_index,&mut used);units.push(Unit{indices,category:if fresh&&r["independentQualificationEstablished"]==true{4}else{5},contract:contracts.get(&id).cloned().unwrap_or_else(||r["familyDigest"].to_string()),artifact:id,paired:false});}
 // Resource scheduling is fair across typed contracts; one prolific domain
 // cannot displace every other previously independently acquired mechanism.
 let mut by=BTreeMap::<u8,BTreeMap<String,VecDeque<Unit>>>::new();for u in units{by.entry(u.category).or_default().entry(u.contract.clone()).or_default().push_back(u);}
 let mut ordered=Vec::new();for(_,mut contracts)in by{loop{let mut progressed=false;for queue in contracts.values_mut(){if let Some(unit)=queue.pop_front(){let _=(&unit.artifact,unit.paired);ordered.push(unit.indices.iter().map(|i|rows[*i].clone()).collect::<Vec<_>>());progressed=true;}}if !progressed{break;}}}
 Selection{units:ordered,total_rows:rows.len(),qualified_artifacts,actual_conflicting_artifacts:conflicting,redundant_rows:redundant}
}
