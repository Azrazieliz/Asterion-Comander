//! Native candidate numerical computation. Pure scalar DAGs are an extensible
//! first differentiable family, not a second language interpreter or an
//! accepted intelligence. No sensor, tool, evaluator or activation authority.
mod blocks;
mod transfer;
pub(super) mod package;
use super::{digest, roots, validate_mechanism, execute_mechanism};
use crate::cognition::engineering::{encode, resident_bytes};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeSet, sync::atomic::{AtomicBool, Ordering}};

const MODEL: &str = "asterion.control.numerical-model/1";
const FIT: &str = "asterion.control.numerical-fit/1";
const COMPOSE: &str = "asterion.control.numerical-composition/1";
const MODEL_DOMAIN: &str = "control.development.numerical-model";
const FIT_DOMAIN: &str = "control.development.numerical-fit";
const COMPOSE_DOMAIN: &str = "control.development.numerical-composition";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Port { id: String, meaning: String, unit: String }
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(tag="kind", rename_all="snake_case", deny_unknown_fields)]
enum Op {
    Input { slot: usize }, Parameter { slot: usize }, Constant { value: f64 },
    Add { left: usize, right: usize }, Sub { left: usize, right: usize },
    Mul { left: usize, right: usize }, Tanh { input: usize }, Sin { input: usize },
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Node { id: String, operation: Op }
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Parameter { id: String, value: f64, trainable: bool, first: f64, second: f64, clock: u64 }
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Adam { learning_rate: f64, beta1: f64, beta2: f64, epsilon: f64 }
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Model {
    schema: String, input_ports: Vec<Port>, output_ports: Vec<Port>,
    nodes: Vec<Node>, outputs: Vec<usize>, parameters: Vec<Parameter>,
    optimizer: Adam, updates: u64, source_roots: BTreeSet<String>, predecessor: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Row { id: String, source_root: String, partition: String, input: Vec<f64>, target: Vec<f64> }
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Fit {
    schema: String, model: Model, initial_revision: String, initial_updates: u64,
    observations: Vec<Row>, selected_parameters: BTreeSet<String>,
    epochs: u64, epoch: u64, cursor: usize, last_loss: Option<f64>,
}
fn decode<T: serde::de::DeserializeOwned>(v: &Value) -> Result<T,String> {
    serde_json::from_value(v.clone()).map_err(|e| format!("E_TYPE: numerical contract: {e}"))
}
fn sealed<T: Serialize>(domain: &str, state: &T) -> Result<Value,String> {
    let v=encode(state)?;
    Ok(json!({"digest":digest(domain,&v)?,"state":v}))
}
fn unseal<T: serde::de::DeserializeOwned+Serialize>(domain: &str, v: &Value) -> Result<T,String> {
    // Android JSON can transport integral f64s as integers. Restore the
    // declared numerical types before checking the *original* digest. No
    // normalization is applied to untyped WP09 data or its checkpoints.
    let typed:T=decode(&v["state"])?;
    if v["digest"]!=digest(domain,&v["state"])? &&
        (!matches!(domain,MODEL_DOMAIN|FIT_DOMAIN)||v["digest"]!=digest(domain,&encode(&typed)?)?){
        return Err("E_INTEGRITY: numerical revision or continuation changed".into());
    }
    Ok(typed)
}
fn finite(v: f64) -> Result<f64,String> {
    if v.is_finite() { Ok(v) } else { Err("E_NUMERICAL: nonfinite intermediate; no update committed".into()) }
}
fn stop(cancel: &AtomicBool) -> Result<(),String> {
    if cancel.load(Ordering::Acquire) { Err("E_CANCELLED: numerical computation interrupted".into()) } else { Ok(()) }
}
fn memory(q: &Value) -> u64 { q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20) }
fn work(q: &Value) -> u64 { q["grant"]["primitiveWork"].as_u64().unwrap_or(1_000_000) }
fn admit(q: &Value) -> Result<(),String> {
    // Includes typed copies, gradients, serialization and candidate state.
    if resident_bytes(q)?.saturating_mul(8)>memory(q) {
        return Err("E_RESOURCE: numerical request exceeds estimated resident grant before decoding".into());
    }
    Ok(())
}
fn ports(p: &[Port]) -> bool {
    let mut ids=BTreeSet::new();
    !p.is_empty() && p.iter().all(|v| !v.id.is_empty() && !v.meaning.is_empty() &&
        !v.unit.is_empty() && ids.insert(v.id.as_str()))
}
fn validate(m: &Model, cancel: &AtomicBool) -> Result<(),String> {
    if m.schema!=MODEL || !ports(&m.input_ports) || !ports(&m.output_ports) ||
        m.outputs.len()!=m.output_ports.len() || m.source_roots.is_empty() ||
        m.source_roots.iter().any(|r|r.is_empty()) || m.predecessor.as_ref().is_some_and(|p|p.is_empty()) {
        return Err("E_TYPE: model identity, attributed source and explicit port meanings required".into());
    }
    let a=&m.optimizer;
    if !(a.learning_rate.is_finite() && a.learning_rate>0.0 && (0.0..1.0).contains(&a.beta1) &&
        (0.0..1.0).contains(&a.beta2) && a.epsilon.is_finite() && a.epsilon>0.0) {
        return Err("E_TYPE: finite compatible Adam dynamics required".into());
    }
    let mut pids=BTreeSet::new();
    for p in &m.parameters {
        stop(cancel)?;
        if p.id.is_empty() || !pids.insert(&p.id) || !p.value.is_finite() ||
            !p.first.is_finite() || !p.second.is_finite() || p.second<0.0 ||
            p.clock>m.updates || (p.clock==0 && (p.first!=0.0 || p.second!=0.0)) {
            return Err("E_INCOMPATIBLE: invalid parameter identity or optimizer history".into());
        }
    }
    let mut ids=BTreeSet::new(); let mut seen_inputs=BTreeSet::new();
    for (i,n) in m.nodes.iter().enumerate() {
        stop(cancel)?;
        if n.id.is_empty() || !ids.insert(&n.id) { return Err("E_TYPE: unique stable node identities required".into()); }
        let ok=match n.operation {
            Op::Input{slot} => slot<m.input_ports.len() && {seen_inputs.insert(slot); true},
            Op::Parameter{slot} => slot<m.parameters.len(),
            Op::Constant{value} => value.is_finite(),
            Op::Add{left,right}|Op::Sub{left,right}|Op::Mul{left,right} => left<i && right<i,
            Op::Tanh{input}|Op::Sin{input} => input<i,
        };
        if !ok { return Err("E_GRAPH: invalid port, parameter, or non-acyclic dependency".into()); }
    }
    if seen_inputs.len()!=m.input_ports.len() || m.outputs.iter().any(|&i|i>=m.nodes.len()) {
        return Err("E_GRAPH: every declared input and output needs an actual node".into());
    }
    Ok(())
}
fn open_model(v:&Value,cancel:&AtomicBool)->Result<Model,String>{
    let m:Model=unseal(MODEL_DOMAIN,v)?;validate(&m,cancel)?;Ok(m)
}
fn input_valid(v:&[f64],n:usize)->bool { v.len()==n && v.iter().all(|x|x.is_finite()) }
fn forward(m:&Model,x:&[f64],cancel:&AtomicBool)->Result<Vec<f64>,String>{
    if !input_valid(x,m.input_ports.len()) {return Err("E_DOMAIN: input dimension or finite numerical domain".into());}
    let mut v:Vec<f64>=Vec::with_capacity(m.nodes.len());
    for n in &m.nodes {
        stop(cancel)?;
        let value=match n.operation {
            Op::Input{slot}=>x[slot], Op::Parameter{slot}=>m.parameters[slot].value, Op::Constant{value}=>value,
            Op::Add{left,right}=>v[left]+v[right], Op::Sub{left,right}=>v[left]-v[right],
            Op::Mul{left,right}=>v[left]*v[right], Op::Tanh{input}=>v[input].tanh(), Op::Sin{input}=>v[input].sin(),
        };
        v.push(finite(value)?);
    }
    Ok(v)
}
fn add(a:&mut f64,b:f64)->Result<(),String>{*a=finite(*a+b)?;Ok(())}
fn row_gradients(m:&Model,row:&Row,cancel:&AtomicBool)->Result<(Vec<f64>,f64),String>{
    if !input_valid(&row.target,m.output_ports.len()) {
        return Err("E_DOMAIN: target dimension or finite numerical domain".into());
    }
    let v=forward(m,&row.input,cancel)?;
    let mut d=vec![0.0;m.nodes.len()]; let mut g=vec![0.0;m.parameters.len()];
    let count=m.outputs.len() as f64;
    let mut loss=0.0;
    for (&i,&target) in m.outputs.iter().zip(&row.target) {
        stop(cancel)?;
        let error=finite(v[i]-target)?;
        add(&mut loss,finite(error*error/count)?)?;
        add(&mut d[i],finite(2.0*error/count)?)?;
    }
    for i in (0..m.nodes.len()).rev() {
        stop(cancel)?;
        let dy=d[i];
        if dy==0.0 {continue;}
        match m.nodes[i].operation {
            Op::Input{..}|Op::Constant{..}=>{},
            Op::Parameter{slot}=>add(&mut g[slot],dy)?,
            Op::Add{left,right}=>{add(&mut d[left],dy)?;add(&mut d[right],dy)?;},
            Op::Sub{left,right}=>{add(&mut d[left],dy)?;add(&mut d[right],-dy)?;},
            Op::Mul{left,right}=>{add(&mut d[left],finite(dy*v[right])?)?;add(&mut d[right],finite(dy*v[left])?)?;},
            Op::Tanh{input}=>add(&mut d[input],finite(dy*(1.0-v[i]*v[i]))?)?,
            Op::Sin{input}=>add(&mut d[input],finite(dy*v[input].cos())?)?,
        }
    }
    Ok((g,loss))
}
fn train_row(m:&mut Model,row:&Row,selected:&BTreeSet<String>,cancel:&AtomicBool)->Result<f64,String>{
    let (gradient,loss)=row_gradients(m,row,cancel)?;
    let mut next=m.parameters.clone(); let a=&m.optimizer;
    for (p,g) in next.iter_mut().zip(gradient) {
        stop(cancel)?;
        if !p.trainable || !selected.contains(&p.id) {continue;}
        p.clock=p.clock.checked_add(1).ok_or("E_RESOURCE: Adam clock overflow")?;
        p.first=finite(a.beta1*p.first+(1.0-a.beta1)*g)?;
        p.second=finite(a.beta2*p.second+(1.0-a.beta2)*g*g)?;
        let t=p.clock as f64;
        let first=finite(p.first/(1.0-a.beta1.powf(t)))?;
        let second=finite(p.second/(1.0-a.beta2.powf(t)))?;
        p.value=finite(p.value-a.learning_rate*first/(second.sqrt()+a.epsilon))?;
    }
    stop(cancel)?;
    let updates=m.updates.checked_add(1).ok_or("E_RESOURCE: training cursor overflow")?;
    m.parameters=next;m.updates=updates;m.source_roots.insert(row.source_root.clone());
    Ok(loss)
}
fn validate_rows(m:&Model,rows:&[Row],partitions:&[&str],cancel:&AtomicBool)->Result<(),String>{
    let mut ids=BTreeSet::new();
    if rows.is_empty(){return Err("E_EVIDENCE: attributed observations required".into());}
    for r in rows {
        stop(cancel)?;
        if r.id.is_empty() || !ids.insert(&r.id) || r.source_root.is_empty() ||
            !partitions.contains(&r.partition.as_str()) || !input_valid(&r.input,m.input_ports.len()) ||
            !input_valid(&r.target,m.output_ports.len()) {
            return Err("E_EVIDENCE: unique observations with explicit partition, source and dimensional contract required".into());
        }
    }
    Ok(())
}
fn selection(m:&Model,s:&BTreeSet<String>)->Result<(),String>{
    if s.is_empty() || s.iter().any(|id|!m.parameters.iter().any(|p|p.id==*id && p.trainable)) {
        return Err("E_SCOPE: selected parameter identities must exist and be trainable".into());
    }
    Ok(())
}
fn cost(m:&Model)->u64{
    // Conservative scalar-work admission units, not elapsed time or FLOPs.
    (m.nodes.len() as u64).saturating_mul(24)
        .saturating_add((m.parameters.len() as u64).saturating_mul(64))
        .saturating_add((m.input_ports.len() as u64).saturating_mul(4))
        .saturating_add((m.outputs.len() as u64).saturating_mul(12)).max(1)
}
fn predict(m:&Model,x:&[f64],cancel:&AtomicBool)->Result<Vec<f64>,String>{
    let v=forward(m,x,cancel)?;Ok(m.outputs.iter().map(|&i|v[i]).collect())
}
fn fit_start(q:&Value,cancel:&AtomicBool)->Result<Fit,String>{
    let mut m=open_model(&q["model"],cancel)?;
    let revision=q["model"]["digest"].as_str().ok_or("E_TYPE: exact model revision")?.to_owned();
    let observations:Vec<Row>=decode(&q["observations"])?;
    validate_rows(&m,&observations,&["fit"],cancel)?;
    let selected_parameters=if let Some(v)=q.get("selectedParameters"){decode(v)?}
        else{m.parameters.iter().filter(|p|p.trainable).map(|p|p.id.clone()).collect()};
    selection(&m,&selected_parameters)?;
    let epochs=q["epochs"].as_u64().filter(|&v|v>0).ok_or("E_RESOURCE: positive finite acquisition objective required")?;
    let initial_updates=m.updates;
    epochs.checked_mul(observations.len() as u64).and_then(|n|n.checked_add(initial_updates))
        .ok_or("E_RESOURCE: fit cursor extent")?;
    m.predecessor=Some(revision.clone());
    Ok(Fit{schema:FIT.into(),model:m,initial_revision:revision,initial_updates,observations,selected_parameters,
        epochs,epoch:0,cursor:0,last_loss:None})
}
fn fit_open(q:&Value,cancel:&AtomicBool)->Result<Fit,String>{
    if ["model","observations","selectedParameters","epochs"].iter().any(|k|q.get(*k).is_some()){
        return Err("E_REVISION: fitting resume cannot replace frozen source or objective".into());
    }
    let s:Fit=unseal(FIT_DOMAIN,&q["checkpoint"])?;
    validate(&s.model,cancel)?;validate_rows(&s.model,&s.observations,&["fit"],cancel)?;
    selection(&s.model,&s.selected_parameters)?;
    let rows=s.observations.len() as u64;
    let advanced=s.epoch.checked_mul(rows).and_then(|n|n.checked_add(s.cursor as u64))
        .ok_or("E_REVISION: fitting cursor overflow")?;
    let completed=s.initial_updates.checked_add(advanced);
    if s.schema!=FIT || s.initial_revision.is_empty() || s.model.predecessor.as_ref()!=Some(&s.initial_revision) ||
        s.epochs==0 || s.epoch>s.epochs || s.cursor>=s.observations.len() ||
        s.epochs.checked_mul(rows).and_then(|n|n.checked_add(s.initial_updates)).is_none() ||
        (s.epoch==s.epochs && s.cursor!=0) || completed!=Some(s.model.updates) ||
        (advanced==0)!=s.last_loss.is_none() ||
        s.last_loss.is_some_and(|x|!x.is_finite()||x<0.0) {
        return Err("E_REVISION: incompatible model or fitting cursor".into());
    }
    // Each admitted row advances every selected trainable slot exactly once;
    // unselected slots keep their initial clock. Even legacy authenticated
    // cursors must describe a possible predecessor history, not merely a
    // plausible aggregate update count.
    for p in &s.model.parameters {
        stop(cancel)?;
        let prior=if s.selected_parameters.contains(&p.id){
            p.clock.checked_sub(advanced).ok_or("E_REVISION: selected optimizer clock behind fitting cursor")?
        }else{p.clock};
        if prior>s.initial_updates{return Err("E_REVISION: optimizer history exceeds predecessor".into());}
    }
    let processed=if s.epoch>0{s.observations.len()}else{s.cursor};
    for row in &s.observations[..processed] {
        stop(cancel)?;
        if !s.model.source_roots.contains(&row.source_root){
            return Err("E_REVISION: fitting cursor lost processed observation lineage".into());
        }
    }
    Ok(s)
}
fn fit(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut s=if q["operation"]=="cognition.development.numerical.fit.resume"{fit_open(q,cancel)?}else{
        if q.get("checkpoint").is_some(){return Err("E_REVISION: use fitting resume for retained continuation".into());}
        fit_start(q,cancel)?
    };
    let before=s.model.updates;let unit=cost(&s.model);
    let steps=q["grant"]["steps"].as_u64().unwrap_or(32).min(work(q)/unit);
    let mut blocker=json!({"kind":"renewable-step-grant"});
    if steps==0 {blocker=json!({"kind":"primitive-grant","requestedPrimitiveWork":unit});}
    for _ in 0..steps{
        if s.epoch==s.epochs{break;}
        match train_row(&mut s.model,&s.observations[s.cursor],&s.selected_parameters,cancel){
            Ok(loss)=>s.last_loss=Some(loss),
            Err(e) if e.starts_with("E_CANCELLED")=>{blocker=json!({"kind":"interrupted"});break;},
            Err(e)=>return Err(e),
        }
        s.cursor+=1;
        if s.cursor==s.observations.len(){s.cursor=0;s.epoch+=1;}
    }
    let complete=s.epoch==s.epochs;let advanced=s.model.updates-before;
    let model=if complete{sealed(MODEL_DOMAIN,&s.model)?}else{Value::Null};
    let checkpoint=sealed(FIT_DOMAIN,&s)?;
    if resident_bytes(&checkpoint)?.saturating_mul(4)>memory(q){return Err("E_RESOURCE: numerical checkpoint exceeds resident grant".into());}
    Ok(json!({"state":if complete{"completed"}else{"suspended"},"complete":complete,
        "objectiveComplete":false,"model":model,"checkpoint":checkpoint,
        "progress":{"zeroProgress":advanced==0,"rowsThisGrant":advanced,"epochsCompleted":s.epoch,"rowCursor":s.cursor,
            "updatesTotal":s.model.updates,"lastPreUpdateLoss":s.last_loss},
        "receipt":{"admissionUnitsThisGrant":advanced.saturating_mul(unit),"physicalMemoryMeasured":false},
        "blocker":if complete{Value::Null}else{blocker},"independentQualification":false,"activationAuthorized":false}))
}
fn growth(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut m=open_model(&q["model"],cancel)?;
    let rows:Vec<Row>=decode(&q["observations"])?;validate_rows(&m,&rows,&["fit"],cancel)?;
    // Diagnose residuals against a nonlinear feature family. A large
    // correlation is a candidate direction, NOT a proved cause.
    let extent=m.input_ports.len().checked_mul(m.output_ports.len()).ok_or("E_RESOURCE: growth matrix extent")?;
    if (extent as u64).saturating_mul(32)>memory(q)/4 ||
        (rows.len() as u64).saturating_mul(cost(&m).saturating_add((extent as u64).saturating_mul(12)))>work(q){
        return Err("E_RESOURCE: growth investigation needs a larger explicit grant".into());
    }
    let mut dot=vec![0.0;extent];let mut norm=vec![0.0;m.input_ports.len()];
    for row in &rows{
        let output=predict(&m,&row.input,cancel)?;
        for (i,&x) in row.input.iter().enumerate(){
            stop(cancel)?;let feature=x.tanh();add(&mut norm[i],feature*feature)?;
            for (j,&y) in output.iter().enumerate(){
                stop(cancel)?;add(&mut dot[i*output.len()+j],finite((row.target[j]-y)*feature)?)?;
            }
        }
    }
    let mut best:Option<(usize,usize,f64)>=None;
    for (i,&n) in norm.iter().enumerate(){
        if n==0.0{continue;}
        for j in 0..m.output_ports.len(){
            stop(cancel)?;
            let score=finite(dot[i*m.output_ports.len()+j].abs()/n.sqrt())?;
            if score>0.0 && best.is_none_or(|(_,_,b)|score>b){best=Some((i,j,score));}
        }
    }
    let Some((i,j,score))=best else{return Ok(json!({"state":"no-supported-growth-direction",
        "objectiveComplete":false,"independentQualification":false,"activationAuthorized":false}));};
    let prefix=format!("growth:{}:{}",m.nodes.len(),m.parameters.len());
    if m.parameters.iter().any(|p|p.id==format!("{prefix}:gain")) ||
        ["feature","parameter","product","sum"].iter().any(|s|m.nodes.iter().any(|n|n.id==format!("{prefix}:{s}"))){
        return Err("E_CONFLICT: growth identity collision".into());
    }
    let input=m.nodes.iter().position(|n|matches!(n.operation,Op::Input{slot} if slot==i)).ok_or("E_GRAPH: input node")?;
    let old_output=m.outputs[j];let p=m.parameters.len();let n=m.nodes.len();
    let prior=q["model"]["digest"].as_str().ok_or("E_TYPE: model revision")?.to_owned();
    m.parameters.push(Parameter{id:format!("{prefix}:gain"),value:0.0,trainable:true,first:0.0,second:0.0,clock:0});
    m.nodes.extend([
        Node{id:format!("{prefix}:feature"),operation:Op::Tanh{input}},
        Node{id:format!("{prefix}:parameter"),operation:Op::Parameter{slot:p}},
        Node{id:format!("{prefix}:product"),operation:Op::Mul{left:n,right:n+1}},
        Node{id:format!("{prefix}:sum"),operation:Op::Add{left:old_output,right:n+2}},
    ]);
    m.outputs[j]=n+3;m.predecessor=Some(prior.clone());
    m.source_roots.extend(rows.iter().map(|r|r.source_root.clone()));
    validate(&m,cancel)?;
    let model=sealed(MODEL_DOMAIN,&m)?;
    if resident_bytes(&model)?.saturating_mul(4)>memory(q){return Err("E_RESOURCE: grown model residency".into());}
    Ok(json!({"state":"candidate","model":model,"predecessor":prior,"inputPort":m.input_ports[i].id,
        "outputPort":m.output_ports[j].id,"diagnosticResidualCorrelation":score,
        "newParameter":m.parameters[p].id,"retainedParameters":p,
        "preservation":"zero-gated bounded residual: equal finite mathematical outputs before fitting; signed-zero bits, work and cancellation may differ",
        "causalContribution":"unmeasured","objectiveComplete":false,"independentQualification":false,"activationAuthorized":false}))
}
fn compare(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let a=open_model(&q["baseline"],cancel)?;let b=open_model(&q["model"],cancel)?;
    if a.input_ports!=b.input_ports || a.output_ports!=b.output_ports{
        return Err("E_INCOMPATIBLE: exact port identity, order, units and meanings required".into());
    }
    let rows:Vec<Row>=decode(&q["observations"])?;
    validate_rows(&a,&rows,&["evaluation","retention"],cancel)?;
    let e:BTreeSet<_>=rows.iter().filter(|r|r.partition=="evaluation").map(|r|&r.source_root).collect();
    let r:BTreeSet<_>=rows.iter().filter(|r|r.partition=="retention").map(|r|&r.source_root).collect();
    if e.is_empty() || r.is_empty() || !e.is_disjoint(&r) ||
        rows.iter().any(|row|a.source_roots.contains(&row.source_root)||b.source_roots.contains(&row.source_root)){
        return Err("E_EVIDENCE: evaluation and retention roots must be disjoint from each other and both model lineages".into());
    }
    if (rows.len() as u64).saturating_mul(cost(&a).saturating_add(cost(&b)))>work(q){
        return Err("E_RESOURCE: matched numerical comparison grant".into());
    }
    let mut reports=Vec::new();
    for partition in ["evaluation","retention"] {
        let n=a.outputs.len();let mut sum_a=vec![0.0;n];let mut sum_b=vec![0.0;n];
        let mut max_a=vec![0.0_f64;n];let mut max_b=vec![0.0_f64;n];let mut count=0u64;
        for row in rows.iter().filter(|row|row.partition==partition) {
            let av=predict(&a,&row.input,cancel)?;let bv=predict(&b,&row.input,cancel)?;
            for i in 0..n{
                let x=finite((av[i]-row.target[i]).abs())?;let y=finite((bv[i]-row.target[i]).abs())?;
                add(&mut sum_a[i],finite(x*x)?)?;add(&mut sum_b[i],finite(y*y)?)?;
                max_a[i]=max_a[i].max(x);max_b[i]=max_b[i].max(y);
            }
            count+=1;
        }
        let mut per_port=Vec::new();
        for i in 0..n{per_port.push(json!({"port":a.output_ports[i],"baselineMse":sum_a[i]/count as f64,
            "candidateMse":sum_b[i]/count as f64,"baselineMaxAbs":max_a[i],"candidateMaxAbs":max_b[i]}));}
        reports.push(json!({"partition":partition,"count":count,"ports":per_port}));
    }
    Ok(json!({"state":"measured","baseline":q["baseline"]["digest"],"candidate":q["model"]["digest"],
        "partitions":reports,"scopeDigest":digest("control.development.numerical-comparison",q)?,
        "objectiveComplete":false,"independentQualification":false,"activationAuthorized":false}))
}
fn compose(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut grant=q.get("grant").cloned().unwrap_or(json!({}));grant["memoryBytes"]=json!(memory(q)/2);
    if memory(q)<2{return Err("E_RESOURCE: composition memory grant".into());}
    let (producer,request,producer_units)=if q["operation"]=="cognition.development.numerical.compose.resume"{
        if ["model","input","consumer"].iter().any(|k|q.get(*k).is_some()){
            return Err("E_REVISION: composition resume cannot replace producer or consumer".into());
        }
        let saved:Value=unseal(COMPOSE_DOMAIN,&q["checkpoint"])?;
        // Read old authenticated cursors too. Newly emitted nested closures
        // travel in a single UTF-8 field so no intermediate JSON reader can
        // normalize a WP09 floating value into an integer.
        let state:Value=if let Some(raw)=saved.get("closureJson"){
            serde_json::from_str(raw.as_str().ok_or("E_SCHEMA: numerical closure")?)
                .map_err(|_|"E_SCHEMA: invalid numerical closure")?
        }else{saved};
        let producer=&state["producer"];
        if state["schema"]!=COMPOSE || state["inner"]["state"]["input"]!=producer["input"] ||
            state["inner"]["state"]["mechanism"]["revision"]!=producer["consumerRevision"] ||
            producer["revision"].as_str().is_none_or(|v|v.is_empty()) ||
            producer["revision"]!=producer["input"]["numericalRevision"] ||
            producer["sourceRoots"]!=producer["input"]["sourceRoots"] {
            return Err("E_INTEGRITY: numerical composition frozen producer or consumer".into());
        }
        (state["producer"].clone(),json!({"checkpoint":state["inner"],"grant":grant}),0)
    }else{
        if q.get("checkpoint").is_some(){return Err("E_REVISION: use composition resume".into());}
        let m=open_model(&q["model"],cancel)?;
        let x:Vec<f64>=decode(&q["input"])?;
        let consumer=&q["consumer"];let analysis=validate_mechanism(consumer)?;
        if consumer["contract"]["numericInputPorts"]!=encode(&m.output_ports)? ||
            consumer["contract"]["inputTypes"]["/numeric"]!="array" ||
            !analysis["inputPaths"].as_array().is_some_and(|p|p.iter().any(|v|v.as_str().is_some_and(|s|s=="/numeric"||s.starts_with("/numeric/")))){
            return Err("E_INCOMPATIBLE: actual consumer must declare exact numerical input ports and read the numerical output".into());
        }
        let remaining=work(q).checked_sub(cost(&m)).filter(|n|*n>0).ok_or("E_RESOURCE: composition primitive work grant")?;
        // The producer is one admitted native step. The first grant must
        // also leave a positive child step, as in numerical package execution.
        let remaining_steps=grant["steps"].as_u64().unwrap_or(512).checked_sub(1)
            .filter(|n|*n>0).ok_or("E_RESOURCE: producer plus consumer step grant")?;
        grant["steps"]=json!(remaining_steps);
        grant["primitiveWork"]=json!(remaining);
        let y=predict(&m,&x,cancel)?;let mut source_roots=m.source_roots.clone();source_roots.extend(roots(&consumer["sourceRoots"])?);
        let input=json!({"numeric":y,"numericalRevision":q["model"]["digest"],"sourceRoots":source_roots});
        let producer=json!({"revision":q["model"]["digest"],"input":input,"sourceRoots":source_roots,
            "consumerRevision":consumer["revision"]});
        (producer,json!({"mechanism":consumer,"input":input,"grant":grant}),cost(&m))
    };
    let mut result=execute_mechanism(&request,cancel)?;
    let inner=result.as_object_mut().and_then(|o|o.remove("checkpoint")).ok_or("E_INVARIANT: composition consumer checkpoint")?;
    if inner["state"]["mechanism"]["revision"]!=producer["consumerRevision"]{
        return Err("E_REVISION: composition consumer changed".into());
    }
    let closure=serde_json::to_string(&json!({"schema":COMPOSE,"producer":producer,"inner":inner})).map_err(|e|e.to_string())?;
    let checkpoint=sealed(COMPOSE_DOMAIN,&json!({"schema":COMPOSE,"closureJson":closure}))?;
    if resident_bytes(&checkpoint)?.saturating_mul(4)>memory(q){return Err("E_RESOURCE: composition checkpoint residency".into());}
    let advanced=result["receipt"]["nativeStepsThisGrant"].as_u64().ok_or("E_INVARIANT: composition child step receipt")?;
    Ok(json!({"state":result["state"],"complete":result["complete"],"producer":producer,"consumer":result,
        "checkpoint":checkpoint,"blocker":result["blocker"],
        "receipt":{"producerAdmissionUnitsThisGrant":producer_units,
            "producerStepsThisGrant":u64::from(producer_units!=0),
            "nativeStepsThisGrant":advanced.checked_add(u64::from(producer_units!=0)).ok_or("E_RESOURCE: composition step receipt overflow")?,
            "primitiveWorkThisGrant":result["receipt"]["primitiveWorkThisGrant"].as_u64().ok_or("E_INVARIANT: composition child work receipt")?
                .checked_add(producer_units).ok_or("E_RESOURCE: composition work receipt overflow")?,
            "consumer":result["receipt"],"physicalMemoryMeasured":false},
        "progress":{"zeroProgress":advanced==0&&producer_units==0,"consumerStepsThisGrant":advanced},
        "objectiveComplete":false,"independentQualification":false,"activationAuthorized":false}))
}
pub(super) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    admit(q)?;stop(cancel)?;
    match q["operation"].as_str().unwrap_or("") {
        "cognition.development.numerical.prepare"=>{
            let m:Model=decode(&q["model"])?;validate(&m,cancel)?;
            if m.updates!=0 || m.predecessor.is_some() || m.parameters.iter().any(|p|p.clock!=0){
                return Err("E_INCOMPATIBLE: fresh candidate preparation cannot import optimizer history".into());
            }
            Ok(json!({"state":"prepared","model":sealed(MODEL_DOMAIN,&m)?,"objectiveComplete":false,
                "independentQualification":false,"activationAuthorized":false}))
        },
        "cognition.development.numerical.predict"=>{
            let m=open_model(&q["model"],cancel)?;
            if cost(&m)>work(q){return Err("E_RESOURCE: numerical prediction grant".into());}
            let x:Vec<f64>=decode(&q["input"])?;
            Ok(json!({"state":"computed","result":predict(&m,&x,cancel)?,"outputPorts":m.output_ports,
                "modelRevision":q["model"]["digest"],"sourceRoots":m.source_roots,"objectiveComplete":false,
                "independentQualification":false,"activationAuthorized":false}))
        },
        "cognition.development.numerical.fit"|"cognition.development.numerical.fit.resume"=>fit(q,cancel),
        "cognition.development.numerical.package"=>package::prepare(q,cancel),
        "cognition.development.numerical.grow"=>growth(q,cancel),
        "cognition.development.numerical.expand"=>blocks::expand(q,cancel),
        "cognition.development.numerical.connect"=>transfer::connect(q,cancel),
        "cognition.development.numerical.compact"=>transfer::compact(q,cancel),
        "cognition.development.numerical.compare"=>compare(q,cancel),
        "cognition.development.numerical.compose"|"cognition.development.numerical.compose.resume"=>compose(q,cancel),
        _=>Err("E_UNSUPPORTED: numerical development operation".into()),
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    pub(super) fn sample()->Model{
        Model{schema:MODEL.into(),input_ports:vec![Port{id:"x".into(),meaning:"normalized input".into(),unit:"1".into()}],
            output_ports:vec![Port{id:"y".into(),meaning:"normalized response".into(),unit:"1".into()}],
            nodes:vec![Node{id:"x".into(),operation:Op::Input{slot:0}},
                Node{id:"w".into(),operation:Op::Parameter{slot:0}},
                Node{id:"product".into(),operation:Op::Mul{left:0,right:1}}],
            outputs:vec![2],parameters:vec![Parameter{id:"w".into(),value:0.0,trainable:true,first:0.0,second:0.0,clock:0}],
            optimizer:Adam{learning_rate:0.03,beta1:0.9,beta2:0.999,epsilon:1e-8},
            updates:0,source_roots:BTreeSet::from(["design".into()]),predecessor:None}
    }
    fn obs()->Vec<Row>{
        (-4..=4).map(|i|{let x=i as f64/4.0;Row{id:format!("r{i}"),source_root:"fit-root".into(),
            partition:"fit".into(),input:vec![x],target:vec![2.0*x+x.tanh()]}}).collect()
    }
    #[test]fn gradient_and_optimizer_migration(){
        let c=AtomicBool::new(false);let mut m=sample();validate(&m,&c).unwrap();
        let rows=obs();let s=BTreeSet::from(["w".into()]);
        let (g,_)=row_gradients(&m,&rows[8],&c).unwrap();assert!((g[0]+2.0*(2.0+1.0_f64.tanh())).abs()<1e-12);
        for _ in 0..60{for row in &rows{train_row(&mut m,row,&s,&c).unwrap();}}
        let base=sealed(MODEL_DOMAIN,&m).unwrap();
        let result=growth(&json!({"model":base,"observations":rows}),&c).unwrap();
        let mut successor=open_model(&result["model"],&c).unwrap();
        assert_eq!(encode(&m.parameters[0]).unwrap(),encode(&successor.parameters[0]).unwrap());
        for x in [-1.25,-0.23,0.42,1.15]{assert_eq!(predict(&m,&[x],&c).unwrap(),predict(&successor,&[x],&c).unwrap());}
        let selected=BTreeSet::from([successor.parameters[1].id.clone()]);
        let prior=encode(&successor.parameters[0]).unwrap();
        train_row(&mut successor,&rows[8],&selected,&c).unwrap();
        assert_eq!(prior,encode(&successor.parameters[0]).unwrap());assert_eq!(successor.parameters[1].clock,1);
    }
    #[test]fn retained_cursor_and_lineage_are_exact(){
        let c=AtomicBool::new(false);let m=sample();let model=sealed(MODEL_DOMAIN,&m).unwrap();
        let q=json!({"operation":"cognition.development.numerical.fit","model":model,"observations":obs(),"epochs":2,
            "grant":{"steps":1}});
        let first=execute(&q,&c).unwrap();assert_eq!(first["state"],"suspended");
        let resumed=execute(&json!({"operation":"cognition.development.numerical.fit.resume","checkpoint":first["checkpoint"],
            "grant":{"steps":20}}),&c).unwrap();
        let full=execute(&json!({"operation":"cognition.development.numerical.fit","model":model,
            "observations":obs(),"epochs":2,"grant":{"steps":20}}),&c).unwrap();
        assert_eq!(resumed["model"],full["model"]);
        assert!(open_model(&full["model"],&c).unwrap().source_roots.contains("fit-root"));
        let mut wire=model.clone();
        wire["state"]["parameters"][0]["value"]=json!(0);
        assert!(open_model(&wire,&c).is_ok());
        wire["state"]["parameters"][0]["value"]=json!(1);
        assert!(open_model(&wire,&c).is_err());
        let mut broken=first["checkpoint"].clone();broken["state"]["cursor"]=json!(0);
        assert!(execute(&json!({"operation":"cognition.development.numerical.fit.resume","checkpoint":broken}),&c).is_err());
    }
    #[test]fn rehashed_fit_cursor_must_describe_possible_optimizer_and_source_history(){
        let c=AtomicBool::new(false);let mut m=sample();
        m.parameters.push(Parameter{id:"unselected".into(),value:7.,trainable:true,first:0.,second:0.,clock:0});
        let model=sealed(MODEL_DOMAIN,&m).unwrap();
        let q=json!({"operation":"cognition.development.numerical.fit","model":model,"observations":obs(),
            "selectedParameters":["w"],"epochs":2,"grant":{"steps":1}});
        let first=execute(&q,&c).unwrap();
        let saved:Fit=unseal(FIT_DOMAIN,&first["checkpoint"]).unwrap();
        assert_eq!(saved.model.parameters[0].clock,1);
        assert_eq!(saved.model.parameters[1].clock,0);
        let mut malformed=Vec::new();
        let mut missing=saved.clone();missing.last_loss=None;malformed.push(missing);
        let mut clock=saved.clone();clock.model.parameters[0].clock=0;
        clock.model.parameters[0].first=0.;clock.model.parameters[0].second=0.;malformed.push(clock);
        let mut frozen=saved.clone();frozen.model.parameters[1].clock=1;malformed.push(frozen);
        let mut lineage=saved.clone();lineage.model.source_roots.remove("fit-root");malformed.push(lineage);
        let mut overflow=saved.clone();overflow.epochs=u64::MAX;malformed.push(overflow);
        let mut unstarted=fit_start(&q,&c).unwrap();unstarted.last_loss=Some(0.);malformed.push(unstarted);
        for bad in malformed{
            let checkpoint=sealed(FIT_DOMAIN,&bad).unwrap();
            assert!(fit_open(&json!({"checkpoint":checkpoint}),&c).is_err());
        }
        let resumed=execute(&json!({"operation":"cognition.development.numerical.fit.resume",
            "checkpoint":first["checkpoint"],"grant":{"steps":20}}),&c).unwrap();
        let mut direct=q;direct["grant"]["steps"]=json!(20);
        assert_eq!(resumed["model"],execute(&direct,&c).unwrap()["model"]);
    }
    #[test]fn rejects_invalid_graph_and_nonfinite_update(){
        let c=AtomicBool::new(false);let mut m=sample();
        m.nodes[2].operation=Op::Add{left:2,right:0};assert!(validate(&m,&c).is_err());
        let mut m=sample();let before=encode(&m).unwrap();
        let row=Row{id:"r".into(),source_root:"s".into(),partition:"fit".into(),input:vec![1e300],target:vec![1e300]};
        assert!(train_row(&mut m,&row,&BTreeSet::from(["w".into()]),&c).is_err());
        assert_eq!(before,encode(&m).unwrap());
    }
    #[test]fn multioutput_shared_parameter_and_invalid_targets(){
        let c=AtomicBool::new(false);
        let mut m=sample();
        m.parameters[0].value=2.0;
        // A separate node for the same slot and a repeated edge into one node.
        m.nodes.extend([
            Node{id:"same-slot".into(),operation:Op::Parameter{slot:0}},
            Node{id:"shared-square".into(),operation:Op::Mul{left:3,right:3}},
        ]);
        m.output_ports.push(Port{id:"square".into(),meaning:"square".into(),unit:"1".into()});
        m.outputs.push(4);
        validate(&m,&c).unwrap();
        let mut row=Row{id:"r".into(),source_root:"fit".into(),partition:"fit".into(),
            input:vec![3.0],target:vec![1.0,2.0]};
        let (g,loss)=row_gradients(&m,&row,&c).unwrap();
        assert_eq!(loss,14.5);
        assert_eq!(g,vec![23.0]);
        let mut high=m.clone();high.parameters[0].value+=1e-6;
        let mut low=m.clone();low.parameters[0].value-=1e-6;
        let difference=(row_gradients(&high,&row,&c).unwrap().1-row_gradients(&low,&row,&c).unwrap().1)/2e-6;
        assert!((g[0]-difference).abs()<1e-6);
        let selected=BTreeSet::from(["w".into()]);
        let before=encode(&m).unwrap();
        for bad in [vec![1.0],vec![1.0,2.0,3.0],vec![1.0,f64::NAN]]{
            row.target=bad;
            assert!(train_row(&mut m,&row,&selected,&c).is_err());
            assert_eq!(before,encode(&m).unwrap());
        }
        row.target=vec![1.0,2.0];
        c.store(true,Ordering::Release);
        assert!(train_row(&mut m,&row,&selected,&c).is_err());
        assert_eq!(before,encode(&m).unwrap());
    }
    #[test]fn composition_charges_producer_once_and_rejects_relabelled_closures(){
        let c=AtomicBool::new(false);let mut m=sample();m.parameters[0].value=3.;
        let model=sealed(MODEL_DOMAIN,&m).unwrap();
        let consumer=crate::cognition::development::make_mechanism(&json!({
            "id":"route","program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1",
                "body":{"op":"if","condition":{"op":"const","value":true},"then":{"op":"input","path":"/numeric"},
                    "else":{"op":"const","value":[]}}},
            "contract":{"numericInputPorts":m.output_ports,"inputTypes":{"/numeric":"array"},"outputType":"array"},
            "sourceRoots":["downstream"]})).unwrap();
        let mut q=json!({"operation":"cognition.development.numerical.compose",
            "model":model,"input":[4],"consumer":consumer,"grant":{"steps":1}});
        assert!(execute(&q,&c).is_err());
        q["grant"]["steps"]=json!(2);
        let first=execute(&q,&c).unwrap();
        assert_eq!(first["state"],"suspended");
        assert_eq!(first["receipt"]["producerStepsThisGrant"],1);
        assert_eq!(first["receipt"]["producerAdmissionUnitsThisGrant"],cost(&m));
        assert!(first["receipt"]["nativeStepsThisGrant"].as_u64().unwrap()<=2);
        let child=&first["receipt"]["consumer"];
        assert_eq!(first["receipt"]["primitiveWorkThisGrant"].as_u64().unwrap(),
            child["primitiveWorkThisGrant"].as_u64().unwrap()+cost(&m));
        let next=execute(&json!({"operation":"cognition.development.numerical.compose.resume",
            "checkpoint":first["checkpoint"]}),&c).unwrap();
        assert_eq!(next["state"],"completed");
        assert_eq!(next["consumer"]["result"],json!([12.0]));
        assert_eq!(next["receipt"]["producerStepsThisGrant"],0);
        assert_eq!(next["receipt"]["producerAdmissionUnitsThisGrant"],0);
        q["grant"]["steps"]=json!(512);
        let full=execute(&q,&c).unwrap();
        assert_eq!(full["consumer"]["result"],next["consumer"]["result"]);
        for k in ["nativeStepsTotal","primitiveWorkTotal"]{
            assert_eq!(full["receipt"]["consumer"][k],next["receipt"]["consumer"][k]);
        }
        let closure=first["checkpoint"]["state"]["closureJson"].as_str().unwrap();
        let mut bad:Value=serde_json::from_str(closure).unwrap();
        // Even a freshly digested but structurally inconsistent trusted
        // checkpoint is refused; public checkpoint authority is unchanged.
        bad["producer"]["revision"]=json!("unrelated");
        let checkpoint=sealed(COMPOSE_DOMAIN,&json!({"schema":COMPOSE,
            "closureJson":serde_json::to_string(&bad).unwrap()})).unwrap();
        assert!(execute(&json!({"operation":"cognition.development.numerical.compose.resume","checkpoint":checkpoint}),&c).is_err());
    }
    #[test]fn public_checkpoint_is_not_authority(){
        assert!(crate::dispatch(json!({"operation":"cognition.development.numerical.fit.resume","checkpoint":{}})).is_err());
    }
}
