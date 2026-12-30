//! Renewable source-driven report inquiry agenda. The current objective,
//! retained relevant inquiries and independently typed rule instantiations
//! share one original scope. Original required targets are never capped by
//! count; optional computational discovery advances through an explicit
//! lazy Cartesian frontier under work and resident-memory grants.
use super::*;

#[derive(Clone,Default,Serialize,Deserialize)]
pub(super) struct Agenda{
 stage:String,position:usize,child:usize,rule:usize,
 seen:BTreeMap<String,usize>,unresolved:Vec<Value>,active:Option<RuleCursor>,
}
#[derive(Clone,Serialize,Deserialize)]
struct Variable{identity:String,requirements:Vec<Atom>}
#[derive(Clone,Serialize,Deserialize)]
struct DomainMember{value:String,proofs:Vec<Value>}
#[derive(Clone,Serialize,Deserialize)]
struct RuleCursor{
 id:String,variables:Vec<Variable>,domains:Vec<Vec<DomainMember>>,variable:usize,candidate:usize,
 positions:Vec<usize>,combinations:bool,
}
impl Agenda{
 pub(super) fn unresolved(&self)->&[Value]{&self.unresolved}
 pub(super) fn required_complete(&self)->bool{!self.stage.is_empty()&&self.stage!="original"}
 pub(super) fn required_unresolved(&self)->bool{self.unresolved.iter().any(|row|optional_frontier::required_target(&row["actualOriginalInquiry"]))}
}
pub(super) struct Progress{pub work:u64,pub blocker:Value,pub complete:bool}
fn available_for(current:u64,delta:u64,memory:u64)->Result<(),u64>{let need=current.saturating_add(delta);if need>memory{Err(need)}else{Ok(())}}
fn row_extent(row:&Value,key:&str)->Result<u64,String>{Ok(crate::cognition::workspace::serialized_extent(row)?.saturating_mul(4).saturating_add(key.len()as u64*4+128))}
fn target(agenda:&mut Agenda,out:&mut Vec<Value>,row:Value,current:&mut u64,memory:u64)->Result<Result<(),u64>,String>{
 let atom=match decode::<Atom>(&row["atom"],"original report inquiry"){
  Ok(v)if v.validate(false).is_ok()=>v,
  _=>{let extent=row_extent(&row,"malformed-original-inquiry")?;if let Err(need)=available_for(*current,extent,memory){return Ok(Err(need));}*current=current.saturating_add(extent);agenda.unresolved.push(json!({"actualOriginalInquiry":row,"actualNativeInquiryNotYetRepresentable":true,"worldFactsAsserted":false}));return Ok(Ok(()));}
 };
 let key=atom.key();if let Some(&index)=agenda.seen.get(&key){
  let Some(existing)=out.get_mut(index)else{return Err("E_CONTINUATION: source report target identity".into());};
  if existing==&row||existing["actualAdditionalExactSourceInquiries"].as_array().is_some_and(|v|v.contains(&row)){return Ok(Ok(()));}
  let extent=row_extent(&row,"additional-source-inquiry")?;if let Err(need)=available_for(*current,extent,memory){return Ok(Err(need));}*current=current.saturating_add(extent);
  if !existing["actualAdditionalExactSourceInquiries"].is_array(){existing["actualAdditionalExactSourceInquiries"]=json!([]);}
  existing["actualAdditionalExactSourceInquiries"].as_array_mut().unwrap().push(row);return Ok(Ok(()));
 }
 let extent=row_extent(&row,&key)?;if let Err(need)=available_for(*current,extent,memory){return Ok(Err(need));}
 *current=current.saturating_add(extent);agenda.seen.insert(key,out.len());out.push(row);Ok(Ok(()))
}
fn blocked(work:u64,kind:&str,needed:u64)->Progress{Progress{work,blocker:if kind=="memory"{json!({"kind":"memory","minimumMemoryBytes":needed,"actualOriginalSourceAgendaRetained":true})}else{json!({"kind":"renewable-work-grant","minimumWork":needed,"actualOriginalSourceAgendaRetained":true})},complete:false}}
fn derive_rule(s:&Interaction,index:usize)->Result<Option<RuleCursor>,String>{
 let Some(rule)=s.knowledge.rules.get(index).filter(|r|!r.epistemic.conditional())else{return Ok(None);};
 let vars=rule.conclusion.arguments.iter().flat_map(semantic::variables).collect::<BTreeSet<_>>();
 if vars.is_empty(){return Ok(None);}
 let mut variables=vec![];
 for identity in vars{
  // Bind each distinct original conclusion variable using all its
  // independently typed unary source premises. Unconstrained roles
  // cannot be assigned arbitrarily or imported from a nearby rule.
  let requirements=rule.premises.iter().filter(|p|p.predicate=="be"&&!p.negative&&p.arguments.iter().flat_map(semantic::variables).collect::<BTreeSet<_>>()==BTreeSet::from([identity.clone()])).cloned().collect::<Vec<_>>();
  if requirements.is_empty(){return Ok(None);}
  variables.push(Variable{identity,requirements});
 }
 let n=variables.len();Ok(Some(RuleCursor{id:rule.id.clone(),variables,domains:vec![vec![];n],variable:0,candidate:0,positions:vec![0;n],combinations:false}))
}
fn advance_positions(cursor:&mut RuleCursor)->bool{
 for i in (0..cursor.positions.len()).rev(){cursor.positions[i]+=1;if cursor.positions[i]<cursor.domains[i].len(){return true;}cursor.positions[i]=0;}false
}
fn domain_member(variable:&Variable,name:&str,claims:&BTreeMap<String,Claim>)->Result<Option<DomainMember>,String>{
 let bindings=Bindings::from([(variable.identity.clone(),json!(name))]);let mut proofs=vec![];
 for premise in &variable.requirements{
  let atom=semantic::substitute_atom(premise,&bindings)?;
  if atom.validate(true).is_err(){return Ok(None);}
  let Some(row)=claims.get(&atom.key()).filter(|row|!row.evidence.is_empty()&&row.contrary.is_empty())else{return Ok(None);};
  proofs.push(json!({"actualOriginalRoleVariable":variable.identity,"atom":atom,"actualSourceWitnesses":row.evidence,"contraryEvidence":row.contrary}));
 }
 Ok(Some(DomainMember{value:name.into(),proofs}))
}
pub(super) fn advance(s:&Interaction,claims:&BTreeMap<String,Claim>,topics:&BTreeSet<String>,neighbors:&BTreeSet<String>,agenda:&mut Agenda,targets:&mut Vec<Value>,grant:u64,memory:u64,cancel:&AtomicBool)->Result<Progress,String>{
 if agenda.stage.is_empty(){agenda.stage="original".into();}
 let mut current=crate::cognition::workspace::serialized_extent(agenda)?.saturating_add(crate::cognition::workspace::serialized_extent(targets)?).saturating_mul(4);
 let candidates=topics.union(neighbors).cloned().collect::<Vec<_>>();current=current.saturating_add(candidates.iter().map(|name|name.len()as u64*4+48).fold(0u64,u64::saturating_add));
 if current>memory{return Ok(blocked(0,"memory",current));}
 let mut work=0u64;let initial_targets=targets.len();
 loop{
  // Allow the executive to investigate each newly discovered source
  // inquiry before optional search consumes its remaining grant.
  if targets.len()>initial_targets{return Ok(Progress{work,blocker:Value::Null,complete:false});}
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native report source inquiry agenda".into());}
  if work>=grant{return Ok(blocked(work,"work",1));}
  match agenda.stage.as_str(){
   "original"=>{
    let Some(row)=s.meaning["explicitTargets"].as_array().and_then(|v|v.get(agenda.position))else{agenda.stage="retained-goals".into();agenda.position=0;agenda.child=0;return Ok(Progress{work,blocker:Value::Null,complete:false});};work+=1;
    let mut original=row.clone();original["actualOriginalOwnerRequiredReportTarget"]=json!(true);if let Err(need)=target(agenda,targets,original,&mut current,memory)?{return Ok(blocked(work,"memory",need));}agenda.position+=1;
   },
   "retained-goals"|"retained-queries"=>{
    let goals=agenda.stage=="retained-goals";let records=if goals{&s.discourse["sourceGoalAgenda"]}else{&s.discourse["sourceDialoguePurposes"]};
    let Some(record)=records.as_array().and_then(|v|v.get(agenda.position))else{agenda.stage=if goals{"retained-queries"}else{"derive"}.into();agenda.position=0;agenda.child=0;continue;};
    let rows=if goals{&record["goals"]}else if record["query"]["act"]=="query"{&record["query"]["atoms"]}else{&Value::Null};
    let Some(row)=rows.as_array().and_then(|v|v.get(agenda.child))else{agenda.position+=1;agenda.child=0;work+=1;continue;};
    work+=1;let atom=decode::<Atom>(row,"retained relevant report inquiry").ok();
    if let Some(atom)=atom.filter(|a|touches(a,topics)&&a.validate(false).is_ok()){
     let proposal=if goals{json!({"atom":atom,"origin":"retained-owner-goal","originalGoalSource":record["goalSource"],"originalGoalComponents":record["goalComponents"],"newQuestionNotNewFact":true})}
      else{json!({"atom":atom,"origin":"retained-query-component-associated-inquiry","actualOriginalCompoundQueryNotFlattenedIntoAnswer":true,"originalQuestionSource":record["originalSource"],"originalQuestionText":record["originalText"],"actualOriginalRetainedQueryScope":record["query"],"newQuestionNotNewFact":true})};
     if let Err(need)=target(agenda,targets,proposal,&mut current,memory)?{return Ok(blocked(work,"memory",need));}
    }agenda.child+=1;
   },
   "derive"=>{
    if agenda.rule>=s.knowledge.rules.len(){return Ok(Progress{work,blocker:Value::Null,complete:true});}
    if agenda.active.is_none(){
     // Charging the actual rule examination prevents large rule sets
     // without sufficient variable constraints from becoming free work.
     work+=1;let Some(cursor)=derive_rule(s,agenda.rule)?else{agenda.rule+=1;continue;};
     let extent=crate::cognition::workspace::serialized_extent(&cursor)?.saturating_mul(4);
     if let Err(need)=available_for(current,extent,memory){return Ok(blocked(work,"memory",need));}current=current.saturating_add(extent);agenda.active=Some(cursor);continue;
    }
    let mut cursor=agenda.active.take().ok_or("E_STATE: source report rule cursor")?;
    let rule=s.knowledge.rules.get(agenda.rule).filter(|rule|rule.id==cursor.id&&!rule.epistemic.conditional()).ok_or("E_CONTINUATION: source report rule changed")?;
    if !cursor.combinations{
     if cursor.variable>=cursor.variables.len(){
      if cursor.domains.iter().any(Vec::is_empty){current=current.saturating_sub(crate::cognition::workspace::serialized_extent(&cursor)?.saturating_mul(4));agenda.rule+=1;continue;}
      cursor.combinations=true;agenda.active=Some(cursor);continue;
     }
     if cursor.candidate>=candidates.len(){cursor.variable+=1;cursor.candidate=0;agenda.active=Some(cursor);continue;}
     let cost=cursor.variables[cursor.variable].requirements.len().max(1)as u64;
     if grant.saturating_sub(work)<cost{agenda.active=Some(cursor);return Ok(blocked(work,"work",cost));}work+=cost;
     if let Some(member)=domain_member(&cursor.variables[cursor.variable],&candidates[cursor.candidate],claims)?{
      let extent=crate::cognition::workspace::serialized_extent(&member)?.saturating_mul(4).saturating_add(32);
      if let Err(need)=available_for(current,extent,memory){agenda.active=Some(cursor);return Ok(blocked(work,"memory",need));}current=current.saturating_add(extent);cursor.domains[cursor.variable].push(member);
     }cursor.candidate+=1;agenda.active=Some(cursor);continue;
    }
    let charge=cursor.variables.len().max(1)as u64;
    if grant.saturating_sub(work)<charge{agenda.active=Some(cursor);return Ok(blocked(work,"work",charge));}work+=charge;
    let mut bindings=Bindings::new();for(i,var)in cursor.variables.iter().enumerate(){let member=cursor.positions.get(i).and_then(|position|cursor.domains.get(i).and_then(|domain|domain.get(*position))).ok_or("E_CONTINUATION: source report exact variable domain cursor")?;bindings.insert(var.identity.clone(),json!(member.value));}
    let atom=semantic::substitute_atom(&rule.conclusion,&bindings)?;
    if atom.validate(true).is_ok()&&touches(&atom,topics)&&!claims.contains_key(&atom.key()){
     let witnesses=cursor.domains.iter().enumerate().flat_map(|(i,domain)|domain[cursor.positions[i]].proofs.clone()).collect::<Vec<_>>();
     let proposal=json!({"atom":atom,"origin":"independently-derived-source-rule-inquiry","sourceRule":rule.id,"sourceRuleRoots":rule.sources,"actualCompleteConclusionVariableBinding":bindings,"originalRoleClassWitnesses":witnesses,"newQuestionNotNewFact":true});
     if let Err(need)=target(agenda,targets,proposal,&mut current,memory)?{agenda.active=Some(cursor);return Ok(blocked(work,"memory",need));}
    }
    if advance_positions(&mut cursor){agenda.active=Some(cursor);}else{let extent=crate::cognition::workspace::serialized_extent(&cursor)?.saturating_mul(4);current=current.saturating_sub(extent);agenda.rule+=1;}
   },
   _=>return Err("E_STATE: native synthesis source agenda stage".into())
  }
 }
}
