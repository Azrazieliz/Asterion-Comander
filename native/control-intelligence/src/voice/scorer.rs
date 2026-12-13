//! Original, evidence-fitted acoustic symbol producer. The admitted profile is
//! deliberately not WP09's waveform/phone alignment model: it consumes the exact
//! native 16 kHz, 320-sample log-Mel frames and emits Unicode-scalar CTC scores.
//! Fitting is incremental sufficient-statistic estimation from explicitly aligned
//! authorized PCM. A fitted candidate is NOT a qualified recognizer. Only the
//! dedicated host development boundary can evaluate it; no built-in weights exist.
use super::{decoder::{CtcDecoder, DecoderConfig, DecoderLanguage, DecodedHypothesis, HypothesisState},
    input::{AudioFrame, InputConfig, PcmStream}, recognition::{AcousticFeatures, SpectralConfig, SpectralFrontend}};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

pub const SCHEMA: &str = "asterion.control.acoustic-symbol-statistics/1";
pub const MECHANISM: &str = "asterion.native.logmel-diagonal-symbol-distance/1";
pub const FRAME_SAMPLES: usize = 320;
pub const BANDS: usize = 24;
pub const MAX_ARTIFACT_BYTES: usize = 524_288;
const MAX_FRAMES: usize = 30_000;
const MAX_RECORDINGS: usize = 512;

pub fn sha256(bytes: &[u8]) -> String { format!("{:x}", Sha256::digest(bytes)) }
pub fn pcm_sha256(pcm: &[i16]) -> String {
    let mut sha = Sha256::new();
    for sample in pcm { sha.update(sample.to_le_bytes()); }
    format!("{:x}", sha.finalize())
}
fn digest<T: Serialize>(value: &T) -> Result<String, String> {
    Ok(sha256(&serde_json::to_vec(value).map_err(|e| e.to_string())?))
}
fn valid_hash(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}
fn identifier(value: &str) -> bool { !value.trim().is_empty() && value.len() <= 512 && !value.chars().any(char::is_control) }

