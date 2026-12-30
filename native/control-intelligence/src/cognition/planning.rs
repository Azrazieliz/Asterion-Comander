//! Goal-directed search over acquired native transition schemas. Plans are hypothetical
//! computational objects; they confer no host capability or execution authority.
use super::semantic::{anti_unify, substitute, substitute_atom, unify, unify_atom, variables, Atom, Bindings};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
fn decode<T:serde::de::DeserializeOwned>(v:&Value,name:&str)->Result<T,String>{T::deserialize(v).map_err(|e|format!("E_TYPE: {name}: {e}"))}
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
struct Node {facts:Vec<Atom>,parent:Option<usize>,step:Option<PlanStep>,#[serde(default)] milestone:usize,#[serde(default)] depth:usize}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct MatchFrame {premise:usize,candidate:usize,bindings:Bindings,#[serde(default,skip_serializing_if="Option::is_none")]remaining:Option<Vec<usize>>,#[serde(default,skip_serializing_if="Option::is_none")]selected:Option<usize>}
impl MatchFrame{fn start(arity:usize,guided:bool)->Self{Self{premise:0,candidate:0,bindings:Bindings::new(),remaining:guided.then(||(0..arity).collect()),selected:None}}}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Expansion {node:usize,operator:usize,stack:Vec<MatchFrame>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct PlanState {
    schema:String,revision:String,initial:Vec<Atom>,goal:Vec<Atom>,operators:Vec<Operator>,nodes:Vec<Node>,
    frontier:BTreeSet<usize>,visited:BTreeMap<String,usize>,expansion:Option<Expansion>,found:Option<usize>,work:u64,
    #[serde(default)] parallel_checkpoint:Option<Value>,#[serde(default)] verification:Option<Value>,
    #[serde(default)] milestones:Vec<Vec<Atom>>,#[serde(default)] invariants:Vec<Atom>,
    // Derived only from the actual current problem/state. Neither a saved nor
    // an externally supplied checkpoint can inject these accelerators.
    #[serde(skip)] relevant:Option<BTreeSet<usize>>,
    #[serde(skip)] match_index:Option<binding_agenda::MatchIndex>,
    #[serde(default)] causal_guidance:bool,#[serde(default)] agenda_turn:u64,#[serde(default,skip_serializing_if="BTreeMap::is_empty")] agenda_scores:BTreeMap<usize,causal_agenda::Priority>,#[serde(skip)] agenda:Option<causal_agenda::Agenda>,
    #[serde(default,skip_serializing_if="Option::is_none")] backward_checkpoint:Option<Value>,
    #[serde(default)] backward_done:bool,#[serde(default)] backward_work:u64,
    #[serde(default,skip_serializing_if="Vec::is_empty")] backward_requirements:Vec<Value>,
    #[serde(default)] backward_plan_replayed:bool,
}
fn canonical(mut facts:Vec<Atom>)->Vec<Atom>{facts.sort_by_key(Atom::key);facts.dedup();facts}
fn state_key(facts:&[Atom])->Result<String,String>{digest("control.plan.world",&json!(facts))}
fn consistency(facts:&[Atom])->bool{let set=facts.iter().map(Atom::key).collect::<BTreeSet<_>>();facts.iter().all(|a|!set.contains(&a.opposite().key()))}
fn satisfied(facts:&[Atom],goal:&[Atom])->bool{goal.iter().all(|g|facts.contains(g)&&!facts.contains(&g.opposite()))}
// State identity includes attained ordered obligations. Returning to the
// same world after completing a milestone is a different planning state.
fn advance_milestones(facts:&[Atom],milestones:&[Vec<Atom>],mut at:usize)->usize{
    while at<milestones.len()&&satisfied(facts,&milestones[at]){at+=1;}at
}
fn search_key(facts:&[Atom],milestone:usize,ordered:bool)->Result<String,String>{
    if ordered{digest("control.plan.ordered-world",&json!({"facts":facts,"milestone":milestone}))}else{state_key(facts)}
}
fn problem_revision(initial:&[Atom],goal:&[Atom],operators:&[Operator],milestones:&[Vec<Atom>],invariants:&[Atom])->Result<String,String>{
    if milestones.is_empty()&&invariants.is_empty(){return digest("control.plan.problem",&json!({"initial":initial,"goal":goal,"operators":operators}));}
    digest("control.plan.constrained-problem",&json!({"initial":initial,"goal":goal,"operators":operators,"milestones":milestones,"invariants":invariants}))
}
fn relation_key(atom:&Atom)->(String,usize){(atom.predicate.clone(),atom.arguments.len())}
/// Exact conservative backward relevance. Both polarities share a key:
/// removing a conflicting opposite fact can enable an effect, even when it
/// does not directly add a goal. Include every premise and effect of each
/// connected operator, so omitted operators cannot affect goal reachability
/// or the consistency checks of the retained transition closure.
fn relevant_operators(goal:&[Atom],operators:&[Operator])->BTreeSet<usize>{
    let mut effects:BTreeMap<(String,usize),Vec<usize>>=BTreeMap::new();
    for (i,op) in operators.iter().enumerate(){
        for atom in op.add.iter().chain(&op.delete){
            effects.entry(relation_key(atom)).or_default().push(i);
        }
    }
    let mut pending=VecDeque::from_iter(goal.iter().map(relation_key));
    let mut relations=BTreeSet::new();let mut selected=BTreeSet::new();
    while let Some(key)=pending.pop_front(){
        if !relations.insert(key.clone()){continue;}
        for &i in effects.get(&key).into_iter().flatten(){
            if selected.insert(i){
                let op=&operators[i];
                pending.extend(op.preconditions.iter().chain(&op.add).chain(&op.delete).map(relation_key));
            }
        }
    }
    selected
}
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
fn exact_constraint(c:&Constraint,left:&Value,right:&Value)->Result<bool,String>{
 Ok(match c.relation.as_str(){"equal"=>left==right,"different"=>left!=right,_=>{
  let operator=match c.relation.as_str(){"less"=>"lt","less_equal"=>"le","greater"=>"gt","greater_equal"=>"ge",_=>return Err("E_CONSTRAINT: numeric comparison".into())};
  let stop=AtomicBool::new(false);let mut budget=asterion_store::operative::Budget::new(asterion_store::operative::Limits::default(),&stop);
  let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":{"op":"compare","operator":operator,"numeric":"exact-real","args":[{"op":"const","value":left},{"op":"const","value":right}]}});
  let mut reject=|_:u32,_:&Value,_:u64,_:u64|->asterion_store::Result<(Value,u64)>{Err("E_PERMISSION: pure planning constraint".into())};
  asterion_store::native_program::execute(&program,&Value::Null,&mut budget,&mut reject).map_err(|e|e.to_string())?.as_bool().ok_or("E_TYPE: exact constraint result")?
 }})
}
fn constraints_hold(op:&Operator,b:&Bindings)->Result<bool,String>{
 for c in &op.constraints{let left=substitute(&c.left,b)?;let right=substitute(&c.right,b)?;if !variables(&left).is_empty()||!variables(&right).is_empty(){return Err("E_GROUND: unresolved planning constraint".into());}if !exact_constraint(c,&left,&right)?{return Ok(false);}}
 Ok(true)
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
fn validated_problem(initial:Vec<Atom>,goal:Vec<Atom>,operators:&[Operator],symbolic_goal:bool)->Result<(Vec<Atom>,Vec<Atom>),String>{
    if goal.is_empty(){return Err("E_GOAL: nonempty evidenced target required".into());}
    for a in &initial{a.validate(true)?;}
    for a in &goal{a.validate(!symbolic_goal)?;}
    if !consistency(&initial)||!consistency(&goal){return Err("E_CONTRADICTION: investigate inconsistent current state or goal before planning".into());}
    let mut ids=BTreeSet::new();for op in operators{validate_operator(op)?;if !ids.insert(&op.id){return Err("E_ID: distinct operator identities".into());}}
    Ok((canonical(initial),canonical(goal)))
}
impl PlanState{
    pub fn new(initial:Vec<Atom>,goal:Vec<Atom>,operators:Vec<Operator>)->Result<Self,String>{
        Self::constrained(initial,goal,operators,vec![],vec![])
    }
    pub fn constrained(initial:Vec<Atom>,goal:Vec<Atom>,operators:Vec<Operator>,milestones:Vec<Vec<Atom>>,invariants:Vec<Atom>)->Result<Self,String>{
        let (initial,goal)=validated_problem(initial,goal,&operators,false)?;
        for phase in &milestones{if phase.is_empty()||!consistency(phase){return Err("E_GOAL: nonempty consistent ordered milestone".into());}for a in phase{a.validate(true)?;}}
        for a in &invariants{a.validate(true)?;}
        if !consistency(&invariants)||!satisfied(&initial,&invariants){return Err("E_INVARIANT: initial evidence does not establish protected constraints".into());}
        let milestones=milestones.into_iter().map(canonical).collect::<Vec<_>>();let invariants=canonical(invariants);
        let milestone=advance_milestones(&initial,&milestones,0);let root=search_key(&initial,milestone,!milestones.is_empty())?;
        let revision=problem_revision(&initial,&goal,&operators,&milestones,&invariants)?;
        Ok(Self{schema:"asterion.control.planning-continuation/1".into(),revision,initial:initial.clone(),goal,operators,
            nodes:vec![Node{facts:initial,parent:None,step:None,milestone,depth:0}],frontier:BTreeSet::from([0]),visited:BTreeMap::from([(root,0)]),expansion:None,found:None,work:0,parallel_checkpoint:None,verification:None,relevant:None,match_index:None,milestones,invariants,causal_guidance:true,agenda_turn:0,agenda_scores:BTreeMap::new(),agenda:None,backward_checkpoint:None,backward_done:false,backward_work:0,backward_requirements:vec![],backward_plan_replayed:false})
    }
    fn complete(&self)->bool{self.found.is_some()||(self.frontier.is_empty()&&self.expansion.is_none())}
    fn index_reservation(&self)->u64{
        let atoms=self.expansion.as_ref().map(|e|e.node).or_else(||self.frontier.first().copied())
            .and_then(|i|self.nodes.get(i)).map_or(0,|node|node.facts.len() as u64);
        let schema_atoms=self.operators.iter().fold(0u64,|n,op|n.saturating_add((op.preconditions.len()+op.add.len()+op.delete.len()) as u64));
        atoms.saturating_add(schema_atoms).saturating_mul(160).saturating_add(self.match_index.as_ref().map(binding_agenda::MatchIndex::reserve).unwrap_or_else(||if self.causal_guidance{atoms.saturating_mul(512).min(8<<20)}else{0})).saturating_add(self.agenda.as_ref().map(causal_agenda::Agenda::reserve).unwrap_or_else(||if self.causal_guidance{schema_atoms.saturating_mul(384).saturating_add(self.frontier.len()as u64*128)}else{0}))
    }
    pub fn step(&mut self)->Result<bool,String>{
        if self.found.is_some(){return Ok(false);}
        if self.relevant.is_none(){
            let mut obligations=self.goal.clone();obligations.extend(self.milestones.iter().flatten().cloned());obligations.extend(self.invariants.iter().cloned());
            self.relevant=Some(relevant_operators(&obligations,&self.operators));
        }
        let relevant=self.relevant.as_ref().unwrap();
        if self.causal_guidance&&self.agenda.is_none(){let mut agenda=causal_agenda::Agenda::compile(&self.operators,relevant,&self.goal,&self.milestones)?;agenda.rebuild(&self.nodes,&self.frontier,&mut self.agenda_scores);self.agenda=Some(agenda);}
        if let Some(mut ex)=self.expansion.clone(){
            if ex.operator>=self.operators.len(){return Err("E_CONTINUATION: operator cursor".into());}
            // An older checkpoint may be expanding an operator now proven
            // disconnected. Keep the original cursor numbering and ancestry.
            if !relevant.contains(&ex.operator){
                ex.stack.clear();
            }else{
                let op=&self.operators[ex.operator];let world=&self.nodes[ex.node].facts;
                if self.match_index.as_ref().is_none_or(|index|index.node!=ex.node){self.match_index=Some(binding_agenda::MatchIndex::build(ex.node,world,self.causal_guidance));}
                if let Some(mut frame)=ex.stack.pop(){
                    if frame.premise==op.preconditions.len(){
                        if let Some((after,action))=apply_operator(world,op,&frame.bindings)?{
                            if satisfied(&after,&self.invariants){
                                let milestone=advance_milestones(&after,&self.milestones,self.nodes[ex.node].milestone);
                                let key=search_key(&after,milestone,!self.milestones.is_empty())?;
                                if !self.visited.contains_key(&key){
                                    let receipt=state_key(&after)?;
                                    let node=Node{facts:after,parent:Some(ex.node),step:Some(PlanStep{operator:op.id.clone(),action,bindings:frame.bindings,sources:op.sources.clone(),before:state_key(world)?,after:receipt}),milestone,depth:self.nodes[ex.node].depth.saturating_add(1)};
                                    let index=self.nodes.len();self.nodes.push(node);self.visited.insert(key,index);self.frontier.insert(index);if let Some(agenda)=self.agenda.as_mut(){let rank=agenda.push(&self.nodes[index],index);self.agenda_scores.insert(index,rank);}
                                }
                            }
                        }
                    }else{
                        let index=self.match_index.as_ref().ok_or("E_CONTINUATION: exact state join index")?;
                        let chosen=if let Some(remaining)=&frame.remaining{match frame.selected{Some(i)=>Some(i),None=>index.choose(op,remaining,&frame.bindings,world)?}}else{Some(frame.premise)};
                        if let Some(at)=chosen{
                            frame.selected=frame.remaining.as_ref().map(|_|at);
                            if let Some(i)=index.next(op,at,&frame.bindings,frame.candidate,world)?{
                                let candidate=&world[i];frame.candidate=i+1;ex.stack.push(frame.clone());let mut b=frame.bindings.clone();
                                if !index.has(&candidate.opposite(),world)&&unify_atom(&op.preconditions[at],candidate,&mut b)?&&(!self.causal_guidance||binding_agenda::newly_grounded_constraints(op,&frame.bindings,&b)?){
                                    let remaining=frame.remaining.map(|mut rows|{rows.retain(|i|*i!=at);rows});
                                    ex.stack.push(MatchFrame{premise:frame.premise+1,candidate:0,bindings:b,remaining,selected:None});
                                }
                            }
                        }
                    }
                    // Preserve the ordinary per-frame cursor: advancing an
                    // operator is its own quantum, including after a match.
                    self.expansion=Some(ex);
                    self.work=self.work.checked_add(1).ok_or("E_RESOURCE: planning counter representation")?;
                    return Ok(true);
                }
            }
            if let Some(&next)=relevant.range(ex.operator+1..).next(){
                ex.operator=next;ex.stack.push(MatchFrame::start(self.operators[next].preconditions.len(),self.causal_guidance));
                self.expansion=Some(ex);
            }else{self.expansion=None;self.match_index=None;}
        }else if let Some(node)=if let Some(agenda)=self.agenda.as_mut(){let node=agenda.select(&self.nodes,&mut self.frontier,&mut self.agenda_scores,self.agenda_turn);self.agenda_turn=self.agenda_turn.saturating_add(u64::from(node.is_some()));node}else{self.frontier.pop_first()}{
            if self.nodes[node].milestone==self.milestones.len()&&satisfied(&self.nodes[node].facts,&self.goal){self.found=Some(node);}
            else if let Some(&operator)=relevant.iter().next(){self.expansion=Some(Expansion{node,operator,stack:vec![MatchFrame::start(self.operators[operator].preconditions.len(),self.causal_guidance)]});}
        }else{return Ok(false);}
        self.work=self.work.checked_add(1).ok_or("E_RESOURCE: planning counter representation")?;Ok(true)
    }
    /// Cooperative goal regression is activated only after actual forward
    /// exploration is substantial enough to justify a second proof search.
    /// The backward candidate never becomes a transition: each original
    /// step must independently replay against this exact current state,
    /// ordered milestones and protected invariants. Failed regression
    /// retains only acquisition alternatives, never a world assumption.
    fn apply_backward_candidate(&mut self,steps:&[PlanStep])->Result<bool,String>{
        let Ok(verification)=verify_constrained(&self.initial,&self.goal,&self.operators,steps,&self.milestones,&self.invariants)else{return Ok(false);};
        let mut world=self.initial.clone();let mut parent=0usize;let mut milestone=advance_milestones(&world,&self.milestones,0);
        let mut chain=Vec::new();
        for step in steps{let Some(op)=self.operators.iter().find(|o|o.id==step.operator)else{return Ok(false);};let Some((after,action))=apply_operator(&world,op,&step.bindings)?else{return Ok(false);};
            if state_key(&world)?!=step.before||state_key(&after)?!=step.after||action!=step.action||op.sources!=step.sources||!satisfied(&after,&self.invariants){return Ok(false);}
            milestone=advance_milestones(&after,&self.milestones,milestone);world=after.clone();
            let index=self.nodes.len()+chain.len();let depth=chain.len().saturating_add(1);chain.push(Node{facts:after,parent:Some(parent),step:Some(step.clone()),milestone,depth});parent=index;
        }
        if milestone!=self.milestones.len()||!satisfied(&world,&self.goal){return Ok(false);}
        self.nodes.extend(chain);self.found=Some(parent);self.verification=Some(verification);self.backward_plan_replayed=true;self.backward_done=true;self.backward_checkpoint=None;Ok(true)
    }
    fn backward_matches(&self,checkpoint:&Value)->bool{
        checkpoint["initial"]==json!(self.initial)&&checkpoint["goals"]==json!(self.goal)&&checkpoint["operators"]==json!(self.operators)&&checkpoint["symbolic"].as_bool().unwrap_or(false)==false
    }
    fn backward_eligible(&self)->bool{!self.backward_done&&self.found.is_none()&&self.causal_guidance&&self.operators.len()>=8&&(self.nodes.len()>=32||self.work>=1500)}
    fn backward_quantum(&mut self,work:u64,memory:u64,cancel:&AtomicBool)->Result<(),String>{
        if !self.backward_eligible()||work<64{return Ok(());}
        if self.backward_checkpoint.as_ref().is_some_and(|cp|!self.backward_matches(cp)){return Err("E_REVISION: backward proof alternative changed original planning state".into());}
        let request=if let Some(cp)=&self.backward_checkpoint{json!({"checkpoint":cp,"workGrant":work,"memoryBytes":memory})}else{json!({"initial":self.initial,"goal":self.goal,"operators":self.operators,"workGrant":work,"memoryBytes":memory})};
        let result=regression::execute(&request,cancel)?;
        let used=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);if used>work{return Err("E_RESOURCE: backward agenda exceeded granted work".into());}
        self.work=self.work.saturating_add(used);self.backward_work=self.backward_work.saturating_add(used);
        for alternative in result["alternatives"].as_array().into_iter().flatten().take(32){if alternative["forwardVerified"]==true&&alternative["requirements"].as_array().is_some_and(Vec::is_empty){
             if let Ok(steps)=decode::<Vec<PlanStep>>(&alternative["verifiedPlan"],"independently replayed backward candidate"){if steps.len()<=1024&&self.apply_backward_candidate(&steps)?{return Ok(());}}
        }}
        self.backward_requirements=result["alternatives"].as_array().into_iter().flatten().filter(|a|a["evidenceRequired"]==true).take(8).map(|a|json!({"requirements":a["requirements"],"originalActions":a["actions"],"evidenceRequired":true,"hypothesesAreFacts":false})).collect();
        if result["complete"]==true||result["state"]=="blocked"||result["blocker"]["kind"]=="memory"||used==0||self.backward_work>=16384{self.backward_done=true;self.backward_checkpoint=None;}
        else{let cp=result["checkpoint"].clone();if self.backward_matches(&cp)&&serde_json::to_vec(&cp).is_ok_and(|bytes|bytes.len()as u64*8<=memory){self.backward_checkpoint=Some(cp);}else{self.backward_done=true;self.backward_checkpoint=None;}}
        Ok(())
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
        if self.revision!=problem_revision(&self.initial,&self.goal,&self.operators,&self.milestones,&self.invariants)?{
            return Err("E_REVISION: planning problem changed across continuation".into());
        }
        if self.nodes.iter().any(|n|n.milestone>self.milestones.len()||!satisfied(&n.facts,&self.invariants)){return Err("E_CONTINUATION: constrained planning ancestry".into());}
        if self.frontier.iter().any(|&i|i>=self.nodes.len())||self.found.is_some_and(|i|i>=self.nodes.len()){return Err("E_CONTINUATION: planning node cursor".into());}
        if self.backward_checkpoint.as_ref().is_some_and(|cp|!self.backward_matches(cp)){return Err("E_REVISION: backward agenda original input identity".into());}
        if let Some(e)=&self.expansion{if e.node>=self.nodes.len()||e.operator>=self.operators.len()||e.stack.iter().any(|f|{let arity=self.operators[e.operator].preconditions.len();f.premise>arity||f.remaining.as_ref().is_some_and(|r|r.len()+f.premise!=arity||r.iter().any(|&i|i>=arity)||r.iter().collect::<BTreeSet<_>>().len()!=r.len()||f.selected.is_some_and(|i|!r.contains(&i)))||f.remaining.is_none()&&f.selected.is_some()}){
            return Err("E_CONTINUATION: planning binding cursor".into());}}
        Ok(())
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
fn verify_constrained(initial:&[Atom],goal:&[Atom],operators:&[Operator],plan:&[PlanStep],milestones:&[Vec<Atom>],invariants:&[Atom])->Result<Value,String>{
 let mut base=verify(initial,goal,operators,plan)?;
 if milestones.is_empty()&&invariants.is_empty(){return Ok(base);}
 let mut world=canonical(initial.to_vec());let mut at=advance_milestones(&world,milestones,0);
 if !satisfied(&world,invariants){return Err("E_PROOF: protected invariant absent initially".into());}
 let mut epochs=vec![json!({"step":0,"attainedMilestones":at})];
 for (i,step) in plan.iter().enumerate(){
  let op=operators.iter().find(|o|o.id==step.operator).ok_or("E_PROOF: trusted operator unavailable")?;
  let Some((next,_))=apply_operator(&world,op,&step.bindings)?else{return Err("E_PROOF: constrained replay failed".into());};
  if !satisfied(&next,invariants){return Err("E_PROOF: protected invariant violated during execution".into());}
  let advanced=advance_milestones(&next,milestones,at);
  if advanced!=at{epochs.push(json!({"step":i+1,"attainedMilestones":advanced}));}at=advanced;world=next;
 }
 if at!=milestones.len(){return Err("E_PROOF: ordered milestones not established".into());}
 base["orderedMilestonesVerified"]=json!(at);base["protectedInvariantsVerified"]=json!(invariants.len());base["milestoneTrace"]=json!(epochs);
 base["operationOrderingBeyondStateMilestonesClaimed"]=json!(false);Ok(base)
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
#[path="planning/acquisition.rs"] mod acquisition;
#[path="planning/causal_agenda.rs"] mod causal_agenda;
#[path="planning/binding_agenda.rs"] mod binding_agenda;
#[path="planning/parallel.rs"] mod parallel;
#[path="planning/regression.rs"] mod regression;
// Internal contextual language acquisition only. The public planning
// interface continues to require a grounded goal and cannot enter this mode.
pub fn symbolic_requirements(q:&Value,cancel:&AtomicBool)->Result<Value,String>{regression::execute_symbolic(q,cancel)}

pub fn learn(q:&Value)->Result<Value,String>{acquisition::execute(q,&AtomicBool::new(false))}

#[path="planning/source_projection.rs"] mod source_projection;
#[path="planning/source_search.rs"] mod source_search;
pub fn project_source_world(base:&[Atom],rules:&[super::semantic::Rule],work:u64,memory:u64,cancel:&AtomicBool)->Result<(Option<Vec<Atom>>,u64),String>{
 let mut projection=source_projection::Projection::new(base.to_vec(),rules.to_vec())?;let result=projection.advance(work,memory,cancel)?;Ok((result,projection.work))
}
pub fn direct_source_effects(base:&[Atom],world:&[Atom],op:&Operator,b:&Bindings)->Result<Option<(Vec<Atom>,Value,Vec<Atom>,Vec<Atom>)>,String>{source_projection::direct_transition(base,world,op,b)}
pub fn source_effects_hold(world:&[Atom],remove:&[Atom],add:&[Atom])->bool{source_projection::effects_hold(world,remove,add)}
pub fn execute_cancelable(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    if matches!(q["operation"].as_str(),Some("cognition.plan.search"|"cognition.plan.verify"))
        &&(q.get("sourceInitialFacts").is_some()||q.get("sourceRules").is_some()||q["checkpoint"]["schema"]==source_search::SCHEMA){
        return source_search::execute(q,cancel);
    }
    match q["operation"].as_str().ok_or("E_TYPE: planning operation")?{
        "cognition.plan.learn"=>return acquisition::execute(q,cancel),
        "cognition.plan.parallelize"=>return parallel::execute(q,cancel),
        "cognition.plan.regress"=>return regression::execute(q,cancel),
        "cognition.plan.verify"=>return verify_constrained(&decode::<Vec<Atom>>(&q["initial"],"initial")?,&decode::<Vec<Atom>>(&q["goal"],"goal")?,&decode::<Vec<Operator>>(&q["operators"],"trusted operators")?,&decode::<Vec<PlanStep>>(&q["plan"],"plan")?,&decode::<Vec<Vec<Atom>>>(q.get("milestones").unwrap_or(&json!([])),"ordered milestones")?,&decode::<Vec<Atom>>(q.get("invariants").unwrap_or(&json!([])),"protected invariants")?),
        "cognition.plan.search"=>{},_=>return Err("E_UNSUPPORTED: planning operation".into())
    }
    let mut s=if let Some(v)=q.get("checkpoint"){let s:PlanState=decode(v,"planning checkpoint")?;s.validate_resume()?;s}
        else{PlanState::constrained(decode(&q["initial"],"initial state")?,decode(&q["goal"],"goal")?,decode(&q["operators"],"operators")?,decode(q.get("milestones").unwrap_or(&json!([])),"ordered milestones")?,decode(q.get("invariants").unwrap_or(&json!([])),"protected invariants")?)?};
    let grant=q.get("workGrant").map_or(Ok(10000),|v|v.as_u64().ok_or("E_TYPE: workGrant"))?;
    let memory=q.get("memoryBytes").map_or(Ok(64u64<<20),|v|v.as_u64().filter(|&n|n>0).ok_or("E_TYPE: memoryBytes"))?;
    let start=s.work;let mut size=serde_json::to_vec(&s).map_err(|e|e.to_string())?.len()as u64*8;let mut why="work-grant".to_owned();let mut blocked=false;let mut blocker=Value::Null;
    // Give the independent backward proof lane a bounded minority of the
    // current renewable work grant, only when previous actual forward
    // exploration has become substantial. Exact forward search stays
    // available and its existing cursor is never discarded.
    let backward_reservation=size.saturating_add(s.index_reservation());
    if s.backward_eligible()&&backward_reservation<memory/2&&grant>=320&&!cancel.load(Ordering::Acquire){
        let allowance=(grant/5).min(2048);s.backward_quantum(allowance,memory-backward_reservation,cancel)?;
        size=serde_json::to_vec(&s).map_err(|e|e.to_string())?.len()as u64*8;
    }
    while s.work-start<grant&&!s.complete(){
        if cancel.load(Ordering::Acquire){why="cancelled".into();blocker=json!({"kind":"cancelled"});break;}
        let minimum=size.saturating_add(s.index_reservation());
        if minimum>memory{why="memory-grant".into();blocker=json!({"kind":"memory","minimumMemoryBytes":minimum});break;}
        let count=s.nodes.len();if let Err(error)=s.step(){blocked=!error.starts_with("E_RESOURCE")&&!error.starts_with("E_LIMIT");why=error;break;}if s.nodes.len()>count{size=size.saturating_add(serde_json::to_vec(s.nodes.last().unwrap()).map_err(|e|e.to_string())?.len()as u64*16+1024);}
    }
    let plan=s.plan()?;let found=s.found.is_some();let exhausted=s.complete()&&!found;
    if found&&s.verification.is_none(){s.verification=Some(verify_constrained(&s.initial,&s.goal,&s.operators,&plan,&s.milestones,&s.invariants)?);}
    // The existing parallel decomposition certifies ordinary conjunctions.
    // Preserve the actual proven order until a constrained parallel proof exists.
    let parallelism=if found&&(!s.milestones.is_empty()||!s.invariants.is_empty()){
        json!({"state":"constrained-order-retained","complete":true,"parallelizationQualified":false})
    }else if found{
        let remaining=grant.saturating_sub(s.work-start);
        let parent=(serde_json::to_vec(&s).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8).saturating_add(s.index_reservation());
        if parent>=memory{
            blocker=json!({"kind":"memory","minimumMemoryBytes":parent.saturating_add(1)});
            json!({"state":"suspended","complete":false,"blocker":blocker})
        }else{
            let available=memory-parent;
            let request=if let Some(cp)=&s.parallel_checkpoint{json!({"checkpoint":cp,"workGrant":remaining,"memoryBytes":available})}
                else{json!({"initial":s.initial,"goal":s.goal,"operators":s.operators,"plan":plan,"workGrant":remaining,"memoryBytes":available})};
            let result=parallel::execute(&request,cancel)?;s.parallel_checkpoint=Some(result["checkpoint"].clone());
            s.work=s.work.saturating_add(result["progress"]["workThisGrant"].as_u64().unwrap_or(0));
            blocker=result["blocker"].clone();
            crate::cognition::engineering::include_parent_memory(&mut blocker,parent);
            result
        }
    }else{Value::Null};
    let complete=found&&parallelism["complete"]==true;
    let causal_progress=s.agenda.as_ref().map(causal_agenda::Agenda::progress).unwrap_or(Value::Null);
    let causal_gaps=if exhausted{let best=s.nodes.iter().min_by_key(|n|(s.milestones.len().saturating_sub(n.milestone),s.goal.iter().filter(|g|!n.facts.contains(g)||n.facts.contains(&g.opposite())).count(),n.depth));match (s.agenda.as_ref(),best){(Some(a),Some(n))=>a.gaps(n,&s.operators),_=>Value::Null}}else{Value::Null};
    let verification=s.verification.clone().unwrap_or(Value::Null);
    Ok(json!({"state":if complete{"plan_found"}else if exhausted{"unresolved"}else if blocked||parallelism["state"]=="blocked"{"blocked"}else{"suspended"},"complete":complete,"objectiveComplete":false,
        "reason":if complete{"execution-and-observation-required"}else if found{"parallel-decomposition"}else if exhausted{"no-plan-in-current-acquired-transition-model"}else{&why},"plan":plan,"verification":verification,"parallelism":parallelism,
        "progress":{"workThisGrant":s.work-start,"workTotal":s.work,"states":s.nodes.len(),"frontier":s.frontier.len(),"previousWorkReplayed":0,
            "relevantOperators":s.relevant.as_ref().map(BTreeSet::len),"totalOperators":s.operators.len(),"predicateIndexed":true,"causalAgenda":causal_progress,"actualCooperativeBackwardWork":s.backward_work,"backwardPlanIndependentlyForwardReplayed":s.backward_plan_replayed},
        "actualCausalCompetenceGaps":causal_gaps,"actualBackwardAcquisitionAlternatives":s.backward_requirements,"checkpoint":s,"blocker":blocker,"hostAuthorityGranted":false,"missingCompetence":if exhausted{json!(["acquire additional transitions or reconcile the goal and observations"])}else{json!([])}}))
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
    #[test]fn indexed_relevance_preserves_conflict_removal_and_skips_disconnected_states(){
        let goal=a("verified",json!(["revision"]));
        let blocked=goal.opposite();
        let ready=a("ready",json!(["revision"]));
        let clear=Operator{id:"clear-obsolete-evidence".into(),action:json!("reconcile"),preconditions:vec![blocked.clone()],add:vec![],delete:vec![blocked.clone()],sources:vec!["observed/reconcile".into()],constraints:vec![],independently_qualified:false};
        let verify_op=Operator{id:"verify-revision".into(),action:json!("verify"),preconditions:vec![ready.clone()],add:vec![goal.clone()],delete:vec![],sources:vec!["observed/verification".into()],constraints:vec![],independently_qualified:false};
        let mut initial=vec![blocked,ready];
        let mut ops=vec![clear,verify_op];
        for i in 0..40{
            let unrelated=a("unrelated",json!([i]));
            initial.push(unrelated.clone());
            ops.push(Operator{id:format!("unrelated-{i}"),action:json!(i),preconditions:vec![unrelated.clone()],add:vec![],delete:vec![unrelated],sources:vec!["observed/unrelated".into()],constraints:vec![],independently_qualified:false});
        }
        let mut state=PlanState::new(initial.clone(),vec![goal.clone()],ops.clone()).unwrap();
        while !state.complete(){
            state.step().unwrap();
            state=serde_json::from_value(serde_json::to_value(&state).unwrap()).unwrap();
            assert!(state.work<100,"disconnected state expansion or predicate scan");
        }
        let plan=state.plan().unwrap();
        assert_eq!(plan.iter().map(|s|s.operator.as_str()).collect::<Vec<_>>(),vec!["clear-obsolete-evidence","verify-revision"]);
        assert_eq!(verify(&initial,&[goal],&ops,&plan).unwrap()["verified"],true);
        assert!(state.nodes.len()<=3);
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
    #[test]fn action_role_alignment_generalizes_unshared_context_and_rejects_ambiguous_effects(){
        let observed=|id:&str,project:&str,unit:&str,extra:&str|{
            let pending=a("pending_revision",json!([project,unit]));let verified=a("verified_revision",json!([project,unit]));
            let ancillary=a(extra,json!([project]));
            json!({"id":id,"source":format!("observed/{id}"),"action":{"verify":project},"before":[pending,ancillary.clone()],"after":[verified,ancillary]})
        };
        let fit=vec![observed("one","project-a","alpha","network_ready"),observed("two","project-b","beta","local_cache")];
        let held=observed("three","project-c","gamma","review_pending");
        let learned=learn(&json!({"observations":fit,"validation":[held.clone()]})).unwrap();
        assert_eq!(learned["state"],"generalized-and-validated-on-supplied-evidence");
        assert_eq!(learned["alignment"]["unsharedPreconditionOccurrences"],2);assert_eq!(learned["alignment"]["omittedContextProvenIrrelevant"],false);
        assert_eq!(learned["fitReplay"].as_array().unwrap().len(),2);assert_eq!(learned["allMatchingBindingsChecked"],true);
        let mut ambiguous=held;ambiguous["id"]=json!("ambiguous");ambiguous["source"]=json!("held/ambiguity");
        let other=a("pending_revision",json!(["project-c","other"]));ambiguous["before"].as_array_mut().unwrap().push(json!(other));ambiguous["after"].as_array_mut().unwrap().push(json!(other));
        let rejected=learn(&json!({"observations":fit,"validation":[ambiguous]})).unwrap();
        assert_eq!(rejected["state"],"hypothesis-refuted");assert_eq!(rejected["validation"][0]["predictedTransitionMatches"],false);assert_eq!(rejected["hostAuthorityGranted"],false);
    }
    #[test]fn wide_integer_constraint_uses_actual_wp09_numeric_order(){
        let mut op=Operator{id:"wider".into(),action:json!("accept"),preconditions:vec![],add:vec![],delete:vec![],sources:vec!["test/order".into()],constraints:vec![Constraint{relation:"greater".into(),left:json!(18446744073709551615u64),right:json!(18446744073709551614u64)}],independently_qualified:false};
        assert!(constraints_hold(&op,&Bindings::new()).unwrap());op.constraints[0].relation="less".into();assert!(!constraints_hold(&op,&Bindings::new()).unwrap());
    }
}
