//! Fixed benign scheduling and finite-domain logic fixtures only.
use crate::dispatch;
use serde_json::{json, Value};

fn tick(name: &str) -> Value {
    json!({"predicate":"tick","args":[name]})
}
fn fixture() -> Value {
    let facts = (0..12)
        .map(|i| {
            json!({"id":format!("fact-{i}"),"atom":tick(&i.to_string()),
        "source":{"kind":"observation","id":"clock"}})
        })
        .collect::<Vec<_>>();
    json!({"operation":"reasoning.deduce","facts":facts,
        "rules":[{"id":"clock","if":[tick("?a"),tick("?b"),tick("?c")],"then":{"predicate":"ready","args":[]}}]})
}
fn checked(result: &Value) -> Value {
    dispatch(json!({"operation":"reasoning.verify_proof","proof":result})).unwrap()
}

#[test]
fn work_and_memory_grants_cover_inputs_not_only_whole_rounds() {
    for operation in ["reasoning.deduce", "reasoning.counterfactual"] {
        for (key, n) in [("maximumWork", 1), ("memory_bytes", 1024)] {
            let mut q = fixture();
            q["operation"] = json!(operation);
            q[key] = json!(n);
            assert!(
                matches!(dispatch(q),Err(e) if e.starts_with("E_RESOURCE:")),
                "{operation} {key}"
            );
        }
    }
}

#[test]
fn bounded_join_preserves_a_replayable_slice_without_trusting_a_cursor() {
    let mut q = fixture();
    let result = dispatch(q.clone()).unwrap();
    assert_eq!(result["status"], "complete");
    assert_eq!(result["work_slice"]["stop"], "fixed_point");
    assert_eq!(checked(&result)["groundings_checked"], 1728);
    assert_eq!(result["derivations"].as_array().unwrap().len(), 1);
    let work = result["work_units"].as_u64().unwrap();
    q["maximumWork"] = json!(work);
    assert_eq!(dispatch(q.clone()).unwrap(), result);
    q["maximumWork"] = json!(work / 2);
    let slice = dispatch(q.clone()).unwrap();
    assert_eq!(slice["status"], "checkpointed");
    assert_eq!(slice["work_slice"]["stop"], "resource_grant");
    assert_eq!(slice["work_slice"]["round_incomplete"], true);
    assert!(slice["work_units"].as_u64().unwrap() <= work / 2);
    assert_eq!(slice["derivations"], result["derivations"]);
    assert_eq!(checked(&slice)["closure_verified"], false);
    q["checkpoint"] = slice["checkpoint"].clone();
    q["maximumWork"] = json!(work * 2);
    // A caller cursor is not evidence that omitted joins were checked.
    q["checkpoint"]["cursor"] = json!({"rule":42,"done":true});
    let resumed = dispatch(q).unwrap();
    assert_eq!(resumed["status"], "complete");
    assert_eq!(resumed["derivations"], result["derivations"]);
    assert_eq!(checked(&resumed)["closure_verified"], true);
}

#[test]
fn working_set_is_not_a_product_of_the_join_cardinalities() {
    // 12^4 possible assignments, all with the same head.
    let mut q = fixture();
    q["rules"][0]["if"].as_array_mut().unwrap().push(tick("?d"));
    q["memory_bytes"] = json!(512 * 1024);
    let result = dispatch(q).unwrap();
    assert_eq!(result["status"], "complete");
    assert_eq!(result["derivations"].as_array().unwrap().len(), 1);
    assert_eq!(checked(&result)["groundings_checked"], 20736);
    assert!(result["work_slice"]["join_attempts"].as_u64().unwrap() >= 20736);
}

#[test]
fn preserve_join_order_and_distinguish_hypothesis_links_on_repeated_variables() {
    let mut q = fixture();
    q["facts"][2]["source"]["kind"] = json!("hypothesis");
    q["rules"][0]["if"] = json!([tick("?x"), tick("?x"), tick("0")]);
    q["rules"][0]["then"] = json!({"predicate":"step","args":["?x"]});
    q["rounds"] = json!(1);
    let first = dispatch(q.clone()).unwrap();
    assert_eq!(first["work_slice"]["stop"], "round_limit");
    assert_eq!(first["work_slice"]["round_incomplete"], false);
    let steps = first["derivations"].as_array().unwrap();
    assert_eq!(steps.len(), 12);
    for step in steps {
        assert_eq!(step["premises"][0], step["premises"][1]);
        assert_eq!(step["premises"][2], "fact-0");
        assert_eq!(step["hypothetical"], step["atom"]["args"][0] == "2");
    }
    q["checkpoint"] = first["checkpoint"].clone();
    let finished = dispatch(q).unwrap();
    assert_eq!(finished["status"], "complete");
    assert_eq!(checked(&finished)["groundings_checked"], 12);
}

#[test]
fn duplicated_query_evidence_is_charged_before_materializing_the_response() {
    let mut q = fixture();
    q["rules"] = json!([]);
    for row in q["facts"].as_array_mut().unwrap() {
        row["atom"] = tick("0");
    }
    q["queries"] = json!(vec![tick("0"); 100]);
    q["memory_bytes"] = json!(600 * 1024);
    assert!(matches!(dispatch(q),Err(e) if e.starts_with("E_RESOURCE:")));
}
