//! Host-only verifier, deliberately not an import of candidate Executables.
//! Proof generation here is separate from the producer's polynomial builder.
use super::{Domain, Expr, Meter, SAFE};
use num_bigint::BigInt;
use num_traits::{One, ToPrimitive, Zero};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub(super) fn revision() -> String { super::store::hash(include_str!("verifier.rs").as_bytes()) }

fn quotient_parts(expr:&Expr)->Result<(&Expr,i64),String>{
    match expr {
        Expr::Quot{args}=>match args[1].as_ref(){
            Expr::Const{value} if *value>0 && *value<=SAFE=>Ok((&args[0],*value)),
            _=>Err("E_UNSUPPORTED: verified quotient requires a positive safe constant divisor".into()),
        },
        _=>Ok((expr,1)),
    }
}
pub(super) fn validate_shape(expr:&Expr,meter:&mut Meter<'_>)->Result<(),String>{
    fn polynomial(expr:&Expr,meter:&mut Meter<'_>)->Result<(),String>{
        meter.charge(1)?;
        match expr{
            Expr::Input{..}|Expr::Const{..}=>Ok(()),
            Expr::Add{args}|Expr::Sub{args}|Expr::Mul{args}=>{
                polynomial(&args[0],meter)?;polynomial(&args[1],meter)
            },
            Expr::Quot{..}=>Err("E_UNSUPPORTED: only a top-level constant-divisor quotient is currently qualified".into()),
            Expr::IfLt{..}=>Err("E_UNSUPPORTED: guards cannot be embedded in arithmetic".into()),
        }
    }
    if let Expr::IfLt{args,..}=expr {
        meter.charge(1)?;
        validate_shape(&args[0],meter)?;
        return validate_shape(&args[1],meter);
    }
    let (numerator,_)=quotient_parts(expr)?;polynomial(numerator,meter)
}

/// Intersect the input box with both sides of a strict integer comparison.
/// Reject unreachable arms rather than accepting unexercised retained code.
fn split_domain(domain:&Domain, name:&str, threshold:i64, meter:&mut Meter<'_>) -> Result<[Domain;2],String> {
    meter.charge(1+2*domain.len() as u64)?;
    let &[lo,hi]=domain.get(name).ok_or("E_SCOPE: guard outside the declared domain")?;
    if threshold<=lo || threshold>hi {
        return Err("E_DOMAIN: every retained guard must have two reachable arms".into());
    }
    let mut left=domain.clone();
    let mut right=domain.clone();
    left.insert(name.into(),[lo,threshold-1]);
    right.insert(name.into(),[threshold,hi]);
    Ok([left,right])
}

/// Fresh random challenges can miss narrow regions. Force both adjacent
/// integer sides of each reachable guard, satisfying all its ancestors.
pub(super) fn boundary_inputs(expr:&Expr, domain:&Domain, cases:&mut Vec<Value>, meter:&mut Meter<'_>) -> Result<(),String> {
    if let Expr::IfLt{name,threshold,args}=expr {
        let regions=split_domain(domain,name,*threshold,meter)?;
        for (index,region) in regions.iter().enumerate() {
            let mut input=json!({});
            for (variable,[lo,hi]) in region {
                meter.charge(1)?;
                input[variable]=json!(0i64.clamp(*lo,*hi));
            }
            input[name]=json!(if index==0 { threshold-1 } else { *threshold });
            cases.push(input);
            boundary_inputs(&args[index],region,cases,meter)?;
        }
    }
    Ok(())
}

/// Conservative interval propagation proves that each intermediate is defined
/// under WP09 safe-int semantics, not merely equal over unbounded integers.
pub(super) fn safe_domain(expr: &Expr, domain: &Domain, meter: &mut Meter<'_>) -> Result<(BigInt, BigInt), String> {
    meter.charge(1)?;
    let bounds = match expr {
        Expr::Const { value } => (BigInt::from(*value), BigInt::from(*value)),
        Expr::IfLt { name, threshold, args } => {
            let [left,right]=split_domain(domain,name,*threshold,meter)?;
            let (a,b)=safe_domain(&args[0],&left,meter)?;
            let (c,d)=safe_domain(&args[1],&right,meter)?;
            (a.min(c),b.max(d))
        }
        Expr::Input { name } => {
            let [lo, hi] = domain.get(name).ok_or("E_SCOPE: verifier input outside domain")?;
            (BigInt::from(*lo), BigInt::from(*hi))
        }
        Expr::Add { args } => {
            let (a,b) = safe_domain(&args[0], domain, meter)?;
            let (c,d) = safe_domain(&args[1], domain, meter)?;
            (a+c,b+d)
        }
        Expr::Sub { args } => {
            let (a,b) = safe_domain(&args[0], domain, meter)?;
            let (c,d) = safe_domain(&args[1], domain, meter)?;
            if args[0]==args[1] {(BigInt::zero(),BigInt::zero())}else{(a-d,b-c)}
        }
        Expr::Mul { args } => {
            let (a,b) = safe_domain(&args[0], domain, meter)?;
            let (c,d) = safe_domain(&args[1], domain, meter)?;
            let mut products = [&a*&c,&a*&d,&b*&c,&b*&d]; products.sort();
            (products[0].clone(),products[3].clone())
        }
        Expr::Quot { args } => {
            let (_,divisor)=quotient_parts(expr)?;
            let (lo,hi)=safe_domain(&args[0],domain,meter)?;
            let denominator=BigInt::from(divisor);
            // Division by a positive constant, rounded toward zero, is
            // monotone. The numerator must remain safe before division.
            (lo/&denominator,hi/&denominator)
        }
    };
    if bounds.0 < BigInt::from(-SAFE) || bounds.1 > BigInt::from(SAFE) {
        return Err("E_DOMAIN: cannot prove every source intermediate safe on the declared input domain; no candidate promoted".into());
    }
    Ok(bounds)
}

