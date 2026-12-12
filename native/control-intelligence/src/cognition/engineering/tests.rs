use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

fn stop() -> AtomicBool { AtomicBool::new(false) }
fn row(id:&str,input:Value,output:Value)->Value{
    json!({"id":id,"sourceRoot":format!("fit-work:{id}"),"input":input,"output":output,"partition":"fit"})
}
fn production(id:&str,kind:&str,template:Value)->Value{
    json!({"id":id,"resultType":kind,"template":template,"requires":{},"sourceRoots":[format!("source:{id}")]})
}
fn collection_grammar()->Value{
    json!({"schema":"asterion.control.program-productions/1","start":"array","functions":{},"sourceDigests":{},"productions":[
        production("original-input","array",json!({"op":"input","path":"/rows"})),
        production("record-name-projection","array",json!({"op":"map","value":{"$hole":"values","type":"array"},
            "body":{"op":"get","value":{"op":"var","name":"item"},"path":"/name"}})),
        production("canonical-distinct","array",json!({"op":"unique","value":{"$hole":"values","type":"array"}})),
        production("ordering-only","array",json!({"op":"sort","value":{"$hole":"values","type":"array"}}))
    ]})
}
fn seek(mut result:Value,steps:u64)->Value{
    for _ in 0..2000{
        if result["state"]!="suspended"{return result;}
        result=resume_search(&result["checkpoint"],&json!({"steps":steps,"executionSteps":128,"memoryBytes":256<<20}),&stop()).unwrap();
    }
    panic!("source search did not settle within regression harness grants: {}",result["receipt"]);
}
fn construct_request()->Value{
    json!({"operation":"cognition.engineering.construct","grammar":collection_grammar(),"observations":[
        row("alpha",json!({"rows":[{"name":"beta","n":1},{"name":"alpha","n":2},{"name":"beta","n":3}]}),json!(["alpha","beta"])),
        row("empty",json!({"rows":[]}),json!([])),
        row("repeat",json!({"rows":[{"name":"z"},{"name":"z"},{"name":"a"}]}),json!(["a","z"]))
    ],"grant":{"steps":10000,"executionSteps":128,"memoryBytes":256<<20}})
}

#[test]
fn acquires_a_new_collection_composition_and_executes_unseen_records(){
    let result=seek(execute_cancelable(&construct_request(),&stop()).unwrap(),10000);
    assert_eq!(result["state"],"candidate","{result}");
    let candidate=&result["candidate"];
    assert!(candidate["productionDerivation"].as_array().unwrap().len()>1);
    assert_eq!(candidate["constructedBy"],"native-typed-production-search");
    assert_eq!(candidate["independentQualification"],false);
    let evaluation=execute_cancelable(&json!({"operation":"cognition.engineering.evaluate","candidate":candidate,
        "cases":[{"id":"novel-identities","sourceRoot":"independent:new-collection-work","partition":"evaluation",
            "input":{"rows":[{"name":"Mésange","metadata":[1]},{"name":"Aster","metadata":null},{"name":"Mésange"}]},"output":["Aster","Mésange"]}],
        "grant":{"executionSteps":4096}}),&stop()).unwrap();
    assert_eq!(evaluation["state"],"evaluated","{evaluation}");assert_eq!(evaluation["passed"],true);
    assert_eq!(evaluation["activationAuthorized"],false);
}

#[test]
fn construction_can_resume_with_one_scheduling_step_without_replaying_cases(){
    let initial=start_search(&construct_request(),false).unwrap();
    let one=seek(resume_search(&initial,&json!({"steps":1,"executionSteps":128,"memoryBytes":256<<20}),&stop()).unwrap(),1);
    let many=seek(resume_search(&initial,&json!({"steps":20000,"executionSteps":128,"memoryBytes":256<<20}),&stop()).unwrap(),20000);
    assert_eq!(one["candidate"]["program"],many["candidate"]["program"]);
    assert_eq!(one["receipt"]["nativeStepsTotal"],many["receipt"]["nativeStepsTotal"]);
    assert_eq!(one["receipt"]["executedTotal"],many["receipt"]["executedTotal"]);
}

#[test]
fn exact_source_repair_discovers_a_mismatch_and_proposes_a_native_replacement(){
    let source=program(json!({"op":"map","value":{"op":"input","path":"/rows"},
        "body":{"op":"get","value":{"op":"var","name":"item"},"path":"/identifier"}}),&BTreeMap::new());
    let mut grammar=collection_grammar();
    grammar["productions"].as_array_mut().unwrap().push(production("name-read","any",json!({"op":"get","value":{"op":"var","name":"item"},"path":"/name"})));
    let last=grammar["productions"].as_array().unwrap().len()-1;
    grammar["productions"][last]["requires"]=json!({"item":"any"});
    let request=json!({"operation":"cognition.engineering.repair","grammar":grammar,"program":source,"observations":[
        row("source-failure-a",json!({"rows":[{"identifier":17,"name":"delta"},{"identifier":18,"name":"alpha"}]}),json!(["delta","alpha"])),
        row("source-failure-b",json!({"rows":[{"identifier":25,"name":"gamma"}]}),json!(["gamma"]))
    ],"grant":{"steps":100000,"executionSteps":128,"memoryBytes":256<<20}});
    let result=seek(execute_cancelable(&request,&stop()).unwrap(),100000);
    assert_eq!(result["state"],"candidate","{result}");
    let proposal=&result["candidate"]["sourceProposal"];
    assert_eq!(proposal["baselineObservation"]["allObservedCasesMatched"],false);
    assert_eq!(proposal["nativeAuthoredReplacement"],true);
    assert_eq!(proposal["beforeDigest"],digest("control.engineering.source",&source).unwrap());
    assert_ne!(proposal["beforeDigest"],proposal["afterDigest"]);
    assert_eq!(proposal["publicationAuthorized"],false);
}

