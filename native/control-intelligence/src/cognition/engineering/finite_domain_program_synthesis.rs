//! General finite-domain constrained program synthesis. The generated
//! executable search is an actual native IR composition over supplied
//! source-derived domain, prefix constraint, completion, objective, and
//! optional sound bound functions. No target domain implementation is
//! embedded. Different original constraints yield different executable
//! functions and search semantics; direct source backend lowers the IR.
use super::*;
pub(crate) fn c(value:Value)->Value{json!({"op":"const","value":value})}
pub(crate) fn v(name:&str)->Value{json!({"op":"var","name":name})}
pub(crate) fn g(value:Value,path:&str)->Value{json!({"op":"get","value":value,"path":path})}
pub(crate) fn at(value:Value,key:Value)->Value{json!({"op":"at","value":value,"key":key})}
pub(crate) fn len(value:Value)->Value{json!({"op":"length","value":value})}
pub(crate) fn int(op:&str,a:Value,b:Value)->Value{json!({"op":"integer","operator":op,"args":[a,b]})}
pub(crate) fn cmp(op:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":op,"args":[a,b]})}
pub(crate) fn and(items:Vec<Value>)->Value{if items.is_empty(){c(json!(true))}else{json!({"op":"and","items":items})}}
pub(crate) fn iff(condition:Value,yes:Value,no:Value)->Value{json!({"op":"if","condition":condition,"then":yes,"else":no})}
pub(crate) fn cat(a:Value,b:Value)->Value{json!({"op":"concat","args":[a,b]})}
pub(crate) fn arr(items:Vec<Value>)->Value{json!({"op":"array","items":items})}
pub(crate) fn rec(fields:Vec<(&str,Value)>)->Value{json!({"op":"record","fields":fields.into_iter().collect::<BTreeMap<_,_>>()})}
pub(crate) fn call(name:&str,args:Vec<Value>)->Value{json!({"op":"call","name":name,"args":args})}
pub(crate) fn range(start:Value,end:Value)->Value{json!({"op":"range","start":start,"end":end})}
pub(crate) fn fold(value:Value,initial:Value,item:&str,acc:&str,body:Value)->Value{json!({"op":"fold","value":value,"initial":initial,"itemName":item,"indexName":format!("{item}_index"),"accumulatorName":acc,"body":body})}
pub(crate) fn map(value:Value,item:&str,body:Value)->Value{json!({"op":"map","value":value,"itemName":item,"indexName":format!("{item}_index"),"body":body})}
pub(crate) fn filter(value:Value,item:&str,index:&str,body:Value)->Value{json!({"op":"filter","value":value,"itemName":item,"indexName":index,"body":body})}
pub(crate) fn bind(bindings:Vec<(&str,Value)>,body:Value)->Value{json!({"op":"let","bindings":bindings.into_iter().map(|(name,value)|json!({"name":name,"value":value})).collect::<Vec<_>>(),"body":body})}
pub(crate) fn fun(params:&[&str],body:Value)->Value{json!({"parameters":params,"body":body})}
pub(crate) struct ConstraintSpec{
 pub domain:Value,pub admit:Value,pub complete:Value,pub score:Value,pub bound:Option<Value>,pub prefix:Value,pub extra:BTreeMap<String,Value>,
}
fn better()->Value{
 let a=v("lhs_score");let b=v("rhs_score");let x=at(a.clone(),v("dimension"));let y=at(b,v("dimension"));
 let compare=iff(cmp("gt",x.clone(),y.clone()),c(json!(1)),iff(cmp("lt",x,y),c(json!(-1)),c(json!(0))));
 let transition=iff(cmp("ne",v("ordering"),c(json!(0))),v("ordering"),compare);
 cmp("gt",fold(range(c(json!(0)),len(a)),c(json!(0)),"dimension","ordering",transition),c(json!(0)))
}
pub(crate) fn compile(spec:ConstraintSpec,maximum:u64)->Result<Value,String>{
 if maximum==0||maximum>1_000_000{return Err("E_RESOURCE: bounded original finite search admission".into());}
 let mut fs=spec.extra;
 let has_bound=spec.bound.is_some();
 for(name,body)in [("finite_domain",spec.domain),("finite_admit",spec.admit),("finite_complete",spec.complete),("finite_score",spec.score)]{if fs.insert(name.into(),fun(&["prefix"],body)).is_some(){return Err("E_SCOPE: original finite constraint function identity collision".into());}}
 if let Some(bound)=spec.bound{if fs.insert("finite_upper_bound".into(),fun(&["prefix"],bound)).is_some(){return Err("E_SCOPE: original finite bound identity collision".into());}}
 if fs.insert("finite_lex_better".into(),fun(&["lhs_score","rhs_score"],better())).is_some(){return Err("E_SCOPE: original finite objective ordering identity collision".into());}
 let state=v("search_state");let frontier=g(state.clone(),"/frontier");let best=g(state.clone(),"/best");let score=g(state.clone(),"/score");let found=g(state.clone(),"/found");let prefix=v("current_prefix");
 let next_state=|frontier:Value,best:Value,score:Value,found:Value|rec(vec![("frontier",frontier),("best",best),("score",score),("found",found)]);
 let tail=v("frontier_tail");let candidate_score=v("candidate_score");
 let winner=bind(vec![("candidate_score",call("finite_score",vec![prefix.clone()]))],iff(iff(found.clone(),call("finite_lex_better",vec![candidate_score.clone(),score.clone()]),c(json!(true))),next_state(tail.clone(),prefix.clone(),candidate_score,c(json!(true))),next_state(tail.clone(),best.clone(),score.clone(),found.clone())));
 let child=v("child_prefix");let valid=call("finite_admit",vec![child.clone()]);
 let competitive=if has_bound{iff(found.clone(),call("finite_lex_better",vec![call("finite_upper_bound",vec![child.clone()]),score.clone()]),c(json!(true)))}else{c(json!(true))};
 let expansion=fold(call("finite_domain",vec![prefix.clone()]),tail.clone(),"choice","pending",bind(vec![("child_prefix",cat(prefix.clone(),arr(vec![v("choice")])) )],iff(and(vec![valid,competitive]),cat(v("pending"),arr(vec![child])),v("pending"))));
 let step=bind(vec![("last_index",int("sub",len(frontier.clone()),c(json!(1)))),("current_prefix",at(frontier.clone(),v("last_index"))),("frontier_tail",filter(frontier.clone(),"pending_prefix","pending_index",cmp("lt",v("pending_index"),v("last_index"))))],iff(call("finite_complete",vec![prefix]),winner,next_state(expansion,best,score,found)));
 let initial=rec(vec![("frontier",arr(vec![spec.prefix])),("best",c(Value::Null)),("score",arr(vec![])),("found",c(json!(false)))]);
 let search=json!({"op":"iterate","initial":initial,"maximum":c(json!(maximum)),"stateName":"search_state","indexName":"search_iteration","condition":cmp("gt",len(frontier),c(json!(0))),"body":step});
 let p=super::program(search,&fs);super::analysis::pure_closed(&p)?;Ok(p)
}
