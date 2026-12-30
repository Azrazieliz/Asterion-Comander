//! Original sequential algorithms are a state transition relation, not an
//! aggregation name. The owner defines the lexical state identity, initial
//! value, finite ordered input, and arbitrary typed next-state expression.
//! Both final-state and per-step histories share this exact representation.
use super::*;

fn transition_marker(w:&[Token],i:usize)->Option<usize>{
 if phrase(&w[i..],&["update"])||phrase(&w[i..],&["updating"])||phrase(&w[i..],&["set"])||phrase(&w[i..],&["setting"]){Some(i+1)}else if phrase(&w[i..],&["and","update"])||phrase(&w[i..],&["and","set"]){Some(i+2)}else{None}
}
fn assignment_marker(w:&[Token],i:usize)->Option<usize>{if phrase(&w[i..],&["to"])||phrase(&w[i..],&["equals"]){Some(i+1)}else if phrase(&w[i..],&["equal","to"]){Some(i+2)}else{None}}
fn start_marker(w:&[Token],i:usize)->Option<usize>{if phrase(&w[i..],&["starting","with"])||phrase(&w[i..],&["initially","equal","to"]){Some(i+if w[i].word=="starting"{2}else{3})}else if phrase(&w[i..],&["initially"]){Some(i+1)}else{None}}
fn mode(w:&[Token])->Option<(usize,&'static str)>{let forms:&[(&[&str],&str)]=&[(&["final","value","of"],"final"),(&["final","state","of"],"final"),(&["final"],"final"),(&["accumulate"],"final"),(&["reduce","to"],"final"),(&["history","of"],"history"),(&["sequence","of"],"history"),(&["scan"],"history")];forms.iter().find(|(p,_)|phrase(w,p)).map(|(p,m)|(p.len(),*m))}
pub(super) fn is_recurrence(w:&[Token])->bool{let w=clean(w);mode(w).is_some()&&w.iter().enumerate().any(|(i,_)|start_marker(w,i).is_some())&&w.iter().enumerate().any(|(i,_)|binder_at(w,i))&&w.iter().enumerate().any(|(i,_)|transition_marker(w,i).is_some())}
// Infer structural literal state without erasing any observed member roles.
fn literal_shape(v:&Value)->Option<Value>{Some(match v{Value::Null=>json!({"kind":"null"}),Value::Bool(_)=>json!({"kind":"boolean"}),Value::Number(n)=>json!({"kind":if n.is_i64()||n.is_u64(){"integer"}else{"number"}}),Value::String(_)=>json!({"kind":"string"}),Value::Object(o)=>json!({"kind":"record","fields":o.iter().map(|(k,v)|Some((k.clone(),literal_shape(v)?))).collect::<Option<BTreeMap<_,_>>>()?,"additional":false}),Value::Array(a)=>{let item=a.first().and_then(literal_shape)?;if a.iter().any(|v|literal_shape(v).as_ref()!=Some(&item)){return None;}json!({"kind":"array","items":item})}})}
fn compatible(a:&Value,b:&Value)->bool{match(a["kind"].as_str(),b["kind"].as_str()){(Some("record"),Some("record"))=>{let(Some(a),Some(b))=(a["fields"].as_object(),b["fields"].as_object())else{return false;};a.len()==b.len()&&a.iter().all(|(k,v)|b.get(k).is_some_and(|s|compatible(v,s)))},(Some("array"),Some("array"))=>compatible(&a["items"],&b["items"]),(Some("any"),_)|(_,Some("any"))=>false,_=>same_shape(a,b)&&same_shape(b,a)}}
fn scope_alias(w:&[Token],env:&[Bound],projection:&Value)->Option<String>{let name=word_alias(w)?;if env.iter().any(|v|v.alias==name)||projection["shape"]["fields"].get(name).is_some(){None}else{Some(name.into())}}
fn trim_sep(w:&[Token])->&[Token]{let w=clean(w);let mut n=w.len();while n>0&&matches!(w[n-1].word.as_str(),","|"and"){n-=1;}&w[..n]}
fn order(w:&[Token])->(&[Token],bool){for suffix in [&["in","reverse","order"][..],&["from","last","to","first"][..],&["backwards"][..]]{if w.len()>=suffix.len()&&phrase(&w[w.len()-suffix.len()..],suffix){return (&w[..w.len()-suffix.len()],true);}}for suffix in [&["in","original","order"][..],&["from","first","to","last"][..]]{if w.len()>=suffix.len()&&phrase(&w[w.len()-suffix.len()..],suffix){return (&w[..w.len()-suffix.len()],false);}}(w,false)}
fn seed(w:&[Token],projection:&Value,env:&[Bound],expected:Option<&Value>,depth:usize)->Option<Value>{let w=trim_sep(w);let mut initial=parse(w,projection,env,None,depth+1,false)?;if initial["op"]=="literal"{if let Some(inferred)=literal_shape(&initial["value"]){initial["shape"]=inferred;}else{let expected=expected?;if super::super::super::source_projection::matches_value_shape(expected,&initial["value"]).ok()!=Some(true){return None;}initial["shape"]=expected.clone();}}Some(initial)}
pub(super) fn derive(w:&[Token],projection:&Value,env:&[Bound],expected:Option<&Value>,depth:usize)->Option<Value>{
 let (prefix,mode)=mode(w)?;let mut alternatives=vec![];
 for start in top_indices(w,|i|i>prefix&&start_marker(w,i).is_some())?{
  let Some(state)=scope_alias(&w[prefix..start],env,projection)else{continue;};let start_value=start_marker(w,start)?;
  for binding in top_indices(w,|i|i>start_value&&binder_at(w,i))?{
   let wanted=if mode=="history"{expected.filter(|v|v["kind"]=="array").and_then(|v|v.get("items"))}else{expected};
   let Some(initial)=seed(&w[start_value..binding],projection,env,wanted,depth+1)else{continue;};let state_shape=initial["shape"].clone();if state_shape["kind"]=="any"{continue;}
   for inside in top_indices(w,|i|i>binding+2&&w[i].word=="in")?{
    let Some(item)=scope_alias(&w[binding+2..inside],env,projection).filter(|n|n!=&state)else{continue;};
    for update in top_indices(w,|i|i>inside+1&&transition_marker(w,i).is_some())?{
     let (collection_words,reverse)=order(trim_sep(&w[inside+1..update]));let Some(collection)=parse(collection_words,projection,env,None,depth+1,false)else{continue;};if collection["shape"]["kind"]!="array"{continue;}
     let update_start=transition_marker(w,update)?;for marker in top_indices(w,|i|i>update_start&&assignment_marker(w,i).is_some())?{
      if word_alias(&w[update_start..marker])!=Some(state.as_str()){continue;}let step_start=assignment_marker(w,marker)?;
      let mut end=w.len();let mut include_initial=false;if mode=="history"{for suffix in [&["including","the","initial","state"][..],&["including","initial","state"][..],&["including","the","initial","value"][..]]{if end>=suffix.len()&&phrase(&w[end-suffix.len()..],suffix){end-=suffix.len();include_initial=true;break;}}}
      if step_start>=end{continue;}
      let mut state_types=vec![state_shape.clone()];if state_shape["kind"]=="integer"{state_types.push(json!({"kind":"number"}));}if let Some(want)=wanted{if !state_types.contains(want)&&initial["op"]=="literal"&&super::super::super::source_projection::matches_value_shape(want,&initial["value"]).ok()==Some(true){state_types.push(want.clone());}}
      for state_shape in state_types{
       let state_bound=Bound{id:stable_id(&state,&w[prefix]),alias:state.clone(),shape:state_shape.clone()};let item_bound=Bound{id:stable_id(&item,&w[binding+2]),alias:item.clone(),shape:collection["shape"]["items"].clone()};let mut scoped=env.to_vec();scoped.push(state_bound.clone());scoped.push(item_bound.clone());
       let Some(step)=parse(trim_sep(&w[step_start..end]),projection,&scoped,Some(&state_shape),depth+1,false)else{continue;};if !compatible(&step["shape"],&state_shape){continue;}
       let shape=if mode=="history"{json!({"kind":"array","items":state_shape})}else{state_shape.clone()};if expected.is_some_and(|s|!same_shape(&shape,s)){continue;}
       alternatives.push(json!({"op":"scoped-recurrence-result","stateBindingId":state_bound.id,"itemBindingId":item_bound.id,"originalStateAlias":state,"originalItemAlias":item,"stateShape":state_shape,"initial":initial,"collection":collection,"step":step,"resultMode":mode,"reverse":reverse,"includeInitial":include_initial,"shape":shape,"sourceSpan":span(w),"actualOriginalStateTransitionSpan":span(&w[update..end]),"actualOriginalIterationSpan":span(&w[binding..update]),"actualOriginalInitialValueSpan":span(&w[start..binding])}));break;
      }
     }
    }
   }
  }
 }
 alternatives.sort_by_key(Value::to_string);alternatives.dedup();(alternatives.len()==1).then(||alternatives.remove(0))
}
