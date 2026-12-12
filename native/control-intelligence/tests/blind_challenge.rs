//! The constructor receives observations only. The evaluator's target and
//! its withheld values stay in the host until the candidate is immutable.
use control_intelligence::dispatch;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

fn target(x: i64, cut: i64) -> i64 {
    if x < cut {
        -3 * x + 4
    } else {
        2 * x + 17
    }
}
fn sample(x: i64) -> Value {
    json!({"inputs":{"x":x},"output":target(x,3)})
}
fn opening(root: &Path) -> Value {
    json!({"operation":"evolution.open_challenge","workspace":root,"expectedCurrent":"",
        "acquisition":{"model":"piecewise_affine","max_splits":1,"variables":["x"],
            "examples":[sample(-5),sample(-3),sample(3),sample(4)]},
        "domain":{"x":[-12,16]},"points":[{"x":0},{"x":2},{"x":9},{"x":-8}]})
}
fn assessment(root: &Path, frozen: &Value, cut: i64) -> Value {
    let observed=frozen["points"].as_array().unwrap().iter().map(|p|{
        let x=p["x"].as_i64().unwrap();
        json!({"inputs":p,"output":target(x,cut),"source":{"kind":"observation","id":"host-oracle","revision":"source-v1"}})
    }).collect::<Vec<_>>();
    json!({"operation":"evolution.assess_challenge","workspace":root,"expectedCurrent":"",
        "challenge":frozen["challenge"],"observations":observed})
}
fn promote(root: &Path, frozen: &Value) -> Value {
    json!({"operation":"evolution.optimize","workspace":root,"expectedCurrent":"","challenge":frozen["challenge"]})
}
fn inspect(root: &Path) -> Value {
    dispatch(json!({"operation":"evolution.inspect","workspace":root})).unwrap()
}

#[test]
fn freezes_then_observes_and_replays_heldout_points_during_real_evolution() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let q = opening(root);
    let sealed = dispatch(q.clone()).unwrap();
    assert_eq!(sealed["status"], "awaiting_independent_observations");
    assert_eq!(sealed["activationPerformed"], false);
    assert_eq!(sealed["challenge"].as_str().unwrap().len(), 64);
    assert!(sealed.get("predictions").is_none());
    assert_eq!(dispatch(q).unwrap()["challenge"], sealed["challenge"]);
    assert_eq!(inspect(root)["current"], "");
    assert!(dispatch(promote(root, &sealed))
        .unwrap_err()
        .starts_with("E_EVALUATION"));
    let mut measurements = assessment(root, &sealed, 3);
    let result = dispatch(measurements.clone()).unwrap();
    assert_eq!(result["status"], "validated_scoped_candidate");
    assert_eq!(result["nativeChecks"], 4);
    assert_eq!(result["coveredLeaves"], 2);
    assert_eq!(result["activationPerformed"], false);
    assert_eq!(result["generalIntelligenceQualified"], false);
    assert!(result.get("observations").is_none());
    assert_eq!(inspect(root)["current"], "");
    measurements["observations"]
        .as_array_mut()
        .unwrap()
        .reverse();
    let replay = dispatch(measurements).unwrap();
    assert_eq!(replay["assessment"], result["assessment"]);
    let mut substituted = promote(root, &sealed);
    substituted["expression"] = json!({"op":"const","value":42});
    assert!(dispatch(substituted).unwrap_err().starts_with("E_CONFLICT"));
    let accepted = dispatch(promote(root, &sealed)).unwrap();
    assert_eq!(
        accepted["heldoutEvidence"]["assessment"],
        result["assessment"]
    );
    let state = inspect(root);
    assert_eq!(state["current"], accepted["current"]);
    assert_eq!(
        state["record"]["heldoutEvidence"]["challenge"],
        sealed["challenge"]
    );
    for input in sealed["points"].as_array().unwrap() {
        assert!(state["record"]["retainedInputs"]
            .as_array()
            .unwrap()
            .contains(input));
    }
    for x in [-12, -7, 1, 7, 16] {
        let v = dispatch(json!({"operation":"evolution.invoke","workspace":root,"inputs":{"x":x}}))
            .unwrap();
        assert_eq!(v["receipt"]["result"], target(x, 3));
    }
}

#[test]
fn contradictory_independent_measurements_can_neither_be_rewritten_nor_bypassed() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let sealed = dispatch(opening(root)).unwrap();
    let wrong = assessment(root, &sealed, 0);
    let failed = dispatch(wrong.clone()).unwrap();
    assert_eq!(failed["status"], "candidate_rejected");
    assert_eq!(failed["mismatches"], 2);
    assert_eq!(failed["passed"], false);
    assert_eq!(dispatch(wrong).unwrap()["assessment"], failed["assessment"]);
    assert!(dispatch(assessment(root, &sealed, 3))
        .unwrap_err()
        .starts_with("E_CONFLICT"));
    assert!(dispatch(promote(root, &sealed))
        .unwrap_err()
        .starts_with("E_EVALUATION"));
    let bypass = json!({"operation":"evolution.optimize","workspace":root,
        "expectedCurrent":"","expression":{"op":"input","name":"x"},"domain":{"x":[-12,16]}});
    assert!(dispatch(bypass).unwrap_err().starts_with("E_EVALUATION"));
    let mut retry = opening(root);
    retry["points"] = json!([{"x":-8},{"x":10}]);
    assert!(dispatch(retry).unwrap_err().starts_with("E_CONFLICT"));
    assert_eq!(inspect(root)["current"], "");
    assert!(!root.join("CURRENT").exists());
    assert!(!root.join("CHECKPOINT").exists());
}

