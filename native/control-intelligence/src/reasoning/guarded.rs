//! Infer a small deterministic decision program, not a table of observations.
//! Search by increasing branch count. A branch only separates observed values;
//! each terminal affine function must have uniquely determined coefficients.
//! No validation case or experiment outcome is visible to the search.
use super::{algebra, array, cancelled, experiments, synthesis};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
    sync::atomic::AtomicBool,
};

enum Tree {
    Leaf(Value, Vec<usize>),
    Guard {
        name: String,
        first_high: i64,
        last_low: i64,
        first_high_sample: usize,
        children: [Rc<Tree>; 2],
    },
}

impl Tree {
    // All integer thresholds in [last_low+1,first_high] route the acquisition
    // cases identically. Change one interval endpoint at a time for new tests.
    fn expression(&self, alternate: Option<usize>, gap: &mut usize) -> Value {
        match self {
            Self::Leaf(expr, _) => expr.clone(),
            Self::Guard {
                name,
                first_high,
                last_low,
                children,
                ..
            } => {
                let mut threshold = *first_high;
                if last_low + 1 < *first_high {
                    if Some(*gap) == alternate {
                        threshold = last_low + 1;
                    }
                    *gap += 1;
                }
                let left = children[0].expression(alternate, gap);
                let right = children[1].expression(alternate, gap);
                json!({"op":"if_lt","name":name,"threshold":threshold,"args":[left,right]})
            }
        }
    }

    // The nearest pair of boundary samples can have the same values
    // on every non-split axis. Reuse an independent affine basis from
    // each descendant leaf so such a coincidence cannot hide a simple
    // affine disagreement. No new outcomes are inferred from the rows.
    fn anchors(&self, out: &mut Vec<usize>) {
        match self {
            Self::Leaf(_, pivots) => out.extend_from_slice(pivots),
            Self::Guard { children, .. } => {
                for child in children {
                    child.anchors(out);
                }
            }
        }
    }

    /// Generate test proposals from the acquired input hull only. These
    /// integer assignments are not claims of feasible physical experiments.
    fn probes(
        &self,
        variables: &[String],
        samples: &[(&Vec<i64>, &Value)],
        out: &mut BTreeSet<Vec<i64>>,
        balanced: bool,
        windows: &mut Vec<Value>,
    ) {
        if let Self::Guard {
            name,
            first_high,
            last_low,
            first_high_sample,
            children,
        } = self
        {
            if last_low + 1 < *first_high {
                let col = variables
                    .iter()
                    .position(|v| v == name)
                    .expect("guard comes from input signature");
                let low = last_low + 1;
                let high = *first_high;
                let mut propose = |anchor: usize, value: i64| {
                    if value >= low && value < high {
                        let mut probe = samples[anchor].0.clone();
                        probe[col] = value;
                        out.insert(probe);
                    }
                };
                if balanced {
                    // Same pre-order as expression(): each alternate moves
                    // exactly one threshold, keeping all other guards fixed.
                    windows.push(json!({"name":name, "low":low, "high":high,
                        "alternate":format!("alternate-{}",windows.len())}));
                    // Adjacent integers catch a crossing where the two
                    // programs give the same answer at the midpoint. Try
                    // projections from both sides of a multivariate gap.
                    let mid = low + (high - low - 1) / 2;
                    let mut anchors = Vec::new();
                    if variables.len() > 1 {
                        self.anchors(&mut anchors);
                    }
                    anchors.push(*first_high_sample);
                    for anchor in anchors {
                        for value in [mid, mid - 1, mid + 1, low, high - 1] {
                            propose(anchor, value);
                        }
                    }
                } else {
                    propose(*first_high_sample, low);
                    propose(*first_high_sample, high - 1);
                }
            }
            for child in children {
                child.probes(variables, samples, out, balanced, windows);
            }
        }
    }

