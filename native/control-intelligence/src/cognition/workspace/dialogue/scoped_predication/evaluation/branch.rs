//! Reuse the native finite scoped role join in factual, hypothetical and
//! source-attributed conditional worlds. No hypothetical premise or
//! projected conclusion enters the global factual ReasonState.
use super::*;
use std::borrow::Cow;
const SCHEMA:&str="asterion.control.isolated-scoped-role-proof/1";
#[derive(Clone,Serialize,Deserialize)]
struct Branch{schema:String,binding:String,index:usize,current:Option<FactSearch>,matched:Vec<Value>,withheld:BTreeSet<String>,work:u64,#[serde(default)] learned_role_agenda:learned_role_projection::Agenda,#[serde(default)] learned_fact_attempt:bool}
fn binding(s:&Interaction,q:&Atom,assumptions:&[Atom],extra:&[Value])->Result<String,String>{digest("control.scoped-composed-proof-current",&json!([s.source,s.source_text_origin_offset,s.knowledge.revision,s.time,super::super::super::super::meaning_context::project_identity(s),q,assumptions,extra]))}
fn identity_operand(v:&Value)->bool{matches!(v["mode"].as_str(),Some("named-entity"|"source-resolved-entity"|"source-literal"|"existential-description"))}
fn exact_polarity_replacement(prior:&Atom,assumption:&Atom)->bool{
 if prior.predicate!=PREDICATE||assumption.predicate!=PREDICATE||prior.negative==assumption.negative||canonical_key(prior)!=canonical_key(&assumption.opposite()){return false;}
 prior.arguments.get(1).and_then(|v|v["roles"].as_array()).is_some_and(|roles|roles.iter().all(|r|identity_operand(&r["operand"])))
}
fn local_fact(a:&Atom,id:String,source:String)->Fact{Fact{id,atom:a.clone(),epistemic:Epistemic::Assumption,sources:vec![source],valid:Interval::default()}}
fn row<'a>(s:&'a Interaction,assumptions:&[Atom],extra:&[Value],index:usize)->Result<Option<(Cow<'a,Fact>,Value)>,String>{
 if index<assumptions.len(){let atom=&assumptions[index];if atom.predicate!=PREDICATE||atom.validate(true).is_err(){return Ok(None);}let id=digest("control.scoped-branch-local-assumption",&json!([s.source,index,atom]))?;return Ok(Some((Cow::Owned(local_fact(atom,id,s.source.clone())),json!({"actualOriginalBranchAssumption":atom,"actualAssumptionOrdinal":index,"hypotheticalOnly":true}))));}
 let index=index-assumptions.len();if index<extra.len(){let proof=&extra[index];let Ok(atom)=decode::<Atom>(&proof["actualScopedConditionalConclusion"],"actual scoped conditional conclusion")else{return Ok(None);};if atom.predicate!=PREDICATE||atom.validate(true).is_err(){return Ok(None);}let id=digest("control.scoped-branch-local-deduced-premise",&json!([s.source,index,proof]))?;return Ok(Some((Cow::Owned(local_fact(&atom,id,s.source.clone())),json!({"actualOriginalScopedConditionalInference":proof,"hypotheticalOnly":true}))));}
 let Some(f)=s.knowledge.bases.get(index-extra.len())else{return Ok(None);};if f.atom.predicate!=PREDICATE||f.epistemic.conditional()||!f.valid.contains(s.time)||f.sources.first().is_none_or(|source|!registered_utterance(source)||owner_statement_id(source,&f.atom).ok().as_deref()!=Some(f.id.as_str())){return Ok(None);}
 Ok(Some((Cow::Borrowed(f),json!({"actualCurrentAdmittedOriginalSourceFact":f.id,"actualCurrentAdmittedOriginalSourceRoots":f.sources,"hypotheticalOnly":false}))))
}
fn seal(p:&Branch)->Result<Value,String>{let body=json!(p);Ok(json!({"body":body,"digest":digest("control.isolated-scoped-role-proof-state",&body)?}))}
fn pending(p:&Branch,used:u64,blocker:Value)->Result<Value,String>{Ok(json!({"complete":false,"checkpoint":seal(p)?,"progress":{"workThisGrant":used,"actualSourceRolesConsidered":p.index},"blocker":blocker,"worldFactsAsserted":false}))}
pub(in crate::cognition::workspace::dialogue) fn advance(s:&Interaction,q:&Atom,assumptions:&[Atom],extra:&[Value],checkpoint:Option<&Value>,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 advance_inner(s,q,assumptions,extra,checkpoint,grant,c,false)
}
/// Original objective conditions are evaluated in the real current source
/// world. Qualified learned role projections are admitted here exactly as
/// in ordinary scoped inquiries, never in hypothetical branches.
pub(in crate::cognition::workspace::dialogue) fn advance_factual(s:&Interaction,q:&Atom,checkpoint:Option<&Value>,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 advance_inner(s,q,&[],&[],checkpoint,grant,c,true)
}
fn advance_inner(s:&Interaction,q:&Atom,assumptions:&[Atom],extra:&[Value],checkpoint:Option<&Value>,grant:&Value,c:&AtomicBool,learned:bool)->Result<Value,String>{
 let pin=if learned{digest("control.factual-scoped-condition-proof",&json!([binding(s,q,assumptions,extra)?,true]))?}else{binding(s,q,assumptions,extra)?};let total=assumptions.len().saturating_add(extra.len()).saturating_add(s.knowledge.bases.len());
 let mut p=if let Some(cursor)=checkpoint{if cursor["digest"].as_str()!=Some(digest("control.isolated-scoped-role-proof-state",&cursor["body"])?.as_str()){return Err("E_INTEGRITY: isolated source scoped role state".into());}let p=decode::<Branch>(&cursor["body"],"isolated scoped role proof cursor")?;if p.schema!=SCHEMA||p.binding!=pin||p.index>total{return Err("E_INTEGRITY: isolated scoped role source changed".into());}p}else{Branch{schema:SCHEMA.into(),binding:pin,index:0,current:None,matched:vec![],withheld:BTreeSet::new(),work:0,learned_role_agenda:Default::default(),learned_fact_attempt:false}};
 let maximum=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut banks=concept_projection::Banks::new(memory/2);let mut work=0u64;let mut held=crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8);let mut growth=0u64;
 if learned&&!p.learned_role_agenda.complete{
  let (used,blocker)=match learned_role_projection::advance(s,q,&mut p.learned_role_agenda,grant,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return pending(&p,0,json!({"kind":"native-scoped-condition-role-resource","detail":e})),Err(e)=>return Err(e)};
  work=work.saturating_add(used);if !p.learned_role_agenda.complete{p.work=p.work.saturating_add(work);return pending(&p,work,blocker);}
 }
 while p.index<total{
  if work>=maximum||c.load(Ordering::Acquire){p.work=p.work.saturating_add(work);return pending(&p,work,json!({"kind":if c.load(Ordering::Acquire){"interrupted"}else{"renewable-work-grant"}}));}
  if held.saturating_add(growth)>memory/4{held=crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8);growth=0;}if held>memory/3{p.work=p.work.saturating_add(work);return pending(&p,work,json!({"kind":"memory","minimumMemoryBytes":held.saturating_mul(3)}));}
  let source=row(s,assumptions,extra,p.index)?;
  let Some((fact,origin))=source else{p.index+=1;p.learned_fact_attempt=false;work+=1;continue;};
  if p.current.is_none(){
   if origin["hypotheticalOnly"]!=true&&assumptions.iter().any(|a|exact_polarity_replacement(&fact.atom,a)){p.withheld.insert(fact.id.clone());p.index+=1;work+=1;continue;}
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
 Ok(json!({"complete":true,"status":status,"actualScopedBranchProof":{"atom":q,"status":status,"actualOriginalScopeRoleProofs":p.matched,"actualUnresolvedOriginalScopedRoleReadings":unresolved,"actualWithheldExactOppositeSourceFacts":p.withheld,"actualOriginalScopedAssumptions":assumptions,"actualSourceAttributedConditionalPremises":extra,"actualExactNativeScopedReadingsConsidered":true,"hypotheticalOnly":!assumptions.is_empty()||!extra.is_empty(),"worldFactsAsserted":false,"causalIdentificationEstablished":false},"progress":{"workThisGrant":work},"worldFactsAsserted":false}))
}
