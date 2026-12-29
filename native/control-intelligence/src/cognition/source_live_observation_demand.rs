//! Read-only native source-observer selection for an already active visual
//! conversation. This does not acquire a frame or authorize any new capture.
//! Exact original source roles and independent acquired lexical concepts
//! establish a *candidate* demand before host chooses an admitted endpoint.
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::{Mutex,OnceLock,atomic::{AtomicBool,Ordering}},time::Instant};
fn hash(v:&str)->String{asterion_store::persistence::hash(v.as_bytes())}
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native live observation demand".into())}else{Ok(())}}
/// The foreground source-demand pass and ordinary objective executive use
/// the same exact native structural contract. Keep only the active original
/// invocation's reusable representation; never store an answer, authority,
/// acoustic source bytes or acquired facts here.
struct Entry{invocation:String,source:String,text_sha:String,structure_revision:String,language:String,contract:Value,resident:u64,stored:Instant,generation:u64}
static CONTRACTS:OnceLock<Mutex<BTreeMap<String,Entry>>>=OnceLock::new();
fn contracts()->&'static Mutex<BTreeMap<String,Entry>>{CONTRACTS.get_or_init(||Mutex::new(BTreeMap::new()))}
fn valid_invocation(v:&str)->bool{!v.is_empty()&&v.len()<=256&&!v.chars().any(char::is_control)}
fn transient_source(v:&str)->bool{v.strip_prefix("transient:").is_some_and(|id|id.len()==64&&id.bytes().all(|b|b.is_ascii_hexdigit()))}
fn current_lease(lease:&str)->bool{super::workspace::source_packet_lease_current(lease)}
fn lease_generation(lease:&str)->Option<u64>{super::workspace::source_packet_lease_generation(lease)}
fn exact_contract(contract:&Value,text:&str)->bool{
 contract["originalObjective"]==text&&contract["originalSha256"]==hash(text)&&contract["actualSourceDiscourseSegmentationProfile"]=="native-original-sentence-local-contract/2"&&
 contract["sourceTokens"].as_array().is_some_and(|tokens|tokens.iter().all(|t|{
  t["originalSpan"][0].as_u64().zip(t["originalSpan"][1].as_u64()).and_then(|(a,b)|usize::try_from(a).ok().zip(usize::try_from(b).ok())).and_then(|(a,b)|text.get(a..b)).is_some_and(|v|t["originalText"]==v)
 }))
}
fn retain_contract(q:&Value,text:&str,model:&control_language_structure::StructureModel,contract:&Value,memory:u64,generation:Option<u64>){
 let(Some(lease),Some(invocation),Some(source))=(q["sourcePacketLease"].as_str(),q["actualOriginalDialogueInvocation"].as_str(),q["actualOriginalDialogueSource"].as_str())else{return;};
 if !valid_invocation(invocation)||!transient_source(source)||!exact_contract(contract,text){return;}
 let Ok(resident)=super::engineering::resident_bytes(contract)else{return;};let resident=resident.saturating_mul(2);let capacity=memory/16;
 if resident>capacity{return;}
 let Some(generation)=generation else{return;};let Ok(mut cache)=contracts().lock()else{return;};if lease_generation(lease)!=Some(generation){return;}
 cache.retain(|scope,_|current_lease(scope));cache.remove(lease);
 while cache.values().map(|e|e.resident).fold(resident,u64::saturating_add)>capacity{
  let Some(old)=cache.iter().min_by_key(|(_,e)|e.stored).map(|(scope,_)|scope.clone())else{break;};cache.remove(&old);
 }
 cache.insert(lease.into(),Entry{invocation:invocation.into(),source:source.into(),text_sha:hash(text),structure_revision:model.revision.clone(),language:model.language.clone(),contract:contract.clone(),resident,stored:Instant::now(),generation});
}
/// Reuse only within the still-live lease, exact original invocation and
/// independently selected ordinary source-language structure revision.
pub(in crate::cognition) fn retained_contract(lease:&str,invocation:&str,source:&str,text:&str,model:&control_language_structure::StructureModel,memory:u64)->Option<Value>{
 let mut cache=contracts().lock().ok()?;if !current_lease(lease){cache.remove(lease);return None;}
 let entry=cache.get_mut(lease)?;
 if lease_generation(lease)!=Some(entry.generation)||entry.invocation!=invocation||entry.source!=source||entry.text_sha!=hash(text)||entry.structure_revision!=model.revision||entry.language!=model.language||entry.resident>memory/8||!exact_contract(&entry.contract,text){return None;}
 entry.stored=Instant::now();Some(entry.contract.clone())
}
pub(in crate::cognition) fn retire_contract(lease:&str){if let Some(cache)=CONTRACTS.get(){if let Ok(mut cache)=cache.lock(){cache.remove(lease);}}}
pub(in crate::cognition) fn revoke_contract_sources(removed:&BTreeSet<String>){if let Some(cache)=CONTRACTS.get(){if let Ok(mut cache)=cache.lock(){cache.retain(|_,entry|!removed.contains(&entry.source));}}}

