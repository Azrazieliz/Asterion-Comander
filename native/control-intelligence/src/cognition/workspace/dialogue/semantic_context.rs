//! Shared request-local conversational context. The source-qualified proposition
//! graph, exact argument identities and active goals are separate projections of
//! one context; none grants authority or promotes a desire to an observation.
use super::*;
#[path="semantic_context/working_context.rs"] pub(super) mod working_context;
pub(super) fn request_scope()->impl Drop{working_context::request_scope()}
pub(super) fn scoped_atom_aliases(s:&Interaction,a:&Atom)->Vec<Value>{working_context::acquire(s).atom_aliases(a)}
/// A local nominal source alias follows a corrected proposition's actual
/// unchanged role lineage. It is considered at the exact current original
/// nominal occurrence and cannot become a global spelling/entity mapping.
pub(super) fn native_role_slot(relation:&str)->Option<usize>{match relation.split(':').next().unwrap_or(""){"nsubj"=>Some(if relation=="nsubj:pass"{1}else{0}),"obj"=>Some(1),"iobj"=>Some(2),"obl"=>Some(if relation=="obl:agent"{0}else{3}),_=>None}}
pub(super) fn scoped_nominal_alias_resolution(s:&Interaction,phrase:&str,language:&str,slot:usize,span:&Value)->Option<Result<Value,Value>>{
 let(a,b)=span[0].as_u64().zip(span[1].as_u64())?;let literal=s.text.get(a as usize..b as usize)?;if normalized(literal)!=normalized(phrase){return None;}let index=working_context::acquire(s);let (aliases,receipt)=index.scoped_nominal_aliases(&normalized(literal),language,slot);if aliases.is_empty(){return None;}
 let mut candidates=BTreeMap::<String,Value>::new();for alias in aliases{let Some(entity)=alias["actualCanonicalParticipant"].as_str()else{continue;};let Some(f)=s.knowledge.bases.iter().find(|f|!f.epistemic.conditional()&&f.valid.contains(s.time)&&alias["actualLiveCanonicalScopedFactId"]==f.id&&alias["actualLiveCanonicalScopedFactSources"]==json!(f.sources)&&alias["actualCanonicalScopedAtomKey"]==f.atom.key())else{continue;};let row=candidates.entry(entity.to_owned()).or_insert_with(||json!({"entity":entity,"actualOriginalCurrentNominalOccurrenceSpan":[a,b],"actualOriginalCurrentNominalOccurrenceText":literal,"actualCurrentOriginalSource":s.source,"actualSourceScopedCorrectionRoleAlias":true,"actualSourceRoleSlot":slot,"actualSourceScopedAliasWitnesses":[],"sourceRoots":[],"mentionWitnesses":[],"actualScopedAliasLineageAdmission":receipt,"currentProofRevalidated":true,"pragmaticReadingNotFactualIdentity":true}));let roots=row["sourceRoots"].as_array_mut().unwrap();for root in alias["sourceRoots"].as_array().into_iter().flatten(){if !roots.contains(root){roots.push(root.clone());}}let witness=json!({"id":f.id,"atom":f.atom,"sources":f.sources});let witnesses=row["mentionWitnesses"].as_array_mut().unwrap();if !witnesses.contains(&witness){witnesses.push(witness);}row["actualSourceScopedAliasWitnesses"].as_array_mut().unwrap().push(alias);}
 if candidates.is_empty(){return None;}if candidates.len()==1{return Some(Ok(candidates.into_values().next().unwrap()));}Some(Err(json!({"kind":"source-scoped-role-alias-reference-ambiguity","originalMentionSpan":[a,b],"originalMention":literal,"slot":slot,"options":candidates.keys().collect::<Vec<_>>(),"sourceWitnesses":candidates,"actualAllEligibleSourceScopedAliasIdentitiesPreserved":true})))
}


