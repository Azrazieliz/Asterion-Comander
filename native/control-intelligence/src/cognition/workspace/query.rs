//! Resumable conjunctive answers share bindings across all predicates. A missing
//! match is unknown; explicit contradictory witnesses remain visible.
use super::*;
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub(in crate::cognition) enum Projection{Bindings,DistinctCount,GroundedAlternatives,SourceConditional}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Candidate{atom:Atom,evidence:Value}
#[derive(Clone,Debug,Serialize,Deserialize,Default)]
struct IndexedMatches{positive:Vec<usize>,conditional:Vec<usize>}
impl IndexedMatches{
    fn count(&self,source:bool)->usize{self.positive.len()+if source{self.conditional.len()}else{0}}
    fn witness(&self,index:usize,positive_count:usize,source:bool)->Option<usize>{
        if let Some(position)=self.positive.get(index){return Some(*position);}
        if !source{return None;}
        self.conditional.get(index.checked_sub(self.positive.len())?).map(|i|positive_count+*i)
    }
}
static EMPTY_INDEX:IndexedMatches=IndexedMatches{positive:Vec::new(),conditional:Vec::new()};
fn exact_index_key(value:&Value)->Option<String>{
    // Exact equality for these scalar classes is stable. Numeric and compound
    // terms still use the full structural unifier, not an unsafe hash filter.
    if value.is_string()||value.is_boolean(){serde_json::to_string(value).ok()}else{None}
}
fn add_binding_index(index:&mut BTreeMap<String,BTreeMap<String,IndexedMatches>>,bindings:&Value,position:usize,conditional:bool){
    if let Some(values)=bindings.as_object(){for(name,value)in values{
        let keys=index.entry(name.clone()).or_default();
        if let Some(key)=exact_index_key(value){
            let rows=keys.entry(key).or_default();if conditional{rows.conditional.push(position);}else{rows.positive.push(position);}
        }
    }}
}
#[derive(Clone,Debug,Serialize,Deserialize,Default)]
struct Summary{
    positive:Vec<Candidate>,negative:Vec<Candidate>,conditional:Vec<Candidate>,opposites:BTreeMap<String,Vec<Value>>,
    // A source-scoped query can join conditional witnesses, but they are
    // never inserted into the trusted positive relation.
    #[serde(default,skip_serializing_if="Vec::is_empty")] conditional_matches:Vec<usize>,
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")] conditional_opposites:BTreeMap<String,Vec<usize>>,
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")] binding_index:BTreeMap<String,BTreeMap<String,IndexedMatches>>,
}
impl Summary{
    fn candidate_count(&self,source:bool)->usize{
        self.positive.len()+if source{self.conditional_matches.len()}else{0}
    }
    fn candidate(&self,index:usize,source:bool)->Option<(&Candidate,bool)>{
        if let Some(row)=self.positive.get(index){return Some((row,false));}
        if !source{return None;}
        let conditional=*self.conditional_matches.get(index.checked_sub(self.positive.len())?)?;
        self.conditional.get(conditional).map(|row|(row,true))
    }
    fn matching_index(&self,bindings:&Bindings,source:bool)->Option<&IndexedMatches>{
        let mut most_selective:Option<&IndexedMatches>=None;
        for(name,keys)in &self.binding_index{
            if let Some(key)=bindings.get(name).and_then(exact_index_key){
                let rows=keys.get(&key).unwrap_or(&EMPTY_INDEX);
                if most_selective.is_none_or(|old|rows.count(source)<old.count(source)){most_selective=Some(rows);}
            }
        }
        most_selective
    }
    fn index_conditional(&mut self,position:usize){
        let Some(row)=self.conditional.get(position)else{return;};
        if row.evidence["supportsRequestedPolarity"]==true{
            let ordinal=self.conditional_matches.len();
            add_binding_index(&mut self.binding_index,&row.evidence["bindings"],ordinal,true);
            self.conditional_matches.push(position);
        }else{
            self.conditional_opposites.entry(row.atom.key()).or_default().push(position);
        }
    }
}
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
// A complete conjunction retains its original source order for evidence.
// Search frames are independent of that order: each binding can choose the
// most restrictive remaining relation using its current exact join postings.
const UNASSIGNED:usize=usize::MAX;
#[derive(Clone,Debug,Serialize,Deserialize)]
struct JoinFrame{
    row:Solution,
    considered:usize,
    best:Option<(usize,usize,usize)>, // candidate count, unbound roles, relation
    relation:Option<usize>,
    candidate:usize,
}
impl JoinFrame{
    fn with(row:Solution)->Self{Self{row,considered:0,best:None,relation:None,candidate:0}}
}
fn false_value(value:&bool)->bool{!*value}
fn is_zero(value:&u8)->bool{*value==0}
const SCHEMA:&str="asterion.control.conjunctive-query/5";
const SCHEMA_V4:&str="asterion.control.conjunctive-query/4";
const INDEXED_JOIN_SCHEMA:&str="asterion.control.conjunctive-query/3";
const LEGACY_SCHEME:&str="asterion.control.conjunctive-query/2";
#[derive(Clone,Debug,Serialize,Deserialize)]
struct State{
    schema:String,revision:String,queries:Vec<Atom>,time:Option<i64>,stage:String,slot:usize,query:usize,
    summaries:Vec<Summary>,solutions:Vec<Solution>,next:Vec<Solution>,solution:usize,candidate:usize,
    #[serde(default,skip_serializing_if="Option::is_none")] excluded:Option<Value>,
    #[serde(default,skip_serializing_if="Option::is_none")] invalid_ancestry_pin:Option<String>,
    #[serde(default,skip_serializing_if="false_value")] source_conditional:bool,
    #[serde(default,skip_serializing_if="is_zero")] join_index_profile:u8,
    #[serde(default,skip_serializing_if="is_zero")] indexed_scan_profile:u8,
    #[serde(default,skip_serializing_if="false_value")] live_join:bool,
    #[serde(default,skip_serializing_if="Vec::is_empty")] frontier:Vec<JoinFrame>,
    #[serde(default,skip_serializing_if="false_value")] frontier_started:bool,
    work:u64,
}
impl State{
    fn start(knowledge:&ReasonState,queries:&[Atom],time:Option<i64>,excluded:Option<&Value>,projection:Projection)->Self{
        Self{schema:SCHEMA.into(),revision:knowledge.revision.clone(),queries:queries.to_vec(),time,excluded:excluded.cloned(),invalid_ancestry_pin:None,source_conditional:projection==Projection::SourceConditional,join_index_profile:1,indexed_scan_profile:1,stage:"scan".into(),slot:0,query:0,
            summaries:vec![Summary::default();queries.len()],solutions:vec![],next:vec![],solution:0,candidate:0,live_join:true,frontier:vec![],frontier_started:false,work:0}
    }
    fn migrate(&mut self)->bool{
        if self.schema!="asterion.control.conjunctive-query/1"{return false;}
        self.schema=LEGACY_SCHEME.into();
        if self.stage!="scan"{
            // V1 discarded contradicted rows too early. Keep the durable
            // belief scan results and rebuild only that incomplete join.
            self.stage="join".into();self.query=0;self.solution=0;self.candidate=0;
            self.solutions=vec![Solution::root()];self.next.clear();
            return true;
        }
        false
    }
    fn migrate_source_projection(&mut self)->bool{
        if self.source_conditional{return false;}
        self.source_conditional=true;
        // The predecessor source-question cursor retained every conditional
        // witness but joined only trusted rows. Recover the exact indices
        // from that verified scan without rescanning the original source.
        for summary in &mut self.summaries{
            summary.conditional_matches.clear();summary.conditional_opposites.clear();
            for keys in summary.binding_index.values_mut(){for rows in keys.values_mut(){rows.conditional.clear();}}
            for position in 0..summary.conditional.len(){summary.index_conditional(position);}
        }
        if self.stage!="scan"{
            self.stage="join".into();self.query=0;self.solution=0;self.candidate=0;
            self.solutions=if self.live_join{vec![]}else{vec![Solution::root()]};self.next.clear();
            self.frontier.clear();self.frontier_started=false;
            return true;
        }
        false
    }
    fn scan_belief(&mut self,knowledge:&ReasonState,query_index:usize,slot:usize,invalid_ancestry:&BTreeSet<String>)->Result<(),String>{
                    let query=&self.queries[query_index];let summary=&mut self.summaries[query_index];
                    if let Some(b)=&knowledge.beliefs[slot]{if b.valid.contains(self.time)&&!invalid_ancestry.contains(&b.id){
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
                            if b.epistemic.conditional(){
                                let position=summary.conditional.len();summary.conditional.push(candidate);
                                if self.source_conditional{summary.index_conditional(position);}
                            }
                            else if same{
                                if self.join_index_profile==1{add_binding_index(&mut summary.binding_index,&candidate.evidence["bindings"],summary.positive.len(),false);}
                                summary.positive.push(candidate);
                            }
                            else{summary.opposites.entry(b.atom.key()).or_default().push(evidence);summary.negative.push(candidate);}
                        }
                    }}
        Ok(())
    }
    fn live_join_step(&mut self)->Result<(),String>{
        if !self.frontier_started{
            self.frontier_started=true;
            self.frontier.push(JoinFrame::with(Solution{bindings:Bindings::new(),witnesses:vec![UNASSIGNED;self.queries.len()]}));
            return Ok(());
        }
        let Some(frame)=self.frontier.last_mut()else{
            // Stable result order follows original conjunct witness positions,
            // not the opportunistic join order chosen for each binding.
            self.solutions.sort_unstable_by(|a,b|a.witnesses.cmp(&b.witnesses));
            self.stage="complete".into();return Ok(());
        };
        if let Some(q)=frame.relation{
            let source=&frame.row;
            let summary=&self.summaries[q];
            let index=summary.matching_index(&source.bindings,self.source_conditional);
            let count=index.map_or_else(||summary.candidate_count(self.source_conditional),|rows|rows.count(self.source_conditional));
            if frame.candidate>count{return Err("E_CONTINUATION: adaptive join cursor".into());}
            if frame.candidate==count{self.frontier.pop();return Ok(());}
            let ordinal=frame.candidate;frame.candidate+=1;
            let witness=if let Some(rows)=index{
                rows.witness(ordinal,summary.positive.len(),self.source_conditional).ok_or("E_CONTINUATION: missing indexed witness")?
            }else{ordinal};
            let(candidate,_)=summary.candidate(witness,self.source_conditional).ok_or("E_CONTINUATION: missing adaptive candidate")?;
            let mut bindings=source.bindings.clone();
            if semantic::unify_atom(&self.queries[q],&candidate.atom,&mut bindings)?{
                let mut witnesses=source.witnesses.clone();witnesses[q]=witness;
                if witnesses.iter().all(|i|*i!=UNASSIGNED){self.solutions.push(Solution{bindings,witnesses});}
                else{self.frontier.push(JoinFrame::with(Solution{bindings,witnesses}));}
            }
            return Ok(());
        }
        // The last relation is forced by the complete prefix. It does not
        // need another selectivity survey of already satisfied predicates.
        if frame.considered==0&&frame.row.witnesses.iter().filter(|&&w|w==UNASSIGNED).count()==1{
            let q=frame.row.witnesses.iter().position(|&w|w==UNASSIGNED).ok_or("E_CONTINUATION: missing final role")?;
            let summary=&self.summaries[q];
            let count=summary.matching_index(&frame.row.bindings,self.source_conditional)
                .map_or_else(||summary.candidate_count(self.source_conditional),|rows|rows.count(self.source_conditional));
            if count==0{self.frontier.pop();return Ok(());}
            frame.considered=self.queries.len();frame.best=Some((count,0,q));frame.relation=Some(q);return Ok(());
        }
        // Selectivity is renewable: examine one remaining predicate per step,
        // never materialize an entire unfiltered Cartesian prefix.
        if frame.considered<self.queries.len(){
            let q=frame.considered;frame.considered+=1;
            if frame.row.witnesses[q]!=UNASSIGNED{return Ok(());}
            let summary=&self.summaries[q];
            let count=summary.matching_index(&frame.row.bindings,self.source_conditional)
                .map_or_else(||summary.candidate_count(self.source_conditional),|rows|rows.count(self.source_conditional));
            if count==0{self.frontier.pop();return Ok(());}
            let unbound=self.queries[q].arguments.iter().flat_map(semantic::variables)
                .filter(|role|!frame.row.bindings.contains_key(role)).collect::<BTreeSet<_>>().len();
            let score=(count,unbound,q);
            if frame.best.is_none_or(|old|score<old){frame.best=Some(score);}
            return Ok(());
        }
        if let Some((_,_,q))=frame.best{frame.relation=Some(q);return Ok(());}
        if frame.row.witnesses.iter().any(|i|*i==UNASSIGNED){return Err("E_CONTINUATION: adaptive conjunction has no remaining relation".into());}
        let frame=self.frontier.pop().ok_or("E_CONTINUATION: adaptive join frame")?;
        self.solutions.push(frame.row);Ok(())
    }
    fn valid_live_join(&self)->bool{
        if !self.live_join{return self.frontier.is_empty()&&!self.frontier_started;}
        if self.schema!=SCHEMA||!self.next.is_empty(){return false;}
        if !self.frontier_started&&!self.frontier.is_empty(){return false;}
        if self.stage!="join"&&!self.frontier.is_empty(){return false;}
        let n=self.queries.len();
        let valid_row=|row:&Solution|row.witnesses.len()==n&&row.witnesses.iter().zip(&self.summaries).all(|(&index,summary)|
            index==UNASSIGNED||summary.candidate(index,self.source_conditional).is_some());
        // Full completed witnesses are checked during answer assembly.
        // On continuation, validate the active path without revisiting
        // every previously completed solution each quantum.
        self.frontier.iter().enumerate().all(|(depth,frame)|
            valid_row(&frame.row)&&frame.row.witnesses.iter().filter(|&&w|w!=UNASSIGNED).count()==depth
            &&frame.considered<=n
            &&frame.best.is_none_or(|(_,_,q)|q<frame.considered&&frame.row.witnesses[q]==UNASSIGNED)
            &&frame.relation.is_none_or(|q|q<n&&frame.row.witnesses[q]==UNASSIGNED&&frame.best.is_some_and(|(_,_,best)|best==q)))
    }
    fn step(&mut self,knowledge:&ReasonState,projection:Projection,invalid_ancestry:&BTreeSet<String>)->Result<(),String>{
        match self.stage.as_str(){
            "scan"=>{
                if self.indexed_scan_profile==1{
                    if self.query==self.queries.len(){
                        self.stage=if projection==Projection::GroundedAlternatives{"complete"}else{"join"}.into();
                        self.query=0;self.slot=0;
                    }else if let Some(slot)=knowledge.next_query_candidate(&self.queries[self.query],self.slot){
                        self.scan_belief(knowledge,self.query,slot,invalid_ancestry)?;self.slot=slot+1;
                    }else{self.query+=1;self.slot=0;}
                }else if self.slot==knowledge.beliefs.len(){
                    self.stage=if projection==Projection::GroundedAlternatives{"complete"}else{"join"}.into();self.query=0;
                }else if self.query==self.queries.len(){self.slot+=1;self.query=0;}
                else{self.scan_belief(knowledge,self.query,self.slot,invalid_ancestry)?;self.query+=1;}
            },
            "join" if self.live_join=>self.live_join_step()?,
            "join"=>{
                if self.query==self.queries.len(){self.stage="complete".into();}
                else if self.solution==self.solutions.len(){self.solutions=std::mem::take(&mut self.next);self.solution=0;self.candidate=0;self.query+=1;}
                else{
                    let source=&self.solutions[self.solution];let summary=&self.summaries[self.query];
                    let index=if self.join_index_profile==1{summary.matching_index(&source.bindings,self.source_conditional)}else{None};
                    let count=index.map_or_else(||summary.candidate_count(self.source_conditional),|rows|rows.count(self.source_conditional));
                    if self.candidate>count{return Err("E_CONTINUATION: conjunctive indexed join cursor".into());}
                    if self.candidate==count{self.solution+=1;self.candidate=0;}
                    else{
                        let witness=if let Some(rows)=index{
                            rows.witness(self.candidate,summary.positive.len(),self.source_conditional).ok_or("E_CONTINUATION: missing indexed witness")?
                        }else{self.candidate};
                        let (candidate,_)=summary.candidate(witness,self.source_conditional).ok_or("E_CONTINUATION: missing indexed query candidate")?;
                        let mut bindings=source.bindings.clone();
                        // The index excludes only impossible exact scalar
                        // matches. Full unification still checks all terms.
                        if semantic::unify_atom(&self.queries[self.query],&candidate.atom,&mut bindings)?{
                            let mut witnesses=source.witnesses.clone();witnesses.push(witness);
                            self.next.push(Solution{bindings,witnesses});
                        }self.candidate+=1;
                    }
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
            let closure=knowledge.query_complete(&self.queries);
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
        let mut supported=Vec::new();let mut conditional_solutions=Vec::new();
        let mut conflicts=Vec::new();let mut seen=BTreeSet::new();
        let wanted=if count_bindings{self.queries.iter().flat_map(|atom|
            atom.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>()
        }else{BTreeSet::new()};
        let mut bindings_seen=BTreeSet::new();
        let mut exact_count=!wanted.is_empty();
        for row in &self.solutions{
            if row.witnesses.len()!=self.summaries.len()||row.witnesses.contains(&UNASSIGNED){return Err("E_CONTINUATION: incomplete joined evidence".into());}
            let conditional_row=self.source_conditional&&row.witnesses.iter().zip(&self.summaries)
                .any(|(&i,summary)|i>=summary.positive.len());
            let mut evidence=Vec::new();let mut contrary=Vec::new();let mut contradicted=false;
            for (q,(&i,summary)) in row.witnesses.iter().zip(&self.summaries).enumerate(){
                let (candidate,_)=summary.candidate(i,self.source_conditional).ok_or("E_CONTINUATION: missing joined candidate")?;
                evidence.push(&candidate.evidence);
                // Only classify a conflict when this binding made it through
                // the entire conjunction, not just the current prefix.
                let opposite_key=candidate.atom.opposite().key();
                if let Some(opposite)=summary.opposites.get(&opposite_key){
                    if conditional_row{contrary.extend(opposite);}
                    else{
                        contradicted=true;
                        let key=serde_json::to_string(&row.bindings).map_err(|error|error.to_string())?;
                        if seen.insert((q,i,key)){
                            conflicts.push(json!({"query":self.queries[q],"bindings":row.bindings,
                                "positive":candidate.evidence,"negative":opposite}));
                        }
                    }
                }
                if self.source_conditional{
                    if let Some(indices)=summary.conditional_opposites.get(&opposite_key){
                        for &position in indices{
                            contrary.push(&summary.conditional.get(position).ok_or("E_CONTINUATION: conditional witness index")?.evidence);
                        }
                    }
                }
            }
            if conditional_row{
                conditional_solutions.push(json!({"bindings":row.bindings,"evidence":evidence,
                    "contraryEvidence":contrary,"sourceTruthIndependentlyEstablished":false}));
                continue;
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
            else if !conditional_solutions.is_empty(){"conditional"}
            else if summaries.iter().any(|a|a["status"]=="refuted"){"refuted"}else{"unknown"};
        let closure=knowledge.query_complete(&self.queries);
        let aggregate=if count_bindings&&closure&&status=="supported"&&exact_count&&!bindings_seen.is_empty(){
            json!({"operation":"count-distinct-bindings","count":bindings_seen.len(),"verifiedMatchesOnly":true})
        }else{Value::Null};
        let mut answer=json!({"status":status,"conjuncts":summaries,"solutions":supported,"conflicts":conflicts,
            "closureComplete":closure,"absenceIsFalse":false,"aggregate":aggregate});
        if self.source_conditional{
            answer["conditionalSolutions"]=json!(conditional_solutions);
            answer["sourceTruthIndependentlyEstablished"]=json!(false);
        }
        Ok(answer)
    }
}
pub(in crate::cognition) fn validate_exclusion(queries:&[Atom],excluded:Option<&Value>)->Result<(),String>{
    if let Some(terms)=excluded{
        let valid=terms.as_str().is_some_and(|v|!v.is_empty())||
            terms.as_array().is_some_and(|set|!set.is_empty()&&set.iter().all(|v|v.as_str().is_some_and(|name|!name.is_empty()))
                &&set.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>().len()==set.len());
        if !valid||queries.len()!=1||queries[0].arguments.iter().filter(|v|v["var"].is_string()).count()!=1{
            return Err("E_TYPE: excluded query bindings require one open role and exact named values".into());
        }
    }
    Ok(())
}
pub(in crate::cognition) fn execute(knowledge:&ReasonState,queries:&[Atom],time:Option<i64>,checkpoint:Option<&Value>,grant:&Value,
                      projection:Projection,excluded:Option<&Value>,cancel:&AtomicBool)->Result<Value,String>{
    execute_excluding_ancestry(knowledge,queries,time,checkpoint,grant,projection,excluded,&BTreeSet::new(),cancel)
}
/// Read-only query in an already constructed local source world. The
/// caller's independently qualified invalid ancestry is bound to the
/// native query cursor and excluded before candidate indexing or joins,
/// not subtracted from a completed answer or count.
pub(in crate::cognition) fn execute_excluding_ancestry(knowledge:&ReasonState,queries:&[Atom],time:Option<i64>,checkpoint:Option<&Value>,grant:&Value,
                      projection:Projection,excluded:Option<&Value>,invalid_ancestry:&BTreeSet<String>,cancel:&AtomicBool)->Result<Value,String>{
    validate_exclusion(queries,excluded)?;
    let invalid_ancestry_pin=if invalid_ancestry.is_empty(){None}else{Some(digest("control.exact-local-query-invalid-ancestry",&json!(invalid_ancestry))?)};

    if projection==Projection::GroundedAlternatives&&(queries.len()<2||queries.iter().any(|query|query.validate(true).is_err())){
        return Err("E_TYPE: separate grounded alternatives required".into());
    }
    let (mut s,restarted_join)=if let Some(v)=checkpoint{let mut s:State=decode(v,"conjunctive query checkpoint")?;
        if !matches!(s.schema.as_str(),SCHEMA|SCHEMA_V4|INDEXED_JOIN_SCHEMA|LEGACY_SCHEME|"asterion.control.conjunctive-query/1")||s.revision!=knowledge.revision||s.queries!=queries||s.excluded.as_ref()!=excluded||s.invalid_ancestry_pin!=invalid_ancestry_pin||s.time!=time||s.summaries.len()!=queries.len()||s.slot>knowledge.beliefs.len()||s.query>queries.len()||s.solution>s.solutions.len(){
            return Err("E_CONTINUATION: query input identity or cursor".into());
        }
        if s.join_index_profile>1||s.indexed_scan_profile>1||(matches!(s.schema.as_str(),SCHEMA|SCHEMA_V4)&&(s.join_index_profile!=1||s.indexed_scan_profile!=1))||
            (!matches!(s.schema.as_str(),SCHEMA|SCHEMA_V4)&&s.indexed_scan_profile!=0)||
            (s.schema==SCHEMA&&!s.live_join)||!s.valid_live_join()||
            (s.schema=="asterion.control.conjunctive-query/1"&&s.join_index_profile!=0){
            return Err("E_CONTINUATION: unsupported conjunctive index profile".into());
        }
        // The intermediate /2 indexed cursor preserves exactly the same new
        // witness offsets. Upgrade its version rather than allowing an older
        // runtime to interpret those offsets as legacy full-scan positions.
        if s.schema==LEGACY_SCHEME&&s.join_index_profile==1{s.schema=INDEXED_JOIN_SCHEMA.into();}
        if !matches!(s.stage.as_str(),"scan"|"join"|"complete"){
            return Err("E_CONTINUATION: legacy query phase".into());
        }
        let mut restarted=s.migrate();
        if projection==Projection::SourceConditional{restarted|=s.migrate_source_projection();}
        else if s.source_conditional{return Err("E_CONTINUATION: source conditional projection changed".into());}
        if projection==Projection::GroundedAlternatives&&!matches!(s.stage.as_str(),"scan"|"complete"){
            return Err("E_CONTINUATION: alternative query has a conjunctive cursor".into());
        }
        (s,restarted)
    }else{let mut s=State::start(knowledge,queries,time,excluded,projection);s.invalid_ancestry_pin=invalid_ancestry_pin.clone();(s,false)};
    let limit=grant["work"].as_u64().unwrap_or(10000);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let start=s.work;
    let mut size=crate::cognition::workspace::serialized_extent(&s)?.saturating_mul(8);let mut blocker=Value::Null;
    while s.stage!="complete"&&s.work-start<limit{
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"cancelled"});break;}
        if size>memory{blocker=json!({"kind":"memory","minimumMemoryBytes":size});break;}
        let scanned=s.stage=="scan";let q=s.query;let rows=if scanned&&q<s.summaries.len(){let r=&s.summaries[q];(r.positive.len(),r.negative.len(),r.conditional.len())}else{(0,0,0)};
        let before=(s.next.len(),s.frontier.len(),s.solutions.len());s.step(knowledge,projection,invalid_ancestry)?;
        if scanned&&q<s.summaries.len(){
            let r=&s.summaries[q];
            let added=if r.positive.len()>rows.0{r.positive.last()}else if r.negative.len()>rows.1{r.negative.last()}else if r.conditional.len()>rows.2{r.conditional.last()}else{None};
            if let Some(row)=added{size=size.saturating_add(crate::cognition::workspace::serialized_extent(row)?.saturating_mul(16));}
        }
        // Active search depth is bounded by the conjunction, not by the number
        // of partial combinations. When it contracts, reclaim its actual
        // accounted memory without rescanning all retained completed proofs.
        if s.frontier.len()>before.1{if let Some(frame)=s.frontier.last(){size=size.saturating_add(crate::cognition::workspace::serialized_extent(frame)?.saturating_mul(8));}}
        if s.solutions.len()>before.2{if let Some(row)=s.solutions.last(){size=size.saturating_add(crate::cognition::workspace::serialized_extent(row)?.saturating_mul(8));}}
        if s.next.len()>before.0{if let Some(row)=s.next.last(){size=size.saturating_add(crate::cognition::workspace::serialized_extent(row)?.saturating_mul(8));}}
        // Re-anchor from real resident serialization before a conservative
        // running estimate would suspend work, or periodically after popping
        // frames/legacy levels. No original source scan or proof is replayed.
        if size>memory||((s.work-start)&255)==0{size=crate::cognition::workspace::serialized_extent(&s)?.saturating_mul(8);}
    }
    let complete=s.stage=="complete";let answer=if complete{s.answer(knowledge,projection)?}else{Value::Null};
    Ok(json!({"complete":complete,"answer":answer,"checkpoint":s,"blocker":blocker,"progress":{"workThisGrant":s.work-start,"workTotal":s.work,"previousCandidatesReplayed":if restarted_join{Value::Null}else{json!(0)},"legacyJoinRestarted":restarted_join,"exactScalarJoinIndex":s.join_index_profile==1,"indexedBeliefScan":s.indexed_scan_profile==1,"adaptiveBindingJoin":s.live_join}}))
}

#[cfg(test)]
mod conditional_join_tests{
    use super::*;
    #[test]
    fn conditional_join_uses_shared_bindings_and_retains_contrary_source_evidence(){
        let fact=|id:&str,relation:&str,subject:&str,object:&str,negative:bool|Fact{
            id:id.into(),atom:Atom{predicate:relation.into(),arguments:vec![json!(subject),json!(object)],negative},
            epistemic:Epistemic::Hypothesis,sources:vec![format!("source:{id}")],valid:Interval::default()};
        let mut state=ReasonState::new(vec![fact("a","use","lin","paper",false),
            fact("b","use","mira","paper",false),fact("c","keep","lin","glass",false),
            fact("d","keep","kai","glass",false),fact("e","keep","lin","glass",true)],vec![]).unwrap();
        while state.step().unwrap(){}
        let query=vec![Atom{predicate:"use".into(),arguments:vec![json!({"var":"subject"}),json!("paper")],negative:false},
                       Atom{predicate:"keep".into(),arguments:vec![json!({"var":"subject"}),json!("glass")],negative:false}];
        let stop=AtomicBool::new(false);let grant=json!({"work":2,"memoryBytes":64<<20});
        let mut result=execute(&state,&query,None,None,&grant,Projection::SourceConditional,None,&stop).unwrap();
        while result["complete"]!=true{
            result=execute(&state,&query,None,Some(&result["checkpoint"]),&grant,Projection::SourceConditional,None,&stop).unwrap();
        }
        let answer=&result["answer"];
        assert_eq!(answer["status"],"conditional");
        assert_eq!(answer["solutions"],json!([]));
        assert_eq!(answer["conditionalSolutions"].as_array().unwrap().len(),1);
        assert_eq!(answer["conditionalSolutions"][0]["bindings"]["subject"],"lin");
        assert_eq!(answer["conditionalSolutions"][0]["contraryEvidence"].as_array().unwrap().len(),1);
        assert_eq!(answer["conditionalSolutions"][0]["sourceTruthIndependentlyEstablished"],false);
    }
    #[test]
    fn exact_scalar_index_avoids_cartesian_join_without_dropping_proofs(){
        let mut facts=Vec::new();
        for index in 0..120{
            let entity=format!("source-unit-{index}");let path=format!("src/{index}.rs");
            for (p,value) in [("declares",format!("function-{index}")),("path",path)]{
                let id=format!("{p}-{index}");facts.push(Fact{id:id.clone(),atom:Atom{predicate:p.into(),arguments:vec![json!(entity),json!(value)],negative:false},
                    epistemic:Epistemic::Observed,sources:vec![format!("original:{id}")],valid:Interval::default()});
            }
        }
        // Unrelated facts in a repository must not be rescanned for each
        // conjunct. They remain intact and visible to any other relevant query.
        for index in 0..300{let id=format!("unrelated-{index}");facts.push(Fact{id:id.clone(),atom:Atom{predicate:"unrelated".into(),
            arguments:vec![json!(index)],negative:false},epistemic:Epistemic::Observed,sources:vec![format!("original:{id}")],valid:Interval::default()});}
        let mut knowledge=ReasonState::new(facts,vec![]).unwrap();while knowledge.step().unwrap(){}
        let query=vec![Atom{predicate:"declares".into(),arguments:vec![json!({"var":"file"}),json!({"var":"symbol"})],negative:false},
            Atom{predicate:"path".into(),arguments:vec![json!({"var":"file"}),json!({"var":"path"})],negative:false}];
        let stop=AtomicBool::new(false);let grant=json!({"work":67,"memoryBytes":128<<20});
        let mut result=execute(&knowledge,&query,None,None,&grant,Projection::Bindings,None,&stop).unwrap();
        while result["complete"]!=true{result=execute(&knowledge,&query,None,Some(&result["checkpoint"]),&grant,Projection::Bindings,None,&stop).unwrap();}
        assert_eq!(result["answer"]["status"],"supported");
        let matches=result["answer"]["solutions"].as_array().unwrap();assert_eq!(matches.len(),120);
        for row in matches{let entity=row["bindings"]["file"].as_str().unwrap().strip_prefix("source-unit-").unwrap();
            assert_eq!(row["bindings"]["path"],format!("src/{entity}.rs"));assert_eq!(row["evidence"].as_array().unwrap().len(),2);}
        assert!(result["progress"]["workTotal"].as_u64().unwrap()<2000,"{}",result["progress"]);
        // Legacy full-join cursors still produce the identical proof outcome.
        let mut legacy=State::start(&knowledge,&query,None,None,Projection::Bindings);legacy.schema=LEGACY_SCHEME.into();legacy.join_index_profile=0;legacy.indexed_scan_profile=0;
        let old=serde_json::to_value(legacy).unwrap();let grant=json!({"work":50000,"memoryBytes":128<<20});
        let old=execute(&knowledge,&query,None,Some(&old),&grant,Projection::Bindings,None,&stop).unwrap();
        assert_eq!(old["answer"],result["answer"]);assert!(old["progress"]["workTotal"].as_u64().unwrap()>10000);
    }
}
