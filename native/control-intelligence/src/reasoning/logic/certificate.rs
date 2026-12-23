//! Independently verify the answer-bearing Horn certificate. A valid sequence
//! of grounded steps proves soundness, not that every consequence was found.
//! For a complete report also check that the represented atoms form a fixed
//! point. A checkpoint and a bare proof intentionally give weaker receipts.
use super::{
    field, input_digest, parse, replay, validate_atom, work::Work, Atom, Fact, Known, Rule, Step,
};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::atomic::AtomicBool,
};

type Result<T> = std::result::Result<T, String>;
const REPORT: &str = "asterion.control.grounded-reasoning/1";

pub(super) fn query_digest(rows: &[Value]) -> Result<String> {
    let queries = rows.iter().map(|r| &r["query"]).collect::<Vec<_>>();
    Ok(asterion_store::persistence::hash(
        &serde_json::to_vec(&queries).map_err(|e| format!("E_PROOF: query digest: {e}"))?,
    ))
}
fn atom(row: &Value, key: &str) -> Result<Atom> {
    let value = &row[key];
    let a: Atom = serde_json::from_value(value.clone())
        .map_err(|_| format!("E_PROOF: malformed {key} atom"))?;
    validate_atom(&a, true).map_err(|_| format!("E_PROOF: ungrounded {key}"))?;
    if json!(a) != *value {
        return Err(format!("E_PROOF: noncanonical {key} atom"));
    }
    Ok(a)
}
fn opposite(a: &Atom) -> Atom {
    let mut other = a.clone();
    other.negative = !a.negative;
    other
}
type Links<'a> = BTreeMap<&'a str, bool>;

fn supports(row: &Value, key: &str, expected: Option<&Links<'_>>) -> Result<()> {
    let v = row.get(key).ok_or("E_PROOF: missing proof support field")?;
    let Some(links) = expected else {
        return if v.is_null() {
            Ok(())
        } else {
            Err("E_PROOF: unsupported evidence claim".into())
        };
    };
    let entries = v
        .as_array()
        .filter(|a| a.len() == links.len())
        .ok_or("E_PROOF: support count mismatch")?;
    let mut seen = BTreeSet::new();
    for entry in entries {
        let id = entry["proof"]
            .as_str()
            .ok_or("E_PROOF: missing proof link")?;
        if entry.as_object().is_none_or(|m| m.len() != 2)
            || !seen.insert(id)
            || entry["hypothetical"]
                .as_bool()
                .is_none_or(|h| links.get(id) != Some(&h))
        {
            return Err("E_PROOF: inconsistent proof link or epistemic status".into());
        }
    }
    Ok(())
}
fn rows<'a>(p: &'a Value, key: &str) -> Result<&'a [Value]> {
    p[key]
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| format!("E_PROOF: missing {key} list"))
}

// Compare the declared hypothetical delta with the *effective* proof facts.
// This cannot authenticate the original database or prove a past action.
fn branch(p: &Value, facts: &[Fact], work: &mut Work<'_>) -> Result<()> {
    let Some(delta) = p.get("counterfactual") else {
        return Ok(());
    };
    if delta["isolated"] != true || delta["base_modified"] != false {
        return Err("E_PROOF: invalid counterfactual scope".into());
    }
    let removed = |key: &str| -> Result<BTreeSet<&str>> {
        rows(delta, key)?
            .iter()
            .map(|id| {
                id.as_str()
                    .ok_or_else(|| "E_PROOF: invalid removal id".into())
            })
            .collect()
    };
    let sources = removed("removed_sources")?;
    let ids = removed("removed_facts")?;
    let additions: Vec<Fact> = match delta.get("added_facts") {
        Some(Value::Null) => Vec::new(),
        Some(v) => serde_json::from_value(v.clone())
            .map_err(|_| "E_PROOF: invalid counterfactual additions")?,
        None => return Err("E_PROOF: missing counterfactual additions".into()),
    };
    let effective = facts
        .iter()
        .map(|f| (f.id.as_str(), f))
        .collect::<BTreeMap<_, _>>();
    let mut added = BTreeSet::new();
    for mut entry in additions {
        work.charge(1)?;
        let actual = effective
            .get(entry.id.as_str())
            .ok_or("E_PROOF: hypothetical fact missing")?;
        entry
            .source
            .as_object_mut()
            .ok_or("E_PROOF: expected source")?
            .insert("kind".into(), json!("hypothesis"));
        if !added.insert(entry.id) || actual.atom != entry.atom || actual.source != entry.source {
            return Err("E_PROOF: hypothetical evidence does not match the branch".into());
        }
    }
    for f in facts {
        work.charge(1)?;
        let source = f.source["id"]
            .as_str()
            .ok_or("E_PROOF: expected source id")?;
        if !added.contains(&f.id) && (ids.contains(f.id.as_str()) || sources.contains(source)) {
            return Err("E_PROOF: a retracted fact remains on this branch".into());
        }
    }
    Ok(())
}

