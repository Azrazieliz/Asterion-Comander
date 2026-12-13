//! Control-specific bootstrap competencies composed with the shared Asterion runtime.
//! These are executable, evidence-producing mechanisms, not a natural-language
//! model or a claim of general intelligence.
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};

mod algebra;
mod experiments;
mod guarded;
mod logic;
mod refinement;
mod source;
mod binary;
mod synthesis;

pub fn execute(request: &Value) -> Result<Value, String> {
    crate::foundation::with_work(request, |cancel| execute_cancelable(request, cancel))
}
pub fn execute_cancelable(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    cancelled(cancel)?;
    match request
        .get("operation")
        .or_else(|| request.get("op"))
        .and_then(Value::as_str)
        .unwrap_or("")
    {
        "reasoning.solve_linear" => algebra::solve(request, cancel),
        "reasoning.deduce" => logic::deduce(request, cancel),
        "reasoning.counterfactual" => logic::counterfactual(request, cancel),
        "reasoning.verify_proof" => logic::verify(request, cancel),
        "reasoning.analyze_source" => source::analyze(request, cancel),
        "reasoning.analyze_binary" => binary::analyze(request, cancel),
        "reasoning.synthesize" => synthesis::synthesize(request, cancel),
        "reasoning.refine" => refinement::refine(request, cancel),
        "reasoning.discriminate" => experiments::discriminate(request, cancel),
        "reasoning.inspect" => Ok(json!({
            "schema":"asterion.control.reasoning.capabilities/1",
            "mechanisms":[
                {"operation":"reasoning.solve_linear","domain":"exact rational linear systems","evidence":"independently recomputed residuals or inconsistency witness"},
                {"operation":"reasoning.deduce","domain":"range-restricted first-order Horn rules with explicit negation","evidence":"replayable grounded proof DAG and source provenance"},
                {"operation":"reasoning.counterfactual","domain":"source retraction and hypothetical additions","evidence":"isolated recomputation, explicit hypothetical provenance"},
                {"operation":"reasoning.verify_proof","domain":"independent Horn proof replay","evidence":"rechecks every substitution and premise"},
                {"operation":"reasoning.analyze_source","domain":"lexical source structure and optional bounded pure Java int/long method lowering","evidence":"typed interval checks and WP09 execution for semanticTarget; comparePath or compareAcquisition aligns guard regions for restricted equivalence proofs or replayed differences. A measurement refit needs exact method, acquisition and induced source pins; no activation, observation capture or arbitrary Java execution"},
                {"operation":"reasoning.analyze_binary","domain":"source-pinned ELF32/64 structure, symbols, relocations and dependency candidates","evidence":"byte extents, exact source hashes and resumable relation construction; no instruction execution, loader emulation or independent qualification"},
                {"operation":"reasoning.synthesize","domain":"integer program construction from observations","models":["polynomial","piecewise_affine"],"evidence":"shared Asterion execution, guarded branch coverage and active threshold disagreement; finite observations do not prove generality"},
                {"operation":"reasoning.refine","domain":"active refinement of guarded affine thresholds","evidence":"proposal-bound host observations, shared execution and refitting; excludes held-out labels and does not activate a skill"},
                {"operation":"reasoning.discriminate","domain":"active experiment selection between executable hypotheses","evidence":"actual shared executions at proposed input points; predicted outcomes remain hypothetical"}
            ],"natural_language_competence":false,"frontier_qualified":false
        })),
        _ => Err("E_OPERATION: unknown reasoning operation".into()),
    }
}
fn cancelled(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) {
        Err("E_CANCELLED: native computation interrupted".into())
    } else {
        Ok(())
    }
}
fn field<'a>(v: &'a Value, name: &str) -> Result<&'a Value, String> {
    v.get(name)
        .ok_or_else(|| format!("E_INPUT: missing {name}"))
}
fn array<'a>(v: &'a Value, name: &str) -> Result<&'a Vec<Value>, String> {
    field(v, name)?
        .as_array()
        .ok_or_else(|| format!("E_INPUT: {name} must be an array"))
}
fn text<'a>(v: &'a Value, name: &str) -> Result<&'a str, String> {
    field(v, name)?
        .as_str()
        .ok_or_else(|| format!("E_INPUT: {name} must be a string"))
}
