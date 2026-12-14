//! Resumable conjunctive answers share bindings across all predicates. A missing
//! match is unknown; explicit contradictory witnesses remain visible.
use super::*;
fn estimated<T:Serialize>(v:&T)->Result<u64,String>{Ok((serde_json::to_vec(v).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8).saturating_add(256))}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Candidate{atom:Atom,evidence:Value}
#[derive(Clone,Debug,Serialize,Deserialize,Default)]
struct Summary{positive:Vec<Candidate>,negative:Vec<Candidate>,conditional:Vec<Candidate>,opposites:BTreeMap<String,Vec<Value>>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Solution{bindings:Bindings,evidence:Vec<Value>,#[serde(default)] contradictions:Vec<Value>,#[serde(default)] hypothetical:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct State{
    schema:String,revision:String,queries:Vec<Atom>,time:Option<i64>,stage:String,slot:usize,query:usize,
    summaries:Vec<Summary>,solutions:Vec<Solution>,next:Vec<Solution>,solution:usize,candidate:usize,
    #[serde(default)] legacy_work:u64,work:u64,
    #[serde(default)] closure_work:u64,#[serde(default)] belief_count:usize,
    #[serde(default)] indexed_scan:bool,#[serde(default)] polarity:usize,
}
impl State{
    fn start(knowledge:&ReasonState,queries:&[Atom],time:Option<i64>)->Self{
        Self{schema:"asterion.control.conjunctive-query/2".into(),revision:knowledge.revision.clone(),queries:queries.to_vec(),time,stage:"scan".into(),slot:0,query:0,
            summaries:vec![Summary::default();queries.len()],solutions:vec![Solution{bindings:Bindings::new(),evidence:vec![],contradictions:vec![],hypothetical:false}],next:vec![],solution:0,candidate:0,legacy_work:0,work:0,closure_work:knowledge.work,belief_count:knowledge.beliefs.len(),indexed_scan:true,polarity:0}
    }
    fn step(&mut self,knowledge:&ReasonState,size:&mut u64,memory:u64)->Result<Option<u64>,String>{
        match self.stage.as_str(){
            "scan"=>{
                if self.indexed_scan{
                    if self.query==self.queries.len(){self.stage="join".into();self.query=0;self.slot=0;}
                    else{
                        let target=if self.polarity==0{self.queries[self.query].clone()}else{self.queries[self.query].opposite()};
                        let candidates=knowledge.candidate_slots(&target,&Bindings::new())?;
                        if let Some(&slot)=candidates.get(self.slot){if let Some(needed)=self.collect(knowledge,slot,size,memory)?{return Ok(Some(needed));}self.slot+=1;}
                        else{self.slot=0;if self.polarity==0{self.polarity=1;}else{self.polarity=0;self.query+=1;}}
                    }
                }else if self.slot==knowledge.beliefs.len(){self.stage="join".into();self.query=0;}
                else if self.query==self.queries.len(){self.slot+=1;self.query=0;}
                else{if let Some(needed)=self.collect(knowledge,self.slot,size,memory)?{return Ok(Some(needed));}self.query+=1;}
            },
            "join"=>{
                if self.query==self.queries.len(){self.stage="complete".into();}
                else if self.solution==self.solutions.len(){self.solutions=std::mem::take(&mut self.next);self.solution=0;self.candidate=0;self.query+=1;*size=estimated(self)?;}
                else{
                    let source=&self.solutions[self.solution];let query=&self.queries[self.query];
                    // Reuse the reasoner's selective postings after applying
                    // each partial binding. All candidates still undergo exact
                    // unification, temporal and epistemic filtering.
                    let candidates=knowledge.candidate_slots(query,&source.bindings)?;
                    if let Some(&slot)=candidates.get(self.candidate){
                        if let Some(b)=knowledge.beliefs.get(slot).and_then(Option::as_ref){
                            let mut bindings=source.bindings.clone();
                            if b.valid.contains(self.time)&&semantic::unify_atom(query,&b.atom,&mut bindings)?{
                                let evidence=json!({"belief":b.id,"atom":b.atom,"bindings":bindings,"sources":b.sources,"epistemic":b.epistemic,"valid":b.valid,"supportsRequestedPolarity":true});
                                let mut result=Solution{bindings,evidence:source.evidence.clone(),contradictions:source.contradictions.clone(),hypothetical:source.hypothetical||b.epistemic.conditional()};
                                if let Some(opposites)=self.summaries[self.query].opposites.get(&b.atom.opposite().key()){
                                    result.contradictions.push(json!({"query":query,"bindings":result.bindings,"positive":evidence,"negative":opposites}));
                                }
                                result.evidence.push(evidence);
                                let needed=size.saturating_add(estimated(&result)?);
                                if needed>memory{return Ok(Some(needed));}*size=needed;
                                self.next.push(result);
                            }
                        }
                        self.candidate+=1;
                    }else{self.solution+=1;self.candidate=0;}
                }
            },"complete"=>{},_=>return Err("E_CONTINUATION: conjunctive query phase".into()),
        }
        self.work=self.work.checked_add(1).ok_or("E_RESOURCE: query progress representation")?;Ok(None)
    }
    fn collect(&mut self,knowledge:&ReasonState,slot:usize,size:&mut u64,memory:u64)->Result<Option<u64>,String>{
        let query=&self.queries[self.query];let summary=&mut self.summaries[self.query];
        if let Some(b)=knowledge.beliefs.get(slot).and_then(Option::as_ref){if b.valid.contains(self.time){
            let mut bindings=Bindings::new();let same=semantic::unify_atom(query,&b.atom,&mut bindings)?;
            let mut opposite_bindings=Bindings::new();let opposite=semantic::unify_atom(&query.opposite(),&b.atom,&mut opposite_bindings)?;
            if same||opposite{
                let evidence=json!({"belief":b.id,"atom":b.atom,"bindings":if same{bindings}else{opposite_bindings},"sources":b.sources,"epistemic":b.epistemic,"valid":b.valid,"supportsRequestedPolarity":same});
                let candidate=Candidate{atom:b.atom.clone(),evidence:evidence.clone()};
                let duplicate=if !same&&!b.epistemic.conditional(){estimated(&candidate.evidence)?.saturating_add(estimated(&candidate.atom.key())?)}else{0};
                let needed=size.saturating_add(estimated(&candidate)?).saturating_add(duplicate);
                if needed>memory{return Ok(Some(needed));}*size=needed;
                if b.epistemic.conditional(){summary.conditional.push(candidate);}
                else if same{summary.positive.push(candidate);}
                else{summary.opposites.entry(b.atom.key()).or_default().push(evidence);summary.negative.push(candidate);}
            }
        }}Ok(None)
    }
    fn answer(&self,knowledge:&ReasonState)->Value{
        let summaries=self.queries.iter().zip(&self.summaries).map(|(q,s)|{
            let grounded=q.arguments.iter().all(|v|semantic::variables(v).is_empty());
            let status=if !grounded{"bindings"}else{match(s.positive.is_empty(),s.negative.is_empty()){(false,false)=>"inconsistent",(false,true)=>"supported",(true,false)=>"refuted",(true,true)=>if s.conditional.is_empty(){"unknown"}else{"conditional"}}};
            json!({"query":q,"status":status,"positive":s.positive.iter().map(|r|&r.evidence).collect::<Vec<_>>(),"negative":s.negative.iter().map(|r|&r.evidence).collect::<Vec<_>>(),"conditional":s.conditional.iter().map(|r|&r.evidence).collect::<Vec<_>>()})
        }).collect::<Vec<_>>();
        let supported=self.solutions.iter().filter(|s|!s.hypothetical&&s.contradictions.is_empty()).collect::<Vec<_>>();
        let conflicted=self.solutions.iter().filter(|s|!s.hypothetical&&!s.contradictions.is_empty()).collect::<Vec<_>>();
        let hypothetical=self.solutions.iter().filter(|s|s.hypothetical).collect::<Vec<_>>();
        let conflicts=conflicted.iter().flat_map(|s|s.contradictions.iter().map(move |c|json!({
            "completeBindings":s.bindings,"conflict":c,"completeEvidence":s.evidence
        }))).collect::<Vec<_>>();
        // Negative evidence for a variable binding cannot refute all
        // possible bindings in an open domain. A grounded negative
        // conjunct does refute an otherwise unwitnessed conjunction.
        let refutations=summaries.iter().filter(|s|s["status"]=="refuted"||s["status"]=="inconsistent")
            .flat_map(|s|s["negative"].as_array().into_iter().flatten()).collect::<Vec<_>>();
        let observed=if !supported.is_empty(){"supported"}else if !conflicted.is_empty(){"inconsistent"}
            else if !refutations.is_empty(){"refuted"}else if hypothetical.iter().any(|s|s.contradictions.is_empty()){"conditional"}else{"unknown"};
        let status=if knowledge.complete(){observed}else{"incomplete"};
        json!({"status":status,"observedStatus":observed,"conjuncts":summaries,"solutions":supported,
            "conflictingSolutions":conflicted,"conditionalSolutions":hypothetical,"conflicts":conflicts,
            "refutationEvidence":refutations,"closureComplete":knowledge.complete(),"absenceIsFalse":false,
            "conflictScope":"complete-binding","hypothesesAreFacts":false})
    }
}
pub(super) fn execute(knowledge:&ReasonState,queries:&[Atom],time:Option<i64>,checkpoint:Option<&Value>,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
    for q in queries{q.validate(false)?;}
    let mut s=if let Some(v)=checkpoint{
        if v["schema"]=="asterion.control.conjunctive-query/1"{
            // The old join discarded contradictory partial matches. Its
            // cursor cannot safely resume under complete-binding semantics.
            // Recompute only the pure query, from the identical knowledge
            // and time; preserve and disclose prior computational work.
            if v["revision"]!=knowledge.revision||v["queries"]!=json!(queries)||v["time"]!=json!(time){
                return Err("E_CONTINUATION: legacy query input identity".into());
            }
            let previous=v["work"].as_u64().ok_or("E_CONTINUATION: legacy work counter")?;
            let mut s=State::start(knowledge,queries,time);s.work=previous;s.legacy_work=previous;s
        }else{
            let s:State=decode(v,"conjunctive query checkpoint")?;
            if s.schema!="asterion.control.conjunctive-query/2"||s.revision!=knowledge.revision||
                s.closure_work!=knowledge.work||s.belief_count!=knowledge.beliefs.len()||
                s.queries!=queries||s.time!=time||s.summaries.len()!=queries.len()||
                s.slot>knowledge.beliefs.len()||s.query>queries.len()||s.solution>s.solutions.len()||
                s.candidate>knowledge.beliefs.len()||s.polarity>1||
                !matches!(s.stage.as_str(),"scan"|"join"|"complete"){
                return Err("E_CONTINUATION: query input identity or cursor".into());
            }
            s
        }
    }else{State::start(knowledge,queries,time)};
    let limit=grant["work"].as_u64().unwrap_or(10000);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let start=s.work;
    let mut size=estimated(&s)?;let mut blocker=Value::Null;
    while s.stage!="complete"&&s.work-start<limit{
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"cancelled"});break;}
        if size>memory{blocker=json!({"kind":"memory","minimumMemoryBytes":size});break;}
        if let Some(needed)=s.step(knowledge,&mut size,memory)?{blocker=json!({"kind":"memory","minimumMemoryBytes":needed});break;}
    }
    let complete=s.stage=="complete";let answer=if complete{s.answer(knowledge)}else{Value::Null};
    Ok(json!({"complete":complete,"answer":answer,"checkpoint":s,"blocker":blocker,"progress":{"workThisGrant":s.work-start,"workTotal":s.work,"previousCandidatesReplayed":s.legacy_work,"legacyPureQueryMigration":s.legacy_work>0}}))
}