fn report(
    p: &Value,
    nodes: &BTreeMap<String, Known>,
    input: &str,
    work: &mut Work<'_>,
) -> Result<(bool, usize, usize, String)> {
    let v = &p["verification"];
    if p["schema"] != REPORT
        || v["proof_replayed"] != true
        || v["nodes"] != nodes.len()
        || v["assumptions_are_explicit"] != true
        || v["closed_world_assumption"] != false
        || v.get("input_digest").is_some_and(|pin| pin != input)
        || p["rounds_this_slice"].as_u64().is_none()
    {
        return Err("E_PROOF: inconsistent report metadata".into());
    }
    let complete = match p["status"].as_str() {
        Some("complete") if p.get("checkpoint") == Some(&Value::Null) => true,
        Some("checkpointed")
            if p["checkpoint"]["input_digest"] == input
                && p["checkpoint"]["derivations"] == p["derivations"] =>
        {
            false
        }
        _ => return Err("E_PROOF: invalid closure or checkpoint claim".into()),
    };
    if let Some(binding)=v.get("branch_digest"){
        let valid=binding.as_str().is_some_and(|id| id.len()==64&&id.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f')));
        if !valid||p.get("counterfactual").is_none()||(!complete&&p["checkpoint"].get("branch_digest")!=Some(binding)){
            return Err("E_PROOF: inconsistent counterfactual branch binding".into());
        }
    }else if p["checkpoint"].get("branch_digest").is_some(){
        return Err("E_PROOF: unbound counterfactual checkpoint".into());
    }

    // Index the replayed DAG, not the claimed conclusions. Order of supports
    // may legitimately change after resuming from a checkpoint.
    let mut support = BTreeMap::<&Atom, Links<'_>>::new();
    for k in nodes.values() {
        work.charge(1)?;
        support
            .entry(&k.atom)
            .or_default()
            .insert(&k.id, k.hypothetical);
    }
    let conclusions = rows(p, "conclusions")?;
    if conclusions.len() != support.len() {
        return Err("E_PROOF: incomplete conclusion list".into());
    }
    let mut seen = BTreeSet::new();
    for row in conclusions {
        work.charge(1)?;
        let a = atom(row, "atom")?;
        let links = support.get(&a).ok_or("E_PROOF: invented conclusion")?;
        if !seen.insert(a) {
            return Err("E_PROOF: duplicate conclusion".into());
        }
        supports(row, "supports", Some(links))?;
    }
    let conflicts = rows(p, "conflicts")?;
    let expected = support
        .keys()
        .filter(|a| !a.negative && support.contains_key(&opposite(a)))
        .count();
    if conflicts.len() != expected {
        return Err("E_PROOF: conflict count mismatch".into());
    }
    seen.clear();
    for row in conflicts {
        work.charge(1)?;
        let a = atom(row, "atom")?;
        let positive = support
            .get(&a)
            .ok_or("E_PROOF: missing positive evidence")?;
        let negative = support
            .get(&opposite(&a))
            .ok_or("E_PROOF: missing negative evidence")?;
        if a.negative || !seen.insert(a) {
            return Err("E_PROOF: invalid or duplicate conflict".into());
        }
        supports(row, "support", Some(positive))?;
        supports(row, "opposition", Some(negative))?;
    }
    let answers = rows(p, "queries")?;
    for row in answers {
        work.charge(1)?;
        let q = atom(row, "query")?;
        let yes = support.get(&q);
        let no = support.get(&opposite(&q));
        let status = match (yes.is_some(), no.is_some()) {
            (true, true) => "both",
            (true, false) => "supported",
            (false, true) => "refuted",
            (false, false) => "unknown",
        };
        if row["status"] != status {
            return Err("E_PROOF: answer does not match replayed evidence".into());
        }
        supports(row, "support", yes)?;
        supports(row, "opposition", no)?;
    }
    let digest = query_digest(answers)?;
    if v.get("query_digest").is_some_and(|pin| pin != &digest) {
        return Err("E_PROOF: query list changed".into());
    }
    Ok((complete, answers.len(), conflicts.len(), digest))
}

// Enumerate substitutions over the *final* indexed atom set, independently of
// the producer's delta rounds, joins, ID generation and choice of derivation.
// Distinct evidence for one atom can be merged here only if its epistemic
// status agrees. No Cartesian product or recursive call stack is allocated.
fn fixed_point(
    rules: &[Rule],
    nodes: &BTreeMap<String, Known>,
    work: &mut Work<'_>,
) -> Result<u64> {
    let mut known = BTreeSet::new();
    let mut index = BTreeMap::<(&str, bool, usize), Vec<(&Atom, bool)>>::new();
    for k in nodes.values() {
        let a = &k.atom;
        work.charge(1 + a.args.len() as u64)?;
        let args = a.args.iter().map(String::as_str).collect::<Vec<_>>();
        if known.insert((a.predicate.as_str(), a.negative, args, k.hypothetical)) {
            index
                .entry((&a.predicate, a.negative, a.args.len()))
                .or_default()
                .push((a, k.hypothetical));
        }
    }
    let mut groundings = 0;
    'rule: for r in rules {
        let mut choices = Vec::new();
        for p in &r.body {
            work.charge(1)?;
            let Some(options) = index.get(&(p.predicate.as_str(), p.negative, p.args.len())) else {
                continue 'rule;
            };
            choices.push(options);
        }
        struct Frame {
            next: usize,
            mark: usize,
            hypothetical: bool,
        }
        let mut stack = vec![Frame {
            next: 0,
            mark: 0,
            hypothetical: false,
        }];
        let mut bindings = BTreeMap::<&str, &str>::new();
        let mut trail = Vec::new();
        'visit: while !stack.is_empty() {
            let depth = stack.len() - 1;
            let frame = &mut stack[depth];
            work.charge(1)?;
            while trail.len() > frame.mark {
                bindings.remove(trail.pop().ok_or("E_PROOF: empty variable trail")?);
            }
            let Some(&(candidate, hypothetical)) = choices[depth].get(frame.next) else {
                stack.pop();
                continue;
            };
            frame.next += 1;
            for (pattern, value) in r.body[depth].args.iter().zip(&candidate.args) {
                work.charge(1 + pattern.len() as u64 + value.len() as u64)?;
                if pattern.starts_with('?') {
                    if let Some(previous) = bindings.get(pattern.as_str()) {
                        if *previous != value {
                            continue 'visit;
                        }
                    } else {
                        bindings.insert(pattern, value);
                        trail.push(pattern.as_str());
                    }
                } else if pattern != value {
                    continue 'visit;
                }
            }
            let h = frame.hypothetical || hypothetical;
            if depth + 1 < r.body.len() {
                stack.push(Frame {
                    next: 0,
                    mark: trail.len(),
                    hypothetical: h,
                });
                continue;
            }
            let mut args = Vec::new();
            for term in &r.then.args {
                let value = if term.starts_with('?') {
                    *bindings
                        .get(term.as_str())
                        .ok_or("E_PROOF: unbound conclusion variable")?
                } else {
                    term.as_str()
                };
                work.charge(1 + value.len() as u64)?;
                args.push(value);
            }
            if !known.contains(&(r.then.predicate.as_str(), r.then.negative, args, h)) {
                return Err(
                    "E_PROOF: reported complete closure omits a reachable conclusion".into(),
                );
            }
            groundings += 1;
        }
    }
    Ok(groundings)
}

