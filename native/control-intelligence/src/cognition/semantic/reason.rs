//! Incremental structural inference with explicit negative evidence and source dependencies.
//! Every agenda cursor is serialized. Resource suspension never means false or complete.
use super::terms::{variable, variables, substitute_atom, unify_atom, Atom, Bindings};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};

fn digest(domain:&str,value:&Value)->Result<String,String>{asterion_store::operative::digest(domain,value).map_err(|e|e.to_string())}
fn semantic_inputs_revision(facts:&[Fact],rules:&[Rule])->Result<String,String>{asterion_store::operative::digest_serialized_array_pair("control.semantic.inputs","facts",facts,"rules",rules).map_err(|e|e.to_string())}
fn decode<T:serde::de::DeserializeOwned>(v:&Value,name:&str)->Result<T,String>{T::deserialize(v).map_err(|e|format!("E_TYPE: {name}: {e}"))}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="lowercase")]
pub enum Epistemic { Observed, Trusted, Acquired, Hypothesis, Assumption, Inferred }
impl Default for Epistemic{fn default()->Self{Self::Hypothesis}}
impl Epistemic {pub fn conditional(&self)->bool{matches!(self,Self::Hypothesis|Self::Assumption)}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,Default)]
#[serde(deny_unknown_fields)]
pub struct Interval {#[serde(default)]pub from:Option<i64>,#[serde(default)]pub until:Option<i64>}
impl Interval{
    pub fn validate(&self)->Result<(),String>{if self.from.zip(self.until).is_some_and(|(a,z)|a>=z){Err("E_TIME: half-open nonempty validity interval".into())}else{Ok(())}}
    pub fn intersect(&self,other:&Self)->Option<Self>{
        let from=match(self.from,other.from){(Some(a),Some(b))=>Some(a.max(b)),(a,b)=>a.or(b)};
        let until=match(self.until,other.until){(Some(a),Some(b))=>Some(a.min(b)),(a,b)=>a.or(b)};
        let v=Self{from,until};if v.validate().is_ok(){Some(v)}else{None}
    }
    pub fn contains(&self,time:Option<i64>)->bool{time.is_none_or(|t|self.from.is_none_or(|a|t>=a)&&self.until.is_none_or(|z|t<z))}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct Fact {
    pub id:String,pub atom:Atom,
    #[serde(default)]pub epistemic:Epistemic,
    pub sources:Vec<String>,
    #[serde(default)]pub valid:Interval,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub id:String,
    #[serde(alias="if")]pub premises:Vec<Atom>,
    #[serde(alias="then")]pub conclusion:Atom,
    pub sources:Vec<String>,
    #[serde(default)]pub epistemic:Epistemic,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Belief {
    pub id:String,pub atom:Atom,pub epistemic:Epistemic,pub sources:BTreeSet<String>,
    pub bases:BTreeSet<String>,pub rules_used:BTreeSet<String>,pub valid:Interval,
    pub rule:Option<String>,pub parents:Vec<usize>,pub bindings:Bindings,
}
impl Belief{
    fn key(&self)->Result<String,String>{digest("control.semantic.belief",&json!({"atom":self.atom,"sources":self.sources,"bases":self.bases,"rules":self.rules_used,"conditional":self.epistemic.conditional(),"valid":self.valid}))}
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Join {rule:usize,premise:usize,candidate:usize,anchor:Option<usize>,bindings:Bindings,support:Vec<usize>,#[serde(default,skip_serializing_if="Option::is_none")]remaining:Option<Vec<usize>>,#[serde(default,skip_serializing_if="Option::is_none")]selected:Option<usize>,#[serde(default,skip_serializing_if="Option::is_none")]pivot:Option<usize>}
impl Join{
 fn empty(rule:usize,dynamic:bool)->Self{Self{rule,premise:0,candidate:0,anchor:None,bindings:Bindings::new(),support:vec![],remaining:dynamic.then(Vec::new),selected:None,pivot:None}}
 fn anchored(rule:usize,arity:usize,anchor:usize,slot:usize,bindings:Bindings,dynamic:bool)->Self{
  let mut support=vec![usize::MAX;arity];support[anchor]=slot;
  Self{rule,premise:usize::from(dynamic),candidate:0,anchor:Some(anchor),bindings,support,remaining:dynamic.then(||(0..arity).filter(|&i|i!=anchor).collect()),selected:None,pivot:dynamic.then_some(slot)}
 }
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Seed {fact:usize,rule:usize,premise:usize}
#[derive(Clone,Debug)]
struct FocusCursor{joins:VecDeque<Join>,deltas:VecDeque<usize>,rules:BTreeSet<usize>,premise_relations:BTreeSet<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct ReasonState {
    pub schema:String,pub revision:String,pub bases:Vec<Fact>,pub rules:Vec<Rule>,
    pub beliefs:Vec<Option<Belief>>,index:BTreeMap<String,Vec<usize>>,keys:BTreeMap<String,usize>,
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")] scalar_index:BTreeMap<String,Vec<usize>>,
    #[serde(default,skip_serializing_if="zero_profile")] scalar_join_profile:u8,
    deltas:VecDeque<usize>,seed:Option<Seed>,joins:VecDeque<Join>,
    pub work:u64,pub revision_number:u64,
    #[serde(default)] delta_join_profile:bool,
    #[serde(default)] redundant_derived_proofs_avoided:u64,
    #[serde(skip)] rule_seed_cuts:Vec<Option<usize>>,
    #[serde(skip)] rule_anchor_index:Option<BTreeMap<String,Vec<(usize,usize)>>>,
    #[serde(skip)] exact_term_index:Option<super::delta_join::TermIndex>,
    #[serde(skip)] dependency_index:Option<super::delta_join::DependencyIndex>,
    #[serde(skip)] focus_cursor:Option<FocusCursor>,
    #[serde(skip)] wire_extent:std::sync::OnceLock<u64>,
}
fn zero_profile(value:&u8)->bool{*value==0}
fn scalar_key(atom:&Atom,position:usize,value:&Value)->Option<String>{
    (value.is_string()||value.is_boolean()).then(||json!([atom.index_key(),position,value]).to_string())
}
fn add_scalar_index(index:&mut BTreeMap<String,Vec<usize>>,atom:&Atom,slot:usize){
    for (position,value) in atom.arguments.iter().enumerate(){if let Some(key)=scalar_key(atom,position,value){index.entry(key).or_default().push(slot);}}
}
fn candidate_slots<'a>(index:&'a BTreeMap<String,Vec<usize>>,scalar:&'a BTreeMap<String,Vec<usize>>,profile:u8,pattern:&Atom,bindings:&Bindings)->&'a [usize]{
    if profile==1{
        // Prefer shared exact scalar bindings. The selected argument depends
        // only on the immutable premise and its current bindings, not on
        // bucket sizes that can change as new beliefs arrive.
        for (position,term) in pattern.arguments.iter().enumerate(){
            if let Some(value)=variable(term).and_then(|name|bindings.get(name)){
                if let Some(key)=scalar_key(pattern,position,value){return scalar.get(&key).map(Vec::as_slice).unwrap_or(&[]);}
            }
        }
        for (position,term) in pattern.arguments.iter().enumerate(){
            if let Some(key)=scalar_key(pattern,position,term){return scalar.get(&key).map(Vec::as_slice).unwrap_or(&[]);}
        }
    }
    index.get(&pattern.index_key()).map(Vec::as_slice).unwrap_or(&[])
}
fn read_slots<'a>(index:&'a BTreeMap<String,Vec<usize>>,scalar:&'a BTreeMap<String,Vec<usize>>,profile:u8,pattern:&Atom)->&'a [usize]{
 let mut rows=index.get(&pattern.index_key()).map(Vec::as_slice).unwrap_or(&[]);
 if profile==1{for (position,value) in pattern.arguments.iter().enumerate(){if let Some(key)=scalar_key(pattern,position,value){let candidate=scalar.get(&key).map(Vec::as_slice).unwrap_or(&[]);if candidate.len()<rows.len(){rows=candidate;}}}}
 rows
}
/// Both polarity indexes are ordered by original insertion slot. Merge
/// their candidates without copying the complete closure or changing
/// witness order; full unification still decides every admitted match.
struct ReadSlots<'a>{left:&'a[usize],right:&'a[usize],a:usize,b:usize}
impl Iterator for ReadSlots<'_>{type Item=usize;fn next(&mut self)->Option<usize>{match(self.left.get(self.a).copied(),self.right.get(self.b).copied()){
 (Some(a),Some(b))if a==b=>{self.a+=1;self.b+=1;Some(a)},(Some(a),Some(b))if a<b=>{self.a+=1;Some(a)},(Some(_),Some(b))=>{self.b+=1;Some(b)},(Some(a),None)=>{self.a+=1;Some(a)},(None,Some(b))=>{self.b+=1;Some(b)},(None,None)=>None}}}
fn validate_sources(sources:&[String])->Result<(),String>{
    if sources.is_empty()||sources.iter().any(String::is_empty){Err("E_PROVENANCE: explicit nonempty source dependencies required".into())}else{Ok(())}
}
pub fn validate_rule(rule:&Rule)->Result<(),String>{
    if rule.id.is_empty(){return Err("E_ID: semantic rule identity".into());}validate_sources(&rule.sources)?;
    rule.conclusion.validate(false)?;let mut bound=BTreeSet::new();
    for atom in &rule.premises{atom.validate(false)?;for a in &atom.arguments{bound.extend(variables(a));}}
    if rule.conclusion.arguments.iter().flat_map(variables).any(|v|!bound.contains(&v)){
        return Err("E_RULE: conclusion variables must be bound by structural premises".into());
    }Ok(())
}
pub fn validate_fact(f:&Fact)->Result<(),String>{
    if f.id.is_empty(){return Err("E_ID: source fact identity".into());}f.atom.validate(true)?;validate_sources(&f.sources)?;f.valid.validate()?;
    if matches!(f.epistemic,Epistemic::Inferred){return Err("E_PROVENANCE: source facts cannot self-certify inferred proofs".into());}Ok(())
}
impl ReasonState{
    pub fn new(facts:Vec<Fact>,rules:Vec<Rule>)->Result<Self,String>{
        let mut ids=BTreeSet::new();for f in &facts{validate_fact(f)?;if !ids.insert(&f.id){return Err("E_ID: duplicate fact".into());}}
        let mut ids=BTreeSet::new();for r in &rules{validate_rule(r)?;if !ids.insert(&r.id){return Err("E_ID: duplicate rule".into());}}
        let revision=semantic_inputs_revision(&facts,&rules)?;
        let mut s=Self{schema:"asterion.control.semantic-continuation/2".into(),revision,bases:facts.clone(),rules,
            beliefs:vec![],index:BTreeMap::new(),keys:BTreeMap::new(),scalar_index:BTreeMap::new(),scalar_join_profile:1,deltas:VecDeque::new(),seed:None,joins:VecDeque::new(),work:0,revision_number:0,delta_join_profile:true,redundant_derived_proofs_avoided:0,rule_seed_cuts:vec![],rule_anchor_index:None,exact_term_index:None,dependency_index:None,focus_cursor:None,wire_extent:std::sync::OnceLock::new()};
        for f in facts{s.insert(Self::from_fact(&f))?;}
        for (i,r)in s.rules.iter().enumerate(){if r.premises.is_empty(){s.joins.push_back(Join::empty(i,s.delta_join_profile));}}
        Ok(s)
    }
    fn from_fact(f:&Fact)->Belief{Belief{id:f.id.clone(),atom:f.atom.clone(),epistemic:f.epistemic.clone(),sources:f.sources.iter().cloned().collect(),bases:BTreeSet::from([f.id.clone()]),rules_used:BTreeSet::new(),valid:f.valid.clone(),rule:None,parents:vec![],bindings:Bindings::new()}}
    fn insert(&mut self,mut belief:Belief)->Result<bool,String>{self.wire_extent.take();
        let key=belief.key()?;if self.keys.contains_key(&key){return Ok(false);}
        // Maintain a selective minimal support frontier. A derived proof
        // with precisely the same proposition, polarity, interval and
        // epistemic status adds no new logical witness if an existing
        // independently replayable proof depends on a subset of every
        // source, original fact and rule it requires. A genuinely
        // independent support or different uncertainty/validity is never
        // suppressed. Existing proofs/parents are never rewritten.
        if self.delta_join_profile&&belief.rule.is_some(){
            let dominated={let bindings=Bindings::new();let rows=self.dynamic_candidates(&belief.atom,&bindings)?;rows.iter().take(2048).filter_map(|&slot|self.beliefs.get(slot).and_then(Option::as_ref)).any(|old|old.rule.is_some()&&old.atom==belief.atom&&old.valid==belief.valid&&old.epistemic==belief.epistemic&&old.sources.is_subset(&belief.sources)&&old.bases.is_subset(&belief.bases)&&old.rules_used.is_subset(&belief.rules_used))};
            if dominated{self.redundant_derived_proofs_avoided=self.redundant_derived_proofs_avoided.saturating_add(1);return Ok(false);}
        }
        if belief.rule.is_some(){belief.id=key.clone();}
        let slot=self.beliefs.len();self.index.entry(belief.atom.index_key()).or_default().push(slot);
        if self.scalar_join_profile==1{add_scalar_index(&mut self.scalar_index,&belief.atom,slot);}
        if let Some(index)=self.exact_term_index.as_mut(){index.insert(&belief.atom,slot);}
        if let Some(index)=self.dependency_index.as_mut(){index.insert(&belief,slot);}
        let focus_relevant=self.focus_cursor.as_ref().is_some_and(|f|f.premise_relations.contains(&belief.atom.index_key()));
        self.keys.insert(key,slot);self.beliefs.push(Some(belief));if focus_relevant{if let Some(f)=self.focus_cursor.as_mut(){f.deltas.push_back(slot);}}else{self.deltas.push_back(slot);}Ok(true)
    }
    pub fn complete(&self)->bool{self.deltas.is_empty()&&self.seed.is_none()&&self.joins.is_empty()&&self.focus_cursor.as_ref().is_none_or(|f|f.deltas.is_empty()&&f.joins.is_empty())}
    fn start_focus(&mut self,demand:&super::demand::Demand){self.wire_extent.take();
        if self.focus_cursor.is_some(){return;}
        let mut focus=FocusCursor{joins:VecDeque::new(),deltas:VecDeque::new(),rules:demand.rules.clone(),premise_relations:demand.pending_premise_relations.clone()};
        // One exact stable partition per renewable demand, not a rescan of
        // millions of unrelated pending jobs for each relevant proof step.
        let mut parked=VecDeque::new();
        for j in std::mem::take(&mut self.joins){if focus.rules.contains(&j.rule){focus.joins.push_back(j);}else{parked.push_back(j);}}self.joins=parked;
        let mut parked=VecDeque::new();
        for i in std::mem::take(&mut self.deltas){if self.beliefs.get(i).and_then(Option::as_ref).is_some_and(|b|demand.receives_delta(&b.atom)){focus.deltas.push_back(i);}else{parked.push_back(i);}}self.deltas=parked;
        self.focus_cursor=Some(focus);
    }
    fn finish_focus(&mut self){if let Some(mut f)=self.focus_cursor.take(){self.wire_extent.take();f.joins.append(&mut self.joins);self.joins=f.joins;f.deltas.append(&mut self.deltas);self.deltas=f.deltas;}}
    fn queue_join(&mut self,j:Join){self.wire_extent.take();if let Some(f)=self.focus_cursor.as_mut(){if f.rules.contains(&j.rule){f.joins.push_back(j);return;}}self.joins.push_back(j);}
    fn join_pending(&self)->usize{self.joins.len()+self.focus_cursor.as_ref().map(|f|f.joins.len()).unwrap_or(0)}

