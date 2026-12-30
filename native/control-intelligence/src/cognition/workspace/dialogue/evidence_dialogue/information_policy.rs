//! A shared native value-of-information policy over actual open-world
//! explanation requirements. An alternative that omits an observation is
//! compatible with both of its values; it is not an implicit negative label.
//! Hypotheses, proof routes and original answer bindings remain separate.
use super::*;
#[derive(Clone,Serialize,Deserialize)]pub(super) struct Alternative{pub id:String,pub requirements:Vec<Atom>,pub scope:Value,pub proofs:Vec<Value>,pub polarity:String}
#[derive(Clone,Serialize,Deserialize)]pub(super) struct Assessment{pub id:String,pub remaining:Vec<Atom>,pub established:Vec<Atom>,pub contradicted:Vec<Atom>,pub disputed:Vec<Atom>,pub live_proof:bool}
#[derive(Clone,Serialize,Deserialize)]struct Outcome{eliminated:BTreeSet<String>,satisfied:BTreeSet<String>,unconstrained:BTreeSet<String>,viable:BTreeSet<String>,completed_conditions:BTreeSet<String>,remaining_requirement_mass:u64}
#[derive(Clone,Serialize,Deserialize)]pub(super) struct Candidate{pub atom:Atom,pub scope:Value,pub requiring_positive:BTreeSet<String>,pub requiring_negative:BTreeSet<String>,pub unconstrained:BTreeSet<String>,positive:Outcome,negative:Outcome,pub score:[u64;5],pub historical_utility:Value,dominated:BTreeSet<String>,total:usize,observation_count:usize}
fn normalized(a:&Atom)->Atom{let mut b=a.clone();b.negative=false;b}
fn scope(time:Option<i64>,v:&Value)->Value{
 // A grounded observation at an explicitly retained time is the same
 // observation across query bindings. An unspecified time is not a license
 // to merge distinct validity intervals.
 json!({"valid":if time.is_some(){Value::Null}else{v["valid"].clone()},"requestedTime":time})
}
fn signature(v:&[Atom],scope:&Value,polarity:&str)->Result<String,String>{digest("control.native-logical-explanation-alternative",&json!([v,scope,polarity]))}
/// Keep every original proof route, but do not count multiple proofs of
/// identical logical conditions as competing hypotheses. Distinct original
/// projected answers, time scopes and goal polarities remain distinct.
pub(super) fn alternatives(rows:&Value,time:Option<i64>)->Result<Vec<Alternative>,String>{
 let rows=rows.as_array().ok_or("E_INVARIANT: native abductive explanations")?;let mut result=BTreeMap::<String,Alternative>::new();for row in rows{let mut requirements=decode::<Vec<Atom>>(&row["assumptions"],"original abductive missing conditions")?;if requirements.iter().any(|a|a.validate(false).is_err()){continue;}requirements.sort_by_key(Atom::key);requirements.dedup();if requirements.iter().any(|a|requirements.contains(&a.opposite())){continue;}
  let original_scope=json!({"valid":row["valid"],"queryBindings":row["queryBindings"],"requestedTime":time});let polarity=row["actualOriginalGoalPolarity"].as_str().unwrap_or("requested").to_owned();let id=signature(&requirements,&original_scope,&polarity)?;let a=result.entry(id.clone()).or_insert(Alternative{id,requirements,scope:original_scope,proofs:vec![],polarity});if !a.proofs.contains(row){a.proofs.push(row.clone());}}
 Ok(result.into_values().collect())
}
pub(super) fn initial(rows:&[Alternative])->Vec<Assessment>{rows.iter().map(|r|Assessment{id:r.id.clone(),remaining:r.requirements.clone(),established:vec![],contradicted:vec![],disputed:vec![],live_proof:true}).collect()}
fn supported_branch(a:&Assessment)->bool{a.live_proof&&a.contradicted.is_empty()&&a.disputed.is_empty()}
fn prospective(conditions:&[Assessment],pos:&BTreeSet<String>,neg:&BTreeSet<String>,answer:bool)->Outcome{
 let mut outcome=Outcome{eliminated:BTreeSet::new(),satisfied:BTreeSet::new(),unconstrained:BTreeSet::new(),viable:BTreeSet::new(),completed_conditions:BTreeSet::new(),remaining_requirement_mass:0};for a in conditions.iter().filter(|a|supported_branch(a)){let agrees=if answer{pos.contains(&a.id)}else{neg.contains(&a.id)};let opposed=if answer{neg.contains(&a.id)}else{pos.contains(&a.id)};
  if opposed{outcome.eliminated.insert(a.id.clone());continue;}outcome.viable.insert(a.id.clone());if agrees{outcome.satisfied.insert(a.id.clone());}else{outcome.unconstrained.insert(a.id.clone());}let remaining=a.remaining.len().saturating_sub(usize::from(agrees));outcome.remaining_requirement_mass=outcome.remaining_requirement_mass.saturating_add(remaining as u64);if remaining==0{outcome.completed_conditions.insert(a.id.clone());}}
 outcome
}
pub(super) fn feature_key(a:&Atom)->String{json!([a.predicate,a.arguments.len(),a.negative]).to_string()}
fn utility(a:&Atom,experience:&Value)->(u64,Value){let mut positive=0u64;let mut opportunities=0u64;let mut roots=BTreeSet::<String>::new();let signature=feature_key(a);for r in experience.as_array().into_iter().flatten(){if r["actualOriginalObservationSignature"]!=signature||r["actualRequestedObservationIndependentlySupplied"]!=true||r["actualLogicalQuestionProgress"].as_u64().unwrap_or(0)==0{continue;}let independent=r["actualIndependentNewObservationSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if independent.is_empty()||!independent.is_disjoint(&roots){continue;}roots.extend(independent);opportunities+=1;positive=positive.saturating_add(r["actualLogicalQuestionProgress"].as_u64().unwrap_or(0));}
 // This is a conservative tie-break on actual observed inquiry utility,
 // never an estimate that an unobserved proposition itself is true.
 let score=if opportunities>=2{positive.saturating_mul(100)/opportunities.saturating_add(2)}else{0};(score,json!({"actualIndependentPriorObservationEpisodes":opportunities,"actualObservedLogicalProgress":positive,"actualInquiryUtilityTieBreak":score,"truthProbabilityEstimated":false}))
}
/// Compare both signed outcomes. A positive observation may satisfy a
/// prerequisite or refute an explicitly opposing alternative; it does not
/// eliminate alternatives that do not mention it. The inverse holds too.
/// No probability of each answer is invented. Optimise worst-case progress
/// first, then best progress, then completed conditional obligations and
/// finally independently observed inquiry usefulness.
pub(super) fn choose(rows:&[Alternative],states:&[Assessment],time:Option<i64>,experience:&Value)->Result<Option<Candidate>,String>{
 let index=rows.iter().map(|r|(r.id.as_str(),r)).collect::<BTreeMap<_,_>>();let mut dominated=BTreeSet::new();
 // A strict superset of remaining assumptions is not another necessary
 // route to the same answer when a weaker route suffices in exactly the
 // same source scope. Keep its proof in the portfolio, but do not inflate
 // question value by counting dominated logical paths as independent.
 let mut by_scope=BTreeMap::<String,Vec<(&Assessment,BTreeSet<String>)>>::new();for a in states.iter().filter(|a|supported_branch(a)){let Some(row)=index.get(a.id.as_str())else{continue;};let key=json!([row.scope,row.polarity]).to_string();by_scope.entry(key).or_default().push((a,a.remaining.iter().map(Atom::key).collect()));}
 for group in by_scope.values_mut(){group.sort_by_key(|(_,r)|r.len());let mut minimal=Vec::<&BTreeSet<String>>::new();for(a,set)in group.iter(){if minimal.iter().any(|old|old.len()<set.len()&&old.is_subset(set)){dominated.insert(a.id.clone());}else{minimal.push(set);}}}
 let active=states.iter().filter(|a|!dominated.contains(&a.id)).cloned().collect::<Vec<_>>();let states=active.as_slice();let mut conditions=BTreeMap::<String,(Atom,Value,BTreeSet<String>,BTreeSet<String>)>::new();let viable=states.iter().filter(|a|supported_branch(a)&&!a.remaining.is_empty()).map(|r|r.id.clone()).collect::<BTreeSet<_>>();let original_mass=states.iter().filter(|a|supported_branch(a)).map(|a|a.remaining.len()as u64).sum::<u64>();
 for state in states.iter().filter(|a|viable.contains(&a.id)){let Some(row)=index.get(state.id.as_str())else{continue;};let exact_scope=scope(time,&row.scope);for requirement in &state.remaining{if requirement.validate(true).is_err(){continue;}let atom=normalized(requirement);let key=digest("control.native-scoped-information-observation",&json!([atom,exact_scope]))?;let entry=conditions.entry(key).or_insert((atom,exact_scope.clone(),BTreeSet::new(),BTreeSet::new()));if requirement.negative{entry.3.insert(state.id.clone());}else{entry.2.insert(state.id.clone());}}}
 // Score sparse actual requirement incidence first. Materializing every
 // prospective outcome's complete branch set would be quadratic in large
 // portfolios. Only the selected question receives its full two-sided
 // exact original alternative partitions.
 let masses=states.iter().filter(|a|supported_branch(a)).map(|a|(a.id.as_str(),a.remaining.len()as u64)).collect::<BTreeMap<_,_>>();let completed=|set:&BTreeSet<String>|set.iter().filter(|id|masses.get(id.as_str())==Some(&1)).count()as u64;let mass=|set:&BTreeSet<String>|set.iter().map(|id|masses.get(id.as_str()).copied().unwrap_or(0)).fold(0u64,u64::saturating_add);
 let observation_count=conditions.len();let mut best=None::<(Atom,Value,BTreeSet<String>,BTreeSet<String>,[u64;5],Value)>;for(_, (atom,scope,pos,neg))in conditions{let yp=mass(&neg).saturating_add(pos.len()as u64).min(original_mass);let np=mass(&pos).saturating_add(neg.len()as u64).min(original_mass);let (learned,history)=utility(&atom,experience);let score=[yp.min(np),pos.len().min(neg.len())as u64,yp.max(np),completed(&pos).max(completed(&neg)),learned];if best.as_ref().is_none_or(|(a,s,_,_,old,_)|score>*old||score==*old&&(atom.key(),scope.to_string())<(a.key(),s.to_string())){best=Some((atom,scope,pos,neg,score,history));}}
 let Some((atom,mut scope,pos,neg,score,history))=best else{return Ok(None);};let positive=prospective(states,&pos,&neg,true);let negative=prospective(states,&pos,&neg,false);let constrained=pos.union(&neg).cloned().collect::<BTreeSet<_>>();let unconstrained=states.iter().filter(|a|supported_branch(a)&&!constrained.contains(&a.id)).map(|a|a.id.clone()).collect();let bindings=constrained.iter().filter_map(|id|index.get(id.as_str())).map(|r|r.scope["queryBindings"].clone()).collect::<Vec<_>>();scope["queryBindings"]=if bindings.first().is_some_and(|first|first.is_object()&&bindings.iter().all(|v|v==first)){bindings[0].clone()}else{json!({})};scope["actualOriginalQueryBindingAlternatives"]=json!(bindings);let total=rows.len();Ok(Some(Candidate{atom,scope,requiring_positive:pos,requiring_negative:neg,unconstrained,positive,negative,score,historical_utility:history,dominated,total,observation_count}))
}
impl Candidate{pub(super) fn receipt(&self)->Value{json!({"schema":"asterion.control.native-information-observation-policy/1","candidateObservation":self.atom,"candidateObservationScope":self.scope,"actualAlternativesRequiringPositiveObservation":self.requiring_positive,"actualAlternativesRequiringExplicitOppositeObservation":self.requiring_negative,"actualAlternativesUnconstrainedByEitherObservation":self.unconstrained,"actualConditionalPositiveOutcome":self.positive,"actualConditionalNegativeOutcome":self.negative,"actualDistinctOriginalLogicalAlternatives":self.total,"actualDistinctCandidateObservations":self.observation_count,"actualInformationProgressOrdering":self.score,"actualRetainedIndependentInquiryUtility":self.historical_utility,"actualDominatedLogicalAlternativesRetainedNotCountedIndependently":self.dominated,"actualMissingConditionsNotImplicitlyFalse":true,"actualNoProbabilityOfUnobservedOutcomeInvented":true,"actualExplanationCompletionNotWorldTruth":true,"externalEffectsAuthorized":false})}}
/// The common executive uses the same policy for evidence acquisition even
/// when the original fit/abduction question is not an ordinary dialogue.
pub(super) fn plan(s:&Interaction,explanations:&Value)->Result<Option<Value>,String>{let rows=alternatives(explanations,s.time)?;let states=initial(&rows);let experience=&s.discourse[super::FIELD]["actualIndependentInquiryExperience"];Ok(choose(&rows,&states,s.time,experience)?.map(|c|c.receipt()))}
