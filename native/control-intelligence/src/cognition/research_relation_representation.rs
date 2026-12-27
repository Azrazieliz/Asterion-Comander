//! Reversible original relation representation transfer. A source may encode
//! conceptual roles positionally while another source packs those same roles
//! into arrays or named records. Lift explicit structural leaves, retain
//! repeated logical term identities, search native predicate/role
//! correspondences, then restore exact destination atom structures.
//! Layout descriptors contain only source schemas, never historical values.
use super::{hash,R};
use crate::cognition::semantic::{Atom,Rule,original_relational_input_pin};
use serde::Serialize;
use serde_json::{json,Value};
use std::collections::BTreeMap;

#[derive(Clone,Serialize,PartialEq,Eq)]
#[serde(tag="kind",content="roles",rename_all="camelCase")]
enum Layout{Leaf(usize),Array(Vec<Layout>),Record(BTreeMap<String,Layout>)}
#[derive(Clone,Serialize,PartialEq,Eq)]
struct RelationLayout{predicate:String,arguments:Vec<Layout>}
fn variable(v:&Value)->bool{v.as_object().is_some_and(|o|o.len()==1&&o.get("var").is_some_and(Value::is_string))}
fn packed(v:&Value)->bool{!variable(v)&&match v{Value::Array(a)=>!a.is_empty(),Value::Object(o)=>!o.is_empty(),_=>false}}
pub(super) fn relevant(rule:&Rule,facts:&[Atom],target:&Atom)->bool{
 std::iter::once(&rule.conclusion).chain(rule.premises.iter()).chain(facts).chain(std::iter::once(target)).any(|a|a.arguments.iter().any(packed))
}
fn flatten(v:&Value,slots:&mut Vec<Value>,depth:u8)->R<Layout>{
 if depth>64{return Err("E_RESOURCE: original relation representation nesting".into());}
 if !variable(v){match v{
  Value::Array(a)if !a.is_empty()=>return Ok(Layout::Array(a.iter().map(|x|flatten(x,slots,depth+1)).collect::<R<Vec<_>>>()?)),
  Value::Object(o)if !o.is_empty()=>return Ok(Layout::Record(o.iter().map(|(k,x)|Ok((k.clone(),flatten(x,slots,depth+1)?))).collect::<R<BTreeMap<_,_>>>()?)),
  _=>{}
 }}
 let at=slots.len();slots.push(v.clone());Ok(Layout::Leaf(at))
}
fn flatten_atom(a:&Atom,domain:&str)->R<(Atom,RelationLayout)>{
 let mut slots=vec![];let arguments=a.arguments.iter().map(|x|flatten(x,&mut slots,0)).collect::<R<Vec<_>>>()?;
 let layout=RelationLayout{predicate:a.predicate.clone(),arguments};
 let identity=hash(&json!([domain,layout]));let result=Atom{predicate:format!("native_relation_representation_{identity}"),arguments:slots,negative:a.negative};
 Ok((result,layout))
}
fn restore(layout:&Layout,slots:&[Value])->R<Value>{match layout{
 Layout::Leaf(i)=>slots.get(*i).cloned().ok_or("E_INTEGRITY: restored relation leaf role outside exact actual mapping".into()),
 Layout::Array(a)=>Ok(Value::Array(a.iter().map(|x|restore(x,slots)).collect::<R<Vec<_>>>()?)),
 Layout::Record(r)=>Ok(Value::Object(r.iter().map(|(k,v)|Ok((k.clone(),restore(v,slots)?))).collect::<R<serde_json::Map<_,_>>>()?)),
}}
fn leaf_count(layout:&Layout)->usize{match layout{Layout::Leaf(_)=>1,Layout::Array(v)=>v.iter().map(leaf_count).sum(),Layout::Record(v)=>v.values().map(leaf_count).sum()}}
fn restore_atom(a:&Atom,layouts:&BTreeMap<String,RelationLayout>)->R<Atom>{
 let layout=layouts.get(&a.predicate).ok_or("E_INTEGRITY: destination relation representation layout absent")?;
 if layout.arguments.iter().map(leaf_count).sum::<usize>()!=a.arguments.len(){return Err("E_INTEGRITY: exact destination relation representation role count changed".into());}
 let result=Atom{predicate:layout.predicate.clone(),arguments:layout.arguments.iter().map(|x|restore(x,&a.arguments)).collect::<R<Vec<_>>>()?,negative:a.negative};result.validate(false)?;Ok(result)
}
fn restore_rule(rule:&Rule,layouts:&BTreeMap<String,RelationLayout>)->R<Rule>{
 Ok(Rule{conclusion:restore_atom(&rule.conclusion,layouts)?,premises:rule.premises.iter().map(|a|restore_atom(a,layouts)).collect::<R<Vec<_>>>()?,..rule.clone()})
}
pub(super) struct Bridge{pub rule:Rule,pub facts:Vec<Atom>,pub target:Atom,source_layouts:BTreeMap<String,RelationLayout>,current_layouts:BTreeMap<String,RelationLayout>,original_input:String,basis:String}
impl Bridge{
 pub(super) fn basis(&self)->&str{&self.basis}
 pub(super) fn resident_bytes(&self)->R<u64>{Ok((serde_json::to_vec(&json!([self.rule,self.facts,self.target,self.source_layouts,self.current_layouts])).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4))}
 pub(super) fn restore_candidates(&self,rows:&[Value])->R<Vec<Value>>{
  let mut out=vec![];
  for row in rows{
   let abstract_flat:Rule=serde_json::from_value(row["candidateRule"].clone()).map_err(|e|e.to_string())?;let executable_flat:Rule=serde_json::from_value(row["actualCurrentExecutableCandidateRule"].clone()).map_err(|e|e.to_string())?;
   let candidate=restore_rule(&abstract_flat,&self.current_layouts)?;let executable=restore_rule(&executable_flat,&self.current_layouts)?;
   let mut row=row.clone();let mapping=hash(&json!([self.basis,row["mappingDigest"],candidate.premises,candidate.conclusion]));
   let proof=json!({"actualOriginalRepresentationBasis":self.basis,"actualPriorSymbolicRoleLayouts":self.source_layouts,"actualCurrentSourceRoleLayouts":self.current_layouts,"actualNativeFlatRoleCorrespondence":row["actualMappedRoles"],"actualRestoredCurrentRuleDigest":hash(&json!([executable.premises,executable.conclusion])),"originalSourceTermIdentityPreserved":true,"historicalValuesReused":false,"heldOutcomesUsed":false});
   row["mappingDigest"]=json!(mapping);row["candidateRule"]=json!(candidate);
   row["actualCurrentExecutableCandidateRule"]=json!(executable);row["actualOriginalInputRelationDigest"]=json!(self.original_input);
   row["actualReversibleRepresentationRoleBridge"]=json!({"body":proof,"digest":hash(&proof)});out.push(row);
  }
  Ok(out)
 }
}
pub(super) fn prepare(rule:&Rule,facts:&[Atom],target:&Atom)->R<Option<Bridge>>{
 if !relevant(rule,facts,target){return Ok(None);}
 let mut source_layouts=BTreeMap::new();let mut prior_identity=BTreeMap::<(String,usize),String>::new();
 let mut normalize_prior=|a:&Atom|->R<Option<Atom>>{
  let(flat,layout)=flatten_atom(a,"prior")?;let key=(a.predicate.clone(),a.arguments.len());let id=flat.predicate.clone();
  // Repeated occurrences of the same original relation must admit the same
  // reversible source role layout; do not split one predicate into unrelated
  // symbolic relations to obtain a false successful correspondence.
  if prior_identity.get(&key).is_some_and(|old|old!=&id){return Ok(None);}
  prior_identity.insert(key,id.clone());source_layouts.insert(id,layout);Ok(Some(flat))
 };
 let Some(conclusion)=normalize_prior(&rule.conclusion)?else{return Ok(None);};let mut premises=Vec::new();
 for a in &rule.premises{let Some(flat)=normalize_prior(a)?else{return Ok(None);};premises.push(flat);}
 let prior=Rule{id:format!("representation-lift:{}",hash(&json!([rule.id,source_layouts]))),conclusion,premises,..rule.clone()};
 let mut current=facts.iter().filter(|a|a.validate(true).is_ok()&&*a!=target&&*a!=&target.opposite()).cloned().collect::<Vec<_>>();current.sort_by_key(Atom::key);current.dedup();
 let original_input=original_relational_input_pin(&current)?;
 let(flat_target,target_layout)=flatten_atom(target,"current")?;
 if flat_target.arguments.len()!=prior.conclusion.arguments.len(){return Ok(None);}
 let mut current_layouts=BTreeMap::from([(flat_target.predicate.clone(),target_layout)]);let mut flat_facts=vec![];
 for atom in &current{let(flat,layout)=flatten_atom(atom,"current")?;current_layouts.insert(flat.predicate.clone(),layout);flat_facts.push(flat);}
 // A purely positional renaming is already handled by the existing role
 // mapper. Preserve the structural candidate only when at least one source
 // actually packs roles, and keep the original destination vocabulary in
 // the restored executable.
 let basis=hash(&json!([rule,original_input,target,source_layouts,current_layouts]));
 Ok(Some(Bridge{rule:prior,facts:flat_facts,target:flat_target,source_layouts,current_layouts,original_input,basis}))
}
