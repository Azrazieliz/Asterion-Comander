//! Contrastive abstraction of semantic conditions. Only distinctions varying
//! across fit witnesses of the same recipe can be removed. A competing recipe
//! that would become indistinguishable prevents that abstraction.
use super::*;

pub(super) fn generalize(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut model=read_model(request)?;let previous=model.revision.clone();
    let report=abstract_conditions(&mut model,cancel)?;let model=seal_model(model)?;
    Ok(json!({"state":"acquired","model":model,"predecessorRevision":previous,"abstractions":report,
        "selectionUsedToFit":false,"generalLanguageQualified":false,"qualification":"fit-supported hypothesis; independent unfamiliar compositions still require evaluation"}))
}

/// A hypothesis belongs to one acquired production. Keep the actual fit rows
/// until all candidates have been compared, not just the first row's sources.
struct Projection<'a> {
    witnesses: Vec<&'a Correspondence>,
    conditions: Features,
    local: bool,
}

fn common(witnesses: &[&Correspondence]) -> Features {
    let mut features = witnesses[0].features.clone();
    features.retain(|key, value| witnesses.iter().all(|row| row.features.get(key) == Some(value)));
    features
}

/// Can a single exported feature vector satisfy both conditions? In particular
/// a broad syntactic rule may have been matched against a fit annotation with
/// extra keys. Such a correspondence cannot pass the chart's Finish check: it
/// is neither a positive example nor a competing example for this production.
fn compatible(exports: &Features, domains: &Value, a: &Features, b: &Features) -> bool {
    let mut bindings = BTreeMap::new();
    for (key, value) in a.iter().chain(b) {
        let Some(pattern) = exports.get(key) else { return false; };
        if !domains[key].as_array().is_some_and(|values| values.iter().any(|v| v == value)) {
            return false;
        }
        if let Some(variable) = pattern.strip_prefix('$') {
            if bindings.insert(variable, value).is_some_and(|old| old != value) {
                return false;
            }
        } else if pattern != value {
            return false;
        }
    }
    true
}

pub(super) fn abstract_conditions(model: &mut LanguageModel, cancel: &AtomicBool) -> Result<Vec<Value>, String> {
    let mut report = Vec::new();
    let rules = array(&model.grammar, "rules")?.iter()
        .map(|rule| Ok((text(rule, "id")?, rule)))
        .collect::<Result<BTreeMap<_, _>, String>>()?;
    let domains = &model.grammar["featureDomains"];
    for (rule, rows) in &mut model.rule_meanings {
        cancelled(cancel)?;
        let production = rules.get(rule.as_str()).ok_or("E_LANGUAGE_MODEL: semantic rule")?;
        let exports = feature_values(&production["exports"])?;
        let empty = Features::new();
        let mut applicable = Vec::new();
        let mut groups = BTreeMap::<String, Vec<&Correspondence>>::new();
        for row in rows.iter() {
            if !compatible(&exports, domains, &row.features, &empty) { continue; }
            applicable.push(row);
            // WP09 induces a complete export signature from an annotated node.
            // Earlier abstractions still constrain new ones, but are never fit
            // observations. Repeating generalization cannot grow its evidence.
            if row.features.len() == exports.len() {
                groups.entry(digest("control-language-semantic-recipe", &row.value)?).or_default().push(row);
            }
        }
        let mut proposals = Vec::new();
        for witnesses in groups.into_values() {
            cancelled(cancel)?;
            if witnesses.len() < 2 { continue; }
            let recipe = &witnesses[0].value;
            let shared = common(&witnesses);
            if shared.len() == exports.len() { continue; }
            let conflicts = |mask: &Features| applicable.iter().filter(|row|
                &row.value != recipe && compatible(&exports, domains, mask, &row.features)
            ).count();
            let count = conflicts(&shared);
            if count == 0 {
                proposals.push(Projection { witnesses, conditions: shared, local: false });
                continue;
            }
            report.push(json!({"rule":rule,"state":"rejected-overgeneralization","competingRecipes":count,"witnesses":witnesses.len()}));

            // A global hull can erase a real semantic distinction. Split only
            // on observed contrasts, then intersect within each supported
            // family. Never infer that a missing value of a distinguishing
            // axis can be dropped merely because its alternatives are sparse.
            let mut families = BTreeMap::<_, Vec<&Correspondence>>::new();
            for row in witnesses {
                for (key, value) in &row.features {
                    if !shared.contains_key(key) {
                        families.entry((key, value)).or_default().push(row);
                    }
                }
            }
            let mut seen = std::collections::BTreeSet::new();
            for family in families.into_values().filter(|f| f.len() > 1) {
                cancelled(cancel)?;
                let mask = common(&family);
                if mask.len() == exports.len() || !seen.insert(mask.clone()) { continue; }
                if conflicts(&mask) > 0 { continue; }
                if exports.keys().filter(|k| !mask.contains_key(*k)).any(|k|
                    applicable.iter().filter_map(|row| row.features.get(k)).any(|value|
                        !family.iter().any(|row| row.features.get(k) == Some(value))
                    )
                ) { continue; }
                proposals.push(Projection { witnesses: family, conditions: mask, local: true });
            }
        }

        // Projections that miss each other's witnesses can still intersect in
        // a new cell. Reject both before appending either; never let traversal
        // order choose a meaning. Keep all original ambiguous observations.
        let mut accepted = Vec::new();
        for candidate in &proposals {
            cancelled(cancel)?;
            let recipe = &candidate.witnesses[0].value;
            let mask = &candidate.conditions;
            if applicable.iter().any(|row| &row.value == recipe && row.features == *mask) { continue; }
            if proposals.iter().any(|other| &other.witnesses[0].value != recipe &&
                compatible(&exports, domains, mask, &other.conditions)) {
                report.push(json!({"rule":rule,"state":"rejected-overgeneralization","conflict":"projection-overlap","remainingConditions":mask}));
                continue;
            }
            let mut sources = candidate.witnesses.iter().flat_map(|row| row.sources.iter().cloned()).collect::<Vec<_>>();
            sources.sort();
            sources.dedup();
            let removed = exports.keys().filter(|key| !mask.contains_key(*key)).collect::<Vec<_>>();
            report.push(json!({"rule":rule,"state":"fit-supported-abstraction","remainingConditions":mask,"varyingConditionsAbstracted":removed,
                "witnesses":candidate.witnesses.len(),"sources":sources,"contrastiveSubfamily":candidate.local,
                "operationalEffect":"existing inverse parser and generator can compose unfamiliar witnessed feature combinations"}));
            accepted.push(Correspondence { value: recipe.clone(), sources, features: mask.clone() });
        }
        rows.extend(accepted);
    }
    Ok(report)
}
