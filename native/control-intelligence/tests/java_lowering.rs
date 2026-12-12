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

#[test]
fn semantics_and_independently_acquired_guard_have_a_machine_checked_common_contract() {
    let domain = json!({"x":[64,4_000_000]});
    let source = semantics(method("return Math.max(8L<<20,x*8L);", domain.clone()));
    assert_eq!(source["evolutionCompatible"], true);
    assert_eq!(source["expression"]["threshold"], 1_048_577);
    let observations = [64i64, 1_048_575, 1_048_577, 3_000_000]
        .map(|x| json!({"inputs":{"x":x},"output":(8i64<<20).max(8*x)}));
    let learned = dispatch(json!({"operation":"reasoning.refine","acquisition":{
        "model":"piecewise_affine","max_splits":1,"examples":observations}}))
    .unwrap();
    assert_eq!(learned["status"], "no_informative_probe");
    let dir = tempfile::tempdir().unwrap();
    let retained = dispatch(
        json!({"operation":"evolution.optimize","workspace":dir.path(),"expectedCurrent":"",
        "expression":learned["expression"],"domain":domain}),
    )
    .unwrap();
    let check = json!({"operation":"evolution.verify_current","workspace":dir.path(),
        "expectedCurrent":retained["current"],"expression":source["expression"],"domain":domain});
    let agreement = dispatch(check.clone()).unwrap();
    assert_eq!(agreement["proof"]["kind"], "exact-guarded-program-identity");
    assert_eq!(agreement["proof"]["equal"], true);
    let mut changed = check;
    changed["expression"] =
        semantics(method("return Math.max(8L<<20,x*9L);", domain))["expression"].clone();
    assert!(dispatch(changed).unwrap_err().contains("E_PROOF"));
}

#[test]
fn derive_exact_integer_crossings_for_both_slope_directions_and_nonintegral_roots() {
    let all = (-54..=54).map(|x| json!({"x":x})).collect::<Vec<_>>();
    for body in [
        "return Math.min(7*x+1, 23-5*x);",
        "return Math.max(23-5*x, 7*x+1);",
        "return Math.max(-13*x-6, -29);",
        "return Math.min(3*x-8, -2*x-18);",
        "return Math.max(10,11);",
        "return Math.min(x+300,x+9);",
    ] {
        let mut req = method(body, json!({"x":[-54,54]}));
        req["semanticTarget"]["points"] = json!(all);
        let result = semantics(req);
        assert_eq!(result["checks"].as_array().unwrap().len(), 109);
        for row in result["checks"].as_array().unwrap() {
            let x = row["inputs"]["x"].as_i64().unwrap();
            let expected = match body {
                "return Math.min(7*x+1, 23-5*x);" => (7 * x + 1).min(23 - 5 * x),
                "return Math.max(23-5*x, 7*x+1);" => (23 - 5 * x).max(7 * x + 1),
                "return Math.max(-13*x-6, -29);" => (-13 * x - 6).max(-29),
                "return Math.min(3*x-8, -2*x-18);" => (3 * x - 8).min(-2 * x - 18),
                "return Math.max(10,11);" => 11,
                _ => x + 9,
            };
            assert_eq!(row["actual"], expected, "{body} on {x}");
        }
    }
}

#[test]
fn eager_arguments_and_java_shift_width_cannot_be_optimized_away() {
    for body in [
        "return Math.max(2000000000, x*60000);",
        "return Math.min(0, Math.multiplyExact(x,60000));",
        "return Math.max(1L,x<<18L);",
    ] {
        let bad = dispatch(method(body, json!({"x":[1,525600]})));
        assert!(bad.unwrap_err().contains("E_RANGE"), "{body}");
    }
    for body in ["return x<<32L;", "return x<<64;", "return x<<0;"] {
        let sem = semantics(method(body, json!({"x":[-300,300]})));
        for row in sem["checks"].as_array().unwrap() {
            assert_eq!(row["actual"], row["inputs"]["x"]);
        }
    }
    let sem = semantics(method("return 3L<<2+1;", json!({"x":[-3,3]})));
    assert_eq!(sem["expression"], json!({"op":"const","value":24}));
    assert!(dispatch(method("return Math.max(x*x,7);", json!({"x":[-10,10]}))).is_err());
    assert!(dispatch(method("return 1<<x;", json!({"x":[0,7]}))).is_err());
}

