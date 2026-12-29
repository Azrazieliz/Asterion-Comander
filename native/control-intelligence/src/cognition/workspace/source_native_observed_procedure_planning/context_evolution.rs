//! Learn an executable partition of conflicting observed transitions from their
//! independently measured PRE-event context. Missing measurements are unknown,
//! never a negative class. Holdout cohorts are frozen before fitting and cannot
//! become later training observations (including source aliases).
use super::*;

#[derive(Clone,Serialize,Deserialize)]
pub(super) struct Observation { pub(super) atom:Atom, refs:Vec<Value>, witness:Value }

// Context comes only from the actual earlier coordinate scope, not from the
// later outcome or from a hypothesized invariant selected using that outcome.
pub(super) struct GeometryIndex<'a>{by_first:BTreeMap<&'a str,Vec<(&'a str,&'a Value)>>}
impl<'a> GeometryIndex<'a>{
    pub(super) fn new(scene:&'a Value)->Self{
        let mut by_first=BTreeMap::<&str,Vec<(&str,&Value)>>::new();
        for(id,r)in scene["relations"].as_object().into_iter().flatten(){
            if matches!(r["status"].as_str(),Some("measured"|"derived")){if let Some(a)=r["from"].as_str(){by_first.entry(a).or_default().push((id,r));}}
        }
        Self{by_first}
    }
}
fn relation_atom(r:&Value,early:&BTreeMap<String,usize>)->Option<Atom>{
    if !matches!(r["status"].as_str(),Some("measured"|"derived")){return None;}
    let(x,y)=(early.get(r["from"].as_str()?)?,early.get(r["to"].as_str()?)?);
    if x==y{return None;}
    let predicate=match r["relation"].as_str(){Some("leftOf")=>"left_of",Some("above")=>"above",Some("contains")=>"contains",Some("overlaps")=>"overlaps",Some("disjoint")=>"disjoint",_=>return None};
    let mut a=atom(predicate,vec![variable_slot(*x),variable_slot(*y)]);
    if matches!(predicate,"overlaps"|"disjoint")&&x>y{a.arguments.swap(0,1);}Some(a)
}
pub(super) fn observe(index:&GeometryIndex<'_>,scene:&Value,early:&BTreeMap<String,usize>,pre:&[Atom],live:&Live,docs:&Docs,remaining:&mut u64,c:&AtomicBool)->Result<Vec<Observation>,String>{
    let Some(scope)=early.keys().next().map(|id|&scene["occurrences"][id]["scope"])else{return Ok(vec![]);};
    if scope.is_null()||early.keys().any(|id|&scene["occurrences"][id]["scope"]!=scope){return Ok(vec![]);}
    let families=pre.iter().filter_map(template_family).collect::<BTreeSet<_>>();
    let mut measurements=BTreeMap::<String,Observation>::new();let mut contested=BTreeSet::new();
    for &(id,r) in early.keys().flat_map(|id|index.by_first.get(id.as_str()).into_iter().flatten()){
        stop(c)?;if *remaining==0{return Ok(vec![]);}*remaining-=1;
        let(Some(a),Some(b))=(r["from"].as_str(),r["to"].as_str())else{continue;};
        let Some(atom)=relation_atom(r,early)else{continue;};
        let Some(key)=template_family(&atom)else{continue;};
        if families.contains(&key)||contested.contains(&key){continue;}
        let Some(refs)=exact_refs(&r["sourceFacts"],live,docs)else{continue;};
        if measurements.get(&key).is_some_and(|o|o.atom!=atom){measurements.remove(&key);contested.insert(key);continue;}
        measurements.entry(key).or_insert(Observation{atom,refs,witness:json!({"actualEarlierSourceRelationId":id,"actualEarlierSourceRelation":r,"actualEarlierScope":scope,"actualEarlierRoleOccurrences":[a,b]})});
    }
    Ok(measurements.into_values().collect())
}
pub(super) fn references(v:&[Observation])->impl Iterator<Item=&Value>{v.iter().flat_map(|x|x.refs.iter())}
pub(super) fn valid(v:&[Observation],e:&Example,live:&Live,docs:&Docs)->bool{
    if v.is_empty(){return true;}
    let Some((action,roles))=action_roles(&e.witness["actualOriginalSourceAttributedActionAndEffectAccount"]["actualMappedSourceCauseEvent"])else{return false;};
    if action!=e.operator.action{return false;}
    let Some(early)=roles.iter().map(|(role,id)|e.operator.action_slots.get(role).map(|i|(id.clone(),*i))).collect::<Option<BTreeMap<_,_>>>()else{return false;};
    let mut seen=BTreeSet::new();let pre=e.operator.pre.iter().filter_map(template_family).collect::<BTreeSet<_>>();
    v.iter().all(|o|{
        let Some(k)=template_family(&o.atom)else{return false;};
        let r=&o.witness["actualEarlierSourceRelation"];
        !pre.contains(&k)&&seen.insert(k)&&!o.refs.is_empty()&&o.refs.iter().all(|r|e.refs.contains(r)&&reference_valid(live,r,docs))
            &&relation_atom(r,&early).as_ref()==Some(&o.atom)&&r["sourceFacts"]==json!(o.refs)
            &&o.witness["actualEarlierRoleOccurrences"]==json!([r["from"],r["to"]])
            &&o.witness["actualEarlierSourceRelationId"].is_string()&&!o.witness["actualEarlierScope"].is_null()
    })
}
// These templates contain only role terms; compare by exact role paths rather
// than treating variable-valued atoms as grounded geometric StateKeys.
fn opposed(a:&Atom,b:&Atom)->bool{
    let Some(k)=template_family(a)else{return false;};if template_family(b).as_ref()!=Some(&k){return false;}
    if a.opposite()==*b{return true;}
    if a.negative||b.negative{return false;}
    if a.predicate==b.predicate&&matches!(a.predicate.as_str(),"left_of"|"above"|"contains")&&a.arguments[0]==b.arguments[1]&&a.arguments[1]==b.arguments[0]{
        // Reversed containment is not necessarily contrary unless geometry
        // independently establishes strict direction; do not assume it.
        return a.predicate!="contains";
    }
    matches!((a.predicate.as_str(),b.predicate.as_str()),("overlaps","disjoint")|("disjoint","overlaps"))
}
fn relation(e:&Example,a:&Atom)->i8{
    let yes=e.context.iter().any(|o|o.atom==*a);
    let no=e.context.iter().any(|o|opposed(a,&o.atom));
    match(yes,no){(true,false)=>1,(false,true)=>-1,_=>0}
}

