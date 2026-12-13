//! Independently authored engineering checks. Tones/noise are synthetic signal
//! fixtures only: none of these are human ASR acquisition or held-out accuracy.
use control_intelligence::voice::{
    input::{AudioFrame, InputConfig, PcmStream},
    recognition::{AcousticFeatures, SpectralConfig, SpectralFrontend},
    scorer::{self, Artifact, Binding, Evidence, FitRecording, Scorer},
};
use serde_json::{json, Value};

fn digest<T: serde::Serialize>(value: &T) -> String {
    scorer::sha256(&serde_json::to_vec(value).unwrap())
}
fn frame_signal(symbol: usize) -> Vec<i16> {
    let frequency = match symbol { 0 => return vec![0; 320], 1 => 350.0, _ => 1850.0 };
    (0..320).map(|i| (9500.0 * (2.0 * std::f64::consts::PI * frequency * i as f64 / 16000.0).sin()) as i16).collect()
}
fn engineering_model() -> Artifact {
    let labels = vec![0, 0, 1, 1, 0, 0, 2, 2, 0, 0];
    let pcm: Vec<i16> = labels.iter().flat_map(|symbol| frame_signal(*symbol)).collect();
    let evidence = Evidence {
        id: "independent-synthetic-fit-01".into(),
        source_root: "urn:asterion:qualification:synthetic-tones-01".into(),
        source_sha256: scorer::pcm_sha256(&pcm), pcm_sha256: scorer::pcm_sha256(&pcm),
        transcript_sha256: scorer::sha256(b"ab"), alignment_sha256: digest(&labels),
        speaker_id: "synthetic-oscillator-not-person-01".into(),
        source_group: "qualification-worker-authored-tones-01".into(),
        permission_id: "original-engineering-fixture-authoring-only".into(),
        permitted_use: "fit".into(), kind: "synthetic_engineering".into(),
        start_sample: 0, end_sample: pcm.len() as u64,
    };
    scorer::fit(None, "en", vec!["".into(), "a".into(), "b".into()],
                FitRecording { evidence, pcm, labels, transcript: "ab".into() }).unwrap()
}
fn binding(model: &Artifact) -> Binding {
    let text = model.json().unwrap();
    Binding { artifact_sha256: scorer::sha256(text.as_bytes()), artifact_json: text,
              purpose: "development_evaluation".into() }
}
fn admitted(model: &Artifact) -> Scorer {
    Scorer::from_binding(&binding(model), "en", 16000, 320).unwrap()
}
fn extract(pcm: &[i16]) -> Vec<(AudioFrame, AcousticFeatures)> {
    let mut input = PcmStream::new(InputConfig::default()).unwrap();
    let frontend = SpectralFrontend::new(SpectralConfig::default()).unwrap();
    input.push_i16(0, pcm).unwrap().frames.into_iter().map(|frame| {
        let features = frontend.extract(&frame).unwrap(); (frame, features)
    }).collect()
}
fn observe_all(scorer: &mut Scorer, pcm: &[i16]) {
    for (frame, features) in extract(pcm) { scorer.observe(&frame, &features).unwrap(); }
}
fn no_final(receipt: &Value) {
    assert!(receipt["finalHypothesis"].is_null(), "Unexpected final hypothesis: {receipt}");
    assert!(!receipt["abstention"].is_null(), "Missing explicit abstention: {receipt}");
    assert_eq!(receipt["recognitionAcquired"], false);
}

#[test]
fn original_byte_pin_and_development_purpose_are_required() {
    let model = engineering_model();
    let mut changed = binding(&model);
    changed.artifact_json.push(' ');
    assert!(Scorer::from_binding(&changed, "en", 16000, 320).is_err());
    let mut wrong_pin = binding(&model);
    wrong_pin.artifact_sha256 = "unbound".into();
    assert!(Scorer::from_binding(&wrong_pin, "en", 16000, 320).is_err());
    let mut production = binding(&model);
    production.purpose = "production".into();
    assert!(Scorer::from_binding(&production, "en", 16000, 320).is_err());
    let admitted = admitted(&model).receipt();
    assert_eq!(admitted["recognitionAcquired"], false);
    assert_eq!(admitted["evidenceKind"], "synthetic_engineering");
}