/// Hashes identify numerical semantics, not just array dimensions. Changing the
/// window/FFT/log floor/normalization or frame origin requires a new profile.
pub fn frontend_contract() -> Value {
    json!({"schema":"asterion.control.acoustic-frontend/1", "sampleRate":16000,
        "channels":1,"sampleFormat":"signed-pcm16-le-div32768", "frameSamples":320,
        "hopSamples":320,"frameOrigin":"first-observed-analysis-sample",
        "window":"symmetric-hann-dc-removed","fftSize":512,"power":"one-sided-window-energy-normalized",
        "melBands":24,"melScale":"htk-2595-log10","lowHz":80,"highHz":7600,
        "log":"natural","energyFloor":1e-20,"padding":"none",
        "labelKind":"unicode-scalar-ctc","blankIndex":0})
}
pub fn frontend_sha256() -> String { digest(&frontend_contract()).expect("fixed JSON") }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Evidence {
    pub id: String,
    pub source_root: String,
    pub source_sha256: String,
    pub pcm_sha256: String,
    pub transcript_sha256: String,
    pub alignment_sha256: String,
    pub speaker_id: String,
    pub source_group: String,
    pub permission_id: String,
    pub permitted_use: String,
    pub kind: String,
    /// Bounds in the original prepared 16 kHz mono source. No relabeled clock.
    pub start_sample: u64,
    pub end_sample: u64,
}
impl Evidence {
    pub fn validate(&self, use_: &str) -> Result<(), String> {
        if [&self.id,&self.source_root,&self.speaker_id,&self.source_group,&self.permission_id]
            .iter().any(|s| !identifier(s)) || [&self.source_sha256,&self.pcm_sha256,
                &self.transcript_sha256,&self.alignment_sha256].iter().any(|s| !valid_hash(s))
            || self.permitted_use != use_ || !["human", "synthetic_engineering"].contains(&self.kind.as_str())
            || self.end_sample <= self.start_sample || self.end_sample-self.start_sample > 128_000 {
            return Err("E_ACOUSTIC_EVIDENCE: exact source, speaker, permission, purpose, hashes and bounded sample interval required".into());
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ClassStatistics { pub count: u64, pub mean: Vec<f64>, pub m2: Vec<f64> }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Artifact {
    pub schema: String,
    pub mechanism: String,
    pub language: String,
    pub frontend: Value,
    pub frontend_sha256: String,
    pub vocabulary: Vec<String>,
    pub vocabulary_sha256: String,
    pub evidence: Vec<Evidence>,
    pub evidence_sha256: String,
    pub statistics: Vec<ClassStatistics>,
    pub state: String,
    /// Engineering defaults. These are not empirical probability calibration.
    pub variance_floor: f64,
    pub maximum_mean_squared_distance: f64,
    pub minimum_score_margin: f64,
}
impl Artifact {
    pub fn from_json(text: &str, expected_sha256: &str) -> Result<Self, String> {
        if text.len() > MAX_ARTIFACT_BYTES { return Err("E_RESOURCE: acoustic artifact exceeds 512 KiB".into()); }
        if !valid_hash(expected_sha256) || sha256(text.as_bytes()) != expected_sha256 {
            return Err("E_ACOUSTIC_HASH: artifact does not match the host's exact byte pin".into());
        }
        let value: Self = serde_json::from_str(text).map_err(|e| format!("E_ACOUSTIC_ARTIFACT: {e}"))?;
        value.validate()?;
        Ok(value)
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != SCHEMA || self.mechanism != MECHANISM || self.frontend != frontend_contract()
            || self.frontend_sha256 != frontend_sha256() || !["en", "fr"].contains(&self.language.as_str()) {
            return Err("E_ACOUSTIC_PROFILE: incompatible mechanism, front end, frame clock or declared language".into());
        }
        validate_vocabulary(&self.vocabulary)?;
        if self.vocabulary_sha256 != digest(&self.vocabulary)? || self.evidence_sha256 != digest(&self.evidence)? {
            return Err("E_ACOUSTIC_HASH: vocabulary or evidence binding changed".into());
        }
        if self.evidence.is_empty() || self.evidence.len() > MAX_RECORDINGS {
            return Err("E_ACOUSTIC_EVIDENCE: bounded nonempty fit provenance required".into());
        }
        let mut ids = BTreeSet::new();
        for (i, row) in self.evidence.iter().enumerate() {
            row.validate("fit")?;
            if !ids.insert(&row.id) || row.kind != self.evidence[0].kind {
                return Err("E_ACOUSTIC_EVIDENCE: duplicate evidence or mixed human/synthetic fitting".into());
            }
            for prior in &self.evidence[..i] {
                if row.pcm_sha256 == prior.pcm_sha256 || (row.source_sha256 == prior.source_sha256
                    && row.start_sample < prior.end_sample && prior.start_sample < row.end_sample) {
                    return Err("E_ACOUSTIC_EVIDENCE: duplicated PCM or overlapping source fit windows".into());
                }
            }
        }
        if self.statistics.len() != self.vocabulary.len() || self.statistics.iter().any(|s|
            s.count > 10_000_000 || s.mean.len() != BANDS || s.m2.len() != BANDS
            || s.mean.iter().any(|x| !x.is_finite() || x.abs() > 100.0)
            || s.m2.iter().any(|x| !x.is_finite() || *x < 0.0 || *x > 1e12)
            || (s.count==0 && s.mean.iter().any(|x|*x!=0.0))
            || (s.count<=1 && s.m2.iter().any(|x|*x!=0.0))) {
            return Err("E_ACOUSTIC_PARAMETERS: bounded finite class statistics required".into());
        }
        let observed: u64 = self.statistics.iter().map(|s| s.count).sum();
        let supported: u64 = self.evidence.iter().map(|e| (e.end_sample-e.start_sample)/FRAME_SAMPLES as u64).sum();
        if observed != supported || self.evidence.iter().any(|e| (e.end_sample-e.start_sample)%FRAME_SAMPLES as u64 != 0)
            || self.state != if self.statistics.iter().all(|s| s.count >= 2) {"fitted_unaccepted"} else {"accumulating_unaccepted"}
            || self.variance_floor != 1.0 || self.maximum_mean_squared_distance != 16.0 || self.minimum_score_margin != 0.5 {
            return Err("E_ACOUSTIC_PARAMETERS: evidence extent, fitting state or versioned scoring policy mismatch".into());
        }
        Ok(())
    }
    pub fn json(&self) -> Result<String, String> { serde_json::to_string(self).map_err(|e| e.to_string()) }
    pub fn ensure_independent(&self, row: &Evidence) -> Result<(), String> {
        row.validate("evaluation")?;
        if self.evidence.iter().any(|fit| fit.source_sha256 == row.source_sha256 || fit.pcm_sha256 == row.pcm_sha256
            || fit.source_root == row.source_root || fit.source_group == row.source_group || fit.speaker_id == row.speaker_id) {
            return Err("E_EVIDENCE_LEAKAGE: evaluation must hold back original sources, source groups and speakers".into());
        }
        if row.kind != self.evidence[0].kind { return Err("E_ACOUSTIC_EVIDENCE: synthetic fit cannot become a human-speech evaluation".into()); }
        Ok(())
    }
}
fn validate_vocabulary(v: &[String]) -> Result<(), String> {
    if v.len() < 2 || v.len() > 256 || !v[0].is_empty() || v.iter().skip(1).any(|s|
        s.chars().count() != 1 || s.chars().any(|c| c.is_control()))
        || v.iter().collect::<BTreeSet<_>>().len() != v.len() {
        return Err("E_ACOUSTIC_VOCABULARY: unique Unicode scalar symbols, one empty blank, no phone/word inventory required".into());
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct FitRecording { pub evidence: Evidence, pub pcm: Vec<i16>, pub labels: Vec<usize>, pub transcript: String }
/// One bounded recording per call makes the fitter usable with arbitrarily many
/// admitted chunks without putting an entire corpus through one JNI request.
pub fn fit(previous: Option<Artifact>, language: &str, vocabulary: Vec<String>, row: FitRecording) -> Result<Artifact, String> {
    row.evidence.validate("fit")?;
    validate_vocabulary(&vocabulary)?;
    if !["en", "fr"].contains(&language) || row.pcm.is_empty() || row.pcm.len() > 128_000
        || row.pcm.len()%FRAME_SAMPLES != 0 || row.labels.len() != row.pcm.len()/FRAME_SAMPLES
        || row.evidence.end_sample-row.evidence.start_sample != row.pcm.len() as u64
        || row.labels.iter().any(|n| *n >= vocabulary.len()) {
        return Err("E_ACOUSTIC_ALIGNMENT: complete 16 kHz mono 320-sample frames and one exact scalar-CTC label per frame required".into());
    }
    if pcm_sha256(&row.pcm) != row.evidence.pcm_sha256 || sha256(row.transcript.as_bytes()) != row.evidence.transcript_sha256
        || digest(&row.labels)? != row.evidence.alignment_sha256 {
        return Err("E_ACOUSTIC_HASH: PCM, literal transcript or alignment changed after evidence admission".into());
    }
    let mut last = None;
    let aligned: String = row.labels.iter().filter_map(|n| {
        let new = *n != 0 && last != Some(*n); last = Some(*n);
        new.then_some(vocabulary[*n].as_str())
    }).collect();
    if aligned != row.transcript { return Err("E_ACOUSTIC_ALIGNMENT: frame labels do not collapse to the exact authorized transcript".into()); }
    let mut model = match previous {
        Some(model) => { model.validate()?;
            if model.language != language || model.vocabulary != vocabulary { return Err("E_ACOUSTIC_PROFILE: incremental fit cannot change language or label meanings".into()); }
            model
        },
        None => Artifact { schema:SCHEMA.into(),mechanism:MECHANISM.into(),language:language.into(),
            frontend:frontend_contract(),frontend_sha256:frontend_sha256(),vocabulary_sha256:digest(&vocabulary)?,
            statistics:vocabulary.iter().map(|_|ClassStatistics{count:0,mean:vec![0.0;BANDS],m2:vec![0.0;BANDS]}).collect(),
            vocabulary,evidence:vec![],evidence_sha256:String::new(),state:"accumulating_unaccepted".into(),
            variance_floor:1.0,maximum_mean_squared_distance:16.0,minimum_score_margin:0.5 },
    };
    model.evidence.push(row.evidence);
    model.evidence_sha256 = digest(&model.evidence)?;
    // Validate duplicate/source rules before expensive work. Count validation is
    // repeated after fitting; a rejected call never mutates an earlier artifact.
    if model.evidence.len()>MAX_RECORDINGS { return Err("E_RESOURCE: fit provenance extent exceeded".into()); }
    let mut input = PcmStream::new(InputConfig::default())?;
    let frontend = SpectralFrontend::new(SpectralConfig::default())?;
    let frames = input.push_i16(0, &row.pcm)?.frames;
    for (frame, symbol) in frames.iter().zip(row.labels) {
        let features = frontend.extract(frame)?;
        let stats = &mut model.statistics[symbol];
        stats.count += 1;
        for (i, x) in features.log_mel.iter().enumerate() {
            let delta = x-stats.mean[i]; stats.mean[i] += delta/stats.count as f64;
            stats.m2[i] += delta*(x-stats.mean[i]);
        }
    }
    model.state = if model.statistics.iter().all(|s|s.count>=2){"fitted_unaccepted"}else{"accumulating_unaccepted"}.into();
    model.validate()?;
    if model.json()?.len()>MAX_ARTIFACT_BYTES{return Err("E_RESOURCE: fit artifact exceeds admission extent".into());}
    Ok(model)
}

pub struct AlignedScorer {
    model: Artifact,
    artifact_sha256: String,
    decoder: Option<CtcDecoder>,
    expected_sample: Option<u64>,
    frames: u64,
    unsupported_frames: u64,
    has_activity: bool,
    failure: Option<&'static str>,
    finished: bool,
}
impl AlignedScorer {
    pub fn from_binding(binding:&Binding, language:&str, rate:u32, frame_samples:usize)->Result<Self,String>{
        Self::new(binding.load()?,binding.artifact_sha256.clone(),language,rate,frame_samples)
    }
    fn new(model: Artifact, artifact_sha256: String, language: &str, rate: u32, frame_samples: usize) -> Result<Self,String> {
        model.validate()?;
        if model.state != "fitted_unaccepted" || model.language != language || rate != 16000 || frame_samples != FRAME_SAMPLES {
            return Err("E_ACOUSTIC_PROFILE: fit coverage, language, front end or 320-sample clock is incompatible".into());
        }
        // The serialized artifact is pinned before construction; it has no path,
        // network loader, ambient model, or text supplied beside recognition.
        Ok(Self{model,artifact_sha256,decoder:None,expected_sample:None,frames:0,unsupported_frames:0,
            has_activity:false,failure:None,finished:false})
    }
    pub fn invalidate(&mut self, reason: &'static str) {
        self.failure = Some(reason);
        if let Some(decoder)=&mut self.decoder{decoder.cancel();}
    }
    pub fn observe(&mut self, frame: &AudioFrame, features: &AcousticFeatures) -> Result<(),String> {
        if self.finished { return Err("E_ACOUSTIC_CLOSED: scorer already finalized".into()); }
        if self.failure.is_some(){ return Ok(()); }
        if !frame.complete || !features.complete || frame.samples.len()!=FRAME_SAMPLES
            || features.log_mel.len()!=BANDS || features.fft_size!=512
            || features.start_sample!=frame.start_sample || features.end_sample!=frame.end_sample
            || frame.end_sample.checked_sub(frame.start_sample)!=Some(FRAME_SAMPLES as u64)
            || features.log_mel.iter().any(|x|!x.is_finite()) {
            self.invalidate("incomplete_or_incompatible_frame"); return Ok(());
        }
        if self.expected_sample.is_some_and(|expected| expected!=frame.start_sample) {
            self.invalidate("analysis_clock_discontinuity"); return Ok(());
        }
        if self.frames>=MAX_FRAMES as u64 { self.invalidate("scoring_frame_limit");return Ok(()); }
        if self.decoder.is_none() {
            self.decoder=Some(CtcDecoder::new(self.model.vocabulary.clone(),DecoderConfig{
                start_sample:frame.start_sample,minimum_margin:self.model.minimum_score_margin,maximum_frames:MAX_FRAMES,
                language:if self.model.language=="en"{DecoderLanguage::English}else{DecoderLanguage::French},..DecoderConfig::default()})?);
        }
        let mut scores=Vec::with_capacity(self.model.statistics.len());
        let mut nearest=f64::INFINITY;
        for stats in &self.model.statistics {
            let distance: f64=features.log_mel.iter().enumerate().map(|(i,x)| {
                let variance=(stats.m2[i]/(stats.count-1)as f64).max(self.model.variance_floor);
                (x-stats.mean[i]).powi(2)/variance
            }).sum::<f64>()/BANDS as f64;
            nearest=nearest.min(distance);scores.push(-distance);
        }
        self.has_activity |= frame.candidate_activity;
        // Unknown acoustics are unknown intervals, not a manufactured blank.
        if nearest>self.model.maximum_mean_squared_distance || frame.clipped_samples>0 {
            scores.fill(0.0);self.unsupported_frames+=1;
        }
        self.decoder.as_mut().unwrap().push(self.frames,&[scores])?;
        self.frames+=1;self.expected_sample=Some(frame.end_sample);Ok(())
    }
    pub fn finish(&mut self, truncated: bool) -> Result<(),String> {
        if self.finished {return Err("E_ACOUSTIC_CLOSED: scorer already finalized".into());}
        if truncated {self.invalidate("truncated_input");}
        if !self.has_activity {self.invalidate("no_acoustic_activity");}
        if self.failure.is_none() && self.unsupported_frames>0 {self.invalidate("unsupported_acoustics");}
        if self.failure.is_none() && self.candidate().is_some_and(|h|h.uncertain_frames>0) {
            self.invalidate("ambiguous_acoustics");
        }
        if self.failure.is_none() {if let Some(decoder)=&mut self.decoder{decoder.finish(false)?;}}
        self.finished=true;Ok(())
    }
    pub fn candidate(&self)->Option<DecodedHypothesis>{self.decoder.as_ref().map(CtcDecoder::hypothesis)}
    pub fn receipt(&self)->Value {
        let candidate=self.candidate();
        let final_text=candidate.as_ref().filter(|h|h.state==HypothesisState::Final && self.failure.is_none()).and_then(|h|h.final_text.clone());
        let spans=candidate.as_ref().map(|h|h.spans.iter().map(|s|json!({"token":s.token,"startSample":s.start_sample,
            "endSample":s.end_sample,"minimumMargin":s.minimum_margin,"stable":s.stable})).collect::<Vec<_>>()).unwrap_or_default();
        json!({"schema":"asterion.control.acoustic-candidate/1","artifactSha256":self.artifact_sha256,
            "frontendSha256":self.model.frontend_sha256,"vocabularySha256":self.model.vocabulary_sha256,
            "evidenceSha256":self.model.evidence_sha256,"language":self.model.language,"sampleRate":16000,
            "samplesPerFrame":320,"observedFrames":self.frames,"unsupportedFrames":self.unsupported_frames,
            "uncertainFrames":candidate.as_ref().map(|h|h.uncertain_frames).unwrap_or(0),
            "partialHypothesis":candidate.as_ref().filter(|_|self.failure.is_none()).map(|h|h.text.clone()),
            "finalHypothesis":final_text,"spans":spans,"abstention":self.failure,
            "finished":self.finished,"purpose":"development_evaluation","recognitionAcquired":false,
            "evidenceKind":self.model.evidence[0].kind,"empiricalAcceptance":"pending_independent_human_evaluation",
            "confidenceCalibrated":false})
    }
}

/// Distinct artifact schemas never reinterpret phone labels, model clocks or
/// frame-aligned labels as whole-utterance supervision.
pub enum Scorer { Aligned(AlignedScorer), Sequence(super::sequence::Scorer) }
impl Scorer {
    pub fn from_binding(binding:&Binding,language:&str,rate:u32,frame:usize)->Result<Self,String>{
        if binding.artifact_json.len()>MAX_ARTIFACT_BYTES || !valid_hash(&binding.artifact_sha256)
            || sha256(binding.artifact_json.as_bytes())!=binding.artifact_sha256 {
            return Err("E_ACOUSTIC_HASH: exact bounded artifact bytes required".into());
        }
        let header:Value=serde_json::from_str(&binding.artifact_json).map_err(|e|format!("E_ACOUSTIC_ARTIFACT: {e}"))?;
        match header["schema"].as_str(){
            Some(SCHEMA)=>AlignedScorer::from_binding(binding,language,rate,frame).map(Self::Aligned),
            Some(super::sequence::SCHEMA)=>super::sequence::Scorer::from_binding(binding,language,rate,frame).map(Self::Sequence),
            _=>Err("E_ACOUSTIC_PROFILE: unknown acoustic scoring schema".into()),
        }
    }
    pub fn invalidate(&mut self,reason:&'static str){match self{Self::Aligned(s)=>s.invalidate(reason),Self::Sequence(s)=>s.invalidate(reason)}}
    pub fn observe(&mut self,f:&AudioFrame,x:&AcousticFeatures)->Result<(),String>{match self{Self::Aligned(s)=>s.observe(f,x),Self::Sequence(s)=>s.observe(f,x)}}
    pub fn observe_tail(&mut self,f:&AudioFrame){match self{Self::Aligned(s)=>s.invalidate("incomplete_audio_frame"),Self::Sequence(s)=>s.observe_tail(f)}}
    pub fn finish(&mut self,truncated:bool)->Result<(),String>{match self{Self::Aligned(s)=>s.finish(truncated),Self::Sequence(s)=>s.finish(truncated)}}
    pub fn candidate(&self)->Option<DecodedHypothesis>{match self{Self::Aligned(s)=>s.candidate(),Self::Sequence(s)=>s.candidate()}}
    pub fn receipt(&self)->Value{match self{Self::Aligned(s)=>s.receipt(),Self::Sequence(s)=>s.receipt()}}
}

pub fn fit_request(q:&Value)->Result<Value,String>{
    let request=q.get("fit").ok_or("E_TYPE: fit request required")?;
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields,rename_all="camelCase")]
    struct Request{language:String,vocabulary:Vec<String>,recording:FitRecording,prior:Option<Binding>}
    let request:Request=serde_json::from_value(request.clone()).map_err(|e|format!("E_ACOUSTIC_FIT: {e}"))?;
    let prior=request.prior.map(|binding|binding.load()).transpose()?;
    let model=fit(prior,&request.language,request.vocabulary,request.recording)?;
    let text=model.json()?;
    Ok(json!({"artifactJson":text,"artifactSha256":sha256(text.as_bytes()),"state":model.state,
        "fitSources":model.evidence.len(),"recognitionAcquired":false,"frontend":frontend_contract()}))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct Binding { pub artifact_json:String,pub artifact_sha256:String,pub purpose:String }
impl Binding {
    pub fn load(&self)->Result<Artifact,String>{
        if self.purpose!="development_evaluation" {return Err("E_UNQUALIFIED: acoustic candidates cannot enable production recognition".into());}
        Artifact::from_json(&self.artifact_json,&self.artifact_sha256)
    }
}
