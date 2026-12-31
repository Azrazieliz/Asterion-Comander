//! Learned language is an ordinary cognitive resource. An exact native
//! sequence candidate supplies a response hypothesis when the common
//! executive has no concrete source-grounded result. The original source,
//! competing semantic attempts and authority are preserved. No external
//! effect, source assertion or competence is established by generated prose.
use super::*;
const SCALE:u64=1024;
pub(super) fn admit(q:&Value)->Result<Value,String>{
 let Some(row)=q.get("nativeConversationModel").filter(|v|!v.is_null())else{return Ok(Value::Null);};
 let pin=row["checkpointSha256"].as_str().filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("E_INTEGRITY: exact native conversational model pin")?;
 if row["readOnlyNativeDialogueCandidate"]!=true||row["externalEffectsAuthorized"]!=false||
 row["productionActivationAuthorized"]!=false{return Err("E_SCOPE: read-only native language candidate selection".into());}
 if !control_language_structure::causal_sequence::conversation_runtime::available(pin){return Err("E_STALE: native conversational candidate is not resident".into());}
 let tokens=row["responseTokens"].as_u64().unwrap_or(192);let dependencies=row["sourceDependencies"].as_array().cloned().unwrap_or_default();
 if dependencies.iter().any(|v|v.as_str().is_none_or(str::is_empty)){return Err("E_SCOPE: native learned model source dependencies".into());}
 if tokens==0||tokens>4096{return Err("E_RESOURCE: native language response quantum outside decoding transport extent".into());}
 Ok(json!({"checkpointSha256":pin,"responseTokens":tokens,"sourceDependencies":dependencies,"actualReviewedDialogueTaskId":row["actualReviewedDialogueTaskId"],"actualReviewedDialogueResultDigest":row["actualReviewedDialogueResultDigest"],"state":"admitted","externalEffectsAuthorized":false}))
}
/// Admit a numerical representation before the common symbolic and
/// perceptual mechanisms choose their strategy. It can rank source context,
/// but never replace exact authority/source bindings.
pub(super) fn observe_current_representation(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 if s.learned_dialogue["state"]!="admitted"||s.learned_dialogue["actualRepresentationAttempted"]==true{return Ok(());}
 s.learned_dialogue["actualRepresentationAttempted"]=json!(true);
 let pin=s.learned_dialogue["checkpointSha256"].as_str().ok_or("E_INTEGRITY: native numerical context identity")?;
 let available=grant["memoryBytes"].as_u64().unwrap_or(64<<20).saturating_sub(interaction_admission_extent(s)?.saturating_mul(8));
 let work=grant["work"].as_u64().unwrap_or(10000).saturating_mul(SCALE)/8;
 let result=control_language_structure::causal_sequence::conversation_runtime::represent(pin,&s.text,available,work,c);
 match result{
  Ok(row)=>{let remaining=row["remainingWork"].as_u64().filter(|v|*v<=work).ok_or("E_EVIDENCE: exact learned representation work")?;
   s.total_work=s.total_work.saturating_add((work-remaining).div_ceil(SCALE).max(1));
   s.learned_dialogue["actualCurrentNativeLanguageRepresentation"]=row;},
  Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),
  Err(e)=>{s.learned_dialogue["actualCurrentNativeLanguageRepresentationUnresolved"]=json!(e);}
 }Ok(())
}
pub(super) fn should_begin(s:&Interaction)->bool{
 if s.learned_dialogue["state"]!="admitted"||!s.objective_analysis_authorized||
 !matches!(s.phase.as_str(),"done"|"blocked")||!s.plan.is_null()||!s.source.starts_with("utterance:")&& !s.source.starts_with("transient:"){return false;}
 // A source or computational result stays the actual answer. A learned
 // response is not a replacement for an unresolved authorization request,
 // verified computation or original emitted artifact.
 if s.answers["candidate"].is_object()||s.answers["reviewedSourceQuery"].is_object()||s.answers["actualResult"].is_object()||
 objective_executive::substantive_evidence(&s.answers)||s.answers["objectiveComplete"]==true{return false;}
 if s.phase=="blocked"{
  // The actual common producers describe semantic ambiguity using both a
  // protocol kind and independently retained source alternatives. Neither
  // is a request for real-world action or a missing user authorization.
  // An ordinary learned proposal can engage those meanings without falsely
  // resolving the underlying facts. Do not equate a generic clarification
  // terminal with the impossibility of natural discussion.
  let original_meaning_unresolved=s.answers["actualOriginalMeaningNotEstablished"]==true||
    s.answers["actualSourceRoleClarification"].is_object()||s.answers["actualCompetingOriginalSourceScopes"].as_array().is_some_and(|r|!r.is_empty())||
    s.blocker["actualOriginalSourceScopeAlternatives"]==true||s.blocker["detail"]["originalMeaningUnresolved"]==true;
  let semantic_protocol=matches!(s.blocker["kind"].as_str(),None|Some("clarification"|"linguistic-acquisition-required"|"linguistic-or-formal-evidence"|"missing-predicate"|"unresolved-meaning"|"unresolved"|"ambiguity"));
  if s.blocker["policyBoundary"]["renewableByPrimitiveGrant"]==false||(!semantic_protocol&&!original_meaning_unresolved){return false;}
 }
 true
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let pin=s.learned_dialogue["checkpointSha256"].as_str().ok_or("E_INTEGRITY: native learned dialogue model identity")?;
 let budget=control_language_structure::causal_sequence::conversation_runtime::context_bytes(pin).unwrap_or(0);
 let physical=memory.saturating_sub(interaction_admission_extent(s)?.saturating_mul(8))/128;let(prefix,context_receipt)=dialogue::native_dialogue_generation_prefix(s,budget,physical)?;s.learned_dialogue["actualSelectedNativeDialogueContext"]=context_receipt;
 let prompt=format!("{prefix}\n[user]\n{}\n\n[assistant]\n",s.text);
 let previous=s.phase.clone();s.learned_dialogue["priorPhase"]=json!(previous);s.learned_dialogue["prompt"]=json!(prompt);
 s.learned_dialogue["promptSha256"]=json!(asterion_store::persistence::hash(prompt.as_bytes()));
 s.learned_dialogue["state"]=json!("generating");s.phase="learned-native-conversation".into();
 advance(s,grant,c)
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let model=s.learned_dialogue["checkpointSha256"].as_str().ok_or("E_INTEGRITY: selected native conversational model")?;
 let prompt=s.learned_dialogue["prompt"].as_str().ok_or("E_INTEGRITY: original native dialogue context")?;
 if s.learned_dialogue["state"]!="generating"||s.learned_dialogue["promptSha256"]!=asterion_store::persistence::hash(prompt.as_bytes()){
  return Err("E_INTEGRITY: native language continuation source changed".into());}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let held=interaction_admission_extent(s)?.saturating_mul(8);let available=memory.saturating_sub(held);
 let cognitive_work=grant["work"].as_u64().unwrap_or(10000);let work=cognitive_work.saturating_mul(SCALE);
 if work==0||available==0{s.blocker=json!({"kind":"renewable-work-grant","actualNativeDialogueGenerationPending":true});return Ok(());}
 let result=control_language_structure::causal_sequence::conversation_runtime::propose(model,prompt,s.learned_dialogue.get("cursor"),available,work,s.learned_dialogue["responseTokens"].as_u64().unwrap_or(192),c);
 let result=match result{
  Ok(v)=>v,
  Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),
  Err(e)=>{s.learned_dialogue["state"]=json!("unavailable");s.learned_dialogue["actualNativeLanguageBlocker"]=json!(e);
    s.phase=s.learned_dialogue["priorPhase"].as_str().unwrap_or("blocked").to_owned();s.learned_dialogue.as_object_mut().map(|o|o.remove("prompt"));return Ok(());}
 };
 if result["schema"]!="asterion.control.frozen-native-sequence-hypotheses/1"||result["frozenCheckpointSha256"]!=model||result["externalEffectsAuthorized"]!=false{
  return Err("E_INTEGRITY: native learned conversational hypothesis identity changed".into());}
 let remaining=result["remainingWork"].as_u64().filter(|v|*v<=work).ok_or("E_EVIDENCE: exact native dialogue spent-work receipt")?;
 let charged=(work-remaining).div_ceil(SCALE).max(1);s.total_work=s.total_work.saturating_add(charged);
 if result["candidateDecodingComplete"]!=true{
  s.learned_dialogue["cursor"]=json!({"candidateDecodingCursor":result["candidateDecodingCursor"],"candidateDecodingCursorSha256":result["candidateDecodingCursorSha256"]});
  s.blocker=json!({"kind":"renewable-work-grant","actualNativeDialogueGenerationPending":true,"actualGeneratedStepsThisGrant":result["actualNativeStepsThisGrant"]});return Ok(());
 }
 let answer=result["actualCandidateAlternatives"].as_array().into_iter().flatten().find_map(|r|r["candidateText"].as_str().filter(|v|!v.trim().is_empty()));
 if let Some(answer)=answer{
  let original=std::mem::replace(&mut s.answers,Value::Null);
  let receipt=json!({"schema":"asterion.control.ordinary-native-learned-language-response/1","originalSource":s.source,
  "originalObjectiveSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualModelCheckpointSha256":s.learned_dialogue["checkpointSha256"],
  "actualPromptSha256":s.learned_dialogue["promptSha256"],"actualSelectedOriginalDialogueContext":s.learned_dialogue["actualSelectedNativeDialogueContext"],"sourceDependencies":s.learned_dialogue["sourceDependencies"],"actualExactCandidateTextSha256":asterion_store::persistence::hash(answer.as_bytes()),
  "actualCandidateDecoding":result,"actualOriginalSemanticAttempt":original,"actualOriginalMeaningRetained":true,"actualOriginalReviewedEvidencePresent":!s.evidence.is_empty(),
  "actualIndependentTruthOrCompetenceEstablished":false,"actualExternalEffectExecuted":false,"externalEffectsAuthorized":false});
  s.answers=json!({"status":"native-learned-conversation-candidate","actualNativeLearnedDialogueResponse":receipt,"objectiveComplete":false,"externalEffectsAuthorized":false});
  if s.meaning.is_null(){s.meaning=json!({"act":"native-learned-discussion","utteranceSource":s.source,"actualMeaningNotIndependentlyEstablished":true});}
  s.responses=vec![json!({"text":answer,"basis":"actual-native-learned-language-candidate"})];s.phase="done".into();s.blocker=Value::Null;
 }else{s.phase=s.learned_dialogue["priorPhase"].as_str().unwrap_or("blocked").to_owned();}
 s.learned_dialogue["state"]=json!("settled");if let Some(row)=s.learned_dialogue.as_object_mut(){row.remove("prompt");row.remove("cursor");}
 Ok(())
}

