//! Compact, variable-length numerical blocks in the existing candidate
//! mechanism boundary. No scalar graph is expanded per time step. A cursor
//! retains recurrent activations, not a time-unrolled tape. The signed
//! registry still owns qualification; this module has no effect authority.
use super::*;
mod training;
mod migration;
mod comparison;

const SCHEMA:&str="asterion.control.sequence-model/1";
const DOMAIN:&str="control.development.sequence-model";
const FAMILY:&str="asterion.control.numerical-mechanism/1";
const CURSOR:&str="control.development.sequence-execution";

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all="snake_case")]
enum Activation { Linear, Tanh }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Layer {
    id:String,
    output_ports:Vec<Port>,
    activation:Activation,
    recurrent:bool,
    #[serde(default)]
    residual:bool,
    // Output-major affine coefficients, including recurrent inputs and bias
    // last. Each slot has a persistent identity and its own Adam clock.
    parameters:Vec<Parameter>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    coefficient_units:Vec<CoefficientUnit>,
}

// Unit symbols are identity-bearing. A ratio is structural, not a string
// expression, and this lane does not implicitly convert unlike units.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct CoefficientUnit { numerator:String, denominator:String }

fn coefficient_units(input:&[Port],layer:&Layer)->Vec<CoefficientUnit>{
    let mut result=Vec::new();
    for out in &layer.output_ports{
        for p in input.iter().chain(layer.output_ports.iter().filter(|_|layer.recurrent)){
            result.push(CoefficientUnit{numerator:out.unit.clone(),denominator:p.unit.clone()});
        }
        result.push(CoefficientUnit{numerator:out.unit.clone(),denominator:"1".into()});
    }
    result
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct SequenceModel {
    schema:String,
    input_ports:Vec<Port>,
    layers:Vec<Layer>,
    optimizer:Adam,
    updates:u64,
    source_roots:BTreeSet<String>,
    predecessor:Option<String>,
}

fn stride(input:usize, layer:&Layer)->Result<usize,String>{
    input.checked_add(if layer.recurrent {layer.output_ports.len()} else {0})
        .and_then(|n|n.checked_add(1)).ok_or_else(||"E_RESOURCE: sequence affine extent".into())
}
fn output_ports(m:&SequenceModel)->&[Port]{
    &m.layers.last().expect("validated nonempty sequence architecture").output_ports
}
fn validate_sequence(m:&SequenceModel,cancel:&AtomicBool)->Result<(),String>{
    if m.schema!=SCHEMA||!ports(&m.input_ports)||m.layers.is_empty()||
       m.source_roots.is_empty()||m.source_roots.iter().any(|r|r.trim().is_empty())||
       m.predecessor.as_ref().is_some_and(|p|p.is_empty()){
        return Err("E_TYPE: typed sequence architecture and source roots required".into());
    }
    let a=&m.optimizer;
    if !(a.learning_rate.is_finite()&&a.learning_rate>0.&&(0.0..1.0).contains(&a.beta1)&&
         (0.0..1.0).contains(&a.beta2)&&a.epsilon.is_finite()&&a.epsilon>0.){
        return Err("E_TYPE: compatible Adam policy required".into());
    }
    let mut ids=BTreeSet::new();
    let mut parameter_ids=BTreeSet::new();
    let mut previous=&m.input_ports;
    for layer in &m.layers{
        stop(cancel)?;
        if layer.id.trim().is_empty()||!ids.insert(&layer.id)||!ports(&layer.output_ports)||
            (layer.activation==Activation::Tanh&&layer.output_ports.iter().any(|p|p.unit!="1"))||
            (layer.residual&&previous!=&layer.output_ports)||
            stride(previous.len(),layer)?.checked_mul(layer.output_ports.len())!=Some(layer.parameters.len()){
            return Err("E_SHAPE: sequence layer axes, units, identities or extent".into());
        }
        let dimensionless=previous.iter().chain(&layer.output_ports).all(|p|p.unit=="1");
        if !(dimensionless&&layer.coefficient_units.is_empty())&&layer.coefficient_units!=coefficient_units(previous,layer){
            return Err("E_UNIT: explicit affine coefficient ratios must match exact input, recurrent and output axes".into());
        }
        for p in &layer.parameters{
            stop(cancel)?;
            if p.id.trim().is_empty()||!parameter_ids.insert(&p.id)||!p.value.is_finite()||
                !p.first.is_finite()||!p.second.is_finite()||p.second<0.||p.clock>m.updates||
                (p.clock==0&&(p.first!=0.||p.second!=0.)){
                return Err("E_INCOMPATIBLE: parameter identity or optimizer history".into());
            }
        }
        previous=&layer.output_ports;
    }
    Ok(())
}
fn encode_exact<T:Serialize>(v:&T)->Result<String,String>{
    serde_json::to_string(v).map_err(|e|format!("E_SCHEMA: sequence encoding: {e}"))
}
fn decode_exact<T:serde::de::DeserializeOwned>(v:&Value)->Result<T,String>{
    serde_json::from_str(v.as_str().ok_or("E_SCHEMA: exact sequence representation")?)
        .map_err(|e|format!("E_SCHEMA: sequence decoding: {e}"))
}
fn seal_model(m:&SequenceModel)->Result<Value,String>{sealed(DOMAIN,&encode_exact(m)?)}
fn open_sequence(v:&Value,cancel:&AtomicBool)->Result<SequenceModel,String>{
    let s:String=unseal(DOMAIN,v)?;
    let m:SequenceModel=serde_json::from_str(&s).map_err(|e|format!("E_SCHEMA: sequence model: {e}"))?;
    validate_sequence(&m,cancel)?;
    Ok(m)
}
fn zero_state(m:&SequenceModel)->Vec<Vec<f64>>{
    m.layers.iter().map(|l|vec![0.;l.output_ports.len()]).collect()
}
fn state_valid(m:&SequenceModel,state:&[Vec<f64>])->bool{
    state.len()==m.layers.len()&&state.iter().zip(&m.layers).all(|(v,l)|input_valid(v,l.output_ports.len()))
}
fn step(m:&SequenceModel,row:&[f64],state:&[Vec<f64>],cancel:&AtomicBool)->Result<Vec<Vec<f64>>,String>{
    if !input_valid(row,m.input_ports.len())||!state_valid(m,state){
        return Err("E_DOMAIN: sequence row or recurrent state".into());
    }
    let mut next:Vec<Vec<f64>>=Vec::with_capacity(m.layers.len());
    for (i,l) in m.layers.iter().enumerate(){
        stop(cancel)?;
        let x=if i==0{row}else{next[i-1].as_slice()};
        let width=l.output_ports.len();
        let stride=stride(x.len(),l)?;
        let mut y=Vec::with_capacity(width);
        for (j,p) in l.parameters.chunks_exact(stride).enumerate(){
            stop(cancel)?;
            let mut z=p[stride-1].value;
            for (k,v) in x.iter().enumerate(){stop(cancel)?;z=finite(z+p[k].value*v)?;}
            if l.recurrent{
                for (k,v) in state[i].iter().enumerate(){stop(cancel)?;z=finite(z+p[x.len()+k].value*v)?;}
            }
            z=match l.activation{Activation::Linear=>z,Activation::Tanh=>z.tanh()};
            if l.residual{z=finite(z+x[j])?;}
            y.push(z);
        }
        next.push(y);
    }
    Ok(next)
}
fn row_cost(m:&SequenceModel)->u64{
    m.layers.iter().fold(0u64,|sum,l|sum.saturating_add((l.parameters.len() as u64).saturating_mul(16))
        .saturating_add((l.output_ports.len() as u64).saturating_mul(16))).max(1)
}
fn build(id:&str,m:&SequenceModel,consumer:&Value)->Result<Value,String>{
    if id.trim().is_empty(){return Err("E_TYPE: sequence mechanism id".into());}
    let mut sources=m.source_roots.clone();
    let mut dependencies=json!([]);
    let mut output=json!("array");
    if !consumer.is_null(){
        let analysis=validate_mechanism(consumer)?;
        if consumer["contract"]["numericInputPorts"]!=encode(&output_ports(m))?||
            consumer["contract"]["inputTypes"]["/numeric"]!="array"||
            !analysis["inputPaths"].as_array().is_some_and(|a|a.iter().any(|v|
                v.as_str().is_some_and(|s|s=="/numeric"||s.starts_with("/numeric/")))){
            return Err("E_INCOMPATIBLE: sequence readout consumer requires identical typed output axes".into());
        }
        sources.extend(roots(&consumer["sourceRoots"])?);
        dependencies=consumer["dependencies"].clone();
        output=consumer["contract"]["outputType"].clone();
    }
    let program=json!({"sequenceJson":encode_exact(m)?,"consumer":consumer});
    let mut body=json!({"schema":FAMILY,"id":id,"programDigest":digest("control.numerical.executable",&program)?,
        "program":program,"contract":{"inputTypes":{"":"array"},"numericInputPorts":m.input_ports,
        "numericOutputPorts":output_ports(m),"outputType":output,"consumerContract":consumer["contract"],
        "representation":"ordered-finite-binary64-sequence/1","readout":"last_row","initialState":"zero"},
        "sourceRoots":sources,"dependencies":dependencies,"predecessor":m.predecessor});
    body["revision"]=json!(digest("control.numerical.mechanism",&body)?);
    Ok(body)
}
pub(super) fn applies(v:&Value)->bool{v["schema"]==FAMILY&&v["program"].get("sequenceJson").is_some()}
fn unpack(v:&Value,limit:u64,cancel:&AtomicBool)->Result<SequenceModel,String>{
    let s=v["program"]["sequenceJson"].as_str().ok_or("E_SCHEMA: sequence executable")?;
    if (s.len() as u64).saturating_mul(32)>limit{return Err("E_RESOURCE: sequence model resident grant".into());}
    let m:SequenceModel=serde_json::from_str(s).map_err(|e|format!("E_SCHEMA: sequence executable: {e}"))?;
    validate_sequence(&m,cancel)?;
    if build(v["id"].as_str().ok_or("E_TYPE: sequence mechanism id")?,&m,&v["program"]["consumer"])?!=*v{
        return Err("E_INTEGRITY: sequence executable body changed".into());
    }
    Ok(m)
}
pub(super) fn prepare_package(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mechanism=if let Some(v)=q.get("mechanism"){
        unpack(v,memory(q),cancel)?;v.clone()
    }else{
        let m=open_sequence(&q["model"],cancel)?;
        build(q["id"].as_str().ok_or("E_TYPE: mechanism id")?,&m,&q["consumer"])?
    };
    if resident_bytes(&mechanism)?.saturating_mul(8)>memory(q){return Err("E_RESOURCE: sequence package residency".into());}
    Ok(json!({"state":"prepared","mechanism":mechanism,"objectiveComplete":false,
        "independentQualification":false,"activationAuthorized":false}))
}
fn row(v:&Value,n:usize)->Result<Vec<f64>,String>{
    let x:Vec<f64>=decode(v)?;
    if !input_valid(&x,n){return Err("E_DOMAIN: sequence row has wrong axes or nonfinite value".into());}
    Ok(x)
}
fn normalized_cursor(cp:&Value)->Result<Value,String>{
    let mut s=cp["state"].clone();
    // Android may transport integral f64s as integers. Exact original JSON is
    // retained in the authenticated cursor; the visible input must still
    // describe the same numerical sequence for the host's scope check.
    let original:Value=decode_exact(&s["inputJson"])?;
    let a=original.as_array().ok_or("E_TYPE: sequence original rows")?;
    let b=s["input"].as_array().ok_or("E_TYPE: sequence visible rows")?;
    let equal_rows=|x:&Value,y:&Value|->bool{
        match (x.as_array(),y.as_array()){
            (Some(x),Some(y))=>x.len()==y.len()&&x.iter().zip(y).all(|(u,v)|
                u.as_f64().zip(v.as_f64()).is_some_and(|(u,v)|u.is_finite()&&v.is_finite()&&u==v)),
            _=>false,
        }
    };
    if a.len()!=b.len()||a.iter().zip(b).any(|(x,y)|!equal_rows(x,y)){
        return Err("E_REVISION: sequence input changed".into());
    }
    s["input"]=original;
    if cp["digest"]!=digest(CURSOR,&s)?{return Err("E_INTEGRITY: sequence cursor changed".into());}
    Ok(s)
}
fn checked_total(a:u64,b:u64)->Result<u64,String>{a.checked_add(b).ok_or_else(||"E_RESOURCE: sequence receipt overflow".into())}
pub(super) fn run(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    admit(q)?;
    let (mut state,m)=if let Some(cp)=q.get("checkpoint"){
        if q.get("input").is_some()||q.get("mechanism").is_some(){return Err("E_REVISION: frozen sequence invocation".into());}
        let state=normalized_cursor(cp)?;
        let m=unpack(&state["mechanism"],memory(q),cancel)?;
        (state,m)
    }else{
        let m=unpack(&q["mechanism"],memory(q),cancel)?;
        let state=json!({"mechanism":q["mechanism"],"input":q["input"],"inputJson":encode_exact(&q["input"])?,
            "hiddenJson":encode_exact(&zero_state(&m))?,"cursor":0,"transitions":0,"primitiveWork":0,"childJson":null});
        (state,m)
    };
    let mut hidden:Vec<Vec<f64>>=decode_exact(&state["hiddenJson"])?;
    let count=state["input"].as_array().ok_or("E_TYPE: sequence is an array of rows")?.len();
    let mut cursor:usize=decode(&state["cursor"])?;
    let unit=row_cost(&m);
    let initial_steps=state["transitions"].as_u64().ok_or("E_INTEGRITY: sequence transition count")?;
    let initial_work=state["primitiveWork"].as_u64().ok_or("E_INTEGRITY: sequence work count")?;
    if count==0||cursor>count||!state_valid(&m,&hidden){return Err("E_REVISION: invalid sequence cursor".into());}
    let mut child:Option<Value>=if state["childJson"].is_null(){None}else{Some(decode_exact(&state["childJson"])?)};
    let producer=|h:&[Vec<f64>],s:&Value|->Result<Value,String>{
        Ok(json!({"numeric":h.last().ok_or("E_INVARIANT: missing readout")?,
            "numericalRevision":seal_model(&m)?["digest"],"sourceRoots":s["mechanism"]["sourceRoots"]}))
    };
    let base_work=(cursor as u64).checked_mul(unit).ok_or("E_RESOURCE: sequence work extent")?;
    let child_steps=if let Some(v)=&child{
        let c=&v["state"];
        if cursor!=count||state["mechanism"]["program"]["consumer"].is_null()||
            c["mechanism"]!=state["mechanism"]["program"]["consumer"]||c["input"]!=producer(&hidden,&state)?{
            return Err("E_REVISION: sequence consumer cursor changed".into());
        }
        c["transitions"].as_u64().ok_or("E_INTEGRITY: child steps")?
    }else{0};
    let child_work=match &child{Some(v)=>v["state"]["primitiveWork"].as_u64().ok_or("E_INTEGRITY: child work")?,None=>0};
    if initial_steps!=checked_total(cursor as u64,child_steps)?||initial_work!=checked_total(base_work,child_work)?{
        return Err("E_INTEGRITY: sequence receipt changed".into());
    }
    let steps=q["grant"]["steps"].as_u64().unwrap_or(512);
    let allowance=work(q);
    if steps==0||allowance==0||memory(q)==0{return Err("E_RESOURCE: positive sequence grant required".into());}
    let mut local_steps=0;
    let mut local_work=0;
    let mut blocker=json!({"kind":"renewable-step-grant"});
    while cursor<count&&local_steps<steps&&allowance.saturating_sub(local_work)>=unit{
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
        let x=row(&state["input"][cursor],m.input_ports.len())?;
        match step(&m,&x,&hidden,cancel){
            Ok(next)=>hidden=next,
            Err(e) if e.starts_with("E_CANCELLED")=>{blocker=json!({"kind":"interrupted"});break;},
            Err(e)=>return Err(e),
        }
        cursor+=1;local_steps+=1;local_work+=unit;
    }
    if cursor<count&&local_steps==0&&allowance<unit{blocker=json!({"kind":"primitive-grant","requestedPrimitiveWork":unit});}
    let mut complete=cursor==count&&state["mechanism"]["program"]["consumer"].is_null();
    let mut result=if complete{json!(hidden.last())}else{Value::Null};
    let mut child_receipt=Value::Null;
    let mut child_terminal=None;
    if cursor==count&&!complete&&!cancel.load(Ordering::Acquire)&&steps>local_steps&&allowance>local_work{
        let mut request=if let Some(v)=child.take(){json!({"checkpoint":v})}else{
            json!({"mechanism":state["mechanism"]["program"]["consumer"],"input":producer(&hidden,&state)?})
        };
        request["grant"]=json!({"steps":steps-local_steps,"primitiveWork":allowance-local_work,"memoryBytes":memory(q)/2});
        let mut out=execute_mechanism(&request,cancel)?;
        let cp=out.as_object_mut().and_then(|o|o.remove("checkpoint")).ok_or("E_INVARIANT: missing sequence consumer cursor")?;
        child_receipt=out["receipt"].clone();
        let s=child_receipt["nativeStepsThisGrant"].as_u64().ok_or("E_INTEGRITY: child step receipt")?;
        let w=child_receipt["primitiveWorkThisGrant"].as_u64().ok_or("E_INTEGRITY: child work receipt")?;
        local_steps=checked_total(local_steps,s)?;local_work=checked_total(local_work,w)?;
        if local_steps>steps||local_work>allowance{return Err("E_RESOURCE: sequence consumer exceeded grant".into());}
        complete=out["state"]=="completed"&&out["outputTypeSatisfied"]==true;
        if !complete&&out["state"]!="suspended"{
            child_terminal=Some(if out["state"]=="contract-failed"{"contract-failed"}else{"blocked"});
        }
        result=out["result"].clone();
        if !complete{blocker=out["blocker"].clone();}
        child=Some(cp);
    }
    state["cursor"]=json!(cursor);
    state["hiddenJson"]=json!(encode_exact(&hidden)?);
    state["childJson"]=match child{Some(v)=>json!(encode_exact(&v)?),None=>Value::Null};
    state["transitions"]=json!(checked_total(initial_steps,local_steps)?);
    state["primitiveWork"]=json!(checked_total(initial_work,local_work)?);
    let checkpoint=sealed(CURSOR,&state)?;
    if resident_bytes(&checkpoint)?.saturating_mul(4)>memory(q){return Err("E_RESOURCE: sequence cursor residency".into());}
    Ok(json!({"state":if complete{"completed"}else{child_terminal.unwrap_or("suspended")},"complete":complete||child_terminal==Some("contract-failed"),"objectiveComplete":false,
        "result":if complete{result}else{Value::Null},"outputTypeSatisfied":complete,
        "mechanismRevision":state["mechanism"]["revision"],"programDigest":state["mechanism"]["programDigest"],
        "inputDigest":digest("control.development.input",&state["input"])?,"sourceRoots":state["mechanism"]["sourceRoots"],
        "outputPorts":output_ports(&m),"checkpoint":checkpoint,
        "progress":{"zeroProgress":local_steps==0&&local_work==0,"rowsCompleted":cursor,"rowsRequired":count},
        "receipt":{"nativeStepsTotal":state["transitions"],"nativeStepsThisGrant":local_steps,
            "primitiveWorkTotal":state["primitiveWork"],"primitiveWorkThisGrant":local_work,
            "compactSequence":true,"physicalMemoryMeasured":false,"childReceipt":child_receipt},
        "blocker":if complete{Value::Null}else{blocker},"independentQualification":false,"activationAuthorized":false}))
}
pub(super) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    match q["operation"].as_str().unwrap_or(""){
        "cognition.development.numerical.sequence.prepare"=>{
            let m:SequenceModel=decode(&q["model"])?;
            validate_sequence(&m,cancel)?;
            if m.updates!=0||m.predecessor.is_some(){return Err("E_REVISION: fresh sequence model cannot import history".into());}
            Ok(json!({"state":"prepared","model":seal_model(&m)?,"objectiveComplete":false,
                "independentQualification":false,"activationAuthorized":false}))
        },
        "cognition.development.numerical.sequence.package"=>prepare_package(q,cancel),
        "cognition.development.numerical.sequence.fit"|"cognition.development.numerical.sequence.fit.resume"=>training::fit(q,cancel),
        "cognition.development.numerical.sequence.grow"=>training::grow(q,cancel),
        "cognition.development.numerical.sequence.migrate"=>migration::migrate(q,cancel),
        "cognition.development.numerical.sequence.compare"|"cognition.development.numerical.sequence.compare.resume"=>comparison::execute(q,cancel),
        _=>Err("E_UNSUPPORTED: sequence development operation".into()),
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    fn port(id:&str)->Port{Port{id:id.into(),meaning:id.into(),unit:"1".into()}}
    fn parameter(id:&str,value:f64)->Parameter{Parameter{id:id.into(),value,trainable:true,first:0.,second:0.,clock:0}}
    pub(super) fn model()->SequenceModel{
        SequenceModel{schema:SCHEMA.into(),input_ports:vec![port("input")],
            layers:vec![Layer{id:"accumulate".into(),output_ports:vec![port("sum")],
                activation:Activation::Linear,recurrent:true,residual:false,
                parameters:vec![parameter("x",1.),parameter("h",1.),parameter("b",0.)],coefficient_units:vec![]}],
            optimizer:Adam{learning_rate:0.01,beta1:0.9,beta2:0.999,epsilon:1e-8},
            updates:0,source_roots:BTreeSet::from(["development".into()]),predecessor:None}
    }
    #[test]
    fn exact_variable_length_recurrent_execution_and_host_resume(){
        let c=AtomicBool::new(false);
        let m=model();
        let body=build("accumulate",&m,&Value::Null).unwrap();
        let q=json!({"operation":"cognition.development.mechanism.execute","mechanism":body,
            "input":[[1.],[2.],[-4.],[7.]],"grant":{"steps":1}});
        let mut first=crate::dispatch(q.clone()).unwrap();
        assert_eq!(first["state"],"suspended");
        for _ in 0..3{
            let rq=json!({"operation":"cognition.development.mechanism.resume","checkpoint":first["checkpoint"],"grant":{"steps":1}});
            assert!(crate::dispatch(rq.clone()).is_err());
            first=crate::dispatch_host(rq).unwrap();
        }
        assert_eq!(first["result"],json!([6.]));
        let mut direct=q;direct["grant"]["steps"]=json!(8);
        let direct=crate::dispatch(direct).unwrap();
        assert_eq!(direct["result"],first["result"]);
        assert_eq!(direct["receipt"]["primitiveWorkTotal"],first["receipt"]["primitiveWorkTotal"]);
        let mut invalid=json!({"checkpoint":first["checkpoint"]});
        invalid["checkpoint"]["state"]["cursor"]=json!(1);
        assert!(run(&invalid,&c).is_err());
        assert_eq!(m.layers[0].parameters.len(),3);
    }
    #[test]
    fn incompatible_axes_and_consumer_are_rejected(){
        let c=AtomicBool::new(false);
        let mut m=model();m.layers[0].activation=Activation::Tanh;m.layers[0].output_ports[0].unit="m".into();
        assert!(validate_sequence(&m,&c).is_err());
        let m=model();
        let consumer=crate::cognition::development::make_mechanism(&json!({"id":"readout",
            "program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":{"op":"input","path":"/numeric"}},
            "contract":{"numericInputPorts":output_ports(&m),"inputTypes":{"/numeric":"array"},"outputType":"array"},"sourceRoots":["consumer"]})).unwrap();
        let body=build("hybrid",&m,&consumer).unwrap();
        let result=run(&json!({"mechanism":body,"input":[[3.],[4.]]}),&c).unwrap();
        assert_eq!(result["result"],json!([7.]));
        let mut changed=m;changed.layers[0].output_ports[0].meaning="different".into();
        assert!(build("hybrid",&changed,&consumer).is_err());
    }
}
