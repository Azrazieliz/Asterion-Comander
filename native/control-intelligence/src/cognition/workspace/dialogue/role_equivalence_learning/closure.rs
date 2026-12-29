//! Finite semantic-state closure of independently qualified role maps.
//! A state is predicate, structural argument permutation, polarity and
//! source-sense constraint, not a path string. This eliminates repeated
//! cyclic derivations while retaining a replayable predecessor certificate
//! for every distinct reachable meaning.
use super::*;
#[derive(Clone,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="camelCase")]
struct SensePair{source:String,target:String,fit_sources:BTreeSet<String>,heldout_sources:BTreeSet<String>,fit_sha256:BTreeSet<String>,heldout_sha256:BTreeSet<String>}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Edge{pub mapping:Value,pub fit_sources:Vec<String>,pub heldout_sources:Vec<String>,pub source_senses:BTreeSet<String>,pub target_senses:BTreeSet<String>,paired_senses:Vec<SensePair>,lexical_origin_sources:BTreeSet<String>,#[serde(default)] required_source_concept:Option<String>,#[serde(default)] required_target_concept:Option<String>,#[serde(default)] correction_evidence:Value}
#[derive(Clone)]
pub(super) struct Graph{pub identity:String,edges:BTreeMap<String,Vec<Edge>>}
impl Graph{
 pub fn compile(s:&Interaction)->Result<Self,String>{Self::compile_families(s,None)}
 /// The correction-derived graph is a read-only query mechanism. Other
 /// consumers deliberately use the explicit equivalence catalog only.
 pub fn compile_query(s:&Interaction,requested:&[Atom],memory:u64,c:&AtomicBool)->Result<Self,String>{
  let mut graph=Self::compile(s)?;
  for q in correction_acquisition::acquire(s,requested,memory,c)?{
   let fit_sources=q.fit.iter().flat_map(|r|r.roots.iter().cloned()).collect::<BTreeSet<_>>();
   let heldout_sources=q.heldout.iter().flat_map(|r|r.roots.iter().cloned()).collect::<BTreeSet<_>>();
   let fit_sha256=q.fit.iter().flat_map(|r|r.content.iter().cloned()).collect::<BTreeSet<_>>();
   let heldout_sha256=q.heldout.iter().flat_map(|r|r.content.iter().cloned()).collect::<BTreeSet<_>>();
   let senses=BTreeSet::from([q.concept.clone()]);
   let pair=SensePair{source:q.concept.clone(),target:q.concept.clone(),fit_sources:fit_sources.clone(),heldout_sources:heldout_sources.clone(),fit_sha256,heldout_sha256};
   let evidence=json!({"actualFrozenMapping":q.map,"actualIndependentOriginalFit":q.fit.iter().map(|r|&r.evidence).collect::<Vec<_>>(),"actualReservedOriginalOwnerCorrectionReplay":q.heldout.iter().map(|r|&r.evidence).collect::<Vec<_>>(),"actualSourceAndParticipantDisjoint":true,"actualAllRetainedScopedContradictionsChecked":true,"actualScope":"read-only-current-qualified-concept","actualUnfamiliarCompetencyNotEstablished":true,"actualUniversalEquivalenceNotInferred":true,"ownerExplicitEquivalence":false,"worldFactsAsserted":false});
   let k=json!([q.map["sourcePredicate"],q.map["arity"]]).to_string();
   graph.edges.entry(k).or_default().push(Edge{mapping:q.map,fit_sources:fit_sources.into_iter().collect(),heldout_sources:heldout_sources.into_iter().collect(),source_senses:senses.clone(),target_senses:senses,paired_senses:vec![pair],lexical_origin_sources:BTreeSet::new(),required_source_concept:Some(q.concept.clone()),required_target_concept:Some(q.concept),correction_evidence:evidence});
  }
  for rows in graph.edges.values_mut(){rows.sort_by_key(|r|json!(r).to_string());}
  graph.identity=digest("control.semantic-role-map-graph",&json!(graph.edges))?;Ok(graph)
 }

