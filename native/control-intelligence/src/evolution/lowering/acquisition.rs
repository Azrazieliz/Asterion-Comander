//! Read-only cross-check between a pinned, observed guarded fit and the
//! independent lowering of a restricted Java method. No learning workspace,
//! open challenge, assessment or retention API is reachable from this path.
use super::{
    check, comparison, execution, hash, memory_grant, run_candidate, verifier, Checked, Expr, Meter,
};
use asterion_store::operative::canonical;
use num_traits::ToPrimitive;
use serde_json::{json, Value};

type Result<T> = std::result::Result<T, String>;

// Admit the evidence before cloning it or computing its canonical digest.
// Include provenance strings, keys and representation copies, not just rows.
fn admit(v: &Value, depth: usize, bytes: &mut u128, meter: &mut Meter<'_>) -> Result<()> {
    // Pin -> acquisition -> examples -> row -> source/inputs -> scalar.
    if depth > 5 {
        return Err("E_TYPE: nested acquisition record".into());
    }
    let n = match v {
        Value::String(s) => s.len(),
        Value::Object(m) => m.keys().map(String::len).sum(),
        _ => 0,
    };
    meter.charge(1 + n as u64)?;
    *bytes = bytes
        .checked_sub(512 + 16 * n as u128)
        .ok_or("E_RESOURCE: acquisition evidence exceeds its share of the memory grant")?;
    match v {
        Value::Array(values) => {
            for item in values {
                admit(item, depth + 1, bytes, meter)?;
            }
        }
        Value::Object(values) => {
            for item in values.values() {
                admit(item, depth + 1, bytes, meter)?;
            }
        }
        _ => (),
    }
    Ok(())
}

