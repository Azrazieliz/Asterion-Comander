//! Learn an executable variable-length relational path language from actual
//! independent source graphs. A recurrent motif is discovered from original
//! positive path witnesses, not a predicate vocabulary. Explicit contrary
//! labels challenge it. Independent held evidence must exercise a genuinely
//! unseen repeat extent before a recurrent rule can enter common cognition.
use super::*;
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct HeadPorts{from:usize,to:usize}
impl HeadPorts{fn legacy()->Self{Self{from:0,to:1}}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
enum PortRole{From,To,Invariant(usize),Local(usize)}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct EdgePorts{from:usize,to:usize,roles:Vec<PortRole>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Edge{signature:Signature,negative:bool,reverse:bool,#[serde(default,skip_serializing_if="Option::is_none")] ports:Option<EdgePorts>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
pub(super) struct Recurrence{prefix:Vec<Edge>,cycle:Vec<Edge>,suffix:Vec<Edge>,#[serde(default,skip_serializing_if="Vec::is_empty")] guards:Vec<TransitionGuard>,#[serde(default,skip_serializing_if="Option::is_none")] head_ports:Option<HeadPorts>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct TransitionGuard{at:usize,pattern:Pattern,#[serde(default,skip_serializing_if="BTreeMap::is_empty")] invariant_slots:BTreeMap<usize,usize>}
impl Edge{
 fn from(&self)->usize{self.ports.as_ref().map_or(usize::from(self.reverse),|p|p.from)}
 fn to(&self)->usize{self.ports.as_ref().map_or(1-usize::from(self.reverse),|p|p.to)}
 fn role(&self,i:usize)->Option<PortRole>{if let Some(p)=&self.ports{p.roles.get(i).cloned()}else if i==self.from(){Some(PortRole::From)}else if i==self.to(){Some(PortRole::To)}else{None}}
 fn accepts(&self,g:&Ground)->bool{g.signature==self.signature&&g.negative==self.negative&&g.terms.len()==self.signature.roles.len()&&self.from()<g.terms.len()&&self.to()<g.terms.len()&&self.from()!=self.to()}
 fn valid(&self,head:&Pattern,ports:HeadPorts)->bool{
  let roles=&self.signature.roles;if roles.len()<2||self.from()>=roles.len()||self.to()>=roles.len()||self.from()==self.to()||self.signature==head.signature{return false;}
  if let Some(p)=&self.ports{if self.reverse||p.roles.len()!=roles.len()||p.roles[self.from()]!=PortRole::From||p.roles[self.to()]!=PortRole::To{return false;}}else if roles.len()!=2{return false;}
  let mut locals=BTreeMap::new();for(i,kind)in roles.iter().enumerate(){match self.role(i){
   Some(PortRole::From)if kind==&roles[self.from()]=>{},Some(PortRole::To)if kind==&roles[self.to()]=>{},
   Some(PortRole::Invariant(slot))if slot!=ports.from&&slot!=ports.to&&head.signature.roles.get(slot)==Some(kind)=>{},
   Some(PortRole::Local(slot))if locals.insert(slot,kind).is_none_or(|old|old==kind)=>{},_=>return false,
  }}true
 }
 fn bindings(&self,g:&Ground,prior:&BTreeMap<usize,String>)->Option<BTreeMap<usize,String>>{
  if !self.accepts(g){return None;}let mut current=prior.clone();let mut locals=BTreeMap::new();let from=&g.terms[self.from()];let to=&g.terms[self.to()];
  for(i,term)in g.terms.iter().enumerate(){match self.role(i)?{PortRole::From if term==from=>{},PortRole::To if term==to=>{},PortRole::Invariant(slot)=>{if current.insert(slot,term.clone()).is_some_and(|old|old!=*term){return None;}},PortRole::Local(slot)=>{if locals.insert(slot,term).is_some_and(|old|old!=term){return None;}},_=>return None}}
  Some(current)
 }
 fn invariant_roles(&self)->impl Iterator<Item=usize>+'_ {(0..self.signature.roles.len()).filter_map(|i|match self.role(i){Some(PortRole::Invariant(n))=>Some(n),_=>None})}
}
impl Recurrence{
 fn width(&self)->usize{self.prefix.len()+self.cycle.len()+self.suffix.len()}
 fn boundary(&self)->usize{self.prefix.len()+self.cycle.len()}
 fn edges(&self)->impl Iterator<Item=&Edge>{self.prefix.iter().chain(&self.cycle).chain(&self.suffix)}
 fn transitions(&self,at:usize)->Vec<(&Edge,usize,usize,bool)>{
  let mut out=Vec::new();if let Some(edge)=self.edges().nth(at){out.push((edge,at,at+1,at==self.prefix.len()));}
  if at==self.boundary(){if let Some(edge)=self.cycle.first(){out.push((edge,self.prefix.len(),self.prefix.len()+1,true));}}out
 }
 fn guards_at(&self,position:usize)->impl Iterator<Item=&TransitionGuard>{self.guards.iter().filter(move|g|g.at==position)}
 fn without_guards(&self)->Self{let mut result=self.clone();result.guards.clear();result}
 /// Isolated held ablation only. Preserve local argument equality and all
 /// other transition machinery while removing shared original contextual
 /// identity between steps. This candidate is never retained as a rule.
 fn without_context(&self)->Self{let mut result=self.clone();for edge in result.prefix.iter_mut().chain(&mut result.cycle).chain(&mut result.suffix){if let Some(ports)=&mut edge.ports{let mut next=ports.roles.iter().filter_map(|r|if let PortRole::Local(i)=r{Some(*i+1)}else{None}).max().unwrap_or(0);let mut names=BTreeMap::new();for role in &mut ports.roles{if let PortRole::Invariant(slot)=role{let local=*names.entry(*slot).or_insert_with(||{let n=next;next+=1;n});*role=PortRole::Local(local);}}}}for guard in &mut result.guards{guard.invariant_slots.clear();}result}

 fn ports(&self)->HeadPorts{self.head_ports.unwrap_or_else(HeadPorts::legacy)}
 fn context(&self,terms:&[String])->BTreeMap<usize,String>{let ports=self.ports();terms.iter().enumerate().filter(|(i,_)|*i!=ports.from&&*i!=ports.to).map(|(i,v)|(i,v.clone())).collect()}
 fn context_pin(&self,terms:&[String])->Result<String,String>{let ports=self.ports();key("control.meaning.source-recurrence-original-context-binding",&json!([ports,self.context(terms),terms.get(ports.from),terms.get(ports.to)]))}

