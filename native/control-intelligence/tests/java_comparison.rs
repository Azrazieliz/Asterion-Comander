//! Differential analysis is deliberately independent of the activation gate.
//! These are synthetic pure arithmetic methods, never run in a JVM by Rust.
use control_intelligence::dispatch;
use serde_json::{json, Value};

fn compare(before: &str, after: &str, lo: i64, hi: i64) -> Value {
    let file = |path: &str, body: &str| {
        json!({"path":path,"language":"java",
        "source":format!("class Size {{static long amount(long x){{{body}}}}}")})
    };
    json!({"operation":"reasoning.analyze_source","files":[file("prior.java",before),file("candidate.java",after)],
        "semanticTarget":{"path":"prior.java","method":"amount","comparePath":"candidate.java",
            "domain":{"x":[lo,hi]}}})
}
fn decision(q: Value) -> Value {
    let result = dispatch(q).unwrap();
    let d = &result["semantics"]["comparison"];
    assert_eq!(d["activationPerformed"], false);
    assert_eq!(d["javaExecuted"], false);
    assert_eq!(
        d["reference"]["sourceFileSha256"],
        result["files"][0]["source_sha256"]
    );
    assert_eq!(
        d["candidate"]["sourceFileSha256"],
        result["files"][1]["source_sha256"]
    );
    d.clone()
}

#[test]
fn different_guard_tie_conventions_are_equivalent_on_their_exact_common_refinement() {
    let q = compare(
        "return Math.max(8L<<20,8*x);",
        "return Math.max(x*8L,8L<<20);",
        64,
        4_000_000,
    );
    let result = decision(q);
    assert_eq!(result["status"], "equivalent");
    assert_eq!(result["regions"].as_array().unwrap().len(), 3);
    assert_eq!(
        result["regions"][1]["domain"]["x"],
        json!([1048576, 1048576])
    );
    assert_eq!(result["witness"], Value::Null);
    assert_eq!(result["equivalenceEstablished"], true);
    assert_eq!(result["authorizedForActivation"], false);
}

#[test]
fn a_single_wrong_integer_inside_a_large_interval_yields_an_executable_regression_case() {
    let q = compare(
        "return 2*x+1;",
        "if(x<137)return x+x+1;if(x<138)return 0;return x+x+1;",
        -4_000_000,
        4_000_000,
    );
    let d = decision(q);
    assert_eq!(d["status"], "different");
    assert_eq!(d["equivalenceEstablished"], false);
    assert_eq!(d["witness"]["inputs"]["x"], 137);
    assert_eq!(d["witness"]["reference"], 275);
    assert_eq!(d["witness"]["candidate"], 0);
    assert_eq!(d["witness"]["bothPackagesReplayed"], true);
}

#[test]
fn no_sample_disagreement_is_not_a_proof_for_unsupported_nested_quotient_algebra() {
    // No shared quotient term. Nested truncation does not qualify for
    // polynomial substitution, even if the bounded behavior agrees.
    let a = "return (x/3)/2;";
    let b = "return x/6;";
    let large = decision(compare(a, b, -1_000_000, 1_000_000));
    assert_eq!(large["status"], "inconclusive");
    assert_eq!(large["equivalenceEstablished"], false);
    assert_eq!(large["witness"], Value::Null);
    let small = decision(compare(a, b, -5, 5));
    assert_eq!(small["status"], "equivalent");
    assert_eq!(
        small["regions"][0]["method"],
        "exhaustive_bounded_integer_domain"
    );
    assert_eq!(small["regions"][0]["checkedInputs"], 11);
}

#[test]
fn source_pins_distinct_files_signature_and_one_work_grant_are_required() {
    let q = compare("return 4*x+1;", "return x*4+1;", -20, 20);
    for k in 0..5 {
        let mut bad = q.clone();
        match k {
            0 => bad["semanticTarget"]["comparePath"] = json!("prior.java"),
            1 => bad["semanticTarget"]["comparePath"] = json!("missing.java"),
            2 => bad["semanticTarget"]["compareSourceFileSha256"] = json!("wrong"),
            3 => {
                bad["files"][1]["source"] =
                    json!("class S {static long amount(int x){return 4*x+1;}}")
            }
            _ => bad["files"][1]["language"] = json!("rust"),
        }
        assert!(dispatch(bad).is_err(), "case {k}");
    }
    let mut q = q;
    q["semanticTarget"]["domain"] = json!({"x":[3,3]});
    let mut alone = q.clone();
    alone["semanticTarget"]
        .as_object_mut()
        .unwrap()
        .remove("comparePath");
    let single = dispatch(alone).unwrap()["semantics"]["workUnits"]
        .as_u64()
        .unwrap();
    let mut tight = q;
    tight["maximumWork"] = json!(single + 5);
    assert!(dispatch(tight).unwrap_err().contains("E_RESOURCE"));
}

