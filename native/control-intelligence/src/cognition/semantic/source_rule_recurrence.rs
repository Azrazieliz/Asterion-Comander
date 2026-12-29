//! Learn an executable variable-length relational path language from actual
//! independent source graphs. A recurrent motif is discovered from original
//! positive path witnesses, not a predicate vocabulary. Explicit contrary
//! labels challenge it. Independent held evidence must exercise a genuinely
//! unseen repeat extent before a recurrent rule can enter common cognition.
use super::*;
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Edge{signature:Signature,negative:bool,reverse:bool}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
pub(super) struct Recurrence{prefix:Vec<Edge>,cycle:Vec<Edge>,suffix:Vec<Edge>}
impl Edge{
 fn from(&self)->usize{usize::from(self.reverse)}
 fn to(&self)->usize{1-self.from()}
 fn accepts(&self,g:&Ground)->bool{g.signature==self.signature&&g.negative==self.negative&&g.terms.len()==2}
}
impl Recurrence{
 fn width(&self)->usize{self.prefix.len()+self.cycle.len()+self.suffix.len()}
 fn boundary(&self)->usize{self.prefix.len()+self.cycle.len()}
 fn edges(&self)->impl Iterator<Item=&Edge>{self.prefix.iter().chain(&self.cycle).chain(&self.suffix)}
 fn transitions(&self,at:usize)->Vec<(&Edge,usize,bool)>{
  let mut out=Vec::new();if let Some(edge)=self.edges().nth(at){out.push((edge,at+1,at==self.prefix.len()));}
  if at==self.boundary(){if let Some(edge)=self.cycle.first(){out.push((edge,self.prefix.len()+1,true));}}out
 }
 fn body(&self,head:Pattern)->Option<RuleBody>{
  if self.cycle.is_empty()||head.signature.roles.len()!=2||head.slots!=vec![0,1]{return None;}
  let mut role=head.signature.roles[0].as_str();let mut body=Vec::new();let mut from=0usize;
  for(i,e)in self.edges().enumerate(){if e.signature.roles.len()!=2||e.signature==head.signature||e.signature.roles[e.from()]!=role{return None;}
   let to=if i+1==self.width(){1}else{i+2};let mut slots=vec![0;2];slots[e.from()]=from;slots[e.to()]=to;body.push(Pattern{signature:e.signature.clone(),slots,negative:e.negative});from=to;role=e.signature.roles[e.to()].as_str();
  }
  if role!=head.signature.roles[1]||self.cycle.first()?.signature.roles[self.cycle.first()?.from()]!=self.cycle.last()?.signature.roles[self.cycle.last()?.to()]{return None;}
  Some(RuleBody{head,body,alternatives:vec![],recurrence:Some(self.clone())})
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
#[derive(Clone,Debug,Serialize,Deserialize)]struct MatchNode{term:String,at:usize,repeats:usize,transition:usize,fact_at:usize}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Matcher{queue:VecDeque<MatchNode>,seen:BTreeSet<(String,usize)>}
fn start_match(start:&str)->Matcher{Matcher{queue:VecDeque::from([MatchNode{term:start.into(),at:0,repeats:0,transition:0,fact_at:0}]),seen:BTreeSet::from([(start.into(),0)])}}
/// Product graph reachability is finite in actual source term identity and
/// automaton state. Repetition never imposes a developer-chosen path depth.
fn resume_match(pattern:&Recurrence,index:&BTreeMap<(Signature,bool),Vec<Ground>>,target:&str,state:&mut Matcher,budget:&mut Budget<'_>)->Result<Option<Option<usize>>,String>{
 while let Some(mut n)=state.queue.pop_front(){if !budget.charge(1)?{state.queue.push_front(n);return Ok(None);}
  if n.at==pattern.width()&&n.term==target{return Ok(Some(Some(n.repeats)));}
  let transitions=pattern.transitions(n.at);let Some((edge,next,repeated))=transitions.get(n.transition).copied()else{continue;};
  let Some(fact)=index.get(&(edge.signature.clone(),edge.negative)).and_then(|v|v.get(n.fact_at))else{n.transition+=1;n.fact_at=0;state.queue.push_front(n);continue;};
  n.fact_at+=1;let next_node=if edge.accepts(fact)&&fact.terms[edge.from()]==n.term{Some((fact.terms[edge.to()].clone(),n.repeats+usize::from(repeated)))}else{None};state.queue.push_front(n);
  if let Some((term,repeats))=next_node{if state.seen.insert((term.clone(),next)){state.queue.push_back(MatchNode{term,at:next,repeats,transition:0,fact_at:0});}}
 }Ok(Some(None))
}
pub(super) fn matches(body:&RuleBody,index:&BTreeMap<(Signature,bool),Vec<Ground>>,initial:&BTreeMap<usize,String>,budget:&mut Budget<'_>)->Result<Option<bool>,String>{
 let Some(r)=&body.recurrence else{return Ok(Some(false));};let Some(a)=initial.get(&0)else{return Ok(Some(false));};let Some(b)=initial.get(&1)else{return Ok(Some(false));};
 Ok(resume_match(r,index,b,&mut start_match(a),budget)?.map(|v|v.is_some()))
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Trial{pattern:Recurrence,at:usize,matcher:Option<Matcher>,counts:Vec<(usize,usize)>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct State{basis:String,seed_at:usize,shortest:Option<Shortest>,path:Option<Vec<Edge>>,motif_at:usize,motif_width:usize,#[serde(default)] motif_end:usize,candidates:BTreeSet<Recurrence>,tested:usize,trial_at:usize,trial:Option<Trial>,best_cost:Option<(usize,usize)>,best:Vec<(Recurrence,Vec<(usize,usize)>)>,phase:String}
pub(super) struct Discovery{pub body:Option<RuleBody>,pub checkpoint:Value,pub disposition:Value,pub complete:bool}
const SCHEMA:&str="asterion.control.renewable-source-recurrence/1";
fn report(s:&State,complete:bool)->Value{json!({"actualFitSourceCaseBasis":s.basis,"actualRecurrentSourcePathSeedsProcessed":s.seed_at,"actualRecurrentMotifsDiscovered":s.candidates.len(),"actualRecurrentMotifsCompared":s.tested,"actualSearchComplete":complete,"actualCandidateSelectedOnlyByUniqueFitStructure":complete&&s.best.len()==1,"actualFitCompetingRecurrentWitnessesRetained":s.best.len(),"actualIndependentOutcomeLabelsUsedToSelectCandidate":false,"actualOriginalShortestSourcePathMotifSearch":true,"actualDiscoveryDisposition":if complete{"recurrent-source-motif-search-complete"}else{"recurrent-source-work-frontier"},"externalEffectsAuthorized":false})}
fn pending(s:&State,memory:u64)->Result<Discovery,String>{let b=serde_json::to_value(s).map_err(|e|e.to_string())?;let bytes=extent(&b)?.saturating_mul(3);let mut disposition=report(s,false);let retained=bytes<=memory;disposition["actualRenewableFrontierRetained"]=json!(retained);if !retained{disposition["actualDiscoveryDisposition"]=json!("memory-frontier");disposition["actualMinimumFrontierMemoryBytes"]=json!(bytes);}
 Ok(Discovery{body:None,checkpoint:if retained{json!({"schema":SCHEMA,"digest":key("control.meaning.source-recurrence-frontier",&b)?,"body":b})}else{Value::Null},disposition,complete:false})}
pub(super) fn pending_schema(v:&Value)->bool{v["schema"]==SCHEMA}
pub(super) const FINITE_FALLBACK:&str="asterion.control.source-recurrence-finite-fallback/1";
pub(super) fn derive(fit:&[&Outcome<'_>],polarity:bool,prior:&Value,memory:u64,budget:&mut Budget<'_>)->Result<Discovery,String>{
 let basis=key("control.meaning.source-recurrence-fit",&json!([polarity,seals(fit)?]))?;
 let positive=fit.iter().enumerate().filter(|(_,r)|r.fact.negative==polarity&&r.fact.terms.len()==2&&r.fact.terms[0]!=r.fact.terms[1]).map(|(i,_)|i).collect::<Vec<_>>();
 let mut s=if pending_schema(prior)&&prior["body"]["basis"]==basis{if prior["digest"]!=key("control.meaning.source-recurrence-frontier",&prior["body"])?{return Err("E_INTEGRITY: original recurrent motif frontier changed".into());}serde_json::from_value::<State>(prior["body"].clone()).map_err(|e|e.to_string())?}else{State{basis,seed_at:0,shortest:None,path:None,motif_at:0,motif_width:1,motif_end:0,candidates:BTreeSet::new(),tested:0,trial_at:0,trial:None,best_cost:None,best:vec![],phase:"paths".into()}};
 let head=Pattern{signature:fit.first().map(|r|r.fact.signature.clone()).unwrap_or(Signature{predicate:String::new(),roles:vec![]}),slots:vec![0,1],negative:polarity};
 if head.signature.roles.len()!=2||positive.len()<2{return Ok(Discovery{body:None,checkpoint:Value::Null,disposition:report(&s,true),complete:true});}
 if s.seed_at>positive.len()||s.trial_at>s.candidates.len()||!matches!(s.phase.as_str(),"paths"|"trials"){return Err("E_INTEGRITY: original recurrent motif cursor bounds".into());}
 let mut quantum=0usize;loop{
  stopped(budget.cancel)?;quantum+=1;if quantum%32==0&&extent(&s)?.saturating_mul(3)>memory{return pending(&s,memory);}if !budget.charge(1)?{return pending(&s,memory);}
  if s.phase=="paths"{
   let Some(&seed)=positive.get(s.seed_at)else{s.phase="trials".into();continue;};let row=fit[seed];
   if s.path.is_none(){let mut cursor=s.shortest.take().unwrap_or_else(||Shortest{queue:VecDeque::from([WalkNode{term:row.fact.terms[0].clone(),path:vec![],next:0}]),seen:BTreeSet::from([row.fact.terms[0].clone()])});
    match shortest(row,&mut cursor,budget)?{None=>{s.shortest=Some(cursor);return pending(&s,memory);},Some(None)=>{s.seed_at+=1;continue;},Some(Some(path))=>{s.path=Some(path);s.motif_at=0;s.motif_width=1;s.motif_end=0;}}
   }
   let path=s.path.as_ref().unwrap();
   if s.motif_at>=path.len(){s.path=None;s.seed_at+=1;continue;}
   let start=s.motif_at;let width=s.motif_width;if width>(path.len()-start)/2{s.motif_at+=1;s.motif_width=1;s.motif_end=0;continue;}
   let mut end=s.motif_end.max(start+width);while end+width<=path.len()&&path[start..start+width]==path[end..end+width]{if !budget.charge(width as u64)?{s.motif_end=end;return pending(&s,memory);}end+=width;}
   s.motif_width+=1;s.motif_end=0;if end-start>=width*2{let r=Recurrence{prefix:path[..start].to_vec(),cycle:path[start..start+width].to_vec(),suffix:path[end..].to_vec()};if r.body(head.clone()).is_some(){s.candidates.insert(r);}}continue;
  }
  if let Some(mut trial)=s.trial.take(){
   if trial.at==fit.len(){s.tested+=1;let varied=trial.counts.iter().enumerate().any(|(i,(a,x))|trial.counts.iter().skip(i+1).any(|(b,y)|x!=y&&independent(&fit[*a].fact.lineage,&fit[*b].fact.lineage)));
    if varied{let cost=(trial.pattern.width(),trial.pattern.cycle.len());if s.best_cost.is_none_or(|old|cost<old){s.best_cost=Some(cost);s.best.clear();}if s.best_cost==Some(cost)&&s.best.len()<2{s.best.push((trial.pattern,trial.counts));}}continue;
   }
   let row=fit[trial.at];if row.fact.terms.len()!=2{s.tested+=1;continue;}let mut m=trial.matcher.take().unwrap_or_else(||start_match(&row.fact.terms[0]));let matched=resume_match(&trial.pattern,&row.index,&row.fact.terms[1],&mut m,budget)?;
   let Some(found)=matched else{trial.matcher=Some(m);s.trial=Some(trial);return pending(&s,memory);};if found.is_some()!=(row.fact.negative==polarity){s.tested+=1;continue;}
   if let Some(n)=found{trial.counts.push((trial.at,n));}trial.at+=1;s.trial=Some(trial);continue;
  }
  let Some(pattern)=s.candidates.iter().nth(s.trial_at).cloned()else{let mut disposition=report(&s,true);let body=if let [(p,counts)]=s.best.as_slice(){let witnesses=counts.iter().map(|(i,n)|Ok(json!({"actualOriginalFitCaseDigest":outcome_seal(fit[*i])?.digest,"actualObservedRepeatExtent":n}))).collect::<Result<Vec<_>,String>>()?;disposition["actualFitOnlyRecurrentWitnesses"]=json!(witnesses);p.body(head.clone())}else{None};return Ok(Discovery{body,checkpoint:Value::Null,disposition,complete:true});};
  s.trial_at+=1;s.trial=Some(Trial{pattern,at:0,matcher:None,counts:vec![]});
 }
}
/// Qualification is a separate original held computation. The frozen
/// recurrence must cover every positive, abstain on every explicit
/// negative, and execute at an extent not previously witnessed in fit.
#[derive(Clone,Debug,Serialize,Deserialize)]struct HeldCursor{basis:String,at:usize,matcher:Option<Matcher>,positive:BTreeSet<String>,unseen:Vec<Value>}
pub(super) struct HeldResult{pub qualification:Option<Value>,pub cursor:Value,pub complete:bool,pub disposition:Value}
pub(super) fn qualify_held(body:&RuleBody,held:&[&Outcome<'_>],construction:&Value,prior:&Value,memory:u64,budget:&mut Budget<'_>)->Result<HeldResult,String>{
 let Some(pattern)=&body.recurrence else{return Ok(HeldResult{qualification:None,cursor:Value::Null,complete:true,disposition:Value::Null});};
 let fit=construction["actualFitOnlyRecurrentWitnesses"].as_array().into_iter().flatten().filter_map(|r|r["actualObservedRepeatExtent"].as_u64()).collect::<BTreeSet<_>>();
 let basis=key("control.meaning.frozen-recurrence-held-scope",&json!([body,seals(held)?,fit]))?;let mut s=if prior["basis"]==basis{serde_json::from_value::<HeldCursor>(prior.clone()).map_err(|e|e.to_string())?}else{HeldCursor{basis,at:0,matcher:None,positive:BTreeSet::new(),unseen:vec![]}};
 if fit.len()<2||s.at>held.len(){return Ok(HeldResult{qualification:None,cursor:Value::Null,complete:true,disposition:json!({"actualIndependentRecurrentQualificationInvalidExtent":true})});}
 let mut rejected=Value::Null;while let Some(row)=held.get(s.at){
  if row.fact.terms.len()!=2{rejected=json!({"actualIndependentOriginalHeldCaseUnexpectedRoleExtent":outcome_seal(row)?.digest});break;}
  let mut m=s.matcher.take().unwrap_or_else(||start_match(&row.fact.terms[0]));let Some(found)=resume_match(pattern,&row.index,&row.fact.terms[1],&mut m,budget)?else{s.matcher=Some(m);let cursor=json!(s);let bytes=extent(&cursor)?.saturating_mul(3);return Ok(HeldResult{qualification:None,cursor:if bytes<=memory{cursor}else{Value::Null},complete:false,disposition:json!({"actualIndependentHeldRecurrenceComparisonPending":true,"actualOriginalHeldFrontierRetained":bytes<=memory,"actualMinimumFrontierMemoryBytes":bytes})});};
  let expected=row.fact.negative==body.head.negative;if found.is_some()!=expected{rejected=json!({"actualIndependentHeldCounterexampleCaseDigest":outcome_seal(row)?.digest,"actualPredictedConditionalApplication":found.is_some(),"actualOriginalExplicitOutcomeSupportsApplication":expected});break;}
  if let Some(n)=found{let id=outcome_seal(row)?.digest;s.positive.insert(id.clone());if !fit.contains(&(n as u64)){s.unseen.push(json!({"actualOriginalHeldCaseDigest":id,"actualIndependentlyObservedRepeatExtent":n}));}}s.at+=1;
 }
 let qualification=if rejected.is_null()&&!s.unseen.is_empty(){Some(json!({"actualEveryFrozenBranchIndependentlyObservedInDiscriminatingHeldContext":true,"actualOriginalHeldBranchWitnesses":[s.positive],"actualCandidateChoiceFrozenBeforeIndependentOutcomes":true,"actualOriginalHeldRecurrentExtentWitnesses":s.unseen,"actualNewRepeatExtentNotObservedInFit":true,"sourceTruthEstablished":false,"externalEffectsAuthorized":false}))}else{None};
 Ok(HeldResult{qualification,cursor:Value::Null,complete:true,disposition:if rejected.is_null(){json!({"actualIndependentHeldExtentOutsideFitObserved":!s.unseen.is_empty()})}else{rejected}})
}
pub(super) fn valid_evidence(rule:&Rule)->bool{
 if rule.body.recurrence.is_none(){return true;}let Some(e)=&rule.induction_evidence else{return false;};let fit=&e["body"]["actualFitOnlyConstruction"]["actualFitOnlyRecurrentWitnesses"];let held=&e["body"]["actualIndependentHeldBranchQualification"];let Some(rows)=fit.as_array()else{return false;};
 let observed=rows.iter().filter_map(|r|Some((rule.fit.iter().find(|f|r["actualOriginalFitCaseDigest"]==f.digest&&f.negative==rule.body.head.negative)?,r["actualObservedRepeatExtent"].as_u64().filter(|n|*n>0)?))).collect::<Vec<_>>();if observed.len()!=rows.len()||!observed.iter().enumerate().any(|(i,(a,x))|observed.iter().skip(i+1).any(|(b,y)|x!=y&&independent(&a.lineage,&b.lineage))){return false;}let extents=observed.iter().map(|(_,n)|*n).collect::<BTreeSet<_>>();
 held["actualNewRepeatExtentNotObservedInFit"]==true&&held["actualOriginalHeldRecurrentExtentWitnesses"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(|r|r["actualIndependentlyObservedRepeatExtent"].as_u64().is_some_and(|n|!extents.contains(&n))&&rule.qualification.iter().any(|f|r["actualOriginalHeldCaseDigest"]==f.digest&&f.negative==rule.body.head.negative)))
}
/// Execute the actual learned automaton in the ordinary shared proof
/// closure. Every traversed signed premise and inherited derivation is
/// retained in the current conditional source proof.
pub(super) fn apply(rule:&Rule,index:&BTreeMap<(Signature,bool),Vec<(Ground,Derivation)>>,budget:&mut Budget<'_>)->Result<Vec<(Ground,Derivation)>,String>{
 let Some(r)=&rule.body.recurrence else{return Ok(vec![]);};let Some(first)=r.edges().next()else{return Ok(vec![]);};let mut starts=BTreeSet::new();for (g,_)in index.get(&(first.signature.clone(),first.negative)).into_iter().flatten(){if !budget.charge(1)?{return Ok(vec![]);}if first.accepts(g){starts.insert(g.terms[first.from()].clone());}}
 let mut result=BTreeMap::<Ground,Derivation>::new();for start in starts{let empty=Derivation{expressions:BTreeSet::new(),pins:BTreeSet::new(),rules:BTreeSet::new(),depth:0,premises:BTreeSet::new()};let mut agenda=VecDeque::from([(start.clone(),0usize,empty)]);let mut seen=BTreeSet::from([(start.clone(),0usize)]);
  while let Some((term,at,w))=agenda.pop_front(){if !budget.charge(1)?{return Ok(vec![]);}if at==r.width(){let g=Ground{signature:rule.body.head.signature.clone(),terms:vec![start.clone(),term.clone()],negative:rule.body.head.negative};let mut proof=w.clone();proof.rules.insert(rule.identity.clone());proof.depth+=1;if result.get(&g).is_none_or(|old|choose_witness(old,&proof)){result.insert(g,proof);}}
   for(edge,next,_)in r.transitions(at){for (g,proof)in index.get(&(edge.signature.clone(),edge.negative)).into_iter().flatten(){if !budget.charge(1)?{return Ok(vec![]);}if !edge.accepts(g)||g.terms[edge.from()]!=term{continue;}let dest=g.terms[edge.to()].clone();if !seen.insert((dest.clone(),next)){continue;}let mut current=w.clone();current.expressions.extend(proof.expressions.iter().cloned());current.pins.extend(proof.pins.iter().cloned());current.rules.extend(proof.rules.iter().cloned());current.depth=current.depth.max(proof.depth);current.premises.insert(g.clone());current.premises.extend(proof.premises.iter().cloned());agenda.push_back((dest,next,current));}}
  }
 }Ok(result.into_iter().collect())
}
