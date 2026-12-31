//! Shared original-objective representation for engineering beyond admitted
//! source families. Exact language spans, candidate semantic roles, relations
//! and missing mechanisms survive when no executable implementation exists.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn normalized(s:&str)->String{s.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|x|!x.is_empty()).collect::<Vec<_>>().join(" ")}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: original requirement graph".into())}else{Ok(())}}
#[derive(Clone)]struct Token{id:u64,parent:u64,span:[usize;2],raw:String,pos:String,role:String}
fn tokens(original:&str,contract:&Value,memory:u64,c:&AtomicBool)->R<BTreeMap<u64,Token>>{
 let rows=contract["sourceTokens"].as_array().ok_or("E_SCOPE: original requirement token inventory")?;
 let extent=(rows.len()as u64).saturating_mul(512).saturating_add((original.len()as u64).saturating_mul(4));if extent>memory/8{return Err(format!("E_RESOURCE: original requirement token graph needs {extent} bytes"));}
 let mut result=BTreeMap::new();
 for r in rows{stop(c)?;
  // The actual source structural inventory owns token identity and parent
  // links. A semantic projection is optional, acquired only by mechanisms
  // that consume it. Ordinary conversation can deliberately defer that
  // projection; absent sourceSemanticNodeId is NOT absent original text.
  let id=r["tokenId"].as_u64().filter(|n|*n>0).ok_or("E_SCOPE: original structural token identity")?;
  if r["sourceSemanticNodeId"].as_u64().is_some_and(|semantic|semantic!=id){return Err("E_INTEGRITY: optional semantic link disagrees with original structural token".into());}
  let span:[usize;2]=serde_json::from_value(r["originalSpan"].clone()).map_err(|_|"E_SCOPE: original token span")?;let raw=r["originalText"].as_str().ok_or("E_SCOPE: original token text")?;
  if original.get(span[0]..span[1])!=Some(raw)||span[0]>=span[1]||result.insert(id,Token{id,parent:r["predictedParent"].as_u64().unwrap_or(0),span,raw:raw.to_owned(),pos:r["partOfSpeech"].as_str().unwrap_or("").into(),role:r["dependentRole"].as_str().unwrap_or("").into()}).is_some(){return Err("E_INTEGRITY: exact original requirement token changed".into());}
 }
 for token in result.values(){if token.parent!=0&&!result.contains_key(&token.parent){return Err("E_INTEGRITY: original structural parent outside token inventory".into());}}
 Ok(result)
}
fn morph(t:&Token,model:&control_language_structure::StructureModel)->BTreeSet<String>{let mut forms=BTreeSet::from([normalized(&t.raw)]);if let Some(s)=&model.semantic{forms.extend(s.lemmas(&t.raw).into_iter().map(|x|normalized(&x)));}forms.retain(|v|!v.is_empty());forms}
fn spans(t:&[&Token])->Vec<Value>{t.iter().map(|t|json!({"tokenId":t.id,"sourceSpan":t.span,"originalText":t.raw,"originalRole":t.role})).collect()}
fn nearest_clause(t:&Token,all:&BTreeMap<u64,Token>,clauses:&BTreeSet<u64>)->Option<u64>{let mut cur=t.id;let mut seen=BTreeSet::new();while seen.insert(cur){if clauses.contains(&cur){return Some(cur);}cur=all.get(&cur)?.parent;if cur==0{return None;}}None}
/// The core graph is derived from source structure and acquired lexical
/// verb senses, not a manually enumerated product or operation taxonomy.
/// Surface list ambiguity, shared object hypotheses, explicit constraints and
/// original source ranges remain distinct from established semantics.
pub(super) fn derive(original:&str,contract:&Value,model:&control_language_structure::StructureModel,memory:u64,c:&AtomicBool)->R<Value>{
 if contract["originalSha256"]!=sha(original){return Err("E_SCOPE: exact source requirement objective".into());}
 if (original.len()as u64).saturating_mul(32)>memory/4{return Err("E_RESOURCE: original requirement source objective extent".into());}
 let all=tokens(original,contract,memory,c)?;let mut children=BTreeMap::<u64,Vec<&Token>>::new();for t in all.values(){children.entry(t.parent).or_default().push(t);}
 let mut by_span=all.values().collect::<Vec<_>>();by_span.sort_by_key(|t|(t.span[0],t.span[1],t.id));let mut clauses=BTreeMap::<u64,&Value>::new();for row in contract["candidateObligations"].as_array().into_iter().flatten(){let id=row["clauseId"].as_u64().ok_or("E_SCOPE: original clause identity")?;if clauses.insert(id,row).is_some(){return Err("E_INTEGRITY: duplicate source clause".into());}}
 let mut competing_actions=BTreeMap::<u64,&Value>::new();
 for alternative in contract["unresolvedPotentialObligations"].as_array().into_iter().flatten(){
  let Some(id)=alternative["originalPrimaryTokenId"].as_u64()else{continue;};let Some(t)=all.get(&id)else{continue;};
  if alternative["predicateSpan"]!=json!(t.span)||alternative["originalPredicate"]!=t.raw||alternative["meaningEstablished"]!=false||alternative["requiredIndependentMeaningResolution"]!=true{continue;}
  let Some(readings)=alternative["competingActionReadings"].as_array().filter(|v|!v.is_empty())else{continue;};
  if readings.iter().any(|r|r["predicateSpan"]!=json!(t.span)||r["meaningEstablished"]!=false){continue;}
  competing_actions.insert(id,alternative);clauses.entry(id).or_insert(&readings[0]);
 }
 let clause_ids=clauses.keys().copied().collect::<BTreeSet<_>>();let mut heads=Vec::<&Token>::new();
 for t in all.values(){if matches!(t.pos.as_str(),"NOUN"|"PROPN"|"PRON")&&!matches!(t.role.as_str(),"compound"|"flat"|"appos"){heads.push(t);}}
 let mut entity_roles=Vec::<Value>::new();let mut mentions=BTreeMap::<u64,String>::new();let mut known=BTreeMap::<String,Vec<usize>>::new();
 for h in heads{stop(c)?;let mut members=vec![h];let mut queue=VecDeque::from([h.id]);let mut seen=BTreeSet::from([h.id]);
  while let Some(parent)=queue.pop_front(){stop(c)?;for &t in children.get(&parent).into_iter().flatten().filter(|t|matches!(t.role.as_str(),"compound"|"appos"|"flat"|"amod"|"nummod")){if seen.insert(t.id){members.push(t);queue.push_back(t.id);}}}
  members.sort_by_key(|t|t.span[0]);let head_forms=morph(h,model);let signature=members.iter().filter(|t|t.id!=h.id&&matches!(t.pos.as_str(),"NOUN"|"PROPN")).map(|x|normalized(&x.raw)).collect::<Vec<_>>();
  let mut exact=BTreeSet::new();if h.pos!="PRON"{for form in &head_forms{let key=format!("{}|{}",form,signature.join(" "));exact.extend(known.get(&key).into_iter().flatten().copied());}}
  let assigned=if exact.len()==1{*exact.first().unwrap()}else{let ordinal=entity_roles.len();entity_roles.push(json!({"roleId":format!("source-entity-{ordinal}"),"sourceHeadForms":head_forms,"compoundSourceRole":signature,"originalMentions":[],"identityAlternatives":exact.iter().map(|i|format!("source-entity-{i}")).collect::<Vec<_>>(),"sourceIdentityEstablished":false,"roleTypeHypotheses":["entity","attribute","value","resource"]}));ordinal};
  if h.pos!="PRON"{for form in &head_forms{let key=format!("{}|{}",form,signature.join(" "));let e=known.entry(key).or_default();if !e.contains(&assigned){e.push(assigned);}}}
  let name=format!("source-entity-{assigned}");for t in &members{mentions.insert(t.id,name.clone());}entity_roles[assigned]["originalMentions"].as_array_mut().unwrap().push(json!({"headId":h.id,"sourceTokens":spans(&members),"linkedOriginalClause":nearest_clause(h,&all,&clause_ids),"exactSourcePronoun":h.pos=="PRON","dualNominalActionCandidate":clause_ids.contains(&h.id)}));
 }
 let mut lexical=control_language_structure::lexical_knowledge::Bank::new(memory/4);let lexical_available=memory/4>=control_language_structure::lexical_knowledge::minimum_verification_memory().unwrap_or(u64::MAX);
 let mut requirements=Vec::<Value>::new();let mut direct_roles=BTreeMap::<u64,BTreeSet<String>>::new();let mut roles_by_clause=BTreeMap::<u64,BTreeSet<String>>::new();let mut action_ids=BTreeSet::new();
 // Direct role membership is independent of later hypothesis ordering.
 for h in all.values().filter(|t|mentions.contains_key(&t.id)){if let Some(owner)=nearest_clause(h,&all,&clause_ids){direct_roles.entry(owner).or_default().insert(mentions[&h.id].clone());}}
 for (&id,clause) in &clauses{stop(c)?;let Some(t)=all.get(&id)else{continue;};let pred_forms=morph(t,model);let mut verb_senses=BTreeSet::new();
  if lexical_available{for f in pred_forms.iter().take(6){match lexical.original_candidates(f,"v",c){Ok(senses)=>{for(sense,_)in senses{verb_senses.insert(sense);if verb_senses.len()>=24{break;}}},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{}}}}
  let sentence=clause["sentence"].as_u64().unwrap_or(0);let directive_nearby=clauses.values().any(|r|r["sentence"].as_u64()==Some(sentence)&&r["directiveMorphology"]==true);
  let explicit_action=t.pos=="VERB"||clause["directiveMorphology"]==true;let structural_alternative=competing_actions.contains_key(&id);let alternate_action=!explicit_action&&(structural_alternative||directive_nearby&&!verb_senses.is_empty()&&matches!(t.role.as_str(),"conj"|"xcomp"|"ccomp"|"root"));if explicit_action||alternate_action{action_ids.insert(id);}
  let roles=direct_roles.get(&id).cloned().unwrap_or_default();roles_by_clause.insert(id,roles.clone());
  let mut args=Vec::new();for a in clause["originalArgumentRoles"].as_array().into_iter().flatten(){let span:[usize;2]=match serde_json::from_value(a["originalSpan"].clone()){Ok(x)=>x,Err(_)=>continue};let first=by_span.partition_point(|t|t.span[0]<span[0]);let end=by_span.partition_point(|t|t.span[0]<span[1]);let tied=by_span.get(first..end).into_iter().flatten().filter(|t|t.span[1]<=span[1]).filter_map(|t|mentions.get(&t.id).cloned()).collect::<BTreeSet<_>>();args.push(json!({"originalArgument":a,"candidateEntityRoles":tied,"logicalBindingEstablished":false}));}
  requirements.push(json!({"requirementId":format!("original-requirement-{id}"),"sourceClauseId":id,"originalPredicate":t.raw,"predicateSpan":t.span,"candidatePredicateForms":pred_forms,"acquiredVerbSenseCandidates":verb_senses,"sourcePredicatePartOfSpeech":t.pos,"actionHypotheses":if explicit_action{json!(["original-predicted-action"])}else if alternate_action{json!(["nominal-entity","coordinated-original-action-alternative"])}else{json!(["nominal-or-attribute-constraint"])},
  "sentence":sentence,"originalParentNode":t.parent,"parentRelation":t.role,"directEntityRoleCandidates":roles,"exactOriginalArguments":args,"negativeDirectiveSignal":clause["negativeDirectiveSignal"],"originalAttachedModifierSignals":clause["attachedModifierHypotheses"],"originalSourceSpans":clause["sourceSpans"],"competingOriginalActionReadings":competing_actions.get(&id).map(|v|(*v).clone()),"actualRequiredBehaviorEstablished":false,"freshIndependentOutcomeRequired":true}));
 }
 // A parser can treat an imperative list member as a noun and attach it to
 // a previous object. Preserve candidate shared-object and adjacent action
 // references without forcing a single role or taking favorable outcomes as proof.
 let mut relations=Vec::new();for i in 0..requirements.len(){let id=requirements[i]["sourceClauseId"].as_u64().unwrap();let sentence=requirements[i]["sentence"].as_u64().unwrap_or(0);let parent=all[&id].parent;
  if clauses.contains_key(&parent){relations.push(json!({"fromRequirement":id,"toRequirement":parent,"kind":"original-predicted-clause-dependency","sourceRelation":all[&id].role,"established":false}));}
  let mut neighboring=Vec::new();for j in 0..requirements.len(){if i==j||requirements[j]["sentence"].as_u64()!=Some(sentence){continue;}let z=requirements[j]["sourceClauseId"].as_u64().unwrap();
   let intersection=roles_by_clause[&id].intersection(&roles_by_clause[&z]).cloned().collect::<BTreeSet<_>>();
   if !intersection.is_empty(){relations.push(json!({"fromRequirement":id,"toRequirement":z,"kind":"same-candidate-entity-role","candidateSharedRoles":intersection,"established":false}));}
   if action_ids.contains(&id)&&action_ids.contains(&z)&&i.abs_diff(j)<=2&&roles_by_clause[&id].is_empty()&&!roles_by_clause[&z].is_empty(){neighboring.push(json!({"otherRequirement":z,"candidateSharedObjectRoles":roles_by_clause[&z],"separateOriginalEvidenceNeeded":true}));}
  }requirements[i]["competingSharedObjectHypotheses"]=json!(neighboring);
 }
 // Connect clusters by exact current source dependencies; their purpose,
 // mechanism, inputs, outputs and independent behavior still need to be
 // acquired. This is a structured engineering problem formulation, not an
 // invented implementation or approval to execute external effects.
 let mut groups=Vec::new();let mut visited=BTreeSet::new();for id in clauses.keys().filter(|id|action_ids.contains(id)){if !visited.insert(*id){continue;}let mut todo=VecDeque::from([*id]);let mut members=BTreeSet::from([*id]);while let Some(n)=todo.pop_front(){for e in &relations{let a=e["fromRequirement"].as_u64().unwrap();let z=e["toRequirement"].as_u64().unwrap();let other=if a==n{z}else if z==n{a}else{continue;};if action_ids.contains(&other)&&visited.insert(other){members.insert(other);todo.push_back(other);}}}
 let roles=members.iter().flat_map(|id|roles_by_clause.get(id).into_iter().flatten().cloned()).collect::<BTreeSet<_>>();let originals=requirements.iter().filter(|r|r["sourceClauseId"].as_u64().is_some_and(|id|members.contains(&id))).map(|r|json!({"sourceClauseId":r["sourceClauseId"],"originalPredicate":r["originalPredicate"],"originalSourceSpans":r["originalSourceSpans"],"originalAttachedModifierSignals":r["originalAttachedModifierSignals"],"negativeDirectiveSignal":r["negativeDirectiveSignal"]})).collect::<Vec<_>>();
 groups.push(json!({"componentHypothesisId":format!("source-mechanism-group-{}",groups.len()),"actualOriginalRequirementClauses":originals,"candidateSharedEntityRoles":roles,"requiredAcquisition":["ground each original behavior in the source goal","derive an appropriate typed interface and actual behavior","construct or acquire the missing mechanism","independently establish its original intended outcomes"],"mechanismAlreadyImplemented":false,"componentBoundaryEstablished":false}));
 }
 let body=json!({"schema":"asterion.control.original-requirement-intelligence-graph/1","originalObjectiveSha256":sha(original),"entityRoleHypotheses":entity_roles,"originalRequirementNodes":requirements,"candidateRequirementRelations":relations,"missingOrAvailableMechanismAcquisitionGroups":groups,"sourceStructureRevision":contract["sourceStructureRevision"],"competingOriginalStructuralCoverage":contract["structuralAlternativeCoverage"],"actualIndependentBehaviorFulfillmentEstablished":false,"originalMeaningFullyEstablished":false,"resolvedByHardcodedProductDomain":false,"externalEffectsAuthorized":false});
 Ok(json!({"body":body,"digest":sha(&body.to_string())}))
}
