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
pub(super) struct Impact{pub count:usize,pub highest_priority:Option<i64>,pub witness:Value,pub unresolved_cycle:bool,pub immediate_readiness_count:usize,pub transitively_proposed_count:usize,pub unresolved_prerequisite_count:usize,pub readiness_witness:Value}
pub(super) struct Agenda{nodes:BTreeMap<String,Node>,dependents:BTreeMap<String,Vec<String>>}
impl Agenda{
 pub(super) fn from_request(q:&Value)->Result<Self,String>{
  let input=q.get("activeWorkGraph").cloned().unwrap_or_else(||json!([]));
  let rows:Vec<Node>=serde_json::from_value(input).map_err(|_|"E_INPUT: active original Work graph")?;
  let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);if super::engineering::resident_bytes(&input)?.saturating_mul(4)>memory{return Err("E_RESOURCE: presence Work graph resident extent".into());}
  let mut nodes=BTreeMap::new();let mut edges=0usize;
  for n in rows{
   if n.id.is_empty()||n.id.len()>200||n.digest.len()!=64||!n.digest.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))||n.project.is_empty()||n.project.len()>200||n.objective.is_empty()||!matches!(n.status.as_str(),"queued"|"running"|"paused"|"blocked"|"completed"){return Err("E_EVIDENCE: original Work graph identity".into());}
   let mut seen=BTreeSet::new();for p in &n.prerequisites{if p.is_empty()||p.len()>200||!seen.insert(p){return Err("E_EVIDENCE: original Work prerequisite".into());}}
   edges=edges.saturating_add(n.prerequisites.len());if edges as u64>memory/128{return Err("E_RESOURCE: presence Work dependency resident extent".into());}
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
  // Counterfactual readiness of the exact dependency graph, not predicted
  // task success. A completed node only establishes its own work receipt;
  // independently blocked prerequisites and missing graph nodes stay open.
  let completed=self.nodes.values().filter(|n|n.status=="completed").map(|n|n.id.as_str()).collect::<BTreeSet<_>>();
  let mut conditional=completed.clone();conditional.insert(id);
  let immediate=targets.iter().filter(|(n,d)|*d==1&&n.prerequisites.iter().all(|p|conditional.contains(p.as_str()))&&!n.prerequisites.iter().all(|p|completed.contains(p.as_str()))).map(|(n,_)|n.id.as_str()).collect::<BTreeSet<_>>();
  // Successive rounds expose potential dependency chains only if every
  // other exact prerequisite can also be supported by this same graph.
  // This is a proposal dependency analysis, not a permission or completion.
  let mut pending=BTreeMap::<&str,usize>::new();let mut ready=VecDeque::<&str>::new();
  for(n,_) in &targets{let id=n.id.as_str();if conditional.contains(id){continue;}let missing=n.prerequisites.iter().filter(|p|!conditional.contains(p.as_str())).count();pending.insert(id,missing);if missing==0{ready.push_back(id);}}
  while let Some(node)=ready.pop_front(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: initiative readiness closure".into());}if !conditional.insert(node){continue;}
   for child in self.dependents.get(node).into_iter().flatten(){if let Some(missing)=pending.get_mut(child.as_str()){if *missing>0{*missing-=1;if *missing==0{ready.push_back(child.as_str());}}}}
  }
  let mut unresolved=BTreeMap::<String,Value>::new();for(n,_)in &targets{
   if conditional.contains(n.id.as_str()){continue;}
   for p in &n.prerequisites{if conditional.contains(p.as_str()){continue;}
    let v=if let Some(source)=self.nodes.get(p){json!({"actualPrerequisiteTaskId":p,"actualPrerequisiteTaskDigest":source.digest,"actualPrerequisiteStatus":source.status,"actualOriginalPrerequisiteObjective":source.objective,"outsideHypotheticalReadinessClosure":true})}
    else{json!({"actualPrerequisiteTaskId":p,"actualPrerequisiteStatus":"not-present-in-reviewed-work-graph","outsideHypotheticalReadinessClosure":true})};unresolved.entry(p.clone()).or_insert(v);
   }
  }
  let transitively_proposed_count=targets.iter().filter(|(n,_)|conditional.contains(n.id.as_str())).count();
  let readiness_witness=json!({"assumedOnlySelectedTaskBecomesComplete":id,"actuallyCompletedPrerequisiteTaskIds":completed,"immediatelyEligibleDependentTaskIds":immediate,"conditionallyPotentialDownstreamTaskIds":targets.iter().filter(|(n,_)|conditional.contains(n.id.as_str())).map(|(n,_)|json!({"taskId":n.id,"taskDigest":n.digest,"originalObjective":n.objective})).collect::<Vec<_>>(),"otherUnresolvedExactPrerequisites":unresolved.values().collect::<Vec<_>>(),"actualTaskSuccessOrActionAuthorized":false});
  targets.sort_by(|a,b|b.0.priority.cmp(&a.0.priority).then(a.1.cmp(&b.1)).then(a.0.id.cmp(&b.0.id)));
  let witness=targets.first().map(|(target,_)|{
   let mut path=vec![target.id.clone()];let mut k=target.id.clone();
   while let Some(p)=parents.get(&k){path.push(p.clone());k=p.clone();}path.reverse();
   json!({"objective":target.objective,"project":target.project,"status":target.status,"priority":target.priority,"exactDependencyPath":path.iter().map(|p|json!({"taskId":p,"taskDigest":self.nodes[p].digest})).collect::<Vec<_>>(),"objectiveFulfillmentEstablished":false})
  }).unwrap_or(Value::Null);
  Ok(Impact{count:targets.len(),highest_priority:targets.first().map(|(n,_)|n.priority),witness,unresolved_cycle:cycle,immediate_readiness_count:immediate.len(),transitively_proposed_count,unresolved_prerequisite_count:unresolved.len(),readiness_witness})
 }
}
