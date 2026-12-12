//! Exact affine ordering over one integer axis. Endpoints establish a
//! crossing only *after* structural proof that both expressions are affine.
use super::{Domain, Evaluated, Expr, Meter, Result, MAX_DEPTH};

fn axis<'a>(a: Option<&'a str>, b: Option<&'a str>) -> Result<Option<&'a str>> {
    if a.is_some() && b.is_some() && a != b {
        return Err("E_UNSUPPORTED: min/max compares different dynamic axes".into());
    }
    Ok(a.or(b))
}

fn endpoints<'a>(
    expr: &'a Expr,
    domain: &Domain,
    meter: &mut Meter<'_>,
) -> Result<(Option<&'a str>, [i128; 2])> {
    meter.charge(1)?;
    match expr {
        Expr::Const { value } => Ok((None, [i128::from(*value); 2])),
        Expr::Input { name } => Ok((Some(name), domain[name].map(i128::from))),
        Expr::Add { args } | Expr::Sub { args } | Expr::Mul { args } => {
            let (left, a) = endpoints(&args[0], domain, meter)?;
            let (right, b) = endpoints(&args[1], domain, meter)?;
            let name = axis(left, right)?;
            // Each operand and intermediate was admitted in Java/WP09
            // integer range before projection. Products fit in i128.
            let ends = match expr {
                Expr::Add { .. } => [a[0] + b[0], a[1] + b[1]],
                Expr::Sub { .. } => [a[0] - b[0], a[1] - b[1]],
                _ if left.is_none() || right.is_none() => [a[0] * b[0], a[1] * b[1]],
                _ => return Err("E_UNSUPPORTED: nonlinear min/max operand".into()),
            };
            Ok((name, ends))
        }
        _ => Err("E_UNSUPPORTED: extrema require univariate affine operands".into()),
    }
}

/// Arguments have both been evaluated and range-checked, even if an operand
/// never wins. Equality chooses the first argument deterministically.
pub(super) fn choose(
    a: Evaluated,
    b: Evaluated,
    maximum: bool,
    domain: &Domain,
    meter: &mut Meter<'_>,
) -> Result<Evaluated> {
    let (left, first) = endpoints(&a.expr, domain, meter)?;
    let (right, second) = endpoints(&b.expr, domain, meter)?;
    let name = axis(left, right)?;
    let score = |i: usize| {
        if maximum {
            first[i] - second[i]
        } else {
            second[i] - first[i]
        }
    };
    let (start, end) = (score(0), score(1));
    if (start >= 0) == (end >= 0) {
        return Ok(if start >= 0 { a } else { b });
    }
    let name = name
        .ok_or("E_VERIFY: constant expressions cannot cross")?
        .to_owned();
    let [lo, hi] = domain[&name].map(i128::from);
    if hi <= lo || (end - start) % (hi - lo) != 0 {
        return Err("E_VERIFY: invalid integer affine interval".into());
    }
    let slope = (end - start) / (hi - lo);
    // Find the first integer that chooses the other operand, without
    // floating-point roots or rounding to the wrong side of an exact tie.
    let cut = if start >= 0 {
        lo + 1 + start / (-slope)
    } else {
        lo + 1 + (-start - 1) / slope
    };
    if cut <= lo || cut > hi {
        return Err("E_VERIFY: crossing outside live input interval".into());
    }
    let depth = 1 + a.depth.max(b.depth);
    if depth > MAX_DEPTH {
        return Err("E_RESOURCE: extrema expression depth".into());
    }
    let extent = std::array::from_fn(|i| {
        if maximum {
            a.extent[i].max(b.extent[i])
        } else {
            a.extent[i].min(b.extent[i])
        }
    });
    let (first, second) = if start >= 0 {
        (a.expr, b.expr)
    } else {
        (b.expr, a.expr)
    };
    Ok(Evaluated {
        expr: Expr::IfLt {
            name,
            threshold: cut as i64,
            args: [Box::new(first), Box::new(second)],
        },
        extent,
        depth,
    })
}
