//! Active source program falsification inputs. Derived solely from actual
//! original interface values and explicit requirement signals. Expected
//! outcomes remain unknown until independently acquired; candidate predictions
//! are never copied into labels.
use super::*;
fn observed(paths:&mut BTreeSet<String>,value:&Value,path:&str,d:usize){if d>8{return;}paths.insert(path.into());if let Some(row)=value.as_object(){for(k,v)in row{observed(paths,v,&format!("{path}/{}",escape(k)),d+1);}}}
fn scalar(v:&Value)->Vec<Value>{if let Some(n)=v.as_i64(){[n.checked_sub(1),n.checked_add(1),Some(0),Some(99)].into_iter().flatten().map(|n|json!(n)).collect()}else if let Some(s)=v.as_str(){vec![json!(""),json!(format!("{s}!"))]}else if let Some(b)=v.as_bool(){vec![json!(!b)]}else{vec![]}}
fn same_shape(a:&Value,b:&Value)->bool{shape(&[a.clone()])==shape(&[b.clone()])}
pub(super) fn candidates(inputs:&[Value],objective:&str,cap:usize)->Vec<Value>{
 let terms=super::super::repository_autodiscovery::words(objective);let known=inputs.iter().map(Value::to_string).collect::<BTreeSet<_>>();let mut seen=BTreeSet::new();let mut out=vec![];
 let mut add=|score:u64,case:Value,kind:&str,path:&str|{let key=case.to_string();if !known.contains(&key)&&seen.insert(key){out.push((score,json!({"input":case,"derivedFalsificationDimension":kind,"originalTypedInputPath":path,"independentExpectedOutputUnknown":true,"originalSourceBehaviorNotEstablished":true})));}};
 for input in inputs.iter().take(12){let mut paths=BTreeSet::new();observed(&mut paths,input,"",0);
  for path in paths.into_iter().filter(|p|!p.is_empty()).take(32){let Some(v)=input.pointer(&path)else{continue;};
   for s in scalar(v){let mut x=input.clone();*x.pointer_mut(&path).unwrap()=s;add(50,x,"scalar-boundary",&path);}
   if let Some(items)=v.as_array(){
    let mut variants=vec![(80,"empty-collection",vec![])];
    if let Some(first)=items.first(){variants.push((85,"singleton-collection",vec![first.clone()]));let mut double=items.clone();double.push(first.clone());variants.push((if terms.iter().any(|w|matches!(w.as_str(),"distinct"|"unique"|"duplicate")){150}else{90},"duplicate-observed-element",double));}
    if items.len()>1{let mut reversed=items.clone();reversed.reverse();variants.push((if terms.iter().any(|w|matches!(w.as_str(),"order"|"sort"|"rank"|"first"|"last")){150}else{90},"reorder-observed-elements",reversed));variants.push((100,"strict-observed-prefix",items[..items.len()-1].to_vec()));}
    for other in inputs.iter().take(8){if let Some(other)=other.pointer(&path).and_then(Value::as_array){if let(Some(a),Some(b))=(items.first(),other.first()){if same_shape(a,b){let mut combined=items.clone();combined.push(b.clone());if combined.len()<=256{variants.push((100,"combine-distinct-source-observations",combined));}}}}}
    for(score,role,rows)in variants{let mut x=input.clone();*x.pointer_mut(&path).unwrap()=json!(rows);add(score,x,role,&path);}
    if let Some(item)=items.first(){let mut fields=BTreeSet::new();observed(&mut fields,item,"",0);for field in fields.into_iter().take(8){let Some(value)=item.pointer(&field)else{continue;};for change in scalar(value).into_iter().take(2){let mut x=input.clone();let field_path=format!("{path}/0{field}");if let Some(v)=x.pointer_mut(&field_path){*v=change;add(110,x,"nested-element-field-boundary",&field_path);}}}}
   }
  }
 }
 out.sort_by_key(|(score,row)|(std::cmp::Reverse(*score),row["input"].to_string()));out.into_iter().take(cap).map(|(_,v)|v).collect()
}
