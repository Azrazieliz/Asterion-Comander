//! The fitted transition and exact held-out matching cursor survive renewed grants.
use super::*;
#[derive(Clone,Debug,Serialize,Deserialize)]
struct LearningState {
    schema:String,operator:Operator,validation:Vec<Transition>,index:usize,
    stack:Vec<MatchFrame>,started:bool,outcomes:Vec<Value>,work:u64,
    observations_used:usize,generalized_variables:BTreeSet<String>,
}
fn start(q:&Value)->Result<LearningState,String>{
    let fit:Vec<Transition>=decode(&q["observations"],"transition observations")?;
    let mut validation:Vec<Transition>=decode(q.get("validation").unwrap_or(&json!([])),"independent transition validation")?;
    if fit.len()<2{return Err("E_ACQUISITION: at least two source-grounded transitions required for generalization".into());}
    let fit_sources=fit.iter().map(|t|t.source.clone()).collect::<BTreeSet<_>>();
    let mut identities=BTreeSet::new();for t in fit.iter().chain(&validation){if !identities.insert(&t.id){return Err("E_ID: independent transition identities".into());}}
    if validation.iter().any(|v|fit_sources.contains(&v.source)){return Err("E_EVALUATION: acquisition and validation sources overlap".into());}
    let shapes=fit.iter().map(transition_shape).collect::<Result<Vec<_>,_>>()?;
    let generalized=anti_unify(&shapes)?;
    let operator=Operator{id:digest("control.acquired.transition",&generalized)?,action:generalized["action"].clone(),
        preconditions:decode(&generalized["preconditions"],"aligned precondition structure")?,add:decode(&generalized["add"],"aligned add effects")?,delete:decode(&generalized["delete"],"aligned delete effects")?,
        sources:fit_sources.into_iter().collect(),constraints:vec![],independently_qualified:false};
    validate_operator(&operator)?;for t in &mut validation{transition_shape(t)?;t.before=canonical(std::mem::take(&mut t.before));t.after=canonical(std::mem::take(&mut t.after));}
    Ok(LearningState{schema:"asterion.control.transition-acquisition/1".into(),operator,validation,index:0,stack:vec![],started:false,outcomes:vec![],work:0,observations_used:fit.len(),generalized_variables:variables(&generalized)})
}
pub(super) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut s=if let Some(v)=q.get("checkpoint"){
        let s:LearningState=decode(v,"transition learning checkpoint")?;
        if s.schema!="asterion.control.transition-acquisition/1"||s.index>s.validation.len(){return Err("E_VERSION: transition learning continuation".into());}
        validate_operator(&s.operator)?;
        if s.stack.iter().any(|f|f.premise>s.operator.preconditions.len()){return Err("E_CONTINUATION: transition validation binding cursor".into());}
        s
    }else{start(q)?};
    let grant=q.get("workGrant").map_or(Ok(10000),|v|v.as_u64().ok_or("E_TYPE: workGrant"))?;
    let memory=q.get("memoryBytes").map_or(Ok(64u64<<20),|v|v.as_u64().filter(|&n|n>0).ok_or("E_TYPE: memoryBytes"))?;
    let start=s.work;let admitted=serde_json::to_vec(&s).map_err(|e|e.to_string())?.len()as u64*8;
    let mut reason="work-grant";
    while s.index<s.validation.len()&&s.work-start<grant{
        if cancel.load(Ordering::Acquire){reason="cancelled";break;}if admitted>memory{reason="memory-grant";break;}
        let t=&s.validation[s.index];let world=&t.before;let mut outcome=None;
        if !s.started{let mut b=Bindings::new();if unify(&s.operator.action,&t.action,&mut b)?{s.stack.push(MatchFrame{premise:0,candidate:0,bindings:b,candidates:None});}s.started=true;}
        else if let Some(mut f)=s.stack.pop(){
            if f.premise==s.operator.preconditions.len(){if let Some((after,_))=apply_operator(world,&s.operator,&f.bindings)?{if after==t.after{outcome=Some(true);}}}
            else if let Some(candidate)=world.get(f.candidate){f.candidate+=1;s.stack.push(f.clone());let mut b=f.bindings;
                if unify_atom(&s.operator.preconditions[f.premise],candidate,&mut b)?{s.stack.push(MatchFrame{premise:f.premise+1,candidate:0,bindings:b,candidates:None});}
            }
        }else{outcome=Some(false);}
        if let Some(passed)=outcome{s.outcomes.push(json!({"id":t.id,"source":t.source,"predictedTransitionMatches":passed}));s.index+=1;s.started=false;s.stack.clear();}
        s.work+=1;
    }
    let complete=s.index==s.validation.len();let selected=complete&&!s.outcomes.is_empty()&&s.outcomes.iter().all(|v|v["predictedTransitionMatches"]==true);
    // Successful samples do not establish causal necessity, completeness or safe
    // execution authority. This remains a candidate operational hypothesis.
    Ok(json!({"state":if !complete{"suspended"}else if selected{"generalized-and-validated-on-supplied-evidence"}else if s.outcomes.is_empty(){"generalized-awaiting-independent-evidence"}else{"hypothesis-refuted"},
        "complete":complete,"operator":s.operator,"validation":s.outcomes,"observationsUsed":s.observations_used,"generalizedVariables":s.generalized_variables,
        "progress":{"workThisGrant":s.work-start,"workTotal":s.work,"previousWorkReplayed":0},"reason":if complete{Value::Null}else{json!(reason)},"checkpoint":s,
        "acquiredScope":"parameterized relational transition hypothesis","causalNecessityEstablished":false,"nativeConstructed":true,"canonicalWrite":false,"hostAuthorityGranted":false}))
}
