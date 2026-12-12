//! Cross-check a *pinned* active fit against an independent restricted method.
//! Do not turn a source comparison into a measurement, assessment or activation.
use asterion_store::persistence::hash;
use control_intelligence::dispatch;
use serde_json::{json, Value};

const RESERVE: &str = "class Q{static long reserve(int x){return Math.max(1000L,x*8L);}}";

fn measured(x: i64, v: i64) -> Value {
    json!({"inputs":{"x":x},"output":v,"source":{"kind":"observation","purpose":"acquisition",
        "id":"synthetic arithmetic","revision":"fixture-v1"}})
}
fn seeds(xs: &[i64]) -> Value {
    let rows = xs
        .iter()
        .map(|&n| measured(n, 1000.max(8 * n)))
        .collect::<Vec<_>>();
    json!({"model":"piecewise_affine","variables":["x"],"max_splits":1,"examples":rows})
}
fn fit(data: &Value) -> Value {
    dispatch(json!({"operation":"reasoning.refine","acquisition":data})).unwrap()
}
fn query(source: &str, fit: &Value) -> Value {
    json!({"operation":"reasoning.analyze_source",
        "files":[{"path":"Q.java","language":"java","source":source}],
        "semanticTarget":{"path":"Q.java","method":"reserve","domain":{"x":[0,550]},
            "sourceFileSha256":hash(source.as_bytes()),
            "compareAcquisition":{"acquisition":fit["acquisition"],"acquisitionSha256":fit["acquisitionSha256"],
                "sourceSha256":fit["sourceSha256"]}}})
}
fn result(q: Value) -> Value {
    let reply = dispatch(q.clone()).unwrap();
    let sem = &reply["semantics"];
    let pair = &sem["comparison"];
    assert_eq!(
        pair["schema"],
        "asterion.control.java.bounded-acquisition-comparison/1"
    );
    assert_eq!(
        pair["reference"]["sourceFileSha256"],
        q["semanticTarget"]["sourceFileSha256"]
    );
    let pin = &q["semanticTarget"]["compareAcquisition"];
    assert_eq!(
        pair["candidate"]["acquisitionSha256"],
        pin["acquisitionSha256"]
    );
    assert_eq!(
        pair["candidate"]["inducedSourceSha256"],
        pin["sourceSha256"]
    );
    assert_eq!(
        pair["candidate"]["observationsReplayed"],
        pin["acquisition"]["examples"].as_array().unwrap().len()
    );
    for name in ["sourceSha256", "packageRevision"] {
        assert_eq!(pair["candidate"][name].as_str().unwrap().len(), 64);
    }
    for k in [
        "javaExecuted",
        "heldoutAssessmentPerformed",
        "authorizedForActivation",
        "activationPerformed",
        "observationsRecorded",
        "retained",
        "generalIntelligenceQualified",
    ] {
        assert_eq!(pair[k], false, "{k}");
    }
    assert!(pair.get("acquisition").is_none());
    assert!(pair["candidate"].get("examples").is_none());
    assert!(pair["candidate"].get("method").is_none());
    assert!(pair["candidate"].get("sourceFileSha256").is_none());
    sem.clone()
}

