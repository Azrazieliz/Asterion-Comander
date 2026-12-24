//! Reuse an independently learned executable interaction skill as a planning
//! model. Compose its state topology with the user's ordered observation goal,
//! synthesize a shortest action policy, and qualify actual old/new source.
use super::{analysis,digest,program,resident_bytes};use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet,VecDeque},sync::atomic::{AtomicBool,Ordering}};
fn project<'a>(projects:&'a Value,name:&str)->Option<&'a Value>{let rows=projects.as_array()?.iter().filter(|r|r["label"]==name||r["aliases"].as_array().is_some_and(|a|a.iter().any(|v|v==name))).collect::<Vec<_>>();if let [r]=rows.as_slice(){Some(&r["candidate"])}else{None}}
fn words(s:&str,separator:&str)->Option<Vec<String>>{let rows=s.split(separator).map(str::trim).map(str::to_owned).collect::<Vec<_>>();if rows.is_empty()||rows.len()>12||rows.iter().any(|s|s.is_empty()||s.len()>80){None}else{Some(rows)}}
pub(super) fn probe(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{
 let lines=original.split(['.',';','\n']).map(str::trim).filter(|x|!x.is_empty()).collect::<Vec<_>>();let Some(h)=lines.first()else{return Ok(None)};let lower=h.to_ascii_lowercase();
 let Some(name)=lower.strip_prefix("build a shortest action planner from ").or_else(||lower.strip_prefix("create a shortest action planner from "))else{return Ok(None)};let name=name.trim_start_matches("the ").trim_start_matches("project ");
 let Some(candidate)=project(projects,name)else{return Ok(None)};let topology=super::active_automaton_invention::verified_topology(candidate)?;
 let outputs=topology["transitions"].as_array().unwrap().iter().map(|t|t["output"].as_str().map(str::to_owned)).collect::<Option<BTreeSet<_>>>();let Some(outputs)=outputs else{return Ok(None)};
 let mut goal=None;let mut avoid=vec![];for line in lines.iter().skip(1){let l=line.to_ascii_lowercase();
  if l.starts_with("observe "){let Some(v)=words(&line[8..]," then ")else{return Ok(None)};if goal.replace(v).is_some(){return Ok(None);}}
  else if l.starts_with("avoid "){let Some(v)=words(&line[6..],",")else{return Ok(None)};if !avoid.is_empty(){return Ok(None);}avoid=v;}
  else{return Ok(None);}
 }
 let Some(goal)=goal else{return Ok(None)};if goal.iter().chain(avoid.iter()).any(|x|!outputs.contains(x))||goal.iter().any(|x|avoid.contains(x)){return Ok(None);}
 Ok(Some(json!({"schema":"asterion.control.protocol-goal-planning-contract/1","complete":true,"originalObjective":original,"sourceRoot":root,"projectLabel":name,"learnedSourceRoot":candidate["sourceRoot"],"learnedProgramDigest":candidate["mechanismDigest"],"originalBehavioralSourceDigest":candidate["sourceProgramDigest"],"orderedDesiredObservations":goal,"avoidObservations":avoid,"sourceActionAlphabet":topology["alphabet"],"algorithm":"derive product states of learned interaction topology and ordered goal progress, solve shortest paths, replay supplied history, propose remaining action sequence","goalAppliesAfterHistory":true,"boundedLearnedModelNotUnboundedOriginalEquivalence":true,"originalAlgorithmSpecified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false})))
}
type Key=(usize,usize);
#[derive(Clone)]struct Edge{from:usize,to:usize,action:Value,output:String}
fn edges(t:&Value)->Vec<Edge>{t["transitions"].as_array().unwrap().iter().map(|r|Edge{from:r["from"].as_u64().unwrap()as usize,to:r["to"].as_u64().unwrap()as usize,action:r["action"].clone(),output:r["output"].as_str().unwrap().into()}).collect()}
fn advance(goal:&[String],avoid:&BTreeSet<String>,progress:usize,output:&str)->Option<usize>{if avoid.contains(output){None}else if goal.get(progress).is_some_and(|s|s==output){Some(progress+1)}else{Some(progress)}}
fn policy(state_count:usize,edges:&[Edge],goal:&[String],avoid:&BTreeSet<String>)->Result<(Vec<Value>,BTreeMap<Key,usize>),String>{
 let mut reverse=BTreeMap::<Key,Vec<(Key,usize)>>::new();for p in 0..goal.len(){for(i,e)in edges.iter().enumerate(){if let Some(next)=advance(goal,avoid,p,&e.output){reverse.entry((e.to,next)).or_default().push(((e.from,p),i));}}}
 let mut distance=BTreeMap::new();let mut choice=BTreeMap::<Key,usize>::new();let mut todo=VecDeque::new();for state in 0..state_count{distance.insert((state,goal.len()),0usize);todo.push_back((state,goal.len()));}
 while let Some(key)=todo.pop_front(){let next=distance[&key]+1;for (previous,edge)in reverse.get(&key).into_iter().flatten(){if !distance.contains_key(previous){distance.insert(*previous,next);choice.insert(*previous,*edge);todo.push_back(*previous);}else if distance[previous]==next&&choice.get(previous).is_some_and(|old|edge<old){choice.insert(*previous,*edge);}}}
 let mut rows=vec![];for((state,progress),remaining)in &distance{if let Some(id)=choice.get(&(*state,*progress)){let e=&edges[*id];let next=advance(goal,avoid,*progress,&e.output).ok_or("E_INVARIANT: derived policy forbidden output")?;
  if distance.get(&(e.to,next)).copied()!=Some(remaining-1){return Err("E_INVARIANT: plan distance not decreasing".into());}
  rows.push(json!({"state":state,"progress":progress,"remaining":remaining,"action":e.action,"output":e.output,"nextState":e.to,"nextProgress":next}));
 }else{rows.push(json!({"state":state,"progress":progress,"remaining":0,"action":null,"output":null,"nextState":state,"nextProgress":progress}));}}
 Ok((rows,distance))
}
fn independent_distance(state:usize,edges:&[Edge],goal:&[String],avoid:&BTreeSet<String>)->Option<usize>{
 let mut queue=VecDeque::from([((state,0usize),0usize)]);let mut visited=BTreeSet::from([(state,0usize)]);
 while let Some(((s,p),d))=queue.pop_front(){if p==goal.len(){return Some(d);}for e in edges.iter().filter(|e|e.from==s){if let Some(next)=advance(goal,avoid,p,&e.output){if visited.insert((e.to,next)){queue.push_back(((e.to,next),d+1));}}}}
 None
}
fn c(v:Value)->Value{json!({"op":"const","value":v})}fn v(n:&str)->Value{json!({"op":"var","name":n})}fn g(x:Value,k:&str)->Value{json!({"op":"get","value":x,"path":format!("/{k}")})}
fn cmp(op:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":op,"args":[a,b]})}fn eq(a:Value,b:Value)->Value{cmp("eq",a,b)}
fn iff(condition:Value,a:Value,b:Value)->Value{json!({"op":"if","condition":condition,"then":a,"else":b})}
fn and(xs:Vec<Value>)->Value{json!({"op":"and","items":xs})}
fn rec(m:Vec<(&str,Value)>)->Value{json!({"op":"record","fields":m.into_iter().collect::<BTreeMap<_,_>>()})}
fn letv(name:&str,value:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":name,"value":value}],"body":body})}
fn filter(xs:Value,item:&str,body:Value)->Value{json!({"op":"filter","value":xs,"itemName":item,"indexName":format!("filter_index_{item}"),"body":body})}
fn at(x:Value)->Value{json!({"op":"at","value":x,"key":c(json!(0))})}
fn len(x:Value)->Value{json!({"op":"length","value":x})}
fn append(x:Value,y:Value)->Value{json!({"op":"concat","args":[x,{"op":"array","items":[y]}]})}
fn result(status:&str)->Value{c(json!({"status":status,"actions":[],"observations":[],"cost":null}))}
fn build(topology:&Value,rows:Vec<Value>,max:usize)->Result<Value,String>{
 let history=json!({"op":"input","path":"/problem/history"});
 let transitions=c(topology["transitions"].clone());
 let matches=filter(transitions,"edge",and(vec![eq(g(v("edge"),"from"),g(v("replay"),"state")),eq(g(v("edge"),"action"),v("symbol"))]));
 let replay=letv("matches",matches,iff(eq(len(v("matches")),c(json!(1))),rec(vec![("state",g(at(v("matches")),"to")),("valid",c(json!(true)))]),rec(vec![("state",g(v("replay"),"state")),("valid",c(json!(false)))])));
 let replay=json!({"op":"fold","value":history,"initial":c(json!({"state":0,"valid":true})),"itemName":"symbol","indexName":"history_index","accumulatorName":"replay","body":iff(g(v("replay"),"valid"),replay,v("replay"))});
 let lookup=|state:Value,progress:Value|filter(v("policy"),"entry",and(vec![eq(g(v("entry"),"state"),state),eq(g(v("entry"),"progress"),progress)]));
 let current=g(v("walk"),"entry");let successor=lookup(g(current.clone(),"nextState"),g(current.clone(),"nextProgress"));
 let initial=rec(vec![("entry",v("entry")),("actions",c(json!([]))),("observations",c(json!([])))]);
 let body=letv("next",at(successor),rec(vec![("entry",v("next")),("actions",append(g(v("walk"),"actions"),g(current.clone(),"action"))),("observations",append(g(v("walk"),"observations"),g(current.clone(),"output")))]));
 let iteration=json!({"op":"iterate","stateName":"walk","indexName":"ordinal","initial":initial,"maximum":c(json!(max)),"condition":cmp("gt",g(current,"remaining"),c(json!(0))),"body":body});
 let planned=letv("done",iteration,json!({"op":"assert","condition":g(v("done"),"complete"),"code":"E_PROTOCOL_PLAN_NOT_TERMINATED","value":rec(vec![("status",c(json!("planned"))),("actions",g(g(v("done"),"state"),"actions")),("observations",g(g(v("done"),"state"),"observations")),("cost",g(v("entry"),"remaining"))])}));
 let valid=letv("policy",c(json!(rows)),letv("starting_options",lookup(g(v("prior"),"state"),c(json!(0))),iff(eq(len(v("starting_options")),c(json!(0))),result("unreachable"),letv("entry",at(v("starting_options")),planned))));
 let p=program(letv("prior",replay,iff(g(v("prior"),"valid"),valid,result("invalid"))),&BTreeMap::new());analysis::pure_closed(&p)?;Ok(p)
}
fn replay(history:&[Value],edges:&[Edge])->Option<(usize,Vec<Value>)>{let mut state=0;let mut outputs=vec![];for action in history{let edge=edges.iter().find(|e|e.from==state&&&e.action==action)?;state=edge.to;outputs.push(json!(edge.output));}Some((state,outputs))}
pub(super) fn construct(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let original=q["objective"].as_str().ok_or("E_TYPE: protocol planning objective")?;let root=q["sourceRoot"].as_str().ok_or("E_TYPE: protocol planning provenance")?;
 let Some(contract)=probe(original,root,&q["projects"])?else{return Ok(json!({"state":"native-protocol-goal-planning-unresolved","complete":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));};
 let candidate=project(&q["projects"],contract["projectLabel"].as_str().unwrap()).unwrap();let topology=super::active_automaton_invention::verified_topology(candidate)?;
 let edges=edges(&topology);let goal=contract["orderedDesiredObservations"].as_array().unwrap().iter().map(|v|v.as_str().unwrap().to_owned()).collect::<Vec<_>>();let avoid=contract["avoidObservations"].as_array().unwrap().iter().map(|v|v.as_str().unwrap().to_owned()).collect::<BTreeSet<_>>();
 let state_count=topology["states"].as_array().unwrap().len();let (rows,distance)=policy(state_count,&edges,&goal,&avoid)?;let p=build(&topology,rows,state_count*(goal.len()+1))?;
 let mut grant=q["grant"].clone();let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20).checked_sub(resident_bytes(q)?.saturating_mul(2)).ok_or("E_RESOURCE: source planning retention")?;grant["memoryBytes"]=json!(memory);
 let mut evaluations=vec![];for state in topology["states"].as_array().unwrap(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: protocol planning".into());}
  let history=state["accessActions"].as_array().unwrap().clone();let (initial,prior_trace)=replay(&history,&edges).ok_or("E_EVIDENCE: original learned access history")?;let minimum=independent_distance(initial,&edges,&goal,&avoid);if distance.get(&(initial,0)).copied()!=minimum{return Err("E_EVIDENCE: independent shortest-path oracle disagreed".into());}
  let input=json!({"problem":{"history":history}});let run=crate::cognition::continuation::run(&p,&input,&grant,cancel)?;if run["state"]!="completed"{return Err("E_EVIDENCE: generated protocol planner did not complete".into());}
  let output=&run["result"];if output["cost"].as_u64().map(|v|v as usize)!=minimum{return Err("E_EVIDENCE: generated protocol planner cost differs from independent oracle".into());}
  if let Some(minimum)=minimum{if output["status"]!="planned"||output["actions"].as_array().is_none_or(|a|a.len()!=minimum){return Err("E_EVIDENCE: generated protocol plan invalid".into());}
   let mut full=history.clone();full.extend(output["actions"].as_array().unwrap().iter().cloned());let (_,trace)=replay(&full,&edges).ok_or("E_EVIDENCE: generated plan invalid learned action")?;let planned=&trace[prior_trace.len()..];if output["observations"]!=json!(planned){return Err("E_EVIDENCE: generated plan observation trace differs".into());}let mut progress=0;for v in planned{progress=advance(&goal,&avoid,progress,v.as_str().unwrap()).ok_or("E_EVIDENCE: generated plan encountered avoided observation")?;}if progress!=goal.len(){return Err("E_EVIDENCE: generated plan misses goal order".into());}
   let old=&candidate["contract"];let mut source_input=old["originalFixedContext"].clone();*source_input.pointer_mut(old["sourceActionPath"].as_str().unwrap()).ok_or("E_EVIDENCE: original source input path changed")?=json!(full);
   let replayed=crate::cognition::continuation::run(&candidate["program"],&source_input,&grant,cancel)?;if replayed["state"]!="completed"||replayed["result"].pointer(old["observableTracePath"].as_str().unwrap())!=Some(&json!(trace)){return Err("E_EVIDENCE: exact learned source contradicts generated plan".into());}
  }else if output!=&json!({"status":"unreachable","actions":[],"observations":[],"cost":null}){return Err("E_EVIDENCE: unreachable plan fabricated".into());}
  evaluations.push(json!({"input":input,"actual":output,"independentMinimumCost":minimum,"matched":true,"origin":"every learned state access history, independent forward BFS and exact learned source replay"}));
 }
 let pin=digest("control.target-source-program",&p)?;let mut files=vec![];for language in ["python","java","javascript"]{let emitted=super::source_backends::emit(&json!({"program":p,"language":language}))?;files.extend(emitted["generatedFiles"].as_array().unwrap().iter().cloned().map(|mut f|{f["language"]=json!(language);f}));}
 let result=json!({"schema":"asterion.control.native-protocol-goal-planner/1","state":"native-protocol-goal-planning-source-proposed","originalObjective":original,"sourceRoot":root,"contract":contract,"program":p,"mechanismDigest":pin,"generatedFiles":files,"prospectiveEvaluation":evaluations,"complete":true,"objectiveComplete":false,"learnedSourceTopologyReconstructedExact":true,"shortestGoalPolicyInventedFromLearnedSkill":true,"allLearnedStatePlansIndependentlyQualified":true,"actualOriginalExternalActionsExecuted":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});if resident_bytes(&result)?.saturating_mul(2)>memory{return Err("E_RESOURCE: planning source retention".into());}Ok(result)
}
