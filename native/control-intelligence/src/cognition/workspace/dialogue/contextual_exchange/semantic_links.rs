//! Shared conversational relevance is computed over actual native
//! proposition identity, acquired role transfers and independently localized
//! source participants. No lexical match or related topic establishes a new
//! factual, temporal, causal, or owner-preference proposition.
use super::*;
#[derive(Default)]
pub(super) struct LinkIndex{
 variants:BTreeMap<(String,usize),Vec<(Atom,Atom,Value)>>,
 named_current:BTreeMap<String,Vec<(Atom,usize,Vec<Value>)>>,
 prior_rows:BTreeMap<String,Vec<Value>>,
 demand:BTreeSet<(String,usize)>,
 pub(super) incomplete:bool,
 current:Vec<Atom>,current_roles:Vec<Value>,revisions:super::revision_relation_index::RevisionRelations,
}
fn current_source_proof(s:&Interaction,atom:&Atom)->Option<Value>{
 if !s.knowledge.query_complete(std::slice::from_ref(atom)){return None;}
 let proof=s.knowledge.query(atom,s.time).ok()?;if proof["closureComplete"]!=true||proof["status"]!="supported"{return None;}
 let actual=proof["positive"].as_array()?.iter().filter(|w|w["sources"].as_array().is_some_and(|roots|roots.iter().any(|root|root==&s.source))).cloned().collect::<Vec<_>>();
 (!actual.is_empty()).then_some(json!({"actualCurrentNativeWitnesses":actual,"actualSourceAttributedCurrentRelation":atom}))
}
fn sig(a:&Atom)->(String,usize){(a.predicate.clone(),a.arguments.len())}
fn exact_role<'a>(rows:&'a [Value],entity:&str,slot:usize)->Vec<&'a Value>{
 rows.iter().filter(|v|v["entity"]==entity&&v["slot"].as_u64()==Some(slot as u64)&&v["actualOriginalRoleFeatureWitness"].is_object()&&v["actualOriginalRoleOccurrenceRoleNotIndependentlyLocalized"]!=true).collect()
}
impl LinkIndex{
 pub(super) fn acquire(s:&Interaction,current:&[Atom],grant:&Value,budget:&mut u64,c:&AtomicBool)->Result<Self,String>{
  let mut out=Self::default();let roles=super::super::referent_context::source_occurrences::current_role_occurrences(s);out.current=current.to_vec();out.current_roles=roles.clone();let turns=conversation_graph::entries(s);
  for atom in current{out.incorporate(atom.clone(),atom.clone(),Value::Null);for (slot,name) in super::super::referent_context::entity_mentions(atom){let actual=exact_role(&roles,name,slot).into_iter().cloned().collect::<Vec<_>>();if !actual.is_empty(){out.named_current.entry(name.into()).or_default().push((atom.clone(),slot,actual));}}}
  let count=current.len().max(1)as u64;
  let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut consumed=0u64;
  for atom in current{
   if c.load(Ordering::Acquire)||*budget==0{out.incomplete=true;break;}
   if !role_equivalence_learning::has_original_role_mapping(s,&atom.predicate,atom.arguments.len()){continue;}
   let mut local=grant.clone();local["work"]=json!((*budget/count).max(1));local["memoryBytes"]=json!(memory.saturating_sub(consumed));
   let mut cursor=Value::Null;let result=role_equivalence_learning::contextual_projection(s,atom,&s.language,&mut cursor,&local,c)?;
   *budget=budget.saturating_sub(result["workThisGrant"].as_u64().unwrap_or(0));
   if result["state"]!="complete"||result["actualCompleteSourceRoleStates"]!=true{out.incomplete=true;continue;}
   let mut inventory_complete=true;let mut accepted=BTreeMap::<(String,usize),Vec<(Atom,Value)>>::new();
   for row in result["candidates"].as_array().into_iter().flatten(){
    if *budget==0||c.load(Ordering::Acquire){out.incomplete=true;inventory_complete=false;break;}*budget-=1;
    let Ok(target)=decode::<Atom>(&row["atom"],"actual conversational learned role candidate")else{continue;};
    if target.validate(true).is_err()||row["sourceDisjointValidated"]!=true||!role_equivalence_learning::qualified_mapping_path_live(s,atom,&target,&row["mappingPath"]){continue;}
    accepted.entry(sig(&target)).or_default().push((target,row.clone()));
   }
   if !inventory_complete{continue;}
   for (_,variants) in accepted{
    // Alternative mappings for one target relation can reorder/negate
    // different participants. Do not select among them by mere recency,
    // a matching prior topic, or a lucky supported result.
    let distinct=variants.iter().map(|(target,_)|target.key()).collect::<BTreeSet<_>>();if distinct.len()!=1{continue;}
    let Some((target,mapping))=variants.into_iter().next()else{continue;};let Some(proof)=current_source_proof(s,&target)else{continue;};
    let witness=json!({"actualIndependentlyLearnedRoleTransfer":mapping,"actualNativeCurrentProjectedProof":proof,"actualCurrentOriginalAtom":atom,"actualProjectedAtom":target,"actualNoImplicitWorldFact":true});
    let extent=crate::cognition::workspace::serialized_extent(&witness)?.saturating_mul(8);if consumed.saturating_add(extent)>memory/8{out.incomplete=true;continue;}consumed=consumed.saturating_add(extent);out.incorporate(atom.clone(),target,witness);
   }
  }
  // Actual owner revisions supply source-disjoint structural pragmatic
  // relevance proposals. They are a distinct, demand-driven context
  // inventory, never semantic equivalence or source proof authority.
  if !s.discourse["sourceKnowledgeRevisionDiscourse"].as_array().is_none_or(Vec::is_empty){
   let allowance=*budget/3;let mut local=allowance;out.revisions=super::revision_relation_index::RevisionRelations::acquire(s,current,&turns,grant,&mut local,c)?;
   *budget=budget.saturating_sub(allowance.saturating_sub(local));out.incomplete|=out.revisions.incomplete;
  }
  // Compute an actual forward/backward dependency envelope. A prior
  // premise can concern a different relation from the utterance while
  // participating in a derivation reached from this exact current fact.
  let mut forward=BTreeMap::<(String,usize),BTreeSet<(String,usize)>>::new();let mut backward=BTreeMap::<(String,usize),BTreeSet<(String,usize)>>::new();
  for rule in &s.knowledge.rules{
   if c.load(Ordering::Acquire)||*budget==0{out.incomplete=true;break;}*budget-=1;
   if rule.epistemic.conditional(){continue;}let target=sig(&rule.conclusion);
   for premise in &rule.premises{forward.entry(sig(premise)).or_default().insert(target.clone());backward.entry(target.clone()).or_default().insert(sig(premise));}
  }
  let mut frontier=out.demand.iter().cloned().collect::<Vec<_>>();let mut reached=out.demand.clone();
  while let Some(key)=frontier.pop(){if *budget==0||c.load(Ordering::Acquire){out.incomplete=true;break;}*budget-=1;for target in forward.get(&key).into_iter().flatten(){if reached.insert(target.clone()){frontier.push(target.clone());}}}
  let mut frontier=reached.iter().cloned().collect::<Vec<_>>();while let Some(key)=frontier.pop(){if *budget==0||c.load(Ordering::Acquire){out.incomplete=true;break;}*budget-=1;for from in backward.get(&key).into_iter().flatten(){if reached.insert(from.clone()){frontier.push(from.clone());}}}
  out.demand.extend(reached);
  // Only actual sealed original source turns supply role-localization
  // witnesses. Resource exhaustion is a partial context, not absent context.
  for row in turns{if c.load(Ordering::Acquire)||*budget==0{out.incomplete=true;break;}*budget-=1;let Some(source)=row["originalSource"].as_str().filter(|v|*v!=s.source&&super::super::turn_synthesis::live_expression_source(s,v))else{continue;};
   if row["actualOriginalProjectIdentity"]!=json!(super::super::super::meaning_context::project_identity(s)){continue;}
   let Some(text)=row["originalText"].as_str().filter(|v|row["actualOriginalTextSha256"]==asterion_store::persistence::hash(v.as_bytes()))else{continue;};let Some(origin)=row["originalUtteranceByteSpan"][0].as_u64()else{continue;};
   let mut roles=vec![];for r in row["actualOriginalSourceRoleOccurrences"].as_array().into_iter().flatten(){if *budget==0||c.load(Ordering::Acquire){out.incomplete=true;break;}*budget-=1;let Some((a,b))=r["originalSourceSpan"][0].as_u64().zip(r["originalSourceSpan"][1].as_u64())else{continue;};let Some((x,y))=a.checked_sub(origin).zip(b.checked_sub(origin))else{continue;};if text.get(x as usize..y as usize)!=r["actualOriginalRoleText"].as_str(){continue;}roles.push(r.clone());}
   if roles.is_empty(){continue;}let receipt=json!({"actualOriginalSource":source,"actualOriginalScopeSpan":row["originalUtteranceByteSpan"],"actualOriginalTurnDigest":row["digest"],"actualOriginalRoleOccurrences":roles});
   let extent=crate::cognition::workspace::serialized_extent(&receipt)?.saturating_mul(8);if consumed.saturating_add(extent)>memory/8{out.incomplete=true;break;}consumed=consumed.saturating_add(extent);out.prior_rows.entry(source.to_owned()).or_default().push(receipt);
  }
  Ok(out)
 }
 fn incorporate(&mut self,original:Atom,target:Atom,witness:Value){let signature=sig(&target);self.demand.insert(signature.clone());self.variants.entry(signature).or_default().push((original,target,witness));}
 pub(super) fn relevant(&self,a:&Atom)->bool{
  self.demand.contains(&sig(a))||super::super::referent_context::entity_mentions(a).iter().any(|(_,entity)|self.named_current.contains_key(*entity))||self.revisions.relevant(a,&self.current)
 }
 pub(super) fn relation(&self,old:&Atom,prior:&Value,budget:&mut u64,c:&AtomicBool)->Vec<Value>{
  let mut result=vec![];let key=sig(old);
  for (original,target,transfer) in self.variants.get(&key).into_iter().flatten(){
   if *budget==0||c.load(Ordering::Acquire){return result;}*budget-=1;
   if target==old||target.opposite()==*old{continue;}
   // Existing exact same-subject rule remains. Acquired lexical variants
   // use their independently verified current-source projection, not a
   // target predicate name as evidence for transfer.
   if old.arguments.len()>1&&target.arguments.first()==old.arguments.first(){
    result.push(json!({"actualCurrentOriginalProposition":original,"actualCurrentComparableProposition":target,"actualExactSharedArgumentRoles":[0],"actualLearnedSemanticRoleTransfer":transfer,"actualNativeComparableRelation":true,"actualPriorProposition":old,"actualSharedRelationRole":0}));continue;
   }
  }
  let source=prior["actualOriginalSource"].as_str().unwrap_or("");let span=&prior["actualOriginalSourceSpan"];let Some((start,end))=span[0].as_u64().zip(span[1].as_u64())else{return result;};
  for row in self.prior_rows.get(source).into_iter().flatten(){if *budget==0||c.load(Ordering::Acquire){return result;}*budget-=1;let Some(roles)=row["actualOriginalRoleOccurrences"].as_array()else{continue;};
   result.extend(self.revisions.relations(old,roles,[start,end],&self.current,&self.current_roles,budget,c));
   for (old_slot,name) in super::super::referent_context::entity_mentions(old){
    let earlier=exact_role(roles,name,old_slot).into_iter().filter(|v|v["originalSourceSpan"][0].as_u64().is_some_and(|v|v>=start)&&v["originalSourceSpan"][1].as_u64().is_some_and(|v|v<=end)).collect::<Vec<_>>();if earlier.is_empty(){continue;}
    for(original,current_slot,actual)in self.named_current.get(name).into_iter().flatten(){
     if *budget==0||c.load(Ordering::Acquire){return result;}*budget-=1;
     // Original role, not the projected canonical position, owns the
     // actual source occurrence. Distinct slots remain explicit.
     if original==old||original.opposite()==*old{continue;}
     result.push(json!({"actualCurrentOriginalProposition":original,"actualPriorProposition":old,"actualOriginalSharedNamedParticipant":name,"actualCurrentSourceRoleSlot":current_slot,"actualPriorSourceRoleSlot":old_slot,"actualCurrentNamedRoleOccurrences":actual,"actualPriorNamedRoleOccurrences":earlier,"actualPriorOwnerTurnDigest":row["actualOriginalTurnDigest"],"actualSourceRoleContinuityOnly":true,"actualWorldIdentityNotExtended":true}));
    }
   }
  }
  result
 }
}
