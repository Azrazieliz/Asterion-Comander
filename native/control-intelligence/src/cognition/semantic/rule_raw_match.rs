//! Exact source term matching without interpreting arbitrary original JSON
//! field keys as WP09 pattern metadata. The native semantic meaning of a
//! variable is still the exact one-field {"var":name} term. Record keys,
//! nested array roles, scalar identity and repeated variable identity are
//! ordinary original source structure, including keys such as "$var".
use super::{Atom,Value,variable,json,BTreeMap,c,v,g,cmp,iff,and,letv,fold,matching};

/// Ordinary patterns already have an efficient native exact structural
/// matcher. The explicit raw path is required for arbitrary original keys
/// that could be interpreted as owned pattern metadata.
pub(super) fn requires_explicit(atom:&Atom)->bool{
 fn term(value:&Value)->bool{
  if variable(value).is_some(){return false;}
  match value{Value::Object(o)=>o.keys().any(|k|k.starts_with('$'))||o.values().any(term),Value::Array(a)=>a.iter().any(term),_=>false}
 }
 atom.arguments.iter().any(term)
}
fn esc(key:&str)->String{key.replace('~',"~0").replace('/',"~1")}
fn at(root:&str,path:&str)->Value{if path.is_empty(){v(root)}else{json!({"op":"get","value":v(root),"path":path})}}
fn exact(a:Value,b:Value)->Value{g(matching(json!({"op":"array","items":[a,b]}),json!([{"$var":"raw_exact_identity"},{"$var":"raw_exact_identity"}])),"matched")}
fn typed(value:Value,kind:&str)->Value{g(matching(value,json!({"$var":"raw_type_value","$type":kind})),"matched")}
fn extent(value:Value,count:usize)->Value{cmp("eq",json!({"op":"length","value":value}),c(json!(count)))}
fn has_key(value:Value,key:&str)->Value{
 fold(json!({"op":"keys","value":value}),c(json!(false)),"raw_key","raw_found",json!({"op":"or","items":[v("raw_found"),exact(v("raw_key"),c(json!(key)))]}))
}
/// Check all container shapes and exact literal roles without reading a
/// variable occurrence prematurely. Each possible missing key/type branch
/// is locally guarded, even before cross-occurrence equality is considered.
fn shape(root:&str,path:&str,pattern:&Value,slots:&mut BTreeMap<String,Vec<String>>,depth:usize)->Result<Value,String>{
 if depth>128{return Err("E_RESOURCE: native raw relation pattern nesting".into());}
 if let Some(name)=variable(pattern){slots.entry(name.to_owned()).or_default().push(path.to_owned());return Ok(c(json!(true)));}
 let value=at(root,path);
 Ok(match pattern{
  Value::Array(values)=>{
   let mut checks=vec![];for(i,term)in values.iter().enumerate(){checks.push(shape(root,&format!("{path}/{i}"),term,slots,depth+1)?);}
   iff(typed(value.clone(),"array"),iff(extent(value,values.len()),and(checks),c(json!(false))),c(json!(false)))
  },
  Value::Object(fields)=>{
   let mut checks=vec![];for(key,term)in fields{let child=shape(root,&format!("{path}/{}",esc(key)),term,slots,depth+1)?;checks.push(iff(has_key(value.clone(),key),child,c(json!(false))));}
   iff(typed(value.clone(),"object"),iff(extent(value,fields.len()),and(checks),c(json!(false))),c(json!(false)))
  },
  _=>exact(value,c(pattern.clone()))
 })
}
pub(super) fn atom(value:Value,pattern:&Atom,names:&BTreeMap<String,String>)->Result<Value,String>{
 let root="source_raw_match_value";let term=json!({"predicate":pattern.predicate,"negative":pattern.negative,"arguments":pattern.arguments});let mut occurrences=BTreeMap::new();
 let structure=shape(root,"",&term,&mut occurrences,0)?;let mut equalities=vec![];let mut bindings=BTreeMap::new();
 for(name,paths)in occurrences{
  let first=paths.first().ok_or("E_INTEGRITY: native raw relation variable occurrence absent")?;
  let var=at(root,first);for path in paths.iter().skip(1){equalities.push(exact(var.clone(),at(root,path)));}
  bindings.insert(names.get(&name).ok_or("E_INTEGRITY: unknown native raw relation variable slot")?.clone(),var);
 }
 let accepted=json!({"op":"record","fields":{"matched":c(json!(true)),"bindings":{"op":"record","fields":bindings}}});
 let rejected=c(json!({"matched":false,"bindings":{}}));
 // After structure is established, every original variable path exists.
 // Compare exact JSON identity before constructing the output environment.
 Ok(letv(root,value,iff(structure,iff(and(equalities),accepted,rejected.clone()),rejected)))
}
