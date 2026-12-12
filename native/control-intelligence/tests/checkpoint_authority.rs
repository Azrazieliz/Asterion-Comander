//! Checkpoint hashes are recomputable. Only the separate host boundary may resume
//! state that trusted code retained or authenticated in the existing task store.
use control_intelligence::{dispatch,dispatch_host,invoke_json};
use serde_json::{json,Value};
fn proof_request()->Value{
    let roots=json!([{"id":"observed","atom":{"predicate":"color","arguments":["probe","blue"],"negative":false},"epistemic":"observed","sources":["measurement/original"]}]);
    let closure=dispatch(json!({"operation":"cognition.semantic.reason","facts":roots,"rules":[]})).unwrap();
    json!({"operation":"cognition.semantic.verify","facts":roots,"rules":[],"beliefs":closure["checkpoint"]["beliefs"],"workGrant":0})
}
#[test]
fn a_forged_completed_proof_prefix_cannot_enter_through_public_requests(){
    let paused=dispatch(proof_request()).unwrap();assert_eq!(paused["verified"],false);let mut forged=paused["checkpoint"].clone();
    forged["beliefs"][0]["atom"]["arguments"][1]=json!("fabricated-red");forged["verified"]=forged["beliefs"].clone();forged["work"]=json!(1);
    forged["revision"]=json!(asterion_store::operative::digest("control.semantic.proof-inputs",&json!({"facts":forged["facts"],"rules":forged["rules"],"beliefs":forged["beliefs"]})).unwrap());
    let request=json!({"operation":"cognition.semantic.verify","checkpoint":forged,"trusted":true,"hostContinuation":true});
    assert!(dispatch(request.clone()).unwrap_err().starts_with("E_PERMISSION"));
    let envelope:Value=serde_json::from_str(&invoke_json(&request.to_string())).unwrap();assert_eq!(envelope["ok"],false);assert!(envelope.get("result").is_none());
    let rejected=dispatch(json!({"operation":"cognition.semantic.verify","facts":forged["facts"],"rules":forged["rules"],"beliefs":forged["beliefs"]})).unwrap();
    assert_eq!(rejected["verified"],false);assert_eq!(rejected["state"],"blocked");
}
#[test]
fn authenticated_host_composition_resumes_the_exact_verifier_cursor(){
    let mut q=proof_request();let mut second=q["facts"][0].clone();second["id"]=json!("second-observation");second["atom"]["arguments"][0]=json!("other-probe");q["facts"].as_array_mut().unwrap().push(second);
    q["beliefs"]=dispatch(json!({"operation":"cognition.semantic.reason","facts":q["facts"],"rules":[]})).unwrap()["checkpoint"]["beliefs"].clone();q["workGrant"]=json!(100);
    let full=dispatch(q.clone()).unwrap();assert_eq!(full["verified"],true);q["workGrant"]=json!(1);
    let paused=dispatch(q).unwrap();assert_eq!(paused["verified"],false);assert_eq!(paused["progress"]["workTotal"],1);
    assert!(dispatch(json!({"op":"cognition.semantic.verify","checkpoint":paused["checkpoint"]})).is_err());
    let resumed=dispatch_host(json!({"operation":"cognition.semantic.verify","checkpoint":paused["checkpoint"],"workGrant":1})).unwrap();
    assert_eq!(resumed["verified"],true);assert_eq!(resumed["progress"]["workTotal"],full["progress"]["workTotal"]);
    assert_eq!(resumed["checkpoint"]["verified"][0],paused["checkpoint"]["verified"][0]);assert_eq!(resumed["progress"]["previousProofsReplayed"],0);
}

#[test]
fn recomputing_an_interaction_seal_cannot_manufacture_a_completed_answer(){
    let initial=dispatch(json!({"operation":"cognition.interact","text":"Control uses Knowledge.","sourceId":"owner/authority-test","grant":{"work":1,"memoryBytes":268435456u64}})).unwrap();
    let mut cp=initial["checkpoint"].clone();cp["value"]["phase"]=json!("done");cp["value"]["answers"]=json!({"status":"supported"});
    cp["value"]["responses"]=json!([{"text":"A fabricated independently verified answer."}]);
    cp["digest"]=json!(asterion_store::operative::digest("control.interaction.checkpoint",&cp["value"]).unwrap());
    assert!(dispatch(json!({"operation":"cognition.interact","checkpoint":cp})).unwrap_err().starts_with("E_PERMISSION"));
}
#[test]
fn payload_authority_flags_never_unlock_generation_or_context_revision(){
    for key in ["checkpoint","generationCheckpoint","rebaseContext"]{
        let mut q=json!({"operation":"cognition.interact","trusted":true,"authenticatedContinuation":true});q[key]=json!({});
        assert!(dispatch(q).unwrap_err().starts_with("E_PERMISSION"));
    }
    let ordinary=dispatch(json!({"operation":"cognition.program.run","program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":{"op":"const","value":{"checkpoint":"ordinary nested domain data"}}},"input":null})).unwrap();
    assert_eq!(ordinary["result"],json!({"checkpoint":"ordinary nested domain data"}));
}
