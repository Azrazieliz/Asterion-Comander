//! Bounded developmental experiments, not sealed qualification evidence.
use control_intelligence::{cognition, dispatch, dispatch_host};
use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;

fn program(body:Value)->Value{json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":body})}
fn mechanism(id:&str,p:Value,input:Value,output:&str)->Value{
    dispatch(json!({"operation":"cognition.development.mechanism.prepare","id":id,"program":p,
        "contract":{"inputTypes":input,"outputType":output},"sourceRoots":[format!("development:source/{id}")],"dependencies":[]})).unwrap()["mechanism"].clone()
}
fn integer(op:&str,amount:i64)->Value{program(json!({"op":"integer","operator":op,"args":[{"op":"input","path":"/x"},{"op":"const","value":amount}]}))}
fn case(id:&str,partition:&str,x:i64,output:Value)->Value{
    json!({"id":id,"sourceRoot":format!("development:fresh/{id}"),"partition":partition,"input":{"x":x},"output":output})
}
fn quality()->Value{json!({"schema":"asterion.control.quality-contract/1","capability":"integer-response",
    "criteria":[{"id":"answer","kind":"exact","actualPointer":"","expectedPointer":"","hard":true},
                {"id":"output-type","kind":"type","actualPointer":"","valueType":"integer","hard":true}]})}
fn request()->Value{
    json!({"operation":"cognition.development.compare","baseline":"baseline",
        "mechanisms":[mechanism("baseline",integer("add",1),json!({"/x":"integer"}),"integer"),
            mechanism("candidate",integer("mul",2),json!({"/x":"integer"}),"integer"),
            mechanism("regression",program(json!({"op":"const","value":6})),json!({"/x":"integer"}),"integer")],
        "cases":[case("retain","retention",1,json!(2)),case("novel","evaluation",3,json!(6))],
        "qualityContract":quality(),"contrasts":[{"id":"operator","reference":"baseline","intervention":"candidate",
            "hypothesis":"expression-relation","changedPaths":["/program/body/operator","/program/body/args/1/value"]}]})
}
fn finish(mut q:Value,step:u64)->Value{
    q["grant"]=json!({"steps":step,"candidateTurns":64,"executionSteps":128,"memoryBytes":134217728});
    for _ in 0..300{
        let r=dispatch_host(q).unwrap();
        let spent=r["receipt"]["nativeStepsThisGrant"].as_u64().unwrap()+r["receipt"]["measurementWorkThisGrant"].as_u64().unwrap();
        if r["complete"]==true{return r;}
        assert_eq!(r["state"],"suspended","{r}");
        let next=step.max(r["blocker"]["minimumWork"].as_u64().unwrap_or(step));
        // A larger explicitly renewable grant is necessary for an indivisible
        // frozen-value measurement. The completed VM work is not restarted.
        assert!(spent<=step||r["receipt"]["nativeStepsThisGrant"]==0,"{r}");
        q=json!({"operation":"cognition.development.compare.resume","checkpoint":r["checkpoint"],
            "grant":{"steps":next,"candidateTurns":64,"executionSteps":128,"memoryBytes":134217728}});
    }panic!("bounded developmental watchdog");
}
fn alternative<'a>(r:&'a Value,id:&str)->&'a Value{
    r["assessment"]["alternatives"].as_array().unwrap().iter().find(|row|row["id"]==id).unwrap()
}

#[test]
fn actual_outputs_support_scoped_intervention_but_never_self_qualification(){
    let result=finish(request(),100000);
    let candidate=alternative(&result,"candidate");
    assert_eq!(candidate["candidateReviewRecommended"],true,"{result}");
    assert_eq!(candidate["comparison"]["observedImprovements"][0]["observation"],"novel");
    assert_eq!(alternative(&result,"regression")["candidateReviewRecommended"],false);
    assert_eq!(alternative(&result,"regression")["comparison"]["retentionPassed"],false);
    assert_eq!(result["assessment"]["hypotheses"][0]["status"],"supported-scoped-intervention");
    assert_eq!(result["assessment"]["hypotheses"][0]["causeEstablished"],false);
    assert_eq!(result["independentQualification"],false);assert_eq!(result["activationAuthorized"],false);
    let diagnosed=dispatch_host(json!({"operation":"cognition.development.diagnose","checkpoint":result["checkpoint"]})).unwrap();
    assert_eq!(diagnosed["assessment"],result["assessment"]);
    assert_eq!(diagnosed["receipt"]["nativeStepsThisGrant"],0);
    assert!(dispatch_host(json!({"operation":"cognition.development.diagnose","checkpoint":result["checkpoint"],"scores":{"all":1}}))
        .unwrap_err().contains("only consumes"));
}