#[derive(Clone,Default,Serialize,Deserialize)]
struct Cohort { roots:BTreeSet<String>,pins:BTreeSet<String> }
impl Cohort{
    fn of(e:&Example)->Self{Self{roots:e.roots.clone(),pins:e.pins.clone()}}
    fn overlaps(&self,o:&Self)->bool{!self.roots.is_disjoint(&o.roots)||!self.pins.is_disjoint(&o.pins)}
    fn merge(&mut self,o:&Self){self.roots.extend(o.roots.iter().cloned());self.pins.extend(o.pins.iter().cloned());}
}
fn cohorts(group:&[Example])->Vec<(Cohort,BTreeSet<String>)>{
    let mut out:Vec<(Cohort,BTreeSet<String>)>=vec![];
    for e in group{
        let mut c=Cohort::of(e);let mut ids=BTreeSet::from([e.id.clone()]);
        let mut i=0;
        while i<out.len(){if c.overlaps(&out[i].0){let(other,children)=out.remove(i);c.merge(&other);ids.extend(children);i=0;}else{i+=1;}}
        out.push((c,ids));
    }
    out.sort_by_key(|(c,_)|hash(&json!(c)));out
}

#[derive(Clone,Serialize,Deserialize)]
struct OptionAtom{atom:Atom, excludes:BTreeSet<String>}
#[derive(Clone,Serialize,Deserialize)]
struct FitSearch{
    outcome:String,pool:Vec<OptionAtom>,needed:BTreeSet<String>,indices:Vec<usize>,width:usize,found:Vec<Atom>,different_minimal:bool,done:bool,impossible:bool,
}
impl FitSearch{
    fn new(outcome:String,fit:&[&Example])->Self{
        let pos=fit.iter().copied().filter(|e|operator_key(&e.operator)==outcome).collect::<Vec<_>>();
        let neg=fit.iter().copied().filter(|e|operator_key(&e.operator)!=outcome).collect::<Vec<_>>();
        let needed=neg.iter().map(|e|e.id.clone()).collect::<BTreeSet<_>>();
        let mut pool=vec![];
        if let Some(first)=pos.first(){for o in &first.context{
            let a=&o.atom;
            if !pos.iter().all(|e|relation(e,a)==1){continue;}
            let excludes=neg.iter().filter(|e|relation(e,a)==-1).map(|e|e.id.clone()).collect::<BTreeSet<_>>();
            if !excludes.is_empty(){pool.push(OptionAtom{atom:a.clone(),excludes});}
        }}
        pool.sort_by_key(|p|p.atom.key());pool.dedup_by(|a,b|a.atom==b.atom);
        let impossible=pos.is_empty()||needed.is_empty()||!needed.iter().all(|id|pool.iter().any(|x|x.excludes.contains(id)));
        Self{outcome,pool,needed,indices:vec![0],width:1,found:vec![],different_minimal:false,done:impossible,impossible}
    }
    fn next_combination(&mut self){
        let n=self.pool.len();let k=self.width;
        for i in (0..k).rev(){if self.indices[i]<n-k+i{self.indices[i]+=1;for j in i+1..k{self.indices[j]=self.indices[j-1]+1;}return;}}
        if !self.found.is_empty()||self.width==n{self.done=true;if self.found.is_empty()||self.different_minimal{self.impossible=true;}return;}
        self.width+=1;self.indices=(0..self.width).collect();
    }
    fn advance(&mut self,remaining:&mut u64,c:&AtomicBool)->Result<(),String>{
        while !self.done&&*remaining>0{
            stop(c)?;*remaining-=1;
            if self.indices.len()!=self.width||self.indices.iter().any(|i|*i>=self.pool.len()){self.done=true;self.impossible=true;break;}
            if self.needed.iter().all(|id|self.indices.iter().any(|i|self.pool[*i].excludes.contains(id))){
                let rule=self.indices.iter().map(|i|self.pool[*i].atom.clone()).collect::<Vec<_>>();
                if self.found.is_empty(){self.found=rule;}else if self.found!=rule{self.different_minimal=true;}
            }
            self.next_combination();
        }Ok(())
    }
}
#[derive(Clone,Serialize,Deserialize)]
struct Study{
    fit:BTreeSet<String>,held:BTreeSet<String>,#[serde(default)]fresh_held:BTreeSet<String>,fit_cohorts:Vec<Cohort>,held_cohorts:Vec<Cohort>,search:Vec<FitSearch>,
    frozen:BTreeMap<String,Vec<Atom>>,held_done:BTreeSet<String>,held_valid:bool,fit_complete:bool,
    #[serde(default)]extra_checked:BTreeSet<String>,#[serde(default)]extra_opposed:bool,
}
#[derive(Clone,Default,Serialize,Deserialize)]
pub(super) struct Archive{studies:BTreeMap<String,Study>,#[serde(default)]predecessors:BTreeMap<String,Study>,fit_fence:Vec<Cohort>,held_fence:Vec<Cohort>}
impl Archive{
    pub(super) fn reopen(s:&Interaction,live:&Live)->Self{
        let r=&s.discourse[FIELD]["actualNativeContextualTransitionEvolution"];
        if r["schema"]!="asterion.native.contextual-transition-evolution/1"||r["digest"]!=hash(&r["state"]){return Self::default();}
        let Ok(mut a)=serde_json::from_value::<Self>(r["state"].clone())else{return Self::default();};
        a.fit_fence.retain(|c|c.roots.is_subset(&live.roots));a.held_fence.retain(|c|c.roots.is_subset(&live.roots));
        a.studies.retain(|_,s|s.fit_cohorts.iter().chain(&s.held_cohorts).all(|c|c.roots.is_subset(&live.roots)));
        a.predecessors.retain(|_,s|s.fit_cohorts.iter().chain(&s.held_cohorts).all(|c|c.roots.is_subset(&live.roots)));
        a
    }
    pub(super) fn contradicted(&self,key:&str)->bool{
        self.studies.get(key).is_some_and(|s|s.extra_opposed)||self.predecessors.get(key).is_some_and(|s|s.extra_opposed)
    }
    pub(super) fn retained(&self)->Value{let state=json!(self);json!({"schema":"asterion.native.contextual-transition-evolution/1","digest":hash(&state),"state":state})}
}
fn admitted(study:&Study,e:&Example)->bool{
    let key=operator_key(&e.operator);
    if !study.frozen.get(&key).is_some_and(|guard|!guard.is_empty()&&guard.iter().all(|a|relation(e,a)==1)){return false;}
    // Every rival is explicitly opposed. Unobserved context is not negation.
    study.frozen.iter().all(|(other,g)|other==&key||g.iter().any(|a|relation(e,a)==-1))
}
fn partition(group:&[Example],archive:&Archive,renewing:bool)->Option<Study>{
    let cs=cohorts(group);if cs.len()<3{return None;}
    let mut fit=BTreeSet::new();let mut held=BTreeSet::new();let mut fresh_held=BTreeSet::new();let(mut fc,mut hc)=(vec![],vec![]);
    for (i,(c,ids))in cs.into_iter().enumerate(){
        let old_fit=archive.fit_fence.iter().any(|x|x.overlaps(&c));
        let old_held=archive.held_fence.iter().any(|x|x.overlaps(&c));
        if old_fit&&old_held{return None;}
        if old_held||!old_fit&&i%3==2{if !old_held{fresh_held.extend(ids.iter().cloned());}held.extend(ids);hc.push(c);}else{fit.extend(ids);fc.push(c);}
    }
    let fitting=group.iter().filter(|e|fit.contains(&e.id)).collect::<Vec<_>>();
    let outcomes=fitting.iter().map(|e|operator_key(&e.operator)).collect::<BTreeSet<_>>();
    if held.is_empty()||renewing&&fresh_held.is_empty()||outcomes.len()<2||outcomes.iter().any(|key|fc.iter().filter(|c|fitting.iter().any(|e|operator_key(&e.operator)==*key&&c.overlaps(&Cohort::of(e)))).count()<2){return None;}
    let search=outcomes.into_iter().map(|key|FitSearch::new(key,&fitting)).collect();
    Some(Study{fit,held,fresh_held,fit_cohorts:fc,held_cohorts:hc,search,frozen:BTreeMap::new(),held_done:BTreeSet::new(),held_valid:true,fit_complete:false,extra_checked:BTreeSet::new(),extra_opposed:false})
}
fn full_models(group:&[Example],s:&Study)->Vec<Model>{
    if !s.fit_complete||!s.held_valid||s.held_done!=s.held||s.frozen.len()<2||s.extra_opposed||!group.iter().all(|e|s.fit.contains(&e.id)||s.held.contains(&e.id)||s.extra_checked.contains(&e.id)){return vec![];}
    // At least one fully held, disjoint actual outcome per branch.
    if s.frozen.keys().any(|key|!group.iter().any(|e|s.held.contains(&e.id)&&operator_key(&e.operator)==*key)){return vec![];}
    let cases=group.iter().filter(|e|s.fit.contains(&e.id)||s.held.contains(&e.id)).cloned().collect::<Vec<_>>();
    let refs=proof(cases.iter().flat_map(|e|e.refs.iter().cloned()).collect());
    let roots=roots_of(&refs);let pins=cases.iter().flat_map(|e|e.pins.iter().cloned()).collect::<BTreeSet<_>>();
    let observation_roots=cases.iter().flat_map(|e|e.observation_roots.iter().cloned()).collect::<BTreeSet<_>>();
    let qualification=json!({"actualFrozenSourceFitIdentities":s.fit,"actualFrozenIndependentHeldSourceIdentities":s.held,"actualProspectivelyNewHeldSourceIdentities":s.fresh_held,"actualFitOnlyGuardPrograms":s.frozen,"actualIndependentHeldOutcomeComparisons":s.held_done,"actualOriginalSourceCohortFences":[s.fit_cohorts.clone(),s.held_cohorts.clone()],"actualOpposingOutcomeExplicitlyDistinguished":true,"physicalCausalMechanismNotEstablished":true});
    s.frozen.iter().filter_map(|(key,g)|{
        let mut matching=cases.iter().filter(|e|operator_key(&e.operator)==*key);
        let mut operator=matching.next()?.operator.clone();
        for e in matching{operator.preserved.retain(|p|e.operator.preserved.contains(p));}
        let rivals=s.frozen.iter().filter(|(k,_)|*k!=key).map(|(_,g)|g.clone()).collect();
        Some(Model{operator,examples:cases.clone(),refs:refs.clone(),roots:roots.clone(),observation_roots:observation_roots.clone(),pins:pins.clone(),guard:Some(Guard{conditions:g.clone(),rivals,qualification:qualification.clone()})})
    }).collect()
}
pub(super) fn advance(group:&[Example],archive:&mut Archive,remaining:&mut u64,memory:u64,c:&AtomicBool)->Result<Vec<Model>,String>{
    if group.is_empty(){return Ok(vec![]);}
    let key=input_key(&group[0].operator);
    // Previous held sources remain unavailable to fitting even after a
    // contradictory successor or withdrawal of one original example.
    let known=group.iter().map(|e|e.id.clone()).collect::<BTreeSet<_>>();
    let reopen=archive.studies.get(&key).is_some_and(|s|s.fit.is_subset(&known)&&s.held.is_subset(&known)&&{
        let a=group.iter().filter(|e|s.fit.contains(&e.id)).map(Cohort::of).collect::<Vec<_>>();
        let b=group.iter().filter(|e|s.held.contains(&e.id)).map(Cohort::of).collect::<Vec<_>>();
        !a.iter().any(|x|b.iter().any(|y|x.overlaps(y)))
    });
    let merged=cohorts(group);
    if merged.iter().any(|(c,_)|archive.fit_fence.iter().any(|x|x.overlaps(c))&&archive.held_fence.iter().any(|x|x.overlaps(c))){return Ok(vec![]);}
    // A failed study is reconsidered only on a prospectively new independent
    // fitting cohort. Never alter its frozen candidate using held labels.
    let new_fit=merged.iter().enumerate().any(|(i,(c,_))|i%3!=2
        &&!archive.fit_fence.iter().chain(&archive.held_fence).any(|x|x.overlaps(c)));
    let reconsider=archive.studies.get(&key).is_some_and(|s|s.fit_complete&&(!s.held_valid||s.extra_opposed)&&new_fit);
    if !reopen||reconsider{
        let renewing=archive.studies.contains_key(&key)||archive.predecessors.contains_key(&key);
        let Some(study)=partition(group,archive,renewing)else{return Ok(vec![]);};
        let bytes=crate::cognition::engineering::resident_bytes(&json!(study))?.saturating_mul(2);
        if bytes>memory{return Ok(vec![]);}
        if let Some(old)=archive.studies.remove(&key){
            if old.fit_complete&&old.held_valid&&old.held_done==old.held{archive.predecessors.insert(key.clone(),old);}
        }
        for x in &study.fit_cohorts{if !archive.fit_fence.iter().any(|c|c.roots==x.roots&&c.pins==x.pins){archive.fit_fence.push(x.clone());}}
        for x in &study.held_cohorts{if !archive.held_fence.iter().any(|c|c.roots==x.roots&&c.pins==x.pins){archive.held_fence.push(x.clone());}}
        archive.studies.insert(key.clone(),study);
    }
    // Reserve all fresh components observed after construction BEFORE any
    // comparison of their outcome. A component connected to prior fit is
    // only a correlated counterexample, not independent held evidence.
    if archive.studies.get(&key).is_some_and(|s|s.fit_complete){
        for (c,_) in &merged{
            if !archive.fit_fence.iter().chain(&archive.held_fence).any(|x|x.overlaps(c)){
                archive.held_fence.push(c.clone());
            }
        }
    }
    let Some(s)=archive.studies.get_mut(&key)else{return Ok(vec![]);};
    if !s.fit_complete{
        for search in &mut s.search{search.advance(remaining,c)?;if !search.done{return Ok(vec![]);}}
        if s.search.iter().any(|r|r.impossible){s.fit_complete=true;s.held_valid=false;return Ok(vec![]);}
        s.frozen=s.search.iter().map(|r|(r.outcome.clone(),r.found.clone())).collect();s.fit_complete=true;
        for (c,_) in &merged{
            if !archive.fit_fence.iter().chain(&archive.held_fence).any(|x|x.overlaps(c)){archive.held_fence.push(c.clone());}
        }
    }
    if !s.held_valid{return Ok(vec![]);}
    for e in group{
        stop(c)?;if !s.held.contains(&e.id)||s.held_done.contains(&e.id){continue;}
        if *remaining==0{return Ok(vec![]);}*remaining-=1;
        if !admitted(s,e){s.held_valid=false;return Ok(vec![]);}
        s.held_done.insert(e.id.clone());
    }
    // A genuinely new incompatible observed result suspends the incumbent.
    // Review once per exact source example; no historical held outcome selects
    // a replacement. A successor must re-cover all previous held outcomes.
    for e in group{
        stop(c)?;if s.fit.contains(&e.id)||s.held.contains(&e.id)||s.extra_checked.contains(&e.id){continue;}
        if *remaining==0{return Ok(vec![]);}*remaining-=1;
        s.extra_checked.insert(e.id.clone());if !admitted(s,e){s.extra_opposed=true;}
    }
    let models=full_models(group,s);
    if models.is_empty(){return Ok(models);}
    let bytes=crate::cognition::engineering::resident_bytes(&json!(models.iter().map(|m|json!([m.operator,m.examples,m.guard.as_ref().map(|g|&g.qualification)])).collect::<Vec<_>>()))?.saturating_mul(2);
    if bytes>memory{return Ok(vec![]);}Ok(models)
}
#[derive(Clone)]
pub(super) struct Guard{pub(super) conditions:Vec<Atom>,rivals:Vec<Vec<Atom>>,pub(super) qualification:Value}
impl Guard{
    pub(super) fn witnesses(&self,branch:&Branch,bindings:&Bindings)->Option<Vec<State>>{
        let mut result=vec![];
        for a in &self.conditions{
            let a=substitute_atom(a,bindings).ok()?;let k=state_key(&a)?;let w=branch.state.get(&k)?;
            if !state_equivalent(&a,&w.atom){return None;}
            result.push(w.clone());
        }
        // Opposed rival premises must actually be observed (or previously
        // conditionally predicted by the same plan); unavailable is unknown.
        for rule in &self.rivals{
            let witness=rule.iter().find_map(|a|{
                let a=substitute_atom(a,bindings).ok()?;let w=branch.state.get(&state_key(&a)?)?;
                state_opposed(&a,&w.atom).then_some(w.clone())
            })?;result.push(witness);
        }
        Some(result)
    }
}
