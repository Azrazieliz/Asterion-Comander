//! Automatic source-bound hypothesis feedback from later owner statements.
//! A new observation can contradict or independently support a remembered
//! pattern without the owner asking for discovery again. The native
//! structural unifier verifies its antecedents; no hypothesis is activated.
use super::*;
const MAX_FACTS:usize=2048;const MAX_WORK:usize=8192;
fn case_witnesses<'a>(premises:&[Atom],at:usize,bindings:&Bindings,index:&BTreeMap<&str,Vec<&'a Fact>>,excluded:&BTreeSet<String>,witnesses:&mut Vec<&'a Fact>,used:&mut usize,limit:usize,cancel:&AtomicBool)->Result<Option<Bindings>,String>{
 if at==premises.len(){return Ok(Some(bindings.clone()));}
 if *used>=limit||cancel.load(Ordering::Acquire){return Ok(None);}
 let premise=&premises[at];
 for fact in index.get(premise.predicate.as_str()).into_iter().flatten(){
  if *used>=limit||cancel.load(Ordering::Acquire){break;}*used+=1;
  if fact.sources.iter().any(|r|excluded.contains(r)){continue;}
  let mut next=bindings.clone();if !semantic::unify_atom(premise,&fact.atom,&mut next)?{continue;}
  witnesses.push(*fact);
  if let Some(result)=case_witnesses(premises,at+1,&next,index,excluded,witnesses,used,limit,cancel)?{return Ok(Some(result));}
  witnesses.pop();
 }
 Ok(None)
}
fn witness(f:&Fact)->Value{json!({"fact":f.id,"atom":f.atom,"sources":f.sources})}
pub(super) fn observe(s:&mut Interaction,budget:usize,cancel:&AtomicBool)->Result<(),String>{
 if !matches!(s.phase.as_str(),"done"|"blocked"){return Ok(());}
 let mut catalog=s.discourse["lastDiscoveredPatterns"].clone();
 if catalog["schema"]!="asterion.control.relational-pattern-discovery/1"{return Ok(());}
 let mut queue=catalog["pendingFeedbackSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();
 if s.meaning["act"]=="assert"&&s.answers["closureComplete"]==true&&registered_utterance(&s.source)&&(catalog["lastFeedbackSource"]!=s.source||catalog["lastFeedbackRevision"]!=s.knowledge.revision)&&!queue.contains(&s.source){
  queue.push(s.source.clone());if queue.len()>32{queue.remove(0);catalog["omittedFeedbackSources"]=json!(catalog["omittedFeedbackSources"].as_u64().unwrap_or(0)+1);}
 }
 if queue.is_empty(){return Ok(());}
 let limit=budget.min(MAX_WORK);let examined=s.knowledge.bases.len().min(MAX_FACTS);
 if limit<examined.saturating_mul(2).saturating_add(128)||cancel.load(Ordering::Acquire)||!s.answers.is_object(){catalog["pendingFeedbackSources"]=json!(queue);s.discourse["lastDiscoveredPatterns"]=catalog;return Ok(());}
 let source=queue[0].clone();
 let start=if catalog["feedbackCursor"]["source"]==source{catalog["feedbackCursor"]["nextPattern"].as_u64().unwrap_or(0)as usize}else{0};
 let Some(patterns)=catalog["hypotheses"].as_array_mut()else{return Ok(());};
 let observed=s.knowledge.bases.iter().rev().take(MAX_FACTS).filter(|f|f.sources.first()==Some(&source)&&f.valid.contains(s.time)&&!f.epistemic.conditional()).collect::<Vec<_>>();
 if observed.is_empty(){queue.remove(0);catalog["pendingFeedbackSources"]=json!(queue);catalog["feedbackCursor"]=Value::Null;s.discourse["lastDiscoveredPatterns"]=catalog;return Ok(());}
 let mut index=BTreeMap::<&str,Vec<&Fact>>::new();let scoped=s.knowledge.bases.len()<=MAX_FACTS;
 for fact in s.knowledge.bases.iter().take(MAX_FACTS).filter(|f|f.valid.contains(s.time)&&!f.epistemic.conditional()){index.entry(&fact.atom.predicate).or_default().push(fact);}
 let count=patterns.len();let mut next_pattern=start;let mut used=examined.saturating_mul(2);let mut feedback=vec![];let mut refuted_count=0;
 for (i,entry) in patterns.iter_mut().enumerate().skip(start){
  if used>=limit||cancel.load(Ordering::Acquire){break;}next_pattern=i+1;
  let Ok(conclusion)=decode::<Atom>(&entry["rule"]["conclusion"],"retained pattern conclusion")else{continue;};
  let Ok(premises)=decode::<Vec<Atom>>(&entry["rule"]["premises"],"retained pattern premises")else{continue;};
  if premises.is_empty()||premises.len()>4||conclusion.validate(false).is_err()||premises.iter().any(|a|a.validate(false).is_err()){continue;}
  let mut learned_sources=entry["fitSources"].as_array().into_iter().flatten().chain(entry["heldoutSources"].as_array().into_iter().flatten()).chain(entry["feedbackSources"].as_array().into_iter().flatten()).filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
  let mut examples=entry["feedbackExamples"].as_array().cloned().unwrap_or_default();
  for head in &observed{
   if used>=limit||cancel.load(Ordering::Acquire){next_pattern=i;break;}used+=1;if head.atom.predicate!=conclusion.predicate{continue;}
   let contrary=head.atom.negative!=conclusion.negative;
   let actual=if contrary{head.atom.opposite()}else{head.atom.clone()};
   let mut bindings=Bindings::new();if !semantic::unify_atom(&conclusion,&actual,&mut bindings)?{continue;}
   if !contrary&&head.sources.iter().any(|r|learned_sources.contains(r)){continue;}
   let excluded=if contrary{BTreeSet::new()}else{learned_sources.clone()};
   let mut premise_witnesses=vec![];
   let Some(complete)=case_witnesses(&premises,0,&bindings,&index,&excluded,&mut premise_witnesses,&mut used,limit,cancel)?else{if used>=limit||cancel.load(Ordering::Acquire){next_pattern=i;break;}continue;};
   let mut sources=head.sources.iter().cloned().collect::<BTreeSet<_>>();for f in &premise_witnesses{sources.extend(f.sources.iter().cloned());}
   if !contrary&&!sources.is_disjoint(&learned_sources){continue;}
   let receipt=json!({"status":if contrary{"explicit-counterexample"}else{"source-disjoint-confirming-observation"},"rule":entry["rule"],"bindings":complete,"premiseWitnesses":premise_witnesses.iter().map(|f|witness(f)).collect::<Vec<_>>(),"conclusionWitness":witness(head),"sourceRoots":sources,"sourceUtterance":source,"ruleActivated":false});
   if examples.iter().any(|row|row["sourceUtterance"]==source&&row["rule"]==entry["rule"]&&row["status"]==receipt["status"]&&row["conclusionWitness"]["fact"]==receipt["conclusionWitness"]["fact"]){continue;}
   examples.push(receipt.clone());if examples.len()>8{examples.remove(0);}
   if contrary{if entry["status"]!="refuted"{refuted_count+=1;}entry["status"]=json!("refuted");}
   else{learned_sources.extend(sources);if entry["status"]=="hypothesis-awaiting-independent-evidence"{entry["status"]=json!("source-disjoint-validated-hypothesis");}}
   feedback.push(receipt);
  }
  entry["feedbackExamples"]=json!(examples);entry["feedbackSources"]=json!(learned_sources);
 }
 if next_pattern>=count{queue.remove(0);catalog["lastFeedbackSource"]=json!(source);catalog["lastFeedbackRevision"]=json!(s.knowledge.revision);catalog["feedbackCursor"]=Value::Null;}
 else{catalog["feedbackCursor"]=json!({"source":source,"nextPattern":next_pattern});}
 catalog["pendingFeedbackSources"]=json!(queue);catalog["lastFeedbackCoverage"]=json!({"work":used,"boundedFactScopeComplete":scoped,"workScopeComplete":next_pattern>=count});
 s.discourse["lastDiscoveredPatterns"]=catalog;
 experience(s,"semantic.ongoing-pattern-feedback",used as u64,(next_pattern>=count).then_some(true),Value::Null);
 if !feedback.is_empty(){
  s.answers["patternLearningFeedback"]=json!({"newEvidence":feedback,"ruleActivated":false,"boundedFactScopeComplete":scoped,"workScopeComplete":next_pattern>=count});
  if refuted_count>0{s.responses.push(json!({"text":if source==s.source{"That observation also contradicts an earlier inferred pattern, so I have marked the pattern as refuted."}else{"A retained observation contradicts an earlier inferred pattern; I have marked the pattern as refuted."}}));}
 }
 Ok(())
}
