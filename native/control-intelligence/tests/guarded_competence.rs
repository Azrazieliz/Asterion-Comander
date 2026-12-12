//! Host-generated piecewise control-flow challenges. The target function and its
//! withheld results are not available to the native source constructor.
use control_intelligence::dispatch;
use serde_json::{json, Value};

fn target(seed: i64, x: i64, y: i64) -> i64 {
    if x < 0 {
        seed * x + 3 * y - 70
    } else if y < 2 {
        11 - 5 * x + (seed + 2) * y
    } else {
        90 + seed * x - (seed + 1) * y
    }
}
fn case(seed: i64, x: i64, y: i64) -> Value {
    json!({"inputs":{"x":x,"y":y},"output":target(seed,x,y)})
}
fn challenge(seed: i64) -> Value {
    let mut examples = Vec::new();
    for x in [-3, -1, 0, 2, 4] {
        for y in [-2, 1, 2, 4] {
            examples.push(case(seed, x, y));
        }
    }
    json!({"operation":"reasoning.synthesize","model":"piecewise_affine","max_splits":2,
        "variables":["x","y"],"examples":examples,"memory_bytes":8<<20,
        "validation":[case(seed,-7,4),case(seed,8,1),case(seed,11,3)]})
}

#[test]
fn learns_nested_branches_then_reopens_and_rechecks_retained_executable() {
    for seed in [2, 7] {
        let fit = dispatch(challenge(seed)).unwrap();
        assert_eq!(fit["status"], "candidate_constructed");
        assert_eq!(fit["verification"]["validation_passed"], true);
        assert_eq!(fit["verification"]["covered_leaves"], 3);
        assert_eq!(
            fit["verification"]["unseen_generalization_established"],
            false
        );
        assert_eq!(fit["expression"]["op"], "if_lt");
        assert_eq!(fit["search"]["splits"], 2);
        assert_eq!(fit["polynomial"], Value::Null);
        assert!(fit["source"].as_str().unwrap().contains("if "));
        let root = tempfile::tempdir().unwrap();
        let domain = json!({"x":[-20,20],"y":[-20,20]});
        let retained = dispatch(json!({"operation":"evolution.optimize","workspace":root.path(),
            "expression":fit["expression"],"domain":domain,"expectedCurrent":"","challengeCount":5})).unwrap();
        assert_eq!(
            retained["independentChecks"]["exactPolynomialEquivalence"],
            false
        );
        assert_eq!(
            retained["independentChecks"]["guardBoundariesChecked"],
            true
        );
        let mut verify = json!({"operation":"evolution.verify_current","workspace":root.path(),
            "expression":fit["expression"],"domain":domain,"expectedCurrent":retained["current"]});
        let reuse = dispatch(verify.clone()).unwrap();
        assert_eq!(reuse["proof"]["kind"], "exact-guarded-program-identity");
        assert_eq!(reuse["proof"]["equal"], true);
        assert_eq!(reuse["promotionPerformed"], false);
        // Changing a branch boundary is a semantic change even if the new
        // threshold happens to agree on a finite sample of challenge points.
        verify["expression"]["threshold"] = json!(1);
        assert!(dispatch(verify).unwrap_err().contains("E_PROOF"));
        for x in [-19, -1, 0, 1, 19] {
            for y in [-11, 0, 1, 2, 19] {
                let v = dispatch(
                    json!({"operation":"evolution.invoke","workspace":root.path(),
                    "inputs":{"x":x,"y":y}}),
                )
                .unwrap();
                assert_eq!(v["receipt"]["result"], target(seed, x, y));
                assert_eq!(v["verified"], true);
                assert_eq!(v["revision"], retained["current"]);
            }
        }
        let current =
            dispatch(json!({"operation":"evolution.inspect","workspace":root.path()})).unwrap();
        assert_eq!(current["current"], retained["current"]);
    }
}

#[test]
fn validation_is_never_used_for_split_selection_and_must_cover_every_branch() {
    let mut request = challenge(3);
    let valid = dispatch(request.clone()).unwrap();
    request["validation"][1]["output"] = json!(999);
    let failed = dispatch(request.clone()).unwrap();
    assert_eq!(failed["status"], "candidate_rejected");
    assert_eq!(failed["source_sha256"], valid["source_sha256"]);
    assert_eq!(failed["verification"]["validation_passed"], false);
    request["validation"] = json!([case(3, -9, 4), case(3, 8, 1)]);
    let partial = dispatch(request.clone()).unwrap();
    assert_eq!(partial["source_sha256"], valid["source_sha256"]);
    assert_eq!(partial["verification"]["validation_passed"], false);
    assert_eq!(
        partial["verification"]["validation_status"],
        "incomplete_branch_coverage"
    );
    assert_eq!(partial["verification"]["covered_leaves"], 2);
    request["validation"] = json!([case(3, 0, 1)]);
    assert!(dispatch(request).unwrap_err().contains("E_EVALUATION"));
}

