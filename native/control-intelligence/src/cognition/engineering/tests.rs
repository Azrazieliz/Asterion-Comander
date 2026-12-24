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
fn generated_caller_scope_preserves_empty_names_and_opaque_match_patterns(){
    let data=json!({"op":"var","name":17,"$hole":"data-only","type":"not-a-program-type"});
    let expression=json!({"op":"record","fields":{"outer":{"op":"var","name":""},
        "checked":{"op":"match","value":{"op":"const","value":data},"pattern":data}}});
    let source=program(json!({"op":"const","value":expression}),&BTreeMap::new());
    let mut result=execute_cancelable(&json!({"operation":"cognition.engineering.evaluate","program":source,"cases":[{
        "id":"empty-lexical-name","sourceRoot":"independent-empty-name-caller","partition":"evaluation",
        "input":{},"executionInput":null,"executionScope":{"":73},"output":{"outer":73,"checked":{"matched":true,"bindings":{}}}}],
        "grant":{"executionSteps":4096}}),&stop()).unwrap();
    while result["state"]=="suspended"{result=resume_evaluation(&result["checkpoint"],&json!({"executionSteps":4096}),&stop()).unwrap();}
    assert_eq!(result["passed"],true,"{result}");
}

#[test]
fn source_acquisition_preserves_pattern_data_and_inherited_origin_isolation(){
    let data=json!({"op":"var","name":17,"$hole":"data-only","type":"not-a-program-type"});
    let source=program(json!({"op":"match","value":{"op":"input"},"pattern":data}),&BTreeMap::new());
    let acquired=acquire_grammar(&json!({"start":"object","retainWholePrograms":true,
        "corpus":[{"sourceRoot":"native-derived-source","sourceLineage":["protected-original-origin"],"program":source}],
        "grant":{"steps":100}}),&stop()).unwrap();
    assert_eq!(acquired["state"],"acquired","{acquired}");
    let candidate=seek(execute_cancelable(&json!({"operation":"cognition.engineering.construct","grammar":acquired["grammar"],
        "observations":[row("observed-pattern",data.clone(),json!({"matched":true,"bindings":{}}))],"grant":{"steps":1000,"executionSteps":1024}}),&stop()).unwrap(),1000);
    assert_eq!(candidate["state"],"candidate","{candidate}");
    assert!(candidate["candidate"]["trainingRoots"].as_array().unwrap().contains(&json!("protected-original-origin")));
    let evaluation=start_evaluation(&json!({"candidate":candidate["candidate"],"cases":[{
        "id":"derived-is-not-independent","sourceRoot":"protected-original-origin","partition":"evaluation",
        "input":data,"output":{"matched":true,"bindings":{}}}]}));
    assert!(evaluation.is_err(),"inherited source lineage cannot qualify its descendant independently");
}

