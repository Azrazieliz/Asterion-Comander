//! These are source/runtime regression tests of a bounded bootstrap mechanism,
//! not independent frontier intelligence or general self-evolution acceptance.
use control_intelligence::dispatch;
use serde_json::{json,Value};

fn x(name:&str)->Value{json!({"op":"input","name":name})}
fn n(value:i64)->Value{json!({"op":"const","value":value})}
fn add(a:Value,b:Value)->Value{json!({"op":"add","args":[a,b]})}
fn mul(a:Value,b:Value)->Value{json!({"op":"mul","args":[a,b]})}
fn redundant(a:i64,b:i64,c:i64)->Value{
    add(add(mul(n(a),mul(x("x"),x("x"))),mul(n(b),mul(x("x"),x("x")))),add(mul(n(c),x("x")),n(7)))
}
fn optimize(root:&tempfile::TempDir,expression:Value)->Value{
    dispatch(json!({"operation":"evolution.optimize","workspace":root.path(),"expectedCurrent":"",
        "expression":expression,"domain":{"x":[-23,29]},"challengeCount":13})).unwrap()
}

#[test]
fn source_rewrite_is_compiled_proved_executed_retained_and_rollbackable(){
    let root=tempfile::tempdir().unwrap();
    let result=optimize(&root,redundant(3,5,-11));
    assert_eq!(result["improved"],true);
    assert!(result["savedRuntimeSteps"].as_u64().unwrap()>0);
    assert_ne!(result["baseline"],result["current"]);
    assert_eq!(result["generalIntelligenceQualified"],false);
    for input in [-23,-17,-1,0,1,11,29]{
        let response=dispatch(json!({"operation":"evolution.invoke","workspace":root.path(),"inputs":{"x":input}})).unwrap();
        assert_eq!(response["verified"],true);
        assert_eq!(response["receipt"]["result"],8*input*input-11*input+7);
    }
    let state=dispatch(json!({"operation":"evolution.inspect","workspace":root.path()})).unwrap();
    assert_eq!(state["current"],result["current"]);
    assert!(state["record"]["source"].as_str().unwrap().starts_with("asterion 2;"));
    assert!(state["record"]["packageRevision"].as_str().unwrap().len()>40);
    assert!(dispatch(json!({"operation":"evolution.rollback","workspace":root.path(),"expectedCurrent":"0".repeat(64)})).is_err());
    let rollback=dispatch(json!({"operation":"evolution.rollback","workspace":root.path(),"expectedCurrent":result["current"]})).unwrap();
    assert_eq!(rollback["current"],result["baseline"]);
    let original=dispatch(json!({"operation":"evolution.invoke","workspace":root.path(),"inputs":{"x":17}})).unwrap();
    assert_eq!(original["receipt"]["result"],8*17*17-11*17+7);
}

#[test]
fn unfamiliar_coefficients_and_multivariate_structure_generalize(){
    for seed in 1..5i64{
        let root=tempfile::tempdir().unwrap();
        let (a,b,c)=(seed*3-8,seed*7+1,19-seed*11);
        let response=optimize(&root,redundant(a,b,c));
        assert_eq!(response["improved"],true);
        for input in [-19,-3,8,27]{
            let result=dispatch(json!({"operation":"evolution.invoke","workspace":root.path(),"inputs":{"x":input}})).unwrap();
            assert_eq!(result["receipt"]["result"],(a+b)*input*input+c*input+7);
        }
    }
    let root=tempfile::tempdir().unwrap();
    let expression=add(add(mul(mul(x("x"),x("x")),x("y")),mul(x("x"),x("y"))),add(x("y"),mul(n(0),x("x"))));
    let result=dispatch(json!({"operation":"evolution.optimize","workspace":root.path(),"expectedCurrent":"",
        "expression":expression,"domain":{"x":[-8,9],"y":[-11,13]},"challengeCount":17})).unwrap();
    assert_eq!(result["improved"],true);
    for (a,b) in [(-8,13),(-3,-7),(4,9),(9,-11)]{
        let result=dispatch(json!({"operation":"evolution.invoke","workspace":root.path(),"inputs":{"x":a,"y":b}})).unwrap();
        assert_eq!(result["receipt"]["result"],a*a*b+a*b+b);
    }
}

