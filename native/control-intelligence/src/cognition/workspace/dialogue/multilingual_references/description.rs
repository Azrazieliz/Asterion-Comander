//! Compositional nominal descriptions over actual source roles, exact
//! source-language concept labels and witnessed present membership. A
//! description is a conjunction of independently scoped restrictions; a
//! lexicalized whole phrase remains a separate reading. No absent property,
//! ambiguous source word or missing lexical proof becomes a new entity fact.
use super::*;

fn label(language:&str,kind:&str,lemma:&str)->String{if language=="en"{if kind=="class"{format!("a {lemma}")}else{lemma.into()}}else{format!("{language}:{kind}:{lemma}")}}
fn label_parts(value:&str,kind:&str)->Option<(String,String)>{
 if let Some((l,w))=value.split_once(if kind=="class"{":class:"}else{":property:"}){if matches!(l,"fr"|"de"|"ja")&&!w.is_empty(){return Some((l.into(),w.into()));}return None;}
 if value.contains(':'){return None;}if kind=="class"{let Some((a,w))=value.split_once(' ')else{return None;};if matches!(a,"a"|"an")&&!w.is_empty(){return Some(("en".into(),w.into()));}return None;}
 if value.split_whitespace().count()==1&&value.chars().all(|c|c.is_alphabetic()||c=='-'){Some(("en".into(),value.into()))}else{None}
}
fn forms(model:&control_language_structure::StructureModel,node:&Value)->BTreeSet<String>{
 let text=node["surface"].as_str().unwrap_or("").to_lowercase();
 let mut out=BTreeSet::from([text.clone()]);
 if let Some(space)=&model.semantic{out.extend(space.lemmas(&text));}
 // Original FR grammar profiles are already verified at the term site.
 // Predicted lexical surface is retained if no source lemma inventory exists.
 out.retain(|v|!v.is_empty());out
}
fn requirement(language:&str,kind:&str,forms:&BTreeSet<String>,node:&Value)->Value{
 json!({"kind":kind,"language":language,"sourceLemmas":forms,"actualSourceLabelAlternatives":forms.iter().map(|w|label(language,kind,w)).collect::<Vec<_>>(),"actualOriginalSourceOccurrence":node})
}
/// Original attached adjective restrictions are admitted compositionally only
/// where independent original lexical concepts carry an attribute relation.
/// A bare dependency amod does not establish intersectivity (e.g. temporal,
/// modal, relational or intensional adjective readings). A full lexicalized
/// phrase with every source component is a separate alternative.
pub(super) fn acquire(s:&Interaction,pack:&control_language_structure::multilingual_pack::Pack,nodes:&[Value],head:&Value,marker:&Value,ids:&BTreeSet<u64>,text:&str,span:&Value,c:Option<&AtomicBool>)->Option<Value>{
 let lang=pack.model.language.as_str();let hid=head["id"].as_u64()?;let mid=marker["id"].as_u64()?;let heads=forms(&pack.model,head);
 if heads.is_empty(){return None;}
 let mut readings=vec![json!({"actualDescriptionRestrictions":[requirement(lang,"class",&heads,head)],"reading":"source-head-class","completeOriginalDescriptionCoverage":ids.len()==2})];
 if ids.len()>2{
  let modifiers=nodes.iter().filter(|n|n["id"].as_u64().is_some_and(|id|ids.contains(&id)&&id!=hid&&id!=mid)).collect::<Vec<_>>();
  let mut restrictions=vec![requirement(lang,"class",&heads,head)];
  let mut compositional=!modifiers.is_empty();let mut independent_lexical=Vec::new();
  let mut bank=c.map(|_|control_language_structure::interlingual_bank::Bank::new(s.meaning_memory_grant/2));
  for n in &modifiers{
   if n["head"].as_u64()!=Some(hid)||n["relation"]!="amod"||n["partOfSpeech"]!="ADJ"{compositional=false;break;}
   let fs=forms(&pack.model,n);if fs.is_empty(){compositional=false;break;}
   let (Some(cancel),Some(bank))=(c,bank.as_mut())else{compositional=false;break;};
   let mut attested=BTreeSet::new();let mut receipts=vec![];
   for lemma in &fs{
    let Ok(inventory)=bank.source_lemma_evidence(lang,lemma,Some("ADJ"),cancel)else{continue;};
    if !inventory["originalUnmappedSourceSenseRows"].as_array().is_some_and(Vec::is_empty){continue;}
    let Ok(senses)=bank.english_senses(lang,lemma,Some("ADJ"),cancel)else{continue;};
    if senses.is_empty()||senses.iter().any(|r|r["englishOriginalConcept"]["originalSynset"]["attribute"].as_array().is_none_or(Vec::is_empty)){continue;}
    attested.insert(lemma.clone());receipts.push(json!({"originalLemma":lemma,"actualIndependentSourceAttributeSenses":senses,"actualOriginalSourceCoverage":inventory}));
   }
   if attested.is_empty(){compositional=false;break;}
   let mut r=requirement(lang,"property",&attested,n);r["actualSourceAttributeQualification"]=json!(receipts);independent_lexical.push(r.clone());restrictions.push(r);
  }
  if compositional{readings.push(json!({"reading":"source-attributed-intersective-description","actualDescriptionRestrictions":restrictions,"actualIndependentAttributeRoleWitnesses":independent_lexical,"completeOriginalDescriptionCoverage":true}));}
  // Preserve the complete original phrase independently of head+property
  // composition. Compounds, relational modifiers and polysemous adjective
  // readings may have lexicalized meaning not reducible to their parts.
  let mut members=nodes.iter().filter(|n|n["id"].as_u64().is_some_and(|i|ids.contains(&i)&&i!=mid)&&n["partOfSpeech"]!="PUNCT").collect::<Vec<_>>();
  members.sort_by_key(|n|n["byteSpan"][0].as_u64());
  let raw=members.iter().map(|n|n["surface"].as_str().map(str::to_lowercase)).collect::<Option<Vec<_>>>()?;
  let mut phrase_forms=BTreeSet::from([raw.join(" ")]);
  if let Some(index)=members.iter().position(|n|n["id"].as_u64()==Some(hid)){for lemma in &heads{let mut forms=raw.clone();forms[index]=lemma.clone();phrase_forms.insert(forms.join(" "));}}
  let mut original=vec![];
  if let (Some(cancel),Some(bank))=(c,bank.as_mut()){
   for lemma in &phrase_forms{if let Ok(rows)=bank.english_senses(lang,lemma,Some("NOUN"),cancel){if !rows.is_empty(){original.push(json!({"lemma":lemma,"sourceSenses":rows}));}}}
  }
  let mut phrase=requirement(lang,"class",&phrase_forms,head);phrase["actualWholePhraseSourceSenses"]=json!(original);phrase["actualOriginalPhraseComponents"]=json!(members);
  readings.push(json!({"reading":"source-whole-phrase-class","actualDescriptionRestrictions":[phrase],"completeOriginalDescriptionCoverage":true,"lexicalWholePhraseNotAssumedCompositional":true}));
 }
 let complete_readings=readings;
 Some(json!({"schema":"asterion.control.source-scoped-nominal-description/1","originalSource":s.source,"sourceTextSha256":asterion_store::persistence::hash(text.as_bytes()),"originalSourceSpan":span,"originalNominalHead":head,"originalDefiniteMarker":marker,"originalSourceLanguage":lang,"originalStructureRevision":pack.model.revision,"sourceFitSha256":pack.surface["fitSha256"],"actualOriginalTokenCoverage":ids,"actualCompetingDescriptionReadings":complete_readings,"actualUnresolvedCompositionalScope":ids.len()>2&&!compositional_reading(&complete_readings),"worldFactsAsserted":false}))
}
fn compositional_reading(rows:&[Value])->bool{rows.iter().any(|r|r["reading"]=="source-attributed-intersective-description")}
/// Match an actual stored source class/property label to one original
/// description restriction. Cross-language class inclusion is permitted only
/// as a directional source-backed membership implication; never equated
/// with identity. All senses must be covered by the exact target concept.
pub(super) fn concept_match(actual:&str,r:&Value,bank:&mut Option<control_language_structure::interlingual_bank::Bank>,work:&mut u64,c:Option<&AtomicBool>)->Result<Option<Value>,String>{
 let kind=r["kind"].as_str().ok_or("E_STATE: source description restriction kind")?;
 if r["actualSourceLabelAlternatives"].as_array().is_some_and(|rows|rows.iter().any(|v|v==actual)){
  return Ok(Some(json!({"actualOriginalClassOrPropertyLabel":actual,"actualExactSameSourceLabel":true,"actualCompleteRestrictionSupported":true})));
 }
 let Some((source_language,source_word))=label_parts(actual,kind)else{return Ok(None);};
 let Some(target_language)=r["language"].as_str()else{return Ok(None);};let (Some(bank),Some(cancel))=(bank.as_mut(),c)else{return Ok(None);};
 let mut candidates=vec![];
 for target_word in r["sourceLemmas"].as_array().into_iter().flatten().filter_map(Value::as_str){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source description interpretation".into());}
  if *work==0{return Err("E_RESOURCE: source nominal semantic alternatives remain".into());}
  *work-=1;
  let proof=if kind=="property"{bank.exact_property_identity(&source_language,&source_word,target_language,target_word,cancel)?}else{
   let n=usize::try_from((*work).max(1).min(32768)).unwrap_or(1);let p=bank.noun_entailment(&source_language,&source_word,target_language,target_word,n,n,cancel)?;
   *work=(*work).saturating_sub(p["sourceNodesTraversed"].as_u64().unwrap_or(0));p
  };
  let complete=if kind=="property"{proof["exactSameOriginalPropertyIdentity"]==true}else{proof["allOriginalSourceSensesCovered"]==true&&proof["targetOriginalSenseMappingComplete"]==true&&proof["targetMappedNounSenseCount"]==1&&proof["ancestrySearchComplete"]==true};
  let relevant=complete||if kind=="property"{proof["exactCommonTargetOriginalConcepts"].as_array().is_some_and(|v|!v.is_empty())}else{proof["mappedSourceSensesShareTargetAncestor"]==true||proof["originalAncestryPaths"].as_array().is_some_and(|rows|rows.iter().any(|v|v["originalPathsToTargetConcepts"].as_array().is_some_and(|v|!v.is_empty())))};
  if relevant{candidates.push(json!({"actualOriginalClassOrPropertyLabel":actual,"actualSourceTargetLemma":target_word,"actualOriginalLexicalConceptEvidence":proof,"actualCompleteRestrictionSupported":complete,"actualDirectionalClassMembershipOnly":kind=="class","sourceEntityIdentityNotEstablishedByLexicon":true}));}
 }
 if candidates.is_empty(){return Ok(None);}
 let qualified=candidates.iter().any(|v|v["actualCompleteRestrictionSupported"]==true);
 Ok(Some(json!({"actualOriginalClassOrPropertyLabel":actual,"actualOriginalCompetingConceptMappings":candidates,"actualCompleteRestrictionSupported":qualified,"sourceEntityIdentityNotEstablishedByLexicon":true})))
}