    fn demand_complete(&self,demand:&super::demand::Demand)->bool{
        let no_seed=!self.seed.as_ref().is_some_and(|s|self.beliefs.get(s.fact).and_then(Option::as_ref).is_some_and(|b|demand.pending_seed(&b.atom,s.rule,s.premise)));
        if let Some(f)=&self.focus_cursor{
            // The currently active demand owns every relevant queued item.
            if f.rules==demand.rules&&f.premise_relations==demand.pending_premise_relations{return no_seed&&f.joins.is_empty()&&f.deltas.is_empty();}
        }
        no_seed&&!self.joins.iter().any(|j|demand.rules.contains(&j.rule))&&!self.deltas.iter().any(|&i|self.beliefs.get(i).and_then(Option::as_ref).is_some_and(|b|demand.receives_delta(&b.atom)))&&self.focus_cursor.as_ref().is_none_or(|f|!f.joins.iter().any(|j|demand.rules.contains(&j.rule))&&!f.deltas.iter().any(|&i|self.beliefs.get(i).and_then(Option::as_ref).is_some_and(|b|demand.receives_delta(&b.atom))))
    }
    pub fn query_complete(&self,queries:&[Atom])->bool{
        if queries.is_empty(){return self.complete();}
        self.complete()||self.demand_complete(&super::demand::Demand::compile(queries,&self.rules))
    }

