//! Joint deliberation over independently retained source goals and attributed
//! transition models. Search preserves explicit uncertainty and alternative
//! tradeoffs; a proposed transition is never a capability invocation.
use super::*;
use std::collections::VecDeque;
const FIELD:&str="sourceDeliberationPortfolios";
const SCHEMA:&str="asterion.control.source-deliberation-portfolio/1";
#[derive(Clone)]
struct Target{atom:Atom,roots:BTreeSet<String>,primary:bool}
#[derive(Clone,Default)]
struct Cost{known:BTreeMap<String,u64>,unknown:u32,unqualified:u32}
#[derive(Clone)]
struct Route{world:Vec<Atom>,steps:Vec<planning::PlanStep>,cost:Cost,cost_proofs:Vec<Value>,milestone:usize}
struct Limits<'a>{left:u64,cancel:&'a AtomicBool,omitted:u64}
impl Limits<'_>{fn spend(&mut self)->bool{if self.left==0||self.cancel.load(Ordering::Acquire){self.omitted+=1;false}else{self.left-=1;true}}}
fn canon(mut a:Vec<Atom>)->Vec<Atom>{a.sort_by_key(Atom::key);a.dedup();a}
fn state_key(a:&[Atom])->Result<String,String>{digest("control.plan.world",&json!(a))}
fn root_set(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn grounded(v:&Value)->Option<Atom>{decode::<Atom>(v,"deliberation source target").ok().filter(|a|a.validate(true).is_ok())}
fn satisfied(world:&[Atom],a:&Atom)->bool{world.contains(a)&&!world.contains(&a.opposite())}
fn advance(world:&[Atom],milestones:&[Vec<Atom>],mut at:usize)->usize{while at<milestones.len()&&milestones[at].iter().all(|a|satisfied(world,a)){at+=1;}at}
fn achieved(world:&[Atom],t:&[Target])->BTreeSet<usize>{t.iter().enumerate().filter(|(_,t)|satisfied(world,&t.atom)).map(|(i,_)|i).collect()}
fn lost(world:&[Atom],t:&[Target])->BTreeSet<usize>{t.iter().enumerate().filter(|(_,t)|satisfied(world,&t.atom.opposite())).map(|(i,_)|i).collect()}
fn add_target(targets:&mut Vec<Target>,atom:Atom,source:&str,primary:bool){
 if let Some(t)=targets.iter_mut().find(|t|t.atom==atom){t.roots.insert(source.into());t.primary|=primary;}
 else if targets.len()<24{targets.push(Target{atom,roots:BTreeSet::from([source.to_owned()]),primary});}
}
fn targets(s:&Interaction,focus:&str)->Vec<Target>{
 let mut out=vec![];
 // Current goal and previous independently sourced objectives are considered
 // jointly; a previous goal is not silently discarded or assumed mandatory.
 for r in s.discourse["sourceGoalAgenda"].as_array().into_iter().flatten(){
  let Some(src)=r["goalSource"].as_str().filter(|x|registered_utterance(x))else{continue;};
  for a in r["goals"].as_array().into_iter().flatten().filter_map(grounded){add_target(&mut out,a,src,src==focus);}
 }
 if s.source==focus&&matches!(s.meaning["act"].as_str(),Some("goal"|"goal-deliberation")){for a in atoms(&s.meaning).unwrap_or_default(){if a.validate(true).is_ok(){add_target(&mut out,a,focus,true);}}}
 // A project/skill declaration is not an executable objective. Include
 // explicitly classified desired conditions, never observations/guesses.
 for r in s.discourse["sourceSemanticTaskContinuity"].as_array().into_iter().flatten(){
  let Some(src)=r["taskSource"].as_str().filter(|x|registered_utterance(x))else{continue;};
  for c in r["conditions"].as_array().into_iter().flatten().filter(|c|c["kind"]=="desired-goal-condition"){
   let a=c["qualifiedCanonicalReading"]["atom"].as_object().map(|_|&c["qualifiedCanonicalReading"]["atom"]).unwrap_or(&c["atom"]);
   if let Some(a)=grounded(a){add_target(&mut out,a,src,src==focus);}
  }
 }
 out
}
// Costs have explicit units and exact nonnegative integer values. Resource
// dimensions are incomparable; missing/conflicting observations are unknown.
#[derive(Clone,Default)]
struct CostIndex{by_subject:BTreeMap<String,Vec<(String,u64,Value)>>,complete:bool}
fn cost_index(s:&Interaction,limits:&mut Limits<'_>)->Result<CostIndex,String>{
 let mut out=CostIndex{complete:true,..Default::default()};
 for f in &s.knowledge.bases{
  if !limits.spend(){out.complete=false;break;}
  let a=&f.atom;if a.negative||f.epistemic.conditional()||!f.valid.contains(s.time)||f.sources.is_empty()||a.predicate.rsplit(':').next()!=Some("cost"){continue;}
  let [subject,value,unit]=a.arguments.as_slice()else{continue;};
  let (Some(n),Some(u))=(value.as_u64(),unit.as_str().filter(|u|!u.is_empty()))else{continue;};
  let scan=s.knowledge.beliefs.len().max(1)as u64;if limits.left<scan{out.complete=false;limits.omitted+=1;break;}limits.left-=scan;
  if s.knowledge.query(a,s.time)?["status"]!="supported"{continue;}
  out.by_subject.entry(subject.to_string()).or_default().push((u.to_owned(),n,json!({"atom":a,"actualFactId":f.id,"sources":f.sources})));
 }
 Ok(out)
}
fn observed_cost(index:&CostIndex,op:&planning::Operator,action:&Value)->(BTreeMap<String,u64>,Vec<Value>){
 if !index.complete{return (BTreeMap::new(),vec![]);}
 let mut candidates:BTreeMap<String,Vec<(u64,Value)>>=BTreeMap::new();let keys=BTreeSet::from([action.to_string(),json!(op.id).to_string()]);
 for key in keys{if let Some(rows)=index.by_subject.get(&key){for(unit,n,proof)in rows{candidates.entry(unit.clone()).or_default().push((*n,proof.clone()));}}}
 let mut costs=BTreeMap::new();let mut proofs=vec![];for(unit,c)in candidates{let values=c.iter().map(|(n,_)|*n).collect::<BTreeSet<_>>();if values.len()==1{costs.insert(unit,*values.first().unwrap());proofs.extend(c.into_iter().map(|(_,r)|r));}}
 (costs,proofs)
}
fn accumulated(cost:&Cost,known:BTreeMap<String,u64>,qualified:bool)->Option<Cost>{
 let mut next=cost.clone();if known.is_empty(){next.unknown=next.unknown.checked_add(1)?;}
 if !qualified{next.unqualified=next.unqualified.checked_add(1)?;}
 for(unit,n)in known{let v=next.known.entry(unit).or_default();*v=v.checked_add(n)?;}Some(next)
}
fn cost_le(a:&Route,b:&Route)->bool{
 // An observed total cannot dominate an unobserved one based on zero fill.
 a.milestone>=b.milestone&&a.steps.len()<=b.steps.len()&&a.cost.unqualified<=b.cost.unqualified&&
 a.cost.unknown==b.cost.unknown&&a.cost.known.keys().eq(b.cost.known.keys())&&
 (if a.cost.unknown==0{a.cost.known.iter().all(|(k,n)|b.cost.known.get(k).is_some_and(|m|n<=m))}else{a.cost.known==b.cost.known})
}
fn strict_cost(a:&Route,b:&Route)->bool{cost_le(a,b)&&!cost_le(b,a)}
fn dominates(a:&Route,b:&Route,t:&[Target])->bool{
 let aa=achieved(&a.world,t);let ba=achieved(&b.world,t);let al=lost(&a.world,t);let bl=lost(&b.world,t);
 aa.is_superset(&ba)&&al.is_subset(&bl)&&cost_le(a,b)&&(aa!=ba||al!=bl||strict_cost(a,b))
}
fn same_cost(a:&Route,b:&Route)->bool{cost_le(a,b)&&cost_le(b,a)}
fn op_set(r:&Route)->BTreeSet<&str>{r.steps.iter().map(|s|s.operator.as_str()).collect()}
fn binding_join(world:&[Atom],op:&planning::Operator,limits:&mut Limits<'_>)->Result<Vec<Bindings>,String>{
 let mut joined=vec![Bindings::new()];
 let mut premises=op.preconditions.iter().collect::<Vec<_>>();premises.sort_by_key(|p|world.iter().filter(|a|a.index_key()==p.index_key()).count());
 for p in premises{
  let mut next=BTreeMap::new();
  for b in &joined{for a in world.iter().filter(|a|a.index_key()==p.index_key()){
   if !limits.spend(){return Ok(vec![]);}let mut c=b.clone();if semantic::unify_atom(p,a,&mut c)?{next.insert(json!(c).to_string(),c);}
   if next.len()>=128{limits.omitted+=1;break;}
  }}
  joined=next.into_values().collect();if joined.is_empty(){break;}
 }
 Ok(joined)
}
fn relevant(ops:&[planning::Operator],targets:&[Target])->Vec<usize>{
 let mut keys=targets.iter().map(|t|(t.atom.predicate.clone(),t.atom.arguments.len())).collect::<BTreeSet<_>>();let mut selected=BTreeSet::new();
 loop{let before=selected.len();for(i,op)in ops.iter().enumerate(){if selected.contains(&i){continue;}if op.add.iter().chain(&op.delete).any(|a|keys.contains(&(a.predicate.clone(),a.arguments.len()))){selected.insert(i);keys.extend(op.preconditions.iter().chain(&op.add).chain(&op.delete).map(|a|(a.predicate.clone(),a.arguments.len())));}}if selected.len()==before{break;}}
 selected.into_iter().collect()
}
fn search(s:&Interaction,initial:&[Atom],targets:&[Target],invariants:&[Atom],milestones:&[Vec<Atom>],excluded:&BTreeSet<String>,cost_index:&CostIndex,limits:&mut Limits<'_>,memory:u64)->Result<(Vec<Route>,bool),String>{
 let route=Route{world:initial.to_vec(),steps:vec![],cost:Cost::default(),cost_proofs:vec![],milestone:advance(initial,milestones,0)};
 let mut queue=VecDeque::from([route.clone()]);let mut frontier=vec![route.clone()];let mut visited:BTreeMap<(String,usize),Vec<Route>>=BTreeMap::from([((state_key(initial)?,route.milestone),vec![route])]);
 let mut search_targets=targets.to_vec();for a in milestones.iter().flatten().chain(invariants){search_targets.push(Target{atom:a.clone(),roots:BTreeSet::new(),primary:false});}let op_indices=relevant(&s.operators,&search_targets);let mut complete=true;let node_bytes=(serde_json::to_vec(initial).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4).max(2048);let max_nodes=(memory/4/node_bytes).clamp(2,384)as usize;let mut nodes=1;
 'search:while let Some(r)=queue.pop_front(){
  if !limits.spend(){complete=false;break;}if r.steps.len()>=12{limits.omitted+=1;complete=false;continue;}
  for &i in &op_indices{
   if !limits.spend(){complete=false;break 'search;}let op=&s.operators[i];if excluded.contains(&op.id)||planning::validate_operator(op).is_err(){continue;}
   for b in binding_join(&r.world,op,limits)?{
    if !limits.spend(){complete=false;break 'search;}
    let Some((world,action))=planning::apply_operator(&r.world,op,&b)?else{continue;};
    if !invariants.iter().all(|a|satisfied(&world,a)){continue;}
    let (observed,proofs)=observed_cost(cost_index,op,&action);let Some(cost)=accumulated(&r.cost,observed,op.independently_qualified)else{limits.omitted+=1;continue;};
    let mut steps=r.steps.clone();let key=state_key(&world)?;steps.push(planning::PlanStep{operator:op.id.clone(),action,bindings:b,sources:op.sources.clone(),before:state_key(&r.world)?,after:key.clone()});let mut cost_proofs=r.cost_proofs.clone();cost_proofs.extend(proofs);let milestone=advance(&world,milestones,r.milestone);let candidate=Route{world,steps,cost,cost_proofs,milestone};
    let same=visited.entry((key,milestone)).or_default();
    if same.iter().any(|a|strict_cost(a,&candidate)||(same_cost(a,&candidate)&&op_set(a)==op_set(&candidate))){continue;}
    same.retain(|a|!strict_cost(&candidate,a));if same.len()>=6{limits.omitted+=1;complete=false;continue;}
    if nodes>=max_nodes{limits.omitted+=1;complete=false;break 'search;}
    same.push(candidate.clone());nodes+=1;queue.push_back(candidate.clone());
    if !frontier.iter().any(|a|dominates(a,&candidate,targets)||(same_cost(a,&candidate)&&achieved(&a.world,targets)==achieved(&candidate.world,targets)&&lost(&a.world,targets)==lost(&candidate.world,targets)&&op_set(a)==op_set(&candidate))){
     frontier.retain(|a|!dominates(&candidate,a,targets));frontier.push(candidate);
     if frontier.len()>48{frontier.sort_by_key(|a|(std::cmp::Reverse(achieved(&a.world,targets).len()),a.cost.unqualified,a.cost.unknown,a.steps.len()));frontier.truncate(48);limits.omitted+=1;complete=false;}
    }
   }
  }
 }
 Ok((frontier,complete&&limits.omitted==0))
}
fn route_receipt(s:&Interaction,initial:&[Atom],r:&Route,t:&[Target],invariants:&[Atom],milestones:&[Vec<Atom>],limits:&mut Limits<'_>)->Result<Option<Value>,String>{
 let got=achieved(&r.world,t);let contrary=lost(&r.world,t);let goals=got.iter().map(|i|t[*i].atom.clone()).collect::<Vec<_>>();
 // Independent evaluator replays original schemas, bindings, actions and
 // state digests. Empty attained set remains a possible preserve-state option.
 let Ok(proof)=planning::execute_cancelable(&json!({"operation":"cognition.plan.verify","initial":initial,"goal":goals,"operators":s.operators,"plan":r.steps,"milestones":&milestones[..r.milestone],"invariants":invariants}),limits.cancel)else{return Ok(None);};
 if proof["verified"]!=true{return Ok(None);}
 if !limits.spend(){return Ok(None);}let cost_proofs=&r.cost_proofs;
 let sources=r.steps.iter().flat_map(|x|x.sources.iter().cloned()).chain(cost_proofs.iter().flat_map(|p|root_set(&p["sources"]))).collect::<BTreeSet<_>>();
 let identity=digest("control.source-deliberation-route",&json!(r.steps))?;
 Ok(Some(json!({"routeIdentity":identity,"steps":r.steps,"attainedGoalIndices":got,"contraryGoalIndices":contrary,"unresolvedGoalIndices":(0..t.len()).filter(|i|!got.contains(i)&&!contrary.contains(i)).collect::<Vec<_>>(),"sourceRoots":sources,"observedCostTotalsByUnit":r.cost.known,"costTotalsArePartialWhenUnknown":r.cost.unknown>0,"costOfUnknownSteps":r.cost.unknown,"unqualifiedModelSteps":r.cost.unqualified,"costProofs":cost_proofs,"independentSymbolicReplay":proof,"orderedMilestonesAttained":r.milestone,"totalOrderedMilestones":milestones.len(),"actualExecutionObserved":false,"authorizationGranted":false})))
}
fn pin(record:&Value)->Result<String,String>{let mut r=record.clone();if let Some(o)=r.as_object_mut(){o.remove("digest");}digest("control.source-deliberation-portfolio",&r)}
fn seal(mut r:Value)->Result<Value,String>{r["digest"]=json!(pin(&r)?);Ok(r)}
fn retained(s:&Interaction)->Vec<Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|r["schema"]==SCHEMA&&r["digest"].as_str()==pin(r).ok().as_deref()&&r["externalEffectsAuthorized"]==false).take(6).cloned().collect()}
fn store(s:&mut Interaction,record:Value){let mut old=retained(s);old.retain(|r|r["focusSource"]!=record["focusSource"]);old.insert(0,record);old.truncate(6);s.discourse[FIELD]=json!(old);}
fn rows_roots(r:&Value)->BTreeSet<String>{root_set(&r["sourceRoots"])}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{retained(s).iter().flat_map(rows_roots).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{
 let mut rows=retained(s);rows.retain(|r|r["focusSource"].as_str().is_some_and(|src|!removed.contains(src)));
 for r in &mut rows{if !rows_roots(r).is_disjoint(removed){r["state"]=json!("source-withdrawal-requires-replanning");r["routes"]=json!([]);r["counterfactualAlternatives"]=json!([]);r["sourceRoots"]=json!(rows_roots(r).difference(removed).cloned().collect::<BTreeSet<_>>());if let Ok(updated)=seal(r.clone()){*r=updated;}}}json!(rows)
}
fn original_contract(s:&Interaction,focus:&str)->Value{
 if let Some(row)=s.discourse["sourceSemanticTaskContinuity"].as_array().into_iter().flatten().find(|r|r["taskSource"]==focus){return row["originalSourceObligationContract"].clone();}
 if let Some(goal)=s.discourse["sourceGoalAgenda"].as_array().into_iter().flatten().find(|r|r["goalSource"]==focus){let contracts=goal["goalComponents"].as_array().into_iter().flatten().filter_map(|c|c["originalStructuralEvidence"]["sourceObligationContract"].as_object().map(|_|c["originalStructuralEvidence"]["sourceObligationContract"].clone())).collect::<Vec<_>>();if !contracts.is_empty(){return json!({"sourceComponentContracts":contracts,"combinedFulfillmentEstablished":false});}}
 if s.source==focus{if !s.meaning["sourceObligationContract"].is_null(){return s.meaning["sourceObligationContract"].clone();}return s.objective_analysis["sourceObligationContract"].clone();}
 Value::Null
}
fn constraints(s:&Interaction,focus:&str)->Vec<Atom>{
 // Only already typed, explicit source-qualified invariant atoms can act as
 // hard constraints. A negative goal does not imply a continuous invariant.
 if s.source!=focus{return vec![];}
 let rows=&s.meaning["sourceProtectedInvariants"];rows.as_array().into_iter().flatten().filter(|r|r["originalSource"]==focus&&r["originalSourceSpan"].is_array()).filter_map(|r|grounded(&r["atom"])).collect()
}
fn ordered_milestones(s:&Interaction,focus:&str,prior:Option<&Value>)->Vec<Vec<Atom>>{
 let source=if s.source==focus{&s.meaning["orderedMilestones"]}else if let Some(prior)=prior{&prior["orderedMilestones"]}else{return vec![];};
 decode::<Vec<Vec<Atom>>>(source,"original typed ordered goals").ok().filter(|v|v.len()<=16&&v.iter().all(|g|!g.is_empty()&&g.iter().all(|a|a.validate(true).is_ok()))).unwrap_or_default()
}
fn portfolio(s:&Interaction,focus:&str,prior:Option<&Value>,budget:u64,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if !s.knowledge.complete()||s.operators.is_empty()||budget<64{return Ok(None);}
 let targets=targets(s,focus);if targets.is_empty()||!targets.iter().any(|t|t.primary){return Ok(None);}
 let(initial,initial_evidence)=planning_context(s,s.time,false)?;let initial=canon(initial);let invariants=if s.source==focus{constraints(s,focus)}else{prior.and_then(|r|decode::<Vec<Atom>>(&r["protectedInvariants"],"prior source invariant").ok()).unwrap_or_default()};let milestones=ordered_milestones(s,focus,prior);
 let mut roots=targets.iter().flat_map(|t|t.roots.iter().cloned()).collect::<BTreeSet<_>>();roots.insert(focus.into());
 if !invariants.iter().all(|a|satisfied(&initial,a)){return Ok(Some(seal(json!({"schema":SCHEMA,"focusSource":focus,"sourceRoots":roots,"state":"protected-constraint-unestablished","invariants":invariants,"externalEffectsAuthorized":false}))?));}
 let mut limits=Limits{left:budget*2/3,cancel,omitted:0};let costs=cost_index(s,&mut limits)?;let (mut routes,complete)=search(s,&initial,&targets,&invariants,&milestones,&BTreeSet::new(),&costs,&mut limits,memory)?;
 routes.sort_by_key(|r|(std::cmp::Reverse(r.milestone),std::cmp::Reverse(achieved(&r.world,&targets).iter().filter(|i|targets[**i].primary).count()),std::cmp::Reverse(achieved(&r.world,&targets).len()),lost(&r.world,&targets).len(),r.cost.unqualified,r.cost.unknown,r.steps.len()));
 routes.truncate(12);let mut verification=Limits{left:budget/6,cancel,omitted:0};let mut receipts=vec![];
 for route in &routes{if let Some(row)=route_receipt(s,&initial,route,&targets,&invariants,&milestones,&mut verification)?{roots.extend(rows_roots(&row));receipts.push(row);}}
 let (priority_orders,priority_evidence)=author_adaptation::order_for(s,&targets.iter().map(|t|t.atom.clone()).collect::<Vec<_>>());
 // A priority order does not invent utility weights. Show precisely which
 // pairwise preference favors which otherwise competing attainable outcomes.
 let mut comparisons=vec![];for (i,a)in receipts.iter().enumerate(){for (j,b)in receipts.iter().enumerate(){if i>=j{continue;}let ai=a["attainedGoalIndices"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();let bi=b["attainedGoalIndices"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();let mut favor_a=vec![];let mut favor_b=vec![];for [hi,lo] in &priority_orders{if ai.contains(&(*hi as u64))&&!bi.contains(&(*hi as u64))&&bi.contains(&(*lo as u64))&&!ai.contains(&(*lo as u64)){favor_a.push([*hi,*lo]);}if bi.contains(&(*hi as u64))&&!ai.contains(&(*hi as u64))&&ai.contains(&(*lo as u64))&&!bi.contains(&(*lo as u64)){favor_b.push([*hi,*lo]);}}if !favor_a.is_empty()||!favor_b.is_empty(){comparisons.push(json!({"routes":[a["routeIdentity"],b["routeIdentity"]],"firstFavoredBy":favor_a,"secondFavoredBy":favor_b,"strictOwnerChoice":false}));}}}
 // Counterfactual availability is a distinct search problem. Keep the actual
 // evidence unchanged and never call inability to find a bounded route proof
 // that the target is impossible.
 let mut counterfactuals=vec![];let mut cf=Limits{left:budget/6,cancel,omitted:0};
 if let Some(best)=routes.iter().find(|r|!r.steps.is_empty()&&achieved(&r.world,&targets).iter().any(|i|targets[*i].primary)){
  let unavailable=best.steps[0].operator.clone();let excluded=BTreeSet::from([unavailable.clone()]);let (alternatives,exhausted)=search(s,&initial,&targets,&invariants,&milestones,&excluded,&costs,&mut cf,memory/2)?;
  let candidates=alternatives.iter().filter(|r|achieved(&r.world,&targets).iter().any(|i|targets[*i].primary)).take(4);
  let mut rerouted=vec![];for r in candidates{if let Some(row)=route_receipt(s,&initial,r,&targets,&invariants,&milestones,&mut verification)?{roots.extend(rows_roots(&row));rerouted.push(row);}}
  counterfactuals.push(json!({"intervention":"transition-model-unavailable","excludedOperator":unavailable,"alternativeRoutes":rerouted,"boundedSearchExhausted":exhausted,"actualWorldChanged":false,"impossibilityEstablished":false}));
 }
 let mut relevant_keys=targets.iter().map(|t|t.atom.key()).collect::<BTreeSet<_>>();
 for op in relevant(&s.operators,&targets).into_iter().map(|i|&s.operators[i]){relevant_keys.extend(op.preconditions.iter().chain(&op.add).chain(&op.delete).map(|a|a.key()));roots.extend(op.sources.iter().cloned());}
 let mut inquiries=vec![];
 // Re-evaluate the exact independently derived prediction before suggesting
 // investigation. Predictions do not enter initial state, operators or costs.
 for h in s.discourse["sourceGeneralHypotheses"].as_array().into_iter().flatten().filter(|h|matches!(h["status"].as_str(),Some("source-disjoint-validated-hypothesis"|"new-independent-prediction-supported"))){
  for p in h["proposedObservationCases"].as_array().into_iter().flatten(){
   let Some(a)=grounded(&p["atom"])else{continue;};if !relevant_keys.contains(&a.key())||!verification.spend(){continue;}if s.knowledge.query(&a,s.time)?["status"]!="unknown"{continue;}
   let premises=p["actualPremiseWitnesses"].as_array().into_iter().flatten().filter_map(|q|grounded(&q["atom"])).collect::<Vec<_>>();if premises.is_empty()||premises.iter().any(|x|s.knowledge.query(x,s.time).ok().is_none_or(|v|v["status"]!="supported")){continue;}
   inquiries.push(json!({"proposedObservation":a,"hypothesisIdentity":h["hypothesisIdentity"],"premisesReverified":premises,"hypothesisNotWorldFact":true,"externalActionAuthorized":false}));if inquiries.len()>=8{break;}
  }if inquiries.len()>=8{break;}
 }
 // Selective future change detection uses predicate/arity dependencies rather
 // than treating unrelated conversation as a reason to recompute everything.
 let dependency_relations=targets.iter().map(|t|(t.atom.predicate.clone(),t.atom.arguments.len())).chain(milestones.iter().flatten().chain(&invariants).map(|a|(a.predicate.clone(),a.arguments.len()))).chain(relevant(&s.operators,&targets).into_iter().flat_map(|i|s.operators[i].preconditions.iter().chain(&s.operators[i].add).chain(&s.operators[i].delete).map(|a|(a.predicate.clone(),a.arguments.len())))).chain(std::iter::once(("cost".to_owned(),3))).collect::<BTreeSet<_>>();
 for p in initial_evidence["premisesConsidered"].as_array().into_iter().flatten(){if grounded(&p["atom"]).is_some_and(|a|dependency_relations.contains(&(a.predicate,a.arguments.len()))){roots.extend(root_set(&p["sources"]));}}
 let contract=original_contract(s,focus);let record=seal(json!({"schema":SCHEMA,"focusSource":focus,"sourceRoots":roots,"sourceKnowledgeRevision":s.knowledge.revision,"state":"source-qualified-portfolio","originalSourceObligationContract":contract,"sourceObligationCoverageNotFulfillment":true,"goals":targets.iter().map(|t|json!({"atom":t.atom,"sourceRoots":t.roots,"primary":t.primary})).collect::<Vec<_>>(),"protectedInvariants":invariants,"orderedMilestones":milestones,"initialGoalIndices":achieved(&initial,&targets),"routes":receipts,"boundedSearchExhausted":complete,"searchOmissions":limits.omitted,"costEvidenceScanComplete":costs.complete,"priorityEvidence":priority_evidence,"preferenceTradeoffs":comparisons,"counterfactualAlternatives":counterfactuals,"inquiryProposals":inquiries,"dependencyRelations":dependency_relations,"workCharged":budget.saturating_sub(limits.left+verification.left+cf.left),"externalEffectsAuthorized":false,"actualExecutionObserved":false,"objectiveFulfillmentEstablished":false}))?;
 Ok(Some(record))
}
pub(super) fn observe(s:&mut Interaction,grant:&Value,budget:u64,cancel:&AtomicBool)->Result<(),String>{
 if s.phase!="done"||cancel.load(Ordering::Acquire)||budget<128{return Ok(());}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut focus=None;let mut prior=None;
 if matches!(s.meaning["act"].as_str(),Some("goal"|"goal-deliberation")){focus=Some(s.meaning["goalSource"].as_str().unwrap_or(&s.source).to_owned());}
 else if matches!(s.meaning["act"].as_str(),Some("assert"|"rule")){
  let mut changed=s.knowledge.bases.iter().filter(|f|f.sources.contains(&s.source)).map(|f|(f.atom.predicate.clone(),f.atom.arguments.len())).collect::<BTreeSet<_>>();
  if let Some(a)=grounded(&s.revision_receipt["priorAtom"]){changed.insert((a.predicate,a.arguments.len()));}
  for a in s.revision_receipt["priorAtoms"].as_array().into_iter().flatten().filter_map(grounded){changed.insert((a.predicate,a.arguments.len()));}
  for _ in 0..64{let before=changed.len();for rule in &s.knowledge.rules{if rule.sources.contains(&s.source)||rule.premises.iter().any(|a|changed.contains(&(a.predicate.clone(),a.arguments.len()))){changed.insert((rule.conclusion.predicate.clone(),rule.conclusion.arguments.len()));}}if changed.len()==before||changed.len()>256{break;}}
  for row in retained(s){let deps=decode::<BTreeSet<(String,usize)>>(&row["dependencyRelations"],"previous deliberation dependency").unwrap_or_default();if !deps.is_disjoint(&changed)||changed.iter().any(|(p,n)|*n==3&&p.rsplit(':').next()==Some("cost")){focus=row["focusSource"].as_str().map(str::to_owned);prior=Some(row);break;}}
 }
 let Some(focus)=focus else{return Ok(());};let Some(mut record)=portfolio(s,&focus,prior.as_ref(),budget,memory,cancel)?else{return Ok(());};
 if let Some(previous)=prior{if record["originalSourceObligationContract"].is_null(){record["originalSourceObligationContract"]=previous["originalSourceObligationContract"].clone();}record["replanningEvidence"]=json!({"previousDigest":previous["digest"],"revisionSource":s.source,"previousRouteIds":previous["routes"].as_array().into_iter().flatten().map(|r|&r["routeIdentity"]).collect::<Vec<_>>(),"originalObjectivePreserved":true});record=seal(record)?;}
 let work=record["workCharged"].as_u64().unwrap_or(0);if work>0{experience(s,"semantic.source-deliberation-portfolio",work,Some(true),Value::Null);}
 if serde_json::to_vec(&record).is_ok_and(|v|v.len()<=384<<10){
  let count=record["routes"].as_array().map(Vec::len).unwrap_or(0);let conflicting=record["preferenceTradeoffs"].as_array().is_some_and(|v|!v.is_empty())||record["goals"].as_array().into_iter().flatten().filter_map(|t|grounded(&t["atom"])).any(|a|record["goals"].as_array().into_iter().flatten().filter_map(|t|grounded(&t["atom"])).any(|b|b==a.opposite()));
  s.answers["sourceDeliberationPortfolio"]=record.clone();store(s,record);
  if count>1||conflicting{s.responses.push(json!({"text":format!("I also considered {} independently replayed symbolic outcome alternatives across the retained goals. Tradeoffs and unknown costs remain explicit; none of these routes has been executed.",count),"basis":"source-deliberation-portfolio"}));}
 }
 Ok(())
}