#[test]
fn failed_or_unqualified_candidates_cannot_replace_working_source(){
    let root=tempfile::tempdir().unwrap();
    let result=optimize(&root,redundant(2,7,-4));
    let current=result["current"].clone();
    assert!(dispatch(json!({"operation":"evolution.optimize","workspace":root.path(),"expectedCurrent":current,
        "expression":n(0),"domain":{"x":[-23,29]}})).is_err());
    assert!(dispatch(json!({"operation":"evolution.invoke","workspace":root.path(),"inputs":{"x":30}})).is_err());
    assert!(dispatch(json!({"operation":"evolution.invoke","workspace":root.path(),"inputs":{"x":1,"other":2}})).is_err());
    let checked=dispatch(json!({"operation":"evolution.inspect","workspace":root.path()})).unwrap();
    assert_eq!(checked["current"],current);
    let unsafe_root=tempfile::tempdir().unwrap();
    assert!(dispatch(json!({"operation":"evolution.optimize","workspace":unsafe_root.path(),"expectedCurrent":"",
        "expression":mul(x("x"),x("x")),"domain":{"x":[0,9_007_199_254_740_991i64]}})).is_err());
    let unknown_root=tempfile::tempdir().unwrap();
    assert!(dispatch(json!({"operation":"evolution.optimize","workspace":unknown_root.path(),"expectedCurrent":"",
        "expression":{"op":"shell","command":"touch forbidden"},"domain":{"x":[0,10]}})).is_err());
}

#[test]
fn interrupted_or_corrupt_activation_recovers_previous_functional_revision(){
    let root=tempfile::tempdir().unwrap();
    let result=optimize(&root,redundant(4,6,9));
    std::fs::write(root.path().join("CURRENT"),b"{torn pointer").unwrap();
    let recovered=dispatch(json!({"operation":"evolution.inspect","workspace":root.path()})).unwrap();
    assert_eq!(recovered["recoveredPreviousPointer"],true);
    assert_eq!(recovered["current"],result["baseline"]);
    let result=dispatch(json!({"operation":"evolution.invoke","workspace":root.path(),"inputs":{"x":12}})).unwrap();
    assert_eq!(result["receipt"]["result"],10*12*12+9*12+7);
}

#[test]
fn package_corruption_is_detected_and_never_reported_as_candidate_success(){
    let root=tempfile::tempdir().unwrap();
    let result=optimize(&root,redundant(7,8,9));
    let snapshot=dispatch(json!({"operation":"evolution.inspect","workspace":root.path()})).unwrap();
    let package=snapshot["record"]["packageSha256"].as_str().unwrap();
    std::fs::write(root.path().join("packages").join(format!("{package}.asterion")),b"tampered").unwrap();
    let recovered=dispatch(json!({"operation":"evolution.inspect","workspace":root.path()})).unwrap();
    assert_eq!(recovered["current"],result["baseline"]);
    assert_eq!(recovered["recoveredPreviousPointer"],true);
}

#[test]
fn unchanged_source_does_not_manufacture_improvement_and_cancellation_does_not_promote(){
    let root=tempfile::tempdir().unwrap();
    let result=optimize(&root,add(mul(n(2),x("x")),n(3)));
    assert_eq!(result["improved"],false);
    assert_eq!(result["baseline"],result["current"]);
    let cancelled=std::sync::atomic::AtomicBool::new(true);
    assert!(control_intelligence::evolution::execute_cancel(&json!({"operation":"evolution.optimize","workspace":root.path(),
        "expectedCurrent":result["current"]}),&cancelled).is_err());
    let snapshot=dispatch(json!({"operation":"evolution.inspect","workspace":root.path()})).unwrap();
    assert_eq!(snapshot["current"],result["current"]);
}

