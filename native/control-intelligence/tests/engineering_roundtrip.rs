//! Independent host CPython is a syntax provider and behavioral oracle. It is
//! never a native engineering solver and has no access to candidate authority.
use control_intelligence::cognition::{continuation, engineering};
use serde_json::{json, Value};
use std::{
    io::Write,
    process::{Command, Stdio},
    sync::atomic::AtomicBool,
};
fn parse(source: &str) -> Value {
    parse_syntax(source, false)
}
fn parse_syntax(source: &str, module: bool) -> Value {
    let script = r#"import ast,json,sys
source=sys.stdin.read()
def syntax(v):
 if isinstance(v,ast.AST):
  d={'_type':type(v).__name__,**{k:syntax(x) for k,x in ast.iter_fields(v)}}
  d.update({k:getattr(v,k) for k in ('lineno','col_offset','end_lineno','end_col_offset') if hasattr(v,k)})
  return d
 if isinstance(v,list): return [syntax(x) for x in v]
 if v is Ellipsis: return {'_unsupportedPythonConstant':'ellipsis'}
 return v
tree=ast.parse(source)
print(json.dumps(syntax(tree) if sys.argv[1]=='module' else {n.name:syntax(n) for n in tree.body if isinstance(n,ast.FunctionDef)}))"#;
    let mut process = Command::new("python3")
        .args(["-c", script, if module { "module" } else { "definitions" }])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("host CPython syntax provider");
    process
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let result = process.wait_with_output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    serde_json::from_slice(&result.stdout).unwrap()
}
fn import(source: &str, entry: &str) -> Result<Value, String> {
    engineering::execute_cancelable(
        &json!({"operation":"cognition.engineering.python.import","source":source,"sourcePath":"isolated/source.py","definitions":parse(source),"entry":entry}),
        &AtomicBool::new(false),
    )
}
fn run(program: &Value, input: Value) -> Value {
    let mut checkpoint = continuation::start(program, &input).unwrap();
    loop {
        let result = continuation::resume(
            &checkpoint,
            &json!({"steps":10000,"primitiveWork":10000000,"memoryBytes":256<<20}),
            &AtomicBool::new(false),
        )
        .unwrap();
        if result["state"] == "completed" {
            return result["result"].clone();
        }
        assert_eq!(result["state"], "suspended", "{result}");
        checkpoint = result["checkpoint"].clone();
    }
}
fn roundtrip(source: &str, entry: &str, cases: &[(Value, Value)]) {
    let imported = import(source, entry).unwrap();
    let emitted=engineering::execute_cancelable(&json!({"operation":"cognition.engineering.python.emit","source":source,"binding":imported["binding"],"program":imported["program"]}),&AtomicBool::new(false)).unwrap();
    let reimported = import(emitted["replacementSource"].as_str().unwrap(), entry).unwrap();
    for (input, expected) in cases {
        assert_eq!(
            run(&imported["program"], input.clone()),
            *expected,
            "original input {input}"
        );
        assert_eq!(
            run(&reimported["program"], input.clone()),
            *expected,
            "roundtrip input {input}"
        );
    }
}
#[test]
fn branches_assignments_keyword_capture_and_local_record_updates_roundtrip() {
    let source="def record(**fields):\n    return {\"op\": \"record\", \"fields\": fields}\n\ndef build(value, flag):\n    result = {\"value\": value}\n    if flag:\n        result[\"enabled\"] = True\n    return record(payload=result)\n";
    roundtrip(
        source,
        "build",
        &[
            (
                json!({"value":null,"flag":false}),
                json!({"op":"record","fields":{"payload":{"value":null}}}),
            ),
            (
                json!({"value":[3,7],"flag":1}),
                json!({"op":"record","fields":{"payload":{"value":[3,7],"enabled":true}}}),
            ),
        ],
    );
}
#[test]
fn comprehension_binding_filtering_and_capture_roundtrip() {
    let source="def transform(rows, minimum):\n    result = [{\"key\": key, \"adjusted\": value + minimum} for key, value in rows if value > minimum]\n    return result\n";
    roundtrip(
        source,
        "transform",
        &[
            (
                json!({"rows":[["é",8],["x",1],["λ",5]],"minimum":3}),
                json!([{"key":"é","adjusted":11},{"key":"λ","adjusted":8}]),
            ),
            (json!({"rows":[],"minimum":-1}), json!([])),
        ],
    );
}
#[test]
fn nested_comprehensions_have_distinct_lexical_scopes() {
    let source="def pairs(rows):\n    result = [[left, right] for left in rows for right in rows if left < right]\n    return result\n";
    roundtrip(
        source,
        "pairs",
        &[(json!({"rows":[3,1,2]}), json!([[1, 3], [1, 2], [2, 3]]))],
    );
}
#[test]
fn collection_loop_carries_state_without_capturing_ordinal() {
    let source="def total(values, shift):\n    result = shift\n    for index in values:\n        if index > 0:\n            result = result + index\n    return result\n";
    roundtrip(
        source,
        "total",
        &[
            (json!({"values":[7,-2,4,0],"shift":3}), json!(14)),
            (json!({"values":[],"shift":-5}), json!(-5)),
        ],
    );
}
#[test]
fn short_circuit_preserves_return_values_and_skips_unavailable_branches() {
    let source="def choose_value(flag, data):\n    result = (data[-1] if flag else data) or \"empty\"\n    return result\n";
    roundtrip(
        source,
        "choose_value",
        &[
            (json!({"flag":false,"data":[]}), json!("empty")),
            (json!({"flag":true,"data":[2,9]}), json!(9)),
            (json!({"flag":false,"data":[1]}), json!([1])),
        ],
    );
}
#[test]
fn numeric_value_equality_is_not_confused_with_typed_wp09_equality() {
    let source = "def same(left, right):\n    result = left == right\n    return result\n";
    roundtrip(
        source,
        "same",
        &[
            (
                json!({"left":[true,{"n":1}],"right":[1,{"n":1.0}]}),
                json!(true),
            ),
            (json!({"left":{"k":0},"right":{"k":false}}), json!(true)),
            (json!({"left":[1,2],"right":[1,3]}), json!(false)),
            (json!({"left":"\u{0340}","right":"\u{0300}"}), json!(false)),
            (
                json!({"left":{"\u{0340}":1},"right":{"\u{0300}":1}}),
                json!(false),
            ),
        ],
    );
}
#[test]
fn one_expression_python_truth_and_equality_use_full_language_semantics() {
    roundtrip(
        "def truth(value):\n    return 'yes' if value else 'no'\n",
        "truth",
        &[
            (json!({"value":[]}), json!("no")),
            (json!({"value":[0]}), json!("yes")),
        ],
    );
    roundtrip(
        "def same(left, right):\n    return left == right\n",
        "same",
        &[
            (json!({"left":true,"right":1}), json!(true)),
            (json!({"left":"\u{0340}","right":"\u{0300}"}), json!(false)),
        ],
    );
    roundtrip(
        "def take(value, index):\n    return value[index]\n",
        "take",
        &[
            (json!({"value":"a名é","index":-1}), json!("é")),
            (json!({"value":[3,9],"index":true}), json!(9)),
        ],
    );
}
#[test]
fn omitted_ellipsis_and_explicit_null_remain_distinct_through_roundtrip() {
    let source="def select(value, default=...):\n    result = {'value': value}\n    if default is not ...:\n        result['default'] = default\n    return result\n\ndef use(value):\n    return [select(value), select(value, None), select(value, ...)]\n";
    roundtrip(
        source,
        "use",
        &[(
            json!({"value":7}),
            json!([{"value":7},{"value":7,"default":null},{"value":7}]),
        )],
    );
    let imported = import(source, "select").unwrap();
    let emitted=engineering::execute_cancelable(&json!({"operation":"cognition.engineering.python.emit","source":source,"binding":imported["binding"],"program":imported["program"]}),&AtomicBool::new(false)).unwrap();
    let restored = import(emitted["replacementSource"].as_str().unwrap(), "select").unwrap();
    for (formals, expected) in [
        (json!({"value":1}), json!({"value":1})),
        (
            json!({"value":1,"default":null}),
            json!({"value":1,"default":null}),
        ),
        (
            json!({"value":1,"default":[false,null]}),
            json!({"value":1,"default":[false,null]}),
        ),
    ] {
        for lowered in [&imported, &restored] {
            let bound=engineering::execute_cancelable(&json!({"operation":"cognition.engineering.python.arguments","binding":lowered["binding"],"formals":formals}),&AtomicBool::new(false)).unwrap();
            assert_eq!(run(&lowered["program"], bound["input"].clone()), expected);
        }
    }
    let repeated = engineering::execute_cancelable(
        &json!({"operation":"cognition.engineering.python.arguments","binding":imported["binding"],"arguments":{"positional":[1],"keywords":{"value":2}}}),
        &AtomicBool::new(false),
    );
    assert!(repeated.unwrap_err().contains("repeated"));
}
#[test]
fn local_helper_has_late_lexical_binding_and_qualified_call_boundary() {
    let source="def build(value):\n    shift = 2\n    def adjusted(item):\n        return item + shift\n    shift = 5\n    return adjusted(value)\n";
    roundtrip(source, "build", &[(json!({"value":7}), json!(12))]);
    let escaping="def unsafe(value):\n    def first():\n        return value\n    def second(value):\n        return first()\n    return second(99)\n";
    assert!(import(escaping, "unsafe")
        .unwrap_err()
        .contains("defining lexical frame"));
    let shadowed="def len(value):\n    return 99\n\ndef unsafe(value):\n    result = len(value)\n    len = 2\n    return result\n";
    assert!(import(shadowed, "unsafe").unwrap_err().contains("shadows"));
}
#[test]
fn arbitrary_recursive_owned_functions_roundtrip() {
    let source =
        "def sum_down(n):\n    if n <= 0:\n        return 0\n    return n + sum_down(n - 1)\n";
    roundtrip(
        source,
        "sum_down",
        &[(json!({"n":0}), json!(0)), (json!({"n":17}), json!(153))],
    );
}
#[test]
fn borrowed_or_escaped_mutation_is_rejected_instead_of_copied_silently() {
    for source in ["def unsafe(value):\n    value[\"x\"] = 1\n    return value\n", "def unsafe(value):\n    local = {}\n    escaped = local\n    local[\"x\"] = value\n    return escaped\n"]{assert!(import(source,"unsafe").unwrap_err().contains("unaliased"));}
}
#[test]
fn empty_loop_does_not_invent_an_unbound_name() {
    let source =
        "def unsafe(values):\n    for v in values:\n        result = v\n    return result\n";
    assert!(import(source, "unsafe").unwrap_err().contains("unbound"));
}
#[test]
fn compiler_helper_names_do_not_grant_intrinsic_semantics() {
    let source="def _asterion_native_0_keys(value):\n    return [\"forged\"]\n\ndef use(value):\n    return _asterion_native_0_keys(value)\n";
    let imported = import(source, "use").unwrap();
    assert_eq!(
        run(&imported["program"], json!({"value":{"actual":17}})),
        json!(["forged"])
    );
}
fn repository_request(files: &[(&str, &str, &str)], module: &str, symbol: &str) -> Value {
    json!({"operation":"cognition.engineering.repository.import","snapshot":{"repositoryId":"isolated/source-qualification","revision":"original-fixture-revision","files":files.iter().map(|(path,module,source)|json!({"path":path,"module":module,"source":source,"syntax":parse_syntax(source,true)})).collect::<Vec<_>>()},"entry":{"module":module,"symbol":symbol},"grant":{"memoryBytes":256<<20}})
}
#[test]
fn native_repository_linkage_executes_cross_file_aliases_and_original_constants() {
    let definitions=[("pkg/policy.py","pkg.policy","FACTOR = 3\ndef adjusted(value):\n    result = value * FACTOR\n    return result\n"),
        ("pkg/adapter.py","pkg.adapter","from .policy import adjusted as transform\ndef step(value):\n    return transform(value)\n"),
        ("pkg/entry.py","pkg.entry","import pkg.adapter as support\nfrom missing.unused import absent\ndef total(values):\n    amount = 0\n    for value in values:\n        amount = amount + support.step(value)\n    return amount\n"),
        ("pkg/unrelated.py","pkg.unrelated","raise RuntimeError('unreached module must never execute')\n")];
    let result = engineering::execute_cancelable(
        &repository_request(&definitions, "pkg.entry", "total"),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!(result["semanticallyReachedSourceUnits"], 3);
    assert_eq!(result["providedSourceUnits"], 4);
    assert_eq!(result["ambientModuleCodeExecuted"], false);
    assert_eq!(result["semantics"]["lexicallyClosed"], true);
    assert_eq!(
        run(&result["program"], json!({"values":[4,-2,7]})),
        json!(27)
    );
    assert_eq!(run(&result["program"], json!({"values":[]})), json!(0));
}
#[test]
fn original_asterion_cross_file_constructor_closure_produces_an_executable() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../shared/asterion-files/asterion/owned");
    let resolver = std::fs::read_to_string(root.join("resolver_native.py")).unwrap();
    let construction = std::fs::read_to_string(root.join("construction_native.py")).unwrap();
    let definitions = [
        (
            "asterion/owned/resolver_native.py",
            "asterion.owned.resolver_native",
            resolver.as_str(),
        ),
        (
            "asterion/owned/construction_native.py",
            "asterion.owned.construction_native",
            construction.as_str(),
        ),
    ];
    let host_request=repository_request(&definitions,"asterion.owned.construction_native","flat");
    let host=engineering::execute_cancelable(&host_request,&AtomicBool::new(false)).unwrap();
    let mut native_request=host_request;
    for file in native_request["snapshot"]["files"].as_array_mut().unwrap(){file.as_object_mut().unwrap().remove("syntax");}
    let linked=engineering::execute_cancelable(&native_request,&AtomicBool::new(false)).unwrap();
    assert_eq!(linked["nativeParsedSourceUnits"],2);
    assert_eq!(linked["program"],host["program"]);
    assert_eq!(linked["semanticallyReachedSourceUnits"], 2);
    let expression = run(
        &linked["program"],
        json!({"value":{"op":"input","path":"/rows"}}),
    );
    let constructed = json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":{},"body":expression});
    assert_eq!(
        run(&constructed, json!({"rows":[[1,2],[],["λ"],[null,true]]})),
        json!([1, 2, "λ", null, true])
    );
}
#[test]
fn repository_snapshot_integrity_and_missing_live_dependencies_are_explicit() {
    let files = [(
        "pkg/entry.py",
        "pkg.entry",
        "from .missing import actual\ndef entry(value):\n    return actual(value)\n",
    )];
    assert!(engineering::execute_cancelable(
        &repository_request(&files, "pkg.entry", "entry"),
        &AtomicBool::new(false)
    )
    .unwrap_err()
    .contains("absent from"));
    let mut request = repository_request(&files, "pkg.entry", "entry");
    request["snapshot"]["files"][0]["sha256"] = json!("incorrect-source-digest");
    assert!(
        engineering::execute_cancelable(&request, &AtomicBool::new(false))
            .unwrap_err()
            .starts_with("E_REVISION:")
    );
}
#[test]
fn repository_snapshot_identity_covers_unused_bytes_and_rebinding_is_rejected() {
    let files = [
        ("pkg/main.py", "pkg.main", "def value(x):\n    return x\n"),
        ("pkg/unused.py", "pkg.unused", "TOKEN = 1\n"),
    ];
    let first = engineering::execute_cancelable(
        &repository_request(&files, "pkg.main", "value"),
        &AtomicBool::new(false),
    )
    .unwrap();
    let mut changed = repository_request(&files, "pkg.main", "value");
    changed["snapshot"]["files"][1]["source"] = json!("TOKEN = 2\n");
    changed["snapshot"]["files"][1]["syntax"] = parse_syntax("TOKEN = 2\n", true);
    let second = engineering::execute_cancelable(&changed, &AtomicBool::new(false)).unwrap();
    assert_ne!(first["snapshotDigest"], second["snapshotDigest"]);
    assert_eq!(first["closureDigest"], second["closureDigest"]);
    let shadowed = [(
        "pkg/main.py",
        "pkg.main",
        "VALUE = 1\nVALUE = unknown()\ndef value():\n    return VALUE\n",
    )];
    let result = engineering::execute_cancelable(
        &repository_request(&shadowed, "pkg.main", "value"),
        &AtomicBool::new(false),
    );
    assert!(result.unwrap_err().contains("module binding"));
}
#[test]
fn lexical_continuation_lifting_keeps_live_old_values_and_unused_failures() {
    let source="def preserve(value):\n    prior = {'keep': value}\n    alias = prior\n    prior = {'replacement': value}\n    return [prior, alias]\n";
    roundtrip(
        source,
        "preserve",
        &[(
            json!({"value":[3,{"named":"λ"}]}),
            json!([{"replacement":[3,{"named":"λ"}]},{"keep":[3,{"named":"λ"}]}]),
        )],
    );
    let source = "def checked(value):\n    discarded = value[-1]\n    return 7\n";
    let imported = import(source, "checked").unwrap();
    assert_eq!(run(&imported["program"], json!({"value":[9]})), json!(7));
    let checkpoint = continuation::start(&imported["program"], &json!({"value":[]})).unwrap();
    let result = continuation::resume(
        &checkpoint,
        &json!({"steps":10000,"primitiveWork":100000,"memoryBytes":256<<20}),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!(result["state"], "blocked");
    assert_eq!(result["blocker"]["kind"], "program");
}

#[test]
fn original_source_only_native_parser_and_repository_semantics() {
    let source = "def résultat(valeur, /, *, facteur=3):\n    return valeur * facteur\n";
    let host = import(source, "résultat").unwrap();
    let native = engineering::execute_cancelable(
        &json!({"operation":"cognition.engineering.python.import","source":source,"entry":"résultat"}),
        &AtomicBool::new(false)).unwrap();
    assert_eq!(native["binding"]["sourceAstDerivedFromOriginalBytes"],true);
    assert_eq!(native["binding"]["originalExpression"],host["binding"]["originalExpression"]);
    assert_eq!(native["program"],host["program"]);
    let files = [
        ("pkg/entry.py","pkg.entry","from .support import convert\ndef entry(values):\n    return [convert(v) for v in values]\n"),
        ("pkg/support.py","pkg.support","FACTOR=7\ndef convert(x):\n    return x * FACTOR\n"),
        ("pkg/unreached.py","pkg.unreached","not even valid Python ("),
    ];
    let request=json!({"operation":"cognition.engineering.repository.import","snapshot":{"repositoryId":"isolated/native-parser","revision":"exact-source","files":files.iter().map(|(p,m,s)|json!({"path":p,"module":m,"source":s})).collect::<Vec<_>>()},"entry":{"module":"pkg.entry","symbol":"entry"},"grant":{"memoryBytes":256<<20}});
    let linked=engineering::execute_cancelable(&request,&AtomicBool::new(false)).unwrap();
    assert_eq!(linked["nativeParsedSourceUnits"],2);
    assert_eq!(linked["semanticallyReachedSourceUnits"],2);
    assert_eq!(run(&linked["program"],json!({"values":[2,4,0]})),json!([14,28,0]));
}

#[test]
fn repository_index_resumes_actual_source_and_links_import_candidates(){
    let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shared/asterion-files/asterion/owned");
    let source=|name:&str|std::fs::read_to_string(root.join(name)).unwrap();
    let mut request=json!({"operation":"cognition.engineering.repository.index","snapshot":{"repositoryId":"asterion-files/original","revision":"exact-source-test","files":[
        {"path":"asterion/owned/construction_native.py","module":"asterion.owned.construction_native","source":source("construction_native.py")},
        {"path":"asterion/owned/resolver_native.py","module":"asterion.owned.resolver_native","source":source("resolver_native.py")}
    ]},"grant":{"work":1,"memoryBytes":512<<20}});
    let first=engineering::execute_cancelable(&request,&AtomicBool::new(false)).unwrap();
    assert_eq!(first["progress"]["filesProcessed"],1);
    assert_eq!(first["complete"],false);
    assert!(!first["checkpoint"].to_string().contains("Portable typed-native field/edge projection"));
    let mut changed=request.clone();changed["snapshot"]["files"][1]["source"]=json!("def forged():return 0");
    changed["checkpoint"]=first["checkpoint"].clone();
    assert!(engineering::execute_cancelable(&changed,&AtomicBool::new(false)).unwrap_err().starts_with("E_REVISION"));
    request["checkpoint"]=first["checkpoint"].clone();request["grant"]["work"]=json!(64);
    let result=loop{
        let r=engineering::execute_cancelable(&request,&AtomicBool::new(false)).unwrap();
        if r["complete"]==true{break r;}
        assert!(r["progress"]["workThisGrant"].as_u64().unwrap()>0,"{}",r["blocker"]);
        request["checkpoint"]=r["checkpoint"].clone();
    };
    assert_eq!(result["progress"]["filesProcessed"],2);
    assert_eq!(result["generalRepositoryComprehension"],false);
    assert_eq!(result["ambientCodeExecuted"],false);
    assert!(result["links"].as_array().unwrap().iter().any(|r|r["kind"]=="import"&&r["target"]==".resolver_native.const"&&r["candidateSourcePaths"]==json!(["asterion/owned/resolver_native.py"])));
}
#[test]
fn repository_index_recovers_exact_java_namespaces_and_distinguishes_overloads_without_dispatch_claims(){
    let files=json!([
        {"path":"app/Main.java","source":"package app;\nimport actual.pkg.\n Service;\nimport static actual.pkg.Service.resolve;\nclass Main { int run(){ return Service.resolve(2)+resolve(3)+other.pkg.Service.resolve(4); } }"},
        {"path":"source/One.java","source":"package actual.pkg; class Service { static int resolve(int n){return n;} static long resolve(long n){return n;} }"},
        {"path":"source/Two.java","source":"package other.pkg; class Service { static int resolve(int n){return n;} }"}
    ]);
    let mut request=json!({"operation":"cognition.engineering.repository.index","snapshot":{"repositoryId":"owner/java-namespace","revision":"original","files":files},"grant":{"work":1,"memoryBytes":256<<20}});
    let cancel=AtomicBool::new(false);
    let first=engineering::execute_cancelable(&request,&cancel).unwrap();
    let mut legacy=first["checkpoint"]["state"].clone();legacy.as_object_mut().unwrap().remove("structuralProfile");legacy.as_object_mut().unwrap().remove("priorLegacyWork");
    legacy["units"][0]["file"].as_object_mut().unwrap().remove("javaNamespace");
    let legacy_digest=asterion_store::operative::digest("control.engineering.repository-index-checkpoint",&legacy).unwrap();
    request["checkpoint"]=json!({"state":legacy,"digest":legacy_digest});
    let migrated=engineering::execute_cancelable(&request,&cancel).unwrap();assert_eq!(migrated["progress"]["priorLegacyIndexWorkDiscarded"],1);
    request["checkpoint"]=migrated["checkpoint"].clone();
    let result=loop{let r=engineering::execute_cancelable(&request,&cancel).unwrap();if r["complete"]==true{break r;}
        assert_eq!(r["progress"]["workThisGrant"],1);request["checkpoint"]=r["checkpoint"].clone();};
    let links=result["links"].as_array().unwrap();
    for target in ["actual.pkg.Service","actual.pkg.Service.resolve"]{let r=links.iter().find(|r|r["kind"]=="import"&&r["target"]==target).unwrap();
        assert_eq!(r["candidateSourcePaths"],json!(["source/One.java"]));assert_eq!(r["runtimeBindingEstablished"],false);}
    let r=links.iter().find(|r|r["kind"]=="call-site"&&r["target"]=="resolve"&&r["qualifier"]=="Service").unwrap();
    assert_eq!(r["candidateSymbols"].as_array().unwrap().len(),3);
    let scoped=r["javaLexicalScope"]["candidateSymbols"].as_array().unwrap();assert_eq!(scoped.len(),2);
    assert_ne!(scoped[0]["symbol"],scoped[1]["symbol"]);assert!(scoped.iter().all(|row|row["path"]=="source/One.java"));
    let static_call=links.iter().find(|r|r["kind"]=="call-site"&&r["target"]=="resolve"&&r["qualifier"].is_null()).unwrap();assert_eq!(static_call["javaLexicalScope"]["candidateSymbols"].as_array().unwrap().len(),2);
    let qualified=links.iter().find(|r|r["kind"]=="call-site"&&r["qualifier"]=="other.pkg.Service").unwrap();assert_eq!(qualified["javaLexicalScope"]["candidateSymbols"][0]["path"],"source/Two.java");
    assert_eq!(r["javaLexicalScope"]["runtimeBindingEstablished"],false);assert_eq!(result["generalRepositoryComprehension"],false);
    // Real original Android source: the repository index resolves the
    // declared package rather than guessing ownership from the file path.
    let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../android/app/src/main/java/com/asterion/control");
    let sources=["ControlCognitivePresentation.java","AssistantResearchPlan.java"].map(|name|json!({"path":name,"language":"java","source":std::fs::read_to_string(root.join(name)).unwrap()}));
    let actual=control_intelligence::dispatch(json!({"operation":"reasoning.analyze_source","files":sources,"memory_bytes":256<<20})).unwrap();
    assert!(actual["calls"].as_array().unwrap().iter().any(|r|r["qualifier"]=="AssistantResearchPlan"&&r["target"]=="query"&&r["javaLexicalScope"]["candidateSymbols"].as_array().is_some_and(|rows|rows.iter().any(|v|v["path"]=="AssistantResearchPlan.java"))));
}

#[test]
fn exact_java_value_source_links_across_owned_modules_and_executes_native_control_flow(){
    let source=json!({"repositoryId":"owner/native-java-values","revision":"original","files":[
        {"path":"app/Main.java","source":"package app; class Main { static String tag(boolean ready, String name){ final String intro=Labels.prefix(ready); if(name.isEmpty()) return intro.concat(\"unknown\"); return intro+name; } static boolean same(String a,String b){return a==b;} }"},
        {"path":"app/Labels.java","source":"package app; class Labels { static String prefix(boolean ready){return ready?\"active:\":\"paused:\";} }"},
        {"path":"other/Labels.java","source":"package other; class Labels { static String prefix(boolean ready){return \"wrong:\";} }"}
    ]});
    let entry=json!({"language":"java","path":"app/Main.java","type":"app.Main","symbol":"tag","parameterTypes":["boolean","String"]});
    let cancel=AtomicBool::new(false);
    let linked=engineering::execute_cancelable(&json!({"operation":"cognition.engineering.repository.import","snapshot":source,"entry":entry}),&cancel).unwrap();
    assert_eq!(linked["sourceClosure"].as_array().unwrap().len(),2);assert_eq!(linked["runtimeEquivalenceEstablished"],false);
    let resume=|mut q:Value|{loop{let r=engineering::execute_cancelable(&q,&cancel).unwrap();if r["complete"]==true{break r;}
        q["checkpoint"]=r["checkpoint"].clone();}};
    for (input,expected)in[(json!({"ready":true,"name":"Nexus"}),"active:Nexus"),(json!({"ready":false,"name":""}),"paused:unknown")]{
        let r=resume(json!({"operation":"cognition.engineering.repository.execute_workflow","snapshot":source,"entry":entry,"input":input,"grant":{"steps":1,"memoryBytes":256<<20}}));
        assert_eq!(r["state"],"repository-computed","{}",r["blocker"]);assert_eq!(r["result"],expected);assert_eq!(r["ambientCodeExecuted"],false);assert_eq!(r["javaInputProjection"]["validated"],true);
    }
    let invalid=resume(json!({"operation":"cognition.engineering.repository.execute_workflow","snapshot":source,"entry":entry,"input":{"ready":true,"name":null}}));
    assert_eq!(invalid["blocker"]["kind"],"original-input-projection");assert_eq!(invalid["sourceExecutionObserved"],false);
    let bad=json!({"language":"java","path":"app/Main.java","type":"app.Main","symbol":"same","parameterTypes":["String","String"]});
    assert!(engineering::execute_cancelable(&json!({"operation":"cognition.engineering.repository.import","snapshot":source,"entry":bad}),&cancel).is_err());
}
#[test]
fn native_java_value_candidate_reconstructs_original_body_and_relinks_caller_retention(){
    let source=json!({"repositoryId":"owner/native-java-revision","revision":"original","files":[
        {"path":"app/Main.java","source":"package app; class Main { static String tag(boolean ready, String name){ final String intro=Labels.prefix(ready); if(name.isEmpty()) return intro.concat(\"unknown\"); return intro+name; } static String show(boolean ready,String name){return tag(ready,name);} }"},
        {"path":"app/Labels.java","source":"package app; class Labels { static String prefix(boolean ready){return ready?\"active:\":\"paused:\";} }"}
    ]});
    let entry=json!({"language":"java","path":"app/Main.java","type":"app.Main","symbol":"tag","parameterTypes":["boolean","String"]});
    let mut caller=entry.clone();caller["symbol"]=json!("show");let cancel=AtomicBool::new(false);
    let before=engineering::execute_cancelable(&json!({"operation":"cognition.engineering.repository.import","snapshot":source,"entry":entry}),&cancel).unwrap();
    let mut program=before["program"].clone();
    fn edit(v:&mut Value){if v["op"]=="const"&&v["value"]=="unknown"{v["value"]=json!("unnamed");return;}match v{Value::Array(a)=>a.iter_mut().for_each(edit),Value::Object(o)=>o.values_mut().for_each(edit),_=>{}}}
    edit(&mut program);let digest=asterion_store::operative::digest("control.engineering.source",&program).unwrap();
    let candidate=json!({"program":program,"programDigest":digest,"trainingRoots":["fit/source"],"sourceProposal":{"beforeDigest":before["programDigest"],"afterDigest":digest,"replacementProgram":program,"nativeAuthoredReplacement":true}});
    let checks=json!([{"entry":entry,"cases":[{"id":"target-new","sourceRoot":"held/new","partition":"evaluation","input":{"ready":false,"name":""},"output":"paused:unnamed"}]},
        {"entry":caller,"cases":[{"id":"retain","sourceRoot":"held/retention","partition":"retention","input":{"ready":true,"name":"Nexus"},"output":"active:Nexus"}]}]);
    let proposal=engineering::execute_cancelable(&json!({"operation":"cognition.engineering.repository.propose_repair","snapshot":source,"entry":entry,"snapshotDigest":before["snapshotDigest"],"candidate":candidate,"checks":checks}),&cancel).unwrap();
    let replacement=proposal["patch"]["replacementSource"].as_str().unwrap();assert!(replacement.contains("unnamed"));assert!(replacement.contains("app.Labels.prefix"));assert!(replacement.contains("static String show(boolean ready,String name){return tag(ready,name);}"));
    assert_eq!(proposal["originalSnapshotModified"],false);assert_eq!(proposal["publicationAuthorized"],false);
    for job in proposal["assessmentJobs"].as_array().unwrap(){let mut cp=job["relinkedBehavior"].clone();loop{
        let r=engineering::resume_evaluation(&cp,&json!({"work":1000,"steps":1000,"memoryBytes":256<<20}),&cancel).unwrap();if r["complete"]==true{assert_eq!(r["passed"],true);break;}cp=r["checkpoint"].clone();
    }}
}

#[test]
fn native_java_original_junit_contracts_drive_repository_maintenance_without_running_the_tests(){
    let source=json!({"repositoryId":"owner/java-contracts","revision":"original","files":[
        {"path":"app/Label.java","source":"package app; class Label { static String label(boolean on){return on?\"active\":\"paused\";} }"},
        {"path":"test/Fit.java","source":"package app; import org.junit.Test; import static org.junit.Assert.assertEquals; class Fit { @Test public void actual(){ final boolean yes=true; assertEquals(\"active\",Label.label(yes)); } }"},
        {"path":"test/Held.java","source":"package app; import org.junit.jupiter.api.Test; import static org.junit.jupiter.api.Assertions.assertEquals; class Held { @Test void actual(){assertEquals(\"paused\",app.Label.label(false));} }"},
        {"path":"other/Decoy.java","source":"package other; import org.junit.Test; import static org.junit.Assert.assertEquals; class Decoy { @Test public void actual(){assertEquals(\"wrong\",Label.label(true));} }"}
    ]});
    let entry=json!({"language":"java","path":"app/Label.java","type":"app.Label","symbol":"label","parameterTypes":["boolean"]});let cancel=AtomicBool::new(false);
    let drive=|mut request:Value|{for _ in 0..200{let r=engineering::execute_cancelable(&request,&cancel).unwrap();if r["complete"]==true{return r;}request["checkpoint"]=r["checkpoint"].clone();}panic!("finite original Java contract fixture did not settle")};
    let recovered=drive(json!({"operation":"cognition.engineering.repository.contracts","snapshot":source,"entry":entry,"grant":{"work":64,"steps":64,"memoryBytes":256<<20}}));
    let cases=recovered["contracts"].as_array().unwrap();assert_eq!(cases.len(),2,"{}",recovered);assert!(cases.iter().all(|c|c["observedPass"]==false&&c["runtimeBindingEstablished"]==false));
    assert_ne!(cases[0]["sourceRoot"],cases[1]["sourceRoot"]);
    let maintained=drive(json!({"operation":"cognition.engineering.repository.maintain","snapshot":source,"entries":[entry],"referenceEntries":[],"grant":{"work":1000,"steps":1000,"memoryBytes":256<<20}}));
    assert_eq!(maintained["entries"][0]["state"],"original-contracts-assessed","{}",maintained["entries"][0]["detail"]);
    let original=&maintained["entries"][0];
    assert_eq!(original["fitAssessment"]["repairGrammarAcquired"],false);
    assert_eq!(original["fitAssessment"]["heldEvaluationOpened"],false);
    assert!(original["originalFitObservations"].as_array().unwrap().iter().all(|r|r["passed"]==true&&r["sourceExecutionObserved"]==true&&r["partition"]=="fit"));
    assert_eq!(original["detail"]["assessment"]["passed"],true);
    assert_eq!(maintained["publicationAuthorized"],false);assert_eq!(maintained["assessedRevisionProposals"],0);
}

#[test]
fn native_java_maintenance_acquires_an_original_mechanism_and_repairs_from_disjoint_source_contracts(){
    let source=json!({"repositoryId":"owner/java-maintenance-repair","revision":"original","files":[
        {"path":"app/Label.java","source":"package app; class Label { static String label(boolean on,String name){return on?\"active:\"+name:\"wrong:\"+name;} }"},
        {"path":"app/Reference.java","source":"package app; class Reference { static String label(boolean on,String name){return on?\"active:\"+name:\"paused:\"+name;} }"},
        {"path":"test/Fit.java","source":"package app; import org.junit.Test; import static org.junit.Assert.assertEquals; class Fit { @Test public void actual(){assertEquals(\"active:a\",Label.label(true,\"a\")); assertEquals(\"paused:b\",Label.label(false,\"b\"));} }"},
        {"path":"test/Held.java","source":"package app; import org.junit.Test; import static org.junit.Assert.assertEquals; class Held { @Test public void actual(){assertEquals(\"paused:c\",Label.label(false,\"c\")); assertEquals(\"active:d\",Label.label(true,\"d\"));} }"}
    ]});
    let entry=json!({"language":"java","path":"app/Label.java","type":"app.Label","symbol":"label","parameterTypes":["boolean","String"]});
    let reference=json!({"language":"java","path":"app/Reference.java","type":"app.Reference","symbol":"label","parameterTypes":["boolean","String"]});
    let cancel=AtomicBool::new(false);let mut q=json!({"operation":"cognition.engineering.repository.maintain","snapshot":source,"entries":[entry],"referenceEntries":[reference],"grant":{"work":2000,"steps":2000,"memoryBytes":256<<20}});
    let result=loop{let r=engineering::execute_cancelable(&q,&cancel).unwrap();if r["complete"]==true{break r;}
        q["checkpoint"]=r["checkpoint"].clone();};
    let row=&result["entries"][0];assert_eq!(row["state"],"revision-proposed-and-assessed","{}",row["detail"]);
    assert!(row["originalFitObservations"].as_array().unwrap().iter().any(|r|r["passed"]==false&&r["sourceExecutionObserved"]==true&&r["partition"]=="fit"));
    assert_eq!(row["detail"]["detail"]["declaredCasesPassed"],true);assert_eq!(result["publicationAuthorized"],false);
    assert!(row["detail"]["proposal"]["patch"]["replacementSource"].as_str().unwrap().contains("paused:"));
}
