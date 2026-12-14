//! Actual paired sequence execution on frozen, attributed developmental cases.
//! Per-axis errors and retention losses are measured; no protected evaluation
//! or accepted activation authority is created by a comparison.
use super::*;

const DOMAIN_COMPARE:&str="control.development.sequence-comparison";
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Case{id:String,source_root:String,partition:String,input:Vec<Vec<f64>>,target:Vec<Vec<f64>>}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Metrics{rows:u64,passed_rows:u64,max_absolute_error:Vec<f64>,absolute_error_sum:Vec<f64>}
impl Metrics{
    fn new(width:usize)->Self{Self{rows:0,passed_rows:0,max_absolute_error:vec![0.;width],absolute_error_sum:vec![0.;width]}}
    fn observe(&mut self,values:&[f64],target:&[f64],tolerances:&[f64])->Result<bool,String>{
        let mut pass=true;
        for (i,(value,target)) in values.iter().zip(target).enumerate(){
            let err=finite(finite(*value-*target)?.abs())?;
            self.max_absolute_error[i]=self.max_absolute_error[i].max(err);
            self.absolute_error_sum[i]=finite(self.absolute_error_sum[i]+err)?;
            pass&=err<=tolerances[i];
        }
        self.rows=checked_total(self.rows,1)?;
        if pass{self.passed_rows=checked_total(self.passed_rows,1)?;}
        Ok(pass)
    }
}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Comparison{baseline:Value,candidate:Value,cases:Vec<Case>,tolerances:Vec<f64>,case:usize,row:usize,
    baseline_state:Vec<Vec<f64>>,candidate_state:Vec<Vec<f64>>,baseline_metrics:Metrics,candidate_metrics:Metrics,
    retention_losses:u64,retention_gains:u64,results:Vec<Value>,work:u64}