pub(super) fn validate_inputs(input: &Value, domain: &Domain) -> Result<(), String> {
    let input = input.as_object().ok_or("E_TYPE: exact typed input object required")?;
    if input.len() != domain.len() { return Err("E_SCOPE: invocation input signature changed".into()); }
    for (name, [lo, hi]) in domain {
        let value = input.get(name).and_then(Value::as_i64).ok_or("E_TYPE: integer input missing")?;
        if value < *lo || value > *hi { return Err("E_DOMAIN: invocation outside qualified input interval".into()); }
    }
    Ok(())
}

/// Direct arbitrary precision interpretation is independent of WP09's runtime.
pub(super) fn evaluate(expr: &Expr, inputs: &Value, meter: &mut Meter<'_>) -> Result<BigInt, String> {
    meter.charge(1)?;
    let value = match expr {
        Expr::Const { value } => BigInt::from(*value),
        Expr::IfLt { name, threshold, args } => {
            let input=inputs[name].as_i64().ok_or("E_TYPE: exact guard input")?;
            evaluate(&args[usize::from(input>=*threshold)],inputs,meter)?
        }
        Expr::Input { name } => BigInt::from(inputs[name].as_i64().ok_or("E_TYPE: exact verifier input")?),
        Expr::Add { args } => evaluate(&args[0], inputs, meter)? + evaluate(&args[1], inputs, meter)?,
        Expr::Sub { args } => evaluate(&args[0], inputs, meter)? - evaluate(&args[1], inputs, meter)?,
        Expr::Mul { args } => evaluate(&args[0], inputs, meter)? * evaluate(&args[1], inputs, meter)?,
        Expr::Quot { args } => {
            let (_,divisor)=quotient_parts(expr)?;
            evaluate(&args[0],inputs,meter)?/BigInt::from(divisor)
        }
    };
    if value.to_i64().is_none_or(|n| n.unsigned_abs() > SAFE as u64) { return Err("E_DOMAIN: verifier observed unsafe intermediate".into()); }
    Ok(value)
}

type Powers = BTreeMap<String, u32>;
type Terms = BTreeMap<Powers, BigInt>;

fn normalize(expr: &Expr, meter: &mut Meter<'_>) -> Result<Terms, String> {
    meter.charge(1)?;
    // The verifier indexes monomials by variable names; the producer uses
    // position vectors and a separately implemented normalizer.
    let result = match expr {
        Expr::Const { value } => [(BTreeMap::new(), BigInt::from(*value))].into(),
        Expr::Input { name } => [([(name.clone(),1)].into(), BigInt::one())].into(),
        Expr::Add { args } | Expr::Sub { args } => {
            let mut terms = normalize(&args[0], meter)?;
            for (powers, coefficient) in normalize(&args[1], meter)? {
                meter.charge(1 + coefficient.bits()/64)?;
                let coefficient = if matches!(expr, Expr::Sub { .. }) { -coefficient } else { coefficient };
                *terms.entry(powers).or_default() += coefficient;
            }
            terms
        }
        Expr::Mul { args } => {
            let left = normalize(&args[0], meter)?;
            let right = normalize(&args[1], meter)?;
            let mut terms: Terms = BTreeMap::new();
            for (powers, coefficient) in &left {
                for (other_powers, other_coefficient) in &right {
                    meter.charge(1 + (coefficient.bits() + other_coefficient.bits()) / 64)?;
                    let mut joined = powers.clone();
                    for (name, degree) in other_powers {
                        let total = joined.entry(name.clone()).or_default();
                        *total = total.checked_add(*degree).ok_or("E_RESOURCE: proof polynomial degree extent")?;
                    }
                    *terms.entry(joined).or_default() += coefficient * other_coefficient;
                }
            }
            terms
        }
        Expr::Quot { .. } | Expr::IfLt { .. } => return Err("E_UNSUPPORTED: independent polynomial proof requires guard-free quotient-free numerator".into()),
    };
    Ok(result.into_iter().filter(|(_,coefficient)| !coefficient.is_zero()).collect())
}