fn primary<'a>(row:&'a Value,by:&BTreeMap<u64,&'a Value>)->Option<u64>{let mut r=row;let mut seen=BTreeSet::new();loop{let id=r["clauseId"].as_u64()?;if !seen.insert(id){return None;}if r["predictedParent"].as_u64()==Some(0)||r["parentRelation"]=="root"{return Some(id);}if !matches!(r["parentRelation"].as_str(),Some("conj"|"parataxis"|"ccomp"|"xcomp"|"acl"|"acl:relcl"|"advcl")){return None;}let p=by.get(&r["predictedParent"].as_u64()?)?;if p["sentence"]!=r["sentence"]{return None;}r=*p;}}
fn source_force(r:&Value,contract:&Value)->bool{
 if r["directiveMorphology"]==true||contract["actualOriginalRequestSentenceSegments"].as_array().into_iter().flatten().any(|s|s["root"]==r["clauseId"]&&s["questionPunctuation"]==true){return true;}
 let spans=r["sourceSpans"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 contract["sourceTokens"].as_array().into_iter().flatten().any(|t|spans.contains(&t["originalSpan"])&&t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("PronType=Int")||v.contains("Mood=Int"))||r["originalArgumentRoles"].as_array().into_iter().flatten().any(|a|a["role"].as_str().is_some_and(|v|v.starts_with("nsubj")||v=="subject")&&a["originalSpan"]==t["originalSpan"]&&t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("Person=2"))))
}
fn ontology()->Value{
 let groups=[
 ("visual-target",&[("screen","n"),("image","n"),("display","n"),("scene","n"),("picture","n"),("video","n"),("preview","n"),("visual","a")][..]),
 ("visual-perception",&[("see","v"),("look","v"),("observe","v"),("watch","v"),("view","v")][..]),
 ("foreground-preview-target",&[("screen","n"),("display","n"),("preview","n")][..]),
 ("current-time",&[("now","r"),("currently","r"),("current","a"),("present","a"),("latest","a"),("recent","a")][..]),
 ("source-change",&[("change","v"),("change","n"),("move","v"),("motion","n"),("happen","v"),("event","n"),("compare","v"),("difference","n"),("contrast","v"),("during","r"),("while","n"),("before","r"),("after","r"),("simultaneous","a"),("overlap","v")][..]),
 ("prior-time",&[("earlier","r"),("previous","a"),("prior","a"),("formerly","r"),("frozen","a"),("original","a")][..]),
 ("acoustic-source",&[("speech","n"),("voice","n"),("utterance","n"),("sound","n"),("audio","n"),("speak","v"),("hear","v"),("listen","v")][..]),
 ("continuation",&[("continue","v"),("resume","v"),("again","r")][..])];
 json!(groups.iter().map(|(id,anchors)|json!({"operationId":id,"anchorConcepts":anchors.iter().map(|(lemma,pos)|json!({"lemma":lemma,"partOfSpeech":pos,"sourceRole":"any"})).collect::<Vec<_>>()})).collect::<Vec<_>>())
}
fn pin(v:&Value)->bool{v.as_str().is_some_and(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit()))}
fn valid_prior(q:&Value)->bool{let r=&q["actualPriorNativeVisualContext"];r["actualPriorNativeVisualSourceBound"]==true&&r["actualPriorOriginalUtteranceSource"].as_str().is_some_and(|v|v.starts_with("transient:"))&&pin(&r["actualPriorNativeMeaningSha256"])&&r["actualPriorSourceRoots"].as_array().is_some_and(|roots|roots.iter().any(|v|v.as_str().is_some_and(|v|v.starts_with("reviewed-image:")||v.starts_with("reviewed-preview:"))))&&r["externalEffectsAuthorized"]==false}
fn witness(w:&Value,text:&str)->bool{let(Some(a),Some(b))=(w["actualOriginalRoleSpan"][0].as_u64(),w["actualOriginalRoleSpan"][1].as_u64())else{return false;};let(Some(a),Some(b))=(usize::try_from(a).ok(),usize::try_from(b).ok())else{return false;};text.get(a..b)==w["actualOriginalRoleText"].as_str()&&w["actualOriginalRoleAttachment"]!="competing-original-structural-role-head"&&w["sharedOriginalLexicalConceptIds"].as_array().is_some_and(|v|!v.is_empty())&&(w["uniqueOriginalSourceSense"]==true||w["exactSourceConceptLabel"]==true)}
fn category(scope:&Value,id:&str,text:&str)->Vec<Value>{scope["candidateOperations"].as_array().into_iter().flatten().filter(|o|o["operationId"]==id).flat_map(|o|o["originalAcquiredRoleWitnesses"].as_array().into_iter().flatten()).filter(|w|witness(w,text)).cloned().collect()}
/// Qualify an existing sampled voice-window endpoint from the actual
/// authenticated foreground lease. This is a timing/source witness only;
/// the native observer may propose inspecting it, never open capture.
fn existing_voice_window(q:&Value)->Option<&Value>{
 let lease=q["sourcePacketLease"].as_str()?;let gen=lease_generation(lease)?;
 let w=&q["actualExistingAcceptedForegroundVoiceWindow"];let source=q["actualOriginalDialogueSource"].as_str().filter(|v|transient_source(v))?;
 if w["actualOriginalAcceptedVoiceDialogueSource"]!=source{return None;}
 let(open,closed,first,last)=(w["actualAcceptedCaptureOpenedElapsedMs"].as_u64()?,w["actualAcceptedCaptureClosedElapsedMs"].as_u64()?,w["actualFirstExistingPreviewElapsedMs"].as_u64()?,w["actualLastExistingPreviewElapsedMs"].as_u64()?);
 (w["schema"]=="asterion.control.same-lease-existing-accepted-voice-preview-window/1"&&w["actualSourcePacketLease"]==lease&&w["actualSourcePacketGeneration"]==gen&&pin(&w["actualAcceptedPcmSha256"])&&w["actualAcceptedNativeVoiceEpoch"].as_u64().is_some_and(|v|v>0)&&open<=first&&first<=last&&last<=closed&&w["actualExistingPublishedPreviewOnly"]==true&&w["newCaptureOrExternalExecutionAuthorized"]==false).then_some(w)
}
fn original_present_direct_perception(scope:&Value,root:&Value,by:&BTreeMap<u64,&Value>,tokens:&[Value],seen:&[Value],visual:&[Value],foreground:&[Value],deictic:&[&Value],previous:bool)->Option<Value>{
 let perception_ids=seen.iter().filter(|w|w["actualSourceRole"]=="predicate").filter_map(|w|w["actualOriginalTokenId"].as_u64()).collect::<BTreeSet<_>>();
 if perception_ids.is_empty(){return None;}
 let present=tokens.iter().filter(|t|{
  let direct=t["tokenId"].as_u64().is_some_and(|id|perception_ids.contains(&id));
  let auxiliary=t["predictedParent"].as_u64().is_some_and(|id|perception_ids.contains(&id))&&t["dependentRole"].as_str().is_some_and(|r|r=="aux"||r=="aux:pass"||r=="cop");
  (direct||auxiliary)&&t["observedStructuralTag"].as_str().is_some_and(|tag|tag.contains("Tense=Pres")||tag.contains("Mood=Imp"))
 }).collect::<Vec<_>>();
 let second=tokens.iter().filter(|t|t["observedStructuralTag"].as_str().is_some_and(|tag|tag.contains("Person=2"))&&scope["originalArgumentRoles"].as_array().into_iter().flatten().any(|a|a["role"].as_str().is_some_and(|r|r.starts_with("nsubj")||r=="subject")&&a["originalSpan"]==t["originalSpan"])).collect::<Vec<_>>();
 let imperative=scope["directiveMorphology"]==true&&root["directiveMorphology"]==true;
 if present.is_empty()&&!imperative||second.is_empty()&&!imperative{return None;}
 let span_ids=scope["sourceSpans"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let interrogatives=tokens.iter().filter(|t|span_ids.contains(&t["originalSpan"])&&t["observedStructuralTag"].as_str().is_some_and(|tag|tag.contains("PronType=Int"))&&t["dependentRole"].as_str().is_some_and(|r|matches!(r,"obj"|"iobj"|"obl"|"nsubj"|"advmod"))).collect::<Vec<_>>();
 // A perceptual verb used as a comprehension idiom or whose object is
 // a selected static image is not automatically a live screen objective.
 let child_content=by.values().any(|r|r["predictedParent"]==scope["clauseId"]&&matches!(r["parentRelation"].as_str(),Some("ccomp"|"xcomp"|"advcl")));
 let explicit_foreground=!foreground.is_empty();
 let direct_question=visual.is_empty()&&!child_content&&!interrogatives.is_empty();
 let prior_reference=visual.is_empty()&&!child_content&&previous&&!deictic.is_empty();
 if !(explicit_foreground||direct_question||prior_reference){return None;}
 Some(json!({"actualExplicitCurrentTenseSourceWitnesses":present,"actualOriginalSecondPersonPerceptionSubjectWitnesses":second,"actualOriginalImperativePerceptionRole":imperative,
  "actualOriginalDirectPerceptionInterrogativeRoles":interrogatives,"actualDirectForegroundTargetGrounded":explicit_foreground,
  "actualPreviousVisualReferentConditionallyUsed":prior_reference,"actualNoLaterCaptureAuthorized":true,"actualImplicitCurrentSourceReferenceNotCompleteIntentProof":true}))
}
pub(super) fn run(q:&Value,c:&AtomicBool)->Result<Value,String>{
 stop(c)?;let text=q["text"].as_str().filter(|v|!v.trim().is_empty()).ok_or("E_INPUT: original live observation objective")?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(0);let work=q["grant"]["work"].as_u64().unwrap_or(0);let sha=hash(text);let generation=q["sourcePacketLease"].as_str().and_then(lease_generation);
 let unavailable=||json!({"schema":"asterion.control.native-live-observation-demand/1","actualOriginalObjectiveSha256":sha,"actualRequestedLiveObservationScopes":[],"actualExplicitNegativeVisualObservationScope":false,"actualScopeAcquisitionComplete":false,"newCaptureOrExternalExecutionAuthorized":false});
 if memory<8<<20||work==0||(text.len()as u64).saturating_mul(16)>memory/8{return Ok(unavailable());}
 let identification=control_language_structure::language_id_runtime::identify(text,memory/4).unwrap_or(Value::Null);let hint=q["actualAcousticSourceLanguageHint"].as_str().and_then(|v|v.split(['-','_']).next()).filter(|v|matches!(*v,"en"|"fr"|"de"|"ja"));let identified=identification["bestCandidate"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")&&identification["relativeSourceEvidenceQualified"]==true&&identification["sourceEvidenceQualified"]==true);let language=identified.or(hint).unwrap_or("en");
 let required=if language=="en"{control_language_structure::embedded::required_memory()}else{match control_language_structure::multilingual_pack::required_memory(language){Ok(Some(v))=>v,_=>return Ok(unavailable())}};
 let model_grant=(memory/2).max(required);if model_grant>memory.saturating_mul(3)/4{return Ok(unavailable());}
 let model=if language=="en"{match control_language_structure::embedded::model(model_grant){Ok(v)=>v,Err(_)=>return Ok(unavailable())}}else{match control_language_structure::multilingual_pack::get(language,model_grant){Ok(Some(v))=>&v.model,_=>return Ok(unavailable())}};
 let contract=match control_language_structure::discourse::original_request_contract(model,text,memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>return Ok(unavailable())};
 retain_contract(q,text,model,&contract,memory,generation);
 let by=contract["candidateObligations"].as_array().into_iter().flatten().filter_map(|r|Some((r["clauseId"].as_u64()?,r))).collect::<BTreeMap<_,_>>();if by.is_empty(){return Ok(unavailable());}
 let selected=by.values().filter(|r|primary(r,&by).and_then(|id|by.get(&id)).is_some_and(|root|source_force(root,&contract))).cloned().collect::<Vec<_>>();if selected.is_empty(){return Ok(unavailable());}
 let mut scoped=contract.clone();scoped["candidateObligations"]=json!(selected);let grounded=match control_language_structure::operation_grounding::acquire(model,text,&scoped,&ontology(),None,work,memory.saturating_sub(model_grant),c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>return Ok(unavailable())};
 let preserve_original_read=q["actualProjectOriginalReadDemandWithoutObservation"]==true;let previous=valid_prior(q);let window=existing_voice_window(q);let tokens=contract["sourceTokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut scopes=Vec::new();let mut negative=false;
 for r in grounded["actualNativeOperationReadings"].as_array().into_iter().flatten(){stop(c)?;let Some(id)=r["originalClauseId"].as_u64()else{continue;};let Some(scope)=by.get(&id)else{continue;};let root=primary(scope,&by).and_then(|id|by.get(&id));let Some(root)=root else{continue;};if !source_force(root,&contract){continue;}
  let visual=category(r,"visual-target",text);let seen=category(r,"visual-perception",text);let foreground=category(r,"foreground-preview-target",text);let current=category(r,"current-time",text);let temporal=category(r,"source-change",text);let earlier=category(r,"prior-time",text);let acoustic=category(r,"acoustic-source",text);let resume=category(r,"continuation",text);
  let direct_visual=visual.iter().any(|w|w["actualSourceRole"].as_str().is_some_and(|v|v!="predicate"&&v!="modifier"))||seen.iter().any(|w|w["actualSourceRole"]=="predicate");
  let span_ids=scope["sourceSpans"].as_array().map(Vec::as_slice).unwrap_or(&[]);let deictic=tokens.iter().filter(|t|span_ids.contains(&t["originalSpan"])&&t["observedStructuralTag"].as_str().is_some_and(|tag|tag.contains("PronType=Dem")||tag.contains("Person=3"))&&t["dependentRole"].as_str().is_some_and(|r|matches!(r,"obj"|"iobj"|"nsubj"|"nsubj:pass"|"obl"))).collect::<Vec<_>>();
  let inherited_visual=previous&&!deictic.is_empty()&&(!current.is_empty()||!temporal.is_empty()||preserve_original_read);let visual_context=direct_visual||inherited_visual;
  if root["negativeDirectiveSignal"]==true||r["actualOriginalNegativeDirective"]==true{if visual_context{negative=true;}continue;}
  if !visual_context{continue;}
  let implicit=if current.is_empty()&&temporal.is_empty()&&earlier.is_empty()&&(window.is_some()||preserve_original_read){
   original_present_direct_perception(scope,root,&by,tokens,&seen,&visual,&foreground,&deictic,previous)
  }else{None};
  let static_read=preserve_original_read&&current.is_empty()&&temporal.is_empty()&&implicit.is_none();
  if !static_read&&current.is_empty()&&temporal.is_empty()&&implicit.is_none(){continue;}
  // Explicit earlier-only reference remains frozen. Implicit current
  // perception requires exact present/imperative source roles and an
  // actually available in-envelope endpoint, never just a pronoun.
  if !static_read&&!earlier.is_empty()&&current.is_empty()&&temporal.is_empty(){continue;}
  let prior_audio=earlier.iter().any(|e|acoustic.iter().any(|a|{let old=tokens.iter().find(|t|t["tokenId"]==e["actualOriginalTokenId"]);let sound=tokens.iter().find(|t|t["tokenId"]==a["actualOriginalTokenId"]);old.zip(sound).is_some_and(|(x,y)|x["predictedParent"]==y["tokenId"]||y["predictedParent"]==x["tokenId"])}));
  if prior_audio&&current.is_empty(){continue;}
  let concurrent=!acoustic.is_empty()&&!temporal.is_empty();
  scopes.push(json!({"actualOriginalClauseId":id,"actualOriginalPrimaryScopeId":root["clauseId"],"actualNativeVisualSourceRoleWitnesses":visual,"actualNativeVisualPerceptionWitnesses":seen,"actualNativeForegroundPreviewRoleWitnesses":foreground,"actualNativeCurrentTimeWitnesses":current,"actualNativeTemporalChangeWitnesses":temporal,"actualNativeEarlierSourceWitnesses":earlier,"actualNativeAcousticSourceWitnesses":acoustic,"actualNativeContinuationWitnesses":resume,"actualOriginalDeicticRoleWitnesses":deictic,  "actualPriorNativeVisualContextUsedAsConditionalReferent":inherited_visual||implicit.as_ref().is_some_and(|v|v["actualPreviousVisualReferentConditionallyUsed"]==true),"actualOriginalPresentDirectPerceptionScope":implicit,"actualExistingAcceptedVoiceWindowRequired":implicit.is_some(),"actualAcceptedVoiceWindowPcmSha256":if implicit.is_some(){window.map(|w|w["actualAcceptedPcmSha256"].clone())}else{None},"actualRequestedConcurrentAcousticVisualInterval":concurrent,"actualRequestedExistingLivePreviewEndpoint":!static_read,"actualOriginalStaticVisualReadDemand":static_read,"actualRequiredOriginalCurrentObservationNotAvailable":implicit.is_some()&&window.is_none(),"actualOriginalOwnerScopeNotFullyEstablishedByObserverChoice":true}));
 }
 if generation.is_some()&&q["sourcePacketLease"].as_str().and_then(lease_generation)!=generation{return Err("E_STALE: original live observation source generation retired".into());}
 let primary_scopes=by.values().filter(|r|primary(r,&by)==r["clauseId"].as_u64()&&source_force(r,&contract)).filter_map(|r|r["clauseId"].as_u64()).collect::<BTreeSet<_>>();
 Ok(json!({"schema":"asterion.control.native-live-observation-demand/1","actualOriginalPrimaryRequestScopeIds":primary_scopes,"actualOriginalObjectiveSha256":sha,"actualObserverSourcePacketGeneration":generation,"actualNativeStructuralModelRevision":model.revision,"actualOriginalRequestContractSha256":hash(&contract.to_string()),"actualCandidateSourceLanguage":language,"actualSourceLanguageHintNotOwnerChoice":identified.is_none()&&hint.is_some(),"actualRequestedLiveObservationScopes":scopes,"actualExplicitNegativeVisualObservationScope":negative,"actualScopeAcquisitionComplete":grounded["complete"],"newCaptureOrExternalExecutionAuthorized":false}))
}
