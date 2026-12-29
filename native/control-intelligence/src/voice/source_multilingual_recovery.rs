//! Conditional selected-language recovery of the original accepted PCM.
//! No new microphone window, installed-only model, automatic recognition
//! promotion or cross-language score comparison. Only the exact signed
//! models already selected when this source opened may review it.
use super::{scorer,source_profile::Profile,temporal_admission::{self,Registry}};
use serde_json::{json,Value};
use std::sync::atomic::{AtomicBool,Ordering};
struct Selected{language:String,acceptance:String,artifact:String}
pub(super) struct OriginalLanguageRecovery{generation:u64,primary:String,profile:Profile,selected:Vec<Selected>,pcm:Vec<Vec<i16>>,frames:u64,valid:bool}
impl Drop for OriginalLanguageRecovery{fn drop(&mut self){for block in &mut self.pcm{block.fill(0);}}}
impl OriginalLanguageRecovery{
 pub(super) fn open(registry:&mut Registry,primary:&str,profile:Profile)->Result<Option<Self>,String>{
  let original=registry.selected_language_bindings()?;let generation=registry.binding_generation();let mut selected=Vec::new();
  for v in original["bindings"].as_array().into_iter().flatten(){let(Some(language),Some(acceptance),Some(artifact))=(v["language"].as_str(),v["acceptanceId"].as_str(),v["artifactSha256"].as_str())else{continue;};
   if language!=primary&&v["audioProfile"]==profile.id()&&v["generation"]==generation{selected.push(Selected{language:language.into(),acceptance:acceptance.into(),artifact:artifact.into()});}
  }
  Ok((!selected.is_empty()).then_some(Self{generation,primary:primary.into(),profile,selected,pcm:Vec::new(),frames:0,valid:true}))
 }
 pub(super) fn push(&mut self,first:u64,pcm:&[i16]){
  if !self.valid||pcm.is_empty(){return;}let channels=self.profile.channels()as usize;let frames=(pcm.len()/channels)as u64;
  let mut block=Vec::new();if first!=self.frames||pcm.len()%channels!=0||self.frames.checked_add(frames).is_none_or(|v|v>self.profile.max_source_frames())||self.pcm.try_reserve(1).is_err()||block.try_reserve_exact(pcm.len()).is_err(){self.valid=false;for block in &mut self.pcm{block.fill(0);}self.pcm.clear();return;}
  // Segments retain their own allocation: enlarging the inventory never
  // reallocates or duplicates its original PCM buffers.
  block.extend_from_slice(pcm);self.pcm.push(block);self.frames+=frames;
 }
 pub(super) fn finish(self,source:&Value,stopped:&AtomicBool)->Result<Value,String>{
  if !self.valid||self.frames==0||self.generation!=temporal_admission::with_host_registry(|r|Ok(r.binding_generation()))?||source["actualOriginalAcceptedPcmSourceFrames"]!=self.frames{return Ok(Value::Null);}
  // Recheck the exact original primary PCM digest while retaining no extra
  // serialized PCM copy, then use the same source clock for every candidate.
  use sha2::{Sha256,Digest};let mut h=Sha256::new();for block in &self.pcm{for sample in block{h.update(sample.to_le_bytes());}}let pin=format!("{:x}",h.finalize());
  if source["actualOriginalAcceptedPcmSha256"]!=pin{return Ok(Value::Null);}
  let mut candidates=Vec::new();let mut abstained=Vec::new();let mut unavailable=Vec::new();let channels=self.profile.channels()as usize;
  for selected in &self.selected{
   if stopped.load(Ordering::Acquire){return Err("E_CANCELLED: alternate language source retired".into());}
   let mut session=match temporal_admission::with_host_registry(|r|{if r.binding_generation()!=self.generation{return Err("E_ACCEPTANCE_STALE: original language set changed".into());}r.start(&selected.language,self.profile.id())}){Ok(s)=>s,Err(_)=>{unavailable.push(selected.language.clone());continue;}};
   if session.acceptance_id()!=selected.acceptance||session.artifact_sha256()!=selected.artifact{session.cancel();return Ok(Value::Null);}
   let mut first=0u64;let mut failed=false;for pcm in &self.pcm{
    // Release the trusted registry between actual input chunks so revocation
    // and cancellation can take effect while other models examine this audio.
    if temporal_admission::with_host_registry(|r|session.push_interruptible(r,first,pcm,stopped)).is_err(){failed=true;break;}first+=(pcm.len()/channels)as u64;
   }
   if failed||session.source_frames()!=self.frames||session.original_prefix_sha256()!=pin{session.cancel();unavailable.push(selected.language.clone());continue;}
   match temporal_admission::with_host_registry(|r|session.finish_interruptible(r,false,stopped)){
    Ok(Some(result))=>{let text=match temporal_admission::with_host_registry(|r|Ok(result.authorize_use(r)?.to_owned())){Ok(text)=>text,Err(_)=>{unavailable.push(selected.language.clone());continue;}};
     if text.len()>16384||text.contains('\0'){unavailable.push(selected.language.clone());continue;}
     // Accepted by this independently selected model's own gate is not a
     // calibrated language comparison or an authorized transcript dispatch.
     candidates.push(json!({"actualAlternateSelectedLanguage":selected.language,"actualAlternateAcceptanceId":result.acceptance_id(),"actualAlternateArtifactSha256":result.artifact_sha256(),"actualConditionalCandidateText":text,"actualConditionalCandidateSha256":scorer::sha256(text.as_bytes()),"actualIndependentModelGateProducedCandidate":true,"speechRecognitionAcquired":false,"ownerIntentEstablished":false,"automaticDialogueDispatchAuthorized":false}));}
    Ok(None)=>abstained.push(selected.language.clone()),Err(_)=>unavailable.push(selected.language.clone()),
   }
  }
  if stopped.load(Ordering::Acquire)||temporal_admission::with_host_registry(|r|Ok(r.binding_generation()))?!=self.generation{return Err("E_CANCELLED: alternate language source retired".into());}
  Ok(json!({"schema":"asterion.control.native-original-selected-language-recovery/1","actualPrimaryLanguage":self.primary,"actualOriginalPrimaryAcceptedAcousticSource":source,"actualOriginalAcceptedPcmSha256":pin,"actualOriginalAcceptedPcmSourceFrames":self.frames,"actualSelectedBindingGeneration":self.generation,"actualOriginalEquivalentAudioProfile":self.profile.id(),"actualConditionalLanguageCandidates":candidates,"actualSelectedLanguagesAbstained":abstained,"actualSelectedLanguagesUnavailable":unavailable,"differentLanguageScoresNotCalibrated":true,"ownerMustConfirmCandidateText":true,"automaticDialogueDispatchAuthorized":false,"newCaptureOrExecutionAuthorized":false,"rawAudioRetained":false}))
 }
}