    fn path(&self, input: &Value) -> Result<String, String> {
        let mut path = String::new();
        let mut node = self;
        while let Self::Guard {
            name,
            first_high,
            children,
            ..
        } = node
        {
            let n = synthesis::integer(&input[name])?;
            let branch = usize::from(n >= *first_high);
            path.push(if branch == 0 { 'L' } else { 'R' });
            node = &children[branch];
        }
        Ok(path)
    }
}

type Memo = BTreeMap<(Vec<usize>, usize), Option<Rc<Tree>>>;
struct Search<'a> {
    variables: &'a [String],
    samples: Vec<(&'a Vec<i64>, &'a Value)>,
    powers: Vec<Vec<usize>>,
    memo: Memo,
    support: usize,
    remaining_bytes: u128,
    remaining_work: u128,
    cancel: &'a AtomicBool,
}

impl Search<'_> {
    fn charge(&mut self, work: u128, retained_bytes: u128) -> Result<(), String> {
        cancelled(self.cancel)?;
        self.remaining_work = self
            .remaining_work
            .checked_sub(work)
            .ok_or("E_RESOURCE: guarded search work grant exceeded")?;
        self.remaining_bytes = self
            .remaining_bytes
            .checked_sub(retained_bytes)
            .ok_or("E_RESOURCE: guarded search memory admission exceeded")?;
        Ok(())
    }

    fn find(&mut self, ids: &[usize], splits: usize) -> Result<Option<Rc<Tree>>, String> {
        self.charge(ids.len() as u128 + 1, 0)?;
        let key = (ids.to_vec(), splits);
        if let Some(result) = self.memo.get(&key) {
            return Ok(result.clone());
        }
        self.charge(1, 256 + 8 * ids.len() as u128)?;
        let result = self.fit(ids, splits)?;
        self.memo.insert(key, result.clone());
        Ok(result)
    }

    fn fit(&mut self, ids: &[usize], splits: usize) -> Result<Option<Rc<Tree>>, String> {
        let width = self.variables.len() + 1;
        if ids.len() / self.support <= splits {
            return Ok(None);
        }
        if splits == 0 {
            self.charge(ids.len() as u128 * (width as u128).pow(2), 0)?;
            let Some(fit) = algebra::unique_affine(ids, &self.samples, self.cancel)? else {
                return Ok(None);
            };
            self.charge(
                1,
                4096 * width as u128 + self.variables.iter().map(|n| n.len() as u128).sum::<u128>(),
            )?;
            let (expr, _) =
                synthesis::fit_expression(self.variables, &self.powers, &fit.coefficients)?;
            return Ok(Some(Rc::new(Tree::Leaf(expr, fit.pivots))));
        }
        for col in 0..self.variables.len() {
            self.charge(ids.len() as u128 * (ids.len().ilog2() as u128 + 1), 0)?;
            let levels = ids
                .iter()
                .map(|&i| self.samples[i].0[col])
                .collect::<BTreeSet<_>>();
            let mut last = None;
            for first_high in levels {
                let Some(last_low) = last.replace(first_high) else {
                    continue;
                };
                self.charge(ids.len() as u128 + splits as u128, 0)?;
                let (low, high): (Vec<_>, Vec<_>) = ids
                    .iter()
                    .copied()
                    .partition(|&id| self.samples[id].0[col] < first_high);
                for l in 0..splits {
                    let r = splits - 1 - l;
                    if low.len() / self.support <= l || high.len() / self.support <= r {
                        continue;
                    }
                    let Some(left) = self.find(&low, l)? else {
                        continue;
                    };
                    let Some(right) = self.find(&high, r)? else {
                        continue;
                    };
                    self.charge(1, 160 + self.variables[col].len() as u128)?;
                    let first_high_sample = high
                        .iter()
                        .copied()
                        .find(|&id| self.samples[id].0[col] == first_high)
                        .ok_or("E_VERIFY: split boundary observation missing")?;
                    return Ok(Some(Rc::new(Tree::Guard {
                        name: self.variables[col].clone(),
                        first_high,
                        last_low,
                        first_high_sample,
                        children: [left, right],
                    })));
                }
            }
        }
        Ok(None)
    }
}

