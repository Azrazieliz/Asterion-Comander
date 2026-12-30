//! A compositional interpretation is a factorized domain of original
//! clause occurrences, not a Cartesian list of guessed whole answers.
//! Keep exact original roles through independently qualified permutations
//! and resume one compatible native proof at a time.
use super::*;
const FIELD:&str="actualCompositionalLexicalProofCursor";
const SCHEMA:&str="asterion.control.compositional-source-sense-portfolio/1";
#[derive(Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Cursor{
    schema:String,binding:String,pub(super) domains:Vec<Vec<Value>>,role_cursor:Value,role_done:bool,factor_rows:Vec<Value>,lexical_cursor:super::LexicalCandidateCursor,
    pub(super) incomplete_domains:Vec<Value>,pub(super) changed:bool,
    indices:Vec<usize>,depth:usize,selected:Vec<Value>,active:Option<Value>,
    pub(super) completed:Vec<Value>,pub(super) proofs:BTreeMap<String,Value>,pub(super) visited:u64,finished:bool,
}
fn pin(s:&Interaction,original:&[Atom])->Result<String,String>{
    // The active interpretation, exact original source, project and knowledge
    // must all remain unchanged to reuse a partial native proof.
    digest("control.original-compositional-source-sense-portfolio",&json!([
        s.source,s.text,s.source_text_origin_offset,s.language,s.time,s.knowledge.revision,
        super::super::super::meaning_context::project_identity(s),s.meaning,original,
        s.discourse["roleEquivalenceLearning"],s.discourse["sourceKnowledgeRevisionDiscourse"]
    ]))
}
impl Cursor{
    fn new(binding:String)->Self{Self{schema:SCHEMA.into(),binding,domains:vec![],role_cursor:Value::Null,role_done:false,factor_rows:vec![],lexical_cursor:super::LexicalCandidateCursor::default(),incomplete_domains:vec![],changed:false,indices:vec![],depth:0,selected:vec![],active:None,completed:vec![],proofs:BTreeMap::new(),visited:0,finished:false}}
    pub(super) fn take(s:&mut Interaction,original:&[Atom])->Result<Self,String>{
        let binding=pin(s,original)?;
        let Some(record)=s.answers.as_object_mut().and_then(|v|v.remove(FIELD))else{return Ok(Self::new(binding));};
        let body=&record["body"];
        if record["digest"]!=digest("control.compositional-source-sense-proof-cursor",body)?{return Err("E_INTEGRITY: original lexical portfolio cursor".into());}
        let state:Self=decode(body,"native source sense proof portfolio")?;
        if state.schema!=SCHEMA||state.binding!=binding||state.domains.len()>original.len()||state.depth!=state.selected.len()||state.indices.len()>original.len(){return Ok(Self::new(binding));}
        // A source mapping may have been withdrawn without changing factual
        // Knowledge. Never retain a proof over a withdrawn role equivalence.
        for row in state.domains.iter().flatten().chain(state.factor_rows.iter()){
            if row["actualAcquiredRoleMappingPath"].is_array(){
                let a:Atom=decode(&row["sourceOriginalAtom"],"source role portfolio original")?;
                let b:Atom=decode(&row["atom"],"source role portfolio projected")?;
                if !super::super::role_equivalence_learning::qualified_mapping_path_live(s,&a,&b,&row["actualAcquiredRoleMappingPath"]){return Ok(Self::new(binding));}
            }
        }
        Ok(state)
    }
    pub(super) fn suspend(&self,s:&mut Interaction,blocker:Value)->Result<(),String>{
        let body=json!(self);let hash=digest("control.compositional-source-sense-proof-cursor",&body)?;
        s.answers[FIELD]=json!({"body":body,"digest":hash});
        s.blocker=blocker;
        Ok(())
    }
    fn remaining_memory(&self,s:&Interaction,memory:u64)->Result<u64,String>{
        let held=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8).saturating_add(crate::cognition::workspace::serialized_extent(self)?.saturating_mul(8));
        Ok(memory.saturating_sub(held))
    }
    pub(super) fn acquire(&mut self,s:&Interaction,original:&[Atom],grant:&Value,remaining:&mut u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
        let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
        while self.domains.len()<original.len(){
            if cancel.load(Ordering::Acquire){return Ok(Some(json!({"kind":"interrupted","actualOriginalLexicalInventoryRetained":true})));}
            if *remaining==0{return Ok(Some(json!({"kind":"renewable-work-grant","actualOriginalLexicalInventoryRetained":true})));}
            let q=&original[self.domains.len()];let available=self.remaining_memory(s,memory)?;
            if available==0{return Ok(Some(json!({"kind":"memory","actualOriginalLexicalInventoryRetained":true})));}
            if self.factor_rows.is_empty(){self.factor_rows.push(json!({"atom":q,"sourceOriginalAtom":q,"exactOriginalPredicate":true,"originalReadingRetainedIndependentlyOfAnswer":true}));}
            // Actual learned source disjoint role bijections are independent
            // of the lexical dictionary and are valid for arbitrary arity.
            if !self.role_done&&super::super::role_equivalence_learning::has_original_role_mapping(s,&q.predicate,q.arguments.len()){
                let local=json!({"work":*remaining,"memoryBytes":available});
                let result=super::super::role_equivalence_learning::contextual_projection(s,q,&s.language,&mut self.role_cursor,&local,cancel)?;
                let spent=result["workThisGrant"].as_u64().unwrap_or(0).min(*remaining);*remaining-=spent;
                if result["state"]!="complete"{return Ok(Some(result["blocker"].clone()));}
                for row in result["candidates"].as_array().into_iter().flatten(){
                    let target:Atom=decode(&row["atom"],"native role portfolio projected atom")?;
                    if target==*q||!super::super::role_equivalence_learning::qualified_mapping_path_live(s,q,&target,&row["mappingPath"]){continue;}
                    self.factor_rows.push(json!({"atom":target,"sourceOriginalAtom":q,"actualAcquiredRoleMappingPath":row["mappingPath"],"sourceRoleAlternatives":row["actualSourceSenseAlternatives"],"lexicalInterpretationCandidateOnly":true,"actualIndependentlyQualifiedSourceRolePermutation":true}));
                }
            }
            self.role_done=true;
            // The original lexical banks are useful proposals only. Missing
            // dictionaries or unsupported grammar in one clause do not erase
            // the other original exact clauses or learned role alternatives.
            let established=super::parse_predicate(&q.predicate).is_some()&&(1..=2).contains(&q.arguments.len());
            if established&&*remaining>0{
                let local=json!({"work":*remaining,"memoryBytes":available});
                let mut english=control_language_structure::lexical_knowledge::Bank::new(available/4);
                let mut foreign=control_language_structure::interlingual_bank::Bank::new(available/2);
                let before=*remaining;
                match super::alternatives(s,q,&local,cancel,&mut english,&mut foreign,s.meaning["act"]=="query",remaining,&mut self.lexical_cursor,&mut self.factor_rows,&mut self.incomplete_domains,self.domains.len()){
                    Ok(true)=>{},
                    Ok(false)=>return Ok(Some(json!({"kind":"renewable-work-grant","actualOriginalLexicalCandidateCursorRetained":true}))),
                    Err(e) if e.starts_with("E_RESOURCE")=>self.incomplete_domains.push(json!({"originalClauseOccurrence":self.domains.len(),"originalAtom":q,"reason":e,"actualLexicalCandidateInventoryClosed":false})),
                    Err(e) if e.starts_with("E_CANCELLED")=>return Ok(Some(json!({"kind":"interrupted","detail":e}))),
                    Err(e)=>return Err(e),
                }
                if before==*remaining{*remaining=remaining.saturating_sub(1);}
            }else if established{
                return Ok(Some(json!({"kind":"renewable-work-grant","actualOriginalLexicalCandidateCursorRetained":true})));
            }
            let mut unique=BTreeMap::<String,Value>::new();
            for row in std::mem::take(&mut self.factor_rows){
                let key=json!([row["atom"],row["actualAcquiredRoleMappingPath"],row["sourceBoundReferenceProjection"],row["directionalPositiveOnly"],row["localCorrectionInterpretation"]]).to_string();
                unique.entry(key).or_insert(row);
            }
            let values=unique.into_values().collect::<Vec<_>>();
            self.changed|=values.iter().any(|r|r["lexicalInterpretationCandidateOnly"]==true);
            self.domains.push(values);self.role_cursor=Value::Null;self.role_done=false;self.lexical_cursor=super::LexicalCandidateCursor::default();
            *remaining=remaining.saturating_sub(1);
        }
        if self.indices.is_empty(){self.indices=vec![0;original.len()];}
        Ok(None)
    }
    pub(super) fn solve(&mut self,s:&Interaction,original:&[Atom],grant:&Value,remaining:&mut u64,projection:query::Projection,cancel:&AtomicBool)->Result<Option<Value>,String>{
        let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
        while !self.finished{
            if cancel.load(Ordering::Acquire){return Ok(Some(json!({"kind":"interrupted","actualProvedLexicalBranchesRetained":true})));}
            if *remaining==0{return Ok(Some(json!({"kind":"renewable-work-grant","actualProvedLexicalBranchesRetained":true})));}
            let available=self.remaining_memory(s,memory)?;
            if available==0{return Ok(Some(json!({"kind":"memory","actualProvedLexicalBranchesRetained":true})));}
            if self.depth==original.len(){
                let candidate=self.selected.iter().map(|r|decode::<Atom>(&r["atom"],"source sense candidate proof atom")).collect::<Result<Vec<_>,_>>()?;
                let proof_key=digest("control.exact-lexical-portfolio-native-query",&json!([self.binding,candidate,s.meaning["act"],s.meaning["excludedBinding"]]))?;
                if !self.proofs.contains_key(&proof_key){
                    if candidate.as_slice()==original&&self.active.is_none()&&s.answers["closureComplete"]==true{
                        self.proofs.insert(proof_key.clone(),s.answers.clone());*remaining-=1;
                    }else{
                        let local=json!({"work":*remaining,"memoryBytes":available});
                        let result=query::execute(&s.knowledge,&candidate,s.time,self.active.as_ref(),&local,projection,s.meaning.get("excludedBinding"),cancel)?;
                        let spent=result["progress"]["workThisGrant"].as_u64().unwrap_or(0).min(*remaining);*remaining-=spent;
                        if result["complete"]!=true{
                            self.active=Some(result["checkpoint"].clone());return Ok(Some(result["blocker"].clone()));
                        }
                        self.proofs.insert(proof_key.clone(),result["answer"].clone());
                        if spent==0{*remaining=remaining.saturating_sub(1);}
                    }
                }else{*remaining-=1;}
                self.active=None;self.visited=self.visited.saturating_add(1);
                self.completed.push(json!({"originalRelationReadings":self.selected,"candidateQueryAtoms":candidate,"actualExactNativeProofIdentity":proof_key}));
                self.depth-=1;self.selected.pop();self.indices[self.depth]+=1;
                continue;
            }
            let k=self.depth;
            if self.indices[k]>=self.domains[k].len(){
                self.indices[k]=0;
                if k==0{self.finished=true;break;}
                self.depth-=1;self.selected.pop();self.indices[self.depth]+=1;continue;
            }
            self.selected.push(self.domains[k][self.indices[k]].clone());
            *remaining-=1;
            if !super::compatible_participants(&self.selected){self.selected.pop();self.indices[k]+=1;continue;}
            self.depth+=1;
        }
        Ok(None)
    }
}
/// Compose the actual role permutations, not the incidental order in which
/// two grammatical surfaces enumerate their participants.
pub(super) fn role_positions(row:&Value,arity:usize)->Option<Vec<usize>>{
    let mut origin=(0..arity).collect::<Vec<_>>();
    if let Some(path)=row["actualAcquiredRoleMappingPath"].as_array(){
        for edge in path{
            let positions=edge["mapping"]["targetRoleFromSource"].as_array()?;
            if positions.len()!=arity{return None;}
            origin=positions.iter().map(|v|origin.get(usize::try_from(v.as_u64()?).ok()?).copied()).collect::<Option<Vec<_>>>()?;
            if origin.iter().copied().collect::<BTreeSet<_>>().len()!=arity{return None;}
        }
    }
    Some(origin)
}
