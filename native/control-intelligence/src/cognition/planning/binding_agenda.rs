//! Exact source-state joins for general native transition search. The
//! lifted operator is independent of its argument order: select the most
//! constrained remaining premise from actual current postings, bind actual
//! entities and immediately evaluate newly grounded exact constraints.
//! This changes computational order, not transition semantics.
use super::*;
use super::super::semantic::{exact_atom_posting_key,exact_term_posting_key};

const ARGUMENT_INDEX_BYTES:usize=8<<20;
#[derive(Clone,Debug)]
pub(super) struct MatchIndex{
 pub(super) node:usize,predicates:BTreeMap<String,Vec<usize>>,
 arguments:BTreeMap<(String,usize,String),Vec<usize>>,grounded:BTreeMap<String,usize>,
 argument_complete:bool,resident:u64,
}
impl MatchIndex{
 pub(super) fn build(node:usize,facts:&[Atom],rich:bool)->Self{
  let mut result=Self{node,predicates:BTreeMap::new(),arguments:BTreeMap::new(),grounded:BTreeMap::new(),argument_complete:rich,resident:0};
  let mut argument_bytes=0usize;
  for (i,atom) in facts.iter().enumerate(){let predicate=atom.index_key();let key=exact_atom_posting_key(atom);result.resident=result.resident.saturating_add((predicate.len()+key.as_ref().map(String::len).unwrap_or(0)+160)as u64);
   result.predicates.entry(predicate.clone()).or_default().push(i);if let Some(key)=key{result.grounded.insert(key,i);}
   if result.argument_complete{for (slot,v) in atom.arguments.iter().enumerate(){
    let Some(key)=exact_term_posting_key(v)else{continue;};
    let bound=predicate.len().saturating_add(key.len()).saturating_add(96);
    argument_bytes=argument_bytes.saturating_add(bound);
    if argument_bytes>ARGUMENT_INDEX_BYTES{result.arguments.clear();result.argument_complete=false;break;}
    result.arguments.entry((predicate.clone(),slot,key)).or_default().push(i);
   }}
  }
  if result.argument_complete{result.resident=result.resident.saturating_add(argument_bytes as u64);}
  result
 }
 pub(super) fn reserve(&self)->u64{self.resident}
 pub(super) fn has(&self,atom:&Atom,world:&[Atom])->bool{if let Some(key)=exact_atom_posting_key(atom){self.grounded.contains_key(&key)}else{self.predicates.get(&atom.index_key()).into_iter().flatten().any(|&i|world.get(i)==Some(atom))}}
 fn postings<'a>(&'a self,atom:&Atom)->&'a [usize]{
  let predicate=atom.index_key();let mut result=self.predicates.get(&predicate).map(Vec::as_slice).unwrap_or(&[]);
  if !self.argument_complete{return result;}
  for (slot,arg) in atom.arguments.iter().enumerate(){
   let Some(key)=exact_term_posting_key(arg)else{continue;};let values=self.arguments.get(&(predicate.clone(),slot,key)).map(Vec::as_slice).unwrap_or(&[]);
   // All postings are complete when this index is admitted. Intersecting
   // through the smallest list and exact unification avoids a Cartesian
   // materialization while preserving every feasible binding.
   if values.len()<result.len(){result=values;}if result.is_empty(){break;}
  }
  result
 }
 fn projected(&self,op:&Operator,at:usize,bindings:&Bindings)->Result<Atom,String>{substitute_atom(op.preconditions.get(at).ok_or("E_CONTINUATION: lifted premise cursor")?,bindings)}
 pub(super) fn choose(&self,op:&Operator,remaining:&[usize],bindings:&Bindings,world:&[Atom])->Result<Option<usize>,String>{
  let mut best:Option<(usize,usize,usize)>=None;
  for &i in remaining{let pattern=self.projected(op,i,bindings)?;let mut extent=self.postings(&pattern).len();
   let free=pattern.arguments.iter().flat_map(variables).collect::<BTreeSet<_>>().len();
   if free==0{extent=usize::from(self.has(&pattern,world)&&!self.has(&pattern.opposite(),world));}
   let key=(extent,free,i);if best.is_none_or(|old|key<old){best=Some(key);}if extent==0{break;}
  }
  Ok(best.map(|(_,_,i)|i))
 }
 pub(super) fn next(&self,op:&Operator,i:usize,bindings:&Bindings,offset:usize,world:&[Atom])->Result<Option<usize>,String>{
  let pattern=self.projected(op,i,bindings)?;
  let free=pattern.arguments.iter().any(|a|!variables(a).is_empty());
  if !free{if let Some(key)=exact_atom_posting_key(&pattern){return Ok(self.grounded.get(&key).copied().filter(|&n|n>=offset&&!self.has(&pattern.opposite(),world)));}let rows=self.postings(&pattern);return Ok(rows[rows.partition_point(|&n|n<offset)..].iter().copied().find(|&n|world.get(n)==Some(&pattern)&&!self.has(&pattern.opposite(),world)));}
  let rows=self.postings(&pattern);Ok(rows.get(rows.partition_point(|&n|n<offset)).copied())
 }
}
/// Check only exact newly grounded constraints. Unknown comparisons stay
/// unresolved until a source entity actually binds them. A false result
/// excludes only this binding, never an entire schema or alternative.
pub(super) fn newly_grounded_constraints(op:&Operator,before:&Bindings,after:&Bindings)->Result<bool,String>{
 for c in &op.constraints{
  let left=substitute(&c.left,after)?;let right=substitute(&c.right,after)?;
  if !variables(&left).is_empty()||!variables(&right).is_empty(){continue;}
  let old_left=substitute(&c.left,before)?;let old_right=substitute(&c.right,before)?;
  if variables(&old_left).is_empty()&&variables(&old_right).is_empty(){continue;}
  if matches!(super::exact_constraint(c,&left,&right),Ok(false)){return Ok(false);}
 }
 Ok(true)
}
