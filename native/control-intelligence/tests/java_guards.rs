//! Fixed synthetic integer methods; no compiler or arbitrary code execution.
use control_intelligence::dispatch;
use serde_json::{json, Value};

fn file(path: &str, body: &str) -> Value {
    json!({"path":path,"language":"java",
        "source":format!("class Window {{static long trim(int x){{{body}}}}}")})
}
fn target(body: &str, lo: i64, hi: i64) -> Value {
    json!({"operation":"reasoning.analyze_source","files":[file("before.java",body)],
        "semanticTarget":{"path":"before.java","method":"trim","domain":{"x":[lo,hi]}}})
}
fn check(body: &str, lo: i64, hi: i64, f: impl Fn(i64) -> i64) {
    let mut q = target(body, lo, hi);
    if hi - lo < 200 {
        q["semanticTarget"]["points"] =
            json!((lo..=hi).map(|x| json!({"x":x})).collect::<Vec<_>>());
    }
    let response = dispatch(q).unwrap();
    let sem = &response["semantics"];
    let rows = sem["checks"].as_array().unwrap();
    if hi - lo < 200 {
        assert_eq!(rows.len(), (hi - lo + 1) as usize);
    }
    assert_eq!(sem["activationPerformed"], false);
    assert_eq!(sem["javaExecuted"], false);
    for row in rows {
        let x = row["inputs"]["x"].as_i64().unwrap();
        assert_eq!(row["actual"], f(x), "{body} at {x}");
        assert_eq!(row["sourceInterpreter"], f(x));
    }
}

#[test]
fn conjoined_guards_narrow_each_live_path_before_integer_operations() {
    // Either product overflows if evaluated outside its original branch.
    let lo = i32::MIN as i64;
    let hi = i32::MAX as i64;
    check("if (x >= -35791 && x <= 35791 && Math.multiplyExact(x,60000) >= 0) return x*60000;return -1;",lo,hi,
        |x|if (0..=35791).contains(&x){x*60000}else{-1});
    check(
        "if(x < -35791 || 35791 < x || Math.multiplyExact(x,60000) < 0) return -1; return x*60000;",
        lo,
        hi,
        |x| {
            if (0..=35791).contains(&x) {
                x * 60000
            } else {
                -1
            }
        },
    );
    for body in [
        "if(Math.multiplyExact(x,60000)>=0 && x<=35791)return 1;return 0;",
        "if(x < -35791 || x>35792 || x*60000 < 0)return 1;return 0;",
        "if(x>0 && x*60000 > 0)return 1;return 0;",
    ] {
        assert!(
            dispatch(target(body, lo, hi))
                .unwrap_err()
                .contains("E_RANGE"),
            "{body}"
        );
    }
}

#[test]
fn integer_crossings_cover_both_slopes_equalities_and_nonintegral_roots() {
    for (op, expected) in [
        ("<", [true, false, false]),
        ("<=", [true, true, false]),
        ("==", [false, true, false]),
        (">", [false, false, true]),
        (">=", [false, true, true]),
        ("!=", [true, false, true]),
    ] {
        for (lhs, rhs, k, c) in [
            ("(5*x+2)", "(26-x)", 6, -24),
            ("26-x", "5*x+2", -6, 24),
            ("3*x", "7", 3, -7),
            ("7", "3*x", -3, 7),
            ("x+3", "3+x", 0, 0),
        ] {
            let body = format!("if ({lhs} {op} {rhs}) return 9;return -3;");
            check(&body, -15, 15, |x| {
                if expected[((k * x + c).signum() + 1) as usize] {
                    9
                } else {
                    -3
                }
            });
        }
    }
}

