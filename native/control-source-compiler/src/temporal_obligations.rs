// Cross-call requirements from original source, not a list of domain names.
// A direct returned value may be valid while its use as a later argument is
// still unqualified. Pin the original use->definition->re-use chain rather
// than treating matching recorded results as proof of the lifecycle.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
fn k(v:&Value)->&str{v["_type"].as_str().unwrap_or("")}
fn names(v:&Value,out:&mut BTreeSet<String>,d:usize){if d>96{return;}match v{Value::Object(o)=>{if k(v)=="Name"&&v["ctx"]["_type"]!="Store"{if let Some(n)=v["id"].as_str(){out.insert(n.to_string());}}for x in o.values(){names(x,out,d+1);}},Value::Array(a)=>for x in a{names(x,out,d+1);},_=>{}}}
fn located(v:&Value,wanted:&Value)->bool{v["lineno"]==wanted["line"]&&v["col_offset"]==wanted["column"]&&v["end_lineno"]==wanted["endLine"]&&v["end_col_offset"]==wanted["endColumn"]}
fn assigns(v:&Value)->Vec<String>{v["targets"].as_array().into_iter().flatten().filter(|v|k(v)=="Name").filter_map(|x|x["id"].as_str().map(str::to_string)).collect()}
fn return_member(v:&Value,root:&str)->Option<String>{if k(v)!="Subscript"||k(&v["slice"])!="Constant"{return None;}let key=v["slice"]["value"].as_str()?;let mut expr=&v["value"];while k(expr)=="Subscript"{expr=&expr["value"];}if k(expr)=="Name"&&expr["id"]==root{Some(key.to_owned())}else{None}}
fn visit<'a>(v:&'a Value,spans:&[Value],stack:&mut Vec<&'a Value>,out:&mut Vec<Value>,d:usize){if d>128{return;}match v{
 Value::Array(a)=>for x in a{visit(x,spans,stack,out,d+1)},Value::Object(o)=>{
 if k(v)=="Call"&&spans.iter().any(|s|located(v,s)){
  let Some(lp)=stack.iter().rev().find(|x|matches!(k(x),"For"|"While"))else{return};let Some(a)=stack.last().filter(|x|k(x)=="Assign"&&x["value"]["lineno"]==v["lineno"]&&x["value"]["col_offset"]==v["col_offset"])else{return};let result=assigns(a);if result.len()!=1{return;}let mut uses=BTreeMap::<String,Vec<u64>>::from([(result[0].clone(),vec![v["lineno"].as_u64().unwrap_or(0)])]);let mut names_as_args=BTreeMap::<String,Vec<usize>>::new();for(i,x)in v["args"].as_array().into_iter().flatten().enumerate(){if k(x)=="Name"{names_as_args.entry(x["id"].as_str().unwrap_or("").to_owned()).or_default().push(i)}}
  // Only unconditional straight-line definitions in an original loop body
  // count. Branchy alias, unknown mutation and dynamic dispatch are not
  // promoted into false loop-carried obligations.
  for stmt in lp["body"].as_array().into_iter().flatten(){let line=stmt["lineno"].as_u64().unwrap_or(0);if line<=v["lineno"].as_u64().unwrap_or(0){continue;}if !matches!(k(stmt),"Assign"|"Expr"){break;}if k(stmt)!="Assign"{continue;}let mut read=BTreeSet::new();names(&stmt["value"],&mut read,0);let found=read.iter().find_map(|s|uses.get(s).cloned());for target in assigns(stmt){uses.remove(&target);if let Some(mut history)=found.clone(){history.push(line);uses.insert(target.clone(),history.clone());for arg in names_as_args.get(&target).into_iter().flatten(){out.push(json!({"argumentIndex":arg,"originalCallResultLocal":result[0],"laterArgumentLocal":target,"sourceLoopLine":lp["lineno"],"sourceDataflowLines":history,"sourceReturnedRecordMember":return_member(&stmt["value"],&result[0]),"originalReturnFeedsLaterCall":true,"outsideObservedSequencesExpectedBehaviorKnown":false}));}}}}
 }
 // Store only ancestors necessary for case/loop analysis, and do not clone
 // entire module bodies into every traversal stack slot.
 let pushed=matches!(k(v),"For"|"While"|"Assign"|"Call"|"FunctionDef"|"With"|"Expr");if pushed{stack.push(v);}
 for x in o.values(){visit(x,spans,stack,out,d+1);}if pushed{stack.pop();}},_=>{}}}
pub fn report(syntax:&Value,observations:&[Value],used:&BTreeSet<usize>,arity:usize)->Value{let mut spans=observations.iter().map(|x|x["sourceCallSpan"].clone()).collect::<Vec<_>>();spans.sort_by_key(Value::to_string);spans.dedup();let mut edges=vec![];visit(syntax,&spans,&mut vec![],&mut edges,0);let uncovered=edges.iter().filter(|e|e["argumentIndex"].as_u64().is_some_and(|i|!used.contains(&(i as usize)))).collect::<Vec<_>>();json!({"schema":"asterion.control.source-temporal-contract-coverage/1","candidateReadsArguments":used,"unusedPositionals":(0..arity).filter(|i|!used.contains(i)).collect::<Vec<_>>(),"originalLoopCarriedCallObligations":edges,"unresolvedUnusedTemporalArguments":uncovered,"completeInteractionSemanticsEstablished":false})}
