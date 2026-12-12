//! Two separate mechanisms for comparison only. Structural substitution
//! proves an identity over all values of shared quotient terms. Boundary
//! probes can disprove a claim but can never establish equivalence.
use super::super::{admit_source_memory, affine, hash};
use super::{verifier, Comparison, Domain, Expr, Meter, Result};
use num_traits::ToPrimitive;
use serde_json::{json, Value};
use std::collections::BTreeSet;

const MAX_ATOMS: usize = 8;
const MAX_TRANSITIONS: usize = 128;

fn name(slot: usize) -> String {
    // Not a legal source input, never submitted to the WP09 compiler.
    format!("@quotient:{slot}")
}

fn lift(
    expr: &mut Expr,
    atoms: &mut Vec<Expr>,
    reference: bool,
    seen: &mut u16,
    meter: &mut Meter<'_>,
) -> Result<bool> {
    meter.charge(1)?;
    match expr {
        Expr::Quot { .. } => {
            // Equality is structural on the entire checked term, including
            // the numerator, order of nested operations and exact divisor.
            // Neither a digest nor agreement on sampled inputs is sufficient.
            let nodes = expr.nodes();
            let mut slot = atoms.len();
            for (i, known) in atoms.iter().enumerate() {
                meter.charge(nodes)?;
                if known == expr {
                    slot = i;
                    break;
                }
            }
            if slot == atoms.len() && (!reference || slot >= MAX_ATOMS) {
                return Ok(false);
            }
            let old = std::mem::replace(expr, Expr::Input { name: name(slot) });
            if slot == atoms.len() {
                atoms.push(old)
            }
            *seen |= 1u16 << slot;
            Ok(true)
        }
        Expr::Input { .. } | Expr::Const { .. } => Ok(true),
        Expr::IfLt { .. } => Ok(false),
        Expr::Add { args } | Expr::Sub { args } | Expr::Mul { args } => {
            Ok(lift(&mut args[0], atoms, reference, seen, meter)?
                && lift(&mut args[1], atoms, reference, seen, meter)?)
        }
    }
}

