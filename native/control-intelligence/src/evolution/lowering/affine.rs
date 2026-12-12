//! Structural affine projection shared by guard lowering and deterministic
//! differential checks. An unsupported tree never supplies sampled bounds.
use super::{Domain, Expr, Meter};
type Result<T> = std::result::Result<T, String>;

pub(crate) fn axis<'a>(a: Option<&'a str>, b: Option<&'a str>) -> Result<Option<&'a str>> {
    if a.is_some() && b.is_some() && a != b {
        return Err("E_UNSUPPORTED: comparison spans different dynamic axes".into());
    }
    Ok(a.or(b))
}

pub(crate) fn endpoints<'a>(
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
                _ => return Err("E_UNSUPPORTED: nonlinear comparison operand".into()),
            };
            Ok((name, ends))
        }
        _ => Err("E_UNSUPPORTED: comparison requires univariate affine operands".into()),
    }
}
