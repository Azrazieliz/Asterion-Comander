//! Optional read-only repair experiment for an observed int overflow.
//! The sole candidate edit is an L suffix on a direct decimal operand.
//! Never change an input file, execute its Java, or activate a candidate.
use super::super::{pairs, symbols, tokens};
use super::{
    admit, hash, interpret, lower, memory, overflow::Observation, Assessment, Domain, Form, Meter,
    Node, Op, Result, Statement, Ty, Unit,
};
use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;

pub(super) struct Request<'a> {
    pub q: &'a Value,
    pub source: &'a str,
    pub body: &'a [Statement],
    pub returns: Ty,
    pub domain: &'a Domain,
    pub bindings: &'a Value,
    pub cancel: &'a AtomicBool,
}

// Only a returned integer expression in a long context. Crossing another
// int operation, a condition, local, shift, division or helper boundary
// could change promotions, overload resolution, or control flow.
fn literal_end(node: &Node, byte: usize) -> Option<usize> {
    let Form::Binary(Op::Add | Op::Sub | Op::Mul, site, a, b) = &node.form else {
        return None;
    };
    if site.byte == byte && node.ty == Ty::Int {
        return [b, a].iter().find_map(|arg| match arg.form {
            Form::Literal(_, Some(end)) => Some(end),
            _ => None,
        });
    }
    if node.ty != Ty::Long {
        return None;
    }
    literal_end(a, byte).or_else(|| literal_end(b, byte))
}

fn declined(status: &str) -> Value {
    json!({"status":status,"applied":false,"authorizedForActivation":false,"wp09Executed":false,"javaExecuted":false})
}