#[test]
fn a_changed_private_helper_yields_a_witness_without_touching_the_retained_contract() {
    let mut q = compare("return x;", "return x;", 0, 100);
    for (i, k) in [5, 6].iter().enumerate() {
        q["files"][i]["source"]=json!(format!("class S {{static long amount(long x){{return times(x);}} private static long times(long z){{return z*{k};}}}}"));
    }
    let root = tempfile::tempdir().unwrap();
    q["workspace"] = json!(root.path());
    let result = decision(q);
    let x = result["witness"]["inputs"]["x"].as_i64().unwrap();
    assert_eq!(result["witness"]["reference"], 5 * x);
    assert_eq!(result["witness"]["candidate"], 6 * x);
    assert_ne!(x, 0);
    assert!(root.path().read_dir().unwrap().next().is_none());
}

#[test]
fn different_guard_axes_and_order_are_partitioned_in_the_same_input_box() {
    let mut q = compare("return 1;", "return 2;", -100, 100);
    q["files"][0]["source"] = json!(
        "class S{static long amount(long x,int y){if(x<0)return 3;if(y<0)return 3;return x+y;}}"
    );
    q["files"][1]["source"] = json!(
        "class S{static long amount(long x,int y){if(y<0)return 3;if(x<0)return 3;return y+x;}}"
    );
    q["semanticTarget"]["domain"]["y"] = json!([-500, 600]);
    let exact = decision(q.clone());
    assert_eq!(exact["status"], "equivalent");
    assert_eq!(exact["regions"].as_array().unwrap().len(), 4);
    // Same names/types, but the caller-visible order has changed.
    q["files"][1]["source"] = json!(
        "class S{static long amount(int y,long x){if(y<0)return 3;if(x<0)return 3;return y+x;}}"
    );
    assert!(dispatch(q).unwrap_err().contains("E_SCOPE"));
}

#[test]
fn an_unproved_first_region_cannot_mask_a_later_reproducible_difference() {
    let mut q = compare(
        "if(x<100)return (x/3)/2; return 6;",
        "if(x<100)return x/6; return 7;",
        -10000,
        10000,
    );
    let result = decision(q.clone());
    assert_eq!(result["status"], "different");
    assert_eq!(result["regions"][0]["method"], "unproved");
    assert!(result["witness"]["inputs"]["x"].as_i64().unwrap() >= 100);
    q["semanticTarget"]
        .as_object_mut()
        .unwrap()
        .remove("comparePath");
    q["semanticTarget"]["compareSourceFileSha256"] =
        result["candidate"]["sourceFileSha256"].clone();
    assert!(
        dispatch(q).is_err(),
        "orphaned candidate pin must not silently skip comparison"
    );
}

#[test]
fn differential_witness_replays_original_java_syntax_and_exact_live_branch_sites() {
    let q = compare(
        "return 2*x+1;",
        "if(x<137)return x+x+1;if(x<138)return 0;return x+x+1;",
        -4_000_000,
        4_000_000,
    );
    let revised = q["files"][1]["source"].as_str().unwrap();
    let expected_return = revised.find("return 0").unwrap();
    let response = dispatch(q).unwrap();
    let sem = &response["semantics"];
    let rows = sem["checks"].as_array().unwrap();
    assert_eq!(sem["sourceCheckedInputs"], rows.len());
    for row in rows {
        assert_eq!(row["sourceInterpreter"], row["actual"]);
    }
    let trace = &sem["comparison"]["witness"]["sourceReplay"];
    assert_eq!(trace["reference"]["result"], 275);
    assert_eq!(trace["candidate"]["result"], 0);
    assert_eq!(trace["candidate"]["complete"], true);
    let events = trace["candidate"]["events"].as_array().unwrap();
    assert_eq!(events.len(), 3);
    assert_eq!(events[0]["event"], "guard");
    assert_eq!(events[0]["taken"], false);
    assert_eq!(events[1]["taken"], true);
    assert_eq!(events[2]["event"], "return");
    assert_eq!(events[2]["byte"], expected_return);
}