pub(super) fn equivalent(before: &Expr, after: &Expr, domain: &Domain, meter: &mut Meter<'_>) -> Result<Value, String> {
    validate_shape(before,meter)?;validate_shape(after,meter)?;
    match (before,after) {
        (Expr::IfLt{name,threshold,args},Expr::IfLt{name:other,threshold:cut,args:branches})
            if name==other && threshold==cut => {
            let [left,right]=split_domain(domain,name,*threshold,meter)?;
            let low=equivalent(&args[0],&branches[0],&left,meter)?;
            let high=equivalent(&args[1],&branches[1],&right,meter)?;
            return Ok(json!({"kind":"exact-guarded-program-identity","verifierRevision":revision(),
                "guard":{"name":name,"threshold":threshold,"comparison":"strict-integer-less-than"},
                "branches":[low,high],"equal":true,"allIntermediatesSafeOnDomain":true,"qualifiedDomain":domain}));
        }
        (Expr::IfLt{..},_) | (_,Expr::IfLt{..}) => return Err("E_PROOF: source rewrite changed guard structure or threshold".into()),
        _=>()
    }
    let (original_numerator,original_divisor)=quotient_parts(before)?;
    let (candidate_numerator,candidate_divisor)=quotient_parts(after)?;
    if original_divisor!=candidate_divisor{return Err("E_PROOF: source rewrite changed the exact quotient divisor".into());}
    let original = normalize(original_numerator, meter)?;
    let candidate = normalize(candidate_numerator, meter)?;
    if original != candidate { return Err("E_PROOF: source rewrite changes exact polynomial semantics".into()); }
    safe_domain(before, domain, meter)?;
    safe_domain(after, domain, meter)?;
    let terms = original.iter().map(|(powers, coefficient)| json!({"powers":powers,"coefficient":coefficient.to_string()})).collect::<Vec<_>>();
    Ok(json!({"kind":if original_divisor==1{"exact-multivariate-integer-polynomial-identity"}else{"exact-common-positive-divisor-integer-quotient-identity"},
        "verifierRevision":revision(),"exactDivisor":original_divisor,"divisionSemantics":"safe-int-v1 truncation toward zero",
        "normalFormSha256":super::store::hash(&asterion_store::operative::canonical(&json!({"numeratorTerms":terms,"divisor":original_divisor})).map_err(|e|e.to_string())?),
        "equal":true,"allIntermediatesSafeOnDomain":true,"qualifiedDomain":domain}))
}

#[cfg(test)]
mod tests{
    use super::*;
    use std::sync::atomic::AtomicBool;
    fn x()->Expr{Expr::Input{name:"x".into()}}
    fn n(value:i64)->Expr{Expr::Const{value}}
    #[test]
    fn checker_rejects_semantic_drift_even_if_development_examples_could_match(){
        let cancel=AtomicBool::new(false);
        let mut meter=Meter::new(10000,&cancel).unwrap();
        let domain:Domain=[("x".into(),[-10,10])].into();
        let square=Expr::Mul{args:[Box::new(x()),Box::new(x())]};
        assert!(equivalent(&square,&x(),&domain,&mut meter).is_err());
    }
    #[test]
    fn unbounded_polynomial_identity_cannot_hide_unsafe_intermediates(){
        let cancel=AtomicBool::new(false);
        let mut meter=Meter::new(10000,&cancel).unwrap();
        let domain:Domain=[("x".into(),[0,SAFE])].into();
        let shifted=Expr::Sub{args:[Box::new(Expr::Add{args:[Box::new(x()),Box::new(n(1))]}),Box::new(n(1))]};
        assert!(equivalent(&x(),&shifted,&domain,&mut meter).is_err());
        let zero=Expr::Sub{args:[Box::new(x()),Box::new(x())]};
        assert!(equivalent(&zero,&n(0),&domain,&mut meter).is_ok());
    }
    #[test]
    fn quotient_proof_binds_exact_divisor_and_runtime_rounding(){
        let cancel=AtomicBool::new(false);
        let mut meter=Meter::new(10000,&cancel).unwrap();
        let domain:Domain=[("x".into(),[-10,10])].into();
        let before=Expr::Quot{args:[Box::new(Expr::Add{args:[Box::new(x()),Box::new(n(0))]}),Box::new(n(3))]};
        let after=Expr::Quot{args:[Box::new(x()),Box::new(n(3))]};
        assert!(equivalent(&before,&after,&domain,&mut meter).is_ok());
        assert_eq!(evaluate(&after,&json!({"x":-7}),&mut meter).unwrap(),BigInt::from(-2));
        assert_eq!(evaluate(&after,&json!({"x":7}),&mut meter).unwrap(),BigInt::from(2));
        let changed=Expr::Quot{args:[Box::new(x()),Box::new(n(2))]};
        assert!(equivalent(&before,&changed,&domain,&mut meter).is_err());
        let zero=Expr::Quot{args:[Box::new(x()),Box::new(n(0))]};
        assert!(validate_shape(&zero,&mut meter).is_err());
    }
}
