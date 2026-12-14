//! Compose trained numerical stages on the original differentiable tape.
//! Only values are adapted. A changed objective never inherits a moment by
//! matching a parameter name, index or tensor shape.
use super::*;

fn ratio(from:&str,to:&str)->Result<f64,String>{
    if from==to{return Ok(1.0);}
    let scale=|u:&str|match u{
        "ms"=>Some((0,1.)),"s"=>Some((0,1000.)),"min"=>Some((0,60000.)),"h"=>Some((0,3600000.)),
        "mm"=>Some((1,1.)),"cm"=>Some((1,10.)),"m"=>Some((1,1000.)),"km"=>Some((1,1000000.)),
        "mg"=>Some((2,1.)),"g"=>Some((2,1000.)),"kg"=>Some((2,1000000.)),
        "B"=>Some((3,1.)),"KiB"=>Some((3,1024.)),"MiB"=>Some((3,1048576.)),_=>None,
    };
    match (scale(from),scale(to)){
        (Some((a,x)),Some((b,y))) if a==b=>Ok(x/y),
        _=>Err("E_INCOMPATIBLE: no unit conversion for this meaning".into()),
    }
}
fn remap(op:Op,nodes:&[usize],parameters:&[usize])->Op{
    match op{
        Op::Input{..}|Op::Constant{..}=>op,
        Op::Parameter{slot}=>Op::Parameter{slot:parameters[slot]},
        Op::Add{left,right}=>Op::Add{left:nodes[left],right:nodes[right]},
        Op::Sub{left,right}=>Op::Sub{left:nodes[left],right:nodes[right]},
        Op::Mul{left,right}=>Op::Mul{left:nodes[left],right:nodes[right]},
        Op::Tanh{input}=>Op::Tanh{input:nodes[input]},
        Op::Sin{input}=>Op::Sin{input:nodes[input]},
    }
}
fn seal(q:&Value,m:&Model,mut report:Value,cancel:&AtomicBool)->Result<Value,String>{
    validate(m,cancel)?;
    report["model"]=sealed(MODEL_DOMAIN,m)?;
    report["state"]=json!("candidate");
    report["admissionUnitsPerRow"]=json!(cost(m));
    report["independentQualification"]=json!(false);
    report["activationAuthorized"]=json!(false);
    report["objectiveComplete"]=json!(false);
    if resident_bytes(&report)?.saturating_mul(4)>memory(q){return Err("E_RESOURCE: transferred model residency".into());}
    Ok(report)
}
pub(super) fn connect(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut m=open_model(&q["model"],cancel)?;
    let next=open_model(&q["downstream"],cancel)?;
    let predecessor=q["model"]["digest"].as_str().ok_or("E_REVISION: producer identity")?;
    let revision=q["downstream"]["digest"].as_str().ok_or("E_REVISION: consumer identity")?;
    let mapping=q["bindings"].as_object().ok_or("E_PORT: input id to output id mappings required")?;
    if mapping.len()!=next.input_ports.len(){return Err("E_SHAPE: every consumer input needs one binding".into());}
    let sources=roots(&q["sourceRoots"])?;
    if sources.is_empty(){return Err("E_PROVENANCE: adapter origin".into());}
    if cost(&m).saturating_add(cost(&next))>work(q){return Err("E_RESOURCE: numerical connection work".into());}
    // Mapping identity is in the new node and parameter namespace. Two
    // stages with the same local names must never alias by accident.
    let key=digest("control.numerical.connect",&json!([predecessor,revision,mapping]))?;
    let available:std::collections::BTreeMap<_,_>=m.output_ports.iter().enumerate().map(|(i,p)|(p.id.as_str(),i)).collect();
    let mut inputs=Vec::new();let mut adapters=Vec::new();
    for (slot,port) in next.input_ports.iter().enumerate(){
        stop(cancel)?;
        let name=mapping.get(&port.id).and_then(Value::as_str).ok_or("E_PORT: missing consumer binding")?;
        let source=*available.get(name).ok_or("E_PORT: unknown producer output")?;
        let old=&m.output_ports[source];
        if old.meaning!=port.meaning{return Err("E_INCOMPATIBLE: semantic port mismatch".into());}
        let scale=ratio(&old.unit,&port.unit)?;
        let mut input=m.outputs[source];
        if scale!=1.0{
            let scalar=m.nodes.len();
            m.nodes.push(Node{id:format!("{key}:scale:{slot}"),operation:Op::Constant{value:scale}});
            m.nodes.push(Node{id:format!("{key}:convert:{slot}"),operation:Op::Mul{left:input,right:scalar}});
            input=scalar+1;
        }
        inputs.push(input);
        adapters.push(json!({"from":old,"to":port,"factorDecimal":scale.to_string(),"approximateConversion":scale!=1.0}));
    }
    let mut parameters=Vec::new();let mut transfer=Vec::new();let mut selected=Vec::new();
    let retained=m.parameters.len();
    // The consumer's data distribution changes. Initialize fresh Adam
    // slots in the producer's policy and freeze the producer for refinement.
    for p in &mut m.parameters{stop(cancel)?;p.trainable=false;}
    for (slot,p) in next.parameters.iter().enumerate(){
        stop(cancel)?;
        let id=format!("{key}:p{slot}");
        if p.trainable{selected.push(id.clone());}
        transfer.push(json!({"prior":p.id,"id":id,"priorClock":p.clock,"clock":0}));
        parameters.push(m.parameters.len());
        m.parameters.push(Parameter{id,value:p.value,trainable:p.trainable,first:0.,second:0.,clock:0});
    }
    let mut nodes=Vec::new();
    for (i,n) in next.nodes.iter().enumerate(){
        stop(cancel)?;
        let index=match n.operation{
            Op::Input{slot}=>inputs[slot],
            op=>{
                let index=m.nodes.len();
                m.nodes.push(Node{id:format!("{key}:node:{i}"),operation:remap(op,&nodes,&parameters)});
                index
            }
        };
        nodes.push(index);
    }
    m.outputs=next.outputs.iter().map(|&i|nodes[i]).collect();
    m.output_ports=next.output_ports;
    m.source_roots.extend(next.source_roots);m.source_roots.extend(sources);
    m.predecessor=Some(predecessor.to_string());
    seal(q,&m,json!({"producerRevision":predecessor,"consumerRevision":revision,"bindings":adapters,
        "retainedFrozenParameters":retained,"consumerParameterMapping":transfer,"selectedParameters":selected,
        "consumerMomentsReset":true,"optimizerPolicy":"producer","preservation":"new output semantics require measurement"}),cancel)
}
pub(super) fn compact(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut m=open_model(&q["model"],cancel)?;
    if cost(&m)>work(q){return Err("E_RESOURCE: numerical compaction work".into());}
    let mut live=vec![false;m.nodes.len()];let mut used=vec![false;m.parameters.len()];
    for &i in &m.outputs{live[i]=true;}
    // Retain every declared input, even if a replaced branch was its last
    // reader. Changing the public domain requires a new qualified contract.
    for (i,n) in m.nodes.iter().enumerate().rev(){
        stop(cancel)?;
        if matches!(n.operation,Op::Input{..}){live[i]=true;}
        if !live[i]{continue;}
        match n.operation{
            Op::Add{left,right}|Op::Sub{left,right}|Op::Mul{left,right}=>{live[left]=true;live[right]=true;}
            Op::Tanh{input}|Op::Sin{input}=>live[input]=true,
            Op::Parameter{slot}=>used[slot]=true,
            _=>{}
        }
    }
    let mut parameters=vec![usize::MAX;used.len()];let mut nodes=vec![usize::MAX;live.len()];
    let mut retired=Vec::new();
    for (i,p) in std::mem::take(&mut m.parameters).into_iter().enumerate(){
        stop(cancel)?;
        if used[i]{parameters[i]=m.parameters.len();m.parameters.push(p);}else{retired.push(p.id);}
    }
    for (i,mut node) in std::mem::take(&mut m.nodes).into_iter().enumerate(){
        stop(cancel)?;if !live[i]{continue;}
        nodes[i]=m.nodes.len();node.operation=remap(node.operation,&nodes,&parameters);m.nodes.push(node);
    }
    for index in &mut m.outputs{*index=nodes[*index];}
    m.predecessor=Some(q["model"]["digest"].as_str().ok_or("E_REVISION: predecessor")?.to_owned());
    seal(q,&m,json!({"removedNodes":live.len()-m.nodes.len(),"retiredParameterIds":retired,
        "stableParameterClocks":true,"sourceClosureRetained":true,
        "preservation":"identical arithmetic on live nodes; dead-branch nonfinite and resource failures may differ"}),cancel)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn compatible_units_and_reindexed_live_parameters(){
        let c=AtomicBool::new(false);
        let mut a=super::super::tests::sample();let mut b=a.clone();
        a.parameters[0].value=3.;b.parameters[0].value=2.;
        a.output_ports[0].meaning="length".into();a.output_ports[0].unit="m".into();
        b.input_ports[0].meaning="length".into();b.input_ports[0].unit="cm".into();
        b.parameters[0].clock=9;b.parameters[0].second=1.;b.updates=9;
        let mut q=json!({"model":sealed(MODEL_DOMAIN,&a).unwrap(),"downstream":sealed(MODEL_DOMAIN,&b).unwrap(),
            "bindings":{"x":"y"},"sourceRoots":["conversion-origin"]});
        let joined=connect(&q,&c).unwrap();
        let mut m=open_model(&joined["model"],&c).unwrap();
        assert_eq!(predict(&m,&[4.],&c).unwrap(),vec![2400.]);
        assert!(!m.parameters[0].trainable&&m.parameters[1].clock==0);
        let retained=m.parameters[1].id.clone();
        m.parameters.insert(0,Parameter{id:"obsolete".into(),value:1.,trainable:false,first:0.,second:0.,clock:0});
        for n in &mut m.nodes{if let Op::Parameter{slot}=&mut n.operation{*slot+=1;}}
        m.nodes.push(Node{id:"dead".into(),operation:Op::Parameter{slot:0}});
        let compacted=compact(&json!({"model":sealed(MODEL_DOMAIN,&m).unwrap()}),&c).unwrap();
        let reduced=open_model(&compacted["model"],&c).unwrap();
        assert_eq!(reduced.parameters[1].id,retained);assert_eq!(reduced.parameters.len(),2);
        assert_eq!(predict(&reduced,&[4.],&c).unwrap(),vec![2400.]);
        b.input_ports[0].unit="ms".into();q["downstream"]=sealed(MODEL_DOMAIN,&b).unwrap();
        assert!(connect(&q,&c).is_err());
    }
}
