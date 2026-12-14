//! Lower matrix/sequence modules to the *same* numerical tape. Gradients
//! through time accumulate at shared parameter nodes in row_gradients.
//! A feature coordinate is local to this exact typed source, never a license
//! to copy slots from a different representation or optimizer.
use super::*;

#[derive(Deserialize, Serialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum Block {
    // Row major. Each time step has the same feature semantics and units.
    Sequence { columns: usize, ports: Vec<Port> },
    Dense { from: usize, width: usize },
    Recurrent { from: usize, width: usize },
    Interaction { left: usize, right: usize },
    Join { left: usize, right: usize },
    Pool { from: usize },
    // Exact equality of feature identities is required for a residual.
    Residual { base: usize, delta: usize },
}
#[derive(Clone)]
struct Matrix {
    width: usize,
    cells: Vec<usize>,
    features: Vec<(String,String)>,
}
impl Matrix { fn rows(&self)->usize { self.cells.len()/self.width } }

struct Builder<'a> {
    m: &'a mut Model,
    prefix: String,
    work_remaining: u64,
    storage_remaining: u64,
    input_node_count: usize,
    cancel: &'a AtomicBool,
}
impl Builder<'_>{
    fn charge_scan(&mut self,n:usize)->Result<(),String>{
        stop(self.cancel)?;
        self.work_remaining=self.work_remaining.checked_sub(n as u64)
            .ok_or("E_RESOURCE: module expansion work grant")?;
        Ok(())
    }
    fn charge(&mut self,n:usize)->Result<(),String>{
        self.charge_scan(n)?;
        self.storage_remaining=self.storage_remaining.checked_sub(n as u64)
            .ok_or("E_RESOURCE: module expansion resident grant")?;
        Ok(())
    }
    fn node(&mut self,operation:Op)->Result<usize,String>{
        self.charge(1)?;
        let i=self.m.nodes.len();
        self.m.nodes.push(Node{id:format!("{}:n{i}",self.prefix),operation});
        Ok(i)
    }
    fn weight(&mut self,value:f64)->Result<usize,String>{
        self.charge(1)?;
        let slot=self.m.parameters.len();
        self.m.parameters.push(Parameter{id:format!("{}:p{slot}",self.prefix),value,trainable:true,
            first:0.,second:0.,clock:0});
        self.node(Op::Parameter{slot})
    }
    fn sequence(&mut self,cols:usize,ports:&[Port])->Result<Matrix,String>{
        if cols==0||ports.is_empty()||ports.len()%cols!=0{return Err("E_SHAPE: nonempty complete time rows required".into());}
        self.charge(ports.len())?;
        let mut bindings=std::collections::BTreeMap::new();
        // Lowered blocks never create Input nodes. Re-scanning the entire
        // expanding tape per sequence hid uncharged, potentially quadratic work.
        self.charge_scan(self.input_node_count)?;
        for (i,n) in self.m.nodes[..self.input_node_count].iter().enumerate(){
            stop(self.cancel)?;
            if let Op::Input{slot}=n.operation{bindings.insert(&self.m.input_ports[slot].id,(i,slot));}
        }
        let features:Vec<_>=ports[..cols].iter().map(|p|(p.meaning.clone(),p.unit.clone())).collect();
        let mut cells=Vec::new();
        for (k,p) in ports.iter().enumerate(){
            stop(self.cancel)?;
            let &(i,slot)=bindings.get(&p.id).ok_or("E_PORT: input must exist")?;
            if self.m.input_ports[slot]!=*p||features[k%cols].0!=p.meaning||features[k%cols].1!=p.unit{
                return Err("E_INCOMPATIBLE: sequence feature order, meaning or unit changed".into());
            }
            cells.push(i);
        }
        Ok(Matrix{width:cols,cells,features})
    }
    fn affine(&mut self,x:&Matrix,width:usize,recurrent:bool,tag:usize)->Result<Matrix,String>{
        if width==0{return Err("E_SHAPE: empty layer".into());}
        let input=x.width.checked_add(if recurrent{width}else{0}).ok_or("E_RESOURCE: width")?;
        let count=input.checked_mul(width).ok_or("E_RESOURCE: matrix extent")?;
        self.charge(count)?;
        let mut w=Vec::new();let mut bias=Vec::new();
        // Deterministic non-symmetric fresh weights. No predecessor slot is
        // ever used as random initialization. Bias broadcasts over time.
        for k in 0..count {
            let v=((k as f64+1.)*12.9898+tag as f64).sin()/(input as f64).sqrt();
            w.push(self.weight(v)?);
        }
        for _ in 0..width {bias.push(self.weight(0.)?);}
        let zero=self.node(Op::Constant{value:0.})?;
        let mut previous=vec![zero;width];let mut cells=Vec::new();
        for row in x.cells.chunks_exact(x.width){
            for j in 0..width {
                let mut sum=bias[j];
                for (i,&left) in row.iter().chain(previous.iter()).take(input).enumerate(){
                    let right=self.node(Op::Mul{left,right:w[j*input+i]})?;
                    sum=self.node(Op::Add{left:sum,right})?;
                }
                cells.push(self.node(Op::Tanh{input:sum})?);
            }
            if recurrent{previous.copy_from_slice(&cells[cells.len()-width..]);}
        }
        Ok(Matrix{width,cells,features:(0..width).map(|k|(format!("{}:{tag}:{k}",self.prefix),"1".into())).collect()})
    }
    fn block(&mut self,layers:&[Matrix],block:&Block)->Result<Matrix,String>{
        let get=|i:usize|layers.get(i).ok_or_else(||"E_GRAPH: require preceding module".to_owned());
        match block {
            Block::Sequence{columns,ports}=>self.sequence(*columns,ports),
            Block::Dense{from,width}|Block::Recurrent{from,width}=>
                self.affine(get(*from)?,*width,matches!(block,Block::Recurrent{..}),layers.len()),
            Block::Join{left,right}|Block::Interaction{left,right}=>{
                let (x,y)=(get(*left)?,get(*right)?);
                if x.rows()!=y.rows()&&y.rows()!=1{return Err("E_SHAPE: time/broadcast mismatch".into());}
                let cross=matches!(block,Block::Interaction{..});
                let width=if cross{x.width.checked_mul(y.width)}else{x.width.checked_add(y.width)}
                    .ok_or("E_RESOURCE: feature extent")?;
                self.charge(width.checked_mul(x.rows()).ok_or("E_RESOURCE: temporal extent")?)?;
                let mut cells=Vec::new();
                for (t,row) in x.cells.chunks_exact(x.width).enumerate(){
                    let b=(t%y.rows())*y.width;let other=&y.cells[b..b+y.width];
                    if cross {
                        for &left in row{for &right in other{cells.push(self.node(Op::Mul{left,right})?);}}
                    }else{cells.extend_from_slice(row);cells.extend_from_slice(other);}
                }
                let features=if cross{(0..width).map(|k|(format!("product:{}:{k}",layers.len()),"derived".into())).collect()}
                    else{x.features.iter().chain(&y.features).cloned().collect()};
                Ok(Matrix{width,cells,features})
            }
            Block::Pool{from}=>{
                let x=get(*from)?;
                let scale=self.node(Op::Constant{value:1./x.rows() as f64})?;
                let mut cells=Vec::new();
                for j in 0..x.width{
                    let mut sum=x.cells[j];
                    for &right in x.cells.iter().skip(x.width+j).step_by(x.width){sum=self.node(Op::Add{left:sum,right})?;}
                    cells.push(self.node(Op::Mul{left:sum,right:scale})?);
                }
                Ok(Matrix{width:x.width,cells,features:x.features.clone()})
            }
            Block::Residual{base,delta}=>{
                let (x,y)=(get(*base)?,get(*delta)?);
                if x.features!=y.features||x.cells.len()!=y.cells.len(){return Err("E_INCOMPATIBLE: residual axes".into());}
                let mut cells=Vec::new();
                for (&left,&right) in x.cells.iter().zip(&y.cells){cells.push(self.node(Op::Add{left,right})?);}
                Ok(Matrix{width:x.width,cells,features:x.features.clone()})
            }
        }
    }
}