impl Request<'_> {
    fn candidate(
        &self,
        offset: usize,
        witness: &Value,
        meter: &mut Meter<'_>,
    ) -> Result<Box<Unit>> {
        let target = &self.q["semanticTarget"];
        let grant = (16 << 20) + memory(self.q)?.saturating_sub(16 << 20) / 2;
        if (self.source.len() as u128 + 1) * 320 + (16 << 20) > u128::from(grant) {
            return Err("E_RESOURCE: candidate source and original must fit together".into());
        }
        let mut edited = self.source.to_owned();
        if !edited.is_char_boundary(offset)
            || !offset
                .checked_sub(1)
                .and_then(|i| edited.as_bytes().get(i))
                .is_some_and(u8::is_ascii_digit)
        {
            return Err("E_VERIFY: invalid decimal insertion site".into());
        }
        edited.insert(offset, 'L');
        let mut points = vec![witness["inputs"].clone()];
        if let Some(n) = witness["safeNeighbor"].get("inputs") {
            points.push(n.clone())
        }
        if let Some(explicit) = target.get("points") {
            let list = explicit
                .as_array()
                .ok_or("E_INPUT: typed check points required")?;
            let row_bytes = self
                .domain
                .keys()
                .map(|name| 512 + 4 * name.len() as u128)
                .sum::<u128>();
            if (list.len() as u128 + 2) * (4096 + row_bytes) > u128::from(grant) {
                return Err("E_RESOURCE: proposed literal replay points".into());
            }
            for point in list {
                meter.charge(1 + self.domain.len() as u64)?;
                if point
                    .as_object()
                    .is_none_or(|m| m.len() != self.domain.len())
                    || self
                        .domain
                        .keys()
                        .any(|name| point[name].as_i64().is_none())
                {
                    return Err("E_INPUT: exact integer check point required".into());
                }
                points.push(point.clone());
            }
        }
        // Do not copy a caller's workspace, file list, repair opt-ins, or
        // edited bytes into a new request. Preserve execution controls and
        // use the original meter, never a new independent grant.
        let mut q = json!({"memory_bytes":grant,"semanticTarget":{"path":target["path"],
            "method":target["method"],"domain":self.domain,"bindings":self.bindings,
            "sourceFileSha256":hash(edited.as_bytes()),"points":points}});
        for key in ["maximumWork", "execution_budget", "executionBudget"] {
            if let Some(value) = self.q.get(key) {
                q[key] = value.clone()
            }
        }
        if let Some(count) = target.get("challengeCount") {
            q["semanticTarget"]["challengeCount"] = count.clone()
        }
        admit(&q, &edited, false)?;
        meter.charge(edited.len() as u64)?;
        let ts = tokens(&edited, "java", self.cancel)?;
        let starts = std::iter::once(0)
            .chain(edited.match_indices('\n').map(|(i, _)| i + 1))
            .collect::<Vec<_>>();
        let names = symbols(
            &ts,
            &pairs(&ts)?,
            "java",
            target["path"]
                .as_str()
                .ok_or("E_SCOPE: missing source path")?,
            &starts,
        );
        match lower(&q, &edited, &ts, &names, meter, self.cancel)? {
            Assessment::Executable(unit) => Ok(unit),
            Assessment::Rejected(_) => Err("E_VERIFY: recursive repair attempt".into()),
        }
    }

    pub(super) fn run(&self, witness: &Value, meter: &mut Meter<'_>) -> Result<Value> {
        if self.returns != Ty::Long || witness.is_null() {
            return Ok(declined("not_applicable"));
        }
        let byte = witness["byte"]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .ok_or("E_VERIFY: missing observed overflow site")?;
        let offset = self.body.iter().find_map(|s| match s {
            Statement::Return(_, answer) | Statement::Guard { answer, .. } => {
                literal_end(answer, byte)
            }
            _ => None,
        });
        let Some(offset) = offset else {
            return Ok(declined("not_applicable"));
        };
        let mut candidate = match self.candidate(offset, witness, meter) {
            Ok(value) => value,
            Err(e) if e.starts_with("E_RANGE:") || e.starts_with("E_UNSUPPORTED:") => {
                return Ok(declined("candidate_rejected"))
            }
            Err(e) => return Err(e),
        };
        let document = &mut candidate.compiled.document;
        let rows = document["checks"]
            .as_array_mut()
            .ok_or("E_VERIFY: missing proposal checks")?;
        let (mut normal, mut changed) = (0, 0);
        let (mut corrected, mut adjacent) = (None, None);
        for row in rows.iter_mut() {
            let point = &row["inputs"];
            let (expected, validation) =
                match interpret::observe(self.body, self.bindings, point, meter)? {
                    Observation::Returned(v) => {
                        normal += 1;
                        (v, "unchanged_normal_return")
                    }
                    Observation::Overflow(v) if v.byte == byte => {
                        changed += 1;
                        (
                            interpret::widened(self.body, self.bindings, point, byte, meter)?,
                            "single_operation_widened",
                        )
                    }
                    _ => {
                        return Err(
                            "E_VERIFY: original operation did not isolate to the proposed site"
                                .into(),
                        )
                    }
                };
            if row["actual"] != expected || row["sourceInterpreter"] != expected {
                return Err("E_VERIFY: candidate disagrees with original normal or counterfactual execution".into());
            }
            if *point == witness["inputs"] {
                corrected = Some(expected)
            }
            if *point == witness["safeNeighbor"]["inputs"] {
                adjacent = Some(expected)
            }
            row["validation"] = json!(validation);
        }
        if corrected.is_none()
            || changed == 0
            || adjacent != witness["safeNeighbor"]["returned"].as_i64()
        {
            return Err(
                "E_VERIFY: proposal did not replay the exact failing and adjacent inputs".into(),
            );
        }
        let rows = std::mem::take(rows);
        let mut proposal = json!({"status":"validated_candidate","applied":false,"authorizedForActivation":false,
            "wp09Executed":true,"javaExecuted":false,"checkedInputs":rows.len(),
            "unchangedNormalInputs":normal,"matchedWidenedInputs":changed,
            "witnessResult":corrected,"safeNeighborResult":adjacent,
            "edit":{"path":self.q["semanticTarget"]["path"],"expectedSourceFileSha256":hash(self.source.as_bytes()),
                "byteStart":offset,"byteEnd":offset,"insert":"L"},
            "candidate":{"sourceFileSha256":document["sourceFileSha256"],"sourceSha256":document["sourceSha256"],
                "packageRevision":document["packageRevision"]},
            "scope":"Checked mathematical widening on reported inputs, not evidence that a different overflow policy was intended."});
        proposal["checks"] = Value::Array(rows);
        Ok(proposal)
    }
}
