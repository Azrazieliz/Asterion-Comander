//! Shared finite propositional coverage proof for original typed documentary
//! branches across all source languages. Distinct predicate atoms are
//! conservatively independent.
use super::{source_projection,meaning};
use serde_json::{json,Value};use std::{collections::BTreeMap,sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]struct Atom{key:String,positive:bool}
fn optional(shape:&Value,path:&Value)->Option<bool>{let mut s=shape;let mut optional=false;for key in path.as_array()?{let key=key.as_str()?;optional|=source_projection::record_field_optional(s,key);s=s["fields"].get(key)?;}Some(optional)}
fn atom(c:&Value,projection:&Value)->Option<Atom>{let p=&c["path"];let op=c["operator"].as_str()?;let polarity=match op{"eq"|"gt"|"ge"|"present"=>true,"ne"|"le"|"lt"|"absent"=>false,_=>return None};let base=match op{"eq"|"ne"=>"eq","gt"|"le"=>"gt","ge"|"lt"=>"ge","present"|"absent"=>"present",_=>return None};
 // The ordinary source condition evaluator treats a missing argument as
 // neither equality nor inequality; its classical complement is sound
 // only when the original declared path is required.
 if base!="present"{if optional(&projection["shape"],p)?{return None;}if let Some(rhs)=c.get("valueExpression"){if optional(&projection["shape"],&rhs["path"])?{return None;}}}
 let key=json!({"path":p,"operator":base,"value":c.get("value"),"valueExpressionPath":c.get("valueExpression").map(|v|&v["path"]),"numericPolicy":c.get("numericPolicy")}).to_string();Some(Atom{key,positive:polarity})
}
fn clauses(rules:&[Value],projection:&Value)->Option<Vec<BTreeMap<String,bool>>>{let mut out=vec![];for r in rules{let mut map=BTreeMap::new();let mut unsatisfiable=false;for c in r["contract"]["conditions"].as_array()?{let a=atom(c,projection)?;if map.insert(a.key,a.positive).is_some_and(|p|p!=a.positive){unsatisfiable=true;break;}}if unsatisfiable{return None;}out.push(map);}Some(out)}
fn exhaustive(clauses:&[BTreeMap<String,bool>],selected:&mut BTreeMap<String,bool>,remaining:&mut u64,c:&AtomicBool)->Option<bool>{if c.load(Ordering::Acquire)||*remaining==0{return None;}*remaining-=1;let mut next=None::<&String>;for clause in clauses{if clause.iter().any(|(k,v)|selected.get(k).is_some_and(|actual|actual!=v)){continue;}if clause.keys().all(|k|selected.contains_key(k)){return Some(true);}if next.is_none(){next=clause.keys().find(|k|!selected.contains_key(*k));}}
 let Some(key)=next else{return Some(false);};let key=key.clone();for choice in [false,true]{selected.insert(key.clone(),choice);if !exhaustive(clauses,selected,remaining,c)?{selected.remove(&key);return Some(false);}}selected.remove(&key);Some(true)}
fn equivalent_expressions(a:&Value,b:&Value)->bool{fn normalized(v:&Value)->Value{match v{Value::Object(o)=>Value::Object(o.iter().filter(|(k,_)|!matches!(k.as_str(),"sourceSpan"|"shape")).map(|(k,v)|(k.clone(),normalized(v))).collect()),Value::Array(a)=>json!(a.iter().map(normalized).collect::<Vec<_>>()),_=>v.clone()}}
 let a=&a["contract"];let b=&b["contract"];match(a.get("expectedOutputExpression"),b.get("expectedOutputExpression")){(Some(a),Some(b))=>normalized(a)==normalized(b),(None,None)=>a.get("expectedOutput")==b.get("expectedOutput"),_=>false}}
pub(super) fn prove(rules:&[Value],projection:&Value,memory:u64,c:&AtomicBool)->Option<Value>{if rules.is_empty(){return None;}let sets=clauses(rules,projection)?;
 for i in 0..sets.len(){for j in i+1..sets.len(){let disjoint=sets[i].iter().any(|(k,v)|sets[j].get(k).is_some_and(|z|z!=v));if !disjoint&&!equivalent_expressions(&rules[i],&rules[j]){return None;}}}
 let mut remaining=memory/128;if !exhaustive(&sets,&mut BTreeMap::new(),&mut remaining,c)?{return None;}
 Some(json!({"actualOriginalGuardCoverageProved":true,"actualOverlappingOriginalConsequentsEquivalentOrDisjoint":true,"actualIndependentPredicateAbstractions":sets,"actualUnstatedElseInvented":false,"actualResourceAllowanceRemaining":remaining}))
}

fn at<'a>(input:&'a Value,path:&Value)->Option<&'a Value>{let mut v=input;for key in path.as_array()?{v=v.get(key.as_str()?)?;}Some(v)}
fn assign(x:&mut Value,path:&Value,value:Value)->Option<()>{let mut v=x;for key in path.as_array()?{v=v.get_mut(key.as_str()?)?;}*v=value;Some(())}
fn nearest(want:&Value,op:&str)->Option<Value>{match op{"eq"|"ge"|"le"=>Some(want.clone()),"ne"=>match want{Value::Bool(b)=>Some(json!(!b)),Value::String(s)=>Some(json!(format!("{s}_different"))),Value::Number(_)=>nearest(want,"gt").or_else(||nearest(want,"lt")),_=>None},"gt"|"lt"=>{let delta=if op=="gt"{1i64}else{-1i64};if let Some(n)=want.as_i64(){Some(json!(n.checked_add(delta)?))}else if let Some(n)=want.as_u64(){Some(json!(if delta>0{n.checked_add(1)?}else{n.checked_sub(1)?}))}else{let n=want.as_f64()?;let step=(n.abs()*2.0*f64::EPSILON).max(1.0);let n=if delta>0{n+step}else{n-step};n.is_finite().then(||json!(n))}},_=>None}}
pub(super) fn witness(rule:&Value,input:&Value)->Vec<Value>{let Some(conditions)=rule["contract"]["conditions"].as_array()else{return vec![];};let mut x=input.clone();for _ in 0..conditions.len(){for c in conditions{if meaning::condition_covers(c,&x){continue;}let Some(op)=c["operator"].as_str()else{continue;};let wanted=if let Some(v)=c.get("valueExpression"){at(&x,&v["path"]).cloned()}else{c.get("value").cloned()};if let Some(wanted)=wanted.and_then(|v|nearest(&v,op)){let _=assign(&mut x,&c["path"],wanted);}}}if x!=*input&&meaning::covers(rule,&x){vec![x]}else{vec![]}}
