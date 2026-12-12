//! Independent differential challenges against the original WP09 evaluator.
//! These are externally authored runtime tests, not acquired competencies.
use asterion_store::{native_program, operative::{Budget, Limits}};
use control_intelligence::cognition::continuation;
use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;

fn c(value:Value)->Value{json!({"op":"const","value":value})}
fn input(path:&str)->Value{json!({"op":"input","path":path})}
fn program(body:Value)->Value{json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":body,"functions":{}})}
fn original(p:&Value,i:&Value)->Result<Value,String>{
    let cancel=AtomicBool::new(false);
    let mut budget=Budget::new(Limits{work:100_000_000,memory_bytes:128<<20,output_bytes:128<<20,depth:1024,..Default::default()},&cancel);
    let mut deny=|_:u32,_:&Value,_:u64,_:u64|->asterion_store::Result<(Value,u64)>{Err("E_PERMISSION: isolated fidelity evaluator".into())};
    native_program::execute(p,i,&mut budget,&mut deny).map_err(|e|e.to_string())
}
fn resumed(p:&Value,i:&Value,steps:u64)->Result<(Value,Value,u64),String>{
    let cancel=AtomicBool::new(false);let mut checkpoint=continuation::start(p,i)?;let mut total=0;let mut grants=0;
    loop{
        let r=continuation::resume(&checkpoint,&json!({"steps":steps,"memoryBytes":256<<20,"primitiveWork":100_000_000}),&cancel)?;
        grants+=1;
        match r["state"].as_str(){
            Some("completed")=>return Ok((r["result"].clone(),r["receipt"].clone(),grants)),
            Some("blocked")=>return Err(r["blocker"]["detail"].as_str().unwrap_or("blocked program").into()),
            Some("suspended")=>{
                let next=r["receipt"]["totalSteps"].as_u64().unwrap();
                if next<=total{return Err(format!("no progress with adequate physical grant: {}",r["blocker"]));}
                total=next;
                // Force the durable transfer boundary, including restoration
                // into a fresh value rather than keeping borrowed state.
                checkpoint=serde_json::from_slice(&serde_json::to_vec(&r["checkpoint"]).unwrap()).unwrap();
            },
            _=>return Err("invalid continuation outcome".into()),
        }
    }
}
fn parity(body:Value,i:Value){
    let p=program(body);let expected=original(&p,&i).unwrap();
    // The unused pure function selects the shared explicit-frame public path.
    // Compare that path with the function-free original evaluator before also
    // exercising durable grant boundaries. No expected output is substituted.
    let mut function_profile=p.clone();
    function_profile["functions"]["unusedParitySentinel"]=json!({"parameters":[],"body":c(Value::Null)});
    assert_eq!(original(&function_profile,&i).unwrap(),expected,"public frame profile source={p}");
    for grant in [1,11,4096]{let(actual,_,_)=resumed(&p,&i,grant).unwrap();assert_eq!(actual,expected,"source={p}, grant={grant}");}
}

#[test]
fn sort_and_unique_preserve_outer_index_and_fixed_item_binding(){
    for op in ["sort","unique"]{
        parity(json!({"op":"let","bindings":[{"name":"index","value":c(json!(-1))}],"body":{
            "op":op,"order":"numeric","itemName":"ignored-by-wp09","indexName":"also-ignored",
            "value":input(""),"key":{"op":"integer","operator":"mul","args":[{"op":"var","name":"item"},{"op":"var","name":"index"}]}}}),json!([8,1,8,3,-4]));
    }
}

#[test]
fn rational_affine_and_wrapped_phase_use_real_native_operands(){
    parity(json!({"op":"rational","value":input("/q"),"scale":input("/scale"),"offset":input("/offset")}),
        json!({"q":{"numerator":-17,"denominator":9},"scale":{"numerator":3,"denominator":4},"offset":{"numerator":5,"denominator":6}}));
    parity(json!({"op":"rational","value":input("/q"),"phasePeriod":input("/period"),"float":true}),
        json!({"q":{"numerator":-10000000000001_i64,"denominator":7},"period":{"numerator":13,"denominator":11}}));
}

#[test]
fn identity_and_linear_solve_have_exact_operand_field_semantics(){
    parity(json!({"op":"identity","namespace":input("/namespace"),"seed":input("/seed"),"stream":"continuation-independent-check"}),
        json!({"namespace":"00112233-4455-4677-8899-aabbccddeeff","seed":{"name":"élève","parts":[1,3,7]}}));
    parity(json!({"op":"linear.solve","matrix":input("/matrix"),"right":input("/right"),"pivotTolerance":1e-14}),
        json!({"matrix":[[0,2,1],[1,-1,0],[3,1,4]],"right":[7,1,18]}));
}

#[test]
fn byte_primitives_preserve_all_operand_spellings_and_kind(){
    for op in ["bytes.length","bytes.sha256"]{for field in ["bytes","value"]{
        let mut body=json!({"op":op});body[field]=input("/page");
        parity(body,json!({"page":{"nativeBytes":[0,1,127,128,255,10]}}));
    }}
    parity(json!({"op":"chunk.digest","bytes":input("/page"),"kind":input("/kind")}),json!({"page":[0,255,17,31],"kind":7}));
    parity(json!({"op":"bytes.concat","parts":input("")}),json!([{"nativeBytes":[0,17]},[],[255,10]]));
    parity(json!({"op":"bytes.concat","args":[input("/first"),input("/second")]}),json!({"first":[0,17],"second":{"nativeBytes":[255,10]}}));
}

#[test]
fn lazy_paths_do_not_run_unchosen_failures_and_computed_defaults_keep_scope(){
    let failure=json!({"op":"integer","operator":"div","args":[c(json!(1)),c(json!(0))]});
    parity(json!({"op":"if","condition":c(json!(true)),"then":c(json!(91)),"else":failure}),Value::Null);
    parity(json!({"op":"or","items":[c(json!(true)),failure]}),Value::Null);
    parity(json!({"op":"and","items":[c(json!(false)),failure]}),Value::Null);
    parity(json!({"op":"get","value":input(""),"path":"/present","default":failure}),json!({"present":23}));
    parity(json!({"op":"let","bindings":[{"name":"fallback","value":c(json!({"from":"lexical-scope"}))}],"body":{
        "op":"get","value":input("/object"),"path":input("/pointer"),"default":{"op":"var","name":"fallback"}}}),json!({"object":{},"pointer":"/unknown"}));
}

#[test]
fn malformed_selected_branch_is_a_program_failure_and_remains_resumable(){
    let cancel=AtomicBool::new(false);
    let p=program(json!({"op":"if","condition":c(json!(false)),"then":c(json!(8))}));
    assert!(original(&p,&Value::Null).is_err());
    let mut checkpoint=continuation::start(&p,&Value::Null).unwrap();
    loop{
        let result=continuation::resume(&checkpoint,&json!({"steps":1,"memoryBytes":8<<20}),&cancel)
            .expect("a malformed selected expression must be reported as a program blocker, not create an invalid checkpoint");
        assert_ne!(result["state"],"completed");
        checkpoint=result["checkpoint"].clone();
        if result["state"]=="blocked"{
            let again=continuation::resume(&checkpoint,&json!({"steps":1,"memoryBytes":8<<20}),&cancel).unwrap();
            assert_eq!(again["state"],"blocked");break;
        }
    }
    // Missing syntax in an unchosen branch stays unobserved, exactly as WP09.
    parity(json!({"op":"if","condition":c(json!(true)),"then":c(json!(8))}),Value::Null);
}

#[test]
fn invalid_empty_group_and_missing_fold_child_preserve_source_errors_without_leaks(){
    let cancel=AtomicBool::new(false);
    for body in [json!({"op":"group","value":c(json!([])),"itemName":"same","indexName":"same","key":c(json!(1))}),
        json!({"op":"fold","value":c(json!([3,5])),"body":c(json!(1))})]{
        let p=program(body);assert!(original(&p,&Value::Null).is_err());
        let first=continuation::resume(&continuation::start(&p,&Value::Null).unwrap(),&json!({"steps":100,"memoryBytes":8<<20}),&cancel).unwrap();
        assert_eq!(first["state"],"blocked");
        let again=continuation::resume(&first["checkpoint"],&json!({"steps":100,"memoryBytes":8<<20}),&cancel).unwrap();
        assert_eq!(again["state"],"blocked");
        assert_eq!(again["checkpoint"]["state"]["collections"],first["checkpoint"]["state"]["collections"]);
        assert_eq!(again["checkpoint"]["state"]["nextCollection"],first["checkpoint"]["state"]["nextCollection"]);
    }
}

#[test]
fn growing_memory_and_interruption_keep_exact_partial_collection_and_primitive(){
    let p=program(json!({"op":"range","start":c(json!(0)),"end":c(json!(1024))}));
    let cancel=AtomicBool::new(false);
    let first=continuation::resume(&continuation::start(&p,&Value::Null).unwrap(),&json!({"steps":10000,"memoryBytes":65536}),&cancel).unwrap();
    assert_eq!(first["state"],"suspended");assert_eq!(first["blocker"]["kind"],"memory");
    assert!(first["receipt"]["totalSteps"].as_u64().unwrap()>10);
    let interrupted=continuation::resume(&first["checkpoint"],&json!({"steps":10000,"memoryBytes":8<<20}),&AtomicBool::new(true)).unwrap();
    assert_eq!(interrupted["state"],"suspended");assert_eq!(interrupted["blocker"]["kind"],"interrupted");
    assert_eq!(interrupted["receipt"]["totalSteps"],first["receipt"]["totalSteps"]);
    for (id,prior) in first["checkpoint"]["state"]["collections"].as_object().unwrap(){
        let current=&interrupted["checkpoint"]["state"]["collections"][id];
        assert_eq!(current["items"],prior["items"]);assert_eq!(current["output"],prior["output"]);
    }
    let finished=continuation::resume(&interrupted["checkpoint"],&json!({"steps":10000,"memoryBytes":8<<20}),&cancel).unwrap();
    assert_eq!(finished["state"],"completed");
    let (expected,receipt,_)=resumed(&p,&Value::Null,10000).unwrap();
    assert_eq!(finished["result"],expected);assert_eq!(finished["receipt"]["totalSteps"],receipt["totalSteps"]);

    let p=program(json!({"op":"integer","operator":"mul","args":[c(json!(70001)),c(json!(100003))]}));
    let paused=continuation::resume(&continuation::start(&p,&Value::Null).unwrap(),&json!({"steps":100,"primitiveWork":1}),&cancel).unwrap();
    assert_eq!(paused["state"],"suspended");assert_eq!(paused["blocker"]["kind"],"primitive-grant");
    let completed=continuation::resume(&paused["checkpoint"],&json!({"steps":100,"primitiveWork":100000}),&cancel).unwrap();
    let (expected,receipt,_)=resumed(&p,&Value::Null,100).unwrap();
    assert_eq!(completed["state"],"completed");assert_eq!(completed["result"],expected);
    assert_eq!(completed["receipt"]["totalSteps"],receipt["totalSteps"]);
    assert_eq!(completed["receipt"]["totalNativeWork"],receipt["totalNativeWork"]);
}

#[test]
fn pure_program_return_trace_keeps_existing_result_contract(){
    let mut p=program(json!({"op":"map","value":input(""),"body":{"op":"var","name":"item"}}));p["returnTrace"]=json!(true);
    let input=json!([{"a":1},null,8]);let expected=original(&p,&input).unwrap();
    let (actual,_,_)=resumed(&p,&input,1).unwrap();assert_eq!(actual,expected);assert_eq!(actual["rewrites"],json!([]));
}

#[test]
fn actual_json_null_is_preserved_in_pending_and_completed_checkpoint_slots(){
    parity(json!({"op":"record","fields":{"nil":c(Value::Null),"items":{"op":"array","items":[c(Value::Null),c(json!(4))]}}}),Value::Null);
    let p=program(c(Value::Null));
    let first=continuation::resume(&continuation::start(&p,&Value::Null).unwrap(),&json!({"steps":1}),&AtomicBool::new(false)).unwrap();
    assert_eq!(first["state"],"completed");assert!(first.get("result").unwrap().is_null());
    let next=continuation::resume(&first["checkpoint"],&json!({"steps":1}),&AtomicBool::new(false)).unwrap();
    assert_eq!(next["state"],"completed");assert!(next.get("result").unwrap().is_null());
    assert_eq!(next["receipt"]["totalSteps"],first["receipt"]["totalSteps"]);
}

#[test]
fn wide_record_pipeline_preserves_work_across_many_durable_grants(){
    let p=program(json!({"op":"fold","accumulatorName":"total","itemName":"row","indexName":"ordinal","initial":c(json!(0)),
        "value":{"op":"filter","itemName":"row","indexName":"ordinal","value":{
            "op":"map","itemName":"x","indexName":"ordinal","value":input(""),"body":{"op":"record","fields":{
                "score":{"op":"integer","operator":"mul","args":[{"op":"var","name":"x"},c(json!(3))]},
                "selected":{"op":"compare","operator":"eq","args":[{"op":"integer","operator":"rem","args":[{"op":"var","name":"x"},c(json!(5))]},c(json!(0))]}}}},
            "body":{"op":"get","value":{"op":"var","name":"row"},"path":"/selected"}},
        "body":{"op":"integer","operator":"add","args":[{"op":"var","name":"total"},{"op":"get","value":{"op":"var","name":"row"},"path":"/score"}]}}));
    let input=json!((0..1024).map(|i|(i*7919)%10007-5000).collect::<Vec<i64>>());
    let expected=original(&p,&input).unwrap();
    let (one,one_receipt,_)=resumed(&p,&input,1_000_000).unwrap();
    let (many,many_receipt,grants)=resumed(&p,&input,257).unwrap();
    assert_eq!(one,expected);assert_eq!(many,expected);assert!(grants>40);
    assert_eq!(one_receipt["totalSteps"],many_receipt["totalSteps"]);
    assert_eq!(one_receipt["totalNativeWork"],many_receipt["totalNativeWork"]);
    assert!(many_receipt["lifetimeAllowance"].is_null());
    eprintln!("CONTINUATION_FIDELITY {}",json!({"inputRecords":1024,"renewedGrants":grants,"steps":many_receipt["totalSteps"],
        "nativeWork":many_receipt["totalNativeWork"],"sameResultAsOriginalWP09":true,"sameWorkAsSingleGrant":true}));
}
