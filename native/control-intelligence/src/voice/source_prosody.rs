//! Candidate-only source-relative prosody rendering. Retains the existing
//! generic pronunciation/synthesis engine and explicit trusted host boundary.
use super::{pronunciation::{self},scorer,source_prosody_profile::{Bin,ProsodyProfile,BINS},synthesis::{Synthesizer,SynthesisOptions}};
use serde_json::{json,Value};use std::sync::atomic::AtomicBool;

fn pin(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|c|c.is_ascii_digit()||matches!(c,b'a'..=b'f')))}
fn read_profile(v:&Value)->Result<ProsodyProfile,String>{
 if v["schema"]!="asterion.control.original-source-relative-prosody/1"||!pin(&v["fitPlanSha256"])||!pin(&v["nativeAcquisitionExecutableSha256"])||!pin(&v["originalFitSourceInventorySha256"])||
  v["heldEvaluationOpened"]!=false||v["heldCalibrationOpened"]!=false||v["activationAuthorized"]!=false||v["individualSpeakerPitchRetained"]!=false||v["originalAudioReplayed"]!=false||
  v["actualSourceGroupCount"].as_u64().unwrap_or(0)<2{return Err("E_PROSODY_SOURCE: pinned generic fit-only profile required".into());}
 let row=&v["profile"];let bins=row["bins"].as_array().filter(|x|x.len()==BINS).ok_or("E_PROSODY_SOURCE: exact contour extent")?;
 let count=|v:&Value|v.as_u64().ok_or("E_PROSODY_SOURCE: missing original observation count".to_owned());
 let num=|v:&Value|v.as_f64().filter(|v|v.is_finite()).ok_or("E_PROSODY_SOURCE: invalid contour statistic".to_owned());
 let mut parsed: [Bin;BINS]=std::array::from_fn(|_|Bin::default());
 for(i,b)in bins.iter().enumerate(){parsed[i]=Bin{utterances:count(&b["utterances"])?,voiced_utterances:count(&b["voicedUtterances"])?,log_pitch:num(&b["logRelativePitch"])?,log_gain:num(&b["logRelativeGain"])?,voiced_fraction:num(&b["voicedFraction"])?};}
 let p=ProsodyProfile{observed_utterances:count(&row["observedUtterances"])?,accepted_voiced_utterances:count(&row["acceptedVoicedUtterances"])?,observed_windows:count(&row["observedWindows"])?,bins:parsed};p.validate()?;Ok(p)
}
pub(super) fn host_render(q:&Value)->Result<Value,String>{
 if q["voiceId"]!="asterion.experimental.source-prosody"||q.get("characterId").is_some()||q.get("speakerId").is_some(){return Err("E_PERMISSION: explicit generic experimental prosody candidate required".into());}
 let raw=q["profileJson"].as_str().filter(|x|!x.is_empty()&&x.len()<48<<10).ok_or("E_PROSODY_SOURCE: bounded exact profile JSON required")?;
 let digest=scorer::sha256(raw.as_bytes());if q["profileSha256"].as_str()!=Some(digest.as_str()){return Err("E_PROSODY_SOURCE: exact profile pin required".into());}
 let value:Value=serde_json::from_str(raw).map_err(|e|e.to_string())?;let profile=read_profile(&value)?;
 let text=q["text"].as_str().filter(|x|!x.is_empty()&&x.len()<=512).ok_or("E_PROSODY_SOURCE: bounded original utterance")?;
 let language=pronunciation::Language::parse(q["language"].as_str().unwrap_or("en"))?;
 let pitch=q["genericPitchHz"].as_f64().filter(|p|p.is_finite()&&(80.0..=250.0).contains(p)).ok_or("E_PROSODY_SOURCE: explicit neutral candidate pitch")?;
 let plan=pronunciation::plan(text,language)?;let mut synth=Synthesizer::with_source_prosody(plan,SynthesisOptions{pitch_hz:pitch,maximum_duration_ms:60_000,..SynthesisOptions::default()},&profile)?;
 let sample_count=synth.total_samples();let mut pcm=Vec::with_capacity(sample_count as usize);let stop=AtomicBool::new(false);
 while !synth.finished(){let chunk=synth.next_chunk(3200,&stop)?;pcm.extend(chunk.samples);}
 let bytes=pcm.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.native-source-prosody-render/1","originalTextSha256":scorer::sha256(text.as_bytes()),"profileSha256":digest,"fitPlanSha256":value["fitPlanSha256"],"actualProfileUtterances":profile.observed_utterances,"actualVoicedSourceUtterances":profile.accepted_voiced_utterances,"actualSourceWindows":profile.observed_windows,"nativeSampleRate":synth.sample_rate(),"actualNativeSamples":sample_count,"candidatePcm":pcm,"pcmSha256":scorer::sha256(&bytes),"genericPitchHz":pitch,"sourceRelativeContourUsed":true,"originalAudioReplayed":false,"characterVoiceAccepted":false,"speechIntelligibilityEstablished":false,"activationAuthorized":false,"captureOrPlaybackAuthorized":false}))
}