#[test]
fn same_class_static_pure_calls_compose_with_lexical_scope_and_argument_order() {
    let source = r#"
    final class Calculator {
        static long schedule(long now,int interval){
            long z=9;
            if(interval<1) return now;
            return difference(now,period(interval)) + difference(z,period(interval));
        }
        private static long difference(long z,long a){return Math.subtractExact(z,a);}
        private static long period(int z){
            long now=minutes(z,60000L);
            return now;
        }
        private static long minutes(int z,long a){return z*a;}
    }"#;
    let semantic = semantics(target(
        source,
        "schedule",
        json!({"now":[0,999999],"interval":[0,525600]}),
        json!({}),
    ));
    let edges = semantic["resolvedCalls"].as_array().unwrap();
    // Call sites, not expanded copies of the shared helper body.
    assert_eq!(edges.len(), 5);
    assert_eq!(edges.iter().filter(|e| e["method"] == "minutes").count(), 1);
    assert!(
        edges
            .iter()
            .all(|e| e["resolution"] == "private_static_same_class"
                && e["line"].as_u64().unwrap() > 0)
    );
    for row in semantic["checks"].as_array().unwrap() {
        let now = row["inputs"]["now"].as_i64().unwrap();
        let minutes = row["inputs"]["interval"].as_i64().unwrap();
        let expected = if minutes < 1 {
            now
        } else {
            now - 2 * minutes * 60000 + 9
        };
        assert_eq!(row["actual"], expected);
    }
    assert_eq!(semantic["evolutionCompatible"], true);
}

#[test]
fn helper_arguments_are_eager_but_call_sites_on_dead_paths_are_not() {
    let code = |body: &str| {
        format!("class A{{ static long compute(int x){{{body}}} private static long keep(long safe,long unused){{return safe;}} }}")
    };
    let domain = json!({"x":[100000,500000]});
    let bad = target(
        &code("return keep(0,x*60000);"),
        "compute",
        domain.clone(),
        json!({}),
    );
    assert!(dispatch(bad).unwrap_err().contains("E_RANGE"));
    let good = target(
        &code("if(x<500001)return 5;return keep(0,x*60000);"),
        "compute",
        domain,
        json!({}),
    );
    let semantic = semantics(good);
    assert!(semantic["checks"]
        .as_array()
        .unwrap()
        .iter()
        .all(|r| r["actual"] == 5));
}

#[test]
fn unresolved_dynamic_recursive_and_ill_typed_helpers_fail_closed() {
    let q = |defs: &str| {
        target(
            &format!("class A{{static long compute(int x){{return helper(x);}} {defs} }}"),
            "compute",
            json!({"x":[1,3]}),
            json!({}),
        )
    };
    for defs in [
        "private long helper(int n){return n;}",
        "private static long helper(int n,int m){return n;}",
        "static long helper(int n){return n;}",
        "private static long helper(int n){return helper(n);}",
        "private static long helper(int n){return other(n);} private static long other(int x){return helper(x);}",
        "private static long helper(int n){return n;} private static long helper(long n){return n+1;}",
        "private static long helper(int n){return x+n;}",
        "private static long helper(int n){return unknown(n);}",
        "private static long helper(int n){return n++;}",
        "private static long helper(int n){return narrow(3L);} private static long narrow(int x){return x;}",
        "class Other{private static long helper(int n){return n;}}",
    ]{
        assert!(dispatch(q(defs)).is_err(),"{defs}");
    }
}