#[test]
fn incompatible_frame_clocks_frontends_and_label_kinds_are_refused() {
    let model = engineering_model();
    assert!(Scorer::from_binding(&binding(&model), "en", 44100, 320).is_err());
    assert!(Scorer::from_binding(&binding(&model), "en", 16000, 160).is_err());
    assert!(Scorer::from_binding(&binding(&model), "fr", 16000, 320).is_err());
    for (key, value) in [("hopSamples", json!(160)), ("frameSamples", json!(400)),
                        ("labelKind", json!("ipa-phone")), ("sampleRate", json!(8000)),
                        ("window", json!("raw-waveform"))] {
        let mut wrong = model.clone(); wrong.frontend[key] = value;
        wrong.frontend_sha256 = digest(&wrong.frontend);
        assert!(Scorer::from_binding(&binding(&wrong), "en", 16000, 320).is_err(), "accepted {key}");
    }
    let mut word_inventory = model.clone();
    word_inventory.vocabulary[1] = "ah".into();
    word_inventory.vocabulary_sha256 = digest(&word_inventory.vocabulary);
    assert!(Scorer::from_binding(&binding(&word_inventory), "en", 16000, 320).is_err());
}

#[test]
fn impossible_sufficient_statistics_are_not_admitted_as_fitting_history() {
    let mut zero = engineering_model();
    let removed = zero.statistics[1].count;
    zero.statistics[1].count = 0;
    zero.statistics[2].count += removed;
    zero.state = "accumulating_unaccepted".into();
    assert!(zero.validate().is_err(), "count zero retained a nonzero sample mean");

    let mut singleton = engineering_model();
    singleton.statistics[1].count -= 1;
    singleton.statistics[2].count += 1;
    singleton.statistics[1].m2[0] = 0.125;
    singleton.state = "accumulating_unaccepted".into();
    assert!(singleton.validate().is_err(), "single sample retained nonzero centered sum of squares");
}

#[test]
fn incomplete_features_or_pcm_extent_abstain_without_consuming_symbols() {
    let model = engineering_model();
    let (frame, features) = extract(&frame_signal(1)).remove(0);
    let mut partial_features = features.clone(); partial_features.complete = false;
    let mut first = admitted(&model);
    first.observe(&frame, &partial_features).unwrap(); first.finish(false).unwrap();
    no_final(&first.receipt());
    assert_eq!(first.receipt()["observedFrames"], 0);

    let mut short_frame = frame.clone(); short_frame.samples.pop();
    let mut second = admitted(&model);
    second.observe(&short_frame, &features).unwrap(); second.finish(false).unwrap();
    no_final(&second.receipt());
    assert_eq!(second.receipt()["observedFrames"], 0);
}

#[test]
fn independently_drawn_broadband_noise_has_explicit_unsupported_abstention() {
    let model = engineering_model();
    let mut state = 0x7d39a1c5u32;
    let noise: Vec<i16> = (0..320 * 9).map(|_| {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (((state >> 16) as i32 - 32768) / 2) as i16
    }).collect();
    let mut score = admitted(&model);
    observe_all(&mut score, &noise); score.finish(false).unwrap();
    let receipt = score.receipt(); no_final(&receipt);
    assert!(receipt["unsupportedFrames"].as_u64().unwrap() > 0);
    assert_eq!(receipt["evidenceKind"], "synthetic_engineering");
}

#[test]
fn silent_and_truncated_streams_are_not_completed_transcripts() {
    let model = engineering_model();
    let mut silence = admitted(&model);
    observe_all(&mut silence, &vec![0; 320 * 7]); silence.finish(false).unwrap();
    no_final(&silence.receipt());
    let mut truncated = admitted(&model);
    observe_all(&mut truncated, &frame_signal(1)); truncated.finish(true).unwrap();
    no_final(&truncated.receipt());
}