#[cfg(test)]
mod tests{
    use super::*;
    fn atom(p:&str,args:Value,negative:bool)->Atom{serde_json::from_value(json!({"predicate":p,"arguments":args,"negative":negative})).unwrap()}
    fn fact(id:&str,p:&str,args:Value,negative:bool,epistemic:Epistemic)->Fact{
        Fact{id:id.into(),atom:atom(p,args,negative),epistemic,sources:vec![format!("evidence/{id}")],valid:Interval::default()}
    }
    fn knowledge(facts:Vec<Fact>)->ReasonState{let mut k=ReasonState::new(facts,vec![]).unwrap();while k.step().unwrap(){} k}
    fn solve(k:&ReasonState,qs:&[Atom],work:u64)->Value{
        let cancel=AtomicBool::new(false);let grant=json!({"work":work,"memoryBytes":64u64<<20});
        let mut r=execute(k,qs,None,None,&grant,&cancel).unwrap();
        for _ in 0..1000{if r["complete"]==true{return r["answer"].clone();}r=execute(k,qs,None,Some(&r["checkpoint"]),&grant,&cancel).unwrap();}
        panic!("query did not finish")
    }
    #[test]fn unrelated_partial_contradiction_does_not_poison_complete_binding(){
        let k=knowledge(vec![fact("a","ready",json!(["a"]),false,Epistemic::Observed),
            fact("not-a","ready",json!(["a"]),true,Epistemic::Observed),
            fact("b","ready",json!(["b"]),false,Epistemic::Observed),
            fact("b-can","can",json!(["b"]),false,Epistemic::Observed)]);
        let qs=vec![atom("ready",json!([{"var":"x"}]),false),atom("can",json!([{"var":"x"}]),false)];
        let answer=solve(&k,&qs,1);assert_eq!(answer,solve(&k,&qs,10000));
        assert_eq!(answer["status"],"supported");assert_eq!(answer["solutions"][0]["bindings"]["x"],"b");
        assert_eq!(answer["conflicts"],json!([]));
    }
    #[test]fn full_conflict_retains_complete_shared_binding_and_provenance(){
        let k=knowledge(vec![fact("a","ready",json!(["a"]),false,Epistemic::Observed),
            fact("not-a","ready",json!(["a"]),true,Epistemic::Observed),
            fact("a-can","can",json!(["a"]),false,Epistemic::Observed)]);
        let qs=vec![atom("ready",json!([{"var":"x"}]),false),atom("can",json!([{"var":"x"}]),false)];
        let answer=solve(&k,&qs,2);
        assert_eq!(answer["status"],"inconsistent");assert_eq!(answer["solutions"],json!([]));
        assert_eq!(answer["conflicts"][0]["completeBindings"]["x"],"a");
        assert_eq!(answer["conflicts"][0]["completeEvidence"].as_array().unwrap().len(),2);
    }
    #[test]fn conditional_and_negative_evidence_do_not_invent_complete_truth(){
        let k=knowledge(vec![fact("a","ready",json!(["a"]),false,Epistemic::Hypothesis),
            fact("a-can","can",json!(["a"]),false,Epistemic::Observed),
            fact("not-b","ready",json!(["b"]),true,Epistemic::Observed)]);
        let qs=vec![atom("ready",json!([{"var":"x"}]),false),atom("can",json!([{"var":"x"}]),false)];
        let answer=solve(&k,&qs,1);assert_eq!(answer["status"],"conditional");
        assert_eq!(answer["solutions"],json!([]));assert_eq!(answer["conditionalSolutions"][0]["bindings"]["x"],"a");
        let refuted=solve(&k,&[atom("ready",json!(["b"]),false),atom("can",json!(["b"]),false)],1);
        assert_eq!(refuted["status"],"refuted");assert_eq!(refuted["refutationEvidence"][0]["belief"],"not-b");
    }
}
