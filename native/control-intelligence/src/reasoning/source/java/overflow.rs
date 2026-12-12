//! Range admission is intentionally conservative. Only an independently
//! interpreted, reachable operation can turn it into an overflow witness.
//! Diagnostic mode never executes Java or admits the rejected program.
use super::{interpret, Domain, Meter, Op, Result, Site, Statement, Ty};
use serde_json::{json, Value};

pub(super) struct Failure {
    pub domain: Domain,
    pub byte: usize,
    pub line: usize,
}
pub(super) enum Observation {
    Returned(i64),
    Overflow(Overflow),
    Unavailable,
}
pub(super) struct Overflow {
    pub(super) byte: usize,
    left: i32,
    right: i32,
    operator: &'static str,
    exact: i64,
    wrapped: i32,
}
impl Overflow {
    pub(super) fn at(site: &Site, op: Op, ty: Ty, left: i64, right: i64) -> Option<Self> {
        if ty != Ty::Int {
            return None;
        }
        let (a, b) = (i32::try_from(left).ok()?, i32::try_from(right).ok()?);
        // Every combination of two signed 32-bit operands fits a signed
        // 64-bit product, including MIN_VALUE squared.
        let (operator, exact, wrapped) = match op {
            Op::Add => ("add", left + right, a.wrapping_add(b)),
            Op::Sub => ("sub", left - right, a.wrapping_sub(b)),
            Op::Mul => ("mul", left * right, a.wrapping_mul(b)),
            _ => return None,
        };
        (i32::try_from(exact).is_err()).then_some(Self {
            byte: site.byte,
            left: a,
            right: b,
            operator,
            exact,
            wrapped,
        })
    }
}

struct Search<'a, 'b, 'c> {
    site: usize,
    body: &'a [Statement],
    bindings: &'a Value,
    meter: &'b mut Meter<'c>,
    attempts: usize,
}
impl Search<'_, '_, '_> {
    fn run(&mut self, point: &Value) -> Result<Observation> {
        self.attempts += 1;
        match interpret::observe(self.body, self.bindings, point, self.meter)? {
            Observation::Overflow(v) if v.byte != self.site => Ok(Observation::Unavailable),
            other => Ok(other),
        }
    }
    // Never assume a monotone fault condition. Maintain one observed
    // normal return and one observed overflow, replacing an endpoint only
    // after a fresh interpretation. A neighbor is not a global minimum.
    fn adjacent(
        &mut self,
        mut good: Value,
        mut returned: i64,
        bad: &mut Value,
        fault: &mut Overflow,
    ) -> Result<Value> {
        let different = good
            .as_object()
            .ok_or("E_VERIFY: invalid overflow input")?
            .keys()
            .filter(|name| good[*name] != bad[*name])
            .take(9)
            .cloned()
            .collect::<Vec<_>>();
        // Walk between two known points one coordinate at a time. At
        // the first observed change, the remaining axes are identical.
        // Do not infer independence from a variable name or endpoint.
        if different.is_empty() || different.len() > 8 {
            return Ok(Value::Null);
        }
        let mut axis = &different[different.len() - 1];
        for key in &different[..different.len() - 1] {
            let mut probe = good.clone();
            probe[key] = bad[key].clone();
            match self.run(&probe)? {
                Observation::Returned(value) => {
                    good = probe;
                    returned = value;
                }
                Observation::Overflow(event) => {
                    *bad = probe;
                    *fault = event;
                    axis = key;
                    break;
                }
                Observation::Unavailable => return Ok(Value::Null),
            }
        }
        let mut a = good[axis].as_i64().ok_or("E_VERIFY: noninteger neighbor")?;
        let mut b = bad[axis]
            .as_i64()
            .ok_or("E_VERIFY: noninteger failing input")?;
        while a.abs_diff(b) > 1 {
            let m = a + (b - a) / 2;
            let mut probe = good.clone();
            probe[axis] = json!(m);
            match self.run(&probe)? {
                Observation::Returned(value) => {
                    a = m;
                    good = probe;
                    returned = value;
                }
                Observation::Overflow(event) => {
                    b = m;
                    *bad = probe;
                    *fault = event;
                }
                Observation::Unavailable => return Ok(Value::Null),
            }
        }
        Ok(json!({"axis":axis,"inputs":good,"returned":returned}))
    }
}

impl Failure {
    pub(super) fn replay(
        &self,
        source: &str,
        body: &[Statement],
        bindings: &Value,
        meter: &mut Meter<'_>,
    ) -> Result<Value> {
        let mut search = Search {
            body,
            site: self.byte,
            bindings,
            meter,
            attempts: 0,
        };
        let mut good = None;
        let mut bad = None;
        // A bounded deterministic search of the exact box where the
        // failing statement is live. Opposed corners catch subtraction.
        for mode in 0..5 {
            let mut inputs = json!({});
            for (i, (name, &[lo, hi])) in self.domain.iter().enumerate() {
                let x = match mode {
                    0 => 0i64.clamp(lo, hi),
                    1 => lo,
                    2 => hi,
                    _ if i % 2 == mode % 2 => hi,
                    _ => lo,
                };
                inputs[name] = json!(x);
            }
            match search.run(&inputs)? {
                Observation::Returned(n) if good.is_none() => good = Some((inputs, n)),
                Observation::Overflow(event) if bad.is_none() => bad = Some((inputs, event)),
                _ => (),
            }
            if bad.is_some() && good.is_some() {
                break;
            }
        }
        let mut witness = Value::Null;
        if let Some((mut point, mut event)) = bad {
            let neighbor = if let Some((anchor, value)) = good {
                search.adjacent(anchor, value, &mut point, &mut event)?
            } else {
                Value::Null
            };
            // For +,-,* the parser records either the operator token or
            // the start of the corresponding java.lang.Math exact call.
            let exact_call = source
                .get(self.byte..)
                .ok_or("E_VERIFY: invalid integer operator site")?
                .starts_with("Math");
            witness = json!({"inputs":point,"line":self.line,"byte":self.byte,
                "operator":event.operator,"type":"int","left":event.left,"right":event.right,
                "mathematicalInteger":event.exact.to_string(),
                "effect":if exact_call{"ArithmeticException"}else{"wrapped_int"},
                "wrappedValue":(!exact_call).then_some(event.wrapped),
                "safeNeighbor":neighbor,"scope":"first failing operation, not a method return"});
        }
        Ok(
            json!({"outcome":if witness.is_null(){"not_established"}else{"observed"},
            "liveDomain":self.domain,"witness":witness,"sourceInterpretations":search.attempts}),
        )
    }
}
