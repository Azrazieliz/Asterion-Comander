//! Connected developmental fixtures, separate from protected qualification.
use control_intelligence::{cognition, dispatch, dispatch_host};
use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;

fn grant() -> Value { json!({"steps":257,"executionSteps":4096,"primitiveWork":1000000,"memoryBytes":134217728}) }
fn contract() -> Value { json!({"inputTypes":{"/x":"integer","/y":"integer"},"outputType":"integer","meaning":{"x":"dimensionless input","y":"dimensionless input"}}) }
fn program(body: Value) -> Value { json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":body}) }
fn grammar(operators: &[&str]) -> Value {
    let rows: Vec<_> = operators.iter().map(|op|json!({"sourceRoot":format!("development:original-integer-{op}"),
        "inputTypes":{"/x":"integer","/y":"integer"},"program":program(json!({"op":"integer","operator":op,
            "args":[{"op":"input","path":"/x"},{"op":"input","path":"/y"}]}))})).collect();
    dispatch(json!({"operation":"cognition.engineering.acquire","start":"integer","corpus":rows})).unwrap()["grammar"].clone()
}
fn observation(id: &str,x:i64,y:i64,out:i64) -> Value {
    json!({"id":id,"sourceRoot":format!("development:fit/{id}"),"input":{"x":x,"y":y},"output":out,"partition":"fit"})
}
fn find(mut q: Value) -> Value {
    let g=q.get("grant").cloned().unwrap_or_else(grant);
    for _ in 0..1000 {
        let r=dispatch_host(q).unwrap();
        if r["state"]=="candidate" {return r;}
        assert_eq!(r["state"],"suspended","{r}");
        assert!(matches!(r["blocker"]["kind"].as_str(),Some("renewable-work-grant"|"renewable-step-grant")),"{}",r["blocker"]);
        q=json!({"operation":"cognition.development.discover.resume","checkpoint":r["checkpoint"],"grant":g});
    }
    panic!("bounded developmental watchdog; no general search completeness claim");
}
fn square() -> Value {
    find(json!({"operation":"cognition.development.discover","grammar":grammar(&["mul"]),"contract":contract(),
        "observations":[observation("square-a",2,7,4),observation("square-b",3,2,9),observation("square-c",-4,9,16)],"grant":grant()}))
}
fn retain(r:&Value) -> Value {
    dispatch_host(json!({"operation":"cognition.development.reuse","checkpoint":r["checkpoint"],"candidateProgramDigest":r["candidate"]["programDigest"],"grant":grant()})).unwrap()
}
fn evaluate(candidate:&Value,cases:Value) -> Value {
    let mut q=json!({"operation":"cognition.engineering.evaluate","candidate":candidate,"cases":cases,"grant":grant()});
    for _ in 0..1000 {
        let r=dispatch_host(q).unwrap();if r["complete"]==true{return r;}
        q=json!({"operation":"cognition.engineering.evaluate.resume","checkpoint":r["checkpoint"],"grant":grant()});
    }
    panic!("bounded evaluation watchdog");
}
fn evaluation(id:&str,x:i64,y:i64,output:i64)->Value {
    json!({"id":id,"sourceRoot":format!("development:independently-authored/{id}"),"partition":"evaluation","input":{"x":x,"y":y},"output":output})
}

#[test]
fn native_discovery_becomes_executed_compositional_capacity_for_next_discovery() {
    let first=square();
    let first_checked=evaluate(&first["candidate"],json!([evaluation("square-negative",-7,1,49),evaluation("square-zero",0,11,0)]));
    assert_eq!(first_checked["passed"],true,"{first_checked}");
    let retained=retain(&first);let fragment=&retained["reusableFragment"];
    assert_eq!(fragment["mechanism"]["program"]["body"]["op"],"call");
    assert_eq!(fragment["production"]["template"]["op"],"call");
    let rows=json!([observation("fourth-a",2,1,17),observation("fourth-b",3,2,83),observation("fourth-c",-2,7,23)]);
    let second=find(json!({"operation":"cognition.development.discover.next","checkpoint":retained["checkpoint"],
        "grammar":grammar(&["add"]),"contract":contract(),"observations":rows,"grant":grant()}));
    assert_eq!(second["discoveryGeneration"],1);
    assert!(!second["candidate"]["reusedMechanisms"].as_array().unwrap().is_empty());
    assert!(second["candidate"]["program"].to_string().contains(fragment["functionName"].as_str().unwrap()));
    let checked=evaluate(&second["candidate"],json!([evaluation("fourth-new",4,3,259),evaluation("fourth-negative",-3,-5,76),evaluation("fourth-zero",0,9,9)]));
    assert_eq!(checked["passed"],true,"{checked}");
    assert_eq!(checked["independentQualification"],false);assert_eq!(second["activationAuthorized"],false);
    assert!(second["candidate"]["trainingRoots"].as_array().unwrap().contains(&json!("development:fit/square-a")));
    // Same new consumer, evidence and transition budget, with the retained
    // square unavailable. This is measured bounded search benefit only.
    let transitions=second["progress"]["transitionsTotal"].as_u64().unwrap();
    let mut bounded_grant=grant();bounded_grant["steps"]=json!(transitions);
    let without=dispatch_host(json!({"operation":"cognition.development.discover.next","checkpoint":retained["checkpoint"],
        "grammar":grammar(&["add"]),"contract":contract(),"observations":rows,"useRetained":false,"grant":bounded_grant})).unwrap();
    assert_ne!(without["state"],"candidate","equal-budget control unexpectedly solved; revise evidence rather than force improvement");
    assert_eq!(without["progress"]["transitionsTotal"],second["progress"]["transitionsTotal"]);
    println!("{}",json!({"evidence":"native cumulative discovery developmental comparison","firstProgram":first["candidate"]["program"]["body"],
        "firstProgramDigest":first["candidate"]["programDigest"],"retainedRevision":fragment["mechanism"]["revision"],
        "secondProgram":second["candidate"]["program"]["body"],"secondProgramDigest":second["candidate"]["programDigest"],
        "withReuseTransitions":second["progress"]["transitionsTotal"],"withoutReuseTransitions":without["progress"]["transitionsTotal"],
        "withoutReuseState":without["state"],"executedNewCaseResults":checked["results"],"independentQualification":false}));
}

#[test]
fn transitive_source_lineage_cannot_be_rebranded_as_independent_evidence_and_withdrawal_propagates() {
    let first=square();let retained=retain(&first);
    let next=find(json!({"operation":"cognition.development.discover.next","checkpoint":retained["checkpoint"],
        "grammar":grammar(&["add"]),"contract":contract(),
        "observations":[observation("sum-a",2,1,5),observation("sum-b",3,2,11),observation("sum-c",-2,7,11)],"grant":grant()}));
    let mut contaminated=evaluation("contaminated",9,4,85);contaminated["sourceRoot"]=json!("development:fit/square-b");
    assert!(dispatch(json!({"operation":"cognition.engineering.evaluate","candidate":next["candidate"],"cases":[contaminated]}))
        .unwrap_err().contains("source-disjoint"));
    let second=retain(&next);
    assert_eq!(second["retainedMechanisms"].as_array().unwrap().len(),2);
    assert_eq!(second["reusableFragment"]["dependencyRevisions"].as_array().unwrap().len(),1);
    let withdrawn=dispatch_host(json!({"operation":"cognition.development.reuse.retract","checkpoint":second["checkpoint"],
        "removeSources":["development:fit/square-a"]})).unwrap();
    assert_eq!(withdrawn["invalidatedMechanisms"].as_array().unwrap().len(),2);assert_eq!(withdrawn["state"],"needs-reacquisition");
    assert!(withdrawn["checkpoint"]["state"]["fragments"].as_object().unwrap().is_empty());
    assert!(withdrawn["checkpoint"]["state"]["induction"].is_null());assert!(withdrawn["checkpoint"]["state"]["selected"].is_null());
}

#[test]
fn helper_input_reads_are_explicit_parameters_and_remain_correct_under_nested_reuse() {
    let g=json!({"schema":"asterion.control.program-productions/1","start":"integer","functions":{
        "scale":{"parameters":["amount"],"body":{"op":"integer","operator":"mul","args":[{"op":"var","name":"amount"},{"op":"input","path":"/y"}]}}},
        "productions":[{"id":"call","resultType":"integer","sourceRoots":["development:original-helper"],
            "template":{"op":"call","name":"scale","args":[{"$hole":"amount","type":"integer"}]}},
            {"id":"x","resultType":"integer","sourceRoots":["development:original-input"],"template":{"op":"input","path":"/x"}}]});
    let discovered=find(json!({"operation":"cognition.development.discover","grammar":g,"contract":contract(),
        "observations":[observation("helper-a",2,3,6),observation("helper-b",3,4,12)],"grant":grant()}));
    let retained=retain(&discovered);let fragment=&retained["reusableFragment"];
    assert_eq!(fragment["inputBindings"].as_array().unwrap().len(),2);
    let function=fragment["functionName"].as_str().unwrap();
    let executable=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":fragment["functions"],
        "body":{"op":"call","name":function,"args":[{"op":"const","value":7},{"op":"const","value":5}]}});
    let measured=evaluate(&json!({"program":executable,"trainingRoots":fragment["sourceRoots"]}),
        json!([evaluation("helper-outer-input-is-different",100,200,35)]));
    assert_eq!(measured["passed"],true,"{measured}");
    let mut wrong=json!({"program":executable,"trainingRoots":fragment["sourceRoots"]});wrong["program"]["body"]["args"][0]["value"]=json!("7");
    let negative=evaluate(&wrong,json!([evaluation("helper-wrong-type",100,200,35)]));
    assert_eq!(negative["passed"],false);assert!(negative["results"][0]["error"].to_string().contains("retained mechanism input contract"));
}

