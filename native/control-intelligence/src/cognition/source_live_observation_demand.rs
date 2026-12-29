//! Read-only native source-observer selection for an already active visual
//! conversation. This does not acquire a frame or authorize any new capture.
//! Exact original source roles and independent acquired lexical concepts
//! establish a *candidate* demand before host chooses an admitted endpoint.
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn hash(v:&str)->String{asterion_store::persistence::hash(v.as_bytes())}
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native live observation demand".into())}else{Ok(())}}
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
pub(super) fn run(q:&Value,c:&AtomicBool)->Result<Value,String>{
 stop(c)?;let text=q["text"].as_str().filter(|v|!v.trim().is_empty()).ok_or("E_INPUT: original live observation objective")?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(0);let work=q["grant"]["work"].as_u64().unwrap_or(0);let sha=hash(text);
 let unavailable=||json!({"schema":"asterion.control.native-live-observation-demand/1","actualOriginalObjectiveSha256":sha,"actualRequestedLiveObservationScopes":[],"actualExplicitNegativeVisualObservationScope":false,"actualScopeAcquisitionComplete":false,"newCaptureOrExternalExecutionAuthorized":false});
 if memory<8<<20||work==0||(text.len()as u64).saturating_mul(16)>memory/8{return Ok(unavailable());}
 let identification=control_language_structure::language_id_runtime::identify(text,memory/4).unwrap_or(Value::Null);let hint=q["actualAcousticSourceLanguageHint"].as_str().and_then(|v|v.split(['-','_']).next()).filter(|v|matches!(*v,"en"|"fr"|"de"|"ja"));let identified=identification["bestCandidate"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")&&identification["relativeSourceEvidenceQualified"]==true&&identification["sourceEvidenceQualified"]==true);let language=identified.or(hint).unwrap_or("en");
 let required=if language=="en"{control_language_structure::embedded::required_memory()}else{match control_language_structure::multilingual_pack::required_memory(language){Ok(Some(v))=>v,_=>return Ok(unavailable())}};
 let model_grant=(memory/2).max(required);if model_grant>memory.saturating_mul(3)/4{return Ok(unavailable());}
 let model=if language=="en"{match control_language_structure::embedded::model(model_grant){Ok(v)=>v,Err(_)=>return Ok(unavailable())}}else{match control_language_structure::multilingual_pack::get(language,model_grant){Ok(Some(v))=>&v.model,_=>return Ok(unavailable())}};
 let contract=match control_language_structure::discourse::original_request_contract(model,text,memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>return Ok(unavailable())};
 let by=contract["candidateObligations"].as_array().into_iter().flatten().filter_map(|r|Some((r["clauseId"].as_u64()?,r))).collect::<BTreeMap<_,_>>();if by.is_empty(){return Ok(unavailable());}
 let selected=by.values().filter(|r|primary(r,&by).and_then(|id|by.get(&id)).is_some_and(|root|source_force(root,&contract))).cloned().collect::<Vec<_>>();if selected.is_empty(){return Ok(unavailable());}
 let mut scoped=contract.clone();scoped["candidateObligations"]=json!(selected);let grounded=match control_language_structure::operation_grounding::acquire(model,text,&scoped,&ontology(),None,work,memory.saturating_sub(model_grant),c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>return Ok(unavailable())};
 let previous=valid_prior(q);let tokens=contract["sourceTokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut scopes=Vec::new();let mut negative=false;
 for r in grounded["actualNativeOperationReadings"].as_array().into_iter().flatten(){stop(c)?;let Some(id)=r["originalClauseId"].as_u64()else{continue;};let Some(scope)=by.get(&id)else{continue;};let root=primary(scope,&by).and_then(|id|by.get(&id));let Some(root)=root else{continue;};if !source_force(root,&contract){continue;}
  let visual=category(r,"visual-target",text);let seen=category(r,"visual-perception",text);let current=category(r,"current-time",text);let temporal=category(r,"source-change",text);let earlier=category(r,"prior-time",text);let acoustic=category(r,"acoustic-source",text);let resume=category(r,"continuation",text);
  let direct_visual=visual.iter().any(|w|w["actualSourceRole"].as_str().is_some_and(|v|v!="predicate"&&v!="modifier"))||seen.iter().any(|w|w["actualSourceRole"]=="predicate");
  let span_ids=scope["sourceSpans"].as_array().map(Vec::as_slice).unwrap_or(&[]);let deictic=tokens.iter().filter(|t|span_ids.contains(&t["originalSpan"])&&t["observedStructuralTag"].as_str().is_some_and(|tag|tag.contains("PronType=Dem")||tag.contains("Person=3"))&&t["dependentRole"].as_str().is_some_and(|r|matches!(r,"obj"|"iobj"|"nsubj"|"nsubj:pass"|"obl"))).collect::<Vec<_>>();
  let inherited_visual=previous&&!deictic.is_empty()&&(!current.is_empty()||!temporal.is_empty());let visual_context=direct_visual||inherited_visual;
  if root["negativeDirectiveSignal"]==true||r["actualOriginalNegativeDirective"]==true{if visual_context{negative=true;}continue;}
  if !visual_context||current.is_empty()&&temporal.is_empty(){continue;}
  // Earlier-only reference is not permission to read the latest endpoint.
  // A temporal comparison with an earlier and current relation preserves both.
  if !earlier.is_empty()&&current.is_empty()&&temporal.is_empty(){continue;}
  let prior_audio=earlier.iter().any(|e|acoustic.iter().any(|a|{let old=tokens.iter().find(|t|t["tokenId"]==e["actualOriginalTokenId"]);let sound=tokens.iter().find(|t|t["tokenId"]==a["actualOriginalTokenId"]);old.zip(sound).is_some_and(|(x,y)|x["predictedParent"]==y["tokenId"]||y["predictedParent"]==x["tokenId"])}));
  if prior_audio&&current.is_empty(){continue;}
  let concurrent=!acoustic.is_empty()&&!temporal.is_empty();
  scopes.push(json!({"actualOriginalClauseId":id,"actualOriginalPrimaryScopeId":root["clauseId"],"actualNativeVisualSourceRoleWitnesses":visual,"actualNativeVisualPerceptionWitnesses":seen,"actualNativeCurrentTimeWitnesses":current,"actualNativeTemporalChangeWitnesses":temporal,"actualNativeEarlierSourceWitnesses":earlier,"actualNativeAcousticSourceWitnesses":acoustic,"actualNativeContinuationWitnesses":resume,"actualOriginalDeicticRoleWitnesses":deictic,"actualPriorNativeVisualContextUsedAsConditionalReferent":inherited_visual,"actualRequestedConcurrentAcousticVisualInterval":concurrent,"actualRequestedExistingLivePreviewEndpoint":true,"actualOriginalOwnerScopeNotFullyEstablishedByObserverChoice":true}));
 }
 Ok(json!({"schema":"asterion.control.native-live-observation-demand/1","actualOriginalObjectiveSha256":sha,"actualNativeStructuralModelRevision":model.revision,"actualCandidateSourceLanguage":language,"actualSourceLanguageHintNotOwnerChoice":identified.is_none()&&hint.is_some(),"actualRequestedLiveObservationScopes":scopes,"actualExplicitNegativeVisualObservationScope":negative,"actualScopeAcquisitionComplete":grounded["complete"],"newCaptureOrExternalExecutionAuthorized":false}))
}
