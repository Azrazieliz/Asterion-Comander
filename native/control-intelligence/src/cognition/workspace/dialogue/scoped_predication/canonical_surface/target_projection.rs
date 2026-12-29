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
/// Project an exact content concept, not a string. Every candidate target
/// lemma must independently reopen to precisely the same original sense;
/// genuinely equivalent labels remain alternative realization domains.
fn content_identity(source:&Value,target:&str,part:&str,english:&mut control_language_structure::lexical_knowledge::Bank,foreign:&mut control_language_structure::interlingual_bank::Bank,c:&AtomicBool)->Result<Option<(Value,Value)>,String>{
 let Some(language)=source_language(source)else{return Ok(None);};let Some(forms)=identity_forms(source)else{return Ok(None);};
 if language==target{if forms.len()!=1{return Ok(None);}return Ok(Some((source.clone(),json!({"actualOriginalLanguageIdentityPreserved":true}))));}
 let mut ids=BTreeSet::new();let mut original=vec![];
 for lemma in &forms{let Some((concepts,proof))=sense_ids(language,lemma,part,english,foreign,c)?else{return Ok(None);};ids.extend(concepts);original.push(proof);}
 let Some(id)=ids.first().filter(|_|ids.len()==1)else{return Ok(None);};let mut candidates=BTreeMap::new();
 for (lemma,lexical) in target_labels(target,id,part,english,foreign,c)?{let Some((target_ids,inventory))=sense_ids(target,&lemma,part,english,foreign,c)?else{continue;};if target_ids!=ids{continue;}candidates.insert(lemma,json!({"actualOriginalTargetLexicalConcept":lexical,"actualOriginalIndependentTargetSenseInventory":inventory}));}
 if candidates.is_empty(){return Ok(None);}
 Ok(Some((json!({"language":target,"alternatives":candidates.keys().collect::<Vec<_>>()}),json!({"actualSourceOriginalConceptId":id,"actualSourceCompleteSenseInventory":original,"actualIndependentlyQualifiedTargetLexicalAlternatives":candidates,"actualSameOriginalConcept":true,"actualPartOfSpeech":part}))))
}
/// Preserve every dependency attachment and grammatical restriction of a
/// nested content tree. Function words, modal auxiliaries and unqualified
/// lexical relation orientation are deliberately not guessed.
fn tree_projection(tree:&Value,target:&str,lex:&mut super::super::Lexical,c:&AtomicBool)->Result<Option<(Value,Value)>,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: multilingual original content scope".into());}let Some(pos)=tree["partOfSpeech"].as_str()else{return Ok(None);};let identity=&tree["lexicalIdentity"];
 let Some(source)=source_language(identity)else{return Ok(None);};let Some(forms)=identity_forms(identity)else{return Ok(None);};
 let (key,lexical)=if matches!(pos,"PROPN"|"NUM"){
  if forms.len()!=1||!forms.iter().all(|v|safe_text(v)){return Ok(None);}
  (json!({"language":target,"alternatives":forms}),json!({"actualOriginalNameOrLiteralIdentityPreserved":true}))
 }else{
  let part=match pos{"NOUN"=>"n","ADJ"=>"a","ADV"=>"r","VERB"=>"v",_=>return Ok(None)};
  let Some((mut projected,mut evidence))=content_identity(identity,target,part,&mut lex.english,&mut lex.foreign,c)?else{return Ok(None);};
  if pos=="VERB"&&source!=target{
   // A nested verb needs source-supported argument orientation too. A
   // common dictionary synset cannot reverse the actual clause roles.
   let mut source_orientation=None::<BTreeSet<String>>;
   for lemma in &forms{let witness=lex.predicate(source,lemma,true,c)?;let anchors=witness["canonical"]["independentlyQualifiedCanonicalCoreRoleMembers"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if anchors.is_empty(){return Ok(None);}source_orientation=Some(match source_orientation{None=>anchors,Some(old)=>old.intersection(&anchors).cloned().collect()});}
   let anchors=source_orientation.unwrap_or_default();if anchors.is_empty(){return Ok(None);}
   let mut qualified=vec![];let mut witness=vec![];
   for lemma in identity_forms(&projected).unwrap_or_default(){let proof=lex.predicate(target,&lemma,true,c)?;let original=proof["canonical"]["independentlyQualifiedCanonicalCoreRoleMembers"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let common=anchors.intersection(&original).cloned().collect::<Vec<_>>();if !common.is_empty(){qualified.push(lemma);witness.push(json!({"actualQualifiedTargetNestedPredicate":proof,"actualIndependentSharedRoleOrientation":common}));}}
   if qualified.is_empty(){return Ok(None);}projected["alternatives"]=json!(qualified);evidence["actualIndependentlyQualifiedNestedRoleOrientations"]=json!(witness);
  }
  (projected,evidence)
 };
 let Some(children)=tree["children"].as_array()else{return Ok(None);};let mut target_children=vec![];let mut witnesses=vec![];
 for child in children{let Some((mapped,proof))=tree_projection(child,target,lex,c)?else{return Ok(None);};target_children.push(mapped);witnesses.push(proof);}
 target_children.sort_by_key(Value::to_string);let mut projected=tree.clone();projected["lexicalIdentity"]=key;projected["children"]=json!(target_children);
 Ok(Some((projected,json!({"actualOriginalSourceTree":tree,"actualTargetTreeLexicalEvidence":lexical,"actualTargetChildProjectionWitnesses":witnesses,"actualOriginalAttachmentAndGrammaticalScopePreserved":true}))))
}
fn operand_projection(operand:&Value,target:&str,lex:&mut super::super::Lexical,c:&AtomicBool)->Result<Option<(Value,Value)>,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: multilingual original nominal scope".into());}let mode=operand["mode"].as_str().unwrap_or("");let term=&operand["term"];let mut next=operand.clone();let mut child_proofs=vec![];let Some(constraints)=operand["constraints"].as_array()else{return Ok(None);};let mut target_constraints=vec![];
 for child in constraints{let Some((mapped,proof))=tree_projection(child,target,lex,c)?else{return Ok(None);};target_constraints.push(mapped);child_proofs.push(proof);}
 target_constraints.sort_by_key(Value::to_string);next["constraints"]=json!(target_constraints);
 let proof=if mode=="source-coordinated-group"{
  let group=&term["nominalCoordination"];let operator=group["operator"].as_str().unwrap_or("");if !matches!(operator,"all"|"any")||group["predicateDistributionEstablished"]!=false{return Ok(None);}let Some(members)=group["members"].as_array()else{return Ok(None);};if members.len()<2{return Ok(None);}
  let mut projected=vec![];let mut member_proofs=vec![];for member in members{let Some((mut m,w))=operand_projection(member,target,lex,c)?else{return Ok(None);};m.as_object_mut().map(|r|r.remove("display"));projected.push(m);member_proofs.push(w);}projected.sort_by_key(Value::to_string);next["term"]["nominalCoordination"]["members"]=json!(projected);next.as_object_mut().map(|r|r.remove("display"));
  json!({"actualOriginalGroupOperator":operator,"actualOriginalGroupMemberProjections":member_proofs,"actualPredicateDistributionNotInferred":true})
 }else if matches!(mode,"named-entity"|"source-resolved-entity"|"source-literal"|"exact-entity"){
  if !term.is_string()&&!term.is_number()&&!term.is_boolean()||!operand["head"].is_null(){return Ok(None);}
  if !target_constraints.is_empty(){next.as_object_mut().map(|r|r.remove("display"));}else if let Some(raw)=term.as_str(){if operand["display"].as_str().is_none_or(|v|v.to_lowercase()!=raw.to_lowercase()){next["display"]=json!(raw);}}else{next["display"]=json!(term.to_string());}
  json!({"actualExactCanonicalRoleIdentity":term,"actualNoEntityTranslationInferred":true})
 }else if mode=="source-bare-description"{
  if term["descriptionHead"]!=operand["head"]||term["descriptionConstraints"]!=json!(constraints){return Ok(None);}
  let Some((head,witness))=content_identity(&operand["head"],target,"n",&mut lex.english,&mut lex.foreign,c)?else{return Ok(None);};next["head"]=head.clone();next["term"]["descriptionHead"]=head;next["term"]["descriptionConstraints"]=json!(target_constraints);next.as_object_mut().map(|r|r.remove("display"));next["actualNominalHeadPartOfSpeech"]=json!("NOUN");
  witness
 }else{return Ok(None);};
 Ok(Some((next,json!({"actualSourceRoleProjectionEvidence":proof,"actualSourceNominalConstraintProjectionWitnesses":child_proofs,"actualNoRoleOrNominalRestrictionInvented":true}))))
}
fn role_projection(row:&Value,target:&str,lex:&mut super::super::Lexical,c:&AtomicBool)->Result<Option<(Value,Value)>,String>{
 let Some(role)=row["role"].as_str()else{return Ok(None);};
 if !matches!(role,"subject"|"object"|"indirect-object"|"temporal:[]"|"location:[]"|"oblique:[]"){return Ok(None);}
 let Some((next,proof))=operand_projection(&row["operand"],target,lex,c)?else{return Ok(None);};
 Ok(Some((json!({"role":role,"operand":next}),json!({"actualOriginalRole":row,"actualTargetRole":role,"actualSourceRoleProjectionEvidence":proof,"actualNoRoleOrNominalRestrictionInvented":true}))))
}
/// A target tree can carry several independently qualified equivalent
/// target lemmas. Exact replay may use one (or several) of those admitted
/// lemmas; every non-lexical field and attachment remains exact.
pub(super) fn projected_equal(actual:&Value,expected:&Value,field:&str)->bool{
 if actual==expected{return true;}
 match(actual,expected){
  (Value::Object(a),Value::Object(b))=>{
   if a.len()!=b.len(){return false;}
   if a.len()==2&&a.contains_key("language")&&a.get("language")==b.get("language")&&a.contains_key("alternatives")&&b.contains_key("alternatives"){
    let Some(actual)=a.get("alternatives").and_then(Value::as_array)else{return false;};let Some(wanted)=b.get("alternatives").and_then(Value::as_array)else{return false;};return !actual.is_empty()&&actual.iter().all(|v|v.is_string()&&wanted.contains(v));
   }
   a.iter().all(|(k,v)|b.get(k).is_some_and(|wanted|projected_equal(v,wanted,k)))
  },
  (Value::Array(a),Value::Array(b))=>{
   if a.len()!=b.len(){return false;}
   // The canonical source parser sorts these commutative structural
   // collections by their exact represented identities. A translated
   // lexical label must not force a different attachment or group member.
   if matches!(field,"roles"|"children"|"constraints"|"descriptionConstraints"|"members"|"mandatorySourceModifiers"|"mandatoryEmbeddedClauseScopes"){
    let matches=a.iter().map(|r|b.iter().enumerate().filter_map(|(i,v)|projected_equal(r,v,"").then_some(i)).collect::<Vec<_>>()).collect::<Vec<_>>();let mut owner=vec![None;b.len()];
    fn place(i:usize,matches:&[Vec<usize>],owner:&mut[Option<usize>],seen:&mut BTreeSet<usize>)->bool{for &j in &matches[i]{if !seen.insert(j){continue;}if owner[j].is_none()||place(owner[j].unwrap(),matches,owner,seen){owner[j]=Some(i);return true;}}false}
    (0..a.len()).all(|i|place(i,&matches,&mut owner,&mut BTreeSet::new()))
   }else{a.iter().zip(b).all(|(x,y)|projected_equal(x,y,""))}
  },_=>false
 }
}
pub(super) fn project(s:&Interaction,a:&Atom,grant:&Value,c:&AtomicBool)->Result<Option<Target>,String>{
 let [predicate,frame]=a.arguments.as_slice()else{return Ok(None);};let Some(source)=source_language(predicate)else{return Ok(None);};if source==s.language{return Ok(Some(Target{atom:a.clone(),predicates:vec![predicate.clone()],proof:json!({"actualCurrentSourceLanguageAlreadyMatches":true})}));}
 if a.validate(true).is_err(){return Ok(None);}let scope=&frame["scope"];if ["auxiliaryOperators","particleOperators"].iter().any(|k|scope[*k].as_array().is_none_or(|v|!v.is_empty())){return Ok(None);}
 let Some(source_ids)=predicate["originalConceptIds"].as_array()else{return Ok(None);};let [concept]=source_ids.as_slice()else{return Ok(None);};let Some(id)=concept.as_str()else{return Ok(None);};
 let source_anchors=predicate["independentlyQualifiedCanonicalCoreRoleMembers"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();if source_anchors.is_empty(){return Ok(None);}
 let Some(roles)=frame["roles"].as_array()else{return Ok(None);};if !roles.iter().any(|r|r["role"]=="subject")||!roles.iter().any(|r|r["role"]=="object"){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}
 let mut lex=super::super::Lexical::new(memory);
 let Some(original_lemma)=predicate["lemma"].as_str()else{return Ok(None);};let Some((source_inventory,source_inventory_proof))=sense_ids(source,original_lemma,"v",&mut lex.english,&mut lex.foreign,c)?else{return Ok(None);};if source_inventory!=BTreeSet::from([id.to_owned()]){return Ok(None);}
 let original_role_evidence=lex.predicate(source,original_lemma,true,c)?;let original_anchors=original_role_evidence["canonical"]["independentlyQualifiedCanonicalCoreRoleMembers"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();if !source_anchors.is_subset(&original_anchors){return Ok(None);}
 let mut role_rows=vec![];let mut role_proofs=vec![];for row in roles{let Some((target,proof))=role_projection(row,&s.language,&mut lex,c)?else{return Ok(None);};role_rows.push(target);role_proofs.push(proof);}
 role_rows.sort_by_key(Value::to_string);let mut qualified=vec![];let mut witnesses=vec![];
 for (lemma,lexical)in target_labels(&s.language,id,"v",&mut lex.english,&mut lex.foreign,c)?{
  let Some((target_inventory,target_inventory_proof))=sense_ids(&s.language,&lemma,"v",&mut lex.english,&mut lex.foreign,c)?else{continue;};if target_inventory!=source_inventory{continue;}let reading=lex.predicate(&s.language,&lemma,true,c)?;let target=&reading["canonical"];
  if target["originalConceptIds"]!=predicate["originalConceptIds"]{continue;}let target_anchors=target["independentlyQualifiedCanonicalCoreRoleMembers"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
  let common=source_anchors.intersection(&target_anchors).copied().collect::<Vec<_>>();if common.is_empty(){continue;}
  qualified.push(target.clone());witnesses.push(json!({"actualTargetCanonicalPredicate":target,"actualExactSharedSourceConceptId":id,"actualSharedIndependentCorpusRoleOrientation":common,"actualOriginalTargetLexicalMeaningWitness":reading,"actualCompleteTargetLexicalSenseInventoryWitness":target_inventory_proof,"actualOriginalTargetLexicalMembership":lexical,"actualRoleEquivalenceNotInferredFromSynonymString":true}));
 }
 if qualified.is_empty(){return Ok(None);}qualified.sort_by_key(|p|p["lemma"].as_str().unwrap_or("").to_owned());qualified.dedup_by(|a,b|a==b);
 let mut projected=frame.clone();projected["roles"]=json!(role_rows);let mut scope_proofs=vec![];
 for field in ["mandatorySourceModifiers","mandatoryEmbeddedClauseScopes"]{let Some(originals)=scope[field].as_array()else{return Ok(None);};let mut mapped=vec![];
  for original in originals{let tree=if field=="mandatoryEmbeddedClauseScopes"{&original["actualEmbeddedSourceScope"]}else{original};let Some((new,proof))=tree_projection(tree,&s.language,&mut lex,c)?else{return Ok(None);};let mut clause=original.clone();if field=="mandatoryEmbeddedClauseScopes"{clause["actualEmbeddedSourceScope"]=new;}else{clause=new;}mapped.push(clause);scope_proofs.push(json!({"actualOriginalScopeField":field,"actualProjectionWitness":proof}));}
  mapped.sort_by_key(Value::to_string);projected["scope"][field]=json!(mapped);
 }
projected.as_object_mut().map(|m|m.remove("actualOriginalSourceClauseDisplay"));let target=Atom{predicate:PREDICATE.into(),arguments:vec![qualified[0].clone(),projected],negative:a.negative};target.validate(true)?;
 Ok(Some(Target{atom:target,predicates:qualified,proof:json!({"actualOriginalCanonicalSourceAtom":a,"actualCompleteSourceLexicalSenseInventoryWitness":source_inventory_proof,"actualIndependentlyRevalidatedSourceRoleOrientation":original_role_evidence,"actualQualifiedTargetPredicateAlternatives":witnesses,"actualOriginalIndependentlyPreservedTargetRoles":role_proofs,"actualOriginalLanguage":source,"actualTargetLanguage":s.language,"actualCompletePolarityTenseAndNonlexicalScopePreserved":true,"actualRecursiveContentScopeProjection":true,"actualIndependentModifierAndNestedClauseProjectionWitnesses":scope_proofs,"actualFullTargetMeaningStillRequiresIndependentGrammarReplay":true,"actualNoWholeOriginalTargetSentenceRequired":true,"worldFactsAsserted":false})}))
}
