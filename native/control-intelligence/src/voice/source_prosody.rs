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
pub(super) struct CandidateContour{pub profile:ProsodyProfile,pub profile_sha:String,pub calibration_sha:String,pub fit_plan_sha:String,pub learn_pitch:bool,pub learn_gain:bool}
pub(super) fn admission(q:&Value)->Result<CandidateContour,String>{
 let raw=q["profileJson"].as_str().filter(|x|!x.is_empty()&&x.len()<48<<10).ok_or("E_PROSODY_SOURCE: bounded exact profile JSON required")?;
 let digest=scorer::sha256(raw.as_bytes());if q["profileSha256"].as_str()!=Some(digest.as_str()){return Err("E_PROSODY_SOURCE: exact profile pin required".into());}
 let value:Value=serde_json::from_str(raw).map_err(|e|e.to_string())?;let profile=read_profile(&value)?;
 // Distinct independently observed contour axes compete against the
 // incumbent. A regression in pitch cannot displace the existing pitch
 // simply because the fitted gain contour improved.
 let calibration_raw=q["calibrationJson"].as_str().filter(|x|!x.is_empty()&&x.len()<48<<10).ok_or("E_PROSODY_SOURCE: exact independent calibration required")?;
 let calibration_pin=scorer::sha256(calibration_raw.as_bytes());
 if q["calibrationSha256"].as_str()!=Some(calibration_pin.as_str()){return Err("E_PROSODY_SOURCE: changed contour calibration pin".into());}
 let calibration:Value=serde_json::from_str(calibration_raw).map_err(|e|e.to_string())?;
 let measured=&calibration["actualComparison"];
 if calibration["schema"]!="asterion.control.source-relative-prosody-independent-calibration/1"||calibration["candidateProfileSha256"]!=digest||calibration["exactFitGroupDisjoint"]!=true||
   !pin(&calibration["originalCalibrationManifestSha256"])||!pin(&calibration["nativeAssessorSha256"])||calibration["heldEvaluationOpened"]!=false||calibration["activationAuthorized"]!=false||measured["weightsUpdated"]!=false||
   measured["observedCalibrationUtterances"].as_u64().unwrap_or(0)<32||measured["actualPitchBins"].as_u64().unwrap_or(0)<32||measured["actualGainBins"].as_u64().unwrap_or(0)<32{return Err("E_PROSODY_SOURCE: actual separate original contour measurement required".into());}
 let improved=|a:&str,b:&str|->Result<bool,String>{
  let x=measured[a].as_f64().filter(|v|v.is_finite()&&*v>=0.).ok_or("E_PROSODY_SOURCE: missing candidate error")?;
  let y=measured[b].as_f64().filter(|v|v.is_finite()&&*v>=0.).ok_or("E_PROSODY_SOURCE: missing prior error")?;Ok(x<y)
 };
 let learn_pitch=improved("learnedLogPitchMeanAbsoluteError","manualLogPitchMeanAbsoluteError")?;
 let learn_gain=improved("learnedLogGainMeanAbsoluteError","manualLogGainMeanAbsoluteError")?;
 if !learn_pitch&&!learn_gain{return Err("E_PROSODY_SOURCE: no measured contour component improved; retain existing synthesizer".into());}
 Ok(CandidateContour{profile,profile_sha:digest,calibration_sha:calibration_pin,fit_plan_sha:value["fitPlanSha256"].as_str().unwrap_or("").into(),learn_pitch,learn_gain})
}
pub(super) fn host_render(q:&Value)->Result<Value,String>{
 if q["voiceId"]!="asterion.experimental.source-prosody"||q.get("characterId").is_some()||q.get("speakerId").is_some(){return Err("E_PERMISSION: explicit generic experimental prosody candidate required".into());}
 let admitted=admission(q)?;let profile=admitted.profile;let digest=admitted.profile_sha;let calibration_pin=admitted.calibration_sha;let learn_pitch=admitted.learn_pitch;let learn_gain=admitted.learn_gain;
 let text=q["text"].as_str().filter(|x|!x.is_empty()&&x.len()<=512).ok_or("E_PROSODY_SOURCE: bounded original utterance")?;
 let language=pronunciation::Language::parse(q["language"].as_str().unwrap_or("en"))?;
 let pitch=q["genericPitchHz"].as_f64().filter(|p|p.is_finite()&&(80.0..=250.0).contains(p)).ok_or("E_PROSODY_SOURCE: explicit neutral candidate pitch")?;
 let plan=pronunciation::plan(text,language)?;let(mut synth,actual_pitch,actual_gain)=Synthesizer::with_source_prosody(plan,SynthesisOptions{pitch_hz:pitch,maximum_duration_ms:60_000,..SynthesisOptions::default()},&profile,learn_pitch,learn_gain)?;
 let sample_count=synth.total_samples();let mut pcm=Vec::with_capacity(sample_count as usize);let stop=AtomicBool::new(false);
 while !synth.finished(){let chunk=synth.next_chunk(3200,&stop)?;pcm.extend(chunk.samples);}
 let bytes=pcm.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.native-source-prosody-render/1","originalTextSha256":scorer::sha256(text.as_bytes()),"profileSha256":digest,"fitPlanSha256":admitted.fit_plan_sha,"actualProfileUtterances":profile.observed_utterances,"actualVoicedSourceUtterances":profile.accepted_voiced_utterances,"actualSourceWindows":profile.observed_windows,"nativeSampleRate":synth.sample_rate(),"actualNativeSamples":sample_count,"candidatePcm":pcm,"pcmSha256":scorer::sha256(&bytes),"genericPitchHz":pitch,"sourceRelativeContourUsed":true,"sourceProsodyPitchContourApplied":actual_pitch,"sourceProsodyGainContourApplied":actual_gain,"baselineRetainedForUnimprovedAxis":true,"actualContourCalibrationSha256":calibration_pin,"originalAudioReplayed":false,"characterVoiceAccepted":false,"speechIntelligibilityEstablished":false,"activationAuthorized":false,"captureOrPlaybackAuthorized":false}))
}
