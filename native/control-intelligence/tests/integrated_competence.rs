//! Connected bootstrap acquisition -> independently observed validation ->
//! executable source evolution -> durable native invocation. The hidden
//! functions live in this test host and are never given to the constructor.
//! This measures bounded polynomial competence, not general intelligence.
use control_intelligence::dispatch;
use serde_json::{json,Value};

fn hidden_function(x:i64,y:i64,seed:i64)->i64{
    let a=seed*2+1;
    let b=7-seed*3;
    let c=seed*5+2;
    let d=seed*seed-9;
    let e=11-seed*7;
    let f=seed*13-4;
    a*x*x+b*x*y+c*y*y+d*x+e*y+f
}

#[test]
fn unknown_multivariate_program_is_constructed_validated_evolved_and_reused(){
    for seed in [2,5,8]{
        let mut observations=Vec::new();
        for x in [-3,-1,2,4]{for y in [-4,0,3]{
            observations.push(json!({"inputs":{"x":x,"y":y},"output":hidden_function(x,y,seed)}));
        }}
        let constructed=dispatch(json!({"operation":"reasoning.synthesize","variables":["x","y"],
            "examples":observations,"max_degree":2,"memory_bytes":4_194_304})).unwrap();
        assert_eq!(constructed["status"],"candidate_constructed");
        assert_eq!(constructed["verification"]["observations_reproduced"],true);
        assert_eq!(constructed["verification"]["unseen_generalization_established"],false);
        assert_eq!(constructed["evolution_compatible"],true);
        let host=tempfile::tempdir().unwrap();
        let candidate_path=host.path().join("constructed.asterion");
        asterion_store::compiler::compile(constructed["source"].as_str().unwrap(),&candidate_path,&[]).unwrap();
        let package=asterion_store::Package::open(candidate_path).unwrap();
        let native=asterion_store::executor::Environment::new(&package,&[]).unwrap();
        let withheld=[(-17,11),(13,-9),(6,19),(19,7),(-11,-13)];
        for (x,y) in withheld{
            let actual=native.run("ControlSynth/predict",&json!({"x":x,"y":y}),0).unwrap();
            assert_eq!(actual["result"],hidden_function(x,y,seed));
        }
        let workspace=host.path().join("skill");
        let evolved=dispatch(json!({"operation":"evolution.optimize","workspace":workspace,"expectedCurrent":"",
            "expression":constructed["expression"],"domain":{"x":[-20,20],"y":[-20,20]},"challengeCount":19})).unwrap();
        assert_eq!(evolved["improved"],true);
        assert!(evolved["savedRuntimeSteps"].as_u64().unwrap()>0);
        assert_eq!(evolved["independentChecks"]["exactPolynomialEquivalence"],true);
        assert_eq!(evolved["generalIntelligenceQualified"],false);
        for (x,y) in withheld{
            let result=dispatch(json!({"operation":"evolution.invoke","workspace":workspace,"inputs":{"x":x,"y":y}})).unwrap();
            assert_eq!(result["receipt"]["result"],hidden_function(x,y,seed));
        }
        let reopened=dispatch(json!({"operation":"evolution.inspect","workspace":workspace})).unwrap();
        assert_eq!(reopened["current"],evolved["current"]);
        assert_eq!(reopened["record"]["evidence"]["kind"],"exact-equivalence-safe-domain-and-actual-native-execution");
        let report_path=workspace.join("experiments").join(format!("{}.json",evolved["experiment"].as_str().unwrap()));
        let report:Value=serde_json::from_slice(&std::fs::read(report_path).unwrap()).unwrap();
        let inputs=report["independentInputs"].as_array().unwrap();
        assert!(inputs.len()>=3 && inputs.len()<=22);
        let unique=inputs.iter().map(Value::to_string).collect::<std::collections::BTreeSet<_>>();
        assert_eq!(unique.len(),inputs.len());
        assert_eq!(report["improved"],true);
    }
}

#[test]
fn incomplete_observations_do_not_claim_unknown_target_correctness(){
    let constructed=dispatch(json!({"operation":"reasoning.synthesize","variables":["x"],
        "examples":[{"inputs":{"x":0},"output":0},{"inputs":{"x":1},"output":1}],"max_degree":2,
        "predict":[{"x":3}]})).unwrap();
    assert_eq!(constructed["verification"]["unseen_generalization_established"],false);
    assert_eq!(constructed["predictions"][0]["result"],3);
    assert_ne!(constructed["predictions"][0]["result"],9);
}

#[test]
fn unfamiliar_integer_valued_rational_source_is_constructed_evolved_and_retained(){
    for seed in [2,4]{
        let hidden=|x:i64,y:i64|(2*seed+1)*x*(x-1)/2+(seed+2)*y+7;
        let mut observations=Vec::new();
        for x in [-5,-2,0,1,3]{for y in [-3,2,5]{
            observations.push(json!({"inputs":{"x":x,"y":y},"output":hidden(x,y)}));
        }}
        let constructed=dispatch(json!({"operation":"reasoning.synthesize","variables":["x","y"],
            "examples":observations,"max_degree":2,"memory_bytes":4_194_304})).unwrap();
        assert_eq!(constructed["status"],"candidate_constructed");
        assert_eq!(constructed["expression"]["op"],"quot");
        assert_eq!(constructed["expression"]["args"][1]["value"],2);
        assert_eq!(constructed["evolution_compatible"],true);
        let root=tempfile::tempdir().unwrap();
        let path=root.path().join("constructed.asterion");
        asterion_store::compiler::compile(constructed["source"].as_str().unwrap(),&path,&[]).unwrap();
        let package=asterion_store::Package::open(path).unwrap();
        let executor=asterion_store::executor::Environment::new(&package,&[]).unwrap();
        let withheld=[(-17,11),(13,-9),(-1,-1),(0,7),(1,-7),(19,7)];
        for (x,y) in withheld{
            assert_eq!(executor.run("ControlSynth/predict",&json!({"x":x,"y":y}),0).unwrap()["result"],hidden(x,y));
        }
        let workspace=root.path().join("rational-skill");
        let evolved=dispatch(json!({"operation":"evolution.optimize","workspace":workspace,"expectedCurrent":"",
            "expression":constructed["expression"],"domain":{"x":[-20,20],"y":[-20,20]},"challengeCount":13})).unwrap();
        assert_eq!(evolved["improved"],true);
        assert_eq!(evolved["independentChecks"]["exactProgramEquivalence"],true);
        assert_eq!(evolved["independentChecks"]["quotientDivisorPreserved"],true);
        for (x,y) in withheld{
            let actual=dispatch(json!({"operation":"evolution.invoke","workspace":workspace,"inputs":{"x":x,"y":y}})).unwrap();
            assert_eq!(actual["receipt"]["result"],hidden(x,y));
        }
        let inspected=dispatch(json!({"operation":"evolution.inspect","workspace":workspace})).unwrap();
        assert_eq!(inspected["current"],evolved["current"]);
        assert!(inspected["record"]["source"].as_str().unwrap().contains("quot("));
    }
}
