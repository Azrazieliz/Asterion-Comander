//! Project-wide initiative relevance derived from actual unfinished Work dependency
//! chains, not an operation catalogue or a guessed relationship between titles.
//! All paths retain exact host task revision pins. Nothing here executes Work.
use serde::Deserialize;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
#[derive(Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Node{id:String,digest:String,project:String,objective:String,status:String,priority:i64,prerequisites:Vec<String>}
#[derive(Default)]
pub(super) struct Impact{pub count:usize,pub highest_priority:Option<i64>,pub witness:Value,pub unresolved_cycle:bool}
pub(super) struct Agenda{nodes:BTreeMap<String,Node>,dependents:BTreeMap<String,Vec<String>>}
impl Agenda{
 pub(super) fn from_request(q:&Value)->Result<Self,String>{
  let input=q.get("activeWorkGraph").cloned().unwrap_or_else(||json!([]));
  let rows:Vec<Node>=serde_json::from_value(input).map_err(|_|"E_INPUT: active original Work graph")?;
  if rows.len()>2048{return Err("E_RESOURCE: presence Work graph extent".into());}
  let mut nodes=BTreeMap::new();let mut edges=0usize;
  for n in rows{
   if n.id.is_empty()||n.id.len()>200||n.digest.len()!=64||!n.digest.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))||n.project.is_empty()||n.project.len()>200||n.objective.is_empty()||n.objective.len()>4096||!matches!(n.status.as_str(),"queued"|"running"|"paused"|"blocked"|"completed")||n.prerequisites.len()>256{return Err("E_EVIDENCE: original Work graph identity".into());}
   let mut seen=BTreeSet::new();for p in &n.prerequisites{if p.is_empty()||p.len()>200||!seen.insert(p){return Err("E_EVIDENCE: original Work prerequisite".into());}}
   edges+=n.prerequisites.len();if edges>32768{return Err("E_RESOURCE: presence Work dependency extent".into());}
   if nodes.insert(n.id.clone(),n).is_some(){return Err("E_EVIDENCE: repeated original Work graph node".into());}
  }
  let mut dependents:BTreeMap<String,Vec<String>>=BTreeMap::new();
  for n in nodes.values(){for p in &n.prerequisites{if nodes.contains_key(p){dependents.entry(p.clone()).or_default().push(n.id.clone());}}}
  Ok(Self{nodes,dependents})
 }
 pub(super) fn impact(&self,id:&str,c:&AtomicBool)->Result<Impact,String>{
  if !self.nodes.contains_key(id){return Ok(Impact::default());}
  let mut parents=BTreeMap::<String,String>::new();let mut distances=BTreeMap::<String,usize>::new();let mut todo=VecDeque::from([id.to_string()]);distances.insert(id.to_string(),0);
  let mut targets=vec![];let mut cycle=false;
  while let Some(parent)=todo.pop_front(){
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: initiative original dependency reasoning".into());}
   let d=distances[&parent];
   for child in self.dependents.get(&parent).into_iter().flatten(){
    if child==id{cycle=true;continue;}
    if distances.contains_key(child){continue;}
    distances.insert(child.clone(),d+1);parents.insert(child.clone(),parent.clone());todo.push_back(child.clone());
    let row=&self.nodes[child];if row.status!="completed"{targets.push((row,d+1));}
   }
  }
  // Distinguish shared downstream paths from actual cycles: the latter
  // have no topological ordering even if they do not return to the origin.
  if !cycle{
   let mut indegree:BTreeMap<&str,usize>=distances.keys().map(|k|(k.as_str(),0)).collect();
   for k in distances.keys(){for child in self.dependents.get(k).into_iter().flatten(){if let Some(n)=indegree.get_mut(child.as_str()){*n+=1;}}}
   let mut ready:VecDeque<&str>=indegree.iter().filter_map(|(k,n)|(*n==0).then_some(*k)).collect();let mut visited=0;
   while let Some(k)=ready.pop_front(){visited+=1;for child in self.dependents.get(k).into_iter().flatten(){if let Some(n)=indegree.get_mut(child.as_str()){*n-=1;if *n==0{ready.push_back(child);}}}}
   cycle=visited!=indegree.len();
  }
  targets.sort_by(|a,b|b.0.priority.cmp(&a.0.priority).then(a.1.cmp(&b.1)).then(a.0.id.cmp(&b.0.id)));
  let witness=targets.first().map(|(target,_)|{
   let mut path=vec![target.id.clone()];let mut k=target.id.clone();
   while let Some(p)=parents.get(&k){path.push(p.clone());k=p.clone();}path.reverse();
   json!({"objective":target.objective,"project":target.project,"status":target.status,"priority":target.priority,"exactDependencyPath":path.iter().map(|p|json!({"taskId":p,"taskDigest":self.nodes[p].digest})).collect::<Vec<_>>(),"objectiveFulfillmentEstablished":false})
  }).unwrap_or(Value::Null);
  Ok(Impact{count:targets.len(),highest_priority:targets.first().map(|(n,_)|n.priority),witness,unresolved_cycle:cycle})
 }
}