#[test]
fn and_binds_tighter_than_or_and_grouped_predicates_preserve_lazy_order() {
    check("if(x<1 || x>7 && x<10)return 2;return 1;", -20, 20, |x| {
        if x < 1 || x > 7 && x < 10 {
            2
        } else {
            1
        }
    });
    check(
        "if((x<1 || x>7) && (x!=0 && x<10))return 2;return 1;",
        -20,
        20,
        |x| {
            if (x < 1 || x > 7) && (x != 0 && x < 10) {
                2
            } else {
                1
            }
        },
    );
    check(
        "if(x <= 0 || (x>0 && 13/0>3 && x>9))return 2;return 1;",
        -20,
        0,
        |_| 2,
    );
    assert!(
        dispatch(target("if(x<=0 || 13/0>3)return 2;return 1;", -20, 1))
            .unwrap_err()
            .contains("E_DOMAIN")
    );
    // Although dead, the RHS must still parse, resolve and type-check.
    for body in [
        "if(x<=0 || foreign(x)>0)return 2;return 1;",
        "if(x<=0 || missing>0)return 2;return 1;",
        "if(x<=0 || x++>0)return 2;return 1;",
        "if(x<=0 | | x>3)return 2;return 1;",
        "if(x! =2)return 2;return 1;",
        "if(x<=0 & x>0)return 2;return 1;",
        "if(x<=0 | x>0)return 2;return 1;",
    ] {
        assert!(dispatch(target(body, -20, 0)).is_err(), "{body}");
    }
}

#[test]
fn each_continuation_rebinds_its_locals_and_handles_two_independent_axes() {
    let mut q = target("return 0;", -4, 4);
    q["files"][0]["source"]=json!("class Window {static long trim(int x,int y){if(x==0|| (x<3 && y==0))return 0;int z=x*100;if(y!=0 && z>200)return z+y;return z-y;}}");
    q["semanticTarget"]["domain"]["y"] = json!([-3, 3]);
    q["semanticTarget"]["points"] = json!((-4..=4)
        .flat_map(|x| (-3..=3).map(move |y| json!({"x":x,"y":y})))
        .collect::<Vec<_>>());
    let result = dispatch(q).unwrap();
    let rows = result["semantics"]["checks"].as_array().unwrap();
    assert_eq!(rows.len(), 63);
    for row in rows {
        let x = row["inputs"]["x"].as_i64().unwrap();
        let y = row["inputs"]["y"].as_i64().unwrap();
        let z = x * 100;
        let expected = if x == 0 || x < 3 && y == 0 {
            0
        } else if y != 0 && z > 200 {
            z + y
        } else {
            z - y
        };
        assert_eq!(row["actual"], expected);
        assert_eq!(row["sourceInterpreter"], expected);
    }
}

#[test]
fn a_singleton_counterexample_replays_only_the_evaluated_guard_atoms() {
    let mut q = target("return 2*x+1;", 0, 4_000_000);
    q["files"].as_array_mut().unwrap().push(file(
        "after.java",
        "if(x<0 && x<1 || 6*x==822 || x<0) return 0; return x+x+1;",
    ));
    q["semanticTarget"]["comparePath"] = json!("after.java");
    let result = dispatch(q).unwrap();
    let comparison = &result["semantics"]["comparison"];
    assert_eq!(comparison["status"], "different");
    let witness = &comparison["witness"];
    assert_eq!(witness["inputs"]["x"], 137);
    let events = witness["sourceReplay"]["candidate"]["events"]
        .as_array()
        .unwrap();
    let guards = events
        .iter()
        .filter(|e| e["event"] == "guard")
        .collect::<Vec<_>>();
    assert_eq!(guards.len(), 2);
    assert_eq!(guards[0]["comparison"], "lt");
    assert_eq!(guards[0]["taken"], false);
    assert_eq!(guards[1]["comparison"], "eq");
    assert_eq!(guards[1]["left"], 822);
    assert_eq!(guards[1]["taken"], true);
    assert_eq!(events.last().unwrap()["value"], 0);
}

