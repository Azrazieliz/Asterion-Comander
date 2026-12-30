//! Projected planning worlds distinguish direct transition state from rule-derived
//! knowledge. Changes invalidate derivations; recompute from exact source rules
//! after every modeled transition, never promote a prediction to live Knowledge.
use super::*;

pub(super) struct SourceWorld {
    pub(super) base: Vec<Atom>,
    rules: Vec<Rule>,
    sources: BTreeSet<String>,
}
impl SourceWorld {
    pub(super) fn acquire(s:&Interaction)->Result<Self,String>{
        let mut sources=BTreeSet::new();
        let mut base=Vec::new();
        for f in &s.knowledge.bases{
            if f.epistemic.conditional()||!f.valid.contains(s.time)||f.sources.is_empty(){continue;}
            f.atom.validate(true)?;base.push(f.atom.clone());sources.extend(f.sources.iter().cloned());
        }
        let rules=s.knowledge.rules.iter().filter(|r|!r.epistemic.conditional()&&!r.sources.is_empty()).cloned().collect::<Vec<_>>();
        for r in &rules{sources.extend(r.sources.iter().cloned());}
        Ok(Self{base:canon(base),rules,sources})
    }
    pub(super) fn rule_roots(&self)->&BTreeSet<String>{&self.sources}
    pub(super) fn dependencies(&self)->impl Iterator<Item=&Atom>{self.rules.iter().flat_map(|r|r.premises.iter().chain(std::iter::once(&r.conclusion)))}
    pub(super) fn has_rules(&self)->bool{!self.rules.is_empty()}
    pub(super) fn relevant(&self,targets:&[Target],ops:&[planning::Operator])->Vec<usize>{
        let mut needed=targets.iter().map(|t|(t.atom.predicate.clone(),t.atom.arguments.len())).collect::<BTreeSet<_>>();
        let mut selected=BTreeSet::new();
        loop{
            let before=(needed.len(),selected.len());
            for r in &self.rules{
                if needed.contains(&(r.conclusion.predicate.clone(),r.conclusion.arguments.len())){
                    needed.extend(r.premises.iter().map(|a|(a.predicate.clone(),a.arguments.len())));
                }
            }
            for(i,op)in ops.iter().enumerate(){
                if op.add.iter().chain(&op.delete).any(|a|needed.contains(&(a.predicate.clone(),a.arguments.len())))&&selected.insert(i){
                    needed.extend(op.preconditions.iter().chain(&op.add).chain(&op.delete).map(|a|(a.predicate.clone(),a.arguments.len())));
                }
            }
            if before==(needed.len(),selected.len()){break;}
        }
        selected.into_iter().collect()
    }
    /// A signed fact has a usable proof only when neither it nor any of its
    /// proof dependencies has contradictory source evidence. Multiple alternative
    /// derivations can support a fact; a contradicted derivation need not destroy
    /// an independent clean one. Conditional synthetic states stay local.
    pub(super) fn closure(&self,base:&[Atom],limits:&mut Limits<'_>,memory:u64)->Result<Option<Vec<Atom>>,String>{
        if self.rules.is_empty(){
            let keys=base.iter().map(Atom::key).collect::<BTreeSet<_>>();
            return Ok(Some(canon(base.iter().filter(|a|!keys.contains(&a.opposite().key())).cloned().collect())));
        }
        let cost=(base.len()+self.rules.len()) as u64;
        if limits.left<cost||limits.cancel.load(Ordering::Acquire){limits.omitted+=1;return Ok(None);}
        limits.left-=cost;
        let (world,used)=planning::project_source_world(base,&self.rules,limits.left,memory,limits.cancel)?;
        limits.left=limits.left.saturating_sub(used);
        if world.is_none(){limits.omitted+=1;}
        Ok(world)
    }
    pub(super) fn transition(&self,base:&[Atom],world:&[Atom],op:&planning::Operator,b:&Bindings,limits:&mut Limits<'_>,memory:u64)->Result<Option<(Vec<Atom>,Vec<Atom>,Value)>,String>{
        // Use the ordinary exact precondition/constraint/action evaluator.
        let Some((next,action,remove,add))=planning::direct_source_effects(base,world,op,b)?else{return Ok(None);};
        let Some(derived)=self.closure(&next,limits,memory)?else{return Ok(None);};
        if !planning::source_effects_hold(&derived,&remove,&add){return Ok(None);}
        Ok(Some((next,derived,action)))
    }
    pub(super) fn verify(&self,initial:&[Atom],goals:&[Atom],ops:&[planning::Operator],steps:&[planning::PlanStep],milestones:&[Vec<Atom>],invariants:&[Atom],limits:&mut Limits<'_>,memory:u64)->Result<Option<Value>,String>{
        let mut base=self.base.clone();let Some(mut world)=self.closure(&base,limits,memory)?else{return Ok(None);};
        if world!=initial||!invariants.iter().all(|a|satisfied(&world,a)){return Ok(None);}
        let mut at=advance_chain(&world,milestones,0);
        let mut trace=vec![json!({"state":state_key(&world)?,"baseState":state_key(&base)?,"milestones":at})];
        for p in steps{
            if !limits.spend(){return Ok(None);}
            let Some(op)=ops.iter().find(|o|o.id==p.operator)else{return Ok(None);};
            if state_key(&world)?!=p.before||op.sources!=p.sources{return Ok(None);}
            let Some((next,derived,action))=self.transition(&base,&world,op,&p.bindings,limits,memory)?else{return Ok(None);};
            if state_key(&derived)?!=p.after||action!=p.action||!invariants.iter().all(|a|satisfied(&derived,a)){return Ok(None);}
            at=advance_chain(&derived,milestones,at);base=next;world=derived;
            trace.push(json!({"state":state_key(&world)?,"baseState":state_key(&base)?,"milestones":at}));
        }
        if at!=milestones.len()||!goals.iter().all(|a|satisfied(&world,a)){return Ok(None);}
        Ok(Some(json!({"verified":true,"steps":steps.len(),"predictedFinalState":world,
            "actualDirectAndDerivedProjectedStateReplay":true,"actualOriginalSourceRuleIds":self.rules.iter().map(|r|&r.id).collect::<Vec<_>>(),
            "actualSourceRoots":self.sources,"projectedSourceClosureTrace":trace,"orderedMilestonesVerified":at,
            "protectedInvariantsVerified":invariants.len(),"objectiveComplete":false,"executionObserved":false,
            "scope":"independent replay of local modeled transitions and source rule closure; not actual execution"})))
    }
}
