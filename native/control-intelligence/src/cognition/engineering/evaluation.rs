//! Evaluation is outside the candidate's program and source grammar. The
//! candidate sees only each actual input, never expected outputs, evidence
//! partitions, other candidates, or any succession/host authority.
use super::{analysis, digest, encode, observations, required, resident_bytes, Observation};
use crate::cognition::continuation;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet}, sync::atomic::{AtomicBool, Ordering}};

#[cfg(control_engineering_core)]
fn current_evaluator_revision()->Result<&'static str,String>{Ok((crate::shared_services::get()?.build_revision)())}
#[cfg(not(control_engineering_core))]
fn current_evaluator_revision()->Result<&'static str,String>{Ok(env!("CONTROL_BUILD_REVISION"))}

/// A comparison of an exact failed incumbent is not qualification of a
/// candidate. Preserve a deterministic unsupported pure computation as an
/// actual execution inability on the same input, rather than retrying it
/// forever or calling it a semantic wrong answer.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct PriorComparison{program_digest:String,prior_failure_witness_digest:String,curriculum_digest:String,evaluator_revision:String}
impl PriorComparison{
    fn valid(&self,program:&str)->Result<bool,String>{
        let digest=|s:&str|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit());
        Ok(self.program_digest==program&&digest(&self.prior_failure_witness_digest)&&digest(&self.curriculum_digest)&&self.evaluator_revision==current_evaluator_revision()?)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Evaluation {
    schema:String,
    program:Value,
    program_digest:String,
    observations:Vec<Observation>,
    evidence_digest:String,
    training_roots:BTreeSet<String>,
    next_case:usize,
    vm:Option<Value>,
    #[serde(default)] generated:Option<Value>,
    #[serde(default)] construction_receipt:Option<Value>,
    #[serde(default,skip_serializing_if="Option::is_none")] prior_comparison:Option<PriorComparison>,
    #[serde(default,skip_serializing_if="BTreeSet::is_empty")] observed_functions:BTreeSet<String>,
    results:Vec<Value>,
    total_steps:u64,
}
fn seal<T:Serialize>(state:&T,domain:&str)->Result<Value,String>{
    let value=encode(state)?;Ok(json!({"state":value,"digest":digest(domain,&value)?}))
}
fn verify(value:&Value,domain:&str)->Result<(),String>{
    if value["digest"]!=digest(domain,&value["state"])?{return Err("E_INTEGRITY: independent experiment checkpoint".into());}Ok(())
}
fn reserve_blocker(mut blocker:Value,reserved:u64)->Value{
    for field in ["minimumMemoryBytes","requestedMemoryBytes"]{
        if let Some(bytes)=blocker[field].as_u64(){blocker[field]=json!(bytes.saturating_add(reserved));}
    }
    blocker
}

pub fn start_evaluation(request:&Value)->Result<Value,String>{
    let source=if let Some(candidate)=request.get("candidate"){required(candidate,"program")?}else{required(request,"program")?};
    analysis::pure_closed(source)?;
    let source_digest=digest("control.engineering.source",source)?;
    if request.get("candidate").and_then(|v|v.get("programDigest")).is_some_and(|pin|pin!=&json!(source_digest)){
        return Err("E_REVISION: evaluated candidate source changed".into());
    }
    let roots=request.get("candidate").and_then(|v|v.get("trainingRoots")).or_else(||request.get("trainingRoots"));
    let training_roots:BTreeSet<String>=roots.map(|v|serde_json::from_value(v.clone())).transpose().map_err(|e|format!("E_TYPE: construction provenance roots: {e}"))?.unwrap_or_default();
    let cases=observations(required(request,"cases")?,false)?;
    for row in &cases{
        if row.partition=="fit"||training_roots.contains(&row.source_root){return Err("E_SCOPE: independent assessment and retained evidence must be source-disjoint from acquisition".into());}
    }
    let prior_comparison:Option<PriorComparison>=request.get("actualPriorOnlyUnsupportedComparison").map(|v|serde_json::from_value(v.clone())).transpose().map_err(|e|format!("E_TYPE: prior comparison boundary: {e}"))?;
    if let Some(policy)=&prior_comparison{
        if request.get("candidate").is_some()||cases.iter().any(|r|r.execution_input.is_some()||r.execution_scope.is_some())||!policy.valid(&source_digest)?{
            return Err("E_SCOPE: exact prior-only native computation comparison required".into());
        }
    }
    let observed_functions:BTreeSet<String>=request.get("actualObservedOwnedEntryFunctions").map(|v|serde_json::from_value(v.clone())).transpose().map_err(|e|format!("E_TYPE: exact native call observer: {e}"))?.unwrap_or_default();
    if !observed_functions.is_empty()&&(cases.iter().any(|r|r.execution_input.is_some()||r.execution_scope.is_some())||observed_functions.iter().any(|name|source["functions"].get(name).and_then(|f|f["parameters"].as_array()).is_none_or(|a|a.len()!=1))){return Err("E_SCOPE: exact selected original callable observer requires static source and original input cases".into());}
    let evidence_digest=digest("control.engineering.independent-cases",&encode(&cases)?)?;
    seal(&Evaluation{schema:"asterion.control.program-evaluation/1".into(),program:source.clone(),program_digest:source_digest,
        observations:cases,evidence_digest,training_roots,next_case:0,vm:None,generated:None,construction_receipt:None,prior_comparison,observed_functions,results:vec![],total_steps:0},"control.engineering.evaluation-checkpoint")
}

pub fn resume_evaluation(checkpoint:&Value,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
    verify(checkpoint,"control.engineering.evaluation-checkpoint")?;
    let mut state:Evaluation=serde_json::from_value(checkpoint["state"].clone()).map_err(|e|format!("E_CHECKPOINT: independent evaluation: {e}"))?;
    if state.schema!="asterion.control.program-evaluation/1"||state.program_digest!=digest("control.engineering.source",&state.program)?||
        state.evidence_digest!=digest("control.engineering.independent-cases",&encode(&state.observations)?)?||state.next_case>state.observations.len()||
        state.results.len()!=state.next_case{return Err("E_REVISION: independent evaluation source/evidence/cursor changed".into());}
    if let Some(policy)=&state.prior_comparison{if !policy.valid(&state.program_digest)?{
        return Err("E_REVISION: pinned native prior comparison changed".into());
    }}
    if !state.observed_functions.is_empty()&&(state.observed_functions.iter().any(|name|state.program["functions"].get(name).and_then(|f|f["parameters"].as_array()).is_none_or(|a|a.len()!=1))||state.vm.as_ref().is_some_and(|vm|vm["state"]["observedCalls"].as_object().is_none_or(|m|m.keys().cloned().collect::<BTreeSet<_>>()!=state.observed_functions))){return Err("E_REVISION: exact selected source callable observation policy changed".into());}
    let steps=grant["steps"].as_u64().unwrap_or(4096);
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let execution=grant["executionSteps"].as_u64().unwrap_or(512);
    if steps==0||memory==0||execution==0{return Err("E_RESOURCE: positive renewable evaluation grants required".into());}
    let before=state.total_steps;let mut used=0;let mut blocker=Value::Null;
    while state.next_case<state.observations.len()&&used<steps{
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
        let resident=resident_bytes(&encode(&state)?)?.saturating_mul(2);
        if resident>memory{blocker=json!({"kind":"memory","minimumMemoryBytes":resident});break;}
        let row=&state.observations[state.next_case];
        if state.vm.is_none(){
            let source=state.generated.as_ref().unwrap_or(&state.program);
            let input=if state.generated.is_some(){row.execution_input.as_ref().ok_or("E_CHECKPOINT: constructed program context")?}else{&row.input};
            state.vm=Some(if state.observed_functions.is_empty(){continuation::start(source,input)?}else{continuation::start_observed(source,input,&state.observed_functions)?});
        }
        let actual=continuation::resume(state.vm.as_ref().unwrap(),&json!({"steps":execution,"memoryBytes":memory.saturating_sub(resident/2).max(memory/4),
            "primitiveWork":grant["primitiveWork"].as_u64().unwrap_or(1_000_000)}),cancel)?;
        state.total_steps=state.total_steps.checked_add(actual["receipt"]["stepsThisGrant"].as_u64().unwrap_or(0)).ok_or("E_RESOURCE: evaluator work counter")?;
        state.vm=Some(actual["checkpoint"].clone());used+=1;
        match actual["state"].as_str().unwrap_or(""){
            "suspended"=>{blocker=reserve_blocker(actual["blocker"].clone(),resident/2);break;},
            "blocked"=>{
                if actual["blocker"]["detail"].as_str().is_some_and(|s|s.starts_with("E_UNSUPPORTED")){
                    if let Some(policy)=&state.prior_comparison{
                        state.results.push(json!({"observation":row.id,"sourceRoot":row.source_root,"partition":row.partition,
                            "passed":false,"error":actual["blocker"],"receipt":actual["receipt"],"actualPriorNativeComputationUnsupported":true,
                            "actualTerminalValueProduced":false,"actualSemanticWrongResultEstablished":false,"actualPinnedPriorEvaluatorRevision":policy.evaluator_revision,
                            "actualFrozenPriorProgramDigest":policy.program_digest,"actualOriginalFailedObjectiveWitnessDigest":policy.prior_failure_witness_digest}));
                    }else{blocker=reserve_blocker(actual["blocker"].clone(),resident/2);break;}
                }else{state.results.push(json!({"observation":row.id,"sourceRoot":row.source_root,"partition":row.partition,
                    "passed":false,"error":actual["blocker"],"receipt":actual["receipt"]}));}
            },
            "completed"=>{
                if row.execution_input.is_some()&&state.generated.is_none(){
                    let constructed=super::generated_program(&actual["result"],row)?;
                    match analysis::pure_closed(&constructed){
                        Ok(())=>{state.generated=Some(constructed);state.construction_receipt=Some(actual["receipt"].clone());state.vm=None;continue;},
                        Err(error)=>{state.results.push(json!({"observation":row.id,"sourceRoot":row.source_root,"partition":row.partition,"passed":false,"constructionError":error}));}
                    }
                }else{state.results.push(json!({"observation":row.id,"sourceRoot":row.source_root,"partition":row.partition,
                    "passed":actual["result"]==row.output,"actual":actual["result"],"receipt":actual["receipt"],"constructionReceipt":state.construction_receipt}));}
            },
            _=>return Err("E_INVARIANT: independent candidate execution state".into()),
        }
        state.next_case+=1;state.vm=None;state.generated=None;state.construction_receipt=None;
    }
    let complete=state.next_case==state.observations.len();
    let passed=complete&&state.results.iter().all(|v|v["passed"]==true);
    let scope=state.results.iter().filter(|v|v["passed"]==false).map(|v|v["observation"].clone()).collect::<Vec<_>>();
    let result_digest=digest("control.engineering.observed-evaluation",&json!({"program":state.program_digest,"evidence":state.evidence_digest,"results":state.results}))?;
    let mut report=json!({"state":if complete{"evaluated"}else{"suspended"},"complete":complete,"passed":passed,"blocker":blocker,
        "programDigest":state.program_digest,"evaluatorRevision":current_evaluator_revision()?,"evidenceDigest":state.evidence_digest,
        "resultDigest":result_digest,"results":state.results,"failedObservations":scope,"checkpoint":seal(&state,"control.engineering.evaluation-checkpoint")?,
        "receipt":{"nativeStepsThisGrant":state.total_steps-before,"nativeStepsTotal":state.total_steps,"casesCompleted":state.next_case,
            "casesRequired":state.observations.len(),"candidateAccess":"only the selected input; no labels, files, evaluator or host capabilities"},
        "evidenceScope":"caller-supplied source-disjoint observations executed by protected native evaluator code",
        "qualificationAuthority":"host must authenticate this source, evidence and evaluator before promotion",
        "independentQualification":false,"activationAuthorized":false,"frontierQualified":false});
    if let Some(policy)=&state.prior_comparison{
        report["actualPriorOnlyUnsupportedComparison"]=json!(policy);
        report["actualPriorUnsupportedOriginalObservationCount"]=json!(state.results.iter().filter(|r|r["actualPriorNativeComputationUnsupported"]==true).count());
        report["actualPriorUnsupportedIsExecutionInabilityNotSemanticWrongResult"]=json!(true);
    }
    Ok(report)
}

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Discrimination{
    schema:String,programs:Vec<Value>,inputs:Vec<Value>,probe:usize,candidate:usize,vm:Option<Value>,
    current:Vec<Value>,measurements:Vec<Value>,total_steps:u64,
}

/// Select evidence that separates genuinely competing executable hypotheses.
/// These are predictions, never observations. The owner/host chooses whether
/// to run the proposed experiment through an already authorized capability.
pub(crate) fn discriminate(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut state:Discrimination=if let Some(checkpoint)=request.get("checkpoint"){
        verify(checkpoint,"control.engineering.discrimination-checkpoint")?;
        serde_json::from_value(checkpoint["state"].clone()).map_err(|e|format!("E_CHECKPOINT: hypothesis experiment: {e}"))?
    }else{
        let programs=request["programs"].as_array().filter(|a|a.len()>1).ok_or("E_INPUT: competing executable hypotheses required")?.clone();
        for p in &programs{analysis::pure_closed(p)?;}
        let inputs=request["inputs"].as_array().filter(|a|!a.is_empty()).ok_or("E_INPUT: candidate experimental inputs required")?.clone();
        Discrimination{schema:"asterion.control.program-discrimination/1".into(),programs,inputs,probe:0,candidate:0,vm:None,current:vec![],measurements:vec![],total_steps:0}
    };
    if state.schema!="asterion.control.program-discrimination/1"||state.probe>state.inputs.len()||state.candidate>state.programs.len(){return Err("E_CHECKPOINT: hypothesis experiment cursor".into());}
    let grant=request.get("grant").unwrap_or(&Value::Null);let steps=grant["steps"].as_u64().unwrap_or(4096);
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut used=0;let mut blocker=Value::Null;
    while state.probe<state.inputs.len()&&used<steps{
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
        let resident=resident_bytes(&encode(&state)?)?.saturating_mul(2);if resident>memory{blocker=json!({"kind":"memory","minimumMemoryBytes":resident});break;}
        if state.candidate==state.programs.len(){
            let mut buckets=BTreeMap::<String,usize>::new();
            for prediction in &state.current{*buckets.entry(digest("control.engineering.prediction",prediction)?).or_default()+=1;}
            let n=state.current.len() as f64;
            let entropy=-buckets.values().map(|&v|{let p=v as f64/n;p*p.log2()}).sum::<f64>();
            state.measurements.push(json!({"input":state.inputs[state.probe],"predictions":state.current,"distinctOutcomes":buckets.len(),"entropyBits":entropy,"observed":false}));
            state.current.clear();state.candidate=0;state.probe+=1;continue;
        }
        if state.vm.is_none(){state.vm=Some(continuation::start(&state.programs[state.candidate],&state.inputs[state.probe])?);}
        let actual=continuation::resume(state.vm.as_ref().unwrap(),&json!({"steps":grant["executionSteps"].as_u64().unwrap_or(512),
            "memoryBytes":memory.saturating_sub(resident/2).max(memory/4),"primitiveWork":grant["primitiveWork"].as_u64().unwrap_or(1_000_000)}),cancel)?;
        state.total_steps+=actual["receipt"]["stepsThisGrant"].as_u64().unwrap_or(0);state.vm=Some(actual["checkpoint"].clone());used+=1;
        if actual["state"]=="suspended"{blocker=reserve_blocker(actual["blocker"].clone(),resident/2);break;}
        if actual["state"]=="completed"{state.current.push(json!({"result":actual["result"]}));}
        else{state.current.push(json!({"error":actual["blocker"]}));}
        state.candidate+=1;state.vm=None;
    }
    let complete=state.probe==state.inputs.len();
    let best=state.measurements.iter().filter(|m|m["distinctOutcomes"].as_u64().unwrap_or(0)>1)
        .max_by(|a,b|a["entropyBits"].as_f64().unwrap_or(0.).total_cmp(&b["entropyBits"].as_f64().unwrap_or(0.))).cloned();
    Ok(json!({"state":if complete{"proposed"}else{"suspended"},"experiment":best,"measurements":state.measurements,
        "checkpoint":seal(&state,"control.engineering.discrimination-checkpoint")?,"blocker":blocker,"observationsAcquired":false,
        "nativeStepsTotal":state.total_steps,"independentQualification":false,"actionAuthorized":false}))
}