/// Only the exact native surface may represent a learned response. Other
/// observers can add or establish source-grounded answers, but a generic
/// diagnostic or realization must not erase the actual generated result.
pub(super) fn exact_unproven_surface(s:&Interaction)->Option<String>{
 if s.answers["status"]!="native-learned-conversation-candidate"||objective_executive::substantive_evidence(&s.answers)||s.answers["objectiveComplete"]==true||!s.plan.is_null(){return None;}
 let receipt=&s.answers["actualNativeLearnedDialogueResponse"];
 let decode=&receipt["actualCandidateDecoding"];
 if receipt["schema"]!="asterion.control.ordinary-native-learned-language-response/1"||receipt["originalSource"]!=s.source||
  receipt["originalObjectiveSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||receipt["actualModelCheckpointSha256"]!=s.learned_dialogue["checkpointSha256"]||
  receipt["actualIndependentTruthOrCompetenceEstablished"]!=false||receipt["actualExternalEffectExecuted"]!=false||receipt["externalEffectsAuthorized"]!=false||
  decode["candidateDecodingComplete"]!=true||decode["frozenCheckpointSha256"]!=receipt["actualModelCheckpointSha256"]{return None;}
 let expected=receipt["actualExactCandidateTextSha256"].as_str()?;
 decode["actualCandidateAlternatives"].as_array()?.iter().find_map(|r|{
  let text=r["candidateText"].as_str()?;
  (r["meaningOrFactualTruthEstablished"]==false&&asterion_store::persistence::hash(text.as_bytes())==expected).then(||text.to_owned())
 })
}