/// A recorded local alias must still occur in the current live source
/// revision lineage, not merely have a still-present endpoint entity.
pub(super) fn scoped_alias_receipt_live(s:&Interaction,row:&Value)->bool{
 let mut pending=vec![row];let mut actual=vec![];while let Some(v)=pending.pop(){match v{Value::Array(a)=>pending.extend(a),Value::Object(o)=>{if let Some(aliases)=o.get("actualSourceScopedAliasWitnesses").and_then(Value::as_array){actual.extend(aliases);}for field in ["actualIndependentUnchangedScopedRoleAlias","actualIndependentCompatibleSourceReferenceWitnesses"]{if let Some(v)=o.get(field){pending.push(v);}}},_=>{}}}if actual.is_empty(){return true;}let index=working_context::acquire(s);actual.into_iter().all(|alias|{let Some((spelling,language))=alias["actualOriginalOwnerRoleSpelling"].as_str().zip(alias["actualOriginalRoleSpellingLanguage"].as_str())else{return false;};let Some(slot)=alias["actualCanonicalScopedRoleSlot"].as_u64()else{return false;};let (rows,_)=index.scoped_nominal_aliases(&normalized(spelling),language,slot as usize);rows.iter().any(|row|row==alias)})
}
pub(super) fn normalized(s:&str)->String{
 s.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect::<Vec<_>>().join(" ")
}
fn participants(group:&Value)->BTreeSet<String>{
 group["actualGroundedPropositions"].as_array().into_iter().flatten().filter_map(|r|decode::<Atom>(&r["atom"],"context proposition").ok()).flat_map(|a|{
  if a.predicate=="source_scoped_predication"{return super::referent_context::entity_mentions(&a).into_iter().map(|(_,value)|value.to_owned()).collect::<Vec<_>>();}
  a.arguments.into_iter().enumerate().filter(|(i,_)|match a.predicate.as_str(){"be"=>*i==0,"event_argument"=>*i==2,"event_relation"|"event_grammatical_tense"|"event_source_statement"=>false,_=>true}).filter_map(|(_,v)|v.as_str().map(str::to_owned)).collect::<Vec<_>>()
 }).collect()
}
fn group_key(g:&Value)->String{let atoms=g["actualGroundedPropositions"].as_array().into_iter().flatten().map(|r|r["atom"].to_string()).collect::<BTreeSet<_>>();let typed=g["actualOriginalTypedScope"].as_array().cloned().unwrap_or_else(||if g["actualOriginalTypedScope"].is_object(){vec![g["actualOriginalTypedScope"].clone()]}else{vec![]});json!([g["actualOriginalSource"],g["actualOriginalSourceSpan"],g["actualOriginalAnswerBindings"],g["originalQuestionTime"],typed,atoms]).to_string()}
/// Transient source identities are only contextual evidence inside the
/// same live reviewed source lease; ordinary durable/reviewed roots retain
/// their preexisting semantics. A stale live component cannot be revived by
/// an explicit noun mention or by a retained compact proposition row.
pub(super) fn contextual_root_available(s:&Interaction,root:&str)->bool{
 !root.starts_with("transient:")||super::turn_synthesis::live_expression_source(s,root)
}
pub(super) fn contextual_group_available(s:&Interaction,group:&Value)->bool{
 group["actualOriginalSource"].as_str().is_some_and(|root|contextual_root_available(s,root))&&group["actualGroundedPropositions"].as_array().into_iter().flatten().flat_map(|claim|claim["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str)).all(|root|contextual_root_available(s,root))
}
fn all_proposition_groups(s:&Interaction)->Vec<Value>{let graph=super::super::meaning_context::retained(s).ok().flatten();let conversation=conversation_graph::entries(s);all_proposition_groups_from_graph(s,graph.as_ref(),&conversation)}
fn all_proposition_groups_from_graph(s:&Interaction,graph:Option<&crate::cognition::semantic::meaning_graph::MeaningGraph>,conversation:&[Value])->Vec<Value>{
 let mut rows=graph.map(|g|super::super::meaning_context::proposition_groups_from_graph(s,g)).unwrap_or_default();rows.retain(|g|contextual_group_available(s,g));let mut seen=rows.iter().map(group_key).collect::<BTreeSet<_>>();
 for row in conversation{for group in row["actualPropositionFocus"].as_array().into_iter().flatten(){if contextual_group_available(s,group)&&seen.insert(group_key(group)){rows.push(group.clone());}}}for group in super::variable_fact_memory::proposition_groups(s){if !contextual_group_available(s,&group){continue;}let key=group_key(&group);if seen.insert(key.clone()){rows.push(group);}else if let Some(old)=rows.iter_mut().find(|r|group_key(r)==key){old["actualRetainedVariableMembershipTuple"]=group["actualRetainedVariableMembershipTuple"].clone();old["actualWholeJoinedMembershipRevalidated"]=json!(true);old["actualOriginalMembersPresentedAsAnswer"]=group["actualOriginalMembersPresentedAsAnswer"].clone();}}rows
}
fn latest_groups(s:&Interaction)->Vec<Value>{
 let index=working_context::acquire(s);if let Some(source)=index.order.first(){index.source_groups(source)}else{conversation_graph::retained_proposition_groups(s).into_iter().filter(|g|contextual_group_available(s,g)).collect()}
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
 let index=working_context::acquire(s);let mut actual_aliases=vec![];
 for (group,aliases) in index.match_mentions(&wanted){
   let Some((a,b))=group["actualOriginalSourceSpan"][0].as_u64().zip(group["actualOriginalSourceSpan"][1].as_u64())else{continue;};
   if group["actualOriginalSource"]==s.source&&(a>=s.source_text_origin_offset||b>s.source_text_origin_offset){continue;}
   let key=group_key(&group);if seen.insert(key){out.push(group);actual_aliases.extend(aliases);}
 }

 (out,json!({"referenceMode":"explicit-shared-source-role-participant","exactMentionConstraints":mentions,"matchingRetainedIntentReferences":matching_goals,"actualSourceScopedMultilingualRoleAliases":actual_aliases,"actualAllRetainedSourceMatchesConsidered":true,"goalConditionsNotObservations":true,"referenceDoesNotEstablishPropositionIdentity":true}))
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
 let index=working_context::acquire(s);if index.has_explicit_mention(&s.text){return true;}
 if index.order.first().is_none_or(|src|!index.has_source_groups(src)){return false;}
 if let Some(contract)=super::super::source_requested_operation::cached_current_contract(s){
  let tokens=contract["sourceTokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  let deictic=tokens.iter().any(|r|r["observedStructuralTag"].as_str().is_some_and(|t|t.contains("Person=3")||t.contains("PronType=Dem")||t.contains("Poss=Yes")));
  if deictic{return true;}
  let explicit_roles=contract["candidateObligations"].as_array().into_iter().flatten().flat_map(|r|r["originalArgumentRoles"].as_array().into_iter().flatten()).any(|a|tokens.iter().any(|t|{
   let spans=a["originalSpan"][0].as_u64().zip(a["originalSpan"][1].as_u64()).zip(t["originalSpan"][0].as_u64().zip(t["originalSpan"][1].as_u64()));
   spans.is_some_and(|((l,h),(x,y))|l<=x&&y<=h)&&matches!(t["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"))&&!t["observedStructuralTag"].as_str().is_some_and(|tag|tag.contains("PronType=Int"))
  }));
  // Explicit independent lexical roles with no shared actual source
  // identity go to native ordinary understanding, not a gratuitous scan
  // of old topics. A structurally elliptical inquiry remains contextual.
  if explicit_roles{return false;}
 }
 true
}
/// Reference candidates use the same validated proposition history as
/// propositional queries. Returning the explicit conversational order with
/// original spans avoids separate recency orderings for "it" and "why".
pub(super) fn reference_propositions(s:&Interaction)->std::sync::Arc<working_context::WorkingContext>{working_context::acquire(s)}
pub(super) fn cached_reference_role_context(key:&str)->Option<Value>{working_context::reference_role_context_get(key)}
pub(super) fn cache_reference_role_context(key:String,value:&Value,memory:u64){working_context::reference_role_context_put(key,value,memory)}
pub(super) fn reference_pattern_occurrences(s:&Interaction,patterns:&[Atom],only_sources:Option<&BTreeSet<String>>,cancel:Option<&AtomicBool>)->Option<std::sync::Arc<super::referent_context::source_occurrences::Occurrences>>{working_context::reference_pattern_occurrences(s,patterns,only_sources,cancel)}
