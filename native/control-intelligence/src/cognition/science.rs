//! Active investigation over executable hypotheses and actual measurements.
//! Predictions never become observations. Model fit does not qualify competence.
use super::continuation;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet}, sync::atomic::{AtomicBool, Ordering}};

const SCHEMA:&str="asterion.control.investigation/2";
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
    #[serde(default)] cached_predictions_reused:u64,
}
fn encode<T:Serialize>(v:&T)->Result<Value,String>{serde_json::to_value(v).map_err(|e|e.to_string())}
fn digest(v:&Value)->Result<String,String>{asterion_store::operative::digest("control.scientific-investigation",v).map_err(|e|e.to_string())}
fn seal(s:&Investigation)->Result<Value,String>{let v=encode(s)?;Ok(json!({"state":v,"digest":digest(&v)?}))}
fn open(cp:&Value)->Result<Investigation,String>{
    if cp["digest"]!=digest(&cp["state"])?{return Err("E_INTEGRITY: investigation continuation".into());}
    let mut s:Investigation=serde_json::from_value(cp["state"].clone()).map_err(|e|format!("E_TYPE: investigation continuation: {e}"))?;
    // Earlier states that retained every hypothesis are exactly migratable.
    // A previous execution failure must never become scientific counterevidence.
    if s.schema=="asterion.control.investigation/1" && s.failed_models.iter().all(Option::is_none){s.schema=SCHEMA.into();}
    let n=s.hypotheses.len();
    if s.schema!=SCHEMA||n==0||s.log_scores.len()!=n||s.posterior.len()!=n||s.failed_models.len()!=n||s.failed_models.iter().any(Option::is_some)
        ||s.log_scores.iter().chain(&s.posterior).any(|x|!x.is_finite())||s.posterior.iter().any(|x|*x<0.0)
        ||s.measurement_index>s.measurements.len()||s.experiment_index>s.experiments.len()||s.hypothesis_index>=n
        ||s.predictions.len()>s.experiments.len()||s.observed_predictions.len()>s.measurements.len()
        ||s.predictions.iter().chain(&s.observed_predictions).any(|row|row.len()!=n)
        ||!matches!(s.phase.as_str(),"measurements"|"experiments"|"assessed"){
        return Err("E_REVISION: investigation schema, cursors or invalid prior model exclusion; retain original evidence and restart unsupported v1 exclusions".into());}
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
    let s=Investigation{schema:SCHEMA.into(),hypotheses:models,predictions:vec![],
        observed_predictions:vec![],measurements,experiments,log_scores:scores,failed_models:failures,
        posterior,measurement_index:0,hypothesis_index:0,experiment_index:0,phase:"measurements".into(),pending:None,revision:0,model_runs:0,vm_steps:0,evidence_generation:0,cached_predictions_reused:0};
    Ok(json!({"state":"suspended","checkpoint":seal(&s)?,"objectiveComplete":false}))
}
/// Approximate expected posterior entropy under explicit Gaussian error.
/// Three-point quadrature is a stated model assumption, not a causal proof.
fn information_gain(p:&[f64],predictions:&[Option<f64>],sigma:f64)->Option<f64>{
    if predictions.iter().zip(p).any(|(x,w)|*w>0.0&&x.is_none()){return None;}
    let before=entropy(p);let mut after=0.0;
    for (i,weight)in p.iter().enumerate(){if *weight==0.0{continue;}let prediction=predictions[i]?;
        for(z,mass)in [(-3.0f64.sqrt(),1.0/6.0),(0.0,2.0/3.0),(3.0f64.sqrt(),1.0/6.0)]{
            let y=prediction+sigma*z;if !y.is_finite(){return None;}
            let scores:Vec<_>=p.iter().enumerate().map(|(j,w)|if *w==0.0{f64::NEG_INFINITY}else{w.ln()-0.5*((y-predictions[j].unwrap_or(y))/sigma).powi(2)}).collect();
            if !scores.iter().any(|x|x.is_finite()){return None;}
            after+=weight*mass*entropy(&normalized(&scores,&vec![None;scores.len()]));
        }
    }Some((before-after).max(0.0))
}
fn report(s:&Investigation)->Value{
    let post:Vec<_>=s.hypotheses.iter().enumerate().map(|(i,h)|json!({"hypothesis":h.id,"probability":s.posterior[i],"logEvidenceScore":s.log_scores[i],"invalidProgram":s.failed_models[i],"sourceRoots":h.source_roots})).collect();
    let experiments:Vec<_>=s.experiments.iter().enumerate().map(|(i,e)|json!({"experiment":e.id,"input":e.input,
        "informationGainNats":s.predictions.get(i).and_then(|row|information_gain(&s.posterior,row,e.standard_deviation)),"predictions":s.predictions.get(i),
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
fn value_bytes(v:&Value)->u64{
    match v{
        Value::String(s)=>64u64.saturating_add(s.len()as u64),
        Value::Array(a)=>a.iter().fold(64u64.saturating_add(a.capacity()as u64*64),|n,v|n.saturating_add(value_bytes(v))),
        Value::Object(o)=>o.iter().fold(128u64,|n,(k,v)|n.saturating_add(128+k.len()as u64).saturating_add(value_bytes(v))),
        _=>64,
    }
}
fn retained_bytes(s:&Investigation)->u64{
    let models=s.hypotheses.iter().fold(0u64,|n,h|n.saturating_add(256+h.id.len()as u64)
        .saturating_add(value_bytes(&h.program)).saturating_add(h.source_roots.iter().map(|r|64+r.len()as u64).sum::<u64>()));
    let observations=s.measurements.iter().fold(0u64,|n,m|n.saturating_add(256+(m.id.len()+m.source_root.len()+m.kind.len())as u64)
        .saturating_add(value_bytes(&m.input)).saturating_add(m.intervention.as_ref().map(value_bytes).unwrap_or(0)));
    let experiments=s.experiments.iter().fold(0u64,|n,e|n.saturating_add(256+e.id.len()as u64).saturating_add(value_bytes(&e.input))
        .saturating_add(e.intervention.as_ref().map(value_bytes).unwrap_or(0)).saturating_add(e.authorized_capability.as_ref().map(value_bytes).unwrap_or(0)));
    let rows=s.predictions.iter().chain(&s.observed_predictions).fold(0u64,|n,row|n.saturating_add(64+row.capacity()as u64*32));
    2048u64.saturating_add(models).saturating_add(observations).saturating_add(experiments).saturating_add(rows)
        .saturating_add(s.hypotheses.len()as u64*64).saturating_add(s.pending.as_ref().map(value_bytes).unwrap_or(0))
}
pub fn resume(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut s=open(&q["checkpoint"])?;let grant=q.get("grant").cloned().unwrap_or(json!({}));
    if !grant.is_object(){return Err("E_TYPE: investigation grant object".into());}
    let turns=grant.get("modelTurns").map(|v|v.as_u64().ok_or("E_TYPE: model turn grant")).transpose()?.unwrap_or(8);
    let steps=grant.get("steps").map(|v|v.as_u64().ok_or("E_TYPE: investigation step grant")).transpose()?.unwrap_or(4096);
    let memory=grant.get("memoryBytes").map(|v|v.as_u64().ok_or("E_TYPE: investigation memory grant")).transpose()?.unwrap_or(64<<20);
    if turns==0||steps==0||memory==0{return Err("E_RESOURCE: positive renewable investigation grants".into());}
    let before=s.model_runs;let before_steps=s.vm_steps;let before_cached=s.cached_predictions_reused;let mut suspended_reason=Value::Null;let mut blocked=false;
    for _ in 0..turns{
        if cancel.load(Ordering::Acquire){suspended_reason=json!({"kind":"interrupted"});break;}
        if s.phase=="assessed"{break;}
        if s.phase=="measurements" && s.measurement_index==s.measurements.len(){s.posterior=normalized(&s.log_scores,&s.failed_models);s.phase="experiments".into();s.hypothesis_index=0;}
        if s.phase=="experiments" && s.experiment_index==s.experiments.len(){s.phase="assessed".into();break;}
        let h=s.hypothesis_index;if h>=s.hypotheses.len(){return Err("E_CONTINUATION: hypothesis cursor".into());}
        let observed=s.phase=="measurements";
        let used=s.vm_steps-before_steps;
        if used>=steps{suspended_reason=json!({"kind":"renewable-step-grant"});break;}
        // Allocate only the active result row. The original measurements and
        // hypotheses are retained once, rather than an eager M by H matrix.
        let row_index=if observed{s.measurement_index}else{s.experiment_index};
        let row_count=if observed{s.observed_predictions.len()}else{s.predictions.len()};
        let new_row=if row_index==row_count{64+s.hypotheses.len()as u64*32}else{0};
        if row_index>row_count{return Err("E_CONTINUATION: investigation result row cursor".into());}
        let reserve=retained_bytes(&s).saturating_add(new_row).saturating_mul(4);
        if reserve>=memory{suspended_reason=json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(1),"scope":"investigation retained state"});break;}
        if new_row>0{if observed{s.observed_predictions.push(vec![None;s.hypotheses.len()]);}else{s.predictions.push(vec![None;s.hypotheses.len()]);}}
        // A reused prediction is tied to exact program and input bytes by
        // revise(). Corrections change likelihoods, not an already executed
        // program's output. No observation label is ever a program input.
        let cached=if observed{s.observed_predictions[row_index][h]}else{s.predictions[row_index][h]};
        if let Some(prediction)=cached {
            if observed {
                let row=&s.measurements[row_index];let z=(row.value-prediction)/row.standard_deviation;
                let contribution=-0.5*z*z-row.standard_deviation.ln();
                if !contribution.is_finite()||!(s.log_scores[h]+contribution).is_finite(){blocked=true;suspended_reason=json!({"kind":"numerical-range","hypothesis":s.hypotheses[h].id});break;}
                s.log_scores[h]+=contribution;
            }
            s.cached_predictions_reused=s.cached_predictions_reused.checked_add(1).ok_or("E_RESOURCE: cached prediction count")?;
            s.hypothesis_index+=1;
        }
        else if !observed && s.posterior[h]==0.0{s.hypothesis_index+=1;}
        else{
            let input=if observed{&s.measurements[s.measurement_index].input}else{&s.experiments[s.experiment_index].input};
            if s.pending.is_none(){s.pending=Some(continuation::start(&s.hypotheses[h].program,input)?);}
            let reserve=retained_bytes(&s).saturating_mul(4);
            if reserve>=memory{suspended_reason=json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(1),"scope":"investigation and pending execution"});break;}
            let mut execution_grant=grant.clone();execution_grant["steps"]=json!(steps-used);execution_grant["memoryBytes"]=json!(memory-reserve);
            let run=continuation::resume(s.pending.as_ref().unwrap(),&execution_grant,cancel)?;
            s.vm_steps=s.vm_steps.checked_add(run["receipt"]["stepsThisGrant"].as_u64().unwrap_or(0)).ok_or("E_RESOURCE: experiment progress counter")?;
            s.pending=Some(run["checkpoint"].clone());
            if run["state"]=="suspended"{
                suspended_reason=run["blocker"].clone();
                if let Some(minimum)=suspended_reason["minimumMemoryBytes"].as_u64(){suspended_reason["minimumMemoryBytes"]=json!(minimum.saturating_add(reserve));}
                break;
            }
            if run["state"]=="blocked"{
                // Missing execution competence is not counterevidence against
                // the scientific hypothesis. Preserve this exact execution.
                blocked=true;suspended_reason=json!({"kind":"missing-model-execution-competence","hypothesis":s.hypotheses[h].id,"detail":run["blocker"]});break;
            }
            let prediction=run["result"].as_f64().filter(|x|x.is_finite());
            if let Some(prediction)=prediction{
                if observed{
                    let row=&s.measurements[s.measurement_index];let z=(row.value-prediction)/row.standard_deviation;
                    let contribution=-0.5*z*z-row.standard_deviation.ln();
                    if !contribution.is_finite()||!(s.log_scores[h]+contribution).is_finite(){blocked=true;suspended_reason=json!({"kind":"numerical-range","hypothesis":s.hypotheses[h].id});break;}
                    s.log_scores[h]+=contribution;s.observed_predictions[s.measurement_index][h]=Some(prediction);
                }else{s.predictions[s.experiment_index][h]=Some(prediction);}
            }else{
                blocked=true;suspended_reason=json!({"kind":"missing-model-output-contract","hypothesis":s.hypotheses[h].id,
                    "required":"finite scalar prediction","actual":run["result"],"scientificCounterevidence":false});break;
            }
            s.pending=None;s.model_runs=s.model_runs.checked_add(1).ok_or("E_RESOURCE: exact experiment count")?;s.hypothesis_index+=1;
        }
        if s.hypothesis_index==s.hypotheses.len(){s.hypothesis_index=0;if observed{s.measurement_index+=1;s.posterior=normalized(&s.log_scores,&s.failed_models);}else{s.experiment_index+=1;}}
    }
    s.revision=s.revision.checked_add(1).ok_or("E_RESOURCE: exact investigation revision")?;
    let assessed=s.phase=="assessed";
    Ok(json!({"state":if assessed{"awaiting-evidence"}else if blocked{"blocked"}else{"suspended"},"objectiveComplete":false,
        "computationComplete":assessed,"checkpoint":seal(&s)?,"assessment":report(&s),"blocker":suspended_reason,
        "receipt":{"modelRunsThisGrant":s.model_runs-before,"totalModelRuns":s.model_runs,
            "cachedPredictionsReusedThisGrant":s.cached_predictions_reused-before_cached,"cachedPredictionsReusedTotal":s.cached_predictions_reused,
            "vmStepsThisGrant":s.vm_steps-before_steps,"totalVmSteps":s.vm_steps,"revision":s.revision,
            "vmStepsGranted":steps,"memoryGrantBytes":memory,"retainedBytesEstimate":retained_bytes(&s),
            "memoryAccounting":"conservative retained-state admission plus separate native VM grant; not allocator peak measurement",
            "externallyObservedMeasurements":s.measurements.len(),"predictionsAreObservations":false}}))
}
pub fn extend(q:&Value)->Result<Value,String>{
    let mut s=open(&q["checkpoint"])?;
    if s.phase!="assessed"{return Err("E_CONFLICT: finish or retain the current assessment before adding evidence".into());}
    let incoming:Vec<Measurement>=serde_json::from_value(q["measurements"].clone()).map_err(|e|e.to_string())?;
    if incoming.is_empty(){return Err("E_EVIDENCE: new independently measured evidence required".into());}
    let old=s.measurements.len();s.measurements.extend(incoming);validate_measurements(&s.measurements,&s.hypotheses)?;
    s.measurement_index=old;
    if let Some(v)=q.get("experiments"){s.experiments=serde_json::from_value(v.clone()).map_err(|e|e.to_string())?;validate_experiments(&s.experiments)?;}
    s.predictions.clear();s.experiment_index=0;s.hypothesis_index=0;s.phase="measurements".into();
    s.evidence_generation=s.evidence_generation.checked_add(1).ok_or("E_RESOURCE: exact evidence generation")?;
    Ok(json!({"state":"suspended","checkpoint":seal(&s)?,"previousMeasurementsRetained":old,"objectiveComplete":false}))
}

