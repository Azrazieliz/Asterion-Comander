//! One conditional dependency account is a jointly scoped proof problem.
//! An unfamiliar process can introduce participants at any of its stages;
//! the same participant must remain bound in all conditions of that rule
//! invocation, while different invocations have independent local variables.
//! No inverse inference, missing detection or assumed leaf is a source fact.
use super::*;
use crate::cognition::semantic::{substitute,variables};
use std::collections::VecDeque;

#[derive(Clone,Serialize)]
struct Requirement{atom:Atom,ancestors:Vec<Atom>}
#[derive(Clone,Serialize)]
struct Step{rule:String,goal:Atom,renaming:Bindings}
#[derive(Clone,Serialize)]
struct Account{pending:Vec<Requirement>,leaves:Vec<Atom>,steps:Vec<Step>,bindings:Bindings,rule_ids:BTreeSet<String>,reserved:BTreeSet<String>}

fn names(a:&Atom)->BTreeSet<String>{a.arguments.iter().flat_map(variables).collect()}
fn renamed(rule:&Rule,account:&mut Account)->Result<Bindings,String>{
 let vars=rule.premises.iter().chain(std::iter::once(&rule.conclusion)).flat_map(names).collect::<BTreeSet<_>>();account.reserved.extend(vars.iter().cloned());
 let mut renaming=Bindings::new();let prefix=format!("source-dependency-invocation:{}:{}",account.steps.len(),fingerprint(&(&rule.id,&account.bindings)));
 for(name,i)in vars.into_iter().zip(0usize..){let mut k=format!("{prefix}:{i}");while !account.reserved.insert(k.clone()){k.push(':');}renaming.insert(name,json!({"var":k}));}Ok(renaming)
}
fn admitted(q:&mut VecDeque<(Account,u64)>,a:Account,bytes:&mut u64,memory:u64,work:u64)->Result<bool,String>{
 if q.len()as u64>=work{return Ok(false);}let cost=crate::cognition::engineering::resident_bytes(&json!(a))?.saturating_mul(2);if bytes.saturating_add(cost)>memory{return Ok(false);}*bytes+=cost;q.push_back((a,cost));Ok(true)
}
fn eligible(p:&ProofAtom,excluded:&BTreeSet<String>,target_bases:&BTreeSet<String>,target_refs:&BTreeSet<String>)->bool{!uses_rule(p,excluded)&&p.bases.is_disjoint(target_bases)&&p.source_refs.is_disjoint(target_refs)}
fn matching<'a>(a:&Atom,beliefs:&'a BTreeMap<String,Vec<ProofAtom>>,ids:&BTreeSet<String>,bases:&BTreeSet<String>,refs:&BTreeSet<String>,work:&mut u64,c:&AtomicBool)->Result<Option<Vec<&'a ProofAtom>>,String>{if a.validate(true).is_err(){return Ok(Some(vec![]));}let mut rows=Vec::new();for p in beliefs.get(&a.index_key()).into_iter().flatten(){stop(c)?;if *work==0{return Ok(None);}*work-=1;if p.atom==*a&&eligible(p,ids,bases,refs){rows.push(p);}}Ok(Some(rows))}

