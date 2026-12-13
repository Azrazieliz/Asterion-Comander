//! Independent, exhaustive tiny-path CTC oracle and artifact admission checks.
//! These are synthetic mathematical/engineering fixtures, never human ASR or
//! gold human phonetic alignment. No evaluation reference text is present.
use control_intelligence::voice::{scorer::{self, Binding}, sequence::{self, Artifact, Evidence, Recording}};

fn collapse(path: &[usize]) -> Vec<usize> {
    let mut previous = None;
    let mut out = vec![];
    for symbol in path {
        if *symbol != 0 && previous != Some(*symbol) { out.push(*symbol); }
        previous = Some(*symbol);
    }
    out
}

// Exhaustive path enumeration is deliberately independent of the product's
// forward/backward state recurrence. Fixtures are at most 4 frames/3 classes.
fn oracle(logits: &[Vec<f64>], target: &[usize]) -> (f64, Vec<Vec<f64>>, usize) {
    let probabilities: Vec<Vec<f64>> = logits.iter().map(|row| {
        let maximum = row.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let weights: Vec<f64> = row.iter().map(|v| (v - maximum).exp()).collect();
        let total: f64 = weights.iter().sum();
        weights.iter().map(|v| v / total).collect()
    }).collect();
    let classes = logits[0].len();
    let paths = classes.pow(logits.len() as u32);
    let mut total_probability = 0.0;
    let mut posterior = vec![vec![0.0; classes]; logits.len()];
    let mut legal = 0;
    for encoded in 0..paths {
        let mut code = encoded;
        let mut path = vec![];
        for _ in logits { path.push(code % classes); code /= classes; }
        if collapse(&path) != target { continue; }
        legal += 1;
        let probability: f64 = path.iter().enumerate().map(|(t, k)| probabilities[t][*k]).product();
        total_probability += probability;
        for (t, k) in path.iter().enumerate() { posterior[t][*k] += probability; }
    }
    let gradient = probabilities.iter().enumerate().map(|(t, row)| row.iter().enumerate()
        .map(|(k, p)| p - posterior[t][k] / total_probability).collect()).collect();
    (-total_probability.ln(), gradient, legal)
}

fn vectors() -> Vec<(Vec<Vec<f64>>, Vec<usize>)> {
    vec![
        (vec![vec![0.2, 0.7, -0.4], vec![0.9, -0.3, 0.1], vec![-0.2, 1.1, 0.0]], vec![1, 2]),
        (vec![vec![0.2, 0.7, -0.4], vec![0.9, -0.3, 0.1], vec![-0.2, 1.1, 0.0]], vec![1, 1]),
        (vec![vec![0.4, -0.6], vec![-0.2, 0.8], vec![0.3, 0.1], vec![0.7, -0.4]], vec![1]),
        (vec![vec![0.0, 0.3, -0.7], vec![0.8, -0.9, 0.2], vec![-0.5, 0.6, 0.4], vec![0.7, 0.8, -0.3]], vec![2, 1]),
    ]
}

#[test]
fn independent_path_enumeration_matches_ctc_loss_gradient_and_mass() {
    for (logits, target) in vectors() {
        let (expected_loss, expected_gradient, legal) = oracle(&logits, &target);
        assert!(legal > 0);
        let (loss, gradient, proof) = sequence::ctc_loss_gradient(&logits, &target).unwrap();
        assert!((loss - expected_loss).abs() < 1e-12, "loss {loss} vs {expected_loss}");
        for (observed, expected) in gradient.iter().flatten().zip(expected_gradient.iter().flatten()) {
            assert!((observed - expected).abs() < 1e-12, "gradient {observed} vs {expected}");
        }
        for row in &gradient { assert!(row.iter().sum::<f64>().abs() < 1e-12); }
        assert!(proof["maximumPosteriorMassResidual"].as_f64().unwrap() < 1e-12);
        assert_eq!(proof["goldTimingAvailable"], false);
        assert_eq!(proof["uniformFrameLabelsUsed"], false);
    }
}

#[test]
fn independent_finite_differences_check_every_logit_in_four_tiny_lattices() {
    let epsilon = 1e-5;
    for (logits, target) in vectors() {
        let (_, gradient, _) = sequence::ctc_loss_gradient(&logits, &target).unwrap();
        for t in 0..logits.len() { for k in 0..logits[t].len() {
            let mut plus = logits.clone(); plus[t][k] += epsilon;
            let mut minus = logits.clone(); minus[t][k] -= epsilon;
            let numeric = (oracle(&plus, &target).0 - oracle(&minus, &target).0) / (2.0 * epsilon);
            assert!((gradient[t][k] - numeric).abs() < 1e-8, "finite difference at ({t},{k})");
        }}
    }
}

