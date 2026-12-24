//! Exact representable result predicate of Rust primitive integer TryFrom.
//! No custom trait, conversion output or arbitrary Result error is invented.
//! Preserve eager evaluation of the typed input exactly once, then compare
//! only the source/target integer-domain boundaries that can actually fail.
use serde_json::{json,Value};
pub(super) fn target(path:&syn::Path)->Option<String>{
 if path.segments.iter().any(|s|!s.arguments.is_empty()){return None;}let names=path.segments.iter().map(|s|s.ident.to_string()).collect::<Vec<_>>();let name=match names.as_slice(){[p,t] if t=="try_from"&&path.leading_colon.is_none()=>p,[root,primitive,p,t]if (root=="core"||root=="std")&&primitive=="primitive"&&t=="try_from"&&path.leading_colon.is_some()=>p,_=>return None};
 if matches!(name.as_str(),"i64"|"u64"|"i32"|"u32"|"usize"){Some(name.clone())}else{None}
}
pub(super) fn locally_shadowed(file:&syn::File)->bool{
 file.attrs.iter().any(|a|a.path().is_ident("no_implicit_prelude"))||file.items.iter().any(|i|match i{
  syn::Item::Trait(t)=>t.ident=="TryFrom"||t.items.iter().any(|m|matches!(m,syn::TraitItem::Fn(f)if f.sig.ident=="try_from")),
  syn::Item::Impl(t)=>t.items.iter().any(|m|matches!(m,syn::ImplItem::Fn(f)if f.sig.ident=="try_from")),
  syn::Item::ExternCrate(e)=>matches!(e.rename.as_ref().map(|(_,n)|n).unwrap_or(&e.ident).to_string().as_str(),"TryFrom"|"i64"|"u64"|"i32"|"u32"|"usize"),
  _=>false,
 })
}
fn bounds(ty:&str)->Option<(i128,i128)>{Some(match ty{
 "i64"|"I64"=>(i64::MIN as i128,i64::MAX as i128),"u64"|"U64"=>(0,u64::MAX as i128),"i32"|"I32"=>(i32::MIN as i128,i32::MAX as i128),"u32"|"U32"=>(0,u32::MAX as i128),"usize"|"Usize"=>(0,usize::MAX as i128),_=>return None,
})}
fn integer(n:i128)->Result<Value,String>{if let Ok(v)=i64::try_from(n){Ok(json!({"op":"const","value":v}))}else{Ok(json!({"op":"const","value":u64::try_from(n).map_err(|_|"E_TYPE: exact primitive conversion integer boundary")?}))}}
pub(super) fn predicate(argument:Value,source_type:&str,target_type:&str,local:&str,error:bool)->Result<Value,String>{
 let (sl,sh)=bounds(source_type).ok_or("E_UNSUPPORTED: exact primitive TryFrom source integer projection")?;let (tl,th)=bounds(target_type).ok_or("E_UNSUPPORTED: exact primitive TryFrom target integer projection")?;let value=json!({"op":"var","name":local});let mut conditions=vec![];
 if sl<tl{conditions.push(json!({"op":"compare","operator":"ge","numeric":"exact-real","args":[value.clone(),integer(tl)?]}));}if sh>th{conditions.push(json!({"op":"compare","operator":"le","numeric":"exact-real","args":[value.clone(),integer(th)?]}));}
 let result=match conditions.len(){0=>json!({"op":"const","value":true}),1=>conditions.remove(0),_=>json!({"op":"and","items":conditions})};let result=if error{json!({"op":"not","value":result})}else{result};
 Ok(json!({"op":"let","bindings":[{"name":local,"value":argument}],"body":result}))
}
