//! Connected developmental transaction; observations are new fixtures and
//! candidate programs are constructed by Control. This cannot activate them.
use control_intelligence::{cognition,dispatch,dispatch_host};
use serde_json::{json,Value};
use std::sync::atomic::AtomicBool;

fn grant()->Value{json!({"steps":4096,"executionSteps":1024,"candidateTurns":64,"primitiveWork":1000000,"memoryBytes":134217728})}
fn program(body:Value)->Value{json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":body})}
fn contract()->Value{json!({"inputTypes":{"/x":"integer","/y":"integer"},"outputType":"integer","domain":"bounded developmental allocation arithmetic"})}
fn grammar(op:&str)->Value{
    dispatch(json!({"operation":"cognition.engineering.acquire","start":"integer","corpus":[{
        "sourceRoot":format!("campaign:original/{op}"),"inputTypes":contract()["inputTypes"],
        "program":program(json!({"op":"integer","operator":op,"args":[{"op":"input","path":"/x"},{"op":"input","path":"/y"}]}))}]})).unwrap()["grammar"].clone()
}
fn fit(id:&str,x:i64,y:i64,output:i64)->Value{
    json!({"id":id,"sourceRoot":format!("campaign:fit/{id}"),"input":{"x":x,"y":y},"output":output,"partition":"fit"})
}
fn discover(mut q:Value)->Value{
    for _ in 0..300{
        let r=dispatch_host(q).unwrap();if r["state"]=="candidate"{return r;}
        assert_eq!(r["state"],"suspended","{r}");
        assert!(matches!(r["blocker"]["kind"].as_str(),Some("renewable-work-grant"|"renewable-step-grant")),"{}",r["blocker"]);
        q=json!({"operation":"cognition.development.discover.resume","checkpoint":r["checkpoint"],"grant":grant()});
    }panic!("bounded connected developmental watchdog");
}
fn prepare(id:&str,body:Value,c:Value)->Value{
    dispatch(json!({"operation":"cognition.development.mechanism.prepare","id":id,"program":program(body),
        "contract":c,"sourceRoots":[format!("campaign:external-source/{id}")],"dependencies":[],"grant":grant()})).unwrap()["mechanism"].clone()
}
fn evaluate_case(id:&str,partition:&str,x:i64,y:i64,capacity:i64,allocated:i64)->Value{
    json!({"id":id,"sourceRoot":format!("campaign:frozen-independent-authorship/{id}"),"partition":partition,
        "input":{"x":x,"y":y,"capacity":capacity},"output":{"allocated":allocated,"remaining":capacity-allocated}})
}
fn finish_comparison(mut q:Value)->Value{
    for _ in 0..300{
        let r=dispatch_host(q).unwrap();if r["complete"]==true{return r;}
        assert_eq!(r["state"],"suspended","{r}");
        let mut g=grant();g["steps"]=json!(4096u64.max(r["blocker"]["minimumWork"].as_u64().unwrap_or(0)));
        q=json!({"operation":"cognition.development.compare.resume","checkpoint":r["checkpoint"],"grant":g});
    }panic!("bounded connected comparison watchdog");
}
fn alternative<'a>(r:&'a Value,id:&str)->&'a Value{
    r["assessment"]["alternatives"].as_array().unwrap().iter().find(|r|r["id"]==id).unwrap()
}