#[test]
fn clipping_or_missing_analysis_time_cannot_hide_behind_fitted_symbols() {
    let model = engineering_model();
    let mut clipped = frame_signal(1); clipped[181] = i16::MAX;
    let mut first = admitted(&model);
    observe_all(&mut first, &clipped); first.finish(false).unwrap(); no_final(&first.receipt());
    let (mut frame, mut features) = extract(&frame_signal(1)).remove(0);
    let mut second = admitted(&model);
    second.observe(&frame, &features).unwrap();
    frame.start_sample += 640; frame.end_sample += 640;
    features.start_sample += 640; features.end_sample += 640;
    second.observe(&frame, &features).unwrap(); second.finish(false).unwrap(); no_final(&second.receipt());
}

#[test]
fn declared_source_group_speaker_or_pcm_leakage_is_refused() {
    let model = engineering_model();
    let base = model.evidence[0].clone();
    let mut fresh = base.clone();
    fresh.id = "separate-engineering-evaluation".into();
    fresh.source_root = "urn:asterion:qualification:independent-eval".into();
    fresh.source_group = "separate-source-group".into();
    fresh.speaker_id = "separate-engineering-oscillator".into();
    fresh.source_sha256 = scorer::sha256(b"separate-source-container");
    fresh.pcm_sha256 = scorer::sha256(b"separate-pcm-content");
    fresh.permitted_use = "evaluation".into();
    model.ensure_independent(&fresh).unwrap();
    for field in ["source_root", "source_group", "speaker_id", "source_sha256", "pcm_sha256"] {
        let mut leaking = fresh.clone();
        match field {
            "source_root" => leaking.source_root = base.source_root.clone(),
            "source_group" => leaking.source_group = base.source_group.clone(),
            "speaker_id" => leaking.speaker_id = base.speaker_id.clone(),
            "source_sha256" => leaking.source_sha256 = base.source_sha256.clone(),
            "pcm_sha256" => leaking.pcm_sha256 = base.pcm_sha256.clone(),
            _ => unreachable!(),
        }
        assert!(model.ensure_independent(&leaking).is_err(), "leakage accepted through {field}");
    }
    fresh.kind = "human".into();
    assert!(model.ensure_independent(&fresh).is_err(), "synthetic fitting became claimed human recognition");
}

#[test]
fn fit_rejects_relabelled_transcript_even_with_recomputed_hash() {
    let model = engineering_model();
    let labels = vec![0, 0, 1, 1, 0, 0, 2, 2, 0, 0];
    let pcm: Vec<i16> = labels.iter().flat_map(|symbol| frame_signal(*symbol)).collect();
    let mut evidence = model.evidence[0].clone();
    evidence.transcript_sha256 = scorer::sha256(b"ba");
    assert!(scorer::fit(None, "en", model.vocabulary, FitRecording {
        evidence, pcm, labels, transcript: "ba".into()
    }).is_err());
}

#[test]
fn deterministic_engineering_pipeline_remains_unqualified_and_clock_exact() {
    let model = engineering_model();
    let pcm: Vec<i16> = [1, 1, 0, 0, 2, 2, 0, 0, 1, 1].into_iter().flat_map(frame_signal).collect();
    let mut score = admitted(&model);
    observe_all(&mut score, &pcm); score.finish(false).unwrap();
    let receipt = score.receipt();
    assert_eq!(receipt["finalHypothesis"], "aba");
    assert_eq!(receipt["recognitionAcquired"], false);
    assert_eq!(receipt["confidenceCalibrated"], false);
    assert_eq!(receipt["samplesPerFrame"], 320);
    assert_eq!(receipt["observedFrames"], 10);
    assert_eq!(receipt["spans"][0]["startSample"], 0);
    assert_eq!(receipt["spans"][0]["endSample"], 640);
    assert_eq!(receipt["spans"][1]["startSample"], 1280);
    assert_eq!(receipt["spans"][2]["endSample"], 3200);
}
