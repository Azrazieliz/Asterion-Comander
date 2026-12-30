//! Preserve acquired clause meanings and independently evaluate proven
//! read-only questions without conflating variables or granting effects.
use super::*;

const SCHEMA:&str="asterion.control.compound-query-work/1";
pub(super) fn is_read_only(meaning:&Value)->bool{
    (matches!(meaning["act"].as_str(),Some("query"|"count-query"|"alternative-query"))&&meaning["atoms"].as_array().is_some_and(|atoms|!atoms.is_empty()))||(meaning["act"]=="scoped-quantified-query"&&meaning["readings"].as_array().is_some_and(|v|!v.is_empty()))
}
fn clause_meaning(row:&Value)->Option<&Value>{
    if row["interpretations"].as_array()?.len()!=1{return None;}
    let interpretation=&row["interpretations"][0];let meaning=interpretation.get("meaning")?;
    if row["verifiedSingleMeaning"]==true&&row["state"]=="understood"{return Some(meaning);}
    if row["state"]=="source-inferred-query"&&row["sourceInferredSingleMeaning"]==true&&row["verifiedSingleMeaning"]==false&&interpretation["independentlyAssessedFrame"]==true&&meaning["composition"]=="independently-learned-semantic-frame/1"&&is_read_only(meaning){return Some(meaning);}None
}
pub(super) fn eligible_read_only_recovery(s:&Interaction,receipt:&Value)->bool{
 if !exact_partition(&s.text,receipt){return false;}let Some(rows)=receipt["clauses"].as_array()else{return false;};
 rows.iter().all(|row|clause_meaning(row).is_none_or(is_read_only))&&rows.iter().any(|row|clause_meaning(row).is_some_and(is_read_only)||row["text"].as_str().is_some_and(|text|text.trim_end().ends_with(['?','？'])))
}
/// Exact original independent sentence scopes, not a split by conjunction
/// vocabulary. Unknown text is never interpreted as an authorization or as
/// an implicit condition of a different proof request.
fn exact_partition(text:&str,receipt:&Value)->bool{
 if receipt["schema"]!="asterion.control.compound-language/1"||receipt["complete"]!=true||receipt["originalSurfacePreserved"]!=true{return false;}
 let text=if !receipt["actualOriginalStructuredLiteralSource"].is_null(){
  let Some(actual)=source_requested_operation::structured_literal_receipt(text)else{return false;};
  if receipt["actualOriginalStructuredLiteralSource"]!=actual{return false;}
  source_requested_operation::linguistic_source_text(text)
 }else{text};
 let Some(rows)=receipt["clauses"].as_array().filter(|v|v.len()>1)else{return false;};let mut last=0usize;
 for row in rows{let Some((a,b))=row["startByte"].as_u64().zip(row["endByte"].as_u64()).and_then(|(a,b)|Some((usize::try_from(a).ok()?,usize::try_from(b).ok()?)))else{return false;};if a<last||a>=b||text.get(a..b)!=row["text"].as_str()||text.get(last..a).is_none_or(|v|!v.trim().is_empty()){return false;}last=b;}
 if text.get(last..).is_none_or(|v|!v.trim().is_empty()){return false;}
 receipt["boundaries"].as_array().is_some_and(|bounds|bounds.iter().all(|r|r["startByte"].as_u64().zip(r["endByte"].as_u64()).and_then(|(a,b)|text.get(a as usize..b as usize)).is_some_and(|v|v.trim().is_empty()&&Some(v)==r["text"].as_str())))
}
fn admissible_scope_indices(text:&str,receipt:&Value)->Option<Vec<usize>>{
 if !exact_partition(text,receipt){return None;}let rows=receipt["clauses"].as_array()?;
 let explicit_independence=receipt["independentClauseScopes"]==true&&receipt["crossClauseVariableBindingAssumed"]==false;
 // Independent interrogative sentence boundaries are original source
 // scope evidence; mixed semantic acts require stronger source-qualified
 // independence rather than a guessed execution order.
 let all_questions=rows.iter().all(|r|r["text"].as_str().is_some_and(|v|v.trim_end().ends_with(['?','？']))&&clause_meaning(r).is_none_or(is_read_only));
 let actual_independent_attempts=receipt["actualAllIndependentOriginalScopeRecoveryAttemptsComplete"]==true&&rows.iter().all(|r|clause_meaning(r).is_none_or(is_read_only));if !all_questions&&!explicit_independence&&!actual_independent_attempts{return None;}
 let eligible=rows.iter().enumerate().filter(|(_,r)|clause_meaning(r).is_some_and(is_read_only)).map(|(i,_)|i).collect::<Vec<_>>();
 (!eligible.is_empty()).then_some(eligible)
}
fn partial_indices(text:&str,receipt:&Value)->Option<Vec<usize>>{let indices=admissible_scope_indices(text,receipt)?;(indices.len()<receipt["clauses"].as_array()?.len()).then_some(indices)}
fn original_text(s:&Interaction)->&str{s.compound["originalText"].as_str().unwrap_or(&s.text)}
fn original_offset(s:&Interaction)->u64{s.compound["originalOffset"].as_u64().unwrap_or(s.source_text_origin_offset)}
fn scope_binding(s:&Interaction,receipt:&Value,text:&str,offset:u64)->Result<String,String>{
 let clauses=receipt["clauses"].as_array().into_iter().flatten().map(|r|json!({"startByte":r["startByte"],"endByte":r["endByte"],"state":r["state"],"verifiedSingleMeaning":r["verifiedSingleMeaning"],"sourceInferredSingleMeaning":r["sourceInferredSingleMeaning"],"actualAdmittedMeaning":clause_meaning(r),"actualOriginalClauseSha256":r["interpretations"][0]["originalClauseSha256"],"actualIndependentMeaningRecoveryAttempted":r["actualIndependentMeaningRecoveryAttempted"]})).collect::<Vec<_>>();
 // Bind exact original scope/meaning, not repeated serialized copies of
 // every independently observed structural candidate receipt.
 digest("control.native-compound-partial-scope",&json!([s.source,asterion_store::persistence::hash(text.as_bytes()),offset,s.model["revision"],super::meaning_context::project_identity(s),receipt["complete"],receipt["originalSurfacePreserved"],receipt["independentClauseScopes"],receipt["actualAllIndependentOriginalScopeRecoveryAttemptsComplete"],clauses]))
}
pub(super) fn current_original_scope(s:&Interaction)->Option<Value>{
 let index=s.compound["cursor"].as_u64()?;let row=s.compound["receipt"]["clauses"].get(index as usize)?;let(a,b)=row["startByte"].as_u64().zip(row["endByte"].as_u64())?;let text=original_text(s).get(a as usize..b as usize)?;if Some(text)!=row["text"].as_str(){return None;}
 let base=original_offset(s);Some(json!({"originalUtteranceSource":s.source,"actualOriginalClauseOrdinal":index,"actualOriginalClauseByteSpan":[a,b],"actualAbsoluteOriginalClauseByteSpan":[base.checked_add(a)?,base.checked_add(b)?],"actualOriginalClauseSha256":asterion_store::persistence::hash(text.as_bytes()),"actualOriginalCompoundReceiptDigest":s.compound["originalReceiptDigest"].as_str().map(str::to_owned).or_else(||digest("control.native-compound-original-receipt",&s.compound["receipt"]).ok())?,"independentClauseScopeNotCrossBinding":true}))
}
fn initial_state(s:&Interaction,receipt:Value,partial:Option<Vec<usize>>)->Result<Value,String>{
 let receipt_digest=digest("control.native-compound-original-receipt",&receipt)?;let mut record=json!({"schema":SCHEMA,"originalReceiptDigest":receipt_digest,"originalText":s.text,"originalTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"originalSource":s.source,"originalOffset":s.source_text_origin_offset,"originalLanguage":s.language,"receipt":receipt,"cursor":0,"results":[]});
 if let Some(indices)=partial{record["mode"]=json!("partial-independent-read-only");record["binding"]=json!(scope_binding(s,&record["receipt"],&s.text,s.source_text_origin_offset)?);record["eligibleIndices"]=json!(indices);}Ok(record)
}
pub(super) fn clear_restore(s:&mut Interaction){if let Some(text)=s.compound["originalText"].as_str().map(str::to_owned){s.text=text;s.source_text_origin_offset=s.compound["originalOffset"].as_u64().unwrap_or(s.source_text_origin_offset);if let Some(language)=s.compound["originalLanguage"].as_str(){s.language=language.into();}}s.compound=Value::Null;}
fn skipped(row:&Value,index:usize)->Value{
 let meaning=clause_meaning(row).cloned().unwrap_or(Value::Null);let understood=meaning.is_object();
 json!({"clause":row,"meaning":meaning,"actualOriginalClauseOrdinal":index,"answer":{"status":if understood{"independent-action-or-dependent-scope-not-executed"}else{"original-clause-meaning-unresolved"},"originalMeaningEstablished":understood,"actualNoCrossClauseBindingAssumed":true,"externalEffectsAuthorized":false},"responses":[],"blocker":Value::Null,"phase":"unresolved","answered":false,"actualOriginalScopeDeferred":true,"externalEffectsAuthorized":false})
}
fn executable(s:&Interaction,index:usize)->bool{
 if s.compound["mode"]=="partial-independent-read-only"{s.compound["eligibleIndices"].as_array().is_some_and(|r|r.iter().any(|i|i.as_u64()==Some(index as u64)))}else{true}
}
fn skip_to_next(s:&mut Interaction,start:usize)->Result<Option<usize>,String>{
 let count=s.compound["receipt"]["clauses"].as_array().ok_or("E_LANGUAGE_INVARIANT: compound clauses")?.len();
 for index in start..count{if executable(s,index){return Ok(Some(index));}let row=s.compound["receipt"]["clauses"][index].clone();s.compound["results"].as_array_mut().ok_or("E_LANGUAGE_INVARIANT: compound results")?.push(skipped(&row,index));}Ok(None)
}
fn preceding_proof(s:&Interaction)->Option<(usize,String)>{
 let rows=s.compound["results"].as_array()?;let (i,r)=rows.iter().enumerate().rev().find(|(_,r)|r["answered"]==true&&r["actualSourceQuestionEvaluatedIndependently"]==true)?;
 let pin=digest("control.compound-preceding-actual-proof",&json!([r["actualOriginalClauseScope"],r["meaning"],r["answer"],r["answered"]])).ok()?;Some((i,pin))
}
fn load_context_recovery(s:&mut Interaction,index:usize)->Result<(),String>{
 let row=s.compound["receipt"]["clauses"][index].clone();let(a,b)=row["startByte"].as_u64().zip(row["endByte"].as_u64()).ok_or("E_INTEGRITY: original contextual clause coordinates")?;
 let raw=original_text(s).get(a as usize..b as usize).ok_or("E_INTEGRITY: original contextual clause bytes")?.to_owned();let base=original_offset(s);let Some((prior,pin))=preceding_proof(s)else{return Err("E_STATE: contextual compound scope lacks an actual earlier proof".into());};
 s.compound["cursor"]=json!(index);s.compound["contextRecovery"]=json!({"actualOriginalClauseOrdinal":index,"actualOriginalScopeSha256":asterion_store::persistence::hash(raw.as_bytes()),"actualPrecedingVerifiedClauseOrdinal":prior,"actualPrecedingVerifiedClauseProofDigest":pin,"actualKnowledgeRevision":s.knowledge.revision,"actualProjectIdentity":super::meaning_context::project_identity(s)});
 s.text=raw;s.source_text_origin_offset=base.checked_add(a).ok_or("E_RESOURCE: contextual original source coordinate")?;s.language=s.compound["originalLanguage"].as_str().unwrap_or(&s.language).to_owned();s.meaning=Value::Null;s.interpretations=Value::Null;s.pending=None;s.answers=Value::Null;s.responses.clear();s.response_meanings.clear();s.response_index=0;s.phase="compound-context-recover".into();s.blocker=Value::Null;Ok(())
}
fn next_after_answer(s:&mut Interaction,start:usize)->Result<bool,String>{
 let count=s.compound["receipt"]["clauses"].as_array().ok_or("E_LANGUAGE_INVARIANT: compound clauses")?.len();
 for index in start..count{if executable(s,index){load(s,index)?;return Ok(true);}let row=s.compound["receipt"]["clauses"][index].clone();if s.compound["mode"]=="partial-independent-read-only"&&clause_meaning(&row).is_none()&&preceding_proof(s).is_some_and(|(prior,_)|prior.checked_add(1)==Some(index)){load_context_recovery(s,index)?;return Ok(true);}
  s.compound["results"].as_array_mut().ok_or("E_LANGUAGE_INVARIANT: compound results")?.push(skipped(&row,index));}
 Ok(false)
}
// A recovered complete scoped question must carry actual proof of the
// adjacent original antecedent, not merely a plausible free pronoun
// interpretation from a different conversation or a later source span.
fn adjacent_scoped_reading(s:&Interaction,meaning:&Value,prior_span:&Value)->bool{
 let record=&meaning["actualSourceScopedPredication"];if meaning["act"]!="query"||record["actualOriginalSource"]!=s.source||record["actualOriginalSourceTextSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||record["actualOriginalSourceOffset"].as_u64()!=Some(s.source_text_origin_offset)||record["actualCompleteOriginalSourceTokenCoverage"]!=true||meaning["atoms"].as_array().is_none_or(|a|a.len()!=1||a[0]!=record["actualOriginalCanonicalScopedAtom"]){return false;}
 let Some((a,b))=prior_span[0].as_u64().zip(prior_span[1].as_u64())else{return false;};
 record["actualOriginalTypedRoleAndModifierWitnesses"].as_array().into_iter().flatten().any(|r|{let witness=&r["actualReferenceWitness"];let bound=if witness["evidence"].is_object(){&witness["evidence"]}else{witness};bound["utteranceSource"]==s.source&&bound["currentProofRevalidated"]==true&&bound["actualOriginalAntecedentSpan"][0].as_u64().zip(bound["actualOriginalAntecedentSpan"][1].as_u64()).is_some_and(|(x,y)|a<=x&&x<y&&y<=b)&&bound["mentionWitnesses"].as_array().is_some_and(|v|!v.is_empty())})
}
fn recover_adjacent_scoped(temp:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if !temp.meaning.is_null(){return Ok(false);}let language=super::source_requested_operation::language_for_structure(temp,grant)?;if language!="en"{return dialogue::foreign_first(temp,grant,c);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let model=control_language_structure::embedded::model(memory)?;let direct=control_language_structure::analyze(model,&temp.text,memory,c)?;let tokens=direct["tokens"].as_array().map(Vec::len).unwrap_or(1).max(1)as u64;let available=grant["work"].as_u64().unwrap_or(0);let width=((available/tokens).max(1)as f64).sqrt()as u64;let resident=((memory/4).saturating_sub(1<<20)/(tokens.saturating_mul(2240).saturating_add(4096)))as f64;let width=width.min(resident.sqrt()as u64).max(1);let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&temp.text,width as usize,width.saturating_mul(2)as usize,memory/4,c)?;dialogue::scoped_predication_from_native_graphs(temp,model,&direct,&lattice,grant,c)
}
pub(super) fn advance_context(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 if !valid(s)||s.phase!="compound-context-recover"{return Err("E_INTEGRITY: exact contextual compound scope changed".into());}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let held=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(6);if held>memory{s.blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(4<<20),"actualContextualClauseRecoveryRetained":true});return Ok(());}
 let mut temp=s.clone();let recovery=&s.compound["contextRecovery"];let prior_index=recovery["actualPrecedingVerifiedClauseOrdinal"].as_u64().ok_or("E_STATE: adjacent source proof ordinal")?as usize;let prior=&s.compound["results"][prior_index];
 let prior_span=&prior["actualOriginalClauseScope"]["actualAbsoluteOriginalClauseByteSpan"];temp.discourse["actualCompoundAdjacentContext"]=json!({"actualOriginalSource":s.source,"actualPriorClauseSpan":prior_span,"actualCurrentClauseOffset":s.source_text_origin_offset,"actualAdjacentOriginalSourceProofDigest":recovery["actualPrecedingVerifiedClauseProofDigest"],"actualPriorClauseOrdinal":prior_index,"actualCurrentClauseOrdinal":recovery["actualOriginalClauseOrdinal"],"actualNoInterveningOriginalScope":true});
 let mut event_ids=prior["meaning"]["targetEvents"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();event_ids.extend(prior["answer"]["actualNativeMultilingualEventResponse"]["actualOriginalEventAnswerGroups"].as_array().into_iter().flatten().filter_map(|r|r["event"].as_str()).map(str::to_owned));if let Some(event)=prior["meaning"]["openEventFrame"]["event"].as_str(){event_ids.insert(event.into());}
 if !event_ids.is_empty(){temp.discourse["sourceEventConversationFocus"]=json!({"currentEventScope":event_ids,"actualAdjacentOriginalContextProof":recovery["actualPrecedingVerifiedClauseProofDigest"]});}
 temp.compound=Value::Null;temp.meaning=Value::Null;temp.pending=None;temp.interpretations=Value::Null;temp.answers=Value::Null;temp.responses.clear();temp.phase="parse-native".into();temp.operators.clear();temp.objective_analysis_authorized=false;temp.objective_catalog=Value::Null;temp.integration_catalog=Value::Null;
 let mut local=grant.clone();local["memoryBytes"]=json!(memory.saturating_sub(held/2));
 let recovered=match (||->Result<bool,String>{Ok((!event_ids.is_empty()&&dialogue::foreign_event_continuation_first(&mut temp,&local,c)?)||dialogue::proposition_context_first(&mut temp,&local,c)?||recover_adjacent_scoped(&mut temp,&local,c)?)})(){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{s.blocker=json!({"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else{"primitive-grant"},"detail":e,"actualContextualClauseRecoveryRetained":true});return Ok(());},Err(e)=>return Err(e)};
 if temp.knowledge.revision!=s.knowledge.revision{return Err("E_INTEGRITY: pure contextual clause parser attempted state change".into());}
 let index=s.compound["cursor"].as_u64().unwrap_or(u64::MAX)as usize;let scope=current_original_scope(s).ok_or("E_STATE: exact contextual original source scope")?;
 let proof=s.compound["contextRecovery"].clone();let evidence=json!({"actualOriginalContextualSourceScope":scope,"actualPrecedingOriginalScopeProof":proof,"actualNativeContextualParserHandled":recovered,"actualCandidateMeaning":temp.meaning,"actualCandidateInterpretations":temp.interpretations,"actualCandidateResponses":temp.responses,"actualCurrentKnowledgeUnmodified":true,"externalEffectsAuthorized":false});
 if recovered&&temp.phase=="interpret"&&is_read_only(&temp.meaning)&&(temp.meaning["actualMultilingualEventContinuation"]["actualReferenceScopeNotAnswerSelected"]==true||adjacent_scoped_reading(&temp,&temp.meaning,prior_span)){
  let row=&mut s.compound["receipt"]["clauses"][index];row["state"]=json!("understood");row["verifiedSingleMeaning"]=json!(true);row["interpretations"]=json!([{"meaning":temp.meaning,"actualOriginalContextualSourceRecovery":evidence,"actualNativeSourceLanguage":temp.language,"actualOriginalClauseSha256":scope["actualOriginalClauseSha256"]}]);
  let eligible=admissible_scope_indices(original_text(s),&s.compound["receipt"]).ok_or("E_INTEGRITY: recovered contextual source partition")?;
  s.compound["eligibleIndices"]=json!(eligible);s.compound["originalReceiptDigest"]=json!(digest("control.native-compound-original-receipt",&s.compound["receipt"])?);s.compound["binding"]=json!(scope_binding(s,&s.compound["receipt"],original_text(s),original_offset(s))?);s.compound.as_object_mut().map(|o|o.remove("contextRecovery"));return load(s,index);
 }
 if recovered&&temp.phase=="done"&&temp.meaning["act"]=="source-proposition-discourse-query"&&temp.answers["currentFactualContextUnmodified"]==true&&temp.answers["actualRevalidatedOriginalPropositions"].as_array().is_some_and(|v|!v.is_empty()){
  s.language=temp.language;s.meaning=temp.meaning;s.interpretations=temp.interpretations;s.answers=temp.answers;s.responses=temp.responses;s.answers["actualContextualOriginalClauseProof"]=evidence;s.compound["contextRecovery"]["actualCompletedReadOnlyContextualAnswer"]=json!(true);s.phase="done".into();s.blocker=Value::Null;return Ok(());
 }
 // A parser proposal, unresolved antecedent, or mistaken assertion is
 // not a completed source scope. Preserve the actual reading gap.
 s.meaning=Value::Null;s.interpretations=Value::Null;s.answers=json!({"status":"original-contextual-scope-unresolved","actualContextualOriginalClauseRecoveryEvidence":evidence,"actualNoCrossClauseBindingAssumed":true,"externalEffectsAuthorized":false});s.responses.clear();s.phase="done".into();s.blocker=Value::Null;Ok(())
}
/// A query's source identity survives independently validated role
/// projection. The checkpoint must still replay the exact original clause
/// rather than accepting arbitrary new current meaning.
fn same_clause_meaning(original:&Value,current:&Value)->bool{
 let mut comparable=current.clone();comparable.as_object_mut().map(|m|m.remove("actualOriginalCompoundClauseScope"));let current=&comparable;
 if original==current{return true;}
 let Some(receipts)=current["roleEquivalenceTransfer"].as_array().filter(|v|!v.is_empty())else{return false;};
 let mut restored=current.clone();
 let Some(atoms)=restored["atoms"].as_array_mut()else{return false;};
 let mut seen=BTreeSet::new();
 for receipt in receipts{
  if receipt["sourceDisjointValidated"]!=true||receipt["originalAtom"].is_null()||receipt["transformedAtom"].is_null(){return false;}
  let mut matching=atoms.iter_mut().enumerate().filter(|(i,a)|!seen.contains(i)&&**a==receipt["transformedAtom"]);
  let Some((i,atom))=matching.next()else{return false;};*atom=receipt["originalAtom"].clone();seen.insert(i);
 }
 restored.as_object_mut().map(|m|m.remove("roleEquivalenceTransfer"));
 restored==*original
}
pub(super) fn valid(s:&Interaction)->bool{
 if s.compound.is_null(){return true;}
 if s.compound["schema"]!=SCHEMA{return false;}
 let Some(rows)=s.compound["receipt"]["clauses"].as_array()else{return false;};let Some(cursor)=s.compound["cursor"].as_u64().and_then(|n|usize::try_from(n).ok())else{return false;};
 if cursor>=rows.len()||s.compound["results"].as_array().is_none_or(|r|r.len()!=cursor){return false;}
 let partial=s.compound["mode"]=="partial-independent-read-only";let original=original_text(s);let base=original_offset(s);
 if s.compound["originalText"].is_string(){if s.compound["originalSource"]!=s.source||s.compound["originalTextSha256"]!=asterion_store::persistence::hash(original.as_bytes()){return false;}let row=&rows[cursor];let Some((a,b))=row["startByte"].as_u64().zip(row["endByte"].as_u64())else{return false;};if original.get(a as usize..b as usize)!=Some(s.text.as_str())||base.checked_add(a)!=Some(s.source_text_origin_offset){return false;}}
 if partial{let Some(indices)=admissible_scope_indices(original,&s.compound["receipt"])else{return false;};if s.compound["eligibleIndices"]!=json!(indices)||s.compound["binding"].as_str()!=scope_binding(s,&s.compound["receipt"],original,base).ok().as_deref(){return false;}if s.phase!="compound-context-recover"&&!indices.contains(&cursor)&&!(s.phase=="done"&&s.compound["contextRecovery"].is_object()){return false;}}
 if s.phase=="compound-context-recover"||s.phase=="done"&&s.compound["contextRecovery"].is_object(){let recovery=&s.compound["contextRecovery"];let Some((prior,pin))=preceding_proof(s)else{return false;};let bound=partial&&recovery["actualOriginalClauseOrdinal"].as_u64()==Some(cursor as u64)&&prior.checked_add(1)==Some(cursor)&&recovery["actualPrecedingVerifiedClauseOrdinal"].as_u64()==Some(prior as u64)&&recovery["actualPrecedingVerifiedClauseProofDigest"]==pin&&recovery["actualOriginalScopeSha256"]==asterion_store::persistence::hash(s.text.as_bytes())&&recovery["actualKnowledgeRevision"]==s.knowledge.revision&&recovery["actualProjectIdentity"]==json!(super::meaning_context::project_identity(s));if !bound{return false;}if s.phase=="compound-context-recover"{return s.meaning.is_null();}if recovery["actualCompletedReadOnlyContextualAnswer"]==true{let proof=&s.answers["actualContextualOriginalClauseProof"];return s.meaning["act"]=="source-proposition-discourse-query"&&s.answers["currentFactualContextUnmodified"]==true&&proof["actualCurrentKnowledgeUnmodified"]==true&&proof["actualCandidateMeaning"]==s.meaning&&proof["actualCandidateResponses"]==json!(s.responses)&&proof["actualPrecedingOriginalScopeProof"]["actualPrecedingVerifiedClauseProofDigest"]==pin;}return s.meaning.is_null()&&s.answers["status"]=="original-contextual-scope-unresolved"&&s.answers["actualContextualOriginalClauseRecoveryEvidence"]["actualCurrentKnowledgeUnmodified"]==true;}
 if let Some(scope)=s.meaning.get("actualOriginalCompoundClauseScope"){if current_original_scope(s).as_ref()!=Some(scope){return false;}}
 rows.iter().enumerate().all(|(i,row)|{
  let start=row["startByte"].as_u64().and_then(|n|usize::try_from(n).ok());let end=row["endByte"].as_u64().and_then(|n|usize::try_from(n).ok());
  start.zip(end).and_then(|(a,b)|original.get(a..b)).is_some_and(|text|Some(text)==row["text"].as_str()&&(row["sourceInferredSingleMeaning"]!=true||row["interpretations"][0]["originalClauseSha256"]==asterion_store::persistence::hash(text.as_bytes())))&&(!executable(s,i)||clause_meaning(row).is_some_and(is_read_only))
 })&&clause_meaning(&rows[cursor]).is_some_and(|original|same_clause_meaning(original,&s.meaning))
}
fn load(s:&mut Interaction,index:usize)->Result<(),String>{
    let row=s.compound["receipt"]["clauses"].get(index).ok_or("E_LANGUAGE_INVARIANT: compound clause cursor")?.clone();
    let meaning=clause_meaning(&row).filter(|m|is_read_only(m)).ok_or("E_LANGUAGE_INVARIANT: compound query meaning")?.clone();
    if meaning["act"]!="scoped-quantified-query"{atoms(&meaning)?;}
    let tree=&row["interpretations"][0]["tree"];
    if let Some(language)=tree["nodes"].as_array().into_iter().flatten().find(|node|node["id"]==tree["root"]).and_then(|node|node["features"]["language"].as_str()).or_else(||row["interpretations"][0]["actualNativeSourceLanguage"].as_str()).or_else(||meaning["foreignRoleShape"]["language"].as_str()).or_else(||meaning["originalForeignClassEvidence"]["language"].as_str()).or_else(||if row["sourceInferredSingleMeaning"]==true{Some("en")}else{None}){s.language=language.into();}
    s.compound["cursor"]=json!(index);
    if s.compound["originalText"].is_string(){let(a,b)=row["startByte"].as_u64().zip(row["endByte"].as_u64()).ok_or("E_INTEGRITY: original compound clause byte span")?;let local=original_text(s).get(a as usize..b as usize).ok_or("E_INTEGRITY: original compound clause source bytes")?.to_owned();let base=original_offset(s);s.text=local;s.source_text_origin_offset=base.checked_add(a).ok_or("E_RESOURCE: original compound source coordinate")?;}
    s.meaning=meaning;s.interpretations=row["interpretations"].clone();if let Some(scope)=current_original_scope(s){if let Some(rows)=s.interpretations.as_array_mut(){for interpretation in rows{interpretation["actualOriginalCompoundClauseScope"]=scope.clone();}}}s.pending=None;s.answers=Value::Null;s.blocker=Value::Null;
    s.response_meanings.clear();s.response_index=0;s.responses.clear();s.plan=Value::Null;s.capability_plans=Value::Null;
    s.image_projection=None;s.phase="interpret".into();Ok(())
}
/// A complete set of independently acquired ground state objectives can
/// be assessed together through the existing symbolic planner. A connective
/// that specifies ordering, selection, conditions or any unrepresented
/// constraint is not silently discarded to create this conjunction.
fn ground_goal_set(receipt:&Value)->Result<Option<Vec<Atom>>,String>{
    if receipt["fullyUnderstood"]!=true{return Ok(None);}
    let rows=receipt["clauses"].as_array().ok_or("E_LANGUAGE_INVARIANT: compound goal clauses")?;
    let mut goals=vec![];let mut seen=BTreeSet::new();
    for row in rows{
        let Some(meaning)=clause_meaning(row)else{return Ok(None);};
        if meaning["act"]!="goal"||meaning.as_object().is_none_or(|fields|fields.keys().any(|key|!matches!(key.as_str(),"act"|"atoms"))){return Ok(None);}
        for atom in atoms(meaning)?{
            if atom.validate(true).is_err(){return Ok(None);}
            if seen.insert(atom.key()){goals.push(atom);}
        }
    }
    Ok((!goals.is_empty()).then_some(goals))
}
fn ordered_goal_set(receipt:&Value)->Result<Option<Vec<Vec<Atom>>>,String>{
    if receipt["complete"]!=true||receipt["originalSurfacePreserved"]!=true{return Ok(None);}
    let Some(rows)=receipt["clauses"].as_array().filter(|v|v.len()>1)else{return Ok(None);};
    let mut stages=vec![];
    for (i,row) in rows.iter().enumerate(){
        let text=row["text"].as_str().unwrap_or("").trim_start().to_ascii_lowercase();
        if i>0&&!text.starts_with("then ")&&!text.starts_with("after that, "){return Ok(None);}
        let Some(meaning)=clause_meaning(row)else{return Ok(None);};
        if meaning["act"]!="goal"||meaning.as_object().is_none_or(|fields|fields.keys().any(|key|!matches!(key.as_str(),"act"|"atoms"))){return Ok(None);}
        let goals=atoms(meaning)?;
        if goals.is_empty()||goals.iter().any(|a|a.validate(true).is_err()){return Ok(None);}
        stages.push(goals);
    }
    Ok(Some(stages))
}
/// Reopen an already admitted ordered native goal from its exact original
/// independently understood compound clauses. Preserve the source order
/// receipt rather than treating the final desired atom as the whole goal.
pub(super) fn verified_ordered_goal_scope(original:&Value,raw:&str,source:&str,offset:u64)->Result<Option<Value>,String>{
 if original["act"]!="goal"||original["composition"]!="source-ordered-compound-goal/1"||original["crossClauseOrderEstablished"]!=true||original["externalEffectsAuthorized"]!=false{return Ok(None);}let receipt=&original["compoundInterpretation"];if !exact_partition(raw,receipt)||receipt["fullyUnderstood"]!=true{return Ok(None);}
 let Some(stages)=ordered_goal_set(receipt)?else{return Ok(None);};if original["orderedMilestones"]!=json!(stages)||original["atoms"]!=json!(stages.last().unwrap()){return Ok(None);}let rows=receipt["clauses"].as_array().unwrap();let mut proofs=Vec::new();for(i,row)in rows.iter().enumerate(){let(a,b)=(row["startByte"].as_u64().unwrap_or(u64::MAX),row["endByte"].as_u64().unwrap_or(0));let Some((lo,hi))=offset.checked_add(a).zip(offset.checked_add(b))else{return Ok(None);};proofs.push(json!({"actualOriginalOrderedStageOrdinal":i,"actualOriginalStageSource":source,"actualOriginalStageLocalSpan":[a,b],"actualOriginalStageAbsoluteSpan":[lo,hi],"actualExactOriginalStageText":row["text"],"actualOriginalOrderedStageAtoms":stages[i],"actualOriginalStageMeaning":clause_meaning(row),"actualIndependentSourceClauseMeaningEstablished":true}));}
 let mut body=json!({"schema":"asterion.control.native-original-ordered-desired-scope/1","actualOriginalGoalSource":source,"actualOriginalGoalTextSha256":asterion_store::persistence::hash(raw.as_bytes()),"actualOriginalGoalSourceOffset":offset,"actualOriginalOrderedDesiredStageProofs":proofs,"actualOriginalOrderedMilestones":stages,"actualOriginalCompoundReceiptDigest":digest("control.native-ordered-goal-original-compound",receipt)?,"actualDesiredOrderNotObservedChronology":true,"externalEffectsAuthorized":false});let pin=digest("control.native-original-ordered-desired-scope",&body)?;body["digest"]=json!(pin);Ok(Some(body))
}
pub(super) fn begin(s:&mut Interaction,result:&Value)->Result<(),String>{
    let mut receipt=result["compoundInterpretation"].clone();
    if let Some(exact)=source_requested_operation::structured_literal_receipt(&s.text){if result["actualFullLinguisticScopeNotClaimedByPrefix"]==true{if result["actualOriginalStructuredLiteralSource"]!=exact{return Err("E_INTEGRITY: exact compound structured operand provenance".into());}receipt["actualOriginalStructuredLiteralSource"]=exact;}else if !exact_partition(&s.text,&receipt){return Err("E_INTEGRITY: compound original scope not preserved".into());}}
    begin_mode(s,receipt,true)
}
pub(super) fn retain_partial(s:&mut Interaction,receipt:Value)->Result<(),String>{
    begin_mode(s,receipt,false)
}
fn begin_mode(s:&mut Interaction,receipt:Value,allow_general_objective:bool)->Result<(),String>{
    let rows=receipt["clauses"].as_array().ok_or("E_LANGUAGE_INVARIANT: compound comprehension receipt")?;
    let verified=rows.iter().filter(|row|clause_meaning(row).is_some()).count();
    let structured=!receipt["actualOriginalStructuredLiteralSource"].is_null();
    let all_query=!structured&&(receipt["fullyUnderstood"]==true||receipt["allReadOnlyClausesInterpretable"]==true)&&rows.iter().all(|row|clause_meaning(row).is_some_and(is_read_only));
    s.pending=None;goal_input::clear(s);lexical_context::clear_pending(s);
    // Shared typed data belongs to the whole original objective. An
    // independent clause fallback must not discard it or invent one operand
    // binding per sentence. Reuse common objective analysis and the existing
    // acquired-goal planner before falling back to unresolved clauses.
    if structured&&allow_general_objective&&exact_partition(&s.text,&receipt)&&objective_understanding::begin(s,false){
        s.objective_analysis["acquiredCompoundReceipt"]=receipt;s.objective_analysis["actualOriginalStructuredCompoundObjective"]=json!(true);return Ok(());
    }
    if let Some(stages)=if structured{None}else{ordered_goal_set(&receipt)?}{
        s.meaning=json!({"act":"goal","atoms":stages.last().unwrap(),"orderedMilestones":stages,
            "composition":"source-ordered-compound-goal/1","compoundInterpretation":receipt,
            "proposalOnly":true,"crossClauseOrderEstablished":true,"externalEffectsAuthorized":false});
        s.interpretations=Value::Array(rows.iter().flat_map(|row|row["interpretations"].as_array().into_iter().flatten().cloned()).collect());
        s.phase="interpret".into();s.blocker=Value::Null;return Ok(());
    }
    if let Some(goals)=if structured{None}else{ground_goal_set(&receipt)?}{
        s.meaning=json!({"act":"goal","atoms":goals,"composition":"acquired-compound-goal/1","compoundInterpretation":receipt,
            "proposalOnly":true,"crossClauseOrderEstablished":false,"externalEffectsAuthorized":false});
        s.interpretations=Value::Array(rows.iter().flat_map(|row|row["interpretations"].as_array().into_iter().flatten().cloned()).collect());
        s.phase="interpret".into();s.blocker=Value::Null;return Ok(());
    }
    if all_query{
        s.compound=initial_state(s,receipt,None)?;
        load(s,0)
    }else{
        // Partially acquired clauses are not a completed engineering
        // objective. When the exact reviewed capability catalog is
        // present, let the learned discourse path formulate a candidate
        // over the entire original text and retain this earlier receipt.
        let learned_read_only=eligible_read_only_recovery(s,&receipt);
        if allow_general_objective&&((learned_read_only&&objective_understanding::begin(s,false))||objective_understanding::begin(s,true)){
            s.objective_analysis["acquiredCompoundReceipt"]=receipt;return Ok(());
        }
        if let Some(indices)=if structured{None}else{partial_indices(&s.text,&receipt)}{
            s.compound=initial_state(s,receipt,Some(indices))?;
            let first=skip_to_next(s,0)?.ok_or("E_LANGUAGE_INVARIANT: no independently executable original scope")?;
            return load(s,first);
        }
        let unknown=rows.iter().filter(|row|clause_meaning(row).is_none()).filter_map(|row|row["text"].as_str()).collect::<Vec<_>>();
        let mut text=if unknown.is_empty(){
            format!("I identified {} separate instructions, but haven't established how their effects or constraints combine.",verified)
        }else if verified==0{"I couldn't establish a reliable meaning for these clauses.".into()}
        else{format!("I could interpret {verified} of {} clauses independently, but the remaining meaning is uncertain.",rows.len())};
        if !unknown.is_empty(){
            let known=rows.iter().filter(|row|clause_meaning(row).is_some()).filter_map(|row|row["text"].as_str()).collect::<Vec<_>>();
            if !known.is_empty(){text.push_str("\nUnderstood: ");text.push_str(&known.join(" | "));}
            text.push_str("\nPlease clarify: ");text.push_str(&unknown.join(" | "));
        }
        s.meaning=json!({"act":"compound-comprehension","receipt":receipt});
        s.answers=json!({"status":if unknown.is_empty(){"compound-interpretation-ready"}else{"compound-comprehension-partial"},"understoodClauses":verified,"clauseCount":rows.len(),"compoundInterpretation":receipt,"externalEffectsAuthorized":false});
        s.responses.push(json!({"text":text}));s.phase="done".into();s.blocker=Value::Null;Ok(())
    }
}
pub(super) fn active(s:&Interaction)->bool{!s.compound.is_null()}
// A terminal child status is not a proof of its source objective. Seal the
// actual proof and surface independently while the child's current exact
// native state is available, then reopen its original source scope at the
// whole-turn producer and consumer.
fn child_pin(row:&Value,source:&str,text:&str,origin:u64)->Option<String>{
 let clause=&row["clause"];let scope=&row["actualOriginalClauseScope"];
 let a=clause["startByte"].as_u64()?;let b=clause["endByte"].as_u64()?;let raw=text.get(usize::try_from(a).ok()?..usize::try_from(b).ok()?)?;
 if raw!=clause["text"].as_str()?||scope["originalUtteranceSource"]!=source||scope["actualOriginalClauseOrdinal"]!=row["actualOriginalClauseOrdinal"]||
    scope["actualOriginalClauseByteSpan"]!=json!([a,b])||scope["actualAbsoluteOriginalClauseByteSpan"]!=json!([origin.checked_add(a)?,origin.checked_add(b)?])||
    scope["actualOriginalClauseSha256"]!=asterion_store::persistence::hash(raw.as_bytes())||scope["independentClauseScopeNotCrossBinding"]!=true||
    row["actualLocalNativeProofEstablished"]!=true||row["actualExactChildSurfaceVerified"]!=true||row["actualSourceQuestionEvaluatedIndependently"]!=true||row["answered"]!=true||row["phase"]!="done"||
    row["actualAnswerKnowledgeRevision"].as_str().is_none_or(str::is_empty)||row["externalEffectsAuthorized"]!=false{return None;}
 let responses=row["responses"].as_array()?.iter().filter_map(|r|r["text"].as_str()).filter(|v|!v.trim().is_empty()).collect::<Vec<_>>();
 if responses.is_empty(){return None;}
 digest("control.exact-compound-child-proof-and-surface",&json!([source,asterion_store::persistence::hash(text.as_bytes()),origin,scope,clause,row["meaning"],row["answer"],row["responses"],row["actualAnswerKnowledgeRevision"],row["actualAnswerTime"]])).ok()
}
pub(super) fn verified_child(row:&Value,source:&str,text:&str,origin:u64)->bool{
 child_pin(row,source,text,origin).is_some_and(|pin|row["actualOriginalChildProofPin"]==pin)
}
pub(super) fn verified_complete(s:&Interaction)->bool{
 let receipt=&s.meaning["receipt"];if s.meaning["act"]!="compound-comprehension"||!exact_partition(&s.text,receipt){return false;}
 let Some(clauses)=receipt["clauses"].as_array()else{return false;};
 let Some(rows)=s.answers["clauses"].as_array()else{return false;};
 let Ok(receipt_pin)=digest("control.native-compound-original-receipt",receipt)else{return false;};
 if rows.len()!=clauses.len()||rows.iter().enumerate().any(|(i,row)|row["actualOriginalClauseOrdinal"].as_u64()!=Some(i as u64)||row["clause"]!=clauses[i]||row["clause"]["sourceInferredSingleMeaning"]==true||row["actualOriginalClauseScope"]["actualOriginalCompoundReceiptDigest"]!=receipt_pin||!verified_child(row,&s.source,&s.text,s.source_text_origin_offset)){return false;}
 let plan=&s.answers["actualSharedCompoundCommunication"];let Some(units)=plan["discourseUnits"].as_array()else{return false;};
 let Some(actual)=s.responses.iter().filter(|r|r["basis"]=="native-independent-source-proof-composition").filter_map(|r|r["text"].as_str()).find(|v|plan["speechPresentation"]["finalAnswerSha256"]==asterion_store::persistence::hash(v.as_bytes()))else{return false;};
 if plan["originalClauseCoverage"].as_u64()!=Some(rows.len()as u64)||plan["allOriginalAnswerReceiptsRetained"]!=true{return false;}
 let covered=units.iter().filter(|u|u["actualText"].as_str().is_some_and(|v|!v.trim().is_empty()&&actual.contains(v))).flat_map(|u|u["originalClauseIndices"].as_array().into_iter().flatten().filter_map(Value::as_u64)).collect::<BTreeSet<_>>();
 (0..rows.len() as u64).all(|i|covered.contains(&i))
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 if !active(s)||!matches!(s.phase.as_str(),"done"|"blocked"|"awaiting-action"){return Ok(());}
 let cursor=s.compound["cursor"].as_u64().ok_or("E_LANGUAGE_INVARIANT: compound cursor")? as usize;let clause=s.compound["receipt"]["clauses"][cursor].clone();let phase=s.phase.clone();let scope=current_original_scope(s);
 // Retain every actually admitted original child proof in the common
 // source meaning context before the next clause is loaded. These proofs
 // remain distinct source spans, not cross-clause variable assignments.
 super::meaning_context::observe(s,grant,c);dialogue::retain_mixed_operation_history(s);
 let independently_proved=super::objective_executive::local_proof_complete(s);
 let surface=s.responses.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join("\n");
 let delivered=super::objective_executive::verified_local_scope_delivery(s,&surface);
 let answer=std::mem::take(&mut s.answers);let responses=std::mem::take(&mut s.responses);let blocker=std::mem::take(&mut s.blocker);
 let contextual=s.compound["contextRecovery"]["actualCompletedReadOnlyContextualAnswer"]==true;let contextual_unresolved=s.compound["contextRecovery"].is_object()&&!contextual;
 let answered=phase=="done"&&independently_proved&&delivered&&!contextual_unresolved;
 let mut row=json!({"clause":clause,"meaning":s.meaning,"actualOriginalClauseOrdinal":cursor,"actualOriginalClauseScope":scope,"actualOriginalClauseLanguage":s.language,"actualAnswerTime":s.time,"actualAnswerKnowledgeRevision":s.knowledge.revision,"answer":answer,"responses":responses,"blocker":blocker,"phase":phase,"answered":answered,"actualLocalNativeProofEstablished":independently_proved,"actualExactChildSurfaceVerified":delivered,"actualPartialAnswerCommunicated":!answered&&!surface.trim().is_empty(),"actualOriginalScopeDeferred":contextual_unresolved,"actualSourceQuestionEvaluatedIndependently":!contextual_unresolved,"actualContextualRecoveryUsedActualEarlierProof":contextual,"externalEffectsAuthorized":false});
 if answered{if let Some(pin)=child_pin(&row,&s.source,original_text(s),original_offset(s)){row["actualOriginalChildProofPin"]=json!(pin);}else{row["answered"]=false.into();row["actualPartialAnswerCommunicated"]=json!(!surface.trim().is_empty());}}
 s.compound["results"].as_array_mut().ok_or("E_LANGUAGE_INVARIANT: compound results")?.push(row);s.compound.as_object_mut().map(|o|o.remove("contextRecovery"));
 if next_after_answer(s,cursor+1)?{return Ok(());}
 let mut compound=std::mem::take(&mut s.compound);if let Some(text)=compound["originalText"].as_str(){s.text=text.into();s.source_text_origin_offset=compound["originalOffset"].as_u64().unwrap_or(s.source_text_origin_offset);if let Some(language)=compound["originalLanguage"].as_str(){s.language=language.into();}}let partial=compound["mode"]=="partial-independent-read-only";let receipt=std::mem::take(&mut compound["receipt"]);let rows=std::mem::take(&mut compound["results"]);let count=receipt["clauses"].as_array().map_or(0,Vec::len);
 let records=rows.as_array().ok_or("E_LANGUAGE_INVARIANT: compound result rows")?;
 if s.language=="auto"{let languages=records.iter().filter_map(|r|r["actualOriginalClauseLanguage"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja"))).collect::<BTreeSet<_>>();if languages.len()==1{s.language=languages.iter().next().unwrap().to_string();}}
 let mut all=records.len()==count;let mut inferred=false;let mut verified=0usize;let mut evaluated=0usize;let mut unresolved=vec![];let mut original_scopes=vec![];
 for row in records{
  all&=row["answered"]==true;inferred|=row["clause"]["sourceInferredSingleMeaning"]==true;
  let question=row["clause"]["text"].as_str().unwrap_or("");if row["answered"]==true{verified+=1;}if row["actualSourceQuestionEvaluatedIndependently"]==true{evaluated+=1;}
  let texts=row["responses"].as_array().into_iter().flatten().filter_map(|r|r["text"].as_str()).filter(|v|!v.trim().is_empty()).collect::<Vec<_>>();
  let deferred=row["actualOriginalScopeDeferred"]==true;
  if row["answered"]!=true{unresolved.push(json!({"actualOriginalClauseOrdinal":row["actualOriginalClauseOrdinal"],"originalSourceText":question,"actualOriginalMeaning":row["meaning"],"status":if deferred{row["answer"]["status"].as_str().unwrap_or("original-clause-meaning-unresolved")}else{"independent-question-answer-unresolved"},"actualResponseAlreadyCommunicated":!texts.is_empty()}));}
  let source_span=json!([row["clause"]["startByte"],row["clause"]["endByte"]]);let language=row["actualOriginalClauseLanguage"].as_str().unwrap_or(&s.language);
  original_scopes.push(json!({"originalText":question,"sourceSpan":source_span,"meaning":row["meaning"],"answer":texts.join(if language=="ja"{""}else{" "}),"answerReceipt":row["answer"],"answerTime":row.get("actualAnswerTime").unwrap_or(&Value::Null),"answerKnowledgeRevision":row.get("actualAnswerKnowledgeRevision").unwrap_or(&Value::Null),"answered":row["answered"],"state":row["phase"],"answerLanguage":language,"actualOriginalScopeDeferred":deferred,"externalEffectsAuthorized":false}));
 }
 let(mut text,mut communication)=dialogue::compose_evaluated_scopes(s,&original_scopes,grant,c)?;
 if let Some(language)=communication["speechPresentation"]["homogeneousLanguage"].as_str(){s.language=language.into();}
 // Do not suggest that independently answered clauses satisfy uncertain
 // restrictions in other source clauses. The source partition remains
 // visible in the proof plan even where the partial readings are useful.
 let dependent_boundary=partial&&!all&&receipt["independentClauseScopes"]!=true&&receipt["clauses"].as_array().is_some_and(|rows|rows.iter().any(|r|r["text"].as_str().is_some_and(|v|!v.trim_end().ends_with(['?','？']))));
 if dependent_boundary&&!text.is_empty(){let prefix=match s.language.as_str(){"fr"=>"J’ai traité séparément les questions établies ; leurs liens avec les autres instructions restent incertains.","de"=>"Die belegten Fragen habe ich unabhängig beantwortet; ihr Zusammenhang mit den übrigen Anweisungen bleibt offen.","ja"=>"確認できた質問は個別に回答しました。他の条件との関係は未確定です。",_=>"I answered the established questions independently; how the other clauses constrain them remains unresolved."};let offset=prefix.len()+2;text=format!("{prefix}\n\n{text}");
  let presentation=&mut communication["speechPresentation"];if let Some(units)=presentation["exactSpeechUnits"].as_array_mut(){
   for unit in units.iter_mut(){if let Some((a,b))=unit["exactFinalAnswerUtf8Span"][0].as_u64().zip(unit["exactFinalAnswerUtf8Span"][1].as_u64()){unit["exactFinalAnswerUtf8Span"]=json!([a.saturating_add(offset as u64),b.saturating_add(offset as u64)]);}}
   units.insert(0,json!({"exactFinalAnswerUtf8Span":[0,prefix.len()],"text":prefix,"language":s.language,"communicativeFunction":"conditional-source-scope-boundary","originalClauseIndices":[],"newSpeechOrActionAuthority":false}));
  }
  presentation["finalAnswerSha256"]=json!(asterion_store::persistence::hash(text.as_bytes()));
  communication["actualIndependentSourceConstraintBoundary"]=json!({"actualText":prefix,"actualOriginalScopesNotAssumedJoint":true});
 }
 s.responses.push(json!({"text":text,"basis":"native-independent-source-proof-composition"}));
 s.meaning=json!({"act":"compound-comprehension","receipt":receipt,"actualIndependentSourceClauseEvaluation":true});
 s.interpretations=Value::Array(receipt["clauses"].as_array().into_iter().flatten().flat_map(|row|row["interpretations"].as_array().into_iter().flatten().cloned()).collect());
 s.answers=json!({"status":if !all{"compound-answered-partial"}else{"compound-answered"},"clauses":rows,"allAnswered":all,"containsSourceInferredReadings":inferred,"clauseCount":count,"actualIndependentlyEvaluatedClauseCount":evaluated,"actualIndependentlyAnsweredClauseCount":verified,"actualUnresolvedOriginalScopes":unresolved,"actualSharedCompoundCommunication":communication,"actualIndependentConstraintBoundaryCommunicated":dependent_boundary,"crossClauseVariableBindingAssumed":false,"externalEffectsAuthorized":false});s.response_meanings.clear();s.response_index=0;
 s.pending=None;s.blocker=Value::Null;s.plan=Value::Null;s.capability_plans=Value::Null;s.phase="done".into();Ok(())
}
