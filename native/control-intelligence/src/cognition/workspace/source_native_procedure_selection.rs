//! Schedule independently retained source procedures for an actual accepted
//! unresolved query/goal. Current source premise compatibility and prior
//! measured scope are evidence for *search order*, not answers. Incompatible
//! or unexamined alternatives remain available to native composition.
use super::super::*;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn leaves(term:&Value)->usize{if semantic::variable(term).is_some(){return 1;}match term{Value::Array(a)if !a.is_empty()=>a.iter().map(leaves).sum(),Value::Object(o)if !o.is_empty()=>o.values().map(leaves).sum(),_=>1}}
fn role_extent(a:&Atom)->usize{a.arguments.iter().map(leaves).sum()}
fn potential(a:&Atom,b:&Atom)->bool{a.negative==b.negative&&(a.arguments.len()==b.arguments.len()||role_extent(a)==role_extent(b))}
/// Source-independent input evidence for ranking; remove every root which
/// records the actual requested outcome, never compare its polarity/value.
fn input_scope<'a>(facts:&[&'a Fact],queries:&[Atom],work:u64,c:&AtomicBool)->(Vec<&'a Fact>,u64,bool){
 let mut outcome_roots=BTreeSet::new();let mut used=0;for f in facts{for q in queries{
  if used>=work||c.load(Ordering::Acquire){return(vec![],used,false);}used+=1;
  if semantic::unify_atom(q,&f.atom,&mut Bindings::new()).unwrap_or(false)||semantic::unify_atom(&q.opposite(),&f.atom,&mut Bindings::new()).unwrap_or(false){outcome_roots.extend(f.sources.iter().cloned());break;}
 }}
 (facts.iter().copied().filter(|f|!f.sources.iter().any(|r|outcome_roots.contains(r))).collect(),used,true)
}
pub(super) fn rank(witnesses:Vec<Value>,queries:&[Atom],facts:&[Fact],exact:&BTreeMap<String,Value>,time:Option<i64>,live:&BTreeSet<String>,live_pins:&BTreeMap<String,BTreeSet<String>>,counter:&BTreeSet<String>,ledger:&Value,pending_mechanisms:&BTreeSet<String>,work:u64,c:&AtomicBool)->(VecDeque<(String,Value)>,Value,u64){
 let current=facts.iter().filter(|f|f.valid.contains(time)&&(matches!(f.epistemic,Epistemic::Observed|Epistemic::Trusted)||exact.contains_key(&f.id))&&f.atom.validate(true).is_ok()&&!f.sources.is_empty()&&!f.sources.iter().any(|r|r.starts_with("reviewed-")&&!live.contains(r))).collect::<Vec<_>>();
 let(current,mut used,input_scope_complete)=input_scope(&current,queries,work,c);let mut candidates=Vec::new();let mut seen=BTreeSet::<String>::new();
 for w in witnesses{
  let Some(wid)=w["witnessDigest"].as_str().map(str::to_owned)else{continue;};if !seen.insert(wid.clone()){continue;}
  let Some(id)=w["originalEvidenceReceipt"]["actualAbstractExplanationGraphIdentity"].as_str().or_else(||w["artifactIdentity"].as_str()).map(str::to_owned)else{continue;};let e=&w["originalEvidenceReceipt"];
  let old_roots=strings(&e["originalSourceDependencies"]).union(&strings(&w["sourceDependencies"])).cloned().collect::<BTreeSet<_>>();let old_content=strings(&w["originalEvidenceContentPins"]);
  let rule=serde_json::from_value::<Rule>(e["conditionalCandidateRule"].clone()).ok().filter(|r|r.epistemic==Epistemic::Hypothesis);let formula=semantic::conditional_formula::Formula::decode(&e["conditionalCandidateFormula"]);
  let(dominated,contradicted)=crate::cognition::experience_kernel::selective_competence::priority(ledger,w["artifactIdentity"].as_str().unwrap_or(""));
  let known_counter=counter.contains(&id)||counter.contains(w["artifactIdentity"].as_str().unwrap_or(""))||contradicted;
  let mut exact_targets=0usize;let mut typed_targets=0usize;let mut exact_roles=BTreeSet::new();let mut typed_roles=BTreeSet::new();let mut input_witnesses=BTreeSet::new();let mut complete=input_scope_complete;
  if let Some(head)=rule.as_ref().map(|r|&r.conclusion).or_else(||formula.as_ref().map(|f|&f.conclusion)){
   for query in queries{if potential(head,query){typed_targets+=1;}if head.predicate==query.predicate&&head.negative==query.negative&&head.arguments.len()==query.arguments.len(){exact_targets+=1;}}
   let premises=rule.as_ref().map(|r|r.premises.iter().collect::<Vec<_>>()).unwrap_or_else(||formula.as_ref().into_iter().flat_map(|f|f.clauses.iter().flatten()).collect());
   'roles:for premise in premises{for f in &current{
    if c.load(Ordering::Acquire)||used>=work{complete=false;break 'roles;}used+=1;
    if f.sources.iter().any(|r|old_roots.contains(r)||live_pins.get(r).is_some_and(|p|!p.is_disjoint(&old_content))){continue;}
    if !potential(premise,&f.atom){continue;}
    typed_roles.insert(premise.index_key());if premise.predicate==f.atom.predicate&&premise.arguments.len()==f.atom.arguments.len()&&semantic::unify_atom(premise,&f.atom,&mut Bindings::new()).unwrap_or(false){exact_roles.insert(premise.index_key());input_witnesses.insert(f.id.clone());}
   }}
  }
  let recurrent=e["actualIndependentRecurrentBehaviorQualified"]==true;
  let independent=e["actualSupportingConditionalCount"].as_u64().unwrap_or(0).saturating_add(e["actualOwnedProgramIndependentComparisonCount"].as_u64().unwrap_or(0));
  let fit_sources=strings(&e["constructionContentPins"]);let held_sources=strings(&e["independentHeldContentPins"]);let actual_independent_scope=!fit_sources.is_empty()&&!held_sources.is_empty()&&fit_sources.is_disjoint(&held_sources);
  let has_pending=pending_mechanisms.contains(&hash(e));
  // Combine trailing deterministic IDs as one tuple component; the
  // ordering keeps an admitted current unfinished proof ahead of a
  // similar yet unstarted alternative while retaining every candidate.
  let rank=(typed_targets==0,known_counter,!has_pending,std::cmp::Reverse(exact_targets),std::cmp::Reverse(exact_roles.len()),std::cmp::Reverse(typed_roles.len()),!actual_independent_scope,dominated,!recurrent,std::cmp::Reverse(independent),!complete,(id.clone(),wid.clone()));
  let report=json!({"actualRetainedMechanismWitnessDigest":wid,"actualSourceProcedureArtifactIdentity":id,"actualWholeFormulaAlternativeRankingOnly":formula.is_some(),"actualExactCurrentDesiredRelationRoleCount":exact_targets,"actualPotentialCurrentDesiredRoleCount":typed_targets,"actualExactCurrentOriginalPremiseRoleCount":exact_roles.len(),"actualPotentialCurrentInputRoleCount":typed_roles.len(),"actualCurrentExactSourcePremiseFactWitnessIds":input_witnesses,"actualPreviousIndependentScopeEstablished":actual_independent_scope,"actualPreviousIndependentlyQualifiedRecurrentBehavior":recurrent,"actualExactCurrentSourceProofContinuationAvailable":has_pending,"actualPreviousMeasuredCounterevidenceRequiresScopeReview":known_counter,"actualPreviouslyDominatedOnRecordedScope":dominated,"actualCurrentRoleProbeCompleteWithinGrant":complete,"actualCurrentOutcomeLabelsConsulted":false,"actualCurrentConclusionEstablished":false});
  candidates.push((rank,id,w,report));
 }
 candidates.sort_by(|a,b|a.0.cmp(&b.0));
 // Fair across actual mechanism identities: one independently sourced
 // witness per candidate first, then competing source scopes. This avoids
 // a prolific source crowding every unfamiliar architecture out.
 let mut first=Vec::new();let mut rest=Vec::new();let mut artifacts=BTreeSet::new();for row in candidates{if artifacts.insert(row.1.clone()){first.push(row);}else{rest.push(row);}}first.extend(rest);
 let report=json!({"schema":"asterion.control.current-native-source-procedure-selection/1","actualOriginalQueryStructureDigest":hash(&json!(queries)),"actualCurrentSourceSeparatedInputCount":current.len(),"actualOutcomeSourceExclusionCompleteWithinGrant":input_scope_complete,"actualRankedMechanismAlternatives":first.iter().map(|x|&x.3).collect::<Vec<_>>(),"actualOriginalPremiseProbeWork":used,"actualOutcomeLabelsConsulted":false,"actualCurrentWorldTruthEstablished":false,"externalEffectsAuthorized":false});
 (first.into_iter().map(|(_,id,w,_)|(id,w)).collect(),report,used)
}
