//! Ordinary conversation as an exchange over the admitted native meaning
//! graph. A new owner statement can answer an earlier concern, add a
//! genuinely relevant premise or simply disclose information. Related
//! propositions do not become implications without a real native proof.
use super::*;
#[path="contextual_exchange/semantic_links.rs"] mod semantic_links;
#[path="contextual_exchange/revision_relation_index.rs"] mod revision_relation_index;
#[path="contextual_exchange/grounded_turn.rs"] pub(super) mod grounded_turn;
use crate::cognition::semantic::meaning_graph::{Admission,Expression,SpeechForce,ScopeMode};
fn signature(atom:&Atom)->(String,usize){(atom.predicate.clone(),atom.arguments.len())}
fn source_proof(s:&Interaction,atom:&Atom)->Result<Option<Value>,String>{
 let proof=s.knowledge.query(atom,s.time)?;if proof["closureComplete"]!=true||proof["status"]!="supported"{return Ok(None);}
 let owner=proof["positive"].as_array().into_iter().flatten().filter(|w|w["sources"].as_array().into_iter().flatten().any(|r|r==&json!(s.source))).cloned().collect::<Vec<_>>();if owner.is_empty(){return Ok(None);}Ok(Some(json!({"atom":atom,"actualCurrentOwnerSourceWitnesses":owner,"actualCurrentProof":proof,"ownerAttributedReportNotIndependentWorldObservation":true})))
}
pub(super) fn native_surface(s:&Interaction,a:&Atom,cache:&mut super::meaning_response::surface_cache::Cache,c:&AtomicBool)->Result<Option<Value>,String>{
 let surface=match cache.exact(s,a,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 if surface.text.trim().is_empty(){return Ok(None);}
 let grammar=surface.native.as_ref().is_some_and(|r|multilingual_discourse::qualified_leaf_replay(r,a));
 let mut receipt=if grammar{surface.native.clone().unwrap_or_default()}else{json!({"actualOriginalAtom":a,"actualSourceAttributedSurface":surface.attributed_source,"actualStructuralSemanticDescription":surface.attributed_source.is_none(),"actualNativeGrammarDeferred":surface.deferred})};
 let text=if grammar{surface.text}else if let Some(attributed)=surface.attributed_source.as_ref(){let original=attributed["actualSurfaceOutputLanguage"].as_str().or_else(||attributed["actualSourceLanguage"].as_str()).unwrap_or("?");let label=match s.language.as_str(){"fr"=>"Formulation originale attribuée","de"=>"Zugeordneter Originalwortlaut","ja"=>"情報源の原文",_=>"Attributed original wording"};format!("{label} ({original}): {}",surface.text)}else{super::meaning_response::surface_cache::structural(s,a)};
 receipt["text"]=json!(text);
 receipt["actualExactNativeTargetGrammarQualified"]=json!(grammar);receipt["actualExactOriginalSemanticProposition"]=json!(a);Ok(Some(receipt))
}
fn punct(text:&str,lang:&str)->String{let t=text.trim();if t.ends_with(['.','!','?','。','！','？']){t.into()}else{format!("{t}{}",if lang=="ja"{"。"}else{"."})}}
fn first_person_role(s:&Interaction)->Vec<Value>{
 s.meaning["sourceRoleParticipants"].as_array().into_iter().flatten().filter(|r|r["role"]=="subject"&&r["sourceHeadTag"].as_str().is_some_and(|t|t.contains("Person=1")&&!t.contains("Number=Plur"))&&r["originalSourceSpan"][0].as_u64().zip(r["originalSourceSpan"][1].as_u64()).is_some_and(|(a,b)|a<b&&s.text.get(a as usize..b as usize).is_some())).cloned().collect()
}
/// Independent earlier original source groups, never arbitrary recent
/// topic labels. Exact proposition and retained proof identities coexist.
fn prior_claims(s:&Interaction,links:&semantic_links::LinkIndex,remaining:&mut u64,c:&AtomicBool)->Result<BTreeMap<String,Vec<Value>>,String>{
 let mut claims=BTreeMap::<String,Vec<Value>>::new();let groups=super::super::meaning_context::proposition_groups(s);
 for group in groups{if c.load(Ordering::Acquire)||*remaining==0{break;}*remaining-=1;let Some(source)=group["actualOriginalSource"].as_str().filter(|v|super::turn_synthesis::live_expression_source(s,v))else{continue;};
  for row in group["actualGroundedPropositions"].as_array().into_iter().flatten(){if *remaining==0{break;}*remaining-=1;let Ok(atom)=decode::<Atom>(&row["atom"],"actual retained context proposition")else{continue;};if atom.validate(true).is_err()||!links.relevant(&atom){continue;}
   claims.entry(atom.key()).or_default().push(json!({"actualOriginalSource":source,"actualOriginalSourceSpan":group["actualOriginalSourceSpan"],"actualPriorSemanticProofGroup":group["actualTypedMeaningProofGroupIdentity"],"actualOriginalBeliefId":row["originalBeliefId"],"actualOriginalSourceRoots":row["sourceRoots"],"actualOriginalProposition":atom,"actualOriginalTurnPosition":group["actualNativeSemanticTurnPosition"]}));
  }
 }
 // Independently admitted original owner statements may have no answer
 // group. Their original source and native fact remain directly checkable.
 for row in conversation_graph::entries(s){if c.load(Ordering::Acquire)||*remaining==0{break;}*remaining-=1;if row["actualAdmittedAct"]!="assert"{continue;}let Some(source)=row["originalSource"].as_str().filter(|v|super::turn_synthesis::live_expression_source(s,v)&&*v!=s.source.as_str())else{continue;};
  for raw in row["semanticAtoms"].as_array().into_iter().flatten(){if *remaining==0{break;}*remaining-=1;let Ok(atom)=decode::<Atom>(raw,"original independently admitted owner statement")else{continue;};if atom.validate(true).is_err()||!links.relevant(&atom){continue;}
   let id=owner_statement_id(source,&atom)?;let mut at=0usize;let mut matched=false;while let Some(slot)=s.knowledge.next_query_candidate(&atom,at){if *remaining==0{break;}*remaining-=1;at=slot.saturating_add(1);if s.knowledge.beliefs.get(slot).and_then(Option::as_ref).is_some_and(|b|b.atom==atom&&b.bases.contains(&id)&&b.sources.contains(source)&&!b.epistemic.conditional()&&b.valid.contains(s.time)){matched=true;break;}}if !matched{continue;}
   claims.entry(atom.key()).or_default().push(json!({"actualOriginalSource":source,"actualOriginalSourceSpan":row["originalUtteranceByteSpan"],"actualOriginalOwnerStatementId":id,"actualOriginalSourceTurnDigest":row["digest"],"actualOriginalProposition":atom,"actualOriginalSourceRoots":row["sourceRoots"]}));
  }
 }
 Ok(claims)
}
fn grounded_rule(s:&Interaction,b:&semantic::Belief)->Option<Value>{
 let rule=b.rule.as_ref().and_then(|id|s.knowledge.rules.iter().find(|r|r.id==*id&&!r.epistemic.conditional()))?;
 let conclusion=semantic::substitute_atom(&rule.conclusion,&b.bindings).ok()?;if conclusion!=b.atom{return None;}
 let premises=rule.premises.iter().map(|p|semantic::substitute_atom(p,&b.bindings)).collect::<Result<Vec<_>,_>>().ok()?;
 let parents=b.parents.iter().map(|i|s.knowledge.beliefs.get(*i).and_then(Option::as_ref).filter(|p|p.valid.contains(s.time)&&!p.epistemic.conditional()&&p.sources.is_subset(&b.sources))).collect::<Option<Vec<_>>>()?;
 let multiset=|atoms:Vec<&Atom>|{let mut counts=BTreeMap::<String,usize>::new();for a in atoms{*counts.entry(a.key()).or_default()+=1;}counts};
 if multiset(parents.iter().map(|p|&p.atom).collect())!=multiset(premises.iter().collect())||!rule.sources.iter().all(|source|b.sources.contains(source)){return None;}
 if premises.iter().any(|a|s.knowledge.live_relation_beliefs(&a.predicate,a.arguments.len(),s.time).any(|p|p.atom==a.opposite()&&!p.epistemic.conditional())){return None;}
 Some(json!({"actualRule":rule.id,"actualRuleSources":rule.sources,"actualExactGroundedConclusion":conclusion,"actualExactGroundedPremises":premises,"actualOriginalRuleBindings":b.bindings,"actualTopLevelParentWitnesses":parents.iter().map(|p|json!({"belief":p.id,"atom":p.atom,"sources":p.sources})).collect::<Vec<_>>(),"logicalRuleNotPhysicalCausalIdentification":true}))
}
fn trace(s:&Interaction,b:&semantic::Belief,current:&grounded_turn::Current,prior:&BTreeMap<String,Vec<Value>>,budget:&mut u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let mut pending=b.parents.clone();let mut visited=BTreeSet::new();let mut actual_current=BTreeMap::<String,Value>::new();let mut current_membership=BTreeMap::<String,BTreeSet<String>>::new();let mut actual_prior=BTreeMap::<String,Value>::new();let mut witnesses=BTreeMap::<usize,Value>::new();
 while let Some(slot)=pending.pop(){if !visited.insert(slot){continue;}if *budget==0||c.load(Ordering::Acquire){return Ok(None);}*budget-=1;let Some(node)=s.knowledge.beliefs.get(slot).and_then(Option::as_ref)else{return Ok(None);};if node.epistemic.conditional()||!node.valid.contains(s.time){return Ok(None);}
  let key=node.atom.key();if let Some(groups)=current.groups_for(&node.atom,&node.id){actual_current.insert(json!([key,node.id]).to_string(),json!({"actualCurrentProposition":node.atom,"actualNativeBeliefId":node.id,"actualSourceRoots":node.sources,"actualOriginalCurrentBindingGroups":groups}));current_membership.entry(key.clone()).or_default().extend(groups.iter().cloned());}
  if !current.contains(&node.atom){if let Some(rows)=prior.get(&key){for row in rows{
   let source=row["actualOriginalSource"].as_str().unwrap_or("");let id=row["actualOriginalBeliefId"].as_str();let base=row["actualOriginalOwnerStatementId"].as_str();
   if id==Some(node.id.as_str())||base.is_some_and(|id|node.bases.contains(id))&&node.sources.contains(source){actual_prior.entry(json!([source,key]).to_string()).or_insert_with(||json!({"actualOriginalPriorPropositionWitness":row,"actualCurrentNativeBeliefId":node.id,"actualCurrentNativeBeliefSources":node.sources}));}
  }}}
  let actual_rule=if node.rule.is_some(){let Some(rule)=grounded_rule(s,node)else{return Ok(None);};Some(rule)}else{None};
  witnesses.insert(slot,json!({"actualBelief":node.id,"actualAtom":node.atom,"actualProofParents":node.parents,"actualRule":node.rule,"actualGroundedRuleReplay":actual_rule,"actualSources":node.sources}));pending.extend(node.parents.iter().copied());
 }
 if actual_current.is_empty()||actual_prior.is_empty(){return Ok(None);}
 let mut memberships=current_membership.values();let Some(first)=memberships.next()else{return Ok(None);};let common=memberships.fold(first.clone(),|a,b|a.intersection(b).cloned().collect());if common.is_empty(){return Ok(None);}
 let Some(rule)=b.rule.as_ref().and_then(|id|s.knowledge.rules.iter().find(|r|r.id==*id))else{return Ok(None);};let Some(ground)=grounded_rule(s,b)else{return Ok(None);};
 Ok(Some(json!({"actualExactConsequenceRuleReplay":ground,"actualCurrentSourcePremises":actual_current.into_values().collect::<Vec<_>>(),"actualCompatibleOriginalCurrentBindingGroups":common,"currentQuestionNotFactualSource":!current.assertion,"actualOriginalPriorContextPremises":actual_prior.into_values().collect::<Vec<_>>(),"actualNativeDerivationDAG":witnesses,"actualConsequenceBeliefId":b.id,"actualConsequenceAtom":b.atom,"actualNativeConsequenceRule":rule,"actualConclusionSources":b.sources,"logicalDependencyNotPhysicalCause":true,"originalConversationScopeNotExpanded":true})))
}
fn consequences(s:&Interaction,current:&grounded_turn::Current,prior:&BTreeMap<String,Vec<Value>>,grant:&Value,budget:&mut u64,c:&AtomicBool)->Result<Vec<Value>,String>{
 let current_keys=current.atoms.iter().map(Atom::key).collect::<BTreeSet<_>>();if prior.is_empty()||s.knowledge.rules.is_empty()||*budget==0{return Ok(vec![]);}
 // Index actual rule predicates once. This selects only the source-linked
 // semantic frontier, not all historical facts or all relation labels.
 let mut by_premise=BTreeMap::<(String,usize),BTreeSet<(String,usize)>>::new();
 for rule in &s.knowledge.rules{if *budget==0||c.load(Ordering::Acquire){return Ok(vec![]);}*budget-=1;let output=signature(&rule.conclusion);for p in &rule.premises{by_premise.entry(signature(p)).or_default().insert(output.clone());}}
 let mut frontier=current.atoms.iter().map(signature).collect::<Vec<_>>();let mut reachable=BTreeSet::new();let mut seen=BTreeSet::new();
 while let Some(k)=frontier.pop(){if !seen.insert(k.clone()){continue;}if *budget==0{return Ok(vec![]);}*budget-=1;for target in by_premise.get(&k).into_iter().flatten(){if reachable.insert(target.clone()){frontier.push(target.clone());}}}
 let mut output=BTreeMap::<String,Value>::new();
 for (predicate,arity) in reachable{for b in s.knowledge.live_relation_beliefs(&predicate,arity,s.time){if *budget==0||c.load(Ordering::Acquire){break;}*budget-=1;
  let key=b.atom.key();if b.rule.is_none()||current_keys.contains(&key)||prior.contains_key(&key)||(current.assertion&&!b.sources.contains(&s.source))||b.atom.predicate.starts_with("event_"){continue;}
  if !s.knowledge.query_complete(std::slice::from_ref(&b.atom))||s.knowledge.query(&b.atom,s.time)?["status"]!="supported"{continue;}
  let Some(witness)=trace(s,b,current,prior,budget,c)?else{continue;};let cost=crate::cognition::workspace::serialized_extent(&witness)?.saturating_mul(8);if cost>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/8{continue;}
  let entry=output.entry(key).or_insert(witness.clone());if witness["actualNativeDerivationDAG"].as_object().map_or(usize::MAX,serde_json::Map::len)<entry["actualNativeDerivationDAG"].as_object().map_or(usize::MAX,serde_json::Map::len){*entry=witness;}
 }}
 Ok(output.into_values().collect())
}
fn relevance_score(connections:&[Value])->u64{
 connections.iter().map(|r|if r["retrievalRelevanceOnly"]==true&&r["actualIndependentSourceRevisionExamples"].as_array().is_some_and(|v|v.len()>=2){8}else if r["actualNativeComparableRelation"]==true&&r["actualLearnedSemanticRoleTransfer"].is_object(){6}else if r["actualNativeComparableRelation"]==true{4}else if r["actualSourceRoleContinuityOnly"]==true{2}else{0}).max().unwrap_or(0)
}
fn additive_context(s:&Interaction,current:&[Atom],prior:&BTreeMap<String,Vec<Value>>,links:&semantic_links::LinkIndex,grant:&Value,cache:&mut super::meaning_response::surface_cache::Cache,budget:&mut u64,c:&AtomicBool,minimum_relevance:u64)->Result<Vec<Value>,String>{
 let positions=super::super::meaning_context::source_order(s).into_iter().chain(conversation_graph::retained_source_order(s)).enumerate().fold(BTreeMap::new(),|mut m,(i,id)|{m.entry(id).or_insert(i);m});
 let current_keys=current.iter().map(Atom::key).collect::<BTreeSet<_>>();let mut best=BTreeMap::<String,((std::cmp::Reverse<u64>,usize,String),Value)>::new();let mut bytes=0u64;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 for (key,rows)in prior{
  if *budget==0||c.load(Ordering::Acquire){break;}*budget-=1;if current_keys.contains(key){continue;}
  let Some(first)=rows.first()else{continue;};let Ok(old)=decode::<Atom>(&first["actualOriginalProposition"],"actual retained conversational relation")else{continue;};if old.validate(true).is_err(){continue;}
  // Establish actual relevance before reopening an independent prior
  // proof. Do not query every proposition in a retained memory cohort.
  let mut proof=None;
  for r in rows{
   if *budget==0||c.load(Ordering::Acquire){break;}*budget-=1;
   let Some(source)=r["actualOriginalSource"].as_str().filter(|v|*v!=s.source.as_str())else{continue;};let Some(&position)=positions.get(source)else{continue;};
   let connections=links.relation(&old,r,budget,c);if connections.is_empty(){continue;}
   if proof.is_none(){
    if !s.knowledge.query_complete(std::slice::from_ref(&old)){break;}let evaluated=s.knowledge.query(&old,s.time)?;
    if evaluated["closureComplete"]!=true||evaluated["status"]!="supported"{break;}proof=Some(evaluated);
   }
   let Some(proof)=proof.as_ref()else{continue;};
   let actual=proof["positive"].as_array().into_iter().flatten().filter(|p|r["actualOriginalBeliefId"].as_str().is_some_and(|id|p["belief"]==id)||r["actualOriginalOwnerStatementId"].is_string()&&p["sources"].as_array().into_iter().flatten().any(|v|v.as_str()==Some(source))).cloned().collect::<Vec<_>>();if actual.is_empty(){continue;}
   let anchors=connections.iter().filter_map(|v|v.get("actualCurrentOriginalProposition")).cloned().collect::<Vec<_>>();
   let row=json!({"actualPriorProposition":old,"actualCurrentRelatedPropositions":anchors,"actualOriginalEarlierSourceWitness":r,"actualCurrentIndependentPriorProofs":actual,"actualSourceGroundedSemanticRelationConnections":connections,"actualAdditiveDiscourseRelationOnly":true,"noNewEventOrCausalDependencyInferred":true});
   let extent=crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(8);if extent>memory/8{continue;}
   // Each independently admitted current proposition has its own best
   // source relation. A recent arbitrary topic cannot suppress another
   // actual current clause's stronger acquired semantic role context.
   for a in current{
    let relevant=connections.iter().filter(|link|link["actualCurrentOriginalProposition"]==json!(a)).cloned().collect::<Vec<_>>();let score=relevance_score(&relevant);if score<minimum_relevance{continue;}
    let rank=(std::cmp::Reverse(score),position,key.clone());let anchor=a.key();
    let previous=best.get(&anchor).map(|(_,old)|crate::cognition::workspace::serialized_extent(old).unwrap_or(u64::MAX).saturating_mul(8)).unwrap_or(0);
    if best.get(&anchor).is_some_and(|(existing,_)|existing<=&rank){continue;}
    if bytes.saturating_sub(previous).saturating_add(extent)>memory/8{continue;}bytes=bytes.saturating_sub(previous).saturating_add(extent);best.insert(anchor,(rank,row.clone()));
   }
  }
 }
 let mut out=vec![];let mut seen=BTreeSet::new();
 for a in current{
  let Some((_,row))=best.remove(&a.key())else{continue;};let earlier=decode::<Atom>(&row["actualPriorProposition"],"current retained prior source relation")?;
  let identity=json!([row["actualOriginalEarlierSourceWitness"]["actualOriginalSource"],earlier]).to_string();if !seen.insert(identity){continue;}
  let Some(surface)=native_surface(s,&earlier,cache,c)?else{continue;};
  out.push(json!({"actualPriorSourceRelationWitness":row,"actualNativeEarlierPropositionSurface":surface,"actualIndependentCurrentSourceContextAnchor":a,"actualLearnedRankingNotTruthOrIntentAuthority":true}));
 }
 Ok(out)
}
/// Realize a genuinely derived conclusion and every independently grounded
/// top-level premise through the shared acquired grammar. A premise list
/// or source-attributed wording is explicitly qualified when full grammar
/// is unavailable; no partial proof is rhetorically called a cause.
fn consequence_surface(s:&Interaction,proof:&Value,grant:&Value,cache:&mut super::meaning_response::surface_cache::Cache,budget:&mut u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let Ok(conclusion)=decode::<Atom>(&proof["actualConsequenceAtom"],"actual source conversational consequence")else{return Ok(None);};
 let Ok(premises)=decode::<Vec<Atom>>(&proof["actualExactConsequenceRuleReplay"]["actualExactGroundedPremises"],"exact currently grounded consequence premises")else{return Ok(None);};
 if premises.is_empty(){return Ok(None);}
 let Some(result)=native_surface(s,&conclusion,cache,c)?else{return Ok(None);};
 let mut realized=vec![];for atom in &premises{let Some(row)=native_surface(s,atom,cache,c)?else{return Ok(None);};realized.push(row);}
 let all_grammar=result["actualExactNativeTargetGrammarQualified"]==true&&realized.iter().all(|row|row["actualExactNativeTargetGrammarQualified"]==true);
 let mut composition=Value::Null;
 if all_grammar&&*budget>0{
  let rows=std::iter::once(&result).chain(realized.iter()).collect::<Vec<_>>();let mut local=grant.clone();local["work"]=json!(*budget);
  let composed=multilingual_discourse::compose_group(s,&rows,multilingual_discourse::Relation::Explanation,proof,&local,c)?;*budget=budget.saturating_sub(composed.work);
  if let Some(row)=composed.surface{composition=row;}
 }
 let language=s.language.as_str();let sep=if language=="ja"{""}else{" "};
 let text=if let Some(text)=composition["text"].as_str(){punct(text,language)}else{
  let head=match language{"fr"=>"Les prémisses enregistrées nécessaires sont :","de"=>"Die erforderlichen belegten Prämissen sind:","ja"=>"必要な記録済みの前提は：",_=>"The recorded premises needed for this are:"};
  let tail=match language{"fr"=>"La règle étaye donc :","de"=>"Die Regel stützt damit:","ja"=>"この規則から支持される結論は：",_=>"The recorded rule therefore supports:"};
  let p=realized.iter().filter_map(|r|r["text"].as_str()).map(|text|punct(text,language)).collect::<Vec<_>>().join(sep);
  format!("{head}{sep}{p}{sep}{tail}{sep}{}",punct(result["text"].as_str().unwrap_or(""),language))
 };
 Ok(Some(json!({"text":text,"actualSourceConditionalProof":proof,"actualNativeConsequenceSurface":result,"actualExactRequiredPremiseSurfaces":realized,"actualNativeCompleteExplanationComposition":composition,"actualFullNativeExplanationGrammar":composition.is_object(),"actualSourceProofNotNewIndependentObservation":true,"externalEffectsAuthorized":false})))
}
/// Form an ordinary direct conversational answer using the complete
/// admitted owner assertion, current exact source proofs and any real
/// derived consequence joining an earlier original context to this turn.
fn compose_inner(s:&Interaction,grant:&Value,remaining:&mut u64,c:&AtomicBool)->Result<Option<Value>,String>{
 // Reserve the surface grant once and return the actual unused work
 // regardless of successful delivery, deferral, or cancellation.
 let reserved=remaining.saturating_mul(2)/3;*remaining=remaining.saturating_sub(reserved);let planned=s.meaning["atoms"].as_array().map(Vec::len).unwrap_or(1).saturating_add(1);let mut cache=super::meaning_response::surface_cache::Cache::new(grant,reserved,planned);
 let result=compose_inner_with_cache(s,grant,remaining,&mut cache,c);*remaining=remaining.saturating_add(reserved.saturating_sub(cache.work_used()));result
}
fn compose_inner_with_cache(s:&Interaction,grant:&Value,remaining:&mut u64,surface_cache:&mut super::meaning_response::surface_cache::Cache,c:&AtomicBool)->Result<Option<Value>,String>{
 if s.phase!="done"||!matches!(s.meaning["act"].as_str(),Some("assert"|"query"))||s.answers["status"]!="supported"||s.answers["closureComplete"]!=true||s.answers["conflicts"].as_array().is_some_and(|r|!r.is_empty())||!matches!(s.language.as_str(),"en"|"fr"|"de"|"ja")||s.responses.is_empty(){return Ok(None);}
 if ["sourceRevisionConversationRecord","actualMeaningRevisionCommunication","actualCurrentPerceptualCorrection","goalAgendaUpdates","conversationPurposeUpdates","semanticTaskContinuityUpdates"].iter().any(|k|!s.answers[*k].is_null())||["actualOriginalUtteranceCorrections","supersedesFact","supersedesFacts","revisionProposal","openEventFrame","sourceAdditiveScope","actualOriginalCompoundClauseScope"].iter().any(|k|!s.meaning[*k].is_null()){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8)>memory{return Ok(None);}
 let assertion=s.meaning["act"]=="assert";if assertion&&s.answers["actualMeaningCommunicativeProgram"].is_object(){return Ok(None);}
 let Some((graph,roots))=super::super::meaning_context::accepted_query_projection(s)?else{return Ok(None);};let [root]=roots.as_slice()else{return Ok(None);};let Some(node)=graph.expressions.get(root)else{return Ok(None);};
 if node.scope.mode!=ScopeMode::NativeContext||!matches!(&node.expression,Expression::Speech{force,..} if (assertion&&*force==SpeechForce::Assert)||(!assertion&&matches!(force,SpeechForce::Question|SpeechForce::Explain)))||graph.alternatives.iter().any(|a|a.admission==Admission::CompetingCompleteReading&&a.expression!=*root&&graph.sources.get(&a.original_source_pin).is_some_and(|p|p.root==s.source&&p.original_byte_span.is_some_and(|[a,b]|a>=s.source_text_origin_offset&&b<=s.source_text_origin_offset.saturating_add(s.text.len()as u64)))){return Ok(None);}
 let Some(original)=graph.native_atoms(root)else{return Ok(None);};if original.is_empty()||original!=atoms(&s.meaning)?||original.iter().any(|a|a.predicate.starts_with("event_")){return Ok(None);}
 let Some(grounded)=grounded_turn::acquire(s,&original,remaining,memory,c)?else{return Ok(None);};let current=&grounded.atoms;
 let personal=if assertion{first_person_role(s)}else{vec![]};
 let search=*remaining/2;let mut retrieval=search;let link_grant=(search/2).max(1).min(retrieval);let mut link_work=link_grant;
 let links=semantic_links::LinkIndex::acquire(s,current,grant,&mut link_work,c)?;retrieval=retrieval.saturating_sub(link_grant.saturating_sub(link_work));
 let prior=prior_claims(s,&links,&mut retrieval,c)?;let mut inferred=consequences(s,&grounded,&prior,grant,&mut retrieval,c)?;
 let contextual_incomplete=links.incomplete||retrieval==0;*remaining=remaining.saturating_sub(search.saturating_sub(retrieval));
 // Prefer actual consequences that join more of the current original
 // statement's independently proved premises, then the shorter exact
 // derivation. No unrelated earlier claim is selected by recency alone.
 inferred.sort_by_key(|row|(std::cmp::Reverse(row["actualCurrentSourcePremises"].as_array().map_or(0,Vec::len)),row["actualNativeDerivationDAG"].as_object().map_or(usize::MAX,serde_json::Map::len)));
 let mut native_inference=vec![];let mut covered=BTreeSet::<String>::new();let mut emitted=BTreeSet::<String>::new();let mut used_bytes=0u64;let mut delivery_deferred=false;
 for proof in inferred{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native contextual consequence delivery".into());}
  let Ok(atom)=decode::<Atom>(&proof["actualConsequenceAtom"],"actual independently derived conversational consequence")else{continue;};
  let key=atom.key();if emitted.contains(&key){continue;}
  let Some(row)=consequence_surface(s,&proof,grant,surface_cache,remaining,c)?else{delivery_deferred=true;continue;};let extent=crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(8);
  if used_bytes.saturating_add(extent)>memory/8{delivery_deferred=true;continue;}used_bytes=used_bytes.saturating_add(extent);
  emitted.insert(key);
  for premise in proof["actualCurrentSourcePremises"].as_array().into_iter().flatten(){if let Ok(atom)=decode::<Atom>(&premise["actualCurrentProposition"],"actual current conversational premise"){covered.insert(atom.key());}}
  native_inference.push(row);
 }
 let remaining_current=current.iter().filter(|a|!covered.contains(&a.key())).cloned().collect::<Vec<_>>();
 let additive=if remaining_current.is_empty(){vec![]}else{additive_context(s,&remaining_current,&prior,&links,grant,surface_cache,remaining,c,if assertion{1}else{4})?};
 // No source-supported consequence or independently relevant previous
 // context means there is no new communicative content here. Preserve
 // the incumbent original reply rather than manufacturing a success
 // by a generic acknowledgment followed by the owner's echoed words.
 if native_inference.is_empty()&&additive.is_empty(){return Ok(None);}
 let language=s.language.as_str();let sep=if language=="ja"{""}else{" "};let mut paragraphs=vec![];let mut delivery_segments=vec![];
 for row in &native_inference{if let Some(text)=row["text"].as_str().filter(|v|!v.trim().is_empty()){paragraphs.push(text.to_owned());delivery_segments.push(json!({"text":text,"semanticMove":"source-derived-relevant-consequence","actualProof":row,"actualAdditionalContentNotOriginalFulfillment":true}));}}
 if !additive.is_empty(){
  let mut previous=Vec::new();for row in &additive{
   let Some(text)=row["actualNativeEarlierPropositionSurface"]["text"].as_str().filter(|text|!text.trim().is_empty())else{continue;};
   previous.push(punct(text,language));
  }
  if !previous.is_empty(){let lead=match language{"fr"=>"Ce point rejoint aussi ce que vous aviez évoqué :","de"=>"Das knüpft auch an deinen früheren Punkt an:","ja"=>"この点は以前お話しされた内容ともつながっています：",_=>"That also connects to what you brought up earlier:"};let text=format!("{lead}{sep}{}",previous.join(sep));paragraphs.push(text.clone());delivery_segments.push(json!({"text":text,"semanticMove":"independent-earlier-relevant-context","actualProof":additive,"actualAdditiveRelationNotImpliedCause":true,"actualAdditionalContentNotOriginalFulfillment":true}));}
 }
 let text=paragraphs.join(if language=="ja"{"\n"}else{"\n\n"});if text.trim().is_empty(){return Ok(None);}
 Ok(Some(json!({"operator":"source-current-conversational-exchange","text":text,"actualOriginalOwnerUtteranceSource":s.source,"actualOriginalOwnerUtteranceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalOwnerUtteranceByteSpan":[s.source_text_origin_offset,s.source_text_origin_offset.saturating_add(s.text.len()as u64)],"actualKnowledgeRevision":s.knowledge.revision,"actualAcceptedMeaningGraphRoot":root,"actualCompleteOwnerStatementClaims":if assertion{json!(grounded.claims)}else{Value::Null},"actualCompleteCurrentAnswerPremises":if assertion{Value::Null}else{json!(grounded.claims)},"actualOriginalQueryNotNewFactualEvidence":!assertion,"actualOriginalFirstPersonSourceRoles":personal,"actualRealizedSourceLinkedConsequences":native_inference,"actualExactDeliverySegments":delivery_segments,"actualEarlierAdditiveRelationContinuity":additive,"actualPriorContextNotAssumedRelevantWithoutProof":true,"actualPriorContextSearchResourceDeferred":contextual_incomplete||*remaining==0,"actualAdditionalConsequenceDeliveryDeferred":delivery_deferred,"actualOriginalStatementProofRetainedWithoutUnnecessarySurfaceEcho":true,"actualAdditionalConversationalContentNotReplacementOfOriginalAnswer":true,"ownerReportedStateNotIndependentObservation":assertion,"unknownPrivateIntentNotInferred":true,"originalResponseSemanticScopePreserved":true,"externalEffectsAuthorized":false})))
}

pub(super) fn compose(s:&mut Interaction,grant:&Value,budget:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let mut remaining=budget;let outcome=compose_inner(s,grant,&mut remaining,c);let used=budget.saturating_sub(remaining);if used>0{experience(s,"language.native-contextual-exchange",used,None,Value::Null);}outcome
}
