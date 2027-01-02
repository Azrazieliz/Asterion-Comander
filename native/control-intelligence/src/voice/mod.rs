//! CI-040 native audio execution. Hardware capture/playback is owned by the
//! permission-aware host. Neither acoustic activity nor emitted PCM establishes
//! recognized words, understandable speech, or a Character voice identity.
pub mod input;
mod duplex_echo;
pub mod decoder;
pub mod prefix_beam;
pub mod source_language_decoder;
pub mod source_phonetic_hmm;
pub mod source_articulatory;
mod source_prosody_profile;
mod source_prosody;
pub mod source_temporal_conv;
mod source_cross_modal_decode;
pub mod pronunciation;
pub mod recognition;
pub mod scorer;
pub mod sequence;
pub mod temporal;
mod phonetic_units;
pub mod source_acoustic_structure;
mod source_acoustic_constituent_lattice;
mod source_live_lexical_lattice;
mod source_multilingual_recovery;
pub mod temporal_evidence;
pub mod temporal_confidence;
pub mod resource_admission;
pub mod temporal_artifact;
pub mod temporal_admission;
pub mod offline_corpus;
pub mod resample;
pub mod source_profile;
pub mod synthesis;
pub mod wav_stream;
mod session;
#[cfg(feature="full-runtime")]
pub use session::{live_prefix_source,live_lexical_source,retain_live_prefix_meaning,live_final_source,live_final_lexical,live_selected_language_alternatives,retain_final_context};
mod source_dialogue_expression;
mod source_turn_timing;
#[cfg(feature="full-runtime")]
pub use source_turn_timing::{adaptive_hold,adaptive_hold_v2,base_hold,lexical_boundary_evidence};

use serde_json::{json, Value};

pub fn inspect() -> Value {
    json!({
        "schema":"asterion.control.native-voice/1",
        "input":"bounded-native-pcm-framing-and-acoustic-activity",
        "recognitionAcquired":false,
        "acousticScoringProducer":"native-evidence-fitted-logmel-symbol-distance/1",
        "utteranceScoringProducer":"native-causal-context-tanh-ctc/1",
        "scoringCandidateAdmission":"hash-pinned-development-evaluation-only",
        "recognitionBlocker":"No independently authorized accepted artifact is configured by the host; unbound recognition remains disabled.",
        "temporalAdmission":temporal_admission::inspect(),
        "synthesis":"experimental-original-source-filter",
        "synthesisIntelligibilityVerified":false,
        "characterVoiceAvailable":false,
        "characterVoiceBlocker":"No authorized compatible Character Voice Knowledge is bound.",
        "languages":["en","fr"],
        "temporalAcousticCandidateLanguages":temporal::CANDIDATE_LANGUAGES,
        "temporalCandidateInventoryLimit":96,
        "temporalCandidateProfilesQualified":false,
        "synthesisCandidateLanguages":["en","fr","de","ja"],
        "candidatePronunciationRequiresExplicitLanguage":true,
        "automaticLanguageDetection":false,
        "wakeWordAcquired":false,
        "echoCancellationVerified":false,
        "physicalBargeInVerified":false,
        "thirdPartySpeechFallback":false,
        "capturesMicrophone":false,
        "retainsAudio":false,
        "targetDeviceTested":false
    })
}

/// Stateful operations are reachable only through the dedicated trusted host
/// entry. A JSON field cannot authorize capture, synthesis, or continuation.
pub fn execute(q: &Value, trusted_host: bool) -> Result<Value, String> {
    let operation = q["operation"].as_str().ok_or("E_TYPE: voice operation required")?;
    if operation == "voice.inspect" { return Ok(inspect()); }
    if !operation.starts_with("voice.") { return Err("E_PERMISSION: voice host accepts voice operations only".into()); }
    if !trusted_host { return Err("E_PERMISSION: voice work requires the dedicated audio host boundary".into()); }
    if operation.starts_with("voice.echo."){return duplex_echo::execute(q);}
    if operation=="voice.source_articulation.render"{return source_articulatory::host_render(q);}
    if operation=="voice.source_prosody.render"{return source_prosody::host_render(q);}
    session::execute(q)
}
