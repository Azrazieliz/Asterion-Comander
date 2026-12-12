//! Connected scope selection, retained construction and actual observations.
use control_intelligence::dispatch_host;
use serde_json::{json, Value};

fn original(root: &str, body: Value) -> Value {
    json!({"sourceRoot":root,"inputTypes":{"/rows":"array","/x":"integer","/y":"integer"},
        "program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":body}})
}
fn observation(id: &str, input: Value, output: Value, partition: &str) -> Value {
    json!({"id":id,"sourceRoot":format!("observed:{id}"),"input":input,"output":output,"partition":partition})
}
fn grant() -> Value { json!({"steps":4096,"executionSteps":512,"memoryBytes":536870912}) }
fn acquire(mut request: Value) -> Value {
    for _ in 0..1000 {
        request["grant"] = grant();
        let result = dispatch_host(request).unwrap();
        if result["state"] != "suspended" { return result; }
        assert_ne!(result["blocker"]["kind"], "memory", "{}", result["blocker"]);
        request = json!({"operation":"cognition.acquire.resume","checkpoint":result["checkpoint"]});
    }
    panic!("finite regression watchdog; not an objective lifetime budget");
}
fn grammar(corpus: Value, prior: Option<Value>) -> Value {
    let mut request=json!({"operation":"cognition.engineering.acquire","start":"integer","corpus":corpus,"grant":grant()});
    if let Some(prior)=prior { request["prior"]=prior; }
    let result=dispatch_host(request).unwrap();
    assert_eq!(result["state"],"acquired"); result["grammar"].clone()
}
fn construct(mut request: Value) -> Value {
    for _ in 0..1000 {
        request["grant"]=grant();
        let result=dispatch_host(request).unwrap();
        if result["state"]!="suspended" { return result; }
        assert_ne!(result["reason"]["kind"],"memory","{}",result["reason"]);
        request=json!({"operation":"cognition.engineering.resume","checkpoint":result["checkpoint"]});
    }
    panic!("finite scoped construction regression watchdog");
}

#[test]
fn acquired_binding_requirements_change_strategy_without_discarding_prior_search() {
    let rows=json!([
        observation("flat-fit1",json!({"rows":[[1],[2,3]]}),json!([1,2,3]),"fit"),
        observation("flat-fit2",json!({"rows":[[],[4],[]]}),json!([4]),"fit"),
        observation("flat-fit3",json!({"rows":[[5,5],[0]]}),json!([5,5,0]),"fit")]);
    let first=acquire(json!({"operation":"cognition.acquire.start","corpus":[original("source:rows",json!({"op":"input","path":"/rows"}))],
        "observations":rows,"resultType":"array"}));
    assert_eq!(first["phase"],"needs-evidence");
    let prior=first["checkpoint"]["state"]["inductionCursor"].clone();
    let source=original("source:scoped-flat",json!({"op":"fold","itemName":"flat_item","value":{"op":"input","path":"/rows"},
        "initial":{"op":"const","value":[]},"body":{"op":"concat","args":[{"op":"var","name":"acc"},{"op":"var","name":"flat_item"}]}}));
    let extension=dispatch_host(json!({"operation":"cognition.acquire.sources","checkpoint":first["checkpoint"],"corpus":[source]})).unwrap();
    let candidate=acquire(json!({"operation":"cognition.acquire.resume","checkpoint":extension["checkpoint"]}));
    assert_eq!(candidate["phase"],"awaiting-assessment");
    assert_eq!(candidate["constructionStrategy"],"scope-directed-construction");
    assert_eq!(candidate["checkpoint"]["state"]["inductionCursor"],prior);
    assert_eq!(candidate["priorBehavioralCursorRetained"],true);
    assert_eq!(candidate["candidate"]["constructedBy"],"native-typed-production-search");
    let productions=candidate["checkpoint"]["state"]["grammar"]["productions"].as_array().unwrap();
    assert!(!productions.iter().any(|p|p["template"]==source["program"]["body"]),"No complete solution production was retained");
    let independent=json!([
        observation("flat-held1",json!({"rows":[]}),json!([]),"evaluation"),
        observation("flat-held2",json!({"rows":[[],[null,false,"λ"],[true]]}),json!([null,false,"λ",true]),"evaluation"),
        observation("flat-held3",json!({"rows":[[{"a":[1]}],[[2]]]}),json!([{"a":[1]},[2]]),"evaluation"),
        observation("flat-held4",json!({"rows":[[9007199254740993i64],[9007199254740992i64]]}),json!([9007199254740993i64,9007199254740992i64]),"evaluation")]);
    let assessed=acquire(json!({"operation":"cognition.acquire.assess","checkpoint":candidate["checkpoint"],"cases":independent}));
    assert_eq!(assessed["assessment"]["passed"],true);
    let retracted=dispatch_host(json!({"operation":"cognition.acquire.retract","checkpoint":assessed["checkpoint"],"removeSources":["source:scoped-flat"]})).unwrap();
    assert_eq!(retracted["invalidated"],true); assert!(retracted["checkpoint"].is_null());
}

