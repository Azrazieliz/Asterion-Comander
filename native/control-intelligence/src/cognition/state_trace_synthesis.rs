//! Learn an event transition mechanism from actual aligned original state
//! traces, not a list of domain event handlers. Derive fit transitions from
//! observed adjacent states, exclude trace labels from runtime inputs,
//! synthesize the transition program, and link it into a real stateful
//! iteration for independently observed whole event sequences.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
use super::{engineering,native_skill};
#[path="state_delta_synthesis.rs"] mod delta;
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_INPUT: state trace synthesis {k}"))}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn t(s:&Value)->Option<&'static str>{match s["kind"].as_str(){Some("record")=>Some("object"),Some("array")=>Some("array"),Some("integer")=>Some("integer"),Some("number")=>Some("number"),Some("boolean")=>Some("boolean"),Some("string")=>Some("string"),_=>None}}
fn seal(v:&Value)->Value{json!({"body":v,"digest":sha(&v.to_string())})}
fn unseal(v:&Value)->R<Value>{if v["digest"].as_str()!=Some(sha(&v["body"].to_string()).as_str()){return Err("E_INTEGRITY: original learned state transition cursor".into());}Ok(v["body"].clone())}
fn c(v:Value)->Value{json!({"op":"const","value":v})}
fn var(n:&str)->Value{json!({"op":"var","name":n})}
fn input(n:&str)->Value{json!({"op":"input","path":format!("/{}",esc(n))})}
fn get(v:Value,path:&str)->Value{json!({"op":"get","value":v,"path":path})}
fn arr(items:Vec<Value>)->Value{json!({"op":"array","items":items})}
fn append(a:Value,b:Value)->Value{json!({"op":"concat","args":[a,arr(vec![b])]})}
fn fit_protocol_step(event:&Value,state:&Value,initial:&Value,context:&BTreeMap<String,Value>)->Value{json!({"event":{"event":event,"initial":initial,"context":context},"output":state})}
fn fit_protocol_traces_complete(fit:&[Value],event:&str,trace:Option<&str>,context:&[String])->Vec<Value>{
 let mut rows=Vec::new();let mut total=0usize;
 for row in fit{
    let Some(events)=row["input"][event].as_array()else{return vec![];};let states=if let Some(role)=trace{row["input"][role].as_array()}else{row["output"].as_array()};let Some(states)=states else{return vec![];};if states.len()!=events.len()+1||events.is_empty(){continue;}
    total+=events.len();if total>4096{return vec![];}
    let source_context=context.iter().map(|name|(name.clone(),row["input"][name.as_str()].clone())).collect::<BTreeMap<_,_>>();
    let steps=events.iter().enumerate().map(|(i,e)|fit_protocol_step(e,&states[i+1],&states[0],&source_context)).collect::<Vec<_>>();
    rows.push(json!({"id":row["id"],"partition":"fit","originalSourceRoot":row["sourceRoot"],"steps":steps}));
 }
 rows
}
/// Detect observation columns that structurally reveal the target through
/// an aligned state history. If the event/initial-state role remains
/// ambiguous, request exact role review instead of letting a generic
/// program search use the actual after-state trace as an input oracle.
pub(super) fn suspected_observation_only_roles(fit:&[Value],mapping:&Value)->Vec<String>{
 let arrays=mapping["inputRoles"].as_array().into_iter().flatten().filter(|r|r["shape"]["kind"]=="array").filter_map(|r|r["role"].as_str()).collect::<Vec<_>>();
 let mut out=BTreeSet::new();
 for trace in &arrays{for event in arrays.iter().filter(|e|*e!=trace){
  if fit.iter().all(|row|{
   let Some(events)=row["input"][*event].as_array()else{return false;};let Some(states)=row["input"][*trace].as_array()else{return false;};
   states.len()==events.len()+1&&states.last()==Some(&row["output"])
  })||fit.iter().all(|row|{
   let Some(events)=row["input"][*event].as_array()else{return false;};let Some(states)=row["input"][*trace].as_array()else{return false;};
   states.len()==events.len()&&(events.is_empty()||states.last()==Some(&row["output"]))
  })&&fit.iter().any(|row|row["input"][*event].as_array().is_some_and(|a|!a.is_empty())){
   out.insert((*trace).to_owned());}
 }}
 out.into_iter().collect()
}
/// A full state trace is not required when original independent fit
/// observations actually cover adjacent prefixes of the same event process.
/// Missing steps are never interpolated: only exact one-event prefix edges,
/// consistent initial/context roles, and real observed final states enter
/// the transition corpus. Holdout whole sequences are not consulted.
fn detect_prefix_observations(fit:&[Value],mapping:&Value,cancel:&AtomicBool)->R<Option<Value>>{
 let roles=mapping["inputRoles"].as_array().ok_or("E_TYPE: actual original prefix process roles")?;
 let output_values=fit.iter().map(|r|&r["output"]).collect::<Vec<_>>();let Ok(state_shape)=native_skill::shape(&output_values)else{return Ok(None);};if t(&state_shape).is_none(){return Ok(None);}
 let arrays=roles.iter().filter(|r|r["shape"]["kind"]=="array").filter_map(|r|r["role"].as_str()).collect::<Vec<_>>();let mut candidates=Vec::new();
 for event in arrays{
    if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original prefix process role alignment".into());}
    if !fit.iter().all(|row|row["input"][event].as_array().is_some_and(|v|v.len()<=256)){continue;}
    let empty=fit.iter().filter(|row|row["input"][event].as_array().is_some_and(Vec::is_empty)).collect::<Vec<_>>();if empty.is_empty(){continue;}
    let initial_candidates=roles.iter().filter_map(|r|r["role"].as_str()).filter(|name|*name!=event&&empty.iter().all(|r|r["input"].get(*name)==Some(&r["output"]))).collect::<Vec<_>>();
    let initial=if initial_candidates.len()==1{json!({"kind":"actual-original-input-role","role":initial_candidates[0]})}else if initial_candidates.is_empty()&&empty.iter().all(|r|r["output"]==empty[0]["output"]){json!({"kind":"observed-fit-invariant-initial-state","value":empty[0]["output"],"actualIndependentInitialStateQualificationPending":true})}else{continue;};
    let initial_role=initial["role"].as_str();let mut excluded=BTreeSet::new();
    for name in roles.iter().filter_map(|r|r["role"].as_str()){
        if name==event||Some(name)==initial_role{continue;}
        if fit.iter().all(|r|r["input"][name]==r["output"]){excluded.insert(name.to_owned());}
    }
    let context=roles.iter().filter_map(|r|r["role"].as_str()).filter(|name|*name!=event&&Some(*name)!=initial_role&&!excluded.contains(*name)).map(str::to_owned).collect::<Vec<_>>();
    // Group exact process prefixes by original external initial/context
    // values. Identical prefix inputs with conflicting observed outcomes
    // are not usable transition evidence.
    let mut prefixes=BTreeMap::<String,usize>::new();let mut pieces=Vec::new();let mut consistent=true;
    for (i,row) in fit.iter().enumerate(){
      if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original prefix process witness".into());}
      let events=row["input"][event].as_array().unwrap();let init=initial_role.map(|name|row["input"][name].clone()).unwrap_or_else(||initial["value"].clone());
      let context_value=context.iter().map(|name|(name.clone(),row["input"][name.as_str()].clone())).collect::<BTreeMap<_,_>>();
      let key=sha(&json!([init,context_value,events]).to_string());
      if let Some(prior)=prefixes.insert(key,i){if fit[prior]["output"]!=row["output"]{consistent=false;break;}}
      pieces.push((init,context_value,events));
    }
    if !consistent{continue;}
    let mut transitions=Vec::new();let mut unique=BTreeMap::new();let mut source_pairs=Vec::new();
    for (i,(init,context_value,events)) in pieces.iter().enumerate(){
      if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: exact original adjacent event prefix".into());}
      if events.is_empty(){continue;}let at=events.len()-1;let prior=sha(&json!([init,context_value,&events[..at]]).to_string());let Some(&p)=prefixes.get(&prior)else{continue;};
      let before=&fit[p];let after=&fit[i];let x=json!({"state":before["output"],"event":events[at],"index":at,"prefix":&events[..at],"context":context_value});let y=&after["output"];
      let pin=sha(&x.to_string());if let Some(old)=unique.insert(pin,y.clone()){if old!=*y{consistent=false;break;}continue;}
      let id=sha(&json!([before["id"],after["id"],event,at]).to_string());
      transitions.push(json!({"id":id,"sourceRoot":after["sourceRoot"],"partition":"fit","input":x,"output":y}));
      source_pairs.push(json!({"transitionId":id,"actualEarlierPrefixCaseId":before["id"],"actualLaterPrefixCaseId":after["id"],"actualEarlierOriginalSourceRoot":before["sourceRoot"],"actualLaterOriginalSourceRoot":after["sourceRoot"],"actualExactOneEventPrefixWitness":true}));
    }
    if !consistent||transitions.len()<4||transitions.len()>2048||transitions.iter().map(|r|r["output"].to_string()).collect::<BTreeSet<_>>().len()<2{continue;}
    let mut protocol_traces=Vec::new();let mut protocol_steps=0usize;
    for (i,(init,context_value,events)) in pieces.iter().enumerate(){if events.is_empty(){continue;}let mut steps=Vec::new();let mut complete=true;
      for at in 0..events.len(){let next=sha(&json!([init,context_value,&events[..=at]]).to_string());let Some(&p)=prefixes.get(&next)else{complete=false;break;};steps.push(fit_protocol_step(&events[at],&fit[p]["output"],init,context_value));}
      if complete{protocol_steps+=steps.len();if protocol_steps>4096{protocol_traces.clear();break;}protocol_traces.push(json!({"id":fit[i]["id"],"partition":"fit","originalSourceRoot":fit[i]["sourceRoot"],"steps":steps}));}
    }
    let body=json!({"schema":"asterion.control.observed-original-transition-role-study/1","eventInputRole":event,"observedTraceRole":null,"outputMode":"final-state","initialState":initial,"stateShape":state_shape,"contextRoles":context,"excludedObservationOnlyInputRoles":excluded,"actualOriginalFitTransitionCases":transitions,"actualOriginalFitProtocolTraces":protocol_traces,"actualOriginalAdjacentPrefixSourceWitnesses":source_pairs,"derivedFromObservedAdjacentPrefixesRatherThanAvailableFullTrace":true,"independentOriginalWholeSequenceAssessmentRequired":true,"heldOutLabelsUsedInTransitionDerivation":false});candidates.push(seal(&body));
 }
 if candidates.len()==1{Ok(candidates.pop())}else{Ok(None)}
}
/// Some original systems expose only the state after each event (scan),
/// rather than initial state plus every subsequent state. The missing
/// initial observation cannot be manufactured. Only a unique independently
/// present, same-shaped external initial-state role is a candidate; actual
/// whole fit replay and new sequence assessment must establish the mapping.
fn detect_after_state_history(fit:&[Value],mapping:&Value,cancel:&AtomicBool)->R<Option<Value>>{
 let roles=mapping["inputRoles"].as_array().ok_or("E_TYPE: actual original post-event trace input roles")?;
 let arrays=roles.iter().filter(|r|r["shape"]["kind"]=="array").filter_map(|r|r["role"].as_str()).collect::<Vec<_>>();
 let mut candidates=Vec::new();
 for event in &arrays{for trace in std::iter::once(None).chain(arrays.iter().filter(|r|*r!=event).map(|r|Some(*r))){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original post-event state alignment".into());}
  if !fit.iter().all(|row|{
   let Some(events)=row["input"][*event].as_array()else{return false;};
   let states=if let Some(role)=trace{row["input"][role].as_array()}else{row["output"].as_array()};
   let Some(states)=states else{return false;};
   events.len()<=256&&states.len()==events.len()&&(trace.is_none()||states.is_empty()||states.last()==Some(&row["output"]))
  }){continue;}
  let observed=fit.iter().flat_map(|row|if let Some(role)=trace{row["input"][role].as_array().unwrap().iter()}else{row["output"].as_array().unwrap().iter()}).collect::<Vec<_>>();
  if observed.len()<4||observed.len()>4096{continue;}
  let Ok(state_shape)=native_skill::shape(&observed)else{continue;};if t(&state_shape).is_none(){continue;}
  let initials=roles.iter().filter_map(|r|r["role"].as_str()).filter(|name|name!=event&&Some(*name)!=trace&&{
   let values=fit.iter().filter_map(|r|r["input"].get(*name)).collect::<Vec<_>>();
   values.len()==fit.len()&&native_skill::shape(&values).is_ok_and(|s|s==state_shape)
   &&fit.iter().all(|r|trace.is_none()||r["input"][*event].as_array().is_some_and(|a|!a.is_empty())||r["input"][*name]==r["output"])
  }).collect::<Vec<_>>();
  let [initial]=initials.as_slice()else{continue;};
  let mut excluded=BTreeSet::new();if let Some(role)=trace{excluded.insert(role.to_owned());}
  for name in roles.iter().filter_map(|r|r["role"].as_str()){
   if name==*event||name==*initial{continue;}
   if fit.iter().all(|row|{let states=if let Some(role)=trace{&row["input"][role]}else{&row["output"]};row["input"][name]==row["output"]||row["input"][name]==*states}){excluded.insert(name.to_owned());}
  }
  let context=roles.iter().filter_map(|r|r["role"].as_str()).filter(|r|*r!=*event&&*r!=*initial&&!excluded.contains(*r)).map(str::to_owned).collect::<Vec<_>>();
  let mut transitions=Vec::new();let mut unique=BTreeMap::new();let mut protocol=Vec::new();let mut consistent=true;
  for row in fit{
   let events=row["input"][*event].as_array().unwrap();let states=if let Some(role)=trace{row["input"][role].as_array().unwrap()}else{row["output"].as_array().unwrap()};
   let init=&row["input"][*initial];let ctx=context.iter().map(|name|(name.clone(),row["input"][name.as_str()].clone())).collect::<BTreeMap<_,_>>();
   let mut steps=Vec::new();
   for(i,e)in events.iter().enumerate(){
    let x=json!({"state":if i==0{init}else{&states[i-1]},"event":e,"index":i,"prefix":events[..i],"context":ctx});let y=&states[i];
    let pin=sha(&x.to_string());if let Some(old)=unique.insert(pin,y.clone()){if old!=*y{consistent=false;break;}}
    else{transitions.push(json!({"id":sha(&json!([row["id"],event,i]).to_string()),"sourceRoot":row["sourceRoot"],"partition":"fit","input":x,"output":y}));}
    steps.push(fit_protocol_step(e,y,init,&ctx));
   }
   if !consistent{break;}
   if !steps.is_empty(){protocol.push(json!({"id":row["id"],"partition":"fit","originalSourceRoot":row["sourceRoot"],"steps":steps}));}
  }
  if !consistent||transitions.len()<4||transitions.len()>2048||transitions.iter().map(|r|r["output"].to_string()).collect::<BTreeSet<_>>().len()<2{continue;}
  let body=json!({"schema":"asterion.control.observed-original-transition-role-study/1","eventInputRole":event,"observedTraceRole":trace,
    "outputMode":if trace.is_some(){"final-state"}else{"post-event-state-history"},"initialState":{"kind":"actual-original-input-role","role":initial,"initialRoleDerivedFromUniqueObservedStateShape":true},
    "stateShape":state_shape,"contextRoles":context,"excludedObservationOnlyInputRoles":excluded,"actualOriginalFitTransitionCases":transitions,"actualOriginalFitProtocolTraces":protocol,
    "derivedFromOriginalPostEventObservationsWithoutInventingInitialState":true,"independentOriginalWholeSequenceAssessmentRequired":true,"heldOutLabelsUsedInTransitionDerivation":false});
  candidates.push(seal(&body));
 }}
 if candidates.len()==1{Ok(candidates.pop())}else{Ok(None)}
}
/// Detect a unique actual observed state-history alignment from fit cases
/// alone. No target domain/event/state names or holdout outcomes are used
/// to choose the interface. An aligned original after-state trace is an
/// observation, not an external input to the learned mechanism.
pub(super) fn detect(fit:&[Value],mapping:&Value,cancel:&AtomicBool)->R<Option<Value>>{
 let roles=mapping["inputRoles"].as_array().ok_or("E_TYPE: actual original trace input roles")?;
 let arrays=roles.iter().filter(|r|r["shape"]["kind"]=="array").filter_map(|r|r["role"].as_str()).collect::<Vec<_>>();
 let mut candidates=Vec::new();
 for event in &arrays{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original trace alignment".into());}
  // The target may be a whole observed state history, or another original
  // observed column may be the history whose last state is the target.
  for trace in std::iter::once(None).chain(arrays.iter().filter(|r|*r!=event).map(|r|Some(*r))){
   let aligned=fit.iter().all(|row|{
    let Some(events)=row["input"][*event].as_array()else{return false;};
    let states=if let Some(role)=trace{row["input"][role].as_array()}else{row["output"].as_array()};
    let Some(states)=states else{return false;};
    events.len()<=256&&states.len()==events.len()+1&&
      (trace.is_none()||states.last()==Some(&row["output"]))
   });
   if !aligned{continue;}
   let observed=fit.iter().flat_map(|row|if let Some(role)=trace{row["input"][role].as_array().unwrap().iter()}else{row["output"].as_array().unwrap().iter()}).collect::<Vec<_>>();
   let Ok(state_shape)=native_skill::shape(&observed)else{continue;};if t(&state_shape).is_none(){continue;}
   let initial_candidates=roles.iter().filter_map(|r|r["role"].as_str()).filter(|name|name!=event&&Some(*name)!=trace&&fit.iter().all(|row|{
    let states=if let Some(role)=trace{row["input"][role].as_array().unwrap()}else{row["output"].as_array().unwrap()};
    row["input"].get(*name)==states.first()
   })).collect::<Vec<_>>();
   let initial=if initial_candidates.len()==1{json!({"kind":"actual-original-input-role","role":initial_candidates[0]})}
    else if initial_candidates.is_empty(){
     let first=if let Some(role)=trace{&fit[0]["input"][role][0]}else{&fit[0]["output"][0]};
     if !fit.iter().all(|row|(if let Some(role)=trace{&row["input"][role][0]}else{&row["output"][0]})==first){continue;}
     json!({"kind":"observed-fit-invariant-initial-state","value":first,"actualIndependentInitialStateQualificationPending":true})
    }else{continue;};
   let initial_role=initial["role"].as_str();
   let mut excluded=BTreeSet::new();if let Some(role)=trace{excluded.insert(role.to_owned());}
   // Do not admit additional aliases of the observed full target/after
   // state history as runtime predictors merely because their names fit.
   for name in roles.iter().filter_map(|r|r["role"].as_str()){
    if name==*event||Some(name)==initial_role{continue;}
    if fit.iter().all(|row|{
     let states=if let Some(role)=trace{&row["input"][role]}else{&row["output"]};
     row["input"][name]==row["output"]||row["input"][name]==*states
    }){excluded.insert(name.to_owned());}
   }
   let context=roles.iter().filter_map(|r|r["role"].as_str()).filter(|r|*r!=*event&&Some(*r)!=initial_role&&!excluded.contains(*r)).map(str::to_owned).collect::<Vec<_>>();
   let mut transitions=Vec::new();let mut unique=BTreeMap::new();let mut consistent=true;
   for row in fit{
    let events=row["input"][*event].as_array().unwrap();let states=if let Some(role)=trace{row["input"][role].as_array().unwrap()}else{row["output"].as_array().unwrap()};
    let context_value=context.iter().map(|name|(name.clone(),row["input"][name.as_str()].clone())).collect::<BTreeMap<_,_>>();
    for(i,e)in events.iter().enumerate(){
     let x=json!({"state":states[i],"event":e,"index":i,"prefix":events[..i],"context":context_value});
     let y=&states[i+1];let pin=sha(&x.to_string());
     if let Some(old)=unique.insert(pin,y.clone()){if old!=*y{consistent=false;break;}continue;}
     transitions.push(json!({"id":sha(&json!([row["id"],event,i]).to_string()),"sourceRoot":row["sourceRoot"],"partition":"fit","input":x,"output":y}));
    }
    if !consistent{break;}
   }
   if !consistent||transitions.len()<4||transitions.len()>2048||transitions.iter().map(|r|r["output"].to_string()).collect::<BTreeSet<_>>().len()<2{continue;}
   let protocol_traces=fit_protocol_traces_complete(fit,event,trace,&context);
   let body=json!({"schema":"asterion.control.observed-original-transition-role-study/1","eventInputRole":event,"observedTraceRole":trace,
    "outputMode":if trace.is_some(){"final-state"}else{"complete-state-history"},"initialState":initial,"stateShape":state_shape,
    "contextRoles":context,"excludedObservationOnlyInputRoles":excluded,"actualOriginalFitTransitionCases":transitions,"actualOriginalFitProtocolTraces":protocol_traces,
    "independentOriginalWholeSequenceAssessmentRequired":true,"heldOutLabelsUsedInTransitionDerivation":false});
   candidates.push(seal(&body));
  }
 }
 if candidates.len()==1{Ok(candidates.pop())}else if candidates.is_empty(){
  if let Some(prefix)=detect_prefix_observations(fit,mapping,cancel)?{Ok(Some(prefix))}else{detect_after_state_history(fit,mapping,cancel)}
 }else{Ok(None)}
}
/// Reopen only actual independent original before/after state pairs after
/// the entire learned sequence has been frozen and assessed. No predicted
/// intermediate state, new role selection or interpolation is permitted.
pub(super) fn independent_transition_cases(plan:&Value,rows:&[Value],cancel:&AtomicBool)->R<Option<Vec<Value>>>{
 let b=unseal(plan)?;let event=st(&b,"eventInputRole")?;let trace=b["observedTraceRole"].as_str();
 let contexts=b["contextRoles"].as_array().ok_or("E_SCOPE: original frozen transition context roles")?.iter().filter_map(Value::as_str).collect::<Vec<_>>();
 let initial_role=b["initialState"]["role"].as_str();let post_only=b["derivedFromOriginalPostEventObservationsWithoutInventingInitialState"]==true;
 let prefix_based=b["derivedFromObservedAdjacentPrefixesRatherThanAvailableFullTrace"]==true;
 let mut inputs=Vec::new();
 for row in rows{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original independent transition observations".into());}
  if row["partition"]!="evaluation"{return Err("E_SCOPE: local transition evaluation requires original independent source".into());}
  let Some(events)=row["input"][event].as_array().filter(|a|a.len()<=256)else{return Ok(None);};
  let init=if let Some(role)=initial_role{let Some(v)=row["input"].get(role)else{return Ok(None);};v.clone()}else{b["initialState"]["value"].clone()};
  let context=contexts.iter().map(|name|row["input"].get(*name).map(|v|((*name).to_owned(),v.clone()))).collect::<Option<BTreeMap<_,_>>>();
  let Some(context)=context else{return Ok(None);};
  inputs.push((row,events,init,context));
 }
 let mut observations=Vec::new();let mut unique=BTreeMap::<String,Value>::new();
 let mut add=|row:&Value,index:usize,state:&Value,event_value:&Value,prefix:&[Value],context:&BTreeMap<String,Value>,out:&Value,previous:Option<&Value>|->R<bool>{
    let x=json!({"state":state,"event":event_value,"index":index,"prefix":prefix,"context":context});
    let key=sha(&x.to_string());if let Some(old)=unique.insert(key,out.clone()){return Ok(old==*out);}
    let id=sha(&json!([row["id"],previous.map(|r|&r["id"]),event,index,"independent-original-transition"]).to_string());
    observations.push(json!({"id":id,"sourceRoot":row["sourceRoot"],"partition":"evaluation","input":x,"output":out,
      "originalTrajectoryCaseId":row["id"],"originalEarlierPrefixCaseId":previous.map(|r|&r["id"])}));
    Ok(observations.len()<=2048)
 };
 if prefix_based{
  let mut by_prefix=BTreeMap::<String,usize>::new();
  for(i,(row,events,init,ctx))in inputs.iter().enumerate(){let key=sha(&json!([init,ctx,events]).to_string());if let Some(prior)=by_prefix.insert(key,i){if inputs[prior].0["output"]!=row["output"]{return Ok(None);}}}
  for(row,events,init,ctx)in &inputs{
   if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original independent prefix transitions".into());}
   if events.is_empty(){continue;}let at=events.len()-1;let key=sha(&json!([init,ctx,&events[..at]]).to_string());
   let Some(&p)=by_prefix.get(&key)else{continue;};let before=inputs[p].0;
   if !add(row,at,&before["output"],&events[at],&events[..at],ctx,&row["output"],Some(before))?{return Ok(None);}
  }
 }else{
  for(row,events,init,ctx)in &inputs{
   if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original independent trace transitions".into());}
   let states=if let Some(role)=trace{row["input"][role].as_array()}else{row["output"].as_array()};let Some(states)=states else{return Ok(None);};
   if states.len()!=events.len()+usize::from(!post_only)||!post_only&&states.first()!=Some(init){return Ok(None);}
   if trace.is_some()&&states.last().unwrap_or(init)!=&row["output"]{return Ok(None);}
   for(i,e)in events.iter().enumerate(){
    let before=if post_only{if i==0{init}else{&states[i-1]}}else{&states[i]};let after=&states[i+usize::from(!post_only)];
    if !add(row,i,before,e,&events[..i],ctx,after,None)?{return Ok(None);}
   }
  }
 }
 if observations.len()<2{return Ok(None);}Ok(Some(observations))
}
pub(super) fn sanitized_mapping(mapping:&Value,plan:&Value)->R<Value>{
 let b=unseal(plan)?;let mut result=mapping.clone();
 let excluded=b["excludedObservationOnlyInputRoles"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let kept=mapping["inputRoles"].as_array().ok_or("E_TYPE: original role mapping")?.iter().filter(|r|r["role"].as_str().is_some_and(|x|!excluded.contains(x))).cloned().collect::<Vec<_>>();
 result["inputRoles"]=json!(kept);Ok(result)
}
pub(super) fn sanitized_cases(cases:&[Value],plan:&Value)->R<Vec<Value>>{
 let b=unseal(plan)?;let excluded=b["excludedObservationOnlyInputRoles"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let mut out=Vec::new();for row in cases{
  let mut row=row.clone();let input=row["input"].as_object_mut().ok_or("E_TYPE: original external trace input")?;
  input.retain(|name,_|!excluded.contains(name.as_str()));out.push(row);
 }Ok(out)
}
fn input_projections(shape:&Value,path:&str,out:&mut Vec<(String,String)>){
 if let Some(kind)=t(shape){out.push((path.to_owned(),kind.to_owned()));}
 if shape["kind"]=="record"{for(k,v)in shape["fields"].as_object().into_iter().flatten(){if v["optional"]!=true&&v["nullable"]!=true{input_projections(v,&format!("{path}/{}",esc(k)),out);}}}
}
fn transition_grammar(grammar:&Value,plan:&Value,mapping:&Value)->R<Value>{
 let b=unseal(plan)?;let rows=b["actualOriginalFitTransitionCases"].as_array().ok_or("E_TYPE: actual original transition observations")?;
 let inputs=rows.iter().map(|r|&r["input"]).collect::<Vec<_>>();let shape=native_skill::shape(&inputs)?;
 let mut fields=Vec::new();for(name,ty)in shape["fields"].as_object().ok_or("E_TYPE: original transition interface")?{fields.push(json!({"role":name,"type":t(ty),"shape":ty}));}
 let mut transition_mapping=mapping.clone();transition_mapping["inputRoles"]=json!(fields);transition_mapping["outputShape"]=b["stateShape"].clone();
 let mut out=grammar.clone();out["start"]=json!(t(&b["stateShape"]).ok_or("E_TYPE: original transition result shape")?);
 let mut paths=Vec::new();for(name,ty)in shape["fields"].as_object().unwrap(){input_projections(ty,&format!("/{}",esc(name)),&mut paths);}
 let admitted_paths=paths.iter().map(|(p,_)|p.as_str()).collect::<BTreeSet<_>>();
 fn exact_transition_inputs(v:&Value,admitted:&BTreeSet<&str>)->bool{
  if v["op"]=="const"{return true;}
  if v["op"]=="input"{return v["path"].as_str().is_some_and(|p|p.is_empty()||admitted.contains(p));}
  match v{Value::Object(m)=>m.iter().all(|(k,child)|v["op"]=="match"&&k=="pattern"||exact_transition_inputs(child,admitted)),Value::Array(a)=>a.iter().all(|child|exact_transition_inputs(child,admitted)),_=>true}
 }
 // The old whole-sequence external interface is not the local transition
 // interface. Preserve reusable actual source operators but retire candidate
 // terminals reading nonexistent or observation-only original input paths.
 out["productions"].as_array_mut().ok_or("E_TYPE: actual original grammar productions")?.retain(|r|exact_transition_inputs(&r["template"],&admitted_paths));
 let root=format!("original-observed-transition-interface:{}",plan["digest"].as_str().unwrap_or(""));
 let source=mapping["fitTable"]["sourceId"].clone();
 for(path,kind)in paths{
  let id=format!("trace-input-{}",&sha(&json!([path,kind]).to_string())[..24]);
  out["productions"].as_array_mut().ok_or("E_TYPE: actual acquired transition grammar productions")?.push(json!({"id":id,"resultType":kind,
    "template":{"op":"input","path":path},"requires":{},"sourceRoots":[source,root]}));
 }
 out["sourceDigests"][root.as_str()]=plan["digest"].clone();
 let out=super::goal_competence_acquisition::augment_structural_grammar(&out,&transition_mapping)?;
 super::intrinsic_grammar::augment(&out,&transition_mapping)
}
fn used_context(program:&Value,context:&[Value])->Vec<String>{
 fn paths(v:&Value,found:&mut BTreeSet<String>,all:&mut bool){
  if v["op"]=="const"{return;}
  if v["op"]=="input"{let p=v["path"].as_str().unwrap_or("");if p.is_empty()||p=="/context"{*all=true;}
   else if let Some(name)=p.strip_prefix("/context/").and_then(|p|p.split('/').next()){found.insert(name.replace("~1","/").replace("~0","~"));}}
  match v{Value::Object(m)=>for(k,child)in m{if v["op"]!="match"||k!="pattern"{paths(child,found,all);}},Value::Array(a)=>for child in a{paths(child,found,all)},_=>{}}
 }
 let mut found=BTreeSet::new();let mut all=false;paths(program,&mut found,&mut all);
 context.iter().filter_map(Value::as_str).filter(|r|all||found.contains(*r)).map(str::to_owned).collect()
}
/// A learned transition can be Markovian, index-dependent, or genuinely
/// history-dependent. Inspect its actual linked source before choosing an
/// accumulator layout. A whole-input read conservatively keeps every role.
fn uses_input_role(v:&Value,role:&str)->bool{
 if v["op"]=="const"{return false;}
 if v["op"]=="input"{let path=v["path"].as_str().unwrap_or("");return path.is_empty()||path==role||path.strip_prefix(role).is_some_and(|x|x.starts_with('/'));}
 match v{Value::Array(a)=>a.iter().any(|x|uses_input_role(x,role)),Value::Object(o)=>o.iter().any(|(k,x)|(v["op"]!="match"||k!="pattern")&&uses_input_role(x,role)),_=>false}
}
fn compose(plan:&Value,candidate:&Value)->R<Value>{
 let b=unseal(plan)?;let transition=&candidate["program"];engineering::validate_owned_execution(transition)?;
 let(functions,callable)=engineering::link_pure_mechanism(transition,"acquired-original-event-transition")?;
 let event=st(&b,"eventInputRole")?;let prefix=format!("trace_{}",&sha(&transition.to_string())[..16]);
 let item=format!("{prefix}_event");let index=format!("{prefix}_index");let acc=format!("{prefix}_state");let next=format!("{prefix}_next");
 let initial=if b["initialState"]["kind"]=="actual-original-input-role"{input(st(&b["initialState"],"role")?)}else{c(b["initialState"]["value"].clone())};
 let context_roles=used_context(transition,b["contextRoles"].as_array().ok_or("E_TYPE: original transition context roles")?);
 let context=json!({"op":"record","fields":context_roles.iter().map(|r|(r.clone(),input(r))).collect::<BTreeMap<_,_>>()});
 let uses_prefix=uses_input_role(transition,"/prefix");
 let mut arg_fields=BTreeMap::from([("state",get(var(&acc),"/state")),("event",var(&item)),("index",var(&index)),("context",context)]);
 let mut start=BTreeMap::from([("state",initial.clone())]);let mut result=BTreeMap::from([("state",var(&next))]);
 if uses_prefix{
  arg_fields.insert("prefix",get(var(&acc),"/prefix"));
  start.insert("prefix",arr(vec![]));result.insert("prefix",append(get(var(&acc),"/prefix"),var(&item)));
 }
 let arg=json!({"op":"record","fields":arg_fields});
 let apply=json!({"op":"call","name":callable,"args":[arg]});
 let output=if matches!(b["outputMode"].as_str(),Some("complete-state-history"|"post-event-state-history")){
  start.insert("history",if b["outputMode"]=="complete-state-history"{arr(vec![initial])}else{arr(vec![])});result.insert("history",append(get(var(&acc),"/history"),var(&next)));"/history"
 }else{"/state"};
 let body=json!({"op":"fold","value":input(event),"initial":{"op":"record","fields":start},"itemName":item,"indexName":index,"accumulatorName":acc,
   "body":{"op":"let","bindings":[{"name":next,"value":apply}],"body":{"op":"record","fields":result}}});
 let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,"body":get(body,output)});
 engineering::validate_owned_execution(&program)?;
 Ok(json!({"schema":"asterion.control.constructed-procedure/1","program":program,"programDigest":engineering::digest("control.engineering.source",&program)?,
   "constructedBy":"native-observed-state-transition-mechanism-synthesis","actualTransitionSourceCandidate":candidate,"trainingRoots":candidate["trainingRoots"],
   "observedTraceAlignmentDigest":plan["digest"],"actualDerivedExternalContextRoles":context_roles,"originalObservationOnlyRolesExcluded":b["excludedObservationOnlyInputRoles"],
   "actualTransitionReadsEventHistory":uses_prefix,"actualAccumulatorRetainsEventPrefix":uses_prefix,"wholeOriginalEventSequenceFitReplayPending":true,"independentQualification":false,"activationAuthorized":false,"generalEngineeringQualified":false}))
}
/// A latent discrete state mechanism is a distinct source-derived alternative
/// when the direct typed transition program cannot be constructed. The
/// source protocol learner merges actual observed prefixes by deterministic
/// congruence, preserving every observed output. The emitted WP09 fold fails
/// on an unknown event, rather than inventing a transition or world effect.
fn compose_protocol(plan:&Value,observed:&Value)->R<Value>{
 let b=unseal(plan)?;let model=&observed["candidate"]["model"];
 if observed["originalObservedTransitionsReplayed"]!=true||observed["heldCasesUsed"]!=false||model["initialState"]!=0{return Err("E_EVIDENCE: exact original fitted protocol quotient required".into());}
 let states=model["states"].as_array().filter(|v|!v.is_empty()&&v.len()<=1024).ok_or("E_RESOURCE: fitted latent state model extent")?;
 let mut transitions=Vec::new();for (i,row) in states.iter().enumerate(){if row["state"]!=json!(i){return Err("E_INTEGRITY: inferred latent state identity changed".into());}
  for edge in row["transitions"].as_array().ok_or("E_SCOPE: original fitted latent transitions")?{if edge["nextState"].as_u64().is_none_or(|n|n>=states.len() as u64){return Err("E_INTEGRITY: original fitted latent transition destination".into());}transitions.push(json!({"state":i,"event":edge["event"],"next":edge["nextState"],"output":edge["output"]}));}}
 if transitions.is_empty()||transitions.len()>4096{return Err("E_RESOURCE: original fitted latent transition extent".into());}
 let event=st(&b,"eventInputRole")?;let prefix=format!("latent_{}",&sha(&model.to_string())[..12]);let item=format!("{prefix}_event");let acc=format!("{prefix}_acc");let index=format!("{prefix}_index");let edge=format!("{prefix}_edge");let matches=format!("{prefix}_matches");let selected=format!("{prefix}_selected");
 let initial=if b["initialState"]["kind"]=="actual-original-input-role"{input(st(&b["initialState"],"role")?)}else{c(b["initialState"]["value"].clone())};
 let context_roles=b["contextRoles"].as_array().ok_or("E_SCOPE: actual latent protocol context roles")?.iter().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();
 let context=json!({"op":"record","fields":context_roles.iter().map(|r|(r.clone(),input(r))).collect::<BTreeMap<_,_>>()});
 let event_key=json!({"op":"record","fields":{"event":var(&item),"initial":initial.clone(),"context":context}});
 let same_state=json!({"op":"compare","operator":"eq","args":[get(var(&edge),"/state"),get(var(&acc),"/latentState")]});let same_event=json!({"op":"compare","operator":"eq","args":[get(var(&edge),"/event"),event_key]});
 let choose=json!({"op":"filter","value":c(json!(transitions)),"itemName":edge,"indexName":format!("{prefix}_candidate_index"),"body":{"op":"and","items":[same_state,same_event]}});
 let one=json!({"op":"assert","condition":{"op":"compare","operator":"eq","args":[{"op":"length","value":var(&matches)},c(json!(1))]},"code":"original-latent-protocol-event-not-independently-observed","value":get(var(&matches),"/0")});
 let mut start=BTreeMap::from([("latentState",c(json!(0))),("current",initial.clone())]);let mut result=BTreeMap::from([("latentState",get(var(&selected),"/next")),("current",get(var(&selected),"/output"))]);
 let output=if matches!(b["outputMode"].as_str(),Some("complete-state-history"|"post-event-state-history")){
 start.insert("history",if b["outputMode"]=="complete-state-history"{arr(vec![initial])}else{arr(vec![])});result.insert("history",append(get(var(&acc),"/history"),get(var(&selected),"/output")));"/history"
 }else{"/current"};
 let body=json!({"op":"fold","value":input(event),"initial":{"op":"record","fields":start},"itemName":item,"indexName":index,"accumulatorName":acc,"body":{"op":"let","bindings":[{"name":matches,"value":choose},{"name":selected,"value":one}],"body":{"op":"record","fields":result}}});
 let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":{},"body":get(body,output)});engineering::validate_owned_execution(&program)?;
 let roots=b["actualOriginalFitProtocolTraces"].as_array().into_iter().flatten().filter_map(|r|r["originalSourceRoot"].as_str()).collect::<BTreeSet<_>>();
 Ok(json!({"schema":"asterion.control.constructed-procedure/1","program":program,"programDigest":engineering::digest("control.engineering.source",&program)?,"constructedBy":"native-original-fitted-latent-protocol-state-synthesis","trainingRoots":roots,"actualInferredLatentStateSourceModel":model,"actualInferredLatentStateModelDigest":observed["candidate"]["modelDigest"],"observedTraceAlignmentDigest":plan["digest"],"actualDerivedExternalContextRoles":context_roles,"originalObservationOnlyRolesExcluded":b["excludedObservationOnlyInputRoles"],"wholeOriginalEventSequenceFitReplayPending":true,"independentQualification":false,"activationAuthorized":false,"generalEngineeringQualified":false}))
}
pub(super) fn start(grammar:&Value,plan:&Value,mapping:&Value)->R<Value>{
 let b=unseal(plan)?;let grammar=transition_grammar(grammar,plan,mapping)?;
 let rows=&b["actualOriginalFitTransitionCases"];
 let (phase,child)=if let Some(cursor)=delta::start(&grammar,rows,mapping)?{("delta-transition",cursor)}else{
  let structured=super::structured_program_synthesis::start(&grammar,rows,&b["stateShape"])?;
  if let Some(cursor)=structured{("structured-transition",cursor)}else{("transition",engineering::start_search(&json!({"grammar":grammar,"observations":rows}),false)?)}
 };
 Ok(seal(&json!({"schema":"asterion.control.original-state-transition-search/1","planDigest":plan["digest"],"grammar":grammar,"phase":phase,"child":child})))
}
pub(super) fn resume(cursor:&Value,plan:&Value,grant:&Value,cancel:&AtomicBool)->R<Value>{
 let mut v=unseal(cursor)?;let b=unseal(plan)?;
 if v["schema"]!="asterion.control.original-state-transition-search/1"||v["planDigest"]!=plan["digest"]{return Err("E_SCOPE: original observed transition alignment changed".into());}
 let rows=&b["actualOriginalFitTransitionCases"];
 if v["phase"]=="latent-protocol"{
    let mut q=json!({"traces":b["actualOriginalFitProtocolTraces"],"grant":grant});if !v["child"].is_null(){q["checkpoint"]=v["child"].clone();}
    let observed=match super::protocol_learning::infer(&q,cancel){Ok(r)=>r,Err(e)if e.starts_with("E_PROFILE")||e.starts_with("E_EVIDENCE")=>return Ok(json!({"state":"original-state-transition-construction-unresolved","actualLatentProtocolAdmissionUnresolved":e,"independentWholeSequenceLabelsConsulted":false})),Err(e)=>return Err(e)};
    if observed["state"]=="suspended"{if !observed["checkpoint"].is_null(){v["child"]=observed["checkpoint"].clone();}return Ok(json!({"state":"suspended","checkpoint":seal(&v),"blocker":observed["blocker"]}));}
    if observed["state"]=="candidate"{return Ok(json!({"state":"candidate","candidate":compose_protocol(plan,&observed)?,"actualOriginalWholeSequenceIndependentEvaluationRequired":true}));}
    return Ok(json!({"state":"original-state-transition-construction-unresolved","actualLatentProtocolDisposition":observed,"independentWholeSequenceLabelsConsulted":false}));
 }
 let actual=if v["phase"]=="delta-transition"{delta::resume(&v["child"],rows,grant,cancel)?}
  else if v["phase"]=="structured-transition"{super::structured_program_synthesis::resume(&v["child"],&v["grammar"],rows,grant,cancel)?}
  else{let grammar=v["grammar"].clone();super::goal_competence_acquisition::resume_acquired_fit_search(&mut v,&grammar,rows,grant,cancel)?};
 if actual["state"]=="suspended"{v["child"]=actual["checkpoint"].clone();return Ok(json!({"state":"suspended","checkpoint":seal(&v)}));}
 if actual["state"]=="candidate"{return Ok(json!({"state":"candidate","candidate":compose(plan,&actual["candidate"])?,"actualOriginalWholeSequenceIndependentEvaluationRequired":true}));}
 if v["phase"]=="delta-transition"{
  v["actualObservedDeltaConstructionUnresolved"]=actual;
  let structured=super::structured_program_synthesis::start(&v["grammar"],rows,&b["stateShape"])?;
  if let Some(cursor)=structured{v["phase"]=json!("structured-transition");v["child"]=cursor;}else{v["phase"]=json!("transition");v["child"]=engineering::start_search(&json!({"grammar":v["grammar"],"observations":rows}),false)?;}
  return Ok(json!({"state":"suspended","checkpoint":seal(&v)}));
 }
 if v["phase"]=="structured-transition"{v["phase"]=json!("transition");super::goal_competence_acquisition::reset_acquired_fit_priority(&mut v);v["child"]=engineering::start_search(&json!({"grammar":v["grammar"],"observations":rows}),false)?;
  return Ok(json!({"state":"suspended","checkpoint":seal(&v)}));}
 if b["actualOriginalFitProtocolTraces"].as_array().is_some_and(|r|r.len()>=2){v["phase"]=json!("latent-protocol");super::goal_competence_acquisition::reset_acquired_fit_priority(&mut v);v["child"]=Value::Null;v["actualDirectTransitionConstructionUnresolved"]=actual;return Ok(json!({"state":"suspended","checkpoint":seal(&v)}));}
 Ok(json!({"state":"original-state-transition-construction-unresolved","actualTransitionSearchDisposition":actual,"independentWholeSequenceLabelsConsulted":false}))
}
