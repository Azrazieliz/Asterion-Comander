//! A retained conditional mechanism can be a single relational rule or a
//! genuinely heterogeneous sufficient-condition formula. Never publish one
//! branch as though the entire formula had qualified that standalone rule.
use super::*;
const OP:&str="source-grounded-disjunction-of-conjunctions";
const SCHEMA:&str="asterion.control.native-source-conditional-formula/1";
#[derive(Clone)]pub(super) enum Mechanism{Rule(Rule),Formula{clauses:Vec<Vec<Atom>>,conclusion:Atom,sources:Vec<String>}}
#[derive(Clone,Copy,PartialEq,Eq)]pub(super) enum Prediction{Known(bool),Unknown,Deferred}
pub(super) fn disjunctive(h:&Value)->bool{h["hypothesizedDefinition"]["operator"]==OP}
impl Mechanism{
 pub(super) fn from_record(r:&Value,h:&Value)->R<Option<Self>>{
  if !disjunctive(h){return Ok(super::legacy_rule_for(r,h)?.map(Self::Rule));}
  if !frozen_candidate(h)||h["actualAllAlternativeClausesIndependentlyWitnessed"]!=true||r["actualOriginalContentPartitionIndependent"]!=true{return Ok(None);}
  let fit=strings(&h["fitSourceRoots"]);let held=strings(&h["heldoutSourceRoots"]);if fit.is_empty()||held.is_empty()||!fit.is_disjoint(&held){return Ok(None);}
  let d=&h["hypothesizedDefinition"];let mut clauses:Vec<Vec<Atom>>=decode(&d["alternativePremiseConjunctions"],"exact original conditional formula")?;let conclusion:Atom=decode(&d["conclusion"],"original formula conclusion")?;
  if clauses.len()<2||d["premises"]!=json!([])||d["epistemic"]!="hypothesis"||conclusion.predicate!="be"||conclusion.negative||conclusion.arguments!=vec![json!({"var":"entity"}),r["class"].clone()]{return Ok(None);}
  let raw=clauses.clone();for clause in &mut clauses{if clause.is_empty()||clause.iter().any(|a|a.validate(false).is_err()||a.arguments.iter().flat_map(semantic::variables).any(|p|p!="entity")||clause.contains(&a.opposite())){return Ok(None);}clause.sort_by_key(Atom::key);clause.dedup();}clauses.sort_by_key(|r|r.iter().map(Atom::key).collect::<Vec<_>>());clauses.dedup();if raw!=clauses{return Ok(None);}
  let all=json!((0..clauses.len()).collect::<Vec<_>>());if h["actualFitExclusiveAlternativeClauseOrdinals"]!=all||h["actualHeldExclusiveAlternativeClauseOrdinals"]!=all{return Ok(None);}
  for (name,partition)in [("actualFitExclusiveAlternativeSourceGroups","fit"),("actualHeldExclusiveAlternativeSourceGroups","heldout")]{let Some(groups)=h[name].as_object().filter(|v|v.len()==clauses.len())else{return Ok(None);};let values=groups.values().filter_map(Value::as_str).collect::<BTreeSet<_>>();if values.len()!=clauses.len()||(0..clauses.len()).any(|i|!groups.contains_key(&i.to_string()))||values.iter().any(|g|!r["actualSourceConnectedPartition"].as_array().into_iter().flatten().any(|row|row["actualSourceConnectedComponentId"]==*g&&row["partition"]==partition)){return Ok(None);}}
  let pin=digest("control.fit-only-source-concept-disjunctive-definition",&json!([OP,r["class"],clauses,fit,r["actualFitPositiveEntityLabels"],r["actualFitNegativeEntityLabels"]]))?;if h["actualFrozenFitOnlyDefinitionDigest"]!=pin{return Ok(None);}
  let sources=fit.union(&held).cloned().collect::<Vec<_>>();for clause in &clauses{let rule=Rule{id:hash(&json!([clause,conclusion])),premises:clause.clone(),conclusion:conclusion.clone(),sources:sources.clone(),epistemic:Epistemic::Hypothesis};if semantic::validate_rule(&rule).is_err(){return Ok(None);}}
  Ok(Some(Self::Formula{clauses,conclusion,sources}))
 }
 pub(super) fn conclusion(&self)->&Atom{match self{Self::Rule(r)=>&r.conclusion,Self::Formula{conclusion,..}=>conclusion}}
 pub(super) fn is_formula(&self)->bool{matches!(self,Self::Formula{..})}
 pub(super) fn artifact(&self)->String{match self{Self::Rule(r)=>hash(&json!([r.premises,r.conclusion])),Self::Formula{clauses,conclusion,..}=>hash(&json!([SCHEMA,OP,clauses,conclusion]))}}
 pub(super) fn rule_wire(&self)->Value{match self{Self::Rule(r)=>json!(r),_=>Value::Null}}
 pub(super) fn formula_wire(&self)->Value{match self{Self::Formula{clauses,conclusion,sources}=>json!({"schema":SCHEMA,"operator":OP,"alternativePremiseConjunctions":clauses,"conclusion":conclusion,"sources":sources,"epistemic":"hypothesis","actualUnobservedConditionNotFalse":true,"externalEffectsAuthorized":false}),_=>Value::Null}}
 pub(super) fn matches_wire(&self,e:&Value)->bool{e["conditionalCandidateRule"]==self.rule_wire()&&e["conditionalCandidateFormula"]==self.formula_wire()}
 pub(super) fn family(&self)->Value{let mut slots=BTreeMap::new();match self{Self::Rule(r)=>json!({"kind":"native-relation-computation","premises":r.premises.iter().map(|a|super::super::atom(a,&mut slots)).collect::<Vec<_>>(),"conclusion":super::super::atom(&r.conclusion,&mut slots)}),Self::Formula{clauses,conclusion,..}=>json!({"kind":"native-alternative-relation-computation","actualAlternativePremiseFamilies":clauses.iter().map(|r|r.iter().map(|a|super::super::atom(a,&mut slots)).collect::<Vec<_>>()).collect::<Vec<_>>(),"conclusion":super::super::atom(conclusion,&mut slots),"actualDisjunctiveStructurePreserved":true})}}
 pub(super) fn predict(&self,facts:&[Atom],query:&Atom,maximum:u64,c:&AtomicBool,strict_negative:bool)->R<(Prediction,u64)>{
  match self{
   Self::Rule(rule)=>{let (value,used)=semantic::predict_conditional_relational_hypothesis_measured(rule,facts,query,maximum,c)?;match value{
    Some(false) if strict_negative=>{let (signed,extra)=signed_formula(std::slice::from_ref(&rule.premises),&rule.conclusion,facts,query,maximum.saturating_sub(used),c)?;Ok((if signed==Prediction::Known(false){signed}else if signed==Prediction::Deferred{signed}else{Prediction::Unknown},used.saturating_add(extra)))},
    Some(v)=>Ok((Prediction::Known(v),used)),None=>Ok((Prediction::Deferred,used))}},
   Self::Formula{clauses,conclusion,..}=>signed_formula(clauses,conclusion,facts,query,maximum,c),
  }
 }
}
/// Ground the original goal's role once, evaluate every sufficient-condition
/// branch over the exact original native relation input. Unsupported local
/// variables, conflict and missing observations stay unknown. A formula is
/// negative only if every alternative has an explicit signed contrary atom.
fn signed_formula(clauses:&[Vec<Atom>],conclusion:&Atom,facts:&[Atom],query:&Atom,maximum:u64,c:&AtomicBool)->R<(Prediction,u64)>{
 let mut bindings=Bindings::new();if !semantic::unify_atom(conclusion,query,&mut bindings)?{return Ok((Prediction::Unknown,1));}
 let cost=(facts.len()as u64).saturating_add(clauses.iter().map(|r|r.len()as u64).sum::<u64>()).saturating_add(1);if cost>maximum{return Ok((Prediction::Deferred,0));}
 let mut observed=BTreeSet::new();for fact in facts{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original conditional formula input".into());}observed.insert(fact.key());}
 let mut all_opposed=true;for clause in clauses{let(mut matched,mut opposed)=(true,false);for atom in clause{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original conditional formula proof".into());}let ground=semantic::substitute_atom(atom,&bindings)?;if ground.validate(true).is_err(){matched=false;continue;}let positive=observed.contains(&ground.key());let negative=observed.contains(&ground.opposite().key());matched&=positive&&!negative;opposed|=negative&&!positive;}if matched&&!clause.is_empty(){return Ok((Prediction::Known(true),cost));}all_opposed&=opposed;}Ok((if all_opposed&&!clauses.is_empty(){Prediction::Known(false)}else{Prediction::Unknown},cost))
}
