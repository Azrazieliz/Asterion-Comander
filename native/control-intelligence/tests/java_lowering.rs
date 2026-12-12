//! Source semantics, not an instruction to schedule an action. Source text is
//! data and is never passed to a Java compiler by the native kernel.
use control_intelligence::dispatch;
use serde_json::{json, Value};

const SCHEDULE: &str = include_str!(
    "../../../android/app/src/main/java/com/asterion/control/AssistantSchedulePlan.java"
);
fn target(src: &str, method: &str, domain: Value, bindings: Value) -> Value {
    json!({"operation":"reasoning.analyze_source","files":[{"path":"Input.java","language":"java","source":src}],
        "semanticTarget":{"path":"Input.java","method":method,"domain":domain,"bindings":bindings}})
}
fn method(body: &str, domain: Value) -> Value {
    let source = format!("class Arithmetic {{ static long compute(int x) {{ {body} }} }}");
    target(&source, "compute", domain, json!({}))
}
fn semantics(q: Value) -> Value {
    let response = dispatch(q).unwrap();
    assert_eq!(response["semantics"]["status"], "bounded_executable");
    assert_eq!(
        response["files"][0]["source_sha256"],
        response["semantics"]["sourceFileSha256"]
    );
    response["semantics"].clone()
}

#[test]
fn actual_control_arithmetic_lowers_to_an_independently_rechecked_executable() {
    let mut q = target(
        SCHEDULE,
        "first",
        json!({"now":[0,3_000_000_000_000i64],"delay":[1,525600]}),
        json!({}),
    );
    q["semanticTarget"]["points"] = json!([{"now":123456789,"delay":525600}]);
    let semantic = semantics(q);
    assert_eq!(semantic["parameters"]["now"], "long");
    assert_eq!(semantic["parameters"]["delay"], "int");
    assert_eq!(semantic["evolutionCompatible"], true);
    assert_eq!(semantic["activationPerformed"], false);
    assert_eq!(semantic["javaExecuted"], false);
    assert_eq!(semantic["generalIntelligenceQualified"], false);
    assert!(semantic["checks"].as_array().unwrap().len() >= 4);
    for row in semantic["checks"].as_array().unwrap() {
        let x = &row["inputs"];
        let expected = x["now"].as_i64().unwrap() + x["delay"].as_i64().unwrap() * 60000;
        assert_eq!(row["actual"], expected);
        assert_eq!(row["verified"], true);
    }
    let dir = tempfile::tempdir().unwrap();
    let activated = dispatch(
        json!({"operation":"evolution.optimize","workspace":dir.path(),"expectedCurrent":"",
        "expression":semantic["expression"],"domain":semantic["domain"]}),
    )
    .unwrap();
    let actual=dispatch(json!({"operation":"evolution.invoke","workspace":dir.path(),"inputs":{"now":5678,"delay":102}})).unwrap();
    assert_eq!(actual["revision"], activated["current"]);
    assert_eq!(actual["receipt"]["result"], 5678 + 102 * 60000);
}

#[test]
fn specialization_preserves_guard_order_short_circuit_and_integer_division() {
    for interval in [0, 15, 51] {
        let due = 3_000_000i64;
        let mut q = target(
            SCHEDULE,
            "next",
            json!({"now":[0,30000000]}),
            json!({"due":due,"interval":interval}),
        );
        q["semanticTarget"]["points"] =
            json!([{"now":due-1},{"now":due},{"now":due+1},{"now":due+900000}]);
        let result = semantics(q);
        if interval != 0 {
            assert_eq!(result["expression"]["op"], "if_lt");
            assert_eq!(result["expression"]["threshold"], due);
            // The producer has no proof for general nested integer quotients.
            assert_eq!(result["evolutionCompatible"], false);
        } else {
            assert_eq!(result["expression"], json!({"op":"const","value":0}));
        }
        for row in result["checks"].as_array().unwrap() {
            let now = row["inputs"]["now"].as_i64().unwrap();
            let period = interval * 60000;
            let expected = if interval == 0 {
                0
            } else if now < due {
                due
            } else {
                due + (1 + (now - due) / period) * period
            };
            assert_eq!(row["actual"], expected);
        }
    }
}

#[test]
fn java_integer_promotion_and_bounds_are_checked_before_widening() {
    // Java must perform this product as int *before* returning a long.
    let domain = json!({"x":[1,525600]});
    for body in [
        "return x*60000;",
        "long delay=x*60000;return delay;",
        "return Math.multiplyExact(x,60000);",
        "int dead=x*60000; return 0;",
    ] {
        assert!(dispatch(method(body, domain.clone()))
            .unwrap_err()
            .contains("E_RANGE"));
    }
    let sem = semantics(method("return x*60000L;", domain));
    assert_eq!(sem["expression"]["op"], "mul");
    let signed = semantics(method(
        "final long a=x*3L-2;return a/7;",
        json!({"x":[-81,93]}),
    ));
    for row in signed["checks"].as_array().unwrap() {
        assert_eq!(
            row["actual"],
            (row["inputs"]["x"].as_i64().unwrap() * 3 - 2) / 7
        );
    }
}