/// Shared evaluation over either exact present proof rows or original
/// earlier clause propositions. Preserve source evidence per restriction.
/// A lexical witness is not a proposition witness. Missing restrictions
/// never count as satisfied, nor do they refute a plausible referent.
pub(super) fn evaluate(descriptor:&Value,rows:&[(Atom,Value)],memory:u64,c:Option<&AtomicBool>)->Result<BTreeMap<String,Value>,String>{
 let mut bank=c.map(|_|control_language_structure::interlingual_bank::Bank::new(memory/2));
 let mut work=(memory/1024).max(1);let mut cache=BTreeMap::<(String,String),Option<Value>>::new();let mut by_entity=BTreeMap::<String,Vec<(&Atom,&Value)>>::new();
 for (a,w) in rows{if a.predicate=="be"&&a.arguments.len()==2{if let Some(entity)=a.arguments[0].as_str().filter(|v|!matches!(*v,"i"|"me"|"you"|"we"|"us"|"he"|"she"|"it"|"they"|"them")){by_entity.entry(entity.into()).or_default().push((a,w));}}}
 let mut out=BTreeMap::new();
 for (entity,facts) in by_entity{
  let mut interpretations=vec![];
  for reading in descriptor["actualCompetingDescriptionReadings"].as_array().into_iter().flatten(){
   let mut conditions=vec![];let mut class_supported=false;let mut contradicted=false;
   for restriction in reading["actualDescriptionRestrictions"].as_array().into_iter().flatten(){
    let key=restriction.to_string();let mut qualified=vec![];let mut possible=vec![];let mut opposite=vec![];
    for (a,w) in &facts{
     if c.is_some_and(|c|c.load(Ordering::Acquire)){return Err("E_CANCELLED: native source description membership".into());}
     let Some(actual)=a.arguments[1].as_str()else{continue;};let ck=(actual.to_owned(),key.clone());
     if !cache.contains_key(&ck){let value=concept_match(actual,restriction,&mut bank,&mut work,c)?;cache.insert(ck.clone(),value);}
     let Some(mapping)=cache.get(&ck).and_then(|v|v.as_ref())else{continue;};
     let exact_label=mapping["actualExactSameSourceLabel"]==true;
     // Negative class membership cannot refute a broader target from a
     // negative narrower class. Only an exact class label or independently
     // qualified same property identity is a contrary description witness.
     if a.negative{if exact_label||restriction["kind"]=="property"&&mapping["actualCompleteRestrictionSupported"]==true{opposite.push(json!({"atom":a,"witness":w,"mapping":mapping}));}continue;}
     let value=json!({"atom":a,"witness":w,"mapping":mapping});
     if mapping["actualCompleteRestrictionSupported"]==true{qualified.push(value);}else{possible.push(value);}
    }
    let status=if !opposite.is_empty()&&!qualified.is_empty(){"conflicting"}else if !opposite.is_empty()&&possible.is_empty(){"refuted"}else if !qualified.is_empty(){"supported"}else if !possible.is_empty(){"possible"}else{"unknown"};
    if restriction["kind"]=="class"&&matches!(status,"supported"|"possible"|"conflicting"){class_supported=true;}
    contradicted|=status=="refuted";
    conditions.push(json!({"actualOriginalRestriction":restriction,"state":status,"actualQualifiedMembershipWitnesses":qualified,"actualPossibleMappingWitnesses":possible,"actualContraryMembershipWitnesses":opposite}));
   }
   if !class_supported||contradicted{continue;}
   let qualified=reading["completeOriginalDescriptionCoverage"]==true&&!conditions.is_empty()&&conditions.iter().all(|r|r["state"]=="supported");
   interpretations.push(json!({"actualOriginalDescriptionReading":reading,"actualDescriptionConditions":conditions,"actualAllRestrictionsSupported":qualified,"actualUnresolvedScopeOrMembership":!qualified}));
  }
  if interpretations.is_empty(){continue;}
  let qualified=interpretations.iter().any(|r|r["actualAllRestrictionsSupported"]==true);
  out.insert(entity,json!({"actualCompetingSourceDescriptionBindings":interpretations,"actualCompleteDescriptionSupported":qualified,"actualSourceIdentityRequiresConfirmation":!qualified,"actualMembershipNotAssertedByDescription":true}));
 }
 Ok(out)
}
pub(super) fn all_witnesses(binding:&Value)->Vec<Value>{
 let mut out=vec![];for role in binding["actualCompetingSourceDescriptionBindings"].as_array().into_iter().flatten(){
  for condition in role["actualDescriptionConditions"].as_array().into_iter().flatten(){
   for r in condition["actualQualifiedMembershipWitnesses"].as_array().into_iter().flatten().chain(condition["actualPossibleMappingWitnesses"].as_array().into_iter().flatten()){
    let w=&r["witness"];if !out.contains(w){out.push(w.clone());}
   }
  }
 }out
}
