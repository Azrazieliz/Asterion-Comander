//! Shared source-bound entity-reference candidates. Source roles, grammatical
//! agreement and actual proof roots are retained independently. A deictic
//! mention does not create a new person/group or establish grammatical gender
//! as a world fact, and an older topic is not automatic authority.
use super::*;
#[path="referent_context/source_occurrences.rs"]pub(super) mod source_occurrences;
#[path="referent_context/role_context.rs"]pub(in crate::cognition::workspace) mod role_context;
#[derive(Clone)]pub(super) struct Profile{pub language:String,pub form:String,pub numbers:BTreeSet<String>,pub gender:Option<String>,pub slot:usize,pub span:Value,pub source_morphology:Value}
fn source_span(s:&Interaction,local:&Value)->Option<(u64,u64)>{let a=local[0].as_u64()?;let b=local[1].as_u64()?;if a>=b||s.text.get(a as usize..b as usize).is_none(){return None;}Some((s.source_text_origin_offset.checked_add(a)?,s.source_text_origin_offset.checked_add(b)?))}
pub(super) fn occurrence_key(s:&Interaction,p:&Profile)->Option<String>{let(a,b)=source_span(s,&p.span)?;let local=p.span[0].as_u64()?as usize..p.span[1].as_u64()?as usize;if s.text.get(local)?.to_lowercase()!=p.form{return None;}let digest=digest("control.original-reference-occurrence",&json!([s.source,a,b,p.slot,p.language,p.form])).ok()?;Some(format!("source-pronoun:{digest}"))}
fn exact_witnesses(s:&Interaction,atom:&Atom,recorded:&Value)->Vec<Value>{let opposite=atom.opposite();if s.knowledge.live_relation_beliefs(&atom.predicate,atom.arguments.len(),s.time).any(|b|b.atom==opposite&&!b.epistemic.conditional()){return vec![];}let mut out=vec![];for b in s.knowledge.live_relation_beliefs(&atom.predicate,atom.arguments.len(),s.time).filter(|b|b.atom==*atom&&!b.epistemic.conditional()){let row=json!({"atom":b.atom,"id":b.id,"sources":b.sources});if recorded.as_array().is_some_and(|v|v.iter().any(|r|r["id"]==b.id&&r["atom"]==json!(b.atom)&&r["sources"]==json!(b.sources)))||recorded.is_null(){out.push(row);}}out}
pub(super) fn entity_mentions(a:&Atom)->Vec<(usize,&str)>{
 // An event's time, grammatical-form label and source sentence are not
 // antecedent entities. Preserve actual role slots for source arguments.
 if a.predicate=="event_argument"{
  let Some(role)=a.arguments.get(1).and_then(Value::as_str)else{return vec![];};let slot=match role{"subject"=>0,"object"=>1,"indirect-object"=>2,"location"=>3,r if r.starts_with("oblique:")=>3,_=>return vec![]};
  return a.arguments.get(2).and_then(Value::as_str).filter(|n|!matches!(*n,"i"|"me"|"you"|"we"|"us"|"he"|"him"|"she"|"her"|"it"|"they"|"them")).map(|n|vec![(slot,n)]).unwrap_or_default();
 }
 if a.predicate=="source_scoped_predication"{let mut roles=a.arguments.get(1).and_then(|f|f["roles"].as_array()).into_iter().flatten().filter_map(|r|{let role=r["role"].as_str()?;let slot=match role{"subject"=>0,"object"=>1,"indirect-object"=>2,r if r.starts_with("oblique:")||r.starts_with("location:")=>3,_=>return None};let operand=&r["operand"];if !matches!(operand["mode"].as_str(),Some("named-entity"|"source-resolved-entity"|"exact-entity")){return None;}let n=operand["term"].as_str()?;(!matches!(n,"i"|"me"|"you"|"we"|"us"|"he"|"him"|"she"|"her"|"it"|"they"|"them")).then_some((slot,n))}).collect::<Vec<_>>();
  // An explicitly named entity inside attributed nested content remains
  // a discourse mention of that exact source proposition, never an
  // independently established nested event or an inferred identity.
  if let Some(frame)=a.arguments.get(1){let mut pending=frame["scope"]["mandatoryEmbeddedClauseScopes"].as_array().into_iter().flatten().filter_map(|row|row.get("actualEmbeddedSourceScope")).collect::<Vec<_>>();while let Some(node)=pending.pop(){if node["partOfSpeech"]=="PROPN"&&node["children"].as_array().is_some_and(|v|v.iter().all(|n|matches!(n["relation"].as_str(),Some("case"|"mark"|"punct")))){let slot=match node["relation"].as_str().and_then(|r|r.split(':').next()){Some("nsubj")=>Some(0),Some("obj")=>Some(1),Some("iobj")=>Some(2),Some("obl")=>Some(3),_=>None};if let Some((slot,name))=slot.zip(node["lexicalIdentity"]["alternatives"].as_array().filter(|v|v.len()==1).and_then(|v|v[0].as_str())){if !roles.contains(&(slot,name)){roles.push((slot,name));}}}pending.extend(node["children"].as_array().into_iter().flatten());}}
  return roles;
 }
 if a.predicate.starts_with("event_"){return vec![];}
 a.arguments.iter().enumerate().filter(|(i,_)|a.predicate!="be"||*i==0).filter_map(|(i,v)|v.as_str().filter(|n|!matches!(*n,"i"|"me"|"you"|"we"|"us"|"he"|"him"|"she"|"her"|"it"|"they"|"them")).map(|n|(i,n))).collect()
}
pub(super) fn agreement(s:&Interaction,p:&Profile,entity:&str,live:&[Value])->Option<Value>{let mut numbers=BTreeSet::new();let mut genders=BTreeSet::new();let mut witness=vec![];for r in live.iter().filter(|r|r["participant"]["entity"]==entity){let source_language=r["originalSourceLanguage"].as_str().unwrap_or("en");if source_language!=p.language{continue;}let tag=r["participant"]["sourceHeadTag"].as_str().unwrap_or("");let source=multilingual_references::retained_role_morphology(s,&r["participant"],source_language);let number=multilingual_references::qualified_feature(source.as_ref(),tag,"Number");let gender=multilingual_references::qualified_feature(source.as_ref(),tag,"Gender");if let Some(n)=number{if matches!(n.as_str(),"Sing"|"Plur"){numbers.insert(n);}}if let Some(g)=gender{genders.insert(g);}if !tag.is_empty()||source.is_some(){witness.push(r.clone());}}
 // Explicit native grammatical-feature facts, when present, are stronger
 // than inferred name/gender stereotypes. Lexical gender in another
 // language is not a gender predicate over this canonical entity.
 for b in s.knowledge.live_relation_beliefs("grammatical_number",2,s.time).filter(|b|!b.atom.negative&&b.atom.arguments.first().and_then(Value::as_str)==Some(entity)){if s.knowledge.live_relation_beliefs("grammatical_number",2,s.time).any(|q|q.atom==b.atom.opposite()){continue;}match b.atom.arguments.get(1).and_then(Value::as_str){Some("singular")=>{numbers.insert("Sing".into());},Some("plural")=>{numbers.insert("Plur".into());},_=>{}}}
 // Conflicting source features remain unknown, not a basis for excluding
 // a candidate. Only a clear contrary agreement independently removes it.
 if numbers.len()==1&&!p.numbers.is_empty()&&numbers.is_disjoint(&p.numbers){return None;}if genders.len()==1&&p.gender.as_ref().is_some_and(|g|!genders.contains(g)){return None;}
 Some(json!({"actualSameLanguageSourceNumbers":numbers,"actualSameLanguageSourceGenders":genders,"requestedSourceNumbers":p.numbers,"requestedSourceGender":p.gender,"exactNumberAgreement":numbers.len()==1&&!p.numbers.is_empty()&&!numbers.is_disjoint(&p.numbers),"exactGenderAgreement":genders.len()==1&&p.gender.as_ref().is_some_and(|g|genders.contains(g)),"actualSourceFeatureWitnesses":witness,"unknownFeatureNotContrary":true,"grammaticalGenderNotWorldIdentity":true}))}
