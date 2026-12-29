//! Turn-level realization over independently evaluated speech acts.
//! Clause receipts remain immutable. A projected answer may be expanded
//! into actual witnessed propositions, but never into a join between arms.
use super::*;

struct Utterance { indices: Vec<usize>, text: String, evidence: Value, category: &'static str, language:String }
fn sentence(text:&str)->String{
 let x=text.trim(); if x.is_empty(){return String::new();}
 if x.ends_with(['.','?','!','。','？','！']) {x.to_owned()}else{format!("{x}.")}
}
fn language(s:&Interaction,rows:&[Value])->String{
 if s.language!="auto"{return s.language.clone();}
 let known=rows.iter().filter_map(|r|r["answerLanguage"].as_str()).filter(|x|*x!="auto").collect::<BTreeSet<_>>();
 if known.len()==1{known.into_iter().next().unwrap_or("en").into()}else{rows.iter().rev().filter_map(|r|r["answerLanguage"].as_str()).find(|x|*x!="auto").unwrap_or("en").into()}
}
fn unresolved(language:&str,original:&str)->String{match language{
 "fr"=>format!("Je n'ai pas encore compris cette partie avec suffisamment de certitude : « {original} »"),
 "de"=>format!("Diesen Teil habe ich noch nicht eindeutig verstanden: „{original}“"),
 "ja"=>format!("この部分の意味はまだ確定できていません：「{original}」"),
 _=>format!("I'm not sure I've understood this part: “{original}”")
}}
fn unavailable(language:&str,original:&str)->String{match language{
 "fr"=>format!("Je n’ai pas encore pu établir la réponse à cette question : « {original} »"),
 "de"=>format!("Die Antwort auf diese Frage konnte ich noch nicht belegen: „{original}“"),
 "ja"=>format!("この質問への答えはまだ確認できていません：「{original}」"),
 _=>format!("I couldn't establish the answer to this question: “{original}”")
}}
fn plain_assertion(row:&Value)->bool{
 if row["answered"]!=true||row["meaning"]["act"]!="assert"||row["answerReceipt"]["status"]!="supported"||row["answerReceipt"]["closureComplete"]!=true||!row["answerReceipt"]["conflicts"].as_array().is_some_and(Vec::is_empty){return false;}
 // Do not swallow corrections, explanations, or additional goal outcomes in
 // a generic acknowledgment. Admit any ordinary source-proven assertion,
 // regardless of the grammatical route or the language of its generated text.
 let m=&row["meaning"];let a=&row["answerReceipt"];
 if ["purposeExplanation","revisionProposal","crossContextCorrection","historicalOwnerCorrection","eventCorrection","supersedesFact","supersedesFacts","actualPragmaticAnswerRepair","actualPragmaticQuestionRevision","actualSourceCorrection","actualSourceContextCorrection"].iter().any(|k|!m[*k].is_null())||["sourceRevisionConversationRecord","semanticTaskContinuityUpdates","goalAgendaUpdates","generalHypothesisObservationUpdates","conversationPurposeUpdates","actualConversationInterpretationInvalidations"].iter().any(|k|!a[*k].is_null()){return false;}
 let assertion_discourse=&a["actualNativeAssertionDiscourse"];if assertion_discourse["actualCommunicatedConsequencesAndContext"].as_array().is_some_and(|v|!v.is_empty())||assertion_discourse["actualSourceConflictRetained"]==true||assertion_discourse["actualReaffirmedPriorStatement"]==true||assertion_discourse["actualNativeSurfaceGaps"].as_array().is_some_and(|v|!v.is_empty()){return false;}
 if a["sourceConversationalTurnPlan"]["communicationMoves"].as_array().is_some_and(|moves|moves.len()>1){return false;}
 let claims=atoms(m).unwrap_or_default();!claims.is_empty()&&claims.iter().all(|atom|atom.validate(true).is_ok()&&a["solutions"].as_array().into_iter().flatten().flat_map(|r|r["evidence"].as_array().into_iter().flatten()).any(|w|w["atom"]==json!(atom)))&&row["originalText"].as_str().is_some_and(|x|!x.trim().is_empty())
}
fn independent_claims(row:&Value)->Option<Vec<Value>>{
 let m=&row["meaning"];let answer=&row["answerReceipt"];
 if row["answered"]!=true||m["act"]!="query"||m["explain"]==true||m["purposeExplanation"].is_object()
 ||m["openEventFrame"]["retrieveAttributedEvent"]==true||m["relativeConjunction"]==true
 ||answer["closureComplete"]!=true||answer["status"]!="supported"
 ||!answer["conflicts"].as_array().is_some_and(Vec::is_empty){return None;}
 let q=atoms(m).ok()?; if q.len()!=1||q[0].predicate.starts_with("event_")||q[0].arguments.len()>2{return None;}
 let vars=q[0].arguments.iter().flat_map(semantic::variables).collect::<BTreeSet<_>>();
 if vars.len()!=1{return None;}
 let mut claims=BTreeMap::new();let solutions=answer["solutions"].as_array()?;
 if solutions.is_empty(){return None;}
 for solution in solutions{
  let b=decode::<Bindings>(&solution["bindings"],"independent sequence answer binding").ok()?;
  let a=semantic::substitute_atom(&q[0],&b).ok()?; if a.validate(true).is_err(){return None;}
  let exact=solution["evidence"].as_array()?.iter().filter(|e|decode::<Atom>(&e["atom"],"independent sequence answer evidence").ok().as_ref()==Some(&a)).cloned().collect::<Vec<_>>();
  if exact.is_empty(){return None;}
  claims.entry(a.key()).or_insert_with(||json!({"atom":a,"originalAnswerBinding":b,"exactNativeWitnesses":exact}));
 }
 if claims.is_empty(){None}else{Some(claims.into_values().collect())}
}
fn render_independent(s:&mut Interaction,row:&Value,grant:&Value,cancel:&AtomicBool,budget:&mut u64)->Result<Option<(String,Value)>,String>{
 if crate::cognition::workspace::serialized_extent(&row["answerReceipt"])?.saturating_mul(8)>grant["memoryBytes"].as_u64().unwrap_or(64<<20){return Ok(None);}
 let Some(claims)=independent_claims(row)else{return Ok(None);};
 if (claims.len()as u64).saturating_mul(16)>*budget{return Ok(None);}
 let time:Option<i64>=if row.get("answerTime").is_some(){decode(&row["answerTime"],"source independent answer time")?}else{s.time};if time!=s.time{return Ok(None);}
 let language=row["answerLanguage"].as_str().filter(|x|*x!="auto").unwrap_or(&s.language).to_owned();let old_language=std::mem::replace(&mut s.language,language);
 let outcome=(||{let mut rendered=vec![]; let mut texts=vec![];
 for claim in claims{
  if cancel.load(Ordering::Acquire){return Ok(None);}
  let a=decode::<Atom>(&claim["atom"],"speech act proposition")?;
  // Final context may reflect a subsequent correction. Rephrase only
  // where the originally witnessed proposition is still supported; the
  // original route's answer remains intact otherwise.
  if !s.knowledge.query(&a,s.time).ok().is_some_and(|v|v["status"]=="supported"){return Ok(None);}
  *budget=budget.saturating_sub(16);
  let realization=if s.language=="en"{surface_graph::realize_atom(s,&a,grant,cancel)?}else{surface_graph::realize_multilingual(s,&a,grant,cancel)?};
  let Some(replay)=realization else{return Ok(None);};
  let Some(text)=replay["text"].as_str().filter(|v|!v.trim().is_empty())else{return Ok(None);};
  texts.push(sentence(text));rendered.push(json!({"claim":claim,"nativeRealization":replay}));
 }
 Ok(Some((texts.join(if s.language=="ja"{""}else{" "}),json!({"originalIndependentQuestion":row["meaning"],"propositions":rendered,"allWitnessedBindingsRendered":true,"otherArmsNotJoined":true}))))})();s.language=old_language;outcome
}
/// A query composed earlier in the same utterance is not automatically
/// a current answer after later source changes. The exact proof revision
/// is an independent semantic dependency, even if its old witnesses still
/// exist (new witnesses or quantified counterexamples may have appeared).
fn communicated_inquiry_update(row:&Value)->bool{row["answerReceipt"]["conversationPurposeUpdates"].as_array().is_some_and(|v|!v.is_empty())||row["answerReceipt"]["actualConversationInterpretationInvalidations"].as_array().is_some_and(|v|!v.is_empty())}
fn inquiry_scope(row:&Value)->bool{row["answered"]==true&&matches!(row["meaning"]["act"].as_str(),Some("query"|"count-query"|"alternative-query"|"scoped-quantified-query"|"source-typed-role-query"|"source-composed-scope-query"|"source-proposition-discourse-query"|"source-event-relation-query"))}
fn later_revision_transitions<'a>(row:&Value,later:&'a [Value])->Vec<&'a Value>{
 let mut revision=row["answerKnowledgeRevision"].as_str().unwrap_or("").to_owned();let mut scope=row["actualAnswerSourceRuleScopePin"].as_str().unwrap_or("").to_owned();let mut result=vec![];
 for r in later{let Some(next)=r["answerKnowledgeRevision"].as_str().filter(|v|!v.is_empty())else{continue;};if !(r["answered"]==true||r["answerReceipt"]["closureComplete"]==true||r["answerReceipt"]["status"]=="attributed-rule-retained"){continue;}
  let next_scope=r["actualAnswerSourceRuleScopePin"].as_str().unwrap_or(&scope);if next!=revision||next_scope!=scope{result.push(r);}revision=next.into();scope=next_scope.into();
 }result
}
fn requires_reassessment(_s:&Interaction,row:&Value,later:&[Value])->bool{inquiry_scope(row)&&!later_revision_transitions(row,later).is_empty()}
fn cohort_stop(s:&Interaction,rows:&[Value],start:usize,lineage:&super::revision_synthesis::TurnLineage)->usize{
 ((start+1)..rows.len()).find(|&j|lineage.involved(j)||communicated_inquiry_update(&rows[j])||requires_reassessment(s,&rows[j],&rows[j+1..])).unwrap_or(rows.len())
}
/// Every retained native inquiry family reuses its exact original scope.
/// Later child proof updates can discharge the obligation without another
/// evaluation only when source occurrence, canonical scope and final
/// proof revision all match.
fn retained_current_after_change(s:&mut Interaction,row:&Value,later:&[&Value],before:&Value,lang:&str,grant:&Value,cancel:&AtomicBool,budget:&mut u64)->Result<Option<(String,Value,bool)>,String>{
 let Some(record)=discourse_purpose::same_turn_retained_inquiry(s,row)?else{return Ok(None);};let revision=s.knowledge.revision.clone();let current_scope_pin=discourse_purpose::proof_context_pin(s)?;let scope=&record["query"];
 let mut reuse=None;
 for later_row in later.iter().rev(){for update in later_row["answerReceipt"]["conversationPurposeUpdates"].as_array().into_iter().flatten(){if update["originalQuestionIdentity"]!=record["queryIdentity"]||update["originalQuestionSource"]!=s.source||update["actualOriginalQuestionAbsoluteSpan"]!=record["actualAbsoluteOriginalSourceSpan"]||update["originalQuery"]!=*scope||update["currentKnowledgeRevision"]!=revision||update["actualCurrentSourceRuleScopePin"]!=current_scope_pin||discourse_purpose::canonical_question_outcome(&update["currentActualQueryProof"]).as_ref()!=Some(&update["currentAnswerOutcome"]){continue;}
  let plan=&update["actualSemanticResponsePlan"];let text=if plan["actualResponseLanguage"]==lang{plan["actualCurrentProjectedAnswer"].as_str().unwrap_or("").to_owned()}else{String::new()};let delivered=!text.trim().is_empty()&&later_row["answer"].as_str().is_some_and(|body|body.contains(&text));reuse=Some((update["currentActualQueryProof"].clone(),text,true,delivered));break;
 }if reuse.is_some(){break;}}
 if reuse.is_none()&&record["lastEvaluatedRevision"]==revision&&record["actualLastEvaluatedSourceRuleScopePin"]==current_scope_pin&&record["lastOutcome"]==*before{return Ok(Some((String::new(),json!({"actualExactOriginalInquiryIdentity":record["queryIdentity"],"actualCurrentKnowledgeRevision":revision,"actualRetainedOutcomeUnchanged":true}),false)));}
 if reuse.is_none()&&*budget>0{
  let mut local=grant.clone();local["work"]=json!(*budget);let old_work=s.total_work;let old_lang=std::mem::replace(&mut s.language,lang.into());let result=discourse_purpose::replay_same_turn_inquiry(s,&record,&local,cancel);s.language=old_lang;let charged=s.total_work.saturating_sub(old_work);s.total_work=old_work;
  let evaluated=match result{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>None,Err(e)=>return Err(e)};
  if let Some(evaluated)=evaluated{let used=evaluated["progress"]["workThisGrant"].as_u64().unwrap_or(charged).max(charged).max(1);*budget=budget.saturating_sub(used);reuse=Some((evaluated["answer"].clone(),evaluated["response"].as_str().unwrap_or("").to_owned(),false,false));}else{*budget=budget.saturating_sub(charged.max(1));}
 }
 let Some((current,mut text,reused,delivered))=reuse else{return Ok(None);};let Some(now)=discourse_purpose::canonical_question_outcome(&current)else{return Ok(None);};
 let mut receipt=json!({"actualExactOriginalInquiryIdentity":record["queryIdentity"],"actualOriginalInquiryScope":scope,"exactOriginalAnswerTime":record["originalTime"],"actualCurrentKnowledgeRevision":revision,"actualCurrentProofFromLaterClauseReused":reused,"actualEarlierAnswerOutcome":before,"currentIndependentProof":current,"actualCompleteOriginalQuestionReevaluation":true,"originalHistoricalAnswerNotCurrentClaim":true,"actualLaterMutationSourceSpans":later.iter().map(|r|&r["sourceSpan"]).collect::<Vec<_>>()});
 if now==*before{return Ok(Some((String::new(),receipt,false)));}
 if delivered{receipt["actualExactUpdatedAnswerAlreadyCommunicatedInLaterOriginalClause"]=json!(true);let note=match lang{"fr"=>"La réponse à cette première question est mise à jour par la correction ci-dessous.","de"=>"Die Antwort auf diese erste Frage wird durch die nachfolgende Berichtigung aktualisiert.","ja"=>"この最初の質問への答えは後の訂正によって更新されています。",_=>"The answer to this earlier question is updated by the later correction."};return Ok(Some((note.into(),receipt,true)));}
 if text.is_empty(){if scope["act"]=="scoped-quantified-query"{text=discourse_purpose::quantified_reassessment_surface(&current,lang).unwrap_or_default();}
  else if scope["exactNativeQueryScopeVerified"]==true{let mut local=grant.clone();local["work"]=json!(*budget);let old=std::mem::replace(&mut s.language,lang.into());let result=discourse_purpose::corrected_question_response(s,row["originalText"].as_str().unwrap_or(""),scope,&row["answerReceipt"],&current,lang,&local,cancel);s.language=old;let(t,plan)=result?;text=t;receipt["actualCorrectedQuestionResponsePlan"]=plan;}
  else{
   // A selected later proof in a different language may be semantically
   // exact yet lack a verified re-expression. Ask the same native scoped
   // renderer rather than relabel the other language or flatten its scope.
   if *budget==0{return Ok(None);}let mut local=grant.clone();local["work"]=json!(*budget);let old_work=s.total_work;let old_lang=std::mem::replace(&mut s.language,lang.into());let result=discourse_purpose::replay_same_turn_inquiry(s,&record,&local,cancel);s.language=old_lang;let charged=s.total_work.saturating_sub(old_work);s.total_work=old_work;
   let evaluated=match result{Ok(Some(v))=>v,Ok(None)=>{*budget=budget.saturating_sub(charged.max(1));return Ok(None);},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{*budget=budget.saturating_sub(charged.max(1));return Ok(None);},Err(e)=>return Err(e)};
   *budget=budget.saturating_sub(evaluated["progress"]["workThisGrant"].as_u64().unwrap_or(charged).max(charged).max(1));
   if discourse_purpose::canonical_question_outcome(&evaluated["answer"]).as_ref()!=Some(&now){return Ok(None);}text=evaluated["response"].as_str().unwrap_or("").to_owned();receipt["actualExactSameScopeReexpressedUnderOriginalLanguage"]=json!(true);
  }}
 if text.trim().is_empty(){return Ok(None);}
 let lead=match lang{"fr"=>"Après les nouvelles informations :","de"=>"Nach den neuen Angaben:","ja"=>"新しい情報を反映すると：",_=>"With the later information:"};Ok(Some((format!("{lead} {text}"),receipt,true)))
}
fn changed_since_answer(s:&mut Interaction,row:&Value,later:&[Value],lang:&str,grant:&Value,cancel:&AtomicBool,budget:&mut u64)->Result<Option<(String,Value)>,String>{
 if !requires_reassessment(s,row,later){return Ok(None);}let later_mutations=later_revision_transitions(row,later);
 let time:Option<i64>=if row.get("answerTime").is_some(){decode(&row["answerTime"],"original independent answer time")?}else{s.time};
 let exact=discourse_purpose::exact_query_descriptor(&row["meaning"],&row["answerReceipt"]);let before=discourse_purpose::canonical_question_outcome(&row["answerReceipt"]);
 if let Some(before)=before.as_ref(){if let Some((text,proof,changed))=retained_current_after_change(s,row,&later_mutations,before,lang,grant,cancel,budget)?{return Ok(Some((if changed{text}else{row["answer"].as_str().unwrap_or("").to_owned()},proof)));}}
 // If the exact original scope cannot be safely replayed, do not imply
 // the old result remains current. Preserve its substantive content as
 // an explicitly earlier answer, plus any actually rechecked contradiction.
 let mut changed=vec![];let mut seen=BTreeSet::new();let mut complete_witnesses=true;
 for witness in row["answerReceipt"]["solutions"].as_array().into_iter().flatten().flat_map(|r|r["evidence"].as_array().into_iter().flatten()){
  let Ok(atom)=decode::<Atom>(&witness["atom"],"earlier exact answer witness")else{complete_witnesses=false;continue;};if !seen.insert(atom.key()){continue;}if *budget==0{complete_witnesses=false;break;}*budget-=1;let current=s.knowledge.query(&atom,time)?;
  if current["closureComplete"]!=true{complete_witnesses=false;}else if current["status"]!="supported"{changed.push(json!({"originalWitness":witness,"currentProof":current}));}
 }
 // A fully grounded original supported query has no undiscovered answer
 // bindings. If all its original exact propositions are still supported
 // at the same time, no new qualification is needed.
 if changed.is_empty()&&complete_witnesses&&!seen.is_empty()&&row["answerReceipt"]["status"]=="supported"&&exact.as_ref().and_then(|q|decode::<Vec<Atom>>(&q["atoms"],"grounded original scope").ok()).is_some_and(|atoms|!atoms.is_empty()&&atoms.iter().all(|a|a.validate(true).is_ok()&&seen.contains(&a.key()))){return Ok(None);}
 let old=row["answer"].as_str().unwrap_or("").trim();let altered=!changed.is_empty();
 let text=match (lang,altered){
 ("fr",true)=>format!("Dans le contexte précédent : {old} Une partie n’est plus confirmée ; il reste à revérifier la question complète."),
 ("fr",false)=>format!("Dans le contexte précédent : {old} Je n’ai pas encore revérifié ce résultat après les nouvelles informations."),
 ("de",true)=>format!("Im früheren Kontext: {old} Ein Teil wird nicht mehr gestützt; die vollständige Frage ist noch nicht erneut geprüft."),
 ("de",false)=>format!("Im früheren Kontext: {old} Nach den neuen Angaben habe ich dieses Ergebnis noch nicht vollständig überprüft."),
 ("ja",true)=>format!("先ほどの文脈では、{old} 現在の証拠では一部が確認できません。質問全体は再検証していません。"),
 ("ja",false)=>format!("先ほどの文脈では、{old} 新しい情報を踏まえた再検証はまだ完了していません。"),
 (_,true)=>format!("In the earlier context: {old} Part is no longer supported; I haven't yet rechecked the full question."),
 _=>format!("In the earlier context: {old} I haven't yet rechecked that result after the new information.")
 };
 Ok(Some((text,json!({"originalHistoricalAnswerNotCurrentClaim":true,"actualOriginalEarlierAnswerPreserved":old,"originalWitnessRechecks":changed,"actualAllEarlierWitnessesRechecked":complete_witnesses,"completeOriginalQuestionReevaluationEstablished":false,"actualOriginalExactQuestionScopeRetained":exact,"actualLaterMutationSourceSpans":later_mutations.iter().map(|r|&r["sourceSpan"]).collect::<Vec<_>>(),"actualCurrentKnowledgeRevision":s.knowledge.revision}))))
}
/// Independent scoped inquiries may share a communicative paragraph,
/// but never merge their role tuples. The child answer itself must be
/// exactly the verified complete structured projection (no lost proof
/// explanation, correction, contradiction, or unresolved qualifier).
/// A quiet acknowledgment is appropriate for source statements which
/// have already been independently interpreted and retained and produced
/// no additional communicative obligation. Do not echo each original
/// sentence, and do not swallow a newly derived consequence or correction.
fn quiet_assertion_ack(s:&Interaction,row:&Value,budget:&mut u64,c:&AtomicBool)->Option<Value>{
 if !plain_assertion(row)||row["answerReceipt"]["actualNativeAssertionDiscourse"]["actualAcknowledgmentOnly"]!=true||row["answerTime"]!=json!(s.time){return None;}let discourse=&row["answerReceipt"]["actualNativeAssertionDiscourse"];if discourse["schema"]!="asterion.control.native-assertion-discourse/1"{return None;}
 let Some((a,b))=row["sourceSpan"][0].as_u64().zip(row["sourceSpan"][1].as_u64())else{return None;};if s.text.get(a as usize..b as usize)!=row["originalText"].as_str(){return None;}let assertions=atoms(&row["meaning"]).ok()?;let roots=discourse["actualCurrentOwnerAssertionRoots"].as_array()?;if roots.len()!=assertions.len()||!s.knowledge.query_complete(&assertions){return None;}
 let mut exact=vec![];for atom in assertions{let id=owner_statement_id(&s.source,&atom).ok()?;if !roots.iter().any(|r|r["fact_id"]==id&&r["atom"]==json!(atom)){return None;}let mut at=0usize;let mut witness=None;while let Some(slot)=s.knowledge.next_query_candidate(&atom,at){if *budget==0||c.load(Ordering::Acquire){return None;}*budget-=1;at=slot.saturating_add(1);let Some(b)=s.knowledge.beliefs.get(slot).and_then(Option::as_ref).filter(|b|!b.epistemic.conditional()&&b.valid.contains(s.time))else{continue;};if b.atom==atom.opposite(){return None;}if b.atom==atom&&b.rule.is_none()&&b.bases.contains(&id)&&b.sources.contains(&s.source){witness=Some(json!({"actualCurrentOwnerFactId":id,"atom":atom,"belief":b.id,"sources":b.sources}));}}
  exact.push(witness?);
 }
 Some(json!({"actualOriginalSource":s.source,"actualOriginalScopeSpan":row["sourceSpan"],"actualExactOwnerStatements":exact,"actualOriginalAnswerReceiptDigest":digest("control.source-sequence-answer",&row["answerReceipt"]).ok()?,"actualNoAdditionalCommunicativeObligation":true}))
}
fn scoped_tuple_arm(s:&Interaction,row:&Value,language:&str)->Option<Value>{
 let answer=&row["answerReceipt"];let proof=&answer["actualScopedPredicationProof"];let presentation=&proof["actualStructuredAnswerPresentation"];
 if row["answered"]!=true||row["meaning"]["act"]!="query"||row["answerLanguage"]!=language||row["answerKnowledgeRevision"]!=s.knowledge.revision||row["answerTime"]!=json!(s.time)||answer["status"]!="supported"||answer["closureComplete"]!=true||answer["absenceIsFalse"]!=false||!answer["conflicts"].as_array().is_some_and(Vec::is_empty)||proof["actualCompleteScopeAssignmentSearch"]!=true||proof["actualOriginalSourceKnowledgeRevision"]!=s.knowledge.revision||presentation["schema"]!="asterion.control.native-scoped-answer-presentation/1"||presentation["actualBindingTupleAssociationPreserved"]!=true||presentation["actualNoCrossTupleBindingJoin"]!=true||presentation["actualOriginalQuery"]!=row["meaning"]["atoms"][0]||row["answer"]!=presentation["text"]{return None;}
 let Some((a,b))=row["sourceSpan"][0].as_u64().zip(row["sourceSpan"][1].as_u64())else{return None;};if s.text.get(a as usize..b as usize)!=row["originalText"].as_str(){return None;}
 let categories=presentation["actualAnswerCategories"].as_array()?;let [category]=categories.as_slice()else{return None;};if category["kind"]!="supported"||!category["rows"].as_array().is_some_and(|v|v.iter().all(|r|r["actualAllValuesNaturallyExpressed"]==true)){return None;}
 let tuples=category["rows"].as_array()?.iter().map(|r|r["actualOriginalBindingTuple"].to_string()).collect::<BTreeSet<_>>();let answers=answer["solutions"].as_array()?.iter().map(|r|r["bindings"].to_string()).collect::<BTreeSet<_>>();if tuples.is_empty()||tuples!=answers{return None;}
 let body=category["rows"].as_array()?.iter().map(|r|r["text"].as_str().filter(|v|!v.is_empty())).collect::<Option<Vec<_>>>()?;
 Some(json!({"actualOriginalIndependentQuery":presentation["actualOriginalQuery"],"actualOriginalRequestedRoles":presentation["actualOriginalRequestedRoles"],"actualExactSourceAnswerGroups":category["rows"],"actualRequestedRelationLabel":presentation["actualRequestedRelationLabel"],"actualOriginalQuestionSourceSpan":row["sourceSpan"],"actualOriginalQuestionText":row["originalText"],"actualSourceKnowledgeRevision":s.knowledge.revision,"actualOriginalScopeAnswerDigest":digest("control.source-sequence-answer",answer).ok()?,"actualBody":body}))
}
fn scoped_tuple_cohort(s:&Interaction,rows:&[Value],start:usize,stop:usize,maximum_memory:u64,budget:&mut u64,c:&AtomicBool)->Result<Option<(usize,String,String,Value)>,String>{
 let language=rows[start]["answerLanguage"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")).unwrap_or(&s.language).to_owned();let mut arms=vec![];let mut extent=0u64;let mut at=start;
 while at<stop&&*budget>0&&!c.load(Ordering::Acquire){
  let Some(arm)=scoped_tuple_arm(s,&rows[at],&language)else{break;};let charge=1u64.saturating_add(arm["actualExactSourceAnswerGroups"].as_array().map(Vec::len).unwrap_or(0)as u64);if charge>*budget{break;}
  let growth=crate::cognition::workspace::serialized_extent(&arm)?.saturating_mul(8);if extent.saturating_add(growth)>maximum_memory/4{break;}extent+=growth;*budget-=charge;arms.push(arm);at+=1;
 }
 if arms.len()<2{return Ok(None);}let mut counts=BTreeMap::<String,usize>::new();for a in &arms{let key=a["actualRequestedRelationLabel"].as_str().unwrap_or("").to_owned();*counts.entry(key).or_default()+=1;}
 let header=match language.as_str(){"fr"=>"D’après les énoncés correspondants :", "de"=>"Den passenden Aussagen zufolge:", "ja"=>"一致する元の記述から分かる内容：",_=>"According to the matching statements:"};
 let mut blocks=vec![header.to_owned()];let mut actual=vec![];for arm in arms{let relation=arm["actualRequestedRelationLabel"].as_str().unwrap_or("");let heading=if relation.is_empty()||counts.get(relation).copied().unwrap_or(0)>1{arm["actualOriginalQuestionText"].as_str().unwrap_or(relation)}else{relation};let body=arm["actualBody"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();let text=if body.len()==1{format!("• {heading}: {}",body[0])}else{format!("• {heading}:
{}",body.iter().map(|v|format!("  • {v}")).collect::<Vec<_>>().join("
"))};blocks.push(text.clone());actual.push(json!({"actualOriginalIndependentScope":arm,"actualDisambiguatingOriginalScopeLabel":heading,"actualCompleteAnswerTupleText":text,"actualNoCrossScopeBindingJoin":true}));}
 Ok(Some((at,language,blocks.join("
"),json!({"actualStructuredScopedAnswerCohort":actual,"actualEveryOriginalTupleAndScopeRetained":true,"actualSharedSourceAttributionNotSemanticJoin":true,"actualSameCurrentKnowledgeRevision":s.knowledge.revision}))))
}
/// Retain exact independently qualified source-language spans inside an
/// unchanged child answer. A mixed-language child is not silently relabeled
/// as the outer turn language. If later composition changes the original
/// span beyond verification, preserve the displayed answer and mark that
/// language presentation unresolved rather than guessing from the glyphs.
#[derive(Clone,PartialEq,Eq)]
struct SpeechPart{a:usize,b:usize,locale:String,verified:bool,source_surface:Option<String>}
fn speech_part(part:&Value,original:&str,all_verified:bool)->Option<SpeechPart>{
 let a=usize::try_from(part["exactFinalAnswerUtf8Span"][0].as_u64()?).ok()?;let b=usize::try_from(part["exactFinalAnswerUtf8Span"][1].as_u64()?).ok()?;let text=original.get(a..b).filter(|_|a<b)?;let locale=part["language"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja"))?;
 if part["text"]!=text{return None;}let verified=part["actualOriginalLanguageVerified"]!=false&&(all_verified||part["actualOriginalLanguageVerified"]==true);
 let surface=if verified{None}else{let pin=part["actualSourceSurfaceOriginDigest"].as_str().filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit()))?;if part["actualSourceSurfacePronunciationContextOnly"]!=true||part["actualExactSourceSpanSha256"]!=asterion_store::persistence::hash(text.as_bytes()){return None;}Some(pin.to_owned())};
 Some(SpeechPart{a,b,locale:locale.into(),verified,source_surface:surface})
}
fn complete_speech_parts(parts:&[Value],original:&str,all_verified:bool)->Option<Vec<SpeechPart>>{
 let mut previous=0usize;let mut result=vec![];for part in parts{let p=speech_part(part,original,all_verified)?;if p.a<previous||!original.get(previous..p.a)?.trim().is_empty(){return None;}previous=p.b;result.push(p);}if result.is_empty()||!original.get(previous..)?.trim().is_empty(){return None;}Some(result)
}
fn speech_parts(unit:&Utterance,rows:&[Value])->(Vec<SpeechPart>,bool){
 let generated=|a,b|SpeechPart{a,b,locale:unit.language.clone(),verified:true,source_surface:None};
 // A synthesized cohort's independently generated exact spans already bind
 // its whole surface. Retain each span's proof, never infer from glyphs.
 if let Some(parts)=unit.evidence["actualExactCohortSpeechUnits"].as_array(){
  if unit.evidence["actualCohortSpeechTextSha256"]!=asterion_store::persistence::hash(unit.text.as_bytes()){return(vec![],false);}
  return complete_speech_parts(parts,&unit.text,true).map(|p|(p,true)).unwrap_or((vec![],false));
 }
 let omitted=unit.evidence["actualWholeTurnSupersessionLineage"].as_array().into_iter().flatten().filter_map(|r|r["actualEarlierClauseOrdinal"].as_u64().map(|v|v as usize)).collect::<BTreeSet<_>>();
 let mut spans=BTreeMap::<(usize,usize),SpeechPart>::new();let mut mixed=false;let mut valid=true;
 for i in unit.indices.iter().filter(|&&i|!omitted.contains(&i)){let Some(row)=rows.get(*i)else{continue;};let answer=&row["answerReceipt"];let direct=&answer["actualNativeDiscourseSpeechPresentation"];let fallback=&answer["actualResumableProofDiscourseProgram"]["speechPresentation"];
  let presentation=[direct,fallback,&answer["coherentTurnRealization"]["speechPresentation"],&answer["actualSharedCompoundCommunication"]["speechPresentation"]].into_iter().find(|r|r["schema"]=="asterion.control.exact-native-discourse-speech-presentation/1"&&(r["mixedLanguage"]==true||r["homogeneousLanguage"].as_str().is_some_and(|locale|locale!=unit.language))).unwrap_or(direct);
  if presentation["mixedLanguage"]!=true&&!presentation["homogeneousLanguage"].as_str().is_some_and(|locale|locale!=unit.language){continue;}mixed=true;
  let Some(original)=row["answer"].as_str().filter(|v|!v.is_empty())else{valid=false;continue;};if presentation["schema"]!="asterion.control.exact-native-discourse-speech-presentation/1"||presentation["finalAnswerSha256"]!=asterion_store::persistence::hash(original.as_bytes())||presentation["sharedConversationIdentityPreserved"]!=true||presentation["playbackAuthorized"]!=false||(presentation["actualAllSourceLanguageSpansVerified"]!=true&&presentation["actualExactLanguageOrExplicitPronunciationContextCoverage"]!=true){valid=false;continue;}
  let Some(parts)=presentation["exactSpeechUnits"].as_array().and_then(|v|complete_speech_parts(v,original,presentation["actualAllSourceLanguageSpansVerified"]==true))else{valid=false;continue;};let positions=unit.text.match_indices(original).map(|(i,_)|i).collect::<Vec<_>>();if positions.is_empty(){valid=false;continue;}
  for offset in positions{for p in &parts{let mut p=p.clone();p.a+=offset;p.b+=offset;if spans.insert((p.a,p.b),p.clone()).is_some_and(|old|old!=p){valid=false;}}}
 }
 if !mixed{return (vec![generated(0,unit.text.len())],true);}if !valid{return(vec![],false);}let mut result=vec![];let mut position=0;for((a,b),part)in spans{if a<position||unit.text.get(a..b).is_none(){return(vec![],false);}if a>position{result.push(generated(position,a));}result.push(part);position=b;}if position<unit.text.len(){result.push(generated(position,unit.text.len()));}(result,true)
}
pub(super) fn compose(s:&mut Interaction,rows:&[Value],grant:&Value,cancel:&AtomicBool)->Result<(String,Value),String>{
 let lang=language(s,rows);let initial_work=s.total_work;let old_language=std::mem::replace(&mut s.language,lang.clone());let synthesis=super::subgoal_synthesis::compose(s,rows,grant,cancel);s.language=old_language;let synthesis=synthesis?;
 if let Some((_,whole,_))=synthesis.as_ref(){if whole["actualJointRouteSearchContinuationPending"]==true{return Ok((String::new(),json!({"actualJointRouteSearchContinuationPending":true,"actualWholeTurnSemanticSubgoalPlan":whole,"actualAlreadyEvaluatedOriginalClausesRetained":true,"externalEffectsAuthorized":false})));}}
 let mut units=Vec::<Utterance>::new();let mut i=0;let physical=grant["work"].as_u64().unwrap_or(0).saturating_sub(s.total_work.saturating_sub(initial_work));let reassess_initial=physical/2;let mut reassess_budget=reassess_initial;let joint_initial=physical.saturating_sub(reassess_initial);let mut joint_budget=joint_initial;let mut previous_joint_miss=None;
 let lineage=super::revision_synthesis::whole_turn(s,rows,grant["memoryBytes"].as_u64().unwrap_or(64<<20),&mut joint_budget,cancel)?;
 while i<rows.len(){
  let row=&rows[i];
  if lineage.suppressed(i){i+=1;continue;}
  if let Some(effect)=lineage.effects.get(&i){if !effect.inquiry&&!effect.changed.is_empty(){
   let language=row["answerLanguage"].as_str().filter(|v|*v!="auto").unwrap_or(&lang).to_owned();let mut unchanged=row.clone();let retained=super::atoms(&row["meaning"])?.into_iter().filter(|a|!effect.changed.contains(&a.key())).collect::<Vec<_>>();unchanged["meaning"]["atoms"]=json!(retained);
   let actual=if !retained.is_empty(){super::proof_synthesis::assertion_arm(s,&unchanged,i,grant,cancel,&mut joint_budget)?}else{None};
   let (text,mut evidence)=if let Some(arm)=actual{let(text,evidence)=super::proof_synthesis::combine(s,vec![arm],grant,cancel,&mut joint_budget)?;let intro=match language.as_str(){"fr"=>"J’ai aussi retenu les éléments inchangés :","de"=>"Die unveränderten Angaben habe ich ebenfalls festgehalten:","ja"=>"変更されていない内容も把握しています。",_=>"I've also retained the unchanged information:"};(format!("{intro} {text}"),evidence)}else{let original=row["originalText"].as_str().unwrap_or("");let text=match language.as_str(){"fr"=>format!("Votre première formulation était « {original} ». Une partie a été corrigée ensuite."),"de"=>format!("Ihre frühere Formulierung lautete „{original}“. Ein Teil davon wurde anschließend berichtigt."),"ja"=>format!("当初は「{original}」と述べられましたが、一部は後で訂正されています。"),_=>format!("Your earlier statement was “{original}”. Part of it was subsequently corrected.")};(text,json!({"earlierOriginalStatementOnlyHistorical":true,"actualUnchangedClaimsNotFullyRealized":true}))};
   evidence["actualOriginalPartialSupersession"]=json!({"changedOriginalPropositionKeys":effect.changed,"unchangedOriginalAtoms":retained,"exactSourceRevisionLinks":effect.links,"actualLaterClauseOrdinal":effect.target,"earlierObsoleteClaimsNotPresentedAsCurrent":true});units.push(Utterance{indices:vec![i],text,evidence,category:"native-partially-revised-source-statement",language});i+=1;continue;
  }}
  if !lineage.involved(i)&&!communicated_inquiry_update(row)&&!requires_reassessment(s,row,&rows[i+1..])&&joint_budget>0{let stop=cohort_stop(s,rows,i,&lineage);if let Some((end,language,text,evidence))=scoped_tuple_cohort(s,rows,i,stop,grant["memoryBytes"].as_u64().unwrap_or(64<<20),&mut joint_budget,cancel)?{units.push(Utterance{indices:(i..end).collect(),text,evidence,category:"native-structured-scoped-answer-cohort",language});i=end;continue;}}
  // Complete native proof programs, acquired definitions and correction
  // consequences can supply actual semantic dependencies between separate
  // question arms. Preserve every original scope; share only an actually
  // identical proof step or independently verified original definition.
  if !lineage.involved(i)&&!communicated_inquiry_update(row)&&!requires_reassessment(s,row,&rows[i+1..])&&joint_budget>0{
   let stop=cohort_stop(s,rows,i,&lineage);
   if let Some((end,language,text,evidence))=super::semantic_cohort::compose(s,rows,i,stop,grant,cancel,&mut joint_budget)?{
    units.push(Utterance{indices:(i..end).collect(),text,evidence,category:"native-coherent-semantic-cohort",language});i=end;continue;
   }
  }
  let is_plain=plain_assertion(row);
  if let Some((end,text,evidence))=if lineage.involved(i){None}else{super::revision_synthesis::consecutive(s,rows,i,is_plain)?}{
   let language=rows[end]["answerLanguage"].as_str().filter(|v|*v!="auto").unwrap_or(&lang).to_owned();
   units.push(Utterance{indices:(i..=end).collect(),text,evidence,category:"native-current-revision-chain",language});i=end+1;continue;
  }
  if is_plain&&!lineage.involved(i)&&rows[i]["answerReceipt"]["actualNativeAssertionDiscourse"]["actualAcknowledgmentOnly"]==true{
   let start=i;let language=rows[i]["answerLanguage"].as_str().filter(|v|*v!="auto").unwrap_or(&lang).to_owned();let mut acknowledged=vec![];
   while i<rows.len()&&!lineage.involved(i)&&rows[i]["answerLanguage"].as_str().filter(|v|*v!="auto").unwrap_or(&lang)==language{let Some(proof)=quiet_assertion_ack(s,&rows[i],&mut joint_budget,cancel)else{break;};acknowledged.push(proof);i+=1;}
   if !acknowledged.is_empty(){let text=if acknowledged.len()==1{rows[start]["answer"].as_str().unwrap_or("").to_owned()}else{match language.as_str(){"fr"=>"Compris, j’ai retenu ces éléments.","de"=>"Verstanden, ich habe diese Angaben festgehalten.","ja"=>"わかりました。これらの内容を保持しました。",_=>"Got it. I've retained those statements."}.into()};units.push(Utterance{indices:(start..i).collect(),text,evidence:json!({"actualEverySourceStatementAcknowledged":acknowledged,"actualCurrentProofScopesIndependentlyRetained":true,"actualOriginalStatementsNotNeedlesslyRepeated":true,"actualNoNewWorldObservation":true}),category:"native-quiet-source-acknowledgment",language});continue;}
  }
  if is_plain{
   let start=i;let language=rows[i]["answerLanguage"].as_str().filter(|v|*v!="auto").unwrap_or(&lang).to_owned();let mut reflected=vec![];
   while i<rows.len()&&!lineage.involved(i)&&plain_assertion(&rows[i])&&rows[i]["answerLanguage"].as_str().filter(|v|*v!="auto").unwrap_or(&lang)==language{
    if let Some(arm)=super::proof_synthesis::assertion_arm(s,&rows[i],i,grant,cancel,&mut joint_budget)?{reflected.push(arm);i+=1;}else{break;}
   }
   if !reflected.is_empty(){let(text,mut evidence)=super::proof_synthesis::combine(s,reflected,grant,cancel,&mut joint_budget)?;let intro=match language.as_str(){"fr"=>"J’ai bien retenu ces éléments :", "de"=>"Ich habe festgehalten:", "ja"=>"次の内容を把握しました。", _=>"I've noted the following:"};evidence["actualOwnerStatementAcknowledgmentNotIndependentObservation"]=json!(true);evidence["actualAllOriginalOwnerPropositionsRealized"]=json!(true);units.push(Utterance{indices:(start..i).collect(),text:format!("{intro} {text}"),evidence,category:"native-owner-statement-reflection",language});continue;}
   // An incomplete surface budget or later contradiction does not make
   // the original admitted assertion disappear. Preserve its own answer,
   // separately attributed, without a generic acknowledgment replacing
   // neighboring unreflected statements.
   let row=&rows[i];let original=row["originalText"].as_str().unwrap_or("");let text=row["answer"].as_str().filter(|v|!v.trim().is_empty()).unwrap_or(original).to_owned();units.push(Utterance{indices:vec![i],text,evidence:json!({"actualAttributedSourceStatement":original,"originalRouteTextPreserved":true,"actualNativeReflectionUnavailable":true,"notIndependentObservation":true}),category:"acknowledgment",language});i+=1;continue;
  }
  // Every original complete answer arm is a separate proof. Reuse its
  // native surfaces and aggregate exact shared claims across contiguous
  // arms in the same language/time context, not question-text echoes.
  if joint_budget>0&&!lineage.involved(i)&&!communicated_inquiry_update(row)&&!requires_reassessment(s,row,&rows[i+1..])&&previous_joint_miss!=Some(i){
   if let Some(first)=super::proof_synthesis::arm(s,row,i,grant,cancel,&mut joint_budget)?{
    let start=i;let language=first.language.clone();let mut arms=vec![first];i+=1;
    while i<rows.len()&&!lineage.involved(i)&&!communicated_inquiry_update(&rows[i])&&!requires_reassessment(s,&rows[i],&rows[i+1..])&&joint_budget>0&&rows[i]["answerLanguage"].as_str()==Some(language.as_str()){
     match super::proof_synthesis::arm(s,&rows[i],i,grant,cancel,&mut joint_budget)?{Some(arm)=>{arms.push(arm);i+=1;},None=>{previous_joint_miss=Some(i);break;}}
    }
    let (text,evidence)=super::proof_synthesis::combine(s,arms,grant,cancel,&mut joint_budget)?;
    units.push(Utterance{indices:(start..i).collect(),text,evidence,category:"native-shared-proof-answer",language});continue;
   }
  }
  let arm_language=row["answerLanguage"].as_str().filter(|v|*v!="auto").unwrap_or(&lang).to_owned();
  let original=row["originalText"].as_str().unwrap_or("");
  let answer=row["answer"].as_str().filter(|t|!t.trim().is_empty());
  let synthesized=if joint_budget>=16{render_independent(s,row,grant,cancel,&mut joint_budget)?}else{None};
  let (mut text,mut evidence,category)=match (synthesized,answer){
   (Some((t,r)),_) if !t.is_empty()=>(t,r,"independent-answer"),
   (_,Some(t))=>(t.to_owned(),json!({"originalRouteReceiptDigest":digest("control.source-sequence-answer",&row["answerReceipt"]).ok(),"originalRouteTextPreserved":true}),"native-response"),
   _=>{let established=row["meaning"]["act"].as_str().is_some()&&row["actualOriginalScopeDeferred"]!=true;(if established{unavailable(&arm_language,original)}else{unresolved(&arm_language,original)},json!({"originalSourceReadingUnresolved":!established,"actualKnownQuestionAnswerUnresolved":established}),"unresolved")},
  };
  if let Some((note,rechecked))=changed_since_answer(s,row,&rows[i+1..],&arm_language,grant,cancel,&mut reassess_budget)?{text=note;evidence["subsequentCorrectionRevalidation"]=rechecked;}
  units.push(Utterance{indices:vec![i],text,evidence,category,language:arm_language});i+=1;
 }
 s.total_work=s.total_work.saturating_add(joint_initial.saturating_sub(joint_budget)).saturating_add(reassess_initial.saturating_sub(reassess_budget));
 // The independent child receipts are not the complete mixed-intent
 // response. Where native goals exist, independently verify a whole-turn
 // conditional route and actual current dependencies before synthesis.
 let mut semantic_subgoals=Value::Null;
 if let Some((text,whole,indices))=synthesis{if !text.is_empty(){units.push(Utterance{indices,text,evidence:json!({"actualSemanticSubgoalPlanDigest":digest("control.whole-turn-semantic-subgoals",&whole)?,"additionalJointInferenceVerifiedSeparately":true}),category:"whole-turn-subgoal-synthesis",language:lang.clone()});}semantic_subgoals=whole;}
 // Superseded original scopes have a single current presentation anchor,
 // even if an unrelated independent clause separates them. Their original
 // source/answer receipts remain available for the whole turn.
 let mut attached=BTreeSet::new();for unit in &mut units{let anchors=unit.indices.clone();for anchor in anchors{let Some(old)=lineage.incoming.get(&anchor)else{continue;};let mut links=vec![];let mut changed_inquiry=false;for &j in old{if !attached.insert(j){continue;}let Some(effect)=lineage.effects.get(&j)else{continue;};changed_inquiry|=effect.inquiry;unit.indices.push(j);links.push(json!({"actualEarlierClauseOrdinal":j,"actualCurrentPresentationAnchor":anchor,"actualOriginalAnswerReceiptDigest":digest("control.source-sequence-answer",&rows[j]["answerReceipt"])? ,"actualExactSourceRevisionLinks":effect.links,"actualSupersededInquiry":effect.inquiry}));}if links.is_empty(){continue;}
  unit.indices.sort();unit.indices.dedup();unit.evidence["actualWholeTurnSupersessionLineage"]=json!(links);unit.evidence["obsoleteOriginalAnswersNotPresentedAsCurrent"]=json!(true);
  if changed_inquiry{let intro=match unit.language.as_str(){"fr"=>"Pour la question corrigée :","de"=>"Zur berichtigten Frage:","ja"=>"訂正後の質問について：",_=>"For the revised question:"};unit.text=format!("{intro} {}",unit.text);unit.category="native-revised-inquiry-answer";}
 }}
 // Only grammar-complete independently replayed clauses are connected
 // into one paragraph. Original explanations, corrections and ambiguity
 // retain their own paragraph and semantic boundary.
 // Native source replay already yielded complete independent clauses.
 // Compose only adjacent singleton semantic answers with a source-backed
 // common participant, identical output language and no later revisions.
 let mut compact=Vec::<Utterance>::new();
 for next in units{let paired=if let Some(prior)=compact.last_mut(){if prior.category=="independent-answer"&&next.category=="independent-answer"&&prior.language=="en"&&next.language=="en"&&prior.indices.len()==1&&!prior.evidence["subsequentCorrectionRevalidation"].is_object()&&!next.evidence["subsequentCorrectionRevalidation"].is_object(){
  let left=prior.evidence["propositions"].as_array();let right=next.evidence["propositions"].as_array();
  if let (Some(l),Some(r))=(left,right){if let ([a],[b])=(l.as_slice(),r.as_slice()){if let Some(surface)=surface_graph::coordinate_independent(s,a,b,grant,cancel)?{
   prior.text=surface["text"].as_str().unwrap_or(&prior.text).to_owned();prior.indices.extend(next.indices.iter().copied());prior.evidence=json!({"independentSurfaceCoordination":surface,"originalIndependentReceipts":[prior.evidence,next.evidence],"semanticJoining":false});true
  }else{false}}else{false}}else{false}
 }else{false}}else{false};if !paired{compact.push(next);}}
 let mut output=String::new();let mut plan=vec![];let mut speech=vec![];let mut paragraph=0usize;let mut previous:Option<(&str,String)>=None;
 let mut languages=BTreeSet::new();let mut speech_verified=true;let mut speech_coverage=true;
 for u in compact{let continuation=matches!(u.category,"independent-answer"|"native-shared-proof-answer")&&previous.as_ref().is_some_and(|(cat,language)|matches!(*cat,"independent-answer"|"native-shared-proof-answer")&&language==&u.language);
  if !output.is_empty(){if continuation{if u.language!="ja"{output.push(' ');}}else{output.push_str("\n\n");paragraph+=1;}}
  let start=output.len();output.push_str(&u.text);let(parts,covered)=speech_parts(&u,rows);speech_coverage&=covered;let verified=covered&&parts.iter().all(|v|v.verified);speech_verified&=verified;let mut actual_languages=BTreeSet::new();let mut context_languages=BTreeSet::new();for part in parts{if let Some(text)=u.text.get(part.a..part.b){languages.insert(part.locale.clone());if part.verified{actual_languages.insert(part.locale.clone());}else{context_languages.insert(part.locale.clone());}speech.push(json!({"exactFinalAnswerUtf8Span":[start+part.a,start+part.b],"text":text,"language":part.locale,"actualOriginalLanguageVerified":part.verified,"actualSourceSurfacePronunciationContextOnly":!part.verified,"actualSourceSurfaceOriginDigest":part.source_surface,"actualExactSourceSpanSha256":asterion_store::persistence::hash(text.as_bytes()),"communicativeFunction":u.category,"originalClauseIndices":u.indices,"newSpeechOrActionAuthority":false}));}else{speech_verified=false;speech_coverage=false;}}
  plan.push(json!({"originalClauseIndices":u.indices,"communicativeFunction":u.category,"actualText":u.text,"surfaceLanguage":u.language,"actualVerifiedSurfaceLanguages":actual_languages,"actualUnqualifiedSourcePronunciationContextLanguages":context_languages,"actualSourceLanguagePresentationVerified":verified,"actualExactLanguageOrExplicitPronunciationContextCoverage":covered,"sourceEvidence":u.evidence,"paragraphIndex":paragraph,"semanticJoining":false}));previous=Some((u.category,u.language));
 }
 let homogeneous=if speech_verified&&languages.len()==1{languages.iter().next().cloned()}else{None};
 Ok((output.clone(),json!({"schema":"asterion.control.independent-dialogue-turn-realization/1","originalClauseCoverage":rows.len(),"discourseUnits":plan,"actualWholeTurnSemanticSubgoalPlan":semantic_subgoals,"allOriginalAnswerReceiptsRetained":true,"actualCompleteSourceSupersessionLineageSearch":lineage.complete,"actualSupersededSourceClauseOrdinals":attached,"independentQuestionScopesPreserved":true,"speechPresentation":{"schema":"asterion.control.exact-native-discourse-speech-presentation/1","finalAnswerSha256":asterion_store::persistence::hash(output.as_bytes()),"exactSpeechUnits":speech,"homogeneousLanguage":homogeneous,"mixedLanguage":!speech_verified||languages.len()>1,"actualAllSourceLanguageSpansVerified":speech_verified,"actualExactLanguageOrExplicitPronunciationContextCoverage":speech_coverage,"sharedConversationIdentityPreserved":true,"playbackAuthorized":false},"externalEffectsAuthorized":false})))
}
