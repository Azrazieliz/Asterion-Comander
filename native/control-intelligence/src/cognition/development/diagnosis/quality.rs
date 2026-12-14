//! Condition validators for frozen development comparisons. A candidate
//! cannot supply its own replay facts, transition receipts or unit scale.
use super::*;

pub(super) fn quantity(v:&Value)->Option<(&str,&'static str,BigRational)>{
    let meaning=v["meaning"].as_str().filter(|s|!s.trim().is_empty())?;
    let (dimension,n,d)=match v["unit"].as_str()?{
        "s"=>("time",1,1),"ms"=>("time",1,1000),"min"=>("time",60,1),"h"=>("time",3600,1),
        "m"=>("length",1,1),"km"=>("length",1000,1),"mm"=>("length",1,1000),"cm"=>("length",1,100),
        "kg"=>("mass",1,1),"g"=>("mass",1,1000),"mg"=>("mass",1,1_000_000),
        "B"=>("storage",1,1),"KiB"=>("storage",1024,1),"MiB"=>("storage",1_048_576,1),
        "count"=>("count",1,1),"1"=>("dimensionless",1,1),_=>return None,
    };
    Some((meaning,dimension,exact_number(&v["value"])?*BigRational::new(n.into(),d.into())))
}
fn bindings(values:&Value)->Option<BTreeSet<String>>{
    let mut keys=BTreeSet::new();
    for row in values.as_array()?{
        if !row.is_object()||!keys.insert(digest("control.development.binding",row).ok()?){return None;}
    }
    Some(keys)
}
fn named(row:&Value,key:&str)->bool{row[key].as_str().is_some_and(|s|!s.trim().is_empty())}
fn equivalent(a:&Value,b:&Value,keys:&[&str])->bool{
    keys.iter().all(|k|b.get(*k).is_some()&&a[*k]==b[*k])
}
fn certificate(actual:&Value,expected:&Value,cancel:&AtomicBool)->Option<bool>{
    use crate::cognition::semantic::{Belief,Fact,Rule,replay_certificates};
    let facts:Vec<Fact>=serde_json::from_value(expected["facts"].clone()).ok()?;
    let rules:Vec<Rule>=serde_json::from_value(expected["rules"].clone()).ok()?;
    let beliefs:Vec<Option<Belief>>=serde_json::from_value(actual["beliefs"].clone()).ok()?;
    if beliefs.is_empty()||beliefs.iter().all(Option::is_none){return None;}
    replay_certificates(&facts,&rules,&beliefs,cancel).ok()?;
    // Require the complete expected set of conclusions including each
    // support, source, scope, validity interval and epistemic distinction.
    let mut claims=Vec::new();
    for item in beliefs.iter().flatten(){
        if cancel.load(Ordering::Acquire){return None;}
        claims.push(json!({"atom":item.atom,"sources":item.sources,"valid":item.valid,"epistemic":item.epistemic}));
    }
    Some(bindings(&Value::Array(claims))?==bindings(&expected["claims"])?&&
        equivalent(actual,expected,&["status","alternatives","conflicts"]))
}
fn outcome(actual:&Value,expected:&Value,cancel:&AtomicBool)->Option<bool>{
    let receipts=expected["observations"].as_object()?;
    let retained=expected["retained"].as_array()?;
    let sequence=actual["steps"].as_array()?;
    let mut completed=BTreeSet::new();
    let mut state=&expected["initial"];
    if state.is_null()||expected["goal"].is_null()||sequence.is_empty(){return None;}
    for step in sequence{
        if cancel.load(Ordering::Acquire){return None;}
        let id=step.as_str()?;let record=receipts.get(id)?;
        if id.is_empty()||completed.contains(id)||!named(record,"sourceRoot")||
            record["before"]!=*state||record["observed"]!=true||record["after"].is_null(){return Some(false);}
        for parent in record["dependencies"].as_array()?{
            if !completed.contains(parent.as_str()?){return Some(false);}
        }
        completed.insert(id);state=&record["after"];
    }
    Some(retained.iter().all(|v|v.as_str().is_some_and(|id|completed.contains(id)))
        &&*state==expected["goal"]&&actual["outcome"]==*state)
}
fn rectangle(v:&Value)->Option<[u64;4]>{
    let raw=v.as_array().filter(|a|a.len()==4)?;
    let mut b=[0;4];for(i,n)in raw.iter().enumerate(){b[i]=n.as_u64().filter(|x|*x<=1_000_000)?;}
    (b[0]<b[2]&&b[1]<b[3]).then_some(b)
}
fn correspondence(a:&Value,e:&Value)->Option<bool>{
    if !named(e,"observationDigest")||!named(e,"representation")||!named(e,"identity")||
        e["capturedElapsedMs"].as_u64().is_none()||e["ambiguous"].as_bool().is_none(){return None;}
    let x=rectangle(&a["nativeBounds"])?;let y=rectangle(&e["nativeBounds"])?;
    let area=|b:[u64;4]|(b[2]-b[0])*(b[3]-b[1]);
    let overlap=|i:usize|x[i+2].min(y[i+2]).saturating_sub(x[i].max(y[i]));
    let shared=overlap(0)*overlap(1);
    let minimum=exact_number(&e["minimumIoU"])?;
    if minimum<=BigRational::zero()||minimum>BigRational::from_integer(1.into()){return None;}
    Some(equivalent(a,e,&["observationDigest","capturedElapsedMs","representation","identity","ambiguous"])&&
        BigRational::new(shared.into(),(area(x)+area(y)-shared).into())>=minimum)
}
pub(super) fn check(kind:&str,a:&Value,e:&Value,cancel:&AtomicBool)->Option<bool>{
    match kind{
        "semantic-proof"=>certificate(a,e,cancel),
        "linguistic-fidelity"=>{
            let variants=e["surfaces"].as_array()?;
            if !named(e,"language")||!named(a,"text")||!e["meaning"].is_object()||e["uncertain"].as_bool().is_none(){return None;}
            Some(equivalent(a,e,&["language","meaning","uncertain","scope","sourceRoots"])&&
                variants.iter().any(|v|v==&a["text"])&&bindings(&a["alternatives"])?==bindings(&e["alternatives"])?)
        }
        "observed-plan"=>outcome(a,e,cancel),
        "spatial-correspondence"=>correspondence(a,e),
        "engineering-regression"=>{
            let conditions=e["cases"].as_object()?;
            let actual=a["cases"].as_object()?;
            if !named(e,"interfaceRevision")||conditions.is_empty()||conditions.len()!=actual.len(){return None;}
            for (id,case) in conditions{
                if cancel.load(Ordering::Acquire){return None;}
                if !named(case,"inputDigest")||!named(case,"sourceRoot")||case.get("output").is_none(){return None;}
                if !equivalent(actual.get(id)?,case,&["inputDigest","output"]){return Some(false);}
            }
            Some(a["interfaceRevision"]==e["interfaceRevision"])
        }
        _=>None,
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn no_unit_erasure_or_receipt_reordering(){
        let a=json!({"value":120000,"unit":"ms","meaning":"elapsed"});
        assert_eq!(quantity(&a),quantity(&json!({"value":2,"unit":"min","meaning":"elapsed"})));
        assert_ne!(quantity(&a),quantity(&json!({"value":120,"unit":"m","meaning":"elapsed"})));
        let e=json!({"initial":"a","goal":"c","retained":["x"],"observations":{
            "x":{"dependencies":[],"sourceRoot":"one","observed":true,"before":"a","after":"b"},
            "y":{"dependencies":["x"],"sourceRoot":"two","observed":true,"before":"b","after":"c"}}});
        let c=AtomicBool::new(false);
        assert_eq!(outcome(&json!({"steps":["x","y"],"outcome":"c"}),&e,&c),Some(true));
        assert_eq!(outcome(&json!({"steps":["y","x"],"outcome":"c"}),&e,&c),Some(false));
    }
}
