//! Recover a UI action model directly from an acquired, owned pure event source.
//! Neither a per-action guard/handler catalog nor an existing project schema
//! is assumed. Witnesses must factor actual uninterrupted execution into
//! single-event state transitions; matching shape alone is not enough.
use super::{digest,nonempty,program,resident_bytes};
use serde_json::{json,Map,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn ptr(k:&str)->String{format!("/{}",k.replace("~","~0").replace("/","~1"))}
fn i(path:&str)->Value{json!({"op":"input","path":path})}
fn c(v:&Value)->Value{json!({"op":"const","value":v})}
fn keys(x:&Value)->Option<BTreeSet<String>>{Some(x.as_object()?.keys().cloned().collect())}
fn trace<'a>(v:&'a Value,path:&str)->Option<&'a Vec<Value>>{v.pointer(path)?.as_array()}
fn original(p:&Value,v:&Value,g:&Value,remaining:&mut u64,cancel:&AtomicBool)->Result<Value,String>{
    if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: source UI acquisition".into());}
    *remaining=remaining.checked_sub(1).ok_or("E_RESOURCE: original source factoring call grant")?;
    let r=crate::cognition::continuation::run(p,v,g,cancel)?;
    if r["state"]!="completed"{return Err("E_SOURCE: original source did not complete; cannot assume interaction semantics".into());}Ok(r["result"].clone())
}
pub(super) fn acquire(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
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
    // Use independent input values, never repeated copies of one observation.
    let mut witnesses=vec![]; let mut unique=BTreeSet::new();
    for row in rows {
        if row.get("input").is_none()||row.get("actual").is_none()||row["matched"]==false{continue;}
        let data=&row["input"];if !unique.insert(serde_json::to_string(data).map_err(|e|e.to_string())?){continue;}
        if data.as_object().is_none_or(|o|o.len()!=2){continue;}
        let output=original(p,data,&per,&mut remaining,cancel)?;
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
            let actual=original(p,&step,&per,&mut remaining,cancel)?;
            let single=trace(&actual,&trace_path).filter(|v|v.len()==1).ok_or("E_EVIDENCE: original source single event output is not one state")?;
            if single[0]!=trace(expected,&trace_path).unwrap()[k]{return Err("E_UNRESOLVED: observed state is insufficient to resume the original event sequence".into());}
            current=single[0].clone();factored+=1;
            let name=e[&disc].as_str().unwrap();let mut params=e.as_object().unwrap().clone();params.remove(&disc);
            let args=Value::Object(params);let list=arg_samples.entry(name.to_owned()).or_default();if list.len()<2&&!list.contains(&args){list.push(args);}
        }
    }
    let (functions,entry)=super::mechanism_linker::link(p,"acquired-original-event-interface")?;
    let vars=q["goalState"].as_object().filter(|v|!v.is_empty()&&v.len()<=12).ok_or("E_EVIDENCE: explicit desired final state properties")?;
    let initial=q.get("initialState").unwrap_or(&sample[&state_key]);
    if keys(initial)!=keys(&sample[&state_key])||vars.keys().any(|k|initial.get(k).is_none()){return Err("E_TYPE: initial/goal state outside original observed shape".into());}
    let goal=program(json!({"op":"and","items":vars.iter().map(|(k,v)|json!({"op":"compare","operator":"eq","args":[i(&format!("/state{}",ptr(k))),c(v)]})).collect::<Vec<_>>()}),&BTreeMap::new());
    let mut actions=vec![];
    for(k,examples)in arg_samples {
        let fields=event_keys.iter().map(|f|(f.clone(),if f==&disc{c(&json!(k))}else{i(&format!("/arguments{}",ptr(f)))})).collect::<Map<_,_>>();
        let opaque_input=json!({"op":"record","fields":{(&state_key):i("/state"),(&event_key):{"op":"array","items":[{"op":"record","fields":fields}]}}});
        let invocation=json!({"op":"call","name":entry,"args":[opaque_input]});
        let projected=if trace_path.is_empty(){invocation}else{json!({"op":"get","value":invocation,"path":trace_path})};
        let transition=program(json!({"op":"at","value":projected,"key":c(&json!(0))}),&functions);
        actions.push(json!({"id":k,"available":program(c(&json!(true)),&BTreeMap::new()),"transition":transition,"argumentExamples":examples}));
    }
    let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["calls"]=json!(remaining);
    let req=json!({"title":title,"objective":objective,"sourceRoot":source_root,"initialState":initial,"goalPredicate":goal,"actions":actions,"grant":grant});
    let mut result=super::reachable_interface::invent(&req,cancel)?;
    result["acquiredInteractionSource"]=json!({"schema":"asterion.control.source-derived-interaction-adapter/1","originalProgramDigest":pin,"originalSourceRoot":source_root,"distinctPriorFullTracesReplayed":witnesses.len(),"individualOriginalTransitionsComparedWithUninterruptedTrace":factored,"acquisitionSourceCalls":initial_calls-remaining,"inferredStateInput":state_key,"inferredEventInput":event_key,"inferredTracePath":trace_path,"inferredActionDiscriminator":disc,"observedActionCounts":counts,"sourceActionsCatalogProvided":false,"screenMapProvided":false,"sourceRegisterStateGenerallySufficientProven":false,"separateSourceAvailabilityPredicateInferred":false,"admission":"actions submit local candidate events; the original source determines their effect","explicitGoalState":vars});
    result["evidence"]["actionProgramsAndInputExamplesExternallySupplied"]=json!(false);
    result["evidence"]["acquiredOriginalWholeProgramAndObservationsExternallySupplied"]=json!(true);
    Ok(result)
}
