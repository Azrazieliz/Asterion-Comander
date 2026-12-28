//! Exact native source outcome witnesses shared by ordinary continual
//! memory and project/goal acquisition. Immutable original Work case
//! studies can be reopened on demand; durable indexes need not duplicate
//! all original case comparison shards.
use serde_json::{json,Value};
use std::collections::BTreeSet;
use super::source_experience_witness as witness;
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn sealed(v:&Value)->bool{v["digest"].as_str()==Some(hash(&v["body"]).as_str())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).filter(|s|!s.is_empty()).map(str::to_owned).collect()}
fn pins(v:&Value)->BTreeSet<String>{strings(v).into_iter().filter(|s|hex(s)).collect()}
/// Preserve actual exact successful and failed source cases individually.
/// A capability and an evaluated historical incumbent share a comparable
/// case only when the complete original input/output/source scope matches.
fn executable_case_witnesses(out:&mut Vec<Value>,study:&Value,id:&str,family:&Value,roots:&BTreeSet<String>,fit:&BTreeSet<String>,held:&BTreeSet<String>,original_roots:&BTreeSet<String>,outcome_digest:&Value,incumbent:&Value,admission:&str){
 if !sealed(study)||fit.is_empty()||held.is_empty()||!fit.is_disjoint(held){return;}let b=&study["body"];
 if b["schema"]!="asterion.control.actual-independent-executable-case-study/1"||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||!b["actualFullOutcomePassed"].is_boolean(){return;}
 let Some(rows)=b["actualIndependentExecutableCaseComparisons"].as_array().filter(|a|a.len()as u64==b["actualIndependentCaseCount"].as_u64().unwrap_or(u64::MAX))else{return;};
 let content=fit.union(held).cloned().collect::<BTreeSet<_>>();
 if incumbent.is_object(){
  let e=json!({"nativeOutcomeDigest":outcome_digest,"actualComparisonDigest":hash(&json!([study["digest"],id,"original-executable-case-study-index"])),"actualOriginalExecutableCaseStudyDigest":study["digest"],"actualNativeAssessmentDigest":b["actualNativeAssessmentDigest"],"actualFrozenAssessmentEvidenceDigest":b["actualOriginalFrozenAssessmentEvidenceDigest"],"actualEvaluatedProgramDigest":b["actualEvaluatedProgramDigest"],"actualOriginalComparedIncumbent":incumbent,"actualOriginalIndependentExecutableCaseCount":b["actualIndependentCaseCount"],"actualOriginalCompleteIndependentExecutableCaseComparisonCount":b["actualCompleteOutputComparisonCount"],"actualOriginalIndependentExecutableCaseStudyIndex":true,"originalOutcomeSourceDependencies":original_roots,"constructionContentPins":fit,"independentHeldContentPins":held,"actualCaseComparisonOnlyNotWholeProgramQualification":true,"originalAdmission":admission});
  if let Some(row)=witness(family,id,family,roots,&content,&e,"independently-compared-native-executable-study-index",true,"native-executable-outcome"){out.push(row);}
 }

 let mut chunk=Vec::<Value>::new();let mut size=0usize;
 let mut flush=|rows:&mut Vec<Value>|{if rows.is_empty(){return;}let observations=std::mem::take(rows);let has_failure=observations.iter().any(|r|r["actualCompleteOutcomeMatched"]==false);
  let e=json!({"nativeOutcomeDigest":outcome_digest,"actualComparisonDigest":hash(&json!([study["digest"],id,observations])),"actualOriginalExecutableCaseStudyDigest":study["digest"],"actualNativeAssessmentDigest":b["actualNativeAssessmentDigest"],"actualFrozenAssessmentEvidenceDigest":b["actualOriginalFrozenAssessmentEvidenceDigest"],"actualEvaluatedProgramDigest":b["actualEvaluatedProgramDigest"],"actualCompactIndependentExecutableCaseComparisons":observations,"actualOriginalIndependentExecutableCaseCount":b["actualIndependentCaseCount"],"actualOriginalCompleteIndependentExecutableCaseComparisonCount":b["actualCompleteOutputComparisonCount"],"actualOriginalComparedIncumbent":incumbent,"originalOutcomeSourceDependencies":original_roots,"constructionContentPins":fit,"independentHeldContentPins":held,"actualCaseComparisonOnlyNotWholeProgramQualification":true,"originalAdmission":admission});
  if let Some(row)=witness(family,id,family,roots,&content,&e,if has_failure{"independently-observed-native-executable-case-counterexample"}else{"independently-observed-native-executable-case-comparison"},true,"native-executable-outcome"){out.push(row);}
 };
 for r in rows{let n=r.to_string().len();if size+n>4000&&!chunk.is_empty(){flush(&mut chunk);size=0;}chunk.push(r.clone());size+=n;}flush(&mut chunk);
}
/// Value-free exact retention comparison is not another independent
/// observation. Keep it as a different ephemeral witness kind and rebuild
/// from the original authenticated Work outcome rather than durable shards.
fn historical_retention_witnesses(out:&mut Vec<Value>,b:&Value,id:&str,family:&Value,roots:&BTreeSet<String>,original_roots:&BTreeSet<String>,outcome_digest:&Value,admission:&str){
 let competition=&b["exactNativeIncumbentComparison"];let receipt=&competition["actualHistoricalRegressionReceipt"];let basis=&receipt["body"];
 if receipt["state"]!="historical-original-regression-evaluated"||receipt["historicalValuesRetained"]!=false||basis["actualFrozenCandidateProgramDigest"]!=b["nativeProgramDigest"]||basis["actualFreshIndependentResultDigest"]!=b["actualNativeAssessmentDigest"]||basis["historicalRegressionIsNewIndependentGain"]!=false||basis["historicalLabelsUsedToConstructAlternateCandidate"]!=false||basis["externalEffectsAuthorized"]!=false||!receipt["actualHistoricalRegressionResultDigest"].as_str().is_some_and(hex){return;}
 let passed=pins(&receipt["actualHistoricallyPreservedCasePins"]);let failed=pins(&receipt["actualHistoricalRegressionFailureCasePins"]);let reopened=pins(&basis["actualReopenedPriorSuccessCasePins"]);if !passed.is_disjoint(&failed)||passed.union(&failed).cloned().collect::<BTreeSet<_>>()!=reopened{return;}
 let mut refs=Vec::new();let mut seen=BTreeSet::new();for row in basis["actualHistoricalOriginalWorkCaseReferences"].as_array().into_iter().flatten(){
  let Some(pin)=row["actualOriginalHistoricalCasePin"].as_str().filter(|x|reopened.contains(*x))else{return;};let content=pins(&row["actualOriginalHistoricalContentPins"]);if content.is_empty()||!seen.insert(pin.to_owned())||!row["resultDigest"].as_str().is_some_and(hex)||!row["nativeOutcomeDigest"].as_str().is_some_and(hex)||row["taskId"].as_str().is_none_or(str::is_empty){return;}
  let mut row=row.clone();row["actualFrozenCandidateHistoricalCaseMatched"]=json!(passed.contains(pin));refs.push(row);
 }if seen!=reopened{return;}
 let study=hash(receipt);let mut chunk=Vec::<Value>::new();let mut size=0usize;
 let mut flush=|rows:&mut Vec<Value>|{if rows.is_empty(){return;}let cases=std::mem::take(rows);let content=cases.iter().flat_map(|r|pins(&r["actualOriginalHistoricalContentPins"])).collect::<BTreeSet<_>>();
  let evidence=json!({"nativeOutcomeDigest":outcome_digest,"actualComparisonDigest":hash(&json!([study,id,cases])),"actualOriginalHistoricalRegressionReceiptDigest":study,"actualHistoricalRegressionResultDigest":receipt["actualHistoricalRegressionResultDigest"],"actualPriorFreshIndependentQualificationDigest":b["actualNativeAssessmentDigest"],"actualFrozenCandidateProgramDigest":b["nativeProgramDigest"],"actualHistoricalRetentionCases":cases,"actualHistoricalCaseComparisonOnly":true,"historicalRegressionIsNewIndependentGain":false,"actualHistoricalReplayComplete":receipt["actualHistoricalReplayComplete"],"originalOutcomeSourceDependencies":original_roots,"originalAdmission":admission});
  if let Some(w)=witness(family,id,family,roots,&content,&evidence,"historically-replayed-native-executable-retention",false,"native-executable-historical-retention"){out.push(w);}
 };
 for r in refs{let n=r.to_string().len();if size+n>4000&&!chunk.is_empty(){flush(&mut chunk);size=0;}chunk.push(r);size+=n;}flush(&mut chunk);
}

