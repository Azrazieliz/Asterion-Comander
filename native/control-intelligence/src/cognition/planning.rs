//! Goal-directed search over acquired native transition schemas. Plans are hypothetical
//! computational objects; they confer no host capability or execution authority.
use super::semantic::{anti_unify, substitute, substitute_atom, unify, unify_atom, variables, Atom, Bindings};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::{Arc,atomic::{AtomicBool,Ordering}};
fn decode<T:serde::de::DeserializeOwned>(v:&Value,name:&str)->Result<T,String>{serde_json::from_value(v.clone()).map_err(|e|format!("E_TYPE: {name}: {e}"))}
fn digest(domain:&str,v:&Value)->Result<String,String>{asterion_store::operative::digest(domain,v).map_err(|e|e.to_string())}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Operator {
    pub id:String,pub action:Value,pub preconditions:Vec<Atom>,pub add:Vec<Atom>,pub delete:Vec<Atom>,pub sources:Vec<String>,
    #[serde(default)]pub constraints:Vec<Constraint>,
    #[serde(default)]pub independently_qualified:bool,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Constraint {pub relation:String,pub left:Value,pub right:Value}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct PlanStep {pub operator:String,pub action:Value,pub bindings:Bindings,pub sources:Vec<String>,pub before:String,pub after:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Node {facts:Vec<Atom>,parent:Option<usize>,step:Option<PlanStep>}
// Immutable witness/index tables are shared while stepping. A reversible
// expansion copy must not copy a world-sized vector on every binding transition.
#[derive(Debug,Default,PartialEq,Eq)]
struct Shared<T>(Arc<T>);
impl<T> Clone for Shared<T>{fn clone(&self)->Self{Self(self.0.clone())}}
impl<T> std::ops::Deref for Shared<T>{type Target=T;fn deref(&self)->&T{&self.0}}
impl<T:Serialize> Serialize for Shared<T>{fn serialize<S:serde::Serializer>(&self,s:S)->Result<S::Ok,S::Error>{self.0.as_ref().serialize(s)}}
impl<'de,T:Deserialize<'de>> Deserialize<'de> for Shared<T>{fn deserialize<D:serde::Deserializer<'de>>(d:D)->Result<Self,D::Error>{T::deserialize(d).map(|v|Self(Arc::new(v)))}}
fn empty_index(value:&Shared<BTreeMap<String,Vec<usize>>>)->bool{value.is_empty()}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct MatchFrame {premise:usize,candidate:usize,bindings:Bindings,
    // None is the original full-world cursor. A resumed legacy frame keeps its
    // exact cursor; only newly constructed frames use the indexed candidate set.
    #[serde(default,skip_serializing_if="Option::is_none")] candidates:Option<String>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Expansion {node:usize,operator:usize,stack:Vec<MatchFrame>,
    #[serde(default,skip_serializing_if="empty_index")] index:Shared<BTreeMap<String,Vec<usize>>>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] order:Vec<usize>,
    #[serde(default,skip_serializing_if="Option::is_none")] preparation:Option<usize>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Alternative {from:usize,to:usize,step:PlanStep}
fn signature(atom:&Atom)->String{format!("{}:{}:{}",atom.negative,atom.arguments.len(),atom.predicate)}
fn argument_key(signature:&str,position:usize,value:&Value)->String{json!(["argument",signature,position,value]).to_string()}
fn index_fact(index:&mut BTreeMap<String,Vec<usize>>,atom:&Atom,slot:usize){
    let signature=signature(atom);index.entry(signature.clone()).or_default().push(slot);
    for (position,value) in atom.arguments.iter().enumerate(){index.entry(argument_key(&signature,position,value)).or_default().push(slot);}
}
fn fact_index(facts:&[Atom])->Shared<BTreeMap<String,Vec<usize>>>{
    let mut index=BTreeMap::new();for (i,atom) in facts.iter().enumerate(){index_fact(&mut index,atom,i);}Shared(Arc::new(index))
}
fn premise_order(op:&Operator,index:&BTreeMap<String,Vec<usize>>)->Vec<usize>{
    let mut order:Vec<_>=(0..op.preconditions.len()).collect();
    order.sort_by_key(|&i|(index.get(&signature(&op.preconditions[i])).map_or(0,Vec::len),i));order
}
fn match_frame(op:&Operator,position:usize,bindings:Bindings,order:&[usize],index:&BTreeMap<String,Vec<usize>>,_facts:&[Atom])->Result<MatchFrame,String>{
    let key=if position==op.preconditions.len(){String::new()}else{
        let premise=&op.preconditions[order.get(position).copied().unwrap_or(position)];let signature=signature(premise);
        let mut selected=signature.clone();let mut size=index.get(&selected).map_or(0,Vec::len);
        for (position,argument) in premise.arguments.iter().enumerate(){
            let grounded=substitute(argument,&bindings)?;
            if variables(&grounded).is_empty(){
                let key=argument_key(&signature,position,&grounded);let count=index.get(&key).map_or(0,Vec::len);
                if count<size{selected=key;size=count;}
            }
        }selected
    };
    // Select a necessary-condition posting; exact unification still runs one
    // witness per grant transition. No eager unbudgeted scan or beam cutoff.
    Ok(MatchFrame{premise:position,candidate:0,bindings,candidates:Some(key)})
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct PlanState {
    schema:String,revision:String,initial:Vec<Atom>,goal:Vec<Atom>,operators:Vec<Operator>,nodes:Vec<Node>,
    frontier:VecDeque<usize>,visited:BTreeMap<String,usize>,expansion:Option<Expansion>,found:Option<usize>,work:u64,
    #[serde(default)] parallel_checkpoint:Option<Value>,#[serde(default)] verification:Option<Value>,
    #[serde(default)] alternatives:Vec<Alternative>,
    #[serde(default)] candidate_matches:u64,
    #[serde(default)] replan_history:Vec<Value>,
}
fn canonical(mut facts:Vec<Atom>)->Vec<Atom>{facts.sort_by_key(Atom::key);facts.dedup();facts}
fn state_key(facts:&[Atom])->Result<String,String>{digest("control.plan.world",&json!(facts))}
fn consistency(facts:&[Atom])->bool{let set=facts.iter().map(Atom::key).collect::<BTreeSet<_>>();facts.iter().all(|a|!set.contains(&a.opposite().key()))}
fn satisfied(facts:&[Atom],goal:&[Atom])->bool{goal.iter().all(|g|facts.contains(g)&&!facts.contains(&g.opposite()))}
pub fn validate_operator(op:&Operator)->Result<(),String>{
    if op.id.is_empty()||op.sources.is_empty()||op.sources.iter().any(String::is_empty){return Err("E_PROVENANCE: named operator and source dependencies".into());}
    let bound=op.preconditions.iter().flat_map(|a|a.arguments.iter().flat_map(variables)).collect::<BTreeSet<_>>();
    for a in op.preconditions.iter().chain(&op.add).chain(&op.delete){a.validate(false)?;}
    for v in std::iter::once(&op.action).chain(op.add.iter().chain(&op.delete).flat_map(|a|a.arguments.iter())).chain(op.constraints.iter().flat_map(|c|[&c.left,&c.right])){
        if variables(v).iter().any(|v|!bound.contains(v)){return Err("E_OPERATOR: action, effect and constraint variables must be bound by observed preconditions".into());}
    }
    for c in &op.constraints{if !matches!(c.relation.as_str(),"equal"|"different"|"less"|"less_equal"|"greater"|"greater_equal"){
        return Err("E_CONSTRAINT: unsupported exact structural/numeric relation".into());
    }}Ok(())
}
fn constraints_hold(op:&Operator,b:&Bindings)->Result<bool,String>{
    for c in &op.constraints{let left=substitute(&c.left,b)?;let right=substitute(&c.right,b)?;
        let holds=match c.relation.as_str(){"equal"=>left==right,"different"=>left!=right,_=>{
            let operator=match c.relation.as_str(){"less"=>"lt","less_equal"=>"le","greater"=>"gt","greater_equal"=>"ge",_=>return Err("E_CONSTRAINT: numeric comparison".into())};
            // Reuse WP09's represented-real comparison: no lossy u64/f64 bridge.
            let stop=AtomicBool::new(false);let mut budget=asterion_store::operative::Budget::new(asterion_store::operative::Limits::default(),&stop);
            let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":{"op":"compare","operator":operator,"numeric":"exact-real","args":[{"op":"const","value":left},{"op":"const","value":right}]}});
            let mut reject=|_:u32,_:&Value,_:u64,_:u64|->asterion_store::Result<(Value,u64)>{Err("E_PERMISSION: pure planning constraint".into())};
            asterion_store::native_program::execute(&program,&Value::Null,&mut budget,&mut reject).map_err(|e|e.to_string())?.as_bool().ok_or("E_TYPE: exact constraint result")?

        }};if !holds{return Ok(false);}
    }Ok(true)
}
pub fn apply_operator(facts:&[Atom],op:&Operator,b:&Bindings)->Result<Option<(Vec<Atom>,Value)>,String>{
    if !constraints_hold(op,b)?{return Ok(None);}
    for p in &op.preconditions{let p=substitute_atom(p,b)?;p.validate(true)?;if !facts.contains(&p)||facts.contains(&p.opposite()){return Ok(None);}}
    let action=substitute(&op.action,b)?;if !variables(&action).is_empty(){return Err("E_GROUND: unresolved action arguments".into());}
    let remove=op.delete.iter().map(|a|substitute_atom(a,b)).collect::<Result<Vec<_>,_>>()?;
    let add=op.add.iter().map(|a|substitute_atom(a,b)).collect::<Result<Vec<_>,_>>()?;
    for a in remove.iter().chain(&add){a.validate(true)?;}
    let mut out=facts.iter().filter(|a|!remove.contains(a)).cloned().collect::<Vec<_>>();out.extend(add);let out=canonical(out);
    if !consistency(&out){return Ok(None);}Ok(Some((out,action)))
}
impl PlanState{
    pub fn new(initial:Vec<Atom>,goal:Vec<Atom>,operators:Vec<Operator>)->Result<Self,String>{
        if goal.is_empty(){return Err("E_GOAL: nonempty evidenced target required".into());}
        for a in initial.iter().chain(&goal){a.validate(true)?;}
        if !consistency(&initial)||!consistency(&goal){return Err("E_CONTRADICTION: investigate inconsistent current state or goal before planning".into());}
        let mut ids=BTreeSet::new();for op in &operators{validate_operator(op)?;if !ids.insert(&op.id){return Err("E_ID: distinct operator identities".into());}}
        let initial=canonical(initial);let goal=canonical(goal);let root=state_key(&initial)?;
        Ok(Self{schema:"asterion.control.planning-continuation/1".into(),revision:digest("control.plan.problem",&json!({"initial":initial,"goal":goal,"operators":operators}))?,initial:initial.clone(),goal,operators,
            nodes:vec![Node{facts:initial,parent:None,step:None}],frontier:VecDeque::from([0]),visited:BTreeMap::from([(root,0)]),expansion:None,found:None,work:0,parallel_checkpoint:None,verification:None,alternatives:vec![],candidate_matches:0,replan_history:vec![]})
    }
    fn complete(&self)->bool{self.found.is_some()||(self.frontier.is_empty()&&self.expansion.is_none())}
    pub fn step(&mut self)->Result<bool,String>{
        if self.found.is_some(){return Ok(false);}
        if let Some(mut preparing)=self.expansion.take(){
            if let Some(cursor)=preparing.preparation{
                let world=&self.nodes[preparing.node].facts;
                if cursor<world.len(){
                    index_fact(Arc::make_mut(&mut preparing.index.0),&world[cursor],cursor);preparing.preparation=Some(cursor+1);
                }else{
                    let op=&self.operators[preparing.operator];preparing.order=premise_order(op,&preparing.index);
                    match match_frame(op,0,Bindings::new(),&preparing.order,&preparing.index,world){
                        Ok(frame)=>preparing.stack.push(frame),Err(error)=>{self.expansion=Some(preparing);return Err(error);}
                    }preparing.preparation=None;
                }
                self.expansion=Some(preparing);self.work=self.work.checked_add(1).ok_or("E_RESOURCE: planning counter representation")?;return Ok(true);
            }self.expansion=Some(preparing);
        }
        if let Some(mut ex)=self.expansion.clone(){
            if ex.operator>=self.operators.len(){return Err("E_CONTINUATION: operator cursor".into());}
            let op=&self.operators[ex.operator];let world=&self.nodes[ex.node].facts;
            if let Some(mut frame)=ex.stack.pop(){
                if frame.premise==op.preconditions.len(){
                    if let Some((after,action))=apply_operator(world,op,&frame.bindings)?{
                        let key=state_key(&after)?;
                        let step=PlanStep{operator:op.id.clone(),action,bindings:frame.bindings,sources:op.sources.clone(),before:state_key(world)?,after:key.clone()};
                        if let Some(&to)=self.visited.get(&key){
                            // Symbolic equality permits shared future computation,
                            // not erasure of a different action/provenance route.
                            self.alternatives.push(Alternative{from:ex.node,to,step});
                        }else{
                            let node=Node{facts:after,parent:Some(ex.node),step:Some(step)};
                            let index=self.nodes.len();self.nodes.push(node);self.visited.insert(key,index);self.frontier.push_back(index);
                        }
                    }
                }else{
                    let candidate_index=match &frame.candidates{Some(key)=>ex.index.get(key).and_then(|indices|indices.get(frame.candidate)).copied(),None=>Some(frame.candidate).filter(|&i|i<world.len())};
                    if let Some(index)=candidate_index{
                        let candidate=&world[index];let premise=ex.order.get(frame.premise).copied().unwrap_or(frame.premise);
                        frame.candidate+=1;ex.stack.push(frame.clone());let mut b=frame.bindings;
                        self.candidate_matches=self.candidate_matches.checked_add(1).ok_or("E_RESOURCE: planning match counter")?;
                        if !world.contains(&candidate.opposite())&&unify_atom(&op.preconditions[premise],candidate,&mut b)?{
                            let next=if frame.candidates.is_some(){match_frame(op,frame.premise+1,b,&ex.order,&ex.index,world)?}
                                else{MatchFrame{premise:frame.premise+1,candidate:0,bindings:b,candidates:None}};
                            ex.stack.push(next);
                        }
                    }
                }
            }else{
                ex.operator+=1;
                if ex.operator<self.operators.len(){
                    // A legacy expansion may finish its old operator before
                    // switching to indexed enumeration at this exact boundary.
                    if ex.index.is_empty()&&!world.is_empty(){ex.preparation=Some(0);ex.order.clear();}
                    else{ex.order=premise_order(&self.operators[ex.operator],&ex.index);
                        ex.stack.push(match_frame(&self.operators[ex.operator],0,Bindings::new(),&ex.order,&ex.index,world)?);}

                }
            }
            if ex.operator<self.operators.len(){self.expansion=Some(ex);}else{self.expansion=None;}
        }else if let Some(node)=self.frontier.pop_front(){
            if satisfied(&self.nodes[node].facts,&self.goal){self.found=Some(node);}
            else if !self.operators.is_empty(){
                self.expansion=Some(Expansion{node,operator:0,stack:vec![],index:Shared::default(),order:vec![],preparation:Some(0)});
            }
        }else{return Ok(false);}
        self.work=self.work.checked_add(1).ok_or("E_RESOURCE: planning counter representation")?;Ok(true)
    }
    pub fn plan(&self)->Result<Vec<PlanStep>,String>{
        let Some(mut cursor)=self.found else{return Ok(vec![])};let mut result=Vec::new();let mut seen=BTreeSet::new();
        while let Some(node)=self.nodes.get(cursor){if !seen.insert(cursor){return Err("E_CONTINUATION: cyclic planning ancestry".into());}
            if let Some(step)=&node.step{result.push(step.clone());}
            let Some(parent)=node.parent else{break};if parent>=cursor{return Err("E_CONTINUATION: invalid planning ancestry".into());}cursor=parent;
        }result.reverse();Ok(result)
    }
    fn validate_resume(&self)->Result<(),String>{
        if self.schema!="asterion.control.planning-continuation/1"||self.nodes.is_empty(){return Err("E_VERSION: planning continuation".into());}
        if self.revision!=digest("control.plan.problem",&json!({"initial":self.initial,"goal":self.goal,"operators":self.operators}))?{
            return Err("E_REVISION: planning problem changed inside checkpoint".into());
        }
        if self.frontier.iter().any(|&i|i>=self.nodes.len())||self.found.is_some_and(|i|i>=self.nodes.len()){
            return Err("E_CONTINUATION: planning node cursor".into());
        }
        for alternative in &self.alternatives{if alternative.from>=self.nodes.len()||alternative.to>=self.nodes.len(){return Err("E_CONTINUATION: equivalent route cursor".into());}}
        if let Some(e)=&self.expansion{
            if e.node>=self.nodes.len()||e.operator>=self.operators.len(){return Err("E_CONTINUATION: planning expansion".into());}
            let n=self.operators[e.operator].preconditions.len();let facts=&self.nodes[e.node].facts;
            if !e.order.is_empty()&&(e.order.len()!=n||e.order.iter().copied().collect::<BTreeSet<_>>()!=(0..n).collect()){
                return Err("E_CONTINUATION: planning premise permutation".into());
            }
            let indexed=e.preparation.unwrap_or(facts.len());
            if indexed>facts.len()||e.preparation.is_some()&&!e.stack.is_empty(){return Err("E_CONTINUATION: planning index cursor".into());}
            let indexed_mode=e.preparation.is_some()||!e.index.is_empty()||!e.order.is_empty()||e.stack.iter().any(|f|f.candidates.is_some());
            if indexed_mode&&e.index!=fact_index(&facts[..indexed]){return Err("E_CONTINUATION: planning fact index".into());}
            for f in &e.stack{
                if f.premise>n||f.candidates.as_ref().is_some_and(|key|f.candidate>e.index.get(key).map_or(0,Vec::len)){
                    return Err("E_CONTINUATION: planning binding cursor".into());
                }
                if f.candidates.is_some()&&f.candidates!=match_frame(&self.operators[e.operator],f.premise,f.bindings.clone(),&e.order,&e.index,facts)?.candidates{
                    return Err("E_CONTINUATION: planning candidates differ from exact indexed witnesses".into());
                }
            }
        }Ok(())
    }

}
/// Independent transition replay never trusts a planner's asserted final state or
/// successful goal flag. Real execution receipts remain a separate host obligation.
pub fn verify(initial:&[Atom],goal:&[Atom],operators:&[Operator],plan:&[PlanStep])->Result<Value,String>{
    let mut world=canonical(initial.to_vec());if !consistency(&world){return Err("E_CONTRADICTION: verification initial state".into());}
    let mut seen=BTreeSet::new();for op in operators{validate_operator(op)?;if !seen.insert(&op.id){return Err("E_ID: duplicate trusted operators".into());}}
    for step in plan{
        let op=operators.iter().find(|o|o.id==step.operator).ok_or("E_PROOF: unknown trusted operator")?;
        if state_key(&world)?!=step.before{return Err("E_PROOF: plan pre-state differs".into());}
        let Some((next,action))=apply_operator(&world,op,&step.bindings)?else{return Err("E_PROOF: inapplicable operator".into())};
        if action!=step.action||state_key(&next)?!=step.after||op.sources!=step.sources{return Err("E_PROOF: action or effect receipt mismatch".into());}world=next;
    }
    if !satisfied(&world,goal){return Err("E_PROOF: proposed plan does not establish all goal atoms".into());}
    Ok(json!({"verified":true,"steps":plan.len(),"predictedFinalState":world,"objectiveComplete":false,"executionObserved":false,"scope":"independent symbolic transition replay under trusted operator semantics"}))
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Transition {id:String,source:String,before:Vec<Atom>,action:Value,after:Vec<Atom>}
fn transition_shape(t:&Transition)->Result<Value,String>{
    if t.id.is_empty()||t.source.is_empty(){return Err("E_PROVENANCE: actual transition evidence required".into());}
    for a in t.before.iter().chain(&t.after){a.validate(true)?;}if !variables(&t.action).is_empty(){return Err("E_GROUND: observed action".into());}
    let before=canonical(t.before.clone());let after=canonical(t.after.clone());
    if !consistency(&before)||!consistency(&after){return Err("E_CONTRADICTION: transition observation".into());}
    let add=after.iter().filter(|a|!before.contains(a)).cloned().collect::<Vec<_>>();
    let delete=before.iter().filter(|a|!after.contains(a)).cloned().collect::<Vec<_>>();
    Ok(json!({"action":t.action,"preconditions":before,"add":add,"delete":delete}))
}
mod acquisition;
mod parallel;
mod regression;
mod replanning;
pub fn learn(q:&Value)->Result<Value,String>{acquisition::execute(q,&AtomicBool::new(false))}

pub fn execute_cancelable(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    match q["operation"].as_str().ok_or("E_TYPE: planning operation")?{
        "cognition.plan.learn"=>return acquisition::execute(q,cancel),
        "cognition.plan.parallelize"=>return parallel::execute(q,cancel),
        "cognition.plan.regress"=>return regression::execute(q,cancel),
        "cognition.plan.replan"=>return replanning::execute(q,cancel),
        "cognition.plan.verify"=>return verify(&decode::<Vec<Atom>>(&q["initial"],"initial")?,&decode::<Vec<Atom>>(&q["goal"],"goal")?,&decode::<Vec<Operator>>(&q["operators"],"trusted operators")?,&decode::<Vec<PlanStep>>(&q["plan"],"plan")?),
        "cognition.plan.search"=>{},_=>return Err("E_UNSUPPORTED: planning operation".into())
    }
    let mut s=if let Some(v)=q.get("checkpoint"){let s:PlanState=decode(v,"planning checkpoint")?;s.validate_resume()?;
        for (name,value) in [("initial",json!(s.initial)),("goal",json!(s.goal)),("operators",json!(s.operators))]{
            if q.get(name).is_some_and(|current|current!=&value){return Err(format!("E_REVISION: {name} changed while resuming planning; use explicit replan"));}
        }s}
        else{PlanState::new(decode(&q["initial"],"initial state")?,decode(&q["goal"],"goal")?,decode(&q["operators"],"operators")?)?};
    let grant=q.get("workGrant").map_or(Ok(10000),|v|v.as_u64().ok_or("E_TYPE: workGrant"))?;
    let memory=q.get("memoryBytes").map_or(Ok(64u64<<20),|v|v.as_u64().filter(|&n|n>0).ok_or("E_TYPE: memoryBytes"))?;
    let start=s.work;let mut size=serde_json::to_vec(&s).map_err(|e|e.to_string())?.len()as u64*8;let mut why="work-grant".to_owned();let mut blocked=false;let mut required_memory=size;
    while s.work-start<grant&&!s.complete(){
        if cancel.load(Ordering::Acquire){why="cancelled".into();break;}if size>memory{why="memory-grant".into();break;}
        let index_growth=s.expansion.as_ref().and_then(|e|e.preparation.and_then(|i|s.nodes[e.node].facts.get(i))).map(|atom|{
            let signature=signature(atom);let mut bytes=signature.len()as u64*8+128;
            for (position,value) in atom.arguments.iter().enumerate(){bytes=bytes.saturating_add(argument_key(&signature,position,value).len()as u64*8+128);}bytes
        }).unwrap_or(0);
        required_memory=size.saturating_add(index_growth);if required_memory>memory{why="memory-grant".into();break;}
        let count=s.nodes.len();let alternatives=s.alternatives.len();if let Err(error)=s.step(){blocked=!error.starts_with("E_RESOURCE")&&!error.starts_with("E_LIMIT");why=error;break;}size=size.saturating_add(index_growth);if s.nodes.len()>count{size=size.saturating_add(serde_json::to_vec(s.nodes.last().unwrap()).map_err(|e|e.to_string())?.len()as u64*16+1024);}if s.alternatives.len()>alternatives{size=size.saturating_add(serde_json::to_vec(s.alternatives.last().unwrap()).map_err(|e|e.to_string())?.len()as u64*16+512);}
    }
    let plan=s.plan()?;let found=s.found.is_some();let exhausted=s.complete()&&!found;
    if found&&s.verification.is_none(){s.verification=Some(verify(&s.initial,&s.goal,&s.operators,&plan)?);}
    let parallelism=if found{
        let remaining=grant.saturating_sub(s.work-start);
        let request=if let Some(cp)=&s.parallel_checkpoint{json!({"checkpoint":cp,"workGrant":remaining,"memoryBytes":memory})}
            else{json!({"initial":s.initial,"goal":s.goal,"operators":s.operators,"plan":plan,"workGrant":remaining,"memoryBytes":memory})};
        let result=parallel::execute(&request,cancel)?;s.parallel_checkpoint=Some(result["checkpoint"].clone());
        s.work=s.work.saturating_add(result["progress"]["workThisGrant"].as_u64().unwrap_or(0));result
    }else{Value::Null};
    let complete=found&&parallelism["complete"]==true;
    let verification=s.verification.clone().unwrap_or(Value::Null);
    Ok(json!({"state":if complete{"plan_found"}else if exhausted{"unresolved"}else if blocked||parallelism["state"]=="blocked"{"blocked"}else{"suspended"},"complete":complete,"objectiveComplete":false,
        "blocker":if why=="memory-grant"{json!({"kind":"memory","minimumMemoryBytes":required_memory.max(size)})}else{Value::Null},
        "reason":if complete{"execution-and-observation-required"}else if found{"parallel-decomposition"}else if exhausted{"no-plan-in-current-acquired-transition-model"}else{&why},"plan":plan,"verification":verification,"parallelism":parallelism,
        "progress":{"workThisGrant":s.work-start,"workTotal":s.work,"states":s.nodes.len(),"frontier":s.frontier.len(),"candidateMatches":s.candidate_matches,"equivalentTransitionsRetained":s.alternatives.len(),"previousWorkReplayed":0},
        "equivalentTransitions":s.alternatives,"equivalenceScope":"identical complete symbolic state under the same acquired operators; distinct action and source routes retained",
        "checkpoint":s,"hostAuthorityGranted":false,"missingCompetence":if exhausted{json!(["acquire additional transitions or reconcile the goal and observations"])}else{json!([])}}))
}
#[cfg(test)]mod tests{
    use super::*;
    fn a(p:&str,args:Value)->Atom{decode(&json!({"predicate":p,"arguments":args}),"a").unwrap()}
    fn operator()->Operator{Operator{id:"transport".into(),action:json!({"move":{"var":"x"},"from":{"var":"a"},"to":{"var":"b"}}),
        preconditions:vec![a("at",json!([{"var":"x"},{"var":"a"}])),a("route",json!([{"var":"a"},{"var":"b"}]))],add:vec![a("at",json!([{"var":"x"},{"var":"b"}]))],delete:vec![a("at",json!([{"var":"x"},{"var":"a"}]))],sources:vec!["observed/transport".into()],constraints:vec![],independently_qualified:false}}
    #[test]fn relational_plan_survives_each_cursor_and_replays(){
        let initial=vec![a("at",json!(["sample","laboratory"])),a("route",json!(["laboratory","airlock"])),a("route",json!(["airlock","spectrometer"]))];let goal=vec![a("at",json!(["sample","spectrometer"]))];let ops=vec![operator()];let mut s=PlanState::new(initial.clone(),goal.clone(),ops.clone()).unwrap();let mut rounds=0;
        while !s.complete(){s.step().unwrap();s=serde_json::from_value(serde_json::to_value(&s).unwrap()).unwrap();rounds+=1;assert!(rounds<2000);}
        let plan=s.plan().unwrap();assert_eq!(plan.len(),2);assert_eq!(verify(&initial,&goal,&ops,&plan).unwrap()["verified"],true);
        let mut forged=plan.clone();forged[0].action=json!({"invented":true});assert!(verify(&initial,&goal,&ops,&forged).is_err());
    }
    #[test]fn learns_transferable_transition_from_source_disjoint_observations(){
        let obs=|id:&str,source:&str,x:&str,a0:&str,z:&str|json!({"id":id,"source":source,"action":{"move":x,"from":a0,"to":z},"before":[a("at",json!([x,a0])),a("route",json!([a0,z]))],"after":[a("at",json!([x,z])),a("route",json!([a0,z]))]});
        let q=json!({"observations":[obs("one","experiment/one","box","x","y"),obs("two","experiment/two","probe","m","n")],"validation":[obs("three","evaluation/three","sample","lab","sensor")]});
        let learned=learn(&q).unwrap();assert_eq!(learned["validation"][0]["predictedTransitionMatches"],true);
        let op:Operator=decode(&learned["operator"],"op").unwrap();assert!(!variables(&op.action).is_empty());
        assert_eq!(learned["canonicalWrite"],false);assert!(!op.independently_qualified);
    }
    #[test]fn explicit_negative_preconditions_do_not_use_absence_as_evidence(){
        let mut op=operator();op.preconditions.push(a("blocked",json!([{"var":"x"}])).opposite());
        let mut s=PlanState::new(vec![a("at",json!(["box","x"])),a("route",json!(["x","y"]))],vec![a("at",json!(["box","y"]))],vec![op]).unwrap();
        while s.step().unwrap(){}assert!(s.found.is_none());
    }
}
#[cfg(test)]mod continuation_tests{
    use super::*;
    fn a(p:&str,args:Value)->Atom{decode(&json!({"predicate":p,"arguments":args}),"a").unwrap()}
    fn observation(id:&str,source:&str,who:&str,from:&str,to:&str)->Value{json!({"id":id,"source":source,"action":{"relocate":who,"destination":to},"before":[a("at",json!([who,from])),a("reachable",json!([from,to]))],"after":[a("at",json!([who,to])),a("reachable",json!([from,to]))]})}
    #[test]fn acquired_transition_validation_resumes_without_replaying_examples(){
        let q=json!({"operation":"cognition.plan.learn","observations":[observation("a","first","a","b","c"),observation("d","second","d","e","f")],"validation":[observation("x","third","specimen","lab","sensor"),observation("y","fourth","parcel","source","target")]});
        let single=learn(&q).unwrap();let mut resumed=q.clone();resumed["workGrant"]=json!(1);let mut rounds=0;
        let result=loop{let r=learn(&resumed).unwrap();if r["complete"]==true{break r;}resumed=json!({"operation":"cognition.plan.learn","checkpoint":r["checkpoint"],"workGrant":1});rounds+=1;assert!(rounds<200);};
        assert_eq!(result["operator"],single["operator"]);assert_eq!(result["validation"],single["validation"]);assert_eq!(result["progress"]["workTotal"],single["progress"]["workTotal"]);
    }
    #[test]fn wide_integer_constraint_uses_actual_wp09_numeric_order(){
        let mut op=Operator{id:"wider".into(),action:json!("accept"),preconditions:vec![],add:vec![],delete:vec![],sources:vec!["test/order".into()],constraints:vec![Constraint{relation:"greater".into(),left:json!(18446744073709551615u64),right:json!(18446744073709551614u64)}],independently_qualified:false};
        assert!(constraints_hold(&op,&Bindings::new()).unwrap());op.constraints[0].relation="less".into();assert!(!constraints_hold(&op,&Bindings::new()).unwrap());
    }
}

