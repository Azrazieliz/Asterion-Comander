//! Resumable conjunctive answers share bindings across all predicates. A missing
//! match is unknown; explicit contradictory witnesses remain visible.
use super::*;
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Candidate{atom:Atom,evidence:Value}
#[derive(Clone,Debug,Serialize,Deserialize,Default)]
struct Summary{positive:Vec<Candidate>,negative:Vec<Candidate>,conditional:Vec<Candidate>,opposites:BTreeMap<String,Vec<Value>>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Solution{bindings:Bindings,evidence:Vec<Value>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct State{
    schema:String,revision:String,queries:Vec<Atom>,time:Option<i64>,stage:String,slot:usize,query:usize,
    summaries:Vec<Summary>,solutions:Vec<Solution>,next:Vec<Solution>,solution:usize,candidate:usize,
    conflicts:Vec<Value>,conflict_keys:BTreeSet<String>,work:u64,
    #[serde(default)] indexed_scan:bool,#[serde(default)] polarity:usize,
}
impl State{
    fn start(knowledge:&ReasonState,queries:&[Atom],time:Option<i64>)->Self{
        Self{schema:"asterion.control.conjunctive-query/1".into(),revision:knowledge.revision.clone(),queries:queries.to_vec(),time,stage:"scan".into(),slot:0,query:0,
            summaries:vec![Summary::default();queries.len()],solutions:vec![Solution{bindings:Bindings::new(),evidence:vec![]}],next:vec![],solution:0,candidate:0,conflicts:vec![],conflict_keys:BTreeSet::new(),work:0,indexed_scan:true,polarity:0}
    }
    fn step(&mut self,knowledge:&ReasonState)->Result<(),String>{
        match self.stage.as_str(){
            "scan"=>{
                if self.indexed_scan{
                    if self.query==self.queries.len(){self.stage="join".into();self.query=0;self.slot=0;}
                    else{
                        let target=if self.polarity==0{self.queries[self.query].clone()}else{self.queries[self.query].opposite()};
                        let candidates=knowledge.candidate_slots(&target,&Bindings::new())?;
                        if let Some(&slot)=candidates.get(self.slot){self.collect(knowledge,slot)?;self.slot+=1;}
                        else{self.slot=0;if self.polarity==0{self.polarity=1;}else{self.polarity=0;self.query+=1;}}
                    }
                }else if self.slot==knowledge.beliefs.len(){self.stage="join".into();self.query=0;}
                else if self.query==self.queries.len(){self.slot+=1;self.query=0;}
                else{self.collect(knowledge,self.slot)?;self.query+=1;}
            },
            "join"=>{
                if self.query==self.queries.len(){self.stage="complete".into();}
                else if self.solution==self.solutions.len(){self.solutions=std::mem::take(&mut self.next);self.solution=0;self.candidate=0;self.query+=1;}
                else if self.candidate==self.summaries[self.query].positive.len(){self.solution+=1;self.candidate=0;}
                else{
                    let source=&self.solutions[self.solution];let candidate=&self.summaries[self.query].positive[self.candidate];let mut bindings=source.bindings.clone();
                    if semantic::unify_atom(&self.queries[self.query],&candidate.atom,&mut bindings)?{
                        if let Some(opposites)=self.summaries[self.query].opposites.get(&candidate.atom.opposite().key()){
                            if self.conflict_keys.insert(candidate.atom.key()){self.conflicts.push(json!({"query":self.queries[self.query],"bindings":bindings,"positive":candidate.evidence,"negative":opposites}));}
                        }else{let mut evidence=source.evidence.clone();evidence.push(candidate.evidence.clone());self.next.push(Solution{bindings,evidence});}
                    }self.candidate+=1;
                }
            },"complete"=>{},_=>return Err("E_CONTINUATION: conjunctive query phase".into()),
        }
        self.work=self.work.checked_add(1).ok_or("E_RESOURCE: query progress representation")?;Ok(())
    }
    fn collect(&mut self,knowledge:&ReasonState,slot:usize)->Result<(),String>{
        let query=&self.queries[self.query];let summary=&mut self.summaries[self.query];
        if let Some(b)=knowledge.beliefs.get(slot).and_then(Option::as_ref){if b.valid.contains(self.time){
            let mut bindings=Bindings::new();let same=semantic::unify_atom(query,&b.atom,&mut bindings)?;
            let mut opposite_bindings=Bindings::new();let opposite=semantic::unify_atom(&query.opposite(),&b.atom,&mut opposite_bindings)?;
            if same||opposite{
                let evidence=json!({"belief":b.id,"atom":b.atom,"bindings":if same{bindings}else{opposite_bindings},"sources":b.sources,"epistemic":b.epistemic,"valid":b.valid,"supportsRequestedPolarity":same});
                let candidate=Candidate{atom:b.atom.clone(),evidence:evidence.clone()};
                if b.epistemic.conditional(){summary.conditional.push(candidate);}
                else if same{summary.positive.push(candidate);}
                else{summary.opposites.entry(b.atom.key()).or_default().push(evidence);summary.negative.push(candidate);}
            }
        }}Ok(())
    }
    fn answer(&self,knowledge:&ReasonState)->Value{
        let summaries=self.queries.iter().zip(&self.summaries).map(|(q,s)|{
            let grounded=q.arguments.iter().all(|v|semantic::variables(v).is_empty());
            let status=if !grounded{"bindings"}else{match(s.positive.is_empty(),s.negative.is_empty()){(false,false)=>"inconsistent",(false,true)=>"supported",(true,false)=>"refuted",(true,true)=>if s.conditional.is_empty(){"unknown"}else{"conditional"}}};
            json!({"query":q,"status":status,"positive":s.positive.iter().map(|r|&r.evidence).collect::<Vec<_>>(),"negative":s.negative.iter().map(|r|&r.evidence).collect::<Vec<_>>(),"conditional":s.conditional.iter().map(|r|&r.evidence).collect::<Vec<_>>()})
        }).collect::<Vec<_>>();
        let status=if !self.conflicts.is_empty()||summaries.iter().any(|a|a["status"]=="inconsistent"){"inconsistent"}
            else if !self.solutions.is_empty(){"supported"}else if summaries.iter().any(|a|a["status"]=="refuted"){"refuted"}else{"unknown"};
        json!({"status":status,"conjuncts":summaries,"solutions":self.solutions,"conflicts":self.conflicts,"closureComplete":knowledge.complete(),"absenceIsFalse":false})
    }
}
pub(super) fn execute(knowledge:&ReasonState,queries:&[Atom],time:Option<i64>,checkpoint:Option<&Value>,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut s=if let Some(v)=checkpoint{let s:State=decode(v,"conjunctive query checkpoint")?;
        if s.schema!="asterion.control.conjunctive-query/1"||s.revision!=knowledge.revision||s.queries!=queries||s.time!=time||s.summaries.len()!=queries.len()||s.slot>knowledge.beliefs.len()||s.query>queries.len()||s.solution>s.solutions.len()||s.polarity>1{return Err("E_CONTINUATION: query input identity or cursor".into());}s
    }else{State::start(knowledge,queries,time)};
    let limit=grant["work"].as_u64().unwrap_or(10000);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let start=s.work;
    let mut size=serde_json::to_vec(&s).map_err(|e|e.to_string())?.len()as u64*8;let mut blocker=Value::Null;
    while s.stage!="complete"&&s.work-start<limit{
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"cancelled"});break;}
        if size>memory{blocker=json!({"kind":"memory","minimumMemoryBytes":size});break;}
        let rows=s.summaries.iter().map(|r|r.positive.len()+r.negative.len()+r.conditional.len()).sum::<usize>()+s.next.len()+s.conflicts.len();s.step(knowledge)?;
        let after=s.summaries.iter().map(|r|r.positive.len()+r.negative.len()+r.conditional.len()).sum::<usize>()+s.next.len()+s.conflicts.len();
        if after>rows{size=size.saturating_add((after-rows)as u64*8192);}
    }
    let complete=s.stage=="complete";let answer=if complete{s.answer(knowledge)}else{Value::Null};
    Ok(json!({"complete":complete,"answer":answer,"checkpoint":s,"blocker":blocker,"progress":{"workThisGrant":s.work-start,"workTotal":s.work,"previousCandidatesReplayed":0}}))
}
