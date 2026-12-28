//! Source-derived incremental rule join machinery for the shared native
//! truth-maintenance engine. This is a general execution primitive for
//! linguistic, visual, document, planning, and acquired knowledge atoms.
use super::reason::Belief;
use super::terms::{exact_term_posting_key, substitute_atom, Atom, Bindings};
use std::collections::BTreeMap;

const EXACT_TERM_INDEX_BYTES:usize=8<<20;
const MAX_TERM_BYTES:usize=256;

pub(super) fn term_key(atom:&Atom,slot:usize,term:&serde_json::Value)->Option<(String,usize,String)>{
 let key=exact_term_posting_key(term)?;if key.len()>MAX_TERM_BYTES{return None;}Some((atom.index_key(),slot,key))
}
#[derive(Clone,Debug)]
pub(super) struct TermIndex{postings:BTreeMap<(String,usize,String),Vec<usize>>,complete:bool,bytes:usize}
impl TermIndex{
 pub(super) fn build(beliefs:&[Option<Belief>])->Self{
  let mut result=Self{postings:BTreeMap::new(),complete:true,bytes:0};
  for (slot,belief) in beliefs.iter().enumerate(){if let Some(b)=belief{result.insert(&b.atom,slot);}}
  result
 }
 pub(super) fn insert(&mut self,atom:&Atom,slot:usize){
  if !self.complete{return;}
  for (i,term)in atom.arguments.iter().enumerate(){let Some(key)=term_key(atom,i,term)else{continue;};
   self.bytes=self.bytes.saturating_add(key.0.len()+key.2.len()+96);
   if self.bytes>EXACT_TERM_INDEX_BYTES{self.postings.clear();self.complete=false;self.bytes=0;return;}
   self.postings.entry(key).or_default().push(slot);
  }
 }
 pub(super) fn bytes(&self)->u64{self.bytes as u64}
 /// Return a complete superset of full unification candidates. A bounded
 /// term index is either complete for all admitted small ground terms or
 /// disabled, never partially interpreted as an absent fact.
 pub(super) fn candidates<'a>(&'a self,base:&'a [usize],pattern:&Atom,bindings:&Bindings)->Result<&'a[usize],String>{
  if !self.complete{return Ok(base);}
  let bound=substitute_atom(pattern,bindings)?;let mut best=base;
  for (i,term) in bound.arguments.iter().enumerate(){let Some(key)=term_key(&bound,i,term)else{continue;};let rows=self.postings.get(&key).map(Vec::as_slice).unwrap_or(&[]);if rows.len()<best.len(){best=rows;}if best.is_empty(){break;}}
  Ok(best)
 }
}
/// Assign each new proof combination to exactly one actual source pivot:
/// the highest admitted belief slot, and if that belief occupies several
/// premises, its lowest original premise index. Prior slots are immutable,
/// and deletion only removes them. New rules seed every original pivot.
pub(super) fn owns_slot(pivot:usize,anchor:usize,premise:usize,slot:usize)->bool{
 slot<pivot||slot==pivot&&premise>=anchor
}

/// Reverse original-source and rule provenance index. The engine's proof
/// ancestry carries the union of every dependency; one source withdrawal
/// can therefore select all and only invalidated descendants without
/// recomputing unrelated body proofs.
#[derive(Clone,Debug)]
pub(super) struct DependencyIndex{
 sources:BTreeMap<String,Vec<usize>>,rules:BTreeMap<String,Vec<usize>>,complete:bool,bytes:usize,
}
const MAX_DEPENDENCY_INDEX_BYTES:usize=16<<20;
impl DependencyIndex{
 pub(super) fn build(beliefs:&[Option<Belief>])->Self{
  let mut result=Self{sources:BTreeMap::new(),rules:BTreeMap::new(),complete:true,bytes:0};
  for(slot,belief)in beliefs.iter().enumerate(){if let Some(b)=belief{result.insert(b,slot);}}
  result
 }
 pub(super) fn bytes(&self)->u64{self.bytes as u64}
 pub(super) fn insert(&mut self,belief:&Belief,slot:usize){
  if !self.complete{return;}
  for source in &belief.sources{self.bytes=self.bytes.saturating_add(source.len()+32);self.sources.entry(source.clone()).or_default().push(slot);}
  for rule in &belief.rules_used{self.bytes=self.bytes.saturating_add(rule.len()+32);self.rules.entry(rule.clone()).or_default().push(slot);}
  if self.bytes>MAX_DEPENDENCY_INDEX_BYTES{self.sources.clear();self.rules.clear();self.complete=false;self.bytes=0;}
 }
 /// Exact resident source postings only when the entire dependency
 /// index remains complete. No truncated posting can establish absence.
 pub(super) fn source_slots(&self,source:&str)->Option<&[usize]>{self.complete.then(||self.sources.get(source).map(Vec::as_slice).unwrap_or(&[]))}
 pub(super) fn invalidated(&self,sources:&std::collections::BTreeSet<String>,rules:&std::collections::BTreeSet<String>)->Option<std::collections::BTreeSet<usize>>{
  if !self.complete{return None;}
  let mut slots=std::collections::BTreeSet::new();for source in sources{if let Some(rows)=self.sources.get(source){slots.extend(rows);}}for rule in rules{if let Some(rows)=self.rules.get(rule){slots.extend(rows);}}Some(slots)
 }
 pub(super) fn remove(&mut self,beliefs:&[(usize,Belief)],removed:&std::collections::BTreeSet<usize>){
  if !self.complete{return;}
  let mut sources=std::collections::BTreeSet::new();let mut rules=std::collections::BTreeSet::new();
  for(_,belief) in beliefs{sources.extend(belief.sources.iter().cloned());rules.extend(belief.rules_used.iter().cloned());}
  // Filter each touched posting once no matter how many removed proofs
  // shared that original dependency.
  for s in sources{if let Some(v)=self.sources.get_mut(&s){let old=v.len();v.retain(|i|!removed.contains(i));self.bytes=self.bytes.saturating_sub((old-v.len())*(s.len()+32));if v.is_empty(){self.sources.remove(&s);}}}
  for r in rules{if let Some(v)=self.rules.get_mut(&r){let old=v.len();v.retain(|i|!removed.contains(i));self.bytes=self.bytes.saturating_sub((old-v.len())*(r.len()+32));if v.is_empty(){self.rules.remove(&r);}}}
 }
}
impl TermIndex{
 pub(super) fn remove(&mut self,beliefs:&[(usize,Belief)],removed:&std::collections::BTreeSet<usize>){
  if !self.complete{return;}
  let mut keys=std::collections::BTreeSet::new();
  for(_,belief) in beliefs{for(i,term)in belief.atom.arguments.iter().enumerate(){if let Some(key)=term_key(&belief.atom,i,term){keys.insert(key);}}}
  for key in keys{if let Some(v)=self.postings.get_mut(&key){let old=v.len();v.retain(|i|!removed.contains(i));self.bytes=self.bytes.saturating_sub((old-v.len())*(key.0.len()+key.2.len()+96));if v.is_empty(){self.postings.remove(&key);}}}
 }
}