#[test]
fn report_exact_utf8_operator_site_of_a_range_failure_inside_a_called_method() {
    let source="class Time {\n// échelle 🕓\nstatic long deadline(int x){return convert(x);}\nprivate static long convert(int n){return n*60000;}\n}";
    let query = |text: &str| target(text, "deadline", json!({"x":[1,525600]}), json!({}));
    let failure = dispatch(query(source)).unwrap_err();
    assert!(failure.starts_with("E_RANGE"));
    assert!(
        failure.contains(&format!("Java line 4 byte {}", source.find('*').unwrap())),
        "{failure}"
    );
    let fixed = semantics(query(&source.replace("*60000", "*60000L")));
    for row in fixed["checks"].as_array().unwrap() {
        assert_eq!(row["actual"], row["inputs"]["x"].as_i64().unwrap() * 60000);
    }
}

fn diagnose(mut q: Value) -> Value {
    q["semanticTarget"]["diagnoseOverflow"] = json!(true);
    let response = dispatch(q).unwrap();
    let sem = &response["semantics"];
    assert_eq!(sem["status"], "rejected_range");
    assert_eq!(
        sem["sourceFileSha256"],
        response["files"][0]["source_sha256"]
    );
    assert_eq!(sem["activationPerformed"], false);
    assert_eq!(sem["javaExecuted"], false);
    assert_eq!(sem["wp09Executed"], false);
    assert!(sem.get("expression").is_none());
    sem.clone()
}

#[test]
fn rejected_integer_schedule_products_have_concrete_adjacent_boundary_evidence() {
    for (body, effect) in [
        ("return x*60000;", "wrapped_int"),
        ("return Math.multiplyExact(x,60000);", "ArithmeticException"),
        ("long z=x*60000;return z;", "wrapped_int"),
    ] {
        let q = method(body, json!({"x":[1,525600]}));
        assert!(dispatch(q.clone()).unwrap_err().starts_with("E_RANGE"));
        let sem = diagnose(q);
        let evidence = &sem["overflow"];
        assert_eq!(evidence["outcome"], "observed");
        let w = &evidence["witness"];
        assert_eq!(w["inputs"]["x"], 35792);
        assert_eq!(w["operator"], "mul");
        assert_eq!(w["left"], 35792);
        assert_eq!(w["right"], 60000);
        assert_eq!(w["mathematicalInteger"], "2147520000");
        assert_eq!(w["effect"], effect);
        if effect == "wrapped_int" {
            assert_eq!(w["wrappedValue"], 35792i32.wrapping_mul(60000));
        } else {
            assert_eq!(w["wrappedValue"], Value::Null);
        }
        assert_eq!(w["safeNeighbor"]["inputs"]["x"], 35791);
        assert_eq!(w["safeNeighbor"]["returned"], 2_147_460_000i64);
    }
}

#[test]
fn failure_replay_respects_guard_regions_helper_scope_and_exact_utf8_sites() {
    let source="class W{\n// © horaires\nstatic long trim(int x){if(x<1 || x>45000)return 0;return minutes(x+1);}\nprivate static long minutes(int n){return Math.multiplyExact(n,60000);}}";
    let sem = diagnose(target(
        source,
        "trim",
        json!({"x":[-500000,525600]}),
        json!({}),
    ));
    let overflow = &sem["overflow"];
    assert_eq!(overflow["liveDomain"]["x"], json!([1, 45000]));
    let w = &overflow["witness"];
    assert_eq!(w["inputs"]["x"], 35791);
    assert_eq!(w["left"], 35792);
    assert_eq!(w["byte"], source.find("Math.multiplyExact").unwrap());
    assert_eq!(w["line"], 4);
    assert_eq!(w["effect"], "ArithmeticException");
    let low = diagnose(method("return x*60000;", json!({"x":[-525600,-1]})));
    let w = &low["overflow"]["witness"];
    assert_eq!(w["inputs"]["x"], -35792);
    assert_eq!(w["mathematicalInteger"], "-2147520000");
    assert_eq!(w["safeNeighbor"]["inputs"]["x"], -35791);
}

