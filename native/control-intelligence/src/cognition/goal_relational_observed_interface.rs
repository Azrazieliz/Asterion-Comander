//! Compact source interface observations. Values are not examples or
//! invocation defaults: only actual argument/explicit structural leaf type
//! roles, the selected original case identity and support partition survive.
use crate::cognition::semantic::{Atom,Rule,variable};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn kind(v:&Value)->&'static str{if variable(v).is_some(){return "unknown";}match v{Value::Null=>"null",Value::Bool(_)=>"boolean",Value::Number(n)if n.is_i64()||n.is_u64()=>"integer",Value::Number(_)=>"number",Value::String(_)=>"string",Value::Array(_)=>"array",Value::Object(_)=>"record"}}
fn leaves(pattern:&Value,actual:&Value,out:&mut Vec<String>){
 if variable(pattern).is_none(){match(pattern,actual){
  (Value::Array(p),Value::Array(a))if p.len()==a.len()&&!p.is_empty()=>{for(p,a)in p.iter().zip(a){leaves(p,a,out);}return;},
  (Value::Object(p),Value::Object(a))if p.len()==a.len()&&!p.is_empty()=>{for(p,a)in p.values().zip(a.values()){leaves(p,a,out);}return;},_=>{}
 }}
 out.push(kind(actual).into());
}
pub(super) fn project(rule:&Rule,atoms:impl IntoIterator<Item=Atom>)->Vec<Value>{
 let mut rows=BTreeMap::new();for a in atoms{for p in std::iter::once(&rule.conclusion).chain(rule.premises.iter()){
  if p.predicate!=a.predicate||p.negative!=a.negative||p.arguments.len()!=a.arguments.len(){continue;}
  let mut leaf=vec![];for(p,a)in p.arguments.iter().zip(&a.arguments){leaves(p,a,&mut leaf);}
  let r=json!({"predicate":a.predicate,"negative":a.negative,"actualTopLevelArgumentTypes":a.arguments.iter().map(kind).collect::<Vec<_>>(),"actualExplicitStructuralLeafTypes":leaf});
  rows.insert(hash(&r),r);
 }}rows.into_values().collect()
}
/// Combine only actual input interface observations and exact successful
/// independent native outcomes. These are source-scoped type evidence,
/// not universal type restrictions or source role-name equivalences.
pub(super) fn consolidate(rule:&Rule,fit:&Value,held:&Value,results:&[Value])->Value{
 let mut rows=BTreeMap::<String,(Value,BTreeSet<String>,BTreeSet<String>)>::new();
 for(independent,cases)in [(false,fit),(true,held)]{for case in cases.as_array().into_iter().flatten(){
  let Some(pin)=case["actualMappedNativeRelationInputDigest"].as_str()else{continue;};
  let mut shapes=case["actualObservedRelationInterfaceShapes"].as_array().cloned().unwrap_or_default();
  if independent{let Some(res)=results.iter().find(|r|r["observation"]==case["originalCaseId"]&&r["sourceRoot"]==case["originalSourceRoot"]&&r["passed"]==true)else{continue;};
   // Ground conclusions from enumeration are actual executed outputs,
   // compared to the original independent complete outcome, not labels
   // used to select the source mechanism or invent an intermediate fact.
   let outcomes=res["actual"].as_array().into_iter().flatten().filter_map(|x|serde_json::from_value::<Atom>(x.clone()).ok()).filter(|a|a.validate(true).is_ok()).collect::<Vec<_>>();shapes.extend(project(rule,outcomes));
  }
  for shape in shapes{let row=rows.entry(hash(&shape)).or_insert_with(||(shape,BTreeSet::new(),BTreeSet::new()));if independent{row.2.insert(pin.into());}else{row.1.insert(pin.into());}}
 }}
 let evidence=rows.into_values().map(|(r,f,h)|json!({"actualObservedRoleShape":r,"actualOriginalFitMappedInputWitnessCount":f.len(),"actualOriginalFitMappedInputWitnessSetDigest":hash(&json!(f)),"actualIndependentHeldMappedInputWitnessCount":h.len(),"actualIndependentHeldMappedInputWitnessSetDigest":hash(&json!(h))})).collect::<Vec<_>>();
 let body=json!({"schema":"asterion.control.source-observed-relation-interface/1","actualObservedRoleTypeEvidence":evidence,"actualIndependentOriginalProgramBehaviorPassed":true,"actualObservedSourceTypesAreNotUniversalApplicabilityConstraints":true,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
 json!({"digest":hash(&body),"body":body})
}
/// Return observed source type alternatives for one exact abstract relation
/// interface. Lack of evidence or an unknown variable leaves it open.
pub(super) fn observed_roles(profile:&Value,a:&Atom,flattened:bool,extent:usize)->Vec<BTreeSet<String>>{
 let body=&profile["body"];let mut result=vec![BTreeSet::new();extent];if profile["digest"]!=hash(body)||body["schema"]!="asterion.control.source-observed-relation-interface/1"||body["actualIndependentOriginalProgramBehaviorPassed"]!=true{return result;}
 for row in body["actualObservedRoleTypeEvidence"].as_array().into_iter().flatten(){
  // Require independently held evidence for this exact source role shape.
  if row["actualIndependentHeldMappedInputWitnessCount"].as_u64().unwrap_or(0)==0||row["actualIndependentHeldMappedInputWitnessSetDigest"].as_str().is_none_or(|x|x.len()!=64||!x.bytes().all(|b|b.is_ascii_hexdigit())){continue;}
  let r=&row["actualObservedRoleShape"];if r["predicate"]!=a.predicate||r["negative"]!=a.negative||r["actualTopLevelArgumentTypes"].as_array().map(Vec::len)!=Some(a.arguments.len()){continue;}
  let t=&r[if flattened{"actualExplicitStructuralLeafTypes"}else{"actualTopLevelArgumentTypes"}];
  if let Some(types)=t.as_array().filter(|x|x.len()==extent){for(i,x)in types.iter().enumerate(){if let Some(ty)=x.as_str().filter(|t|*t!="unknown"){result[i].insert(ty.into());}}}
 }result
}