#[test]
fn repeated_labels_need_real_blank_time_and_math_refuses_invalid_lattices() {
    let frames = vec![vec![0.0, 0.0]; 3];
    assert!(sequence::ctc_loss_gradient(&frames[..2], &[1, 1]).is_err());
    let (loss, gradient, proof) = sequence::ctc_loss_gradient(&frames, &[1, 1]).unwrap();
    assert!((loss - 8.0_f64.ln()).abs() < 1e-12);
    let expected = vec![vec![0.5, -0.5], vec![-0.5, 0.5], vec![0.5, -0.5]];
    for (actual, wanted) in gradient.iter().flatten().zip(expected.iter().flatten()) {
        assert!((actual - wanted).abs() < 1e-12);
    }
    assert_eq!(proof["legalMinimumFrames"], 3);
    assert!((proof["minimumTargetStatePosteriorPeak"].as_f64().unwrap() - 1.0).abs() < 1e-12);
    assert!(sequence::ctc_loss_gradient(&[], &[1]).is_err());
    assert!(sequence::ctc_loss_gradient(&frames, &[]).is_err());
    assert!(sequence::ctc_loss_gradient(&frames, &[0]).is_err());
    assert!(sequence::ctc_loss_gradient(&frames, &[2]).is_err());
    assert!(sequence::ctc_loss_gradient(&[vec![0.0, f64::NAN]], &[1]).is_err());
    assert!(sequence::ctc_loss_gradient(&[vec![0.0, 1.0], vec![0.0]], &[1]).is_err());
    let (logits, target) = vectors().remove(0);
    let shifted: Vec<Vec<f64>> = logits.iter().map(|r| r.iter().map(|v| v + 700_000.0).collect()).collect();
    let plain = sequence::ctc_loss_gradient(&logits, &target).unwrap();
    let moved = sequence::ctc_loss_gradient(&shifted, &target).unwrap();
    assert!((plain.0 - moved.0).abs() < 1e-8, "softmax constant-shift instability");
}

fn model() -> Artifact {
    let pcm: Vec<i16> = (0..2560).map(|i| {
        let frequency = if i < 1280 { 520.0 } else { 1470.0 };
        (7200.0 * (std::f64::consts::TAU * frequency * i as f64 / 16000.0).sin()) as i16
    }).collect();
    let evidence = Evidence {
        id: "independent-synthetic-utterance-fit".into(), source_root: "urn:qualification:synthetic-sequence-source".into(),
        source_sha256: scorer::sha256(b"original synthetic mathematical fixture source"), pcm_sha256: scorer::pcm_sha256(&pcm),
        transcript_sha256: scorer::sha256(b"ab"), speaker_id: "synthetic-not-a-human-speaker".into(),
        source_group: "qualification-independent-original-oscillator".into(), permission_id: "engineering-fixture-authoring-only".into(),
        permitted_use: "fit".into(), kind: "synthetic_engineering".into(), start_sample: 0, end_sample: pcm.len() as u64,
        label_kind: "utterance_text".into(),
    };
    sequence::fit(None, "en", vec!["".into(), "a".into(), "b".into()],
        Recording { evidence, pcm, transcript: "ab".into() }, 1, 0.001).unwrap().0
}

fn binding(model: &Artifact) -> Binding {
    let text = model.json().unwrap();
    Binding { artifact_sha256: scorer::sha256(text.as_bytes()), artifact_json: text, purpose: "development_evaluation".into() }
}

#[test]
fn sequence_candidates_pin_contract_and_refuse_five_partition_leakage_channels() {
    let model = model();
    let pin = binding(&model);
    assert!(Artifact::from_binding(&pin).is_ok());
    let mut changed = binding(&model); changed.artifact_json.push(' ');
    assert!(Artifact::from_binding(&changed).is_err());
    let mut production = binding(&model); production.purpose = "production".into();
    assert!(Artifact::from_binding(&production).is_err());
    let mut altered = model.clone(); altered.fitting_contract["contextFrames"] = serde_json::json!(5);
    altered.fitting_contract_sha256 = scorer::sha256(&serde_json::to_vec(&altered.fitting_contract).unwrap());
    assert!(Artifact::from_binding(&binding(&altered)).is_err());
    assert!(sequence::Scorer::from_binding(&pin, "fr", 16000, 320).is_err());
    assert!(sequence::Scorer::from_binding(&pin, "en", 44100, 320).is_err());
    assert!(sequence::Scorer::from_binding(&pin, "en", 16000, 160).is_err());
    let mut independent = model.evidence[0].clone();
    independent.id = "separate-engineering-case".into(); independent.permitted_use = "evaluation".into();
    independent.source_root = "urn:qualification:separate-synthetic-source".into();
    independent.source_sha256 = scorer::sha256(b"separate source"); independent.pcm_sha256 = scorer::sha256(b"separate PCM");
    independent.source_group = "separate-original-source-work".into(); independent.speaker_id = "separate-synthetic-oscillator".into();
    assert!(model.ensure_independent(&independent).is_ok());
    for field in 0..5 {
        let mut overlap = independent.clone();
        match field {
            0 => overlap.source_root = model.evidence[0].source_root.clone(),
            1 => overlap.source_sha256 = model.evidence[0].source_sha256.clone(),
            2 => overlap.pcm_sha256 = model.evidence[0].pcm_sha256.clone(),
            3 => overlap.source_group = model.evidence[0].source_group.clone(),
            _ => overlap.speaker_id = model.evidence[0].speaker_id.clone(),
        }
        assert!(model.ensure_independent(&overlap).is_err(), "partition overlap {field}");
    }
    independent.kind = "human".into();
    assert!(model.ensure_independent(&independent).is_err(), "synthetic fit relabeled human evidence");
}
