//! Ordinary conversation as an exchange over the admitted native meaning
//! graph. A new owner statement can answer an earlier concern, add a
//! genuinely relevant premise or simply disclose information. Related
//! propositions do not become implications without a real native proof.
use super::*;
mod semantic_links;
use crate::cognition::semantic::meaning_graph::{Admission,Expression,SpeechForce,ScopeMode};
fn signature(atom:&Atom)->(String,usize){(atom.predicate.clone(),atom.arguments.len())}
fn source_proof(s:&Interaction,atom:&Atom)->Result<Option<Value>,String>{
 let proof=s.knowledge.query(atom,s.time)?;if proof["closureComplete"]!=true||proof["status"]!="supported"{return Ok(None);}
 let owner=proof["positive"].as_array().into_iter().flatten().filter(|w|w["sources"].as_array().into_iter().flatten().any(|r|r==&json!(s.source))).cloned().collect::<Vec<_>>();if owner.is_empty(){return Ok(None);}Ok(Some(json!({"atom":atom,"actualCurrentOwnerSourceWitnesses":owner,"actualCurrentProof":proof,"ownerAttributedReportNotIndependentWorldObservation":true})))
}
fn native_surface(s:&Interaction,a:&Atom,cache:&mut super::meaning_response::surface_cache::Cache,c:&AtomicBool)->Result<Option<Value>,String>{
 match cache.native(s,a,c){Ok(v)=>Ok(v),Err(e)if e.starts_with("E_RESOURCE")=>Ok(None),Err(e)=>Err(e)}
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
  for row in group["actualGroundedPropositions"].as_array().into_iter().flatten(){if *remaining==0{break;}*remaining-=1;let Ok(atom)=decode::<Atom>(&row["atom"],"actual retained context proposition")else{continue;};if atom.validate(true).is_err()||!links.incomplete&&!links.relevant(&atom){continue;}
   claims.entry(atom.key()).or_default().push(json!({"actualOriginalSource":source,"actualOriginalSourceSpan":group["actualOriginalSourceSpan"],"actualPriorSemanticProofGroup":group["actualTypedMeaningProofGroupIdentity"],"actualOriginalBeliefId":row["originalBeliefId"],"actualOriginalSourceRoots":row["sourceRoots"],"actualOriginalProposition":atom,"actualOriginalTurnPosition":group["actualNativeSemanticTurnPosition"]}));
  }
 }
 // Independently admitted original owner statements may have no answer
 // group. Their original source and native fact remain directly checkable.
 for row in conversation_graph::entries(s){if c.load(Ordering::Acquire)||*remaining==0{break;}*remaining-=1;if row["actualAdmittedAct"]!="assert"{continue;}let Some(source)=row["originalSource"].as_str().filter(|v|super::turn_synthesis::live_expression_source(s,v)&&*v!=s.source.as_str())else{continue;};
  for raw in row["semanticAtoms"].as_array().into_iter().flatten(){if *remaining==0{break;}*remaining-=1;let Ok(atom)=decode::<Atom>(raw,"original independently admitted owner statement")else{continue;};if atom.validate(true).is_err()||!links.incomplete&&!links.relevant(&atom){continue;}
   let id=owner_statement_id(source,&atom)?;let mut at=0usize;let mut matched=false;while let Some(slot)=s.knowledge.next_query_candidate(&atom,at){if *remaining==0{break;}*remaining-=1;at=slot.saturating_add(1);if s.knowledge.beliefs.get(slot).and_then(Option::as_ref).is_some_and(|b|b.atom==atom&&b.bases.contains(&id)&&b.sources.contains(source)&&!b.epistemic.conditional()&&b.valid.contains(s.time)){matched=true;break;}}if !matched{continue;}
   claims.entry(atom.key()).or_default().push(json!({"actualOriginalSource":source,"actualOriginalSourceSpan":row["originalUtteranceByteSpan"],"actualOriginalOwnerStatementId":id,"actualOriginalSourceTurnDigest":row["digest"],"actualOriginalProposition":atom,"actualOriginalSourceRoots":row["sourceRoots"]}));
  }
 }
 Ok(claims)
}
fn trace(s:&Interaction,b:&semantic::Belief,current:&BTreeSet<String>,prior:&BTreeMap<String,Vec<Value>>,budget:&mut u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let mut pending=b.parents.clone();let mut visited=BTreeSet::new();let mut actual_current=BTreeMap::<String,Value>::new();let mut actual_prior=BTreeMap::<String,Value>::new();let mut witnesses=BTreeMap::<usize,Value>::new();
 while let Some(slot)=pending.pop(){if !visited.insert(slot){continue;}if *budget==0||c.load(Ordering::Acquire){return Ok(None);}*budget-=1;let Some(node)=s.knowledge.beliefs.get(slot).and_then(Option::as_ref)else{return Ok(None);};if node.epistemic.conditional()||!node.valid.contains(s.time){return Ok(None);}
  let key=node.atom.key();if current.contains(&key)&&node.sources.contains(&s.source){actual_current.insert(key.clone(),json!({"actualCurrentProposition":node.atom,"actualNativeBeliefId":node.id,"actualSourceRoots":node.sources}));}
  if let Some(rows)=prior.get(&key){for row in rows{
   let source=row["actualOriginalSource"].as_str().unwrap_or("");let id=row["actualOriginalBeliefId"].as_str();let base=row["actualOriginalOwnerStatementId"].as_str();
   if id==Some(node.id.as_str())||base.is_some_and(|id|node.bases.contains(id))&&node.sources.contains(source){actual_prior.entry(json!([source,key]).to_string()).or_insert_with(||json!({"actualOriginalPriorPropositionWitness":row,"actualCurrentNativeBeliefId":node.id,"actualCurrentNativeBeliefSources":node.sources}));}
  }}
  let actual_rule=node.rule.as_ref().and_then(|id|s.knowledge.rules.iter().find(|r|r.id==*id));if node.rule.is_some()&&actual_rule.is_none(){return Ok(None);}
  witnesses.insert(slot,json!({"actualBelief":node.id,"actualAtom":node.atom,"actualProofParents":node.parents,"actualRule":actual_rule.map(|r|r.id.clone()),"actualSources":node.sources}));pending.extend(node.parents.iter().copied());
 }
 if actual_current.is_empty()||actual_prior.is_empty(){return Ok(None);}
 let Some(rule)=b.rule.as_ref().and_then(|id|s.knowledge.rules.iter().find(|r|r.id==*id))else{return Ok(None);};
 Ok(Some(json!({"actualCurrentSourcePremises":actual_current.into_values().collect::<Vec<_>>(),"actualOriginalPriorContextPremises":actual_prior.into_values().collect::<Vec<_>>(),"actualNativeDerivationDAG":witnesses,"actualConsequenceBeliefId":b.id,"actualConsequenceAtom":b.atom,"actualNativeConsequenceRule":rule,"actualConclusionSources":b.sources,"logicalDependencyNotPhysicalCause":true,"originalConversationScopeNotExpanded":true})))
}
fn consequences(s:&Interaction,current:&[Atom],prior:&BTreeMap<String,Vec<Value>>,grant:&Value,budget:&mut u64,c:&AtomicBool)->Result<Vec<Value>,String>{
 let current_keys=current.iter().map(Atom::key).collect::<BTreeSet<_>>();if prior.is_empty()||s.knowledge.rules.is_empty()||*budget==0{return Ok(vec![]);}
 // Index actual rule predicates once. This selects only the source-linked
 // semantic frontier, not all historical facts or all relation labels.
 let mut by_premise=BTreeMap::<(String,usize),BTreeSet<(String,usize)>>::new();
 for rule in &s.knowledge.rules{if *budget==0||c.load(Ordering::Acquire){return Ok(vec![]);}*budget-=1;let output=signature(&rule.conclusion);for p in &rule.premises{by_premise.entry(signature(p)).or_default().insert(output.clone());}}
 let mut frontier=current.iter().map(signature).collect::<Vec<_>>();let mut reachable=BTreeSet::new();let mut seen=BTreeSet::new();
 while let Some(k)=frontier.pop(){if !seen.insert(k.clone()){continue;}if *budget==0{return Ok(vec![]);}*budget-=1;for target in by_premise.get(&k).into_iter().flatten(){if reachable.insert(target.clone()){frontier.push(target.clone());}}}
 let mut output=BTreeMap::<String,Value>::new();
 for (predicate,arity) in reachable{for b in s.knowledge.live_relation_beliefs(&predicate,arity,s.time){if *budget==0||c.load(Ordering::Acquire){break;}*budget-=1;
  let key=b.atom.key();if b.rule.is_none()||current_keys.contains(&key)||prior.contains_key(&key)||!b.sources.contains(&s.source)||b.atom.predicate.starts_with("event_"){continue;}
  if !s.knowledge.query_complete(std::slice::from_ref(&b.atom))||s.knowledge.query(&b.atom,s.time)?["status"]!="supported"{continue;}
  let Some(witness)=trace(s,b,&current_keys,prior,budget,c)?else{continue;};let cost=crate::cognition::workspace::serialized_extent(&witness)?.saturating_mul(8);if cost>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/8{continue;}
  let entry=output.entry(key).or_insert(witness.clone());if witness["actualNativeDerivationDAG"].as_object().map_or(usize::MAX,serde_json::Map::len)<entry["actualNativeDerivationDAG"].as_object().map_or(usize::MAX,serde_json::Map::len){*entry=witness;}
 }}
 Ok(output.into_values().collect())
}
fn additive_context(s:&Interaction,current:&[Atom],prior:&BTreeMap<String,Vec<Value>>,links:&semantic_links::LinkIndex,grant:&Value,cache:&mut super::meaning_response::surface_cache::Cache,budget:&mut u64,c:&AtomicBool)->Result<Vec<Value>,String>{
 let positions=super::super::meaning_context::source_order(s).into_iter().chain(conversation_graph::retained_source_order(s)).enumerate().fold(BTreeMap::new(),|mut m,(i,id)|{m.entry(id).or_insert(i);m});
 let current_keys=current.iter().map(Atom::key).collect::<BTreeSet<_>>();let mut matches=BTreeMap::<(usize,String),Vec<Value>>::new();
 for (key,rows) in prior{if *budget==0||c.load(Ordering::Acquire){break;}*budget-=1;if current_keys.contains(key){continue;}
  let Some(first)=rows.first()else{continue;};let Ok(old)=decode::<Atom>(&first["actualOriginalProposition"],"actual retained conversational relation")else{continue;};if old.validate(true).is_err(){continue;}
  let proof=s.knowledge.query(&old,s.time)?;if proof["closureComplete"]!=true||proof["status"]!="supported"{continue;}
  for r in rows{if *budget==0||c.load(Ordering::Acquire){break;}*budget-=1;let Some(source)=r["actualOriginalSource"].as_str().filter(|v|*v!=s.source.as_str())else{continue;};let Some(&position)=positions.get(source)else{continue;};
   let connections=links.relation(&old,r,budget,c);if connections.is_empty(){continue;}
   let actual=proof["positive"].as_array().into_iter().flatten().filter(|p|r["actualOriginalBeliefId"].as_str().is_some_and(|id|p["belief"]==id)||r["actualOriginalOwnerStatementId"].is_string()&&p["sources"].as_array().into_iter().flatten().any(|v|v.as_str()==Some(source))).cloned().collect::<Vec<_>>();if actual.is_empty(){continue;}
   let anchors=connections.iter().filter_map(|v|v.get("actualCurrentOriginalProposition")).cloned().collect::<Vec<_>>();
   let row=json!({"actualPriorProposition":old,"actualCurrentRelatedPropositions":anchors,"actualOriginalEarlierSourceWitness":r,"actualCurrentIndependentPriorProofs":actual,"actualSourceGroundedSemanticRelationConnections":connections,"actualAdditiveDiscourseRelationOnly":true,"noNewEventOrCausalDependencyInferred":true});
   if crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(8)>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/8{continue;}
   matches.entry((position,source.into())).or_default().push(row);
  }
 }
 // Choose the closest independently relevant prior source, not a recently
 // seen source with no actual semantic role link. Distinct relevant
 // propositions in that source stay separate.
 let Some((_,rows))=matches.into_iter().next()else{return Ok(vec![]);};let mut out=vec![];let mut seen=BTreeSet::new();
 for row in rows{let a=decode::<Atom>(&row["actualPriorProposition"],"current retained prior source relation")?;if !seen.insert(a.key()){continue;}let Some(surface)=native_surface(s,&a,cache,c)?else{continue;};out.push(json!({"actualPriorSourceRelationWitness":row,"actualNativeEarlierPropositionSurface":surface}));}
 Ok(out)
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
 if s.phase!="done"||s.meaning["act"]!="assert"||s.answers["status"]!="supported"||s.answers["closureComplete"]!=true||s.answers["conflicts"].as_array().is_some_and(|r|!r.is_empty())||!matches!(s.language.as_str(),"en"|"fr"|"de"|"ja")||s.responses.is_empty(){return Ok(None);}
 if ["sourceRevisionConversationRecord","actualMeaningRevisionCommunication","actualCurrentPerceptualCorrection","goalAgendaUpdates","conversationPurposeUpdates","semanticTaskContinuityUpdates","actualMeaningCommunicativeProgram"].iter().any(|k|!s.answers[*k].is_null())||["actualOriginalUtteranceCorrections","supersedesFact","supersedesFacts","revisionProposal","openEventFrame","sourceAdditiveScope","actualOriginalCompoundClauseScope"].iter().any(|k|!s.meaning[*k].is_null()){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8)>memory{return Ok(None);}
 let Some((graph,roots))=super::super::meaning_context::accepted_query_projection(s)?else{return Ok(None);};let [root]=roots.as_slice()else{return Ok(None);};let Some(node)=graph.expressions.get(root)else{return Ok(None);};
 if node.scope.mode!=ScopeMode::NativeContext||!matches!(&node.expression,Expression::Speech{force:SpeechForce::Assert,..})||graph.alternatives.iter().any(|a|a.admission==Admission::CompetingCompleteReading&&a.expression!=*root&&graph.sources.get(&a.original_source_pin).is_some_and(|p|p.root==s.source&&p.original_byte_span.is_some_and(|[a,b]|a>=s.source_text_origin_offset&&b<=s.source_text_origin_offset.saturating_add(s.text.len()as u64)))){return Ok(None);}
 let Some(current)=graph.native_atoms(root)else{return Ok(None);};if current.is_empty()||current!=atoms(&s.meaning)?||current.iter().any(|a|a.validate(true).is_err()||a.predicate.starts_with("event_")){return Ok(None);}
 let mut claims=vec![];let mut original_surfaces=vec![];
 for a in &current{if *remaining==0||c.load(Ordering::Acquire){return Ok(None);}*remaining-=1;let Some(proof)=source_proof(s,a)?else{return Ok(None);};let Some(surface)=native_surface(s,a,surface_cache,c)?else{return Ok(None);};let Some(text)=surface["text"].as_str().filter(|v|!v.trim().is_empty())else{return Ok(None);};original_surfaces.push(punct(text,&s.language));claims.push(json!({"actualOriginalProposition":a,"actualSourceProof":proof,"actualNativeSurface":surface}));}
 let personal=first_person_role(s);
 // Preserve a physical share for natural response realization, rather
 // than let contextual retrieval exhaust the entire speech grant.
 let search=*remaining/2;let mut retrieval=search;let link_grant=(search/3).max(1).min(retrieval);let mut link_work=link_grant;let links=semantic_links::LinkIndex::acquire(s,&current,grant,&mut link_work,c)?;retrieval=retrieval.saturating_sub(link_grant.saturating_sub(link_work));let prior=prior_claims(s,&links,&mut retrieval,c)?;let inferred=consequences(s,&current,&prior,grant,&mut retrieval,c)?;let contextual_incomplete=links.incomplete||retrieval==0;*remaining=remaining.saturating_sub(search.saturating_sub(retrieval));
 let additive=if inferred.is_empty(){additive_context(s,&current,&prior,&links,grant,surface_cache,remaining,c)?}else{vec![]};
 // Personal disclosure without a demonstrated semantic connection receives
 // a concise natural acknowledgment, not a generic task/question prompt.
 // Ordinary non-personal facts retain the incumbent unless genuinely new
 // source-linked inference was established.
 if personal.is_empty()&&inferred.is_empty()&&additive.is_empty(){return Ok(None);}
 let mut conclusion=vec![];let mut native_inference=vec![];
 for proof in inferred{let Ok(a)=decode::<Atom>(&proof["actualConsequenceAtom"],"actual independently derived conversational consequence")else{continue;};let Some(surface)=native_surface(s,&a,surface_cache,c)?else{continue;};let Some(text)=surface["text"].as_str().filter(|v|!v.trim().is_empty())else{continue;};conclusion.push(punct(text,&s.language));native_inference.push(json!({"actualSourceConditionalProof":proof,"actualNativeConsequenceSurface":surface}));}
 let language=s.language.as_str();let separator=if language=="ja"{""}else{" "};let content=original_surfaces.join(separator);
 let prefix=match language{"fr"=>"D’accord.","de"=>"Verstanden.","ja"=>"わかりました。",_=>"Got it."};
 let mut text=format!("{prefix}{separator}{content}");
 if !conclusion.is_empty(){let lead=match language{"fr"=>"Avec les éléments que nous avions déjà établis, cela permet de conclure :","de"=>"Zusammen mit den zuvor belegten Zusammenhängen folgt daraus:","ja"=>"先ほど確かめた関係と合わせると、次のことが言えます。",_=>"Together with what you established earlier, this supports:"};text.push_str(separator);text.push_str(lead);text.push_str(separator);text.push_str(&conclusion.join(separator));}
 if native_inference.is_empty()&&!additive.is_empty(){let lead=match language{"fr"=>"Cela rejoint ce que vous aviez évoqué :","de"=>"Das knüpft an deinen früheren Punkt an:","ja"=>"以前の内容ともつながっています：",_=>"That connects to the earlier point:"};let context=additive.iter().filter_map(|r|r["actualNativeEarlierPropositionSurface"]["text"].as_str()).map(|t|punct(t,language)).collect::<Vec<_>>();if !context.is_empty(){text.push_str(separator);text.push_str(lead);text.push_str(separator);text.push_str(&context.join(separator));}}
 if personal.is_empty()&&native_inference.is_empty()&&additive.is_empty(){return Ok(None);}
 Ok(Some(json!({"operator":"source-current-conversational-exchange","text":text,"actualAcceptedMeaningGraphRoot":root,"actualCompleteOwnerStatementClaims":claims,"actualOriginalFirstPersonSourceRoles":personal,"actualRealizedSourceLinkedConsequences":native_inference,"actualEarlierAdditiveRelationContinuity":additive,"actualPriorContextNotAssumedRelevantWithoutProof":true,"actualPriorContextSearchResourceDeferred":contextual_incomplete||*remaining==0,"ownerReportedStateNotIndependentObservation":true,"unknownPrivateIntentNotInferred":true,"originalResponseSemanticScopePreserved":true,"externalEffectsAuthorized":false})))
}

pub(super) fn compose(s:&mut Interaction,grant:&Value,budget:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let mut remaining=budget;let outcome=compose_inner(s,grant,&mut remaining,c);let used=budget.saturating_sub(remaining);if used>0{experience(s,"language.native-contextual-exchange",used,Some(matches!(&outcome,Ok(Some(_)))),Value::Null);}outcome
}