pub(in crate::reasoning) fn verify(request: &Value, cancel: &AtomicBool) -> Result<Value> {
    let proof = request.get("proof").unwrap_or(request);
    let mut work = Work::new(request, cancel)?;
    work.admit(proof, 0)?;
    let (facts, rules) = parse(proof)?;
    let steps: Vec<Step> = serde_json::from_value(field(proof, "derivations")?.clone())
        .map_err(|e| format!("E_INPUT: derivations: {e}"))?;
    let input = input_digest(&facts, &rules);
    if request
        .get("expected_input_digest")
        .is_some_and(|v| v != &input)
    {
        return Err("E_CONFLICT: proof facts or rules differ from caller pin".into());
    }
    work.replay(&rules, &steps)?;
    let nodes = replay(&facts, &rules, &steps, cancel)?;
    branch(proof, &facts, &mut work)?;
    let has_report = [
        "schema",
        "status",
        "verification",
        "conclusions",
        "conflicts",
        "queries",
        "checkpoint",
        "rounds_this_slice",
        "counterfactual",
    ]
    .iter()
    .any(|k| proof.get(*k).is_some());
    let (complete, answers, conflicts, queries) = if has_report {
        let (complete, answers, conflicts, queries) = report(proof, &nodes, &input, &mut work)?;
        (complete, answers, conflicts, Some(queries))
    } else {
        (false, 0, 0, None)
    };
    if request
        .get("expected_query_digest")
        .is_some_and(|v| queries.as_deref().is_none_or(|q| v != q))
    {
        return Err("E_CONFLICT: proof queries differ from caller pin".into());
    }
    let checked = if complete {
        fixed_point(&rules, &nodes, &mut work)?
    } else {
        0
    };
    Ok(
        json!({"schema":"asterion.control.proof-verification/1","valid":true,"premises":facts.len(),
        "derived":steps.len(),"replayed_nodes":nodes.len(),"method":"independent grounded rule replay",
        "report_checked":has_report,"closure_verified":complete,"groundings_checked":checked,
        "answers_checked":answers,"conflicts_checked":conflicts,"input_digest":input,"query_digest":queries,
        "input_pinned":request.get("expected_input_digest").is_some(),"queries_pinned":request.get("expected_query_digest").is_some(),
        "source_authenticity_verified":false,"counterfactual_base_verified":false,"work_units":work.spent,
        "scope":"Supplied grounded steps and stated reports only. Closure checked only for a complete report. No external provenance or historical actions authenticated."}),
    )
}
