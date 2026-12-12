//! The compatibility compiler/evaluator uses the same registered stop signal as
//! the enclosing cognitive invocation. No timing-dependent thread race is needed.
use control_intelligence::foundation;
use serde_json::json;
use std::sync::atomic::AtomicBool;
#[test]
fn a_registered_host_stop_reaches_the_nested_formal_evaluator(){
    let id="formal-nested-cancellation-regression";
    foundation::execute(&json!({"operation":"foundation.prepare","requestId":id})).unwrap();
    let result=foundation::with_work(&json!({"requestId":id}),|cancel|{
        let receipt=foundation::execute(&json!({"operation":"foundation.cancel","requestId":id}))?;
        assert_eq!(receipt["signalled"],true);
        foundation::evaluate_source_cancelable(&json!({"source":"1 + 2 * 3"}),cancel)
    });
    assert!(result.unwrap_err().starts_with("E_CANCELLED"));
    let released=foundation::execute(&json!({"operation":"foundation.cancel","requestId":id})).unwrap();
    assert_eq!(released["signalled"],false,"the outer invocation still owns signal lifetime");
}
#[test]
fn the_original_exact_evaluator_rejects_insufficient_work_and_value_memory(){
    let stop=AtomicBool::new(false);
    let source=json!({"source":"map(values, x => x * factor)","inputs":{"values":[3,7,-4],"factor":9}});
    let actual=foundation::evaluate_source_cancelable(&source,&stop).unwrap();assert_eq!(actual["result"],json!([27,63,-36]));
    let mut denied=source.clone();denied["executionBudget"]=json!({"maxSteps":1});
    assert!(foundation::evaluate_source_cancelable(&denied,&stop).unwrap_err().starts_with("E_LIMIT"));
    denied["executionBudget"]=json!({"maxValueBytes":1});
    assert!(foundation::evaluate_source_cancelable(&denied,&stop).unwrap_err().starts_with("E_LIMIT"));
    let renewed=foundation::evaluate_source_cancelable(&source,&stop).unwrap();assert_eq!(renewed["result"],actual["result"]);
    assert_eq!(renewed["receipt"]["numeric"],"safe-int-v1");
}