fn start(q:&Value,b:&SequenceModel,c:&SequenceModel)->Result<Comparison,String>{
    let width=output_ports(b).len();
    Ok(Comparison{baseline:q["baseline"].clone(),candidate:q["candidate"].clone(),cases:decode(&q["cases"])?,
        tolerances:decode(&q["absoluteTolerances"])?,case:0,row:0,baseline_state:zero_state(b),candidate_state:zero_state(c),
        baseline_metrics:Metrics::new(width),candidate_metrics:Metrics::new(width),retention_losses:0,retention_gains:0,results:vec![],work:0})
}
fn validate(s:&Comparison,b:&SequenceModel,c:&SequenceModel,cancel:&AtomicBool)->Result<(),String>{
    let width=output_ports(b).len();
    if b.input_ports!=c.input_ports||output_ports(b)!=output_ports(c)||!input_valid(&s.tolerances,width)||
        s.tolerances.iter().any(|v|*v<0.)||s.cases.is_empty()||s.case>s.cases.len()||s.results.len()!=s.case||
        !state_valid(b,&s.baseline_state)||!state_valid(c,&s.candidate_state)||
        s.baseline_metrics.rows!=s.row as u64||s.candidate_metrics.rows!=s.row as u64{
        return Err("E_INCOMPATIBLE: frozen paired comparison axes, tolerances or cursor".into());
    }
    let mut ids=BTreeSet::new();let mut eval=BTreeSet::new();let mut retention=BTreeSet::new();
    for case in &s.cases{
        stop(cancel)?;
        if case.id.is_empty()||!ids.insert(&case.id)||case.source_root.is_empty()||b.source_roots.contains(&case.source_root)||
            c.source_roots.contains(&case.source_root)||case.input.is_empty()||case.input.len()!=case.target.len(){
            return Err("E_EVIDENCE: comparison requires unique attributed non-fit sequences".into());
        }
        match case.partition.as_str(){"evaluation"=>{eval.insert(&case.source_root);},"retention"=>{retention.insert(&case.source_root);},
            _=>return Err("E_EVIDENCE: explicit developmental evaluation or retention partition".into())}
        for (x,y) in case.input.iter().zip(&case.target){
            stop(cancel)?;
            if !input_valid(x,b.input_ports.len())||!input_valid(y,width){return Err("E_DOMAIN: comparison observation axes".into());}
        }
    }
    if eval.is_empty()||retention.is_empty()||!eval.is_disjoint(&retention){return Err("E_EVIDENCE: evaluation and retention sources must be disjoint".into());}
    if (s.case==s.cases.len()&&s.row!=0)||(s.case<s.cases.len()&&s.row>=s.cases[s.case].input.len()){
        return Err("E_REVISION: comparison cursor".into());
    }
    for m in [&s.baseline_metrics,&s.candidate_metrics]{
        if m.passed_rows>m.rows||!input_valid(&m.max_absolute_error,width)||!input_valid(&m.absolute_error_sum,width)||
            m.max_absolute_error.iter().chain(&m.absolute_error_sum).any(|v|*v<0.){
            return Err("E_INTEGRITY: comparison metrics".into());
        }
    }
    Ok(())
}
pub(super) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    admit(q)?;
    let (mut s,b,c)=if q["operation"]=="cognition.development.numerical.sequence.compare.resume"{
        if ["baseline","candidate","cases","absoluteTolerances"].iter().any(|k|q.get(*k).is_some()){
            return Err("E_REVISION: cannot replace comparison scope".into());
        }
        let text:String=unseal(DOMAIN_COMPARE,&q["checkpoint"])?;
        let s:Comparison=serde_json::from_str(&text).map_err(|e|format!("E_SCHEMA: comparison cursor: {e}"))?;
        let b=open_sequence(&s.baseline,cancel)?;let c=open_sequence(&s.candidate,cancel)?;(s,b,c)
    }else{
        let b=open_sequence(&q["baseline"],cancel)?;let c=open_sequence(&q["candidate"],cancel)?;
        let s=start(q,&b,&c)?;(s,b,c)
    };
    validate(&s,&b,&c,cancel)?;
    let unit=row_cost(&b).saturating_add(row_cost(&c)).saturating_add((output_ports(&b).len() as u64).saturating_mul(32));
    let before=s.work;let mut rows=0;let mut blocker=json!({"kind":"renewable-step-grant"});
    let memory_estimate=(encode_exact(&s)?.len() as u64).saturating_mul(16);
    let steps=q["grant"]["steps"].as_u64().unwrap_or(512);
    while s.case<s.cases.len()&&rows<steps{
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
        if memory_estimate>memory(q){blocker=json!({"kind":"memory","minimumMemoryBytes":memory_estimate});break;}
        if work(q).saturating_sub(s.work-before)<unit{
            blocker=json!({"kind":"primitive-grant","requestedPrimitiveWork":unit});break;
        }
        let case=&s.cases[s.case];
        let attempt=(||->Result<_,String>{
            let bs=step(&b,&case.input[s.row],&s.baseline_state,cancel)?;
            let cs=step(&c,&case.input[s.row],&s.candidate_state,cancel)?;
            let mut bm=s.baseline_metrics.clone();let mut cm=s.candidate_metrics.clone();
            let bp=bm.observe(bs.last().ok_or("E_INVARIANT: baseline output")?,&case.target[s.row],&s.tolerances)?;
            let cp=cm.observe(cs.last().ok_or("E_INVARIANT: candidate output")?,&case.target[s.row],&s.tolerances)?;
            stop(cancel)?;Ok((bs,cs,bm,cm,bp,cp))
        })();
        let (bs,cs,bm,cm,bp,cp)=match attempt{Ok(v)=>v,Err(e) if e.starts_with("E_CANCELLED")=>{blocker=json!({"kind":"interrupted"});break;},Err(e)=>return Err(e)};
        s.baseline_state=bs;s.candidate_state=cs;s.baseline_metrics=bm;s.candidate_metrics=cm;
        if case.partition=="retention"{
            if bp&&!cp{s.retention_losses=checked_total(s.retention_losses,1)?;}
            if !bp&&cp{s.retention_gains=checked_total(s.retention_gains,1)?;}
        }
        s.row+=1;rows+=1;s.work=checked_total(s.work,unit)?;
        if s.row==case.input.len(){
            s.results.push(json!({"caseId":case.id,"sourceRoot":case.source_root,"partition":case.partition,
                "baseline":s.baseline_metrics,"candidate":s.candidate_metrics}));
            s.case+=1;s.row=0;s.baseline_state=zero_state(&b);s.candidate_state=zero_state(&c);
            s.baseline_metrics=Metrics::new(output_ports(&b).len());s.candidate_metrics=Metrics::new(output_ports(&b).len());
        }
    }
    let complete=s.case==s.cases.len();
    let checkpoint=sealed(DOMAIN_COMPARE,&encode_exact(&s)?)?;
    if resident_bytes(&checkpoint)?.saturating_mul(4)>memory(q){return Err("E_RESOURCE: comparison cursor residency".into());}
    Ok(json!({"state":if complete{"completed"}else{"suspended"},"complete":complete,"objectiveComplete":false,
        "baselineRevision":s.baseline["digest"],"candidateRevision":s.candidate["digest"],"outputPorts":output_ports(&b),
        "absoluteTolerances":s.tolerances,"cases":s.results,"retentionLossRows":s.retention_losses,"retentionGainRows":s.retention_gains,
        "checkpoint":checkpoint,"progress":{"casesCompleted":s.case,"casesRequired":s.cases.len(),"rowCursor":s.row,"rowsThisGrant":rows,"zeroProgress":rows==0&&!complete},
        "receipt":{"admissionUnitsThisGrant":s.work-before,"admissionUnitsTotal":s.work,"physicalMemoryMeasured":false},
        "blocker":if complete{Value::Null}else{blocker},"independentQualification":false,"activationAuthorized":false,
        "evaluationAuthority":"caller-supplied attributed developmental cases, not protected independent evaluator"}))
}

