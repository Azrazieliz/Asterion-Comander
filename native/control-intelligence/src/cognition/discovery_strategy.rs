//! Compose alternative original-objective strategies over native goal
//! dependencies, source observations, and genuinely failed or settled Work.
//! Candidate action coverage is not outcome coverage. External effects,
//! acquisition and activation retain their existing exact review gates.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->&'a str{v[k].as_str().unwrap_or("")}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: original discovery strategies".into())}else{Ok(())}}
#[derive(Clone)]
struct Need{id:String,role:String,node:String,weight:u32,origin:Value}
#[derive(Clone)]
struct Candidate{action:Value,covers:BTreeSet<usize>,cost:u32,stage:u8}
#[derive(Clone)]
struct Path{chosen:BTreeSet<usize>,covered:BTreeSet<usize>,cost:u32}
fn impact(goal:&Value,node:&str)->u32{
 let mut visited=BTreeSet::new();let mut queue=VecDeque::from([node.to_owned()]);
 while let Some(n)=queue.pop_front(){if !visited.insert(n.clone()){continue;}
  for e in goal["links"].as_array().into_iter().flatten().filter(|e|e["fromNode"]==n){
   if let Some(to)=e["toNode"].as_str(){queue.push_back(to.to_owned());}
  }
 }
 1+(visited.len().min(12)as u32)
}
fn add_needs(goal:&Value,research:&Value,actions:&[Value])->Vec<Need>{
 let mut out=Vec::new();let mut seen=BTreeSet::new();
 for (draft,kind) in [(goal,"goal-input"),(research,"research-evidence")]{
  for m in draft["missingEvidence"].as_array().into_iter().flatten(){
   let role=st(m,"logicalRole");if role.is_empty(){continue;}
   let node=st(m,"node");let source=json!({"kind":kind,"node":node,"inputPath":m["inputPath"],"logicalRole":role,
    "requiredShape":m["requiredShape"],"actualMissingReason":m["reason"],"originalAcquisitionObjective":m["acquisitionObjective"]});
   let id=sha(&source.to_string());if !seen.insert(id.clone()){continue;}
   let w=if kind=="goal-input"{5+impact(goal,node)}else{6};
   out.push(Need{id,role:role.to_owned(),node:node.to_owned(),weight:w,origin:source});
  }
 }
 for draft in [goal,research]{
  let audit=&draft["independentOriginalObjectiveCoverageReview"];
  for clause in audit["obligationCoverage"].as_array().into_iter().flatten(){
   if clause["candidateTracePreservesPredicate"]==true&&clause["candidateUnrepresentedArgumentSpans"].as_array().is_none_or(Vec::is_empty){continue;}
   let role=st(clause,"predicateOriginalText");let source=json!({"kind":"original-unrepresented-obligation","clauseId":clause["clauseId"],
     "predicateOriginalText":role,"unrepresentedArgumentSpans":clause["candidateUnrepresentedArgumentSpans"],"semanticScopeAlternatives":clause["semanticScopeAlternatives"]});
   let id=sha(&source.to_string());if seen.insert(id.clone()){out.push(Need{id,role:role.to_owned(),node:String::new(),weight:if clause["negativeDirectiveSignal"]==true{24}else{18},origin:source});}
  }
  for modifier in audit["candidateUnrepresentedModifierSignals"].as_array().into_iter().flatten(){
   if modifier["negativePolaritySignal"]!=true&&modifier["quantitySignal"]!=true{continue;}
   let role=modifier["token"]["originalText"].as_str().unwrap_or("original literal constraint");
   let source=json!({"kind":"original-unrepresented-modifier","sourceModifier":modifier,"logicalRole":role});let id=sha(&source.to_string());
   if seen.insert(id.clone()){out.push(Need{id,role:role.to_owned(),node:String::new(),weight:25,origin:source});}
  }
 }
 for a in actions{
  let kind=st(a,"kind");
  let scope=&a["exactScope"];
  let weight=match kind{
   "resolve-original-evidence-contradiction"=>17,
   "review-actual-work-failure-repair"|"revise-actual-failed-competence"=>20,
   "review-original-work-research-gap"=>10,
   "reconcile-contradictory-original-project-observations"=>18,
   "review-original-project-counterfactual-diagnosis"=>14,
   "acquire-missing-original-goal-competence"=>20,
   "review-complete-typed-workflow" if goal["status"]=="review-source-derived-workflow"=>15,
   _=>continue
  };
  let role=a["coveredRoles"].as_array().and_then(|r|r.first()).and_then(Value::as_str).unwrap_or(kind);
  let source=json!({"kind":"original-observed-obligation-or-failure","actionKind":kind,"originalExactBasis":scope,
    "logicalRole":role,"requiredActionDigest":a["actionDigest"]});
  let id=sha(&source.to_string());
  if seen.insert(id.clone()){out.push(Need{id,role:role.to_owned(),node:String::new(),weight,origin:source});}
 }
 out.sort_by(|a,b|b.weight.cmp(&a.weight).then(a.id.cmp(&b.id)));out.truncate(64);out
}
fn action_stage(k:&str)->u8{
 match k{
  "resolve-unrepresented-literal-constraint"|"resolve-unrepresented-original-obligation"|"reconcile-contradictory-original-project-observations"|"review-original-evidence-graph"=>0,
  "resolve-original-evidence-contradiction"|"review-original-work-research-gap"|"acquire-original-source-observation"|"review-discovered-original-interface"|"review-typed-partner-outcome-mechanism"|"review-described-source-read"|"review-described-observation-mechanism"|"acquire-fresh-discriminating-observation"|"resolve-missing-observation-or-competence"|"review-original-public-research-query"=>1,
  "review-actual-work-failure-repair"|"revise-actual-failed-competence"|"review-original-project-counterfactual-diagnosis"|"review-native-original-project-construction"|"acquire-missing-workflow-competence"|"acquire-missing-original-goal-competence"|"review-original-knowledge-improvement"|"review-unified-knowledge-revision"|"acquire-portable-composite-goal-skill"=>2,
  "review-complete-typed-workflow"=>3,
  "independent-original-outcome-observation"|"review-independent-work-outcome"=>4,
  _=>2
 }
}
fn scope_node(a:&Value)->&str{let scope=&a["exactScope"];scope["node"].as_str().or_else(||scope["gap"]["node"].as_str()).unwrap_or("")}
fn candidates(actions:&[Value],needs:&[Need])->Vec<Candidate>{
 let mut out=Vec::new();
 for a in actions{
  let k=st(a,"kind");let stage=action_stage(k);
  if stage>=4{continue;}
  let exact=a["actionDigest"].as_str().unwrap_or("");let roles=a["coveredRoles"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
  let node=scope_node(a);
  let mut covers=BTreeSet::new();
  for(i,n)in needs.iter().enumerate(){
   if n.origin["kind"]=="original-unrepresented-obligation"{
    if k=="resolve-unrepresented-original-obligation"&&a["exactScope"]["clauseId"]==n.origin["clauseId"]&&a["exactScope"]["unrepresentedArgumentSpans"]==n.origin["unrepresentedArgumentSpans"]{covers.insert(i);}
    continue;
   }
   if n.origin["kind"]=="original-unrepresented-modifier"{
    if k=="resolve-unrepresented-literal-constraint"&&a["exactScope"]["sourceModifier"]==n.origin["sourceModifier"]{covers.insert(i);}
    continue;
   }
   if let Some(required)=n.origin["requiredActionDigest"].as_str(){
    if required==exact{covers.insert(i);}
    // A genuinely missing producer can be addressed either by acquiring
    // the independent native competence or by an actual original project
    // construction proposal. Neither represents accomplished behavior.
    else if n.origin["actionKind"]=="acquire-missing-original-goal-competence"&&k=="review-native-original-project-construction"{covers.insert(i);}
    continue;
   }
   if roles.contains(n.role.as_str())&&(node.is_empty()||n.node.is_empty()||node==n.node){
    let allowed=matches!(k,"review-discovered-original-interface"|"review-typed-partner-outcome-mechanism"|"acquire-original-source-observation"|
      "review-described-source-read"|"review-described-observation-mechanism"|"review-described-read-mechanism"|"review-original-public-research-query"|"acquire-fresh-discriminating-observation"|"resolve-missing-observation-or-competence"|"resolve-ambiguous-typed-producer"|"acquire-missing-workflow-competence");
    if allowed{covers.insert(i);}
   }
  }
  if covers.is_empty(){continue;}
  let ready=a["priority"]["reviewReadiness"].as_i64().unwrap_or(0).clamp(0,10)as u32;
  let old=a["priority"]["sameProposalAlreadyPresentedWithUnchangedEvidence"]==true;
  // Cost is review/implementation uncertainty, never measured success.
  let cost=3+(10-ready)+if stage==2{5}else{0}+if old{24}else{0};
  out.push(Candidate{action:a.clone(),covers,cost,stage});
 }
 out
}
fn score(p:&Path,needs:&[Need])->i64{
 p.covered.iter().map(|i|needs[*i].weight as i64*12).sum::<i64>()-p.cost as i64*2
}
fn search(needs:&[Need],actions:&[Candidate],c:&AtomicBool)->R<Vec<Path>>{
 let mut frontier=vec![Path{chosen:BTreeSet::new(),covered:BTreeSet::new(),cost:0}];let mut final_paths=Vec::new();
 let possible=actions.iter().flat_map(|a|a.covers.iter().copied()).collect::<BTreeSet<_>>();
 let mut visited=BTreeSet::new();
 for _ in 0..12{
  stop(c)?;let mut next=Vec::new();
  for p in frontier{
   let need=possible.iter().filter(|i|!p.covered.contains(*i)).max_by_key(|i|needs[**i].weight).copied();
   let Some(need)=need else{final_paths.push(p);continue;};
   for (i,a)in actions.iter().enumerate().filter(|(_,a)|a.covers.contains(&need)){
    if p.chosen.contains(&i){continue;}
    let mut n=p.clone();n.chosen.insert(i);n.covered.extend(a.covers.iter().copied());n.cost=n.cost.saturating_add(a.cost);
    if visited.insert(n.chosen.clone()){next.push(n);}
   }
  }
  if next.is_empty(){break;}
  next.sort_by(|a,b|score(b,needs).cmp(&score(a,needs)).then(a.chosen.cmp(&b.chosen)));
  next.truncate(24);final_paths.extend(next.iter().take(6).cloned());frontier=next;
 }
 final_paths.sort_by(|a,b|score(b,needs).cmp(&score(a,needs)).then(a.chosen.cmp(&b.chosen)));
 final_paths.dedup_by(|a,b|a.chosen==b.chosen);
 Ok(final_paths.into_iter().filter(|p|!p.chosen.is_empty()).take(6).collect())
}
fn ordered(p:&Path,actions:&[Candidate],needs:&[Need],goal:&Value)->Vec<Value>{
 let mut remaining=p.chosen.clone();let mut finished=BTreeSet::new();let mut batches=Vec::new();
 let node_actions=|node:&str|p.chosen.iter().filter(|i|actions[**i].covers.iter().any(|n|needs[*n].node==node)).copied().collect::<BTreeSet<_>>();
 let mut edges=BTreeMap::<usize,BTreeSet<usize>>::new();
 for e in goal["links"].as_array().into_iter().flatten(){
  let (from,to)=(st(e,"fromNode"),st(e,"toNode"));if from.is_empty()||to.is_empty(){continue;}
  for b in node_actions(to){for a in node_actions(from){if a!=b&&actions[a].stage<=actions[b].stage{edges.entry(b).or_default().insert(a);}}}
 }
 for i in &p.chosen{for j in &p.chosen{if actions[*j].stage<actions[*i].stage{edges.entry(*i).or_default().insert(*j);}}}
 while !remaining.is_empty(){
  let ready=remaining.iter().filter(|i|edges.get(*i).is_none_or(|d|d.is_subset(&finished))).copied().collect::<Vec<_>>();
  if ready.is_empty(){
   batches.push(json!({"state":"dependency-cycle-requires-original-plan-revision","conditionalActionDigests":remaining.iter().map(|i|&actions[*i].action["actionDigest"]).collect::<Vec<_>>(),
      "executionAuthorized":false}));break;
  }
  let steps=ready.iter().map(|i|{let a=&actions[*i];json!({"selectedActionDigest":a.action["actionDigest"],"kind":a.action["kind"],"exactOriginalScope":a.action["exactScope"],
     "candidateCoveredNeedIds":a.covers.iter().map(|n|&needs[*n].id).collect::<Vec<_>>(),
     "requiresActualOutcomeBeforeDependentStep":true,"requiresExistingSeparateScopeReview":true,"executionAuthorized":false})}).collect::<Vec<_>>();
  batches.push(json!({"state":"candidate-parallel-independent-stage","conditionalStage":batches.len(),"steps":steps,"allEarlierStageOriginalOutcomesMustBeReobserved":true,
    "parallelExecutionAuthorized":false}));
  for i in ready{remaining.remove(&i);finished.insert(i);}
 }
 batches
}
pub(super) fn strategies(goal:&Value,research:&Value,actions:&[Value],work:&[Value],c:&AtomicBool)->R<Value>{
 let needs=add_needs(goal,research,actions);let candidates=candidates(actions,&needs);
 let paths=search(&needs,&candidates,c)?;
 let mut plans=Vec::new();
 for p in paths{
  stop(c)?;let stages=ordered(&p,&candidates,&needs,goal);
  let unmet=needs.iter().enumerate().filter(|(i,_)|!p.covered.contains(i)).map(|(_,n)|json!({"needId":n.id,"source":n.origin,"priority":n.weight})).collect::<Vec<_>>();
  let body=json!({"schema":"asterion.control.original-goal-conditional-strategy/1","originalGoalDraftDigest":sha(&goal.to_string()),
    "candidateSourceRoleCoverage":p.covered.iter().map(|i|&needs[*i].id).collect::<Vec<_>>(),"uncoveredOriginalNeeds":unmet,
    "orderedConditionalReviewStages":stages,"needsActualReplanningAfterEachSettledStage":true,
    "nextNativePlanningContinuation":"cognition.integration.hybrid_workflow.next_discovery",
    "afterReplanCandidateWorkflowContinuation":"cognition.integration.hybrid_workflow.compile_reviewed_goal",
    "afterActualExecutionEvaluation":{"requiresActualOriginalOutcomeEvidence":true,"sourceDisjointAssessmentRequiredForNewSkill":true,
      "noGeneratedExpectationsUsedAsIndependentEvidence":true,"noHistoricalSourceValuesOrAuthorityTransferred":true},
    "candidateCoverageScore":score(&p,&needs),"candidateCoverageIsNotActualOutcome":true,
    "externalEffectsAuthorized":false,"automaticExecutionAuthorized":false});
  plans.push(json!({"body":body,"digest":sha(&body.to_string())}));
 }
 Ok(json!({"schema":"asterion.control.original-goal-strategy-search/1","unmetOriginalNeeds":needs.iter().map(|n|json!({"needId":n.id,"role":n.role,"priority":n.weight,"source":n.origin})).collect::<Vec<_>>(),
  "candidateStrategyAlternatives":plans,"actualSelectedSettledWorkPins":work.iter().map(|w|json!({"taskId":w["taskId"],"resultPin":w["resultPin"]})).collect::<Vec<_>>(),
  "boundedSearch":true,"unmetRequirementsAreNotSatisfiedByProposals":true,"externalEffectsAuthorized":false}))
}
