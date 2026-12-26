//! Source-document argument graph. Every premise or rule comes from an
//! exact original semantic passage. A separate bounded native closure and
//! independent certificate verification support conditional consequences,
//! explicit opposing conclusions and open proof obligations. Nothing from
//! this local argument graph is stored as factual or execution authority.
use super::*;
const MAX_FACTS:usize=80;const MAX_RULES:usize=24;const MAX_BELIEFS:usize=160;
fn row_scope(r:&Value)->Option<Value>{
 let source=r["source"]["sourceId"].as_str()?;let pin=r["source"]["sourceSha256"].as_str()?;let text=r["originalSpan"].as_str()?;let a=r["sourceSpan"][0].as_u64()?;let b=r["sourceSpan"][1].as_u64()?;
 if source.is_empty()||pin.len()!=64||b.checked_sub(a)!=Some(text.len()as u64)||r["originalSpanSha256"].as_str()!=Some(sha(text).as_str())||r["claimTruthEstablished"]!=false{return None;}
 Some(json!({"source":r["source"],"sourceSpan":r["sourceSpan"],"originalSpan":text,"originalSpanSha256":r["originalSpanSha256"],"candidateObjectiveFacets":r["candidateObjectiveFacets"],"sourceAuthorshipNotVerifiedTruth":true}))
}
fn atom(v:&Value,ground:bool)->Option<Atom>{decode::<Atom>(v,"original source argument atom").ok().filter(|a|a.validate(ground).is_ok())}
fn render_atom(a:&Atom,memory:u64,c:&AtomicBool,budget:&mut usize)->R<String>{
 if *budget>0&&a.validate(true).is_ok()&&(1..=2).contains(&a.arguments.len())&&!a.predicate.contains(':')&&!a.predicate.starts_with("event_"){
  *budget-=1;let model=match control_language_structure::embedded::model(memory){Ok(m)=>Some(m),Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>None};
  if let Some(model)=model{
   if let Some(subject)=a.arguments[0].as_str(){
    let mut roles=vec![json!({"role":"subject","value":a.arguments[0],"display":subject})];
    if let Some(object)=a.arguments.get(1){if let Some(display)=object.as_str(){roles.push(json!({"role":if a.predicate=="be"{"complement"}else{"object"},"value":object,"display":display}));}}
    if roles.len()==a.arguments.len(){let frame=json!({"predicate":a.predicate,"roles":roles,"negative":a.negative,"tense":"present","subjectPerson":"3","subjectNumber":Value::Null,"speechAct":"assert","semanticAtom":a,"sourceSemanticRolesExact":true});
     if let Ok(Some(r))=control_language_structure::compositional_surface::realize(model,&frame,memory/3,c){if let Some(text)=r["text"].as_str().filter(|x|!x.is_empty()){return Ok(text.trim_end_matches(['.','!','?']).to_owned());}}
    }
   }
  }
 }
 Ok(format!("{}{}({})",if a.negative{"not "}else{""},a.predicate,a.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", ")))
}
fn proof(state:&ReasonState,index:usize,origins:&BTreeMap<String,Value>)->Option<Value>{
 let mut agenda=vec![index];let mut visited=BTreeSet::new();let mut nodes=vec![];let mut roots=BTreeSet::new();let mut facets=BTreeSet::new();let mut source_spans=BTreeMap::<String,Value>::new();
 while let Some(i)=agenda.pop(){if !visited.insert(i){continue;}if nodes.len()>=32{return None;}let b=state.beliefs.get(i)?.as_ref()?;
  if b.parents.iter().any(|p|*p>=i){return None;}agenda.extend(b.parents.iter().copied());roots.extend(b.sources.iter().cloned());
  let mut source=vec![];
  for key in b.bases.iter().chain(b.rules_used.iter()){
   let Some(origin)=origins.get(key)else{return None;};
   facets.extend(origin["candidateObjectiveFacets"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
   source_spans.insert(key.clone(),origin.clone());source.push(key.clone());
  }
  nodes.push(json!({"beliefSlot":i,"actualAtom":b.atom,"actualParents":b.parents,"actualRuleId":b.rule,"sourceIds":source,"sourceRoots":b.sources,"conditional":b.epistemic.conditional()}));
 }
 nodes.sort_by_key(|r|r["beliefSlot"].as_u64());Some(json!({"rootBeliefSlot":index,"actualProofNodes":nodes,"sourceRoots":roots,"actualOriginalPassageWitnesses":source_spans.into_values().collect::<Vec<_>>(),"candidateObjectiveFacets":facets,"allActualSourcePremisesConditional":true,"causalIdentificationEstablished":false}))
}
fn candidate_env(state:&ReasonState,rule:&Rule,c:&AtomicBool)->R<Vec<Bindings>>{
 let mut bindings=vec![Bindings::new()];
 for premise in &rule.premises{
  stop(c)?;let mut expanded=BTreeMap::<String,Bindings>::new();
  for old in &bindings{
   expanded.entry(json!(old).to_string()).or_insert_with(||old.clone());
   for b in state.beliefs.iter().flatten().filter(|b|b.atom.predicate==premise.predicate&&b.atom.negative==premise.negative){
    let mut next=old.clone();if semantic::unify_atom(premise,&b.atom,&mut next)?{expanded.entry(json!(next).to_string()).or_insert(next);}
    if expanded.len()>=24{break;}
   }
   if expanded.len()>=24{break;}
  }
  bindings=expanded.into_values().take(24).collect();
 }
 bindings.sort_by_key(|b|std::cmp::Reverse(b.len()));Ok(bindings)
}
fn missing(state:&ReasonState,rule:&Rule,origins:&BTreeMap<String,Value>,c:&AtomicBool)->R<Vec<Value>>{
 let mut candidates=vec![];
 for b in candidate_env(state,rule,c)?{
  let head=semantic::substitute_atom(&rule.conclusion,&b)?;if head.validate(true).is_err(){continue;}
  let mut support=vec![];let mut contrary=vec![];let mut gaps=vec![];let mut unbound=vec![];
  for premise in &rule.premises{
   let a=semantic::substitute_atom(premise,&b)?;
   if a.validate(true).is_err(){unbound.push(a);continue;}
   let yes=state.beliefs.iter().enumerate().filter_map(|(i,b)|b.as_ref().filter(|b|b.atom==a).map(|_|i)).take(3).collect::<Vec<_>>();
   let no=state.beliefs.iter().enumerate().filter_map(|(i,b)|b.as_ref().filter(|b|b.atom==a.opposite()).map(|_|i)).take(3).collect::<Vec<_>>();
   if !yes.is_empty(){support.push(json!({"atom":a,"actualConditionalWitnessSlots":yes}));}
   if !no.is_empty(){contrary.push(json!({"atom":a,"actualContraryConditionalWitnessSlots":no,"alsoSupported":!yes.is_empty()}));}
   if yes.is_empty()&&no.is_empty(){gaps.push(a);}
  }
  if support.is_empty()||gaps.is_empty()&&contrary.is_empty()&&unbound.is_empty(){continue;}
  let source=origins.get(&rule.id).cloned().unwrap_or(Value::Null);
  candidates.push(json!({"originalRuleId":rule.id,"originalRuleSource":source,"candidateConclusion":head,"actualSharedBindings":b,"supportedConditionalPremises":support,"contraryAttributedPremises":contrary,"unestablishedGroundPremises":gaps,"unboundPremiseQueries":unbound,"failedOrMissingPremiseNotConclusionRefutation":true,"worldFactsAsserted":false}));
 }
 candidates.sort_by_key(|r|(r["unboundPremiseQueries"].as_array().map(Vec::len).unwrap_or(0),r["unestablishedGroundPremises"].as_array().map(Vec::len).unwrap_or(0),std::cmp::Reverse(r["supportedConditionalPremises"].as_array().map(Vec::len).unwrap_or(0))));
 candidates.dedup_by(|a,b|a["candidateConclusion"]==b["candidateConclusion"]&&a["unestablishedGroundPremises"]==b["unestablishedGroundPremises"]&&a["contraryAttributedPremises"]==b["contraryAttributedPremises"]);candidates.truncate(3);Ok(candidates)
}
pub(super) fn compose(readings:&[Value],memory:u64,c:&AtomicBool)->R<Option<Value>>{
 if memory<32<<20||readings.is_empty(){return Ok(None);}
 let mut facts=vec![];let mut rules=vec![];let mut origins=BTreeMap::new();let mut omitted=0;
 for r in readings{
  stop(c)?;let Some(scope)=row_scope(r)else{continue;};let Some(root)=r["source"]["sourceId"].as_str()else{continue;};
  for a in r["atoms"].as_array().into_iter().flatten().filter_map(|v|atom(v,true)){
   if facts.len()>=MAX_FACTS{omitted+=1;break;}
   let id=sha(&json!(["original-source-argument-fact",scope,a]).to_string());if origins.contains_key(&id){continue;}
   facts.push(Fact{id:id.clone(),atom:a,epistemic:Epistemic::Hypothesis,sources:vec![root.into()],valid:Interval::default()});origins.insert(id,scope.clone());
  }
  if r["conditionalReading"]["act"]=="rule"&&rules.len()<MAX_RULES{
   let Some(conclusion)=atom(&r["conditionalReading"]["conclusion"],false)else{continue;};let premises=decode::<Vec<Atom>>(&r["conditionalReading"]["premises"],"original conditional source argument").unwrap_or_default();
   if premises.is_empty()||premises.len()>8||premises.iter().any(|a|a.validate(false).is_err()){continue;}
   let id=sha(&json!(["original-source-argument-rule",scope,premises,conclusion]).to_string());if origins.contains_key(&id){continue;}
   let rule=Rule{id:id.clone(),premises,conclusion,sources:vec![root.into()],epistemic:Epistemic::Hypothesis};
   if ReasonState::new(vec![],vec![rule.clone()]).is_err(){continue;}
   rules.push(rule);origins.insert(id,scope);
  }
 }
 if facts.is_empty(){return Ok(None);}
 let mut state=ReasonState::new(facts.clone(),rules.clone())?;let mut work=0u64;
 while !state.complete()&&work<8192&&state.beliefs.len()<MAX_BELIEFS{stop(c)?;if !state.step()?{break;}work+=1;}
 let verification=semantic::execute_cancelable(&json!({"operation":"cognition.semantic.verify","facts":facts,"rules":rules,"beliefs":state.beliefs,"workGrant":MAX_BELIEFS+4,"memoryBytes":memory/2}),c)?;
 if verification["verified"]!=true{return Ok(None);}
 let proof_receipt=json!({"verified":verification["verified"],"complete":verification["complete"],"state":verification["state"],"beliefs":verification["beliefs"],"derived":verification["derived"],"progress":verification["progress"],"scope":verification["scope"],"sourceTruthIndependentlyEstablished":false,"actualCertificateInputDigest":sha(&json!([state.bases,state.rules,state.beliefs]).to_string())});
 let mut consequences=vec![];let mut contradictions=vec![];let mut all=BTreeMap::<String,Vec<usize>>::new();
 for(i,b)in state.beliefs.iter().enumerate().filter_map(|(i,b)|b.as_ref().map(|b|(i,b))){all.entry(b.atom.key()).or_default().push(i);}
 let mut checked=BTreeSet::new();let mut surfaces=10;let mut paragraphs=vec![];
 for ids in all.values(){
  stop(c)?;let b=state.beliefs[ids[0]].as_ref().unwrap();
  if let Some(other)=all.get(&b.atom.opposite().key()){
   let key=if b.atom.key()<b.atom.opposite().key(){b.atom.key()}else{b.atom.opposite().key()};
   if checked.insert(key)&&contradictions.len()<8{
    let first=ids.iter().filter_map(|i|proof(&state,*i,&origins)).take(2).collect::<Vec<_>>();let second=other.iter().filter_map(|i|proof(&state,*i,&origins)).take(2).collect::<Vec<_>>();
    if !first.is_empty()&&!second.is_empty(){let label=render_atom(&b.atom,memory,c,&mut surfaces)?;paragraphs.push(format!("The attributed argument supports a proposition and its opposite: {label}. The source contradiction remains unresolved."));contradictions.push(json!({"firstProposition":b.atom,"oppositeProposition":b.atom.opposite(),"firstActualProofRoutes":first,"oppositeActualProofRoutes":second,"samePhysicalContextEstablished":false,"conflictNotSilentlyResolved":true}));}
   }
  }
  let mut routes=vec![];
  for i in ids{let Some(b)=state.beliefs[*i].as_ref()else{continue;};if b.rule.is_none(){continue;}if let Some(p)=proof(&state,*i,&origins){routes.push(p);if routes.len()>=3{break;}}}
  if routes.is_empty()||consequences.len()>=12{continue;}
  let cross=routes.iter().any(|r|r["sourceRoots"].as_array().is_some_and(|v|v.len()>1));
  let label=render_atom(&b.atom,memory,c,&mut surfaces)?;
  paragraphs.push(format!("If the attributed premises and recorded implication are accepted, they jointly entail {label}. {}",if cross{"The argument draws on more than one selected source."}else{"This is a conditional source consequence."}));
  consequences.push(json!({"conditionalConclusion":b.atom,"actualVerifiedRuleProofRoutes":routes,"crossSourcePremiseOrRuleSupport":cross,"sourceIndependenceNotEstablished":true,"physicalOrDocumentClaimTruthEstablished":false}));
 }
 let mut gaps=vec![];
 for rule in &state.rules{stop(c)?;if gaps.len()>=12{break;}gaps.extend(missing(&state,rule,&origins,c)?);}
 gaps.truncate(12);
 for row in gaps.iter().take(4){
  let Some(target)=atom(&row["candidateConclusion"],true)else{continue;};let target=render_atom(&target,memory,c,&mut surfaces)?;
  let mut needs=vec![];for a in row["unestablishedGroundPremises"].as_array().into_iter().flatten().filter_map(|r|atom(r,true)).take(3){needs.push(render_atom(&a,memory,c,&mut surfaces)?);}
  if !needs.is_empty(){paragraphs.push(format!("To establish {target} through that source rule, investigate whether {}.",needs.join("; ")));}
  if row["contraryAttributedPremises"].as_array().is_some_and(|v|!v.is_empty()){paragraphs.push(format!("Some attributed premises required for {target} have contrary source evidence, so that route is unresolved."));}
 }
 if consequences.is_empty()&&contradictions.is_empty()&&gaps.is_empty(){return Ok(None);}
 Ok(Some(json!({"schema":"asterion.control.original-document-argument-network/1","originalConditionalFactCount":state.bases.len(),"originalConditionalRuleCount":state.rules.len(),"independentNativeCertificateReplay":proof_receipt,"actualRuleClosureComplete":state.complete(),"boundedSourceClosure":{"work":work,"beliefCount":state.beliefs.len(),"omittedOriginalRows":omitted},"actualConditionalConsequences":consequences,"actualContradictoryArgumentRoutes":contradictions,"sourcePremiseInvestigationCandidates":gaps,"paragraphs":paragraphs,"sourceClaimsNotWorldFacts":true,"originalSourceObjectiveFacetTraceNotFulfillment":true,"externalEffectsAuthorized":false})))
}
