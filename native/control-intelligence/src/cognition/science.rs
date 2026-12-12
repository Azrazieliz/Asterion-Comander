//! Active investigation over executable hypotheses and actual measurements.
//! Predictions never become observations. Model fit does not qualify competence.
use super::continuation;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeSet, sync::atomic::{AtomicBool, Ordering}};

const SCHEMA:&str="asterion.control.investigation/1";
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct Hypothesis{
    pub id:String, pub program:Value, pub source_roots:Vec<String>,
    #[serde(default="one")]pub prior:f64,
}
fn one()->f64{1.0}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct Measurement{
    pub id:String, pub source_root:String, pub input:Value, pub value:f64,
    pub standard_deviation:f64, pub kind:String,
    #[serde(default)]pub intervention:Option<Value>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct Experiment{
    pub id:String, pub input:Value, pub standard_deviation:f64,
    #[serde(default)]pub intervention:Option<Value>,
    #[serde(default)]pub authorized_capability:Option<Value>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Investigation{
    schema:String, hypotheses:Vec<Hypothesis>, measurements:Vec<Measurement>, experiments:Vec<Experiment>,
    log_scores:Vec<f64>, failed_models:Vec<Option<String>>, posterior:Vec<f64>,
    measurement_index:usize, hypothesis_index:usize, experiment_index:usize,
    predictions:Vec<Vec<Option<f64>>>, observed_predictions:Vec<Vec<Option<f64>>>,
    phase:String, pending:Option<Value>, revision:u64, model_runs:u64, vm_steps:u64, evidence_generation:u64,
}
fn encode<T:Serialize>(v:&T)->Result<Value,String>{serde_json::to_value(v).map_err(|e|e.to_string())}
fn digest(v:&Value)->Result<String,String>{asterion_store::operative::digest("control.scientific-investigation",v).map_err(|e|e.to_string())}
fn seal(s:&Investigation)->Result<Value,String>{let v=encode(s)?;Ok(json!({"state":v,"digest":digest(&v)?}))}
fn open(cp:&Value)->Result<Investigation,String>{
    if cp["digest"]!=digest(&cp["state"])?{return Err("E_INTEGRITY: investigation continuation".into());}
    let s:Investigation=serde_json::from_value(cp["state"].clone()).map_err(|e|format!("E_TYPE: investigation continuation: {e}"))?;
    if s.schema!=SCHEMA||s.log_scores.len()!=s.hypotheses.len()||s.posterior.len()!=s.hypotheses.len()||s.failed_models.len()!=s.hypotheses.len(){return Err("E_REVISION: investigation schema or model identities".into());}
    Ok(s)
}
fn positive(value:f64,name:&str)->Result<(),String>{if value.is_finite()&&value>0.0{Ok(())}else{Err(format!("E_TYPE: positive finite {name}"))}}
fn validate_measurements(rows:&[Measurement],models:&[Hypothesis])->Result<(),String>{
    let mut ids=BTreeSet::new();let mut roots=BTreeSet::new();
    let construction:BTreeSet<_>=models.iter().flat_map(|m|m.source_roots.iter()).collect();
    for row in rows{
        if row.id.is_empty()||row.source_root.is_empty()||!ids.insert(&row.id)||!roots.insert(&row.source_root){return Err("E_EVIDENCE: unique source-independent measurements required; correlated samples must be aggregated with their uncertainty".into());}
        if construction.contains(&row.source_root){return Err("E_EVIDENCE: model construction and assessment sources overlap".into());}
        if !row.value.is_finite(){return Err("E_TYPE: finite actual measurement".into());}
        positive(row.standard_deviation,"measurement standard deviation")?;
        if !matches!(row.kind.as_str(),"observation"|"intervention")||(row.kind=="intervention"&&row.intervention.is_none()){return Err("E_EVIDENCE: observation/intervention provenance required".into());}
    }Ok(())
}
fn validate_experiments(rows:&[Experiment])->Result<(),String>{
    let mut ids=BTreeSet::new();for row in rows{if row.id.is_empty()||!ids.insert(&row.id){return Err("E_TYPE: distinct experimental alternatives".into());}positive(row.standard_deviation,"experimental measurement uncertainty")?;}Ok(())
}
fn normalized(log_scores:&[f64],failures:&[Option<String>])->Vec<f64>{
    let maximum=log_scores.iter().enumerate().filter(|(i,_)|failures[*i].is_none()).map(|(_,x)|*x).fold(f64::NEG_INFINITY,f64::max);
    if !maximum.is_finite(){return vec![0.0;log_scores.len()];}
    let weights:Vec<_>=log_scores.iter().enumerate().map(|(i,x)|if failures[i].is_none(){(*x-maximum).exp()}else{0.0}).collect();
    let total:f64=weights.iter().sum();weights.into_iter().map(|w|w/total).collect()
}
fn entropy(p:&[f64])->f64{p.iter().filter(|p|**p>0.0).map(|p|-p*p.ln()).sum()}
pub fn start(q:&Value)->Result<Value,String>{
    let models:Vec<Hypothesis>=serde_json::from_value(q["hypotheses"].clone()).map_err(|e|format!("E_TYPE: executable hypotheses: {e}"))?;
    if models.is_empty(){return Err("E_GAP: no executable hypotheses have been acquired".into());}
    let mut ids=BTreeSet::new();for m in &models{
        if m.id.is_empty()||!ids.insert(&m.id)||m.source_roots.is_empty()||m.source_roots.iter().any(|r|r.is_empty()){return Err("E_EVIDENCE: distinct models with original source lineage required".into());}
        positive(m.prior,"hypothesis prior")?;continuation::start(&m.program,&Value::Null)?;
    }
    let measurements:Vec<Measurement>=serde_json::from_value(q.get("measurements").cloned().unwrap_or(json!([]))).map_err(|e|e.to_string())?;
    let experiments:Vec<Experiment>=serde_json::from_value(q.get("experiments").cloned().unwrap_or(json!([]))).map_err(|e|e.to_string())?;
    validate_measurements(&measurements,&models)?;validate_experiments(&experiments)?;
    let n=models.len();let scores:Vec<_>=models.iter().map(|m|m.prior.ln()).collect();let failures=vec![None;n];let posterior=normalized(&scores,&failures);
    let s=Investigation{schema:SCHEMA.into(),hypotheses:models,predictions:vec![vec![None;n];experiments.len()],
        observed_predictions:vec![vec![None;n];measurements.len()],measurements,experiments,log_scores:scores,failed_models:failures,
        posterior,measurement_index:0,hypothesis_index:0,experiment_index:0,phase:"measurements".into(),pending:None,revision:0,model_runs:0,vm_steps:0,evidence_generation:0};
    Ok(json!({"state":"suspended","checkpoint":seal(&s)?,"objectiveComplete":false}))
}
/// Approximate expected posterior entropy under explicit Gaussian error.
/// Three-point quadrature is a stated model assumption, not a causal proof.
fn information_gain(p:&[f64],predictions:&[Option<f64>],sigma:f64)->Option<f64>{
    if predictions.iter().zip(p).any(|(x,w)|*w>0.0&&x.is_none()){return None;}
    let before=entropy(p);let mut after=0.0;
    for (i,weight)in p.iter().enumerate(){if *weight==0.0{continue;}let prediction=predictions[i]?;
        for(z,mass)in [(-3.0f64.sqrt(),1.0/6.0),(0.0,2.0/3.0),(3.0f64.sqrt(),1.0/6.0)]{
            let y=prediction+sigma*z;let scores:Vec<_>=p.iter().enumerate().map(|(j,w)|if *w==0.0{f64::NEG_INFINITY}else{w.ln()-0.5*((y-predictions[j].unwrap_or(y))/sigma).powi(2)}).collect();
            after+=weight*mass*entropy(&normalized(&scores,&vec![None;scores.len()]));
        }
    }Some((before-after).max(0.0))
}
fn report(s:&Investigation)->Value{
    let post:Vec<_>=s.hypotheses.iter().enumerate().map(|(i,h)|json!({"hypothesis":h.id,"probability":s.posterior[i],"logEvidenceScore":s.log_scores[i],"invalidProgram":s.failed_models[i],"sourceRoots":h.source_roots})).collect();
    let experiments:Vec<_>=s.experiments.iter().enumerate().map(|(i,e)|json!({"experiment":e.id,"input":e.input,
        "informationGainNats":information_gain(&s.posterior,&s.predictions[i],e.standard_deviation),"predictions":s.predictions[i],
        "standardDeviation":e.standard_deviation,"intervention":e.intervention,"authorizedCapability":e.authorized_capability,"state":"proposal-only","executed":false})).collect();
    let selected=experiments.iter().filter_map(|e|e["informationGainNats"].as_f64().filter(|x|*x>0.0).map(|x|(x,e))).max_by(|a,b|a.0.total_cmp(&b.0)).map(|(_,e)|e.clone());
    let viable=s.posterior.iter().filter(|p|**p>0.0).count();
    json!({"posterior":post,"entropyNats":entropy(&s.posterior),"nextExperiment":selected,"alternatives":experiments,
        "measurementsProcessed":s.measurement_index,"observedPredictions":s.observed_predictions,"evidenceGeneration":s.evidence_generation,"viableHypotheses":viable,
        "establishedScope":"predictive model comparison conditioned on supplied models and independent measurements",
        "noiseAssumption":"independent Gaussian measurement errors with supplied positive standard deviations",
        "experimentCriterion":"approximate expected posterior entropy reduction by three-point quadrature",
        "causalClaim":false,"generalScientificCompetenceQualified":false,"modelFitIsIndependentQualification":false,
        "missingCompetence":if viable==0{json!(["construct additional valid executable explanations"])}else{json!([])}})
}
pub fn resume(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut s=open(&q["checkpoint"])?;let grant=q.get("grant").cloned().unwrap_or(json!({}));
    let turns=grant.get("modelTurns").map(|v|v.as_u64().ok_or("E_TYPE: model turn grant")).transpose()?.unwrap_or(8);
    if turns==0{return Err("E_RESOURCE: positive renewable model turn grant".into());}
    let before=s.model_runs;let before_steps=s.vm_steps;let mut suspended_reason=Value::Null;
    for _ in 0..turns{
        if cancel.load(Ordering::Acquire){suspended_reason=json!({"kind":"interrupted"});break;}
        if s.phase=="assessed"{break;}
        if s.phase=="measurements" && s.measurement_index==s.measurements.len(){s.posterior=normalized(&s.log_scores,&s.failed_models);s.phase="experiments".into();s.hypothesis_index=0;}
        if s.phase=="experiments" && s.experiment_index==s.experiments.len(){s.phase="assessed".into();break;}
        let h=s.hypothesis_index;if h>=s.hypotheses.len(){return Err("E_CONTINUATION: hypothesis cursor".into());}
        let observed=s.phase=="measurements";
        if !observed && s.posterior[h]==0.0{s.hypothesis_index+=1;}
        else{
            let input=if observed{&s.measurements[s.measurement_index].input}else{&s.experiments[s.experiment_index].input};
            if s.pending.is_none(){s.pending=Some(continuation::start(&s.hypotheses[h].program,input)?);}
            let run=continuation::resume(s.pending.as_ref().unwrap(),&grant,cancel)?;
            s.vm_steps=s.vm_steps.checked_add(run["receipt"]["stepsThisGrant"].as_u64().unwrap_or(0)).ok_or("E_RESOURCE: experiment progress counter")?;
            s.pending=Some(run["checkpoint"].clone());
            if run["state"]=="suspended"{suspended_reason=run["blocker"].clone();break;}
            if run["state"]=="blocked"{
                // Missing execution competence is not counterevidence against
                // the scientific hypothesis. Preserve this exact execution.
                suspended_reason=json!({"kind":"missing-model-execution-competence","hypothesis":s.hypotheses[h].id,"detail":run["blocker"]});break;
            }
            let prediction=run["result"].as_f64().filter(|x|x.is_finite());
            if let Some(prediction)=prediction{
                if observed{
                    let row=&s.measurements[s.measurement_index];let z=(row.value-prediction)/row.standard_deviation;
                    let contribution=-0.5*z*z-row.standard_deviation.ln();
                    if !contribution.is_finite()||!(s.log_scores[h]+contribution).is_finite(){suspended_reason=json!({"kind":"numerical-range","hypothesis":s.hypotheses[h].id});break;}
                    s.log_scores[h]+=contribution;s.observed_predictions[s.measurement_index][h]=Some(prediction);
                }else{s.predictions[s.experiment_index][h]=Some(prediction);}
            }else{s.failed_models[h]=Some("model does not produce a finite scalar in this measurement contract".into());}
            s.pending=None;s.model_runs=s.model_runs.checked_add(1).ok_or("E_RESOURCE: exact experiment count")?;s.hypothesis_index+=1;
        }
        if s.hypothesis_index==s.hypotheses.len(){s.hypothesis_index=0;if observed{s.measurement_index+=1;s.posterior=normalized(&s.log_scores,&s.failed_models);}else{s.experiment_index+=1;}}
    }
    s.revision=s.revision.checked_add(1).ok_or("E_RESOURCE: exact investigation revision")?;
    let assessed=s.phase=="assessed";
    Ok(json!({"state":if assessed{"awaiting-evidence"}else{"suspended"},"objectiveComplete":false,
        "computationComplete":assessed,"checkpoint":seal(&s)?,"assessment":report(&s),"blocker":suspended_reason,
        "receipt":{"modelRunsThisGrant":s.model_runs-before,"totalModelRuns":s.model_runs,
            "vmStepsThisGrant":s.vm_steps-before_steps,"totalVmSteps":s.vm_steps,"revision":s.revision,
            "externallyObservedMeasurements":s.measurements.len(),"predictionsAreObservations":false}}))
}
pub fn extend(q:&Value)->Result<Value,String>{
    let mut s=open(&q["checkpoint"])?;
    if s.phase!="assessed"{return Err("E_CONFLICT: finish or retain the current assessment before adding evidence".into());}
    let incoming:Vec<Measurement>=serde_json::from_value(q["measurements"].clone()).map_err(|e|e.to_string())?;
    if incoming.is_empty(){return Err("E_EVIDENCE: new independently measured evidence required".into());}
    let old=s.measurements.len();s.measurements.extend(incoming);validate_measurements(&s.measurements,&s.hypotheses)?;
    s.observed_predictions.resize(s.measurements.len(),vec![None;s.hypotheses.len()]);s.measurement_index=old;
    if let Some(v)=q.get("experiments"){s.experiments=serde_json::from_value(v.clone()).map_err(|e|e.to_string())?;validate_experiments(&s.experiments)?;}
    s.predictions=vec![vec![None;s.hypotheses.len()];s.experiments.len()];s.experiment_index=0;s.hypothesis_index=0;s.phase="measurements".into();
    s.evidence_generation=s.evidence_generation.checked_add(1).ok_or("E_RESOURCE: exact evidence generation")?;
    Ok(json!({"state":"suspended","checkpoint":seal(&s)?,"previousMeasurementsRetained":old,"objectiveComplete":false}))
}
pub fn execute_cancelable(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    match q["operation"].as_str().unwrap_or(""){
        "cognition.science.start"=>start(q),"cognition.science.resume"=>resume(q,cancel),"cognition.science.extend"=>extend(q),
        "cognition.science.inspect"=>Ok(report(&open(&q["checkpoint"])?)),
        _=>Err("E_UNSUPPORTED: native scientific investigation".into()),
    }
}