#[test]
fn acquires_operator_grammar_from_original_sources_without_task_outputs(){
    let one=program(json!({"op":"map","value":{"op":"input","path":"/rows"},"body":{
        "op":"get","value":{"op":"var","name":"item"},"path":"/name"}}),&BTreeMap::new());
    let two=program(json!({"op":"unique","value":{"op":"input","path":"/values"}}),&BTreeMap::new());
    let request=json!({"corpus":[{"sourceRoot":"original-map-source","program":one,"inputTypes":{"/rows":"array"}},
        {"sourceRoot":"original-unique-source","program":two,"inputTypes":{"/values":"array"}}],"start":"array","grant":{"steps":1}});
    let mut result=acquire_grammar(&request,&stop()).unwrap();
    for _ in 0..50{
        if result["state"]=="acquired"{break;}
        result=acquire_grammar(&json!({"checkpoint":result["checkpoint"],"grant":{"steps":1}}),&stop()).unwrap();
    }
    assert_eq!(result["state"],"acquired","{result}");
    let grammar=Grammar::read(&result["grammar"]).unwrap();
    assert!(grammar.productions.iter().any(|p|p.template["op"]=="map"));
    assert!(grammar.productions.iter().any(|p|p.template["op"]=="unique"));
    assert!(grammar.productions.iter().any(|p|p.template["op"]=="var"&&p.requires.contains_key("item")));
    assert_eq!(grammar.source_digests.len(),2);
    assert_eq!(result["independentQualification"],false);
}

#[test]
fn variable_scopes_control_flow_and_literal_data_are_not_conflated(){
    let source=program(json!({"op":"fold","value":{"op":"input","path":"/items"},"initial":{"op":"const","value":0},
        "body":{"op":"if","condition":{"op":"compare","operator":"gt","args":[{"op":"var","name":"item"},{"op":"const","value":0}]},
            "then":{"op":"integer","operator":"add","args":[{"op":"var","name":"acc"},{"op":"var","name":"item"}]},"else":{"op":"var","name":"acc"}}}),&BTreeMap::new());
    let report=analyze_program(&source,None).unwrap();assert_eq!(report["lexicallyClosed"],true);assert_eq!(report["pure"],true);
    assert!(report["dataFlow"].as_array().unwrap().len()>=4);
    assert!(report["nodes"].as_array().unwrap().iter().any(|n|!n["controlParent"].is_null()));
    let literal=program(json!({"op":"const","value":{"op":"native.invoke","request":"data only"}}),&BTreeMap::new());
    assert_eq!(analyze_program(&literal,None).unwrap()["pure"],true);
    let unsafe_program=program(json!({"op":"native.invoke","request":{"op":"const","value":{}}}),&BTreeMap::new());
    assert!(analysis::pure_closed(&unsafe_program).is_err());
}

#[test]
fn source_abstraction_distinguishes_same_spelling_under_distinct_binders(){
    let source=program(json!({"op":"let","bindings":[{"name":"x","value":{"op":"const","value":1}}],"body":{
        "op":"let","bindings":[{"name":"x","value":{"op":"var","name":"x"}}],"body":{"op":"var","name":"x"}}}),&BTreeMap::new());
    let report=analyze_program(&source,None).unwrap();
    let nodes=report["nodes"].as_array().unwrap();
    let before=nodes.iter().find(|n|n["path"]=="/body/body/bindings/0/value").unwrap();
    let after=nodes.iter().find(|n|n["path"]=="/body/body/body").unwrap();
    assert_eq!(before["lexicalScope"],after["lexicalScope"]);
    assert_ne!(before["lexicalDefinitions"],after["lexicalDefinitions"]);
    let acquired=acquire_grammar(&json!({"corpus":[{"sourceRoot":"two-distinct-original-declarations","program":source}],"grant":{"steps":100}}),&stop()).unwrap();
    assert_eq!(acquired["state"],"acquired");
    let production=acquired["grammar"]["productions"].as_array().unwrap().iter().find(|p|{
        p["template"]["op"]=="let"&&p["requires"].get("x").is_some()
    }).unwrap();
    assert_ne!(production["template"]["bindings"][0]["value"]["$hole"],production["template"]["body"]["$hole"]);
    let mut corrupted=acquired["checkpoint"].clone();corrupted["state"]["corpus"][0]["sourceRoot"]=json!("substituted-origin");
    assert!(acquire_grammar(&json!({"checkpoint":corrupted}),&stop()).unwrap_err().starts_with("E_INTEGRITY"));
}

