//! A lifted causal agenda for the shared native executive. Its graph is
//! derived entirely from admitted transition schemas and the actual objective;
//! it does not select application families, fabricate observations or grant
//! effects. Exact transition replay remains authoritative. The relaxed
//! hypergraph is an accelerator, never an exclusion criterion.
use super::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
type Relation=(String,usize,bool);

const MAX_RELATIONS:usize=4096;
const MAX_PRODUCTIONS:usize=8192;
const MAX_PATTERN_COMPARISONS:usize=8192;
const MAX_RELAXED_CACHE:usize=64;
const FAIR_INTERVAL:u64=8;

fn signature(a:&Atom)->Relation{(a.predicate.clone(),a.arguments.len(),a.negative)}
#[derive(Clone,Debug)]
struct Production{pre:Vec<usize>,effects:Vec<usize>}
#[derive(Clone,Debug)]
struct Support{operator:usize,requirements:Vec<Atom>}
#[derive(Clone,Debug)]
struct Objective{atom:Atom,relation:Option<usize>,supports:Vec<Support>,producer_count:usize,support_scan_bounded:bool}
#[derive(Clone,Copy,Debug,Eq,PartialEq,Ord,PartialOrd,Serialize,Deserialize)]
pub(super) struct Priority{remaining_milestones:usize,unreachable_relations:u32,estimated_work:u32,unsatisfied_grounded:u32,depth:usize,node:usize}
#[derive(Clone,Debug)]
pub(super) struct Agenda{
 relations:BTreeMap<Relation,usize>,productions:Vec<Production>,consumers:Vec<Vec<usize>>,
 goals:Vec<Objective>,milestones:Vec<Vec<Objective>>,source_producers:BTreeMap<Relation,Vec<usize>>,heap:BinaryHeap<Reverse<Priority>>,
 // Cache only relation-level relaxation; distinct ground facts are still
 // compared against the exact goal and its grounded predecessor alternatives.
 relaxation_cache:BTreeMap<Vec<usize>,Vec<u32>>,
 evaluations:u64,cache_hits:u64,source_lift_limit:bool,guided_pops:u64,fair_pops:u64,
}
impl Agenda{
 pub(super) fn compile(operators:&[Operator],relevant:&BTreeSet<usize>,goals:&[Atom],milestones:&[Vec<Atom>])->Result<Self,String>{
  let mut signatures=BTreeSet::new();
  for &i in relevant{let op=&operators[i];signatures.extend(op.preconditions.iter().chain(&op.add).map(signature));}
  signatures.extend(goals.iter().chain(milestones.iter().flatten()).map(signature));
  let capped=signatures.len()>MAX_RELATIONS||relevant.len()>MAX_PRODUCTIONS;
  // A bounded agenda is a computational convenience. No transition or
  // state is dropped when structural relaxation exceeds its resource cap.
  let relations=if capped{BTreeMap::new()}else{signatures.into_iter().enumerate().map(|(i,r)|(r,i)).collect::<BTreeMap<_,_>>()};
  let mut productions=vec![];let mut consumers=vec![vec![];relations.len()];
  if !capped{for &i in relevant{let op=&operators[i];let pre=op.preconditions.iter().map(|a|relations[&signature(a)]).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();let effects=op.add.iter().map(|a|relations[&signature(a)]).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
    if effects.is_empty(){continue;}let k=productions.len();for &p in &pre{consumers[p].push(k);}productions.push(Production{pre,effects});}}
  let mut producer_index=BTreeMap::<Relation,Vec<usize>>::new();for &i in relevant{for effect in &operators[i].add{let rows=producer_index.entry(signature(effect)).or_default();if rows.last()!=Some(&i){rows.push(i);}}}
  let mut pattern_bytes=0usize;let mut pattern_count=0usize;let mut compile_objective=|atom:&Atom|->Result<Objective,String>{
    let mut supports=vec![];let candidates=producer_index.get(&signature(atom));let producer_count=candidates.map(Vec::len).unwrap_or(0);let mut bounded=producer_count>128;
    for &i in candidates.into_iter().flatten().take(128){let op=&operators[i];for effect in &op.add{let mut b=Bindings::new();if !unify_atom(effect,atom,&mut b)?{continue;}let req=op.preconditions.iter().map(|a|substitute_atom(a,&b)).collect::<Result<Vec<_>,_>>()?;
      if !supports.iter().any(|s:&Support|s.operator==i&&s.requirements==req){
       let bytes=serde_json::to_vec(&req).map_err(|e|e.to_string())?.len();
       if pattern_bytes.saturating_add(bytes)>2<<20||pattern_count.saturating_add(req.len())>4096{bounded=true;break;}
       pattern_bytes+=bytes;pattern_count+=req.len();supports.push(Support{operator:i,requirements:req});
      }
      if supports.len()>=64{bounded=true;break;}}
     if supports.len()>=64||pattern_bytes>=2<<20||pattern_count>=4096{bounded=true;break;}}
    Ok(Objective{atom:atom.clone(),relation:relations.get(&signature(atom)).copied(),supports,producer_count,support_scan_bounded:bounded})
  };
  Ok(Self{goals:goals.iter().map(&mut compile_objective).collect::<Result<_,_>>()?,milestones:milestones.iter().map(|g|g.iter().map(&mut compile_objective).collect()).collect::<Result<_,_>>()?,
   relations,productions,consumers,source_producers:producer_index,heap:BinaryHeap::new(),relaxation_cache:BTreeMap::new(),evaluations:0,cache_hits:0,source_lift_limit:capped,guided_pops:0,fair_pops:0})
 }
 /// Dijkstra-style propagation over AND precondition / OR producer
 /// hyperedges; distances are relaxed action-layer estimates, not actual
 /// planning proofs. Deletes, binding equality and constraints are deferred
 /// to the exact state matcher and transition interpreter.
 fn relaxation(&mut self,world:&[Atom])->Vec<u32>{
  let key=world.iter().filter_map(|a|self.relations.get(&signature(a)).copied()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
  if let Some(v)=self.relaxation_cache.get(&key){self.cache_hits+=1;return v.clone();}
  self.evaluations+=1;let mut distance=vec![u32::MAX;self.relations.len()];let mut queue=BinaryHeap::<Reverse<(u32,usize)>>::new();
  let put=|relation:usize,cost:u32,dist:&mut Vec<u32>,q:&mut BinaryHeap<Reverse<(u32,usize)>>|{if cost<dist[relation]{dist[relation]=cost;q.push(Reverse((cost,relation)));}};
  for &i in &key{put(i,0,&mut distance,&mut queue);}
  let mut remaining=self.productions.iter().map(|p|p.pre.len()).collect::<Vec<_>>();let mut max_dep=vec![0u32;remaining.len()];let mut settled=vec![false;distance.len()];
  for (i,p) in self.productions.iter().enumerate(){if remaining[i]==0{for &e in &p.effects{put(e,1,&mut distance,&mut queue);}}}
  while let Some(Reverse((d,r)))=queue.pop(){if settled[r]||distance[r]!=d{continue;}settled[r]=true;for &op in &self.consumers[r]{
    if remaining[op]==0{continue;}remaining[op]-=1;max_dep[op]=max_dep[op].max(d);
    if remaining[op]==0{for &effect in &self.productions[op].effects{put(effect,max_dep[op].saturating_add(1),&mut distance,&mut queue);}}}}
  if self.relaxation_cache.len()>=MAX_RELAXED_CACHE{self.relaxation_cache.clear();}
  self.relaxation_cache.insert(key,distance.clone());distance
 }
 fn rank(&mut self,n:&Node,index:usize)->Priority{
  let remaining=self.milestones.len().saturating_sub(n.milestone);
  let distances=if self.source_lift_limit{vec![]}else{self.relaxation(&n.facts)};
  let facts=&n.facts;let mut by_signature=BTreeMap::<Relation,Vec<&Atom>>::new();
  let grounded=facts.iter().map(Atom::key).collect::<BTreeSet<_>>();
  for f in facts{by_signature.entry(signature(f)).or_default().push(f);}
  let mut comparisons=0usize;let mut unreachable=0u32;let mut work=0u32;let mut unsat=0u32;
  // An incomplete next milestone takes precedence, but final objectives
  // remain relevant to its relaxed agenda. It cannot certify progress.
  let active=self.milestones.get(n.milestone).into_iter().flatten().chain(&self.goals);
  for target in active{
   if grounded.contains(&target.atom.key())&&!grounded.contains(&target.atom.opposite().key()){continue;}
   unsat+=1;
   let d=target.relation.and_then(|r|distances.get(r).copied());
   if d==Some(u32::MAX){unreachable=unreachable.saturating_add(1);}
   let mut local=u32::MAX;
   for alternative in &target.supports{
    if comparisons>=MAX_PATTERN_COMPARISONS{break;}
    let mut deficit=0u32;
    for req in &alternative.requirements{
     if comparisons>=MAX_PATTERN_COMPARISONS{deficit=deficit.saturating_add(1);break;}comparisons+=1;
     if req.arguments.iter().all(|v|variables(v).is_empty()){if !grounded.contains(&req.key())||grounded.contains(&req.opposite().key()){deficit+=1;}continue;}
     let mut matched=false;
     for fact in by_signature.get(&signature(req)).into_iter().flatten(){if comparisons>=MAX_PATTERN_COMPARISONS{break;}comparisons+=1;let mut bindings=Bindings::new();if !grounded.contains(&fact.opposite().key())&&unify_atom(req,fact,&mut bindings).unwrap_or(false){matched=true;break;}}
     if !matched{deficit+=1;}
    }
    local=local.min(1+deficit);
   }
   let exact_support=if local==u32::MAX{3}else{local.min(128)};
   work=work.saturating_add(d.filter(|v|*v!=u32::MAX).unwrap_or(4).max(1)).saturating_add(exact_support);
  }
  Priority{remaining_milestones:remaining,unreachable_relations:unreachable,estimated_work:work,unsatisfied_grounded:unsat,depth:n.depth,node:index}
 }
 pub(super) fn push(&mut self,node:&Node,index:usize)->Priority{let rank=self.rank(node,index);self.heap.push(Reverse(rank));rank}
 // Only queue order is saved across grants, never an assertion of world
 // truth. Invalid accelerator entries are recomputed. Fair exploration,
 // exact states, and final replay do not depend on these numeric estimates.
 pub(super) fn rebuild(&mut self,nodes:&[Node],frontier:&BTreeSet<usize>,scores:&mut BTreeMap<usize,Priority>){self.heap.clear();scores.retain(|i,p|frontier.contains(i)&&nodes.get(*i).is_some_and(|n|p.node==*i&&p.depth==n.depth&&p.remaining_milestones==self.milestones.len().saturating_sub(n.milestone)));for &i in frontier{if let Some(&p)=scores.get(&i){self.heap.push(Reverse(p));}else if let Some(n)=nodes.get(i){let p=self.push(n,i);scores.insert(i,p);}}}
 pub(super) fn select(&mut self,nodes:&[Node],frontier:&mut BTreeSet<usize>,scores:&mut BTreeMap<usize,Priority>,turn:u64)->Option<usize>{
  if frontier.is_empty(){return None;}
  // Exact fair exploration guarantees that a misleading abstraction does
  // not indefinitely suppress a reachable state. The guided queue never
  // authorizes any transition and never drops an unexplored state.
  if turn%FAIR_INTERVAL==0{let next=*frontier.first()?;frontier.remove(&next);scores.remove(&next);self.fair_pops+=1;return Some(next);}
  if self.heap.len()>frontier.len().saturating_mul(2).saturating_add(128){self.rebuild(nodes,frontier,scores);}
  while let Some(Reverse(p))=self.heap.pop(){if frontier.remove(&p.node){scores.remove(&p.node);self.guided_pops+=1;return Some(p.node);}}
  self.rebuild(nodes,frontier,scores);while let Some(Reverse(p))=self.heap.pop(){if frontier.remove(&p.node){scores.remove(&p.node);self.guided_pops+=1;return Some(p.node);}}None
 }
 pub(super) fn reserve(&self)->u64{
  let patterns=self.goals.iter().chain(self.milestones.iter().flatten()).map(|g|g.supports.iter().map(|s|s.requirements.len() as u64).sum::<u64>()).sum::<u64>();
  let links=self.productions.iter().map(|p|(p.pre.len()+p.effects.len())as u64).sum::<u64>();
  let relations=self.relations.len()as u64;let producers=self.source_producers.iter().map(|(r,v)|(r.0.len()+v.len()*8+128)as u64).sum::<u64>();let cache=self.relaxation_cache.iter().map(|(k,v)|(k.len()*8+v.len()*4+128)as u64).sum::<u64>();
  patterns.saturating_mul(384).saturating_add(links.saturating_mul(32)).saturating_add(relations.saturating_mul(192)).saturating_add(cache).saturating_add(producers).saturating_add(self.heap.len()as u64*96)
 }
 pub(super) fn progress(&self)->Value{json!({"actualRelaxedHypergraphRelations":self.relations.len(),"actualSchemaProductions":self.productions.len(),"relaxationEvaluations":self.evaluations,"relaxationCacheHits":self.cache_hits,"guidedFrontierSelections":self.guided_pops,"fairFrontierSelections":self.fair_pops,"relaxationResourceCapped":self.source_lift_limit,"exactTransitionVerificationRequired":true,"heuristicPrunedStates":false,"shortestPlanGuaranteed":false})}
 /// Explain concrete missing competence from surviving states and original
 /// producers. An unresolved prerequisite is not interpreted as a negative
 /// world observation. This structure is suitable for subsequent knowledge
 /// acquisition/engineering rather than repeating the entire search.
 pub(super) fn gaps(&self,node:&Node,operators:&[Operator])->Value{
  let actual=node.facts.iter().map(Atom::key).collect::<BTreeSet<_>>();let mut rows=vec![];
  for target in self.milestones.get(node.milestone).into_iter().flatten().chain(&self.goals){
   if actual.contains(&target.atom.key())&&!actual.contains(&target.atom.opposite().key()){continue;}
   let mut alternatives=vec![];for s in target.supports.iter().take(12){let op=&operators[s.operator];let mut required=vec![];
    for a in &s.requirements{let grounded=a.arguments.iter().all(|v|variables(v).is_empty());let state=if !grounded{"binding-unresolved"}else if actual.contains(&a.key())&&!actual.contains(&a.opposite().key()){"observed-in-hypothetical-search-state"}else if actual.contains(&a.opposite().key()){"opposite-present"}else{"not-established"};if state!="observed-in-hypothetical-search-state"{let producers=self.source_producers.get(&signature(a)).into_iter().flatten().take(16).map(|&i|json!({"operator":operators[i].id,"sources":operators[i].sources})).collect::<Vec<_>>();required.push(json!({"atom":a,"state":state,"possibleUpstreamProducerSchemas":producers,"missingAnyAcquiredProducerForRelation":producers.is_empty(),"groundedApplicabilityNotEstablished":true}));}}
    alternatives.push(json!({"operator":op.id,"originalSources":op.sources,"remainingPrerequisites":required,"operatorIndependentlyQualified":op.independently_qualified,"authorityGranted":false}));}
   rows.push(json!({"unfulfilledObjective":target.atom,"candidateProducers":alternatives,"missingAcquiredProducer":target.supports.is_empty()&&!target.support_scan_bounded,"possibleRelationProducerCount":target.producer_count,"producerSupportScanBounded":target.support_scan_bounded,"negativeWorldClaim":false,"sourceBounded":true}));
  }
  json!({"remainingMilestones":self.milestones.len().saturating_sub(node.milestone),"actualUnfulfilledObjectiveGaps":rows,"stateIsHypotheticalSearchState":true,"additionalCompetenceOrObservationRequired":!rows.is_empty(),"authorityGranted":false})
 }
}
