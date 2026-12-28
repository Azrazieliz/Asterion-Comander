//! Dependency order for closed read/native hybrid workflows. Graph structure,
//! not the order of the user-supplied node list, determines ready stages.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
fn key(v:&Value)->Result<&str,String>{v["id"].as_str().filter(|s|!s.is_empty()).ok_or("E_TYPE: workflow schedule node identity".into())}
pub(crate) fn dependencies(nodes:&[Value],links:&[Value])->Result<BTreeMap<String,BTreeSet<String>>,String>{
 let mut deps=BTreeMap::new();for n in nodes{let id=key(n)?;if deps.insert(id.to_owned(),BTreeSet::new()).is_some(){return Err("E_TYPE: duplicate graph schedule node".into());}}
 for n in nodes{let id=key(n)?;for prior in n["after"].as_array().into_iter().flatten(){let prev=prior.as_str().ok_or("E_TYPE: explicit graph ordering dependency")?;if prev==id||!deps.contains_key(prev){return Err("E_SCOPE: unknown or self ordering dependency".into());}deps.get_mut(id).unwrap().insert(prev.into());}}
 for e in links{let a=e["fromNode"].as_str().ok_or("E_TYPE: graph producer identity")?;let b=e["toNode"].as_str().ok_or("E_TYPE: graph consumer identity")?;if a==b||!deps.contains_key(a)||!deps.contains_key(b){return Err("E_SCOPE: unknown or self dataflow dependency".into());}deps.get_mut(b).unwrap().insert(a.into());}
 Ok(deps)
}
/// Kahn frontiers preserve explicit precedence and permit all independent read
/// nodes to be admitted together. Native computation remains work-granted.
pub(crate) fn schedule(nodes:Vec<Value>,links:&[Value])->Result<(Vec<Value>,Value),String>{
 let deps=dependencies(&nodes,links)?;let ids=nodes.iter().map(|n|key(n).map(str::to_owned)).collect::<Result<Vec<_>,_>>()?;
 let index=ids.iter().enumerate().map(|(i,id)|(id.as_str(),i)).collect::<BTreeMap<_,_>>();
 let mut incoming=vec![0usize;nodes.len()];let mut children=vec![Vec::<usize>::new();nodes.len()];
 for(node,parents)in deps{let child=index[node.as_str()];incoming[child]=parents.len();for parent in parents{children[index[parent.as_str()]].push(child);}}
 let mut ready=(0..nodes.len()).filter(|&i|incoming[i]==0).collect::<BTreeSet<_>>();let mut result=Vec::with_capacity(nodes.len());let mut frontiers=Vec::new();
 while !ready.is_empty(){
  let mut current=ready.into_iter().collect::<Vec<_>>();current.sort_by_key(|&i|(if nodes[i]["kind"]=="read"{0}else{1},i));
  let mut frontier=Vec::with_capacity(current.len());let mut next=BTreeSet::new();
  for i in current{frontier.push(ids[i].clone());result.push(nodes[i].clone());for &child in &children[i]{incoming[child]=incoming[child].checked_sub(1).ok_or("E_INTEGRITY: duplicate source dependency edge")?;if incoming[child]==0{next.insert(child);}}}
  frontiers.push(frontier);ready=next;
 }
 if result.len()!=nodes.len(){return Err("E_SCOPE: hybrid workflow contains a dependency cycle".into());}
 Ok((result,json!(frontiers)))
}
pub(crate) fn ready_reads<'a>(nodes:&'a[Value],links:&[Value],at:usize,outputs:&Value)->Result<Vec<&'a Value>,String>{
 let deps=dependencies(nodes,links)?;let mut result=Vec::new();
 for n in nodes.iter().skip(at){if n["kind"]!="read"{break;}let id=key(n)?;if deps[id].iter().any(|d|outputs.get(d).is_none()){break;}result.push(n);}
 Ok(result)
}
