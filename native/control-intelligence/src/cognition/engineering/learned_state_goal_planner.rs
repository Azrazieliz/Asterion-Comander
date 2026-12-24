//! Synthesize a new bounded shortest-path planner over an already learned
//! dynamic symbolic source. The previous executable, not a handwritten
//! duplicate of its action vocabulary, is the transition function.
use super::*;use std::collections::VecDeque;
fn project<'a>(projects:&'a Value,name:&str)->Option<&'a Value>{let rows=projects.as_array()?.iter().filter(|r|r["label"]==name||r["aliases"].as_array().is_some_and(|a|a.iter().any(|v|v==name))).collect::<Vec<_>>();if let [r]=rows.as_slice(){Some(&r["candidate"])}else{None}}
#[derive(Clone,Debug,Serialize,Deserialize)]struct SourceInterface{initial:String,events:String,trace:String,state:BTreeMap<String,String>,event:BTreeMap<String,String>,action_key:String,action_values:Vec<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]struct PlanningGoal{goal:Predicate,maximum:usize,interface:SourceInterface}
fn kind(v:&Value)->Option<&'static str>{if v.as_i64().is_some(){Some("integer")}else if v.is_boolean(){Some("boolean")}else if v.is_string(){Some("string")}else{None}}
fn fields(v:&Value)->Option<BTreeMap<String,String>>{v.as_object()?.iter().map(|(k,v)|kind(v).map(|t|(k.clone(),t.to_owned()))).collect()}
fn trace<'a>(v:&'a Value,path:&str)->Option<&'a Vec<Value>>{v.pointer(path)?.as_array()}
fn source_interface(candidate:&Value)->Result<SourceInterface,String>{
 let c=&candidate["contract"];if candidate["complete"]!=true||candidate["publicationAuthorized"]!=false||candidate["externalEffectsAuthorized"]!=false||c["schema"]!="asterion.control.symbolic-transducer-contract/1"||candidate["unboundedEquivalenceProven"]!=false{return Err("E_EVIDENCE: exact qualified learned symbolic source required".into());}
 analysis::pure_closed(&candidate["program"])?;if digest("control.target-source-program",&candidate["program"])?!=candidate["mechanismDigest"]{return Err("E_EVIDENCE: learned source program changed".into());}
 let top=|v:&Value|v.as_str().and_then(|x|x.strip_prefix('/')).filter(|x|ident(x)).map(str::to_owned).ok_or("E_TYPE: learned state/event top-level port");
 let initial=top(&c["originalStatePath"])?;let events=top(&c["originalEventPath"])?;let trace_path=c["originalTracePath"].as_str().ok_or("E_TYPE: source trace path")?.to_owned();
 let action_key=c["actionDiscriminator"].as_str().ok_or("E_TYPE: source action discriminator")?.to_owned();
 let action_values=c["actionVocabulary"].as_array().ok_or("E_TYPE: source action vocabulary")?.iter().map(|v|v.as_str().map(str::to_owned).ok_or("E_TYPE: action discriminator value")).collect::<Result<Vec<_>,_>>()?;
 let rows=candidate["prospectiveEvaluation"].as_array().ok_or("E_EVIDENCE: learned source observations")?;
 let first=rows.first().ok_or("E_EVIDENCE: learned source observations empty")?;
 let state=fields(&first["input"][&initial]).ok_or("E_TYPE: exact learned state record")?;let event=first["input"][&events].as_array().and_then(|a|a.first()).and_then(fields).ok_or("E_TYPE: exact learned event record")?;
 if state.is_empty()||event.is_empty()||event.get(&action_key).map(String::as_str)!=Some("string")||action_values.is_empty(){return Err("E_TYPE: learned source event interface".into());}
 let schema_fields=|key:&str|c[key].as_array().map(|v|v.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>()).unwrap_or_default();
 if state.keys().map(String::as_str).collect::<BTreeSet<_>>()!=schema_fields("stateFields")||event.keys().map(String::as_str).collect::<BTreeSet<_>>()!=schema_fields("eventFields"){return Err("E_EVIDENCE: learned source roles changed".into());}
 for row in rows{if row["matched"]!=true||fields(&row["input"][&initial]).as_ref()!=Some(&state)||row["input"][&events].as_array().is_none_or(|a|a.iter().any(|e|fields(e).as_ref()!=Some(&event)))||trace(&row["actual"],&trace_path).is_none_or(|a|a.iter().any(|v|fields(v).as_ref()!=Some(&state))){return Err("E_EVIDENCE: learned actual source observations contradict typed interface".into());}}
 Ok(SourceInterface{initial,events,trace:trace_path,state,event,action_key,action_values})
}
pub(crate) fn probe(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{
 let lines=original.split(['.',';','\n']).map(str::trim).filter(|x|!x.is_empty()).collect::<Vec<_>>();let Some(h)=lines.first()else{return Ok(None)};let title=h.to_ascii_lowercase();
 let Some(name)=title.strip_prefix("build a shortest state planner from ").or_else(||title.strip_prefix("create a shortest state planner from "))else{return Ok(None)};let name=name.trim_start_matches("the ").trim_start_matches("project ");
 let Some(candidate)=project(projects,name)else{return Ok(None)};let interface=source_interface(candidate)?;
 let mut goal=None;let mut maximum=None;for line in lines.iter().skip(1){let l=line.to_ascii_lowercase();if let Some(rest)=l.strip_prefix("goal "){let Some(p)=predicate(rest)else{return Ok(None)};if goal.replace(p).is_some(){return Ok(None);}}
 else if let Some(rest)=l.strip_prefix("within "){let Some(rest)=rest.strip_suffix(" actions")else{return Ok(None)};let Ok(n)=rest.parse::<usize>()else{return Ok(None)};if n==0||n>8||maximum.replace(n).is_some(){return Ok(None);}}
 else{return Ok(None);}}
 let(Some(goal),Some(maximum))=(goal,maximum)else{return Ok(None)};let mut used=BTreeSet::new();goal.names(&mut used);
 if used.is_empty()||used.iter().any(|k|interface.state.get(k).map(String::as_str)!=Some("integer")){return Ok(None);}
 let spec=PlanningGoal{goal,maximum,interface};
 use super::super::integrated_product::source_port_contract as port;
 let typed_state=port::record(spec.interface.state.iter().map(|(k,t)|(k.clone(),port::scalar(t))).collect());
 let typed_event=port::record(spec.interface.event.iter().map(|(k,t)|(k.clone(),port::scalar(t))).collect());
 let mut cost=port::scalar("integer");cost["nullable"]=json!(true);
 let ports=port::contract(port::record(BTreeMap::from([("initial".into(),typed_state.clone()),("actions".into(),port::array(typed_event.clone()))])),port::record(BTreeMap::from([("status".into(),port::scalar("string")),("cost".into(),cost),("actions".into(),port::array(typed_event)),("states".into(),port::array(typed_state))])));
 Ok(Some(json!({"schema":"asterion.control.learned-state-goal-planning-contract/1","complete":true,"originalObjective":original,"sourceRoot":root,"projectLabel":name,"learnedSourceRoot":candidate["sourceRoot"],"learnedProgramDigest":candidate["mechanismDigest"],"semantics":spec,"typedPorts":ports,"algorithm":"bounded shortest-path state-space search using exact learned source program as a parameterized transition oracle, full-state duplicate elimination, independent original learned source replay","goalUsesOriginalLearnedStateFields":true,"originalAlgorithmSpecified":false,"actualExternalActionsAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false})))
}
fn rec_map(m:BTreeMap<String,Value>)->Value{json!({"op":"record","fields":m})}
fn append(x:Value,y:Value)->Value{json!({"op":"concat","args":[x,{"op":"array","items":[y]}]})}
fn len(x:Value)->Value{json!({"op":"length","value":x})}
fn and(xs:Vec<Value>)->Value{json!({"op":"and","items":xs})}
fn at(x:Value)->Value{json!({"op":"at","value":x,"key":c(json!(0))})}
fn status(name:&str)->Value{c(json!({"status":name,"cost":null,"actions":[],"states":[]}))}
fn goal(spec:&PlanningGoal,state:Value)->Result<Value,String>{spec.goal.lower(&spec.interface.state.keys().map(|k|(k.clone(),g(state.clone(),k))).collect())}
fn build(spec:&PlanningGoal,source:&Value)->Result<Value,String>{
 let (functions,entry)=super::super::mechanism_linker::link(source,"learned_transition")?;
 let actions=json!({"op":"input","path":"/problem/actions"});let initial=json!({"op":"input","path":"/problem/initial"});
 let start=rec(vec![("state",v("initial")),("actions",c(json!([]))),("states",json!({"op":"array","items":[v("initial")]}))]);
 let start=letv("start",start,rec(vec![("frontier",json!({"op":"array","items":[v("start")]})),("seen",json!({"op":"array","items":[v("initial")]})),("solution",iff(goal(spec,v("initial"))?,v("start"),c(Value::Null)))]));
 let call=json!({"op":"call","name":entry,"args":[rec_map(BTreeMap::from([(spec.interface.initial.clone(),g(v("node"),"state")),(spec.interface.events.clone(),json!({"op":"array","items":[v("action")]}))]))]});
 let trace=if spec.interface.trace.is_empty(){call}else{json!({"op":"get","value":call,"path":spec.interface.trace})};
 let new=rec(vec![("state",v("next")),("actions",append(g(v("node"),"actions"),v("action"))),("states",append(g(v("node"),"states"),v("next")))]);
 let acc=v("layer");let insert=letv("new",new,rec(vec![("frontier",append(g(acc.clone(),"frontier"),v("new"))),("seen",append(g(acc.clone(),"seen"),v("next"))),("solution",iff(goal(spec,v("next"))?,v("new"),g(acc.clone(),"solution")))]));
 let one=iff(cmp("ne",g(acc.clone(),"solution"),c(Value::Null)),acc.clone(),letv("next",at(trace),iff(cmp("in",v("next"),g(acc.clone(),"seen")),acc.clone(),insert)));
 let expand=fold(v("actions"),v("next_layer"),"action","layer",one);
 let round=fold(g(v("search"),"frontier"),rec(vec![("frontier",c(json!([]))),("seen",g(v("search"),"seen")),("solution",c(Value::Null))]),"node","next_layer",expand);
 let iteration=json!({"op":"iterate","stateName":"search","indexName":"ordinal","initial":start,"maximum":c(json!(spec.maximum)),"condition":and(vec![cmp("ne",len(g(v("search"),"frontier")),c(json!(0))),cmp("eq",g(v("search"),"solution"),c(Value::Null))]),"body":round});
 let solution=g(g(v("done"),"state"),"solution");let output=iff(cmp("ne",solution.clone(),c(Value::Null)),rec(vec![("status",c(json!("planned"))),("cost",len(g(solution.clone(),"actions"))),("actions",g(solution.clone(),"actions")),("states",g(solution,"states"))]),iff(cmp("eq",len(g(g(v("done"),"state"),"frontier")),c(json!(0))),status("unreachable"),status("horizon_exhausted")));
 let valid_actions=fold(v("actions"),c(json!(true)),"action_check","valid_action",and(vec![v("valid_action"),cmp("in",g(v("action_check"),&spec.interface.action_key),c(json!(spec.interface.action_values)))]));
 let allowed=and(vec![cmp("le",len(v("actions")),c(json!(16))),valid_actions]);
 let body=letv("initial",initial,letv("actions",actions,iff(allowed,letv("done",iteration,output),status("invalid"))));
 let p=program(body,&functions);analysis::pure_closed(&p)?;Ok(p)
}
fn eval_goal(spec:&PlanningGoal,state:&Value)->Result<bool,String>{let fields=spec.interface.state.iter().filter(|(_,t)|*t=="integer").map(|(k,_)|state[k].as_i64().map(|n|(k.clone(),n)).ok_or("E_TYPE: goal state integer")).collect::<Result<BTreeMap<_,_>,_>>()?;spec.goal.eval(&fields)}
fn source_step(spec:&PlanningGoal,source:&Value,state:&Value,event:&Value,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let input=json!(BTreeMap::from([(spec.interface.initial.clone(),state.clone()),(spec.interface.events.clone(),json!([event]))]));
 let run=crate::cognition::continuation::run(source,&input,grant,cancel)?;
 if run["state"]!="completed"{return Err("E_EVIDENCE: exact learned source transition did not complete".into());}
 let trace=trace(&run["result"],&spec.interface.trace).ok_or("E_EVIDENCE: original transition trace")?;
 if trace.len()!=1||fields(&trace[0]).as_ref()!=Some(&spec.interface.state){return Err("E_EVIDENCE: original learned transition shape changed".into());}Ok(trace[0].clone())
}
fn key(v:&Value)->String{v.to_string()}
fn independent(spec:&PlanningGoal,source:&Value,initial:&Value,actions:&[Value],grant:&Value,cancel:&AtomicBool)->Result<(String,Option<usize>),String>{
 if actions.len()>16||actions.iter().any(|a|a[&spec.interface.action_key].as_str().is_none_or(|v|!spec.interface.action_values.iter().any(|s|s==v))){return Ok(("invalid".into(),None));}
 let mut queue=VecDeque::from([(initial.clone(),0usize)]);let mut visited=BTreeSet::from([key(initial)]);let mut hit_horizon=false;
 while let Some((state,depth))=queue.pop_front(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: independent learned state planning".into());}
  if eval_goal(spec,&state)?{return Ok(("planned".into(),Some(depth)));}if depth==spec.maximum{hit_horizon=true;continue;}
  for event in actions{let next=source_step(spec,source,&state,event,grant,cancel)?;if visited.insert(key(&next)){if visited.len()>10000{return Err("E_RESOURCE: independent state search extent".into());}queue.push_back((next,depth+1));}}
 }
 Ok((if hit_horizon{"horizon_exhausted"}else{"unreachable"}.into(),None))
}
fn verify(spec:&PlanningGoal,source:&Value,initial:&Value,available:&[Value],expected:&(String,Option<usize>),actual:&Value,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if actual["status"]!=expected.0||actual["cost"].as_u64().map(|x|x as usize)!=expected.1{return Ok(false);}
 let Some(cost)=expected.1 else{return Ok(actual["actions"]==json!([])&&actual["states"]==json!([]));};let Some(actions)=actual["actions"].as_array()else{return Ok(false)};let Some(states)=actual["states"].as_array()else{return Ok(false)};
 if actions.len()!=cost||states.len()!=cost+1||states[0]!=*initial{return Ok(false);}let mut current=initial.clone();for(i,a)in actions.iter().enumerate(){if !available.contains(a){return Ok(false);}current=source_step(spec,source,&current,a,grant,cancel)?;if current!=states[i+1]{return Ok(false);}}
 eval_goal(spec,&current)
}
pub(crate) fn construct(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let original=q["objective"].as_str().ok_or("E_TYPE: learned state planning objective")?;let root=q["sourceRoot"].as_str().ok_or("E_TYPE: learned state planning source")?;
 let Some(contract)=probe(original,root,&q["projects"])?else{return Ok(json!({"state":"native-learned-state-goal-planning-unresolved","complete":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));};
 let candidate=project(&q["projects"],contract["projectLabel"].as_str().unwrap()).unwrap();let spec:PlanningGoal=serde_json::from_value(contract["semantics"].clone()).map_err(|e|e.to_string())?;
 let source=&candidate["program"];let p=build(&spec,source)?;let mut grant=q["grant"].clone();let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20).checked_sub(resident_bytes(q)?.saturating_mul(2)).ok_or("E_RESOURCE: learned planner source retention")?;grant["memoryBytes"]=json!(memory);
 let source_rows=candidate["prospectiveEvaluation"].as_array().unwrap();let mut cases=vec![];for row in source_rows.iter().take(6){let initial=row["input"][&spec.interface.initial].clone();let mut events=vec![];for event in row["input"][&spec.interface.events].as_array().unwrap(){if !events.contains(event){events.push(event.clone());if events.len()==(if spec.maximum>=6{2}else{3}){break;}}}cases.push((initial.clone(),events));cases.push((initial,vec![]));}
 let mut rows=vec![];for(initial,actions)in cases{let input=json!({"problem":{"initial":initial,"actions":actions}});let expected=independent(&spec,source,&initial,&actions,&grant,cancel)?;let run=crate::cognition::continuation::run(&p,&input,&grant,cancel)?;
  if run["state"]!="completed"||!verify(&spec,source,&initial,&actions,&expected,&run["result"],&grant,cancel)?{return Ok(json!({"state":"native-learned-state-goal-planning-verification-unresolved","complete":false,"contract":contract,"input":input,"independentMinimum":expected,"actual":run,"publicationAuthorized":false,"externalEffectsAuthorized":false}));}
  rows.push(json!({"input":input,"actual":run["result"],"independentExpected":expected,"matched":true,"origin":"prior independent actual source state/event observations, separate shortest-path source queries"}));
 }
 let pin=digest("control.target-source-program",&p)?;let mut files=vec![];for language in ["python","java","javascript"]{let emitted=super::super::source_backends::emit(&json!({"program":p,"language":language}))?;files.extend(emitted["generatedFiles"].as_array().unwrap().iter().cloned().map(|mut f|{f["language"]=json!(language);f}));}
 let result=json!({"schema":"asterion.control.native-learned-state-goal-planner/1","state":"native-learned-state-goal-planning-source-proposed","originalObjective":original,"sourceRoot":root,"contract":contract,"program":p,"mechanismDigest":pin,"generatedFiles":files,"prospectiveEvaluation":rows,"complete":true,"objectiveComplete":false,"exactLearnedTransitionSourceLinked":true,"nativeParameterizedStateSearchInvented":true,"independentSourceExecutionShortestPathValidated":true,"actualOriginalExternalActionsExecuted":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});if resident_bytes(&result)?.saturating_mul(2)>memory{return Err("E_RESOURCE: learned state goal planner source retention".into());}Ok(result)
}
