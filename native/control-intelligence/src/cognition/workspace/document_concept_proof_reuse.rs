//! Apply retained source-qualified explanation structures to the current
//! accepted native query and existing source rule/fact graph. The old graph
//! can identify a useful conditional proof route, never assert its outcome.
use super::super::*;
#[path="source_recurrent_proof_reuse.rs"] mod recurrent_proof;
#[path="source_native_procedure_selection.rs"] mod procedure_selection;
#[path="source_conditional_fact_projection.rs"] mod source_projection;
#[path="source_native_relational_program_reuse.rs"] mod native_relational_program;
#[path="source_formula_proof_reuse.rs"] mod formula_proof;
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn candidate_bindings(facts:&[&Fact],rule:&Rule,initial:&Bindings,work:&mut u64,c:&AtomicBool)->Result<Vec<Bindings>,String>{
 let mut agenda=vec![(0usize,initial.clone())];let mut candidates=BTreeMap::<String,(usize,Bindings)>::new();let mut best=0usize;
 while let Some((i,b))=agenda.pop(){if *work==0||c.load(Ordering::Acquire){break;}*work-=1;if i==rule.premises.len(){let mut score=0usize;for p in &rule.premises{let x=semantic::substitute_atom(p,&b)?;if x.validate(true).is_ok()&&facts.iter().any(|f|f.atom==x){score+=1;}}best=best.max(score);candidates.entry(hash(&json!(b))).or_insert((score,b));continue;}
 agenda.push((i+1,b.clone()));let p=&rule.premises[i];for f in facts{if *work==0{break;}*work-=1;if f.atom.predicate!=p.predicate||f.atom.negative!=p.negative||f.atom.arguments.len()!=p.arguments.len(){continue;}let mut fresh=b.clone();if semantic::unify_atom(p,&f.atom,&mut fresh)?{agenda.push((i+1,fresh));}}
 }
 let mut out=candidates.into_values().filter(|(score,_)|*score==best).map(|(_,b)|b).collect::<Vec<_>>();if out.is_empty(){out.push(initial.clone());}Ok(out)
}
fn is_candidate_outcome(query:&Atom,actual:&Atom)->bool{semantic::unify_atom(query,actual,&mut Bindings::new()).unwrap_or(false)||semantic::unify_atom(&query.opposite(),actual,&mut Bindings::new()).unwrap_or(false)}
fn independent_premise_inputs<'a>(facts:&[&'a Fact],query:&Atom,lineage:&BTreeMap<String,BTreeSet<String>>)->Vec<&'a Fact>{
 let outcome_roots=facts.iter().filter(|f|is_candidate_outcome(query,&f.atom)).flat_map(|f|f.sources.iter().cloned()).collect::<BTreeSet<_>>();let outcomes=outcome_roots.iter().filter_map(|r|lineage.get(r)).flatten().cloned().collect::<BTreeSet<_>>();
 facts.iter().copied().filter(|f|!is_candidate_outcome(query,&f.atom)&&!f.sources.iter().any(|r|outcome_roots.contains(r)||lineage.get(r).is_some_and(|pins|!pins.is_disjoint(&outcomes)))).collect()
}
fn execute_current_rule(rule:&Rule,query:&Atom,facts:&[&Fact],evidence:&Value,qualified:bool,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Value,String>{
 if !qualified||query.validate(true).is_err()||*work==0||memory==0{return Ok(Value::Null);}
 let Ok(program)=crate::cognition::semantic::rule_program::compile_rule(rule)else{return Ok(Value::Null);};let digest=asterion_store::operative::digest("control.inductive.relational.mechanism",&program).map_err(|e|e.to_string())?;
 let actual_facts=facts.iter().filter(|f|f.atom.validate(true).is_ok()).map(|f|f.atom.clone()).collect::<Vec<_>>();if actual_facts.is_empty(){return Ok(Value::Null);}let fact_snapshot=semantic::relational_context_identity::fact_snapshot_pin(&facts.iter().filter(|f|f.atom.validate(true).is_ok()).map(|f|(**f).clone()).collect::<Vec<_>>());
 let input=crate::cognition::semantic::rule_program::original_input(&actual_facts,query)?;let allowance=(*work/2).max(1);
 let Ok(result)=crate::cognition::continuation::run(&program,&input,&json!({"steps":allowance,"memoryBytes":memory}),c)else{return Ok(Value::Null);};let used=result["receipt"]["stepsThisGrant"].as_u64().unwrap_or(allowance);*work=work.saturating_sub(used);
 if result["state"]!="completed"||!result["result"].is_boolean(){return Ok(Value::Null);}
 Ok(json!({"actualReconstructedQualifiedOwnedProgramDigest":evidence["actualIndependentlyQualifiedOwnedProgramDigest"],"actualCurrentExecutableProgramDigest":digest,"actualCurrentProgramIsExactQualifiedIncumbent":evidence["actualIndependentlyQualifiedOwnedProgramDigest"]==digest,"actualCurrentGroundedInputDigest":hash(&input),"actualCurrentOriginalInputRelationDigest":semantic::original_relational_input_pin(&actual_facts)?,"actualCurrentConditionalPremisesSupported":result["result"],"actualOwnedNativeConditionalPrediction":result["result"],"actualCurrentInputFactTimeScopeDigest":fact_snapshot,"actualCurrentExecutionReceipt":result["receipt"],"absenceIsNotAnObservedNegative":true,"actualCurrentIndependentOutcomeStillRequired":true}))
}
/// Reconstruct all currently grounded conditional proof assignments using
/// one native owned query enumeration. Every returned binding is checked
/// against the exact original Rule and current accepted query; source proof
/// witnesses and independent outcome comparisons remain the caller's job.
fn enumerate_current_rule(rule:&Rule,query:&Atom,facts:&[&Fact],initial:&Bindings,evidence:&Value,qualified:bool,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Option<Vec<(Bindings,Value)>>,String>{
 if !qualified||query.validate(true).is_ok()||*work==0||memory==0{return Ok(None);}
 let Ok(program)=crate::cognition::semantic::rule_program::compile_query_proof_bindings(rule)else{return Ok(None);};
 let digest=asterion_store::operative::digest("control.inductive.relational.query-enumeration",&program).map_err(|e|e.to_string())?;
 let actual_facts=facts.iter().filter(|f|f.atom.validate(true).is_ok()).map(|f|f.atom.clone()).collect::<Vec<_>>();if actual_facts.is_empty(){return Ok(None);}let fact_snapshot=semantic::relational_context_identity::fact_snapshot_pin(&facts.iter().filter(|f|f.atom.validate(true).is_ok()).map(|f|(**f).clone()).collect::<Vec<_>>());
 let input=json!({"facts":actual_facts,"query":query});let allowance=(*work/2).max(1);
 let Ok(result)=crate::cognition::continuation::run(&program,&input,&json!({"steps":allowance,"memoryBytes":memory}),c)else{return Ok(None);};
 let used=result["receipt"]["stepsThisGrant"].as_u64().unwrap_or(allowance);*work=work.saturating_sub(used);
 if result["state"]!="completed"{return Ok(None);}let rows=result["result"].as_array().ok_or("E_INTEGRITY: native conditional proof enumeration must return actual proof rows")?;
 if rows.len()as u64>*work{return Ok(None);}
 let variables=std::iter::once(&rule.conclusion).chain(rule.premises.iter()).flat_map(|a|semantic::variables(&json!(a.arguments))).collect::<BTreeSet<_>>();
 let facts_pin=semantic::original_relational_input_pin(&actual_facts)?;let input_pin=hash(&input);let result_pin=hash(&result["result"]);let conclusion_count=rows.iter().map(|r|hash(&r["conclusion"])).collect::<BTreeSet<_>>().len();let mut accepted=vec![];
 for row in rows{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: current native query proof enumeration".into());}*work-=1;
  let conclusion:Atom=serde_json::from_value(row["conclusion"].clone()).map_err(|e|e.to_string())?;conclusion.validate(true)?;
  let raw:Bindings=serde_json::from_value(row["bindings"].clone()).map_err(|e|e.to_string())?;
  if raw.keys().cloned().collect::<BTreeSet<_>>()!=variables||raw.values().any(|value|!semantic::variables(value).is_empty()){return Err("E_INTEGRITY: native current query proof binding roles changed".into());}
  let mut bindings=initial.clone();for(name,value)in &raw{if !semantic::unify(&json!({"var":name}),value,&mut bindings)?{return Err("E_INTEGRITY: native query enumeration returned a contradictory original query binding".into());}}
  if semantic::substitute_atom(query,&bindings)?!=conclusion||semantic::substitute_atom(&rule.conclusion,&bindings)?!=conclusion{return Err("E_INTEGRITY: native query enumeration conclusion binding changed".into());}
  let receipt=json!({"actualReconstructedQualifiedOwnedProgramDigest":evidence["actualIndependentlyQualifiedOwnedProgramDigest"],"actualCurrentExecutableProgramDigest":digest,"actualCurrentProgramIsExactQualifiedIncumbent":false,
   "actualCurrentNativeQueryEnumerationProof":true,"actualCurrentOriginalQueryInputDigest":input_pin,"actualCurrentOriginalInputRelationDigest":facts_pin,"actualCurrentEnumerationResultsDigest":result_pin,"actualCurrentEnumerationDistinctConclusionCount":conclusion_count,"actualCurrentEnumerationProofRowCount":rows.len(),
   "actualCurrentGroundedConclusionWitnessDigest":hash(row),"actualCurrentConditionalPremisesSupported":true,"actualOwnedNativeConditionalPrediction":true,"actualCurrentInputFactTimeScopeDigest":fact_snapshot,"actualCurrentExecutionReceipt":result["receipt"],"absenceIsNotAnObservedNegative":true,"actualCurrentIndependentOutcomeStillRequired":true});
  accepted.push((bindings,receipt));
 }
 Ok(Some(accepted))
}
fn source_pins(roots:&BTreeSet<String>,live:&BTreeMap<String,BTreeSet<String>>)->Option<BTreeSet<String>>{let mut pins=BTreeSet::new();for root in roots{pins.extend(live.get(root)?.iter().cloned());}(!pins.is_empty()&&pins.iter().all(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit()))).then_some(pins)}
/// Independent current outcome comparison is deliberately identical for
/// one-step, composed and recurrent source hypotheses. Current premises
/// and current observed outcome must have disjoint actual source content.
fn current_independent_comparison(query:&Atom,proof:bool,native:&Value,windows:&[Interval],current_facts:&[&Fact],input_roots:&BTreeSet<String>,live_pins:&BTreeMap<String,BTreeSet<String>>,historical_content:&BTreeSet<String>,evidence:&Value,time:Option<i64>)->Value{
 let historical_inputs=strings(&evidence["originalFitInputRelationPins"]).union(&strings(&evidence["originalIndependentHeldInputRelationPins"])).cloned().collect::<BTreeSet<_>>();
 let Some(predicted)=native["actualOwnedNativeConditionalPrediction"].as_bool()else{return Value::Null;};
 if predicted&&!proof||query.validate(true).is_err()||historical_inputs.is_empty()||!native["actualCurrentOriginalInputRelationDigest"].as_str().is_some_and(|p|!historical_inputs.contains(p)){return Value::Null;}
 let Some(input_pins)=source_pins(input_roots,live_pins)else{return Value::Null;};
 let outcomes=current_facts.iter().filter(|f|f.atom==*query||f.atom==query.opposite()).filter_map(|f|{let roots=f.sources.iter().cloned().collect::<BTreeSet<_>>();let pins=source_pins(&roots,live_pins)?;if !roots.is_disjoint(input_roots)||!pins.is_disjoint(&input_pins)||!pins.is_disjoint(historical_content)||!input_pins.is_disjoint(historical_content)||predicted&&!windows.iter().any(|i|i.intersect(&f.valid).is_some()){return None;}Some((*f,roots,pins))}).collect::<Vec<_>>();
 let polarity=outcomes.iter().map(|(f,_,_)|f.atom==*query).collect::<BTreeSet<_>>();if polarity.len()!=1{return Value::Null;}
 let expected=*polarity.first().unwrap();let outcome_roots=outcomes.iter().flat_map(|(_,r,_)|r.iter().cloned()).collect::<BTreeSet<_>>();let outcome_pins=outcomes.iter().flat_map(|(_,_,p)|p.iter().cloned()).collect::<BTreeSet<_>>();
 let Some(snapshot)=native["actualCurrentInputFactTimeScopeDigest"].as_str().filter(|x|x.len()==64&&x.bytes().all(|b|b.is_ascii_hexdigit()))else{return Value::Null;};let input_snapshot=hash(&json!([snapshot,time]));let outcome_snapshot=hash(&json!([semantic::relational_context_identity::fact_snapshot_pin(&outcomes.iter().map(|(f,_,_)|(**f).clone()).collect::<Vec<_>>()),time]));
 let case=semantic::relational_context_identity::current_source_case(&input_pins,&outcome_pins,native["actualCurrentOriginalInputRelationDigest"].as_str().unwrap_or(""),&semantic::relational_context_identity::anonymous_query_pin(query),&input_snapshot,&outcome_snapshot,expected);
 json!({"actualExactIndependentRelationalCase":case,"actualFrozenCurrentProgramDigest":native["actualCurrentExecutableProgramDigest"],"actualExactCurrentOriginalInputRelationDigest":native["actualCurrentOriginalInputRelationDigest"],"actualCurrentInputSourceRoots":input_roots,"actualIndependentCurrentOutcomeSourceRoots":outcome_roots,"actualCurrentInputContentPins":input_pins,"actualCurrentIndependentOutcomeContentPins":outcome_pins,"actualIndependentOutcomeFactWitnessDigests":outcomes.iter().map(|(f,_,_)|hash(&json!([f.id,f.atom,f.sources,f.valid]))).collect::<Vec<_>>(),"actualFrozenCandidatePrediction":predicted,"actualObservedOutcomePolarity":expected,"actualPredictionMatched":predicted==expected,"actualNoProofIsNotNegativeWorldObservation":true,"actualIndependentSourceAndInputSeparation":true,"actualCurrentConditionalComparisonOnly":true,"actualWorldTruthEstablished":false})
}
/// Realize a whole multi-answer query only when one exact completed
/// current native enumeration accounts for every independently source-
/// supported conditional conclusion and no actual current contrary
/// comparison or other supported explanation adds an incompatible result.
/// This is complete within the admitted current facts, not world truth.
fn realize_enumerated_set(s:&mut Interaction,best:&Value,plans:&[Value],query_count:usize,work:u64,c:&AtomicBool)->Result<bool,String>{
 if query_count!=1||work==0{return Ok(false);}
 let native=&best["actualCurrentOwnedRelationalProofExecution"];if native["actualCurrentNativeQueryEnumerationProof"]!=true{return Ok(false);}
 let expected=native["actualCurrentEnumerationDistinctConclusionCount"].as_u64().unwrap_or(0)as usize;if expected<2||expected as u64>work{return Ok(false);}
 let original=&best["actualOriginalOwnerQueryPattern"];let program=&native["actualCurrentExecutableProgramDigest"];let input=&native["actualCurrentOriginalQueryInputDigest"];let result=&native["actualCurrentEnumerationResultsDigest"];
 if [program,input,result].iter().any(|v|v.as_str().is_none_or(|x|x.len()!=64||!x.bytes().all(|b|b.is_ascii_hexdigit()))){return Ok(false);}
 let mut all_supported=BTreeSet::new();let mut selected=BTreeMap::<String,Value>::new();
 for p in plans{
  if p["actualOriginalOwnerQueryPattern"]!=*original||p["actualCurrentConditionalPremiseProofEstablished"]!=true||p["actualPreviousCounterevidenceRequiresScopeReview"]==true||p["actualCurrentIndependentOutcomeComparison"]["actualPredictionMatched"]==false{continue;}
  let key=hash(&p["actualCurrentQuery"]);all_supported.insert(key.clone());let proof=&p["actualCurrentOwnedRelationalProofExecution"];
  if proof["actualCurrentNativeQueryEnumerationProof"]==true&&proof["actualCurrentExecutableProgramDigest"]==*program&&proof["actualCurrentOriginalQueryInputDigest"]==*input&&proof["actualCurrentEnumerationResultsDigest"]==*result&&proof["actualCurrentEnumerationDistinctConclusionCount"].as_u64()==Some(expected as u64){selected.entry(key).or_insert_with(||p["actualCurrentQuery"].clone());}
 }
 if selected.len()!=expected||selected.keys().cloned().collect::<BTreeSet<_>>()!=all_supported{return Ok(false);}
 for p in plans{if p["actualOriginalOwnerQueryPattern"]==*original&&p["actualCurrentIndependentOutcomeComparison"]["actualPredictionMatched"]==false&&selected.contains_key(&hash(&p["actualCurrentQuery"])){return Ok(false);}}
 let share=work/expected as u64;let mut answers=Vec::new();for atom in selected.values(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: realize current conditional conclusion set".into());}
  let Some(text)=dialogue::realize_document_conclusion(s,atom,&json!({"work":share,"steps":share,"memoryBytes":s.meaning_memory_grant/4}),c)?else{return Ok(false);};
  if text.trim().is_empty(){return Ok(false);}answers.push(text);
 }
 let text=answers.join("
• ");
 let message=match s.language.as_str(){
  "fr"=>format!("Selon la relation apprise et les prémisses actuelles :
• {text}
Ces conclusions sont des inférences conditionnelles."),
  "de"=>format!("Aus der erlernten Beziehung und den aktuellen Prämissen folgen bedingt:
• {text}
Das sind keine direkten Beobachtungen."),
  "ja"=>format!("学習した関係と現在の前提から条件付きで推論できる結果：
• {text}
直接観察された事実ではありません。"),
  _=>format!("The learned relation and the current source premises conditionally imply:
• {text}
These are inferred conclusions, not directly observed results.")
 };
 s.responses.push(json!({"text":message,"basis":"native-typed-next-inquiry","actualSourceDocumentConceptProofPlan":true,"actualConditionalConclusionSetRealized":true,"actualConditionalConclusionCount":expected,"actualCompleteWithinCurrentAdmittedNativeEnumeration":true,"actualCurrentWorldTruthEstablished":false,"actualCurrentEnumerationResultsDigest":result}));Ok(true)
}
/// A complete multi-clause conditional answer requires one unambiguous,
/// independently supported result for each original accepted query atom.
fn realize_complete_clauses(s:&mut Interaction,queries:&[Atom],plans:&[Value],work:u64,c:&AtomicBool)->Result<bool,String>{
 if queries.len()<2||work==0{return Ok(false);}let mut clauses=Vec::new();
 for q in queries{
  let original=json!(q);let eligible=plans.iter().filter(|p|p["actualOriginalOwnerQueryPattern"]==original&&p["actualCurrentConditionalPremiseProofEstablished"]==true&&p["actualPreviousCounterevidenceRequiresScopeReview"]==false&&p["actualCurrentIndependentOutcomeComparison"]["actualPredictionMatched"]!=false).collect::<Vec<_>>();
  let distinct=eligible.iter().map(|p|hash(&p["actualCurrentQuery"])).collect::<BTreeSet<_>>();if distinct.len()!=1{return Ok(false);}let Some(p)=eligible.first()else{return Ok(false);};if plans.iter().any(|x|x["actualOriginalOwnerQueryPattern"]==original&&x["actualCurrentQuery"]==p["actualCurrentQuery"]&&x["actualCurrentIndependentOutcomeComparison"]["actualPredictionMatched"]==false){return Ok(false);}
  let Some(text)=dialogue::realize_document_conclusion(s,&p["actualCurrentQuery"],&json!({"work":work/queries.len()as u64,"steps":work/queries.len()as u64,"memoryBytes":s.meaning_memory_grant/4}),c)?else{return Ok(false);};if text.trim().is_empty(){return Ok(false);}clauses.push(text);
 }
 let text=clauses.join("\n• ");let message=match s.language.as_str(){"fr"=>format!("Selon les relations apprises et les prémisses actuelles :\n• {text}\nCes conclusions restent conditionnelles."),"de"=>format!("Aus den erlernten Beziehungen und den aktuellen Prämissen folgt bedingt:\n• {text}"),"ja"=>format!("学習した関係と現在の前提から条件付きで推論できる結果：\n• {text}"),_=>format!("The learned relations and current source premises conditionally imply:\n• {text}\nThese are conditional conclusions, not direct observations.")};
 s.responses.push(json!({"text":message,"basis":"native-typed-next-inquiry","actualSourceDocumentConceptProofPlan":true,"actualOriginalAcceptedClauseCount":queries.len(),"actualAllOriginalClausesConditionallyCovered":true,"actualCurrentWorldTruthEstablished":false}));Ok(true)
}
pub(super) fn observe(s:&mut Interaction,memory:&Value,grant:u64,c:&AtomicBool)->Result<(),String>{
 if !matches!(s.meaning["act"].as_str(),Some("query"|"goal"))||grant==0||memory["digest"]!=hash(&memory["body"]){return Ok(());}
 let queries=s.meaning["atoms"].as_array().into_iter().flatten().filter_map(|v|serde_json::from_value::<Atom>(v.clone()).ok()).filter(|a|a.validate(false).is_ok()).collect::<Vec<_>>();if queries.is_empty(){return Ok(());}
 let mut counter=BTreeSet::<String>::new();let mut members=Vec::<Value>::new();let mut live=s.evidence.roots().map(str::to_owned).collect::<BTreeSet<_>>();
 let retained=memory["body"]["witnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let (ordinary,ordinary_original_pins)=super::ordinary_concept_experience::active_scope(s,retained);
 // The ordinary source facts and canonical source cohort have already
 // been reopened. This admits only their scoped proof route, not a
 // reviewed Work lease, a new world fact or a durable external authority.
 for w in retained.iter().filter(|w|w["kind"]==super::ordinary_concept_experience::KIND&&w["experienceId"].as_str().is_some_and(|id|ordinary.contains(id))){
  live.extend(strings(&w["sourceDependencies"]));
 }
 for w in memory["body"]["witnesses"].as_array().into_iter().flatten(){if !matches!(w["kind"].as_str(),Some("native-qualified-document-explanation"|"native-attributed-explanation-mechanism"|"native-inductive-rule-outcome"|"native-acquired-relational-concept-bridge"|"native-ordinary-source-conditional-concept"))||w["independentQualificationEstablished"]!=true||w["externalEffectsAuthorized"]!=false||w["historicalValuesRetained"]!=false{continue;}let mut body=w.clone();let Some(seal)=body.as_object_mut().and_then(|b|b.remove("witnessDigest"))else{continue;};if seal!=hash(&body)||w["kind"]==super::ordinary_concept_experience::KIND&&!w["experienceId"].as_str().is_some_and(|id|ordinary.contains(id)){continue;}let Some(id)=w["originalEvidenceReceipt"]["actualAbstractExplanationGraphIdentity"].as_str().or_else(||w["artifactIdentity"].as_str())else{continue;};if matches!(w["epistemicState"].as_str(),Some("source-conditional-explanation-counterexample"|"source-attributed-explanation-mechanism-counterexample"|"independently-observed-conditional-mechanism-counterexample"|"contradicted-on-current-observations"|"independently-observed-source-bound-dialogue-counterexample")){if strings(&w["sourceDependencies"]).iter().all(|r|!r.starts_with("reviewed-")||live.contains(r)){counter.insert(id.into());if let Some(program)=w["originalEvidenceReceipt"]["actualFreshCurrentProgramDigest"].as_str(){counter.insert(program.into());}}}else if strings(&w["sourceDependencies"]).iter().all(|r|live.contains(r))&&matches!(w["epistemicState"].as_str(),Some("independently-supported-document-explanation-structure"|"independently-supported-source-attributed-explanation-mechanism"|"independently-qualified-conditional-relation-mechanism"|"independently-supported-source-acquired-relational-concept"|"independently-observed-source-bound-dialogue-rule")){members.push(w.clone());}}
 let has_acquired_programs=memory["body"]["witnesses"].as_array().into_iter().flatten().any(|w|w["originalEvidenceReceipt"]["actualCompactIndependentExecutableCaseComparisons"].as_array().into_iter().flatten().any(|r|r["actualRelationalApplicationProfile"].is_object()));
 let native_reserve=if has_acquired_programs{grant/5}else{0};
 let realization_reserve=grant/8;let search_grant=grant.saturating_sub(realization_reserve).saturating_sub(native_reserve);let mut reserve=if members.len()>=2&&matches!(s.answers["status"].as_str(),Some("unknown"|"conditional"|"inconsistent")){search_grant/3}else{0};
 let mut work=search_grant.saturating_sub(reserve);let mut plans=Vec::<Value>::new();let mut recurrence_dispositions=Vec::<Value>::new();let mut seen=BTreeSet::new();let(observed,_)=s.evidence.goal_workflow_sources()?;let documents=s.evidence.explanatory_documents()?;
 let mut live_pins=ordinary_original_pins;for row in observed.as_array().into_iter().flatten().chain(documents.as_array().into_iter().flatten()){if let(Some(id),Some(pin))=(row["sourceId"].as_str(),row["sourceSha256"].as_str()){let set=live_pins.entry(id.to_owned()).or_default();set.insert(pin.to_owned());set.extend(strings(&row["originalIndependentWitnessSha256s"]));}}
 let mut projection_work=work/3;let before_projection=projection_work;let source_projection=source_projection::project(s,&mut projection_work,s.meaning_memory_grant/8,c)?;work=work.saturating_sub(before_projection.saturating_sub(projection_work));
 for(root,pins)in &source_projection.lineage{live_pins.entry(root.clone()).or_default().extend(pins.iter().cloned());}
 let mut facts=s.knowledge.bases.clone();facts.extend(source_projection.facts.iter().cloned());
 let mut live=live;live.extend(source_projection.lineage.keys().cloned());
 
 // Pending proof state is a current source-scoped continuation, not a
 // learned example. A revision, different accepted query, or revoked
 // original Work lease makes the previous cursor ineligible.
 let recurrence_context=hash(&json!([s.time,queries]));
 let live_content=live_pins.values().flatten().cloned().collect::<BTreeSet<_>>();let live_fact_pins=facts.iter().map(|f|(f.id.clone(),hash(&json!(f)))).collect::<BTreeMap<_,_>>();
 let prior_recurrence=s.discourse["sourceOrdinaryRecurrentProofContinuations"]["checkpoints"].as_array().into_iter().flatten().filter(|r|r["body"]["context"]==recurrence_context&&r["digest"]==hash(&r["body"])&&strings(&r["body"]["source_dependencies"]).iter().all(|p|!p.starts_with("reviewed-")||live.contains(p))&&strings(&r["body"]["source_content_pins"]).is_subset(&live_content)&&r["body"]["actual_source_fact_witnesses"].as_object().is_some_and(|o|o.iter().all(|(id,pin)|live_fact_pins.get(id).is_some_and(|current|pin==current.as_str())))).cloned().collect::<Vec<_>>();
 let mut recurrence_touched=BTreeSet::<String>::new();let mut recurrence_touched_mechanisms=BTreeSet::<String>::new();let mut next_recurrence=BTreeMap::<String,Value>::new();

  let ledger=crate::cognition::experience_kernel::selective_competence::build(&memory["body"]["witnesses"].as_array().cloned().unwrap_or_default());
 let pending_mechanisms=prior_recurrence.iter().filter_map(|r|r["body"]["historical_evidence_digest"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 let (mut queue,procedure_selection_report,ranking_work)=procedure_selection::rank(members.clone(),&queries,&facts,&source_projection.exact,s.time,&live,&live_pins,&counter,&ledger,&pending_mechanisms,work/8,c);
 work=work.saturating_sub(ranking_work);
 if s.answers.is_object(){s.answers["actualCurrentNativeSourceProcedureSelection"]=procedure_selection_report.clone();}
 let mut composing=false;let mut composition_seen=BTreeSet::<String>::new();
 let stored=&s.discourse["sourceOrdinaryConditionalCompositionFrontier"];let live_member_ids=members.iter().filter_map(|w|w["witnessDigest"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 let mut frontier=if strings(&stored["actualOriginalMemberWitnessDigests"]).is_subset(&live_member_ids){stored["actualCompositionFrontier"].clone()}else{Value::Null};
 let mut composition_members=BTreeSet::<String>::new();let mut composition_report=Value::Null;
 if !stored.is_null()&&frontier.is_null(){if let Some(o)=s.discourse.as_object_mut(){o.remove("sourceOrdinaryConditionalCompositionFrontier");}}
 loop{
  if c.load(Ordering::Acquire){break;}
  if work==0&&!composing{queue.clear();}
  if queue.is_empty()||work==0{
   if !composing{work=work.saturating_add(reserve);reserve=0;composing=true;}
   // Search composite mechanisms only for still unresolved actual owner
   // query expressions, after independent previously acquired direct
   // alternatives had their ordinary native proof opportunity.
   let answered=queries.iter().all(|q|plans.iter().any(|p|p["actualOriginalOwnerQueryPattern"]==json!(q)&&p["actualCurrentConditionalPremiseProofEstablished"]==true&&p["actualPreviousCounterevidenceRequiresScopeReview"]==false&&p["actualCurrentIndependentOutcomeComparison"]["actualPredictionMatched"]!=false));
   if work==0||answered||members.len()<2||!matches!(s.answers["status"].as_str(),Some("unknown"|"conditional"|"inconsistent")){break;}
   let slice=(work/4).max(1);let report=crate::cognition::goal_competence_acquisition::propose_source_conditional_compositions(&members,&frontier,&composition_seen,slice,s.meaning_memory_grant/12,c)?;
   work=work.saturating_sub(report["actualWorkUsed"].as_u64().unwrap_or(slice));frontier=report["actualCompositionFrontier"].clone();composition_members=strings(&report["actualOriginalMemberWitnessDigests"]);
   for p in report["actualSourceConditionalCompositionHypotheses"].as_array().into_iter().flatten(){let Some(identity)=p["actualSourceCompositionIdentity"].as_str()else{continue;};if !composition_seen.insert(identity.into()){continue;}let Some(id)=p["artifactIdentity"].as_str()else{continue;};queue.push_back((id.to_owned(),p.clone()));}
   composition_report=json!({"actualOriginalMemberBasis":report["actualOriginalMemberBasis"],"actualExaminedCompositeHypothesisCount":composition_seen.len(),"actualSearchComplete":report["actualSearchComplete"],"actualResourceBlocker":report["actualResourceBlocker"],"actualCompositeMechanismIndependentlyQualified":false,"actualCurrentWorldTruthEstablished":false,"externalEffectsAuthorized":false});
   if queue.is_empty(){if report["actualSearchComplete"]==true||report["actualResourceBlocker"]["kind"]=="memory"||report["actualWorkUsed"].as_u64().unwrap_or(0)==0{break;}continue;}
  }
  let Some((id,w))=queue.pop_front()else{break;};if work==0{break;}
  let is_composed=w["kind"]=="native-current-composed-conditional-hypothesis";
  let evidence=&w["originalEvidenceReceipt"];let mut old=strings(&evidence["originalSourceDependencies"]);let historical_content=strings(&w["originalEvidenceContentPins"]);for source in observed.as_array().into_iter().flatten().chain(documents.as_array().into_iter().flatten()){let same=source["sourceSha256"].as_str().is_some_and(|p|historical_content.contains(p))||source["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|p|historical_content.contains(p));if same{if let Some(root)=source["sourceId"].as_str(){old.insert(root.into());}}}let lease=strings(&w["sourceDependencies"]);
  let mut rules=s.knowledge.rules.iter().filter(|r|!r.sources.is_empty()&&!r.sources.iter().any(|p|old.contains(p)||lease.contains(p))).cloned().map(|r|(r,false,Value::Null)).collect::<Vec<_>>();
  let original=serde_json::from_value::<Rule>(evidence["conditionalCandidateRule"].clone()).ok().filter(|r|r.epistemic==Epistemic::Hypothesis);
  let retained_program_qualified=original.as_ref().zip(evidence["actualIndependentlyQualifiedOwnedProgramDigest"].as_str()).is_some_and(|(r,d)|crate::cognition::semantic::rule_program::reopen_qualified_rule(r,d).is_ok());
  let portable=if matches!(w["kind"].as_str(),Some("native-acquired-relational-concept-bridge"|"native-ordinary-source-conditional-concept"))||is_composed{original.clone()}else{original.as_ref().map(crate::cognition::research_investigation::role_transfer::portable_rule_template)};
  if let Some(r)=original.as_ref(){if portable.as_ref().is_some_and(|t|!crate::cognition::research_investigation::role_transfer::requires_contextual_binding(t)){rules.push((r.clone(),true,json!({"actualPreviouslySourceAttributedMechanism":!is_composed,"actualCurrentCompositeMechanismHypothesis":is_composed,"actualCurrentIndependentOutcomeStillRequired":true})));}}
  // Only actual current admitted facts may establish prerequisites. A
  // reported or hypothetical perception candidate is not an observation.
  let current_facts_all=facts.iter().filter(|f|!f.sources.is_empty()&&source_projection::usable(f,&source_projection.exact)&&f.valid.contains(s.time)&&!f.sources.iter().any(|p|old.contains(p)||lease.contains(p)||p.starts_with("reviewed-")&&!live.contains(p)||live_pins.get(p).is_some_and(|pins|!pins.is_disjoint(&historical_content)))).collect::<Vec<_>>();
  // Independently grounded world facts and source-attributed occurrences
  // are separate proof worlds. A matching surface name alone never
  // identifies a source occurrence with a native world entity.
  for source_world in [false,true]{
   let current_facts=current_facts_all.iter().copied().filter(|f|source_projection.exact.contains_key(&f.id)==source_world).collect::<Vec<_>>();if current_facts.is_empty(){continue;}
   if evidence["conditionalCandidateFormula"].is_object(){plans.extend(formula_proof::plans(&w,&id,&queries,&current_facts,&source_projection.exact,&live_pins,&historical_content,&counter,s.time,&mut work,s.meaning_memory_grant/8,c)?);continue;}
   let mut rules=rules.clone();
  let template=if evidence["abstractExplanationGraph"].is_object(){crate::cognition::hybrid_workflow::hybrid_research::document_concept_induction::current_abstract_template(&evidence["abstractExplanationGraph"],lease.iter().cloned().collect())?}else{portable.clone()};
  if let Some(template)=template{for query in &queries{if work==0{break;}
    let fresh=independent_premise_inputs(&current_facts,query,&live_pins);let fact_atoms=fresh.iter().map(|f|f.atom.clone()).collect::<Vec<_>>();

    // A named retained relation may still need a new representation of its
    // current premise roles. Do not equate exact head vocabulary and arity
    // with an established source-grounded current structural proof.

    let result=crate::cognition::research_investigation::role_transfer::propose_input_mappings(&template,&fact_atoms,query,work/3,s.meaning_memory_grant/4,c)?;let used=result["used"].as_u64().unwrap_or(0);work=work.saturating_sub(used);
    for a in result["candidateRules"].as_array().into_iter().flatten(){if let Ok(r)=serde_json::from_value::<Rule>(a["actualCurrentExecutableCandidateRule"].clone()){rules.push((r,true,a.clone()));}}
  }}
  for(r,borrowed,proposal)in &rules{if work==0{break;}work-=1;
   for query in &queries{if work==0{break;}if query.predicate!=r.conclusion.predicate||query.negative!=r.conclusion.negative||query.arguments.len()!=r.conclusion.arguments.len(){continue;}let mut bindings=Bindings::new();if !semantic::unify_atom(&r.conclusion,query,&mut bindings)?{continue;}if !seen.insert(hash(&json!([id,r.id,query,w["witnessDigest"],w["actualSourceCompositionIdentity"],source_world]))){continue;}
    let mapped_hypothesis=*borrowed&&(proposal["actualCurrentInputPremiseGraphMatched"]==true||proposal["actualPreviouslySourceAttributedMechanism"]==true||proposal["actualCurrentCompositeMechanismHypothesis"]==true);let(matched,used)=if mapped_hypothesis{(Some(true),0)}else if evidence["abstractExplanationGraph"].is_object(){crate::cognition::hybrid_workflow::hybrid_research::document_concept_induction::match_current_rule(&evidence["abstractExplanationGraph"],r,work,c)?}else{(Some(false),0)};work=work.saturating_sub(used);if matched!=Some(true){continue;}
    let fresh=independent_premise_inputs(&current_facts,query,&live_pins).into_iter().filter(|f|r.premises.iter().any(|p|p.predicate==f.atom.predicate&&p.arguments.len()==f.atom.arguments.len())||evidence["actualIndependentRecurrentBehaviorQualified"]==true&&r.conclusion.predicate==f.atom.predicate&&r.conclusion.arguments.len()==f.atom.arguments.len()).collect::<Vec<_>>();
    let qualified=is_composed&&evidence["actualOriginalMemberQualificationEstablished"]==true&&evidence["actualCompositeMechanismIndependentlyQualified"]==false||retained_program_qualified||w["kind"]!="native-inductive-rule-outcome"&&evidence["actualSupportingConditionalCount"].as_u64().is_some_and(|n|n>0)&&evidence["actualContraryConditionalCount"]==0;
    // A retained independently qualified recurrence can establish a
    // complete finite source proof without pretending its intermediate
    // derived premises were originally observed.
    if *borrowed&&evidence["actualIndependentRecurrentBehaviorQualified"]==true{
      if let Some(study)=recurrent_proof::execute(r,query,&fresh,&source_projection.exact,&lease,evidence,s.time,&recurrence_context,&live_pins,&prior_recurrence,&mut work,s.meaning_memory_grant/4,c)?{
       recurrence_touched.insert(study.scope.clone());recurrence_touched_mechanisms.insert(study.mechanism.clone());if study.checkpoint.is_object(){next_recurrence.insert(study.scope.clone(),study.checkpoint.clone());}
       recurrence_dispositions.push(json!({"actualRetainedMechanismWitnessDigest":w["witnessDigest"],"actualOriginalOwnerQueryPattern":query,"actualCurrentSourceRecurrenceDisposition":study.disposition}));
       let unresolved_recurrence=study.disposition["actualSourceRecurrenceProofComplete"]!=true;
       let established=!study.proofs.is_empty();
       for p in study.proofs{let input_roots=strings(&p.native["actualCurrentActualInputSourceRoots"]);
        let independent=current_independent_comparison(&p.conclusion,p.verified,&p.native,&p.validity,&current_facts,&input_roots,&live_pins,&historical_content,evidence,s.time);
        let retained_counter=counter.contains(&id)||counter.contains(w["artifactIdentity"].as_str().unwrap_or(""))||p.native["actualCurrentExecutableProgramDigest"].as_str().is_some_and(|p|counter.contains(p));let previous_counter=retained_counter&&independent["actualPredictionMatched"]!=true;
        plans.push(json!({"actualRetainedExplanationArtifactDigest":id,"actualRetainedExperienceWitnessDigest":w["witnessDigest"],"actualOriginIsNewCompositionalHypothesis":false,"actualOriginIsPreviouslyQualifiedRecurrentMechanism":true,"actualRetainedSourceDependencies":lease,"actualCurrentNativeRuleId":r.id,"actualCurrentNativeRuleSources":input_roots,"actualCurrentRuleIsUnreviewedAbstractionHypothesis":true,"actualCurrentConditionalCandidateRule":r,"actualCurrentInputOnlyDerivedMapping":proposal,"actualCurrentOwnedRelationalProofExecution":p.native,"actualCurrentIndependentOutcomeComparison":independent,"actualCurrentConditionalPremiseProofEstablished":p.verified,"actualCurrentCommonPremiseValidity":p.validity,"actualIndependentDestinationOutcomeStillRequired":independent.is_null(),"actualCurrentQuery":p.conclusion,"actualOriginalOwnerQueryPattern":query,"actualCurrentGroundedPremisesWithSourceSupport":p.support,"actualCurrentContraryPremiseEvidence":p.contrary,"actualUnestablishedCurrentGroundPremises":[],"actualUnboundPrerequisiteRoles":[],"actualPreviousCounterevidenceRequiresScopeReview":previous_counter,"actualPriorCounterevidenceStillRetained":retained_counter,"actualCurrentIndependentScopeSupportsMechanismDespiteOtherCounterexamples":retained_counter&&independent["actualPredictionMatched"]==true,"actualCurrentVariableRoleBinding":p.bindings,"currentRuleAndHistoricalExplanationExactStructuralCorrespondence":false,"actualCurrentArgumentRoleMapPreservesTemplate":true,"actualCurrentSourceContextIdentityNotEstablishedByMapping":true,"historicalAnswerValuesReused":false,"actualCurrentConclusionTruthEstablishedByTransfer":false,"externalEffectsAuthorized":false}));
       }
       // The exact monotone recurrence closure already incorporates the
       // one-step consequence. No redundant re-execution of that subset.
       if established||unresolved_recurrence&&query.validate(true).is_err(){continue;}
      }
    }
    let grounded=query.validate(true).is_ok();let native_ground=if grounded{execute_current_rule(r,query,&fresh,evidence,qualified,s.meaning_memory_grant/4,&mut work,c)?}else{Value::Null};
    let enumerated=if grounded{None}else{enumerate_current_rule(r,query,&fresh,&bindings,evidence,qualified,s.meaning_memory_grant/4,&mut work,c)?};
    let enumeration_complete=enumerated.is_some();
    let candidate_rows=match enumerated{Some(rows)if !rows.is_empty()=>rows,_=>candidate_bindings(&fresh,r,&bindings,&mut work,c)?.into_iter().map(|b|(b,Value::Null)).collect()};
    for (bindings,enumeration_proof) in candidate_rows{
    let current_query=semantic::substitute_atom(query,&bindings)?;
    let native=if grounded{native_ground.clone()}else if !enumeration_proof.is_null(){enumeration_proof}else if enumeration_complete{Value::Null}else{execute_current_rule(r,&current_query,&fresh,evidence,qualified,s.meaning_memory_grant/4,&mut work,c)?};
    let mut support=Vec::new();let mut contrary=Vec::new();let mut missing=Vec::new();let mut unbound=Vec::new();for premise in &r.premises{let atom=semantic::substitute_atom(premise,&bindings)?;if atom.validate(true).is_err(){unbound.push(atom);continue;}let yes=fresh.iter().filter(|f|f.atom==atom).map(|f|json!({"actualFactId":f.id,"sourceDependencies":f.sources,"nativeEpistemicState":f.epistemic,"nativeValidity":f.valid,"actualExactConditionalSourceProofWitness":source_projection.exact.get(&f.id)})).collect::<Vec<_>>();let no=fresh.iter().filter(|f|f.atom==atom.opposite()).map(|f|json!({"actualFactId":f.id,"sourceDependencies":f.sources,"nativeEpistemicState":f.epistemic,"nativeValidity":f.valid,"actualExactConditionalSourceProofWitness":source_projection.exact.get(&f.id)})).collect::<Vec<_>>();
    if yes.is_empty()&&no.is_empty(){missing.push(atom.clone());}if !yes.is_empty(){support.push(json!({"currentPremise":atom,"actualCurrentSourceWitnesses":yes}));}if !no.is_empty(){contrary.push(json!({"currentPremise":atom,"actualCurrentContrarySourceWitnesses":no}));}}
    
    let mut windows=vec![Interval::default()];let mut window_complete=true;for p in &support{let mut next=Vec::<Interval>::new();for row in p["actualCurrentSourceWitnesses"].as_array().into_iter().flatten(){if let Ok(valid)=serde_json::from_value::<Interval>(row["nativeValidity"].clone()){for prior in &windows{if work==0{window_complete=false;break;}work-=1;if let Some(common)=prior.intersect(&valid){if !next.contains(&common){next.push(common);}}}}if !window_complete{break;}}windows=next;if windows.is_empty()||!window_complete{break;}}
    let all_premises=support.len()==r.premises.len()&&contrary.is_empty()&&missing.is_empty()&&unbound.is_empty()&&window_complete&&!windows.is_empty();
    let proof=all_premises&&current_query.validate(true).is_ok()&&native["actualCurrentConditionalPremisesSupported"]==true;
    let input_roots=fresh.iter().flat_map(|f|f.sources.iter().cloned()).collect::<BTreeSet<_>>();
    let independent=current_independent_comparison(&current_query,proof,&native,&windows,&current_facts,&input_roots,&live_pins,&historical_content,evidence,s.time);
    if support.is_empty()&&contrary.is_empty()&&independent.is_null(){continue;}
    let retained_counter=counter.contains(&id)||counter.contains(w["artifactIdentity"].as_str().unwrap_or(""))||strings(&w["actualOriginalMemberArtifacts"]).iter().any(|a|counter.contains(a))||native["actualCurrentExecutableProgramDigest"].as_str().is_some_and(|p|counter.contains(p));let previous_counter=retained_counter&&independent["actualPredictionMatched"]!=true;
    plans.push(json!({"actualRetainedExplanationArtifactDigest":id,"actualRetainedExperienceWitnessDigest":w["witnessDigest"],"actualOriginIsNewCompositionalHypothesis":is_composed,"actualOriginalMemberWitnessDigests":w["actualOriginalMemberWitnessDigests"],"actualSourceCompositionBasis":evidence["actualSourceCompositionBasis"],"actualRetainedSourceDependencies":lease,"actualCurrentNativeRuleId":r.id,"actualCurrentNativeRuleSources":if *borrowed{input_roots}else{r.sources.iter().cloned().collect::<BTreeSet<_>>()},"actualCurrentRuleIsUnreviewedAbstractionHypothesis":borrowed,"actualCurrentConditionalCandidateRule":r,"actualCurrentInputOnlyDerivedMapping":proposal,"actualCurrentOwnedRelationalProofExecution":native,"actualCurrentIndependentOutcomeComparison":independent,"actualCurrentConditionalPremiseProofEstablished":proof,"actualCurrentCommonPremiseValidity":windows,"actualIndependentDestinationOutcomeStillRequired":*borrowed&&independent.is_null(),"actualCurrentQuery":current_query,"actualOriginalOwnerQueryPattern":query,"actualCurrentGroundedPremisesWithSourceSupport":support,"actualCurrentContraryPremiseEvidence":contrary,"actualUnestablishedCurrentGroundPremises":missing,"actualUnboundPrerequisiteRoles":unbound,"actualPreviousCounterevidenceRequiresScopeReview":previous_counter,"actualPriorCounterevidenceStillRetained":retained_counter,"actualCurrentIndependentScopeSupportsMechanismDespiteOtherCounterexamples":retained_counter&&independent["actualPredictionMatched"]==true,"actualCurrentVariableRoleBinding":bindings,"currentRuleAndHistoricalExplanationExactStructuralCorrespondence":!mapped_hypothesis,"actualCurrentArgumentRoleMapPreservesTemplate":mapped_hypothesis,"actualCurrentSourceContextIdentityNotEstablishedByMapping":true,"historicalAnswerValuesReused":false,"actualCurrentConclusionTruthEstablishedByTransfer":false,"externalEffectsAuthorized":false}));
    }
   }
  }
  }
 }
 work=work.saturating_add(reserve).saturating_add(realization_reserve);
 if !composition_report.is_null(){
  if s.discourse.is_null(){s.discourse=json!({});}s.discourse["sourceOrdinaryConditionalCompositionFrontier"]=json!({"actualOriginalMemberWitnessDigests":composition_members,"actualCompositionFrontier":frontier,"actualCompositeMechanismIndependentlyQualified":false,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
  if s.answers.is_object(){s.answers["actualOrdinaryNativeSourceCompositionSearch"]=composition_report.clone();}
 }
 for row in prior_recurrence{if let Some(scope)=row["body"]["scope"].as_str(){if !recurrence_touched.contains(scope)&&row["body"]["mechanism"].as_str().is_some_and(|m|!recurrence_touched_mechanisms.contains(m)){next_recurrence.entry(scope.to_owned()).or_insert(row);}}}
 let continuation_memory=s.meaning_memory_grant/4;let mut continuation_bytes=0u64;let mut checkpoints=Vec::new();let mut omitted=0usize;
 let mut pending=next_recurrence.into_iter().collect::<Vec<_>>();pending.sort_by_key(|(scope,_)|(!recurrence_touched.contains(scope),scope.clone()));
 for(_,checkpoint)in pending{let size=crate::cognition::engineering::resident_bytes(&checkpoint)?.saturating_mul(2);if continuation_bytes.saturating_add(size)<=continuation_memory{continuation_bytes+=size;checkpoints.push(checkpoint);}else{omitted+=1;}}
 if s.discourse.is_null(){s.discourse=json!({});}
 if checkpoints.is_empty(){if let Some(o)=s.discourse.as_object_mut(){o.remove("sourceOrdinaryRecurrentProofContinuations");}}else{s.discourse["sourceOrdinaryRecurrentProofContinuations"]=json!({"actualCurrentSourceContextDigest":recurrence_context,"checkpoints":checkpoints,"actualContinuationTransportBytes":continuation_bytes,"actualOmittedSourceScopedContinuationCount":omitted,"actualCurrentProofContinuationNotLearnedCompetence":true,"externalEffectsAuthorized":false});}
 if !recurrence_dispositions.is_empty()&&s.answers.is_object(){s.answers["actualOrdinaryNativeSourceRecurrenceProofDispositions"]=json!(recurrence_dispositions);s.answers["actualOrdinaryRecurrenceContinuationTransport"]=json!({"actualRetainedCurrentProofContinuationCount":checkpoints.len(),"actualOmittedCurrentProofContinuationCount":omitted,"actualTransportBudgetBytes":continuation_memory});}if has_acquired_programs&&(source_projection.report.is_null()||source_projection.report["actualSourceProjectionCompleteWithinGrant"]==true){
 let allow_response=!plans.iter().any(|p|p["actualCurrentConditionalPremiseProofEstablished"]==true&&p["actualPreviousCounterevidenceRequiresScopeReview"]==false&&p["actualCurrentIndependentOutcomeComparison"]["actualPredictionMatched"]!=false);
 let mut native_work=native_reserve;let before=s.responses.len();native_relational_program::observe(s,memory,&queries,&facts,&source_projection.exact,&live,&live_pins,&mut native_work,allow_response,c)?;
 work=work.saturating_add(native_work);if s.responses.len()>before{return Ok(());}
 }else{work=work.saturating_add(native_reserve);}
 if plans.is_empty(){return Ok(());}plans.sort_by_key(|r|(r["actualPreviousCounterevidenceRequiresScopeReview"]==true,r["actualCurrentIndependentOutcomeComparison"]["actualPredictionMatched"]==false,r["actualCurrentConditionalPremiseProofEstablished"]!=true,r["actualCurrentContraryPremiseEvidence"].as_array().map(Vec::len).unwrap_or(0),r["actualUnestablishedCurrentGroundPremises"].as_array().map(Vec::len).unwrap_or(0),r["actualUnboundPrerequisiteRoles"].as_array().map(Vec::len).unwrap_or(0)));
 let body=json!({"schema":"asterion.control.current-source-document-concept-proof-plans/1","actualCurrentKnowledgeRevision":s.knowledge.revision,"actualOriginalOwnerQuerySource":s.source,"actualSourceConditionalProofPlanAlternatives":plans,"actualCurrentNativeSourceProcedureSelection":procedure_selection_report,"actualCurrentPrivateSourcePremiseProjection":source_projection.report,"actualOrdinaryNativeSourceCompositionSearch":composition_report,"actualCurrentSourceRecurrenceProofDispositions":recurrence_dispositions,"workUsed":grant-work,"resourceFrontierExhausted":work==0,"actualCurrentConclusionTruthEstablished":false,"externalEffectsAuthorized":false});s.answers["actualDocumentConceptProofPlanReuse"]=json!({"digest":hash(&body),"body":body});
 // A verified unresolved answer remains unresolved. The acquired concept
 // provides the concrete next premise to investigate, not a substitute fact.
 if matches!(s.answers["status"].as_str(),Some("unknown"|"conditional"|"inconsistent")){let best=&body["actualSourceConditionalProofPlanAlternatives"][0];
 let contradictory=body["actualSourceConditionalProofPlanAlternatives"].as_array().into_iter().flatten().any(|p|p["actualCurrentQuery"]==best["actualCurrentQuery"]&&p["actualCurrentIndependentOutcomeComparison"]["actualPredictionMatched"]==false);
 if work>0&&!contradictory&&best["actualCurrentConditionalPremiseProofEstablished"]==true&&best["actualPreviousCounterevidenceRequiresScopeReview"]==false&&best["actualCurrentIndependentOutcomeComparison"]["actualPredictionMatched"]!=false{
  if let Some(alternatives)=body["actualSourceConditionalProofPlanAlternatives"].as_array(){if realize_complete_clauses(s,&queries,alternatives,work,c)?||realize_enumerated_set(s,best,alternatives,queries.len(),work,c)?{return Ok(());}}
  let same=body["actualSourceConditionalProofPlanAlternatives"].as_array().into_iter().flatten().filter(|p|p["actualCurrentConditionalPremiseProofEstablished"]==true&&p["actualPreviousCounterevidenceRequiresScopeReview"]==false).map(|p|hash(&p["actualCurrentQuery"])).collect::<BTreeSet<_>>();
  if queries.len()==1&&same.len()==1&&(best["actualCurrentOwnedRelationalProofExecution"]["actualCurrentNativeSourceRecurrenceProof"]!=true||best["actualCurrentOwnedRelationalProofExecution"]["actualCurrentEnumerationDistinctConclusionCount"].as_u64().unwrap_or(0)<=1){let grant_left=work;if let Some(text)=dialogue::realize_document_conclusion(s,&best["actualCurrentQuery"],&json!({"work":grant_left,"steps":grant_left,"memoryBytes":s.meaning_memory_grant/4}),c)?{let message=match s.language.as_str(){"fr"=>format!("Selon la relation apprise et les prémisses actuelles : {text} Cela reste une inférence conditionnelle."),"de"=>format!("Aus der erlernten Beziehung und den aktuellen Prämissen folgt bedingt: {text} Das ist keine direkte Beobachtung."),"ja"=>format!("学習した関係と現在の前提から条件付きで推論すると、{text}。直接観察された事実ではありません。"),_=>format!("The learned relation and the current source premises conditionally imply: {text} This is an inference rather than a directly observed result.")};s.responses.push(json!({"text":message,"basis":"native-typed-next-inquiry","actualSourceDocumentConceptProofPlan":true,"actualConditionalConclusionRealized":true}));return Ok(());}}
 }
 if best["actualCurrentWholeFormulaProofExecution"]==true&&best["actualCurrentAllFormulaBranchesExplicitlyOpposed"]==true&&best["actualCurrentIndependentOutcomeComparison"]["actualPredictionMatched"]!=false{let text=match s.language.as_str(){"fr"=>"Chaque condition alternative suffisante de la définition apprise rencontre une preuve contraire. Cela exclut cette explication, sans établir à lui seul la non-appartenance.","de"=>"Jede hinreichende Alternativbedingung der erlernten Definition hat einen Gegenbeleg. Das schließt diese Erklärung aus, beweist aber keine Nichtzugehörigkeit.","ja"=>"学習した定義のすべての十分条件に反対の証拠があります。この説明は除外できますが、非所属そのものを証明するわけではありません。",_=>"Every sufficient alternative in the learned definition is explicitly opposed by current evidence. That excludes this explanation, not necessarily membership itself."};s.responses.push(json!({"text":text,"basis":"native-typed-next-inquiry","actualSourceDocumentConceptProofPlan":true}));return Ok(());}
 if s.language!="en"{return Ok(());}if contradictory||best["actualCurrentIndependentOutcomeComparison"]["actualPredictionMatched"]==false{let message=if best["actualCurrentIndependentOutcomeComparison"]["actualFrozenCandidatePrediction"]==false{"The learned mechanism did not establish this result, but an independent current source records it. That is a counterexample to the mechanism’s sufficiency here, not evidence that the result is false."}else{"The learned conditional relation predicts this result, but an independent current source records its opposite. That is a counterexample to applying the mechanism in this context."};s.responses.push(json!({"text":message,"basis":"native-typed-next-inquiry","actualSourceDocumentConceptProofPlan":true}));return Ok(());}let names=best["actualUnestablishedCurrentGroundPremises"].as_array().into_iter().flatten().filter_map(|a|a["predicate"].as_str()).collect::<BTreeSet<_>>();if !names.is_empty(){let text=format!("A previously acquired explanation structure matches a current conditional route, but the premise relations {} still lack established current evidence.",names.into_iter().collect::<Vec<_>>().join(", "));s.responses.push(json!({"text":text,"basis":"native-typed-next-inquiry","actualSourceDocumentConceptProofPlan":true}));}else if best["actualIndependentDestinationOutcomeStillRequired"]==true{let text=if best["actualCurrentConditionalPremiseProofEstablished"]==true{"A learned explanation fits the current source premises; the outcome itself has not yet been independently observed."}else{"A learned explanation suggests a possible route, but the currently established source prerequisites do not yet justify its conclusion."};s.responses.push(json!({"text":text,"basis":"native-typed-next-inquiry","actualSourceDocumentConceptProofPlan":true}));}}
 Ok(())
}
