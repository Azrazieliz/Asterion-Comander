//! Read-only comparison of two independently lowered Java integer programs.
//! Partition by BOTH programs' reachable guards before applying the existing
//! polynomial verifier. This does not broaden the promotion or rollback gate.
use super::{
    count, execution, memory_grant, run_candidate, verifier, Checked, Domain, ExecutionBudget,
    Expr, Meter,
};
#[path="comparison/grid.rs"]
mod grid;
#[path="comparison/quotient.rs"]
mod quotient;
use num_traits::ToPrimitive;
use serde_json::{json, Value};

type Result<T> = std::result::Result<T, String>;

fn comparison_revision() -> String {
    super::hash(
        concat!(
            include_str!("comparison.rs"),
            "\0",
            include_str!("coverage.rs"),
            "\0",
            include_str!("comparison/grid.rs"),
            "\0",
            include_str!("comparison/quotient.rs"),
            "\0",
            include_str!("affine.rs")
        )
        .as_bytes(),
    )
}

pub(super) fn pin(checked: &Checked) -> Value {
    let source = &checked.document;
    let mut result = json!({"sourceFileSha256":source["sourceFileSha256"],"sourceSha256":source["sourceSha256"],
        "packageRevision":source["packageRevision"],"method":source["method"]});
    if let Some(summary) = source.get("guardCoverage") {
        result["guardCoverage"] = summary.clone();
    }
    result
}

fn route<'a>(mut expr: &'a Expr, domain: &Domain, meter: &mut Meter<'_>) -> Result<&'a Expr> {
    while let Expr::IfLt {
        name,
        threshold,
        args,
    } = expr
    {
        meter.charge(1)?;
        let [lo, hi] = domain[name];
        if hi < *threshold {
            expr = &args[0];
        } else if lo >= *threshold {
            expr = &args[1];
        } else {
            break;
        }
    }
    Ok(expr)
}

/// A conditional can sit inside a sum, product or quotient (for example
/// after lowering Math.max). Search only branches live on this input box.
/// Each returned cut is internal to that axis, so both children shrink.
pub(super) fn pending_cut<'a>(
    expr: &'a Expr,
    domain: &Domain,
    meter: &mut Meter<'_>,
) -> Result<Option<(&'a String, &'a i64)>> {
    meter.charge(1)?;
    match route(expr, domain, meter)? {
        Expr::Input { .. } | Expr::Const { .. } => Ok(None),
        Expr::IfLt {
            name, threshold, ..
        } => Ok(Some((name, threshold))),
        Expr::Add { args } | Expr::Sub { args } | Expr::Mul { args } | Expr::Quot { args } => {
            if let Some(cut) = pending_cut(&args[0], domain, meter)? {
                return Ok(Some(cut));
            }
            pending_cut(&args[1], domain, meter)
        }
    }
}

/// If an aligned guard isolates one exact integer (such as a tie), a
/// variable on that axis is a constant on this region, not a free variable.
fn restrict(expr: &Expr, domain: &Domain, meter: &mut Meter<'_>) -> Result<Expr> {
    meter.charge(1)?;
    let mut result = expr.clone();
    fn substitute(expr: &mut Expr, domain: &Domain, meter: &mut Meter<'_>) -> Result<()> {
        meter.charge(1)?;
        match expr {
            Expr::Input { name } => {
                let [lo, hi] = domain[name];
                if lo == hi {
                    *expr = Expr::Const { value: lo };
                }
            }
            Expr::Const { .. } => (),
            Expr::IfLt {
                name,
                threshold,
                args,
            } => {
                let [lo, hi] = domain[name];
                if lo < *threshold && *threshold <= hi {
                    return Err("E_VERIFY: unresolved guard in aligned arithmetic".into());
                }
                let index = usize::from(lo >= *threshold);
                *expr = std::mem::replace(args[index].as_mut(), Expr::Const { value: 0 });
                substitute(expr, domain, meter)?;
            }
            Expr::Add { args } | Expr::Sub { args } | Expr::Mul { args } | Expr::Quot { args } => {
                for x in args {
                    substitute(x, domain, meter)?;
                }
            }
        }
        Ok(())
    }
    substitute(&mut result, domain, meter)?;
    Ok(result)
}
fn proof(
    a: &Expr,
    b: &Expr,
    d: &Domain,
    meter: &mut Meter<'_>,
    proof_bytes: u64,
) -> Result<Option<Value>> {
    if a == b {
        return Ok(Some(
            json!({"domain":d,"method":"identical_checked_expressions"}),
        ));
    }
    let (a, b) = (restrict(a, d, meter)?, restrict(b, d, meter)?);
    match verifier::equivalent(&a, &b, d, meter) {
        Ok(p) => Ok(Some(
            json!({"domain":d,"method":p["kind"],"normalFormSha256":p["normalFormSha256"]}),
        )),
        // A failed algebraic proof is NOT evidence of a concrete regression.
        Err(e) if e.starts_with("E_PROOF:") || e.starts_with("E_UNSUPPORTED:") => {
            quotient::proof(a, b, d, meter, proof_bytes)
        }
        Err(e) => Err(e),
    }
}

