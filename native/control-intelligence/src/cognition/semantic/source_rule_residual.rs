//! Counterexample-driven evolution of an already executable acquired
//! representation. Learn missing positive context or a genuinely alternate
//! relational procedure from original fit evidence. Removing the newly
//! invented operation must restore an actual earlier error; no default
//! negation, outcome lookup or example-specific source label is permitted.
use super::*;

fn matches(body:&RuleBody,row:&Outcome<'_>,budget:&mut Budget<'_>)->Result<Option<bool>,String>{
 let signed=Ground{negative:body.head.negative,..ground(row.fact)};
 let Some(initial)=bind(&body.head,&signed,&BTreeMap::new())else{return Ok(Some(false));};
 match_rule(body,&row.index,initial,budget)
}
fn results(body:&RuleBody,cases:&[&Outcome<'_>],budget:&mut Budget<'_>)->Result<Option<Vec<bool>>,String>{
 let mut out=Vec::new();for row in cases{let Some(predicted)=matches(body,row,budget)?else{return Ok(None);};out.push(predicted==(row.fact.negative==body.head.negative));}
 Ok(Some(out))
}
fn original_premises<'a>(facts:&'a[Fact],seed:&Fact)->Vec<&'a Fact>{facts.iter().filter(|p|p.lineage==seed.lineage&&p.project==seed.project&&p.signature!=seed.signature).collect()}
fn search<F>(seed:&Fact,pool:&[&Fact],budget:&mut Budget<'_>,mut accept:F)->Result<Option<(RuleBody,Vec<bool>,Value)>,String>
where F:FnMut(&[&Fact],&mut Budget<'_>)->Result<Option<(RuleBody,Vec<bool>,Value)>,String>{
 let mut queue=VecDeque::from([Vec::<usize>::new()]);let mut seen=BTreeSet::from([Vec::<usize>::new()]);
 while let Some(path)=queue.pop_front(){if !budget.charge(1)?{return Ok(None);}
  if !path.is_empty(){let selected=path.iter().map(|&i|pool[i]).collect::<Vec<_>>();if let Some(value)=accept(&selected,budget)?{return Ok(Some(value));}}
  let mut terms=seed.terms.iter().cloned().collect::<BTreeSet<_>>();for i in &path{terms.extend(pool[*i].terms.iter().cloned());}
  for(i,fact)in pool.iter().enumerate(){if !budget.charge(1)?{return Ok(None);}if path.contains(&i)||!contains_term(fact,&terms){continue;}if !budget.charge(path.len()as u64+1)?{return Ok(None);}
   let mut next=path.clone();next.push(i);next.sort_unstable();if seen.insert(next.clone()){queue.push_back(next);}
  }
 }
 Ok(None)
}
fn guard_patterns(body:&RuleBody,seed:&Fact,premises:&[&Fact])->Option<Vec<Pattern>>{
 let signed=Ground{negative:body.head.negative,..ground(seed)};let binding=bind(&body.head,&signed,&BTreeMap::new())?;
 // A guard refers to original head roles shared across every incumbent
 // alternative; its newly introduced variables cannot collide with any of
 // the old hidden computation's internal roles.
 let mut slots=binding.into_iter().map(|(slot,id)|(id,slot)).collect::<BTreeMap<_,_>>();
 if slots.len()!=body.head.slots.iter().copied().collect::<BTreeSet<_>>().len(){return None;}
 let mut next=body.all_premises().flat_map(|p|p.slots.iter().copied()).chain(body.head.slots.iter().copied()).max()?.checked_add(1)?;
 let roots=slots.keys().cloned().collect::<BTreeSet<_>>();let mut result=Vec::new();
 for fact in premises{
  let mut roles=Vec::new();for id in &fact.terms{let slot=if let Some(slot)=slots.get(id){*slot}else{let old=next;next=next.checked_add(1)?;slots.insert(id.clone(),old);old};roles.push(slot);}
  result.push(Pattern{signature:fact.signature.clone(),slots:roles,negative:fact.negative});
 }
 // At least one real existing output role must bind the acquired context.
 if !premises.iter().any(|f|contains_term(f,&roots)){return None;}
 result.sort();result.dedup();(!result.is_empty()).then_some(result)
}
fn append_guard(body:&RuleBody,guard:&[Pattern])->RuleBody{
 let mut out=body.clone();out.body.extend(guard.iter().cloned());out.body.sort();out.body.dedup();
 for branch in &mut out.alternatives{branch.extend(guard.iter().cloned());branch.sort();branch.dedup();}
 out
}
fn preserved(before:&[bool],after:&[bool])->bool{before.iter().zip(after).all(|(&old,&new)|!old||new)}
fn improved(before:&[bool],after:&[bool])->bool{before.iter().zip(after).any(|(&old,&new)|!old&&new)}
fn intervention(before_body:&RuleBody,after_body:&RuleBody,before:&[bool],after:&[bool],fit:&[&Outcome<'_>],kind:&str,operator:Value)->Result<Value,String>{
 let mut repaired=Vec::new();let mut preserved_cases=Vec::new();for(i,(&old,&new))in before.iter().zip(after).enumerate(){
  if !old&&new{repaired.push(outcome_seal(fit[i])?.digest);}else if old&&new{preserved_cases.push(outcome_seal(fit[i])?.digest);}
 }
 Ok(json!({"actualResidualOperatorKind":kind,"actualPreviousExecutableBodyDigest":key("control.meaning.residual-body",before_body)?,"actualEvolvedExecutableBodyDigest":key("control.meaning.residual-body",after_body)?,"actualNewTypedOperator":operator,"actualCorrectedOriginalFitCaseDigests":repaired,"actualPreservedOriginalFitCaseDigests":preserved_cases,"removingNewOperatorRestoresActualPreviousError":!repaired.is_empty(),"originalFitLabelsNotEmbeddedAsOperatorConstants":true,"independentOutcomeLabelsNotConsulted":true}))
}
pub(super) fn derive(old:&RuleBody,facts:&[Fact],fit:&[&Outcome<'_>],old_digest:&str,budget:&mut Budget<'_>)->Result<Option<(RuleBody,Value)>,String>{
 let Some(initial)=results(old,fit,budget)?else{return Ok(None);};
 if initial.iter().all(|v|*v)||!initial.iter().any(|v|*v){return Ok(None);}
 let mut current=old.clone();let mut status=initial.clone();let mut repairs=Vec::new();
 let has_false_positive=|result:&[bool]|fit.iter().zip(result).any(|(case,&ok)|!ok&&case.fact.negative!=old.head.negative);
 if has_false_positive(&status){
  // The missing context is hypothesized from actual previously correct
  // positive examples. Explicit independent negative examples tell us
  // the existing broader rule is wrong, not that an absent guard is false.
  let mut replacement=None;
  for(i,row)in fit.iter().enumerate(){
   if !status[i]||row.fact.negative!=old.head.negative{continue;}
   let seed=row.fact;let pool=original_premises(facts,seed);
   let found=search(seed,&pool,budget,|chosen,budget|{
    let Some(guard)=guard_patterns(&current,seed,chosen)else{return Ok(None);};
    let evolved=append_guard(&current,&guard);if evolved==current{return Ok(None);}
    let Some(after)=results(&evolved,fit,budget)?else{return Ok(None);};
    if !preserved(&status,&after)||!improved(&status,&after)||has_false_positive(&after){return Ok(None);}
    let proof=intervention(&current,&evolved,&status,&after,fit,"independently-discovered-positive-context-guard",json!(guard))?;
    Ok(Some((evolved,after,proof)))
   })?;
   if found.is_some(){replacement=found;break;}if budget.exhausted{return Ok(None);}
  }
  let Some((next,after,proof))=replacement else{return Ok(None);};current=next;status=after;repairs.push(proof);
 }
 // Missing positive behaviors can use a genuinely different connected
 // relational computation. Add each new premise branch only if it repairs
 // an old failure while retaining EVERY already correct fit outcome.
 while status.iter().any(|v|!*v){
  if !budget.charge(1)?{return Ok(None);}let mut replacement=None;
  for(i,row)in fit.iter().enumerate(){
   if status[i]||row.fact.negative!=old.head.negative{continue;}
   let seed=row.fact;let pool=original_premises(facts,seed);
   let found=search(seed,&pool,budget,|chosen,budget|{
    let Some(branch)=candidate(seed,chosen)else{return Ok(None);};if branch.head!=current.head||current.branches().any(|p|p==&branch.body){return Ok(None);}
    let mut evolved=current.clone();evolved.alternatives.push(branch.body.clone());evolved.alternatives.sort();evolved.alternatives.dedup();
    let Some(after)=results(&evolved,fit,budget)?else{return Ok(None);};
    if !preserved(&status,&after)||!improved(&status,&after){return Ok(None);}
    let proof=intervention(&current,&evolved,&status,&after,fit,"independently-invented-alternative-relational-procedure",json!(branch.body))?;
    Ok(Some((evolved,after,proof)))
   })?;
   if found.is_some(){replacement=found;break;}if budget.exhausted{return Ok(None);}
  }
  let Some((next,after,proof))=replacement else{return Ok(None);};current=next;status=after;repairs.push(proof);
 }
 if repairs.is_empty()||!preserved(&initial,&status)||!status.iter().all(|v|*v){return Ok(None);}
 let proof=json!({"schema":"asterion.control.native-source-residual-rule-evolution/1","actualRecoverablePredecessorRuleDigest":old_digest,"actualExactPreviousExecutableRule":old,"actualResidualOperatorInterventions":repairs,"actualCompleteOriginalFitOutcomeComparisons":fit.iter().zip(&initial).zip(&status).map(|((row,prior),new)|Ok::<Value,String>(json!({"actualOriginalFitCaseDigest":outcome_seal(row)?.digest,"actualIncumbentMatched":prior,"actualEvolvedMatched":new}))).collect::<Result<Vec<_>,_>>()?,"actualPreviouslyCorrectBehaviorPreserved":true,"actualOriginalFailureRepairedByOperatorIntervention":true,"independentFreshOutcomeQualificationStillRequired":true,"historicalOutcomeValuesEmbeddedInOperator":false,"externalEffectsAuthorized":false});
 Ok(Some((current,proof)))
}
