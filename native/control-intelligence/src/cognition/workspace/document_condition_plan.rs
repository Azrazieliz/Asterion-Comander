//! Exact source-local conditional decision structure, separate from ordinary
//! world predicates. Match an explicitly hypothetical question circumstance to
//! the original guarded source clause, never assert the circumstance or its
//! consequence. Unknown referents and scope alternatives remain unresolved.
use super::*;
fn node_id(v:&Value)->Option<u64>{v["clauseTokenId"].as_u64()}
fn is_conditional(v:&Value)->bool{matches!(v.as_str(),Some("conditional-trigger"|"exception-condition"|"necessary-condition"))}
fn clause(raw:&str,tokens:&[Value],v:&Value,excluded:&BTreeSet<u64>)->Option<Value>{
 let mut r=local_text(raw,tokens,v,excluded)?;let ids=v["ownedSourceTokenIds"].as_array()?.iter().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
 let mut lex=vec![];let mut ambiguous_reference=false;for n in tokens.iter().filter(|n|id(n).is_some_and(|i|ids.contains(&i)&&!excluded.contains(&i))){let tag=n["predictedMorphology"].as_str().unwrap_or("");let pos=n["predictedPartOfSpeech"].as_str().unwrap_or("");if pos=="PUNCT"{continue;}if pos=="PRON"&&tag.contains("Person=3")||tag.contains("PronType=Dem")||tag.contains("Poss=Yes"){ambiguous_reference=true;}if pos=="DET"&&tag.contains("Definite=Def")&&!tag.contains("Poss=Yes")&&!tag.contains("PronType=Dem"){continue;}let surface=n["originalText"].as_str()?.to_lowercase();let role=n["predictedDependencyRole"].as_str()?.to_owned();let (a,b)=span(n)?;lex.push((a,json!({"surface":surface,"role":role,"originalSpan":[a,b],"originalMorphology":tag})));}
 lex.sort_by_key(|r|r.0);r["exactContentTokenRoleKey"]=json!(lex.iter().map(|(_,n)|json!([n["surface"],n["role"]])).collect::<Vec<_>>());r["originalContentTokenWitnesses"]=json!(lex.into_iter().map(|(_,v)|v).collect::<Vec<_>>());r["unresolvedDeicticReference"]=json!(ambiguous_reference);r["sourceClauseTokenId"]=v["clauseTokenId"].clone();r["explicitSubject"]=v["hasIndependentSubject"].clone();Some(r)
}
fn marker_for_edge(edge:&Value)->Option<&Value>{let rows=edge["originalOperatorMarkers"].as_array()?;let [mark]=rows.as_slice()else{return None;};Some(mark)}
fn conjunction(marker:&Value)->Option<&'static str>{if !marker["originalMarkerModifiers"].as_array()?.is_empty(){return None;}let raw=marker["originalMarker"]["originalText"].as_str()?.to_lowercase();match raw.as_str(){"and"|"et"|"und"=>Some("all"),"or"|"ou"|"oder"=>Some("any"),_=>None}}
fn marker_id(v:&Value)->Option<u64>{id(&v["originalMarker"])}
/// An exact grammar tree rooted in a single guarded clause. Every supported
/// guard branch must remain within that original subtree; sibling consequence
/// clauses cannot inherit the guard or modal force just because nearby.
pub(super) fn project(raw:&str,scope:&Value)->Option<Value>{
 let tokens=scope["originalSourceTokens"].as_array()?;let clauses=scope["clauses"].as_array()?;let edges=scope["scopeEdges"].as_array()?;if !(2..=8).contains(&clauses.len()){return None;}
 let ids=clauses.iter().filter_map(node_id).collect::<BTreeSet<_>>();if ids.len()!=clauses.len(){return None;}let root=ids.iter().copied().filter(|i|!edges.iter().any(|e|e["childClauseTokenId"].as_u64()==Some(*i))).collect::<Vec<_>>();let [root]=root.as_slice()else{return None;};let parent=clauses.iter().find(|r|node_id(r)==Some(*root))?;
 let mut direct=vec![];for edge in edges.iter().filter(|e|e["parentClauseTokenId"].as_u64()==Some(*root)){
  let Some(mark)=marker_for_edge(edge)else{continue;};let candidates=mark["candidateOperatorMeanings"].as_array()?;if !candidates.iter().any(is_conditional){continue;}
  // Mixed temporal/conditional candidates and modified operators cannot be
  // treated as a sufficient condition. Preserve them in the guard record.
  direct.push((edge,mark));
 }
 let [(guard_edge,mark)]=direct.as_slice()else{return None;};let guard=guard_edge["childClauseTokenId"].as_u64()?;let mut covered=BTreeSet::from([*root,guard]);let guard_node=clauses.iter().find(|r|node_id(r)==Some(guard))?;if guard_node["hasIndependentSubject"]!=true{return None;}
 let first=clause(raw,tokens,guard_node,&BTreeSet::from([marker_id(mark)?]))?;let mut guards=vec![first];let mut joins=vec![];let mut operation=None;
 // Only direct conjuncts of the guard clause share its conditional position.
 // Mixed or nested coordination is retained as unresolved rather than
 // incorrectly flattening grouping into an AND or OR.
 for edge in edges.iter().filter(|e|e["parentClauseTokenId"].as_u64()==Some(guard)){
  if edge["actualPredictedAttachment"]!="conj"{return None;}let m=marker_for_edge(edge)?;let join=conjunction(m)?;if operation.is_some_and(|x|x!=join){return None;}operation=Some(join);
  let child=edge["childClauseTokenId"].as_u64()?;let source=clauses.iter().find(|r|node_id(r)==Some(child))?;if source["hasIndependentSubject"]!=true{return None;}if !covered.insert(child){return None;}guards.push(clause(raw,tokens,source,&BTreeSet::from([marker_id(m)?]))?);joins.push(m.clone());
 }
 let consequence=clause(raw,tokens,parent,&BTreeSet::new())?;let mut remaining=vec![];for id in ids.difference(&covered){let v=clauses.iter().find(|r|node_id(r)==Some(*id))?;remaining.push(json!({"originalClauseTokenId":id,"originalPredicate":v["predicate"],"originalAttachmentEdges":edges.iter().filter(|e|e["childClauseTokenId"].as_u64()==Some(*id)).collect::<Vec<_>>(),"guardScopeNotInferred":true}));}
 // A direct explicit condition can govern the original main clause even when
 // another subordinate modifier is present, but not without covering it.
 let full=remaining.is_empty()&&scope["unassignedOriginalTokens"].as_array()?.iter().all(|n|n["predictedPartOfSpeech"]=="PUNCT");
 Some(json!({"schema":"asterion.control.source-local-conditional-plan/1","actualGuardOperator":mark,"possibleGuardMeanings":mark["candidateOperatorMeanings"],"guardCombination":operation.unwrap_or("all"),"originalGuardClauses":guards,"originalGuardCoordinationMarkers":joins,"originalGuardedConsequence":consequence,"unresolvedExtraClauses":remaining,"completeOriginalClauseScope":full,"originalSourceLanguage":scope["sourceLanguage"],"logicalTruthNotEstablished":true,"externalEffectsAuthorized":false}))
}
pub(super) fn signature(plan:&Value)->Value{if plan.is_null(){return Value::Null;}json!([plan["possibleGuardMeanings"],plan["guardCombination"],plan["originalGuardClauses"].as_array().into_iter().flatten().map(|g|json!([g["exactContentSpan"],g["exactContentTokenRoleKey"]])).collect::<Vec<_>>(),plan["originalGuardedConsequence"]["exactContentSpan"],plan["originalGuardedConsequence"]["exactContentTokenRoleKey"],plan["completeOriginalClauseScope"]])}
fn usable(plan:&Value)->bool{plan["completeOriginalClauseScope"]==true&&plan["possibleGuardMeanings"]==json!(["conditional-trigger"])&&plan["actualGuardOperator"]["originalMarkerModifiers"].as_array().is_some_and(Vec::is_empty)&&plan["originalGuardClauses"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|g|g["unresolvedDeicticReference"]==false))}
fn actual_question_plan(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if s.text.len()>1024||!s.text.trim_end().ends_with(['?','？'])||!matches!(s.language.as_str(),"en"|"auto"){return Ok(None);}let model=control_language_structure::embedded::model(memory)?;let graph=control_language_structure::analyze(model,&s.text,memory,c)?;let scope=control_language_structure::conceptual_roles::structural_scope(model,&graph,&s.text,0)?;let Some(mut plan)=project(&s.text,&scope).filter(usable)else{return Ok(None);};let expected=signature(&plan);let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,4,6,memory/4,c)?;let mut verified=0;let mut unresolved=0;
 for r in lattice["hypotheses"].as_array().into_iter().flatten(){stop(c)?;let scope=control_language_structure::conceptual_roles::structural_scope(model,&r["graph"],&s.text,0)?;if let Some(other)=project(&s.text,&scope).filter(usable){if signature(&other)!=expected{return Ok(None);}verified+=1;}else{unresolved+=1;}}
 if verified==0{return Ok(None);}plan["actualQuestionScopeAgreementCount"]=json!(verified);plan["unresolvedQuestionScopeAlternatives"]=json!(unresolved);Ok(Some(plan))}
