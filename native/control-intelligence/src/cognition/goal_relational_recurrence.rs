//! Reuse a source-qualified conditional rule as a repeated computation only
//! when its own observed relation interface has a recurrent dependency.
//! The normal fit/independent evaluator decides whether repeated closure
//! or one-step behavior actually explains the new source cases. No rule
//! creates a current world fact and no fixed iteration count is assumed.
use crate::cognition::{engineering,semantic};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
type R<T>=Result<T,String>;
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn constant(value:Value)->Value{json!({"op":"const","value":value})}
fn var(name:&str)->Value{json!({"op":"var","name":name})}
fn get(value:Value,key:&str)->Value{json!({"op":"get","value":value,"path":format!("/{key}")})}
fn len(value:Value)->Value{json!({"op":"length","value":value})}
fn integer(operator:&str,a:Value,b:Value)->Value{json!({"op":"integer","operator":operator,"args":[a,b]})}
fn compare(operator:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":operator,"args":[a,b]})}
fn letv(name:&str,value:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":name,"value":value}],"body":body})}
fn fold(collection:Value,initial:Value,item:&str,acc:&str,body:Value)->Value{json!({"op":"fold","value":collection,"initial":initial,"itemName":item,"indexName":format!("source_recurrence_{item}_index"),"accumulatorName":acc,"body":body})}
fn exact(a:Value,b:Value)->Value{get(json!({"op":"match","value":{"op":"array","items":[a,b]},"pattern":[{"$var":"source_recurrence_exact_atom"},{"$var":"source_recurrence_exact_atom"}]}),"matched")}
fn append_unique(collection:Value,item:Value)->Value{
 let exists=fold(collection.clone(),constant(json!(false)),"source_prior_atom","source_atom_present",json!({"op":"or","items":[var("source_atom_present"),exact(var("source_prior_atom"),item.clone())]}));
 json!({"op":"if","condition":exists,"then":collection,"else":{"op":"concat","args":[collection,{"op":"array","items":[item]}]}})
}
fn call(name:&str,facts:Value,query:Value)->Value{json!({"op":"call","name":name,"args":[{"op":"record","fields":{"facts":facts,"query":query}}]})}
/// A head variable must exist as a whole original premise argument, and
/// fixed head constants must be scalar. Consequently repeated rule
/// execution cannot invent an unbounded nested constructor domain. The
/// active-domain cardinality bound below is a proof, not a heuristic.
pub(super) fn finite_recurrent_basis(rule:&semantic::Rule)->Option<Value>{
 if semantic::validate_rule(rule).is_err(){return None;}
 let recurrent=rule.premises.iter().enumerate().filter(|(_,a)|a.index_key()==rule.conclusion.index_key()).map(|(i,_)|i).collect::<Vec<_>>();
 if recurrent.is_empty(){return None;}
 let domain=rule.premises.iter().flat_map(|a|a.arguments.iter().filter_map(semantic::variable)).collect::<BTreeSet<_>>();
 let mut constants=0usize;for term in &rule.conclusion.arguments{
  if let Some(v)=semantic::variable(term){if !domain.contains(v){return None;}}
  else if term.is_array()||term.is_object(){return None;}else{constants+=1;}
 }
 // A recurrent clause with no non-recurrent premise may still genuinely
 // transform existing source facts by identity/permutation. Only actual
 // independent current fit/held outcomes can qualify that behavior.
 Some(json!({"schema":"asterion.control.source-finite-relational-recurrence-basis/1","actualOriginalSignedRecurrentPremisePositions":recurrent,"actualOriginalOutputArity":rule.conclusion.arguments.len(),"actualFixedScalarHeadConstantCount":constants,"actualEveryHeadVariableRangeRestrictedToWholePremiseArgument":true,"actualDynamicActiveDomainBoundDerivedFromSourceInput":true,"actualOwnedRuleTopologyDigest":hash(&json!([rule.premises,rule.conclusion])),"actualRecursiveBehaviorNotPreviouslyQualified":true,"externalEffectsAuthorized":false}))
}
pub(super) fn compile(rule:&semantic::Rule,enumerate:bool)->R<(Value,Value)>{
 let basis=finite_recurrent_basis(rule).ok_or("E_SCOPE: original rule is not a finite source-grounded recurrent mechanism")?;
 let join=semantic::rule_program::compile_query_results(rule)?;let mut functions=BTreeMap::new();
 let(delta,derive)=engineering::link_pure_mechanism(&join,"source-relational-recurrence-derive")?;functions.extend(delta);
 let boundary=if enumerate{join}else{semantic::rule_program::compile_rule(rule)?};
 let(delta,answer)=engineering::link_pure_mechanism(&boundary,"source-relational-recurrence-answer")?;functions.extend(delta);
 let facts=var("source_initial_facts");let query=var("source_current_query");
 let wildcard=constant(json!({"predicate":rule.conclusion.predicate,"negative":rule.conclusion.negative,"arguments":(0..rule.conclusion.arguments.len()).map(|i|json!({"var":format!("source_recurrence_output_{i}")})).collect::<Vec<_>>()}));
 let active_domain=fold(facts.clone(),constant(json!(basis["actualFixedScalarHeadConstantCount"].as_u64().unwrap_or(0))),"source_original_fact","source_domain_count",integer("add",var("source_domain_count"),len(get(var("source_original_fact"),"arguments"))));
 let mut bound=constant(json!(1));for _ in &rule.conclusion.arguments{bound=integer("mul",bound,var("source_active_domain_count"));}
 let maximum=integer("add",bound,constant(json!(1)));
 let existing=get(var("source_recurrent_state"),"facts");let derived=call(&derive,existing.clone(),wildcard);
 let next=fold(derived,existing.clone(),"source_derived_atom","source_known_atoms",append_unique(var("source_known_atoms"),var("source_derived_atom")));
 let body=letv("source_new_facts",next,json!({"op":"record","fields":{"facts":var("source_new_facts"),"changed":compare("ne",len(var("source_new_facts")),len(existing))}}));
 let iteration=json!({"op":"iterate","stateName":"source_recurrent_state","indexName":"source_recurrent_round","initial":{"op":"record","fields":{"facts":facts,"changed":constant(json!(true))}},"maximum":maximum,"condition":get(var("source_recurrent_state"),"changed"),"body":body});
 let completed=var("source_fixed_point");let state=get(completed.clone(),"state");
 let answer_body=json!({"op":"assert","condition":{"op":"and","items":[get(completed,"complete"),{"op":"not","value":get(state.clone(),"changed")}]},"code":"E_SOURCE_RELATION_RECURRENCE_NOT_CONVERGED","value":call(&answer,get(state,"facts"),query)});
 let body=letv("source_initial_facts",json!({"op":"input","path":"/facts"}),letv("source_current_query",json!({"op":"input","path":"/query"}),letv("source_active_domain_count",active_domain,letv("source_fixed_point",iteration,answer_body))));
 let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,"body":body});engineering::validate_owned_execution(&program)?;Ok((program,basis))
}