/// Replay the whole selected account at its final substitution. Recheck
/// every leaf against independent proof routes after all expansion rules
/// are known: a proof that depended on a rule later selected for this very
/// explanation cannot retrospectively become independent evidence.
fn receipt(scene:&Scene,a:&Account,rules:&BTreeMap<String,&Rule>,beliefs:&BTreeMap<String,Vec<ProofAtom>>,bases:&BTreeSet<String>,refs:&BTreeSet<String>,target:&Atom,work:&mut u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let mut steps=Vec::new();let mut support=Vec::new();let mut opposition=Vec::new();let mut missing=Vec::new();let mut unresolved=Vec::new();let mut required=BTreeMap::<String,Atom>::new();let mut conclusions=BTreeSet::<String>::new();let mut all_ground=true;
 for step in &a.steps{stop(c)?;if *work==0{return Ok(None);}*work-=1;let Some(rule)=rules.get(&step.rule)else{return Ok(None);};let goal=substitute_atom(&step.goal,&a.bindings)?;let mut original=Bindings::new();for(name,var)in &step.renaming{original.insert(name.clone(),substitute(var,&a.bindings)?);}
  if substitute_atom(&substitute_atom(&rule.conclusion,&step.renaming)?,&a.bindings)?!=goal{return Ok(None);}if goal==*target||!conclusions.insert(goal.key()){return Ok(None);}
  let premises=rule.premises.iter().map(|p|substitute_atom(&substitute_atom(p,&step.renaming)?,&a.bindings)).collect::<Result<Vec<_>,_>>()?;if premises.iter().any(|p|p==&goal||p==target){return Ok(None);}all_ground&=goal.validate(true).is_ok();steps.push(json!({"actualIndependentlyRetainedConditionalRule":rule,"actualConditionalRuleBindings":original,"actualFreshInvocationVariableScope":step.renaming,"actualGroundedDependencyConclusion":goal,"actualOriginalDependencyPremises":premises,"conditionalInferenceNotObservedCause":true}));
 }
 // Reject cycles revealed only after a later sibling bound variables. A
 // source-grounded inference can reuse a rule with different roles, but
 // cannot derive a proposition from itself via another selected stage.
 let mut edges=BTreeMap::<String,BTreeSet<String>>::new();for r in &steps{let Ok(head)=serde_json::from_value::<Atom>(r["actualGroundedDependencyConclusion"].clone())else{return Ok(None);};for p in r["actualOriginalDependencyPremises"].as_array().into_iter().flatten(){let Ok(p)=serde_json::from_value::<Atom>(p.clone())else{return Ok(None);};if conclusions.contains(&p.key()){edges.entry(head.key()).or_default().insert(p.key());}}}let mut degree=conclusions.iter().map(|k|(k.clone(),0usize)).collect::<BTreeMap<_,_>>();for v in edges.values(){for k in v{*degree.get_mut(k).unwrap()+=1;}}let mut ready=degree.iter().filter(|(_,v)|**v==0).map(|(k,_)|k.clone()).collect::<Vec<_>>();let mut order=Vec::new();while let Some(k)=ready.pop(){for n in edges.get(&k).into_iter().flatten(){let d=degree.get_mut(n).unwrap();*d-=1;if *d==0{ready.push(n.clone());}}order.push(k);}if order.len()!=conclusions.len(){return Ok(None);}order.reverse();let order=order.iter().map(|k|serde_json::from_str::<Atom>(k).map_err(|e|e.to_string())).collect::<Result<Vec<_>,_>>()?;
 for leaf in &a.leaves{let g=substitute_atom(leaf,&a.bindings)?;required.insert(g.key(),g);}
 let mut contradictory=BTreeSet::new();for p in required.values(){if required.contains_key(&p.opposite().key())||conclusions.contains(&p.opposite().key()){contradictory.insert(p.key());}}
 for k in &conclusions{let p=serde_json::from_str::<Atom>(k).map_err(|e|e.to_string())?;if conclusions.contains(&p.opposite().key()){contradictory.insert(k.clone());}if p.validate(true).is_ok(){let Some(no)=matching(&p.opposite(),beliefs,&a.rule_ids,bases,refs,work,c)?else{return Ok(None);};if !no.is_empty(){opposition.push(json!({"actualOpposedGroundedPrerequisite":p,"actualIndependentOpposingProofs":no.iter().map(|q|&q.proof).collect::<Vec<_>>() }));}}}
 for p in required.values(){stop(c)?;if *work==0{return Ok(None);}*work-=1;if p.validate(true).is_err(){unresolved.push(p.clone());continue;}
  let Some(yes)=matching(p,beliefs,&a.rule_ids,bases,refs,work,c)?else{return Ok(None);};let Some(no)=matching(&p.opposite(),beliefs,&a.rule_ids,bases,refs,work,c)?else{return Ok(None);};
  if !yes.is_empty(){support.push(json!({"actualPreviouslyEstablishedGroundedPrerequisite":p,"actualIndependentSupportingProofs":yes.iter().map(|q|&q.proof).collect::<Vec<_>>() }));}else if !conclusions.contains(&p.key()){missing.push(p.clone());}
  if !no.is_empty(){opposition.push(json!({"actualOpposedGroundedPrerequisite":p,"actualIndependentOpposingProofs":no.iter().map(|q|&q.proof).collect::<Vec<_>>() }));}
 }
 let source_occurrences=source_atoms_in(scene,&required.values().cloned().chain(order.iter().cloned()).collect::<Vec<_>>());let complete=all_ground&&unresolved.is_empty();Ok(Some(json!({"actualConditionalDependencyRuleSteps":steps,"actualLogicalPrerequisiteBeforeDependentStageOrder":order,"actualLogicalOrderNotObservedTemporalOrder":true,"actualIndependentlySupportedSourceOrKnowledgePrerequisites":support,"actualUnmetGroundedPrerequisiteConditions":missing,"actualUnresolvedNativeVariables":unresolved,"actualOpposingSourceOrKnowledgeEvidence":opposition,"actualMutuallyContradictoryConditionalRequirements":contradictory,"actualAllPrerequisitesRepresentedAsEvidenceOrExplicitCondition":complete,"actualJointScopedDependencyBinding":a.bindings,"actualBoundSourceOccurrenceIds":source_occurrences,"actualIndependentLeafProofsRecheckedAgainstAllSelectedRulesAndOriginalTargetEvidence":true,"actualConditionalAccountInternallyConsistent":contradictory.is_empty(),"actualActionOrPhysicalEffectEstablished":false})))
}