#[test]
fn numerical_gain_cannot_compensate_for_hard_type_or_retention_failure(){
    let make=|id:&str,number:f64,label:Value|mechanism(id,program(json!({"op":"record","fields":{
        "value":{"op":"const","value":number},"label":{"op":"const","value":label}}})),json!({"/x":"integer"}),"object");
    let q=json!({"operation":"cognition.development.compare","baseline":"old","mechanisms":[
        make("old",0.8,json!("stable")),make("better",0.99,json!("stable")),make("broken",1.0,json!(99))],
        "cases":[case("numeric-retain","retention",1,json!({"value":1.0,"label":"stable"})),
            case("numeric-new","evaluation",2,json!({"value":1.0,"label":"stable"}))],
        "qualityContract":{"schema":"asterion.control.quality-contract/1","capability":"typed-numeric-response","criteria":[
            {"id":"label","kind":"exact","actualPointer":"/label","expectedPointer":"/label","hard":true},
            {"id":"accuracy","kind":"numeric","actualPointer":"/value","expectedPointer":"/value","absoluteTolerance":0.05,"minimumGain":0.01,"hard":true},
            {"id":"valid-range","kind":"range","actualPointer":"/value","minimum":0.0,"maximum":1.0,"hard":true}]}});
    let r=finish(q,100000);
    assert_eq!(alternative(&r,"better")["candidateReviewRecommended"],true);
    assert_eq!(alternative(&r,"broken")["candidateReviewRecommended"],false);
    assert_eq!(alternative(&r,"broken")["comparison"]["allHardRequirementsPassed"],false);
    assert!(alternative(&r,"broken")["comparison"]["observedImprovements"].as_array().unwrap().iter().any(|v|v["dimension"]=="accuracy"));
    assert_eq!(r["assessment"]["alternatives"][0]["comparison"]["weightedAggregateScore"],false);
}

#[test]
fn downstream_runs_actual_producer_and_recursive_existing_consumer_with_absence_control(){
    // Both producer and consumer own a function named transform. Their scopes
    // and root inputs must survive composition without accidental shadowing.
    let p=|op:&str|json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1",
        "functions":{"transform":{"parameters":["x"],"body":{"op":"integer","operator":op,
            "args":[{"op":"var","name":"x"},{"op":"const","value":2}]}}},
        "body":{"op":"call","name":"transform","args":[{"op":"input","path":"/x"}]}});
    let consumer=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":{
        "transform":{"parameters":["remaining"],"body":{"op":"if","condition":{"op":"compare","operator":"eq","args":[{"op":"var","name":"remaining"},{"op":"const","value":0}]},
            "then":{"op":"input","path":"/mechanism"},"else":{"op":"integer","operator":"add","args":[{"op":"const","value":10},
                {"op":"call","name":"transform","args":[{"op":"integer","operator":"sub","args":[{"op":"var","name":"remaining"},{"op":"const","value":1}]}]}]}}}},
        "body":{"op":"call","name":"transform","args":[{"op":"const","value":2}]}});
    let q=json!({"operation":"cognition.development.compare","baseline":"old","mechanisms":[
        mechanism("old",p("add"),json!({"/x":"integer"}),"integer"),mechanism("new",p("mul"),json!({"/x":"integer"}),"integer")],
        "cases":[case("consumer-retain","retention",2,json!(24)),case("consumer-novel","evaluation",5,json!(30))],
        "qualityContract":quality(),"downstream":{"consumer":mechanism("consumer",consumer,json!({"/mechanism":"integer"}),"integer"),
            "inputSlot":"/mechanism","withoutValue":0}});
    let r=finish(q,100000);
    assert_eq!(alternative(&r,"new")["candidateReviewRecommended"],true,"{r}");
    assert_eq!(r["measurements"][3]["actual"],30);
    assert_eq!(alternative(&r,"without")["comparison"]["allHardRequirementsPassed"],false);
    assert_eq!(r["assessment"]["downstream"]["candidateExecution"],"one eager real producer call before completed consumer output");
    assert_eq!(r["assessment"]["downstream"]["withoutArm"],true);
    let state=&r["checkpoint"]["state"]["compiled"][1]["program"];
    assert_eq!(state["body"]["op"],"let");
    assert!(state["functions"].as_object().unwrap().keys().any(|name|name.starts_with("development_consumer_")));
}

