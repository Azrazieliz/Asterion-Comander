use control_intelligence::{invoke_acoustic_fit_host_json,invoke_voice_host_json,dispatch};
use serde_json::{json,Value};
fn result(text:String)->Value{serde_json::from_str(&text).unwrap()}
#[test]fn offline_fit_boundary_cannot_activate_voice_or_invoke_other_work(){
    for op in ["voice.open","voice.input","voice.synthesis.start","cognition.inspect","foundation.inspect","artifact.decode"]{
        let out=result(invoke_acoustic_fit_host_json(&json!({"operation":op}).to_string()));
        assert_eq!(out["ok"],false);assert!(out["error"].as_str().unwrap().starts_with("E_PERMISSION"));
    }
    assert!(dispatch(json!({"operation":"voice.sequence.fit"})).is_err());
    let profile=result(invoke_acoustic_fit_host_json(r#"{"operation":"voice.sequence.profile"}"#));
    assert_eq!(profile["ok"],true);assert_eq!(profile["result"]["frontend"]["hopSamples"],320);
}
#[test]fn original_live_voice_limit_and_separate_bounded_fit_limit_are_preserved(){
    let oversized=" ".repeat(1_048_577);
    assert!(result(invoke_voice_host_json(&oversized))["error"].as_str().unwrap().starts_with("E_RESOURCE"));
    assert!(result(invoke_acoustic_fit_host_json(&oversized))["error"].as_str().unwrap().starts_with("E_SYNTAX"));
    assert!(result(invoke_acoustic_fit_host_json(&" ".repeat(4_194_305)))["error"].as_str().unwrap().starts_with("E_RESOURCE"));
}