#[test]
fn same_request_replays_only_verified_receipt_and_resumes_after_resource_interruption(){
    let expression=redundant(3,8,-7);
    let pilot=tempfile::tempdir().unwrap();
    let mut request=json!({"operation":"evolution.optimize","workspace":pilot.path(),"expectedCurrent":"",
        "expression":expression,"domain":{"x":[0,0]},"challengeCount":1});
    let complete=dispatch(request.clone()).unwrap();
    let repeated=dispatch(request.clone()).unwrap();
    assert_eq!(repeated["replayedReceipt"],true);
    assert_eq!(repeated["current"],complete["current"]);
    let snapshot=dispatch(json!({"operation":"evolution.inspect","workspace":pilot.path()})).unwrap();
    assert_eq!(snapshot["epoch"],2);
    let interrupted=tempfile::tempdir().unwrap();
    request["workspace"]=json!(interrupted.path());
    // A one-point domain makes metered work independent of random sample
    // duplication. Stop one unit before the final promotion authority check.
    request["maximumWork"]=json!(complete["work"].as_u64().unwrap()-1);
    assert!(dispatch(request.clone()).is_err());
    let stopped=dispatch(json!({"operation":"evolution.inspect","workspace":interrupted.path()})).unwrap();
    assert_eq!(stopped["epoch"],1);
    assert_eq!(stopped["checkpoint"]["state"],"candidate-experiment");
    request["maximumWork"]=json!(5_000_000);
    let resumed=dispatch(request).unwrap();
    assert_eq!(resumed["resumedCheckpoint"],true);
    assert_eq!(resumed["improved"],true);
    assert!(resumed["work"].as_u64().unwrap()<complete["work"].as_u64().unwrap());
    let state=dispatch(json!({"operation":"evolution.inspect","workspace":interrupted.path()})).unwrap();
    assert_eq!(state["epoch"],2);

    // Interruption within the final candidate must not turn it into a failed
    // assessment and permanently skip it when the experiment resumes.
    let mid_candidate=tempfile::tempdir().unwrap();
    let mut again=json!({"operation":"evolution.optimize","workspace":mid_candidate.path(),"expectedCurrent":"",
        "expression":redundant(3,8,-7),"domain":{"x":[0,0]},"challengeCount":1,
        "maximumWork":complete["work"].as_u64().unwrap()-3});
    assert!(dispatch(again.clone()).is_err());
    again["maximumWork"]=json!(5_000_000);
    let resumed=dispatch(again).unwrap();
    assert_eq!(resumed["resumedCheckpoint"],true);
    assert_eq!(resumed["candidateAstNodes"],complete["candidateAstNodes"]);
    assert_eq!(resumed["candidateRuntimeSteps"],complete["candidateRuntimeSteps"]);
}

#[test]
fn constant_divisor_source_evolves_with_exact_wp09_signed_quotient_semantics(){
    let root=tempfile::tempdir().unwrap();
    let expression=json!({"op":"quot","args":[redundant(3,5,-11),n(3)]});
    let result=optimize(&root,expression);
    assert_eq!(result["improved"],true);
    assert_eq!(result["independentChecks"]["exactProgramEquivalence"],true);
    assert_eq!(result["independentChecks"]["exactNumeratorPolynomialEquivalence"],true);
    assert_eq!(result["independentChecks"]["quotientDivisorPreserved"],true);
    assert_eq!(result["independentChecks"]["exactPolynomialEquivalence"],false);
    for input in [-23,-17,-1,0,1,2,11,29]{
        let response=dispatch(json!({"operation":"evolution.invoke","workspace":root.path(),"inputs":{"x":input}})).unwrap();
        assert_eq!(response["receipt"]["result"],(8*input*input-11*input+7)/3);
    }
    // Include negative, nonintegral numerator results explicitly: WP09 rounds
    // integer quotient toward zero, never toward negative infinity.
    let signed=tempfile::tempdir().unwrap();
    optimize(&signed,json!({"op":"quot","args":[add(x("x"),n(0)),n(3)]}));
    for (input,expected) in [(-23,-7),(-7,-2),(-2,0),(0,0),(2,0),(7,2),(29,9)]{
        let response=dispatch(json!({"operation":"evolution.invoke","workspace":signed.path(),"inputs":{"x":input}})).unwrap();
        assert_eq!(response["receipt"]["result"],expected);
    }
    for denominator in [n(0),n(-2),x("x")]{
        let invalid=tempfile::tempdir().unwrap();
        assert!(dispatch(json!({"operation":"evolution.optimize","workspace":invalid.path(),"expectedCurrent":"",
            "expression":{"op":"quot","args":[x("x"),denominator]},"domain":{"x":[-10,10]}})).is_err());
    }
    let nested=tempfile::tempdir().unwrap();
    assert!(dispatch(json!({"operation":"evolution.optimize","workspace":nested.path(),"expectedCurrent":"",
        "expression":add(json!({"op":"quot","args":[x("x"),n(2)]}),n(1)),"domain":{"x":[-10,10]}})).is_err());
}

