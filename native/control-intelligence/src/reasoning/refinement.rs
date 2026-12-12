//! Closed-loop acquisition for an uncertain integer threshold. Recompute the
//! previous proposal before accepting a measurement, then construct a fresh
//! program. A fit is *not* an independent evaluation or permission to retain.
use super::{array, cancelled, field, synthesis, text};
use asterion_store::{operative::canonical, persistence::hash};
use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;

fn only(v: &Value, keys: &[&str]) -> Result<(), String> {
    let obj = v
        .as_object()
        .ok_or("E_INPUT: expected an acquisition record")?;
    if obj.keys().any(|k| !keys.contains(&k.as_str())) {
        return Err(
            "E_EVALUATION: only acquisition inputs, observations and search controls are permitted"
                .into(),
        );
    }
    Ok(())
}

fn provenance(source: &Value) -> Result<(), String> {
    only(source, &["kind", "id", "revision", "purpose"])?;
    if source["kind"] != "observation"
        || source["purpose"] != "acquisition"
        || text(source, "id")?.trim().is_empty()
        || text(source, "revision")?.trim().is_empty()
    {
        return Err("E_EVALUATION: a revisioned acquisition observation is required, not a hypothesis or validation case".into());
    }
    Ok(())
}

fn digest(v: &Value) -> Result<String, String> {
    Ok(hash(&canonical(v).map_err(|e| e.to_string())?))
}

fn predicted(outcomes: &[Value], id: &str) -> Result<i64, String> {
    outcomes
        .iter()
        .find(|r| r["hypothesis"] == id)
        .and_then(|r| r["predicted"].as_i64())
        .ok_or_else(|| "E_VERIFY: missing executed hypothesis outcome".into())
}

/// For an interval [a,b] of possible thresholds, x sends exactly x-a+1
/// thresholds to the right child and b-x to the left child. This is a minimax
/// count *for that one guard*, not an entropy/confidence measure over programs.
fn proposal(fit: &Value, acquisition_sha: &str, cancel: &AtomicBool) -> Result<Value, String> {
    let mut best = Value::Null;
    let mut score = 0_i64;
    let experiments = &fit["experiments"];
    for window in array(&fit["search"], "threshold_windows")? {
        let axis = text(window, "name")?;
        let low = synthesis::integer(&window["low"])?;
        let high = synthesis::integer(&window["high"])?;
        let other = text(window, "alternate")?;
        for experiment in array(experiments, "ranked_experiments")? {
            cancelled(cancel)?;
            if experiment["all_predictions_executed"] != true {
                continue;
            }
            let point = &experiment["input"];
            let x = synthesis::integer(&point[axis])?;
            if !(low..high).contains(&x) {
                continue;
            }
            let eliminated = (x - low + 1).min(high - x);
            if eliminated <= score {
                continue;
            }
            let outcomes = array(experiment, "outcomes")?;
            let first = predicted(outcomes, "selected")?;
            let second = predicted(outcomes, other)?;
            if first == second {
                continue;
            }
            // No timing, machine-local paths or observed answer contribute
            // to this deterministic identity. This is not a signature.
            let predictions = json!({"selected":first,"alternate":second});
            let id = digest(
                &json!({"schema":"asterion.control.probe/1","acquisition":acquisition_sha,
                "source":fit["source_sha256"],"window":window,"inputs":point,
                "predictions":predictions,"hypotheses":experiments["frozen_hypotheses"]}),
            )?;
            best = json!({"proposal":id,"inputs":point,"window":window,
                "thresholdCount":high-low+1,"minimumEliminated":eliminated,
                "conditionalOn":"varying only this guard of the current executable hypothesis",
                "predictions":predictions,"observed":false,"feasibilityVerified":false});
            score = eliminated;
        }
    }
    Ok(best)
}

