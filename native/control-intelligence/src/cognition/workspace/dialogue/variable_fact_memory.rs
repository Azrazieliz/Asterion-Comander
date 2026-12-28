//! Source-grounded, reusable joined membership memory. A historical answer
//! tuple is not a cache of current truth or an independent claim of all
//! current solutions. Reopen exact proofs at the original and current time,
//! preserve counterevidence, and keep each whole tuple/provenance atomic.
use super::*;
use crate::cognition::semantic::Belief;
const FIELD:&str="sourceVariableFactMemory";
const COVERAGE:&str="sourceVariableFactMemoryCoverage";
const SCHEMA:&str="asterion.control.variable-fact-memory/2";
const LEGACY:&str="asterion.control.variable-fact-memory/1";
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn seal(mut v:Value)->Value{if let Some(row)=v.as_object_mut(){row.remove("digest");}let pin=hash(&v);v["digest"]=json!(pin);v}
fn valid_seal(v:&Value)->bool{let mut body=v.clone();let Some(d)=body.as_object_mut().and_then(|b|b.remove("digest"))else{return false;};d==hash(&body)}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn source_roots(v:&Value)->BTreeSet<String>{strings(&v["sources"])}
fn proof(b:&Belief)->Value{
 let mut row=json!({"id":b.id,"atom":b.atom,"sources":b.sources,"actualBaseFactIds":b.bases,"actualSourceRuleIds":b.rules_used,
  "actualProofValidity":b.valid,"actualProofEpistemic":b.epistemic});row["actualOriginalProofDigest"]=json!(hash(&row));row
}
fn owner_proof(f:&Fact)->Value{let mut row=json!({"id":f.id,"atom":f.atom,"sources":f.sources,"actualOriginalOwnerFactValidity":f.valid,
 "actualOriginalOwnerFactEpistemic":f.epistemic});row["actualOriginalOwnerFactDigest"]=json!(hash(&row));row}