#[test]
fn exact_continuation_keeps_candidate_and_observation_work_and_rejects_untrusted_state() {
    let q=json!({"operation":"cognition.development.discover","grammar":grammar(&["mul"]),"contract":contract(),
        "observations":[observation("resume-a",2,7,4),observation("resume-b",3,2,9)],"grant":grant()});
    let stopped=cognition::execute_cancelable(&q,&AtomicBool::new(true)).unwrap();
    assert_eq!(stopped["state"],"suspended");assert_eq!(stopped["blocker"]["kind"],"interrupted");
    let mut sliced=grant();sliced["steps"]=json!(3);
    let resumed=find(json!({"operation":"cognition.development.discover.resume","checkpoint":stopped["checkpoint"],"grant":sliced}));
    let direct=find(q);assert_eq!(resumed["candidate"],direct["candidate"]);
    assert_eq!(resumed["progress"]["observationRunsTotal"],direct["progress"]["observationRunsTotal"]);
    assert!(dispatch(json!({"operation":"cognition.development.reuse","checkpoint":resumed["checkpoint"]})).unwrap_err().contains("authenticated host"));
    let mut corrupt=resumed["checkpoint"].clone();corrupt["state"]["selected"]["trainingRoots"]=json!(["laundered"]);
    assert!(dispatch_host(json!({"operation":"cognition.development.reuse","checkpoint":corrupt})).unwrap_err().contains("INTEGRITY"));
    assert!(dispatch_host(json!({"operation":"cognition.development.reuse","checkpoint":resumed["checkpoint"],"candidateProgramDigest":"stale"})).unwrap_err().contains("absent from"));
}