#[test]
fn checked_source_execution_tracks_the_changed_helper_without_replaying_dead_calls() {
    let mut q = compare("return x;", "return x;", 1, 500);
    for (i, k) in [5, 6].iter().enumerate() {
        q["files"][i]["source"]=json!(format!("class S {{static long amount(long x){{if(x<0)return times(999);return times(x);}} private static long times(long z){{return z*{k};}}}}"));
    }
    let d = decision(q);
    let trace = &d["witness"]["sourceReplay"]["candidate"];
    let events = trace["events"].as_array().unwrap();
    assert_eq!(
        events
            .iter()
            .filter(|e| e["event"] == "call" && e["method"] == "times")
            .count(),
        1
    );
    let multiply = events.iter().find(|e| e["operator"] == "mul").unwrap();
    assert_eq!(multiply["right"], 6);
    assert_eq!(multiply["left"], d["witness"]["inputs"]["x"]);
    assert_eq!(multiply["value"], d["witness"]["candidate"]);
    assert_eq!(trace["result"], d["witness"]["candidate"]);
    assert_eq!(d["javaExecuted"], false);
}

#[test]
fn identical_integer_quotients_can_be_reordered_but_not_silently_substituted() {
    for (a, b, count) in [
        ("return (x/3)*3;", "return 3*(x/3);", 1),
        ("return (x/3)*7+5*(x/11);", "return (x/11)*5+7*(x/3);", 2),
        ("return (1+(x/15))*15;", "return (x/15)*15+15;", 1),
        ("return (x/17)*(x/17);", "return 0+(x/17)*(x/17);", 1),
    ] {
        let d = decision(compare(a, b, -4_000_000, 4_000_000));
        assert_eq!(d["status"], "equivalent", "{a}");
        assert_eq!(d["evaluatedPairs"], 0);
        let proof = &d["regions"][0];
        assert_eq!(
            proof["method"],
            "exact_identity_over_shared_truncated_quotients"
        );
        assert_eq!(proof["atoms"].as_array().unwrap().len(), count);
        for atom in proof["atoms"].as_array().unwrap() {
            assert_eq!(atom["expressionSha256"].as_str().unwrap().len(), 64);
        }
        assert_eq!(d["comparisonRevision"].as_str().unwrap().len(), 64);
        assert_eq!(d["authorizedForActivation"], false);
    }
    let unequal = decision(compare(
        "return (x/3)*7+5*(x/11);",
        "return (x/11)*7+5*(x/3);",
        -4_000_000,
        4_000_000,
    ));
    assert_eq!(unequal["status"], "different");
    assert_ne!(
        unequal["witness"]["reference"],
        unequal["witness"]["candidate"]
    );
}

#[test]
fn positive_and_negative_toward_zero_quotient_edges_expose_single_tick_regressions() {
    let period = 31_536_000_000i64;
    let a = "return x/31536000000L;";
    let b = "return (x+1)/31536000000L;";
    for (before, after, lo, hi, expected) in [
        (a, b, 0, period + 3, period - 1),
        (a, b, -period - 3, -1, -period),
        (
            "return (-x)/31536000000L;",
            "return (1-x)/31536000000L;",
            2,
            period + 11,
            period,
        ),
        (
            "return (3*x)/31536000000L;",
            "return (3*x-1)/31536000000L;",
            2,
            period / 3 + 3,
            period / 3,
        ),
    ] {
        let d = decision(compare(before, after, lo, hi));
        assert_eq!(d["status"], "different");
        let w = &d["witness"];
        assert_eq!(w["inputs"]["x"], expected);
        assert_eq!(w["probe"]["kind"], "affine_integer_quotient_boundary");
        assert_eq!(w["probe"]["axis"], "x");
        assert_eq!(w["bothPackagesReplayed"], true);
        assert_ne!(w["reference"], w["candidate"]);
        assert_eq!(w["sourceReplay"]["reference"]["result"], w["reference"]);
        assert_eq!(w["sourceReplay"]["candidate"]["result"], w["candidate"]);
        assert!(d["evaluatedPairs"].as_u64().unwrap() <= 16);
    }
}

