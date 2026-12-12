//! Shared input admission and accounting only. The proof checker and producer
//! retain independent binding and fixed-point algorithms.
use super::{cancelled, Rule, Step};
use serde_json::Value;
use std::{collections::BTreeMap, sync::atomic::AtomicBool};
type Result<T> = std::result::Result<T, String>;
pub(super) fn rule_cost(r: &Rule) -> u64 {
    r.body
        .iter()
        .chain(std::iter::once(&r.then))
        .map(|a| {
            1 + a.predicate.len() as u64 + a.args.iter().map(|s| 1 + s.len() as u64).sum::<u64>()
        })
        .sum::<u64>()
}
pub(super) struct Work<'a> {
    cancel: &'a AtomicBool,
    left: u64,
    pub(super) spent: u64,
    memory: u64,
}
impl<'a> Work<'a> {
    pub(super) fn new(request: &Value, cancel: &'a AtomicBool) -> Result<Self> {
        Ok(Work {
            cancel,
            left: grant(request, "maximumWork", 5_000_000)?,
            spent: 0,
            memory: grant(
                request,
                "memory_bytes",
                asterion_store::operative::Limits::default().memory_bytes,
            )?,
        })
    }
    pub(super) fn reserve(&mut self, bytes: u64) -> Result<()> {
        self.memory = self
            .memory
            .checked_sub(bytes)
            .ok_or("E_RESOURCE: grounded reasoning memory grant exhausted")?;
        Ok(())
    }
    pub(super) fn check_space(&self, bytes: u64) -> Result<()> {
        if self.memory < bytes {
            return Err("E_RESOURCE: grounded reasoning working set".into());
        }
        Ok(())
    }
    pub(super) fn replay(&mut self, rules: &[Rule], steps: &[Step]) -> Result<()> {
        // A compact proof may reuse the same long rule many times. Charge each
        // use, not merely the one copy of the rule in the input record.
        let mut costs = BTreeMap::new();
        for r in rules {
            let cost = rule_cost(r);
            costs.insert(r.id.as_str(), cost);
        }
        for step in steps {
            self.charge(
                *costs
                    .get(step.rule.as_str())
                    .ok_or("E_PROOF: unknown rule")?,
            )?;
        }

        Ok(())
    }
    pub(super) fn charge(&mut self, units: u64) -> Result<()> {
        cancelled(self.cancel)?;
        self.left = self
            .left
            .checked_sub(units)
            .ok_or("E_RESOURCE: grounded reasoning work grant exhausted")?;
        self.spent += units;
        Ok(())
    }
    // Reserve room for parsed records, replay state, indexes and claims
    // before copying them. Joins retain only one partial match path.
    pub(super) fn admit(&mut self, v: &Value, depth: usize) -> Result<()> {
        if depth > 64 {
            return Err("E_RESOURCE: proof record depth".into());
        }
        let n = match v {
            Value::String(s) => s.len() as u64,
            Value::Object(m) => m.keys().map(|k| k.len() as u64).sum(),
            _ => 0,
        };
        self.charge(1 + n)?;
        self.memory = self
            .memory
            .checked_sub(512u64.saturating_add(n.saturating_mul(12)))
            .ok_or("E_RESOURCE: proof records exceed memory grant")?;
        match v {
            Value::Array(a) => {
                for item in a {
                    self.admit(item, depth + 1)?;
                }
            }
            Value::Object(m) => {
                for item in m.values() {
                    self.admit(item, depth + 1)?;
                }
            }
            _ => (),
        }
        Ok(())
    }
}
fn grant(q: &Value, key: &str, default: u64) -> Result<u64> {
    q.get(key).map_or(Ok(default), |v| {
        v.as_u64()
            .filter(|&n| n > 0)
            .ok_or_else(|| format!("E_RESOURCE: positive integer {key} required"))
    })
}