#[test]
fn all_producer_consumer_and_transitive_roots_are_excluded_and_controls_are_actual(){
    let mut q=request();q["cases"][0]["sourceRoot"]=json!("development:source/regression");
    assert!(dispatch(q).unwrap_err().contains("disjoint"));
    let mut q=request();q["contrasts"][0]["changedPaths"]=json!(["/program/body/operator"]);
    assert!(dispatch(q).unwrap_err().contains("outside its frozen controls"));
    let mut q=request();q["mechanisms"][1]["program"]["body"]["args"][1]["value"]=json!(7);
    assert!(dispatch(q).unwrap_err().contains("INTEGRITY"));
    let mut q=request();q["mechanisms"][1]["contract"]["inputTypes"]["/x"]=json!("string");
    // Reprepare the changed contract so the cross-mechanism check, rather than
    // simple content corruption, owns the rejection.
    let mut prepare=q["mechanisms"][1].clone();prepare["operation"]=json!("cognition.development.mechanism.prepare");
    q["mechanisms"][1]=dispatch(prepare).unwrap()["mechanism"].clone();
    assert!(dispatch(q).unwrap_err().contains("interpretation"));
}

#[test]
fn cancellation_and_slicing_preserve_exact_completed_work_and_reject_untrusted_resume(){
    let stopped=cognition::execute_cancelable(&request(),&AtomicBool::new(true)).unwrap();
    assert_eq!(stopped["state"],"suspended");assert_eq!(stopped["receipt"]["nativeStepsTotal"],0);
    let full=finish(request(),100000);
    let resumed=finish(json!({"operation":"cognition.development.compare.resume","checkpoint":stopped["checkpoint"]}),32);
    assert_eq!(full["assessment"],resumed["assessment"]);
    let meaning=|r:&Value|r["measurements"].as_array().unwrap().iter().map(|row|json!({"implementation":row["implementation"],
        "case":row["observation"],"actual":row["actual"],"dimensions":row["dimensions"],"outputDigest":row["outputDigest"]})).collect::<Vec<_>>();
    assert_eq!(meaning(&full),meaning(&resumed));
    assert_eq!(full["receipt"]["nativeStepsTotal"],resumed["receipt"]["nativeStepsTotal"]);
    assert!(dispatch(json!({"operation":"cognition.development.compare.resume","checkpoint":full["checkpoint"]})).unwrap_err().contains("authenticated host"));
    let mut cp=full["checkpoint"].clone();cp["state"]["scope"]["cases"][0]["output"]=json!(999);
    assert!(dispatch_host(json!({"operation":"cognition.development.diagnose","checkpoint":cp})).unwrap_err().contains("INTEGRITY"));
    assert!(dispatch_host(json!({"operation":"cognition.development.compare.resume","checkpoint":full["checkpoint"],"cases":[]}))
        .unwrap_err().contains("frozen"));
}

#[test]
fn failures_remain_in_denominator_and_an_uninformative_comparison_stays_inconclusive(){
    let baseline=mechanism("baseline",integer("add",1),json!({"/x":"integer"}),"integer");
    let duplicate=mechanism("duplicate",integer("add",1),json!({"/x":"integer"}),"integer");
    let failure=mechanism("failure",program(json!({"op":"integer","operator":"div","args":[{"op":"input","path":"/x"},{"op":"const","value":0}]})),json!({"/x":"integer"}),"integer");
    let mut q=request();q["mechanisms"]=json!([baseline,duplicate,failure]);q["contrasts"]=json!([]);
    let r=finish(q,100000);
    assert_eq!(alternative(&r,"duplicate")["candidateReviewRecommended"],false);
    assert_eq!(alternative(&r,"failure")["comparison"]["executionComplete"],false);
    assert_eq!(alternative(&r,"failure")["comparison"]["casesRequired"],2);
    assert_eq!(alternative(&r,"failure")["comparison"]["casesObserved"],2);
    assert_eq!(r["assessment"]["causesEstablished"],false);
}