#[test]
fn pure_schedule_arithmetic_refactor_and_off_by_one_are_separated_without_activation() {
    let mut q = compare("return x;", "return x;", 0, 1);
    let source = |elapsed: &str| {
        format!("class S{{static long next(long due,long now,int interval){{if(interval==0)return 0;long period=Math.multiplyExact(interval,60000L);if(now<due)return due;return due+period+({elapsed})*period;}}}}")
    };
    q["files"][0]["source"] = json!(include_str!(
        "../../../android/app/src/main/java/com/asterion/control/AssistantSchedulePlan.java"
    ));
    q["files"][1]["source"] = json!(source("(now-due)/period"));
    let due = 1_700_000_000_000i64;
    let period = 525600i64 * 60000;
    let t = &mut q["semanticTarget"];
    t["method"] = json!("next");
    t["domain"] = json!({"now":[0,due+period+17]});
    t["bindings"] = json!({"due":due,"interval":525600});
    let exact = decision(q.clone());
    assert_eq!(exact["status"], "equivalent");
    assert_eq!(
        exact["regions"][1]["method"],
        "exact_identity_over_shared_truncated_quotients"
    );
    q["files"][1]["source"] = json!(source("(now-due+1)/period"));
    let different = decision(q);
    assert_eq!(different["status"], "different");
    let w = &different["witness"];
    assert_eq!(w["inputs"]["now"], due + period - 1);
    assert_eq!(w["reference"], due + period);
    assert_eq!(w["candidate"], due + period * 2);
    assert_eq!(w["probe"]["axis"], "now");
    assert_eq!(different["authorizedForActivation"], false);
}

#[test]
fn transition_probes_are_challenges_not_a_domain_equivalence_criterion() {
    let d = decision(compare(
        "return (x/3)/2;",
        "return x/6;",
        -4_000_000,
        4_000_000,
    ));
    assert_eq!(d["status"], "inconclusive");
    assert_eq!(d["equivalenceEstablished"], false);
    assert_eq!(d["witness"], Value::Null);
    assert!(d["quotientProbes"].as_u64().unwrap() > 0);
}

#[test]
fn transition_probes_use_integer_indices_even_near_wp09_safe_limit_and_try_other_axes() {
    let limit = 9_007_199_254_740_990i64;
    let d = decision(compare(
        "return x/9007199254740990L;",
        "return (x+1)/9007199254740990L;",
        0,
        limit,
    ));
    assert_eq!(d["witness"]["inputs"]["x"], limit - 1);
    let mut q = compare("return x;", "return x;", -100, 1_000_005);
    q["semanticTarget"]["domain"]["y"] = json!([-1, 1]);
    q["files"][0]["source"] =
        json!("class S {static long amount(long x,int y){return y*(x/1000000);}}");
    q["files"][1]["source"] =
        json!("class S {static long amount(long x,int y){return y*((x+1)/1000000);}}");
    let d = decision(q);
    let w = &d["witness"];
    assert_eq!(d["status"], "different");
    assert_eq!(w["probe"]["axis"], "x");
    assert_eq!(w["inputs"]["x"], 999999);
    assert_ne!(w["inputs"]["y"], 0);
}

#[test]
fn comparison_grant_covers_new_probes_and_proofs_not_just_compilation() {
    for (a, b) in [
        ("return x/7;", "return (x+1)/7;"),
        ("return (x/3)*3;", "return 3*(x/3);"),
    ] {
        let mut q = compare(a, b, 0, 12);
        // Make fresh points duplicates of explicit checks so this exact
        // work receipt does not depend on entropy or sample collisions.
        q["semanticTarget"]["points"] = json!((0..=12).map(|x| json!({"x":x})).collect::<Vec<_>>());
        q["semanticTarget"]["exhaustiveLimit"] = json!(1);
        let result = dispatch(q.clone()).unwrap();
        let sem = &result["semantics"];
        let spent = sem["workUnits"].as_u64().unwrap();
        q["maximumWork"] = json!(spent - 1);
        assert!(dispatch(q).unwrap_err().contains("E_RESOURCE"));
    }
}

