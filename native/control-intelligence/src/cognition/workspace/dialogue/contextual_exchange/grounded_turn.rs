//! The current semantic conversational frontier may be an admitted owner
//! assertion or an independently answered native question. A question is
//! never treated as new factual evidence supplied by its speaker.
use super::*;
#[derive(Default)]
pub(in crate::cognition::workspace::dialogue) struct Current{
 pub(in crate::cognition::workspace::dialogue) atoms:Vec<Atom>,pub(in crate::cognition::workspace::dialogue) claims:Vec<Value>,
 pub(in crate::cognition::workspace::dialogue) groups:BTreeMap<String,BTreeMap<String,BTreeSet<String>>>,
 pub(super) assertion:bool,
}
impl Current{
 fn add(&mut self,atom:&Atom,beliefs:&[Value],binding:&str,claim:Value){
  if !self.groups.contains_key(&atom.key()){self.atoms.push(atom.clone());}
  for witness in beliefs{if let Some(id)=witness["belief"].as_str(){self.groups.entry(atom.key()).or_default().entry(id.into()).or_default().insert(binding.into());}}
  self.claims.push(claim);
 }
 pub(super) fn groups_for(&self,atom:&Atom,id:&str)->Option<&BTreeSet<String>>{self.groups.get(&atom.key())?.get(id)}
 pub(super) fn contains(&self,atom:&Atom)->bool{self.groups.contains_key(&atom.key())}
}
fn live_witnesses(s:&Interaction,atom:&Atom,rows:&[Value])->Vec<Value>{
 if s.knowledge.live_relation_beliefs(&atom.predicate,atom.arguments.len(),s.time).any(|b|b.atom==atom.opposite()&&!b.epistemic.conditional()){return vec![];}
 rows.iter().filter(|row|row["atom"]==json!(atom)&&s.knowledge.live_relation_beliefs(&atom.predicate,atom.arguments.len(),s.time).any(|b|b.atom==*atom&&!b.epistemic.conditional()&&b.valid.contains(s.time)&&row["belief"].as_str()==Some(b.id.as_str())&&row["sources"]==json!(b.sources))).cloned().collect()
}
pub(in crate::cognition::workspace::dialogue) fn acquire(s:&Interaction,original:&[Atom],remaining:&mut u64,memory:u64,c:&AtomicBool)->Result<Option<Current>,String>{
 let assertion=s.meaning["act"]=="assert";let mut result=Current{assertion,..Current::default()};
 if assertion{
  let id=digest("control.current-source-conversation-binding",&json!([s.source,s.text,original]))?;
  for atom in original{
   if *remaining==0||c.load(Ordering::Acquire)||atom.validate(true).is_err(){return Ok(None);}*remaining-=1;
   let Some(proof)=super::source_proof(s,atom)?else{return Ok(None);};let witnesses=proof["actualCurrentOwnerSourceWitnesses"].as_array().cloned().unwrap_or_default();let live=live_witnesses(s,atom,&witnesses);if live.is_empty(){return Ok(None);}
   result.add(atom,&live,&id,json!({"actualOriginalProposition":atom,"actualSourceProof":proof,"actualCurrentSourceStatementAlreadyIndependentlyAdmitted":true,"actualCompleteOriginalTurnBinding":id}));
  }
  return Ok(Some(result));
 }
 if s.meaning["act"]!="query"||s.answers["absenceIsFalse"]!=false||s.answers["conditionalSolutions"].as_array().is_some_and(|v|!v.is_empty())||s.answers["reviewedSourceQuery"].is_object()||s.meaning["roleEquivalenceTransfer"].is_array(){return Ok(None);}
 let vars=original.iter().flat_map(|a|a.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>();
 let rows=s.answers["solutions"].as_array().map(Vec::as_slice).unwrap_or(&[]);if rows.is_empty(){return Ok(None);}
 let mut seen=BTreeSet::<String>::new();let mut extent=0u64;
 for row in rows{
  if *remaining==0||c.load(Ordering::Acquire){return Ok(None);}*remaining-=1;
  let bindings:Bindings=decode(&row["bindings"],"current verified conversational answer binding")?;
  if bindings.len()!=vars.len()||vars.iter().any(|v|bindings.get(v).is_none_or(|x|!semantic::variables(x).is_empty())){return Ok(None);}
  let id=digest("control.current-source-conversation-binding",&json!([s.source,s.text,original,bindings]))?;if !seen.insert(id.clone()){continue;}
  let records=row["evidence"].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut grounded=vec![];
  for query in original{
   if *remaining==0||c.load(Ordering::Acquire){return Ok(None);}*remaining-=1;
   let atom=semantic::substitute_atom(query,&bindings)?;if atom.validate(true).is_err(){return Ok(None);}
   let live=live_witnesses(s,&atom,records);if live.is_empty(){return Ok(None);}grounded.push((atom,live));
  }
  // One binding group must have ALL original conjunct witnesses. A later
  // conversational consequence may join current proofs only within a
  // compatible original group, never across unrelated answer alternatives.
  for(atom,witnesses)in grounded{
   let claim=json!({"actualOriginalProposition":atom,"actualCurrentNativeAnswerWitnesses":witnesses,"actualOriginalAnswerBinding":bindings,"actualCompleteOriginalTurnBinding":id,"actualWholeOriginalConjunctiveBindingIndependentlyProved":true,"currentQuestionNotFactualSource":true});
   extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(&claim)?.saturating_mul(8));if extent>memory/4{return Ok(None);}
   result.add(&atom,&witnesses,&id,claim);
  }
 }
 Ok((!result.claims.is_empty()).then_some(result))
}