    pub fn pending(&self)->usize{self.deltas.len()+self.join_pending()+self.focus_cursor.as_ref().map(|f|f.deltas.len()).unwrap_or(0)+usize::from(self.seed.is_some())}
    fn derive(&mut self,job:Join)->Result<(),String>{
        let rule=&self.rules[job.rule];let atom=substitute_atom(&rule.conclusion,&job.bindings)?;atom.validate(true)?;
        let mut sources=rule.sources.iter().cloned().collect::<BTreeSet<_>>();let mut bases=BTreeSet::new();let mut rules_used=BTreeSet::from([rule.id.clone()]);
        let mut conditional=rule.epistemic.conditional();let mut valid=Interval::default();
        for index in &job.support{let Some(b)=self.beliefs.get(*index).and_then(Option::as_ref)else{return Ok(())};
            sources.extend(b.sources.iter().cloned());bases.extend(b.bases.iter().cloned());rules_used.extend(b.rules_used.iter().cloned());conditional|=b.epistemic.conditional();
            let Some(intersection)=valid.intersect(&b.valid)else{return Ok(())};valid=intersection;
        }
        let belief=Belief{id:String::new(),atom,epistemic:if conditional{Epistemic::Hypothesis}else{Epistemic::Inferred},sources,bases,rules_used,valid,rule:Some(rule.id.clone()),parents:job.support,bindings:job.bindings};
        self.insert(belief)?;Ok(())
    }
    fn ensure_join_indices(&mut self){self.wire_extent.take();
        if self.rule_anchor_index.is_none(){let mut index=BTreeMap::<String,Vec<(usize,usize)>>::new();for (i,rule) in self.rules.iter().enumerate(){for (p,atom) in rule.premises.iter().enumerate(){index.entry(atom.index_key()).or_default().push((i,p));}}self.rule_anchor_index=Some(index);}
        if self.delta_join_profile&&self.exact_term_index.is_none(){self.exact_term_index=Some(super::delta_join::TermIndex::build(&self.beliefs));}
    }
    fn dynamic_candidates<'a>(&'a self,pattern:&Atom,bindings:&Bindings)->Result<&'a[usize],String>{
        let base=candidate_slots(&self.index,&self.scalar_index,self.scalar_join_profile,pattern,bindings);
        if let Some(index)=self.exact_term_index.as_ref(){index.candidates(base,pattern,bindings)}else{Ok(base)}
    }
    fn choose_premise(&self,rule:&Rule,job:&Join)->Result<Option<usize>,String>{
        let Some(remaining)=&job.remaining else{return Ok(None);};let mut best:Option<(usize,usize,usize)>=None;
        for &p in remaining{let pattern=&rule.premises[p];let slots=self.dynamic_candidates(pattern,&job.bindings)?;
         let admitted=job.pivot.map_or(slots.len(),|max|slots.partition_point(|&slot|slot<=max));
         let projected=substitute_atom(pattern,&job.bindings)?;let free=projected.arguments.iter().flat_map(variables).collect::<BTreeSet<_>>().len();
         let priority=(admitted,free,p);if best.is_none_or(|old|priority<old){best=Some(priority);}if admitted==0{break;}
        }Ok(best.map(|(_,_,p)|p))
    }
    /// One actual newly admitted delta owns each support combination.
    /// The join plan uses a monotonic original slot cursor so replacing a
    /// reversible retrieval index or deleting earlier records cannot replay
    /// or omit an admitted original witness. Legacy continuations retain
    /// their ordinal-scanned jobs until they are naturally completed.
    pub fn step(&mut self)->Result<bool,String>{self.step_selected(None)}
    fn step_selected(&mut self,demand:Option<&super::demand::Demand>)->Result<bool,String>{self.wire_extent.take();
        if self.complete()||demand.is_some_and(|d|self.demand_complete(d)){return Ok(false);}
        let next_work=self.work.checked_add(1).ok_or("E_RESOURCE: semantic progress counter representation")?;
        self.ensure_join_indices();
        let current=if let Some(f)=self.focus_cursor.as_ref(){f.joins.front().cloned()}else{self.joins.front().cloned()};
        if let Some(mut job)=current{
            let rule=self.rules.get(job.rule).ok_or("E_CONTINUATION: rule cursor")?;let mut next=Vec::new();
            if job.premise==rule.premises.len(){self.derive(job)?;}
            else if job.remaining.is_some(){
                let chosen=match job.selected{Some(p)=>Some(p),None=>self.choose_premise(rule,&job)?};
                if let Some(p)=chosen{job.selected=Some(p);let pattern=&rule.premises[p];
                    let rows=self.dynamic_candidates(pattern,&job.bindings)?;
                    let first=rows.partition_point(|&slot|slot<job.candidate);
                    let candidate=rows.get(first).copied().filter(|&slot|job.pivot.zip(job.anchor).is_none_or(|(pivot,anchor)|super::delta_join::owns_slot(pivot,anchor,p,slot)));
                    // Equal pivot in an earlier premise can be skipped, and
                    // every later slot exceeds the exact pivot admission.
                    if let Some(slot)=candidate{job.candidate=slot.saturating_add(1);next.push(job.clone());
                        if let Some(b)=self.beliefs.get(slot).and_then(Option::as_ref){let mut bindings=job.bindings.clone();
                            if unify_atom(pattern,&b.atom,&mut bindings)?{job.bindings=bindings;job.support[p]=slot;job.premise+=1;job.candidate=0;job.selected=None;if let Some(r)=job.remaining.as_mut(){r.retain(|&i|i!=p);}next.push(job);}
                        }
                    }
                }
            }else if job.anchor==Some(job.premise){job.premise+=1;job.candidate=0;next.push(job);}
            else{
                let pattern=&rule.premises[job.premise];let candidate=candidate_slots(&self.index,&self.scalar_index,self.scalar_join_profile,pattern,&job.bindings).get(job.candidate).copied();
                if let Some(slot)=candidate{job.candidate+=1;next.push(job.clone());
                    if let Some(b)=self.beliefs.get(slot).and_then(Option::as_ref){let mut bindings=job.bindings.clone();if unify_atom(pattern,&b.atom,&mut bindings)?{job.bindings=bindings;job.support[job.premise]=slot;job.premise+=1;job.candidate=0;next.push(job);}}
                }
            }
            if let Some(f)=self.focus_cursor.as_mut(){f.joins.pop_front();f.joins.extend(next);}else{self.joins.pop_front();self.joins.extend(next);}
        }else if let Some(mut seed)=self.seed.clone(){
            if let Some(b)=self.beliefs.get(seed.fact).and_then(Option::as_ref){
                let rows=self.rule_anchor_index.as_ref().and_then(|i|i.get(&b.atom.index_key())).map(Vec::as_slice).unwrap_or(&[]);
                if let Some(&(rule_index,premise))=rows.get(rows.partition_point(|&pair|pair<(seed.rule,seed.premise))){
                    let rule=&self.rules[rule_index];let mut bindings=Bindings::new();
                    if !self.rule_seed_cuts.get(rule_index).copied().flatten().is_some_and(|cut|seed.fact<cut)&&unify_atom(&rule.premises[premise],&b.atom,&mut bindings)?{let j=Join::anchored(rule_index,rule.premises.len(),premise,seed.fact,bindings,self.delta_join_profile);self.queue_join(j);}
                    seed.rule=rule_index;seed.premise=premise.saturating_add(1);self.seed=Some(seed);
                }else{self.seed=None;}
            }else{self.seed=None;}
        }else{
            let fact=if let Some(f)=self.focus_cursor.as_mut(){f.deltas.pop_front()}else{self.deltas.pop_front()};
            let Some(fact)=fact else{return Ok(false);};self.seed=Some(Seed{fact,rule:0,premise:0});
        }
        self.work=next_work;Ok(true)
    }
    fn read_candidates(&self,query:&Atom)->ReadSlots<'_>{
        let opposite=query.opposite();
        ReadSlots{left:read_slots(&self.index,&self.scalar_index,self.scalar_join_profile,query),right:read_slots(&self.index,&self.scalar_index,self.scalar_join_profile,&opposite),a:0,b:0}
    }
    /// Next potentially matching belief in original monotonic slot order.
    /// Both polarities are considered; the full query unifier still decides.
    pub fn next_query_candidate(&self,query:&Atom,at:usize)->Option<usize>{
        let mut rows=self.read_candidates(query);rows.a=rows.left.partition_point(|slot|*slot<at);rows.b=rows.right.partition_point(|slot|*slot<at);rows.next()
    }
    /// Reuse the resident exact source-dependency index without rebuilding
    /// it during a conversational read. None requires an independent
    /// resumable source/rule search; an empty complete posting is distinct.
    pub fn source_dependency_postings(&self,source:&str)->Option<&[usize]>{self.dependency_index.as_ref()?.source_slots(source)}
    /// Exact resident premise-signature posting in source rule order.
    /// This is a retrieval optimization only; downstream proof binding
    /// and polarity/authority tests still apply.
    pub fn rule_premise_postings(&self,atom:&Atom)->Option<&[(usize,usize)]>{self.rule_anchor_index.as_ref().map(|index|index.get(&atom.index_key()).map(Vec::as_slice).unwrap_or(&[]))}
    /// Read-only predicate/arity candidates, both polarities, with actual
    /// valid nonconditional witness identity. This is retrieval, not proof.
    pub fn live_relation_beliefs(&self,predicate:&str,arity:usize,time:Option<i64>)->impl Iterator<Item=&Belief>{
        let a=format!("false:{arity}:{predicate}");let b=format!("true:{arity}:{predicate}");
        let slots=ReadSlots{left:self.index.get(&a).map(Vec::as_slice).unwrap_or(&[]),right:self.index.get(&b).map(Vec::as_slice).unwrap_or(&[]),a:0,b:0};
        slots.filter_map(move|i|self.beliefs.get(i).and_then(Option::as_ref)).filter(move|b|!b.epistemic.conditional()&&b.valid.contains(time))
    }
    /// Cheap exact existence of either supported polarity for a complete
    /// query role pattern. No proof receipts or answers are materialized.
    pub fn has_live_query_witness(&self,query:&Atom,time:Option<i64>)->Result<bool,String>{
        let opposite=query.opposite();for slot in self.read_candidates(query){let Some(b)=self.beliefs.get(slot).and_then(Option::as_ref)else{continue;};if b.epistemic.conditional()||!b.valid.contains(time){continue;}let pattern=if b.atom.negative==query.negative{query}else{&opposite};if unify_atom(pattern,&b.atom,&mut Bindings::new())?{return Ok(true);}}Ok(false)
    }
    pub fn query(&self,query:&Atom,time:Option<i64>)->Result<Value,String>{
        query.validate(false)?;let mut answers=Vec::new();let mut negative=Vec::new();let mut conditional=Vec::new();let opposite=query.opposite();
        for slot in self.read_candidates(query){let Some(b)=self.beliefs.get(slot).and_then(Option::as_ref)else{continue;};if !b.valid.contains(time){continue;}
            let same=b.atom.negative==query.negative;let mut bindings=Bindings::new();let pattern=if same{query}else{&opposite};
            if unify_atom(pattern,&b.atom,&mut bindings)?{let row=json!({"belief":b.id,"atom":b.atom,"bindings":bindings,"sources":b.sources,"epistemic":b.epistemic,"valid":b.valid,"supportsRequestedPolarity":same});
                if b.epistemic.conditional(){conditional.push(row);}else if same{answers.push(row);}else{negative.push(row);}
            }
        }
        let grounded=query.arguments.iter().all(|v|variables(v).is_empty());
        let status=if !grounded{"bindings"}else{match(answers.is_empty(),negative.is_empty()){(false,false)=>"inconsistent",(false,true)=>"supported",(true,false)=>"refuted",(true,true)=>if conditional.is_empty(){"unknown"}else{"conditional"}}};
        Ok(json!({"query":query,"status":status,"positive":answers,"negative":negative,"conditional":conditional,"closureComplete":self.query_complete(std::slice::from_ref(query)),"absenceIsFalse":false,"independentProofReplayRequired":true}))
    }
    /// Remove dependencies and their derived closure without rerunning surviving proofs.
    fn append_rules(&mut self,new_rules:Vec<Rule>)->Result<(),String>{self.wire_extent.take();
        if new_rules.is_empty(){return Ok(());}
        let first=self.rules.len();let cutoff=self.beliefs.len();self.rule_seed_cuts.resize(first,None);
        self.rule_seed_cuts.extend(std::iter::repeat_n(Some(cutoff),new_rules.len()));self.rules.extend(new_rules);
        // Every existing exact matching source pivot is admitted once for a
        // new rule. Pending older deltas will skip this already seeded scope;
        // future source slots continue through the ordinary indexed agenda.
        if let Some(index)=self.rule_anchor_index.as_mut(){for (i,rule) in self.rules.iter().enumerate().skip(first){for (p,atom) in rule.premises.iter().enumerate(){index.entry(atom.index_key()).or_default().push((i,p));}}}
        for rule_index in first..self.rules.len(){let rule=&self.rules[rule_index];
            if rule.premises.is_empty(){self.joins.push_back(Join::empty(rule_index,self.delta_join_profile));}
            for (p,pattern) in rule.premises.iter().enumerate(){let rows=candidate_slots(&self.index,&self.scalar_index,self.scalar_join_profile,pattern,&Bindings::new());
                for &slot in rows{let Some(b)=self.beliefs.get(slot).and_then(Option::as_ref)else{continue};let mut bindings=Bindings::new();
                    if unify_atom(pattern,&b.atom,&mut bindings)?{self.joins.push_back(Join::anchored(rule_index,rule.premises.len(),p,slot,bindings,self.delta_join_profile));}
                }
            }
        }
        Ok(())
    }
    /// Conversation deletion removes the original values and learned dependent beliefs.
    pub fn revise(&mut self,remove_sources:&BTreeSet<String>,remove_rules:&BTreeSet<String>,facts:Vec<Fact>,rules:Vec<Rule>)->Result<Value,String>{self.wire_extent.take();
        self.finish_focus();
        for f in &facts{validate_fact(f)?;}for r in &rules{validate_rule(r)?;}
        if remove_sources.iter().chain(remove_rules).any(String::is_empty){return Err("E_PROVENANCE: nonempty retracted source and rule identities".into());}
        let mut fact_ids=self.bases.iter().filter(|f|!f.sources.iter().any(|s|remove_sources.contains(s))).map(|f|f.id.clone()).collect::<BTreeSet<_>>();
        for f in &facts{if !fact_ids.insert(f.id.clone()){return Err("E_ID: replacement fact needs explicit source retraction or a new identity".into());}}
        let mut rule_ids=self.rules.iter().filter(|r|!remove_rules.contains(&r.id)&&!r.sources.iter().any(|s|remove_sources.contains(s))).map(|r|r.id.clone()).collect::<BTreeSet<_>>();
        for r in &rules{if !rule_ids.insert(r.id.clone()){return Err("E_ID: replacement rule requires explicit retraction".into());}}
        if self.complete(){self.delta_join_profile=true;}
        // Most ordinary cognition updates add new observations or freshly
        // acquired rules. Do not rebuild every surviving belief index,
        // rebase every pending join, or reconstruct the existing closure
        // for an append. Actual removals use the dependency-aware path below.
        if remove_sources.is_empty()&&remove_rules.is_empty(){
            for f in facts{self.insert(Self::from_fact(&f))?;self.bases.push(f);}
            self.append_rules(rules)?;
            self.revision=semantic_inputs_revision(&self.bases,&self.rules)?;
            self.revision_number+=1;return Ok(json!({"removedBeliefSlots":[],"remainingBeliefs":self.keys.len(),"revision":self.revision,"previousProofsPreserved":true,"incrementalAppendWithoutReindexing":true}));
        }
        self.bases.retain(|f|!f.sources.iter().any(|s|remove_sources.contains(s)));
        if self.dependency_index.is_none(){self.dependency_index=Some(super::delta_join::DependencyIndex::build(&self.beliefs));}
        let indexed=self.dependency_index.as_ref().and_then(|i|i.invalidated(remove_sources,remove_rules));
        let used_reverse_dependencies=indexed.is_some();
        let removed_set=indexed.unwrap_or_else(||self.beliefs.iter().enumerate().filter_map(|(i,b)|b.as_ref().filter(|v|!v.sources.is_disjoint(remove_sources)||!v.rules_used.is_disjoint(remove_rules)).map(|_|i)).collect());
        let mut removed_beliefs=Vec::new();for &i in &removed_set{if let Some(b)=self.beliefs.get_mut(i).and_then(Option::take){removed_beliefs.push((i,b));}}
        let removals=removed_beliefs.iter().map(|(i,_)|*i).collect::<Vec<_>>();
        let old_rules=self.rules.clone();self.rules.retain(|r|!remove_rules.contains(&r.id)&&!r.sources.iter().any(|s|remove_sources.contains(s)));
        let old_to_new=old_rules.iter().map(|r|self.rules.iter().position(|v|v.id==r.id)).collect::<Vec<_>>();
        let old_cuts=std::mem::take(&mut self.rule_seed_cuts);self.rule_seed_cuts=vec![None;self.rules.len()];for (old,new) in old_to_new.iter().enumerate(){if let Some(new)=new{self.rule_seed_cuts[*new]=old_cuts.get(old).copied().flatten();}}

        self.joins.retain_mut(|j|{let Some(next)=old_to_new.get(j.rule).copied().flatten()else{return false};
            // Rebase a paused scan after earlier indexed candidates are deleted.
            if j.remaining.is_none(){if let Some(pattern)=old_rules[j.rule].premises.get(j.premise){
                let previous=candidate_slots(&self.index,&self.scalar_index,self.scalar_join_profile,pattern,&j.bindings);
                j.candidate=previous.iter().take(j.candidate).filter(|&&slot|self.beliefs.get(slot).is_some_and(Option::is_some)).count();
            }}j.rule=next;
            j.support.iter().filter(|&&i|i!=usize::MAX).all(|&i|self.beliefs.get(i).is_some_and(Option::is_some))});
        if let Some(mut seed)=self.seed.take(){if let Some(next)=old_to_new.get(seed.rule).copied().flatten(){seed.rule=next;self.seed=Some(seed);}else if self.beliefs.get(seed.fact).is_some_and(Option::is_some){self.deltas.push_front(seed.fact);}}
        self.deltas.retain(|&i|self.beliefs.get(i).is_some_and(Option::is_some));
        // A retraction edits only affected postings; all other source
        // witness indices and already verified proof DAGs remain in place.
        // Old ordinal cursors were rebased against the original postings
        // above, while new monotonic slot cursors need no reassignment.
        let mut predicates=BTreeSet::new();let mut scalar_keys=BTreeSet::new();
        for (_,belief) in &removed_beliefs{self.keys.remove(&belief.key()?);predicates.insert(belief.atom.index_key());if self.scalar_join_profile==1{for(i,v)in belief.atom.arguments.iter().enumerate(){if let Some(key)=scalar_key(&belief.atom,i,v){scalar_keys.insert(key);}}}}
        for key in predicates{if let Some(v)=self.index.get_mut(&key){v.retain(|i|!removed_set.contains(i));if v.is_empty(){self.index.remove(&key);}}}
        for key in scalar_keys{if let Some(v)=self.scalar_index.get_mut(&key){v.retain(|i|!removed_set.contains(i));if v.is_empty(){self.scalar_index.remove(&key);}}}
        if let Some(index)=self.exact_term_index.as_mut(){index.remove(&removed_beliefs,&removed_set);}
        if let Some(index)=self.dependency_index.as_mut(){index.remove(&removed_beliefs,&removed_set);}
        self.rule_anchor_index=None;
        // All retained and incoming identities were validated together
        // before any mutation above. Re-scanning the growing vectors for
        // each accepted item was quadratic without adding any protection.
        for f in facts{self.insert(Self::from_fact(&f))?;self.bases.push(f);}
        self.append_rules(rules)?;
        self.revision=semantic_inputs_revision(&self.bases,&self.rules)?;
        self.revision_number+=1;Ok(json!({"removedBeliefSlots":removals,"remainingBeliefs":self.keys.len(),"revision":self.revision,"previousProofsPreserved":true,"reverseSourceDependencySelection":used_reverse_dependencies,"unaffectedPostingIndexesPreserved":true}))
    }
    pub fn validate_resume(&self)->Result<(),String>{
        if !matches!((self.schema.as_str(),self.scalar_join_profile),
            ("asterion.control.semantic-continuation/1",0)|("asterion.control.semantic-continuation/2",1)){
            return Err("E_VERSION: semantic continuation".into());
        }
        if self.revision!=semantic_inputs_revision(&self.bases,&self.rules)?{return Err("E_REVISION: semantic source identity changed".into());}
        let mut ids=BTreeSet::new();for f in &self.bases{validate_fact(f)?;if !ids.insert(&f.id){return Err("E_ID: checkpoint duplicate source fact".into());}}
        let mut ids=BTreeSet::new();for r in &self.rules{validate_rule(r)?;if !ids.insert(&r.id){return Err("E_ID: checkpoint duplicate rule".into());}}
        for (slot,b) in self.beliefs.iter().enumerate(){if let Some(b)=b{
            b.atom.validate(true)?;b.valid.validate()?;
            if b.sources.is_empty()||b.sources.iter().any(String::is_empty){return Err("E_PROVENANCE: checkpoint belief source dependencies".into());}
            if b.parents.iter().any(|&p|p>=slot||!self.beliefs.get(p).is_some_and(Option::is_some)){return Err("E_CONTINUATION: checkpoint proof dependency".into());}
            if self.keys.get(&b.key()?)!=Some(&slot)||!self.index.get(&b.atom.index_key()).is_some_and(|rows|rows.binary_search(&slot).is_ok()){return Err("E_CONTINUATION: checkpoint belief index".into());}
            if self.scalar_join_profile==1{for(position,value)in b.atom.arguments.iter().enumerate(){
                if let Some(key)=scalar_key(&b.atom,position,value){if !self.scalar_index.get(&key).is_some_and(|rows|rows.binary_search(&slot).is_ok()){
                    return Err("E_CONTINUATION: checkpoint missing scalar witness".into());
                }}
            }}
        }}
        for(key,slots)in &self.index{
            if slots.windows(2).any(|w|w[0]>=w[1]){return Err("E_CONTINUATION: checkpoint unordered belief index".into());}
            for &slot in slots{let b=self.beliefs.get(slot).and_then(Option::as_ref).ok_or("E_CONTINUATION: checkpoint stale index")?;
                if b.atom.index_key()!=*key{return Err("E_CONTINUATION: checkpoint mismatched belief index".into());}
            }
        }
        if self.scalar_join_profile==1{for(key,slots)in &self.scalar_index{
            if slots.windows(2).any(|w|w[0]>=w[1]){return Err("E_CONTINUATION: unordered scalar witness index".into());}
            for &slot in slots{
                let b=self.beliefs.get(slot).and_then(Option::as_ref).ok_or("E_CONTINUATION: stale scalar witness")?;
                if !b.atom.arguments.iter().enumerate().any(|(position,value)|scalar_key(&b.atom,position,value).as_ref()==Some(key)){
                    return Err("E_CONTINUATION: mismatched scalar witness index".into());
                }
            }
        }}
        if self.rule_seed_cuts.len()>self.rules.len()||self.rule_seed_cuts.iter().flatten().any(|&cut|cut>self.beliefs.len())||self.seed.as_ref().is_some_and(|s|s.fact>=self.beliefs.len())||self.deltas.iter().any(|&i|i>=self.beliefs.len()){
            return Err("E_CONTINUATION: fact cursor".into());
        }
        for j in &self.joins{let r=self.rules.get(j.rule).ok_or("E_CONTINUATION: rule cursor")?;
            if j.premise>r.premises.len()||j.support.len()!=r.premises.len()||j.anchor.is_some_and(|a|a>=r.premises.len())||j.remaining.as_ref().is_some_and(|rows|{rows.len()+j.premise!=r.premises.len()||rows.iter().any(|&p|p>=r.premises.len()||j.support[p]!=usize::MAX)||rows.iter().collect::<BTreeSet<_>>().len()!=rows.len()||j.selected.is_some_and(|p|!rows.contains(&p))||j.anchor.zip(j.pivot).is_some_and(|(a,pivot)|j.support[a]!=pivot||j.support.iter().enumerate().any(|(i,&slot)|slot!=usize::MAX&&!super::delta_join::owns_slot(pivot,a,i,slot)))})||j.remaining.is_none()&&(j.pivot.is_some()||j.selected.is_some()){
                return Err("E_CONTINUATION: join cursor".into());
            }
        }
        Ok(())
    }
}

