//! Finite semantic-state closure of independently qualified role maps.
//! A state is predicate, structural argument permutation, polarity and
//! source-sense constraint, not a path string. This eliminates repeated
//! cyclic derivations while retaining a replayable predecessor certificate
//! for every distinct reachable meaning.
use super::*;
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Edge{pub mapping:Value,pub fit_sources:Vec<String>,pub heldout_sources:Vec<String>,pub source_senses:BTreeSet<String>,pub target_senses:BTreeSet<String>}
#[derive(Clone)]
pub(super) struct Graph{pub identity:String,edges:BTreeMap<String,Vec<Edge>>}
impl Graph{
 pub fn compile(catalog:&Value)->Result<Self,String>{
  let mut edges=BTreeMap::<String,Vec<Edge>>::new();
  for family in catalog["entries"].as_object().into_iter().flat_map(|m|m.values()){for entry in family["variants"].as_object().into_iter().flat_map(|m|m.values()){
   if !validated_entry(catalog,entry){continue;}let fit=entry["fit"].as_array().ok_or("E_STATE: role mapping fit")?;let heldout=entry["heldout"].as_array().ok_or("E_STATE: role mapping held-out")?;
   // Revalidate the actual source-pair replay, not simply the stored
   // qualification label. A stale/withdrawn/incompatible source pair
   // cannot become an edge of the current meaning graph.
   let replay=fit.iter().chain(heldout).all(|p|p["ownerExplicitEquivalence"]==true&&decode::<Atom>(&p["sourceAtom"],"original role pair").ok().zip(decode::<Atom>(&p["targetAtom"],"target role pair").ok()).is_some_and(|(a,b)|a.validate(true).is_ok()&&b.validate(true).is_ok()&&transformed(&a,&entry["mapping"])==Some(b)));
   if !replay{continue;}let Some(pred)=entry["mapping"]["sourcePredicate"].as_str()else{continue;};let Some(arity)=entry["mapping"]["arity"].as_u64()else{continue;};let key=json!([pred,arity]).to_string();
   let source_senses=fit.iter().chain(heldout).filter_map(|p|qualified_contextual_sense(&p["sourceCorpusSenseEvidence"])).map(str::to_owned).collect();let target_senses=fit.iter().chain(heldout).filter_map(|p|qualified_contextual_sense(&p["targetCorpusSenseEvidence"])).map(str::to_owned).collect();
   let edge=Edge{mapping:entry["mapping"].clone(),fit_sources:fit.iter().filter_map(|p|p["source"].as_str().map(str::to_owned)).collect(),heldout_sources:heldout.iter().filter_map(|p|p["source"].as_str().map(str::to_owned)).collect(),source_senses,target_senses};edges.entry(key).or_default().push(edge);
  }}
  for rows in edges.values_mut(){rows.sort_by_key(|r|json!(r).to_string());}
  let identity=digest("control.semantic-role-map-graph",&json!(edges))?;Ok(Self{identity,edges})
 }
 pub fn has(&self,atom:&Atom)->bool{self.edges.get(&key(atom)).is_some_and(|v|!v.is_empty())}
 fn edges(&self,atom:&Atom)->&[Edge]{self.edges.get(&key(atom)).map(Vec::as_slice).unwrap_or(&[])}
 pub fn empty(&self)->bool{self.edges.is_empty()}
}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Node{atom:Atom,sense:Option<String>,predecessor:Option<usize>,edge:Option<usize>,first_mapping:Option<String>,depth:usize}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Search{graph_identity:String,original:Atom,nodes:Vec<Node>,visited:BTreeMap<String,usize>,node:usize,edge:usize,work:u64}
fn state_key(a:&Atom,sense:&Option<String>,first:&Option<String>)->String{json!([a,sense,first]).to_string()}
impl Search{
 pub fn new(graph:&Graph,original:&Atom,sense:Option<String>)->Self{let n=Node{atom:original.clone(),sense,predecessor:None,edge:None,first_mapping:None,depth:0};Self{graph_identity:graph.identity.clone(),original:original.clone(),visited:BTreeMap::from([(state_key(original,&n.sense,&None),0)]),nodes:vec![n],node:0,edge:0,work:0}}
 pub fn complete(&self)->bool{self.node>=self.nodes.len()}
 pub fn work(&self)->u64{self.work}
 pub fn advance(&mut self,graph:&Graph,maximum:u64,memory:u64,c:&AtomicBool)->Result<Value,String>{
  if self.graph_identity!=graph.identity||self.node>self.nodes.len()||self.nodes.first().is_none_or(|n|n.atom!=self.original||n.predecessor.is_some()){return Err("E_INTEGRITY: source role graph continuation changed".into());}
  let start=self.work;let mut extent=crate::cognition::workspace::serialized_extent(self)?.saturating_mul(8);while !self.complete()&&self.work-start<maximum{
   if c.load(Ordering::Acquire){return Ok(json!({"kind":"interrupted","actualSemanticStatesRetained":true}));}
   if extent>memory{return Ok(json!({"kind":"memory","minimumMemoryBytes":extent,"actualSemanticStatesRetained":true}));}
   let parent=self.nodes[self.node].clone();let rows=graph.edges(&parent.atom);
   if self.edge>=rows.len(){self.node+=1;self.edge=0;self.work=self.work.saturating_add(1);continue;}
   let edge_index=self.edge;let e=&rows[edge_index];self.edge+=1;self.work=self.work.saturating_add(1);
   if parent.sense.as_ref().is_some_and(|v|!e.source_senses.is_empty()&&!e.source_senses.contains(v)){continue;}
   let Some(target)=transformed(&parent.atom,&e.mapping)else{continue;};
   let first=parent.first_mapping.clone().or_else(||Some(json!([target,e.source_senses,e.mapping]).to_string()));
   let senses=if e.target_senses.is_empty(){vec![None]}else{e.target_senses.iter().cloned().map(Some).collect::<Vec<_>>()};
   for sense in senses{let identity=state_key(&target,&sense,&first);if self.visited.contains_key(&identity){continue;}let n=Node{atom:target.clone(),sense,predecessor:Some(self.node),edge:Some(edge_index),first_mapping:first.clone(),depth:parent.depth.saturating_add(1)};
    extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(&n)?.saturating_mul(16)).saturating_add((identity.len()as u64).saturating_mul(16)+256);self.visited.insert(identity,self.nodes.len());self.nodes.push(n);}
  }
  Ok(if self.complete(){Value::Null}else{json!({"kind":"renewable-work-grant","actualSemanticStatesRetained":true})})
 }
 fn path(&self,graph:&Graph,mut index:usize)->Result<Vec<Value>,String>{let mut route=vec![];while let Some(parent)=self.nodes.get(index).ok_or("E_STATE: role transfer node")?.predecessor{if parent>=index{return Err("E_INTEGRITY: role transfer predecessor cycle".into());}let child=&self.nodes[index];let input=&self.nodes[parent];let e=graph.edges(&input.atom).get(child.edge.ok_or("E_STATE: role transfer edge")?).ok_or("E_STATE: role transfer edge changed")?;if transformed(&input.atom,&e.mapping)!=Some(child.atom.clone()){return Err("E_INTEGRITY: role transfer replay changed".into());}
   route.push(json!({"inputAtom":input.atom,"outputAtom":child.atom,"mapping":e.mapping,"fitSources":e.fit_sources,"heldoutSources":e.heldout_sources,"actualSourceSenseConstraint":input.sense,"actualTargetSenseConstraint":child.sense,"actualQualifiedSourceSenses":e.source_senses,"actualQualifiedTargetSenses":e.target_senses,"sourceDisjointValidated":true}));index=parent;}route.reverse();Ok(route)
 }
 /// No positive or negative answer is consulted to enumerate these
 /// meanings. Equivalent atom identities across multiple routes share
 /// one shortest replay, while first-mapping/sense alternatives remain
 /// explicitly represented for source ambiguity assessment.
 pub fn candidates(&self,graph:&Graph)->Result<Vec<Value>,String>{
  if !self.complete()||self.graph_identity!=graph.identity{return Err("E_CONTINUATION: incomplete source role closure".into());}
  let mut groups=BTreeMap::<String,(usize,Vec<Value>)>::new();for(i,n)in self.nodes.iter().enumerate().skip(1){if n.atom==self.original{continue;}let row=json!({"actualFirstMapping":n.first_mapping,"actualTargetSense":n.sense,"actualPathLength":n.depth});let e=groups.entry(n.atom.key()).or_insert_with(||(i,vec![]));if n.depth<self.nodes[e.0].depth{e.0=i;}if !e.1.contains(&row){e.1.push(row);}}
  groups.into_values().map(|(i,alternatives)|{let n=&self.nodes[i];Ok(json!({"atom":n.atom,"mappingPath":self.path(graph,i)?,"actualSourceSenseAlternatives":alternatives,"actualFiniteSemanticStateClosureComplete":true,"sourceDisjointValidated":true,"worldFactsAsserted":false,"actualPathLength":n.depth}))}).collect()
 }
 pub fn first_candidates(&self,graph:&Graph)->Result<Vec<Value>,String>{Ok(self.candidates(graph)?.into_iter().filter(|r|r["actualPathLength"]==1).collect())}
}
/// Existing callers use complete finite closure rather than enumerating
/// every simple path. Cancellation cannot turn an incomplete search into
/// a unique or qualified candidate set.
pub(super) fn complete_candidates(s:&Interaction,original:&Atom,c:&AtomicBool)->Vec<Value>{
 let Ok(graph)=Graph::compile(&s.discourse[FIELD])else{return vec![];};if !graph.has(original){return vec![];}let mut cursor=Search::new(&graph,original,None);while !cursor.complete(){if cursor.advance(&graph,4096,u64::MAX,c).is_err()||c.load(Ordering::Acquire){return vec![];}}cursor.candidates(&graph).unwrap_or_default()
}
