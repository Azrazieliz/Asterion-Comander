//! Construct contrastive typed witnesses for documented collection relations.
//! No observed output is used. Each proposed mutation changes only an exact
//! source argument or collection element identified by the requirement.
use super::{eval,exact_integer,integer_value};
use serde_json::{json,Value};use std::collections::BTreeSet;
fn assign(x:&mut Value,path:&Value,v:Value)->Option<()>{let mut a=x;for key in path.as_array()?{a=a.get_mut(key.as_str()?)?;}*a=v;Some(())}
fn current(e:&Value,input:&Value,row:&Value)->Option<Value>{eval(e,input,Some(row),0)}
fn true_value(e:&Value,input:&Value,row:&Value)->Option<bool>{current(e,input,row)?.as_bool()}
fn compare_value(v:&Value,op:&str,truth:bool)->Option<Value>{
 let effective=if truth{op}else{match op{"eq"=>"ne","ne"=>"eq","gt"=>"le","ge"=>"lt","lt"=>"ge","le"=>"gt",_=>return None}};
 match effective{"eq"|"ge"|"le"=>Some(v.clone()),"ne"=>match v{Value::Bool(b)=>Some(json!(!b)),Value::String(s)=>Some(json!(format!("{s}_different"))),Value::Null=>Some(json!(false)),Value::Number(_)=>compare_value(v,"gt",true).or_else(||compare_value(v,"lt",true)),_=>None},"gt"|"lt"=>{
  let direction=if effective=="gt"{1}else{-1};if let Some(n)=exact_integer(v){return integer_value(n.checked_add(direction)?);}let n=v.as_f64()?;let delta=(n.abs()*f64::EPSILON*2.0).max(1.0);let v=if direction>0{n+delta}else{n-delta};v.is_finite().then(||json!(v))},_=>None}
}
fn invert(op:&str)->Option<&str>{Some(match op{"gt"=>"lt","lt"=>"gt","ge"=>"le","le"=>"ge","eq"=>"eq","ne"=>"ne",_=>return None})}
#[derive(Clone)]struct State{input:Value,row:Value}
fn set(mut s:State,e:&Value,v:Value)->Option<State>{match e["op"].as_str()?{"row-field"=>assign(&mut s.row,&e["path"],v)?,"input-field"=>assign(&mut s.input,&e["path"],v)?,_=>return None};Some(s)}
fn solve(e:&Value,s:State,truth:bool,depth:usize)->Vec<State>{
 if depth>20{return vec![];}if true_value(e,&s.input,&s.row)==Some(truth){return vec![s];}
 let mut out=vec![];match e["op"].as_str(){
 Some("row-field"|"input-field")=>{if let Some(s)=set(s,e,json!(truth)){out.push(s);}},
 Some("logic-not")=>out.extend(solve(&e["value"],s,!truth,depth+1)),
 Some("logic-and"|"logic-or")=>{
  let both=e["op"]=="logic-and"&&truth||e["op"]=="logic-or"&&!truth;
  if both{for first in solve(&e["left"],s.clone(),truth,depth+1){out.extend(solve(&e["right"],first,truth,depth+1));}for first in solve(&e["right"],s,truth,depth+1){out.extend(solve(&e["left"],first,truth,depth+1));}}
  else{out.extend(solve(&e["left"],s.clone(),truth,depth+1));out.extend(solve(&e["right"],s,truth,depth+1));}
 },Some("comparison")=>{let Some(k)=e["operator"].as_str()else{return vec![];};for (a,b,k) in [(&e["left"],&e["right"],Some(k)),(&e["right"],&e["left"],invert(k))]{if let(Some(k),Some(v))=(k,current(b,&s.input,&s.row)){if let Some(v)=compare_value(&v,k,truth){if let Some(next)=set(s.clone(),a,v){out.push(next);}}}}},_=>{}
 }
 out.retain(|s|true_value(e,&s.input,&s.row)==Some(truth));let mut seen=BTreeSet::new();out.retain(|s|seen.insert((s.input.to_string(),s.row.to_string())));out.truncate(8);out
}
fn collect<'a>(e:&'a Value,out:&mut Vec<&'a Value>){if e["op"]=="collection-result"&&e["collection"]["op"]=="input-field"&&!e["predicate"].is_null(){out.push(e);}match e{Value::Object(o)=>for(k,v)in o{if !matches!(k.as_str(),"shape"|"sourceSpan"|"path"|"value"){collect(v,out);}else if k=="value"&&v.get("op").is_some(){collect(v,out);}},Value::Array(a)=>for v in a{collect(v,out);},_=>{}}}
fn result_rows(input:&Value,path:&Value)->Option<Vec<Value>>{let rows=super::at_path(input,path)?.as_array()?;Some(rows.clone())}
pub(super) fn acquire(expression:&Value,input:&Value)->Vec<Value>{
 let mut candidates=vec![];let mut nodes=vec![];collect(expression,&mut nodes);
 for n in nodes{let path=&n["collection"]["path"];let Some(rows)=result_rows(input,path)else{continue;};if rows.is_empty(){continue;}let pred=&n["predicate"];
  // Contrast the same exact generated source shape, including mixed
  // selected/unselected rows and all-selected/all-excluded populations.
  for (i,row) in rows.iter().enumerate(){for truth in [false,true]{let variants=solve(pred,State{input:input.clone(),row:row.clone()},truth,0);for s in variants{
    let Some(mut updated)=result_rows(&s.input,path)else{continue;};if updated.len()!=rows.len(){continue;}updated[i]=s.row;let mut result=s.input;if assign(&mut result,path,json!(updated)).is_some(){candidates.push(result);}
   }}}
  for (wanted_a,wanted_b) in [(true,true),(false,false),(true,false),(false,true)]{let mut result=input.clone();let mut succeeded=true;for i in 0..rows.len(){let Some(mut current)=result_rows(&result,path)else{succeeded=false;break;};let truth=if i%2==0{wanted_a}else{wanted_b};let Some(s)=solve(pred,State{input:result.clone(),row:current[i].clone()},truth,0).into_iter().next()else{succeeded=false;break;};current[i]=s.row;result=s.input;if assign(&mut result,path,json!(current)).is_none(){succeeded=false;break;}}
   if succeeded{if let Some(current)=result_rows(&result,path){if current.iter().enumerate().all(|(i,row)|true_value(pred,&result,row)==Some(if i%2==0{wanted_a}else{wanted_b})){candidates.push(result);}}}}
 }
 let mut seen=BTreeSet::new();let baseline=input.to_string();candidates.retain(|x|x.to_string()!=baseline&&seen.insert(x.to_string()));candidates.truncate(32);candidates
}