#[test]
fn arithmetic_inside_a_method_can_compose_guards_without_losing_their_tie_regions() {
    let a = "return 7L+Math.max(1000L,x*8L)+Math.min(7*x+1,23-5*x);";
    let b = "return Math.min(23-5*x,7*x+1)+7L+Math.max(x*8L,1000L);";
    let same = decision(compare(a, b, -4_000_000, 4_000_000));
    assert_eq!(same["status"], "equivalent");
    assert_eq!(same["evaluatedPairs"], 0);
    assert!(same["regions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["domain"]["x"] == json!([125, 125])));
    // A single interior difference built without a top-level conditional
    // must not be hidden by agreement at both ends or broad random probes.
    let pulse = "return Math.max(x-136,0)-2*Math.max(x-137,0)+Math.max(x-138,0);";
    let delta = decision(compare("return 0;", pulse, -4_000_000, 4_000_000));
    assert_eq!(delta["status"], "different");
    assert_eq!(delta["witness"]["inputs"]["x"], 137);
    assert_eq!(delta["witness"]["reference"], 0);
    assert_eq!(delta["witness"]["candidate"], 1);
    assert_eq!(delta["witness"]["bothPackagesReplayed"], true);
}

fn two_axes(a: &str, b: &str, x: [i64; 2], y: [i64; 2]) -> Value {
    let mut q = compare("return 0;", "return 0;", x[0], x[1]);
    for (index, body) in [a, b].iter().enumerate() {
        q["files"][index]["source"] = json!(format!(
            "class Q {{static long amount(long x,long y){{{body}}}}}"
        ));
    }
    q["semanticTarget"]["domain"]["y"] = json!(y);
    q
}

#[test]
fn polynomial_grid_uses_distinct_signed_integers_and_cartesian_not_diagonal_points() {
    let signed = decision(two_axes(
        "return x*x*x+y;",
        "return x+y;",
        [-1, 1],
        [-1000000, 1000000],
    ));
    assert_eq!(signed["status"], "equivalent");
    let r = &signed["regions"][0];
    assert_eq!(r["grid"], json!({"x":[-1,1],"y":[-1000000,-999999]}));
    assert_eq!(r["checkedInputs"], 6);
    let difference = decision(two_axes("return x*y;", "return x*x;", [0, 1000], [0, 1000]));
    assert_eq!(difference["status"], "different");
    let w = &difference["witness"];
    assert_eq!(w["inputs"], json!({"x":1,"y":0}));
    assert_eq!(w["probe"]["kind"], "bounded_polynomial_grid");
    assert_eq!(w["reference"], 0);
    assert_eq!(w["candidate"], 1);
    assert_eq!(w["bothPackagesReplayed"], true);
}

#[test]
fn polynomial_grid_never_crosses_a_guard_or_reuses_the_exhaustion_grant() {
    let mut q = two_axes(
        "if(y<0)return x*x+y;return x*x-y;",
        "if(y<0)return x+y;return x-y;",
        [0, 1],
        [-1_000_000, 1_000_000],
    );
    q["semanticTarget"]["exhaustiveLimit"] = json!(8);
    let all = decision(q.clone());
    assert_eq!(all["status"], "equivalent");
    assert_eq!(all["regions"].as_array().unwrap().len(), 2);
    assert_eq!(all["regions"][0]["grid"]["y"], json!([-1_000_000, -999999]));
    assert_eq!(all["regions"][1]["grid"]["y"], json!([0, 1]));
    assert_eq!(all["evaluatedPairs"], 8);
    q["semanticTarget"]["exhaustiveLimit"] = json!(7);
    let partial = decision(q);
    assert_eq!(partial["status"], "inconclusive");
    assert_eq!(partial["regions"][0]["checkedInputs"], 4);
    assert_eq!(partial["regions"][1]["method"], "unproved");
}

#[test]
fn polynomial_grid_never_interpolates_a_truncated_quotient() {
    let q = compare("return x/999;", "return 0;", 0, 998);
    let unknown = decision(q);
    assert_eq!(unknown["status"], "inconclusive");
    assert_eq!(unknown["equivalenceEstablished"], false);
    let q = compare("return x/999;", "return 0;", 0, 1200);
    let different = decision(q);
    assert_eq!(different["status"], "different");
    assert!(different["witness"]["inputs"]["x"].as_i64().unwrap() >= 999);
}
