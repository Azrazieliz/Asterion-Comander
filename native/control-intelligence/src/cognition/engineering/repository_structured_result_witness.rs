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
fn comparisons<'a>(e:&'a Value,out:&mut Vec<&'a Value>){if e["op"]=="comparison"{out.push(e);}match e{Value::Object(o)=>for(k,v)in o{if !matches!(k.as_str(),"shape"|"sourceSpan"|"path"){comparisons(v,out);}},Value::Array(a)=>for v in a{comparisons(v,out);},_=>{}}}
fn cardinality_target(v:&Value,op:&str,truth:bool)->Option<usize>{if let Some(target)=compare_value(v,op,truth).and_then(|v|exact_integer(&v)).and_then(|v|usize::try_from(v).ok()){return Some(target);}let n=v.as_f64()?;let effective=if truth{op}else{match op{"eq"=>"ne","ne"=>"eq","gt"=>"le","ge"=>"lt","lt"=>"ge","le"=>"gt",_=>return None}};let k=match effective{"eq" if n.fract()==0.0=>n,"ne"=>if n==0.0{1.0}else{0.0},"gt"=>n.floor()+1.0,"ge"=>n.ceil(),"lt"=>n.ceil()-1.0,"le"=>n.floor(),_=>return None};if !k.is_finite()||k<0.0||k>usize::MAX as f64{return None;}Some(k as usize)}
fn cardinality_witness(comparison:&Value,input:&Value)->Vec<Value>{let mut out=vec![];let Some(operator)=comparison["operator"].as_str()else{return out;};
 for (aggregate,bound,operator)in [(&comparison["left"],&comparison["right"],Some(operator)),(&comparison["right"],&comparison["left"],invert(operator))]{let Some(operator)=operator else{continue;};if aggregate["op"]!="collection-result"||!matches!(aggregate["operator"].as_str(),Some("count"|"length"))||aggregate["collection"]["op"]!="input-field"{continue;}let path=&aggregate["collection"]["path"];let Some(rows)=result_rows(input,path)else{continue;};let Some(example)=rows.first()else{continue;};let Some(limit)=current(bound,input,&Value::Null)else{continue;};let fixed_length=aggregate["collection"]["shape"]["length"].as_u64().and_then(|n|usize::try_from(n).ok());let predicate=&aggregate["predicate"];
  for truth in [false,true]{let Some(target)=cardinality_target(&limit,operator,truth)else{continue;};let total=fixed_length.unwrap_or(target);if target>total||predicate.is_null()&&target!=total{continue;}
   // This is a probe storage allowance derived from the actual original
   // input, not a bound on the compiled collection computation. An
   // expensive witness is simply not fabricated in the current probe.
   let allowance=input.to_string().len().saturating_mul(64).max(64*1024);if example.to_string().len().max(1).checked_mul(total).is_none_or(|cost|cost>allowance){continue;}
   let mut result=input.clone();let mut resized=Vec::new();if resized.try_reserve_exact(total).is_err(){continue;}let mut ok=true;
   for i in 0..total{let row=rows.get(i).cloned().unwrap_or_else(||example.clone());if predicate.is_null(){resized.push(row);}else{let Some(next)=solve(predicate,State{input:result.clone(),row},i<target,0).into_iter().next()else{ok=false;break;};result=next.input;resized.push(next.row);}}
   if !ok||assign(&mut result,path,json!(resized)).is_none(){continue;}if true_value(comparison,&result,&Value::Null)==Some(truth){out.push(result);}
  }
 }out
}
fn order_nodes<'a>(e:&'a Value,out:&mut Vec<&'a Value>){if e["op"]=="ordering-result"{out.push(e);}match e{Value::Object(o)=>for(k,v)in o{if !matches!(k.as_str(),"shape"|"sourceSpan"|"path"){order_nodes(v,out);}},Value::Array(a)=>for v in a{order_nodes(v,out);},_=>{}}}
fn order_witness(e:&Value,input:&Value)->Vec<Value>{if e["collection"]["op"]!="input-field"{return vec![];}let path=&e["collection"]["path"];let Some(rows)=result_rows(input,path)else{return vec![];};let mut out=vec![];let mut reverse=rows.clone();reverse.reverse();let mut rotated=rows.clone();if !rotated.is_empty(){rotated.rotate_left(1);}for values in [reverse,rotated]{let mut x=input.clone();if assign(&mut x,path,json!(values)).is_some(){out.push(x);}}if e["limit"]["op"]=="input-field"{for n in [0,1,rows.len().saturating_sub(1),rows.len(),rows.len().saturating_add(1)]{let mut x=input.clone();if assign(&mut x,&e["limit"]["path"],json!(n)).is_some(){out.push(x);}}}out}
pub(super) fn acquire(expression:&Value,input:&Value)->Vec<Value>{
 let mut candidates=vec![];let mut nodes=vec![];collect(expression,&mut nodes);let mut ordering=vec![];order_nodes(expression,&mut ordering);for node in ordering{candidates.extend(order_witness(node,input));}let mut thresholds=vec![];comparisons(expression,&mut thresholds);for threshold in thresholds{candidates.extend(cardinality_witness(threshold,input));}
 // A documented `whether ...` output itself is a Boolean computation.
 // Contrast its actual original argument paths directly, independent of
 // the source implementation's result; no empty collection is required.
 if expression["shape"]["kind"]=="boolean"{for truth in [false,true]{for state in solve(expression,State{input:input.clone(),row:Value::Null},truth,0){candidates.push(state.input);}}}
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
