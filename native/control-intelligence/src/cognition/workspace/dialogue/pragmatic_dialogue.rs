//! Native pragmatic source understanding and an adaptive discourse planner.
//! Explicit owner communication preferences and self-reported states are
//! interpreted through actual acquired dependency structure and original
//! lexical concepts. Response plans use independently verified content and
//! learned scope preferences rather than storing or imitating reply strings.
use super::*;
const SCHEMA:&str="asterion.control.native-pragmatic-dialogue/1";const PREFS:&str="nativeCommunicationPreferences";const STATE:&str="nativeCommunicationStrategy";const REPORTED:&str="lastOwnerReportedState";const LOCAL_PREFS:&str="nativeTurnCommunicationPreferences";
const LIVE_PREFS:&str="nativeLiveCommunicationPreferences";const LIVE_REPORTED:&str="nativeLiveOwnerReportedState";
const REPORT_HISTORY:&str="nativeOwnerReportedStateHistory";const LIVE_REPORT_HISTORY:&str="nativeLiveOwnerReportedStateHistory";

/// Volatile pragmatic records never become registered owner statements or
/// durable preference learning. Every consumer rechecks the exact foreground
/// lease, project, source identity and original accepted text.
pub(super) fn live_record_current(s:&Interaction,record:&Value)->bool{
 let Some(lease)=s.evidence.source_packet_lease()else{return false;};
 let Some(root)=record["source"].as_str().filter(|r|r.starts_with("transient:"))else{return false;};
 let text=record["originalText"].as_str().or_else(||record["actualOriginalSourceText"].as_str());
 let hash=record["originalSourceTextSha256"].as_str().or_else(||record["actualOriginalSourceSha256"].as_str());
 let offset=record["originalSourceOffset"].as_u64().or_else(||record["actualOriginalSourceOffset"].as_u64());
 record["liveSourcePacketLease"]==lease&&record["projectIdentity"]==json!(super::super::meaning_context::project_identity(s))&&super::turn_synthesis::live_expression_source(s,root)&&text.zip(hash).zip(offset).is_some_and(|((t,h),offset)|{
  if asterion_store::persistence::hash(t.as_bytes())!=h{return false;}
  if root==s.source&&offset==s.source_text_origin_offset&&t==s.text{return true;}
  super::conversation_graph::entries(s).iter().any(|r|r["originalSource"]==root&&r["originalText"]==t&&r["originalUtteranceByteSpan"][0]==offset)
 })
}
fn valid_report_record(s:&Interaction,row:&Value,live:bool)->bool{
 if row["sourceAttributedOnly"]!=true||row["inferredPrivateMentalState"]!=false||row["actualOriginalSourceReportProperties"].as_array().is_none_or(Vec::is_empty){return false;}
 if live{return live_record_current(s,row);}
 let Some(_source)=row["source"].as_str().filter(|v|registered_utterance(v))else{return false;};let Some(text)=row["actualOriginalSourceText"].as_str().filter(|v|!v.is_empty())else{return false;};
 row["volatileSessionOnly"]!=true&&row["actualOriginalSourceSha256"]==asterion_store::persistence::hash(text.as_bytes())&&row["actualOriginalSourceOffset"].is_u64()
}
fn report_identity(row:&Value)->String{json!([row["source"],row["actualOriginalSourceOffset"],row["actualOriginalSourceSha256"]]).to_string()}
/// Cumulative exact source reports. The legacy last-state projection remains
/// available, but historical/conditional and unrelated property reports
/// no longer overwrite the original conversational record. No current
/// psychological state is reconstructed from stale accounts.
fn stored_reports(s:&Interaction,live:bool)->Vec<Value>{
 let (field,last)=if live{(LIVE_REPORT_HISTORY,LIVE_REPORTED)}else{(REPORT_HISTORY,REPORTED)};
 let mut rows=s.discourse[field].as_array().into_iter().flatten().filter(|r|valid_report_record(s,r,live)).cloned().collect::<Vec<_>>();
 let legacy=&s.discourse[last];if valid_report_record(s,legacy,live)&&!rows.iter().any(|r|report_identity(r)==report_identity(legacy)){rows.push(legacy.clone());}
 let mut seen=BTreeSet::new();rows.retain(|r|seen.insert(report_identity(r)));rows
}
fn reports(s:&Interaction,live:bool)->Vec<Value>{
 let project=json!(super::super::meaning_context::project_identity(s));stored_reports(s,live).into_iter().filter(|r|r["projectIdentity"]==project).collect()
}
fn retain_report(s:&mut Interaction,report:&Value,live:bool,grant:&Value)->Result<bool,String>{
 let (field,last)=if live{(LIVE_REPORT_HISTORY,LIVE_REPORTED)}else{(REPORT_HISTORY,REPORTED)};let mut history=stored_reports(s,live);
 history.retain(|r|report_identity(r)!=report_identity(report));history.push(report.clone());
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let old=crate::cognition::workspace::serialized_extent(&s.discourse[field])?.saturating_mul(8);let current=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8);let growth=crate::cognition::workspace::serialized_extent(&history)?.saturating_mul(8);
 if current.saturating_sub(old).saturating_add(growth)>memory{return Ok(false);}
 s.discourse[field]=json!(history);
 if report["actualSourceConditionalReport"]==false&&report["actualOriginalSourceReportTemporalScope"]=="present-source-state"{s.discourse[last]=report.clone();}
 Ok(true)
}
/// Product-level communication dimensions are small and explicit. Their
/// surface wording is expanded by original-source lexical sense overlap,
/// not a list of complete questions or prewritten conversational replies.
pub(super) const STYLE:&[(&str,&str,&[&str])]=&[("verbosity","brief",&["brief","concise","succinct","short"]),("verbosity","detailed",&["detailed","thorough","comprehensive","elaborate"]),("register","formal",&["formal","professional"]),("register","casual",&["casual","informal","relaxed"]),
 ("speech-cadence","measured",&["slow","unhurried"]),("speech-cadence","brisk",&["fast","rapid"]),
 ("speech-gain","soft",&["quiet","soft"]),("speech-gain","strong",&["loud"]),
 ("speech-prosody","expressive",&["expressive","animated"]),("speech-prosody","restrained",&["restrained","monotonous"])];
