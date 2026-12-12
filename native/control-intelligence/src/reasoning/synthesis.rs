//! Executable integer-expression induction from observations. The hypothesis
//! language includes guarded control flow and rational polynomial leaves. A fit
//! is never presented as proof of unseen generalization.
use super::{algebra, array, cancelled, field, guarded};
use num_bigint::BigInt;
use num_traits::{One, ToPrimitive, Zero};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::atomic::AtomicBool,
};
const SAFE: i64 = 9_007_199_254_740_991;

pub(super) fn integer(v: &Value) -> Result<i64, String> {
    let n = if let Some(s) = v.as_str() {
        s.parse::<i64>()
            .map_err(|_| "E_TYPE: expected safe integer")?
    } else {
        v.as_i64().ok_or("E_TYPE: expected safe integer")?
    };
    if n.unsigned_abs() > SAFE as u64 {
        return Err(
            "E_RANGE: shared checked integer execution requires magnitude <= 2^53-1".into(),
        );
    }
    Ok(n)
}
fn term_powers(
    vars: usize,
    degree: usize,
    prefix: &mut Vec<usize>,
    out: &mut Vec<Vec<usize>>,
    capacity: Option<usize>,
    cancel: &AtomicBool,
) -> Result<bool, String> {
    cancelled(cancel)?;
    if vars == 0 {
        if degree == 0 {
            if capacity.is_some_and(|cap| out.len() >= cap) {
                return Ok(false);
            }
            out.push(prefix.clone())
        }
        return Ok(true);
    }
    if vars == 1 {
        if capacity.is_some_and(|cap| out.len() >= cap) {
            return Ok(false);
        }
        prefix.push(degree);
        out.push(prefix.clone());
        prefix.pop();
        return Ok(true);
    }
    for exponent in (0..=degree).rev() {
        prefix.push(exponent);
        let admitted = term_powers(vars - 1, degree - exponent, prefix, out, capacity, cancel)?;
        prefix.pop();
        if !admitted {
            return Ok(false);
        }
    }
    Ok(true)
}
fn monomial(powers: &[usize], input: &[i64]) -> BigInt {
    powers.iter().zip(input).fold(BigInt::one(), |s, (&n, &x)| {
        s * BigInt::from(x).pow(n as u32)
    })
}
fn constant(v: i64) -> Value {
    json!({"op":"const","value":v})
}
fn node(op: &str, a: Value, b: Value) -> Value {
    json!({"op":op,"args":[a,b]})
}
pub(super) fn render(expr: &Value) -> Result<String, String> {
    match expr["op"].as_str().ok_or("E_EXPRESSION")? {
        "const" => Ok(integer(field(expr, "value")?)?.to_string()),
        "input" => Ok(expr["name"].as_str().ok_or("E_EXPRESSION")?.to_owned()),
        "if_lt" => {
            let name = expr["name"]
                .as_str()
                .ok_or("E_EXPRESSION: guard variable")?;
            validate_vars(&[name.to_owned()])?;
            let threshold = integer(field(expr, "threshold")?)?;
            let args = array(expr, "args")?;
            if args.len() != 2 {
                return Err("E_EXPRESSION: guard branches".into());
            }
            Ok(format!(
                "(if {name} < {threshold} then {} else {})",
                render(&args[0])?,
                render(&args[1])?
            ))
        }
        "add" | "sub" | "mul" | "quot" => {
            let args = array(expr, "args")?;
            if args.len() != 2 {
                return Err("E_EXPRESSION: binary arity".into());
            }
            let a = render(&args[0])?;
            let b = render(&args[1])?;
            Ok(if expr["op"] == "quot" {
                format!("quot({a},{b})")
            } else {
                format!(
                    "({a} {} {b})",
                    match expr["op"].as_str().unwrap() {
                        "add" => "+",
                        "sub" => "-",
                        _ => "*",
                    }
                )
            })
        }
        _ => Err("E_EXPRESSION: unsupported construction".into()),
    }
}
fn big_gcd(mut a: BigInt, mut b: BigInt) -> BigInt {
    while !b.is_zero() {
        let r = &a % &b;
        a = b;
        b = r;
    }
    if a < BigInt::zero() {
        -a
    } else {
        a
    }
}
pub(super) fn fit_expression(
    vars: &[String],
    powers: &[Vec<usize>],
    coefficients: &[Value],
) -> Result<(Value, Value), String> {
    let mut fractions = Vec::new();
    let mut denominator = BigInt::one();
    for c in coefficients {
        let s = c.as_str().ok_or("E_VERIFY: rational coefficient")?;
        let (a, b) = s.split_once('/').unwrap_or((s, "1"));
        let a = a.parse::<BigInt>().map_err(|_| "E_VERIFY")?;
        let b = b.parse::<BigInt>().map_err(|_| "E_VERIFY")?;
        denominator = (&denominator / big_gcd(denominator.clone(), b.clone())) * &b;
        fractions.push((a, b));
    }
    let mut expression = None;
    let mut terms = Vec::new();
    for ((a, b), exponents) in fractions.iter().zip(powers) {
        let numerator = a * (&denominator / b);
        if numerator.is_zero() {
            continue;
        }
        let coefficient = numerator
            .to_i64()
            .filter(|x| x.unsigned_abs() <= SAFE as u64)
            .ok_or("E_RANGE: constructed coefficient exceeds shared safe-integer source runtime")?;
        let mut term = if coefficient == 1 {
            None
        } else {
            Some(constant(coefficient))
        };
        for (variable, &power) in vars.iter().zip(exponents) {
            for _ in 0..power {
                let factor = json!({"op":"input","name":variable});
                term = Some(match term {
                    None => factor,
                    Some(prior) => node("mul", prior, factor),
                });
            }
        }
        let term = term.unwrap_or_else(|| constant(1));
        expression = Some(match expression {
            None => term,
            Some(prior) => node("add", prior, term),
        });
        terms.push(json!({"powers":exponents,"coefficient_numerator":numerator.to_string()}));
    }
    let expression = expression.unwrap_or_else(|| constant(0));
    let d = denominator
        .to_i64()
        .filter(|x| *x > 0 && *x <= SAFE)
        .ok_or("E_RANGE: rational denominator exceeds shared safe-integer source runtime")?;
    Ok((
        if d == 1 {
            expression
        } else {
            node("quot", expression, constant(d))
        },
        json!({"terms":terms,"denominator":denominator.to_string()}),
    ))
}
pub(super) fn validate_vars(vars: &[String]) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for name in vars {
        if name.is_empty()
            || !name.as_bytes()[0].is_ascii_alphabetic()
            || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            || [
                "result", "if", "then", "else", "and", "or", "not", "quot", "int", "true", "false",
                "null",
            ]
            .contains(&name.as_str())
            || !seen.insert(name)
        {
            return Err("E_INPUT: distinct Asterion variable identifiers required".into());
        }
    }
    Ok(())
}
fn inputs(v: &Value, variables: &[String]) -> Result<Vec<i64>, String> {
    let map = field(v, "inputs")?
        .as_object()
        .ok_or("E_INPUT: inputs must be a record")?;
    if map.keys().collect::<BTreeSet<_>>() != variables.iter().collect::<BTreeSet<_>>() {
        return Err("E_INPUT: example signature differs from variables".into());
    }
    variables.iter().map(|name| integer(&map[name])).collect()
}
pub(super) fn synthesize(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    let examples = array(request, "examples")?;
    if examples.is_empty() {
        return Err(
            "E_INPUT: observations are required; no predecessor intelligence is assumed".into(),
        );
    }
    let variables = if let Some(v) = request.get("variables") {
        serde_json::from_value::<Vec<String>>(v.clone())
            .map_err(|e| format!("E_INPUT: variables: {e}"))?
    } else {
        field(&examples[0], "inputs")?
            .as_object()
            .ok_or("E_INPUT: inputs must be a record")?
            .keys()
            .cloned()
            .collect()
    };
    validate_vars(&variables)?;
    let xs = examples
        .iter()
        .map(|e| inputs(e, &variables))
        .collect::<Result<Vec<_>, _>>()?;
    let ys = examples
        .iter()
        .map(|e| integer(field(e, "output")?).map(|n| json!(n)))
        .collect::<Result<Vec<_>, _>>()?;
    let mut identical = BTreeMap::new();
    for (x, y) in xs.iter().zip(&ys) {
        if let Some(prior) = identical.insert(x.clone(), y.clone()) {
            if prior != *y {
                return Err(
                    "E_CONTRADICTION: identical inputs have conflicting observations".into(),
                );
            }
        }
    }
    match request.get("model") {
        None if request.get("max_splits").is_some() => {
            return guarded::synthesize(request, &variables, &ys, &identical, cancel);
        }
        None => (),
        Some(model) if model == "polynomial" && request.get("max_splits").is_none() => (),
        Some(model) if model == "piecewise_affine" => {
            return guarded::synthesize(request, &variables, &ys, &identical, cancel);
        }
        _ => return Err("E_INPUT: unsupported synthesis model".into()),
    }
    // n distinct points admit interpolation by total degree n-1. This extent
    // follows the observations; it is not a fixed intelligence ceiling.
    let max_degree = request
        .get("max_degree")
        .and_then(Value::as_u64)
        .map(|d| usize::try_from(d).map_err(|_| "E_RANGE: degree".to_owned()))
        .transpose()?
        .unwrap_or_else(|| identical.len().saturating_sub(1));
    if request
        .get("max_degree")
        .is_some_and(|v| v.as_u64().is_none())
        || request
            .get("start_degree")
            .is_some_and(|v| v.as_u64().is_none())
    {
        return Err("E_INPUT: degree controls must be nonnegative integers".into());
    }
    if max_degree > u32::MAX as usize {
        return Err(
            "E_RESOURCE: requested exponent exceeds addressable native polynomial construction"
                .into(),
        );
    }
    let start_degree = request
        .get("start_degree")
        .and_then(Value::as_u64)
        .unwrap_or(0) as usize;
    let memory = request.get("memory_bytes").and_then(Value::as_u64);
    // The exact solver keeps an m*m left-multiplication certificate alongside
    // both original and working feature matrices. Admit that working set before
    // constructing monomials, and preserve the same host grant in the solver.
    let rows = examples.len() as u128;
    let certificate_bytes = (rows * rows + rows * 3) * 256;
    if memory.is_some_and(|grant| certificate_bytes > grant as u128) {
        return Ok(
            json!({"schema":"asterion.control.induction-result/1","status":"resource_blocked","next_degree":start_degree,
        "reason":"exact-solver certificate admission exceeds the host memory grant","estimated_matrix_bytes":certificate_bytes.to_string(),"memory_grant":memory,
        "continuation":{"start_degree":start_degree,"max_degree":max_degree},"candidate_constructed":false}),
        );
    }
    let mut powers = Vec::new();
    let mut matrix = vec![Vec::<Value>::new(); examples.len()];
    let mut fitted = None;
    for degree in 0..=max_degree {
        cancelled(cancel)?;
        let mut new = Vec::new();
        let remaining = memory.map(|bytes| {
            (((bytes as u128).saturating_sub(certificate_bytes) / (rows * 512)) as usize)
                .saturating_sub(powers.len())
        });
        let admitted = term_powers(
            variables.len(),
            degree,
            &mut Vec::new(),
            &mut new,
            remaining,
            cancel,
        )?;
        if !admitted {
            return Ok(
                json!({"schema":"asterion.control.induction-result/1","status":"resource_blocked","next_degree":degree,"reason":"feature-matrix admission exceeds the host memory grant","memory_grant":memory,"continuation":{"start_degree":degree,"max_degree":max_degree},"candidate_constructed":false}),
            );
        }
        if let Some(memory) = memory {
            let estimated = certificate_bytes + (powers.len() + new.len()) as u128 * rows * 512;
            if estimated > memory as u128 {
                return Ok(
                    json!({"schema":"asterion.control.induction-result/1","status":"resource_blocked","next_degree":degree,"reason":"feature-matrix admission exceeds the host memory grant","estimated_matrix_bytes":estimated.to_string(),"memory_grant":memory,"continuation":{"start_degree":degree,"max_degree":max_degree},"candidate_constructed":false}),
                );
            }
        }
        for exponents in &new {
            cancelled(cancel)?;
            for (row, x) in matrix.iter_mut().zip(&xs) {
                row.push(json!(monomial(exponents, x).to_string()));
            }
        }
        powers.extend(new);
        if degree < start_degree {
            continue;
        }
        if let Some(coefficients) = algebra::fit_coefficients(&matrix, &ys, cancel, memory)? {
            fitted = Some((degree, coefficients));
            break;
        }
        // The existing Android competence flow supplies observations, not a
        // model selector. Before attempting high-degree interpolation, look
        // for an overdetermined low-complexity branch structure. The search
        // is chosen by acquisition data alone: never retry a different model
        // because a held-out result disagreed with a frozen candidate.
        if degree == 2
            && request.get("model").is_none()
            && request.get("max_degree").is_none()
            && request.get("start_degree").is_none()
            && !variables.is_empty()
            && identical.len() / (variables.len() + 2) >= 2
        {
            let alternative = guarded::synthesize(request, &variables, &ys, &identical, cancel)?;
            if alternative["status"] != "no_fit_in_requested_search"
                && alternative["status"] != "resource_blocked"
            {
                return Ok(alternative);
            }
        }
    }
    let Some((degree, coefficients)) = fitted else {
        return Ok(
            json!({"schema":"asterion.control.induction-result/1","status":"no_fit_in_requested_search","max_degree":max_degree,"candidate_constructed":false,"general_impossibility_claimed":false,"continuation":{"start_degree":max_degree.saturating_add(1),"max_degree":max_degree.saturating_add(1)}}),
        );
    };
    let (expression, polynomial) = fit_expression(&variables, &powers, &coefficients)?;
    let mut result = exercise(request, &variables, &ys, &identical, &expression, cancel)?;
    result["hypothesis"] = json!("integer-valued polynomial expression");
    result["degree"] = json!(degree);
    result["polynomial"] = polynomial;
    result["limitations"].as_array_mut().unwrap().push(json!("Finite observations can admit multiple explanations; this selects a lowest-degree fit in the requested basis."));
    Ok(result)
}