#[cfg(test)]mod tests{
    use super::*;
    fn model(id:&str,body:Value)->Value{json!({"id":id,"sourceRoots":[format!("model-source:{id}")],"program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":body}})}
    fn assess(mut cp:Value)->Value{let c=AtomicBool::new(false);loop{let r=resume(&json!({"checkpoint":cp,"grant":{"modelTurns":2,"steps":2}}),&c).unwrap();if r["computationComplete"]==true{return r;}assert!(r["blocker"].is_null()||r["blocker"]["kind"]=="renewable-step-grant","{r}");cp=r["checkpoint"].clone();}}
    #[test]fn experiment_discriminates_and_new_evidence_updates_without_replaying_old_measurements(){
        let x=json!({"op":"input","path":"/x"});
        let h=vec![model("proportional",x.clone()),model("quadratic",json!({"op":"arithmetic","operator":"mul","args":[x.clone(),x]}))];
        let first=start(&json!({"hypotheses":h,"measurements":[{"id":"m1","sourceRoot":"sensor:1","input":{"x":1},"value":1.0,"standardDeviation":0.1,"kind":"observation"}],
            "experiments":[{"id":"uninformative","input":{"x":0},"standardDeviation":0.1},{"id":"discriminating","input":{"x":3},"standardDeviation":0.1}]})).unwrap();
        let result=assess(first["checkpoint"].clone());assert_eq!(result["assessment"]["nextExperiment"]["experiment"],"discriminating");
        let updated=extend(&json!({"checkpoint":result["checkpoint"],"measurements":[{"id":"m2","sourceRoot":"sensor:2","input":{"x":3},"value":9.0,"standardDeviation":0.1,"kind":"intervention","intervention":{"set":"x","value":3}}],"experiments":[]})).unwrap();
        let final_result=assess(updated["checkpoint"].clone());assert!(final_result["assessment"]["posterior"][1]["probability"].as_f64().unwrap()>0.999);
        assert_eq!(final_result["receipt"]["totalModelRuns"],8);assert_eq!(final_result["objectiveComplete"],false);assert_eq!(final_result["assessment"]["causalClaim"],false);
    }
    #[test]fn construction_evidence_cannot_masquerade_as_independent_measurements(){
        let h=model("m",json!({"op":"input"}));
        let m=json!({"id":"a","sourceRoot":"model-source:m","input":1,"value":1.0,"standardDeviation":0.2,"kind":"observation"});
        assert!(start(&json!({"hypotheses":[h],"measurements":[m]})).is_err());
        assert!(start(&json!({"hypotheses":[],"measurements":[]})).is_err());
    }
}
