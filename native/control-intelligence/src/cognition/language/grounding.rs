//! Bind unfamiliar lexical forms to executed behavior, not assigned labels.
//! Candidate construction is separate: candidates may come from native program
//! induction or attributed existing Knowledge. The evaluator supplies only
//! inputs to programs and retains every failed and ambiguous interpretation.
use super::*;
use crate::cognition::{continuation,engineering};
use std::collections::BTreeSet;

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct State{
    schema:String,binding:String,candidate:usize,observation:usize,phase:String,
    vm:Option<Value>,evaluator:Option<Value>,fit_passed:bool,fit_results:Vec<Value>,
    candidates:Vec<Value>,qualified:Vec<usize>,total_steps:u64,digest:String,
}
fn seal(state:&mut State)->Result<(),String>{state.digest.clear();state.digest=digest("control-lexical-grounding",&serde_json::to_value(&*state).map_err(|e|e.to_string())?)?;Ok(())}
fn bytes<T:Serialize>(v:&T)->Result<u64,String>{Ok((serde_json::to_vec(v).map_err(|e|e.to_string())?.len()as u64).saturating_mul(6).saturating_add(4096))}
fn reserved_blocker(mut blocker:Value,resident:u64)->Value{
    for field in ["minimumMemoryBytes","requestedMemoryBytes"]{
        if let Some(bytes)=blocker[field].as_u64(){blocker[field]=json!(bytes.saturating_add(resident));}
    }
    blocker
}
fn input_binding(request:&Value,model:&LanguageModel)->Result<String,String>{
    digest("control-lexical-grounding-input",&json!({"model":model.revision,"lexicalEvidence":request["lexicalEvidence"],
        "candidates":request["candidates"],"observations":request["observations"],"evaluation":request["evaluation"]}))
}
fn partitions(request:&Value)->Result<(Vec<engineering::Observation>,Vec<engineering::Observation>,BTreeSet<String>),String>{
    let fit=engineering::observations(&request["observations"],true)?;
    let evaluation=engineering::observations(&request["evaluation"],false)?;
    if fit.iter().chain(&evaluation).any(|row|row.execution_input.is_some()){return Err("E_LANGUAGE_GROUNDING: grounding requires direct observed input/output relationships".into());}
    let roots=fit.iter().map(|row|row.source_root.clone()).collect::<BTreeSet<_>>();
    let mut ids=fit.iter().map(|row|row.id.clone()).collect::<BTreeSet<_>>();
    for row in &evaluation{if row.partition=="fit"||roots.contains(&row.source_root)||!ids.insert(row.id.clone()){
        return Err("E_LANGUAGE_GROUNDING: independent observations must have distinct identities and source roots".into());
    }}
    Ok((fit,evaluation,roots))
}
pub(super) fn ground(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let model=read_model(request)?;let binding=input_binding(request,&model)?;
    let(fit,evaluation,fit_roots)=partitions(request)?;
    if array(request,"lexicalEvidence")?.is_empty(){return Err("E_LANGUAGE_GROUNDING: original lexical evidence required".into());}
    let candidates=array(request,"candidates")?;if candidates.is_empty(){return Err("E_LANGUAGE_GROUNDING: candidate operational interpretations required".into());}
    for candidate in candidates{
        let source=&candidate["program"];let semantics=engineering::analyze_program(source,None)?;
        if semantics["pure"]!=true||semantics["lexicallyClosed"]!=true{return Err("E_LANGUAGE_GROUNDING: isolated closed computational meaning required".into());}
        if let Some(roots)=candidate["trainingRoots"].as_array(){for root in roots{
            let root=root.as_str().ok_or("E_LANGUAGE_GROUNDING: exact training source root")?;
            if evaluation.iter().any(|row|row.source_root==root){return Err("E_LANGUAGE_GROUNDING: candidate construction overlaps protected evaluation".into());}
        }}
        if candidate.get("programDigest").is_some_and(|pin|pin!=&semantics["sourceDigest"]){return Err("E_LANGUAGE_GROUNDING: candidate revision mismatch".into());}
    }
    let mut state=if let Some(value)=request.get("checkpoint"){
        let mut state:State=serde_json::from_value(value.clone()).map_err(|e|e.to_string())?;let expected=state.digest.clone();seal(&mut state)?;
        if state.schema!="asterion.control.lexical-grounding/1"||state.binding!=binding||state.digest!=expected{return Err("E_LANGUAGE_GROUNDING: changed or corrupted grounding continuation".into());}state
    }else{State{schema:"asterion.control.lexical-grounding/1".into(),binding,candidate:0,observation:0,phase:"fit".into(),vm:None,evaluator:None,
        fit_passed:true,fit_results:Vec::new(),candidates:Vec::new(),qualified:Vec::new(),total_steps:0,digest:String::new()}};
    let grant=request.get("grant").unwrap_or(&Value::Null);let steps=grant["steps"].as_u64().unwrap_or(4096);let execution=grant["executionSteps"].as_u64().unwrap_or(512);
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut used=0;let mut blocker=Value::Null;
    if steps==0||execution==0{return Err("E_LANGUAGE_GROUNDING: positive renewable execution grants required".into());}
    while state.candidate<candidates.len()&&used<steps{
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
        let resident=bytes(&state)?.saturating_add(bytes(request)?).saturating_add(bytes(&model)?);
        if resident>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(1),"requestBasis":"retained wrapper estimate plus positive execution workspace"});break;}
        let candidate=&candidates[state.candidate];
        if state.phase=="fit"{
            if state.observation==fit.len(){
                if state.fit_passed{state.phase="evaluation".into();continue;}
                state.candidates.push(json!({"candidate":state.candidate,"state":"rejected-by-observation","fitResults":state.fit_results,"evaluationExecuted":false}));
                state.candidate+=1;state.observation=0;state.fit_results.clear();state.fit_passed=true;continue;
            }
            let row=&fit[state.observation];
            if state.vm.is_none(){state.vm=Some(continuation::start(&candidate["program"],&row.input)?);}
            let actual=continuation::resume(state.vm.as_ref().unwrap(),&json!({"steps":execution,"memoryBytes":memory-resident,
                "primitiveWork":grant["primitiveWork"].as_u64().unwrap_or(1_000_000)}),cancel)?;
            state.total_steps=state.total_steps.checked_add(actual["receipt"]["stepsThisGrant"].as_u64().unwrap_or(0)).ok_or("E_LANGUAGE_GROUNDING: progress overflow")?;
            state.vm=Some(actual["checkpoint"].clone());used+=1;
            if actual["state"]=="suspended"{blocker=reserved_blocker(actual["blocker"].clone(),resident);break;}
            if actual["state"]=="blocked"&&actual["blocker"]["detail"].as_str().is_some_and(|s|s.starts_with("E_UNSUPPORTED")){
                blocker=reserved_blocker(actual["blocker"].clone(),resident);break;
            }
            let passed=actual["state"]=="completed"&&actual["result"]==row.output;
            state.fit_passed&=passed;state.fit_results.push(json!({"observation":row.id,"sourceRoot":row.source_root,"passed":passed,"actual":actual["result"],"error":actual["blocker"],"receipt":actual["receipt"]}));
            state.observation+=1;state.vm=None;
        }else if state.phase=="evaluation"{
            if state.evaluator.is_none(){
                let mut roots=fit_roots.clone();if let Some(training)=candidate["trainingRoots"].as_array(){for root in training{roots.insert(root.as_str().unwrap().into());}}
                state.evaluator=Some(engineering::start_evaluation(&json!({"program":candidate["program"],"cases":evaluation,"trainingRoots":roots}))?);
            }
            let result=engineering::resume_evaluation(state.evaluator.as_ref().unwrap(),&json!({"steps":1,"executionSteps":execution,"memoryBytes":memory-resident,
                "primitiveWork":grant["primitiveWork"].as_u64().unwrap_or(1_000_000)}),cancel)?;
            state.total_steps=state.total_steps.checked_add(result["receipt"]["nativeStepsThisGrant"].as_u64().unwrap_or(0)).ok_or("E_LANGUAGE_GROUNDING: progress overflow")?;
            state.evaluator=Some(result["checkpoint"].clone());used+=1;
            if result["complete"]!=true{blocker=reserved_blocker(result["blocker"].clone(),resident);break;}
            if result["passed"]==true{state.qualified.push(state.candidate);}
            state.candidates.push(json!({"candidate":state.candidate,"state":if result["passed"]==true{"observationally-supported"}else{"independent-counterexample"},"fitResults":state.fit_results,"evaluation":result}));
            state.candidate+=1;state.observation=0;state.phase="fit".into();state.fit_results.clear();state.fit_passed=true;state.evaluator=None;
        }else{return Err("E_LANGUAGE_GROUNDING: continuation stage".into());}
    }
    let complete=state.candidate==candidates.len();let mut result_model=Value::Null;
    if complete&&!state.qualified.is_empty(){
        let mut observations=Vec::new();
        let mut roots=fit_roots.clone();roots.extend(evaluation.iter().map(|row|row.source_root.clone()));
        for &index in &state.qualified{
            let candidate=&candidates[index];let program_digest=engineering::digest("control.engineering.source",&candidate["program"])?;
            if let Some(training)=candidate["trainingRoots"].as_array(){roots.extend(training.iter().filter_map(Value::as_str).map(str::to_owned));}
            let meaning=json!({"kind":"executable-concept","programDigest":program_digest,"program":candidate["program"],
                "evidenceDigest":digest("control-grounded-concept-evidence",&json!({"fit":fit,"independent":evaluation}))?,
                "qualification":"source-disjoint finite observation agreement; unrestricted meaning unqualified"});
            for source in array(request,"lexicalEvidence")?{
                let mut row=source.clone();if row.get("meaning").is_some(){return Err("E_LANGUAGE_GROUNDING: lexical meaning must be inferred from executed candidate evidence".into());}
                let mut sources=row["sourceRoots"].as_array().ok_or("E_LANGUAGE_GROUNDING: lexical source roots")?.iter()
                    .map(|r|r.as_str().map(str::to_owned).ok_or("E_LANGUAGE_GROUNDING: lexical source root")).collect::<Result<BTreeSet<_>,_>>()?;
                sources.extend(roots.iter().cloned());row["sourceRoots"]=json!(sources);row["meaning"]=meaning.clone();observations.push(row);
            }
        }
        result_model=acquisition::extend_lexicon(&json!({"model":model,"observations":observations}),cancel)?["model"].clone();
    }
    let checkpoint=if complete{Value::Null}else{seal(&mut state)?;serde_json::to_value(&state).map_err(|e|e.to_string())?};
    Ok(json!({"state":if !complete{"suspended"}else if state.qualified.is_empty(){"unresolved"}else if state.qualified.len()==1{"grounded-within-observations"}else{"ambiguous-grounding"},
        "model":result_model,"predecessorRevision":model.revision,"checkpoint":checkpoint,"blocker":blocker,"candidateResults":state.candidates,
        "supportedCandidateIndices":state.qualified,"progress":{"candidatesCompleted":state.candidate,"candidatesRequired":candidates.len(),"nativeSteps":state.total_steps,"grantsUsedThisInvocation":used},
        "candidateAccess":"only each input, with no expected output or host authority","selectionUsedToConstructCandidates":false,
        "attribution":{"externalDevelopment":"grounding, execution, induction and evaluation algorithms","callerSupplied":"original lexical forms, candidate programs and attributed observations",
            "nativeConstructed":"behaviorally tested lexical-program relationships and retained competing interpretations"},
        "generalLanguageQualified":false,"generalConceptualUnderstandingQualified":false,"externalEffectsAuthorized":false}))
}

