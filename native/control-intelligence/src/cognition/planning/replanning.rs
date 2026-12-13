//! Repair a retained plan against explicitly attributed fresh world evidence.
//! Completed actions are never replayed. An operation with unknown external
//! outcome must be reconciled by the host before another action is proposed.
use super::*;

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct State{
    schema:String,objective:String,previous_revision:String,observation_revision:String,input_revision:String,checkpoint_revision:String,
    initial:Vec<Atom>,goal:Vec<Atom>,operators:Vec<Operator>,sources:BTreeSet<String>,
    completed:usize,previous_plan:Vec<PlanStep>,cursor:usize,world:Vec<Atom>,retained:Vec<PlanStep>,
    receipts:Vec<Value>,awaiting_observation:bool,stage:String,search:Option<PlanState>,work:u64,gap:Value,
}
fn pin(value:&Value)->Result<String,String>{digest("control.plan.replan-evidence",value)}
fn input_pin(s:&State)->Result<String,String>{digest("control.plan.repair-input",&json!({"objective":s.objective,"previousRevision":s.previous_revision,
    "observationRevision":s.observation_revision,"initial":s.initial,"goal":s.goal,"operators":s.operators,"sources":s.sources,
    "completed":s.completed,"previousPlan":s.previous_plan,"receipts":s.receipts,"awaitingObservation":s.awaiting_observation}))}