#[test]
fn branch_gaps_generate_real_counter_hypotheses_not_invented_observations() {
    let request = json!({"op":"reasoning.synthesize","model":"piecewise_affine","max_splits":1,
        "examples":[{"inputs":{"t":-4},"output":-8},{"inputs":{"t":-3},"output":-6},
            {"inputs":{"t":3},"output":13},{"inputs":{"t":4},"output":14}],
        "experiment_points":[{"t":0},{"t":8}]});
    let result = dispatch(request.clone()).unwrap();
    assert_eq!(result["status"], "candidate_constructed");
    assert_eq!(result["verification"]["validation_passed"], false);
    assert_eq!(result["search"]["ambiguous_thresholds"], 1);
    let experiments = &result["experiments"];
    assert_eq!(experiments["status"], "experiments_ranked");
    assert_eq!(experiments["ranked_experiments"][0]["input"]["t"], 0);
    assert_eq!(experiments["ranked_experiments"][0]["distinct_outcomes"], 2);
    assert_eq!(
        experiments["verification"]["empirical_observations_performed"],
        false
    );
    assert_eq!(
        experiments["verification"]["shared_executor_executed"],
        true
    );
    let mut new_request = request;
    new_request
        .as_object_mut()
        .unwrap()
        .remove("experiment_points");
    let proposed = dispatch(new_request.clone()).unwrap();
    assert_eq!(
        proposed["experiments"]["point_origin"],
        "acquisition_gap_endpoints"
    );
    assert_eq!(
        proposed["experiments"]["real_world_feasibility_verified"],
        false
    );
    assert_eq!(proposed["experiments"]["discriminating_points"], 2);
    new_request["examples"]
        .as_array_mut()
        .unwrap()
        .push(json!({"inputs":{"t":0},"output":10}));
    let refined = dispatch(new_request).unwrap();
    assert_eq!(refined["expression"]["threshold"], 0);
    assert_ne!(refined["source_sha256"], result["source_sha256"]);
}

#[test]
fn split_and_resource_limits_do_not_silently_change_the_search_or_authority() {
    let mut limited = challenge(4);
    limited["max_splits"] = json!(1);
    let nofit = dispatch(limited.clone()).unwrap();
    assert_eq!(nofit["status"], "no_fit_in_requested_search");
    assert_eq!(nofit["candidate_constructed"], false);
    limited["memory_bytes"] = json!(100);
    assert_eq!(
        dispatch(limited.clone()).unwrap()["status"],
        "resource_blocked"
    );
    limited["memory_bytes"] = json!(8 << 20);
    limited["maximumWork"] = json!(1);
    assert_eq!(
        dispatch(limited.clone()).unwrap()["status"],
        "resource_blocked"
    );
    limited["model"] = json!("unsupported");
    assert!(dispatch(limited).unwrap_err().contains("E_INPUT"));
}

#[test]
fn existing_construct_request_discovers_a_resource_reservation_rule_without_model_hints() {
    // Same request shape and byte-reservation rule used by
    // ControlCognitionActivity and ControlCognitionRuntime.resourceReservation.
    let reserve = |bytes: i64| json!({"inputs":{"bytes":bytes},"output":(8i64<<20).max(8*bytes)});
    let samples = [
        64, 4096, 20_000, 1_048_575, 1_048_576, 1_048_577, 1_500_000, 2_500_000,
    ];
    let mut request = json!({"operation":"reasoning.synthesize","variables":["bytes"],"domain":{"bytes":[1,4_000_000]},
        "examples":samples.map(reserve),"validation":[reserve(100_000),reserve(3_200_000)]});
    let result = dispatch(request.clone()).unwrap();
    assert_eq!(result["search"]["splits"], 1);
    assert_eq!(result["verification"]["validation_passed"], true);
    assert_eq!(result["expression"]["op"], "if_lt");
    assert_eq!(result["verification"]["covered_leaves"], 2);
    request["validation"][1]["output"] = json!(-1);
    let rejected = dispatch(request.clone()).unwrap();
    assert_eq!(rejected["status"], "candidate_rejected");
    assert_eq!(rejected["source_sha256"], result["source_sha256"]);
    request["max_degree"] = json!(2);
    assert_eq!(
        dispatch(request).unwrap()["status"],
        "no_fit_in_requested_search"
    );
}