/// Replay one certificate using independently supplied roots and already verified
/// parents. Producer labels, bindings and source sets have no evidentiary authority.
pub(super) fn replay_belief(facts:&[Fact],rules:&[Rule],verified:&[Option<Belief>],index:usize,b:&Belief)->Result<Belief,String>{
    let expected=if let Some(rule_id)=&b.rule{
        let rule=rules.iter().find(|r|r.id==*rule_id).ok_or("E_PROOF: independent rule missing")?;
        if b.parents.len()!=rule.premises.len(){return Err("E_PROOF: every premise requires a prior witness".into());}
        let mut sources=rule.sources.iter().cloned().collect::<BTreeSet<_>>();let mut bases=BTreeSet::new();let mut used=BTreeSet::from([rule.id.clone()]);
        let mut valid=Interval::default();let mut conditional=rule.epistemic.conditional();let mut bindings=Bindings::new();
        for(premise,&parent)in rule.premises.iter().zip(&b.parents){if parent>=index{return Err("E_PROOF: forward or cyclic witness".into());}
            let parent=verified.get(parent).and_then(Option::as_ref).ok_or("E_PROOF: missing parent")?;
            if !unify_atom(premise,&parent.atom,&mut bindings)?{return Err("E_PROOF: inconsistent premise binding".into());}
            sources.extend(parent.sources.iter().cloned());bases.extend(parent.bases.iter().cloned());used.extend(parent.rules_used.iter().cloned());conditional|=parent.epistemic.conditional();
            valid=valid.intersect(&parent.valid).ok_or("E_PROOF: disjoint temporal evidence")?;
        }
        let atom=substitute_atom(&rule.conclusion,&bindings)?;atom.validate(true)?;
        let mut out=Belief{id:String::new(),atom,epistemic:if conditional{Epistemic::Hypothesis}else{Epistemic::Inferred},sources,bases,rules_used:used,valid,rule:Some(rule.id.clone()),parents:b.parents.clone(),bindings};out.id=out.key()?;out
    }else{let fact=facts.iter().find(|f|f.id==b.id).ok_or("E_PROOF: independent source observation missing")?;ReasonState::from_fact(fact)};
    if expected.id!=b.id||expected.atom!=b.atom||expected.sources!=b.sources||expected.bases!=b.bases||expected.rules_used!=b.rules_used||expected.valid!=b.valid||expected.epistemic!=b.epistemic||expected.parents!=b.parents||expected.bindings!=b.bindings{
        return Err("E_PROOF: candidate evidence or conclusion disagrees with independent replay".into());
    }
    Ok(expected)
}
/// Synchronous core for already admitted internal callers. The dispatch API uses
/// a renewable independent replay cursor instead of rechecking earlier proofs.
pub fn verify(facts:&[Fact],rules:&[Rule],beliefs:&[Option<Belief>],cancel:&AtomicBool)->Result<Value,String>{
    let mut verified=Vec::<Option<Belief>>::with_capacity(beliefs.len());let mut derived=0;
    let mut source_ids=BTreeSet::new();for f in facts{validate_fact(f)?;if !source_ids.insert(&f.id){return Err("E_ID: verifier duplicate source fact".into());}}
    let mut rule_ids=BTreeSet::new();for r in rules{validate_rule(r)?;if !rule_ids.insert(&r.id){return Err("E_ID: verifier duplicate rule".into());}}
    for(index,item)in beliefs.iter().enumerate(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: semantic proof replay".into());}
        let next=if let Some(b)=item{let out=replay_belief(facts,rules,&verified,index,b)?;derived+=usize::from(out.rule.is_some());Some(out)}else{None};verified.push(next);
    }
    Ok(json!({"verified":true,"beliefs":verified.iter().flatten().count(),"derived":derived,"scope":"exact structural derivations from supplied trusted observations and rules","sourceTruthIndependentlyEstablished":false}))
}