fn checkpoint(s:&State)->Result<Value,String>{
    let mut value=serde_json::to_value(s).map_err(|e|e.to_string())?;value["checkpointRevision"]=json!("");
    value["checkpointRevision"]=json!(digest("control.plan.repair-continuation",&value)?);Ok(value)
}
fn validate_resume(s:&State)->Result<(),String>{
    if s.schema!="asterion.control.plan-repair/2"{return Err("E_REVISION: plan repair needs its input-bound continuation; start from the verified original plan and current observation".into());}
    if s.input_revision!=input_pin(s)?||checkpoint(s)?["checkpointRevision"]!=s.checkpoint_revision{
        return Err("E_REVISION: plan repair evidence, proof prefix or continuation cursor changed".into());
    }
    if s.objective!=s.previous_revision||s.cursor>s.previous_plan.len()||s.completed>s.cursor||s.receipts.len()!=s.completed
        ||!matches!(s.stage.as_str(),"reuse"|"search"|"complete"|"awaiting-observation")
        ||s.awaiting_observation!=(s.stage=="awaiting-observation"){
        return Err("E_CONTINUATION: plan repair stage or outcome authority".into());
    }
    if pin(&json!({"observed":s.initial,"sources":s.sources,"receipts":s.receipts,"completed":s.completed,"operators":s.operators}))?!=s.observation_revision{
        return Err("E_REVISION: plan repair observed state changed".into());
    }
    if s.stage=="search"{
        let nested=s.search.as_ref().ok_or("E_CONTINUATION: absent plan repair search")?;nested.validate_resume()?;
        if nested.initial!=s.initial||nested.goal!=s.goal||json!(nested.operators)!=json!(s.operators)
            ||!s.retained.is_empty()||s.cursor!=s.completed||s.world!=s.initial{
            return Err("E_REVISION: repair search does not start from the admitted observation and objective".into());
        }
    }else{
        if s.search.is_some()||s.retained.len()!=s.cursor-s.completed||s.stage=="complete"&&s.cursor!=s.previous_plan.len(){return Err("E_CONTINUATION: retained repair suffix".into());}
        let mut before=state_key(&s.initial)?;
        for (i,step) in s.retained.iter().enumerate(){
            let original=&s.previous_plan[s.completed+i];
            if step.operator!=original.operator||step.action!=original.action||step.bindings!=original.bindings
                ||step.sources!=original.sources||step.before!=before{return Err("E_PROOF: repaired suffix chain changed".into());}
            before=step.after.clone();
        }
        if state_key(&s.world)?!=before{return Err("E_PROOF: repaired world differs from retained effect chain".into());}
    }Ok(())
}
fn start(q:&Value)->Result<State,String>{
    let previous:PlanState=decode(&q["previousCheckpoint"],"previous planning checkpoint")?;previous.validate_resume()?;
    if previous.found.is_none(){return Err("E_REPLAN: a previously verified plan is required".into());}
    let prior=previous.plan()?;verify(&previous.initial,&previous.goal,&previous.operators,&prior)?;
    let completed=q.get("completedSteps").map_or(Ok(0usize),|v|v.as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("E_TYPE: completedSteps"))?;
    if completed>prior.len(){return Err("E_REPLAN: completed prefix exceeds the plan".into());}
    let receipts=q.get("receipts").and_then(Value::as_array).cloned().unwrap_or_default();
    if receipts.len()!=completed{return Err("E_EVIDENCE: exact completed-prefix receipts required".into());}
    for (i,(receipt,step)) in receipts.iter().zip(&prior).enumerate(){
        if receipt["step"].as_u64()!=Some(i as u64)||receipt["action"]!=step.action||receipt["before"]!=step.before||receipt["after"]!=step.after
            ||receipt["sourceRoot"].as_str().is_none_or(str::is_empty){
            return Err("E_EVIDENCE: completed action receipt differs from the verified prefix".into());
        }
    }
    let observed:Vec<Atom>=decode(&q["observedState"],"fresh observed state")?;
    let mut sources:BTreeSet<String>=decode(&q["observationSources"],"fresh observation sources")?;
    if sources.is_empty()||sources.iter().any(String::is_empty){return Err("E_PROVENANCE: fresh observation sources required".into());}
    sources.extend(receipts.iter().filter_map(|r|r["sourceRoot"].as_str()).map(str::to_owned));
    for a in &observed{a.validate(true)?;}if !consistency(&observed){return Err("E_CONTRADICTION: fresh world evidence is inconsistent".into());}
    let removed:BTreeSet<String>=q.get("removeSources").map(|v|decode(v,"revoked transition sources")).transpose()?.unwrap_or_default();
    if !removed.is_disjoint(&sources){return Err("E_PROVENANCE: replanning cannot use a revoked observation".into());}
    let mut operators:Vec<Operator>=q.get("operators").map(|v|decode(v,"current acquired operators")).transpose()?.unwrap_or(previous.operators.clone());
    operators.retain(|op|op.sources.iter().all(|source|!removed.contains(source)));
    for op in &operators{validate_operator(op)?;}
    let initial=canonical(observed);let goal=previous.goal.clone();
    // Building the ordinary planner validates distinct operator identities and
    // immutable ground goals before any suffix computation can be advertised.
    let _=PlanState::new(initial.clone(),goal.clone(),operators.clone())?;
    let observation_revision=pin(&json!({"observed":initial,"sources":sources,"receipts":receipts,"completed":completed,"operators":operators}))?;
    let awaiting_observation=q["pendingOutcome"]=="unknown";
    let mut state=State{schema:"asterion.control.plan-repair/2".into(),objective:previous.revision.clone(),previous_revision:previous.revision,
        observation_revision,input_revision:String::new(),checkpoint_revision:String::new(),initial:initial.clone(),goal,operators,sources,completed,cursor:completed,previous_plan:prior,world:initial,
        receipts,awaiting_observation,retained:vec![],stage:if awaiting_observation{"awaiting-observation"}else{"reuse"}.into(),search:None,work:0,gap:Value::Null};
    state.input_revision=input_pin(&state)?;Ok(state)
}
fn report(s:&State,result:Value,before:u64)->Result<Value,String>{
    let state=if s.stage=="awaiting-observation"{"awaiting-observation"}else{match result["state"].as_str(){Some("plan_found")=>"plan_found",Some("unresolved")=>"unresolved",Some("blocked")=>"blocked",_=>"suspended"}};
    let blocker=if result.is_null(){s.gap.clone()}else if !result["blocker"].is_null(){result["blocker"].clone()}
        else if state=="blocked"{json!({"kind":"planning","reason":result["reason"]})}else{Value::Null};
    Ok(json!({"state":state,
        "complete":result["state"]=="plan_found","objectiveComplete":false,"checkpoint":checkpoint(s)?,"result":result,
        "plan":result["plan"],"gap":s.gap,"blocker":blocker,"observationRevision":s.observation_revision,"sourceDependencies":s.sources,
        "completedActionsReplayed":0,"completedPrefixRetained":s.completed,"suffixStepsReused":s.retained.len(),
        "progress":{"workThisGrant":s.work-before,"workTotal":s.work},"hostAuthorityGranted":false,
        "evidenceAuthority":"caller-attributed observations; host authentication, grants and actual effect verification remain mandatory",
        "continuationOperation":"cognition.plan.replan"}))
}
pub(super) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut s=if let Some(cp)=q.get("checkpoint"){
        let s:State=decode(cp,"plan repair checkpoint")?;
        validate_resume(&s)?;
        // New evidence must create a new repair transaction. A resume is exact.
        for field in ["previousCheckpoint","observedState","observationSources","completedSteps","receipts","operators","removeSources","pendingOutcome"]{
            if q.get(field).is_some(){return Err("E_REVISION: changed repair evidence requires a new plan-repair transaction".into());}
        }s
    }else{start(q)?};
    let limit=q.get("workGrant").map_or(Ok(10000),|v|v.as_u64().ok_or("E_TYPE: workGrant"))?;
    let memory=q.get("memoryBytes").map_or(Ok(64u64<<20),|v|v.as_u64().filter(|&n|n>0).ok_or("E_TYPE: memoryBytes"))?;
    let before=s.work;
    if s.stage=="awaiting-observation"{s.gap=json!({"kind":"external-outcome-unknown","requires":"independent current-world observation before retrying or replacing the action"});return report(&s,Value::Null,before);}
    while s.stage=="reuse"&&s.work-before<limit{
        if cancel.load(Ordering::Acquire){s.gap=json!({"kind":"cancelled"});break;}
        let size=serde_json::to_vec(&s).map_err(|e|e.to_string())?.len()as u64*8;
        if size>memory{s.gap=json!({"kind":"memory","minimumMemoryBytes":size});break;}
        s.gap=Value::Null;
        if s.cursor==s.previous_plan.len(){
            if satisfied(&s.world,&s.goal){s.stage="complete".into();}
            else{s.stage="search".into();s.gap=json!({"kind":"remaining-goal-not-established"});}
        }else{
            let old=&s.previous_plan[s.cursor];
            let applied=if let Some(op)=s.operators.iter().find(|op|op.id==old.operator){apply_operator(&s.world,op,&old.bindings)?}else{None};
            if let Some((after,action))=applied{
                let op=s.operators.iter().find(|op|op.id==old.operator).unwrap();
                // A revised source may change action semantics; that is a new
                // search problem, not an implicitly reusable external command.
                if action==old.action&&op.sources==old.sources{
                    s.retained.push(PlanStep{operator:old.operator.clone(),action,bindings:old.bindings.clone(),sources:op.sources.clone(),before:state_key(&s.world)?,after:state_key(&after)?});
                    s.world=after;s.cursor+=1;
                }else{s.stage="search".into();s.gap=json!({"kind":"operator-revision","step":s.cursor});}
            }else{s.stage="search".into();s.gap=json!({"kind":"precondition-or-transition-changed","step":s.cursor,"operator":old.operator});}
        }
        s.work=s.work.checked_add(1).ok_or("E_RESOURCE: plan repair work")?;
    }
    if s.stage=="complete"{
        let verification=verify(&s.initial,&s.goal,&s.operators,&s.retained)?;
        let result=json!({"state":"plan_found","plan":s.retained,"verification":verification});return report(&s,result,before);
    }
    if s.stage=="search"{
        if s.search.is_none(){
            // Replan from actual observed state, not the hypothetical partially
            // replayed suffix. No proposed but unexecuted action becomes fact.
            let mut next=PlanState::new(s.initial.clone(),s.goal.clone(),s.operators.clone())?;
            next.replan_history.push(json!({"previousRevision":s.previous_revision,"observationRevision":s.observation_revision,"completedSteps":s.completed,"reason":s.gap}));
            s.search=Some(next);s.retained.clear();s.cursor=s.completed;s.world=s.initial.clone();
        }
        let remaining=limit.saturating_sub(s.work-before);
        let outer=(serde_json::to_vec(&s).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8)
            .saturating_sub((serde_json::to_vec(&s.search).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8));
        if outer>=memory{s.gap=json!({"kind":"memory","minimumMemoryBytes":outer.saturating_add(1)});return report(&s,Value::Null,before);}
        let result=super::execute_cancelable(&json!({"operation":"cognition.plan.search","checkpoint":s.search,"workGrant":remaining,"memoryBytes":memory-outer}),cancel)?;
        s.search=Some(decode(&result["checkpoint"],"replanned state")?);
        s.work=s.work.checked_add(result["progress"]["workThisGrant"].as_u64().unwrap_or(0)).ok_or("E_RESOURCE: replanning work")?;
        return report(&s,result,before);
    }
    report(&s,Value::Null,before)
}

