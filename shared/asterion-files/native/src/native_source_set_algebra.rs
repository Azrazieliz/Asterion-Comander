//! General hashable source set algebra. The mutable VM supplies a distinct
//! execution-local set identity; this module never encodes a set as a JSON
//! list at an external boundary. Keys preserve Python numeric equality,
//! including True == 1 and precisely represented integer/float equality.
use crate::owned_inference::Budget;
use serde_json::Value;
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::AtomicBool};
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]enum Key{Null,Integer(i128),Fraction(u64),Text(String),Tuple(Vec<Key>)}
fn error(class:&str,detail:&str)->String{super::source_cell_error(class,detail)}
fn charge(b:&mut Budget,c:&AtomicBool,n:u64)->Result<(),String>{b.charge(n.max(1),c).map_err(|e|e.to_string())}
fn key(v:&Value,b:&mut Budget,c:&AtomicBool,depth:usize)->Result<Key,String>{
 if depth>128{return Err("E_RESOURCE: native source hashable tuple nesting".into());}charge(b,c,1)?;
 match v{
  Value::Null=>Ok(Key::Null),Value::Bool(x)=>Ok(Key::Integer(i128::from(*x))),
  Value::Number(n)=>{if let Some(v)=n.as_i64(){return Ok(Key::Integer(v as i128))}if let Some(v)=n.as_u64(){return Ok(Key::Integer(v as i128))}let x=n.as_f64().filter(|v|v.is_finite()).ok_or("E_TYPE: finite source set numeric value")?;
   if x>=i128::MIN as f64&&x<i128::MAX as f64&&x.trunc()==x{Ok(Key::Integer(x as i128))}else{Ok(Key::Fraction(x.to_bits()))}
  },
  Value::String(s)=>{b.reserve(s.len()as u64+64).map_err(|e|e.to_string())?;Ok(Key::Text(s.clone()))},
  // Bare arrays in the mutable source engine are tuples. Mutable lists,
  // dictionaries and sets are distinct cell references, i.e. objects here.
  Value::Array(a)=>{b.reserve((a.len()as u64).saturating_mul(64)).map_err(|e|e.to_string())?;Ok(Key::Tuple(a.iter().map(|x|key(x,b,c,depth+1)).collect::<Result<Vec<_>,_>>()?))},
  Value::Object(_)=>Err(error("TypeError","unhashable or unrepresented source value in set")),
 }
}
fn keyed(rows:&[Value],b:&mut Budget,c:&AtomicBool)->Result<BTreeMap<Key,usize>,String>{let mut keys=BTreeMap::new();for(i,row)in rows.iter().enumerate(){b.reserve(96).map_err(|e|e.to_string())?;keys.entry(key(row,b,c,0)?).or_insert(i);}Ok(keys)}
pub(super) fn normalize(rows:&[Value],b:&mut Budget,c:&AtomicBool)->Result<Vec<Value>,String>{let keys=keyed(rows,b,c)?;let ids=keys.values().copied().collect::<BTreeSet<_>>();b.reserve((ids.len()as u64).saturating_mul(64)).map_err(|e|e.to_string())?;Ok(rows.iter().enumerate().filter(|(i,_)|ids.contains(i)).map(|(_,v)|v.clone()).collect())}
pub(super) fn contains(rows:&[Value],item:&Value,b:&mut Budget,c:&AtomicBool)->Result<bool,String>{let k=key(item,b,c,0)?;Ok(keyed(rows,b,c)?.contains_key(&k))}
pub(super) fn algebra(a:&[Value],z:&[Value],operator:&str,b:&mut Budget,c:&AtomicBool)->Result<Vec<Value>,String>{
 let aa=keyed(a,b,c)?;let zz=keyed(z,b,c)?;let mut left=BTreeSet::new();let mut right=BTreeSet::new();
 for(k,i)in &aa{charge(b,c,1)?;let in_z=zz.contains_key(k);if match operator{"BitOr"=>true,"BitAnd"=>in_z,"Sub"|"BitXor"=>!in_z,_=>return Err(error("TypeError","unsupported set algebra operator"))}{left.insert(*i);}}
 if matches!(operator,"BitOr"|"BitXor"){for(k,i)in &zz{charge(b,c,1)?;if !aa.contains_key(k){right.insert(*i);}}}
 b.reserve(((left.len()+right.len())as u64).saturating_mul(64)).map_err(|e|e.to_string())?;
 Ok(a.iter().enumerate().filter(|(i,_)|left.contains(i)).chain(z.iter().enumerate().filter(|(i,_)|right.contains(i))).map(|(_,v)|v.clone()).collect())
}
pub(super) fn relation(a:&[Value],z:&[Value],operator:&str,b:&mut Budget,c:&AtomicBool)->Result<bool,String>{let aa=keyed(a,b,c)?;let zz=keyed(z,b,c)?;let subset=aa.keys().all(|k|zz.contains_key(k));let superset=zz.keys().all(|k|aa.contains_key(k));Ok(match operator{"Eq"=>subset&&superset,"NotEq"=>!subset||!superset,"Lt"=>subset&&!superset,"LtE"=>subset,"Gt"=>superset&&!subset,"GtE"=>superset,"Disjoint"=>aa.keys().all(|k|!zz.contains_key(k)),_=>return Err(error("TypeError","unsupported set relation"))})}