#[test]
fn conditional_expansion_is_bounded_and_unproved_axes_stay_unsupported() {
    let mut body = (1..=15)
        .map(|n| format!("if(x=={})return {n};", 2 * n))
        .collect::<String>();
    body.push_str("return -1;");
    assert!(dispatch(target(&body, 0, 100))
        .unwrap_err()
        .contains("E_RESOURCE"));
    let mut q = target("return 0;", -4, 4);
    q["files"][0]["source"] =
        json!("class Window {static long trim(int x,int y){if(x<=y)return x;return y;}}");
    q["semanticTarget"]["domain"]["y"] = json!([-3, 3]);
    assert!(dispatch(q).unwrap_err().contains("E_UNSUPPORTED"));
}

#[test]
fn earlier_eager_locals_are_checked_once_then_restricted_to_their_live_continuations() {
    check(
        "int delay=x*2; if(delay>=0 && delay<=35791)return delay*60000;return -1;",
        -500000,
        500000,
        |x| {
            if (0..=35791).contains(&(x * 2)) {
                x * 120000
            } else {
                -1
            }
        },
    );
    check(
        "int z=Math.max(0,x);if(x<1)return z+3;return z-3;",
        -30,
        30,
        |x| if x < 1 { x.max(0) + 3 } else { x.max(0) - 3 },
    );
    check(
        "int z=Math.min(x,5)+1;if(x<5)return z*2;return z*3;",
        -30,
        30,
        |x| if x < 5 { (x + 1) * 2 } else { 18 },
    );
    assert!(dispatch(target(
        "int delay=x*60000; if(x>=0 && x<=35791)return delay;return -1;",
        -500000,
        500000
    ))
    .unwrap_err()
    .contains("E_RANGE"));
}

#[test]
fn exact_domain_endpoint_predicates_never_increment_a_java_maximum() {
    let lo = i32::MIN as i64;
    let hi = i32::MAX as i64;
    check(
        "if(2147483647<=x || x<= -2147483647-1)return 1;return 0;",
        lo,
        hi,
        |x| i64::from(x == lo || x == hi),
    );
    check(
        "if(x!=2147483647 && x!= -2147483647-1)return -1;return 2;",
        lo,
        hi,
        |x| if x == lo || x == hi { 2 } else { -1 },
    );
    let body = format!(
        "if({}x<1{})return 1;return 0;",
        "(".repeat(45),
        ")".repeat(45)
    );
    assert!(dispatch(target(&body, 0, 9))
        .unwrap_err()
        .contains("E_RESOURCE"));
}

fn delegated(call: &str, helpers: &str, lo: i64, hi: i64) -> Value {
    let mut q = target("return 0;", lo, hi);
    q["files"][0]["source"] = json!(format!(
        "class W {{static long trim(int x){{{call}}}{helpers}}}"
    ));
    q
}

#[test]
fn guarded_helpers_lift_control_flow_through_aliases_and_nested_arithmetic() {
    let helpers = r#"
    private static long millis(int n){
        if(n<1 || n>35791) return 0;
        return Math.multiplyExact(n,60000);
    }
    private static long combined(int offset,int x){
        long first=millis(x+offset);
        return first + millis(x-1);
    }"#;
    let mut q = delegated(
        "int offset=x;return 1+combined(offset,x);",
        helpers,
        -500_000,
        500_000,
    );
    let points = [
        -500000, -1, 0, 1, 2, 17895, 17896, 35791, 35792, 35793, 500000,
    ];
    q["semanticTarget"]["points"] = json!(points.map(|x| json!({"x":x})));
    let result = dispatch(q).unwrap();
    let sem = &result["semantics"];
    assert_eq!(sem["expression"]["op"], "if_lt");
    assert_eq!(sem["evolutionCompatible"], true);
    assert_eq!(sem["resolvedCalls"].as_array().unwrap().len(), 3);
    let millis = |n: i64| {
        if (1..=35791).contains(&n) {
            n * 60000
        } else {
            0
        }
    };
    for row in sem["checks"].as_array().unwrap() {
        let x = row["inputs"]["x"].as_i64().unwrap();
        let expected = 1 + millis(x + x) + millis(x - 1);
        assert_eq!(row["actual"], expected);
        assert_eq!(row["sourceInterpreter"], expected);
    }
    let dir = tempfile::tempdir().unwrap();
    let retained = dispatch(
        json!({"operation":"evolution.optimize","workspace":dir.path(),"expectedCurrent":"",
        "expression":sem["expression"],"domain":sem["domain"]}),
    )
    .unwrap();
    for x in points {
        let reply = dispatch(
            json!({"operation":"evolution.invoke","workspace":dir.path(),"inputs":{"x":x}}),
        )
        .unwrap();
        assert_eq!(reply["revision"], retained["current"]);
        assert_eq!(
            reply["receipt"]["result"],
            1 + millis(2 * x) + millis(x - 1)
        );
    }
}

