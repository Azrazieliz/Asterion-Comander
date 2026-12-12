//! Synthetic host-only regression. No trained model, external corpus or evaluation cases.
use super::*;
use sha2::{Digest, Sha256};

const ROOM: u64 = 64 << 20;

fn document(id: &str, language: &str, partition: &str, clauses: &[(&str, &str)]) -> Value {
    let source = clauses.iter().map(|(noun, verb)| format!(
        "# text = {noun} {verb}\n1\t{noun}\t{noun}\tNOUN\t_\t_\t2\tnsubj\t_\t_\n2\t{verb}\t{verb}\tVERB\t_\t_\t0\troot\t_\t_"
    )).collect::<Vec<_>>().join("\n\n");
    let hash = asterion_store::persistence::hash(source.as_bytes());
    json!({"id": id, "sourceWork": id, "sourceRoots": [hash], "sourceSha256": hash,
        "language": language, "partition": partition, "text": source,
        "constructionProfile": "relational-attachments-v1"})
}

fn fixture() -> Value {
    let en = document("fit-a", "en", "fit", &[
        ("ferns", "glimmer"), ("pines", "gleam"), ("reeds", "glimmer"), ("ferns", "gleam"),
        ("reeds", "gleam"), ("pines", "rustle"), ("reeds", "rustle"), ("ferns", "rustle"),
    ]);
    let fr = document("fit-b", "fr", "fit", &[("prés", "brillent"), ("forêts", "frémissent")]);
    let selection = document("dev-c", "en", "selection", &[("pines", "glimmer")]);
    json!({"operation":"cognition.language.learn", "documents":[en,fr,selection],
        "policy":{"maximumObservations":11,"minimumFitWorks":2,"minimumSelectionWorks":1,
            "maximumRules":256,"maximumLexemes":256,"costScale":1000,
            "minimumSelectionExactFraction":1.0,
            "grammarLimits":{"maximumNodes":128,"maximumStatesPerNode":4096,
                "maximumCombinations":1000000,"maximumSegments":64,"maximumTextBytes":4096}},
        "grant":{"work":1,"memoryBytes":ROOM,"primitiveWork":250000000}})
}

fn run(source: &Value, checkpoint: &Value, work: u64, memory: u64) -> Value {
    let mut request = source.clone();
    if !checkpoint.is_null() {
        request["checkpoint"] = checkpoint.clone();
    }
    request["grant"]["work"] = json!(work);
    request["grant"]["memoryBytes"] = json!(memory);
    learn(&request, &AtomicBool::new(false)).unwrap()
}

fn resident(receipt: &Value) -> u64 {
    receipt["progress"]["residentEstimateBytes"].as_u64().unwrap()
}

fn committed_bytes(cp: &Value) -> u64 {
    let decoded: State = serde_json::from_value(cp.clone()).unwrap();
    bytes(decoded.meaning_fit.as_ref().unwrap()).unwrap()
}

#[test]
fn semantic_grants_preserve_exact_charge_checkpoint_and_model() {
    let source = fixture();
    // 11 sentences + 6 open/close + 10 * (4 factored nodes + row end) + end.
    let costs = run(&source, &Value::Null, 68, ROOM);
    assert_eq!(costs["progress"]["grammarPhase"], "costs");
    assert_eq!(costs["unresolvedAlignments"], json!([]));
    let rules = costs["checkpoint"]["grammarFit"]["rules"].as_object().unwrap().len();
    // Cost rules, close, materialize, compare the single development row, close.
    let start = run(&source, &costs["checkpoint"], rules as u64 + 4, ROOM);
    assert_eq!(start["phase"], "semantics");
    let origin = &start["checkpoint"];
    assert_eq!(origin["meaningFit"]["rowCursor"], 0);
    let zero = run(&source, origin, 0, ROOM);
    let one = run(&source, origin, 1, ROOM);
    let two = run(&source, origin, 2, ROOM);
    let required = resident(&two);
    assert!(resident(&one) > resident(&zero) && required > resident(&one));
    let short = run(&source, origin, 2, required - 1);
    assert_eq!(short["reason"], "memory");
    assert_eq!(short["progress"]["grantWork"], 1);
    assert_eq!(resident(&short), resident(&one));
    assert_eq!(short["checkpoint"], one["checkpoint"]);
    assert_eq!(run(&source, origin, 2, required), two);

    // Cancellation before dispatch and at the loop boundary must not spend any work.
    let mut request = source.clone();
    request["checkpoint"] = short["checkpoint"].clone();
    let stop = AtomicBool::new(true);
    assert!(super::super::execute_cancelable(&request, &stop).unwrap_err().starts_with("E_CANCELLED"));
    let stopped = learn(&request, &stop).unwrap();
    assert_eq!(stopped["reason"], "cancelled");
    assert_eq!(stopped["progress"]["grantWork"], 0);
    assert_eq!(stopped["checkpoint"], short["checkpoint"]);
    stop.store(false, Ordering::Release);
    assert_eq!(learn(&request, &stop).unwrap()["checkpoint"], two["checkpoint"]);

    // Include repeated evidence, digit rollover at row 10, and the development skip.
    // Establish a cache-free reference with one step per invocation, preserving the
    // exact admission order within a single grant (not a re-sized outer State).
    let mut trace = Sha256::new();
    let mut cp = origin.clone();
    let mut expected = resident(&zero);
    for _ in 0..51 {
        let next = run(&source, &cp, 1, ROOM);
        trace.update(serde_json::to_vec(&next).unwrap());
        expected = expected.saturating_sub(committed_bytes(&cp))
            .saturating_add(committed_bytes(&next["checkpoint"]));
        cp = next["checkpoint"].clone();
    }
    assert_eq!(cp["meaningFit"]["rowCursor"], 11);
    let whole = run(&source, origin, 51, ROOM);
    assert_eq!(whole["checkpoint"], cp);
    assert_eq!(resident(&whole), expected);
    let mut mixed = short["checkpoint"].clone();
    for work in [2, 7, 41] {
        let resumed = run(&source, &mixed, work, ROOM);
        trace.update(serde_json::to_vec(&resumed).unwrap());
        mixed = resumed["checkpoint"].clone();
    }
    assert_eq!(mixed, cp);
    let final_result = run(&source, &mixed, 1_000_000, ROOM);
    assert_eq!(final_result["phase"], "done");
    assert_eq!(final_result["selectionParametersUpdated"], false);
    assert!(final_result["model"]["revision"].is_string());
    let uninterrupted = run(&source, origin, 1_000_000, ROOM);
    // Per-grant physical admission in the nested parse can differ across schedules.
    for key in ["state", "model", "semanticSelectionExact", "surfaceSelection"] {
        assert_eq!(uninterrupted[key], final_result[key]);
    }
    let a = &uninterrupted["semanticSelection"][0];
    let b = &final_result["semanticSelection"][0];
    assert_eq!(a["observation"], b["observation"]);
    assert_eq!(a["exact"], b["exact"]);
    assert_eq!(a["result"]["state"], b["result"]["state"]);
    for result in [&costs, &start, &zero, &one, &two, &short, &stopped, &whole, &final_result, &uninterrupted] {
        trace.update(serde_json::to_vec(result).unwrap());
    }
    let model = Sha256::digest(serde_json::to_vec(&final_result["model"]).unwrap());
    println!("semantic-charge trace={:x} model={model:x} threshold={required}", trace.finalize());
}