/// If P(x,t) and Q(x,t) agree as integer polynomials for arbitrary fresh
/// variables t, they agree when each t is bound to the same well-defined
/// (possibly dependent) integer quotient in both source expressions.
pub(super) fn proof(
    mut a: Expr,
    mut b: Expr,
    d: &Domain,
    meter: &mut Meter<'_>,
    bytes: u64,
) -> Result<Option<Value>> {
    let mut atoms = Vec::new();
    let (mut left, mut right) = (0, 0);
    if !lift(&mut a, &mut atoms, true, &mut left, meter)?
        || atoms.is_empty()
        || !lift(&mut b, &mut atoms, false, &mut right, meter)?
        || left != right
    {
        return Ok(None);
    }
    let mut expanded = d.clone();
    let mut evidence = Vec::new();
    for (i, atom) in atoms.iter().enumerate() {
        let range = match verifier::safe_domain(atom, d, meter) {
            Ok((lo, hi)) => [
                lo.to_i64().ok_or("E_VERIFY: quotient lower bound")?,
                hi.to_i64().ok_or("E_VERIFY: quotient upper bound")?,
            ],
            Err(e) if e.starts_with("E_DOMAIN:") || e.starts_with("E_UNSUPPORTED:") => {
                return Ok(None)
            }
            Err(e) => return Err(e),
        };
        let variable = name(i);
        if expanded.insert(variable.clone(), range).is_some() {
            return Err("E_SCOPE: quotient placeholder collision".into());
        }
        let encoded =
            serde_json::to_vec(atom).map_err(|e| format!("E_VERIFY: quotient encoding: {e}"))?;
        evidence.push(json!({"variable":variable,"expressionSha256":hash(&encoded),"range":range}));
    }
    // A quotient such as 0 / d can contribute a variable instead of a
    // zero polynomial. Re-admit both enlarged proofs before normalization.
    admit_source_memory(&a, &expanded, 1, bytes, meter)?;
    admit_source_memory(&b, &expanded, 1, bytes, meter)?;
    match verifier::equivalent(&a, &b, &expanded, meter) {
        Ok(p) => Ok(Some(
            json!({"domain":d,"method":"exact_identity_over_shared_truncated_quotients",
             "divisionSemantics":"truncation_toward_zero","atoms":evidence,
             "normalFormSha256":p["normalFormSha256"]}),
        )),
        // Independent atom ranges may lose a correlation. Never promote
        // missing range evidence to a positive or negative verdict.
        Err(e)
            if e.starts_with("E_PROOF:")
                || e.starts_with("E_UNSUPPORTED:")
                || e.starts_with("E_DOMAIN:") =>
        {
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

type Probes<'a> = BTreeSet<(&'a str, i64)>;

fn add_transitions<'a>(
    numerator: &'a Expr,
    divisor: i64,
    d: &Domain,
    meter: &mut Meter<'_>,
    probes: &mut Probes<'a>,
) -> Result<()> {
    let (name, [start, end]) = match affine::endpoints(numerator, d, meter) {
        Ok((Some(name), v)) => (name, v),
        Ok((None, _)) => return Ok(()),
        Err(e) if e.starts_with("E_UNSUPPORTED:") => return Ok(()),
        Err(e) => return Err(e),
    };
    let [lo, hi] = d[name].map(i128::from);
    let divisor = i128::from(divisor);
    if divisor <= 0 {
        return Err("E_VERIFY: nonpositive quotient in checked comparison".into());
    }
    if start / divisor == end / divisor {
        return Ok(());
    }
    if hi <= lo || (end - start) % (hi - lo) != 0 {
        return Err("E_VERIFY: inconsistent affine quotient axis".into());
    }
    let slope = (end - start) / (hi - lo);
    // Multiplying by the slope sign turns either live direction into a
    // nondecreasing sequence. Integer division here truncates toward zero.
    let score = |x: i128| ((start + slope * (x - lo)) / divisor) * slope.signum();
    let (first, last) = (score(lo), score(hi));
    // First and last transitions, and the two edges of the zero plateau.
    // Bisect over integer input indices, not over rounded floating roots.
    for target in BTreeSet::from([first + 1, last, 0, 1]) {
        if target <= first || target > last || probes.len() + 2 > MAX_TRANSITIONS {
            continue;
        }
        let (mut a, mut b) = (lo, hi);
        while b - a > 1 {
            meter.charge(1)?;
            let m = a + (b - a) / 2;
            if score(m) < target {
                a = m
            } else {
                b = m
            }
        }
        probes.insert((name, a as i64));
        probes.insert((name, b as i64));
    }
    Ok(())
}

fn collect<'a>(
    expr: &'a Expr,
    d: &Domain,
    meter: &mut Meter<'_>,
    probes: &mut Probes<'a>,
) -> Result<()> {
    meter.charge(1)?;
    if probes.len() >= MAX_TRANSITIONS {
        return Ok(());
    }
    if let Expr::Quot { args } = expr {
        if let Expr::Const { value } = args[1].as_ref() {
            add_transitions(&args[0], *value, d, meter, probes)?;
        }
    }
    match expr {
        // Leading guards have already been aligned and removed. An
        // embedded guard would need its own narrower child domains.
        Expr::Input { .. } | Expr::Const { .. } | Expr::IfLt { .. } => Ok(()),
        Expr::Add { args } | Expr::Sub { args } | Expr::Mul { args } | Expr::Quot { args } => {
            collect(&args[0], d, meter, probes)?;
            collect(&args[1], d, meter, probes)
        }
    }
}

impl Comparison<'_, '_> {
    pub(super) fn check_quotient_transitions(
        &mut self,
        a: &Expr,
        b: &Expr,
        d: &Domain,
    ) -> Result<bool> {
        let mut probes = BTreeSet::new();
        for program in [a, b] {
            collect(program, d, self.meter, &mut probes)?;
        }
        for (name, x) in probes {
            for mode in 0..if d.len() > 1 { 3 } else { 1 } {
                self.meter.charge(1 + d.len() as u64)?;
                let mut point = json!({});
                for (key, &[lo, hi]) in d {
                    let n = if key == name {
                        x
                    } else {
                        match mode {
                            0 => 0i64.clamp(lo, hi),
                            1 => lo,
                            _ => hi,
                        }
                    };
                    point[key] = json!(n);
                }
                self.quotient_probes += 1;
                if self.check(&point)? {
                    self.witness["probe"] =
                        json!({"kind":"affine_integer_quotient_boundary","axis":name,"value":x});
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}
