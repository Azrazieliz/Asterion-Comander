//! Shared value-free native conditional formula representation and signed
//! evaluator. The local observed relation input is distinct from the withheld
//! independent outcome and from the retained model's historical evidence.
//! Multiple sufficient branches never become multiple standalone certificates.
use super::{Atom,Bindings,Fact,Interval,Rule,Epistemic,substitute_atom,unify_atom,variables,validate_rule};
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::{AtomicBool,Ordering};
pub(in crate::cognition) const SCHEMA:&str="asterion.control.native-source-conditional-formula/1";
pub(in crate::cognition) const OP:&str="source-grounded-disjunction-of-conjunctions";
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|c|c.is_ascii_hexdigit())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
#[derive(Clone)]pub(in crate::cognition) struct Formula{pub clauses:Vec<Vec<Atom>>,pub conclusion:Atom,pub sources:Vec<String>}
#[derive(Clone,Copy,PartialEq,Eq)]pub(in crate::cognition) enum Prediction{Known(bool),Unknown,Deferred}
pub(in crate::cognition) struct Evaluation{pub prediction:Prediction,pub work:u64,pub proof:Value,pub validity:Vec<Interval>,pub supporting_indices:BTreeSet<usize>,pub opposing_indices:BTreeSet<usize>,pub missing:Vec<Atom>}
impl Formula{
 pub(in crate::cognition) fn decode(v:&Value)->Option<Self>{
  if v["schema"]!=SCHEMA||v["operator"]!=OP||v["epistemic"]!="hypothesis"||v["externalEffectsAuthorized"]!=false||v["actualUnobservedConditionNotFalse"]!=true{return None;}
  let clauses:Vec<Vec<Atom>>=serde_json::from_value(v["alternativePremiseConjunctions"].clone()).ok()?;let conclusion:Atom=serde_json::from_value(v["conclusion"].clone()).ok()?;let sources:Vec<String>=serde_json::from_value(v["sources"].clone()).ok()?;
  if clauses.len()<2||conclusion.validate(false).is_err()||conclusion.negative||sources.is_empty()||sources.iter().any(String::is_empty)||sources.iter().collect::<BTreeSet<_>>().len()!=sources.len(){return None;}
  let roles=conclusion.arguments.iter().flat_map(variables).collect::<BTreeSet<_>>();let mut normalized=clauses.clone();for clause in &mut normalized{if clause.is_empty()||clause.iter().any(|a|a.validate(false).is_err()||a.arguments.iter().flat_map(variables).any(|p|!roles.contains(&p))||a==&conclusion||a==&conclusion.opposite()||clause.contains(&a.opposite())){return None;}clause.sort_by_key(Atom::key);clause.dedup();let rule=Rule{id:hash(&json!([clause,conclusion])),premises:clause.clone(),conclusion:conclusion.clone(),sources:sources.clone(),epistemic:Epistemic::Hypothesis};if validate_rule(&rule).is_err(){return None;}}
  normalized.sort_by_key(|r|r.iter().map(Atom::key).collect::<Vec<_>>());normalized.dedup();if normalized!=clauses{return None;}Some(Self{clauses,conclusion,sources})
 }
 pub(in crate::cognition) fn wire(&self)->Value{json!({"schema":SCHEMA,"operator":OP,"alternativePremiseConjunctions":self.clauses,"conclusion":self.conclusion,"sources":self.sources,"epistemic":"hypothesis","actualUnobservedConditionNotFalse":true,"externalEffectsAuthorized":false})}
 pub(in crate::cognition) fn artifact(&self)->String{hash(&json!([SCHEMA,OP,self.clauses,self.conclusion]))}
}
/// Accept the exact ordinary source-qualified whole-formula witness only.
/// Reconstruct both fit and independent held comparison inventory; no
/// historical value, memory relevance or source self-label qualifies it.
pub(in crate::cognition) fn qualified_witness(w:&Value)->Option<Formula>{
 if w["kind"]!="native-ordinary-source-conditional-concept"||w["epistemicState"]!="independently-observed-source-bound-dialogue-rule"||w["independentQualificationEstablished"]!=true||w["externalEffectsAuthorized"]!=false||w["historicalValuesRetained"]!=false{return None;}
 let mut body=w.clone();let seal=body.as_object_mut()?.remove("witnessDigest")?;if seal!=hash(&body)||w["familyDigest"]!=hash(&w["typedFamily"]){return None;}
 let e=&w["originalEvidenceReceipt"];if !e["conditionalCandidateRule"].is_null()||e["actualExactOriginalConditionalFormulaReplayMatched"]!=true||e["actualOrdinaryScopedHistoryOnly"]!=true||e["actualSourceOutcomeNotCandidateSelfReport"]!=true||e["actualCurrentContextRequiresFreshBindingAndProof"]!=true||e["actualObservedHeldPositiveAndNegativeOutcomes"]!=true||e["actualOwnedProgramIndependentlyQualified"]!=false||e["conditionalMechanismNotSemanticTruth"]!=true||e["actualIndependentExternalEffectEstablished"]!=false{return None;}
 let formula=Formula::decode(&e["conditionalCandidateFormula"])?;if w["artifactIdentity"]!=formula.artifact(){return None;}
 let roots=strings(&w["sourceDependencies"]);let original=strings(&e["originalSourceDependencies"]);if original.is_empty()||!original.is_subset(&roots)||formula.sources.iter().cloned().collect::<BTreeSet<_>>()!=original{return None;}
 let fit=strings(&e["constructionContentPins"]);let held=strings(&e["independentHeldContentPins"]);let content=fit.union(&held).cloned().collect::<BTreeSet<_>>();if fit.is_empty()||held.is_empty()||!fit.is_disjoint(&held)||content!=strings(&w["originalEvidenceContentPins"])||!content.iter().all(|p|hex(p)){return None;}
 let fi=strings(&e["originalFitInputRelationPins"]);let hi=strings(&e["originalIndependentHeldInputRelationPins"]);if fi.is_empty()||hi.is_empty()||!fi.is_disjoint(&hi){return None;}
 let basis=e["actualExactOrdinaryConceptBasis"].as_str().filter(|v|hex(v))?;let a=e["actualOriginalNativeFitCaseComparisons"].as_array()?;let b=e["actualOriginalNativeHeldCaseComparisons"].as_array()?;
 if e["actualComparisonDigest"]!=hash(&json!([basis,a,b]))||e["actualOriginalSourceIdentitiesDigest"]!=hash(&e["actualOriginalSourceIdentities"]){return None;}
 let ids=e["actualOriginalSourceIdentities"].as_array()?;let mut seen=BTreeSet::new();for row in ids{let root=row["sourceRoot"].as_str()?;let pin=row["sourceSha256"].as_str()?;let scope=row["sourceScopeDigest"].as_str()?;let partition=match row["partition"].as_str()?{"fit"=>&fit,"held"=>&held,_=>return None};if !original.contains(root)||!seen.insert(root.to_owned())||!partition.contains(pin)||!partition.contains(scope)||!strings(&row["originalIndependentWitnessSha256s"]).is_subset(partition){return None;}}if seen!=original{return None;}
 for (rows,inputs,partition,source_content)in [(a,&fi,"fit",&fit),(b,&hi,"held",&held)]{
  let original_roots=ids.iter().filter(|v|v["partition"]==partition).filter_map(|v|v["sourceRoot"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();let actual=rows.iter().filter_map(|v|v["actualOriginalInputRelationDigest"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();if actual!=*inputs||!rows.iter().any(|v|v["actualOriginalObservedOutcomePolarity"]==true)||!rows.iter().any(|v|v["actualOriginalObservedOutcomePolarity"]==false){return None;}
  for row in rows{let case=&row["actualExactIndependentRelationalCase"];let actual_case=if partition=="held"{super::relational_context_identity::verified_case_pin(case,&fit,&held).is_some()}else{super::relational_context_identity::verified_case_pin(case,&held,&fit).is_some()};
   // Existing fit cases have original source pins, not an independent
   // gain relative to themselves. The held cases must pass full
   // source-disjoint comparison validation.
   if !actual_case||row["actualPredictionMatched"]!=true||row["actualOriginalOutcomeWasExcludedFromInputs"]!=true||!row["actualOriginalObservedOutcomePolarity"].is_boolean()||row["actualFrozenCandidatePrediction"]!=row["actualOriginalObservedOutcomePolarity"]||case["body"]["canonicalOriginalFactRelationDigest"]!=row["exactOriginalInputRelationDigest"]||case["body"]["actualObservedCompleteOutcomeDigest"]!=hash(&row["actualOriginalObservedOutcomePolarity"])||!strings(&case["body"]["originalIndependentSourceContentPins"]).is_subset(source_content)||strings(&row["actualOriginalSourceRoots"]).is_empty()||!strings(&row["actualOriginalSourceRoots"]).is_subset(&original_roots){return None;}
  }
 }Some(formula)
}
fn empty(prediction:Prediction,work:u64)->Evaluation{Evaluation{prediction,work,proof:Value::Null,validity:vec![],supporting_indices:BTreeSet::new(),opposing_indices:BTreeSet::new(),missing:vec![]}}
fn join_windows(prior:&[Interval],rows:&[usize],validity:&[Interval],remaining:&mut u64,c:&AtomicBool)->Option<Vec<Interval>>{
 let mut next=vec![];for a in prior{for i in rows{if *remaining==0||c.load(Ordering::Acquire){return None;}*remaining-=1;if let Some(intersection)=a.intersect(&validity[*i]){if !next.contains(&intersection){next.push(intersection);}}}}Some(next)
}
/// Evaluate positive and explicit opposite conditions at their exact retained
/// validity scope. All premises of one sufficient branch must coexist;
/// explicit negative requires one opposing condition in every alternative
/// with a shared validity interval. Conflict never becomes negative proof.
pub(in crate::cognition) fn evaluate(clauses:&[Vec<Atom>],head:&Atom,query:&Atom,facts:&[Atom],validity:Option<&[Interval]>,time:Option<i64>,maximum:u64,c:&AtomicBool)->Result<Evaluation,String>{
 let mut remaining=maximum;let mut binding=Bindings::new();if query.validate(true).is_err()||!unify_atom(head,query,&mut binding)?{return Ok(empty(Prediction::Unknown,0));}
 if validity.is_some_and(|v|v.len()!=facts.len()){return Err("E_INTEGRITY: formula source validity inventory".into());}let default;if let Some(v)=validity{default=v.to_vec();}else{default=vec![Interval::default();facts.len()];}let validity=&default;
 let mut index=BTreeMap::<String,Vec<usize>>::new();for(i,atom)in facts.iter().enumerate(){if remaining==0||c.load(Ordering::Acquire){return Ok(empty(Prediction::Deferred,maximum-remaining));}remaining-=1;if validity[i].contains(time)&&atom.validate(true).is_ok()&&atom!=query&&atom!=&query.opposite(){index.entry(atom.key()).or_default().push(i);}}
 let mut positive_windows=vec![];let mut negative_windows=vec![Interval::default()];let mut matched_indices=BTreeSet::new();let mut opposed_indices=BTreeSet::new();let mut all_missing=BTreeMap::<String,Atom>::new();let mut branch_proofs=vec![];
 for (ordinal,clause)in clauses.iter().enumerate(){let mut windows=vec![Interval::default()];let mut contrary=vec![];let mut support=BTreeSet::new();let mut branch_missing=vec![];let mut rows=vec![];let mut all_present=true;
  for atom in clause{if remaining==0||c.load(Ordering::Acquire){return Ok(empty(Prediction::Deferred,maximum-remaining));}remaining-=1;let ground=substitute_atom(atom,&binding)?;if ground.validate(true).is_err(){all_present=false;branch_missing.push(ground.clone());rows.push(json!({"actualGroundCondition":ground,"state":"unbound"}));continue;}
   let yes=index.get(&ground.key()).cloned().unwrap_or_default();let no=index.get(&ground.opposite().key()).cloned().unwrap_or_default();
   if !yes.is_empty()&&no.is_empty(){support.extend(yes.iter().copied());let Some(next)=join_windows(&windows,&yes,validity,&mut remaining,c)else{return Ok(empty(Prediction::Deferred,maximum-remaining));};windows=next;rows.push(json!({"actualGroundCondition":ground,"state":"supported","actualOriginalInputFactIndices":yes}));}
   else if !no.is_empty()&&yes.is_empty(){all_present=false;contrary.extend(no.iter().copied());rows.push(json!({"actualGroundCondition":ground,"state":"explicitly-opposed","actualOriginalInputFactIndices":no}));}
   else{all_present=false;branch_missing.push(ground.clone());rows.push(json!({"actualGroundCondition":ground,"state":if yes.is_empty(){"unknown"}else{"conflicted"},"actualSupportingInputFactIndices":yes,"actualOpposingInputFactIndices":no}));}
  }
  let positive=all_present&&!clause.is_empty()&&!windows.is_empty();if positive{for window in &windows{if !positive_windows.contains(window){positive_windows.push(window.clone());}}matched_indices.extend(support.iter().copied());}
  let explicit_opposed=!contrary.is_empty();if explicit_opposed{let Some(next)=join_windows(&negative_windows,&contrary,validity,&mut remaining,c)else{return Ok(empty(Prediction::Deferred,maximum-remaining));};negative_windows=next;opposed_indices.extend(contrary.iter().copied());}else{negative_windows.clear();}
  for a in &branch_missing{all_missing.entry(a.key()).or_insert_with(||a.clone());}
  branch_proofs.push(json!({"actualAlternativeOrdinal":ordinal,"actualExactNativeConditions":rows,"actualSufficientConditionProven":positive,"actualBranchExplicitlyOpposed":explicit_opposed,"actualCommonPositiveValidity":if positive{windows}else{vec![]},"actualExplicitOpposingFactIndices":contrary}));
 }
 let prediction=if !positive_windows.is_empty(){Prediction::Known(true)}else if !negative_windows.is_empty()&&!clauses.is_empty(){Prediction::Known(false)}else{Prediction::Unknown};
 let proof=json!({"actualGroundConditionalConclusion":query,"actualAlternativeClauseProofs":branch_proofs,"actualCurrentSignedConditionalPrediction":match prediction{Prediction::Known(v)=>json!(v),_=>Value::Null},"actualCurrentOriginalOutcomeWithheld":true,"actualAbsenceNotFalse":true,"actualNoWorldTruthEstablished":true,"externalEffectsAuthorized":false});
 Ok(Evaluation{prediction,work:maximum-remaining,proof,validity:if prediction==Prediction::Known(true){positive_windows}else if prediction==Prediction::Known(false){negative_windows}else{vec![]},supporting_indices:matched_indices,opposing_indices:opposed_indices,missing:all_missing.into_values().collect()})
}
/// Enumerate possible current grounded conclusions from actual premise role
/// bindings, not a remembered source entity catalogue. This is retrieval;
/// callers still evaluate the complete formula on each candidate.
pub(in crate::cognition) fn ground_queries(formula:&Formula,target:&Atom,facts:&[Atom],work:&mut u64,c:&AtomicBool)->Result<Vec<Atom>,String>{
 let mut initial=Bindings::new();if !unify_atom(&formula.conclusion,target,&mut initial)?{return Ok(vec![]);}if target.validate(true).is_ok(){return Ok(vec![target.clone()]);}
 let mut output=BTreeMap::<String,Atom>::new();for clause in &formula.clauses{let mut partial=vec![initial.clone()];for p in clause{let mut next=vec![];for b in partial{for fact in facts{if *work==0||c.load(Ordering::Acquire){return Ok(vec![]);}*work-=1;let mut current=b.clone();let mut matches=unify_atom(p,fact,&mut current)?;if !matches{current=b.clone();matches=unify_atom(&p.opposite(),fact,&mut current)?;}if matches{let b=current;let candidate=substitute_atom(target,&b)?;if candidate.validate(true).is_ok(){output.insert(candidate.key(),candidate);}else{next.push(b);}}}}if next.is_empty(){break;}partial=next;}}
 Ok(output.into_values().collect())
}
pub(in crate::cognition) fn evaluate_facts(formula:&Formula,query:&Atom,facts:&[&Fact],time:Option<i64>,work:u64,c:&AtomicBool)->Result<Evaluation,String>{let atoms=facts.iter().map(|f|f.atom.clone()).collect::<Vec<_>>();let intervals=facts.iter().map(|f|f.valid.clone()).collect::<Vec<_>>();evaluate(&formula.clauses,&formula.conclusion,query,&atoms,Some(&intervals),time,work,c)}
