//! Compose independently acquired pure executable skills as a common
//! state-space planner, deriving interfaces from actual matched source
//! behavior. Different event schemas remain separately typed; source
//! transitions are linked, never reimplemented by this planner.
use super::*;use std::collections::VecDeque;
#[derive(Clone,Debug,Serialize,Deserialize)]struct Port{initial:String,events:String,trace:String,state:BTreeMap<String,String>,event:BTreeMap<String,String>,fixed_context:Value,action_discriminator:Option<String>,action_values:Vec<Value>}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Skill{label:String,name:String,source_root:String,digest:String,port:Port}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Multi{goal:Predicate,maximum:usize,skills:Vec<Skill>}
fn kind(v:&Value)->Option<&'static str>{if v.as_i64().is_some(){Some("integer")}else if v.is_boolean(){Some("boolean")}else if v.is_string(){Some("string")}else{None}}
fn fields(v:&Value)->Option<BTreeMap<String,String>>{let m=v.as_object()?;if m.is_empty()||m.len()>32{return None;}m.iter().map(|(k,v)|kind(v).map(|t|(k.clone(),t.to_owned()))).collect()}
fn ptr(k:&str)->String{k.replace('~',"~0").replace('/',"~1")}
fn locate(v:&Value,path:&str,records:&mut BTreeSet<String>,arrays:&mut BTreeSet<String>){match v{Value::Array(_)=>{arrays.insert(path.into());},Value::Object(m)=>{if fields(v).is_some(){records.insert(path.into());}for(k,v)in m{locate(v,&format!("{path}/{}",ptr(k)),records,arrays);}},_=>{}}}
fn project<'a>(projects:&'a Value,name:&str)->Option<&'a Value>{let rows=projects.as_array()?.iter().filter(|r|r["label"].as_str().is_some_and(|s|s.eq_ignore_ascii_case(name))||r["aliases"].as_array().is_some_and(|a|a.iter().any(|v|v.as_str().is_some_and(|s|s.eq_ignore_ascii_case(name))))).collect::<Vec<_>>();if let [r]=rows.as_slice(){Some(&r["candidate"])}else{None}}
fn skill_name(s:&str)->Option<String>{let s=s.split(|c:char|!c.is_ascii_alphanumeric()&&c!='_').filter(|w|!w.is_empty()).map(str::to_ascii_lowercase).collect::<Vec<_>>().join("_");if ident(&s){Some(s)}else{None}}
fn fixed(input:&Value,ip:&str,ep:&str)->Option<Value>{let mut out=input.clone();*out.pointer_mut(ip)?=Value::Null;*out.pointer_mut(ep)?=json!([]);Some(out)}
fn discover(candidate:&Value)->Result<Port,String>{
 if candidate["complete"]!=true||candidate["publicationAuthorized"]!=false||candidate["externalEffectsAuthorized"]!=false{return Err("E_EVIDENCE: exact complete pure skill candidate required".into());}
 analysis::pure_closed(&candidate["program"])?;if digest("control.target-source-program",&candidate["program"])?!=candidate["mechanismDigest"]{return Err("E_EVIDENCE: skill source identity changed".into());}
 let rows=candidate["prospectiveEvaluation"].as_array().ok_or("E_EVIDENCE: original skill observations")?;if rows.len()<2||rows.iter().any(|r|r["matched"]!=true||r.get("actual").is_none()){return Err("E_EVIDENCE: independent source behavior not established".into());}
 let first=&rows[0];let mut records=BTreeSet::new();let mut arrays=BTreeSet::new();locate(&first["input"],"",&mut records,&mut arrays);let mut outputs=BTreeSet::new();locate(&first["actual"],"",&mut BTreeSet::new(),&mut outputs);
 let mut fits=vec![];for ep in arrays.iter().filter(|p|!p.is_empty()){let events=rows.iter().flat_map(|r|r["input"].pointer(ep).and_then(Value::as_array).into_iter().flatten()).collect::<Vec<_>>();
  let Some(event)=events.first().and_then(|v|fields(v))else{continue;};if events.len()<2||events.iter().any(|v|fields(v).as_ref()!=Some(&event)){continue;}
  for ip in records.iter().filter(|p|!p.is_empty()){if ip.starts_with(&(ep.clone()+"/"))||ep.starts_with(&(ip.clone()+"/")){continue;}
   let Some(state)=first["input"].pointer(ip).and_then(fields)else{continue;};let Some(baseline)=fixed(&first["input"],ip,ep)else{continue;};
   if rows.iter().any(|r|r["input"].pointer(ip).and_then(fields).as_ref()!=Some(&state)||fixed(&r["input"],ip,ep).as_ref()!=Some(&baseline)){continue;}
   for tp in &outputs{let good=rows.iter().all(|r|r["actual"].pointer(tp).and_then(Value::as_array).zip(r["input"].pointer(ep).and_then(Value::as_array)).is_some_and(|(trace,events)|trace.len()==events.len()&&trace.iter().all(|v|fields(v).as_ref()==Some(&state))));
    if good{let discriminator=candidate["contract"]["actionDiscriminator"].as_str().filter(|k|event.get(*k).map(String::as_str)==Some("string")).map(str::to_owned);let values=if discriminator.is_some(){candidate["contract"]["actionVocabulary"].as_array().cloned().unwrap_or_default()}else{vec![]};
     fits.push(Port{initial:ip.clone(),events:ep.clone(),trace:tp.clone(),state:state.clone(),event:event.clone(),fixed_context:baseline.clone(),action_discriminator:discriminator,action_values:values});
    }
   }
  }
 }
 if fits.len()!=1{return Err(format!("E_EVIDENCE: unique initial/event/trace skill interface not established ({} alternatives)",fits.len()));}Ok(fits.remove(0))
}
pub(crate) fn probe(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{
 let lines=original.split(['.',';','\n']).map(str::trim).filter(|x|!x.is_empty()).collect::<Vec<_>>();let Some(h)=lines.first()else{return Ok(None)};let title=h.to_ascii_lowercase();
 let Some(labels)=title.strip_prefix("build a shortest multi-skill planner from ").or_else(||title.strip_prefix("create a shortest multi-skill planner from "))else{return Ok(None)};
 let labels=labels.split(" and ").map(str::trim).collect::<Vec<_>>();if !(2..=6).contains(&labels.len()){return Ok(None);}
 let mut skills=vec![];let mut unique=BTreeSet::new();for label in labels{let Some(name)=skill_name(label)else{return Ok(None)};if !unique.insert(name.clone()){return Ok(None);}let Some(candidate)=project(projects,label)else{return Ok(None)};
  let port=discover(candidate)?;if skills.first().is_some_and(|s:&Skill|s.port.state!=port.state){return Err("E_TYPE: independently acquired skills do not share an exact common state shape".into());}
  skills.push(Skill{label:label.into(),name,source_root:candidate["sourceRoot"].as_str().ok_or("E_EVIDENCE: prior skill source root")?.into(),digest:candidate["mechanismDigest"].as_str().ok_or("E_EVIDENCE: prior skill digest")?.into(),port});
 }
 let mut goal=None;let mut maximum=None;for line in lines.iter().skip(1){let l=line.to_ascii_lowercase();if let Some(rest)=l.strip_prefix("goal "){let Some(p)=predicate(rest)else{return Ok(None)};if goal.replace(p).is_some(){return Ok(None);}}
 else if let Some(rest)=l.strip_prefix("within "){let Some(rest)=rest.strip_suffix(" actions")else{return Ok(None)};let Ok(n)=rest.parse::<usize>()else{return Ok(None)};if n==0||n>8||maximum.replace(n).is_some(){return Ok(None);}}
 else{return Ok(None);}}
 let(Some(goal),Some(maximum))=(goal,maximum)else{return Ok(None)};let mut used=BTreeSet::new();goal.names(&mut used);
 if used.is_empty()||used.iter().any(|k|skills[0].port.state.get(k).map(String::as_str)!=Some("integer")){return Ok(None);}
 let spec=Multi{goal,maximum,skills};
 use super::super::integrated_product::source_port_contract as port;
 let typed_state=port::record(spec.skills[0].port.state.iter().map(|(k,t)|(k.clone(),port::scalar(t))).collect());
 let typed_available=port::record(spec.skills.iter().map(|s|(s.name.clone(),port::array(port::record(s.port.event.iter().map(|(k,t)|(k.clone(),port::scalar(t))).collect())))).collect());
 let receipt=port::record(BTreeMap::from([("skill".into(),port::scalar("string")),("actionIndex".into(),port::scalar("integer"))]));
 let mut cost=port::scalar("integer");cost["nullable"]=json!(true);
 let ports=port::contract(port::record(BTreeMap::from([("initial".into(),typed_state.clone()),("available".into(),typed_available)])),port::record(BTreeMap::from([("status".into(),port::scalar("string")),("cost".into(),cost),("actions".into(),port::array(receipt)),("states".into(),port::array(typed_state))])));
 Ok(Some(json!({"schema":"asterion.control.multi-skill-goal-planning-contract/1","complete":true,"originalObjective":original,"sourceRoot":root,"semantics":spec,"typedPorts":ports,"algorithm":"derive common state and separate typed action interfaces from actual independently qualified source behavior; link exact owned mechanisms; bounded shortest-path search over their combined transitions","actionReceipt":"exact skill name and zero-based original available-event index, preserving heterogeneous event schemas","originalAlgorithmSpecified":false,"actualExternalActionsAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false})))
}
fn rec_map(m:BTreeMap<String,Value>)->Value{json!({"op":"record","fields":m})}
fn len(x:Value)->Value{json!({"op":"length","value":x})}
fn and(xs:Vec<Value>)->Value{json!({"op":"and","items":xs})}
fn at(x:Value)->Value{json!({"op":"at","value":x,"key":c(json!(0))})}
fn goal(spec:&Multi,state:Value)->Result<Value,String>{spec.goal.lower(&spec.skills[0].port.state.keys().map(|k|(k.clone(),g(state.clone(),k))).collect())}
fn bind(port:&Port,source:&Value,path:&str,state:Value,event:Value)->Value{
 if path==port.initial{return state;}if path==port.events{return json!({"op":"array","items":[event]});}
 match source{Value::Object(m)=>rec_map(m.iter().map(|(k,x)|(k.clone(),bind(port,x,&format!("{path}/{}",ptr(k)),state.clone(),event.clone()))).collect()),Value::Array(a)=>json!({"op":"array","items":a.iter().enumerate().map(|(i,x)|bind(port,x,&format!("{path}/{i}"),state.clone(),event.clone())).collect::<Vec<_>>()}),_=>c(source.clone())}
}
fn build(spec:&Multi,projects:&Value)->Result<Value,String>{
 let mut functions=BTreeMap::new();let mut action_lists=vec![];let mut dispatch=json!({"op":"assert","condition":c(json!(false)),"code":"E_UNKNOWN_SKILL_ACTION","value":c(Value::Null)});let mut checks=vec![];
 for(i,s)in spec.skills.iter().enumerate().rev(){let source=&project(projects,&s.label).ok_or("E_EVIDENCE: prior skill unavailable")?["program"];let (linked,entry)=super::super::mechanism_linker::link(source,&s.name)?;for(k,f)in linked{if functions.insert(k,f).is_some(){return Err("E_COMPOSE: prior skill call namespace collision".into());}}
  let item=format!("event_{i}");let ordinal=format!("event_index_{i}");let input=json!({"op":"input","path":format!("/problem/available/{}",s.name)});
  action_lists.push(json!({"op":"map","value":input,"itemName":item,"indexName":ordinal,"body":rec(vec![("skill",c(json!(s.name))),("actionIndex",v(&ordinal)),("event",v(&item))])}));
  let args=bind(&s.port,&s.port.fixed_context,"",g(v("node"),"state"),g(v("action"),"event"));let call=json!({"op":"call","name":entry,"args":[args]});
  let trace=if s.port.trace.is_empty(){call}else{json!({"op":"get","value":call,"path":s.port.trace})};
  dispatch=iff(cmp("eq",g(v("action"),"skill"),c(json!(s.name))),at(trace),dispatch);
  if let Some(field)=&s.port.action_discriminator{if !s.port.action_values.is_empty(){checks.push(iff(cmp("eq",g(v("action_check"),"skill"),c(json!(s.name))),cmp("in",g(g(v("action_check"),"event"),field),c(json!(s.port.action_values))),c(json!(true))));}}
 }
 action_lists.reverse();let actions=json!({"op":"concat","args":action_lists});
 let mut valid=vec![v("valid_action")];valid.extend(checks);let valid=fold(v("actions"),c(json!(true)),"action_check","valid_action",and(valid));
 let allowed=and(vec![cmp("le",len(v("actions")),c(json!(16))),valid]);let initial=json!({"op":"input","path":"/problem/initial"});
 let receipt=rec(vec![("skill",g(v("action"),"skill")),("actionIndex",g(v("action"),"actionIndex"))]);
 super::bounded_source_search::build(initial,actions,allowed,dispatch,goal(spec,v("initial"))?,goal(spec,v("next"))?,receipt,spec.maximum,&functions)
}
fn eval_goal(spec:&Multi,state:&Value)->Result<bool,String>{let fields=spec.skills[0].port.state.iter().filter(|(_,t)|*t=="integer").map(|(k,_)|state[k].as_i64().map(|n|(k.clone(),n)).ok_or("E_TYPE: goal state integer")).collect::<Result<BTreeMap<_,_>,_>>()?;spec.goal.eval(&fields)}
#[derive(Clone)]struct Action{skill:usize,index:usize,event:Value}
fn action_list(spec:&Multi,available:&Value)->Result<Option<Vec<Action>>,String>{let mut actions=vec![];for(i,s)in spec.skills.iter().enumerate(){let rows=available[&s.name].as_array().ok_or("E_TYPE: available source skill event records")?;for(index,event)in rows.iter().enumerate(){if fields(event).as_ref()!=Some(&s.port.event){return Ok(None);}if let Some(field)=&s.port.action_discriminator{if !s.port.action_values.is_empty()&&!s.port.action_values.contains(&event[field]){return Ok(None);}}
 actions.push(Action{skill:i,index,event:event.clone()});if actions.len()>16{return Ok(None);}}}Ok(Some(actions))}
fn source_step(spec:&Multi,projects:&Value,state:&Value,action:&Action,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{let skill=&spec.skills[action.skill];let source=&project(projects,&skill.label).ok_or("E_EVIDENCE: prior skill unavailable")?["program"];let mut input=skill.port.fixed_context.clone();
 *input.pointer_mut(&skill.port.initial).ok_or("E_EVIDENCE: prior state path changed")?=state.clone();*input.pointer_mut(&skill.port.events).ok_or("E_EVIDENCE: prior event path changed")?=json!([action.event]);
 let run=crate::cognition::continuation::run(source,&input,grant,cancel)?;if run["state"]!="completed"{return Err("E_EVIDENCE: exact prior skill transition did not complete".into());}
 let trace=run["result"].pointer(&skill.port.trace).and_then(Value::as_array).ok_or("E_EVIDENCE: prior skill trace changed")?;
 if trace.len()!=1||fields(&trace[0]).as_ref()!=Some(&skill.port.state){return Err("E_EVIDENCE: prior skill state transition shape changed".into());}Ok(trace[0].clone())
}
fn independent(spec:&Multi,projects:&Value,initial:&Value,actions:Option<&[Action]>,grant:&Value,cancel:&AtomicBool)->Result<(String,Option<usize>),String>{
 let Some(actions)=actions else{return Ok(("invalid".into(),None));};let mut queue=VecDeque::from([(initial.clone(),0usize)]);let mut seen=BTreeSet::from([initial.to_string()]);let mut horizon=false;
 while let Some((state,depth))=queue.pop_front(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: independent multi-skill planning".into());}if eval_goal(spec,&state)?{return Ok(("planned".into(),Some(depth)));}if depth==spec.maximum{horizon=true;continue;}
  for action in actions{let next=source_step(spec,projects,&state,action,grant,cancel)?;if seen.insert(next.to_string()){if seen.len()>10000{return Err("E_RESOURCE: independent multi-source state search extent".into());}queue.push_back((next,depth+1));}}
 }
 Ok((if horizon{"horizon_exhausted"}else{"unreachable"}.into(),None))
}
fn verify(spec:&Multi,projects:&Value,initial:&Value,actions:Option<&[Action]>,expected:&(String,Option<usize>),actual:&Value,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if actual["status"]!=expected.0||actual["cost"].as_u64().map(|v|v as usize)!=expected.1{return Ok(false);}let Some(cost)=expected.1 else{return Ok(actual["actions"]==json!([])&&actual["states"]==json!([]));};
 let Some(path)=actual["actions"].as_array()else{return Ok(false)};let Some(states)=actual["states"].as_array()else{return Ok(false)};let Some(actions)=actions else{return Ok(false)};if path.len()!=cost||states.len()!=cost+1||states[0]!=*initial{return Ok(false);}
 let mut state=initial.clone();for(i,receipt)in path.iter().enumerate(){let Some(action)=actions.iter().find(|a|receipt["skill"]==spec.skills[a.skill].name&&receipt["actionIndex"]==a.index)else{return Ok(false)};state=source_step(spec,projects,&state,action,grant,cancel)?;if states[i+1]!=state{return Ok(false);}}
 eval_goal(spec,&state)
}
pub(crate) fn construct(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let original=q["objective"].as_str().ok_or("E_TYPE: multi-skill planning objective")?;let root=q["sourceRoot"].as_str().ok_or("E_TYPE: multi-skill planning source")?;
 let Some(contract)=probe(original,root,&q["projects"])?else{return Ok(json!({"state":"native-multi-skill-goal-planning-unresolved","complete":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));};
 let spec:Multi=serde_json::from_value(contract["semantics"].clone()).map_err(|e|e.to_string())?;let p=build(&spec,&q["projects"])?;let mut grant=q["grant"].clone();let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20).checked_sub(resident_bytes(q)?.saturating_mul(2)).ok_or("E_RESOURCE: multi-skill planning retention")?;grant["memoryBytes"]=json!(memory);
 let source_rows=|s:&Skill|project(&q["projects"],&s.label).unwrap()["prospectiveEvaluation"].as_array().unwrap();let first=source_rows(&spec.skills[0]);let mut cases=vec![];
 for i in 0..first.len().min(5){let initial=first[i]["input"].pointer(&spec.skills[0].port.initial).unwrap().clone();let mut available=BTreeMap::new();for s in &spec.skills{let rows=source_rows(s);let events=rows[i%rows.len()]["input"].pointer(&s.port.events).unwrap().as_array().unwrap();let mut selected=vec![];for e in events{if !selected.contains(e){selected.push(e.clone());if selected.len()==(if spec.maximum>=6||spec.skills.len()>3{1}else{2}){break;}}}available.insert(s.name.clone(),json!(selected));}
  cases.push((initial.clone(),json!(available)));if i==0{cases.push((initial,json!(spec.skills.iter().map(|s|(s.name.clone(),json!([]))).collect::<BTreeMap<_,_>>())));}}
 let mut rows=vec![];for(initial,available)in cases{let actions=action_list(&spec,&available)?;let expected=independent(&spec,&q["projects"],&initial,actions.as_deref(),&grant,cancel)?;let input=json!({"problem":{"initial":initial,"available":available}});let run=crate::cognition::continuation::run(&p,&input,&grant,cancel)?;
  if run["state"]!="completed"||!verify(&spec,&q["projects"],&initial,actions.as_deref(),&expected,&run["result"],&grant,cancel)?{return Ok(json!({"state":"native-multi-skill-goal-planning-verification-unresolved","complete":false,"contract":contract,"input":input,"independentMinimum":expected,"actual":run,"publicationAuthorized":false,"externalEffectsAuthorized":false}));}
  rows.push(json!({"input":input,"actual":run["result"],"independentExpected":expected,"matched":true,"origin":"independently acquired source observations, separately queried exact prior skill transitions and exhaustive shortest path"}));
 }
 let pin=digest("control.target-source-program",&p)?;let mut files=vec![];for language in ["python","java","javascript"]{let emitted=super::super::source_backends::emit(&json!({"program":p,"language":language}))?;files.extend(emitted["generatedFiles"].as_array().unwrap().iter().cloned().map(|mut f|{f["language"]=json!(language);f}));}
 let result=json!({"schema":"asterion.control.native-multi-skill-goal-planner/1","state":"native-multi-skill-goal-planning-source-proposed","originalObjective":original,"sourceRoot":root,"contract":contract,"program":p,"mechanismDigest":pin,"generatedFiles":files,"prospectiveEvaluation":rows,"complete":true,"objectiveComplete":false,"sourceSkillInterfacesIndependentlyDerived":true,"exactPriorSkillProgramsLinked":true,"differentActionSchemasPreserved":true,"nativeCombinedStateSearchInvented":true,"independentSourceExecutionShortestPathValidated":true,"actualOriginalExternalActionsExecuted":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});if resident_bytes(&result)?.saturating_mul(2)>memory{return Err("E_RESOURCE: multi-skill planner source retention".into());}Ok(result)
}
