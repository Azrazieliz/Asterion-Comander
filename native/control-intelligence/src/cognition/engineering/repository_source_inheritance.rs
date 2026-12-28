//! Source-owned Python class linearization. This derives the actual C3
//! method-resolution order from repository declarations and rejects an
//! inconsistent or unresolved base graph instead of copying source bodies
//! into unrelated classes or guessing their dispatch authority.
use super::*;
pub(super) type Key=(usize,String);
pub(super) type Hierarchy=BTreeMap<Key,Vec<Key>>;
fn object()->Key{(usize::MAX,"object".into())}
fn explicit_bases(modules:&[Module],class:&Class)->Option<Vec<Key>>{
 let mut bases=vec![];for base in class.definition["bases"].as_array()?{
  let key=if name(base)==Some("object"){object()}else{let r=resolve_class(modules,class.reference.module,base)?;(r.module,r.name)};
  if bases.contains(&key){return None;}bases.push(key);
 }
 if bases.is_empty(){bases.push(object());}Some(bases)
}
fn c3(mut sequences:Vec<Vec<Key>>)->Option<Vec<Key>>{
 let mut out=vec![];
 loop{sequences.retain(|s|!s.is_empty());if sequences.is_empty(){return Some(out);}
  let head=sequences.iter().filter_map(|s|s.first()).find(|candidate|!sequences.iter().any(|s|s.iter().skip(1).any(|x|x==*candidate)))?.clone();
  out.push(head.clone());for sequence in &mut sequences{if sequence.first()==Some(&head){sequence.remove(0);}}
 }
}
fn linearize(key:&Key,modules:&[Module],classes:&BTreeMap<Key,Class>,memo:&mut Hierarchy,active:&mut BTreeSet<Key>)->Option<Vec<Key>>{
 if *key==object(){return Some(vec![key.clone()]);}if let Some(row)=memo.get(key){return Some(row.clone());}if !active.insert(key.clone()){return None;}
 let result=(||{let class=classes.get(key)?;let bases=explicit_bases(modules,class)?;let mut sequences=vec![];for base in &bases{sequences.push(linearize(base,modules,classes,memo,active)?);}sequences.push(bases);let mut order=vec![key.clone()];order.extend(c3(sequences)?);Some(order)})();active.remove(key);if let Some(order)=&result{memo.insert(key.clone(),order.clone());}result
}
pub(super) fn hierarchy(modules:&[Module],classes:&BTreeMap<Key,Class>)->Hierarchy{
 let mut memo=BTreeMap::new();for key in classes.keys(){let _=linearize(key,modules,classes,&mut memo,&mut BTreeSet::new());}
 for order in memo.values_mut(){order.retain(|k|k.0!=usize::MAX);}memo
}
pub(super) fn is_subclass(h:&Hierarchy,actual:&Key,expected:&Key)->bool{actual==expected||h.get(actual).is_some_and(|order|order.contains(expected))}
pub(super) fn common_source_class(h:&Hierarchy,a:&Key,z:&Key)->Option<Key>{
 if is_subclass(h,a,z){return Some(z.clone());}if is_subclass(h,z,a){return Some(a.clone());}
 let candidates=h.get(a)?.iter().filter(|x|h.get(z).is_some_and(|o|o.contains(*x))).cloned().collect::<Vec<_>>();
 let best=candidates.iter().filter(|x|!candidates.iter().any(|other|*x!=other&&is_subclass(h,other,x))).cloned().collect::<Vec<_>>();
 if best.len()==1{best.into_iter().next()}else{None}
}
pub(super) fn method<'a>(h:&Hierarchy,classes:&'a BTreeMap<Key,Class>,class:&Key,name:&str)->Option<(Key,&'a Method)>{
 for declared in h.get(class)?{if let Some(m)=classes.get(declared)?.methods.get(name){return Some((declared.clone(),m));}}None
}
pub(super) fn super_method<'a>(h:&Hierarchy,classes:&'a BTreeMap<Key,Class>,actual:&Key,anchor:&Key,name:&str)->Option<(Key,&'a Method)>{
 let order=h.get(actual)?;let start=order.iter().position(|k|k==anchor)?;for declared in order.iter().skip(start+1){if let Some(m)=classes.get(declared)?.methods.get(name){return Some((declared.clone(),m));}}None
}
pub(super) fn member<'a>(h:&Hierarchy,classes:&'a BTreeMap<Key,Class>,class:&Key,name:&str)->Option<&'a Member>{
 for declared in h.get(class)?{if let Some(m)=classes.get(declared)?.members.get(name){return Some(m);}}None
}
pub(super) fn static_values(h:&Hierarchy,classes:&BTreeMap<Key,Class>,class:&Key)->BTreeMap<String,String>{
 let mut out=BTreeMap::new();if let Some(order)=h.get(class){for declared in order.iter().rev(){if let Some(owner)=classes.get(declared){out.extend(owner.static_values.clone());}}}out
}
