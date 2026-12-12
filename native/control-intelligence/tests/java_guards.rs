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

fn crossed_cell(reverse: bool) -> Value {
    let source = "class Q {
 static long pulse(int x,int y) {
  long nearX=Math.max(0L,x-136L)-2*Math.max(0L,x-137L)+Math.max(0L,x-138L);
  long nearY=Math.max(0L,y-41L)-2*Math.max(0L,y-42L)+Math.max(0L,y-43L);
  return nearX*nearY;
 }
}";
    let reversed = source.replace("nearX*nearY", "nearY*nearX");
    let (a, b) = if reverse {
        (reversed.as_str(), source)
    } else {
        (source, reversed.as_str())
    };
    json!({"operation":"reasoning.analyze_source","files":[
        {"path":"A.java","language":"java","source":a},
        {"path":"B.java","language":"java","source":b}],
        "semanticTarget":{"path":"A.java","comparePath":"B.java","method":"pulse","challengeCount":1,
            "domain":{"x":[0,1_000_000],"y":[0,1_000_000]}}})
}

#[test]
fn guarded_cell_at_a_single_integer_pair_is_actually_executed_in_both_source_orders() {
    let mut previous = Value::Null;
    for reverse in [false, true] {
        let reply = dispatch(crossed_cell(reverse)).unwrap();
        let sem = &reply["semantics"];
        let pair = &sem["comparison"];
        assert_eq!(pair["status"], "equivalent");
        assert_eq!(pair["regions"].as_array().unwrap().len(), 16);
        let rows = sem["checks"].as_array().unwrap();
        assert!(
            rows.iter().any(|r| r["inputs"] == json!({"x":137,"y":42})
                && r["actual"] == 1
                && r["sourceInterpreter"] == 1
                && r["verified"] == true),
            "correct symbolic identity left the only nonzero cell unexecuted"
        );
        let cells = rows
            .iter()
            .filter(|r| r.get("guardCell").is_some())
            .collect::<Vec<_>>();
        assert_eq!(cells.len(), 16);
        for region in pair["regions"].as_array().unwrap() {
            let r = cells
                .iter()
                .find(|r| r["guardCell"] == region["domain"])
                .unwrap();
            let x = r["inputs"]["x"].as_i64().unwrap();
            let y = r["inputs"]["y"].as_i64().unwrap();
            assert_eq!(r["guardCell"]["x"][0], x);
            assert_eq!(r["guardCell"]["y"][0], y);
            assert_eq!(r["actual"], i64::from(x == 137 && y == 42));
            assert_eq!(r["sourceInterpreter"], r["actual"]);
        }
        let cov = &sem["guardCoverage"];
        assert_eq!(cov["checkedCells"], 16);
        assert_eq!(cov["boundaryRequests"], 30);
        assert_eq!(cov["inputOrder"], json!(["x", "y"]));
        // Independent signed i64 digest: per axis (lo,hi,anchor), then output.
        assert_eq!(
            cov["rowsSha256"],
            "e00d54936b32b92627da52b75fa7af8a8d7e8d29b0497ae2d39d22d263de84e1"
        );
        assert_eq!(cov["domainExhausted"], false);
        for side in ["reference", "candidate"] {
            assert_eq!(pair[side]["guardCoverage"], *cov);
        }
        if !previous.is_null() {
            assert_eq!(previous, *cov);
        }
        previous = cov.clone();
        assert_eq!(sem["activationPerformed"], false);
        assert_eq!(sem["javaExecuted"], false);
    }
}

#[test]
fn guarded_cell_labels_survive_dedup_without_splitting_an_unreachable_branch() {
    let source = "class Q {static long amount(int x,int y) {
        if(x<0)return 7;
        return (Math.max(0L,y-11L)*6L-Math.max(0L,y-12L)*6L)/3L;}}";
    let reply = dispatch(json!({"operation":"reasoning.analyze_source",
        "files":[{"path":"A.java","language":"java","source":source}],
        "semanticTarget":{"path":"A.java","method":"amount","challengeCount":1,
        "domain":{"x":[-1000,1000],"y":[0,100]},"points":[{"x":0,"y":12},{"x":0,"y":12}]}}))
    .unwrap();
    let sem = &reply["semantics"];
    let rows = sem["checks"].as_array().unwrap();
    let repeated = rows
        .iter()
        .filter(|r| r["inputs"] == json!({"x":0,"y":12}))
        .collect::<Vec<_>>();
    assert_eq!(repeated.len(), 1);
    assert_eq!(repeated[0]["guardCell"], json!({"x":[0,1000],"y":[12,12]}));
    assert_eq!(repeated[0]["sourceInterpreter"], 2);
    assert_eq!(sem["guardCoverage"]["checkedCells"], 4);
    let negative = rows
        .iter()
        .find(|r| r["guardCell"]["x"] == json!([-1000, -1]))
        .unwrap();
    assert_eq!(negative["guardCell"]["y"], json!([0, 100]));
    assert_eq!(negative["inputs"], json!({"x":-1,"y":0}));
    assert_eq!(negative["actual"], 7);
    for y in [11, 12, 13] {
        assert!(rows.iter().any(|r| r["inputs"] == json!({"x":0,"y":y})));
    }
}

#[test]
fn guarded_cell_cartesian_expansion_is_admitted_before_runtime_and_never_partially_certified() {
    // Eight orthogonal cuts turn a small expression into 256 cells.
    let mut q = target("return 0;", 0, 2);
    q["files"][0]["source"]=json!("class Q {static long trim(int a,int b,int c,int d,int e,int f,int g,int h){
        return Math.max(0,a-1)+Math.max(0,b-1)+Math.max(0,c-1)+Math.max(0,d-1)+Math.max(0,e-1)+Math.max(0,f-1)+Math.max(0,g-1)+Math.max(0,h-1);}}");
    q["semanticTarget"]["domain"] =
        json!({"a":[0,2],"b":[0,2],"c":[0,2],"d":[0,2],"e":[0,2],"f":[0,2],"g":[0,2],"h":[0,2]});
    q["memory_bytes"] = json!(18 << 20);
    assert!(matches!(dispatch(q),Err(e) if e.starts_with("E_RESOURCE") && e.contains("guard")));
    let mut q = crossed_cell(false);
    q["maximumWork"] = json!(700);
    assert!(dispatch(q).unwrap_err().starts_with("E_RESOURCE"));
}

#[test]
fn guarded_cell_free_methods_do_not_claim_branch_exercise() {
    let reply = dispatch(target("return 3*x;", -500, 500)).unwrap();
    let sem = &reply["semantics"];
    assert!(sem.get("guardCoverage").is_none());
    assert!(sem["checks"]
        .as_array()
        .unwrap()
        .iter()
        .all(|r| r.get("guardCell").is_none()));
}
