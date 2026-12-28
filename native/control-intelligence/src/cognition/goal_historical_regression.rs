//! Replay already qualified original cases only after current candidate and
//! fresh independent comparison are frozen. Historical assessment is
//! retention, not another candidate search, nor additional independent gain.
use super::{engineering,cohort_cases,tables_version,mapping_tables,projected_cases,sha,R};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::AtomicBool;
fn pins(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn hash(v:&Value)->String{sha(&v.to_string())}
/// Previously preserved historical coverage must survive the next
/// replacement too. This is not a new independent outcome; every reference
/// comes from the current host-reopened exact incumbent result.
pub(super) fn previous_regression_refs(q:&Value,old:&Value)->Vec<Value>{
 let mut out=BTreeMap::<String,Value>::new();
 for selected in q["actualHostRevalidatedNativeOutcomeStudies"].as_array().into_iter().flatten(){
  if selected["hostSelectedOriginalSourcesRevalidated"]!=true||!selected["selectedArtifactIdentities"].as_array().is_some_and(|a|a.contains(old)){continue;}
  let outcome=&selected["nativeOutcome"];let b=&outcome["body"];
  if b["mechanismArtifactDigest"]!=*old||outcome["digest"]!=hash(b){continue;}
  let competition=&b["exactNativeIncumbentComparison"];let receipt=&competition["actualHistoricalRegressionReceipt"];let rb=&receipt["body"];
  if receipt["state"]!="historical-original-regression-evaluated"||rb["actualFrozenCandidateProgramDigest"]!=b["nativeProgramDigest"]||rb["actualFreshIndependentResultDigest"]!=b["actualNativeAssessmentDigest"]||rb["historicalRegressionIsNewIndependentGain"]!=false||rb["externalEffectsAuthorized"]!=false{continue;}
  let preserved=pins(&receipt["actualHistoricallyPreservedCasePins"]);
  for r in rb["actualHistoricalOriginalWorkCaseReferences"].as_array().into_iter().flatten(){if let Some(pin)=r["actualOriginalHistoricalCasePin"].as_str().filter(|p|preserved.contains(*p)){out.insert(pin.into(),r.clone());}}
 }
 out.into_values().collect()
}
fn old_successes(q:&Value,old:&Value)->BTreeSet<String>{
 let mut out=BTreeSet::new();
 for w in super::super::experience_kernel::executable_experience::reopened_outcome_witnesses(q).iter().filter(|w|w["artifactIdentity"]==*old){
  let e=&w["originalEvidenceReceipt"];let fit=pins(&e["constructionContentPins"]);let held=pins(&e["independentHeldContentPins"]);
  for row in e["actualCompactIndependentExecutableCaseComparisons"].as_array().into_iter().flatten(){if let Some((pin,_,true))=super::super::experience_kernel::executable_case_identity::verified_pin(row,&fit,&held){out.insert(pin);}}
 }out.extend(previous_regression_refs(q,old).iter().filter_map(|r|r["actualOriginalHistoricalCasePin"].as_str()).map(str::to_owned));out
}
fn historical_rows(q:&Value,old:&Value,c:&AtomicBool)->R<(Vec<Value>,BTreeSet<String>,Vec<Value>)>{
 let wanted=old_successes(q,old);let previous=previous_regression_refs(q,old);let mut recovered=BTreeMap::<String,Value>::new();let mut original=BTreeMap::<String,Value>::new();
 for source in q["actualHostOriginalHistoricalRegressionSources"].as_array().into_iter().flatten(){
  if source["schema"]!="asterion.control.host-original-historical-regression-source/1"||source["targetArtifact"]!=*old||source["hostSelectedOriginalSourcesRevalidated"]!=true||source["historicalRegressionOnly"]!=true||source["externalEffectsAuthorized"]!=false{continue;}
  let study=q["actualHostRevalidatedNativeOutcomeStudies"].as_array().into_iter().flatten().find(|r|r["taskId"]==source["taskId"]&&r["resultDigest"]==source["resultDigest"]&&r["nativeOutcome"]["digest"]==source["nativeOutcomeDigest"]&&r["selectedArtifactIdentities"].as_array().is_some_and(|a|a.contains(old)));
  let old_refs=previous.iter().filter(|r|r["taskId"]==source["taskId"]&&r["resultDigest"]==source["resultDigest"]&&r["nativeOutcomeDigest"]==source["nativeOutcomeDigest"]).collect::<Vec<_>>();
  let outcome=if let Some(study)=study{&study["nativeOutcome"]}else if !old_refs.is_empty(){&source["nativeOutcome"]}else{continue;};let b=&outcome["body"];if outcome["digest"]!=source["nativeOutcomeDigest"]||outcome["digest"]!=hash(b){continue;}
  let mapping=&source["selectedMapping"];let assessment=&source["originalNativeAssessment"];
  if assessment["resultDigest"]!=b["actualNativeAssessmentDigest"]||assessment["evidenceDigest"]!=b["actualFrozenAssessmentEvidenceDigest"]||assessment["programDigest"]!=b["nativeProgramDigest"]{continue;}
  let fit_ids=mapping_tables(mapping,false).into_iter().filter_map(|r|r["sourceId"].as_str()).collect::<BTreeSet<_>>();
  let held_ids=mapping_tables(mapping,true).into_iter().filter_map(|r|r["sourceId"].as_str()).collect::<BTreeSet<_>>();
  let mut request=json!({"sourceObservations":source["sourceObservations"],"fitSourceIds":fit_ids,"evaluationSourceIds":held_ids});
  if source["reviewedOrdinaryFailureCurriculum"].is_object(){
   let curriculum=&source["reviewedOrdinaryFailureCurriculum"];
   if curriculum["digest"]!=hash(&curriculum["body"])||mapping["actualOrdinaryFailureCurriculumDigest"]!=curriculum["digest"]{continue;}
   request["ordinaryFailureCurriculum"]=curriculum.clone();
   // This is the exact settled original Work and its previously reviewed
   // source mapping. Only historical replay occurs here, after freeze.
   super::super::workspace::ordinary_goal_outcome::canonicalize_work_source_scopes(&mut request)?;
  }
  let mut exact=None;
  // Old Work can have either source mapping schema. The original complete
  // assessment digest, rather than a new heuristic, selects exact replay.
  for variants in [true,false]{
   let attempt=(||->R<Vec<Value>>{
    let tables=tables_version(&request,c,variants)?;let fit=cohort_cases(&tables,mapping,false)?;let held=cohort_cases(&tables,mapping,true)?;
    let held=if let Some(plan)=super::super::state_trace_synthesis::detect(&fit,mapping,c)?{super::super::state_trace_synthesis::sanitized_cases(&held,&plan)?}else{held};
    projected_cases(&json!(held),&source["actualDerivedInputContract"])
   })();
   let rows=match attempt{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>continue};
   let obs=match engineering::observations(&json!(rows),false){Ok(v)=>v,Err(_)=>continue};
   if engineering::digest("control.engineering.independent-cases",&json!(obs))?==assessment["evidenceDigest"]{exact=Some(rows);break;}
  }
  let Some(rows)=exact else{continue;};
  let source_rows=mapping_tables(mapping,true).into_iter().map(|t|json!({"sourceId":t["sourceId"],"sourceSha256":t["sourceSha256"],"sourceScopeDigest":t["scopeDigest"],"originalIndependentWitnessSha256s":t["originalIndependentWitnessSha256s"],"supportKind":"independent-assessment"})).collect::<Vec<_>>();
  let fit=pins(&b["originalConstructionSourcePins"]);let held=pins(&b["originalIndependentSourcePins"]);
  let evidence=super::super::experience_kernel::executable_case_identity::assessed_cases(assessment,&json!(rows),&source_rows,mapping,&fit)?;
  let Some(identity_rows)=evidence["body"]["actualIndependentExecutableCaseComparisons"].as_array()else{continue;};
  for (row,w) in rows.iter().zip(identity_rows){
   let Some((pin,source_pins,_))=super::super::experience_kernel::executable_case_identity::verified_pin(w,&fit,&held)else{continue;};
   if !wanted.contains(&pin)||study.is_none()&&!old_refs.iter().any(|r|r["actualOriginalHistoricalCasePin"]==pin&&pins(&r["actualOriginalHistoricalContentPins"])==source_pins){continue;}
   // Retention uses original complete inputs/labels exclusively after
   // frozen current assessment. Exact case pin remains the invocation id.
   let mut invocation=row.clone();invocation["id"]=json!(pin);invocation["partition"]=json!("retention");
   original.insert(pin.clone(),json!({"actualOriginalHistoricalCasePin":pin,"taskId":source["taskId"],"resultDigest":source["resultDigest"],"nativeOutcomeDigest":source["nativeOutcomeDigest"],"actualOriginalHistoricalContentPins":source_pins,"actualOriginalPortableStageInputWitnessDigest":w["actualOriginalPortableStageInputWitnessDigest"],"actualOriginalPortableStageExpectedOutputWitnessDigest":w["actualOriginalPortableStageExpectedOutputWitnessDigest"]}));
   recovered.insert(pin,invocation);
  }
 }
 Ok((recovered.into_values().collect(),wanted,original.into_values().collect()))
}
/// Protect historically qualified reusable *mechanisms*, in addition to
/// exact whole-output case coverage. A local state-transition capability is
/// an actual independent interface; an anonymous operator or macro is only
/// a source-qualified carrier association, never a standalone causal proof.
/// Each obligation keeps its own original assessment and row scope.
fn mechanism_inventory(cap:&Value)->R<BTreeMap<String,Value>>{
 super::super::native_skill::validate_capsule(cap)?;
 let mut out=BTreeMap::new();
 let add=|out:&mut BTreeMap<String,Value>,kind:&str,identity:Value,qualification:&Value,interface:&Value,stage:&Value,standalone:bool|->R<()>{
  let ib=&interface["body"];let pairs=ib["actualIndependentRowWitnesses"].as_array().into_iter().flatten().filter_map(|row|Some((row["actualIndependentInputDigest"].as_str()?.to_owned(),row["actualIndependentOutputDigest"].as_str()?.to_owned()))).collect::<BTreeSet<_>>();
  let Some(proof)=qualification["digest"].as_str()else{return Err("E_INTEGRITY: original mechanism-specific qualification identity".into());};
  let Some(interface_pin)=interface["digest"].as_str()else{return Err("E_INTEGRITY: original mechanism-specific observed role interface".into());};
  let signature=hash(&json!([kind,identity]));
  // Distinct independently observed carriers of the same mechanism remain
  // separate obligations. They can have different rare source cases.
  let id=hash(&json!([signature,proof,interface_pin,stage["programDigest"]]));
  out.insert(id.clone(),json!({"actualMechanismObligationId":id,"actualReusableMechanismIdentity":signature,"kind":kind,
    "actualOriginalMechanismQualificationDigest":proof,"actualOriginalMechanismInterfaceDigest":interface_pin,"actualQualifiedCarrierStageProgramDigest":stage["programDigest"],
    "actualOriginalMechanismIndependentResultDigest":ib["actualIndependentAssessmentResultDigest"],
    "actualOriginalMechanismIndependentEvidenceDigest":ib["actualIndependentEvidenceDigest"],
    "actualOriginalIndependentlyBoundRoleWitnessPairs":pairs,"actualStandaloneMechanismQualificationEstablished":standalone,
    "actualCarrierAssociationOnly":!standalone,"historicalValuesRetained":false,"externalEffectsAuthorized":false}));Ok(())
 };
 let body=&cap["body"];
 for stage in body["stages"].as_array().into_iter().flatten(){
  let current=&stage["actualIndependentObservedInterfaceExpansion"];
  if body["originalObservedTransitionInterface"].is_object(){
   let transition=&body["originalObservedTransitionInterface"];let b=&transition["body"];
   if b["stageProgramDigest"]==stage["programDigest"]&&b["actualIndependentOriginalTransitionsPassed"]==true{
    // The local transition's typed role identity may be preserved by a
    // different independently assessed implementation, provided original
    // rare transitions still replay. A generic numeric function cannot
    // silently replace the recurrent execution contract.
    add(&mut out,"independently-qualified-local-transition",b["roles"].clone(),transition,current,stage,true)?;
   }
  }
  let (behavior,interface)=if stage["actualQualifiedBehavioralOperatorManifest"].is_object(){(&stage["actualQualifiedBehavioralOperatorManifest"],current)}
   else{let b=&stage["actualHistoricalQualifiedBehavioralOperatorManifest"]["body"];(&b["originalQualifiedOperatorManifest"],&b["originalQualifiedCarrierInterface"])};
  if behavior.is_object(){let b=&behavior["body"];let mut roles=b["actualCanonicalRoleContract"].as_array().cloned().unwrap_or_default();for row in &mut roles{if let Some(o)=row.as_object_mut(){o.remove("actualCurrentRole");}}roles.sort_by_key(Value::to_string);
   add(&mut out,"source-qualified-anonymous-operator-carrier",json!([b["actualAnonymousOperatorProgramDigest"],roles]),behavior,interface,stage,false)?;
  }
  let (macro_proof,interface)=if stage["actualQualifiedReusableAbstractionManifest"].is_object(){(&stage["actualQualifiedReusableAbstractionManifest"],current)}
   else{let b=&stage["actualHistoricalQualifiedAbstractionCarrier"]["body"];(&b["originalQualifiedAbstractionManifest"],&b["originalIndependentCarrierInterfaceProof"])};
  if macro_proof.is_object(){for row in macro_proof["body"]["actualQualifiedReusableProductions"].as_array().into_iter().flatten(){
   add(&mut out,"source-qualified-abstract-production-carrier",json!([row["productionDigest"],row["resultType"],hash(&row["valueFreeTypedMacroTemplate"])]),macro_proof,interface,stage,false)?;
  }}
 }
 Ok(out)
}
pub(super) fn mechanism_preservation(prior:&Value,candidate:&Value,replay:&Value,assessment:&Value)->R<Value>{
 let protected=mechanism_inventory(prior)?;let available=mechanism_inventory(candidate)?;
 let rb=&replay["body"];let valid_replay=replay["state"]=="historical-original-regression-evaluated"&&rb["actualHistoricalIncumbentArtifact"]==prior["digest"]&&rb["actualFrozenCandidateProgramDigest"]==assessment["programDigest"]&&rb["actualFreshIndependentResultDigest"]==assessment["resultDigest"]&&rb["historicalRegressionIsNewIndependentGain"]==false;
 let preserved_cases=if valid_replay{pins(&replay["actualHistoricallyPreservedCasePins"])}else{BTreeSet::new()};
 let replay_pairs=rb["actualHistoricalOriginalWorkCaseReferences"].as_array().into_iter().flatten().filter(|r|r["actualOriginalHistoricalCasePin"].as_str().is_some_and(|p|preserved_cases.contains(p))).filter_map(|r|Some(((r["actualOriginalPortableStageInputWitnessDigest"].as_str()?.to_owned(),r["actualOriginalPortableStageExpectedOutputWitnessDigest"].as_str()?.to_owned()),r["actualOriginalHistoricalCasePin"].as_str()?.to_owned()))).collect::<BTreeMap<_,_>>();
 let mut rows=Vec::new();let mut missing=BTreeSet::new();
 for (id,obligation)in &protected{
  let required=serde_json::from_value::<BTreeSet<(String,String)>>(obligation["actualOriginalIndependentlyBoundRoleWitnessPairs"].clone()).map_err(|e|format!("E_INTEGRITY: original mechanism witness pairs: {e}"))?;
  let matching=available.values().filter(|r|r["actualReusableMechanismIdentity"]==obligation["actualReusableMechanismIdentity"]&&r["kind"]==obligation["kind"]&&r["actualStandaloneMechanismQualificationEstablished"]==obligation["actualStandaloneMechanismQualificationEstablished"]).collect::<Vec<_>>();
  let unchanged=matching.iter().copied().find(|r|r["actualOriginalMechanismQualificationDigest"]==obligation["actualOriginalMechanismQualificationDigest"]&&r["actualOriginalMechanismInterfaceDigest"]==obligation["actualOriginalMechanismInterfaceDigest"]&&r["actualQualifiedCarrierStageProgramDigest"]==obligation["actualQualifiedCarrierStageProgramDigest"]);
  let exact_cases=required.iter().filter_map(|p|replay_pairs.get(p).cloned()).collect::<BTreeSet<_>>();let fully_replayed=!required.is_empty()&&required.iter().all(|p|replay_pairs.contains_key(p));
  // An unchanged independently sourced mechanism preserves its existing
  // authority, not a new improvement. Otherwise both the new mechanism
  // qualification AND each original independently bound rare role result
  // must be present. Whole-candidate aggregate success alone never counts.
  let selected=unchanged.or_else(||if fully_replayed{matching.first().copied()}else{None});
  if selected.is_none(){missing.insert(id.clone());}
  rows.push(json!({"actualProtectedOriginalMechanism":obligation,"actualCorrespondingQualifiedCandidateMechanism":selected,"actualUnchangedOriginalQualificationPreserved":unchanged.is_some(),"actualOriginalRareRoleCaseCoverageComplete":fully_replayed,
    "actualPreservedIndependentlyBoundHistoricalCasePins":exact_cases,"actualMechanismPreserved":selected.is_some(),
    "actualOriginalMechanismRoleWitnessCount":required.len(),"actualPreservedOriginalRoleWitnessCount":required.iter().filter(|p|replay_pairs.contains_key(*p)).count()}));
 }
 let body=json!({"schema":"asterion.control.independently-bound-mechanism-nonregression/1","actualOriginalIncumbentCapsuleDigest":prior["digest"],"actualIndependentlyAssessedCandidateCapsuleDigest":candidate["digest"],"actualFrozenCandidateProgramDigest":assessment["programDigest"],"actualFreshIndependentResultDigest":assessment["resultDigest"],
  "actualProtectedOriginalMechanismCount":protected.len(),"actualProtectedMechanismPreservationRows":rows,"actualMissingOriginalMechanismObligationIds":missing,
  "actualCompleteHistoricallyQualifiedMechanismPreservation":missing.is_empty(),"wholeOutcomeAggregateIsNotMechanismQualification":true,"historicalValuesRetained":false,"activationAuthorized":false,"externalEffectsAuthorized":false});
 Ok(json!({"body":body,"digest":hash(&body)}))
}
pub(super) fn resume(v:&mut Value,q:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 let old=v["actualHistoricalRegressionTarget"].clone();let candidate=v["candidate"].clone();
 if candidate["programDigest"]!=v["assessment"]["programDigest"]||v["assessment"]["passed"]!=true{return Err("E_INTEGRITY: historical regression requires frozen independently successful candidate".into());}
 let source_revision=hash(&q["actualHostOriginalHistoricalRegressionSources"]);
 let (basis,available,wanted)=if v["historicalRegressionChild"].is_null(){
  let (rows,wanted,original)=historical_rows(q,&old,c)?;let available=rows.iter().filter_map(|r|r["id"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
  let basis=json!({"actualHistoricalIncumbentArtifact":old,"actualFrozenCandidateProgramDigest":candidate["programDigest"],"actualFreshIndependentResultDigest":v["assessment"]["resultDigest"],"actualKnownPriorSuccessCasePins":wanted,"actualReopenedPriorSuccessCasePins":available,"actualReopenedHistoricalReplayInputDigest":hash(&json!(rows)),"actualReopenedHistoricalSourceRevision":source_revision,"actualHistoricalOriginalWorkCaseReferences":original,"historicalRegressionIsNewIndependentGain":false,"historicalLabelsUsedToConstructAlternateCandidate":false,"externalEffectsAuthorized":false});
  if rows.is_empty(){return Ok(json!({"state":"historical-original-regression-unavailable","body":basis,"actualHistoricallyPreservedCasePins":[],"actualHistoricalReplayComplete":false}));}
  let child=engineering::start_evaluation(&json!({"program":candidate["program"],"cases":rows}))?;
  v["historicalRegressionChild"]=child;v["historicalRegressionBasis"]=basis.clone();(basis,available,wanted)
 }else{
  let basis=v["historicalRegressionBasis"].clone();if basis["actualReopenedHistoricalSourceRevision"]!=source_revision||basis["actualFrozenCandidateProgramDigest"]!=candidate["programDigest"]||basis["actualFreshIndependentResultDigest"]!=v["assessment"]["resultDigest"]||basis["actualHistoricalIncumbentArtifact"]!=old{return Err("E_INTEGRITY: original historical replay source scope changed".into());}
  let available=pins(&basis["actualReopenedPriorSuccessCasePins"]);let wanted=pins(&basis["actualKnownPriorSuccessCasePins"]);(basis,available,wanted)
 };
 let replay=engineering::resume_evaluation(&v["historicalRegressionChild"],grant,c)?;
 if replay["state"]=="suspended"{v["historicalRegressionChild"]=replay["checkpoint"].clone();return Ok(json!({"state":"suspended","blocker":replay["blocker"]}));}
 if replay["state"]!="evaluated"||replay["programDigest"]!=candidate["programDigest"]{return Err("E_INTEGRITY: original historical candidate program changed".into());}
 let mut passed=BTreeSet::new();let mut failed=BTreeSet::new();
 for r in replay["results"].as_array().into_iter().flatten(){let Some(id)=r["observation"].as_str().filter(|id|available.contains(*id))else{return Err("E_INTEGRITY: historical regression outcome outside exact prior cases".into());};if r["passed"]==true{passed.insert(id.to_owned());}else{failed.insert(id.to_owned());}}
 if passed.union(&failed).cloned().collect::<BTreeSet<_>>()!=available{return Err("E_INTEGRITY: incomplete historical replay result extent".into());}
 let complete=available==wanted&&passed==wanted&&!wanted.is_empty();
 v["historicalRegressionChild"]=Value::Null;v["historicalRegressionBasis"]=Value::Null;
 Ok(json!({"state":"historical-original-regression-evaluated","body":basis,"actualHistoricalRegressionResultDigest":replay["resultDigest"],"actualHistoricallyPreservedCasePins":passed,"actualHistoricalRegressionFailureCasePins":failed,"actualHistoricalReplayComplete":complete,"historicalValuesRetained":false}))
}
