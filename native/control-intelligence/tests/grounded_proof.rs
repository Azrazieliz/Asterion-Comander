//! Fixed synthetic scheduling facts. Independent verification checks both the
//! proof DAG and the report, without executing actions or storing knowledge.
use control_intelligence::dispatch;
use serde_json::{json, Value};

fn atom(name: &str, args: &[&str]) -> Value {
    json!({"predicate":name,"args":args,"negative":false})
}
fn fact(name: &str, atom: Value, kind: &str) -> Value {
    json!({"id":name,"atom":atom,"source":{"kind":kind,"id":format!("fixture-{name}")}})
}
fn rule(name: &str, premises: &[Value], conclusion: Value) -> Value {
    json!({"id":name,"if":premises,"then":conclusion})
}
fn clock() -> Value {
    let ready = atom("ready", &["clock"]);
    let mut negative = ready.clone();
    negative["negative"] = json!(true);
    json!({"operation":"reasoning.deduce","facts":[
        fact("up",ready.clone(),"observation"),fact("down",negative.clone(),"established"),
        fact("planned",atom("ready",&["later"]),"hypothesis")],
        "rules":[rule("start",&[atom("ready",&["?m"])],atom("runs",&["?m"])),
                 rule("time",&[atom("runs",&["?m"])],atom("scheduled",&["?m"]))],
        "queries":[ready,negative,atom("scheduled",&["clock"]),atom("scheduled",&["later"]),atom("scheduled",&["absent"])]})
}
fn check(report: &Value) -> Result<Value, String> {
    dispatch(json!({"operation":"reasoning.verify_proof","proof":report}))
}
fn reject(report: &Value) {
    assert!(
        matches!(check(report),Err(e) if e.starts_with("E_PROOF:")),
        "inconsistent certificate not rejected"
    );
}

#[test]
fn report_answers_conflicts_and_epistemic_provenance_are_part_of_verification() {
    let original = dispatch(clock()).unwrap();
    let verified = check(&original).unwrap();
    assert_eq!(verified["valid"], true);
    for change in 0..15 {
        let mut r = original.clone();
        match change {
            0 => r["queries"][2]["status"] = json!("refuted"),
            1 => r["queries"][3]["support"][0]["hypothetical"] = json!(false),
            2 => r["queries"][4]["support"] = json!([{"proof":"up","hypothetical":false}]),
            3 => r["queries"][1]["opposition"] = Value::Null,
            4 => r["queries"][2]["support"][0]["proof"] = json!("down"),
            5 => r["conflicts"] = json!([]),
            6 => r["conflicts"][0]["support"][0]["proof"] = json!("down"),
            7 => r["conclusions"][0]["supports"] = json!([]),
            8 => {
                r["conclusions"].as_array_mut().unwrap().pop();
            }
            9 => r["conclusions"][0] = r["conclusions"][1].clone(),
            10 => r["verification"]["nodes"] = json!(0),
            11 => r["verification"]["closed_world_assumption"] = json!(true),
            12 => r["status"] = json!("checkpointed"),
            13 => {
                r.as_object_mut().unwrap().remove("queries");
            }
            _ => r["checkpoint"] = json!({"input_digest":"wrong","derivations":[]}),
        }
        reject(&r);
    }
    assert_eq!(verified["closure_verified"], true);
    assert_eq!(verified["answers_checked"], 5);
    assert_eq!(verified["conflicts_checked"], 1);
    assert_eq!(verified["source_authenticity_verified"], false);
}

#[test]
fn a_consistent_one_round_slice_cannot_be_relabelled_a_complete_fixed_point() {
    let mut q = clock();
    q["rounds"] = json!(1);
    let slice = dispatch(q.clone()).unwrap();
    assert_eq!(slice["queries"][2]["status"], "unknown");
    let mut fake = slice.clone();
    fake["status"] = json!("complete");
    fake["checkpoint"] = Value::Null;
    reject(&fake);
    for field in ["derivations", "input_digest"] {
        let mut broken = slice.clone();
        broken["checkpoint"][field] = json!([]);
        reject(&broken);
    }
    let partial = check(&slice).unwrap();
    assert_eq!(partial["closure_verified"], false);
    assert_eq!(partial["answers_checked"], 5);
    q["checkpoint"] = slice["checkpoint"].clone();
    q.as_object_mut().unwrap().remove("rounds");
    let complete = dispatch(q).unwrap();
    assert_eq!(check(&complete).unwrap()["closure_verified"], true);
    assert_eq!(complete["queries"][2]["status"], "supported");
}

