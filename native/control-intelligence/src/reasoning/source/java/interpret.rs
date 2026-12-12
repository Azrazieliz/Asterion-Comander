//! Interpret the original parsed integer method at concrete inputs. This
//! deliberately shares no interval, guard-rewriting, substitution, affine,
//! or WP09 expression code with the lowering pass. It shares the parser:
//! checking the two is therefore not a Java compiler equivalence proof.
use super::guards::{Predicate, Relation};
use super::overflow::{Observation, Overflow};
use super::{Form, Meter, Node, Op, Result, Site, Statement, Ty, SAFE};
use serde_json::{json, Value};
use std::collections::BTreeMap;

type Frame = BTreeMap<String, i64>;

fn arithmetic(op: Op, ty: Ty, left: i64, right: i64) -> Result<(&'static str, i64)> {
    // Do the concrete operations at the original widths. The admitted
    // subset cannot rely on arithmetic overflow (including unused locals).
    let (label, value) = match op {
        Op::Add => ("add", left.checked_add(right)),
        Op::Sub => ("sub", left.checked_sub(right)),
        Op::Mul => ("mul", left.checked_mul(right)),
        Op::Quot => ("quot", left.checked_div(right)),
        Op::Min => ("min", Some(left.min(right))),
        Op::Max => ("max", Some(left.max(right))),
        Op::ShiftLeft => (
            "shl",
            Some(match ty {
                Ty::Int => i64::from(
                    i32::try_from(left)
                        .map_err(|_| "E_VERIFY: shift operand width")?
                        .wrapping_shl(right as u32),
                ),
                Ty::Long => left.wrapping_shl(right as u32),
            }),
        ),
    };
    let value = value.ok_or("E_VERIFY: source arithmetic undefined")?;
    if (ty == Ty::Int && i32::try_from(value).is_err()) || value.unsigned_abs() > SAFE as u64 {
        return Err("E_VERIFY: source arithmetic outside admitted width".into());
    }
    Ok((label, value))
}

