//! Derive the navigation of a local application from its actual state transformers,
//! not from a domain name, supplied screen map or a fixed sequence of forms.
//! Exploration and phase equivalence are relative to the admitted input examples.
#[path="reachable_spatial.rs"] mod spatial;
#[path="interface_execution_meter.rs"] pub(super) mod metering;
use super::{digest, nonempty, resident_bytes};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
struct Action { id:String, label:String, guard:Value, change:Value, samples:Vec<Value> }
#[derive(Clone,PartialEq,Eq,PartialOrd,Ord)]
enum Arc { Blocked, BadInput, Beyond, Next(usize) }
struct Page { goal:bool, allowed:Vec<bool>, arcs:Vec<Vec<Arc>>, changed:Vec<BTreeSet<String>> }
struct Budget<'a> { remaining:usize, grant:Value, meter:metering::Meter, executor:&'a mut dyn metering::Executor, cancel:&'a AtomicBool }
impl Budget<'_>{
    fn run(&mut self,source:&Value,input:&Value)->Result<Result<Value,String>,String>{
        if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: workflow acquisition".into());}
        self.remaining=self.remaining.checked_sub(1).ok_or("E_RESOURCE: workflow evaluation-call budget")?;
        let r=self.meter.run(source,input,&self.grant,self.cancel,self.executor)?;
        match r["state"].as_str(){
            Some("completed")=>Ok(Ok(r["result"].clone())),
            _ if r["blocker"]["kind"]=="program" && r["blocker"]["detail"].as_str().is_some_and(|d|d.starts_with("E_PREDICATE:"))=>Ok(Err(r["blocker"]["detail"].to_string())),
            _=>Err("E_WORKFLOW: original execution incomplete, do not infer an unavailable action".into())
        }
    }
    // A speculative gesture can be out of range, singular, or otherwise
    // inadmissible. Non-results are not evidence of a location. Retain the
    // usable ordinary interface rather than failing original source creation.
    fn optional_probe(&mut self,p:&Value,input:&Value)->Result<Option<Value>,String>{
        if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: spatial acquisition".into());}
        if self.remaining==0{return Ok(None)}self.remaining-=1;
        let r=self.meter.run(p,input,&self.grant,self.cancel,self.executor)?;
        if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: spatial acquisition".into());}
        Ok((r["state"]=="completed").then(||r["result"].clone()))
    }
    fn flag(&mut self,p:&Value,input:&Value)->Result<bool,String>{
        self.run(p,input)?.map_err(|e|format!("E_WORKFLOW: source predicate failed: {e}"))?
            .as_bool().ok_or("E_TYPE: source predicate did not return a boolean".into())
    }
}
fn file(path:&str,src:String)->Value{json!({"path":path,"sha256":asterion_store::persistence::hash(src.as_bytes()),"source":src})}
fn text_label(s:&str)->String{s.chars().map(|c|if c=='_'||c=='-'{ ' ' }else{c}).collect()}
fn source_file(n:&str, p:&Value)->Result<Value,String>{
    // Module lowering uses exact signed integers (BigInt). The UI uses a tagged
    // JSON interchange below, rather than silently rounding a persisted value.
    let mut s=super::mechanism_javascript::compile_exact_i64_script(p)?;
    s.push_str("\nexport { solve };\n"); Ok(file(n,s))
}
fn json_key(v:&Value)->Result<String,String>{serde_json::to_string(v).map_err(|e|e.to_string())}
fn bounded(value:&Value)->bool{match value{
    Value::Number(n)=>if n.is_i64()||n.is_u64(){n.as_i64().is_some_and(|x|x.unsigned_abs()<=9_007_199_254_740_991)}else{false},
    Value::Array(a)=>a.len()<=1024&&a.iter().all(bounded),
    Value::Object(o)=>o.len()<=128&&o.iter().all(|(k,v)|k.len()<=256&&bounded(v)),
    Value::String(s)=>s.len()<=4096,_=>true}}