#[test]
fn grammar_only_extension_preserves_fit_outputs_and_rejects_provenance_replacement() {
    let g=grammar(json!([original("source:x",json!({"op":"input","path":"/x"}))]),None);
    let candidate=construct(json!({"operation":"cognition.engineering.construct","grammar":g,
        "observations":[observation("prefix",json!({"x":3,"y":0}),json!(3),"fit")]}));
    assert_eq!(candidate["state"],"candidate");
    let grown=grammar(json!([original("source:add",json!({"op":"integer","operator":"add","args":[{"op":"input","path":"/x"},{"op":"input","path":"/y"}]}))]),Some(g.clone()));
    let refined=dispatch_host(json!({"operation":"cognition.engineering.refine","checkpoint":candidate["checkpoint"],"grammar":grown})).unwrap();
    assert_eq!(refined["previousFitsRequireNewEvidence"],false);
    assert_eq!(refined["previousFitObservationsReplayed"],0);
    assert_eq!(refined["previousFitsRetainedWithoutExecution"],1);
    assert_eq!(refined["checkpoint"]["state"]["nativeSteps"],candidate["checkpoint"]["state"]["nativeSteps"]);
    assert_eq!(refined["checkpoint"]["state"]["candidates"][0],candidate["candidate"]);
    for field in ["sourceDigests","sourceRoots"] {
        let mut changed=grown.clone();
        if field=="sourceDigests" { changed[field].as_object_mut().unwrap().remove("source:x"); }
        else { changed["productions"][0][field]=json!(["replacement-root"]); }
        assert!(dispatch_host(json!({"operation":"cognition.engineering.refine","checkpoint":candidate["checkpoint"],"grammar":changed})).is_err());
    }
    assert!(dispatch_host(json!({"operation":"cognition.engineering.refine","checkpoint":candidate["checkpoint"],"grammar":g})).unwrap_err().contains("actual source extension"));
    let new_case=dispatch_host(json!({"operation":"cognition.engineering.refine","checkpoint":refined["checkpoint"],
        "observations":[observation("new",json!({"x":9,"y":1}),json!(9),"fit")]})).unwrap();
    let retained=construct(json!({"operation":"cognition.engineering.resume","checkpoint":new_case["checkpoint"]}));
    assert_eq!(retained["candidate"]["fit"]["outputs"][0],candidate["candidate"]["fit"]["outputs"][0]);
    assert_eq!(retained["candidate"]["fit"]["outputs"].as_array().unwrap().len(),2);
}

#[test]
fn scope_search_uses_exact_numeric_observation_uncertainty() {
    let g=grammar(json!([original("source:identity",json!({"op":"input","path":"/x"}))]),None);
    let row=observation("large",json!({"x":9007199254740992i64}),json!(9007199254740993i64),"fit");
    let rejected=construct(json!({"operation":"cognition.engineering.construct","grammar":g,"observations":[row],"absoluteTolerances":{"large":0.0}}));
    assert_eq!(rejected["state"],"grammar-exhausted");
    let accepted=construct(json!({"operation":"cognition.engineering.construct","grammar":g,"observations":[row],"absoluteTolerances":{"large":1.0}}));
    assert_eq!(accepted["state"],"candidate");
    assert_eq!(accepted["candidate"]["fit"]["absoluteTolerances"]["large"],1.0);
}

#[test]
fn original_source_memory_admission_supplies_a_renewable_minimum() {
    let corpus=json!([original("source:memory",json!({"op":"integer","operator":"add","args":[{"op":"input","path":"/x"},{"op":"const","value":1}]}))]);
    let mut request=json!({"operation":"cognition.engineering.acquire","corpus":corpus,"grant":{"memoryBytes":1,"steps":100}});
    let mut previous=0;
    for _ in 0..32 {
        let result=dispatch_host(request).unwrap();
        if result["state"]=="acquired" { assert!(previous>1); return; }
        assert_eq!(result["blocker"]["kind"],"memory");
        let minimum=result["blocker"]["minimumMemoryBytes"].as_u64().unwrap();
        assert!(minimum>previous);
        previous=minimum;
        request=json!({"operation":"cognition.engineering.acquire","checkpoint":result["checkpoint"],"grant":{"memoryBytes":minimum,"steps":100}});
    }
    panic!("finite source admission did not finish under its actual requested minima");
}

