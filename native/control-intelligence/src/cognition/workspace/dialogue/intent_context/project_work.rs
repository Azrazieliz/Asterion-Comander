//! Per-turn Work intent projection. Host receipts are not cognitive-store
//! sources: only the current authenticated project projection may supply
//! their objective/status. Selection stores identity, never host source roots.
use super::*;
const SCHEMA:&str="asterion.control.project-work-intent-context/1";
const SELECT:&str="selectedProjectWorkIntent";
const PENDING:&str="pendingProjectWorkIntent";
const CORRECTIONS:&str="projectWorkIntentCorrectionProposals";
fn string(v:&Value,max:usize)->bool{v.as_str().is_some_and(|x|!x.trim().is_empty()&&x.len()<=max)}
pub(super) fn projection(v:Option<&Value>)->Result<Value,String>{
 let Some(v)=v.filter(|v|!v.is_null())else{return Ok(Value::Null);};
 if v["schema"]!=SCHEMA||v["project"].is_null()||!serde_json::to_vec(&v["project"]).is_ok_and(|b|b.len()<=4096){return Err("E_INPUT: project Work continuity identity".into());}
 let rows=v["rows"].as_array().ok_or("E_TYPE: project Work intent rows")?;
 if rows.len()>64{return Err("E_RESOURCE: project Work intent rows".into());}
 let mut seen=BTreeSet::new();let mut result=vec![];
 for r in rows{
  if !string(&r["taskId"],1024)||!string(&r["requestDigest"],1024)||!string(&r["sourceRoot"],1024)||!string(&r["status"],256)||!string(&r["objective"],65536)||!r["resultDigest"].is_null()&&!r["resultDigest"].as_str().is_some_and(|x|x.len()<=1024){return Err("E_TYPE: project Work intent row".into());}
  if !seen.insert(r["taskId"].to_string()){return Err("E_INTEGRITY: duplicate project Work task identity".into());}
  result.push(json!({"taskId":r["taskId"],"requestDigest":r["requestDigest"],"resultDigest":r["resultDigest"],"status":r["status"],"objective":r["objective"],"sourceRoot":r["sourceRoot"],"observedAtMs":r["observedAtMs"]}));
 }
 Ok(json!({"schema":SCHEMA,"project":v["project"],"rows":result,"observedAtMs":v["observedAtMs"],"externalEffectsAuthorized":false}))
}
fn rows(s:&Interaction)->impl Iterator<Item=&Value>{s.project_intent_continuity["rows"].as_array().into_iter().flatten()}
fn identity(s:&Interaction,r:&Value)->Value{json!({"project":s.project_intent_continuity["project"],"taskId":r["taskId"],"requestDigest":r["requestDigest"],"resultDigest":r["resultDigest"]})}
fn matches_identity(s:&Interaction,r:&Value,id:&Value)->bool{identity(s,r)==*id}
fn selected(s:&Interaction)->Option<&Value>{rows(s).find(|r|matches_identity(s,r,&s.discourse[SELECT]["identity"]))}
fn same_request(s:&Interaction,r:&Value,id:&Value)->bool{let actual=identity(s,r);["project","taskId","requestDigest"].iter().all(|k|actual[*k]==id[*k])}
fn owner_record_valid(s:&Interaction,v:&Value)->bool{v["ownerSource"].as_str().is_some_and(registered_utterance)&&rows(s).any(|r|same_request(s,r,&v["identity"]))}
fn report_row(s:&Interaction,r:&Value)->Value{
 let corrections=s.discourse[CORRECTIONS].as_array().into_iter().flatten().filter(|v|owner_record_valid(s,v)&&same_request(s,r,&v["identity"])).map(|v|{let mut v=v.clone();v["workResultRevisionChanged"]=json!(v["identity"]["resultDigest"]!=r["resultDigest"]);v}).collect::<Vec<_>>();
 json!({"kind":"host-project-work-intent","identity":identity(s,r),"originalObjective":r["objective"],"hostReportedStatus":r["status"],"hostWorkRoot":r["sourceRoot"],"hostObservedAtMs":r["observedAtMs"],"ownerCorrectionProposals":corrections,"hostStatusIsNotFulfillment":true,"objectiveConditionsNotWorldFacts":true,"externalEffectsAuthorized":false})
}
fn set_selection(s:&mut Interaction,r:&Value){if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[SELECT]=json!({"identity":identity(s,r),"ownerSource":s.source});s.discourse.as_object_mut().map(|o|o.remove(PENDING));}
fn words(v:&str)->BTreeSet<String>{v.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(|w|w.to_lowercase()).collect()}
fn contains_phrase(hay:&str,needle:&str)->bool{let hay=normalize(hay);let needle=normalize(needle);if needle.is_empty(){return false;}let h=hay.split_whitespace().collect::<Vec<_>>();let n=needle.split_whitespace().collect::<Vec<_>>();!n.is_empty()&&h.windows(n.len()).any(|w|w==n.as_slice())}
fn lexical_witness(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}
 let language=if matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){s.language.clone()}else{automatic_language::candidates(s,grant)?.languages.first().cloned().unwrap_or_else(||"en".into())};
 let pack=if language=="en"{None}else{control_language_structure::multilingual_pack::get(&language,memory)?};
 let model=if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}}else if let Some(ref p)=pack{&p.model}else{return Ok(None);};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let Some(nodes)=graph["tokens"].as_array()else{return Ok(None);};
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut dictionary=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let categories:[(&str,&[(&str,&str)]);3]=[
 ("review",&[("status","n"),("progress","n"),("completion","n"),("remainder","n"),("report","n"),("review","v"),("report","v"),("check","v"),("progress","v"),("finish","v"),("remain","v"),("complete","a")]),
 ("repair",&[("correction","n"),("revision","n"),("rectification","n"),("correct","v"),("revise","v"),("actually","r"),("rather","r")]),
 ("generic",&[("task","n"),("work","n"),("project","n"),("objective","n"),("goal","n"),("request","n"),("result","n")])];
 let mut anchors=BTreeMap::new();for(kind,terms)in categories{let mut all=BTreeSet::new();for (w,p) in terms{all.extend(english.original_candidates(w,p,cancel)?.into_keys());}anchors.insert(kind,all);}
 let mut concepts=vec![];let mut mentions=vec![];let mut deictic=false;let mut question=s.text.trim_end().ends_with(['?','？']);let mut imperative=false;let mut correction_marker=false;
 for n in nodes{
  let pos=n["partOfSpeech"].as_str().unwrap_or("");let tag=n["tag"].as_str().unwrap_or("");let root=n["head"]==0;
  question|=tag.contains("PronType=Int");imperative|=root&&tag.contains("Mood=Imp");
  let raw=n["surface"].as_str().unwrap_or("");
  deictic|=tag.contains("PronType=Dem")||pos=="PRON"&&tag.contains("Person=3")||language=="en"&&pos=="PRON"&&matches!(raw.to_lowercase().as_str(),"it"|"they"|"this"|"that");
  let part=match pos{"NOUN"=>"n","VERB"=>"v","ADJ"=>"a","ADV"=>"r","PROPN"=>{mentions.push(json!({"surface":raw,"forms":[raw.to_lowercase()],"sourceSpan":n["byteSpan"],"synsets":[]}));continue;},_=>continue};
  let mut forms=BTreeSet::from([raw.to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(raw));}if let Some(ref p)=pack{forms.extend(p.finite_source_lemmas.get(&raw.to_lowercase()).into_iter().flatten().cloned());}
  let mut senses=BTreeSet::new();for f in &forms{if language=="en"{senses.extend(english.original_candidates(f,part,cancel)?.into_keys());}else{senses.extend(dictionary.english_senses(&language,f,Some(pos),cancel)?.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)));}}
  let mut generic=false;for(kind,ids)in &anchors{let overlap=senses.intersection(ids).cloned().collect::<Vec<_>>();if overlap.is_empty(){continue;}
   generic=true;concepts.push(json!({"kind":kind,"surface":raw,"sourceSpan":n["byteSpan"],"originalConceptSynsets":overlap}));
   if *kind=="repair"{let end=n["byteSpan"][1].as_u64().unwrap_or(0)as usize;let start=n["byteSpan"][0].as_u64().unwrap_or(u64::MAX)as usize;correction_marker|=root||start<40&&s.text.get(end..).is_some_and(|v|v.trim_start().starts_with([',',':','、','：']));}
  }
  if !generic&&matches!(pos,"NOUN"|"PROPN"){mentions.push(json!({"surface":raw,"forms":forms,"sourceSpan":n["byteSpan"],"synsets":senses}));}
 }
 // Bare imperatives with no syntactic subject can be status questions only
 // for a read/review speech act, not an actual request to finish the Work.
 let review=concepts.iter().any(|r|r["kind"]=="review");
 let imperative_review=imperative&&concepts.iter().any(|r|r["kind"]=="review"&&matches!(r["surface"].as_str().unwrap_or("").to_lowercase().as_str(),"report"|"review"|"check"));
 if !(review&&(question||imperative_review)||correction_marker&&!question){return Ok(None);}
 let original_repair=if correction_marker&&!question{super::super::cross_context_correction::factorized_marker(s,&language,grant,cancel)?.unwrap_or(Value::Null)}else{Value::Null};
 Ok(Some(json!({"language":language,"originalOwnerSource":s.source,"originalOwnerText":s.text,"actualOriginalOwnerRepairOperator":original_repair,"operation":if correction_marker&&!question{"correction-proposal"}else{"review"},"sourceGraph":graph,"sourceConcepts":concepts,"sourceMentions":mentions,"deictic":deictic,"sourceQuestion":question,"sourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,&graph,&Value::Null).unwrap_or(Value::Null),"hostWorkIntentDoesNotAuthorizeExecution":true})))
}
fn work_candidates(s:&Interaction,w:&Value,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mut exact=vec![];let mut proposed=vec![];let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);
 for r in rows(s){
  if cancel.load(Ordering::Acquire){break;}
  let objective=r["objective"].as_str().unwrap_or("");let id=r["taskId"].as_str().unwrap_or("");
  let name=contains_phrase(&s.text,id)||contains_phrase(&s.text,objective);
  let deictic=w["deictic"]==true&&selected(s).is_some_and(|v|v==r);
  let objective_words=words(objective);let mut direct=vec![];let mut lexical=vec![];
  for n in w["sourceMentions"].as_array().into_iter().flatten(){
   let forms=n["forms"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();
   if forms.iter().any(|f|objective_words.contains(*f)){direct.push(n.clone());continue;}
   let senses=n["synsets"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
   if senses.is_empty(){continue;}
   for f in objective_words.iter().take(128){let ids=english.original_candidates(f,"n",cancel)?.into_keys().filter(|v|senses.contains(v.as_str())).collect::<Vec<_>>();if !ids.is_empty(){lexical.push(json!({"queryMention":n,"objectiveWord":f,"sharedOriginalSynsets":ids,"identityNotEstablished":true}));break;}}
  }
  let receipt=json!({"identity":identity(s,r),"exactTaskOrObjectiveReference":name,"revalidatedSelectedReference":deictic,"directOriginalWordMentions":direct,"lexicalTopicProposals":lexical});
  if name||deictic||!direct.is_empty(){exact.push(receipt);}else if !lexical.is_empty(){proposed.push(receipt);}
 }
 Ok(if exact.is_empty(){proposed}else{exact})
}
fn finish(s:&mut Interaction,r:&Value,w:&Value,explicit:bool,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let language=w["language"].as_str().unwrap_or("en");
 set_selection(s,r);let id=identity(s,r);let correction=w["operation"]=="correction-proposal";
 if correction{
  let owner=w["originalOwnerSource"].as_str().filter(|v|registered_utterance(v)).unwrap_or(&s.source);
  let original=w["originalOwnerText"].as_str().unwrap_or(&s.text).chars().take(8192).collect::<String>();
  let revision=super::project_revision::construct(s,r["objective"].as_str().unwrap_or(""),w,grant,cancel)?;
  let mut previous=s.discourse[CORRECTIONS].as_array().cloned().unwrap_or_default();
  previous.retain(|v|owner_record_valid(s,v)&&v["ownerSource"]!=owner);
  previous.push(json!({"identity":id,"ownerSource":owner,"ownerSelectionSource":s.source,"ownerCorrectionText":original,"originalOwnerObligationContract":w["sourceObligationContract"],"ownerSelectedTask":explicit,"revisionProposalDigest":digest("control.project-work-owner-revision",&revision).ok(),"state":"owner-revision-proposed","hostObjectiveChanged":false,"requiresWorkReassessment":true,"notWorldFact":true}));
  if previous.len()>24{previous.drain(..previous.len()-24);}
  s.discourse[CORRECTIONS]=json!(previous);
  s.answers=json!({"projectRevisionProposal":revision});
 }
 let row=report_row(s,r);
 let objective=r["objective"].as_str().unwrap_or("");let status=r["status"].as_str().unwrap_or("");
 let intro=match(language,correction){("fr",true)=>"J’ai relié votre correction à cet objectif de travail. Elle reste à réévaluer ; l’objectif enregistré n’a pas été modifié.",("de",true)=>"Ich habe Ihre Korrektur diesem Arbeitsziel zugeordnet. Das gespeicherte Ziel wurde nicht geändert und muss erneut bewertet werden.",("ja",true)=>"訂正をこの作業目標に関連付けました。保存済み目標は変更されておらず、再評価が必要です。",(_,true)=>"I’ve linked your correction to this Work objective. The stored objective is unchanged and needs reassessment.",("fr",false)=>"État communiqué par le système de travail (pas une preuve d’achèvement)",("de",false)=>"Vom Arbeitssystem gemeldeter Status (kein Nachweis der Erfüllung)",("ja",false)=>"作業システムの報告状態（達成の証明ではありません）",_=>"Work system status (not proof of fulfillment)"};
 let text=if correction{format!("{intro}\n{objective}")}else{format!("{objective}\n{intro}: {status}.")};
 s.meaning=json!({"act":"source-project-work-context","originalSource":s.source,"projectWorkIdentity":id,"sourceObligationContract":w["sourceObligationContract"],"operation":w["operation"],"readOnly":true});
 let revision=s.answers["projectRevisionProposal"].clone();
 s.answers=json!({"projectRevisionProposal":revision,"status":if correction{"project-work-revision-proposed"}else{"project-work-context-reviewed"},"projectWorkIntent":row,"originalIntentWitness":w,"hostObjectiveChanged":false,"executionInferred":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":text}));s.language=language.into();s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(true)
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||rows(s).next().is_none()||s.text.len()>4096{return Ok(false);}
 let pending=s.discourse[PENDING].clone();
 if let Some(choices)=pending["choices"].as_array().filter(|_|pending["ownerSource"].as_str().is_some_and(registered_utterance)){
  let text=s.text.trim();let n=text.strip_prefix("option ").unwrap_or(text).parse::<usize>().ok().and_then(|v|v.checked_sub(1));
  let exact=choices.iter().filter(|v|v["taskId"].as_str()==Some(text)).collect::<Vec<_>>();
  let choice=n.and_then(|i|choices.get(i)).or_else(||if let [r]=exact.as_slice(){Some(*r)}else{None});
  if let Some(choice)=choice{let candidate=rows(s).find(|r|matches_identity(s,r,choice)).cloned();if let Some(r)=candidate{return finish(s,&r,&pending["witness"],true,grant,cancel);}s.discourse.as_object_mut().map(|o|o.remove(PENDING));}
 }
 let Some(w)=lexical_witness(s,grant,cancel)?else{return Ok(false);};let candidates=work_candidates(s,&w,grant,cancel)?;
 if candidates.is_empty(){return Ok(false);}
 if let [v]=candidates.as_slice(){if v["exactTaskOrObjectiveReference"]==true||v["revalidatedSelectedReference"]==true||v["directOriginalWordMentions"].as_array().is_some_and(|a|!a.is_empty()){let row=rows(s).find(|r|matches_identity(s,r,&v["identity"])).cloned();if let Some(r)=row{return finish(s,&r,&w,false,grant,cancel);}}}
 let identities=candidates.iter().map(|r|r["identity"].clone()).collect::<Vec<_>>();
 let labels=identities.iter().enumerate().filter_map(|(i,id)|rows(s).find(|r|matches_identity(s,r,id)).map(|r|format!("{}. {}",i+1,r["objective"].as_str().unwrap_or("")))).collect::<Vec<_>>().join("\n");
 if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[PENDING]=json!({"ownerSource":s.source,"choices":identities,"witness":w});
 s.meaning=json!({"act":"source-project-work-context","originalSource":s.source,"ambiguous":true});
 let language=w["language"].as_str().unwrap_or("en");let intro=match language{"fr"=>"Quel objectif de travail voulez-vous dire ?","de"=>"Welches Arbeitsziel meinen Sie?","ja"=>"どの作業目標のことですか？",_=>"Which Work objective do you mean?"};
 s.responses.push(json!({"text":format!("{intro}\n{labels}")}));s.answers=json!({"status":"project-work-context-ambiguous","choices":candidates,"externalEffectsAuthorized":false});reject(s,"project-work-intent-selection",json!({"choices":identities}));Ok(true)
}
pub(super) fn observe(s:&mut Interaction){
 // The ephemeral view is regenerated from the current host projection.
 // Anything stale is discarded even across a resumed conversation.
 let selected_valid=selected(s).is_some();
 if !selected_valid{s.discourse.as_object_mut().map(|o|o.remove(SELECT));}
 let valid=s.discourse[CORRECTIONS].as_array().into_iter().flatten().filter(|v|owner_record_valid(s,v)).cloned().collect::<Vec<_>>();
 if !valid.is_empty(){s.discourse[CORRECTIONS]=json!(valid);}else{s.discourse.as_object_mut().map(|o|o.remove(CORRECTIONS));}
 let pending_valid=s.discourse[PENDING]["choices"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(|id|rows(s).any(|r|matches_identity(s,r,id))));
 if !pending_valid{s.discourse.as_object_mut().map(|o|o.remove(PENDING));}
 if rows(s).next().is_none(){return;}
 // Link exact common source terms to native retained intentions as
 // topical associations only; neither identity nor truth is inferred.
 let native=super::rows(s);let mut edges=vec![];let mut nodes=vec![];
 for r in rows(s){let id=identity(s,r);let objective=normalize(r["objective"].as_str().unwrap_or(""));if objective.is_empty(){continue;}
  for n in &native{let text=normalize(n["originalText"].as_str().unwrap_or(""));if !text.is_empty()&&text==objective{edges.push(json!({"workIdentity":id,"nativeIntentIdentity":n["identity"],"kind":"exact-objective-text-association","identityOrFulfillmentInferred":false}));}}
  nodes.push(report_row(s,r));
 }
 if s.answers.is_object(){s.answers["projectWorkIntentContext"]=json!({"schema":SCHEMA,"project":s.project_intent_continuity["project"],"nodes":nodes,"edges":edges,"selectedIdentity":selected(s).map(|r|identity(s,r)),"ephemeralHostProjection":true,"durableCognitiveSourceRootsAdded":false,"worldFactsAsserted":false});}
}
