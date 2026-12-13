//! Competing repairs run against the same independent evidence and retained
//! baseline. Candidate programs receive inputs only. This produces a reviewable
//! comparison, never a self-issued successor or publication authorization.
use super::{digest, encode, evaluation, nonempty, observations, resident_bytes};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeSet, sync::atomic::{AtomicBool, Ordering}};

const DOMAIN: &str = "control.engineering.comparison-checkpoint";
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Candidate { id:String, program:Value, #[serde(default)] training_roots:BTreeSet<String>, #[serde(default)] origin:Option<Value> }
#[derive(Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Comparison {
    schema:String, baseline:String, candidates:Vec<Candidate>, cases:Value,
    evidence_digest:String, candidate_index:usize, pending:Option<Value>,
    results:Vec<Value>, native_steps:u64, revision:u64,
}
fn seal(s:&Comparison)->Result<Value,String>{let v=encode(s)?;Ok(json!({"state":v,"digest":digest(DOMAIN,&v)?}))}
fn open(cp:&Value)->Result<Comparison,String>{
    if cp["digest"]!=digest(DOMAIN,&cp["state"])?{return Err("E_INTEGRITY: comparison checkpoint".into());}
    let s:Comparison=serde_json::from_value(cp["state"].clone()).map_err(|e|format!("E_TYPE: comparison continuation: {e}"))?;
    if s.schema!="asterion.control.implementation-comparison/1"||s.candidate_index>s.candidates.len()||s.results.len()!=s.candidate_index
        ||s.evidence_digest!=digest("control.engineering.comparison-evidence",&s.cases)?
        ||!s.candidates.iter().any(|c|c.id==s.baseline){return Err("E_REVISION: comparison evidence, baseline or cursor".into());}
    Ok(s)
}
fn start(q:&Value)->Result<Value,String>{
    let candidates:Vec<Candidate>=serde_json::from_value(q["candidates"].clone()).map_err(|e|format!("E_TYPE: competing implementations: {e}"))?;
    if candidates.len()<2{return Err("E_INPUT: retained baseline and at least one competing implementation required".into());}
    let baseline=nonempty(q,"baseline")?;let mut ids=BTreeSet::new();
    let cases=observations(&q["cases"],false)?;
    if !cases.iter().any(|c|c.partition=="evaluation")||!cases.iter().any(|c|c.partition=="retention"){
        return Err("E_EVIDENCE: comparison requires both independent evaluation and retained competence cases".into());
    }
    // Validate every member before starting any experiment. A label used by
    // any competitor is not independent evidence for a fair comparison.
    let all_roots:BTreeSet<_>=candidates.iter().flat_map(|c|c.training_roots.iter().cloned()).collect();
    for candidate in &candidates{
        if candidate.id.is_empty()||!ids.insert(candidate.id.clone()){return Err("E_INPUT: immutable distinct implementation identities required".into());}
        evaluation::start_evaluation(&json!({"program":candidate.program,"trainingRoots":all_roots,"cases":q["cases"]}))?;
    }
    if !ids.contains(&baseline){return Err("E_INPUT: retained baseline absent from competitors".into());}
    seal(&Comparison{schema:"asterion.control.implementation-comparison/1".into(),baseline,candidates,cases:q["cases"].clone(),
        evidence_digest:digest("control.engineering.comparison-evidence",&q["cases"])?,
        candidate_index:0,pending:None,results:vec![],native_steps:0,revision:0})
}
fn summary(s:&Comparison)->Result<Value,String>{
    let base=s.results.iter().find(|r|r["id"]==s.baseline);
    let Some(base)=base else{return Ok(json!({"available":false,"reason":"baseline-not-yet-evaluated"}));};
    let baseline_rows=base["evaluation"]["results"].as_array().ok_or("E_INVARIANT: comparison baseline cases")?;
    let base_cost=base["evaluation"]["receipt"]["nativeStepsTotal"].as_u64().unwrap_or(u64::MAX);
    let mut alternatives=vec![];
    for result in &s.results{
        let rows=result["evaluation"]["results"].as_array().ok_or("E_INVARIANT: comparison result cases")?;
        if rows.len()!=baseline_rows.len(){return Err("E_INVARIANT: comparison denominator changed".into());}
        let mut regressions=vec![];let mut improvements=vec![];let mut remaining=vec![];let mut retention=true;
        for (old,new) in baseline_rows.iter().zip(rows){
            if old["observation"]!=new["observation"]||old["sourceRoot"]!=new["sourceRoot"]||old["partition"]!=new["partition"]{
                return Err("E_INVARIANT: comparison case identity changed".into());
            }
            let passed=new["passed"]==true;
            if old["passed"]==true&&!passed{regressions.push(new["observation"].clone());}
            if old["passed"]!=true&&passed{improvements.push(new["observation"].clone());}
            if !passed{remaining.push(new["observation"].clone());if new["partition"]=="retention"{retention=false;}}
        }
        let cost=result["evaluation"]["receipt"]["nativeStepsTotal"].as_u64().unwrap_or(u64::MAX);
        let eligible=result["id"]!=s.baseline&&regressions.is_empty()&&retention&&(!improvements.is_empty()||cost<base_cost);
        alternatives.push(json!({"id":result["id"],"programDigest":result["evaluation"]["programDigest"],
            "observedImprovements":improvements,"observedRegressions":regressions,"remainingFailures":remaining,
            "retentionPassed":retention,"nativeSteps":cost,"baselineNativeSteps":base_cost,
            "eligibleForIndependentPromotionReview":eligible,"allRequiredCasesPassed":result["evaluation"]["passed"],
            "measuredScope":"exact declared cases and native VM transition cost; no wall-clock or device claim",
            "origin":result["origin"],"nativeDiscoveryAuthenticated":false}));
    }
    let selected=alternatives.iter().filter(|a|a["eligibleForIndependentPromotionReview"]==true).min_by_key(|a|(
        a["remainingFailures"].as_array().map_or(usize::MAX,Vec::len),a["nativeSteps"].as_u64().unwrap_or(u64::MAX),
        a["id"].as_str().unwrap_or("").to_owned())).map(|a|a["id"].clone());
    Ok(json!({"available":true,"baseline":s.baseline,"alternatives":alternatives,"recommendedForReview":selected,
        "recommendationComplete":s.candidate_index==s.candidates.len(),"activationAuthorized":false,
        "requires":"authenticated evaluator/evidence/origin, authority, compatibility and rollback before any promotion",
        "autonomousSelfImprovementDemonstrated":false}))
}
pub(crate) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let initial;if let Some(cp)=q.get("checkpoint"){initial=cp.clone();}else{initial=start(q)?;}
    let mut s=open(&initial)?;let grant=q.get("grant").cloned().unwrap_or(json!({}));
    let turns=grant["candidateTurns"].as_u64().unwrap_or(4);
    let steps=grant["steps"].as_u64().unwrap_or(4096);
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    if turns==0||steps==0||memory==0{return Err("E_RESOURCE: positive renewable comparison grant".into());}
    let before=s.native_steps;let mut blocker=Value::Null;
    for _ in 0..turns{
        if s.candidate_index==s.candidates.len(){break;}
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
        let used=s.native_steps-before;if used>=steps{blocker=json!({"kind":"renewable-step-grant"});break;}
        let reserved=resident_bytes(&encode(&s)?)?.saturating_mul(2);
        if reserved>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":reserved.saturating_add(1)});break;}
        let candidate=&s.candidates[s.candidate_index];
        if s.pending.is_none(){s.pending=Some(evaluation::start_evaluation(&json!({"program":candidate.program,"trainingRoots":candidate.training_roots,"cases":s.cases}))?);}
        // One evaluator turn bounds VM execution even for older evaluators
        // whose `steps` measured outer turns rather than VM transitions.
        let mut local=grant.clone();local["steps"]=json!(1);local["executionSteps"]=json!((steps-used).min(grant["executionSteps"].as_u64().unwrap_or(512)));
        local["memoryBytes"]=json!(memory-reserved);
        let result=evaluation::resume_evaluation(s.pending.as_ref().unwrap(),&local,cancel)?;
        s.native_steps=s.native_steps.checked_add(result["receipt"]["nativeStepsThisGrant"].as_u64().ok_or("E_INVARIANT: comparator work receipt")?).ok_or("E_RESOURCE: comparison work counter")?;
        s.pending=Some(result["checkpoint"].clone());
        if result["complete"]==true{
            let mut retained=result;retained.as_object_mut().unwrap().remove("checkpoint");
            s.results.push(json!({"id":candidate.id,"origin":candidate.origin,"evaluation":retained}));
            s.candidate_index+=1;s.pending=None;
        }else{
            blocker=result["blocker"].clone();
            for key in ["minimumMemoryBytes","requestedMemoryBytes"]{if let Some(n)=blocker[key].as_u64(){blocker[key]=json!(n.saturating_add(reserved));}}
            if !blocker.is_null(){break;}
        }
    }
    s.revision=s.revision.checked_add(1).ok_or("E_RESOURCE: comparison revision")?;
    let complete=s.candidate_index==s.candidates.len();let assessment=summary(&s)?;
    Ok(json!({"state":if complete{"compared"}else{"suspended"},"complete":complete,"objectiveComplete":false,
        "assessment":assessment,"results":s.results,"checkpoint":seal(&s)?,"blocker":blocker,
        "receipt":{"nativeStepsThisGrant":s.native_steps-before,"nativeStepsTotal":s.native_steps,"implementationsCompleted":s.candidate_index,
            "implementationsRequired":s.candidates.len(),"evidenceDigest":s.evidence_digest,"revision":s.revision},
        "independentQualification":false,"activationAuthorized":false,"publicationAuthorized":false}))
}
