//! Invent a revision-aware asynchronous dependency mechanism directly from
//! actual source argument wiring. A corrected public input invalidates the
//! source dependency cut, not the entire job. Completed independent source
//! computations and their fenced leases survive; impacted tasks receive new
//! generations before any later worker may commit. No external actions.
use super::*;

#[derive(Clone)]pub(super) struct RevisionPlan{paths:BTreeMap<usize,BTreeSet<String>>,predecessors:BTreeMap<usize,BTreeSet<usize>>,order:Vec<usize>,pub evidence:Value}
fn requirement(objective:&str)->Option<Value>{
    let mut start=0usize;let mut evidence=vec![];
    for (end,ch) in objective.char_indices().chain(std::iter::once((objective.len(),';'))){
        if !matches!(ch,'.'|';'|'\n'|'!'){continue;}
        let text=objective.get(start..end)?;let w=words(text);
        let modifies=w.iter().any(|v|matches!(v.as_str(),"revise"|"revision"|"correct"|"correction"|"edit"|"modify"|"change"|"amend"|"update"));
        let input=w.iter().any(|v|matches!(v.as_str(),"input"|"inputs"|"parameters"|"arguments"|"job"));
        let scope=w.iter().any(|v|matches!(v.as_str(),"recompute"|"recalculate"|"invalidate"|"reprocess"|"rerun"|"resume"|"affected"|"unchanged"|"dependency"|"dependencies"));
        let negative=w.iter().any(|v|matches!(v.as_str(),"never"|"cannot"|"forbid"|"prohibit"))||text.to_ascii_lowercase().contains("do not change")||text.to_ascii_lowercase().contains("no input changes");
        // A revision is an explicit new state operation, not inferred just
        // from the existence of an asynchronous job or editable UI field.
        if modifies&&input&&scope&&!negative{evidence.push(json!({"exactOriginalRequirementSpan":[start,end],"originalRequirement":text,"sourceInputCorrectionAndDependencyRecomputationRequested":true}));}
        start=end.saturating_add(ch.len_utf8());
    }
    (!evidence.is_empty()).then(||json!(evidence))
}
fn unescape(s:&str)->String{s.replace("~1","/").replace("~0","~")}
/// Compare only guaranteed original paths. If a field can be absent, an
/// array index can vary, or a union can change branch, compare its nearest
/// guaranteed ancestor; this retains absence versus null and conservatively
/// invalidates an actual consumer instead of reading a missing value.
fn guaranteed_path(shape:&Value,path:&str)->String{
    if path.is_empty(){return String::new();}let Some(rest)=path.strip_prefix('/')else{return String::new();};
    let mut scope=shape;let mut safe=String::new();for raw in rest.split('/'){
        let part=unescape(raw);
        match scope["kind"].as_str(){
            Some("record")=>{if source_projection::record_field_optional(scope,&part){break;}let Some(next)=scope["fields"].get(&part)else{break;};scope=next;},
            Some("array")=>{let Some(index)=part.parse::<u64>().ok().filter(|v|v.to_string()==part)else{break;};if scope["length"].as_u64().is_none_or(|n|index>=n){break;}scope=&scope["items"];},
            _=>break,
        }
        safe.push('/');safe.push_str(raw);
    }
    safe
}
fn public_reads(node:&Value,paths:&mut BTreeSet<String>){
    if node["op"]=="const"{return;}
    if node["op"]=="input"{paths.insert(node["path"].as_str().unwrap_or("").into());return;}
    // An acquired adapter may contain a callable with an ambient input
    // projection not represented in its immediate argument expressions.
    // Conservatively compare the complete public input in that case.
    if node["op"]=="call"{paths.insert(String::new());}
    match node{Value::Object(o)=>for(k,v)in o{if node["op"]!="match"||k!="pattern"{public_reads(v,paths);}},Value::Array(a)=>for v in a{public_reads(v,paths)},_=>{}}
}
pub(super) fn derive(objective:&str,g:&Graph)->Result<Option<RevisionPlan>,String>{
    let Some(requirement)=requirement(objective)else{return Ok(None);};
    let mut paths=BTreeMap::new();let mut predecessors=BTreeMap::new();let mut admitted=BTreeSet::new();let mut roles=vec![];
    for &i in &g.ordered{
        let arguments=g.arguments.get(i).ok_or("E_INTEGRITY: original async revision source stage arguments unavailable")?;
        let prior=dependencies(g,i);if !prior.is_subset(&admitted)||!admitted.insert(i){return Err("E_INTEGRITY: original async revision requires exact acyclic stage dependencies".into());}
        let mut raw=BTreeSet::new();for binding in arguments.values(){match binding{Binding::Public(name)=>{raw.insert(format!("/{}",esc(name)));},Binding::Invented{expression,..}=>public_reads(expression,&mut raw),Binding::Prior(..)|Binding::Adapted(_)=>{}}}
        let mut exact=raw.iter().map(|p|guaranteed_path(&g.public,p)).collect::<BTreeSet<_>>();
        // Reading an ancestor includes all descendants; avoid duplicate
        // comparison work while preserving every actual original read.
        let all=exact.clone();exact.retain(|p|!all.iter().any(|parent|parent!=p&&p.strip_prefix(parent.as_str()).is_some_and(|tail|tail.starts_with('/'))));
        roles.push(json!({"actualOriginalSourceStage":i,"actualOriginalStaticPublicReadPaths":raw,"actualGuaranteedPublicComparisonPaths":exact,"actualOriginalProducerDependencies":prior}));
        paths.insert(i,exact);predecessors.insert(i,prior);
    }
    let evidence=json!({"schema":"asterion.control.original-pure-async-source-revision/1","originalInputAmendmentRequested":true,"actualOriginalRequirementEvidence":requirement,"actualSourceDependencyCutByStage":roles,"actualOriginalInputType":g.public,"actualIndependentStageStatePreservation":true,"actualAffectedGenerationFencing":true,"actualReadProjectionIsConservativeNotDynamicExecutionProof":true,"externalEffectsAuthorized":false,"actualHostOrIndependentBehaviorEstablished":false});
    Ok(Some(RevisionPlan{paths,predecessors,order:g.ordered.clone(),evidence}))
}
fn project(value:Value,path:&str)->Value{if path.is_empty(){value}else{json!({"op":"get","value":value,"path":path})}}
fn next_name(i:usize)->String{format!("async_revision_affected_{i}")}
fn any(values:Vec<Value>)->Value{or(values)}
fn affected_expr(plan:&RevisionPlan,old:Value,new:Value)->Vec<Value>{
    plan.order.iter().map(|i|{
        let mut conditions=plan.paths[i].iter().map(|p|cmp("ne",project(old.clone(),p),project(new.clone(),p))).collect::<Vec<_>>();
        conditions.extend(plan.predecessors[i].iter().map(|j|var(&next_name(*j))));json!({"name":next_name(*i),"value":any(conditions)})
    }).collect()
}
/// The amendment is itself an executable source-derived transaction. It is
/// intentionally independent of the host store: one revision CAS commits the
/// new input and exact dependency cut, or neither. No worker output is
/// copied from an affected generation.
pub(super) fn transition(g:&Graph,plan:&RevisionPlan,state:Value,event:Value)->Result<Value,String>{
    let old=get(state.clone(),"input");let replacement=get(event.clone(),"replacementInput");let now=get(event.clone(),"now");
    let present=cmp("in",cn(json!("replacementInput")),json!({"op":"keys","value":event.clone()}));
    let typed=super::super::super::super::repository_system_invention::repository_observed_port_guard::condition_for_shape(&g.public,replacement.clone(),"async_revision_public_input")?;
    let mut row=var("async_revision_task");let index=var("async_revision_index");let reset=replace_task(row.clone(),cn(json!("pending")),cn(json!("")),cn(json!(0)),cn(json!(0)),int("add",get(row.clone(),"generation"),cn(json!(1))),cn(Value::Null),cn(Value::Null));
    for i in plan.order.iter().rev(){row=iff(and(vec![eq(index.clone(),cn(json!(i))),var(&next_name(*i))]),reset.clone(),row);}
    let tasks=json!({"op":"map","value":get(state.clone(),"tasks"),"itemName":"async_revision_task","indexName":"async_revision_index","body":row});
    let next=rec(vec![("plan",get(state.clone(),"plan")),("job",get(state.clone(),"job")),("input",replacement.clone()),("revision",int("add",get(state.clone(),"revision"),cn(json!(1)))),("lastTime",now.clone()),("cancelled",get(state.clone(),"cancelled")),("tasks",tasks)]);
    let computed=json!({"op":"let","bindings":affected_expr(plan,old.clone(),replacement.clone()),"body":envelope(g,"input-revised",next,now.clone())});
    let changed=iff(eq(old,replacement),envelope(g,"unchanged-input",state.clone(),now.clone()),computed);
    let guarded=iff(present,iff(typed,changed,envelope(g,"invalid-replacement-input",state.clone(),now.clone())),envelope(g,"invalid-replacement-input",state.clone(),now.clone()));
    Ok(iff(eq(get(state.clone(),"cancelled"),cn(json!(true))),envelope(g,"terminal-job",state,now),guarded))
}
/// Separate source role oracle used by future lifecycle comparisons. It uses
/// the same immutable original dependency inventory, not the generated IR.
pub(super) fn affected(plan:&RevisionPlan,old:&Value,new:&Value)->Result<BTreeSet<usize>,String>{
    let mut changed=BTreeSet::new();for i in &plan.order{let mut hit=plan.predecessors[i].iter().any(|j|changed.contains(j));for path in &plan.paths[i]{let a=old.pointer(path).ok_or("E_INTEGRITY: guaranteed prior original async input projection missing")?;let z=new.pointer(path).ok_or("E_INTEGRITY: guaranteed corrected original async input projection missing")?;hit|=a!=z;}if hit{changed.insert(*i);}}
    Ok(changed)
}
pub(super) fn oracle(g:&Graph,plan:&RevisionPlan,state:&Value,event:&Value)->Result<Value,String>{
    let now=event["now"].as_i64().ok_or("E_TYPE: original async correction time")?;if state["cancelled"]==true{return Ok(rust_envelope(g,"terminal-job",state,now));}
    let Some(new)=event.get("replacementInput")else{return Ok(rust_envelope(g,"invalid-replacement-input",state,now));};
    if !source_projection::matches_value_shape(&g.public,new)?{return Ok(rust_envelope(g,"invalid-replacement-input",state,now));}
    if new==&state["input"]{return Ok(rust_envelope(g,"unchanged-input",state,now));}
    let affected=affected(plan,&state["input"],new)?;let mut next=state.clone();next["input"]=new.clone();next["revision"]=json!(state["revision"].as_i64().and_then(|v|v.checked_add(1)).ok_or("E_TYPE: original async revision overflow")?);next["lastTime"]=json!(now);
    for i in affected{let generation=state["tasks"][i]["generation"].as_i64().and_then(|v|v.checked_add(1)).ok_or("E_TYPE: original async generation overflow")?;let mut reset=task(i);reset["generation"]=json!(generation);next["tasks"][i]=reset;}
    Ok(rust_envelope(g,"input-revised",&next,now))
}