struct Interpreter<'a, 'b> {
    meter: &'a mut Meter<'b>,
    trace_bytes: Option<u64>,
    complete: bool,
    events: Vec<Value>,
    overflow: Option<Overflow>,
    widen_at: Option<usize>,
}
impl<'a, 'b> Interpreter<'a, 'b> {
    fn new(meter: &'a mut Meter<'b>) -> Self {
        Self {
            meter,
            trace_bytes: None,
            complete: true,
            events: Vec::new(),
            overflow: None,
            widen_at: None,
        }
    }
    fn record(&mut self, site: &Site, build: impl FnOnce() -> Value) {
        let Some(left) = self.trace_bytes else { return };
        if left < 4096 {
            self.complete = false;
            self.trace_bytes = None;
            return;
        }
        let mut row = build();
        row["line"] = json!(site.line);
        row["byte"] = json!(site.byte);
        let charge = 4096 + row["method"].as_str().map_or(0, |s| s.len() as u64);
        if left < charge {
            self.complete = false;
            self.trace_bytes = None;
            return;
        }
        self.trace_bytes = Some(left - charge);
        self.events.push(row);
    }
    fn value(&mut self, node: &Node, frame: &Frame) -> Result<i64> {
        self.meter.charge(1)?;
        match &node.form {
            Form::Literal(n, _) => Ok(*n),
            Form::Widen(site, operand) => {
                let value = self.value(operand, frame)?;
                self.record(
                    site,
                    || json!({"event":"cast","from":operand.ty.name(),"to":"long","value":value}),
                );
                Ok(value)
            }
            Form::Name(name) => frame
                .get(name)
                .copied()
                .ok_or_else(|| "E_VERIFY: unbound source local".into()),
            Form::Binary(op, site, a, b) => {
                let left = self.value(a, frame)?;
                let right = self.value(b, frame)?;
                let ty = if self.widen_at == Some(site.byte) {
                    if node.ty != Ty::Int || !matches!(op, Op::Add | Op::Sub | Op::Mul) {
                        return Err("E_VERIFY: invalid widened operation".into());
                    }
                    self.widen_at = None;
                    Ty::Long
                } else {
                    node.ty
                };
                let (operator, value) = match arithmetic(*op, ty, left, right) {
                    Ok(pair) => pair,
                    Err(detail) => {
                        self.overflow = Overflow::at(site, *op, ty, left, right);
                        return Err(site.locate(&detail));
                    }
                };
                self.record(site, || {
                    json!({"event":"arithmetic","operator":operator,
                    "type":ty.name(),"left":left,"right":right,"value":value})
                });
                Ok(value)
            }
            Form::Call(helper, site, args) => {
                let mut local = Frame::new();
                for ((name, _), arg) in helper.params.iter().zip(args) {
                    let value = self.value(arg, frame)?;
                    local.insert(name.clone(), value);
                }
                let value = self.run(&helper.body, local)?;
                self.record(
                    site,
                    || json!({"event":"call","method":helper.name,"value":value}),
                );
                Ok(value)
            }
        }
    }
    fn answer(&mut self, site: &Site, node: &Node, frame: &Frame) -> Result<i64> {
        let value = self.value(node, frame)?;
        self.record(site, || json!({"event":"return","value":value}));
        Ok(value)
    }
    fn test(&mut self, predicate: &Predicate, condition: &Site, frame: &Frame) -> Result<bool> {
        self.meter.charge(1)?;
        match predicate {
            Predicate::Test(relation, operator, left, right) => {
                let a = self.value(left, frame)?;
                let b = self.value(right, frame)?;
                let (comparison, taken) = match relation {
                    Relation::Eq => ("eq", a == b),
                    Relation::Ne => ("ne", a != b),
                    Relation::Lt => ("lt", a < b),
                    Relation::Le => ("le", a <= b),
                    Relation::Ge => ("ge", a >= b),
                    Relation::Gt => ("gt", a > b),
                };
                self.record(condition, || {
                    json!({"event":"guard","comparison":comparison,
                    "operatorByte":operator.byte,"operatorLine":operator.line,
                    "left":a,"right":b,"taken":taken})
                });
                Ok(taken)
            }
            Predicate::All(terms) => {
                for term in terms {
                    if !self.test(term, condition, frame)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            Predicate::Any(terms) => {
                for term in terms {
                    if self.test(term, condition, frame)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
        }
    }
    fn run(&mut self, body: &[Statement], mut frame: Frame) -> Result<i64> {
        for statement in body {
            self.meter.charge(1)?;
            match statement {
                Statement::Local(name, node) => {
                    let value = self.value(node, &frame)?;
                    frame.insert(name.clone(), value);
                }
                Statement::Return(site, node) => return self.answer(site, node, &frame),
                Statement::Guard {
                    condition,
                    returned,
                    predicate,
                    answer,
                } => {
                    if self.test(predicate, condition, &frame)? {
                        return self.answer(returned, answer, &frame);
                    }
                }
            }
        }
        Err("E_VERIFY: source interpreter reached end of method".into())
    }
}

fn arguments(bindings: &Value, inputs: &Value, meter: &mut Meter<'_>) -> Result<Frame> {
    let mut args = Frame::new();
    for record in [bindings, inputs] {
        for (name, value) in record
            .as_object()
            .ok_or("E_VERIFY: missing argument record")?
        {
            meter.charge(1)?;
            let n = value.as_i64().ok_or("E_VERIFY: noninteger argument")?;
            if args.insert(name.clone(), n).is_some() {
                return Err("E_VERIFY: duplicate source argument".into());
            }
        }
    }
    Ok(args)
}
pub(super) fn observe(
    body: &[Statement],
    bindings: &Value,
    inputs: &Value,
    meter: &mut Meter<'_>,
) -> Result<Observation> {
    let args = arguments(bindings, inputs, meter)?;
    let mut vm = Interpreter::new(meter);
    match vm.run(body, args) {
        Ok(n) => Ok(Observation::Returned(n)),
        Err(err) if err.starts_with("E_VERIFY:") => Ok(vm
            .overflow
            .map_or(Observation::Unavailable, Observation::Overflow)),
        Err(err) => Err(err),
    }
}
// Replay the original syntax, not the rewritten one. Widen precisely the
// observed operation and require the selected site to be reached.
pub(super) fn widened(
    body: &[Statement],
    bindings: &Value,
    inputs: &Value,
    byte: usize,
    meter: &mut Meter<'_>,
) -> Result<i64> {
    let args = arguments(bindings, inputs, meter)?;
    let mut vm = Interpreter::new(meter);
    vm.widen_at = Some(byte);
    let n = vm.run(body, args)?;
    if vm.widen_at.is_some() {
        return Err("E_VERIFY: widened operation not reached".into());
    }
    Ok(n)
}
pub(super) fn verify(
    body: &[Statement],
    document: &mut Value,
    meter: &mut Meter<'_>,
) -> Result<()> {
    let bindings = document["bindings"].clone();
    let rows = document["checks"]
        .as_array_mut()
        .ok_or("E_VERIFY: missing lowered checks")?;
    let count = rows.len();
    let mut vm = Interpreter::new(meter);
    for row in rows {
        let args = arguments(&bindings, &row["inputs"], vm.meter)?;
        let result = vm.run(body, args)?;
        if row["actual"] != result {
            return Err("E_VERIFY: source interpretation disagrees with lowered package".into());
        }
        row["sourceInterpreter"] = json!(result);
    }
    document["sourceCheckedInputs"] = json!(count);
    document["verification"]=json!("Original integer syntax, lowered host evaluator and WP09 execution agree on the reported inputs; not a JVM proof.");
    Ok(())
}
pub(super) fn trace(
    body: &[Statement],
    bindings: &Value,
    inputs: &Value,
    meter: &mut Meter<'_>,
    bytes: u64,
) -> Result<Value> {
    let args = arguments(bindings, inputs, meter)?;
    let mut vm = Interpreter::new(meter);
    vm.trace_bytes = Some(bytes);
    let result = vm.run(body, args)?;
    Ok(
        json!({"result":result,"events":vm.events,"complete":vm.complete,
        "origin":"native interpreter of the original restricted Java syntax; not a JVM trace"}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;
    #[test]
    fn inconsistent_lowered_receipt_is_not_reported_as_verified() {
        let cancel = AtomicBool::new(false);
        let mut meter = Meter::new(1000, &cancel).unwrap();
        let body = vec![Statement::Return(
            Site { line: 1, byte: 5 },
            Node::literal(7, Ty::Int, None),
        )];
        let mut document =
            json!({"bindings":{},"checks":[{"inputs":{"x":1},"actual":8,"verified":true}]});
        assert!(verify(&body, &mut document, &mut meter)
            .unwrap_err()
            .starts_with("E_VERIFY"));
        let partial = trace(&body, &json!({}), &json!({"x":1}), &mut meter, 1).unwrap();
        assert_eq!(partial["result"], 7);
        assert_eq!(partial["complete"], false);
        assert_eq!(partial["events"], json!([]));
    }
}