fn digest_id(value: &Value) -> bool {
    value.as_str().is_some_and(|s| {
        s.len() == 64
            && s.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

pub(crate) fn compare_acquisition(
    q: &Value,
    reference: &Checked,
    meter: &mut Meter<'_>,
    mut source_at: impl FnMut(&Value, &mut Meter<'_>) -> Result<i64>,
) -> Result<Value> {
    let pin = &q["semanticTarget"]["compareAcquisition"];
    let acquisition = &pin["acquisition"];
    if pin.as_object().is_none_or(|m| m.len() != 3)
        || !digest_id(&pin["sourceSha256"])
        || !digest_id(&pin["acquisitionSha256"])
        || acquisition["model"] != "piecewise_affine"
    {
        return Err(
            "E_INPUT: pin acquisition, acquisitionSha256 and sourceSha256 from reasoning.refine"
                .into(),
        );
    }
    let spare = memory_grant(q)?.saturating_sub(16 << 20);
    let mut bytes = u128::from(spare / 8);
    admit(pin, 0, &mut bytes, meter)?;
    let rows = acquisition["examples"]
        .as_array()
        .filter(|v| !v.is_empty())
        .ok_or("E_INPUT: observation rows required")?;
    for row in rows {
        meter.charge(1 + reference.domain.len() as u64)?;
        verifier::validate_inputs(&row["inputs"], &reference.domain)?;
        if row["output"].as_i64().is_none() {
            return Err("E_TYPE: exact measured integer output required".into());
        }
        // Refinement also checks the kind, purpose, ID and revision. Unlike
        // seed-only exploration, this path requires provenance on every row.
        if !row["source"].is_object() || row.get("proposal").is_some_and(|p| !digest_id(p)) {
            return Err("E_EVIDENCE: each acquisition input needs a revisioned observation".into());
        }
    }
    if pin["acquisitionSha256"] != hash(&canonical(acquisition).map_err(|e| e.to_string())?) {
        return Err("E_CONFLICT: acquisition revision changed".into());
    }

    // Only the pinned measurements are supplied to the fitter: no source
    // file, source probes, expected validation outputs, or caller expression.
    let mut request = json!({"operation":"reasoning.refine","acquisition":acquisition,
        "maximumWork":meter.remaining,"memory_bytes":spare/4});
    if let Some(budget) = q
        .get("execution_budget")
        .or_else(|| q.get("executionBudget"))
    {
        request["execution_budget"] = budget.clone();
    }
    let fit = crate::reasoning::execute_cancelable(&request, meter.cancel)?;
    if matches!(
        fit["status"].as_str(),
        Some("resource_blocked" | "probe_execution_blocked")
    ) {
        return Err(
            "E_RESOURCE: measured fit could not complete within the remaining grant".into(),
        );
    }
    if fit["candidateConstructed"] != true
        || fit["verification"]["observations_reproduced"] != true
        || fit["verification"]["validation_status"] != "unexecuted"
    {
        return Err("E_ACQUISITION: no independently refitted guarded candidate".into());
    }
    meter.charge(
        fit["estimatedWorkUnits"]
            .as_u64()
            .ok_or("E_RESOURCE: missing refit work receipt")?,
    )?;
    if fit["sourceSha256"] != pin["sourceSha256"]
        || fit["acquisitionSha256"] != pin["acquisitionSha256"]
    {
        return Err("E_CONFLICT: measured program revision changed".into());
    }
    let expression: Expr = serde_json::from_value(fit["expression"].clone())
        .map_err(|e| format!("E_VERIFY: refitted expression: {e}"))?;
    let learned = check(q, &expression, &reference.domain, meter)?;

    // The pinned induction has a different package entry point from the
    // domain-checked comparison. Replay every original input through both
    // the comparison package and the independent host integer evaluator.
    let budget = execution(q)?;
    let mut first_conflict = None;
    let mut disagreements = 0usize;
    for row in rows {
        meter.charge(expression.nodes())?;
        let expected = verifier::evaluate(&expression, &row["inputs"], meter)?
            .to_i64()
            .ok_or("E_VERIFY: expected a safe integer observation")?;
        let run = run_candidate(&learned.package, &row["inputs"], &budget, meter.cancel)?;
        if run["result"] != expected || row["output"] != expected {
            return Err(
                "E_VERIFY: bounded acquisition package disagrees with a measurement".into(),
            );
        }
        // Compare to the original typed method on every supplied input, too.
        // No answers or other provenance fields go into the method replay.
        let point = &row["inputs"];
        let actual = source_at(point, meter)?;
        meter.charge(reference.expr.nodes())?;
        let source_run = run_candidate(&reference.package, point, &budget, meter.cancel)?;
        if source_run["result"] != actual
            || verifier::evaluate(&reference.expr, point, meter)?.to_i64() != Some(actual)
        {
            return Err("E_VERIFY: source disagrees with its bounded package".into());
        }
        if actual != expected {
            first_conflict.get_or_insert(point);
            disagreements += 1;
        }
    }
    let mut comparison =
        comparison::compare_checked(q, reference, &learned, first_conflict, meter)?;
    comparison["schema"] = json!("asterion.control.java.bounded-acquisition-comparison/1");
    comparison["reference"] = comparison::pin(reference);
    comparison["candidate"] = json!({"origin":"guarded_observation_refit",
        "acquisitionSha256":fit["acquisitionSha256"],"inducedSourceSha256":fit["sourceSha256"],
        "sourceSha256":learned.document["sourceSha256"], "packageRevision":learned.document["packageRevision"],
        "refitRevision":hash(include_str!("acquisition.rs").as_bytes()),
        "observationsReplayed":rows.len(),"observationsComparedToSource":rows.len(),
        "observationDisagreements":disagreements, "refitWorkUnits":fit["estimatedWorkUnits"],
        "physicalAuthorityVerified":false,"proposalHistoryVerified":false});
    if let Some(summary) = learned.document.get("guardCoverage") {
        comparison["candidate"]["guardCoverage"] = summary.clone();
    }
    if !comparison["witness"].is_null() {
        comparison["witness"]["newMeasurement"] = json!(false);
    }
    comparison["heldoutAssessmentPerformed"] = json!(false);
    comparison["observationsRecorded"] = json!(false);
    comparison["retained"] = json!(false);
    comparison["scope"] = json!("Bounded WP09 expressions only. Host-reported observations are not independently authenticated. A computed discrepancy is neither a fresh measurement nor a held-out assessment.");
    Ok(comparison)
}