struct Comparison<'a, 'b> {
    original: &'a Checked,
    revised: &'a Checked,
    budget: ExecutionBudget,
    meter: &'a mut Meter<'b>,
    remaining_exhaustive: usize,
    remaining_bytes: u128,
    proof_bytes: u64,
    quotient_probes: u64,
    regions: Vec<Value>,
    witness: Value,
    inconclusive: bool,
    evaluated: u64,
}

impl Comparison<'_, '_> {
    /// Find a mismatch independently, then require both pinned native
    /// packages to reproduce their respective results at that exact point.
    fn check(&mut self, point: &Value) -> Result<bool> {
        Ok(self.pair(point, false)?.is_none())
    }

    /// Return the agreed value, or None after recording a verified mismatch.
    /// A finite polynomial proof replays even equal rows through both packages.
    fn pair(&mut self, point: &Value, replay_equal: bool) -> Result<Option<i64>> {
        self.meter.charge(1)?;
        let reference = verifier::evaluate(&self.original.expr, point, self.meter)?
            .to_i64()
            .ok_or("E_VERIFY: noninteger reference result")?;
        let candidate = verifier::evaluate(&self.revised.expr, point, self.meter)?
            .to_i64()
            .ok_or("E_VERIFY: noninteger candidate result")?;
        self.evaluated += 1;
        if replay_equal || reference != candidate {
            for (program, value) in [(self.original, reference), (self.revised, candidate)] {
                self.meter.charge(program.expr.nodes())?;
                verifier::validate_inputs(point, &program.domain)?;
                let receipt =
                    run_candidate(&program.package, point, &self.budget, self.meter.cancel)?;
                if receipt["result"] != value {
                    return Err("E_VERIFY: comparison result did not replay".into());
                }
            }
        }
        if reference == candidate {
            return Ok(Some(reference));
        }
        self.witness = json!({"inputs":point,"reference":reference,"candidate":candidate,"bothPackagesReplayed":true});
        Ok(None)
    }
    fn exhaustive(&mut self, d: &Domain, n: usize) -> Result<()> {
        self.remaining_exhaustive -= n;
        let mut values = d.values().map(|bounds| bounds[0]).collect::<Vec<_>>();
        for _ in 0..n {
            self.meter.charge(1 + d.len() as u64)?;
            let mut point = json!({});
            for (name, &value) in d.keys().zip(&values) {
                point[name] = json!(value);
            }
            if self.check(&point)? {
                return Ok(());
            }
            for (x, &[lo, hi]) in values.iter_mut().zip(d.values()) {
                if *x < hi {
                    *x += 1;
                    break;
                }
                *x = lo;
            }
        }
        self.regions.push(
            json!({"domain":d,"method":"exhaustive_bounded_integer_domain","checkedInputs":n}),
        );
        Ok(())
    }
    fn leaf(&mut self, a: &Expr, b: &Expr, d: &Domain) -> Result<()> {
        let charge = 4096
            + d.keys()
                .map(|name| 512 + 4 * name.len() as u128)
                .sum::<u128>();
        self.remaining_bytes = self
            .remaining_bytes
            .checked_sub(charge)
            .ok_or("E_RESOURCE: comparison evidence memory")?;
        if let Some(evidence) = proof(a, b, d, self.meter, self.proof_bytes)? {
            self.regions.push(evidence);
            return Ok(());
        }
        let extent = d.values().try_fold(1usize, |size, &[lo, hi]| {
            size.checked_mul(usize::try_from(hi - lo + 1).ok()?)
        });
        if let Some(n) = extent.filter(|&n| n <= self.remaining_exhaustive) {
            return self.exhaustive(d, n);
        }
        let a = restrict(a, d, self.meter)?;
        let b = restrict(b, d, self.meter)?;
        if self.polynomial_grid(&a, &b, d)? {
            return Ok(());
        }
        // Large unproved regions get deterministic corners plus each
        // program's independently generated inputs, never a success claim.
        for edge in 0..2 {
            let mut input = json!({});
            for (name, bounds) in d {
                input[name] = json!(bounds[edge]);
            }
            if self.check(&input)? {
                return Ok(());
            }
        }
        // A one-tick shift can be invisible to random inputs and both corners.
        if self.check_quotient_transitions(&a, &b, d)? {
            return Ok(());
        }
        for source in [self.original, self.revised] {
            let rows = source.document["checks"]
                .as_array()
                .ok_or("E_VERIFY: missing replay inputs")?;
            for row in rows {
                self.meter.charge(1 + d.len() as u64)?;
                if verifier::validate_inputs(&row["inputs"], d).is_ok()
                    && self.check(&row["inputs"])?
                {
                    return Ok(());
                }
            }
        }
        self.inconclusive = true;
        self.regions.push(json!({"domain":d,"method":"unproved"}));
        Ok(())
    }
    fn align(&mut self, a: &Expr, b: &Expr, d: &Domain) -> Result<()> {
        if !self.witness.is_null() {
            return Ok(());
        }
        let a = route(a, d, self.meter)?;
        let b = route(b, d, self.meter)?;
        for expr in [a, b] {
            if let Some((name, threshold)) = pending_cut(expr, d, self.meter)? {
                self.meter.charge(1 + 2 * d.len() as u64)?;
                let [lo, hi] = d[name];
                let mut child = d.clone();
                child.insert(name.clone(), [lo, threshold - 1]);
                self.align(a, b, &child)?;
                child.insert(name.clone(), [*threshold, hi]);
                return self.align(a, b, &child);
            }
        }
        self.leaf(a, b, d)
    }
}

