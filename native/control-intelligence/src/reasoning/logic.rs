//! Grounded, paraconsistent Horn inference. Explicit negative statements never
//! cause logical explosion; both sides of a conflict retain their provenance.
use super::{cancelled, field, text};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::atomic::AtomicBool,
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
struct Atom {
    predicate: String,
    args: Vec<String>,
    #[serde(default)]
    negative: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Fact {
    id: String,
    atom: Atom,
    source: Value,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Rule {
    id: String,
    #[serde(rename = "if")]
    body: Vec<Atom>,
    then: Atom,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Step {
    id: String,
    atom: Atom,
    rule: String,
    premises: Vec<String>,
    substitution: BTreeMap<String, String>,
    hypothetical: bool,
}
#[derive(Clone)]
struct Known {
    id: String,
    atom: Atom,
    hypothetical: bool,
}

fn validate_atom(a: &Atom, ground: bool) -> Result<(), String> {
    if a.predicate.is_empty() || a.predicate.starts_with('?') || a.args.iter().any(|a| a.is_empty())
    {
        return Err("E_TYPE: predicates and arguments must be nonempty strings".into());
    }
    if ground && a.args.iter().any(|x| x.starts_with('?')) {
        return Err("E_GROUND: facts cannot contain variables".into());
    }
    Ok(())
}
fn validate_rule(r: &Rule) -> Result<(), String> {
    if r.id.is_empty() || r.body.is_empty() {
        return Err("E_RULE: named rule with at least one premise required".into());
    }
    let vars = r
        .body
        .iter()
        .flat_map(|a| a.args.iter())
        .filter(|x| x.starts_with('?'))
        .collect::<BTreeSet<_>>();
    for a in &r.body {
        validate_atom(a, false)?;
    }
    validate_atom(&r.then, false)?;
    if r.then
        .args
        .iter()
        .filter(|x| x.starts_with('?'))
        .any(|x| !vars.contains(x))
    {
        return Err("E_RULE: every conclusion variable must be bound by a premise".into());
    }
    Ok(())
}
fn hypothetical(source: &Value) -> Result<bool, String> {
    let kind = source
        .get("kind")
        .and_then(Value::as_str)
        .ok_or("E_PROVENANCE: source.kind required")?;
    let id = source
        .get("id")
        .and_then(Value::as_str)
        .ok_or("E_PROVENANCE: source.id required")?;
    if id.is_empty() {
        return Err("E_PROVENANCE: empty source id".into());
    }
    match kind{"established"|"observation"=>Ok(false),"hypothesis"|"inference"=>Ok(true),_=>Err("E_PROVENANCE: source.kind must distinguish established, observation, hypothesis or inference".into())}
}
fn known_key(a: &Atom, h: bool) -> String {
    format!(
        "{}:{}",
        if h { "H" } else { "F" },
        serde_json::to_string(a).unwrap()
    )
}
fn parse(request: &Value) -> Result<(Vec<Fact>, Vec<Rule>), String> {
    let facts: Vec<Fact> = serde_json::from_value(field(request, "facts")?.clone())
        .map_err(|e| format!("E_INPUT: facts: {e}"))?;
    let rules: Vec<Rule> = serde_json::from_value(field(request, "rules")?.clone())
        .map_err(|e| format!("E_INPUT: rules: {e}"))?;
    let mut ids = BTreeSet::new();
    for f in &facts {
        if f.id.is_empty() || !ids.insert(f.id.clone()) {
            return Err("E_ID: distinct nonempty fact ids required".into());
        }
        validate_atom(&f.atom, true)?;
        hypothetical(&f.source)?;
    }
    let mut rule_ids = BTreeSet::new();
    for r in &rules {
        if !rule_ids.insert(r.id.clone()) {
            return Err("E_ID: duplicate rule id".into());
        }
        validate_rule(r)?;
    }
    Ok((facts, rules))
}
// Test the substitution without expanding repeated large terms into a second
// atom. The independent replay already demands every variable exactly once.
fn instance(pattern: &Atom, bindings: &BTreeMap<String, String>, actual: &Atom) -> bool {
    pattern.predicate == actual.predicate
        && pattern.negative == actual.negative
        && pattern.args.len() == actual.args.len()
        && pattern.args.iter().zip(&actual.args).all(|(term, value)| {
            if term.starts_with('?') {
                bindings.get(term) == Some(value)
            } else {
                term == value
            }
        })
}
/// Independent of the closure join algorithm: replay every exact rule instance.
fn replay(
    facts: &[Fact],
    rules: &[Rule],
    steps: &[Step],
    cancel: &AtomicBool,
) -> Result<BTreeMap<String, Known>, String> {
    let rules = rules
        .iter()
        .map(|r| (r.id.clone(), r))
        .collect::<BTreeMap<_, _>>();
    let mut known = BTreeMap::new();
    for f in facts {
        known.insert(
            f.id.clone(),
            Known {
                id: f.id.clone(),
                atom: f.atom.clone(),
                hypothetical: hypothetical(&f.source)?,
            },
        );
    }
    for s in steps {
        cancelled(cancel)?;
        if s.id.is_empty() || known.contains_key(&s.id) {
            return Err("E_PROOF: nonempty distinct proof id required".into());
        }
        validate_atom(&s.atom, true)?;
        let r = rules.get(&s.rule).ok_or("E_PROOF: unknown rule")?;
        if s.premises.len() != r.body.len() {
            return Err("E_PROOF: premise arity".into());
        }
        let required = r
            .body
            .iter()
            .flat_map(|a| a.args.iter())
            .filter(|x| x.starts_with('?'))
            .cloned()
            .collect::<BTreeSet<_>>();
        if s.substitution.keys().cloned().collect::<BTreeSet<_>>() != required {
            return Err("E_PROOF: exact variable bindings required".into());
        }
        let mut h = false;
        for (pattern, id) in r.body.iter().zip(&s.premises) {
            let k = known
                .get(id)
                .ok_or("E_PROOF: premise missing or not earlier")?;
            if !instance(pattern, &s.substitution, &k.atom) {
                return Err("E_PROOF: rule premise mismatch".into());
            }
            h |= k.hypothetical;
        }
        if !instance(&r.then, &s.substitution, &s.atom) || h != s.hypothetical {
            return Err("E_PROOF: conclusion or epistemic status mismatch".into());
        }
        known.insert(
            s.id.clone(),
            Known {
                id: s.id.clone(),
                atom: s.atom.clone(),
                hypothetical: h,
            },
        );
    }
    Ok(known)
}
#[path="logic/certificate.rs"]
mod certificate;
#[path="logic/join.rs"]
mod join;
#[cfg(test)]
#[path="logic/join_tests.rs"]
mod join_tests;
#[path="logic/work.rs"]
mod work;
pub(super) use certificate::verify;
use work::Work;

fn input_digest(facts: &[Fact], rules: &[Rule]) -> String {
    asterion_store::persistence::hash(
        serde_json::to_string(&json!({"facts":facts,"rules":rules}))
            .unwrap()
            .as_bytes(),
    )
}
pub(super) fn deduce(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    if request.get("checkpoint").is_some_and(|c| c.get("branch_digest").is_some()) {
        return Err("E_CHECKPOINT: counterfactual branch cannot resume as deduction".into());
    }
    derive(request, cancel, &mut Work::new(request, cancel)?)
}
fn derive(request: &Value, cancel: &AtomicBool, work: &mut Work<'_>) -> Result<Value, String> {
    for key in ["facts", "rules", "queries", "checkpoint"] {
        if let Some(value) = request.get(key) {
            work.admit(value, 0)?;
        }
    }
    let (facts, rules) = parse(request)?;
    let qs: Vec<Atom> = request
        .get("queries")
        .map(|v| serde_json::from_value(v.clone()))
        .transpose()
        .map_err(|e| format!("E_INPUT: queries: {e}"))?
        .unwrap_or_default();
    let mut steps = Vec::<Step>::new();
    if let Some(checkpoint) = request.get("checkpoint") {
        let expected = input_digest(&facts, &rules);
        if text(checkpoint, "input_digest")? != expected {
            return Err("E_CHECKPOINT: facts or rules changed".into());
        }
        steps = serde_json::from_value(field(checkpoint, "derivations")?.clone())
            .map_err(|e| format!("E_CHECKPOINT: {e}"))?;
    }
    // Reserve both the entry replay and the independent final replay before
    // accepting more work. New steps pay for their own replay as they emerge.
    work.replay(&rules, &steps)?;
    work.replay(&rules, &steps)?;
    let mut verified = replay(&facts, &rules, &steps, cancel)?;
    // Replay validates the proof map by ID; reconstruct the producer's
    // original insertion order rather than sorting previous derivations by
    // their hashes. A resumed slice must retain the exact delivered prefix
    // and make the same later deterministic join choices as a full run.
    let mut prefix = Vec::with_capacity(steps.len());
    for step in &steps {
        prefix.push(verified.remove(&step.id).ok_or("E_VERIFY: replayed step missing")?);
    }
    let mut known = verified.into_values().collect::<Vec<_>>();
    known.append(&mut prefix);
    let mut producer = join::Producer::new(&known, &qs, work)?;
    let resumed = steps.len();
    let mut interrupted = false;
    let round_limit = request.get("rounds").and_then(Value::as_u64);
    if request.get("rounds").is_some() && round_limit.is_none() {
        return Err("E_INPUT: rounds is an optional nonnegative work-slice bound".into());
    }
    let mut rounds = 0u64;
    let mut complete = false;
    let mut delta = known
        .iter()
        .map(|k| k.atom.predicate.clone())
        .collect::<BTreeSet<_>>();
    while round_limit.is_none_or(|limit| rounds < limit) {
        cancelled(cancel)?;
        let start = steps.len();
        let outcome = producer.round(&rules, &known, &delta, &mut steps, work);
        let mut changed = BTreeSet::new();
        for step in &steps[start..] {
            changed.insert(step.atom.predicate.clone());
            known.push(Known {
                id: step.id.clone(),
                atom: step.atom.clone(),
                hypothetical: step.hypothetical,
            });
        }
        if let Err(reason) = outcome {
            if !reason.starts_with("E_RESOURCE:") || steps.len() == resumed {
                return Err(reason);
            }
            // Never authorize closure on a partial traversal. Resume by
            // replaying delivered steps and revisiting all live premises.
            interrupted = true;
            break;
        }
        rounds += 1;
        if changed.is_empty() {
            complete = true;
            break;
        }
        delta = changed;
    }
    let independently_replayed = replay(&facts, &rules, &steps, cancel)?;
    let actual = known
        .iter()
        .map(|k| (k.id.clone(), k.atom.clone(), k.hypothetical))
        .collect::<BTreeSet<_>>();
    let checked = independently_replayed
        .values()
        .map(|k| (k.id.clone(), k.atom.clone(), k.hypothetical))
        .collect::<BTreeSet<_>>();
    if actual != checked {
        return Err("E_VERIFY: closure and independent proof replay diverged".into());
    }
    let mut all = BTreeMap::<Atom, Vec<Value>>::new();
    for k in &known {
        all.entry(k.atom.clone())
            .or_default()
            .push(json!({"proof":k.id,"hypothetical":k.hypothetical}));
    }
    let conflicts = all
        .iter()
        .filter_map(|(a, p)| {
            if a.negative {
                return None;
            }
            let mut opposite = a.clone();
            opposite.negative = true;
            all.get(&opposite)
                .map(|against| json!({"atom":a,"support":p,"opposition":against}))
        })
        .collect::<Vec<_>>();
    let queries=qs.into_iter().map(|q|{validate_atom(&q,true)?;let mut neg=q.clone();neg.negative=!q.negative;let s=all.get(&q);let n=all.get(&neg);
            Ok(json!({"query":q,"status":match(s.is_some(),n.is_some()){(true,true)=>"both",(true,false)=>"supported",(false,true)=>"refuted",(false,false)=>"unknown"},"support":s,"opposition":n}))}).collect::<Result<Vec<_>,String>>()?;
    let input_digest = input_digest(&facts, &rules);
    let query_digest = certificate::query_digest(&queries)?;
    Ok(
        json!({"schema":"asterion.control.grounded-reasoning/1","status":if complete{"complete"}else{"checkpointed"},"facts":facts,"rules":rules,"derivations":steps,
        "conclusions":all.iter().map(|(a,p)|json!({"atom":a,"supports":p})).collect::<Vec<_>>(),"queries":queries,"conflicts":conflicts,"rounds_this_slice":rounds,
        "work_units":work.spent,"work_slice":{"join_attempts":producer.attempts,"round_incomplete":interrupted,
            "stop":if complete{"fixed_point"}else if interrupted{"resource_grant"}else{"round_limit"}},
        "verification":{"proof_replayed":true,"nodes":known.len(),"assumptions_are_explicit":true,"closed_world_assumption":false,
          "input_digest":input_digest,"query_digest":query_digest},
        "checkpoint":if complete{Value::Null}else{json!({"input_digest":input_digest,"derivations":steps})}}),
    )
}
pub(super) fn counterfactual(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    let mut work = Work::new(request, cancel)?;
    for key in [
        "facts",
        "rules",
        "queries",
        "remove_sources",
        "remove_facts",
        "add_facts",
    ] {
        if let Some(value) = request.get(key) {
            work.admit(value, 0)?;
        }
    }
    let (mut facts, rules) = parse(request)?;
    let base_digest = input_digest(&facts, &rules);
    let removed_sources = request
        .get("remove_sources")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let removed_facts = request
        .get("remove_facts")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let removals = |values: &[Value]| {
        values
            .iter()
            .map(|v| {
                v.as_str().map(str::to_owned).ok_or_else(|| {
                    "E_INPUT: retracted source or fact ID must be a string".to_owned()
                })
            })
            .collect::<Result<BTreeSet<_>, _>>()
    };
    let source_ids = removals(&removed_sources)?;
    let fact_ids = removals(&removed_facts)?;
    facts.retain(|f| {
        !source_ids.contains(f.source["id"].as_str().unwrap_or("")) && !fact_ids.contains(&f.id)
    });
    if let Some(add) = request.get("add_facts") {
        let added: Vec<Fact> =
            serde_json::from_value(add.clone()).map_err(|e| format!("E_INPUT: add_facts: {e}"))?;
        for mut f in added {
            let source = f
                .source
                .as_object_mut()
                .ok_or("E_PROVENANCE: source must be an object")?;
            source.insert("kind".into(), json!("hypothesis"));
            facts.push(f);
        }
    }
    // Bind the original background, declared intervention and question,
    // not merely the effective fact set. Two interventions which happen
    // to produce the same facts are still distinct counterfactuals.
    let branch_digest = asterion_store::persistence::hash(
        serde_json::to_string(&json!({"schema":"asterion.control.counterfactual-branch/1",
            "base":base_digest,"removed_sources":removed_sources,"removed_facts":removed_facts,
            "added_facts":request.get("add_facts").unwrap_or(&Value::Null),
            "queries":request.get("queries").unwrap_or(&Value::Null)}))
            .map_err(|e|format!("E_INPUT: branch binding: {e}"))?.as_bytes());
    let mut branch = json!({"facts":facts,"rules":rules});
    if let Some(checkpoint)=request.get("checkpoint") {
        if checkpoint.get("branch_digest").and_then(Value::as_str)!=Some(branch_digest.as_str()) {
            return Err("E_CHECKPOINT: counterfactual background, intervention or query changed".into());
        }
        // derive independently replays every admitted step against this
        // isolated effective branch before any new work is accepted.
        branch["checkpoint"]=checkpoint.clone();
    }
    for key in ["queries", "rounds"] {
        if let Some(v) = request.get(key) {
            branch[key] = v.clone();
        }
    }
    let mut result = derive(&branch, cancel, &mut work)?;
    result["verification"]["branch_digest"]=json!(branch_digest);
    if result["checkpoint"].is_object(){
        result["checkpoint"]["branch_digest"]=json!(branch_digest);
    }
    result["counterfactual"] = json!({"isolated":true,"base_modified":false,"removed_sources":removed_sources,"removed_facts":removed_facts,"added_facts":request.get("add_facts").unwrap_or(&Value::Null)});
    Ok(result)
}