fn insert(out:&mut BTreeMap<String,Value>,entity:&str,source:&str,span:&Value,atom:&Atom,witnesses:Vec<Value>,slot:usize,p:&Profile,s:&Interaction,live:&[Value],memo:&mut BTreeMap<String,Option<Value>>){if !memo.contains_key(entity){memo.insert(entity.into(),agreement(s,p,entity,live));}let Some(features)=memo.get(entity).and_then(|v|v.as_ref())else{return;};let row=out.entry(entity.to_owned()).or_insert_with(||json!({"entity":entity,"utteranceSource":source,"sourceRoots":[source],"actualOriginalAntecedentSpan":span,"mentionWitnesses":[],"classWitnesses":[],"actualAntecedentAtoms":[],"sameGrammaticalSlotAsPrior":false,"actualSourceAgreement":features,"currentProofRevalidated":true,"referenceIdentityNotEstablishedByMorphology":true}));if slot==p.slot{row["sameGrammaticalSlotAsPrior"]=json!(true);}let roots=witnesses.iter().flat_map(|w|w["sources"].as_array().into_iter().flatten().cloned()).collect::<Vec<_>>();let source_roots=row["sourceRoots"].as_array_mut().unwrap();for root in roots{if !source_roots.contains(&root){source_roots.push(root);}}let retained=row["mentionWitnesses"].as_array_mut().unwrap();for v in witnesses{if !retained.contains(&v){retained.push(v);}}row["actualOccurrenceOnlyReference"]=json!(false);row["currentProofRevalidated"]=json!(true);let atoms=row["actualAntecedentAtoms"].as_array_mut().unwrap();let value=json!(atom);if !atoms.contains(&value){atoms.push(value);}}
fn insert_occurrence(out:&mut BTreeMap<String,Value>,occurrence:&Value,p:&Profile,s:&Interaction,live:&[Value],memo:&mut BTreeMap<String,Option<Value>>){
 let(Some(entity),Some(source),Some(slot))=(occurrence["entity"].as_str(),occurrence["actualOriginalSource"].as_str(),occurrence["slot"].as_u64().and_then(|v|usize::try_from(v).ok()))else{return;};if !memo.contains_key(entity){memo.insert(entity.into(),agreement(s,p,entity,live));}let Some(features)=memo.get(entity).and_then(|v|v.as_ref())else{return;};
 let row=out.entry(entity.to_owned()).or_insert_with(||json!({"entity":entity,"utteranceSource":source,"sourceRoots":[],"actualOriginalAntecedentSpan":occurrence["actualOriginalRoleSpan"],"mentionWitnesses":[],"classWitnesses":[],"actualAntecedentAtoms":[],"sameGrammaticalSlotAsPrior":false,"actualSourceAgreement":features,"currentProofRevalidated":false,"actualOccurrenceOnlyReference":true,"referenceIdentityNotEstablishedByMorphology":true}));if slot==p.slot&&occurrence["actualOriginalRoleOccurrence"]["actualSourceLiteralOccurrenceRoleNotIndependentlyLocalized"]!=true{row["sameGrammaticalSlotAsPrior"]=json!(true);}
 let roots=row["sourceRoots"].as_array_mut().unwrap();for root in occurrence["sourceRoots"].as_array().into_iter().flatten(){if !roots.contains(root){roots.push(root.clone());}}
 let witnesses=row.as_object_mut().unwrap().entry("actualOriginalSourceOccurrenceWitnesses").or_insert_with(||json!([])).as_array_mut().unwrap();if !witnesses.contains(occurrence){witnesses.push(occurrence.clone());}let independent=witnesses.iter().any(|r|r["actualOriginalIndependentAdmittedMeaningOccurrence"]==true||r["actualReferenceRoleOccurrenceInvariantAcrossCompleteReadings"]==true);
 row["actualSourceOccurrenceReferenceRevalidated"]=json!(true);row["actualSourceOccurrenceNotWorldTruth"]=json!(true);row["actualReferenceRequiresExplicitChoice"]=json!(!independent&&row["mentionWitnesses"].as_array().is_none_or(|v|v.is_empty()));
 if occurrence["actualSourceMentionAtom"].is_object(){let atoms=row["actualAntecedentAtoms"].as_array_mut().unwrap();if !atoms.contains(&occurrence["actualSourceMentionAtom"]){atoms.push(occurrence["actualSourceMentionAtom"].clone());}}
}
/// The latest actual discourse source is a candidate cohort, not a scalar
/// recency rank. All independently grounded compatible participants in
/// that cohort survive (including role shifts). A prior source is searched
/// only if the nearer cohort supplies no compatible actual referent.
/// Extract an actual predicate context for an original pronominal role.
/// Lexical concept candidates are retrieval keys only: they can widen the
/// historical cohort but cannot establish participant identity, semantic
/// role equivalence, or a successful answer. Source morphology and exact
/// token attachment are required, so an unrelated verb in the same turn
/// is not mistaken for the pronoun's original relation.
pub(super) fn predicate_anchor(s:&Interaction,model:&control_language_structure::StructureModel,nodes:&[Value],target:u64,text:&str,memory:u64,c:Option<&AtomicBool>)->Option<Value>{
 let mention=nodes.iter().find(|n|n["id"].as_u64()==Some(target))?;
 if mention["partOfSpeech"]!="PRON"||!matches!(mention["relation"].as_str().and_then(|r|r.split(':').next()),Some("nsubj"|"obj"|"iobj"|"obl")){return None;}
 let parent=mention["head"].as_u64()?;let predicate=nodes.iter().find(|n|n["id"].as_u64()==Some(parent)&&n["partOfSpeech"]=="VERB")?;
 let exact=|n:&Value|n["byteSpan"][0].as_u64().zip(n["byteSpan"][1].as_u64()).is_some_and(|(a,b)|a<b&&text.get(a as usize..b as usize)==n["surface"].as_str());
 if !exact(mention)||!exact(predicate){return None;}let shift=if text==s.text{0}else{let mut spans=s.text.match_indices(text);let first=spans.next()?.0;if spans.next().is_some(){return None;}first};
 let absolute=|n:&Value|Some([s.source_text_origin_offset.checked_add((shift as u64).checked_add(n["byteSpan"][0].as_u64()?)?)?,s.source_text_origin_offset.checked_add((shift as u64).checked_add(n["byteSpan"][1].as_u64()?)?)?]);
 let forms=super::source_lexical_forms::token_forms(model,predicate,memory).ok()?;let lexical=model.semantic.as_ref()?.lemmas(predicate["surface"].as_str()?);
 let lemmas=lexical.into_iter().filter(|v|!v.is_empty()).collect::<BTreeSet<_>>();if lemmas.is_empty(){return None;}
 let language=model.language.as_str();let direct=lemmas.iter().map(|lemma|if language=="en"{lemma.clone()}else{format!("{language}:{lemma}")}).collect::<BTreeSet<_>>();
 let mut related=BTreeSet::<String>::new();let mut concepts=BTreeSet::<String>::new();let mut receipts=Vec::<Value>::new();let mut bridge_complete=true;
 let retained_languages=s.discourse["sourceRoleDiscourse"].as_array().into_iter().flatten().filter_map(|r|r["originalSourceLanguage"].as_str()).filter(|v|*v!=language&&matches!(*v,"en"|"fr"|"de"|"ja")).collect::<BTreeSet<_>>();
 if let Some(cancel)=c.filter(|_|!retained_languages.is_empty()&&memory>8<<20){
  let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/3);
  for lemma in &lemmas{
   if cancel.load(Ordering::Acquire){return None;}
   let observation=(||->Result<Option<(BTreeSet<String>,Value)>,String>{if language=="en"{let inv=english.original_candidates(lemma,"v",cancel)?;return Ok(Some((inv.keys().cloned().collect(),json!({"actualOriginalEnglishRelationSenseInventory":inv}))));}
    let original=inter.source_lemma_evidence(language,lemma,Some("VERB"),cancel)?;if original["originalUnmappedSourceSenseRows"].as_array().is_none_or(|v|!v.is_empty()){return Ok(None);}
    let mapped=original["mappedOriginalSourceSenseRows"].as_array().into_iter().flatten().flat_map(|r|r["englishSourceSynsets"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect::<BTreeSet<_>>();let independent=inter.english_senses(language,lemma,Some("VERB"),cancel)?;let ids=independent.iter().filter_map(|r|r["englishSourceSynset"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();if ids!=mapped||ids.is_empty(){return Ok(None);}Ok(Some((ids,json!({"actualOriginalRelationSenseInventory":original,"actualOriginalInterlingualRelationReceipts":independent}))))})();
   let (ids,receipt)=match observation{Ok(Some(v))=>v,_=>{bridge_complete=false;continue;}};let original_ids=ids.clone();
   // Keep all original senses and all attested target forms. Neither
   // target availability in the knowledge base nor query results rank
   // them. Ambiguous source senses merely widen retrieval.
   for id in ids{let Some(concept)=english.original_concept(&id,cancel).ok().flatten()else{bridge_complete=false;continue;};concepts.insert(id.clone());
    if retained_languages.contains("en"){for label in concept["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str){related.insert(label.replace('_'," "));}}
    let Some(ili)=concept["originalSynset"]["ili"].as_str()else{bridge_complete=false;continue;};
    for target_language in retained_languages.iter().copied().filter(|v|*v!="en"){
     match inter.target_sense_candidates(target_language,&id,ili,Some("VERB"),cancel){Ok(rows)=>{for row in rows{if let Some(form)=row["foreignLemma"].as_str(){related.insert(format!("{target_language}:{form}"));let pin=digest("control.reference-original-interlingual-target",&row).ok()?;receipts.push(json!({"actualOriginalTargetLanguage":target_language,"actualOriginalTargetLemma":form,"actualOriginalEnglishConcept":id,"actualOriginalInterlingualPackRevision":row["interlingualSourcePackRevision"],"actualExactOriginalTargetReceiptDigest":pin}));}}},Err(_)=>bridge_complete=false}
    }
   }let pin=digest("control.reference-original-source-relation-inventory",&receipt).ok()?;receipts.push(json!({"actualOriginalSourceLemma":lemma,"actualOriginalSourceLanguage":language,"actualExactOriginalSourceSenseInventoryDigest":pin,"actualOriginalSourceSenseIds":original_ids,"actualOriginalInterlingualPackStatus":control_language_structure::interlingual_bank::status().ok()}));
  }
 }else if !retained_languages.is_empty(){bridge_complete=false;}
 Some(json!({"actualCurrentPredicateScope":true,"actualOriginalSource":s.source,"actualOriginalSourceTextSha256":asterion_store::persistence::hash(text.as_bytes()),"actualOriginalPredicateSpan":absolute(predicate)?,"actualOriginalMentionSpan":absolute(mention)?,"actualOriginalPredicateToken":predicate,"actualOriginalPronominalRoleToken":mention,"actualOriginalStructureRevision":model.revision,"actualOriginalSourceLanguage":language,"actualOriginalPredicateLemmaEvidence":forms,"actualExactNativePredicateCandidates":direct,"actualIndependentLexicalRetrievalPredicateCandidates":related,"actualIndependentOriginalRelationConceptIds":concepts,"actualInterlingualRetrievalWitnesses":receipts,"actualCompleteLexicalRetrievalExpansion":bridge_complete,"actualLexicalOverlapOnlyAContextSelector":true,"actualNotAnswerSelected":true}))
}
fn merge_candidate(out:&mut BTreeMap<String,Value>,name:String,row:Value){let retained=out.entry(name).or_insert_with(||row.clone());let roots=retained["sourceRoots"].as_array_mut().unwrap();for root in row["sourceRoots"].as_array().into_iter().flatten(){if !roots.contains(root){roots.push(root.clone());}}let same=*retained==row;let independently_admitted=row["actualOriginalSourceOccurrenceWitnesses"].as_array().into_iter().flatten().any(|r|r["actualOriginalIndependentAdmittedMeaningOccurrence"]==true||r["actualReferenceRoleOccurrenceInvariantAcrossCompleteReadings"]==true)||row["mentionWitnesses"].as_array().is_some_and(|v|!v.is_empty());if independently_admitted&&retained["actualInterveningOriginalUnresolvedReferenceScopes"].as_array().is_none_or(|v|v.is_empty())&&retained["actualReferenceRequiresExplicitChoice"]==true{retained["actualAlternativeIndependentMentionAvailable"]=json!(true);}let refs=retained.as_object_mut().unwrap().entry("actualPriorSourceAlternatives").or_insert_with(||json!([])).as_array_mut().unwrap();if !refs.contains(&row)&&!same{refs.push(row);}}
pub(super) fn candidates(s:&Interaction,p:&Profile)->BTreeMap<String,Value>{candidates_with_cancel(s,p,None)}
pub(super) fn candidates_with_cancel(s:&Interaction,p:&Profile,cancel:Option<&AtomicBool>)->BTreeMap<String,Value>{
 if cancel.is_some_and(|c|c.load(Ordering::Acquire)){return BTreeMap::new();}
 let mut live=role_discourse::live_roles(s);let propositions=super::semantic_context::reference_propositions(s);
 let targeted=role_context::targeted_occurrences(s,p,cancel);
 for entries in propositions.original_mentions.by_source.values().chain(targeted.iter().flat_map(|v|v.by_source.values())){for occurrence in entries{if let Some(participant)=occurrence["actualOriginalRoleOccurrence"]["actualOriginalRoleFeatureWitness"].as_object(){let row=json!({"participant":participant,"ownerSource":occurrence["actualOriginalSource"],"originalSourceLanguage":occurrence["actualOriginalSourceLanguage"],"actualOriginalSourceRoleOccurrence":occurrence,"actualSourceRoleWitnesses":[],"actualFeatureWitnessOnlyNotWorldTruth":true});if !live.contains(&row){live.push(row);}}}}
 let members=super::variable_fact_memory::reference_members(s);let frames=s.discourse["groundedDiscourseHistory"].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut source_order=propositions.order.clone();let mut order_seen=source_order.iter().cloned().collect::<BTreeSet<_>>();let mut by_frame=BTreeMap::<String,Vec<&Value>>::new();let mut by_role=BTreeMap::<String,Vec<&Value>>::new();
 for f in frames{if let Some(src)=f["utteranceSource"].as_str().filter(|v|registered_utterance(v)){by_frame.entry(src.into()).or_default().push(f);if order_seen.insert(src.into()){source_order.push(src.into());}}}
 for r in &live{if let Some(src)=r["ownerSource"].as_str(){by_role.entry(src.into()).or_default().push(r);if order_seen.insert(src.into()){source_order.push(src.into());}}}
 if let Some(targeted)=targeted.as_ref(){let mut extra=targeted.by_source.iter().filter(|(source,_)|!order_seen.contains(*source)).map(|(source,rows)|(rows.iter().filter_map(|r|r["actualSourceTurnPosition"].as_u64()).max().unwrap_or(0),source.clone())).collect::<Vec<_>>();extra.sort_by_key(|(turn,_)|std::cmp::Reverse(*turn));for(_,source)in extra{if order_seen.insert(source.clone()){source_order.push(source);}}}
 let mut by_member=BTreeMap::<String,Vec<&Value>>::new();for row in &members{if let Some(src)=row["actualOriginalSource"].as_str(){by_member.entry(src.into()).or_default().push(row);if order_seen.insert(src.into()){source_order.push(src.into());}}}
 let adjacent=&s.discourse["actualCompoundAdjacentContext"];let adjacent_span=if adjacent["actualNoInterveningOriginalScope"]==true&&adjacent["actualOriginalSource"]==s.source&&adjacent["actualCurrentClauseOffset"].as_u64()==Some(s.source_text_origin_offset)&&adjacent["actualPriorClauseOrdinal"].as_u64().and_then(|v|v.checked_add(1))==adjacent["actualCurrentClauseOrdinal"].as_u64()&&adjacent["actualAdjacentOriginalSourceProofDigest"].as_str().is_some_and(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())){adjacent["actualPriorClauseSpan"][0].as_u64().zip(adjacent["actualPriorClauseSpan"][1].as_u64()).filter(|(a,b)|a<b&&*b<=s.source_text_origin_offset)}else{None};
 if adjacent_span.is_some(){source_order.retain(|source|source==&s.source);}
 let in_scope=|span:&Value|adjacent_span.is_none_or(|(a,b)|span[0].as_u64().zip(span[1].as_u64()).is_some_and(|(x,y)|a<=x&&x<y&&y<=b));
 let selectors=p.source_morphology["actualCurrentExplicitRoleOccurrences"].as_array().map(Vec::as_slice).unwrap_or(&[]);let anchors=selectors.iter().filter_map(|r|r["entity"].as_str()).collect::<BTreeSet<_>>();
 let current_relation=selectors.iter().find(|r|r["actualCurrentPredicateScope"]==true&&r["actualOriginalSource"]==s.source);
 let relation_matches=|a:&Atom|current_relation.is_some_and(|selector|{
  if a.predicate=="source_scoped_predication"{let Some(pred)=a.arguments.first()else{return false;};let key=pred["lemma"].as_str().zip(pred["language"].as_str()).map(|(lemma,lang)|if lang=="en"{lemma.to_owned()}else{format!("{lang}:{lemma}")});
   return key.as_ref().is_some_and(|k|selector["actualExactNativePredicateCandidates"].as_array().into_iter().flatten().chain(selector["actualIndependentLexicalRetrievalPredicateCandidates"].as_array().into_iter().flatten()).any(|v|v.as_str()==Some(k.as_str())))||pred["originalConceptIds"].as_array().into_iter().flatten().any(|id|selector["actualIndependentOriginalRelationConceptIds"].as_array().into_iter().flatten().any(|other|id==other));
  }
  selector["actualExactNativePredicateCandidates"].as_array().into_iter().flatten().chain(selector["actualIndependentLexicalRetrievalPredicateCandidates"].as_array().into_iter().flatten()).any(|v|v.as_str()==Some(a.predicate.as_str()))
 });
 let mut memo=BTreeMap::new();let mut nearest=None;let mut nearest_relation_supported=false;let mut anchored=BTreeMap::<String,Value>::new();let mut unresolved_intervening=Vec::<Value>::new();
 let role_context_available=targeted.is_some();let mut exact_role_context_candidates=BTreeMap::<String,Value>::new();let mut exact_role_context_matches=BTreeMap::<String,Vec<Value>>::new();
 for(position,source)in source_order.iter().enumerate(){if cancel.is_some_and(|c|c.load(Ordering::Acquire)){return BTreeMap::new();}let mut out=BTreeMap::new();let mut actual_anchors=BTreeSet::<String>::new();let mut actual_relation_witnesses=Vec::<Value>::new();
  let mut add=|a:&Atom,span:&Value,witnesses:Vec<Value>|{if witnesses.is_empty(){return;}if relation_matches(a)&&!entity_mentions(a).is_empty(){let relation=json!({"actualPriorRelationAtom":a,"actualPriorOriginalSourceSpan":span,"actualCurrentProofWitnesses":witnesses,"actualOriginalSource":source,"actualLexicalOverlapNotRoleEquivalence":true});if !actual_relation_witnesses.contains(&relation){actual_relation_witnesses.push(relation);}}
   let aliases=propositions.atom_aliases(a);let scoped=aliases.iter().filter(|r|r["actualOriginalOwnerRoleSpelling"].as_str().is_some_and(|alias|anchors.iter().any(|name|super::semantic_context::normalized(name)==super::semantic_context::normalized(alias)))).collect::<Vec<_>>();
   for alias in &scoped{if let Some(v)=alias["actualCanonicalParticipant"].as_str(){actual_anchors.insert(v.into());}}
   for(slot,name)in entity_mentions(a){if anchors.contains(name){actual_anchors.insert(name.to_owned());}insert(&mut out,name,source,span,a,witnesses.clone(),slot,p,s,&live,&mut memo);
    if let Some(row)=out.get_mut(name){for alias in &scoped{
     let refs=row.as_object_mut().unwrap().entry("actualCurrentScopedRoleAliasWitnesses").or_insert_with(||json!([])).as_array_mut().unwrap();if !refs.contains(alias){refs.push((**alias).clone());}
     let roots=row["sourceRoots"].as_array_mut().unwrap();for root in alias["sourceRoots"].as_array().into_iter().flatten(){if !roots.contains(root){roots.push(root.clone());}}
    }}
   }
  };
  for frame in by_frame.get(source).into_iter().flatten(){let span=&frame["originalUtteranceByteSpan"];if !in_scope(span){continue;}if source==&s.source&&span[1].as_u64().is_some_and(|end|end>s.source_text_origin_offset){continue;}for r in frame["atoms"].as_array().into_iter().flatten(){if let Ok(a)=decode::<Atom>(&r["atom"],"source reference antecedent"){let w=exact_witnesses(s,&a,&r["witnesses"]);add(&a,span,w);}}}
  for group in propositions.iter_source_groups(source){if group["actualRetainedVariableMembershipTuple"].is_string(){continue;}let span=&group["actualOriginalSourceSpan"];if !in_scope(span){continue;}if source==&s.source&&span[1].as_u64().is_some_and(|end|end>s.source_text_origin_offset){continue;}for claim in group["actualGroundedPropositions"].as_array().into_iter().flatten(){let Ok(a)=decode::<Atom>(&claim["atom"],"source proposition antecedent")else{continue;};let recorded=json!([{"id":claim["originalBeliefId"],"atom":claim["atom"],"sources":claim["sourceRoots"]}]);let w=exact_witnesses(s,&a,&recorded);add(&a,span,w);}}
  // Independently retained grammatical roles remain useful even when
  // document/answer graph extraction did not create an equivalent frame.
  for r in by_role.get(source).into_iter().flatten(){let Some(entity)=r["participant"]["entity"].as_str()else{continue;};let span=&r["participant"]["originalSourceSpan"];if !in_scope(span){continue;}if source==&s.source&&span[1].as_u64().is_some_and(|end|end>s.source_text_origin_offset){continue;}for w in r["actualSourceRoleWitnesses"].as_array().into_iter().flatten(){let Ok(a)=decode::<Atom>(&w["atom"],"source grammatical antecedent")else{continue;};if !entity_mentions(&a).iter().any(|(_,v)|*v==entity){continue;}let witnesses=exact_witnesses(s,&a,&Value::Null);add(&a,span,witnesses);}}
  drop(add);
  for member in by_member.get(source).into_iter().flatten(){
   let span=&member["actualOriginalSourceSpan"];if !in_scope(span)||source==&s.source&&span[1].as_u64().is_some_and(|end|end>s.source_text_origin_offset){continue;}
   let Some(entity)=member["entity"].as_str()else{continue;};let Some(slot)=member["slot"].as_u64().and_then(|v|usize::try_from(v).ok())else{continue;};
   let Ok(atom)=decode::<Atom>(&member["atom"],"actual complete query membership role")else{continue;};
   let proof=member["actualCompleteCurrentProofWitnesses"].as_array().into_iter().flatten().map(|w|json!({"id":w["id"],"atom":w["atom"],"sources":w["sources"]})).collect::<Vec<_>>();
   if proof.is_empty(){continue;}if anchors.contains(entity){actual_anchors.insert(entity.to_owned());}
   insert(&mut out,entity,source,span,&atom,proof,slot,p,s,&live,&mut memo);
   if let Some(row)=out.get_mut(entity){
    let refs=row.as_object_mut().unwrap().entry("actualVariableMembershipTupleWitnesses").or_insert_with(||json!([])).as_array_mut().unwrap();
    if !refs.contains(member){refs.push((*member).clone());}
   }
  }
  let mut mention_relations=vec![];
  for occurrence in propositions.original_mentions.by_source.get(source).into_iter().flatten(){let span=&occurrence["actualOriginalRoleSpan"];if !in_scope(span)||source==&s.source&&span[1].as_u64().is_some_and(|end|end>s.source_text_origin_offset){continue;}
   let Some(entity)=occurrence["entity"].as_str()else{continue;};if anchors.contains(entity){actual_anchors.insert(entity.to_owned());}
   insert_occurrence(&mut out,occurrence,p,s,&live,&mut memo);

   if let Ok(atom)=decode::<Atom>(&occurrence["actualSourceMentionAtom"],"actual retained original mention relation"){if relation_matches(&atom)&&!mention_relations.contains(occurrence){mention_relations.push(occurrence.clone());}}
  }
  if let Some(targeted)=targeted.as_ref(){
   for occurrence in targeted.by_source.get(source).into_iter().flatten(){
    let span=&occurrence["actualOriginalRoleSpan"];if !in_scope(span)||source==&s.source&&span[1].as_u64().is_some_and(|end|end>s.source_text_origin_offset){continue;}
    let Some(entity)=occurrence["entity"].as_str()else{continue;};insert_occurrence(&mut out,occurrence,p,s,&live,&mut memo);
    if out.contains_key(entity){if let Some(proof)=role_context::original_match(s,p,occurrence){let proofs=exact_role_context_matches.entry(entity.to_owned()).or_default();if !proofs.contains(&proof){proofs.push(proof);}}}
   }
  }
  if let Some(rows)=propositions.original_mentions.unresolved.get(source){for barrier in rows{if in_scope(&barrier["actualOriginalSourceSpan"])&&(source!=&s.source||barrier["actualOriginalSourceSpan"][1].as_u64().is_some_and(|end|end<=s.source_text_origin_offset))&&!unresolved_intervening.contains(barrier){unresolved_intervening.push(barrier.clone());}}}
  if propositions.original_mentions.actual_resource_deferred_sources.contains(source){let barrier=json!({"actualOriginalSource":source,"actualOriginalSourceMentionProjectionDeferred":true,"actualInterveningOriginalScopeNotAnEstablishedReferent":true});if !unresolved_intervening.contains(&barrier){unresolved_intervening.push(barrier);}}
  if out.is_empty(){continue;}let relation_supported=!actual_relation_witnesses.is_empty()||!mention_relations.is_empty();for row in out.values_mut(){row["actualSourceCohortPosition"]=json!(position);row["actualCurrentExplicitRoleAlignment"]=json!(actual_anchors);row["actualSourceCohortNotAnswerSelected"]=json!(true);if relation_supported{row["actualCurrentPredicateContextRetrieval"]=json!({"actualCurrentOriginalRelationSelector":current_relation,"actualOriginalPriorRelationWitnesses":actual_relation_witnesses,"actualOriginalPriorMentionRelationWitnesses":mention_relations,"actualCohortContextOnlyNotIdentityProof":true,"actualMentionRelationNotFactualProof":true});let roots=row["sourceRoots"].as_array_mut().unwrap();for root in actual_relation_witnesses.iter().flat_map(|r|r["actualCurrentProofWitnesses"].as_array().into_iter().flatten()).flat_map(|w|w["sources"].as_array().into_iter().flatten()){if !roots.contains(root){roots.push(root.clone());}}for root in mention_relations.iter().flat_map(|r|r["sourceRoots"].as_array().into_iter().flatten()){if !roots.contains(root){roots.push(root.clone());}}}
   if !unresolved_intervening.is_empty(){row["actualInterveningOriginalUnresolvedReferenceScopes"]=json!(unresolved_intervening);row["actualReferenceRequiresExplicitChoice"]=json!(true);}}
  if role_context_available{for(name,row)in &out{if exact_role_context_matches.get(name).is_some_and(|proofs|proofs.iter().any(|r|r["actualOriginalAntecedentOccurrence"]["actualOriginalSource"]==source.as_str())){merge_candidate(&mut exact_role_context_candidates,name.clone(),row.clone());}}}
  if nearest.is_none(){nearest_relation_supported=relation_supported;nearest=Some(out.clone());if !role_context_available&&anchors.is_empty()&&(current_relation.is_none()||nearest_relation_supported||adjacent_span.is_some()){return out;}}
  if !anchors.is_empty()&&!actual_anchors.is_empty()||current_relation.is_some()&&!nearest_relation_supported&&relation_supported{for(name,row)in out{merge_candidate(&mut anchored,name,row);}}

 }
 // Exact current role anchors can retrieve an older compatible source
 // cohort, but do not alone prove who is referred to. A competing nearer
 // cohort remains an explicit alternative instead of being suppressed.
 if let Some(mut out)=nearest{
  for(name,row)in anchored{merge_candidate(&mut out,name,row);}
  for(name,row)in exact_role_context_candidates{merge_candidate(&mut out,name,row);}
  // Prior cohort recency, source relation overlap, and current proof
  // availability are distinct. Only a fully searched original source
  // role occurrence portfolio can resolve contextual continuity.
  if let Some(targeted)=targeted.as_ref(){role_context::attach_unique(s,p,&mut out,&exact_role_context_matches,targeted);}
  return out;
 }
 if adjacent_span.is_some(){return BTreeMap::new();}let mut contextual=BTreeMap::new();for(name,mut row)in intent_context::active_reference_candidates(s){if let Some(features)=agreement(s,p,&name,&live){row["actualSourceAgreement"]=features;row["referenceOnly"]=json!(true);row["conditionNotAnObservation"]=json!(true);if !unresolved_intervening.is_empty(){row["actualInterveningOriginalUnresolvedReferenceScopes"]=json!(unresolved_intervening);row["actualReferenceRequiresExplicitChoice"]=json!(true);}contextual.insert(name,row);}}contextual
}

pub(super) fn resolve(s:&Interaction,p:&Profile)->Result<Value,Value>{resolve_with_cancel(s,p,None)}
pub(super) fn resolve_with_cancel(s:&Interaction,p:&Profile,cancel:Option<&AtomicBool>)->Result<Value,Value>{let key=occurrence_key(s,p).unwrap_or_else(||format!("source-pronoun-unlocated:{}",p.slot));let mut candidates=candidates_with_cancel(s,p,cancel);let selected=s.discourse["namedReferences"][&key]["value"].as_str();let explicit_choice=selected.is_some_and(|v|candidates.contains_key(v));let contextual=role_context::context_choice(&candidates);if candidates.len()==1&&candidates.values().next().is_some_and(|r|r["actualReferenceRequiresExplicitChoice"]!=true)||explicit_choice||contextual.is_some(){let (_entity,mut row)=if let Some(name)=selected.filter(|v|candidates.contains_key(*v)){(name.to_owned(),candidates.remove(name).unwrap())}else if let Some(name)=contextual{let row=candidates.remove(&name).unwrap();(name,row)}else{candidates.into_iter().next().unwrap()};row["actualOwnerConfirmedSourceOccurrenceReference"]=json!(explicit_choice);row["referenceExpression"]=json!(p.form);row["originalMentionSpan"]=p.span.clone();row["actualOccurrenceIdentity"]=json!(key);row["sourceMorphology"]=p.source_morphology.clone();row["actualRequestedSourceNumbers"]=json!(p.numbers);row["actualRequestedSourceGender"]=json!(p.gender);row["pragmaticReadingNotFactualIdentity"]=json!(true);return Ok(row);}
 Err(json!({"kind":"reference-resolution","mention":key,"slot":p.slot,"surface":p.form,"options":candidates.keys().collect::<Vec<_>>(),"sourceWitnesses":candidates,"originalMentionSpan":p.span,"sourceMorphology":p.source_morphology,"actualRequestedSourceNumbers":p.numbers,"actualRequestedSourceGender":p.gender,"actualCompatibleAntecedentsPreserved":true,"groupIdentityNotInvented":true}))}

/// Revalidate the exact source referent before a delayed owner correction
/// or clarified interpretation can replace a fact. No older receipt itself
/// confers authority; a selected participant must still have its actual
/// live source identity or the same retained project reference.
fn description_receipt_live(s:&Interaction,entity:&str,row:&Value)->bool{
 let binding=&row["actualSourceDescriptionBinding"];if !binding.is_object(){return false;}
 let witness_live=|r:&Value|{let w=&r["witness"];let Ok(atom)=decode::<Atom>(&w["atom"],"source description original membership proof")else{return false;};atom.predicate=="be"&&atom.arguments[0].as_str()==Some(entity)&&!atom.negative&&!exact_witnesses(s,&atom,&json!([w])).is_empty()};
 let lexical_revision=control_language_structure::interlingual_bank::status().ok().and_then(|v|v["revision"].as_str().map(str::to_owned));
 let mapping_live=|r:&Value|{let m=&r["mapping"];if m["actualExactSameSourceLabel"]==true{return true;}m["actualOriginalCompetingConceptMappings"].as_array().is_some_and(|v|v.iter().any(|r|r["actualOriginalLexicalConceptEvidence"]["interlingualSourcePackRevision"].as_str()==lexical_revision.as_deref()&&lexical_revision.is_some()))};
 let mut possible=false;for reading in binding["actualCompetingSourceDescriptionBindings"].as_array().into_iter().flatten(){
  let mut complete=reading["actualAllRestrictionsSupported"]==true;let mut class=false;
  for condition in reading["actualDescriptionConditions"].as_array().into_iter().flatten(){
   let support=condition["actualQualifiedMembershipWitnesses"].as_array().into_iter().flatten().any(|v|witness_live(v)&&mapping_live(v));
   let tentative=condition["actualPossibleMappingWitnesses"].as_array().into_iter().flatten().any(|v|witness_live(v)&&mapping_live(v));
   if condition["actualOriginalRestriction"]["kind"]=="class"&&(support||tentative){class=true;}complete&=support&&condition["state"]=="supported";
  }
  if complete&&class{return true;}possible|=class;
 }
 row["actualAutomaticReferenceQualified"]!=true&&possible
}
pub(super) fn receipt_live(s:&Interaction,row:&Value)->bool{if !role_context::receipt_live(s,row){return false;}if row["actualReferenceRequiresExplicitChoice"]==true&&row["actualOwnerConfirmedSourceOccurrenceReference"]!=true||!super::semantic_context::scoped_alias_receipt_live(s,row)||!super::variable_fact_memory::reference_live(s,row){return false;}
 // The contextual selection reopens its own exact named source
 // occurrences and native role mapping; it need not depend on the
 // unrelated proposition that happened to be the nearest candidate.
 if row["actualSourceRoleContextSelection"].is_object(){return true;}
 let context=&row["actualCurrentPredicateContextRetrieval"];if context.is_object(){let witnesses=context["actualOriginalPriorRelationWitnesses"].as_array();if !witnesses.is_some_and(|rows|rows.iter().any(|r|decode::<Atom>(&r["actualPriorRelationAtom"],"actual retained reference predicate context").ok().is_some_and(|a|!exact_witnesses(s,&a,&r["actualCurrentProofWitnesses"]).is_empty())))&&!context["actualOriginalPriorMentionRelationWitnesses"].as_array().is_some_and(|rows|rows.iter().any(|r|super::semantic_context::reference_propositions(s).original_mention_available(r))){return false;}}let Some(entity)=row["entity"].as_str()else{return false;};if row["referenceOnly"]==true{return intent_context::active_reference_candidates(s).get(entity).is_some_and(|r|r["intentIdentity"]==row["intentIdentity"]&&r["sourceRoots"]==row["sourceRoots"]);}if row["actualSourceDescriptionBinding"].is_object(){return description_receipt_live(s,entity,row);}
 let index=super::semantic_context::reference_propositions(s);if row["actualOriginalSourceOccurrenceWitnesses"].as_array().is_some_and(|rows|rows.iter().any(|r|r["entity"]==entity&&index.original_mention_available(r)&&(r["actualOriginalIndependentAdmittedMeaningOccurrence"]==true||r["actualReferenceRoleOccurrenceInvariantAcrossCompleteReadings"]==true||row["actualOwnerConfirmedSourceOccurrenceReference"]==true))){return true;}
 row["mentionWitnesses"].as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().any(|w|{let Ok(a)=decode::<Atom>(&w["atom"],"retained exact referent proof")else{return false;};entity_mentions(&a).iter().any(|(_,v)|*v==entity)&&!exact_witnesses(s,&a,&json!([w])).is_empty()}))}
pub(super) fn correction_references_live(s:&Interaction,meaning:&Value)->bool{for row in meaning["sourcePragmaticRoleReferences"].as_array().into_iter().flatten(){if row["actualOccurrenceIdentity"].is_string()&&!receipt_live(s,row){return false;}}for row in meaning["multilingualDiscourseReferences"].as_array().into_iter().flatten(){if row["participantDeixis"]==true{continue;}if row["actualSourceOccurrenceIdentity"].is_string()&&(!receipt_live(s,&row["evidence"])||row["evidence"]["actualSourceDescriptionBinding"].is_object()&&row["evidence"]["actualAutomaticReferenceQualified"]!=true&&row["evidence"]["actualOwnerConfirmedDescriptionReference"]!=true){return false;}}true}
