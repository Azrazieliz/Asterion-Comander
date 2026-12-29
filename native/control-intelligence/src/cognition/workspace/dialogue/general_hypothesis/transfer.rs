//! Read-only application of frozen source-learned relational mechanisms to
//! new native inquiries. A prediction is constructed by binding the actual
//! learned conclusion to the original question and jointly proving its
//! antecedents (plus the unchanged question conjuncts). No candidate law or
//! answer is inserted in factual knowledge. Exact independent witnesses and
//! currently valid proof ancestry, not a stored qualification string, decide
//! whether a learned hypothesis can contribute.
use super::*;
use crate::cognition::workspace::query::{self, Projection};

struct Budget<'a>{work:u64,memory:u64,used:u64,spent:u64,opposition:BTreeMap<String,bool>,cancel:&'a AtomicBool}
impl<'a> Budget<'a>{
 fn new(work:u64,memory:u64,cancel:&'a AtomicBool)->Self{Self{work,memory,used:0,spent:0,opposition:BTreeMap::new(),cancel}}
 fn left(&self)->u64{self.work.saturating_sub(self.spent)}
 fn tick(&mut self,work:u64)->bool{if self.cancel.load(Ordering::Acquire)||work>self.left(){return false;}self.spent=self.spent.saturating_add(work);true}
 fn reserve(&mut self,v:&Value)->Result<bool,String>{let extent=crate::cognition::workspace::serialized_extent(v)?.saturating_mul(8);if extent>self.memory.saturating_sub(self.used){return Ok(false);}self.used=self.used.saturating_add(extent);Ok(true)}
 fn grant(&self)->Value{json!({"work":self.left(),"memoryBytes":self.memory.saturating_sub(self.used)})}
}
#[derive(Clone)]struct Admitted{pattern:Pattern,record:Value,fit:BTreeSet<String>,held:BTreeSet<String>,qualification:&'static str}
#[derive(Clone)]struct Route{query:Atom,equivalent:Atom,path:Value,opposed:bool}
#[derive(Clone)]struct Use{index:usize,arm:usize,route:Route,head:Atom,premises:Vec<Atom>,distinct:BTreeSet<String>}
#[derive(Clone,Default)]struct Plan{binding:Bindings,requirements:Vec<Atom>,uses:Vec<Use>}

fn original_root_set(v:&Value,field:&str)->BTreeSet<String>{v[field].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn variables_of(a:&Atom)->BTreeSet<String>{a.arguments.iter().flat_map(semantic::variables).collect()}
fn pattern(r:&Value)->Option<Pattern>{
 let p=Pattern{premises:decode(&r["premises"],"frozen hypothesis premises").ok()?,conclusion:decode(&r["conclusion"],"frozen hypothesis conclusion").ok()?,distinct_roles:decode(&r["sourceDistinctRoleVariables"],"frozen hypothesis identity restrictions").ok()?};
 if p.premises.is_empty()||p.premises.iter().any(|a|a.validate(false).is_err())||p.conclusion.validate(false).is_err()||p.premises.contains(&p.conclusion)||p.premises.contains(&p.conclusion.opposite()){return None;}
 let vars=p.premises.iter().flat_map(variables_of).collect::<BTreeSet<_>>();
 if vars!=p.distinct_roles||!variables_of(&p.conclusion).is_subset(&vars)||!connected(&p.premises,&p.conclusion)||digest("control.general-hypothesis-pattern",&json!(p)).ok().as_deref()!=r["hypothesisIdentity"].as_str(){return None;}
 Some(p)
}
fn raw_opposition(s:&Interaction,a:&Atom,b:&mut Budget<'_>)->Option<bool>{
 if !b.tick(1)||!s.knowledge.query_complete(std::slice::from_ref(a)){return None;}
 let opposite=a.opposite();let mut at=0usize;
 while let Some(slot)=s.knowledge.next_query_candidate(&opposite,at){if !b.tick(1){return None;}at=slot.saturating_add(1);if s.knowledge.beliefs.get(slot).and_then(Option::as_ref).is_some_and(|v|v.atom==opposite&&!v.epistemic.conditional()&&v.valid.contains(s.time)){return Some(true);}}
 Some(false)
}
fn exact_opposition(s:&Interaction,a:&Atom,b:&mut Budget<'_>)->Option<bool>{
 let key=a.key();if let Some(v)=b.opposition.get(&key){return Some(*v);}let mut opposed=raw_opposition(s,a,b)?;
 if !opposed&&role_equivalence_learning::has_scoped_contextual_role_evidence(s,&a.predicate,a.arguments.len()){
  let grant=b.grant();let mut cursor=Value::Null;let r=role_equivalence_learning::contextual_projection(s,a,&s.language,&mut cursor,&grant,b.cancel).ok()?;
  if !b.tick(r["workThisGrant"].as_u64().unwrap_or(0))||r["state"]!="complete"{return None;}
  for candidate in r["actualSourceQualifiedConceptCandidates"].as_array().into_iter().flatten(){if !b.tick(1){return None;}let target=decode::<Atom>(&candidate["atom"],"qualified equivalent opposition").ok()?;if candidate["actualAllRoleAndPolarityTransitionsSourcePaired"]==true&&role_equivalence_learning::replays_mapping_path(a,&target,&candidate["mappingPath"]){opposed|=raw_opposition(s,&target,b)?;}}
 }
 b.opposition.insert(key,opposed);Some(opposed)
}
fn exact_slot(s:&Interaction,a:&Atom,id:&str,b:&mut Budget<'_>)->Option<usize>{
 let mut at=0usize;while let Some(slot)=s.knowledge.next_query_candidate(a,at){if !b.tick(1){return None;}at=slot.saturating_add(1);if s.knowledge.beliefs.get(slot).and_then(Option::as_ref).is_some_and(|v|v.id==id&&v.atom==*a&&!v.epistemic.conditional()&&v.valid.contains(s.time)){return Some(slot);}}None
}
/// Exact source truth may be inferred by a nonconditional native rule. A
/// live root alone is insufficient: each proof node must remain current,
/// every original parent must survive and none may have explicit opposition.
fn independent_ancestry(s:&Interaction,slot:usize,b:&mut Budget<'_>,cache:&mut BTreeMap<usize,Option<BTreeSet<String>>>)->Option<BTreeSet<String>>{
 if let Some(v)=cache.get(&slot){return v.clone();}
 let mut agenda=vec![slot];let mut visited=BTreeSet::new();let mut roots=BTreeSet::new();
 while let Some(i)=agenda.pop(){if !visited.insert(i){continue;}if !b.tick(1){return None;}let node=s.knowledge.beliefs.get(i)?.as_ref()?;
  if node.epistemic.conditional()||!node.valid.contains(s.time)||exact_opposition(s,&node.atom,b)!=Some(false){cache.insert(slot,None);return None;}
  if node.rule.is_none(){if !node.parents.is_empty()||node.sources.is_empty(){cache.insert(slot,None);return None;}roots.extend(node.sources.iter().cloned());}
  else{if node.parents.is_empty(){// An unconditional native rule is not an independent observed premise.
    cache.insert(slot,None);return None;}
   for parent in &node.parents{if *parent>=s.knowledge.beliefs.len()||*parent==i{return None;}agenda.push(*parent);}
  }
 }
 if roots.is_empty(){return None;}cache.insert(slot,Some(roots.clone()));Some(roots)
}
fn exact_example_witness(s:&Interaction,row:&Value,b:&mut Budget<'_>)->Result<Option<(Atom,BTreeSet<String>)>,String>{
 let Some(id)=row["actualFactId"].as_str()else{return Ok(None);};let Ok(original)=decode::<Atom>(&row["originalAtom"],"retained original hypothesis witness")else{return Ok(None);};let Ok(atom)=decode::<Atom>(&row["atom"],"retained hypothesized witness reading")else{return Ok(None);};
 if original.validate(true).is_err()||atom.validate(true).is_err(){return Ok(None);}
 let Some(slot)=exact_slot(s,&original,id,b)else{return Ok(None);};let Some(belief)=s.knowledge.beliefs[slot].as_ref()else{return Ok(None);};let roots=original_root_set(row,"actualObservationRoots");
 if belief.rule.is_some()||belief.bases!=BTreeSet::from([id.to_owned()])||roots.is_empty()||belief.sources!=roots||exact_opposition(s,&original,b)!=Some(false){return Ok(None);}
 if atom!=original{let expected=original_root_set(row,"fixedRoleMappingRoots");let mut found=false;let mut at=0usize;
  while let Some(candidate)=s.knowledge.next_query_candidate(&atom,at){if !b.tick(1){break;}at=candidate.saturating_add(1);let Some(v)=s.knowledge.beliefs.get(candidate).and_then(Option::as_ref)else{continue;};if v.atom!=atom||v.epistemic.conditional()||!v.valid.contains(s.time)||!v.bases.contains(id)||!expected.is_subset(&v.sources){continue;}
   // The live projection API replays the original independently learned
   // role map and rejects withdrawn lexical source evidence.
   if role_equivalence_learning::live_equivalent_source_propositions(s,&atom,&v.id).contains(&original){found=true;break;}
  }
  if !found||exact_opposition(s,&atom,b)!=Some(false){return Ok(None);}
 }
 Ok(Some((atom,roots)))
}
fn different(p:&Pattern,binding:&Bindings)->bool{let mut seen=BTreeSet::new();p.distinct_roles.iter().all(|v|semantic::substitute(&json!({"var":v}),binding).is_ok_and(|a|semantic::variables(&a).is_empty()&&seen.insert(a.to_string())))}
/// Verify that the exact original observed head and all frozen antecedent
/// observations still instantiate the same candidate, with disjoint original
/// evidence. Replaying a fit never authorizes or confirms its conclusion.
fn example(s:&Interaction,p:&Pattern,row:&Value,b:&mut Budget<'_>)->Result<Option<BTreeSet<String>>,String>{
 let Ok(head)=decode::<Atom>(&row["head"],"retained observed hypothesis conclusion")else{return Ok(None);};let mut binding=Bindings::new();if head.validate(true).is_err()||!semantic::unify_atom(&p.conclusion,&head,&mut binding)?{return Ok(None);}
 let Some(witnesses)=row["witnesses"].as_array()else{return Ok(None);};let mut witnessed=vec![];let mut roots=BTreeSet::new();
 for witness in witnesses{let Some((atom,source))=exact_example_witness(s,witness,b)?else{return Ok(None);};witnessed.push(atom);roots.extend(source);}
 if witnessed.len()!=p.premises.len()+1||!witnessed.contains(&head)||roots!=original_root_set(row,"actualObservationRoots"){return Ok(None);}
 // The observed conclusion is *not* available as a premise witness.
 // Premises must use distinct original witness occurrences; their order
 // may differ between the source-disjoint fit and held replay records.
 let mut stack=witnessed.iter().enumerate().filter(|(_,a)|*a==&head).map(|(i,_)|(0usize,binding.clone(),BTreeSet::from([i]))).collect::<Vec<_>>();
 while let Some((i,state,used))=stack.pop(){if !b.tick(1){return Ok(None);}if i==p.premises.len(){if different(p,&state){return Ok(Some(roots));}continue;}
  for (j,w) in witnessed.iter().enumerate(){if !b.tick(1){return Ok(None);}if used.contains(&j){continue;}let mut next=state.clone();if semantic::unify_atom(&p.premises[i],w,&mut next)?{let mut assigned=used.clone();assigned.insert(j);stack.push((i+1,next,assigned));}}
 }
 Ok(None)
}
fn admit(s:&Interaction,r:&Value,b:&mut Budget<'_>)->Result<Option<Admitted>,String>{
 if !valid(r)||!matches!(r["status"].as_str(),Some("source-disjoint-validated-hypothesis"|"new-independent-prediction-supported"|"hypothesis-awaiting-independent-evidence")){return Ok(None);}
 let Some(p)=pattern(r)else{return Ok(None);};let mut fit=BTreeSet::new();let mut heads=BTreeSet::new();let mut fit_count=0usize;
 for row in r["fitExamples"].as_array().into_iter().flatten(){let Some(source)=example(s,&p,row,b)?else{continue;};if source.is_disjoint(&fit)&&heads.insert(row["head"].to_string()){fit.extend(source);fit_count+=1;}}
 if fit_count<2{return Ok(None);}
 let mut held=BTreeSet::new();
 for row in r["heldoutExamples"].as_array().into_iter().flatten(){let Some(source)=example(s,&p,row,b)?else{continue;};if source.is_disjoint(&fit)&&source.is_disjoint(&held)&&heads.insert(row["head"].to_string()){held.extend(source);}}
 // New generalization receipts use the same exact independently replayable
 // observation shape as original held examples, and are not used in fit.
 for row in r["actualFreshGeneralizationEvaluations"].as_array().into_iter().flatten().filter(|v|v["supportsPrediction"]==true){let Some(source)=example(s,&p,&row["exactIndependentExample"],b)?else{continue;};if source.is_disjoint(&fit)&&source.is_disjoint(&held)&&heads.insert(row["exactIndependentExample"]["head"].to_string()){held.extend(source);}}
 let qualification=if held.is_empty(){"current-fit-only-conjecture"}else{"independent-current-source-supported-hypothesis"};
 // A previously reported refutation is never silently ignored. If current
 // revalidation was incomplete, this candidate does not become an answer.
 if b.left()==0||b.cancel.load(Ordering::Acquire){return Ok(None);}
 Ok(Some(Admitted{pattern:p,record:r.clone(),fit,held,qualification}))
}
fn predicate(a:&Atom,b:&Atom)->bool{a.predicate==b.predicate&&a.negative==b.negative&&a.arguments.len()==b.arguments.len()}
fn usable(r:&Value,atom:&Atom)->bool{r["conclusion"]["predicate"]==atom.predicate&&r["conclusion"]["negative"]==atom.negative&&r["conclusion"]["arguments"].as_array().is_some_and(|v|v.len()==atom.arguments.len())}
fn routes(s:&Interaction,a:&Atom,allow_opposite:bool,b:&mut Budget<'_>)->Result<Vec<Route>,String>{
 let mut out=vec![];let mut original=vec![(a.clone(),false)];if allow_opposite{original.push((a.opposite(),true));}
 for (q,opposed) in original{out.push(Route{query:a.clone(),equivalent:q.clone(),path:Value::Null,opposed});
  if b.left()==0||!role_equivalence_learning::has_scoped_contextual_role_evidence(s,&q.predicate,q.arguments.len()){continue;}
  let grant=b.grant();let mut cursor=Value::Null;let r=role_equivalence_learning::contextual_projection(s,&q,&s.language,&mut cursor,&grant,b.cancel)?;
  let work=r["workThisGrant"].as_u64().unwrap_or(0);if !b.tick(work)||r["state"]!="complete"{continue;}
  let mut variants=BTreeMap::<(String,usize),Vec<(Atom,Value)>>::new();
  for row in r["actualSourceQualifiedConceptCandidates"].as_array().into_iter().flatten(){if !b.tick(1){break;}let Ok(atom)=decode::<Atom>(&row["atom"],"independent source-qualified hypothesis language reading")else{continue;};if atom.validate(false).is_err()||row["actualAllRoleAndPolarityTransitionsSourcePaired"]!=true||!role_equivalence_learning::replays_mapping_path(&q,&atom,&row["mappingPath"]){continue;}
   let v=variants.entry((atom.predicate.clone(),atom.arguments.len())).or_default();if !v.iter().any(|(a,_)|a==&atom){v.push((atom,row.clone()));}
  }
  // In the same native signature, competing independently possible role
  // alignments are not collapsed to whichever one predicts an answer.
  for (_,v) in variants{if let [(equivalent,witness)]=v.as_slice(){out.push(Route{query:a.clone(),equivalent:equivalent.clone(),path:witness.clone(),opposed});}}
 }
 Ok(out)
}
fn extend(plan:&Plan,arm:usize,route:&Route,index:usize,h:&Admitted,used:&BTreeSet<String>)->Result<Option<Plan>,String>{
 if !predicate(&route.equivalent,&h.pattern.conclusion){return Ok(None);}
 let mut names=used.clone();names.extend(plan.binding.keys().cloned());for a in &plan.requirements{names.extend(variables_of(a));}
 let mut rename=Bindings::new();let mut distinct=BTreeSet::new();
 for v in &h.pattern.distinct_roles{let mut n=format!("hypothesis:{arm}:{index}:{v}");while !names.insert(n.clone()){n.push('_');}rename.insert(v.clone(),json!({"var":n}));distinct.insert(n);}
 let head=semantic::substitute_atom(&h.pattern.conclusion,&rename)?;let premises=h.pattern.premises.iter().map(|a|semantic::substitute_atom(a,&rename)).collect::<Result<Vec<_>,_>>()?;
 let mut p=plan.clone();if !semantic::unify_atom(&route.equivalent,&head,&mut p.binding)?{return Ok(None);}
 p.requirements.extend(premises.iter().cloned());p.uses.push(Use{index,arm,route:route.clone(),head,premises,distinct});Ok(Some(p))
}
fn original_bindings(queries:&[Atom],b:&Bindings)->Result<Option<Bindings>,String>{let mut out=Bindings::new();for name in queries.iter().flat_map(variables_of).collect::<BTreeSet<_>>(){let v=semantic::substitute(&json!({"var":name}),b)?;if !semantic::variables(&v).is_empty(){return Ok(None);}out.insert(name,v);}Ok(Some(out))}
fn excluded(b:&Bindings,e:&Value)->bool{!e.is_null()&&b.values().any(|v|v==e||e.as_array().is_some_and(|rows|rows.contains(v)))}
fn proof_status(s:&Interaction,a:&Atom,b:&mut Budget<'_>)->Option<&'static str>{if !b.tick(1)||!s.knowledge.query_complete(std::slice::from_ref(a)){return None;}let mut yes=false;let mut no=false;let mut at=0;
 while let Some(slot)=s.knowledge.next_query_candidate(a,at){if !b.tick(1){return None;}at=slot.saturating_add(1);let Some(w)=s.knowledge.beliefs.get(slot).and_then(Option::as_ref)else{continue;};if w.epistemic.conditional()||!w.valid.contains(s.time){continue;}yes|=w.atom==*a;no|=w.atom==a.opposite();}
 Some(match(yes,no){(true,true)=>"inconsistent",(true,false)=>"supported",(false,true)=>"refuted",_=>"unknown"})
}
/// Apply all selected learned mechanisms and actual unchanged question arms
/// in one conjunctive query. An answer must preserve the original binding
/// tuple, each hypothesis's distinct-role constraint and independent source
/// disjointness. No union of unrelated partial bindings is ever reported.
fn evaluate(s:&Interaction,queries:&[Atom],q:&Value,plan:&Plan,hypotheses:&[Admitted],b:&mut Budget<'_>,cache:&mut BTreeMap<usize,Option<BTreeSet<String>>>)->Result<Vec<Value>,String>{
 if plan.uses.is_empty()||!b.tick(1){return Ok(vec![]);}
 let terms=plan.requirements.iter().map(|a|semantic::substitute_atom(a,&plan.binding)).collect::<Result<Vec<_>,_>>()?;
 if terms.is_empty()||!s.knowledge.query_complete(&terms){return Ok(vec![]);}
 let result=query::execute(&s.knowledge,&terms,s.time,None,&b.grant(),Projection::Bindings,None,b.cancel)?;
 if !b.tick(result["progress"]["workThisGrant"].as_u64().unwrap_or(0))||result["complete"]!=true||result["answer"]["closureComplete"]!=true{return Ok(vec![]);}
 let mut out=vec![];
 for solution in result["answer"]["solutions"].as_array().into_iter().flatten(){if !b.tick(1){break;}let bindings=decode::<Bindings>(&solution["bindings"],"current hypothetical mechanism source binding")?;let mut full=plan.binding.clone();for(k,v)in bindings{if full.get(&k).is_some_and(|old|old!=&v){return Err("E_INTEGRITY: conflicting native hypothesis binding aliases".into());}full.insert(k,v);}
  let Some(projected)=original_bindings(queries,&full)?else{continue;};if excluded(&projected,&q["excludedBinding"]){continue;}
  let mut witnesses=vec![];let mut all=vec![];let mut valid=true;
  let Some(evidence)=solution["evidence"].as_array()else{continue;};if evidence.len()!=terms.len(){continue;}
  for (term,row) in terms.iter().zip(evidence){let ground=semantic::substitute_atom(term,&full)?;if ground.validate(true).is_err()||row["atom"]!=json!(ground)||row["supportsRequestedPolarity"]!=true{valid=false;break;}
   let Some(id)=row["belief"].as_str()else{valid=false;break;};let Some(slot)=exact_slot(s,&ground,id,b)else{valid=false;break;};let Some(roots)=independent_ancestry(s,slot,b,cache)else{valid=false;break;};all.push((ground.clone(),roots.clone()));witnesses.push(json!({"actualCurrentProofBelief":row,"actualExactOriginalObservationRoots":roots,"actualDerivedAncestryRechecked":true}));}
  if !valid{continue;}
  let mut applied=vec![];let mut conclusions=vec![];
  for u in &plan.uses{let h=&hypotheses[u.index];let mut seen=BTreeSet::new();if !u.distinct.iter().all(|v|semantic::substitute(&json!({"var":v}),&full).is_ok_and(|x|semantic::variables(&x).is_empty()&&seen.insert(x.to_string()))){valid=false;break;}
   let head=semantic::substitute_atom(&u.head,&full)?;let original=semantic::substitute_atom(&u.route.query,&full)?;let Some(target_status)=proof_status(s,&if u.route.opposed{original.opposite()}else{original.clone()},b)else{valid=false;break;};
   let Some(canonical_status)=proof_status(s,&head,b)else{valid=false;break;};
   // Direct evidence outranks conjecture, including explicit opposition in
   // either the original or independently mapped native relation.
   if target_status!="unknown"||canonical_status!="unknown"||exact_opposition(s,&head,b)!=Some(false)||exact_opposition(s,&head.opposite(),b)!=Some(false){valid=false;break;}
   let mut roots=BTreeSet::new();let mut checks=vec![];for a in &u.premises{let ground=semantic::substitute_atom(a,&full)?;let Some((_,w))=all.iter().find(|(atom,_)|atom==&ground)else{valid=false;break;};roots.extend(w.iter().cloned());checks.push(ground);}
   if !valid||roots.is_empty()||!roots.is_disjoint(&h.fit)||!roots.is_disjoint(&h.held){valid=false;break;}
   // Frozen examples and original predictions are not reconstructed as a
   // fresh mechanism transfer just because the user asks for them again.
   if ["fitExamples","heldoutExamples"].iter().any(|k|h.record[*k].as_array().into_iter().flatten().any(|row|row["head"]==json!(head))){valid=false;break;}
   let result=if u.route.opposed{original.opposite()}else{original};conclusions.push(result.clone());applied.push(json!({"actualOriginalQueryArm":u.arm,"hypothesisIdentity":h.record["hypothesisIdentity"],"hypothesisQualification":h.qualification,"actualFrozenPattern":h.pattern,"actualQualifiedRoleTransferWitness":u.route.path,"actualGroundedCandidateConclusion":head,"actualOriginalQueryCandidateConclusion":result,"supportsRequestedPolarity":!u.route.opposed,"actualGroundedPremises":checks,"actualIndependentCurrentPremiseObservationRoots":roots,"actualRevalidatedFitObservationRoots":h.fit,"actualRevalidatedHeldoutObservationRoots":h.held,"actualSourceAndBindingTransferEstablished":true,"successfulTransferEstablished":false,"hypothesisNotObservedConclusion":true}));
  }
  if !valid||applied.is_empty(){continue;}
  let row=json!({"originalQueryBinding":projected,"actualConditionalConclusions":conclusions,"actualJointOriginalQuestionPremiseWitnesses":witnesses,"actualFrozenNativeMechanismApplications":applied,"actualCompleteOriginalConjunctiveBindingScope":true,"actualNoCandidateLawInstalled":true,"actualHypotheticalConclusionNotVerified":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});if !b.reserve(&row)?{break;}if !out.contains(&row){out.push(row);}
 }
 Ok(out)
}
fn draft_plans(s:&Interaction,queries:&[Atom],q:&Value,h:&[Admitted],ranges:&[Vec<Route>],b:&mut Budget<'_>,cache:&mut BTreeMap<usize,Option<BTreeSet<String>>>)->Result<Vec<Value>,String>{
 let taken=queries.iter().flat_map(variables_of).collect::<BTreeSet<_>>();let mut frontier=vec![(0usize,Plan::default())];let mut out=vec![];
 while let Some((arm,plan))=frontier.pop(){if !b.tick(1){break;}
  if arm==queries.len(){out.extend(evaluate(s,queries,q,&plan,h,b,cache)?);continue;}
  // A factual conjunct is retained unless a particular learned premise
  // replacement is explicitly being evaluated. Whole-question combinations
  // allow multiple applicable transferred mechanisms, not only one arm.
  let mut factual=plan.clone();factual.requirements.push(queries[arm].clone());frontier.push((arm+1,factual));
  for route in &ranges[arm]{for(index,hypothesis)in h.iter().enumerate(){if !b.tick(1){break;}if let Some(next)=extend(&plan,arm,route,index,hypothesis,&taken)?{
     // Count only actually resident frontier states against the available
     // host memory. No fixed topology cap defines the learned capability.
     let shape=json!([next.binding,next.requirements,next.uses.iter().map(|u|json!([u.index,u.arm,u.head,u.premises])).collect::<Vec<_>>()]);if b.reserve(&shape)?{frontier.push((arm+1,next));}
   }}}
 }
 Ok(out)
}

/// The same frozen learned DAG used for ordinary conditional answers can
/// learn from the later original observed outcome, even if the exact entity
/// was never among the old proposed cases. The new outcome is admitted only
/// after its independent premises and the original frozen fit are verified.
/// No part of this held observation changes the learned premise structure.
fn independent_observed_example(s:&Interaction,h:&Admitted,actual:&Observation,b:&mut Budget<'_>)->Result<Option<Value>,String>{
 let predicted=if predicate(&h.pattern.conclusion,&actual.atom){actual.atom.clone()}else if predicate(&h.pattern.conclusion,&actual.atom.opposite()){actual.atom.opposite()}else{return Ok(None);};
 let mut binding=Bindings::new();if !semantic::unify_atom(&h.pattern.conclusion,&predicted,&mut binding)?{return Ok(None);}
 if !actual.roots.is_disjoint(&h.fit)||!actual.roots.is_disjoint(&h.held)||actual.roots.is_empty()||["fitExamples","heldoutExamples"].iter().any(|k|h.record[*k].as_array().into_iter().flatten().any(|r|r["head"]==json!(predicted))){return Ok(None);}
 let Some((verified,observed_roots))=exact_example_witness(s,&evidence(actual),b)?else{return Ok(None);};if verified!=actual.atom||observed_roots!=actual.roots{return Ok(None);}
 let premises=h.pattern.premises.iter().map(|a|semantic::substitute_atom(a,&binding)).collect::<Result<Vec<_>,_>>()?;
 if !s.knowledge.query_complete(&premises)||!b.tick(1){return Ok(None);}
 let result=query::execute(&s.knowledge,&premises,s.time,None,&b.grant(),Projection::Bindings,None,b.cancel)?;
 if !b.tick(result["progress"]["workThisGrant"].as_u64().unwrap_or(0))||result["complete"]!=true||result["answer"]["closureComplete"]!=true{return Ok(None);}
 for solution in result["answer"]["solutions"].as_array().into_iter().flatten(){if !b.tick(1){break;}let mut combined=binding.clone();let extra=decode::<Bindings>(&solution["bindings"],"frozen candidate novel held source binding")?;for(k,v)in extra{if combined.get(&k).is_some_and(|a|a!=&v){return Err("E_INTEGRITY: novel original hypothesis observation binding changed".into());}combined.insert(k,v);}if !different(&h.pattern,&combined){continue;}
  let Some(rows)=solution["evidence"].as_array()else{continue;};if rows.len()!=premises.len(){continue;}
  let mut witnesses=vec![];let mut source=BTreeSet::new();let mut valid=true;
  for (p,row) in premises.iter().zip(rows){let ground=semantic::substitute_atom(p,&combined)?;if ground.validate(true).is_err()||row["atom"]!=json!(ground)||row["supportsRequestedPolarity"]!=true{valid=false;break;}
   let Some(id)=row["belief"].as_str()else{valid=false;break;};let Some(slot)=exact_slot(s,&ground,id,b)else{valid=false;break;};let Some(v)=s.knowledge.beliefs[slot].as_ref()else{valid=false;break;};
   // Independent qualification uses original observed facts, rather than a
   // derived prediction or a rule that was itself learned from the outcome.
   if v.rule.is_some()||v.id==actual.identity||!v.sources.is_disjoint(&actual.roots)||!v.sources.is_disjoint(&h.fit)||!v.sources.is_disjoint(&h.held)||v.sources.is_empty(){valid=false;break;}
   let receipt=json!({"actualFactId":v.id,"atom":v.atom,"originalAtom":v.atom,"actualObservationRoots":v.sources,"fixedRoleMappingRoots":[]});let Some((_,roots))=exact_example_witness(s,&receipt,b)?else{valid=false;break;};source.extend(roots);witnesses.push(receipt);
  }
  if !valid||witnesses.is_empty()||!source.is_disjoint(&actual.roots){continue;}source.extend(actual.roots.iter().cloned());witnesses.push(evidence(actual));
  return Ok(Some(json!({"schema":"asterion.control.frozen-hypothesis-new-original-observation/1","prediction":predicted,"actualObservation":evidence(actual),"supportsPrediction":actual.atom==predicted,"exactIndependentExample":{"head":actual.atom,"binding":combined,"actualObservationRoots":source,"witnesses":witnesses},"actualNoFrozenPremiseOrHeadStructureChanged":true,"actualOriginalPremisesIndependentOfNewObservation":true,"actualCurrentFitAndHeldSourcesDisjoint":true,"newSource":s.source,"worldFactsAsserted":false,"ruleActivated":false,"externalEffectsAuthorized":false})));
 }
 Ok(None)
}
pub(super) fn observe_new(s:&mut Interaction,grant:&Value,budget:u64,cancel:&AtomicBool)->Result<(),String>{
 if s.phase!="done"||s.meaning["act"]!="assert"||!registered_utterance(&s.source)||budget==0{return Ok(());}
 let mut b=Budget::new(budget,grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4,cancel);
 let mut original=vec![];
 // A source posting provides an indexed exact source view on large retained
 // knowledge. Otherwise stop the scan at the actual grant; no absence claim.
 if let Some(slots)=s.knowledge.source_dependency_postings(&s.source){let mut ids=BTreeSet::new();for &i in slots{if !b.tick(1){break;}let Some(v)=s.knowledge.beliefs.get(i).and_then(Option::as_ref)else{continue;};if v.rule.is_none()&&!v.epistemic.conditional()&&v.valid.contains(s.time)&&v.sources.contains(&s.source)&&ids.insert(v.id.clone()){
   let f=Fact{id:v.id.clone(),atom:v.atom.clone(),epistemic:v.epistemic.clone(),sources:v.sources.iter().cloned().collect(),valid:v.valid.clone()};if let Some(row)=observation(s,&f){original.push(row);}
  }}}
 else{for a in atoms(&s.meaning).unwrap_or_default(){if !b.tick(1){break;}let mut at=0;while let Some(slot)=s.knowledge.next_query_candidate(&a,at){if !b.tick(1){break;}at=slot.saturating_add(1);let Some(v)=s.knowledge.beliefs.get(slot).and_then(Option::as_ref)else{continue;};if v.rule.is_none()&&v.atom==a&&v.sources.contains(&s.source)&&!v.epistemic.conditional()&&v.valid.contains(s.time){let f=Fact{id:v.id.clone(),atom:v.atom.clone(),epistemic:v.epistemic.clone(),sources:v.sources.iter().cloned().collect(),valid:v.valid.clone()};if let Some(row)=observation(s,&f){original.push(row);}}}}}
 let mut records=retained(s);let mut updates=vec![];
 for r in &mut records{if b.left()==0{break;}if !original.iter().any(|a|usable(r,&a.atom)||usable(r,&a.atom.opposite())){continue;}
  let Some(h)=admit(s,r,&mut b)?else{continue;};let mut prior=actual_roots_in(&r["actualFreshGeneralizationEvaluations"]);prior.extend(actual_roots_in(&r["newIndependentObservationEvaluation"]));
  let mut observations=vec![];for actual in &original{if !actual.roots.is_disjoint(&prior){continue;}if let Some(row)=independent_observed_example(s,&h,actual,&mut b)?{let roots=actual_roots_in(&row["exactIndependentExample"]);if !roots.is_disjoint(&prior){continue;}prior.extend(roots);observations.push(row);}}
  if observations.is_empty(){continue;}
  let mut history=r["actualFreshGeneralizationEvaluations"].as_array().cloned().unwrap_or_default();
  // Retain original outcomes without silently discarding an earlier
  // contradiction to make a mechanism appear stronger. If the stored
  // historical observation cannot fit the host resident grant, preserve
  // the incumbent and report that the new receipt was not retained.
  for row in observations{let mut candidate=r.clone();let mut next=history.clone();next.push(row.clone());candidate["actualFreshGeneralizationEvaluations"]=json!(next);if row["supportsPrediction"]==false{candidate["status"]=json!("refuted");}else if candidate["status"]!="refuted"{candidate["status"]=json!("new-independent-prediction-supported");}
   let candidate=seal(candidate)?;if !valid(&candidate)||!b.reserve(&candidate)?{continue;}history=next;*r=candidate;updates.push(json!({"hypothesisIdentity":r["hypothesisIdentity"],"status":r["status"],"actualFreshFrozenPatternObservation":row,"ruleActivated":false}));}
 }
 if !updates.is_empty(){let admitted=retain(s,records);updates.retain(|row|row["hypothesisIdentity"].as_str().is_some_and(|id|admitted.contains(id)));s.answers["actualFreshHypothesisGeneralizationUpdates"]=json!(updates);if updates.is_empty(){if b.spent>0{experience(s,"semantic.frozen-mechanism-novel-source-evaluation",b.spent,None,Value::Null);}return Ok(());}let text=match s.language.as_str(){"fr"=>"Cette observation indépendante permet aussi d'évaluer une hypothèse antérieure sur un cas inédit.","de"=>"Diese unabhängige Beobachtung prüft auch eine frühere Hypothese an einem neuen Fall.","ja"=>"今回の独立した観察は、以前の仮説を新しい事例で検証するものでもあります。",_=>"This independent observation also evaluates an earlier hypothesis on a new case."};s.responses.push(json!({"text":text,"basis":"frozen-source-hypothesis-evaluation"}));}
 if b.spent>0{experience(s,"semantic.frozen-mechanism-novel-source-evaluation",b.spent,None,Value::Null);}Ok(())
}

fn surface(s:&Interaction,rows:&[Value],q:&Value,grant:&Value,b:&mut Budget<'_>)->Result<Option<(String,Value)>,String>{
 let mut positive=BTreeMap::<String,Atom>::new();let mut qualification=BTreeMap::<String,bool>::new();let mut reasons=BTreeMap::<String,Vec<Atom>>::new();
 for row in rows{for item in row["actualFrozenNativeMechanismApplications"].as_array().into_iter().flatten(){let Ok(a)=decode::<Atom>(&item["actualOriginalQueryCandidateConclusion"],"native conditional inquiry conclusion")else{continue;};let k=a.key();positive.entry(k.clone()).or_insert(a);let held=item["hypothesisQualification"]=="independent-current-source-supported-hypothesis";qualification.entry(k.clone()).and_modify(|v|*v|=held).or_insert(held);if let Ok(premises)=decode::<Vec<Atom>>(&item["actualGroundedPremises"],"source hypothesis explanation premises"){reasons.entry(k).or_insert(premises);}}}
 if positive.is_empty(){return Ok(None);}
 let mut text=match s.language.as_str(){"fr"=>"Une hypothèse issue d'observations antérieures donne cependant des possibilités conditionnelles, pas des faits établis :".to_owned(),"de"=>"Eine aus früheren Beobachtungen gebildete Hypothese liefert jedoch bedingte Möglichkeiten, keine feststehenden Tatsachen:".to_owned(),"ja"=>"過去の観察から得た仮説には、確定事実ではない次の条件付き可能性があります。".to_owned(),_=>"An earlier observation-derived hypothesis does provide conditional possibilities, not established facts:".to_owned()};
 let mut rendered=vec![];let mut conflicting=false;
 for (key,a) in &positive{if !b.tick(16){break;}let opposed=positive.contains_key(&a.opposite().key());conflicting|=opposed;
  let mut render_grant=grant.clone();render_grant["work"]=json!(b.left());render_grant["memoryBytes"]=json!(b.memory.saturating_sub(b.used));let atom_text=match suggestion_text(s,a,&render_grant,b.cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>break,Err(e)=>return Err(e)};let label=if qualification.get(key)==Some(&true){match s.language.as_str(){"fr"=>"hypothèse appuyée par des observations indépendantes", "de"=>"Hypothese mit unabhängigen Beobachtungen", "ja"=>"独立観察の裏付けがある仮説",_=>"hypothesis with independent supporting observations"}}else{match s.language.as_str(){"fr"=>"conjecture à vérifier", "de"=>"zu prüfende Vermutung", "ja"=>"検証が必要な仮説",_=>"conjecture awaiting independent evidence"}};
  let mut proof_text=vec![];let mut proof_atoms=vec![];for premise in reasons.get(key).into_iter().flatten(){if !b.tick(16){break;}let mut local=grant.clone();local["work"]=json!(b.left());local["memoryBytes"]=json!(b.memory.saturating_sub(b.used));let value=match suggestion_text(s,premise,&local,b.cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>break,Err(e)=>return Err(e)};proof_text.push(value);proof_atoms.push(premise.clone());}
  let explanation=if proof_text.is_empty(){String::new()}else{format!(" {} {}",match s.language.as_str(){"fr"=>"Éléments d'appui :","de"=>"Voraussetzungen:","ja"=>"根拠：",_=>"Supporting premises:"},proof_text.join("; "))};
  text.push_str(&format!("\n• {atom_text} ({label}).{explanation}"));rendered.push(json!({"actualConditionalProposition":a,"actualNativeSurface":atom_text,"actualCommunicatedPremises":proof_atoms,"actualCommunicatedPremiseSurfaces":proof_text,"competingHypothesisPredictsExplicitOpposite":opposed}));
 }
 if rendered.is_empty(){return Ok(None);}if conflicting{text.push_str(match s.language.as_str(){"fr"=>"\nDes hypothèses concurrentes prédisent des conclusions opposées : il faut une observation qui les départage.","de"=>"\nKonkurrierende Hypothesen sagen Gegensätzliches voraus; eine unterscheidende Beobachtung ist nötig.","ja"=>"\n競合仮説は互いに反対の結論を予測するため、区別するための観察が必要です。",_=>"\nCompeting hypotheses predict opposite conclusions; a discriminating observation is needed."});}
 if q["act"]=="native-task-condition-observation-suggestion"{text.push_str(match s.language.as_str(){"fr"=>"\nÀ vérifier avant toute action.","de"=>"\nVor einer Handlung muss dies geprüft werden.","ja"=>"\n行動の前に確認が必要です。",_=>"\nThese are observations to verify before any action."});}
 if q["act"]=="count-query"{text.push_str(match s.language.as_str(){"fr"=>"\nCes possibilités ne sont pas incluses dans le nombre vérifié.","de"=>"\nDiese Möglichkeiten zählen nicht zur bestätigten Anzahl.","ja"=>"\nこれらの可能性は確認済みの件数には含まれていません。",_=>"\nThese possibilities do not change the verified count."});}
 Ok(Some((text,json!({"actualSourceConditionedHypothesisSurfaces":rendered,"actualConditionalOppositionPresent":conflicting,"actualAllConditionalPropositionsCommunicated":positive.len()==rendered.len(),"actualNativeIncumbentAnswerUnchanged":true,"actualHypothesesNotWorldFacts":true}))))
}
pub(super) fn answer(s:&mut Interaction,grant:&Value,budget:u64,cancel:&AtomicBool)->Result<(),String>{
 if !matches!(s.phase.as_str(),"done"|"blocked"|"awaiting-action")||budget==0||!s.answers.is_object()||s.answers["actualCurrentFrozenNativeMechanismTransfer"].is_object(){return Ok(());}
 let mut q=if let Some(q)=discourse_purpose::exact_query_descriptor(&s.meaning,&s.answers).filter(|q|q["exactNativeQueryScopeVerified"]==true&&discourse_purpose::original_query_references_live(s,q)){q}else{
  // A task-condition suggestion is not an ordinary factual answer or
  // action. Use actual independently established retained task roles.
  let mut conditions=vec![];if matches!(s.meaning["act"].as_str(),Some("goal"|"goal-deliberation")){for atom in atoms(&s.meaning).unwrap_or_default(){if atom.validate(true).is_ok()&&!conditions.contains(&atom){conditions.push(atom);}}}if let Some(task)=s.discourse["sourceSemanticTaskContinuity"].as_array().into_iter().flatten().find(|r|r["taskSource"]==s.source){for c in task["conditions"].as_array().into_iter().flatten(){if let Ok(atom)=decode::<Atom>(c.get("qualifiedCanonicalReading").and_then(|v|v.get("atom")).filter(|v|!v.is_null()).unwrap_or(&c["atom"]),"retained native task condition"){if atom.validate(true).is_ok()&&!conditions.contains(&atom){conditions.push(atom);}}}}
  if conditions.is_empty(){return Ok(());}json!({"act":"native-task-condition-observation-suggestion","atoms":conditions,"externalEffectsAuthorized":false})
 };
 let task=q["act"]=="native-task-condition-observation-suggestion";
 if !task&&!matches!(q["act"].as_str(),Some("query"|"count-query"|"alternative-query")){return Ok(());}if !task&&matches!(s.answers["status"].as_str(),Some("refuted"|"inconsistent")){return Ok(());}
 let queries=decode::<Vec<Atom>>(&q["atoms"],"actual original source hypothesis inquiry")?;if queries.is_empty()||queries.iter().any(|a|a.validate(false).is_err()){return Ok(());}
 if !task&&!queries.iter().any(|a|!variables_of(a).is_empty())&&s.answers["status"]=="supported"&&q["act"]!="alternative-query"{return Ok(());}
 let mut b=Budget::new(budget,grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4,cancel);let records=retained(s);if records.is_empty(){return Ok(());}
 let separated=task||q["act"]=="alternative-query";let mut route_groups=vec![];
 for a in &queries{route_groups.push(routes(s,a,separated||queries.len()==1,&mut b)?);}
 let mut hypotheses=vec![];for r in &records{if b.left()==0{break;}if !route_groups.iter().flatten().any(|a|usable(r,&a.equivalent)){continue;}if let Some(h)=admit(s,r,&mut b)?{hypotheses.push(h);}}
 if hypotheses.is_empty(){if b.spent>0{experience(s,"semantic.source-hypothesis-novel-query-transfer",b.spent,None,Value::Null);}return Ok(());}
 let mut cache=BTreeMap::new();let mut rows=vec![];
 if separated{for (i,a) in queries.iter().enumerate(){if b.left()==0{break;}let mut local=q.clone();local["atoms"]=json!([a]);let mut acquired=draft_plans(s,std::slice::from_ref(a),&local,&hypotheses,std::slice::from_ref(&route_groups[i]),&mut b,&mut cache)?;for row in &mut acquired{for application in row["actualFrozenNativeMechanismApplications"].as_array_mut().into_iter().flatten(){application["actualOriginalQueryArm"]=json!(i);}}rows.extend(acquired);}}
 else{rows=draft_plans(s,&queries,&q,&hypotheses,&route_groups,&mut b,&mut cache)?;}
 let mut unique=BTreeSet::new();rows.retain(|v|unique.insert(v.to_string()));
 if !rows.is_empty(){let rendered=surface(s,&rows,&q,grant,&mut b)?;q["actualOriginalSource"]=json!(s.source);s.answers["actualCurrentFrozenNativeMechanismTransfer"]=json!({"schema":"asterion.control.readonly-frozen-mechanism-novel-inquiry/1","actualOriginalInquiry":q,"actualOriginalKnowledgeRevision":s.knowledge.revision,"actualNovelConditionalBindingProofs":rows,"actualNativeIncumbentAnswerUnchanged":true,"actualNoCandidateLawInstalled":true,"actualNoCompletenessClaimForHypothesisEnumeration":true,"actualConditionalOnlyNotIndependentlyObserved":true,"actualConditionalObservationsNotVerifiedCount":true,"actualTaskObservationSuggestionOnly":task,"actualSourceAndBindingTransferEstablished":true,"successfulTransferEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
  if task{let suggestions=s.answers["actualCurrentFrozenNativeMechanismTransfer"]["actualNovelConditionalBindingProofs"].clone();s.answers["sourceQualifiedHypothesisSuggestions"]=json!(suggestions.as_array().into_iter().flatten().map(|row|json!({"actualReadOnlySourceConditionTransfer":row,"suggestedObservationNotExecution":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false})).collect::<Vec<_>>());}
  if let Some((text,receipt))=rendered{s.answers["actualCurrentFrozenNativeMechanismTransfer"]["actualNativeConditionalRealization"]=receipt;s.responses.push(json!({"text":text,"basis":"source-qualified-hypothesis-transfer"}));}
 }
 if b.spent>0{experience(s,"semantic.source-hypothesis-novel-query-transfer",b.spent,None,Value::Null);}Ok(())
}
