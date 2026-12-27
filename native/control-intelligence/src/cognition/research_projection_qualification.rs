//! Independently qualify actual source-derived conclusion role projections
//! and witness extensions using the same reviewed document/research source
//! partition as exact and representation-neutral concept transfer. The
//! prior source implication remains a conditional candidate, not an
//! asserted destination relation. Every mapping is frozen from fit inputs.
use super::*;
use super::super::projection;
const SCHEMA:&str="asterion.control.independent-conclusion-role-projection-study/1";
fn revision_pin(w:&Value,rule:&Rule,target:&Role,fit:&[&Record],held:&[&Record],attributed:bool)->String{
 hash(&json!([SCHEMA,w["witnessDigest"],w["actualSupportingAndCounterexampleWitnessDigests"],rule,target,fit.iter().map(|r|identity(r)).collect::<Vec<_>>(),held.iter().map(|r|identity(r)).collect::<Vec<_>>(),attributed]))
}
fn alternative(id:&str,row:&Value)->Value{let r=&row["restored"];
 json!({"mappingDigest":id,"roles":r["actualMappedRoles"],"actualFitCorrespondenceWitness":row["fitRecord"],"actualSourceConclusionRoleProjection":r["actualSourceConclusionRoleProjection"],"actualReversibleRepresentationRoleBridge":r["actualReversibleRepresentationRoleBridge"],
 "actualProjectedCurrentConditionalCandidateRuleDigest":hash(&r["candidateRule"]),"actualProjectedCurrentExecutableRuleDigest":hash(&r["actualCurrentExecutableCandidateRule"]),
 "actualCurrentInputOnlyProjectionMappingDigest":r["mappingDigest"],"actualFreshContextualRoleBindingDigest":r["actualCurrentContextualRoleBindingDigest"],"actualFreshFieldRoleBindingDigest":r["actualCurrentFieldRoleBindingDigest"]})
}
fn assessment_row(id:&str,row:&Value,comparisons:&[Value],attributed:bool)->Value{
 let mut value=assessment(id,row,comparisons,attributed);value["actualSourceConclusionRoleProjection"]=row["restored"]["actualSourceConclusionRoleProjection"].clone();value
}
fn add_candidates(candidates:&mut serde_json::Map<String,Value>,result:&Value,r:&Record)->R<()>{
 for row in result["candidateRules"].as_array().into_iter().flatten(){
  if !row["actualSourceConclusionRoleProjection"].is_object(){return Err("E_INTEGRITY: current projected source role proof unavailable".into());}
  let id=semantic_candidate_id(row);candidates.entry(id).or_insert_with(||json!({"fitRecord":identity(r),"restored":row}));
 }Ok(())
}
pub(in super::super) fn study(w:&Value,rule:&Rule,current:&[(&Value,String,Value)],prior:&[Value],mapping_roots:Option<&BTreeSet<String>>,attributed:bool,grant:u64,memory:u64,c:&AtomicBool)->R<Value>{
 let mut reports=vec![];let mut eligible=0usize;let mut work=grant;let mut blocker=Value::Null;let template=portable_rule_template(rule);
 for(target,records)in collect_represented(w,current)?{
  let Some((fit,held))=partition(&records,mapping_roots,attributed)else{continue;};
  if !fit.iter().any(|r|projection::relevant(&template,&r.target)){continue;}
  eligible+=1;let pin=revision_pin(w,rule,&target,&fit,&held,attributed);
  let saved=prior.iter().find(|r|r["actualSourceConclusionRoleProjectionStudy"]==true&&r["actualTransferEvidenceRevision"]==pin&&r["actualRetainedExperienceWitnessDigest"]==w["witnessDigest"]);
  if let Some(done)=saved.filter(|r|r["actualSearchFrontierTerminal"]==true){reports.push(done.clone());continue;}
  let mut state=if let Some(row)=saved{let cp=&row["pendingSearch"];if cp["digest"]!=hash(&cp["body"])||cp["body"]["schema"]!=SCHEMA||cp["body"]["revision"]!=pin{return Err("E_INTEGRITY: exact original projection qualification cursor changed".into());}cp["body"].clone()}else{json!({"schema":SCHEMA,"revision":pin,"fitAt":0,"fitCursor":null,"fitSchedule":[],"candidates":{},"fitFrozen":false,"manifest":null,"assessAt":0,"comparisons":[],"assessments":[]})};
  loop{
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: current original projected concept qualification".into());}
   if work==0{break;}let mem=match remaining_memory(&state,memory){Ok(n)=>n,Err(min)=>{blocker=json!({"kind":"memory","minimumMemoryBytes":min});break;}};
   if state["fitFrozen"]!=true{
    let at=state["fitAt"].as_u64().unwrap_or(u64::MAX)as usize;if at>fit.len(){return Err("E_INTEGRITY: projected original fit context cursor changed".into());}
    if at==fit.len(){let candidates=state["candidates"].as_object().ok_or("E_INTEGRITY: actual original projection candidate inventory")?;let manifest=hash(&json!(candidates.keys().collect::<Vec<_>>()));state["manifest"]=json!(manifest);state["fitFrozen"]=json!(true);work-=1;continue;}
    let r=fit[at];if !projection::relevant(&template,&r.target){state["fitAt"]=json!(at+1);state["fitCursor"]=Value::Null;work-=1;continue;}
    let offered=work;let result=projection::resume(&template,&r.facts,&query(rule,r),offered,mem,c,(!state["fitCursor"].is_null()).then_some(&state["fitCursor"]))?;
    let used=result["used"].as_u64().unwrap_or(0);if used>work{return Err("E_RESOURCE: native original projected concept fit exceeded grant".into());}work-=used;
    // The exact renewable schedule makes a public source certificate
    // reproducible even when competing equivalent role maps were found
    // in different quanta. Record no observed outcome labels.
    state["fitSchedule"].as_array_mut().ok_or("E_INTEGRITY: exact original projected fit schedule")?.push(json!({"originalInputOnlyFitWitnessDigest":hash(&identity(r)),"actualWorkGrant":offered,"actualMemoryGrant":mem,"actualWorkUsed":used,"actualVariantSearchComplete":result["complete"],"actualInputOnlyCandidateResultDigest":hash(&result["candidateRules"])}));
    add_candidates(state["candidates"].as_object_mut().ok_or("E_INTEGRITY: actual projection candidate inventory")?,&result,r)?;
    if result["complete"]==true{state["fitAt"]=json!(at+1);state["fitCursor"]=Value::Null;work=work.saturating_sub(1);}
    else{state["fitCursor"]=result["checkpoint"].clone();if !result["blocker"].is_null(){blocker=result["blocker"].clone();}break;}
   }else{
    if !attributed&&!(held.iter().any(|r|r.expected)&&held.iter().any(|r|!r.expected)){break;}
    let at=state["assessAt"].as_u64().unwrap_or(u64::MAX)as usize;let pool=state["candidates"].as_object().ok_or("E_INTEGRITY: frozen projected relation candidate set")?;
    if state["manifest"]!=hash(&json!(pool.keys().collect::<Vec<_>>()))||at>pool.len(){return Err("E_INTEGRITY: frozen projection manifest changed".into());}
    if at==pool.len(){break;}let(id,candidate)=pool.iter().nth(at).unwrap();let id=id.clone();let candidate=candidate.clone();
    let mut executable:Rule=serde_json::from_value(candidate["restored"]["actualCurrentExecutableCandidateRule"].clone()).map_err(|e|e.to_string())?;
    let negative=executable.conclusion.negative;executable.conclusion.negative=false;
    let comparisons=state["comparisons"].as_array().ok_or("E_INTEGRITY: projected independent consequence cursor")?;
    if comparisons.len()>held.len(){return Err("E_INTEGRITY: projected independent consequence cursor changed".into());}
    if comparisons.len()==held.len(){let assessed=assessment_row(&id,&candidate,comparisons,attributed);state["assessments"].as_array_mut().ok_or("E_INTEGRITY: projected independent candidate assessments")?.push(assessed);state["assessAt"]=json!(at+1);state["comparisons"]=json!([]);work-=1;continue;}
    let observed=held[comparisons.len()];work-=1;if work==0{break;}let(result,used)=predict_conditional_relational_hypothesis_measured(&executable,&observed.facts,&observed.target,work,c)?;
    if used>work{return Err("E_RESOURCE: original projected independent native assessment exceeded grant".into());}work-=used;
    let Some(fire)=result else{break;};state["comparisons"].as_array_mut().unwrap().push(compare_row(observed,fire,negative,attributed));
   }
  }
  let candidates=state["candidates"].as_object().ok_or("E_INTEGRITY: current projected candidate inventory")?;let assessments=state["assessments"].as_array().ok_or("E_INTEGRITY: actual projected qualification comparisons")?;
  let frozen=state["fitFrozen"]==true;let contrast=frozen&&held.iter().any(|r|r.expected)&&held.iter().any(|r|!r.expected);let terminal=frozen&&(state["assessAt"].as_u64()==Some(candidates.len()as u64)||!attributed&&!contrast);
  let yes=assessments.iter().filter(|r|r["allIndependentObservedOutcomesMatched"]==true).count();let no=assessments.iter().filter(|r|r["actualExplicitCounterexampleCount"].as_u64().unwrap_or(0)>0).count();let unknown=assessments.len().saturating_sub(yes+no);
  reports.push(json!({"actualSourceConclusionRoleProjectionStudy":true,"actualRetainedExperienceWitnessDigest":w["witnessDigest"],"actualRetainedExperienceId":w["experienceId"],"priorSourceDependencies":w["sourceDependencies"],"actualHistoricalSourceCompetition":w["actualScopedCompetenceCompetition"],"actualSupportingAndCounterexampleWitnessDigests":w["actualSupportingAndCounterexampleWitnessDigests"],
   "logicalRole":target.0,"actualTargetArity":target.1,"actualInputOnlyRoleCorrespondenceSourceRecords":fit.iter().map(|r|identity(r)).collect::<Vec<_>>(),"actualIndependentDestinationAssessmentSourceRecords":held.iter().map(|r|identity(r)).collect::<Vec<_>>(),
   "actualTransferEvidenceRevision":pin,"actualOriginalInputOnlyProjectionSchedule":state["fitSchedule"],"pendingSearch":{"digest":hash(&state),"body":state},"pendingAssessment":null,"pendingCursorContainsCurrentSourceBindings":true,"pendingCursorReusableOnlyWithExactCurrentSourceRevision":true,
   "actualFrozenCandidateMappingManifest":state["manifest"],"actualCandidateMapCount":candidates.len(),"actualFrozenStructuralRoleAlternatives":if frozen{candidates.iter().map(|(id,r)|alternative(id,r)).collect::<Vec<_>>()}else{vec![]},"actualIndependentMappingAssessments":assessments,
   "actualSupportedConditionalMappingCount":yes,"actualRejectedConditionalMappingCount":no,"actualUnresolvedConditionalMappingCount":unknown,
   "actualSearchAndAssessmentComplete":terminal&&(attributed||contrast),"actualSearchFrontierTerminal":terminal,"sourceAttributedConditionalOnly":attributed,"actualContrastingIndependentOriginalOutcomesAvailable":contrast,
   "sourceAndInputDisjointFromPriorAndDestinationConstruction":true,"outcomeUsedToConstructRoleMapping":false,"actualCurrentWorldTruthEstablished":false,"automaticRetentionAuthorized":false,"externalEffectsAuthorized":false}));
 }
 let complete=reports.len()==eligible&&reports.iter().all(|r|r["actualSearchFrontierTerminal"]==true);
 Ok(json!({"reports":reports,"actualEligibleTargetCount":eligible,"complete":complete,"used":grant.saturating_sub(work),"blocker":blocker,"externalEffectsAuthorized":false}))
}
/// Revalidate public source certificates without relying on private Work
/// cursors. Reproduce the exact input-only projected hypothesis manifest
/// once across original fit rows, then replay each held source consequence.
/// No held evidence is passed to the projection mapper.
pub(in super::super) fn validate_attributed(w:&Value,rule:&Rule,current:&[(&Value,String,Value)],mapping_roots:&BTreeSet<String>,report:&Value,grant:u64,c:&AtomicBool)->R<()>{
 if report["actualSourceConclusionRoleProjectionStudy"]!=true||report["sourceAttributedConditionalOnly"]!=true||report["outcomeUsedToConstructRoleMapping"]!=false||report["actualSearchFrontierTerminal"]!=true||report["actualSearchAndAssessmentComplete"]!=true||report["actualCurrentWorldTruthEstablished"]!=false||report["externalEffectsAuthorized"]!=false||report["sourceAndInputDisjointFromPriorAndDestinationConstruction"]!=true{return Err("E_INTEGRITY: exact independent original projected concept report required".into());}
 let target=(report["logicalRole"].as_str().ok_or("E_INTEGRITY: projected current target role")?.to_owned(),report["actualTargetArity"].as_u64().ok_or("E_INTEGRITY: projected current target arity")? as usize);
 let mut groups=collect_represented(w,current)?;let records=groups.remove(&target).ok_or("E_INTEGRITY: original projected target contexts unavailable")?;
 let(fit,held)=partition(&records,Some(mapping_roots),true).ok_or("E_INTEGRITY: original projected source partitions unavailable")?;
 if report["actualTransferEvidenceRevision"]!=revision_pin(w,rule,&target,&fit,&held,true)||report["actualInputOnlyRoleCorrespondenceSourceRecords"]!=json!(fit.iter().map(|r|identity(r)).collect::<Vec<_>>())||report["actualIndependentDestinationAssessmentSourceRecords"]!=json!(held.iter().map(|r|identity(r)).collect::<Vec<_>>()){return Err("E_INTEGRITY: exact original projected relation source scope changed".into());}
 let template=portable_rule_template(rule);let mut remaining=grant;let mut candidates=serde_json::Map::new();let schedule=report["actualOriginalInputOnlyProjectionSchedule"].as_array().ok_or("E_INTEGRITY: public original projected role schedule missing")?;let mut scheduled=0usize;
 // Reproduce the actual input-only scheduling quanta, since equivalent
 // role hypotheses may arrive in different orders under different grants.
 // The public report carries exact source witness ids and candidate
 // digests, not archived bound observations.
 for r in &fit{
  if !projection::relevant(&template,&r.target){continue;}
  let mut cursor=Value::Null;loop{
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: original projected source role replay".into());}
   let quantum=schedule.get(scheduled).ok_or("E_INTEGRITY: incomplete original projected fit schedule")?;
   if quantum["originalInputOnlyFitWitnessDigest"]!=hash(&identity(r)){return Err("E_INTEGRITY: original projected fit scheduling source changed".into());}
   let offered=quantum["actualWorkGrant"].as_u64().filter(|n|*n>0).ok_or("E_INTEGRITY: original projected fit work grant")?;let memory=quantum["actualMemoryGrant"].as_u64().filter(|n|*n>0).ok_or("E_INTEGRITY: original projected fit memory grant")?;
   let expected_used=quantum["actualWorkUsed"].as_u64().unwrap_or(u64::MAX);if remaining<expected_used{return Err("E_RESOURCE: original projected source role replay requires renewed work grant".into());}
   let granted=offered.min(remaining);let result=projection::resume(&template,&r.facts,&query(rule,r),granted,memory,c,(!cursor.is_null()).then_some(&cursor))?;
   let used=result["used"].as_u64().unwrap_or(0);if used>granted||used!=expected_used||result["complete"]!=quantum["actualVariantSearchComplete"]||hash(&result["candidateRules"])!=quantum["actualInputOnlyCandidateResultDigest"]{return Err((if granted<offered{"E_RESOURCE: exact original projected fit schedule requires renewed work grant"}else{"E_INTEGRITY: exact original projected fit quantum changed"}).into());}remaining-=used;scheduled+=1;
   add_candidates(&mut candidates,&result,r)?;
   if result["complete"]==true{break;}cursor=result["checkpoint"].clone();
  }
 }
 if scheduled!=schedule.len(){return Err("E_INTEGRITY: original projected fit schedule contains extra contexts".into());}
 let manifest=hash(&json!(candidates.keys().collect::<Vec<_>>()));
 if report["actualFrozenCandidateMappingManifest"]!=manifest||report["actualCandidateMapCount"].as_u64()!=Some(candidates.len()as u64)||report["actualFrozenStructuralRoleAlternatives"]!=json!(candidates.iter().map(|(id,row)|alternative(id,row)).collect::<Vec<_>>()){return Err("E_INTEGRITY: original fit-only projected concept manifest changed".into());}
 let assessments=report["actualIndependentMappingAssessments"].as_array().ok_or("E_INTEGRITY: actual independent projected conditional assessment")?;
 if assessments.len()!=candidates.len(){return Err("E_INTEGRITY: independent projected relation assessment count changed".into());}
 let(mut yes,mut no,mut unknown)=(0usize,0usize,0usize);
 for ((id,candidate),actual)in candidates.iter().zip(assessments){
  let mut executable:Rule=serde_json::from_value(candidate["restored"]["actualCurrentExecutableCandidateRule"].clone()).map_err(|e|e.to_string())?;let negative=executable.conclusion.negative;executable.conclusion.negative=false;
  let source=fit.iter().find(|r|identity(r)==candidate["fitRecord"]).ok_or("E_INTEGRITY: projected original fit context unavailable")?;
  let(fire,used)=predict_conditional_relational_hypothesis_measured(&executable,&source.facts,&source.target,remaining,c)?;remaining=remaining.saturating_sub(used);
  if fire!=Some(true){return Err("E_INTEGRITY: actual original projected premise binding did not replay".into());}
  let mut comparisons=vec![];for r in &held{let(fire,used)=predict_conditional_relational_hypothesis_measured(&executable,&r.facts,&r.target,remaining,c)?;remaining=remaining.saturating_sub(used);let fire=fire.ok_or("E_RESOURCE: original independent projected consequence replay incomplete")?;comparisons.push(compare_row(r,fire,negative,true));}
  let expected=assessment_row(id,candidate,&comparisons,true);if &expected!=actual{return Err("E_INTEGRITY: exact original projected consequence changed".into());}
  if expected["actualExplicitCounterexampleCount"].as_u64().unwrap_or(0)>0{no+=1;}else if expected["allIndependentObservedOutcomesMatched"]==true{yes+=1;}else{unknown+=1;}
 }
 if report["actualSupportedConditionalMappingCount"]!=json!(yes)||report["actualRejectedConditionalMappingCount"]!=json!(no)||report["actualUnresolvedConditionalMappingCount"]!=json!(unknown){return Err("E_INTEGRITY: actual independently projected concept qualification counts changed".into());}
 Ok(())
}