pub(super) const AFFECT:&[(&str,&[&str])]=&[("low-energy",&["tired","exhausted","weary","fatigued"]),("positive",&["excited","happy","glad","pleased","delighted"]),("distress",&["frustrated","upset","sad","disappointed","angry"]),("uncertain",&["worried","anxious","uncertain","confused"])];
fn empty_experience()->Value{json!({"groundedAnswers":0,"uncertaintyAcknowledged":0,"ownerPreferenceObservations":0,"ownerStateObservations":0,"adaptiveDiscoursePlans":0})}
fn recompute_experience(state:&mut Value){let mut counts=empty_experience();for row in state["sourceExperiences"].as_object().into_iter().flat_map(|m|m.values()){for key in ["groundedAnswers","uncertaintyAcknowledged","ownerPreferenceObservations","ownerStateObservations","adaptiveDiscoursePlans"]{let n=counts[key].as_u64().unwrap_or(0).saturating_add(row[key].as_u64().unwrap_or(0));counts[key]=json!(n);}}state["experience"]=counts;}
fn migration_sources(preferences:&Value,reported:&Value)->Value{let mut rows=serde_json::Map::new();for pref in preferences.as_array().into_iter().flatten(){if let Some(source)=pref["source"].as_str().filter(|v|registered_utterance(v)){let row=rows.entry(source.to_owned()).or_insert_with(empty_experience);row["ownerPreferenceObservations"]=json!(row["ownerPreferenceObservations"].as_u64().unwrap_or(0)+1);}}if let Some(source)=reported["source"].as_str().filter(|v|registered_utterance(v)){let row=rows.entry(source.to_owned()).or_insert_with(empty_experience);row["ownerStateObservations"]=json!(1);row["adaptiveDiscoursePlans"]=json!(1);}Value::Object(rows)}
fn identity(s:&Interaction)->Value{let v=&s.discourse[STATE];if v["schema"]==SCHEMA{let mut state=v.clone();if state["sourceExperiences"].as_object().is_none(){state["sourceExperiences"]=migration_sources(&s.discourse[PREFS],&s.discourse[REPORTED]);recompute_experience(&mut state);}state}else{json!({"schema":SCHEMA,"identity":"shared Asterion Control intelligence","strategyNotSeparateIdentity":true,"centralComputationalAffectAuthority":"shared ControlAffect experience records","strategy":{"sourceGrounded":true,"preserveIndependentJudgment":true,"contextAdaptationOnly":true},"sourceExperiences":{},"experience":empty_experience(),"emotionalConsciousnessClaimed":false,"identityCopiedFromOwner":false})}}
fn bump(state:&mut Value,key:&str,source:&str){if !registered_utterance(source){return;}let mut rows=state["sourceExperiences"].as_object().cloned().unwrap_or_default();let row=rows.entry(source.to_owned()).or_insert_with(empty_experience);row[key]=json!(row[key].as_u64().unwrap_or(0).saturating_add(1));state["sourceExperiences"]=json!(rows);recompute_experience(state);}
fn response_source_dependencies(value:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();fn walk(v:&Value,o:&mut BTreeSet<String>){match v{Value::Object(m)=>for(k,v)in m{if k=="sources"||k=="sourceRoots"{o.extend(v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}else if k=="source"{if let Some(source)=v.as_str(){o.insert(source.into());}}else{walk(v,o);}},Value::Array(a)=>for v in a{walk(v,o)},_=>{}}}walk(value,&mut out);out}
fn store_experience(s:&mut Interaction,state:Value,grant:&Value)->Result<(),String>{if crate::cognition::workspace::serialized_extent(&state)?.saturating_mul(8)<=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4{s.discourse[STATE]=state;}else if s.answers.is_object(){s.answers["actualPragmaticExperienceRetentionBoundary"]=json!({"actualSourceExperienceUnderstood":true,"actualPriorExperiencePreserved":true,"reason":"current grant cannot retain complete source experience ledger"});}Ok(())}
fn dependencies(state:&mut Value,source:&str,roots:BTreeSet<String>){if let Some(row)=state["sourceExperiences"].get_mut(source){let mut previous=row["dependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();previous.extend(roots);previous.insert(source.into());row["dependencies"]=json!(previous);}}
fn preference_reply(lang:&str,standing:bool,retained:bool,negative:bool)->&'static str{match(lang,standing,retained,negative){
 ("fr",true,true,true)=>"Compris. Je garderai cette préférence pour éviter ce style dans mes prochaines réponses.",("fr",true,true,false)=>"Compris. Je retiens ce style comme votre préférence habituelle.",("fr",true,false,_)=>"Compris. Cette préférence est comprise, mais je n’ai pas pu la retenir durablement dans les ressources disponibles.",("fr",false,_,_)=>"D’accord, j’en tiendrai compte dans cette réponse.",
 ("de",true,true,true)=>"Verstanden. Ich werde diesen Stil in künftigen Antworten vermeiden.",("de",true,true,false)=>"Verstanden. Ich übernehme diesen Stil als deine übliche Präferenz.",("de",true,false,_)=>"Verstanden. Ich konnte die Präferenz mit den verfügbaren Ressourcen noch nicht dauerhaft übernehmen.",("de",false,_,_)=>"Verstanden, ich berücksichtige das in dieser Antwort.",
 ("ja",true,true,true)=>"承知しました。今後はその表現スタイルを避けるようにします。",("ja",true,true,false)=>"承知しました。通常の回答スタイルの希望として記録しました。",("ja",true,false,_)=>"ご希望は理解しましたが、この処理では長期的な記録は確定していません。",("ja",false,_,_)=>"承知しました。この回答ではそのご希望を考慮します。",
 (_,true,true,true)=>"Understood. I'll avoid that style in future answers.",(_,true,true,false)=>"Understood. I'll keep that as your usual communication preference.",(_,true,false,_)=>"Understood. I haven't been able to retain that as a standing preference in the current resources.",_=>"Got it. I'll take that into account for this response."
}}
fn report_surface(s:&Interaction,meaning:&Value,grant:&Value,c:&AtomicBool)->Result<Option<(String,Value)>,String>{
 if meaning["actualReportedStateConditional"]==true||!meaning["actualSourceReportOperator"].is_null(){return Ok(None);}
 let props=meaning["actualReportedStateProperties"].as_array().ok_or("E_STATE: actual source report properties")?;let mut sentences=vec![];let mut realizations=vec![];let mut remaining=grant["work"].as_u64().unwrap_or(0);
 for p in props{if remaining<16||c.load(Ordering::Acquire){return Ok(None);}remaining-=16;
  let forms=p["descriptorLexicalEvidence"]["actualOriginalDescriptorConcepts"].as_array().into_iter().flatten().filter_map(|r|r["actualOriginalSourceLemma"].as_str()).collect::<BTreeSet<_>>();
  let source=p["sourceDescriptor"].as_str().unwrap_or("");let lemma=if forms.len()==1{forms.into_iter().next().unwrap_or(source)}else if s.language=="en"&&forms.contains(source){source}else{return Ok(None);};
  let property=if s.language=="en"{lemma.into()}else{format!("{}:property:{lemma}",s.language)};
  let a=Atom{predicate:"be".into(),arguments:vec![json!("i"),json!(property)],negative:p["negativeReport"]==true};
  let rendered=if s.language=="en"{surface_graph::realize_atom(s,&a,grant,c)}else{surface_graph::realize_multilingual(s,&a,grant,c)};let v=match rendered{Ok(Some(v))=>v,Ok(None)=>return Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
  let Some(t)=v["text"].as_str().filter(|v|!v.trim().is_empty())else{return Ok(None);};sentences.push(t.trim().to_owned());realizations.push(json!({"actualOwnerAttributedState":a,"actualOriginalDescriptorSource":p,"actualNativePerspectiveRealization":v,"worldFactAsserted":false}));
 }
 let text=sentences.join(if s.language=="ja"{""}else{" "});Ok(Some((text,json!({"actualAllOwnerReportedPropertiesRealized":true,"actualNativePerspectiveSurfaces":realizations,"actualNoInferredPsychologicalDiagnosis":true}))))
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if s.discourse[LOCAL_PREFS]["actualOriginalOwnerSource"].as_str().is_some_and(|id|id!=s.source){s.discourse.as_object_mut().map(|m|m.remove(LOCAL_PREFS));}
 let maybe=match super::pragmatic_frame::acquire(s,grant,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SOURCE")=>None,Err(e)=>return Err(e)};
 let Some(mut meaning)=maybe else{return Ok(false);};let live=!registered_utterance(&s.source);let lease=s.evidence.source_packet_lease().map(str::to_owned);if live&&lease.is_none(){return Ok(false);}let language=meaning["actualNativePragmaticSourceLanguage"].as_str().unwrap_or("en").to_owned();
 if meaning["act"]=="owner-reported-state"{let history=reports(s,live).into_iter().rev().collect::<Vec<_>>();let (transition,used)=super::pragmatic_continuity::report_transitions(s,&meaning,&history,grant,cancel)?;s.total_work=s.total_work.saturating_add(used);if !transition.is_null(){meaning["actualPragmaticPriorReportTransition"]=transition;}}
 meaning["composition"]=json!(SCHEMA);meaning["originalSource"]=json!(s.source);meaning["externalEffectsAuthorized"]=json!(false);s.language=language.clone();s.meaning=meaning.clone();s.interpretations=json!([{"meaning":meaning,"originalUtteranceSource":s.source,"pragmaticRoleEvidence":true}]);let mut state=identity(s);
 if meaning["act"]=="communication-preference"{
  let standing=meaning["actualStandingPreferenceSourceEstablished"]==true;let historical=meaning["actualPreferenceLifetime"]=="historical-or-prospective-source-preference";let dimensions=meaning["actualPreferenceDimensions"].as_array().cloned().unwrap_or_default();let mut preferences=vec![];
  for d in dimensions{preferences.push(json!({"source":s.source,"scope":meaning["scope"],"dimension":d["dimension"],"value":d["value"],"negativePreference":d["negativePreference"],"actualPreferenceForce":d["actualPreferenceForce"],"sourceDescriptorEvidence":d["descriptorLexicalEvidence"],"sourcePreferenceSpan":d["actualOriginalDescriptorSpan"],"actualPreferenceLifetime":meaning["actualPreferenceLifetime"],"actualOriginalPreferenceOperator":meaning["actualOriginalPreferenceOperator"],"originalText":s.text,"originalSourceTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"originalSourceOffset":s.source_text_origin_offset,"projectIdentity":super::super::meaning_context::project_identity(s),"authorizationBoundaryChanged":false,"liveSourcePacketLease":if live{lease.as_deref()}else{None},"volatileSessionOnly":live}));}
  let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut retained=false;let mut live_retained=false;let mut transitions=vec![];
  if standing&&live{
   let mut history=s.discourse[LIVE_PREFS].as_array().into_iter().flatten().filter(|r|live_record_current(s,r)).cloned().collect::<Vec<_>>();
   let actual_transitions=super::pragmatic_continuity::preference_transitions(s,&history,&preferences);
   // One effective record per dimension/scope; previously accepted source
   // remains in the canonical conversation graph for explicit comparison.
   history.retain(|old|!preferences.iter().any(|new|old["dimension"]==new["dimension"]&&old["scope"]==new["scope"]));history.extend(preferences.iter().cloned());
   if crate::cognition::workspace::serialized_extent(&history)?.saturating_mul(8)<=memory/4{s.discourse[LIVE_PREFS]=json!(history);live_retained=true;transitions=actual_transitions;}
  }else if standing{let mut history=s.discourse[PREFS].as_array().cloned().unwrap_or_default();let actual_transitions=super::pragmatic_continuity::preference_transitions(s,&history,&preferences);history.extend(preferences.iter().cloned());if crate::cognition::workspace::serialized_extent(&history)?.saturating_mul(8)<=memory/4{s.discourse[PREFS]=json!(history);retained=true;transitions=actual_transitions;bump(&mut state,"ownerPreferenceObservations",&s.source);}}
  else if !historical{let mut local=if s.discourse[LOCAL_PREFS]["actualOriginalOwnerSource"]==s.source{s.discourse[LOCAL_PREFS]["preferences"].as_array().cloned().unwrap_or_default()}else{vec![]};local.extend(preferences.iter().cloned());s.discourse[LOCAL_PREFS]=json!({"actualOriginalOwnerSource":s.source,"actualCurrentTurnPreferenceOnly":true,"preferences":local,"actualSourceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalSourceOffset":s.source_text_origin_offset});}
  let avoidance=preferences.iter().all(|r|matches!(r["actualPreferenceForce"].as_str(),Some("negative-desire"|"desired-property-absence")));let negated_preference=preferences.iter().any(|r|r["actualPreferenceForce"]=="negated-preference-no-positive-selection");let text=if historical{match language.as_str(){"fr"=>"J’ai compris qu’il s’agit d’une préférence située dans un autre moment, pas nécessairement de votre préférence actuelle.","de"=>"Ich verstehe, dass sich diese Präferenz auf einen anderen Zeitpunkt bezieht; ich nehme sie nicht ungeprüft als deine aktuelle an.","ja"=>"別の時点についてのご希望として理解しました。現在も同じご希望だとは仮定しません。",_=>"I understand that as a preference at another time, not necessarily your current preference."}}else if negated_preference{match language.as_str(){"fr"=>"Compris : ce n’est pas une préférence positive de votre part.","de"=>"Verstanden: Das ist keine von dir bejahte Präferenz.","ja"=>"肯定的なご希望ではないことを理解しました。",_=>"Understood: you're not expressing a positive preference for that style."}}else if live_retained{match language.as_str(){"fr"=>"D’accord, je tiendrai compte de cette préférence pendant notre conversation.","de"=>"Verstanden, ich berücksichtige diese Präferenz in unserem laufenden Gespräch.","ja"=>"わかりました。この会話中はそのご希望を考慮します。",_=>"Understood. I'll keep that preference in mind during our conversation."}}else{preference_reply(&language,standing,retained,avoidance)};
  let text=if let Some(note)=super::pragmatic_continuity::preference_followup(&language,&transitions){format!("{text} {}",note)}else{text.to_owned()};if !transitions.is_empty(){meaning["actualPragmaticPreferenceTransitions"]=json!(transitions);}
  s.answers=json!({"status":if standing&&retained{"owner-communication-preference-acquired"}else{"owner-communication-preference-understood"},"preference":preferences.first(),"actualPreferenceDimensions":preferences,"actualPreferenceTransitions":transitions,"actualStandingPreferenceRetained":retained,"actualLiveSessionPreferenceRetained":live_retained,"actualCurrentTurnOnly":!standing&&!historical,"actualOriginalPreferenceHistoricalOrProspective":historical,"personalityIdentityChanged":false,"negativePreferenceNotOppositePositivePreference":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text,"basis":"native-source-pragmatic-preference"}));
 }else{
  let temporal=meaning["actualOriginalReportedTemporalScope"].as_str().unwrap_or("original-time-unresolved");let conditional=meaning["actualReportedStateConditional"]==true||temporal=="conditional-or-unsettled";let historical=matches!(temporal,"past-source-state"|"future-source-state");let can_realize=temporal=="present-source-state"&&!conditional&&meaning["qualifiers"].as_array().is_some_and(Vec::is_empty);let realized=if can_realize{report_surface(s,&meaning,grant,cancel)?}else{None};
  let raw=s.text.trim();let quoted=match language.as_str(){"fr"=>format!("« {raw} »"),"de"=>format!("„{raw}“"),"ja"=>format!("「{raw}」"),_=>format!("“{raw}”")};
  let qualifiers=meaning["qualifiers"].as_array().into_iter().flatten().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>();let has_qualifiers=!qualifiers.is_empty();
  // A separate original qualifier may carry a causal or conditional
  // restriction. If not fully realized, preserve the complete attributed
  // original report rather than present a broader present state.
  let content=if conditional||historical||has_qualifiers{quoted}else if let Some((text,_))=&realized{text.clone()}else{quoted};
  let acknowledgement=match(language.as_str(),conditional,realized.is_some()&&!has_qualifiers&&!historical){
   ("fr",true,_)=>format!("Je comprends que vous décrivez une situation conditionnelle : {content}"),("fr",false,true)=>format!("Je comprends. {content}"),("fr",false,false)=>format!("J’ai bien compris votre remarque : {content}"),
   ("de",true,_)=>format!("Ich verstehe, dass du eine bedingte Situation beschreibst: {content}"),("de",false,true)=>format!("Verstanden. {content}"),("de",false,false)=>format!("Ich habe deine Schilderung verstanden: {content}"),
   ("ja",true,_)=>format!("条件付きの状況についての説明ですね：{content}"),("ja",false,true)=>format!("わかりました。{content}"),("ja",false,false)=>format!("お話は理解しました：{content}"),
   (_,true,_)=>format!("I understand you're describing a conditional situation: {content}"),(_,false,true)=>format!("I hear you. {content}"),_=>format!("I hear what you're telling me: {content}")
  };
  let acknowledgement=if let Some(note)=super::pragmatic_continuity::report_followup(&language,&meaning["actualPragmaticPriorReportTransition"]){format!("{acknowledgement} {note}")}else{acknowledgement};
  let report=json!({"source":s.source,"projectIdentity":super::super::meaning_context::project_identity(s),"originalLanguage":language,"actualOriginalSourceOffset":s.source_text_origin_offset,"explicitDescriptor":meaning["sourceDescriptor"],"category":meaning["affectCategory"],"actualOriginalSourceReportProperties":meaning["actualReportedStateProperties"],"actualOriginalSourceReportOperator":meaning["actualSourceReportOperator"],"qualifiers":meaning["qualifiers"],"actualSourceConditionalReport":conditional,"actualOriginalSourceReportTemporalScope":temporal,"actualOriginalSourceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalSourceText":s.text,"inferredPrivateMentalState":false,"sourceAttributedOnly":true,"liveSourcePacketLease":if live{lease.as_deref()}else{None},"volatileSessionOnly":live});
  let report_retained=retain_report(s,&report,live,grant)?;bump(&mut state,"ownerStateObservations",&s.source);bump(&mut state,"adaptiveDiscoursePlans",&s.source);
  let plan=json!([{"move":"acknowledge-exact-original-owner-report","text":acknowledgement,"source":s.source,"actualNativeReportedPerspective":if has_qualifiers||conditional||historical{Value::Null}else{realized.as_ref().map(|(_,v)|v.clone()).unwrap_or_default()},"actualOriginalWholeQualifierScopeRetained":true,"externalAction":false}]);
  s.answers=json!({"status":"owner-reported-state-understood","report":report,"actualPriorOwnerReportTransition":meaning["actualPragmaticPriorReportTransition"],"actualOwnerReportHistoryRetained":report_retained,"actualReportHistoryRetentionDeferred":!report_retained,"actualOriginalOwnerStateNotInferredBetweenReports":true,"rhetoricalPlan":plan,"medicalAssessment":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false});s.responses.push(json!({"text":acknowledgement,"basis":"native-source-pragmatic-report"}));
 }
 s.meaning=meaning.clone();s.interpretations[0]["meaning"]=meaning.clone();let transition_sources=response_source_dependencies(&json!({"actualPragmaticPreferenceTransitions":meaning["actualPragmaticPreferenceTransitions"],"actualPragmaticPriorReportTransition":meaning["actualPragmaticPriorReportTransition"]}));dependencies(&mut state,&s.source,transition_sources);
 s.answers["pragmaticExperience"]=json!({"source":s.source,"actualPragmaticAct":meaning["act"],"sourceSemanticUnderstandingEstablished":true,"ownerCommunicationPreferenceAcquired":s.answers["actualStandingPreferenceRetained"]==true,"explicitOwnerStateUnderstood":meaning["act"]=="owner-reported-state","inventedOwnerFeedback":false,"centralAffectIdentityChanged":false});if !live{store_experience(s,state,grant)?;}s.phase="done".into();s.blocker=Value::Null;s.pending=None;experience(s,"language.native-pragmatic-source-understanding",1,Some(true),Value::Null);Ok(true)
}
fn preference<'a>(s:&'a Interaction,scope:&str,dimension:&str)->Option<&'a Value>{
 let local=&s.discourse[LOCAL_PREFS];let relevant=|r:&&Value|r["scope"]==scope&&r["dimension"]==dimension&&r.get("projectIdentity").is_none_or(|p|p==&json!(super::super::meaning_context::project_identity(s)));
 if local["actualOriginalOwnerSource"]==s.source&&local["actualCurrentTurnPreferenceOnly"]==true{if let Some(row)=local["preferences"].as_array().into_iter().flatten().rev().find(|r|relevant(r)&&(registered_utterance(&s.source)||live_record_current(s,r))&&r["originalSourceOffset"].as_u64().zip(r["originalText"].as_str()).is_some_and(|(a,t)|a.saturating_add(t.len()as u64)<=s.source_text_origin_offset)){return Some(row);}}
 if let Some(row)=s.discourse[LIVE_PREFS].as_array().into_iter().flatten().rev().find(|r|live_record_current(s,r)&&(relevant(r)||scope=="explanation"&&r["scope"]=="answer"&&r["dimension"]==dimension)){return Some(row);}
 let rows=s.discourse[PREFS].as_array()?;rows.iter().rev().find(|r|relevant(r)).or_else(||rows.iter().rev().find(|row|scope=="explanation"&&row["scope"]=="answer"&&row["dimension"]==dimension&&row.get("projectIdentity").is_none_or(|p|p==&json!(super::super::meaning_context::project_identity(s)))))
}
/// The same effective pragmatic scope guides optional non-core initiative.
/// The result is a preference, not permission to suppress original obligations.
pub(super) fn prefers_brief(s:&Interaction)->bool{
 let scope=if s.meaning["explain"]==true{"explanation"}else{"answer"};
 preference(s,scope,"verbosity").is_some_and(|p|p["value"]=="brief"&&p["negativePreference"]!=true)
}
/// Source-established acoustic delivery preferences affect only physical
/// expression of the unchanged native answer. An owner may replace a
/// preference with a different one; negating a preference is not an
/// assertion of its opposite. Live source retirement clears it as usual.
pub(super) fn speech_preferences(s:&Interaction)->Value{
 let mut rows=Vec::new();for dimension in ["speech-cadence","speech-gain","speech-prosody"]{
  // The actual answer to a current-turn-only speech request can itself
  // honor it. The general rhetorical preference helper intentionally
  // restricts local preferences to subsequent original clause scopes.
  let local=&s.discourse[LOCAL_PREFS];let immediate=(local["actualOriginalOwnerSource"]==s.source&&local["actualCurrentTurnPreferenceOnly"]==true).then(||local["preferences"].as_array().into_iter().flatten().rev().find(|r|r["scope"]=="speech-delivery"&&r["dimension"]==dimension&&r["source"]==s.source&&r["originalText"]==s.text&&r["originalSourceOffset"]==s.source_text_origin_offset&&r["projectIdentity"]==json!(super::super::meaning_context::project_identity(s))&&(registered_utterance(&s.source)||live_record_current(s,r)))).flatten();
  let Some(p)=immediate.or_else(||preference(s,"speech-delivery",dimension))else{continue;};let Some(source)=p["source"].as_str().filter(|v|registered_utterance(v)||v.starts_with("transient:")&&live_record_current(s,p))else{continue;};
  let Some(text)=p["originalText"].as_str()else{continue;};let sha=asterion_store::persistence::hash(text.as_bytes());if p["originalSourceTextSha256"]!=sha||p["authorizationBoundaryChanged"]!=false{continue;}
  let span=&p["sourcePreferenceSpan"];let Some((lo,hi))=span[0].as_u64().zip(span[1].as_u64())else{continue;};if hi<=lo||text.get(lo as usize..hi as usize).is_none()||p["sourceDescriptorEvidence"].is_null(){continue;}
  let force=p["actualPreferenceForce"].as_str().unwrap_or("");if !matches!(force,"positive-preference"|"negative-desire"|"desired-property-absence"|"negated-preference-no-positive-selection"){continue;}
  let Ok(evidence)=digest("control.meaning.source-speech-delivery-preference",p)else{continue;};rows.push(json!({"actualOriginalOwnerPreferenceSource":source,"actualOriginalOwnerPreferenceSourceSha256":sha,"actualOriginalOwnerPreferenceDescriptorByteSpan":span,"actualOriginalOwnerPreferenceSourceOffset":p["originalSourceOffset"],"actualOriginalConsolidatedPreferenceEvidenceSha256":evidence,"actualNativeSpeechDeliveryDimension":dimension,"actualNativeSpeechDeliveryValue":p["value"],"actualExplicitSourcePreferenceForce":force,"actualOriginalPreferenceLifetime":p["actualPreferenceLifetime"],"actualEphemeralLiveSourcePreference":source.starts_with("transient:"),"actualPreferenceSourceReopened":true,"voiceIdentityOrAuthorityChanged":false}));
 }
 json!(rows)
}
/// Supporting detail is a real premise of the current native answer's
/// derivation. A different surface rendering of the same answer is not
/// additional evidence. Keep independent proof groups and source roots.
fn supporting_premises(s:&Interaction,grant:&Value,c:&AtomicBool,budget:&mut u64)->Result<Vec<Value>,String>{
 let mut answer_atoms=BTreeSet::new();let mut root_slots=BTreeSet::new();let mut proof_roots=BTreeMap::<usize,Vec<Value>>::new();
 for solution in s.answers["solutions"].as_array().into_iter().flatten(){for evidence in solution["evidence"].as_array().into_iter().flatten(){
  let Ok(atom)=decode::<Atom>(&evidence["atom"],"actual supported answer premise source")else{continue;};if evidence["supportsRequestedPolarity"]!=true||atom.validate(true).is_err(){continue;}answer_atoms.insert(atom.key());
  let Some(wanted)=evidence["belief"].as_str()else{continue;};let mut at=0usize;while let Some(slot)=s.knowledge.next_query_candidate(&atom,at){if *budget==0||c.load(Ordering::Acquire){break;}*budget-=1;at=slot.saturating_add(1);let Some(root)=s.knowledge.beliefs.get(slot).and_then(Option::as_ref)else{continue;};if root.id!=wanted||root.atom!=atom||root.epistemic.conditional()||!root.valid.contains(s.time){continue;}
   root_slots.insert(slot);proof_roots.entry(slot).or_default().push(json!({"actualOriginalAnswerAtom":atom,"actualOriginalAnswerBinding":solution["bindings"],"actualOriginalAnswerBeliefId":root.id}));break;
  }
 }}
 let mut pending=Vec::<(usize,usize)>::new();for slot in root_slots{if let Some(b)=s.knowledge.beliefs.get(slot).and_then(Option::as_ref){for p in &b.parents{pending.push((*p,slot));}}}
 let mut visited=BTreeSet::new();let mut supported=BTreeMap::<String,Value>::new();
 while let Some((slot,root))=pending.pop(){if !visited.insert((slot,root)){continue;}if *budget==0||c.load(Ordering::Acquire){break;}*budget-=1;let Some(node)=s.knowledge.beliefs.get(slot).and_then(Option::as_ref)else{continue;};
  if node.epistemic.conditional()||!node.valid.contains(s.time){continue;}pending.extend(node.parents.iter().map(|p|(*p,root)));
  let key=node.atom.key();if answer_atoms.contains(&key)||node.atom.predicate.starts_with("event_")||node.atom.validate(true).is_err(){continue;}
  let original=proof_roots.get(&root).cloned().unwrap_or_default();
  if let Some(record)=supported.get_mut(&key){if let Some(roots)=record["actualIndependentAnswerProofGroups"].as_array_mut(){for group in original{if !roots.contains(&group){roots.push(group);}}}continue;}
  let actual=s.knowledge.query(&node.atom,s.time)?;if actual["closureComplete"]!=true||actual["status"]!="supported"||*budget<16{continue;}*budget-=16;
  let rendered=if s.language=="en"{realize_scoped_leaf(s,&json!(node.atom),grant,c)}else{surface_graph::realize_multilingual(s,&node.atom,grant,c).map(|p|p.and_then(|r|r["text"].as_str().map(str::to_owned)))};
  let Some(text)=(match rendered{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)})else{continue;};
  if s.responses.iter().any(|r|r["text"].as_str().is_some_and(|v|v.contains(&text))){continue;}
  supported.insert(key,json!({"text":text,"atom":node.atom,"sources":node.sources,"epistemic":node.epistemic,"actualIndependentAnswerProofGroups":original,"actualNativePremiseBeliefId":node.id,"actualPremiseDerivationParents":node.parents,"actualNativeRuleIdentity":node.rule,"actualCurrentProof":actual,"actualLogicalPremiseNotAdditionalObservation":true}));
 }
 Ok(supported.into_values().collect())
}
/// A verified response gets a rhetorical plan from actual owner preference
/// history and actual answer evidence. More detail is a concatenated content
/// proof, not a stored answer template. Brief mode preserves original factual
/// answer and uncertainty; it does not discard verified structured evidence.
pub(super) fn finalize(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 if s.phase!="done"||!matches!(s.language.as_str(),"en"|"fr"|"de"|"ja")||s.meaning["act"]!="query"||s.answers["closureComplete"]!=true||s.responses.is_empty()||s.answers["nativePragmaticResponsePlan"].is_object(){return Ok(());}let status=s.answers["status"].as_str().unwrap_or("").to_owned();let mut state=identity(s);if status=="supported"||status=="refuted"{bump(&mut state,"groundedAnswers",&s.source);}else if status=="unknown"||status=="inconsistent"{bump(&mut state,"uncertaintyAcknowledged",&s.source);}
 let target_scope=if s.meaning["explain"]==true{"explanation"}else{"answer"};let pref=preference(s,target_scope,"verbosity").cloned().unwrap_or(Value::Null);let register=preference(s,target_scope,"register").cloned().unwrap_or(Value::Null);let roots=response_source_dependencies(&json!({"answers":s.answers,"preference":pref,"register":register}));if !pref.is_object()&&!register.is_object(){dependencies(&mut state,&s.source,roots);if registered_utterance(&s.source){store_experience(s,state,grant)?;}return Ok(());}
 let mut moves=vec![json!({"move":"direct-verified-answer","responseRecords":s.responses.len(),"proofStatus":status})];if pref["value"]=="detailed"&&pref["negativePreference"]!=true&&status=="supported"&&s.meaning["explain"]!=true{
  let budget=grant["work"].as_u64().unwrap_or(0);let mut remaining=budget;let supporting=supporting_premises(s,grant,cancel,&mut remaining)?;if remaining<budget{experience(s,"language.source-pragmatic-proof-detail",budget.saturating_sub(remaining),Some(!supporting.is_empty()),Value::Null);}
  if !supporting.is_empty(){let intro=match s.language.as_str(){"fr"=>"Les éléments qui étayent cette réponse :","de"=>"Die Belege für diese Antwort:","ja"=>"この回答を支える根拠：",_=>if register["value"]=="formal"&&register["negativePreference"]!=true{"Supporting evidence:"}else if register["value"]=="casual"&&register["negativePreference"]!=true{"Here's what I based that on:"}else{"This follows from these established relationships:"}};let composed=match compositional_response::realize(s,&supporting,grant,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>None};let (sentences,realization)=composed.unwrap_or_else(||(supporting.iter().filter_map(|v|v["text"].as_str()).collect::<Vec<_>>().join(" "),Value::Null));s.responses.push(json!({"text":format!("{intro} {sentences}"),"basis":"native-adaptive-source-rhetorical-plan"}));moves.push(json!({"move":"supporting-explanation","content":supporting,"ownerPreferenceSource":pref["source"],"nativeCompositionalRealization":realization}));}
 }
 if status=="unknown"||status=="inconsistent"{moves.push(json!({"move":"preserve-uncertainty","proofStatus":status}));}bump(&mut state,"adaptiveDiscoursePlans",&s.source);dependencies(&mut state,&s.source,roots);if registered_utterance(&s.source){store_experience(s,state,grant)?;}s.answers["pragmaticExperience"]=json!({"source":s.source,"adaptiveRhetoricalPlanApplied":true,"verifiedAnswerStatus":status,"inventedOwnerFeedback":false,"centralAffectIdentityChanged":false});s.answers["nativePragmaticResponsePlan"]=json!({"schema":SCHEMA,"responseScope":target_scope,"learnedVerbosityPreference":pref,"learnedRegisterPreference":register,"rhetoricalMoves":moves,"structuredProofRetained":true,"identityCopiedFromOwner":false,"semanticAnswerUnchanged":true,"externalEffectsAuthorized":false});Ok(())
}

/// Revoke only withdrawn owner source records; the product's independent
/// communication identity is not a copy of the owner's personal wording.
pub(super) fn retained_after_retraction(s:&Interaction,removed:&BTreeSet<String>)->Value{let mut out=json!({});let live=s.discourse[LIVE_PREFS].as_array().into_iter().flatten().filter(|r|live_record_current(s,r)&&r["source"].as_str().is_some_and(|id|!removed.contains(id))).cloned().collect::<Vec<_>>();if !live.is_empty(){out[LIVE_PREFS]=json!(live);}let live_reports=reports(s,true).into_iter().filter(|r|r["source"].as_str().is_some_and(|id|!removed.contains(id))).collect::<Vec<_>>();if !live_reports.is_empty(){if let Some(latest)=live_reports.iter().rev().find(|r|r["actualSourceConditionalReport"]==false&&r["actualOriginalSourceReportTemporalScope"]=="present-source-state"){out[LIVE_REPORTED]=latest.clone();}out[LIVE_REPORT_HISTORY]=json!(live_reports);}let local=&s.discourse[LOCAL_PREFS];if local["actualOriginalOwnerSource"].as_str().is_some_and(|id|id==s.source&&!removed.contains(id)&&(registered_utterance(id)||local["preferences"].as_array().into_iter().flatten().all(|r|live_record_current(s,r)))){out[LOCAL_PREFS]=local.clone();}if let Some(rows)=s.discourse[PREFS].as_array(){let retained=rows.iter().filter(|r|r["source"].as_str().is_some_and(|id|!removed.contains(id))).cloned().collect::<Vec<_>>();if !retained.is_empty(){out[PREFS]=json!(retained);}}let retained_reports=stored_reports(s,false).into_iter().filter(|r|r["source"].as_str().is_some_and(|id|!removed.contains(id))).collect::<Vec<_>>();if !retained_reports.is_empty(){if let Some(latest)=retained_reports.iter().rev().find(|r|r["actualSourceConditionalReport"]==false&&r["actualOriginalSourceReportTemporalScope"]=="present-source-state"){out[REPORTED]=latest.clone();}out[REPORT_HISTORY]=json!(retained_reports);}if let Some(state)=s.discourse.get(STATE){let mut state=state.clone();let retained=if state["sourceExperiences"].as_object().is_some(){let rows=state["sourceExperiences"].as_object().into_iter().flat_map(|m|m.iter()).filter(|(source,experience)|!removed.contains(*source)&&experience["dependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).all(|root|!removed.contains(root))).map(|(source,experience)|(source.clone(),experience.clone())).collect::<serde_json::Map<String,Value>>();Value::Object(rows)}else{migration_sources(&out[PREFS],&out[REPORTED])};state["sourceExperiences"]=retained;recompute_experience(&mut state);out[STATE]=state;}out}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut out=s.discourse[PREFS].as_array().into_iter().flatten().filter_map(|r|r["source"].as_str().filter(|v|registered_utterance(v))).map(str::to_owned).collect::<BTreeSet<_>>();if let Some(source)=s.discourse[LOCAL_PREFS]["actualOriginalOwnerSource"].as_str().filter(|id|*id==s.source.as_str()&&(registered_utterance(id)||s.discourse[LOCAL_PREFS]["preferences"].as_array().into_iter().flatten().any(|r|live_record_current(s,r)))){out.insert(source.into());}for row in stored_reports(s,false).into_iter().chain(stored_reports(s,true)){if let Some(source)=row["source"].as_str(){out.insert(source.to_owned());}}for row in s.discourse[LIVE_PREFS].as_array().into_iter().flatten().chain(std::iter::once(&s.discourse[LIVE_REPORTED])){if live_record_current(s,row){if let Some(root)=row["source"].as_str(){out.insert(root.to_owned());}}}for (id,row) in s.discourse[STATE]["sourceExperiences"].as_object().into_iter().flat_map(|m|m.iter()){if registered_utterance(id){out.insert(id.clone());}out.extend(row["dependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}out}
