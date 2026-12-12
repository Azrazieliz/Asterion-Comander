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
    let a = "return (x/3)*3;";
    let b = "return 3*(x/3);";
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
        "if(x<100)return 3*(x/3); return 6;",
        "if(x<100)return (x/3)*3; return 7;",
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
