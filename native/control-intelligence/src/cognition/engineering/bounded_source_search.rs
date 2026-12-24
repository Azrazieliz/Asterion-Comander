//! Shared exact-state bounded shortest-path synthesis. Transition semantics,
//! admissibility, goal, and action receipt expressions are supplied by the
//! independent source skill composition, never by a handwritten domain.
use super::*;
fn append(x:Value,y:Value)->Value{json!({"op":"concat","args":[x,{"op":"array","items":[y]}]})}
fn len(x:Value)->Value{json!({"op":"length","value":x})}
fn and(xs:Vec<Value>)->Value{json!({"op":"and","items":xs})}
fn status(name:&str)->Value{c(json!({"status":name,"cost":null,"actions":[],"states":[]}))}
pub(super) fn build(initial:Value,actions:Value,allowed:Value,transition:Value,initial_goal:Value,successor_goal:Value,receipt:Value,maximum:usize,functions:&BTreeMap<String,Value>)->Result<Value,String>{
 let start=rec(vec![("state",v("initial")),("actions",c(json!([]))),("states",json!({"op":"array","items":[v("initial")]}))]);
 let start=letv("start",start,rec(vec![("frontier",json!({"op":"array","items":[v("start")]})),("seen",json!({"op":"array","items":[v("initial")]})),("solution",iff(initial_goal,v("start"),c(Value::Null)))]));
 let new=rec(vec![("state",v("next")),("actions",append(g(v("node"),"actions"),receipt)),("states",append(g(v("node"),"states"),v("next")))]);
 let acc=v("layer");let insert=letv("new",new,rec(vec![("frontier",append(g(acc.clone(),"frontier"),v("new"))),("seen",append(g(acc.clone(),"seen"),v("next"))),("solution",iff(successor_goal,v("new"),g(acc.clone(),"solution")))]));
 let one=iff(cmp("ne",g(acc.clone(),"solution"),c(Value::Null)),acc.clone(),letv("next",transition,iff(cmp("in",v("next"),g(acc.clone(),"seen")),acc.clone(),insert)));
 let expand=fold(v("actions"),v("next_layer"),"action","layer",one);
 let round=fold(g(v("search"),"frontier"),rec(vec![("frontier",c(json!([]))),("seen",g(v("search"),"seen")),("solution",c(Value::Null))]),"node","next_layer",expand);
 let iteration=json!({"op":"iterate","stateName":"search","indexName":"ordinal","initial":start,"maximum":c(json!(maximum)),"condition":and(vec![cmp("ne",len(g(v("search"),"frontier")),c(json!(0))),cmp("eq",g(v("search"),"solution"),c(Value::Null))]),"body":round});
 let solution=g(g(v("done"),"state"),"solution");let output=iff(cmp("ne",solution.clone(),c(Value::Null)),rec(vec![("status",c(json!("planned"))),("cost",len(g(solution.clone(),"actions"))),("actions",g(solution.clone(),"actions")),("states",g(solution,"states"))]),iff(cmp("eq",len(g(g(v("done"),"state"),"frontier")),c(json!(0))),status("unreachable"),status("horizon_exhausted")));
 let body=letv("initial",initial,letv("actions",actions,iff(allowed,letv("done",iteration,output),status("invalid"))));
 let p=program(body,functions);analysis::pure_closed(&p)?;Ok(p)
}
