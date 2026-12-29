//! Reuse the native finite scoped role join in factual, hypothetical and
//! source-attributed conditional worlds. No hypothetical premise or
//! projected conclusion enters the global factual ReasonState.
use super::*;
use std::borrow::Cow;
const SCHEMA:&str="asterion.control.isolated-scoped-role-proof/2";
#[derive(Clone,Serialize,Deserialize)]
struct Branch{schema:String,binding:String,index:usize,current:Option<FactSearch>,matched:Vec<Value>,withheld:BTreeSet<String>,work:u64,#[serde(default)] learned_role_agenda:learned_role_projection::Agenda,#[serde(default)] learned_fact_attempt:bool,#[serde(default)] assumption_context:AssumptionContext,#[serde(default)] withheld_equivalences:BTreeMap<String,Value>}
fn binding(s:&Interaction,q:&Atom,assumptions:&[Atom],extra:&[Value])->Result<String,String>{digest("control.scoped-composed-proof-current",&json!([s.source,s.source_text_origin_offset,s.knowledge.revision,s.time,super::super::super::super::meaning_context::project_identity(s),q,assumptions,extra]))}
fn identity_operand(v:&Value)->bool{matches!(v["mode"].as_str(),Some("named-entity"|"source-resolved-entity"|"exact-entity"|"source-literal"))}
fn exact_polarity_replacement(prior:&Atom,assumption:&Atom)->bool{
 if prior.predicate!=PREDICATE||assumption.predicate!=PREDICATE||prior.negative==assumption.negative||canonical_key(prior)!=canonical_key(&assumption.opposite()){return false;}
 prior.arguments.get(1).and_then(|v|v["roles"].as_array()).is_some_and(|roles|roles.iter().all(|r|identity_operand(&r["operand"])))
}
fn local_fact(a:&Atom,id:String,source:String)->Fact{Fact{id,atom:a.clone(),epistemic:Epistemic::Assumption,sources:vec![source],valid:Interval::default()}}
/// The same exact, non-mutating counterfactual meaning context is used by
/// native flat/quantified rule admission and structured semantic leaf joins.
/// It is separate from target interpretation and never inspects answers.
#[derive(Clone,Default,Serialize,Deserialize)]
pub(in crate::cognition::workspace::dialogue) struct AssumptionContext{
 rows:Vec<learned_role_projection::Agenda>,index:usize,pair_index:usize,#[serde(default)]pub conflicts:Vec<Value>,pub complete:bool
}
impl AssumptionContext{
 pub(in crate::cognition::workspace::dialogue) fn advance(&mut self,s:&Interaction,assumptions:&[Atom],grant:&Value,c:&AtomicBool)->Result<(u64,Value),String>{
  if self.complete{return Ok((0,Value::Null));}
  if self.rows.is_empty(){self.rows=vec![learned_role_projection::Agenda::default();assumptions.len()];}
  if self.rows.len()!=assumptions.len()||self.index>assumptions.len()||self.pair_index>assumptions.len().saturating_mul(assumptions.len()){return Err("E_INTEGRITY: isolated assumption semantic role cursor".into());}
  let maximum=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut work=0u64;
  let interrupted=||json!({"kind":if c.load(Ordering::Acquire){"interrupted"}else{"renewable-work-grant"},"actualHypotheticalAssumptionSemanticClosureRetained":true});
  while self.index<assumptions.len(){
   if work>=maximum||c.load(Ordering::Acquire){return Ok((work,interrupted()));}
   let mut local=grant.clone();local["work"]=json!(maximum.saturating_sub(work));local["memoryBytes"]=json!(memory.saturating_sub(crate::cognition::workspace::serialized_extent(self)?.saturating_mul(8)));
   let i=self.index;let(used,blocker)=match learned_role_projection::advance(s,&assumptions[i],&mut self.rows[i],&local,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Ok((work,json!({"kind":"native-hypothetical-assumption-role-resource","detail":e}))),Err(e)=>return Err(e)};
   work=work.saturating_add(used.max(1));if !self.rows[i].complete{return Ok((work,blocker));}self.index+=1;
  }
  let count=assumptions.len();let pairs=count.saturating_mul(count);
  while self.pair_index<pairs{
   if work>=maximum||c.load(Ordering::Acquire){return Ok((work,interrupted()));}
   let i=self.pair_index/count;let j=self.pair_index%count;self.pair_index+=1;work+=1;if i==j{continue;}
   let(a,b)=(&assumptions[i],&assumptions[j]);let fact=local_fact(b,String::new(),s.source.clone());
   if a.opposite()==*b||exact_polarity_replacement(b,a){self.conflicts.push(json!({"actualOriginalAssumptionOrdinal":i,"actualOtherOriginalAssumptionOrdinal":j,"actualDirectSemanticContradiction":true}));}
   else if let Some((projected,witness))=learned_role_projection::match_fact(a,&fact,&self.rows[i]){if exact_polarity_replacement(b,&projected){self.conflicts.push(json!({"actualOriginalAssumptionOrdinal":i,"actualOtherOriginalAssumptionOrdinal":j,"actualOriginalSemanticRoleWitness":witness}));}}
   if !self.conflicts.is_empty(){break;}
  }
  self.complete=true;Ok((work,Value::Null))
 }
 pub(in crate::cognition::workspace::dialogue) fn qualified_opposites(&self,f:&Fact,assumptions:&[Atom])->Vec<Value>{
  if !self.complete||self.rows.len()!=assumptions.len()||!self.conflicts.is_empty()||f.atom.predicate!=PREDICATE{return vec![];}
  let mut out=vec![];for(i,a)in assumptions.iter().enumerate(){if let Some((projected,witness))=learned_role_projection::match_fact(a,f,&self.rows[i]){if exact_polarity_replacement(&f.atom,&projected){out.push(json!({"actualOriginalAssumptionOrdinal":i,"actualOriginalAssumption":a,"actualQualifiedCounterfactualSourceRoleProjection":witness}));}}}out
 }
}
/// A ground demand keeps the exact native scope and can recognize an
/// independently derived proposition expressed using a different learned
/// lexical relation. The proof is a local inference edge, not a new base
/// fact; its actual native parent remains visible to ancestry qualification.
#[derive(Clone,Default,Serialize,Deserialize)]
pub(in crate::cognition::workspace::dialogue) struct DerivedRoleDemand{agenda:learned_role_projection::Agenda}
impl DerivedRoleDemand{
 pub(in crate::cognition::workspace::dialogue) fn complete(&self)->bool{self.agenda.complete}
 pub(in crate::cognition::workspace::dialogue) fn has_projection_candidates(&self)->bool{self.agenda.has_candidates()}
 pub(in crate::cognition::workspace::dialogue) fn advance(&mut self,s:&Interaction,q:&Atom,grant:&Value,c:&AtomicBool)->Result<(u64,Value),String>{learned_role_projection::advance(s,q,&mut self.agenda,grant,c)}
 pub(in crate::cognition::workspace::dialogue) fn replay_exact(&self,q:&Atom,actual:&Fact)->Option<(Atom,Value)>{
  if !self.complete()||q.validate(true).is_err()||actual.atom.validate(true).is_err(){return None;}
  let (projected,witness)=learned_role_projection::match_fact(q,actual,&self.agenda)?;
  // Unlike ordinary existential/description entailment, a rule edge
  // must be a complete exact ground counterpart of the original demand.
  let(_,roles,_)=atom_fields(q)?;
  if !roles.iter().all(|r|identity_operand(&r["operand"])){return None;}
  let conclusion=if canonical_key(&projected)==canonical_key(&actual.atom){q.clone()}
   else if exact_polarity_replacement(&actual.atom,&projected){q.opposite()}else{return None;};
  if canonical_key(&conclusion)==canonical_key(&actual.atom){return None;}Some((conclusion,witness))
 }
}
fn row<'a>(s:&'a Interaction,assumptions:&[Atom],extra:&[Value],index:usize)->Result<Option<(Cow<'a,Fact>,Value)>,String>{
 if index<assumptions.len(){let atom=&assumptions[index];if atom.predicate!=PREDICATE||atom.validate(true).is_err(){return Ok(None);}let id=digest("control.scoped-branch-local-assumption",&json!([s.source,index,atom]))?;return Ok(Some((Cow::Owned(local_fact(atom,id,s.source.clone())),json!({"actualOriginalBranchAssumption":atom,"actualAssumptionOrdinal":index,"hypotheticalOnly":true}))));}
 let index=index-assumptions.len();if index<extra.len(){let proof=&extra[index];let Ok(atom)=decode::<Atom>(&proof["actualScopedConditionalConclusion"],"actual scoped conditional conclusion")else{return Ok(None);};if atom.predicate!=PREDICATE||atom.validate(true).is_err(){return Ok(None);}let id=digest("control.scoped-branch-local-deduced-premise",&json!([s.source,index,proof]))?;return Ok(Some((Cow::Owned(local_fact(&atom,id,s.source.clone())),json!({"actualOriginalScopedConditionalInference":proof,"hypotheticalOnly":true}))));}
 let Some(f)=s.knowledge.bases.get(index-extra.len())else{return Ok(None);};if f.atom.predicate!=PREDICATE||f.epistemic.conditional()||!f.valid.contains(s.time)||f.sources.first().is_none_or(|source|!registered_utterance(source)||owner_statement_id(source,&f.atom).ok().as_deref()!=Some(f.id.as_str())){return Ok(None);}
 Ok(Some((Cow::Borrowed(f),json!({"actualCurrentAdmittedOriginalSourceFact":f.id,"actualCurrentAdmittedOriginalSourceRoots":f.sources,"hypotheticalOnly":false}))))
}
fn seal(p:&Branch)->Result<Value,String>{let body=json!(p);Ok(json!({"body":body,"digest":digest("control.isolated-scoped-role-proof-state",&body)?}))}
fn pending(p:&Branch,used:u64,blocker:Value)->Result<Value,String>{Ok(json!({"complete":false,"checkpoint":seal(p)?,"progress":{"workThisGrant":used,"actualSourceRolesConsidered":p.index},"blocker":blocker,"worldFactsAsserted":false}))}
pub(in crate::cognition::workspace::dialogue) fn advance(s:&Interaction,q:&Atom,assumptions:&[Atom],extra:&[Value],checkpoint:Option<&Value>,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 advance_inner(s,q,assumptions,extra,checkpoint,grant,c,true)
}
/// Original objective conditions are evaluated in the real current source
/// world. Qualified learned role projections are admitted here exactly as
/// in ordinary scoped inquiries, and in isolated hypothetical branches
/// with independently checked assumption semantics.
pub(in crate::cognition::workspace::dialogue) fn advance_factual(s:&Interaction,q:&Atom,checkpoint:Option<&Value>,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 advance_inner(s,q,&[],&[],checkpoint,grant,c,true)
}
fn advance_inner(s:&Interaction,q:&Atom,assumptions:&[Atom],extra:&[Value],checkpoint:Option<&Value>,grant:&Value,c:&AtomicBool,learned:bool)->Result<Value,String>{
 let pin=if learned{digest("control.factual-scoped-condition-proof",&json!([binding(s,q,assumptions,extra)?,true]))?}else{binding(s,q,assumptions,extra)?};let total=assumptions.len().saturating_add(extra.len()).saturating_add(s.knowledge.bases.len());
 let mut p=if let Some(cursor)=checkpoint{if cursor["digest"].as_str()!=Some(digest("control.isolated-scoped-role-proof-state",&cursor["body"])?.as_str()){return Err("E_INTEGRITY: isolated source scoped role state".into());}let p=decode::<Branch>(&cursor["body"],"isolated scoped role proof cursor")?;if p.schema!=SCHEMA||p.binding!=pin||p.index>total{return Err("E_INTEGRITY: isolated scoped role source changed".into());}p}else{Branch{schema:SCHEMA.into(),binding:pin,index:0,current:None,matched:vec![],withheld:BTreeSet::new(),work:0,learned_role_agenda:Default::default(),learned_fact_attempt:false,assumption_context:Default::default(),withheld_equivalences:BTreeMap::new()}};
 let maximum=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut banks=concept_projection::Banks::new(memory/2);let mut work=0u64;let mut held=crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8);let mut growth=0u64;
 if learned&&!p.learned_role_agenda.complete{
  let (used,blocker)=match learned_role_projection::advance(s,q,&mut p.learned_role_agenda,grant,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return pending(&p,0,json!({"kind":"native-scoped-condition-role-resource","detail":e})),Err(e)=>return Err(e)};
  work=work.saturating_add(used);if !p.learned_role_agenda.complete{p.work=p.work.saturating_add(work);return pending(&p,work,blocker);}
 }
 if learned&&!p.assumption_context.complete{
  let mut local=grant.clone();local["work"]=json!(maximum.saturating_sub(work));local["memoryBytes"]=json!(memory.saturating_sub(held));
  let (used,blocker)=p.assumption_context.advance(s,assumptions,&local,c)?;work=work.saturating_add(used);
  if !p.assumption_context.complete{p.work=p.work.saturating_add(work);return pending(&p,work,blocker);}
 }
 if !p.assumption_context.conflicts.is_empty(){return Ok(json!({"complete":true,"status":"unknown","actualScopedBranchProof":{"atom":q,"status":"unknown","actualOriginalScopedAssumptions":assumptions,"actualIncompatibleOriginalSemanticAssumptions":p.assumption_context.conflicts,"actualExactNativeScopedReadingsConsidered":true,"hypotheticalOnly":true,"worldFactsAsserted":false,"causalIdentificationEstablished":false},"progress":{"workThisGrant":work},"worldFactsAsserted":false}));}
 while p.index<total{
  if work>=maximum||c.load(Ordering::Acquire){p.work=p.work.saturating_add(work);return pending(&p,work,json!({"kind":if c.load(Ordering::Acquire){"interrupted"}else{"renewable-work-grant"}}));}
  if held.saturating_add(growth)>memory/4{held=crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8);growth=0;}if held>memory/3{p.work=p.work.saturating_add(work);return pending(&p,work,json!({"kind":"memory","minimumMemoryBytes":held.saturating_mul(3)}));}
  let source=row(s,assumptions,extra,p.index)?;
  let Some((fact,origin))=source else{p.index+=1;p.learned_fact_attempt=false;work+=1;continue;};
  if p.current.is_none(){
   if origin["hypotheticalOnly"]!=true&&!p.learned_fact_attempt{
    let direct=assumptions.iter().any(|a|exact_polarity_replacement(&fact.atom,a));let mut qualified=vec![];
    if !direct&&learned{let cost=assumptions.len()as u64;if work.saturating_add(cost).saturating_add(1)>maximum{p.work=p.work.saturating_add(work);return pending(&p,work,json!({"kind":"renewable-work-grant","minimumWork":cost.saturating_add(1),"actualHypotheticalEquivalentExclusionPending":true}));}work=work.saturating_add(cost);qualified=p.assumption_context.qualified_opposites(&fact,assumptions);}
    if direct||!qualified.is_empty(){p.withheld.insert(fact.id.clone());if !qualified.is_empty(){let receipt=json!(qualified);growth=growth.saturating_add(crate::cognition::workspace::serialized_extent(&receipt)?.saturating_mul(8));p.withheld_equivalences.insert(fact.id.clone(),receipt);}p.index+=1;p.learned_fact_attempt=false;work+=1;continue;}
   }
   if !learned||!p.learned_fact_attempt{p.current=candidate_in_source_scope(q,&fact);p.learned_fact_attempt=true;work+=1;if p.current.is_some(){continue;}}
   if learned{if work>=maximum{continue;}if let Some((projection,proof))=learned_role_projection::match_fact(q,&fact,&p.learned_role_agenda){if projection!=*q{if let Some(mut search)=candidate_in_source_scope(&projection,&fact){search.learned_query=Some(projection);search.learned_role_proof=proof;p.current=Some(search);}}}work+=1;}
   if p.current.is_none(){p.index+=1;p.learned_fact_attempt=false;}continue;
  }
  let search=p.current.as_mut().unwrap();if search.fact_id!=fact.id{return Err("E_INTEGRITY: isolated scoped role candidate changed".into());}
  let done=match match_step(q,&fact,search,&mut banks,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{p.work=p.work.saturating_add(work);return pending(&p,work,json!({"kind":"native-scoped-role-resource","detail":e}));},Err(e)=>return Err(e)};
  work+=1;growth=growth.saturating_add(1024);
  if done{if !search.bindings.is_empty(){let mut proof=fact_receipt(&fact,q,search)?;proof["actualSeparateScopedSourceOrigin"]=origin;growth=growth.saturating_add(crate::cognition::workspace::serialized_extent(&proof)?.saturating_mul(8));p.matched.push(proof);}let projected=search.learned_query.is_some();p.current=None;if !learned||projected{p.index+=1;p.learned_fact_attempt=false;}}
 }
 let mut yes=false;let mut no=false;let mut unresolved=vec![];for row in &p.matched{
  let strict=row["actualCompleteSourceRoleBindings"].as_array().is_some_and(|v|v.iter().any(|r|r["actualDefiniteDescriptionIdentityUnresolved"]!=true&&r["actualConceptReadingUnresolved"]!=true));
  if strict{if row["actualExplicitSourcePolarityMatchesOriginalQuery"]==true{yes=true;}else{no=true;}}else{unresolved.push(row);}
 }
 let status=match(yes,no){(true,true)=>"inconsistent",(true,false)=>"supported",(false,true)=>"refuted",_=>"unknown"};
 Ok(json!({"complete":true,"status":status,"actualScopedBranchProof":{"atom":q,"status":status,"actualOriginalScopeRoleProofs":p.matched,"actualUnresolvedOriginalScopedRoleReadings":unresolved,"actualWithheldExactOppositeSourceFacts":p.withheld,"actualWithheldQualifiedEquivalentOppositeSourceFacts":p.withheld_equivalences,"actualOriginalScopedAssumptions":assumptions,"actualSourceAttributedConditionalPremises":extra,"actualExactNativeScopedReadingsConsidered":true,"hypotheticalOnly":!assumptions.is_empty()||!extra.is_empty(),"worldFactsAsserted":false,"causalIdentificationEstablished":false},"progress":{"workThisGrant":work},"worldFactsAsserted":false}))
}
