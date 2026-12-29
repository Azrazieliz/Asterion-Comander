//! Native relational structure mapping over actual source observations.
//! Entity correspondences and relation correspondences are discovered
//! together from connected graphs, rather than copying an answer from a
//! similar word. Case outcomes are excluded from formation and independently
//! held-out source cases test the proposed transfer.
use super::*;
use serde::{Deserialize,Serialize};
// A resource grant limits a slice, not graph arity, connected depth,
// candidate count, or total number of source observations.
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Edge{arguments:Vec<Value>,entities:BTreeSet<String>,predicate:String,negative:bool,id:String,sources:BTreeSet<String>}
#[derive(Clone,Debug,Default,Serialize,Deserialize)]
struct Mapping{entities:BTreeMap<String,String>,relations:BTreeMap<String,String>,#[serde(default)] concepts:BTreeMap<String,String>,matched:Vec<(usize,usize)>,score:u64}
// Preserve the distinction between an entity, a concept, a literal and a
// structured scope. Arbitrary string leaves inside JSON are not referents.
// Native source roles explicitly identify which values denote participants.
#[derive(Clone,Debug)]
enum AnalogyTerm{Entity(String),Concept(String),Literal(Value),Array(Vec<AnalogyTerm>),RoleGroup(Vec<AnalogyTerm>),Record(BTreeMap<String,AnalogyTerm>)}
impl AnalogyTerm{
 fn collect_entities(&self,out:&mut BTreeSet<String>){match self{Self::Entity(v)=>{out.insert(v.clone());},Self::Array(v)|Self::RoleGroup(v)=>for term in v{term.collect_entities(out)},Self::Record(v)=>for term in v.values(){term.collect_entities(out)},_=>{}}}
}
fn scalar_entity(v:&Value)->AnalogyTerm{v.as_str().filter(|v|!v.is_empty()).map(|v|AnalogyTerm::Entity(v.into())).unwrap_or_else(||AnalogyTerm::Literal(v.clone()))}
fn scoped_operand(v:&Value)->AnalogyTerm{
 let Some(fields)=v.as_object()else{return AnalogyTerm::Literal(v.clone());};
 let mode=v["mode"].as_str().unwrap_or("");
 let exact=matches!(mode,"named-entity"|"source-resolved-entity"|"exact-entity");
 let mut result=BTreeMap::new();
 for (key,value) in fields{
  // Display and original surface POS are witnesses, not the canonical
  // participant or relationship. Their original bytes remain in Edge.
  if matches!(key.as_str(),"display"|"actualNominalHeadPartOfSpeech"){continue;}
  let projected=if key=="term"&&exact{scalar_entity(value)}else if key=="mode"&&exact{AnalogyTerm::Literal(json!("exact-entity"))}
   else if key=="term"&&value["nominalCoordination"].is_object(){
    let group=&value["nominalCoordination"];let mut content=BTreeMap::new();
    if let Some(fields)=group.as_object(){for(k,v)in fields{let row=if k=="members"{v.as_array().map(|members|AnalogyTerm::Array(members.iter().map(scoped_operand).collect())).unwrap_or_else(||AnalogyTerm::Literal(v.clone()))}else{AnalogyTerm::Literal(v.clone())};content.insert(k.clone(),row);}}
    AnalogyTerm::Record(BTreeMap::from([("nominalCoordination".into(),AnalogyTerm::Record(content))]))
   }else{AnalogyTerm::Literal(value.clone())};
  result.insert(key.clone(),projected);
 }
 AnalogyTerm::Record(result)
}
fn scoped_frame(v:&Value)->AnalogyTerm{
 let Some(fields)=v.as_object()else{return AnalogyTerm::Literal(v.clone());};let mut result=BTreeMap::new();
 for(key,value)in fields{if matches!(key.as_str(),"actualOriginalSourceClauseDisplay"|"actualSourceEventIdentity"){continue;}let term=if key=="roles"{
  // Compare canonical role identity independent of language word
  // order. Repeated role labels retain all members and only align when
  // their individual correspondence is forced by the current structure.
  value.as_array().map(|roles|{
   let mut groups=BTreeMap::<String,Vec<AnalogyTerm>>::new();
   for r in roles{
    let Some(label)=r["role"].as_str()else{return AnalogyTerm::Literal(value.clone());};
    let Some(row)=r.as_object()else{return AnalogyTerm::Literal(value.clone());};
    let projected=AnalogyTerm::Record(row.iter().map(|(k,v)|(k.clone(),if k=="operand"{scoped_operand(v)}else{AnalogyTerm::Literal(v.clone())})).collect());
    groups.entry(label.into()).or_default().push(projected);
   }
   AnalogyTerm::Record(groups.into_iter().map(|(k,v)|(k,AnalogyTerm::RoleGroup(v))).collect())
  }).unwrap_or_else(||AnalogyTerm::Literal(value.clone()))
 }else{AnalogyTerm::Literal(value.clone())};result.insert(key.clone(),term);}
 AnalogyTerm::Record(result)
}
fn role_term(predicate:&str,index:usize,v:&Value)->AnalogyTerm{
 if literal_role(predicate,index){return AnalogyTerm::Literal(v.clone());}
 if predicate=="source_scoped_predication"{if index==0{let mut meaning=v.clone();if let Some(o)=meaning.as_object_mut(){o.remove("independentlyQualifiedCanonicalCoreRoleMembers");}return AnalogyTerm::Concept(meaning.to_string());}if index==1{return scoped_frame(v);}}
 if predicate=="be"&&index==1{return AnalogyTerm::Concept(v.to_string());}
 scalar_entity(v)
}
fn align_role(a:&AnalogyTerm,b:&AnalogyTerm,m:&mut Mapping)->bool{match(a,b){
 (AnalogyTerm::Entity(a),AnalogyTerm::Entity(b))=>bind(&mut m.entities,a,b),
 (AnalogyTerm::Concept(a),AnalogyTerm::Concept(b))=>bind(&mut m.concepts,a,b),
 (AnalogyTerm::Literal(a),AnalogyTerm::Literal(b))=>a==b,
 (AnalogyTerm::Array(a),AnalogyTerm::Array(b))=>a.len()==b.len()&&a.iter().zip(b).all(|(a,b)|align_role(a,b,m)),
 (AnalogyTerm::RoleGroup(a),AnalogyTerm::RoleGroup(b))=>{
  if a.len()!=b.len(){return false;}
  let mut left=(0..a.len()).collect::<BTreeSet<_>>();let mut right=(0..b.len()).collect::<BTreeSet<_>>();
  while !left.is_empty(){
   let mut forced=None;for &i in &left{
    let candidates=right.iter().filter_map(|&j|{let mut next=m.clone();align_role(&a[i],&b[j],&mut next).then_some((j,next))}).collect::<Vec<_>>();
    if candidates.is_empty(){return false;}if candidates.len()==1{let(j,next)=candidates.into_iter().next().unwrap();forced=Some((i,j,next));break;}
   }
   // Do not choose an arbitrary correspondence. The outer search can
   // first acquire another connected edge and then revisit this group.
   let Some((i,j,next))=forced else{return false;};*m=next;left.remove(&i);right.remove(&j);
  }true
 },
 (AnalogyTerm::Record(a),AnalogyTerm::Record(b))=>a.len()==b.len()&&a.iter().all(|(k,v)|b.get(k).is_some_and(|other|align_role(v,other,m))),
 _=>false
}}

fn literal_role(predicate:&str,index:usize)->bool{
 matches!((predicate,index),("event_argument",1)|("event_relation",1)|("event_grammatical_tense",1))
}
fn source_edge(s:&Interaction,f:&semantic::Fact)->Option<Edge>{
 if f.epistemic.conditional()||!f.valid.contains(s.time)||f.sources.is_empty()||f.atom.arguments.is_empty()||f.atom.predicate=="event_source_statement"{return None;}
 if !s.knowledge.query(&f.atom,s.time).ok().is_some_and(|r|r["status"]=="supported"&&r["closureComplete"]==true){return None;}
 let mut entities=BTreeSet::new();for (i,v) in f.atom.arguments.iter().enumerate(){role_term(&f.atom.predicate,i,v).collect_entities(&mut entities);}if entities.is_empty(){return None;}
 Some(Edge{arguments:f.atom.arguments.clone(),entities,predicate:f.atom.predicate.clone(),negative:f.atom.negative,id:f.id.clone(),sources:f.sources.iter().cloned().collect()})
}
fn incident(e:&Edge,at:&str)->bool{e.entities.contains(at)}
fn component(edges:&[Edge],anchor:&str,exclude:Option<&str>)->Vec<usize>{
 let mut adjacency=BTreeMap::<&str,Vec<usize>>::new();for(i,e)in edges.iter().enumerate(){if exclude==Some(e.predicate.as_str()){continue;}for name in &e.entities{adjacency.entry(name.as_str()).or_default().push(i);}}
 let mut seen=BTreeSet::from([anchor]);let mut frontier=std::collections::VecDeque::from([anchor]);let mut result=BTreeSet::new();
 while let Some(node)=frontier.pop_front(){if let Some(neighbors)=adjacency.get(node){for &i in neighbors{if result.insert(i){for name in &edges[i].entities{if seen.insert(name.as_str()){frontier.push_back(name.as_str());}}}}}}
 result.into_iter().collect()
}
fn bind(map:&mut BTreeMap<String,String>,source:&str,target:&str)->bool{
 if let Some(v)=map.get(source){return v==target;}if map.values().any(|v|v==target){return false;}map.insert(source.into(),target.into());true
}
fn extend(edges:&[Edge],base:&Mapping,ai:usize,bi:usize)->Option<Mapping>{
 let a=&edges[ai];let b=&edges[bi];
 if ai==bi||a.negative!=b.negative||a.arguments.len()!=b.arguments.len()||base.matched.iter().any(|(i,j)|*i==ai||*j==bi){return None;}
 if !a.entities.iter().any(|v|base.entities.contains_key(v))||!a.entities.iter().filter_map(|v|base.entities.get(v)).all(|v|b.entities.contains(v)){return None;}
 let mut next=base.clone();if !a.arguments.iter().zip(&b.arguments).enumerate().all(|(i,(x,y))|align_role(&role_term(&a.predicate,i,x),&role_term(&b.predicate,i,y),&mut next))||!bind(&mut next.relations,&a.predicate,&b.predicate){return None;}
 // The two graphs must not be supported by the same original evidence.
 if !a.sources.is_disjoint(&b.sources)||base.matched.iter().any(|(i,j)|!edges[*i].sources.is_disjoint(&b.sources)||!edges[*j].sources.is_disjoint(&a.sources)){return None;}
 let exact=if a.predicate==b.predicate{3}else{0};let shared=if !a.entities.is_disjoint(&b.entities){1}else{0};
 next.score+=5+exact+shared;next.matched.push((ai,bi));next.matched.sort_unstable();Some(next)
}
fn mapping_key(m:&Mapping)->String{asterion_store::persistence::hash(json!([m.entities,m.relations,m.concepts,m.matched]).to_string().as_bytes())}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct SearchFrame{mapping:Mapping,source:usize,target:usize}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Search{a:Vec<usize>,b:Vec<usize>,target_postings:BTreeMap<String,Vec<usize>>,frontier:Vec<SearchFrame>,visited:BTreeSet<String>,best:Vec<Mapping>,best_score:u64,work:u64}
fn signature(e:&Edge)->String{format!("{}:{}",e.negative,e.arguments.len())}
impl Search{
 fn new(edges:&[Edge],source:&str,target:&str,exclude:Option<&str>)->Self{
  let a=component(edges,source,exclude);let b=component(edges,target,exclude);let seed=Mapping{entities:BTreeMap::from([(source.to_owned(),target.to_owned())]),..Default::default()};
  let mut target_postings=BTreeMap::<String,Vec<usize>>::new();for &i in &b{target_postings.entry(signature(&edges[i])).or_default().push(i);}
  Self{a,b,target_postings,frontier:vec![SearchFrame{mapping:seed.clone(),source:0,target:0}],visited:BTreeSet::from([mapping_key(&seed)]),best:vec![],best_score:0,work:0}
 }
 fn advance(&mut self,edges:&[Edge],budget:&mut u64,memory:u64,cancel:&AtomicBool)->Result<Option<u64>,String>{
  if self.a.iter().chain(&self.b).any(|&i|i>=edges.len())||self.target_postings.values().flatten().any(|&i|i>=edges.len()){return Err("E_CONTINUATION: invalid source relation index".into());}
  if self.frontier.iter().map(|f|&f.mapping).chain(&self.best).any(|m|m.matched.iter().any(|&(i,j)|i>=edges.len()||j>=edges.len())){return Err("E_CONTINUATION: invalid matched relation index".into());}
  let mut resident=super::super::serialized_extent(self)?.saturating_mul(8);
  while *budget>0&&!self.frontier.is_empty()&&!cancel.load(Ordering::Acquire){
   let frame=self.frontier.last().unwrap();let max_edges=self.a.len().min(self.b.len());
   let upper=frame.mapping.score.saturating_add((max_edges.saturating_sub(frame.mapping.matched.len())as u64).saturating_mul(9));
   if upper<self.best_score||frame.source>=self.a.len()||self.b.is_empty(){if let Some(old)=self.frontier.pop(){resident=resident.saturating_sub(super::super::serialized_extent(&old)?.saturating_mul(8));}*budget-=1;self.work=self.work.saturating_add(1);continue;}
   let ai=self.a[frame.source];let posting=self.target_postings.get(&signature(&edges[ai]));
   let target_count=posting.map_or(0,Vec::len);
   if frame.target>=target_count||!edges[ai].entities.iter().any(|e|frame.mapping.entities.contains_key(e)){
    let frame=self.frontier.last_mut().unwrap();frame.source+=1;frame.target=0;*budget-=1;self.work=self.work.saturating_add(1);continue;
   }
   let bi=posting.unwrap()[frame.target];let candidate=extend(edges,&frame.mapping,ai,bi);
   let admitted=if let Some(ref candidate)=candidate{let key=mapping_key(candidate);if self.visited.contains(&key){None}else{Some(key)}}else{None};
   if let(Some(candidate),Some(key))=(&candidate,&admitted){
    let extra=super::super::serialized_extent(candidate)?.saturating_mul(24).saturating_add(key.len()as u64*8+512);
    if resident.saturating_add(extra)>memory{resident=super::super::serialized_extent(self)?.saturating_mul(8);if resident.saturating_add(extra)>memory{return Ok(Some(resident.saturating_add(extra)));}}resident=resident.saturating_add(extra);
   }
   let frame=self.frontier.last_mut().unwrap();frame.target+=1;if frame.target==target_count{frame.target=0;frame.source+=1;}
   *budget-=1;self.work=self.work.saturating_add(1);
   if let(Some(candidate),Some(key))=(candidate,admitted){
    self.visited.insert(key);
    if !candidate.matched.is_empty(){if candidate.score>self.best_score{self.best_score=candidate.score;self.best.clear();}if candidate.score==self.best_score{self.best.push(candidate.clone());}}
    self.frontier.push(SearchFrame{mapping:candidate,source:0,target:0});
   }
  }Ok(None)
 }
 fn complete(&self)->bool{self.frontier.is_empty()}
}
fn edge_receipt(e:&Edge)->Value{json!({"arguments":e.arguments,"subject":e.arguments.first(),"object":e.arguments.get(1),"predicate":e.predicate,"negative":e.negative,"actualFactId":e.id,"sourceRoots":e.sources})}
fn receipt(edges:&[Edge],m:&Mapping)->Value{
 let pairs=m.matched.iter().map(|(i,j)|json!({"sourceEdge":edge_receipt(&edges[*i]),"targetEdge":edge_receipt(&edges[*j]),"samePolarity":true,"sameOrderedRoleCorrespondence":true,"lexicallyIdenticalPredicate":edges[*i].predicate==edges[*j].predicate,"relationSemanticEquivalenceNotAssumed":true})).collect::<Vec<_>>();
 json!({"entityCorrespondences":m.entities,"relationCorrespondences":m.relations,"conceptCorrespondences":m.concepts,"actualEntityConceptAndLiteralRolesDistinct":true,"independentlyObservedStructuralPairs":pairs,"connectedEdgeCount":m.matched.len(),"structuralScore":m.score,"oneToOneEntityMapping":true,"oneToOnePredicateMapping":true,"sourceAnalogicalStructureNotWorldFact":true})
}
fn graph_roots(edges:&[Edge],m:&Mapping,source_side:bool)->BTreeSet<String>{m.matched.iter().flat_map(|(i,j)|edges[if source_side{*i}else{*j}].sources.iter().cloned()).collect()}
fn transfer_role(predicate:&str,index:usize,v:&Value,mapping:&Mapping)->Option<Value>{
 // An output must preserve original literal structures. Mapped scoped
 // event frames are evidence only until there is an exact native
 // source-qualified construction path for the full derived proposition.
 if predicate=="source_scoped_predication"{return None;}
 match role_term(predicate,index,v){
  AnalogyTerm::Entity(s)=>mapping.entities.get(&s).map(|s|json!(s)),
  AnalogyTerm::Concept(s)=>mapping.concepts.get(&s).and_then(|v|serde_json::from_str(v).ok()),
  AnalogyTerm::Literal(v)=>Some(v),
  _=>None
 }
}
fn observation(s:&Interaction,query:&Atom,entity:&str,fixed_slot:usize,edges:&[Edge],source:&str,m:&Mapping,fact:&Fact)->Option<Value>{
 if fact.epistemic.conditional()||!fact.valid.contains(s.time)||fact.atom.predicate!=query.predicate||fact.atom.arguments.len()!=query.arguments.len()||fact.atom.arguments[fixed_slot].as_str()!=Some(source){return None;}
 if !s.knowledge.query(&fact.atom,s.time).ok().is_some_and(|r|r["status"]=="supported"&&r["closureComplete"]==true){return None;}
 let arguments=fact.atom.arguments.iter().enumerate().map(|(i,v)|transfer_role(&fact.atom.predicate,i,v,m)).collect::<Option<Vec<_>>>()?;
 let mut proposal=query.clone();proposal.arguments=arguments;proposal.negative=fact.atom.negative;
 if proposal.arguments[fixed_slot].as_str()!=Some(entity)||proposal.validate(true).is_err(){return None;}
 let mut pattern=query.clone();pattern.negative=proposal.negative;
 if !semantic::unify_atom(&pattern,&proposal,&mut semantic::Bindings::new()).ok()?{return None;}
 let src=graph_roots(edges,m,true);let target=graph_roots(edges,m,false);let mut actual=src.clone();actual.extend(fact.sources.iter().cloned());
 if !actual.is_disjoint(&target)||fact.sources.is_empty(){return None;}
 Some(json!({"proposal":proposal,"sourceCaseAnchor":source,"sourceOutcomeWitness":{"fact":fact.id,"atom":fact.atom,"sources":fact.sources},"structuralMapping":receipt(edges,m),"sourceCaseEvidenceRoots":actual,"targetStructureEvidenceRoots":target,"outcomeExcludedFromMappingFormation":true,"stillNeedsIndependentTargetObservation":true,"outcomeWitnessCurrentlySupported":true}))
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct TransferCase{anchor:String,slots:Vec<usize>,held:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct TransferCursor{
 #[serde(default)] role_schema:u32,revision:String,source:String,time:Option<i64>,query:Atom,entity:String,slot:usize,next_fact:usize,
 edges:Vec<Edge>,cases:Vec<TransferCase>,case_at:usize,search:Option<Search>,mapping_at:usize,outcome_at:usize,
 current_proposals:BTreeMap<String,Value>,case_consensus:Option<Value>,fit:Vec<Value>,held:Vec<Value>,ambiguous:Vec<Value>,
 fit_frozen:bool
}
pub(super) fn explain(s:&mut Interaction,_grant:&Value,_cancel:&AtomicBool)->Result<bool,String>{
 if s.answers["status"]!="unknown"||s.answers["closureComplete"]!=true||s.meaning["act"]!="query"{return Ok(false);}
 let query=atoms(&s.meaning)?;let [query]=query.as_slice()else{return Ok(false);};
 if !query.arguments.iter().any(|v|!semantic::variables(v).is_empty()){return Ok(false);}
 let anchors=query.arguments.iter().enumerate().filter(|(i,v)|matches!(role_term(&query.predicate,*i,v),AnalogyTerm::Entity(_))).filter_map(|(i,v)|v.as_str().map(|e|(e,i))).collect::<Vec<_>>();
 let [(entity,slot)]=anchors.as_slice()else{return Ok(false);};let(entity,slot)=(*entity,*slot);
 // The predecessor exact predicate scan already retained all actual source
 // row identities. Use them, rather than scan the same outcome corpus again.
 let Some(rows)=s.pending.as_ref().and_then(|v|v.get("slots")).and_then(Value::as_array)else{return Ok(false);};
 let mut candidates=BTreeMap::<String,Vec<usize>>::new();
 for row in rows{let Some(index)=row.as_u64().and_then(|i|usize::try_from(i).ok())else{continue;};let Some(f)=s.knowledge.bases.get(index)else{continue;};
  if f.atom.predicate==query.predicate&&f.atom.arguments.len()==query.arguments.len()&&!f.epistemic.conditional()&&f.valid.contains(s.time){if let Some(source)=f.atom.arguments[slot].as_str().filter(|v|*v!=entity){candidates.entry(source.into()).or_default().push(index);}}
 }
 if candidates.is_empty(){return Ok(false);}
 let mut cases=candidates.into_iter().map(|(anchor,slots)|TransferCase{anchor,slots,held:false}).collect::<Vec<_>>();
 // Decide membership using case identity, not outcome. Complete the fit
 // partition before independently observing any held outcome.
 cases.sort_by_key(|c|asterion_store::persistence::hash(c.anchor.as_bytes()));let held_start=if cases.len()>1{cases.len()-(cases.len()/3).max(1)}else{cases.len()};for case in &mut cases[held_start..]{case.held=true;}
 let cursor=TransferCursor{role_schema:2,revision:s.knowledge.revision.clone(),source:s.source.clone(),time:s.time,query:query.clone(),entity:entity.into(),slot,next_fact:0,edges:vec![],cases,case_at:0,search:None,mapping_at:0,outcome_at:0,current_proposals:BTreeMap::new(),case_consensus:None,fit:vec![],held:vec![],ambiguous:vec![],fit_frozen:false};
 s.pending=Some(json!(cursor));s.phase="source-structural-analogy-inference".into();s.blocker=Value::Null;Ok(true)
}
fn reset_case(c:&mut TransferCursor){c.case_at+=1;c.search=None;c.mapping_at=0;c.outcome_at=0;c.current_proposals.clear();c.case_consensus=None;}
pub(super) fn advance_inference(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let mut c:TransferCursor=decode(s.pending.as_ref().ok_or("E_CONTINUATION: missing structural transfer cursor")?,"resumable structural transfer")?;
 if c.revision!=s.knowledge.revision||c.source!=s.source||c.time!=s.time||c.next_fact>s.knowledge.bases.len()||c.case_at>c.cases.len()||c.slot>=c.query.arguments.len(){return Err("E_REVISION: structural transfer evidence changed".into());}
 if c.role_schema!=2{
  if !matches!(role_term(&c.query.predicate,c.slot,&c.query.arguments[c.slot]),AnalogyTerm::Entity(_)){s.pending=None;s.phase="formulate".into();s.blocker=Value::Null;return Ok(());}
  // Preserve the original source cases and frozen outcome-independent
  // partition, but never mix previous untyped edges with typed meaning.
  c.role_schema=2;c.next_fact=0;c.edges.clear();c.case_at=0;c.search=None;c.mapping_at=0;c.outcome_at=0;c.current_proposals.clear();c.case_consensus=None;c.fit.clear();c.held.clear();c.ambiguous.clear();c.fit_frozen=false;
 }
 let mut budget=grant["work"].as_u64().unwrap_or(10000);let initial=budget;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let cursor_memory=super::super::serialized_extent(&c)?.saturating_mul(8);let parent=super::super::serialized_extent(s)?.saturating_mul(8).saturating_sub(cursor_memory);
 let available=memory.saturating_sub(parent);let mut resident=cursor_memory;let mut blocked=None;
 while c.next_fact<s.knowledge.bases.len()&&budget>0&&!cancel.load(Ordering::Acquire){
  if let Some(edge)=source_edge(s,&s.knowledge.bases[c.next_fact]){
   // No outcome predicate can be used to form a structural correspondence.
   if edge.predicate!=c.query.predicate{let extra=super::super::serialized_extent(&edge)?.saturating_mul(12);
    if resident.saturating_add(extra)>available{blocked=Some(parent.saturating_add(resident).saturating_add(extra));break;}resident=resident.saturating_add(extra);c.edges.push(edge);}
  }
  c.next_fact+=1;budget-=1;
 }
 while blocked.is_none()&&c.next_fact==s.knowledge.bases.len()&&c.case_at<c.cases.len()&&budget>0&&!cancel.load(Ordering::Acquire){
  let case=&c.cases[c.case_at];
  if case.held&&!c.fit_frozen{c.fit_frozen=true;}
  if c.search.is_none(){c.search=Some(Search::new(&c.edges,&case.anchor,&c.entity,None));budget-=1;if budget==0{break;}}
  if !c.search.as_ref().unwrap().complete(){
   let search_memory=super::super::serialized_extent(c.search.as_ref().unwrap())?.saturating_mul(8);
   let fixed=super::super::serialized_extent(&c)?.saturating_mul(8).saturating_sub(search_memory);
   blocked=c.search.as_mut().unwrap().advance(&c.edges,&mut budget,available.saturating_sub(fixed),cancel)?.map(|n|parent.saturating_add(fixed).saturating_add(n));
  }
  let search=c.search.as_ref().unwrap();
  if blocked.is_some()||!search.complete()||budget==0{break;}
  if search.best.is_empty(){c.ambiguous.push(json!({"sourceCase":case.anchor,"held":case.held,"reason":"no-connected-structural-correspondence"}));reset_case(&mut c);continue;}
  // Every optimal structure must license the same outcome. Evaluate one
  // original outcome row at a time and retain the precise progress cursor.
  if c.mapping_at>=search.best.len(){if let Some(row)=c.case_consensus.take(){if case.held{c.held.push(row);}else{c.fit.push(row);}}reset_case(&mut c);continue;}
  let mapping=&search.best[c.mapping_at];
  if c.outcome_at<case.slots.len(){
   let index=case.slots[c.outcome_at];let fact=s.knowledge.bases.get(index).ok_or("E_CONTINUATION: source outcome index changed")?;
   if let Some(row)=observation(s,&c.query,&c.entity,c.slot,&c.edges,&case.anchor,mapping,fact){
    let key=row["proposal"].to_string();
    if !c.current_proposals.contains_key(&key){let extra=super::super::serialized_extent(&row)?.saturating_mul(8);
     if super::super::serialized_extent(&c)?.saturating_mul(8).saturating_add(extra)>available{blocked=Some(parent.saturating_add(super::super::serialized_extent(&c)?.saturating_mul(8)).saturating_add(extra));break;}
     c.current_proposals.insert(key,row);
    }
   }c.outcome_at+=1;budget-=1;continue;
  }
  let agrees=c.current_proposals.len()==1&&c.case_consensus.as_ref().is_none_or(|previous|c.current_proposals.values().next().is_some_and(|row|row["proposal"]==previous["proposal"]));
  if !agrees{c.ambiguous.push(json!({"sourceCase":case.anchor,"held":case.held,"reason":"optimal-structural-mappings-do-not-imply-one-outcome","competingOutcomes":c.current_proposals.keys().collect::<Vec<_>>(),"sourceCaseStillUnresolved":true}));reset_case(&mut c);}
  else{if c.case_consensus.is_none(){c.case_consensus=c.current_proposals.values().next().cloned();}c.current_proposals.clear();c.mapping_at+=1;c.outcome_at=0;}budget-=1;
 }
 let done=c.next_fact==s.knowledge.bases.len()&&c.case_at==c.cases.len();
 if !done{
  experience(s,"semantic.source-structural-analogy",initial-budget,None,Value::Null);
  s.answers["structuralTransferProgress"]=json!({"actualSourceCases":c.cases.len(),"evaluatedCases":c.case_at,"fitPartitionFrozen":c.fit_frozen,"knowledgeRevision":c.revision,"sourceObservationsScanned":c.next_fact,"searchComplete":false,"renewableResourceBudget":true});
  s.pending=Some(json!(c));s.blocker=if let Some(n)=blocked{json!({"kind":"memory","minimumMemoryBytes":n})}else if cancel.load(Ordering::Acquire){json!({"kind":"interrupted"})}else{Value::Null};return Ok(());
 }
 let mut families=BTreeMap::<String,Vec<Value>>::new();for row in c.fit{families.entry(row["proposal"].to_string()).or_default().push(row);}
 let mut results=vec![];
 for(_,group)in families{
  let mut used=BTreeSet::<String>::new();let mut independent=vec![];
  for row in group{let roots=row["sourceCaseEvidenceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if roots.is_empty()||!roots.is_disjoint(&used){continue;}used.extend(roots);independent.push(row);}
  if independent.is_empty(){continue;}let proposed=&independent[0]["proposal"];let mut validation=vec![];let mut contrary=vec![];let mut held_roots=BTreeSet::<String>::new();
  for row in &c.held{let roots=row["sourceCaseEvidenceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if roots.is_empty()||!roots.is_disjoint(&used)||!roots.is_disjoint(&held_roots){continue;}held_roots.extend(roots);if row["proposal"]==*proposed{validation.push(row.clone());}else{contrary.push(row.clone());}}
  results.push(json!({"proposedTargetRelation":proposed,"actualFitCaseMappings":independent,"independentHeldoutCaseMappings":validation,"differentHeldoutOutcomes":contrary,"sourceDisjointValidation":!validation.is_empty()&&contrary.is_empty()&&!c.ambiguous.iter().any(|v|v["held"]==true),"hypothesisNotWorldFact":true,"requiresActualTargetObservation":true}));
 }
 results.sort_by_key(|r|(r["sourceDisjointValidation"]!=true,std::cmp::Reverse(r["actualFitCaseMappings"].as_array().map(Vec::len).unwrap_or(0))));
 s.answers["sourceStructuralAnalogy"]=json!({"originalUnresolvedQuery":c.query,"candidateTransferredRelations":results,"actualUnresolvedSourceCases":c.ambiguous,"sourceCaseCount":c.cases.len(),"completeCaseSearch":true,"actualCaseOutcomeExcludedFromMapping":true,"heldoutNotUsedForFormation":true,"targetAnswerStillUnknown":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 let mut suggestions=vec![];for r in results.iter().take(3){if let Ok(atom)=decode::<Atom>(&r["proposedTargetRelation"],"source structural analogy proposal"){
  let text=if s.language=="en"{realize_scoped_leaf(s,&json!(atom),grant,cancel)?.unwrap_or_else(||format!("{} {}",atom.predicate,atom.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", ")))}else{surface_graph::realize_multilingual(s,&atom,grant,cancel)?.and_then(|v|v["text"].as_str().map(str::to_owned)).unwrap_or_else(||format!("{} {}",atom.predicate,atom.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", ")))};
  let qualification=if r["sourceDisjointValidation"]==true{"an independently checked structural analogy"}else{"a provisional structural analogy"};suggestions.push(format!("{text} ({qualification})"));
 }}
 if !suggestions.is_empty(){s.responses.push(json!({"text":format!("I can’t establish the answer directly. Connected similarities in the retained source cases suggest these possibilities to investigate: {}. They are not confirmed observations of the target.",suggestions.join(" / ")),"basis":"source-structural-analogy"}));}
 experience(s,"semantic.source-structural-analogy",initial-budget,Some(!results.is_empty()),Value::Null);s.pending=None;s.blocker=Value::Null;s.phase="realize".into();Ok(())
}

const FOCUS:&str="sourceStructuralAnalogyFocus";
fn norm(v:&str)->String{v.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn operation(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}
 let language=if matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){s.language.clone()}else{automatic_language::candidates(s,grant)?.languages.first().cloned().unwrap_or_else(||"en".into())};
 let model=if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}}else{let Some(p)=control_language_structure::multilingual_pack::get(&language,memory)?else{return Ok(None);}; &p.model};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let Some(nodes)=graph["tokens"].as_array()else{return Ok(None);};let Some(root)=nodes.iter().find(|n|n["head"]==0).and_then(|n|n["id"].as_u64())else{return Ok(None);};
 let question=s.text.trim_end().ends_with(['?','？'])||nodes.iter().any(|n|n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int")));
 let imperative=nodes.iter().find(|n|n["id"]==root).is_some_and(|n|n["partOfSpeech"]=="VERB"&&n["tag"].as_str().is_some_and(|t|t.contains("Mood=Imp"))||n["partOfSpeech"]=="VERB"&&!nodes.iter().any(|n|n["head"]==root&&n["relation"]=="nsubj"));
 if !question&&!imperative{return Ok(None);}
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let mut anchors=BTreeSet::new();for(w,p)in [("analogy","n"),("analogous","a"),("analogical","a"),("similar","a"),("similarity","n"),("resemble","v"),("correspond","v"),("comparison","n"),("compare","v")]{anchors.extend(english.original_candidates(w,p,cancel)?.into_keys());}
 let mut witnesses=vec![];let mut deictic=false;let mut nominal_spans=vec![];
 for n in nodes{
  let pos=n["partOfSpeech"].as_str().unwrap_or("");let tag=n["tag"].as_str().unwrap_or("");let raw=n["surface"].as_str().unwrap_or("");deictic|=tag.contains("PronType=Dem")||pos=="PRON"&&tag.contains("Person=3");
  if matches!(pos,"NOUN"|"PROPN"){nominal_spans.push(n["byteSpan"].clone());}
  let part=match pos{"NOUN"=>"n","VERB"=>"v","ADJ"=>"a","ADV"=>"r",_=>continue};let mut forms=BTreeSet::from([raw.to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(raw));}
  for form in forms{let ids=if language=="en"{english.original_candidates(&form,part,cancel)?.into_keys().collect::<BTreeSet<_>>()}else{foreign.english_senses(&language,&form,Some(pos),cancel)?.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect()};
   let overlap=ids.intersection(&anchors).cloned().collect::<Vec<_>>();if !overlap.is_empty(){witnesses.push(json!({"sourceLemma":form,"originalSourceSpan":n["byteSpan"],"sharedOriginalAnalogySynsets":overlap}));}
  }
 }
 if witnesses.is_empty(){return Ok(None);}Ok(Some(json!({"sourceLanguage":language,"sourceAnalogyOperationWitnesses":witnesses,"sourceNominalHeadSpans":nominal_spans,"sourceDeicticReference":deictic,"originalStructure":graph,"sourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,&graph,&Value::Null).unwrap_or(Value::Null)})))
}
fn actual_label_matches(s:&Interaction,edges:&[Edge],w:&Value)->Vec<String>{
 let raw=norm(&s.text);let nodes=w["originalStructure"]["tokens"].as_array().cloned().unwrap_or_default();let labels=edges.iter().flat_map(|e|e.entities.iter()).filter(|v|!matches!(v.as_str(),"i"|"me"|"you"|"we"|"us")).cloned().collect::<BTreeSet<_>>();
 let mut hits=vec![];for label in labels{let normalized=norm(&label);if normalized.is_empty()||!format!(" {raw} ").contains(&format!(" {normalized} ")){continue;}
  let names=normalized.split_whitespace().collect::<BTreeSet<_>>();if nodes.iter().any(|n|matches!(n["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"))&&names.contains(norm(n["surface"].as_str().unwrap_or("")).as_str())){hits.push(label);}}
 // Longer complete owner labels outrank their substring only when they
 // occupy the same overt phrase. Two distinct namesakes remain ambiguous.
 let clone=hits.clone();hits.retain(|v|!clone.iter().any(|other|other!=v&&norm(other).split_whitespace().count()>norm(v).split_whitespace().count()&&format!(" {} ",norm(other)).contains(&format!(" {} ",norm(v)))));hits
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Comparison{#[serde(default)] role_schema:u32,revision:String,source:String,time:Option<i64>,parse_phase:String,witness:Value,next_fact:usize,edges:Vec<Edge>,names:Vec<String>,search:Option<Search>}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||s.knowledge.bases.is_empty()||s.answers["sourceAnalogyAttempted"]==true{return Ok(false);}
 if !s.text.trim_end().ends_with(['?','？'])&&!s.text.split_whitespace().next().is_some_and(|w|matches!(w.to_lowercase().as_str(),"compare"|"contrast"|"relate"|"analogize"|"comparez"|"vergleiche")){return Ok(false);}
 let Some(w)=operation(s,grant,cancel)?else{return Ok(false);};
 let cursor=Comparison{role_schema:2,revision:s.knowledge.revision.clone(),source:s.source.clone(),time:s.time,parse_phase:s.phase.clone(),witness:w,next_fact:0,edges:vec![],names:vec![],search:None};
 s.phase="source-structural-analogy".into();s.pending=Some(json!(cursor));Ok(true)
}
fn fallback(s:&mut Interaction,cursor:&Comparison){
 s.answers["sourceAnalogyAttempted"]=json!(true);s.phase=cursor.parse_phase.clone();s.pending=None;s.blocker=Value::Null;
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let mut cursor:Comparison=decode(s.pending.as_ref().ok_or("E_CONTINUATION: missing comparison cursor")?,"resumable source comparison")?;
 if cursor.revision!=s.knowledge.revision||cursor.source!=s.source||cursor.time!=s.time||cursor.next_fact>s.knowledge.bases.len(){return Err("E_REVISION: original comparison evidence changed".into());}
 if cursor.role_schema!=2{cursor.role_schema=2;cursor.next_fact=0;cursor.edges.clear();cursor.names.clear();cursor.search=None;}
 let mut budget=grant["work"].as_u64().unwrap_or(10000);let initial=budget;
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let cursor_memory=super::super::serialized_extent(&cursor)?.saturating_mul(8);
 let parent=super::super::serialized_extent(s)?.saturating_mul(8).saturating_sub(cursor_memory);
 let available=memory.saturating_sub(parent);
 let mut resident=cursor_memory;
 let mut blocked=None;
 while cursor.search.is_none()&&cursor.next_fact<s.knowledge.bases.len()&&budget>0&&!cancel.load(Ordering::Acquire){
  let fact=&s.knowledge.bases[cursor.next_fact];let edge=source_edge(s,fact);
  if let Some(edge)=edge{
   let extra=super::super::serialized_extent(&edge)?.saturating_mul(12);
   if resident.saturating_add(extra)>available{blocked=Some(parent.saturating_add(resident).saturating_add(extra));break;}
   resident=resident.saturating_add(extra);cursor.edges.push(edge);
  }
  cursor.next_fact+=1;budget-=1;
 }
 if blocked.is_none()&&cursor.search.is_none()&&cursor.next_fact==s.knowledge.bases.len()&&budget>0&&!cancel.load(Ordering::Acquire){
  let mut names=actual_label_matches(s,&cursor.edges,&cursor.witness);
  if names.is_empty()&&cursor.witness["sourceDeicticReference"]==true{
   names=s.discourse[FOCUS]["entityPair"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|cursor.edges.iter().any(|e|incident(e,v))).map(str::to_owned).collect();
  }
  if names.len()!=2||names[0]==names[1]{experience(s,"language.native-structural-analogy",initial-budget,Some(false),json!({"actualReferenceCandidates":names}));fallback(s,&cursor);return Ok(());}
  cursor.names=names;cursor.search=Some(Search::new(&cursor.edges,&cursor.names[0],&cursor.names[1],None));budget-=1;
 }
 if blocked.is_none()&&budget>0{
  let graph_memory=super::super::serialized_extent(&cursor.edges)?.saturating_mul(8).saturating_add(super::super::serialized_extent(&cursor.witness)?.saturating_mul(8)).saturating_add(4096);
  if let Some(search)=cursor.search.as_mut(){
   blocked=search.advance(&cursor.edges,&mut budget,available.saturating_sub(graph_memory),cancel)?.map(|n|parent.saturating_add(graph_memory).saturating_add(n));
  }
 }
 let complete=cursor.search.as_ref().is_some_and(Search::complete);
 if !complete{
  experience(s,"language.native-structural-analogy",initial-budget,None,Value::Null);
  s.answers["structuralAnalogyProgress"]=json!({"sourceObservationsScanned":cursor.next_fact,"actualSourceObservationCount":s.knowledge.bases.len(),"candidateFrontier":cursor.search.as_ref().map(|v|v.frontier.len()),"bestStructuralScore":cursor.search.as_ref().map(|v|v.best_score),"searchComplete":false,"renewableResourceBudget":true});
  s.pending=Some(json!(cursor));s.blocker=if let Some(n)=blocked{json!({"kind":"memory","minimumMemoryBytes":n})}else if cancel.load(Ordering::Acquire){json!({"kind":"interrupted"})}else{Value::Null};return Ok(());
 }
 let maps=cursor.search.as_ref().unwrap().best.clone();
 if maps.is_empty(){experience(s,"language.native-structural-analogy",initial-budget,Some(false),Value::Null);fallback(s,&cursor);return Ok(());}
 let used=initial-budget;finish(s,cursor,maps,used)
}
fn finish(s:&mut Interaction,cursor:Comparison,maps:Vec<Mapping>,used:u64)->Result<(),String>{
 let Comparison{witness:w,edges,names,..}=cursor;let a=&names[0];let b=&names[1];
 let mut results=vec![];for m in maps{let ar=graph_roots(&edges,&m,true);let br=graph_roots(&edges,&m,false);if ar.is_empty()||br.is_empty()||!ar.is_disjoint(&br){continue;}results.push((m,ar,br));}
 if results.is_empty(){return Err("E_STATE: no independently sourced structural correspondence".into());}
 let language=w["sourceLanguage"].as_str().unwrap_or("en").to_owned();s.language=language.clone();
 let mut text=match language.as_str(){"fr"=>format!("Voici les correspondances structurelles établies dans les descriptions de {a} et {b} :"),"de"=>format!("Hier sind die strukturellen Entsprechungen in den vorhandenen Beschreibungen von {a} und {b}:"),"ja"=>format!("{a} と {b} の記録から確認できる構造的な対応："),_=>format!("Here are the structural correspondences in the recorded descriptions of {a} and {b}:")};
 let mut reports=vec![];let mut roots=BTreeSet::new();
 for (_,ar,br) in &results{roots.extend(ar.iter().cloned());roots.extend(br.iter().cloned());}
 for (i,(m,ar,br)) in results.iter().take(3).enumerate(){
  roots.extend(ar.iter().cloned());roots.extend(br.iter().cloned());
  let map=receipt(&edges,m);let mapped=m.matched.iter().take(8).map(|(x,y)|{let left=&edges[*x];let right=&edges[*y];format!("{}({}) ↔ {}({})",left.predicate,left.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", "),right.predicate,right.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", "))}).collect::<Vec<_>>();
  if i>0{text.push_str("\nAlternative correspondence:");}text.push_str("\n");text.push_str(&mapped.join("\n"));
  let matched_source=m.matched.iter().map(|(i,_)|*i).collect::<BTreeSet<_>>();let matched_target=m.matched.iter().map(|(_,i)|*i).collect::<BTreeSet<_>>();
  let source_unmatched=component(&edges,a,None).into_iter().filter(|i|!matched_source.contains(i)).map(|i|{roots.extend(edges[i].sources.iter().cloned());edge_receipt(&edges[i])}).collect::<Vec<_>>();
  let target_unmatched=component(&edges,b,None).into_iter().filter(|i|!matched_target.contains(i)).map(|i|{roots.extend(edges[i].sources.iter().cloned());edge_receipt(&edges[i])}).collect::<Vec<_>>();
  reports.push(json!({"structuralAnalogy":map,"actualSourceRoots":ar,"actualComparisonRoots":br,"unmatchedObservedSourceRelations":source_unmatched,"unmatchedObservedTargetRelations":target_unmatched,"unmatchedDoesNotMeanFalse":true}));
 }
 text.push_str(match language.as_str(){"fr"=>"\nCes correspondances sont structurelles ; elles ne prouvent pas que les relations ont le même sens ni qu'un résultat se transférera.","de"=>"\nDie Entsprechungen sind strukturell. Sie beweisen weder gleiche Bedeutung noch eine Übertragbarkeit der Ergebnisse.","ja"=>"\n構造上の対応であり、同一の意味や結果の転移を証明するものではありません。",_=>"\nThese are structural correspondences, not proof that the relations have the same meaning or that outcomes will transfer."});
 if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FOCUS]=json!({"source":s.source,"entityPair":names,"sourceRoots":roots,"actualStructureRevalidated":true});
 s.meaning=json!({"act":"source-structural-analogy","originalSource":s.source,"sourceObligationContract":w["sourceObligationContract"],"selectedAnalogyEntities":names,"sourceRoots":roots});
 s.answers=json!({"status":"source-structural-analogies-found","originalAnalogyWitness":w,"candidateMappings":reports,"allOptimalMappings":results.iter().map(|(m,_,_)|m).collect::<Vec<_>>(),"sharedSourceRelationEvidence":results.iter().flat_map(|(m,_,_)|m.matched.iter().flat_map(|(a,b)|[*a,*b])).collect::<BTreeSet<_>>().into_iter().map(|i|json!({"index":i,"edge":edge_receipt(&edges[i])})).collect::<Vec<_>>(),"exactConnectedSearchComplete":true,"competingInterpretationsRetained":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":text}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;experience(s,"language.native-structural-analogy",used.max(1),Some(true),Value::Null);Ok(())
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut r=s.discourse[FOCUS]["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if let Some(id)=s.discourse[FOCUS]["source"].as_str().filter(|v|registered_utterance(v)){r.insert(id.into());}r}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{if roots(s).is_disjoint(removed){s.discourse[FOCUS].clone()}else{Value::Null}}