/// Count native continuation bytes without allocating a speculative full
/// serialization. Memory admission and source proof verification remain
/// unchanged; only the temporary transport copy is removed.
fn reason_extent(state:&ReasonState)->Result<u64,String>{
 if let Some(size)=state.wire_extent.get(){return Ok(*size);}
 struct Count(u64);impl std::io::Write for Count{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0=self.0.checked_add(bytes.len()as u64).ok_or_else(||std::io::Error::other("semantic extent overflow"))?;Ok(bytes.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}
 let mut count=Count(0);serde_json::to_writer(&mut count,state).map_err(|e|e.to_string())?;let _=state.wire_extent.set(count.0);Ok(count.0)
}
impl ReasonState{
 pub(in crate::cognition) fn exact_wire_extent(&self)->Result<u64,String>{reason_extent(self)}
 /// Internal working cognition advances the already admitted exact state
 /// directly. Derived term/dependency indexes survive between ordinary
 /// interaction transitions, rather than being rebuilt after a JSON copy.
 /// Public checkpoints still undergo full source and cursor validation.
 pub fn advance_native(&mut self,maximum:u64,memory:u64,requested:&[Atom],cancel:&AtomicBool)->Result<Value,String>{
  if memory==0{return Err("E_TYPE: positive native reason memory grant".into());}
  for a in requested{a.validate(false)?;}
  let initial=reason_extent(self)?;let start=self.work;let mut reason="work-grant".to_owned();let mut blocked=false;
  let demand=(!requested.is_empty()).then(||super::demand::Demand::compile(requested,&self.rules));
  let is_complete=|state:&ReasonState|demand.as_ref().map_or_else(||state.complete(),|d|state.demand_complete(d));
  let mut admission=initial.saturating_mul(8);if let Some(d)=&demand{self.start_focus(d);}
  while self.work-start<maximum&&!is_complete(self){
   if cancel.load(Ordering::Acquire){reason="cancelled".into();break;}
   let runtime_index=self.exact_term_index.as_ref().map(super::delta_join::TermIndex::bytes).unwrap_or(0).saturating_add(self.dependency_index.as_ref().map(super::delta_join::DependencyIndex::bytes).unwrap_or(0));if admission.saturating_add(runtime_index)>memory{reason="memory-grant".into();break;}
   let before=self.beliefs.len();let jobs=self.join_pending();
   if let Err(error)=self.step_selected(demand.as_ref()){blocked=!error.starts_with("E_RESOURCE")&&!error.starts_with("E_LIMIT");reason=error;break;}
   if self.beliefs.len()>before{if let Some(b)=self.beliefs.last().and_then(Option::as_ref){admission=admission.saturating_add(serde_json::to_vec(b).map_err(|e|e.to_string())?.len()as u64*16+1024);}}
   if self.join_pending()>jobs{admission=admission.saturating_add((self.join_pending()-jobs)as u64*2048);}
  }
  self.finish_focus();let complete=is_complete(self);let used=self.work-start;
  Ok(json!({"state":if complete{"complete"}else if blocked{"blocked"}else{"suspended"},"complete":complete,"globalClosureComplete":self.complete(),"queryScopedClosureComplete":if demand.is_some(){Some(complete)}else{None},"objectiveComplete":false,"suspensionReason":if complete{Value::Null}else{json!(reason)},
   "progress":{"workThisGrant":used,"workTotal":self.work,"beliefs":self.keys.len(),"pending":self.pending(),"previousWorkReplayed":0,"sourceIndexedDeltaPivots":self.delta_join_profile,"actualDemandRelevantRuleCount":demand.as_ref().map(|d|d.rules.len()),"actualDemandPremiseRelationCount":demand.as_ref().map(|d|d.pending_premise_relations.len()),"redundantDerivedProofsAvoided":self.redundant_derived_proofs_avoided,"derivedExactTermIndexBytes":self.exact_term_index.as_ref().map(super::delta_join::TermIndex::bytes).unwrap_or(0),"actualDirectNativeWorkingStateAdvanced":true},
   "independentQualification":false,"continuationAuthority":"trusted-host-owned-checkpoint; untrusted imports require independent proof replay"}))
 }
}

pub fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let operation=q["operation"].as_str().ok_or("E_TYPE: semantic operation")?;
    if operation=="cognition.semantic.verify"{return super::proof::execute(q,cancel);}
    let mut state=if let Some(checkpoint)=q.get("checkpoint"){
        let s:ReasonState=decode(checkpoint,"semantic checkpoint")?;s.validate_resume()?;s
    }else{ReasonState::new(decode(&q["facts"],"facts")?,decode(q.get("rules").unwrap_or(&json!([])),"rules")?)?};
    let mut revision_receipt=Value::Null;
    if operation=="cognition.semantic.revise"{
        let remove_sources:BTreeSet<String>=decode(q.get("removeSources").unwrap_or(&json!([])),"removeSources")?;
        let remove_rules:BTreeSet<String>=decode(q.get("removeRules").unwrap_or(&json!([])),"removeRules")?;
        revision_receipt=state.revise(&remove_sources,&remove_rules,decode(q.get("addFacts").unwrap_or(&json!([])),"addFacts")?,decode(q.get("addRules").unwrap_or(&json!([])),"addRules")?)?;
    }
    let maximum=q.get("workGrant").map_or(Ok(10000),|v|v.as_u64().ok_or("E_TYPE: workGrant"))?;
    let memory=q.get("memoryBytes").map_or(Ok(64u64<<20),|v|v.as_u64().filter(|&n|n>0).ok_or("E_TYPE: positive memoryBytes"))?;
    let requested:Vec<Atom>=q.get("demandAtoms").map(|v|decode(v,"exact semantic demand atoms")).transpose()?.unwrap_or_default();
    let mut result=state.advance_native(maximum,memory,&requested,cancel)?;
    result["query"]=if let Some(v)=q.get("query"){state.query(&decode(v,"query")?,q["time"].as_i64())?}else{Value::Null};
    result["revision"]=revision_receipt;
    result["checkpoint"]=json!(state);
    Ok(result)
}

