//! Resolve a revision inquiry's named scope against actual historical
//! propositions. A nominalized relation can identify a previous predicate
//! through original inflection/lexical evidence; generic discourse nouns
//! are not specific referents. Do not select unrelated history merely
//! because the owner used a possessive or demonstrative.
use super::*;
fn terms(v:&str)->BTreeSet<String>{v.split(|c:char|!c.is_alphabetic()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect()}
#[derive(Default)]
pub(super) struct TopicIndex{definitions:BTreeMap<String,BTreeSet<String>>,predicates:BTreeMap<String,BTreeSet<String>>,generic:Option<BTreeSet<String>>}
impl TopicIndex{
 fn actual_defs(&mut self,bank:&mut control_language_structure::lexical_knowledge::Bank,ids:&BTreeSet<String>,cancel:&AtomicBool)->Result<BTreeMap<String,BTreeSet<String>>,String>{
  let mut out=BTreeMap::new();for id in ids{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source revision topic definitions".into());}if !self.definitions.contains_key(id){let mut words=BTreeSet::new();if let Some(row)=bank.original_concept(id,cancel)?{for field in ["definition","members"]{words.extend(row["originalSynset"][field].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(terms));}}self.definitions.insert(id.clone(),words);}out.insert(id.clone(),self.definitions[id].clone());}Ok(out)
 }
 fn predicate_ids(&mut self,predicate:&str,bank:&mut control_language_structure::lexical_knowledge::Bank,inter:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<BTreeSet<String>,String>{
  if let Some(v)=self.predicates.get(predicate){return Ok(v.clone());}
  let ids:BTreeSet<String>=if let Some((language,lemma))=predicate.split_once(':').filter(|(l,w)|matches!(*l,"fr"|"de"|"ja")&&!w.contains(':')){inter.english_senses(language,lemma,Some("VERB"),cancel)?.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect()}else if !predicate.contains(':'){bank.original_candidates(predicate,"v",cancel)?.into_keys().collect()}else{BTreeSet::new()};self.predicates.insert(predicate.into(),ids.clone());Ok(ids)
 }
}
pub(super) fn qualify(s:&Interaction,record:&Value,w:&Value,bank:&mut control_language_structure::lexical_knowledge::Bank,inter:&mut control_language_structure::interlingual_bank::Bank,index:&mut TopicIndex,cancel:&AtomicBool)->Result<Value,String>{
 let mut predicates=BTreeSet::new();let mut participants=BTreeSet::new();let mut predicate_ids=BTreeSet::new();let mut explicit_owner_participant=false;
 for change in record["changes"].as_array().into_iter().flatten(){
  for a in std::iter::once(&change["priorAtom"]).chain(change["replacementAtoms"].as_array().into_iter().flatten()).filter_map(atom){
   predicates.insert(a.predicate.clone());if let Some((language,lemma))=a.predicate.split_once(':').filter(|(l,w)|matches!(*l,"fr"|"de"|"ja")&&!w.contains(':')){let _=language;predicates.insert(lemma.into());}for v in a.arguments.iter().filter_map(Value::as_str){participants.extend(terms(v));explicit_owner_participant|=v.split_whitespace().next().is_some_and(|x|matches!(x,"our"|"my"));}
   predicate_ids.extend(index.predicate_ids(&a.predicate,bank,inter,cancel)?);
  }
 }
 let local=&record["actualOwnerRoleCorrection"];if local["targetRevalidated"]==true{
  let batch=local["target"]["batchTargets"].as_array().cloned().unwrap_or_else(||vec![local["target"].clone()]);for row in batch{
   if local["ownerConfirmedReading"]!=true&&row["actualOwnerConfirmedCorrectionChoice"]!=true&&row["sourceDisjointValidated"]!=true&&!row["contextualExactRepair"].is_object(){continue;}
   if let Some(a)=atom(&row["sourceLexicalMapping"]["originalForeignAtom"]){for label in a.arguments.iter().filter_map(Value::as_str){participants.extend(terms(label));}predicate_ids.extend(index.predicate_ids(&a.predicate,bank,inter,cancel)?);}
  }
 }
 let historical=&record["reviewedHistoricalCorrectionReplay"];if historical["conditionalCorrectionOnly"]==true&&historical["actualAdjacentOriginalMessageIndexesRevalidated"]==true{for row in historical["changes"].as_array().into_iter().flatten(){let source=&row["exactSourceRoleWitness"];if source["onlyLocalMeaningAlignment"]==true&&source["uniqueRetainedReferentTuple"]==true{if let Some(a)=atom(&source["originalCurrentAtom"]){for label in a.arguments.iter().filter_map(Value::as_str){participants.extend(terms(label));}predicate_ids.extend(index.predicate_ids(&a.predicate,bank,inter,cancel)?);}}}}
 let generic_ids=if let Some(v)=&index.generic{v.clone()}else{let mut generic_ids=BTreeSet::new();for t in ["policy","rule","plan","arrangement","procedure","practice","process","condition","decision","situation","detail","thing","issue","matter","circumstance","topic","goal","objective","requirement","relationship","change"]{generic_ids.extend(bank.original_candidates(t,"n",cancel)?.into_keys());}index.generic=Some(generic_ids.clone());generic_ids};
 let source_defs=index.actual_defs(bank,&predicate_ids,cancel)?;let mut exact=vec![];let mut lexical=vec![];let mut generic=vec![];let mut unmatched=vec![];
 for n in w["sourceReferences"].as_array().into_iter().flatten(){
  let forms=n["forms"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
  let ids=n["synsets"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
  let direct_predicate=forms.intersection(&predicates).cloned().collect::<Vec<_>>();let direct_participant=forms.intersection(&participants).cloned().collect::<Vec<_>>();
  if !direct_predicate.is_empty()||!direct_participant.is_empty(){exact.push(json!({"originalReference":n,"exactPriorPredicateForms":direct_predicate,"exactPriorParticipantTerms":direct_participant,"sourceScopeNotLexicalIdentity":true}));continue;}
  let shared=ids.intersection(&predicate_ids).cloned().collect::<Vec<_>>();
  if !shared.is_empty(){lexical.push(json!({"originalReference":n,"exactSharedOriginalPredicateSynsets":shared,"sourceLexicalTopicAffinityOnly":true}));continue;}
  let definitions=index.actual_defs(bank,&ids,cancel)?;let mut evidence=vec![];
  for(id,words)in &definitions{
   // A nominalized activity can reference a predicate through its original
   // dictionary definition or original member. Merely sharing a generic
   // category is deliberately insufficient.
   let explicit=words.intersection(&predicates).cloned().collect::<Vec<_>>();
   if !explicit.is_empty(){evidence.push(json!({"originalMentionSynset":id,"originalMentionDefinitionContainsPriorPredicate":explicit}));}
   else{for(pid,def)in &source_defs{let literal=forms.intersection(def).cloned().collect::<Vec<_>>();if !literal.is_empty(){evidence.push(json!({"originalPriorPredicateSynset":pid,"originalPriorDefinitionContainsMentionForm":literal}));}}}
  }
  if !evidence.is_empty(){lexical.push(json!({"originalReference":n,"actualOriginalDictionaryCrossRoleEvidence":evidence,"nominalActivityReferenceProposalOnly":true}));continue;}
  let generic_shared=ids.intersection(&generic_ids).cloned().collect::<Vec<_>>();
  if !generic_shared.is_empty(){generic.push(json!({"originalReference":n,"originalGenericDiscourseConceptSynsets":generic_shared,"notSpecificEarlierSubject":true}));continue;}
  // Exact original content terms in earlier source text provide contextual
  // evidence, not a world identity. Only source records with that term can
  // answer the named scope; do not silently consume a new noun.
  let previous=record["originalPriorSourceTexts"].as_array().into_iter().flatten().filter_map(|v|v["originalText"].as_str()).chain(record["originalCorrectionText"].as_str()).flat_map(terms).collect::<BTreeSet<_>>();
  let text_match=forms.intersection(&previous).cloned().collect::<Vec<_>>();
  if !text_match.is_empty(){lexical.push(json!({"originalReference":n,"exactEarlierOriginalSourceWords":text_match,"actualOriginalSourceTopicAffinity":true}));continue;}
  unmatched.push(n.clone());
 }
 let owner_reference=w["originalSourceGraph"]["tokens"].as_array().into_iter().flatten().any(|n|n["tag"].as_str().is_some_and(|t|t.contains("Poss=Yes")&&t.contains("Person=1"))||matches!(n["surface"].as_str(),Some("our"|"my"|"Our"|"My")));
 // A record can contain independent correction arms. Original exact
 // relation/participant references and qualified predicate concept links
 // select only the matching change scopes where such evidence exists.
 let specific=exact.iter().chain(&lexical).filter_map(|r|r.get("originalReference")).collect::<Vec<_>>();
 let mut selected=vec![];
 for (ordinal,change)in record["changes"].as_array().into_iter().flatten().enumerate(){let mut words=BTreeSet::new();let mut senses=BTreeSet::new();for a in std::iter::once(&change["priorAtom"]).chain(change["replacementAtoms"].as_array().into_iter().flatten()).filter_map(atom){
  words.insert(a.predicate.clone());if let Some((_,lemma))=a.predicate.split_once(':'){words.insert(lemma.into());}for label in a.arguments.iter().filter_map(Value::as_str){words.extend(terms(label));}senses.extend(index.predicate_ids(&a.predicate,bank,inter,cancel)?);
 }
 if specific.iter().any(|r|r["forms"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|v|words.contains(v))||r["synsets"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|v|senses.contains(v))){selected.push(ordinal);}
 }
 let scope_selected=if selected.is_empty(){Value::Null}else{json!(selected)};
 Ok(json!({"record":record,"actualSelectedOriginalChangeOrdinals":scope_selected,"exactOriginalRelationOrParticipantMentions":exact,"lexicalTopicProposals":lexical,"genericDiscourseReferences":generic,"unmatchedSpecificReferences":unmatched,"sourceOwnerPerspectiveAligned":owner_reference&&explicit_owner_participant,"originalSourceNotCurrentWorldIdentity":true,"currentInquiryOriginalSource":s.source}))
}