/// Revise an investigation after source retraction, a corrected measurement,
/// or acquisition of an additional explanation. Recompute the actual evidence
/// scores from retained independent measurements; never subtract rounded
/// posterior probabilities or make a failed execution negative evidence.
pub fn revise(q:&Value)->Result<Value,String>{
    let old=open(&q["checkpoint"])?;
    if old.phase!="assessed"||old.pending.is_some(){return Err("E_CONFLICT: finish or retain the active execution before revising scientific evidence".into());}
    let removed:BTreeSet<String>=serde_json::from_value(q.get("removeSources").cloned().unwrap_or(json!([]))).map_err(|e|format!("E_TYPE: scientific source retraction: {e}"))?;
    let corrections:Vec<Measurement>=serde_json::from_value(q.get("replaceMeasurements").cloned().unwrap_or(json!([]))).map_err(|e|e.to_string())?;
    let additions:Vec<Measurement>=serde_json::from_value(q.get("measurements").cloned().unwrap_or(json!([]))).map_err(|e|e.to_string())?;
    let models:Vec<Hypothesis>=serde_json::from_value(q.get("hypotheses").cloned().unwrap_or(json!([]))).map_err(|e|e.to_string())?;
    if removed.is_empty()&&corrections.is_empty()&&additions.is_empty()&&models.is_empty()&&q.get("experiments").is_none(){return Err("E_INPUT: an actual evidence, model or experiment revision is required".into());}
    let mut measurements:Vec<_>=old.measurements.iter().filter(|m|!removed.contains(&m.source_root)).cloned().collect();
    let mut corrected=BTreeSet::new();
    for row in corrections{
        if !corrected.insert(row.id.clone()){return Err("E_EVIDENCE: duplicate measurement correction".into());}
        let target=measurements.iter_mut().find(|m|m.id==row.id).ok_or("E_EVIDENCE: corrected measurement absent or retracted")?;
        *target=row;
    }
    measurements.extend(additions);
    let mut hypotheses:Vec<_>=old.hypotheses.iter().filter(|h|h.source_roots.iter().all(|r|!removed.contains(r))).cloned().collect();
    // IDs cannot silently change meaning. A revised mechanism is a distinct
    // hypothesis; both explanations remain available for independent evidence.
    for model in models{
        if hypotheses.iter().any(|h|h.id==model.id){return Err("E_REVISION: acquired hypothesis needs a new immutable identity".into());}
        hypotheses.push(model);
    }
    if measurements.iter().any(|m|removed.contains(&m.source_root))||hypotheses.iter().any(|h|h.source_roots.iter().any(|r|removed.contains(r))){return Err("E_SCOPE: retracted evidence cannot be reintroduced by the same revision".into());}
    if hypotheses.is_empty(){return Ok(json!({"state":"needs-reacquisition","checkpoint":null,"objectiveComplete":false,
        "reason":"all explanatory mechanisms lost source authority","retainedMeasurements":measurements,
        "activationAuthorized":false,"predictionsAreObservations":false}));}
    let experiments=q.get("experiments").cloned().unwrap_or(encode(&old.experiments)?);
    let fresh=start(&json!({"hypotheses":hypotheses,"measurements":measurements,"experiments":experiments}))?;
    let mut next=open(&fresh["checkpoint"])?;
    // Key by executable semantics AND actual input. Provenance is checked
    // separately by start(); IDs alone do not authenticate cached computation.
    let mut cache=BTreeMap::new();
    for (i,h) in old.hypotheses.iter().enumerate(){
        if h.source_roots.iter().any(|r|removed.contains(r)){continue;}
        for (row,predictions) in old.measurements.iter().zip(&old.observed_predictions){
            if removed.contains(&row.source_root){continue;}
            if let Some(value)=predictions[i]{cache.insert(digest(&json!({"program":h.program,"input":row.input}))?,value);}
        }
        for (row,predictions) in old.experiments.iter().zip(&old.predictions){
            if let Some(value)=predictions[i]{cache.insert(digest(&json!({"program":h.program,"input":row.input}))?,value);}
        }
    }
    let mut reusable=0usize;
    for row in &next.measurements{
        let values=next.hypotheses.iter().map(|h|Ok(cache.get(&digest(&json!({"program":h.program,"input":row.input}))?).copied())).collect::<Result<Vec<_>,String>>()?;
        reusable+=values.iter().filter(|v|v.is_some()).count();next.observed_predictions.push(values);
    }
    for row in &next.experiments{
        let values=next.hypotheses.iter().map(|h|Ok(cache.get(&digest(&json!({"program":h.program,"input":row.input}))?).copied())).collect::<Result<Vec<_>,String>>()?;
        reusable+=values.iter().filter(|v|v.is_some()).count();next.predictions.push(values);
    }
    next.evidence_generation=old.evidence_generation.checked_add(1).ok_or("E_RESOURCE: scientific evidence generation")?;
    next.revision=old.revision.checked_add(1).ok_or("E_RESOURCE: scientific revision")?;
    next.model_runs=old.model_runs;next.vm_steps=old.vm_steps;next.cached_predictions_reused=old.cached_predictions_reused;
    Ok(json!({"state":"suspended","checkpoint":seal(&next)?,"objectiveComplete":false,"predictionsAvailableForReuse":reusable,
        "scoreRevision":"recompute from retained measurements and priors","retractedSources":removed,
        "independentQualification":false,"activationAuthorized":false}))
}
pub fn execute_cancelable(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    match q["operation"].as_str().unwrap_or(""){
        "cognition.science.start"=>start(q),"cognition.science.resume"=>resume(q,cancel),"cognition.science.extend"=>extend(q),"cognition.science.revise"=>revise(q),
        "cognition.science.inspect"=>Ok(report(&open(&q["checkpoint"])?)),
        _=>Err("E_UNSUPPORTED: native scientific investigation".into()),
    }
}