#[test]
fn guarded_optimization_checks_real_boundaries_narrowed_domain_and_rollback() {
    let root = tempfile::tempdir().unwrap();
    let x = json!({"op":"input","name":"x"});
    let n = |value: i64| json!({"op":"const","value":value});
    let left = json!({"op":"quot","args":[{"op":"add","args":[x,n(0)]},n(3)]});
    let right = json!({"op":"mul","args":[x,n(2)]});
    let expression = json!({"op":"if_lt","name":"x","threshold":-1,"args":[left,right]});
    let lo = -9_007_199_254_740_991i64;
    let domain = json!({"x":[lo,100]});
    // Doubling 'lo' would be unsafe. On the qualified integer region it is
    // unreachable and must stay unevaluated in both the verifier and WP09.
    let retained = dispatch(
        json!({"operation":"evolution.optimize","workspace":root.path(),"expression":expression,
        "domain":domain,"expectedCurrent":"","challengeCount":3}),
    )
    .unwrap();
    assert_eq!(retained["improved"], true);
    assert!(retained["savedRuntimeSteps"].as_u64().unwrap() > 0);
    let record =
        dispatch(json!({"operation":"evolution.inspect","workspace":root.path()})).unwrap();
    let inputs = record["record"]["retainedInputs"].as_array().unwrap();
    assert!(inputs.contains(&json!({"x":-2})) && inputs.contains(&json!({"x":-1})));
    for value in [lo, -23, -2, -1, 0, 100] {
        let v = dispatch(
            json!({"operation":"evolution.invoke","workspace":root.path(),"inputs":{"x":value}}),
        )
        .unwrap();
        assert_eq!(
            v["receipt"]["result"],
            if value < -1 { value / 3 } else { value * 2 }
        );
    }
    let mut verify = json!({"operation":"evolution.verify_current","workspace":root.path(),
        "expression":expression,"domain":domain,"expectedCurrent":retained["current"]});
    verify["expression"]["args"][0]["args"][1]["value"] = json!(4);
    assert!(dispatch(verify).unwrap_err().contains("E_PROOF"));
    let rollback=dispatch(json!({"operation":"evolution.rollback","workspace":root.path(),"expectedCurrent":retained["current"]})).unwrap();
    assert_eq!(rollback["current"], retained["baseline"]);
    let after = dispatch(
        json!({"operation":"evolution.invoke","workspace":root.path(),"inputs":{"x":-22}}),
    )
    .unwrap();
    assert_eq!(after["receipt"]["result"], -7);
}

#[test]
fn incomplete_or_invalid_programs_cannot_gain_guarded_qualification() {
    let n = |value: i64| json!({"op":"const","value":value});
    let guard = json!({"op":"if_lt","name":"x","threshold":0,"args":[n(1),n(2)]});
    let programs = [
        (guard.clone(), json!({"x":[0,10]}), "E_DOMAIN"),
        (guard.clone(), json!({"y":[-10,10]}), "E_SCOPE"),
        (
            json!({"op":"add","args":[guard,n(0)]}),
            json!({"x":[-10,10]}),
            "E_UNSUPPORTED",
        ),
        (
            json!({"op":"if_lt","name":"x","threshold":0,"args":[n(0),{"op":"mul","args":[{"op":"input","name":"x"},n(2)]}]}),
            json!({"x":[-10,9_007_199_254_740_991i64]}),
            "E_DOMAIN",
        ),
    ];
    for (expression, domain, code) in programs {
        let root = tempfile::tempdir().unwrap();
        let err = dispatch(
            json!({"operation":"evolution.optimize","workspace":root.path(),"expectedCurrent":"",
            "expression":expression,"domain":domain}),
        )
        .unwrap_err();
        assert!(err.starts_with(code), "{err}");
        let after =
            dispatch(json!({"operation":"evolution.inspect","workspace":root.path()})).unwrap();
        assert_eq!(after["current"], "");
    }
    let points = [0, 1, 2, 3, 4, 5].map(|v| json!({"inputs":{"a":v,"b":v},"output":v+1}));
    let collinear =
        dispatch(json!({"op":"reasoning.synthesize","model":"piecewise_affine","examples":points}))
            .unwrap();
    assert_eq!(collinear["status"], "no_fit_in_requested_search");
}

#[test]
fn an_execution_error_is_not_an_informative_empirical_outcome() {
    let x = json!({"op":"input","name":"x"});
    let undefined = json!({"op":"quot","args":[x,{"op":"const","value":0}]});
    let r = dispatch(
        json!({"operation":"reasoning.discriminate","points":[{"x":3}],
        "candidates":[{"id":"ok","expression":x},{"id":"bad","expression":undefined}]}),
    )
    .unwrap();
    assert_eq!(r["discriminating_points"], 0);
    assert_eq!(
        r["ranked_experiments"][0]["all_predictions_executed"],
        false
    );
    assert!(r["ranked_experiments"][0]["outcomes"][1]["error"].is_string());
}
