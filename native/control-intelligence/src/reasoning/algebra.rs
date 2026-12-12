use super::{array, cancelled, field};
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Zero};
use serde_json::{json, Value};
use std::{str::FromStr, sync::atomic::AtomicBool};
type Q = BigRational;

fn rational(value: &Value) -> Result<Q, String> {
    let raw = if let Some(s) = value.as_str() {
        s.to_owned()
    } else if value.as_i64().is_some() || value.as_u64().is_some() {
        value.to_string()
    } else {
        return Err("E_TYPE: exact values must be integer JSON numbers or rational strings".into());
    };
    let (a, b) = raw.split_once('/').unwrap_or((&raw, "1"));
    let n = BigInt::from_str(a.trim()).map_err(|_| "E_TYPE: invalid rational numerator")?;
    let d = BigInt::from_str(b.trim()).map_err(|_| "E_TYPE: invalid rational denominator")?;
    if d.is_zero() {
        return Err("E_ARITHMETIC: zero denominator".into());
    }
    Ok(Q::new(n, d))
}
fn encoded(q: &Q) -> Value {
    json!(if q.denom() == &BigInt::one() {
        q.numer().to_string()
    } else {
        format!("{}/{}", q.numer(), q.denom())
    })
}
fn vector(v: &[Q]) -> Value {
    Value::Array(v.iter().map(encoded).collect())
}
fn matrix(v: &[Vec<Q>]) -> Value {
    Value::Array(v.iter().map(|r| vector(r)).collect())
}

/// Gaussian elimination records left multiplication as a second exact matrix.
/// A separate pass checks the resulting equations against the original input.
pub(super) fn solve(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    let a0 = array(request, "matrix")?
        .iter()
        .map(|row| {
            row.as_array()
                .ok_or("E_INPUT: matrix row must be an array".to_owned())?
                .iter()
                .map(rational)
                .collect::<Result<Vec<_>, _>>()
        })
        .collect::<Result<Vec<_>, _>>()?;
    let b0 = array(request, "rhs")?
        .iter()
        .map(rational)
        .collect::<Result<Vec<_>, _>>()?;
    let m = a0.len();
    let n = if let Some(row) = a0.first() {
        row.len()
    } else {
        request
            .get("variables")
            .and_then(Value::as_u64)
            .unwrap_or(0) as usize
    };
    if b0.len() != m || a0.iter().any(|r| r.len() != n) {
        return Err("E_SHAPE: rectangular matrix and one rhs per row required".into());
    }
    if let Some(grant) = request.get("memory_bytes").and_then(Value::as_u64) {
        let resident = (m as u128 * n as u128 * 2 + m as u128 * m as u128 + m as u128 * 3) * 256;
        if resident > grant as u128 {
            return Err(format!("E_RESOURCE: estimated exact matrix working set {resident} exceeds host memory grant {grant}"));
        }
    }
    let mut a = a0.clone();
    let mut b = b0.clone();
    let mut certificate = vec![vec![Q::zero(); m]; m];
    for (i, row) in certificate.iter_mut().enumerate() {
        row[i] = Q::one()
    }
    let mut pivots = Vec::new();
    let mut rank = 0;
    let mut operations = Vec::new();
    for col in 0..n {
        cancelled(cancel)?;
        let Some(p) = (rank..m).find(|&r| !a[r][col].is_zero()) else {
            continue;
        };
        if p != rank {
            a.swap(p, rank);
            b.swap(p, rank);
            certificate.swap(p, rank);
            operations.push(json!({"op":"swap","a":rank,"b":p}));
        }
        let pivot = a[rank][col].clone();
        for x in &mut a[rank] {
            *x /= pivot.clone()
        }
        b[rank] /= pivot.clone();
        for x in &mut certificate[rank] {
            *x /= pivot.clone()
        }
        operations.push(json!({"op":"scale","row":rank,"factor":encoded(&(Q::one()/pivot))}));
        for r in 0..m {
            cancelled(cancel)?;
            if r == rank || a[r][col].is_zero() {
                continue;
            }
            let factor = a[r][col].clone();
            for c in 0..n {
                let q = &a[rank][c] * &factor;
                a[r][c] -= q;
            }
            let q = &b[rank] * &factor;
            b[r] -= q;
            for c in 0..m {
                let q = &certificate[rank][c] * &factor;
                certificate[r][c] -= q;
            }
            operations
                .push(json!({"op":"add_multiple","to":r,"from":rank,"factor":encoded(&-factor)}));
        }
        pivots.push(col);
        rank += 1;
        if rank == m {
            break;
        }
    }
    // Independent check, not trust in the solver's row-operation record.
    for r in 0..m {
        cancelled(cancel)?;
        for c in 0..n {
            let derived = (0..m).fold(Q::zero(), |sum, i| sum + &certificate[r][i] * &a0[i][c]);
            if derived != a[r][c] {
                return Err("E_VERIFY: row certificate does not reproduce matrix".into());
            }
        }
        let derived = (0..m).fold(Q::zero(), |sum, i| sum + &certificate[r][i] * &b0[i]);
        if derived != b[r] {
            return Err("E_VERIFY: row certificate does not reproduce rhs".into());
        }
    }
    if let Some(r) = (0..m).find(|&r| a[r].iter().all(Zero::is_zero) && !b[r].is_zero()) {
        return Ok(
            json!({"schema":"asterion.control.exact-linear-result/1","status":"inconsistent","rank":rank,"variables":n,
            "certificate":{"row_combination":vector(&certificate[r]),"zero_left":vector(&a[r]),"nonzero_right":encoded(&b[r])},
            "verification":{"certificate_recomputed":true},"row_operations":operations}),
        );
    }
    let free = (0..n).filter(|c| !pivots.contains(c)).collect::<Vec<_>>();
    let mut particular = vec![Q::zero(); n];
    for (r, &c) in pivots.iter().enumerate() {
        particular[c] = b[r].clone();
    }
    let mut basis = Vec::new();
    for &f in &free {
        let mut v = vec![Q::zero(); n];
        v[f] = Q::one();
        for (r, &c) in pivots.iter().enumerate() {
            v[c] = -a[r][f].clone();
        }
        basis.push(v);
    }
    let residuals = a0
        .iter()
        .zip(&b0)
        .map(|(row, target)| {
            row.iter()
                .zip(&particular)
                .fold(Q::zero(), |s, (a, x)| s + a * x)
                - target
        })
        .collect::<Vec<_>>();
    if residuals.iter().any(|r| !r.is_zero()) {
        return Err("E_VERIFY: solution residual".into());
    }
    for v in &basis {
        if a0.iter().any(|row| {
            !row.iter()
                .zip(v)
                .fold(Q::zero(), |s, (a, x)| s + a * x)
                .is_zero()
        }) {
            return Err("E_VERIFY: invalid nullspace basis".into());
        }
    }
    let names = if let Some(v) = request.get("names") {
        let names = v.as_array().ok_or("E_TYPE: names must be an array")?;
        if names.len() != n || names.iter().any(|v| !v.is_string()) {
            return Err("E_SHAPE: names must match variables".into());
        }
        names.clone()
    } else {
        (0..n).map(|i| json!(format!("x{i}"))).collect()
    };
    Ok(
        json!({"schema":"asterion.control.exact-linear-result/1","status":if free.is_empty(){"unique"}else{"underdetermined"},
        "rank":rank,"variables":n,"names":names,"particular":vector(&particular),"nullspace":matrix(&basis),"free_columns":free,
        "rref":matrix(&a),"rhs":vector(&b),"row_operations":operations,
        "verification":{"certificate_recomputed":true,"original_residuals":vector(&residuals),"nullspace_recomputed":true}}),
    )
}
pub(super) fn fit_coefficients(
    matrix: &[Vec<Value>],
    rhs: &[Value],
    cancel: &AtomicBool,
    memory: Option<u64>,
) -> Result<Option<Vec<Value>>, String> {
    let mut request = json!({"matrix":matrix,"rhs":rhs});
    if let Some(grant) = memory {
        request["memory_bytes"] = json!(grant);
    }
    let result = solve(&request, cancel)?;
    if result["status"] == "inconsistent" {
        Ok(None)
    } else {
        Ok(Some(
            field(&result, "particular")?
                .as_array()
                .ok_or("E_VERIFY")?
                .clone(),
        ))
    }
}

