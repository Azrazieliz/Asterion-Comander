//! Learn an actual disjunctive relational procedure directly from original
//! positive and explicit negative outcomes, with no supplied rule. Every
//! branch is a connected, typed, range-restricted source pattern. Search is
//! fit-only and renewable; held outcomes cannot choose a candidate.
use super::*;
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Path { members:Vec<usize>,next:usize,checked:bool,dominated:bool,#[serde(default)] comparison_at:usize }
#[derive(Clone,Debug,Serialize,Deserialize)]
struct MatchFrame{at:usize,next:usize,bindings:BTreeMap<usize,String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct MatchCursor{order:Vec<usize>,agenda:Vec<MatchFrame>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Trial{body:RuleBody,case_at:usize,coverage:BTreeSet<usize>,matching:Option<MatchCursor>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Branch{body:RuleBody,coverage:BTreeSet<usize>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Cover{selected:Vec<usize>,coverage:BTreeSet<usize>,next:usize,checked:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct State{
 basis:String,seed_at:usize,seed_started:bool,queue:VecDeque<Path>,seen_paths:BTreeSet<Vec<usize>>,
 seen_patterns:BTreeSet<RuleBody>,tested:usize,trial:Option<Trial>,branches:Vec<Branch>,phase:String,
 covers:VecDeque<Cover>,seen_covers:BTreeSet<Vec<usize>>,best_cost:Option<(usize,usize)>,best:Vec<RuleBody>,optimal_count:usize,
 #[serde(default)] counted_trial:Option<source_rule_cardinality::FitTrial>,
 #[serde(default)] counted_pending:Option<source_rule_cardinality::Candidate>,
 #[serde(default)] counted_best:Vec<source_rule_cardinality::Candidate>,
 #[serde(default)] counted_cost:Option<(usize,usize)>,#[serde(default)] counted_ambiguous:bool,#[serde(default)] counted_unresolved:BTreeMap<String,Value>
}
pub(super) struct Discovery{pub body:Option<RuleBody>,pub checkpoint:Value,pub disposition:Value}
fn seal(s:&State)->Result<Value,String>{let body=serde_json::to_value(s).map_err(|e|e.to_string())?;Ok(json!({"digest":key("control.meaning.source-induction-search/1",&body)?,"body":body}))}
fn open(prior:&Value,basis:&str)->Result<Option<State>,String>{
 if prior.is_null()||prior["body"]["basis"]!=basis{return Ok(None);}if prior["digest"]!=key("control.meaning.source-induction-search/1",&prior["body"])?{return Err("E_INTEGRITY: renewable source induction frontier changed".into());}
 let s:State=serde_json::from_value(prior["body"].clone()).map_err(|e|e.to_string())?;if !matches!(s.phase.as_str(),"branches"|"cover"){return Err("E_INTEGRITY: native induction frontier phase".into());}Ok(Some(s))
}
fn start(basis:String)->State{State{basis,seed_at:0,seed_started:false,queue:VecDeque::new(),seen_paths:BTreeSet::new(),seen_patterns:BTreeSet::new(),tested:0,trial:None,branches:vec![],phase:"branches".into(),covers:VecDeque::new(),seen_covers:BTreeSet::new(),best_cost:None,best:vec![],optimal_count:0,counted_trial:None,counted_pending:None,counted_best:vec![],counted_cost:None,counted_ambiguous:false,counted_unresolved:BTreeMap::new()}}
pub(super) fn init_match(body:&RuleBody,row:&Outcome<'_>)->Option<MatchCursor>{
 let signed=Ground{negative:body.head.negative,..ground(row.fact)};let b=bind(&body.head,&signed,&BTreeMap::new())?;let mut order=(0..body.body.len()).collect::<Vec<_>>();order.sort_by_key(|i|row.index.get(&(body.body[*i].signature.clone(),body.body[*i].negative)).map_or(0,Vec::len));
 Some(MatchCursor{order,agenda:vec![MatchFrame{at:0,next:0,bindings:b}]})
}
pub(super) fn next_match(body:&RuleBody,row:&Outcome<'_>,state:&mut MatchCursor,budget:&mut Budget<'_>)->Result<Option<bool>,String>{
 while let Some(mut f)=state.agenda.pop(){if !budget.charge(1)?{state.agenda.push(f);return Ok(None);}if f.at==state.order.len(){return Ok(Some(true));}
  let idx=*state.order.get(f.at).ok_or("E_INTEGRITY: source induction premise order")?;let p=body.body.get(idx).ok_or("E_INTEGRITY: source induction premise index")?;
  let Some(candidate)=row.index.get(&(p.signature.clone(),p.negative)).and_then(|v|v.get(f.next))else{continue;};
  f.next+=1;let binding=bind(p,candidate,&f.bindings);let at=f.at+1;state.agenda.push(f);if let Some(b)=binding{state.agenda.push(MatchFrame{at,next:0,bindings:b});}
 }Ok(Some(false))
}
/// Compare anonymous graph programs modulo internal variable names.
/// Source-specific term-order/hash changes cannot manufacture a second
/// competing explanation or hide a real structural ambiguity.
pub(super) fn alpha_branch(a:&RuleBody,b:&RuleBody,budget:&mut Budget<'_>)->Result<Option<bool>,String>{
 if a.head!=b.head||a.body.len()!=b.body.len(){return Ok(Some(false));}
 let head=a.head.slots.iter().copied().collect::<BTreeSet<_>>();let base=head.iter().map(|i|(*i,*i)).collect::<BTreeMap<_,_>>();
 let mut order=(0..a.body.len()).collect::<Vec<_>>();order.sort_by_key(|i|b.body.iter().filter(|p|p.signature==a.body[*i].signature&&p.negative==a.body[*i].negative).count());
 let mut agenda=vec![(0usize,base.clone(),base,BTreeSet::<usize>::new())];
 while let Some((at,map,back,used))=agenda.pop(){if !budget.charge(1)?{return Ok(None);}if at==order.len(){return Ok(Some(true));}
  let p=&a.body[order[at]];for (i,q) in b.body.iter().enumerate(){if !budget.charge(1)?{return Ok(None);}if used.contains(&i)||p.signature!=q.signature||p.negative!=q.negative||p.slots.len()!=q.slots.len(){continue;}
   let(mut m,mut r)=(map.clone(),back.clone());if !p.slots.iter().zip(&q.slots).all(|(a,b)|m.get(a).is_none_or(|x|x==b)&&r.get(b).is_none_or(|x|x==a)&&{m.insert(*a,*b);r.insert(*b,*a);true}){continue;}
   let mut seen=used.clone();seen.insert(i);agenda.push((at+1,m,r,seen));
  }
 }Ok(Some(false))
}
fn consider_counted(s:&mut State,candidate:&source_rule_cardinality::Candidate,budget:&mut Budget<'_>)->Result<bool,String>{
 let score=candidate.cost();if s.counted_cost.is_some_and(|old|score>old){return Ok(true);}
 if s.counted_cost!=Some(score){s.counted_best.clear();s.counted_cost=Some(score);s.counted_ambiguous=false;}
 for old in &s.counted_best{match source_rule_cardinality::same(&candidate.body,&old.body,budget)?{None=>return Ok(false),Some(true)=>return Ok(true),Some(false)=>{}}}
 if !s.counted_best.is_empty(){s.counted_ambiguous=true;}if s.counted_best.len()<2{s.counted_best.push(candidate.clone());}Ok(true)
}
fn finished(s:&State)->Discovery{
 let finite=s.best_cost.map(|c|c.0);let counted=s.counted_cost.map(|c|c.0);
 let count_preferred=counted.is_some_and(|c|finite.is_none_or(|f|c<f));
 let unresolved=s.counted_unresolved.values().filter_map(|v|v["actualPrimitiveCost"].as_u64()).min();
 let minimum=finite.into_iter().chain(counted).min().map(|n|n as u64);
 let threshold_ambiguity=unresolved.is_some_and(|c|minimum.is_none_or(|n|c<=n));
 let same_cost=finite.is_some()&&finite==counted;
 if count_preferred&&!threshold_ambiguity&&!s.counted_ambiguous&&s.counted_best.len()==1{
  let candidate=&s.counted_best[0];let mut d=disposition(s,true,"unique-minimum-fit-counted-relational-procedure");d["actualCandidateSelectedOnlyByUniqueFitStructure"]=json!(true);d["actualFitOptimalCoverCost"]=json!(candidate.cost());d["actualFitOptimalCoverAlternativeCount"]=json!(1);d["actualFitIndistinguishableCandidateWitnesses"]=json!([candidate.body]);
  if let Some(fields)=candidate.proof.as_object(){for(k,v)in fields{d[k]=v.clone();}}
  return Discovery{body:Some(candidate.body.clone()),checkpoint:Value::Null,disposition:d};
 }
 let body=if !same_cost&&!count_preferred&&!threshold_ambiguity&&s.optimal_count==1{s.best.first().cloned()}else{None};
 let reason=if body.is_some(){"unique-minimum-fit-procedure"}else if same_cost||threshold_ambiguity||count_preferred&&s.counted_ambiguous||s.optimal_count>1{"indistinguishable-fit-procedure-alternatives"}else{"no-contrastive-complete-fit-cover"};
 let mut d=disposition(s,true,reason);if same_cost||count_preferred||threshold_ambiguity{
  d["actualCandidateSelectedOnlyByUniqueFitStructure"]=json!(false);d["actualFitIndistinguishableCandidateWitnesses"]=json!(s.best.iter().chain(s.counted_best.iter().map(|c|&c.body)).collect::<Vec<_>>());
  d["actualFitOptimalCoverAlternativeCount"]=json!(s.optimal_count.saturating_add(s.counted_best.len()).saturating_add(s.counted_unresolved.len()));
  d["actualOriginalCountedThresholdAmbiguityUnresolved"]=json!(threshold_ambiguity);
 }
 Discovery{body,checkpoint:Value::Null,disposition:d}
}
fn disposition(s:&State,complete:bool,reason:&str)->Value{
 json!({"schema":"asterion.control.independently-observed-disjunctive-source-construction/1","actualFitSourceCaseBasis":s.basis,"actualConnectedFitPatternsCompared":s.tested,"actualContrastiveExecutableBranchCount":s.branches.len(),"actualCountedRelationalCandidateCost":s.counted_cost,"actualCountedRelationalCandidateAlternatives":s.counted_best.iter().map(|v|&v.body).collect::<Vec<_>>(),"actualCountedRelationalCandidateAmbiguity":s.counted_ambiguous,"actualCompetingCountedFitThresholdHypotheses":s.counted_unresolved.values().collect::<Vec<_>>(),"actualSearchComplete":complete,"actualFitOptimalCoverCost":s.best_cost,"actualFitOptimalCoverAlternativeCount":s.optimal_count,"actualFitIndistinguishableCandidateWitnesses":s.best,"actualCandidateSelectedOnlyByUniqueFitStructure":complete&&s.optimal_count==1,"actualIndependentOutcomeLabelsUsedToSelectCandidate":false,"actualIndependentBranchOutcomeQualificationStillRequired":true,"actualDiscoveryDisposition":reason,"externalEffectsAuthorized":false})
}
fn pending(s:&State,memory:u64,reason:&str)->Result<Discovery,String>{let cp=seal(s)?;let bytes=extent(&cp)?.saturating_mul(2);let required=extent(s)?.saturating_mul(3).max(bytes);let mut report=disposition(s,false,reason);report["actualMinimumFrontierMemoryBytes"]=json!(required);report["actualRenewableFrontierRetained"]=json!(bytes<=memory);Ok(Discovery{body:None,checkpoint:if bytes<=memory{cp}else{Value::Null},disposition:report})}
fn cost(branches:&[Branch],selected:&[usize])->(usize,usize){(selected.iter().map(|i|branches[*i].body.body.len()).sum::<usize>(),selected.len())}
fn combined(branches:&[Branch],chosen:&[usize])->Option<RuleBody>{
 let first=branches.get(*chosen.first()?)?;let mut all=chosen.iter().map(|i|branches[*i].body.body.clone()).collect::<Vec<_>>();all.sort();all.dedup();let body=all.remove(0);Some(RuleBody{head:first.body.head.clone(),body,alternatives:all,recurrence:None,aggregate:None})
}
fn derive_finite(facts:&[Fact],fit:&[&Outcome<'_>],polarity:bool,prior:&Value,memory:u64,budget:&mut Budget<'_>)->Result<Discovery,String>{
 let positive=fit.iter().enumerate().filter(|(_,r)|r.fact.negative==polarity).map(|(i,_)|i).collect::<BTreeSet<_>>();
 let seeds=positive.iter().copied().collect::<Vec<_>>();let basis=key("control.meaning.source-disjunctive-counted-fit-basis/2",&json!([polarity,seals(fit)?]))?;
 let mut s=open(prior,&basis)?.unwrap_or_else(||start(basis));let mut work_since_memory=0usize;
 if s.seed_at>seeds.len()||s.branches.iter().any(|b|b.coverage.is_empty()||!b.coverage.is_subset(&positive))||s.trial.as_ref().is_some_and(|t|t.case_at>fit.len()||!t.coverage.is_subset(&positive)){return Err("E_INTEGRITY: original induction cursor roles".into());}
 loop{
  stopped(budget.cancel)?;if work_since_memory>=64{work_since_memory=0;if extent(&s)?.saturating_mul(3)>memory{return pending(&s,memory,"memory-frontier");}}work_since_memory+=1;
  if !budget.charge(1)?{return pending(&s,memory,"work-frontier");}
  if s.phase=="branches"{
   if let Some(candidate)=s.counted_pending.take(){if !consider_counted(&mut s,&candidate,budget)?{s.counted_pending=Some(candidate);return pending(&s,memory,"work-frontier");}continue;}
   if let Some(mut counted)=s.counted_trial.take(){
    let(result,ambiguous,complete)=source_rule_cardinality::fit_next(&mut counted,fit,memory,budget)?;
    if !complete{s.counted_trial=Some(counted);}
    if let Some(candidate)=result{s.counted_pending=Some(candidate);continue;}
    if let Some(ambiguous)=ambiguous{let id=key("control.meaning.source-counted-unresolved-fit-threshold",&ambiguous)?;s.counted_unresolved.entry(id).or_insert(ambiguous);continue;}
    if !complete{return pending(&s,memory,if budget.exhausted{"work-frontier"}else{"memory-frontier"});}continue;
   }
   if let Some(mut t)=s.trial.take(){
    if t.case_at==fit.len(){s.tested+=1;if !t.coverage.is_empty(){s.branches.push(Branch{body:t.body,coverage:t.coverage});if let Some(path)=s.queue.front_mut(){path.dominated=true;}}continue;}
    let row=fit[t.case_at];let matched=if let Some(mut m)=t.matching.take(){match next_match(&t.body,row,&mut m,budget)?{Some(v)=>v,None=>{t.matching=Some(m);s.trial=Some(t);return pending(&s,memory,"work-frontier");}}}else if let Some(mut m)=init_match(&t.body,row){match next_match(&t.body,row,&mut m,budget)?{Some(v)=>v,None=>{t.matching=Some(m);s.trial=Some(t);return pending(&s,memory,"work-frontier");}}}else{false};
    if matched&&row.fact.negative!=polarity{s.tested+=1;s.counted_trial=source_rule_cardinality::fit_start(t.body);continue;}
    if matched{t.coverage.insert(t.case_at);}t.case_at+=1;s.trial=Some(t);continue;
   }
   if s.seed_at==seeds.len(){
    // Every admissible contrastive branch is derived before cover selection.
    s.branches.sort_by(|a,b|a.body.cmp(&b.body));s.phase="cover".into();s.covers.push_back(Cover{selected:vec![],coverage:BTreeSet::new(),next:0,checked:false});s.seen_covers.insert(vec![]);continue;
   }
   let seed=fit[seeds[s.seed_at]].fact;let mut pool=facts.iter().filter(|f|f.lineage==seed.lineage&&f.project==seed.project&&f.signature!=seed.signature).collect::<Vec<_>>();pool.sort_by(|a,b|(&a.signature,a.negative,&a.terms,&a.expression).cmp(&(&b.signature,b.negative,&b.terms,&b.expression)));
   if !s.seed_started{s.seed_started=true;s.queue.push_back(Path{members:vec![],next:0,checked:false,dominated:false,comparison_at:0});s.seen_paths.insert(vec![]);}
   let Some(mut path)=s.queue.pop_front()else{s.seed_at+=1;s.seed_started=false;s.seen_paths.clear();continue;};
   if path.members.iter().any(|i|*i>=pool.len())||path.next>pool.len(){return Err("E_INTEGRITY: original source induction path changed".into());}
   if !path.checked{path.checked=true;let selected=path.members.iter().map(|i|pool[*i]).collect::<Vec<_>>();if let Some(body)=candidate(seed,&selected){
    let mut existing=None;for prior in s.seen_patterns.iter().skip(path.comparison_at){match alpha_branch(&body,prior,budget)?{Some(true)=>{existing=Some(prior.clone());break;},Some(false)=>{path.comparison_at+=1;},None=>{path.checked=false;s.queue.push_front(path);return pending(&s,memory,"work-frontier");}}}
    if existing.is_none(){s.seen_patterns.insert(body.clone());
     s.trial=Some(Trial{body,case_at:0,coverage:BTreeSet::new(),matching:None});s.queue.push_front(path);continue;
    }else if s.branches.iter().any(|b|Some(&b.body)==existing.as_ref()){path.dominated=true;}
   }}
   // A contrastive branch dominates its strictly stronger conjunctions;
   // adding another premise cannot cover more positives or improve safety.
   if path.dominated||s.counted_cost.is_some_and(|cost|path.members.len()>=cost.0){continue;}
   let connected=seed.terms.iter().chain(path.members.iter().flat_map(|i|pool[*i].terms.iter())).cloned().collect::<BTreeSet<_>>();
   if path.next<pool.len(){let i=path.next;path.next+=1;if !path.members.contains(&i)&&contains_term(pool[i],&connected){let mut next=path.members.clone();next.push(i);next.sort_unstable();if s.seen_paths.insert(next.clone()){s.queue.push_back(Path{members:next,next:0,checked:false,dominated:false,comparison_at:0});}}
    s.queue.push_front(path);
   }continue;
  }
  let Some(mut cover)=s.covers.pop_front()else{return Ok(finished(&s));};
  if cover.selected.iter().any(|i|*i>=s.branches.len())||cover.next>s.branches.len()||!cover.coverage.is_subset(&positive){return Err("E_INTEGRITY: source induction cover frontier".into());}
  let score=cost(&s.branches,&cover.selected);
  if !cover.checked{cover.checked=true;if cover.coverage==positive{
   if let Some(body)=combined(&s.branches,&cover.selected){if s.best_cost.is_none_or(|old|score<old){s.best_cost=Some(score);s.best.clear();s.optimal_count=0;}
    if s.best_cost==Some(score)&&!s.best.contains(&body){s.optimal_count=s.optimal_count.saturating_add(1);if s.best.len()<2{s.best.push(body);}}
   }continue;
  }}
  if s.best_cost.is_some_and(|old|score>=old)||s.counted_cost.is_some_and(|old|score.0>=old.0)||cover.next==s.branches.len(){continue;}
  let ix=cover.next;cover.next+=1;let branch=&s.branches[ix];let uncovered=positive.difference(&cover.coverage).next().copied();
  if uncovered.is_some_and(|i|branch.coverage.contains(&i))&&cover.selected.first().is_none_or(|i|s.branches[*i].body.head==branch.body.head){
   let mut selected=cover.selected.clone();selected.push(ix);selected.sort_unstable();selected.dedup();if s.seen_covers.insert(selected.clone()){
    let coverage=cover.coverage.union(&branch.coverage).copied().collect();s.covers.push_back(Cover{selected,coverage,next:0,checked:false});
   }
  }s.covers.push_front(cover);
 }
}
/// A productive motif discovered on distinct original fit extents is a
/// variable-length executable alternative to source-size-bound conjunction
/// enumeration. If no unique such fit law exists, preserve the existing
/// general finite induction agenda. Held labels never choose between them.
pub(super) fn derive(facts:&[Fact],fit:&[&Outcome<'_>],polarity:bool,prior:&Value,memory:u64,budget:&mut Budget<'_>)->Result<Discovery,String>{
 if prior.is_null()||source_rule_recurrence::pending_schema(prior){
  let r=source_rule_recurrence::derive(fit,polarity,prior,memory,budget)?;
  if r.body.is_some()||!r.complete{return Ok(Discovery{body:r.body,checkpoint:r.checkpoint,disposition:r.disposition});}
  if budget.exhausted{return Ok(Discovery{body:None,checkpoint:json!({"schema":source_rule_recurrence::FINITE_FALLBACK}),disposition:json!({"actualSearchComplete":false,"actualDiscoveryDisposition":"continuing-finite-source-induction","actualRecurrentFitDiscovery":r.disposition})});}
  let mut result=derive_finite(facts,fit,polarity,&Value::Null,memory,budget)?;result.disposition["actualRecurrentFitDiscovery"]=r.disposition;return Ok(result);
 }
 if prior["schema"]==source_rule_recurrence::FINITE_FALLBACK{return derive_finite(facts,fit,polarity,&Value::Null,memory,budget);}
 derive_finite(facts,fit,polarity,prior,memory,budget)
}
/// Independent original outcomes challenge the already frozen candidate.
/// Each novel branch needs its own positive held applicability context,
/// not just a successful overall disjunction. No result chooses a rival.
pub(super) fn qualify_branches(body:&RuleBody,held:&[&Outcome<'_>],budget:&mut Budget<'_>)->Result<Option<Value>,String>{
 let branches=body.branches().collect::<Vec<_>>();let mut support=vec![BTreeSet::<String>::new();branches.len()];
 for row in held.iter().filter(|r|r.fact.negative==body.head.negative){
  let signed=Ground{negative:body.head.negative,..ground(row.fact)};let Some(initial)=bind(&body.head,&signed,&BTreeMap::new())else{continue;};let mut matched=Vec::new();
  for (i,p) in branches.iter().enumerate(){match match_conjunction(p,&row.index,initial.clone(),budget)?{Some(true)=>matched.push(i),Some(false)=>{},None=>return Ok(None)}}
  if matched.len()==1{support[matched[0]].insert(outcome_seal(row)?.digest);}
 }
 if support.iter().any(BTreeSet::is_empty){return Ok(None);}
 Ok(Some(json!({"actualEveryFrozenBranchIndependentlyObservedInDiscriminatingHeldContext":true,"actualOriginalHeldBranchWitnesses":support,"actualCandidateChoiceFrozenBeforeIndependentOutcomes":true,"sourceTruthEstablished":false,"externalEffectsAuthorized":false})))
}