#[test]
fn branch_specific_bounds_do_not_evaluate_dead_overflows() {
    let d = json!({"x":[-2_000_000_000,2_000_000_000]});
    let good = semantics(method(
        "if(x<0)return x+1000000000;return x-1000000000;",
        d.clone(),
    ));
    assert_eq!(good["expression"]["op"], "if_lt");
    let bad = method("if(x<0)return x-1000000000;return x+1000000000;", d);
    assert!(dispatch(bad).unwrap_err().contains("E_RANGE"));
}

#[test]
fn unsupported_ambiguous_or_unbound_code_never_falls_back_to_lexical_success() {
    for body in [
        "x++; return x;",
        "return x/0;",
        "return other(x);",
        "return 012;",
        "return 2.5;",
        "int y=x+1L;return y;",
        "return x--1;",
        "return x*x*x*x*x*x*x*x*x*x*x*x;",
        "return x + missing;",
        "while(x>0){} return 0;",
        "return Math.abs(x);",
    ] {
        assert!(
            dispatch(method(body, json!({"x":[-10,10]}))).is_err(),
            "{body}"
        );
    }
    let overloaded = "class A{static long f(int x){return x;} static long f(long x){return x+1;}}";
    assert!(
        dispatch(target(overloaded, "f", json!({"x":[1,5]}), json!({})))
            .unwrap_err()
            .contains("E_AMBIGUOUS")
    );
    let mut q = method("return x;", json!({"x":[1,5]}));
    q["semanticTarget"]["sourceFileSha256"] = json!("different-source");
    assert!(dispatch(q).unwrap_err().contains("E_CONFLICT"));
    let mut q = method("return x;", json!({"x":[1,5]}));
    q["semanticTarget"]["points"] = json!([{"x":6}]);
    assert!(dispatch(q).unwrap_err().contains("E_DOMAIN"));
    for domain in [
        json!({"other":[1,5]}),
        json!({"x":[0,4294967296i64]}),
        json!({"x":[1,5],"z":[0,1]}),
    ] {
        assert!(dispatch(method("return x;", domain)).is_err());
    }
}

#[test]
fn admission_bounds_repeated_local_expansion_and_preserves_cancellation() {
    let mut body = "long a0=x;".to_string();
    for i in 1..=24 {
        body.push_str(&format!("long a{i}=a{}+a{};", i - 1, i - 1));
    }
    body.push_str("return a24;");
    let mut q = method(&body, json!({"x":[0,1]}));
    q["memory_bytes"] = json!(32 << 20);
    assert!(dispatch(q).unwrap_err().contains("E_RESOURCE"));
    let mut q = method("return x+1;", json!({"x":[0,1]}));
    q["maximumWork"] = json!(1);
    assert!(dispatch(q.clone()).unwrap_err().contains("E_RESOURCE"));
    q["requestId"] = json!("java-cancel-before-parse");
    for operation in ["foundation.prepare", "foundation.cancel"] {
        dispatch(json!({"operation":operation,"requestId":q["requestId"]})).unwrap();
    }
    assert!(dispatch(q).unwrap_err().contains("E_CANCELLED"));
}

#[test]
fn source_side_effect_boundaries_and_host_execution_grants_are_not_ignored() {
    let source = "class A { synchronized static long apply(int x){return x+1;} }";
    assert!(dispatch(target(source, "apply", json!({"x":[1,4]}), json!({}))).is_err());
    let escaped = r"class A { static long apply(int x){ // \u000a return 9;
    return x;} }";
    assert!(dispatch(target(escaped, "apply", json!({"x":[1,4]}), json!({}))).is_err());
    let mut request = method("return (x+3)*17;", json!({"x":[-90,90]}));
    request["execution_budget"] = json!({"maxSteps":1});
    assert!(dispatch(request.clone())
        .unwrap_err()
        .contains("E_EXECUTION"));
    request["executionBudget"] = json!({"maxSteps":10000});
    assert!(dispatch(request).unwrap_err().contains("E_INPUT"));
    let mut memory = method("return x;", json!({"x":[0,1]}));
    memory["semanticTarget"]["challengeCount"] = json!(u64::MAX);
    assert!(dispatch(memory).unwrap_err().contains("E_RESOURCE"));
}
