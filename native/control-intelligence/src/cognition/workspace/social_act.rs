//! A conventional source utterance is an ordinary communicative action,
//! not a world assertion. Recover its complete lexical meaning from native
//! original concept evidence across languages, preserve competing senses,
//! then realize its response through the common native surface machinery.
//! A social fragment must never consume a remaining independent objective.
use super::*;

const ACTS:&[(&str,&[&str])]=&[
 ("greeting",&["greeting","salutation","welcome"]),
 ("farewell",&["farewell","parting","leave-taking"]),
 ("gratitude",&["gratitude","appreciation","thankfulness","thanks"]),
 ("apology",&["apology","apologizing","regret"]),
 ("congratulation",&["congratulation","congratulations","felicitation"]),
 ("condolence",&["condolence","sympathy"]),
];
fn digest_text(text:&str)->String{asterion_store::persistence::hash(text.as_bytes())}
fn conventional_definition(synset:&Value)->BTreeSet<String>{
 let words=synset["definition"].as_array().into_iter().flatten().filter_map(Value::as_str)
  .flat_map(|x|x.split(|c:char|!c.is_alphabetic()&&c!='-')).filter(|v|!v.is_empty()).map(str::to_lowercase).collect::<BTreeSet<_>>();
 // Distinguish an uttered expression from its underlying psychological
 // feeling/object/concept. This is a general metapragmatic definition
 // pattern, not a greeting sentence inventory.
 let expression=["expression","utterance","exclamation","interjection","acknowledgment","acknowledgement","salutation","formula"].iter().any(|v|words.contains(*v))
  ||words.contains("used")&&["say","express","greet","address","wish","part"].iter().any(|v|words.contains(*v));
 if !expression{return BTreeSet::new();}
 ACTS.iter().filter(|(_,descriptors)|descriptors.iter().any(|d|words.contains(*d))).map(|(role,_)|(*role).to_owned()).collect()
}
fn compatible_role(roles:&BTreeSet<String>)->Option<String>{
 if roles.len()==1{return roles.first().cloned();}
 if roles.len()==2&&roles.contains("greeting")&&roles.contains("farewell"){Some("salutation".into())}else{None}
}
/// Every original lexical sense must be compatible with the same social
/// conversational function. A topic noun or unrelated sense cannot be
/// turned into a successful social reply merely through one positive path.
fn classify(senses:&[Value],complete:bool)->Option<(String,Vec<Value>)>{
 if !complete||senses.is_empty(){return None;}
 let mut union=BTreeSet::new();let mut proofs=Vec::new();
 for sense in senses{
  let original=if sense["englishOriginalConcept"]["originalSynset"].is_object(){&sense["englishOriginalConcept"]["originalSynset"]}else{&sense["originalSynset"]};
  let roles=conventional_definition(original);if roles.is_empty(){return None;}
  union.extend(roles.iter().cloned());proofs.push(json!({"actualOriginalLexicalSense":sense,"actualConventionalExpressionRoles":roles,"actualCompleteSourceSenseNotUnderlyingEmotion":true}));
 }
 Some((compatible_role(&union)?,proofs))
}
fn lexical_source(s:&Interaction,phrase:&str,grant:&Value,c:&AtomicBool)->Result<Option<(String,String,Value)>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/2;
 let minimum=control_language_structure::lexical_knowledge::minimum_verification_memory()?;if memory<minimum{return Ok(None);}
 let explicit=s.language.split(['-','_']).next().unwrap_or("");let lexical_language=s.discourse["actualNativeCurrentRequestLanguageSelection"]["actualCandidateSourceLanguage"].as_str().filter(|_|s.discourse["actualNativeCurrentRequestLanguageSelection"]["actualOriginalRequestSha256"]==digest_text(&s.text)&&s.discourse["actualNativeCurrentRequestLanguageSelection"]["actualNativeSourceLanguageEvidence"]["relativeSourceEvidenceQualified"]==true&&s.discourse["actualNativeCurrentRequestLanguageSelection"]["actualNativeSourceLanguageEvidence"]["sourceEvidenceQualified"]==true);
 let mut languages=Vec::new();if matches!(explicit,"fr"|"de"|"ja"){languages.push(explicit);}else if let Some(language)=lexical_language.filter(|v|matches!(*v,"fr"|"de"|"ja"|"en")){languages.push(language);}else{languages.extend(["en","fr","de","ja"]);}
 let mut joined=control_language_structure::interlingual_bank::Bank::new(memory);
 let mut candidates=Vec::new();let mut checked=Vec::new();
 for language in languages{
  stopped(c)?;checked.push(language);
  if language=="en"{
   let mut english=control_language_structure::lexical_knowledge::Bank::new(memory);
   let inventory=match english.lookup(phrase,None,"",c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
   let senses=inventory["senses"].as_array().cloned().unwrap_or_default();
   if let Some((role,proof))=classify(&senses,true){candidates.push((language.to_owned(),role,json!({"actualAllOriginalSourceLexicalSensesCovered":true,"actualConventionalExpressionSenseProofs":proof,"actualCompleteOriginalLexicalInventorySha256":digest_text(&inventory.to_string())})));continue;}
   // Retain original independently complete noun-ancestry recognition for
   // conventional interjections, but do not infer a greeting from the mere
   // name of the social concept. The actual native structural interjection
   // witness must encompass the whole source whenever definitions alone
   // did not establish its communicative role.
   let native_interjection=super::source_requested_operation::cached_current_contract(s).is_some_and(|contract|{
    let tokens=contract["sourceTokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let semantic=tokens.iter().filter(|t|!matches!(t["partOfSpeech"].as_str(),Some("PUNCT"|"SYM"))).collect::<Vec<_>>();
    !semantic.is_empty()&&semantic.iter().all(|t|t["partOfSpeech"]=="INTJ"||t["observedStructuralTag"].as_str().is_some_and(|v|v.starts_with("INTJ")))
   });
   if !native_interjection||senses.is_empty(){continue;}
   let mut roles=BTreeSet::new();let mut proof=vec![];
   for (role,_) in ACTS{stopped(c)?;let witness=match english.noun_entailment(phrase,role,"",c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};if witness["allOriginalSensesCovered"]==true&&witness["originalSourceSenseCount"].as_u64().unwrap_or(0)==senses.len()as u64{roles.insert((*role).to_owned());proof.push(witness);}}
   if let Some(role)=compatible_role(&roles){candidates.push((language.to_owned(),role,json!({"actualAllOriginalSourceLexicalSensesCovered":true,"actualConventionalExpressionNounPaths":proof,"actualWholeNativeInterjectionStructure":true})));}
  }else{
   if memory.saturating_sub(memory/3)<minimum{return Ok(None);}
   let inventory=match joined.source_lemma_evidence(language,phrase,None,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
   if inventory["originalSourceLemmaAttested"]!=true{continue;}
   let senses=match joined.english_senses(language,phrase,None,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
   let complete=inventory["originalUnmappedSourceSenseRows"].as_array().is_some_and(Vec::is_empty)&&!senses.is_empty()&&senses.iter().all(|row|row["exactSharedOriginalIli"]==true&&row["sourceLanguage"]==language);
   if let Some((role,proof))=classify(&senses,complete){candidates.push((language.to_owned(),role,json!({"actualAllOriginalSourceLexicalSensesCovered":true,"actualOriginalInterlingualSourceInventory":inventory,"actualConventionalExpressionSenseProofs":proof})));}
  }
 }
 if candidates.len()!=1{return Ok(None);}let (language,role,proof)=candidates.pop().unwrap();
 Ok(Some((language,role,json!({"actualCompleteSourcePhrase":phrase,"actualWholeSourcePhraseLexicalEvidence":proof,"actualIndependentlyExaminedLanguageScopes":checked,"actualUniqueCompatibleSourceRole":true,"actualSourceLanguageNotOwnerInstruction":true}))))
}
fn stopped(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native social source dialogue".into())}else{Ok(())}}
fn reciprocal_surface(phrase:&str,original:&str,language:&str)->String{
 let ending=original.trim_end().chars().last().filter(|c|matches!(c,'.'|'!'|'。'|'！')).unwrap_or(if language=="ja"{'。'}else{'!'});
 // Re-express a proven reciprocal conventional act in its own exact source
 // form. No unrelated question or preprogrammed character catchphrase.
 let mut text=phrase.to_owned();text.push(ending);text
}
fn answer_surface(s:&mut Interaction,phrase:&str,language:&str,role:&str,grant:&Value,c:&AtomicBool)->Result<Option<(String,Value)>,String>{
 if matches!(role,"greeting"|"farewell"|"salutation"){
  let text=reciprocal_surface(phrase,&s.text,language);
  return Ok(Some((text,json!({"actualResponseSpeechAct":"reciprocal-conventional-act","actualSourceActRole":role,"actualExactReciprocalLexicalForm":phrase,"actualGeneratedCharacterCatchphrase":false,"actualNoNewIndependentObjective":true}))));
 }
 // Acknowledgment is itself a native expressive act, not an assertion
 // about the owner's feelings. Realize a typed speech action from acquired
 // grammar/role machinery rather than a language-specific canned reply.
 let atom=json!({"predicate":"acknowledge","arguments":["i",format!("your {role}")],"negative":false});
 let realization=match dialogue::realize_document_conclusion_receipt(s,&atom,grant,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)};
 if let Some(v)=realization{if v["actualSurfaceOutputLanguage"]==language&&v["actualSourceLanguageFallback"]!=true&&v["actualSourceAttributedSurfaceNotGeneratedGrammar"]!=true{
  if let Some(text)=v["text"].as_str().filter(|v|!v.trim().is_empty()){return Ok(Some((text.to_owned(),json!({"actualResponseSpeechAct":"acknowledge-conventional-source-act","actualSourceActRole":role,"actualNativeTypedExpression":atom,"actualNativeAcquiredResponseSurface":v,"actualWorldFactAsserted":false}))))}
 }}
 // Preserve the incumbent conventional response only, not a new
 // hard-coded repertoire for each language or character. An unsupported
 // acquired target realization stays open for general linguistic recovery.
 if language=="en"&&role=="gratitude"{return Ok(Some(("You're welcome.".into(),json!({"actualResponseSpeechAct":"acknowledgment-of-gratitude","actualSourceActRole":role,"actualPreservedIncumbentConventionalReply":true,"actualWorldFactAsserted":false}))));}
 Ok(None)
}
pub(super) fn recover(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto"|"fr"|"de"|"ja")||s.text.trim_end().ends_with(['?','？']){return Ok(false);}
 let source=s.text.trim();let phrase=source.trim_end_matches(['.','!','。','！']).trim().to_owned();
 // Whole lexical-source expression only. A comma-separated objective,
 // imperative or independently scoped continuation belongs to the common
 // sentence/goal path, even if its first word is a greeting.
 if phrase.is_empty()||phrase.chars().any(|c|c.is_control()&&!c.is_whitespace()||matches!(c,','|';'|':'|'?'|'？'|'!'|'！'|'.'|'。'|'、'|'；'|'：')){return Ok(false);}
 if phrase.len()as u64>grant["memoryBytes"].as_u64().unwrap_or(0)/32{return Ok(false);}
 if super::source_requested_operation::cached_current_contract(s).is_some_and(|contract|contract["candidateObligations"].as_array().is_some_and(|rows|rows.iter().filter(|r|r["predictedParent"]==0||r["parentRelation"]=="root").count()>1||rows.iter().any(|r|r["directiveMorphology"]==true||r["negativeDirectiveSignal"]==true))){return Ok(false);}

 let Some((language,role,evidence))=lexical_source(s,&phrase,grant,cancel)?else{return Ok(false);};
 let previous_language=s.language.clone();s.language=language.clone();
 let candidate=answer_surface(s,&phrase,&language,&role,grant,cancel);
 let Some((reply,realization))=(match candidate{Ok(v)=>v,Err(e)=>{s.language=previous_language;return Err(e);}})else{s.language=previous_language;return Ok(false);};
 let lo=s.text.find(&phrase).ok_or("E_INTEGRITY: exact source social expression span")?;let hi=lo+phrase.len();
 let original_sha=digest_text(&s.text);let prior=&s.discourse["actualLatestNativeConversationSource"];let prior_context=if prior["actualOriginalSource"]!=s.source&&super::latest_native_conversation_source_valid(s,prior){prior.clone()}else{Value::Null};
 let receipt=json!({"schema":"asterion.control.source-backed-social-act/1","originalUtterance":s.text,"actualOriginalOwnerSource":s.source,"actualOriginalUtteranceSha256":original_sha,"actualOriginalExpressionUtf8Span":[lo,hi],"actualOriginalSourceOffset":s.source_text_origin_offset,"speechAct":role,"sourceCoverage":"whole original phrase","sourceEvidence":evidence,"actualResponseLanguage":language,"actualResponseRealization":realization,"actualExactResponseSha256":digest_text(&reply),"actualPriorNativeConversationContext":prior_context,"responsePolicy":"native reciprocal or acquired conventional acknowledgment","worldFactsAsserted":false,"externalEffectsAuthorized":false});
 // Exact lexical source and independently produced target grammar identify
 // actual speech language, without qualifying the owner's spoken words or
 // changing the reviewed voice identity.
 let speech=json!({"schema":"asterion.control.exact-native-discourse-speech-presentation/1","finalAnswerSha256":digest_text(&reply),"homogeneousLanguage":language,"actualAllSourceLanguageSpansVerified":true,"actualExactLanguageOrExplicitPronunciationContextCoverage":true,"sharedConversationIdentityPreserved":true,"playbackAuthorized":false,"exactSpeechUnits":[{"exactFinalAnswerUtf8Span":[0,reply.len()],"text":reply,"language":language,"actualExactSourceSpanSha256":digest_text(&reply),"actualOriginalLanguageVerified":true}]});
 s.objective_analysis=receipt.clone();s.meaning=json!({"act":"source-social-act","utteranceSource":s.source,"speechAct":role,"actualOriginalSourceSpeechActEvidence":receipt,"actualOriginalSourceTextSha256":original_sha,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 s.answers=json!({"status":"source-social-act-answered","socialAct":receipt,"actualNativeDiscourseSpeechPresentation":speech,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":reply,"speechAct":role}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;
 experience(s,"language.source-backed-social-act",1,Some(true),Value::Null);Ok(true)
}