#[cfg(test)]
mod tests{
    use super::*;
    use super::super::tests::model;
    #[test]fn frozen_pair_retention_loss_and_resume(){
        let c=AtomicBool::new(false);let b=model();let mut m=b.clone();m.layers[0].parameters[0].value=2.;
        let q=json!({"operation":"cognition.development.numerical.sequence.compare","baseline":seal_model(&b).unwrap(),"candidate":seal_model(&m).unwrap(),
            "cases":[{"id":"eval","sourceRoot":"dev-eval","partition":"evaluation","input":[[1.],[2.]],"target":[[2.],[6.]]},
                     {"id":"retain","sourceRoot":"dev-retain","partition":"retention","input":[[1.],[2.]],"target":[[1.],[3.]]}],
            "absoluteTolerances":[0.],"grant":{"steps":1}});
        let mut r=execute(&q,&c).unwrap();
        for _ in 0..8{if r["complete"]==true{break;}r=execute(&json!({"operation":"cognition.development.numerical.sequence.compare.resume","checkpoint":r["checkpoint"],"grant":{"steps":1}}),&c).unwrap();}
        assert_eq!(r["complete"],true);assert_eq!(r["retentionLossRows"],2);assert_eq!(r["cases"][0]["candidate"]["passedRows"],2);
        let mut direct=q.clone();direct["grant"]["steps"]=json!(8);let d=execute(&direct,&c).unwrap();
        assert_eq!(r["cases"],d["cases"]);assert_eq!(r["receipt"]["admissionUnitsTotal"],d["receipt"]["admissionUnitsTotal"]);
        let mut bad=q;bad["cases"][1]["sourceRoot"]=json!("development");assert!(execute(&bad,&c).is_err());
    }
}