pub(super) fn apply(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let model=read_model(request)?;let lexeme=text(request,"lexeme")?;
    let candidates=model.lexical_meanings.get(lexeme).into_iter().flatten().filter(|row|row.value["kind"]=="executable-concept"&&
        request.get("programDigest").is_none_or(|pin|pin==&row.value["programDigest"])&&
        request.get("evidenceDigest").is_none_or(|pin|pin==&row.value["evidenceDigest"])).collect::<Vec<_>>();
    if candidates.len()!=1{return Ok(json!({"state":if candidates.is_empty(){"unresolved"}else{"ambiguous-operational-meaning"},
        "alternatives":candidates.iter().map(|row|&row.value["programDigest"]).collect::<Vec<_>>(),"executionPerformed":false}));}
    let meaning=&candidates[0].value;
    if meaning["programDigest"]!=engineering::digest("control.engineering.source",&meaning["program"])?{return Err("E_LANGUAGE_GROUNDING: executable lexical revision mismatch".into());}
    let semantics=engineering::analyze_program(&meaning["program"],None)?;
    if semantics["pure"]!=true||semantics["lexicallyClosed"]!=true{
        return Err("E_LANGUAGE_GROUNDING: grounded executable concept must remain isolated and closed".into());
    }
    let mut identity=json!({"model":model.revision,"lexeme":lexeme,"program":meaning["programDigest"],"input":request["input"]});
    if let Some(pin)=request.get("evidenceDigest"){identity["evidenceDigest"]=pin.clone();}
    let binding=digest("control-language-apply-grounding",&identity)?;
    let state=if let Some(checkpoint)=request.get("checkpoint"){
        if checkpoint["schema"]!="asterion.control.grounded-application/1"||checkpoint["binding"]!=binding{return Err("E_LANGUAGE_GROUNDING: changed application continuation".into());}
        checkpoint["machine"].clone()
    }else{continuation::start(&meaning["program"],&request["input"])?};
    let resident=bytes(&model)?.saturating_add(bytes(request)?);
    let mut grant=request.get("grant").cloned().unwrap_or(json!({}));
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let result=if resident>=memory{
        json!({"state":"suspended","result":null,"receipt":{"stepsThisGrant":0},"checkpoint":state,
            "blocker":{"kind":"memory","minimumMemoryBytes":resident.saturating_add(1),"requestBasis":"retained wrapper estimate plus positive execution workspace"}})
    }else{
        grant["memoryBytes"]=json!(memory-resident);
        let mut result=continuation::resume(&state,&grant,cancel)?;
        result["blocker"]=reserved_blocker(result["blocker"].clone(),resident);result
    };
    Ok(json!({"state":result["state"],"result":result["result"],"receipt":result["receipt"],"blocker":result["blocker"],
        "checkpoint":{"schema":"asterion.control.grounded-application/1","binding":binding,"machine":result["checkpoint"]},
        "programDigest":meaning["programDigest"],"evidenceDigest":meaning["evidenceDigest"],"sourceEvidence":candidates[0].sources,"externalEffectsAuthorized":false}))
}
