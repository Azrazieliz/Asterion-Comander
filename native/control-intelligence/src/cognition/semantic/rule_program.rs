//! Lower source-induced conditional relational rules into the shared owned
//! executable language. Exact structural matches, explicit signed premises
//! and equality joins implement grounded entailment; false means no proof,
//! never a negative observation. No external calls or state mutation.
use super::{Atom,Rule,variable,variables};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
#[path="rule_raw_match.rs"] mod raw_match;
#[path="rule_query_results.rs"] mod query_results;

fn c(v:Value)->Value{json!({"op":"const","value":v})}
fn v(n:&str)->Value{json!({"op":"var","name":n})}
fn g(base:Value,k:&str)->Value{json!({"op":"get","value":base,"path":format!("/{}",k.replace('~',"~0").replace('/',"~1"))})}
fn cmp(op:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":op,"args":[a,b]})}
fn iff(condition:Value,yes:Value,no:Value)->Value{json!({"op":"if","condition":condition,"then":yes,"else":no})}
fn and(xs:Vec<Value>)->Value{if xs.is_empty(){c(json!(true))}else{json!({"op":"and","items":xs})}}
fn singleton(x:Value)->Value{json!({"op":"array","items":[x]})}
fn append(x:Value,y:Value)->Value{json!({"op":"concat","args":[x,singleton(y)]})}
fn letv(name:&str,value:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":name,"value":value}],"body":body})}
fn fold(collection:Value,initial:Value,item:&str,acc:&str,body:Value)->Value{json!({"op":"fold","value":collection,"initial":initial,"itemName":item,"indexName":format!("index_{item}"),"accumulatorName":acc,"body":body})}
fn pattern(x:&Value,names:&BTreeMap<String,String>)->Result<Value,String>{
 if let Some(n)=variable(x){return Ok(json!({"$var":names.get(n).ok_or("E_STATE: unresolved rule variable")?}));}
 match x{
 Value::Array(a)=>Ok(Value::Array(a.iter().map(|x|pattern(x,names)).collect::<Result<_,_>>()?)),
 Value::Object(o)=>{if o.contains_key("$var")||o.contains_key("$subset"){return Err("E_TYPE: reserved native pattern keys cannot be lowered losslessly".into());}Ok(Value::Object(o.iter().map(|(k,x)|Ok((k.clone(),pattern(x,names)?))).collect::<Result<_,String>>()?))},
 _=>Ok(x.clone())}
}
fn atom_pattern(a:&Atom,names:&BTreeMap<String,String>)->Result<Value,String>{Ok(json!({"predicate":a.predicate,"negative":a.negative,"arguments":a.arguments.iter().map(|x|pattern(x,names)).collect::<Result<Vec<_>,_>>()?}))}
fn atom_vars(a:&Atom)->BTreeSet<String>{a.arguments.iter().flat_map(variables).collect()}
fn matching(value:Value,p:Value)->Value{json!({"op":"match","value":value,"pattern":p})}
/// Program input is exact canonical grounded atoms (facts, query). Callers
/// must admit original atom source and verify groundness before execution.
/// The query polarity is the rule conclusion polarity, not an outcome label.
pub(in crate::cognition) fn compile_rule(rule:&Rule)->Result<Value,String>{compile_rule_version(rule,3)}
/// Return exact current grounded conditional conclusions, not world truth.
pub(in crate::cognition) fn compile_query_results(rule:&Rule)->Result<Value,String>{query_results::compile(rule,false)}
/// Return actual current rule-variable assignments with each ground proof.
pub(in crate::cognition) fn compile_query_proof_bindings(rule:&Rule)->Result<Value,String>{query_results::compile(rule,true)}
/// Version one used canonical compare equality across premise rows, even
/// though native semantic unification uses exact JSON-value identity.
/// Existing source-qualified programs remain reopenable by exact digest;
/// new candidates use repeated-variable exact identity. Version three also
/// lowers arbitrary source record keys through explicit raw structure checks,
/// retaining the existing efficient pattern for ordinary safe source schemas.
pub(super) fn compile_rule_version(rule:&Rule,version:u8)->Result<Value,String>{
 if !matches!(version,1|2|3){return Err("E_INTEGRITY: unknown native relational program version".into());}
 super::validate_rule(rule)?;
 let variables=std::iter::once(&rule.conclusion).chain(rule.premises.iter()).flat_map(atom_vars).collect::<BTreeSet<_>>();
 let names=variables.into_iter().enumerate().map(|(i,n)|(n,format!("slot_{i}"))).collect::<BTreeMap<_,_>>();
 let mut known=atom_vars(&rule.conclusion);
 let head_match=if version==3&&raw_match::requires_explicit(&rule.conclusion){raw_match::atom(v("query"),&rule.conclusion,&names)?}else{matching(v("query"),atom_pattern(&rule.conclusion,&names)?)};
 let init=letv("head",head_match,iff(g(v("head"),"matched"),singleton(g(v("head"),"bindings")),c(json!([]))));
 let mut functions=BTreeMap::new();let mut envs=init;
 // Separate owned functions avoid embedding increasingly deep copies of
 // previous stages. Each stage joins only matching relation rows.
 for (i,premise) in rule.premises.iter().enumerate(){
 let next=atom_vars(premise);let mut fields=BTreeMap::new();let mut checks=vec![];
 for name in known.union(&next){let slot=&names[name];let old=g(v("environment"),slot);let new=g(g(v("row_match"),"bindings"),slot);if known.contains(name)&&next.contains(name){checks.push(if version==1{cmp("eq",old.clone(),new.clone())}else{g(matching(json!({"op":"array","items":[old.clone(),new.clone()]}),json!([{"$var":"exact_join_identity"},{"$var":"exact_join_identity"}])),"matched")});}fields.insert(slot.clone(),if known.contains(name){old}else{new});}
 let merged=json!({"op":"record","fields":fields});
 let row_match=if version==3&&raw_match::requires_explicit(premise){raw_match::atom(v("fact"),premise,&names)?}else{matching(v("fact"),atom_pattern(premise,&names)?)};
 let inner=letv("row_match",row_match,iff(g(v("row_match"),"matched"),iff(and(checks),append(v("inner"),merged),v("inner")),v("inner")));
 let joined=fold(v("environments"),c(json!([])),"environment","outer",fold(v("facts"),v("outer"),"fact","inner",inner));
 let function=format!("source_relation_join_{i}");functions.insert(function.clone(),json!({"parameters":["environments","facts"],"body":joined}));
 envs=json!({"op":"call","name":function,"args":[envs,v("facts")]});known.extend(next);
 }
 let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,"body":letv("query",json!({"op":"input","path":"/query"}),letv("facts",json!({"op":"input","path":"/facts"}),cmp("gt",json!({"op":"length","value":envs}),c(json!(0)))))});
 super::super::engineering::validate_owned_execution(&program)?;Ok(program)
}
pub(in crate::cognition) fn original_input(facts:&[Atom],query:&Atom)->Result<Value,String>{query.validate(true)?;for fact in facts{fact.validate(true)?;}Ok(json!({"facts":facts,"query":query}))}

/// Reopen only an actual previously qualified program digest. A legacy
/// program is not upgraded in place: a new exact-current candidate requires
/// fresh evidence and remains a separate recoverable mechanism.
pub(in crate::cognition) fn reopen_qualified_rule(rule:&Rule,digest:&str)->Result<Value,String>{
 for version in [3,2,1]{let Ok(p)=compile_rule_version(rule,version)else{continue;};if asterion_store::operative::digest("control.inductive.relational.mechanism",&p).map_err(|e|e.to_string())?==digest{return Ok(p);}}
 Err("E_INTEGRITY: exact previously qualified relational source program changed".into())
}
