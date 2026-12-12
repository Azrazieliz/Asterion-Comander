//! Exact comparison of checked integer polynomial leaves on a finite box.
//! This is a read-only proof rule. It does not relax evolution verification.
//!
//! For each axis use its entire domain, or more distinct integer inputs than
//! the degree of the difference in that axis. Fix the others at grid values:
//! equality then extends to the whole first axis by exhaustion or the
//! univariate root bound. Repeat one axis at a time. This argument requires
//! the Cartesian product, not diagonal samples, truncation or a fitted curve.
use super::{Comparison, Domain, Expr, Meter, Result};
use serde_json::json;
use sha2::{Digest, Sha256};

// Conservative coordinate degree. Work on one axis at a time so memory
// does not grow with the number of expanded polynomial terms.
fn degree(e: &Expr, axis: &str, meter: &mut Meter<'_>) -> Result<Option<usize>> {
    meter.charge(1)?;
    let args = match e {
        Expr::Const { .. } => return Ok(Some(0)),
        Expr::Input { name } => return Ok(Some(usize::from(name == axis))),
        Expr::Add { args } | Expr::Sub { args } | Expr::Mul { args } => args,
        Expr::Quot { .. } | Expr::IfLt { .. } => return Ok(None),
    };
    let Some(left) = degree(&args[0], axis, meter)? else {
        return Ok(None);
    };
    let Some(right) = degree(&args[1], axis, meter)? else {
        return Ok(None);
    };
    Ok(Some(if matches!(e, Expr::Mul { .. }) {
        left.checked_add(right)
            .ok_or("E_RESOURCE: polynomial degree overflow")?
    } else {
        left.max(right)
    }))
}

impl Comparison<'_, '_> {
    /// False means no certificate or verdict here: leave fallback probes
    /// available. Do not start a partial grid, nor reserve an extra budget.
    pub(super) fn polynomial_grid(&mut self, a: &Expr, b: &Expr, region: &Domain) -> Result<bool> {
        if self.remaining_exhaustive == 0 {
            return Ok(false);
        }
        let mut grid = Domain::new();
        let mut degrees = json!({});
        let mut count = 1usize;
        for (name, &[lo, hi]) in region {
            let Some(left) = degree(a, name, self.meter)? else {
                return Ok(false);
            };
            let Some(right) = degree(b, name, self.meter)? else {
                return Ok(false);
            };
            let degree = left.max(right);
            let width = (degree as u128 + 1).min((hi - lo + 1) as u128);
            let Some(product) = usize::try_from(width)
                .ok()
                .and_then(|n| count.checked_mul(n))
                .filter(|&n| n <= self.remaining_exhaustive)
            else {
                return Ok(false);
            };
            count = product;
            degrees[name] = json!(degree);
            grid.insert(name.clone(), [lo, lo + (width as i64 - 1)]);
        }
        self.remaining_exhaustive -= count;
        let mut values = grid.values().map(|bounds| bounds[0]).collect::<Vec<_>>();
        let mut digest = Sha256::new();
        for index in 0..count {
            self.meter.charge(1 + grid.len() as u64)?;
            let mut point = json!({});
            for (name, &value) in grid.keys().zip(&values) {
                point[name] = json!(value);
                digest.update(value.to_be_bytes());
            }
            let Some(result) = self.pair(&point, true)? else {
                self.witness["probe"] = json!({"kind":"bounded_polynomial_grid","index":index,
                    "degreeBounds":degrees,"grid":grid});
                return Ok(true);
            };
            digest.update(result.to_be_bytes());
            for (n, &[lo, hi]) in values.iter_mut().zip(grid.values()) {
                if *n < hi {
                    *n += 1;
                    break;
                }
                *n = lo;
            }
        }
        self.regions.push(json!({"domain":region,"method":"exact_bounded_integer_polynomial_grid",
            "degreeBounds":degrees,"grid":grid,"inputOrder":grid.keys().collect::<Vec<_>>(),
            "checkedInputs":count,"bothPackagesReplayed":true,"rowsSha256":format!("{:x}",digest.finalize()),
            "encoding":"Signed big-endian i64 inputs then agreed result per row. First input varies fastest.",
            "criterion":"Each integer axis exhausted or tested above its degree bound, in full Cartesian product."}));
        Ok(true)
    }
}