#[test]
fn generic_hygiene_avoids_caller_capture_without_renaming_existing_ordinals(){
    use asterion_store::{native_program,operative::{Budget,Limits}};
    fn legacy_execute(p:&Value,input:&Value)->Value{
        let cancelled=AtomicBool::new(false);
        let mut budget=Budget::new(Limits{work:10000000,memory_bytes:128<<20,output_bytes:128<<20,depth:1024,..Default::default()},&cancelled);
        let mut deny=|_:u32,_:&Value,_:u64,_:u64|->asterion_store::Result<(Value,u64)>{Err("E_PERMISSION: isolated hygiene challenge".into())};
        native_program::execute(p,input,&mut budget,&mut deny).unwrap()
    }
    fn constructed(p:&Value,input:&Value)->Value{
        let cancelled=AtomicBool::new(false);
        let mut checkpoint=crate::cognition::continuation::start(p,input).unwrap();
        let mut completed_steps=0;
        loop{
            let result=crate::cognition::continuation::resume(&checkpoint,&json!({"steps":257,"primitiveWork":10000000,"memoryBytes":256<<20}),&cancelled).unwrap();
            if result["state"]=="completed"{return result["result"].clone();}
            assert_eq!(result["state"],"suspended","{result}");
            let steps=result["receipt"]["totalSteps"].as_u64().unwrap();
            assert!(steps>completed_steps,"adequate physical grant must make actual progress");completed_steps=steps;
            checkpoint=serde_json::from_slice(&serde_json::to_vec(&result["checkpoint"]).unwrap()).unwrap();
        }
    }
    let original=program(json!({"op":"record","fields":{"op":{"op":"const","value":"map"},
        "value":{"op":"input","path":"/values"},"body":{"op":"input","path":"/body"},"itemName":{"op":"input","path":"/item"}}}),&BTreeMap::new());
    let candidate=program(json!({"op":"merge","replace":true,"args":[original["body"],
        {"op":"record","fields":{"indexName":{"op":"input","path":"/proposedOrdinal"}}}]}),&BTreeMap::new());
    let proposal=hygiene::propose(&json!({"original":original,"program":candidate})).unwrap();
    for prefix in ["","outer","nom/λ"]{
        let input=json!({"values":{"op":"const","value":[8,4,11]},"item":"index","proposedOrdinal":prefix,
            "body":{"op":"record","fields":{"item":{"op":"var","name":"index"},"caller":{"op":"var","name":prefix}}}});
        let generated=constructed(&proposal["program"],&input);
        assert_ne!(generated["indexName"],prefix);
        let bound=program(json!({"op":"let","bindings":[{"name":prefix,"value":{"op":"const","value":73}}],"body":generated}),&BTreeMap::new());
        assert_eq!(legacy_execute(&bound,&Value::Null),json!([{"item":8,"caller":73},{"item":4,"caller":73},{"item":11,"caller":73}]));
    }
    let input=json!({"values":{"op":"const","value":[8,4,11]},"item":"row","proposedOrdinal":"index","body":{"op":"var","name":"index"}});
    let generated=constructed(&proposal["program"],&input);
    assert_eq!(generated["indexName"],"index");
    assert_eq!(legacy_execute(&program(generated,&BTreeMap::new()),&Value::Null),json!([0,1,2]));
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

#[test]
fn native_repair_reconstructs_original_repository_module_and_relinks_caller(){
    let source="FLAG = 'unrelated'\n\ndef entry(name):\n    return {\"name\": name, \"ready\": False}\n\ndef untouched(value):\n    return value\n";
    let caller="from .policy import entry as build\n\ndef compose(name):\n    return {\"task\": build(name)}\n";
    let snapshot=json!({"repositoryId":"isolated/project-work","revision":"original","files":[
        {"path":"pkg/policy.py","module":"pkg.policy","source":source},
        {"path":"pkg/caller.py","module":"pkg.caller","source":caller}]});
    let entry=json!({"module":"pkg.policy","symbol":"entry"});
    let consumer=json!({"module":"pkg.caller","symbol":"compose"});
    let original=execute_cancelable(&json!({"operation":"cognition.engineering.repository.import","snapshot":snapshot,"entry":entry}),&stop()).unwrap();
    let candidate=seek(execute_cancelable(&json!({"operation":"cognition.engineering.repair","program":original["program"],
        "grammar":{"schema":"asterion.control.program-productions/1","start":"record","functions":{},"sourceDigests":{},"productions":[production("observed-readiness","boolean",json!({"op":"const","value":true}))]},
        "observations":[row("repair-one",json!({"name":"delta"}),json!({"name":"delta","ready":true})),row("repair-two",json!({"name":"gamma"}),json!({"name":"gamma","ready":true}))],
        "grant":{"steps":10000,"executionSteps":128,"memoryBytes":256<<20}}),&stop()).unwrap(),10000);
    assert_eq!(candidate["state"],"candidate","{candidate}");
    let request=json!({"operation":"cognition.engineering.repository.propose_repair","snapshot":snapshot,"entry":entry,"snapshotDigest":original["snapshotDigest"],"candidate":candidate["candidate"],"checks":[
        {"entry":entry,"cases":[{"id":"independent-target","sourceRoot":"independent:target","partition":"evaluation","input":{"name":"élan"},"output":{"name":"élan","ready":true}}]},
        {"entry":consumer,"cases":[{"id":"independent-caller","sourceRoot":"independent:caller","partition":"evaluation","input":{"name":"alpha"},"output":{"task":{"name":"alpha","ready":true}}}]}
    ],"grant":{"memoryBytes":256<<20}});
    let repair=execute_cancelable(&request,&stop()).unwrap();
    assert_eq!(repair["state"],"repository-revision-proposed");
    assert_eq!(repair["patch"]["sourcePath"],"pkg/policy.py");
    let text=repair["patch"]["replacementSource"].as_str().unwrap();
    assert!(text.contains("def untouched(value):\n    return value\n"));
    assert!(text.contains("FLAG = 'unrelated'"));
    for (i,job) in repair["assessmentJobs"].as_array().unwrap().iter().enumerate(){
        let old=evaluation::resume_evaluation(&job["originalBehavior"],&json!({"steps":100,"executionSteps":1000}),&stop()).unwrap();
        let new=evaluation::resume_evaluation(&job["relinkedBehavior"],&json!({"steps":100,"executionSteps":1000}),&stop()).unwrap();
        assert_eq!(old["passed"],false);assert_eq!(new["passed"],true,"{new}");
        if i==0{let native=evaluation::resume_evaluation(&job["constructedBehavior"],&json!({"steps":100,"executionSteps":1000}),&stop()).unwrap();assert_eq!(native["passed"],true);}
    }
    let mut stale=request.clone();stale["snapshot"]["files"][1]["source"]=json!(format!("{caller}\n# changed revision"));
    assert!(execute_cancelable(&stale,&stop()).unwrap_err().starts_with("E_REVISION:"));
    assert_eq!(repair["publicationAuthorized"],false);
}

#[test]
fn repository_workflow_acquires_from_references_repairs_and_assesses_held_callers(){
    let target="def build(name):\n    return {\"name\": name, \"ready\": False}\n";
    let reference="def sample():\n    return True\n";
    let caller="from .policy import build\ndef compose(name):\n    return {\"task\": build(name)}\n";
    let entry=json!({"module":"pkg.policy","symbol":"build"});
    let consumer=json!({"module":"pkg.caller","symbol":"compose"});
    let snapshot=json!({"repositoryId":"isolated/workflow","revision":"original","files":[{"path":"pkg/policy.py","module":"pkg.policy","source":target},
        {"path":"pkg/reference.py","module":"pkg.reference","source":reference},{"path":"pkg/caller.py","module":"pkg.caller","source":caller},
        {"path":"README.md","source":"Project source ownership remains unchanged.\n"}]});
    let mut request=json!({"operation":"cognition.engineering.repository.repair_workflow","snapshot":snapshot,"entry":entry,
        "referenceEntries":[],"automaticReferenceEntries":[{"module":"pkg.reference","symbol":"sample"}],"observations":[row("repair-ready",json!({"name":"delta"}),json!({"name":"delta","ready":true})),row("repair-other",json!({"name":"gamma"}),json!({"name":"gamma","ready":true}))],
        "checks":[{"entry":entry,"cases":[{"sourceRoot":"held-target","id":"unseen-target","partition":"evaluation","input":{"name":"élan"},"output":{"name":"élan","ready":true}}]},
        {"entry":consumer,"cases":[{"sourceRoot":"held-caller","id":"unseen-caller","partition":"evaluation","input":{"name":"alpha"},"output":{"task":{"name":"alpha","ready":true}}}]}],
        "grant":{"steps":8,"executionSteps":128,"memoryBytes":256<<20}});
    let mut count=0;
    let result=loop{
        let result=execute_cancelable(&request,&stop()).unwrap();
        if result["complete"]==true{break result;}
        assert_eq!(result["state"],"suspended","{result}");
        request["checkpoint"]=result["checkpoint"].clone();count+=1;assert!(count<1000,"workflow did not settle: {}",result["progress"]);
    };
    assert!(count>5);assert_eq!(result["state"],"repository-revision-assessed","{result}");
    assert_eq!(result["detail"]["declaredCasesPassed"],true);assert_eq!(result["assessment"].as_array().unwrap().len(),5);
    assert!(result["referenceDiscovery"].as_array().unwrap().iter().any(|entry|entry["role"]=="discovered"&&entry["state"]=="linked"&&entry["entry"]["symbol"]=="sample"));
    assert_eq!(result["proposal"]["patch"]["sourcePath"],"pkg/policy.py");assert_eq!(result["publicationAuthorized"],false);
    let mut stale=request.clone();stale["snapshot"]["files"][3]["source"]=json!("changed readme");
    assert!(execute_cancelable(&stale,&stop()).unwrap_err().starts_with("E_REVISION:"));
}

#[test]
fn native_repair_reconstructs_rust_entry_with_original_owned_helper_signature(){
    let source="use serde_json::{json, Value};\nfn pack(name: &str, ready: bool) -> Value { json!({\"name\": name, \"ready\": ready}) }\nfn build(name: &str) -> Value { pack(name, false) }\nfn untouched(v: Value) -> Value { v }\n";
    let imported=execute_cancelable(&json!({"operation":"cognition.engineering.rust.import","source":source,"sourcePath":"src/task.rs","entry":"build"}),&stop()).unwrap();
    let fit=seek(execute_cancelable(&json!({"operation":"cognition.engineering.repair","program":imported["program"],
        "grammar":{"schema":"asterion.control.program-productions/1","start":"object","functions":{},"sourceDigests":{},"productions":[production("observed-readiness","boolean",json!({"op":"const","value":true}))]},
        "observations":[row("repair-ready-a",json!({"name":"delta"}),json!({"name":"delta","ready":true})),row("repair-ready-b",json!({"name":"gamma"}),json!({"name":"gamma","ready":true}))],
        "grant":{"steps":10000,"executionSteps":128,"memoryBytes":256<<20}}),&stop()).unwrap(),10000);
    assert_eq!(fit["state"],"candidate","{fit}");
    let proposal=execute_cancelable(&json!({"operation":"cognition.engineering.rust.propose_repair","source":source,"sourcePath":"src/task.rs","entry":"build","sourceSha256":imported["binding"]["sourceSha256"],"candidate":fit["candidate"],
        "cases":[{"id":"unseen-rust-case","sourceRoot":"independent:rust-source","partition":"evaluation","input":{"name":"élan"},"output":{"name":"élan","ready":true}}]}),&stop()).unwrap();
    assert_eq!(proposal["state"],"source-proposed");assert_eq!(proposal["originalOwnedHelpersPreserved"],true);assert_eq!(proposal["hostCompilerQualificationPending"],true);
    let revised=proposal["replacementSource"].as_str().unwrap();assert!(revised.contains("pack(name, true)"));assert!(revised.contains("fn untouched(v: Value) -> Value { v }"));
    let jobs=&proposal["assessmentJobs"];for (job,passes) in [("originalBehavior",false),("constructedBehavior",true),("relinkedBehavior",true)]{
        let evaluated=evaluation::resume_evaluation(&jobs[job],&json!({"steps":100,"executionSteps":1000}),&stop()).unwrap();assert_eq!(evaluated["passed"],passes,"{job}: {evaluated}");
    }
    assert_eq!(proposal["publicationAuthorized"],false);assert_eq!(proposal["written"],false);
}

#[test]
fn mixed_repository_workflow_repairs_rust_entry_and_assesses_owned_downstream_caller(){
    let source="use serde_json::{json, Value};\nfn pack(name: &str, ready: bool) -> Value { json!({\"name\": name, \"ready\": ready}) }\nfn build(name: &str) -> Value { pack(name, false) }\nfn compose(name: &str) -> Value { json!({\"task\": build(name)}) }\nfn reference() -> Value { json!(true) }\n";
    let entry=json!({"language":"rust","path":"src/task.rs","symbol":"build"});
    let caller=json!({"language":"rust","path":"src/task.rs","symbol":"compose"});
    let snapshot=json!({"repositoryId":"isolated/mixed-workflow","revision":"original","files":[{"path":"src/task.rs","source":source},
        {"path":"README.md","source":"Unchanged project specification."},{"path":"tools/other.py","module":"tools.other","source":"def unrelated():\n    return False\n"}]});
    let mut request=json!({"operation":"cognition.engineering.repository.repair_workflow","snapshot":snapshot,"entry":entry,
        "referenceEntries":[{"language":"rust","path":"src/task.rs","symbol":"reference"}],"observations":[row("repair-ready",json!({"name":"delta"}),json!({"name":"delta","ready":true})),row("repair-other",json!({"name":"gamma"}),json!({"name":"gamma","ready":true}))],
        "checks":[{"entry":entry,"cases":[{"sourceRoot":"held-rust-target","id":"unseen-target","partition":"evaluation","input":{"name":"élan"},"output":{"name":"élan","ready":true}}]},
        {"entry":caller,"cases":[{"sourceRoot":"held-rust-caller","id":"unseen-caller","partition":"evaluation","input":{"name":"alpha"},"output":{"task":{"name":"alpha","ready":true}}}]}],
        "grant":{"steps":8,"executionSteps":128,"memoryBytes":256<<20}});
    let mut rounds=0;let result=loop{let r=execute_cancelable(&request,&stop()).unwrap();if r["complete"]==true{break r;}
        request["checkpoint"]=r["checkpoint"].clone();rounds+=1;assert!(rounds<2000,"{}",r["progress"]);};
    assert!(rounds>5);assert_eq!(result["state"],"repository-revision-assessed","{result}");
    assert_eq!(result["assessment"].as_array().unwrap().len(),5);assert_eq!(result["proposal"]["patch"]["sourcePath"],"src/task.rs");
    assert_eq!(result["proposal"]["unselectedModulesModified"],false);assert_eq!(result["publicationAuthorized"],false);
    assert!(result["proposal"]["patch"]["replacementSource"].as_str().unwrap().contains("pack(name, true)"));
}

#[test]
fn native_rust_repository_linker_follows_original_module_declarations_and_alias_calls_inside_json(){
    let snapshot=json!({"repositoryId":"isolated/static-rust-linkage","revision":"original","files":[
        {"path":"src/lib.rs","source":"pub mod policy; pub mod caller;"},
        {"path":"src/policy.rs","source":"use serde_json::{json, Value}; pub fn pack(name: &str, ready: bool) -> Value { json!({\"name\": name, \"ready\": ready}) }"},
        {"path":"src/caller.rs","source":"use super::policy::pack as build_record; use serde_json::{Value, json}; pub fn compose(name: &str) -> Value { json!({\"task\": build_record(name, true)}) }"},
        {"path":"docs/README.md","source":"Unchanged source identity."}]});
    let mut request=json!({"operation":"cognition.engineering.repository.import","snapshot":snapshot,"entry":{"language":"rust","path":"src/caller.rs","symbol":"compose"}});
    let linked=execute_cancelable(&request,&stop()).unwrap();assert_eq!(linked["state"],"linked");assert_eq!(linked["singleModuleProfile"],false);assert_eq!(linked["semanticallyReachedSourceUnits"],3);
    assert!(linked["dependencyRoutes"].as_array().unwrap().iter().any(|route|route["originalCall"]=="build_record"&&route["targetModule"]=="crate::policy"&&route["targetSymbol"]=="pack"));
    assert_eq!(linked["originalEntryBinding"]["sourcePath"],"src/caller.rs");assert_eq!(linked["ambientModuleCodeExecuted"],false);
    let cursor=crate::cognition::continuation::start(&linked["program"],&json!({"name":"élan"})).unwrap();
    let result=crate::cognition::continuation::resume(&cursor,&json!({"steps":10000,"memoryBytes":64<<20}),&stop()).unwrap();
    assert_eq!(result["state"],"completed","{result}");assert_eq!(result["result"],json!({"task":{"name":"élan","ready":true}}));
    request["snapshot"]["files"][0]["source"]=json!("pub mod caller;");
    assert!(execute_cancelable(&request,&stop()).unwrap_err().starts_with("E_DEPENDENCY:"));
}

#[test]
fn cross_module_rust_workflow_reconstructs_original_import_alias_and_relinks_actual_caller(){
    let snapshot=json!({"repositoryId":"isolated/cross-rust-workflow","revision":"original","files":[
        {"path":"src/lib.rs","source":"pub mod policy; pub mod caller; pub mod consumer;"},
        {"path":"src/policy.rs","source":"use serde_json::{json, Value}; pub fn pack(name: &str, ready: bool) -> Value { json!({\"name\": name, \"ready\": ready}) }"},
        {"path":"src/caller.rs","source":"use super::policy::pack as build_record; use serde_json::{Value,json}; pub fn build(name: &str) -> Value { build_record(name, false) } fn reference() -> Value { json!(true) }"},
        {"path":"src/consumer.rs","source":"use super::caller::build as build_task; use serde_json::{Value,json}; pub fn compose(name: &str) -> Value { json!({\"task\": build_task(name)}) }"}]});
    let entry=json!({"language":"rust","path":"src/caller.rs","symbol":"build"});let consumer=json!({"language":"rust","path":"src/consumer.rs","symbol":"compose"});
    let mut request=json!({"operation":"cognition.engineering.repository.repair_workflow","snapshot":snapshot,"entry":entry,
        "referenceEntries":[{"language":"rust","path":"src/caller.rs","symbol":"reference"}],"observations":[row("repair-ready",json!({"name":"delta"}),json!({"name":"delta","ready":true})),row("repair-other",json!({"name":"gamma"}),json!({"name":"gamma","ready":true}))],
        "checks":[{"entry":entry,"cases":[{"sourceRoot":"held-cross-rust-target","id":"unseen-target","partition":"evaluation","input":{"name":"élan"},"output":{"name":"élan","ready":true}}]},
        {"entry":consumer,"cases":[{"sourceRoot":"held-cross-rust-caller","id":"unseen-caller","partition":"evaluation","input":{"name":"alpha"},"output":{"task":{"name":"alpha","ready":true}}}]}],
        "grant":{"steps":8,"executionSteps":128,"memoryBytes":256<<20}});
    let mut rounds=0;let result=loop{let r=execute_cancelable(&request,&stop()).unwrap();if r["complete"]==true{break r;}
        request["checkpoint"]=r["checkpoint"].clone();rounds+=1;assert!(rounds<2000,"{}",r["progress"]);};
    assert_eq!(result["state"],"repository-revision-assessed","{result}");assert_eq!(result["assessment"].as_array().unwrap().len(),5);
    let patch=&result["proposal"]["patch"];let source=patch["replacementSource"].as_str().unwrap();
    assert_eq!(patch["sourcePath"],"src/caller.rs");assert_eq!(patch["originalCallRoutesPreserved"],true);assert!(source.contains("use super::policy::pack as build_record"));assert!(source.contains("build_record(name, true)"));
    assert_eq!(result["proposal"]["unselectedModulesModified"],false);assert_eq!(result["publicationAuthorized"],false);
}

#[test]
fn original_repository_computation_is_renewable_and_pinned_to_source_bytes(){
    let source="def build(name):\n    return {\"name\": name, \"ready\": False}\n";
    let mut request=json!({"operation":"cognition.engineering.repository.execute_workflow",
        "snapshot":{"repositoryId":"owner/source-run","revision":"exact","files":[{"path":"pkg/policy.py","module":"pkg.policy","source":source}]},
        "entry":{"module":"pkg.policy","symbol":"build"},"input":{"name":"élan"},
        "grant":{"steps":1,"memoryBytes":256<<20}});
    let mut rounds=0;let result=loop{let r=execute_cancelable(&request,&stop()).unwrap();
        if r["complete"]==true{break r;}
        request["checkpoint"]=r["checkpoint"].clone();rounds+=1;assert!(rounds<100);
    };
    assert!(rounds>1);assert_eq!(result["state"],"repository-computed");
    assert_eq!(result["result"],json!({"name":"élan","ready":false}));assert_eq!(result["objectiveComplete"],true);
    assert_eq!(result["sourceExecutionObserved"],true);assert_eq!(result["ambientCodeExecuted"],false);assert_eq!(result["publicationAuthorized"],false);
    let mut changed=request.clone();changed["snapshot"]["files"][0]["source"]=json!(source.replace("False","True"));
    assert!(execute_cancelable(&changed,&stop()).unwrap_err().starts_with("E_REVISION:"));
}

#[test]
fn repository_workflow_resumes_fit_after_unowned_source_candidate(){
    let source="use serde_json::{json, Value};\nfn build() -> Value { json!(false) }\nfn foreign() -> Value { json!(true) }\nfn reference() -> Value { foreign() }\nfn compose() -> Value { json!({\"ready\": build()}) }";
    let entry=json!({"language":"rust","path":"src/task.rs","symbol":"build"});
    let caller=json!({"language":"rust","path":"src/task.rs","symbol":"compose"});
    let mut request=json!({"operation":"cognition.engineering.repository.repair_workflow",
        "snapshot":{"repositoryId":"owner/source-candidate-recovery","revision":"exact","files":[{"path":"src/task.rs","source":source}]},
        "entry":entry,"referenceEntries":[{"language":"rust","path":"src/task.rs","symbol":"reference"}],
        "observations":[row("fit-ready",json!({}),json!(true))],
        "checks":[{"entry":entry,"cases":[{"id":"held-target","sourceRoot":"held:target","partition":"evaluation","input":{},"output":true}]},
            {"entry":caller,"cases":[{"id":"held-caller","sourceRoot":"held:caller","partition":"evaluation","input":{},"output":{"ready":true}}]}],
        "grant":{"steps":32,"executionSteps":128,"memoryBytes":256<<20}});
    let mut rounds=0;let mut rejected_before_assessment=false;
    let result=loop{
        let r=execute_cancelable(&request,&stop()).unwrap();
        if r["complete"]==true{break r;}
        let state=&r["checkpoint"]["state"];
        if state["candidateSourceRejections"].as_array().is_some_and(|rows|!rows.is_empty())&&state["phase"]=="repair"{
            rejected_before_assessment=true;
            assert_eq!(state["results"],json!([]));
            assert!(state["inner"].is_object());
        }
        request["checkpoint"]=r["checkpoint"].clone();rounds+=1;assert!(rounds<2000,"{}",r["progress"]);
    };
    assert!(rejected_before_assessment,"no reconstruction refusal exercised: {}",result["candidateSourceRejections"]);
    assert_eq!(result["state"],"repository-revision-assessed","{}",result["detail"]);
    assert_eq!(result["assessment"].as_array().unwrap().len(),5);
    assert_eq!(result["candidateSourceRejections"][0]["independentChecksExecuted"],false);
    assert!(result["candidateSourceRejections"][0]["reason"].as_str().unwrap().contains("owned helper"));
    assert!(result["proposal"]["patch"]["replacementSource"].as_str().unwrap().contains("json!(true)"));
    assert_eq!(result["publicationAuthorized"],false);
}

#[test]
fn repository_selection_retries_only_on_disjoint_selection_not_final_evaluation(){
    let source="use serde_json::{json, Value};\nfn build(name: &str) -> Value { json!(\"unknown\") }\nfn constant() -> Value { json!(\"alpha\") }\nfn reference(name: &str) -> Value { json!(name) }\nfn compose(name: &str) -> Value { json!({\"name\": build(name)}) }";
    let entry=json!({"language":"rust","path":"src/task.rs","symbol":"build"});
    let caller=json!({"language":"rust","path":"src/task.rs","symbol":"compose"});
    let request=json!({"operation":"cognition.engineering.repository.repair_workflow",
        "snapshot":{"repositoryId":"owner/source-selection","revision":"exact","files":[{"path":"src/task.rs","source":source}]},
        "entry":entry,"referenceEntries":[{"language":"rust","path":"src/task.rs","symbol":"constant"},{"language":"rust","path":"src/task.rs","symbol":"reference"}],
        "observations":[row("fit-alpha",json!({"name":"alpha"}),json!("alpha"))],
        "checks":[{"entry":entry,"cases":[{"id":"select-beta","sourceRoot":"selection:target","partition":"selection","input":{"name":"beta"},"output":"beta"},
            {"id":"held-gamma","sourceRoot":"held:target","partition":"evaluation","input":{"name":"gamma"},"output":"gamma"}]},
            {"entry":caller,"cases":[{"id":"held-caller","sourceRoot":"held:caller","partition":"evaluation","input":{"name":"delta"},"output":{"name":"delta"}}]}],
        "grant":{"steps":32,"executionSteps":128,"memoryBytes":256<<20}});
    let mut overlap=request.clone();overlap["checks"][0]["cases"][1]["sourceRoot"]=json!("selection:target");
    assert!(execute_cancelable(&overlap,&stop()).unwrap_err().starts_with("E_SCOPE:"));
    let settle=|mut request:Value|{
        let mut rounds=0;let mut saw_selection_failure=false;let mut saw_final=false;
        loop{
            let r=execute_cancelable(&request,&stop()).unwrap();
            if r["complete"]==true{assert!(saw_selection_failure&&saw_final);break r;}
            let state=&r["checkpoint"]["state"];
            if state["candidateSelectionRejections"].as_array().is_some_and(|rows|!rows.is_empty())&&state["phase"]=="repair"{
                saw_selection_failure=true;
                assert_eq!(state["candidateSelectionRejections"][0]["finalHeldChecksExecuted"],false);
                assert!(state["inner"].is_object());
            }
            if state["phase"]=="propose-final"||state["assessmentPurpose"]=="held"{
                saw_final=true;
                assert!(state.get("candidateSearch").is_none());
                assert_eq!(state["selectionAssessment"]["passed"],true);
            }
            request["checkpoint"]=r["checkpoint"].clone();rounds+=1;assert!(rounds<2000,"{}",r["progress"]);
        }
    };
    let success=settle(request.clone());
    assert_eq!(success["state"],"repository-revision-assessed","{}",success["detail"]);
    assert_eq!(success["assessment"].as_array().unwrap().len(),5);
    assert_eq!(success["selectionAssessment"]["results"].as_array().unwrap().len(),3);
    assert_eq!(success["publicationAuthorized"],false);
    let mut bad_final=request;bad_final["checks"][1]["cases"][0]["output"]=json!({"name":"wrong"});
    let rejected=settle(bad_final);
    assert_eq!(rejected["state"],"repository-revision-rejected");
    assert_eq!(rejected["candidateSelectionRejections"],success["candidateSelectionRejections"]);
    assert_eq!(rejected["selectionAssessment"],success["selectionAssessment"]);
    assert_eq!(rejected["assessment"].as_array().unwrap().len(),5);
}

#[test]
fn rust_repair_preserves_sequential_local_values_and_typed_owned_calls(){
    let source="use serde_json::{json, Value};\nfn pack(name: &str, ready: bool) -> Value { json!({\"name\": name, \"ready\": ready}) }\nfn build(__asterion_local_0: &str) -> Value { let name = __asterion_local_0; let ready = false; let row = pack(name, ready); row }";
    let imported=execute_cancelable(&json!({"operation":"cognition.engineering.rust.import","source":source,"sourcePath":"src/task.rs","entry":"build"}),&stop()).unwrap();
    let fit=seek(execute_cancelable(&json!({"operation":"cognition.engineering.repair","program":imported["program"],
        "grammar":{"schema":"asterion.control.program-productions/1","start":"object","functions":{},"sourceDigests":{},
            "productions":[production("observed-readiness","boolean",json!({"op":"const","value":true}))]},
        "observations":[row("fit-a",json!({"__asterion_local_0":"alpha"}),json!({"name":"alpha","ready":true})),row("fit-b",json!({"__asterion_local_0":"beta"}),json!({"name":"beta","ready":true}))],
        "grant":{"steps":10000,"executionSteps":128,"memoryBytes":256<<20}}),&stop()).unwrap(),10000);
    assert_eq!(fit["state"],"candidate");assert_eq!(fit["candidate"]["program"]["body"]["op"],"let");
    let proposal=execute_cancelable(&json!({"operation":"cognition.engineering.rust.propose_repair","source":source,"sourcePath":"src/task.rs","entry":"build","sourceSha256":imported["binding"]["sourceSha256"],"candidate":fit["candidate"],
        "cases":[{"id":"unseen-local","sourceRoot":"independent:rust-local","partition":"evaluation","input":{"__asterion_local_0":"gamma"},"output":{"name":"gamma","ready":true}}]}),&stop()).unwrap();
    let body=proposal["patch"]["after"].as_str().unwrap();
    assert!(body.contains("let __asterion_local_1 = __asterion_local_0;"),"{body}");
    assert!(body.contains("let __asterion_local_2 = true;"),"{body}");
    assert!(body.contains("pack(__asterion_local_1, __asterion_local_2)"),"{body}");
    assert_eq!(proposal["originalOwnedHelpersPreserved"],true);
    for (role,passed) in [("originalBehavior",false),("constructedBehavior",true),("relinkedBehavior",true)]{
        let assessed=evaluation::resume_evaluation(&proposal["assessmentJobs"][role],&json!({"steps":100,"executionSteps":128,"memoryBytes":64<<20}),&stop()).unwrap();
        assert_eq!(assessed["passed"],passed,"{role}: {assessed}");
    }
    assert_eq!(proposal["publicationAuthorized"],false);
}

#[test]
fn original_rust_execution_and_fit_reject_impossible_named_argument_types(){
    let source="use serde_json::{json, Value};\nfn build(name: &str, active: bool, count: i32, other: Value) -> Value { json!({\"name\": name, \"active\": active, \"count\": count, \"other\": other}) }";
    let entry=json!({"language":"rust","path":"src/task.rs","symbol":"build"});
    let input=json!({"name":"alpha","active":true,"count":-7,"other":null});
    let mut request=json!({"operation":"cognition.engineering.repository.execute_workflow",
        "snapshot":{"repositoryId":"owner/source-input-projection","revision":"exact","files":[{"path":"src/task.rs","source":source}]},
        "entry":entry,"input":input,"grant":{"steps":1,"memoryBytes":256<<20}});
    for (field,invalid) in [("name",json!(77)),("active",json!("true")),("count",json!(2147483648u64)),("count",json!(1.5))]{
        let mut bad=request.clone();bad["input"][field]=invalid;
        let result=execute_cancelable(&bad,&stop()).unwrap();
        assert_eq!(result["state"],"repository-computation-unresolved");
        assert_eq!(result["sourceExecutionObserved"],false);
        assert_eq!(result["blocker"]["kind"],"original-input-projection");
    }
    let mut missing=request.clone();missing["input"].as_object_mut().unwrap().remove("other");
    assert_eq!(execute_cancelable(&missing,&stop()).unwrap()["blocker"]["kind"],"original-input-projection");
    let mut bad_fit=json!({"operation":"cognition.engineering.repository.repair_workflow","snapshot":request["snapshot"],"entry":entry,
        "observations":[row("bad-fit",json!({"name":"alpha","active":true,"count":-7,"other":null}),input.clone())],
        "checks":[{"entry":entry,"cases":[{"id":"held","sourceRoot":"held:projection","partition":"evaluation","input":input,"output":input}]}]});
    bad_fit["observations"][0]["input"]["count"]=json!(2147483648u64);
    assert!(execute_cancelable(&bad_fit,&stop()).unwrap_err().starts_with("E_TYPE: original Rust parameter"));
    let mut rounds=0;let result=loop{
        let r=execute_cancelable(&request,&stop()).unwrap();if r["complete"]==true{break r;}
        request["checkpoint"]=r["checkpoint"].clone();rounds+=1;assert!(rounds<100);
    };
    assert_eq!(result["state"],"repository-computed");
    assert_eq!(result["result"],input);
    assert_eq!(result["rustInputProjection"]["namedArgumentsValidated"],true);
    assert_eq!(result["rustInputProjection"]["parameters"]["count"],"I32");
    assert_eq!(result["sourceExecutionObserved"],true);
    assert_eq!(result["publicationAuthorized"],false);
}

#[test]
fn actual_original_assertions_supply_source_disjoint_contracts_without_test_execution_or_held_acquisition(){
    let entry=json!({"module":"pkg.policy","symbol":"build"});
    let snapshot=json!({"repositoryId":"owner/source-contracts","revision":"exact","files":[
        {"path":"pkg/policy.py","module":"pkg.policy","source":"def build(name, *, ready=False):\n    return {\"name\": name, \"ready\": False}\n"},
        {"path":"pkg/reference.py","module":"pkg.reference","source":"def sample():\n    return True\n"},
        {"path":"tests/test_fit.py","module":"tests.test_fit","source":"from pkg.policy import build as make\ndef test_ready():\n    name = 'alpha'\n    assert make(name, ready=True) == {'name': 'alpha', 'ready': True}\n"},
        {"path":"tests/test_held.py","module":"tests.test_held","source":"import pkg.policy as policy\ndef helper():\n    return True\ndef test_held():\n    assert {'name': 'beta', 'ready': True} == policy.build('beta', ready=True)\n"},
        {"path":"tests/test_shadow.py","module":"tests.test_shadow","source":"from pkg.policy import build as make\ndef test_shadow():\n    make = 'not a callable'\n    assert make('ignored') == True\n"},
        {"path":"tests/test_dynamic.py","module":"tests.test_dynamic","source":"from pkg.policy import *\ndef test_other():\n    assert build('ignored') == True\n"}]});
    let mut scan=json!({"operation":"cognition.engineering.repository.contracts","snapshot":snapshot,"entry":entry,"grant":{"memoryBytes":256<<20}});
    let contracts=loop{let r=execute_cancelable(&scan,&stop()).unwrap();if r["complete"]==true{break r;}scan["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(contracts["state"],"contracts-discovered");
    assert_eq!(contracts["contracts"].as_array().unwrap().len(),2,"{}",contracts["contracts"]);
    let rows=contracts["contracts"].as_array().unwrap();
    let fit=rows.iter().find(|r|r["sourcePath"]=="tests/test_fit.py").unwrap();
    let held=rows.iter().find(|r|r["sourcePath"]=="tests/test_held.py").unwrap();
    assert_eq!(fit["input"],json!({"name":"alpha","ready":true}));assert_eq!(held["input"],json!({"name":"beta","ready":true}));
    assert_ne!(fit["sourceRoot"],held["sourceRoot"]);assert_eq!(fit["observedPass"],false);assert_eq!(held["observedPass"],false);
    let case=|row:&Value,partition:&str|json!({"id":row["id"],"sourceRoot":row["sourceRoot"],"partition":partition,"input":row["input"],"output":row["output"]});
    let mut repair=json!({"operation":"cognition.engineering.repository.repair_workflow","snapshot":snapshot,"entry":entry,
        "automaticReferenceEntries":[{"module":"tests.test_held","symbol":"helper"},{"module":"pkg.reference","symbol":"sample"}],
        "observations":[case(fit,"fit")],"checks":[{"entry":entry,"cases":[case(held,"evaluation")]}],
        "grant":{"steps":32,"executionSteps":128,"memoryBytes":256<<20}});
    let mut rounds=0;let repaired=loop{let r=execute_cancelable(&repair,&stop()).unwrap();if r["complete"]==true{break r;}
        repair["checkpoint"]=r["checkpoint"].clone();rounds+=1;assert!(rounds<2000,"{}",r["progress"]);};
    assert_eq!(repaired["state"],"repository-revision-assessed","{}",repaired["detail"]);
    assert!(repaired["referenceDiscovery"].as_array().unwrap().iter().any(|r|r["entry"]["symbol"]=="helper"&&r["state"]=="not-linked"&&r["detail"].as_str().is_some_and(|s|s.contains("protected"))));
    assert!(repaired["referenceDiscovery"].as_array().unwrap().iter().any(|r|r["entry"]["symbol"]=="sample"&&r["state"]=="linked"));
    assert_eq!(repaired["publicationAuthorized"],false);
}

#[test]
fn rust_contracts_resolve_actual_test_only_module_routes_and_keep_protected_sources_out_of_fit(){
    let entry=json!({"language":"rust","path":"src/policy.rs","symbol":"build"});
    let snapshot=json!({"repositoryId":"owner/rust-contracts","revision":"exact","files":[
        {"path":"src/lib.rs","source":"pub mod policy; pub mod reference; #[cfg(test)] mod fit_contract; #[cfg(test)] mod held_contract;"},
        {"path":"src/policy.rs","source":"use serde_json::{json, Value}; pub fn build(name: &str) -> Value { json!({\"name\": name, \"ready\": false}) }"},
        {"path":"src/reference.rs","source":"use serde_json::{json, Value}; pub fn sample() -> Value { json!(true) }"},
        {"path":"src/fit_contract.rs","source":"use crate::policy::build as make; use serde_json::json; #[test] fn expected() { let name = \"alpha\"; assert_eq!(make(name), json!({\"name\": \"alpha\", \"ready\": true})); }"},
        {"path":"src/held_contract.rs","source":"use super::policy::build; use serde_json::{json, Value}; fn helper() -> Value { json!(true) } #[test] fn expected() { assert_eq!(json!({\"name\": \"beta\", \"ready\": true}), build(\"beta\")); }"},
        {"path":"src/unowned.rs","source":"use crate::policy::build; use serde_json::json; #[test] fn expected() { assert_eq!(build(\"ignored\"),json!(true)); }"}]});
    let mut scan=json!({"operation":"cognition.engineering.repository.contracts","snapshot":snapshot,"entry":entry,"grant":{"memoryBytes":256<<20}});
    let contracts=loop{let r=execute_cancelable(&scan,&stop()).unwrap();if r["complete"]==true{break r;}scan["checkpoint"]=r["checkpoint"].clone();};
    let rows=contracts["contracts"].as_array().unwrap();assert_eq!(rows.len(),2,"{}",contracts["sourceUnits"]);
    let fit=rows.iter().find(|r|r["sourcePath"]=="src/fit_contract.rs").unwrap();
    let held=rows.iter().find(|r|r["sourcePath"]=="src/held_contract.rs").unwrap();
    assert_eq!(fit["input"],json!({"name":"alpha"}));assert_eq!(held["input"],json!({"name":"beta"}));assert_eq!(fit["observedPass"],false);
    assert_ne!(fit["sourceRoot"],held["sourceRoot"]);
    let case=|row:&Value,partition:&str|json!({"id":row["id"],"sourceRoot":row["sourceRoot"],"partition":partition,"input":row["input"],"output":row["output"]});
    let mut repair=json!({"operation":"cognition.engineering.repository.repair_workflow","snapshot":snapshot,"entry":entry,
        "automaticReferenceEntries":[{"language":"rust","path":"src/held_contract.rs","symbol":"helper"},{"language":"rust","path":"src/reference.rs","symbol":"sample"}],
        "observations":[case(fit,"fit")],"checks":[{"entry":entry,"cases":[case(held,"evaluation")]}],
        "grant":{"steps":32,"executionSteps":128,"memoryBytes":256<<20}});
    let mut rounds=0;let repaired=loop{let r=execute_cancelable(&repair,&stop()).unwrap();if r["complete"]==true{break r;}
        repair["checkpoint"]=r["checkpoint"].clone();rounds+=1;assert!(rounds<2000,"{}",r["progress"]);};
    assert_eq!(repaired["state"],"repository-revision-assessed","{}",repaired["detail"]);
    assert!(repaired["referenceDiscovery"].as_array().unwrap().iter().any(|r|r["entry"]["symbol"]=="helper"&&r["state"]=="not-linked"&&r["detail"].as_str().is_some_and(|s|s.contains("protected"))));
    assert_eq!(repaired["publicationAuthorized"],false);
}

#[test]
fn repository_maintenance_cooperatively_discovers_assesses_and_repairs_independent_original_entries(){
    let python=json!({"module":"pkg.policy","symbol":"build"});
    let rust=json!({"language":"rust","path":"src/policy.rs","symbol":"build"});
    let no_contract=json!({"module":"pkg.reference","symbol":"sample"});
    let snapshot=json!({"repositoryId":"owner/maintenance","revision":"exact","files":[
        {"path":"pkg/policy.py","module":"pkg.policy","source":"def build(name):\n    return {\"name\": name, \"ready\": False}\n"},
        {"path":"pkg/reference.py","module":"pkg.reference","source":"def sample():\n    return True\n"},
        {"path":"tests/test_fit.py","module":"tests.test_fit","source":"from pkg.policy import build\ndef test_ready():\n    assert build('alpha') == {'name':'alpha','ready':True}\n"},
        {"path":"tests/test_held.py","module":"tests.test_held","source":"from pkg.policy import build\ndef test_ready():\n    assert build('beta') == {'name':'beta','ready':True}\n"},
        {"path":"src/lib.rs","source":"pub mod policy; #[cfg(test)] mod fit_contract; #[cfg(test)] mod held_contract;"},
        {"path":"src/policy.rs","source":"use serde_json::{json, Value}; pub fn build(name: &str) -> Value { json!({\"name\": name, \"ready\": true}) }"},
        {"path":"src/fit_contract.rs","source":"use crate::policy::build; use serde_json::json; #[test] fn expected() { assert_eq!(build(\"alpha\"), json!({\"name\": \"alpha\", \"ready\": true})); }"},
        {"path":"src/held_contract.rs","source":"use super::policy::build; use serde_json::json; #[test] fn expected() { assert_eq!(build(\"beta\"), json!({\"name\": \"beta\", \"ready\": true})); }"}]});
    let mut request=json!({"operation":"cognition.engineering.repository.maintain","snapshot":snapshot,"entries":[python,rust,no_contract],
        "grant":{"steps":32,"executionSteps":128,"memoryBytes":256<<20}});
    let mut quanta=0;let mut independently_progressed=false;
    let result=loop{let r=execute_cancelable(&request,&stop()).unwrap();
        if r["complete"]==true{break r;}
        let jobs=r["checkpoint"]["state"]["jobs"].as_array().unwrap();
        if jobs[0]["phase"]=="repair"&&jobs[1]["phase"]!="contracts"{independently_progressed=true;}
        request["checkpoint"]=r["checkpoint"].clone();quanta+=1;assert!(quanta<2000,"{}",r["progress"]);
    };
    assert!(independently_progressed);
    assert_eq!(result["state"],"maintenance-assessment-completed");
    assert_eq!(result["entriesExamined"],3);assert_eq!(result["entriesAssessed"],2);assert_eq!(result["assessedRevisionProposals"],1);
    assert_eq!(result["entries"][0]["state"],"revision-proposed-and-assessed","{}",result["entries"][0]["detail"]["detail"]);
    assert_eq!(result["entries"][1]["state"],"original-contracts-assessed");assert_eq!(result["entries"][1]["detail"]["assessment"]["passed"],true);
    assert_eq!(result["entries"][2]["state"],"independent-contract-evidence-required");
    assert_eq!(result["independentEntryProposalsCombined"],false);assert_eq!(result["publicationAuthorized"],false);assert_eq!(result["objectiveComplete"],false);
}

#[test]
fn repository_maintenance_reserves_actual_caller_contracts_before_target_repair(){
    let target=json!({"module":"pkg.policy","symbol":"build"});
    let caller=json!({"module":"pkg.consumer","symbol":"compose"});
    let reference=json!({"module":"pkg.reference","symbol":"sample"});
    for (expected,terminal) in [(true,"revision-proposed-and-assessed"),(false,"repository-revision-rejected")]{
        let expected_py=if expected{"True"}else{"False"};
        let snapshot=json!({"repositoryId":"owner/caller-maintenance","revision":"exact","files":[
            {"path":"pkg/policy.py","module":"pkg.policy","source":"def build(name):\n    return {\"name\": name, \"ready\": False}\n"},
            {"path":"pkg/consumer.py","module":"pkg.consumer","source":"from .policy import build\ndef compose(name):\n    return {\"task\": build(name)}\n"},
            {"path":"pkg/reference.py","module":"pkg.reference","source":"def sample():\n    return True\n"},
            {"path":"tests/a_fit.py","module":"tests.a_fit","source":"from pkg.policy import build\nfrom pkg.consumer import compose\ndef test_ready():\n    assert build('alpha') == {'name':'alpha','ready':True}\n    assert compose('alpha') == {'task':{'name':'alpha','ready':True}}\n"},
            {"path":"tests/b_target.py","module":"tests.b_target","source":"from pkg.policy import build\ndef test_ready():\n    assert build('beta') == {'name':'beta','ready':True}\n"},
            {"path":"tests/c_caller.py","module":"tests.c_caller","source":format!("from pkg.consumer import compose\ndef test_consumer():\n    assert compose('gamma') == {{'task':{{'name':'gamma','ready':{expected_py}}}}}\n")} ]});
        let mut request=json!({"operation":"cognition.engineering.repository.maintain","snapshot":snapshot,"entries":[target,caller,reference],
            "grant":{"steps":32,"executionSteps":128,"memoryBytes":256<<20}});
        let mut quanta=0;
        // This regression qualifies the prerequisite proposal, not a second
        // unrelated attempt to rewrite the caller against the old tree. The
        // cooperative all-entry settlement is verified by the preceding test.
        let job=loop{
            let r=execute_cancelable(&request,&stop()).unwrap();
            if r["complete"]==true{break r["entries"][0].clone();}
            let row=&r["checkpoint"]["state"]["jobs"][0];
            if row["phase"]=="settled"{break row.clone();}
            request["checkpoint"]=r["checkpoint"].clone();quanta+=1;assert!(quanta<3000,"{}",r["progress"]);
        };
        assert_eq!(job["state"],terminal,"{}",job["detail"]["detail"]);
        assert_eq!(job["callerEvidence"][0]["entry"],caller);
        assert_eq!(job["callerEvidence"][0]["independentCases"],1);
        assert_eq!(job["callerEvidence"][0]["fitOrSelectionCasesExcluded"],1);
        let assessments=job["detail"]["assessment"].as_array().unwrap();
        assert!(assessments.iter().any(|row|row["entry"]==caller),"missing actual caller replay: {assessments:?}");
        assert_eq!(job["detail"]["detail"]["declaredCasesPassed"],expected);
        assert_eq!(job["detail"]["publicationAuthorized"],false);
    }
}

#[test]
fn repository_assembly_relinks_two_actual_nonoverlapping_proposals_and_rechecks_original_contracts(){
    let build=json!({"module":"pkg.policy","symbol":"build"});
    let prepare=json!({"module":"pkg.policy","symbol":"prepare"});
    let reference=json!({"module":"pkg.reference","symbol":"sample"});
    let original="def build(name):\n    return {\"name\": name, \"ready\": False}\n\ndef prepare(name):\n    return {\"name\": name, \"valid\": False}\n";
    let snapshot=json!({"repositoryId":"owner/assembly","revision":"exact","files":[
        {"path":"pkg/policy.py","module":"pkg.policy","source":original},
        {"path":"pkg/reference.py","module":"pkg.reference","source":"def sample():\n    return True\n"},
        {"path":"tests/a_fit.py","module":"tests.a_fit","source":"from pkg.policy import build, prepare\ndef test_ready():\n    assert build('alpha') == {'name':'alpha','ready':True}\n    assert prepare('alpha') == {'name':'alpha','valid':True}\n"},
        {"path":"tests/b_held.py","module":"tests.b_held","source":"from pkg.policy import build, prepare\ndef test_ready():\n    assert build('beta') == {'name':'beta','ready':True}\n    assert prepare('beta') == {'name':'beta','valid':True}\n"}]});
    let mut repair=json!({"operation":"cognition.engineering.repository.maintain","snapshot":snapshot,"entries":[build,prepare,reference],
        "referenceEntries":[reference],"grant":{"steps":32,"executionSteps":128,"memoryBytes":256<<20}});
    let mut quanta=0;
    let maintenance=loop{let r=execute_cancelable(&repair,&stop()).unwrap();
        if r["complete"]==true{break r;}
        repair["checkpoint"]=r["checkpoint"].clone();quanta+=1;assert!(quanta<3000,"{}",r["progress"]);
    };
    assert_eq!(maintenance["assessedRevisionProposals"],2);
    let mut assembly=json!({"operation":"cognition.engineering.repository.assemble","snapshot":snapshot,"maintenance":maintenance,
        "grant":{"steps":32,"executionSteps":128,"memoryBytes":256<<20}});
    let mut quanta=0;let draft=loop{let r=execute_cancelable(&assembly,&stop()).unwrap();
        if r["complete"]==true{break r;}
        assembly["checkpoint"]=r["checkpoint"].clone();quanta+=1;assert!(quanta<1000,"{}",r["progress"]);
    };
    assert_eq!(draft["state"],"draft-contracts-assessed","{}",draft["entries"]);
    assert_eq!(draft["draft"]["proposals"],2);assert_eq!(draft["draft"]["changes"].as_array().unwrap().len(),1);
    assert_eq!(draft["assessedEntries"],2);assert_eq!(draft["unassessedEntries"],1);assert_eq!(draft["originalSnapshotModified"],false);
    assert_eq!(draft["independentEntryProposalsCombined"],true);assert_eq!(draft["publicationAuthorized"],false);
    assert_eq!(draft["generalRepositoryQualification"],false);assert_eq!(draft["independentGeneralizationEstablished"],false);
    let revised=draft["draft"]["changes"][0]["replacementSource"].as_str().unwrap();
    assert!(revised.contains("def build(name)")&&revised.contains("def prepare(name)")&&!revised.contains("False"));
    assert_eq!(snapshot["files"][0]["source"],original);
    // Compatibility is not final qualification, and the original source may
    // not be silently substituted even under the same named repository revision.
    assembly.as_object_mut().unwrap().remove("checkpoint");
    assembly["snapshot"]["files"][1]["source"]=json!("def sample():\n    return False\n");
    assert!(execute_cancelable(&assembly,&stop()).unwrap_err().starts_with("E_REVISION:"));
}

#[test]
fn repository_learning_acquires_original_mechanisms_with_one_prospective_source_partition(){
    let one=json!({"module":"pkg.source","symbol":"build"});
    let two=json!({"module":"pkg.source","symbol":"prepare"});
    let bad=json!({"module":"pkg.source","symbol":"broken"});
    let snapshot=json!({"repositoryId":"owner/learning","revision":"exact","files":[
        {"path":"pkg/source.py","module":"pkg.source","source":"def build(name):\n    return {\"name\": name, \"ready\": True}\n\ndef prepare(name):\n    return {\"name\": name, \"valid\": False}\n\ndef broken(name):\n    return {\"name\": name, \"ready\": False}\n"},
        {"path":"tests/a_fit.py","module":"tests.a_fit","source":"from pkg.source import build, prepare, broken\ndef test_values():\n    assert build('alpha') == {'name':'alpha','ready':True}\n    assert prepare('alpha') == {'name':'alpha','valid':False}\n    assert broken('alpha') == {'name':'alpha','ready':True}\n"},
        {"path":"tests/b_held.py","module":"tests.b_held","source":"from pkg.source import build, prepare, broken\ndef test_values():\n    assert build('beta') == {'name':'beta','ready':True}\n    assert prepare('beta') == {'name':'beta','valid':False}\n    assert broken('beta') == {'name':'beta','ready':True}\n"}]});
    let base=crate::cognition::language::execute_cancelable(&json!({"operation":"cognition.language.bootstrap"}),&stop()).unwrap();
    let mut request=json!({"operation":"cognition.language.acquire_repository","snapshot":snapshot,"entries":[one,two,bad],"language":"en",
        "reviewedGoal":{"schema":"asterion.control.reviewed-goal-replay-request/1","predecessorRevision":base["model"]["revision"],
            "sourceRoot":"owner/original-reviewed-goal","objective":{"inputs":["delta"],"target":{"name":"delta","valid":false}}},
        "grant":{"steps":32,"executionSteps":128,"memoryBytes":4<<20}});
    let mut count=0;let mut assigned=false;let mut original_pin_checked=false;let mut memory_renewals=0;
    let result=loop{
        let r=crate::cognition::language::execute_cancelable(&request,&stop()).unwrap();
        if r["complete"]==true{break r;}
        let state=&r["checkpoint"]["state"];
        if state["phase"]=="acquire"&&state["cursor"]==0&&state["acquired"]==0{
            assert_eq!(state["partition"].as_object().unwrap().len(),2);assigned=true;
        }
        request["checkpoint"]=r["checkpoint"].clone();
        if let Some(needed)=super::memory_need(&r["blocker"]){
            let previous=request["grant"]["memoryBytes"].as_u64().unwrap();
            assert!(needed>previous,"a child-relative memory demand escaped to the parent: {}, grant {}",r["blocker"],previous);
            request["grant"]["memoryBytes"]=json!(needed);memory_renewals+=1;
        }
        if !original_pin_checked{
            let mut changed=request.clone();changed["reviewedGoal"]["objective"]["target"]["name"]=json!("changed");
            assert!(crate::cognition::language::execute_cancelable(&changed,&stop()).unwrap_err().starts_with("E_REVISION"));
            original_pin_checked=true;
        }
        count+=1;assert!(count<1000,"{}",r["progress"]);
    };
    assert!(assigned&&original_pin_checked&&memory_renewals>0);
    assert_eq!(result["state"],"grounded-within-repository-contracts");
    let replay=&result["reviewedGoalReplay"];
    assert_eq!(replay["sourceRoot"],"owner/original-reviewed-goal");
    assert_eq!(replay["evaluatedModelRevision"],result["model"]["revision"]);
    assert_eq!(replay["state"],"goal-achieved");
    assert_eq!(replay["goalEstablishedWithinCandidate"],true);
    assert_eq!(replay["result"],json!({"name":"delta","valid":false}));
    assert_eq!(replay["activationAuthorized"],false);
    assert_eq!(replay["externalEffectsAuthorized"],false);
    assert_eq!(result["objectiveComplete"],false);
    assert_eq!(result["acquiredConcepts"],2);assert_eq!(result["entries"][2]["state"],"unresolved");
    assert_eq!(result["externalEffectsAuthorized"],false);assert_eq!(result["activationAuthorized"],false);
    assert_eq!(result["sourceRolesAssignedBeforeCandidateExecution"],true);
    let lexemes=result["model"]["grammar"]["lexemes"].as_array().unwrap();
    let lexeme=lexemes.iter().find(|row|row["lemma"]=="prepare"&&row["id"].as_str().unwrap_or("").starts_with("repository-concept:")).unwrap()["id"].clone();
    assert!(!lexemes.iter().any(|row|row["lemma"]=="broken"&&row["id"].as_str().unwrap_or("").starts_with("repository-concept:")));
    let applied=crate::cognition::language::execute_cancelable(&json!({"operation":"cognition.language.apply_grounded","model":result["model"],"lexeme":lexeme,
        "input":{"name":"novel-source-value"},"grant":{"executionSteps":1000,"memoryBytes":64<<20}}),&stop()).unwrap();
    assert_eq!(applied["result"],json!({"name":"novel-source-value","valid":false}));
    let mut goal=json!({"operation":"cognition.language.solve_grounded_goal","model":result["model"],"inputs":["unfamiliar-objective"],
        "target":{"name":"unfamiliar-objective","valid":false},"sourceRoot":"owner/new-repository-goal","grant":{"steps":32,"executionSteps":128,"memoryBytes":256<<20}});
    let mut rounds=0;let solved=loop{let r=crate::cognition::language::execute_cancelable(&goal,&stop()).unwrap();
        if r["state"]!="suspended"{break r;}
        goal["checkpoint"]=r["checkpoint"].clone();rounds+=1;assert!(rounds<2000,"{}",r["progress"]);
    };
    assert_eq!(solved["state"],"goal-achieved");
    assert_eq!(solved["result"],goal["target"]);assert_eq!(solved["independentReplayVerified"],true);
    assert_eq!(solved["discoveredComposition"][0]["lexeme"],lexeme);
}

#[test]
fn original_contract_discovery_batches_exact_ascii_exclusions_without_losing_alias_or_unicode_routes(){
    let entry=json!({"module":"pkg.policy","symbol":"build"});
    let mut files=vec![json!({"path":"pkg/policy.py","module":"pkg.policy","source":"def build(name):\n    return {\"name\": name, \"ready\": True}\n"})];
    for i in 0..96{files.push(json!({"path":format!("pkg/unrelated_{i}.py"),"module":format!("pkg.unrelated_{i}"),"source":format!("def unrelated_{i}():\n    return 17\n")}));}
    files.push(json!({"path":"tests/a_fit.py","module":"tests.a_fit","source":"from pkg.policy import build as make\ndef test_values():\n    assert make('alpha') == {'name':'alpha','ready':True}\n"}));
    files.push(json!({"path":"tests/b_held.py","module":"tests.b_held","source":"# Unicode évidence\nfrom pkg.policy import build\ndef test_values():\n    assert build('beta') == {'name':'beta','ready':True}\n"}));
    files.push(json!({"path":"tests/c_unicode.py","module":"tests.c_unicode","source":"# Unicode symbol normalization not assumed: é\ndef unrelated():\n    return 17\n"}));
    let mut request=json!({"operation":"cognition.engineering.repository.contracts","snapshot":{"repositoryId":"owner/large-index","revision":"exact","files":files},
        "entry":entry,"grant":{"steps":128,"memoryBytes":256<<20}});
    let mut quanta=0;let result=loop{let r=execute_cancelable(&request,&stop()).unwrap();
        if r["complete"]==true{break r;}
        request["checkpoint"]=r["checkpoint"].clone();quanta+=1;assert!(quanta<10,"Exact exclusions did not batch: {}",r["progress"]);
    };
    assert_eq!(result["contracts"].as_array().unwrap().len(),2);
    let units=result["sourceUnits"].as_array().unwrap();
    assert_eq!(units.iter().filter(|row|row["state"]=="original-ascii-symbol-absent").count(),96);
    assert!(units.iter().any(|row|row["path"]=="tests/c_unicode.py"&&row["state"]=="scanned-static-assertions"));
    assert!(result["contracts"].as_array().unwrap().iter().any(|row|row["sourcePath"]=="tests/a_fit.py"));
}

#[test]
fn exact_structural_fit_constraints_prune_partial_terms_without_eliminating_novel_composition(){
    let grammar=json!({"schema":"asterion.control.program-productions/1","start":"object","functions":{},"sourceDigests":{},"productions":[
        production("wrong-outer-structure","object",json!({"op":"record","fields":{"wrong":{"$hole":"part","type":"string"}}})),
        production("wrong-fixed-field","object",json!({"op":"record","fields":{"kind":{"op":"const","value":"other"},"item":{"$hole":"part","type":"string"}}})),
        production("desired-record-structure","object",json!({"op":"record","fields":{"kind":{"op":"const","value":"record"},"item":{"$hole":"part","type":"string"}}})),
        production("original-input","string",json!({"op":"input","path":"/name"})),
        production("original-literal","string",json!({"op":"const","value":"not the input"}))
    ]});
    let request=json!({"operation":"cognition.engineering.construct","grammar":grammar,"observations":[
        row("actual-alpha",json!({"name":"alpha"}),json!({"kind":"record","item":"alpha"})),
        row("actual-beta",json!({"name":"beta"}),json!({"kind":"record","item":"beta"}))
    ],"grant":{"steps":10000,"executionSteps":128,"memoryBytes":256<<20}});
    let result=seek(execute_cancelable(&request,&stop()).unwrap(),10000);
    assert_eq!(result["state"],"candidate");assert!(result["receipt"]["structurallyRefutedTerms"].as_u64().unwrap()>=2);
    assert_eq!(result["receipt"]["executedTotal"],1);
    assert_eq!(result["candidate"]["fit"]["allObservedCasesMatched"],true);
    assert_eq!(result["candidate"]["program"]["body"]["fields"]["item"],json!({"op":"input","path":"/name"}));
    let evaluation=execute_cancelable(&json!({"operation":"cognition.engineering.evaluate","candidate":result["candidate"],"cases":[{
        "id":"independent-new-record","sourceRoot":"independent:new-structural-record","partition":"evaluation","input":{"name":"unfamiliar"},"output":{"kind":"record","item":"unfamiliar"}}],"grant":{"executionSteps":4096}}),&stop()).unwrap();
    assert_eq!(evaluation["passed"],true);assert_eq!(evaluation["activationAuthorized"],false);
}

#[test]
fn kotlin_original_value_semantics_link_across_packages_and_execute_exact_int_overflow(){
    let snapshot=json!({"repositoryId":"owner/kotlin-app","revision":"original","files":[
        {"path":"src/main/kotlin/core/Policy.kt","source":"package app.core\nfun step(count: Int): Int = count + 1\n"},
        {"path":"src/main/kotlin/ui/State.kt","source":"package app.ui\nimport app.core.step as advance\nfun next(count: Int): Int = advance(count)\nfun tag(ready: Boolean, name: String): String {\n val prefix = if (ready) \"Ready: \" else \"Wait: \"\n return \"$prefix$name\"\n}\n"}
    ]});
    let entry=json!({"language":"kotlin","path":"src/main/kotlin/ui/State.kt","symbol":"next","parameterTypes":["Int"]});
    let linked=execute_cancelable(&json!({"operation":"cognition.engineering.repository.import","snapshot":snapshot,"entry":entry}),&stop()).unwrap();
    assert_eq!(linked["state"],"linked");assert_eq!(linked["sourceClosure"].as_array().unwrap().len(),2);
    assert!(linked["resolvedSymbols"].as_array().unwrap().iter().any(|row|row["symbol"]=="step"&&row["path"]=="src/main/kotlin/core/Policy.kt"));
    let execute=|entry:Value,input:Value|{let mut q=json!({"operation":"cognition.engineering.repository.execute_workflow","snapshot":snapshot,"entry":entry,"input":input,"grant":{"steps":128,"memoryBytes":256<<20}});for _ in 0..100{let result=execute_cancelable(&q,&stop()).unwrap();if result["complete"]==true{return result;}q["checkpoint"]=result["checkpoint"].clone();}panic!("Kotlin execution fixture did not settle")};
    let computed=execute(entry.clone(),json!({"count":i32::MAX}));assert_eq!(computed["state"],"repository-computed","{computed}");assert_eq!(computed["result"],json!(i32::MIN));assert_eq!(computed["ambientCodeExecuted"],false);
    let invalid=execute(entry.clone(),json!({"count":"wrong"}));assert_eq!(invalid["state"],"repository-computation-unresolved");assert_eq!(invalid["sourceExecutionObserved"],false);
    let tag=json!({"language":"kotlin","path":"src/main/kotlin/ui/State.kt","symbol":"tag","parameterTypes":["Boolean","String"]});
    let value=execute(tag,json!({"ready":true,"name":"Nexus"}));assert_eq!(value["state"],"repository-computed","{value}");assert_eq!(value["result"],"Ready: Nexus");
    let mut ambiguous=snapshot.clone();ambiguous["files"].as_array_mut().unwrap().push(json!({"path":"src/main/kotlin/core/Duplicate.kt","source":"package app.core\nfun step(count: Int): Int = count\n"}));
    assert!(execute_cancelable(&json!({"operation":"cognition.engineering.repository.import","snapshot":ambiguous,"entry":entry}),&stop()).is_err());
}

#[test]
fn kotlin_original_test_contracts_drive_native_repair_and_downstream_replay(){
    let snapshot=json!({"repositoryId":"owner/kotlin-repair","revision":"original","files":[
        {"path":"src/main/kotlin/app/Badge.kt","source":"package app\nfun badge(ready: Boolean): String = \"wrong\"\n"},
        {"path":"src/main/kotlin/app/Reference.kt","source":"package app\nfun reference(ready: Boolean): String = if (ready) \"ready\" else \"idle\"\n"},
        {"path":"src/main/kotlin/app/Caller.kt","source":"package app\nfun wrapper(ready: Boolean): String = badge(ready)\n"},
        {"path":"src/test/kotlin/app/BadgeFit.kt","source":"package app\nimport kotlin.test.Test\nimport kotlin.test.assertEquals\nclass BadgeFit { @Test fun fit() { assertEquals(\"ready\", badge(true)); assertEquals(\"idle\", badge(false)) } }\n"},
        {"path":"src/test/kotlin/app/BadgeHeld.kt","source":"package app\nimport kotlin.test.Test\nimport kotlin.test.assertEquals\nclass BadgeHeld { @Test fun held() { assertEquals(\"idle\", badge(false)) } }\n"},
        {"path":"src/test/kotlin/app/CallerHeld.kt","source":"package app\nimport kotlin.test.Test\nimport kotlin.test.assertEquals\nclass CallerHeld { @Test fun held() { assertEquals(\"idle\", wrapper(false)) } }\n"}
    ]});
    let entry=json!({"language":"kotlin","path":"src/main/kotlin/app/Badge.kt","symbol":"badge","parameterTypes":["Boolean"]});
    let reference=json!({"language":"kotlin","path":"src/main/kotlin/app/Reference.kt","symbol":"reference","parameterTypes":["Boolean"]});
    let caller=json!({"language":"kotlin","path":"src/main/kotlin/app/Caller.kt","symbol":"wrapper","parameterTypes":["Boolean"]});
    let mut scan=json!({"operation":"cognition.engineering.repository.contracts","snapshot":snapshot,"entry":entry,"grant":{"memoryBytes":256<<20}});
    let contracts=loop{let r=execute_cancelable(&scan,&stop()).unwrap();if r["complete"]==true{break r;}scan["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(contracts["contracts"].as_array().unwrap().len(),3,"{contracts}");
    assert!(contracts["contracts"].as_array().unwrap().iter().all(|row|row["observedPass"]==false));
    let mut q=json!({"operation":"cognition.engineering.repository.maintain","snapshot":snapshot,"entries":[entry,reference,caller],"grant":{"steps":128,"executionSteps":128,"memoryBytes":256<<20}});
    let mut result=Value::Null;for _ in 0..2500{let r=execute_cancelable(&q,&stop()).unwrap();if r["complete"]==true{result=r;break;}q["checkpoint"]=r["checkpoint"].clone();}
    assert_eq!(result["state"],"maintenance-assessment-completed","{result}");
    let rows=result["entries"].as_array().unwrap();let target=rows.iter().find(|row|row["entry"]==entry).unwrap();
    assert_eq!(target["state"],"revision-proposed-and-assessed","{target}");
    let proposal=&target["detail"]["proposal"];assert_eq!(proposal["originalSnapshotModified"],false);assert_eq!(proposal["publicationAuthorized"],false);
    let source=proposal["patch"]["replacementSource"].as_str().unwrap();assert!(source.contains("fun badge(ready: Boolean): String")&&!source.contains("wrong"));
    assert!(target["detail"]["assessment"].as_array().unwrap().iter().any(|row|row["entry"]==caller&&row["role"]=="relinkedBehavior"&&row["passed"]==true));
}

#[test]
fn kotlin_android_declared_architecture_preserves_module_and_source_scope(){
    let snapshot=json!({"repositoryId":"owner/android-architecture","revision":"exact","files":[
        {"path":"settings.gradle.kts","source":r#"rootProject.name = "Example"
include(":app", ":core", ":other")
for (module in listOf("core", "other")) {
 project(":$module").projectDir = file("vendor/$module")
}
project(":core").projectDir = file("modules/core")
"#},
        {"path":"app/build.gradle.kts","source":r#"plugins {
 id("com.android.application") version "8.9.0"
 alias(libs.plugins.kotlin.android)
}
android {
 namespace = "app.ui"
 compileSdk = 36
 defaultConfig { minSdk = 26 }
 buildFeatures { compose = true }
}
dependencies {
 implementation(project(":core"))
 implementation(project(":other"))
 implementation(libs.androidx.activity.compose)
}
"#},
        {"path":"app/src/Main.kt","source":r#"package app.ui
import androidx.compose.runtime.Composable
import androidx.activity.ComponentActivity
import app.core.format as formatTitle
class MainActivity : ComponentActivity() {
 override fun onCreate() { setContent { Screen() } }
}
@Composable
fun Screen() { Text(formatTitle("example")) }
"#},
        {"path":"modules/core/build.gradle.kts","source":"plugins { id(\"org.jetbrains.kotlin.jvm\") }\n"},
        {"path":"vendor/other/build.gradle.kts","source":"plugins { id(\"org.jetbrains.kotlin.jvm\") }\n"},
        {"path":"modules/core/Format.kt","source":"package app.core\nfun format(title: String): String = title\n"},
        {"path":"modules/core/Other.java","source":"package app.other; class Other { static String format(String x){return x;} }"}
    ]});
    let mut q=json!({"operation":"cognition.engineering.repository.index","snapshot":snapshot,"grant":{"work":5,"memoryBytes":256<<20}});
    let first=execute_cancelable(&q,&stop()).unwrap();assert_eq!(first["progress"]["filesProcessed"],5);
    // Migrate an actual retained profile-4 cursor rather than restarting
    // unrelated Kotlin and Java source units.
    let mut old=first["checkpoint"]["state"].clone();old["structuralProfile"]=json!(4);
    let mut stale=0;let mut original_java=Value::Null;
    for unit in old["units"].as_array_mut().unwrap(){
        if unit["file"]["gradleStructure"].is_object(){unit["file"]["gradleStructure"]["schema"]=json!("asterion.control.gradle-kotlin-declarations/1");}
        if unit["language"]=="kotlin"{unit["file"]["kotlinSemanticProfile"]=json!(2);unit["file"].as_object_mut().unwrap().remove("kotlinTypeReferences");stale+=1;}
        if unit["language"]=="java"{original_java=unit.clone();}
    }
    assert!(stale>0&&original_java.is_object());
    let pin=asterion_store::operative::digest("control.engineering.repository-index-checkpoint",&old).unwrap();
    q["checkpoint"]=json!({"state":old,"digest":pin});q["grant"]["work"]=json!(2);
    let mut completed=Value::Null;
    for _ in 0..100 {let r=execute_cancelable(&q,&stop()).unwrap();if r["complete"]==true{completed=r;break;}q["checkpoint"]=r["checkpoint"].clone();}
    assert_eq!(completed["state"],"indexed","{completed}");
    assert_eq!(completed["progress"]["kotlinUnitsReindexed"],stale);
    assert!(completed["units"].as_array().unwrap().contains(&original_java));
    let units=completed["units"].as_array().unwrap();
    let unit=|path:&str| units.iter().find(|u|u["path"]==path).unwrap();
    let settings=unit("settings.gradle.kts")["file"]["gradleStructure"]["declarations"].as_array().unwrap();
    assert!(settings.iter().any(|r|r["kind"]=="included-project"&&r["module"]==":core"));
    assert!(settings.iter().any(|r|r["kind"]=="project-directory"&&r["module"]==":core"&&r["value"]["path"]=="modules/core"));
    let build=unit("app/build.gradle.kts")["file"]["gradleStructure"]["declarations"].as_array().unwrap();
    assert!(build.iter().any(|r|r["kind"]=="plugin"&&r["plugin"]["id"]=="com.android.application"));
    assert!(build.iter().any(|r|r["name"]=="namespace"&&r["value"]["value"]=="app.ui"));
    assert!(build.iter().any(|r|r["name"]=="compose"&&r["value"]["value"]==true));
    assert!(build.iter().any(|r|r["kind"]=="dependency"&&r["dependency"]["module"]==":core"));
    assert!(build.iter().all(|r|r["buildExecutionObserved"]==false));
    let main=unit("app/src/Main.kt");let symbols=main["file"]["symbols"].as_array().unwrap();
    let screen=symbols.iter().find(|r|r["name"]=="Screen").unwrap();
    assert!(screen["kotlinAnnotations"].as_array().unwrap().iter().any(|r|r["qualifiedName"]=="androidx.compose.runtime.Composable"),"{screen}");
    let activity=symbols.iter().find(|r|r["name"]=="MainActivity").unwrap();
    assert!(activity["kotlinSupertypes"].as_array().unwrap().iter().any(|r|r["qualifiedName"]=="androidx.activity.ComponentActivity"),"{activity}");
    let links=completed["links"].as_array().unwrap();
    let alias=links.iter().find(|r|r["target"]=="formatTitle").unwrap();
    assert_eq!(alias["kotlinLexicalScope"]["candidateSymbols"][0]["path"],"modules/core/Format.kt","{alias}");
    assert_eq!(alias["kotlinLexicalScope"]["candidateSymbols"].as_array().unwrap().len(),1);
    assert!(links.iter().any(|r|r["target"]=="setContent"&&r["path"]=="app/src/Main.kt"));
    let project=links.iter().find(|r|r["kind"]=="gradle-project-link"&&r["path"]=="app/build.gradle.kts"&&r["target"]==":core").unwrap();
    assert_eq!(project["candidateSourcePaths"],json!(["modules/core/build.gradle.kts"]));
    assert_eq!(project["settingsSourcePath"],"settings.gradle.kts");
    assert_eq!(project["declaredProjectDirectory"],"modules/core");
    assert_eq!(project["buildExecutionObserved"],false);
    let other=links.iter().find(|r|r["kind"]=="gradle-project-link"&&r["path"]=="app/build.gradle.kts"&&r["target"]==":other").unwrap();
    assert_eq!(other["candidateSourcePaths"],json!(["vendor/other/build.gradle.kts"]));
    assert!(settings.iter().any(|r|r["module"]==":other"&&r["value"]["path"]=="vendor/other"&&r["staticLiteralBindings"]["module"]=="other"));
    let app_owner=links.iter().find(|r|r["kind"]=="gradle-source-owner"&&r["path"]=="app/src/Main.kt").unwrap();
    assert_eq!(app_owner["ownerCandidates"][0]["module"],":app");assert_eq!(app_owner["ownerCandidates"][0]["candidateBuildPaths"],json!(["app/build.gradle.kts"]));
    let core_owner=links.iter().find(|r|r["kind"]=="gradle-source-owner"&&r["path"]=="modules/core/Format.kt").unwrap();
    assert_eq!(core_owner["ownerCandidates"][0]["module"],":core");assert_eq!(core_owner["ownerCandidates"][0]["candidateBuildPaths"],json!(["modules/core/build.gradle.kts"]));
    assert_eq!(core_owner["dependencyResolutionObserved"],false);
    assert!(links.iter().any(|r|r["kind"]=="gradle-project-link"&&r["path"]=="settings.gradle.kts"&&r["target"]==":app"&&r["candidateSourcePaths"]==json!(["app/build.gradle.kts"])));
    assert_eq!(completed["ambientCodeExecuted"],false);
}

#[test]
fn kotlin_assembly_combines_actual_disjoint_source_repairs_and_relinks_both_callers(){
    let entry=|path:&str,symbol:&str|json!({"language":"kotlin","path":path,"symbol":symbol,"parameterTypes":["Boolean"]});
    let badge=entry("src/main/kotlin/app/Badge.kt","badge");
    let status=entry("src/main/kotlin/app/Status.kt","status");
    let badge_ref=entry("src/main/kotlin/app/Reference.kt","badgeReference");
    let status_ref=entry("src/main/kotlin/app/Reference.kt","statusReference");
    let badge_caller=entry("src/main/kotlin/app/Caller.kt","badgeView");
    let status_caller=entry("src/main/kotlin/app/Caller.kt","statusView");
    let tests="package app\nimport kotlin.test.Test\nimport kotlin.test.assertEquals\n";
    let snapshot=json!({"repositoryId":"owner/kotlin-assembled","revision":"exact","files":[
        {"path":"src/main/kotlin/app/Badge.kt","source":"package app\nfun badge(flag: Boolean): String = \"broken badge\"\n"},
        {"path":"src/main/kotlin/app/Status.kt","source":"package app\nfun status(flag: Boolean): String = \"broken status\"\n"},
        {"path":"src/main/kotlin/app/Reference.kt","source":"package app\nfun badgeReference(flag: Boolean): String = if (flag) \"ready\" else \"idle\"\nfun statusReference(flag: Boolean): String = if (flag) \"open\" else \"closed\"\n"},
        {"path":"src/main/kotlin/app/Caller.kt","source":"package app\nfun badgeView(flag: Boolean): String = badge(flag)\nfun statusView(flag: Boolean): String = status(flag)\n"},
        {"path":"src/test/kotlin/app/Fit.kt","source":format!("{tests}class Fit {{ @Test fun fit() {{ assertEquals(\"ready\", badge(true)); assertEquals(\"idle\", badge(false)); assertEquals(\"open\", status(true)); assertEquals(\"closed\", status(false)) }} }}\n")},
        {"path":"src/test/kotlin/app/Held.kt","source":format!("{tests}class Held {{ @Test fun held() {{ assertEquals(\"idle\", badge(false)); assertEquals(\"closed\", status(false)) }} }}\n")},
        {"path":"src/test/kotlin/app/CallerHeld.kt","source":format!("{tests}class CallerHeld {{ @Test fun held() {{ assertEquals(\"idle\", badgeView(false)); assertEquals(\"closed\", statusView(false)) }} }}\n")}
    ]});
    let mut q=json!({"operation":"cognition.engineering.repository.maintain","snapshot":snapshot,"entries":[badge,status,badge_ref,status_ref,badge_caller,status_caller],"referenceEntries":[badge_ref,status_ref],"grant":{"steps":128,"executionSteps":128,"memoryBytes":256<<20}});
    let mut maintenance=Value::Null;
    for _ in 0..4000{let r=execute_cancelable(&q,&stop()).unwrap();if r["complete"]==true{maintenance=r;break;}q["checkpoint"]=r["checkpoint"].clone();}
    assert_eq!(maintenance["state"],"maintenance-assessment-completed");
    assert_eq!(maintenance["assessedRevisionProposals"],2,"{}",maintenance["entries"]);
    let mut assemble=json!({"operation":"cognition.engineering.repository.assemble","snapshot":snapshot,"maintenance":maintenance,"grant":{"steps":128,"executionSteps":128,"memoryBytes":256<<20}});
    let mut draft=Value::Null;
    for _ in 0..2000{let r=execute_cancelable(&assemble,&stop()).unwrap();if r["complete"]==true{draft=r;break;}assemble["checkpoint"]=r["checkpoint"].clone();}
    assert_eq!(draft["state"],"draft-contracts-assessed","{}",draft["entries"]);
    assert_eq!(draft["draft"]["changes"].as_array().unwrap().len(),2);
    assert_eq!(draft["draft"]["proposals"],2);
    assert_eq!(draft["assessedEntries"],4);
    assert_eq!(draft["publicationAuthorized"],false);
    assert_eq!(draft["originalSnapshotModified"],false);
    for change in draft["draft"]["changes"].as_array().unwrap(){assert!(!change["replacementSource"].as_str().unwrap().contains("broken"));}
}

#[test]
fn kotlin_original_nullable_contracts_elvis_safe_calls_and_immutable_smart_casts(){
    let snapshot=json!({"repositoryId":"owner/kotlin-nullable-values","revision":"exact","files":[
        {"path":"src/main/kotlin/core/Policy.kt","source":"package core\nfun title(value: String?): String = value ?: \"Untitled\"\nfun empty(value: String?): Boolean = value?.isEmpty() ?: true\nfun prompt(value: String?): String = if (value == null) \"Missing\" else value + \"!\"\nfun present(value: String?): Boolean = value != null && !value.isEmpty()\nfun show(flag: Boolean, value: String?): String? = if (flag) value else null\n"},
        {"path":"src/main/kotlin/app/Caller.kt","source":"package app\nimport core.title as shown\nfun card(value: String?): String = shown(value)\n"},
        {"path":"src/test/kotlin/core/PolicyTest.kt","source":"package core\nimport kotlin.test.Test\nimport kotlin.test.assertEquals\nclass PolicyTest { @Test fun exact() { assertEquals(\"Untitled\", title(null)); assertEquals(\"Nexus\", title(\"Nexus\")) } }\n"}
    ]});
    let entry=|path:&str,symbol:&str,types:Value|json!({"language":"kotlin","path":path,"symbol":symbol,"parameterTypes":types});
    let core=|symbol:&str|entry("src/main/kotlin/core/Policy.kt",symbol,json!(["String?"]));
    let caller=entry("src/main/kotlin/app/Caller.kt","card",json!(["String?"]));
    let execute=|entry:Value,input:Value|{let mut q=json!({"operation":"cognition.engineering.repository.execute_workflow","snapshot":snapshot,"entry":entry,"input":input,"grant":{"steps":128,"memoryBytes":256<<20}});for _ in 0..100{let result=execute_cancelable(&q,&stop()).unwrap();if result["complete"]==true{return result;}q["checkpoint"]=result["checkpoint"].clone();}panic!("Nullable Kotlin did not settle")};
    for (entry,input,want) in [
        (caller.clone(),json!({"value":null}),json!("Untitled")),(caller,json!({"value":"Nexus"}),json!("Nexus")),
        (core("empty"),json!({"value":null}),json!(true)),(core("empty"),json!({"value":"x"}),json!(false)),
        (core("prompt"),json!({"value":null}),json!("Missing")),(core("prompt"),json!({"value":"Nexus"}),json!("Nexus!")),
        (core("present"),json!({"value":null}),json!(false)),(core("present"),json!({"value":"Nexus"}),json!(true)),
        (entry("src/main/kotlin/core/Policy.kt","show",json!(["Boolean","String?"])),json!({"flag":false,"value":"Nexus"}),Value::Null)
    ]{let r=execute(entry,input);assert_eq!(r["state"],"repository-computed","{r}");assert_eq!(r["result"],want);}
    let invalid=execute(core("title"),json!({"value":12}));assert_eq!(invalid["sourceExecutionObserved"],false);
    let mut scan=json!({"operation":"cognition.engineering.repository.contracts","snapshot":snapshot,"entry":core("title"),"grant":{"memoryBytes":256<<20}});
    let contracts=loop{let r=execute_cancelable(&scan,&stop()).unwrap();if r["complete"]==true{break r;}scan["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(contracts["contracts"].as_array().unwrap().len(),2,"{contracts}");
    let linked=execute_cancelable(&json!({"operation":"cognition.engineering.repository.import","snapshot":snapshot,"entry":core("title")}),&stop()).unwrap();
    let proposal=crate::reasoning::source::kotlin::emit(&linked["originalEntryBinding"],snapshot["files"][0]["source"].as_str().unwrap(),&linked["program"],&linked,&core("title")).unwrap();
    assert!(proposal["replacementSource"].as_str().unwrap().contains("?:"));
}

#[test]
fn kotlin_declared_types_recover_actual_android_lifecycle_generic_and_compose_source_relationships(){
    let snapshot=json!({"repositoryId":"owner/kotlin-type-graph","revision":"exact","files":[
        {"path":"app/MainActivity.kt","source":r#"package app
import android.app.Activity
import android.os.Bundle
import androidx.compose.runtime.Composable
import app.core.Entry
import app.core.State
class MainActivity : Activity() {
 override fun onCreate(savedInstanceState: Bundle?) { setContent { Card(null, emptyList()) { } } }
}
@Composable
fun <T> Card(model: Entry?, items: List<T>, onClick: (Entry) -> Unit): Unit { Text("card") }
fun State< Entry >.present(): Entry? = value
val current: State<Entry?> = State(null)
"#},
        {"path":"core/Entry.kt","source":"package app.core\ndata class Entry(val id: String, val values: List<Int?>)\nclass State<T>(val value: T)\n"},
        {"path":"support/Bundle.java","source":"package android.os; public class Bundle {}"}
    ]});
    let mut q=json!({"operation":"cognition.engineering.repository.index","snapshot":snapshot,"grant":{"work":128,"memoryBytes":256<<20}});
    let mut indexed=Value::Null;for _ in 0..100{let r=execute_cancelable(&q,&stop()).unwrap();if r["complete"]==true{indexed=r;break;}q["checkpoint"]=r["checkpoint"].clone();}
    assert_eq!(indexed["state"],"indexed","{indexed}");
    let units=indexed["units"].as_array().unwrap();let main=units.iter().find(|row|row["path"]=="app/MainActivity.kt").unwrap();
    let symbols=main["file"]["symbols"].as_array().unwrap();
    let on_create=symbols.iter().find(|r|r["name"]=="onCreate"&&r["kotlinDeclarationEvidence"]=="exact-source-declaration").unwrap();
    let bundle=&on_create["kotlinDeclaredTypeHeader"]["parameters"][0]["type"];
    assert_eq!(bundle["qualifiedName"],"android.os.Bundle");assert_eq!(bundle["nullable"],true);
    let card=symbols.iter().find(|r|r["name"]=="Card"&&r["kotlinDeclarationEvidence"]=="exact-source-declaration").unwrap();
    let header=&card["kotlinDeclaredTypeHeader"];assert_eq!(header["parameters"][0]["type"]["qualifiedName"],"app.core.Entry");
    assert_eq!(header["parameters"][1]["type"]["arguments"][0]["type"]["typeParameter"],true);
    assert_eq!(header["parameters"][2]["type"]["kind"],"function");assert_eq!(header["parameters"][2]["type"]["parameters"][0]["type"]["qualifiedName"],"app.core.Entry");
    let extension=symbols.iter().find(|r|r["name"]=="present").unwrap();assert_eq!(extension["kotlinDeclaredTypeHeader"]["receiverType"]["qualifiedName"],"app.core.State");
    let property=symbols.iter().find(|r|r["name"]=="current").unwrap();assert_eq!(property["kotlinDeclaredTypeHeader"]["type"]["arguments"][0]["type"]["nullable"],true);
    let links=indexed["links"].as_array().unwrap();
    assert!(links.iter().any(|r|r["kind"]=="kotlin-type-reference"&&r["owner"]==on_create["id"]&&r["target"]=="Bundle"&&r["candidateSymbols"].as_array().is_some_and(|rows|rows.iter().any(|row|row["path"]=="support/Bundle.java"))));
    assert!(links.iter().any(|r|r["kind"]=="kotlin-type-reference"&&r["owner"]==card["id"]&&r["target"]=="Entry"&&r["candidateSymbols"].as_array().is_some_and(|rows|rows.iter().any(|row|row["path"]=="core/Entry.kt"))));
    assert_eq!(indexed["runtimeBindingEstablished"],false);
}

#[test]
fn kotlin_nested_collection_values_execute_source_owned_lambda_transforms_and_contracts(){
    let snapshot=json!({"repositoryId":"owner/kotlin-structured-values","revision":"exact","files":[
        {"path":"src/main/kotlin/core/Items.kt","source":"package core\nfun clean(names: List<String?>): List<String> = names.filter { it != null }.map { it ?: \"unknown\" }\nfun count(names: List<String?>): Int = names.filter { it != null }.size\nfun first(names: List<String>): String? = names.firstOrNull()\nfun nested(flags: List<List<Boolean>>): List<Boolean> = flags.map { row -> row.contains(true) }\nfun active(values: List<Int>): List<Int> = values.filter { it > 0 }.map { it + 1 }\nfun defaults(): List<String> = listOf(\"ready\", \"pending\")\nfun vacant(): List<String> = emptyList<String>()\n"},
        {"path":"src/main/kotlin/app/Caller.kt","source":"package app\nimport core.clean as cleanNames\nfun render(names: List<String?>): List<String> = cleanNames(names)\n"},
        {"path":"src/test/kotlin/core/ItemsTest.kt","source":"package core\nimport kotlin.test.Test\nimport kotlin.test.assertEquals\nclass ItemsTest { @Test fun exact() { assertEquals(listOf(\"B\"), clean(listOf(null, \"B\"))); assertEquals(listOf(\"Q\", \"R\"), clean(listOf(\"Q\", null, \"R\"))) } }\n"}
    ]});
    let entry=|path:&str,symbol:&str,types:Value|json!({"language":"kotlin","path":path,"symbol":symbol,"parameterTypes":types});
    let core=|symbol:&str,types:Value|entry("src/main/kotlin/core/Items.kt",symbol,types);
    let execute=|entry:Value,input:Value|{let mut q=json!({"operation":"cognition.engineering.repository.execute_workflow","snapshot":snapshot,"entry":entry,"input":input,"grant":{"steps":128,"memoryBytes":256<<20}});for _ in 0..100{let result=execute_cancelable(&q,&stop()).unwrap();if result["complete"]==true{return result;}q["checkpoint"]=result["checkpoint"].clone();}panic!("Structured Kotlin did not settle")};
    for (entry,input,want) in [
        (entry("src/main/kotlin/app/Caller.kt","render",json!(["List<String?>"])),json!({"names":[null,"Nexus",null,"Control"]}),json!(["Nexus","Control"])),
        (core("count",json!(["List<String?>"])),json!({"names":[null,"Nexus",null,"Control"]}),json!(2)),
        (core("first",json!(["List<String>"])),json!({"names":[]}),Value::Null),
        (core("first",json!(["List<String>"])),json!({"names":["Files","Nexus"]}),json!("Files")),
        (core("nested",json!(["List<List<Boolean>>"])),json!({"flags":[[false,true],[],[false]]}),json!([true,false,false])),
        (core("active",json!(["List<Int>"])),json!({"values":[0,3,-2,7]}),json!([4,8])),
        (core("defaults",json!([])),json!({}),json!(["ready","pending"])),
        (core("vacant",json!([])),json!({}),json!([]))
    ]{let r=execute(entry,input);assert_eq!(r["state"],"repository-computed","{r}");assert_eq!(r["result"],want);}
    let invalid=execute(core("clean",json!(["List<String?>"])),json!({"names":[12]}));assert_eq!(invalid["sourceExecutionObserved"],false);
    let mut scan=json!({"operation":"cognition.engineering.repository.contracts","snapshot":snapshot,"entry":core("clean",json!(["List<String?>"])),"grant":{"memoryBytes":256<<20}});
    let contracts=loop{let r=execute_cancelable(&scan,&stop()).unwrap();if r["complete"]==true{break r;}scan["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(contracts["contracts"].as_array().unwrap().len(),2,"{contracts}");
    let target=core("clean",json!(["List<String?>"]));let linked=execute_cancelable(&json!({"operation":"cognition.engineering.repository.import","snapshot":snapshot,"entry":target}),&stop()).unwrap();
    let proposal=crate::reasoning::source::kotlin::emit(&linked["originalEntryBinding"],snapshot["files"][0]["source"].as_str().unwrap(),&linked["program"],&linked,&target).unwrap();
    let reconstructed=proposal["replacementSource"].as_str().unwrap();assert!(reconstructed.contains(".filter")&&reconstructed.contains(".map"));
    let mut revised=snapshot.clone();revised["revision"]=json!("reconstructed");revised["files"][0]["source"]=json!(reconstructed);
    let mut replay=json!({"operation":"cognition.engineering.repository.execute_workflow","snapshot":revised,"entry":target,"input":{"names":[null,"held",null,"other"]},"grant":{"steps":128,"memoryBytes":256<<20}});
    let replayed=loop{let r=execute_cancelable(&replay,&stop()).unwrap();if r["complete"]==true{break r;}replay["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(replayed["state"],"repository-computed","{replayed}");assert_eq!(replayed["result"],json!(["held","other"]));
}

#[test]
fn kotlin_original_immutable_record_values_preserve_source_closure_and_reconstruct(){
    let snapshot=json!({"repositoryId":"owner/kotlin-record-values","revision":"exact","files":[
        {"path":"model/Download.kt","source":"package model\ndata class Download(val name: String, val ready: Boolean)\n"},
        {"path":"app/Display.kt","source":"package app\nimport model.Download\nfun readyNames(items: List<Download>): List<String> = items.filter { it.ready }.map { it.name }\nfun build(name: String): Download = Download(name, true)\nfun describe(value: Download?): String = value?.name ?: \"Missing\"\n"}
    ]});
    let entry=|symbol:&str,types:Value|json!({"language":"kotlin","path":"app/Display.kt","symbol":symbol,"parameterTypes":types});
    let execute=|snapshot:&Value,entry:Value,input:Value|{let mut q=json!({"operation":"cognition.engineering.repository.execute_workflow","snapshot":snapshot,"entry":entry,"input":input,"grant":{"steps":128,"memoryBytes":256<<20}});for _ in 0..100{let result=execute_cancelable(&q,&stop()).unwrap();if result["complete"]==true{return result;}q["checkpoint"]=result["checkpoint"].clone();}panic!("Kotlin record computation did not settle")};
    let names=entry("readyNames",json!(["List<Download>"]));
    let input=json!({"items":[{"name":"Nexus","ready":true},{"name":"Files","ready":false},{"name":"Control","ready":true}]});
    for (target,data,want) in [
        (names.clone(),input.clone(),json!(["Nexus","Control"])),
        (entry("build",json!(["String"])),json!({"name":"Nexus"}),json!({"name":"Nexus","ready":true})),
        (entry("describe",json!(["Download?"])),json!({"value":null}),json!("Missing")),
        (entry("describe",json!(["Download?"])),json!({"value":{"name":"Files","ready":false}}),json!("Files"))
    ]{let r=execute(&snapshot,target,data);assert_eq!(r["state"],"repository-computed","{r}");assert_eq!(r["result"],want);}
    let invalid=execute(&snapshot,names.clone(),json!({"items":[{"name":"Nexus","ready":"yes"}]}));assert_eq!(invalid["sourceExecutionObserved"],false);
    let linked=execute_cancelable(&json!({"operation":"cognition.engineering.repository.import","snapshot":snapshot,"entry":names}),&stop()).unwrap();
    assert!(linked["sourceClosure"].as_array().unwrap().iter().any(|row|row["path"]=="model/Download.kt"));
    assert_eq!(linked["recordDeclarations"][0]["qualifiedName"],"model.Download");
    for (target,data,want) in [(names,input,json!(["Nexus","Control"])),(entry("build",json!(["String"])),json!({"name":"Held"}),json!({"name":"Held","ready":true}))]{
        let linked=execute_cancelable(&json!({"operation":"cognition.engineering.repository.import","snapshot":snapshot,"entry":target}),&stop()).unwrap();
        let proposal=crate::reasoning::source::kotlin::emit(&linked["originalEntryBinding"],snapshot["files"][1]["source"].as_str().unwrap(),&linked["program"],&linked,&target).unwrap();
        let mut revised=snapshot.clone();revised["revision"]=json!("reconstructed");revised["files"][1]["source"]=proposal["replacementSource"].clone();
        let replay=execute(&revised,target,data);assert_eq!(replay["state"],"repository-computed","{replay}");assert_eq!(replay["result"],want);
    }
}

#[test]
fn kotlin_original_when_branches_and_named_source_arguments_preserve_order(){
    let snapshot=json!({"repositoryId":"owner/kotlin-state","revision":"exact","files":[
        {"path":"model/State.kt","source":"package model\ndata class State(val message: String, val enabled: Boolean)\nfun title(state: State, prefix: String): String = prefix + state.message\n"},
        {"path":"ui/Display.kt","source":"package ui\nimport model.State\nimport model.title\nfun status(mode: String): String = when (mode) { \"ready\", \"done\" -> \"Available\"; \"waiting\" -> \"Pending\"; else -> \"Unknown\" }\nfun choose(count: Int): String = when { count > 0 -> \"Positive\"; count == 0 -> \"Empty\"; else -> \"Negative\" }\nfun evaluate(mode: String): String { val current = State(enabled = true, message = status(mode)); return title(prefix = \"Task: \", state = current) }\nfun inspect(mode: String): String = when (val current = State(message = mode, enabled = true)) { State(mode, true) -> current.message; else -> \"Other\" }\n"}
    ]});
    let entry=|symbol:&str,ty:&str|json!({"language":"kotlin","path":"ui/Display.kt","symbol":symbol,"parameterTypes":[ty]});
    let execute=|snapshot:&Value,entry:Value,input:Value|{let mut q=json!({"operation":"cognition.engineering.repository.execute_workflow","snapshot":snapshot,"entry":entry,"input":input,"grant":{"steps":128,"memoryBytes":256<<20}});for _ in 0..100{let result=execute_cancelable(&q,&stop()).unwrap();if result["complete"]==true{return result;}q["checkpoint"]=result["checkpoint"].clone();}panic!("Kotlin when/named source computation did not settle")};
    for (target,data,want) in [
        (entry("status","String"),json!({"mode":"done"}),json!("Available")),
        (entry("status","String"),json!({"mode":"waiting"}),json!("Pending")),
        (entry("status","String"),json!({"mode":"other"}),json!("Unknown")),
        (entry("choose","Int"),json!({"count":-3}),json!("Negative")),
        (entry("choose","Int"),json!({"count":0}),json!("Empty")),
        (entry("evaluate","String"),json!({"mode":"ready"}),json!("Task: Available")),
        (entry("inspect","String"),json!({"mode":"held"}),json!("held"))
    ]{let r=execute(&snapshot,target,data);assert_eq!(r["state"],"repository-computed","{r}");assert_eq!(r["result"],want);}
    let target=entry("evaluate","String");let linked=execute_cancelable(&json!({"operation":"cognition.engineering.repository.import","snapshot":snapshot,"entry":target}),&stop()).unwrap();
    let proposal=crate::reasoning::source::kotlin::emit(&linked["originalEntryBinding"],snapshot["files"][1]["source"].as_str().unwrap(),&linked["program"],&linked,&target).unwrap();
    let mut revised=snapshot.clone();revised["revision"]=json!("reconstructed");revised["files"][1]["source"]=proposal["replacementSource"].clone();
    let replay=execute(&revised,target,json!({"mode":"waiting"}));assert_eq!(replay["state"],"repository-computed","{replay}");assert_eq!(replay["result"],"Task: Pending");
}

#[test]
fn android_manifest_and_xml_resource_links_use_original_namespaces_and_source_pins(){
    let snapshot=json!({"repositoryId":"owner/android-manifest-source","revision":"exact","files":[
        {"path":"settings.gradle.kts","source":"include(\":app\")\n"},
        {"path":"app/build.gradle.kts","source":"android {\n namespace = \"app.ui\"\n}\n"},
        {"path":"app/src/main/AndroidManifest.xml","source":r#"<manifest xmlns:a="http://schemas.android.com/apk/res/android"><uses-permission a:name="android.permission.INTERNET"/><application a:theme="@style/AppTheme"><activity a:name=".MainActivity" a:exported="false"><intent-filter><action a:name="android.intent.action.MAIN"/></intent-filter></activity></application></manifest>"#},
        {"path":"app/src/main/java/MainActivity.kt","source":"package app.ui\nclass MainActivity\n"},
        {"path":"app/src/main/res/values/styles.xml","source":"<resources><style name=\"AppTheme\"/></resources>"},
        {"path":"app/src/main/res/layout/main.xml","source":r#"<LinearLayout xmlns:android="http://schemas.android.com/apk/res/android" android:id="@+id/main"><TextView android:text="@string/title"/></LinearLayout>"#}
    ]});
    let mut q=json!({"operation":"cognition.engineering.repository.index","snapshot":snapshot,"grant":{"work":2,"memoryBytes":256<<20}});
    let mut indexed=Value::Null;
    for _ in 0..100{let r=execute_cancelable(&q,&stop()).unwrap();if r["complete"]==true{indexed=r;break;}q["checkpoint"]=r["checkpoint"].clone();}
    assert_eq!(indexed["state"],"indexed","{indexed}");
    let manifest=indexed["units"].as_array().unwrap().iter().find(|r|r["path"]=="app/src/main/AndroidManifest.xml").unwrap();
    assert_eq!(manifest["file"]["androidXml"]["manifestMergeObserved"],false);
    assert!(manifest["file"]["androidXml"]["declarations"].as_array().unwrap().iter().any(|r|r["kind"]=="android-component"&&r["className"]==".MainActivity"&&r["exportedDeclared"]=="false"));
    let links=indexed["links"].as_array().unwrap();
    assert!(links.iter().any(|r|r["kind"]=="android-component-class"&&r["target"]==".MainActivity"&&r["candidateSymbols"].as_array().is_some_and(|rows|rows.iter().any(|row|row["path"]=="app/src/main/java/MainActivity.kt"))&&r["runtimeBindingEstablished"]==false),"{links:?}");
    assert!(links.iter().any(|r|r["kind"]=="android-resource-reference"&&r["target"]=="AppTheme"&&r["candidateSymbols"].as_array().is_some_and(|rows|rows.iter().any(|row|row["path"]=="app/src/main/res/values/styles.xml"))));
    assert!(links.iter().any(|r|r["kind"]=="android-resource-reference"&&r["target"]=="title"&&r["resolution"]=="unresolved"));
    // Reconstruct a real legacy checkpoint with unresolved XML source pins.
    let mut q=json!({"operation":"cognition.engineering.repository.index","snapshot":snapshot,"grant":{"work":3,"memoryBytes":256<<20}});
    let first=execute_cancelable(&q,&stop()).unwrap();let mut prior=first["checkpoint"]["state"].clone();
    prior["structuralProfile"]=json!(10);
    for row in prior["manifest"].as_array_mut().unwrap(){if row["language"]=="xml"{row["language"]=json!("unresolved");}}
    for row in prior["units"].as_array_mut().unwrap(){if row["language"]=="xml"{row["language"]=json!("unresolved");row["status"]=json!("unresolved");row.as_object_mut().unwrap().remove("file");}}
    prior["snapshotDigest"]=json!(asterion_store::operative::digest("control.engineering.repository-index",&json!({"repositoryId":prior["repositoryId"],"revision":prior["revision"],"files":prior["manifest"]})).unwrap());
    q["checkpoint"]=json!({"digest":asterion_store::operative::digest("control.engineering.repository-index-checkpoint",&prior).unwrap(),"state":prior});
    let mut migrated=Value::Null;for _ in 0..100{let r=execute_cancelable(&q,&stop()).unwrap();if r["complete"]==true{migrated=r;break;}q["checkpoint"]=r["checkpoint"].clone();}
    assert_eq!(migrated["snapshotDigest"],indexed["snapshotDigest"]);assert!(migrated["progress"]["xmlUnitsReindexed"].as_u64().unwrap()>0);assert_eq!(migrated["links"],indexed["links"]);
    let bad=crate::reasoning::execute_cancelable(&json!({"operation":"reasoning.analyze_source","files":[{"path":"AndroidManifest.xml","source":"<!DOCTYPE manifest SYSTEM \"https://example.invalid/external\"><manifest/>","language":"xml"}]}),&stop());
    assert!(bad.is_err());
}

#[test]
fn original_groovy_gradle_configuration_binds_android_manifest_source_without_build_execution(){
    let snapshot=json!({"repositoryId":"owner/groovy-android","revision":"exact","files":[
        {"path":"settings.gradle","source":"rootProject.name = 'App'\ninclude ':app', ':core'\n"},
        {"path":"app/build.gradle","source":"plugins { id 'com.android.application' }\nif ('fixture' ==~ /[a-z]{1,9}/) { println('not executed') }\nandroid {\n namespace 'app.ui'\n defaultConfig { minSdk 29; targetSdk 35 }\n}\ndependencies { implementation project(':core') }\n"},
        {"path":"core/build.gradle.kts","source":"plugins { id(\"org.jetbrains.kotlin.jvm\") }\n"},
        {"path":"app/src/main/AndroidManifest.xml","source":r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android"><application><activity android:name=".MainActivity"/></application></manifest>"#},
        {"path":"app/src/main/java/MainActivity.kt","source":"package app.ui\nclass MainActivity\n"}
    ]});
    let mut q=json!({"operation":"cognition.engineering.repository.index","snapshot":snapshot,"grant":{"work":2,"memoryBytes":256<<20}});
    let mut indexed=Value::Null;for _ in 0..100{let r=execute_cancelable(&q,&stop()).unwrap();if r["complete"]==true{indexed=r;break;}q["checkpoint"]=r["checkpoint"].clone();}
    assert_eq!(indexed["state"],"indexed","{indexed}");
    let unit=indexed["units"].as_array().unwrap().iter().find(|r|r["path"]=="app/build.gradle").unwrap();
    let structure=&unit["file"]["gradleStructure"];assert_eq!(structure["dialect"],"groovy");
    assert_eq!(structure["buildExecutionObserved"],false);
    assert!(structure["declarations"].as_array().unwrap().iter().any(|r|r["kind"]=="android-setting"&&r["name"]=="namespace"&&r["value"]["value"]=="app.ui"));
    let links=indexed["links"].as_array().unwrap();
    assert!(links.iter().any(|r|r["kind"]=="gradle-project-link"&&r["target"]==":core"&&r["path"]=="app/build.gradle"&&r["candidateSourcePaths"]==json!(["core/build.gradle.kts"])));
    assert!(links.iter().any(|r|r["kind"]=="android-component-class"&&r["target"]==".MainActivity"&&r["candidateSymbols"].as_array().is_some_and(|rows|rows.iter().any(|row|row["path"]=="app/src/main/java/MainActivity.kt"))&&r["runtimeBindingEstablished"]==false));
    let mut legacy=json!({"operation":"cognition.engineering.repository.index","snapshot":snapshot,"grant":{"work":1,"memoryBytes":256<<20}});
    let first=execute_cancelable(&legacy,&stop()).unwrap();let mut prior=first["checkpoint"]["state"].clone();prior["structuralProfile"]=json!(11);
    for row in prior["manifest"].as_array_mut().unwrap(){if row["language"]=="groovy"{row["language"]=json!("unresolved");}}
    for row in prior["units"].as_array_mut().unwrap(){if row["language"]=="groovy"{row["language"]=json!("unresolved");row["status"]=json!("unresolved");row.as_object_mut().unwrap().remove("file");}}
    prior["snapshotDigest"]=json!(asterion_store::operative::digest("control.engineering.repository-index",&json!({"repositoryId":prior["repositoryId"],"revision":prior["revision"],"files":prior["manifest"]})).unwrap());
    legacy["checkpoint"]=json!({"digest":asterion_store::operative::digest("control.engineering.repository-index-checkpoint",&prior).unwrap(),"state":prior});
    let mut migrated=Value::Null;for _ in 0..100{let r=execute_cancelable(&legacy,&stop()).unwrap();if r["complete"]==true{migrated=r;break;}legacy["checkpoint"]=r["checkpoint"].clone();}
    assert_eq!(migrated["snapshotDigest"],indexed["snapshotDigest"]);assert!(migrated["progress"]["gradleUnitsReindexed"].as_u64().unwrap()>0);assert_eq!(migrated["links"],indexed["links"]);
}

#[test]
fn kotlin_original_mutable_local_transition_is_typed_and_scope_bound(){
    let snapshot=json!({"repositoryId":"owner/kotlin-local-state","revision":"exact","files":[
        {"path":"State.kt","source":"package app\nfun next(current: Int, delta: Int): Int { var total: Int = current; total += delta; total = total * 2; return total }\nfun title(prefix: String): String { var label = prefix; label += \" ready\"; return label }\nfun invalid(n: Int): Int { val x = n; x = 1; return x }\nfun invalidBranch(n: Int): Int { var x = n; return if (n > 0) { x = 2; x } else x }"}
    ]});
    let entry=|symbol:&str,types:Value|json!({"language":"kotlin","path":"State.kt","symbol":symbol,"parameterTypes":types});
    let execute=|entry:Value,input:Value|{let mut q=json!({"operation":"cognition.engineering.repository.execute_workflow","snapshot":snapshot,"entry":entry,"input":input,"grant":{"steps":128,"memoryBytes":256<<20}});for _ in 0..100{let result=execute_cancelable(&q,&stop()).unwrap();if result["complete"]==true{return result;}q["checkpoint"]=result["checkpoint"].clone();}panic!("Kotlin local state did not settle")};
    for (target,data,want) in [
        (entry("next",json!(["Int","Int"])),json!({"current":5,"delta":3}),json!(16)),
        (entry("next",json!(["Int","Int"])),json!({"current":2147483647,"delta":1}),json!(0)),
        (entry("title",json!(["String"])),json!({"prefix":"Nexus"}),json!("Nexus ready"))
    ]{let actual=execute(target,data);assert_eq!(actual["state"],"repository-computed","{actual}");assert_eq!(actual["result"],want);}
    for symbol in ["invalid","invalidBranch"]{
        assert!(execute_cancelable(&json!({"operation":"cognition.engineering.repository.import","snapshot":snapshot,"entry":entry(symbol,json!(["Int"]))}),&stop()).is_err());
    }
}

#[test]
fn product_components_share_one_actual_nominal_state_owner_across_sources(){
    use crate::reasoning::source::kotlin::{infer_new_declaration,emit_new,unify_product_input_contract};
    let producer_fit=vec![
        json!({"partition":"fit","input":{"name":"Nexus"},"output":{"name":"Nexus","ready":true}}),
        json!({"partition":"fit","input":{"name":"Control"},"output":{"name":"Control","ready":true}})
    ];
    let consumer_fit=vec![
        json!({"partition":"fit","input":{"state":{"name":"Nexus","ready":true}},"output":"Nexus"}),
        json!({"partition":"fit","input":{"state":{"name":"Control","ready":true}},"output":"Control"})
    ];
    let producer=infer_new_declaration("model/State.kt","app.model","createState",&producer_fit).unwrap();
    let original=infer_new_declaration("ui/Display.kt","app.ui","displayState",&consumer_fit).unwrap();
    let consumer=unify_product_input_contract(&original,"state",&producer).unwrap().unwrap();
    assert_eq!(consumer["parameters"][0]["type"],producer["returnType"]);
    assert_eq!(consumer["dataClasses"],json!([]));
    let creator=super::program(json!({"op":"record","fields":{"name":{"op":"input","path":"/name"},"ready":{"op":"const","value":true}}}),&std::collections::BTreeMap::new());
    let owner=emit_new(&producer,&creator,&[]).unwrap();
    let mut snapshot=json!({"repositoryId":"owner/shared-product-contract","revision":"exact","files":[{"path":owner["path"],"source":owner["source"]}]});
    let linked=execute_cancelable(&json!({"operation":"cognition.engineering.repository.import","snapshot":snapshot,"entry":owner["entry"]}),&stop()).unwrap();
    let show=super::program(json!({"op":"get","value":{"op":"input","path":"/state"},"path":"/name"}),&std::collections::BTreeMap::new());
    let view=emit_new(&consumer,&show,&[linked]).unwrap();
    assert!(owner["source"].as_str().unwrap().contains("data class CreateStateResult"));
    assert!(!view["source"].as_str().unwrap().contains("data class"));
    assert!(view["source"].as_str().unwrap().contains("app.model.CreateStateResult"));
    snapshot["files"].as_array_mut().unwrap().push(json!({"path":view["path"],"source":view["source"]}));
    let mut q=json!({"operation":"cognition.engineering.repository.execute_workflow","snapshot":snapshot,"entry":view["entry"],"input":{"state":{"name":"Astra","ready":false}},"grant":{"steps":128,"memoryBytes":256<<20}});
    for _ in 0..100{let result=execute_cancelable(&q,&stop()).unwrap();if result["complete"]==true{
        assert_eq!(result["state"],"repository-computed","{result}");assert_eq!(result["result"],"Astra");return;
    }q["checkpoint"]=result["checkpoint"].clone();}
    panic!("shared new product state did not settle");
}

#[test]
fn product_workshop_discovers_shared_source_owner_only_from_disjoint_fit_values(){
    use crate::reasoning::source::kotlin::infer_new_declaration;
    let original="Create state. Display state.";
    let sample=|id:&str,part:&str,input:Value,output:Value|{let text=format!("{id}: {input} => {output}");json!({"id":id,"sourceRoot":id,"partition":part,"originalText":text,"originalSha256":asterion_store::persistence::hash(text.as_bytes()),"input":input,"output":output})};
    let create=vec![
        sample("create-fit-a","fit",json!({"name":"Nexus"}),json!({"name":"Nexus","ready":true})),
        sample("create-fit-b","fit",json!({"name":"Control"}),json!({"name":"Control","ready":true})),
        sample("create-select","candidate-selection",json!({"name":"Files"}),json!({"name":"Files","ready":true})),
        sample("create-final","final-evaluation",json!({"name":"Astra"}),json!({"name":"Astra","ready":true}))
    ];
    let display=vec![
        sample("display-fit-a","fit",json!({"state":{"name":"Nexus","ready":true}}),json!("Nexus")),
        sample("display-fit-b","fit",json!({"state":{"name":"Control","ready":true}}),json!("Control")),
        sample("display-select","candidate-selection",json!({"state":{"name":"Files","ready":true}}),json!("Files")),
        sample("display-final","final-evaluation",json!({"state":{"name":"Astra","ready":true}}),json!("Astra"))
    ];
    let produce=infer_new_declaration("model/State.kt","app.model","createState",&create[..2]).unwrap();
    let consume=infer_new_declaration("ui/Display.kt","app.ui","displayState",&display[..2]).unwrap();
    let body=json!({"schema":"asterion.control.product-definition-dialogue/1","originalTextSha256":asterion_store::persistence::hash(original.as_bytes()),
        "outline":{"originalIdea":original,"requirements":[
            {"id":"create","sourceRoot":"original-fixture","sourceSpan":[0,13],"text":"Create state.","kind":"responsibility"},
            {"id":"display","sourceRoot":"original-fixture","sourceSpan":[14,28],"text":"Display state.","kind":"responsibility"}
        ]},
        "decision":{"selected":{"components":[{"component":1,"responsibilities":["create"]},{"component":2,"responsibilities":["display"]}]}},
        "behaviorExamples":{"1":create,"2":display},"inferredDeclarations":{"1":produce,"2":consume}});
    let workshop=json!({"body":body,"digest":digest("control.product-dialogue",&body).unwrap()});
    let snapshot=json!({"repositoryId":"owner/shared-workshop","revision":"exact","files":[
        {"path":"core/Owned.kt","source":"package app.core\nfun echo(name: String): String = name\nfun available(): Boolean = true"}
    ]});
    let result=super::product_workshop_bridge::propose(&json!({"workshop":workshop,"snapshot":snapshot,"grant":{"work":1000,"memoryBytes":256<<20}}),&stop()).unwrap();
    assert_eq!(result["state"],"workshop-design-proposed","{result}");
    let rows=result["designRequest"]["components"].as_array().unwrap();
    let shared=&rows[1]["declaration"]["sharedValueContracts"][0];
    assert_eq!(shared["producerComponent"],"1");
    assert_eq!(shared["fitSourceWitnesses"].as_array().unwrap().len(),2);
    assert_eq!(rows[1]["declaration"]["parameters"][0]["type"],rows[0]["declaration"]["returnType"]);
    assert!(rows[1]["references"].as_array().unwrap().iter().any(|r|r["scope"]=="draft"&&r["entry"]["path"]=="model/State.kt"));
    assert_eq!(shared["ownerReviewRequired"],true);
    assert_eq!(shared["runtimeDataflowEstablished"],false);
}

#[test]
fn product_workshop_recovers_original_contracts_without_owner_value_examples(){
    let original="Create greeting.";
    let body=json!({"schema":"asterion.control.product-definition-dialogue/1","originalTextSha256":asterion_store::persistence::hash(original.as_bytes()),
        "outline":{"originalIdea":original,"requirements":[{"id":"greet","sourceRoot":"original-fixture","sourceSpan":[0,16],"text":original,"kind":"responsibility"}]},
        "decision":{"selected":{"name":"cohesive source unit"}},"behaviorExamples":{},"inferredDeclarations":{}});
    let workshop=json!({"body":body,"digest":digest("control.product-dialogue",&body).unwrap()});
    let tests="package app\nimport kotlin.test.Test\nimport kotlin.test.assertEquals\n";
    let snapshot=json!({"repositoryId":"owner/source-contract-product","revision":"exact","files":[
        {"path":"src/main/kotlin/app/Greeting.kt","source":"package app\nfun greeting(name: String): String = \"Hello \" + name"},
        {"path":"src/test/kotlin/app/First.kt","source":format!("{tests}class First {{ @Test fun expect() {{ assertEquals(\"Hello Ada\", greeting(\"Ada\")); assertEquals(\"Hello Ben\", greeting(\"Ben\")) }} }}")},
        {"path":"src/test/kotlin/app/Second.kt","source":format!("{tests}class Second {{ @Test fun expect() {{ assertEquals(\"Hello Kai\", greeting(\"Kai\")) }} }}")},
        {"path":"src/test/kotlin/app/Third.kt","source":format!("{tests}class Third {{ @Test fun expect() {{ assertEquals(\"Hello Rin\", greeting(\"Rin\")) }} }}")}
    ]});
    let result=super::product_workshop_bridge::propose(&json!({"workshop":workshop,"snapshot":snapshot,"grant":{"work":1000,"memoryBytes":256<<20}}),&stop()).unwrap();
    assert_eq!(result["state"],"workshop-design-proposed","{result}");
    let row=&result["designRequest"]["components"][0];
    assert_eq!(row["fit"].as_array().unwrap().len(),2);
    assert_eq!(row["selection"].as_array().unwrap().len(),1);
    assert_eq!(row["evaluation"].as_array().unwrap().len(),1);
    let provenance=&row["declaration"]["sourceAuthoredBehavior"];
    assert_eq!(provenance["entry"]["symbol"],"greeting");assert_eq!(provenance["ownerReviewRequired"],true);
    assert_eq!(provenance["behaviorTransferEstablished"],false);
    assert!(provenance["originalAssertions"].as_array().unwrap().iter().all(|row|row.get("input").is_none()&&row.get("output").is_none()));
}

#[test]
fn product_constructor_widens_original_mechanisms_without_replaying_fit_search(){
    let original="Construct greeting.";
    let snapshot=json!({"repositoryId":"owner/adaptive-product","revision":"exact","files":[
        {"path":"core/Flag.kt","source":"package app.core\nfun flag(): Boolean = false"},
        {"path":"core/Greeting.kt","source":"package app.core\nfun greeting(name: String): String = \"Hello \" + name"}
    ]});
    let observation=|id:&str,part:&str,name:&str|json!({"id":id,"sourceRoot":id,"partition":part,"input":{"name":name},"output":format!("Hello {name}")});
    let component=json!({"id":"1","path":"new/Product.kt","package":"app.product","name":"createGreeting","requirementIds":["greet"],
        "fit":[observation("original-fit-a","fit","Ada"),observation("original-fit-b","fit","Ben")],
        "selection":[observation("original-selection","evaluation","Kai")],"evaluation":[observation("original-final","evaluation","Rin")],
        "references":[{"scope":"base","tier":0,"entry":{"language":"kotlin","path":"core/Flag.kt","symbol":"flag","parameterTypes":[]}},
            {"scope":"base","tier":1,"entry":{"language":"kotlin","path":"core/Greeting.kt","symbol":"greeting","parameterTypes":["String"]}}]});
    let mut q=json!({"operation":"cognition.engineering.product.design","originalObjective":original,"snapshot":snapshot,
        "requirements":[{"id":"greet","sourceRoot":"original-fixture","sourceSpan":[0,19],"text":original,"kind":"responsibility"}],"components":[component],
        "grant":{"steps":256,"work":1000,"memoryBytes":256<<20}});
    let design=execute_cancelable(&q,&stop()).unwrap();
    q["operation"]=json!("cognition.engineering.product.construct");q["ownerApprovedDesign"]=json!(true);q["designDigest"]=design["designDigest"].clone();
    for _ in 0..250{
        let r=execute_cancelable(&q,&stop()).unwrap();
        if r["complete"]==true{
            assert_eq!(r["state"],"new-components-independently-assessed","{r}");
            let admission=&r["completedComponents"][0]["referenceAdmission"];
            assert_eq!(admission["widenings"],1);assert_eq!(admission["admitted"],2);
            assert_eq!(admission["lastSourceRefinement"]["sourceExtended"],true);
            assert_eq!(admission["lastSourceRefinement"]["previousRejectedTrialsRevisited"],false);
            assert_eq!(admission["lastSourceRefinement"]["previousFitObservationsReplayed"],0);
            return;
        }
        q["checkpoint"]=r["checkpoint"].clone();
    }
    panic!("product adaptive original mechanism search did not settle");
}

#[test]
fn product_constructor_widens_before_recursive_partial_grammar_grows_unbounded(){
    let original="Present greeting.";
    let snapshot=json!({"repositoryId":"owner/adaptive-product-string","revision":"exact","files":[
        {"path":"core/Greeting.kt","source":"package app.core\nfun greeting(name: String): String = \"Hello \" + name"},
        {"path":"core/Punctuation.kt","source":"package app.core\nfun exclaim(value: String): String = value + \"!\""}
    ]});
    let observation=|id:&str,part:&str,name:&str|json!({"id":id,"sourceRoot":id,"partition":part,"input":{"name":name},"output":format!("Hello {name}!")});
    let component=json!({"id":"1","path":"new/Product.kt","package":"app.product","name":"presentGreeting","requirementIds":["greet"],
        "fit":[observation("original-fit-a","fit","Alice"),observation("original-fit-b","fit","Ben")],
        "selection":[observation("original-selection","evaluation","Mara")],"evaluation":[observation("original-final","evaluation","Ren")],
        "references":[{"scope":"base","tier":0,"entry":{"language":"kotlin","path":"core/Greeting.kt","symbol":"greeting","parameterTypes":["String"]}},
            {"scope":"base","tier":1,"entry":{"language":"kotlin","path":"core/Punctuation.kt","symbol":"exclaim","parameterTypes":["String"]}}]});
    let mut q=json!({"operation":"cognition.engineering.product.design","originalObjective":original,"snapshot":snapshot,
        "requirements":[{"id":"greet","sourceRoot":"original-fixture","sourceSpan":[0,17],"text":original,"kind":"responsibility"}],"components":[component],
        "grant":{"steps":4096,"work":1000,"memoryBytes":256<<20}});
    let design=execute_cancelable(&q,&stop()).unwrap();
    q["operation"]=json!("cognition.engineering.product.construct");q["ownerApprovedDesign"]=json!(true);q["designDigest"]=design["designDigest"].clone();
    for _ in 0..250{
        let r=execute_cancelable(&q,&stop()).unwrap();
        if r["complete"]==true{
            assert_eq!(r["state"],"new-components-independently-assessed","{r}");
            assert_eq!(r["completedComponents"][0]["referenceAdmission"]["widenings"],1);
            return;
        }
        q["checkpoint"]=r["checkpoint"].clone();
    }
    panic!("recursive partial product grammar did not settle");
}

#[test]
fn product_workshop_places_generated_code_in_exact_reviewed_android_module(){
    let original="Create greeting.";
    let body=json!({"schema":"asterion.control.product-definition-dialogue/1","originalTextSha256":asterion_store::persistence::hash(original.as_bytes()),
        "outline":{"originalIdea":original,"requirements":[{"id":"greet","sourceRoot":"original-fixture","sourceSpan":[0,16],"text":original,"kind":"responsibility"}]},
        "decision":{"selected":{"name":"cohesive source unit"}},"behaviorExamples":{},"inferredDeclarations":{}});
    let workshop=json!({"body":body,"digest":digest("control.product-dialogue",&body).unwrap()});
    let tests="package app.ui\nimport kotlin.test.Test\nimport kotlin.test.assertEquals\n";
    let snapshot=json!({"repositoryId":"owner/module-product","revision":"exact","files":[
        {"path":"settings.gradle.kts","source":"include(\":app\")\n"},
        {"path":"app/build.gradle.kts","source":"plugins { id(\"com.android.application\"); id(\"org.jetbrains.kotlin.android\") }\nandroid { namespace = \"app.ui\" }"},
        {"path":"app/src/main/java/app/ui/Greeting.kt","source":"package app.ui\nfun greeting(name: String): String = \"Hello \" + name"},
        {"path":"app/src/test/java/app/ui/First.kt","source":format!("{tests}class First {{ @Test fun expect() {{ assertEquals(\"Hello Ada\", greeting(\"Ada\")); assertEquals(\"Hello Ben\", greeting(\"Ben\")) }} }}")},
        {"path":"app/src/test/java/app/ui/Second.kt","source":format!("{tests}class Second {{ @Test fun expect() {{ assertEquals(\"Hello Kai\", greeting(\"Kai\")) }} }}")},
        {"path":"app/src/test/java/app/ui/Third.kt","source":format!("{tests}class Third {{ @Test fun expect() {{ assertEquals(\"Hello Rin\", greeting(\"Rin\")) }} }}")}
    ]});
    let result=super::product_workshop_bridge::propose(&json!({"workshop":workshop,"snapshot":snapshot,"grant":{"work":1000,"memoryBytes":256<<20}}),&stop()).unwrap();
    assert_eq!(result["state"],"workshop-design-proposed","{result}");
    let row=&result["designRequest"]["components"][0];
    assert_eq!(row["path"],"app/src/main/java/app/ui/product/ProductBehavior.kt");
    assert_eq!(row["package"],"app.ui.product");
    let placement=&row["declaration"]["sourceModulePlacement"];
    assert_eq!(placement["moduleDirectory"],"app");assert_eq!(placement["buildSource"],"app/build.gradle.kts");
    assert_eq!(placement["settingsSource"],"settings.gradle.kts");
    assert_eq!(placement["buildExecutionObserved"],false);assert_eq!(placement["ownerReviewRequired"],true);
}

#[test]
fn greenfield_constructor_composes_pure_language_primitives_without_project_references(){
    let original="Calculate the combined allocation.";
    let snapshot=json!({"repositoryId":"owner/greenfield","revision":"original","files":[{"path":"README.md","source":"New project. No reusable source code."}]});
    let obs=|id:&str,part:&str,a:i32,b:i32,c:i32|json!({"id":id,"sourceRoot":id,"partition":part,"input":{"first":a,"second":b,"scale":c},"output":(a+b)*c});
    let component=json!({"id":"1","path":"src/main/kotlin/Allocation.kt","package":"app","name":"allocation","requirementIds":["allocation"],
        "fit":[obs("original-fit-one","fit",2,3,7),obs("original-fit-two","fit",5,1,4),obs("original-fit-three","fit",1,8,2)],
        "selection":[obs("original-selection","evaluation",6,3,5)],"evaluation":[obs("original-final","evaluation",10,7,3)],"references":[]});
    let mut q=json!({"operation":"cognition.engineering.product.design","originalObjective":original,"snapshot":snapshot,
        "requirements":[{"id":"allocation","sourceRoot":"original-idea","sourceSpan":[0,original.len()],"text":original,"kind":"responsibility"}],"components":[component],"grant":{"steps":256,"work":1000,"memoryBytes":256<<20}});
    let design=execute_cancelable(&q,&stop()).unwrap();assert_eq!(design["design"]["components"][0]["sourceIndependentVocabulary"]["applicationBehaviorPredefined"],false);
    q["operation"]=json!("cognition.engineering.product.construct");q["ownerApprovedDesign"]=json!(true);q["designDigest"]=design["designDigest"].clone();
    for turn in 0..2000{
        let r=execute_cancelable(&q,&stop()).unwrap();
        if turn%10==0||r["complete"]==true{let inner=&r["checkpoint"]["state"]["inner"]["state"];eprintln!("greenfield turn={turn} stage={} primitive={} search expanded={} executed={} frontier={} blocker={}",r["progress"]["stage"],r["checkpoint"]["state"]["primitiveIndex"],inner["expanded"],inner["executed"],inner["frontier"].as_object().map_or(0,|rows|rows.values().map(|v|v.as_array().map_or(0,Vec::len)).sum::<usize>()),r["blocker"]);}
        if r["complete"]==true{
            assert_eq!(r["state"],"new-components-independently-assessed","{r}");
            assert_eq!(r["completedComponents"][0]["referenceAdmission"]["reviewedTotal"],0);
            assert_eq!(r["finalAssessments"][0]["relinkedSourceReceipt"]["passed"],true);
            assert!(r["completedComponents"][0]["source"]["source"].as_str().unwrap().contains("fun allocation"));
            return;
        }q["checkpoint"]=r["checkpoint"].clone();
    }panic!("greenfield primitive construction did not settle");
}
#[test]
fn greenfield_seed_preserves_coincident_input_roles_and_resumes_candidate_selection(){
    let original="Calculate the combined value.";
    let snapshot=json!({"repositoryId":"owner/greenfield-distinct-inputs","revision":"original","files":[{"path":"README.md","source":"New project. No reusable source code."}]});
    let ob=|id:&str,part:&str,a:i32,b:i32|json!({"id":id,"sourceRoot":id,"partition":part,"input":{"first":a,"second":b},"output":a+b});
    let component=json!({"id":"1","path":"src/main/kotlin/Combined.kt","package":"app","name":"combined","requirementIds":["combine"],
        "fit":[ob("fit-equal-one","fit",2,2),ob("fit-equal-two","fit",3,3)],"selection":[ob("selection-distinct","evaluation",2,5)],"evaluation":[ob("final-distinct","evaluation",7,11)],"references":[]});
    let mut q=json!({"operation":"cognition.engineering.product.design","originalObjective":original,"snapshot":snapshot,
        "requirements":[{"id":"combine","sourceRoot":"idea","sourceSpan":[0,original.len()],"text":original,"kind":"responsibility"}],"components":[component],"grant":{"steps":256,"work":1000,"memoryBytes":256<<20}});
    let design=execute_cancelable(&q,&stop()).unwrap();q["operation"]=json!("cognition.engineering.product.construct");q["ownerApprovedDesign"]=json!(true);q["designDigest"]=design["designDigest"].clone();
    for _ in 0..400{let r=execute_cancelable(&q,&stop()).unwrap();if r["complete"]==true{
        assert_eq!(r["state"],"new-components-independently-assessed","{r}");
        assert_eq!(r["finalAssessments"][0]["relinkedSourceReceipt"]["passed"],true);return;}
        q["checkpoint"]=r["checkpoint"].clone();}
    panic!("distinct original input roles were lost during candidate selection");
}
#[test]
fn greenfield_record_shape_and_original_field_projections_compose_new_state(){
    let original="Create the updated state value.";
    let snapshot=json!({"repositoryId":"owner/greenfield-state","revision":"original","files":[{"path":"README.md","source":"New project without an implementation."}]});
    let ob=|id:&str,part:&str,count:i32,delta:i32,ready:bool|json!({"id":id,"sourceRoot":id,"partition":part,"input":{"current":{"count":count,"ready":ready},"delta":delta},"output":{"total":count+delta,"enabled":ready,"status":"retained","original":count,"change":delta}});
    let component=json!({"id":"1","path":"src/main/kotlin/State.kt","package":"app","name":"updatedState","requirementIds":["update"],
        "fit":[ob("fit-state-one","fit",2,3,true),ob("fit-state-two","fit",7,1,false)],"selection":[ob("select-state","evaluation",10,4,true)],"evaluation":[ob("final-state","evaluation",21,5,false)],"references":[]});
    let mut q=json!({"operation":"cognition.engineering.product.design","originalObjective":original,"snapshot":snapshot,
        "requirements":[{"id":"update","sourceRoot":"idea","sourceSpan":[0,original.len()],"text":original,"kind":"responsibility"}],"components":[component],"grant":{"steps":256,"work":1000,"memoryBytes":256<<20}});
    let design=execute_cancelable(&q,&stop()).unwrap();q["operation"]=json!("cognition.engineering.product.construct");q["ownerApprovedDesign"]=json!(true);q["designDigest"]=design["designDigest"].clone();
    for _ in 0..400{let r=execute_cancelable(&q,&stop()).unwrap();if r["complete"]==true{
        assert_eq!(r["state"],"new-components-independently-assessed","{r}");
        let source=r["completedComponents"][0]["source"]["source"].as_str().unwrap();assert!(source.contains("data class UpdatedStateResult")&&source.contains(".count")&&source.contains(".ready"),"{source}");
        assert_eq!(r["finalAssessments"][0]["relinkedSourceReceipt"]["passed"],true);return;}
        q["checkpoint"]=r["checkpoint"].clone();}
    panic!("source-shaped new state record did not qualify");
}
#[test]
fn new_product_reuses_exact_original_mechanism_with_different_target_input_identity(){
    let original="Increment the requested value.";
    let snapshot=json!({"repositoryId":"owner/new-product-target-input","revision":"original","files":[{"path":"core/Counter.kt","source":"package app.core\nfun increment(amount: Int): Int = amount + 1"}]});
    let ob=|id:&str,part:&str,value:i32|json!({"id":id,"sourceRoot":id,"partition":part,"input":{"requested":value},"output":value+1});
    let component=json!({"id":"1","path":"src/main/kotlin/RequestCounter.kt","package":"app.product","name":"requestCounter","requirementIds":["count"],
        "fit":[ob("fit-original-one","fit",4),ob("fit-original-two","fit",9)],"selection":[ob("selection-original","evaluation",12)],"evaluation":[ob("final-original","evaluation",31)],
        "references":[{"scope":"base","entry":{"language":"kotlin","path":"core/Counter.kt","symbol":"increment","parameterTypes":["Int"]}}]});
    let mut q=json!({"operation":"cognition.engineering.product.design","originalObjective":original,"snapshot":snapshot,
        "requirements":[{"id":"count","sourceRoot":"idea","sourceSpan":[0,original.len()],"text":original,"kind":"responsibility"}],"components":[component],"grant":{"steps":256,"work":1000,"memoryBytes":256<<20}});
    let design=execute_cancelable(&q,&stop()).unwrap();q["operation"]=json!("cognition.engineering.product.construct");q["ownerApprovedDesign"]=json!(true);q["designDigest"]=design["designDigest"].clone();
    for _ in 0..400{let r=execute_cancelable(&q,&stop()).unwrap();if r["complete"]==true{
        assert_eq!(r["state"],"new-components-independently-assessed","{r}");let code=r["completedComponents"][0]["source"]["source"].as_str().unwrap();
        assert!(code.contains("requested")&&code.contains("increment"),"{code}");assert_eq!(r["finalAssessments"][0]["relinkedSourceReceipt"]["passed"],true);return;}
        q["checkpoint"]=r["checkpoint"].clone();}
    panic!("distinct original target input projection was not available to the reusable source constructor");
}

#[test]
fn product_constructor_adds_original_primitive_vocabulary_when_reviewed_source_is_insufficient(){
    let original="Calculate the combined allocation.";
    let original_core="package app.core\nfun identity(value: Int): Int = value";
    let snapshot=json!({"repositoryId":"owner/mixed-product","revision":"exact","files":[{"path":"core/Identity.kt","source":original_core}]});
    let ob=|id:&str,part:&str,a:i32,b:i32,c:i32|json!({"id":id,"sourceRoot":id,"partition":part,"input":{"first":a,"second":b,"scale":c},"output":(a+b)*c});
    let component=json!({"id":"1","path":"src/main/kotlin/Allocation.kt","package":"app","name":"allocation","requirementIds":["allocation"],
        "fit":[ob("mixed-fit-one","fit",2,3,7),ob("mixed-fit-two","fit",5,1,4),ob("mixed-fit-three","fit",1,8,2)],
        "selection":[ob("mixed-selection","evaluation",6,3,5)],"evaluation":[ob("mixed-final","evaluation",10,7,3)],
        "references":[{"scope":"base","entry":{"language":"kotlin","path":"core/Identity.kt","symbol":"identity","parameterTypes":["Int"]}}]});
    let mut q=json!({"operation":"cognition.engineering.product.design","originalObjective":original,"snapshot":snapshot,
        "requirements":[{"id":"allocation","sourceRoot":"original-idea","sourceSpan":[0,original.len()],"text":original,"kind":"responsibility"}],"components":[component],"grant":{"steps":256,"work":1000,"memoryBytes":256<<20}});
    let design=execute_cancelable(&q,&stop()).unwrap();
    q["operation"]=json!("cognition.engineering.product.construct");q["ownerApprovedDesign"]=json!(true);q["designDigest"]=design["designDigest"].clone();
    for _ in 0..400{
        let r=execute_cancelable(&q,&stop()).unwrap();
        if r["complete"]==true{
            assert_eq!(r["state"],"new-components-independently-assessed","{r}");
            let component=&r["completedComponents"][0];let admission=&component["referenceAdmission"];
            assert_eq!(admission["reviewedTotal"],1);assert_eq!(admission["admitted"],1);assert_eq!(admission["widenings"],1);
            assert_eq!(admission["lastSourceRefinement"]["sourceExtended"],true);assert_eq!(admission["lastSourceRefinement"]["previousRejectedTrialsRevisited"],false);
            assert_eq!(admission["lastSourceRefinement"]["previousFitObservationsReplayed"],0);assert!(admission["primitiveSourcesAdmitted"].as_u64().unwrap()>0);
            assert_eq!(admission["independentPrimitiveFallback"]["applicationBehaviorPredefined"],false);
            let source_root=format!("sha256:{}",asterion_store::persistence::hash(original_core.as_bytes()));
            assert!(component["trainingRoots"].as_array().unwrap().iter().any(|root|root.as_str()==Some(source_root.as_str())));
            assert_eq!(r["finalAssessments"][0]["relinkedSourceReceipt"]["passed"],true);
            assert!(component["source"]["source"].as_str().unwrap().contains("fun allocation"));
            return;
        }q["checkpoint"]=r["checkpoint"].clone();
    }panic!("mixed original source and primitive construction did not settle");
}

#[test]
fn product_constructor_composes_original_complex_call_with_new_generic_operator(){
    let original="Scale the original bracket value.";
    let original_core="package app.core\nfun bracket(code: Int): Int = if (code < 0) 7 else if (code < 10) 17 else 29";
    let snapshot=json!({"repositoryId":"owner/mixed-call-product","revision":"exact","files":[{"path":"core/Bracket.kt","source":original_core}]});
    let ob=|id:&str,part:&str,code:i32,factor:i32|json!({"id":id,"sourceRoot":id,"partition":part,"input":{"code":code,"factor":factor},"output":(if code<0{7}else if code<10{17}else{29})*factor});
    let component=json!({"id":"1","path":"src/main/kotlin/Scaled.kt","package":"app","name":"scaled","requirementIds":["scale"],
        "fit":[ob("mixed-call-fit-one","fit",-3,4),ob("mixed-call-fit-two","fit",3,3),ob("mixed-call-fit-three","fit",25,2)],"selection":[ob("mixed-call-selection","evaluation",-40,7)],"evaluation":[ob("mixed-call-final","evaluation",8,9)],
        "references":[{"scope":"base","entry":{"language":"kotlin","path":"core/Bracket.kt","symbol":"bracket","parameterTypes":["Int"]}}]});
    let mut q=json!({"operation":"cognition.engineering.product.design","originalObjective":original,"snapshot":snapshot,
        "requirements":[{"id":"scale","sourceRoot":"original-idea","sourceSpan":[0,original.len()],"text":original,"kind":"responsibility"}],"components":[component],"grant":{"steps":256,"work":1000,"memoryBytes":256<<20}});
    let design=execute_cancelable(&q,&stop()).unwrap();
    q["operation"]=json!("cognition.engineering.product.construct");q["ownerApprovedDesign"]=json!(true);q["designDigest"]=design["designDigest"].clone();
    for _ in 0..400{
        let r=execute_cancelable(&q,&stop()).unwrap();
        if r["complete"]==true{
            assert_eq!(r["state"],"new-components-independently-assessed","{r}");
            let component=&r["completedComponents"][0];let source=component["source"]["source"].as_str().unwrap();
            assert!(source.contains("app.core.bracket(code)")&&source.contains('*'),"{source}");
            assert_eq!(component["referenceAdmission"]["independentPrimitiveFallback"]["applicationBehaviorPredefined"],false);
            assert_eq!(r["finalAssessments"][0]["relinkedSourceReceipt"]["passed"],true);
            return;
        }q["checkpoint"]=r["checkpoint"].clone();
    }panic!("original complex source call and new operator composition did not settle");
}

#[test]
fn greenfield_constructor_composes_original_typed_collection_transformations(){
    let original="Transform qualifying state counts.";
    let snapshot=json!({"repositoryId":"owner/collection-product","revision":"exact","files":[{"path":"README.md","source":"No reusable implementation."}]});
    let ob=|id:&str,part:&str,values:Vec<i32>,lower:i32,delta:i32|{let output=values.iter().copied().filter(|v|*v>=lower).map(|v|v+delta).collect::<Vec<_>>();
        json!({"id":id,"sourceRoot":id,"partition":part,"input":{"values":values,"lower":lower,"delta":delta},"output":output})};
    let component=json!({"id":"1","path":"src/main/kotlin/Transform.kt","package":"app","name":"transform","requirementIds":["transform"],
        "fit":[ob("list-fit-one","fit",vec![1,3,7],3,2),ob("list-fit-two","fit",vec![-1,0,4],0,3)],
        "selection":[ob("list-selection","evaluation",vec![8,2,5],5,-1)],"evaluation":[ob("list-final","evaluation",vec![4,7,-2,7],4,2)],"references":[]});
    let mut q=json!({"operation":"cognition.engineering.product.design","originalObjective":original,"snapshot":snapshot,
        "requirements":[{"id":"transform","sourceRoot":"original-idea","sourceSpan":[0,original.len()],"text":original,"kind":"responsibility"}],"components":[component],"grant":{"steps":256,"work":1000,"memoryBytes":256<<20}});
    let design=execute_cancelable(&q,&stop()).unwrap();
    q["operation"]=json!("cognition.engineering.product.construct");q["ownerApprovedDesign"]=json!(true);q["designDigest"]=design["designDigest"].clone();
    for _ in 0..800{
        let r=execute_cancelable(&q,&stop()).unwrap();
        if r["complete"]==true{
            assert_eq!(r["state"],"new-components-independently-assessed","{r}");
            let component=&r["completedComponents"][0];let source=component["source"]["source"].as_str().unwrap();
            assert!(source.contains(".filter")&&source.contains(".map")&&source.contains("List<Int>"),"{source}");
            assert_eq!(component["referenceAdmission"]["originalCollectionVocabulary"]["applicationBehaviorPredefined"],false);
            assert_eq!(r["finalAssessments"][0]["relinkedSourceReceipt"]["passed"],true);
            return;
        }q["checkpoint"]=r["checkpoint"].clone();
    }panic!("original collection construction did not settle");
}

#[test]
fn original_element_correspondence_constructs_a_new_scoped_lambda_expression(){
    let original="Transform each original state count independently.";
    let snapshot=json!({"repositoryId":"owner/element-product","revision":"exact","files":[{"path":"README.md","source":"No reusable implementation."}]});
    let ob=|id:&str,part:&str,values:Vec<i32>,delta:i32|{let output=values.iter().map(|v|v*v+delta).collect::<Vec<_>>();
        json!({"id":id,"sourceRoot":id,"partition":part,"input":{"values":values,"delta":delta},"output":output})};
    let component=json!({"id":"1","path":"src/main/kotlin/Transform.kt","package":"app","name":"transform","requirementIds":["transform"],
        "fit":[ob("element-fit-one","fit",vec![-2,3,7],2),ob("element-fit-two","fit",vec![0,4,-3],3)],
        "selection":[ob("element-selection","evaluation",vec![8,2,-5],-1)],"evaluation":[ob("element-final","evaluation",vec![4,7,-2,7],2)],"references":[]});
    let mut q=json!({"operation":"cognition.engineering.product.design","originalObjective":original,"snapshot":snapshot,
        "requirements":[{"id":"transform","sourceRoot":"original-idea","sourceSpan":[0,original.len()],"text":original,"kind":"responsibility"}],"components":[component],"grant":{"steps":256,"work":1000,"memoryBytes":256<<20}});
    let design=execute_cancelable(&q,&stop()).unwrap();
    q["operation"]=json!("cognition.engineering.product.construct");q["ownerApprovedDesign"]=json!(true);q["designDigest"]=design["designDigest"].clone();
    for _ in 0..800{
        let r=execute_cancelable(&q,&stop()).unwrap();
        if r["complete"]==true{
            assert_eq!(r["state"],"new-components-independently-assessed","{r}");
            let component=&r["completedComponents"][0];let source=component["source"]["source"].as_str().unwrap();
            assert!(source.contains(".map")&&source.contains('*')&&source.contains("List<Int>"),"{source}");
            assert_eq!(component["referenceAdmission"]["elementSeedOutcome"],"seed");assert!(component["referenceAdmission"]["elementSeedAttempts"].as_u64().unwrap()>0);
            assert_eq!(r["finalAssessments"][0]["relinkedSourceReceipt"]["passed"],true);
            return;
        }q["checkpoint"]=r["checkpoint"].clone();
    }panic!("original elementwise scoped synthesis did not settle");
}

#[test]
fn original_subsequence_correspondence_constructs_a_new_scoped_filter_expression(){
    let original="Retain qualifying counts using the original divisibility relationship.";
    let snapshot=json!({"repositoryId":"owner/filter-product","revision":"exact","files":[{"path":"README.md","source":"No reusable implementation."}]});
    let ob=|id:&str,part:&str,values:Vec<i32>,divisor:i32|{let output=values.iter().copied().filter(|v|v%divisor==0).collect::<Vec<_>>();
        json!({"id":id,"sourceRoot":id,"partition":part,"input":{"values":values,"divisor":divisor},"output":output})};
    let component=json!({"id":"1","path":"src/main/kotlin/Retain.kt","package":"app","name":"retain","requirementIds":["retain"],
        "fit":[ob("filter-fit-one","fit",vec![-3,0,2,3,4,5],2),ob("filter-fit-two","fit",vec![6,7,9,12],3)],
        "selection":[ob("filter-selection","evaluation",vec![1,2,4,6],2)],"evaluation":[ob("filter-final","evaluation",vec![5,10,15,-3,20],5)],"references":[]});
    let mut q=json!({"operation":"cognition.engineering.product.design","originalObjective":original,"snapshot":snapshot,
        "requirements":[{"id":"retain","sourceRoot":"original-idea","sourceSpan":[0,original.len()],"text":original,"kind":"responsibility"}],"components":[component],"grant":{"steps":256,"work":1000,"memoryBytes":256<<20}});
    let design=execute_cancelable(&q,&stop()).unwrap();
    q["operation"]=json!("cognition.engineering.product.construct");q["ownerApprovedDesign"]=json!(true);q["designDigest"]=design["designDigest"].clone();
    for iteration in 0..800{
        let r=execute_cancelable(&q,&stop()).unwrap();
        if iteration%10==0{eprintln!("subsequence trial {iteration}: {} {} {:?}",r["progress"],r["blocker"],r["checkpoint"]["state"]["rejections"].as_array().and_then(|v|v.last()));}
        if r["complete"]==true{
            assert_eq!(r["state"],"new-components-independently-assessed","{r}");
            let component=&r["completedComponents"][0];let source=component["source"]["source"].as_str().unwrap();
            assert!(source.contains(".filter")&&source.contains('%')&&source.contains("List<Int>"),"{source}");
            assert_eq!(component["referenceAdmission"]["elementSeedOutcome"],"seed");assert!(component["referenceAdmission"]["elementSeedAttempts"].as_u64().unwrap()>0);
            assert_eq!(r["finalAssessments"][0]["relinkedSourceReceipt"]["passed"],true);
            return;
        }q["checkpoint"]=r["checkpoint"].clone();
    }panic!("original subsequence scoped synthesis did not settle");
}

#[test]
fn original_system_idea_derives_interconnected_executable_architecture_and_prospective_cases(){
    let idea="Build an Android app. Each project has a unique string id and a string name. Each task has a unique string id, a string title and a string projectId. Each task projectId references project id. Create and update and delete and list projects. Create and update and delete tasks. List tasks by projectId. Persist all records across restarts.";
    let original_platform=json!({"sourceRoot":"original-platform-requirements","rootBuild":{"path":"build.gradle","source":"plugins { id 'com.android.application' version '9.4.0' apply false }"},"appBuild":{"path":"app/build.gradle","source":"android { compileSdk { version = release(37) { minorApiLevel = 2 } } defaultConfig { minSdk 29; targetSdk 35 } }"}});
    let q=json!({"operation":"cognition.engineering.system.design","idea":idea,"sourceRoot":"original-complete-system-idea","platformSource":original_platform,"grant":{"memoryBytes":128<<20}});
    let design=execute_cancelable(&q,&stop()).unwrap();
    assert_eq!(design["state"],"executable-system-contract-proposed","{design}");
    let body=&design["body"];let spec=&body["specification"];assert_eq!(spec["entities"].as_object().unwrap().len(),2);
    assert_eq!(spec["relations"][0]["entity"],"task");assert_eq!(spec["relations"][0]["target"],"project");
    assert_eq!(body["architecture"]["components"].as_array().unwrap().len(),5);
    assert_eq!(body["architecture"]["entityCreationOrder"],json!(["project","task"]));assert_eq!(body["platform"]["compileSdkMinor"],2);
    let suite=body["scenarioSuite"].as_array().unwrap();assert_eq!(suite.len(),7);
    let expected_errors=suite.iter().flat_map(|case|case["steps"].as_array().unwrap()).filter_map(|s|s["expected"]["error"].as_str()).collect::<std::collections::BTreeSet<_>>();
    for expected in ["duplicate-key","foreign-key","missing-field","not-found","immutable-key","referenced"]{assert!(expected_errors.contains(expected),"{expected}: {expected_errors:?}");}
    assert!(suite.iter().flat_map(|case|case["steps"].as_array().unwrap()).any(|s|s["expected"]["restarted"]==true));
    assert!(suite.iter().all(|case|case["independentlyAuthored"]==false&&case["generatedImplementationUsedAsOracle"]==false));
    for requirement in spec["requirements"].as_array().unwrap(){let source=&requirement["source"];let a=source["sourceSpan"][0].as_u64().unwrap()as usize;let b=source["sourceSpan"][1].as_u64().unwrap()as usize;assert_eq!(source["text"],&idea[a..b]);}
    let mut construction=json!({"operation":"cognition.engineering.system.construct","design":design,"ownerApprovedDesign":false,"grant":{"memoryBytes":128<<20}});
    assert!(execute_cancelable(&construction,&stop()).is_err());
    construction["ownerApprovedDesign"]=json!(true);
    let draft=execute_cancelable(&construction,&stop()).unwrap();
    assert_eq!(draft["state"],"isolated-interconnected-system-source-constructed");
    assert_eq!(draft["originalSnapshotModified"],false);assert_eq!(draft["publicationAuthorized"],false);
    let files=draft["files"].as_array().unwrap();assert!(files.len()>=12);
    for role in ["typed-domain-entity","state-transition-engine","atomic-durable-store","transaction-execution-service","source-derived-android-interface","android-build-module"]{
        assert!(files.iter().any(|f|f["role"]==role),"{role}");
    }
    assert!(draft["assessmentPlan"]["scenarioSuite"].as_array().unwrap().len()==7);
    construction["design"]["body"]["specification"]["persistent"]=json!(false);
    assert!(execute_cancelable(&construction,&stop()).is_err());
}
#[test]
fn unsupported_original_system_requirements_are_not_silently_removed(){
    let idea="Each record has a unique string id. Create records. Automatically predict future weather.";
    let result=execute_cancelable(&json!({"operation":"cognition.engineering.system.design","idea":idea,"sourceRoot":"unresolved-system","grant":{"memoryBytes":64<<20}}),&stop()).unwrap();
    assert_eq!(result["state"],"system-contract-incomplete");
    assert_eq!(result["body"]["specification"]["unresolved"][0]["text"],"Automatically predict future weather");
    assert_eq!(result["body"]["scenarioSuite"],json!([]));
}

#[test]
fn original_cross_entity_workflow_derives_atomic_multi_record_business_behavior(){
    let idea="Build an Android app. Each inventory has a unique string id and an integer available. Each order has a unique string id, an integer reserved and a string inventoryId. Each order inventoryId references inventory id. Create and update and list inventories. Create and update and list orders. Workflow reserve takes string stockId, string orderId and integer amount. Reserve stockId references inventory id. Reserve orderId references order id. Require reserve amount positive. Require reserve stockId available at least amount. Require reserve orderId inventoryId equals stockId. On reserve subtract amount from stockId available. On reserve add amount to orderId reserved. Persist all records across restarts.";
    let original_platform=json!({"sourceRoot":"original-platform-requirements","rootBuild":{"path":"build.gradle","source":"plugins { id 'com.android.application' version '9.4.0' apply false }"},"appBuild":{"path":"app/build.gradle","source":"android { compileSdk { version = release(37) { minorApiLevel = 2 } } defaultConfig { minSdk 29; targetSdk 35 } }"}});
    let q=json!({"operation":"cognition.engineering.system.design","idea":idea,"sourceRoot":"original-cross-entity-workflow-idea","platformSource":original_platform,"grant":{"memoryBytes":128<<20}});
    let design=execute_cancelable(&q,&stop()).unwrap();
    assert_eq!(design["state"],"executable-system-contract-proposed","{}",design["body"]["specification"]["unresolved"]);
    let body=&design["body"];let workflow=&body["specification"]["workflows"]["reserve"];
    assert_eq!(workflow["bindings"].as_object().unwrap().len(),2);assert_eq!(workflow["guards"].as_array().unwrap().len(),3);assert_eq!(workflow["effects"].as_array().unwrap().len(),2);
    assert_eq!(body["architecture"]["components"].as_array().unwrap().len(),6);
    let suite=body["scenarioSuite"].as_array().unwrap();assert_eq!(suite.len(),7);
    let steps=suite.iter().flat_map(|case|case["steps"].as_array().unwrap()).collect::<Vec<_>>();
    let successful=steps.iter().find(|r|r["command"]["workflow"]=="reserve"&&r["expected"]["ok"]==true).expect("successful cross-entity workflow");
    assert_eq!(successful["changedEntities"],json!(["inventory","order"]));
    assert_ne!(successful["stateBeforeSha256"],successful["stateAfterSha256"]);
    let overflow=steps.iter().find(|r|r["command"]["workflow"]=="reserve"&&r["expected"]["error"]=="integer-overflow").expect("transaction-level arithmetic boundary");
    assert_eq!(overflow["stateBeforeSha256"],overflow["stateAfterSha256"]);assert_eq!(overflow["changedEntities"],json!([]));
    assert!(steps.iter().any(|r|r["command"]["workflow"]=="reserve"&&r["expected"]["error"]=="workflow-precondition"));
    let draft=execute_cancelable(&json!({"operation":"cognition.engineering.system.construct","design":design,"ownerApprovedDesign":true,"grant":{"memoryBytes":128<<20}}),&stop()).unwrap();
    assert!(draft["files"].as_array().unwrap().iter().any(|r|r["role"]=="source-derived-business-workflow-engine"));
    assert_eq!(draft["publicationAuthorized"],false);
}

#[test]
fn ordinary_natural_language_product_infers_typed_state_and_workflows_for_review(){
    let idea="Build a project manager where people can create projects, add tasks to projects, rename tasks, mark tasks complete, show tasks by project, and preserve the data across restarts.";
    let result=execute_cancelable(&json!({"operation":"cognition.engineering.system.design","idea":idea,"sourceRoot":"original-informal-system","grant":{"memoryBytes":64<<20}}),&stop()).unwrap();
    assert_eq!(result["state"],"executable-system-contract-proposed","{}",result["body"]["specification"]["unresolved"]);
    let spec=&result["body"]["specification"];assert_eq!(spec["entities"].as_object().unwrap().len(),2);
    assert_eq!(spec["entities"]["task"]["fields"]["complete"]["initial"],false);
    assert_eq!(spec["entities"]["task"]["fields"]["project_id"]["kind"],"string");
    assert_eq!(spec["workflows"]["mark_task_complete"]["effects"][0]["constant"],true);
    assert_eq!(spec["workflows"]["set_task_name"]["effects"][0]["field"],"name");
    assert!(spec["assumptions"].as_array().unwrap().len()>=3);assert!(spec["assumptions"].as_array().unwrap().iter().all(|r|r["originalRequirement"]==false));
    for r in spec["requirements"].as_array().unwrap(){let source=&r["source"];let a=source["sourceSpan"][0].as_u64().unwrap()as usize;let b=source["sourceSpan"][1].as_u64().unwrap()as usize;assert_eq!(source["text"],&idea[a..b]);}
    let cases=result["body"]["scenarioSuite"].as_array().unwrap();
    assert!(cases.iter().flat_map(|r|r["steps"].as_array().unwrap()).any(|step|step["command"]["workflow"]=="mark_task_complete"&&step["expected"]["ok"]==true));
    assert!(cases.iter().flat_map(|r|r["steps"].as_array().unwrap()).any(|step|step["expected"]["error"]=="fixed-initial-field"));
    let different="Build an inventory tracker where people can register warehouses, add supplies to warehouses, rename supplies, mark supplies reserved, show supplies by warehouse and preserve data across restarts.";
    let second=execute_cancelable(&json!({"operation":"cognition.engineering.system.design","idea":different,"sourceRoot":"different-original-informal-system","grant":{"memoryBytes":64<<20}}),&stop()).unwrap();
    assert_eq!(second["state"],"executable-system-contract-proposed","{}",second["body"]["specification"]["unresolved"]);
    assert_eq!(second["body"]["specification"]["entities"]["supply"]["fields"]["reserved"]["initial"],false);
    assert_eq!(second["body"]["specification"]["workflows"]["mark_supply_reserved"]["effects"][0]["constant"],true);
}

#[test]
fn original_repository_without_tests_generates_disjoint_typed_behavior_observations(){
    let snapshot=json!({"repositoryId":"owner/unfamiliar-reservation","revision":"source-only","files":[
        {"path":"model/Account.kt","source":"package model\ndata class Account(val balance: Int, val active: Boolean)\n"},
        {"path":"app/Reserve.kt","source":"package app\nimport model.Account\nfun canReserve(account: Account, amount: Int): Boolean = account.active && amount > 0 && account.balance >= amount\nfun decision(active: Boolean): String = if (active) \"allowed\" else \"denied\"\n"}
    ]});
    let entry=|symbol:&str,types:Value|json!({"language":"kotlin","path":"app/Reserve.kt","symbol":symbol,"parameterTypes":types});
    let mut q=json!({"operation":"cognition.engineering.repository.probe_behavior","snapshot":snapshot,"entries":[entry("canReserve",json!(["Account","Int"])),entry("decision",json!(["Boolean"]))],"grant":{"steps":256,"memoryBytes":128<<20}});
    let mut final_report=None;
    for _ in 0..4000 {let result=execute_cancelable(&q,&stop()).unwrap();
        if result["complete"]==true {final_report=Some(result);break;}
        assert!(result["blocker"].is_null(),"{:?}",result["blocker"]);q["checkpoint"]=result["checkpoint"].clone();}
    let r=final_report.expect("original source probes must settle");assert_eq!(r["state"],"source-probes-observed");
    assert_eq!(r["observedOutputsEstablishIntendedCorrectness"],false);assert_eq!(r["independentlyAuthored"],false);
    let reports=r["sourceEntries"].as_array().unwrap();assert_eq!(reports.len(),2);
    let reserve=&reports[0];assert_eq!(reserve["status"],"observed","{reserve}");
    assert!(reserve["identity"]["sourceClosure"].as_array().unwrap().iter().any(|row|row["path"]=="model/Account.kt"));
    let rows=reserve["cases"].as_array().unwrap();assert!(rows.len()>100);let mut ids=std::collections::BTreeSet::new();let mut partitions=std::collections::BTreeSet::new();let mut accepted=0;
    for row in rows{assert!(ids.insert(row["id"].as_str().unwrap()));partitions.insert(row["partition"].as_str().unwrap());
        assert_eq!(row["state"],"observed-completion","{row}");
        let a=&row["input"]["account"];let amount=row["input"]["amount"].as_i64().unwrap();
        let wanted=a["active"].as_bool().unwrap()&&amount>0&&a["balance"].as_i64().unwrap()>=amount;
        assert_eq!(row["output"],wanted,"{row}");if wanted{accepted+=1;}}
    assert!(accepted>0&&accepted<rows.len());assert_eq!(partitions.len(),3);
    assert_eq!(reports[1]["cases"].as_array().unwrap().len(),2);
    assert!(r["typeCompatibleCompositionHypotheses"].as_array().unwrap().iter().any(|link|link["producer"]["symbol"]=="canReserve"&&link["consumer"]["symbol"]=="decision"&&link["consumerParameter"]=="active"&&link["actualRuntimeDependencyEstablished"]==false));
}
#[test]
fn product_contract_derives_grouped_read_only_analytics_after_transactions(){
    let idea="Build an Android app. Each warehouse has a unique string id. Each shipment has a unique string id, a string warehouseId and an integer quantity. Each shipment warehouseId references warehouse id. Create and list warehouses. Create and update and list shipments. Count shipments by warehouseId. Sum quantity in shipments by warehouseId. Persist all records across restarts.";
    let report=execute_cancelable(&json!({"operation":"cognition.engineering.system.design","idea":idea,"sourceRoot":"original-warehouse-analytics","grant":{"memoryBytes":128<<20}}),&stop()).unwrap();
    assert_eq!(report["state"],"executable-system-contract-proposed","{report}");
    let operations=report["body"]["specification"]["operations"].as_array().unwrap();
    assert!(operations.iter().any(|op|op["kind"]=="sum"&&op["aggregate"]=="quantity"&&op["field"]=="warehouseid"));
    assert!(operations.iter().any(|op|op["kind"]=="count"&&op["field"]=="warehouseid"));
    let held=report["body"]["scenarioSuite"].as_array().unwrap().iter().filter(|case|case["partition"]=="final-evaluation").collect::<Vec<_>>();
    for case in held{
        let steps=case["steps"].as_array().unwrap();let counts=steps.iter().filter(|step|step["command"]["action"]=="count"&&step["expected"]["ok"]==true).map(|step|step["expected"]["value"].as_i64().unwrap()).collect::<std::collections::BTreeSet<_>>();
        assert!(counts.contains(&0)&&counts.contains(&1)&&counts.contains(&2),"{counts:?}");
        assert!(steps.iter().any(|step|step["command"]["action"]=="sum"&&step["expected"]["ok"]==true&&step["expected"]["value"].is_number()));
        assert!(steps.iter().any(|step|step["command"]["action"]=="sum"&&step["expected"]["error"]=="unknown-operation"));
        for step in steps.iter().filter(|step|matches!(step["command"]["action"].as_str(),Some("sum"|"count"))){assert_eq!(step["stateBeforeSha256"],step["stateAfterSha256"]);}
    }
    let natural="Build a project manager where people can create projects, add tasks to projects, count tasks by project, and preserve the data across restarts.";
    let generated=execute_cancelable(&json!({"operation":"cognition.engineering.system.design","idea":natural,"sourceRoot":"original-ordinary-analytics","grant":{"memoryBytes":128<<20}}),&stop()).unwrap();
    assert_eq!(generated["state"],"executable-system-contract-proposed","{}",generated["body"]["specification"]["unresolved"]);
    assert!(generated["body"]["specification"]["operations"].as_array().unwrap().iter().any(|op|op["kind"]=="count"&&op["field"]=="project_id"));
}
#[test]
fn source_probe_diagnoses_unfamiliar_defect_from_original_conditional_objective_without_tests(){
    let snapshot=json!({"repositoryId":"owner/reservation-policy","revision":"source-only-wrong","files":[
        {"path":"model/Account.kt","source":"package model\ndata class Account(val active: Boolean, val verified: Boolean)\n"},
        {"path":"app/Reserve.kt","source":"package app\nimport model.Account\nfun canReserve(account: Account, approved: Boolean): Boolean = account.active || approved\n"}
    ]});
    let entry=json!({"language":"kotlin","path":"app/Reserve.kt","symbol":"canReserve","parameterTypes":["Account","Boolean"]});
    let objective="When account.active is false, canReserve must return false. When approved is false, canReserve must return false. When account.active is true and approved is true, canReserve must return true.";
    let mut q=json!({"operation":"cognition.engineering.repository.probe_behavior","snapshot":snapshot,"entries":[entry],"probeObjective":objective,"grant":{"steps":256,"memoryBytes":64<<20}});
    let initial=execute_cancelable(&q,&stop()).unwrap();assert_eq!(initial["state"],"suspended");q["checkpoint"]=initial["checkpoint"].clone();
    let altered=json!({"operation":"cognition.engineering.repository.probe_behavior","snapshot":snapshot,"entries":[entry],"probeObjective":"When approved is false, canReserve must return true.","grant":{"steps":256,"memoryBytes":64<<20},"checkpoint":initial["checkpoint"]});
    assert!(execute_cancelable(&altered,&stop()).unwrap_err().starts_with("E_REVISION"));
    let mut result=None;for _ in 0..100{let r=execute_cancelable(&q,&stop()).unwrap();if r["complete"]==true{result=Some(r);break;}q["checkpoint"]=r["checkpoint"].clone();}
    let r=result.unwrap();assert_eq!(r["explicitObjectiveContractCount"],3,"{r}");
    assert_eq!(r["objectiveAssessmentStatus"],"observed-contradiction-to-explicit-objective");
    assert_eq!(r["objectiveContradictions"],4);assert_eq!(r["objectiveCoveredCases"],10);
    assert_eq!(r["fullObjectiveInterpretationEstablished"],false);assert_eq!(r["observedOutputsEstablishIntendedCorrectness"],false);
    let assessment=r["sourceEntries"][0]["objectiveAssessments"].as_array().unwrap();for a in assessment{
        let contract=&a["contract"]["contract"];let span=contract["sourceSpan"].as_array().unwrap();assert_eq!(contract["originalRequirement"],&objective[span[0].as_u64().unwrap()as usize..span[1].as_u64().unwrap()as usize]);
    }
    let cases=r["sourceEntries"][0]["cases"].as_array().unwrap();
    assert!(cases.iter().any(|row|row["input"]["account"]["active"]==false&&row["input"]["approved"]==true&&row["output"]==true&&row["objectiveAssessment"].as_array().unwrap().iter().any(|e|e["expected"]==false&&e["matched"]==false)));
}
#[test]
fn original_objective_prospective_repair_relinks_target_and_dependent_without_source_tests(){
    let snapshot=json!({"repositoryId":"owner/reservation-policy","revision":"source-only-wrong","files":[
        {"path":"model/Account.kt","source":"package model\ndata class Account(val active: Boolean, val verified: Boolean)\n"},
        {"path":"app/Reserve.kt","source":"package app\nimport model.Account\nfun canReserve(account: Account, approved: Boolean): Boolean = account.active || approved\nfun respond(account: Account, approved: Boolean): String = if (canReserve(account, approved)) \"allowed\" else \"denied\"\n"}
    ]});
    let entry=|symbol:&str|json!({"language":"kotlin","path":"app/Reserve.kt","symbol":symbol,"parameterTypes":["Account","Boolean"]});
    let objective="When account.active is false, canReserve must return false. When approved is false, canReserve must return false. When account.active is true and approved is true, canReserve must return true. When account.active is false, respond must return \"denied\". When approved is false, respond must return \"denied\". When account.active is true and approved is true, respond must return \"allowed\".";
    // Deliberately submit dependent first; reached actual source dependencies
    // must rank the foundational target before the dependent rather than use
    // caller order as a scripted repair choice.
    let mut q=json!({"operation":"cognition.engineering.repository.objective_repair","snapshot":snapshot,"entries":[entry("respond"),entry("canReserve")],"probeObjective":objective,"grant":{"steps":512,"memoryBytes":128<<20}});
    let mut fine_cursor=None;
    let mut final_report=None;for _ in 0..400{let r=execute_cancelable(&q,&stop()).unwrap();if r["complete"]==true{final_report=Some(r);break;}q["checkpoint"]=r["checkpoint"].clone();
      if fine_cursor.is_none()&&q["checkpoint"]["state"]["phase"]=="fit"{fine_cursor=Some(q.clone());}
    }
    let r=final_report.expect("original objective candidate should settle");
    let mut fine=fine_cursor.expect("fit cursor before candidate replay");fine["grant"]["steps"]=json!(3);fine["grant"]["primitiveWork"]=json!(1000);
    let mut fine_report=None;for _ in 0..4000{let f=execute_cancelable(&fine,&stop()).unwrap();if f["complete"]==true{fine_report=Some(f);break;}fine["checkpoint"]=f["checkpoint"].clone();}
    assert_eq!(fine_report.expect("small renewable grants must preserve progress"),r,"candidate replay changed across renewable grants");
    assert_eq!(r["state"],"objective-derived-isolated-repair-proposed","{r}");
    assert_eq!(r["originalSnapshotModified"],false);assert_eq!(r["independentSourceEvaluationEstablished"],false);
    assert_eq!(r["originalObjectiveEvidence"]["objectiveContradictions"],8);
    let source=r["candidate"]["replacementSource"].as_str().unwrap();assert!(!source.contains("|| approved"));assert!(source.contains("fun respond(account: Account, approved: Boolean): String = if (canReserve(account, approved)) \"allowed\" else \"denied\""));
    assert_eq!(r["candidate"]["sourcePath"],"app/Reserve.kt");
    assert_eq!(r["detail"]["explicitOrPreservationFailures"],0);assert_eq!(r["detail"]["unresolvedDownstreamBehaviorChanges"],0);assert_eq!(r["detail"]["candidateFrozenBeforeFinalReplay"],true);
    let cases=r["detail"]["prospectiveCases"].as_array().unwrap();assert!(cases.iter().any(|row|row["phase"]=="final"&&row["entry"]["symbol"]=="respond"&&row["matched"]==true&&row["explicitObjectiveExpectation"]==true));
    assert!(cases.iter().any(|row|row["phase"]=="final"&&row["entry"]["symbol"]=="canReserve"&&row["inputPartition"]=="final-evaluation"&&row["matched"]==true));
}
#[test]
fn original_kotlin_nested_computed_receiver_reconstructs_and_relinks_exact_lexical_value_block(){
    let snapshot=json!({"repositoryId":"owner/nested-computed-receiver","revision":"source","files":[
        {"path":"model/Item.kt","source":"package model\ndata class Item(val name: String, val ready: Boolean)\n"},
        {"path":"app/Use.kt","source":"package app\nimport model.Item\nfun normalize(name: String): Item = Item(name, true)\nfun usable(name: String, approved: Boolean): Boolean = normalize(name).ready && approved\nfun originalBlock(name: String, approved: Boolean): Boolean = kotlin.run { val item = normalize(name); item.ready } && approved\n"}
    ]});
    let entry=|symbol:&str|json!({"language":"kotlin","path":"app/Use.kt","symbol":symbol,"parameterTypes":["String","Boolean"]});
    let run=|snapshot:&Value,entry:Value,input:Value|{
        let mut q=json!({"operation":"cognition.engineering.repository.execute_workflow","snapshot":snapshot,"entry":entry,"input":input,"grant":{"steps":128,"memoryBytes":128<<20}});
        for _ in 0..100{let r=execute_cancelable(&q,&stop()).unwrap();if r["complete"]==true{return r;}q["checkpoint"]=r["checkpoint"].clone();}
        panic!("source value block did not settle");
    };
    let linked=execute_cancelable(&json!({"operation":"cognition.engineering.repository.import","snapshot":snapshot,"entry":entry("usable"),"grant":{"memoryBytes":128<<20}}),&stop()).unwrap();
    let proposal=crate::reasoning::source::kotlin::emit(&linked["originalEntryBinding"],snapshot["files"][1]["source"].as_str().unwrap(),&linked["program"],&linked,&entry("usable")).unwrap();
    assert!(proposal["replacementSource"].as_str().unwrap().contains("kotlin.run {"));
    let mut revised=snapshot.clone();revised["revision"]=json!("reconstructed");revised["files"][1]["source"]=proposal["replacementSource"].clone();
    for approved in [false,true]{
        let input=json!({"name":"Asterion","approved":approved});
        let original=run(&snapshot,entry("usable"),input.clone());let explicit_block=run(&snapshot,entry("originalBlock"),input.clone());let candidate=run(&revised,entry("usable"),input);
        assert_eq!(original["result"],approved);assert_eq!(explicit_block["result"],approved);assert_eq!(candidate["result"],approved,"{candidate}");
        assert!(candidate["identity"]["sourceClosure"].as_array().unwrap().iter().any(|row|row["path"]=="model/Item.kt"));
    }
}
#[test]
fn own_control_source_comprehension_probes_actual_compatibility_branches_from_original_literals(){
    let path="native/control-intelligence/src/cognition/engineering/analysis.rs";
    let source=include_str!("analysis.rs");
    let snapshot=json!({"repositoryId":"owner/asterion-control-self-source","revision":"exact-own-analysis-module","files":[{"path":path,"source":source}]});
    let mut q=json!({"operation":"cognition.engineering.repository.probe_behavior","snapshot":snapshot,"entries":[{"language":"rust","path":path,"symbol":"compatible"}],"grant":{"steps":512,"memoryBytes":128<<20}});
    let mut report=None;
    for _ in 0..400{let r=execute_cancelable(&q,&stop()).unwrap();if r["complete"]==true{report=Some(r);break;}q["checkpoint"]=r["checkpoint"].clone();}
    let r=report.expect("actual Control source exploration must settle");let observed=&r["sourceEntries"][0];
    assert_eq!(observed["status"],"observed","{observed}");
    let cases=observed["cases"].as_array().unwrap();let mut number_integer=false;let mut integer_number=false;let mut any=false;
    for row in cases{let a=row["input"]["expected"].as_str().unwrap();let b=row["input"]["actual"].as_str().unwrap();
        let wanted=a=="any"||b=="any"||a==b||(a=="number"&&b=="integer");
        assert_eq!(row["output"],wanted,"{row}");
        if a=="number"&&b=="integer"&&wanted{number_integer=true;}
        if a=="integer"&&b=="number"&&!wanted{integer_number=true;}
        if a=="any"&&b=="hello world"&&wanted{any=true;}
    }
    assert!(number_integer&&integer_number&&any,"Original typed source literals did not exercise actual asymmetric compatibility branches");
    assert_eq!(r["observedOutputsEstablishIntendedCorrectness"],false);
}
#[test]
fn original_constructive_objective_compiles_new_relational_search_mechanisms_without_application_runtime(){
    let objectives=[
        "Arrange all deployment steps so each prerequisite appears before its dependent. Return a valid order or report that none exists.",
        "Assign every region an allowed color. Adjacent regions must have different colors. Return a valid assignment or report that none exists."
    ];
    let mut digests=std::collections::BTreeSet::new();
    for objective in objectives{
        let mut request=json!({"operation":"cognition.engineering.mechanism.invent","objective":objective,"sourceRoot":"independent-constructive-objective","grant":{"memoryBytes":128<<20,"steps":65536}});
        let r=loop{let r=execute_cancelable(&request,&stop()).unwrap();if r["state"]!="suspended"{break r;}request["checkpoint"]=r["checkpoint"].clone();};
        assert_eq!(r["state"],"constraint-derived-mechanism-source-proposed","{r}");
        assert_eq!(r["provenance"]["predefinedApplicationFrameworkUsed"],false);
        let selection=&r["nativeProspectiveAssessment"];assert_eq!(selection["selectedBeforeFinalEvaluation"],true);assert_eq!(selection["allSelectedProspectiveCasesPassed"],true);
        assert_eq!(selection["candidateStrategies"].as_array().unwrap().len(),2);
        let best=selection["candidateStrategies"].as_array().unwrap().iter().filter(|x|x["allCandidateCasesPassed"]==true).min_by_key(|x|(x["worstObservedSteps"].as_u64().unwrap(),x["totalObservedSteps"].as_u64().unwrap())).unwrap();
        assert_eq!(best,&selection["selectedStrategy"]);

        assert!(digests.insert(r["mechanismDigest"].as_str().unwrap().to_owned()));
        let files=r["generatedFiles"].as_array().unwrap();assert_eq!(files.len(),2);
        assert!(files.iter().any(|f|f["language"]=="java"&&f["source"].as_str().unwrap().contains("static Object mechanism")));
        assert!(files.iter().any(|f|f["language"]=="python"&&f["source"].as_str().unwrap().contains("def solve(problem)")));
        assert!(r["program"]["functions"]["search"]["body"].to_string().contains("\"name\":\"search\""));
        let mut satisfiable=0;let mut unsatisfiable=0;let mut invalid=0;
        for case in r["prospectiveEvaluation"].as_array().unwrap(){
            let mut cursor=crate::cognition::continuation::start(&r["program"],&json!({"problem":case["input"]})).unwrap();
            let output=loop{let result=crate::cognition::continuation::resume(&cursor,&json!({"steps":1024,"memoryBytes":64<<20}),&stop()).unwrap();
                if result["state"]=="completed"{break result["result"].clone();}assert_eq!(result["state"],"suspended","{result}");cursor=result["checkpoint"].clone();};
            assert!(super::mechanism_invention::validates(&r["contract"],&case["input"],&output,&stop()).unwrap(),"case {case} native {output}");
            match case["expectedSatisfiable"].as_bool(){Some(true)=>satisfiable+=1,Some(false)=>unsatisfiable+=1,None=>invalid+=1}
        }
        assert!(satisfiable>0&&unsatisfiable>0&&invalid>0);
    }
}
#[test]
fn original_information_structure_selects_distinct_native_interface_compositions_and_worker_execution(){
    let objectives=[
        "Arrange all deployment steps so each prerequisite appears before its dependent. Return a valid order or report that none exists.",
        "Assign every region an allowed color. Adjacent regions must have different colors. Return a valid assignment or report that none exists."
    ];
    let mut layouts=std::collections::BTreeSet::new();
    for objective in objectives{
        let mut request=json!({"operation":"cognition.engineering.interface.invent","objective":objective,"sourceRoot":"original-interface-objective","grant":{"memoryBytes":128<<20,"steps":65536}});
        let r=loop{let r=execute_cancelable(&request,&stop()).unwrap();if r["state"]!="suspended"{break r;}request["checkpoint"]=r["checkpoint"].clone();};
        assert_eq!(r["state"],"native-interactive-source-proposed","{r}");
        let plan=&r["interfacePlan"];assert!(layouts.insert(plan["layout"].as_str().unwrap().to_owned()));
        assert!(plan["visualIdentity"]["accentWhiteContrast"].as_f64().unwrap()>=4.5);
        assert_eq!(plan["executionArchitecture"]["mode"],"local asynchronous worker");
        assert_eq!(r["provenance"]["predefinedApplicationFrameworkUsed"],false);
        let files=r["generatedFiles"].as_array().unwrap();assert_eq!(files.len(),7);
        let html=files.iter().find(|f|f["path"]=="index.html").unwrap()["source"].as_str().unwrap();
        assert!(!html.contains("Domain workspace"));assert!(html.contains(plan["title"].as_str().unwrap()));
        assert!(html.contains("member-name")&&html.contains("add-relation"));
        let src=files.iter().find(|f|f["path"]=="interface.js").unwrap()["source"].as_str().unwrap();
        assert!(src.contains("new Worker")&&src.contains("localStorage")&&src.contains("cancel-solve"));
        assert_eq!(r["provenance"]["actualRenderObserved"],false);
    }
}
#[test]
fn actual_control_source_function_extends_constraint_compiler_without_new_domain_operator(){
    let path="native/control-intelligence/src/cognition/engineering/analysis.rs";
    let source=include_str!("analysis.rs");
    let snapshot=json!({"repositoryId":"owner/asterion-control-self-source","revision":"exact-own-analysis-module","files":[{"path":path,"source":source}]});
    let objective="Assign every task an allowed type. Each task's expected type must be compatible with its assigned type. Return a valid assignment or report that none exists.";
    let mut request=json!({"operation":"cognition.engineering.mechanism.invent_from_source","objective":objective,"sourceRoot":"original-own-source-mechanism-objective","snapshot":snapshot,
        "entries":[{"language":"rust","path":path,"symbol":"escape"},{"language":"rust","path":path,"symbol":"compatible"}],"grant":{"memoryBytes":128<<20,"steps":65536}});
    let result=loop{let r=execute_cancelable(&request,&stop()).unwrap();if r["state"]!="suspended"{break r;}request["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(result["state"],"constraint-derived-mechanism-source-proposed","{result}");
    assert_eq!(result["contract"]["sourcePredicateAcquiredNotInvented"],true);
    let pred=&result["contract"]["predicates"][0];
    assert_eq!(pred["sourceIdentity"]["entry"]["symbol"],"compatible");
    assert_eq!(pred["assignedParameter"],"actual");assert!(pred["sourceIdentity"]["sourceClosure"].as_array().unwrap().iter().any(|u|u["path"]==path));
    let functions=result["program"]["functions"].as_object().unwrap();
    assert!(functions.keys().any(|k|k.starts_with("linked_")));
    assert_eq!(result["nativeProspectiveAssessment"]["allSelectedProspectiveCasesPassed"],true);
    let problem=json!({"variables":[{"id":"task-a","domain":["string","integer"]},{"id":"task-b","domain":["number","any"]}],
        "relation_compatible":[{"id":"task-a","expected":"number"},{"id":"task-b","expected":"integer"}]});
    let mut cursor=crate::cognition::continuation::start(&result["program"],&json!({"problem":problem})).unwrap();
    let output=loop{let r=crate::cognition::continuation::resume(&cursor,&json!({"steps":16384,"memoryBytes":128<<20}),&stop()).unwrap();if r["state"]=="completed"{break r["result"].clone();}cursor=r["checkpoint"].clone();};
    assert_eq!(output["ok"],true);assert!(super::mechanism_invention::validates(&result["contract"],&problem,&output,&stop()).unwrap());
    assert!(output["assignment"].as_array().unwrap().iter().any(|r|r["id"]=="task-a"&&r["value"]=="integer"));
    assert!(output["assignment"].as_array().unwrap().iter().any(|r|r["id"]=="task-b"&&r["value"]=="any"));
}
#[test]
fn original_objective_repair_composes_two_typed_edits_after_single_edit_frontier_fails(){
    let path="app/Range.kt";
    let source="package app\nfun validRange(value: Int): Boolean = value > 0 && value < 10\nfun message(value: Int): String = if (validRange(value)) \"accepted\" else \"rejected\"\n";
    let snapshot=json!({"repositoryId":"owner/source-only-range-workflow","revision":"exact-original-two-exclusive-boundary-defects","files":[{"path":path,"source":source}]});
    let entry=|symbol:&str|json!({"language":"kotlin","path":path,"symbol":symbol,"parameterTypes":["Int"]});
    let goal="When value is 0, validRange must return true. When value is 10, validRange must return true. When value is less than 0, validRange must return false. When value is greater than 10, validRange must return false. When value is 0, message must return \"accepted\". When value is 10, message must return \"accepted\".";
    let mut q=json!({"operation":"cognition.engineering.repository.objective_repair","snapshot":snapshot,"entries":[entry("message"),entry("validRange")],"probeObjective":goal,"grant":{"steps":16384,"memoryBytes":128<<20}});
    let result=loop{let r=execute_cancelable(&q,&stop()).unwrap();if r["complete"]==true{break r;}q["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(result["state"],"objective-derived-isolated-repair-proposed","{result}");
    assert_eq!(result["detail"]["selectedEditCount"],2);assert_eq!(result["detail"]["searchedEditBreadth"],2);
    assert!(result["candidateRejections"].as_array().unwrap().iter().any(|r|r["depth"]==1));
    assert_eq!(result["detail"]["explicitOrPreservationFailures"],0);assert_eq!(result["detail"]["unresolvedDownstreamBehaviorChanges"],0);
    assert_eq!(result["originalSnapshotModified"],false);assert_eq!(result["independentSourceEvaluationEstablished"],false);
    let revised=result["candidate"]["replacementSource"].as_str().unwrap();
    assert!(revised.contains(">= 0")&&revised.contains("<= 10"),"{revised}");
    assert!(revised.contains("fun message(value: Int): String = if (validRange(value)) \"accepted\" else \"rejected\""));
}
#[test]
fn original_compound_objective_invents_new_typed_predicate_without_domain_specific_operator(){
    let objective="Assign every order an allowed quantity. Each assignment is valid when assigned value times price plus fee is at most budget and assigned value is at least minimum. Return a valid assignment or report that none exists.";
    let mut q=json!({"operation":"cognition.engineering.mechanism.invent","objective":objective,"sourceRoot":"original-owner-quantity-requirement","grant":{"memoryBytes":128<<20,"steps":65536}});
    let result=loop{let r=execute_cancelable(&q,&stop()).unwrap();if r["state"]!="suspended"{break r;}q["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(result["state"],"constraint-derived-mechanism-source-proposed","{result}");
    assert_eq!(result["provenance"]["predicateDerivedFromOriginalObjective"],true);assert_eq!(result["provenance"]["sourcePredicateAcquiredNotInvented"],false);
    let pred=&result["contract"]["predicates"][0];let field=pred["relationField"].as_str().unwrap();
    assert_eq!(pred["originalSemanticExpression"]["kind"],"all");assert_eq!(pred["argumentBindings"].as_array().unwrap().len(),5);
    let problem=json!({"variables":[{"id":"a","domain":[0,2,4]},{"id":"b","domain":[1,3,7]},{"id":"c","domain":[1,4,8]}],(field):[
        {"id":"a","price":3,"fee":1,"budget":7,"minimum":2},{"id":"b","price":4,"fee":2,"budget":15,"minimum":3},{"id":"c","price":0,"fee":0,"budget":0,"minimum":4}]});
    let mut cursor=crate::cognition::continuation::start(&result["program"],&json!({"problem":problem})).unwrap();
    let output=loop{let r=crate::cognition::continuation::resume(&cursor,&json!({"steps":16384,"memoryBytes":128<<20}),&stop()).unwrap();if r["state"]=="completed"{break r["result"].clone();}cursor=r["checkpoint"].clone();};
    assert_eq!(output["ok"],true);assert!(super::mechanism_invention::validates(&result["contract"],&problem,&output,&stop()).unwrap());
    assert!(output["assignment"].as_array().unwrap().iter().any(|r|r["id"]=="a"&&r["value"]==2));
    assert!(output["assignment"].as_array().unwrap().iter().any(|r|r["id"]=="b"&&r["value"]==3));
    let interface=super::interface_invention::plan(&result,128<<20,&stop()).unwrap();assert_eq!(interface["state"],"native-interface-composition-source-proposed");
    assert_eq!(interface["interfacePlan"]["memberDomainKind"],"integer");assert_eq!(interface["interfacePlan"]["relations"][0]["arguments"].as_array().unwrap().len(),5);
    // Transfer a materially different expression structure without a new
    // domain generator or authored source function.
    let other="Assign every sample an allowed number. Each assignment is valid when assigned value minus offset is at least threshold or assigned value times factor is at most ceiling. Return a valid assignment or report that none exists.";
    let derived=super::mechanism_semantic_expression::derive(other,"original-second-objective",128<<20,&stop()).unwrap().unwrap();
    assert_eq!(derived["predicates"][0]["originalSemanticExpression"]["kind"],"any");
    assert!(super::mechanism_owned_predicate::evaluate(&derived["predicates"][0],&json!({"assigned_value":4,"offset":1,"threshold":3,"factor":10,"ceiling":1}),&stop()).unwrap());
    assert!(!super::mechanism_owned_predicate::evaluate(&derived["predicates"][0],&json!({"assigned_value":1,"offset":1,"threshold":3,"factor":10,"ceiling":1}),&stop()).unwrap());
}
#[test]
fn original_event_lifecycle_constructs_new_durable_async_machine_from_original_graph(){
    let objective="Create a persistent background transfer lifecycle. When a new transfer is submitted it begins queued. When a queued transfer starts it becomes running. When a running transfer succeeds it becomes completed. When a running transfer fails it becomes retryable. When a retryable transfer retries it becomes queued. When a queued transfer cancels it becomes cancelled. When a running transfer cancels it becomes cancelled. Preserve state between sessions. Return current state and event history.";
    let mut request=json!({"operation":"cognition.engineering.mechanism.invent","objective":objective,"sourceRoot":"original-transfer-lifecycle-objective","grant":{"memoryBytes":128<<20,"steps":16384}});
    let generated=loop{let r=execute_cancelable(&request,&stop()).unwrap();if r["state"]!="suspended"{break r;}request["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(generated["state"],"native-lifecycle-source-proposed","{generated}");
    assert_eq!(generated["contract"]["initialState"],"queued");assert_eq!(generated["contract"]["createEvent"],"submitted");
    assert_eq!(generated["contract"]["transitions"].as_array().unwrap().len(),6);
    assert_eq!(generated["provenance"]["workerArchitectureDerivedFromOriginalObjective"],true);assert_eq!(generated["generatedFiles"].as_array().unwrap().len(),3);
    let problem=json!({"prior":null,"events":[{"id":"a","kind":"submitted"},{"id":"a","kind":"starts"},{"id":"a","kind":"fails"},{"id":"b","kind":"submitted"},{"id":"a","kind":"retries"},{"id":"a","kind":"starts"},{"id":"a","kind":"succeeds"},{"id":"a","kind":"cancels"},{"id":"b","kind":"cancels"},{"id":"b","kind":"starts"}]});
    let mut vm=crate::cognition::continuation::start(&generated["program"],&json!({"problem":problem})).unwrap();
    let result=loop{let r=crate::cognition::continuation::resume(&vm,&json!({"memoryBytes":128<<20,"steps":16384}),&stop()).unwrap();if r["state"]=="completed"{break r["result"].clone();}vm=r["checkpoint"].clone();};
    assert_eq!(result,super::lifecycle_invention::oracle(&generated["contract"],&problem).unwrap());
    assert_eq!(result["accepted"],8);assert_eq!(result["rejected"],2);
    assert_eq!(result["records"][0]["state"],"completed");assert_eq!(result["records"][1]["state"],"cancelled");
    assert_eq!(generated["publicationAuthorized"],false);assert_eq!(generated["provenance"]["hostExecutionObserved"],false);
}
#[test]
fn original_resource_effect_objective_derives_stream_pipeline_and_concurrent_worker_source(){
    let objective="Create a persistent background transfer lifecycle. When a new transfer is submitted it begins queued. When a queued transfer starts it becomes running. When a running transfer succeeds it becomes completed. When a running transfer fails it becomes retryable. When a running transfer is interrupted it becomes retryable. When a retryable transfer retries it becomes queued. When a queued transfer cancels it becomes cancelled. When a running transfer cancels it becomes cancelled. While running, retrieve bytes from the supplied HTTP URL. Atomically store received bytes in the supplied destination file. Run background resource processing concurrently. Preserve state between sessions. Return current state and event history.";
    let mut request=json!({"operation":"cognition.engineering.mechanism.invent","objective":objective,"sourceRoot":"original-owner-resource-pipeline-requirements","grant":{"memoryBytes":128<<20,"steps":16384}});
    let generated=loop{let r=execute_cancelable(&request,&stop()).unwrap();if r["state"]!="suspended"{break r;}request["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(generated["state"],"native-lifecycle-source-proposed","{generated}");
    let effect=&generated["contract"]["effectPipeline"];
    assert_eq!(effect["originalActiveState"],"running");assert_eq!(effect["interruptionEvent"],"interrupted");
    assert_eq!(effect["dataflow"][0]["primitive"],"read-http-stream");assert_eq!(effect["dataflow"][1]["primitive"],"atomic-local-file-publish");
    assert_eq!(generated["generatedFiles"].as_array().unwrap().len(),5);
    assert_eq!(generated["provenance"]["effectPipelineDerivedFromOriginalObjective"],true);assert_eq!(generated["externalEffectsAuthorized"],false);
    assert!(generated["generatedFiles"].as_array().unwrap().iter().any(|f|f["language"]=="python-effects"&&f["source"].as_str().unwrap().contains("asyncio.Semaphore")));
    assert!(generated["generatedFiles"].as_array().unwrap().iter().any(|f|f["language"]=="java-effects"&&f["source"].as_str().unwrap().contains("Executors.newFixedThreadPool")));
    let view=super::interface_invention::plan(&generated,128<<20,&stop()).unwrap();
    assert_eq!(view["state"],"native-lifecycle-interface-source-proposed","{view}");
    let plan=&view["interfacePlan"];assert_eq!(plan["informationStructure"],"concurrent-resource-state-board");
    assert_eq!(plan["createAction"]["event"],"submitted");
    assert_eq!(plan["inputControls"][0]["kind"],"http-address");
    assert_eq!(plan["inputControls"][1]["kind"],"local-filename");
    let states=plan["stateViews"].as_array().unwrap();
    let running=states.iter().find(|r|r["state"]=="running").unwrap();assert_eq!(running["progress"],"observed-indeterminate");
    assert_eq!(running["actions"],json!([{"label":"Cancels","event":"cancels","binding":"cancel"}]));
    let retryable=states.iter().find(|r|r["state"]=="retryable").unwrap();assert_eq!(retryable["actions"][0]["binding"],"retry");
    assert!(states.iter().find(|r|r["state"]=="completed").unwrap()["actions"].as_array().unwrap().is_empty());
    assert_eq!(view["externalEffectsAuthorized"],false);
    assert_eq!(view["androidDeviceExecuted"],false);
    assert!(view["generatedFiles"].as_array().unwrap().iter().any(|f|f["path"]=="app/src/main/AndroidManifest.xml"&&f["source"].as_str().unwrap().contains("android.permission.INTERNET")));
    assert!(view["generatedFiles"].as_array().unwrap().iter().any(|f|f["path"].as_str().unwrap().ends_with("/ResourceService.java")));

}
#[test]
fn original_dependency_recurrence_constructs_new_expression_and_incremental_graph_source(){
 let objective="Create an incremental dependency graph. Each task has duration and predecessors. Derive finish as duration plus maximum of finish over predecessors with empty zero. Reject unknown predecessor references and cycles. Recompute affected tasks after updates. Preserve state between sessions.";
 let mut request=json!({"operation":"cognition.engineering.mechanism.invent","objective":objective,"sourceRoot":"original-incremental-dependency-objective","grant":{"memoryBytes":128<<20,"steps":16384}});
 let generated=loop{let r=execute_cancelable(&request,&stop()).unwrap();if r["state"]!="suspended"{break r;}request["checkpoint"]=r["checkpoint"].clone();};
 assert_eq!(generated["state"],"native-incremental-graph-source-proposed","{generated}");
 assert_eq!(generated["contract"]["localField"],"duration");assert_eq!(generated["contract"]["dependencyField"],"predecessors");assert_eq!(generated["contract"]["aggregate"],"maximum");
 assert_eq!(generated["nativeProspectiveAssessment"].as_array().unwrap().len(),8);
 assert_eq!(generated["nativeGeneratedGraphScenarios"].as_array().unwrap().len(),6);
 assert_eq!(generated["generatedFiles"].as_array().unwrap().len(),4);
 let ui=&generated["interfaceCandidate"];assert_eq!(ui["config"]["dependencyField"],"predecessors");
 assert_eq!(ui["originalMechanismDigest"],generated["mechanismDigest"]);
 assert_eq!(ui["generatedFiles"].as_array().unwrap().len(),5);
 assert_eq!(ui["provenance"]["recurrenceJavaScriptCompiledFromSameNativeProgram"],true);
 let js=ui["generatedFiles"].as_array().unwrap().iter().find(|f|f["path"]=="graph_contract.js").unwrap()["source"].as_str().unwrap();
 assert!(js.contains("function solve(input)")&&js.contains("typeof v!=='bigint'")&&js.contains("M.fold("));

 assert_eq!(ui["androidCandidate"]["generatedFiles"].as_array().unwrap().len(),7);
 assert_eq!(ui["androidCandidate"]["permissions"],json!([]));
 assert_eq!(ui["provenance"]["independentInterfaceInventionQualified"],false);

 assert!(generated["nativeProspectiveAssessment"].as_array().unwrap().iter().all(|r|r["matched"]==true));assert_eq!(generated["publicationAuthorized"],false);
}

#[test]
fn exact_signed_javascript_reuses_general_control_and_collection_lowering(){
    let p=program(json!({"op":"record","fields":{
        "exactMaximum":{"op":"const","value":i64::MAX},
        "exactMinimum":{"op":"const","value":i64::MIN},
        "summed":{"op":"fold","value":{"op":"input","path":"/values"},"initial":{"op":"const","value":0},"itemName":"item","indexName":"index","accumulatorName":"acc","body":{"op":"integer","operator":"add","args":[{"op":"var","name":"acc"},{"op":"var","name":"item"}]}},
        "ordered":{"op":"unique","order":"numeric","value":{"op":"input","path":"/values"},"itemName":"item","indexName":"index","key":{"op":"var","name":"item"}},
        "ordinals":{"op":"map","value":{"op":"range","start":{"op":"const","value":-2},"end":{"op":"const","value":1}},"itemName":"item","indexName":"index","body":{"op":"integer","operator":"add","args":[{"op":"var","name":"item"},{"op":"var","name":"index"}]}}
    }}),&BTreeMap::new());
    let source=mechanism_javascript::compile_exact_i64_script(&p).unwrap();
    assert!(source.contains("9223372036854775807n")&&source.contains("-9223372036854775808n"));
    assert!(mechanism_javascript::compile(&p).is_err(),"safe-number mode must not silently round exact values");
    let values=json!({"values":[i64::MAX-5,2,3]});let expected=json!({"exactMaximum":i64::MAX,"exactMinimum":i64::MIN,"summed":i64::MAX,"ordered":[2,3,i64::MAX-5],"ordinals":[-2,0,2]});
    let mut request=json!({"operation":"cognition.engineering.evaluate","program":p,"cases":[{"id":"separate-signed-collection","sourceRoot":"independent-exact-js","partition":"evaluation","input":values,"output":expected}],"grant":{"steps":16384,"executionSteps":16384,"memoryBytes":128<<20}});
    let assessment=loop{let r=execute_cancelable(&request,&stop()).unwrap();if r["state"]!="suspended"{break r;}request["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(assessment["passed"],true,"{assessment}");
    if let Some(path)=std::env::var_os("CONTROL_NATIVE_EXACT_JS_EVIDENCE_OUT"){std::fs::write(path,serde_json::to_vec(&json!({"source":source,"program":p,"nativeAssessment":assessment})).unwrap()).unwrap();}
}

#[test]
fn original_graph_recursions_compose_new_formulas_and_bind_paraphrased_roles(){
 let objectives=[
  ("Create an incremental dependency graph. Each relay has input and parents. Derive output as (input times 3) plus maximum of output over parents minus (minimum of output over parents times 2) with empty zero. Reject unknown references and cycles. Recompute affected relays after updates. Preserve state between sessions.","relay","input","parents","output",json!({"origin":12,"left":-18,"right":9,"join":54,"separate":0})),
  ("Build a dependency graph. Every package has a price and inputs. A package's total equals its price plus (sum of total among its inputs times 2). If there are no inputs, use zero for the aggregate. Reject missing references and cyclic dependencies. Only recalculate affected packages after updates, and retain state across restarts.","package","price","inputs","total",json!({"origin":4,"left":6,"right":15,"join":45,"separate":0})),
 ];
 let mut results=vec![];
 for(goal,entity,local,deps,result,expected)in objectives{
  let mut request=json!({"operation":"cognition.engineering.mechanism.invent","objective":goal,"sourceRoot":"independent-compositional-graph-objective","grant":{"memoryBytes":128<<20,"steps":16384}});
  let generated=loop{let r=execute_cancelable(&request,&stop()).unwrap();if r["state"]!="suspended"{break r;}request["checkpoint"]=r["checkpoint"].clone();};
  assert_eq!(generated["state"],"native-incremental-graph-source-proposed","{generated}");
  assert_eq!(generated["contract"]["entity"],entity);assert_eq!(generated["contract"]["localField"],local);assert_eq!(generated["contract"]["dependencyField"],deps);assert_eq!(generated["contract"]["resultField"],result);
  let diamond=generated["nativeGeneratedGraphScenarios"].as_array().unwrap().iter().find(|r|r["origin"]=="diamond").unwrap();
  assert_eq!(diamond["expected"]["values"],expected,"independent diamond recurrence");
  assert!(generated["nativeProspectiveAssessment"].as_array().unwrap().iter().all(|r|r["matched"]==true));assert_ne!(generated["contract"]["recurrenceExpression"],Value::Null);
  results.push(generated);
 }
 for goal in [
  "Create a dependency graph. Each relay has input and parents. Derive output as input plus maximum of other over parents with empty zero. Reject unknown references and cycles. Recompute affected relays after updates. Preserve state between sessions.",
  "Create a dependency graph. Each relay has input and parents. Derive output as input plus maximum of output over parents with empty zero. Reject unknown references and cycles. Recompute affected relays after updates. Preserve state between sessions. Ignore some errors without reporting them.",
  "Create a dependency graph. Each relay has input and parents. Derive output as input plus maximum of output over parents with empty zero. If there are no parents, use one for the aggregate. Reject unknown references and cycles. Recompute affected relays after updates. Preserve state between sessions."
 ]{
  let r=execute_cancelable(&json!({"operation":"cognition.engineering.mechanism.invent","objective":goal,"sourceRoot":"independent-ambiguous-graph-objective","grant":{"memoryBytes":128<<20,"steps":16384}}),&stop()).unwrap();
  assert_eq!(r["state"],"graph-original-recurrence-unresolved","unresolved original clause or inconsistent role must not acquire success: {r}");
 }
 if let Some(path)=std::env::var_os("CONTROL_NATIVE_COMPOSED_GRAPH_EVIDENCE_OUT"){std::fs::write(path,serde_json::to_vec(&json!({"mechanisms":results})).unwrap()).unwrap();}
}

#[test]
fn derives_original_dependency_optimization_from_inequalities_without_supplied_aggregate(){
 let objectives=[
  ("Create an incremental dependency graph. Each work has duration and prerequisites. The start must be at least every finish among prerequisites. Choose the smallest valid start. If there are no prerequisites use zero for the start. The finish equals start plus duration. Reject missing references and cyclic dependencies. Recompute affected work after changes. Retain state across restarts.",json!({"origin":4,"left":2,"right":11,"join":14,"separate":0}),1),
  ("Build a dependency graph. Every node has base and links. The ceiling must be at least every value among links. Choose the smallest valid ceiling. If there are no links use zero for the ceiling. The floor must be at most every value among links. Choose the largest valid floor. If there are no links use one for the floor. The value equals base plus ceiling minus (floor times 2). Reject missing references and cyclic dependencies. Recompute affected nodes after updates. Retain state across restarts.",json!({"origin":2,"left":-4,"right":5,"join":16,"separate":-2}),2),
 ];
 let inconsistent=objectives[0].0.replace("smallest valid start","largest valid start");
 for(goal,expected,count)in objectives{
  let mut request=json!({"operation":"cognition.engineering.mechanism.invent","objective":goal,"sourceRoot":"independent-original-extremal-dependency-design","grant":{"memoryBytes":128<<20,"steps":16384}});
  let generated=loop{let r=execute_cancelable(&request,&stop()).unwrap();if r["state"]!="suspended"{break r;}request["checkpoint"]=r["checkpoint"].clone();};
  assert_eq!(generated["state"],"native-incremental-graph-source-proposed","{generated}");
  assert_eq!(generated["contract"]["inferredOptimalDependencyBounds"].as_object().unwrap().len(),count);
  assert!(generated["prospectiveEvaluation"].as_array().unwrap().iter().all(|c|c["originalBoundFeasibilityProofs"].as_array().is_some_and(|p|p.len()==count&&p.iter().all(|v|v["proved"]==true))));
  let diamond=generated["nativeGeneratedGraphScenarios"].as_array().unwrap().iter().find(|r|r["origin"]=="diamond").unwrap();
  assert_eq!(diamond["expected"]["values"],expected);
  assert!(generated["nativeProspectiveAssessment"].as_array().unwrap().iter().all(|v|v["matched"]==true));
 }
 let result=execute_cancelable(&json!({"operation":"cognition.engineering.mechanism.invent","objective":inconsistent,"sourceRoot":"unestablished-original-optimal-bound","grant":{"memoryBytes":128<<20,"steps":16384}}),&stop()).unwrap();
 assert_eq!(result["state"],"graph-original-recurrence-unresolved");assert!(result["contract"]["reason"].as_str().unwrap().contains("optimal"));
}

#[test]
fn learns_closed_composite_subplans_from_own_generated_programs_without_domain_templates(){
    let generate=|objective:&str,root:&str|{
        let mut request=json!({"operation":"cognition.engineering.mechanism.invent","objective":objective,"sourceRoot":root,"grant":{"memoryBytes":128<<20,"steps":16384}});
        loop{let r=execute_cancelable(&request,&stop()).unwrap();if r["state"]!="suspended"{assert_eq!(r["state"],"native-incremental-graph-source-proposed");break r;}request["checkpoint"]=r["checkpoint"].clone();}
    };
    let relay=generate("Create a dependency graph. Each relay has input and parents. Derive output as (input times 3) plus maximum of output over parents minus (minimum of output over parents times 2) with empty zero. Reject unknown references and cycles. Recompute affected relays after updates. Preserve state between sessions.","original-invented-relay-for-acquisition");
    let package=generate("Build a dependency graph. Every package has a price and inputs. A package's total equals its price plus (sum of total among its inputs times 2). If there are no inputs, use zero for the aggregate. Reject missing references and cyclic dependencies. Only recalculate affected packages after updates, and retain state across restarts.","original-invented-package-for-acquisition");
    let corpus=json!([{"sourceRoot":"native-generated-original-relay","sourceLineage":[relay["sourceRoot"]],"program":relay["program"],"inputTypes":{"/problem/local":"integer","/problem/dependencyValues":"array"}},
        {"sourceRoot":"native-generated-original-package","sourceLineage":[package["sourceRoot"]],"program":package["program"],"inputTypes":{"/problem/local":"integer","/problem/dependencyValues":"array"}}]);
    let ordinary=acquire_grammar(&json!({"corpus":corpus,"start":"integer","grant":{"steps":16384,"memoryBytes":128<<20}}),&stop()).unwrap();
    let learned=acquire_grammar(&json!({"corpus":corpus,"start":"integer","retainClosedSubplans":true,"grant":{"steps":16384,"memoryBytes":128<<20}}),&stop()).unwrap();
    assert_eq!(ordinary["state"],"acquired");assert_eq!(learned["state"],"acquired");
    let ids=learned["receipt"]["closedCompositeSubplanIds"].as_array().unwrap();assert!(ids.len()>=2,"{learned}");
    let grammar=Grammar::read(&learned["grammar"]).unwrap();
    for production in grammar.productions.iter().filter(|p|ids.iter().any(|id|id.as_str()==Some(p.id.as_str()))){
        assert!(production.requires.is_empty()&&production.source_roots.iter().any(|r|r=="original-invented-relay-for-acquisition"||r=="original-invented-package-for-acquisition"));
        let original=program(production.template.clone(),&grammar.functions);
        assert!(analysis::pure_closed(&original).is_ok());
    }
    assert!(learned["grammar"]["productions"].as_array().unwrap().len()>ordinary["grammar"]["productions"].as_array().unwrap().len());
    assert_eq!(learned["independentQualification"],false);
    if let Some(path)=std::env::var_os("CONTROL_NATIVE_SUBPLAN_ACQUISITION_OUT"){
        let target=generate("Create a dependency graph. Each station has fee and inputs. Derive price as fee plus sum of price over inputs minus maximum of price over inputs with empty zero. Reject missing references and cyclic dependencies. Recompute affected stations after changes. Retain state across restarts.","new-original-station-behavior-target");
        // The later construction receives behavior generated from the new
        // original objective, not its directly lowered source program.
        std::fs::write(path,serde_json::to_vec(&json!({"originalCorpus":corpus,"baselineGrammar":ordinary["grammar"],"learnedGrammar":learned["grammar"],"learnedReceipt":learned["receipt"],"targetOriginalObjective":target["originalObjective"],"targetSourceRoot":target["sourceRoot"],"targetProspectiveBehavior":target["prospectiveEvaluation"]})).unwrap()).unwrap();
    }
}

#[test]
fn acquired_subplan_priority_preserves_original_search_and_replays_its_seed(){
    let source=program(json!({"op":"integer","operator":"add","args":[{"op":"input","path":"/left"},{"op":"input","path":"/right"}]}),&BTreeMap::new());
    let acquired=acquire_grammar(&json!({"start":"integer","retainClosedSubplans":true,"corpus":[{"sourceRoot":"original-priority-source","program":source,"inputTypes":{"/left":"integer","/right":"integer"}}],"grant":{"steps":128,"memoryBytes":64<<20}}),&stop()).unwrap();
    let fit=json!([row("priority-a",json!({"left":2,"right":3}),json!(5)),row("priority-b",json!({"left":-4,"right":1}),json!(-3))]);
    let cursor=start_search(&json!({"grammar":acquired["grammar"],"observations":fit}),false).unwrap();
    let mut q=json!({"operation":"cognition.engineering.prioritize_acquired_construction","grammar":acquired["grammar"],"observations":fit,"searchCheckpoint":cursor,"grant":{"steps":512,"executionSteps":4096,"memoryBytes":128<<20}});
    let seed=loop{let r=execute_cancelable(&q,&stop()).unwrap();assert_eq!(r["completeSearchPreserved"],true);if r["state"]!="suspended"{break r;}q["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(seed["state"],"seed");let fit_result=seek(resume_search(&seed["searchCheckpoint"],&json!({"steps":16384,"executionSteps":4096,"memoryBytes":128<<20}),&stop()).unwrap(),10000);
    assert_eq!(fit_result["state"],"candidate");assert_eq!(fit_result["independentQualification"],false);
    let mut changed=q.clone();changed["observations"][0]["output"]=json!(99);
    assert!(execute_cancelable(&changed,&stop()).unwrap_err().starts_with("E_REVISION"));
}

#[test]
fn original_java_numeric_profile_migrates_exact_stale_declaration_without_replaying_other_units(){
 let snapshot=json!({"repositoryId":"owner/java-value-migration","revision":"source","files":[
 {"path":"A.java","source":"public class A {public static int increment(int a){return a+1;}}"},
 {"path":"B.kt","source":"fun ready(value:Boolean):Boolean = value"}]});
 let mut q=json!({"operation":"cognition.engineering.repository.index","snapshot":snapshot,"grant":{"work":1,"memoryBytes":128<<20}});
 let r=execute_cancelable(&q,&stop()).unwrap();let mut old=r["checkpoint"]["state"].clone();assert_eq!(old["cursor"],1);old["structuralProfile"]=json!(13);old["units"][0]["file"].as_object_mut().unwrap().remove("javaValueProfile");
 for symbol in old["units"][0]["file"]["symbols"].as_array_mut().unwrap(){symbol.as_object_mut().unwrap().remove("javaValueSignature");}
 let digest=asterion_store::operative::digest("control.engineering.repository-index-checkpoint",&old).unwrap();q["checkpoint"]=json!({"state":old,"digest":digest});q["grant"]["work"]=json!(128);
 let finished=execute_cancelable(&q,&stop()).unwrap();assert_eq!(finished["state"],"indexed");
 assert_eq!(finished["progress"]["javaUnitsReindexed"],1);assert_eq!(finished["progress"]["kotlinUnitsReindexed"],0);
 let a=&finished["units"][0]["file"];assert_eq!(a["javaValueProfile"],2);
 assert!(a["symbols"].as_array().unwrap().iter().any(|u|u["name"]=="increment"&&u["javaValueSignature"]["returnType"]=="int"));
}
