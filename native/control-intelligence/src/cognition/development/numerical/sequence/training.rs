//! Windowed native acquisition. This deliberately implements truncated BPTT:
//! recurrent activations cross windows, gradients do not. At an update the
//! previous state is retained under the prior weights, as in online TBPTT.
//! The exact developmental objective and partition remain frozen on resume.
use super::*;

const DOMAIN_FIT:&str="control.development.sequence-fit";
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum Objective { MeanSquare, Huber{delta:f64} }
impl Objective{
    fn valid(&self)->bool{match *self{Self::MeanSquare=>true,Self::Huber{delta}=>delta.is_finite()&&delta>0.}}
    fn evaluate(&self,e:f64)->Result<(f64,f64),String>{
        let (loss,grad)=match *self{
            Self::MeanSquare=>(e*e,2.*e),
            Self::Huber{delta} if e.abs()>delta=>(delta*(e.abs()-0.5*delta),delta*e.signum()),
            Self::Huber{..}=>(0.5*e*e,e),
        };
        Ok((finite(loss)?,finite(grad)?))
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Observation{
    id:String,source_root:String,partition:String,
    input:Vec<Vec<f64>>,target:Vec<Vec<f64>>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Fit{
    model:SequenceModel,initial_revision:String,initial_updates:u64,
    observations:Vec<Observation>,selected:BTreeSet<String>,objective:Objective,
    #[serde(default)] output_scales:Vec<f64>,
    window:usize,epochs:u64,epoch:u64,observation:usize,offset:usize,
    hidden:Vec<Vec<f64>>,last_loss:Option<f64>,
}
fn validate_observations(m:&SequenceModel,obs:&[Observation],partition:&str,c:&AtomicBool)->Result<(),String>{
    let mut ids=BTreeSet::new();
    if obs.is_empty(){return Err("E_EVIDENCE: attributed sequence observations required".into());}
    for o in obs{
        stop(c)?;
        if o.id.trim().is_empty()||!ids.insert(&o.id)||o.source_root.trim().is_empty()||
            o.partition!=partition||o.input.is_empty()||o.input.len()!=o.target.len(){
            return Err("E_EVIDENCE: unique aligned sequence observations and partition required".into());
        }
        for (x,y) in o.input.iter().zip(&o.target){
            stop(c)?;
            if !input_valid(x,m.input_ports.len())||!input_valid(y,output_ports(m).len()){
                return Err("E_DOMAIN: sequence observation axes or finite domain".into());
            }
        }
    }
    Ok(())
}
fn scales_valid(m:&SequenceModel,scales:&[f64])->bool{
    scales.len()==output_ports(m).len()&&scales.iter().all(|v|v.is_finite()&&*v>0.)
}
fn selected_valid(m:&SequenceModel,selected:&BTreeSet<String>)->bool{
    !selected.is_empty()&&selected.iter().all(|id|m.layers.iter().flat_map(|l|&l.parameters).any(|p|&p.id==id&&p.trainable))
}
fn windows(n:usize,w:usize)->u64{(n/w+usize::from(n%w!=0)) as u64}
fn completed(s:&Fit)->Option<u64>{
    let each=s.observations.iter().try_fold(0u64,|a,o|a.checked_add(windows(o.input.len(),s.window)))?;
    let partial=s.observations.iter().take(s.observation).try_fold(0u64,|a,o|a.checked_add(windows(o.input.len(),s.window)))?;
    s.epoch.checked_mul(each)?.checked_add(partial)?.checked_add((s.offset/s.window) as u64)
}
fn validate_fit(s:&Fit,c:&AtomicBool)->Result<(),String>{
    validate_sequence(&s.model,c)?;validate_observations(&s.model,&s.observations,"fit",c)?;
    if s.window==0||s.epochs==0||s.epoch>s.epochs||s.observation>=s.observations.len()||
        s.offset>=s.observations[s.observation].input.len()||s.offset%s.window!=0||
        (s.epoch==s.epochs&&(s.observation!=0||s.offset!=0))||
        s.model.predecessor.as_ref()!=Some(&s.initial_revision)||s.initial_revision.is_empty()||
        !state_valid(&s.model,&s.hidden)||!selected_valid(&s.model,&s.selected)||!s.objective.valid()||
        !scales_valid(&s.model,&s.output_scales)||
        completed(s).and_then(|n|n.checked_add(s.initial_updates))!=Some(s.model.updates)||
        s.last_loss.is_some_and(|x|!x.is_finite()||x<0.){
        return Err("E_REVISION: fitting state, frozen objective or update cursor changed".into());
    }
    let per_epoch=s.observations.iter().try_fold(0u64,|sum,o|sum.checked_add(windows(o.input.len(),s.window))).ok_or("E_RESOURCE: acquisition extent")?;
    per_epoch.checked_mul(s.epochs).and_then(|n|n.checked_add(s.initial_updates)).ok_or("E_RESOURCE: acquisition lifetime extent")?;
    Ok(())
}
fn begin(q:&Value,c:&AtomicBool)->Result<Fit,String>{
    let mut model=open_sequence(&q["model"],c)?;
    let revision=q["model"]["digest"].as_str().ok_or("E_REVISION: sequence predecessor")?.to_owned();
    let selected=if let Some(v)=q.get("selectedParameters"){decode(v)?}else{
        model.layers.iter().flat_map(|l|&l.parameters).filter(|p|p.trainable).map(|p|p.id.clone()).collect()
    };
    let output_scales=if let Some(v)=q.get("outputScales"){decode(v)?}else{
        if output_ports(&model).iter().any(|p|p.unit!="1"){
            return Err("E_UNIT: explicitly supply positive outputScales in each output axis unit".into());
        }
        vec![1.;output_ports(&model).len()]
    };
    let initial_updates=model.updates;let hidden=zero_state(&model);
    model.predecessor=Some(revision.clone());
    let s=Fit{model,initial_revision:revision,initial_updates,observations:decode(&q["observations"])?,
        selected,objective:decode(&q["objective"])?,output_scales,window:decode(&q["window"])?,epochs:decode(&q["epochs"])?,
        epoch:0,observation:0,offset:0,hidden,last_loss:None};
    validate_fit(&s,c)?;Ok(s)
}
// Gradients accumulate over one bounded window for all shared matrix slots.
// Future adjoints cross recurrent layers in reverse time, and ordinary
// upstream adjoints cross layers within the same time step.
fn gradients(m:&SequenceModel,input:&[Vec<f64>],target:&[Vec<f64>],initial:&[Vec<f64>],
    objective:&Objective,output_scales:&[f64],c:&AtomicBool)->Result<(Vec<Vec<f64>>,Vec<Vec<f64>>,f64),String>{
    if !scales_valid(m,output_scales){return Err("E_UNIT: invalid objective scales".into());}
    if input.is_empty()||input.len()!=target.len(){return Err("E_DOMAIN: complete acquisition window required".into());}
    let mut states=Vec::with_capacity(input.len().saturating_add(1));
    states.push(initial.to_vec());
    for x in input{
        let next=step(m,x,states.last().ok_or("E_INVARIANT: initial state")?,c)?;
        states.push(next);
    }
    let mut g:Vec<Vec<f64>>=m.layers.iter().map(|l|vec![0.;l.parameters.len()]).collect();
    let mut future=zero_state(m);
    let scale=(input.len() as f64)*(output_ports(m).len() as f64);
    let mut loss=0.;
    let last=m.layers.len()-1;
    for t in (0..input.len()).rev(){
        stop(c)?;
        let mut current=future;
        if !input_valid(&target[t],output_ports(m).len()){return Err("E_DOMAIN: target row".into());}
        for (j,&expected) in target[t].iter().enumerate(){
            let axis_scale=output_scales[j];
            let (l,d)=objective.evaluate(finite(finite(states[t+1][last][j]-expected)?/axis_scale)?)?;
            add(&mut loss,l/scale)?;
            add(&mut current[last][j],finite(d/axis_scale/scale)?)?;
        }
        future=zero_state(m);
        for i in (0..m.layers.len()).rev(){
            let layer=&m.layers[i];
            let x=if i==0{input[t].as_slice()}else{states[t+1][i-1].as_slice()};
            let stride=stride(x.len(),layer)?;
            for j in 0..layer.output_ports.len(){
                stop(c)?;
                let upstream=current[i][j];
                // Recompute the pre-residual activation in the same arithmetic
                // order; avoid cancellation from subtracting a large skip.
                let base=j*stride;let p=&layer.parameters[base..base+stride];
                let mut z=p[stride-1].value;
                for (k,v) in x.iter().enumerate(){z=finite(z+p[k].value*v)?;}
                if layer.recurrent{
                    for (k,v) in states[t][i].iter().enumerate(){z=finite(z+p[x.len()+k].value*v)?;}
                }
                let d=match layer.activation{Activation::Linear=>upstream,
                    Activation::Tanh=>finite(upstream*(1.-z.tanh().powi(2)))?};
                add(&mut g[i][base+stride-1],d)?;
                for (k,&v) in x.iter().enumerate(){
                    stop(c)?;add(&mut g[i][base+k],finite(d*v)?)?;
                    if i>0{
                        let skip=if layer.residual&&j==k{upstream}else{0.};
                        add(&mut current[i-1][k],finite(d*p[k].value+skip)?)?;
                    }
                }
                if layer.recurrent{
                    for (k,&v) in states[t][i].iter().enumerate(){
                        stop(c)?;let pos=x.len()+k;
                        add(&mut g[i][base+pos],finite(d*v)?)?;
                        add(&mut future[i][k],finite(d*p[pos].value)?)?;
                    }
                }
            }
        }
    }
    Ok((g,states.pop().ok_or("E_INVARIANT: terminal state")?,loss))
}
fn fit_window(s:&mut Fit,end:usize,c:&AtomicBool)->Result<(),String>{
    let o=&s.observations[s.observation];
    let (g,hidden,loss)=gradients(&s.model,&o.input[s.offset..end],&o.target[s.offset..end],&s.hidden,&s.objective,&s.output_scales,c)?;
    let mut next=s.model.layers.clone();
    let a=&s.model.optimizer;
    for (layer,gradient) in next.iter_mut().zip(g){
        for (p,g) in layer.parameters.iter_mut().zip(gradient){
            stop(c)?;
            if !p.trainable||!s.selected.contains(&p.id){continue;}
            p.clock=p.clock.checked_add(1).ok_or("E_RESOURCE: sequence Adam clock")?;
            p.first=finite(a.beta1*p.first+(1.-a.beta1)*g)?;
            p.second=finite(a.beta2*p.second+(1.-a.beta2)*g*g)?;
            let t=p.clock as f64;
            let f=finite(p.first/(1.-a.beta1.powf(t)))?;
            let v=finite(p.second/(1.-a.beta2.powf(t)))?;
            p.value=finite(p.value-a.learning_rate*f/(v.sqrt()+a.epsilon))?;
        }
    }
    let updates=s.model.updates.checked_add(1).ok_or("E_RESOURCE: sequence update count")?;
    stop(c)?;
    s.model.layers=next;s.model.updates=updates;s.model.source_roots.insert(o.source_root.clone());
    s.hidden=hidden;s.last_loss=Some(loss);s.offset=end;
    if end==o.input.len(){
        s.offset=0;s.observation+=1;s.hidden=zero_state(&s.model);
        if s.observation==s.observations.len(){s.observation=0;s.epoch+=1;}
    }
    Ok(())
}
pub(super) fn fit(q:&Value,c:&AtomicBool)->Result<Value,String>{
    let mut s=if q["operation"]=="cognition.development.numerical.sequence.fit.resume"{
        if ["model","observations","selectedParameters","objective","outputScales","window","epochs"].iter().any(|k|q.get(*k).is_some()){
            return Err("E_REVISION: cannot replace sequence fit scope on resume".into());
        }
        let state:String=unseal(DOMAIN_FIT,&q["checkpoint"])?;
        let s:Fit=serde_json::from_str(&state).map_err(|e|format!("E_SCHEMA: fit state: {e}"))?;
        // Previously emitted dimensionless fit cursors retain their original
        // objective scale. A dimensional legacy cursor cannot be reinterpreted.
        let mut s=s;
        if s.output_scales.is_empty()&&output_ports(&s.model).iter().all(|p|p.unit=="1"){
            s.output_scales=vec![1.;output_ports(&s.model).len()];
        }
        validate_fit(&s,c)?;s
    }else{begin(q,c)?};
    let before=s.model.updates;let mut spent=0u64;let mut blocker=json!({"kind":"renewable-step-grant"});
    let per_row=row_cost(&s.model).saturating_mul(8);
    let axes=s.model.layers.iter().fold(0u64,|a,l|a.saturating_add(l.output_ports.len() as u64));
    let parameters=s.model.layers.iter().fold(0u64,|a,l|a.saturating_add(l.parameters.len() as u64));
    let encoded=encode_exact(&s)?.len() as u64;
    let base_resident=encoded.saturating_mul(16).saturating_add(parameters.saturating_mul(96));
    let max_steps=q["grant"]["steps"].as_u64().unwrap_or(32);
    while s.epoch<s.epochs&&s.model.updates-before<max_steps{
        let end=s.offset.saturating_add(s.window).min(s.observations[s.observation].input.len());
        let n=(end-s.offset) as u64;
        let required=n.saturating_mul(per_row).saturating_add(parameters.saturating_mul(64));
        let resident=base_resident.saturating_add(axes.saturating_mul(n.saturating_add(4)).saturating_mul(16));
        if resident>memory(q){blocker=json!({"kind":"window-memory-grant","requestedMemoryBytes":resident});break;}
        if work(q).saturating_sub(spent)<required{
            if spent==0{blocker=json!({"kind":"primitive-grant","requestedPrimitiveWork":required});}break;
        }
        match fit_window(&mut s,end,c){
            Ok(())=>spent=checked_total(spent,required)?,
            Err(e) if e.starts_with("E_CANCELLED")=>{blocker=json!({"kind":"interrupted"});break;},
            Err(e)=>return Err(e),
        }
    }
    let complete=s.epoch==s.epochs;
    let checkpoint=sealed(DOMAIN_FIT,&encode_exact(&s)?)?;
    if resident_bytes(&checkpoint)?.saturating_mul(4)>memory(q){return Err("E_RESOURCE: sequence fit cursor residency".into());}
    Ok(json!({"state":if complete{"completed"}else{"suspended"},"complete":complete,"objectiveComplete":false,
        "model":if complete{seal_model(&s.model)?}else{Value::Null},"checkpoint":checkpoint,
        "progress":{"zeroProgress":s.model.updates==before,"windowsThisGrant":s.model.updates-before,"epoch":s.epoch,
            "observationCursor":s.observation,"rowCursor":s.offset,"updatesTotal":s.model.updates,"lastPreUpdateLoss":s.last_loss},
        "receipt":{"admissionUnitsThisGrant":spent,"objective":s.objective,"outputScales":s.output_scales,"gradientBoundary":"truncated_bptt",
            "stateAcrossUpdates":"retained_prior_weights","physicalMemoryMeasured":false},
        "blocker":if complete{Value::Null}else{blocker},"independentQualification":false,"activationAuthorized":false}))
}

// Append a trainable zero residual on exact predecessor output axes. A
// mathematically neutral successor does not need to discard inherited moments.
// The new layer has its own identity, parameter clocks and source lineage.
pub(super) fn grow(q:&Value,c:&AtomicBool)->Result<Value,String>{
    let mut m=open_sequence(&q["model"],c)?;
    let prior=q["model"]["digest"].as_str().ok_or("E_REVISION: sequence predecessor")?.to_owned();
    let id=q["layerId"].as_str().filter(|s|!s.trim().is_empty()).ok_or("E_TYPE: successor layer identity")?.to_owned();
    let sources=roots(&q["sourceRoots"])?;
    if sources.is_empty()||m.layers.iter().any(|l|l.id==id){return Err("E_PROVENANCE: unique successor layer and source roots".into());}
    let axes=output_ports(&m).to_vec();
    let recurrent=q["recurrent"].as_bool().ok_or("E_TYPE: explicit recurrent policy")?;
    let mut layer=Layer{id:id.clone(),output_ports:axes.clone(),activation:Activation::Linear,recurrent,residual:true,parameters:Vec::new(),coefficient_units:Vec::new()};
    let n=stride(axes.len(),&layer)?.checked_mul(axes.len()).ok_or("E_RESOURCE: successor extent")?;
    if (n as u64).saturating_mul(512)>memory(q)||(n as u64).saturating_mul(16)>work(q){
        return Err("E_RESOURCE: sequence successor grant".into());
    }
    let mut selected=Vec::with_capacity(n);
    for j in 0..n{
        stop(c)?;
        let pid=format!("{id}:parameter:{j}");
        selected.push(pid.clone());
        layer.parameters.push(Parameter{id:pid,value:0.,trainable:true,first:0.,second:0.,clock:0});
    }
    if axes.iter().any(|p|p.unit!="1"){layer.coefficient_units=coefficient_units(&axes,&layer);}
    m.layers.push(layer);m.predecessor=Some(prior);m.source_roots.extend(sources);validate_sequence(&m,c)?;
    let result=seal_model(&m)?;
    if resident_bytes(&result)?.saturating_mul(4)>memory(q){return Err("E_RESOURCE: successor residency".into());}
    Ok(json!({"state":"candidate","model":result,"selectedParameters":selected,"preservation":"finite neutral residual; signed zero and resource effects excluded",
        "objectiveComplete":false,"independentQualification":false,"activationAuthorized":false}))
}
#[cfg(test)]
mod tests{
    use super::*;
    use super::super::tests::model;
    #[test]
    fn recurrent_window_gradient_matches_finite_difference(){
        let c=AtomicBool::new(false);let mut m=model();
        m.layers[0].activation=Activation::Tanh;m.layers[0].parameters[0].value=0.25;m.layers[0].parameters[1].value=0.4;
        let input=vec![vec![0.4],vec![-0.7],vec![0.9]];
        let target=vec![vec![0.3],vec![0.2],vec![0.6]];
        let initial=zero_state(&m);
        let (g,_,_)=gradients(&m,&input,&target,&initial,&Objective::MeanSquare,&[1.],&c).unwrap();
        for j in 0..m.layers[0].parameters.len(){
            let mut probe=m.clone();probe.layers[0].parameters[j].value+=1e-6;
            let high=gradients(&probe,&input,&target,&initial,&Objective::MeanSquare,&[1.],&c).unwrap().2;
            probe.layers[0].parameters[j].value-=2e-6;
            let low=gradients(&probe,&input,&target,&initial,&Objective::MeanSquare,&[1.],&c).unwrap().2;
            assert!((g[0][j]-(high-low)/2e-6).abs()<1e-6);
        }
    }
    #[test]
    fn exact_window_resume_freezing_and_neutral_growth(){
        let c=AtomicBool::new(false);let m=model();
        let base=seal_model(&m).unwrap();
        let expanded=grow(&json!({"model":base,"layerId":"residual","recurrent":true,"sourceRoots":["growth"]}),&c).unwrap();
        let next=open_sequence(&expanded["model"],&c).unwrap();
        assert_eq!(step(&m,&[0.3],&zero_state(&m),&c).unwrap()[0],step(&next,&[0.3],&zero_state(&next),&c).unwrap()[1]);
        let q=json!({"operation":"cognition.development.numerical.sequence.fit","model":expanded["model"],
            "observations":[{"id":"a","sourceRoot":"new","partition":"fit","input":[[1.],[2.],[3.]],"target":[[2.],[6.],[12.]]}],
            "selectedParameters":expanded["selectedParameters"],"objective":{"kind":"huber","delta":1.0},"window":2,"epochs":3,
            "grant":{"steps":1}});
        let mut r=fit(&q,&c).unwrap();
        while r["complete"]==false{r=fit(&json!({"operation":"cognition.development.numerical.sequence.fit.resume","checkpoint":r["checkpoint"],
            "grant":{"steps":1}}),&c).unwrap();}
        let mut direct=q;direct["grant"]["steps"]=json!(20);
        let whole=fit(&direct,&c).unwrap();
        assert_eq!(r["model"],whole["model"]);
        let trained=open_sequence(&r["model"],&c).unwrap();
        assert_eq!(encode(&trained.layers[0]).unwrap(),encode(&m.layers[0]).unwrap());
        assert_eq!(trained.updates,6);
        assert!(trained.layers[1].parameters.iter().any(|p|p.value!=0.));
    }
}