 pub fn compile_reachable(s:&Interaction,original:&Atom,memory:u64,c:&AtomicBool)->Result<(Self,u64),String>{let catalog=&s.discourse[FIELD];
  // Sparse predicate adjacency: only actual connected lexical signatures
  // can enter a role-equivalence proof. Unrelated retained learning does
  // not require constructing or repeatedly scanning its semantic graph.
  let mut frontier=std::collections::VecDeque::from([key(original)]);let mut visited=BTreeSet::<String>::new();let mut extent=0u64;
  while let Some(k)=frontier.pop_front(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: sparse source-role graph".into());}if !visited.insert(k.clone()){continue;}let Some(family)=catalog["entries"].get(&k)else{continue;};extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(family)?.saturating_mul(8));if extent>memory/2{return Err(format!("E_RESOURCE: sparse source-role graph needs {} bytes",extent.saturating_mul(2)));}
   for entry in family["variants"].as_object().into_iter().flat_map(|m|m.values()){let (Some(target),Some(arity))=(entry["mapping"]["targetPredicate"].as_str(),entry["mapping"]["arity"].as_u64())else{continue;};if validated_entry(catalog,entry)&&live_entry_origins(s,entry){let next=json!([target,arity]).to_string();if !visited.contains(&next){frontier.push_back(next);}}}
  }
  Ok((Self::compile_families(s,Some(&visited))?,extent))
 }
 fn compile_families(s:&Interaction,selected:Option<&BTreeSet<String>>)->Result<Self,String>{let catalog=&s.discourse[FIELD];
  let mut edges=BTreeMap::<String,Vec<Edge>>::new();
  let families=catalog["entries"].as_object();let chosen:Box<dyn Iterator<Item=&Value>+'_>=match selected{Some(keys)=>Box::new(keys.iter().filter_map(|k|families.and_then(|m|m.get(k)))),None=>Box::new(families.into_iter().flat_map(|m|m.values()))};
  for family in chosen{for entry in family["variants"].as_object().into_iter().flat_map(|m|m.values()){
   if !validated_entry(catalog,entry)||!live_entry_origins(s,entry){continue;}let fit=entry["fit"].as_array().ok_or("E_STATE: role mapping fit")?;let heldout=entry["heldout"].as_array().ok_or("E_STATE: role mapping held-out")?;
   // Revalidate the actual source-pair replay, not simply the stored
   // qualification label. A stale/withdrawn/incompatible source pair
   // cannot become an edge of the current meaning graph.
   let replay=fit.iter().chain(heldout).all(|p|p["ownerExplicitEquivalence"]==true&&decode::<Atom>(&p["sourceAtom"],"original role pair").ok().zip(decode::<Atom>(&p["targetAtom"],"target role pair").ok()).is_some_and(|(a,b)|a.validate(true).is_ok()&&b.validate(true).is_ok()&&transformed(&a,&entry["mapping"])==Some(b)));
   if !replay{continue;}let Some(pred)=entry["mapping"]["sourcePredicate"].as_str()else{continue;};let Some(arity)=entry["mapping"]["arity"].as_u64()else{continue;};let key=json!([pred,arity]).to_string();
   let source_senses=fit.iter().chain(heldout).filter_map(|p|qualified_contextual_sense(&p["sourceCorpusSenseEvidence"])).map(str::to_owned).collect();let target_senses=fit.iter().chain(heldout).filter_map(|p|qualified_contextual_sense(&p["targetCorpusSenseEvidence"])).map(str::to_owned).collect();
   let mut paired=BTreeMap::<(String,String),(BTreeSet<String>,BTreeSet<String>,BTreeSet<String>,BTreeSet<String>)>::new();
   for (rows,held) in [(fit,false),(heldout,true)]{for p in rows{let (Some(source),Some(target),Some(root))=(qualified_contextual_sense(&p["sourceCorpusSenseEvidence"]),qualified_contextual_sense(&p["targetCorpusSenseEvidence"]),p["source"].as_str())else{continue;};let Some(sha)=p["actualOriginalSourceSha256"].as_str().filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit()))else{continue;};if p["actualMetalinguisticSourceScope"]["ownerExplicitEquivalence"]!=true||["nativeSourceEvidence","nativeTargetEvidence"].iter().any(|k|p[*k]["actualOriginalContentSha256"].as_str().is_none_or(|v|v.len()!=64)||p[*k]["actualSource"].as_str()!=Some(root)){continue;}let item=paired.entry((source.into(),target.into())).or_default();if held{item.1.insert(root.into());item.3.insert(sha.into());}else{item.0.insert(root.into());item.2.insert(sha.into());}}}
   let paired_senses=paired.into_iter().filter_map(|((source,target),(fit_sources,heldout_sources,fit_sha256,heldout_sha256))|(!fit_sources.is_empty()&&!heldout_sources.is_empty()&&fit_sources.is_disjoint(&heldout_sources)&&fit_sha256.is_disjoint(&heldout_sha256)).then_some(SensePair{source,target,fit_sources,heldout_sources,fit_sha256,heldout_sha256})).collect();
   let scope=explicit_concept_scope(entry);let edge=Edge{mapping:entry["mapping"].clone(),fit_sources:fit.iter().filter_map(|p|p["source"].as_str().map(str::to_owned)).collect(),heldout_sources:heldout.iter().filter_map(|p|p["source"].as_str().map(str::to_owned)).collect(),source_senses,target_senses,paired_senses,lexical_origin_sources:fit.iter().chain(heldout).flat_map(pair_origin_roots).collect(),required_source_concept:scope.as_ref().and_then(|v|v["source"].as_str()).map(str::to_owned),required_target_concept:scope.as_ref().and_then(|v|v["target"].as_str()).map(str::to_owned),correction_evidence:Value::Null};edges.entry(key).or_default().push(edge);
  }}
  for rows in edges.values_mut(){rows.sort_by_key(|r|json!(r).to_string());}
  let identity=digest("control.semantic-role-map-graph",&json!(edges))?;Ok(Self{identity,edges})
 }
 pub fn has(&self,atom:&Atom)->bool{self.edges.get(&key(atom)).is_some_and(|v|!v.is_empty())}
 pub fn requires_source_concept(&self,atom:&Atom)->bool{self.edges(atom).iter().any(|e|e.required_source_concept.is_some())}
 fn edges(&self,atom:&Atom)->&[Edge]{self.edges.get(&key(atom)).map(Vec::as_slice).unwrap_or(&[])}
 pub fn empty(&self)->bool{self.edges.is_empty()}
 pub fn actual_extent(&self)->Result<u64,String>{Ok(crate::cognition::workspace::serialized_extent(&self.edges)?.saturating_mul(8))}
}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Node{atom:Atom,sense:Option<String>,predecessor:Option<usize>,edge:Option<usize>,first_mapping:Option<String>,depth:usize,#[serde(default)] concept_qualified:bool}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Search{graph_identity:String,original:Atom,nodes:Vec<Node>,visited:BTreeMap<String,usize>,node:usize,edge:usize,work:u64}
fn state_key(a:&Atom,sense:&Option<String>,first:&Option<String>,qualified:bool)->String{json!([a,sense,first,qualified]).to_string()}
impl Search{
 pub fn new(graph:&Graph,original:&Atom,sense:Option<String>)->Self{let n=Node{atom:original.clone(),concept_qualified:sense.is_some(),sense,predecessor:None,edge:None,first_mapping:None,depth:0};Self{graph_identity:graph.identity.clone(),original:original.clone(),visited:BTreeMap::from([(state_key(original,&n.sense,&None,n.concept_qualified),0)]),nodes:vec![n],node:0,edge:0,work:0}}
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
   if e.required_source_concept.as_ref().is_some_and(|sense|parent.sense.as_ref()!=Some(sense)){continue;}
   if parent.sense.as_ref().is_some_and(|v|!e.source_senses.is_empty()&&!e.source_senses.contains(v)){continue;}
   let Some(target)=transformed(&parent.atom,&e.mapping)else{continue;};
   let first=parent.first_mapping.clone().or_else(||Some(json!([target,e.source_senses,e.mapping]).to_string()));
   // Only actual fit/held-out source-target sense pairs carry
   // concept identity. An exact learned lexical transform may still be
   // proposed with unknown target sense; it may not invent the missing
   // semantic edge by multiplying unrelated endpoint inventories.
   let mut senses=e.paired_senses.iter().filter(|p|parent.sense.as_ref().is_none_or(|v|v==&p.source)).map(|p|Some(p.target.clone())).collect::<BTreeSet<_>>();
   if let Some(required)=&e.required_target_concept{senses.retain(|v|v.as_ref()==Some(required));if senses.is_empty(){continue;}}else if senses.is_empty()||parent.sense.is_none(){senses.insert(None);}
   for sense in senses{let qualified=parent.concept_qualified&&e.paired_senses.iter().any(|pair|parent.sense.as_deref()==Some(pair.source.as_str())&&sense.as_deref()==Some(pair.target.as_str()));let identity=state_key(&target,&sense,&first,qualified);if self.visited.contains_key(&identity){continue;}let n=Node{atom:target.clone(),sense,predecessor:Some(self.node),edge:Some(edge_index),first_mapping:first.clone(),depth:parent.depth.saturating_add(1),concept_qualified:qualified};
    extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(&n)?.saturating_mul(16)).saturating_add((identity.len()as u64).saturating_mul(16)+256);self.visited.insert(identity,self.nodes.len());self.nodes.push(n);}
  }
  Ok(if self.complete(){Value::Null}else{json!({"kind":"renewable-work-grant","actualSemanticStatesRetained":true})})
 }
 fn path(&self,graph:&Graph,mut index:usize)->Result<Vec<Value>,String>{let mut route=vec![];while let Some(parent)=self.nodes.get(index).ok_or("E_STATE: role transfer node")?.predecessor{if parent>=index{return Err("E_INTEGRITY: role transfer predecessor cycle".into());}let child=&self.nodes[index];let input=&self.nodes[parent];let e=graph.edges(&input.atom).get(child.edge.ok_or("E_STATE: role transfer edge")?).ok_or("E_STATE: role transfer edge changed")?;if transformed(&input.atom,&e.mapping)!=Some(child.atom.clone()){return Err("E_INTEGRITY: role transfer replay changed".into());}
   let pair=e.paired_senses.iter().find(|p|input.sense.as_deref()==Some(p.source.as_str())&&child.sense.as_deref()==Some(p.target.as_str()));
   route.push(json!({"actualIndependentlyPairedConceptTransition":pair,"actualOriginalLexicalOriginSources":e.lexical_origin_sources,"inputAtom":input.atom,"outputAtom":child.atom,"mapping":e.mapping,"fitSources":e.fit_sources,"heldoutSources":e.heldout_sources,"actualSourceSenseConstraint":input.sense,"actualTargetSenseConstraint":child.sense,"actualQualifiedSourceSenses":e.source_senses,"actualQualifiedTargetSenses":e.target_senses,"actualRequiredSourceConcept":e.required_source_concept,"actualRequiredTargetConcept":e.required_target_concept,"actualOwnerConfirmedCorrectionTransferEvidence":e.correction_evidence,"sourceDisjointValidated":true}));index=parent;}route.reverse();Ok(route)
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
 pub fn concept_candidates(&self,graph:&Graph)->Result<Vec<Value>,String>{
  if !self.complete()||self.graph_identity!=graph.identity{return Err("E_CONTINUATION: incomplete source role closure".into());}
  let mut result=BTreeMap::<String,Value>::new();for(i,n)in self.nodes.iter().enumerate().skip(1){if n.atom==self.original||n.sense.is_none()||!n.concept_qualified{continue;}let path=self.path(graph,i)?;if path.iter().any(|e|!e["actualIndependentlyPairedConceptTransition"].is_object()){continue;}let identity=json!([n.atom,n.sense]).to_string();let current=json!({"atom":n.atom,"mappingPath":path,"actualTargetQualifiedConcept":n.sense,"sourceDisjointValidated":true,"actualAllRoleAndPolarityTransitionsSourcePaired":true,"actualFiniteSemanticStateClosureComplete":true,"worldFactsAsserted":false,"actualPathLength":n.depth});if result.get(&identity).is_none_or(|old|n.depth<(old["actualPathLength"].as_u64().unwrap_or(u64::MAX)as usize)){result.insert(identity,current);}}
  Ok(result.into_values().collect())
 }
 pub fn first_candidates(&self,graph:&Graph)->Result<Vec<Value>,String>{Ok(self.candidates(graph)?.into_iter().filter(|r|r["actualPathLength"]==1).collect())}
}
/// Revalidate the exact source-concept path without repeating graph
/// search. Rebuild only the current explicit catalog families actually
/// named by the receipt, then compare the paired fit/held-out concept
/// transition and exact role/polarity projection of every edge.
pub(super) fn frontier_concept_path_live(s:&Interaction,original:&Atom,target:&Atom,sense:&str,path:&Value)->Result<bool,String>{
 let Some(rows)=path.as_array().filter(|v|!v.is_empty())else{return Ok(false);};let mut keys=BTreeSet::new();for row in rows{let Ok(a)=decode::<Atom>(&row["inputAtom"],"actual original source concept path input")else{return Ok(false);};keys.insert(key(&a));}let graph=Graph::compile_families(s,Some(&keys))?;let mut atom=original.clone();let mut concept=sense.to_owned();
 for row in rows{let Ok(next)=decode::<Atom>(&row["outputAtom"],"actual original source concept path result")else{return Ok(false);};if row["inputAtom"]!=json!(atom)||row["actualSourceSenseConstraint"]!=concept||row["actualOwnerConfirmedCorrectionTransferEvidence"].is_object(){return Ok(false);}let Some(next_concept)=row["actualTargetSenseConstraint"].as_str()else{return Ok(false);};let valid=graph.edges(&atom).iter().any(|e|e.mapping==row["mapping"]&&transformed(&atom,&e.mapping)==Some(next.clone())&&json!(e.fit_sources)==row["fitSources"]&&json!(e.heldout_sources)==row["heldoutSources"]&&json!(e.required_source_concept)==row["actualRequiredSourceConcept"]&&json!(e.required_target_concept)==row["actualRequiredTargetConcept"]&&e.paired_senses.iter().any(|pair|pair.source==concept&&pair.target==next_concept&&json!(pair)==row["actualIndependentlyPairedConceptTransition"]));if !valid{return Ok(false);}atom=next;concept=next_concept.into();}
 Ok(atom==*target)
}

