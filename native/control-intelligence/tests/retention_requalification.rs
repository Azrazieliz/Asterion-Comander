//! Exercise verifier succession independently of executable optimization.
//! Old evidence must neither authorize itself nor trigger corruption recovery.
use asterion_store::operative::canonical;
use asterion_store::persistence::hash;
use control_intelligence::dispatch;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

fn identity() -> Value {
    json!({"op":"input","name":"x"})
}
fn read(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn encoded(v: &Value) -> Vec<u8> {
    canonical(v).unwrap()
}

// Rebind a valid record to a previous host verifier. The standalone host
// integration additionally uses the original compiled Work-01 application.
fn different_verifier(root: &Path, which: &str) -> String {
    let path = root.join("CURRENT");
    let mut envelope = read(&path);
    let pin = envelope["state"][which].as_str().unwrap().to_owned();
    let mut record = read(&root.join("records").join(format!("{pin}.json")));
    record["verifierRevision"] = json!(hash(b"preceding-host-proof-checker"));
    let bytes = encoded(&record);
    let digest = hash(&bytes);
    fs::write(root.join("records").join(format!("{digest}.json")), bytes).unwrap();
    envelope["state"][which] = json!(digest);
    for row in envelope["state"]["history"].as_array_mut().unwrap() {
        for key in ["to", "from"] {
            if row[key] == pin {
                row[key] = json!(digest);
            }
        }
    }
    envelope["sha256"] = json!(hash(&encoded(&envelope["state"])));
    fs::write(path, encoded(&envelope)).unwrap();
    digest
}

fn build(root: &Path, expr: Value) -> Value {
    dispatch(
        json!({"operation":"evolution.optimize","workspace":root,"expression":expr,
        "domain":{"x":[-11,13]},"expectedCurrent":"","challengeCount":3}),
    )
    .unwrap()
}

#[test]
fn unchanged_old_source_survives_inspection_fails_closed_and_can_be_requalified() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    build(root, identity());
    let pin = different_verifier(root, "current");
    let current = fs::read(root.join("CURRENT")).unwrap();
    let recovery = fs::read(root.join("RECOVERY")).unwrap();
    let checkpoint = fs::read(root.join("CHECKPOINT")).unwrap();
    let inspect = json!({"operation":"evolution.inspect","workspace":root});
    let stale = dispatch(inspect.clone()).unwrap();
    assert_eq!(stale["current"], pin);
    assert_eq!(stale["requalificationRequired"], true);
    assert_eq!(stale["artifact"], Value::Null);
    assert_eq!(fs::read(root.join("CURRENT")).unwrap(), current);
    let invoke = json!({"operation":"evolution.invoke","workspace":root,"inputs":{"x":7}});
    assert!(dispatch(invoke.clone())
        .unwrap_err()
        .starts_with("E_REQUALIFY"));
    let request = json!({"operation":"evolution.verify_current","workspace":root,"expectedCurrent":pin,
        "domain":{"x":[-11,13]},"expression":identity(),"challengeCount":7});
    let mut drift = request.clone();
    drift["expression"] = json!({"op":"const","value":7});
    assert!(dispatch(drift).unwrap_err().starts_with("E_PROOF"));
    assert!(dispatch(invoke.clone())
        .unwrap_err()
        .starts_with("E_REQUALIFY"));
    let mut interrupted = request.clone();
    interrupted["maximumWork"] = json!(1);
    assert!(dispatch(interrupted).unwrap_err().starts_with("E_RESOURCE"));
    assert!(dispatch(invoke.clone())
        .unwrap_err()
        .starts_with("E_REQUALIFY"));
    let qualified = dispatch(request.clone()).unwrap();
    assert_eq!(qualified["requalified"], true);
    assert_eq!(qualified["packageRecompiled"], true);
    assert_eq!(qualified["promotionPerformed"], false);
    assert_eq!(qualified["current"], pin);
    let receipt = qualified["qualification"].as_str().unwrap();
    assert_eq!(receipt.len(), 64);
    assert_eq!(dispatch(invoke.clone()).unwrap()["receipt"]["result"], 7);
    let again = dispatch(request).unwrap();
    assert_eq!(again["requalified"], false);
    assert_eq!(again["current"], pin);
    let state = dispatch(inspect.clone()).unwrap();
    assert_eq!(state["current"], pin);
    assert_eq!(state["requalificationRequired"], false);
    assert_eq!(state["qualification"], receipt);
    assert_eq!(fs::read(root.join("CURRENT")).unwrap(), current);
    assert_eq!(fs::read(root.join("RECOVERY")).unwrap(), recovery);
    assert_eq!(fs::read(root.join("CHECKPOINT")).unwrap(), checkpoint);
    let evidence = root.join("experiments").join(format!("{receipt}.json"));
    let mut body = read(&evidence);
    assert_eq!(body["targetRevision"], pin);
    assert_eq!(body["verified"], true);
    assert!(body["independentInputs"].as_array().unwrap().len() >= 3);
    body["verified"] = json!(false);
    fs::write(&evidence, encoded(&body)).unwrap();
    assert!(dispatch(invoke).unwrap_err().starts_with("E_REQUALIFY"));
    assert_eq!(dispatch(inspect).unwrap()["current"], pin);
    assert_eq!(fs::read(root.join("CURRENT")).unwrap(), current);
}

#[test]
fn prior_source_cannot_be_rolled_back_until_its_own_exact_evidence_is_fresh() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let expr = json!({"op":"add","args":[identity(),{"op":"const","value":0}]});
    let result = build(root, expr.clone());
    assert_eq!(result["improved"], true);
    let prior = different_verifier(root, "previous");
    let old_current = fs::read(root.join("CURRENT")).unwrap();
    let rollback = json!({"operation":"evolution.rollback","workspace":root,"expectedCurrent":result["current"]});
    assert!(dispatch(rollback.clone())
        .unwrap_err()
        .starts_with("E_REQUALIFY"));
    assert_eq!(fs::read(root.join("CURRENT")).unwrap(), old_current);
    let mut request = json!({"operation":"evolution.verify_previous","workspace":root,
        "expectedCurrent":result["current"],"expectedPrevious":"wrong",
        "domain":{"x":[-11,13]},"expression":expr});
    assert!(dispatch(request.clone())
        .unwrap_err()
        .starts_with("E_CONFLICT"));
    request["expectedPrevious"] = json!(prior);
    let verified = dispatch(request).unwrap();
    assert_eq!(verified["current"], result["current"]);
    assert_eq!(verified["verifiedRevision"], prior);
    assert_eq!(verified["requalified"], true);
    assert_eq!(fs::read(root.join("CURRENT")).unwrap(), old_current);
    assert_eq!(dispatch(rollback).unwrap()["current"], prior);
    assert_eq!(
        dispatch(json!({"operation":"evolution.invoke","workspace":root,
        "inputs":{"x":-7}}))
        .unwrap()["receipt"]["result"],
        -7
    );
}
