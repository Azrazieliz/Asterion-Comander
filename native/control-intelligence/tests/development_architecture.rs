//! Developmental, independently authored boundary cases. These exercise the
//! actual dispatch/VM paths; they are not sealed competence qualification.
use control_intelligence::{dispatch, dispatch_host};
use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;

fn p(body:Value)->Value{json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":{},"body":body})}
fn c(v:Value)->Value{json!({"op":"const","value":v})}
fn i(path:&str)->Value{json!({"op":"input","path":path})}
fn integer(op:&str,a:Value,b:Value)->Value{json!({"op":"integer","operator":op,"args":[a,b]})}
fn prepare(id:&str,program:Value,contract:Value)->Value{
    dispatch(json!({"operation":"cognition.development.mechanism.prepare","id":id,"program":program,
        "contract":contract,"sourceRoots":[format!("development-source:{id}")],"dependencies":[]})).unwrap()["mechanism"].clone()
}
fn x_contract()->Value{json!({"inputTypes":{"/x":"integer"},"outputType":"integer"})}
fn transform(base:&Value,component:Option<&Value>,kind:&str)->Value{
    let mut q=json!({"operation":"cognition.development.architecture.transform","baseline":base,
        "transformation":{"kind":kind}});
    if let Some(component)=component{q["component"]=component.clone();}
    dispatch(q).unwrap()
}
fn run(mechanism:&Value,input:Value)->Value{
    let grant=json!({"steps":2048,"primitiveWork":1000000,"memoryBytes":134217728});
    let mut q=json!({"operation":"cognition.development.mechanism.execute","mechanism":mechanism,"input":input,"grant":grant});
    for _ in 0..100{
        let r=dispatch_host(q).unwrap();
        if r["complete"]==true{assert_eq!(r["state"],"completed","{r}");return r;}
        assert_eq!(r["state"],"suspended","{r}");
        assert_eq!(r["blocker"]["kind"],"renewable-step-grant","{r}");
        q=json!({"operation":"cognition.development.mechanism.resume","checkpoint":r["checkpoint"],"grant":grant});
    }
    panic!("finite host regression watchdog; not a native reasoning ceiling")
}
fn fit(id:&str,input:Value,output:Value)->Value{
    json!({"id":id,"sourceRoot":format!("projection-fit:{id}"),"input":input,"output":output,"partition":"fit"})
}
fn collisions()->Value{json!([
    fit("warm-a",json!({"x":2,"sign":1,"constant":8}),json!(3)),
    fit("cold-a",json!({"x":2,"sign":-1,"constant":8}),json!(-3)),
    fit("warm-b",json!({"x":5,"sign":1,"constant":8}),json!(6)),
    fit("cold-b",json!({"x":5,"sign":-1,"constant":8}),json!(-6))
])}

#[test]
fn dormant_growth_preserves_values_and_does_not_execute_added_component(){
    let base=prepare("square",p(integer("mul",i("/x"),i("/x"))),x_contract());
    let component=prepare("shift",p(integer("add",i("/x"),c(json!(10)))),x_contract());
    let added=transform(&base,Some(&component),"dormant-branch");
    assert_eq!(added["preservation"]["kind"],"exact-value-semantics");
    assert_eq!(added["preservation"]["resourceFailureEquivalence"],false);
    assert_ne!(base["programDigest"],added["mechanism"]["programDigest"]);
    for x in [-9,0,7]{
        let actual=run(&added["mechanism"],json!({"x":x}));
        assert_eq!(actual["result"],x*x);
        let dep=actual["execution"]["dependencies"].as_array().unwrap().iter()
            .find(|d|d["dependency"]["revision"]==component["revision"]).unwrap();
        assert_eq!(dep["reached"],false,"{actual}");
        assert_eq!(dep["necessity"],"unmeasured");
    }
    assert_eq!(added["activationAuthorized"],false);
    assert_eq!(added["rollback"]["activationPerformed"],false);
}

#[test]
fn conditional_specialization_changes_real_output_without_forging_preservation(){
    let base=prepare("square",p(integer("mul",i("/x"),i("/x"))),x_contract());
    let component=prepare("signed-shift",p(integer("add",i("/x"),c(json!(10)))),x_contract());
    let guard=prepare("negative",p(json!({"op":"compare","operator":"lt","args":[i("/x"),c(json!(0))]})),
        json!({"inputTypes":{"/x":"integer"},"outputType":"boolean"}));
    let result=dispatch(json!({"operation":"cognition.development.architecture.transform","baseline":base,
        "component":component,"guard":guard,"transformation":{"kind":"conditional-route"}})).unwrap();
    assert_eq!(result["preservation"]["kind"],"unverified");
    assert_eq!(run(&result["mechanism"],json!({"x":-3}))["result"],7);
    assert_eq!(run(&result["mechanism"],json!({"x":6}))["result"],36);
    assert_eq!(run(&base,json!({"x":-3}))["result"],9);
}

#[test]
fn heterogeneous_composition_renames_colliding_functions_and_passes_actual_intermediates(){
    let mut first=p(json!({"op":"call","name":"shared","args":[]}));
    first["functions"]=json!({"shared":{"parameters":[],"body":{"op":"text.byte-length","value":i("")}}});
    let count=prepare("utf8-byte-count",first,json!({"inputTypes":{"":"string"},"outputType":"integer"}));
    let mut second=p(json!({"op":"call","name":"shared","args":[]}));
    second["functions"]=json!({"shared":{"parameters":[],"body":{"op":"range","start":c(json!(0)),"end":i("")}}});
    let range=prepare("ordinal-range",second,json!({"inputTypes":{"":"integer"},"outputType":"array"}));
    let expanded=transform(&count,Some(&range),"compose");
    let measured=run(&expanded["mechanism"],json!("abcd"));
    assert_eq!(measured["result"],json!([0,1,2,3]));
    assert!(measured["execution"]["dependencies"].as_array().unwrap().iter().all(|d|d["reached"]==true));
    let sum=prepare("sum-sequence",p(json!({"op":"fold","value":i(""),"initial":c(json!(0)),
        "body":integer("add",json!({"op":"var","name":"acc"}),json!({"op":"var","name":"item"}))})),
        json!({"inputTypes":{"":"array"},"outputType":"integer"}));
    // The second transformation inherits bound dependencies from the first;
    // their old local names cannot accidentally resolve to unrelated functions.
    let cumulative=transform(&expanded["mechanism"],Some(&sum),"compose");
    assert_eq!(run(&cumulative["mechanism"],json!("abcdef"))["result"],15);
    assert_eq!(run(&cumulative["mechanism"],json!(""))["result"],0);
    let roots=cumulative["mechanism"]["sourceRoots"].as_array().unwrap();
    assert!(roots.contains(&json!("development-source:utf8-byte-count")));
    assert!(roots.contains(&json!("development-source:ordinal-range")));
    assert!(roots.contains(&json!("development-source:sum-sequence")));
    assert_eq!(cumulative["independentQualification"],false);
}

#[test]
fn recursive_input_context_and_literal_ast_data_survive_composition(){
    let producer=prepare("increment",p(integer("add",i(""),c(json!(1)))),json!({"inputTypes":{"":"integer"},"outputType":"integer"}));
    let mut consumer=p(json!({"op":"call","name":"sum","args":[i("")]}));
    consumer["functions"]=json!({"sum":{"parameters":["n"],"body":{"op":"if",
        "condition":{"op":"compare","operator":"eq","args":[{"op":"var","name":"n"},c(json!(0))]},
        "then":c(json!(0)),"else":integer("add",json!({"op":"var","name":"n"}),
            json!({"op":"call","name":"sum","args":[integer("sub",json!({"op":"var","name":"n"}),c(json!(1)))]}))}},
        "literal-data":{"parameters":[],"body":c(json!({"op":"input","path":"/not-a-read"}))}});
    let consumer=prepare("recursive-sum",consumer,json!({"inputTypes":{"":"integer"},"outputType":"integer"}));
    let result=transform(&producer,Some(&consumer),"compose");
    assert_eq!(run(&result["mechanism"],json!(4))["result"],15);
    assert!(result["mechanism"]["program"]["functions"].as_object().unwrap().values().any(|f|f["body"]["value"]==json!({"op":"input","path":"/not-a-read"})));
}

#[test]
fn observable_trace_wrappers_survive_growth_and_composition_exactly_once(){
    let mut source=p(json!({"op":"record","fields":{"amount":i("/x")}}));source["returnTrace"]=json!(true);
    let contract=json!({"inputTypes":{"/x":"integer"},"outputType":"object"});
    let baseline=prepare("traced-record",source,contract.clone());
    let mut alternate=p(json!({"op":"record","fields":{"amount":integer("add",i("/x"),c(json!(1)))}}));alternate["returnTrace"]=json!(true);
    let component=prepare("traced-successor",alternate,contract);
    let dormant=transform(&baseline,Some(&component),"dormant-branch");
    assert_eq!(run(&dormant["mechanism"],json!({"x":4}))["result"],json!({"result":{"amount":4},"rewrites":[]}));
    let consumer=prepare("read-traced-amount",p(json!({"op":"get","value":i(""),"path":"/result/amount"})),
        json!({"inputTypes":{"":"object"},"outputType":"integer"}));
    let composed=transform(&baseline,Some(&consumer),"compose");
    assert_eq!(run(&composed["mechanism"],json!({"x":13}))["result"],13);
    let guard=prepare("traced-route",p(c(json!(true))),json!({"inputTypes":{"/x":"integer"},"outputType":"boolean"}));
    let routed=dispatch(json!({"operation":"cognition.development.architecture.transform","baseline":baseline,
        "component":component,"guard":guard,"transformation":{"kind":"conditional-route"}})).unwrap();
    assert_eq!(run(&routed["mechanism"],json!({"x":4}))["result"],json!({"result":{"amount":5},"rewrites":[]}));
}

#[test]
fn shared_eager_subcomputation_preserves_output_and_uses_fresh_binding(){
    let term=integer("mul",i("/x"),i("/x"));let mut original=p(integer("add",term.clone(),term));
    original["functions"]=json!({"__control_shared_value":{"parameters":[],"body":c(json!(1))}});
    let base=prepare("double-square",original,x_contract());
    let result=transform(&base,None,"share-eager");
    assert_ne!(result["mechanism"]["program"]["body"]["bindings"][0]["name"],"__control_shared_value");
    assert_eq!(result["details"]["avoidedRepeatedEvaluations"],1);
    for x in [-17,0,12]{assert_eq!(run(&result["mechanism"],json!({"x":x}))["result"],2*x*x);}
    let inspection=dispatch(json!({"operation":"cognition.development.architecture.inspect","mechanism":base})).unwrap();
    assert!(!inspection["repeatedComputations"].as_array().unwrap().is_empty());
    assert!(inspection["executionEvidence"].as_str().unwrap().contains("not observed"));
}

#[test]
fn incompatible_meanings_stale_revisions_effects_and_unknown_sharing_are_rejected(){
    let base=prepare("meters",p(i("/x")),json!({"inputTypes":{"/x":"integer"},"outputType":"integer","semantics":{"output":{"unit":"m"}}}));
    let wrong=prepare("seconds-consumer",p(i("")),json!({"inputTypes":{"":"integer"},"outputType":"integer","semantics":{"input":{"unit":"s"}}}));
    let err=dispatch(json!({"operation":"cognition.development.architecture.transform","baseline":base,"component":wrong,"transformation":{"kind":"compose"}})).unwrap_err();
    assert!(err.contains("meaning"),"{err}");
    assert!(dispatch(json!({"operation":"cognition.development.architecture.transform","baseline":base,"baselineRevision":"stale",
        "transformation":{"kind":"share-eager"}})).unwrap_err().contains("baseline changed"));
    assert!(dispatch(json!({"operation":"cognition.development.mechanism.prepare","id":"effect","program":p(json!({"op":"native.query","request":i("")})),
        "contract":{"inputTypes":{"":"object"},"outputType":"any"},"sourceRoots":["source:effect"]})).unwrap_err().contains("E_EFFECT"));
    // Rewrite is an existing WP09 primitive, but rules can contain executable
    // AST in runtime data. Evolvable mechanism closure does not yet admit it.
    assert!(dispatch(json!({"operation":"cognition.development.mechanism.prepare","id":"dynamic-rules","program":p(json!({"op":"rewrite",
        "value":i(""),"rules":c(json!([])),"maxPasses":1})),"contract":{"inputTypes":{"":"object"},"outputType":"any"},
        "sourceRoots":["source:rewrite"]})).unwrap_err().contains("rewrite"));
    let with_call=prepare("call-in-root",{
        let call=json!({"op":"call","name":"x","args":[]});let mut p=p(integer("add",call.clone(),call));
        p["functions"]=json!({"x":{"parameters":[],"body":i("/x")}});p},x_contract());
    assert!(dispatch(json!({"operation":"cognition.development.architecture.transform","baseline":with_call,
        "transformation":{"kind":"share-eager"}})).unwrap_err().contains("deterministic"));
}

#[test]
fn representation_investigation_discovers_measured_distinction_and_executes_projection(){
    let result=dispatch(json!({"operation":"cognition.development.representation.deficiency","observations":collisions(),
        "currentPaths":["/x"],"candidatePaths":["/sign","/constant","/unobserved"]})).unwrap();
    assert_eq!(result["state"],"observed-aliasing");assert_eq!(result["conflicts"].as_array().unwrap().len(),2);
    assert_eq!(result["selectedPaths"],json!(["/sign"]));
    assert_eq!(result["unresolvedConflictIndices"],json!([]));assert_eq!(result["causeEstablished"],false);
    assert_eq!(run(&result["representation"],json!({"x":11,"sign":-1,"constant":8}))["result"],json!({"feature_0000":11,"feature_0001":-1}));
    assert!(!result["representation"]["program"].to_string().contains("leftOutput"));
    // Existing production consumer executes the discovered representation. Its
    // output law is explicitly externally authored developmental source here.
    let x=json!({"op":"get","value":i(""),"path":"/feature_0000"});
    let sign=json!({"op":"get","value":i(""),"path":"/feature_0001"});
    let consumer=prepare("signed-output-consumer",p(integer("mul",integer("add",x,c(json!(1))),sign)),
        json!({"inputTypes":{"":"object"},"outputType":"integer"}));
    let composed=transform(&result["representation"],Some(&consumer),"compose");
    assert_eq!(run(&composed["mechanism"],json!({"x":11,"sign":-1}))["result"],-12);
    assert_eq!(run(&composed["mechanism"],json!({"x":8,"sign":1}))["result"],9);
    assert_eq!(result["predictiveMechanismConstructed"],false);
}

#[test]
fn representation_extension_preserves_exact_old_field_contract_and_lineage(){
    let prior=dispatch(json!({"operation":"cognition.development.representation.deficiency","observations":[fit("prior",json!({"x":2}),json!(3))],
        "currentPaths":["/x"],"candidatePaths":[],"fieldContracts":{"/x":{"unit":"count","role":"magnitude"}}})).unwrap()["representation"].clone();
    let revised=dispatch(json!({"operation":"cognition.development.representation.extend","baseline":prior,"observations":collisions(),
        "candidatePaths":["/sign"],"fieldContracts":{"/sign":{"unit":"one","role":"polarity"}}})).unwrap();
    assert_eq!(revised["migration"]["historicalDataReinterpreted"],false);
    assert_eq!(revised["representation"]["contract"]["semantics"]["fields"][0],prior["contract"]["semantics"]["fields"][0]);
    assert_eq!(run(&revised["representation"],json!({"x":7,"sign":-1}))["result"],json!({"feature_0000":7,"feature_0001":-1}));
    assert!(revised["representation"]["sourceRoots"].as_array().unwrap().contains(&json!("projection-fit:prior")));
    assert!(dispatch(json!({"operation":"cognition.development.representation.extend","baseline":prior,"observations":collisions(),
        "candidatePaths":["/sign"],"fieldContracts":{"/x":{"unit":"seconds"}}})).unwrap_err().contains("reinterpret"));
}

#[test]
fn unmeasured_conflicting_or_withheld_evidence_is_never_certainty(){
    let same=json!([fit("a",json!({"x":1,"sign":1}),json!(2)),fit("b",json!({"x":1,"sign":1}),json!(9))]);
    let result=dispatch(json!({"operation":"cognition.development.representation.deficiency","observations":same,
        "currentPaths":["/x"],"candidatePaths":["/sign"]})).unwrap();
    assert_eq!(result["unresolvedConflictIndices"],json!([0]));assert_eq!(result["causeEstablished"],false);
    let missing=dispatch(json!({"operation":"cognition.development.representation.deficiency",
        "observations":[fit("null",json!({"x":null}),json!(2)),fit("absent",json!({}),json!(9))],
        "currentPaths":["/x"],"candidatePaths":[]})).unwrap();
    assert_eq!(missing["state"],"incomplete-observation");assert_eq!(missing["conflicts"],json!([]));
    let mut exposed=collisions();exposed[0]["partition"]=json!("evaluation");
    assert!(dispatch(json!({"operation":"cognition.development.representation.deficiency","observations":exposed,
        "currentPaths":["/x"],"candidatePaths":["/sign"]})).unwrap_err().contains("protected evaluation"));
}

#[test]
fn structural_resource_and_stop_boundaries_publish_no_partial_candidate(){
    let base=prepare("square",p(integer("mul",i("/x"),i("/x"))),x_contract());
    let component=prepare("shift",p(integer("add",i("/x"),c(json!(1)))),x_contract());
    let q=json!({"operation":"cognition.development.architecture.transform","baseline":base,"component":component,
        "transformation":{"kind":"dormant-branch"},"grant":{"steps":1,"memoryBytes":134217728}});
    assert!(dispatch(q.clone()).unwrap_err().contains("grant exhausted"));
    let mut denied=q.clone();denied["grant"]=json!({"steps":10000,"memoryBytes":1});
    assert!(dispatch(denied).unwrap_err().contains("residency"));
    let mut stopped=q;stopped["grant"]=json!({"steps":10000,"memoryBytes":134217728});
    let err=control_intelligence::cognition::development::architecture::execute(&stopped,&AtomicBool::new(true)).unwrap_err();
    assert!(err.contains("E_CANCELLED"));
}
