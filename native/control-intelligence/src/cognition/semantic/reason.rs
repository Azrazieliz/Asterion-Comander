//! Incremental structural inference with explicit negative evidence and source dependencies.
//! Every agenda cursor is serialized. Resource suspension never means false or complete.
use super::terms::{variables, substitute_atom, unify_atom, Atom, Bindings};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};

fn digest(domain:&str,value:&Value)->Result<String,String>{asterion_store::operative::digest(domain,value).map_err(|e|e.to_string())}
fn decode<T:serde::de::DeserializeOwned>(v:&Value,name:&str)->Result<T,String>{serde_json::from_value(v.clone()).map_err(|e|format!("E_TYPE: {name}: {e}"))}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="lowercase")]
pub enum Epistemic { Observed, Trusted, Acquired, Hypothesis, Assumption, Inferred }
impl Default for Epistemic{fn default()->Self{Self::Hypothesis}}
impl Epistemic {pub fn conditional(&self)->bool{matches!(self,Self::Hypothesis|Self::Assumption)}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,Default)]
#[serde(deny_unknown_fields)]
pub struct Interval {#[serde(default)]pub from:Option<i64>,#[serde(default)]pub until:Option<i64>}
impl Interval{
    fn validate(&self)->Result<(),String>{if self.from.zip(self.until).is_some_and(|(a,z)|a>=z){Err("E_TIME: half-open nonempty validity interval".into())}else{Ok(())}}
    fn intersect(&self,other:&Self)->Option<Self>{
        let from=match(self.from,other.from){(Some(a),Some(b))=>Some(a.max(b)),(a,b)=>a.or(b)};
        let until=match(self.until,other.until){(Some(a),Some(b))=>Some(a.min(b)),(a,b)=>a.or(b)};
        let v=Self{from,until};if v.validate().is_ok(){Some(v)}else{None}
    }
    pub fn contains(&self,time:Option<i64>)->bool{time.is_none_or(|t|self.from.is_none_or(|a|t>=a)&&self.until.is_none_or(|z|t<z))}
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fact {
    pub id:String,pub atom:Atom,
    #[serde(default)]pub epistemic:Epistemic,
    pub sources:Vec<String>,
    #[serde(default)]pub valid:Interval,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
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
struct Join {
    rule:usize,premise:usize,candidate:usize,anchor:Option<usize>,bindings:Bindings,support:Vec<usize>,
    // Older continuations count rows in the predicate posting. New scans use
    // stable belief slots, so a more selective argument posting can be chosen
    // after each yield without replaying or skipping a possible witness.
    #[serde(default)] slot_cursor:Option<usize>,
    // Every support tuple has one greatest slot and one first occurrence of
    // that slot. Only that delta seed constructs the tuple. This is exact
    // semi-naive enumeration, not a heuristic on plausibility or confidence.
    #[serde(default)] delta_bound:Option<usize>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Seed {fact:usize,rule:usize,premise:usize}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct ReasonState {
    pub schema:String,pub revision:String,pub bases:Vec<Fact>,pub rules:Vec<Rule>,
    pub beliefs:Vec<Option<Belief>>,index:BTreeMap<String,Vec<usize>>,keys:BTreeMap<String,usize>,
    deltas:VecDeque<usize>,seed:Option<Seed>,joins:VecDeque<Join>,
    pub work:u64,pub revision_number:u64,
    #[serde(default)] rule_index:BTreeMap<String,Vec<(usize,usize)>>,
    #[serde(default)] argument_index:BTreeMap<String,Vec<usize>>,
    #[serde(default)] index_profile:u8,
    #[serde(default)] rule_matches:u64,
    #[serde(default)] candidate_matches:u64,
    #[serde(default)] duplicate_proofs:u64,
}
fn argument_key(atom:&Atom,position:usize)->Result<String,String>{
    serde_json::to_string(&(atom.index_key(),position,&atom.arguments[position])).map_err(|e|e.to_string())
}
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
pub(super) fn validate_fact(f:&Fact)->Result<(),String>{
    if f.id.is_empty(){return Err("E_ID: source fact identity".into());}f.atom.validate(true)?;validate_sources(&f.sources)?;f.valid.validate()?;
    if matches!(f.epistemic,Epistemic::Inferred){return Err("E_PROVENANCE: source facts cannot self-certify inferred proofs".into());}Ok(())
}
impl ReasonState{
    pub fn new(facts:Vec<Fact>,rules:Vec<Rule>)->Result<Self,String>{
        let mut ids=BTreeSet::new();for f in &facts{validate_fact(f)?;if !ids.insert(&f.id){return Err("E_ID: duplicate fact".into());}}
        let mut ids=BTreeSet::new();for r in &rules{validate_rule(r)?;if !ids.insert(&r.id){return Err("E_ID: duplicate rule".into());}}
        let revision=digest("control.semantic.inputs",&json!({"facts":facts,"rules":rules}))?;
        let mut s=Self{schema:"asterion.control.semantic-continuation/1".into(),revision,bases:facts.clone(),rules,
            beliefs:vec![],index:BTreeMap::new(),keys:BTreeMap::new(),deltas:VecDeque::new(),seed:None,joins:VecDeque::new(),work:0,revision_number:0,
            rule_index:BTreeMap::new(),argument_index:BTreeMap::new(),index_profile:1,rule_matches:0,candidate_matches:0,duplicate_proofs:0};
        s.rebuild_rule_index();
        for f in facts{s.insert(Self::from_fact(&f))?;}
        for (i,r)in s.rules.iter().enumerate(){if r.premises.is_empty(){s.joins.push_back(Join{rule:i,premise:0,candidate:0,anchor:None,bindings:Bindings::new(),support:vec![],slot_cursor:Some(0),delta_bound:None});}}
        Ok(s)
    }
    fn rebuild_rule_index(&mut self){
        self.rule_index.clear();
        for (r,rule) in self.rules.iter().enumerate(){for(p,atom)in rule.premises.iter().enumerate(){
            self.rule_index.entry(atom.index_key()).or_default().push((r,p));
        }}
    }
    fn ensure_indexes(&mut self)->Result<(),String>{
        if self.index_profile==0{
            self.rebuild_rule_index();self.argument_index.clear();
            for(slot,belief)in self.beliefs.iter().enumerate(){if let Some(b)=belief{
                for position in 0..b.atom.arguments.len(){self.argument_index.entry(argument_key(&b.atom,position)?).or_default().push(slot);}
            }}
            // Legacy joins keep their exact original row cursors. No agenda,
            // proof or witness is deleted during the index migration.
            self.index_profile=1;
        }
        if self.index_profile!=1{return Err("E_VERSION: semantic index profile".into());}Ok(())
    }
    fn candidates<'a>(&'a self,pattern:&Atom,bindings:&Bindings)->Result<&'a [usize],String>{
        let grounded=substitute_atom(pattern,bindings)?;
        let mut rows=self.index.get(&pattern.index_key()).map(Vec::as_slice).unwrap_or(&[]);
        for (position,arg)in grounded.arguments.iter().enumerate(){if variables(arg).is_empty(){
            let posting=self.argument_index.get(&argument_key(&grounded,position)?).map(Vec::as_slice).unwrap_or(&[]);
            if posting.len()<rows.len(){rows=posting;}
        }}Ok(rows)
    }
    /// Necessary-condition witnesses for reasoning and authorized memory
    /// retrieval. Callers still unify each returned belief and apply time,
    /// epistemic and permission filters. Original continuations safely fall
    /// back to the full predicate posting until their next indexed transition.
    pub fn candidate_slots(&self,query:&Atom,bindings:&Bindings)->Result<&[usize],String>{
        query.validate(false)?;
        if self.index_profile==0{return Ok(self.index.get(&query.index_key()).map(Vec::as_slice).unwrap_or(&[]));}
        if self.index_profile!=1{return Err("E_VERSION: semantic index profile".into());}
        self.candidates(query,bindings)
    }
    fn from_fact(f:&Fact)->Belief{Belief{id:f.id.clone(),atom:f.atom.clone(),epistemic:f.epistemic.clone(),sources:f.sources.iter().cloned().collect(),bases:BTreeSet::from([f.id.clone()]),rules_used:BTreeSet::new(),valid:f.valid.clone(),rule:None,parents:vec![],bindings:Bindings::new()}}
    fn insert(&mut self,mut belief:Belief)->Result<bool,String>{
        let key=belief.key()?;if self.keys.contains_key(&key){self.duplicate_proofs=self.duplicate_proofs.saturating_add(1);return Ok(false);}
        if belief.rule.is_some(){belief.id=key.clone();}
        let slot=self.beliefs.len();self.index.entry(belief.atom.index_key()).or_default().push(slot);
        if self.index_profile==1{for position in 0..belief.atom.arguments.len(){self.argument_index.entry(argument_key(&belief.atom,position)?).or_default().push(slot);}}
        self.keys.insert(key,slot);self.beliefs.push(Some(belief));self.deltas.push_back(slot);Ok(true)
    }
    pub fn complete(&self)->bool{self.deltas.is_empty()&&self.seed.is_none()&&self.joins.is_empty()}
    pub fn pending(&self)->usize{self.deltas.len()+self.joins.len()+usize::from(self.seed.is_some())}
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
    /// A step consumes one agenda transition or one indexed candidate match.
    /// No earlier join is replayed when a resource grant is renewed.
    pub fn step(&mut self)->Result<bool,String>{
        self.ensure_indexes()?;
        let next_work=self.work.checked_add(1).ok_or("E_RESOURCE: semantic progress counter representation")?;
        if let Some(mut job)=self.joins.front().cloned(){
            let rule=self.rules.get(job.rule).ok_or("E_CONTINUATION: rule cursor")?;let mut next=Vec::new();
            if job.premise==rule.premises.len(){self.derive(job)?;}
            else if job.anchor==Some(job.premise){job.premise+=1;job.candidate=0;if job.slot_cursor.is_some(){job.slot_cursor=Some(0);}next.push(job);}
            else{
                let pattern=&rule.premises[job.premise];
                let candidate=if let Some(cursor)=job.slot_cursor{
                    let rows=self.candidates(pattern,&job.bindings)?;
                    rows.get(rows.partition_point(|&slot|slot<cursor)).copied().filter(|slot|job.delta_bound.is_none_or(|bound|*slot<=bound))
                }else{self.index.get(&pattern.index_key()).and_then(|v|v.get(job.candidate)).copied()};
                if let Some(slot)=candidate{
                    if job.slot_cursor.is_some(){job.slot_cursor=Some(slot.checked_add(1).ok_or("E_RESOURCE: semantic slot cursor")?);}
                    job.candidate=job.candidate.checked_add(1).ok_or("E_RESOURCE: semantic candidate cursor")?;
                    next.push(job.clone());
                    self.candidate_matches=self.candidate_matches.saturating_add(1);
                    if let Some(b)=self.beliefs.get(slot).and_then(Option::as_ref){let mut bindings=job.bindings.clone();
                        let canonical_delta=job.delta_bound.is_none_or(|bound|slot!=bound||job.anchor.is_none_or(|anchor|job.premise>anchor));
                        let temporal_overlap=job.support.iter().filter(|&&s|s!=usize::MAX).try_fold(b.valid.clone(),|interval,&s|self.beliefs.get(s).and_then(Option::as_ref).and_then(|prior|interval.intersect(&prior.valid))).is_some();
                        if canonical_delta&&temporal_overlap&&unify_atom(pattern,&b.atom,&mut bindings)?{
                            job.bindings=bindings;job.support[job.premise]=slot;job.premise+=1;job.candidate=0;if job.slot_cursor.is_some(){job.slot_cursor=Some(0);}next.push(job);
                        }
                    }
                }
            }
            self.joins.pop_front();self.joins.extend(next);
        }else if let Some(mut seed)=self.seed.clone(){
            if let Some(b)=self.beliefs.get(seed.fact).and_then(Option::as_ref){
                let entry=self.rule_index.get(&b.atom.index_key()).and_then(|entries|entries.get(entries.partition_point(|entry|*entry<(seed.rule,seed.premise)))).copied();
                if let Some((rule_index,premise))=entry{
                    let rule=&self.rules[rule_index];let pattern=&rule.premises[premise];let mut bindings=Bindings::new();
                        self.rule_matches=self.rule_matches.saturating_add(1);
                        if unify_atom(pattern,&b.atom,&mut bindings)?{
                            let mut support=vec![usize::MAX;rule.premises.len()];support[premise]=seed.fact;
                            self.joins.push_back(Join{rule:rule_index,premise:0,candidate:0,anchor:Some(premise),bindings,support,slot_cursor:Some(0),delta_bound:Some(seed.fact)});
                        }
                        seed.rule=rule_index;seed.premise=premise+1;
                    self.seed=Some(seed);
                }else{self.seed=None;}
            }else{self.seed=None;}
        }else if let Some(fact)=self.deltas.pop_front(){self.seed=Some(Seed{fact,rule:0,premise:0});}
        else{return Ok(false);}
        self.work=next_work;Ok(true)
    }
    pub fn query(&self,query:&Atom,time:Option<i64>)->Result<Value,String>{
        query.validate(false)?;let mut answers=Vec::new();let mut negative=Vec::new();let mut conditional=Vec::new();
        let opposite_query=query.opposite();let empty=Bindings::new();
        let positive_slots=self.candidate_slots(query,&empty)?;let negative_slots=self.candidate_slots(&opposite_query,&empty)?;
        let(mut positive_cursor,mut negative_cursor)=(0,0);
        // Merge stable slot postings to preserve the original evidence order,
        // including interleaved positive and negative conditional alternatives.
        while positive_cursor<positive_slots.len()||negative_cursor<negative_slots.len(){
            let slot=if negative_cursor==negative_slots.len()||(positive_cursor<positive_slots.len()&&positive_slots[positive_cursor]<negative_slots[negative_cursor]){
                let slot=positive_slots[positive_cursor];positive_cursor+=1;slot
            }else{let slot=negative_slots[negative_cursor];negative_cursor+=1;slot};
            let Some(b)=self.beliefs.get(slot).and_then(Option::as_ref)else{continue};if !b.valid.contains(time){continue;}
            let mut bindings=Bindings::new();let same=unify_atom(query,&b.atom,&mut bindings)?;
            let mut opposite_bindings=Bindings::new();let opposite=unify_atom(&opposite_query,&b.atom,&mut opposite_bindings)?;
            if same||opposite{let row=json!({"belief":b.id,"atom":b.atom,"bindings":if same{bindings}else{opposite_bindings},"sources":b.sources,"epistemic":b.epistemic,"valid":b.valid,"supportsRequestedPolarity":same});
                if b.epistemic.conditional(){conditional.push(row);}else if same{answers.push(row);}else{negative.push(row);}
            }
        }
        let grounded=query.arguments.iter().all(|v|variables(v).is_empty());
        let status=if !grounded{"bindings"}else{match(answers.is_empty(),negative.is_empty()){(false,false)=>"inconsistent",(false,true)=>"supported",(true,false)=>"refuted",(true,true)=>if conditional.is_empty(){"unknown"}else{"conditional"}}};
        Ok(json!({"query":query,"status":status,"positive":answers,"negative":negative,"conditional":conditional,"closureComplete":self.complete(),"absenceIsFalse":false,"independentProofReplayRequired":true}))
    }
    /// Remove dependencies and their derived closure without rerunning surviving proofs.
    /// Conversation deletion removes the original values and learned dependent beliefs.
    pub fn revise(&mut self,remove_sources:&BTreeSet<String>,remove_rules:&BTreeSet<String>,facts:Vec<Fact>,rules:Vec<Rule>)->Result<Value,String>{
        for f in &facts{validate_fact(f)?;}for r in &rules{validate_rule(r)?;}
        if remove_sources.iter().chain(remove_rules).any(String::is_empty){return Err("E_PROVENANCE: nonempty retracted source and rule identities".into());}
        let mut fact_ids=self.bases.iter().filter(|f|!f.sources.iter().any(|s|remove_sources.contains(s))).map(|f|f.id.clone()).collect::<BTreeSet<_>>();
        for f in &facts{if !fact_ids.insert(f.id.clone()){return Err("E_ID: replacement fact needs explicit source retraction or a new identity".into());}}
        let mut rule_ids=self.rules.iter().filter(|r|!remove_rules.contains(&r.id)&&!r.sources.iter().any(|s|remove_sources.contains(s))).map(|r|r.id.clone()).collect::<BTreeSet<_>>();
        for r in &rules{if !rule_ids.insert(r.id.clone()){return Err("E_ID: replacement rule requires explicit retraction".into());}}
        self.ensure_indexes()?;
        let mut removals=Vec::new();
        self.bases.retain(|f|!f.sources.iter().any(|s|remove_sources.contains(s)));
        for (i,b)in self.beliefs.iter_mut().enumerate(){if b.as_ref().is_some_and(|v|!v.sources.is_disjoint(remove_sources)||!v.rules_used.is_disjoint(remove_rules)){
            removals.push(i);*b=None;
        }}
        let old_rules=self.rules.clone();self.rules.retain(|r|!remove_rules.contains(&r.id)&&!r.sources.iter().any(|s|remove_sources.contains(s)));
        let old_to_new=old_rules.iter().map(|r|self.rules.iter().position(|v|v.id==r.id)).collect::<Vec<_>>();
        self.joins.retain_mut(|j|{let Some(next)=old_to_new.get(j.rule).copied().flatten()else{return false};
            // Rebase a paused scan after earlier indexed candidates are deleted.
            if j.slot_cursor.is_none(){if let Some(pattern)=old_rules[j.rule].premises.get(j.premise){if let Some(previous)=self.index.get(&pattern.index_key()){
                j.candidate=previous.iter().take(j.candidate).filter(|&&slot|self.beliefs.get(slot).is_some_and(Option::is_some)).count();
            }}}j.rule=next;
            j.support.iter().filter(|&&i|i!=usize::MAX).all(|&i|self.beliefs.get(i).is_some_and(Option::is_some))});
        if let Some(mut seed)=self.seed.take(){if let Some(next)=old_to_new.get(seed.rule).copied().flatten(){seed.rule=next;self.seed=Some(seed);}else if self.beliefs.get(seed.fact).is_some_and(Option::is_some){self.deltas.push_front(seed.fact);}}
        self.deltas.retain(|&i|self.beliefs.get(i).is_some_and(Option::is_some));
        self.index.clear();self.keys.clear();self.argument_index.clear();
        for (i,b)in self.beliefs.iter().enumerate(){if let Some(b)=b{
            self.index.entry(b.atom.index_key()).or_default().push(i);self.keys.insert(b.key()?,i);
            for position in 0..b.atom.arguments.len(){self.argument_index.entry(argument_key(&b.atom,position)?).or_default().push(i);}
        }}
        for f in facts{if self.bases.iter().any(|b|b.id==f.id){return Err("E_ID: replacement fact needs explicit source retraction or a new identity".into());}
            self.insert(Self::from_fact(&f))?;self.bases.push(f);
        }
        let first_new_rule=self.rules.len();
        for r in rules{if self.rules.iter().any(|old|old.id==r.id){return Err("E_ID: replacement rule requires explicit retraction".into());}self.rules.push(r);}
        self.rebuild_rule_index();
        // Only new rules require reseeding all surviving observations. No surviving
        // conclusion is recomputed or discarded solely because a revision arrived.
        for rule_index in first_new_rule..self.rules.len(){let rule=&self.rules[rule_index];
            if rule.premises.is_empty(){self.joins.push_back(Join{rule:rule_index,premise:0,candidate:0,anchor:None,bindings:Bindings::new(),support:vec![],slot_cursor:Some(0),delta_bound:None});}
            for (p,pattern)in rule.premises.iter().enumerate(){
                for &slot in self.index.get(&pattern.index_key()).into_iter().flatten(){let Some(b)=self.beliefs[slot].as_ref()else{continue};
                    let mut bindings=Bindings::new();if unify_atom(pattern,&b.atom,&mut bindings)?{
                        let mut support=vec![usize::MAX;rule.premises.len()];support[p]=slot;self.joins.push_back(Join{rule:rule_index,premise:0,candidate:0,anchor:Some(p),bindings,support,slot_cursor:Some(0),delta_bound:Some(slot)});
                    }
                }
            }
        }
        self.revision=digest("control.semantic.inputs",&json!({"facts":self.bases,"rules":self.rules}))?;
        self.revision_number+=1;Ok(json!({"removedBeliefSlots":removals,"remainingBeliefs":self.keys.len(),"revision":self.revision,"previousProofsPreserved":true}))
    }
    pub fn validate_resume(&self)->Result<(),String>{
        if self.schema!="asterion.control.semantic-continuation/1"{return Err("E_VERSION: semantic continuation".into());}
        if self.index_profile>1{return Err("E_VERSION: semantic index profile".into());}
        if self.revision!=digest("control.semantic.inputs",&json!({"facts":self.bases,"rules":self.rules}))?{return Err("E_REVISION: semantic source identity changed".into());}
        let mut ids=BTreeSet::new();for f in &self.bases{validate_fact(f)?;if !ids.insert(&f.id){return Err("E_ID: checkpoint duplicate source fact".into());}}
        let mut ids=BTreeSet::new();for r in &self.rules{validate_rule(r)?;if !ids.insert(&r.id){return Err("E_ID: checkpoint duplicate rule".into());}}
        let mut expected_arguments:BTreeMap<String,Vec<usize>>=BTreeMap::new();
        for (slot,b) in self.beliefs.iter().enumerate(){if let Some(b)=b{
            b.atom.validate(true)?;b.valid.validate()?;
            if b.sources.is_empty()||b.sources.iter().any(String::is_empty){return Err("E_PROVENANCE: checkpoint belief source dependencies".into());}
            if b.parents.iter().any(|&p|p>=slot||!self.beliefs.get(p).is_some_and(Option::is_some)){return Err("E_CONTINUATION: checkpoint proof dependency".into());}
            if self.keys.get(&b.key()?)!=Some(&slot)||!self.index.get(&b.atom.index_key()).is_some_and(|rows|rows.contains(&slot)){return Err("E_CONTINUATION: checkpoint belief index".into());}
            if self.index_profile==1{for position in 0..b.atom.arguments.len(){expected_arguments.entry(argument_key(&b.atom,position)?).or_default().push(slot);}}
        }}
        if self.index_profile==1{
            let mut expected_rules:BTreeMap<String,Vec<(usize,usize)>>=BTreeMap::new();
            for(r,rule)in self.rules.iter().enumerate(){for(p,atom)in rule.premises.iter().enumerate(){expected_rules.entry(atom.index_key()).or_default().push((r,p));}}
            if self.rule_index!=expected_rules||self.argument_index!=expected_arguments{return Err("E_CONTINUATION: semantic dependency index mismatch".into());}
        }
        if self.index.values().flatten().any(|&slot|!self.beliefs.get(slot).is_some_and(Option::is_some)){return Err("E_CONTINUATION: checkpoint stale index".into());}
        if self.seed.as_ref().is_some_and(|s|s.fact>=self.beliefs.len())||self.deltas.iter().any(|&i|i>=self.beliefs.len()){
            return Err("E_CONTINUATION: fact cursor".into());
        }
        for j in &self.joins{let r=self.rules.get(j.rule).ok_or("E_CONTINUATION: rule cursor")?;
            if j.premise>r.premises.len()||j.support.len()!=r.premises.len()||j.anchor.is_some_and(|a|a>=r.premises.len()){
                return Err("E_CONTINUATION: join cursor".into());
            }
            if j.delta_bound.is_some_and(|bound|j.slot_cursor.is_none()||j.anchor.is_none_or(|anchor|j.support[anchor]!=bound)){
                return Err("E_CONTINUATION: semantic delta anchor".into());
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
    let initial=serde_json::to_vec(&state).map_err(|e|e.to_string())?.len()as u64;
    let start=state.work;let matches_before=state.candidate_matches;let rules_before=state.rule_matches;let mut reason="work-grant".to_owned();let mut blocked=false;
    // Serialized bytes are charged conservatively for tree, indexes and temporary
    // substitutions. Host paging owns checkpoint persistence and admission.
    let mut admission=initial.saturating_mul(8);
    while state.work-start<maximum && !state.complete(){
        if cancel.load(Ordering::Acquire){reason="cancelled".into();break;}
        if admission>memory{reason="memory-grant".into();break;}
        let before=state.beliefs.len();let jobs=state.joins.len();
        if let Err(error)=state.step(){blocked=!error.starts_with("E_RESOURCE")&&!error.starts_with("E_LIMIT");reason=error;break;}
        if state.beliefs.len()>before{if let Some(b)=state.beliefs.last().and_then(Option::as_ref){admission=admission.saturating_add(serde_json::to_vec(b).map_err(|e|e.to_string())?.len()as u64*16+1024);}}
        if state.joins.len()>jobs{admission=admission.saturating_add((state.joins.len()-jobs)as u64*2048);}
    }
    let query=if let Some(v)=q.get("query"){state.query(&decode(v,"query")?,q["time"].as_i64())?}else{Value::Null};
    let complete=state.complete();let used=state.work-start;
    Ok(json!({"state":if complete{"complete"}else if blocked{"blocked"}else{"suspended"},"complete":complete,"objectiveComplete":false,"suspensionReason":if complete{Value::Null}else{json!(reason)},
        "progress":{"workThisGrant":used,"workTotal":state.work,"beliefs":state.keys.len(),"pending":state.pending(),"previousWorkReplayed":0,
            "ruleMatchesThisGrant":state.rule_matches-rules_before,"candidateMatchesThisGrant":state.candidate_matches-matches_before,
            "ruleMatchesTotal":state.rule_matches,"candidateMatchesTotal":state.candidate_matches,"equivalentProofsConsolidated":state.duplicate_proofs},
        "searchMechanism":{"ruleDispatch":"predicate-polarity-arity-index","joinLookup":"smallest-bound-argument-posting","deltaEnumeration":"greatest-support-slot-first-occurrence",
            "semanticPruning":"only exact signature, unification, temporal intersection and duplicate support tuples","legacyCursorsRetained":true},
        "query":query,"revision":revision_receipt,"checkpoint":state,"independentQualification":false,"continuationAuthority":"trusted-host-owned-checkpoint; untrusted imports require independent proof replay"}))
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
}

#[cfg(test)]
mod productive_tests {
    use super::*;

    fn atom(name:&str,args:Value)->Atom { serde_json::from_value(json!({"predicate":name,"arguments":args})).unwrap() }
    fn fact(id:&str,predicate:&str,args:Value)->Fact {
        Fact{id:id.into(),atom:atom(predicate,args),epistemic:Epistemic::Observed,sources:vec![format!("observed/{id}")],valid:Interval::default()}
    }
    fn rule(id:&str,premises:Vec<Atom>,conclusion:Atom)->Rule {
        Rule{id:id.into(),premises,conclusion,sources:vec![format!("source/{id}")],epistemic:Epistemic::Trusted}
    }
    fn finish(mut state:ReasonState)->ReasonState {
        for _ in 0..100_000 {
            if !state.step().unwrap(){state.validate_resume().unwrap();return state;}
            // Every transition must be independently serializable, including
            // partially scanned joins and the position in indexed rule dispatch.
            state=serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        }
        panic!("finite regression watchdog");
    }
    // Independent exhaustive join enumeration is small enough for this fixture.
    // It does not use delta seeds, predicate/argument indexes or scan cursors.
    fn reference(mut state:ReasonState)->ReasonState {
        fn tuples(rule:&Rule,rows:&[Option<Belief>],p:usize,bindings:Bindings,support:Vec<usize>,out:&mut Vec<(Bindings,Vec<usize>)>) {
            if p==rule.premises.len(){out.push((bindings,support));return;}
            for(slot,row)in rows.iter().enumerate(){if let Some(row)=row{
                let mut next=bindings.clone();
                if unify_atom(&rule.premises[p],&row.atom,&mut next).unwrap(){
                    let mut parents=support.clone();parents.push(slot);tuples(rule,rows,p+1,next,parents,out);
                }
            }}
        }
        for _ in 0..20 {
            let before=state.beliefs.len();let rows=state.beliefs.clone();
            for(r,rule)in state.rules.clone().iter().enumerate(){
                let mut matches=vec![];tuples(rule,&rows,0,Bindings::new(),vec![],&mut matches);
                for(bindings,support)in matches{state.derive(Join{rule:r,premise:rule.premises.len(),candidate:0,anchor:None,bindings,support,slot_cursor:None,delta_bound:None}).unwrap();}
            }
            if state.beliefs.len()==before{return state;}
        }
        panic!("finite reference closure watchdog");
    }
    #[test]
    fn indexed_delta_join_preserves_all_provenance_and_repeated_premise_witnesses(){
        let facts=vec![fact("a","edge",json!(["a","b"])),fact("a-independent","edge",json!(["a","b"])),
            fact("b","edge",json!(["b","c"])),fact("c","edge",json!(["c","d"]))];
        let rules=vec![rule("path",vec![atom("edge",json!([{"var":"x"},{"var":"y"}])),atom("edge",json!([{"var":"y"},{"var":"z"}]))],atom("path",json!([{"var":"x"},{"var":"z"}]))),
            rule("duplicate-premise",vec![atom("edge",json!([{"var":"x"},{"var":"y"}])),atom("edge",json!([{"var":"x"},{"var":"y"}]))],atom("confirmed",json!([{"var":"x"},{"var":"y"}]))),
            rule("three-premises",vec![atom("edge",json!([{"var":"x"},{"var":"y"}])),atom("path",json!([{"var":"y"},{"var":"z"}])),atom("edge",json!([{"var":"x"},{"var":"y"}]))],atom("reach",json!([{"var":"x"},{"var":"z"}])))];
        let initial=ReasonState::new(facts.clone(),rules.clone()).unwrap();
        let expected=reference(initial.clone());let actual=finish(initial);
        assert_eq!(actual.keys.keys().collect::<Vec<_>>(),expected.keys.keys().collect::<Vec<_>>());
        assert_eq!(verify(&facts,&rules,&actual.beliefs,&AtomicBool::new(false)).unwrap()["verified"],true);
        let rows=actual.query(&atom("path",json!(["a","c"])),None).unwrap();
        assert_eq!(rows["positive"].as_array().unwrap().len(),2,"independent observations must not be collapsed into one authority");
    }
    #[test]
    fn unrelated_rules_and_bound_argument_mismatches_do_not_consume_match_work(){
        let mut facts=vec![fact("selected","left",json!(["needle"]))];
        for i in 0..96{facts.push(fact(&format!("right-{i}"),"right",json!([i])));}
        facts.push(fact("matching","right",json!(["needle"])));
        let mut rules=vec![rule("join",vec![atom("left",json!([{"var":"x"}])),atom("right",json!([{"var":"x"}]))],atom("matched",json!([{"var":"x"}])) )];
        for i in 0..96{rules.push(rule(&format!("unrelated-{i}"),vec![atom(&format!("unseen-{i}"),json!([{"var":"x"}]))],atom("irrelevant",json!([{"var":"x"}]))));}
        let state=finish(ReasonState::new(facts,rules).unwrap());
        assert_eq!(state.query(&atom("matched",json!(["needle"])),None).unwrap()["status"],"supported");
        assert_eq!(state.rule_matches,98);
        assert!(state.candidate_matches<=2,"bound argument posting must avoid unrelated candidates: {}",state.candidate_matches);
        assert!(state.work<900,"rule dispatch must not scan 97 rule definitions per fact: {}",state.work);
    }
    #[test]
    fn indexed_continuation_survives_revision_and_removes_argument_index_bytes(){
        let facts=vec![fact("left","left",json!(["a"])),fact("gone","right",json!(["a"])),fact("other","right",json!(["b"]))];
        let rules=vec![rule("join",vec![atom("left",json!([{"var":"x"}])),atom("right",json!([{"var":"x"}]))],atom("joined",json!([{"var":"x"}])) )];
        let mut state=ReasonState::new(facts,rules).unwrap();
        for _ in 0..7{state.step().unwrap();}
        state.revise(&BTreeSet::from(["observed/gone".into()]),&BTreeSet::new(),vec![fact("replacement","right",json!(["a"]))],vec![]).unwrap();
        let state=finish(state);
        assert_eq!(state.query(&atom("joined",json!(["a"])),None).unwrap()["status"],"supported");
        assert!(!serde_json::to_string(&state).unwrap().contains("observed/gone"));
        verify(&state.bases,&state.rules,&state.beliefs,&AtomicBool::new(false)).unwrap();
    }
    #[test]
    fn legacy_checkpoint_index_migration_preserves_existing_agenda(){
        let facts=vec![fact("one","p",json!([1])),fact("two","p",json!([2]))];
        let rules=vec![rule("copy",vec![atom("p",json!([{"var":"x"}]))],atom("q",json!([{"var":"x"}])))];
        let expected=finish(ReasonState::new(facts.clone(),rules.clone()).unwrap());
        let mut state=ReasonState::new(facts,rules).unwrap();
        state.step().unwrap();
        let mut legacy=serde_json::to_value(state).unwrap();
        for key in ["rule_index","argument_index","index_profile","rule_matches","candidate_matches","duplicate_proofs"]{legacy.as_object_mut().unwrap().remove(key);}
        let restored:ReasonState=serde_json::from_value(legacy).unwrap();restored.validate_resume().unwrap();
        let actual=finish(restored);
        assert_eq!(actual.keys.keys().collect::<Vec<_>>(),expected.keys.keys().collect::<Vec<_>>());
        assert_eq!(actual.work,expected.work);
    }
}
