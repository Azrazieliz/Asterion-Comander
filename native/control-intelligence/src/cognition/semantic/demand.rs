//! Exact demand-directed source reasoning. The backward slice is computed
//! from actual admitted rule conclusions and premises, including both
//! requested polarities. It does not declare global knowledge complete or
//! remove irrelevant rules, facts, or pending work.
use super::{Atom,Rule};
use std::collections::{BTreeMap,BTreeSet,VecDeque};

pub(super) struct Demand{
 pub(super) rules:BTreeSet<usize>,
 pub(super) pending_premise_relations:BTreeSet<String>,
 pub(super) anchor_rules:BTreeMap<String,Vec<(usize,usize)>>,
}
impl Demand{
 pub(super) fn compile(queries:&[Atom],rules:&[Rule])->Self{
  let mut by_conclusion=BTreeMap::<String,Vec<usize>>::new();
  for(i,r)in rules.iter().enumerate(){by_conclusion.entry(r.conclusion.index_key()).or_default().push(i);}
  let mut pending=VecDeque::new();for q in queries{pending.push_back(q.index_key());pending.push_back(q.opposite().index_key());}
  let mut relations=BTreeSet::<String>::new();let mut selected=BTreeSet::new();let mut premise_relations=BTreeSet::new();let mut anchors=BTreeMap::<String,Vec<(usize,usize)>>::new();
  while let Some(key)=pending.pop_front(){if !relations.insert(key.clone()){continue;}
   for &i in by_conclusion.get(&key).into_iter().flatten(){if selected.insert(i){for(p,atom)in rules[i].premises.iter().enumerate(){let key=atom.index_key();premise_relations.insert(key.clone());anchors.entry(key.clone()).or_default().push((i,p));pending.push_back(key);}}}
  }
  for rows in anchors.values_mut(){rows.sort_unstable();rows.dedup();}
  Self{rules:selected,pending_premise_relations:premise_relations,anchor_rules:anchors}
 }
 pub(super) fn receives_delta(&self,atom:&Atom)->bool{self.pending_premise_relations.contains(&atom.index_key())}
 pub(super) fn pending_seed(&self,atom:&Atom,rule:usize,premise:usize)->bool{
  self.anchor_rules.get(&atom.index_key()).is_some_and(|rows|rows.get(rows.partition_point(|&pair|pair<(rule,premise))).is_some())
 }
}
