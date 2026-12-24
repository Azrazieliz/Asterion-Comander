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
 let deps=dependencies(&nodes,links)?;let mut completed=BTreeSet::<String>::new();let mut result=Vec::new();let mut frontiers=Vec::new();
 while result.len()<nodes.len(){
  let mut ready=nodes.iter().filter(|n|!completed.contains(key(n).unwrap())&&deps[key(n).unwrap()].iter().all(|d|completed.contains(d))).collect::<Vec<_>>();
  if ready.is_empty(){return Err("E_SCOPE: hybrid workflow contains a dependency cycle".into());}
  // Stable owner-list order within identical kind. Independent reads are
  // adjacent to avoid blocking an unrelated read behind pure computation.
  ready.sort_by_key(|n|if n["kind"]=="read"{0}else{1});
  let mut frontier=Vec::new();for n in ready{let id=key(n)?.to_owned();completed.insert(id.clone());frontier.push(id);result.push(n.clone());}
  frontiers.push(frontier);
 }
 Ok((result,json!(frontiers)))
}
pub(crate) fn ready_reads<'a>(nodes:&'a[Value],links:&[Value],at:usize,outputs:&Value)->Result<Vec<&'a Value>,String>{
 let deps=dependencies(nodes,links)?;let mut result=Vec::new();
 for n in nodes.iter().skip(at){if n["kind"]!="read"{break;}let id=key(n)?;if deps[id].iter().any(|d|outputs.get(d).is_none()){break;}result.push(n);}
 Ok(result)
}