pub(super) struct AffineFit {
    pub coefficients: Vec<Value>,
    // IDs of the original independent observations (not the reduced rows).
    pub pivots: Vec<usize>,
}

/// A split search asks about many overlapping subsets of the observations.
/// Keep just a basis of feature rows, not a row-by-row certificate for every
/// subset. A leaf must determine *all* coefficients, including the intercept.
/// The emitted source is separately replayed on every original observation.
pub(super) fn unique_affine(
    rows: &[usize],
    samples: &[(&Vec<i64>, &Value)],
    cancel: &AtomicBool,
) -> Result<Option<AffineFit>, String> {
    let width = samples[rows[0]].0.len() + 1;
    let mut basis = vec![None::<Vec<Q>>; width];
    let mut pivots = Vec::with_capacity(width);
    for &id in rows {
        cancelled(cancel)?;
        let (x, y) = samples[id];
        let mut row = Vec::with_capacity(width + 1);
        row.push(Q::one());
        row.extend(x.iter().map(|&v| Q::from_integer(v.into())));
        row.push(rational(y)?);
        // Keep the basis reduced even when a pivot arrives out of order.
        for (col, pivot) in basis.iter().enumerate() {
            if let Some(pivot) = pivot {
                let scale = row[col].clone();
                if !scale.is_zero() {
                    for (cell, source) in row.iter_mut().zip(pivot) {
                        *cell -= source * &scale;
                    }
                }
            }
        }
        let Some(col) = row[..width].iter().position(|v| !v.is_zero()) else {
            if !row[width].is_zero() {
                return Ok(None);
            }
            continue;
        };
        let scale = row[col].clone();
        for cell in &mut row {
            *cell /= &scale;
        }
        for previous in basis.iter_mut().flatten() {
            let scale = previous[col].clone();
            for (cell, source) in previous.iter_mut().zip(&row) {
                *cell -= source * &scale;
            }
        }
        pivots.push(id);
        basis[col] = Some(row);
    }
    Ok(basis
        .into_iter()
        .map(|row| row.map(|r| encoded(&r[width])))
        .collect::<Option<Vec<Value>>>()
        .map(|coefficients| AffineFit {
            coefficients,
            pivots,
        }))
}
