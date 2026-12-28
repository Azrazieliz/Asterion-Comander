//! Renewable search and independent replay over direct source facts plus
//! evolving rule closure. Each frontier identity includes the direct state;
//! two identical derived projections can have different future consequences.
use super::*;
use super::super::semantic::{Fact,Rule};
use super::source_projection::{Projection,direct_transition,effects_hold,relevant};

pub(super) const SCHEMA:&str="asterion.control.source-rule-planning-continuation/1";
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Spec{source_initial_facts:Vec<Fact>,rules:Vec<Rule>,conditional:bool,time:Option<i64>,goal:Vec<Atom>,operators:Vec<Operator>,milestones:Vec<Vec<Atom>>,invariants:Vec<Atom>}
impl Spec{
 fn read(q:&Value)->Result<Self,String>{
  let source_initial_facts:Vec<Fact>=decode(&q["sourceInitialFacts"],"exact direct original planning facts")?;
  let rules=decode(q.get("sourceRules").unwrap_or(&json!([])),"original source planning rules")?;
  let conditional=q["sourceConditional"].as_bool().unwrap_or(false);let time=q["sourceTime"].as_i64();
  let (_,goal)=validated_problem(vec![],decode(&q["goal"],"planning goal")?,&decode::<Vec<Operator>>(&q["operators"],"original operators")?,false)?;
  let operators=decode(&q["operators"],"original operators")?;
  let milestones:Vec<Vec<Atom>>=decode(q.get("milestones").unwrap_or(&json!([])),"ordered original goals")?;
  let invariants:Vec<Atom>=decode(q.get("invariants").unwrap_or(&json!([])),"protected original conditions")?;
  let out=Self{source_initial_facts,rules,conditional,time,goal,operators,milestones,invariants};
  out.validate()?;Ok(out)
 }
 fn validate(&self)->Result<(),String>{
  let mut ids=BTreeSet::new();
  for f in &self.source_initial_facts{
   super::super::semantic::reason::validate_fact(f)?;
   if !ids.insert(&f.id)||!f.valid.contains(self.time)||(!self.conditional&&f.epistemic.conditional()){return Err("E_EVIDENCE: direct original source fact scope".into());}
  }
  ids.clear();
  for r in &self.rules{super::super::semantic::validate_rule(r)?;if !ids.insert(&r.id)||(!self.conditional&&r.epistemic.conditional()){return Err("E_EVIDENCE: original source rule scope".into());}}
  validated_problem(vec![],self.goal.clone(),&self.operators,false)?;
  for phase in &self.milestones{if phase.is_empty()||!consistency(phase){return Err("E_GOAL: consistent original ordered milestone".into());}for a in phase{a.validate(true)?;}}
  if !consistency(&self.invariants){return Err("E_GOAL: contradictory protected conditions".into());}for a in &self.invariants{a.validate(true)?;}
  Ok(())
 }
 fn base(&self)->Vec<Atom>{canonical(self.source_initial_facts.iter().map(|f|f.atom.clone()).collect())}
 fn revision(&self)->Result<String,String>{digest("control.source-rule-planning.problem",&json!(self))}
 fn roots(&self)->BTreeSet<String>{self.source_initial_facts.iter().flat_map(|f|f.sources.iter().cloned()).chain(self.rules.iter().flat_map(|r|r.sources.iter().cloned())).collect()}
 fn relevant(&self)->BTreeSet<usize>{let mut a=self.goal.clone();a.extend(self.milestones.iter().flatten().cloned());a.extend(self.invariants.iter().cloned());relevant(&a,&self.operators,&self.rules)}
 fn complete_goal(&self,world:&[Atom],at:usize)->bool{at==self.milestones.len()&&satisfied(world,&self.goal)&&satisfied(world,&self.invariants)}
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct World {direct:Vec<Atom>,projected:Vec<Atom>,milestone:usize,parent:Option<usize>,step:Option<PlanStep>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Effect{from:usize,operator:usize,binding:Bindings,action:Value,remove:Vec<Atom>,add:Vec<Atom>,projection:Projection}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Replay{
 steps:Vec<PlanStep>,at:usize,base:Vec<Atom>,world:Vec<Atom>,milestone:usize,projection:Option<Projection>,
 effect:Option<(Vec<Atom>,Vec<Atom>)>,trace:Vec<Value>,verified:bool,failed:Option<String>,
}
impl Replay{
 fn new(spec:&Spec,steps:Vec<PlanStep>)->Result<Self,String>{let base=spec.base();Ok(Self{steps,at:0,base:base.clone(),world:vec![],milestone:0,projection:Some(Projection::new(base,spec.rules.clone())?),effect:None,trace:vec![],verified:false,failed:None})}
 fn advance(&mut self,spec:&Spec,work:u64,memory:u64,cancel:&AtomicBool)->Result<u64,String>{
  if self.verified||self.failed.is_some()||work==0{return Ok(0);}
  if let Some(p)=self.projection.as_mut(){
   let before=p.work;let result=p.advance(work,memory,cancel)?;let used=p.work-before;
   let Some(projected)=result else{return Ok(used);};
   if let Some((remove,add))=&self.effect{if !effects_hold(&projected,remove,add)||self.steps[self.at-1].after!=state_key(&projected)?{self.failed=Some("projected effect or state digest differs".into());return Ok(used.max(1));}}
   if !satisfied(&projected,&spec.invariants){self.failed=Some("protected condition lost".into());return Ok(used.max(1));}
   self.base=p.base.clone();self.world=projected;self.milestone=advance_milestones(&self.world,&spec.milestones,self.milestone);
   self.trace.push(json!({"step":self.at,"directState":state_key(&self.base)?,"projectedState":state_key(&self.world)?,"attainedMilestones":self.milestone}));
   self.projection=None;self.effect=None;
   return Ok(used.max(1));
  }
  if self.at==self.steps.len(){if spec.complete_goal(&self.world,self.milestone){self.verified=true;}else{self.failed=Some("complete original goal not established".into());}return Ok(1);}
  let p=&self.steps[self.at];let Some(op)=spec.operators.iter().find(|o|o.id==p.operator)else{self.failed=Some("missing original operator".into());return Ok(1);};
  if state_key(&self.world)?!=p.before||op.sources!=p.sources{self.failed=Some("original transition pre-state or source digest differs".into());return Ok(1);}
  let Some((base,action,remove,add))=direct_transition(&self.base,&self.world,op,&p.bindings)?else{self.failed=Some("original transition not applicable".into());return Ok(1);};
  if action!=p.action{self.failed=Some("original action binding differs".into());return Ok(1);}
  self.at+=1;self.effect=Some((remove,add));self.projection=Some(Projection::new(base,spec.rules.clone())?);Ok(1)
 }
 fn receipt(&self,spec:&Spec)->Value{
  if !self.verified{return Value::Null;}
  json!({"verified":true,"steps":self.steps.len(),"predictedFinalState":self.world,"sourceRuleProjection":true,
   "actualDirectAndDerivedProjectedStateReplay":true,"actualOriginalPlanningProblemRevision":spec.revision().ok(),
   "actualOriginalSourceRules":spec.rules.iter().map(|r|&r.id).collect::<Vec<_>>(),"sourceRoots":spec.roots(),
   "actualProjectedStateTrace":self.trace,"orderedMilestonesVerified":self.milestone,"protectedInvariantsVerified":spec.invariants.len(),
   "conditional":spec.conditional,"objectiveComplete":false,"executionObserved":false,"hostAuthorityGranted":false,
   "scope":"independent replay from exact original direct evidence, transitions and modeled rule closure"})
 }
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct State{
 schema:String,revision:String,spec:Spec,initial:Vec<Atom>,root:Option<Projection>,nodes:Vec<World>,frontier:VecDeque<usize>,visited:BTreeMap<String,usize>,
 expansion:Option<Expansion>,effect:Option<Effect>,found:Option<usize>,work:u64,verify_only:bool,replay:Option<Replay>,invalid_initial:bool,
 #[serde(skip)] index:Option<binding_agenda::MatchIndex>,#[serde(skip)] relevant:Option<BTreeSet<usize>>,
}
fn node_key(base:&[Atom],milestone:usize)->Result<String,String>{digest("control.source-rule-planning.world",&json!([base,milestone]))}
impl State{
 fn new(spec:Spec,verify:Option<Vec<PlanStep>>)->Result<Self,String>{
  let revision=spec.revision()?;let replay=verify.map(|p|Replay::new(&spec,p)).transpose()?;let verify_only=replay.is_some();
  let root=if verify_only{None}else{Some(Projection::new(spec.base(),spec.rules.clone())?)};
  Ok(Self{schema:SCHEMA.into(),revision,spec,initial:vec![],root,nodes:vec![],frontier:VecDeque::new(),visited:BTreeMap::new(),
   expansion:None,effect:None,found:None,work:0,verify_only,replay,invalid_initial:false,index:None,relevant:None})
 }
 fn validate(&self,q:&Value)->Result<(),String>{
  if self.schema!=SCHEMA||self.revision!=self.spec.revision()?{return Err("E_REVISION: original projected planning problem".into());}
  self.spec.validate()?;
  if q.get("sourceInitialFacts").is_some()&&Spec::read(q)?.revision()?!=self.revision{return Err("E_REVISION: exact living source planning inputs changed".into());}
  if self.frontier.iter().any(|i|*i>=self.nodes.len())||self.found.is_some_and(|i|i>=self.nodes.len())||
    self.nodes.iter().enumerate().any(|(i,n)|n.parent.is_some_and(|p|p>=i)||n.milestone>self.spec.milestones.len()||!satisfied(&n.projected,&self.spec.invariants)){
   return Err("E_CONTINUATION: projected state ancestry".into());
  }
  if let Some(p)=&self.root{p.validate(&self.spec.rules)?;}
  if let Some(e)=&self.effect{if e.from>=self.nodes.len()||e.operator>=self.spec.operators.len(){return Err("E_CONTINUATION: pending projected transition".into());}e.projection.validate(&self.spec.rules)?;}
  if let Some(e)=&self.expansion{if e.node>=self.nodes.len()||e.operator>=self.spec.operators.len(){return Err("E_CONTINUATION: projected binding cursor".into());}
   let arity=self.spec.operators[e.operator].preconditions.len();
   if e.stack.iter().any(|f|f.premise>arity||f.remaining.as_ref().is_none_or(|v|v.len()+f.premise!=arity||v.iter().any(|i|*i>=arity)||f.selected.is_some_and(|i|!v.contains(&i)))){return Err("E_CONTINUATION: projected binding frame".into());}
  }
  if let Some(r)=&self.replay{if r.at>r.steps.len(){return Err("E_CONTINUATION: projected independent replay cursor".into());}if let Some(p)=&r.projection{p.validate(&self.spec.rules)?;}}
  Ok(())
 }
 fn plan(&self)->Result<Vec<PlanStep>,String>{
  if self.verify_only{return Ok(self.replay.as_ref().map(|r|r.steps.clone()).unwrap_or_default());}
  let Some(mut i)=self.found else{return Ok(vec![]);};let mut out=vec![];
  loop{let n=self.nodes.get(i).ok_or("E_CONTINUATION: plan ancestry")?;if let Some(p)=&n.step{out.push(p.clone());}let Some(parent)=n.parent else{break;};if parent>=i{return Err("E_CONTINUATION: projection ancestry cycle".into());}i=parent;}
  out.reverse();Ok(out)
 }
 fn exhausted(&self)->bool{!self.verify_only&&self.root.is_none()&&self.effect.is_none()&&self.expansion.is_none()&&self.frontier.is_empty()&&self.found.is_none()}
 fn done(&self)->bool{self.invalid_initial||self.exhausted()||self.replay.as_ref().is_some_and(|r|r.verified||r.failed.is_some())}
 fn advance(&mut self,work:u64,memory:u64,cancel:&AtomicBool)->Result<u64,String>{
  if self.done()||work==0{return Ok(0);}
  if let Some(replay)=self.replay.as_mut(){return replay.advance(&self.spec,work,memory,cancel);}
  if let Some(root)=self.root.as_mut(){
   let before=root.work;let projected=root.advance(work,memory,cancel)?;let used=root.work-before;
   let Some(world)=projected else{return Ok(used);};
   let base=root.base.clone();self.initial=world.clone();self.root=None;
   if !satisfied(&world,&self.spec.invariants){self.invalid_initial=true;return Ok(used.max(1));}
   let milestone=advance_milestones(&world,&self.spec.milestones,0);
   self.visited.insert(node_key(&base,milestone)?,0);self.frontier.push_back(0);self.nodes.push(World{direct:base,projected:world,milestone,parent:None,step:None});return Ok(used.max(1));
  }
  if let Some(effect)=self.effect.as_mut(){
   let before=effect.projection.work;let projected=effect.projection.advance(work,memory,cancel)?;let used=effect.projection.work-before;
   let Some(world)=projected else{return Ok(used);};
   let e=self.effect.take().unwrap();let prior=&self.nodes[e.from];let op=&self.spec.operators[e.operator];
   if effects_hold(&world,&e.remove,&e.add)&&satisfied(&world,&self.spec.invariants){
    let milestone=advance_milestones(&world,&self.spec.milestones,prior.milestone);let key=node_key(&e.projection.base,milestone)?;
    if !self.visited.contains_key(&key){let step=PlanStep{operator:op.id.clone(),action:e.action,bindings:e.binding,sources:op.sources.clone(),before:state_key(&prior.projected)?,after:state_key(&world)?};
     let i=self.nodes.len();self.nodes.push(World{direct:e.projection.base,projected:world,milestone,parent:Some(e.from),step:Some(step)});self.frontier.push_back(i);self.visited.insert(key,i);}
   }
   return Ok(used.max(1));
  }
  if self.relevant.is_none(){self.relevant=Some(self.spec.relevant());}
  let relevant=self.relevant.as_ref().unwrap();
  if let Some(mut ex)=self.expansion.take(){
   let op=&self.spec.operators[ex.operator];let world=&self.nodes[ex.node].projected;
   if let Some(mut f)=ex.stack.pop(){
    if f.premise==op.preconditions.len(){
     if let Some((base,action,remove,add))=direct_transition(&self.nodes[ex.node].direct,world,op,&f.bindings)?{
      self.effect=Some(Effect{from:ex.node,operator:ex.operator,binding:f.bindings,action,remove,add,projection:Projection::new(base,self.spec.rules.clone())?});
     }
    }else{
     if self.index.as_ref().is_none_or(|i|i.node!=ex.node){self.index=Some(binding_agenda::MatchIndex::build(ex.node,world,true));}
     let idx=self.index.as_ref().unwrap();
     let remaining=f.remaining.as_ref().ok_or("E_CONTINUATION: projected premise choices")?;
     let next=if let Some(i)=f.selected{Some(i)}else{idx.choose(op,remaining,&f.bindings,world)?};
     if let Some(at)=next{
      f.selected=Some(at);
      if let Some(i)=idx.next(op,at,&f.bindings,f.candidate,world)?{
       f.candidate=i+1;ex.stack.push(f.clone());let mut b=f.bindings;
       if unify_atom(&op.preconditions[at],&world[i],&mut b)?{
        let mut remaining=f.remaining.unwrap();remaining.retain(|i|*i!=at);
        ex.stack.push(MatchFrame{premise:f.premise+1,candidate:0,bindings:b,remaining:Some(remaining),selected:None});
       }
      }
     }
    }
    self.expansion=Some(ex);return Ok(1);
   }
   if let Some(&next)=relevant.range(ex.operator+1..).next(){ex.operator=next;ex.stack.push(MatchFrame::start(self.spec.operators[next].preconditions.len(),true));self.expansion=Some(ex);}else{self.index=None;}
   return Ok(1);
  }
  if let Some(i)=self.frontier.pop_front(){
   let node=&self.nodes[i];if self.spec.complete_goal(&node.projected,node.milestone){self.found=Some(i);self.replay=Some(Replay::new(&self.spec,self.plan()?)?);}
   else if let Some(&operator)=relevant.iter().next(){self.expansion=Some(Expansion{node:i,operator,stack:vec![MatchFrame::start(self.spec.operators[operator].preconditions.len(),true)]});}
   return Ok(1);
  }
  Ok(0)
 }
}
pub(super) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let mut s=if let Some(cp)=q.get("checkpoint"){
  let mut state:State=decode(cp,"source-rule planning continuation")?;state.validate(q)?;
  if state.verify_only!=(q["operation"]=="cognition.plan.verify"){return Err("E_REVISION: original projected planning operation changed".into());}
  // A finished imported proof is not an authority token. Rebuild the local
  // independent replay if the caller asks to reuse a completed cursor.
  if state.replay.as_ref().is_some_and(|r|r.verified){let plan=state.plan()?;state.replay=Some(Replay::new(&state.spec,plan)?);}
  state
 }else{State::new(Spec::read(q)?,if q["operation"]=="cognition.plan.verify"{Some(decode(&q["plan"],"independent modeled plan")?)}else{None})?};
 let grant=q.get("workGrant").map_or(Ok(10000),|v|v.as_u64().ok_or("E_TYPE: planning workGrant"))?;
 let memory=q.get("memoryBytes").map_or(Ok(64u64<<20),|v|v.as_u64().filter(|n|*n>0).ok_or("E_TYPE: planning memoryBytes"))?;
 let start=s.work;let mut blocker=Value::Null;
 // Measure admitted parent state once per renewable grant, then charge
 // actual retained growth as worlds and replay receipts are appended. The
 // active projection maintains its own numerical/source closure accounting.
 let mut resident=serde_json::to_vec(&s).map_err(|e|e.to_string())?.len()as u64*8;
 while !s.done()&&s.work-start<grant&&!cancel.load(Ordering::Acquire){
  let extent=resident.saturating_add(s.index.as_ref().map(binding_agenda::MatchIndex::reserve).unwrap_or(0));
  if extent>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":extent.saturating_add(1)});break;}
  let nodes=s.nodes.len();let stack=s.expansion.as_ref().map_or(0,|e|e.stack.len());
  let replay_at=s.replay.as_ref().map_or(0,|r|r.trace.len());
  let used=s.advance(grant-(s.work-start),memory.saturating_sub(extent),cancel)?;
  s.work=s.work.saturating_add(used);
  if s.nodes.len()>nodes{resident=resident.saturating_add(serde_json::to_vec(s.nodes.last().unwrap()).map_err(|e|e.to_string())?.len()as u64*16+1024);}
  if s.expansion.as_ref().map_or(0,|e|e.stack.len())>stack{if let Some(frame)=s.expansion.as_ref().and_then(|e|e.stack.last()){resident=resident.saturating_add(serde_json::to_vec(frame).map_err(|e|e.to_string())?.len()as u64*8+128);}}
  if let Some(r)=&s.replay{if r.trace.len()>replay_at{resident=resident.saturating_add(serde_json::to_vec(r.trace.last().unwrap()).map_err(|e|e.to_string())?.len()as u64*8+128);}}
  if used==0&&!s.done(){blocker=json!({"kind":"source-closure-resource","minimumMemoryBytes":memory.saturating_add(memory/2)});break;}
 }
 let verified=s.replay.as_ref().is_some_and(|r|r.verified);
 let replay_failed=s.replay.as_ref().and_then(|r|r.failed.as_ref()).cloned();
 let exhausted=s.exhausted()||s.invalid_initial;let complete=verified||exhausted||replay_failed.is_some();
 let plan=s.plan()?;let proof=s.replay.as_ref().map(|r|r.receipt(&s.spec)).unwrap_or(Value::Null);
 let best=s.nodes.iter().min_by_key(|n|(s.spec.milestones.len()-n.milestone,s.spec.goal.iter().filter(|a|!satisfied(&n.projected,std::slice::from_ref(*a))).count()));
 let (gap,alternatives)=if exhausted{
  let present=best.map(|w|w.projected.as_slice()).unwrap_or(&s.initial);let mut rows=vec![];let mut alternatives=vec![];
  let mut wanted=s.spec.milestones.get(best.map_or(0,|w|w.milestone)).cloned().unwrap_or_default();wanted.extend(s.spec.goal.iter().cloned());
  if s.invalid_initial{wanted.extend(s.spec.invariants.iter().cloned());}
  for target in canonical(wanted){if satisfied(present,std::slice::from_ref(&target)){continue;}
   let mut producers=vec![];
   let source_candidates=s.spec.operators.iter().flat_map(|op|op.add.iter().map(move|a|(op.id.clone(),a,&op.preconditions,&op.sources,op.independently_qualified,true)))
      .chain(s.spec.rules.iter().map(|r|(format!("source-rule:{}",r.id),&r.conclusion,&r.premises,&r.sources,!r.epistemic.conditional(),false)));
   for(id,effect,requirements,roots,qualified,transition)in source_candidates{
    let mut b=Bindings::new();if !unify_atom(effect,&target,&mut b).unwrap_or(false){continue;}
    let needs=requirements.iter().filter_map(|a|substitute_atom(a,&b).ok()).filter(|a|!satisfied(present,std::slice::from_ref(a))).map(|a|{
     let state=if a.validate(true).is_err(){"binding-unresolved"}else if present.contains(&a.opposite()){"opposite-present"}else{"not-established"};
     json!({"atom":a,"state":state})
    }).collect::<Vec<_>>();
    let action=if transition{vec![json!({"operator":id,"sources":roots})]}else{vec![]};
    let missing=needs.iter().filter_map(|n|{let a:Atom=decode(&n["atom"],"source requirement").ok()?;a.validate(true).ok()?;Some(json!({"atom":a,"kind":if n["state"]=="opposite-present"{"state-change-or-reconciliation"}else{"observe-precondition"}}))}).collect::<Vec<_>>();
    if !missing.is_empty(){alternatives.push(json!({"requirements":missing,"originalActions":action,"actions":action,"evidenceRequired":true,"hypothesesAreFacts":false,"hostAuthorityGranted":false,"actualProducerSourceRoots":roots,"actualLocalMissingSourcePrerequisitesNotCompleteRegression":true}));}
    producers.push(json!({"operator":id,"originalSources":roots,"operatorIndependentlyQualified":qualified,"remainingPrerequisites":needs,"sourceRuleNotExecutableAction":!transition}));
   }
   if producers.is_empty(){alternatives.push(json!({"requirements":[{"atom":target,"kind":"acquire-transition-or-observation"}],"actions":[],"originalActions":[],"evidenceRequired":true,"hypothesesAreFacts":false,"hostAuthorityGranted":false}));}
   rows.push(json!({"unfulfilledObjective":target,"candidateProducers":producers,"missingAcquiredProducer":producers.is_empty(),"negativeWorldClaim":false,"sourceBounded":true}));
  }
  (json!({"actualUnfulfilledObjectiveGaps":rows,"actualProtectedConditionsUnestablished":s.invalid_initial,"actualClosestModeledWorld":best.map(|w|&w.projected),"stateIsHypotheticalSearchState":true,"authorityGranted":false,"additionalCompetenceOrObservationRequired":true,"hypothesesAreFacts":false}),alternatives)
 }else{(Value::Null,vec![])};
 Ok(json!({"state":if verified{if s.verify_only{"verified"}else{"plan_found"}}else if exhausted{"unresolved"}else if replay_failed.is_some(){"blocked"}else{"suspended"},
  "complete":complete,"verified":verified,"objectiveComplete":false,"hostAuthorityGranted":false,"reason":if verified{"execution-and-observation-required"}else if exhausted{"no-plan-in-current-source-rule-projection"}else if replay_failed.is_some(){"independent-source-transition-replay-failed"}else{"renewable-projected-search"},
  "plan":plan,"verification":proof,"parallelism":if verified{json!({"state":"source-rule-dependent-order-retained","complete":true,"parallelizationQualified":false})}else{Value::Null},
  "progress":{"workThisGrant":s.work-start,"workTotal":s.work,"states":s.nodes.len(),"frontier":s.frontier.len(),"previousWorkReplayed":0,"actualDirectAndDerivedProjectedPlanning":true},
  "actualCausalCompetenceGaps":gap,"actualBackwardAcquisitionAlternatives":alternatives,"actualProjectionReplayFailure":replay_failed,"checkpoint":s,"blocker":blocker,
  "missingCompetence":if exhausted{json!(["acquire an evidenced transition or validate a missing source rule premise"])}else{json!([])}}))
}