fn design(
    q: &Value,
    acquisition: &Value,
    remaining: &mut u64,
    cancel: &AtomicBool,
) -> Result<Value, String> {
    cancelled(cancel)?;
    let mut construction = acquisition.clone();
    construction["probe_strategy"] = json!("balanced_thresholds");
    construction["maximumWork"] = json!(*remaining);
    for name in ["memory_bytes", "execution_budget"] {
        if let Some(value) = q.get(name) {
            construction[name] = value.clone();
        }
    }
    let fit = synthesis::synthesize(&construction, cancel)?;
    let spent = fit["search"]["estimated_work_units"].as_u64().unwrap_or(0);
    *remaining = remaining
        .checked_sub(spent)
        .ok_or("E_RESOURCE: refinement work grant exceeded")?;
    let acquisition_sha = digest(acquisition)?;
    let incomplete = fit["experiments"]["ranked_experiments"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|experiment| experiment["all_predictions_executed"] != true)
        .count();
    let mut probe = Value::Null;
    let status = if fit["candidate_constructed"] != true {
        text(&fit, "status")?
    } else if fit["search"]["ambiguous_thresholds"] == 0 {
        "no_threshold_gap"
    } else if fit["experiments"]["status"] == "resource_blocked" {
        "resource_blocked"
    } else {
        probe = proposal(&fit, &acquisition_sha, cancel)?;
        if !probe.is_null() {
            "measurement_needed"
        } else if incomplete > 0 {
            "probe_execution_blocked"
        } else {
            "no_informative_probe"
        }
    };
    Ok(
        json!({"schema":"asterion.control.refinement/1","status":status,"probe":probe,
        "acquisitionSha256":acquisition_sha,"sourceSha256":fit["source_sha256"],"expression":fit["expression"],
        "incompletePredictions":incomplete,
        "blockedReason":fit.get("reason").or_else(||fit["experiments"].get("reason")),
        "verification":fit["verification"],"search":fit["search"],"candidateConstructed":fit["candidate_constructed"],
        "retained":false,"generalizationEstablished":false,"generalIntelligenceQualified":false,
        "provenance":"Host-supplied measurements, not independently authenticated. No held-out assessment performed."}),
    )
}

pub(super) fn refine(q: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    if [
        "validation",
        "observations",
        "predict",
        "challenge",
        "expected",
        "heldout",
    ]
    .iter()
    .any(|k| q.get(*k).is_some())
    {
        return Err("E_EVALUATION: keep independent assessment separate from acquisition".into());
    }
    let mut acquisition = field(q, "acquisition")?.clone();
    only(
        &acquisition,
        &["model", "max_splits", "variables", "examples"],
    )?;
    if acquisition["model"] != "piecewise_affine" {
        return Err("E_INPUT: threshold refinement requires model=piecewise_affine".into());
    }
    for example in array(&acquisition, "examples")? {
        cancelled(cancel)?;
        only(example, &["inputs", "output", "source", "proposal"])?;
        if example.get("source").is_some() || example.get("proposal").is_some() {
            provenance(&example["source"])?;
        }
    }
    let mut remaining = q.get("maximumWork").map_or(Ok(5_000_000), |v| {
        v.as_u64()
            .ok_or("E_INPUT: nonnegative integer maximumWork required")
    })?;
    let mut result = design(q, &acquisition, &mut remaining, cancel)?;
    let first_work = result["search"]["estimated_work_units"].as_u64();
    if let Some(measured) = q.get("observation") {
        only(measured, &["proposal", "inputs", "output", "source"])?;
        provenance(&measured["source"])?;
        let probe = &result["probe"];
        if probe.is_null()
            || measured["proposal"] != probe["proposal"]
            || measured["inputs"] != probe["inputs"]
        {
            return Err(
                "E_EVALUATION: observation does not match the current proposed experiment".into(),
            );
        }
        let output = synthesis::integer(field(measured, "output")?)?;
        let before = result["sourceSha256"].clone();
        let update = json!({"observationAccepted":true,"proposal":probe["proposal"],"priorSourceSha256":before,
            "priorHypothesesRefuted":probe["predictions"]["selected"]!=output && probe["predictions"]["alternate"]!=output});
        let mut row = measured.clone();
        row["output"] = json!(output);
        acquisition["examples"]
            .as_array_mut()
            .ok_or("E_INPUT: examples")?
            .push(row);
        result = design(q, &acquisition, &mut remaining, cancel)?;
        result["update"] = update;
        result["update"]["sourceChanged"] = if result["sourceSha256"].is_string() {
            json!(before != result["sourceSha256"])
        } else {
            Value::Null
        };
    }
    result["estimatedWorkUnits"] = match (
        first_work,
        result["search"]["estimated_work_units"].as_u64(),
    ) {
        (Some(before), Some(after)) if q.get("observation").is_some() => json!(before + after),
        (_, Some(spent)) => json!(spent),
        _ => Value::Null,
    };
    result["acquisition"] = acquisition;
    Ok(result)
}
