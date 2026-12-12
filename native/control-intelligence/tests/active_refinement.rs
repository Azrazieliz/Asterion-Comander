//! An acquisition observation is allowed to change a hypothesis. A blind
//! assessment is not. Keep these stages separated all the way to retention.
use control_intelligence::dispatch;
use serde_json::{json, Value};

fn target(x: i64, cut: i64) -> i64 {
    if x < cut {
        3 * x - 77
    } else {
        20001 - 5 * x
    }
}
fn acquisition(cut: i64) -> Value {
    json!({"model":"piecewise_affine","max_splits":1,"variables":["x"],
        "examples":([-10_000,-9_000,9_000,10_000]).map(|x|json!({"inputs":{"x":x},"output":target(x,cut)}))})
}
fn measure(probe: &Value, cut: i64) -> Value {
    let point = probe["inputs"]["x"].as_i64().unwrap();
    json!({"proposal":probe["proposal"],"inputs":probe["inputs"],"output":target(point,cut),
        "source":{"id":"independent host measurement","revision":"controlled-v1","kind":"observation","purpose":"acquisition"}})
}

#[test]
fn active_experiments_narrow_an_unfamiliar_branch_then_blindly_verify_fresh_data() {
    for cut in [-4021, 1337] {
        let mut history = acquisition(cut);
        let mut next =
            dispatch(json!({"operation":"reasoning.refine","acquisition":history})).unwrap();
        let initial = next["sourceSha256"].clone();
        let mut rounds = 0;
        let mut previous_width = 18_001;
        let mut changed = false;
        while next["status"] == "measurement_needed" {
            let probe = &next["probe"];
            let width = probe["thresholdCount"].as_u64().unwrap();
            assert!(width < previous_width);
            assert!(probe["minimumEliminated"].as_u64().unwrap() >= width / 2 - 1);
            previous_width = width;
            let observation = measure(probe, cut);
            let request = json!({"operation":"reasoning.refine","acquisition":history,"observation":observation});
            next = dispatch(request).unwrap();
            assert_eq!(next["retained"], false);
            assert_eq!(next["generalIntelligenceQualified"], false);
            assert_eq!(next["update"]["observationAccepted"], true);
            changed |= next["update"]["sourceChanged"] == true;
            history = next["acquisition"].clone();
            rounds += 1;
            assert!(
                rounds <= 16,
                "should not probe the interval one integer at a time"
            );
        }
        assert!(changed);
        assert_ne!(next["sourceSha256"], initial);
        assert_eq!(next["status"], "no_threshold_gap");
        assert_eq!(next["expression"]["threshold"], cut);
        assert_eq!(history["examples"].as_array().unwrap().len(), rounds + 4);
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let frozen = dispatch(
            json!({"operation":"evolution.open_challenge","workspace":root,"expectedCurrent":"",
            "acquisition":history,"domain":{"x":[-20000,20000]},"challengeCount":7}),
        )
        .unwrap();
        let readings = frozen["points"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                assert!(history["examples"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|e| e["inputs"] != *p));
                json!({"inputs":p,"output":target(p["x"].as_i64().unwrap(),cut),
                "source":{"id":"withheld evaluation","revision":"unseen-1","kind":"observation"}})
            })
            .collect::<Vec<_>>();
        let assessed = dispatch(
            json!({"operation":"evolution.assess_challenge","workspace":root,
            "expectedCurrent":"","challenge":frozen["challenge"],"observations":readings}),
        )
        .unwrap();
        assert_eq!(assessed["passed"], true);
        let trained = dispatch(
            json!({"operation":"evolution.optimize","workspace":root,"expectedCurrent":"",
            "challenge":frozen["challenge"]}),
        )
        .unwrap();
        for x in [cut - 2, cut - 1, cut, cut + 1, -19500, 17000] {
            let actual =
                dispatch(json!({"operation":"evolution.invoke","workspace":root,"inputs":{"x":x}}))
                    .unwrap();
            assert_eq!(actual["revision"], trained["current"]);
            assert_eq!(actual["receipt"]["result"], target(x, cut));
        }
    }
}

#[test]
fn probe_identity_purpose_point_and_evidence_cannot_be_substituted() {
    let data = acquisition(1234);
    let initial = dispatch(json!({"operation":"reasoning.refine","acquisition":data})).unwrap();
    let observation = measure(&initial["probe"], 1234);
    for change in 0..9 {
        let mut req =
            json!({"operation":"reasoning.refine","acquisition":data,"observation":observation});
        match change {
            0 => req["observation"]["proposal"] = json!("not the frozen probe"),
            1 => req["observation"]["inputs"]["x"] = json!(-9000),
            2 => req["observation"]["source"]["purpose"] = json!("holdout"),
            3 => req["observation"]["source"]["kind"] = json!("hypothesis"),
            4 => req["observation"]["source"]["revision"] = json!(""),
            5 => req["acquisition"]["examples"]
                .as_array_mut()
                .unwrap()
                .swap(0, 1),
            6 => {
                req["acquisition"]["examples"][1]["source"] =
                    json!({"kind":"observation","id":"other","revision":"X","purpose":"holdout"})
            }
            7 => req["observation"]["expected"] = json!(7),
            _ => req["acquisition"]["validation"] = json!([{"inputs":{"x":0},"output":10}]),
        }
        assert!(dispatch(req).is_err());
    }
    let accepted = dispatch(
        json!({"operation":"reasoning.refine","acquisition":data,"observation":observation}),
    )
    .unwrap();
    assert!(dispatch(json!({"operation":"reasoning.refine","acquisition":accepted["acquisition"],"observation":observation})).is_err());
}

