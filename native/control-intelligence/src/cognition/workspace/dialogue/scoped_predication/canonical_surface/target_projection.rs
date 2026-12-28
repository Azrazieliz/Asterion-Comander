//! An original lexical concept is not automatically a predicate-role
//! translation. Independently acquired common role orientation and exact
//! source noun-concept identity qualify target-language surface operands.
//! All such projections remain candidates for full grammatical replay.
use super::*;
#[derive(Clone,Serialize,Deserialize)]
pub(super) struct Target{pub atom:Atom,pub predicates:Vec<Value>,pub proof:Value}
fn source_language(value:&Value)->Option<&str>{value["language"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja"))}
fn sense_ids(language:&str,lemma:&str,part:&str,english:&mut control_language_structure::lexical_knowledge::Bank,foreign:&mut control_language_structure::interlingual_bank::Bank,c:&AtomicBool)->Result<Option<(BTreeSet<String>,Value)>,String>{
 if language=="en"{let values=english.original_candidates(lemma,part,c)?;return Ok((!values.is_empty()).then(||(values.keys().cloned().collect(),json!({"actualOriginalEnglishLexicalSenseInventory":values}))));}
 let foreign_part=match part{"n"=>"NOUN","v"=>"VERB","a"=>"ADJ","r"=>"ADV",_=>return Ok(None)};
 let source=foreign.source_lemma_evidence(language,lemma,Some(foreign_part),c)?;if source["originalUnmappedSourceSenseRows"].as_array().is_none_or(|v|!v.is_empty()){return Ok(None);}
 let senses=foreign.english_senses(language,lemma,Some(foreign_part),c)?;let ids=senses.iter().filter_map(|v|v["englishSourceSynset"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 Ok((!ids.is_empty()).then(||(ids,json!({"actualOriginalForeignSenseInventory":senses,"actualCompleteOriginalForeignLexemeCoverage":source}))))
}
fn target_labels(target:&str,synset:&str,part:&str,english:&mut control_language_structure::lexical_knowledge::Bank,foreign:&mut control_language_structure::interlingual_bank::Bank,c:&AtomicBool)->Result<Vec<(String,Value)>,String>{
 let Some(concept)=english.original_concept(synset,c)?else{return Ok(vec![]);};let mut labels=BTreeMap::new();
 if target=="en"{for member in concept["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str){let value=member.to_lowercase().replace('_'," ");if value.chars().all(char::is_alphabetic){labels.insert(value,json!({"actualOriginalSharedEnglishConcept":concept}));}}}
 else if let Some(ili)=concept["originalSynset"]["ili"].as_str(){let foreign_part=match part{"n"=>"NOUN","v"=>"VERB","a"=>"ADJ","r"=>"ADV",_=>return Ok(vec![])};for row in foreign.target_sense_candidates(target,synset,ili,Some(foreign_part),c)?{if let Some(value)=row["foreignLemma"].as_str().filter(|v|v.chars().all(char::is_alphabetic)){labels.insert(value.into(),json!({"actualOriginalSharedInterlingualConcept":concept,"actualOriginalForeignTargetLexemeSource":row}));}}}
 Ok(labels.into_iter().collect())
}
fn noun_description(source:&Value,target:&str,english:&mut control_language_structure::lexical_knowledge::Bank,foreign:&mut control_language_structure::interlingual_bank::Bank,c:&AtomicBool)->Result<Option<(Value,Value)>,String>{
 let Some(language)=source_language(source)else{return Ok(None);};let Some(forms)=identity_forms(source)else{return Ok(None);};let mut ids=BTreeSet::new();let mut original=vec![];
 for lemma in &forms{let Some((concepts,proof))=sense_ids(language,lemma,"n",english,foreign,c)?else{return Ok(None);};ids.extend(concepts);original.push(proof);}
 let Some(id)=ids.first().filter(|_|ids.len()==1)else{return Ok(None);};let mut candidates=BTreeMap::new();
 for (lemma,lexical) in target_labels(target,id,"n",english,foreign,c)?{let Some((target_ids,inventory))=sense_ids(target,&lemma,"n",english,foreign,c)?else{continue;};if target_ids!=ids{continue;}candidates.insert(lemma,json!({"actualOriginalTargetLexicalConcept":lexical,"actualOriginalIndependentTargetSenseInventory":inventory}));}
 // Multiple labels are not treated as an invented determiner/description
 // equivalence. Continue only on a unique complete original noun concept.
 if candidates.len()!=1{return Ok(None);}let(lemma,witness)=candidates.into_iter().next().unwrap();
 Ok(Some((json!({"language":target,"alternatives":[lemma]}),json!({"actualSourceOriginalNounConceptId":id,"actualSourceCompleteNounSenseInventory":original,"actualIndependentlyQualifiedTargetNounLabel":witness,"actualSameOriginalNounConcept":true}))))
}
fn role_projection(row:&Value,target:&str,english:&mut control_language_structure::lexical_knowledge::Bank,foreign:&mut control_language_structure::interlingual_bank::Bank,c:&AtomicBool)->Result<Option<(Value,Value)>,String>{
 let Some(role)=row["role"].as_str()else{return Ok(None);};let operand=&row["operand"];let mode=operand["mode"].as_str().unwrap_or("");let term=&operand["term"];
 if !matches!(role,"subject"|"object"|"temporal:[]"|"location:[]"){return Ok(None);}if operand["constraints"].as_array().is_none_or(|v|!v.is_empty())||!semantic::variables(term).is_empty(){return Ok(None);}
 let mut next=operand.clone();let proof=if matches!(mode,"named-entity"|"source-resolved-entity"|"source-literal"){
  if !term.is_string()&&!term.is_number()&&!term.is_boolean()||!operand["head"].is_null(){return Ok(None);}
  // Preserve actual entity/value identity. Its target surface is an
  // independently checked original role, not translation of an old name.
  if let Some(raw)=term.as_str(){if operand["display"].as_str().is_none_or(|v|v.to_lowercase()!=raw.to_lowercase()){next["display"]=json!(raw);}}else{next["display"]=json!(term.to_string());}
  json!({"actualExactCanonicalRoleIdentity":term,"actualNoEntityTranslationInferred":true})
 }else if mode=="source-bare-description"{
  if term["descriptionHead"]!=operand["head"]||term["descriptionConstraints"].as_array().is_none_or(|v|!v.is_empty()){return Ok(None);}
  let Some((head,witness))=noun_description(&operand["head"],target,english,foreign,c)?else{return Ok(None);};next["head"]=head.clone();next["term"]["descriptionHead"]=head.clone();next["display"]=head["alternatives"][0].clone();next["actualNominalHeadPartOfSpeech"]=json!("NOUN");
  witness
 }else{return Ok(None);};
 Ok(Some((json!({"role":role,"operand":next}),json!({"actualOriginalRole":row,"actualTargetRole":role,"actualSourceRoleProjectionEvidence":proof,"actualNoRoleOrNominalRestrictionInvented":true}))))
}
pub(super) fn project(s:&Interaction,a:&Atom,grant:&Value,c:&AtomicBool)->Result<Option<Target>,String>{
 let [predicate,frame]=a.arguments.as_slice()else{return Ok(None);};let Some(source)=source_language(predicate)else{return Ok(None);};if source==s.language{return Ok(Some(Target{atom:a.clone(),predicates:vec![predicate.clone()],proof:json!({"actualCurrentSourceLanguageAlreadyMatches":true})}));}
 if a.validate(true).is_err(){return Ok(None);}let scope=&frame["scope"];if ["auxiliaryOperators","mandatorySourceModifiers","mandatoryEmbeddedClauseScopes","particleOperators"].iter().any(|k|scope[*k].as_array().is_none_or(|v|!v.is_empty())){return Ok(None);}
 let Some(source_ids)=predicate["originalConceptIds"].as_array()else{return Ok(None);};let [concept]=source_ids.as_slice()else{return Ok(None);};let Some(id)=concept.as_str()else{return Ok(None);};
 let source_anchors=predicate["independentlyQualifiedCanonicalCoreRoleMembers"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();if source_anchors.is_empty(){return Ok(None);}
 let Some(roles)=frame["roles"].as_array()else{return Ok(None);};if !roles.iter().any(|r|r["role"]=="subject")||!roles.iter().any(|r|r["role"]=="object"){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}
 let mut lex=super::super::Lexical::new(memory);
 let Some(original_lemma)=predicate["lemma"].as_str()else{return Ok(None);};let Some((source_inventory,source_inventory_proof))=sense_ids(source,original_lemma,"v",&mut lex.english,&mut lex.foreign,c)?else{return Ok(None);};if source_inventory!=BTreeSet::from([id.to_owned()]){return Ok(None);}
 let original_role_evidence=lex.predicate(source,original_lemma,true,c)?;let original_anchors=original_role_evidence["canonical"]["independentlyQualifiedCanonicalCoreRoleMembers"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();if !source_anchors.is_subset(&original_anchors){return Ok(None);}
 let mut role_rows=vec![];let mut role_proofs=vec![];for row in roles{let Some((target,proof))=role_projection(row,&s.language,&mut lex.english,&mut lex.foreign,c)?else{return Ok(None);};role_rows.push(target);role_proofs.push(proof);}
 role_rows.sort_by_key(Value::to_string);let mut qualified=vec![];let mut witnesses=vec![];
 for (lemma,lexical)in target_labels(&s.language,id,"v",&mut lex.english,&mut lex.foreign,c)?{
  let Some((target_inventory,target_inventory_proof))=sense_ids(&s.language,&lemma,"v",&mut lex.english,&mut lex.foreign,c)?else{continue;};if target_inventory!=source_inventory{continue;}let reading=lex.predicate(&s.language,&lemma,true,c)?;let target=&reading["canonical"];
  if target["originalConceptIds"]!=predicate["originalConceptIds"]{continue;}let target_anchors=target["independentlyQualifiedCanonicalCoreRoleMembers"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
  let common=source_anchors.intersection(&target_anchors).copied().collect::<Vec<_>>();if common.is_empty(){continue;}
  qualified.push(target.clone());witnesses.push(json!({"actualTargetCanonicalPredicate":target,"actualExactSharedSourceConceptId":id,"actualSharedIndependentCorpusRoleOrientation":common,"actualOriginalTargetLexicalMeaningWitness":reading,"actualCompleteTargetLexicalSenseInventoryWitness":target_inventory_proof,"actualOriginalTargetLexicalMembership":lexical,"actualRoleEquivalenceNotInferredFromSynonymString":true}));
 }
 if qualified.is_empty(){return Ok(None);}qualified.sort_by_key(|p|p["lemma"].as_str().unwrap_or("").to_owned());qualified.dedup_by(|a,b|a==b);
 let mut projected=frame.clone();projected["roles"]=json!(role_rows);projected.as_object_mut().map(|m|m.remove("actualOriginalSourceClauseDisplay"));let target=Atom{predicate:PREDICATE.into(),arguments:vec![qualified[0].clone(),projected],negative:a.negative};target.validate(true)?;
 Ok(Some(Target{atom:target,predicates:qualified,proof:json!({"actualOriginalCanonicalSourceAtom":a,"actualCompleteSourceLexicalSenseInventoryWitness":source_inventory_proof,"actualIndependentlyRevalidatedSourceRoleOrientation":original_role_evidence,"actualQualifiedTargetPredicateAlternatives":witnesses,"actualOriginalIndependentlyPreservedTargetRoles":role_proofs,"actualOriginalLanguage":source,"actualTargetLanguage":s.language,"actualCompletePolarityTenseAndNonlexicalScopePreserved":true,"actualFullTargetMeaningStillRequiresIndependentGrammarReplay":true,"actualNoWholeOriginalTargetSentenceRequired":true,"worldFactsAsserted":false})}))
}
