//! Shared read-only grounded condition evaluation, used by retained task
//! continuity, original goal appraisal and ordinary intent reassessment.
//! Flat source relations, acquired role transfers and original conditional
//! rules use one isolated native demand closure; exact scoped/temporal
//! propositions retain their separate source proof and polarity.
use super::*;

fn combine(a:&str,b:&str)->String{
 let yes=matches!(a,"supported"|"inconsistent")||matches!(b,"supported"|"inconsistent");let no=matches!(a,"refuted"|"inconsistent")||matches!(b,"refuted"|"inconsistent");
 match(yes,no){(true,true)=>"inconsistent",(true,false)=>"supported",(false,true)=>"refuted",(false,false)if a=="conditional"||b=="conditional"=>"conditional",_=>"unknown"}.to_owned()
}
fn flat_direct(s:&Interaction,a:&Atom,remaining:&mut u64,c:&AtomicBool)->Result<Option<Value>,String>{
 if !s.knowledge.query_complete(std::slice::from_ref(a)){return Ok(None);}
 let mut next=0usize;let mut count=1u64;
 while let Some(slot)=s.knowledge.next_query_candidate(a,next){count=count.saturating_add(1);if count.saturating_mul(2)>*remaining||c.load(Ordering::Acquire){*remaining=remaining.saturating_sub(count.min(*remaining));return Ok(None);}next=slot.saturating_add(1);}
 let reserve=count.saturating_mul(2);if reserve>*remaining{return Ok(None);}*remaining=remaining.saturating_sub(reserve);
 let result=s.knowledge.query(a,s.time)?;Ok((result["closureComplete"]==true).then_some(result))
}
fn isolated_row<'a>(a:&Atom,result:&'a Value)->Option<&'a Value>{
 if result["complete"]!=true||result["actualOriginalAssumptions"].as_array().is_none_or(|v|!v.is_empty()){return None;}
 let rows=result["actualScopedGroundProofs"].as_array()?;let [row]=rows.as_slice()else{return None;};let proof=&row["actualIsolatedSourceProof"];
 if row["actualOriginalGroundTarget"]!=json!(a)||row["worldFactsAsserted"]!=false||row["hypotheticalOnly"]!=false||proof["closureComplete"]!=true||proof["absenceIsFalse"]!=false||row["actualScopedBranchStatus"]!=proof["status"]{return None;}Some(proof)
}
fn event_relation(a:&Atom)->bool{matches!(a.predicate.as_str(),"event_before"|"event_overlap"|"event_temporal_association"|"event_reported_cause"|"event_reported_contrast")}
fn ordinary_rule_producer(s:&Interaction,a:&Atom)->bool{s.knowledge.rules.iter().any(|r|!r.epistemic.conditional()&&r.conclusion.predicate==a.predicate&&r.conclusion.arguments.len()==a.arguments.len())}
/// An isolated original-source proof or exact event graph is already a
/// complete evaluator: do not first force duplicate global fact closure.
pub(super) fn requires_flat_closure(s:&Interaction,a:&Atom)->bool{
 a.predicate!="source_scoped_predication"&&!super::composed_scope::contextual_condition_relevant(s,a)&&(!event_relation(a)||ordinary_rule_producer(s,a))
}
pub(super) fn evaluate(s:&Interaction,a:&Atom,grant:&Value,remaining:&mut u64,c:&AtomicBool)->Result<Option<Value>,String>{
 if *remaining==0||c.load(Ordering::Acquire)||a.validate(true).is_err(){return Ok(None);}
 let mut local=grant.clone();local["work"]=json!(*remaining);
 if event_relation(a)&&!ordinary_rule_producer(s,a)&&!super::composed_scope::contextual_condition_relevant(s,a){return super::event_reasoning::condition_relation_proof(s,a,grant,remaining,c);}
 let contextual=super::composed_scope::contextual_condition_proof(s,a,&local,c)?;
 if let Some(result)=&contextual{
  *remaining=remaining.saturating_sub(result["progress"]["workThisGrant"].as_u64().unwrap_or(0).max(1));
  if isolated_row(a,result).is_none(){return Ok(None);}
 }
 // For a flat condition the isolated context already contains all exact
 // relevant current direct native source facts/rules and actual learned
 // role/declared source rule proofs. Do not query the same closure twice.
 let mut proof=if a.predicate=="source_scoped_predication"{
  local["work"]=json!(*remaining);let result=super::scoped_predication::evaluation::branch::advance_factual(s,a,None,&local,c)?;
  *remaining=remaining.saturating_sub(result["progress"]["workThisGrant"].as_u64().unwrap_or(0).max(1));if result["complete"]!=true{return Ok(None);}
  let direct=result["status"].as_str().unwrap_or("unknown");let extra=contextual.as_ref().and_then(|r|isolated_row(a,r)).filter(|r|r["actualOwnerConditionalRuleWitnesses"].as_array().is_some_and(|v|!v.is_empty())||r["actualDerivedNativeSemanticRoleRuleWitnesses"].as_array().is_some_and(|v|!v.is_empty())).and_then(|r|r["status"].as_str()).unwrap_or("unknown");
  json!({"query":a,"status":combine(direct,extra),"closureComplete":true,"actualScopedConditionProof":result["actualScopedBranchProof"],"actualOwnerDeclaredConditionalSourceProof":contextual,"absenceIsFalse":false,"originalConditionModified":false,"externalEffectsAuthorized":false})
 }else if let Some(result)=contextual{
  let Some(row)=isolated_row(a,&result)else{return Ok(None);};let mut proof=row.clone();if proof["status"]=="unknown"&&proof["actualRawNativeStatus"]=="conditional"{proof["status"]=json!("conditional");}proof["actualOriginalContextualConditionClosure"]=result;proof["actualIndependentDeclaredAndAcquiredRoleClosure"]=json!(true);proof["originalConditionModified"]=json!(false);proof["externalEffectsAuthorized"]=json!(false);proof
 }else{let Some(proof)=flat_direct(s,a,remaining,c)?else{return Ok(None);};proof};
 if event_relation(a){
  let Some(event)=super::event_reasoning::condition_relation_proof(s,a,grant,remaining,c)?else{return Ok(None);};
  let mut status=combine(proof["status"].as_str().unwrap_or("unknown"),event["status"].as_str().unwrap_or("unknown"));if event["actualOriginalEventConditionProof"]["actualInconsistentTemporalComponentRelevant"]==true&&status!="inconsistent"{status="unknown".into();}proof["status"]=json!(status);proof["actualCurrentEventConditionEvidence"]=event;
 }
 Ok(Some(proof))
}
/// Conservative scheduling footprint, not truth or action authorization.
/// Preserve original scoped representations in the actual evaluator.
pub(super) fn affected(a:&Atom,changed:&BTreeSet<(String,usize)>)->bool{
 if changed.contains(&(a.predicate.clone(),a.arguments.len())){return true;}
 if a.predicate!="source_scoped_predication"{return false;}
 let [predicate,frame]=a.arguments.as_slice()else{return false;};let Some(lemma)=predicate["lemma"].as_str()else{return false;};let arity=frame["roles"].as_array().map(Vec::len).unwrap_or_default();
 let language=predicate["language"].as_str().unwrap_or_default();let native=if language=="en"{lemma.to_owned()}else{format!("{language}:{lemma}")};
 if changed.contains(&(native,arity))||predicate["independentlyQualifiedCanonicalCoreRoleMembers"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|p|changed.contains(&(p.to_owned(),arity))){return true;}
 let mut agenda=vec![frame];while let Some(v)=agenda.pop(){if v.as_object().is_some_and(|o|o.contains_key("predicate")&&o.contains_key("arguments")){if let Ok(atom)=decode::<Atom>(v,"original nested condition scheduling footprint"){if atom.validate(false).is_ok()&&changed.contains(&(atom.predicate,atom.arguments.len())){return true;}}}
  match v{Value::Object(o)=>agenda.extend(o.values()),Value::Array(a)=>agenda.extend(a),_=>{}}
 }false
}
