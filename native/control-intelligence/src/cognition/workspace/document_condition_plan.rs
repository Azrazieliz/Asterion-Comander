//! Exact source-local conditional decision structure, separate from ordinary
//! world predicates. Match an explicitly hypothetical question circumstance to
//! the original guarded source clause, never assert the circumstance or its
//! consequence. Unknown referents and scope alternatives remain unresolved.
use super::*;
#[path="document_guard_semantics.rs"]mod guard_semantics;
fn node_id(v:&Value)->Option<u64>{v["clauseTokenId"].as_u64()}
fn is_conditional(v:&Value)->bool{matches!(v.as_str(),Some("conditional-trigger"|"exception-condition"|"necessary-condition"))}
fn clause(raw:&str,tokens:&[Value],v:&Value,excluded:&BTreeSet<u64>)->Option<Value>{
 let mut r=local_text(raw,tokens,v,excluded)?;let ids=v["ownedSourceTokenIds"].as_array()?.iter().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
 let mut lex=vec![];let mut ambiguous_reference=false;for n in tokens.iter().filter(|n|id(n).is_some_and(|i|ids.contains(&i)&&!excluded.contains(&i))){let tag=n["predictedMorphology"].as_str().unwrap_or("");let pos=n["predictedPartOfSpeech"].as_str().unwrap_or("");if pos=="PUNCT"{continue;}if pos=="PRON"&&tag.contains("Person=3")||tag.contains("PronType=Dem")||tag.contains("Poss=Yes"){ambiguous_reference=true;}let surface=n["originalText"].as_str()?.to_lowercase();let role=n["predictedDependencyRole"].as_str()?.to_owned();let (a,b)=span(n)?;lex.push((a,json!({"surface":surface,"role":role,"originalSpan":[a,b],"originalMorphology":tag,"originalTokenId":n["tokenId"],"originalParentTokenId":n["predictedParent"],"originalPartOfSpeech":pos})));}
 lex.sort_by_key(|r|r.0);r["exactContentTokenRoleKey"]=json!(lex.iter().map(|(_,n)|json!([n["surface"],n["role"]])).collect::<Vec<_>>());r["originalContentTokenWitnesses"]=json!(lex.into_iter().map(|(_,v)|v).collect::<Vec<_>>());r["unresolvedDeicticReference"]=json!(ambiguous_reference);r["sourceClauseTokenId"]=v["clauseTokenId"].clone();r["explicitSubject"]=v["hasIndependentSubject"].clone();Some(r)
}
fn marker_for_edge(edge:&Value)->Option<&Value>{let rows=edge["originalOperatorMarkers"].as_array()?;let [mark]=rows.as_slice()else{return None;};Some(mark)}
fn conjunction(marker:&Value)->Option<&'static str>{if !marker["originalMarkerModifiers"].as_array()?.is_empty(){return None;}let raw=marker["originalMarker"]["originalText"].as_str()?.to_lowercase();match raw.as_str(){"and"|"et"|"und"=>Some("all"),"or"|"ou"|"oder"=>Some("any"),_=>None}}
fn marker_id(v:&Value)->Option<u64>{id(&v["originalMarker"])}
// A guard clause is a leaf; exact source coordination edges extend the
// branch. Mixed operators sharing the same unattached head are still
// unresolved, but independently nested coordination has its own scope.
fn guard_tree(raw:&str,tokens:&[Value],clauses:&[Value],edges:&[Value],root:u64,excluded:BTreeSet<u64>,covered:&mut BTreeSet<u64>,guards:&mut Vec<Value>,joins:&mut Vec<Value>)->Option<Value>{
 if !covered.insert(root){return None;}let source=clauses.iter().find(|r|node_id(r)==Some(root))?;
 if source["hasIndependentSubject"]!=true{return None;}
 let leaf=guards.len();guards.push(clause(raw,tokens,source,&excluded)?);let mut operands=vec![json!({"guardClauseIndex":leaf})];let mut op=None;
 for edge in edges.iter().filter(|e|e["parentClauseTokenId"].as_u64()==Some(root)){
  if edge["actualPredictedAttachment"]!="conj"{return None;}
  let marker=marker_for_edge(edge)?;let kind=conjunction(marker)?;
  if op.is_some_and(|v|v!=kind){return None;}op=Some(kind);joins.push(marker.clone());
  operands.push(guard_tree(raw,tokens,clauses,edges,edge["childClauseTokenId"].as_u64()?,BTreeSet::from([marker_id(marker)?]),covered,guards,joins)?);
 }
 if operands.len()==1{operands.pop()}else{Some(json!({"operator":op?,"operands":operands}))}
}
fn expression_satisfied(node:&Value,matched:&BTreeSet<usize>)->bool{
 if let Some(i)=node["guardClauseIndex"].as_u64(){return matched.contains(&(i as usize));}
 let Some(children)=node["operands"].as_array().filter(|v|!v.is_empty())else{return false;};
 match node["operator"].as_str(){Some("all")=>children.iter().all(|c|expression_satisfied(c,matched)),Some("any")=>children.iter().any(|c|expression_satisfied(c,matched)),_=>false}
}
fn expression(plan:&Value)->Value{
 if plan["originalGuardExpression"].is_object(){return plan["originalGuardExpression"].clone();}
 let count=plan["originalGuardClauses"].as_array().map_or(0,Vec::len);json!({"operator":plan["guardCombination"],"operands":(0..count).map(|i|json!({"guardClauseIndex":i})).collect::<Vec<_>>()})
}
/// An exact grammar tree rooted in a single guarded clause. Every supported
/// guard branch must remain within that original subtree; sibling consequence
/// clauses cannot inherit the guard or modal force just because nearby.
pub(super) fn project(raw:&str,scope:&Value)->Option<Value>{
 let tokens=scope["originalSourceTokens"].as_array()?;let clauses=scope["clauses"].as_array()?;let edges=scope["scopeEdges"].as_array()?;if clauses.len()<2{return None;}
 let ids=clauses.iter().filter_map(node_id).collect::<BTreeSet<_>>();if ids.len()!=clauses.len(){return None;}let root=ids.iter().copied().filter(|i|!edges.iter().any(|e|e["childClauseTokenId"].as_u64()==Some(*i))).collect::<Vec<_>>();let [root]=root.as_slice()else{return None;};let parent=clauses.iter().find(|r|node_id(r)==Some(*root))?;
 let mut direct=vec![];for edge in edges.iter().filter(|e|e["parentClauseTokenId"].as_u64()==Some(*root)){
  let Some(mark)=marker_for_edge(edge)else{continue;};let candidates=mark["candidateOperatorMeanings"].as_array()?;if !candidates.iter().any(is_conditional){continue;}
  // Mixed temporal/conditional candidates and modified operators cannot be
  // treated as a sufficient condition. Preserve them in the guard record.
  direct.push((edge,mark));
 }
 let [(guard_edge,mark)]=direct.as_slice()else{return None;};let guard=guard_edge["childClauseTokenId"].as_u64()?;let mut covered=BTreeSet::from([*root]);let mut guards=vec![];let mut joins=vec![];
 let guard_expression=guard_tree(raw,tokens,clauses,edges,guard,BTreeSet::from([marker_id(mark)?]),&mut covered,&mut guards,&mut joins)?;
 let combination=guard_expression["operator"].as_str().unwrap_or("all");
 let consequence=clause(raw,tokens,parent,&BTreeSet::new())?;let mut remaining=vec![];for id in ids.difference(&covered){let v=clauses.iter().find(|r|node_id(r)==Some(*id))?;remaining.push(json!({"originalClauseTokenId":id,"originalPredicate":v["predicate"],"originalAttachmentEdges":edges.iter().filter(|e|e["childClauseTokenId"].as_u64()==Some(*id)).collect::<Vec<_>>(),"guardScopeNotInferred":true}));}
 // A direct explicit condition can govern the original main clause even when
 // another subordinate modifier is present, but not without covering it.
 let full=remaining.is_empty()&&scope["unassignedOriginalTokens"].as_array()?.iter().all(|n|n["predictedPartOfSpeech"]=="PUNCT");
 Some(json!({"schema":"asterion.control.source-local-conditional-plan/1","actualGuardOperator":mark,"possibleGuardMeanings":mark["candidateOperatorMeanings"],"guardCombination":combination,"originalGuardExpression":guard_expression,"originalGuardClauses":guards,"originalGuardCoordinationMarkers":joins,"originalGuardedConsequence":consequence,"unresolvedExtraClauses":remaining,"completeOriginalClauseScope":full,"originalSourceLanguage":scope["sourceLanguage"],"logicalTruthNotEstablished":true,"externalEffectsAuthorized":false}))
}
pub(super) fn signature(plan:&Value)->Value{if plan.is_null(){return Value::Null;}json!([plan["possibleGuardMeanings"],plan["guardCombination"],expression(plan),plan["originalGuardClauses"].as_array().into_iter().flatten().map(|g|json!([g["exactContentSpan"],g["exactContentTokenRoleKey"]])).collect::<Vec<_>>(),plan["originalGuardedConsequence"]["exactContentSpan"],plan["originalGuardedConsequence"]["exactContentTokenRoleKey"],plan["completeOriginalClauseScope"]])}
fn usable(plan:&Value)->bool{plan["completeOriginalClauseScope"]==true&&plan["possibleGuardMeanings"]==json!(["conditional-trigger"])&&plan["actualGuardOperator"]["originalMarkerModifiers"].as_array().is_some_and(Vec::is_empty)&&plan["originalGuardClauses"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|g|g["unresolvedDeicticReference"]==false))}
fn actual_question_plans(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(4096);
 if s.text.len()as u64>memory/128||!matches!(s.language.as_str(),"en"|"auto"|"fr"|"de"|"ja"){return Ok(vec![]);}
 let model=if matches!(s.language.as_str(),"en"|"auto"){control_language_structure::embedded::model(memory)?}else{let Some(pack)=control_language_structure::multilingual_pack::get(&s.language,memory)?else{return Ok(vec![]);}; &pack.model};
 // An original compound request may explain, compare and posit a condition
 // in distinct sentences. The learned sentence boundary only proposes local
 // byte spans; each actual native guard still requires structural agreement.
 let mut spans=Vec::new();
 if let Ok(boundary)=control_language_structure::embedded_boundary::model(memory/4){
  for r in control_language_structure::boundary::segments(boundary,&s.text,c)?{if r["kind"]!="sentence-hypothesis"{continue;}let Some((a,b))=r["byteSpan"][0].as_u64().zip(r["byteSpan"][1].as_u64())else{continue;};if s.text.get(a as usize..b as usize).is_some_and(|v|r["originalText"]==v){spans.push((a as usize,b as usize));}}
 }
 if spans.is_empty(){spans.push((0,s.text.len()));}let mut plans=vec![];let mut spent=0u64;let mut excluded=0u64;
 for (a,b) in spans.iter().copied(){stop(c)?;let raw=&s.text[a..b];let cost=1u64.saturating_add(raw.split_whitespace().count()as u64);
  if spent.saturating_add(cost.saturating_mul(16))>work{excluded+=1;continue;}spent+=cost.saturating_mul(16);
  let graph=match control_language_structure::analyze(model,raw,memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{excluded+=1;continue;}};
  let scope=control_language_structure::conceptual_roles::structural_scope(model,&graph,raw,0)?;
  let Some(mut plan)=project(raw,&scope).filter(usable)else{continue;};let expected=signature(&plan);
  // Admit additional independent syntax alternatives to the extent allowed
  // by the original work budget. Unresolved alternatives stay explicit;
  // no unrelated sentence is folded into one hypothetical world.
  let possible=(work.saturating_sub(spent)/(cost.max(1)*128)).max(1);let width=(2+possible.isqrt()).max(4)as usize;let count=width.saturating_add(2);let lattice_cost=cost.saturating_mul(width as u64).saturating_mul(width as u64).saturating_mul(8);if spent.saturating_add(lattice_cost)>work{excluded+=1;continue;}spent=spent.saturating_add(lattice_cost);
  let lattice=match control_language_structure::joint_structure::analyze_hypotheses(model,raw,width,count,memory/4,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{excluded+=1;continue;}};
  let mut verified=0;let mut unresolved=0;let mut conflict=false;
  for r in lattice["hypotheses"].as_array().into_iter().flatten(){stop(c)?;let scope=control_language_structure::conceptual_roles::structural_scope(model,&r["graph"],raw,0)?;if let Some(other)=project(raw,&scope).filter(usable){if signature(&other)!=expected{conflict=true;break;}verified+=1;}else{unresolved+=1;}}
  if conflict||verified==0{excluded+=1;continue;}
  plan["actualQuestionScopeAgreementCount"]=json!(verified);plan["unresolvedQuestionScopeAlternatives"]=json!(unresolved);
  plan["actualOriginalRequestByteSpan"]=json!([a,b]);plan["actualExactOriginalRequestSegmentSha256"]=json!(asterion_store::persistence::hash(raw.as_bytes()));plan["actualWholeRequestSemanticFulfillmentEstablished"]=json!(false);plans.push(plan);
 }
 for plan in &mut plans{plan["actualOriginalRequestSegmentCount"]=json!(spans.len());plan["actualUnresolvedOrUnexaminedSegmentCount"]=json!(excluded);}
 Ok(plans)
}
pub(super) fn actual_question_plan(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{let mut plans=actual_question_plans(s,grant,c)?;Ok(if plans.len()==1{plans.pop()}else{None})}
#[derive(Clone)]struct Premise{clause:Value,language:String,proof_id:String,depth:usize}
// Enumerate distinct source-defined hypothetical alternative worlds; an OR
// is not converted into simultaneous true premises. The budget limits
// enumeration work, not the grammar or the size of supported conjunctions.
fn alternative_worlds(node:&Value,remaining:&mut usize)->Option<Vec<BTreeSet<usize>>>{
 if *remaining==0{return None;}*remaining-=1;
 if let Some(i)=node["guardClauseIndex"].as_u64(){return Some(vec![BTreeSet::from([i as usize])]);}
 let children=node["operands"].as_array().filter(|v|!v.is_empty())?;
 match node["operator"].as_str(){
  Some("any")=>{let mut all=BTreeSet::new();for c in children{all.extend(alternative_worlds(c,remaining)?);}Some(all.into_iter().collect())},
  Some("all")=>{let mut all=vec![BTreeSet::new()];for c in children{let next=alternative_worlds(c,remaining)?;let mut combined=BTreeSet::new();for a in &all{for b in &next{if *remaining==0{return None;}*remaining-=1;combined.insert(a.union(b).copied().collect::<BTreeSet<_>>());}}all=combined.into_iter().collect();}Some(all)},
  _=>None
 }
}
/// A source-described consequent becomes another hypothetical premise only
/// after all of its admitted rule prerequisites are supported. Each link
/// retains its exact original clause and proof; no world fact or effect is
/// asserted. Independent rules compete rather than collapsing identities.
pub(super) fn assessment(s:&Interaction,composition:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let empty=||json!({"schema":"asterion.control.source-local-circumstance-assessment/1","actualSourceConditionalMatches":[],"questionCircumstanceEstablishedAsFact":false,"externalEffectsAuthorized":false});
 let source_rows=match crate::cognition::workspace::meaning_context::canonical_document_scope_rows(s,composition){Ok(Some(rows))=>rows,Ok(None)=>composition["actualAttributedOperatorScopes"].as_array().cloned().unwrap_or_default(),Err(e)if e.starts_with("E_RESOURCE")=>composition["actualAttributedOperatorScopes"].as_array().cloned().unwrap_or_default(),Err(e)=>return Err(e)};if !source_rows.iter().any(|r|usable(&r["exactSourceOperatorScope"]["actualSourceConditionalPlan"])){return Ok(empty());}
 let mut questions=actual_question_plans(s,grant,c)?;if questions.is_empty(){return Ok(empty());}if questions.len()==1{return assessment_question(s,&source_rows,&questions.pop().unwrap(),grant,c);}
 // Distinct original conditional clauses are separate inquiries, not
 // one giant conjunction assembled from separate hypothetical premises.
 let mut child=grant.clone();child["work"]=json!(grant["work"].as_u64().unwrap_or(4096)/questions.len()as u64);let mut scenarios=vec![];let mut results=vec![];let mut incomplete=false;
 for (i,q) in questions.iter().enumerate(){stop(c)?;let r=assessment_question(s,&source_rows,q,&child,c)?;
  incomplete|=r["actualSourceHypotheticalSearchIncomplete"]==true||r["actualSeparateQuestionWorldEnumerationIncomplete"]==true;
  for claim in r["actualSourceConditionalMatches"].as_array().into_iter().flatten(){let mut claim=claim.clone();claim["actualIndependentOriginalQuestionScenarioIndex"]=json!(i);claim["actualOriginalQuestionScenarioSpan"]=q["actualOriginalRequestByteSpan"].clone();results.push(claim);}
  scenarios.push(r);
 }
 Ok(json!({"schema":"asterion.control.source-local-circumstance-assessment/1","actualQuestionConditionalPlans":questions,"actualDistinctOriginalQuestionScenarioAssessments":scenarios,"actualSourceConditionalMatches":results,"actualSourceHypotheticalSearchIncomplete":incomplete,"sourceCoverageComplete":false,"questionCircumstanceEstablishedAsFact":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))
}
fn assessment_question(s:&Interaction,source_rows:&[Value],question:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let empty=||json!({"schema":"asterion.control.source-local-circumstance-assessment/1","actualSourceConditionalMatches":[],"questionCircumstanceEstablishedAsFact":false,"externalEffectsAuthorized":false});
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let granted_work=grant["work"].as_u64().unwrap_or(4096);
 let mut enumeration_budget=(memory/(16<<10)).min(granted_work/4) as usize;
 let Some(worlds)=alternative_worlds(&expression(question),&mut enumeration_budget)else{let mut r=empty();r["actualQuestionConditionalPlan"]=question.clone();r["actualSeparateQuestionWorldEnumerationIncomplete"]=json!(true);return Ok(r);};
 if worlds.is_empty(){return Ok(empty());}if worlds.len()==1{return assessment_world(s,source_rows,question,&worlds[0],grant,c);}
 let mut analyses=Vec::new();let mut grouped=BTreeMap::<String,(BTreeSet<usize>,BTreeSet<usize>,Value)>::new();let mut all_complete=true;
 let mut child=grant.clone();child["work"]=json!(granted_work/worlds.len()as u64);
 for(i,world)in worlds.iter().enumerate(){stop(c)?;let assessed=assessment_world(s,source_rows,question,world,&child,c)?;
  if assessed["actualSourceHypotheticalSearchIncomplete"]==true{all_complete=false;}
  for r in assessed["actualSourceConditionalMatches"].as_array().into_iter().flatten(){let key=json!([r["originalSourceReceipt"],r["originalSourceConsequence"]["exactContentTokenRoleKey"],r["actualSourceConsequenceLanguage"]]).to_string();let entry=grouped.entry(key).or_insert_with(||(BTreeSet::new(),BTreeSet::new(),r.clone()));entry.0.insert(i);
   if r["sourceConditionSatisfiedUnderSourceQualifiedSemanticHypotheticalReading"]==true&&r["actualHypotheticalConsequenceConflictedOrDependsOnConflict"]!=true{entry.1.insert(i);}
  }
  analyses.push(json!({"actualQuestionHypotheticalWorldIndex":i,"actualOriginalGuardClauseIndexes":world,"actualWorldAssessment":assessed}));
 }
 let mut rows=Vec::new();for(_, (relevant,supported,mut r))in grouped{let all=supported.len()==worlds.len()&&all_complete;
  r["actualRelevantSeparateHypotheticalWorldIndexes"]=json!(relevant);r["actualSupportedSeparateHypotheticalWorldIndexes"]=json!(supported);
  r["sourceConditionSatisfiedUnderExactHypotheticalReading"]=json!(false);r["sourceConditionSatisfiedUnderSourceQualifiedSemanticHypotheticalReading"]=json!(all);
  r["actualConsequenceConditionalOnSeparateQuestionAlternative"]=json!(!supported.is_empty()&&!all);
  r["actualQuestionWorldInferenceNotUniversal"]=json!(!all);rows.push(r);
 }
 Ok(json!({"schema":"asterion.control.source-local-circumstance-assessment/1","actualQuestionConditionalPlan":question,"actualSourceConditionalMatches":rows,"actualSeparateQuestionHypotheticalWorldAssessments":analyses,"actualSeparateQuestionWorldEnumerationIncomplete":false,"actualSourceHypotheticalSearchIncomplete":!all_complete,"sourceCoverageComplete":false,"questionCircumstanceEstablishedAsFact":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))
}
fn assessment_world(s:&Interaction,source_rows:&[Value],question:&Value,selected_guards:&BTreeSet<usize>,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let qlanguage=question["originalSourceLanguage"].as_str().unwrap_or("en");let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut work=grant["work"].as_u64().unwrap_or(4096);let mut aligner=guard_semantics::Aligner::new(memory/2,work);let node_budget=(memory/(64<<10)).min(work) as usize;let mut bounded=false;
 let mut proof_nodes=BTreeMap::new();let mut premises=question["originalGuardClauses"].as_array().into_iter().flatten().enumerate().filter(|(i,_)|selected_guards.contains(i)).map(|(_,g)|{let proof=json!({"kind":"actual-original-question-hypothetical-premise","originalClause":g,"worldOccurrenceAsserted":false});let id=asterion_store::persistence::hash(proof.to_string().as_bytes());proof_nodes.insert(id.clone(),proof);Premise{clause:g.clone(),language:qlanguage.into(),proof_id:id,depth:0}}).collect::<Vec<_>>();
 let mut completed=BTreeMap::<String,Value>::new();let mut partial=BTreeMap::<String,Value>::new();let mut seen=BTreeSet::new();let mut projection_keys=BTreeSet::new();let mut blocked_proofs=BTreeSet::<String>::new();let mut contrary_pairs=BTreeSet::<(String,String)>::new();
 loop{let mut discovered=Vec::new();let limit=premises.len();
 'source_rules:for row in source_rows{stop(c)?;if work==0||proof_nodes.len()>=node_budget{bounded=true;break;}work-=1;let meaning=&row["exactSourceOperatorScope"];let plan=&meaning["actualSourceConditionalPlan"];if meaning["alternativeScopeAgreement"]!=true||!usable(plan){continue;}let language=plan["originalSourceLanguage"].as_str().unwrap_or("en");let key=asterion_store::persistence::hash(json!([row["originalSourceReceipt"],plan]).to_string().as_bytes());if completed.contains_key(&key){continue;}let guards=plan["originalGuardClauses"].as_array().unwrap();let mut matched=Vec::new();let mut remaining=Vec::new();let mut used=BTreeSet::new();let mut bindings=Vec::new();let mut depth=0;let mut matched_indexes=BTreeSet::new();
  for (gi,g) in guards.iter().enumerate(){let mut candidates=Vec::new();for (i,q) in premises[..limit].iter().enumerate(){if used.contains(&i){continue;}if work==0{bounded=true;break 'source_rules;}work-=1;if let Some(p)=aligner.compare(g,language,&q.clause,&q.language,c)?{candidates.push((i,p));}}
   // More than one different complete proof remains unresolved, rather
   // than picking a source identity or reusing one premise in two slots.
   if candidates.len()==1{let (i,p)=candidates.remove(0);used.insert(i);matched_indexes.insert(gi);matched.push(g);depth=depth.max(premises[i].depth);bindings.push(json!({"actualOriginalSourceGuard":g,"actualOriginalQuestionGuard":premises[i].clause,"actualGuardAlignment":p,"actualHypotheticalPremiseProofReference":premises[i].proof_id,"premiseDerivationDepth":premises[i].depth}));}else{remaining.push(g);}
  }
  if matched.is_empty(){continue;}let consequence=&plan["originalGuardedConsequence"];let Some(result)=consequence["exactOriginalContent"].as_str()else{continue;};if consequence["unresolvedDeicticReference"]==true{continue;}
  let sufficient=expression_satisfied(&expression(plan),&matched_indexes);let exact=bindings.iter().all(|m|m["actualGuardAlignment"]["exactOriginalTokensOnly"]==true);let mut proof=json!({"originalSourceReceipt":row["originalSourceReceipt"],"actualCanonicalMeaningExpression":row["actualCanonicalMeaningExpression"],"actualCanonicalSourcePinIdentity":row["actualCanonicalSourcePinIdentity"],"actualGuardCombination":plan["guardCombination"],"matchedOriginalSourceGuards":matched,"unmatchedOriginalSourceGuards":remaining,"actualSourceGuardSemanticAlignments":bindings,"originalSourceConsequence":consequence,"actualSourceConsequenceLanguage":language,"sourceConditionSatisfiedUnderExactHypotheticalReading":sufficient&&exact&&depth==0,"sourceConditionSatisfiedUnderSourceQualifiedSemanticHypotheticalReading":sufficient,"sourceHypotheticalDerivationDepth":depth+1,"actualIntermediateSourcePremisesUsed":depth>0,"unresolvedAlternateSourceScopeCount":meaning["unresolvedAlternativeScopeCount"],"sourceEntityOrWorldIdentityNotAsserted":true,"actualConsequenceOccurrenceEstablished":false});
  if sufficient{let proof_id=asterion_store::persistence::hash(proof.to_string().as_bytes());proof["actualSourceHypotheticalProofId"]=json!(proof_id);proof_nodes.insert(proof_id.clone(),json!({"kind":"source-conditional-consequence","actualSourceReceipt":row["originalSourceReceipt"],"actualParentProofReferences":proof["actualSourceGuardSemanticAlignments"].as_array().into_iter().flatten().filter_map(|r|r["actualHypotheticalPremiseProofReference"].as_str()).collect::<Vec<_>>(),"originalConsequence":consequence,"worldOccurrenceAsserted":false}));partial.remove(&key);completed.insert(key,proof.clone());let projection=json!([language,result,consequence["exactContentTokenRoleKey"]]).to_string();if premises.len()+discovered.len()<node_budget&&guard_semantics::propagatable(consequence)&&projection_keys.insert(projection){discovered.push(Premise{clause:consequence.clone(),language:language.into(),proof_id,depth:depth+1});}}
  else{partial.insert(key,proof);}
 }
 // Contradictory original source conclusions cannot silently become further
 // hypothetical premises. Reconcile all exact current opposite candidates
 // and propagate their unresolved status through the actual proof DAG.
 let rows=completed.values().collect::<Vec<_>>();for (i,a) in rows.iter().enumerate(){for b in rows.iter().skip(i+1){if a["actualSourceConsequenceLanguage"]!=b["actualSourceConsequenceLanguage"]||!guard_semantics::opposite_exact(&a["originalSourceConsequence"],&b["originalSourceConsequence"]){continue;}let (Some(x),Some(y))=(a["actualSourceHypotheticalProofId"].as_str(),b["actualSourceHypotheticalProofId"].as_str())else{continue;};let pair=if x<y{(x.to_owned(),y.to_owned())}else{(y.to_owned(),x.to_owned())};contrary_pairs.insert(pair);blocked_proofs.insert(x.into());blocked_proofs.insert(y.into());}}
 loop{let rejected=proof_nodes.iter().filter(|(id,node)|!blocked_proofs.contains(*id)&&node["actualParentProofReferences"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|p|blocked_proofs.contains(p))).map(|(id,_)|id.clone()).collect::<Vec<_>>();if rejected.is_empty(){break;}blocked_proofs.extend(rejected);}
 premises.retain(|p|!blocked_proofs.contains(&p.proof_id));discovered.retain(|p|!blocked_proofs.contains(&p.proof_id));if discovered.is_empty()||bounded{break;}premises.extend(discovered);
 }
 let mut out=completed.into_values().collect::<Vec<_>>();for r in &mut out{if r["actualSourceHypotheticalProofId"].as_str().is_some_and(|id|blocked_proofs.contains(id)){r["actualHypotheticalConsequenceConflictedOrDependsOnConflict"]=json!(true);}}out.sort_by_key(|r|r["sourceHypotheticalDerivationDepth"].as_u64().unwrap_or(u64::MAX));out.extend(partial.into_values());out.retain(|row|seen.insert(json!([row["originalSourceReceipt"],row["originalSourceConsequence"]["exactOriginalContent"],row["sourceConditionSatisfiedUnderSourceQualifiedSemanticHypotheticalReading"]]).to_string()));
 Ok(json!({"schema":"asterion.control.source-local-circumstance-assessment/1","actualQuestionConditionalPlan":question,"actualSourceConditionalMatches":out,"actualCanonicalHypotheticalProofNodes":proof_nodes,"actualContrarySourceHypotheticalProofPairs":contrary_pairs,"actualHypotheticalProofsBlockedByConflicts":blocked_proofs,"actualHypotheticalIntermediatePremiseCount":premises.iter().filter(|p|p.depth>0).count(),"actualSourceHypotheticalSearchIncomplete":bounded,"actualSourceHypotheticalRemainingWork":work,"actualSourceHypotheticalProofNodeBudget":node_budget,"sourceCoverageComplete":false,"questionCircumstanceEstablishedAsFact":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))
}
pub(super) fn realize_assessment(assessment:&Value)->Vec<String>{
 let mut out=vec![];for row in assessment["actualSourceConditionalMatches"].as_array().into_iter().flatten(){let Some(raw_result)=row["originalSourceConsequence"]["exactOriginalContent"].as_str()else{continue;};let named_result=row["actualIndependentOriginalQuestionScenarioIndex"].as_u64().map(|i|format!("(hypothetical scenario {}) {raw_result}",i+1));let result=named_result.as_deref().unwrap_or(raw_result);if row["actualConsequenceConditionalOnSeparateQuestionAlternative"]==true{out.push(format!("In one or more of the separately considered alternatives, the source conditionally supports: {result}. This does not follow in every proposed circumstance."));}else if row["actualHypotheticalConsequenceConflictedOrDependsOnConflict"]==true{out.push(format!("The source inference concerning {result} is contested by contrary source evidence, so it remains unresolved."));}else if row["sourceConditionSatisfiedUnderSourceQualifiedSemanticHypotheticalReading"]==true||row["sourceConditionSatisfiedUnderExactHypotheticalReading"]==true{if row["actualIntermediateSourcePremisesUsed"]==true{out.push(format!("Combining the earlier source-described consequences with this source condition gives: {result}. This remains a hypothetical consequence."));}else{out.push(format!("Under the matched source-grounded conditional interpretation, the source specifies: {result}. This is not an observed outcome."));}}else{let missing=row["unmatchedOriginalSourceGuards"].as_array().into_iter().flatten().filter_map(|r|r["exactOriginalContent"].as_str()).collect::<Vec<_>>().join(" and ");out.push(format!("That matches part of the source condition. To apply this particular source rule, its remaining stated premise is {missing}. The stated consequence would be: {result}."));}}out
}
