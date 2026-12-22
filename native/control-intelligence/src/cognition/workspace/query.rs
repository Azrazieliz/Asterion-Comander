//! Resumable conjunctive answers share bindings across all predicates. A missing
//! match is unknown; explicit contradictory witnesses remain visible.
use super::*;
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub(in crate::cognition) enum Projection{Bindings,DistinctCount,GroundedAlternatives}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Candidate{atom:Atom,evidence:Value}
#[derive(Clone,Debug,Serialize,Deserialize,Default)]
struct Summary{positive:Vec<Candidate>,negative:Vec<Candidate>,conditional:Vec<Candidate>,opposites:BTreeMap<String,Vec<Value>>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Solution{
    bindings:Bindings,
    // One position per conjunct in the already verified scan summaries.
    // Carry references, not duplicate proof receipts, through the join.
    #[serde(default)] witnesses:Vec<usize>,
}
impl Solution{
    fn root()->Self{Self{bindings:Bindings::new(),witnesses:vec![]}}
}
const SCHEMA:&str="asterion.control.conjunctive-query/2";
#[derive(Clone,Debug,Serialize,Deserialize)]
struct State{
    schema:String,revision:String,queries:Vec<Atom>,time:Option<i64>,stage:String,slot:usize,query:usize,
    summaries:Vec<Summary>,solutions:Vec<Solution>,next:Vec<Solution>,solution:usize,candidate:usize,
    #[serde(default,skip_serializing_if="Option::is_none")] excluded:Option<Value>,
    work:u64,
}
impl State{
    fn start(knowledge:&ReasonState,queries:&[Atom],time:Option<i64>,excluded:Option<&Value>)->Self{
        Self{schema:SCHEMA.into(),revision:knowledge.revision.clone(),queries:queries.to_vec(),time,excluded:excluded.cloned(),stage:"scan".into(),slot:0,query:0,
            summaries:vec![Summary::default();queries.len()],solutions:vec![Solution::root()],next:vec![],solution:0,candidate:0,work:0}
    }
    fn migrate(&mut self)->bool{
        if self.schema!="asterion.control.conjunctive-query/1"{return false;}
        self.schema=SCHEMA.into();
        if self.stage!="scan"{
            // V1 discarded contradicted rows too early. Keep the durable
            // belief scan results and rebuild only that incomplete join.
            self.stage="join".into();self.query=0;self.solution=0;self.candidate=0;
            self.solutions=vec![Solution::root()];self.next.clear();
            return true;
        }
        false
    }
    fn step(&mut self,knowledge:&ReasonState,projection:Projection)->Result<(),String>{
        match self.stage.as_str(){
            "scan"=>{
                if self.slot==knowledge.beliefs.len(){
                    self.stage=if projection==Projection::GroundedAlternatives{"complete"}else{"join"}.into();
                    self.query=0;
                }
                else if self.query==self.queries.len(){self.slot+=1;self.query=0;}
                else{
                    let query=&self.queries[self.query];let summary=&mut self.summaries[self.query];
                    if let Some(b)=&knowledge.beliefs[self.slot]{if b.valid.contains(self.time){
                        let mut bindings=Bindings::new();let same=semantic::unify_atom(query,&b.atom,&mut bindings)?;
                        let mut opposite_bindings=Bindings::new();let opposite=semantic::unify_atom(&query.opposite(),&b.atom,&mut opposite_bindings)?;
                        // Apply before recording either polarity so a conflict
                        // outside the requested set cannot invalidate the count.
                        let matched=if same{&bindings}else{&opposite_bindings};
                        let omitted=self.excluded.as_ref().is_some_and(|terms|
                            matched.values().any(|v|v==terms||terms.as_array().is_some_and(|set|set.contains(v))));
                        if (same||opposite)&&!omitted{
                            let evidence=json!({"belief":b.id,"atom":b.atom,"bindings":if same{bindings}else{opposite_bindings},"sources":b.sources,"epistemic":b.epistemic,"valid":b.valid,"supportsRequestedPolarity":same});
                            let candidate=Candidate{atom:b.atom.clone(),evidence:evidence.clone()};
                            if b.epistemic.conditional(){summary.conditional.push(candidate);}
                            else if same{summary.positive.push(candidate);}
                            else{summary.opposites.entry(b.atom.key()).or_default().push(evidence);summary.negative.push(candidate);}
                        }
                    }}self.query+=1;
                }
            },
            "join"=>{
                if self.query==self.queries.len(){self.stage="complete".into();}
                else if self.solution==self.solutions.len(){self.solutions=std::mem::take(&mut self.next);self.solution=0;self.candidate=0;self.query+=1;}
                else if self.candidate==self.summaries[self.query].positive.len(){self.solution+=1;self.candidate=0;}
                else{
                    let source=&self.solutions[self.solution];let candidate=&self.summaries[self.query].positive[self.candidate];let mut bindings=source.bindings.clone();
                    if semantic::unify_atom(&self.queries[self.query],&candidate.atom,&mut bindings)?{
                        let mut witnesses=source.witnesses.clone();witnesses.push(self.candidate);
                        self.next.push(Solution{bindings,witnesses});
                    }self.candidate+=1;
                }
            },"complete"=>{},_=>return Err("E_CONTINUATION: conjunctive query phase".into()),
        }
        self.work=self.work.checked_add(1).ok_or("E_RESOURCE: query progress representation")?;Ok(())
    }
    fn answer(&self,knowledge:&ReasonState,projection:Projection)->Result<Value,String>{
        let summaries=self.queries.iter().zip(&self.summaries).map(|(q,s)|{
            let grounded=q.arguments.iter().all(|v|semantic::variables(v).is_empty());
            let status=if !grounded{"bindings"}else{match(s.positive.is_empty(),s.negative.is_empty()){(false,false)=>"inconsistent",(false,true)=>"supported",(true,false)=>"refuted",(true,true)=>if s.conditional.is_empty(){"unknown"}else{"conditional"}}};
            json!({"query":q,"status":status,"positive":s.positive.iter().map(|r|&r.evidence).collect::<Vec<_>>(),"negative":s.negative.iter().map(|r|&r.evidence).collect::<Vec<_>>(),"conditional":s.conditional.iter().map(|r|&r.evidence).collect::<Vec<_>>()})
        }).collect::<Vec<_>>();
        if projection==Projection::GroundedAlternatives{
            let closure=knowledge.complete();
            let supported=summaries.iter().filter(|row|row["status"]=="supported").count();
            let refuted=summaries.iter().filter(|row|row["status"]=="refuted").count();
            let status=if !closure{"unknown"}
                else if summaries.iter().any(|row|row["status"]=="inconsistent"){"inconsistent"}
                else if supported>0{"supported"}else if refuted==summaries.len(){"refuted"}else{"unknown"};
            return Ok(json!({"queryOperator":"or","status":status,"alternatives":summaries,
                "alternativesSupported":supported,"alternativesRefuted":refuted,
                "closureComplete":closure,"absenceIsFalse":false}));
        }
        let count_bindings=projection==Projection::DistinctCount;
        let mut supported=Vec::new();let mut conflicts=Vec::new();let mut seen=BTreeSet::new();
        let wanted=if count_bindings{self.queries.iter().flat_map(|atom|
            atom.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>()
        }else{BTreeSet::new()};
        let mut bindings_seen=BTreeSet::new();
        let mut exact_count=!wanted.is_empty();
        for row in &self.solutions{
            if row.witnesses.len()!=self.summaries.len(){return Err("E_CONTINUATION: incomplete joined evidence".into());}
            let mut evidence=Vec::new();let mut contradicted=false;
            for (q,(&i,summary)) in row.witnesses.iter().zip(&self.summaries).enumerate(){
                let candidate=summary.positive.get(i).ok_or("E_CONTINUATION: missing joined candidate")?;
                evidence.push(&candidate.evidence);
                // Only classify a conflict when this binding made it through
                // the entire conjunction, not just the current prefix.
                if let Some(opposite)=summary.opposites.get(&candidate.atom.opposite().key()){
                    contradicted=true;
                    let key=serde_json::to_string(&row.bindings).map_err(|error|error.to_string())?;
                    if seen.insert((q,i,key)){
                        conflicts.push(json!({"query":self.queries[q],"bindings":row.bindings,
                            "positive":candidate.evidence,"negative":opposite}));
                    }
                }
            }
            if !contradicted{
                if exact_count{
                    // One row per distinct full binding, regardless of how
                    // many independent proofs witness that same value tuple.
                    let complete=row.bindings.len()==wanted.len()&&wanted.iter().all(|slot|
                        row.bindings.get(slot).is_some_and(|term|semantic::variables(term).is_empty()));
                    if complete{bindings_seen.insert(serde_json::to_string(&row.bindings).map_err(|error|error.to_string())?);}
                    else{exact_count=false;bindings_seen.clear();}
                }
                supported.push(json!({"bindings":row.bindings,"evidence":evidence}));
            }
        }
        let status=if !conflicts.is_empty(){"inconsistent"}else if !supported.is_empty(){"supported"}
            else if summaries.iter().any(|a|a["status"]=="refuted"){"refuted"}else{"unknown"};
        let closure=knowledge.complete();
        let aggregate=if count_bindings&&closure&&status=="supported"&&exact_count&&!bindings_seen.is_empty(){
            json!({"operation":"count-distinct-bindings","count":bindings_seen.len(),"verifiedMatchesOnly":true})
        }else{Value::Null};
        Ok(json!({"status":status,"conjuncts":summaries,"solutions":supported,"conflicts":conflicts,
            "closureComplete":closure,"absenceIsFalse":false,"aggregate":aggregate}))
    }
}
pub(in crate::cognition) fn execute(knowledge:&ReasonState,queries:&[Atom],time:Option<i64>,checkpoint:Option<&Value>,grant:&Value,
                      projection:Projection,excluded:Option<&Value>,cancel:&AtomicBool)->Result<Value,String>{
    if let Some(terms)=excluded{
        let valid=terms.as_str().is_some_and(|v|!v.is_empty())||
            terms.as_array().is_some_and(|set|!set.is_empty()&&set.iter().all(|v|v.as_str().is_some_and(|name|!name.is_empty()))
                &&set.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>().len()==set.len());
        if !valid||queries.len()!=1||queries[0].arguments.iter().filter(|v|v["var"].is_string()).count()!=1{
            return Err("E_TYPE: excluded query bindings require one open role and exact named values".into());
        }
    }
    if projection==Projection::GroundedAlternatives&&(queries.len()<2||queries.iter().any(|query|query.validate(true).is_err())){
        return Err("E_TYPE: separate grounded alternatives required".into());
    }
    let (mut s,restarted_join)=if let Some(v)=checkpoint{let mut s:State=decode(v,"conjunctive query checkpoint")?;
        if !matches!(s.schema.as_str(),SCHEMA|"asterion.control.conjunctive-query/1")||s.revision!=knowledge.revision||s.queries!=queries||s.excluded.as_ref()!=excluded||s.time!=time||s.summaries.len()!=queries.len()||s.slot>knowledge.beliefs.len()||s.query>queries.len()||s.solution>s.solutions.len(){
            return Err("E_CONTINUATION: query input identity or cursor".into());
        }
        if s.schema!=SCHEMA&&!matches!(s.stage.as_str(),"scan"|"join"|"complete"){
            return Err("E_CONTINUATION: legacy query phase".into());
        }
        let restarted=s.migrate();
        if projection==Projection::GroundedAlternatives&&!matches!(s.stage.as_str(),"scan"|"complete"){
            return Err("E_CONTINUATION: alternative query has a conjunctive cursor".into());
        }
        (s,restarted)
    }else{(State::start(knowledge,queries,time,excluded),false)};
    let limit=grant["work"].as_u64().unwrap_or(10000);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let start=s.work;
    let mut size=serde_json::to_vec(&s).map_err(|e|e.to_string())?.len()as u64*8;let mut blocker=Value::Null;
    while s.stage!="complete"&&s.work-start<limit{
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"cancelled"});break;}
        if size>memory{blocker=json!({"kind":"memory","minimumMemoryBytes":size});break;}
        let rows=s.summaries.iter().map(|r|r.positive.len()+r.negative.len()+r.conditional.len()).sum::<usize>()+s.next.len();s.step(knowledge,projection)?;
        let after=s.summaries.iter().map(|r|r.positive.len()+r.negative.len()+r.conditional.len()).sum::<usize>()+s.next.len();
        if after>rows{size=size.saturating_add((after-rows)as u64*8192);}
    }
    let complete=s.stage=="complete";let answer=if complete{s.answer(knowledge,projection)?}else{Value::Null};
    Ok(json!({"complete":complete,"answer":answer,"checkpoint":s,"blocker":blocker,"progress":{"workThisGrant":s.work-start,"workTotal":s.work,"previousCandidatesReplayed":if restarted_join{Value::Null}else{json!(0)},"legacyJoinRestarted":restarted_join}}))
}