#[cfg(test)]mod indexed_planning_tests{
    use super::*;
    fn a(p:&str,args:Value)->Atom{decode(&json!({"predicate":p,"arguments":args}),"a").unwrap()}
    fn op(id:&str)->Operator{Operator{id:id.into(),action:json!({"assemble":{"var":"x"}}),preconditions:vec![a("ready",json!([{"var":"x"}]))],add:vec![a("done",json!([{"var":"x"}]))],delete:vec![],sources:vec![format!("procedure/{id}")],constraints:vec![],independently_qualified:false}}
    #[test]fn indexed_witnesses_skip_irrelevant_predicates_and_keep_equivalent_routes(){
        let mut initial=vec![a("ready",json!(["sample"]))];
        for i in 0..800{initial.push(a(&format!("unrelated-{i}"),json!([i])));}
        let mut s=PlanState::new(initial,vec![a("done",json!(["sample"]))],vec![op("manual"),op("robotic")]).unwrap();
        while !s.complete(){s.step().unwrap();}
        assert_eq!(s.candidate_matches,2);assert_eq!(s.alternatives.len(),1);
        assert_eq!(s.alternatives[0].step.operator,"robotic");assert_eq!(s.nodes.len(),2);
        assert_eq!(verify(&s.initial,&s.goal,&s.operators,&s.plan().unwrap()).unwrap()["verified"],true);
    }
    #[test]fn selected_witnesses_are_exact_and_tampered_cursors_fail_closed(){
        let mut s=PlanState::new(vec![a("ready",json!(["one"])),a("ready",json!(["two"]))],vec![a("done",json!(["two"]))],vec![op("compose")]).unwrap();
        s.step().unwrap();while s.expansion.as_ref().unwrap().preparation.is_some(){s.step().unwrap();}s.validate_resume().unwrap();
        let mut forged=s.clone();forged.expansion.as_mut().unwrap().stack[0].candidates=Some("wrong-posting".into());
        assert!(forged.validate_resume().is_err());
        let mut expected=s.clone();while !expected.complete(){expected.step().unwrap();}
        while !s.complete(){s.step().unwrap();s=decode(&json!(s),"restored").unwrap();s.validate_resume().unwrap();}
        assert_eq!(json!(s.plan().unwrap()),json!(expected.plan().unwrap()));assert_eq!(s.work,expected.work);
        let mut changed=json!({"operation":"cognition.plan.search","checkpoint":s,"goal":[a("done",json!(["elsewhere"]))]});
        assert!(execute_cancelable(&changed,&AtomicBool::new(false)).is_err());changed.as_object_mut().unwrap().remove("goal");
        assert!(execute_cancelable(&changed,&AtomicBool::new(false)).is_ok());
    }
}
