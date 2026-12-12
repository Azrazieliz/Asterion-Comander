//! Streaming Horn producer. Mixed-radix positions enumerate the same
//! left-to-right premise order as the earlier prefix vector. A failed
//! prefix skips its whole suffix. No list of matching tuples is formed.
//! Checkpoints contain sound derivations only, never a trusted search cursor.
use super::{
    known_key, validate_atom,
    work::{rule_cost, Work},
    Atom, Known, Rule, Step,
};
use std::collections::{BTreeMap, BTreeSet};

type Result<T> = std::result::Result<T, String>;

pub(super) struct Producer {
    seen: BTreeSet<String>,
    ids: BTreeSet<String>,
    requests: BTreeMap<Atom, u64>,
    pub(super) attempts: u64,
}

impl Producer {
    pub(super) fn new(known: &[Known], queries: &[Atom], work: &mut Work<'_>) -> Result<Self> {
        let mut requests = BTreeMap::new();
        for q in queries {
            validate_atom(q, true)?;
            let mut other = q.clone();
            other.negative = !q.negative;
            *requests.entry(q.clone()).or_default() += 1;
            *requests.entry(other).or_default() += 1;
        }
        let producer = Self {
            seen: known
                .iter()
                .map(|k| known_key(&k.atom, k.hypothetical))
                .collect(),
            ids: known.iter().map(|k| k.id.clone()).collect(),
            requests,
            attempts: 0,
        };
        for k in known {
            producer.reserve_answers(&k.atom, &k.id, work)?;
        }
        Ok(producer)
    }

    // Repeated questions can duplicate each proof link in the response.
    // Charge that fan-out before growing any output or accepting a step.
    fn reserve_answers(&self, a: &Atom, id: &str, work: &mut Work<'_>) -> Result<()> {
        let Some(&copies) = self.requests.get(a) else {
            return Ok(());
        };
        work.charge(copies.saturating_mul(1 + id.len() as u64))?;
        work.reserve(copies.saturating_mul(1024 + 12 * id.len() as u64))
    }

    pub(super) fn round(
        &mut self,
        rules: &[Rule],
        snapshot: &[Known],
        delta: &BTreeSet<String>,
        steps: &mut Vec<Step>,
        work: &mut Work<'_>,
    ) -> Result<()> {
        let mut index = BTreeMap::<(&str, bool, usize), Vec<&Known>>::new();
        for k in snapshot {
            work.charge(1)?;
            let a = &k.atom;
            index
                .entry((&a.predicate, a.negative, a.args.len()))
                .or_default()
                .push(k);
        }
        'rules: for r in rules {
            work.charge(1 + r.body.len() as u64)?;
            if r.body.iter().all(|a| !delta.contains(&a.predicate)) {
                continue;
            }
            let mut columns = Vec::new();
            for a in &r.body {
                let Some(rows) = index.get(&(a.predicate.as_str(), a.negative, a.args.len()))
                else {
                    continue 'rules;
                };
                columns.push(rows);
            }
            // parse() has already rejected rules with no premises.
            let mut position = vec![0usize; columns.len()];
            let mut bindings = BTreeMap::new();
            let mut premises = Vec::with_capacity(columns.len());
            loop {
                bindings.clear();
                premises.clear();
                let mut hypothetical = false;
                let mut advance = columns.len() - 1;
                'prefix: for (i, p) in r.body.iter().enumerate() {
                    work.charge(1)?;
                    self.attempts += 1;
                    let k = columns[i][position[i]];
                    for (term, value) in p.args.iter().zip(&k.atom.args) {
                        work.charge(1 + term.len() as u64 + value.len() as u64)?;
                        let equal = if term.starts_with('?') {
                            *bindings.entry(term.as_str()).or_insert(value.as_str())
                                == value.as_str()
                        } else {
                            term == value
                        };
                        if !equal {
                            advance = i;
                            break 'prefix;
                        }
                    }
                    premises.push(k.id.as_str());
                    hypothetical |= k.hypothetical;
                }
                if premises.len() == columns.len() {
                    self.emit(r, &bindings, &premises, hypothetical, steps, work)?;
                }
                // Restore discarded digits to zero even when a failed prefix
                // skips a sequence of inconsistent bindings.
                position[advance + 1..].fill(0);
                loop {
                    position[advance] += 1;
                    if position[advance] < columns[advance].len() {
                        break;
                    }
                    position[advance] = 0;
                    if advance == 0 {
                        continue 'rules;
                    }
                    advance -= 1;
                }
            }
        }
        Ok(())
    }

    fn emit(
        &mut self,
        rule: &Rule,
        bindings: &BTreeMap<&str, &str>,
        premises: &[&str],
        hypothetical: bool,
        steps: &mut Vec<Step>,
        work: &mut Work<'_>,
    ) -> Result<()> {
        let mut args = Vec::with_capacity(rule.then.args.len());
        let mut bytes = rule.then.predicate.len() as u64;
        for term in &rule.then.args {
            let value = if term.starts_with('?') {
                *bindings
                    .get(term.as_str())
                    .ok_or("E_PROOF: unbound variable")?
            } else {
                term.as_str()
            };
            bytes = bytes.saturating_add(32 + value.len() as u64);
            args.push(value);
        }
        work.charge(bytes.saturating_add(1))?;
        work.check_space(1024u64.saturating_add(12u64.saturating_mul(bytes)))?;
        let atom = Atom {
            predicate: rule.then.predicate.clone(),
            negative: rule.then.negative,
            args: args.into_iter().map(str::to_owned).collect(),
        };
        let key = known_key(&atom, hypothetical);
        if self.seen.contains(&key) {
            return Ok(());
        }
        let mut id = format!(
            "derived:{}",
            asterion_store::persistence::hash(key.as_bytes())
        );
        while self.ids.contains(&id) {
            work.charge(1)?;
            id.push('_');
        }
        // Reserve the step, independently replayed table and report copies
        // before publication. Grant exhaustion cannot leave a partial node.
        bytes = bytes.saturating_add((id.len() + rule.id.len()) as u64);
        for (name, value) in bindings {
            bytes = bytes.saturating_add(128 + (name.len() + value.len()) as u64);
        }
        for reference in premises {
            bytes = bytes.saturating_add(32 + reference.len() as u64);
        }
        work.charge(rule_cost(rule).saturating_add(bytes))?;
        work.reserve(8192u64.saturating_add(bytes.saturating_mul(32)))?;
        self.reserve_answers(&atom, &id, work)?;
        self.seen.insert(key);
        self.ids.insert(id.clone());
        steps.push(Step {
            id,
            atom,
            rule: rule.id.clone(),
            hypothetical,
            premises: premises.iter().map(|p| (*p).to_owned()).collect(),
            substitution: bindings
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
        });
        Ok(())
    }
}