#[cfg(test)]mod tests{
    use super::*;
    fn model(id:&str,body:Value)->Value{json!({"id":id,"sourceRoots":[format!("model-source:{id}")],"program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":body}})}
    fn assess(mut cp:Value)->Value{let c=AtomicBool::new(false);loop{let r=resume(&json!({"checkpoint":cp,"grant":{"modelTurns":2,"steps":2}}),&c).unwrap();assert!(r["receipt"]["vmStepsThisGrant"].as_u64().unwrap()<=2);if r["computationComplete"]==true{return r;}assert!(r["blocker"].is_null()||r["blocker"]["kind"]=="renewable-step-grant","{r}");cp=r["checkpoint"].clone();}}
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
    #[test]fn execution_and_scalar_contract_gaps_do_not_eliminate_scientific_hypotheses(){
        for body in [json!({"op":"const","value":{"not":"a scalar"}}),json!({"op":"unacquired-scientific-primitive"})]{
            let first=start(&json!({"hypotheses":[model("unknown-contract",body),model("scalar",json!({"op":"const","value":1}))],
                "measurements":[{"id":"m","sourceRoot":"sensor:m","input":null,"value":1.0,"standardDeviation":0.1,"kind":"observation"}]})).unwrap();
            let r=resume(&json!({"checkpoint":first["checkpoint"],"grant":{"modelTurns":10,"steps":100}}),&AtomicBool::new(false)).unwrap();
            assert_eq!(r["state"],"blocked");assert_eq!(r["objectiveComplete"],false);
            for h in r["assessment"]["posterior"].as_array().unwrap(){assert_eq!(h["probability"],0.5);assert!(h["invalidProgram"].is_null());}
            assert_eq!(r["receipt"]["totalModelRuns"],0);assert!(r["checkpoint"]["state"]["pending"].is_object());
        }
    }
    #[test]fn investigation_grants_are_shared_and_result_rows_are_lazy(){
        let models:Vec<_>=(0..20).map(|i|model(&format!("h{i}"),json!({"op":"const","value":1}))).collect();
        let rows:Vec<_>=(0..40).map(|i|json!({"id":format!("m{i}"),"sourceRoot":format!("sensor:{i}"),"input":null,"value":1.0,"standardDeviation":1.0,"kind":"observation"})).collect();
        let first=start(&json!({"hypotheses":models,"measurements":rows})).unwrap();
        assert_eq!(first["checkpoint"]["state"]["observedPredictions"],json!([]));
        let denied=resume(&json!({"checkpoint":first["checkpoint"],"grant":{"memoryBytes":1024}}),&AtomicBool::new(false)).unwrap();
        assert_eq!(denied["blocker"]["kind"],"memory");assert_eq!(denied["receipt"]["totalVmSteps"],0);
        assert_eq!(denied["checkpoint"]["state"]["observedPredictions"],json!([]));
        let r=resume(&json!({"checkpoint":denied["checkpoint"],"grant":{"steps":2,"modelTurns":20,"memoryBytes":4<<20}}),&AtomicBool::new(false)).unwrap();
        assert!(r["receipt"]["vmStepsThisGrant"].as_u64().unwrap()<=2);
        assert_eq!(r["checkpoint"]["state"]["observedPredictions"].as_array().unwrap().len(),1);
        assert!(r["receipt"]["totalModelRuns"].as_u64().unwrap()<20);
    }
    #[test]fn numerical_overflow_blocks_assessment_without_a_fabricated_posterior(){
        let first=start(&json!({"hypotheses":[model("large",json!({"op":"const","value":-1e300}))],
            "measurements":[{"id":"m","sourceRoot":"sensor:m","input":null,"value":1e300,"standardDeviation":1.0,"kind":"observation"}]})).unwrap();
        let r=resume(&json!({"checkpoint":first["checkpoint"]}),&AtomicBool::new(false)).unwrap();
        assert_eq!(r["state"],"blocked");assert_eq!(r["blocker"]["kind"],"numerical-range");
        assert_eq!(r["assessment"]["posterior"][0]["probability"],1.0);
        assert!(information_gain(&[0.5,0.5],&[Some(1.0),Some(2.0)],f64::MAX).is_none());
    }
    #[test]fn v1_states_migrate_only_when_no_program_failure_was_used_as_counterevidence(){
        let first=start(&json!({"hypotheses":[model("m",json!({"op":"const","value":1}))]})).unwrap();
        let mut old=open(&first["checkpoint"]).unwrap();old.schema="asterion.control.investigation/1".into();
        assert_eq!(open(&seal(&old).unwrap()).unwrap().schema,SCHEMA);
        old.failed_models[0]=Some("old scalar failure".into());assert!(open(&seal(&old).unwrap()).is_err());
    }
}