 fn required_context(&self)->BTreeSet<usize>{self.edges().flat_map(Edge::invariant_roles).collect()}
 fn guard_valid(&self,g:&TransitionGuard,head:&Pattern)->bool{
  let Some(edge)=self.edges().nth(g.at)else{return false;};let ports=self.ports();if !edge.valid(head,ports){return false;}let p=&g.pattern;if p.signature==head.signature||p.signature.roles.len()!=p.slots.len()||!p.slots.iter().any(|s|*s<=1){return false;}
  // A guard may bind an exact invariant only after the actual source
  // transition (or a previous mandatory transition) has introduced it.
  let admitted=self.edges().take(g.at+1).flat_map(Edge::invariant_roles).collect::<BTreeSet<_>>();
  if g.invariant_slots.iter().any(|(local,slot)|*local<=1||!p.slots.contains(local)||!admitted.contains(slot)||*slot==ports.from||*slot==ports.to){return false;}
  let mut kinds=BTreeMap::new();for(slot,kind)in p.slots.iter().zip(&p.signature.roles){if (*slot==0&&*kind!=edge.signature.roles[edge.from()])||(*slot==1&&*kind!=edge.signature.roles[edge.to()])||g.invariant_slots.get(slot).is_some_and(|i|head.signature.roles.get(*i)!=Some(kind))||kinds.insert(*slot,kind).is_some_and(|old|old!=kind){return false;}}true
 }
 fn body(&self,head:Pattern)->Option<RuleBody>{
  let arity=head.signature.roles.len();let ports=self.ports();
  if self.cycle.is_empty()||arity<2||ports.from>=arity||ports.to>=arity||ports.from==ports.to||self.head_ports.is_none()&&arity!=2||head.slots!=(0..arity).collect::<Vec<_>>()||self.guards.windows(2).any(|p|p[0]>=p[1])||self.guards.iter().any(|g|!self.guard_valid(g,&head)){return None;}
  let required=(0..arity).filter(|i|*i!=ports.from&&*i!=ports.to).collect::<BTreeSet<_>>();if self.required_context()!=required{return None;}
  let mut role=head.signature.roles[ports.from].as_str();let mut body=Vec::new();let mut guard_patterns=Vec::new();let mut from=ports.from;let mut next_aux=arity+self.width()-1;
  for(i,e)in self.edges().enumerate(){if !e.valid(&head,ports)||e.signature.roles[e.from()]!=role{return None;}
   let to=if i+1==self.width(){ports.to}else{arity+i};let mut locals=BTreeMap::new();let slots=(0..e.signature.roles.len()).map(|i|Some(match e.role(i)?{PortRole::From=>from,PortRole::To=>to,PortRole::Invariant(slot)=>slot,PortRole::Local(slot)=>*locals.entry(slot).or_insert_with(||{let n=next_aux;next_aux+=1;n})})).collect::<Option<Vec<_>>>()?;
   body.push(Pattern{signature:e.signature.clone(),slots,negative:e.negative});
   for g in self.guards_at(i){let mut variables=BTreeMap::from([(0usize,from),(1usize,to)]);variables.extend(g.invariant_slots.iter().map(|(a,b)|(*a,*b)));let p=&g.pattern;let slots=p.slots.iter().map(|slot|*variables.entry(*slot).or_insert_with(||{let n=next_aux;next_aux+=1;n})).collect();guard_patterns.push(Pattern{signature:p.signature.clone(),slots,negative:p.negative});}
   from=to;role=e.signature.roles[e.to()].as_str();
  }
  if role!=head.signature.roles[ports.to]||self.cycle.first()?.signature.roles[self.cycle.first()?.from()]!=self.cycle.last()?.signature.roles[self.cycle.last()?.to()]{return None;}
  body.extend(guard_patterns);Some(RuleBody{head,body,alternatives:vec![],recurrence:Some(self.clone()),aggregate:None})
 }
}
pub(super) fn structural(body:&RuleBody)->bool{body.recurrence.as_ref().is_none_or(|r|r.body(body.head.clone()).as_ref()==Some(body))}
#[derive(Clone,Debug,Serialize,Deserialize)]struct WalkNode{term:String,path:Vec<Edge>,next:usize,#[serde(default)] to_at:usize}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Shortest{queue:VecDeque<WalkNode>,seen:BTreeSet<String>}
fn original_edge(g:&Ground,from:usize,to:usize,head:&[String],ports:HeadPorts)->Option<Edge>{
 let a=g.terms.get(from)?;let b=g.terms.get(to)?;if a==b||g.terms.len()!=g.signature.roles.len(){return None;}
 let context=head.iter().enumerate().filter(|(i,_)|*i!=ports.from&&*i!=ports.to).map(|(i,t)|(t.as_str(),i)).collect::<BTreeMap<_,_>>();
 // Moving entities are conceptually distinct from the fixed contextual
 // roles of this source occurrence. Repeated identities inside a premise
 // are exact constraints, not new independent variables.
 if context.contains_key(a.as_str())||context.contains_key(b.as_str()){return None;}
 if g.terms.len()==2{return Some(Edge{signature:g.signature.clone(),negative:g.negative,reverse:from==1,ports:None});}
 let mut locals=BTreeMap::new();let roles=g.terms.iter().map(|term|if term==a{PortRole::From}else if term==b{PortRole::To}else if let Some(slot)=context.get(term.as_str()){PortRole::Invariant(*slot)}else{let next=locals.len();PortRole::Local(*locals.entry(term.as_str()).or_insert(next))}).collect();
 Some(Edge{signature:g.signature.clone(),negative:g.negative,reverse:false,ports:Some(EdgePorts{from,to,roles})})
}
fn input_neighbors(row:&Outcome<'_>,ports:HeadPorts)->BTreeMap<String,Vec<(String,Edge)>>{
 let mut out=BTreeMap::<String,Vec<(String,Edge)>>::new();for ((signature,_),facts)in &row.index{if signature.roles.len()<2{continue;}for g in facts.iter().filter(|g|g.terms.len()==signature.roles.len()){
  for from in 0..g.terms.len(){for to in 0..g.terms.len(){if from==to{continue;}if let Some(edge)=original_edge(g,from,to,&row.fact.terms,ports){out.entry(g.terms[from].clone()).or_default().push((g.terms[to].clone(),edge));}}}
 }}
 for rows in out.values_mut(){rows.sort();rows.dedup();}out
}
fn shortest(row:&Outcome<'_>,ports:HeadPorts,state:&mut Shortest,budget:&mut Budget<'_>)->Result<Option<Option<Vec<Edge>>>,String>{
 let charge=row.index.iter().map(|((signature,_),rows)|(rows.len()as u64).saturating_mul(signature.roles.len()as u64)).fold(0u64,u64::saturating_add);
 if !budget.charge(charge.div_ceil(8).max(1))?{return Ok(None);}
 // Preserve the established pure-binary ordering. N-ary source roles use
 // one compact incidence index. Every possible destination port is
 // projected lazily, without reserving the quadratic role-pair graph.
 let legacy= row.index.keys().all(|(signature,_)|signature.roles.len()<=2);
 let graph=if legacy{input_neighbors(row,ports)}else{BTreeMap::new()};
 let mut incidence=BTreeMap::<&str,Vec<(&Ground,usize)>>::new();
 if !legacy{for facts in row.index.values(){for g in facts.iter().filter(|g|g.terms.len()>=2&&g.terms.len()==g.signature.roles.len()){for(i,t)in g.terms.iter().enumerate(){incidence.entry(t.as_str()).or_default().push((g,i));}}}}
 while let Some(mut item)=state.queue.pop_front(){
  if !budget.charge(1)?{state.queue.push_front(item);return Ok(None);}
  if item.term==row.fact.terms[ports.to]&&!item.path.is_empty(){return Ok(Some(Some(item.path)));}
  let next=if legacy{
   let Some((to,edge))=graph.get(&item.term).and_then(|v|v.get(item.next))else{continue;};item.next+=1;Some((to.clone(),edge.clone()))
  }else{
   let Some((fact,from))=incidence.get(item.term.as_str()).and_then(|v|v.get(item.next)).copied()else{continue;};
   if item.to_at>=fact.terms.len(){item.next+=1;item.to_at=0;state.queue.push_front(item);continue;}
   let to=item.to_at;item.to_at+=1;if from==to{state.queue.push_front(item);continue;}
   original_edge(fact,from,to,&row.fact.terms,ports).map(|edge|(fact.terms[to].clone(),edge))
  };
  if let Some((to,edge))=next{let mut path=item.path.clone();path.push(edge);state.queue.push_front(item);if state.seen.insert(to.clone()){state.queue.push_back(WalkNode{term:to,path,next:0,to_at:0});}}else{state.queue.push_front(item);}
 }Ok(Some(None))
}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Traversal{position:usize,from:String,to:String}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Parent{term:String,at:usize,previous_at:usize,edge:Traversal}
#[derive(Clone,Debug,Serialize,Deserialize)]struct MatchNode{term:String,at:usize,repeats:usize,transition:usize,fact_at:usize,#[serde(default)] guard_at:usize,#[serde(default)] guard_fact:usize}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Matcher{queue:VecDeque<MatchNode>,seen:BTreeSet<(String,usize)>,#[serde(default)] parents:Vec<Parent>}
struct Matched{repeats:usize,path:Vec<Traversal>}
fn start_match(start:&str)->Matcher{Matcher{queue:VecDeque::from([MatchNode{term:start.into(),at:0,repeats:0,transition:0,fact_at:0,guard_at:0,guard_fact:0}]),seen:BTreeSet::from([(start.into(),0)]),parents:vec![]}}
fn anchored(guard:&TransitionGuard,from:&str,to:&str,context:&BTreeMap<usize,String>)->Option<BTreeMap<usize,String>>{let mut result=BTreeMap::from([(0,from.to_owned()),(1,to.to_owned())]);for(local,head)in &guard.invariant_slots{result.insert(*local,context.get(head)?.clone());}Some(result)}
fn next_fact(n:&mut MatchNode){n.fact_at+=1;n.guard_at=0;n.guard_fact=0;}
/// Product graph reachability is finite in actual source term identity and
/// automaton state. Repetition never imposes a developer-chosen path depth.
/// Each transition tests its actual signed original relational guard terms.
fn resume_match(pattern:&Recurrence,index:&BTreeMap<(Signature,bool),Vec<Ground>>,target:&str,context:&BTreeMap<usize,String>,state:&mut Matcher,record_path:bool,budget:&mut Budget<'_>)->Result<Option<Option<Matched>>,String>{
 while let Some(mut n)=state.queue.pop_front(){if !budget.charge(1)?{state.queue.push_front(n);return Ok(None);}
  if n.at==pattern.width()&&n.term==target{
   let mut path=vec![];if record_path{if !budget.charge((state.parents.len()as u64).div_ceil(8).max(1))?{state.queue.push_front(n);return Ok(None);}let map=state.parents.iter().map(|p|((p.term.as_str(),p.at),p)).collect::<BTreeMap<_,_>>();let mut term=n.term.as_str();let mut at=n.at;while let Some(p)=map.get(&(term,at)){path.push(p.edge.clone());term=&p.edge.from;at=p.previous_at;}path.reverse();}
   return Ok(Some(Some(Matched{repeats:n.repeats,path})));
  }
  let transitions=pattern.transitions(n.at);let Some((edge,position,next,repeated))=transitions.get(n.transition).copied()else{continue;};
  let Some(fact)=index.get(&(edge.signature.clone(),edge.negative)).and_then(|v|v.get(n.fact_at))else{n.transition+=1;n.fact_at=0;n.guard_at=0;n.guard_fact=0;state.queue.push_front(n);continue;};
  if !edge.accepts(fact)||fact.terms[edge.from()]!=n.term||edge.bindings(fact,context).as_ref()!=Some(context){next_fact(&mut n);state.queue.push_front(n);continue;}
  let dest=&fact.terms[edge.to()];
  if let Some(guard)=pattern.guards_at(position).nth(n.guard_at){
   let Some(candidate)=index.get(&(guard.pattern.signature.clone(),guard.pattern.negative)).and_then(|v|v.get(n.guard_fact))else{next_fact(&mut n);state.queue.push_front(n);continue;};
   if anchored(guard,&n.term,dest,context).and_then(|initial|bind(&guard.pattern,candidate,&initial)).is_some(){n.guard_at+=1;n.guard_fact=0;}else{n.guard_fact+=1;}state.queue.push_front(n);continue;
  }
  let from=n.term.clone();let to=dest.clone();let previous_at=n.at;let repeats=n.repeats+usize::from(repeated);next_fact(&mut n);state.queue.push_front(n);
  if state.seen.insert((to.clone(),next)){if record_path{state.parents.push(Parent{term:to.clone(),at:next,previous_at,edge:Traversal{position,from,to:to.clone()}});}state.queue.push_back(MatchNode{term:to,at:next,repeats,transition:0,fact_at:0,guard_at:0,guard_fact:0});}
 }Ok(Some(None))
}
pub(super) fn matches(body:&RuleBody,index:&BTreeMap<(Signature,bool),Vec<Ground>>,initial:&BTreeMap<usize,String>,budget:&mut Budget<'_>)->Result<Option<bool>,String>{
 let Some(r)=&body.recurrence else{return Ok(Some(false));};let ports=r.ports();let Some(a)=initial.get(&ports.from)else{return Ok(Some(false));};let Some(b)=initial.get(&ports.to)else{return Ok(Some(false));};let context=initial.iter().filter(|(i,_)|**i!=ports.from&&**i!=ports.to).map(|(i,v)|(*i,v.clone())).collect();
 Ok(resume_match(r,index,b,&context,&mut start_match(a),false,budget)?.map(|v|v.is_some()))
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Trial{pattern:Recurrence,at:usize,matcher:Option<Matcher>,counts:Vec<(usize,usize)>,positive_path:Option<(usize,Vec<Traversal>)>,negative_path:Option<(usize,Vec<Traversal>)>}
#[derive(Clone,Debug,Serialize,Deserialize)]struct GuardExpansion{pattern:Recurrence,positive:usize,positive_path:Vec<Traversal>,negative:usize,negative_path:Vec<Traversal>,step_at:usize,fact_at:usize}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct State{basis:String,seed_at:usize,seed_from:usize,seed_to:usize,seed_pairs_processed:usize,shortest:Option<Shortest>,path:Option<Vec<Edge>>,motif_at:usize,motif_width:usize,#[serde(default)] motif_end:usize,candidates:BTreeSet<Recurrence>,agenda:VecDeque<Recurrence>,tested:usize,trial_at:usize,trial:Option<Trial>,guard_expansion:Option<GuardExpansion>,guarded_compared:usize,guards_admitted:usize,guard_evidence:BTreeMap<String,Vec<Value>>,best_cost:Option<(usize,usize)>,best:Vec<(Recurrence,Vec<(usize,usize)>)>,phase:String}
pub(super) struct Discovery{pub body:Option<RuleBody>,pub checkpoint:Value,pub disposition:Value,pub complete:bool}
const SCHEMA:&str="asterion.control.renewable-source-recurrence/3";
const LEGACY_SCHEMA:&str="asterion.control.renewable-source-recurrence/1";
const LEGACY_GUARDED_SCHEMA:&str="asterion.control.renewable-source-recurrence/2";
fn report(s:&State,complete:bool)->Value{json!({"actualFitSourceCaseBasis":s.basis,"actualRecurrentSourcePathSeedsProcessed":s.seed_at,"actualOriginalTypedMovingPortPairsProcessed":s.seed_pairs_processed,"actualRecurrentMotifsDiscovered":s.candidates.len(),"actualRecurrentMotifsCompared":s.tested,"actualGuardedRecurrentCandidatesCompared":s.guarded_compared,"actualOriginalContrastiveTransitionGuardsAdmitted":s.guards_admitted,"actualSearchComplete":complete,"actualCandidateSelectedOnlyByUniqueFitStructure":complete&&s.best.len()==1,"actualFitCompetingRecurrentWitnessesRetained":s.best.len(),"actualIndependentOutcomeLabelsUsedToSelectCandidate":false,"actualOriginalShortestSourcePathMotifSearch":true,"actualDiscoveryDisposition":if complete{"recurrent-source-motif-search-complete"}else{"recurrent-source-work-frontier"},"externalEffectsAuthorized":false})}
fn pending(s:&State,memory:u64)->Result<Discovery,String>{let b=serde_json::to_value(s).map_err(|e|e.to_string())?;let bytes=extent(&b)?.saturating_mul(3);let mut disposition=report(s,false);let retained=bytes<=memory;disposition["actualRenewableFrontierRetained"]=json!(retained);if !retained{disposition["actualDiscoveryDisposition"]=json!("memory-frontier");disposition["actualMinimumFrontierMemoryBytes"]=json!(bytes);}
 Ok(Discovery{body:None,checkpoint:if retained{json!({"schema":SCHEMA,"digest":key("control.meaning.source-recurrence-frontier",&b)?,"body":b})}else{Value::Null},disposition,complete:false})}
pub(super) fn pending_schema(v:&Value)->bool{v["schema"]==SCHEMA||v["schema"]==LEGACY_SCHEMA||v["schema"]==LEGACY_GUARDED_SCHEMA}
pub(super) const FINITE_FALLBACK:&str="asterion.control.source-recurrence-finite-fallback/1";
fn original_guard(pattern:&Recurrence,step:&Traversal,ground:&Ground,head:&Pattern,context:&BTreeMap<usize,String>)->Option<TransitionGuard>{
 if step.from==step.to||ground.terms.len()!=ground.signature.roles.len(){return None;}
 let edge=pattern.edges().nth(step.position)?;
 if edge.accepts(ground)&&ground.terms[edge.from()]==step.from&&ground.terms[edge.to()]==step.to{return None;}
 let mut variables=BTreeMap::from([(step.from.clone(),0usize),(step.to.clone(),1usize)]);let mut next=2usize;
 let slots=ground.terms.iter().map(|term|*variables.entry(term.clone()).or_insert_with(||{let n=next;next+=1;n})).collect::<Vec<_>>();
 let mut invariant_slots=BTreeMap::new();for(term,local)in &variables{if *local<=1{continue;}let mut matches=context.iter().filter(|(_,v)|*v==term).map(|(i,_)|*i);if let Some(head_slot)=matches.next(){if matches.next().is_some(){return None;}invariant_slots.insert(*local,head_slot);}}
 let guard=TransitionGuard{at:step.position,pattern:Pattern{signature:ground.signature.clone(),slots,negative:ground.negative},invariant_slots};
 (pattern.guard_valid(&guard,head)&&!pattern.guards.contains(&guard)).then_some(guard)
}
fn fact_at(index:&BTreeMap<(Signature,bool),Vec<Ground>>,mut at:usize)->Option<&Ground>{for rows in index.values(){if at<rows.len(){return rows.get(at);}at-=rows.len();}None}
/// Counterexample-guided guard construction: an added premise is observed
/// on an actual positive path and eliminates an actual incorrect negative
/// path. It is not assumed to be false merely because it was not observed;
/// it narrows applicability, and all positive/negative outcomes are then
/// recomputed through the full native guarded automaton.
fn expand_guard(s:&mut State,fit:&[&Outcome<'_>],head:&Pattern,budget:&mut Budget<'_>)->Result<bool,String>{
 let Some(mut expansion)=s.guard_expansion.take()else{return Ok(true);};let Some(step)=expansion.positive_path.get(expansion.step_at)else{return Ok(true);};
 let Some(positive)=fit.get(expansion.positive)else{return Err("E_INTEGRITY: original positive recurrent guard case changed".into());};let Some(negative)=fit.get(expansion.negative)else{return Err("E_INTEGRITY: original contrary recurrent guard case changed".into());};
 let Some(ground)=fact_at(&positive.index,expansion.fact_at)else{expansion.step_at+=1;expansion.fact_at=0;s.guard_expansion=Some(expansion);return Ok(true);};
 let context=expansion.pattern.context(&positive.fact.terms);let guard=original_guard(&expansion.pattern,step,ground,head,&context);
 if let Some(guard)=guard{
  let related=expansion.negative_path.iter().filter(|n|n.position==guard.at).collect::<Vec<_>>();let candidates=negative.index.get(&(guard.pattern.signature.clone(),guard.pattern.negative));
  let work=(related.len()as u64).saturating_mul(candidates.map_or(1,|r|r.len().max(1))as u64).saturating_mul(guard.pattern.slots.len().max(1)as u64).max(1);
  if !budget.charge(work)?{s.guard_expansion=Some(expansion);return Ok(false);}
  let negative_context=expansion.pattern.context(&negative.fact.terms);let excludes=related.iter().any(|n|!candidates.into_iter().flatten().any(|g|anchored(&guard,&n.from,&n.to,&negative_context).and_then(|initial|bind(&guard.pattern,g,&initial)).is_some()));
  if excludes{let mut candidate=expansion.pattern.clone();let guard_pin=key("control.meaning.source-recurrence-transition-guard",&guard)?;candidate.guards.push(guard);candidate.guards.sort();candidate.guards.dedup();let cost=(candidate.width().saturating_add(candidate.guards.len()),candidate.cycle.len());if s.best_cost.is_none_or(|old|cost<=old)&&candidate.body(head.clone()).is_some()&&s.candidates.insert(candidate.clone()){
    let parent=key("control.meaning.source-recurrence-pattern",&expansion.pattern)?;let id=key("control.meaning.source-recurrence-pattern",&candidate)?;let mut proof=s.guard_evidence.get(&parent).cloned().unwrap_or_default();
    proof.push(json!({"actualAcquiredTransitionGuardDigest":guard_pin,"actualParentRecurrentPatternDigest":parent,"actualOriginalFitPositiveCaseDigest":outcome_seal(positive)?.digest,"actualOriginalFitExplicitContraryCaseDigest":outcome_seal(negative)?.digest,"actualOriginalPositivePathWitnessDigest":key("control.meaning.source-recurrence-guard-positive-path",&expansion.positive_path)?,"actualOriginalWrongConditionalPathDigest":key("control.meaning.source-recurrence-guard-contrary-path",&expansion.negative_path)?,"actualOriginalSignedGuardFactDigest":key("control.meaning.source-recurrence-original-guard-fact",ground)?,"actualOriginalWrongPathNoLongerAdmittedByNewGuard":true,"absentGuardNotAssertedFalse":true,"historicalValuesRetained":false}));s.guard_evidence.insert(id,proof);
    s.guards_admitted+=1;s.agenda.push_back(candidate);}}
 }
 expansion.fact_at+=1;s.guard_expansion=Some(expansion);Ok(true)
}
/// A novel n-ary source exposes a renewable role-pair alphabet. The
/// Cartesian inventory itself is never materialized or permanently capped.
fn advance_seed(s:&mut State,arity:usize){s.seed_pairs_processed+=1;s.seed_to+=1;if s.seed_to>=arity{s.seed_from+=1;s.seed_to=s.seed_from+1;if s.seed_to>=arity{s.seed_at+=1;s.seed_from=0;s.seed_to=1;}}}
fn projected_source_extent(row:&Outcome<'_>)->u64{if row.index.keys().all(|(s,_)|s.roles.len()<=2){return 0;}row.index.iter().map(|((signature,_),rows)|(rows.len()as u64).saturating_mul(signature.roles.len()as u64).saturating_mul(96)).fold(0u64,u64::saturating_add)}
pub(super) fn derive(fit:&[&Outcome<'_>],polarity:bool,prior:&Value,memory:u64,budget:&mut Budget<'_>)->Result<Discovery,String>{
 let basis=key("control.meaning.source-recurrence-fit",&json!([polarity,seals(fit)?]))?;
 let positive=fit.iter().enumerate().filter(|(_,r)|r.fact.negative==polarity&&r.fact.terms.len()>=2&&r.fact.terms.iter().collect::<BTreeSet<_>>().len()==r.fact.terms.len()).map(|(i,_)|i).collect::<Vec<_>>();
 let mut s=if prior["schema"]==SCHEMA&&prior["body"]["basis"]==basis{if prior["digest"]!=key("control.meaning.source-recurrence-frontier",&prior["body"])?{return Err("E_INTEGRITY: original recurrent motif frontier changed".into());}serde_json::from_value::<State>(prior["body"].clone()).map_err(|e|e.to_string())?}else{State{basis,seed_at:0,seed_from:0,seed_to:1,seed_pairs_processed:0,shortest:None,path:None,motif_at:0,motif_width:1,motif_end:0,candidates:BTreeSet::new(),agenda:VecDeque::new(),tested:0,trial_at:0,trial:None,guard_expansion:None,guarded_compared:0,guards_admitted:0,guard_evidence:BTreeMap::new(),best_cost:None,best:vec![],phase:"paths".into()}};
 let signature=fit.first().map(|r|r.fact.signature.clone()).unwrap_or(Signature{predicate:String::new(),roles:vec![]});let head=Pattern{slots:(0..signature.roles.len()).collect(),signature,negative:polarity};
 if head.signature.roles.len()<2||positive.len()<2{return Ok(Discovery{body:None,checkpoint:Value::Null,disposition:report(&s,true),complete:true});}
 if s.seed_at>positive.len()||s.seed_at<positive.len()&&(s.seed_from>=s.seed_to||s.seed_to>=head.signature.roles.len())||s.trial_at>s.candidates.len()||!matches!(s.phase.as_str(),"paths"|"trials"){return Err("E_INTEGRITY: original recurrent motif cursor bounds".into());}
 let mut quantum=0usize;loop{
  stopped(budget.cancel)?;quantum+=1;if quantum%32==0&&extent(&s)?.saturating_mul(3)>memory{return pending(&s,memory);}if !budget.charge(1)?{return pending(&s,memory);}
  if s.phase=="paths"{
   let Some(&seed)=positive.get(s.seed_at)else{s.phase="trials".into();s.agenda.extend(s.candidates.iter().cloned());continue;};let row=fit[seed];let ports=HeadPorts{from:s.seed_from,to:s.seed_to};
   if s.path.is_none(){let projected=projected_source_extent(row).saturating_mul(3);if projected>memory{let mut result=pending(&s,memory)?;result.disposition["actualDiscoveryDisposition"]=json!("memory-frontier");result.disposition["actualMinimumFrontierMemoryBytes"]=json!(projected);result.disposition["actualOriginalNaryProjectionFrontierDeferred"]=json!(true);return Ok(result);}let mut cursor=s.shortest.take().unwrap_or_else(||Shortest{queue:VecDeque::from([WalkNode{term:row.fact.terms[ports.from].clone(),path:vec![],next:0,to_at:0}]),seen:BTreeSet::from([row.fact.terms[ports.from].clone()])});
    match shortest(row,ports,&mut cursor,budget)?{None=>{s.shortest=Some(cursor);return pending(&s,memory);},Some(None)=>{advance_seed(&mut s,head.signature.roles.len());continue;},Some(Some(path))=>{s.path=Some(path);s.motif_at=0;s.motif_width=1;s.motif_end=0;}}
   }
   let path=s.path.as_ref().unwrap();
   if s.motif_at>=path.len(){s.path=None;advance_seed(&mut s,head.signature.roles.len());continue;}
   let start=s.motif_at;let width=s.motif_width;if width>(path.len()-start)/2{s.motif_at+=1;s.motif_width=1;s.motif_end=0;continue;}
   let mut end=s.motif_end.max(start+width);while end+width<=path.len()&&path[start..start+width]==path[end..end+width]{if !budget.charge(width as u64)?{s.motif_end=end;return pending(&s,memory);}end+=width;}
   s.motif_width+=1;s.motif_end=0;if end-start>=width*2{let r=Recurrence{prefix:path[..start].to_vec(),cycle:path[start..start+width].to_vec(),suffix:path[end..].to_vec(),guards:vec![],head_ports:if head.signature.roles.len()==2&&ports==HeadPorts::legacy(){None}else{Some(ports)}};if r.body(head.clone()).is_some(){s.candidates.insert(r);}}continue;
  }
  if s.guard_expansion.is_some(){if !expand_guard(&mut s,fit,&head,budget)?{return pending(&s,memory);}continue;}
  if let Some(mut trial)=s.trial.take(){
   if trial.at==fit.len(){
    s.tested+=1;s.guarded_compared+=usize::from(!trial.pattern.guards.is_empty());let varied=trial.counts.iter().enumerate().any(|(i,(a,x))|trial.counts.iter().skip(i+1).any(|(b,y)|x!=y&&independent(&fit[*a].fact.lineage,&fit[*b].fact.lineage)));
    if varied{
     let cost=(trial.pattern.width().saturating_add(trial.pattern.guards.len()),trial.pattern.cycle.len());
     if let Some((negative,negative_path))=trial.negative_path{
      // A stricter rule cannot repair a missed positive; only actual
      // surviving positives and a false positive authorize guard search.
      if s.best_cost.is_none_or(|old|cost<old){if let Some((positive,positive_path))=trial.positive_path{s.guard_expansion=Some(GuardExpansion{pattern:trial.pattern,positive,positive_path,negative,negative_path,step_at:0,fact_at:0});}}
     }else{
      if s.best_cost.is_none_or(|old|cost<old){s.best_cost=Some(cost);s.best.clear();}
      if s.best_cost==Some(cost)&&s.best.len()<2{s.best.push((trial.pattern,trial.counts));}
     }
    }continue;
   }
   let row=fit[trial.at];if row.fact.terms.len()!=head.signature.roles.len(){s.tested+=1;continue;}let ports=trial.pattern.ports();let context=trial.pattern.context(&row.fact.terms);
   let mut m=trial.matcher.take().unwrap_or_else(||start_match(&row.fact.terms[ports.from]));let matched=resume_match(&trial.pattern,&row.index,&row.fact.terms[ports.to],&context,&mut m,true,budget)?;
   let Some(found)=matched else{trial.matcher=Some(m);s.trial=Some(trial);return pending(&s,memory);};
   if row.fact.negative==polarity{
    let Some(found)=found else{s.tested+=1;s.guarded_compared+=usize::from(!trial.pattern.guards.is_empty());continue;};trial.counts.push((trial.at,found.repeats));if trial.positive_path.is_none(){trial.positive_path=Some((trial.at,found.path));}
   }else if let Some(found)=found{if trial.negative_path.is_none(){trial.negative_path=Some((trial.at,found.path));}}
   trial.at+=1;s.trial=Some(trial);continue;
  }
  let Some(pattern)=s.agenda.pop_front()else{
   let mut disposition=report(&s,true);let body=if let [(p,counts)]=s.best.as_slice(){let witnesses=counts.iter().map(|(i,n)|{let row=fit[*i];let mut witness=json!({"actualOriginalFitCaseDigest":outcome_seal(row)?.digest,"actualObservedRepeatExtent":n});if !p.required_context().is_empty(){witness["actualOriginalContextRoleBindingDigest"]=json!(p.context_pin(&row.fact.terms)?);}Ok(witness)}).collect::<Result<Vec<_>,String>>()?;disposition["actualFitOnlyRecurrentWitnesses"]=json!(witnesses);disposition["actualSelectedOriginalTransitionGuardCount"]=json!(p.guards.len());disposition["actualLearnedHeadMovingPortOrdinals"]=json!([p.ports().from,p.ports().to]);disposition["actualLearnedInvariantHeadRoleOrdinals"]=json!(p.required_context());disposition["actualProductiveNaryContextRoleCarry"]=json!(!p.required_context().is_empty());disposition["actualSignedFitContraryPathDirectedGuardConstruction"]=json!(!p.guards.is_empty());if !p.guards.is_empty(){let id=key("control.meaning.source-recurrence-pattern",p)?;disposition["actualFitTransitionGuardConstructionWitnesses"]=json!(s.guard_evidence.get(&id).cloned().unwrap_or_default());}p.body(head.clone())}else{None};
   return Ok(Discovery{body,checkpoint:Value::Null,disposition,complete:true});
  };
  s.trial_at+=1;s.trial=Some(Trial{pattern,at:0,matcher:None,counts:vec![],positive_path:None,negative_path:None});
 }
}
/// Qualification is a separate original held computation. The frozen
/// recurrence must cover every positive, abstain on every explicit
/// negative, and execute at an extent not previously witnessed in fit.
#[derive(Clone,Debug,Serialize,Deserialize)]struct HeldCursor{basis:String,at:usize,matcher:Option<Matcher>,positive:BTreeSet<String>,unseen:Vec<Value>,#[serde(default)] checking_unguarded:bool,#[serde(default)] ablations:Vec<Value>,#[serde(default)] checking_context:bool,#[serde(default)] context_ablations:Vec<Value>}
pub(super) struct HeldResult{pub qualification:Option<Value>,pub cursor:Value,pub complete:bool,pub disposition:Value}
pub(super) fn qualify_held(body:&RuleBody,held:&[&Outcome<'_>],construction:&Value,prior:&Value,memory:u64,budget:&mut Budget<'_>)->Result<HeldResult,String>{
 let Some(pattern)=&body.recurrence else{return Ok(HeldResult{qualification:None,cursor:Value::Null,complete:true,disposition:Value::Null});};
 let fit=construction["actualFitOnlyRecurrentWitnesses"].as_array().into_iter().flatten().filter_map(|r|r["actualObservedRepeatExtent"].as_u64()).collect::<BTreeSet<_>>();
 let basis=key("control.meaning.frozen-recurrence-held-scope",&json!([body,seals(held)?,fit]))?;let mut s=if prior["basis"]==basis{serde_json::from_value::<HeldCursor>(prior.clone()).map_err(|e|e.to_string())?}else{HeldCursor{basis,at:0,matcher:None,positive:BTreeSet::new(),unseen:vec![],checking_unguarded:false,ablations:vec![],checking_context:false,context_ablations:vec![]}};
 if fit.len()<2||s.at>held.len(){return Ok(HeldResult{qualification:None,cursor:Value::Null,complete:true,disposition:json!({"actualIndependentRecurrentQualificationInvalidExtent":true})});}
 let mut rejected=Value::Null;while let Some(row)=held.get(s.at){
  if row.fact.terms.len()!=body.head.signature.roles.len(){rejected=json!({"actualIndependentOriginalHeldCaseUnexpectedRoleExtent":outcome_seal(row)?.digest});break;}
  let plain=pattern.without_guards();let contextless=pattern.without_context();let tested=if s.checking_context{&contextless}else if s.checking_unguarded{&plain}else{pattern};let ports=tested.ports();let context=tested.context(&row.fact.terms);
  let mut m=s.matcher.take().unwrap_or_else(||start_match(&row.fact.terms[ports.from]));let Some(found)=resume_match(tested,&row.index,&row.fact.terms[ports.to],&context,&mut m,false,budget)?else{s.matcher=Some(m);let cursor=json!(s);let bytes=extent(&cursor)?.saturating_mul(3);return Ok(HeldResult{qualification:None,cursor:if bytes<=memory{cursor}else{Value::Null},complete:false,disposition:json!({"actualIndependentHeldRecurrenceComparisonPending":true,"actualOriginalHeldFrontierRetained":bytes<=memory,"actualMinimumFrontierMemoryBytes":bytes})});};
  let expected=row.fact.negative==body.head.negative;
  if s.checking_context{
   if expected{return Err("E_INTEGRITY: recurrent contextual role ablation cannot inspect a positive case".into());}
   if let Some(path)=found{s.context_ablations.push(json!({"actualOriginalHeldExplicitContraryCaseDigest":outcome_seal(row)?.digest,"actualContextEqualityAblatedWrongApplicationRestored":true,"actualOriginalInvariantRoleBoundApplication":false,"actualAblatedRepeatExtent":path.repeats,"actualOriginalContextRoleBindingDigest":pattern.context_pin(&row.fact.terms)?}));}
   s.checking_context=false;s.at+=1;continue;
  }
  if s.checking_unguarded{
   // A negative original outcome already rejected the guarded law's
   // applicability; dropping the entire acquired context must now restore
   // a real wrong conditional derivation, on this independent source.
   if expected{return Err("E_INTEGRITY: recurrent guard ablation cannot inspect a positive case".into());}
   if let Some(path)=found{s.ablations.push(json!({"actualOriginalHeldExplicitContraryCaseDigest":outcome_seal(row)?.digest,"actualUnguardedWrongApplicationRestored":true,"actualUnguardedRepeatExtent":path.repeats,"actualGuardedApplication":false}));}
   s.checking_unguarded=false;if !pattern.required_context().is_empty(){s.checking_context=true;continue;}s.at+=1;continue;
  }
  if found.is_some()!=expected{rejected=json!({"actualIndependentHeldCounterexampleCaseDigest":outcome_seal(row)?.digest,"actualPredictedConditionalApplication":found.is_some(),"actualOriginalExplicitOutcomeSupportsApplication":expected});break;}
  if let Some(path)=found{let id=outcome_seal(row)?.digest;s.positive.insert(id.clone());if !fit.contains(&(path.repeats as u64)){let mut witness=json!({"actualOriginalHeldCaseDigest":id,"actualIndependentlyObservedRepeatExtent":path.repeats});if !pattern.required_context().is_empty(){witness["actualOriginalContextRoleBindingDigest"]=json!(pattern.context_pin(&row.fact.terms)?);}s.unseen.push(witness);}}
  if !expected&&!pattern.guards.is_empty(){s.checking_unguarded=true;continue;}if !expected&&!pattern.required_context().is_empty(){s.checking_context=true;continue;}s.at+=1;
 }
 let guard_necessary=pattern.guards.is_empty()||!s.ablations.is_empty();let context_necessary=pattern.required_context().is_empty()||!s.context_ablations.is_empty();
 let qualification=if rejected.is_null()&&!s.unseen.is_empty()&&guard_necessary&&context_necessary{Some(json!({"actualEveryFrozenBranchIndependentlyObservedInDiscriminatingHeldContext":true,"actualOriginalHeldBranchWitnesses":[s.positive],"actualCandidateChoiceFrozenBeforeIndependentOutcomes":true,"actualOriginalHeldRecurrentExtentWitnesses":s.unseen,"actualNewRepeatExtentNotObservedInFit":true,"actualOriginalHeldTransitionGuardNecessityWitnesses":s.ablations,"actualIndependentWholeTransitionGuardNecessityEstablished":!pattern.guards.is_empty(),"actualOriginalHeldInvariantContextAblationWitnesses":s.context_ablations,"actualIndependentRecurrentContextEqualityNecessary":!pattern.required_context().is_empty(),"sourceTruthEstablished":false,"externalEffectsAuthorized":false}))}else{None};
 Ok(HeldResult{qualification,cursor:Value::Null,complete:true,disposition:if rejected.is_null(){json!({"actualIndependentHeldExtentOutsideFitObserved":!s.unseen.is_empty(),"actualIndependentOriginalGuardAblationRequirementSatisfied":guard_necessary,"actualIndependentOriginalContextAblationRequirementSatisfied":context_necessary})}else{rejected}})
}
pub(super) fn valid_evidence(rule:&Rule)->bool{
 if rule.body.recurrence.is_none(){return true;}let Some(e)=&rule.induction_evidence else{return false;};let fit=&e["body"]["actualFitOnlyConstruction"]["actualFitOnlyRecurrentWitnesses"];let held=&e["body"]["actualIndependentHeldBranchQualification"];let Some(rows)=fit.as_array()else{return false;};
 let observed=rows.iter().filter_map(|r|Some((rule.fit.iter().find(|f|r["actualOriginalFitCaseDigest"]==f.digest&&f.negative==rule.body.head.negative)?,r["actualObservedRepeatExtent"].as_u64().filter(|n|*n>0)?))).collect::<Vec<_>>();if observed.len()!=rows.len()||!observed.iter().enumerate().any(|(i,(a,x))|observed.iter().skip(i+1).any(|(b,y)|x!=y&&independent(&a.lineage,&b.lineage))){return false;}let extents=observed.iter().map(|(_,n)|*n).collect::<BTreeSet<_>>();
 let pattern=rule.body.recurrence.as_ref().unwrap();let context=pattern.required_context();
 if !context.is_empty(){
  let fit=&e["body"]["actualFitOnlyConstruction"];if fit["actualProductiveNaryContextRoleCarry"]!=true||fit["actualLearnedHeadMovingPortOrdinals"]!=json!([pattern.ports().from,pattern.ports().to])||fit["actualLearnedInvariantHeadRoleOrdinals"]!=json!(context)||held["actualIndependentRecurrentContextEqualityNecessary"]!=true||!held["actualOriginalHeldInvariantContextAblationWitnesses"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(|r|r["actualContextEqualityAblatedWrongApplicationRestored"]==true&&r["actualOriginalInvariantRoleBoundApplication"]==false&&rule.qualification.iter().any(|f|r["actualOriginalHeldExplicitContraryCaseDigest"]==f.digest&&f.negative!=rule.body.head.negative))){return false;}
  if rows.iter().any(|r|!rule.fit.iter().any(|f|r["actualOriginalFitCaseDigest"]==f.digest&&pattern.context_pin(&f.terms).ok().as_deref()==r["actualOriginalContextRoleBindingDigest"].as_str()))||!held["actualOriginalHeldRecurrentExtentWitnesses"].as_array().is_some_and(|a|a.iter().all(|r|rule.qualification.iter().any(|f|r["actualOriginalHeldCaseDigest"]==f.digest&&pattern.context_pin(&f.terms).ok().as_deref()==r["actualOriginalContextRoleBindingDigest"].as_str())))||!held["actualOriginalHeldInvariantContextAblationWitnesses"].as_array().is_some_and(|a|a.iter().all(|r|rule.qualification.iter().any(|f|r["actualOriginalHeldExplicitContraryCaseDigest"]==f.digest&&pattern.context_pin(&f.terms).ok().as_deref()==r["actualOriginalContextRoleBindingDigest"].as_str()))){return false;}
 }
 let guard_count=pattern.guards.len();
 if guard_count>0{
  let fit=&e["body"]["actualFitOnlyConstruction"];if fit["actualSelectedOriginalTransitionGuardCount"].as_u64()!=Some(guard_count as u64)||fit["actualSignedFitContraryPathDirectedGuardConstruction"]!=true||held["actualIndependentWholeTransitionGuardNecessityEstablished"]!=true||!held["actualOriginalHeldTransitionGuardNecessityWitnesses"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(|r|r["actualUnguardedWrongApplicationRestored"]==true&&r["actualGuardedApplication"]==false&&rule.qualification.iter().any(|f|r["actualOriginalHeldExplicitContraryCaseDigest"]==f.digest&&f.negative!=rule.body.head.negative))){return false;}
  let expected=rule.body.recurrence.as_ref().unwrap().guards.iter().filter_map(|g|key("control.meaning.source-recurrence-transition-guard",g).ok()).collect::<BTreeSet<_>>();
  let Some(witnesses)=fit["actualFitTransitionGuardConstructionWitnesses"].as_array()else{return false;};let actual=witnesses.iter().filter_map(|r|r["actualAcquiredTransitionGuardDigest"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
  if expected.len()!=guard_count||expected!=actual||witnesses.len()!=guard_count||witnesses.iter().any(|r|r["actualOriginalWrongPathNoLongerAdmittedByNewGuard"]!=true||r["absentGuardNotAssertedFalse"]!=true||r["historicalValuesRetained"]!=false||["actualParentRecurrentPatternDigest","actualOriginalPositivePathWitnessDigest","actualOriginalWrongConditionalPathDigest","actualOriginalSignedGuardFactDigest"].iter().any(|k|r[*k].as_str().is_none_or(|s|!hex64(s)))||!rule.fit.iter().any(|f|r["actualOriginalFitPositiveCaseDigest"]==f.digest&&f.negative==rule.body.head.negative)||!rule.fit.iter().any(|f|r["actualOriginalFitExplicitContraryCaseDigest"]==f.digest&&f.negative!=rule.body.head.negative)){return false;}
  // The actual selected guard graph must be the exact ordered lineage of
  // fit-only interventions from its original unguarded recurrent body.
  let final_pattern=rule.body.recurrence.as_ref().unwrap();let mut parent=final_pattern.without_guards();for witness in witnesses{
   if key("control.meaning.source-recurrence-pattern",&parent).ok().as_deref()!=witness["actualParentRecurrentPatternDigest"].as_str(){return false;}
   let Some(guard)=final_pattern.guards.iter().find(|g|key("control.meaning.source-recurrence-transition-guard",*g).ok().as_deref()==witness["actualAcquiredTransitionGuardDigest"].as_str())else{return false;};if parent.guards.contains(guard){return false;}parent.guards.push(guard.clone());parent.guards.sort();
  }if &parent!=final_pattern{return false;}
 }
 held["actualNewRepeatExtentNotObservedInFit"]==true&&held["actualOriginalHeldRecurrentExtentWitnesses"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(|r|r["actualIndependentlyObservedRepeatExtent"].as_u64().is_some_and(|n|!extents.contains(&n))&&rule.qualification.iter().any(|f|r["actualOriginalHeldCaseDigest"]==f.digest&&f.negative==rule.body.head.negative)))
}
fn merge_proof(current:&mut Derivation,ground:&Ground,proof:&Derivation){current.expressions.extend(proof.expressions.iter().cloned());current.pins.extend(proof.pins.iter().cloned());current.rules.extend(proof.rules.iter().cloned());current.depth=current.depth.max(proof.depth);current.premises.insert(ground.clone());current.premises.extend(proof.premises.iter().cloned());current.counted.extend(proof.counted.iter().map(|(k,v)|(k.clone(),v.clone())));}
fn actual_guard_proof<'a>(guard:&TransitionGuard,index:&'a BTreeMap<(Signature,bool),Vec<(Ground,Derivation)>>,from:&str,to:&str,context:&BTreeMap<usize,String>,budget:&mut Budget<'_>)->Result<Option<(&'a Ground,&'a Derivation)>,String>{
 let Some(initial)=anchored(guard,from,to,context)else{return Ok(None);};let mut best:Option<(&Ground,&Derivation)>=None;
 for (g,w)in index.get(&(guard.pattern.signature.clone(),guard.pattern.negative)).into_iter().flatten(){if !budget.charge(1)?{return Ok(None);}if bind(&guard.pattern,g,&initial).is_some()&&best.is_none_or(|(_,old)|choose_witness(old,w)){best=Some((g,w));}}
 Ok(best)
}
/// Execute the actual learned automaton in the ordinary shared proof
/// closure. Every traversed signed premise and inherited derivation is
/// retained in the current conditional source proof.
pub(super) fn apply(rule:&Rule,index:&BTreeMap<(Signature,bool),Vec<(Ground,Derivation)>>,budget:&mut Budget<'_>)->Result<Vec<(Ground,Derivation)>,String>{
 let Some(r)=&rule.body.recurrence else{return Ok(vec![]);};let Some(first)=r.edges().next()else{return Ok(vec![]);};let mut starts=BTreeSet::new();for (g,_)in index.get(&(first.signature.clone(),first.negative)).into_iter().flatten(){if !budget.charge(1)?{return Ok(vec![]);}if first.accepts(g){starts.insert(g.terms[first.from()].clone());}}
 let ports=r.ports();let arity=rule.body.head.signature.roles.len();let required=r.required_context();
 let mut result=BTreeMap::<Ground,Derivation>::new();for start in starts{
  let empty=Derivation{expressions:BTreeSet::new(),pins:BTreeSet::new(),rules:BTreeSet::new(),depth:0,premises:BTreeSet::new(),counted:BTreeMap::new()};
  // The actual contextual role values are part of the finite product
  // state. Visiting the same moving entity under another resource,
  // temporal anchor, or other invariant role is not the same proof.
  let context=BTreeMap::<usize,String>::new();let mut agenda=VecDeque::from([(start.clone(),0usize,context.clone(),empty)]);let mut seen=BTreeSet::from([(start.clone(),0usize,context)]);
  while let Some((term,at,context,w))=agenda.pop_front(){
   if !budget.charge(1)?{return Ok(vec![]);}if at==r.width()&&required.iter().all(|i|context.contains_key(i)){
    let Some(terms)=(0..arity).map(|i|if i==ports.from{Some(start.clone())}else if i==ports.to{Some(term.clone())}else{context.get(&i).cloned()}).collect::<Option<Vec<_>>>()else{continue;};
    let g=Ground{signature:rule.body.head.signature.clone(),terms,negative:rule.body.head.negative};let mut proof=w.clone();proof.rules.insert(rule.identity.clone());proof.depth+=1;if result.get(&g).is_none_or(|old|choose_witness(old,&proof)){result.insert(g,proof);}
   }
   for(edge,position,next,_)in r.transitions(at){'source_edges:for (g,proof)in index.get(&(edge.signature.clone(),edge.negative)).into_iter().flatten(){
    if !budget.charge(1)?{return Ok(vec![]);}if !edge.accepts(g)||g.terms[edge.from()]!=term{continue;}let Some(bound)=edge.bindings(g,&context)else{continue;};let dest=g.terms[edge.to()].clone();if seen.contains(&(dest.clone(),next,bound.clone())){continue;}
    let mut current=w.clone();merge_proof(&mut current,g,proof);
    for guard in r.guards_at(position){let Some((premise,witness))=actual_guard_proof(guard,index,&term,&dest,&bound,budget)?else{if budget.exhausted{return Ok(vec![]);}continue 'source_edges;};merge_proof(&mut current,premise,witness);}
    seen.insert((dest.clone(),next,bound.clone()));agenda.push_back((dest,next,bound,current));
   }}
  }
 }Ok(result.into_iter().collect())
}