#[test]
fn an_interval_rejection_alone_is_not_a_witness_and_opt_in_cannot_bypass_other_errors() {
    let all = json!({"x":[i32::MIN,i32::MAX]});
    let sem = diagnose(method("return x-x;", all.clone()));
    assert_eq!(sem["overflow"]["outcome"], "not_established");
    assert_eq!(sem["overflow"]["witness"], Value::Null);
    let sem = diagnose(method("return x*x;", all));
    let w = &sem["overflow"]["witness"];
    assert_eq!(sem["overflow"]["outcome"], "observed");
    assert!(
        w["mathematicalInteger"]
            .as_str()
            .unwrap()
            .parse::<i64>()
            .unwrap()
            > i32::MAX as i64
    );
    for body in ["return x*60000L;", "return 0;"] {
        let mut good = method(body, json!({"x":[1,525600]}));
        good["semanticTarget"]["diagnoseOverflow"] = json!(true);
        assert_eq!(semantics(good)["status"], "bounded_executable");
    }
    for body in [
        "return x/0;",
        "return missing(x);",
        "return x*9007199254740991L;",
    ] {
        let mut bad = method(body, json!({"x":[1,525600]}));
        bad["semanticTarget"]["diagnoseOverflow"] = json!(true);
        assert!(dispatch(bad).is_err());
    }
    let mut invalid = method("return x;", json!({"x":[1,5]}));
    invalid["semanticTarget"]["diagnoseOverflow"] = json!("yes");
    assert!(dispatch(invalid).unwrap_err().contains("E_INPUT"));
}

#[test]
fn overflow_observation_never_treats_the_intermediate_as_a_returned_method_value() {
    let sem = diagnose(method(
        "int unused=x*60000;return 7;",
        json!({"x":[40000,50000]}),
    ));
    let w = &sem["overflow"]["witness"];
    assert_eq!(w["effect"], "wrapped_int");
    assert_eq!(w["safeNeighbor"], Value::Null);
    assert!(w.get("returned").is_none());
    let sem = diagnose(method("return x+1;", json!({"x":[0,i32::MAX]})));
    assert_eq!(sem["overflow"]["witness"]["wrappedValue"], i32::MIN);
    let sem = diagnose(method("return x-1;", json!({"x":[i32::MIN,0]})));
    assert_eq!(sem["overflow"]["witness"]["wrappedValue"], i32::MAX);
}

#[test]
fn isolate_a_single_live_axis_without_changing_the_other_scheduling_parameters() {
    let src = "class Times{static long first(long now,int delay){return now+delay*60000;}}";
    let q = target(
        src,
        "first",
        json!({"now":[0,3_000_000_000_000i64],"delay":[1,525600]}),
        json!({}),
    );
    let sem = diagnose(q.clone());
    let witness = &sem["overflow"]["witness"];
    let adjacent = &witness["safeNeighbor"];
    assert_eq!(adjacent["axis"], "delay");
    assert_eq!(adjacent["inputs"]["now"], witness["inputs"]["now"]);
    assert_eq!(adjacent["inputs"]["delay"], 35791);
    assert_eq!(witness["inputs"]["delay"], 35792);
    let mut bad = q.clone();
    bad["semanticTarget"]["diagnoseOverflow"] = json!(true);
    bad["maximumWork"] = json!(sem["workUnits"].as_u64().unwrap() - 1);
    assert!(dispatch(bad).unwrap_err().contains("E_RESOURCE"));
    let mut invalid = q;
    invalid["semanticTarget"]["diagnoseOverflow"] = json!(true);
    invalid["semanticTarget"]["comparePath"] = json!("other.java");
    assert!(dispatch(invalid).unwrap_err().contains("E_INPUT"));
}

fn repair(mut q: Value) -> Value {
    q["semanticTarget"]["diagnoseOverflow"] = json!(true);
    q["semanticTarget"]["suggestLiteralWidening"] = json!(true);
    let response = dispatch(q).unwrap();
    let sem = &response["semantics"];
    assert_eq!(sem["status"], "rejected_range");
    assert_eq!(sem["activationPerformed"], false);
    assert_eq!(sem["javaExecuted"], false);
    assert_eq!(sem["widening"]["applied"], false);
    assert_eq!(sem["widening"]["authorizedForActivation"], false);
    assert!(sem.get("expression").is_none());
    sem.clone()
}

