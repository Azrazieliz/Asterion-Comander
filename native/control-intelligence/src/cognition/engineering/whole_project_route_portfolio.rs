//! Keep the original software objective across alternative native source
//! construction mechanisms. A recognized specialist or a generated source
//! file is not proof of complete objective scope. Exact original clause
//! linkage and actual boundary source proposals guide selective continuation;
//! independent behavior evidence remains separate from source admission.
use super::*;

pub(super) fn reviewable(candidate:&Value)->bool{
 candidate["generatedFiles"].as_array().is_some_and(|r|!r.is_empty())||candidate["candidateSnapshot"]["files"].as_array().is_some_and(|r|!r.is_empty())||candidate["actualSourceTransaction"]["sourceEdits"].as_array().is_some_and(|r|!r.is_empty())||candidate["candidateSourceFiles"].as_array().is_some_and(|r|!r.is_empty())&&candidate["candidateSourceManifest"].is_object()||candidate["program"].is_object()&&candidate["portableNativeSystemSkill"].is_object()&&candidate["actualNativeComputationIndependentlyQualified"]==true&&candidate["actualNativeInterpretedIndependentBehaviorEstablished"]==true
}
fn positive_source_object(v:&Value)->bool{v["actualMechanism"].is_object()&&v["nativeStaticComponentEntry"].is_string()||v["actualOriginalOperationProgramDigest"].is_string()||v["actualNewNativeMechanism"].is_object()&&(v["actualOriginalRequirementId"].is_number()||v["originalRequirementIds"].is_array())||v["actualIndependentSourceOnlyOperationConstruction"].is_object()||v["actualOriginalExecutableRequirementContract"].is_object()&&v["program"].is_object()||v["actualOriginalSourceArchitectureMechanism"].is_string()&&v["actualIndependentlyDerivedOriginalArchitectureCandidate"].is_object()}
fn ignored(k:&str)->bool{let k=k.to_ascii_lowercase();k.contains("unresolved")||k.contains("contradict")||k.contains("missing")||k.contains("rejected")||k.contains("candidatehypothes")||k.contains("alternatives")||k.contains("assessment")||k.contains("counterevidence")||k=="originalrequirementintelligencegraph"||k=="originalobligationcontract"}
fn span(v:&Value,objective:&str)->Option<(usize,usize)>{let a=usize::try_from(v[0].as_u64()?).ok()?;let z=usize::try_from(v[1].as_u64()?).ok()?;(a<z&&objective.get(a..z).is_some()).then_some((a,z))}
fn linked(v:&Value,objective:&str,ids:&mut BTreeSet<u64>,spans:&mut BTreeSet<(usize,usize)>){
 if v["op"].is_string(){return;}
 if positive_source_object(v){for key in ["sourceRequirement","actualOriginalRequirementId"]{if let Some(id)=v[key].as_u64(){ids.insert(id);}}for key in ["originalRequirementIds"]{for id in v[key].as_array().into_iter().flatten().filter_map(Value::as_u64){ids.insert(id);}}
  for key in ["actualOriginalOperationSourceSpan","actualOriginalSourceSpan","originalGraphSubobjectiveSpan","actualOriginalUnchangedComputationClauseSpan"]{if let Some(s)=span(&v[key],objective){if v["actualOriginalOperationSource"].as_str().is_none_or(|t|t==&objective[s.0..s.1]){spans.insert(s);}}}
 }
 // An actual source-only contract project explicitly binds its original
 // computation clause even when the candidate has separate host surfaces.
 if v["program"].is_object()&&v["actualOriginalExecutableRequirementContract"].is_object(){if let Some(s)=span(&v["actualOriginalUnchangedComputationClauseSpan"],objective){spans.insert(s);}}
 match v{Value::Object(o)=>for(k,val)in o{if !ignored(k)&&!matches!(k.as_str(),"program"|"generatedFiles"|"candidateSnapshot"|"candidateSourceFiles"|"source"|"sourceBytes"){linked(val,objective,ids,spans);}},Value::Array(a)=>for val in a{linked(val,objective,ids,spans)},_=>{}}
}
/// Recover original source scopes from the actual relational compiler
/// derivations, which carry exact clause spans and executable expressions
/// rather than a generic requirement-graph identifier. This is source
/// construction scope only; no generated candidate qualifies itself.
fn exact_relational_source_scopes(candidate:&Value,objective:&str,spans:&mut BTreeSet<(usize,usize)>){
 if candidate["schema"]!="asterion.control.original-invented-typed-project/1"||candidate["originalObjective"]!=objective||candidate["publicationAuthorized"]!=false||candidate["productionActivationAuthorized"]!=false{return;}
 let construction=&candidate["actualOriginalRelationalConstruction"];
 if construction["schema"]!="asterion.control.source-bound-stratified-relational-program/1"||construction["actualOriginalDerivedRuleStrata"]!=true||!candidate["program"].is_object()||candidate["program"]!=construction["program"]{return;}
 let Some(files)=candidate["generatedFiles"].as_array().filter(|v|!v.is_empty())else{return;};
 let mut names=BTreeSet::new();if !files.iter().all(|f|f["path"].as_str().is_some_and(|p|!p.is_empty()&&names.insert(p))&&f["source"].as_str().is_some_and(|t|f["sha256"]==asterion_store::persistence::hash(t.as_bytes()))){return;}
 let output=&construction["actualSourceOutputProjection"]["fields"];
 let relations=&construction["actualOriginalTypedRuleSemantics"]["relations"];
 for row in candidate["actualOriginalSourceRuleDerivations"].as_array().into_iter().flatten(){
  let computed=&row["actualNativeComputedExpression"];
  let exact_output=computed.is_object()&&output.as_object().is_some_and(|v|v.values().any(|expr|expr==computed));
  let exact_relation=row["actualOriginalOutputRelation"].as_str().is_some_and(|r|relations[r].is_object()&&relations[r]["input"]==false)&&row["actualPredicateGrounding"]["actualOriginalBooleanExpressionDag"].as_array().is_some_and(|r|!r.is_empty());
  if !exact_output&&!exact_relation{continue;}
  let source_span=if exact_output{&row["actualOriginalClauseSpan"]}else{&row["actualSourceClauseSpan"]};
  let source_text=if exact_output{&row["actualOriginalClause"]}else{&row["actualSourceClause"]};
  let Some((a,z))=span(source_span,objective)else{continue;};
  if source_text.as_str().is_some_and(|t|t.trim()==objective[a..z].trim()){spans.insert((a,z));}
 }
}
pub(super) fn scope(candidate:&Value,requirements:&Value,objective:&str)->Value{
 let rows=requirements["body"]["originalRequirementNodes"].as_array();let mut ids=BTreeSet::new();let mut spans=BTreeSet::new();if reviewable(candidate){linked(candidate,objective,&mut ids,&mut spans);exact_relational_source_scopes(candidate,objective,&mut spans);}
 let nodes=rows.into_iter().flatten().collect::<Vec<_>>();let mut covered=vec![];let mut pending=vec![];
 for req in &nodes{let Some(id)=req["sourceClauseId"].as_u64()else{continue;};let predicate=span(&req["predicateSpan"],objective);let explicit=ids.contains(&id)||predicate.is_some_and(|(a,z)|spans.iter().any(|(l,r)|*l<=a&&z<=*r));
  // Preserve the established simple-objective source workflow: a sole
  // positive clause can be the exact source candidate's whole objective.
  // This is only proposal scope, not understanding or acceptance.
  let sole=nodes.len()==1&&candidate["originalObjective"]==objective&&reviewable(candidate)&&req["negativeDirectiveSignal"]!=true;
  if (explicit||sole)&&req["negativeDirectiveSignal"]!=true{covered.push(json!({"actualOriginalRequirement":id,"actualExactSourceMechanismScope":explicit,"actualSoleOriginalObjectiveScope":sole,"actualIndependentOriginalMeaningEstablished":false}));}
  else{pending.push(json!({"actualOriginalRequirement":id,"exactOriginalPredicate":req["originalPredicate"],"actualOriginalPredicateSpan":req["predicateSpan"],"actualOriginalArguments":req["exactOriginalArguments"],"actualNegativeDirectiveRetained":req["negativeDirectiveSignal"]}));}}
 let unresolved=candidate["unresolvedOriginalRequirements"].as_array().is_some_and(|r|!r.is_empty())||candidate["actualOriginalUnresolvedRequirementsPreserved"].as_array().is_some_and(|r|!r.is_empty())||candidate["actualRemainingOriginalUnreviewedObligations"].as_array().is_some_and(|r|!r.is_empty());
 json!({"actualOriginalSourceProposalReviewable":reviewable(candidate),"actualOriginalScopedMechanismRequirements":covered,"actualRemainingOriginalRequirementScope":pending,"actualCandidateUnresolvedOriginalRequirementsRetained":unresolved,"actualEveryOriginalRequirementHasScopedSourceProposal":rows.is_some()&&!nodes.is_empty()&&pending.is_empty()&&!unresolved,"actualOriginalWholeObjectiveFulfillmentEstablished":false})
}
pub(super) fn scope_closed(candidate:&Value,requirements:&Value,objective:&str)->bool{scope(candidate,requirements,objective)["actualEveryOriginalRequirementHasScopedSourceProposal"]==true}
pub(super) fn sufficient_specialist(routes:&[Value])->bool{complete(routes)||routes.iter().any(|r|r["sourceCoverage"]["actualAllRequiredBoundarySourceProposalsPresent"]==true&&r["result"]["generatedFiles"].as_array().is_some_and(|f|!f.is_empty()))}
pub(super) fn complete(routes:&[Value])->bool{routes.iter().any(|r|r["sourceCoverage"]["actualAllRequiredBoundarySourceProposalsPresent"]==true&&r["actualOriginalRequirementSourceScope"]["actualEveryOriginalRequirementHasScopedSourceProposal"]==true&&r.get("result").is_some())}
pub(super) fn failure(candidate:&Value)->bool{candidate["state"].as_str().is_some_and(|s|s.starts_with("native-frozen-")&&(s.contains("failed-independent-assessment")||s.contains("failed-original-independent-assessment")||s.contains("contradicted")))}
/// Once a specialist opens a failing held assessment, no later source
/// constructor may use its labels as development answers or claim a fresh
/// independent qualification from the same material. Retain the actual
/// contradiction in the portfolio and require a distinct later assessment.
fn opened_held(candidate:&Value)->bool{
 ["actualIndependentAuthoredWholeComponentSystemAssessment","actualIndependentFrozenControlAssessment","actualIndependentFrozenSourceAssessment","actualIndependentOriginalAuthoredFeatureAssessment","actualIndependentOriginalFrozenWorkflowAssessment","actualIndependentOriginalLifecycleHistoryAssessment","actualIndependentFrozenRequirementGraphAssessment","actualIndependentAuthoredWholeAsyncAssessment","actualIndependentAuthoredObservations","actualIndependentObservations"].iter().any(|key|candidate.get(*key).is_some_and(|v|v.as_object().is_some_and(|o|!o.is_empty())||v.as_array().is_some_and(|a|!a.is_empty())))
}
fn reserve_fresh(q:&mut Value,result:&mut Value,route:&str,candidate:&Value){let failed=failure(candidate);if !failed&&!opened_held(candidate){return;}let mut roots=vec![];for key in ["independentEvaluationDocument","independentStateWorkflowDocument"]{if let Some(value)=q.as_object_mut().and_then(|row|row.remove(key)).filter(|v|!v.is_null()){roots.push(json!({"originalAssessmentField":key,"sourceRoot":value["sourceRoot"],"sourceSha256":value["sha256"]}));}}
 if roots.is_empty()&&!failed{return;}let key=if failed{"actualRetainedPriorSourceAssessmentCounterevidence"}else{"actualPriorHeldSourceAssessmentUse"};let mut rows=result[key].as_array().cloned().unwrap_or_default();rows.push(json!({"route":route,"actualOriginalAssessmentDocumentsRemovedFromLaterConstruction":roots,"actualOriginalFailedIndependentAssessmentRetainedInRoute":failed,"actualLaterCandidateRequiresFreshIndependentAssessment":true}));result[key]=json!(rows);result["actualFreshIndependentOriginalAssessmentRequiredAfterCompetingConstruction"]=json!(true);
}
pub(super) fn hold_counterevidence(q:&mut Value,result:&mut Value,route:&str,candidate:&Value){if failure(candidate){reserve_fresh(q,result,route,candidate);}}
pub(super) fn admit(routes:&mut Vec<Value>,q:&mut Value,result:&mut Value,route:&str,candidate:Value,application:&Value,requirements:&Value,objective:&str,b:&mut Budget,c:&AtomicBool)->Result<(),String>{
 if failure(&candidate){hold_counterevidence(q,result,route,&candidate);routes.push(json!({"route":route,"unresolved":candidate,"actualIndependentCounterevidencePreserved":true}));return Ok(());}
 reserve_fresh(q,result,route,&candidate);
 if !reviewable(&candidate){routes.push(json!({"route":route,"unresolved":candidate}));return Ok(());}
 let coverage=application_boundary_architecture::coverage(application,&candidate,q,b,c)?;let scope=scope(&candidate,requirements,objective);let deferred=candidate["actualIndependentEvaluationDeferred"]==true||candidate["actualNativeProgramInvokedDuringConstruction"]==false&&candidate["actualOriginalSourceContractSearchAlgorithmEmitted"]==true;
 routes.push(json!({"route":route,"result":candidate,"sourceCoverage":coverage,"actualOriginalRequirementSourceScope":scope,"actualIndependentEvaluationDeferred":deferred,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));Ok(())
}
/// Isolate a specialist's resource use so a failed or unsupported source
/// representation cannot erase earlier source work or prevent alternative
/// mechanisms from addressing the remaining original objective.
pub(super) fn attempt<F>(routes:&mut Vec<Value>,q:&mut Value,result:&mut Value,route:&str,application:&Value,requirements:&Value,objective:&str,b:&mut Budget,c:&AtomicBool,run:F)->Result<(),String>where F:FnOnce(&Value,&mut Budget)->Result<Option<Value>,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: original software route continuation".into());}
 let divisor=if route=="original-requirement-graph-mechanism-construction"{2}else{4};let mut child=match b.investigation_slice(divisor){Ok(child)=>child,Err(e)=>{routes.push(json!({"route":route,"unresolved":{"actualOriginalSourceRouteResourceRenewalRequired":e}}));return Ok(());}};
 let prior_grant=q["grant"].clone();for(key,limit)in [("steps",child.remaining_steps()),("primitiveWork",child.remaining_primitive()),("memoryBytes",child.memory_limit()),("executionSteps",child.remaining_steps()),("work",child.remaining_primitive())]{let value=q["grant"][key].as_u64().unwrap_or(limit).min(limit);q["grant"][key]=json!(value);}
 let actual=run(q,&mut child);q["grant"]=prior_grant;
 // Standalone native routes have their own bounded request meter. If they
 // did not consume the shared child directly, settle their exact reported
 // work when present instead of spending that same grant repeatedly.
 if child.receipt()["nativeSteps"]==0&&child.receipt()["nativePrimitiveWork"]==0{if let Ok(Some(value))=&actual{let steps=value["receipt"]["nativeSteps"].as_u64().unwrap_or(1);let primitive=value["receipt"]["nativePrimitiveWork"].as_u64().unwrap_or(1);child.spend(steps.min(child.remaining_steps()),primitive.min(child.remaining_primitive()))?;}else if child.remaining_steps()>0&&child.remaining_primitive()>0{child.spend(1,1)?;}}
 b.settle_investigation(&child)?;
 match actual{Ok(Some(candidate))=>admit(routes,q,result,route,candidate,application,requirements,objective,b,c),Ok(None)=>Ok(()),Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")||e.starts_with("E_REVISION")=>Err(e),Err(e)=>{routes.push(json!({"route":route,"unresolved":{"actualOriginalSourceRouteBlocker":e}}));Ok(())}}
}
/// Complementary source packages already share the exact public native
/// program, interface and source-unit graph. Reconcile only original clause
/// scope linked to those exact participating content digests; never copy a
/// separate route's behavioral score or claim semantic equivalence.
pub(super) fn complementary_scope(candidate:&Value,routes:&[Value],requirements:&Value,objective:&str)->Value{
 let mut result=scope(candidate,requirements,objective);let Some(pins)=candidate["actualOriginalCandidateSourceDigests"].as_array()else{return result;};let mut covered=BTreeMap::<u64,Value>::new();let mut participants=BTreeSet::new();for row in routes{let pin=&row["sourceCoverage"]["actualCandidateSourceContentDigest"];if pin.as_str().is_none()||!pins.contains(pin){continue;}participants.insert(pin.to_string());for proof in row["actualOriginalRequirementSourceScope"]["actualOriginalScopedMechanismRequirements"].as_array().into_iter().flatten(){if proof["actualExactSourceMechanismScope"]!=true{continue;}if let Some(id)=proof["actualOriginalRequirement"].as_u64(){covered.entry(id).or_insert_with(||json!({"actualOriginalRequirement":id,"actualExactSourceMechanismScope":true,"actualParticipatingOriginalSourceContentDigest":pin,"actualIndependentOriginalMeaningEstablished":false}));}}}
 if participants.len()!=pins.iter().map(Value::to_string).collect::<BTreeSet<_>>().len(){return result;}for proof in result["actualOriginalScopedMechanismRequirements"].as_array().into_iter().flatten(){if let Some(id)=proof["actualOriginalRequirement"].as_u64(){covered.entry(id).or_insert_with(||proof.clone());}}
 let mut pending=result["actualRemainingOriginalRequirementScope"].as_array().cloned().unwrap_or_default();pending.retain(|p|p["actualNegativeDirectiveRetained"]==true||p["actualOriginalRequirement"].as_u64().is_none_or(|i|!covered.contains_key(&i)));result["actualOriginalScopedMechanismRequirements"]=json!(covered.into_values().collect::<Vec<_>>());result["actualRemainingOriginalRequirementScope"]=json!(pending);result["actualExactComplementarySourceScopeReconciled"]=json!(true);result["actualEveryOriginalRequirementHasScopedSourceProposal"]=json!(requirements["body"]["originalRequirementNodes"].as_array().is_some_and(|r|!r.is_empty())&&pending.is_empty()&&result["actualCandidateUnresolvedOriginalRequirementsRetained"]!=true);result
}
/// Reopened exact artifacts keep their prior verification input history. A
/// later page producing the identical candidate must not duplicate it or
/// erase its earlier source-derived observations.
pub(super) fn deduplicate(routes:&mut Vec<Value>)->Result<(),String>{let mut identity=BTreeMap::<(String,String),usize>::new();let mut result=Vec::<Value>::new();for row in routes.drain(..){let Some(candidate)=row.get("result")else{result.push(row);continue;};let key=(row["route"].as_str().unwrap_or("").to_owned(),digest("control.original-engineering-candidate-review",candidate)?);if let Some(i)=identity.get(&key){let mut prior=result[*i]["actualPriorSourceVerificationInputs"].as_array().cloned().unwrap_or_default();let mut seen=prior.iter().map(Value::to_string).collect::<BTreeSet<_>>();for input in row["actualPriorSourceVerificationInputs"].as_array().into_iter().flatten(){if seen.insert(input.to_string()){prior.push(input.clone());}}if !prior.is_empty(){result[*i]["actualPriorSourceVerificationInputs"]=json!(prior);}continue;}identity.insert(key,result.len());result.push(row);}*routes=result;Ok(())}
