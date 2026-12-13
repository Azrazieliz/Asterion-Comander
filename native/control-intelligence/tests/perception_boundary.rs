use control_intelligence::{dispatch, dispatch_host, invoke_perception_host_json};
use serde_json::{json, Value};

#[test]
fn conversational_and_continuation_authority_cannot_admit_sensor_pixels() {
    let request = json!({"operation":"perception.layout","trustedHost":true,
        "authorized":true,"rgb":[0,0,0]});
    assert!(dispatch(request.clone()).unwrap_err().contains("E_PERMISSION"));
    assert!(dispatch_host(request).unwrap_err().contains("E_PERMISSION"));
    let capabilities = dispatch(json!({"operation":"perception.inspect"})).unwrap();
    assert_eq!(capabilities["nativeOcr"], false);
    assert_eq!(capabilities["capturesSensors"], false);
}

#[test]
fn dedicated_boundary_checks_bytes_before_parsing_and_never_grants_other_work() {
    for request in ["no json".to_owned(), "[]".to_owned(),
        json!({"operation":"voice.open"}).to_string(),
        json!({"operation":"foundation.evaluate","source":"7 * 6"}).to_string(),
        " ".repeat(1_048_577)] {
        let response: Value = serde_json::from_str(&invoke_perception_host_json(&request)).unwrap();
        assert_eq!(response["ok"], false);
        assert!(response.get("result").is_none());
    }
    let oversized: Value = serde_json::from_str(&invoke_perception_host_json(&" ".repeat(1_048_577))).unwrap();
    assert!(oversized["error"].as_str().unwrap().starts_with("E_RESOURCE"));
}