#[test]
fn literal_widening_is_reparsed_reexecuted_and_bound_to_the_exact_original_bytes() {
    let source="class W{\n// Δ horaire 🕒\nstatic long first(long now,int delay){return now+delay*60000;}}";
    let domain = json!({"now":[123,3_000_000_000_000i64],"delay":[1,525600]});
    let mut q = target(source, "first", domain.clone(), json!({}));
    q["semanticTarget"]["points"] = json!([{"now":123,"delay":15},{"now":777,"delay":525600}]);
    let dir = tempfile::tempdir().unwrap();
    q["workspace"] = json!(dir.path());
    let sem = repair(q);
    let proposed = &sem["widening"];
    assert_eq!(proposed["status"], "validated_candidate");
    assert_eq!(proposed["wp09Executed"], true);
    let rows = proposed["checks"].as_array().unwrap();
    assert_eq!(rows.len(), proposed["checkedInputs"]);
    for row in rows {
        let now = row["inputs"]["now"].as_i64().unwrap();
        let minutes = row["inputs"]["delay"].as_i64().unwrap();
        assert_eq!(row["actual"], now + minutes * 60000);
        assert_eq!(row["actual"], row["sourceInterpreter"]);
        assert_eq!(
            row["validation"],
            if minutes <= 35791 {
                "unchanged_normal_return"
            } else {
                "single_operation_widened"
            }
        );
    }
    assert!(rows
        .iter()
        .any(|r| r["inputs"] == json!({"now":777,"delay":525600})));
    let edit = &proposed["edit"];
    assert_eq!(edit["path"], "Input.java");
    assert_eq!(edit["expectedSourceFileSha256"], sem["sourceFileSha256"]);
    let offset = source.find("60000").unwrap() + 5;
    assert_eq!(edit["byteStart"], offset);
    assert_eq!(edit["byteEnd"], offset);
    assert_eq!(edit["insert"], "L");
    let mut revised = source.to_owned();
    revised.insert_str(offset, edit["insert"].as_str().unwrap());
    let checked = semantics(target(&revised, "first", domain, json!({})));
    assert_eq!(
        proposed["candidate"]["sourceFileSha256"],
        checked["sourceFileSha256"]
    );
    assert_eq!(
        proposed["candidate"]["sourceSha256"],
        checked["sourceSha256"]
    );
    assert_eq!(
        proposed["candidate"]["packageRevision"],
        checked["packageRevision"]
    );
    assert_eq!(proposed["witnessResult"], 2_147_520_123i64);
    assert_eq!(proposed["safeNeighborResult"], 2_147_460_123i64);
    assert!(proposed["unchangedNormalInputs"].as_u64().unwrap() >= 2);
    assert!(proposed["matchedWidenedInputs"].as_u64().unwrap() >= 2);
    assert_eq!(
        proposed["checkedInputs"].as_u64().unwrap(),
        proposed["unchangedNormalInputs"].as_u64().unwrap()
            + proposed["matchedWidenedInputs"].as_u64().unwrap()
    );
    assert!(dir.path().read_dir().unwrap().next().is_none());
}

#[test]
fn exact_calls_and_both_literal_positions_require_real_witness_replay() {
    for body in [
        "return 60000*x;",
        "return Math.multiplyExact(x,60000);",
        "return Math.multiplyExact(60000,x);",
        "if(x<1)return 0;return x*(60000);",
    ] {
        let sem = repair(method(body, json!({"x":[1,525600]})));
        let p = &sem["widening"];
        assert_eq!(p["status"], "validated_candidate", "{body}");
        assert_eq!(p["witnessResult"], 2_147_520_000i64);
        assert_eq!(p["safeNeighborResult"], 2_147_460_000i64);
    }
    for (body, lo, hi, result) in [
        ("return x+1;", 0, i32::MAX, 2_147_483_648i64),
        ("return x-1;", i32::MIN, 0, -2_147_483_649i64),
    ] {
        let sem = repair(method(body, json!({"x":[lo,hi]})));
        assert_eq!(sem["widening"]["witnessResult"], result);
    }
}