/// Freeze, compile and execute the candidate before examining any validation
/// outputs. Both model families take the same path through the WP09 runtime.
pub(super) fn exercise(
    request: &Value,
    variables: &[String],
    ys: &[Value],
    identical: &BTreeMap<Vec<i64>, Value>,
    expression: &Value,
    cancel: &AtomicBool,
) -> Result<Value, String> {
    let examples = array(request, "examples")?;
    let expression_source = render(expression)?;
    let params = variables
        .iter()
        .map(|name| format!("{name}:int"))
        .collect::<Vec<_>>()
        .join(",");
    let source=format!("asterion 2;\npackage ControlSynth intelligence;\nexport fn predict({params}) -> int = {expression_source};\n");
    let dir = tempfile::tempdir().map_err(|e| format!("E_STORAGE: {e}"))?;
    let path = dir.path().join("candidate.asterion");
    let revision = asterion_store::compiler::compile(&source, &path, &[])
        .map_err(|e| format!("E_COMPILE: {e}"))?;
    let frozen_source_hash = asterion_store::persistence::hash(source.as_bytes());
    let package = asterion_store::Package::open(&path).map_err(|e| format!("E_PACKAGE: {e}"))?;
    let environment = asterion_store::executor::Environment::new(&package, &[])
        .map_err(|e| format!("E_EXECUTOR: {e}"))?;
    let budget = asterion_store::execution_budget::ExecutionBudget::from_request(
        request.get("execution_budget"),
    )
    .map_err(|e| e.to_string())?;
    let mut outputs = Vec::new();
    for (example, y) in examples.iter().zip(ys) {
        cancelled(cancel)?;
        let out = environment
            .run_budget(
                "ControlSynth/predict",
                field(example, "inputs")?,
                0,
                false,
                cancel,
                &budget,
            )
            .map_err(|e| format!("E_EXECUTE: {e}"))?;
        let value = out
            .get("value")
            .or_else(|| out.get("result"))
            .unwrap_or(&out);
        if value != y {
            return Err(format!("E_VERIFY: constructed shared program disagrees with observation: expected {y}, got {out}"));
        }
        outputs.push(out);
    }
    // Only AFTER source and revision are frozen may the host validation stage
    // inspect withheld expected outputs. No failure is fed back into fitting.
    let mut validation_results = Vec::new();
    let mut validation_passed = true;
    let mut validation_seen = BTreeSet::new();
    if let Some(validation) = request.get("validation") {
        for case in validation
            .as_array()
            .ok_or("E_INPUT: validation must be an array")?
        {
            cancelled(cancel)?;
            let values = inputs(case, variables)?;
            if identical.contains_key(&values) {
                return Err(
                    "E_EVALUATION: validation inputs overlap acquisition observations".into(),
                );
            }
            if !validation_seen.insert(values) {
                return Err(
                    "E_EVALUATION: repeated validation inputs do not supply independent evidence"
                        .into(),
                );
            }
            let expected = integer(field(case, "output")?)?;
            let outcome = environment.run_budget(
                "ControlSynth/predict",
                field(case, "inputs")?,
                0,
                false,
                cancel,
                &budget,
            );
            match outcome {
                Ok(receipt) => {
                    let actual = receipt
                        .get("result")
                        .ok_or("E_VERIFY: missing shared execution result")?;
                    let passed = actual == &json!(expected);
                    validation_passed &= passed;
                    validation_results.push(json!({"inputs":case["inputs"],"expected":expected,"actual":actual,"passed":passed,"receipt":receipt}));
                }
                Err(error) => {
                    cancelled(cancel)?;
                    validation_passed = false;
                    validation_results.push(json!({"inputs":case["inputs"],"expected":expected,"passed":false,"error":error.to_string()}));
                }
            }
        }
    }
    let validation_count = validation_results.len();
    validation_passed &= validation_count > 0;
    let predictions = if let Some(predict) = request.get("predict") {
        let predict = predict
            .as_array()
            .ok_or("E_INPUT: predict must be an array of input records")?;
        predict
            .iter()
            .map(|input| {
                inputs(&json!({"inputs":input}), variables)?;
                environment
                    .run_budget("ControlSynth/predict", input, 0, false, cancel, &budget)
                    .map_err(|e| format!("E_EXECUTE: {e}"))
            })
            .collect::<Result<Vec<_>, String>>()?
    } else {
        Vec::new()
    };
    Ok(
        json!({"schema":"asterion.control.induction-result/1","status":if validation_count>0&&!validation_passed{"candidate_rejected"}else{"candidate_constructed"},"candidate_constructed":true,
        "variables":variables,"expression":expression,"source":source,"source_sha256":frozen_source_hash,"package_revision":revision,"entrypoint":"ControlSynth/predict","executed_observations":outputs,"predictions":predictions,"validation":validation_results,
        "verification":{"shared_compiler_executed":true,"shared_executor_executed":true,"observations_reproduced":true,"observations_agree":true,"observations":examples.len(),"validation_passed":validation_passed,"validation_status":if validation_count==0{"unexecuted"}else if validation_passed{"passed"}else{"failed"},"case_count":validation_count,"validation_excluded_from_fit":true,"validation_acquisition_overlap":false,"frozen_source_sha256":frozen_source_hash,"unseen_generalization_established":false},
        // Every leaf is a polynomial or a quotient by a positive constant.
        // Evolution verifies the guards and each leaf independently.
        "evolution_compatible":true,
        "limitations":["Predictions are hypotheses until checked against independently observed outcomes.","Construction currently targets checked safe-integer Asterion source; coefficient/range failures remain explicit."],"external_intelligence_used":false}),
    )
}