/// Revalidate correction-derived current read role paths only against
/// the actual retained source correction catalog and exact paired
/// semantics. This is a linear proof replay, not an answer search.
pub(super) fn retained_correction_role_path_live(s:&Interaction,original:&Atom,target:&Atom,path:&Value)->Result<bool,String>{
 let Some(rows)=path.as_array().filter(|v|!v.is_empty())else{return Ok(false);};let memory=if s.meaning_memory_grant==0{64<<20}else{s.meaning_memory_grant};let c=AtomicBool::new(false);let mut requested=Vec::new();for row in rows{let Ok(a)=decode::<Atom>(&row["inputAtom"],"actual retained correction role input")else{return Ok(false);};requested.push(a);}let graph=match Graph::compile_query(s,&requested,memory,&c){Ok(g)=>g,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};let mut atom=original.clone();
 for row in rows{let Ok(next)=decode::<Atom>(&row["outputAtom"],"actual retained correction role output")else{return Ok(false);};if row["inputAtom"]!=json!(atom){return Ok(false);}let accepted=graph.edges(&atom).iter().any(|e|e.mapping==row["mapping"]&&transformed(&atom,&e.mapping)==Some(next.clone())&&json!(e.fit_sources)==row["fitSources"]&&json!(e.heldout_sources)==row["heldoutSources"]&&json!(e.required_source_concept)==row["actualRequiredSourceConcept"]&&json!(e.required_target_concept)==row["actualRequiredTargetConcept"]&&e.correction_evidence==row["actualOwnerConfirmedCorrectionTransferEvidence"]&&{
  let pair=&row["actualIndependentlyPairedConceptTransition"];if pair.is_object(){e.paired_senses.iter().any(|p|json!(p)==*pair&&row["actualSourceSenseConstraint"]==p.source&&row["actualTargetSenseConstraint"]==p.target)}else{e.correction_evidence.is_null()}
 });if !accepted{return Ok(false);}atom=next;
 }Ok(atom==*target)
}

/// Existing callers use complete finite closure rather than enumerating
/// every simple path. Cancellation cannot turn an incomplete search into
/// a unique or qualified candidate set.
pub(super) fn complete_candidates(s:&Interaction,original:&Atom,c:&AtomicBool)->Vec<Value>{
 let Ok(graph)=Graph::compile(s)else{return vec![];};if !graph.has(original){return vec![];}let mut cursor=Search::new(&graph,original,original_owner_sense(s,original));while !cursor.complete(){if cursor.advance(&graph,4096,u64::MAX,c).is_err()||c.load(Ordering::Acquire){return vec![];}}cursor.candidates(&graph).unwrap_or_default()
}
