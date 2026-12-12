//! Scope checks with source variable names chosen independently of the engine.
use control_intelligence::{dispatch,cognition::semantic::{substitute,Bindings}};
use serde_json::{json,Value};
fn atom(predicate:&str,arguments:Value)->Value{json!({"predicate":predicate,"arguments":arguments,"negative":false})}
fn evidence(second:&str)->(Value,Value){
    let facts=json!([{"id":"pair","atom":atom("paired",json!(["left","right"])),"epistemic":"observed","sources":["measurement/original"]}]);
    let rules=json!([{"id":"relation","premises":[atom("paired",json!([{"var":"x"},{"var":second}]))],
        "conclusion":atom("resolved",json!([{"var":"x"},{"var":second}])),"sources":["relation/original"],"epistemic":"trusted"}]);
    (facts,rules)
}
#[test]
fn standardized_rule_keys_never_collapse_distinct_source_roles(){
    let(facts,rules)=evidence("x@1");let query=atom("resolved",json!(["left","right"]));
    let forward=dispatch(json!({"operation":"cognition.semantic.reason","facts":facts,"rules":rules,"query":query})).unwrap();
    assert_eq!(forward["query"]["status"],"supported");
    let out=dispatch(json!({"operation":"cognition.semantic.abduce","facts":facts,"rules":rules,"query":query})).unwrap();
    assert_eq!(out["complete"],true);
    let proof=out["explanations"].as_array().unwrap().iter().find(|row|row["assumptions"]==json!([]))
        .expect("the observed unequal pair and original rule require no missing evidence");
    assert_eq!(proof["rules"],json!(["relation"]));assert_eq!(proof["sources"],json!(["measurement/original","relation/original"]));
    assert_eq!(out["hypothesesAreFacts"],false);
}
#[test]
fn fresh_rule_variables_do_not_capture_query_bindings_or_prior_assumptions(){
    let(facts,rules)=evidence("y");let query=atom("resolved",json!(["left",{"var":"x@1"}]));
    let out=dispatch(json!({"operation":"cognition.semantic.abduce","facts":facts,"rules":rules,"query":query})).unwrap();
    let proof=out["explanations"].as_array().unwrap().iter().find(|row|row["assumptions"]==json!([])).expect("the query variable can bind the unequal second role");
    let bindings:Bindings=serde_json::from_value(proof["bindings"].clone()).unwrap();
    assert_eq!(substitute(&json!({"var":"x@1"}),&bindings).unwrap(),json!("right"));
    let unknown=atom("unobserved",json!([{"var":"x@2"}]));
    let conjunction=dispatch(json!({"operation":"cognition.semantic.abduce","facts":facts,"rules":rules,
        "query":[unknown,atom("resolved",json!(["left","right"]))]})).unwrap();
    let conditional=conjunction["explanations"].as_array().unwrap().iter().find(|row|row["rules"]==json!(["relation"]))
        .expect("the resolved conjunct has the original observed support");
    assert_eq!(conditional["assumptions"],json!([unknown]),"later rule use must not invent a value for an unrelated earlier unknown");
    let bindings:Bindings=serde_json::from_value(conditional["bindings"].clone()).unwrap();
    assert_eq!(substitute(&json!({"var":"x@2"}),&bindings).unwrap(),json!({"var":"x@2"}));
    assert_eq!(conditional["established"],false);
}
#[test]
fn analogical_pattern_scope_cannot_invent_a_missing_input_role(){
    let examples=json!([
        {"id":"one","source":"source/one","from":{"first":"A","second":"B"},"to":{"root":"A","dependent":"B"}},
        {"id":"two","source":"source/two","from":{"first":"X","second":"Y"},"to":{"root":"X","dependent":"Y"}}
    ]);
    let out=dispatch(json!({"operation":"cognition.semantic.analogy","examples":examples,
        "input":{"first":"fixed","second":{"var":"v0"}}})).unwrap();
    assert_eq!(out["state"],"underdetermined");assert_eq!(out["proposal"],json!({"root":"fixed","dependent":{"var":"v0"}}));
    assert_eq!(out["missingVariables"],json!(["v0"]));assert_eq!(out["epistemic"],"hypothesis");
    let grounded=dispatch(json!({"operation":"cognition.semantic.analogy","examples":examples,
        "input":{"first":"fixed","second":"independent"}})).unwrap();
    assert_eq!(grounded["proposal"],json!({"root":"fixed","dependent":"independent"}));
}
