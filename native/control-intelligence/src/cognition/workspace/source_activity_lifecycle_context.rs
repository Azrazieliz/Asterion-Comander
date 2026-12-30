//! Ordinary shared source-contract lifecycle acquisition. The retained graph
//! is contextual evidence, not a calendar, permission, or independent world fact.
use super::*;
use control_cognitive_execution_core::source_activity_lifecycle::{self as lifecycle,Plan};
const KEY:&str="nativeSourceActivityLifecycleContext";
pub(super) const CURRENT:&str="nativeCurrentActivityLifecycleSourceProof";
fn sha(v:&str)->String{asterion_store::persistence::hash(v.as_bytes())}
fn pin(v:&Value)->String{sha(&v.to_string())}
fn scope(s:&Interaction)->Value{json!([meaning_context::project_identity(s),meaning_context::ephemeral_elysium_context(s)])}
fn retained(s:&Interaction)->Plan{
 let record=&s.discourse[KEY];let b=&record["body"];
 if b["schema"]!="asterion.control.retained-source-activity-lifecycle/1"||record["digest"]!=pin(b)||b["scope"]!=scope(s){return Plan::default()}
 let Ok(plan)=serde_json::from_value::<Plan>(b["plan"].clone())else{return Plan::default()};
 if !plan.original_sources.is_disjoint(&s.evidence.current_scope_revoked_roots())||plan.original_sources.iter().any(|r|!meaning_context::contextual_owner_source(s,r)){return Plan::default()}
 plan
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{retained(s).original_sources}
fn lexical(s:&Interaction,contract:&Value,lang:&str,memory:u64,c:&AtomicBool)->Result<Value,String>{
 if lang=="en"{return Ok(Value::Null)}
 if !matches!(lang,"fr"|"de"|"ja"){return Ok(Value::Null)}
 let mut bank=control_language_structure::interlingual_bank::Bank::new(memory);
 let pack=control_language_structure::multilingual_pack::get(lang,memory/2).ok().flatten();let mut rows=vec![];let mut seen=BTreeSet::new();
 for token in contract["sourceTokens"].as_array().into_iter().flatten(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: source lifecycle lexical acquisition".into())}
  let Some([a,b])=serde_json::from_value::<[usize;2]>(token["originalSpan"].clone()).ok()else{continue};
  let Some(original)=s.text.get(a..b).filter(|r|Some(*r)==token["originalText"].as_str())else{continue};
  let part=match token["partOfSpeech"].as_str(){Some("NOUN"|"PROPN")=>"n",Some("VERB")=>"v",Some("ADJ")=>"a",Some("ADV")=>"r",Some("DET") if token["dependentRole"].as_str().is_some_and(|r|r.starts_with("obl"))&&original.contains(['\'', '’'])=>"n",_=>continue};
  let raw=original.to_lowercase();if !seen.insert((raw.clone(),part)){continue}
  let mut forms=BTreeSet::from([raw.clone()]);if lang=="fr"{if let Some((article,noun))=raw.split_once(['\'', '’']){if matches!(article,"l"|"d")&&!noun.is_empty(){forms.insert(noun.to_owned());}}}
  if let Some(model)=pack.and_then(|p|p.model.semantic.as_ref()){forms.extend(model.lemmas(&raw));}
  let mut senses=vec![];let mut words=BTreeSet::new();for form in forms{
   let v=match bank.translate(lang,"en",&form,Some(part),&s.text,c){Ok(v)=>v,Err(e) if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>continue};
   for sense in v["sourceSenseAlternatives"].as_array().into_iter().flatten(){for target in sense["targetOriginalSourceCandidates"].as_array().into_iter().flatten(){if let Some(w)=target["targetLexicalForm"].as_str(){words.insert(w.to_lowercase());}}senses.push(sense.clone());}
  }
  rows.push(json!({"actualOriginalSourceToken":token,"actualOriginalTerm":raw,"part":part,"actualSourceInterlingualCandidateForms":words,"actualNativeOriginalSenseEvidence":senses,"actualLexicalCandidatesNotQualifiedWholeUtteranceMeaning":true}));
 }
 Ok(json!({"actualNativeSourceLexicalProposals":rows}))
}
fn current(s:&Interaction,contract:&Value)->bool{
 let b=&s.discourse[CURRENT]["body"];s.discourse[CURRENT]["digest"]==pin(b)&&b["source"]==s.source&&b["textSha256"]==sha(&s.text)&&b["contractSha256"]==pin(contract)&&b["scope"]==scope(s)&&b["planSha256"]==pin(&json!(retained(s)))
}
/// Nonterminal acquisition; unrelated turns do not replace the plan. There
/// is no new source grammar branch or effect authorization.
pub(super) fn acquire(s:&mut Interaction,contract:&Value,grant:&Value,c:&AtomicBool)->Result<(),String>{
 if contract["originalObjective"]!=s.text||!meaning_context::contextual_owner_source(s,&s.source)||compound::active(s){return Ok(())}
 if current(s,contract){return Ok(())}
 let lang=source_requested_operation::language_for_structure(s,grant)?;let prior=retained(s);
 // Foreign correction/reference proposals are only needed if this exact
 // context already contains planned activities. English acquisition uses
 // the existing original roles rather than lexical translation.
 if lang!="en"&&prior.activities.is_empty(){return Ok(())}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let resident=interaction_admission_extent(s)?.saturating_mul(8);let free=memory.saturating_sub(resident);
 if free<1<<20{return Ok(())}
 // Do not pay for a foreign lexical acquisition on an unrelated topic:
 // a retained named participant or an explicit dependency question can
 // supply a source binding. When ambiguous, the general path remains open.
 if lang!="en"&&!prior.activities.values().any(|a|s.text.to_lowercase().contains(&a.subject.to_lowercase()))&&!contract["actualOriginalRequestSentenceSegments"].as_array().into_iter().flatten().any(|r|r["questionPunctuation"]==true){return Ok(())}
 let proposals=lexical(s,contract,&lang,free/2,c)?;
 let plan=lifecycle::advance(&prior,&s.source,&s.text,contract,&proposals)?;
 if plan.activities.is_empty(){return Ok(())}
 let proof=lifecycle::inquire(&plan,&s.source,&s.text,contract,&proposals)?;
 let body=json!({"schema":"asterion.control.retained-source-activity-lifecycle/1","scope":scope(s),"plan":plan});let next=json!({"body":body,"digest":pin(&body)});
 let current_body=json!({"source":s.source,"textSha256":sha(&s.text),"contractSha256":pin(contract),"scope":scope(s),"planSha256":pin(&json!(plan)),"language":lang,"lexical":proposals,"proof":proof});
 let receipt=json!({"body":current_body,"digest":pin(&current_body)});
 let bytes=serialized_extent(&next)?.saturating_add(serialized_extent(&receipt)?).saturating_mul(8);
 if bytes>free/2{return Ok(())}
 if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[KEY]=next;s.discourse[CURRENT]=receipt;Ok(())
}
fn replay(s:&Interaction)->Option<(Value,String,bool)>{
 let contract=source_requested_operation::cached_current_contract(s)?;if !current(s,contract){return None}
 let b=&s.discourse[CURRENT]["body"];let plan=retained(s);let proof=lifecycle::inquire(&plan,&s.source,&s.text,contract,&b["lexical"]).ok()?;
 if proof!=b["proof"]{return None}
 let answers=proof["actualSourceScopedActivityAnswers"].as_array()?.as_slice();if answers.is_empty(){return None}
 // An unresolved correction cannot support a completed answer to this gate.
 if !plan.unresolved.is_empty()||answers.iter().any(|r|r["actualMissingActivityPrerequisiteIds"].as_array().is_none_or(|v|!v.is_empty())){return None}
 let surface=lifecycle::render(&proof,b["language"].as_str()?);if surface.trim().is_empty(){return None}
 let questions=contract["actualOriginalRequestSentenceSegments"].as_array()?;let complete=questions.iter().filter(|r|r["questionPunctuation"]==true).all(|q|answers.iter().any(|a|a["actualOriginalQueryScope"]==q["byteSpan"]));
 Some((proof,surface,complete))
}
pub(super) fn available(s:&Interaction)->bool{replay(s).is_some()}
pub(super) fn answer(s:&mut Interaction,_grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: source lifecycle question".into())}
 let Some((proof,surface,complete))=replay(s)else{return Ok(false)};
 // A mixed request with additional unproved question clauses must go through
 // the common scope reconsideration process, not a terminal whole success.
 let contract=source_requested_operation::cached_current_contract(s).ok_or("E_INTEGRITY: current source lifecycle contract lost")?;
 let unresolved=contract["actualOriginalRequestSentenceSegments"].as_array().into_iter().flatten().filter(|r|r["questionPunctuation"]==true&&!proof["actualSourceScopedActivityAnswers"].as_array().into_iter().flatten().any(|p|p["actualOriginalQueryScope"]==r["byteSpan"])).cloned().collect::<Vec<_>>();
 s.meaning=json!({"act":"source-planned-activity-dependency-query","originalSource":s.source,"actualExactNativePlanProof":true,"externalEffectsAuthorized":false});
 s.answers=json!({"status":if complete{"source-planned-activity-dependency-answer"}else{"source-planned-activity-dependency-partial"},"actualNativeSourceActivityLifecycleProof":proof,"actualUnresolvedOriginalScopes":unresolved,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":surface,"basis":"exact-source-planned-activity-dependency-proof"}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;Ok(true)
}
pub(super) fn validated(s:&Interaction,complete:bool)->bool{
 let Some((proof,surface,all_questions))=replay(s)else{return false};
 s.meaning["act"]=="source-planned-activity-dependency-query"&&s.answers["actualNativeSourceActivityLifecycleProof"]==proof&&(!complete||all_questions)&&s.answers["externalEffectsAuthorized"]==false&&s.responses.iter().any(|r|r["basis"]=="exact-source-planned-activity-dependency-proof"&&r["text"]==surface)
}