#[test]
fn adjacent_large_integers_and_rational_residuals_never_collapse_through_binary64(){
    let before=9_007_199_254_740_992u64;let expected=before+1;
    for rational in [false,true]{
        let value=|n:u64|if rational{json!({"numerator":n,"denominator":3})}else{json!(n)};
        let ty=if rational{"object"}else{"integer"};
        let q=json!({"operation":"cognition.development.compare","baseline":"old","mechanisms":[
            mechanism("old",program(json!({"op":"const","value":value(before)})),json!({"/x":"integer"}),ty),
            mechanism("new",program(json!({"op":"const","value":value(expected)})),json!({"/x":"integer"}),ty)],
            "cases":[case("precision-retain","retention",0,value(expected)),case("precision-novel","evaluation",1,value(expected))],
            "qualityContract":{"schema":"asterion.control.quality-contract/1","capability":"exact-numeric-boundary","criteria":[
                {"id":"zero-error","kind":"numeric","actualPointer":"","expectedPointer":"","absoluteTolerance":0,"hard":true},
                {"id":"range","kind":"range","actualPointer":"","minimum":value(expected),"maximum":value(expected),"hard":true}]}});
        let r=finish(q,100000);
        assert_eq!(r["measurements"][0]["dimensions"][0]["passed"],false);
        assert_eq!(r["measurements"][0]["dimensions"][1]["passed"],false);
        assert_eq!(r["measurements"][0]["dimensions"][0]["absoluteErrorExact"],
            json!({"numerator":"1","denominator":if rational{"3"}else{"1"}}));
        let measured=&r["measurements"][0]["dimensions"][0];
        assert!(measured["absoluteErrorApproximateDecimal"].is_string());
        assert_eq!(measured["allowanceApproximateDecimal"],"0");
        assert!(measured.get("absoluteError").is_none()&&measured.get("allowance").is_none());
        assert_eq!(serde_json::to_string(&measured["allowanceApproximateDecimal"]).unwrap(),"\"0\"");
        assert_eq!(alternative(&r,"new")["candidateReviewRecommended"],true);
    }
}

#[test]
fn downstream_trace_output_contract_is_not_silently_removed(){
    let mut q=request();q["contrasts"]=json!([]);
    let mut p=program(json!({"op":"input","path":"/mechanism"}));p["returnTrace"]=json!(true);
    q["downstream"]=json!({"consumer":mechanism("traced",p,json!({"/mechanism":"integer"}),"object"),"inputSlot":"/mechanism"});
    assert!(dispatch(q).unwrap_err().contains("trace-returning"));
}

#[test]
fn downstream_slot_type_does_not_confer_unit_or_representation_correspondence(){
    let mut q=request();q["contrasts"]=json!([]);
    for m in q["mechanisms"].as_array_mut().unwrap(){
        m["contract"]["semantics"]=json!({"output":{"unit":"metres"}});
        let mut prepare=m.clone();prepare["operation"]=json!("cognition.development.mechanism.prepare");
        *m=dispatch(prepare).unwrap()["mechanism"].clone();
    }
    let mut consumer=mechanism("unit-sensitive",program(json!({"op":"input","path":"/mechanism"})),json!({"/mechanism":"integer"}),"integer");
    consumer["contract"]["semantics"]=json!({"inputs":{"/mechanism":{"unit":"seconds"}}});
    consumer["operation"]=json!("cognition.development.mechanism.prepare");
    let consumer=dispatch(consumer).unwrap()["mechanism"].clone();
    q["downstream"]=json!({"consumer":consumer,"inputSlot":"/mechanism"});
    assert!(dispatch(q).unwrap_err().contains("slot meaning"));
}

#[test]
fn retention_residual_growth_is_reported_even_inside_a_passing_tolerance(){
    let q=json!({"operation":"cognition.development.compare","baseline":"old","mechanisms":[
        mechanism("old",program(json!({"op":"input","path":"/x"})),json!({"/x":"integer"}),"integer"),
        mechanism("new",program(json!({"op":"const","value":1})),json!({"/x":"integer"}),"integer")],
        "cases":[case("tolerated-retain","retention",0,json!(0)),case("numeric-gain","evaluation",3,json!(1))],
        "qualityContract":{"schema":"asterion.control.quality-contract/1","capability":"residual-retention","criteria":[
            {"id":"accuracy","kind":"numeric","actualPointer":"","expectedPointer":"","absoluteTolerance":2,"hard":true}]}});
    let r=finish(q,100000);let result=alternative(&r,"new");
    assert_eq!(result["comparison"]["allHardRequirementsPassed"],true);
    assert_eq!(result["comparison"]["retentionPassed"],false);
    assert_eq!(result["candidateReviewRecommended"],false);
    assert_eq!(result["comparison"]["observedRegressions"][0]["observation"],"tolerated-retain");
}
