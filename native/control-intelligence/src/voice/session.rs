//! Transient native audio sessions with cancellation published before acquiring
//! a worker lock. A retired handle is never reopened or silently restarted.
use super::{input::{InputBatch, InputConfig, PcmStream, EndpointEvent}, pronunciation, synthesis, recognition::{SpectralConfig,SpectralFrontend}};
use super::resample::{RationalResampler,ResampleConfig};
use super::wav_stream::{Pcm16Format,WavPcm16Writer};
use super::scorer::{self, Scorer, Binding};
use super::temporal_admission::{self,AcceptedSession,AcceptedRecognition};
use super::source_profile::{Profile,Clock};
use serde_json::{json, Value};
use std::{collections::BTreeMap, sync::{Arc, Mutex, OnceLock, atomic::{AtomicBool, AtomicU64, Ordering}}, time::Instant};

const MAX_SESSIONS: usize = 32;
const MAX_READ_SAMPLES: usize = 8192;
static NEXT_ID: AtomicU64 = AtomicU64::new(1);
static SESSIONS: OnceLock<Mutex<BTreeMap<u64, Arc<Slot>>>> = OnceLock::new();
// One-shot ephemeral acoustic pacing handoff, scoped to a single explicit
// continuous foreground engine and exact accepted registry generation.
// This is not a recognition or speaker-identification memory.
#[derive(Clone,PartialEq,Eq)]
struct PacingScope{key:String,generation:u64,acceptance:String,artifact:String,language:String,profile:String}
struct PacingCarry{scope:PacingScope,epoch:u64,gaps:Vec<u64>,created:Instant}
static PACING:OnceLock<Mutex<BTreeMap<String,PacingCarry>>>=OnceLock::new();
fn pacing()->&'static Mutex<BTreeMap<String,PacingCarry>>{PACING.get_or_init(Default::default)}
fn take_pacing(scope:&PacingScope,prior:Option<u64>)->Vec<u64>{
 let Ok(mut carries)=pacing().lock()else{return vec![];};carries.retain(|_,v|v.created.elapsed().as_secs()<600);
 carries.remove(&scope.key).filter(|v|v.scope==*scope&&Some(v.epoch)==prior).map(|v|v.gaps).unwrap_or_default()
}
fn retain_pacing(scope:&PacingScope,epoch:u64,gaps:Vec<u64>)->bool{
 if gaps.is_empty(){return false;}let Ok(mut carries)=pacing().lock()else{return false;};carries.retain(|_,v|v.created.elapsed().as_secs()<600);
 if carries.len()>=MAX_SESSIONS&&!carries.contains_key(&scope.key){if let Some(key)=carries.iter().min_by_key(|(_,v)|v.created).map(|(k,_)|k.clone()){carries.remove(&key);}}
 carries.insert(scope.key.clone(),PacingCarry{scope:scope.clone(),epoch,gaps,created:Instant::now()});true
}
fn retire_pacing(scope:&PacingScope,epoch:u64){if let Ok(mut carries)=pacing().lock(){if carries.get(&scope.key).is_some_and(|v|v.scope==*scope&&v.epoch==epoch){carries.remove(&scope.key);}}}
struct Slot { epoch: u64, stopped: AtomicBool, state: Mutex<State> }
struct State {
    input: PcmStream,
    spectral: Option<SpectralFrontend>,
    scorer: Option<Scorer>,
    accepted: Option<AcceptedSession>,
    accepted_binding: Option<(String,String,Profile)>,
    alternate_language_source:Option<super::source_multilingual_recovery::OriginalLanguageRecovery>,
    final_language_alternatives:Value,
    accepted_clock: Option<Clock>,
    pending_recognition: Option<AcceptedRecognition>,
    confirmed_recognition: Option<AcceptedRecognition>,
    first_partial_us: Option<u64>,
    prefix_observations: Vec<Value>,
    prefix_lexical_sources:BTreeMap<String,super::source_live_lexical_lattice::Snapshot>,
    prefix_last_source_frames: u64,
    live_prefix_semantics: BTreeMap<String,Value>,
    confirmed_revision_sha256: Option<String>,
    final_source_identity: Value,
    final_lexical_source:Option<super::source_live_lexical_lattice::Snapshot>,
    final_context_semantics:Option<(String,Value)>,
    turn_timing:super::source_turn_timing::TurnTiming,
    pacing_scope:Option<PacingScope>,
    final_turn_timing:Value,
    acoustic_structure:Option<super::source_acoustic_structure::SourceStructure>,
    final_acoustic_structure:Value,
    source_rate: u32,
    source_channels: u16,
    resampler: Option<RationalResampler>,
    synth: Option<synthesis::SessionSynthesis>,
    output_format: &'static str,
    wav: Option<WavPcm16Writer>,
    wav_header_pending: bool,
    wav_bytes: u64,
    wav_complete: bool,
    phase: &'static str,
    language: String,
    created: Instant,
    first_input_us: Option<u64>,
    synthesis_started: Option<Instant>,
    first_audio_us: Option<u64>,
    generated_samples: u64,
    stop_reason: Option<String>,
}
fn registry() -> &'static Mutex<BTreeMap<u64, Arc<Slot>>> { SESSIONS.get_or_init(Default::default) }
fn u64_field(q:&Value,key:&str)->Result<u64,String>{q[key].as_u64().ok_or_else(||format!("E_TYPE: {key} must be an unsigned integer"))}
fn bounded(q:&Value,key:&str,default:u64,min:u64,max:u64)->Result<u64,String>{
    let n=if q.get(key).is_some(){u64_field(q,key)?}else{default};
    if n<min||n>max {Err(format!("E_RESOURCE: {key} outside admitted range {min}..={max}"))}else{Ok(n)}
}
fn language(q:&Value)->Result<String,String>{
    match q["language"].as_str().unwrap_or("und") {
        "en"|"en-US"|"en-GB"=>Ok("en".into()), "fr"|"fr-FR"=>Ok("fr".into()),
        "de"|"de-DE"=>Ok("de".into()), "ja"|"ja-JP"=>Ok("ja".into()), "und"=>Ok("und".into()),
        _=>Err("E_UNSUPPORTED: explicit native acoustic language required; no automatic detection is acquired".into())
    }
}
fn lookup(q:&Value)->Result<(u64,Arc<Slot>),String>{
    let handle=u64_field(q,"handle")?;
    let slot=registry().lock().map_err(|_|"E_INTERNAL: voice registry")?.get(&handle).cloned().ok_or("E_STALE: native voice session is closed or unknown")?;
    if u64_field(q,"epoch")?!=slot.epoch {return Err("E_STALE: native voice epoch does not match".into());}
    Ok((handle,slot))
}
fn check(slot:&Slot)->Result<(),String>{
    if slot.stopped.load(Ordering::Acquire){Err("E_CANCELLED: native voice session has been retired".into())}else{Ok(())}
}
/// Reopen only an actual retained nonfinal observation from the live accepted
/// microphone. The state lock never covers language computation. A newer
/// observation with changed completed lexical alternatives invalidates the
/// previous semantic preview; ongoing PCM alone is not a new text reading.
#[cfg(feature="full-runtime")]
pub fn live_prefix_source(q:&Value)->Result<(Value,String),String>{
    let(_,slot)=lookup(q)?;check(&slot)?;
    let s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;check(&slot)?;
    if s.phase!="input_ready"{return Err("E_STALE: acoustic prefix is no longer live".into());}
    let accepted=s.accepted.as_ref().ok_or("E_ACCEPTANCE_STALE: no live accepted acoustic input")?;
    temporal_admission::with_host_registry(|registry|accepted.check_live_prefix(registry,&slot.stopped))?;
    let source=&q["conditionalPrefixObservation"];
    let retained=s.prefix_observations.iter().find(|row|*row==source).ok_or("E_STALE: original native prefix observation changed or retired")?;
    let latest=s.prefix_observations.last().ok_or("E_STALE: no live native prefix")?;
    let signature=|v:&Value|v["actualRetainedBeamAlternatives"].as_array().into_iter().flatten().map(|a|(a["conditionalCompletedLexicalPrefixText"].as_str().unwrap_or("").to_owned(),a["actualNativeClosedSourcePhoneTokenSequenceSha256"].as_str().unwrap_or("").to_owned())).collect::<std::collections::BTreeSet<_>>();
    if signature(retained)!=signature(latest)||retained["actualNativeSessionEpoch"].as_u64()!=Some(slot.epoch)||retained["actualSpeechAcceptanceId"].as_str()!=Some(accepted.acceptance_id())||retained["actualAcceptedModelArtifactSha256"].as_str()!=Some(accepted.artifact_sha256())||retained["actualOriginalAcceptedPcmSourceFrames"].as_u64().is_none_or(|frames|frames>accepted.source_frames())||retained["finalSegment"]!=false||retained["speechRecognitionAcquired"]!=false{
        return Err("E_STALE: original acoustic prefix reading no longer current".into());
    }
    Ok((retained.clone(),s.language.clone()))
}
#[cfg(feature="full-runtime")]
pub fn live_lexical_source(q:&Value)->Result<Option<super::source_live_lexical_lattice::Snapshot>,String>{
 let(source,_)=live_prefix_source(q)?;let(_,slot)=lookup(q)?;check(&slot)?;
 let state=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;check(&slot)?;
 if state.phase!="input_ready"||!state.prefix_observations.contains(&source){return Err("E_STALE: original source lexical snapshot retired".into());}
 Ok(state.prefix_lexical_sources.get(&scorer::sha256(source.to_string().as_bytes())).filter(|v|v.matches_observation(&source)).cloned())
}
#[cfg(feature="full-runtime")]
pub fn retain_live_prefix_meaning(q:&Value,meaning:&Value)->Result<(),String>{
    let (source,_)=live_prefix_source(q)?;let(_,slot)=lookup(q)?;check(&slot)?;
    let mut s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;check(&slot)?;
    if s.phase!="input_ready"||!s.prefix_observations.contains(&source){return Err("E_STALE: acoustic interpretation retired during publication".into());}
    let key=scorer::sha256(source.to_string().as_bytes());
    if meaning["actualOriginalNativePrefixObservationSha256"]!=key||meaning["recognitionAcquired"]!=false||meaning["canonicalWrite"]!=false{return Err("E_VOICE_PREFIX: invalid conditional meaning identity".into());}
    // One compact, actual current semantic result per retained source prefix.
    // Never store its source audio, language model, chart or Work cursor.
    let mut observation=json!({"actualPrefixObservationSha256":key,"actualOriginalAcceptedPcmPrefixSha256":source["actualOriginalAcceptedPcmPrefixSha256"],"actualNativeLanguageModelRevision":meaning["actualNativeLanguageModelRevision"],"actualNativeLanguageModelSha256":meaning["actualNativeLanguageModelSha256"],"actualSourceLanguage":meaning["actualLanguage"],"actualNativeGrammarInputLanguage":meaning["actualNativeGrammarInputLanguage"],"actualSourceFrames":meaning["actualOriginalAcceptedPcmSourceFrames"],"actualCompleteSearch":meaning["allRetainedAlternativeSearchesComplete"],"actualConditionalSharedMeanings":meaning["conditionalMeaningsSharedByEveryAcousticAlternative"],"actualConditionalSharedAtoms":meaning["conditionalAtomsSharedByEveryNativeReadingOfEveryAlternative"]});
    s.turn_timing.semantic_prefix(&source,meaning);
    // Per-surface complete independent grammar work is reusable after final
    // microphone closure if the exact confirmed lease/source and model match.
    // Keep no candidate text, acoustic paths, context cursor or partial search.
    let mut readings=Vec::new();let mut candidate_bytes=0usize;let grant=q["grant"]["memoryBytes"].as_u64().unwrap_or(0);
    for row in meaning["actualNativeConditionalReadings"].as_array().into_iter().flatten(){
      if row["completeNativeSearch"]!=true||!matches!(row["nativeParseState"].as_str(),Some("understood"|"ambiguous")){continue;}
      let Some(text)=row["exactClosedLexicalCandidate"].as_str().filter(|v|!v.trim().is_empty())else{continue;};let candidate=scorer::sha256(text.as_bytes());
      if row["candidateSha256"]!=candidate{continue;}
      let mut exact=Vec::new();let mut valid=true;
      for r in row["exactNativeMeaningCandidates"].as_array().into_iter().flatten(){let m=&r["nativeMeaning"];if r["nativeExactSurfaceReplay"]!=true||r["meaningSha256"]!=scorer::sha256(m.to_string().as_bytes())||!m["act"].is_string(){valid=false;break;}exact.push(json!({"actualNativeMeaningSha256":r["meaningSha256"],"actualNativeGrammarRevision":r["nativeGrammarRevision"],"actualNativeMeaning":m}));}
      if !valid||exact.is_empty(){continue;}
      let v=json!({"actualExactClosedCandidateSha256":candidate,"actualOriginalBeamAlternativeIndices":row["actualOriginalBeamAlternativeIndices"],"actualNativeParseState":row["nativeParseState"],"actualCompleteExactIndependentGrammarReadings":exact});let bytes=v.to_string().len();if (candidate_bytes.saturating_add(bytes)as u64)>grant/256{continue;}candidate_bytes=candidate_bytes.saturating_add(bytes);readings.push(v);
    }
    let base_size=observation.to_string().len() as u64;
    if base_size<=grant/128{
      let limit=grant/64;let mut existing=s.live_prefix_semantics.iter().filter(|(k,_)|*k!=&key).map(|(_,v)|v.to_string().len() as u64).sum::<u64>();
      // Prefer preserving every original shared comparison over bulky older
      // exact candidate caches. Their grammar work can be reacquired if needed.
      if existing.saturating_add(base_size)>limit{
        let old_keys=s.prefix_observations.iter().map(|o|scorer::sha256(o.to_string().as_bytes())).filter(|k|k!=&key).collect::<Vec<_>>();
        for old in old_keys{if existing.saturating_add(base_size)<=limit{break;}if let Some(row)=s.live_prefix_semantics.get_mut(&old){let before=row.to_string().len()as u64;if let Some(obj)=row.as_object_mut(){obj.remove("actualExactConditionalCandidateGrammarReadings");}existing=existing.saturating_sub(before.saturating_sub(row.to_string().len()as u64));}}
      }
      if existing.saturating_add(base_size)<=limit{
        if !readings.is_empty(){observation["actualExactConditionalCandidateGrammarReadings"]=json!(readings);let size=observation.to_string().len()as u64;if size>grant/128||existing.saturating_add(size)>limit{if let Some(obj)=observation.as_object_mut(){obj.remove("actualExactConditionalCandidateGrammarReadings");}}}
        s.live_prefix_semantics.insert(key,observation);
      }
    }
    Ok(())
}
/// Exact previously confirmed original acoustic source and native semantic
/// prefix observations. Only the authenticated current foreground caller can
/// consult it, never a stored interaction or reconstructed candidate.
#[cfg(feature="full-runtime")]
pub fn live_final_source(q:&Value,text:&str,pcm:&Value,recognition:&Value)->Result<Vec<Value>,String>{
    let(_,slot)=lookup(q)?;check(&slot)?;
    let s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;check(&slot)?;
    let confirmed=s.confirmed_recognition.as_ref().ok_or("E_ACCEPTANCE_STALE: no confirmed live recognition")?;
    let exact=temporal_admission::with_host_registry(|registry|Ok(confirmed.authorize_use(registry)?.to_owned()))?;
    let revision=&recognition["actualNativeAcousticPrefixRevision"];
    if exact!=text||s.phase!="input_finished"||s.final_source_identity!=revision["actualFinalSourceIdentity"]||
       s.confirmed_revision_sha256.as_deref()!=Some(scorer::sha256(revision.to_string().as_bytes()).as_str())||
       revision["actualFinalSourceIdentity"]["actualNativeSessionEpoch"].as_u64()!=Some(slot.epoch)||
       pcm["actualPcm16LittleEndianSha256"]!=s.final_source_identity["actualOriginalAcceptedPcmSha256"]||
       pcm["actualAcceptedPcmFrameCount"]!=s.final_source_identity["actualOriginalAcceptedPcmSourceFrames"]||
       pcm["actualSampleRateHz"].as_u64()!=Some(s.source_rate as u64)||pcm["actualInterleavedChannelCount"].as_u64()!=Some(s.source_channels as u64)||
       recognition["actualAcceptedModelBindingId"].as_str()!=Some(confirmed.acceptance_id())||recognition["actualAcceptedModelArtifactSha256"].as_str()!=Some(confirmed.artifact_sha256()){
        return Err("E_ACCEPTANCE_SCOPE: original accepted acoustic source or confirmed text differs".into());
    }
    Ok(s.live_prefix_semantics.values().cloned().collect())
}
/// Reopen alternate-language candidate text only from the actual current
/// confirmed acoustic slot. Raw original PCM was already released before
/// the first native dialogue request; this conditional inventory can never
/// survive the audio host's original source retirement.
#[cfg(feature="full-runtime")]
pub fn live_selected_language_alternatives(q:&Value,text:&str,pcm:&Value,recognition:&Value)->Result<Value,String>{
 live_final_source(q,text,pcm,recognition)?;let(_,slot)=lookup(q)?;let s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;check(&slot)?;let value=&s.final_language_alternatives;
 if value.is_null(){return Ok(Value::Null);}
 if value["actualOriginalPrimaryAcceptedAcousticSource"]!=s.final_source_identity||value["actualPrimaryAcceptedRecognitionConditionalReview"]["actualPrimaryModelAcceptancePreserved"]!=true||value["rawAudioRetained"]!=false{return Err("E_ACCEPTANCE_SCOPE: alternate conditional original source changed".into());}
 let current=temporal_admission::with_host_registry(|r|r.selected_language_bindings())?;if current["generation"]!=value["actualSelectedBindingGeneration"]{return Err("E_ACCEPTANCE_STALE: alternate selected input language set changed".into());}
 if !value["actualConditionalLanguageCandidates"].as_array().is_some_and(|rows|rows.iter().all(|c|current["bindings"].as_array().into_iter().flatten().any(|b|b["language"]==c["actualAlternateSelectedLanguage"]&&b["acceptanceId"]==c["actualAlternateAcceptanceId"]&&b["artifactSha256"]==c["actualAlternateArtifactSha256"]&&b["audioProfile"]==value["actualOriginalEquivalentAudioProfile"]))){return Err("E_ACCEPTANCE_STALE: alternate conditional selected binding changed".into());}
 Ok(value.clone())
}
/// Access to the final acoustic lattice and compact comparison is conditional on
/// reopening the actual still-confirmed microphone lease for every read/write.
#[cfg(feature="full-runtime")]
pub fn live_final_lexical(q:&Value,text:&str,pcm:&Value,recognition:&Value,key:&str,context:&str,work:u64,memory:u64)->Result<(Option<super::source_live_lexical_lattice::Snapshot>,Option<Value>),String>{
 live_final_source(q,text,pcm,recognition)?;let(_,slot)=lookup(q)?;let s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;check(&slot)?;
 if let Some((id,v))=&s.final_context_semantics{
  if id!=key{return Err("E_STALE: final acoustic context changed".into());}
  // A partial comparison is not a permanent completed cache entry. Only
  // reopen the original acoustic lattice for unexamined readings or a
  // genuinely larger resource grant within the identical semantic context.
  // Never mix a new knowledge/project scope with the frozen earlier proof.
  let can_advance=v["schema"]=="asterion.control.live-final-native-acoustic-meaning-comparison/2"&&
      v["actualComparisonContextDigest"]==context&&v["complete"]==false&&memory>=v["actualLargestAttemptedMemoryGrant"].as_u64().unwrap_or(0)&&
      (v["actualPendingUnexaminedCandidateCount"].as_u64().unwrap_or(0)>0||
       work>v["actualLargestAttemptedWorkGrant"].as_u64().unwrap_or(0)||memory>v["actualLargestAttemptedMemoryGrant"].as_u64().unwrap_or(0));
  return Ok((if can_advance{s.final_lexical_source.clone()}else{None},Some(v.clone())));
 }
 Ok((s.final_lexical_source.clone(),None))
}
#[cfg(feature="full-runtime")]
pub fn retain_final_context(q:&Value,text:&str,pcm:&Value,recognition:&Value,key:&str,value:&Value)->Result<(),String>{
 live_final_source(q,text,pcm,recognition)?;let(_,slot)=lookup(q)?;let mut s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;check(&slot)?;
 if s.final_context_semantics.as_ref().is_some_and(|(id,_)|id!=key){return Err("E_STALE: final acoustic context changed".into());}
 s.final_context_semantics=Some((key.into(),value.clone()));Ok(())
}
fn micros(start:Instant)->u64{u64::try_from(start.elapsed().as_micros()).unwrap_or(u64::MAX)}
fn summary(handle:u64,slot:&Slot,s:&State)->Value{
    let st=s.input.stats();
    json!({"handle":handle,"epoch":slot.epoch,"phase":s.phase,"language":s.language,
        "microphoneControlledByHost":true,"recognitionAcquired":false,"transcript":null,"confirmationPending":false,
        "scoringAvailable":s.scorer.is_some()||s.accepted.is_some(),"recognitionCandidate":s.scorer.as_ref().map(Scorer::receipt),
        "acceptedModel":s.accepted_binding.as_ref().map(|(id,artifact,profile)|json!({"acceptanceId":id,"artifactSha256":artifact,"audioProfile":profile.id()})),
        "acceptedAnalysisClock":s.accepted_clock,
        "acceptedInputProgress":s.accepted.as_ref().map(|a|json!({"sourceFrames":a.source_frames(),"analysisSamples":a.analysis_samples()})),
        "firstPartialMicros":s.first_partial_us,"finalSegment":false,
        "stopped":slot.stopped.load(Ordering::Acquire),"stopReason":s.stop_reason,
        "sourceSampleRate":s.source_rate,"sourceChannels":s.source_channels,
        "analysisSampleRate":if s.accepted_binding.is_some(){16000}else{s.input.config().sample_rate},
        "inputClock":if s.accepted_binding.is_some(){"original-per-channel-source-clock-passive-diagnostics"}else if s.resampler.is_some(){"resampled-mono-analysis-clock"}else{"original-per-channel-source-clock"},
        "resampling":s.resampler.as_ref().map(|r|{
            let t=r.stats();json!({"expectedSourceSample":t.expected_source_sample,"acceptedSourceSamples":t.accepted_source_samples,
                "missingSourceSamples":t.missing_source_samples,"emittedTargetSamples":t.emitted_target_samples,
                "omittedStartTargetSamples":t.omitted_start_target_samples,"omittedTailTargetSamples":t.omitted_tail_target_samples,
                "clippedOutputSamples":t.clipped_output_samples,"discardedCancelledOutputSamples":t.discarded_cancelled_output_samples,
                "peakPendingSourceSamples":t.peak_pending_source_samples,"finished":t.finished,"truncated":t.truncated,"cancelled":t.cancelled,
                "filterDelaySourceSamples":r.delay_source_samples(),"cutoffHz":r.cutoff_hz(),"zeroPadding":false})}),
        "input":{"expectedSourceSample":st.expected_source_sample,"acceptedSourceSamples":st.accepted_source_samples,
            "missingSourceSamples":st.missing_source_samples,"emittedFrames":st.emitted_frames,
            "discardedSamples":st.discarded_samples,"activitySegments":st.activity_segments,
            "finished":st.finished,"cancelled":st.cancelled},
        "generation":{"generatedSamples":s.generated_samples,"firstAudioMicros":s.first_audio_us,
            "firstInputMicros":s.first_input_us,"synthesisIntelligibilityVerified":false,
            "outputFormat":s.output_format,"wavBytesEncoded":s.wav_bytes,
            "wavComplete":s.wav_complete&&!slot.stopped.load(Ordering::Acquire)},
        "retainsAudio":false})
}
fn batch_json(batch:InputBatch,s:&mut State,slot:&Slot)->Result<Value,String>{
    if batch.events.iter().any(|e|matches!(e,EndpointEvent::Gap{..})) {
        if let Some(scorer)=&mut s.scorer{scorer.invalidate("source_clock_discontinuity");}
    }
    let mut frames=Vec::with_capacity(batch.frames.len());
    for f in batch.frames {
        check(slot)?;
        let features=if f.complete {s.spectral.as_ref().map(|frontend|frontend.extract(&f)).transpose()?}else{None};
        if let Some(scorer)=&mut s.scorer {
            if let Some(features)=&features {scorer.observe(&f,features)?;}
            else{scorer.observe_tail(&f);}
            if s.first_partial_us.is_none() && scorer.candidate().is_some_and(|h|!h.text.is_empty()) {
                s.first_partial_us=Some(micros(s.created));
            }
        }
        frames.push(json!({"startSample":f.start_sample,"endSample":f.end_sample,
            "sampleCount":f.samples.len(),"rms":f.rms,"peak":f.peak,"zeroCrossingRate":f.zero_crossing_rate,
            "clippedSamples":f.clipped_samples,"complete":f.complete,"candidateActivity":f.candidate_activity,
            "features":features.map(|x|json!({"fftSize":x.fft_size,"logMel":x.log_mel,"dominantHz":x.dominant_hz,"spectralFlatness":x.spectral_flatness}))}));
    }
    let events:Vec<Value>=batch.events.into_iter().map(|e|match e{
        EndpointEvent::Started{start_sample}=>json!({"kind":"activity_started","startSample":start_sample}),
        EndpointEvent::Ended{start_sample,end_sample,reason}=>json!({"kind":"activity_ended","startSample":start_sample,"endSample":end_sample,"reason":format!("{reason:?}").to_lowercase()}),
        EndpointEvent::Gap{expected_sample,actual_sample,discarded_samples}=>json!({"kind":"gap","expectedSample":expected_sample,"actualSample":actual_sample,"discardedSamples":discarded_samples})
    }).collect();
    Ok(json!({"frames":frames,"events":events,"transcript":null,
        "interpretation":if s.scorer.is_some(){"unqualified-acoustic-symbol-candidate"}else{"acoustic-activity-only"}}))
}
pub(super) fn execute(q:&Value)->Result<Value,String>{
    match q["operation"].as_str().unwrap_or("") {
        "voice.scorer.fit"=>scorer::fit_request(q),
        "voice.sequence.fit"=>super::sequence::fit_request(q),
        "voice.sequence.profile"=>Ok(super::sequence::contract()),
        "voice.scorer.profile"=>Ok(json!({"frontend":scorer::frontend_contract(),"frontendSha256":scorer::frontend_sha256(),
            "mechanism":scorer::MECHANISM,"recognitionAcquired":false,"requires":"authorized-aligned-PCM-fit-and-independent-human-evaluation"})),
        "voice.accepted.active"=>temporal_admission::with_host_registry(|registry|{
            match q.get("language"){None=>registry.active_binding(),Some(v)=>registry.active_language_binding(Some(v.as_str().ok_or("E_ACCEPTANCE_SCOPE: exact selected input language required")?))}
        }),
        "voice.accepted.selectedLanguages"=>temporal_admission::with_host_registry(|registry|registry.selected_language_bindings()),
        "voice.open"|"voice.openAccepted"=>{
            let source_rate=bounded(q,"sampleRate",16000,8000,96000)? as u32;
            let source_channels=bounded(q,"channels",1,1,2)? as u16;
            let target_rate=if q.get("targetSampleRate").is_some(){bounded(q,"targetSampleRate",16000,8000,48000)? as u32}else{source_rate};
            let opening_accepted=q["operation"]=="voice.openAccepted";
            // Accepted speech owns its own exact converter. Passive diagnostics
            // retain source rate rather than running a second lossy conversion.
            let resampler=if source_rate!=target_rate&&!opening_accepted {Some(RationalResampler::new(ResampleConfig{
                source_rate,target_rate,channels:source_channels,..ResampleConfig::default()})?)}else{None};
            let config=InputConfig{sample_rate:if opening_accepted{source_rate}else{target_rate},
                channels:if resampler.is_some(){1}else{source_channels},
                frame_ms:bounded(q,"frameMs",20,5,100)? as u16,
                maximum_chunk_samples:32768,..InputConfig::default()};
            let language=language(q)?;
            let frame_samples=config.sample_rate as usize*config.frame_ms as usize/1000;
            let scorer=if let Some(value)=q.get("recognitionCandidate") {
                if source_rate!=16000 || source_channels!=1 || target_rate!=16000 {
                    return Err("E_ACOUSTIC_PROFILE: scorer v1 requires original 16 kHz mono PCM; resampled/phone models need a separately qualified profile".into());
                }
                let binding:Binding=serde_json::from_value(value.clone()).map_err(|e|format!("E_ACOUSTIC_BINDING: {e}"))?;
                Some(Scorer::from_binding(&binding,&language,target_rate,frame_samples)?)
            }else{None};
            let accepted=if opening_accepted {
                let profile=Profile::from_id(q["audioProfile"].as_str().ok_or("E_ACCEPTANCE_SCOPE: exact source profile required")?)?;
                if scorer.is_some()||source_rate!=profile.source_rate()||source_channels!=profile.channels()||target_rate!=16000||config.frame_ms!=20{
                    return Err("E_ACCEPTANCE_SCOPE: exact signed source profile and analysis clock required".into());
                }
                let requested=q["acceptanceId"].as_str().ok_or("E_ACCEPTANCE_SCOPE: exact acceptance ID required")?;
                let artifact=q["artifactSha256"].as_str().ok_or("E_ACCEPTANCE_SCOPE: exact inference artifact required")?;
                Some(temporal_admission::with_host_registry(|registry|{
                    if let Some(generation)=q.get("acceptanceGeneration"){
                        if generation.as_u64()!=Some(registry.binding_generation()){
                            return Err("E_ACCEPTANCE_STALE: selected binding generation changed".into());
                        }
                    }
                    let session=registry.start(&language,profile.id())?;
                    if session.acceptance_id()!=requested||session.artifact_sha256()!=artifact{return Err("E_ACCEPTANCE_SCOPE: active signed model differs from requested binding".into());}
                    Ok(session)
                })?)
            }else{None};
            let accepted_binding=accepted.as_ref().map(|session|(session.acceptance_id().to_owned(),session.artifact_sha256().to_owned(),session.profile()));
            let alternate_language_source=if q["conditionalSelectedLanguageRecoveryOnAbstention"]==true{
                let a=accepted.as_ref().ok_or("E_ACCEPTANCE_SCOPE: alternate source review requires actual accepted input")?;
                if q["foregroundContinuousTimingScope"].as_str().is_none(){return Err("E_ACCEPTANCE_SCOPE: alternate source review requires current foreground continuation".into());}
                temporal_admission::with_host_registry(|registry|super::source_multilingual_recovery::OriginalLanguageRecovery::open(registry,&language,a.profile()))?
            }else{None};
            let pacing_scope=if let Some(key)=q["foregroundContinuousTimingScope"].as_str(){
                let a=accepted.as_ref().ok_or("E_ACCEPTANCE_SCOPE: pacing requires exact accepted input")?;
                if key.len()!=64||!key.bytes().all(|b|b.is_ascii_hexdigit()){return Err("E_ACCEPTANCE_SCOPE: invalid continuous timing scope".into());}
                Some(PacingScope{key:key.into(),generation:u64_field(q,"acceptanceGeneration")?,acceptance:a.acceptance_id().into(),artifact:a.artifact_sha256().into(),language:language.clone(),profile:q["audioProfile"].as_str().ok_or("E_ACCEPTANCE_SCOPE: missing pacing profile")?.into()})
            }else{None};
            let acoustic_structure=if pacing_scope.is_some(){super::source_acoustic_structure::SourceStructure::new(source_rate,source_channels)}else{None};
            let prior_pacing=pacing_scope.as_ref().map(|scope|take_pacing(scope,q["previousAcceptedTimingEpoch"].as_u64())).unwrap_or_default();
            let spectral=if q["includeFeatures"]==true || scorer.is_some() {Some(SpectralFrontend::new(SpectralConfig{
                sample_rate:config.sample_rate,frame_samples,mel_bands:24.min(frame_samples/8).max(3),
                low_hz:80.0,high_hz:config.sample_rate as f64*0.475})?)}else{None};
            let input=PcmStream::new(config)?;
            let mut active=registry().lock().map_err(|_|"E_INTERNAL: voice registry")?;
            if active.len()>=MAX_SESSIONS{return Err("E_RESOURCE: close inactive native voice sessions before opening more".into());}
            let id=NEXT_ID.fetch_update(Ordering::AcqRel,Ordering::Acquire,|n|n.checked_add(1)).map_err(|_|"E_RESOURCE: voice session identifiers exhausted")?;
            let slot=Arc::new(Slot{epoch:id,stopped:AtomicBool::new(false),state:Mutex::new(State{input,spectral,scorer,accepted,accepted_binding,alternate_language_source,final_language_alternatives:Value::Null,accepted_clock:None,pending_recognition:None,confirmed_recognition:None,first_partial_us:None,prefix_observations:vec![],prefix_lexical_sources:BTreeMap::new(),prefix_last_source_frames:0,live_prefix_semantics:BTreeMap::new(),confirmed_revision_sha256:None,final_source_identity:Value::Null,final_lexical_source:None,final_context_semantics:None,turn_timing:super::source_turn_timing::TurnTiming::new(source_rate).with_prior_turn_gaps(prior_pacing),pacing_scope,final_turn_timing:Value::Null,acoustic_structure,final_acoustic_structure:Value::Null,source_rate,source_channels,resampler,synth:None,
                output_format:"pcm16",wav:None,wav_header_pending:false,wav_bytes:0,wav_complete:false,
                phase:"input_ready",language,created:Instant::now(),first_input_us:None,synthesis_started:None,
                first_audio_us:None,generated_samples:0,stop_reason:None})});
            let receipt={let state=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;summary(id,&slot,&state)};
            active.insert(id,slot);Ok(receipt)
        },
        "voice.stop"|"voice.close"=>{
            let(handle,slot)=lookup(q)?;
            // Stop is visible to an executing native generator before its lock
            // can be obtained. Nothing waits for full utterance materialization.
            slot.stopped.store(true,Ordering::Release);
            let close=q["operation"]=="voice.close";
            if close {registry().lock().map_err(|_|"E_INTERNAL: voice registry")?.remove(&handle);}
            let mut s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;
            // close follows stop; keep only a deliberately settled pacing
            // handoff for a successor using the same private scope and epoch.
            if !close&&!matches!(q["reason"].as_str(),Some("completed"|"owner_interruption")){if let Some(scope)=s.pacing_scope.as_ref(){retire_pacing(scope,slot.epoch);}}
            s.input.cancel();if let Some(r)=&mut s.resampler{r.cancel();}s.synth=None;
            if let Some(session)=&mut s.accepted{session.cancel();}s.accepted=None;s.alternate_language_source=None;s.final_language_alternatives=Value::Null;s.pending_recognition=None;s.confirmed_recognition=None;s.prefix_observations.clear();s.prefix_lexical_sources.clear();s.live_prefix_semantics.clear();s.confirmed_revision_sha256=None;s.final_source_identity=Value::Null;s.final_lexical_source=None;s.final_context_semantics=None;s.final_turn_timing=Value::Null;s.acoustic_structure=None;s.final_acoustic_structure=Value::Null;
            if let Some(scorer)=&mut s.scorer{scorer.invalidate("cancelled");}
            if let Some(writer)=&mut s.wav{writer.cancel();}s.wav=None;s.wav_header_pending=false;s.wav_complete=false;
            s.phase=if q["reason"]=="interrupted"{"interrupted"}else{"stopped"};
            s.stop_reason=Some(q["reason"].as_str().unwrap_or(if close{"closed"}else{"owner_stop"}).chars().take(128).collect());
            let mut out=summary(handle,&slot,&s);out["closed"]=json!(close);Ok(out)
        },
        "voice.status"=>{let(handle,slot)=lookup(q)?;let s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;Ok(summary(handle,&slot,&s))},
        "voice.input"=>{
            let(handle,slot)=lookup(q)?;check(&slot)?;
            let first=u64_field(q,"firstSample")?;
            let pcm=input_pcm(q)?;
            let mut s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;check(&slot)?;
            if s.synth.is_some(){return Err("E_STATE: microphone PCM cannot share a synthesis turn without verified echo rejection; use a new authorized turn".into());}
            let mut resample_gap=Value::Null;
            let batch=if let Some(r)=&mut s.resampler{
                let converted=r.push_i16(first,&pcm,&slot.stopped)?;
                let mut batch=InputBatch::default();
                if let Some(gap)=converted.gap{
                    resample_gap=json!({"expectedSourceSample":gap.expected_source_sample,"actualSourceSample":gap.actual_source_sample,
                        "discardedHistorySamples":gap.discarded_history_samples});
                    batch=s.input.discontinuity(converted.first_target_sample)?;
                }
                if !converted.samples.is_empty(){let next=s.input.push_f32(converted.first_target_sample,&converted.samples)?;
                    batch.frames.extend(next.frames);batch.events.extend(next.events);}
                batch
            }else{s.input.push_i16(first,&pcm)?};
            if let Some(accepted)=&mut s.accepted{
                let result=temporal_admission::with_host_registry(|registry|accepted.push_interruptible(registry,first,&pcm,&slot.stopped));
                if let Err(error)=result{slot.stopped.store(true,Ordering::Release);return Err(error);}
            }else if s.accepted_binding.is_some(){return Err("E_ACCEPTANCE_STALE: accepted input has been retired".into());}
            if let Some(alternate)=&mut s.alternate_language_source{alternate.push(first,&pcm);}
            if s.accepted.is_some(){if let Some(observer)=&mut s.acoustic_structure{observer.push(first,&pcm,&slot.stopped);}}
            if !pcm.is_empty()&&s.first_input_us.is_none(){s.first_input_us=Some(micros(s.created));}
            check(&slot)?;
            let timing=if let Some(accepted)=&s.accepted{let frames=accepted.source_frames();let sha=accepted.original_prefix_sha256();s.turn_timing.observe(&batch);s.turn_timing.observation(frames,&sha,slot.epoch)}else{Value::Null};
            let audio=batch_json(batch,&mut s,&slot)?;check(&slot)?;
            let mut out=summary(handle,&slot,&s);out["audio"]=audio;
            out["actualNativeSourceTurnTimingObservation"]=timing;out["resampleGap"]=resample_gap;Ok(out)
        },
        // A read-only observation of the already incrementally scored,
        // accepted source prefix. It is not recognition or dispatch authority.
        "voice.observeHypothesis"=>{
            let(handle,slot)=lookup(q)?;check(&slot)?;
            let mut s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;check(&slot)?;
            let Some(accepted)=s.accepted.as_ref()else{return Err("E_ACCEPTANCE_STALE: no live accepted acoustic input".into());};
            if q["acceptanceId"].as_str()!=Some(accepted.acceptance_id())||q["artifactSha256"].as_str()!=Some(accepted.artifact_sha256()){return Err("E_ACCEPTANCE_SCOPE: prefix observation binding differs".into());}
            let current=accepted.source_frames();let minimum=(s.source_rate as u64/4).max(1);
            if current.saturating_sub(s.prefix_last_source_frames)<minimum{return Ok(json!({"handle":handle,"epoch":slot.epoch,"conditionalPrefixObservation":null,"recognitionAcquired":false,"finalSegment":false}));}
            let mut observed=temporal_admission::with_host_registry(|registry|accepted.partial_hypotheses(registry,&slot.stopped))?;check(&slot)?;let lexical=if observed.is_null(){None}else{accepted.live_lexical_snapshot()};
            s.prefix_last_source_frames=current;if !observed.is_null(){
                let new=observed["actualRetainedBeamAlternatives"][0]["conditionalPartialText"].as_str().unwrap_or("").to_owned();
                let previous=s.prefix_observations.last().and_then(|v|v["actualRetainedBeamAlternatives"][0]["conditionalPartialText"].as_str()).unwrap_or("");
                let common=previous.chars().zip(new.chars()).take_while(|(a,b)|a==b).count();
                observed["actualPriorLeadingCandidateCommonUnicodePrefixLength"]=json!(common);observed["actualPreviousLeadingCandidateChanged"]=json!(!previous.is_empty()&&previous!=new);observed["actualNativeSessionEpoch"]=json!(slot.epoch);observed["actualPriorObservationSha256"]=s.prefix_observations.last().map(|p|json!(scorer::sha256(p.to_string().as_bytes()))).unwrap_or(Value::Null);
                if s.first_partial_us.is_none(){s.first_partial_us=Some(micros(s.created));}s.turn_timing.prefix(&observed);
                if s.prefix_observations.len()>=12{let old=s.prefix_observations.remove(0);let key=scorer::sha256(old.to_string().as_bytes());s.live_prefix_semantics.remove(&key);s.prefix_lexical_sources.remove(&key);}
                if let Some(snapshot)=lexical.filter(|v|v.matches_observation(&observed)){s.prefix_lexical_sources.insert(scorer::sha256(observed.to_string().as_bytes()),snapshot);}s.prefix_observations.push(observed.clone());
            }
            Ok(json!({"handle":handle,"epoch":slot.epoch,"conditionalPrefixObservation":observed,"recognitionAcquired":false,"finalSegment":false}))
        },
        "voice.finish"=>{
            let(handle,slot)=lookup(q)?;check(&slot)?;
            let mut s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;check(&slot)?;
            let truncated=match q.get("truncated"){None=>false,Some(v)=>v.as_bool().ok_or("E_TYPE: truncated must be boolean")?};
            if let Some(r)=&mut s.resampler{r.finish(truncated)?;}
            let batch=s.input.finish(truncated)?;s.phase="input_finished";if s.accepted.is_some(){s.turn_timing.observe(&batch);}
            check(&slot)?;let audio=batch_json(batch,&mut s,&slot)?;
            if let Some(scorer)=&mut s.scorer{scorer.finish(truncated)?;}
            if let Some(accepted)=s.accepted.take(){
                s.final_turn_timing=s.turn_timing.final_receipt(accepted.source_frames(),&accepted.original_prefix_sha256());
                s.final_source_identity=json!({"actualOriginalAcceptedPcmSha256":accepted.original_prefix_sha256(),"actualOriginalAcceptedPcmSourceFrames":accepted.source_frames(),"actualSpeechAcceptanceId":accepted.acceptance_id(),"actualAcceptedModelArtifactSha256":accepted.artifact_sha256(),"actualNativeSessionEpoch":slot.epoch});
                if let Some(observer)=s.acoustic_structure.take(){s.final_acoustic_structure=observer.finish(&s.final_source_identity,truncated);}
                let (recognition,clock,lexical)=temporal_admission::with_host_registry(|registry|accepted.finish_with_lexical_clock(registry,truncated,&slot.stopped))?;
                s.pending_recognition=recognition;s.accepted_clock=clock;s.final_lexical_source=lexical;
            }
            let accepted_review=s.pending_recognition.as_ref().map(|r|r.conditional_language_review().clone()).unwrap_or(Value::Null);
            let alternate_recovery=if let Some(source)=s.alternate_language_source.take(){
                if !truncated&&(s.pending_recognition.is_none()||accepted_review.is_object()){
                    let mut recovery=source.finish(&s.final_source_identity,&slot.stopped)?;
                    if accepted_review.is_object()&&recovery.is_object(){recovery["actualPrimaryAcceptedRecognitionConditionalReview"]=accepted_review;s.final_language_alternatives=recovery;Value::Null}else{recovery}
                }else{Value::Null}
            }else{Value::Null};
            check(&slot)?;let mut out=summary(handle,&slot,&s);out["audio"]=audio;
            if !alternate_recovery.is_null(){out["actualConditionalSelectedLanguageRecovery"]=alternate_recovery;}
            // Preliminary finish is never a product recognition. Do not expose
            // the text, finality or acquired flag until the single-use confirmation.
            if let Some(recognition)=&s.pending_recognition{
                temporal_admission::with_host_registry(|registry|{recognition.authorize_use(registry)?;Ok(())})?;
                check(&slot)?;out["confirmationPending"]=json!(true);
                out["recognitionStatus"]=json!("accepted_recognition_pending_confirmation");
            }else{out["recognitionStatus"]=json!(if s.accepted_binding.is_some(){"accepted_model_abstained"}else if s.scorer.is_some(){"acoustic_candidate_unqualified"}
                else if s.input.stats().activity_segments>0{"acoustic_scoring_not_acquired"}else{"no_acoustic_activity"});
                // Accepted PCM does not cease to be observed merely because
                // the language model abstains. This is a separate inert
                // source receipt; it cannot supply an owner utterance.
                if !truncated&&s.final_acoustic_structure.is_object()&&s.final_source_identity.is_object(){
                    out["actualOriginalUntranscribedAcousticObservation"]=json!({"schema":"asterion.control.native-untranscribed-acoustic-observation/1","actualFinalSourceIdentity":s.final_source_identity,"actualOriginalAcousticStructureReceipt":s.final_acoustic_structure,"actualNativeTurnTakingReceipt":s.final_turn_timing,"recognitionAcquired":false,"ownerUtteranceOrExternalExecutionAuthorized":false,"rawAudioRetained":false});
                }
                if let Some(lexical)=s.final_lexical_source.take(){
                    let original=s.final_source_identity.clone();drop(s);
                    // Final audio is already closed. An additional exact source
                    // lexical search may expose candidates, never a recognized
                    // transcript or permission to submit one automatically.
                    let conditional=lexical.compose(true,lexical.source_work_reservation(16<<20),16<<20,&slot.stopped);check(&slot)?;
                    if let Ok(conditional)=conditional{out["actualUnacceptedFinalSourceLexicalAlternatives"]=json!({"actualFinalOriginalAcousticSource":original,"lattice":conditional,"recognitionAcquired":false,"automaticDialogueDispatchAuthorized":false,"ownerMustConfirmCandidateText":true});}
                }
            }
            Ok(out)
        },
        "voice.confirmRecognition"=>{
            let(handle,slot)=lookup(q)?;check(&slot)?;
            let mut s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;check(&slot)?;
            let recognition=s.pending_recognition.take().ok_or("E_ACCEPTANCE_STALE: no pending accepted recognition")?;
            if q["acceptanceId"].as_str()!=Some(recognition.acceptance_id())||q["artifactSha256"].as_str()!=Some(recognition.artifact_sha256()){
                return Err("E_ACCEPTANCE_SCOPE: confirmation binding differs".into());
            }
            let text=temporal_admission::with_host_registry(|registry|Ok(recognition.authorize_use(registry)?.to_owned()))?;
            check(&slot)?;let mut out=summary(handle,&slot,&s);
            out["transcriptSha256"]=json!(scorer::sha256(text.as_bytes()));out["transcript"]=json!(text);
            out["recognitionAcquired"]=json!(true);out["finalSegment"]=json!(true);out["recognitionStatus"]=json!("accepted_recognition");
            if !s.final_source_identity.is_null(){
                let prior=s.prefix_observations.last().and_then(|v|v["actualRetainedBeamAlternatives"][0]["conditionalPartialText"].as_str()).unwrap_or("");
                let common=prior.chars().zip(text.chars()).take_while(|(a,b)|a==b).count();
                out["actualStreamingSourceRevisionReceipt"]=json!({"schema":"asterion.control.native-accepted-acoustic-revision/1","actualFinalSourceIdentity":s.final_source_identity,"actualConfirmedTranscriptSha256":scorer::sha256(text.as_bytes()),"actualObservedPrefixHypotheses":s.prefix_observations,"actualNativeTurnTakingReceipt":s.final_turn_timing,"actualLastCandidateFinalCommonUnicodePrefixLength":common,"partialHypothesesNeverAuthorizedDispatch":true,"rawAudioRetained":false, "wordTimingOrSpeechTruthEstablished":false});
                if !recognition.conditional_alignment().is_null(){out["actualStreamingSourceRevisionReceipt"]["actualFinalNativeAcousticConstituentProjection"]=recognition.conditional_alignment().clone();}
                // The existing host review transport has a 256000-character
                // revision envelope. Preserve final source alignment and the
                // most recent genuine hypothesis chain rather than losing all
                // current acoustic semantic evidence on a long utterance.
                let revision=&mut out["actualStreamingSourceRevisionReceipt"];
                let mut omitted=0usize;
                while revision.to_string().len()>244000{
                    let Some(rows)=revision["actualObservedPrefixHypotheses"].as_array_mut()else{break;};
                    if rows.is_empty(){break;}rows.remove(0);omitted+=1;
                }
                if revision.to_string().len()>244000{if let Some(o)=revision.as_object_mut(){o.remove("actualFinalNativeAcousticConstituentProjection");}}
                if omitted>0{
                    revision["actualEarlierPrefixObservationsNotRetainedForTransport"]=json!(omitted);
                    let latest=revision["actualObservedPrefixHypotheses"].as_array().and_then(|v|v.last()).and_then(|v|v["actualRetainedBeamAlternatives"][0]["conditionalPartialText"].as_str()).unwrap_or("");
                    let common=latest.chars().zip(text.chars()).take_while(|(a,b)|a==b).count();revision["actualLastCandidateFinalCommonUnicodePrefixLength"]=json!(common);
                }
            }
            if s.final_acoustic_structure.is_object()&&out["actualStreamingSourceRevisionReceipt"].is_object(){
                let size=out["actualStreamingSourceRevisionReceipt"].to_string().len().saturating_add(s.final_acoustic_structure.to_string().len()).saturating_add(64);
                if size<=244000{out["actualStreamingSourceRevisionReceipt"]["actualOriginalAcousticStructureReceipt"]=std::mem::replace(&mut s.final_acoustic_structure,Value::Null);}
            }
            // Only a genuinely authorized final recognition can teach
            // pacing for the next turn. The source clock and prior extent
            // were observed by this actual native session.
            if let Some(scope)=s.pacing_scope.as_ref(){if retain_pacing(scope,slot.epoch,s.turn_timing.continuation_gaps()){
                out["actualContinuousTimingCarryEpoch"]=json!(slot.epoch);
            }}
            let revision=&out["actualStreamingSourceRevisionReceipt"];
            s.confirmed_revision_sha256=(!revision.is_null()).then(||scorer::sha256(revision.to_string().as_bytes()));
            let retained=revision["actualObservedPrefixHypotheses"].as_array().into_iter().flatten().map(|v|scorer::sha256(v.to_string().as_bytes())).collect::<std::collections::BTreeSet<_>>();
            s.live_prefix_semantics.retain(|key,_|retained.contains(key));
            s.prefix_observations.clear();s.prefix_lexical_sources.clear();s.confirmed_recognition=Some(recognition);Ok(out)
        },
        "voice.validateRecognition"=>{
            let(handle,slot)=lookup(q)?;check(&slot)?;
            let s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;check(&slot)?;
            let recognition=s.confirmed_recognition.as_ref().ok_or("E_ACCEPTANCE_STALE: no confirmed recognition lease")?;
            if q["acceptanceId"].as_str()!=Some(recognition.acceptance_id())||q["artifactSha256"].as_str()!=Some(recognition.artifact_sha256()){
                return Err("E_ACCEPTANCE_SCOPE: dispatch binding differs".into());
            }
            let digest=temporal_admission::with_host_registry(|registry|Ok(scorer::sha256(recognition.authorize_use(registry)?.as_bytes())))?;
            if q["transcriptSha256"].as_str()!=Some(digest.as_str()){
                return Err("E_ACCEPTANCE_SCOPE: dispatch transcript differs from confirmed recognition".into());
            }
            check(&slot)?;let mut out=summary(handle,&slot,&s);out["recognitionCurrent"]=json!(true);out["transcriptSha256"]=json!(digest);Ok(out)
        },
        "voice.synthesis.start"=>start_synthesis(q),
        "voice.synthesis.read"=>read_synthesis(q),
        "voice.synthesis.validatePlayback"=>validate_playback(q),
        "voice.pronunciation"=>{
            let text=q["text"].as_str().ok_or("E_TYPE: pronunciation text required")?;
            if text.len()>16384{return Err("E_RESOURCE: pronunciation turn exceeds 16384 UTF-8 bytes".into());}
            let selected=pronunciation::Language::parse(&language(q)?).map_err(|_|"E_UNAVAILABLE: explicit pronunciation language required")?;
            let approximate=match q.get("allowApproximatePronunciation"){
                None=>false,Some(Value::Bool(v))=>*v,_=>return Err("E_TYPE: pronunciation consent must be boolean".into()),
            };
            let mut plan=if let Some(candidate)=q.get("readingCandidate"){
                pronunciation::plan_with_reading_candidate(text,selected,approximate,candidate)?
            }else{
        #[cfg(feature="full-runtime")]
        let planned=if q["allowSourceDialogueLanguageRouting"]==true{
            let memory=q["sourceDialogueLanguageMemoryBytes"].as_u64().unwrap_or(96<<20).min(128<<20);
            pronunciation::plan_dialogue_reply(text,selected,approximate,memory)?
        }else{pronunciation::plan_with_policy(text,selected,approximate)?};
        #[cfg(not(feature="full-runtime"))]
        let planned=pronunciation::plan_with_policy(text,selected,approximate)?;
        planned
    };
            serde_json::to_value(plan).map_err(|e|e.to_string())
        },
        _=>Err("E_UNSUPPORTED: native voice operation".into())
    }
}
fn check_recognition_lease(s:&State)->Result<(),String>{
    if let Some(recognition)=&s.confirmed_recognition{
        temporal_admission::with_host_registry(|registry|{recognition.authorize_use(registry)?;Ok(())})?;
    }Ok(())
}
fn start_synthesis(q:&Value)->Result<Value,String>{
    let started=Instant::now();
    let(handle,slot)=lookup(q)?;check(&slot)?;
    let composite=q["voiceId"]=="asterion.experimental.source-composite";
    let candidate_voice=composite||q["voiceId"]=="asterion.experimental.source-prosody";
    let candidate_articulation=composite||q["voiceId"]=="asterion.experimental.source-articulation";
    if q["allowExperimental"]!=true||(!candidate_voice&&!candidate_articulation&&q["voiceId"]!="asterion.experimental.formant")||candidate_voice&&q["explicitSourceProsodyCandidate"]!=true||candidate_articulation&&q["explicitSourceArticulationCandidate"]!=true||
       composite&&q["explicitSourceCompositeCandidate"]!=true||q["explicitSourceRelativeTimingCandidate"]==true&&!candidate_articulation{
        return Err("E_UNAVAILABLE: explicit generic experimental synthesis selection required; source-acquired voices remain experimental nonactivated candidates".into());
    }
    if q.get("characterId").is_some()||q.get("speakerId").is_some(){return Err("E_PERMISSION: experimental synthesis cannot claim a Character or real-speaker identity".into());}
    let output_format=match q.get("outputFormat") {
        None=>"pcm16",Some(Value::String(value))=>match value.as_str(){"pcm16"=>"pcm16","wav_pcm16"=>"wav_pcm16",
            _=>return Err("E_UNSUPPORTED: synthesis outputFormat must be pcm16 or wav_pcm16".into())},
        Some(_)=>return Err("E_TYPE: synthesis outputFormat must be a string".into()),
    };
    let text=q["text"].as_str().ok_or("E_TYPE: synthesis text required")?;
    if text.len()>16384{return Err("E_RESOURCE: synthesis text exceeds the admitted 16384-byte turn".into());}
    let lang=language(q)?;
    let selected=pronunciation::Language::parse(&lang).map_err(|_|"E_UNAVAILABLE: synthesis needs explicit en, fr, de or ja; language detection is not acquired")?;
    let rate=bounded(q,"sampleRate",16000,8000,48000)? as u32;
    let approximate=match q.get("allowApproximatePronunciation"){
        None=>false,Some(Value::Bool(v))=>*v,_=>return Err("E_TYPE: pronunciation consent must be boolean".into()),
    };
    // Keep the exact native JSON expression bytes through the Java host.
    // Java numeric serialization need not preserve native f64 lexical
    // spelling. A mismatched encoded payload is not an alternate proof.
    let encoded_expression=if let Some(raw)=q.get("sourceDialogueExpressionPlanEncoded"){
        let raw=raw.as_str().ok_or("E_TYPE: exact encoded native dialogue expression")?;
        if raw.len()>1_048_576||q["sourceDialogueExpressionPlanEncodedSha256"].as_str()!=Some(scorer::sha256(raw.as_bytes()).as_str()){return Err("E_INTEGRITY: exact native dialogue expression transport changed".into());}
        let parsed:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: encoded native dialogue expression JSON")?;
        if q.get("sourceDialogueExpressionPlan").is_some_and(|v|v!=&parsed){return Err("E_INTEGRITY: encoded and object native dialogue expression differ".into());}Some(parsed)
    }else{None};
    let expression_source=encoded_expression.as_ref().or_else(||q.get("sourceDialogueExpressionPlan"));
    let expression=expression_source.and_then(|v|super::source_dialogue_expression::ExpressionPlan::validated(text,v));
    let candidate=q.get("readingCandidate");let live_dialogue_readings=q["explicitForegroundDialogueReadings"]==true;
    if live_dialogue_readings&&(q["allowSourceDialogueLanguageRouting"]!=true||!approximate||candidate.is_none_or(|v|v["parentRevision"].as_str().is_none()||v["projectedTextSha256"]!=scorer::sha256(text.as_bytes()))){return Err("E_PERMISSION: exact foreground dialogue reading consent and projection required".into());}
    let canonical_languages=if q["allowSourceDialogueLanguageRouting"]==true&&expression.is_some()&&(candidate.is_none()||live_dialogue_readings){match expression_source{Some(v)=>pronunciation::plan_canonical_source_languages_with_readings(text,v,approximate,if live_dialogue_readings{candidate}else{None})?,None=>None}}else{None};
    let mut plan=if let Some(known)=canonical_languages{known}else if let Some(candidate)=candidate.filter(|_|!live_dialogue_readings||selected==pronunciation::Language::Japanese){
        pronunciation::plan_with_reading_candidate(text,selected,approximate,candidate)?
    }else{
        #[cfg(feature="full-runtime")]
        let planned=if q["allowSourceDialogueLanguageRouting"]==true{pronunciation::plan_dialogue_reply(text,selected,approximate,q["sourceDialogueLanguageMemoryBytes"].as_u64().unwrap_or(96<<20).min(128<<20))?}else{pronunciation::plan_with_policy(text,selected,approximate)?};
        #[cfg(not(feature="full-runtime"))]
        let planned=pronunciation::plan_with_policy(text,selected,approximate)?;
        planned
    };
    // Independently admitted original relative contours and generic
    // articulatory aggregates can compose in the same actual waveform.
    // These remain experimental source candidates, never a speaker.
    let prosody=if candidate_voice{Some(super::source_prosody::admission(q)?)}else{None};
    let articulation=if candidate_articulation{Some(super::source_articulatory::streaming_admission(q)?)}else{None};
    let timing_receipt=if q["explicitSourceRelativeTimingCandidate"]==true{
        let(model,pin,memory)=articulation.as_ref().ok_or("E_SOURCE_ARTICULATION: timing requires exact source articulation")?;
        let mut r=model.relative_timing(&mut plan,*memory)?;r["actualOriginalAggregateArtifactSha256"]=json!(pin);r
    }else{Value::Null};
    let mut expression_receipt=expression.as_ref().map(|p|p.receipt()).unwrap_or(Value::Null);
    let source_rate=if articulation.is_some(){16000}else{rate};let output_conversion_memory=if source_rate==rate{0}else{articulation.as_ref().map_or(0,|(_,_,m)|*m/8)};
    let mut synth=if let Some(p)=&expression{synthesis::Synthesizer::with_dialogue_expression(plan,source_rate,p)?}else{synthesis::Synthesizer::new(plan,source_rate)?};
    let candidate_receipt=if let Some(selected)=prosody{
        // Independent source calibration can qualify only the improved
        // relative axes; no product activation or speaker claim is made.
        let(pitch,gain,unavailable)=match synth.apply_source_relative_contour(&selected.profile,selected.learn_pitch,selected.learn_gain,expression.is_some()){
            Ok((pitch,gain))=>(pitch,gain,None),Err(e)if composite&&e=="E_PROSODY_SOURCE: measured contour has no applicable phrase in this utterance"=>(false,false,Some(e)),Err(e)=>return Err(e)};
        json!({"schema":"asterion.control.native-streaming-source-relative-prosody-candidate/1","actualOriginalFitProfileSha256":selected.profile_sha,"actualIndependentCalibrationSha256":selected.calibration_sha,"actualFitPlanSha256":selected.fit_plan_sha,"actualSourceRelativePitchApplied":pitch,"actualSourceRelativeGainApplied":gain,"actualSourceProsodyNotApplicableToCurrentPhrase":unavailable,"incumbentUnimprovedAxisRetained":true,"actualExactSemanticExpressionResidualRetained":expression.is_some(),"productActivationAuthorized":false,"heldEvaluationOpened":false,"speechIntelligibilityEstablished":false,"speakerIdentityEstablished":false})
    }else{Value::Null};
    let articulation_receipt=if let Some((model,pin,memory))=articulation{
        let mut receipt=match synth.apply_source_articulation(&model,memory.saturating_sub(output_conversion_memory)){Ok(v)=>v,Err(e)if composite&&e=="E_SOURCE_ARTICULATION: no actual original phone profile applies to this pronunciation"=>json!({"schema":"asterion.control.native-streaming-source-articulation-candidate/1","actualSourceSupportedPhones":[],"actualSourceArticulationNotApplicableToCurrentPhones":e,"actualSourceAudioReplayed":false,"actualSpeechIntelligibilityEstablished":false,"characterVoiceAccepted":false,"productActivationAuthorized":false}),Err(e)=>return Err(e)};
        receipt["actualOriginalAggregateArtifactSha256"]=json!(pin);receipt["actualSourceRelativeTimingCandidate"]=timing_receipt.clone();receipt
    }else{Value::Null};
    if composite&&candidate_receipt["actualSourceRelativePitchApplied"]!=true&&candidate_receipt["actualSourceRelativeGainApplied"]!=true&&articulation_receipt["actualSourceSupportedPhones"].as_array().is_none_or(|v|v.is_empty())&&timing_receipt["actualSourceRelativeTimingApplied"]!=true{return Err("E_SOURCE_VOICE: neither reviewed original source profile applies to this utterance".into());}
    let composite_receipt=if composite{json!({"schema":"asterion.control.native-composed-source-synthesis-candidate/1","actualOriginalFitProfileSha256":candidate_receipt["actualOriginalFitProfileSha256"],"actualIndependentCalibrationSha256":candidate_receipt["actualIndependentCalibrationSha256"],"actualOriginalAggregateArtifactSha256":articulation_receipt["actualOriginalAggregateArtifactSha256"],"actualSourceRelativePitchApplied":candidate_receipt["actualSourceRelativePitchApplied"],"actualSourceRelativeGainApplied":candidate_receipt["actualSourceRelativeGainApplied"],"actualSourceSupportedPhoneCount":articulation_receipt["actualSourceSupportedPhones"].as_array().map_or(0,Vec::len),"actualRelativeTimingApplied":timing_receipt["actualSourceRelativeTimingApplied"]==true,"actualExactSemanticExpressionResidualRetained":expression.is_some(),"actualSingleContinuousSynthesisClock":true,"uncoveredPhoneFallbackRetained":true,"speakerIdentityEstablished":false,"productActivationAuthorized":false,"speechIntelligibilityEstablished":false})}else{Value::Null};
    let synth=synthesis::SessionSynthesis::new(synth,rate,output_conversion_memory)?;
    let output_conversion=synth.conversion_receipt();
    let normalized_plan=serde_json::to_value(synth.plan()).map_err(|e|e.to_string())?;
    let phrase_clock=expression.as_ref().map(|p|synth.dialogue_expression_timing(p)).unwrap_or(Value::Null);
    if expression_receipt.is_object()&&phrase_clock.is_object(){for key in ["actualAppliedSemanticPhraseCount","actualAppliedMeaningFocusCount","actualSourceCognitiveAppraisalPhraseCount","actualExpressionTrajectoryUsesSynthesizedSampleClock"]{expression_receipt[key]=phrase_clock[key].clone();}}
    let total_samples=synth.total_samples();let acoustic_mechanism_revision=synth.acoustic_mechanism_revision();
    let writer=if output_format=="wav_pcm16"{Some(WavPcm16Writer::new(Pcm16Format::new(rate,1)?,total_samples,MAX_READ_SAMPLES)?)}else{None};
    let header_bytes=writer.as_ref().map(|w|w.header().len());
    let mut s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;check(&slot)?;
    if s.synth.is_some(){return Err("E_CONFLICT: stop or close the current synthesis before replacement".into());}
    if s.pending_recognition.is_some(){return Err("E_ACCEPTANCE_STALE: confirmation required before speech".into());}
    check_recognition_lease(&s)?;
    s.input.cancel();if let Some(r)=&mut s.resampler{r.cancel();}
    if let Some(accepted)=&mut s.accepted{accepted.cancel();}s.accepted=None;s.pending_recognition=None;
    if let Some(scorer)=&mut s.scorer{scorer.invalidate("synthesis_replaced_input");}
    s.synth=Some(synth);s.language=lang;s.phase="generating";
    s.output_format=output_format;s.wav=writer;s.wav_header_pending=s.wav.is_some();s.wav_bytes=0;s.wav_complete=false;
    s.synthesis_started=Some(started);s.first_audio_us=None;s.generated_samples=0;
    let mut out=summary(handle,&slot,&s);out["voiceId"]=json!(if composite{"asterion.experimental.source-composite"}else if candidate_voice{"asterion.experimental.source-prosody"}else if candidate_articulation{"asterion.experimental.source-articulation"}else{"asterion.experimental.formant"});out["actualStreamingSourceProsodyCandidate"]=candidate_receipt;out["actualStreamingSourceArticulationCandidate"]=articulation_receipt;out["actualStreamingSourceCompositeCandidate"]=composite_receipt;
    out["sampleRate"]=json!(rate);out["channels"]=json!(1);out["characterVoice"]=json!(false);out["actualOriginalGeneratedOutputRateConversion"]=output_conversion;
    out["actualAppliedNativeDialogueExpression"]=expression_receipt;out["actualNativeExpressionPhraseClock"]=phrase_clock;out["pronunciation"]=normalized_plan;out["nativeAcousticMechanismRevision"]=json!(acoustic_mechanism_revision);out["sourcePhraseAndArticulatoryDynamicsUsed"]=json!(true);out["totalSamples"]=json!(total_samples);out["outputFormat"]=json!(output_format);
    if let Some(header_bytes)=header_bytes{out["headerBytes"]=json!(header_bytes);out["containerBytes"]=json!(header_bytes as u64+total_samples*2);}
    Ok(out)
}
fn validate_playback(q:&Value)->Result<Value,String>{
    let(handle,slot)=lookup(q)?;check(&slot)?;
    let s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;check(&slot)?;
    if s.synth.is_none() || !matches!(s.phase,"generating"|"generation_drained") || s.output_format!="pcm16" {
        return Err("E_STATE: no current PCM synthesis playback".into());
    }
    check_recognition_lease(&s)?;check(&slot)?;
    let mut out=summary(handle,&slot,&s);
    out["speechCurrent"]=json!(true);Ok(out)
}
// Host-native streaming transport uses one compact PCM16 byte encoding
// instead of thousands of JSON integer objects per audio quantum. The
// native audio clock, exact sample count and articulation remain unchanged.
/// Decode the same signed little-endian PCM stream without constructing a
/// JSON value per sample. Count, exact canonical padding and every original
/// interleaved sample remain checked before native clock/acoustic admission.
fn input_pcm(q:&Value)->Result<Vec<i16>,String>{
 const MAX:usize=32768;
 if q.get("pcmTransport").is_none(){
  if q.get("pcmBase64").is_some()||q.get("sampleCount").is_some(){return Err("E_TYPE: compact PCM requires explicit transport".into());}
  let raw=q["pcm"].as_array().ok_or("E_TYPE: signed PCM16 array required")?;
  if raw.len()>MAX{return Err("E_RESOURCE: PCM chunk exceeds 32768 interleaved samples".into());}
  return raw.iter().map(|v|v.as_i64().and_then(|n|i16::try_from(n).ok()).ok_or("E_TYPE: PCM sample outside signed 16-bit range".into())).collect();
 }
 if q["pcmTransport"]!="base64-le16"||q.get("pcm").is_some(){return Err("E_TYPE: one exact PCM16 transport required".into());}
 let count=q["sampleCount"].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("E_TYPE: exact interleaved PCM sampleCount required")?;
 if count>MAX{return Err("E_RESOURCE: PCM chunk exceeds 32768 interleaved samples".into());}
 let encoded=q["pcmBase64"].as_str().ok_or("E_TYPE: exact base64 PCM bytes required")?.as_bytes();let bytes=count*2;
 if encoded.len()!=bytes.div_ceil(3)*4{return Err("E_TYPE: compact PCM extent changed".into());}
 let value=|b:u8|match b{b'A'..=b'Z'=>Some(b-b'A'),b'a'..=b'z'=>Some(b-b'a'+26),b'0'..=b'9'=>Some(b-b'0'+52),b'+'=>Some(62),b'/'=>Some(63),_=>None};
 let mut pcm=Vec::<i16>::with_capacity(count);let mut pending=None;let mut written=0usize;
 let mut append=|b:u8|{if let Some(lo)=pending.take(){pcm.push(i16::from_le_bytes([lo,b]));}else{pending=Some(b);}written+=1;};
 for(i,chunk)in encoded.chunks_exact(4).enumerate(){
  let remaining=bytes-i*3;let width=remaining.min(3);
  let a=value(chunk[0]).ok_or("E_TYPE: invalid compact PCM alphabet")?;let b=value(chunk[1]).ok_or("E_TYPE: invalid compact PCM alphabet")?;
  append(a<<2|b>>4);
  if width==1{if chunk[2]!=b'='||chunk[3]!=b'='||b&15!=0{return Err("E_TYPE: noncanonical compact PCM final padding".into());}continue;}
  let c=value(chunk[2]).ok_or("E_TYPE: invalid compact PCM alphabet")?;append(b<<4|c>>2);
  if width==2{if chunk[3]!=b'='||c&3!=0{return Err("E_TYPE: noncanonical compact PCM final padding".into());}continue;}
  let d=value(chunk[3]).ok_or("E_TYPE: invalid compact PCM alphabet")?;append(c<<6|d);
 }
 drop(append);
 if written!=bytes||pending.is_some()||pcm.len()!=count{return Err("E_TYPE: compact PCM sample extent changed".into());}
 Ok(pcm)
}
fn compact_pcm(samples:&[i16])->String{
 const ALPHABET:&[u8;64]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
 let mut out=String::with_capacity(samples.len().saturating_mul(2).div_ceil(3).saturating_mul(4));let mut pending=[0u8;3];let mut len=0usize;
 let push=|out:&mut String,p:&[u8;3],n:usize|{let a=p[0];let b=if n>1{p[1]}else{0};let c=if n>2{p[2]}else{0};for v in [ALPHABET[(a>>2)as usize],ALPHABET[((a&3)<<4|b>>4)as usize],if n>1{ALPHABET[((b&15)<<2|c>>6)as usize]}else{b'='},if n>2{ALPHABET[(c&63)as usize]}else{b'='}]{out.push(v as char);}};
 for sample in samples{for byte in sample.to_le_bytes(){pending[len]=byte;len+=1;if len==3{push(&mut out,&pending,3);len=0;}}}if len>0{push(&mut out,&pending,len);}out
}
fn read_synthesis(q:&Value)->Result<Value,String>{
    let(handle,slot)=lookup(q)?;check(&slot)?;
    let max=bounded(q,"maxSamples",320,1,MAX_READ_SAMPLES as u64)? as usize;
    let mut s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;check(&slot)?;
    if let Some(selected)=q.get("outputFormat"){
        if selected.as_str()!=Some(s.output_format){return Err("E_CONFLICT: synthesis output format is fixed for this turn".into());}
    }
    check_recognition_lease(&s)?;
    let synth=s.synth.as_mut().ok_or("E_STATE: synthesis has not started")?;
    if max>synth.sample_rate() as usize/5{return Err("E_RESOURCE: PCM request exceeds the admitted 200 ms synthesis chunk".into());}
    let chunk=synth.next_chunk(max,&slot.stopped)?;
    check(&slot)?;check_recognition_lease(&s)?;
    let first=s.generated_samples;
    let first_byte=s.wav_bytes;
    let was_complete=s.wav_complete;
    let header_pending=s.wav_header_pending;
    let encoded=if let Some(writer)=&mut s.wav {
        let mut bytes=if header_pending{writer.header().to_vec()}else{Vec::new()};
        if !was_complete {
            bytes.extend(writer.push_i16(first,&chunk.samples,&slot.stopped)?);
            check(&slot)?;
            if chunk.finished{writer.finish()?;}
        }
        check(&slot)?;
        Some(bytes)
    }else{None};
    if !chunk.samples.is_empty()&&s.first_audio_us.is_none(){s.first_audio_us=s.synthesis_started.map(micros);}
    s.generated_samples=s.generated_samples.checked_add(chunk.samples.len() as u64).ok_or("E_RESOURCE: generated audio clock overflow")?;
    if let Some(bytes)=&encoded{s.wav_bytes=s.wav_bytes.checked_add(bytes.len()as u64).ok_or("E_RESOURCE: encoded WAVE byte clock overflow")?;
        s.wav_header_pending=false;if chunk.finished{s.wav_complete=true;}}
    if chunk.finished{s.phase="generation_drained";}
    if let Err(error)=check(&slot){
        // A final chunk encoded concurrently with Stop is not a completed
        // active container. Native byte accounting is encoding, not delivery.
        if let Some(writer)=&mut s.wav{writer.cancel();}s.wav_complete=false;
        return Err(error);
    }
    let mut out=summary(handle,&slot,&s);out["firstSample"]=json!(first);out["sampleCount"]=json!(chunk.samples.len());
    out["outputFormat"]=json!(s.output_format);
    if let Some(bytes)=encoded{out["wavBytes"]=json!(bytes);out["firstByte"]=json!(first_byte);out["wavComplete"]=json!(s.wav_complete);}
    else if q["pcmTransport"]=="base64-le16"{out["pcmBase64"]=json!(compact_pcm(&chunk.samples));out["pcmTransport"]=json!("base64-le16");}else{out["pcm"]=json!(chunk.samples);}
    out["finished"]=json!(chunk.finished);out["sampleRate"]=json!(chunk.sample_rate);out["channels"]=json!(1);
    out["phonemes"]=json!(chunk.phonemes);out["playbackVerified"]=json!(false);Ok(out)
}