pub(super) fn search(scene:&Scene,required:&[Atom],target:&Atom,root:&Rule,heads:&BTreeMap<String,Vec<&Rule>>,beliefs:&BTreeMap<String,Vec<ProofAtom>>,bases:&BTreeSet<String>,refs:&BTreeSet<String>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<Value>,bool),String>{
 let rules=heads.values().flatten().map(|r|(r.id.clone(),*r)).collect::<BTreeMap<_,_>>();let reserved=required.iter().chain(std::iter::once(target)).flat_map(names).collect();let initial=Account{pending:required.iter().map(|a|Requirement{atom:a.clone(),ancestors:vec![target.clone()]}).collect(),leaves:vec![],steps:vec![],bindings:Bindings::new(),rule_ids:BTreeSet::from([root.id.clone()]),reserved};
 let mut queue=VecDeque::new();let mut resident=0u64;let mut total=0u64;let mut complete=admitted(&mut queue,initial,&mut resident,memory/2,*work)?;let mut seen=BTreeSet::new();let mut emitted=BTreeSet::new();let mut out=Vec::new();
 while let Some((mut a,cost))=queue.pop_front(){stop(c)?;resident=resident.saturating_sub(cost);if *work==0{complete=false;break;}*work-=1;if !seen.insert(fingerprint(&a)){continue;}
  if a.pending.is_empty(){let Some(r)=receipt(scene,&a,&rules,beliefs,bases,refs,target,work,c)?else{if *work==0{complete=false;}continue;};let key=fingerprint(&r);if !emitted.insert(key){continue;}let size=crate::cognition::engineering::resident_bytes(&r)?.saturating_mul(2);if total.saturating_add(size)>memory/2{complete=false;continue;}total+=size;out.push(r);continue;}
  // Select an already ground or independently constrainable condition
  // first, but keep the precise remaining variables for later siblings.
  let mut best=None;for(i,p)in a.pending.iter().enumerate(){let g=substitute_atom(&p.atom,&a.bindings)?;let count=beliefs.get(&g.index_key()).map_or(0,Vec::len).saturating_add(beliefs.get(&g.opposite().index_key()).map_or(0,Vec::len));let rank=(usize::from(g.validate(true).is_err()),usize::from(count==0),count);if best.as_ref().is_none_or(|(_,old)|rank<*old){best=Some((i,rank));}}
  let req=a.pending.swap_remove(best.unwrap().0);let g=substitute_atom(&req.atom,&a.bindings)?;let ancestors=req.ancestors.iter().map(|p|substitute_atom(p,&a.bindings)).collect::<Result<Vec<_>,_>>()?;
  if g==*target||ancestors.contains(&g){continue;}
  // A leaf is a condition, not an asserted fact. Evidence of either sign
  // may constrain its roles; supporting versus contrary proof is later
  // determined independently using the final whole-account substitution.
  let mut leaf=a.clone();leaf.leaves.push(req.atom.clone());let grounded=g.validate(true).is_ok();let mut branch_keys=BTreeSet::from([fingerprint(&a.bindings)]);
  if !grounded{for pattern in [g.clone(),g.opposite()]{for p in beliefs.get(&pattern.index_key()).into_iter().flatten(){stop(c)?;if *work==0{complete=false;break;}*work-=1;if !eligible(p,&a.rule_ids,bases,refs){continue;}let mut candidate=leaf.clone();if !unify_atom(&pattern,&p.atom,&mut candidate.bindings)?||!branch_keys.insert(fingerprint(&candidate.bindings)){continue;}if !admitted(&mut queue,candidate,&mut resident,memory/2,*work)?{complete=false;}}}}
  if !admitted(&mut queue,leaf,&mut resident,memory/2,*work)?{complete=false;}
  for rule in heads.get(&g.index_key()).into_iter().flatten(){stop(c)?;if *work==0{complete=false;break;}*work-=1;
   let mut b=a.clone();let rename=renamed(rule,&mut b)?;let head=substitute_atom(&rule.conclusion,&rename)?;if !unify_atom(&head,&g,&mut b.bindings)?{continue;}let bound=substitute_atom(&g,&b.bindings)?;let earlier=ancestors.iter().map(|p|substitute_atom(p,&b.bindings)).collect::<Result<Vec<_>,_>>()?;if earlier.contains(&bound){continue;}
   let mut path=req.ancestors.clone();path.push(req.atom.clone());for p in &rule.premises{b.pending.push(Requirement{atom:substitute_atom(p,&rename)?,ancestors:path.clone()});}
   b.steps.push(Step{rule:rule.id.clone(),goal:req.atom.clone(),renaming:rename});b.rule_ids.insert(rule.id.clone());if !admitted(&mut queue,b,&mut resident,memory/2,*work)?{complete=false;}
  }
 }
 out.sort_by_key(|r|(r["actualConditionalAccountInternallyConsistent"]!=true,r["actualUnresolvedNativeVariables"].as_array().map_or(0,Vec::len),r["actualOpposingSourceOrKnowledgeEvidence"].as_array().map_or(0,Vec::len),r["actualUnmetGroundedPrerequisiteConditions"].as_array().map_or(0,Vec::len),r["actualConditionalDependencyRuleSteps"].as_array().map_or(0,Vec::len)));Ok((out,complete))
}
