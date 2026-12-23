//! Backward capability requirements are checked against separately specified
//! causal chains and the independent existing forward transition verifier.
use control_intelligence::{dispatch,dispatch_host};
use serde_json::{json,Value};
fn atom(p:&str,x:Value)->Value{json!({"predicate":p,"arguments":[x],"negative":false})}
fn operator(id:&str,pre:&[&str],add:&[&str],delete:&[&str])->Value{
    json!({"id":id,"action":{"perform":id,"target":{"var":"x"}},"preconditions":pre.iter().map(|p|atom(p,json!({"var":"x"}))).collect::<Vec<_>>(),
        "add":add.iter().map(|p|atom(p,json!({"var":"x"}))).collect::<Vec<_>>(),"delete":delete.iter().map(|p|atom(p,json!({"var":"x"}))).collect::<Vec<_>>(),"sources":[format!("transition/original/{id}")]})
}
fn request(calibrated:bool)->Value{
    let mut initial=vec![atom("ready",json!("specimen"))];if calibrated{initial.push(atom("calibrated",json!("specimen")));}
    json!({"operation":"cognition.plan.regress","initial":initial,"goal":[atom("approved",json!("specimen"))],
        "operators":[operator("measure",&["ready"],&["measured"],&[]),operator("approve",&["measured","calibrated"],&["approved"],&[])]})
}
#[test]
fn a_missing_prerequisite_yields_an_exact_source_backed_acquisition_plan(){
    let out=dispatch(request(false)).unwrap();assert_eq!(out["complete"],true);assert_eq!(out["objectiveComplete"],false);
    let selected=&out["alternatives"][0];assert_eq!(selected["requirements"],json!([{"atom":atom("calibrated",json!("specimen")),"kind":"observe-precondition"}]));
    let actions=selected["actions"].as_array().unwrap();assert_eq!(actions.len(),2);assert_eq!(actions[0]["operator"],"measure");assert_eq!(actions[1]["operator"],"approve");
    assert_eq!(actions[1]["sources"],json!(["transition/original/approve"]));assert_eq!(selected["forwardVerified"],false);assert_eq!(selected["hypothesesAreFacts"],false);
}
#[test]
fn a_fully_grounded_regressed_chain_must_pass_original_forward_replay(){
    let input=request(true);let out=dispatch(input.clone()).unwrap();let candidate=out["alternatives"].as_array().unwrap().iter().find(|r|r["forwardVerified"]==true).expect("the independent chain is executable");
    let proof=dispatch(json!({"operation":"cognition.plan.verify","initial":input["initial"],"goal":input["goal"],"operators":input["operators"],"plan":candidate["verifiedPlan"]})).unwrap();
    assert_eq!(proof["verified"],true);assert_eq!(proof["executionObserved"],false);assert_eq!(candidate["requirements"],json!([]));assert_eq!(candidate["verifiedPlan"].as_array().unwrap().len(),2);
}
#[test]
fn delete_threats_do_not_produce_a_falsely_verified_joint_goal(){
    let out=dispatch(json!({"operation":"cognition.plan.regress","initial":[atom("ready",json!("document"))],"goal":[atom("signed",json!("document")),atom("staged",json!("document"))],
        "operators":[operator("sign",&["ready"],&["signed"],&["staged"]),operator("stage",&["ready"],&["staged"],&["signed"])]})).unwrap();
    assert_eq!(out["complete"],true);assert!(!out["alternatives"].as_array().unwrap().iter().any(|a|a["forwardVerified"]==true));assert_eq!(out["hostAuthorityGranted"],false);
}
#[test]
fn regression_renews_each_cursor_without_repeating_completed_candidates(){
    let expected=dispatch(request(false)).unwrap();let mut q=request(false);q["workGrant"]=json!(1);q["memoryBytes"]=json!(1);
    let suspended=dispatch(q).unwrap();assert_eq!(suspended["state"],"suspended");assert_eq!(suspended["progress"]["workTotal"],0);
    let mut cp=suspended["checkpoint"].clone();
    for _ in 0..2000{let r=dispatch_host(json!({"operation":"cognition.plan.regress","checkpoint":cp,"workGrant":1})).unwrap();assert!(r["progress"]["workThisGrant"].as_u64().unwrap()<=1);
        if r["complete"]==true{assert_eq!(r["alternatives"],expected["alternatives"]);assert_eq!(r["progress"]["workTotal"],expected["progress"]["workTotal"]);return;}cp=r["checkpoint"].clone();}
    panic!("finite regression fixture exceeded its test watchdog")
}
#[test]
fn alpha_conversion_preserves_distinct_roles_with_prefix_like_source_names(){
    let left=json!({"name":"left","values":[1,null]});let right=json!({"name":"right","values":[2,false]});
    let pair=|predicate:&str,x:Value,y:Value|json!({"predicate":predicate,"arguments":[x,y],"negative":false});
    let x=json!({"var":"x"});let y=json!({"var":"@reg:0:x"});
    let input=json!({"operation":"cognition.plan.regress","initial":[pair("paired",left.clone(),right.clone())],
        "goal":[pair("resolved",left.clone(),right.clone())],"operators":[{"id":"relate","action":{"roles":[x,y]},
            "preconditions":[pair("paired",x.clone(),y.clone())],"add":[pair("resolved",x,y)],"delete":[],"sources":["original/transition"]}]});
    let out=dispatch(input.clone()).unwrap();assert_eq!(out["complete"],true);
    let candidate=out["alternatives"].as_array().unwrap().iter().find(|row|row["forwardVerified"]==true)
        .expect("a legal variable spelling must not collapse unequal source roles");
    assert_eq!(candidate["actions"][0]["action"],json!({"roles":[left,right]}));
    assert_eq!(candidate["actions"][0]["bindings"]["x"],left);assert_eq!(candidate["actions"][0]["bindings"]["@reg:0:x"],right);
    let verification=dispatch(json!({"operation":"cognition.plan.verify","initial":input["initial"],"goal":input["goal"],
        "operators":input["operators"],"plan":candidate["verifiedPlan"]})).unwrap();
    assert_eq!(verification["verified"],true);assert_eq!(verification["executionObserved"],false);
}

#[test]
fn separate_missing_goals_are_not_prerequisites_of_unrelated_transition_instances(){
    let existing=|x:Value|atom("indexed",x);
    let first=json!("first");let second=json!("second");
    let out=dispatch(json!({"operation":"cognition.plan.regress","initial":[existing(first.clone()),existing(second.clone())],
        "goal":[atom("completed",first.clone()),atom("completed",second.clone())],
        "operators":[operator("complete",&["indexed","available"],&["completed"],&[])]})).unwrap();
    assert_eq!(out["complete"],true);
    let alternatives=out["alternatives"].as_array().unwrap();
    let best=&alternatives[0];assert_eq!(best["actions"].as_array().unwrap().len(),2);
    let requirements=best["requirements"].as_array().unwrap();
    assert_eq!(requirements.len(),2);
    for subject in [first.clone(),second.clone()]{
        assert!(requirements.contains(&json!({"atom":atom("available",subject),"kind":"observe-precondition"})));
    }
    let partials=alternatives.iter().filter(|r|r["actions"].as_array().unwrap().len()==1).collect::<Vec<_>>();
    assert!(!partials.is_empty());
    for row in partials{
        let unmet=row["requirements"].as_array().unwrap().iter().find(|r|r["atom"]["predicate"]=="completed").unwrap();
        assert_eq!(unmet["kind"],"acquire-transition-or-observation");
    }
}
