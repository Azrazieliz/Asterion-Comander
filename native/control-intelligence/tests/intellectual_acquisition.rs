use control_intelligence::{dispatch,dispatch_host};
use serde_json::{json,Value};
fn source(id:&str,body:Value)->Value{
    json!({"sourceRoot":id,"inputTypes":{"/x":"integer","/y":"integer"},"program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":body}})
}
fn observed(id:&str,x:i64,y:i64,output:i64,partition:&str)->Value{
    json!({"id":id,"sourceRoot":format!("observed:{id}"),"input":{"x":x,"y":y},"output":output,"partition":partition})
}
fn finish(mut q:Value)->Value{
    for _ in 0..10000{
        let r=dispatch_host(q.clone()).unwrap();
        if r["state"]!="suspended"{return r;}
        assert!(r["blocker"]["kind"]!="memory","{r}");
        q=json!({"operation":"cognition.acquire.resume","checkpoint":r["checkpoint"],"grant":{"steps":31,"memoryBytes":134217728}});
    }
    panic!("finite regression watchdog");
}
#[test]
fn gap_original_source_extension_independent_execution_and_reuse_are_connected(){
    let initial=finish(json!({"operation":"cognition.acquire.start","objectiveId":"learn-original-input-relationship",
        "corpus":[source("original:x",json!({"op":"input","path":"/x"})),source("original:y",json!({"op":"input","path":"/y"}))],
        "observations":[observed("a",2,3,5,"fit"),observed("b",4,7,11,"fit")],"resultType":"integer"}));
    assert_eq!(initial["phase"],"needs-evidence");assert_eq!(initial["gap"]["kind"],"operational-construction-gap");
    let added=dispatch_host(json!({"operation":"cognition.acquire.sources","checkpoint":initial["checkpoint"],
        "corpus":[source("original:add",json!({"op":"integer","operator":"add","args":[{"op":"input","path":"/x"},{"op":"input","path":"/y"}]}))]})).unwrap();
    let candidate=finish(json!({"operation":"cognition.acquire.resume","checkpoint":added["checkpoint"]}));
    assert_eq!(candidate["phase"],"awaiting-assessment","{candidate}");assert!(candidate["candidate"]["program"].is_object());
    let assessed=finish(json!({"operation":"cognition.acquire.assess","checkpoint":candidate["checkpoint"],
        "cases":[observed("independent1",-11,4,-7,"evaluation"),observed("independent2",37,9,46,"evaluation")]}));
    assert_eq!(assessed["phase"],"assessed");assert_eq!(assessed["assessment"]["passed"],true);
    assert_eq!(assessed["objectiveComplete"],false);assert_eq!(assessed["activationAuthorized"],false);
    let reused=dispatch_host(json!({"operation":"cognition.acquire.reuse","checkpoint":assessed["checkpoint"],"grant":{"steps":10000}})).unwrap();
    assert_eq!(reused["state"],"acquired");
    assert!(reused["grammar"]["productions"].as_array().unwrap().iter().any(|p|p["template"]==candidate["candidate"]["program"]["body"]));
    let roots=reused["grammar"]["productions"].as_array().unwrap().iter().flat_map(|p|p["sourceRoots"].as_array().unwrap()).collect::<Vec<_>>();
    assert!(roots.iter().any(|v|**v=="observed:independent1"));
    let removed=dispatch_host(json!({"operation":"cognition.acquire.retract","checkpoint":assessed["checkpoint"],"removeSources":["original:add"]})).unwrap();
    assert!(removed["checkpoint"].is_null());assert_eq!(removed["dependentCompetenceRetained"],false);
    assert!(dispatch_host(json!({"operation":"cognition.acquire.observe","checkpoint":assessed["checkpoint"],"observations":[observed("independent1",-11,4,-7,"fit")]})).is_err());
    assert!(dispatch(json!({"operation":"cognition.acquire.resume","checkpoint":assessed["checkpoint"]})).is_err());
}
#[test]
fn native_constructed_models_enter_existing_scientific_evidence_runtime(){
    let candidate=finish(json!({"operation":"cognition.acquire.start","corpus":[source("original:product",json!({"op":"integer","operator":"mul","args":[{"op":"input","path":"/x"},{"op":"input","path":"/y"}]}))],
        "observations":[observed("a",2,3,6,"fit"),observed("b",5,4,20,"fit")],"resultType":"integer"}));
    let science=dispatch_host(json!({"operation":"cognition.acquire.scientific_models","checkpoint":candidate["checkpoint"],
        "measurements":[{"id":"instrument-reading","sourceRoot":"independent-instrument","input":{"x":7,"y":9},"value":63.01,"standardDeviation":0.05,"kind":"observation"}]})).unwrap();
    let mut cp=science["checkpoint"].clone();
    for _ in 0..100{
        let r=dispatch_host(json!({"operation":"cognition.science.resume","checkpoint":cp})).unwrap();
        if r["computationComplete"]==true{
            assert_eq!(r["assessment"]["measurementsProcessed"],1);assert_eq!(r["assessment"]["causalClaim"],false);return;
        }
        cp=r["checkpoint"].clone();
    }
    panic!("finite scientific regression did not complete");
}
#[test]
fn constructed_competing_models_propose_experiment_then_new_evidence_changes_competence(){
    let corpus:Vec<_>=["add","mul"].iter().map(|op|source(&format!("original:{op}"),json!({"op":"integer","operator":op,
        "args":[{"op":"input","path":"/x"},{"op":"input","path":"/y"}]}))).collect();
    let first=finish(json!({"operation":"cognition.acquire.start","corpus":corpus,
        "observations":[observed("same-inputs",2,2,4,"fit")],"resultType":"integer"}));
    assert_eq!(first["phase"],"awaiting-assessment");
    let second=finish(json!({"operation":"cognition.acquire.alternative","checkpoint":first["checkpoint"]}));
    assert_eq!(second["phase"],"awaiting-assessment");
    assert_ne!(first["candidate"]["programDigest"],second["candidate"]["programDigest"]);
    let experiment=finish(json!({"operation":"cognition.acquire.experiment","checkpoint":second["checkpoint"],"probeInputs":[{"x":4,"y":3}]}));
    assert_eq!(experiment["phase"],"awaiting-observation");
    assert_eq!(experiment["assessment"]["observationsAcquired"],false);assert_eq!(experiment["assessment"]["actionAuthorized"],false);
    assert_eq!(experiment["assessment"]["experiment"]["distinctOutcomes"],2);
    let observations_before=experiment["checkpoint"]["state"]["observations"].as_array().unwrap().len();
    assert_eq!(observations_before,1,"Predictions must not enter the observation inventory");
    let revised=dispatch_host(json!({"operation":"cognition.acquire.observe","checkpoint":experiment["checkpoint"],
        "observations":[observed("actual-experiment",4,3,7,"fit")]})).unwrap();
    let candidate=finish(json!({"operation":"cognition.acquire.resume","checkpoint":revised["checkpoint"]}));
    assert_eq!(candidate["phase"],"awaiting-assessment");
    assert_ne!(candidate["candidate"]["programDigest"],first["candidate"]["programDigest"]);
    assert_ne!(candidate["candidate"]["programDigest"],second["candidate"]["programDigest"]);
    let history=candidate["investigationHistory"].as_array().unwrap();
    assert_eq!(history.len(),2);assert_eq!(history[0]["observed"],false);assert_eq!(history[1]["observations"][0]["output"],7);
    let assessed=finish(json!({"operation":"cognition.acquire.assess","checkpoint":candidate["checkpoint"],
        "cases":[observed("new1",-7,6,-1,"evaluation"),observed("new2",12,16,28,"evaluation"),observed("new3",0,5,5,"evaluation")]}));
    assert_eq!(assessed["assessment"]["passed"],true,"{assessed}");
    assert_eq!(assessed["investigationHistory"],candidate["investigationHistory"]);
}