fn grant(request: &Value, name: &str, fallback: u64) -> Result<u64, String> {
    request.get(name).map_or(Ok(fallback), |v| {
        v.as_u64()
            .ok_or_else(|| format!("E_INPUT: nonnegative integer {name} required"))
    })
}

pub(super) fn synthesize(
    request: &Value,
    variables: &[String],
    ys: &[Value],
    identical: &BTreeMap<Vec<i64>, Value>,
    cancel: &AtomicBool,
) -> Result<Value, String> {
    if variables.is_empty()
        || request.get("max_degree").is_some()
        || request.get("start_degree").is_some()
    {
        return Err("E_INPUT: piecewise_affine requires input variables and uses max_splits, not degree controls".into());
    }
    let width = variables.len() + 1;
    let n = identical.len();
    let memory = grant(
        request,
        "memory_bytes",
        asterion_store::operative::Limits::default().memory_bytes,
    )?;
    let work = grant(request, "maximumWork", 5_000_000)?;
    // The pinned WP09 source compiler accepts up to 16 conditions per
    // expression. This is a compilation constraint, not a confidence score.
    let requested = grant(request, "max_splits", 16)?;
    // The automatic path competes with polynomial interpolation. Require
    // extra evidence in every region rather than using two points to draw
    // an arbitrary line or an equivalent higher-dimensional interpolation.
    let automatic = request.get("model").is_none() && request.get("max_splits").is_none();
    let support = width + usize::from(automatic);
    let extent = (n / support).saturating_sub(1);
    let maximum = requested.min(16).min(extent as u64) as usize;
    let blocked = |reason: &str, splits: usize| {
        json!({"schema":"asterion.control.induction-result/1",
        "status":"resource_blocked","candidate_constructed":false,"model":"piecewise_affine",
        "memory_grant":memory,"work_grant":work,"reason":reason,"searching_splits":splits,
        "max_splits":maximum,"general_impossibility_claimed":false})
    };
    // Reserve working space for the exact reduced basis, exponent vectors,
    // input partitions and their active ancestors before constructing them.
    let working = (width as u128).pow(2) * 512 + n as u128 * 256 * (maximum as u128 + 1);
    if working > memory as u128 {
        return Ok(blocked("exact affine basis and partition admission", 0));
    }
    let mut powers = vec![vec![0; variables.len()]; width];
    for i in 0..variables.len() {
        powers[i + 1][i] = 1;
    }
    let mut search = Search {
        variables,
        samples: identical.iter().collect(),
        powers,
        memo: BTreeMap::new(),
        support,
        remaining_bytes: memory as u128 - working,
        remaining_work: work as u128,
        cancel,
    };
    let ids = (0..n).collect::<Vec<_>>();
    for splits in 0..=maximum {
        let tree = match search.find(&ids, splits) {
            Ok(Some(tree)) => tree,
            Ok(None) => continue,
            Err(e) if e.starts_with("E_RESOURCE:") => return Ok(blocked(&e, splits)),
            Err(e) => return Err(e),
        };
        let states = search.memo.len();
        let spent = work - search.remaining_work as u64;
        let mut gaps = 0;
        let expression = tree.expression(None, &mut gaps);
        let provided = request.get("experiment_points");
        let mut proposed = BTreeSet::new();
        let balanced = request["probe_strategy"] == "balanced_thresholds";
        let mut windows = Vec::new();
        if gaps > 0 && provided.is_none() {
            if balanced && width > 2 {
                let max_probes = (gaps as u128) * 5 * ((splits as u128 + 1) * width as u128 + 1);
                if max_probes * (96 + 8 * width as u128) > search.remaining_bytes {
                    return Ok(blocked("guarded projection admission", splits));
                }
            }
            tree.probes(
                variables,
                &search.samples,
                &mut proposed,
                balanced,
                &mut windows,
            );
        }
        drop(search);
        let mut result =
            synthesis::exercise(request, variables, ys, identical, &expression, cancel)?;
        result["hypothesis"] =
            json!("axis-aligned guarded affine program with checked integer quotient leaves");
        result["search"] = json!({"model":"piecewise_affine","splits":splits,"max_splits":maximum,
            "ambiguous_thresholds":gaps,"distinct_observations":n,"subproblems":states,
            "automatic_selection":automatic,"minimum_distinct_inputs_per_leaf":support,
            "estimated_work_units":spent,"minimum_supported_splits":true,"unique_model_claimed":false});
        if balanced {
            result["search"]["threshold_windows"] = Value::Array(windows);
        }
        let mut covered = BTreeSet::new();
        for case in array(&result, "validation")? {
            if case["passed"] == true {
                covered.insert(tree.path(&case["inputs"])?);
            }
        }
        let leaves = splits + 1;
        let verification = &mut result["verification"];
        verification["covered_leaves"] = json!(covered.len());
        verification["required_leaves"] = json!(leaves);
        if verification["validation_passed"] == true && covered.len() != leaves {
            verification["validation_passed"] = json!(false);
            verification["validation_status"] = json!("incomplete_branch_coverage");
            result["status"] = json!("qualification_blocked");
        }
        result["limitations"].as_array_mut().unwrap().push(json!("Each leaf requires full affine rank; branch count is minimized. Alternative thresholds or structures can fit the same observations. Validation is finite, not proof of target behavior."));
        if gaps == 0 && provided.is_some() {
            result["experiments"] =
                json!({"status":"no_threshold_gap","unique_model_claimed":false});
        } else if gaps > 0 {
            let count = match provided {
                Some(points) => points
                    .as_array()
                    .ok_or("E_INPUT: experiment_points must be an array")?
                    .len(),
                None => proposed.len(),
            };
            if balanced {
                // In addition to search, charge one unit per proposed
                // execution. Each shared execution has its own budget.
                let executions = (gaps as u64 + 1).saturating_mul(count as u64);
                if executions > work - spent {
                    result["experiments"] = json!({"status":"resource_blocked","work_grant":work,
                        "reason":"guarded probe work grant exceeded","empirical_observations_performed":false});
                    return Ok(result);
                }
                result["search"]["estimated_work_units"] = json!(spent + executions);
            }
            let estimate =
                (gaps as u128 + 1) * (count as u128 * 4096 + width as u128 * 4096 * leaves as u128);
            if estimate > memory as u128 {
                result["experiments"] = json!({"status":"resource_blocked","estimated_bytes":estimate.to_string(),
                    "memory_grant":memory,"empirical_observations_performed":false});
                return Ok(result);
            }
            let points = provided.cloned().unwrap_or_else(|| {
                Value::Array(
                    proposed
                        .into_iter()
                        .map(|row| {
                            let mut point = json!({});
                            for (key, n) in variables.iter().zip(row) {
                                point[key] = json!(n);
                            }
                            point
                        })
                        .collect(),
                )
            });
            let mut candidates = vec![json!({"id":"selected","expression":expression})];
            for gap in 0..gaps {
                cancelled(cancel)?;
                let mut index = 0;
                candidates.push(json!({"id":format!("alternate-{gap}"),"expression":tree.expression(Some(gap), &mut index)}));
            }
            let mut design = json!({"candidates":candidates,"points":points});
            if let Some(budget) = request.get("execution_budget") {
                design["execution_budget"] = budget.clone();
            }
            let mut report = experiments::discriminate(&design, cancel)?;
            report["point_origin"] = json!(if provided.is_some() {
                "caller"
            } else if balanced {
                "acquisition_gap_bisection"
            } else {
                "acquisition_gap_endpoints"
            });
            report["real_world_feasibility_verified"] = json!(false);
            result["experiments"] = report;
        }
        return Ok(result);
    }
    if requested > 16 && extent > 16 {
        return Ok(blocked("WP09 source conditional limit", maximum));
    }
    Ok(
        json!({"schema":"asterion.control.induction-result/1","status":"no_fit_in_requested_search",
        "candidate_constructed":false,"model":"piecewise_affine","max_splits":maximum,
        "minimum_distinct_inputs_per_leaf":support,"full_rank_required":true,"general_impossibility_claimed":false}),
    )
}
