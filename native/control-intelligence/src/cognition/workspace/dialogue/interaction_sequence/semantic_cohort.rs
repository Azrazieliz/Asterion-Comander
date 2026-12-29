//! Coherent native response across independently admitted heterogeneous
//! conversational clauses. A completed answer's actual proof root can be
//! another answer's premise; an independently acquired owner definition can
//! be the exact source of a later inquiry. These dependencies organize
//! discourse, not new facts or a cross-clause variable join.
use super::*;

fn exact_source(s:&Interaction,row:&Value)->bool{row["sourceSpan"][0].as_u64().zip(row["sourceSpan"][1].as_u64()).is_some_and(|(a,b)|s.text.get(a as usize..b as usize)==row["originalText"].as_str())}
fn live_witness(s:&Interaction,atom:&Atom,w:&Value,time:Option<i64>,budget:&mut u64)->Option<Value>{
 let id=w["belief"].as_str()?;let mut next=0usize;while *budget>0{let i=s.knowledge.next_query_candidate(atom,next)?;next=i.checked_add(1)?;*budget-=1;let Some(b)=s.knowledge.beliefs.get(i).and_then(Option::as_ref)else{continue;};if b.id!=id||b.atom!=*atom||b.epistemic.conditional()||!b.valid.contains(time)||w["sources"]!=json!(b.sources){continue;}
  return Some(json!({"actualBelief":b.id,"actualAtom":b.atom,"actualSources":b.sources,"actualProofTime":time,"actualScopedContraryWitnesses":[]}))
 }
 None
}
fn simple(s:&Interaction,row:&Value,i:usize,grant:&Value,c:&AtomicBool,budget:&mut u64)->Result<Option<Value>,String>{
 let m=&row["meaning"];let answer=&row["answerReceipt"];if !super::proof_synthesis::no_extra_scope(m,answer)||row["answerKnowledgeRevision"]!=s.knowledge.revision{return Ok(None);}
 let q=atoms(m)?;if q.is_empty()||!s.knowledge.query_complete(&q){return Ok(None);}let time:Option<i64>=decode(&row["answerTime"],"source cohort proof time")?;
 let Some(solutions)=answer["solutions"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};let Some(text)=row["answer"].as_str().filter(|v|!v.trim().is_empty())else{return Ok(None);};
 let mut roots=BTreeMap::new();let mut bindings=vec![];for solution in solutions{
  let b=decode::<Bindings>(&solution["bindings"],"native original cohort binding")?;let mut ids=vec![];for q in &q{if c.load(Ordering::Acquire)||*budget==0{return Ok(None);}let atom=semantic::substitute_atom(q,&b)?;if atom.validate(true).is_err(){return Ok(None);}
   let mut actual=vec![];for w in solution["evidence"].as_array().into_iter().flatten().filter(|w|w["atom"]==json!(atom)){if let Some(mut proof)=live_witness(s,&atom,w,time,budget){if let Some(surface)=answer["actualMeaningCommunicativeProgram"]["actualAnswerGroups"].as_array().into_iter().flatten().flat_map(|g|g["actualClaimRealizations"].as_array().into_iter().flatten()).find(|r|r["atom"]==json!(atom)){proof["actualNativeSurface"]=surface["nativeRealization"].clone();}let key=proof["actualBelief"].as_str().unwrap_or("").to_owned();if key.is_empty(){continue;}actual.push(key.clone());roots.entry(key).or_insert(proof);}}
   if actual.is_empty(){return Ok(None);}ids.extend(actual);
  }bindings.push(json!({"actualOriginalAnswerBindings":b,"actualRootBeliefIds":ids}));
 }
 let view=json!({"actualOriginalClauseOrdinal":i,"actualOriginalClauseSpan":row["sourceSpan"],"actualProofLanguage":row["answerLanguage"],"actualProofTime":time,"actualProofKnowledgeRevision":s.knowledge.revision,"actualOriginalAnswerStatus":"supported","actualOriginalAnswerScopeHeading":"","actualOriginalReportedAttribution":"","actualDirectProofGroups":[{"actualStatus":"supported","actualOriginalQueryScope":q,"actualAllOriginalAnswerBindings":bindings,"actualNativeText":text,"actualOriginalSemanticRootBeliefs":roots.keys().cloned().collect::<Vec<_>>(),"actualUnresolvedMeaningAtoms":[]}],"actualProofRootClaims":roots,"actualLogicalProofSteps":[],"actualExplanationRequested":false,"actualAllOriginalProofScopesRetained":true,"actualNoCrossArmBindingJoin":true});
 if crate::cognition::workspace::serialized_extent(&view)?.saturating_mul(8)>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4{return Ok(None);}Ok(Some(view))
}
fn definition_source(s:&Interaction,row:&Value,i:usize)->Option<Value>{
 if row["meaning"]["act"]!="source-owner-lexical-definition"{return None;}let original=&row["meaning"]["ownerLexicalMeaning"];if original["originalSource"]!=s.source||!super::super::source_lexeme_context::retained_definition_record(s,original){return None;}let answer=row["answer"].as_str().filter(|v|!v.trim().is_empty())?;
 Some(json!({"actualOriginalClauseOrdinal":i,"actualOriginalClauseSpan":row["sourceSpan"],"actualProofLanguage":row["answerLanguage"],"actualProofTime":row["answerTime"],"actualOriginalAnswerStatus":"owner-definition-acquired","actualDirectProofGroups":[{"actualStatus":"definition","actualNativeText":answer,"actualOriginalSemanticRootBeliefs":[]}],"actualLogicalProofSteps":[],"actualProofRootClaims":{},"actualOriginalOwnerConceptDefinition":{"digest":original["digest"],"originalSource":original["originalSource"],"semanticPredicate":original["semanticPredicate"],"lexicalLabel":original["lexicalLabel"]},"actualAllOriginalProofScopesRetained":true,"actualNoCrossArmBindingJoin":true}))
}
fn definition_query(s:&Interaction,row:&Value,i:usize,grant:&Value,budget:&mut u64)->Result<Option<Value>,String>{
 let receipt=&row["answerReceipt"]["sourceOwnerDefinedRelationQuery"];if receipt["originalSemanticQueryNotReplaced"]!=true||row["answerKnowledgeRevision"]!=s.knowledge.revision{return Ok(None);}
 let closure=&receipt["actualDefinitionClosureReceipt"];let extent=crate::cognition::workspace::serialized_extent(closure)?;if extent.saturating_mul(8)>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4||closure["body"]["actualDefinitionWork"].as_u64().unwrap_or(u64::MAX)>*budget{return Ok(None);}
 let Some((_,records,_))=super::super::source_lexeme_context::validate_definition_closure(s,closure)?else{return Ok(None);};*budget=budget.saturating_sub(closure["body"]["actualDefinitionWork"].as_u64().unwrap_or(0));
 let Some(text)=row["answer"].as_str().filter(|v|!v.trim().is_empty())else{return Ok(None);};let references=records.iter().map(|r|json!({"digest":r["digest"],"originalSource":r["originalSource"],"semanticPredicate":r["semanticPredicate"],"lexicalLabel":r["lexicalLabel"]})).collect::<Vec<_>>();
 Ok(Some(json!({"actualOriginalClauseOrdinal":i,"actualOriginalClauseSpan":row["sourceSpan"],"actualProofLanguage":row["answerLanguage"],"actualProofTime":row["answerTime"],"actualOriginalAnswerStatus":row["answerReceipt"]["status"],"actualDirectProofGroups":[{"actualNativeText":text,"actualOriginalSemanticRootBeliefs":[],"actualStatus":row["answerReceipt"]["status"]}],"actualLogicalProofSteps":[],"actualProofRootClaims":{},"actualValidatedOwnerConceptDefinitionDependencies":references,"actualOriginalDefinitionClosureDigest":closure["digest"],"actualAllOriginalProofScopesRetained":true,"actualNoCrossArmBindingJoin":true})))
}
fn revision_review(s:&Interaction,row:&Value,i:usize,budget:&mut u64)->Result<Option<Value>,String>{
 let impact=&row["answerReceipt"]["actualNativeSourceRevisionImplications"];if impact["actualCompleteReachabilityOfCurrentProofGraph"]!=true||row["answerKnowledgeRevision"]!=s.knowledge.revision{return Ok(None);}
 let Some(text)=row["answer"].as_str().filter(|v|!v.trim().is_empty())else{return Ok(None);};let time:Option<i64>=decode(&row["answerTime"],"original correction review proof time")?;let mut roots=BTreeMap::new();
 for r in impact["actualCurrentCorrectionDependentProofResults"].as_array().into_iter().flatten(){if r["actualCurrentImplicationStatus"]!="supported"||r["actualAllRelevantNativeQueryDependenciesComplete"]!=true||!impact["actualSpokenImplicationAtoms"].as_array().is_some_and(|v|v.contains(&r["actualCurrentImplicationAtom"])){continue;}let a=decode::<Atom>(&r["actualCurrentImplicationAtom"],"actual spoken revision implication")?;
  for proof in r["actualCorrectionDependentProofs"].as_array().into_iter().flatten(){let w=json!({"belief":proof["actualBelief"],"sources":proof["actualSourceRoots"]});if let Some(actual)=live_witness(s,&a,&w,time,budget){let key=actual["actualBelief"].as_str().unwrap_or("").to_owned();roots.insert(key,actual);}}
 }
 if roots.is_empty(){return Ok(None);}Ok(Some(json!({"actualOriginalClauseOrdinal":i,"actualOriginalClauseSpan":row["sourceSpan"],"actualProofLanguage":row["answerLanguage"],"actualProofTime":time,"actualOriginalAnswerStatus":"current-source-revision-review","actualDirectProofGroups":[{"actualNativeText":text,"actualStatus":"source-implication-review","actualOriginalSemanticRootBeliefs":roots.keys().cloned().collect::<Vec<_>>()}],"actualProofRootClaims":roots,"actualLogicalProofSteps":[],"actualAllOriginalProofScopesRetained":true,"actualNoCrossArmBindingJoin":true})))
}
fn projection(s:&Interaction,row:&Value,i:usize,grant:&Value,c:&AtomicBool,budget:&mut u64)->Result<Option<Value>,String>{
 if !exact_source(s,row)||row["answered"]!=true||*budget==0||!row["answerLanguage"].as_str().is_some_and(|v|matches!(v,"en"|"fr"|"de"|"ja")){return Ok(None);}
 // An independently mixed-source child has its own exact speech spans.
 // It is retained unchanged by the outer turn rather than relabeled by
 // this cohort's generated connective/paragraph language.
 let answer=&row["answerReceipt"];if [&answer["actualNativeDiscourseSpeechPresentation"],&answer["actualResumableProofDiscourseProgram"]["speechPresentation"],&answer["coherentTurnRealization"]["speechPresentation"],&answer["actualSharedCompoundCommunication"]["speechPresentation"]].into_iter().any(|r|r["mixedLanguage"]==true||r["actualAllSourceLanguageSpansVerified"]==false){return Ok(None);}
 if let Some(v)=definition_source(s,row,i){return Ok(Some(v));}
 if let Some(v)=definition_query(s,row,i,grant,budget)?{return Ok(Some(v));}
 if let Some(v)=revision_review(s,row,i,budget)?{return Ok(Some(v));}
 if let Some(v)=super::super::proof_discourse_program::project_completed_discourse(s,row,i,grant,c,budget)?{return Ok(Some(v));}
 simple(s,row,i,grant,c,budget)
}
fn same_parent_proofs(a:&Value,b:&Value)->bool{let keys=|v:&Value|v.as_array().into_iter().flatten().map(|r|json!([r["actualBelief"],r["actualAtom"],r["actualSources"],r["actualScopedContraryWitnesses"]])).collect::<Vec<_>>();keys(a)==keys(b)}
fn phrase(language:&str,kind:&str)->&'static str{match(language,kind){
 ("fr","definition")=>"En appliquant cette définition :",("de","definition")=>"Unter Verwendung dieser Definition:",("ja","definition")=>"この定義を適用すると：",(_,"definition")=>"Applying that definition:",
 ("fr","shared")=>"Ces réponses s’appuient sur une partie commune du raisonnement :",("de","shared")=>"Diese Antworten verwenden einen gemeinsamen Teil der Begründung:",("ja","shared")=>"これらの回答には共通の推論があります：",(_,"shared")=>"These answers share part of their reasoning:",
 ("fr","premise")=>"Ce résultat sert également de prémisse à une autre réponse :",("de","premise")=>"Dieses Ergebnis ist zugleich eine Prämisse für eine andere Antwort:",("ja","premise")=>"この結果は別の回答の前提にもなっています：",(_,"premise")=>"That result is also a premise in another answer:",
 ("fr","reason")=>"Voici le raisonnement complet demandé :",("de","reason")=>"Hier ist die erbetene Begründung:",("ja","reason")=>"求められた根拠は次のとおりです：",_=> "Here is the requested reasoning:"
}}
fn join(language:&str,texts:&[String])->String{texts.join(if language=="ja"{""}else{" "})}
fn append(text:&mut Vec<String>,value:&str){if !value.trim().is_empty(){text.push(value.trim().to_owned());}}
pub(super) fn compose(s:&Interaction,rows:&[Value],start:usize,stop:usize,grant:&Value,c:&AtomicBool,budget:&mut u64)->Result<Option<(usize,String,String,Value)>,String>{
 if stop.saturating_sub(start)<2||*budget==0{return Ok(None);}
 // Simple independently supported clauses already use the native fast
 // shared-proof renderer. Deeper synthesis is driven by actual explanation,
 // partial scope, correction consequences, or acquired concept receipts.
 if !rows[start..stop].iter().any(|r|r["answerReceipt"]["actualResumableProofDiscourseProgram"].is_object()||r["meaning"]["act"]=="source-owner-lexical-definition"||r["answerReceipt"]["sourceOwnerDefinedRelationQuery"].is_object()||r["answerReceipt"]["actualNativeSourceRevisionImplications"].is_object()){return Ok(None);}
 let language=rows[start]["answerLanguage"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")).unwrap_or(&s.language).to_owned();
 let mut cohorts=vec![];let mut extent=0u64;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut i=start;while i<stop&&*budget>0{
  let Some(view)=projection(s,&rows[i],i,grant,c,budget)?else{break;};let added=crate::cognition::workspace::serialized_extent(&view)?.saturating_mul(8);if extent.saturating_add(added)>memory/4{break;}extent=extent.saturating_add(added);cohorts.push(view);i+=1;
 }
 if cohorts.len()<2{return Ok(None);}let mut roots=BTreeMap::<(String,String),Vec<usize>>::new();let mut definition_sources=BTreeMap::<String,Value>::new();let mut definitions=BTreeMap::<usize,Vec<Value>>::new();let mut unique_steps=BTreeMap::<(String,String,String),(Value,BTreeSet<usize>)>::new();let mut cross_language_steps=BTreeMap::<(String,String),BTreeSet<String>>::new();let mut step_order=vec![];
 for view in &cohorts{let ordinal=view["actualOriginalClauseOrdinal"].as_u64().unwrap_or(0)as usize;let time=view["actualProofTime"].to_string();
  if let Some(definition)=view.get("actualOriginalOwnerConceptDefinition"){if let Some(id)=definition["digest"].as_str(){definition_sources.insert(id.into(),json!({"originalClause":ordinal,"record":definition}));}}
  for dependency in view["actualValidatedOwnerConceptDefinitionDependencies"].as_array().into_iter().flatten(){if let Some(source)=dependency["digest"].as_str().and_then(|id|definition_sources.get(id)){if source["record"]==*dependency&&source["originalClause"].as_u64().is_some_and(|v|v<ordinal as u64){definitions.entry(ordinal).or_default().push(json!({"actualOriginalDefinitionClause":source["originalClause"],"actualDependentInquiryClause":ordinal,"actualExactAcquiredDefinition":dependency,"actualDefinitionClosureDigest":view["actualOriginalDefinitionClosureDigest"]}));}}else if dependency["digest"].is_string()&&dependency["originalSource"].is_string(){definitions.entry(ordinal).or_default().push(json!({"actualOriginalRetainedDefinitionSource":dependency["originalSource"],"actualDependentInquiryClause":ordinal,"actualExactAcquiredDefinition":dependency,"actualDefinitionClosureDigest":view["actualOriginalDefinitionClosureDigest"],"actualRetainedContextDefinitionRevalidated":true}));}}
  for (id,root) in view["actualProofRootClaims"].as_object().into_iter().flatten(){if root["actualScopedContraryWitnesses"].as_array().is_some_and(Vec::is_empty){roots.entry((time.clone(),id.clone())).or_default().push(ordinal);}}
  for step in view["actualLogicalProofSteps"].as_array().into_iter().flatten(){let Some(id)=step["actualBelief"].as_str()else{continue;};let proof_language=view["actualProofLanguage"].as_str().unwrap_or(&language).to_owned();let key=(time.clone(),id.to_owned(),proof_language.clone());cross_language_steps.entry((time.clone(),id.to_owned())).or_default().insert(proof_language);let(entry,arms)=unique_steps.entry(key.clone()).or_insert_with(||{step_order.push(key.clone());(step.clone(),BTreeSet::new())});
   if entry["actualOriginalRuleReplay"]!=step["actualOriginalRuleReplay"]||!same_parent_proofs(&entry["actualParentProofs"],&step["actualParentProofs"]){return Ok(None);}arms.insert(ordinal);
  }
 }
 let mut dependencies=vec![];let mut shared=false;let mut shared_claims=BTreeSet::new();let mut common_parents=BTreeMap::<(String,String,String),(Value,BTreeSet<usize>)>::new();
 for key in &step_order{let Some((step,arms))=unique_steps.get(key)else{continue;};if step["actualContraryWitnesses"].as_array().is_some_and(|v|!v.is_empty()){continue;}
  if arms.len()>1{shared=true;dependencies.push(json!({"kind":"actualSharedProofRuleStep","actualOriginalClauseOrdinals":arms,"actualProofBelief":step["actualBelief"],"actualRuleReplay":step["actualOriginalRuleReplay"]}));}
  for parent in step["actualParentProofs"].as_array().into_iter().flatten(){if parent["actualScopedContraryWitnesses"].as_array().is_some_and(|v|!v.is_empty()){continue;}let Some(id)=parent["actualBelief"].as_str()else{continue;};let parent_key=(key.0.clone(),id.into(),key.2.clone());let (_,dependent)=common_parents.entry(parent_key.clone()).or_insert_with(||(parent.clone(),BTreeSet::new()));dependent.extend(arms.iter().copied());
   if let Some(original_arms)=roots.get(&(parent_key.0.clone(),parent_key.1.clone())){for from in original_arms{for to in arms{if from==to{continue;}shared=true;shared_claims.insert(parent_key.clone());dependencies.push(json!({"kind":"actualAnswerProofServesAsRulePremiseOfOtherAnswer","actualSourceAnswerClause":from,"actualDependentAnswerClause":to,"actualSourceAnswerPrecedesDependentAnswer":from<to,"actualCurrentSharedPremiseBelief":id,"actualSharedPremiseAtom":parent["actualAtom"],"actualNativePremiseSurface":parent["actualNativeSurface"],"actualRuleReplay":step["actualOriginalRuleReplay"],"actualOriginalSourceTime":key.0,"causalIdentificationEstablished":false}));}}}
  }
 }
 for ((time,belief),langs) in &cross_language_steps{if langs.len()>1{
  let mut related=unique_steps.iter().filter(|((t,id,_),_)|t==time&&id==belief).map(|(_, (step,_))|step);let compatible=if let Some(first)=related.next(){related.all(|step|first["actualOriginalRuleReplay"]==step["actualOriginalRuleReplay"]&&same_parent_proofs(&first["actualParentProofs"],&step["actualParentProofs"]))}else{false};
  if compatible{shared=true;dependencies.push(json!({"kind":"actualSharedProofAcrossSourceLanguages","actualOriginalBelief":belief,"actualProofTime":time,"actualOriginalOutputLanguages":langs,"actualIndependentLanguageRealizationsRetained":true,"translationOrCrossArmBindingJoinNotInferred":true}));}
 }}
 for (key,(parent,arms)) in &common_parents{if arms.len()>1&&!shared_claims.contains(key){shared=true;dependencies.push(json!({"kind":"actualCurrentPremiseSharedAcrossIndependentAnswerDerivations","actualOriginalClauseOrdinals":arms,"actualSharedPremiseBelief":parent["actualBelief"],"actualSharedPremiseAtom":parent["actualAtom"],"actualNativePremiseSurface":parent["actualNativeSurface"]}));}}
 // Do not change unrelated adjacent answers merely because they occur
 // together. A common proof dependency or exact source-acquired definition
 // is the reason for doing this additional discourse composition.
 let statuses=cohorts.iter().filter_map(|v|v["actualOriginalAnswerStatus"].as_str()).collect::<BTreeSet<_>>();
 let mixed_scope=statuses.len()>1&&statuses.iter().any(|v|matches!(*v,"unknown"|"refuted"|"inconsistent"));
 if !shared&&definitions.is_empty()&&!mixed_scope{return Ok(None);}
 let mut direct=Vec::<(String,String)>::new();let mut direct_receipts=vec![];let mut seen=BTreeSet::new();
 for view in &cohorts{let ordinal=view["actualOriginalClauseOrdinal"].as_u64().unwrap_or(0)as usize;let arm_language=view["actualProofLanguage"].as_str().unwrap_or(&language);let mut block=vec![];if definitions.contains_key(&ordinal){append(&mut block,phrase(arm_language,"definition"));}
  if let Some(text)=view["actualOriginalReportedAttribution"].as_str(){append(&mut block,text);}if let Some(text)=view["actualOriginalAnswerScopeHeading"].as_str(){append(&mut block,text);}
  for group in view["actualDirectProofGroups"].as_array().into_iter().flatten(){let Some(text)=group["actualNativeText"].as_str()else{continue;};let key=json!([arm_language,view["actualProofTime"],group["actualStatus"],group["actualOriginalQueryScope"],group["actualOriginalSemanticRootBeliefs"],group["actualUnresolvedMeaningAtoms"],text]).to_string();let skip=group["actualOriginalSemanticRootBeliefs"].as_array().is_some_and(|v|!v.is_empty())&&!seen.insert(key);
   if !skip{append(&mut block,text);}direct_receipts.push(json!({"actualOriginalClause":ordinal,"actualIndependentAnswerGroup":group,"actualDuplicateQualifiedSurfaceSharedWithOtherOriginalScope":skip}));
  }
  if let Some(text)=view["actualDirectObservationExplanation"].as_str(){append(&mut block,text);}if !block.is_empty(){direct.push((arm_language.to_owned(),join(arm_language,&block)));}
 }
 // Name a common actual proof premise once, then refer to that
 // expressed meaning in each independently verified complete rule step.
 // If an intermediate surface is unavailable or conflicting, preserve the
 // full original proof paragraph rather than omitting required premises.
 let mut explanation=Vec::<(String,String)>::new();let mut shared_surfaces=Vec::<Value>::new();let mut premise_refs=BTreeMap::<(String,String,String),usize>::new();
 for (key,(parent,arms)) in &common_parents{if arms.len()<2&&!shared_claims.contains(key){continue;}let surface=&parent["actualNativeSurface"];if surface["actualSourceLanguageFallback"]==true||surface["actualNativeSourceSurfaceNotTranslation"]==true{continue;}let Some(text)=surface["text"].as_str().filter(|v|!v.trim().is_empty())else{continue;};let number=shared_surfaces.len()+1;premise_refs.insert(key.clone(),number);shared_surfaces.push(json!({"actualSharedPremiseOrdinal":number,"actualSharedPremiseBelief":parent["actualBelief"],"actualSharedPremiseAtom":parent["actualAtom"],"actualSharedPremiseNativeSurface":text,"actualOriginalProofTime":key.0,"actualOriginalPremiseSurfaceLanguage":key.2,"actualDependentClauseOrdinals":arms}));}
 if !shared_surfaces.is_empty(){let mut by_language=BTreeMap::<String,Vec<String>>::new();for row in &shared_surfaces{if let(Some(lang),Some(text))=(row["actualOriginalPremiseSurfaceLanguage"].as_str(),row["actualSharedPremiseNativeSurface"].as_str()){by_language.entry(lang.into()).or_default().push(format!("({}) {text}",row["actualSharedPremiseOrdinal"].as_u64().unwrap_or(0)));}}
  for(lang,premises)in by_language{let lead=match lang.as_str(){"fr"=>"Prémisses communes :","de"=>"Gemeinsame Prämissen:","ja"=>"共通の前提：",_=>"Shared premises:"};explanation.push((lang,format!("{lead} {}",premises.join(" "))));}
 }
 let mut proof_receipts=vec![];for key in step_order{let Some((step,arms))=unique_steps.remove(&key)else{continue;};
  let step_language=key.2.as_str();let mut references=Vec::new();let mut all_expressed=true;let mut compressed=false;
  for parent in step["actualParentProofs"].as_array().into_iter().flatten(){let Some(id)=parent["actualBelief"].as_str()else{all_expressed=false;continue;};if let Some(number)=premise_refs.get(&(key.0.clone(),id.into(),key.2.clone())){compressed=true;references.push(match step_language{"fr"=>format!("la prémisse ({number})"),"de"=>format!("Prämisse ({number})"),"ja"=>format!("前提（{number}）"),_=>format!("premise ({number})")});}
   else if let Some(text)=parent["actualNativeSurface"]["text"].as_str().filter(|v|!v.trim().is_empty()){references.push(text.trim().to_owned());}else{all_expressed=false;}}
  let surface=step["actualNativeConclusionSurface"]["text"].as_str().filter(|v|!v.trim().is_empty());let qualified=compressed&&all_expressed&&surface.is_some()&&step["actualContraryWitnesses"].as_array().is_some_and(Vec::is_empty);
  if qualified{let premises=if step_language=="ja"{references.join("、")}else{references.join("; ")};let result=surface.unwrap();explanation.push((step_language.into(),match step_language{"fr"=>format!("La règle relie {premises} à la conclusion suivante : {result}"),"de"=>format!("Die Regel verbindet {premises} mit folgender Schlussfolgerung: {result}"),"ja"=>format!("{premises} を合わせると、規則から次の結論が得られます：{result}"),_=>format!("Combining {premises}, the rule establishes: {result}")}));}
  else if let Some(text)=step["actualNativeText"].as_str().filter(|v|!v.trim().is_empty()){explanation.push((step_language.into(),text.trim().into()));}
  proof_receipts.push(json!({"actualCompleteOriginalLogicalProofStep":step,"actualOriginalDependentClauseOrdinals":arms,"actualSharedCurrentProofRepeatedOnlyOncePerLanguage":true,"actualAllOriginalPremisesRetainedInCoherentExpression":qualified,"actualReusedPreviouslyExpressedPremiseReferences":if qualified{json!(references)}else{Value::Null}}));
 }
 let mut output=String::new();let mut exact_units=Vec::<Value>::new();let mut emit=|lang:&str,text:&str,separator:&str,kind:&str|{if text.trim().is_empty(){return;}if !output.is_empty(){output.push_str(separator);}let start=output.len();output.push_str(text);exact_units.push(json!({"exactFinalAnswerUtf8Span":[start,output.len()],"text":text,"language":lang,"communicativeFunction":kind}));};
 for(lang,text)in direct{emit(&lang,&text,"\n\n","independent-original-answer-scope");}
 let mut previous_language=None::<String>;for(lang,text)in explanation{if previous_language.as_deref()!=Some(&lang){let lead=phrase(&lang,if shared{"shared"}else{"reason"});emit(&lang,lead,"\n\n","native-proof-explanation-introduction");}emit(&lang,&text,"\n","exact-independent-proof-explanation");previous_language=Some(lang);}drop(emit);

 let plan=json!({"schema":"asterion.control.native-conversation-semantic-cohort/1","actualOriginalIndependentClauseViews":cohorts,"actualExactCohortSpeechUnits":exact_units,"actualCohortSpeechTextSha256":asterion_store::persistence::hash(output.as_bytes()),"actualIndependentClauseOutputLanguagesRetained":true,"actualOriginalDirectScopeReceipts":direct_receipts,"actualExactCrossClauseLogicalDependencies":dependencies,"actualAcquiredOwnerDefinitionDependencies":definitions,"actualSharedCurrentProofSteps":proof_receipts,"actualPreviouslyExpressedSharedPremiseSurfaces":shared_surfaces,"actualHeterogeneousAnswerScopesExplicitlyPreserved":mixed_scope,"actualOriginalIndependentSemanticScopesPreserved":true,"actualNoCrossClauseBindingJoin":true,"actualOriginalCurrentProofsNotWorldMutated":true,"actualNoPhysicalCausalIdentification":true,"externalEffectsAuthorized":false});
 if output.is_empty()||crate::cognition::workspace::serialized_extent(&plan)?.saturating_mul(4)>memory/4{return Ok(None);}Ok(Some((i,language,output,plan)))
}
