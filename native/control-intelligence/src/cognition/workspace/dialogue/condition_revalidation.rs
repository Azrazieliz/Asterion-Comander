//! Read-only grounded condition evaluation shared by task continuity and
//! intent review. A structured native source predicate is not equivalent to
//! an opaque ReasonState key: qualifiers, polarity, operand identities and
//! independently qualified learned role relations must all be evaluated.
use super::*;

pub(super) fn evaluate(s:&Interaction,a:&Atom,grant:&Value,remaining:&mut u64,c:&AtomicBool)->Result<Option<Value>,String>{
 if *remaining==0||c.load(Ordering::Acquire)||a.validate(true).is_err(){return Ok(None);}
 if a.predicate=="source_scoped_predication"{
  let mut local=grant.clone();local["work"]=json!(*remaining);
  let result=super::scoped_predication::evaluation::branch::advance_factual(s,a,None,&local,c)?;
  *remaining=remaining.saturating_sub(result["progress"]["workThisGrant"].as_u64().unwrap_or(0));
  if result["complete"]!=true{return Ok(None);}
  // As in ordinary native scoped inquiry, include an independently
  // admitted owner conditional derivation, if one is applicable. A
  // declared rule conclusion is proof, not a separately observed fact.
  local["work"]=json!(*remaining);
  let conditional=super::composed_scope::direct_declared_conditional_proof(s,a,None,&local,c)?;
  if let Some(proof)=&conditional{
   *remaining=remaining.saturating_sub(proof["progress"]["workThisGrant"].as_u64().unwrap_or(0));
   if proof["complete"]!=true{return Ok(None);}
  }
  let supplied=conditional.as_ref().and_then(|p|p["actualScopedGroundProofs"].as_array()).and_then(|v|v.first()).filter(|r|r["actualIsolatedSourceProof"]["actualOwnerConditionalRuleWitnesses"].as_array().is_some_and(|v|!v.is_empty())).and_then(|r|r["actualScopedBranchStatus"].as_str());
  let direct=result["status"].as_str().unwrap_or("unknown");let yes=matches!(direct,"supported"|"inconsistent")||matches!(supplied,Some("supported"|"inconsistent"));let no=matches!(direct,"refuted"|"inconsistent")||matches!(supplied,Some("refuted"|"inconsistent"));let status=match(yes,no){(true,true)=>"inconsistent",(true,false)=>"supported",(false,true)=>"refuted",_=>"unknown"};
  return Ok(Some(json!({"status":status,"closureComplete":true,"actualScopedConditionProof":result["actualScopedBranchProof"],"actualOwnerDeclaredConditionalSourceProof":conditional,"absenceIsFalse":false,"originalConditionModified":false,"externalEffectsAuthorized":false})));
 }
 if !s.knowledge.query_complete(std::slice::from_ref(a)){return Ok(None);}
 let mut next=0usize;let mut count=1u64;
 while let Some(slot)=s.knowledge.next_query_candidate(a,next){count=count.saturating_add(1);if count>*remaining||c.load(Ordering::Acquire){return Ok(None);}next=slot.saturating_add(1);}
 *remaining=remaining.saturating_sub(count);
 let result=s.knowledge.query(a,s.time)?;
 Ok((result["closureComplete"]==true).then_some(result))
}
