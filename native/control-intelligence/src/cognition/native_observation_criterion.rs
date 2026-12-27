//! Shared exact numeric observation criterion used by both native construction strategies.
use super::engineering::Observation;
use num_bigint::BigInt;
use num_rational::BigRational;
use serde_json::{json,Value};
use std::{collections::BTreeMap,str::FromStr};
pub fn decimal_ratio(text:&str)->Option<BigRational>{
    let (mantissa,exponent)=text.split_once(['e','E']).map(|(m,e)|Some((m,e.parse::<i32>().ok()?))).unwrap_or(Some((text,0)))?;
    let (whole,fraction)=mantissa.split_once('.').unwrap_or((mantissa,""));
    let numerator=BigInt::from_str(&format!("{whole}{fraction}")).ok()?;
    let power=exponent.checked_sub(i32::try_from(fraction.len()).ok()?)?;
    let scale=BigInt::from(10u8).pow(power.unsigned_abs());
    Some(if power>=0{BigRational::from_integer(numerator*scale)}else{BigRational::new(numerator,scale)})
}
pub fn exact_number(value:&Value)->Option<BigRational>{value.as_number().and_then(|n|decimal_ratio(&n.to_string()))}
pub fn tolerances(q:&Value,rows:&[Observation])->Result<BTreeMap<String,f64>,String>{
    let values:BTreeMap<String,f64>=serde_json::from_value(q.get("absoluteTolerances").cloned().unwrap_or(json!({}))).map_err(|e|format!("E_TYPE: observation tolerances: {e}"))?;
    for(id,tolerance)in &values{
        if !tolerance.is_finite()||*tolerance<0.0||rows.iter().find(|r|&r.id==id).is_none_or(|r|r.output.as_f64().is_none()){
            return Err("E_EVIDENCE: finite nonnegative tolerances must identify actual numeric observations".into());
        }
    }Ok(values)
}
pub fn observed_matches(actual:&Value,expected:&Value,tolerance:Option<f64>)->bool {
    actual==expected||tolerance.filter(|t|t.is_finite()&&*t>=0.0).is_some_and(|t|exact_number(actual).zip(exact_number(expected))
        .zip(decimal_ratio(&t.to_string())).is_some_and(|((a,b),t)|if a>=b{a-b<=t}else{b-a<=t}))
}
