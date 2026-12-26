//! Resolve a revision inquiry's named scope against actual historical
//! propositions. A nominalized relation can identify a previous predicate
//! through original inflection/lexical evidence; generic discourse nouns
//! are not specific referents. Do not select unrelated history merely
//! because the owner used a possessive or demonstrative.
use super::*;
fn terms(v:&str)->BTreeSet<String>{v.split(|c:char|!c.is_alphabetic()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect()}
fn actual_defs(bank:&mut control_language_structure::lexical_knowledge::Bank,ids:&BTreeSet<String>,cancel:&AtomicBool)->Result<BTreeMap<String,BTreeSet<String>>,String>{
 let mut out=BTreeMap::new();for id in ids.iter().take(24){if cancel.load(Ordering::Acquire){break;}let Some(row)=bank.original_concept(id,cancel)?else{continue;};let mut words=BTreeSet::new();for field in ["definition","members"]{words.extend(row["originalSynset"][field].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(terms));}out.insert(id.clone(),words);}Ok(out)
}
pub(super) fn qualify(s:&Interaction,record:&Value,w:&Value,bank:&mut control_language_structure::lexical_knowledge::Bank,cancel:&AtomicBool)->Result<Value,String>{
 let mut predicates=BTreeSet::new();let mut participants=BTreeSet::new();let mut predicate_ids=BTreeSet::new();let mut explicit_owner_participant=false;
 for change in record["changes"].as_array().into_iter().flatten(){
  for a in std::iter::once(&change["priorAtom"]).chain(change["replacementAtoms"].as_array().into_iter().flatten()).filter_map(atom){
   predicates.insert(a.predicate.clone());for v in a.arguments.iter().filter_map(Value::as_str){participants.extend(terms(v));explicit_owner_participant|=v.split_whitespace().next().is_some_and(|x|matches!(x,"our"|"my"));}
   if !a.predicate.contains(':'){predicate_ids.extend(bank.original_candidates(&a.predicate,"v",cancel)?.into_keys());}
  }
 }
 let mut generic_ids=BTreeSet::new();for t in ["policy","rule","plan","arrangement","procedure","practice","process","condition","decision","situation","detail","thing","issue","matter","circumstance","topic","goal","objective","requirement","relationship","change"]{generic_ids.extend(bank.original_candidates(t,"n",cancel)?.into_keys());}
 let source_defs=actual_defs(bank,&predicate_ids,cancel)?;let mut exact=vec![];let mut lexical=vec![];let mut generic=vec![];let mut unmatched=vec![];
 for n in w["sourceReferences"].as_array().into_iter().flatten(){
  let forms=n["forms"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
  let ids=n["synsets"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
  let direct_predicate=forms.intersection(&predicates).cloned().collect::<Vec<_>>();let direct_participant=forms.intersection(&participants).cloned().collect::<Vec<_>>();
  if !direct_predicate.is_empty()||!direct_participant.is_empty(){exact.push(json!({"originalReference":n,"exactPriorPredicateForms":direct_predicate,"exactPriorParticipantTerms":direct_participant,"sourceScopeNotLexicalIdentity":true}));continue;}
  let shared=ids.intersection(&predicate_ids).cloned().collect::<Vec<_>>();
  if !shared.is_empty(){lexical.push(json!({"originalReference":n,"exactSharedOriginalPredicateSynsets":shared,"sourceLexicalTopicAffinityOnly":true}));continue;}
  let definitions=actual_defs(bank,&ids,cancel)?;let mut evidence=vec![];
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
 Ok(json!({"record":record,"exactOriginalRelationOrParticipantMentions":exact,"lexicalTopicProposals":lexical,"genericDiscourseReferences":generic,"unmatchedSpecificReferences":unmatched,"sourceOwnerPerspectiveAligned":owner_reference&&explicit_owner_participant,"originalSourceNotCurrentWorldIdentity":true,"currentInquiryOriginalSource":s.source}))
}
