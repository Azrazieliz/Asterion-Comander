//! Compose independently admitted source conditional mechanisms before
//! destination labels are considered. A resolution edge is a hypothesis,
//! not an observed intermediate fact or an already qualified executable.
//! Output remains a normal symbolic Rule, so the existing role mapper,
//! owned compiler and protected full-output evaluator validate it.
use crate::cognition::semantic;
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
#[derive(Clone,Serialize,Deserialize)]
pub(super) struct Mechanism{
 pub rule:semantic::Rule,
 pub witnesses:BTreeSet<String>,
 pub roots:BTreeSet<String>,
 pub content:BTreeSet<String>,
 pub support:Vec<Value>,
 pub historical_inputs:BTreeSet<String>,
 pub edges:Vec<Value>,
}
impl Mechanism{pub fn identity(&self)->String{hash(&json!([self.witnesses,self.rule.premises,self.rule.conclusion]))}}
fn vars(rule:&semantic::Rule)->BTreeSet<String>{std::iter::once(&rule.conclusion).chain(rule.premises.iter()).flat_map(|a|a.arguments.iter().flat_map(semantic::variables)).collect()}
fn contextual(name:&str)->Option<&str>{let ty=name.strip_prefix("abstract_constant_")?.rsplit_once('_')?.1;matches!(ty,"string"|"number"|"boolean"|"null").then_some(ty)}
fn rename(rule:&semantic::Rule,side:&str)->R<semantic::Rule>{
 let original=vars(rule);let mut reserved=original.clone();
 let bindings=original.into_iter().enumerate().map(|(i,name)|{let mut revision=0;let new=loop{let new=if let Some(ty)=contextual(&name){format!("abstract_constant_{side}_{i}_{revision}_{ty}")}else{format!("resolution_{side}_{i}_{revision}")};if reserved.insert(new.clone()){break new;}revision+=1;};(name,json!({"var":new}))}).collect::<semantic::Bindings>();
 let mut result=rule.clone();result.conclusion=semantic::substitute_atom(&rule.conclusion,&bindings)?;result.premises=rule.premises.iter().map(|a|semantic::substitute_atom(a,&bindings)).collect::<R<Vec<_>>>()?;Ok(result)
}
fn next_permutation(p:&mut[usize])->bool{let Some(i)=(0..p.len().saturating_sub(1)).rev().find(|&i|p[i]<p[i+1])else{return false;};let j=(i+1..p.len()).rev().find(|&j|p[i]<p[j]).unwrap();p.swap(i,j);p[i+1..].reverse();true}
fn resolved(outer:&Mechanism,producer:&Mechanism,index:usize,permutation:&[usize])->R<Option<Mechanism>>{
 if !outer.witnesses.is_disjoint(&producer.witnesses)||!outer.roots.is_disjoint(&producer.roots)||!outer.content.is_disjoint(&producer.content){return Ok(None);}
 let left=rename(&outer.rule,"outer")?;let right=rename(&producer.rule,"producer")?;
 let premise=&left.premises[index];if premise.negative!=right.conclusion.negative||premise.arguments.len()!=right.conclusion.arguments.len(){return Ok(None);}
 let mut bindings=semantic::Bindings::new();
 let output=json!(permutation.iter().map(|i|right.conclusion.arguments[*i].clone()).collect::<Vec<_>>());
 if !semantic::unify(&json!(premise.arguments),&output,&mut bindings)?{return Ok(None);}
 // Preserve every contextual constant's original type constraint when
 // ordinary symbolic unification aliases variables through the interface.
 let mut typed:BTreeMap<String,String>=BTreeMap::new();for name in vars(&left).into_iter().chain(vars(&right)){
  let Some(ty)=contextual(&name)else{continue;};let resolved=semantic::substitute(&json!({"var":name}),&bindings)?;
  let Some(v)=semantic::variable(&resolved)else{return Ok(None);};
  if typed.get(v).is_some_and(|t|t!=ty){return Ok(None);}typed.insert(v.into(),ty.into());
 }
 let mut restore=semantic::Bindings::new();for(i,(name,ty))in typed.iter().enumerate(){restore.insert(name.clone(),json!({"var":format!("abstract_constant_joint_{i}_{ty}")}));}
 let apply=|a:&semantic::Atom|->R<semantic::Atom>{semantic::substitute_atom(&semantic::substitute_atom(a,&bindings)?,&restore)};
 let mut premises=Vec::new();for(i,a)in left.premises.iter().enumerate(){if i==index{for b in &right.premises{let x=apply(b)?;if !premises.contains(&x){premises.push(x);}}}else{let x=apply(a)?;if !premises.contains(&x){premises.push(x);}}}
 let conclusion=apply(&left.conclusion)?;if premises.is_empty()||premises.contains(&conclusion)||premises.iter().any(|a|premises.contains(&a.opposite())){return Ok(None);}
 let witnesses=outer.witnesses.union(&producer.witnesses).cloned().collect::<BTreeSet<_>>();
 let roots=outer.roots.union(&producer.roots).cloned().collect::<BTreeSet<_>>();
 let content=outer.content.union(&producer.content).cloned().collect();
 let mut rule=semantic::Rule{id:String::new(),premises,conclusion,sources:roots.iter().cloned().collect(),epistemic:semantic::Epistemic::Hypothesis};
 // An interface-only contextual role cannot be validated from fresh
 // original input; do not silently erase the source constraint.
 let final_vars=vars(&rule);if restore.values().any(|v|semantic::variable(v).is_some_and(|n|!final_vars.contains(n))){return Ok(None);}
 // Normalize variable names for identity deduplication (including source
 // contextual type constraints). Field structure remains exact.
 let mut known=BTreeMap::<String,String>::new();let mut normal=semantic::Bindings::new();
 fn remember(v:&Value,known:&mut BTreeMap<String,String>,normal:&mut semantic::Bindings){
  if let Some(name)=semantic::variable(v){let index=known.len();let alias=known.entry(name.into()).or_insert_with(||if let Some(ty)=contextual(name){format!("abstract_constant_{index}_{ty}")}else{format!("role_{index}")});normal.insert(name.into(),json!({"var":alias}));return;}
  if let Some(a)=v.as_array(){for x in a{remember(x,known,normal);}}else if let Some(o)=v.as_object(){for x in o.values(){remember(x,known,normal);}}
 }
 // Use temporary unique names before applying a canonical substitution,
 // since a direct alpha rename can otherwise introduce a binding cycle.
 for a in std::iter::once(&rule.conclusion).chain(rule.premises.iter()){for x in &a.arguments{remember(x,&mut known,&mut normal);}}
 let mut temporary=semantic::Bindings::new();let mut canonical=semantic::Bindings::new();for(i,(name,target))in normal.into_iter().enumerate(){let key=format!("resolution_normalization_temporary_{i}");temporary.insert(name,json!({"var":key}));canonical.insert(key,target);}
 let normalized=|a:&semantic::Atom|->R<semantic::Atom>{semantic::substitute_atom(&semantic::substitute_atom(a,&temporary)?,&canonical)};
 rule.conclusion=normalized(&rule.conclusion)?;rule.premises=rule.premises.iter().map(normalized).collect::<R<Vec<_>>>()?;
 rule.id=format!("source-composed-condition:{}",hash(&json!([witnesses,rule.premises,rule.conclusion])));
 // Contextual placeholders in a conclusion can only be made executable
 // by fresh role binding. All ordinary conclusion variables must remain
 // range-restricted after resolution.
 let bound=rule.premises.iter().flat_map(|a|a.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>();
 if rule.conclusion.arguments.iter().flat_map(semantic::variables).any(|n|!bound.contains(&n)&&contextual(&n).is_none()){return Ok(None);}
 if rule.conclusion.validate(false).is_err()||rule.premises.iter().any(|a|a.validate(false).is_err()){return Ok(None);}
 let mut edges=outer.edges.clone();edges.extend(producer.edges.iter().cloned());edges.push(json!({"actualOuterMechanismIdentity":outer.identity(),"actualProducerMechanismIdentity":producer.identity(),"actualResolvedConsumerPremiseIndex":index,"actualProducerRoleAtConsumerPosition":permutation,"actualExactSourcePredicateInterface":premise.predicate==right.conclusion.predicate,"actualIntermediateInterfaceStructureUnified":true,"intermediateWorldFactEstablished":false}));
 let mut support=outer.support.clone();support.extend(producer.support.iter().cloned());let historical_inputs=outer.historical_inputs.union(&producer.historical_inputs).cloned().collect();
 Ok(Some(Mechanism{rule,witnesses,roots,content,support,historical_inputs,edges}))
}
/// Reconstruct every symbolic resolution from the exact admitted member
/// rules; the composition's self-description is not its qualification.
pub(super) fn replay(base:&[Mechanism],receipt:&Value)->R<Mechanism>{
 let body=&receipt["body"];if receipt["digest"]!=hash(body){return Err("E_INTEGRITY: source relation composition receipt seal".into());}
 let wanted:Mechanism=serde_json::from_value(body.clone()).map_err(|e|e.to_string())?;
 let mut pool=base.iter().map(|m|(m.identity(),m.clone())).collect::<BTreeMap<_,_>>();
 for edge in &wanted.edges{
  let outer=pool.get(edge["actualOuterMechanismIdentity"].as_str().ok_or("E_INTEGRITY: source composition outer identity")?).ok_or("E_PROVENANCE: source composition outer member not current")?;
  let producer=pool.get(edge["actualProducerMechanismIdentity"].as_str().ok_or("E_INTEGRITY: source composition producer identity")?).ok_or("E_PROVENANCE: source composition producer member not current")?;
  let index=edge["actualResolvedConsumerPremiseIndex"].as_u64().ok_or("E_INTEGRITY: source composition premise position")? as usize;
  let perm:Vec<usize>=serde_json::from_value(edge["actualProducerRoleAtConsumerPosition"].clone()).map_err(|e|e.to_string())?;
  if index>=outer.rule.premises.len()||perm.len()!=producer.rule.conclusion.arguments.len()||perm.iter().copied().collect::<BTreeSet<_>>()!=(0..perm.len()).collect(){return Err("E_INTEGRITY: source composition role permutation".into());}
  let next=resolved(outer,producer,index,&perm)?.ok_or("E_INTEGRITY: source composition no longer resolves")?;
  if next.edges.last()!=Some(edge){return Err("E_INTEGRITY: source composition resolution evidence changed".into());}
  pool.insert(next.identity(),next);
 }
 let actual=pool.get(&wanted.identity()).ok_or("E_INTEGRITY: source relation composition identity")?;
 if json!(actual)!=*body||actual.witnesses.len()<2{return Err("E_INTEGRITY: source relation composition mechanism changed".into());}Ok(actual.clone())
}
#[derive(Clone,Default,Serialize,Deserialize)]
struct Cursor{basis:String,outer:usize,producer:usize,premise:usize,permutation:Option<Vec<usize>>,generated:Vec<Mechanism>,complete:bool}
pub(super) struct Batch{pub candidates:Vec<Mechanism>,pub cursor:Value,pub complete:bool,pub used:u64,pub blocker:Value}
/// Expand a resumable portfolio of acyclic source-independent compositions.
/// Each slice is bounded by the actual work and resident transport grant;
/// newly produced mechanisms may be expanded again with fresh independent
/// sources, so there is no fixed number of composition stages.
pub(super) fn expand(base:&[Mechanism],prior:&Value,grant:u64,memory:u64,cancel:&AtomicBool)->R<Batch>{
 let basis=hash(&json!(base));let mut state=if prior.is_null(){Cursor{basis:basis.clone(),..Cursor::default()}}else{serde_json::from_value::<Cursor>(prior.clone()).map_err(|e|e.to_string())?};
 if state.basis!=basis{return Err("E_SCOPE: original independently admitted relation composition inventory changed".into());}
 let mut seen=base.iter().chain(&state.generated).map(Mechanism::identity).collect::<BTreeSet<_>>();let mut used=0;let mut blocker=Value::Null;
 let start=state.generated.len();
 while !state.complete&&used<grant{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native relation mechanism composition".into());}
  if state.outer>=base.len()+state.generated.len(){state.complete=true;break;}
  if state.producer>=base.len(){state.outer+=1;state.producer=0;state.premise=0;state.permutation=None;continue;}
  let outer=if state.outer<base.len(){&base[state.outer]}else{&state.generated[state.outer-base.len()]};let producer=&base[state.producer];
  if state.premise>=outer.rule.premises.len()||!outer.witnesses.is_disjoint(&producer.witnesses)||!outer.roots.is_disjoint(&producer.roots)||!outer.content.is_disjoint(&producer.content){state.producer+=1;state.premise=0;state.permutation=None;used+=1;continue;}
  let premise=&outer.rule.premises[state.premise];if premise.negative!=producer.rule.conclusion.negative||premise.arguments.len()!=producer.rule.conclusion.arguments.len(){state.premise+=1;state.permutation=None;used+=1;continue;}
  let mut permutation=state.permutation.clone().unwrap_or_else(||(0..premise.arguments.len()).collect());
  let candidate=resolved(outer,producer,state.premise,&permutation)?;used+=1;
  if let Some(candidate)=candidate{let id=candidate.identity();if !seen.contains(&id){
   let size=crate::cognition::engineering::resident_bytes(&json!(state))?.saturating_add(crate::cognition::engineering::resident_bytes(&json!(candidate))?).saturating_mul(4);
   if size>memory{blocker=json!({"kind":"memory","actualMinimumCompositionPortfolioBytes":size});break;}
   seen.insert(id);state.generated.push(candidate);
  }}
  if next_permutation(&mut permutation){state.permutation=Some(permutation);}else{state.permutation=None;state.premise+=1;}
  // Give the normal owned fit evaluator an opportunity before exploring
  // a large portfolio of unrelated or equivalent source compositions.
  if state.generated.len()>start{break;}
 }
 if !state.complete&&blocker.is_null(){blocker=json!({"kind":"work","actualUnexploredOriginalRuleResolutionFrontier":true});}
 let candidates=state.generated.clone();Ok(Batch{candidates,cursor:json!(state),complete:state.complete,used,blocker})
}