#[cfg(test)]mod tests{
    use super::*;
    fn atom(p:&str,args:Value)->Atom{decode(&json!({"predicate":p,"arguments":args}),"atom").unwrap()}
    fn observation(id:&str,p:&str,args:Value,source:&str)->Fact{Fact{id:id.into(),atom:atom(p,args),epistemic:Epistemic::Observed,sources:vec![source.into()],valid:Interval::default()}}
    fn fixture()->(Vec<Fact>,Vec<Rule>){
        let f=vec![observation("a","linked",json!([{"id":"A"},{"id":"B"}]),"project/one"),observation("b","linked",json!([{"id":"B"},{"id":"C"}]),"project/two")];
        let r=vec![Rule{id:"transitive".into(),premises:vec![atom("linked",json!([{"var":"x"},{"var":"y"}])),atom("linked",json!([{"var":"y"},{"var":"z"}]))],conclusion:atom("linked",json!([{"var":"x"},{"var":"z"}])),sources:vec!["spec/relation".into()],epistemic:Epistemic::Trusted}];(f,r)
    }
    #[test]fn one_step_restart_matches_full_and_replays_independently(){
        let(f,r)=fixture();let stop=AtomicBool::new(false);let mut s=ReasonState::new(f.clone(),r.clone()).unwrap();let mut steps=0;
        while !s.complete(){s.step().unwrap();s=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();steps+=1;assert!(steps<1000);}
        assert_eq!(s.query(&atom("linked",json!([{"id":"A"},{"id":"C"}])),None).unwrap()["status"],"supported");
        assert_eq!(verify(&f,&r,&s.beliefs,&stop).unwrap()["verified"],true);
        let mut forged=s.beliefs.clone();for b in forged.iter_mut().flatten(){if b.rule.is_some(){b.atom.arguments[1]=json!({"id":"Invented"});break;}}
        assert!(verify(&f,&r,&forged,&stop).is_err());
    }
    #[test]fn deletion_retracts_dependent_proof_and_preserves_independent_evidence(){
        let(f,r)=fixture();let mut s=ReasonState::new(f,r).unwrap();while s.step().unwrap(){}
        s.revise(&BTreeSet::from(["project/two".into()]),&BTreeSet::new(),vec![],vec![]).unwrap();
        assert_eq!(s.query(&atom("linked",json!([{"id":"A"},{"id":"C"}])),None).unwrap()["status"],"unknown");
        assert_eq!(s.query(&atom("linked",json!([{"id":"A"},{"id":"B"}])),None).unwrap()["status"],"supported");
        assert!(!serde_json::to_string(&s).unwrap().contains("project/two"));
    }
    #[test]fn contradiction_is_local_and_hypotheses_do_not_become_observations(){
        let mut f=observation("f","ready",json!(["device"]),"sensor");let mut g=f.clone();g.id="g".into();g.atom.negative=true;
        let mut h=f.clone();h.id="h".into();h.atom.predicate="imagined".into();h.epistemic=Epistemic::Hypothesis;
        f.valid=Interval{from:Some(1),until:Some(4)};g.valid=f.valid.clone();
        let mut s=ReasonState::new(vec![f,g,h],vec![]).unwrap();while s.step().unwrap(){}
        assert_eq!(s.query(&atom("ready",json!(["device"])),Some(2)).unwrap()["status"],"inconsistent");
        assert_eq!(s.query(&atom("ready",json!(["device"])),Some(4)).unwrap()["status"],"unknown");
        assert_eq!(s.query(&atom("unrelated",json!(["device"])),None).unwrap()["status"],"unknown");
        assert_eq!(s.query(&atom("imagined",json!(["device"])),None).unwrap()["status"],"conditional");
    }
    #[test]fn indexed_rule_closure_preserves_proofs_across_source_retraction(){
        let mut facts=Vec::new();
        for i in 0..80{
            let file=format!("file-{i}");
            facts.push(observation(&format!("declare-{i}"),"declares",json!([file,format!("symbol-{i}")]),&format!("declaration-source-{i}")));
            facts.push(observation(&format!("locate-{i}"),"path",json!([file,format!("src/{i}.rs")]),&format!("path-source-{i}")));
        }
        let rules=vec![Rule{id:"source-link".into(),premises:vec![atom("declares",json!([{"var":"file"},{"var":"symbol"}])),atom("path",json!([{"var":"file"},{"var":"path"}]))],
            conclusion:atom("location",json!([{"var":"symbol"},{"var":"path"}])),sources:vec!["original-rule".into()],epistemic:Epistemic::Trusted}];
        let mut fast=ReasonState::new(facts.clone(),rules.clone()).unwrap();
        let mut legacy=fast.clone();legacy.schema="asterion.control.semantic-continuation/1".into();legacy.scalar_join_profile=0;legacy.scalar_index.clear();
        while fast.step().unwrap(){}while legacy.step().unwrap(){}
        let conclusions=|state:&ReasonState|state.beliefs.iter().flatten().filter(|b|b.rule.is_some()).map(|b|b.atom.key()).collect::<BTreeSet<_>>();
        assert_eq!(conclusions(&fast),conclusions(&legacy));assert_eq!(conclusions(&fast).len(),80);
        assert!(fast.work*3<legacy.work,"indexed {}, legacy {}",fast.work,legacy.work);
        let stop=AtomicBool::new(false);assert_eq!(verify(&facts,&rules,&fast.beliefs,&stop).unwrap()["verified"],true);
        let mut interrupted=ReasonState::new(facts,rules.clone()).unwrap();
        for _ in 0..500{if !interrupted.step().unwrap(){break;}}
        interrupted=serde_json::from_str(&serde_json::to_string(&interrupted).unwrap()).unwrap();
        interrupted.validate_resume().unwrap();
        interrupted.revise(&BTreeSet::from(["path-source-0".into()]),&BTreeSet::new(),vec![],vec![]).unwrap();
        interrupted.validate_resume().unwrap();while interrupted.step().unwrap(){}
        assert_eq!(conclusions(&interrupted).len(),79);
        assert_eq!(interrupted.query(&atom("location",json!(["symbol-0","src/0.rs"])),None).unwrap()["status"],"unknown");
        assert_eq!(verify(&interrupted.bases,&rules,&interrupted.beliefs,&stop).unwrap()["verified"],true);
    }
}
