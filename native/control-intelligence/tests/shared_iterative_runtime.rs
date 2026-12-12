//! Independent runtime properties. These tests are externally authored; they
//! are neither acquired intelligence nor a claim of target-device qualification.
use asterion_store::{native_program, operative::{Budget,Limits}};
use control_intelligence::{cognition::continuation,dispatch};
use serde_json::{json,Value};
use std::sync::atomic::AtomicBool;
fn c(v:Value)->Value{json!({"op":"const","value":v})}
fn v(n:&str)->Value{json!({"op":"var","name":n})}
fn p(body:Value)->Value{json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":body,"functions":{}})}
fn direct(program:&Value,input:&Value,limits:Limits)->Result<Value,String>{
    let cancel=AtomicBool::new(false);let mut b=Budget::new(limits,&cancel);
    let mut deny=|_:u32,_:&Value,_:u64,_:u64|->asterion_store::Result<(Value,u64)>{Err("undeclared test capability".into())};
    native_program::execute(program,input,&mut b,&mut deny).map_err(|e|e.to_string())
}
fn limits()->Limits{Limits{work:100_000_000,memory_bytes:256<<20,output_bytes:32<<20,depth:4096,branches:1_000_000,..Default::default()}}
fn sum_program(n:u64)->Value{
    let mut program=p(json!({"op":"call","name":"sum","args":[c(json!(n))]}));
    program["functions"]=json!({"sum":{"parameters":["n"],"body":{"op":"if","condition":{"op":"compare","operator":"eq","args":[v("n"),c(json!(0))]},
        "then":c(json!(0)),"else":{"op":"integer","operator":"add","args":[v("n"),{"op":"call","name":"sum","args":[{"op":"integer","operator":"sub","args":[v("n"),c(json!(1))]}]}]}}}});
    program
}
#[test]
fn non_tail_function_recursion_uses_frames_on_the_default_test_thread_stack(){
    for n in [0_u64,1,37,240]{
        // Independent closed-form oracle; no altered Rust stack allowance.
        assert_eq!(direct(&sum_program(n),&Value::Null,limits()).unwrap(),json!(n*(n+1)/2));
    }
}
#[test]
fn logical_depth_and_work_remain_enforced_without_a_stack_overflow(){
    let program=sum_program(240);let mut shallow=limits();shallow.depth=12;
    assert!(direct(&program,&Value::Null,shallow).unwrap_err().contains("depth"));
    let cancel=AtomicBool::new(false);let mut small=limits();small.work=120;
    let mut b=Budget::new(small,&cancel);
    let mut deny=|_:u32,_:&Value,_:u64,_:u64|->asterion_store::Result<(Value,u64)>{Err("undeclared".into())};
    assert!(native_program::execute(&program,&Value::Null,&mut b,&mut deny).is_err());
    assert!(b.work>0,"failed work must remain settled in the enclosing ledger");
}
#[test]
fn legacy_checkpoint_migration_preserves_committed_work_and_json_null(){
    let program=p(json!({"op":"map","value":{"op":"input"},"body":c(Value::Null)}));
    let cancel=AtomicBool::new(false);
    let first=continuation::run(&program,&json!([1,2,3,4]),&json!({"steps":8}),&cancel).unwrap();
    let mut legacy=first["checkpoint"].clone();
    legacy.as_object_mut().unwrap().remove("digestEncoding");
    legacy["state"]["schema"]=json!("asterion.control.program-continuation/2");
    for frame in legacy["state"]["frames"].as_array_mut().unwrap(){frame.as_object_mut().unwrap().remove("depth");}
    legacy["digest"]=json!(asterion_store::operative::digest("control.continuation.state",&legacy["state"]).unwrap());
    let current=continuation::resume(&first["checkpoint"],&json!({"steps":1000}),&cancel).unwrap();
    let migrated=continuation::resume(&legacy,&json!({"steps":1000}),&cancel).unwrap();
    assert_eq!(migrated["result"],json!([null,null,null,null]));
    assert_eq!(migrated["receipt"]["totalSteps"],current["receipt"]["totalSteps"]);
    assert_eq!(migrated["receipt"]["totalNativeWork"],current["receipt"]["totalNativeWork"]);
    assert_eq!(migrated["checkpoint"]["state"]["schema"],"asterion.control.program-continuation/3");
}
#[test]
fn exact_checkpoint_seal_detects_even_canonically_equivalent_text_substitution(){
    let program=p(json!({"op":"input"}));let mut cp=continuation::start(&program,&json!("é")).unwrap();
    cp["state"]["input"]=json!("e\u{301}");
    let err=continuation::resume(&cp,&json!({"steps":20}),&AtomicBool::new(false)).unwrap_err();
    assert!(err.starts_with("E_INTEGRITY"));
}
#[test]
fn effectful_function_is_executed_once_in_its_original_authority_path(){
    let mut program=p(json!({"op":"call","name":"observe","args":[]}));
    program["functions"]=json!({"observe":{"parameters":[],"body":{"op":"native.query","request":c(json!({"id":"probe"}))}}});
    let cancel=AtomicBool::new(false);let mut b=Budget::new(limits(),&cancel);let mut calls=0;
    let mut observe=|_:u32,_:&Value,_:u64,_:u64|->asterion_store::Result<(Value,u64)>{calls+=1;Err("source observation failed".into())};
    assert!(native_program::execute(&program,&Value::Null,&mut b,&mut observe).is_err());
    assert_eq!(calls,1,"engine selection must not retry a failed effect");
}
#[test]
fn previous_hygiene_constructor_now_executes_through_the_actual_wp09_entry(){
    let original=p(json!({"op":"record","fields":{"op":c(json!("map")),"value":{"op":"input","path":"/values"},"body":{"op":"input","path":"/body"},"itemName":{"op":"input","path":"/item"}}}));
    let candidate=p(json!({"op":"merge","replace":true,"args":[original["body"],{"op":"record","fields":{"indexName":{"op":"input","path":"/proposedOrdinal"}}}]}));
    let proposal=dispatch(json!({"operation":"cognition.engineering.hygienize","original":original,"candidate":{"program":candidate}})).unwrap();
    for prefix in ["","outer","nom/λ"]{
        let input=json!({"values":c(json!([8,4,11])),"item":"index","proposedOrdinal":prefix,
            "body":{"op":"record","fields":{"item":v("index"),"caller":v(prefix)}}});
        let made=direct(&proposal["program"],&input,limits()).unwrap();
        assert_ne!(made["indexName"],prefix);
        let bound=p(json!({"op":"let","bindings":[{"name":prefix,"value":c(json!(73))}],"body":made}));
        assert_eq!(direct(&bound,&Value::Null,limits()).unwrap(),json!([{"item":8,"caller":73},{"item":4,"caller":73},{"item":11,"caller":73}]));
    }
}
#[test]
fn fixed_native_profiles_do_not_request_repeated_work_or_memory_renewal(){
    let source=p(json!({"op":"rational","value":c(json!("1".repeat(129)))}));
    let cancel=AtomicBool::new(false);
    let result=continuation::run(&source,&Value::Null,&json!({"steps":1000,"primitiveWork":10000000}),&cancel).unwrap();
    assert_eq!(result["state"],"suspended");
    assert_eq!(result["blocker"]["kind"],"native-profile");
    assert_eq!(result["blocker"]["policyBoundary"]["renewableByPrimitiveGrant"],false);
    assert!(result["blocker"].get("requestedPrimitiveWork").is_none());
    assert!(result["blocker"].get("minimumMemoryBytes").is_none());
    assert!(result["blocker"].get("requestedMemoryBytes").is_none());
    let retried=continuation::resume(&result["checkpoint"],&json!({"steps":1000,"primitiveWork":100000000,"memoryBytes":256<<20}),&cancel).unwrap();
    assert_eq!(retried["blocker"]["kind"],"native-profile");
    assert_eq!(retried["receipt"]["totalSteps"],result["receipt"]["totalSteps"]);
}

#[test]
fn consumed_collection_payloads_are_released_without_replaying_or_losing_outputs(){
    let source=p(json!({"op":"map","value":{"op":"input"},"body":v("item")}));
    let input=json!([{"id":1,"payload":"a".repeat(4096)},{"id":2,"payload":"b".repeat(4096)},{"id":3,"payload":"c".repeat(4096)}]);
    let cancel=AtomicBool::new(false);
    let partial=continuation::run(&source,&input,&json!({"steps":7,"memoryBytes":8<<20,"profile":true}),&cancel).unwrap();
    assert_eq!(partial["state"],"suspended");
    let rows=partial["checkpoint"]["state"]["collections"].as_object().unwrap().values().next().unwrap();
    assert_eq!(rows["items"][0],Value::Null,"committed source payload must no longer occupy a retained collection slot");
    assert_eq!(rows["output"][0],input[0],"the committed output remains owned by the collection");
    assert_eq!(rows["items"][1],input[1],"unvisited input is retained exactly");
    assert!(partial["profiling"]["phaseNanos"]["execution"].as_u64().is_some());
    assert!(partial["checkpoint"]["state"].get("profiling").is_none());
    let transferred:Value=serde_json::from_slice(&serde_json::to_vec(&partial["checkpoint"]).unwrap()).unwrap();
    let resumed=continuation::resume(&transferred,&json!({"steps":1000,"memoryBytes":8<<20,"profile":true}),&cancel).unwrap();
    let direct=continuation::run(&source,&input,&json!({"steps":1000,"memoryBytes":8<<20}),&cancel).unwrap();
    assert_eq!(resumed["state"],"completed");assert_eq!(resumed["result"],input);
    assert_eq!(resumed["receipt"]["totalSteps"],direct["receipt"]["totalSteps"]);
    assert_eq!(resumed["receipt"]["totalNativeWork"],direct["receipt"]["totalNativeWork"]);
    assert!(resumed["profiling"]["phaseNanos"]["checkpointVerification"].as_u64().is_some());
}
#[test]
fn actual_primitive_work_failure_requests_only_work_and_interruption_requests_neither(){
    let source=p(json!({"op":"integer","operator":"mul","args":[c(json!(70001)),c(json!(100003))]}));
    let cancel=AtomicBool::new(false);
    let result=continuation::run(&source,&Value::Null,&json!({"steps":100,"primitiveWork":1}),&cancel).unwrap();
    assert_eq!(result["blocker"]["kind"],"primitive-grant");
    assert!(result["blocker"]["requestedPrimitiveWork"].as_u64().unwrap()>1);
    assert!(result["blocker"].get("minimumMemoryBytes").is_none());
    assert!(result["blocker"].get("requestedMemoryBytes").is_none());
    let interrupted=continuation::resume(&result["checkpoint"],&json!({"steps":100,"primitiveWork":100000}),&AtomicBool::new(true)).unwrap();
    assert_eq!(interrupted["blocker"]["kind"],"interrupted");
    assert!(interrupted["blocker"].get("requestedPrimitiveWork").is_none());
    assert!(interrupted["blocker"].get("minimumMemoryBytes").is_none());
    let finished=continuation::resume(&result["checkpoint"],&json!({"steps":100,"primitiveWork":100000}),&cancel).unwrap();
    assert_eq!(finished["result"],json!(7_000_310_003_i64));
}
