//! Exact JVM signed 32-bit arithmetic lowering into native i64 work.
//! Shared by original Java and Kotlin source adapters. No VM execution or
//! ambient external authority is granted here.
use serde_json::{json,Value};
fn constant(value:Value)->Value{json!({"op":"const","value":value})}
pub(super) fn int(op:&str,a:Value,b:Value)->Value{json!({"op":"integer","operator":op,"args":[a,b]})}
// All Int arithmetic intermediates remain in i64 (including i32*i32).
// Kotlin JVM Int overflow wraps to signed 32 bits, not WP09 overflow.
pub(super) fn wrap_int(value:Value,id:&str)->Value{let var=json!({"op":"var","name":id});json!({"op":"let","bindings":[{"name":id,"value":int("rem",value,constant(json!(4294967296u64)))}],"body":{"op":"if","condition":{"op":"compare","operator":"ge","numeric":"exact-real","args":[var,constant(json!(2147483648u64))]},"then":int("sub",var.clone(),constant(json!(4294967296u64))),"else":var}})}
pub(super) fn wrapped(node:&Value)->Option<&Value>{
    if node["op"]!="let"{return None;}let bindings=node["bindings"].as_array()?;if bindings.len()!=1{return None;}
    let id=bindings[0]["name"].as_str()?;let value=&bindings[0]["value"];
    if value["op"]!="integer"||value["operator"]!="rem"{return None;}let args=value["args"].as_array()?;if args.len()!=2{return None;}
    let inner=&args[0];if wrap_int(inner.clone(),id)!=*node{return None;}Some(inner)
}
/// Invert only the exact signed Kotlin remainder lowering. Native rem is
/// Euclidean and is not generally equivalent to JVM %, so recognize the
/// two eager bindings and original truncating division structure exactly.
pub(super) fn remainder_parts(node:&Value)->Option<(&Value,&Value)>{
    if node["op"]!="let"{return None;}
    let bindings=node["bindings"].as_array()?;if bindings.len()!=2{return None;}
    let a=bindings[0]["name"].as_str()?;let b=bindings[1]["name"].as_str()?;if a==b{return None;}
    let av=json!({"op":"var","name":a});let bv=json!({"op":"var","name":b});
    if node["body"]!=int("sub",av.clone(),int("mul",int("div",av,bv.clone()),bv)){return None;}
    Some((&bindings[0]["value"],&bindings[1]["value"]))
}
pub(super) fn signed_remainder(a:Value,b:Value,aid:&str,bid:&str)->Value{
 let av=json!({"op":"var","name":aid});let bv=json!({"op":"var","name":bid});
 json!({"op":"let","bindings":[{"name":aid,"value":a},{"name":bid,"value":b}],"body":int("sub",av.clone(),int("mul",int("div",av,bv.clone()),bv))})
}