#[test]
fn retained_contract_is_not_silently_reinterpreted_and_protected_labels_never_fit() {
    let r=square();let mut changed=contract();changed["meaning"]["x"]=json!("metres");
    assert!(dispatch_host(json!({"operation":"cognition.development.discover.refine","checkpoint":r["checkpoint"],
        "contract":changed,"observations":[observation("new",9,1,81)]})).unwrap_err().contains("reinterpret"));
    let mut held=observation("protected",9,1,81);held["partition"]=json!("evaluation");
    assert!(dispatch(json!({"operation":"cognition.development.discover","grammar":grammar(&["mul"]),"contract":contract(),"observations":[held]}))
        .unwrap_err().contains("protected evaluation"));
}

#[test]
fn acquired_string_mechanism_composes_into_dependent_record_outputs() {
    let string_contract=json!({"inputTypes":{"/x":"string","/y":"string"},"outputType":"string","representation":"Unicode string values"});
    let source=program(json!({"op":"concat","args":[{"op":"input","path":"/x"},{"op":"input","path":"/y"}]}));
    let grammar=dispatch(json!({"operation":"cognition.engineering.acquire","start":"string","corpus":[{
        "sourceRoot":"development:original-string-concatenation","inputTypes":string_contract["inputTypes"],"program":source}]})).unwrap()["grammar"].clone();
    let rows=|prefix:&str,record:bool|json!([("a","ab","q"),("b","c","z")].into_iter().map(|(id,x,y)|json!({
        "id":format!("{prefix}-{id}"),"sourceRoot":format!("development:{prefix}-{id}"),"partition":"fit","input":{"x":x,"y":y},
        "output":if record{json!({"duplicated":format!("{x}{x}"),"original":y})}else{json!(format!("{x}{x}"))}})).collect::<Vec<_>>());
    let first=find(json!({"operation":"cognition.development.discover","grammar":grammar,"contract":string_contract,"observations":rows("string-fit",false),"grant":grant()}));
    let retained=retain(&first);
    let record_source=program(json!({"op":"record","fields":{"duplicated":{"op":"input","path":"/x"},"original":{"op":"input","path":"/y"}}}));
    let record_grammar=dispatch(json!({"operation":"cognition.engineering.acquire","start":"object","corpus":[{
        "sourceRoot":"development:original-record-construction","inputTypes":string_contract["inputTypes"],"program":record_source}]})).unwrap()["grammar"].clone();
    let mut record_contract=string_contract;record_contract["outputType"]=json!("object");
    let second=find(json!({"operation":"cognition.development.discover.next","checkpoint":retained["checkpoint"],"grammar":record_grammar,
        "contract":record_contract,"observations":rows("record-fit",true),"grant":grant()}));
    let checked=evaluate(&second["candidate"],json!([{"id":"unicode-record","sourceRoot":"development:independently-authored/unicode-record",
        "partition":"evaluation","input":{"x":"é","y":"漢字"},"output":{"duplicated":"éé","original":"漢字"}}]));
    assert_eq!(checked["passed"],true,"{checked}");
    assert_eq!(second["candidate"]["reusedMechanisms"].as_array().unwrap().len(),1);
    println!("{}",json!({"evidence":"native string discovery reused in record constructor","program":second["candidate"]["program"]["body"],
        "programDigest":second["candidate"]["programDigest"],"observedOutputs":checked["results"],"independentQualification":false}));
}

