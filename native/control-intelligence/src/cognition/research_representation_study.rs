//! Independently qualify reversible relation representation transfer on
//! original authored/source records. Source selection and actual role
//! construction are completed and frozen before any held outcome is judged.
//! A destination representation is not a new factual assertion.
use super::*;
#[path="research_projection_qualification.rs"] pub(super) mod projection_qualification;
const SCHEMA:&str="asterion.control.independent-relation-representation-study/1";

fn collect_represented(w:&Value,current:&[(&Value,String,Value)])->R<BTreeMap<Role,Vec<Record>>>{
 let e=&w["originalEvidenceReceipt"];let history=w["originalEvidenceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let prior_roots=e["originalSourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let prior_inputs=e["originalFitInputRelationPins"].as_array().into_iter().flatten().filter_map(Value::as_str).chain(e["originalIndependentHeldInputRelationPins"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect::<BTreeSet<_>>();
 let mut groups=BTreeMap::<Role,Vec<Record>>::new();if prior_inputs.is_empty(){return Ok(groups);}
 for(s,p,row)in current{
  if s["sourceId"].as_str().is_some_and(|x|prior_roots.contains(x))||s["sourceRoot"].as_str().is_some_and(|x|prior_roots.contains(x)){continue;}
  let Ok(outcome)=serde_json::from_value::<Atom>(row["outcome"].clone())else{continue;};let Ok(facts)=serde_json::from_value::<Vec<Atom>>(row["facts"].clone())else{continue;};
  if outcome.validate(true).is_err()||facts.iter().any(|a|a.validate(true).is_err()||a==&outcome||a==&outcome.opposite()){continue;}
  let input=original_relational_input_pin(&facts)?;if prior_inputs.contains(input.as_str()){continue;}
  let r=Record{source:(*s).clone(),pointer:p.clone(),facts,target:Atom{negative:false,..outcome.clone()},expected:!outcome.negative,input};
  if !line(&r).iter().all(|p|!history.contains(p.as_str())){continue;}
  groups.entry(sig(&r.target)).or_default().push(r);
 }
 for rows in groups.values_mut(){rows.sort_by_key(|r|(r.source["sourceSha256"].to_string(),r.input.clone(),r.pointer.clone()));}Ok(groups)
}
fn partition<'a>(records:&'a[Record],mapping_roots:Option<&BTreeSet<String>>,attribution_only:bool)->Option<(Vec<&'a Record>,Vec<&'a Record>)>{
 let first=records.iter().find(|r|mapping_roots.is_none_or(|roots|r.source["sourceId"].as_str().is_some_and(|id|roots.contains(id))))?;let fit_id=&first.source["sourceId"];
 let fit=records.iter().filter(|r|mapping_roots.map_or(r.source["sourceId"]==*fit_id,|roots|r.source["sourceId"].as_str().is_some_and(|id|roots.contains(id)))).collect::<Vec<_>>();
 let fit_line=fit.iter().flat_map(|r|line(r)).collect::<BTreeSet<_>>();let fit_inputs=fit.iter().map(|r|r.input.as_str()).collect::<BTreeSet<_>>();
 let mut seen=BTreeSet::new();let held=records.iter().filter(|r|r.source["sourceId"]!=*fit_id&&mapping_roots.is_none_or(|roots|r.source["sourceId"].as_str().is_some_and(|id|!roots.contains(id)))&&line(r).is_disjoint(&fit_line)&&!fit_inputs.contains(r.input.as_str())&&seen.insert(if attribution_only{hash(&json!([r.input,r.target,r.source["sourceSha256"],r.pointer]))}else{r.input.clone()})).collect::<Vec<_>>();
 (!fit.is_empty()&&!held.is_empty()).then_some((fit,held))
}
fn revision(w:&Value,rule:&Rule,target:&Role,fit:&[&Record],held:&[&Record],attribution_only:bool)->String{
 hash(&json!([SCHEMA,w["witnessDigest"],w["actualSupportingAndCounterexampleWitnessDigests"],rule,target,fit.iter().map(|r|identity(r)).collect::<Vec<_>>(),held.iter().map(|r|identity(r)).collect::<Vec<_>>(),attribution_only]))
}
fn query(rule:&Rule,r:&Record)->Atom{Atom{negative:rule.conclusion.negative,..r.target.clone()}}
fn semantic_candidate_id(row:&Value)->String{let a=&row["actualCurrentExecutableCandidateRule"];let p=&row["candidateRule"];hash(&json!([a["premises"],a["conclusion"],p["premises"],p["conclusion"]]))}
fn compact_alternative(id:&str,row:&Value)->R<Value>{
 let r=&row["restored"];let flat=&row["flat"];let abstract_rule:Rule=serde_json::from_value(flat["candidateRule"].clone()).map_err(|e|e.to_string())?;
 let executable:Rule=serde_json::from_value(flat["actualCurrentExecutableCandidateRule"].clone()).map_err(|e|e.to_string())?;
 let params=context_parameters(&abstract_rule,&executable)?;
 Ok(json!({"mappingDigest":id,"roles":r["actualMappedRoles"],"actualReversibleRepresentationRoleBridge":r["actualReversibleRepresentationRoleBridge"],"actualFitCorrespondenceWitness":row["fitRecord"],
 "actualFlatMappingDigest":flat["mappingDigest"],"actualFlatRuleDigest":hash(&flat["candidateRule"]),"actualFlatExecutableDigest":hash(&flat["actualCurrentExecutableCandidateRule"]),
 "actualFreshContextualRoleBindings":params,"actualFreshContextualRoleBindingDigest":r["actualCurrentContextualRoleBindingDigest"],"actualFreshFieldRoleBindingDigest":r["actualCurrentFieldRoleBindingDigest"]}))
}
fn compare_row(observed:&Record,fire:bool,negative:bool,attributed:bool)->Value{
 let matched=if attributed{if fire{Some(!negative==observed.expected)}else{None}}else{Some(if negative{!fire==observed.expected}else{fire==observed.expected})};
 let actual_case=crate::cognition::semantic::relational_context_identity::original_record_case(observed.source["sourceSha256"].as_str().unwrap_or(""),&observed.input,&crate::cognition::semantic::relational_context_identity::anonymous_query_pin(&observed.target),&json!(observed.expected));
 json!({"actualExactIndependentRelationalCase":actual_case,"source":identity(observed),"actualFrozenPrediction":fire,"actualOriginalObservedOutcomePolarity":observed.expected,"actualPredictionMatched":matched,"actualConditionalPremiseNotEstablished":attributed&&!fire,"actualExplicitContraryConsequenceObserved":attributed&&matched==Some(false),"sourceAttributedConditionalOnly":attributed})
}
fn assessment(id:&str,row:&Value,comparisons:&[Value],attributed:bool)->Value{
 let r=&row["restored"];let yes=comparisons.iter().filter(|v|v["actualPredictionMatched"]==true).count();let no=comparisons.iter().filter(|v|v["actualPredictionMatched"]==false).count();
 json!({"mappingDigest":id,"actualMappedRoles":r["actualMappedRoles"],"conditionalCandidateRule":r["candidateRule"],"actualReversibleRepresentationRoleBridge":r["actualReversibleRepresentationRoleBridge"],"actualFreshContextualRoleBindingDigest":r["actualCurrentContextualRoleBindingDigest"],"actualFreshFieldRoleBindingDigest":r["actualCurrentFieldRoleBindingDigest"],"actualIndependentOutcomeComparisons":comparisons,"allIndependentObservedOutcomesMatched":yes>0&&no==0,"actualSupportedConditionalConsequenceCount":yes,"actualExplicitCounterexampleCount":no,"unfiredImplicationNotNegativeOutcome":attributed})
}
fn remaining_memory(state:&Value,memory:u64)->Result<u64,u64>{
 let resident=(state.to_string().len() as u64).saturating_mul(4);
 memory.checked_sub(resident).filter(|n|*n>0).ok_or(resident.saturating_add(1))
}
pub(super) fn study(w:&Value,rule:&Rule,current:&[(&Value,String,Value)],prior:&[Value],mapping_roots:Option<&BTreeSet<String>>,attributed:bool,grant:u64,memory:u64,c:&AtomicBool)->R<Value>{
 let mut reports=vec![];let mut eligible=0usize;let mut work=grant;let mut blocker=Value::Null;let template=portable_rule_template(rule);
 for(target,records)in collect_represented(w,current)?{
  let Some((fit,held))=partition(&records,mapping_roots,attributed)else{continue;};
  if !fit.iter().any(|r|representation::relevant(rule,&r.facts,&r.target)){continue;}
  eligible+=1;let pin=revision(w,rule,&target,&fit,&held,attributed);
  let saved=prior.iter().find(|r|r["actualReversibleRepresentationRoleStudy"]==true&&r["actualTransferEvidenceRevision"]==pin&&r["actualRetainedExperienceWitnessDigest"]==w["witnessDigest"]);
  if let Some(done)=saved.filter(|r|r["actualSearchFrontierTerminal"]==true){reports.push(done.clone());continue;}
  let mut state=if let Some(row)=saved{let cp=&row["pendingSearch"];if cp["digest"]!=hash(&cp["body"])||cp["body"]["schema"]!=SCHEMA||cp["body"]["revision"]!=pin{return Err("E_INTEGRITY: exact original reversible relation study cursor changed".into());}cp["body"].clone()}else{json!({"schema":SCHEMA,"revision":pin,"fitAt":0,"fitCursor":null,"candidates":{},"fitFrozen":false,"manifest":null,"assessAt":0,"comparisons":[],"assessments":[]})};
  loop{
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: native reversible representation study".into());}
   if work==0{break;}let mem=match remaining_memory(&state,memory){Ok(n)=>n,Err(min)=>{blocker=json!({"kind":"memory","minimumMemoryBytes":min});break;}};
   if state["fitFrozen"]!=true{
    let at=state["fitAt"].as_u64().unwrap_or(u64::MAX)as usize;if at>fit.len(){return Err("E_INTEGRITY: source representation fit cursor position".into());}
    if at==fit.len(){let candidates=state["candidates"].as_object().ok_or("E_INTEGRITY: exact current relation hypotheses")?;let manifest=hash(&json!(candidates.keys().collect::<Vec<_>>()));state["manifest"]=json!(manifest);state["fitFrozen"]=json!(true);work-=1;continue;}
    work-=1;let r=fit[at];let Some(bridge)=representation::prepare(&template,&r.facts,&query(rule,r))?else{state["fitAt"]=json!(at+1);state["fitCursor"]=Value::Null;continue;};
    let resident=bridge.resident_bytes()?;if resident>=mem{blocker=json!({"kind":"memory","minimumMemoryBytes":memory.saturating_sub(mem).saturating_add(resident).saturating_add(1)});break;}
    if work==0{break;}
    let result=propose_fixed_step(&bridge.rule,&bridge.facts,&bridge.target,work,mem-resident,c,(!state["fitCursor"].is_null()).then_some(&state["fitCursor"]))?;
    let used=result["used"].as_u64().unwrap_or(0);if used>work{return Err("E_RESOURCE: reversible original relation fit exceeded grant".into());}work-=used;
    let flat=result["candidateRules"].as_array().map(Vec::as_slice).unwrap_or(&[]);let restored=bridge.restore_candidates(flat)?;
    if flat.len()!=restored.len(){return Err("E_INTEGRITY: reversible current candidate representation count changed".into());}
    let candidates=state["candidates"].as_object_mut().ok_or("E_INTEGRITY: current structural candidate inventory")?;
    for (f,r2) in flat.iter().zip(restored){let id=semantic_candidate_id(&r2);candidates.entry(id).or_insert_with(||json!({"fitRecord":identity(r),"flat":f,"restored":r2}));}
    if result["complete"]==true{state["fitAt"]=json!(at+1);state["fitCursor"]=Value::Null;}
    else{state["fitCursor"]=result["checkpoint"].clone();if !result["blocker"].is_null(){blocker=result["blocker"].clone();}break;}
   }else{
    // Outcome labels have not participated in any search or candidate
    // ordering. Assess the frozen exact current executable hypothesis only.
    if !attributed&&!(held.iter().any(|r|r.expected)&&held.iter().any(|r|!r.expected)){break;}
    let at=state["assessAt"].as_u64().unwrap_or(u64::MAX)as usize;let pool=state["candidates"].as_object().ok_or("E_INTEGRITY: frozen original relation candidate inventory")?;
    if state["manifest"]!=hash(&json!(pool.keys().collect::<Vec<_>>()))||at>pool.len(){return Err("E_INTEGRITY: frozen representation candidate set changed".into());}
    if at==pool.len(){break;}
    let(id,candidate)=pool.iter().nth(at).unwrap();let id=id.clone();let candidate=candidate.clone();
    let mut executable:Rule=serde_json::from_value(candidate["restored"]["actualCurrentExecutableCandidateRule"].clone()).map_err(|e|e.to_string())?;
    let negative=executable.conclusion.negative;executable.conclusion.negative=false;
    let comparisons=state["comparisons"].as_array().ok_or("E_INTEGRITY: held original relation result cursor")?;
    if comparisons.len()>held.len(){return Err("E_INTEGRITY: held original relation assessment position changed".into());}
    if comparisons.len()==held.len(){let report=assessment(&id,&candidate,comparisons,attributed);state["assessments"].as_array_mut().ok_or("E_INTEGRITY: frozen candidate assessment inventory")?.push(report);state["assessAt"]=json!(at+1);state["comparisons"]=json!([]);work-=1;continue;}
    let observed=held[comparisons.len()];work-=1;if work==0{break;}
    let(result,used)=predict_conditional_relational_hypothesis_measured(&executable,&observed.facts,&observed.target,work,c)?;if used>work{return Err("E_RESOURCE: independent native structural assessment exceeded grant".into());}work-=used;
    let Some(fire)=result else{break;};state["comparisons"].as_array_mut().unwrap().push(compare_row(observed,fire,negative,attributed));
   }
  }
  let candidates=state["candidates"].as_object().ok_or("E_INTEGRITY: current representation study candidates")?;let assessments=state["assessments"].as_array().ok_or("E_INTEGRITY: current representation study assessments")?;
  let frozen=state["fitFrozen"]==true;let contrasting=frozen&&held.iter().any(|r|r.expected)&&held.iter().any(|r|!r.expected);let terminal=frozen&&(state["assessAt"].as_u64()==Some(candidates.len()as u64)||!attributed&&!contrasting);
  let yes=assessments.iter().filter(|r|r["allIndependentObservedOutcomesMatched"]==true).count();let no=assessments.iter().filter(|r|r["actualExplicitCounterexampleCount"].as_u64().unwrap_or(0)>0).count();let unknown=assessments.len().saturating_sub(yes+no);let alternatives=if frozen{candidates.iter().map(|(id,r)|compact_alternative(id,r)).collect::<R<Vec<_>>>()?}else{vec![]};
  reports.push(json!({"actualReversibleRepresentationRoleStudy":true,"actualRetainedExperienceWitnessDigest":w["witnessDigest"],"actualRetainedExperienceId":w["experienceId"],"priorSourceDependencies":w["sourceDependencies"],"actualHistoricalSourceCompetition":w["actualScopedCompetenceCompetition"],"actualSupportingAndCounterexampleWitnessDigests":w["actualSupportingAndCounterexampleWitnessDigests"],
   "logicalRole":target.0,"actualTargetArity":target.1,"actualInputOnlyRoleCorrespondenceSourceRecords":fit.iter().map(|r|identity(r)).collect::<Vec<_>>(),"actualIndependentDestinationAssessmentSourceRecords":held.iter().map(|r|identity(r)).collect::<Vec<_>>(),
   "actualTransferEvidenceRevision":pin,"pendingSearch":{"digest":hash(&state),"body":state},"pendingAssessment":null,"pendingCursorContainsCurrentSourceBindings":true,"pendingCursorReusableOnlyWithExactCurrentSourceRevision":true,
   "actualFrozenCandidateMappingManifest":state["manifest"],"actualCandidateMapCount":candidates.len(),"actualFrozenStructuralRoleAlternatives":alternatives,"actualIndependentMappingAssessments":assessments,
   "actualSupportedConditionalMappingCount":yes,"actualRejectedConditionalMappingCount":no,"actualUnresolvedConditionalMappingCount":unknown,"actualSearchAndAssessmentComplete":terminal&&(attributed||contrasting),"actualSearchFrontierTerminal":terminal,
   "sourceAttributedConditionalOnly":attributed,"actualContrastingIndependentOriginalOutcomesAvailable":contrasting,"sourceAndInputDisjointFromPriorAndDestinationConstruction":true,"outcomeUsedToConstructRoleMapping":false,"actualCurrentWorldTruthEstablished":false,"automaticRetentionAuthorized":false,"externalEffectsAuthorized":false}));
 }
 let complete=reports.len()==eligible&&reports.iter().all(|r|r["actualSearchFrontierTerminal"]==true);
 Ok(json!({"reports":reports,"actualEligibleTargetCount":eligible,"complete":complete,"used":grant.saturating_sub(work),"blocker":blocker,"externalEffectsAuthorized":false}))
}

/// Recover exactly the fresh contextual parameters from a candidate's
/// executable instantiation; all other symbolic terms must stay unchanged.
fn contextual_values(pattern:&Value,actual:&Value,allowed:&BTreeMap<String,String>,params:&mut Bindings)->R<()>{
 if variable_term(pattern){let name=pattern["var"].as_str().unwrap();if allowed.contains_key(name){if params.get(name).is_some_and(|old|old!=actual){return Err("E_INTEGRITY: original contextual role identity changed".into());}params.insert(name.to_owned(),actual.clone());return Ok(());}}
 match(pattern,actual){
  (Value::Array(a),Value::Array(b))if a.len()==b.len()=>{for(x,y)in a.iter().zip(b){contextual_values(x,y,allowed,params)?;}Ok(())},
  (Value::Object(a),Value::Object(b))if a.len()==b.len()=>{for(k,x)in a{contextual_values(x,b.get(k).ok_or("E_INTEGRITY: exact original relation term field changed")?,allowed,params)?;}Ok(())},
  (a,b)if a==b=>Ok(()),_=>Err("E_INTEGRITY: non-contextual original relation term changed".into())
 }
}
fn context_parameters(abstract_rule:&Rule,executable:&Rule)->R<Bindings>{
 let allowed=constant_roles(abstract_rule);let mut params=Bindings::new();
 if executable.premises.len()!=abstract_rule.premises.len(){return Err("E_INTEGRITY: current executable original premise count changed".into());}
 for(a,b)in std::iter::once(&abstract_rule.conclusion).chain(abstract_rule.premises.iter()).zip(std::iter::once(&executable.conclusion).chain(executable.premises.iter())){
  if a.predicate!=b.predicate||a.negative!=b.negative||a.arguments.len()!=b.arguments.len(){return Err("E_INTEGRITY: original contextual relation shape changed".into());}
  for(x,y)in a.arguments.iter().zip(&b.arguments){contextual_values(x,y,&allowed,&mut params)?;}
 }
 Ok(params)
}
fn parse_flat_roles(raw:&Value)->R<Map>{
 let raw=raw.as_array().ok_or("E_INTEGRITY: exact reversible relation role mapping")?;let mut map=Map::new();let mut destinations=BTreeSet::new();
 for row in raw{
  let from=row["priorPredicate"].as_str().ok_or("E_INTEGRITY: original flattened predicate role")?.to_owned();let to=row["currentPredicate"].as_str().ok_or("E_INTEGRITY: current flattened predicate role")?.to_owned();
  let n=row["arity"].as_u64().ok_or("E_INTEGRITY: flattened relation role arity")? as usize;let permutation=serde_json::from_value::<Vec<usize>>(row["priorArgumentAtCurrentPosition"].clone()).map_err(|e|e.to_string())?;
  if !destinations.insert((to.clone(),n))||map.insert((from,n),(to,permutation)).is_some(){return Err("E_INTEGRITY: duplicate reversible relation predicate role".into());}
 }
 Ok(map)
}
fn validate_flat(bridge:&representation::Bridge,flat:&Value)->R<()>{
 let map=parse_flat_roles(&flat["actualMappedRoles"])?;
 let prior_roles=std::iter::once(&bridge.rule.conclusion).chain(bridge.rule.premises.iter()).map(sig).collect::<BTreeSet<_>>();
 if map.keys().cloned().collect::<BTreeSet<_>>()!=prior_roles||!valid_map(&map_rows(&map)){return Err("E_INTEGRITY: reversible original predicate role correspondence changed".into());}
 let id=flat["mappingDigest"].as_str().ok_or("E_INTEGRITY: original flat candidate identity")?;
 let current_input=original_relational_input_pin(&bridge.facts)?;
 let mut expected=bridge.rule.clone();expected.id=format!("current-abstract-role-hypothesis:{}",hash(&json!([bridge.rule.id,id,current_input,bridge.target])));
 expected.conclusion=mapped(&bridge.rule.conclusion,&map).ok_or("E_INTEGRITY: original mapped conclusion unavailable")?;expected.premises=bridge.rule.premises.iter().map(|a|mapped(a,&map).ok_or_else(||"E_INTEGRITY: original mapped premise unavailable".to_owned())).collect::<R<Vec<_>>>()?;
 if flat["candidateRule"]!=json!(expected)||flat["actualOriginalInputRelationDigest"]!=current_input||flat["noCurrentOutcomeLabelUsed"]!=true||flat["actualIndependentCurrentOutcomeStillRequired"]!=true{return Err("E_INTEGRITY: exact frozen flat source rule changed".into());}
 let executable:Rule=serde_json::from_value(flat["actualCurrentExecutableCandidateRule"].clone()).map_err(|e|e.to_string())?;let params=context_parameters(&expected,&executable)?;
 let fields=FieldMap::new();
 if !required_fields(&bridge.rule).is_empty()||fresh_parameters(&bridge.rule,&params)?.as_ref()!=Some(&params)||mapping_id(&map,&params,&fields)!=id||flat["actualCurrentContextualRoleBindingDigest"]!=hash(&json!(params))||flat["actualCurrentFieldRoleBindingDigest"]!=hash(&json!(fields))||instantiate_parameters(&expected,&params,&fields)?!=executable{return Err("E_INTEGRITY: exact fresh contextual reversible relation instantiation changed".into());}
 Ok(())
}
fn reconstruct_flat(bridge:&representation::Bridge,alternative:&Value)->R<Value>{
 let map=parse_flat_roles(&alternative["roles"])?;let id=alternative["actualFlatMappingDigest"].as_str().ok_or("E_INTEGRITY: frozen flat relation candidate identity")?;
 let input=original_relational_input_pin(&bridge.facts)?;
 let mut rule=bridge.rule.clone();rule.id=format!("current-abstract-role-hypothesis:{}",hash(&json!([bridge.rule.id,id,input,bridge.target])));
 rule.conclusion=mapped(&bridge.rule.conclusion,&map).ok_or("E_INTEGRITY: frozen flat conclusion role")?;rule.premises=bridge.rule.premises.iter().map(|a|mapped(a,&map).ok_or_else(||"E_INTEGRITY: frozen flat premise role".to_owned())).collect::<R<Vec<_>>>()?;
 let params:Bindings=serde_json::from_value(alternative["actualFreshContextualRoleBindings"].clone()).map_err(|e|e.to_string())?;let fields=FieldMap::new();
 let executable=instantiate_parameters(&rule,&params,&fields)?;
 let flat=json!({"mappingDigest":id,"actualMappedRoles":alternative["roles"],"candidateRule":rule,"actualCurrentExecutableCandidateRule":executable,"actualCurrentContextualRoleBindingDigest":hash(&json!(params)),"actualCurrentFieldRoleBindingDigest":hash(&json!(fields)),"actualOriginalInputRelationDigest":input,"actualCurrentInputPremiseGraphMatched":true,"actualIndependentCurrentOutcomeStillRequired":true,"noCurrentOutcomeLabelUsed":true,"externalEffectsAuthorized":false});
 if alternative["actualFlatRuleDigest"]!=hash(&flat["candidateRule"])||alternative["actualFlatExecutableDigest"]!=hash(&flat["actualCurrentExecutableCandidateRule"]){return Err("E_INTEGRITY: original public flat source rule proof changed".into());}validate_flat(bridge,&flat)?;Ok(flat)
}
/// Source replay validation for attributed document studies. Reconstruct the
/// original independent partitions, exact reversible mapping and its fresh
/// context, then re-execute each actual current original held implication.
/// No alternative can be chosen from this evidence replay.
pub(super) fn validate_attributed(w:&Value,rule:&Rule,current:&[(&Value,String,Value)],mapping_roots:&BTreeSet<String>,report:&Value,grant:u64,c:&AtomicBool)->R<()>{
 if report["actualReversibleRepresentationRoleStudy"]!=true||report["sourceAttributedConditionalOnly"]!=true||report["outcomeUsedToConstructRoleMapping"]!=false||report["actualSearchFrontierTerminal"]!=true||report["actualSearchAndAssessmentComplete"]!=true||report["actualCurrentWorldTruthEstablished"]!=false||report["externalEffectsAuthorized"]!=false||report["sourceAndInputDisjointFromPriorAndDestinationConstruction"]!=true{return Err("E_INTEGRITY: exact independently attributed reversible relation study required".into());}
 let target=(report["logicalRole"].as_str().ok_or("E_INTEGRITY: current representation target role")?.to_owned(),report["actualTargetArity"].as_u64().ok_or("E_INTEGRITY: current representation target arity")? as usize);
 let mut groups=collect_represented(w,current)?;let records=groups.remove(&target).ok_or("E_INTEGRITY: original reversible target source contexts unavailable")?;
 let(fit,held)=partition(&records,Some(mapping_roots),true).ok_or("E_INTEGRITY: source-disjoint reversible original relation contexts unavailable")?;
 if report["actualInputOnlyRoleCorrespondenceSourceRecords"]!=json!(fit.iter().map(|r|identity(r)).collect::<Vec<_>>())||report["actualIndependentDestinationAssessmentSourceRecords"]!=json!(held.iter().map(|r|identity(r)).collect::<Vec<_>>()){return Err("E_INTEGRITY: exact reversible relation source partitions changed".into());}
 let pin=revision(w,rule,&target,&fit,&held,true);
 if report["actualTransferEvidenceRevision"]!=pin{return Err("E_INTEGRITY: frozen original reversible relation context changed".into());}
 let alternatives=report["actualFrozenStructuralRoleAlternatives"].as_array().ok_or("E_INTEGRITY: frozen public reversible relation candidate inventory")?;
 let ids=alternatives.iter().map(|r|r["mappingDigest"].as_str().ok_or("E_INTEGRITY: reversible candidate mapping identity")).collect::<Result<Vec<_>,_>>()?;
 let unique=ids.iter().copied().collect::<BTreeSet<_>>();let manifest=hash(&json!(ids));
 if unique.len()!=ids.len()||report["actualFrozenCandidateMappingManifest"]!=manifest||report["actualCandidateMapCount"].as_u64()!=Some(ids.len()as u64){return Err("E_INTEGRITY: frozen reversible relation candidate manifest changed".into());}
 let actual=report["actualIndependentMappingAssessments"].as_array().ok_or("E_INTEGRITY: independent reversible relation outcome assessments")?;
 if actual.len()!=alternatives.len(){return Err("E_INTEGRITY: independent reversible relation assessment coverage changed".into());}
 // The existing document Work certificate removes private pending state.
 // Public exact role/layout and fresh binding witnesses suffice to replay.
 let mut remaining=grant;let template=portable_rule_template(rule);let(mut yes,mut no,mut unknown)=(0usize,0usize,0usize);
 for ((id,alternative),observed_assessment) in ids.into_iter().zip(alternatives).zip(actual){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native reversible relation source replay".into());}
  let source=fit.iter().find(|r|identity(r)==alternative["actualFitCorrespondenceWitness"]).ok_or("E_INTEGRITY: exact original input-only correspondence witness missing")?;
  let bridge=representation::prepare(&template,&source.facts,&query(rule,source))?.ok_or("E_INTEGRITY: original reversible source relation layout changed")?;
  let flat=reconstruct_flat(&bridge,alternative)?;
  let restored=bridge.restore_candidates(&[flat.clone()])?.pop().ok_or("E_INTEGRITY: exact reversible current rule reconstruction unavailable")?;
  if semantic_candidate_id(&restored)!=id{return Err("E_INTEGRITY: reversible executable original role reconstruction changed".into());}
  let candidate=json!({"fitRecord":identity(source),"flat":flat,"restored":restored});if &compact_alternative(id,&candidate)?!=alternative{return Err("E_INTEGRITY: public reversible source role witness changed".into());}
  let mut executable:Rule=serde_json::from_value(candidate["restored"]["actualCurrentExecutableCandidateRule"].clone()).map_err(|e|e.to_string())?;
  let negative=executable.conclusion.negative;executable.conclusion.negative=false;
  let(fire,used)=predict_conditional_relational_hypothesis_measured(&executable,&source.facts,&source.target,remaining,c)?;remaining=remaining.saturating_sub(used);
  if fire!=Some(true){return Err("E_INTEGRITY: actual original input-only reversible role proof did not replay".into());}
  let mut comparisons=vec![];
  for r in &held{let(fire,used)=predict_conditional_relational_hypothesis_measured(&executable,&r.facts,&r.target,remaining,c)?;remaining=remaining.saturating_sub(used);let fire=fire.ok_or("E_RESOURCE: original independent reversible consequence replay incomplete")?;comparisons.push(compare_row(r,fire,negative,true));}
  let mut expected=assessment(id,&candidate,&comparisons,true);
  // Existing authenticated source studies predate the optional exact
  // cross-mechanism case identity. Reopen the original older receipt
  // without silently embellishing it with new qualification evidence.
  if let(Some(rebuilt),Some(original))=(expected["actualIndependentOutcomeComparisons"].as_array_mut(),observed_assessment["actualIndependentOutcomeComparisons"].as_array()){for(a,b)in rebuilt.iter_mut().zip(original){if b.get("actualExactIndependentRelationalCase").is_none(){if let Some(row)=a.as_object_mut(){row.remove("actualExactIndependentRelationalCase");}}}}
  if &expected!=observed_assessment{return Err("E_INTEGRITY: exact held reversible original source consequence changed".into());}
  if expected["actualExplicitCounterexampleCount"].as_u64().unwrap_or(0)>0{no+=1;}else if expected["allIndependentObservedOutcomesMatched"]==true{yes+=1;}else{unknown+=1;}
 }
 if report["actualSupportedConditionalMappingCount"]!=json!(yes)||report["actualRejectedConditionalMappingCount"]!=json!(no)||report["actualUnresolvedConditionalMappingCount"]!=json!(unknown){return Err("E_INTEGRITY: exact reversible independent source qualification counts changed".into());}
 Ok(())
}