fn object_state(v:&Value)->Result<(),String>{if !v.is_object()||!bounded(v)||resident_bytes(v)?>512*1024{return Err("E_WORKFLOW: state requires bounded exact JSON object (safe integers, no floats)".into());}Ok(())}
fn changes(a:&Value,b:&Value)->BTreeSet<String>{
    a.as_object().into_iter().chain(b.as_object()).flat_map(|o|o.keys()).filter(|k|a.get(*k)!=b.get(*k)).cloned().collect()
}
fn sample_shape(v:&Value)->Result<BTreeMap<String,&'static str>,String>{
    let obj=v.as_object().filter(|o|o.len()<=12).ok_or("E_TYPE: bounded original argument example")?;
    if !bounded(v){return Err("E_TYPE: unsafe integer, excessive input size or unsupported float".into());}
    obj.iter().map(|(k,x)|Ok((k.clone(),match x{Value::String(_)=>"text",Value::Bool(_)=>"checkbox",Value::Number(_)=>"integer",_=>return Err("E_TYPE: nested form arguments not qualified".into())}))).collect()
}
fn classes(pages:&[Page])->Vec<usize>{
    // Refine equivalence by successor classes for every action and sampled
    // argument; blocked, failed and unexplored edges are distinct signatures.
    let mut old=vec![0;pages.len()];
    loop{
        let mut map=BTreeMap::new();let new=pages.iter().enumerate().map(|(i,p)|{
            let arcs=p.arcs.iter().map(|a|a.iter().map(|v|match v{Arc::Next(j)=>Arc::Next(old[*j]),x=>x.clone()}).collect::<Vec<_>>()).collect::<Vec<_>>();
            let key=(old[i],p.goal,&p.allowed,arcs);let id=map.len();*map.entry(key).or_insert(id)
        }).collect::<Vec<_>>();
        if old==new{return new}old=new;
    }
}
fn transport(s:&Value)->Value{match s {
    Value::Number(n)=>json!(["i",n.to_string()]),
    Value::Object(o)=>json!(["o",o.iter().map(|(k,v)|json!([k,transport(v)])).collect::<Vec<_>>()]),
    Value::Array(a)=>json!(["a",a.iter().map(transport).collect::<Vec<_>>()]),
    _=>json!(["v",s])}}