#[test]
fn no_edit_for_unobserved_unsupported_unrelated_or_still_unsafe_conditions() {
    let cases = [
        method("return x-x;", json!({"x":[i32::MIN,i32::MAX]})),
        method("return x*x;", json!({"x":[1,525600]})),
        method("int z=x*60000;return 7;", json!({"x":[1,525600]})),
        method("return (x*60000)+1;", json!({"x":[1,525600]})),
        method("if(x*60000>0)return 9;return -1;", json!({"x":[1,525600]})),
        method("return x*2147483647;", json!({"x":[1,10_000_000]})),
        target(
            "class A{static int n(int x){return x*60000;}}",
            "n",
            json!({"x":[1,525600]}),
            json!({}),
        ),
    ];
    for q in cases {
        let p = repair(q)["widening"].clone();
        assert_ne!(p["status"], "validated_candidate");
        assert!(p.get("edit").is_none());
    }
}

#[test]
fn read_only_candidate_cannot_relax_existing_source_pins_or_execution_grants() {
    let mut q = method("return x*60000;", json!({"x":[1,525600]}));
    q["semanticTarget"]["suggestLiteralWidening"] = json!(true);
    assert!(dispatch(q.clone()).unwrap_err().contains("E_INPUT"));
    q["semanticTarget"]["diagnoseOverflow"] = json!(true);
    let mut bad = q.clone();
    bad["semanticTarget"]["sourceFileSha256"] = json!("not_the_original");
    assert!(dispatch(bad).unwrap_err().contains("E_CONFLICT"));
    let mut bad = q.clone();
    bad["execution_budget"] = json!({"maxSteps":1});
    assert!(dispatch(bad).unwrap_err().contains("E_EXECUTION"));
    let mut bad = q.clone();
    bad["semanticTarget"]["points"] = json!([{"x":0}]);
    assert!(dispatch(bad).unwrap_err().contains("E_DOMAIN"));
    let mut bad = q.clone();
    bad["semanticTarget"]["challengeCount"] = json!(0);
    assert!(matches!(dispatch(bad),Err(message) if message.contains("E_TYPE")));
    let mut bad = q.clone();
    bad["semanticTarget"]["suggestLiteralWidening"] = json!("always");
    assert!(dispatch(bad).unwrap_err().contains("E_INPUT"));
    let spent = diagnose(method("return x*60000;", json!({"x":[1,525600]})))["workUnits"]
        .as_u64()
        .unwrap();
    q["maximumWork"] = json!(spent + 3);
    assert!(dispatch(q).unwrap_err().contains("E_RESOURCE"));
}

#[test]
fn explicit_long_cast_promotes_only_the_selected_operand() {
    let domain = json!({"x":[-525600,525600]});
    for body in [
        "return (long)x * 60000;",
        "return 60000 * (long)(x);",
        "return Math.multiplyExact((long) x, 60000);",
        "return Math.multiplyExact(x, (long) 60000);",
        "long y = (long)(long)x; return y * 60000;",
    ] {
        let sem = semantics(method(body, domain.clone()));
        for row in sem["checks"].as_array().unwrap() {
            let x = row["inputs"]["x"].as_i64().unwrap();
            assert_eq!(row["actual"], x * 60000, "{body}");
            assert_eq!(row["sourceInterpreter"], row["actual"]);
        }
    }
    for (body, effect) in [
        ("return (long)(x * 60000);", "wrapped_int"),
        (
            "return (long)Math.multiplyExact(x,60000);",
            "ArithmeticException",
        ),
        ("return (long)(x * 60000) * 1;", "wrapped_int"),
    ] {
        let q = method(body, json!({"x":[1,525600]}));
        assert!(dispatch(q.clone()).unwrap_err().starts_with("E_RANGE"));
        let sem = repair(q);
        assert_eq!(sem["overflow"]["witness"]["effect"], effect);
        assert_eq!(sem["overflow"]["witness"]["inputs"]["x"], 35792);
        assert_eq!(
            sem["overflow"]["witness"]["safeNeighbor"]["inputs"]["x"],
            35791
        );
        assert_eq!(sem["widening"]["status"], "not_applicable");
    }
}

