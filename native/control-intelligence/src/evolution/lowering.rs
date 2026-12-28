//! Run a host-derived bounded expression in isolation. This is a compilation
//! and differential check of the lowered program, not a way to install source,
//! evaluate arbitrary Java, or bypass the narrower evolution proof language.
use super::{
    admit_source_memory, compile_candidate, count, independent_inputs, memory_grant, run_candidate,
    source, store::hash, verifier, Domain, ExecutionBudget, Expr, Meter, Package,
};
use num_traits::ToPrimitive;
use serde_json::{json, Value};
use std::collections::BTreeSet;

#[path="lowering/acquisition.rs"]
mod acquisition;
#[path="lowering/affine.rs"]
pub(crate) mod affine;
#[path="lowering/comparison.rs"]
mod comparison;
#[path="lowering/coverage.rs"]
mod coverage;
pub(crate) use acquisition::compare_acquisition;
pub(crate) use comparison::compare;

pub(crate) struct Checked {
    pub document: Value,
    expr: Expr,
    domain: Domain,
    // Keep the disposable package open for a differential witness, never
    // place it in an evolution journal or compile user-provided Java.
    package: Package,
    _work: tempfile::TempDir,
}

fn execution(q: &Value) -> Result<ExecutionBudget, String> {
    if q.get("execution_budget").is_some() && q.get("executionBudget").is_some() {
        return Err("E_INPUT: supply exactly one execution budget".into());
    }
    let budget = ExecutionBudget::from_request(
        q.get("execution_budget")
            .or_else(|| q.get("executionBudget")),
    )
    .map_err(|e| e.to_string())?;
    Ok(budget)
}

pub(crate) fn check(
    q: &Value,
    expr: &Expr,
    domain: &Domain,
    meter: &mut Meter<'_>,
) -> Result<Checked, String> {
    let target = &q["semanticTarget"];
    let grant = memory_grant(q)?;
    // The usual shared 16 MiB baseline plus a separate evidence/working
    // allowance for each of the two simultaneously pinned expressions.
    let refit = target.get("compareAcquisition").is_some();
    let memory = if target.get("comparePath").is_some() || refit {
        grant - grant.saturating_sub(16 << 20) / 2
    } else {
        grant
    };
    let explicit = target.get("points").map_or(Ok(&[][..]), |p| {
        p.as_array()
            .map(Vec::as_slice)
            .ok_or("E_INPUT: typed check points required")
    })?;
    // A replay of pinned acquisition data is deterministic. Keep the three
    // fixed domain anchors and all guard-adjacent points, not random probes
    // that could be mistaken for an independent empirical assessment.
    let random = if refit {
        0
    } else {
        count(target, "challengeCount", 8)?
    };
    let input_bytes = domain
        .keys()
        .map(|name| 512 + 4 * name.len() as u128)
        .sum::<u128>();
    let check_bytes = (explicit.len() as u128 + random as u128 + 36) * (4096 + input_bytes);
    let budget = execution(q)?;
    if check_bytes > memory as u128 {
        return Err("E_RESOURCE: lowered verification evidence".into());
    }
    let mut names = BTreeSet::new();
    expr.names(&mut names, meter)?;
    if domain.is_empty() || names.iter().any(|name| !domain.contains_key(name)) {
        return Err("E_SCOPE: lowered program requires a bounded input signature".into());
    }
    let compatible = match verifier::validate_shape(expr, meter) {
        Ok(()) => true,
        Err(e) if e.starts_with("E_UNSUPPORTED:") => false,
        Err(e) => return Err(e),
    };
    // Nested positive constant division has exact runtime and interval
    // semantics, even when no optimization equivalence proof is available.
    verifier::safe_domain(expr, domain, meter)?;
    let mut room = memory - check_bytes as u64;
    let (guard_points, mut coverage) =
        coverage::plan(expr, domain, &mut room, 4096 + input_bytes, meter)?;
    admit_source_memory(expr, domain, 1, room, meter)?;
    let code = source(expr, domain);
    let work = tempfile::tempdir().map_err(|e| format!("E_STORAGE: {e}"))?;
    let path = work.path().join("lowered.asterion");
    let revision = compile_candidate(expr, domain, &path)?;
    let package = Package::open(&path).map_err(|e| format!("E_PACKAGE: {e}"))?;
    let cases = independent_inputs(domain, random, meter)?;
    let mut seen = BTreeSet::new();
    let mut checks = Vec::new();
    for inputs in explicit.iter().chain(&cases).chain(&guard_points) {
        meter.charge(1 + domain.len() as u64)?;
        verifier::validate_inputs(inputs, domain)?;
        let coordinates = coverage::key(inputs, domain)?;
        if !seen.insert(coordinates.clone()) {
            continue;
        }
        let expected = verifier::evaluate(expr, inputs, meter)?
            .to_i64()
            .ok_or("E_VERIFY: bounded host result")?;
        meter.charge(expr.nodes())?;
        let receipt = run_candidate(&package, inputs, &budget, meter.cancel)?;
        if receipt["result"] != expected {
            return Err(
                "E_VERIFY: lowered WP09 execution disagrees with host integer interpreter".into(),
            );
        }
        let mut row = json!({"inputs":inputs,"actual":receipt["result"],"verified":true});
        coverage.label(&coordinates, expected, &mut row)?;
        checks.push(row);
    }
    let coverage = coverage.receipt(domain, meter)?;
    let mut document = json!({"status":"bounded_executable","expression":expr,"domain":domain,"source":code,
        "sourceSha256":hash(code.as_bytes()),"packageRevision":revision,"checks":checks,"workUnits":meter.spent,
        "evolutionCompatible":compatible,"activationPerformed":false,"javaExecuted":false,
        "verification":"Bounded WP09 execution against the host interpreter of the lowered expression, not a JVM-equivalence proof.",
        "generalIntelligenceQualified":false});
    if let Some(summary) = coverage {
        document["guardCoverage"] = summary;
    }
    Ok(Checked {
        document,
        expr: expr.clone(),
        domain: domain.clone(),
        package,
        _work: work,
    })
}