pub(super) fn invent(q:&Value,cancel:&AtomicBool)->Result<Value,String>{invent_with(q,cancel,&mut metering::Immediate)}
pub(super) fn invent_with(q:&Value,cancel:&AtomicBool,executor:&mut dyn metering::Executor)->Result<Value,String>{
    let title=nonempty(q,"title")?;let objective=nonempty(q,"objective")?;let root=nonempty(q,"sourceRoot")?;
    if title.len()>256||objective.len()>4096||root.len()>512{return Err("E_RESOURCE: original brief extent".into());}
    let initial=&q["initialState"];object_state(initial)?;
    let goal=&q["goalPredicate"];super::validate_owned_execution(goal)?;
    let input=q["actions"].as_array().filter(|a|(1..=16).contains(&a.len())).ok_or("E_WORKFLOW: bounded original action set (1..16)")?;
    let limit=q["grant"]["states"].as_u64().unwrap_or(48).clamp(1,256) as usize;
    let calls=q["grant"]["calls"].as_u64().unwrap_or(2048).min(32768) as usize;
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20).min(256<<20);
    if resident_bytes(q)?>memory/4{return Err("E_RESOURCE: workflow inputs exceed memory grant".into());}
    let each=q["grant"]["stepsPerCall"].as_u64().unwrap_or(10000).min(100000);
    let work=q["grant"]["workPerCall"].as_u64().unwrap_or(100000).min(1000000);
    let meter=metering::Meter::new(&q["grant"],each.saturating_mul(calls as u64),work.saturating_mul(calls as u64))?;
    let mut budget=Budget{remaining:calls,meter,executor,grant:json!({"steps":each,"primitiveWork":work,"memoryBytes":memory/2}),cancel};
    let mut seen=BTreeSet::new();let mut actions=vec![];let mut files=vec![source_file("logic/goal.mjs",goal)?];let mut specs=vec![];
    for (i,a) in input.iter().enumerate(){
        let id=nonempty(a,"id")?;if id.len()>128||!seen.insert(id.clone()){return Err("E_INPUT: repeated/overlong action identity".into());}
        let label=a.get("label").and_then(Value::as_str).map(str::to_owned).unwrap_or_else(||text_label(&id));
        if label.is_empty()||label.len()>256{return Err("E_TYPE: action label".into());}
        let guard=&a["available"];let change=&a["transition"];super::validate_owned_execution(guard)?;super::validate_owned_execution(change)?;
        let samples=a["argumentExamples"].as_array().filter(|a|(1..=8).contains(&a.len())).ok_or("E_WORKFLOW: original argument examples (1..8); use [{}] for a no-argument action")?.clone();
        let fields=sample_shape(&samples[0])?;
        for s in &samples{if sample_shape(s)?!=fields{return Err("E_TYPE: inconsistent argument examples".into());}}
        files.push(source_file(&format!("logic/g{i}.mjs"),guard)?);files.push(source_file(&format!("logic/t{i}.mjs"),change)?);
        specs.push(json!({"id":id,"label":label,"fields":fields,"samples":samples,"originalAvailableDigest":digest("control.interface.action.guard",guard)?,"originalTransitionDigest":digest("control.interface.action.transition",change)?}));
        actions.push(Action{id,label,guard:guard.clone(),change:change.clone(),samples});
    }
    let mut states=vec![initial.clone()];let mut index=BTreeMap::from([(json_key(initial)?,0usize)]);let mut pages=vec![];let mut unknown=0;let mut transitions=0;let mut failures=0;let mut state_bytes=resident_bytes(initial)?;
    while pages.len()<states.len(){
        let i=pages.len();let state=states[i].clone();let input=json!({"state":state});
        let finished=budget.flag(goal,&input)?;let mut allowed=vec![];let mut arcs=vec![];let mut changed=vec![];
        for a in &actions{
            let enabled=budget.flag(&a.guard,&input)?;allowed.push(enabled);
            let mut edges=vec![];let mut keys=BTreeSet::new();
            for example in &a.samples{
                if !enabled{edges.push(Arc::Blocked);continue;}
                let original=budget.run(&a.change,&json!({"state":state,"arguments":example}))?;
                let next=match original{Ok(v)=>v,Err(_)=>{edges.push(Arc::BadInput);failures+=1;continue}};
                object_state(&next)?;keys.extend(changes(&state,&next));transitions+=1;
                let key=json_key(&next)?;
                let dest=if let Some(&j)=index.get(&key){Arc::Next(j)}
                    else if states.len()>=limit{unknown+=1;Arc::Beyond}
                    else{let j=states.len();state_bytes+=resident_bytes(&next)?+key.len()as u64;
                        if state_bytes>memory/3{return Err("E_RESOURCE: workflow exploration state extent".into());}
                        index.insert(key,j);states.push(next);Arc::Next(j)};
                edges.push(dest);
            }arcs.push(edges);changed.push(keys);
        }
        pages.push(Page{goal:finished,allowed,arcs,changed});
    }
    let phase=classes(&pages);let n=phase.iter().max().copied().unwrap_or(0)+1;
    let mut dist=vec![None;states.len()];let mut rev=vec![vec![];states.len()];let mut queue=VecDeque::new();
    for(i,p)in pages.iter().enumerate(){if p.goal{dist[i]=Some(0usize);queue.push_back(i);}
        for j in p.arcs.iter().flatten(){if let Arc::Next(dest)=j{rev[*dest].push(i);}}}
    while let Some(i)=queue.pop_front(){let d=dist[i].unwrap();for &j in &rev[i]{if dist[j].is_none(){dist[j]=Some(d+1);queue.push_back(j);}}}
    let mut plans=vec![];
    for k in 0..n{
        let members=(0..pages.len()).filter(|&j|phase[j]==k).collect::<Vec<_>>();
        let i=members[0];let p=&pages[i];let mut ranked=vec![];
        for(ai,a)in actions.iter().enumerate(){if !p.allowed[ai]{continue;}
            let mut dests=BTreeSet::new();let mut best=None;let mut keys=BTreeSet::new();
            for &j in &members{keys.extend(pages[j].changed[ai].iter().cloned());
                for arc in &pages[j].arcs[ai]{if let Arc::Next(to)=arc{dests.insert(phase[*to]);if let Some(d)=dist[*to]{best=Some(best.map_or(d,|x:usize|x.min(d)));}}}}
            let forward=matches!((dist[i],best),(Some(x),Some(y)) if y<x);
            ranked.push((!forward,best.unwrap_or(usize::MAX),ai,json!({"action":ai,"id":a.id,"label":a.label,"advancesObservedGoal":forward,"sampledDestinationPhases":dests,"observedChangedStateFields":keys})));
        }
        ranked.sort_by_key(|r|(r.0,r.1,r.2));
        plans.push(json!({"id":k,"goal":p.goal,"minimumObservedStepsToGoal":dist[i],"enabled":p.allowed,
            "actions":ranked.into_iter().map(|x|x.3).collect::<Vec<_>>(),"sampledStates":members.len()}));
    }
    let spatial_limit=budget.remaining.min(q["grant"]["spatialCalls"].as_u64().unwrap_or(160).min(1000)as usize);
    let spatial=spatial::derive(initial,input,&pages[0].allowed,spatial_limit,|ai,args|budget.optional_probe(&actions[ai].change,&json!({"state":initial,"arguments":args})))?;
    let model=json!({"spatial":spatial,"title":title,"objective":objective,"initial":transport(initial),"actions":specs,"phases":plans,"witnessStates":states.iter().zip(&phase).map(|(s,k)|json!([transport(s),k])).collect::<Vec<_>>()});
    let imports=actions.iter().enumerate().map(|(i,_)|format!("import {{solve as g{i}}} from './logic/g{i}.mjs';\nimport {{solve as t{i}}} from './logic/t{i}.mjs';\n")).collect::<String>();
    let refs=(0..actions.len()).map(|i|format!("[g{i},t{i}]")).collect::<Vec<_>>().join(",");
    files.push(file("model.mjs",format!("export default JSON.parse({});\n",serde_json::to_string(&serde_json::to_string(&model).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?)));
    files.push(file("engine.mjs",format!("import {{solve as goal}} from './logic/goal.mjs';\n{imports}const actions=[{refs}];\n{}",include_str!("reachable_interface_engine.js"))));
    files.push(file("worker.mjs","import { inspect, apply, applyCell } from './engine.mjs';\nself.onmessage=({data})=>{try {const result=data.op==='cell'?applyCell(data.state,data.action,data.row,data.col,data.args):data.op==='apply'?apply(data.state,data.action,data.args):inspect(data.state);self.postMessage({ok:true,result});}catch(e){self.postMessage({ok:false,error:String(e.message||e)});}};\n".into()));
    files.push(file("view.mjs",include_str!("reachable_interface_view.js").into()));
    files.push(file("index.html",include_str!("reachable_interface_page.html").into()));
    let result=json!({"schema":"asterion.control.reachable-interface/1","originalSourceRoot":root,"originalObjective":objective,"state":"source-proposed","generatedFiles":files,"interfacePlan":model,"evidence":{"distinctSampledStates":states.len(),"behavioralPhases":n,"actualSuccessfulOriginalTransitions":transitions,"actualRejectedOriginalArguments":failures,"unsampledSuccessorEdgesAtLimit":unknown,"sampledArgumentGraphClosed":unknown==0,"actualSourceEvaluationCalls":calls-budget.remaining,"sourceExecutionReceipt":budget.meter.receipt(),"sourceExecutionHostOnly":true,"goalReachableInWitnessGraph":dist[0].is_some(),"layoutOrNavigationSupplied":false,"actionProgramsAndInputExamplesExternallySupplied":true,"unseenInputsRequireLiveOriginalGuard":true,"allPossibleInputsCovered":false,"originalBriefUnderstoodIndependently":false,"renderObserved":false,"androidDeviceExecuted":false,"userFacingQualityEstablished":false},"externalEffectsAuthorized":false});
    if resident_bytes(&result)?>memory{return Err("E_RESOURCE: generated interface extent".into());}Ok(result)
}
