//! Native conditional relation enumeration. The same source-qualified
//! relational variables can describe a set of currently inferred concrete
//! conclusions, rather than only testing a supplied grounded outcome.
//! Query variables are original runtime terms and must share exact raw
//! identity at every occurrence. Non-firing remains absence of proof.
use super::{Atom,Rule,variable,atom_vars,atom_pattern,raw_match,Value,json,BTreeMap,BTreeSet,c,v,g,cmp,iff,and,singleton,append,letv,fold,matching};

fn exact(a:Value,b:Value)->Value{g(matching(json!({"op":"array","items":[a,b]}),json!([{"$var":"relation_exact_identity"},{"$var":"relation_exact_identity"}])),"matched")}
fn typed(x:Value,t:&str)->Value{g(matching(x,json!({"$var":"relation_typed_value","$type":t})),"matched")}
fn length(x:Value)->Value{json!({"op":"length","value":x})}
fn at(x:Value,k:Value)->Value{json!({"op":"at","value":x,"key":k})}
fn record(fields:BTreeMap<String,Value>)->Value{json!({"op":"record","fields":fields})}
fn boolean_state(ok:Value,bindings:Value)->Value{record(BTreeMap::from([("ok".into(),ok),("bindings".into(),bindings)]))}
fn call(name:&str,args:Vec<Value>)->Value{json!({"op":"call","name":name,"args":args})}
fn has_key(object:Value,key:Value)->Value{fold(json!({"op":"keys","value":object}),c(json!(false)),"query_key","query_key_found",json!({"op":"or","items":[v("query_key_found"),exact(v("query_key"),key)]}))}
const UNIFY:&str="source_relation_grounded_query_unifier";
/// General native runtime query matcher with one grounded side. Only exact
/// one-field variable objects are variables; arbitrary other object keys
/// remain original literal record fields. State is transactional: failed
/// alternatives are discarded, not returned as partial bindings.
fn query_unifier()->Value{
 let pattern=v("pattern");let actual=v("actual");let state=v("state");let bindings=g(state.clone(),"bindings");
 let fail=boolean_state(c(json!(false)),bindings.clone());
 let is_variable=iff(typed(pattern.clone(),"object"),iff(cmp("eq",length(pattern.clone()),c(json!(1))),
   iff(has_key(pattern.clone(),c(json!("var"))),iff(typed(g(pattern.clone(),"var"),"string"),cmp("gt",length(g(pattern.clone(),"var")),c(json!(0))),c(json!(false))),c(json!(false))),c(json!(false))),c(json!(false)));
 let name=g(pattern.clone(),"var");
 let new_binding=json!({"op":"object","entries":{"op":"array","items":[{"op":"array","items":[name.clone(),actual.clone()]}]}});
 let bind=iff(has_key(bindings.clone(),name.clone()),boolean_state(exact(at(bindings.clone(),name),actual.clone()),bindings.clone()),
   boolean_state(c(json!(true)),json!({"op":"merge","replace":false,"args":[bindings.clone(),new_binding]})));
 let array_body=iff(g(v("query_array_state"),"ok"),call(UNIFY,vec![v("query_item"),at(actual.clone(),v("index_query_item")),v("query_array_state")]),v("query_array_state"));
 let array=iff(typed(actual.clone(),"array"),iff(cmp("eq",length(pattern.clone()),length(actual.clone())),
   fold(pattern.clone(),state.clone(),"query_item","query_array_state",array_body),fail.clone()),fail.clone());
 let key=g(v("query_entry"),"0");let value=g(v("query_entry"),"1");
 let object_body=iff(g(v("query_object_state"),"ok"),iff(has_key(actual.clone(),key.clone()),
   call(UNIFY,vec![value,at(actual.clone(),key),v("query_object_state")]),boolean_state(c(json!(false)),g(v("query_object_state"),"bindings"))),v("query_object_state"));
 let object=iff(typed(actual.clone(),"object"),iff(cmp("eq",length(pattern.clone()),length(actual.clone())),
   fold(json!({"op":"entries","value":pattern.clone()}),state.clone(),"query_entry","query_object_state",object_body),fail.clone()),fail.clone());
 let scalar=boolean_state(exact(pattern.clone(),actual),bindings);
 let result=iff(g(state.clone(),"ok"),iff(is_variable,bind,iff(typed(pattern.clone(),"array"),array,iff(typed(pattern,"object"),object,scalar))),state);
 json!({"parameters":["pattern","actual","state"],"body":result})
}
fn grounded_term(x:&Value,names:&BTreeMap<String,String>,env:&str,depth:usize)->Result<Value,String>{
 if depth>128{return Err("E_RESOURCE: native relational conclusion term nesting".into());}
 if let Some(name)=variable(x){return Ok(g(v(env),names.get(name).ok_or("E_INTEGRITY: unknown conclusion variable slot")?));}
 Ok(match x{
  Value::Array(a)=>json!({"op":"array","items":a.iter().map(|t|grounded_term(t,names,env,depth+1)).collect::<Result<Vec<_>,_>>()?}),
  Value::Object(o)=>record(o.iter().map(|(k,t)|Ok((k.clone(),grounded_term(t,names,env,depth+1)?))).collect::<Result<BTreeMap<_,_>,String>>()?),
  _=>c(x.clone())
 })
}
fn conclusion(rule:&Rule,names:&BTreeMap<String,String>,env:&str)->Result<Value,String>{
 Ok(record(BTreeMap::from([("predicate".into(),c(json!(rule.conclusion.predicate))),("negative".into(),c(json!(rule.conclusion.negative))),("arguments".into(),json!({"op":"array","items":rule.conclusion.arguments.iter().map(|v|grounded_term(v,names,env,0)).collect::<Result<Vec<_>,_>>()?}))])))
}
/// Input is {"facts":[exact grounded source atoms],"query":original atom
/// possibly containing native logical variables}. Output is distinct exact
/// inferred ground atoms in deterministic first-premise proof order.
pub(super) fn compile(rule:&Rule,proof_bindings:bool)->Result<Value,String>{
 super::super::validate_rule(rule)?;
 let variables=std::iter::once(&rule.conclusion).chain(rule.premises.iter()).flat_map(atom_vars).collect::<BTreeSet<_>>();
 let names=variables.into_iter().enumerate().map(|(i,n)|(n,format!("slot_{i}"))).collect::<BTreeMap<_,_>>();
 let mut known=BTreeSet::new();let mut envs=c(json!([{}]));let mut functions=BTreeMap::from([(UNIFY.to_owned(),query_unifier())]);
 for (i,premise) in rule.premises.iter().enumerate(){
  let next=atom_vars(premise);let mut fields=BTreeMap::new();let mut checks=vec![];
  for name in known.union(&next){let slot=&names[name];let old=g(v("environment"),slot);let new=g(g(v("row_match"),"bindings"),slot);if known.contains(name)&&next.contains(name){checks.push(exact(old.clone(),new.clone()));}fields.insert(slot.clone(),if known.contains(name){old}else{new});}
  let matched=if raw_match::requires_explicit(premise){raw_match::atom(v("fact"),premise,&names)?}else{matching(v("fact"),atom_pattern(premise,&names)?)};
  let inner=letv("row_match",matched,iff(g(v("row_match"),"matched"),iff(and(checks),append(v("inner"),record(fields)),v("inner")),v("inner")));
  let joined=fold(v("environments"),c(json!([])),"environment","outer",fold(v("facts"),v("outer"),"fact","inner",inner));
  let name=format!("source_relation_enumeration_join_{i}");functions.insert(name.clone(),json!({"parameters":["environments","facts"],"body":joined}));
  envs=call(&name,vec![envs,v("facts")]);known.extend(next);
 }
 let candidate=conclusion(rule,&names,"proof_environment")?;
 let matched=call(UNIFY,vec![v("query"),v("current_ground_conclusion"),c(json!({"ok":true,"bindings":{}}))]);
 let result_var=if proof_bindings{"current_proof_row"}else{"current_ground_conclusion"};
 let has_duplicate=fold(v("proof_results"),c(json!(false)),"prior_ground_conclusion","duplicate_ground_conclusion",json!({"op":"or","items":[v("duplicate_ground_conclusion"),exact(v("prior_ground_conclusion"),v(result_var))]}));
 let accept=letv("query_match",matched,iff(g(v("query_match"),"ok"),iff(has_duplicate,v("proof_results"),append(v("proof_results"),v(result_var))),v("proof_results")));
 let body=if proof_bindings{
  let original_bindings=record(names.iter().map(|(name,slot)|(name.clone(),g(v("proof_environment"),slot))).collect());
  let proof=record(BTreeMap::from([("conclusion".into(),v("current_ground_conclusion")),("bindings".into(),original_bindings)]));
  letv("current_ground_conclusion",candidate,letv("current_proof_row",proof,accept))
 }else{letv("current_ground_conclusion",candidate,accept)};
 let results=fold(envs,c(json!([])),"proof_environment","proof_results",body);
 let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,"body":letv("facts",json!({"op":"input","path":"/facts"}),letv("query",json!({"op":"input","path":"/query"}),results))});
 super::super::super::engineering::validate_owned_execution(&program)?;Ok(program)
}
