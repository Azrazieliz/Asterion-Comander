//! Compact authenticated projection of an independently completed native
//! proof discourse for larger conversational synthesis. The current proof
//! graph, original query bindings, actual generated surfaces and source
//! scope are revalidated, never inferred from previous answer prose.
use super::*;
fn exact_span(s:&Interaction,row:&Value)->bool{row["sourceSpan"][0].as_u64().zip(row["sourceSpan"][1].as_u64()).is_some_and(|(a,b)|s.text.get(a as usize..b as usize)==row["originalText"].as_str())}
fn exact_node(s:&Interaction,n:&ProofNode,time:Option<i64>)->bool{
 let Some(b)=s.knowledge.beliefs.get(n.slot).and_then(Option::as_ref)else{return false;};if b.id!=n.belief||b.atom!=n.atom||b.sources!=n.sources||b.epistemic.conditional()||!b.valid.contains(time){return false;}
 if let Some(rule)=&n.actual_rule{if b.parents!=n.parents||b.rule.as_deref()!=rule["ruleId"].as_str()||!s.knowledge.rules.iter().any(|r|Some(r.id.as_str())==rule["ruleId"].as_str()&&!r.epistemic.conditional()&&json!(r.sources)==rule["ruleSourceRoots"]){return false;}}
 true
}
fn scope_atoms(queries:&[Atom],g:&AnswerGroup)->Result<Option<Vec<Atom>>,String>{
 let subset=if let Some(i)=g.scope["originalQueryIndex"].as_u64(){let Some(q)=queries.get(i as usize)else{return Ok(None);};vec![q.clone()]}
 else if let Some(indices)=g.scope["actualOriginalQueryIndices"].as_array(){let mut subset=vec![];for i in indices{let Some(q)=i.as_u64().and_then(|i|queries.get(i as usize))else{return Ok(None);};subset.push(q.clone());}subset}
 else{queries.to_vec()};
 let expected=subset.iter().map(|q|semantic::substitute_atom(q,&g.bindings)).collect::<Result<Vec<_>,_>>()?;
 if g.claims.iter().any(|r|r.atom.validate(true).is_err()||!expected.iter().any(|q|r.atom==*q||r.atom==q.opposite()))||g.unresolved.iter().any(|q|!expected.contains(q)&&!subset.contains(q)){return Ok(None);}
 let state=g.scope["status"].as_str().unwrap_or("supported");let complete=g.scope.is_null()||g.scope["kind"]=="complete-joint-binding";
 if complete&&state=="supported"&&(expected.iter().any(|q|!g.claims.iter().any(|r|r.atom==*q))||!g.unresolved.is_empty()){return Ok(None);}
 Ok(Some(expected))
}
pub(super) fn project(s:&Interaction,row:&Value,ordinal:usize,grant:&Value,c:&AtomicBool,budget:&mut u64)->Result<Option<Value>,String>{
 if row["answered"]!=true||!exact_span(s,row)||row["answerKnowledgeRevision"]!=s.knowledge.revision||!matches!(row["meaning"]["act"].as_str(),Some("query"|"alternative-query")){return Ok(None);}
 let proof=&row["answerReceipt"]["actualResumableProofDiscourseProgram"];if proof["actualAllOriginalAnswerGroupsPreserved"]!=true||proof["actualNoJointBindingInventedFromPartialScopes"]!=true{return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if crate::cognition::workspace::serialized_extent(proof)?.saturating_mul(8)>memory/4{return Ok(None);}
 let p=match decode::<Program>(&proof["program"],"completed native conversational proof discourse"){Ok(p)=>p,Err(_)=>return Ok(None)};if p.schema!=SCHEMA||p.stage!="complete"||p.source!=s.source||row["answerLanguage"].as_str()!=Some(p.language.as_str())||p.query_outcome["actualCountRequested"]==true||p.query_outcome["actualContextualContinuation"]==true{return Ok(None);}
 let time:Option<i64>=decode(&row["answerTime"],"exact independent proof answer time")?;let queries=atoms(&row["meaning"])?;if queries.is_empty()||!s.knowledge.query_complete(&queries){return Ok(None);}
 if p.query_outcome["actualOriginalQueryAtoms"].is_array()&&p.query_outcome["actualOriginalQueryAtoms"]!=json!(queries){return Ok(None);}
 let mut nodes=BTreeMap::<usize,&ProofNode>::new();for (&slot,node) in &p.nodes{if c.load(Ordering::Acquire)||*budget==0{return Ok(None);}*budget-=1;if slot!=node.slot||!exact_node(s,node,time){return Ok(None);}nodes.insert(slot,node);}
 let mut direct=vec![];let mut roots=BTreeMap::<String,Value>::new();let mut represented=BTreeSet::<String>::new();
 for g in &p.groups{if c.load(Ordering::Acquire)||*budget==0{return Ok(None);}*budget-=1;let Some(expected)=scope_atoms(&queries,g)?else{return Ok(None);};
  let mut root_ids=vec![];let mut group_root_atoms=vec![];for claim in &g.claims{let Some(node)=nodes.get(&claim.selected)else{return Ok(None);};if claim.atom!=node.atom||!claim.alternative_proof_ids.contains(&node.belief){return Ok(None);}let surface=p.surfaces.get(&node.atom.key()).cloned().unwrap_or_default();
   let source=json!({"actualBelief":node.belief,"actualAtom":node.atom,"actualSources":node.sources,"actualNativeSurface":surface,"actualProofTime":time,"actualOriginalAnswerGroup":g.identity,"actualScopedContraryWitnesses":node.contrary});root_ids.push(node.belief.clone());group_root_atoms.push(node.atom.clone());roots.entry(node.belief.clone()).or_insert(source);
  }
  let mut fragments=vec![];let mut covered=BTreeSet::new();let mut unresolved=false;for paragraph in p.paragraphs.iter().filter(|r|r.group==g.identity&&matches!(r.segment.as_str(),"direct-answer"|"unresolved-scope")){if paragraph.segment=="direct-answer"{if paragraph.slots.iter().any(|i|!g.claims.iter().any(|r|r.selected==*i)){return Ok(None);}covered.extend(paragraph.slots.iter().copied());}else{unresolved=true;}if !paragraph.text.trim().is_empty(){fragments.push(paragraph.text.clone());}}
  if g.claims.iter().any(|r|!covered.contains(&r.selected))||!g.unresolved.is_empty()&&!unresolved||fragments.is_empty(){return Ok(None);}
  represented.insert(g.identity.clone());let state=g.scope["status"].as_str().unwrap_or("supported");let label=if g.scope.is_null(){""}else if g.scope["kind"]=="complete-joint-binding"{"joint"}else if state=="source-conditional-unqualified"{"conditional"}else{state};let lead=scope_intro(&p.language,label);let text=fragments.join(" ");let text=if lead.is_empty(){text}else{format!("{lead} {text}")};
  direct.push(json!({"actualOriginalAnswerGroup":g.identity,"actualOriginalQueryScope":expected,"actualOriginalQueryBindings":g.bindings,"actualOriginalAnswerScope":g.scope,"actualStatus":state,"actualOriginalSemanticRootBeliefs":root_ids,"actualGroundAnswerAtoms":group_root_atoms,"actualUnresolvedMeaningAtoms":g.unresolved,"actualNativeText":text,"actualAllOriginalGroupClaimsRepresented":true}));
 }
 if represented.len()!=p.groups.len()||direct.is_empty(){return Ok(None);}
 let mut steps=Vec::new();for paragraph in p.paragraphs.iter().filter(|r|r.segment=="logical-proof-step"){if *budget==0{return Ok(None);}*budget-=1;let Some(slot)=paragraph.slots.first()else{return Ok(None);};let Some(node)=nodes.get(slot)else{return Ok(None);};let Some(rule)=&node.actual_rule else{return Ok(None);};if paragraph.actual_surface_program["actualRuleReplay"]!=*rule||paragraph.slots.iter().skip(1).copied().collect::<Vec<_>>()!=node.parents{return Ok(None);}
  let Some(groups)=p.dependent_groups.get(slot)else{return Ok(None);};if !groups.is_subset(&represented){return Ok(None);}let mut parent_rows=vec![];for parent in &node.parents{let Some(parent)=nodes.get(parent)else{return Ok(None);};parent_rows.push(json!({"actualBelief":parent.belief,"actualAtom":parent.atom,"actualSources":parent.sources,"actualNativeSurface":p.surfaces.get(&parent.atom.key()),"actualScopedContraryWitnesses":parent.contrary}));}
  steps.push(json!({"actualBelief":node.belief,"actualConclusionAtom":node.atom,"actualNativeConclusionSurface":p.surfaces.get(&node.atom.key()),"actualOriginalRuleReplay":rule,"actualParentProofs":parent_rows,"actualDependentOriginalAnswerGroups":groups,"actualNativeText":paragraph.text,"actualContraryWitnesses":paragraph.actual_surface_program["actualContraryWitnesses"],"actualProofStepComplete":true}));
 }
 // Preserve the actual answer-level uncertainty, alternatives and evidence
 // attribution rather than silently presenting independent scopes as joined.
 let state=p.query_outcome["actualOriginalAnswerStatus"].as_str().unwrap_or("supported");let heading=if p.query_outcome["actualAlternativeRequested"]==true{scope_intro(&p.language,"alternatives")}else if state=="unknown"{scope_intro(&p.language,"partial")}else if state=="inconsistent"{scope_intro(&p.language,"conflict")}else if state=="refuted"{scope_intro(&p.language,"contrary")}else{""};
 let reported=p.nodes.values().any(|n|n.sources.iter().any(|r|!registered_utterance(r)));let original_report=if reported{intro(&p.language,"reported")}else{""};
 let explanation_note=if p.explanation&&steps.is_empty()&&!p.nodes.is_empty(){intro(&p.language,"direct")}else{""};
 Ok(Some(json!({"actualOriginalClauseOrdinal":ordinal,"actualOriginalClauseSpan":row["sourceSpan"],"actualOriginalClauseTextSha256":asterion_store::persistence::hash(row["originalText"].as_str().unwrap_or("").as_bytes()),"actualProofLanguage":p.language,"actualProofTime":time,"actualProofKnowledgeRevision":s.knowledge.revision,"actualOriginalAnswerStatus":state,"actualOriginalAnswerScopeHeading":heading,"actualOriginalReportedAttribution":original_report,"actualDirectProofGroups":direct,"actualProofRootClaims":roots,"actualLogicalProofSteps":steps,"actualExplanationRequested":p.explanation,"actualDirectObservationExplanation":explanation_note,"actualAllOriginalProofScopesRetained":true,"actualAllNativeSurfacesQualified":proof["actualAllNativeSurfacesQualified"],"actualNoCrossArmBindingJoin":true})))
}
