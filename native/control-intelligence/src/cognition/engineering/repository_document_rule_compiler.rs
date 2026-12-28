//! Sound constructive branch compilation for original source documentary
//! contracts. Exhaustiveness is proved over the exact typed predicate atoms;
//! different distinct atoms are conservatively treated as independent, not
//! guessed to be logically related. This never extrapolates an unsupported
//! `else` or silently prioritizes contradictory overlapping requirements.
use super::*;
#[path="repository_document_rule_logic.rs"]mod logic;
fn field_path(path:&Value,formals:&BTreeSet<String>)->Option<String>{super::path(&json!({"op":"input-field","path":path}),formals,None)}
fn presence(path:&Value,formals:&BTreeSet<String>)->Option<String>{let keys=path.as_array()?;let(base,rest)=keys.split_first()?;let base=base.as_str()?;if !formals.contains(base){return None;}let mut current=base.to_owned();let mut checks=vec![];for key in rest{let key=json!(key.as_str()?);checks.push(format!("({key} in {current})"));current.push_str(&format!("[{key}]"));}Some(if checks.is_empty(){"True".into()}else{format!("({})",checks.join(" and "))})}
fn guard(rule:&Value,formals:&BTreeSet<String>)->Option<String>{let mut atoms=vec![];for c in rule["contract"]["conditions"].as_array()?{let p=&c["path"];let op=c["operator"].as_str()?;if matches!(op,"present"|"absent"){let present=presence(p,formals)?;atoms.push(if op=="present"{present}else{format!("(not {present})")});continue;}let lhs=field_path(p,formals)?;let rhs=if let Some(v)=c.get("valueExpression"){field_path(&v["path"],formals)?}else{super::literal(c.get("value")?)};let op=match op{"eq"=>"==","ne"=>"!=","gt"=>">","ge"=>">=","lt"=>"<","le"=>"<=",_=>return None};atoms.push(format!("({lhs} {op} {rhs})"));}Some(if atoms.is_empty(){"True".into()}else{atoms.join(" and ")})}
fn result(rule:&Value,formals:&BTreeSet<String>,fresh_name:&str)->Option<String>{let b=&rule["contract"];if b.get("expectedSourceException").is_some()||b.get("expectedReferenceObservation").is_some(){return None;}if let Some(e)=b.get("expectedOutputExpression"){super::emit(e,formals,None,0,fresh_name)}else{Some(super::literal(b.get("expectedOutput")?))}}
pub(super) fn compile(rules:&[Value],formals:&BTreeSet<String>,fresh_name:&str,projection:&Value,memory:u64,c:&AtomicBool)->Option<(String,Value)>{let proof=logic::prove(rules,projection,memory,c)?;
 // The final branch is justified by formal coverage, not an invented
 // default. Any earlier branch can match only equivalent output or a
 // mutually exclusive actual requirement.
 let mut branches=vec![];for r in rules{branches.push((guard(r,formals)?,result(r,formals,fresh_name)?));}let (_,mut expression)=branches.pop()?;for (guard,output) in branches.into_iter().rev(){expression=format!("(({output}) if ({guard}) else ({expression}))");}
 Some((expression,proof))
}
pub(super) fn witness(rule:&Value,input:&Value)->Vec<Value>{logic::witness(rule,input)}