#[test]
fn closure_requires_each_grounded_epistemic_status_not_just_each_atom() {
    let mut q = json!({"operation":"reasoning.deduce","rounds":0,
        "facts":[fact("recorded",atom("ready",&["a"]),"observation"),
                 fact("inferred",atom("ready",&["a"]),"hypothesis"),
                 fact("already",atom("runs",&["a"]),"established")],
        "rules":[rule("start",&[atom("ready",&["?x"])],atom("runs",&["?x"]))],
        "queries":[atom("runs",&["a"])]});
    let mut fake = dispatch(q.clone()).unwrap();
    fake["status"] = json!("complete");
    fake["checkpoint"] = Value::Null;
    reject(&fake);
    q.as_object_mut().unwrap().remove("rounds");
    let complete = dispatch(q).unwrap();
    assert_eq!(
        complete["queries"][0]["support"].as_array().unwrap().len(),
        2
    );
    assert_eq!(check(&complete).unwrap()["closure_verified"], true);
}

#[test]
fn closure_respects_negative_literals_repeated_variables_join_order_and_constants() {
    let mut blocked = atom("ready", &["b"]);
    blocked["negative"] = json!(true);
    let mut pattern = atom("ready", &["?x"]);
    pattern["negative"] = json!(true);
    let q = json!({"operation":"reasoning.deduce",
      "facts":[fact("no-b",blocked,"established"),
        fact("ab",atom("edge",&["a","b"]),"observation"),
        fact("bb",atom("edge",&["b","b"]),"observation"),
        fact("bc",atom("edge",&["b","c"]),"observation"),
        fact("other",atom("edge",&["b"]),"observation")],
      "rules":[rule("cycle",&[atom("edge",&["?x","?x"]),pattern,atom("edge",&["?x","c"])],
                  atom("paused",&["?x"])),
               rule("unused",&[atom("edge",&["?x","d"])],atom("wrong",&["?x"]))],
      "queries":[atom("paused",&["b"]),atom("wrong",&["b"])]});
    let report = dispatch(q).unwrap();
    let checked = check(&report).unwrap();
    assert_eq!(report["queries"][0]["status"], "supported");
    assert_eq!(report["queries"][1]["status"], "unknown");
    assert_eq!(checked["groundings_checked"], 1);
    assert_eq!(checked["closure_verified"], true);
}

#[test]
fn external_input_and_query_pins_distinguish_a_different_but_self_consistent_report() {
    let original = dispatch(clock()).unwrap();
    let receipt = check(&original).unwrap();
    let mut request = json!({"operation":"reasoning.verify_proof","proof":original,
        "expected_input_digest":receipt["input_digest"],"expected_query_digest":receipt["query_digest"]});
    let checked = dispatch(request.clone()).unwrap();
    assert_eq!(checked["input_pinned"], true);
    assert_eq!(checked["queries_pinned"], true);
    for substitution in 0..2 {
        let mut other = clock();
        if substitution == 0 {
            other["facts"][0]["source"]["id"] = json!("new-input");
        } else {
            other["queries"].as_array_mut().unwrap().pop();
        }
        request["proof"] = dispatch(other).unwrap();
        assert_eq!(check(&request["proof"]).unwrap()["valid"], true);
        assert!(dispatch(request.clone())
            .unwrap_err()
            .starts_with("E_CONFLICT:"));
    }
}

#[test]
fn bare_derivations_remain_step_replay_not_completion_or_answer_validation() {
    let full = dispatch(clock()).unwrap();
    let proof =
        json!({"facts":full["facts"],"rules":full["rules"],"derivations":full["derivations"]});
    let out = check(&proof).unwrap();
    assert_eq!(out["valid"], true);
    assert_eq!(out["closure_verified"], false);
    assert_eq!(out["report_checked"], false);
    assert_eq!(out["answers_checked"], 0);
    assert!(out["query_digest"].is_null());
    let mut half = proof;
    half["status"] = json!("complete");
    reject(&half);
}

#[test]
fn fixed_point_join_uses_one_bounded_grant_without_materializing_the_product() {
    let mut facts = Vec::new();
    for i in 0..18 {
        let label = i.to_string();
        facts.push(fact(&label, atom("tick", &[&label]), "observation"));
    }
    let q = json!({"operation":"reasoning.deduce","facts":facts,
        "rules":[rule("found",&[atom("tick",&["?x"]),atom("tick",&["?y"]),atom("tick",&["?z"])],atom("available",&[]))]});
    let report = dispatch(q).unwrap();
    let result = check(&report).unwrap();
    assert_eq!(result["groundings_checked"], 18 * 18 * 18);
    let work = result["work_units"].as_u64().unwrap();
    let mut request =
        json!({"operation":"reasoning.verify_proof","proof":report,"maximumWork":work});
    assert_eq!(dispatch(request.clone()).unwrap(), result);
    request["maximumWork"] = json!(work - 1);
    assert!(dispatch(request.clone())
        .unwrap_err()
        .starts_with("E_RESOURCE:"));
    request["maximumWork"] = json!(work);
    request["memory_bytes"] = json!(1024);
    assert!(dispatch(request).unwrap_err().starts_with("E_RESOURCE:"));
}

