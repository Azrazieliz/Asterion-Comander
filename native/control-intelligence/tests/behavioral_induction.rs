use control_intelligence::{dispatch,dispatch_host};
use serde_json::{json,Value};
fn grammar()->Value {
    let rows:Vec<_>=["add","mul"].iter().map(|op|json!({"sourceRoot":format!("original-arithmetic:{op}"),
        "inputTypes":{"/x":"number","/y":"number"},"program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1",
        "body":{"op":"integer","operator":op,"args":[{"op":"input","path":"/x"},{"op":"input","path":"/y"}]}}})).collect();
    dispatch(json!({"operation":"cognition.engineering.acquire","start":"number","corpus":rows})).unwrap()["grammar"].clone()
}
fn fit(id:&str,x:i64,y:i64,output:i64)->Value {
    json!({"id":id,"sourceRoot":format!("actual-fit:{id}"),"input":{"x":x,"y":y},"output":output,"partition":"fit"})
}
fn until_candidate(mut q:Value)->Value {
    let mut previous=0;
    for _ in 0..10000 {
        let r=dispatch_host(q.clone()).unwrap();let n=r["progress"]["transitionsTotal"].as_u64().unwrap();
        assert!(n>previous,"no advancing search: {r}");previous=n;
        if r["state"]=="candidate"{return r;}
        assert_eq!(r["state"],"suspended","{r}");
        assert!(matches!(r["blocker"]["kind"].as_str(),Some("renewable-work-grant"|"renewable-step-grant")),"{r}");
        q=json!({"operation":"cognition.induction.resume","checkpoint":r["checkpoint"],"grant":q["grant"]});
    }
    panic!("finite regression watchdog; not a native objective limit");
}
fn evaluate(c:&Value,rows:Value)->Value {
    let mut q=json!({"operation":"cognition.engineering.evaluate","candidate":c,"cases":rows,"grant":{"steps":10000,"executionSteps":1000,"memoryBytes":134217728}});
    for _ in 0..1000 {
        let r=dispatch_host(q.clone()).unwrap();if r["complete"]==true{return r;}
        q=json!({"operation":"cognition.engineering.evaluate.resume","checkpoint":r["checkpoint"],"grant":q["grant"]});
    }
    panic!("finite evaluation watchdog");
}
#[test]
fn constructs_new_composition_from_source_and_retains_independent_boundary(){
    let r=until_candidate(json!({"operation":"cognition.induction.start","grammar":grammar(),
        "observations":[fit("a",2,3,7),fit("b",3,1,10),fit("c",4,2,18)],"grant":{"steps":97,"executionSteps":1000,"memoryBytes":134217728}}));
    assert_eq!(r["candidate"]["constructedBy"],"native-behavioral-compositional-induction");
    assert_eq!(r["objectiveComplete"],false);assert_eq!(r["candidate"]["independentQualification"],false);
    let tests:Vec<_>=[(-3,4),(0,7),(7,-4),(11,19)].iter().enumerate().map(|(i,(x,y))|json!({
        "id":format!("independent:{i}"),"sourceRoot":format!("independent-source:{i}"),"input":{"x":x,"y":y},"output":x*x+y,"partition":"evaluation"})).collect();
    let checked=evaluate(&r["candidate"],json!(tests));assert_eq!(checked["passed"],true,"{checked}");
    let leaked=dispatch(json!({"operation":"cognition.engineering.evaluate","candidate":r["candidate"],"cases":[{
        "id":"leaked","sourceRoot":"actual-fit:a","input":{"x":5,"y":2},"output":27,"partition":"evaluation"}]}));
    assert!(leaked.unwrap_err().contains("source-disjoint"));
}
#[test]
fn counterexample_splits_observational_aliases_without_reexecuting_old_rows(){
    let r=until_candidate(json!({"operation":"cognition.induction.start","grammar":grammar(),
        "observations":[fit("a",2,2,4)],"grant":{"steps":1000,"memoryBytes":134217728}}));
    let old_runs=r["progress"]["observationRunsTotal"].as_u64().unwrap();
    let old_terms=r["checkpoint"]["state"]["archive"].as_array().unwrap().len();
    assert!(r["progress"]["equivalentAlternativesRetained"].as_u64().unwrap()>0);
    let revised=dispatch_host(json!({"operation":"cognition.induction.refine","checkpoint":r["checkpoint"],"observations":[fit("b",2,3,5)]})).unwrap();
    assert_eq!(revised["previousObservationExecutionsReplayed"],0);
    let next=until_candidate(json!({"operation":"cognition.induction.resume","checkpoint":revised["checkpoint"],"grant":{"steps":1000,"memoryBytes":134217728}}));
    let new_runs=next["progress"]["observationRunsTotal"].as_u64().unwrap();
    let new_terms=next["checkpoint"]["state"]["archive"].as_array().unwrap().len();
    assert_eq!(new_runs-old_runs,old_terms as u64+2*(new_terms-old_terms) as u64);
    let checked=evaluate(&next["candidate"],json!([{"id":"held","sourceRoot":"held-new","input":{"x":7,"y":5},"output":12,"partition":"evaluation"}]));
    assert_eq!(checked["passed"],true,"{checked}");
}
#[test]
fn grants_do_not_change_result_and_deletion_clears_derived_bytes(){
    let q=json!({"operation":"cognition.induction.start","grammar":grammar(),"observations":[fit("a",2,3,5),fit("b",3,4,7)],"grant":{"steps":3,"memoryBytes":134217728}});
    let sliced=until_candidate(q.clone());let mut wide=q;wide["grant"]["steps"]=json!(10000);
    let direct=until_candidate(wide);assert_eq!(sliced["candidate"],direct["candidate"]);
    assert_eq!(sliced["progress"]["observationRunsTotal"],direct["progress"]["observationRunsTotal"]);
    assert!(dispatch(json!({"operation":"cognition.induction.resume","checkpoint":sliced["checkpoint"]})).unwrap_err().contains("authenticated host"));
    let mut corrupt=sliced["checkpoint"].clone();corrupt["state"]["transitions"]=json!(0);
    assert!(dispatch_host(json!({"operation":"cognition.induction.resume","checkpoint":corrupt})).is_err());
    let removed=dispatch_host(json!({"operation":"cognition.induction.retract","checkpoint":sliced["checkpoint"],"removeSources":["actual-fit:a"]})).unwrap();
    assert_eq!(removed["invalidated"],true);assert!(removed["checkpoint"].is_null());assert!(!removed.to_string().contains("arithmetic"));
}
#[test]
fn contradictory_evidence_and_protected_labels_never_enter_induction(){
    let q=json!({"operation":"cognition.induction.start","grammar":grammar(),"observations":[fit("a",2,3,5),fit("b",2,3,9)]});
    assert!(dispatch(q).unwrap_err().contains("contradictory outputs"));
    let mut row=fit("test",2,3,5);row["partition"]=json!("evaluation");
    assert!(dispatch(json!({"operation":"cognition.induction.start","grammar":grammar(),"observations":[row]})).unwrap_err().contains("protected evaluation"));
}
#[test]
fn added_source_invalidates_only_observations_with_new_function_dependencies(){
    let g=json!({"schema":"asterion.control.program-productions/1","start":"integer","functions":{},"sourceDigests":{},"productions":[
        {"id":"call-from-incomplete-original","resultType":"integer","template":{"op":"call","name":"scale","args":[{"op":"input","path":"/x"}]},"sourceRoots":["original:call"]},
        {"id":"original-input","resultType":"integer","template":{"op":"input","path":"/x"},"sourceRoots":["original:input"]}]});
    let before=dispatch(json!({"operation":"cognition.induction.start","grammar":g,"observations":[fit("source-add",3,0,6)]})).unwrap();
    assert_eq!(before["state"],"awaiting-evidence");
    assert_eq!(before["checkpoint"]["state"]["archive"][0]["outcomes"][0]["state"],"execution-gap");
    let mut next=g.clone();next["functions"]["scale"]=json!({"parameters":["a"],"body":{"op":"integer","operator":"mul","args":[{"op":"var","name":"a"},{"op":"const","value":2}]}});
    next["sourceDigests"]["original:scale"]=json!("exact-fixture-source-identity");
    let revised=dispatch_host(json!({"operation":"cognition.induction.refine","checkpoint":before["checkpoint"],"grammar":next})).unwrap();
    assert_eq!(revised["previousObservationExecutionsInvalidated"],1);
    let after=until_candidate(json!({"operation":"cognition.induction.resume","checkpoint":revised["checkpoint"]}));
    assert_eq!(after["progress"]["observationRunsTotal"].as_u64().unwrap(),before["progress"]["observationRunsTotal"].as_u64().unwrap()+1);
    assert_eq!(after["candidate"]["program"]["body"]["name"],"scale");
    let mut lost=g;lost["productions"][0]["sourceRoots"]=json!(["replacement-root"]);
    assert!(dispatch_host(json!({"operation":"cognition.induction.refine","checkpoint":before["checkpoint"],"grammar":lost})).unwrap_err().contains("preserve existing"));
}
#[test]
fn numeric_observation_uncertainty_never_rounds_distinct_large_integers_together(){
    let g=json!({"schema":"asterion.control.program-productions/1","start":"number","functions":{},"sourceDigests":{},"productions":[
        {"id":"input","resultType":"integer","template":{"op":"input","path":"/x"},"sourceRoots":["original:input"]}]});
    let row=fit("large",9007199254740992,0,9007199254740993);
    let r=dispatch(json!({"operation":"cognition.induction.start","grammar":g,"observations":[row],"absoluteTolerances":{"large":0.0}})).unwrap();
    assert_eq!(r["state"],"awaiting-evidence","Binary64 rounding must not manufacture a matched observation");
    let acceptable=dispatch(json!({"operation":"cognition.induction.start","grammar":g,"observations":[row],"absoluteTolerances":{"large":1.0}})).unwrap();
    assert_eq!(acceptable["state"],"candidate");
    let mut other=row.clone();other["id"]=json!("large-conflict");other["sourceRoot"]=json!("actual-fit:large-conflict");other["output"]=json!(9007199254740992i64);
    assert!(dispatch(json!({"operation":"cognition.induction.start","grammar":g,"observations":[row,other]})).unwrap_err().contains("contradictory outputs"));
}
