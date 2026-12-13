use control_intelligence::cognition;
use serde_json::{json,Value};
use std::sync::atomic::AtomicBool;
fn call(q:Value)->Value{cognition::execute_cancelable(&q,&AtomicBool::new(false)).unwrap()}
fn model(id:&str,body:Value)->Value{json!({"id":id,"sourceRoots":[format!("mechanism:{id}")],"program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":body}})}
fn measured(id:&str,x:i64,y:f64)->Value{json!({"id":id,"sourceRoot":format!("sensor:{id}"),"input":{"x":x},"value":y,"standardDeviation":0.25,"kind":"observation"})}
fn finish(mut r:Value)->Value{for _ in 0..200{if r["computationComplete"]==true{return r;}r=call(json!({"operation":"cognition.science.resume","checkpoint":r["checkpoint"],"grant":{"modelTurns":2,"steps":2}}));}panic!("investigation did not finish")}
fn initial()->Value{finish(call(json!({"operation":"cognition.science.start","hypotheses":[model("linear",json!({"op":"input","path":"/x"})),model("constant",json!({"op":"const","value":1}))],"measurements":[measured("one",1,1.),measured("two",3,3.)]})))}
#[test]fn measurement_correction_reuses_program_execution_but_revises_posterior(){
    let old=initial();assert!(old["assessment"]["posterior"][0]["probability"].as_f64().unwrap()>0.99);
    let edited=call(json!({"operation":"cognition.science.revise","checkpoint":old["checkpoint"],"replaceMeasurements":[measured("two",3,1.)]}));
    assert_eq!(edited["predictionsAvailableForReuse"],4);
    let next=finish(edited);assert_eq!(next["receipt"]["totalModelRuns"],old["receipt"]["totalModelRuns"]);
    assert_eq!(next["receipt"]["cachedPredictionsReusedTotal"],4);
    assert!(next["assessment"]["posterior"][1]["probability"].as_f64().unwrap()>0.99);
}
#[test]fn source_retraction_and_new_hypothesis_preserve_only_live_cached_evidence(){
    let old=initial();let revised=call(json!({"operation":"cognition.science.revise","checkpoint":old["checkpoint"],"removeSources":["sensor:two"],
        "hypotheses":[model("twice",json!({"op":"arithmetic","operator":"mul","args":[{"op":"input","path":"/x"},{"op":"const","value":2}]}))]}));
    assert_eq!(revised["predictionsAvailableForReuse"],2);
    let next=finish(revised);assert_eq!(next["receipt"]["totalModelRuns"],5);
    assert_eq!(next["assessment"]["measurementsProcessed"],1);
    let withdrawn=call(json!({"operation":"cognition.science.revise","checkpoint":next["checkpoint"],"removeSources":["mechanism:linear","mechanism:constant","mechanism:twice"]}));
    assert_eq!(withdrawn["state"],"needs-reacquisition");assert!(withdrawn["checkpoint"].is_null());
}
#[test]fn changed_inputs_execute_again_and_retracted_roots_cannot_be_reintroduced(){
    let old=initial();let next=finish(call(json!({"operation":"cognition.science.revise","checkpoint":old["checkpoint"],"replaceMeasurements":[measured("two",4,4.)]})));
    assert_eq!(next["receipt"]["totalModelRuns"],6);
    let q=json!({"operation":"cognition.science.revise","checkpoint":old["checkpoint"],"removeSources":["sensor:two"],"measurements":[measured("two",3,3.)]});
    assert!(cognition::execute_cancelable(&q,&AtomicBool::new(false)).unwrap_err().starts_with("E_SCOPE"));
}