#[test]
fn explicit_long_cast_respects_unary_order_and_integer_shift_width() {
    let domain = json!({"x":[i32::MIN,i32::MAX]});
    let sem = semantics(method("return -(long)x;", domain.clone()));
    assert!(sem["checks"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["inputs"]["x"] == i32::MIN && r["actual"] == 2_147_483_648i64));
    let late = diagnose(method("return (long)-x;", domain));
    assert_eq!(late["overflow"]["witness"]["inputs"]["x"], i32::MIN);
    assert_eq!(late["overflow"]["witness"]["wrappedValue"], i32::MIN);
    for (body, scale) in [
        ("return (long)x << 32;", 1i64 << 32),
        ("return (long)(x << 32);", 1),
        ("return x << (long)32;", 1),
        ("return (long)(x << 32) << 32;", 1i64 << 32),
    ] {
        let sem = semantics(method(body, json!({"x":[-4000,4000]})));
        for row in sem["checks"].as_array().unwrap() {
            assert_eq!(row["actual"], row["inputs"]["x"].as_i64().unwrap() * scale);
            assert_eq!(row["sourceInterpreter"], row["actual"]);
        }
    }
}

#[test]
fn explicit_long_cast_participates_in_guards_and_typed_helper_calls() {
    let src = "class Time {static long compute(int x) {
        if ((long)x * 60000 > 2147483647) return ticks((long)x);
        return (long)(x * 60000);
    }
    private static long ticks(long x){return x*60000;}}";
    let mut q = target(src, "compute", json!({"x":[1,525600]}), json!({}));
    q["semanticTarget"]["points"] = json!([{"x":35791},{"x":35792}]);
    let sem = semantics(q);
    assert_eq!(sem["expression"]["threshold"], 35792);
    for row in sem["checks"].as_array().unwrap() {
        assert_eq!(row["actual"], row["inputs"]["x"].as_i64().unwrap() * 60000);
    }
    let narrow = src.replace("ticks(long x)", "ticks(int x)");
    assert!(dispatch(target(
        &narrow,
        "compute",
        json!({"x":[1,525600]}),
        json!({})
    ))
    .unwrap_err()
    .starts_with("E_TYPE"));
    for body in [
        "return (int)(x*60000L);",
        "return (Long)x;",
        "return (long)++x;",
        "int z = (long)x; return z;",
        "return (long)(missing(x));",
        "if (x<0) return (byte)x; return 0;",
    ] {
        assert!(
            dispatch(method(body, json!({"x":[1,525600]}))).is_err(),
            "{body}"
        );
    }
    let deep = format!("return {}x;", "(long)".repeat(45));
    assert!(dispatch(method(&deep, json!({"x":[1,5]})))
        .unwrap_err()
        .starts_with("E_RESOURCE"));
}

#[test]
fn explicit_long_cast_source_replay_distinguishes_cast_before_and_after_shift() {
    let mut q = method("return (long)x << 32;", json!({"x":[-4000,4000]}));
    q["semanticTarget"]["comparePath"] = json!("Late.java");
    q["files"].as_array_mut().unwrap().push(json!({
        "path":"Late.java","language":"java",
        "source":"class Late{static long compute(int x){return (long)(x << 32);}}"
    }));
    let sem = semantics(q);
    let w = &sem["comparison"]["witness"];
    let x = w["inputs"]["x"].as_i64().unwrap();
    assert_ne!(x, 0);
    assert_eq!(w["reference"], x << 32);
    assert_eq!(w["candidate"], x);
    for (side, cast, operation, width) in [("reference", 0, 1, "long"), ("candidate", 1, 0, "int")]
    {
        let trace = &w["sourceReplay"][side]["events"];
        assert_eq!(trace[cast]["event"], "cast");
        assert_eq!(trace[cast]["from"], "int");
        assert_eq!(trace[cast]["to"], "long");
        assert_eq!(trace[cast]["value"], x);
        assert_eq!(trace[operation]["operator"], "shl");
        assert_eq!(trace[operation]["type"], width);
    }
}
