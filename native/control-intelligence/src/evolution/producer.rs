//! Candidate construction only. It has no access to the verifier's generated
//! cases, current-pointer mutation, trusted evidence, or candidate election.
use super::{Domain, Expr, Meter, SAFE};
use num_bigint::BigInt;
use num_traits::{One, ToPrimitive, Zero};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

type Monomial = Vec<u32>;
type Polynomial = BTreeMap<Monomial, BigInt>;

fn constant(value: i64) -> Expr { Expr::Const { value } }
fn add(left: Expr, right: Expr) -> Expr {
    match (&left, &right) {
        (Expr::Const { value: 0 }, _) => right,
        (_, Expr::Const { value: 0 }) => left,
        (Expr::Const { value: a }, Expr::Const { value: b }) => {
            a.checked_add(*b).filter(|n| n.unsigned_abs() <= SAFE as u64)
                .map(constant).unwrap_or_else(|| Expr::Add { args: [Box::new(left), Box::new(right)] })
        }
        _ => Expr::Add { args: [Box::new(left), Box::new(right)] },
    }
}
fn multiply(left: Expr, right: Expr) -> Expr {
    match (&left, &right) {
        (Expr::Const { value: 0 }, _) | (_, Expr::Const { value: 0 }) => constant(0),
        (Expr::Const { value: 1 }, _) => right,
        (_, Expr::Const { value: 1 }) => left,
        (Expr::Const { value: a }, Expr::Const { value: b }) => {
            a.checked_mul(*b).filter(|n| n.unsigned_abs() <= SAFE as u64)
                .map(constant).unwrap_or_else(|| Expr::Mul { args: [Box::new(left), Box::new(right)] })
        }
        _ => Expr::Mul { args: [Box::new(left), Box::new(right)] },
    }
}
fn local(expr: &Expr, meter: &mut Meter<'_>) -> Result<Expr, String> {
    meter.charge(1)?;
    Ok(match expr {
        Expr::Add { args } => add(local(&args[0], meter)?, local(&args[1], meter)?),
        Expr::Mul { args } => multiply(local(&args[0], meter)?, local(&args[1], meter)?),
        Expr::Sub { args } => {
            let a = local(&args[0], meter)?;
            let b = local(&args[1], meter)?;
            if a == b { constant(0) }
            else if b == constant(0) { a }
            else if let (Expr::Const { value: x }, Expr::Const { value: y }) = (&a, &b) {
                x.checked_sub(*y).filter(|n| n.unsigned_abs() <= SAFE as u64).map(constant)
                    .unwrap_or_else(|| Expr::Sub { args: [Box::new(a), Box::new(b)] })
            } else { Expr::Sub { args: [Box::new(a), Box::new(b)] } }
        }
        _ => expr.clone(),
    })
}

fn insert(poly: &mut Polynomial, monomial: Monomial, coefficient: BigInt, meter: &mut Meter<'_>) -> Result<(), String> {
    meter.charge(1 + coefficient.bits() / 64)?;
    let value = poly.entry(monomial.clone()).or_default();
    *value += coefficient;
    if value.is_zero() { poly.remove(&monomial); }
    Ok(())
}
fn expand(expr: &Expr, variables: &[String], meter: &mut Meter<'_>) -> Result<Polynomial, String> {
    meter.charge(1)?;
    let zero = vec![0; variables.len()];
    match expr {
        Expr::Const { value } => Ok(if *value == 0 { BTreeMap::new() } else { [(zero, BigInt::from(*value))].into() }),
        Expr::Input { name } => {
            let mut powers = zero;
            powers[variables.iter().position(|v| v == name).ok_or("E_SCOPE: producer input")?] = 1;
            Ok([(powers, BigInt::one())].into())
        }
        Expr::Add { args } | Expr::Sub { args } => {
            let mut left = expand(&args[0], variables, meter)?;
            let right = expand(&args[1], variables, meter)?;
            let negative = matches!(expr, Expr::Sub { .. });
            for (monomial, coefficient) in right { insert(&mut left, monomial, if negative { -coefficient } else { coefficient }, meter)?; }
            Ok(left)
        }
        Expr::Mul { args } => {
            let left = expand(&args[0], variables, meter)?;
            let right = expand(&args[1], variables, meter)?;
            let mut product = BTreeMap::new();
            for (a, x) in left {
                for (b, y) in &right {
                    meter.charge(1)?;
                    let powers = a.iter().zip(b).map(|(a,b)| a.checked_add(*b).ok_or_else(|| "E_RESOURCE: producer degree extent".to_string())).collect::<Result<Vec<_>,_>>()?;
                    insert(&mut product, powers, &x * y, meter)?;
                }
            }
            Ok(product)
        }
        Expr::Quot { .. } | Expr::IfLt { .. } => Err("E_UNSUPPORTED: polynomial producer requires a guard-free, quotient-free numerator".into()),
    }
}

