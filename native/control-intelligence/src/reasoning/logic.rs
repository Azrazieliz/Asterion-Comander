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
fn bind(
    pattern: &Atom,
    ground: &Atom,
    existing: &BTreeMap<String, String>,
) -> Option<BTreeMap<String, String>> {
    if pattern.predicate != ground.predicate
        || pattern.negative != ground.negative
        || pattern.args.len() != ground.args.len()
    {
        return None;
    }
    let mut bindings = existing.clone();
    for (p, g) in pattern.args.iter().zip(&ground.args) {
        if p.starts_with('?') {
            if let Some(prior) = bindings.get(p) {
                if prior != g {
                    return None;
                }
            } else {
                bindings.insert(p.clone(), g.clone());
            }
        } else if p != g {
            return None;
        }
    }
    Some(bindings)
}
fn instantiate(a: &Atom, b: &BTreeMap<String, String>) -> Result<Atom, String> {
    Ok(Atom {
        predicate: a.predicate.clone(),
        negative: a.negative,
        args: a
            .args
            .iter()
            .map(|x| {
                if x.starts_with('?') {
                    b.get(x).cloned().ok_or("E_PROOF: unbound variable".into())
                } else {
                    Ok(x.clone())
                }
            })
            .collect::<Result<Vec<_>, String>>()?,
    })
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
mod certificate;
pub(super) use certificate::verify;

fn input_digest(facts: &[Fact], rules: &[Rule]) -> String {
    asterion_store::persistence::hash(
        serde_json::to_string(&json!({"facts":facts,"rules":rules}))
            .unwrap()
            .as_bytes(),
    )
}
pub(super) fn deduce(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    let (facts, rules) = parse(request)?;
    let mut steps = Vec::<Step>::new();
    if let Some(checkpoint) = request.get("checkpoint") {
        let expected = input_digest(&facts, &rules);
        if text(checkpoint, "input_digest")? != expected {
            return Err("E_CHECKPOINT: facts or rules changed".into());
        }
        steps = serde_json::from_value(field(checkpoint, "derivations")?.clone())
            .map_err(|e| format!("E_CHECKPOINT: {e}"))?;
    }
    let verified = replay(&facts, &rules, &steps, cancel)?;
    let mut known = verified.into_values().collect::<Vec<_>>();
    let mut seen = known
        .iter()
        .map(|k| known_key(&k.atom, k.hypothetical))
        .collect::<BTreeSet<_>>();
    let mut ids = known.iter().map(|k| k.id.clone()).collect::<BTreeSet<_>>();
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
        let snapshot = known.clone();
        let mut index = BTreeMap::<(String, bool, usize), Vec<&Known>>::new();
        for k in &snapshot {
            index
                .entry((k.atom.predicate.clone(), k.atom.negative, k.atom.args.len()))
                .or_default()
                .push(k);
        }
        let mut changed = BTreeSet::new();
        for r in &rules {
            cancelled(cancel)?;
            if r.body.iter().all(|a| !delta.contains(&a.predicate)) {
                continue;
            }
            let mut matches = vec![(
                BTreeMap::<String, String>::new(),
                Vec::<String>::new(),
                false,
            )];
            for pattern in &r.body {
                let mut next = Vec::new();
                if let Some(options) = index.get(&(
                    pattern.predicate.clone(),
                    pattern.negative,
                    pattern.args.len(),
                )) {
                    for (subst, premises, h) in matches {
                        cancelled(cancel)?;
                        for k in options {
                            if let Some(s) = bind(pattern, &k.atom, &subst) {
                                let mut p = premises.clone();
                                p.push(k.id.clone());
                                next.push((s, p, h || k.hypothetical));
                            }
                        }
                    }
                }
                matches = next;
                if matches.is_empty() {
                    break;
                }
            }
            for (subst, premises, h) in matches {
                let atom = instantiate(&r.then, &subst)?;
                let key = known_key(&atom, h);
                if !seen.insert(key.clone()) {
                    continue;
                }
                let mut id = format!(
                    "derived:{}",
                    asterion_store::persistence::hash(key.as_bytes())
                );
                while ids.contains(&id) {
                    id.push('_');
                }
                ids.insert(id.clone());
                changed.insert(atom.predicate.clone());
                known.push(Known {
                    id: id.clone(),
                    atom: atom.clone(),
                    hypothetical: h,
                });
                steps.push(Step {
                    id,
                    atom,
                    rule: r.id.clone(),
                    premises,
                    substitution: subst,
                    hypothetical: h,
                });
            }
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
    let queries = if let Some(queries) = request.get("queries") {
        let qs: Vec<Atom> = serde_json::from_value(queries.clone())
            .map_err(|e| format!("E_INPUT: queries: {e}"))?;
        qs.into_iter().map(|q|{validate_atom(&q,true)?;let mut neg=q.clone();neg.negative=!q.negative;let s=all.get(&q);let n=all.get(&neg);
            Ok(json!({"query":q,"status":match(s.is_some(),n.is_some()){(true,true)=>"both",(true,false)=>"supported",(false,true)=>"refuted",(false,false)=>"unknown"},"support":s,"opposition":n}))}).collect::<Result<Vec<_>,String>>()?
    } else {
        Vec::new()
    };
    let input_digest = input_digest(&facts, &rules);
    let query_digest = certificate::query_digest(&queries)?;
    Ok(
        json!({"schema":"asterion.control.grounded-reasoning/1","status":if complete{"complete"}else{"checkpointed"},"facts":facts,"rules":rules,"derivations":steps,
        "conclusions":all.iter().map(|(a,p)|json!({"atom":a,"supports":p})).collect::<Vec<_>>(),"queries":queries,"conflicts":conflicts,"rounds_this_slice":rounds,
        "verification":{"proof_replayed":true,"nodes":known.len(),"assumptions_are_explicit":true,"closed_world_assumption":false,
          "input_digest":input_digest,"query_digest":query_digest},
        "checkpoint":if complete{Value::Null}else{json!({"input_digest":input_digest,"derivations":steps})}}),
    )
}
pub(super) fn counterfactual(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    let (mut facts, rules) = parse(request)?;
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
    facts.retain(|f| {
        !removed_sources.contains(&f.source["id"]) && !removed_facts.contains(&json!(f.id))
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
    let mut branch = request.clone();
    branch["facts"] = json!(facts);
    branch["rules"] = json!(rules);
    branch
        .as_object_mut()
        .ok_or("E_INPUT")?
        .remove("checkpoint");
    let mut result = deduce(&branch, cancel)?;
    result["counterfactual"] = json!({"isolated":true,"base_modified":false,"removed_sources":removed_sources,"removed_facts":removed_facts,"added_facts":request.get("add_facts").unwrap_or(&Value::Null)});
    Ok(result)
}
