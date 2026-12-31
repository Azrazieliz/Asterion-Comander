//! A general read-only conversational purpose graph. The product remembers
//! its *questions*, not just the most recent noun or a cached answer.
//! When new owner-attributed evidence changes a previous answer, revisit
//! the original semantic query in the actual native proof engine. Never
//! count absence as false, replay a work command, or restore revoked data.
use super::*;
use super::super::query::{self,Projection};
const FIELD:&str="sourceDialoguePurposes";
const FOCUS:&str="activeSourceDialoguePurpose";
const EXPLAIN_SELECTION:&str="pendingSourcePurposeExplanation";
const LAST_TURN:&str="lastSourcePurposeDialogueTurn";
const REASSESS:&str="sourceDialoguePurposeReassessmentAgenda";
const SCHEMA:&str="asterion.control.grounded-conversation-purpose/1";

#[path="question_reassessment.rs"]mod reassessment;
#[path="discourse_purpose/dependency_index.rs"] mod dependency_index;
pub(super) fn canonical_question_outcome(answer:&Value)->Option<Value>{outcome(answer)}
pub(super) fn exact_query_descriptor(meaning:&Value,answer:&Value)->Option<Value>{reassessment::descriptor(meaning,answer)}
pub(super) fn exact_query_reassessment(s:&Interaction,query:&Value,time:Option<i64>,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{reassessment::evaluate(s,query,time,grant,c)}
pub(super) fn corrected_question_response(s:&Interaction,original:&str,query:&Value,before:&Value,current:&Value,lang:&str,grant:&Value,c:&AtomicBool)->Result<(String,Value),String>{reassessment::render(s,original,query,before,current,lang,grant,c)}
pub(super) fn original_query_references_live(s:&Interaction,q:&Value)->bool{reassessment::references_live(s,q)}
pub(super) fn current_native_query_surface(s:&Interaction,q:&Value,answer:&Value,grant:&Value,c:&AtomicBool)->Result<(String,Value),String>{reassessment::current_native_surface(s,q,answer,grant,c)}
fn projection(act:&str)->Option<Projection>{match act{"query"=>Some(Projection::Bindings),"count-query"=>Some(Projection::DistinctCount),"alternative-query"=>Some(Projection::GroundedAlternatives),_=>None}}
fn seal(r:&Value)->Result<String,String>{let mut a=r.clone();if let Some(o)=a.as_object_mut(){o.remove("digest");}digest("control.conversation-purpose",&a)}
fn pin(mut r:Value)->Result<Value,String>{r["digest"]=json!(seal(&r)?);Ok(r)}
fn owner(s:&Interaction,v:&Value)->bool{v.as_str().is_some_and(|id|super::super::meaning_context::contextual_owner_source(s,id))}
fn purpose_scope_current(s:&Interaction,r:&Value)->bool{
 if let Some(lease)=super::super::meaning_context::ephemeral_elysium_context(s){
  r["actualEphemeralElysiumInquiryPacketLease"]==lease&&r["actualEphemeralElysiumInquiryOnly"]==true
 }else{r["actualEphemeralElysiumInquiryOnly"]!=true&&r["actualEphemeralElysiumInquiryPacketLease"].is_null()}
}
fn scoped_pin(s:&Interaction,mut r:Value)->Result<Value,String>{
 if let Some(lease)=super::super::meaning_context::ephemeral_elysium_context(s){r["actualEphemeralElysiumInquiryPacketLease"]=json!(lease);r["actualEphemeralElysiumInquiryOnly"]=json!(true);}
 pin(r)
}
pub(super) fn proof_context_pin(s:&Interaction)->Result<String,String>{let mut original=json!([composed_scope::declared_rule_scope_pin(s)?,s.discourse["roleEquivalenceLearning"],s.discourse["sourceKnowledgeRevisionDiscourse"],s.discourse["sourceOwnerLexemes"],s.discourse["nativeConceptHypotheses"]]);if let Some(lease)=super::super::meaning_context::ephemeral_elysium_context(s){original.as_array_mut().unwrap().push(json!(lease));}digest("control.retained-inquiry-semantic-source-context",&original)}
fn evidence_roots(v:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();fn walk(v:&Value,o:&mut BTreeSet<String>){match v{Value::Object(m)=>for(k,v)in m{if matches!(k.as_str(),"sources"|"sourceRoots"|"supportSources"|"constraintSources"|"referenceSources"|"fitSources"|"heldoutSources"|"priorSources"|"actualOriginalSourceRoots"|"actualOriginalContextSenseSources"|"actualOriginalLexicalOriginSources"|"actualOriginalPriorSourceRoots"){o.extend(v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}else{walk(v,o)}},Value::Array(a)=>for v in a{walk(v,o)},_=>{}}}walk(v,&mut out);out}
fn read_atoms(r:&Value)->Option<Vec<Atom>>{let a=decode::<Vec<Atom>>(&r["query"]["atoms"],"conversation purpose query").ok()?;if a.is_empty()||a.iter().any(|q|q.validate(false).is_err()){return None;}Some(a)}
fn valid(s:&Interaction,r:&Value)->bool{
 if r["schema"]!=SCHEMA||!owner(s,&r["originalSource"])||!purpose_scope_current(s,r)||r["originalText"].as_str().is_none_or(|v|v.is_empty())||r["digest"].as_str()!=seal(r).ok().as_deref()||(r["query"]["act"].as_str().and_then(projection).is_none()&&!(r["query"]["act"]=="scoped-quantified-query"&&r["query"]["readings"].as_array().is_some_and(|v|!v.is_empty()))&&!(r["query"]["act"]=="source-typed-role-query"&&r["query"]["exactTypedNativeQueryScopeVerified"]==true&&r["query"]["actualOriginalTypedMeaningAlternatives"].as_array().is_some_and(|v|!v.is_empty()))&&!(r["query"]["act"]=="source-composed-scope-query"&&r["query"]["exactComposedNativeQueryScopeVerified"]==true&&r["query"]["actualOriginalScopes"].as_array().is_some_and(|v|!v.is_empty())))||read_atoms(r).is_none(){return false;}
 if r["actualOriginalQuestionSha256"].is_string()&&r["actualOriginalQuestionSha256"]!=asterion_store::persistence::hash(r["originalText"].as_str().unwrap_or("").as_bytes())||super::super::meaning_context::ephemeral_elysium_context(s).is_some()&&!r["actualOriginalQuestionSha256"].is_string(){return false;}
 if r["worldFactsAsserted"]!=false||r["externalEffectsAuthorized"]!=false||r["meaningRoots"].as_array().is_none_or(|v|v.is_empty()||!v.iter().all(Value::is_string))||r["proofRoots"].as_array().is_none_or(|v|!v.iter().all(Value::is_string)){return false;}
 true
}
fn entries(s:&Interaction)->Vec<Value>{let project=json!(super::super::meaning_context::project_identity(s));s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(s,r)&&r.get("actualOriginalProjectIdentity").is_none_or(|v|v==&project)).cloned().collect()}
/// A grammatical repair fragment can revise only an actual immediately
/// preceding independently admitted inquiry (or its explicit continuation).
/// A previous question is retained historical intent, not replayed authority.
pub(super) fn repair_purposes(s:&Interaction)->Vec<Value>{
 let latest=s.discourse[LAST_TURN].as_str().or_else(||s.discourse["source"].as_str());let focus=&s.discourse[FOCUS];
 let retained=entries(s);let rows=retained.iter().filter(|r|r["queryIntentSupersededBy"].is_null()&&!retained.iter().any(|other|!other["queryIntentSupersededBy"].is_null()&&same_question_occurrence(other,r))&&r["query"]["exactNativeQueryScopeVerified"]==true&&r["originalTime"]==json!(s.time)&&
  (r["originalSource"].as_str()==latest||r["queryIdentity"]==*focus&&(
   s.discourse["meaning"]["actualPragmaticQuestionRevision"].is_object()||s.discourse["meaning"]["actualPragmaticQuestionContinuation"].is_object()||s.discourse["meaning"]["purposeExplanation"]["queryIdentity"]==r["queryIdentity"]
  ))).filter(|r|valid(s,r)).cloned().collect::<Vec<_>>();
 let mut unique=vec![];for row in rows{if !unique.iter().any(|r|same_question_occurrence(r,&row)){unique.push(row);}}unique
}
/// Explicit rejected-operand anchors can name an older inquiry even after
/// unrelated conversation. Return all surviving candidates, not an earlier
/// answer or a recency-selected interpretation; the current exact source
/// anchor must still identify the selected semantic role independently.
pub(super) fn anchored_repair_possible(s:&Interaction)->bool{s.discourse[FIELD].as_array().is_some_and(|rows|!rows.is_empty())}
pub(super) fn anchored_repair_purposes(s:&Interaction)->Vec<Value>{
 let retained=entries(s);let mut out=vec![];for r in &retained{if r["queryIntentSupersededBy"].is_string()||retained.iter().any(|other|other["queryIntentSupersededBy"].is_string()&&same_question_occurrence(other,r))||r["query"]["exactNativeQueryScopeVerified"]!=true||r["originalTime"]!=json!(s.time)||absolute_question_span(r).is_none(){continue;}if !out.iter().any(|old|same_question_occurrence(old,r)){out.push(r.clone());}}out
}
/// Retained exact original questions are correction witnesses, not new
/// mutation authority. Unlike immediate pragmatic inquiry repair, this
/// read-only operation can refer to an older source occurrence after
/// unrelated knowledge revisions. Its binding must still be supported
/// by the live source proposition and the authenticated common graph.
pub(super) fn retained_exact_correction_purposes(s:&Interaction,prior:&Atom,prior_roots:&BTreeSet<String>)->Vec<Value>{
 let groups=super::super::meaning_context::proposition_groups(s);
 let records=entries(s);let mut out=vec![];
 for r in &records{
  if r["queryIntentSupersededBy"].is_string()||records.iter().any(|other|other["queryIntentSupersededBy"].is_string()&&same_question_occurrence(other,r))||r["query"]["exactNativeQueryScopeVerified"]!=true||r["query"]["act"]!="query"||r["lastOutcome"]["status"]!="supported"||r["originalTime"]!=json!(s.time){continue;}
  let Some(span)=absolute_question_span(r)else{continue;};let Some(a)=read_atoms(r)else{continue;};let [q]=a.as_slice()else{continue;};
  let source_roots=r["proofRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
  if !prior_roots.iter().all(|root|source_roots.contains(root.as_str())){continue;}
  let actual=r["lastOutcome"]["supportedBindings"].as_array().into_iter().flatten().filter(|v|decode::<Bindings>(v,"previous verified inquiry binding").ok().and_then(|b|semantic::substitute_atom(q,&b).ok()).as_ref()==Some(prior)).collect::<Vec<_>>();
  if actual.is_empty(){continue;}
  for group in &groups{
   if group["actualOriginalAct"]!="query"||group["actualOriginalSource"]!=r["originalSource"]||group["actualOriginalSourceSpan"]!=json!(span)||group["originalQuestionTime"]!=r["originalTime"]{continue;}
   if !actual.iter().any(|v|**v==group["actualOriginalAnswerBindings"]){continue;}
   if !group["actualGroundedPropositions"].as_array().is_some_and(|claims|claims.iter().any(|claim|claim["atom"]==json!(prior)&&prior_roots.iter().all(|root|claim["sourceRoots"].as_array().into_iter().flatten().any(|v|v.as_str()==Some(root.as_str()))))){continue;}
   let mut row=r.clone();row["actualRetainedExactSourceBindingWitness"]=group.clone();row["actualPriorHistoricalKnowledgeRevision"]=r["lastEvaluatedRevision"].clone();row["actualCurrentFactMustBeIndependentlyRevalidated"]=json!(true);out.push(row);break;
  }
 }
 out
}
fn write(s:&mut Interaction,items:&[Value]){if !s.discourse.is_object(){s.discourse=json!({});}if items.is_empty(){if let Some(o)=s.discourse.as_object_mut(){o.remove(FIELD);}}else{s.discourse[FIELD]=json!(items);}}
fn tuples(v:&Value)->Option<Vec<Value>>{
 let mut values=BTreeMap::<String,Value>::new();for row in v.as_array().into_iter().flatten(){let b=row["bindings"].as_object()?;let a=json!(b);values.entry(a.to_string()).or_insert(a);}
 Some(values.into_values().collect())
}
/// Canonical semantic answer rather than a cached sentence: support sets,
/// conflicts, count, actual per-conjunct status. Ignore proof ID churn when
/// the answer is unchanged. Every fresh proof is still retained in its update.
fn outcome(a:&Value)->Option<Value>{
 if a["actualExactOriginalScopeProofComplete"]==true&&a["closureComplete"]==true&&a["absenceIsFalse"]==false&&a["worldFactsAsserted"]==false&&a["externalEffectsAuthorized"]==false{
  let status=a["status"].as_str()?;if !matches!(status,"supported"|"refuted"|"inconsistent"|"unknown"|"ambiguous"){return None;}let rows=a["actualScopeReadings"].as_array()?.iter().map(|r|{let status=r["status"].as_str()?;if !matches!(status,"supported"|"refuted"|"inconsistent"|"unknown")||!r["actualOriginalScope"].is_object(){return None;}Some(json!({"actualOriginalScopeDigest":digest("control.retained-composite-inquiry-original-expression",&r["actualOriginalScope"]).ok()?,"status":status,"hypotheticalScope":r["hypotheticalScope"]}))}).collect::<Option<Vec<_>>>()?;
  if rows.is_empty(){return None;}return Some(json!({"status":status,"actualIndependentComposedScopeOutcomes":rows,"answerInvariantAcrossCompleteReadings":a["answerInvariantAcrossCompleteReadings"],"absenceIsFalse":false}));
 }

 if a["status"]=="source-typed-role-query"&&a["closureComplete"]==true&&a["absenceIsFalse"]==false&&a["typeConstraintNotDiscarded"]==true{
  let common=a["actualCommonVerifiedBindingKeys"].as_array()?.iter().map(|v|serde_json::from_str::<Value>(v.as_str()?).ok()).collect::<Option<Vec<_>>>()?;let mut states=vec![];for r in a["actualAllIndependentTypedReadings"].as_array()?{let tuple_set=|field:&str|->Option<Vec<Value>>{let rows=r[field].as_array()?;let keys=rows.iter().map(|v|v["actualJoinedRelationBinding"]["bindings"].clone()).map(|v|(v.to_string(),v)).collect::<BTreeMap<_,_>>();Some(keys.into_values().collect())};states.push(json!({"verifiedBindings":tuple_set("typedQualifiedRelationBindings")?,"refutedBindings":tuple_set("typedRefutedRelationBindings")?,"unresolvedBindings":tuple_set("typeUnresolvedBindings")?,"definiteIdentityUnresolved":r["actualRelativeAnswerProjection"]["actualDefiniteIdentityUnresolved"]}));}
  if states.is_empty(){return None;}return Some(json!({"status":if a["answerInvariantAcrossCompleteReadings"]!=true{"ambiguous"}else if common.is_empty(){"unknown"}else{"supported"},"supportedBindings":common,"actualIndependentTypedOutcomes":states,"actualOriginalTypedRestrictionsPreserved":true,"absenceIsFalse":false}));
 }

 if a["allOriginalReadingsEvaluated"]==true&&a["absenceIsFalse"]==false{
  let status=a["status"].as_str()?;if !matches!(status,"supported"|"refuted"|"inconsistent"|"unknown"|"ambiguous"){return None;}
  let readings=a["readings"].as_array()?;if readings.is_empty(){return None;}
  let mut scoped=vec![];for r in readings{
   if !matches!(r["status"].as_str(),Some("supported"|"refuted"|"inconsistent"|"unknown")){return None;}
   scoped.push(json!({"status":r["status"],"operator":r["operator"],"outerNegation":r["outerNegation"],"knownDomainMembers":r["knownDomainMembers"],"knownAffirmativeMembers":r["knownAffirmativeMembers"],"knownContraryMembers":r["knownContraryMembers"],"symbolicEntailmentEstablished":r["symbolicEntailmentEstablished"]}));
  }
  return Some(json!({"status":status,"scopedQuantifiedReadings":scoped,"conclusionInvariantAcrossReadings":a["conclusionInvariantAcrossReadings"],"absenceIsFalse":false}));
 }
 let status=a["status"].as_str()?;if !matches!(status,"supported"|"refuted"|"inconsistent"|"conditional"|"unknown")||a["closureComplete"]!=true||a["absenceIsFalse"]!=false||a["reviewedSourceQuery"].is_object(){return None;}
 let conjuncts=a["conjuncts"].as_array().or_else(||a["alternatives"].as_array())?;if conjuncts.is_empty(){return None;}
 let mut states=vec![];for c in conjuncts{let state=c["status"].as_str()?;if !matches!(state,"supported"|"refuted"|"inconsistent"|"conditional"|"unknown"|"bindings"){return None;}let positive=tuples(&c["positive"])?;let negative=tuples(&c["negative"])?;let conditional=tuples(&c["conditional"])?;states.push(json!({"status":state,"positiveBindings":positive,"negativeBindings":negative,"conditionalBindings":conditional}));}
 Some(json!({"status":status,"conjunctStates":states,"supportedBindings":tuples(&a["solutions"])?,"conflictingBindings":tuples(&a["conflicts"])?,"aggregate":a["aggregate"],"absenceIsFalse":false}))
}
fn source_question_identity(s:&Interaction,text:&str,absolute:[u64;2],query:&Value,time:&Value)->Result<String,String>{
 digest("control.dialogue-purpose-query-source-occurrence",&json!([s.source,absolute,asterion_store::persistence::hash(text.as_bytes()),query,time]))
}
fn absolute_question_span(row:&Value)->Option<[u64;2]>{let span=if row["actualAbsoluteOriginalSourceSpan"].is_array(){&row["actualAbsoluteOriginalSourceSpan"]}else{&row["originalSourceSpan"]};let a=span[0].as_u64()?;let b=span[1].as_u64()?;(b>=a&&b-a==row["originalText"].as_str()?.len()as u64).then_some([a,b])}
fn same_question_occurrence(a:&Value,b:&Value)->bool{a["originalSource"]==b["originalSource"]&&a["originalText"]==b["originalText"]&&a["query"]==b["query"]&&a["originalTime"]==b["originalTime"]&&absolute_question_span(a).is_some_and(|span|absolute_question_span(b)==Some(span))}
fn capture_scoped(s:&Interaction,meaning:&Value,answer:&Value,text:&str,span:Value,language:&str,time:Value,revision:&str)->Result<Option<Value>,String>{
  let Some(previous)=outcome(answer)else{return Ok(None);};
  let Some(original)=meaning["readings"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};let readings=answer["actualOriginalAcceptedQuantifierReadings"].as_array().filter(|v|v.len()==original.len()).unwrap_or(original);
  let mut dependencies=vec![];let mut keys=BTreeSet::new();
  for reading in readings{
   let Ok(restrictions)=decode::<Vec<Atom>>(&reading["premises"],"quantifier restriction dependencies")else{return Ok(None);};
   let Ok(head)=decode::<Atom>(&reading["conclusion"],"quantifier conclusion dependency")else{return Ok(None);};
   for atom in restrictions.into_iter().chain(std::iter::once(head)){if keys.insert(atom.key()){dependencies.push(atom);}}
  }
  if dependencies.is_empty(){return Ok(None);}
  let query=json!({"act":"scoped-quantified-query","atoms":dependencies,"readings":readings,"dependencyAtomsNotConjoined":true});
  let local=if span.is_array(){decode::<[u64;2]>(&span,"original quantified query scope")?}else{[0,text.len()as u64]};let absolute=[s.source_text_origin_offset.saturating_add(local[0]),s.source_text_origin_offset.saturating_add(local[1])];let id=source_question_identity(s,text,absolute,&query,&time)?;
  let mut roots=BTreeSet::from([s.source.clone()]);roots.extend(evidence_roots(meaning));
  let mut proven=evidence_roots(answer);let actual=s.knowledge.bases.iter().flat_map(|f|f.sources.iter()).chain(s.knowledge.rules.iter().flat_map(|r|r.sources.iter())).cloned().collect::<BTreeSet<_>>();
  proven.retain(|v|actual.contains(v)||answer["actualContextualQuantifierReadingProofs"].is_array()&&super::super::meaning_context::contextual_owner_source(s,v));
  let record=scoped_pin(s,json!({"schema":SCHEMA,"queryIdentity":id,"actualOriginalProjectIdentity":super::super::meaning_context::project_identity(s),"originalSource":s.source,"originalText":text,"originalSourceSpan":local,"actualAbsoluteOriginalSourceSpan":absolute,"actualOriginalQuestionSha256":asterion_store::persistence::hash(text.as_bytes()),"originalLanguage":language,"originalTime":time,"query":query,"meaningRoots":roots,"proofRoots":proven,"lastOutcome":previous,"lastEvaluatedRevision":revision,"actualLastEvaluatedSourceRuleScopePin":proof_context_pin(s)?,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))?;
  return Ok(valid(s,&record).then_some(record));
}
fn original_query_roles(s:&Interaction,meaning:&Value)->Vec<Value>{
 let mut out=meaning["sourceRoleParticipants"].as_array().cloned().unwrap_or_default();if let Some(case)=meaning["foreignRoleShape"]["case"].as_str(){for role in &mut out{if role["role"]=="object"{role["actualOriginalSourceCaseMarker"]=json!(case);}}}
 for row in &mut out{if row["actualOriginalSourceLanguage"].is_null(){row["actualOriginalSourceLanguage"]=json!(s.language);}}
 let continuation=&meaning["actualPragmaticQuestionContinuation"];let revision=&meaning["actualPragmaticQuestionRevision"];let is_revision=revision["actualPriorInquiryIntentRevised"]==true;
 let inherited=if continuation["actualOriginalInquiryNotSuperseded"]==true{continuation}else if is_revision{revision}else{return out;};
 let prior=&inherited["priorOriginalNativeQuery"];let Ok(prior_atoms)=decode::<Vec<Atom>>(&prior["atoms"],"prior original query role witnesses")else{return out;};
 let Ok(current_atoms)=decode::<Vec<Atom>>(&meaning["atoms"],"continued current query role witnesses")else{return out;};
 let changed=inherited["actualChangedArgumentOccurrences"].as_array().into_iter().flatten().filter_map(|v|Some((v[0].as_u64()?as usize,v[1].as_u64()?as usize))).collect::<BTreeSet<_>>();
 for role in inherited["actualPriorOriginalQueryRoleWitnesses"].as_array().into_iter().flatten(){let slot=match role["role"].as_str(){Some("subject")=>0,Some("object")=>1,_=>continue,};let entity=&role["entity"];
  if prior_atoms.iter().enumerate().any(|(i,a)|!changed.contains(&(i,slot))&&a.arguments.get(slot)==Some(entity)&&current_atoms.get(i).and_then(|a|a.arguments.get(slot))==Some(entity)){
   let mut row=role.clone();row["actualInheritedOriginalQueryRoleWitness"]=json!(true);if row["actualOriginalSource"].is_null(){row["actualOriginalSource"]=inherited["priorQuestionSource"].clone();}if row["actualOriginalSourceLanguage"].is_null(){row["actualOriginalSourceLanguage"]=inherited["priorOriginalQuestionLanguage"].clone();}if !out.contains(&row){out.push(row);}
  }
 }
 let fragment=if is_revision{&inherited["actualOriginalRepairFragment"]}else{&inherited["actualOriginalContinuationFragment"]};let root=&fragment["actualOriginalFragmentRoot"];let source_case=&fragment["actualOriginalSourceCase"];
 // A fragment contributes the exact expression that actually changed.
 // In the next turn the retained predicate roles can be used without
 // pretending that this new fragment was a full copy of the old question.
 for (i,j) in changed{let Some(entity)=current_atoms.get(i).and_then(|a|a.arguments.get(j))else{continue;};let label=match j{0=>"subject",1=>"object",_=>continue,};let witness=json!({"entity":entity,"role":label,"sourceHeadTag":root["tag"],"sourceHeadSurface":root["surface"],"originalSourceSpan":fragment["actualOriginalFragmentSpan"],"actualOriginalSource":if is_revision{&inherited["actualOriginalOwnerRepairSource"]}else{&inherited["actualOriginalOwnerContinuationSource"]},"actualOriginalSourceLanguage":fragment["actualSourceLanguage"],"actualInheritedPredicateRoleOccurrence":[i,j],"actualCurrentFragmentGrammaticalCase":source_case,"actualOriginalScopeNotFullNewClause":true});if !out.contains(&witness){out.push(witness);}
 }
 out
}
fn capture_typed(s:&Interaction,meaning:&Value,answer:&Value,text:&str,span:[u64;2],language:&str,time:Value,revision:&str)->Result<Option<Value>,String>{
 if meaning["actualTypedInquiryReplay"].is_object(){return Ok(None);}let Some(previous)=outcome(answer)else{return Ok(None);};let Some(query)=exact_query_descriptor(meaning,answer)else{return Ok(None);};if query["exactTypedNativeQueryScopeVerified"]!=true||!reassessment::references_live(s,&query){return Ok(None);}let absolute=[s.source_text_origin_offset.saturating_add(span[0]),s.source_text_origin_offset.saturating_add(span[1])];let key=source_question_identity(s,text,absolute,&query,&time)?;let mut roots=BTreeSet::from([s.source.clone()]);roots.extend(evidence_roots(meaning));roots.extend(super::grounded_reference_sources(s));let proven=evidence_roots(answer);
 let row=scoped_pin(s,json!({"schema":SCHEMA,"queryIdentity":key,"originalSource":s.source,"originalText":text,"originalSourceSpan":span,"actualAbsoluteOriginalSourceSpan":absolute,"actualOriginalQuestionSha256":asterion_store::persistence::hash(text.as_bytes()),"actualOriginalQueryRoleWitnesses":original_query_roles(s,meaning),"originalLanguage":language,"originalTime":time,"query":query,"meaningRoots":roots,"proofRoots":proven,"lastOutcome":previous,"lastEvaluatedRevision":revision,"actualLastEvaluatedSourceRuleScopePin":proof_context_pin(s)?,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))?;Ok(valid(s,&row).then_some(row))
}
fn capture_composed(s:&Interaction,meaning:&Value,answer:&Value,text:&str,span:[u64;2],language:&str,time:Value,revision:&str)->Result<Option<Value>,String>{
 let reference=&meaning["actualPreviousComposedScopeReference"];if reference["actualRetainedCompositeInquiryIdentity"].is_string()||reference["actualAutomaticPriorCompositeInquiryReassessment"]==true{return Ok(None);}let Some(previous)=outcome(answer)else{return Ok(None);};if !previous["actualIndependentComposedScopeOutcomes"].is_array()||meaning["act"]!="source-composed-scope-query"||meaning["allSourceTokensAccountedFor"]!=true||meaning["externalEffectsAuthorized"]!=false{return Ok(None);}
 let scopes=&meaning["actualOriginalScopes"];let Some(dependencies)=composed_scope::retained_scope_dependencies(scopes)?else{return Ok(None);};if answer["actualScopeReadings"].as_array().is_none_or(|rows|rows.len()!=scopes.as_array().map_or(0,Vec::len)||!rows.iter().zip(scopes.as_array().into_iter().flatten()).all(|(r,scope)|r["actualOriginalScope"]==*scope)){return Ok(None);}
 let query=json!({"act":"source-composed-scope-query","atoms":dependencies,"actualOriginalScopes":scopes,"exactComposedNativeQueryScopeVerified":true,"exactNativeQueryScopeVerified":false,"actualDependencyAtomsNotConjoined":true});
 let absolute=[s.source_text_origin_offset.saturating_add(span[0]),s.source_text_origin_offset.saturating_add(span[1])];let identity=source_question_identity(s,text,absolute,&query,&time)?;let mut roots=BTreeSet::from([s.source.clone()]);roots.extend(evidence_roots(meaning));let proof=evidence_roots(answer);
 let row=scoped_pin(s,json!({"schema":SCHEMA,"queryIdentity":identity,"actualOriginalProjectIdentity":super::super::meaning_context::project_identity(s),"originalSource":s.source,"originalText":text,"originalSourceSpan":span,"actualAbsoluteOriginalSourceSpan":absolute,"actualOriginalQuestionSha256":asterion_store::persistence::hash(text.as_bytes()),"originalLanguage":language,"originalTime":time,"query":query,"meaningRoots":roots,"proofRoots":proof,"lastOutcome":previous,"lastEvaluatedRevision":revision,"actualLastEvaluatedSourceRuleScopePin":proof_context_pin(s)?,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))?;
 Ok(valid(s,&row).then_some(row))
}
/// A confirmed original lexical choice can finish a *prior question*.
/// Do not index the current numeral or confirmation phrase as a new
/// question. Its exact earlier source and owner choice remain the
/// semantic dependencies of every future reassessment.
fn capture_frontier_inquiry(s:&Interaction)->Result<Option<Value>,String>{
 let c=&s.meaning["actualOwnerSelectedOriginalSenseContinuation"];if !c.is_object()||s.meaning["actualOriginalReadOnlyScopeReopened"]!=true||!super::super::meaning_context::retained_frontier_choice_still_live(s,c){return Ok(None);}
 let Some(source)=c["actualOriginalSource"].as_str()else{return Ok(None);};let Some(text)=c["actualOriginalSourceText"].as_str()else{return Ok(None);};let Some(offset)=c["actualOriginalSourceOriginOffset"].as_u64()else{return Ok(None);};if !owner(s,&json!(source))||c["actualOriginalSourceSha256"]!=asterion_store::persistence::hash(text.as_bytes()){return Ok(None);}
 let Some(previous)=outcome(&s.answers)else{return Ok(None);};let Some(query)=exact_query_descriptor(&s.meaning,&s.answers)else{return Ok(None);};if !reassessment::references_live(s,&query){return Ok(None);}
 let span=[offset,offset.saturating_add(text.len()as u64)];let key=digest("control.dialogue-purpose-query-source-occurrence",&json!([source,span,c["actualOriginalSourceSha256"],query,s.time]))?;
 let mut roots=BTreeSet::from([source.to_owned(),s.source.clone()]);roots.extend(evidence_roots(&s.meaning));roots.extend(c["actualOriginalContextSenseSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 let mut witnesses=original_query_roles(s,&s.meaning);if witnesses.is_empty(){let original=&s.meaning["actualOriginalRoleQueryMeaning"];let rows=original_query_roles(s,original);let maps=s.meaning["roleEquivalenceTransfer"].as_array().map(Vec::as_slice).unwrap_or(&[]);for mut role in rows{let Some(slot)=(match role["role"].as_str(){Some("subject")=>Some(0usize),Some("object")=>Some(1usize),_=>None})else{continue;};let entity=&role["entity"];let mut targets=BTreeSet::new();for mapping in maps{let original=&mapping["originalAtom"];if original["arguments"][slot]!=*entity{continue;}let mut position=slot;let mut valid=true;for edge in mapping["mappingPath"].as_array().into_iter().flatten(){let positions=edge["mapping"]["targetRoleFromSource"].as_array().into_iter().flatten().enumerate().filter(|(_,r)|r.as_u64()==Some(position as u64)).map(|(i,_)|i).collect::<Vec<_>>();let [next]=positions.as_slice()else{valid=false;break;};position=*next;}if valid&&mapping["transformedAtom"]["arguments"][position]==*entity{targets.insert(position);}}
  if targets.len()==1{let target=*targets.first().unwrap();role["actualOriginalSourceRoleIndex"]=json!(slot);role["actualCurrentMappedRoleIndex"]=json!(target);role["actualOriginalSourceRoleLabel"]=role["role"].clone();role["role"]=json!(if target==0{"subject"}else if target==1{"object"}else{"mapped-role"});role["actualOriginalSource"]=json!(source);role["actualOriginalOwnerConfirmedRoleProjection"]=json!(true);witnesses.push(role);}
 }}
 for role in &mut witnesses{if role["actualOriginalSource"].is_null(){role["actualOriginalSource"]=json!(source);}}
 let row=scoped_pin(s,json!({"schema":SCHEMA,"queryIdentity":key,"originalSource":source,"actualCurrentAnswerSelectionSource":s.source,"actualOriginalProjectIdentity":super::super::meaning_context::project_identity(s),"originalText":text,"originalSourceSpan":[0,text.len()],"actualAbsoluteOriginalSourceSpan":span,"actualOriginalQuestionSha256":c["actualOriginalSourceSha256"],"actualOriginalQueryRoleWitnesses":witnesses,"originalLanguage":c["actualOriginalSourceLanguage"],"originalTime":s.time,"query":query,"meaningRoots":roots,"proofRoots":evidence_roots(&s.answers),"lastOutcome":previous,"lastEvaluatedRevision":s.knowledge.revision,"actualLastEvaluatedSourceRuleScopePin":proof_context_pin(s)?,"actualOriginalQuestionReopenedByExactOwnerSourceChoice":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))?;
 Ok(valid(s,&row).then_some(row))
}

fn capture(s:&Interaction)->Result<Option<Value>,String>{
 if matches!(s.phase.as_str(),"done"|"blocked")&&s.meaning["actualOwnerSelectedOriginalSenseContinuation"].is_object(){return capture_frontier_inquiry(s);}
 if !matches!(s.phase.as_str(),"done"|"blocked")||!super::super::meaning_context::contextual_owner_source(s,&s.source)||s.text.is_empty()||read_only_context(&s.meaning)||s.meaning["purposeExplanation"].is_object()||s.meaning["clarifiedBy"].is_object()&&s.meaning["actualPragmaticQuestionRevision"].is_null()&&s.meaning["actualPragmaticQuestionContinuation"].is_null()||s.answers["reviewedSourceQuery"].is_object(){return Ok(None);}
 if s.meaning["act"]=="source-composed-scope-query"{return capture_composed(s,&s.meaning,&s.answers,&s.text,[0,s.text.len()as u64],&s.language,json!(s.time),&s.knowledge.revision);}
 if s.meaning["act"]=="source-typed-role-query"{return capture_typed(s,&s.meaning,&s.answers,&s.text,[0,s.text.len()as u64],&s.language,json!(s.time),&s.knowledge.revision);}
 if s.meaning["act"]=="scoped-quantified-query"{return capture_scoped(s,&s.meaning,&s.answers,&s.text,Value::Null,&s.language,json!(s.time),&s.knowledge.revision);}
 if s.meaning["act"].as_str().and_then(projection).is_none(){return Ok(None);}let Some(previous)=outcome(&s.answers)else{return Ok(None);};let queries=atoms(&s.meaning)?;if queries.is_empty()||queries.iter().any(|q|q.validate(false).is_err()){return Ok(None);}
 query::validate_exclusion(&queries,s.meaning.get("excludedBinding").filter(|v|!v.is_null()))?;
 let Some(query)=exact_query_descriptor(&s.meaning,&s.answers)else{return Ok(None);};if !reassessment::references_live(s,&query){return Ok(None);}let key=source_question_identity(s,&s.text,[s.source_text_origin_offset,s.source_text_origin_offset.saturating_add(s.text.len()as u64)],&query,&json!(s.time))?;
 let mut roots=BTreeSet::from([s.source.clone()]);roots.extend(evidence_roots(&s.meaning));roots.extend(super::grounded_reference_sources(s));
 let proven=evidence_roots(&s.answers);
 let record=scoped_pin(s,json!({"schema":SCHEMA,"queryIdentity":key,"originalSource":s.source,"originalText":s.text,"originalSourceSpan":[0,s.text.len()],"actualAbsoluteOriginalSourceSpan":[s.source_text_origin_offset,s.source_text_origin_offset.saturating_add(s.text.len()as u64)],"actualOriginalQuestionSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalQueryRoleWitnesses":original_query_roles(s,&s.meaning),"originalLanguage":s.language,"originalTime":s.time,"query":query,"meaningRoots":roots,"proofRoots":proven,"lastOutcome":previous,"lastEvaluatedRevision":s.knowledge.revision,"actualLastEvaluatedSourceRuleScopePin":proof_context_pin(s)?,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))?;
 Ok(valid(s,&record).then_some(record))
}
/// A compound turn is several question objects, not a single flattened
/// witness conjunction. Preserve each exact sentence span and its independently
/// admitted (possibly source-role projected) query.
fn capture_compound(s:&Interaction)->Result<Vec<Value>,String>{
 if s.phase!="done"||!matches!(s.answers["status"].as_str(),Some("compound-answered"|"compound-answered-partial"|"conversation-sequence-complete"))||!super::super::meaning_context::contextual_owner_source(s,&s.source){return Ok(vec![]);}
 let mut records=vec![];
 for row in s.answers["clauses"].as_array().into_iter() .flatten(){
  let clause=&row["clause"];let meaning=&row["meaning"];let sequence=s.answers["status"]=="conversation-sequence-complete";
  if read_only_context(meaning)||if sequence{row["answered"]!=true||row["externalEffectsAuthorized"]!=false}else{row["answered"]!=true||clause["verifiedSingleMeaning"]!=true}{continue;}
  let (a,b,original,answer)=if sequence{(&row["sourceSpan"][0],&row["sourceSpan"][1],&row["originalText"],&row["answerReceipt"])}else{(&clause["startByte"],&clause["endByte"],&clause["text"],&row["answer"])};
  let Some((start,end))=a.as_u64().zip(b.as_u64()).and_then(|(a,b)|usize::try_from(a).ok().zip(usize::try_from(b).ok()))else{continue;};
  let Some(text)=s.text.get(start..end).filter(|v|Some(*v)==original.as_str())else{continue;};
  if meaning["act"]=="source-composed-scope-query"{let time=if sequence&&row.get("answerTime").is_some(){row["answerTime"].clone()}else{json!(s.time)};if let Some(r)=capture_composed(s,meaning,answer,text,[start as u64,end as u64],row["answerLanguage"].as_str().unwrap_or(&s.language),time,row["answerKnowledgeRevision"].as_str().unwrap_or(&s.knowledge.revision))?{records.push(r);}continue;}
  if meaning["act"]=="source-typed-role-query"{let time=if sequence&&row.get("answerTime").is_some(){row["answerTime"].clone()}else{json!(s.time)};if let Some(r)=capture_typed(s,meaning,answer,text,[start as u64,end as u64],row["answerLanguage"].as_str().unwrap_or(&s.language),time,row["answerKnowledgeRevision"].as_str().unwrap_or(&s.knowledge.revision))?{records.push(r);}continue;}
  if meaning["act"]=="scoped-quantified-query"{if let Some(r)=capture_scoped(s,meaning,answer,text,json!([start,end]),row["answerLanguage"].as_str().unwrap_or(&s.language),if sequence&&row.get("answerTime").is_some(){row["answerTime"].clone()}else{json!(s.time)},row["answerKnowledgeRevision"].as_str().unwrap_or(&s.knowledge.revision))?{records.push(r);}continue;}
  if meaning["act"].as_str().and_then(projection).is_none(){continue;}
  let Some(previous)=outcome(answer)else{continue;};
  let Ok(queries)=decode::<Vec<Atom>>(&meaning["atoms"],"original compound question scope")else{continue;};
  if queries.is_empty()||queries.iter().any(|q|q.validate(false).is_err()){continue;}
  if query::validate_exclusion(&queries,meaning.get("excludedBinding").filter(|v|!v.is_null())).is_err(){continue;}
  let Some(query)=exact_query_descriptor(meaning,answer)else{continue;};if !reassessment::references_live(s,&query){continue;}
  let original_time=if sequence&&row.get("answerTime").is_some(){row["answerTime"].clone()}else{json!(s.time)};let id=source_question_identity(s,text,[s.source_text_origin_offset.saturating_add(start as u64),s.source_text_origin_offset.saturating_add(end as u64)],&query,&original_time)?;
  let mut roots=BTreeSet::from([s.source.clone()]);roots.extend(evidence_roots(meaning));roots.extend(evidence_roots(&clause["interpretations"]));
  let proven=evidence_roots(answer);
  let record=scoped_pin(s,json!({"schema":SCHEMA,"queryIdentity":id,"originalSource":s.source,"originalText":text,"originalSourceSpan":[start,end],"actualAbsoluteOriginalSourceSpan":[s.source_text_origin_offset.saturating_add(start as u64),s.source_text_origin_offset.saturating_add(end as u64)],"actualOriginalQuestionSha256":asterion_store::persistence::hash(text.as_bytes()),"actualOriginalQueryRoleWitnesses":original_query_roles(s,meaning),"originalLanguage":row["answerLanguage"].as_str().unwrap_or(&s.language),"originalTime":original_time,"query":query,"meaningRoots":roots,"proofRoots":proven,"lastOutcome":previous,"lastEvaluatedRevision":row["answerKnowledgeRevision"].as_str().unwrap_or(&s.knowledge.revision),"worldFactsAsserted":false,"externalEffectsAuthorized":false}))?;
  if valid(s,&record){records.push(record);}
 }
 Ok(records)
}
/// Match a hypothetical's actual semantic predicates and source-rule
/// dependencies to previous independent read-only question purposes. Keep
/// their original individual binding scopes rather than flattening every
/// question into a single conjunction. Counts/alternatives requiring a
/// distinct conditional aggregation stay separate until such semantics exist.
pub(super) fn hypothetical_purpose_plan(s:&Interaction,assumptions:&[Atom],retract:&[Atom])->Value{
 let records=entries(s);let memory=if s.meaning_memory_grant==0{64<<20}else{s.meaning_memory_grant};let changed=dependency_index::Changes::hypothetical(s,assumptions,retract);let (selected,dependency)=dependency_index::select(&records,&changed,memory/8);let mut out=vec![];let mut deferred=vec![];let mut extent=0u64;
 for i in selected{let r=&records[i];if r["queryIntentSupersededBy"].is_string()||r["originalTime"]!=json!(s.time){continue;}if r["query"]["act"]!="query"||r["query"]["exactNativeQueryScopeVerified"]!=true||!r["originalSource"].as_str().is_some_and(registered_utterance)||!reassessment::references_live(s,&r["query"]){deferred.push(json!({"queryIdentity":r["queryIdentity"],"originalSource":r["originalSource"],"actualOriginalPurposeRequiresSeparateQualifiedScope":true}));continue;}let Some(a)=read_atoms(r)else{continue;};
  let mut purpose=json!({"queryIdentity":r["queryIdentity"],"originalSource":r["originalSource"],"originalText":r["originalText"],"query":a});if !r["query"]["excludedBinding"].is_null(){purpose["excludedBinding"]=r["query"]["excludedBinding"].clone();}
  let bytes=crate::cognition::workspace::serialized_extent(&purpose).unwrap_or(u64::MAX).saturating_mul(8);if extent.saturating_add(bytes)>memory/8{deferred.push(json!({"queryIdentity":r["queryIdentity"],"originalSource":r["originalSource"],"actualMinimumWorkingMemoryBytes":extent.saturating_add(bytes),"actualOriginalPurposeNotDiscarded":true}));continue;}extent+=bytes;out.push(purpose);
 }
 json!({"actualAffectedOriginalReadOnlyPurposes":out,"actualDeferredOriginalPurposeScopes":deferred,"actualAllAffectedScopesAdmittedForIsolatedRead":deferred.is_empty(),"actualFullDependencySelection":dependency,"actualNoHypotheticalWorldFactAsserted":true})
}
pub(super) fn hypothetical_purposes(s:&Interaction,assumptions:&[Atom],retract:&[Atom])->Vec<Value>{hypothetical_purpose_plan(s,assumptions,retract)["actualAffectedOriginalReadOnlyPurposes"].as_array().cloned().unwrap_or_default()}

fn neighbor_factors(records:&[Value])->Value{
 let mut by_atom=BTreeMap::<String,BTreeSet<String>>::new();let mut by_predicate=BTreeMap::<String,BTreeSet<String>>::new();
 for r in records{let Some(id)=r["queryIdentity"].as_str()else{continue;};let Some(a)=read_atoms(r)else{continue;};for atom in a{by_atom.entry(atom.key()).or_default().insert(id.into());by_predicate.entry(format!("{}/{}",atom.predicate,atom.arguments.len())).or_default().insert(id.into());}}
 json!({"actualSharedOriginalAtomFactors":by_atom,"actualSharedPredicateSignatureFactors":by_predicate,"actualNoQuadraticPurposePairExpansion":true,"worldFactsAsserted":false})
}
fn binding_labels(s:&Interaction,new:&Value)->Vec<String>{new["supportedBindings"].as_array().into_iter().flatten().filter_map(Value::as_object).filter(|b|!b.is_empty()).map(|b|b.values().map(|v|v.as_str().map(|x|scoped_subject_label(s,x)).unwrap_or_else(||v.to_string())).collect::<Vec<_>>().join(", ")).take(8).collect()}
fn feedback_text(s:&Interaction,r:&Value,old:&Value,next:&Value)->String{
 let original=r["originalText"].as_str().unwrap_or("the earlier question");let status=next["status"].as_str().unwrap_or("unknown");let before=old["status"].as_str().unwrap_or("unestablished");let mut text=if old.is_null(){format!("We can revisit your earlier question, “{original}”")}else{format!("That also changes the evidence for your earlier question, “{original}”")};
 if before!=status||old.is_null(){let answer=match status{"supported"=>" The available evidence now supports it.","refuted"=>" The current evidence explicitly contradicts it.","inconsistent"=>" There is now conflicting evidence; I can't establish a consistent answer.","conditional"=>" The relationship is only conditionally evidenced.",_=>" The conclusion is not established by the current evidence."};text.push_str(answer);}else if old["supportedBindings"]!=next["supportedBindings"]{text.push_str(" The supported matches have changed.");}else if old["aggregate"]!=next["aggregate"]{text.push_str(" The supported count has changed.");}else{text.push_str(" Some parts of the question now have different support; the overall conclusion is unchanged.");}
 if let Some(scopes)=next["scopedQuantifiedReadings"].as_array(){for scope in scopes.iter().take(2){
  let n=scope["knownDomainMembers"].as_array().map(Vec::len).unwrap_or(0);let yes=scope["knownAffirmativeMembers"].as_array().map(Vec::len).unwrap_or(0);let no=scope["knownContraryMembers"].as_array().map(Vec::len).unwrap_or(0);
  text.push_str(&format!(" Current evidence covers {n} known matching members, with {yes} affirmative and {no} contrary witnesses; this is not an exhaustive population."));
 }return text;}
 if let Some(n)=next["aggregate"]["count"].as_u64(){text.push_str(&format!(" Verified matches: {n}."));}else if status=="supported"{let labels=binding_labels(s,next);if !labels.is_empty(){text.push_str(&format!(" Current supported values: {}.",labels.join("; ")));}}
 if status=="unknown"||status=="conditional"||status=="inconsistent"{let states=next["conjunctStates"].as_array().cloned().unwrap_or_default();let supported=states.iter().filter(|r|r["status"]=="supported").count();if states.len()>1&&supported>0{text.push_str(&format!(" {supported} of the {} conditions have affirmative source support.",states.len()));}}
 text
}
fn admit_purpose(s:&mut Interaction,records:&mut Vec<Value>,row:Value,grant:&Value)->Result<Option<String>,String>{
 // A child and its enclosing turn may both observe one exact source
 // occurrence. Never recreate the earlier inquiry or erase its revision.
 if let Some(prior)=records.iter().filter(|r|same_question_occurrence(r,&row)).max_by_key(|r|!r["queryIntentSupersededBy"].is_null()){let id=prior["queryIdentity"].as_str().ok_or("E_STATE: retained original inquiry identity")?.to_owned();if prior["queryIntentSupersededBy"].is_null(){s.discourse[FOCUS]=json!(id);}return Ok(Some(id));}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(0);let current=crate::cognition::workspace::serialized_extent(s)?;
 let old=crate::cognition::workspace::serialized_extent(&s.discourse[FIELD])?;
 let entries=crate::cognition::workspace::serialized_extent(records)?;
 let row_size=crate::cognition::workspace::serialized_extent(&row)?;
 let required=current.saturating_sub(old).saturating_add(entries).saturating_add(row_size).saturating_mul(8);
 if required>memory{
  let gap=json!({"originalQuestionSource":row["originalSource"],"originalQueryIdentity":row["queryIdentity"],"actualOriginalSourceScopeDigest":row["digest"],"minimumMemoryBytes":required,"earlierPurposesPreserved":true,"reason":"current grant cannot retain this complete independent inquiry outcome"});
  s.answers["actualConversationalPurposeRetentionDeferred"]=gap;return Ok(None);
 }
 let id=row["queryIdentity"].as_str().ok_or("E_STATE: source inquiry identity")?.to_owned();records.retain(|p|p["queryIdentity"]!=row["queryIdentity"]);records.insert(0,row.clone());s.discourse[FOCUS]=row["queryIdentity"].clone();Ok(Some(id))
}
/// Reviewable lease-local perceptual inputs, not every packet root. The
/// immutable original source must actually back a nonconditional native
/// knowledge fact before it can affect the shared purpose agenda.
fn live_reviewed_inquiry_sources(s:&Interaction)->BTreeSet<String>{
 if super::super::meaning_context::ephemeral_elysium_context(s).is_none(){return BTreeSet::new();}
 let admitted=s.knowledge.bases.iter().map(|f|(f.id.as_str(),f)).collect::<BTreeMap<_,_>>();
 s.evidence.original_perceptual_proof_facts().filter(|(root,facts)|facts.iter().any(|f|!f.epistemic.conditional()&&f.sources.as_slice()==[*root]&&admitted.get(f.id.as_str()).is_some_and(|actual|*actual==f))).map(|(root,_)|root.to_owned()).collect()
}
fn examined_inquiry_sources(r:&Value)->BTreeSet<String>{r["actualLastExaminedReviewedInquirySourceRoots"].as_array().into_iter().flatten().chain(r["proofRoots"].as_array().into_iter().flatten()).filter_map(Value::as_str).map(str::to_owned).collect()}
fn new_reviewed_inquiry_sources(r:&Value,active:&BTreeSet<String>)->BTreeSet<String>{let prior=examined_inquiry_sources(r);active.difference(&prior).cloned().collect()}
const PENDING_REVIEWED_INITIATIVE:&str="actualPendingReviewedSourceInquiryInitiative";
fn live_lifecycle_blocked(s:&Interaction,r:&Value)->bool{let Some(id)=r["queryIdentity"].as_str()else{return false;};let Some(source)=r["originalSource"].as_str()else{return false;};super::intent_context::live_intent_lifecycle_blocked(s,"question",id,source,r["actualOriginalQuestionSha256"].as_str())}
fn pending_root_set(v:&Value,field:&str)->BTreeSet<String>{v[field].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn pending_inquiry_dependencies_live(s:&Interaction,roots:&BTreeSet<String>)->bool{
 let revoked=s.evidence.current_scope_revoked_roots();let evidence=s.evidence.roots().collect::<BTreeSet<_>>();let meaning=super::super::meaning_context::roots(s);
 !roots.is_empty()&&roots.iter().all(|root|!revoked.contains(root)&&(root==&s.source||evidence.contains(root.as_str())||meaning.contains(root)))
}
fn clear_pending_reviewed(r:&mut Value)->Result<(),String>{if r.as_object_mut().and_then(|o|o.remove(PENDING_REVIEWED_INITIATIVE)).is_some(){*r=pin(r.clone())?;}Ok(())}
/// Shared dependency scheduling for retained conditions, inquiries and
/// task scopes. A reachable changed relation only requests independent
/// reevaluation; it does not mark any earlier conclusion changed.
pub(super) fn condition_changed_signatures(s:&Interaction)->BTreeSet<(String,usize)>{
 let prior=evidence_roots(&s.revision_receipt);dependency_index::Changes::current(s,&prior).signatures()
}
/// Only a real source change from this ordinary turn can prompt an
/// unsolicited conversational update. The new query uses precisely the
/// same bounded native conjunctive/alternative/count proof mechanism.
pub(super) fn observe(s:&mut Interaction,grant:&Value,budget:u64,cancel:&AtomicBool)->Result<(),String>{
 if !matches!(s.phase.as_str(),"done"|"blocked")||!super::super::meaning_context::contextual_owner_source(s,&s.source)||cancel.load(Ordering::Acquire){return Ok(());}
 let mut records=entries(s);let current_utterance_is_mutation=matches!(s.meaning["act"].as_str(),Some("assert"|"rule"|"source-composed-conditional-declaration"|"role-equivalence-teaching"|"source-owner-lexical-definition"));let prior_roots=evidence_roots(&s.revision_receipt);let owner_changes=if current_utterance_is_mutation{dependency_index::Changes::current(s,&prior_roots)}else{dependency_index::Changes::default()};
 let reviewed=if records.is_empty(){BTreeSet::new()}else{live_reviewed_inquiry_sources(s)};let live_lease=super::super::meaning_context::ephemeral_elysium_context(s).map(str::to_owned);let reviewed_by_record=records.iter().map(|r|if live_lease.as_deref().is_some_and(|lease|r["actualEphemeralElysiumInquiryPacketLease"]==lease)&&r["queryIntentSupersededBy"].is_null(){new_reviewed_inquiry_sources(r,&reviewed)}else{BTreeSet::new()}).collect::<Vec<_>>();
 let all_fresh=reviewed_by_record.iter().flat_map(|roots|roots.iter().cloned()).collect::<BTreeSet<_>>();let mut reviewed_changes=dependency_index::Changes::default();reviewed_changes.extend_reviewed(s,&all_fresh);
 let revision=s.knowledge.revision.clone();let mut agenda=s.discourse[REASSESS].as_object().cloned().unwrap_or_default();let has_pending_reviewed=records.iter().any(|r|r[PENDING_REVIEWED_INITIATIVE].is_object());let rule_scope_pin=if ((current_utterance_is_mutation||!all_fresh.is_empty())&&!records.is_empty())||!agenda.is_empty()||has_pending_reviewed{proof_context_pin(s)?}else{String::new()};
 let current_intent_repair=&s.meaning["actualPragmaticQuestionRevision"]["priorQueryIdentity"];
 // Persist only actual previously affected independent inquiries. A fresh
 // knowledge revision invalidates a native query cursor, not the original
 // question or the fact that its earlier answer needs reassessment.
 agenda.retain(|id,row|records.iter().any(|r|r["queryIdentity"].as_str()==Some(id.as_str())&&!live_lifecycle_blocked(s,r)&&r["queryIntentSupersededBy"].is_null()&&r["queryIdentity"]!=*current_intent_repair&&r["query"]==row["query"]));
 if s.phase=="done"&&(!owner_changes.empty()||!reviewed_changes.empty()){
  let memory=grant["memoryBytes"].as_u64().unwrap_or(0)/8;
  let (owner_selected,owner_receipt)=if owner_changes.empty(){(BTreeSet::new(),Value::Null)}else{dependency_index::select(&records,&owner_changes,memory)};let (reviewed_selected,reviewed_receipt)=if reviewed_changes.empty(){(BTreeSet::new(),Value::Null)}else{dependency_index::select(&records,&reviewed_changes,memory)};
  if !owner_changes.empty(){s.answers["actualConversationalSemanticDependencySelection"]=owner_receipt;}if !reviewed_changes.empty(){s.answers["actualReviewedSourcePurposeDependencySelection"]=json!({"actualReviewedSourceSelection":reviewed_receipt,"actualFreshReviewedSourceRoots":all_fresh,"actualNoPermanentHistoryCeiling":true});}
  let selected=owner_selected.union(&reviewed_selected).copied().collect::<Vec<_>>();
  for index in selected{let r=&records[index];let owner_trigger=owner_selected.contains(&index)&&!owner_changes.empty();let candidate_roots=&reviewed_by_record[index];
   let reviewed_trigger=reviewed_selected.contains(&index)&&!candidate_roots.is_empty()&&(candidate_roots==&all_fresh||{let mut exact=dependency_index::Changes::default();exact.extend_reviewed(s,candidate_roots);!dependency_index::select(std::slice::from_ref(r),&exact,memory).0.is_empty()});if !owner_trigger&&!reviewed_trigger{continue;}
   if live_lifecycle_blocked(s,r)||r["queryIntentSupersededBy"].is_string()||r["queryIdentity"]==*current_intent_repair{continue;}
   if r["originalSource"]==s.source&&absolute_question_span(r).is_none_or(|span|span[1]>s.source_text_origin_offset){continue;}
   let exact_root_dependency=r["meaningRoots"].as_array().into_iter().flatten().chain(r["proofRoots"].as_array().into_iter().flatten()).filter_map(Value::as_str).any(|root|prior_roots.contains(root));if r["lastEvaluatedRevision"]==revision&&r["actualLastEvaluatedSourceRuleScopePin"]==rule_scope_pin&&!exact_root_dependency&&!reviewed_trigger{continue;}let Some(id)=r["queryIdentity"].as_str()else{continue;};
   agenda.entry(id.to_owned()).and_modify(|row|{if row["targetKnowledgeRevision"]!=revision||row["actualTargetSourceRuleScopePin"]!=rule_scope_pin{row["nativeQueryCheckpoint"]=Value::Null;row["targetKnowledgeRevision"]=json!(revision);row["actualTargetSourceRuleScopePin"]=json!(rule_scope_pin);}row["latestActualChangingSource"]=json!(s.source);if owner_trigger{row["actualOwnerMutationTrigger"]=json!(true);}if reviewed_trigger{let mut roots=row["actualReviewedSourceTriggerRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();roots.extend(candidate_roots.iter().cloned());row["actualReviewedSourceTriggerRoots"]=json!(roots);}}).or_insert_with(||json!({"query":r["query"],"originalQuestionSource":r["originalSource"],"originalQuestionMeaningRoots":r["meaningRoots"],"targetKnowledgeRevision":revision,"actualTargetSourceRuleScopePin":rule_scope_pin,"latestActualChangingSource":s.source,"actualOwnerMutationTrigger":owner_trigger,"actualReviewedSourceTriggerRoots":if reviewed_trigger{candidate_roots.clone()}else{BTreeSet::new()},"nativeQueryCheckpoint":Value::Null,"actualReassessmentAttempts":0}));
  }
 }
 let mut reviewed_feedback=vec![];
 let displayed=if has_pending_reviewed{super::super::source_presence_state::reviewed_displayed_initiative_keys(s)}else{BTreeSet::new()};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(0);let proof_reserve=memory/64;let mut receipt_bytes=0u64;
 // A candidate selection is not delivery. Keep its exact original
 // changed-outcome baseline until a real display, withdrawal or semantic
 // supersession. An unchanged proof can be reused; a changed native
 // revision must re-run the same original inquiry before offering it.
 for r in &mut records{
  let pending=r[PENDING_REVIEWED_INITIATIVE].clone();if !pending.is_object(){continue;}if live_lifecycle_blocked(s,r){clear_pending_reviewed(r)?;continue;}
  // Explicit current inquiry revision/replay validates the original record
  // digest later in this observer. Do not repin that record before the
  // native selected revision has consumed its exact prior identity.
  if r["queryIdentity"]==*current_intent_repair||r["queryIdentity"]==s.meaning["actualTypedInquiryReplay"]["actualRetainedInquiryIdentity"]{continue;}
  let Some(id)=r["queryIdentity"].as_str().map(str::to_owned)else{clear_pending_reviewed(r)?;continue;};let Some(key)=pending["actualStableReviewedInquiryInitiativeIdentity"].as_str()else{clear_pending_reviewed(r)?;continue;};
  let trigger_roots=pending_root_set(&pending,"actualReviewedSourceTriggerRoots");let deps=pending_root_set(&pending,"actualPendingOriginalDependencies");
  if displayed.contains(key)||live_lease.as_deref().is_none_or(|lease|pending["actualOriginalInquiryLease"]!=lease)||pending["actualOriginalInquiryIdentity"]!=id||pending["actualOriginalQueryDigest"]!=digest("control.source-purpose-pending-query",&r["query"])?||!r["queryIntentSupersededBy"].is_null()||trigger_roots.is_empty()||!trigger_roots.is_subset(&reviewed)||!pending_inquiry_dependencies_live(s,&deps)||!reassessment::references_live(s,&r["query"]){clear_pending_reviewed(r)?;continue;}
  let cached=&pending["actualExactReplayReceipt"];let same_revision=pending["actualKnowledgeRevision"]==revision&&pending["actualSourceRuleScopePin"]==rule_scope_pin;
  if !agenda.contains_key(&id)&&same_revision&&cached.is_object()&&cached["currentActualQueryProof"].is_object()&&cached["actualStableReviewedInquiryInitiativeIdentity"]==key&&cached["currentAnswerOutcome"]==r["lastOutcome"]{
   let extent=crate::cognition::engineering::resident_bytes(cached)?.saturating_mul(2);
   if receipt_bytes.saturating_add(extent)<=proof_reserve{receipt_bytes=receipt_bytes.saturating_add(extent);let mut reused=cached.clone();reused["currentSource"]=json!(s.source);reused["actualExactUnchangedReviewedInquiryProofReused"]=json!(true);reviewed_feedback.push(reused);continue;}
  }
  if cached.is_object(){r[PENDING_REVIEWED_INITIATIVE]["actualExactReplayReceipt"]=Value::Null;*r=pin(r.clone())?;}
  agenda.entry(id).and_modify(|task|{if task["actualOwnerMutationTrigger"]==false{let mut roots=pending_root_set(task,"actualReviewedSourceTriggerRoots");roots.extend(trigger_roots.iter().cloned());task["actualReviewedSourceTriggerRoots"]=json!(roots);}}).or_insert_with(||json!({"query":r["query"],"originalQuestionSource":r["originalSource"],"originalQuestionMeaningRoots":r["meaningRoots"],"targetKnowledgeRevision":revision,"actualTargetSourceRuleScopePin":rule_scope_pin,"latestActualChangingSource":s.source,"actualOwnerMutationTrigger":false,"actualReviewedSourceTriggerRoots":trigger_roots,"nativeQueryCheckpoint":Value::Null,"actualReassessmentAttempts":0}));
 }
 let mut remaining=budget;let mut feedback=vec![];let mut invalidations=vec![];let mut order=records.iter().enumerate().filter_map(|(i,r)|r["queryIdentity"].as_str().and_then(|id|agenda.get(id).map(|a|(i,a["actualReassessmentAttempts"].as_u64().unwrap_or(0))))).collect::<Vec<_>>();order.sort_by_key(|(i,attempts)|(*attempts,std::cmp::Reverse(*i)));let mut pending=order.len();
 for (i,_) in order{let r=&mut records[i];
  if remaining<17||cancel.load(Ordering::Acquire){break;}
  let Some(id)=r["queryIdentity"].as_str().map(str::to_owned)else{continue;};let Some(mut task)=agenda.get(&id).cloned()else{continue;};
  let reviewed_only=task["actualOwnerMutationTrigger"]==false;let current_trigger_roots=task["actualReviewedSourceTriggerRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|root|reviewed.contains(*root)).map(str::to_owned).collect::<BTreeSet<_>>();
  if reviewed_only&&(current_trigger_roots.is_empty()||live_lease.as_deref().is_none_or(|lease|r["actualEphemeralElysiumInquiryPacketLease"]!=lease)||r["originalSource"].as_str().is_none_or(|source|!turn_synthesis::live_expression_source(s,source))){agenda.remove(&id);continue;}
  let mut task_work=(remaining/pending.max(1)as u64).max(32).min(remaining);pending=pending.saturating_sub(1);task["actualReassessmentAttempts"]=json!(task["actualReassessmentAttempts"].as_u64().unwrap_or(0).saturating_add(1));remaining=remaining.saturating_sub(1);task_work=task_work.saturating_sub(1);s.total_work=s.total_work.saturating_add(1);
  if task["targetKnowledgeRevision"]!=revision||task["actualTargetSourceRuleScopePin"]!=rule_scope_pin{task["targetKnowledgeRevision"]=json!(revision);task["actualTargetSourceRuleScopePin"]=json!(rule_scope_pin);task["nativeQueryCheckpoint"]=Value::Null;}
  let Some(queries)=read_atoms(r)else{agenda.remove(&id);continue;};
  if !reassessment::references_live(s,&r["query"]){
   // The old answer may have been correct for the old referent. A
   // source correction can remove the basis of that interpretation;
   // do not replay the stale atom as though it were the same question.
   if !reviewed_only&&r["actualOriginalReferenceInterpretationInvalidation"].is_null(){
    let prior=r["lastOutcome"].clone();let note=match s.language.as_str(){"fr"=>"La correction affecte aussi le référent d’une question précédente. Je dois en réexaminer le sens avant de confirmer la réponse.","de"=>"Die Berichtigung betrifft auch den Bezug einer früheren Frage. Deren Bedeutung muss vor einer neuen Antwort geklärt werden.","ja"=>"訂正は以前の質問の指示対象にも関係しています。回答を確定する前にその意味を再確認する必要があります。",_=>"This correction also affects what an earlier question referred to. I need to re-establish that interpretation before confirming its answer."};
    let text=format!("{note} ({})",r["originalText"].as_str().unwrap_or(""));let invalidation=json!({"actualOriginalQuestionIdentity":id,"originalQuestionSource":r["originalSource"],"actualOriginalQuestionAbsoluteSpan":r["actualAbsoluteOriginalSourceSpan"],"actualHistoricalOriginalOutcome":prior,"actualOriginalReferenceDependencies":r["query"]["actualOriginalReferenceMeaningDependencies"],"actualOriginalTypedReferenceDependencies":r["query"]["actualOriginalTypedReferenceMeaningDependencies"],"actualChangingSource":task["latestActualChangingSource"],"actualOriginalInterpretationNoLongerRevalidated":true,"actualNewMeaningNotInvented":true,"currentKnowledgeRevision":revision,"worldFactsAsserted":false});
    s.responses.push(json!({"text":text,"basis":"source-correction-invalidated-earlier-reference-meaning"}));invalidations.push(invalidation.clone());r["actualOriginalReferenceInterpretationInvalidation"]=invalidation;r["lastOutcome"]=Value::Null;r["lastEvaluatedRevision"]=Value::Null;*r=pin(r.clone())?;
   }clear_pending_reviewed(r)?;agenda.remove(&id);continue;
  }
  if r["query"]["act"]!="source-composed-scope-query"&&!composed_scope::flat_declared_query_relevant(s,&r["query"])&&!s.knowledge.query_complete(&queries){let result=s.knowledge.advance_native(task_work,grant["memoryBytes"].as_u64().unwrap_or(0),&queries,cancel);match result{Ok(receipt)=>{let used=receipt["progress"]["workThisGrant"].as_u64().unwrap_or(0);remaining=remaining.saturating_sub(used);task_work=task_work.saturating_sub(used);s.total_work=s.total_work.saturating_add(used);if receipt["complete"]!=true||!s.knowledge.query_complete(&queries){task["actualDeferredReason"]=json!({"kind":"exact-current-purpose-dependencies-pending","actualNativeDemandProgress":receipt["progress"],"actualOriginalQueryPreserved":true});agenda.insert(id,task);continue;}},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{task["actualDeferredReason"]=json!(e);agenda.insert(id,task);continue;},Err(e)=>return Err(e)}}
  let original_time:Option<i64>=decode(&r["originalTime"],"retained original conversational question time")?;
  if task_work<16{task["actualDeferredReason"]=json!({"kind":"fair-purpose-work-renewal","actualOriginalQueryPreserved":true});agenda.insert(id,task);continue;}let local=json!({"work":task_work,"memoryBytes":grant["memoryBytes"].as_u64().unwrap_or(0)});let checkpoint=task.get("nativeQueryCheckpoint").filter(|v|!v.is_null());
  let exclusion=r["query"].get("excludedBinding").filter(|v|!v.is_null());
  let before_replay_work=s.total_work;let result=if r["query"]["act"]=="source-composed-scope-query"{match composed_scope::reassess_retained_scope(s,r,checkpoint,&local,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{task["actualDeferredReason"]=json!(e);agenda.insert(id,task);continue;},Err(e)=>return Err(e)}}else if r["query"]["act"]=="source-typed-role-query"{match super::super::open_dialogue::reassess_typed_source_query(s,r,checkpoint,&local,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{task["actualDeferredReason"]=json!(e);agenda.insert(id,task);continue;},Err(e)=>return Err(e)}}else if r["query"]["act"]=="scoped-quantified-query"{
   let contextual=checkpoint.is_some_and(|p|p["schema"]=="asterion.control.ordinary-native-contextual-quantifiers/1")||checkpoint.is_none()&&(composed_scope::quantified_role_context_relevant(s,&r["query"]["readings"])||s.meaning["act"]=="source-composed-conditional-declaration");
   let evaluated=if contextual{let current=s.time;s.time=original_time;let r=composed_scope::evaluate_contextual_quantifier_readings(s,&r["query"]["readings"],checkpoint,&local,cancel);s.time=current;r}else{super::super::open_dialogue::evaluate_quantified_scopes(&s.knowledge,&r["query"]["readings"],original_time,checkpoint,&local,cancel)};
   match evaluated{
    Ok(mut v)=>{let checkpoint=v.as_object_mut().and_then(|m|m.remove("checkpoint")).unwrap_or_default();json!({"complete":v["complete"],"progress":v["progress"],"answer":v,"checkpoint":checkpoint})},Err(e)if e.starts_with("E_RESOURCE")=>{task["actualDeferredReason"]=json!(e);agenda.insert(id,task);continue;},Err(e)=>return Err(e)}
  }else if composed_scope::flat_declared_query_relevant(s,&r["query"]){
   let current=s.time;s.time=original_time;let evaluated=composed_scope::evaluate_flat_declared_query(s,&r["query"],checkpoint,&local,cancel);s.time=current;
   match evaluated{Ok(Some(v))=>v,Ok(None)=>{task["actualDeferredReason"]=json!("retained source condition unavailable");agenda.insert(id,task);continue;},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{task["actualDeferredReason"]=json!(e);agenda.insert(id,task);continue;},Err(e)=>return Err(e)}
  }else{let Some(p)=r["query"]["act"].as_str().and_then(projection)else{agenda.remove(&id);continue;};match query::execute(&s.knowledge,&queries,original_time,checkpoint,&local,p,exclusion,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{task["actualDeferredReason"]=json!(e);agenda.insert(id,task);continue;},Err(e)=>return Err(e)}};
  let used=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);remaining=remaining.saturating_sub(used);let already=s.total_work.saturating_sub(before_replay_work);experience(s,"language.revisit-conversational-purpose",used.saturating_sub(already),None,Value::Null);
  if result["complete"]!=true{
   let size=crate::cognition::workspace::serialized_extent(s)?.saturating_add(crate::cognition::workspace::serialized_extent(&result["checkpoint"])?).saturating_mul(8);
   if size<=grant["memoryBytes"].as_u64().unwrap_or(0){task["nativeQueryCheckpoint"]=result["checkpoint"].clone();task["actualDeferredReason"]=result["blocker"].clone();}else{task["actualDeferredReason"]=json!({"kind":"memory","minimumMemoryBytes":size});}
   agenda.insert(id,task);continue;
  }
  let Some(now)=outcome(&result["answer"])else{task["actualDeferredReason"]=json!("fully qualified canonical inquiry answer unavailable");agenda.insert(id,task);continue;};let pending=r[PENDING_REVIEWED_INITIATIVE].clone();let before=if reviewed_only&&pending.is_object(){pending["actualOriginalPriorAnswerOutcome"].clone()}else{r["lastOutcome"].clone()};let prior_proof_roots=if reviewed_only&&pending.is_object(){pending_root_set(&pending,"actualPriorAnswerProofRoots")}else{pending_root_set(r,"proofRoots")};let mut roots=evidence_roots(&result["answer"]);
  if r["query"]["act"]=="scoped-quantified-query"{let actual=s.knowledge.bases.iter().flat_map(|f|f.sources.iter()).chain(s.knowledge.rules.iter().flat_map(|r|r.sources.iter())).cloned().collect::<BTreeSet<_>>();roots.retain(|id|actual.contains(id)||result["answer"]["actualContextualQuantifierReadingProofs"].is_array()&&super::super::meaning_context::contextual_owner_source(s,id));}
  let independently_relevant_reviewed=roots.intersection(&current_trigger_roots).cloned().collect::<BTreeSet<_>>();
  // An optional observed-source initiative requires a genuinely new exact
  // source in the completed current proof, not merely a candidate signature.
  if before!=now&&(!reviewed_only||!independently_relevant_reviewed.is_empty())&&s.answers["conversationalEvidenceFeedback"]["priorQuerySource"]!=r["originalSource"]{
   let (response,realized)=if r["query"]["act"]=="source-composed-scope-query"{let content=result["response"].as_str().unwrap_or("");let lead=match s.language.as_str(){"fr"=>"Cela change aussi la réponse à votre question composée précédente :","de"=>"Das ändert auch die Antwort auf Ihre frühere zusammengesetzte Frage:","ja"=>"以前の複合的な質問への答えも変わります：",_=>"That also changes the answer to your earlier compound question:"};(format!("{lead} {content}"),json!({"actualCurrentComposedScopeProof":result["actualOriginalComposedScopeReassessed"],"actualOriginalScopeNotFlattened":true,"actualCurrentProjectedAnswer":content,"actualResponseLanguage":s.language}))}else if r["query"]["act"]=="source-typed-role-query"{let content=result["response"].as_str().unwrap_or("");let lead=match s.language.as_str(){"fr"=>"Cela change aussi la réponse à votre question précédente :", "de"=>"Das ändert auch die Antwort auf Ihre frühere Frage:", "ja"=>"以前の質問に対する答えも変わります。",_=>"That also changes the answer to your earlier question:"};(format!("{lead} {content}"),json!({"actualCurrentTypedScopeProof":result["actualOriginalTypedScopeReassessed"],"actualPriorOutcomeNotReplayed":true,"actualCurrentProjectedAnswer":content,"actualResponseLanguage":s.language}))}else if r["query"]["act"]=="scoped-quantified-query"{let content=quantified_reassessment_surface(&result["answer"],&s.language).unwrap_or_else(||feedback_text(s,r,&before,&now));let lead=match s.language.as_str(){"fr"=>"Cela modifie également votre question quantifiée précédente :","de"=>"Das ändert auch die Antwort auf Ihre frühere quantifizierte Frage:","ja"=>"以前の量化された質問にも影響します：",_=>"That also changes the answer to your earlier quantified question:"};(format!("{lead} {content}"),json!({"actualCurrentQuantifiedScopeProof":true,"actualOriginalScopeNotFlattened":true,"actualCurrentProjectedAnswer":content,"actualResponseLanguage":s.language}))}else if r["query"]["exactNativeQueryScopeVerified"]==true{corrected_question_response(s,r["originalText"].as_str().unwrap_or(""),&r["query"],&before,&result["answer"],&s.language,&local,cancel)?}else{(feedback_text(s,r,&before,&now),Value::Null)};
   let mut update=json!({"schema":"asterion.control.conversational-purpose-reassessment/1","originalQuestionSource":r["originalSource"],"originalQuestionIdentity":r["queryIdentity"],"actualOriginalQuestionAbsoluteSpan":r["actualAbsoluteOriginalSourceSpan"],"originalQuestionText":r["originalText"],"originalQuery":r["query"],"priorAnswerOutcome":before,"currentAnswerOutcome":now,"currentActualQueryProof":result["answer"],"actualSemanticResponsePlan":realized,"originalTime":original_time,"currentSource":s.source,"actualKnowledgeChangingSource":task["latestActualChangingSource"],"currentKnowledgeRevision":revision,"actualCurrentSourceRuleScopePin":rule_scope_pin,"sourceRoots":roots,"independentNativeQueryReplayed":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
   let extent=crate::cognition::workspace::serialized_extent(s)?.saturating_add(crate::cognition::workspace::serialized_extent(&update)?).saturating_mul(8);
   if extent>grant["memoryBytes"].as_u64().unwrap_or(0){update["actualCurrentQueryProofDigest"]=json!(digest("control.source-purpose-reassessment-proof",&result["answer"])?);update["currentActualQueryProof"]=Value::Null;update["actualProofBodyNotRetainedDueToMemory"]=json!(true);}
   if reviewed_only{
    let source=r["originalSource"].as_str().unwrap_or("");let key=super::super::source_presence_state::reviewed_inquiry_initiative_key(source,&id,&now,&independently_relevant_reviewed);
    update["actualStableReviewedInquiryInitiativeIdentity"]=json!(key);update["actualReviewedSourceTriggeredInquiryInitiative"]=json!(true);update["actualReviewedSourceTriggerRoots"]=json!(independently_relevant_reviewed);update["actualOriginalInquiryDigest"]=r["digest"].clone();update["actualOriginalInquiryMeaningRoots"]=r["meaningRoots"].clone();update["actualOriginalInquiryLease"]=json!(live_lease);update["actualGroundedPresentationText"]=json!(response);update["actualOriginalInitiativeFormationSource"]=json!(s.source);
    let mut dependencies=roots.clone();dependencies.extend(prior_proof_roots.iter().cloned());dependencies.extend(pending_root_set(r,"meaningRoots"));
    if !displayed.contains(&key)&&pending_inquiry_dependencies_live(s,&dependencies){
     let extent=crate::cognition::engineering::resident_bytes(&update)?.saturating_mul(2);let retain_cache=update["currentActualQueryProof"].is_object()&&receipt_bytes.saturating_add(extent)<=proof_reserve&&crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8).saturating_add(extent.saturating_mul(4))<=memory;let cache=if retain_cache{receipt_bytes=receipt_bytes.saturating_add(extent);update.clone()}else{Value::Null};
     let pending_record=json!({"actualStableReviewedInquiryInitiativeIdentity":key,"actualOriginalInquiryIdentity":id,"actualOriginalQueryDigest":digest("control.source-purpose-pending-query",&r["query"])?,"actualOriginalInquiryLease":live_lease,"actualReviewedSourceTriggerRoots":independently_relevant_reviewed,"actualPriorAnswerProofRoots":prior_proof_roots,"actualPendingOriginalDependencies":dependencies,"actualOriginalPriorAnswerOutcome":before,"actualKnowledgeRevision":revision,"actualSourceRuleScopePin":rule_scope_pin,"actualExactReplayReceipt":cache,"actualOptionalNotDisplayedOrApproved":true,"externalEffectsAuthorized":false});
     let pending_extent=crate::cognition::engineering::resident_bytes(&pending_record)?.saturating_mul(2);
     if crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8).saturating_add(pending_extent.saturating_mul(4))<=memory{r[PENDING_REVIEWED_INITIATIVE]=pending_record;}else{r.as_object_mut().map(|o|o.remove(PENDING_REVIEWED_INITIATIVE));update["actualPendingInitiativeRetentionDeferredByMemory"]=json!(true);}
     if update["currentActualQueryProof"].is_object(){reviewed_feedback.push(update);}
    }else{r.as_object_mut().map(|o|o.remove(PENDING_REVIEWED_INITIATIVE));}
   }
   else{s.responses.push(json!({"text":response,"basis":"grounded-conversation-purpose-reassessment"}));feedback.push(update);}
  }
  if !reviewed_only||before==now||independently_relevant_reviewed.is_empty()||s.answers["conversationalEvidenceFeedback"]["priorQuerySource"]==r["originalSource"]{r.as_object_mut().map(|o|o.remove(PENDING_REVIEWED_INITIATIVE));}
  if !current_trigger_roots.is_empty(){let mut examined=examined_inquiry_sources(r);examined.extend(current_trigger_roots);examined.retain(|root|reviewed.contains(root));r["actualLastExaminedReviewedInquirySourceRoots"]=json!(examined);}
  r["lastOutcome"]=now;r["proofRoots"]=json!(roots);r["lastEvaluatedRevision"]=json!(revision);r["actualLastEvaluatedSourceRuleScopePin"]=json!(rule_scope_pin);r.as_object_mut().map(|m|m.remove("actualOriginalReferenceInterpretationInvalidation"));*r=pin(r.clone())?;agenda.remove(&id);
 }
 if s.phase=="done"&&s.meaning["actualTypedInquiryReplay"].is_object(){let replay=&s.meaning["actualTypedInquiryReplay"];if let Some(id)=replay["actualRetainedInquiryIdentity"].as_str(){if let Some(r)=records.iter_mut().find(|r|r["queryIdentity"]==id&&r["digest"]==replay["actualOriginalInquiryDigest"]&&r["originalSource"]==replay["actualOriginalSource"]){if let Some(now)=outcome(&s.answers){r["lastOutcome"]=now;r["proofRoots"]=json!(evidence_roots(&s.answers));r["lastEvaluatedRevision"]=json!(revision);r.as_object_mut().map(|o|o.remove(PENDING_REVIEWED_INITIATIVE));*r=pin(r.clone())?;agenda.remove(id);}}}}
 if !reviewed_feedback.is_empty(){s.answers["actualReviewedSourcePurposeInitiatives"]=json!(reviewed_feedback);}if !feedback.is_empty(){s.answers["conversationPurposeUpdates"]=json!(feedback);}if !invalidations.is_empty(){s.answers["actualConversationInterpretationInvalidations"]=json!(invalidations);}
 if agenda.is_empty(){s.discourse.as_object_mut().map(|d|d.remove(REASSESS));}else{s.answers["actualConversationalPurposeReassessmentPending"]=json!({"actualIncompleteIndependentPurposeCount":agenda.len(),"exactNativeQueryProgressRetained":true,"worldFactsChanged":false});s.discourse[REASSESS]=Value::Object(agenda);}
 for r in capture_compound(s)?{if !s.discourse.is_object(){s.discourse=json!({});}admit_purpose(s,&mut records,r,grant)?;}
 if let Some(r)=capture(s)?{if !s.discourse.is_object(){s.discourse=json!({});}let admitted=admit_purpose(s,&mut records,r.clone(),grant)?;
  if let Some(id)=admitted.as_ref().filter(|_|r["actualOriginalQuestionReopenedByExactOwnerSourceChoice"]==true){for prior in &mut records{if prior["queryIdentity"]!=*id&&prior["originalSource"]==r["originalSource"]&&prior["originalTime"]==r["originalTime"]&&absolute_question_span(prior)==absolute_question_span(&r)&&prior["queryIntentSupersededBy"].is_null(){prior["queryIntentSupersededBy"]=json!(s.source);prior["actualReplacementInquiryIdentity"]=json!(id);prior["actualOriginalLexicalScopeCorrectionSupersededPriorInterpretation"]=json!(true);prior.as_object_mut().map(|o|o.remove(PENDING_REVIEWED_INITIATIVE));*prior=pin(prior.clone())?;}}}
  let revision=&s.meaning["actualPragmaticQuestionRevision"];
  if let Some(admitted)=admitted.filter(|_|revision["worldFactsAsserted"]==false&&revision["actualPriorInquiryIntentRevised"]==true){
   for prior in &mut records{if prior["queryIdentity"]==revision["priorQueryIdentity"]&&prior["originalSource"]==revision["priorQuestionSource"]&&prior["digest"]==revision["priorQuestionDigest"]{prior["queryIntentSupersededBy"]=json!(s.source);prior["actualReplacementInquiryIdentity"]=json!(admitted);prior.as_object_mut().map(|o|o.remove(PENDING_REVIEWED_INITIATIVE));*prior=pin(prior.clone())?;}}
  }
 }
 write(s,&records);Ok(())
}
pub(super) fn carry(s:&Interaction,d:&mut Value){let r=entries(s);if !d.is_object(){if r.is_empty(){return;}*d=json!({});}if r.is_empty(){if let Some(row)=d.as_object_mut(){row.remove(FIELD);row.remove("sourceDialoguePurposeGraph");if s.source.starts_with("transient:"){for key in [FOCUS,EXPLAIN_SELECTION,REASSESS,LAST_TURN]{row.remove(key);}}}}else{d["sourceDialoguePurposeGraph"]=json!({"purposes":r.iter().map(|v|&v["queryIdentity"]).collect::<Vec<_>>(),"actualSharedMeaningFactors":neighbor_factors(&r),"relations":[],"actualRelationsRepresentedByFactors":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});d[FIELD]=json!(r);if r.iter().any(|v|v["queryIdentity"]==s.discourse[FOCUS]){d[FOCUS]=s.discourse[FOCUS].clone();}if valid_selection(s,&r){d[EXPLAIN_SELECTION]=s.discourse[EXPLAIN_SELECTION].clone();}if let Some(row)=s.discourse.get(REASSESS){d[REASSESS]=row.clone();}if matches!(s.phase.as_str(),"done"|"blocked")&&super::super::meaning_context::contextual_owner_source(s,&s.source){d[LAST_TURN]=json!(s.source);}}}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut roots=BTreeSet::new();for r in entries(s){roots.extend(pending_root_set(&r[PENDING_REVIEWED_INITIATIVE],"actualPendingOriginalDependencies"));roots.extend(r["meaningRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));roots.extend(r["proofRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));if let Some(source)=r["actualOriginalReferenceInterpretationInvalidation"]["actualChangingSource"].as_str().filter(|v|super::super::meaning_context::contextual_owner_source(s,v)){roots.insert(source.into());}}if let Some(source)=s.discourse[EXPLAIN_SELECTION]["source"].as_str().filter(|v|super::super::meaning_context::contextual_owner_source(s,v)){roots.insert(source.to_owned());}roots}
/// Revoking an earlier answer's proof never retains the withdrawn answer,
/// even if the original independently authored question remains legitimate.
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>,rules_removed:bool)->Value{
 let mut out=vec![];for mut r in entries(s){let mut meaning=r["meaningRoots"].as_array().into_iter().flatten().filter_map(Value::as_str);if meaning.any(|id|removed.contains(id)){continue;}if r["queryIntentSupersededBy"].as_str().is_some_and(|id|removed.contains(id)){r.as_object_mut().map(|o|{o.remove("queryIntentSupersededBy");o.remove("actualReplacementInquiryIdentity");});}let revoked=r["proofRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|id|removed.contains(id));
  if rules_removed||!super::super::source_presence_state::value_disjoint(&r[PENDING_REVIEWED_INITIATIVE],removed){r.as_object_mut().map(|o|o.remove(PENDING_REVIEWED_INITIATIVE));}
  if let Some(values)=r["actualLastExaminedReviewedInquirySourceRoots"].as_array_mut(){values.retain(|v|v.as_str().is_some_and(|r|!removed.contains(r)));}
  if revoked||rules_removed||r["actualOriginalReferenceInterpretationInvalidation"]["actualChangingSource"].as_str().is_some_and(|id|removed.contains(id)){r["lastOutcome"]=Value::Null;r["proofRoots"]=json!([]);r["lastEvaluatedRevision"]=Value::Null;r.as_object_mut().map(|m|m.remove("actualOriginalReferenceInterpretationInvalidation"));}if let Ok(record)=pin(r){out.push(record);}
 }json!(out)
}

/// A question is a semantic object, not the set of example witnesses that
/// happened to answer it. The follow-up can select its original object even
/// when an intervening topic replaced the ordinary entity focus.
fn comparable(text:&str)->String{
 text.split_whitespace().map(|w|w.trim_matches(|c:char|!c.is_alphanumeric()).to_lowercase()).filter(|w|!w.is_empty()).collect::<Vec<_>>().join(" ")
}
fn valid_selection(s:&Interaction,records:&[Value])->bool{
 let selection=&s.discourse[EXPLAIN_SELECTION];
 owner(s,&selection["source"])&&purpose_scope_current(s,selection)&&selection["ids"].as_array().is_some_and(|ids|{
  ids.len()>=2&&ids.iter().all(|id|records.iter().any(|r|&r["queryIdentity"]==id))
 })
}
fn choose(s:&mut Interaction,r:&Value)->Result<(),String>{
 if !reassessment::references_live(s,&r["query"]){let text=match s.language.as_str(){"fr"=>"Le référent de cette ancienne question reste à préciser.","de"=>"Der Bezug dieser früheren Frage muss noch geklärt werden.","ja"=>"以前の質問の指示対象を確認する必要があります。",_=>"I need to re-establish what that earlier question referred to."};s.responses.push(json!({"text":text,"state":"clarification"}));reject(s,"original-inquiry-reference-revalidation-required",json!({"actualOriginalQuestionIdentity":r["queryIdentity"],"actualOriginalQuestion":r["originalText"],"actualMeaningNotInvented":true}));return Ok(());}
 if r["query"]["act"]=="source-composed-scope-query"{let witness=json!({"actualOriginalPurposeSelected":r["queryIdentity"],"actualCurrentOwnerSource":s.source});if !composed_scope::resume_retained_scope(s,r,"en",&witness)?{return Err("E_SCOPE: retained original composite inquiry unavailable".into());}s.discourse[FOCUS]=r["queryIdentity"].clone();s.discourse.as_object_mut().map(|o|o.remove(EXPLAIN_SELECTION));return Ok(());}

 if r["query"]["act"]=="source-typed-role-query"{let witness=json!({"actualOriginalPurposeSelected":r["queryIdentity"],"actualCurrentOwnerSource":s.source});if !super::super::open_dialogue::resume_typed_source_query(s,r,"en",true,&witness)?{return Err("E_SCOPE: retained typed purpose proof replay unavailable".into());}s.discourse[FOCUS]=r["queryIdentity"].clone();s.discourse.as_object_mut().map(|o|o.remove(EXPLAIN_SELECTION));return Ok(());}
 let mut meaning=r["query"].clone();
 if meaning["act"]=="scoped-quantified-query"{meaning.as_object_mut().map(|m|m.remove("atoms"));}
 if meaning["excludedBinding"].is_null(){meaning.as_object_mut().unwrap().remove("excludedBinding");}
 meaning["explain"]=json!(true);meaning["composition"]=json!("relational-discourse/1");
 meaning["purposeExplanation"]=json!({"queryIdentity":r["queryIdentity"],"originalSource":r["originalSource"],"originalText":r["originalText"],"originalTime":r["originalTime"],"previousOutcome":r["lastOutcome"],"previousKnowledgeRevision":r["lastEvaluatedRevision"],"meaningRoots":r["meaningRoots"],"originalQueryPreserved":true,"readOnly":true});
 s.discourse[FOCUS]=r["queryIdentity"].clone();s.discourse.as_object_mut().map(|o|o.remove(EXPLAIN_SELECTION));
 s.interpretations=json!([{"meaning":meaning,"utteranceSource":s.source,"priorSource":r["originalSource"],"independentComposition":"source-purpose-replay/1"}]);
 s.meaning=meaning;s.language="en".into();s.phase="reason".into();s.blocker=Value::Null;
 experience(s,"language.explanation-purpose-selection",1,Some(true),Value::Null);Ok(())
}
fn select_or_ask(s:&mut Interaction,records:&[Value])->Result<bool,String>{
 if records.is_empty(){return Ok(false);}
 if records.len()==1{choose(s,&records[0])?;return Ok(true);}
 let questions=records.iter().enumerate().map(|(i,r)|format!("{}. {}",i+1,r["originalText"].as_str().unwrap_or_default())).collect::<Vec<_>>();
 let mut pending=json!({"source":s.source,"ids":records.iter().map(|r|&r["queryIdentity"]).collect::<Vec<_>>()});if let Some(lease)=super::super::meaning_context::ephemeral_elysium_context(s){pending["actualEphemeralElysiumInquiryPacketLease"]=json!(lease);pending["actualEphemeralElysiumInquiryOnly"]=json!(true);}s.discourse[EXPLAIN_SELECTION]=pending;
 s.responses.push(json!({"text":format!("Which earlier question would you like me to explain?\n{}",questions.join("\n")),"state":"clarification"}));
 reject(s,"explanation-purpose-selection",json!({"options":records.iter().map(|r|&r["originalText"]).collect::<Vec<_>>(),"originalQueryPreserved":true}));Ok(true)
}
pub(super) fn explanation_first(s:&mut Interaction)->Result<bool,String>{
 if !matches!(s.language.as_str(),"en"|"auto"){return Ok(false);}
 let text=comparable(&s.text);let records=entries(s).into_iter().filter(|r|r["originalTime"]==json!(s.time)).collect::<Vec<_>>();
 if records.is_empty(){return Ok(false);}
 if valid_selection(s,&records){
  let ids=s.discourse[EXPLAIN_SELECTION]["ids"].as_array().unwrap().clone();
  let options=ids.iter().filter_map(|id|records.iter().find(|r|&r["queryIdentity"]==id).cloned()).collect::<Vec<_>>();
  let ordinal=text.strip_prefix("option ").unwrap_or(&text).parse::<usize>().ok().and_then(|n|n.checked_sub(1)).or_else(||match text.as_str(){"the first one"|"first"=>Some(0),"the second one"|"second"=>Some(1),"the third one"|"third"=>Some(2),_=>None});
  if super::super::meaning_context::ephemeral_elysium_context(s).is_none(){if let Some(record)=ordinal.and_then(|i|options.get(i)){choose(s,record)?;return Ok(true);}}
  let matching=options.into_iter().filter(|r|comparable(r["originalText"].as_str().unwrap_or_default())==text).collect::<Vec<_>>();
  if !matching.is_empty(){return select_or_ask(s,&matching);}
 }
 // Explicit mention of the original question can recall its scope without
 // requiring the older facts or answer witnesses to still be true.
 let reference=["explain your answer to ","explain the answer to ","explain why you answered ","explain the earlier question ","explain ","why did you answer ","why did you say "].iter().find_map(|p|text.strip_prefix(p));
 if let Some(reference)=reference{
  let candidates=records.iter().filter(|r|comparable(r["originalText"].as_str().unwrap_or_default())==reference).cloned().collect::<Vec<_>>();
  if !candidates.is_empty(){return select_or_ask(s,&candidates);}
 }
 let earlier=matches!(text.as_str(),"explain your earlier answer"|"explain your previous answer"|"explain the earlier answer"|"explain the previous answer"|"explain the earlier question"|"why did you answer that earlier"|"why did you say that earlier");
 if earlier{return select_or_ask(s,&records);}
 let bare=matches!(text.as_str(),"why"|"why is that"|"how do you know"|"how do you know that"|"explain that"|"explain your answer");
 if !bare||s.discourse["lastConditionalQuery"].is_object(){return Ok(false);}
 let direct=records.iter().filter(|r|r["originalSource"]==s.discourse[LAST_TURN]||r["originalSource"]==s.discourse["source"]&&s.discourse[LAST_TURN].is_null()||r["queryIdentity"]==s.discourse[FOCUS]&&s.discourse["meaning"]["purposeExplanation"]["queryIdentity"]==r["queryIdentity"]).cloned().collect::<Vec<_>>();
 if !direct.is_empty(){return select_or_ask(s,&direct);}

 Ok(false)
}
/// The current scoped result remains independent of the old answer. The
/// summary explains the operation, records changed evidence, and explicitly
/// distinguishes a proof of an entire conjunction from partial support.
pub(super) fn explanation_summary(s:&Interaction)->Option<String>{
 let context=&s.meaning["purposeExplanation"];if !context.is_object(){return None;}
 let original=context["originalText"].as_str()?;let current=outcome(&s.answers)?;
 let mut text=format!("For your earlier question, “{original}”:");
 let previous=&context["previousOutcome"];
 if previous.is_object()&&previous!=&current{text.push_str(" The evidence has changed since my last retained evaluation.");}
 match s.meaning["act"].as_str(){
  Some("count-query")=>{
   if let Some(count)=current["aggregate"]["count"].as_u64(){text.push_str(&format!(" I found {count} distinct verified matches. Repeated proofs of a match are counted only once; this is not a claim that no other matches exist."));}
   else{text.push_str(" The current evidence does not establish a verified count.");}
  },
  Some("alternative-query")=>{let supported=s.answers["alternativesSupported"].as_u64().unwrap_or(0);let refuted=s.answers["alternativesRefuted"].as_u64().unwrap_or(0);let total=s.answers["alternatives"].as_array().map(Vec::len).unwrap_or(0);
   text.push_str(&format!(" Of {total} alternatives, {supported} are supported and {refuted} explicitly refuted. Unsupported alternatives are not necessarily false."));}
  _=>{
   match current["status"].as_str(){Some("supported")=>{let n=current["supportedBindings"].as_array().map(Vec::len).unwrap_or(0);text.push_str(if n>1{" These conclusions satisfy the original conditions together, with the same bindings in each match."}else{" The evidence satisfies the original conditions together."});},Some("refuted")=>text.push_str(" Explicit contrary evidence prevents the original conclusion."),Some("inconsistent")=>text.push_str(" The evidence conflicts; I cannot establish a consistent conclusion."),_=>text.push_str(" The current evidence does not establish the whole conclusion. Individual matching premises do not show that they hold together.")};
  }
 }
 if !s.meaning["excludedBinding"].is_null(){text.push_str(" The original exclusions still apply.");}
 Some(text)
}

/// Re-enter the actual original native question from the shared thought
/// context, preserving projection, exclusions, original temporal scope and
/// original evidence identity rather than inventing a new query.
pub(super) fn resume_identity(s:&mut Interaction,identity:&str,explain:bool,requested_language:&str,source_witness:&Value)->Result<bool,String>{
 let Some(r)=entries(s).into_iter().find(|r|r["queryIdentity"]==identity)else{return Ok(false);};if !reassessment::references_live(s,&r["query"]){return Ok(false);}
 if r["query"]["act"]=="source-composed-scope-query"{if !composed_scope::resume_retained_scope(s,&r,requested_language,source_witness)?{return Ok(false);}s.discourse[FOCUS]=r["queryIdentity"].clone();s.discourse.as_object_mut().map(|o|o.remove(EXPLAIN_SELECTION));return Ok(true);}
 let time:Option<i64>=decode(&r["originalTime"],"retained original query time")?;s.time=time;
 if r["query"]["act"]=="source-typed-role-query"{if !super::super::open_dialogue::resume_typed_source_query(s,&r,requested_language,explain,source_witness)?{return Ok(false);}s.discourse[FOCUS]=r["queryIdentity"].clone();s.discourse.as_object_mut().map(|o|o.remove(EXPLAIN_SELECTION));s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"retainedOriginalQuestionSource":r["originalSource"],"actualOriginalTypedScopeReplayed":true}]);return Ok(true);}
 if explain{
  choose(s,&r)?;s.language=requested_language.to_owned();s.meaning["requestedResponseLanguage"]=json!(requested_language);
 }else{
  let mut meaning=r["query"].clone();if meaning["act"]=="scoped-quantified-query"{meaning.as_object_mut().map(|m|m.remove("atoms"));}
  if meaning["excludedBinding"].is_null(){meaning.as_object_mut().map(|m|m.remove("excludedBinding"));}
  meaning["sharedIntentReplay"]=json!({"queryIdentity":identity,"originalSource":r["originalSource"],"originalText":r["originalText"],"originalTime":r["originalTime"],"meaningRoots":r["meaningRoots"],"previousOutcome":r["lastOutcome"],"originalQueryPreserved":true});
  s.meaning=meaning;s.language=r["originalLanguage"].as_str().filter(|v|*v!="auto").unwrap_or(requested_language).to_owned();s.phase="interpret".into();s.pending=None;s.blocker=Value::Null;
 }
 s.meaning["selectedIntentIdentity"]=json!(identity);s.meaning["contextualResumeWitness"]=source_witness.clone();s.meaning["requestedResponseLanguage"]=json!(requested_language);
 s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"retainedOriginalQuestionSource":r["originalSource"],"sourceMeaningReplayed":true}]);Ok(true)
}
/// Read an exact original semantic question for an isolated hypothetical
/// follow-up. No stored outcome or assumption is promoted to a new fact.
/// Verify the original and revised inquiry occurrences against the
/// authenticated retained purpose records, not the subsequently spoken
/// answers or a shared predicate name. Reconstruct the prior record pin
/// before the explicit supersession was added.
pub(super) fn same_turn_inquiry_revision(s:&Interaction,old:&Value,new:&Value)->Result<Option<Value>,String>{
 let r=&new["meaning"]["actualPragmaticQuestionRevision"];if r["actualPriorInquiryIntentRevised"]!=true||r["worldFactsAsserted"]!=false||r["priorQuestionSource"]!=s.source||r["actualOriginalOwnerRepairSource"]!=s.source||r["actualQuestionProjectionPreserved"]!=true||r["actualAllUnchangedOriginalArgumentRolesPreserved"]!=true{return Ok(None);}
 let Some(id)=r["priorQueryIdentity"].as_str()else{return Ok(None);};let Some(prior)=query_identity(s,id)else{return Ok(None);};if prior["queryIntentSupersededBy"]!=s.source||prior["query"]!=r["priorOriginalNativeQuery"]||prior["originalText"]!=old["originalText"]{return Ok(None);}
 let mut before=prior.clone();if let Some(row)=before.as_object_mut(){row.remove("queryIntentSupersededBy");row.remove("actualReplacementInquiryIdentity");}if seal(&before)?!=r["priorQuestionDigest"].as_str().unwrap_or(""){return Ok(None);}
 let span=|row:&Value|->Option<[u64;2]>{Some([s.source_text_origin_offset.checked_add(row["sourceSpan"][0].as_u64()?)?,s.source_text_origin_offset.checked_add(row["sourceSpan"][1].as_u64()?)?])};if absolute_question_span(&prior)!=span(old){return Ok(None);}
 let Some(old_scope)=exact_query_descriptor(&old["meaning"],&old["answerReceipt"])else{return Ok(None);};if old_scope!=prior["query"]{return Ok(None);}
 let Some(replacement_id)=prior["actualReplacementInquiryIdentity"].as_str()else{return Ok(None);};let Some(replacement)=query_identity(s,replacement_id)else{return Ok(None);};if replacement["originalSource"]!=s.source||absolute_question_span(&replacement)!=span(new)||replacement["originalText"]!=new["originalText"]{return Ok(None);}
 let Some(current_scope)=exact_query_descriptor(&new["meaning"],&new["answerReceipt"])else{return Ok(None);};if current_scope!=replacement["query"]||current_scope["atoms"]!=r["revisedNativeQuery"]["atoms"]{return Ok(None);}
 Ok(Some(json!({"actualOriginalInquiryIdentity":id,"actualReplacementInquiryIdentity":replacement_id,"actualOriginalInquirySourceSpan":span(old),"actualReplacementInquirySourceSpan":span(new),"actualOriginalNativeQuery":prior["query"],"actualRevisedNativeQuery":replacement["query"],"actualOriginalChangedRoleOccurrences":r["actualChangedArgumentOccurrences"],"actualOriginalCorrectionFragment":r["actualOriginalRepairFragment"],"actualOriginalEarlierAnswerScopeSuperseded":true,"worldFactsChanged":false})))
}
/// Locate the exact earlier typed inquiry in the same original owner turn.
/// Same source text elsewhere or a similar query is never sufficient.
/// A read-only answer in a compound turn is identified by its exact
/// original occurrence and complete independently admitted scope, not
/// merely a shared turn source ID or matching lexical predicate.
pub(super) fn same_turn_retained_inquiry(s:&Interaction,row:&Value)->Result<Option<Value>,String>{
 let Some((a,b))=row["sourceSpan"][0].as_u64().zip(row["sourceSpan"][1].as_u64())else{return Ok(None);};let Some(text)=row["originalText"].as_str().filter(|v|s.text.get(a as usize..b as usize)==Some(*v))else{return Ok(None);};
 let absolute=[s.source_text_origin_offset.checked_add(a).ok_or("E_SCOPE: original inquiry overflow")?,s.source_text_origin_offset.checked_add(b).ok_or("E_SCOPE: original inquiry overflow")?];let time=if row.get("answerTime").is_some(){row["answerTime"].clone()}else{json!(s.time)};let meaning=&row["meaning"];let answer=&row["answerReceipt"];
 let actual=if meaning["act"]=="source-composed-scope-query"{capture_composed(s,meaning,answer,text,[a,b],row["answerLanguage"].as_str().unwrap_or(&s.language),time.clone(),row["answerKnowledgeRevision"].as_str().unwrap_or(&s.knowledge.revision))?.map(|r|r["query"].clone())}
  else if meaning["act"]=="scoped-quantified-query"{capture_scoped(s,meaning,answer,text,json!([a,b]),row["answerLanguage"].as_str().unwrap_or(&s.language),time.clone(),row["answerKnowledgeRevision"].as_str().unwrap_or(&s.knowledge.revision))?.map(|r|r["query"].clone())}
  else{exact_query_descriptor(meaning,answer)};
 let Some(query)=actual else{return Ok(None);};let key=source_question_identity(s,text,absolute,&query,&time)?;
 Ok(entries(s).into_iter().find(|r|r["queryIdentity"]==key&&r["query"]==query&&r["originalSource"]==s.source&&r["originalText"]==text&&absolute_question_span(r)==Some(absolute)&&r["originalTime"]==time&&r["queryIntentSupersededBy"].is_null()&&reassessment::references_live(s,&query)))
}
/// Re-evaluate the exact retained original semantic scope via its own
/// native proof mechanism, at the original time. No fallback from a
/// quantified, composed or typed meaning to flattened atomic queries.
pub(super) fn replay_same_turn_inquiry(s:&mut Interaction,r:&Value,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if !valid(s,r)||!reassessment::references_live(s,&r["query"]){return Ok(None);}
 let q=&r["query"];let time=decode::<Option<i64>>(&r["originalTime"],"exact same-turn original inquiry time")?;
 match q["act"].as_str(){
  Some("source-composed-scope-query")=>{let v=composed_scope::reassess_retained_scope(s,r,None,grant,c)?;Ok((v["complete"]==true&&v["actualOriginalComposedScopeReassessed"]==true).then_some(v))},
  Some("source-typed-role-query")=>{let v=super::super::open_dialogue::reassess_typed_source_query(s,r,None,grant,c)?;Ok((v["complete"]==true&&v["actualOriginalTypedScopeReassessed"]==true).then_some(v))},
  Some("scoped-quantified-query")=>{
   let current=s.time;s.time=time;let evaluated=if composed_scope::quantified_role_context_relevant(s,&q["readings"]){composed_scope::evaluate_contextual_quantifier_readings(s,&q["readings"],None,grant,c)}else{super::super::open_dialogue::evaluate_quantified_scopes(&s.knowledge,&q["readings"],time,None,grant,c)};s.time=current;let mut answer=evaluated?;if answer["complete"]!=true{return Ok(None);}answer.as_object_mut().map(|m|m.remove("checkpoint"));Ok(Some(json!({"complete":true,"progress":answer["progress"],"answer":answer,"actualOriginalQuantifiedScopeReassessed":true})))
  },
  _=>{if composed_scope::flat_declared_query_relevant(s,q){let current=s.time;s.time=time;let result=composed_scope::evaluate_flat_declared_query(s,q,None,grant,c);s.time=current;return result.map(|v|v.filter(|r|r["complete"]==true));}Ok(reassessment::evaluate(s,q,time,grant,c)?.map(|answer|json!({"complete":true,"answer":answer,"actualOriginalFlatScopeReassessed":true})))}
 }
}
/// Render the actual current quantified proof through a native
/// source-language response. Every independent scope is retained; known
/// assignments are never presented as an exhaustive population.
pub(super) fn quantified_reassessment_surface(answer:&Value,language:&str)->Option<String>{
 let rows=answer["readings"].as_array()?;if rows.is_empty(){return None;}let mut out=vec![];
 for row in rows{
  let status=row["status"].as_str()?;let multi=row["allBoundVariables"].as_array().is_some_and(|v|v.len()>1);let n=if multi{row["knownDomainAssignments"].as_u64().unwrap_or(0)as usize}else{row["knownDomainMembers"].as_array().map(Vec::len).unwrap_or(0)};let yes=if multi{row["knownAffirmativeAssignments"].as_u64().unwrap_or(0)as usize}else{row["knownAffirmativeMembers"].as_array().map(Vec::len).unwrap_or(0)};let no=if multi{row["knownContraryAssignments"].as_u64().unwrap_or(0)as usize}else{row["knownContraryMembers"].as_array().map(Vec::len).unwrap_or(0)};
  let state=match(language,status){("fr","supported")=>"La conclusion est établie.",("fr","refuted")=>"La conclusion contraire est établie.",("fr","inconsistent")=>"Les preuves sont contradictoires.",("fr",_)=>"La conclusion reste non établie.",("de","supported")=>"Die Schlussfolgerung ist belegt.",("de","refuted")=>"Die gegenteilige Schlussfolgerung ist belegt.",("de","inconsistent")=>"Die Belege widersprechen sich.",("de",_)=>"Die Schlussfolgerung bleibt offen.",("ja","supported")=>"結論が確認できました。",("ja","refuted")=>"反対の結論が確認できました。",("ja","inconsistent")=>"証拠が矛盾しています。",("ja",_)=>"結論はまだ確認できていません。",(_,"supported")=>"The conclusion is established.",(_,"refuted")=>"The contrary conclusion is established.",(_,"inconsistent")=>"The evidence conflicts.",_=>"The conclusion remains unestablished."};
  let counts=if multi{match language{"fr"=>format!(" Affectations connues des variables : {n} ; affirmatives : {yes} ; contraires : {no}."),"de"=>format!(" Bekannte gemeinsame Variablenbelegungen: {n}; bestätigend: {yes}; entgegenstehend: {no}."),"ja"=>format!("既知の変数割当て：{n}、肯定：{yes}、反対：{no}。"),_=>format!(" Known joined variable assignments: {n}; affirmative: {yes}; contrary: {no}.")}}else{match language{"fr"=>format!(" Membres connus : {n} ; témoins affirmatifs : {yes} ; contraires : {no}."),"de"=>format!(" Bekannte Mitglieder: {n}; bestätigende Beispiele: {yes}; Gegenbeispiele: {no}."),"ja"=>format!("既知の対象：{n}、肯定証拠：{yes}、反対証拠：{no}。"),_=>format!(" Known matching members: {n}; affirmative witnesses: {yes}; contrary witnesses: {no}.")}};
  let proof=if row["symbolicEntailmentEstablished"]==true{match language{"fr"=>" Une preuve symbolique porte sur un membre arbitraire.","de"=>" Ein symbolischer Beweis gilt für ein beliebiges Mitglied.","ja"=>"任意の対象について記号的な証明があります。",_=>" An independent symbolic proof applies to an arbitrary member."}}else{match language{"fr"=>" Ces membres connus ne constituent pas une population exhaustive.","de"=>" Die bekannten Mitglieder bilden keine vollständige Population.","ja"=>"これは全対象を網羅していません。",_=>" The known members are not an exhaustive population."}};
  out.push(format!("{state}{counts}{proof}"));
 }
 Some(out.join(if language=="ja"{""}else{" "}))
}
pub(super) fn typed_question_occurrence(s:&Interaction,text:&str,absolute:[u64;2],query:&Value,time:&Value)->Result<Option<Value>,String>{if query["exactTypedNativeQueryScopeVerified"]!=true{return Ok(None);}let key=source_question_identity(s,text,absolute,query,time)?;Ok(entries(s).into_iter().find(|r|r["queryIdentity"]==key&&r["query"]==*query&&r["originalSource"]==s.source&&r["originalText"]==text&&absolute_question_span(r)==Some(absolute)&&r["originalTime"]==*time&&r["queryIntentSupersededBy"].is_null()))}
pub(super) fn query_identity(s:&Interaction,identity:&str)->Option<Value>{entries(s).into_iter().find(|r|r["queryIdentity"]==identity)}
/// Lease-local read-only context for an original prior inquiry. This never
/// copies durable purposes into live Elysium and never restores a superseded
/// semantic request. Exact current context and source dependencies are
/// checked by the same native inquiry mechanism that retained them.
pub(super) fn live_contextual_inquiry_projection(s:&Interaction)->Vec<Value>{
 let Some(lease)=super::super::meaning_context::ephemeral_elysium_context(s)else{return vec![];};let project=json!(super::super::meaning_context::project_identity(s));let retained=entries(s);let mut out=vec![];
 for r in &retained{if r["actualEphemeralElysiumInquiryPacketLease"]!=lease||r["actualOriginalProjectIdentity"]!=project||!r["queryIntentSupersededBy"].is_null()||retained.iter().any(|other|!other["queryIntentSupersededBy"].is_null()&&same_question_occurrence(other,r))||!original_query_references_live(s,&r["query"]){continue;}
  let Some(source)=r["originalSource"].as_str()else{continue;};let Some(text)=r["originalText"].as_str()else{continue;};let Some(atoms)=read_atoms(r)else{continue;};if r["actualOriginalQuestionSha256"]!=asterion_store::persistence::hash(text.as_bytes()){continue;}
  if registered_utterance(source)||!turn_synthesis::live_expression_source(s,source){continue;}
  let mut roots=evidence_roots(&r["query"]);roots.extend(r["meaningRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));roots.insert(source.into());
  out.push(json!({"kind":"question","identity":r["queryIdentity"],"originalSource":source,"originalText":text,"originalTextSha256":r["actualOriginalQuestionSha256"],"originalSourceLanguage":r["originalLanguage"],"actualOriginalProjectIdentity":project,"actualRetainedInquiryDigest":r["digest"],"actualOriginalRetainedQuery":r["query"],"actualOriginalInquiryScopeSpan":absolute_question_span(r),"actualOriginalInquiryTime":r["originalTime"],"actualLiveInquiryLease":lease,"actualCurrentPurpose":r["queryIdentity"]==s.discourse[FOCUS],"sourceRoots":roots,"conditions":atoms.into_iter().map(|a|json!({"atom":a,"kind":"read-only-question-occurrence","worldFactAsserted":false})).collect::<Vec<_>>(),"actualVolatileSourceInquiryProjectionOnly":true,"externalEffectsAuthorized":false}));
 }
 out
}
