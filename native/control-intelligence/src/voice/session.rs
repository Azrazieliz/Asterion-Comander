//! Transient native audio sessions with cancellation published before acquiring
//! a worker lock. A retired handle is never reopened or silently restarted.
use super::{input::{InputBatch, InputConfig, PcmStream, EndpointEvent}, pronunciation, synthesis, recognition::{SpectralConfig,SpectralFrontend}};
use serde_json::{json, Value};
use std::{collections::BTreeMap, sync::{Arc, Mutex, OnceLock, atomic::{AtomicBool, AtomicU64, Ordering}}, time::Instant};

const MAX_SESSIONS: usize = 32;
const MAX_READ_SAMPLES: usize = 8192;
static NEXT_ID: AtomicU64 = AtomicU64::new(1);
static SESSIONS: OnceLock<Mutex<BTreeMap<u64, Arc<Slot>>>> = OnceLock::new();
struct Slot { epoch: u64, stopped: AtomicBool, state: Mutex<State> }
struct State {
    input: PcmStream,
    spectral: Option<SpectralFrontend>,
    synth: Option<synthesis::Synthesizer>,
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
        "en"|"en-US"|"en-GB"=>Ok("en".into()), "fr"|"fr-FR"=>Ok("fr".into()), "und"=>Ok("und".into()),
        _=>Err("E_UNSUPPORTED: explicit voice language must be en, fr, or und; no automatic detection is acquired".into())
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
fn micros(start:Instant)->u64{u64::try_from(start.elapsed().as_micros()).unwrap_or(u64::MAX)}
fn summary(handle:u64,slot:&Slot,s:&State)->Value{
    let st=s.input.stats();
    json!({"handle":handle,"epoch":slot.epoch,"phase":s.phase,"language":s.language,
        "microphoneControlledByHost":true,"recognitionAcquired":false,"transcript":null,
        "stopped":slot.stopped.load(Ordering::Acquire),"stopReason":s.stop_reason,
        "input":{"expectedSourceSample":st.expected_source_sample,"acceptedSourceSamples":st.accepted_source_samples,
            "missingSourceSamples":st.missing_source_samples,"emittedFrames":st.emitted_frames,
            "discardedSamples":st.discarded_samples,"activitySegments":st.activity_segments,
            "finished":st.finished,"cancelled":st.cancelled},
        "generation":{"generatedSamples":s.generated_samples,"firstAudioMicros":s.first_audio_us,
            "firstInputMicros":s.first_input_us,"synthesisIntelligibilityVerified":false},
        "retainsAudio":false})
}
fn batch_json(batch:InputBatch,spectral:Option<&SpectralFrontend>,slot:&Slot)->Result<Value,String>{
    let mut frames=Vec::with_capacity(batch.frames.len());
    for f in batch.frames {
        check(slot)?;
        let features=if f.complete {spectral.map(|frontend|frontend.extract(&f)).transpose()?}else{None};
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
    Ok(json!({"frames":frames,"events":events,"transcript":null,"interpretation":"acoustic-activity-only"}))
}
pub(super) fn execute(q:&Value)->Result<Value,String>{
    match q["operation"].as_str().unwrap_or("") {
        "voice.open"=>{
            let config=InputConfig{sample_rate:bounded(q,"sampleRate",16000,8000,96000)? as u32,
                channels:bounded(q,"channels",1,1,2)? as u16,
                frame_ms:bounded(q,"frameMs",20,5,100)? as u16,
                maximum_chunk_samples:32768,..InputConfig::default()};
            let language=language(q)?;
            let frame_samples=config.sample_rate as usize*config.frame_ms as usize/1000;
            let spectral=if q["includeFeatures"]==true {Some(SpectralFrontend::new(SpectralConfig{
                sample_rate:config.sample_rate,frame_samples,mel_bands:24.min(frame_samples/8).max(3),
                low_hz:80.0,high_hz:config.sample_rate as f64*0.475})?)}else{None};
            let input=PcmStream::new(config)?;
            let mut active=registry().lock().map_err(|_|"E_INTERNAL: voice registry")?;
            if active.len()>=MAX_SESSIONS{return Err("E_RESOURCE: close inactive native voice sessions before opening more".into());}
            let id=NEXT_ID.fetch_update(Ordering::AcqRel,Ordering::Acquire,|n|n.checked_add(1)).map_err(|_|"E_RESOURCE: voice session identifiers exhausted")?;
            let slot=Arc::new(Slot{epoch:id,stopped:AtomicBool::new(false),state:Mutex::new(State{input,spectral,synth:None,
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
            s.input.cancel();s.synth=None;
            s.phase=if q["reason"]=="interrupted"{"interrupted"}else{"stopped"};
            s.stop_reason=Some(q["reason"].as_str().unwrap_or(if close{"closed"}else{"owner_stop"}).chars().take(128).collect());
            let mut out=summary(handle,&slot,&s);out["closed"]=json!(close);Ok(out)
        },
        "voice.status"=>{let(handle,slot)=lookup(q)?;let s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;Ok(summary(handle,&slot,&s))},
        "voice.input"=>{
            let(handle,slot)=lookup(q)?;check(&slot)?;
            let first=u64_field(q,"firstSample")?;
            let raw=q["pcm"].as_array().ok_or("E_TYPE: signed PCM16 array required")?;
            if raw.len()>32768{return Err("E_RESOURCE: PCM chunk exceeds 32768 interleaved samples".into());}
            let pcm:Vec<i16>=raw.iter().map(|v|v.as_i64().and_then(|n|i16::try_from(n).ok()).ok_or("E_TYPE: PCM sample outside signed 16-bit range".into())).collect::<Result<_,String>>()?;
            let mut s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;check(&slot)?;
            if s.synth.is_some(){return Err("E_STATE: microphone PCM cannot share a synthesis turn without verified echo rejection; use a new authorized turn".into());}
            let batch=s.input.push_i16(first,&pcm)?;
            if !pcm.is_empty()&&s.first_input_us.is_none(){s.first_input_us=Some(micros(s.created));}
            check(&slot)?;
            let mut out=summary(handle,&slot,&s);out["audio"]=batch_json(batch,s.spectral.as_ref(),&slot)?;Ok(out)
        },
        "voice.finish"=>{
            let(handle,slot)=lookup(q)?;check(&slot)?;
            let mut s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;check(&slot)?;
            let batch=s.input.finish(q["truncated"].as_bool().unwrap_or(false))?;s.phase="input_finished";
            check(&slot)?;let mut out=summary(handle,&slot,&s);out["audio"]=batch_json(batch,s.spectral.as_ref(),&slot)?;
            out["recognitionStatus"]=json!(if s.input.stats().activity_segments>0{"acoustic_scoring_not_acquired"}else{"no_acoustic_activity"});Ok(out)
        },
        "voice.synthesis.start"=>start_synthesis(q),
        "voice.synthesis.read"=>read_synthesis(q),
        "voice.pronunciation"=>{
            let text=q["text"].as_str().ok_or("E_TYPE: pronunciation text required")?;
            if text.len()>16384{return Err("E_RESOURCE: pronunciation turn exceeds 16384 UTF-8 bytes".into());}
            let selected=match language(q)?.as_str(){"en"=>pronunciation::Language::English,"fr"=>pronunciation::Language::French,_=>return Err("E_UNAVAILABLE: explicit pronunciation language required".into())};
            serde_json::to_value(pronunciation::plan(text,selected)?).map_err(|e|e.to_string())
        },
        _=>Err("E_UNSUPPORTED: native voice operation".into())
    }
}
fn start_synthesis(q:&Value)->Result<Value,String>{
    let started=Instant::now();
    let(handle,slot)=lookup(q)?;check(&slot)?;
    if q["allowExperimental"]!=true||q["voiceId"]!="asterion.experimental.formant"{
        return Err("E_UNAVAILABLE: no authorized Character voice is bound; explicit experimental generic synthesis selection is required".into());
    }
    if q.get("characterId").is_some()||q.get("speakerId").is_some(){return Err("E_PERMISSION: experimental synthesis cannot claim a Character or real-speaker identity".into());}
    let text=q["text"].as_str().ok_or("E_TYPE: synthesis text required")?;
    if text.len()>16384{return Err("E_RESOURCE: synthesis text exceeds the admitted 16384-byte turn".into());}
    let lang=language(q)?;
    let selected=match lang.as_str(){"en"=>pronunciation::Language::English,"fr"=>pronunciation::Language::French,_=>return Err("E_UNAVAILABLE: synthesis needs explicit en or fr; language detection is not acquired".into())};
    let rate=bounded(q,"sampleRate",16000,8000,48000)? as u32;
    let plan=pronunciation::plan(text,selected)?;
    let synth=synthesis::Synthesizer::new(plan,rate)?;
    let normalized_plan=serde_json::to_value(synth.plan()).map_err(|e|e.to_string())?;
    let total_samples=synth.total_samples();
    let mut s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;check(&slot)?;
    if s.synth.is_some(){return Err("E_CONFLICT: stop or close the current synthesis before replacement".into());}
    s.input.cancel();s.synth=Some(synth);s.language=lang;s.phase="generating";
    s.synthesis_started=Some(started);s.first_audio_us=None;s.generated_samples=0;
    let mut out=summary(handle,&slot,&s);out["voiceId"]=json!("asterion.experimental.formant");
    out["sampleRate"]=json!(rate);out["channels"]=json!(1);out["characterVoice"]=json!(false);
    out["pronunciation"]=normalized_plan;out["totalSamples"]=json!(total_samples);Ok(out)
}
fn read_synthesis(q:&Value)->Result<Value,String>{
    let(handle,slot)=lookup(q)?;check(&slot)?;
    let max=bounded(q,"maxSamples",320,1,MAX_READ_SAMPLES as u64)? as usize;
    let mut s=slot.state.lock().map_err(|_|"E_INTERNAL: voice state")?;check(&slot)?;
    let synth=s.synth.as_mut().ok_or("E_STATE: synthesis has not started")?;
    if max>synth.sample_rate() as usize/5{return Err("E_RESOURCE: PCM request exceeds the admitted 200 ms synthesis chunk".into());}
    let chunk=synth.next_chunk(max,&slot.stopped)?;
    check(&slot)?;
    if !chunk.samples.is_empty()&&s.first_audio_us.is_none(){s.first_audio_us=s.synthesis_started.map(micros);}
    let first=s.generated_samples;s.generated_samples=s.generated_samples.checked_add(chunk.samples.len() as u64).ok_or("E_RESOURCE: generated audio clock overflow")?;
    if chunk.finished{s.phase="generation_drained";}
    let mut out=summary(handle,&slot,&s);out["pcm"]=json!(chunk.samples);out["firstSample"]=json!(first);
    out["finished"]=json!(chunk.finished);out["sampleRate"]=json!(chunk.sample_rate);out["channels"]=json!(1);
    out["phonemes"]=json!(chunk.phonemes);out["playbackVerified"]=json!(false);Ok(out)
}