#[test]
fn generated_procedure_can_execute_on_an_actual_null_input(){
    let source=program(json!({"op":"const","value":{"op":"input"}}),&BTreeMap::new());
    let checkpoint=start_evaluation(&json!({"program":source,"cases":[{"id":"null-context","sourceRoot":"external-null-context", "partition":"evaluation",
        "input":{},"executionInput":null,"output":null}]})).unwrap();
    let mut result=resume_evaluation(&checkpoint,&json!({"steps":1,"executionSteps":1}),&stop()).unwrap();
    while result["state"]=="suspended"{result=resume_evaluation(&result["checkpoint"],&json!({"steps":1,"executionSteps":1}),&stop()).unwrap();}
    assert_eq!(result["passed"],true);assert_eq!(result["results"][0]["actual"],Value::Null);
    assert!(!result["results"][0]["constructionReceipt"].is_null());
}

#[test]
fn protected_labels_cannot_enter_fit_and_cannot_be_read_by_candidate(){
    let mut request=construct_request();request["observations"][0]["partition"]=json!("evaluation");
    assert!(start_search(&request,false).is_err());
    let candidate=program(json!({"op":"input","path":"/output"}),&BTreeMap::new());
    let mut result=execute_cancelable(&json!({"operation":"cognition.engineering.evaluate","program":candidate,"cases":[{
        "id":"private-expected","sourceRoot":"independent-evaluator","partition":"evaluation","input":{"x":7},"output":777}]}),&stop()).unwrap();
    while result["state"]=="suspended"{result=resume_evaluation(&result["checkpoint"],&Value::Null,&stop()).unwrap();}
    assert_eq!(result["passed"],false);assert!(result["results"][0].get("error").is_some());
    assert!(start_evaluation(&json!({"program":program(json!({"op":"input"}),&BTreeMap::new()),"trainingRoots":["same-original"],"cases":[{
        "id":"leaked","sourceRoot":"same-original","partition":"evaluation","input":3,"output":3}]})).is_err());
}

#[test]
fn interruption_memory_and_corruption_preserve_unresolved_work(){
    let checkpoint=start_search(&construct_request(),false).unwrap();
    let cancelled=stop();cancelled.store(true,Ordering::Release);
    let result=resume_search(&checkpoint,&Value::Null,&cancelled).unwrap();
    assert_eq!(result["state"],"suspended");assert_eq!(result["receipt"]["executedTotal"],0);assert_eq!(result["objectiveComplete"],false);
    let constrained=resume_search(&checkpoint,&json!({"memoryBytes":1}),&stop()).unwrap();assert_eq!(constrained["state"],"suspended");
    let mut corrupt=checkpoint;corrupt["state"]["observations"][0]["output"]=json!("tampered");
    assert!(resume_search(&corrupt,&Value::Null,&stop()).is_err());
}

#[test]
fn new_evidence_retests_retained_candidates_without_resetting_prior_search(){
    let first=seek(execute_cancelable(&construct_request(),&stop()).unwrap(),10000);
    let before=first["receipt"]["nativeStepsTotal"].as_u64().unwrap();
    let revised=search::refine(&json!({"checkpoint":first["checkpoint"],"observations":[row("new-source",json!({"rows":[{"name":"nouveau"},{"name":"nouveau"}]}),json!(["nouveau"]))]})).unwrap();
    let next=seek(resume_search(&revised["checkpoint"],&json!({"steps":10000,"memoryBytes":256<<20}),&stop()).unwrap(),10000);
    assert_eq!(next["state"],"candidate");assert_eq!(next["candidate"]["fit"]["outputs"].as_array().unwrap().len(),4);
    assert!(next["receipt"]["nativeStepsTotal"].as_u64().unwrap()>before);
}

#[test]
fn active_experiments_choose_predicted_disagreement_without_inventing_observations(){
    let a=program(json!({"op":"unique","value":{"op":"input"}}),&BTreeMap::new());
    let b=program(json!({"op":"sort","value":{"op":"input"}}),&BTreeMap::new());
    let mut result=evaluation::discriminate(&json!({"programs":[a,b],"inputs":[[1,2],[2,1,2],[]],"grant":{"executionSteps":4096}}),&stop()).unwrap();
    for _ in 0..30{if result["state"]!="suspended"{break;}result=evaluation::discriminate(&json!({"checkpoint":result["checkpoint"],"grant":{"executionSteps":4096}}),&stop()).unwrap();}
    assert_eq!(result["state"],"proposed");assert_eq!(result["experiment"]["input"],json!([2,1,2]));
    assert_eq!(result["experiment"]["distinctOutcomes"],2);assert_eq!(result["observationsAcquired"],false);assert_eq!(result["actionAuthorized"],false);
}