#[test]
fn discovered_capacity_flows_through_real_consumer_diagnosis_retention_and_review() {
    // Neither fitted target program is supplied as a completed input. The first
    // source contains binary multiplication; the second contains only addition.
    let first=discover(json!({"operation":"cognition.development.discover","grammar":grammar("mul"),"contract":contract(),
        "observations":[fit("square-a",2,7,4),fit("square-b",3,2,9),fit("square-c",-4,9,16)],"grant":grant()}));
    let retained=dispatch_host(json!({"operation":"cognition.development.reuse","checkpoint":first["checkpoint"],"grant":grant()})).unwrap();
    let second=discover(json!({"operation":"cognition.development.discover.next","checkpoint":retained["checkpoint"],
        "grammar":grammar("add"),"contract":contract(),
        "observations":[fit("total-a",2,1,5),fit("total-b",3,2,11),fit("total-c",-2,7,11)],"grant":grant()}));
    let candidate=second["mechanism"].clone();let candidate_id=candidate["id"].as_str().unwrap();
    assert!(candidate["sourceRoots"].as_array().unwrap().contains(&json!("campaign:fit/square-a")));
    assert_eq!(candidate["dependencies"].as_array().unwrap().len(),1);
    let mut execute=json!({"operation":"cognition.development.mechanism.execute","mechanism":candidate,
        "input":{"x":5,"y":1},"grant":grant()});
    let mut executed=None;
    for _ in 0..300{
        let r=dispatch_host(execute).unwrap();if r["complete"]==true{executed=Some(r);break;}
        assert_eq!(r["state"],"suspended","{r}");
        execute=json!({"operation":"cognition.development.mechanism.resume","checkpoint":r["checkpoint"],"grant":grant()});
    }
    let observed=executed.expect("bounded actual mechanism execution watchdog");
    assert_eq!(observed["result"],26);
    assert_eq!(observed["execution"]["dependencies"][0]["reached"],true);
    assert_eq!(observed["execution"]["dependencies"][0]["causalContribution"],"unmeasured");
    let baseline=prepare("retained-linear-baseline",json!({"op":"integer","operator":"add","args":[
        {"op":"input","path":"/x"},{"op":"input","path":"/y"}]}),contract());
    let regression=prepare("regression",json!({"op":"const","value":13}),contract());
    let failure=prepare("domain-failure",json!({"op":"integer","operator":"div","args":[
        {"op":"input","path":"/x"},{"op":"const","value":0}]}),contract());
    let consumer=prepare("allocation-consumer",json!({"op":"record","fields":{
        "allocated":{"op":"input","path":"/allocation"},"remaining":{"op":"integer","operator":"sub","args":[
            {"op":"input","path":"/capacity"},{"op":"input","path":"/allocation"}]}}}),
        json!({"inputTypes":{"/allocation":"integer","/capacity":"integer"},"outputType":"object"}));
    let comparison=json!({"operation":"cognition.development.compare","baseline":baseline["id"],
        "mechanisms":[baseline,candidate,regression,failure],
        "cases":[evaluate_case("retained-small-span","retention",1,2,12,3),
            evaluate_case("unfamiliar-three","evaluation",3,4,20,13),evaluate_case("unfamiliar-four","evaluation",4,1,40,17)],
        "qualityContract":{"schema":"asterion.control.quality-contract/1","capability":"allocation-and-remaining-budget","criteria":[
            {"id":"allocated","kind":"exact","actualPointer":"/allocated","expectedPointer":"/allocated","hard":true},
            {"id":"remaining","kind":"exact","actualPointer":"/remaining","expectedPointer":"/remaining","hard":true},
            {"id":"remaining-type","kind":"type","actualPointer":"/remaining","valueType":"integer","hard":true}]},
        "downstream":{"consumer":consumer,"inputSlot":"/allocation","withoutValue":0},
        "contrasts":[{"id":"discovered-relation","reference":baseline["id"],"intervention":candidate_id,
            "hypothesis":"additional acquired relation improves this consumer","changedPaths":["/program","/dependencies"]}],"grant":grant()});
    let interrupted=cognition::execute_cancelable(&comparison,&AtomicBool::new(true)).unwrap();
    assert_eq!(interrupted["state"],"suspended");assert_eq!(interrupted["receipt"]["nativeStepsTotal"],0);
    assert!(dispatch_host(json!({"operation":"cognition.development.review.prepare","checkpoint":interrupted["checkpoint"],
        "candidateId":candidate_id,"currentBaseline":baseline})).unwrap_err().starts_with("E_INCOMPLETE"));
    // Serialization is checkpoint byte recovery only. Host authentication is
    // independently required; this is not Android power-loss acceptance.
    let recovered:Value=serde_json::from_slice(&serde_json::to_vec(&interrupted["checkpoint"]).unwrap()).unwrap();
    assert!(dispatch(json!({"operation":"cognition.development.compare.resume","checkpoint":recovered,"grant":grant()}))
        .unwrap_err().contains("authenticated host"));
    let completed=finish_comparison(json!({"operation":"cognition.development.compare.resume","checkpoint":recovered,"grant":grant()}));
    assert_eq!(alternative(&completed,candidate_id)["candidateReviewRecommended"],true,"{completed}");
    assert_eq!(alternative(&completed,candidate_id)["comparison"]["retentionPassed"],true);
    assert_eq!(alternative(&completed,"regression")["comparison"]["retentionPassed"],false);
    assert_eq!(alternative(&completed,"domain-failure")["comparison"]["executionComplete"],false);
    assert_eq!(alternative(&completed,"domain-failure")["comparison"]["casesRequired"],3);
    assert_eq!(completed["assessment"]["hypotheses"][0]["causeEstablished"],false);
    let diagnosed=dispatch_host(json!({"operation":"cognition.development.diagnose","checkpoint":completed["checkpoint"],"grant":grant()})).unwrap();
    assert_eq!(diagnosed["assessment"],completed["assessment"]);
    assert_eq!(diagnosed["receipt"]["nativeStepsThisGrant"],0);
    let review=dispatch_host(json!({"operation":"cognition.development.review.prepare","checkpoint":completed["checkpoint"],
        "candidateId":candidate_id,"currentBaseline":baseline,"grant":grant()})).unwrap();
    assert_eq!(review["proposal"]["candidate"],candidate);
    assert_eq!(review["proposal"]["rollback"]["retainedPredecessor"],baseline);
    assert_eq!(review["proposal"]["freshIndependentEvidenceRequired"],true);
    assert_eq!(review["activationAuthorized"],false);
    for rejected in ["regression","domain-failure"]{
        assert!(dispatch_host(json!({"operation":"cognition.development.review.prepare","checkpoint":completed["checkpoint"],
            "candidateId":rejected,"currentBaseline":baseline,"grant":grant()})).unwrap_err().starts_with("E_QUALITY"));
    }
    let unavailable=prepare("unsupported",json!({"op":"integer","operator":"not-an-admitted-operator","args":[
        {"op":"input","path":"/x"},{"op":"const","value":1}]}),contract());
    let mut unsupported_scope=comparison.clone();unsupported_scope["mechanisms"]=json!([baseline,unavailable]);unsupported_scope["contrasts"]=json!([]);
    let unsupported=dispatch_host(unsupported_scope).unwrap();
    assert_eq!(unsupported["complete"],false,"unsupported execution must remain unresolved rather than disappear from the denominator");
    assert!(dispatch_host(json!({"operation":"cognition.development.review.prepare","checkpoint":unsupported["checkpoint"],
        "candidateId":"unsupported","currentBaseline":baseline,"grant":grant()})).unwrap_err().starts_with("E_INCOMPLETE"));
    let mut leaked=comparison;leaked["cases"][0]["sourceRoot"]=json!("campaign:fit/square-a");
    assert!(dispatch(leaked).unwrap_err().contains("disjoint"));
    println!("{}",json!({"evidence":"connected native discovery and downstream review preparation",
        "firstProgramDigest":first["candidate"]["programDigest"],"retainedRevision":retained["mechanism"]["revision"],
        "newProgramDigest":candidate["programDigest"],"newProgram":candidate["program"]["body"],
        "actualDependencyExecution":observed["execution"]["dependencies"],"comparisonScopeDigest":completed["scopeDigest"],
        "downstreamMeasurements":completed["measurements"],"reviewProposalDigest":review["proposalDigest"],
        "runtimeAuthorship":"candidate compositions constructed by native induction; infrastructure, source availability, developmental observations and baseline externally authored",
        "independentQualification":false,"activationAuthorized":false,"physicalAcceptance":false}));
}
