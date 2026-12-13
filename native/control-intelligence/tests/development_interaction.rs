//! Actual matched producer/consumer executions on developmental evidence.
use control_intelligence::{cognition,dispatch,dispatch_host};
use serde_json::{json,Value};
use std::sync::atomic::AtomicBool;

fn program(body:Value)->Value{json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":body})}
fn mechanism(id:&str,p:Value,input:Value)->Value{
    dispatch(json!({"operation":"cognition.development.mechanism.prepare","id":id,"program":p,
        "contract":{"inputTypes":input,"outputType":"integer"},"sourceRoots":[format!("development:interaction-source/{id}")],"dependencies":[]})).unwrap()["mechanism"].clone()
}
fn input(path:&str)->Value{json!({"op":"input","path":path})}
fn integer(op:&str,a:Value,b:Value)->Value{json!({"op":"integer","operator":op,"args":[a,b]})}
fn request()->Value{
    let old=mechanism("old-producer",program(input("/x")),json!({"/x":"integer"}));
    let new=mechanism("square",program(integer("mul",input("/x"),input("/x"))),json!({"/x":"integer"}));
    let before=mechanism("old-consumer",program(integer("add",input("/mechanism"),input("/y"))),json!({"/mechanism":"integer","/y":"integer"}));
    let after=mechanism("scaled-consumer",program(integer("add",integer("mul",json!({"op":"const","value":2}),input("/mechanism")),input("/y"))),
        json!({"/mechanism":"integer","/y":"integer"}));
    json!({"operation":"cognition.development.interaction.compare","baseline":"old-producer","mechanisms":[old,new],
        "baselineConsumer":"old-consumer","consumers":[before,after],"inputSlot":"/mechanism",
        "cases":[{"id":"retain","sourceRoot":"development:interaction-retain","partition":"retention","input":{"x":0,"y":7},"output":7},
            {"id":"novel","sourceRoot":"development:interaction-novel","partition":"evaluation","input":{"x":3,"y":1},"output":19}],
        "qualityContract":{"schema":"asterion.control.quality-contract/1","capability":"composed-square-response",
            "criteria":[{"id":"answer","kind":"exact","actualPointer":"","expectedPointer":"","hard":true},
                {"id":"numeric","kind":"numeric","actualPointer":"","expectedPointer":"","absoluteTolerance":0,"hard":true}]},
        "executionGrant":{"memoryBytes":67108864,"executionSteps":64,"primitiveWork":1000000}})
}
fn finish(mut q:Value,steps:u64)->Value{
    q["grant"]=json!({"steps":steps,"memoryBytes":268435456,"candidateTurns":64});
    for _ in 0..500{
        let granted=q["grant"]["steps"].as_u64().unwrap();let r=dispatch_host(q).unwrap();
        assert!(r["receipt"]["totalWorkThisGrant"].as_u64().unwrap()<=granted);
        if r["complete"]==true{return r;}
        assert_eq!(r["state"],"suspended","{r}");
        assert!(!matches!(r["blocker"]["kind"].as_str(),Some("memory"|"frozen-comparison-memory")),"{}",r["blocker"]);
        let next=steps.max(r["blocker"]["requestedSteps"].as_u64().unwrap_or(steps));
        q=json!({"operation":"cognition.development.interaction.resume","checkpoint":r["checkpoint"],
            "grant":{"steps":next,"memoryBytes":268435456,"candidateTurns":64}});
    }panic!("bounded developmental factorial watchdog");
}

#[test]
fn every_actual_pair_runs_and_joint_only_gain_is_not_attributed_to_producer_alone(){
    let r=finish(request(),1_000_000);
    assert_eq!(r["summary"]["cellsRequired"],4);assert_eq!(r["summary"]["cellsObserved"],4);
    let pair=&r["summary"]["combinations"][0];
    assert_eq!(pair["producerBenefitWithUnchangedConsumer"],false);
    assert_eq!(pair["observedBenefitOnlyInJointPair"],true,"{pair}");
    assert_eq!(pair["jointFromRetainedPair"]["retentionPassed"],true);
    assert_eq!(pair["causalNecessityEstablished"],false);
    let observed=&pair["observations"][1];
    assert_eq!(observed["actualOutputs"],json!({"retained":4,"producerOnly":10,"consumerOnly":7,"joint":19}));
    assert_eq!(observed["dimensions"][0]["outputEffects"]["producer"]["numerator"],"6");
    assert_eq!(observed["dimensions"][0]["outputEffects"]["consumer"]["numerator"],"3");
    assert_eq!(observed["dimensions"][0]["outputEffects"]["joint"]["numerator"],"15");
    assert_eq!(observed["dimensions"][0]["outputEffects"]["interaction"]["numerator"],"6");
    assert_eq!(observed["dimensions"][1]["absoluteErrorEffects"]["interaction"]["numerator"],"-6");
    let display=&observed["dimensions"][0]["outputEffects"]["interaction"];
    assert_eq!(display["approximateDecimalDisplay"],"6");
    assert!(display.get("approximateDisplay").is_none());
    assert_eq!(serde_json::to_string(&display["approximateDecimalDisplay"]).unwrap(),"\"6\"");
    for cell in r["summary"]["cells"].as_array().unwrap(){
        assert_eq!(cell["casesRequired"],2);assert_eq!(cell["casesObserved"],2);assert_eq!(cell["actualOutputsCompleted"],2);
        assert_eq!(cell["executionPolicy"],r["summary"]["executionPolicy"]);
        assert!(cell["executionProgramDigest"].as_str().is_some());
    }
    assert_eq!(r["summary"]["activationAuthorized"],false);
    assert_eq!(r["summary"]["independentQualification"],false);
    println!("{}",json!({"evidence":"actual matched producer and consumer experiment",
        "scopeDigest":r["scopeDigest"],"summary":r["summary"],"independentQualification":false,"activationAuthorized":false}));
    let again=dispatch_host(json!({"operation":"cognition.development.interaction.diagnose","checkpoint":r["checkpoint"],"grant":{"memoryBytes":268435456}})).unwrap();
    assert_eq!(again["summary"],r["summary"]);assert_eq!(again["receipt"]["totalWorkThisGrant"],0);
}

#[test]
fn future_consumer_lineage_and_contracts_are_checked_before_any_cell_runs(){
    let mut q=request();q["cases"][0]["sourceRoot"]=json!("development:interaction-source/scaled-consumer");
    assert!(dispatch(q).unwrap_err().contains("ALL producer and consumer lineages"));
    let mut q=request();q["consumers"][1]["contract"]["semantics"]=json!({"output":{"unit":"seconds"}});
    let mut prepare=q["consumers"][1].clone();prepare["operation"]=json!("cognition.development.mechanism.prepare");
    q["consumers"][1]=dispatch(prepare).unwrap()["mechanism"].clone();
    assert!(dispatch(q).unwrap_err().contains("same input, output and meaning"));
}

#[test]
fn cancelled_and_sliced_factorial_continuation_does_not_repeat_completed_consumer_work(){
    let stopped=cognition::execute_cancelable(&request(),&AtomicBool::new(true)).unwrap();
    assert_eq!(stopped["state"],"suspended");assert_eq!(stopped["receipt"]["nativeStepsTotal"],0);
    let sliced=finish(json!({"operation":"cognition.development.interaction.resume","checkpoint":stopped["checkpoint"]}),32);
    let full=finish(request(),1_000_000);
    assert_eq!(sliced["scopeDigest"],full["scopeDigest"]);
    assert_eq!(sliced["summary"]["combinations"],full["summary"]["combinations"]);
    assert_eq!(sliced["receipt"]["nativeStepsTotal"],full["receipt"]["nativeStepsTotal"]);
    assert_eq!(sliced["progress"]["consumerComparisonsCompleted"],2);
    assert!(dispatch(json!({"operation":"cognition.development.interaction.resume","checkpoint":full["checkpoint"]})).unwrap_err().contains("authenticated host"));
    let mut corrupt=full["checkpoint"].clone();corrupt["state"]["completed"][0]["state"]["measurements"][0]["actual"]=json!(999);
    assert!(dispatch_host(json!({"operation":"cognition.development.interaction.diagnose","checkpoint":corrupt,"grant":{"memoryBytes":268435456}}))
        .unwrap_err().contains("INTEGRITY"));
    assert!(dispatch_host(json!({"operation":"cognition.development.interaction.resume","checkpoint":full["checkpoint"],"cases":[],"grant":{"memoryBytes":268435456}}))
        .unwrap_err().contains("frozen"));
}

#[test]
fn failed_actual_cell_retains_the_original_denominator_and_cannot_create_a_joint_benefit(){
    let mut q=request();
    let failed=mechanism("failed-consumer",program(integer("div",input("/mechanism"),json!({"op":"const","value":0}))),json!({"/mechanism":"integer","/y":"integer"}));
    q["consumers"][1]=failed;
    let r=finish(q,1_000_000);
    assert_eq!(r["summary"]["cellsObserved"],4);
    let failed=r["summary"]["cells"].as_array().unwrap().iter().filter(|v|v["consumer"]=="failed-consumer").collect::<Vec<_>>();
    assert_eq!(failed.len(),2);
    for cell in failed{assert_eq!(cell["casesRequired"],2);assert_eq!(cell["casesObserved"],2);assert_eq!(cell["actualOutputsCompleted"],0);}
    let pair=&r["summary"]["combinations"][0];assert_eq!(pair["observedBenefitOnlyInJointPair"],false);
    assert_eq!(pair["jointFromRetainedPair"]["executionComplete"],false);
    assert_eq!(pair["observations"][1]["complete"],false);
}

#[test]
fn explicit_execution_policy_rejects_unknown_or_inexact_resource_values(){
    for bad in [Value::Null,json!([]),json!(false),json!({"steps":64}),json!({"memoryBytes":0}),
        json!({"memoryBytes":-1}),json!({"executionSteps":1.0}),json!({"executionSteps":1.5}),
        json!({"primitiveWork":"64"}),json!({"primitiveWork":null}),json!({"primitiveWork":true}),
        serde_json::from_str::<Value>("{\"memoryBytes\":18446744073709551616}").unwrap()]{
        let mut q=request();q["executionGrant"]=bad.clone();
        let error=dispatch(q).unwrap_err();
        assert!(error.contains("executionGrant"),"invalid frozen policy {bad}: {error}");
    }
}

#[test]
fn frozen_child_memory_failure_preserves_state_and_outer_memory_is_separately_renewable(){
    let mut tiny=request();tiny["executionGrant"]["memoryBytes"]=json!(1);
    tiny["grant"]=json!({"steps":4096,"memoryBytes":268435456});
    let blocked=dispatch(tiny).unwrap();
    assert_eq!(blocked["blocker"]["kind"],"frozen-comparison-memory");
    assert_eq!(blocked["blocker"]["policyBoundary"],"native-profile");
    assert_eq!(blocked["blocker"]["actualBlocker"]["phase"],"child-request-admission");
    assert_eq!(blocked["progress"]["zeroProgress"],true);
    assert_eq!(blocked["receipt"]["totalWorkThisGrant"],0);
    assert_eq!(blocked["checkpoint"]["state"]["consumerIndex"],0);
    assert!(blocked["checkpoint"]["state"]["inner"].is_null());
    let resumed=dispatch_host(json!({"operation":"cognition.development.interaction.resume","checkpoint":blocked["checkpoint"],
        "grant":{"steps":8192,"memoryBytes":536870912}})).unwrap();
    assert_eq!(resumed["blocker"]["kind"],"frozen-comparison-memory");
    assert_eq!(resumed["scopeDigest"],blocked["scopeDigest"]);
    assert_eq!(resumed["receipt"]["nativeStepsTotal"],0);
    assert_eq!(resumed["checkpoint"]["state"]["scope"]["executionPolicy"]["memoryBytes"],1);

    let mut small_outer=request();small_outer["grant"]=json!({"steps":4096,"memoryBytes":16777216});
    let renewable=dispatch(small_outer).unwrap();
    assert_eq!(renewable["blocker"]["kind"],"memory");
    assert_eq!(renewable["receipt"]["totalWorkThisGrant"],0);
    let complete=finish(json!({"operation":"cognition.development.interaction.resume","checkpoint":renewable["checkpoint"]}),1_000_000);
    assert_eq!(complete["scopeDigest"],renewable["scopeDigest"]);
    assert_eq!(complete["summary"]["cellsObserved"],4);
    assert_eq!(complete["summary"]["executionPolicy"]["memoryBytes"],67108864);
}

#[test]
fn tolerated_retention_error_growth_cannot_be_compensated_by_joint_numeric_gain(){
    let mut q=request();
    q["cases"][0]["input"]=json!({"x":1,"y":0});q["cases"][0]["output"]=json!(1);
    q["qualityContract"]["criteria"]=json!([{"id":"accuracy","kind":"numeric","actualPointer":"","expectedPointer":"","absoluteTolerance":20,"hard":true}]);
    let r=finish(q,1_000_000);let joint=&r["summary"]["combinations"][0]["jointFromRetainedPair"];
    assert_eq!(joint["allHardRequirementsPassed"],true);
    assert_eq!(joint["retentionPassed"],false);
    assert_eq!(joint["scopedBenefitObserved"],false);
    assert!(joint["observedImprovements"].as_array().unwrap().iter().any(|row|row["case"]=="novel"));
    assert!(joint["observedRegressions"].as_array().unwrap().iter().any(|row|row["case"]=="retain"));
}

#[test]
fn frozen_primitive_failure_retains_the_actual_child_and_rejects_unequal_budget_replay(){
    let mut q=request();q["executionGrant"]["primitiveWork"]=json!(1);
    q["grant"]=json!({"steps":1_000_000,"memoryBytes":268435456,"candidateTurns":64});
    let blocked=dispatch(q).unwrap();
    assert_eq!(blocked["blocker"]["kind"],"frozen-comparison-primitive","{}",blocked["blocker"]);
    assert_eq!(blocked["blocker"]["policyBoundary"],"native-profile");
    assert_eq!(blocked["blocker"]["actualBlocker"]["kind"],"primitive-grant");
    assert_eq!(blocked["blocker"]["frozenPrimitiveWork"],1);
    assert_eq!(blocked["blocker"]["resumeCanChangeFrozenPolicy"],false);
    assert!(blocked["checkpoint"]["state"]["inner"].is_object());
    assert_eq!(blocked["checkpoint"]["state"]["consumerIndex"],0);
    assert_eq!(blocked["complete"],false);
    let resumed=dispatch_host(json!({"operation":"cognition.development.interaction.resume","checkpoint":blocked["checkpoint"],
        "grant":{"steps":1_000_000,"memoryBytes":268435456,"primitiveWork":100_000_000,"candidateTurns":64}})).unwrap();
    assert_eq!(resumed["blocker"]["kind"],"frozen-comparison-primitive");
    assert_eq!(resumed["scopeDigest"],blocked["scopeDigest"]);
    assert_eq!(resumed["receipt"]["nativeStepsTotal"],blocked["receipt"]["nativeStepsTotal"]);
    assert_eq!(resumed["progress"]["zeroProgress"],true);
    assert_eq!(resumed["checkpoint"]["state"]["scope"]["executionPolicy"]["primitiveWork"],1);
    assert_eq!(resumed["activationAuthorized"],false);
}