#[test]
fn a_point_where_both_hypotheses_agree_is_not_a_measurement_request() {
    let samples = [-4, -1, 1, 3].map(|x: i64| json!({"inputs":{"x":x},"output":x.abs()}));
    let result = dispatch(json!({"operation":"reasoning.refine",
        "acquisition":{"model":"piecewise_affine","max_splits":1,"examples":samples}}))
    .unwrap();
    assert_eq!(result["status"], "no_informative_probe");
    assert_eq!(result["probe"], Value::Null);
    assert_eq!(result["generalizationEstablished"], false);
}

#[test]
fn active_projection_escapes_a_boundary_where_all_neighboring_anchor_outputs_agree() {
    // Both nearest boundary observations have y=0, so holding their other
    // coordinates fixed would hide the unknown threshold entirely.
    let mut samples = Vec::new();
    for x in [-8, -6, 6, 8] {
        for y in [0, 5, 11] {
            samples.push(json!({"inputs":{"x":x,"y":y},"output":if x<0 {y}else{3*y}}));
        }
    }
    let result = dispatch(json!({"operation":"reasoning.refine",
        "acquisition":{"model":"piecewise_affine","max_splits":1,"examples":samples}}))
    .unwrap();
    assert_eq!(result["status"], "measurement_needed");
    assert_eq!(result["probe"]["window"]["name"], "x");
    assert_eq!(result["probe"]["inputs"]["x"], 0);
    assert_ne!(result["probe"]["inputs"]["y"], 0);
    assert_eq!(result["probe"]["minimumEliminated"], 6);
}

#[test]
fn contradictory_measurement_can_refute_both_prior_hypotheses() {
    let data = acquisition(1234);
    let initial = dispatch(json!({"operation":"reasoning.refine","acquisition":data})).unwrap();
    let mut observation = measure(&initial["probe"], 1234);
    observation["output"] = json!(111111);
    let result = dispatch(
        json!({"operation":"reasoning.refine","acquisition":data,"observation":observation}),
    )
    .unwrap();
    assert_eq!(result["status"], "no_fit_in_requested_search");
    assert_eq!(result["update"]["priorHypothesesRefuted"], true);
    assert_eq!(result["update"]["sourceChanged"], Value::Null);
    assert_eq!(result["candidateConstructed"], false);
    assert_eq!(result["acquisition"]["examples"][4], observation);
    assert_eq!(result["retained"], false);
}

#[test]
fn refitting_must_share_one_grant_and_preserve_the_measurement_when_work_runs_out() {
    let data = acquisition(1234);
    let initial = dispatch(json!({"operation":"reasoning.refine","acquisition":data})).unwrap();
    let spent = initial["search"]["estimated_work_units"].as_u64().unwrap();
    let observation = measure(&initial["probe"], 1234);
    let result = dispatch(
        json!({"operation":"reasoning.refine","acquisition":data,"observation":observation,
        "maximumWork":spent}),
    )
    .unwrap();
    assert_eq!(result["status"], "resource_blocked");
    assert_eq!(result["update"]["observationAccepted"], true);
    assert_eq!(result["retained"], false);
    assert_eq!(result["acquisition"]["examples"][4], observation);
    let resumed =
        dispatch(json!({"operation":"reasoning.refine","acquisition":result["acquisition"]}))
            .unwrap();
    assert_eq!(resumed["probe"]["thresholdCount"], 9000);
    for budget in [json!({"maximumWork":spent-1}), json!({"memory_bytes":100})] {
        let mut req = budget;
        req["operation"] = json!("reasoning.refine");
        req["acquisition"] = data.clone();
        let blocked = dispatch(req).unwrap();
        assert_eq!(blocked["status"], "resource_blocked");
        assert_eq!(blocked["probe"], Value::Null);
    }
}

#[test]
fn a_failed_prediction_does_not_count_as_agreement() {
    let max = 9_007_199_254_740_991i64;
    let data = json!({"model":"piecewise_affine","max_splits":1,"examples":[
        {"inputs":{"x":0},"output":max-1},{"inputs":{"x":1},"output":max},
        {"inputs":{"x":3},"output":0},{"inputs":{"x":4},"output":0}
    ]});
    let result = dispatch(json!({"operation":"reasoning.refine","acquisition":data})).unwrap();
    assert_eq!(result["status"], "probe_execution_blocked");
    assert_eq!(result["probe"], Value::Null);
    assert_eq!(result["incompletePredictions"], 1);
    assert_eq!(result["generalizationEstablished"], false);
}