#[cfg(test)]mod tests{
    use super::*;
    fn a(p:&str,args:Value)->Atom{decode(&json!({"predicate":p,"arguments":args}),"a").unwrap()}
    fn ready()->PlanState{
        let op=Operator{id:"move".into(),action:json!({"move":{"var":"x"},"to":{"var":"b"}}),preconditions:vec![a("at",json!([{"var":"x"},{"var":"a"}])),a("route",json!([{"var":"a"},{"var":"b"}]))],add:vec![a("at",json!([{"var":"x"},{"var":"b"}]))],delete:vec![a("at",json!([{"var":"x"},{"var":"a"}]))],sources:vec!["procedure".into()],constraints:vec![],independently_qualified:false};
        let initial=vec![a("at",json!(["parcel","A"])),a("route",json!(["A","B"])),a("route",json!(["B","C"]))];
        let mut s=PlanState::new(initial,vec![a("at",json!(["parcel","C"]))],vec![op]).unwrap();while !s.complete(){s.step().unwrap();}s
    }
    #[test]fn reuses_only_unexecuted_suffix_with_exact_effect_prefix(){
        let previous=ready();let plan=previous.plan().unwrap();let next=apply_operator(&previous.initial,&previous.operators[0],&plan[0].bindings).unwrap().unwrap().0;
        let result=execute(&json!({"previousCheckpoint":previous,"completedSteps":1,"receipts":[{"step":0,"action":plan[0].action,"before":plan[0].before,"after":plan[0].after,"sourceRoot":"execution/1"}],"observedState":next,"observationSources":["camera/2"]}),&AtomicBool::new(false)).unwrap();
        assert_eq!(result["state"],"plan_found");assert_eq!(result["plan"].as_array().unwrap().len(),1);assert_eq!(result["completedActionsReplayed"],0);assert_eq!(result["objectiveComplete"],false);
    }
    #[test]fn failed_route_replans_from_observation_and_unknown_effect_never_retries(){
        let previous=ready();let observed=vec![a("at",json!(["parcel","A"])),a("route",json!(["A","D"])),a("route",json!(["D","C"]))];
        let request=json!({"previousCheckpoint":previous,"observedState":observed,"observationSources":["observation/recovery"],"workGrant":1});
        let mut q=request.clone();let result=loop{let r=execute(&q,&AtomicBool::new(false)).unwrap();if r["state"]=="plan_found"{break r;}q=json!({"checkpoint":r["checkpoint"],"workGrant":1});};
        assert_eq!(result["plan"][0]["action"]["to"],"D");assert_eq!(result["plan"][1]["action"]["to"],"C");
        let mut unknown=request;unknown["pendingOutcome"]=json!("unknown");let r=execute(&unknown,&AtomicBool::new(false)).unwrap();assert_eq!(r["state"],"awaiting-observation");assert!(r["plan"].is_null());
    }
    #[test]fn exact_repair_continuation_rejects_changed_world_goal_or_outcome_authority(){
        let previous=ready();let q=json!({"previousCheckpoint":previous,"observedState":previous.initial,"observationSources":["recovery/current"],"workGrant":1});
        let initial=execute(&q,&AtomicBool::new(false)).unwrap();let checkpoint=initial["checkpoint"].clone();
        assert_eq!(checkpoint["schema"],"asterion.control.plan-repair/2");
        for field in ["world","goal","initial"]{
            let mut changed=checkpoint.clone();changed[field]=json!([a("forged",json!(["world"]))]);
            assert!(execute(&json!({"checkpoint":changed}),&AtomicBool::new(false)).unwrap_err().starts_with("E_REVISION"));
        }
        let mut unknown=q;unknown["pendingOutcome"]=json!("unknown");
        let waiting=execute(&unknown,&AtomicBool::new(false)).unwrap();let same=execute(&json!({"checkpoint":waiting["checkpoint"]}),&AtomicBool::new(false)).unwrap();
        assert_eq!(waiting["checkpoint"],same["checkpoint"]);assert!(same["plan"].is_null());
        let mut changed:State=decode(&waiting["checkpoint"],"waiting").unwrap();changed.stage="reuse".into();
        let resealed=super::checkpoint(&changed).unwrap();
        assert!(execute(&json!({"checkpoint":resealed}),&AtomicBool::new(false)).unwrap_err().starts_with("E_CONTINUATION"));
        assert!(execute(&json!({"checkpoint":checkpoint,"observedState":previous.initial}),&AtomicBool::new(false)).unwrap_err().starts_with("E_REVISION"));
    }
    #[test]fn a_resealed_result_still_requires_independent_transition_verification(){
        let previous=ready();let result=execute(&json!({"previousCheckpoint":previous,"observedState":previous.initial,"observationSources":["recovery/actual"]}),&AtomicBool::new(false)).unwrap();
        assert_eq!(result["state"],"plan_found");assert!(result["blocker"].is_null());
        let mut s:State=decode(&result["checkpoint"],"completed repair").unwrap();
        s.world.push(a("invented-effect",json!(["outside-transition"])));s.world=canonical(s.world);
        s.retained.last_mut().unwrap().after=state_key(&s.world).unwrap();
        let forged=checkpoint(&s).unwrap();
        assert!(execute(&json!({"checkpoint":forged}),&AtomicBool::new(false)).unwrap_err().starts_with("E_PROOF"));
        let blocked=execute(&json!({"previousCheckpoint":previous,"observedState":previous.initial,"observationSources":["recovery/actual"]}),&AtomicBool::new(true)).unwrap();
        assert_eq!(blocked["blocker"]["kind"],"cancelled");
        let resumed=execute(&json!({"checkpoint":blocked["checkpoint"]}),&AtomicBool::new(false)).unwrap();
        assert_eq!(resumed["state"],"plan_found");assert!(resumed["blocker"].is_null());
    }
    #[test]fn nested_repair_search_cannot_substitute_a_different_problem(){
        let previous=ready();let observed=vec![a("at",json!(["parcel","A"])),a("route",json!(["A","D"])),a("route",json!(["D","C"]))];
        let partial=execute(&json!({"previousCheckpoint":previous,"observedState":observed,"observationSources":["recovery/route"],"workGrant":1}),&AtomicBool::new(false)).unwrap();
        let mut s:State=decode(&partial["checkpoint"],"repair search").unwrap();assert_eq!(s.stage,"search");
        s.search=Some(PlanState::new(vec![a("other",json!(["initial"]))],vec![a("other",json!(["goal"]))],vec![]).unwrap());
        assert!(execute(&json!({"checkpoint":checkpoint(&s).unwrap()}),&AtomicBool::new(false)).unwrap_err().starts_with("E_REVISION"));
    }
}