#[test]
fn helper_in_an_outer_predicate_keeps_java_argument_order_and_short_circuit() {
    let helper = "private static long choose(int n,int value){if(n>0)return 5;return value;}";
    let eager = delegated(
        "return choose(x,Math.multiplyExact(x,60000));",
        helper,
        1,
        525600,
    );
    assert!(dispatch(eager).unwrap_err().contains("E_RANGE"));
    let lazy = delegated(
        "if(x>35791 || choose(x,Math.multiplyExact(x,60000))==5)return 2;return 1;",
        helper,
        1,
        525600,
    );
    let result = dispatch(lazy).unwrap();
    for row in result["semantics"]["checks"].as_array().unwrap() {
        assert_eq!(row["actual"], 2);
    }
    let helpers="private static int positive(int n){if(n<=0)return 0;return 1;} private static int rate(int m){if(positive(m)==1)return 2;return 3;}";
    let result = dispatch(delegated(
        "if(rate(x-1)==2)return 5*x;return -1;",
        helpers,
        -30,
        30,
    ))
    .unwrap();
    for row in result["semantics"]["checks"].as_array().unwrap() {
        let x = row["inputs"]["x"].as_i64().unwrap();
        assert_eq!(row["actual"], if x >= 2 { 5 * x } else { -1 });
    }
}

#[test]
fn private_guard_regression_is_replayed_through_the_exact_helper_call() {
    let code = |op: &str| {
        delegated("return millis(x)+10;",&format!("private static long millis(int n){{if(n<=0 || n{op}35791)return 0;return n*60000;}}"),0,525600)
    };
    let mut q = code(">");
    let mut revised = code(">=")["files"][0].clone();
    revised["path"] = json!("after.java");
    let site = revised["source"].as_str().unwrap().find(">=").unwrap();
    q["files"].as_array_mut().unwrap().push(revised);
    q["semanticTarget"]["comparePath"] = json!("after.java");
    let result = dispatch(q).unwrap();
    let w = &result["semantics"]["comparison"]["witness"];
    assert_eq!(w["inputs"]["x"], 35791);
    assert_eq!(w["reference"], 2_147_460_010i64);
    assert_eq!(w["candidate"], 10);
    let events = w["sourceReplay"]["candidate"]["events"].as_array().unwrap();
    assert!(events
        .iter()
        .any(|e| e["event"] == "guard" && e["operatorByte"] == site && e["taken"] == true));
    assert!(events
        .iter()
        .any(|e| e["event"] == "call" && e["method"] == "millis" && e["value"] == 0));
}

#[test]
fn helper_splits_share_one_global_limit_and_cannot_hide_untaken_type_errors() {
    let calls = (1..=20)
        .map(|i| format!("step(x-{i})"))
        .collect::<Vec<_>>()
        .join("+");
    let q = delegated(
        &format!("return {calls};"),
        "private static int step(int n){if(n<=0)return 0;return 1;}",
        0,
        40,
    );
    assert!(dispatch(q).unwrap_err().contains("E_RESOURCE"));
    for def in [
        "private static long helper(int n){if(n<0)return missing(n);return n;}",
        "private static long helper(int n){if(n<0)return helper(n+1);return n;}",
        "private static int helper(int n){if(n<0)return n*1L;return n;}",
    ] {
        assert!(dispatch(delegated("if(x>0)return x;return helper(x);", def, 1, 10)).is_err());
    }
}
