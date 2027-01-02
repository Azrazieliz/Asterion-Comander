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
 let explicit=row.get("responseTokens").is_some();let tokens=if explicit{row["responseTokens"].as_u64().ok_or("E_SCOPE: explicit native response extent must be an integer")?}else{192};let dependencies=row["sourceDependencies"].as_array().cloned().unwrap_or_default();
 if dependencies.iter().any(|v|v.as_str().is_none_or(str::is_empty)){return Err("E_SCOPE: native learned model source dependencies".into());}
 if tokens==0{return Err("E_RESOURCE: positive native language response extent required".into());}
 Ok(json!({"checkpointSha256":pin,"responseTokens":tokens,"actualOrdinaryResponseExtentRenewable":!explicit,"sourceDependencies":dependencies,"actualReviewedDialogueTaskId":row["actualReviewedDialogueTaskId"],"actualReviewedDialogueResultDigest":row["actualReviewedDialogueResultDigest"],"state":"admitted","externalEffectsAuthorized":false}))
}
/// Admit a numerical representation before the common symbolic and
/// perceptual mechanisms choose their strategy. It can rank source context,
/// but never replace exact authority/source bindings.
pub(super) fn observe_current_representation(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let legacy_resource=s.learned_dialogue["actualCurrentNativeLanguageRepresentationUnresolved"].as_str().is_some_and(|e|e.starts_with("E_RESOURCE"));
 if !matches!(s.learned_dialogue["state"].as_str(),Some("admitted"|"generating"|"proposed"))||s.learned_dialogue["actualCurrentNativeLanguageRepresentation"].is_object()||s.learned_dialogue["actualRepresentationAttempted"]==true&&s.learned_dialogue["actualRepresentationRetryable"]!=true&&!legacy_resource{return Ok(());}
 let pin=s.learned_dialogue["checkpointSha256"].as_str().ok_or("E_INTEGRITY: native numerical context identity")?;
 let available=grant["memoryBytes"].as_u64().unwrap_or(64<<20).saturating_sub(interaction_admission_extent(s)?.saturating_mul(8));
 // Actual long owner objectives previously lost their entire numerical
 // interpretation on the fixed one-eighth slice. Keep a renewable causal
 // working state and give native meaning up to half of the present physical
 // quantum; short messages charge only the computation actually performed.
 let work=grant["work"].as_u64().unwrap_or(10000).saturating_mul(SCALE)/2;
 let next=s.learned_dialogue["actualRepresentationMinimumWork"].as_u64().unwrap_or(0);if work==0||available==0||work<next{return Ok(());}
 let result=control_language_structure::causal_sequence::conversation_runtime::represent_resumable(pin,&s.text,s.learned_dialogue.get("actualRepresentationCursor"),available,work,c);
 s.learned_dialogue["actualRepresentationAttempted"]=json!(true);
 match result{
  Ok(mut row)=>{let remaining=row["remainingWork"].as_u64().filter(|v|*v<=work).ok_or("E_EVIDENCE: exact learned representation work")?;
   s.total_work=s.total_work.saturating_add((work-remaining).div_ceil(SCALE).max(1));
   if row["actualNativeRepresentationComplete"]==false{let cursor=row.as_object_mut().and_then(|v|v.remove("actualRepresentationContinuation")).filter(Value::is_object).ok_or("E_INTEGRITY: native learned representation continuation absent")?;s.learned_dialogue["actualRepresentationCursor"]=cursor;if let Some(minimum)=row["actualMinimumRenewedRepresentationWork"].as_u64(){s.learned_dialogue["actualRepresentationMinimumWork"]=json!(minimum);}s.learned_dialogue["actualRepresentationProgress"]=row;s.learned_dialogue["actualRepresentationRetryable"]=json!(true);}
   else{s.learned_dialogue["actualCurrentNativeLanguageRepresentation"]=row;s.learned_dialogue["actualRepresentationRetryable"]=json!(false);s.learned_dialogue.as_object_mut().map(|o|{o.remove("actualRepresentationCursor");o.remove("actualCurrentNativeLanguageRepresentationUnresolved");o.remove("actualRepresentationMinimumWork");});}},
  Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),
  Err(e)if e.starts_with("E_RESOURCE")=>{let minimum=e.strip_prefix("E_RESOURCE: causal sequence needs ").and_then(|v|v.strip_suffix(" additional work units")).and_then(|v|v.parse::<u64>().ok());if let Some(minimum)=minimum{s.learned_dialogue["actualRepresentationMinimumWork"]=json!(minimum.max(work.saturating_add(1)));}s.total_work=s.total_work.saturating_add(work.div_ceil(SCALE));s.learned_dialogue["actualRepresentationRetryable"]=json!(true);s.learned_dialogue["actualCurrentNativeLanguageRepresentationUnresolved"]=json!(e);}
  Err(e)=>{s.learned_dialogue["actualRepresentationRetryable"]=json!(false);s.learned_dialogue["actualCurrentNativeLanguageRepresentationUnresolved"]=json!(e);}
 }Ok(())
}
fn partial_source_conversation(s:&Interaction)->bool{
 !s.evidence.is_empty()&&s.answers["objectiveComplete"]==false&&
 (s.answers["reviewedSourceQuery"].is_object()||objective_executive::substantive_evidence(&s.answers))&&
 s.answers["candidate"].is_null()&&s.answers["actualResult"].is_null()&&s.answers["execution"].is_null()&&s.answers["actualNativeGraphExecution"].is_null()
}
pub(super) fn should_begin(s:&Interaction)->bool{
 if !matches!(s.learned_dialogue["state"].as_str(),Some("admitted"|"proposed"|"generating"))||s.learned_dialogue["state"]=="generating"&&s.learned_dialogue["actualCommonProposalActive"]!=true||!s.objective_analysis_authorized||
 !matches!(s.phase.as_str(),"done"|"blocked")||!s.plan.is_null()||!s.source.starts_with("utterance:")&& !s.source.starts_with("transient:"){return false;}
 // A source or computational result stays the actual answer. A learned
 // response is not a replacement for an unresolved authorization request,
 // verified computation or original emitted artifact.
 if s.answers["candidate"].is_object()||s.answers["actualResult"].is_object()||s.answers["objectiveComplete"]==true{return false;}
 if (s.answers["reviewedSourceQuery"].is_object()||objective_executive::substantive_evidence(&s.answers))&&!partial_source_conversation(s){return false;}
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
/// Current reviewed evidence competes for the same native language working
/// context as previous discussion. Every selected passage or observation is
/// bound to the exact original source; its text is reference material, not
/// new user instructions or authority. Nonselected source material remains
/// available through the existing common evidence inventory.
fn bounded_observation_text(f:&Fact,extent:u64)->Result<Option<(String,String)>,String>{
 use sha2::{Digest,Sha256};use std::io::{self,Write};
 struct Bytes{value:Vec<u8>,limit:u64,exceeded:bool}
 impl Write for Bytes{fn write(&mut self,bytes:&[u8])->io::Result<usize>{if (self.value.len()as u64).saturating_add(bytes.len()as u64)>self.limit{self.exceeded=true;return Err(io::Error::other("native observation text working extent"));}self.value.extend_from_slice(bytes);Ok(bytes.len())}fn flush(&mut self)->io::Result<()>{Ok(())}}
 let mut out=Bytes{value:vec![],limit:extent.saturating_sub(20),exceeded:false};
 if let Err(e)=serde_json::to_writer(&mut out,&f.atom){if out.exceeded{return Ok(None);}return Err(e.to_string());}
 struct Sink(Sha256);impl Write for Sink{fn write(&mut self,bytes:&[u8])->io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->io::Result<()>{Ok(())}}
 let mut sink=Sink(Sha256::new());serde_json::to_writer(&mut sink,f).map_err(|e|e.to_string())?;
 let atom=String::from_utf8(out.value).map_err(|e|e.to_string())?;Ok(Some((atom,format!("{:x}",sink.0.finalize()))))
}
struct SourceCandidate{lexical:usize,body:String,receipt:Value,association:Option<f64>}
struct SourceContextInventory{rows:Vec<SourceCandidate>,total:u64,learned_scored:u64,working_extent:u64}
/// Collect one actual source working set, then reuse it as exact tokenizer
/// measurement changes the optional prompt extent. Neither ranking nor a
/// learned association changes a fact, source authority or source scope.
fn current_source_context(s:&Interaction,material:&[(String,Value)],extent:u64,physical:u64,pin:&str,memory:u64,work:&mut u64,c:&AtomicBool)->Result<SourceContextInventory,String>{
 use std::cmp::Reverse;
 let terms=|v:&str|v.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect::<BTreeSet<_>>();
 let query=terms(&s.text);let mut referenced=dialogue::grounded_reference_sources(s);if !material.is_empty(){referenced.insert(s.source.clone());}
 let working_extent=physical;let mut rows=BTreeMap::<(usize,Reverse<u64>,u64),SourceCandidate>::new();let mut total=0u64;let mut resident=0u64;
 let mut add=|root:&str,body:String,receipt:Value|->Result<(),String>{
  total=total.saturating_add(1);let cost=body.len()as u64;if cost>extent||cost==0{return Ok(());}
  let overlap=query.intersection(&terms(&body)).count();let score=overlap.saturating_add(if referenced.contains(root){query.len().max(1)}else{0});
  // Retain a physical working set rather than filling only the final prompt.
  // This permits numerical relevance to recover cross-language evidence
  // that lexical matching alone would discard. All unselected originals
  // remain available through the ordinary source inventory.
  let entry_extent=cost.saturating_add(serde_json::to_vec(&receipt).map_err(|e|e.to_string())?.len()as u64).saturating_add(128);if entry_extent>working_extent{return Ok(());}
  rows.insert((score,Reverse(entry_extent),total),SourceCandidate{lexical:score,body,receipt,association:None});resident=resident.saturating_add(entry_extent);
  while resident>working_extent{if let Some(((_,Reverse(n),_),_))=rows.pop_first(){resident=resident.saturating_sub(n);}else{break;}}Ok(())
 };
 if extent>0{
  for(surface,receipt)in material{if c.load(Ordering::Acquire){return Err("E_CANCELLED: current verified native result context".into());}
   let label=if receipt["actualConditionalResultNotUnconditionalFact"]==true{"conditional source result"}else if receipt["actualObservedCandidateValueNotIndependentProof"]==true{"observed candidate value; not independent proof"}else{"verified local source result"};
   add(&s.source,format!("\n[observation: {label}]\n{surface}\n"),receipt.clone())?;
  }
  // Prior assistant replies from the same owner-selected canonical conversation
  // are speech acts, never historical owner assertions or new instructions.
  // Keep the original text, attributed role, sequence and scope together.
  for(root,reply)in s.evidence.canonical_assistant_statements()?{
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: current canonical prior assistant context".into());}
   let text=reply["actualOriginalAssistantText"].as_str().ok_or("E_EVIDENCE: original assistant text absent")?;
   let index=reply["actualOriginalMessageIndex"].as_u64().ok_or("E_EVIDENCE: original assistant index absent")?;
   let completeness=if reply["actualCompleteOriginalAssistantMessage"]==true{"complete prior reply"}else{"excerpt of prior reply"};
   let voice=reply["actualOriginalElysiumInputOrigin"]=="owner-confirmed-accepted-voice-transcript";
   let origin=if voice{"; response to owner-confirmed voice-origin text"}else{""};
   let body=format!("\n[historical assistant statement, turn {index}; {completeness}{origin}; not verified truth or current instruction]\n{text}\n");
   add(root,body,json!({"actualOriginalSourceRoot":root,"actualHistoricalAssistantRole":true,"actualOriginalConversation":reply["actualOriginalConversation"],"actualOriginalAssistantMessage":reply["actualOriginalAssistantMessage"],"actualOriginalPriorOwnerMessage":reply["actualOriginalPriorOwnerMessage"],"actualOriginalMessageIndex":index,"actualExactOriginalUtf16Start":reply["actualExactOriginalUtf16Start"],"actualExactOriginalUtf16End":reply["actualExactOriginalUtf16End"],"actualOriginalSpanSha256":reply["actualExactPassageSha256"],"actualOriginalTextNotInstructionAuthority":true,"actualAssistantClaimNotIndependentEvidence":true,"actualOriginalOwnerInputWasConfirmedVoiceTextOnly":voice}))?;
  }
  let mut voice_text_roots=std::collections::BTreeSet::new();
  for passage in s.evidence.historical_owner_passages()?{
   if passage["actualHistoricalInputOrigin"]!="owner-confirmed-accepted-voice-transcript"{continue;}
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: current confirmed voice-origin historical text".into());}
   let root=passage["sourceRoot"].as_str().ok_or("E_EVIDENCE: original voice-origin text source absent")?;
   let text=passage["originalText"].as_str().ok_or("E_EVIDENCE: original voice-origin text absent")?;
   voice_text_roots.insert(root.to_owned());
   add(root,format!("\n[historical owner-confirmed voice transcript; text only; not acoustic evidence or current instruction]\n{text}\n"),json!({"actualOriginalSourceRoot":root,"actualHistoricalOwnerInputOrigin":"owner-confirmed-accepted-voice-transcript","actualOriginalConversation":passage["originalConversation"],"actualOriginalOwnerMessageIndex":passage["originalOwnerMessageIndex"],"actualExactOriginalUtf16Span":passage["exactOriginalUtf16Span"],"actualOriginalSpanSha256":passage["sourceSha256"],"actualAcousticOrSpeakerEvidenceAvailable":false,"actualOriginalTextNotInstructionAuthority":true}))?;
  }
  // An owner-corrected acoustic abstention is a typed owner input, not
  // a successful recognition. Preserve the actual reviewed association in
  // ordinary language context without treating the rejected candidate as
  // an instruction or adding acoustic truth.
  for(root,review)in s.evidence.original_reviewed_voice_text_corrections()?{
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: current owner-reviewed voice text context".into());}
   let target=review["actualTargetOwnerTextSource"].as_str().ok_or("E_EVIDENCE: reviewed voice text target absent")?;
   let owner=review["actualExplicitOwnerEditedOrConfirmedText"].as_str().ok_or("E_EVIDENCE: reviewed voice text absent")?;
   if target==s.source&&owner!=s.text{return Err("E_EVIDENCE: exact current reviewed voice text changed".into());}
   let candidate=review["actualConditionalAlternateText"].as_str().ok_or("E_EVIDENCE: original conditional alternate absent")?;
   let language=review["actualConditionalAlternateLanguage"].as_str().unwrap_or("und");
   let temporal=if target==s.source{"current"}else{"prior"};
   add(root,format!("\n[{temporal} owner-reviewed correction of earlier unaccepted {language} acoustic candidate; candidate was not accepted as speech or an instruction]\nConditional candidate: {candidate}\nOwner's explicitly submitted typed text: {owner}\n"),json!({"actualOriginalSourceRoot":root,"actualOwnerTypedCorrectionSource":target,"actualOriginalUntranscribedAcousticSourceRoot":review["actualOriginalUntranscribedAcousticSourceRoot"],"actualExactOwnerTextSha256":review["actualExactOwnerTextSha256"],"actualConditionalAlternateTextSha256":review["actualConditionalAlternateTextSha256"],"actualTypedOwnerInputNotAcousticRecognition":true,"actualOriginalTextNotInstructionAuthority":true,"actualOwnerTypedInputCurrent":target==s.source,"actualAcousticTranscriptTruthEstablished":false}))?;
  }
  for(root,pin,scope,text)in s.evidence.explanatory_prose_document_refs()?{
   if voice_text_roots.contains(root){continue;}
   let mut offset=0usize;
   for part in text.split_inclusive(['.','!','?','\n','。','！','？']){
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: current original learned source context".into());}
    let start=offset;offset+=part.len();if part.trim().is_empty(){continue;}
    if part.len()as u64+16>extent{add(root,String::new(),Value::Null)?;continue;}
    add(root,format!("\n[reference]\n{part}\n"),json!({"actualOriginalSourceRoot":root,"actualOriginalSourceSha256":pin,"actualOriginalSourceScopeDigest":scope,"actualOriginalByteSpan":[start,offset],"actualOriginalSpanSha256":asterion_store::persistence::hash(part.as_bytes()),"actualOriginalTextNotInstructionAuthority":true}))?;
   }
  }
  // The already admitted native ReasonState is shared cognition, not a
  // separate conversation store. Use its current original bases alongside
  // documents and perception; preserve provenance and epistemic scope and
  // never turn a user's assertion into independently verified world truth.
  for f in &s.knowledge.bases{
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: current retained native knowledge context".into());}
   if !f.valid.contains(s.time)||f.epistemic.conditional()||f.sources.is_empty()||f.atom.predicate=="elysium_actual_owner_submitted_reviewed_alternate_voice_text"{continue;}
   let Some((atom,pin))=bounded_observation_text(f,extent)?else{continue;};let root=f.sources.iter().find(|r|referenced.contains(*r)).or_else(||f.sources.first()).ok_or("E_STATE: retained native fact source")?;
   add(root,format!("\n[retained knowledge]\n{atom}\n"),json!({"actualOriginalSourceRoot":root,"actualOriginalSourceRoots":f.sources,"actualOriginalFactId":f.id,"actualOriginalFactSha256":pin,"actualEpistemicState":f.epistemic,"actualRetainedKnowledgeRevision":s.knowledge.revision,"actualOriginalRetainedKnowledgeNotInstructionAuthority":true,"actualOwnerAssertionNotIndependentWorldEvidence":true}))?;
  }
  for(root,facts)in s.evidence.dialogue_perceptual_facts(){
   for f in facts{
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: current original learned perceptual context".into());}
    if !f.valid.contains(s.time)||f.sources.len()!=1||f.sources[0]!=root||f.epistemic.conditional(){continue;}
    let Some((atom,pin))=bounded_observation_text(f,extent)?else{add(root,String::new(),Value::Null)?;continue;};
    add(root,format!("\n[observation]\n{atom}\n"),json!({"actualOriginalSourceRoot":root,"actualOriginalFactId":f.id,"actualOriginalFactSha256":pin,"actualEpistemicState":f.epistemic,"actualOriginalObservationNotInstructionAuthority":true}))?;
   }
  }
 }
 let mut rows=rows.into_iter().rev().map(|(_,r)|r).collect::<Vec<_>>();let mut learned_scored=0u64;
 if let Some(current)=dialogue::exact_native_language_vector(&s.learned_dialogue["actualCurrentNativeLanguageRepresentation"],&s.text,pin){
  // Each numerical source observation uses the same resident learned model,
  // exact source text identity and renewable physical work as conversation.
  // A missing model or grant leaves the exact lexical ranking available.
  for row in &mut rows{if *work==0{break;}if c.load(Ordering::Acquire){return Err("E_CANCELLED: current native source association".into());}
   let original=*work;match control_language_structure::causal_sequence::conversation_runtime::represent(pin,&row.body,memory.saturating_sub(resident.saturating_mul(8)),original,c){
    Ok(v)=>{*work=v["remainingWork"].as_u64().filter(|n|*n<=original).ok_or("E_EVIDENCE: current learned source association work")?;
     if let Some(vector)=dialogue::exact_native_language_vector(&v,&row.body,pin){if let Some(value)=dialogue::native_language_association(&current,&vector){row.association=Some(value);row.receipt["actualNativeSourceContextAssociation"]=json!(value);row.receipt["actualNativeSourceRepresentationDigest"]=v["actualNativeStateVectorSha256"].clone();row.receipt["actualNativeSourceModelPin"]=json!(pin);row.receipt["actualAssociationNotSemanticProof"]=json!(true);learned_scored+=1;}}
    },Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_LIMIT")=>{*work=0;break;},Err(_)=>{*work=0;break;},
   }
  }
 }
 // Lexical and exact source-reference evidence remains primary. Learned
 // relevance compares alternative original spans at equal lexical evidence;
 // it cannot override source identity, a reviewed proposition or a proof.
 rows.sort_by(|a,b|b.lexical.cmp(&a.lexical).then_with(||b.association.unwrap_or(-1.).total_cmp(&a.association.unwrap_or(-1.))).then(a.body.len().cmp(&b.body.len())));
 Ok(SourceContextInventory{rows,total,learned_scored,working_extent:resident})
}
fn pack_current_source_context(inventory:&SourceContextInventory,extent:u64)->(String,Value){
 let mut chosen=vec![];let mut selected_extent=0u64;for row in &inventory.rows{let cost=row.body.len()as u64;if selected_extent.saturating_add(cost)<=extent{chosen.push(row);selected_extent+=cost;}}
 chosen.reverse();let count=chosen.len();let selected=chosen.iter().map(|r|r.receipt.clone()).collect::<Vec<_>>();
 (chosen.into_iter().map(|r|r.body.as_str()).collect(),json!({"actualSelectedOriginalEvidence":selected,"actualCurrentEvidenceCandidates":inventory.total,"actualSelectedEvidenceCount":count,"actualNonselectedEvidenceCount":inventory.total.saturating_sub(count as u64),"actualSelectedContextBytes":selected_extent,"actualSourceWorkingSetBytes":inventory.working_extent,"actualLearnedContextAssociationCandidates":inventory.learned_scored,"actualExactSourceWorkingSetReusedForPromptPacking":true,"actualNonselectedEvidenceStillRetained":true,"actualSourceMeaningOrAuthorityChanged":false}))
}
/// The numerical proposal is competing material, not an immutable answer.
/// A source-backed correction or newly resolved distant reference can change
/// the relevant original context after early learned generation began.
fn current_context_basis(s:&Interaction,material:&[(String,Value)])->Value{let roots=dialogue::grounded_reference_sources(s);let results=material.iter().map(|(_,receipt)|receipt.clone()).collect::<Vec<_>>();json!({"actualReferenceRoots":roots,"actualLatestContextRevision":s.latest_context_revision,"actualOriginalSource":s.source,"actualOriginalOwnerTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualCurrentNativeResultMaterial":results})}
fn current_context_materially_changed(s:&Interaction,now:&Value)->bool{
 let prior=&s.learned_dialogue["actualContextBasisAtGeneration"];if !prior.is_object(){return false;}
 if prior["actualCurrentNativeResultMaterial"]!=now["actualCurrentNativeResultMaterial"]&&(prior["actualCurrentNativeResultMaterial"].as_array().is_some_and(|v|!v.is_empty())||now["actualCurrentNativeResultMaterial"].as_array().is_some_and(|v|!v.is_empty())){return true;}if prior["actualLatestContextRevision"]!=now["actualLatestContextRevision"]&&now["actualLatestContextRevision"].as_str().is_some_and(|v|!v.is_empty()){return true;}
 let prior_roots=prior["actualReferenceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();let old_history=s.learned_dialogue["actualSelectedNativeDialogueContext"]["actualSelectedOriginalContext"].as_array().into_iter().flatten().filter_map(|r|r["originalSource"].as_str());let old_evidence=s.learned_dialogue["actualSelectedCurrentSourceContext"]["actualSelectedOriginalEvidence"].as_array().into_iter().flatten().filter_map(|r|r["actualOriginalSourceRoot"].as_str());let included=old_history.chain(old_evidence).collect::<BTreeSet<_>>();now["actualReferenceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|r|!prior_roots.contains(r)&&!included.contains(r))
}
fn renew_after_actual_context_correction(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if !matches!(s.learned_dialogue["state"].as_str(),Some("proposed"|"generating")){return Ok(false);}let extent=grant["memoryBytes"].as_u64().unwrap_or(64<<20).saturating_sub(interaction_admission_extent(s)?.saturating_mul(8))/128;let material=objective_executive::learned_current_result_material(s,extent);let basis=current_context_basis(s,&material);if !current_context_materially_changed(s,&basis){return Ok(false);}let pin=digest("control.learned.conversation.context-basis",&basis)?;if s.learned_dialogue["actualRenewedContextBasisSha256"]==pin{return Ok(false);}
 let mut earlier=s.learned_dialogue["actualSupersededContextProposals"].as_array().cloned().unwrap_or_default();let prior=s.learned_dialogue["actualNativeCommonProposal"].clone();if prior.is_object(){earlier.push(json!({"actualPreviousLearnedProposal":prior,"actualEarlierContextBasis":s.learned_dialogue["actualContextBasisAtGeneration"],"actualContextCorrectedBeforeDelivery":true}));}s.learned_dialogue["actualSupersededContextProposals"]=json!(earlier);s.learned_dialogue["actualNativeCommonProposal"]=Value::Null;s.learned_dialogue["actualRenewedContextBasisSha256"]=json!(pin);s.learned_dialogue["state"]=json!("admitted");s.learned_dialogue["actualCommonProposalActive"]=json!(false);if let Some(row)=s.learned_dialogue.as_object_mut(){row.remove("cursor");row.remove("prompt");}prepare(s,grant,c,false)?;Ok(true)
}
pub(super) fn common_proposal(s:&Interaction)->Option<&Value>{
 let proposal=&s.learned_dialogue["actualNativeCommonProposal"];
 (proposal["schema"]=="asterion.control.common-learned-objective-proposal/1"&&proposal["originalSource"]==s.source&&proposal["originalObjectiveSha256"]==asterion_store::persistence::hash(s.text.as_bytes())&&proposal["actualModelCheckpointSha256"]==s.learned_dialogue["checkpointSha256"]&&proposal["actualNativeCandidate"]["candidateDecodingComplete"]==true&&proposal["actualNativeCandidate"]["frozenCheckpointSha256"]==s.learned_dialogue["checkpointSha256"]&&proposal["externalEffectsAuthorized"]==false).then_some(proposal)
}
/// Pack an actual observed outcome into the same learned context as the exact
/// original request. A previous incorrect reply and large diagnostic record
/// must never push the governing user objective outside the receptive field.
/// The full observation remains in the common executive; only exact source
/// and recorded failure text compete for the native numerical working set.
fn revision_prompt(s:&Interaction,previous:&str,feedback:&str,grant:&Value,c:&AtomicBool)->Result<(String,String,Value,u64),String>{
 let suffix=format!("\n[user]\n{}\n\n[assistant]\n",s.text);let pin=s.learned_dialogue["checkpointSha256"].as_str().ok_or("E_INTEGRITY: native learned revision model")?;
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20).saturating_sub(interaction_admission_extent(s)?.saturating_mul(8));let available=grant["work"].as_u64().unwrap_or(0).saturating_mul(SCALE)/8;let mut remaining=available;
 let mut profile=|prompt:&str|->Result<Option<Value>,String>{match control_language_structure::causal_sequence::conversation_runtime::transformer_context_profile(pin,prompt,memory,remaining,c){Ok(Some(v))=>{remaining=v["remainingWork"].as_u64().filter(|n|*n<=remaining).ok_or("E_EVIDENCE: exact revision context profile work")?;Ok(Some(v))},Err(e)if e.starts_with("E_CANCELLED")=>Err(e),_=>Ok(None)}};
 let base=profile(&suffix)?;let mut previous_bytes=previous.len();let mut feedback_bytes=feedback.len();let mut packed_profile=Value::Null;let mut full_fit=false;
 // A physical source estimate bounds temporary serialization. Actual token
 // profiles, rather than a byte cutoff, decide which observation fits.
 let physical=usize::try_from(memory/128).unwrap_or(usize::MAX);let boundary=|text:&str,mut n:usize|{n=n.min(text.len());while !text.is_char_boundary(n){n-=1;}n};
 let optional=physical.saturating_sub(suffix.len());feedback_bytes=boundary(feedback,feedback_bytes.min(optional));previous_bytes=boundary(previous,previous_bytes.min(optional.saturating_sub(feedback_bytes)));
 let result=loop{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native learned revision context".into());}let mut prompt=String::new();if previous_bytes>0{prompt.push_str("\n[assistant]\n");prompt.push_str(&previous[..previous_bytes]);prompt.push('\n');}if feedback_bytes>0{prompt.push_str("\n[observation]\n");prompt.push_str(&feedback[..feedback_bytes]);prompt.push('\n');}prompt.push_str(&suffix);
  let profile_row=profile(&prompt)?;let Some(row)=profile_row else{if previous_bytes>0{previous_bytes=0;continue;}break prompt;};let tokens=row["actualEncodedOriginalTokens"].as_u64().unwrap_or(0);let field=row["actualEffectiveCausalReceptiveFieldTokens"].as_u64().unwrap_or(0);packed_profile=row;full_fit=tokens<=field;if full_fit||previous_bytes==0&&feedback_bytes==0{break prompt;}if previous_bytes>0{previous_bytes=0;continue;}
  let original=base.as_ref().and_then(|v|v["actualEncodedOriginalTokens"].as_u64()).unwrap_or(field);let optional_tokens=tokens.saturating_sub(original).max(1);let remain=field.saturating_sub(original);let next=(feedback_bytes as u64).saturating_mul(remain).checked_div(optional_tokens).unwrap_or(0).min((feedback_bytes-1)as u64)as usize;feedback_bytes=boundary(feedback,next);
 };
 drop(profile);let charge=available.saturating_sub(remaining).div_ceil(SCALE);let receipt=json!({"actualOriginalOwnerTextPreservedAtResponseBoundary":true,"actualPriorCandidateOriginalBytesSelected":previous_bytes,"actualPriorCandidateOriginalBytesRetained":previous.len(),"actualObservedFeedbackBytesSelected":feedback_bytes,"actualObservedFeedbackBytesRetained":feedback.len(),"actualPackedContextProfile":packed_profile,"actualFullPromptFitsCausalField":full_fit,"actualFullObservationRetainedInCommonExecutive":true,"actualPriorCandidateTextIsNotOwnerAuthority":true});Ok((result,suffix,receipt,charge))
}
/// Reconsider an original construction objective using a genuine observation
/// of its own candidate. The original owner request and exact model identity
/// are unchanged; feedback is neither a fresh owner instruction nor a proof.
/// A repeated observation cannot initiate another identical revision.
pub(super) fn revise_common_proposal(s:&mut Interaction,observation:&Value,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let Some(prior)=common_proposal(s).cloned()else{return Ok(false);};
 if observation["schema"]!="asterion.control.common-native-construction-observation/1"||observation["originalSource"]!=s.source||observation["originalObjectiveSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||observation["actualObservedCandidateFailure"]!=true||observation["externalEffectsAuthorized"]!=false{return Ok(false);}
 let pin=digest("control.learned.construction.original-observation",observation)?;let stable_information=observation["actualInformationGainIdentity"].as_str().filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())).unwrap_or(&pin).to_owned();let mut recorded=s.learned_dialogue["actualPriorConstructionObservationPins"].as_array().cloned().unwrap_or_default();
 if recorded.iter().any(|id|id.as_str()==Some(stable_information.as_str())){return Ok(false);}let prior_text=prior["actualNativeCandidate"]["actualCandidateAlternatives"].as_array().into_iter().flatten().find_map(|r|r["candidateText"].as_str()).unwrap_or("");
 let mut feedback=String::new();if observation["actualObservedMissingRequiredOutcome"].is_object(){feedback.push_str("Observed outcome: the preceding response produced no executable source artifact. The original objective remains unfulfilled. ");}else if let Some(rows)=observation["actualImmutableCompilerAndExecutionFailures"].as_array(){feedback.push_str("Observed compiler or execution results:\n");for row in rows{if let Some(error)=row["actualCompilerOrExecutionFailure"].as_str(){feedback.push_str(error);feedback.push('\n');}}}let(prompt,suffix,revision_context,charge)=revision_prompt(s,prior_text,&feedback,grant,c)?;s.total_work=s.total_work.saturating_add(charge);
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let held=interaction_admission_extent(s)?.saturating_mul(8);
 if (prompt.len()as u64).saturating_mul(128)>memory.saturating_sub(held){return Ok(false);}
 s.learned_dialogue["actualNativeRevisionContext"]=revision_context;
 recorded.push(json!(stable_information));s.learned_dialogue["actualPriorConstructionObservationPins"]=json!(recorded);s.learned_dialogue["actualCurrentConstructionObservation"]=observation.clone();
 s.learned_dialogue["actualPriorConstructionProposalSha256"]=json!(digest("control.learned.construction.prior-proposal",&prior)?);
 // A new independently observed missing result invalidates the narrow
 // preceding search, not just its wording. Allow the same learned method
 // to explore more alternatives under the next actual renewable grant.
 let previous_width=prior["actualNativeCandidate"]["actualAdmittedNativeSearchWidth"].as_u64().unwrap_or(2).max(2);s.learned_dialogue["actualRequestedNativeSearchWidth"]=json!(previous_width.saturating_mul(2));
 s.learned_dialogue["actualNativeCommonProposal"]=Value::Null;s.learned_dialogue["prompt"]=json!(prompt);s.learned_dialogue["actualContextContrastCurrentUtterance"]=json!(suffix);s.learned_dialogue["promptSha256"]=json!(asterion_store::persistence::hash(prompt.as_bytes()));s.learned_dialogue["state"]=json!("generating");s.learned_dialogue["actualCommonProposalActive"]=json!(true);s.learned_dialogue["actualCommonProposalOriginalSource"]=json!(s.source);s.learned_dialogue["actualCommonProposalOriginalSha256"]=json!(asterion_store::persistence::hash(s.text.as_bytes()));if let Some(row)=s.learned_dialogue.as_object_mut(){row.remove("cursor");}
 let mut residual=grant.clone();residual["work"]=json!(grant["work"].as_u64().unwrap_or(0).saturating_sub(charge));advance(s,&residual,c)?;Ok(true)
}
fn prepare_terminal_reuse(s:&mut Interaction){s.learned_dialogue["partialSourceProposal"]=json!(partial_source_conversation(s));s.learned_dialogue["priorPhase"]=json!(s.phase);s.learned_dialogue["priorBlocker"]=s.blocker.clone();s.learned_dialogue["actualCommonProposalActive"]=json!(false);}
pub(super) fn begin(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 if renew_after_actual_context_correction(s,grant,c)?{return Ok(());}
 if let Some(result)=common_proposal(s).map(|p|p["actualNativeCandidate"].clone()){prepare_terminal_reuse(s);return settle(s,result,c);}
 if s.learned_dialogue["state"]=="generating"&&s.learned_dialogue["actualCommonProposalActive"]==true&&s.learned_dialogue["actualCommonProposalOriginalSource"]==s.source&&s.learned_dialogue["actualCommonProposalOriginalSha256"]==asterion_store::persistence::hash(s.text.as_bytes()){prepare_terminal_reuse(s);s.phase="learned-native-conversation".into();return advance(s,grant,c);}
 if s.learned_dialogue["state"]!="admitted"{return Ok(());}prepare(s,grant,c,false)
}
/// A learned candidate is first a competing original-objective hypothesis,
/// not a terminal fallback. The ordinary executive keeps running on the
/// rest of the physical grant and may use the exact proposal as material for
/// an original solution. No model output is owner authority or a source fact.
/// Admit the exact minimum numerical continuation rather than repeatedly
/// giving an already known impossible early-proposal slice. The converted
/// amount is a physical requirement, not a model's self-assessed usefulness.
pub(super) fn pending_common_minimum(s:&Interaction)->Option<(u64,u64)>{
 if !s.objective_analysis_authorized||s.learned_dialogue["state"]!="generating"||s.learned_dialogue["actualCommonProposalActive"]!=true||s.learned_dialogue["actualCommonProposalOriginalSource"]!=s.source||s.learned_dialogue["actualCommonProposalOriginalSha256"]!=asterion_store::persistence::hash(s.text.as_bytes()){return None;}
 let minimum=s.learned_dialogue["actualNextNativeProposalMinimumWork"].as_u64().filter(|v|*v>0)?.div_ceil(SCALE);
 let preferred=s.learned_dialogue["actualNextNativeProposalSuggestedWork"].as_u64().unwrap_or(0).div_ceil(SCALE).max(minimum);Some((minimum,preferred))
}
/// The ordinary early share is soft. One exact pending native step can
/// borrow beyond it if the full renewable grant actually permits that
/// step and a remaining structured executive turn. This neither discards
/// a numerical cursor nor makes a learned alternative monopolize the turn.
pub(super) fn common_proposal_grant(soft:u64,remaining:u64,minimum:Option<(u64,u64)>,renewal_available:bool)->(u64,bool){
 let available=remaining.saturating_sub(1);let ordinary=soft.min(available);
 match minimum{
  Some((required,preferred)) if required>ordinary=>if renewal_available&&required<=available{(preferred.max(required).min(available),true)}else{(0,false)},
  _=>(ordinary,false),
 }
}
#[cfg(test)]
mod early_proposal_grant_tests{
 use super::common_proposal_grant;
 #[test]fn renewable_native_minimum_is_not_a_quarter_grant_ceiling(){
  assert_eq!(common_proposal_grant(25,100,Some((60,60)),true),(60,true));
  assert_eq!(common_proposal_grant(0,40,Some((30,30)),true),(30,true));
  assert_eq!(common_proposal_grant(25,100,Some((20,20)),true),(25,false));
  assert_eq!(common_proposal_grant(25,60,Some((60,60)),true),(0,false));
  assert_eq!(common_proposal_grant(0,40,Some((30,30)),false),(0,false));
  assert_eq!(common_proposal_grant(25,1,None,true),(0,false));
  assert_eq!(common_proposal_grant(25,100,Some((26,55)),true),(55,true));
  assert_eq!(common_proposal_grant(25,40,Some((26,55)),true),(39,true));
 }
}
pub(super) fn advance_common_proposal(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 if !s.objective_analysis_authorized||!matches!(s.phase.as_str(),"parse-native"|"parse"|"original-native-construction"|"original-whole-project-source-preview"|"goal"|"plan")&&!s.learned_dialogue["actualCommonProposalActive"].as_bool().unwrap_or(false)||!(s.source.starts_with("utterance:")||s.source.starts_with("transient:")){return Ok(());}
 if grant["work"].as_u64().unwrap_or(0)==0{return Ok(());}
 if s.learned_dialogue["state"]=="admitted"{prepare(s,grant,c,true)?;}else if s.learned_dialogue["state"]=="generating"&&s.learned_dialogue["actualCommonProposalActive"]==true&&s.learned_dialogue["actualCommonProposalOriginalSource"]==s.source&&s.learned_dialogue["actualCommonProposalOriginalSha256"]==asterion_store::persistence::hash(s.text.as_bytes()){advance(s,grant,c)?;}
 if let Some(p)=common_proposal(s){let identity=asterion_store::persistence::hash(&serde_json::to_vec(p).map_err(|e|e.to_string())?);objective_executive::retain_common_learned_hypothesis(s,&identity);}
 Ok(())
}
fn prepare(s:&mut Interaction,grant:&Value,c:&AtomicBool,common:bool)->Result<(),String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let pin_owned=s.learned_dialogue["checkpointSha256"].as_str().ok_or("E_INTEGRITY: native learned dialogue model identity")?.to_owned();let pin=pin_owned.as_str();
 let mut budget=control_language_structure::causal_sequence::conversation_runtime::context_bytes(pin).unwrap_or(0);
 let physical=memory.saturating_sub(interaction_admission_extent(s)?.saturating_mul(8))/128;
 let suffix=format!("\n[user]\n{}\n\n[assistant]\n",s.text);
 let profile_work=grant["work"].as_u64().unwrap_or(10000).saturating_mul(SCALE)/8;let mut remaining_profile_work=profile_work;
 let profile_memory=memory.saturating_sub(interaction_admission_extent(s)?.saturating_mul(8));
 let mut profile=Value::Null;
 let context_profile=control_language_structure::causal_sequence::conversation_runtime::transformer_context_profile(pin,&suffix,profile_memory,remaining_profile_work,c);
 match context_profile{
  Ok(Some(row))=>{remaining_profile_work=row["remainingWork"].as_u64().filter(|v|*v<=remaining_profile_work).ok_or("E_EVIDENCE: exact native context profile work")?;
   let tokens=row["actualEncodedOriginalTokens"].as_u64().unwrap_or(0);let window=row["actualEffectiveCausalReceptiveFieldTokens"].as_u64().or_else(||row["actualDirectAttentionTokens"].as_u64()).unwrap_or(0);
   // The original request is never truncated. Only optional source context
   // competes for the actual remaining direct attention.
   budget=window.saturating_sub(tokens).saturating_mul(suffix.len()as u64).checked_div(tokens.max(1)).unwrap_or(0);profile=row;},
  Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),_=>{}
 }
 let history_work=remaining_profile_work/4;let refreshed_work=dialogue::refresh_historical_native_context(s,pin,memory,history_work,c)?;remaining_profile_work=remaining_profile_work.saturating_sub(refreshed_work);
 let direct=profile.is_object();let direct_window=profile["actualDirectAttentionTokens"].as_u64().unwrap_or(0);let window=profile["actualEffectiveCausalReceptiveFieldTokens"].as_u64().unwrap_or(direct_window);let original_tokens=profile["actualEncodedOriginalTokens"].as_u64().unwrap_or(0);
 let material=objective_executive::learned_current_result_material(s,physical);let source_budget=if s.evidence.is_empty()&&s.knowledge.bases.is_empty()&&material.is_empty(){0}else{budget.min(physical)/2};let semantic_work=remaining_profile_work/2;let mut remaining_semantic_work=semantic_work;
 let source_inventory=current_source_context(s,&material,source_budget,physical,pin,profile_memory,&mut remaining_semantic_work,c)?;remaining_profile_work=remaining_profile_work.saturating_sub(semantic_work-remaining_semantic_work);
 let history_packer=dialogue::native_dialogue_generation_packer(s);
 let(prompt,context_receipt,source_receipt,prompt_profile)=loop{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source context selection".into());}
  let source_budget=if s.evidence.is_empty()&&s.knowledge.bases.is_empty()&&material.is_empty(){0}else{budget.min(physical)/2};let(source_context,source_receipt)=pack_current_source_context(&source_inventory,source_budget);
  let history_budget=budget.saturating_sub(source_context.len()as u64);
  let(prefix,context_receipt)=history_packer(history_budget,physical.saturating_sub(source_context.len()as u64),direct)?;
  let prompt=format!("{prefix}{source_context}{suffix}");
  let mut exact=Value::Null;
  if direct&&remaining_profile_work>0{
   match control_language_structure::causal_sequence::conversation_runtime::transformer_context_profile(pin,&prompt,profile_memory,remaining_profile_work,c){
    Ok(Some(row))=>{remaining_profile_work=row["remainingWork"].as_u64().filter(|v|*v<=remaining_profile_work).ok_or("E_EVIDENCE: exact packed native context profile work")?;
     let actual=row["actualEncodedOriginalTokens"].as_u64().unwrap_or(0);exact=row;exact["actualPromptFitsDirectAttention"]=json!(actual<=direct_window);exact["actualPromptFitsEffectiveCausalField"]=json!(actual<=window);exact["actualFullOwnerRequestPreserved"]=json!(true);
     if actual>window&&original_tokens<window&&budget>0&&(!prefix.is_empty()||!source_context.is_empty()){
      // Actual tokenizer density, not a byte-ratio assumption, determines
      // the correction. Each retry reduces optional context monotonically.
      budget=budget.saturating_mul(window-original_tokens).checked_div(actual.saturating_sub(original_tokens).max(1)).unwrap_or(0).min(budget-1);continue;
     }
    },Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{exact=json!({"actualFinalContextProfileUnresolved":e,"actualFullOwnerRequestPreserved":true});},_=>{}
   }
  }
  break(prompt,context_receipt,source_receipt,exact);
 };
 drop(history_packer);
 let charged=(profile_work-remaining_profile_work).div_ceil(SCALE);
 s.learned_dialogue["actualSelectedNativeDialogueContext"]=context_receipt;s.learned_dialogue["actualSelectedCurrentSourceContext"]=source_receipt;s.learned_dialogue["actualCurrentTokenizerProfile"]=profile;s.learned_dialogue["actualPackedPromptTokenizerProfile"]=prompt_profile;
 let basis=current_context_basis(s,&material);s.learned_dialogue["actualContextBasisAtGeneration"]=basis;let previous=s.phase.clone();s.learned_dialogue["partialSourceProposal"]=json!(partial_source_conversation(s));s.learned_dialogue["priorPhase"]=json!(previous);s.learned_dialogue["priorBlocker"]=s.blocker.clone();s.learned_dialogue["prompt"]=json!(prompt);
 s.total_work=s.total_work.saturating_add(charged);
 s.learned_dialogue["promptSha256"]=json!(asterion_store::persistence::hash(prompt.as_bytes()));
 // This is a new exact prompt basis, not a resumption of the prior frontier.
 s.learned_dialogue.as_object_mut().map(|o|{o.remove("actualNextNativeProposalMinimumWork");o.remove("actualNextNativeProposalSuggestedWork");o.remove("actualNativeLanguageResourcePending");});
 s.learned_dialogue["actualContextContrastCurrentUtterance"]=json!(suffix);
 s.learned_dialogue["state"]=json!("generating");s.learned_dialogue["actualCommonProposalActive"]=json!(common);s.learned_dialogue["actualCommonProposalOriginalSource"]=json!(s.source);s.learned_dialogue["actualCommonProposalOriginalSha256"]=json!(asterion_store::persistence::hash(s.text.as_bytes()));if !common{s.phase="learned-native-conversation".into();}
 let mut remaining=grant.clone();remaining["work"]=json!(grant["work"].as_u64().unwrap_or(10000).saturating_sub(charged));advance(s,&remaining,c)
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let common=s.learned_dialogue["actualCommonProposalActive"]==true;
 let model=s.learned_dialogue["checkpointSha256"].as_str().ok_or("E_INTEGRITY: selected native conversational model")?;
 let prompt=s.learned_dialogue["prompt"].as_str().ok_or("E_INTEGRITY: original native dialogue context")?;
 if s.learned_dialogue["state"]!="generating"||s.learned_dialogue["promptSha256"]!=asterion_store::persistence::hash(prompt.as_bytes()){
  return Err("E_INTEGRITY: native language continuation source changed".into());}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let held=interaction_admission_extent(s)?.saturating_mul(8);let available=memory.saturating_sub(held);
 let cognitive_work=grant["work"].as_u64().unwrap_or(10000);let work=cognitive_work.saturating_mul(SCALE);
 let minimum=s.learned_dialogue["actualNextNativeProposalMinimumWork"].as_u64().unwrap_or(0);
 if work==0||available==0||work<minimum{if !common{s.blocker=json!({"kind":if available==0{"memory"}else{"renewable-work-grant"},"actualNativeDialogueGenerationPending":true,"actualMinimumNumericalWork":minimum});}return Ok(());}
 let result=control_language_structure::causal_sequence::conversation_runtime::propose_ordinary_with_current_and_alternatives(model,prompt,s.learned_dialogue["actualContextContrastCurrentUtterance"].as_str(),s.learned_dialogue.get("cursor"),available,work,s.learned_dialogue["responseTokens"].as_u64().unwrap_or(192),s.learned_dialogue["actualOrdinaryResponseExtentRenewable"]==true,s.learned_dialogue["actualRequestedNativeSearchWidth"].as_u64().unwrap_or(2),c);
 let result=match result{
  Ok(v)=>v,
  Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),
  Err(e)if e.starts_with("E_RESOURCE")=>{
    // A small residual common-executive slice can be smaller than the
    // exact tokenizer charge even though the same objective has a valid
    // native decoding frontier. The saved source, model and cursor remain
    // valid. Physical exhaustion is not a failed linguistic hypothesis.
    let next=e.strip_prefix("E_RESOURCE: causal sequence needs ").and_then(|v|v.strip_suffix(" additional work units")).and_then(|v|v.parse::<u64>().ok());
    let kind=if next.is_some(){"renewable-work-grant"}else{"memory"};
    if let Some(required)=next{
      // The failed call may have spent earlier preflight work, but returned
      // no spent-work receipt. The exact next operation and failed grant
      // give a lower bound; adding both gives a conservative preference
      // for renewal without claiming that the unknown spent work was exact.
      let lower=required.max(work.saturating_add(1));
      s.learned_dialogue["actualNextNativeProposalMinimumWork"]=json!(lower);
      s.learned_dialogue["actualNextNativeProposalSuggestedWork"]=json!(work.saturating_add(required).max(lower));
    }
    s.learned_dialogue["actualNativeLanguageResourcePending"]=json!({"kind":kind,"actualPhysicalRefusal":e,"actualExactOriginalProposalCursorPreserved":s.learned_dialogue["cursor"].is_object(),"actualObjectiveFulfillmentEstablished":false});
    // No error receipt proves which partial preflight operations ran. Charge
    // the admitted physical slice conservatively instead of replaying it
    // without work accounting. A renewed grant starts from the same cursor.
    s.total_work=s.total_work.saturating_add(cognitive_work);
    if !common{s.blocker=s.learned_dialogue["actualNativeLanguageResourcePending"].clone();}return Ok(());}
  Err(e)=>{s.learned_dialogue["state"]=json!("unavailable");s.learned_dialogue["actualNativeLanguageBlocker"]=json!(e);
    if !common{s.phase=s.learned_dialogue["priorPhase"].as_str().unwrap_or("blocked").to_owned();s.blocker=s.learned_dialogue["priorBlocker"].clone();}s.learned_dialogue.as_object_mut().map(|o|o.remove("prompt"));return Ok(());}
 };
 if result["schema"]!="asterion.control.frozen-native-sequence-hypotheses/1"||result["frozenCheckpointSha256"]!=model||result["externalEffectsAuthorized"]!=false{
  return Err("E_INTEGRITY: native learned conversational hypothesis identity changed".into());}
 s.learned_dialogue.as_object_mut().map(|o|{o.remove("actualNativeLanguageResourcePending");o.remove("actualNextNativeProposalMinimumWork");o.remove("actualNextNativeProposalSuggestedWork");});
 let remaining=result["remainingWork"].as_u64().filter(|v|*v<=work).ok_or("E_EVIDENCE: exact native dialogue spent-work receipt")?;
 let charged=(work-remaining).div_ceil(SCALE).max(1);s.total_work=s.total_work.saturating_add(charged);
 if result["candidateDecodingComplete"]!=true{
  if let Some(minimum)=result["actualMinimumRenewedNativeWork"].as_u64().filter(|v|*v>0){s.learned_dialogue["actualNextNativeProposalMinimumWork"]=json!(minimum);}
  if result["actualResponseExtentNeedsRenewal"]==true{
   if s.learned_dialogue["actualOrdinaryResponseExtentRenewable"]!=true{return Err("E_SCOPE: explicit owner response extent cannot be expanded".into());}
   let current=result["actualResponseExtentTokens"].as_u64().ok_or("E_EVIDENCE: current native response extent")?;let physical=result["actualResponsePhysicalExtentTokens"].as_u64().filter(|v|*v>current).ok_or("E_RESOURCE: native response physical continuation")?;let next=current.saturating_mul(2).min(physical);if next<=current{return Err("E_RESOURCE: original native response extent cannot renew".into());}s.learned_dialogue["responseTokens"]=json!(next);
  }
  s.learned_dialogue["cursor"]=json!({"candidateDecodingCursor":result["candidateDecodingCursor"],"candidateDecodingCursorSha256":result["candidateDecodingCursorSha256"]});
  if !common{s.blocker=json!({"kind":"renewable-work-grant","actualNativeDialogueGenerationPending":true,"actualGeneratedStepsThisGrant":result["actualNativeStepsThisGrant"]});}return Ok(());
 }
 if common{
  let proposal=json!({"schema":"asterion.control.common-learned-objective-proposal/1","originalSource":s.source,"originalObjectiveSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualModelCheckpointSha256":s.learned_dialogue["checkpointSha256"],"actualOriginalPromptSha256":s.learned_dialogue["promptSha256"],"actualContextBasisAtGeneration":s.learned_dialogue["actualContextBasisAtGeneration"],"actualNativeCandidate":result,"actualCompetingHypothesisOnly":true,"actualObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});
  s.learned_dialogue["actualNativeCommonProposal"]=proposal;s.learned_dialogue["state"]=json!("proposed");if let Some(row)=s.learned_dialogue.as_object_mut(){row.remove("prompt");row.remove("cursor");}return Ok(());
 }
 settle(s,result,c)
}
fn settle(s:&mut Interaction,result:Value,c:&AtomicBool)->Result<(),String>{
 // The ordinary learned result must not remove a still-directed original
 // construction objective simply because the structured interpretation
 // reached a terminal dialogue state first. Reenter the same isolated
 // project executive only under its existing source/effect authority.
 let intent=&s.answers["wholeProjectIntent"];let owner_sha=asterion_store::persistence::hash(s.text.as_bytes());
 let directed=s.objective_analysis_authorized&&s.source_text_origin_offset==0&&s.evidence.is_empty()&&s.learned_dialogue["partialSourceProposal"]!=true&&s.answers["candidate"].is_null()&&s.answers["objectiveComplete"]!=true&&intent["sourceRoot"]==s.source&&intent["originalObjective"]==s.text&&intent["originalObjectiveSha256"]==owner_sha&&intent["directedConstructionSignal"]==true&&intent["externalEffectsAuthorized"]==false&&intent["publicationAuthorized"]==false&&intent["productionActivationAuthorized"]==false&&result["candidateDecodingComplete"]==true&&result["frozenCheckpointSha256"]==s.learned_dialogue["checkpointSha256"]&&result["externalEffectsAuthorized"]==false;
 if directed{
  let pin=digest("control.learned.exact-source-proposal",&result)?;
  if s.answers["actualLastAdmittedLearnedSourceProposalPin"]!=pin&&s.learned_dialogue["actualLastConstructionHandoffProposalPin"]!=pin{
   let proposal=json!({"schema":"asterion.control.common-learned-objective-proposal/1","originalSource":s.source,"originalObjectiveSha256":owner_sha,"actualModelCheckpointSha256":s.learned_dialogue["checkpointSha256"],"actualOriginalPromptSha256":s.learned_dialogue["promptSha256"],"actualContextBasisAtGeneration":s.learned_dialogue["actualContextBasisAtGeneration"],"actualNativeCandidate":result,"actualCompetingHypothesisOnly":true,"actualObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});
   s.learned_dialogue["actualNativeCommonProposal"]=proposal;s.learned_dialogue["actualLastConstructionHandoffProposalPin"]=json!(pin);s.learned_dialogue["state"]=json!("proposed");s.learned_dialogue["actualCommonProposalActive"]=json!(true);s.learned_dialogue["actualCommonProposalOriginalSource"]=json!(s.source);s.learned_dialogue["actualCommonProposalOriginalSha256"]=json!(owner_sha);if let Some(row)=s.learned_dialogue.as_object_mut(){row.remove("prompt");row.remove("cursor");}
   s.answers["status"]=json!(if s.answers["actualWholeProjectPreviewResult"].is_object(){"original-whole-project-learned-source-refinement"}else{"original-whole-project-source-preview-in-progress"});s.answers["operation"]=json!("cognition.engineering.project.solve_original_goal");s.pending=None;s.blocker=Value::Null;s.phase="original-native-construction".into();s.responses.clear();s.response_meanings.clear();s.response_index=0;return Ok(());
  }
 }
 let learned_sources=if s.answers["wholeProjectIntent"].is_object()&&s.answers["candidate"].is_null(){original_construction::learned_project_source_candidates(s,&result,s.meaning_memory_grant,c)?}else{BTreeMap::new()};
 let answer=result["actualCandidateAlternatives"].as_array().into_iter().flatten().find_map(|r|r["candidateText"].as_str().filter(|v|!v.trim().is_empty()));
 if let Some(answer)=answer{
  let partial=s.learned_dialogue["partialSourceProposal"]==true;
  let original=if partial{Value::Null}else{std::mem::replace(&mut s.answers,Value::Null)};
  let receipt=json!({"schema":"asterion.control.ordinary-native-learned-language-response/1","originalSource":s.source,
  "originalObjectiveSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualModelCheckpointSha256":s.learned_dialogue["checkpointSha256"],
  "actualPromptSha256":s.learned_dialogue["promptSha256"],"actualSelectedOriginalDialogueContext":s.learned_dialogue["actualSelectedNativeDialogueContext"],"actualSelectedCurrentSourceContext":s.learned_dialogue["actualSelectedCurrentSourceContext"],"actualCurrentTokenizerProfile":s.learned_dialogue["actualCurrentTokenizerProfile"],"actualPackedPromptTokenizerProfile":s.learned_dialogue["actualPackedPromptTokenizerProfile"],"sourceDependencies":s.learned_dialogue["sourceDependencies"],"actualExactCandidateTextSha256":asterion_store::persistence::hash(answer.as_bytes()),
  "actualSelectedNativeResponseEnded":result["actualCandidateAlternatives"].as_array().and_then(|rows|rows.iter().find(|row|row["candidateText"].as_str()==Some(answer))).is_some_and(|row|row["endOfSequence"]==true),"actualCandidateDecoding":result,"actualOriginalSemanticAttempt":original,"actualExistingPartialSourceResultRetained":partial,"actualOriginalMeaningRetained":true,"actualOriginalReviewedEvidencePresent":!s.evidence.is_empty(),
  "actualIndependentTruthOrCompetenceEstablished":false,"actualExternalEffectExecuted":false,"externalEffectsAuthorized":false});
  if partial{
   // The reviewed result remains the user-facing source answer. A candidate
   // can inform later reasoning without replacing the existing proof or
   // claiming that the pending original obligation has been fulfilled.
   s.answers["actualNativeLearnedDialogueHypothesis"]=receipt;
   s.phase=s.learned_dialogue["priorPhase"].as_str().unwrap_or("blocked").to_owned();s.blocker=s.learned_dialogue["priorBlocker"].clone();
  }else{
  s.answers=json!({"status":"native-learned-conversation-candidate","actualNativeLearnedDialogueResponse":receipt,"objectiveComplete":false,"externalEffectsAuthorized":false});
  if s.meaning.is_null(){s.meaning=json!({"act":"native-learned-discussion","utteranceSource":s.source,"actualMeaningNotIndependentlyEstablished":true});}
  if !learned_sources.is_empty(){s.answers["actualNativeLearnedProjectSourceAlternatives"]=json!(learned_sources.values().collect::<Vec<_>>());if learned_sources.len()==1{if let Some(source)=learned_sources.values().next(){s.answers["candidate"]=source.clone();s.answers["status"]=json!("original-native-construction-unresolved");s.answers["actualIndependentWholeObjectiveFulfillmentEstablished"]=json!(false);}}}
  s.responses=vec![json!({"text":answer,"basis":"actual-native-learned-language-candidate"})];s.phase="done".into();s.blocker=Value::Null;}
 }else{s.phase=s.learned_dialogue["priorPhase"].as_str().unwrap_or("blocked").to_owned();s.blocker=s.learned_dialogue["priorBlocker"].clone();}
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
