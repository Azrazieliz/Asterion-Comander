//! Shared projected source-rule semantics for deliberation and renewable planning.
//! Native inference executes only in a local modeled state. Original source
//! authority remains bound to the caller's exact facts and rules, never the prediction.
use super::*;
use super::super::semantic::{Fact,Rule,Epistemic,Interval,ReasonState};

#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Projection {
    pub(super) base:Vec<Atom>,
    state:ReasonState,
    accepted:BTreeSet<usize>,
    cursor:usize,
    sweep_start:usize,
    output:Vec<Atom>,
    completed:bool,
    pub(super) work:u64,
    #[serde(skip)] opposed:Option<BTreeSet<String>>,
}
impl Projection{
    pub(super) fn new(base:Vec<Atom>,rules:Vec<Rule>)->Result<Self,String>{
        let base=canonical(base);
        let facts=base.iter().enumerate().map(|(i,a)|Fact{id:format!("local-projected-fact:{i}"),atom:a.clone(),epistemic:Epistemic::Observed,
            sources:vec!["local-conditional-projection".into()],valid:Interval::default()}).collect::<Vec<_>>();
        let state=ReasonState::new(facts,rules)?;
        Ok(Self{base,state,accepted:BTreeSet::new(),cursor:0,sweep_start:0,output:vec![],completed:false,work:0,opposed:None})
    }
    pub(super) fn validate(&self,rules:&[Rule])->Result<(),String>{
        if self.state.rules.as_slice()!=rules||self.state.bases.len()!=self.base.len()||self.state.bases.iter().zip(&self.base).any(|(f,a)|&f.atom!=a)||
            self.cursor>self.state.beliefs.len()||self.accepted.iter().any(|i|*i>=self.state.beliefs.len())||self.sweep_start>self.accepted.len(){
            return Err("E_REVISION: local source projection continuation".into());
        }
        self.state.validate_resume()?;
        // Imported proof cursors cannot invent already accepted facts.
        let keys=self.state.beliefs.iter().flatten().map(|b|b.atom.key()).collect::<BTreeSet<_>>();
        for i in &self.accepted{
            let Some(b)=self.state.beliefs[*i].as_ref()else{return Err("E_PROOF: absent projected witness".into());};
            if keys.contains(&b.atom.opposite().key())||b.parents.iter().any(|p|!self.accepted.contains(p)||p>=i){return Err("E_PROOF: unsupported projected ancestry".into());}
        }
        let expected=canonical(self.accepted.iter().filter_map(|i|self.state.beliefs[*i].as_ref().map(|b|b.atom.clone())).collect());
        if canonical(self.output.clone())!=expected{return Err("E_PROOF: projection output cursor".into());}
        Ok(())
    }
    pub(super) fn advance(&mut self,grant:u64,memory:u64,cancel:&AtomicBool)->Result<Option<Vec<Atom>>,String>{
        let start=self.work;
        if self.completed{return Ok(Some(canonical(self.output.clone())));}
        if !self.state.complete(){
            let result=self.state.advance_native(grant,memory,&[],cancel)?;
            self.work=self.work.saturating_add(result["progress"]["workThisGrant"].as_u64().unwrap_or(0));
            if result["state"]=="blocked"{return Err(result["suspensionReason"].as_str().unwrap_or("E_PROOF: source projection closure").to_owned());}
            if result["complete"]!=true{return Ok(None);}
        }
        if self.opposed.is_none(){self.opposed=Some(self.state.beliefs.iter().flatten().map(|b|b.atom.key()).collect());}
        let opposed=self.opposed.as_ref().unwrap();
        let projected_bytes=opposed.iter().map(|s|s.len()as u64+64).sum::<u64>().saturating_add(self.accepted.len()as u64*40);
        let initial=serde_json::to_vec(&self.state).map_err(|e|e.to_string())?.len()as u64*8;
        if initial.saturating_add(projected_bytes)>memory{return Ok(None);}
        while self.work-start<grant&&!cancel.load(Ordering::Acquire){
            if self.cursor==self.state.beliefs.len(){
                if self.accepted.len()==self.sweep_start{self.completed=true;return Ok(Some(canonical(self.output.clone())));}
                self.cursor=0;self.sweep_start=self.accepted.len();
            }
            if self.state.beliefs.is_empty(){self.completed=true;return Ok(Some(vec![]));}
            let i=self.cursor;self.cursor+=1;self.work=self.work.saturating_add(1);
            if self.accepted.contains(&i){continue;}
            let Some(b)=self.state.beliefs[i].as_ref()else{continue;};
            if opposed.contains(&b.atom.opposite().key())||b.parents.iter().any(|p|!self.accepted.contains(p)){continue;}
            self.accepted.insert(i);self.output.push(b.atom.clone());
        }
        Ok(None)
    }
}
/// Apply only direct effects after validating the exact original precondition,
/// constraints and action. The rule closure then must substantiate the effects.
pub(super) fn direct_transition(base:&[Atom],world:&[Atom],op:&Operator,b:&Bindings)->Result<Option<(Vec<Atom>,Value,Vec<Atom>,Vec<Atom>)>,String>{
    let guard=Operator{add:vec![],delete:vec![],..op.clone()};
    let Some((_,action))=apply_operator(world,&guard,b)?else{return Ok(None);};
    let remove=op.delete.iter().map(|a|substitute_atom(a,b)).collect::<Result<Vec<_>,_>>()?;
    let add=op.add.iter().map(|a|substitute_atom(a,b)).collect::<Result<Vec<_>,_>>()?;
    for a in remove.iter().chain(&add){a.validate(true)?;}
    let mut next=base.iter().filter(|a|!remove.contains(a)).cloned().collect::<Vec<_>>();next.extend(add.iter().cloned());
    Ok(Some((canonical(next),action,remove,add)))
}
pub(super) fn effects_hold(world:&[Atom],remove:&[Atom],add:&[Atom])->bool{
    add.iter().all(|a|satisfied(world,std::slice::from_ref(a)))&&remove.iter().all(|a|add.contains(a)||!world.contains(a))
}
pub(super) fn relevant(goal:&[Atom],ops:&[Operator],rules:&[Rule])->BTreeSet<usize>{
    let mut needed=goal.iter().map(relation_key).collect::<BTreeSet<_>>();
    let mut selected=BTreeSet::new();
    loop{
        let before=(needed.len(),selected.len());
        for r in rules{if needed.contains(&relation_key(&r.conclusion)){needed.extend(r.premises.iter().map(relation_key));}}
        for(i,op)in ops.iter().enumerate(){
            if op.add.iter().chain(&op.delete).any(|a|needed.contains(&relation_key(a)))&&selected.insert(i){
                needed.extend(op.preconditions.iter().chain(&op.add).chain(&op.delete).map(relation_key));
            }
        }
        if before==(needed.len(),selected.len()){break;}
    }
    selected
}
