use control_intelligence::dispatch;
use serde_json::{json, Value};
fn run(v: Value) -> Value {
    dispatch(v).unwrap()
}
fn atom(p: &str, args: &[&str]) -> Value {
    json!({"predicate":p,"args":args})
}

#[test]
fn exact_linear_systems_have_recomputed_certificates() {
    for seed in 1..36i64 {
        let n = 2 + (seed as usize % 5);
        let x = (0..n)
            .map(|i| (seed * 17 + i as i64 * 7) % 29 - 14)
            .collect::<Vec<_>>();
        let a = (0..n)
            .map(|r| {
                (0..n)
                    .map(|c| {
                        if r == c {
                            100 + seed
                        } else {
                            (seed + r as i64 * 5 + c as i64 * 13) % 11 - 5
                        }
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let b = a
            .iter()
            .map(|row| row.iter().zip(&x).map(|(a, x)| a * x).sum::<i64>())
            .collect::<Vec<_>>();
        let result = run(json!({"op":"reasoning.solve_linear","matrix":a,"rhs":b}));
        assert_eq!(result["status"], "unique");
        assert_eq!(
            result["particular"],
            json!(x.iter().map(ToString::to_string).collect::<Vec<_>>())
        );
        assert!(result["verification"]["original_residuals"]
            .as_array()
            .unwrap()
            .iter()
            .all(|v| v == "0"));
        assert_eq!(result["verification"]["certificate_recomputed"], true);
    }
    let large = run(
        json!({"op":"reasoning.solve_linear","matrix":[["123456789012345678901234567890",0],[0,"1/7"]],"rhs":["370370367037037036703703703670","2/7"]}),
    );
    assert_eq!(large["particular"], json!(["3", "2"]));
    let inconsistent =
        run(json!({"op":"reasoning.solve_linear","matrix":[[1,2],[2,4]],"rhs":[3,7]}));
    assert_eq!(inconsistent["status"], "inconsistent");
    assert_ne!(inconsistent["certificate"]["nonzero_right"], "0");
    let free = run(json!({"op":"reasoning.solve_linear","matrix":[[1,2,3],[2,4,6]],"rhs":[7,14]}));
    assert_eq!(free["status"], "underdetermined");
    assert_eq!(free["nullspace"].as_array().unwrap().len(), 2);
    assert_eq!(free["verification"]["nullspace_recomputed"], true);
    assert!(dispatch(json!({"op":"reasoning.solve_linear","matrix":[[0.1]],"rhs":[1]})).is_err());
    assert!(dispatch(json!({"op":"reasoning.solve_linear","matrix":[["1/0"]],"rhs":[1]})).is_err());
}
fn graph_request() -> Value {
    let mut facts = Vec::new();
    for i in 0..12 {
        facts.push(json!({"id":format!("edge-{i}"),"atom":{"predicate":"depends","args":[format!("module-{i}"),format!("module-{}",i+1)]},"source":{"id":format!("manifest-{i}"),"kind":"observation","revision":"sha:original"}}));
    }
    facts.push(json!({"id":"negative","atom":{"predicate":"reaches","args":["module-0","module-12"],"negative":true},"source":{"id":"owner-denial","kind":"established"}}));
    json!({"op":"reasoning.deduce","facts":facts,"rules":[{"id":"direct","if":[atom("depends",&["?x","?y"])],"then":atom("reaches",&["?x","?y"])},{"id":"transitive","if":[atom("reaches",&["?x","?y"]),atom("depends",&["?y","?z"])],"then":atom("reaches",&["?x","?z"])}],"queries":[atom("reaches",&["module-0","module-12"]),atom("arbitrary",&["unrelated"])]})
}
#[test]
fn grounded_recursion_conflicts_replay_and_counterfactual_are_connected() {
    let request = graph_request();
    let result = run(request.clone());
    assert_eq!(result["status"], "complete");
    assert_eq!(result["queries"][0]["status"], "both");
    assert_eq!(result["queries"][1]["status"], "unknown");
    assert_eq!(result["conflicts"].as_array().unwrap().len(), 1);
    let proof = run(json!({"op":"reasoning.verify_proof","proof":result}));
    assert_eq!(proof["valid"], true);
    let mut corrupt = result.clone();
    corrupt["derivations"][0]["atom"]["args"][0] = json!("forged");
    assert!(dispatch(json!({"op":"reasoning.verify_proof","proof":corrupt})).is_err());
    let mut branch = request.clone();
    branch["op"] = json!("reasoning.counterfactual");
    branch["remove_sources"] = json!(["manifest-6"]);
    let branch_result = run(branch);
    assert_eq!(branch_result["queries"][0]["status"], "refuted");
    assert_eq!(branch_result["counterfactual"]["base_modified"], false);
    assert_eq!(run(request.clone())["queries"][0]["status"], "both");
    let mut sliced = request.clone();
    sliced["rounds"] = json!(1);
    let mut partial = run(sliced.clone());
    let mut slices = 1;
    while partial["status"] != "complete" {
        sliced["checkpoint"] = partial["checkpoint"].clone();
        partial = run(sliced.clone());
        slices += 1;
        assert!(slices < 20);
    }
    assert_eq!(partial["conclusions"], result["conclusions"]);
    assert!(slices > 2);
    let mut wrong = request;
    wrong["checkpoint"] = json!({"input_digest":"forged","derivations":[]});
    assert!(dispatch(wrong).is_err());
}
#[test]
fn hypothetical_support_stays_distinct_and_unsafe_rules_fail() {
    let request = json!({"op":"reasoning.deduce","facts":[{"id":"known","atom":atom("a",&["x"]),"source":{"id":"observation","kind":"observation"}},{"id":"maybe","atom":atom("a",&["x"]),"source":{"id":"experiment","kind":"hypothesis"}}],"rules":[{"id":"rule","if":[atom("a",&["?x"])],"then":atom("b",&["?x"])}],"queries":[atom("b",&["x"])]});
    let result = run(request.clone());
    let derived = result["derivations"].as_array().unwrap();
    assert_eq!(derived.len(), 2);
    assert!(derived.iter().any(|d| d["hypothetical"] == false));
    assert!(derived.iter().any(|d| d["hypothetical"] == true));
    let mut unsafe_rule = request;
    unsafe_rule["rules"][0]["then"] = atom("b", &["?unbound"]);
    assert!(dispatch(unsafe_rule).is_err());
}
#[test]
fn source_graph_ignores_literals_comments_and_preserves_exact_spans() {
    let java="package app;\nclass Solver {\n // int forged() { bad(); }\n int helper(int n) { return n+1; }\n int apply(int x) { String s=\"fake(){spoof()}\"; return helper(x); }\n}\n";
    let rust="pub fn helper<'a>(x: &'a str) -> usize { x.len() }\npub fn apply() { let s=r###\" braces {} and \" quotes fake() \"###; helper(s); }";
    let python="class Worker:\n    def apply(self, x):\n        return helper(x)\n\ndef helper(x):\n    return x + 1\n";
    let result = run(
        json!({"op":"reasoning.analyze_source","files":[{"path":"Solver.java","language":"java","source":java,"revision":"commit-1"},{"path":"lib.rs","language":"rust","source":rust,"revision":"commit-1"},{"path":"worker.py","language":"python","source":python,"revision":"commit-1"}]}),
    );
    let names = result["files"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|f| f["symbols"].as_array().unwrap())
        .map(|s| s["name"].as_str().unwrap())
        .collect::<Vec<_>>();
    for name in ["Solver", "helper", "apply", "Worker"] {
        assert!(names.contains(&name), "missing {name}: {result}");
    }
    assert!(!names.contains(&"forged"));
    assert!(!names.contains(&"fake"));
    assert!(result["calls"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["target"] == "helper"));
    assert!(result["calls"]
        .as_array()
        .unwrap()
        .iter()
        .all(|c| c["target"] != "bad" && c["target"] != "spoof" && c["target"] != "fake"));
    let py = &result["files"][2]["symbols"].as_array().unwrap();
    let apply = py.iter().find(|s| s["name"] == "apply").unwrap();
    assert_eq!(apply["line"], 2);
    assert_eq!(apply["end_line"], 3);
    assert!(dispatch(json!({"op":"reasoning.analyze_source","files":[{"path":"bad.java","language":"java","source":"class Broken {"}]})).is_err());
}
#[test]
fn native_rust_ast_preserves_owned_methods_import_trees_and_real_control_source(){
    let source="use crate::{engine::Core as C, support::*};\nmod data;\nstruct Worker;\nimpl Worker { fn café(&self){ helper(); self.step(); emit!(unparsed()); } fn step(&self){} }\nfn helper(){}";
    let actual=include_str!("../src/cognition/planning/acquisition.rs");
    let result=run(json!({"op":"reasoning.analyze_source","files":[{"path":"src/lib.rs","language":"rust","source":source},
        {"path":"native/control-intelligence/src/cognition/planning/acquisition.rs","language":"rust","source":actual}]}));
    let first=&result["files"][0];assert_eq!(first["parser"],"native syn Rust syntax");
    let symbols=first["symbols"].as_array().unwrap();let method=symbols.iter().find(|row|row["name"]=="café").unwrap();
    let start=method["byte_start"].as_u64().unwrap() as usize;let end=method["byte_end"].as_u64().unwrap() as usize;
    assert!(source[start..end].starts_with("fn café(&self)"));assert!(source[start..end].ends_with('}'));
    assert!(symbols.iter().any(|row|row["kind"]=="impl"&&row["id"]==method["parent"]));
    let deps=result["dependencies"].as_array().unwrap();assert!(deps.iter().any(|row|row["target"]=="crate::engine::Core"&&row["alias"]=="C"));
    assert!(deps.iter().any(|row|row["target"]=="crate::support::*"));assert!(deps.iter().any(|row|row["kind"]=="opaque-macro"&&row["target"]=="emit"));
    let calls=result["calls"].as_array().unwrap();assert!(calls.iter().any(|row|row["caller"]==method["id"]&&row["target"]=="step"&&row["callKind"]=="method-call"));
    assert!(!calls.iter().any(|row|row["target"]=="unparsed"));
    let original=&result["files"][1];assert_eq!(original["parser"],"native syn Rust syntax");
    assert!(original["symbols"].as_array().unwrap().iter().any(|row|row["name"]=="align"&&row["kind"]=="function"));
    assert!(calls.iter().any(|row|row["path"]==original["path"]&&row["target"]=="transition_shape"));
}

#[test]
fn constructs_unfamiliar_programs_then_executes_real_shared_packages() {
    for seed in [7i64, 19, 31, 43] {
        let a = seed % 9 - 4;
        let b = seed % 7 + 1;
        let c = seed % 13 - 6;
        let examples = (-3i64..=3)
            .map(|x| json!({"inputs":{"x":x},"output":a*x*x+b*x+c}))
            .collect::<Vec<_>>();
        let result = run(
            json!({"op":"reasoning.synthesize","variables":["x"],"examples":examples,"predict":[{"x":11}],"max_degree":4}),
        );
        assert_eq!(result["status"], "candidate_constructed");
        assert_eq!(result["predictions"][0]["result"], a * 121 + b * 11 + c);
        assert_eq!(result["verification"]["shared_compiler_executed"], true);
        assert_eq!(
            result["verification"]["unseen_generalization_established"],
            false
        );
    }
    let examples = (-2i64..=2)
        .flat_map(|x| {
            (-2i64..=2).map(move |y| json!({"inputs":{"x":x,"y":y},"output":3*x*y+7*x-2*y+11}))
        })
        .collect::<Vec<_>>();
    let result = run(
        json!({"op":"reasoning.synthesize","examples":examples,"predict":[{"x":13,"y":-7}],"max_degree":2}),
    );
    assert_eq!(
        result["predictions"][0]["result"],
        3 * 13 * (-7) + 7 * 13 - 2 * (-7) + 11
    );
    let rational = run(
        json!({"op":"reasoning.synthesize","examples":(0i64..5).map(|x|json!({"inputs":{"x":x},"output":x*(x-1)/2})).collect::<Vec<_>>(),"predict":[{"x":9}]}),
    );
    assert_eq!(rational["predictions"][0]["result"], 36);
    assert_eq!(rational["evolution_compatible"], true);
    assert!(dispatch(json!({"op":"reasoning.synthesize","examples":[{"inputs":{"x":1},"output":2},{"inputs":{"x":1},"output":3}]})).is_err());
    let blocked = run(
        json!({"op":"reasoning.synthesize","examples":[{"inputs":{"x":1},"output":2},{"inputs":{"x":2},"output":3}],"memory_bytes":1}),
    );
    assert_eq!(blocked["status"], "resource_blocked");
}
#[test]
fn independent_validation_is_excluded_from_construction_and_cannot_rewrite_failure() {
    let request = json!({"op":"reasoning.synthesize","examples":[{"inputs":{"x":0},"output":1},{"inputs":{"x":1},"output":3},{"inputs":{"x":2},"output":5}],"validation":[{"inputs":{"x":17},"output":35},{"inputs":{"x":-9},"output":-17}]});
    let good = run(request.clone());
    assert_eq!(good["verification"]["validation_passed"], true);
    assert_eq!(good["verification"]["case_count"], 2);
    let mut false_hypothesis = request.clone();
    false_hypothesis["validation"][0]["output"] = json!(36);
    let bad = run(false_hypothesis);
    assert_eq!(bad["status"], "candidate_rejected");
    assert_eq!(bad["verification"]["validation_passed"], false);
    assert_eq!(bad["source_sha256"], good["source_sha256"]);
    assert_eq!(bad["source"], good["source"]);
    assert_eq!(bad["validation"][0]["actual"], 35);
    assert_eq!(bad["validation"][0]["expected"], 36);
    let mut overlap = request;
    overlap["validation"][0]["inputs"]["x"] = json!(1);
    assert!(dispatch(overlap).is_err());
    let none = run(json!({"op":"reasoning.synthesize","examples":[{"inputs":{"x":1},"output":2}]}));
    assert_eq!(none["verification"]["validation_passed"], false);
    assert_eq!(none["verification"]["validation_status"], "unexecuted");
}
#[test]
fn experimental_imagination_selects_disagreement_without_inventing_observations() {
    let variable = json!({"op":"input","name":"x"});
    let square = json!({"op":"mul","args":[variable,variable]});
    let result = run(
        json!({"op":"reasoning.discriminate","candidates":[{"id":"identity","expression":variable},{"id":"quadratic","expression":square}],"points":[{"x":0},{"x":1},{"x":7},{"x":-3}]}),
    );
    assert_eq!(result["status"], "experiments_ranked");
    assert_eq!(result["ranked_experiments"][0]["input"]["x"], 7);
    assert_eq!(result["ranked_experiments"][0]["numeric_spread"], "42");
    assert_eq!(
        result["verification"]["empirical_observations_performed"],
        false
    );
    assert_eq!(result["hypotheses_are_not_facts"], true);
    let flat = run(
        json!({"op":"reasoning.discriminate","candidates":[{"id":"identity","expression":variable},{"id":"quadratic","expression":square}],"points":[{"x":0},{"x":1}]}),
    );
    assert_eq!(flat["status"], "no_discriminating_point");
    assert!(dispatch(json!({"op":"reasoning.discriminate","candidates":[{"id":"valid","expression":variable},{"id":"escaped","expression":{"op":"input","name":"evil"}}],"points":[{"x":1}]})).is_err());
}
#[test]
fn native_solver_work_cancels_through_shared_request_registry_and_releases() {
    use std::sync::mpsc;
    let request = json!({"operation":"reasoning.solve_linear","requestId":"reasoning-cancellation-regression","matrix":[[17,3,-2],[1,19,4],[5,-2,23]],"rhs":[7,11,13]});
    let worker_request = request.clone();
    let (completed_tx, completed_rx) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        control_intelligence::foundation::with_work(&worker_request, |cancel| {
            let mut first = true;
            loop {
                match control_intelligence::reasoning::execute_cancelable(&worker_request, cancel) {
                    Ok(_) => {
                        if first {
                            completed_tx.send(()).unwrap();
                            first = false;
                        }
                    }
                    Err(error) => return Err::<Value, String>(error),
                }
            }
        })
    });
    completed_rx
        .recv()
        .expect("at least one actual solve before cancellation");
    assert_eq!(
        run(json!({"op":"foundation.cancel","requestId":"reasoning-cancellation-regression"}))
            ["signalled"],
        true
    );
    let error = worker.join().unwrap().unwrap_err();
    assert!(error.contains("E_CANCELLED"), "{error}");
    assert_eq!(run(request)["status"], "unique");
}

#[test]
fn synthesis_admission_includes_exact_certificate_working_set() {
    // A one-column feature table fits this grant, but the independent exact
    // row-combination certificate does not. Reject before allocating it.
    let observations = (0i64..80)
        .map(|x| json!({"inputs":{"x":x},"output":3*x+2}))
        .collect::<Vec<_>>();
    let result = run(
        json!({"operation":"reasoning.synthesize","examples":observations,"memory_bytes":100_000}),
    );
    assert_eq!(result["status"], "resource_blocked");
    assert_eq!(result["candidate_constructed"], false);
    assert!(result["reason"].as_str().unwrap().contains("certificate"));
    let solved = run(
        json!({"operation":"reasoning.synthesize","examples":observations,"memory_bytes":4_194_304,"validation":[{"inputs":{"x":-29},"output":-85}]}),
    );
    assert_eq!(solved["verification"]["validation_passed"], true);
}