pub(super) fn expand(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut m=open_model(&q["model"],cancel)?;
    let prior=q["model"]["digest"].as_str().ok_or("E_REVISION: predecessor")?.to_owned();
    let blocks:Vec<Block>=decode(&q["blocks"])?;
    let readout:usize=decode(&q["readout"])?;
    let outputs:Vec<Port>=decode(&q["outputPorts"])?;
    let lineage=roots(&q["sourceRoots"])?;
    if lineage.is_empty()||!ports(&outputs){return Err("E_PROVENANCE: module source and output contracts required".into());}
    let total_work=work(q)/32;
    let initial_work=total_work.checked_sub(blocks.len() as u64).ok_or("E_RESOURCE: module graph inspection grant")?;
    let request_residency=resident_bytes(q)?.saturating_mul(8);
    let initial_storage=memory(q).saturating_sub(request_residency)/4096;
    let mut live=BTreeSet::from([readout]);
    for (i,b) in blocks.iter().enumerate().rev(){
        stop(cancel)?;
        if !live.contains(&i){return Err("E_GRAPH: unreachable module".into());}
        match *b {
            Block::Sequence{..}=>{},
            Block::Pool{from}|Block::Dense{from,..}|Block::Recurrent{from,..}=>{live.insert(from);},
            Block::Join{left,right}|Block::Interaction{left,right}|Block::Residual{base:left,delta:right}=>{live.extend([left,right]);}
        }
    }
    let old=m.parameters.len();
    let input_node_count=m.nodes.len();
    let mut builder=Builder{prefix:format!("block:{prior}"),m:&mut m,work_remaining:initial_work,
        storage_remaining:initial_storage,input_node_count,cancel};
    let mut layers=Vec::new();
    for block in &blocks{let layer=builder.block(&layers,block)?;layers.push(layer);}
    let read=layers.get(readout).ok_or("E_GRAPH: missing readout")?;
    let replace=match q["mode"].as_str(){
        Some("residual")=>false,Some("replace")=>true,_=>return Err("E_TYPE: residual or replace".into())
    };
    for p in &outputs{
        builder.charge_scan(builder.m.output_ports.len())?;
        let j=builder.m.output_ports.iter().position(|v|v==p).ok_or("E_PORT: incompatible output")?;
        let mut sum=if replace{builder.weight(0.)?}else{builder.m.outputs[j]};
        for &left in &read.cells{
            let gain=builder.weight(0.)?;
            let right=builder.node(Op::Mul{left,right:gain})?;
            sum=builder.node(Op::Add{left:sum,right})?;
        }
        builder.m.outputs[j]=sum;
    }
    let shapes:Vec<_>=layers.iter().map(|x|[x.rows(),x.width]).collect();
    let construction_work=(total_work-builder.work_remaining)*32;
    let added_residency=(initial_storage-builder.storage_remaining)*4096;
    m.predecessor=Some(prior);m.source_roots.extend(lineage);
    validate(&m,cancel)?;
    let model=sealed(MODEL_DOMAIN,&m)?;
    if resident_bytes(&model)?.saturating_mul(4)>memory(q){return Err("E_RESOURCE: lowered model residency".into());}
    let fresh:Vec<_>=m.parameters[old..].iter().map(|p|&p.id).collect();
    Ok(json!({"state":"candidate","model":model,"retainedParameters":old,"selectedParameters":fresh,
        "parameterBytes":m.parameters.len()*8,"momentAndClockBytes":m.parameters.len()*24,
        "activationBytesPerRow":m.nodes.len()*8,"shapes":shapes,"admissionUnitsPerRow":cost(&m),
        "constructionAdmissionUnits":construction_work,"estimatedRequestResidentBytes":request_residency,
        "estimatedAddedResidentBytes":added_residency,"physicalMemoryMeasured":false,
        "preservation":if replace{"empirical evaluation required"}else{"neutral for finite intermediates, excluding signed zero and resource effects"},
        "independentQualification":false,"activationAuthorized":false,"objectiveComplete":false}))
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn recurrent_residual_shares_parameters_and_preserves_history(){
        let c=AtomicBool::new(false);
        let mut m=super::super::tests::sample();
        let row=Row{id:"r".into(),source_root:"fit".into(),partition:"fit".into(),input:vec![0.4],target:vec![0.9]};
        train_row(&mut m,&row,&BTreeSet::from(["w".into()]),&c).unwrap();
        let base=sealed(MODEL_DOMAIN,&m).unwrap();
        let mut q=json!({"model":base,"mode":"residual","outputPorts":m.output_ports,"readout":4,
            "sourceRoots":["architecture"],"blocks":[{"kind":"sequence","columns":1,"ports":[m.input_ports[0],m.input_ports[0]]},
            {"kind":"recurrent","from":0,"width":3},{"kind":"dense","from":1,"width":2},
            {"kind":"interaction","left":1,"right":2},{"kind":"pool","from":3}]});
        let r=expand(&q,&c).unwrap();
        let charged=r["constructionAdmissionUnits"].as_u64().unwrap();
        assert!(charged>0);
        let mut denied=q.clone();
        denied["grant"]=json!({"primitiveWork":charged-1});
        assert!(expand(&denied,&c).is_err());
        denied["grant"]["primitiveWork"]=json!(charged);
        assert_eq!(expand(&denied,&c).unwrap()["model"],r["model"]);
        let mut next=open_model(&r["model"],&c).unwrap();
        assert_eq!(next.parameters.len(),1+15+8+6);
        assert_eq!(predict(&m,&[1.2],&c),predict(&next,&[1.2],&c));
        let ids:BTreeSet<String>=decode(&r["selectedParameters"]).unwrap();
        for _ in 0..3{train_row(&mut next,&row,&ids,&c).unwrap();}
        assert_eq!(encode(&next.parameters[0]).unwrap(),encode(&m.parameters[0]).unwrap());
        let (g,_)=row_gradients(&next,&row,&c).unwrap();
        for i in 1..next.parameters.len(){
            let mut probe=next.clone();
            probe.parameters[i].value+=1e-6;
            let high=row_gradients(&probe,&row,&c).unwrap().1;
            probe.parameters[i].value-=2e-6;
            let low=row_gradients(&probe,&row,&c).unwrap().1;
            assert!((g[i]-(high-low)/2e-6).abs()<1e-6);
        }
        let model=sealed(MODEL_DOMAIN,&next).unwrap();
        let body=package::prepare(&json!({"model":model,"id":"response"}),&c).unwrap();
        let result=package::run(&json!({"mechanism":body["mechanism"],"input":[1.2]}),&c).unwrap();
        assert_eq!(result["result"],json!(predict(&next,&[1.2],&c).unwrap()));
        q["blocks"][0]["ports"][0]["unit"]=json!("seconds");assert!(expand(&q,&c).is_err());
    }
}