#[test]
fn rejects_training_overlap_answer_leaks_incomplete_coverage_and_unknown_evidence() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut leak = opening(root);
    leak["acquisition"]["validation"] = json!([sample(9)]);
    assert!(dispatch(leak).unwrap_err().starts_with("E_EVALUATION"));
    for points in [
        json!([{"x":3},{"x":1}]),
        json!([{"x":5},{"x":5},{"x":0}]),
        json!([{"x":-9},{"x":2}]),
        json!([{"x":-20},{"x":9}]),
    ] {
        let mut bad = opening(root);
        bad["points"] = points;
        assert!(dispatch(bad).is_err());
    }
    let frozen = dispatch(opening(root)).unwrap();
    for change in 0..4 {
        let mut q = assessment(root, &frozen, 3);
        match change {
            0 => {
                q["observations"].as_array_mut().unwrap().pop();
            }
            1 => q["observations"][0]["source"]["kind"] = json!("hypothesis"),
            2 => q["observations"][0]["inputs"] = json!({"x":-5}),
            _ => q["observations"][0] = q["observations"][1].clone(),
        }
        assert!(dispatch(q).is_err());
    }
    let result = dispatch(assessment(root, &frozen, 3)).unwrap();
    assert_eq!(result["passed"], true);
    let file = root
        .join("experiments")
        .join(format!("{}.json", result["assessment"].as_str().unwrap()));
    fs::write(file, b"{}").unwrap();
    assert!(dispatch(promote(root, &frozen))
        .unwrap_err()
        .starts_with("E_INTEGRITY"));
    assert_eq!(inspect(root)["current"], "");
}

#[test]
fn generated_challenges_are_distinct_exclude_training_and_survive_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut request = opening(root);
    request.as_object_mut().unwrap().remove("points");
    request["challengeCount"] = json!(11);
    let first = dispatch(request.clone()).unwrap();
    let again = dispatch(request).unwrap();
    assert_eq!(first["points"], again["points"]);
    assert_eq!(first["challenge"], again["challenge"]);
    let points = first["points"].as_array().unwrap();
    let distinct = points
        .iter()
        .map(|p| p["x"].as_i64().unwrap())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(distinct.len(), points.len());
    assert!(distinct.contains(&2));
    assert!(distinct.iter().all(|x| ![-5, -3, 3, 4].contains(x)));
    assert!(dispatch(assessment(root, &first, 3)).unwrap()["passed"]
        .as_bool()
        .unwrap());
}

#[test]
fn candidate_identity_and_durable_evidence_are_required_even_after_a_pass() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let frozen = dispatch(opening(root)).unwrap();
    let passed = dispatch(assessment(root, &frozen, 3)).unwrap();
    let mut unpinned = promote(root, &frozen);
    unpinned.as_object_mut().unwrap().remove("expectedCurrent");
    unpinned["expression"] = json!({"op":"input","name":"x"});
    unpinned["domain"] = json!({"x":[-12,16]});
    assert!(
        dispatch(unpinned).is_err(),
        "an unpinned substitute cannot inherit a different candidate's evidence"
    );
    assert_eq!(inspect(root)["current"], "");
    let retained = dispatch(promote(root, &frozen)).unwrap();
    let active = fs::read(root.join("CURRENT")).unwrap();
    let file = root
        .join("experiments")
        .join(format!("{}.json", passed["assessment"].as_str().unwrap()));
    fs::write(file, b"{}").unwrap();
    let damaged = inspect(root);
    assert_eq!(damaged["current"], retained["current"]);
    assert_eq!(damaged["requalificationRequired"], true);
    assert!(
        dispatch(json!({"operation":"evolution.invoke","workspace":root,"inputs":{"x":8}}))
            .unwrap_err()
            .starts_with("E_REQUALIFY")
    );
    assert_eq!(active, fs::read(root.join("CURRENT")).unwrap());
}

#[test]
fn generated_points_fill_small_unsampled_branches_without_reusing_acquisition() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let target = |x: i64| if x < 3 { x * 2 + 10 } else { x - 5 };
    let samples = [0, 2, 3, 4, 8].map(|x| json!({"inputs":{"x":x},"output":target(x)}));
    let q = json!({"operation":"evolution.open_challenge","workspace":root,"expectedCurrent":"",
        "acquisition":{"model":"piecewise_affine","examples":samples},
        "domain":{"x":[0,1_000_000_000]},"challengeCount":1});
    let result = dispatch(q).unwrap();
    let points = result["points"].as_array().unwrap();
    assert!(points.contains(&json!({"x":1})));
    assert!(points
        .iter()
        .all(|p| ![0, 2, 3, 4, 8].contains(&p["x"].as_i64().unwrap())));
}

#[test]
fn a_new_challenge_cannot_address_an_active_generation_or_use_prior_labels() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let sealed = dispatch(opening(root)).unwrap();
    let assessed = dispatch(assessment(root, &sealed, 3)).unwrap();
    let status = dispatch(
        json!({"operation":"evolution.challenge_status","workspace":root,
        "challenge":sealed["challenge"]}),
    )
    .unwrap();
    assert_eq!(status["assessment"], assessed["assessment"]);
    let evidence = root
        .join("experiments")
        .join(format!("{}.json", assessed["assessment"].as_str().unwrap()));
    let body: Value = serde_json::from_slice(&fs::read(evidence).unwrap()).unwrap();
    assert!(body.get("observations").is_none());
    assert_eq!(body["observationDigest"].as_str().unwrap().len(), 64);
    let promoted = dispatch(promote(root, &sealed)).unwrap();
    assert!(dispatch(opening(root))
        .unwrap_err()
        .starts_with("E_CONFLICT"));
    assert_eq!(inspect(root)["current"], promoted["current"]);
}
