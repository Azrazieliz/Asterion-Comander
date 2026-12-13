use control_intelligence::{dispatch, dispatch_host};
use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;

fn mechanism() -> Value {
    dispatch(json!({"operation":"cognition.development.mechanism.prepare","id":"bounded-scale",
        "program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1",
            "functions":{"scale/positive":{"parameters":["n"],"body":{"op":"integer","operator":"mul","args":[{"op":"var","name":"n"},{"op":"const","value":3}]}},
                "unused":{"parameters":[],"body":{"op":"const","value":999}}},
            "body":{"op":"if","condition":{"op":"compare","operator":"gt","args":[{"op":"input","path":"/x"},{"op":"const","value":0}]},
                "then":{"op":"call","name":"scale/positive","args":[{"op":"input","path":"/x"}]},"else":{"op":"const","value":0}}},
        "contract":{"inputTypes":{"/x":"integer"},"outputType":"integer","semantics":{"unit":"count"}},
        "sourceRoots":["development:scale-source"],
        "dependencies":[{"id":"scale","revision":"original-scale-revision","programDigest":"original-scale-definition","functionName":"scale/positive"},
            {"id":"unused","revision":"unused-revision","programDigest":"unused-definition","functionName":"unused"}]})).unwrap()["mechanism"].clone()
}
fn execute(m:&Value,x:i64,steps:u64)->Value {
    let mut q=json!({"operation":"cognition.development.mechanism.execute","mechanism":m,"input":{"x":x},
        "grant":{"steps":steps,"memoryBytes":134217728,"primitiveWork":100000}});
    for _ in 0..200 {
        let r=dispatch_host(q).unwrap();
        if r["complete"]==true {return r;}
        assert_eq!(r["state"],"suspended","{r}");
        q=json!({"operation":"cognition.development.mechanism.resume","checkpoint":r["checkpoint"],
            "grant":{"steps":steps,"memoryBytes":134217728,"primitiveWork":100000}});
    }
    panic!("bounded developmental execution did not complete")
}
#[test]
fn executed_dependencies_are_distinct_from_declared_and_causal_dependencies(){
    let m=mechanism();let positive=execute(&m,7,128);let negative=execute(&m,-2,128);
    assert_eq!(positive["result"],21);assert_eq!(negative["result"],0);
    assert_eq!(positive["execution"]["reachedFunctions"],json!(["scale/positive"]));
    assert_eq!(negative["execution"]["reachedFunctions"],json!([]));
    assert_eq!(positive["execution"]["dependencies"][0]["reached"],true);
    assert_eq!(positive["execution"]["dependencies"][1]["reached"],false);
    assert_eq!(positive["execution"]["dependencies"][0]["necessity"],"unmeasured");
    assert_eq!(positive["execution"]["dependencies"][0]["causalContribution"],"unmeasured");
    assert_eq!(positive["activationAuthorized"],false);
}
#[test]
fn resumable_trace_preserves_exact_computation_and_source_authority(){
    let m=mechanism();let sliced=execute(&m,11,1);let whole=execute(&m,11,128);
    assert_eq!(sliced["result"],whole["result"]);
    assert_eq!(sliced["execution"],whole["execution"]);
    assert_eq!(sliced["receipt"]["nativeStepsTotal"],whole["receipt"]["nativeStepsTotal"]);
    assert!(dispatch(json!({"operation":"cognition.development.mechanism.resume","checkpoint":sliced["checkpoint"]})).unwrap_err().contains("authenticated host"));
    let mut cp=sliced["checkpoint"].clone();cp["state"]["input"]["x"]=json!(12);
    assert!(dispatch_host(json!({"operation":"cognition.development.mechanism.resume","checkpoint":cp})).unwrap_err().contains("INTEGRITY"));
}
#[test]
fn source_contract_and_dependency_mutations_do_not_reuse_identity(){
    let mut m=mechanism();m["contract"]["semantics"]["unit"]=json!("seconds");
    assert!(dispatch(json!({"operation":"cognition.development.mechanism.execute","mechanism":m,"input":{"x":2}})).unwrap_err().contains("identity"));
    let m=mechanism();
    assert!(dispatch(json!({"operation":"cognition.development.mechanism.execute","mechanism":m,"input":{"x":"two"}})).unwrap_err().contains("E_DOMAIN"));
    let mut bad=m.clone();bad["id"]=json!("invalid-dependency");bad["dependencies"][0]["functionName"]=json!("absent");
    bad["operation"]=json!("cognition.development.mechanism.prepare");
    assert!(dispatch(bad).unwrap_err().contains("no executable body"));
}
#[test]
fn cancellation_and_memory_refusal_keep_recoverable_execution_without_progress(){
    let m=mechanism();
    let q=json!({"operation":"cognition.development.mechanism.execute","mechanism":m,"input":{"x":4},"grant":{"steps":10,"memoryBytes":1}});
    assert!(dispatch(q).unwrap_err().contains("before cloning"));
    let stopped=control_intelligence::cognition::development::execute_cancelable(
        &json!({"operation":"cognition.development.mechanism.execute","mechanism":m,"input":{"x":4}}),&AtomicBool::new(true)).unwrap();
    assert_eq!(stopped["blocker"]["kind"],"interrupted");assert_eq!(stopped["receipt"]["nativeStepsTotal"],0);
    let done=dispatch_host(json!({"operation":"cognition.development.mechanism.resume","checkpoint":stopped["checkpoint"],"grant":{"steps":100,"memoryBytes":134217728}})).unwrap();
    assert_eq!(done["result"],12);assert_eq!(done["outputTypeSatisfied"],true);
}
#[test]
fn unresolved_host_effects_and_false_output_types_are_rejected(){
    let mut q=mechanism();q["operation"]=json!("cognition.development.mechanism.prepare");
    q["program"]["body"]=json!({"op":"native.invoke","target":"host","operation":"write"});
    assert!(dispatch(q.clone()).unwrap_err().contains("E_EFFECT"));
    q["program"]["body"]=json!({"op":"const","value":"different type"});
    assert!(dispatch(q).unwrap_err().contains("E_TYPE"));
}
#[test]
fn trace_return_is_part_of_the_operational_output_contract(){
    let mut request=mechanism();request["operation"]=json!("cognition.development.mechanism.prepare");
    request["program"]["returnTrace"]=json!(true);request["contract"]["outputType"]=json!("object");
    let prepared=dispatch(request).unwrap();let executed=execute(&prepared["mechanism"],3,128);
    assert_eq!(executed["result"],json!({"result":9,"rewrites":[]}));
    assert_eq!(executed["outputTypeSatisfied"],true);
}