#[test]
fn dense_source_construction_respects_host_memory_admission_before_candidate_allocation(){
    let root=tempfile::tempdir().unwrap();
    let mut request=json!({"operation":"evolution.optimize","workspace":root.path(),"expectedCurrent":"",
        "expression":redundant(3,5,-11),"domain":{"x":[-23,29]},"memory_bytes":16_777_216});
    let failure=dispatch(request.clone()).unwrap_err();
    assert!(failure.starts_with("E_RESOURCE:"));
    let unchanged=dispatch(json!({"operation":"evolution.inspect","workspace":root.path()})).unwrap();
    assert_eq!(unchanged["current"],"");
    request["memory_bytes"]=json!(64u64<<20);
    let completed=dispatch(request).unwrap();
    assert_eq!(completed["improved"],true);
    assert_eq!(completed["memoryAdmission"]["measuredAllocationPeak"],false);
    assert_eq!(completed["memoryAdmission"]["memoryGrant"],64u64<<20);
    assert!(completed["memoryAdmission"]["estimatedBytes"].as_str().unwrap().parse::<u64>().unwrap()<=64u64<<20);
    let oversized=tempfile::tempdir().unwrap();
    assert!(dispatch(json!({"operation":"evolution.optimize","workspace":oversized.path(),"expectedCurrent":"",
        "expression":redundant(3,5,-11),"domain":{"x":[-23,29]},"maximumCandidates":1_000_000_000u64,"memory_bytes":64u64<<20})).is_err());
}

#[test]
fn equivalent_original_source_reuses_exact_successor_without_mutating_lineage(){
    for expression in [redundant(3,5,-11),json!({"op":"quot","args":[redundant(3,5,-11),n(3)]})]{
        let root=tempfile::tempdir().unwrap();
        let completed=optimize(&root,expression.clone());
        let before=dispatch(json!({"operation":"evolution.inspect","workspace":root.path()})).unwrap();
        assert_ne!(before["record"]["expression"],expression);
        let mut request=json!({"operation":"evolution.verify_current","workspace":root.path(),"expectedCurrent":completed["current"],
            "expression":expression,"domain":{"x":[-23,29]},"memory_bytes":64u64<<20});
        let verified=dispatch(request.clone()).unwrap();
        assert_eq!(verified["equivalent"],true);
        assert_eq!(verified["reused"],true);
        assert_eq!(verified["improved"],false);
        assert_eq!(verified["promotionPerformed"],false);
        assert_eq!(verified["sourceRewritten"],false);
        assert_eq!(verified["current"],completed["current"]);
        assert_eq!(verified["packageIntegrityVerified"],true);
        assert_eq!(verified["exactDomainVerified"],true);
        request["expectedCurrent"]=json!("0".repeat(64));
        assert!(dispatch(request.clone()).unwrap_err().starts_with("E_CONFLICT:"));
        request["expectedCurrent"]=completed["current"].clone();
        request["domain"]=json!({"x":[-23,30]});
        assert!(dispatch(request.clone()).unwrap_err().starts_with("E_CONFLICT:"));
        request["domain"]=json!({"x":[-23,29]});
        request["expression"]=n(0);
        assert!(dispatch(request.clone()).unwrap_err().starts_with("E_PROOF:"));
        let after=dispatch(json!({"operation":"evolution.inspect","workspace":root.path()})).unwrap();
        assert_eq!(after["current"],before["current"]);
        assert_eq!(after["previous"],before["previous"]);
        assert_eq!(after["epoch"],before["epoch"]);
        assert_eq!(after["history"],before["history"]);
        assert_eq!(after["checkpoint"],before["checkpoint"]);
        // The original optimizer boundary remains strict. Independent reuse
        // proof must never turn an old AST into the active mutation baseline.
        assert!(dispatch(json!({"operation":"evolution.optimize","workspace":root.path(),"expectedCurrent":completed["current"],
            "expression":expression,"domain":{"x":[-23,29]}})).unwrap_err().contains("supplied baseline differs"));
    }
}