pub(crate) fn compare(
    q: &Value,
    before: &Checked,
    after: &Checked,
    meter: &mut Meter<'_>,
) -> Result<Value> {
    let a = &before.document;
    let b = &after.document;
    if ["parameters", "parameterOrder", "bindings", "domain"]
        .iter()
        .any(|key| a[*key] != b[*key])
        || a["method"]["returnType"] != b["method"]["returnType"]
        || a["method"]["name"] != b["method"]["name"]
    {
        return Err("E_SCOPE: comparison requires exact ordered parameter signature, bindings, return type and input domain".into());
    }
    let mut report = compare_checked(q, before, after, None, meter)?;
    report["schema"] = json!("asterion.control.java.bounded-comparison/1");
    report["reference"] = pin(before);
    report["candidate"] = pin(after);
    Ok(report)
}

// The two callers enforce different provenance checks: an exact ordered
// method signature above, or a separately reconstructed acquisition below
// the same domain and verifier. Neither caller can activate a candidate.
pub(super) fn compare_checked(
    q: &Value,
    before: &Checked,
    after: &Checked,
    observed_conflict: Option<&Value>,
    meter: &mut Meter<'_>,
) -> Result<Value> {
    if before.domain != after.domain {
        return Err("E_SCOPE: differing comparison domains".into());
    }
    let memory = memory_grant(q)?;
    let mut state = Comparison {
        original: before,
        revised: after,
        budget: execution(q)?,
        meter,
        remaining_exhaustive: count(&q["semanticTarget"], "exhaustiveLimit", 64)?,
        remaining_bytes: memory as u128 / 8,
        proof_bytes: (16 << 20) + memory.saturating_sub(16 << 20) / 4,
        quotient_probes: 0,
        regions: Vec::new(),
        witness: Value::Null,
        inconclusive: false,
        evaluated: 0,
    };
    if let Some(point) = observed_conflict {
        // Do not lose a known measured discrepancy merely because random
        // samples or the symbolic probe grammar would miss an inner point.
        verifier::validate_inputs(point, &before.domain)?;
        if !state.check(point)? {
            return Err("E_VERIFY: observed conflict did not replay".into());
        }
        state.witness["probe"] = json!({"kind":"replayed_acquisition_input"});
    } else {
        state.align(&before.expr, &after.expr, &before.domain)?;
    }
    let status = if !state.witness.is_null() {
        "different"
    } else if state.inconclusive {
        "inconclusive"
    } else {
        "equivalent"
    };
    Ok(
        json!({"status":status,"equivalenceEstablished":status=="equivalent","regions":state.regions,"witness":state.witness,
        "evaluatedPairs":state.evaluated,"verifierRevision":verifier::revision(),
        "quotientProbes":state.quotient_probes, "comparisonRevision":comparison_revision(),
        "scope":"Two bounded lowered WP09 expressions, not JVM or whole-application equivalence.",
        "authorizedForActivation":false,"activationPerformed":false,"javaExecuted":false,"generalIntelligenceQualified":false}),
    )
}