#[test]
fn dynamic_rule_execution_is_rejected_before_it_can_enter_discovery() {
    let g=json!({"schema":"asterion.control.program-productions/1","start":"integer","functions":{},"productions":[{
        "id":"dynamic-source","resultType":"integer","sourceRoots":["development:dynamic-rule-source"],
        "template":{"op":"rewrite","value":{"op":"input","path":"/x"},"maxPasses":1,
            "rules":{"op":"const","value":[{"pattern":{"$var":"x"},"replacement":{"op":"native.invoke","name":"not-authorized"}}]}}}]});
    let error=dispatch(json!({"operation":"cognition.development.discover","grammar":g,"contract":contract(),
        "observations":[observation("dynamic",2,3,2)],"grant":grant()})).unwrap_err();
    assert!(error.starts_with("E_PROFILE")&&error.contains("dynamic rewrite"),"{error}");
}

#[test]
fn memory_renewal_preserves_unapplied_reuse_next_and_refinement_inputs() {
    let first=square();let mut reuse= json!({"operation":"cognition.development.reuse","checkpoint":first["checkpoint"],
        "candidateProgramDigest":first["candidate"]["programDigest"],"grant":{"memoryBytes":1}});
    let mut retained=None;let mut refusals=0;
    for _ in 0..8{
        let r=dispatch_host(reuse.clone()).unwrap();
        if r["state"]=="reusable-candidate"{retained=Some(r);break;}
        refusals+=1;
        assert_eq!(r["state"],"suspended");assert_eq!(r["transitionApplied"],false);
        assert_eq!(r["continuationOperation"],"cognition.development.reuse");
        assert_eq!(r["checkpoint"],first["checkpoint"],"failed admission must not replace the exact prior state");
        assert_eq!(r["progress"]["zeroProgress"],true);assert_eq!(r["receipt"]["nativeStepsThisGrant"],0);
        let required=r["blocker"]["minimumMemoryBytes"].as_u64().unwrap();
        assert!(required>reuse["grant"]["memoryBytes"].as_u64().unwrap());reuse["grant"]["memoryBytes"]=json!(required);
    }
    assert!(refusals>0);let retained=retained.expect("bounded successive memory diagnosis must admit exact reusable state");
    let mut next=json!({"operation":"cognition.development.discover.next","checkpoint":retained["checkpoint"],"grammar":grammar(&["add"]),
        "contract":contract(),"observations":[observation("renew-next-a",2,1,5),observation("renew-next-b",3,2,11),observation("renew-next-c",-2,7,11)],
        "grant":{"memoryBytes":1}});
    let blocked=dispatch_host(next.clone()).unwrap();
    assert_eq!(blocked["transitionApplied"],false);assert_eq!(blocked["checkpoint"],retained["checkpoint"]);
    assert_eq!(blocked["continuationOperation"],"cognition.development.discover.next");
    next["grant"]=grant();next["checkpoint"]=blocked["checkpoint"].clone();
    let second=find(next);assert_eq!(second["discoveryGeneration"],1);
    assert!(second["candidate"]["fit"]["observations"].as_array().unwrap().contains(&json!("renew-next-b")));
    let mut refine=json!({"operation":"cognition.development.discover.refine","checkpoint":second["checkpoint"],
        "observations":[observation("renew-refine",5,2,27)],"grant":{"memoryBytes":1}});
    let blocked=dispatch_host(refine.clone()).unwrap();
    assert_eq!(blocked["checkpoint"],second["checkpoint"]);assert_eq!(blocked["transitionApplied"],false);
    assert_eq!(blocked["continuationOperation"],"cognition.development.discover.refine");
    refine["grant"]=grant();refine["checkpoint"]=blocked["checkpoint"].clone();
    let accepted=dispatch_host(refine).unwrap();
    let refined=find(json!({"operation":"cognition.development.discover.resume","checkpoint":accepted["checkpoint"],"grant":grant()}));
    assert!(refined["candidate"]["fit"]["observations"].as_array().unwrap().contains(&json!("renew-refine")));
}
