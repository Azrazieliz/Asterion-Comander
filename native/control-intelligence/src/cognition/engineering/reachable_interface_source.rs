//! Recover a UI action model directly from an acquired, owned pure event source.
//! Neither a per-action guard/handler catalog nor an existing project schema
//! is assumed. Witnesses must factor actual uninterrupted execution into
//! single-event state transitions; matching shape alone is not enough.
#[path="interface_goal_language.rs"] mod goal_language;
use super::reachable_interface::metering::{Executor,Immediate};
use super::{digest,nonempty,program,resident_bytes};
use serde_json::{json,Map,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn ptr(k:&str)->String{format!("/{}",k.replace("~","~0").replace("/","~1"))}
fn i(path:&str)->Value{json!({"op":"input","path":path})}
fn c(v:&Value)->Value{json!({"op":"const","value":v})}
fn keys(x:&Value)->Option<BTreeSet<String>>{Some(x.as_object()?.keys().cloned().collect())}
fn trace<'a>(v:&'a Value,path:&str)->Option<&'a Vec<Value>>{v.pointer(path)?.as_array()}
fn original(p:&Value,v:&Value,g:&Value,remaining:&mut u64,meter:&mut super::reachable_interface::metering::Meter,executor:&mut dyn Executor,cancel:&AtomicBool)->Result<Value,String>{
    if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: source UI acquisition".into());}
    *remaining=remaining.checked_sub(1).ok_or("E_RESOURCE: original source factoring call grant")?;
    let r=meter.run(p,v,g,cancel,executor)?;
    if r["state"]!="completed"{return Err("E_SOURCE: original source did not complete; cannot assume interaction semantics".into());}Ok(r["result"].clone())
}
pub(super) fn bind_original_goal(objective:&str,states:&[&Value])->Result<(Value,Value),String>{goal_language::bind(objective,states)}
pub(super) fn acquire(q:&Value,cancel:&AtomicBool)->Result<Value,String>{acquire_with(q,cancel,&mut Immediate)}
pub(super) fn acquire_with(q:&Value,cancel:&AtomicBool,executor:&mut dyn Executor)->Result<Value,String>{
    let project=&q["project"];let p=&project["program"];super::validate_owned_execution(p)?;
    let pin=digest("control.target-source-program",p)?;
    if project["mechanismDigest"]!=pin{return Err("E_INTEGRITY: acquired mechanism pin mismatch".into());}
    let source_root=nonempty(project,"sourceRoot")?;let title=nonempty(q,"title")?;let objective=nonempty(q,"objective")?;
    if q.get("initialState").is_some_and(|s|!s.is_object()) {return Err("E_TYPE: optional original initial state".into());}
    let rows=project["prospectiveEvaluation"].as_array().ok_or("E_EVIDENCE: original event source replay observations")?;
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20).min(256<<20);
    if resident_bytes(q)?>memory/2 {return Err("E_RESOURCE: source interface acquisition extent".into());}
    let initial_calls=q["grant"]["calls"].as_u64().unwrap_or(2048).min(32768);let mut remaining=initial_calls;
    let per=json!({"steps":q["grant"]["replayStepsPerCall"].as_u64().unwrap_or(200000).min(500000),"primitiveWork":q["grant"]["replayWorkPerCall"].as_u64().unwrap_or(3000000).min(10000000),"memoryBytes":memory/2});
    let mut meter=super::reachable_interface::metering::Meter::new(&q["grant"],initial_calls.saturating_mul(per["steps"].as_u64().unwrap()),initial_calls.saturating_mul(per["primitiveWork"].as_u64().unwrap()))?;
    // Use independent input values, never repeated copies of one observation.
    let mut witnesses=vec![]; let mut unique=BTreeSet::new();
    for row in rows {
        if row.get("input").is_none()||row.get("actual").is_none()||row["matched"]==false{continue;}
        let data=&row["input"];if !unique.insert(serde_json::to_string(data).map_err(|e|e.to_string())?){continue;}
        if data.as_object().is_none_or(|o|o.len()!=2){continue;}
        let output=original(p,data,&per,&mut remaining,&mut meter,executor,cancel)?;
        if output!=row["actual"]{return Err("E_INTEGRITY: supplied observations disagree with fresh source replay".into());}
        witnesses.push((data.clone(),output));if witnesses.len()==3{break;}
    }
    if witnesses.len()<2{return Err("E_EVIDENCE: at least two distinct original source traces".into());}
    let (sample,out)=&witnesses[0];let src=sample.as_object().unwrap();
    let mut ports=vec![];
    let possible_output=std::iter::once(String::new()).chain(out.as_object().into_iter().flat_map(|o|o.keys().map(|k|ptr(k)))).collect::<Vec<_>>();
    for (state_key,s) in src{let Some(state_keys)=keys(s) else{continue};
        if state_keys.is_empty(){continue;}
        for event_key in src.keys().filter(|k|*k!=state_key){
            for path in &possible_output {
                if witnesses.iter().all(|(input,actual)|{
                    let Some(ev)=input[event_key].as_array()else{return false};let Some(t)=trace(actual,path)else{return false};
                    keys(&input[state_key]).as_ref()==Some(&state_keys)&&(2..=64).contains(&ev.len())&&ev.iter().all(Value::is_object)
                        &&ev.len()==t.len()&&t.iter().all(|v|keys(v).as_ref()==Some(&state_keys))
                }){ports.push((state_key.clone(),event_key.clone(),path.clone()));}
            }
        }
    }
    if ports.len()!=1{return Err("E_UNRESOLVED: original state/event/trace port roles are ambiguous or unsupported".into());}
    let (state_key,event_key,trace_path)=ports.pop().unwrap();
    let all=witnesses.iter().flat_map(|(input,_)|input[&event_key].as_array().unwrap().iter()).collect::<Vec<_>>();
    let event_keys=keys(all[0]).ok_or("E_TYPE: original event shape")?;
    if !all.iter().all(|e|keys(e).as_ref()==Some(&event_keys)){return Err("E_UNRESOLVED: inconsistent original event fields".into());}
    // An observed categorical string alone is not enough: require repeated
    // occurrences of each candidate action and reject ambiguous discriminators.
    let mut possible=vec![];
    for k in &event_keys{let mut counts=BTreeMap::<String,usize>::new();let ok=all.iter().all(|e|{
        if let Some(s)=e[k].as_str().filter(|s|!s.is_empty()&&s.len()<=128){*counts.entry(s.into()).or_default()+=1;true}else{false}});
        if ok&&(2..=16).contains(&counts.len())&&counts.values().all(|n|*n>=2){possible.push((k.clone(),counts));}
    }
    if possible.len()!=1{return Err("E_UNRESOLVED: no unique observed action discriminator".into());}
    let(disc,counts)=possible.pop().unwrap();let mut arg_samples=BTreeMap::<String,Vec<Value>>::new();
    let mut factored=0usize;
    for(input,expected)in &witnesses{
        let mut current=input[&state_key].clone();let events=input[&event_key].as_array().unwrap();
        for (k,e) in events.iter().enumerate(){
            let step=Value::Object([(state_key.clone(),current),(event_key.clone(),json!([e]))].into_iter().collect());
            let actual=original(p,&step,&per,&mut remaining,&mut meter,executor,cancel)?;
            let single=trace(&actual,&trace_path).filter(|v|v.len()==1).ok_or("E_EVIDENCE: original source single event output is not one state")?;
            if single[0]!=trace(expected,&trace_path).unwrap()[k]{return Err("E_UNRESOLVED: observed state is insufficient to resume the original event sequence".into());}
            current=single[0].clone();factored+=1;
            let name=e[&disc].as_str().unwrap();let mut params=e.as_object().unwrap().clone();params.remove(&disc);
            let args=Value::Object(params);let list=arg_samples.entry(name.to_owned()).or_default();if list.len()<2&&!list.contains(&args){list.push(args);}
        }
    }
    let (functions,entry)=super::mechanism_linker::link(p,"acquired-original-event-interface")?;
    let supplied=q.get("initialState");
    let shared_initial=witnesses.iter().all(|(input,_)|input[&state_key]==sample[&state_key]);
    let requested_example=q["initialStateSelection"]=="first-recorded-demonstration";
    if supplied.is_none()&&!shared_initial&&!requested_example{return Ok(json!({"schema":"asterion.control.source-interface-clarification/1","state":"initial-state-unresolved","reason":"Original source examples start in different states; a test example is not an authoritative application starting state.","stateFields":keys(&sample[&state_key]),"generatedFiles":[],"externalEffectsAuthorized":false}));}
    let initial=supplied.unwrap_or(&sample[&state_key]);
    if keys(initial)!=keys(&sample[&state_key]){return Err("E_TYPE: initial state outside original observed shape".into());}
    let (body,goal_grounding)=if let Some(spec)=q.get("goalState"){
        let vars=spec.as_object().filter(|v|!v.is_empty()&&v.len()<=12).ok_or("E_EVIDENCE: explicit desired final state properties")?;
        if vars.keys().any(|k|initial.get(k).is_none()){return Err("E_TYPE: goal state outside original observed shape".into());}
        (json!({"op":"and","items":vars.iter().map(|(k,v)|json!({"op":"compare","operator":"eq","args":[i(&format!("/state{}",ptr(k))),c(v)]})).collect::<Vec<_>>()}),json!({"kind":"explicit-state-record","value":vars}))
    }else{
        let mut observed=vec![initial];for (input,outputs)in &witnesses{observed.push(&input[&state_key]);observed.extend(trace(outputs,&trace_path).unwrap());}
        match goal_language::bind(&objective,&observed){Ok(v)=>v,Err(reason)=>return Ok(json!({"schema":"asterion.control.source-interface-clarification/1","state":"original-goal-unresolved","reason":reason,"exactOriginalObjective":objective,"stateFields":keys(initial),"generatedFiles":[],"externalEffectsAuthorized":false}))}
    };
    let goal=program(body,&BTreeMap::new());
    let mut actions=vec![];
    for(k,examples)in arg_samples {
        let fields=event_keys.iter().map(|f|(f.clone(),if f==&disc{c(&json!(k))}else{i(&format!("/arguments{}",ptr(f)))})).collect::<Map<_,_>>();
        let opaque_input=json!({"op":"record","fields":{(&state_key):i("/state"),(&event_key):{"op":"array","items":[{"op":"record","fields":fields}]}}});
        let invocation=json!({"op":"call","name":entry,"args":[opaque_input]});
        let projected=if trace_path.is_empty(){invocation}else{json!({"op":"get","value":invocation,"path":trace_path})};
        let transition=program(json!({"op":"at","value":projected,"key":c(&json!(0))}),&functions);
        actions.push(json!({"id":k,"available":program(c(&json!(true)),&BTreeMap::new()),"transition":transition,"argumentExamples":examples}));
    }
    let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["calls"]=json!(remaining);let (steps,work)=meter.remaining();grant["aggregateSteps"]=json!(steps);grant["aggregatePrimitiveWork"]=json!(work);
    let req=json!({"title":title,"objective":objective,"sourceRoot":source_root,"initialState":initial,"goalPredicate":goal,"actions":actions,"grant":grant});
    let mut result=super::reachable_interface::invent_with(&req,cancel,executor)?;
    result["acquiredInteractionSource"]=json!({"schema":"asterion.control.source-derived-interaction-adapter/1","originalProgramDigest":pin,"originalSourceRoot":source_root,"distinctPriorFullTracesReplayed":witnesses.len(),"individualOriginalTransitionsComparedWithUninterruptedTrace":factored,"acquisitionSourceCalls":initial_calls-remaining,"originalSourceExecutionReceipt":meter.receipt(),"inferredStateInput":state_key,"inferredEventInput":event_key,"inferredTracePath":trace_path,"inferredActionDiscriminator":disc,"observedActionCounts":counts,"sourceActionsCatalogProvided":false,"screenMapProvided":false,"sourceRegisterStateGenerallySufficientProven":false,"separateSourceAvailabilityPredicateInferred":false,"admission":"actions submit local candidate events; the original source determines their effect","explicitGoalState":q.get("goalState"),"goalGrounding":goal_grounding,"derivedGoalSource":goal,"initialStateBasis":if supplied.is_some(){"explicit"}else if requested_example{"explicit owner selection: first original demonstration, not production state"}else{"shared by all actual source replay inputs"}});
    result["evidence"]["actionProgramsAndInputExamplesExternallySupplied"]=json!(false);
    result["evidence"]["acquiredOriginalWholeProgramAndObservationsExternallySupplied"]=json!(true);
    Ok(result)
}