fn expanded(poly: &Polynomial, variables: &[String], meter: &mut Meter<'_>) -> Result<Expr, String> {
    let mut result = constant(0);
    for (powers, coefficient) in poly {
        meter.charge(1)?;
        let value = coefficient.to_i64().filter(|n| n.unsigned_abs() <= SAFE as u64).ok_or("E_UNSUPPORTED: normalized coefficient exceeds safe source literal")?;
        let mut term = constant(value);
        for (variable, degree) in variables.iter().zip(powers) {
            for _ in 0..*degree { meter.charge(1)?; term = multiply(term, Expr::Input { name: variable.clone() }); }
        }
        result = add(result, term);
    }
    Ok(result)
}

fn horner(poly: &Polynomial, variables: &[String], order: &[usize], meter: &mut Meter<'_>) -> Result<Expr, String> {
    meter.charge(1)?;
    if poly.is_empty() { return Ok(constant(0)); }
    let Some((&index, remaining)) = order.split_first() else {
        let total: BigInt = poly.values().sum();
        return total.to_i64().filter(|n| n.unsigned_abs() <= SAFE as u64).map(constant)
            .ok_or_else(|| "E_UNSUPPORTED: Horner coefficient exceeds safe source literal".into());
    };
    let mut groups = BTreeMap::<u32, Polynomial>::new();
    for (powers, coefficient) in poly {
        meter.charge(1)?;
        let mut stripped = powers.clone();
        let degree = stripped[index];
        stripped[index] = 0;
        groups.entry(degree).or_default().insert(stripped, coefficient.clone());
    }
    let variable = Expr::Input { name: variables[index].clone() };
    let mut result = constant(0);
    let mut previous = *groups.last_key_value().ok_or("E_INVARIANT: polynomial coefficient groups")?.0;
    for (degree, coefficient) in groups.iter().rev() {
        for _ in *degree..previous { meter.charge(1)?; result = multiply(result, variable.clone()); }
        result = add(result, horner(coefficient, variables, remaining, meter)?);
        previous = *degree;
    }
    for _ in 0..previous { meter.charge(1)?; result = multiply(result, variable.clone()); }
    Ok(result)
}

pub(super) fn candidates(expr: &Expr, domain: &Domain, maximum: usize, meter: &mut Meter<'_>) -> Result<VecDeque<(String, Expr)>, String> {
    if let Expr::IfLt { name, threshold, args }=expr {
        // Never flatten a conditional into eager arithmetic. Each proposal
        // rewrites one reachable leaf while preserving all routing predicates.
        let mut result=VecDeque::new();
        for index in 0..2 {
            if result.len()==maximum { break; }
            let variants=candidates(&args[index],domain,maximum-result.len(),meter)?;
            for (hypothesis,branch) in variants {
                meter.charge(expr.nodes())?;
                let mut children=args.clone();
                children[index]=Box::new(branch);
                result.push_back((format!("guard {name} < {threshold}, arm {index}: {hypothesis}"),
                    Expr::IfLt{name:name.clone(),threshold:*threshold,args:children}));
            }
        }
        return Ok(result);
    }
    if let Expr::Quot { args }=expr {
        match args[1].as_ref(){
            Expr::Const{value} if *value>0 && *value<=SAFE=>{},
            _=>return Err("E_UNSUPPORTED: source evolution requires a positive constant divisor".into()),
        }
        let numerator=candidates(&args[0],domain,maximum,meter)?;
        return Ok(numerator.into_iter().map(|(hypothesis,expression)|
            (format!("preserve exact positive divisor; {hypothesis}"),Expr::Quot{args:[Box::new(expression),args[1].clone()]})).collect());
    }
    let variables: Vec<String> = domain.keys().cloned().collect();
    let poly = expand(expr, &variables, meter)?;
    let mut result = VecDeque::new();
    let mut seen = BTreeSet::new();
    seen.insert(serde_json::to_string(expr).map_err(|e| e.to_string())?);
    let mut push = |label: String, candidate: Expr| -> Result<(), String> {
        if result.len() < maximum && seen.insert(serde_json::to_string(&candidate).map_err(|e| e.to_string())?) { result.push_back((label, candidate)); }
        Ok(())
    };
    push("remove proven local redundancies".into(), local(expr, meter)?)?;
    if let Ok(candidate) = expanded(&poly, &variables, meter) { push("combine equal monomials and cancel coefficients".into(), candidate)?; }
    let natural: Vec<usize> = (0..variables.len()).collect();
    let mut orders = VecDeque::from([natural.clone(), natural.iter().rev().copied().collect()]);
    // Adaptive variable-order exploration is work-grant bounded, not a fixed
    // topology. Neighbouring orderings permit multivariate source invention.
    let mut seen_orders = BTreeSet::new();
    while let Some(order) = orders.pop_front() {
        meter.charge(1)?;
        if seen_orders.len() >= maximum || !seen_orders.insert(order.clone()) { continue; }
        if let Ok(candidate) = horner(&poly, &variables, &order, meter) {
            push(format!("factor polynomial by Horner order {}", order.iter().map(|n| variables[*n].as_str()).collect::<Vec<_>>().join(",")), candidate)?;
        }
        for index in 1..order.len() {
            meter.charge(1)?;
            let mut next = order.clone(); next.swap(index - 1, index);
            if !seen_orders.contains(&next) { orders.push_back(next); }
        }
    }
    Ok(result)
}
