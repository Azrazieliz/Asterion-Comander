//! Backward requirements from acquired effects. This is acquisition planning:
//! missing observations never become facts, and a grounded action sequence is
//! accepted only after independent forward replay through the original operators.
use super::*;
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Requirement{atom:Atom,kind:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Choice{operator:String,bindings:Bindings,sources:Vec<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Node{id:u64,goals:Vec<Atom>,bindings:Bindings,requirements:Vec<Requirement>,reverse_actions:Vec<Choice>,ancestors:BTreeSet<String>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] observed:Vec<Atom>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Expansion{node:Node,goal:Atom,rest:Vec<Atom>,fact:usize,operator:usize,effect:usize,assumed:bool,recursive:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct State{schema:String,revision:String,initial:Vec<Atom>,goals:Vec<Atom>,operators:Vec<Operator>,agenda:VecDeque<Node>,active:Option<Expansion>,alternatives:Vec<Value>,seen:BTreeSet<String>,next_node:u64,work:u64,cycle_cuts:u64,
    #[serde(default,skip_serializing_if="is_false")] symbolic:bool}
fn is_false(value:&bool)->bool{!*value}
fn variant(v:&Value)->String{
    fn walk(v:&Value,names:&mut BTreeMap<String,String>)->Value{
        if v.as_object().is_some_and(|o|o.len()==1)&&v["var"].is_string(){let name=v["var"].as_str().unwrap();let next=format!("v{}",names.len());return json!({"var":names.entry(name.into()).or_insert(next)});}
        match v{Value::Array(a)=>Value::Array(a.iter().map(|v|walk(v,names)).collect()),Value::Object(o)=>Value::Object(o.iter().map(|(k,v)|(k.clone(),walk(v,names))).collect()),_=>v.clone()}
    }walk(v,&mut BTreeMap::new()).to_string()
}
fn fresh(op:&Operator,id:u64,occupied:&BTreeSet<String>)->Result<(Operator,Bindings),String>{
    let vars=op.preconditions.iter().flat_map(|a|a.arguments.iter().flat_map(variables)).collect::<BTreeSet<_>>();
    // Substitution follows bindings transitively. Every generated target must
    // therefore be distinct from every original key, even when source names
    // deliberately resemble our namespace. The exact node ID separates the
    // scopes, while the longer prefix prevents renaming one target twice.
    let length=vars.iter().chain(occupied).map(String::len).max().unwrap_or(0).checked_add(1).ok_or("E_RESOURCE: regression variable namespace")?;
    let prefix=format!("{}reg:{id}:","@".repeat(length));
    let b=vars.into_iter().map(|name|(name.clone(),json!({"var":format!("{prefix}{name}")}))).collect::<Bindings>();
    let atoms=|a:&[Atom]|a.iter().map(|a|substitute_atom(a,&b)).collect::<Result<Vec<_>,String>>();
    let renamed=Operator{id:op.id.clone(),action:substitute(&op.action,&b)?,preconditions:atoms(&op.preconditions)?,add:atoms(&op.add)?,delete:atoms(&op.delete)?,sources:op.sources.clone(),
        constraints:op.constraints.iter().map(|c|Ok(Constraint{relation:c.relation.clone(),left:substitute(&c.left,&b)?,right:substitute(&c.right,&b)?})).collect::<Result<_,String>>()?,independently_qualified:op.independently_qualified};
    Ok((renamed,b))
}
impl State{
    fn new(q:&Value,symbolic:bool)->Result<Self,String>{
        let initial:Vec<Atom>=decode(&q["initial"],"observed planning state")?;let goals:Vec<Atom>=decode(&q["goal"],"regression goal")?;let operators:Vec<Operator>=decode(&q["operators"],"acquired transitions")?;
        let (initial,goals)=validated_problem(initial,goals,&operators,symbolic)?;
        let revision=digest("control.plan.problem",&json!({"initial":initial,"goal":goals,"operators":operators}))?;
        Ok(Self{schema:"asterion.control.goal-regression/1".into(),revision,initial,goals:goals.clone(),operators,agenda:VecDeque::from([Node{id:0,goals,bindings:Bindings::new(),requirements:vec![],reverse_actions:vec![],ancestors:BTreeSet::new(),observed:vec![]}]),active:None,alternatives:vec![],seen:BTreeSet::new(),next_node:1,work:0,cycle_cuts:0,symbolic})
    }
    fn enqueue(&mut self,mut node:Node)->Result<(),String>{
        node.goals=node.goals.iter().map(|a|substitute_atom(a,&node.bindings)).collect::<Result<_,_>>()?;let mut unique=BTreeSet::new();node.goals.retain(|a|unique.insert(a.key()));
        for r in &mut node.requirements{r.atom=substitute_atom(&r.atom,&node.bindings)?;}
        for choice in &mut node.reverse_actions{for value in choice.bindings.values_mut(){*value=substitute(value,&node.bindings)?;}}
        let mut identity=json!({"goals":node.goals,"requirements":node.requirements,"actions":node.reverse_actions});
        if self.symbolic{
            let target=self.goals.iter().map(|goal|substitute_atom(goal,&node.bindings)).collect::<Result<Vec<_>,_>>()?;
            node.observed.sort_by_key(Atom::key);node.observed.dedup();
            identity["symbolicTarget"]=json!(target);identity["observed"]=json!(node.observed);
        }
        let key=variant(&identity);
        if self.seen.insert(key){node.id=self.next_node;self.next_node=self.next_node.checked_add(1).ok_or("E_RESOURCE: regression identity representation")?;self.agenda.push_back(node);}Ok(())
    }
    fn record(&mut self,node:&Node)->Result<(),String>{
        let mut requirements=node.requirements.clone();for r in &mut requirements{r.atom=substitute_atom(&r.atom,&node.bindings)?;}
        let mut precondition_keys=BTreeSet::new();let mut proposals=Vec::new();let mut world=self.initial.clone();let mut plan=Vec::new();let mut replay=true;
        for choice in node.reverse_actions.iter().rev(){
            let original=self.operators.iter().find(|op|op.id==choice.operator).ok_or("E_CONTINUATION: regressed operator identity")?;
            let mut bindings=Bindings::new();for(name,value)in &choice.bindings{bindings.insert(name.clone(),substitute(value,&node.bindings)?);}
            for premise in &original.preconditions{precondition_keys.insert(substitute_atom(premise,&bindings)?.key());}
            let action=substitute(&original.action,&bindings)?;proposals.push(json!({"operator":original.id,"action":action,"bindings":bindings,"sources":original.sources,"constraints":original.constraints}));
            if replay&&requirements.is_empty(){match apply_operator(&world,original,&bindings){
                Ok(Some((next,action)))=>{plan.push(PlanStep{operator:original.id.clone(),action,bindings,sources:original.sources.clone(),before:state_key(&world)?,after:state_key(&next)?});world=next;},_=>replay=false,
            }}
        }
        // Grounded requirements belong to the actual selected transition premises,
        // not every outstanding goal merely because the route contains an action.
        for r in &mut requirements{
            r.kind=if self.initial.contains(&r.atom.opposite()){"state-change-or-reconciliation"}
                else if precondition_keys.contains(&r.atom.key()){"observe-precondition"}
                else{"acquire-transition-or-observation"}.into();
        }
        requirements.sort_by_key(|r|r.atom.key());requirements.dedup_by(|a,b|a.atom==b.atom&&a.kind==b.kind);
        let target=if self.symbolic{
            let grounded=self.goals.iter().map(|goal|substitute_atom(goal,&node.bindings)).collect::<Result<Vec<_>,_>>()?;
            if grounded.iter().any(|goal|goal.validate(true).is_err())||!consistency(&grounded){return Ok(());}grounded
        }else{self.goals.clone()};
        let verified=requirements.is_empty()&&replay&&verify(&self.initial,&target,&self.operators,&plan).is_ok();
        if requirements.is_empty()&&!verified{return Ok(());}
        let mut identity=json!({"requirements":requirements,"actions":proposals});
        if self.symbolic{identity["groundedGoal"]=json!(target);identity["observedPremises"]=json!(node.observed);}
        let key=variant(&identity);if self.alternatives.iter().any(|a|a["identity"]==key){return Ok(());}
        let mut result=json!({"identity":key,"requirements":requirements,"actions":proposals,"verifiedPlan":if verified{json!(plan)}else{Value::Null},
            "forwardVerified":verified,"evidenceRequired":!requirements.is_empty(),"hypothesesAreFacts":false,"hostAuthorityGranted":false});
        if self.symbolic{
            let mut bindings=Bindings::new();
            for name in self.goals.iter().flat_map(|atom|atom.arguments.iter().flat_map(variables)).collect::<BTreeSet<_>>(){
                let value=substitute(&json!({"var":name}),&node.bindings)?;
                if !variables(&value).is_empty(){return Ok(());}bindings.insert(name,value);
            }
            result["groundedGoal"]=json!(target);result["goalBindings"]=json!(bindings);result["observedPremises"]=json!(node.observed);
        }
        self.alternatives.push(result);Ok(())
    }
    fn step(&mut self)->Result<(),String>{
        let next_work=self.work.checked_add(1).ok_or("E_RESOURCE: regression work representation")?;
        if let Some(mut ex)=self.active.clone(){
            if ex.fact<self.initial.len(){let candidate=&self.initial[ex.fact];ex.fact+=1;let mut b=ex.node.bindings.clone();
                if unify_atom(&ex.goal,candidate,&mut b)?{let mut node=ex.node.clone();node.goals=ex.rest.clone();node.bindings=b;
                    if self.symbolic{node.observed.push(candidate.clone());}self.enqueue(node)?;}
            }else if ex.recursive&&ex.operator<self.operators.len(){
                let original=&self.operators[ex.operator];
                let occupied=if self.symbolic{self.goals.iter().chain(std::iter::once(&ex.goal)).chain(&ex.rest).flat_map(|a|a.arguments.iter().flat_map(variables))
                    .chain(ex.node.bindings.keys().cloned()).chain(ex.node.bindings.values().flat_map(variables)).collect()}else{BTreeSet::new()};
                let (op,renaming)=fresh(original,ex.node.id,&occupied)?;
                if ex.effect==op.add.len(){ex.operator+=1;ex.effect=0;}
                else{let effect=&op.add[ex.effect];ex.effect+=1;let mut b=ex.node.bindings.clone();
                    if unify_atom(&ex.goal,effect,&mut b)?{
                        let add=op.add.iter().map(|a|substitute_atom(a,&b)).collect::<Result<Vec<_>,_>>()?;
                        let delete=op.delete.iter().map(|a|substitute_atom(a,&b)).collect::<Result<Vec<_>,_>>()?;
                        let remaining=ex.rest.iter().map(|a|substitute_atom(a,&b)).collect::<Result<Vec<_>,_>>()?;
                        if !remaining.iter().any(|g|delete.contains(g)&&!add.contains(g)){
                            let mut node=ex.node.clone();node.goals=remaining.into_iter().filter(|g|!add.contains(g)).collect();node.goals.extend(op.preconditions);node.bindings=b.clone();
                            let bindings=renaming.into_iter().map(|(name,value)|Ok((name,substitute(&value,&b)?))).collect::<Result<Bindings,String>>()?;
                            node.reverse_actions.push(Choice{operator:original.id.clone(),bindings,sources:original.sources.clone()});self.enqueue(node)?;
                        }
                    }
                }
            }else if !ex.assumed{
                ex.assumed=true;let atom=substitute_atom(&ex.goal,&ex.node.bindings)?;
                let kind=if self.initial.contains(&atom.opposite()){"state-change-or-reconciliation"}else{"acquire-transition-or-observation"};
                let mut node=ex.node.clone();node.goals=ex.rest.clone();node.requirements.push(Requirement{atom,kind:kind.into()});self.enqueue(node)?;
            }else{self.active=None;self.work=next_work;return Ok(());}
            self.active=Some(ex);
        }else if let Some(mut node)=self.agenda.front().cloned(){
            if node.goals.is_empty(){self.record(&node)?;}
            else{let goal=node.goals.remove(0);let recursive=node.ancestors.insert(variant(&json!(goal)));if !recursive{self.cycle_cuts+=1;}
                let rest=node.goals.clone();self.active=Some(Expansion{node,goal,rest,fact:0,operator:0,effect:0,assumed:false,recursive});}
            self.agenda.pop_front();
        }
        self.work=next_work;Ok(())
    }
}
pub(super) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{execute_mode(q,cancel,false)}
pub(super) fn execute_symbolic(q:&Value,cancel:&AtomicBool)->Result<Value,String>{execute_mode(q,cancel,true)}
fn execute_mode(q:&Value,cancel:&AtomicBool,symbolic:bool)->Result<Value,String>{
    let mut s=if let Some(cp)=q.get("checkpoint"){
        let s:State=decode(cp,"goal regression checkpoint")?;
        if s.schema!="asterion.control.goal-regression/1"||s.symbolic!=symbolic||s.revision!=digest("control.plan.problem",&json!({"initial":s.initial,"goal":s.goals,"operators":s.operators}))?{return Err("E_CONTINUATION: regression input identity".into());}
        if let Some(ex)=&s.active{if ex.operator>s.operators.len()||ex.fact>s.initial.len()||s.operators.get(ex.operator).is_some_and(|op|ex.effect>op.add.len()){return Err("E_CONTINUATION: regression cursor".into());}}s
    }else{State::new(q,symbolic)?};
    let grant=q.get("workGrant").map_or(Ok(10000),|v|v.as_u64().ok_or("E_TYPE: regression workGrant"))?;
    let memory=q.get("memoryBytes").map_or(Ok(64u64<<20),|v|v.as_u64().filter(|&n|n>0).ok_or("E_TYPE: regression memoryBytes"))?;
    let start=s.work;let mut size=serde_json::to_vec(&s).map_err(|e|e.to_string())?.len()as u64*8;let mut blocker=Value::Null;
    while s.work-start<grant&&(!s.agenda.is_empty()||s.active.is_some()){
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"cancelled"});break;}if size>memory{blocker=json!({"kind":"memory","minimumMemoryBytes":size});break;}
        let queued=s.agenda.len();let results=s.alternatives.len();
        if let Err(error)=s.step(){blocker=json!({"kind":if error.starts_with("E_RESOURCE")||error.starts_with("E_LIMIT"){"resource"}else{"regression"},"detail":error});break;}
        if s.agenda.len()>queued{size=size.saturating_add(serde_json::to_vec(s.agenda.back().unwrap()).map_err(|e|e.to_string())?.len()as u64*16+1024);}
        if s.alternatives.len()>results{size=size.saturating_add(serde_json::to_vec(s.alternatives.last().unwrap()).map_err(|e|e.to_string())?.len()as u64*16+1024);}
    }
    let complete=s.agenda.is_empty()&&s.active.is_none();let mut alternatives=s.alternatives.clone();
    alternatives.sort_by_key(|a|{let rows=a["requirements"].as_array().unwrap();(rows.iter().filter(|r|r["kind"]=="acquire-transition-or-observation").count(),rows.len(),a["actions"].as_array().unwrap().len())});
    Ok(json!({"state":if complete{"requirements-regressed"}else if blocker["kind"]=="regression"{"blocked"}else{"suspended"},"complete":complete,"objectiveComplete":false,"alternatives":alternatives,
        "progress":{"workThisGrant":s.work-start,"workTotal":s.work,"previousCandidatesReplayed":0,"variantCyclesCut":s.cycle_cuts},"checkpoint":s,"blocker":blocker,
        "scope":"requirements under supplied acquired effects; variant cycles are pruned; unsatisfied requirements remain acquisition objectives, not observations",
        "selfModelEvidence":{"missingEvidenceExplicit":true,"capabilityQualified":false,"sourceTruthIndependentlyEstablished":false},"hostAuthorityGranted":false}))
}