#[test]
fn isolated_counterfactual_resumes_with_exact_background_intervention_and_question() {
    let mut branch=clock();
    branch["operation"]=json!("reasoning.counterfactual");
    branch["remove_sources"]=json!(["fixture-up"]);
    branch["add_facts"]=json!([fact("new",atom("ready",&["spare"]),"observation")]);
    let full=dispatch(branch.clone()).unwrap();
    branch["rounds"]=json!(1);
    let slice=dispatch(branch.clone()).unwrap();
    assert_eq!(slice["status"],"checkpointed");
    assert_eq!(slice["checkpoint"]["branch_digest"],full["verification"]["branch_digest"]);
    assert_eq!(check(&slice).unwrap()["closure_verified"],false);
    branch["checkpoint"]=slice["checkpoint"].clone();
    for change in 0..5{
        let mut tampered=branch.clone();
        match change{
            0=>tampered["remove_sources"]=json!(["fixture-up","absent"]),
            // Even if removed from the effective proof, the background is bound.
            1=>tampered["facts"][0]["atom"]["args"][0]=json!("changed-background"),
            2=>tampered["queries"]=json!([atom("scheduled",&["spare"])]),
            3=>{tampered["checkpoint"].as_object_mut().unwrap().remove("branch_digest");},
            _=>tampered["operation"]=json!("reasoning.deduce"),
        }
        assert!(matches!(dispatch(tampered),Err(e) if e.starts_with("E_CHECKPOINT:")));
    }
    let next=dispatch(branch.clone()).unwrap();
    assert_eq!(next["status"],"checkpointed");
    assert_eq!(next["derivations"].as_array().unwrap().len(),full["derivations"].as_array().unwrap().len());
    branch["checkpoint"]=next["checkpoint"].clone();
    let closed=dispatch(branch).unwrap();
    assert_eq!(closed["status"],"complete");
    for key in ["derivations","queries","facts","conflicts","counterfactual"]{
        assert_eq!(closed[key],full[key],"{key}");
    }
    let receipt=check(&closed).unwrap();
    assert_eq!(receipt["closure_verified"],true);
    assert_eq!(receipt["counterfactual_base_verified"],false);
}
#[test]
fn counterfactual_claims_are_checked_as_hypotheses_not_certified_observations() {
    let mut branch = clock();
    branch["operation"] = json!("reasoning.counterfactual");
    branch["remove_sources"] = json!(["fixture-up"]);
    let extra = fact("new", atom("ready", &["spare"]), "observation");
    branch["add_facts"] = json!([extra]);
    let report = dispatch(branch).unwrap();
    let receipt = check(&report).unwrap();
    assert_eq!(report["queries"][0]["status"], "refuted");
    assert_eq!(report["facts"][2]["source"]["kind"], "hypothesis");
    assert_eq!(receipt["source_authenticity_verified"], false);
    for change in 0..5 {
        let mut r = report.clone();
        let delta = &mut r["counterfactual"];
        match change {
            0 => delta["base_modified"] = json!(true),
            1 => delta["isolated"] = json!(false),
            2 => delta["removed_sources"] = json!(["fixture-down"]),
            3 => delta["removed_facts"] = json!(["planned"]),
            _ => delta["added_facts"][0]["atom"]["args"][0] = json!("elsewhere"),
        }
        reject(&r);
    }
}

#[test]
fn older_reports_replay_and_new_digest_claims_must_match() {
    let mut report = dispatch(clock()).unwrap();
    for field in ["query_digest", "input_digest"] {
        let mut broken = report.clone();
        broken["verification"][field] = json!("0".repeat(64));
        reject(&broken);
        report["verification"]
            .as_object_mut()
            .unwrap()
            .remove(field);
    }
    let old = check(&report).unwrap();
    assert_eq!(old["closure_verified"], true);
    assert_eq!(old["input_pinned"], false);
    assert_eq!(old["queries_pinned"], false);
    let mut crossed = report;
    crossed["queries"][0]["support"][0]["hypothetical"] = json!(true);
    reject(&crossed);
}
