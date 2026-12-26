//! Canonical typed dataflow identity from observed strategy graphs. Ordinal
//! differences between independent branches are not different competencies;
//! distinct typed edges or mechanism choices never collapse on color alone.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use super::sha;
struct Edge{from:usize,to:usize,shape:Value}
fn permute(items:&mut [usize],at:usize,out:&mut Vec<Vec<usize>>){
 if at==items.len(){out.push(items.to_vec());return;}
 for i in at..items.len(){items.swap(at,i);permute(items,at+1,out);items.swap(at,i);}
}
fn encoding(order:&[usize],labels:&[Value],edges:&[Edge])->Option<String>{
 let mut pos=vec![0usize;order.len()];for(i,old)in order.iter().enumerate(){*pos.get_mut(*old)?=i;}
 let mut edge_labels=edges.iter().map(|e|json!([pos[e.from],pos[e.to],e.shape])).collect::<Vec<_>>();edge_labels.sort_by_key(Value::to_string);
 Some(json!({"nodes":order.iter().map(|i|&labels[*i]).collect::<Vec<_>>(),"edges":edge_labels}).to_string())
}
fn best_encoding(groups:&[Vec<Vec<usize>>],at:usize,order:&mut Vec<usize>,labels:&[Value],edges:&[Edge],best:&mut Option<String>)->Option<()>{
 if at==groups.len(){let next=encoding(order,labels,edges)?;if best.as_ref().is_none_or(|old|next<*old){*best=Some(next);}return Some(());}
 for p in &groups[at]{let size=order.len();order.extend(p);best_encoding(groups,at+1,order,labels,edges,best)?;order.truncate(size);}Some(())
}
pub(super) fn identity(body:&Value,include_mechanism:bool)->Option<String>{
 let nodes=body["stageRoles"].as_array()?;if nodes.is_empty()||nodes.len()>32{return None;}
 let mut ord=BTreeMap::new();let mut labels=Vec::new();for n in nodes{
  let original=n["role"].as_u64()?;if ord.insert(original,labels.len()).is_some()||!n["mechanismSignature"].is_object()||!n["terminalGoalRole"].is_boolean(){return None;}
  let mut label=json!({"mechanismSignature":n["mechanismSignature"],"terminalGoalRole":n["terminalGoalRole"]});
  if include_mechanism{label["actualMechanismDigest"]=json!(n["observedMechanismDigest"].as_str()?);}
  labels.push(label);
 }
 let mut edges=Vec::new();for e in body["dependencyTopology"].as_array()?{
  if edges.len()>=256{return None;}
  let from=*ord.get(&e["producerRole"].as_u64()?)?;let to=*ord.get(&e["consumerRole"].as_u64()?)?;
  if from==to||!e["producerOutputShape"].is_object()||!e["consumerInputShape"].is_object(){return None;}
  edges.push(Edge{from,to,shape:json!([e["producerOutputShape"],e["consumerInputShape"]])});
 }
 // Verify actual dependency topology is acyclic before canonicalizing.
 let mut done=BTreeSet::new();while done.len()<nodes.len(){let next=(0..nodes.len()).find(|n|!done.contains(n)&&edges.iter().filter(|e|e.to==*n).all(|e|done.contains(&e.from)))?;done.insert(next);}
 let mut colors=labels.iter().map(|l|sha(&l.to_string())).collect::<Vec<_>>();
 // Structural color refinement selects only permutation buckets; exact
 // canonical graph encoding below, not the colors, establishes identity.
 for _ in 0..nodes.len(){let mut next=Vec::new();for n in 0..nodes.len(){let mut neighborhood=Vec::new();for e in &edges{
  if e.from==n{neighborhood.push(json!(["out",e.shape,colors[e.to]]));}if e.to==n{neighborhood.push(json!(["in",e.shape,colors[e.from]]));}}
  neighborhood.sort_by_key(Value::to_string);next.push(sha(&json!([colors[n],neighborhood]).to_string()));}colors=next;}
 let mut keyed=BTreeMap::<String,Vec<usize>>::new();for(n,color)in colors.into_iter().enumerate(){keyed.entry(color).or_default().push(n);}
 let mut total=1usize;for items in keyed.values(){for k in 2..=items.len(){total=total.checked_mul(k)?;if total>256{return None;}}}
 let mut permutations=Vec::new();for mut group in keyed.into_values(){let mut variants=Vec::new();permute(&mut group,0,&mut variants);permutations.push(variants);}
 let mut best=None;best_encoding(&permutations,0,&mut Vec::new(),&labels,&edges,&mut best)?;
 Some(sha(&json!(["asterion.control.canonical-actual-strategy-graph/1",include_mechanism,best?]).to_string()))
}