fn direct_owner(s:&Interaction,a:&Atom,source:&str,time:Option<i64>)->Vec<Value>{
 s.knowledge.bases.iter().filter(|f|f.atom==*a&&f.sources.len()==1&&f.sources.first().is_some_and(|x|x==source)&&f.valid.contains(time)&&f.epistemic==Epistemic::Observed).map(owner_proof).collect()
}
/// Request-local proof index. Scan each relation once and re-use exact
/// witness identities for every tuple and both temporal scopes.
struct Index<'a>{rows:BTreeMap<(String,usize),BTreeMap<String,Vec<&'a Belief>>>}
impl<'a> Index<'a>{
 fn new(_s:&'a Interaction)->Self{Self{rows:BTreeMap::new()}}
 fn live(&mut self,s:&'a Interaction,a:&Atom,time:Option<i64>,removed:&BTreeSet<String>)->Vec<Value>{
  let key=(a.predicate.clone(),a.arguments.len());
  let all=self.rows.entry(key).or_insert_with(||{let mut map=BTreeMap::<String,Vec<&Belief>>::new();for b in s.knowledge.live_relation_beliefs(&a.predicate,a.arguments.len(),None){map.entry(b.atom.key()).or_default().push(b);}map});
  all.get(&a.key()).into_iter().flatten().filter(|b|b.atom==*a&&b.valid.contains(time)&&b.sources.is_disjoint(removed)).map(|b|proof(b)).collect()
 }
}
fn original_id(source:&str,span:&Value,queries:&[Atom],bindings:&Bindings,scope:&Value,origin_time:Option<i64>,project:&Value)->String{
 hash(&json!([source,span,queries,bindings,scope,origin_time,project]))
}
fn original_span(s:&Interaction)->Value{json!([s.source_text_origin_offset,s.source_text_origin_offset.saturating_add(s.text.len()as u64)])}
fn scope(meaning:&Value)->Value{json!({"actualOriginalTypedAnswerConstraint":meaning["sourceTypedAnswerConstraint"],"actualOriginalTypedAnswerConstraints":meaning["sourceTypedAnswerConstraints"],"actualOriginalCoordination":meaning["coordination"],"actualOriginalExcludedBinding":meaning["excludedBinding"],"actualOriginalAcceptedAct":meaning["act"]})}
fn valid_scope(s:&Interaction,r:&Value)->bool{r["actualOriginalProjectIdentity"]==json!(super::super::meaning_context::project_identity(s))}
fn prune_proofs(rows:&Value,removed:&BTreeSet<String>)->Vec<Value>{rows.as_array().into_iter().flatten().filter(|r|source_roots(r).is_disjoint(removed)).cloned().collect()}
fn historical_claim_live<'a>(s:&'a Interaction,row:&Value,a:&Atom,removed:&BTreeSet<String>,index:&mut Index<'a>,time:Option<i64>)->(Vec<Value>,Vec<Value>){
 // Only the exact original independent witness is considered unchanged.
 // A new witness may re-establish the proposition, but not the historical receipt.
 let positives=index.live(s,a,time,removed);
 let negative=index.live(s,&a.opposite(),time,removed);
 let _=row;(positives,negative)
}
fn rebuild<'a>(s:&'a Interaction,mut r:Value,observe:bool,removed:&BTreeSet<String>,index:&mut Index<'a>)->Option<Value>{
 let source=r["questionSource"].as_str()?.to_owned();
 if !registered_utterance(&source)||removed.contains(&source){return None;}
 let legacy=r["schema"]==LEGACY;
 if !legacy&&(r["schema"]!=SCHEMA||!valid_seal(&r)||!valid_scope(s,&r)){return None;}
 let queries=decode::<Vec<Atom>>(&r["queryAtoms"],"retained original variable membership query").ok()?;
 let bindings=decode::<Bindings>(&r["bindings"],"retained original complete variable bindings").ok()?;
 let variables=queries.iter().flat_map(|q|q.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>();
 if queries.is_empty()||variables.is_empty()||variables.iter().any(|v|bindings.get(v).is_none_or(|x|!semantic::variables(x).is_empty())){return None;}
 let question_time=if legacy{decode::<Option<i64>>(&r["lastKnowledgeTime"],"legacy original observed time").ok().flatten().or(s.time)}else{decode(&r["originalQuestionTime"],"original independently resolved temporal scope").ok()?};
 let project=if legacy{json!(super::super::meaning_context::project_identity(s))}else{r["actualOriginalProjectIdentity"].clone()};
 let span=if legacy{Value::Null}else{r["actualOriginalQuestionSpan"].clone()};let scope=if legacy{Value::Null}else{r["actualOriginalQueryScope"].clone()};
 let id=original_id(&source,&span,&queries,&bindings,&scope,question_time,&project);
 if !legacy&&r["actualTupleIdentity"]!=id{return None;}
 let claims=r["claims"].as_array_mut()?;if claims.len()!=queries.len(){return None;}
 let mut original_all=true;let mut original_supported=true;let mut current_supported=true;let mut all_corroborated=true;let mut any_contested=false;
 let mut retained_roots=BTreeSet::from([source.clone()]);
 for(q,c)in queries.iter().zip(claims){
  let ground=semantic::substitute_atom(q,&bindings).ok()?;if ground.validate(true).is_err()||c["atom"]!=json!(ground){return None;}
  let mut original=prune_proofs(&c["actualOriginalProofWitnesses"],removed);
  let(prior_now,prior_contrary)=historical_claim_live(s,c,&ground,removed,index,question_time);
  // Old rows carried only overlapping roots. Reopen the current exact
  // proof, explicitly not a reconstruction of the unavailable old receipt.
  if legacy{let roots=strings(&c["originalSources"]);original=prior_now.iter().filter(|w|!source_roots(w).is_disjoint(&roots)).cloned().collect();c["actualLegacyWitnessReopenedAtCurrentRevision"]=json!(true);}
  let same_original=original.iter().any(|old|prior_now.contains(old));
  let current=index.live(s,&ground,s.time,removed);let contrary=index.live(s,&ground.opposite(),s.time,removed);
  let mut reviews=c["ownerReviews"].as_array().cloned().unwrap_or_default();
  reviews.retain(|e|{
   let Some(owner)=e["source"].as_str().filter(|x|!removed.contains(*x))else{return false;};let Ok(time)=decode::<Option<i64>>(&e["actualOwnerObservationTime"],"owner membership review time")else{return false;};
   let a=if e["disposition"]=="contradicted"{ground.opposite()}else if e["disposition"]=="corroborated"{ground.clone()}else{return false;};
   direct_owner(s,&a,owner,time).contains(&e["actualOriginalOwnerFact"])
  });
  if observe&&s.meaning["act"]=="assert"&&s.answers["closureComplete"]==true&&registered_utterance(&s.source)&&!removed.contains(&s.source)&&
     original.iter().all(|w|!source_roots(w).contains(&s.source)){
   for(a,disposition)in [(ground.clone(),"corroborated"),(ground.opposite(),"contradicted")]{
    for witness in direct_owner(s,&a,&s.source,s.time){let row=json!({"source":s.source,"disposition":disposition,"actualOwnerObservationTime":s.time,"actualOriginalOwnerFact":witness,"actualOwnerAtom":a});if !reviews.contains(&row){reviews.push(row);}}
   }
  }
  let closure=s.knowledge.query_complete(std::slice::from_ref(&ground));let original_live=closure&&!prior_now.is_empty()&&prior_contrary.is_empty();let current_live=closure&&!current.is_empty()&&contrary.is_empty();
  original_all&=same_original;original_supported&=original_live;current_supported&=current_live;any_contested|=!prior_contrary.is_empty()||!contrary.is_empty();
  all_corroborated&=current_live&&reviews.iter().any(|r|r["disposition"]=="corroborated"&&r["actualOriginalOwnerFact"]["id"].as_str().is_some_and(|id|s.knowledge.bases.iter().any(|f|f.id==id&&f.valid.contains(s.time))));
  for w in original.iter().chain(&prior_now).chain(&prior_contrary).chain(&current).chain(&contrary){retained_roots.extend(source_roots(w));}
  retained_roots.extend(reviews.iter().filter_map(|e|e["source"].as_str()).map(str::to_owned));
  c["actualOriginalProofWitnesses"]=json!(original);c["actualOriginalProofIdentityCurrentlyRevalidated"]=json!(same_original);
  c["actualOriginalTimeRevalidatedProofs"]=json!(prior_now);c["actualOriginalTimeContraryProofs"]=json!(prior_contrary);
  c["actualCurrentTimeRevalidatedProofs"]=json!(current);c["actualCurrentTimeContraryProofs"]=json!(contrary);
  c["ownerReviews"]=json!(reviews);c["originalSources"]=json!(strings(&c["originalSources"]).difference(removed).cloned().collect::<BTreeSet<_>>());
  c["currentlySupported"]=json!(current_live);
 }
 r["schema"]=json!(SCHEMA);r["actualTupleIdentity"]=json!(id);r["actualOriginalProjectIdentity"]=project;r["actualOriginalQuestionSpan"]=span;r["actualOriginalQueryScope"]=scope;
 r["originalQuestionTime"]=json!(question_time);r["actualOriginalTimeTupleReestablished"]=json!(original_supported);
 r["actualOriginalProofIdentitiesStillRevalidated"]=json!(original_all&&!legacy);r["currentlySupportedTuple"]=json!(current_supported);
 r["allClaimsIndependentlyOwnerCorroborated"]=json!(all_corroborated);r["actualContraryMembershipEvidencePresent"]=json!(any_contested);
 r["lastKnowledgeRevision"]=json!(s.knowledge.revision);r["lastKnowledgeTime"]=json!(s.time);r["actualSourceDependencies"]=json!(retained_roots);
 r["completeCurrentAnswerClaimed"]=json!(false);r["historicalMembershipOnly"]=json!(true);Some(seal(r))
}
fn solution_rows<'a>(meaning:&Value,answer:&'a Value)->Vec<&'a Value>{
 if meaning["act"]=="source-typed-role-query"&&answer["answerInvariantAcrossCompleteReadings"]==true{
  answer["typedQualifiedRelationBindings"].as_array().into_iter().flatten().map(|r|&r["actualJoinedRelationBinding"]).collect()
 }else{answer["solutions"].as_array().into_iter().flatten().collect()}
}
fn admit<'a>(s:&'a Interaction,meaning:&Value,answer:&Value,span:&Value,time:Option<i64>,index:&mut Index<'a>)->Vec<Value>{
 if !matches!(meaning["act"].as_str(),Some("query"|"count-query"|"source-typed-role-query"))||answer["closureComplete"]!=true||answer["status"]!="supported"||answer["reviewedSourceQuery"].is_object()||!registered_utterance(&s.source){return vec![];}
 let queries=atoms(meaning).unwrap_or_default();
 if queries.is_empty()||!queries.iter().any(|a|a.arguments.iter().any(|v|!semantic::variables(v).is_empty())){return vec![];}
 let project=json!(super::super::meaning_context::project_identity(s));let scope=scope(meaning);let mut out=vec![];
 for solution in solution_rows(meaning,answer){
  let Ok(bindings)=decode::<Bindings>(&solution["bindings"],"source variable membership")else{continue;};let mut claims=vec![];
  for q in &queries{
   let Ok(a)=semantic::substitute_atom(q,&bindings)else{break;};if a.validate(true).is_err(){break;}
   let current=index.live(s,&a,time,&BTreeSet::new());let mut exact=vec![];
   for w in solution["evidence"].as_array().into_iter().flatten().filter(|w|w["atom"]==json!(a)){
    let id=w["belief"].as_str().or_else(||w["id"].as_str());let roots=strings(&w["sources"]);
    for r in current.iter().filter(|r|r["id"].as_str()==id&&source_roots(r)==roots){if !exact.contains(r){exact.push(r.clone());}}
   }
   if exact.is_empty(){break;}
   let roots=exact.iter().flat_map(source_roots).collect::<BTreeSet<_>>();
   claims.push(json!({"atom":a,"originalSources":roots,"actualOriginalProofWitnesses":exact,"ownerReviews":[]}));
  }
  if claims.len()!=queries.len(){continue;}
  let id=original_id(&s.source,span,&queries,&bindings,&scope,time,&project);
  let r=seal(json!({"schema":SCHEMA,"questionSource":s.source,"actualOriginalProjectIdentity":project,"actualOriginalQuestionSpan":span,
   "actualOriginalQueryScope":scope,"originalQuestionTime":time,"actualTupleIdentity":id,"queryAtoms":queries,"bindings":bindings,"claims":claims,
   "actualOriginalMembersPresentedAsAnswer":meaning["act"]!="count-query","answerWordingReviewed":false,"historicalMembershipOnly":true,"completeCurrentAnswerClaimed":false}));
  if let Some(row)=rebuild(s,r,false,&BTreeSet::new(),index){if row["actualOriginalTimeTupleReestablished"]==true{out.push(row);}}
 }
 out
}
fn merge(old:&mut Value,new:Value){
 if let (Some(a),Some(b))=(old["claims"].as_array_mut(),new["claims"].as_array()){
  for(x,y)in a.iter_mut().zip(b){for key in ["actualOriginalProofWitnesses","ownerReviews"]{if let Some(rows)=x[key].as_array_mut(){for v in y[key].as_array().into_iter().flatten(){if !rows.contains(v){rows.push(v.clone());}}}}}
 }
 *old=seal(old.clone());
}
pub(super) fn retain(s:&Interaction,d:&mut Value){
 let mut index=Index::new(s);let mut rows=BTreeMap::<String,Value>::new();let mut order=Vec::<String>::new();
 for r in s.discourse[FIELD].as_array().into_iter().flatten().filter_map(|r|rebuild(s,r.clone(),true,&BTreeSet::new(),&mut index)){
  let id=r["actualTupleIdentity"].as_str().unwrap_or("").to_owned();if !rows.contains_key(&id){order.push(id.clone());rows.insert(id,r);}
 }
 if s.phase=="done"{
  let mut fresh=admit(s,&s.meaning,&s.answers,&original_span(s),s.time,&mut index);
  if s.meaning["act"]=="conversation-sequence"{for clause in s.answers["clauses"].as_array().into_iter().flatten(){
   if clause["answered"]!=true{continue;}let Some((a,b))=clause["sourceSpan"][0].as_u64().zip(clause["sourceSpan"][1].as_u64())else{continue;};
   if s.text.get(a as usize..b as usize)!=clause["originalText"].as_str(){continue;}
   let span=json!([s.source_text_origin_offset.saturating_add(a),s.source_text_origin_offset.saturating_add(b)]);
   let time=decode(&clause["answerTime"],"original variable membership clause time").unwrap_or(s.time);
   fresh.extend(admit(s,&clause["meaning"],&clause["answerReceipt"],&span,time,&mut index));
  }}
  for row in fresh{let id=row["actualTupleIdentity"].as_str().unwrap_or("").to_owned();if let Some(old)=rows.get_mut(&id){merge(old,row);}else{rows.insert(id.clone(),row);}order.retain(|v|v!=&id);order.insert(0,id);}
 }
 let total=rows.len();let bytes=if s.meaning_memory_grant==0{256<<10}else{s.meaning_memory_grant/16};
 // Round-robin exact original question cohorts. A single huge relation
 // cannot silently delete every other project's retained context.
 let mut cohorts=BTreeMap::<String,std::collections::VecDeque<Value>>::new();let mut question_order=vec![];
 for id in order{let Some(row)=rows.remove(&id)else{continue;};let key=hash(&json!([row["questionSource"],row["actualOriginalQuestionSpan"],row["actualOriginalQueryScope"]]));
  if !cohorts.contains_key(&key){question_order.push(key.clone());}
  cohorts.entry(key).or_default().push_back(row);
 }
 let mut kept=vec![];let mut used=0u64;let mut deferred=0usize;
 loop{let mut found=false;for key in &question_order{let Some(row)=cohorts.get_mut(key).and_then(|v|v.pop_front())else{continue;};found=true;
  let extent=serde_json::to_vec(&row).map(|v|v.len()as u64*4+128).unwrap_or(u64::MAX);
  if used.saturating_add(extent)<=bytes{used=used.saturating_add(extent);kept.push(row);}else{deferred+=1;}
 }if !found{break;}}
 if !kept.is_empty(){d[FIELD]=json!(kept);}else if let Some(obj)=d.as_object_mut(){obj.remove(FIELD);}
 d[COVERAGE]=json!({"actualOriginalJoinedTupleCountConsidered":total,"actualWholeTupleRetentionCount":total.saturating_sub(deferred),
  "actualResourceDeferredTupleCount":deferred,"actualMemoryTransportReservation":bytes,"actualRetainedExtentEstimate":used,
  "actualEveryAdmittedTuplePreservesAllOriginalClaims":true,"allHistoricalSolutionsRetained":deferred==0,"completeCurrentAnswerClaimed":false,"historicalAbsenceIsNotNegativeEvidence":true});
}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{
 let mut index=Index::new(s);json!(s.discourse[FIELD].as_array().into_iter().flatten().filter_map(|r|rebuild(s,r.clone(),false,removed,&mut index)).collect::<Vec<_>>())
}
fn current_rows(s:&Interaction)->Vec<Value>{
 let mut index=Index::new(s);s.discourse[FIELD].as_array().into_iter().flatten().filter_map(|r|rebuild(s,r.clone(),false,&BTreeSet::new(),&mut index)).collect()
}
/// Actual proposition context reopens the entire original binding and every
/// conjunct. Historical temporal scope remains explicit. No synthetic group
/// identity or complete membership set is asserted.
pub(super) fn proposition_groups(s:&Interaction)->Vec<Value>{
 let mut result=vec![];for r in current_rows(s){
  if r["actualOriginalTimeTupleReestablished"]!=true||r["actualOriginalQuestionSpan"][0].as_u64().is_none(){continue;}
  let mut claims=vec![];for c in r["claims"].as_array().into_iter().flatten(){
   let Some(w)=c["actualOriginalTimeRevalidatedProofs"].as_array().and_then(|v|v.first())else{break;};
   claims.push(json!({"atom":c["atom"],"originalBeliefId":w["id"],"sourceRoots":w["sources"],"actualOriginalVariableMembershipProof":w,"actualOriginalEpistemicScope":w["actualProofEpistemic"],"actualOriginalMembershipWitnessStillRevalidated":c["actualOriginalProofIdentityCurrentlyRevalidated"]}));
  }
  if claims.len()!=r["claims"].as_array().map_or(0,Vec::len)||claims.is_empty(){continue;}
  result.push(json!({"actualOriginalSource":r["questionSource"],"actualOriginalSourceSpan":r["actualOriginalQuestionSpan"],"actualOriginalAct":r["actualOriginalQueryScope"]["actualOriginalAcceptedAct"],
    "actualOriginalAnswerBindings":r["bindings"],"originalQuestionTime":r["originalQuestionTime"],"actualGroundedPropositions":claims,
    "actualOriginalTypedScope":r["actualOriginalQueryScope"]["actualOriginalTypedAnswerConstraint"],"actualRetainedVariableMembershipTuple":r["actualTupleIdentity"],
    "actualWholeJoinedMembershipRevalidated":true,"actualOriginalMembersPresentedAsAnswer":r["actualOriginalMembersPresentedAsAnswer"],"sourceAttributionNotWorldTruth":true,"originalSourceScopeNotExpanded":true,"completeCurrentAnswerClaimed":false}));
 }result
}
/// Only a bound variable entity, not an already named query constant,
/// becomes an answer-focus antecedent. The exact complete tuple is pinned
/// in the reference receipt and must remain supported.
pub(super) fn reference_members(s:&Interaction)->Vec<Value>{
 let mut out=vec![];for r in current_rows(s){
  if r["currentlySupportedTuple"]!=true||r["actualOriginalMembersPresentedAsAnswer"]!=true||r["actualOriginalQuestionSpan"][0].as_u64().is_none(){continue;}
  let Ok(queries)=decode::<Vec<Atom>>(&r["queryAtoms"],"retained membership role query")else{continue;};let Ok(bindings)=decode::<Bindings>(&r["bindings"],"retained membership role binding")else{continue;};
  for(q,c)in queries.iter().zip(r["claims"].as_array().into_iter().flatten()){
   let Ok(a)=decode::<Atom>(&c["atom"],"retained membership grounded atom")else{continue;};
   for(slot,entity)in super::referent_context::entity_mentions(&a){
    let is_variable=q.arguments.iter().flat_map(semantic::variables).any(|var|bindings.get(&var).and_then(Value::as_str)==Some(entity));
    if !is_variable{continue;}
    out.push(json!({"entity":entity,"slot":slot,"atom":a,"actualCompleteCurrentProofWitnesses":c["actualCurrentTimeRevalidatedProofs"],
       "actualOriginalSource":r["questionSource"],"actualOriginalSourceSpan":r["actualOriginalQuestionSpan"],"actualRetainedVariableMembershipTuple":r["actualTupleIdentity"],
       "actualOriginalVariableBinding":r["bindings"],"actualWholeOriginalTupleProofRequired":true}));
   }
  }
 }out
}
pub(super) fn reference_live(s:&Interaction,row:&Value)->bool{
 let ids=row["actualVariableMembershipTupleWitnesses"].as_array().into_iter().flatten().filter_map(|r|r["actualRetainedVariableMembershipTuple"].as_str()).collect::<BTreeSet<_>>();
 if ids.is_empty(){return true;}
 reference_members(s).iter().any(|m|m["entity"]==row["entity"]&&m["actualRetainedVariableMembershipTuple"].as_str().is_some_and(|id|ids.contains(id)))
}