/// Exact role-token equality is source-qualified conditional proposition
/// compatibility, not cross-document entity identity. Role labels for the
/// clause root differ across sentence embeddings; normalize only that root.
fn guard_key(v:&Value)->Value{let root=&v["originalPredicate"];let span=&root["originalSpan"];json!(v["originalContentTokenWitnesses"].as_array().into_iter().flatten().map(|r|json!([r["surface"],if r["originalSpan"]==*span{"predicate"}else{r["role"].as_str().unwrap_or("")}])).collect::<Vec<_>>())}
pub(super) fn assessment(s:&Interaction,composition:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let empty=||json!({"schema":"asterion.control.source-local-circumstance-assessment/1","actualSourceConditionalMatches":[],"questionCircumstanceEstablishedAsFact":false,"externalEffectsAuthorized":false});
 if !composition["actualAttributedOperatorScopes"].as_array().is_some_and(|v|v.iter().any(|r|usable(&r["exactSourceOperatorScope"]["actualSourceConditionalPlan"]))){return Ok(empty());}let Some(question)=actual_question_plan(s,grant,c)?else{return Ok(empty());};if question["guardCombination"]!="all"{return Ok(empty());}let known=question["originalGuardClauses"].as_array().into_iter().flatten().map(guard_key).map(|v|v.to_string()).collect::<BTreeSet<_>>();let mut out=vec![];let mut seen=BTreeSet::new();
 for row in composition["actualAttributedOperatorScopes"].as_array().into_iter().flatten(){stop(c)?;let meaning=&row["exactSourceOperatorScope"];let plan=&meaning["actualSourceConditionalPlan"];if meaning["alternativeScopeAgreement"]!=true||!usable(plan)||plan["originalSourceLanguage"]!="en"{continue;}let guards=plan["originalGuardClauses"].as_array().unwrap();let (matched,remaining):(Vec<_>,Vec<_>)=guards.iter().partition(|g|known.contains(&guard_key(g).to_string()));if matched.is_empty(){continue;}let Some(result)=plan["originalGuardedConsequence"]["exactOriginalContent"].as_str()else{continue;};if plan["originalGuardedConsequence"]["unresolvedDeicticReference"]==true{continue;}
  let sufficient=plan["guardCombination"]=="any"||remaining.is_empty();let key=json!([result,remaining.iter().map(|r|&r["exactOriginalContent"]).collect::<Vec<_>>(),sufficient]).to_string();if !seen.insert(key){continue;}
  out.push(json!({"originalSourceReceipt":row["originalSourceReceipt"],"actualGuardCombination":plan["guardCombination"],"matchedOriginalSourceGuards":matched,"unmatchedOriginalSourceGuards":remaining,"originalSourceConsequence":plan["originalGuardedConsequence"],"sourceConditionSatisfiedUnderExactHypotheticalReading":sufficient,"unresolvedAlternateSourceScopeCount":meaning["unresolvedAlternativeScopeCount"],"sourceEntityOrWorldIdentityNotAsserted":true,"actualConsequenceOccurrenceEstablished":false}));if out.len()>=8{break;}
 }
 Ok(json!({"schema":"asterion.control.source-local-circumstance-assessment/1","actualQuestionConditionalPlan":question,"actualSourceConditionalMatches":out,"questionCircumstanceEstablishedAsFact":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))
}
pub(super) fn realize_assessment(assessment:&Value)->Vec<String>{
 let mut out=vec![];for row in assessment["actualSourceConditionalMatches"].as_array().into_iter().flatten(){let Some(result)=row["originalSourceConsequence"]["exactOriginalContent"].as_str()else{continue;};if row["sourceConditionSatisfiedUnderExactHypotheticalReading"]==true{out.push(format!("On the matched conditional reading of the stated circumstance, the source specifies: {result}. This is not an observed outcome."));}else{let missing=row["unmatchedOriginalSourceGuards"].as_array().into_iter().flatten().filter_map(|r|r["exactOriginalContent"].as_str()).collect::<Vec<_>>().join(" and ");out.push(format!("That matches part of the source condition. To apply this particular source rule, its remaining stated premise is {missing}. The stated consequence would be: {result}."));}if out.len()>=3{break;}}out
}
