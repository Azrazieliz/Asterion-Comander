//! Learn an event transition mechanism from actual aligned original state
//! traces, not a list of domain event handlers. Derive fit transitions from
//! observed adjacent states, exclude trace labels from runtime inputs,
//! synthesize the transition program, and link it into a real stateful
//! iteration for independently observed whole event sequences.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
use super::{engineering,native_skill};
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
   !events.is_empty()&&states.len()==events.len()+1&&states.last()==Some(&row["output"])
  }){out.insert((*trace).to_owned());}
 }}
 out.into_iter().collect()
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
    !events.is_empty()&&events.len()<=256&&states.len()==events.len()+1&&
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
   let body=json!({"schema":"asterion.control.observed-original-transition-role-study/1","eventInputRole":event,"observedTraceRole":trace,
    "outputMode":if trace.is_some(){"final-state"}else{"complete-state-history"},"initialState":initial,"stateShape":state_shape,
    "contextRoles":context,"excludedObservationOnlyInputRoles":excluded,"actualOriginalFitTransitionCases":transitions,
    "independentOriginalWholeSequenceAssessmentRequired":true,"heldOutLabelsUsedInTransitionDerivation":false});
   candidates.push(seal(&body));
  }
 }
 if candidates.len()==1{Ok(candidates.pop())}else{Ok(None)}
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
fn compose(plan:&Value,candidate:&Value)->R<Value>{
 let b=unseal(plan)?;let transition=&candidate["program"];engineering::validate_owned_execution(transition)?;
 let(functions,callable)=engineering::link_pure_mechanism(transition,"acquired-original-event-transition")?;
 let event=st(&b,"eventInputRole")?;let prefix=format!("trace_{}",&sha(&transition.to_string())[..16]);
 let item=format!("{prefix}_event");let index=format!("{prefix}_index");let acc=format!("{prefix}_state");let next=format!("{prefix}_next");
 let initial=if b["initialState"]["kind"]=="actual-original-input-role"{input(st(&b["initialState"],"role")?)}else{c(b["initialState"]["value"].clone())};
 let context_roles=used_context(transition,b["contextRoles"].as_array().ok_or("E_TYPE: original transition context roles")?);
 let context=json!({"op":"record","fields":context_roles.iter().map(|r|(r.clone(),input(r))).collect::<BTreeMap<_,_>>()});
 let arg=json!({"op":"record","fields":{"state":get(var(&acc),"/state"),"event":var(&item),"index":var(&index),"prefix":get(var(&acc),"/prefix"),"context":context}});
 let apply=json!({"op":"call","name":callable,"args":[arg]});
 let mut start=BTreeMap::from([("state",initial.clone()),("prefix",arr(vec![]))]);let mut result=BTreeMap::from([("state",var(&next)),("prefix",append(get(var(&acc),"/prefix"),var(&item)))]);
 let output=if b["outputMode"]=="complete-state-history"{start.insert("history",arr(vec![initial]));result.insert("history",append(get(var(&acc),"/history"),var(&next)));"/history"}else{"/state"};
 let body=json!({"op":"fold","value":input(event),"initial":{"op":"record","fields":start},"itemName":item,"indexName":index,"accumulatorName":acc,
   "body":{"op":"let","bindings":[{"name":next,"value":apply}],"body":{"op":"record","fields":result}}});
 let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,"body":get(body,output)});
 engineering::validate_owned_execution(&program)?;
 Ok(json!({"schema":"asterion.control.constructed-procedure/1","program":program,"programDigest":engineering::digest("control.engineering.source",&program)?,
   "constructedBy":"native-observed-state-transition-mechanism-synthesis","actualTransitionSourceCandidate":candidate,"trainingRoots":candidate["trainingRoots"],
   "observedTraceAlignmentDigest":plan["digest"],"actualDerivedExternalContextRoles":context_roles,"originalObservationOnlyRolesExcluded":b["excludedObservationOnlyInputRoles"],
   "wholeOriginalEventSequenceFitReplayPending":true,"independentQualification":false,"activationAuthorized":false,"generalEngineeringQualified":false}))
}
pub(super) fn start(grammar:&Value,plan:&Value,mapping:&Value)->R<Value>{
 let b=unseal(plan)?;let grammar=transition_grammar(grammar,plan,mapping)?;
 let rows=&b["actualOriginalFitTransitionCases"];
 let structured=super::structured_program_synthesis::start(&grammar,rows,&b["stateShape"])?;
 let (phase,child)=if let Some(cursor)=structured{("structured-transition",cursor)}else{("transition",engineering::start_search(&json!({"grammar":grammar,"observations":rows}),false)?)};
 Ok(seal(&json!({"schema":"asterion.control.original-state-transition-search/1","planDigest":plan["digest"],"grammar":grammar,"phase":phase,"child":child})))
}
pub(super) fn resume(cursor:&Value,plan:&Value,grant:&Value,cancel:&AtomicBool)->R<Value>{
 let mut v=unseal(cursor)?;let b=unseal(plan)?;
 if v["schema"]!="asterion.control.original-state-transition-search/1"||v["planDigest"]!=plan["digest"]{return Err("E_SCOPE: original observed transition alignment changed".into());}
 let rows=&b["actualOriginalFitTransitionCases"];
 let actual=if v["phase"]=="structured-transition"{super::structured_program_synthesis::resume(&v["child"],&v["grammar"],rows,grant,cancel)?}
  else{engineering::resume_search(&v["child"],grant,cancel)?};
 if actual["state"]=="suspended"{v["child"]=actual["checkpoint"].clone();return Ok(json!({"state":"suspended","checkpoint":seal(&v)}));}
 if actual["state"]=="candidate"{return Ok(json!({"state":"candidate","candidate":compose(plan,&actual["candidate"])?,"actualOriginalWholeSequenceIndependentEvaluationRequired":true}));}
 if v["phase"]=="structured-transition"{v["phase"]=json!("transition");v["child"]=engineering::start_search(&json!({"grammar":v["grammar"],"observations":rows}),false)?;
  return Ok(json!({"state":"suspended","checkpoint":seal(&v)}));}
 Ok(json!({"state":"original-state-transition-construction-unresolved","actualTransitionSearchDisposition":actual,"independentWholeSequenceLabelsConsulted":false}))
}
