//! Select a next empirical experiment where executable hypotheses disagree.
//! Computed predictions remain hypotheses; no observation is invented.
use super::{array, cancelled, field, synthesis, text};
use num_bigint::BigInt;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::atomic::AtomicBool,
};

fn validate_expression(
    expression: &Value,
    variables: &BTreeSet<&String>,
    cancel: &AtomicBool,
) -> Result<(), String> {
    cancelled(cancel)?;
    match text(expression, "op")? {
        "input" => {
            let name = text(expression, "name")?;
            if !variables.iter().any(|v| v.as_str() == name) {
                return Err("E_SCOPE: hypothesis references undeclared variable".into());
            }
        }
        "const" => {
            field(expression, "value")?
                .as_i64()
                .ok_or("E_TYPE: integer constant")?;
        }
        "if_lt" | "add" | "sub" | "mul" | "quot" => {
            if expression["op"] == "if_lt" {
                let name = text(expression, "name")?;
                if !variables.iter().any(|v| v.as_str() == name) {
                    return Err("E_SCOPE: split references undeclared variable".into());
                }
                field(expression, "threshold")?
                    .as_i64()
                    .ok_or("E_TYPE: integer threshold")?;
            }
            let args = array(expression, "args")?;
            if args.len() != 2 {
                return Err("E_TYPE: binary expression".into());
            }
            for arg in args {
                validate_expression(arg, variables, cancel)?;
            }
        }
        _ => return Err("E_CAPABILITY: unsupported hypothesis expression".into()),
    }
    Ok(())
}
pub(super) fn discriminate(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    let candidates = array(request, "candidates")?;
    let points = array(request, "points")?;
    if candidates.len() < 2 {
        return Err("E_INPUT: at least two independently identified hypotheses required".into());
    }
    if points.is_empty() {
        return Err("E_INPUT: proposed feasible experiment points required".into());
    }
    let first = points[0]
        .as_object()
        .ok_or("E_TYPE: experiment point must be an input record")?;
    let variables = first.keys().cloned().collect::<Vec<_>>();
    synthesis::validate_vars(&variables)?;
    let vars = variables.iter().collect::<BTreeSet<_>>();
    let mut points_seen = BTreeSet::new();
    for point in points {
        let map = point
            .as_object()
            .ok_or("E_TYPE: experiment point must be an input record")?;
        if map.keys().collect::<BTreeSet<_>>() != vars {
            return Err("E_TYPE: every proposed experiment must share one input signature".into());
        }
        for value in map.values() {
            let value = value
                .as_i64()
                .ok_or("E_TYPE: safe integer experiment input required")?;
            if value.unsigned_abs() > 9_007_199_254_740_991 {
                return Err("E_RANGE: shared checked integer experiment input".into());
            }
        }
        if !points_seen.insert(point.to_string()) {
            return Err("E_INPUT: duplicate experiment points".into());
        }
    }
    let signature = variables
        .iter()
        .map(|name| format!("{name}:int"))
        .collect::<Vec<_>>()
        .join(",");
    let work = tempfile::tempdir().map_err(|e| format!("E_STORAGE: {e}"))?;
    let mut ids = BTreeSet::new();
    let mut packages = Vec::new();
    let mut frozen = Vec::new();
    for (i, candidate) in candidates.iter().enumerate() {
        cancelled(cancel)?;
        let id = text(candidate, "id")?;
        if id.is_empty() || !ids.insert(id.to_owned()) {
            return Err("E_ID: distinct nonempty hypothesis ids required".into());
        }
        let expression = field(candidate, "expression")?;
        validate_expression(expression, &vars, cancel)?;
        let body = synthesis::render(expression)?;
        let package_name = format!("ControlHypothesis{i}");
        let source=format!("asterion 2; package {package_name} intelligence; export fn predict({signature}) -> int = {body};");
        let path = work.path().join(format!("hypothesis-{i}.asterion"));
        let revision = asterion_store::compiler::compile(&source, &path, &[])
            .map_err(|e| format!("E_COMPILE: {e}"))?;
        let package =
            asterion_store::Package::open(&path).map_err(|e| format!("E_PACKAGE: {e}"))?;
        frozen.push(json!({"id":id,"source_sha256":asterion_store::persistence::hash(source.as_bytes()),"package_revision":revision}));
        packages.push((id.to_owned(), package_name, package));
    }
    let budget = asterion_store::execution_budget::ExecutionBudget::from_request(
        request.get("execution_budget"),
    )
    .map_err(|e| e.to_string())?;
    let mut experiments = Vec::new();
    for (index, point) in points.iter().enumerate() {
        cancelled(cancel)?;
        let mut outcomes = Vec::new();
        let mut groups = BTreeMap::<String, Vec<String>>::new();
        let mut min = None::<i64>;
        let mut max = None::<i64>;
        let mut execution_failed = false;
        for (id, name, package) in &packages {
            cancelled(cancel)?;
            let environment = asterion_store::executor::Environment::new(package, &[])
                .map_err(|e| format!("E_EXECUTOR: {e}"))?;
            match environment.run_budget(
                &format!("{name}/predict"),
                point,
                0,
                false,
                cancel,
                &budget,
            ) {
                Ok(receipt) => {
                    let value = receipt["result"]
                        .as_i64()
                        .ok_or("E_VERIFY: hypothesis output type")?;
                    min = Some(min.map_or(value, |x| x.min(value)));
                    max = Some(max.map_or(value, |x| x.max(value)));
                    groups
                        .entry(value.to_string())
                        .or_default()
                        .push(id.clone());
                    outcomes.push(json!({"hypothesis":id,"predicted":value,"receipt":receipt}));
                }
                Err(error) => {
                    let error = error.to_string();
                    if error.contains("E_CANCELLED") {
                        return Err(error);
                    }
                    // Execution failures are not predictions; a failed witness
                    // must not make an experiment look more informative.
                    execution_failed = true;
                    outcomes.push(json!({"hypothesis":id,"error":error}));
                }
            }
        }
        let spread = min.zip(max).map_or_else(
            || BigInt::from(0),
            |(lo, hi)| BigInt::from(hi) - BigInt::from(lo),
        );
        let score = if execution_failed { 0 } else { groups.len() };
        experiments.push((score,spread,index,json!({"input":point,"outcomes":outcomes,"all_predictions_executed":!execution_failed,"distinct_outcomes":groups.len(),"hypothesis_partitions":groups,"numeric_spread":min.zip(max).map(|(lo,hi)|(BigInt::from(hi)-BigInt::from(lo)).to_string()),"observed":false})));
    }
    experiments.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| a.2.cmp(&b.2))
    });
    let useful = experiments.iter().filter(|e| e.0 > 1).count();
    Ok(
        json!({"schema":"asterion.control.experiment-design/1","status":if useful==0{"no_discriminating_point"}else{"experiments_ranked"},"frozen_hypotheses":frozen,"ranked_experiments":experiments.into_iter().map(|e|e.3).collect::<Vec<_>>(),"discriminating_points":useful,
        "selection_criterion":"require every hypothesis to execute, then maximize distinct hypothesis predictions, then exact numerical separation; no probability model assumed",
        "verification":{"shared_compiler_executed":true,"shared_executor_executed":true,"hypotheses_frozen_before_predictions":true,"empirical_observations_performed":false},
        "next_action":if useful==0 {"No fully executed point separates the hypotheses. Check errors or propose different inputs."} else {"Obtain an authorized independent observation at a feasible discriminating input, then compare the observed value with these frozen predictions."},"hypotheses_are_not_facts":true}),
    )
}
