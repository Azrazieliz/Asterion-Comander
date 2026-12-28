//! Source-independent typed relation signature. This is a conservative
//! acquisition correspondence, not a learned identity or an outcome fact.
//! Equal arguments remain equal, distinct origin roles stay distinct, signed
//! relations never cross polarity, and no historical argument value is retained.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

fn signature(v:&Value,identities:&mut BTreeMap<String,usize>)->Value{
    let key=serde_json::to_string(v).unwrap_or_default();
    let next=identities.len();let identity=*identities.entry(key).or_insert(next);
    let kind=match v {
        Value::Null=>json!({"kind":"null"}),
        Value::Bool(_)=>json!({"kind":"boolean"}),
        Value::Number(n)=>json!({"kind":if n.is_i64()||n.is_u64(){"integer"}else{"number"}}),
        Value::String(_)=>json!({"kind":"entity-or-string"}),
        Value::Object(o) if o.len()==1&&o.contains_key("var")=>json!({"kind":"unbound-source-variable"}),
        Value::Object(o)=>json!({"kind":"record","fields":o.iter().map(|(k,v)|(k.clone(),signature(v,identities))).collect::<BTreeMap<_,_>>()}),
        Value::Array(a)=>json!({"kind":"ordered-collection","members":a.iter().map(|v|signature(v,identities)).collect::<Vec<_>>()}),
    };
    json!({"structuralType":kind,"sameRoleIdentityClass":identity})
}
pub(in crate::cognition) fn relation(atom:&Value)->Option<Value>{
    let predicate=atom["predicate"].as_str().filter(|s|!s.is_empty())?;
    let args=atom["arguments"].as_array()?;
    let mut identities=BTreeMap::new();
    let structure=args.iter().map(|a|signature(a,&mut identities)).collect::<Vec<_>>();
    Some(json!({"schema":"asterion.control.value-free-relational-role-signature/1","originalCanonicalPredicate":predicate,
        "explicitNegation":atom["negative"]==true,"orderedAnonymousArgumentRoles":structure,
        "historicalValuesRetained":false}))
}
fn ground(v:&Value)->bool{
    if v["structuralType"]["kind"]=="unbound-source-variable"{return false;}
    v["structuralType"]["fields"].as_object().into_iter().flatten().all(|(_,v)|ground(v))&&
      v["structuralType"]["members"].as_array().into_iter().flatten().all(ground)
}
pub(super) fn exact_correspondence(historical:&Value,current:&Value)->bool{
    historical["schema"]=="asterion.control.value-free-relational-role-signature/1"&&
      historical==current&&historical["historicalValuesRetained"]==false&&
      historical["orderedAnonymousArgumentRoles"].as_array().is_some_and(|a|a.iter().all(ground))
}
pub(super) fn independent_pins(old:&Value,current:&BTreeSet<String>)->Option<BTreeSet<String>>{
    let roots=old.as_array()?.iter().filter_map(Value::as_str).filter(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit())).map(str::to_owned).collect::<BTreeSet<_>>();
    if roots.is_empty()||current.is_empty()||!roots.is_disjoint(current){None}else{Some(roots)}
}
