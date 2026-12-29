//! Learn an executable variable-length relational path language from actual
//! independent source graphs. A recurrent motif is discovered from original
//! positive path witnesses, not a predicate vocabulary. Explicit contrary
//! labels challenge it. Independent held evidence must exercise a genuinely
//! unseen repeat extent before a recurrent rule can enter common cognition.
use super::*;
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Edge{signature:Signature,negative:bool,reverse:bool}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
pub(super) struct Recurrence{prefix:Vec<Edge>,cycle:Vec<Edge>,suffix:Vec<Edge>,#[serde(default,skip_serializing_if="Vec::is_empty")] guards:Vec<TransitionGuard>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct TransitionGuard{at:usize,pattern:Pattern}
impl Edge{
 fn from(&self)->usize{usize::from(self.reverse)}
 fn to(&self)->usize{1-self.from()}
 fn accepts(&self,g:&Ground)->bool{g.signature==self.signature&&g.negative==self.negative&&g.terms.len()==2}
}
impl Recurrence{
 fn width(&self)->usize{self.prefix.len()+self.cycle.len()+self.suffix.len()}
 fn boundary(&self)->usize{self.prefix.len()+self.cycle.len()}
 fn edges(&self)->impl Iterator<Item=&Edge>{self.prefix.iter().chain(&self.cycle).chain(&self.suffix)}
 fn transitions(&self,at:usize)->Vec<(&Edge,usize,usize,bool)>{
  let mut out=Vec::new();if let Some(edge)=self.edges().nth(at){out.push((edge,at,at+1,at==self.prefix.len()));}
  if at==self.boundary(){if let Some(edge)=self.cycle.first(){out.push((edge,self.prefix.len(),self.prefix.len()+1,true));}}out
 }
 fn guards_at(&self,position:usize)->impl Iterator<Item=&Pattern>{self.guards.iter().filter(move|g|g.at==position).map(|g|&g.pattern)}
 fn without_guards(&self)->Self{let mut result=self.clone();result.guards.clear();result}
 fn guard_valid(&self,g:&TransitionGuard,head:&Pattern)->bool{
  let Some(edge)=self.edges().nth(g.at)else{return false;};if edge.signature.roles.len()!=2{return false;}let p=&g.pattern;if p.signature==head.signature||p.signature.roles.len()!=p.slots.len()||!p.slots.iter().any(|s|*s<=1){return false;}
  let mut kinds=BTreeMap::new();for(slot,kind)in p.slots.iter().zip(&p.signature.roles){if (*slot==0&&*kind!=edge.signature.roles[edge.from()])||(*slot==1&&*kind!=edge.signature.roles[edge.to()])||kinds.insert(*slot,kind).is_some_and(|old|old!=kind){return false;}}true
 }
 fn body(&self,head:Pattern)->Option<RuleBody>{
  if self.cycle.is_empty()||head.signature.roles.len()!=2||head.slots!=vec![0,1]||self.guards.windows(2).any(|p|p[0]>=p[1])||self.guards.iter().any(|g|!self.guard_valid(g,&head)){return None;}
  let mut role=head.signature.roles[0].as_str();let mut body=Vec::new();let mut guard_patterns=Vec::new();let mut from=0usize;let mut next_aux=self.width()+1;
  for(i,e)in self.edges().enumerate(){if e.signature.roles.len()!=2||e.signature==head.signature||e.signature.roles[e.from()]!=role{return None;}
   let to=if i+1==self.width(){1}else{i+2};let mut slots=vec![0;2];slots[e.from()]=from;slots[e.to()]=to;body.push(Pattern{signature:e.signature.clone(),slots,negative:e.negative});
   // Every guard has its own existential variables, scoped to this
   // actual transition. Unrelated guard auxiliaries must never unify
   // simply because they were acquired from different source examples.
   for p in self.guards_at(i){let mut variables=BTreeMap::from([(0usize,from),(1usize,to)]);let slots=p.slots.iter().map(|slot|*variables.entry(*slot).or_insert_with(||{let n=next_aux;next_aux+=1;n})).collect();guard_patterns.push(Pattern{signature:p.signature.clone(),slots,negative:p.negative});}
   from=to;role=e.signature.roles[e.to()].as_str();
  }
  if role!=head.signature.roles[1]||self.cycle.first()?.signature.roles[self.cycle.first()?.from()]!=self.cycle.last()?.signature.roles[self.cycle.last()?.to()]{return None;}
  body.extend(guard_patterns);Some(RuleBody{head,body,alternatives:vec![],recurrence:Some(self.clone())})
 }
}
pub(super) fn structural(body:&RuleBody)->bool{body.recurrence.as_ref().is_none_or(|r|r.body(body.head.clone()).as_ref()==Some(body))}
#[derive(Clone,Debug,Serialize,Deserialize)]struct WalkNode{term:String,path:Vec<Edge>,next:usize}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Shortest{queue:VecDeque<WalkNode>,seen:BTreeSet<String>}
fn input_neighbors(row:&Outcome<'_>)->BTreeMap<String,Vec<(String,Edge)>>{
 let mut out=BTreeMap::<String,Vec<(String,Edge)>>::new();for ((signature,negative),facts)in &row.index{if signature.roles.len()!=2{continue;}for g in facts.iter().filter(|g|g.terms.len()==2){for reverse in [false,true]{let edge=Edge{signature:signature.clone(),negative:*negative,reverse};out.entry(g.terms[edge.from()].clone()).or_default().push((g.terms[edge.to()].clone(),edge));}}}
 for rows in out.values_mut(){rows.sort();rows.dedup();}out
}
fn shortest(row:&Outcome<'_>,state:&mut Shortest,budget:&mut Budget<'_>)->Result<Option<Option<Vec<Edge>>>,String>{
 let charge=row.index.values().map(Vec::len).sum::<usize>() as u64;if !budget.charge(charge.div_ceil(8).max(1))?{return Ok(None);}let graph=input_neighbors(row);while let Some(mut item)=state.queue.pop_front(){if !budget.charge(1)?{state.queue.push_front(item);return Ok(None);}
  if item.term==row.fact.terms[1]&&!item.path.is_empty(){return Ok(Some(Some(item.path)));}
  if let Some((to,edge))=graph.get(&item.term).and_then(|v|v.get(item.next)){item.next+=1;let mut path=item.path.clone();path.push(edge.clone());state.queue.push_front(item);if state.seen.insert(to.clone()){state.queue.push_back(WalkNode{term:to.clone(),path,next:0});}}
 }Ok(Some(None))
}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Traversal{position:usize,from:String,to:String}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Parent{term:String,at:usize,previous_at:usize,edge:Traversal}
#[derive(Clone,Debug,Serialize,Deserialize)]struct MatchNode{term:String,at:usize,repeats:usize,transition:usize,fact_at:usize,#[serde(default)] guard_at:usize,#[serde(default)] guard_fact:usize}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Matcher{queue:VecDeque<MatchNode>,seen:BTreeSet<(String,usize)>,#[serde(default)] parents:Vec<Parent>}
struct Matched{repeats:usize,path:Vec<Traversal>}
fn start_match(start:&str)->Matcher{Matcher{queue:VecDeque::from([MatchNode{term:start.into(),at:0,repeats:0,transition:0,fact_at:0,guard_at:0,guard_fact:0}]),seen:BTreeSet::from([(start.into(),0)]),parents:vec![]}}
fn anchored(from:&str,to:&str)->BTreeMap<usize,String>{BTreeMap::from([(0,from.to_owned()),(1,to.to_owned())])}
fn next_fact(n:&mut MatchNode){n.fact_at+=1;n.guard_at=0;n.guard_fact=0;}
/// Product graph reachability is finite in actual source term identity and
/// automaton state. Repetition never imposes a developer-chosen path depth.
/// Each transition tests its actual signed original relational guard terms.
fn resume_match(pattern:&Recurrence,index:&BTreeMap<(Signature,bool),Vec<Ground>>,target:&str,state:&mut Matcher,record_path:bool,budget:&mut Budget<'_>)->Result<Option<Option<Matched>>,String>{
 while let Some(mut n)=state.queue.pop_front(){if !budget.charge(1)?{state.queue.push_front(n);return Ok(None);}
  if n.at==pattern.width()&&n.term==target{
   let mut path=vec![];if record_path{if !budget.charge((state.parents.len()as u64).div_ceil(8).max(1))?{state.queue.push_front(n);return Ok(None);}let map=state.parents.iter().map(|p|((p.term.as_str(),p.at),p)).collect::<BTreeMap<_,_>>();let mut term=n.term.as_str();let mut at=n.at;while let Some(p)=map.get(&(term,at)){path.push(p.edge.clone());term=&p.edge.from;at=p.previous_at;}path.reverse();}
   return Ok(Some(Some(Matched{repeats:n.repeats,path})));
  }
  let transitions=pattern.transitions(n.at);let Some((edge,position,next,repeated))=transitions.get(n.transition).copied()else{continue;};
  let Some(fact)=index.get(&(edge.signature.clone(),edge.negative)).and_then(|v|v.get(n.fact_at))else{n.transition+=1;n.fact_at=0;n.guard_at=0;n.guard_fact=0;state.queue.push_front(n);continue;};
  if !edge.accepts(fact)||fact.terms[edge.from()]!=n.term{next_fact(&mut n);state.queue.push_front(n);continue;}
  let dest=&fact.terms[edge.to()];
  if let Some(guard)=pattern.guards_at(position).nth(n.guard_at){
   let Some(candidate)=index.get(&(guard.signature.clone(),guard.negative)).and_then(|v|v.get(n.guard_fact))else{next_fact(&mut n);state.queue.push_front(n);continue;};
   if bind(guard,candidate,&anchored(&n.term,dest)).is_some(){n.guard_at+=1;n.guard_fact=0;}else{n.guard_fact+=1;}state.queue.push_front(n);continue;
  }
  let from=n.term.clone();let to=dest.clone();let previous_at=n.at;let repeats=n.repeats+usize::from(repeated);next_fact(&mut n);state.queue.push_front(n);
  if state.seen.insert((to.clone(),next)){if record_path{state.parents.push(Parent{term:to.clone(),at:next,previous_at,edge:Traversal{position,from,to:to.clone()}});}state.queue.push_back(MatchNode{term:to,at:next,repeats,transition:0,fact_at:0,guard_at:0,guard_fact:0});}
 }Ok(Some(None))
}
pub(super) fn matches(body:&RuleBody,index:&BTreeMap<(Signature,bool),Vec<Ground>>,initial:&BTreeMap<usize,String>,budget:&mut Budget<'_>)->Result<Option<bool>,String>{
 let Some(r)=&body.recurrence else{return Ok(Some(false));};let Some(a)=initial.get(&0)else{return Ok(Some(false));};let Some(b)=initial.get(&1)else{return Ok(Some(false));};
 Ok(resume_match(r,index,b,&mut start_match(a),false,budget)?.map(|v|v.is_some()))
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Trial{pattern:Recurrence,at:usize,matcher:Option<Matcher>,counts:Vec<(usize,usize)>,positive_path:Option<(usize,Vec<Traversal>)>,negative_path:Option<(usize,Vec<Traversal>)>}
#[derive(Clone,Debug,Serialize,Deserialize)]struct GuardExpansion{pattern:Recurrence,positive:usize,positive_path:Vec<Traversal>,negative:usize,negative_path:Vec<Traversal>,step_at:usize,fact_at:usize}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct State{basis:String,seed_at:usize,shortest:Option<Shortest>,path:Option<Vec<Edge>>,motif_at:usize,motif_width:usize,#[serde(default)] motif_end:usize,candidates:BTreeSet<Recurrence>,agenda:VecDeque<Recurrence>,tested:usize,trial_at:usize,trial:Option<Trial>,guard_expansion:Option<GuardExpansion>,guarded_compared:usize,guards_admitted:usize,guard_evidence:BTreeMap<String,Vec<Value>>,best_cost:Option<(usize,usize)>,best:Vec<(Recurrence,Vec<(usize,usize)>)>,phase:String}
pub(super) struct Discovery{pub body:Option<RuleBody>,pub checkpoint:Value,pub disposition:Value,pub complete:bool}
const SCHEMA:&str="asterion.control.renewable-source-recurrence/2";
const LEGACY_SCHEMA:&str="asterion.control.renewable-source-recurrence/1";
fn report(s:&State,complete:bool)->Value{json!({"actualFitSourceCaseBasis":s.basis,"actualRecurrentSourcePathSeedsProcessed":s.seed_at,"actualRecurrentMotifsDiscovered":s.candidates.len(),"actualRecurrentMotifsCompared":s.tested,"actualGuardedRecurrentCandidatesCompared":s.guarded_compared,"actualOriginalContrastiveTransitionGuardsAdmitted":s.guards_admitted,"actualSearchComplete":complete,"actualCandidateSelectedOnlyByUniqueFitStructure":complete&&s.best.len()==1,"actualFitCompetingRecurrentWitnessesRetained":s.best.len(),"actualIndependentOutcomeLabelsUsedToSelectCandidate":false,"actualOriginalShortestSourcePathMotifSearch":true,"actualDiscoveryDisposition":if complete{"recurrent-source-motif-search-complete"}else{"recurrent-source-work-frontier"},"externalEffectsAuthorized":false})}
fn pending(s:&State,memory:u64)->Result<Discovery,String>{let b=serde_json::to_value(s).map_err(|e|e.to_string())?;let bytes=extent(&b)?.saturating_mul(3);let mut disposition=report(s,false);let retained=bytes<=memory;disposition["actualRenewableFrontierRetained"]=json!(retained);if !retained{disposition["actualDiscoveryDisposition"]=json!("memory-frontier");disposition["actualMinimumFrontierMemoryBytes"]=json!(bytes);}
 Ok(Discovery{body:None,checkpoint:if retained{json!({"schema":SCHEMA,"digest":key("control.meaning.source-recurrence-frontier",&b)?,"body":b})}else{Value::Null},disposition,complete:false})}
pub(super) fn pending_schema(v:&Value)->bool{v["schema"]==SCHEMA||v["schema"]==LEGACY_SCHEMA}
pub(super) const FINITE_FALLBACK:&str="asterion.control.source-recurrence-finite-fallback/1";
fn original_guard(pattern:&Recurrence,step:&Traversal,ground:&Ground,head:&Pattern)->Option<TransitionGuard>{
 if step.from==step.to||ground.terms.len()!=ground.signature.roles.len(){return None;}
 let edge=pattern.edges().nth(step.position)?;
 if edge.accepts(ground)&&ground.terms[edge.from()]==step.from&&ground.terms[edge.to()]==step.to{return None;}
 let mut variables=BTreeMap::from([(step.from.clone(),0usize),(step.to.clone(),1usize)]);let mut next=2usize;
 let slots=ground.terms.iter().map(|term|*variables.entry(term.clone()).or_insert_with(||{let n=next;next+=1;n})).collect::<Vec<_>>();
 let guard=TransitionGuard{at:step.position,pattern:Pattern{signature:ground.signature.clone(),slots,negative:ground.negative}};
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
 let guard=original_guard(&expansion.pattern,step,ground,head);
 if let Some(guard)=guard{
  let related=expansion.negative_path.iter().filter(|n|n.position==guard.at).collect::<Vec<_>>();let candidates=negative.index.get(&(guard.pattern.signature.clone(),guard.pattern.negative));
  let work=(related.len()as u64).saturating_mul(candidates.map_or(1,|r|r.len().max(1))as u64).saturating_mul(guard.pattern.slots.len().max(1)as u64).max(1);
  if !budget.charge(work)?{s.guard_expansion=Some(expansion);return Ok(false);}
  let excludes=related.iter().any(|n|!candidates.into_iter().flatten().any(|g|bind(&guard.pattern,g,&anchored(&n.from,&n.to)).is_some()));
  if excludes{let mut candidate=expansion.pattern.clone();let guard_pin=key("control.meaning.source-recurrence-transition-guard",&guard)?;candidate.guards.push(guard);candidate.guards.sort();candidate.guards.dedup();let cost=(candidate.width().saturating_add(candidate.guards.len()),candidate.cycle.len());if s.best_cost.is_none_or(|old|cost<=old)&&candidate.body(head.clone()).is_some()&&s.candidates.insert(candidate.clone()){
    let parent=key("control.meaning.source-recurrence-pattern",&expansion.pattern)?;let id=key("control.meaning.source-recurrence-pattern",&candidate)?;let mut proof=s.guard_evidence.get(&parent).cloned().unwrap_or_default();
    proof.push(json!({"actualAcquiredTransitionGuardDigest":guard_pin,"actualParentRecurrentPatternDigest":parent,"actualOriginalFitPositiveCaseDigest":outcome_seal(positive)?.digest,"actualOriginalFitExplicitContraryCaseDigest":outcome_seal(negative)?.digest,"actualOriginalPositivePathWitnessDigest":key("control.meaning.source-recurrence-guard-positive-path",&expansion.positive_path)?,"actualOriginalWrongConditionalPathDigest":key("control.meaning.source-recurrence-guard-contrary-path",&expansion.negative_path)?,"actualOriginalSignedGuardFactDigest":key("control.meaning.source-recurrence-original-guard-fact",ground)?,"actualOriginalWrongPathNoLongerAdmittedByNewGuard":true,"absentGuardNotAssertedFalse":true,"historicalValuesRetained":false}));s.guard_evidence.insert(id,proof);
    s.guards_admitted+=1;s.agenda.push_back(candidate);}}
 }
 expansion.fact_at+=1;s.guard_expansion=Some(expansion);Ok(true)
}
pub(super) fn derive(fit:&[&Outcome<'_>],polarity:bool,prior:&Value,memory:u64,budget:&mut Budget<'_>)->Result<Discovery,String>{
 let basis=key("control.meaning.source-recurrence-fit",&json!([polarity,seals(fit)?]))?;
 let positive=fit.iter().enumerate().filter(|(_,r)|r.fact.negative==polarity&&r.fact.terms.len()==2&&r.fact.terms[0]!=r.fact.terms[1]).map(|(i,_)|i).collect::<Vec<_>>();
 let mut s=if prior["schema"]==SCHEMA&&prior["body"]["basis"]==basis{if prior["digest"]!=key("control.meaning.source-recurrence-frontier",&prior["body"])?{return Err("E_INTEGRITY: original recurrent motif frontier changed".into());}serde_json::from_value::<State>(prior["body"].clone()).map_err(|e|e.to_string())?}else{State{basis,seed_at:0,shortest:None,path:None,motif_at:0,motif_width:1,motif_end:0,candidates:BTreeSet::new(),agenda:VecDeque::new(),tested:0,trial_at:0,trial:None,guard_expansion:None,guarded_compared:0,guards_admitted:0,guard_evidence:BTreeMap::new(),best_cost:None,best:vec![],phase:"paths".into()}};
 let head=Pattern{signature:fit.first().map(|r|r.fact.signature.clone()).unwrap_or(Signature{predicate:String::new(),roles:vec![]}),slots:vec![0,1],negative:polarity};
 if head.signature.roles.len()!=2||positive.len()<2{return Ok(Discovery{body:None,checkpoint:Value::Null,disposition:report(&s,true),complete:true});}
 if s.seed_at>positive.len()||s.trial_at>s.candidates.len()||!matches!(s.phase.as_str(),"paths"|"trials"){return Err("E_INTEGRITY: original recurrent motif cursor bounds".into());}
 let mut quantum=0usize;loop{
  stopped(budget.cancel)?;quantum+=1;if quantum%32==0&&extent(&s)?.saturating_mul(3)>memory{return pending(&s,memory);}if !budget.charge(1)?{return pending(&s,memory);}
  if s.phase=="paths"{
   let Some(&seed)=positive.get(s.seed_at)else{s.phase="trials".into();s.agenda.extend(s.candidates.iter().cloned());continue;};let row=fit[seed];
   if s.path.is_none(){let mut cursor=s.shortest.take().unwrap_or_else(||Shortest{queue:VecDeque::from([WalkNode{term:row.fact.terms[0].clone(),path:vec![],next:0}]),seen:BTreeSet::from([row.fact.terms[0].clone()])});
    match shortest(row,&mut cursor,budget)?{None=>{s.shortest=Some(cursor);return pending(&s,memory);},Some(None)=>{s.seed_at+=1;continue;},Some(Some(path))=>{s.path=Some(path);s.motif_at=0;s.motif_width=1;s.motif_end=0;}}
   }
   let path=s.path.as_ref().unwrap();
   if s.motif_at>=path.len(){s.path=None;s.seed_at+=1;continue;}
   let start=s.motif_at;let width=s.motif_width;if width>(path.len()-start)/2{s.motif_at+=1;s.motif_width=1;s.motif_end=0;continue;}
   let mut end=s.motif_end.max(start+width);while end+width<=path.len()&&path[start..start+width]==path[end..end+width]{if !budget.charge(width as u64)?{s.motif_end=end;return pending(&s,memory);}end+=width;}
   s.motif_width+=1;s.motif_end=0;if end-start>=width*2{let r=Recurrence{prefix:path[..start].to_vec(),cycle:path[start..start+width].to_vec(),suffix:path[end..].to_vec(),guards:vec![]};if r.body(head.clone()).is_some(){s.candidates.insert(r);}}continue;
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
   let row=fit[trial.at];if row.fact.terms.len()!=2{s.tested+=1;continue;}
   let mut m=trial.matcher.take().unwrap_or_else(||start_match(&row.fact.terms[0]));let matched=resume_match(&trial.pattern,&row.index,&row.fact.terms[1],&mut m,true,budget)?;
   let Some(found)=matched else{trial.matcher=Some(m);s.trial=Some(trial);return pending(&s,memory);};
   if row.fact.negative==polarity{
    let Some(found)=found else{s.tested+=1;s.guarded_compared+=usize::from(!trial.pattern.guards.is_empty());continue;};trial.counts.push((trial.at,found.repeats));if trial.positive_path.is_none(){trial.positive_path=Some((trial.at,found.path));}
   }else if let Some(found)=found{if trial.negative_path.is_none(){trial.negative_path=Some((trial.at,found.path));}}
   trial.at+=1;s.trial=Some(trial);continue;
  }
  let Some(pattern)=s.agenda.pop_front()else{
   let mut disposition=report(&s,true);let body=if let [(p,counts)]=s.best.as_slice(){let witnesses=counts.iter().map(|(i,n)|Ok(json!({"actualOriginalFitCaseDigest":outcome_seal(fit[*i])?.digest,"actualObservedRepeatExtent":n}))).collect::<Result<Vec<_>,String>>()?;disposition["actualFitOnlyRecurrentWitnesses"]=json!(witnesses);disposition["actualSelectedOriginalTransitionGuardCount"]=json!(p.guards.len());disposition["actualSignedFitContraryPathDirectedGuardConstruction"]=json!(!p.guards.is_empty());if !p.guards.is_empty(){let id=key("control.meaning.source-recurrence-pattern",p)?;disposition["actualFitTransitionGuardConstructionWitnesses"]=json!(s.guard_evidence.get(&id).cloned().unwrap_or_default());}p.body(head.clone())}else{None};
   return Ok(Discovery{body,checkpoint:Value::Null,disposition,complete:true});
  };
  s.trial_at+=1;s.trial=Some(Trial{pattern,at:0,matcher:None,counts:vec![],positive_path:None,negative_path:None});
 }
}
/// Qualification is a separate original held computation. The frozen
/// recurrence must cover every positive, abstain on every explicit
/// negative, and execute at an extent not previously witnessed in fit.
#[derive(Clone,Debug,Serialize,Deserialize)]struct HeldCursor{basis:String,at:usize,matcher:Option<Matcher>,positive:BTreeSet<String>,unseen:Vec<Value>,#[serde(default)] checking_unguarded:bool,#[serde(default)] ablations:Vec<Value>}
pub(super) struct HeldResult{pub qualification:Option<Value>,pub cursor:Value,pub complete:bool,pub disposition:Value}
pub(super) fn qualify_held(body:&RuleBody,held:&[&Outcome<'_>],construction:&Value,prior:&Value,memory:u64,budget:&mut Budget<'_>)->Result<HeldResult,String>{
 let Some(pattern)=&body.recurrence else{return Ok(HeldResult{qualification:None,cursor:Value::Null,complete:true,disposition:Value::Null});};
 let fit=construction["actualFitOnlyRecurrentWitnesses"].as_array().into_iter().flatten().filter_map(|r|r["actualObservedRepeatExtent"].as_u64()).collect::<BTreeSet<_>>();
 let basis=key("control.meaning.frozen-recurrence-held-scope",&json!([body,seals(held)?,fit]))?;let mut s=if prior["basis"]==basis{serde_json::from_value::<HeldCursor>(prior.clone()).map_err(|e|e.to_string())?}else{HeldCursor{basis,at:0,matcher:None,positive:BTreeSet::new(),unseen:vec![],checking_unguarded:false,ablations:vec![]}};
 if fit.len()<2||s.at>held.len(){return Ok(HeldResult{qualification:None,cursor:Value::Null,complete:true,disposition:json!({"actualIndependentRecurrentQualificationInvalidExtent":true})});}
 let mut rejected=Value::Null;while let Some(row)=held.get(s.at){
  if row.fact.terms.len()!=2{rejected=json!({"actualIndependentOriginalHeldCaseUnexpectedRoleExtent":outcome_seal(row)?.digest});break;}
  let plain=pattern.without_guards();let tested=if s.checking_unguarded{&plain}else{pattern};
  let mut m=s.matcher.take().unwrap_or_else(||start_match(&row.fact.terms[0]));let Some(found)=resume_match(tested,&row.index,&row.fact.terms[1],&mut m,false,budget)?else{s.matcher=Some(m);let cursor=json!(s);let bytes=extent(&cursor)?.saturating_mul(3);return Ok(HeldResult{qualification:None,cursor:if bytes<=memory{cursor}else{Value::Null},complete:false,disposition:json!({"actualIndependentHeldRecurrenceComparisonPending":true,"actualOriginalHeldFrontierRetained":bytes<=memory,"actualMinimumFrontierMemoryBytes":bytes})});};
  let expected=row.fact.negative==body.head.negative;
  if s.checking_unguarded{
   // A negative original outcome already rejected the guarded law's
   // applicability; dropping the entire acquired context must now restore
   // a real wrong conditional derivation, on this independent source.
   if expected{return Err("E_INTEGRITY: recurrent guard ablation cannot inspect a positive case".into());}
   if let Some(path)=found{s.ablations.push(json!({"actualOriginalHeldExplicitContraryCaseDigest":outcome_seal(row)?.digest,"actualUnguardedWrongApplicationRestored":true,"actualUnguardedRepeatExtent":path.repeats,"actualGuardedApplication":false}));}
   s.checking_unguarded=false;s.at+=1;continue;
  }
  if found.is_some()!=expected{rejected=json!({"actualIndependentHeldCounterexampleCaseDigest":outcome_seal(row)?.digest,"actualPredictedConditionalApplication":found.is_some(),"actualOriginalExplicitOutcomeSupportsApplication":expected});break;}
  if let Some(path)=found{let id=outcome_seal(row)?.digest;s.positive.insert(id.clone());if !fit.contains(&(path.repeats as u64)){s.unseen.push(json!({"actualOriginalHeldCaseDigest":id,"actualIndependentlyObservedRepeatExtent":path.repeats}));}}
  if !expected&&!pattern.guards.is_empty(){s.checking_unguarded=true;continue;}s.at+=1;
 }
 let guard_necessary=pattern.guards.is_empty()||!s.ablations.is_empty();
 let qualification=if rejected.is_null()&&!s.unseen.is_empty()&&guard_necessary{Some(json!({"actualEveryFrozenBranchIndependentlyObservedInDiscriminatingHeldContext":true,"actualOriginalHeldBranchWitnesses":[s.positive],"actualCandidateChoiceFrozenBeforeIndependentOutcomes":true,"actualOriginalHeldRecurrentExtentWitnesses":s.unseen,"actualNewRepeatExtentNotObservedInFit":true,"actualOriginalHeldTransitionGuardNecessityWitnesses":s.ablations,"actualIndependentWholeTransitionGuardNecessityEstablished":!pattern.guards.is_empty(),"sourceTruthEstablished":false,"externalEffectsAuthorized":false}))}else{None};
 Ok(HeldResult{qualification,cursor:Value::Null,complete:true,disposition:if rejected.is_null(){json!({"actualIndependentHeldExtentOutsideFitObserved":!s.unseen.is_empty(),"actualIndependentOriginalGuardAblationRequirementSatisfied":guard_necessary})}else{rejected}})
}
pub(super) fn valid_evidence(rule:&Rule)->bool{
 if rule.body.recurrence.is_none(){return true;}let Some(e)=&rule.induction_evidence else{return false;};let fit=&e["body"]["actualFitOnlyConstruction"]["actualFitOnlyRecurrentWitnesses"];let held=&e["body"]["actualIndependentHeldBranchQualification"];let Some(rows)=fit.as_array()else{return false;};
 let observed=rows.iter().filter_map(|r|Some((rule.fit.iter().find(|f|r["actualOriginalFitCaseDigest"]==f.digest&&f.negative==rule.body.head.negative)?,r["actualObservedRepeatExtent"].as_u64().filter(|n|*n>0)?))).collect::<Vec<_>>();if observed.len()!=rows.len()||!observed.iter().enumerate().any(|(i,(a,x))|observed.iter().skip(i+1).any(|(b,y)|x!=y&&independent(&a.lineage,&b.lineage))){return false;}let extents=observed.iter().map(|(_,n)|*n).collect::<BTreeSet<_>>();
 let guard_count=rule.body.recurrence.as_ref().map_or(0,|p|p.guards.len());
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
fn merge_proof(current:&mut Derivation,ground:&Ground,proof:&Derivation){current.expressions.extend(proof.expressions.iter().cloned());current.pins.extend(proof.pins.iter().cloned());current.rules.extend(proof.rules.iter().cloned());current.depth=current.depth.max(proof.depth);current.premises.insert(ground.clone());current.premises.extend(proof.premises.iter().cloned());}
fn actual_guard_proof<'a>(guard:&Pattern,index:&'a BTreeMap<(Signature,bool),Vec<(Ground,Derivation)>>,from:&str,to:&str,budget:&mut Budget<'_>)->Result<Option<(&'a Ground,&'a Derivation)>,String>{
 let initial=anchored(from,to);let mut best:Option<(&Ground,&Derivation)>=None;
 for (g,w)in index.get(&(guard.signature.clone(),guard.negative)).into_iter().flatten(){if !budget.charge(1)?{return Ok(None);}if bind(guard,g,&initial).is_some()&&best.is_none_or(|(_,old)|choose_witness(old,w)){best=Some((g,w));}}
 Ok(best)
}
/// Execute the actual learned automaton in the ordinary shared proof
/// closure. Every traversed signed premise and inherited derivation is
/// retained in the current conditional source proof.
pub(super) fn apply(rule:&Rule,index:&BTreeMap<(Signature,bool),Vec<(Ground,Derivation)>>,budget:&mut Budget<'_>)->Result<Vec<(Ground,Derivation)>,String>{
 let Some(r)=&rule.body.recurrence else{return Ok(vec![]);};let Some(first)=r.edges().next()else{return Ok(vec![]);};let mut starts=BTreeSet::new();for (g,_)in index.get(&(first.signature.clone(),first.negative)).into_iter().flatten(){if !budget.charge(1)?{return Ok(vec![]);}if first.accepts(g){starts.insert(g.terms[first.from()].clone());}}
 let mut result=BTreeMap::<Ground,Derivation>::new();for start in starts{let empty=Derivation{expressions:BTreeSet::new(),pins:BTreeSet::new(),rules:BTreeSet::new(),depth:0,premises:BTreeSet::new()};let mut agenda=VecDeque::from([(start.clone(),0usize,empty)]);let mut seen=BTreeSet::from([(start.clone(),0usize)]);
  while let Some((term,at,w))=agenda.pop_front(){if !budget.charge(1)?{return Ok(vec![]);}if at==r.width(){let g=Ground{signature:rule.body.head.signature.clone(),terms:vec![start.clone(),term.clone()],negative:rule.body.head.negative};let mut proof=w.clone();proof.rules.insert(rule.identity.clone());proof.depth+=1;if result.get(&g).is_none_or(|old|choose_witness(old,&proof)){result.insert(g,proof);}}
   for(edge,position,next,_)in r.transitions(at){'source_edges:for (g,proof)in index.get(&(edge.signature.clone(),edge.negative)).into_iter().flatten(){if !budget.charge(1)?{return Ok(vec![]);}if !edge.accepts(g)||g.terms[edge.from()]!=term{continue;}let dest=g.terms[edge.to()].clone();if seen.contains(&(dest.clone(),next)){continue;}let mut current=w.clone();merge_proof(&mut current,g,proof);
     for guard in r.guards_at(position){let Some((premise,witness))=actual_guard_proof(guard,index,&term,&dest,budget)?else{if budget.exhausted{return Ok(vec![]);}continue 'source_edges;};merge_proof(&mut current,premise,witness);}
     seen.insert((dest.clone(),next));agenda.push_back((dest,next,current));}}
  }
 }Ok(result.into_iter().collect())
}