const MACRO_CARRIER_KIND:&str="native-abstract-production-carrier-outcome";
fn abstract_carrier_witnesses(out:&mut Vec<Value>,b:&Value,root:&BTreeSet<String>,fit:&BTreeSet<String>,held:&BTreeSet<String>,original_roots:&BTreeSet<String>,outcome_digest:&Value,admission:&str){
 let study=&b["actualAbstractProductionOutcomeStudy"];let sb=&study["body"];let cases=&b["actualIndependentExecutableCaseStudy"];let cb=&cases["body"];
 if !sealed(study)||!sealed(cases)||sb["schema"]!="asterion.control.actual-source-abstract-production-carrier-outcome/1"||sb["actualCarrierProgramDigest"]!=b["nativeProgramDigest"]||sb["actualCarrierIndependentAssessmentDigest"]!=b["actualNativeAssessmentDigest"]||sb["actualCarrierIndependentEvidenceDigest"]!=b["actualFrozenAssessmentEvidenceDigest"]||sb["actualCarrierIndependentCaseStudyDigest"]!=cases["digest"]||pins(&sb["actualOriginalConstructionSourceContentPins"])!=*fit||pins(&sb["actualOriginalIndependentHeldSourceContentPins"])!=*held||sb["standaloneMacroCausalAttributionEstablished"]!=false||sb["historicalValuesRetained"]!=false||sb["externalEffectsAuthorized"]!=false{return;}
 let Some(rows)=cb["actualIndependentExecutableCaseComparisons"].as_array().filter(|a|a.len()as u64==cb["actualIndependentCaseCount"].as_u64().unwrap_or(u64::MAX))else{return;};
 let content=fit.union(held).cloned().collect::<BTreeSet<_>>();
 for receipt in sb["actualSelectedProductionCarrierComparisons"].as_array().into_iter().flatten(){
  let r=&receipt["body"];let Some(id)=r["productionDigest"].as_str().filter(|s|hex(s))else{continue;};let origin=pins(&r["actualOriginalMacroSourceContentPins"]);
  if !sealed(receipt)||origin.is_empty()||!origin.is_subset(fit)||!origin.is_disjoint(held)||r["actualCarrierProgramDigest"]!=b["nativeProgramDigest"]||r["actualCarrierIndependentAssessmentDigest"]!=b["actualNativeAssessmentDigest"]||r["actualCarrierIndependentCaseStudyDigest"]!=cases["digest"]||r["actualWholeCarrierIndependentOutcomePassed"]!=cb["actualFullOutcomePassed"]||r["actualSelectedCarrierUsedProduction"]!=true||r["standaloneMacroCausalAttributionEstablished"]!=false||r["historicalValuesRetained"]!=false||r["externalEffectsAuthorized"]!=false{continue;}
  let family=json!({"kind":"source-abstract-production-context-association","resultType":r["resultType"],"actualAbstractProductionDigest":id});
  let basis=json!({"nativeOutcomeDigest":outcome_digest,"actualAbstractProductionOutcomeStudyDigest":study["digest"],"actualSelectedAbstractProductionCarrierComparisonDigest":receipt["digest"],"actualOriginalMacroSourceContentPins":origin,"actualOriginalMacroSourceRoots":r["actualOriginalMacroSourceRoots"],"actualOriginalExecutableCaseStudyDigest":cases["digest"],"actualNativeAssessmentDigest":b["actualNativeAssessmentDigest"],"actualFrozenAssessmentEvidenceDigest":b["actualFrozenAssessmentEvidenceDigest"],"actualCarrierWholeProgramDigest":b["nativeProgramDigest"],"actualOriginalIndependentExecutableCaseCount":cb["actualIndependentCaseCount"],"actualWholeCarrierIndependentOutcomePassed":r["actualWholeCarrierIndependentOutcomePassed"],"standaloneMacroCausalAttributionEstablished":false,"actualCarrierAssociationEvidenceOnly":true,"originalOutcomeSourceDependencies":original_roots,"constructionContentPins":fit,"independentHeldContentPins":held,"originalAdmission":admission});
  let mut index=basis.clone();index["actualComparisonDigest"]=json!(hash(&json!([receipt["digest"],"macro-carrier-index"])));
  if let Some(w)=witness(&family,id,&family,root,&content,&index,"actual-independent-abstract-carrier-study-index",true,MACRO_CARRIER_KIND){out.push(w);}
  let mut chunk=Vec::<Value>::new();let mut size=0usize;
  let mut flush=|rows:&mut Vec<Value>|{if rows.is_empty(){return;}let observations=std::mem::take(rows);let mut e=basis.clone();e["actualComparisonDigest"]=json!(hash(&json!([receipt["digest"],observations])));e["actualCompactIndependentExecutableCaseComparisons"]=json!(observations);
   if let Some(w)=witness(&family,id,&family,root,&content,&e,"actual-independent-abstract-carrier-case-comparison",true,MACRO_CARRIER_KIND){out.push(w);}
  };
  for row in rows{let n=row.to_string().len();if size+n>4000&&!chunk.is_empty(){flush(&mut chunk);size=0;}chunk.push(row.clone());size+=n;}flush(&mut chunk);
 }
}
/// Current exact live source capabilities, including unchanged historical
/// abstractions, delimit which original failed macro carriers are relevant.
/// A macro rediscovered from already admitted original fragment sources can
/// reopen that scoped counterevidence even before it has a new live carrier.
pub(in crate::cognition) fn abstraction_source_neighbourhood(skills:&Value)->(BTreeSet<String>,BTreeSet<String>){
 let mut ids=BTreeSet::new();let mut content=BTreeSet::new();for(_,cap)in skills.as_object().into_iter().flatten(){
  content.extend(pins(&cap["body"]["originalSourceContentPins"]));for stage in cap["body"]["stages"].as_array().into_iter().flatten(){
   for r in stage["originalEvidenceSources"].as_array().into_iter().flatten(){content.extend(r["sourceSha256"].as_str().filter(|s|hex(s)).map(str::to_owned));content.extend(pins(&r["originalIndependentWitnessSha256s"]));}
   for manifest in [&stage["actualQualifiedReusableAbstractionManifest"],&stage["actualHistoricalQualifiedAbstractionCarrier"]["body"]["originalQualifiedAbstractionManifest"]]{if sealed(manifest){ids.extend(manifest["body"]["actualQualifiedReusableProductions"].as_array().into_iter().flatten().filter_map(|r|r["productionDigest"].as_str()).filter(|p|hex(p)).map(str::to_owned));}}
  }
 }(ids,content)
}
pub(in crate::cognition) fn outcome_witnesses(r:&Value,qualification:&str,work_lease:Option<&str>)->Vec<Value>{
 let mut out=Vec::new();
 if !sealed(r){return out;}let b=&r["body"];if b["schema"]!="asterion.control.unified-native-experience-outcome/1"||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||b["actualEvaluationEstablished"]!=true{return out;}
 let Some(id)=b["mechanismArtifactDigest"].as_str().filter(|s|hex(s))else{return out;};let fit=pins(&b["originalConstructionSourcePins"]);let held=pins(&b["originalIndependentSourcePins"]);if fit.is_empty()||held.is_empty()||!fit.is_disjoint(&held){return out;}
 let(actual_pass,actual_fail)=(b["independentActualBehaviorPassed"]==true,b["independentActualBehaviorFailed"]==true);if actual_pass==actual_fail{return out;}
 let mut compact_competition=b["exactNativeIncumbentComparison"].clone();if compact_competition.is_object(){if let Some(o)=compact_competition.as_object_mut(){for field in ["actualHistoricalRegressionReceipt","actualCumulativeHistoricalNonregressionBasis"]{if let Some(original)=o.remove(field).filter(Value::is_object){o.insert(format!("{field}Digest"),json!(hash(&original)));}}}if let Some(rows)=compact_competition["actualSameFreshSourceCompetitorComparisons"].as_array_mut(){for row in rows{if let Some(obj)=row.as_object_mut(){if let Some(study)=obj.remove("actualIndependentExecutableCaseStudy"){obj.insert("actualIndependentExecutableCaseStudyDigest".into(),study["digest"].clone());}}}}}
 let family=json!({"kind":"native-executable-competence","inputRoles":b["anonymousInputRoles"],"outputRole":b["anonymousOutputRole"]});let original_roots=strings(&b["sourceDependencies"]);let roots=work_lease.map(|root|BTreeSet::from([root.to_owned()])).unwrap_or_else(||original_roots.clone());let mut evidence=json!({"originalOutcomeSourceDependencies":original_roots,"nativeOutcomeDigest":r["digest"],"actualAssessmentDigest":b["actualNativeAssessmentDigest"],"actualFrozenAssessmentEvidenceDigest":b["actualFrozenAssessmentEvidenceDigest"],"constructionContentPins":fit,"independentHeldContentPins":held,"actualIndependentIncumbentCompetitionDigest":b["actualIndependentIncumbentCompetitionDigest"],"actualIndependentExecutableCaseStudyDigest":b["actualIndependentExecutableCaseStudy"]["digest"],"actualOriginalIndependentExecutableCaseCount":b["actualIndependentExecutableCaseStudy"]["body"]["actualIndependentCaseCount"],"actualOriginalCompleteIndependentExecutableCaseComparisonCount":b["actualIndependentExecutableCaseStudy"]["body"]["actualCompleteOutputComparisonCount"],"actualExactExecutableCaseCoverageEstablished":sealed(&b["actualIndependentExecutableCaseStudy"])&&b["actualIndependentExecutableCaseStudy"]["body"]["actualIndependentCaseCount"]==b["actualIndependentExecutableCaseStudy"]["body"]["actualCompleteOutputComparisonCount"],"exactNativeIncumbentComparison":compact_competition,"recoverablePredecessorArtifactDigest":b["recoverablePredecessorArtifactDigest"],"originalAdmission":qualification});
 if b["actualAcquiredSourceProcedureRoleMap"].is_object(){evidence["actualAcquiredSourceProcedureRoleMap"]=b["actualAcquiredSourceProcedureRoleMap"].clone();}
 let all=fit.union(&held).cloned().collect();if let Some(row)=witness(&family,id,&family,&roots,&all,&evidence,if actual_pass{"independent-native-success"}else{"independent-native-counterexample"},true,"native-executable-outcome"){out.push(row);}
 abstract_carrier_witnesses(&mut out,b,&roots,&fit,&held,&original_roots,&r["digest"],qualification);
 if actual_pass{historical_retention_witnesses(&mut out,b,id,&family,&roots,&original_roots,&r["digest"],qualification);}
 let study=&b["actualIndependentExecutableCaseStudy"];if study["body"]["actualNativeAssessmentDigest"]==b["actualNativeAssessmentDigest"]&&study["body"]["actualOriginalFrozenAssessmentEvidenceDigest"]==b["actualFrozenAssessmentEvidenceDigest"]&&study["body"]["actualEvaluatedProgramDigest"]==b["nativeProgramDigest"]{executable_case_witnesses(&mut out,study,id,&family,&roots,&fit,&held,&original_roots,&r["digest"],&Value::Null,qualification);}
 for comparison in b["exactNativeIncumbentComparison"]["actualSameFreshSourceCompetitorComparisons"].as_array().into_iter().flatten(){
  if comparison["actualOriginalFitAllMatched"]!=true{continue;}let study=&comparison["actualIndependentExecutableCaseStudy"];if study["body"]["actualNativeAssessmentDigest"]!=comparison["actualIndependentResultDigest"]||study["body"]["actualOriginalFrozenAssessmentEvidenceDigest"]!=comparison["actualIndependentEvidenceDigest"]||study["body"]["actualEvaluatedProgramDigest"]!=comparison["actualComparedProgramDigest"]{continue;}
  let exact= comparison["exactSameExternalRoleContract"]==true;let artifact=if exact{comparison["retainedCapsuleDigest"].as_str()}else{comparison["actualComparedProgramDigest"].as_str()};
  let Some(artifact)=artifact.filter(|x|hex(x))else{continue;};let old_fit=pins(&comparison["actualIncumbentComparisonConstructionContentPins"]);
  let origin=json!({"actualRetainedCapsuleDigest":comparison["retainedCapsuleDigest"],"actualExactSameExternalRoleContract":exact,"actualComparedProgramDigest":comparison["actualComparedProgramDigest"],"actualIndependentlyObservedSameFreshCaseOutcome":comparison["actualIndependentResultDigest"]});
  executable_case_witnesses(&mut out,study,artifact,&family,&roots,&old_fit,&held,&original_roots,&r["digest"],&origin,qualification);
 }
 out
}
/// The host reopens an exact immutable Work result from an admitted durable
/// primary/index witness. Derive compact case witnesses on demand, only for
/// the selected currently live executable artifact(s). No sibling outcome,
/// raw input, old expected value or source action authority is introduced.
pub(in crate::cognition) fn reopened_outcome_witnesses(q:&Value)->Vec<Value>{
 let live=q["skills"].as_object().into_iter().flatten().filter_map(|(_,cap)|cap["digest"].as_str()).collect::<BTreeSet<_>>();
 let (macro_ids,macro_content)=abstraction_source_neighbourhood(&q["skills"]);
 let admitted=q["actualHostRevalidatedDurableExperienceWitnesses"].as_array().into_iter().flatten().filter(|w|{
  if w["independentQualificationEstablished"]!=true||w["historicalValuesRetained"]!=false||w["externalEffectsAuthorized"]!=false{return false;}
  let artifact=w["artifactIdentity"].as_str().unwrap_or("");let e=&w["originalEvidenceReceipt"];let macro_origins=pins(&e["actualOriginalMacroSourceContentPins"]);
  let relevant=w["kind"]=="native-executable-outcome"&&live.contains(artifact)||w["kind"]==MACRO_CARRIER_KIND&&e["actualCarrierAssociationEvidenceOnly"]==true&&e["standaloneMacroCausalAttributionEstablished"]==false&&(macro_ids.contains(artifact)||!macro_origins.is_empty()&&macro_origins.is_subset(&macro_content));
  let mut b=(**w).clone();relevant&&b.as_object_mut().and_then(|o|o.remove("witnessDigest")).is_some_and(|pin|pin==hash(&b))
 }).collect::<Vec<_>>();
 let mut out=Vec::new();let mut seen=BTreeSet::new();
 for selected in q["actualHostRevalidatedNativeOutcomeStudies"].as_array().into_iter().flatten(){
  let Some(task)=selected["taskId"].as_str().filter(|s|!s.is_empty())else{continue;};let Some(result)=selected["resultDigest"].as_str().filter(|s|hex(s))else{continue;};let expected=format!("reviewed-work:{}",hash(&json!({"id":task,"digest":result})));
  if selected["schema"]!="asterion.control.host-reopened-original-native-outcome-study/1"||selected["sourceRoot"]!=expected||selected["hostSelectedOriginalSourcesRevalidated"]!=true||selected["externalEffectsAuthorized"]!=false{continue;}
  let outcome=&selected["nativeOutcome"];let artifacts=strings(&selected["selectedArtifactIdentities"]);
  let exact=admitted.iter().filter(|w|w["originalEvidenceReceipt"]["nativeOutcomeDigest"]==outcome["digest"]&&strings(&w["sourceDependencies"])==BTreeSet::from([expected.clone()])).filter_map(|w|w["artifactIdentity"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
  if artifacts.is_empty()||!artifacts.is_subset(&exact){continue;}
  for row in outcome_witnesses(outcome,"host-current-reviewed-original-work-assessment",Some(&expected)){if row["artifactIdentity"].as_str().is_some_and(|id|artifacts.contains(id))&&row["experienceId"].as_str().is_some_and(|id|seen.insert(id.to_owned())){out.push(row);}}
 }out
}
