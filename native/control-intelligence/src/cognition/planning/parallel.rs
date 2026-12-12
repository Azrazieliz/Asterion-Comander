//! Derive worker dependencies from actual grounded symbolic read/write conflicts.
//! Every proposed concurrent layer is independently simulated in both pair orders.
//! These ownership records supplement, never replace, the existing host capability
//! broker's real resource claims and permissions.
use super::*;
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Footprint {read:Vec<Atom>,add:Vec<Atom>,delete:Vec<Atom>,read_keys:BTreeSet<String>,write_keys:BTreeSet<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct State{
    schema:String,initial:Vec<Atom>,goal:Vec<Atom>,operators:Vec<Operator>,plan:Vec<PlanStep>,expected_final:Vec<Atom>,footprints:Vec<Footprint>,
    dependencies:Vec<BTreeSet<usize>>,edges:Vec<Value>,stage:String,left:usize,right:usize,levels:Vec<usize>,layers:Vec<Vec<usize>>,
    layer:usize,item:usize,world:Vec<Atom>,work:u64,pair_checks:u64,
}
fn claim(atom:&Atom)->String{let mut a=atom.clone();a.negative=false;a.key()}
fn footprint(op:&Operator,b:&Bindings)->Result<Footprint,String>{
    let read=op.preconditions.iter().map(|a|substitute_atom(a,b)).collect::<Result<Vec<_>,_>>()?;
    let add=op.add.iter().map(|a|substitute_atom(a,b)).collect::<Result<Vec<_>,_>>()?;
    let delete=op.delete.iter().map(|a|substitute_atom(a,b)).collect::<Result<Vec<_>,_>>()?;
    for a in read.iter().chain(&add).chain(&delete){a.validate(true)?;}
    let read_keys=read.iter().map(claim).collect();let write_keys=add.iter().chain(&delete).map(claim).collect();
    Ok(Footprint{read,add,delete,read_keys,write_keys})
}
fn operator<'a>(operators:&'a [Operator],step:&PlanStep)->Result<&'a Operator,String>{operators.iter().find(|o|o.id==step.operator).ok_or_else(||"E_PROOF: worker operator unavailable".into())}
fn simulate(world:&[Atom],operators:&[Operator],step:&PlanStep)->Result<Vec<Atom>,String>{
    apply_operator(world,operator(operators,step)?,&step.bindings)?.map(|(world,_)|world).ok_or_else(||"E_DEPENDENCY: worker preconditions not established at this parallel layer".into())
}
impl State{
    fn start(q:&Value)->Result<Self,String>{
        let initial:Vec<Atom>=decode(&q["initial"],"initial")?;let goal:Vec<Atom>=decode(&q["goal"],"goal")?;
        let operators:Vec<Operator>=decode(&q["operators"],"trusted operators")?;let plan:Vec<PlanStep>=decode(&q["plan"],"verified sequence")?;
        let verification=verify(&initial,&goal,&operators,&plan)?;
        let expected_final:Vec<Atom>=decode(&verification["predictedFinalState"],"independent final state")?;
        let footprints=plan.iter().map(|p|footprint(operator(&operators,p)?,&p.bindings)).collect::<Result<Vec<_>,String>>()?;
        let n=plan.len();Ok(Self{schema:"asterion.control.parallel-plan/1".into(),initial:initial.clone(),goal,operators,plan,expected_final,footprints,
            dependencies:vec![BTreeSet::new();n],edges:vec![],stage:"dependencies".into(),left:0,right:1,levels:vec![],layers:vec![],layer:0,item:0,world:canonical(initial),work:0,pair_checks:0})
    }
    fn step(&mut self)->Result<bool,String>{
        match self.stage.as_str(){
            "dependencies"=>{
                let n=self.plan.len();
                if self.left>=n||self.right>=n{
                    if self.left+1<n{self.left+=1;self.right=self.left+1;}
                    else{self.stage="layering".into();self.item=0;}
                }else{
                    let a=&self.footprints[self.left];let b=&self.footprints[self.right];
                    let raw=a.write_keys.intersection(&b.read_keys).cloned().collect::<Vec<_>>();
                    let war=a.read_keys.intersection(&b.write_keys).cloned().collect::<Vec<_>>();
                    let waw=a.write_keys.intersection(&b.write_keys).cloned().collect::<Vec<_>>();
                    if !raw.is_empty()||!war.is_empty()||!waw.is_empty(){self.dependencies[self.right].insert(self.left);self.edges.push(json!({"from":self.left,"to":self.right,"readAfterWrite":raw,"writeAfterRead":war,"writeAfterWrite":waw}));}
                    self.right+=1;
                }
            },
            "layering"=>{
                if self.item==self.plan.len(){self.stage="commutation".into();self.layer=0;self.left=0;self.right=1;}
                else{let level=self.dependencies[self.item].iter().map(|&p|self.levels[p]+1).max().unwrap_or(0);
                    while self.layers.len()<=level{self.layers.push(vec![]);}self.layers[level].push(self.item);self.levels.push(level);self.item+=1;
                }
            },
            "commutation"=>{
                let Some(layer)=self.layers.get(self.layer)else{
                    if self.world!=self.expected_final||!satisfied(&self.world,&self.goal){return Err("E_PROOF: concurrent composition changes established goal or predicted final state".into());}
                    self.stage="complete".into();self.work+=1;return Ok(false);
                };
                if self.left>=layer.len()||self.right>=layer.len(){
                    if self.left+1<layer.len(){self.left+=1;self.right=self.left+1;}
                    else{self.stage="compose-layer".into();self.item=0;}
                }else{
                    let a=&self.plan[layer[self.left]];let b=&self.plan[layer[self.right]];
                    let first=simulate(&simulate(&self.world,&self.operators,a)?,&self.operators,b)?;
                    let reversed=simulate(&simulate(&self.world,&self.operators,b)?,&self.operators,a)?;
                    if first!=reversed{return Err("E_PROOF: proposed parallel worker effects do not commute".into());}
                    self.pair_checks+=1;self.right+=1;
                }
            },
            "compose-layer"=>{
                let layer=&self.layers[self.layer];
                if self.item==layer.len(){self.layer+=1;self.left=0;self.right=1;self.stage="commutation".into();}
                else{self.world=simulate(&self.world,&self.operators,&self.plan[layer[self.item]])?;self.item+=1;}
            },"complete"=>return Ok(false),_=>return Err("E_CONTINUATION: parallel planning stage".into()),
        }
        self.work+=1;Ok(true)
    }
}
pub(super) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut s=if let Some(v)=q.get("checkpoint"){
        let s:State=decode(v,"parallel worker continuation")?;
        if s.schema!="asterion.control.parallel-plan/1"||s.footprints.len()!=s.plan.len()||s.dependencies.len()!=s.plan.len(){return Err("E_CONTINUATION: parallel plan shape".into());}s
    }else{State::start(q)?};
    let grant=q.get("workGrant").map_or(Ok(10000),|v|v.as_u64().ok_or("E_TYPE: workGrant"))?;
    let memory=q.get("memoryBytes").map_or(Ok(64u64<<20),|v|v.as_u64().filter(|&n|n>0).ok_or("E_TYPE: memoryBytes"))?;
    let start=s.work;let mut size=serde_json::to_vec(&s).map_err(|e|e.to_string())?.len()as u64*8;
    let mut blocker=Value::Null;
    while s.stage!="complete"&&s.work-start<grant{
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"cancelled"});break;}
        if size>memory{blocker=json!({"kind":"memory","minimumMemoryBytes":size});break;}
        let count=s.edges.len();if let Err(e)=s.step(){blocker=json!({"kind":"verification","detail":e});break;}
        if s.edges.len()>count{size=size.saturating_add(serde_json::to_vec(s.edges.last().unwrap()).map_err(|e|e.to_string())?.len()as u64*16+512);}
    }
    let complete=s.stage=="complete";let workers=if complete{s.plan.iter().enumerate().map(|(i,p)|json!({"worker":i,"action":p.action,"operator":p.operator,"sources":p.sources,"dependsOn":s.dependencies[i],"readClaims":s.footprints[i].read,"writeClaims":{"add":s.footprints[i].add,"delete":s.footprints[i].delete},"ownershipScope":"grounded-symbolic-facts; host-resource-claims-still-required"})).collect::<Vec<_>>()}else{vec![]};
    Ok(json!({"state":if complete{"decomposed"}else if blocker["kind"]=="verification"{"blocked"}else{"suspended"},"complete":complete,"workers":workers,"parallelLevels":if complete{json!(s.layers)}else{Value::Null},
        "dependencies":s.edges,"verification":{"symbolicCommutativityEstablished":complete,"independentOrderComparisons":s.pair_checks,"finalStatePreserved":complete,"actualConcurrentExecution":false},
        "progress":{"workThisGrant":s.work-start,"workTotal":s.work,"previousPairsReplayed":0},"checkpoint":s,"blocker":blocker,"hostAuthorityGranted":false,"continuationOperation":"cognition.plan.parallelize"}))
}
#[cfg(test)]mod tests{
    use super::*;
    fn a(p:&str,args:Value)->Atom{decode(&json!({"predicate":p,"arguments":args}),"a").unwrap()}
    #[test]fn independent_branches_form_verified_parallel_layer_and_join(){
        let initial=vec![a("ready",json!(["one"])),a("ready",json!(["two"]))];
        let build=Operator{id:"process".into(),action:json!({"process":{"var":"x"}}),preconditions:vec![a("ready",json!([{"var":"x"}]))],add:vec![a("done",json!([{"var":"x"}]))],delete:vec![],sources:vec!["procedure/original".into()],constraints:vec![],independently_qualified:false};
        let finish=Operator{id:"join".into(),action:json!({"publish":"result"}),preconditions:vec![a("done",json!(["one"])),a("done",json!(["two"]))],add:vec![a("result",json!(["available"]))],delete:vec![],sources:vec!["procedure/join".into()],constraints:vec![],independently_qualified:false};
        let ops=vec![build,finish];let goal=vec![a("result",json!(["available"]))];let mut world=canonical(initial.clone());let mut plan=Vec::new();
        for (index,b)in [(0,Bindings::from([("x".into(),json!("one"))])),(0,Bindings::from([("x".into(),json!("two"))])),(1,Bindings::new())]{let before=state_key(&world).unwrap();let(after,action)=apply_operator(&world,&ops[index],&b).unwrap().unwrap();plan.push(PlanStep{operator:ops[index].id.clone(),action,bindings:b,sources:ops[index].sources.clone(),before,after:state_key(&after).unwrap()});world=after;}
        let mut q=json!({"initial":initial,"goal":goal,"operators":ops,"plan":plan,"workGrant":1});let cancel=AtomicBool::new(false);let mut rounds=0;
        let result=loop{let r=execute(&q,&cancel).unwrap();if r["complete"]==true{break r;}q=json!({"checkpoint":r["checkpoint"],"workGrant":1});rounds+=1;assert!(rounds<200);};
        assert_eq!(result["parallelLevels"],json!([[0,1],[2]]));assert_eq!(result["verification"]["independentOrderComparisons"],1);assert_eq!(result["hostAuthorityGranted"],false);
    }
}