#[test]
fn staged_constructor_observations_select_the_existing_operational_search() {
    let source=original("source:constructor",json!({"op":"const","value":{"op":"input","path":"/value"}}));
    let mut fit=observation("staged-fit",json!({}),json!(7),"fit");fit["executionInput"]=json!({"value":7});
    let candidate=acquire(json!({"operation":"cognition.acquire.start","corpus":[source],"observations":[fit]}));
    assert_eq!(candidate["phase"],"awaiting-assessment");
    assert_eq!(candidate["constructionStrategy"],"scope-directed-construction");
    let mut held=observation("staged-held",json!({}),json!([null,"unseen"]),"evaluation");held["executionInput"]=json!({"value":[null,"unseen"]});
    let assessed=acquire(json!({"operation":"cognition.acquire.assess","checkpoint":candidate["checkpoint"],"cases":[held]}));
    assert_eq!(assessed["assessment"]["passed"],true);
    assert_eq!(assessed["objectiveComplete"],false);
}

#[test]
fn newly_observed_staged_behavior_switches_strategy_with_the_same_original_source() {
    let body=json!({"op":"input","path":"/value"});
    let source=original("source:existing-constructor",json!({"op":"const","value":body}));
    let first=acquire(json!({"operation":"cognition.acquire.start","corpus":[source],
        "observations":[observation("first-direct",json!({}),body,"fit")]}));
    assert_eq!(first["phase"],"awaiting-assessment");
    assert_eq!(first["constructionStrategy"],"behavioral-composition");
    let old_cursor=first["checkpoint"]["state"]["inductionCursor"].clone();
    let mut staged=observation("later-staged",json!({}),json!(7),"fit");
    staged["executionInput"]=json!({"value":7});
    let next=dispatch_host(json!({"operation":"cognition.acquire.observe","checkpoint":first["checkpoint"],"observations":[staged]})).unwrap();
    assert_eq!(next["constructionStrategy"],"scope-directed-construction");
    assert_eq!(next["checkpoint"]["state"]["inductionCursor"],old_cursor);
    assert_eq!(next["checkpoint"]["state"]["observations"].as_array().unwrap().len(),2);
    let candidate=acquire(json!({"operation":"cognition.acquire.resume","checkpoint":next["checkpoint"]}));
    assert_eq!(candidate["phase"],"awaiting-assessment");
    let mut held=observation("later-independent",json!({}),json!([false,"λ",null]),"evaluation");
    held["executionInput"]=json!({"value":[false,"λ",null]});
    let assessed=acquire(json!({"operation":"cognition.acquire.assess","checkpoint":candidate["checkpoint"],"cases":[held]}));
    assert_eq!(assessed["assessment"]["passed"],true);
    assert_eq!(assessed["checkpoint"]["state"]["inductionCursor"],old_cursor);
}

#[test]
fn legacy_frontier_migration_preserves_every_retained_node_and_execution() {
    let g=grammar(json!([original("source:add",json!({"op":"integer","operator":"add","args":[{"op":"input","path":"/x"},{"op":"input","path":"/y"}]}))]),None);
    let first=dispatch_host(json!({"operation":"cognition.engineering.construct","grammar":g,
        "observations":[observation("sum",json!({"x":2,"y":3}),json!(5),"fit")],"grant":{"steps":2,"memoryBytes":536870912}})).unwrap();
    let mut old=first["checkpoint"]["state"].clone();
    old.as_object_mut().unwrap().remove("priorityProfile");
    old.as_object_mut().unwrap().remove("absoluteTolerances");
    let mut legacy=serde_json::Map::new();
    for nodes in old["frontier"].as_object().unwrap().values() {
        for node in nodes.as_array().unwrap() {
            let key=node["cost"].as_u64().unwrap().to_string();
            legacy.entry(key).or_insert_with(||json!([])).as_array_mut().unwrap().push(node.clone());
        }
    }
    old["frontier"]=Value::Object(legacy);
    let digest=asterion_store::operative::digest("control.engineering.search-checkpoint",&old).unwrap();
    let resumed=construct(json!({"operation":"cognition.engineering.resume","checkpoint":{"state":old,"digest":digest}}));
    assert_eq!(resumed["state"],"candidate");
    assert_eq!(resumed["checkpoint"]["state"]["priorityProfile"],1);
    assert_eq!(resumed["searchOrdering"]["frontierPrunedByHeuristic"],false);
    for seen in old["seen"].as_array().unwrap() {
        assert!(resumed["checkpoint"]["state"]["seen"].as_array().unwrap().contains(seen));
    }
    assert!(resumed["checkpoint"]["state"]["nativeSteps"].as_u64().unwrap()>=old["nativeSteps"].as_u64().unwrap());
}