#[test]
fn ambiguous_fitted_rule_is_refuted_then_independent_measurements_recover_the_source_relation() {
    let seed = seeds(&[0, 100, 150, 500]);
    let initial = fit(&seed);
    assert_eq!(initial["status"], "measurement_needed");
    let dir = tempfile::tempdir().unwrap();
    let mut q = query(RESERVE, &initial);
    q["workspace"] = json!(dir.path());
    let sem = result(q.clone());
    let pair = &sem["comparison"];
    assert_eq!(pair["status"], "different");
    let w = &pair["witness"];
    let x = w["inputs"]["x"].as_i64().unwrap();
    assert!((126..150).contains(&x));
    assert_eq!(w["reference"], 8 * x);
    assert_eq!(w["candidate"], 1000);
    assert_eq!(w["sourceReplay"]["reference"]["result"], 8 * x);
    assert!(w["sourceReplay"].get("candidate").is_none());
    assert_eq!(w["bothPackagesReplayed"], true);
    assert_eq!(w["newMeasurement"], false);
    assert_eq!(
        result(q),
        sem,
        "synthetic comparison must replay deterministically"
    );

    // A real host observation, not the comparison result, advances acquisition.
    let mut next = initial.clone();
    let mut rounds = 0;
    while next["status"] == "measurement_needed" {
        let p = &next["probe"];
        let x = p["inputs"]["x"].as_i64().unwrap();
        let mut row = measured(x, 1000.max(8 * x));
        row["proposal"] = p["proposal"].clone();
        next=dispatch(json!({"operation":"reasoning.refine","acquisition":next["acquisition"],"observation":row})).unwrap();
        rounds += 1;
        assert!(rounds < 10);
    }
    assert!(rounds > 0);
    let aligned = result(query(RESERVE, &next));
    let comparison = &aligned["comparison"];
    assert_eq!(comparison["status"], "equivalent");
    assert_eq!(comparison["equivalenceEstablished"], true);
    assert_eq!(comparison["witness"], Value::Null);
    assert_eq!(comparison["evaluatedPairs"], 0);
    assert_ne!(
        comparison["candidate"]["acquisitionSha256"],
        pair["candidate"]["acquisitionSha256"]
    );
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn one_unsampled_discrepancy_keeps_its_original_source_guard_and_exact_input() {
    let learned = fit(&seeds(&[0, 124, 125, 126, 500]));
    let broken =
        "class Q {static long reserve(int x){if(x==137)return 0;return Math.max(1000L,x*8L);}}";
    let mut q = query(broken, &learned);
    q["semanticTarget"]["domain"] = json!({"x":[-4_000_000,4_000_000]});
    let sem = result(q);
    let w = &sem["comparison"]["witness"];
    assert_eq!(w["inputs"], json!({"x":137}));
    assert_eq!(w["reference"], 0);
    assert_eq!(w["candidate"], 1096);
    let events = &w["sourceReplay"]["reference"]["events"];
    assert_eq!(events[0]["taken"], true);
    assert_eq!(events[0]["operatorByte"], broken.find("==").unwrap());
    assert_eq!(events[1]["byte"], broken.find("return 0").unwrap());
}

#[test]
fn pinned_acquisition_is_not_a_caller_supplied_expression_or_evaluator_label_channel() {
    let learned = fit(&seeds(&[0, 124, 125, 126, 500]));
    let original = query(RESERVE, &learned);
    for i in 0..15 {
        let mut q = original.clone();
        let t = &mut q["semanticTarget"];
        match i {
            0 => {
                t.as_object_mut().unwrap().remove("sourceFileSha256");
            }
            1 => t["compareAcquisition"]["sourceSha256"] = json!("0".repeat(64)),
            2 => t["compareAcquisition"]["acquisitionSha256"] = json!("0".repeat(64)),
            3 => t["compareAcquisition"]["acquisition"]["examples"][0]["output"] = json!(5),
            4 => {
                t["compareAcquisition"]["acquisition"]["examples"][0]["source"]["purpose"] =
                    json!("holdout")
            }
            5 => t["compareAcquisition"]["acquisition"]["validation"] = json!([]),
            6 => t["compareAcquisition"]["expression"] = json!({"op":"const","value":0}),
            7 => t["compareAcquisition"]["acquisition"]["examples"][0]["inputs"]["y"] = json!(1),
            8 => t["comparePath"] = json!("other.java"),
            9 => t["diagnoseOverflow"] = json!(true),
            10 => t["points"] = json!([{"x":42}]),
            11 => t["challengeCount"] = json!(1),
            12 => q["validation"] = json!([{"inputs":{"x":5},"output":1}]),
            13 => t["compareAcquisition"] = Value::Null,
            14 => {
                t["compareAcquisition"]["acquisition"]["examples"][0]["source"]["revision"] =
                    json!("different")
            }
            _ => unreachable!(),
        }
        assert!(dispatch(q).is_err(), "unverified case {i}");
    }
    let mut bare = seeds(&[0, 124, 125, 126, 500]);
    bare["examples"][1]
        .as_object_mut()
        .unwrap()
        .remove("source");
    assert!(dispatch(query(RESERVE, &fit(&bare)))
        .unwrap_err()
        .starts_with("E_EVIDENCE"));
    let mut out = original;
    out["semanticTarget"]["domain"] = json!({"x":[1,550]});
    assert!(dispatch(out).unwrap_err().starts_with("E_DOMAIN"));
}

#[test]
fn acquisition_comparison_shares_one_work_memory_and_execution_grant() {
    let original = query(RESERVE, &fit(&seeds(&[0, 100, 150, 500])));
    let sem = result(original.clone());
    let work = sem["workUnits"].as_u64().unwrap();
    let mut exact = original.clone();
    exact["maximumWork"] = json!(work);
    assert_eq!(result(exact), sem);
    for key in [
        "maximumWork",
        "memory_bytes",
        "execution_budget",
        "executionBudget",
    ] {
        let mut q = original.clone();
        q[key] = match key {
            "maximumWork" => json!(work - 1),
            "memory_bytes" => json!((16 << 20) + 50000),
            _ => json!({"maxSteps":1}),
        };
        assert!(dispatch(q).is_err(), "{key}");
    }
}

#[test]
fn successful_samples_alone_do_not_prove_a_nested_quotient() {
    let rows = [0, 6, 12, 24].map(|x| measured(x, x / 6));
    let learned = fit(&json!({"model":"piecewise_affine","max_splits":0,"examples":rows}));
    let mut q = query(
        "class Q {static long reserve(int x){return (x/3)/2;}}",
        &learned,
    );
    q["semanticTarget"]["domain"] = json!({"x":[-1000000,1000000]});
    let sem = result(q);
    assert_eq!(sem["comparison"]["status"], "inconclusive");
    assert_eq!(sem["comparison"]["equivalenceEstablished"], false);
    assert_eq!(sem["comparison"]["witness"], Value::Null);
}

#[test]
fn an_observed_interior_conflict_cannot_be_lost_when_both_domain_edges_match() {
    // At every deterministic corner and for all even x the source agrees
    // with the observed constant. The interior observation x=1 refutes it.
    // A nonlinear numerator is outside the affine quotient probe grammar.
    let rows = [0, 1, 2, 4].map(|x| measured(x, 0));
    let learned = fit(&json!({"model":"piecewise_affine","max_splits":0,"examples":rows}));
    let mut q = query(
        "class Q {static long reserve(int x){long y=(long)x*x;return y-2*(y/2);}}",
        &learned,
    );
    q["semanticTarget"]["domain"] = json!({"x":[0,1_000_000]});
    let sem = result(q);
    let pair = &sem["comparison"];
    assert_eq!(pair["status"], "different");
    assert_eq!(pair["candidate"]["observationsComparedToSource"], 4);
    assert_eq!(pair["candidate"]["observationDisagreements"], 1);
    let w = &pair["witness"];
    assert_eq!(w["inputs"], json!({"x":1}));
    assert_eq!(w["probe"]["kind"], "replayed_acquisition_input");
    assert_eq!(w["reference"], 1);
    assert_eq!(w["candidate"], 0);
    assert_eq!(w["bothPackagesReplayed"], true);
    assert_eq!(w["newMeasurement"], false);
    assert_eq!(w["sourceReplay"]["reference"]["result"], 1);
}

#[test]
fn matching_hashes_never_override_measurement_scope_or_allow_unlabeled_replay() {
    // Recompute the real acquisition digest after each mutation. Merely
    // rejecting stale pins would not test the independent evidence boundary.
    let original = query(RESERVE, &fit(&seeds(&[0, 124, 125, 126, 500])));
    for i in 0..9 {
        let mut q = original.clone();
        let pin = &mut q["semanticTarget"]["compareAcquisition"];
        let data = &mut pin["acquisition"];
        let row = &mut data["examples"][1];
        match i {
            0 => row["source"]["purpose"] = json!("holdout"),
            1 => row["source"]["kind"] = json!("hypothesis"),
            2 => row["source"]["revision"] = json!("  "),
            3 => row["expected"] = json!(1000),
            4 => data["validation"] = json!([{"inputs":{"x":4},"output":1000}]),
            5 => row["output"] = json!("1000"),
            6 => row["inputs"]["x"] = json!("124"),
            7 => row["proposal"] = json!({"origin":"unverified"}),
            _ => row["proposal"] = json!("not a proposal ID"),
        }
        let digest = hash(&asterion_store::operative::canonical(data).unwrap());
        pin["acquisitionSha256"] = json!(digest);
        assert!(dispatch(q).is_err(), "recomputed input {i}");
    }
}

#[test]
fn specialized_parameters_are_not_free_acquisition_axes() {
    let source =
        "class Q {static long reserve(long base, int x) {return base+Math.max(1000L,x*8L);}}";
    let fitted = fit(&seeds(&[0, 124, 125, 126, 500]));
    let mut q = query(source, &fitted);
    q["semanticTarget"]["bindings"] = json!({"base":0});
    assert_eq!(
        result(q.clone())["comparison"]["equivalenceEstablished"],
        true
    );
    q["semanticTarget"]["bindings"]["base"] = json!(7);
    let differing = result(q.clone());
    let pair = &differing["comparison"];
    assert_eq!(pair["candidate"]["observationDisagreements"], 5);
    assert_eq!(pair["witness"]["reference"], 1007);
    assert_eq!(pair["witness"]["candidate"], 1000);
    q["semanticTarget"]["domain"]["base"] = json!([0, 5]);
    assert!(dispatch(q).unwrap_err().starts_with("E_SCOPE"));
}

fn flagged_delay() -> Value {
    let mut rows = Vec::new();
    for now in [10_i64, 3000] {
        for enabled in [0_i64, 1] {
            let mut row = measured(0, now + 60000 * enabled);
            row["inputs"] = json!({"now":now,"enabled":enabled});
            rows.push(row);
        }
    }
    let learned = fit(&json!({"model":"piecewise_affine","max_splits":0,"examples":rows}));
    let mut q=query("class Flag {static long reserve(long now,int enabled){return now+60000L*enabled*enabled;}}",&learned);
    q["semanticTarget"]["domain"] = json!({"now":[0,3_000_000_000_000_i64],"enabled":[0,1]});
    q
}

#[test]
fn polynomial_grid_certifies_a_measured_flag_over_a_wide_clock_without_claiming_unbounded_identity()
{
    let q = flagged_delay();
    let sem = result(q.clone());
    let comparison = &sem["comparison"];
    assert_eq!(comparison["status"], "equivalent");
    assert_eq!(comparison["evaluatedPairs"], 4);
    let region = &comparison["regions"][0];
    assert_eq!(region["method"], "exact_bounded_integer_polynomial_grid");
    assert_eq!(region["domain"], q["semanticTarget"]["domain"]);
    assert_eq!(region["degreeBounds"], json!({"enabled":2,"now":1}));
    assert_eq!(region["grid"], json!({"enabled":[0,1],"now":[0,1]}));
    assert_eq!(region["inputOrder"], json!(["enabled", "now"]));
    assert_eq!(region["checkedInputs"], 4);
    assert_eq!(region["bothPackagesReplayed"], true);
    // SHA-256 of four independently computed big-endian signed i64 rows:
    // (enabled,now,result) = (0,0,0),(1,0,60000),(0,1,1),(1,1,60001).
    assert_eq!(
        region["rowsSha256"],
        "855cb01a423c5138213146723f7aca56e82c08a9e825d1d486c84865085e2087"
    );
    assert_eq!(result(q.clone()), sem);

    let mut wider = q;
    wider["semanticTarget"]["domain"]["enabled"] = json!([0, 2]);
    let disproved = result(wider);
    let w = &disproved["comparison"]["witness"];
    assert_eq!(w["inputs"]["enabled"], 2);
    assert_eq!(
        w["reference"].as_i64().unwrap() - w["candidate"].as_i64().unwrap(),
        120000
    );
    assert_eq!(w["bothPackagesReplayed"], true);
}

#[test]
fn polynomial_grid_exposes_an_unseen_disagreement_when_all_acquisition_inputs_and_corners_agree() {
    let rows = [0, 1, 999].map(|x| measured(x, 0));
    let learned = fit(&json!({"model":"piecewise_affine","max_splits":0,"examples":rows}));
    let mut q = query(
        "class Q {static long reserve(int x){return x*(x-1L)*(x-999L);}}",
        &learned,
    );
    q["semanticTarget"]["domain"] = json!({"x":[0,999]});
    let sem = result(q.clone());
    let comparison = &sem["comparison"];
    assert_eq!(comparison["status"], "different");
    assert_eq!(comparison["candidate"]["observationDisagreements"], 0);
    let w = &comparison["witness"];
    assert_eq!(w["inputs"], json!({"x":2}));
    assert_eq!(w["probe"]["kind"], "bounded_polynomial_grid");
    assert_eq!(w["probe"]["index"], 2);
    assert_eq!(w["reference"], -1994);
    assert_eq!(w["sourceReplay"]["reference"]["result"], -1994);
    assert_eq!(w["candidate"], 0);
    assert_eq!(w["bothPackagesReplayed"], true);
    assert_eq!(w["newMeasurement"], false);
    q["semanticTarget"]["exhaustiveLimit"] = json!(3);
    let limited = result(q);
    assert_eq!(limited["comparison"]["status"], "inconclusive");
    assert!(limited["comparison"]["witness"].is_null());
}

#[test]
fn polynomial_grid_is_not_an_unmetered_evaluator() {
    let q = flagged_delay();
    let mut limited = q.clone();
    limited["semanticTarget"]["exhaustiveLimit"] = json!(3);
    let unproved = result(limited);
    assert_eq!(unproved["comparison"]["status"], "inconclusive");
    assert_eq!(unproved["comparison"]["equivalenceEstablished"], false);
    let mut exact = q;
    let numeric = result(exact.clone());
    let work = numeric["workUnits"].as_u64().unwrap();
    exact["maximumWork"] = json!(work);
    assert_eq!(result(exact.clone()), numeric);
    exact["maximumWork"] = json!(work - 1);
    assert!(dispatch(exact).unwrap_err().starts_with("E_RESOURCE"));
}

#[test]
fn guarded_cell_in_a_fitted_program_has_native_but_not_invented_source_evidence() {
    let learned = fit(&seeds(&[0, 124, 125, 126, 500]));
    let sem = result(query(RESERVE, &learned));
    let comparison = &sem["comparison"];
    assert_eq!(comparison["status"], "equivalent");
    assert_eq!(
        comparison["reference"]["guardCoverage"],
        sem["guardCoverage"]
    );
    assert_eq!(sem["guardCoverage"]["checkedCells"], 2);
    let candidate = &comparison["candidate"];
    assert_eq!(candidate["guardCoverage"]["checkedCells"], 2);
    assert_eq!(
        candidate["guardCoverage"]["rowsSha256"]
            .as_str()
            .unwrap()
            .len(),
        64
    );
    assert!(candidate.get("sourceInterpreter").is_none());
    assert_eq!(comparison["heldoutAssessmentPerformed"], false);
    assert_eq!(comparison["retained"], false);
}
