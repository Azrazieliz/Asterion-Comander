use control_intelligence::cognition;
use serde_json::{json,Value};
use std::sync::atomic::AtomicBool;
fn program(body:Value)->Value{json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":body})}
fn request()->Value{
    let input=json!({"op":"input","path":"/x"});
    json!({"operation":"cognition.engineering.compare","baseline":"baseline","candidates":[
        {"id":"baseline","program":program(json!({"op":"integer","operator":"add","args":[input,{"op":"const","value":1}]})),"trainingRoots":["construction:base"]},
        {"id":"repair","program":program(json!({"op":"integer","operator":"mul","args":[input,{"op":"const","value":2}]})),"trainingRoots":["construction:repair"],"origin":{"kind":"externally-authored"}},
        {"id":"regression","program":program(json!({"op":"const","value":6})),"trainingRoots":["construction:other"]}],
        "cases":[{"id":"retain","sourceRoot":"check:retained","partition":"retention","input":{"x":1},"output":2},
                 {"id":"novel","sourceRoot":"check:novel","partition":"evaluation","input":{"x":3},"output":6}]})
}
#[test]fn comparison_retains_denominator_rejects_regressions_and_does_not_promote(){
    let cancel=AtomicBool::new(false);let mut q=request();q["grant"]=json!({"steps":2,"candidateTurns":3});
    let done=loop{let r=cognition::execute_cancelable(&q,&cancel).unwrap();assert!(r["receipt"]["nativeStepsThisGrant"].as_u64().unwrap()<=2);
        if r["complete"]==true{break r;}q=json!({"operation":"cognition.engineering.compare.resume","checkpoint":r["checkpoint"],"grant":{"steps":2,"candidateTurns":3}});};
    assert_eq!(done["assessment"]["recommendedForReview"],"repair","{}",done["assessment"]);
    assert_eq!(done["assessment"]["alternatives"][1]["observedImprovements"],json!(["novel"]));
    assert_eq!(done["assessment"]["alternatives"][2]["observedRegressions"],json!(["retain"]));
    assert_eq!(done["activationAuthorized"],false);assert_eq!(done["assessment"]["autonomousSelfImprovementDemonstrated"],false);
}
#[test]fn floating_output_is_not_silently_substituted_for_an_exact_integer_contract(){
    let mut q=request();q["candidates"][1]["program"]["body"]["op"]=json!("arithmetic");
    let done=loop{let r=cognition::execute_cancelable(&q,&AtomicBool::new(false)).unwrap();
        if r["complete"]==true{break r;}q=json!({"operation":"cognition.engineering.compare.resume","checkpoint":r["checkpoint"]});};
    assert_eq!(done["assessment"]["alternatives"][1]["eligibleForIndependentPromotionReview"],false);
    assert_eq!(done["assessment"]["alternatives"][1]["observedRegressions"],json!(["retain"]));
}
#[test]fn every_competitors_training_sources_are_excluded_from_comparison(){
    let mut q=request();q["cases"][0]["sourceRoot"]=json!("construction:repair");
    assert!(cognition::execute_cancelable(&q,&AtomicBool::new(false)).unwrap_err().starts_with("E_SCOPE"));
}
#[test]fn interrupted_comparison_resumes_and_pinned_evidence_cannot_change(){
    let r=cognition::execute_cancelable(&request(),&AtomicBool::new(true)).unwrap();assert_eq!(r["state"],"suspended");
    assert_eq!(r["receipt"]["implementationsCompleted"],0);
    let mut q=json!({"operation":"cognition.engineering.compare.resume","checkpoint":r["checkpoint"]});
    q["checkpoint"]["state"]["cases"][0]["output"]=json!(99);
    assert!(cognition::execute_cancelable(&q,&AtomicBool::new(false)).unwrap_err().starts_with("E_INTEGRITY"));
}
