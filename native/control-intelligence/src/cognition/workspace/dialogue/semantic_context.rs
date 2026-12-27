//! Shared request-local conversational context. The source-qualified proposition
//! graph, exact argument identities and active goals are separate projections of
//! one context; none grants authority or promotes a desire to an observation.
use super::*;

pub(super) fn normalized(s:&str)->String{
 s.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect::<Vec<_>>().join(" ")
}
fn participants(group:&Value)->BTreeSet<String>{
 group["actualGroundedPropositions"].as_array().into_iter().flatten().filter_map(|r|decode::<Atom>(&r["atom"],"context proposition").ok()).flat_map(|a|{
  a.arguments.into_iter().enumerate().filter(|(i,_)|match a.predicate.as_str(){"be"=>*i==0,"event_argument"=>*i==2,"event_relation"|"event_grammatical_tense"|"event_source_statement"=>false,_=>true}).filter_map(|(_,v)|v.as_str().map(str::to_owned)).collect::<Vec<_>>()
 }).collect()
}
fn group_key(g:&Value)->String{let atoms=g["actualGroundedPropositions"].as_array().into_iter().flatten().map(|r|r["atom"].to_string()).collect::<BTreeSet<_>>();let typed=g["actualOriginalTypedScope"].as_array().cloned().unwrap_or_else(||if g["actualOriginalTypedScope"].is_object(){vec![g["actualOriginalTypedScope"].clone()]}else{vec![]});json!([g["actualOriginalSource"],g["actualOriginalSourceSpan"],g["actualOriginalAnswerBindings"],g["originalQuestionTime"],typed,atoms]).to_string()}
fn all_proposition_groups(s:&Interaction)->Vec<Value>{
 let mut rows=super::super::meaning_context::proposition_groups(s);let mut seen=rows.iter().map(group_key).collect::<BTreeSet<_>>();
 for row in conversation_graph::entries(s){for group in row["actualPropositionFocus"].as_array().into_iter().flatten(){if seen.insert(group_key(group)){rows.push(group.clone());}}}rows
}
fn latest_groups(s:&Interaction)->Vec<Value>{
 let old=conversation_graph::retained_proposition_groups(s);let order=super::super::meaning_context::source_order(s);
 let Some(source)=order.first().cloned().or_else(||old.first().and_then(|g|g["actualOriginalSource"].as_str()).map(str::to_owned))else{return old;};
 let mut rows=super::super::meaning_context::proposition_groups(s).into_iter().filter(|g|g["actualOriginalSource"]==source).collect::<Vec<_>>();let mut seen=rows.iter().map(group_key).collect::<BTreeSet<_>>();
 for g in old.into_iter().filter(|g|g["actualOriginalSource"]==source){if seen.insert(group_key(&g)){rows.push(g);}}rows
}
/// Exact source mention identity is only a constraint on contextual
/// alternatives. A shared noun, goal, or proposition does not establish
/// equivalence of two relations, and no older source is silently preferred.
pub(super) fn proposition_candidates(s:&Interaction,mentions:&[String])->(Vec<Value>,Value){
 // This ephemeral guard is supplied only by the actual compound context
 // recovery of the immediately preceding independently proved source
 // clause. It never lets an unresolved intervening clause bind implicitly.
 let adjacent=&s.discourse["actualCompoundAdjacentContext"];
 if adjacent["actualNoInterveningOriginalScope"]==true&&adjacent["actualOriginalSource"]==s.source&&adjacent["actualCurrentClauseOffset"].as_u64()==Some(s.source_text_origin_offset)&&adjacent["actualPriorClauseOrdinal"].as_u64().and_then(|i|i.checked_add(1))==adjacent["actualCurrentClauseOrdinal"].as_u64()&&adjacent["actualPriorClauseSpan"][1].as_u64().is_some_and(|end|end<=s.source_text_origin_offset)&&adjacent["actualAdjacentOriginalSourceProofDigest"].as_str().is_some_and(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())){
  let wanted=mentions.iter().map(|n|normalized(n)).collect::<BTreeSet<_>>();let mut groups=Vec::new();for group in all_proposition_groups(s).into_iter().filter(|g|g["actualOriginalSource"]==s.source&&g["actualOriginalSourceSpan"]==adjacent["actualPriorClauseSpan"]){let names=participants(&group).iter().map(|n|normalized(n)).collect::<BTreeSet<_>>();if wanted.is_subset(&names){groups.push(group);}}
  return (groups,json!({"referenceMode":"exact-adjacent-original-compound-proof-scope","actualOriginalPriorClauseSpan":adjacent["actualPriorClauseSpan"],"actualAdjacentOriginalSourceProofDigest":adjacent["actualAdjacentOriginalSourceProofDigest"],"actualOriginalNominalConstraints":mentions,"actualCompetingPriorBindingsRetained":true,"unrelatedOlderSourceNotSelected":true,"referenceDoesNotEstablishPropositionIdentity":true}));
 }

 if mentions.is_empty(){
  let groups=latest_groups(s);
  return (groups,json!({"referenceMode":"implicit-nearest-actual-proposition-cohort","currentSource":s.source,"priorTopicNotAutomaticallyResumed":true}));
 }
 let wanted=mentions.iter().map(|n|normalized(n)).collect::<BTreeSet<_>>();
 let mut out=vec![];let mut seen=BTreeSet::new();let mut matching_goals=vec![];
 for goal in intent_context::planning_references(s){
  let names=goal["entities"].as_array().into_iter().flatten().filter_map(Value::as_str).map(normalized).collect::<BTreeSet<_>>();
  if wanted.is_subset(&names){matching_goals.push(goal);}
 }
 for group in all_proposition_groups(s){
   let Some((a,b))=group["actualOriginalSourceSpan"][0].as_u64().zip(group["actualOriginalSourceSpan"][1].as_u64())else{continue;};
   if group["actualOriginalSource"]==s.source&&(a>=s.source_text_origin_offset||b>s.source_text_origin_offset){continue;}
   let names=participants(&group).iter().map(|n|normalized(n)).collect::<BTreeSet<_>>();
   if !wanted.is_subset(&names){continue;}
   let key=json!([group["actualOriginalSource"],a,b,group["actualOriginalAnswerBindings"],group["actualGroundedPropositions"]]).to_string();
   if seen.insert(key){out.push(group);}
 }
 (out,json!({"referenceMode":"explicit-shared-source-role-participant","exactMentionConstraints":mentions,"matchingRetainedIntentReferences":matching_goals,"actualAllRetainedSourceMatchesConsidered":true,"goalConditionsNotObservations":true,"referenceDoesNotEstablishPropositionIdentity":true}))
}
/// Preserve source attribution and independently measure polarity and time.
/// A withdrawn proof, an opposing proof, and a distinct temporal observation
/// are three different situations; absence at one time is never negation.
pub(super) fn reassess(s:&Interaction,group:&Value,claim:&Value)->Result<Value,String>{
 let a:Atom=decode(&claim["atom"],"retained original proposition")?;
 a.validate(true)?;
 let original_time:Option<i64>=decode(&group["originalQuestionTime"],"original proposition time")?;
 let complete=|mut proof:Value|{if proof["closureComplete"]!=true{let partial=proof["status"].clone();proof["actualPartialSupportStatus"]=partial;proof["status"]=json!("unknown");proof["queryDependencyClosureIncomplete"]=json!(true);}proof};
 let original_scope=complete(s.knowledge.query(&a,original_time)?);
 let current_scope=if s.time==original_time{original_scope.clone()}else{complete(s.knowledge.query(&a,s.time)?)};
 let historical_id=claim["originalBeliefId"].as_str();
 let retained=original_scope["positive"].as_array().is_some_and(|v|v.iter().any(|w|w["belief"].as_str()==historical_id&&w["sources"]==claim["sourceRoots"]));
 Ok(json!({"originalProposition":claim,"originalSource":group["actualOriginalSource"],"originalSourceSpan":group["actualOriginalSourceSpan"],"originalQuestionTime":original_time,"currentQuestionTime":s.time,"actualCurrentProof":original_scope,"actualCurrentQuestionTimeProof":current_scope,"originalWitnessStillAvailable":retained,"temporalScopesDistinct":original_time!=s.time,"absenceNotNegation":true,"sourceAttributionNotFactualAuthority":true}))
}
/// Cheap exact source-preserving activation: implicit continuation needs a
/// current proposition cohort, otherwise a source role value actually
/// present as a complete phrase can justify considering an older context.
pub(super) fn has_candidate(s:&Interaction)->bool{
 if !latest_groups(s).is_empty(){return true;}
 let current=normalized(&s.text);let current=format!(" {current} ");
 all_proposition_groups(s).iter().any(|g|participants(g).iter().any(|n|{let v=normalized(n);!v.is_empty()&&current.contains(&format!(" {v} "))}))
}
/// Reference candidates use the same validated proposition history as
/// propositional queries. Returning the explicit conversational order with
/// original spans avoids separate recency orderings for "it" and "why".
pub(super) fn reference_propositions(s:&Interaction)->(Vec<String>,BTreeMap<String,Vec<Value>>){
 let mut order=super::super::meaning_context::source_order(s);let mut order_seen=order.iter().cloned().collect::<BTreeSet<_>>();let mut groups=BTreeMap::<String,Vec<Value>>::new();let mut seen=BTreeSet::<String>::new();
 for group in super::super::meaning_context::proposition_groups(s){if let Some(source)=group["actualOriginalSource"].as_str(){if seen.insert(group_key(&group)){groups.entry(source.into()).or_default().push(group);}}}
 for row in conversation_graph::entries(s){let Some(source)=row["originalSource"].as_str().filter(|v|registered_utterance(v))else{continue;};let Some(end)=row["originalUtteranceByteSpan"][1].as_u64()else{continue;};if source==s.source&&end>s.source_text_origin_offset{continue;}if order_seen.insert(source.to_owned()){order.push(source.into());}
  for group in row["actualPropositionFocus"].as_array().into_iter().flatten(){if group["actualOriginalSource"]!=source{continue;}let Some(end)=group["actualOriginalSourceSpan"][1].as_u64()else{continue;};if source==s.source&&end>s.source_text_origin_offset{continue;}if seen.insert(group_key(group)){groups.entry(source.into()).or_default().push(group.clone());}}
 }(order,groups)
}
