//! An answer to an actually displayed native acoustic clarification supplies
//! a new explicit original owner fragment. Reconstruct only from retained
//! exact accepted source bytes plus that new fragment, then use the ordinary
//! read-only native language parser to independently replay the selected
//! complete meaning. No selection by acoustic rank or prior candidate prose.
use super::*;
use semantic::meaning_graph::{MeaningGraph,Modality,SourcePin,SpeechForce};
const DISPLAY:&str="asterion.control.elysium-native-acoustic-clarification-display/1";
const CLARIFICATION:&str="asterion.control.native-same-acoustic-path-meaning-clarification/1";
const CORRECTION:&str="asterion.control.native-displayed-acoustic-meaning-selection/1";
const CURSOR:&str="actualNativeAcousticCorrectionReplayCursor";

fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn hex(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))}
fn span(v:&Value)->Option<(usize,usize)>{let a=usize::try_from(v[0].as_u64()?).ok()?;let b=usize::try_from(v[1].as_u64()?).ok()?;(a<b).then_some((a,b))}
fn display(s:&Interaction,root:&str,sha:&str,kind:&str,text:&str,facts:&[Fact])->Option<Value>{
 let lease=super::super::meaning_context::ephemeral_elysium_context(s)?;
 if !root.starts_with("reviewed-elysium-presence:")||kind!="typed-observation"||root.rsplit_once(':')?.1!=sha||hash(text)!=sha||facts.len()!=1{return None;}
 let f=&facts[0];let body:Value=serde_json::from_str(text).ok()?;
 if !f.valid.contains(s.time)||f.id!=format!("{root}:source:fact")||f.epistemic!=Epistemic::Observed||f.atom.negative||f.atom.predicate!="elysium_actual_native_acoustic_clarification_displayed"||f.sources.as_slice()!=[root]||f.atom.arguments.as_slice()!=[json!(root),body.clone()]||
    body["schema"]!=DISPLAY||body["actualDisplayedInForeground"]!=true||body["ownerReadOrUnderstoodEstablished"]!=false||body["actualOwnerSelectionEstablished"]!=false||body["ownerApprovalOrNewExecutionEstablished"]!=false||body["externalEffectsAuthorized"]!=false{return None;}
 let encoded=body["actualNativeClarificationEncoded"].as_str()?;
 if body["actualNativeClarificationSha256"]!=hash(encoded){return None;}let proof:Value=serde_json::from_str(encoded).ok()?;
 if proof["schema"]!=CLARIFICATION||proof["actualOriginalSourcePacketLease"]!=lease||proof["actualOriginalNativeModelRevision"]!=s.model["revision"]||proof["actualOriginalUtteranceSource"]!=body["actualOriginalUtteranceSource"]||proof["actualFinalAnswerSha256"]!=body["actualPresentedAnswerSha256"]||
    proof["actualCompleteSemanticReadingsCompared"]!=true||proof["otherCandidateAdmittedAsOwnerIntent"]!=false||proof["actualOwnerCorrectionRequiredForDifferentMeaning"]!=true||proof["newCaptureOrExternalExecutionAuthorized"]!=false{return None;}
 let voice=proof["actualReviewedVoiceSourceRoot"].as_str()?;let source=proof["actualOriginalUtteranceSource"].as_str()?;
 if !voice.starts_with("reviewed-elysium-voice:")||!super::super::meaning_context::contextual_owner_source(s,source)||body["actualSourceRoots"]!=json!([voice,source])||
    !hex(&proof["actualAcceptedCandidateSha256"])||!hex(&proof["actualOtherConditionalCandidateSha256"])||!hex(&proof["actualOriginalPcmSha256"]){return None;}
 Some(proof)
}
struct Selection {display:String,proof:Value,prior_text:String,reconstructed:String,selected:&'static str,fragment_span:[usize;2],signature:Value,prior_pin:String,prior_expression:String}
fn select(s:&Interaction,graph:&MeaningGraph,immediate:bool,only_display:Option<&str>)->Option<Selection>{
 let owner=s.text.trim();if owner.is_empty()||owner.len()>128{return None;}
 let start=s.text.len().checked_sub(s.text.trim_start().len())?;let end=start.checked_add(owner.len())?;
 let owner_sha=hash(owner);
 let latest=if immediate{s.discourse["sourceNativeSemanticMeaningContext"]["lastOriginalOwnerSource"].as_str()}else{None};
 let mut candidates=Vec::new();
 for(root,sha,kind,text,facts)in s.evidence.original_elysium_presence_sources(){
  if only_display.is_some_and(|v|v!=root){continue;}let Some(proof)=display(s,root,sha,kind,text,facts)else{continue;};
  let Some(prior)=proof["actualOriginalUtteranceSource"].as_str()else{continue;};
  if prior==s.source||immediate&&latest!=Some(prior){continue;}
  let accepted=proof["actualAcceptedDifferenceSha256"]==owner_sha;let other=proof["actualOtherDifferenceSha256"]==owner_sha;
  if accepted==other{continue;}
  let Some((voice,prior_text,refs))=super::source_native_acoustic_contrast::reviewed_voice(s,prior,proof["actualOriginalPcmSha256"].as_str()?,proof["actualAcceptedCandidateSha256"].as_str()?)else{continue;};
  if proof["actualReviewedVoiceSourceRoot"]!=voice||proof["actualExactReviewedVoiceSourceFactReferences"]!=json!(refs)||proof["actualOriginalAcceptedUtteranceByteLength"]!=prior_text.len(){continue;}
  let Some((a,b))=span(&proof["actualAcceptedDifferenceSpan"])else{continue;};let Some(previous)=prior_text.get(a..b)else{continue;};
  if proof["actualAcceptedDifferenceSha256"]!=hash(previous){continue;}
  let reconstructed=format!("{}{}{}",prior_text.get(..a)?,owner,prior_text.get(b..)?);
  let expected=if accepted{&proof["actualAcceptedCandidateSha256"]}else{&proof["actualOtherConditionalCandidateSha256"]};
  if expected!=&json!(hash(&reconstructed)){continue;}
  let signature=if accepted{proof["actualAcceptedMeaningSignature"].clone()}else{proof["actualOtherConditionalMeaningSignature"].clone()};
  let eligible=graph.alternatives.iter().filter(|alt|alt.admission==semantic::meaning_graph::Admission::IndependentlyAdmitted&&graph.sources.get(&alt.original_source_pin).is_some_and(|p|p.modality==Modality::OwnerUtterance&&p.root==prior&&p.sha256.as_deref()==proof["actualAcceptedCandidateSha256"].as_str()&&p.original_byte_span==Some([0,prior_text.len()as u64]))).filter(|alt|{let Some((force,atoms))=graph.exact_native_query(&alt.expression)else{return false;};let(act,explain)=match force{SpeechForce::Question=>("query",false),SpeechForce::Explain=>("query",true),SpeechForce::Count=>("count-query",false),SpeechForce::Alternative=>("alternative-query",false),_=>return false};super::super::live_acoustic_context::final_signature(&json!({"act":act,"atoms":atoms,"explain":explain})).as_ref()==Some(&proof["actualAcceptedMeaningSignature"])}).map(|alt|(alt.original_source_pin.clone(),alt.expression.clone())).collect::<BTreeSet<_>>();
  let Some((prior_pin,prior_expression))=eligible.iter().next().filter(|_|eligible.len()==1)else{continue;};
  candidates.push(Selection{display:root.into(),proof,prior_text,reconstructed,selected:if accepted{"accepted"}else{"different-owner-selected"},fragment_span:[start,end],signature,prior_pin:prior_pin.clone(),prior_expression:prior_expression.clone()});
 }
 if candidates.len()==1{candidates.pop()}else{None}
}

fn binding(s:&Interaction,selection:&Selection)->Value{
 json!([s.source,hash(&s.text),s.source_text_origin_offset,s.input_bindings,s.knowledge.revision,s.time,s.model["revision"],s.evidence.source_packet_lease(),selection.display,selection.prior_expression,hash(&selection.reconstructed),selection.signature])
}
fn cursor_seal(body:Value)->Value{json!({"digest":hash(&body.to_string()),"body":body})}
fn replay_request(s:&Interaction,selection:&Selection,grant:&Value,checkpoint:Option<&Value>)->Value{
 let language=selection.proof["actualOriginalLanguageInput"].as_str().filter(|v|matches!(*v,"auto"|"en"|"fr"|"de"|"ja")).unwrap_or("auto");
 let mut request=json!({"model":s.model,"text":selection.reconstructed,"language":language,"grant":grant,"compoundComprehension":false});
 if let Some(cp)=checkpoint.filter(|v|v.is_object()){request["checkpoint"]=cp.clone();}
 request
}
fn replay_meaning(parsed:&Value,selection:&Selection)->Option<Value>{
 let rows=parsed["interpretations"].as_array()?;
 if parsed["completeSearch"]!=true||parsed["state"]!="understood"||rows.len()!=1{return None;}
 let row=&rows[0];let m=&row["meaning"];
 if row["surfaceReplayed"]!=true||!compound::is_read_only(m)||!matches!(m["act"].as_str(),Some("query"|"count-query"|"alternative-query"))||
    super::super::live_acoustic_context::final_signature(m).as_ref()!=Some(&selection.signature){return None;}
 // Synthetic reconstructed source offsets are not current-source proof.
 // Do not admit source-scoped frames or an incomplete operator binding.
 let atoms=decode::<Vec<Atom>>(&m["atoms"],"owner-selected acoustic original query").ok()?;
 if atoms.is_empty()||atoms.iter().any(|a|a.predicate=="source_scoped_predication"||a.validate(false).is_err()){return None;}
 Some(m.clone())
}
fn unresolved(s:&mut Interaction,selection:&Selection,reason:&str,work:u64){
 s.discourse.as_object_mut().map(|d|d.remove(CURSOR));
 s.language=selection.proof["actualClarificationLanguage"].as_str().unwrap_or(&s.language).to_owned();
 let response=match s.language.as_str(){
  "fr"=>"Je comprends quelle lecture vous avez choisie, mais je ne peux pas rétablir le sens complet avec certitude. Pourriez-vous répéter la question entière ?",
  "de"=>"Ich verstehe, welche Lesart Sie gewählt haben, kann aber die vollständige Bedeutung nicht sicher wiederherstellen. Könnten Sie die ganze Frage wiederholen?",
  "ja"=>"どちらの読み方を選んだかは分かりましたが、質問全体の意味を確実に復元できません。質問をもう一度お願いします。",
  _=>"I understand which reading you selected, but I cannot reliably recover the complete question. Could you repeat the whole question?"
 };
 s.meaning=json!({"act":"source-context-template-review","actualOriginalDisplayedAcousticClarificationSource":selection.display,"actualCurrentOwnerSource":s.source,"actualOwnerSelectedFragmentIdentified":true,"actualCompleteComposedMeaningEstablished":false,"actualOriginalScopeUnresolved":reason,"externalEffectsAuthorized":false});
 s.answers=json!({"status":"source-contextual-role-understood-scope-unresolved","actualOwnerSelectedFragmentIdentified":true,"actualCompleteQuestionMeaningEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"closureComplete":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":response,"basis":"native-displayed-acoustic-correction-unresolved"}));
 s.pending=None;s.blocker=Value::Null;s.phase="done".into();
 experience(s,"language.native-displayed-acoustic-meaning-selection",work,Some(false),Value::Null);
}
/// The exact prior display plus a new full fragment identifies a specific
/// original clarification choice. Before evaluating anything, independently
/// replay the resulting complete native read-only meaning.
pub(super) fn begin(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if super::super::meaning_context::ephemeral_elysium_context(s).is_none()||!s.meaning.is_null()||s.pending.is_some()||c.load(Ordering::Acquire){return Ok(false);}
 let Some(g)=super::super::meaning_context::retained(s)?else{return Ok(false);};
 let Some(selection)=select(s,&g,true,None)else{return Ok(false);};
 let identity=binding(s,&selection);let old=&s.discourse[CURSOR];
 let checkpoint=if old["body"]["binding"]==identity&&old["digest"]==hash(&old["body"].to_string()){old["body"].get("checkpoint")}else{None};
 let request=replay_request(s,&selection,grant,checkpoint);
 let parsed=language::parse(&request,c)?;let used=parsed["progress"]["grantWork"].as_u64().unwrap_or(0);
 if used>grant["work"].as_u64().unwrap_or(0){return Err("E_RESOURCE: native acoustic correction replay grant".into());}
 if parsed["state"]=="suspended"{
  let cp=&parsed["checkpoint"];let extent=crate::cognition::engineering::resident_bytes(cp)?.saturating_mul(2);
  if cp.is_object()&&extent<=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12{
   s.discourse[CURSOR]=cursor_seal(json!({"binding":identity,"checkpoint":cp,"actualOriginalSourcePacketLease":s.evidence.source_packet_lease(),"actualCurrentOwnerSource":s.source,"externalEffectsAuthorized":false}));
   s.phase="parse-native".into();s.blocker=json!({"kind":"renewable-work-grant","actualNativeAcousticCorrectionReplayRetained":true});
   experience(s,"language.native-displayed-acoustic-meaning-selection",used,None,Value::Null);return Ok(true);
  }
  unresolved(s,&selection,"exact corrected native replay cursor exceeds current source grant",used);return Ok(true);
 }
 let Some(mut meaning)=replay_meaning(&parsed,&selection)else{unresolved(s,&selection,"no independently replayed complete matching read-only meaning",used);return Ok(true);};
 s.discourse.as_object_mut().map(|d|d.remove(CURSOR));
 let current_source=s.source.clone();let prior_source=selection.proof["actualOriginalUtteranceSource"].clone();
 let language=selection.proof["actualClarificationLanguage"].as_str().unwrap_or(&s.language).to_owned();
 let corrected=json!({"schema":CORRECTION,"actualCurrentOwnerSource":current_source,"actualCurrentOwnerBytesSha256":hash(&s.text),
  "actualCurrentSelectedFragmentAbsoluteByteSpan":[s.source_text_origin_offset.saturating_add(selection.fragment_span[0]as u64),s.source_text_origin_offset.saturating_add(selection.fragment_span[1]as u64)],
  "actualCurrentSelectedFragmentSha256":hash(s.text.trim()),"actualOriginalQuestionSource":prior_source,"actualOriginalAcceptedQuestionSha256":hash(&selection.prior_text),
  "actualOriginalDisplayedClarificationSource":selection.display,"actualOriginalReviewedVoiceRoot":selection.proof["actualReviewedVoiceSourceRoot"],
  "actualOriginalNativeModelRevision":s.model["revision"],"actualOriginalSourcePacketLease":s.evidence.source_packet_lease(),
  "actualOriginalSelectedLexicalReading":selection.selected,"actualPriorOriginalMeaningSourcePin":selection.prior_pin,"actualPriorOriginalMeaningExpression":selection.prior_expression,
  "actualComposedQuestionSha256":hash(&selection.reconstructed),"actualIndependentlyReplayedNativeMeaningSignature":selection.signature,
  "actualNativeParserReceiptSha256":hash(&parsed.to_string()),"actualIndependentComposedSurfaceReplayed":true,
  "actualComposedQuestionNotLiteralCurrentUtterance":true,"actualOriginalPriorOwnerMeaningChangedOnlyThroughExplicitCurrentFragment":true,"newCaptureOrExternalExecutionAuthorized":false});
 let mut receipt=corrected;receipt["digest"]=json!(hash(&receipt.to_string()));
 meaning["utteranceSource"]=json!(s.source);meaning["actualNativeAcousticCorrection"]=receipt.clone();
 meaning["actualCompleteCurrentSourceFragmentAndInheritedMeaningQualified"]=json!(true);
 meaning["clarifiedBy"]=json!({"kind":"exact-displayed-native-acoustic-question-choice","source":s.source,
  "referenceSources":[selection.proof["actualOriginalUtteranceSource"],selection.proof["actualReviewedVoiceSourceRoot"],selection.display],"actualPriorQuestionPreserved":true});
 s.meaning=meaning;s.interpretations=json!([{"meaning":s.meaning,"actualIndependentComposedNativeReadOnlyReplay":true,"surfaceReplayed":false,"actualOriginalOwnerFragmentAndPriorSourceTogether":true}]);s.language=language;s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;
 experience(s,"language.native-displayed-acoustic-meaning-selection",used,None,Value::Null);
 Ok(true)
}
/// Revalidate the actual source selection and dependency graph on resumed
/// ordinary reasoning; the retained native proof cannot substitute another
/// source or change current atom meaning under the same receipt.
pub(super) fn validated(s:&Interaction,g:&MeaningGraph)->Result<Option<(String,Vec<SourcePin>)>,String>{
 let proof=&s.meaning["actualNativeAcousticCorrection"];if proof["schema"]!=CORRECTION{return Ok(None);}
 let mut body=proof.clone();let Some(object)=body.as_object_mut()else{return Err("E_INTEGRITY: native acoustic correction receipt".into());};object.remove("digest");
 if proof["digest"]!=hash(&body.to_string())||proof["actualCurrentOwnerSource"]!=s.source||proof["actualCurrentOwnerBytesSha256"]!=hash(&s.text)||
    proof["actualOriginalSourcePacketLease"].as_str()!=super::super::meaning_context::ephemeral_elysium_context(s)||proof["actualOriginalNativeModelRevision"]!=s.model["revision"]||proof["newCaptureOrExternalExecutionAuthorized"]!=false||
    proof["actualIndependentComposedSurfaceReplayed"]!=true{return Err("E_SCOPE: native displayed acoustic correction no longer current".into());}
 let display=proof["actualOriginalDisplayedClarificationSource"].as_str().ok_or("E_SCOPE: original acoustic display missing")?;
 let selection=select(s,g,false,Some(display)).ok_or("E_SCOPE: exact source selection or previous question withdrawn")?;
 if proof["actualOriginalQuestionSource"]!=selection.proof["actualOriginalUtteranceSource"]||proof["actualOriginalAcceptedQuestionSha256"]!=hash(&selection.prior_text)||proof["actualComposedQuestionSha256"]!=hash(&selection.reconstructed)||proof["actualOriginalSelectedLexicalReading"]!=selection.selected||
    proof["actualPriorOriginalMeaningSourcePin"]!=selection.prior_pin||proof["actualPriorOriginalMeaningExpression"]!=selection.prior_expression||
    proof["actualIndependentlyReplayedNativeMeaningSignature"]!=selection.signature||proof["actualCurrentSelectedFragmentSha256"]!=hash(s.text.trim())||proof["actualCurrentSelectedFragmentAbsoluteByteSpan"]!=json!([s.source_text_origin_offset.saturating_add(selection.fragment_span[0]as u64),s.source_text_origin_offset.saturating_add(selection.fragment_span[1]as u64)])||proof["actualOriginalReviewedVoiceRoot"]!=selection.proof["actualReviewedVoiceSourceRoot"]||super::super::live_acoustic_context::final_signature(&s.meaning).as_ref()!=Some(&selection.signature){
  return Err("E_INTEGRITY: selected acoustic composed query meaning changed".into());
 }
 let original=g.sources.get(&selection.prior_pin).ok_or("E_SOURCE: original accepted acoustic question pin")?.clone();
 let mut pins=vec![original];
 for (root,modality) in [(selection.proof["actualReviewedVoiceSourceRoot"].as_str().ok_or("E_SOURCE: original reviewed voice root")?,Modality::Audio),(display,Modality::Screen)]{
  let sha=root.rsplit_once(':').map(|v|v.1).filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("E_SOURCE: source receipt identity")?;
  pins.push(SourcePin{root:root.into(),modality,sha256:Some(sha.into()),sha256_kind:Some("exact-reviewed-source-receipt".into()),scope_digest:None,original_byte_span:None,original_time_interval_us:None,model_revision:None,receipt_digest:Some(sha.into())});
 }
 Ok(Some((selection.prior_expression,pins)))
}
