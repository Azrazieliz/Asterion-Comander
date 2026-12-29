//! Causal repair of dynamically repeated source expressions. The actual
//! shared source observer supplies lexical states across original calls and
//! loops; diagnostic interventions target those exact states rather than
//! replacing every invocation with one public expected value. Successful
//! diagnostic schedules constrain synthesis; they are never runtime code.
use super::*;

#[derive(Clone)]struct Event{local:Value,bindings:Value,alternatives:Vec<Value>}
fn field_record(n:&analysis::Node)->Value{json!({"op":"record","fields":n.lexical_scope.keys().map(|name|(name.clone(),var(name))).collect::<BTreeMap<_,_>>()})}
fn eq(a:Value,z:Value)->Value{json!({"op":"compare","operator":"eq","args":[a,z]})}
fn diagnostic(p:&Value,n:&analysis::Node,events:&[Event],schedule:&[(usize,usize)])->Result<(Value,BTreeMap<String,BTreeSet<String>>),String>{
    let source=p.pointer(&n.path).ok_or("E_INTEGRITY: original dynamic repair expression preimage missing")?;
    let prefix=digest("control.repository.dynamic-repair-local",&json!([n.path,source]))?;let mut name=format!("__causal_reached_source_value_{}",&prefix[..24]);let original=p.to_string();while original.contains(&name){name.push('_');}
    let mut body=var(&name);let mut guard_paths=BTreeMap::new();
    for (ordinal,(i,j)) in schedule.iter().enumerate().rev(){
        let event=events.get(*i).ok_or("E_INTEGRITY: dynamic source intervention event missing")?;let value=event.alternatives.get(*j).ok_or("E_INTEGRITY: dynamic source intervention value missing")?;
        let condition=json!({"op":"and","items":[eq(field_record(n),cv(event.bindings.clone())),eq(var(&name),cv(event.local.clone()))]});
        body=if_(condition,cv(value.clone()),body);
        guard_paths.insert(format!("{}/body{}/condition",n.path,"/else".repeat(ordinal)),BTreeSet::new());
    }
    let replacement=json!({"op":"let","bindings":[{"name":name,"value":source}],"body":body});
    let candidate=changed(p,&n.path,&replacement).ok_or("E_INTEGRITY: exact original dynamic source path")?;
    analysis::pure_closed(&candidate)?;Ok((candidate,guard_paths))
}
/// A successful isolated intervention is known to have reached a guard when
/// it is the only semantic change. For schedules changing more than one
/// distinct state, separately observe all actual guard conditions on that
/// frozen diagnostic program. Do not assign desired values to unreachable
/// states merely because their diagnostic guard was present in the AST.
fn successful_guards(p:&Value,n:&analysis::Node,events:&[Event],schedule:&[(usize,usize)],s:&Sample,b:&mut Budget,c:&AtomicBool)->Result<Option<BTreeSet<usize>>,String>{
    let (candidate,paths)=diagnostic(p,n,events,schedule)?;
    let Some(actual)=budgeted(b,&candidate,&s.input,c)?else{return Ok(None);};
    if actual["output"]!=s.want{return Ok(None);}
    if schedule.len()==1{return Ok(Some(BTreeSet::from([0])));}
    let observed=super::super::super::repository_system_invention::observe_repair_lexical_sites(&candidate,&[(s.id.clone(),s.input.clone(),actual["output"].clone())],&paths,b,c)?;
    if observed["actualSourceLexicalObservationCohortIncomplete"]==true{return Ok(None);}
    let Some(row)=observed["actualSourceLexicalObservationRows"].as_array().and_then(|a|a.first())else{return Ok(None);};
    if row["actualOriginalPublicOutcomeReproduced"]!=true{return Ok(None);}
    let mut hit=BTreeSet::new();
    for ordinal in 0..schedule.len(){let path=format!("{}/body{}/condition",n.path,"/else".repeat(ordinal));
        if row["actualIncompleteSourceExpressionPaths"].as_array().into_iter().flatten().any(|v|v==&json!(path)){return Ok(None);}
        if row["actualDistinctReachedSourceLexicalStates"][path.as_str()].as_array().into_iter().flatten().any(|v|v["actualOriginalLocalValue"]==true){hit.insert(ordinal);}
    }
    Ok((!hit.is_empty()).then_some(hit))
}
fn next_combination(indices:&mut [usize],n:usize)->bool{
    let k=indices.len();for i in (0..k).rev(){if indices[i]<n-k+i{indices[i]+=1;for j in i+1..k{indices[j]=indices[j-1]+1;}return true;}}false
}
fn next_options(options:&mut [usize],indices:&[usize],events:&[Event])->bool{
    for i in (0..options.len()).rev(){options[i]+=1;if options[i]<events[indices[i]].alternatives.len(){return true;}options[i]=0;}
    false
}
fn event_rows(row:&Value,n:&analysis::Node,s:&Sample)->Option<Vec<Event>>{
    if row["actualOriginalFitProbeId"]!=s.id||row["actualOriginalPublicOutcomeReproduced"]!=true||row["actualIncompleteSourceExpressionPaths"].as_array().into_iter().flatten().any(|v|v==&json!(n.path)){return None;}
    let states=row["actualDistinctReachedSourceLexicalStates"].get(&n.path).and_then(Value::as_array).cloned().unwrap_or_default();
    let mut out=vec![];for state in states{if state["actualDistinctReachedLexicalState"]!=true{continue;}let local=state["actualOriginalLocalValue"].clone();let bindings=state["actualLexicalBindings"].clone();
        if bindings.as_object().is_none_or(|o|o.len()!=n.lexical_scope.len()||o.keys().any(|k|!n.lexical_scope.contains_key(k))){return None;}
        let alternatives=intervention_values(s,&local).into_iter().filter(|v|v!=&local).collect::<Vec<_>>();out.push(Event{local,bindings,alternatives});
    }
    Some(out)
}
/// Enumerate sparse interventions in increasing changed-state cardinality.
/// No factorial product is allocated. A candidate may alter a recurrent
/// calculation in multiple distinct lexical contexts; actual replay selects
/// the successful diagnostic schedules, not historical target labels alone.
fn interventions(p:&Value,n:&analysis::Node,events:&[Event],s:&Sample,grant:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<(Vec<Observation>,Value)>,String>{
    let eligible=events.iter().enumerate().filter(|(_,r)|!r.alternatives.is_empty()).map(|(i,_)|i).collect::<Vec<_>>();if eligible.is_empty(){return Ok(None);}
    // Per-input allowance is derived from the available native computation
    // rather than a fixed maximum number of dynamic expression states.
    let max=grant["maxDynamicCausalInterventionSchedules"].as_u64().unwrap_or_else(||b.remaining_steps()/32).max(1);
    let retained=grant["maxRetainedDynamicCausalSchedules"].as_u64().unwrap_or_else(||(b.remaining_primitive()/8192).max(2)).max(1);
    let mut visited=0u64;let mut successful=0u64;let mut proof=vec![];let mut allowed=BTreeMap::<usize,Vec<Value>>::new();let mut exhausted=false;
    'cardinality:for k in 1..=eligible.len(){
        let mut positions=(0..k).collect::<Vec<_>>();
        loop{
            let indices=positions.iter().map(|i|eligible[*i]).collect::<Vec<_>>();let mut options=vec![0usize;k];
            loop{
                if c.load(Ordering::Acquire){return Err("E_CANCELLED: native dynamic lexical intervention search".into());}
                if visited>=max||successful>=retained||b.remaining_steps()<32||b.remaining_primitive()<64{exhausted=true;break 'cardinality;}
                b.spend(1,1)?;visited+=1;
                let schedule=indices.iter().copied().zip(options.iter().copied()).collect::<Vec<_>>();
                match successful_guards(p,n,events,&schedule,s,b,c){
                    Ok(Some(hit))=>{
                        successful+=1;let mut reached=vec![];
                        for ordinal in hit{let (i,j)=schedule[ordinal];let desired=events[i].alternatives[j].clone();let values=allowed.entry(i).or_default();if !values.contains(&desired){values.push(desired.clone());}reached.push(json!({"actualOriginalReachedLexicalState":events[i].bindings,"actualOriginalLocalValue":events[i].local,"diagnosticInterventionValue":desired}));}
                        proof.push(json!({"actualDiagnosticChangedLexicalStateCount":k,"actualReplayedSuccessfulPublicOutcome":s.want,"actualGuardReachedInterventionStates":reached,"diagnosticScheduleValuesNotOriginalInternalLabels":true}));
                    },
                    Ok(None)=>{},
                    Err(e)if e.starts_with("E_RESOURCE")=>{exhausted=true;break 'cardinality;},
                    Err(e)if e.starts_with("E_EXECUTION")||e.starts_with("E_TYPE")||e.starts_with("E_UNSUPPORTED")=>{},
                    Err(e)=>return Err(e),
                }
                if !next_options(&mut options,&indices,events){break;}
            }
            if !next_combination(&mut positions,eligible.len()){break;}
        }
        // A successful smallest-cardinality intervention already provides
        // useful source constraints. Larger schedules remain open rather
        // than spending the native budget on every equivalent combination.
        if successful>0{break;}
    }
    if allowed.is_empty(){return Ok(None);}
    let rows=allowed.into_iter().map(|(i,allowed)|Observation{sample:s.clone(),local:events[i].local.clone(),bindings:events[i].bindings.clone(),allowed}).collect::<Vec<_>>();
    Ok(Some((rows,json!({"actualOriginalFitProbeId":s.id,"actualDistinctObservedSourceStates":events.len(),"actualDiagnosticSchedulesExamined":visited,"actualDiagnosticSchedulesRetained":successful,"actualDiagnosticSearchGrantExhausted":exhausted,"actualSuccessfulDiagnosticSchedules":proof,"actualDiagnosticValuesExcludedFromSynthesizedRuntimeOperands":true}))))
}

/// The complete previously observed original-fit cohort must have returned
/// matching public behavior through the shared lexical trace. A hidden
/// source occurrence or an unexplained runtime divergence is not an allowed
/// intermediate value. Good rows retain all actual local contexts; bad
/// rows contribute only dynamically reached, successful interventions.
pub(super) fn observe_dynamic(p:&Value,n:&analysis::Node,cohort:&Value,samples:&[Sample],grant:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<(Vec<Observation>,Value)>,String>{
    if cohort["originalSourceProgramDigest"]!=digest("control.target-source-program",p)?||cohort["actualSourceLexicalObservationCohortIncomplete"]==true{return Ok(None);}
    let Some(observed)=cohort["actualSourceLexicalObservationRows"].as_array().filter(|a|a.len()==samples.len())else{return Ok(None);};
    let mut rows=vec![];let mut proofs=vec![];let mut bad=0usize;let mut good=0usize;
    for (sample,actual)in samples.iter().zip(observed){
        let Some(events)=event_rows(actual,n,sample)else{return Ok(None);};
        if sample.contradiction{
            if events.is_empty(){return Ok(None);}
            let mut child=match b.investigation_slice(3){Ok(v)=>v,Err(_)=>return Ok(None)};
            let actual=interventions(p,n,&events,sample,grant,&mut child,c);b.settle_investigation(&child)?;
            match actual?{Some((mut acquired,proof))=>{rows.append(&mut acquired);proofs.push(proof);bad+=1;},None=>return Ok(None)}
        }else if !events.is_empty(){
            for event in events{rows.push(Observation{sample:sample.clone(),local:event.local.clone(),bindings:event.bindings,allowed:vec![event.local]});}good+=1;
        }
    }
    if bad<2||good==0{return Ok(None);}
    Ok(Some((rows,json!({"actualOriginalRepeatedSourceSiteContextCohort":true,"actualOriginalSourceContradictedPublicInputs":bad,"actualOriginalPreservedPublicInputs":good,"actualOriginalDynamicDiagnosticInterventionEvidence":proofs,"actualCompleteSourceCandidateReplayStillRequired":true,"independentOriginalOutcomeLabelsUsedForConstruction":false}))))
}
