//! Persistent conceptual discourse using exact original lexical ontology.
//! Distinguish a class description, a type, a component, an example and
//! lexical entailment/cause. No lexical relation creates a world fact.
use super::*;
const FIELD:&str="sourceConceptConversation";
const SCHEMA:&str="asterion.control.source-concept-conversation/1";
fn normal(v:&str)->String{v.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn source_pin(v:&Value)->Result<String,String>{let mut r=v.clone();r.as_object_mut().map(|m|m.remove("digest"));digest("control.source-concept-discourse",&r)}
fn seal(mut v:Value)->Result<Value,String>{v["digest"]=json!(source_pin(&v)?);Ok(v)}
fn field(s:&Interaction)->&'static str{if super::super::meaning_context::ephemeral_elysium_context(s).is_some(){"sourceLiveConceptConversation"}else{FIELD}}
fn valid(s:&Interaction,v:&Value)->bool{
 if v["schema"]!=SCHEMA||v["digest"].as_str()!=source_pin(v).ok().as_deref()||v["sourceConceptsNotWorldFacts"]!=true{return false;}
 if v["sourceSenseSelected"]==true&&(!v["actualOwnerSelectedOriginalSenseContext"].is_object()||!super::super::meaning_context::retained_frontier_choice_still_live(s,&v["actualOwnerSelectedOriginalSenseContext"])){return false;}
 let Some(source)=v["originalSource"].as_str()else{return false;};if let Some(lease)=super::super::meaning_context::ephemeral_elysium_context(s){return v["actualEphemeralConceptContextOnly"]==true&&v["actualOriginalConceptPacketLease"]==lease&&v["actualConceptProjectIdentity"]==json!(super::super::meaning_context::project_identity(s))&&!registered_utterance(source)&&turn_synthesis::live_expression_source(s,source);}
 v["actualEphemeralConceptContextOnly"]!=true&&registered_utterance(source)
}
fn pin_scope(s:&Interaction,mut r:Value)->Result<Value,String>{if let Some(lease)=super::super::meaning_context::ephemeral_elysium_context(s){r["actualEphemeralConceptContextOnly"]=json!(true);r["actualOriginalConceptPacketLease"]=json!(lease);}seal(r)}
fn rows(s:&Interaction)->Vec<Value>{s.discourse[field(s)].as_array().into_iter().flatten().filter(|r|valid(s,r)).cloned().collect()}
fn source_ids(record:&Value)->Vec<String>{
 record["sourceSenseCandidates"].as_array().into_iter().flatten().filter_map(|r|{
  // Current concept inventory carries the actual original concept file
  // pin directly, including foreign ILI and source forms. Earlier
  // records used the original lexical lookup wrapper.
  if let Some(id)=r["synset"].as_str(){
   let concept=&r["originalConcept"];if concept["synset"]==id&&concept["sourceRoot"]==control_language_structure::lexical_knowledge::SOURCE_ROOT&&concept["originalSynsetFileSha256"].is_string()&&r["actualOriginalLexicalMembershipWitnesses"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|w|w["synset"]==id)){return Some(id.to_owned());}return None;
  }
  let source=&r["sourceSense"];source["lexicalSense"]["synset"].as_str().filter(|_|source["sourceRoot"]==control_language_structure::lexical_knowledge::SOURCE_ROOT&&source["originalSynsetFileSha256"].is_string()).map(str::to_owned)
 }).collect::<BTreeSet<_>>().into_iter().collect()
}
fn selected_context(s:&Interaction)->Option<Value>{
 let certificate=s.meaning.get("actualOwnerSelectedOriginalSenseContinuation").filter(|v|v.is_object()).or_else(||s.answers.get("actualOwnerSelectedOriginalSenseContext").filter(|v|v.is_object()))?;
 if certificate["actualChoiceSource"]!=s.source||certificate["actualChoiceTextSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||!super::super::meaning_context::retained_frontier_choice_still_live(s,certificate){return None;}
 let source=certificate["actualOriginalSource"].as_str()?;let term=certificate["actualOriginalSourceForm"].as_str()?.to_owned();let id=certificate["actualSelectedOriginalSense"].as_str()?;
 if certificate["actualOriginalLexicalSource"]["sourceRoot"]!=control_language_structure::lexical_knowledge::SOURCE_ROOT||certificate["actualOriginalLexicalSource"]["originalSynset"]!=id||!certificate["actualOriginalLexicalSource"]["originalSynsetFileSha256"].is_string(){return None;}
 let scope_hash=digest("control.exact-owner-selected-concept-occurrence",&json!([source,certificate["actualOriginalSourceSha256"],certificate["actualOriginalPredicateSpan"],certificate["actualConfirmedExpression"]])).ok()?;
 Some(json!({"schema":SCHEMA,"originalSource":source,"actualConceptProjectIdentity":super::super::meaning_context::project_identity(s),"actualConceptSourceLanguage":certificate["actualOriginalSourceLanguage"],"sourceTerm":term,"sourceTermWitness":{"actualSourceOccurrenceIdentity":scope_hash,"originalText":certificate["actualOriginalSourceForm"],"sourceSpan":certificate["actualOriginalPredicateSpan"],"actualOriginalSourceTextSha256":certificate["actualOriginalSourceSha256"],"actualOriginalSourceOriginOffset":certificate["actualOriginalSourceOriginOffset"]},"originalSenseIds":[id],"actualOwnerSelectedOriginalSenseContext":certificate,"sourceSenseSelected":true,"actualOriginalSelectedSenseScopeComplete":true,"actualOriginalUnselectedSenseInventoryNotPromoted":true,"actualNoGlobalLexicalMeaningEstablished":true,"sourceConceptsNotWorldFacts":true,"lastReferenceSource":s.source}))
}
pub(super) fn observe(s:&mut Interaction)->Result<(),String>{
 if s.phase!="done"||!turn_synthesis::live_expression_source(s,&s.source){return Ok(());}
 let source=s.answers["conceptualConversation"].as_object().map(|_|&s.answers["conceptualConversation"]).or_else(||s.answers["conceptualFallback"].as_object().map(|_|&s.answers["conceptualFallback"]));
 let catalog=field(s);let mut records=rows(s);let prior_count=records.len();
 if let Some(selected)=selected_context(s){let selected=pin_scope(s,selected)?;records.retain(|r|r["sourceTermWitness"]["actualSourceOccurrenceIdentity"]!=selected["sourceTermWitness"]["actualSourceOccurrenceIdentity"]);records.insert(0,selected);}

 if s.answers["status"]=="source-lexical-topic"&&s.meaning["topicReferenceEvidence"]["actualTopicIsLexicalConceptNotEntity"]==true&&s.meaning["actualNativeTopicInquiry"]["actualOriginalSource"]==s.source&&s.meaning["actualNativeTopicInquiry"]["actualOriginalSourceTextSha256"]==asterion_store::persistence::hash(s.text.as_bytes()){
  let evidence=&s.meaning["topicReferenceEvidence"];let candidates=evidence["actualWholeOriginalTopicLexicalConceptCandidates"].as_array().map(Vec::as_slice).unwrap_or(&[]);let ids=candidates.iter().filter(|r|r["actualSourceConceptNotEntityIdentity"]==true&&r["actualOriginalSourceConcept"]["sourceRoot"]==control_language_structure::lexical_knowledge::SOURCE_ROOT&&r["actualOriginalSourceConcept"]["originalSynsetFileSha256"].is_string()).filter_map(|r|r["actualOriginalSourceConcept"]["synset"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();if !ids.is_empty()&&ids.len()==candidates.len(){let concept=pin_scope(s,json!({"schema":SCHEMA,"originalSource":s.source,"actualConceptProjectIdentity":super::super::meaning_context::project_identity(s),"actualConceptSourceLanguage":s.meaning["actualNativeTopicInquiry"]["actualOriginalSourceLanguage"],"sourceTerm":s.meaning["topic"],"sourceTermWitness":s.meaning["actualNativeTopicInquiry"],"originalSenseIds":ids,"originalPartOfSpeech":"NOUN","sourceSenseSelected":false,"sourceConceptsNotWorldFacts":true,"actualOriginalLexicalTopicScopePreserved":true,"actualOriginalSenseInventoryComplete":evidence["actualOriginalSenseInventoryComplete"],"lastReferenceSource":s.source}))?;records.retain(|r|r["sourceTerm"]!=concept["sourceTerm"]||r["originalSource"]!=concept["originalSource"]);records.insert(0,concept);}
 }
 if let Some(record)=source.filter(|r|r["originalSource"]==s.source&&r["originalUtterance"]==s.text){
  let mut concepts=vec![];for c in record["concepts"].as_array().into_iter().flatten(){
   let term=&c["originalTerm"];let Some((a,b))=term["sourceSpan"][0].as_u64().zip(term["sourceSpan"][1].as_u64())else{continue;};if s.text.get(a as usize..b as usize)!=term["originalText"].as_str(){continue;}
   let label=term["nominalLookupText"].as_str().unwrap_or("");let language=record["actualOriginalSourceLanguage"].as_str().unwrap_or(&s.language);
   if let Some(owner)=c["actualExactOwnerDefinedConcept"].as_object(){let Some(current)=source_lexeme_context::prior_definition(s,label)else{continue;};if current.as_object()!=Some(owner)||current["language"].as_str().unwrap_or("en")!=language{continue;}concepts.push(pin_scope(s,json!({"schema":SCHEMA,"originalSource":s.source,"actualConceptProjectIdentity":super::super::meaning_context::project_identity(s),"actualConceptSourceLanguage":language,"sourceTerm":label,"sourceTermWitness":term,"originalSenseIds":[],"actualExactRetainedOwnerDefinition":current,"originalPartOfSpeech":term["headPartOfSpeech"],"sourceSenseSelected":false,"sourceConceptsNotWorldFacts":true,"lastReferenceSource":s.source}))?);continue;}
   let ids=source_ids(c);let candidates=c["sourceSenseCandidates"].as_array().map(Vec::as_slice).unwrap_or(&[]);let whole=c["actualWholeOriginalNominalRepresented"]==true||candidates.iter().all(|r|r["wholeOriginalNominal"]==true);if ids.is_empty()||!whole||ids.len()!=candidates.len(){continue;}
   let complete=c["actualOriginalSenseInventoryComplete"]==true&&record["actualUnresolvedOriginalConceptualObligations"].as_array().is_none_or(|rows|!rows.iter().any(|r|r["actualOriginalTerm"]==*term));
   concepts.push(pin_scope(s,json!({"schema":SCHEMA,"originalSource":s.source,"actualConceptProjectIdentity":super::super::meaning_context::project_identity(s),"actualConceptSourceLanguage":language,"sourceTerm":label,"sourceTermWitness":term,"originalSenseIds":ids,"originalPartOfSpeech":term["headPartOfSpeech"],"actualOriginalSenseInventoryComplete":complete,"actualOriginalSourceConceptInventoryDigest":digest("control.source-concept-inventory",c)?,"actualOriginalContextCategoryEvidenceNotRetainedAsFact":true,"sourceSenseSelected":false,"sourceConceptsNotWorldFacts":true,"lastReferenceSource":s.source}))?);
  }for c in concepts{records.retain(|r|r["sourceTerm"]!=c["sourceTerm"]||r["originalSource"]!=c["originalSource"]||r["sourceTermWitness"]["sourceSpan"]!=c["sourceTermWitness"]["sourceSpan"]||r["sourceSenseSelected"]==true);records.insert(0,c);}
 }

 if let Some(selected)=s.meaning["selectedSourceConcepts"].as_array(){let mut active=vec![];for id in selected{if let Some(mut r)=records.iter().find(|r|r["digest"]==id["digest"]).cloned(){records.retain(|v|v["digest"]!=r["digest"]);r["lastReferenceSource"]=json!(s.source);active.push(seal(r)?);}}active.append(&mut records);records=active;}
 // The source concept ledger is a contextual knowledge carrier, not a
 // rolling last-N example list. Keep old authorized senses if admitting
 // another would exceed the actual current semantic resource grant.
 let memory=s.meaning_memory_grant;let current=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8);let old=crate::cognition::workspace::serialized_extent(&s.discourse[catalog])?.saturating_mul(8);let required=current.saturating_sub(old).saturating_add(crate::cognition::workspace::serialized_extent(&records)?.saturating_mul(8));if memory>0&&required>memory{s.answers["actualSourceConceptContextRetentionDeferred"]=json!({"actualRequiredMemoryBytes":required,"actualPriorConceptRowsPreserved":prior_count,"actualPriorConceptSerializedBytes":old/8,"actualSourceConceptNotWorldFact":true});return Ok(());}
 if !records.is_empty(){if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[catalog]=json!(records);}Ok(())
}
const OPS:[(&str,&[(&str,&str)]);5]=[
 ("components",&[("part","n"),("component","n"),("constituent","n"),("composition","n"),("consist","v"),("contain","v")]),
 ("types",&[("type","n"),("kind","n"),("category","n"),("subtype","n"),("example","n"),("instance","n"),("subclass","n")]),
 ("mechanism",&[("mechanism","n"),("process","n"),("function","n"),("operate","v"),("work","v"),("function","v"),("purpose","n")]),
 ("consequences",&[("cause","v"),("cause","n"),("effect","n"),("consequence","n"),("entail","v"),("result","n")]),
 ("detail",&[("explain","v"),("elaborate","v"),("detail","n"),("clarify","v"),("description","n"),("describe","v")])];
fn witnessed_operation(s:&Interaction,graph:&Value,model:&control_language_structure::StructureModel,language:&str,bank:&mut control_language_structure::lexical_knowledge::Bank,inter:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(None);};let Some(root)=nodes.iter().find(|n|n["head"]==0).and_then(|n|n["id"].as_u64())else{return Ok(None);};
 // An inquiry operator does not satisfy every predicate in a compound
 // request. Leave coordinated, embedded, hypothetical and negative scopes
 // to the common ordinary semantic process rather than answering one part.
 if nodes.iter().any(|n|{let rel=n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("");let tag=n["tag"].as_str().unwrap_or("");tag.contains("Polarity=Neg")||tag.contains("Mood=Cnd")||matches!(rel,"advcl"|"ccomp"|"xcomp"|"acl"|"conj"|"parataxis")}){return Ok(None);}
 let question=s.text.trim_end().ends_with(['?','？'])||nodes.iter().any(|n|n["tag"].as_str().is_some_and(|v|v.contains("PronType=Int")));
 let imperative=nodes.iter().find(|n|n["id"]==root).is_some_and(|n|n["partOfSpeech"]=="VERB"&&n["tag"].as_str().is_some_and(|t|t.contains("Mood=Imp"))||n["partOfSpeech"]=="VERB"&&!nodes.iter().any(|n|n["head"]==root&&n["relation"]=="nsubj"));
 if !question&&!imperative{return Ok(None);}
 let mut anchors=BTreeMap::new();for(kind,terms)in OPS{let mut a=BTreeSet::new();for(w,p)in terms{a.extend(bank.original_candidates(w,p,cancel)?.into_keys());}anchors.insert(kind,a);}
 let mut ops=BTreeMap::<String,Value>::new();let mut deictic=false;let mut mentions=vec![];let mut possessive=false;
 for n in nodes{
  let pos=n["partOfSpeech"].as_str().unwrap_or("");let tag=n["tag"].as_str().unwrap_or("");let raw=n["surface"].as_str().unwrap_or("");let rel=n["relation"].as_str().unwrap_or("");
  deictic|=tag.contains("PronType=Dem")||pos=="PRON"&&tag.contains("Person=3")||language=="en"&&matches!(raw.to_lowercase().as_str(),"it"|"this"|"that"|"them"|"those");
  possessive|=tag.contains("Poss=Yes")&&tag.contains("Person=1")||language=="en"&&matches!(raw.to_lowercase().as_str(),"my"|"our");
  let part=match pos{"NOUN"=>"n","VERB"=>"v","ADJ"=>"a","ADV"=>"r","PROPN"=>{mentions.push(json!({"surface":raw,"sourceSpan":n["byteSpan"],"forms":[raw.to_lowercase()]}));continue;},_=>continue};
  let mut forms=BTreeSet::from([raw.to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(raw));}
  let mut generic=false;for form in &forms{let senses=if language=="en"{bank.original_candidates(form,part,cancel)?.into_keys().collect::<BTreeSet<_>>()}else{inter.english_senses(language,form,Some(pos),cancel)?.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect()};
   for(k,a)in &anchors{let overlap=senses.intersection(a).cloned().collect::<Vec<_>>();if overlap.is_empty(){continue;}generic=true;
    if n["id"]==root||n["head"]==root&&matches!(rel,"obj"|"nsubj"|"obl"|"advmod"|"amod"){ops.insert((*k).into(),json!({"originalSourceLemma":form,"sourceSpan":n["byteSpan"],"originalOperationSynsets":overlap}));}
   }
  }
  if !generic&&matches!(pos,"NOUN"|"PROPN"){mentions.push(json!({"surface":raw,"sourceSpan":n["byteSpan"],"forms":forms}));}
 }
 // Specific conceptual relation takes precedence over generic explanation,
 // but two competing specific operations require clarification elsewhere.
 if ops.len()>1{ops.remove("detail");}if ops.len()!=1||possessive{return Ok(None);}
 let (operation,witness)=ops.into_iter().next().unwrap();
 Ok(Some(json!({"operation":operation,"lexicalOperationWitness":witness,"sourceMentions":mentions,"deictic":deictic,"originalLanguage":language,"originalStructure":graph,"originalSourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,graph,&Value::Null).unwrap_or(Value::Null)})))
}
/// Extract a whole nominal from the already inspected original source graph.
/// Each candidate consumes its attached modifiers rather than interpreting
/// a token within a compound as an independent concept. Unknown relation
/// scopes are left to ordinary cognition, not satisfied by a head match.
fn nominal_mentions(s:&Interaction,graph:&Value,model:&control_language_structure::StructureModel,memory:u64)->Result<Vec<Value>,String>{
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(vec![]);};let mut out=vec![];
 for head in nodes.iter().filter(|n|n["partOfSpeech"]=="NOUN"){
  let Some(hid)=head["id"].as_u64()else{continue;};
  // A dependent compound/adjective is not another independently requested
  // subject. Other nested nominal roles can only contribute if their
  // complete enclosing scope is understood by the outer request.
  if head["relation"].as_str().is_some_and(|r|matches!(r.split(':').next().unwrap_or(""),"compound"|"flat"|"fixed"|"nmod")){continue;}
  let mut agenda=vec![hid];let mut used=BTreeSet::new();let mut words=vec![];let mut reference_markers=vec![];let mut valid=true;
  while let Some(id)=agenda.pop(){if !used.insert(id){valid=false;break;}let Some(n)=nodes.iter().find(|n|n["id"]==id)else{valid=false;break;};
   let Some((a,b))=n["byteSpan"][0].as_u64().zip(n["byteSpan"][1].as_u64()).and_then(|(a,b)|Some((usize::try_from(a).ok()?,usize::try_from(b).ok()?)))else{valid=false;break;};
   if s.text.get(a..b)!=n["surface"].as_str(){valid=false;break;}
   let tag=n["tag"].as_str().unwrap_or("");let rel=n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("");
   if tag.contains("PronType=Dem")&&rel=="det"{reference_markers.push(json!({"actualOriginalDemonstrative":n,"actualExactSourceSpan":[a,b]}));}
   else if tag.contains("Poss=Yes")||tag.contains("PronType=Neg")||tag.contains("PronType=Tot")||tag.contains("Definite=Def")||tag.contains("PronType=Dem"){valid=false;break;}
   if !matches!(rel,"det"|"case"|"punct"){words.push((a,b,n));}
   for child in nodes.iter().filter(|c|c["head"]==id){let r=child["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("");if !matches!(r,"compound"|"flat"|"fixed"|"amod"|"det"|"case"|"punct"){valid=false;break;}if let Some(i)=child["id"].as_u64(){agenda.push(i);}else{valid=false;break;}}
   if !valid{break;}
  }
  if !valid||words.is_empty(){continue;}words.sort_by_key(|r|r.0);
  if words.windows(2).any(|p|s.text.get(p[0].1..p[1].0).is_none_or(|v|!v.chars().all(char::is_whitespace))){continue;}
  let Some(raw)=s.text.get(words.first().unwrap().0..words.last().unwrap().1)else{continue;};let label=normal(raw);if label.is_empty(){continue;}
  let mut forms=BTreeMap::from([(label.clone(),json!({"actualExactWholeNominal":true}))]);
  if let Some(i)=words.iter().position(|(_,_,n)|n["id"]==hid){for(lemma,proof)in super::source_lexical_forms::token_forms(model,head,memory)?{let mut components=words.iter().map(|(_,_,n)|n["surface"].as_str().unwrap_or("").to_lowercase()).collect::<Vec<_>>();components[i]=lemma;forms.entry(components.join(" ")).or_insert(proof);}}
  out.push(json!({"actualWholeNominal":label,"actualOriginalNominalSpan":[words.first().unwrap().0,words.last().unwrap().1],"actualNominalHead":head,"actualNominalTokenIds":used,"actualWholeNominalLemmaAlternatives":forms,"actualOriginalNominalReferentialMarkers":reference_markers}));
 }Ok(out)
}
fn concept_ids(r:&Value)->BTreeSet<String>{r["originalSenseIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn scoped_record(s:&Interaction,r:&Value)->bool{
 if r.get("actualConceptProjectIdentity").is_none(){return r["lastReferenceSource"]==s.discourse["source"]&&r["originalSource"].as_str().is_some_and(registered_utterance);}
 r["actualConceptProjectIdentity"]==json!(super::super::meaning_context::project_identity(s))
}
/// Source-backed contextual alignment. Retrieve exact full-sense matches
/// across languages and inflections, never from a successful answer. A
/// partial sense overlap is kept as a competing reading and blocks a
/// unique context selection. Repeated mentions of the same original
/// concept inventory are not distinguishable world entities.
fn contextual_selection(s:&Interaction,w:&Value,graph:&Value,model:&control_language_structure::StructureModel,retained:&[Value],bank:&mut control_language_structure::lexical_knowledge::Bank,inter:&mut control_language_structure::interlingual_bank::Bank,memory:u64,c:&AtomicBool)->Result<Option<(Value,Value)>,String>{
 let prior_source=conversation_graph::retained_source_order(s).into_iter().chain(super::super::meaning_context::source_order(s)).find(|root|root!=&s.source);

 let mut selected_matches=BTreeMap::<String,(Value,Value)>::new();let mut matches=BTreeMap::<BTreeSet<String>,Vec<(Value,Value)>>::new();let mut owner_matches=BTreeMap::<String,(Value,Value)>::new();let mut partial=BTreeSet::new();let lang=model.language.as_str();
 let mentions=nominal_mentions(s,graph,model,memory)?;
 // Only nominal subtrees containing a genuine content mention from the
 // operation's original evidence are eligible. Operator nouns are not
 // mistaken for requested concepts.
 let eligible=mentions.iter().filter(|m|w["sourceMentions"].as_array().into_iter().flatten().any(|r|r["sourceSpan"]==m["actualNominalHead"]["byteSpan"])).collect::<Vec<_>>();
 for m in &eligible{
  let forms=m["actualWholeNominalLemmaAlternatives"].as_object().ok_or("E_STATE: source nominal forms")?;
  let mut ids=BTreeSet::new();let mut inventory=vec![];let mut complete=true;
  for (lemma,morphology) in forms{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native concept discourse retrieval".into());}
   if lang=="en"{let mut original=vec![];for id in bank.original_candidates(lemma,"n",c)?.into_keys(){if let Some(row)=bank.original_concept(&id,c)?{ids.insert(id);original.push(row);}else{complete=false;}}if !original.is_empty(){inventory.push(json!({"originalLemma":lemma,"actualMorphology":morphology,"actualOriginalConcepts":original}));}}
   else{let membership=inter.source_lemma_evidence(lang,lemma,Some("NOUN"),c)?;if membership["originalSourceLemmaAttested"]!=true{continue;}complete&=membership["originalUnmappedSourceSenseRows"].as_array().is_some_and(Vec::is_empty);let rows=inter.english_senses(lang,lemma,Some("NOUN"),c)?;for row in &rows{if let Some(id)=row["englishSourceSynset"].as_str(){ids.insert(id.into());}else{complete=false;}}inventory.push(json!({"originalLemma":lemma,"actualMorphology":morphology,"actualOriginalSourceMembership":membership,"actualOriginalConcepts":rows}));}
  }
  for r in retained{let prior=concept_ids(r);let same=r["actualConceptSourceLanguage"]==lang&&forms.contains_key(&normal(r["sourceTerm"].as_str().unwrap_or("")));
   if r["sourceSenseSelected"]==true{
    // Only the explicit demonstrative referring to the previously reviewed
    // occurrence can use this narrower local sense. A bare new word with
    // the same spelling remains a fresh, potentially ambiguous meaning.
    let explicit_reference=m["actualOriginalNominalReferentialMarkers"].as_array().is_some_and(|v|!v.is_empty());
    let active=r["lastReferenceSource"].as_str().is_some_and(|root|prior_source.as_deref()==Some(root));
    // A named demonstrative can explicitly return to an earlier concept
    // after an unrelated turn if its exact source wording or a completely
    // unique acquired current lexical identity identifies it. A bare
    // pronoun cannot use historical recency alone.
    if prior.len()==1&&explicit_reference&&(active||same||complete&&ids==prior)&&!ids.is_disjoint(&prior){
     let identity=r["sourceTermWitness"]["actualSourceOccurrenceIdentity"].as_str().unwrap_or("");if !identity.is_empty(){selected_matches.entry(identity.into()).or_insert((r.clone(),json!({"actualOriginalConceptOccurrence":m,"actualCurrentSourceConceptInventory":inventory,"actualCurrentSourceConceptIds":ids,"actualCurrentInventoryComplete":complete,"actualEarlierExactOwnerSelectedSenseContext":r["actualOwnerSelectedOriginalSenseContext"],"actualExplicitSourceLocalReferenceToPriorSelectedConcept":true,"actualCurrentFreshLexicalOccurrenceNotGloballyDisambiguated":true,"actualOriginalRetainedConceptSource":r["originalSource"],"actualOriginalRetainedConceptDigest":r["digest"]})));}}
    continue;
   }
   if prior.is_empty(){
    if same&&r["actualExactRetainedOwnerDefinition"].is_object(){if let Some(current)=source_lexeme_context::prior_definition(s,r["sourceTerm"].as_str().unwrap_or("")){if current==r["actualExactRetainedOwnerDefinition"]{let k=digest("control.exact-owner-concept-reference",&current)?;owner_matches.entry(k).or_insert((r.clone(),json!({"actualOriginalConceptOccurrence":m,"actualCurrentExactOwnerDefinition":current,"actualOriginalOwnerConceptSource":r["originalSource"],"actualExactRetainedConceptDigest":r["digest"],"actualCurrentOwnerDefinitionRevalidated":true})));}}}
    continue;
   }
   // Same exact owner source lexical label can retain the original sense
   // inventory, without pretending a spelling determines intended sense.
   let exact=same&&(!ids.is_empty()&&ids==prior||ids.is_empty())||complete&&r["actualOriginalSenseInventoryComplete"]==true&&ids==prior;
   if exact{matches.entry(prior).or_default().push((r.clone(),json!({"actualOriginalConceptOccurrence":m,"actualCurrentSourceConceptInventory":inventory,"actualCurrentInventoryComplete":complete,"actualExactSameSourceNominal":same,"actualSourceSenseInventoryNotDisambiguated":true,"actualOriginalRetainedConceptSource":r["originalSource"],"actualOriginalRetainedConceptDigest":r["digest"]})));}else if !ids.is_disjoint(&prior){partial.insert(prior);}
  }
 }
 if selected_matches.len()==1&&eligible.len()==1{
  let (_,pair)=selected_matches.into_iter().next().unwrap();
  // Other active non-selected concepts are distinct competing targets,
  // even when one lexical sense overlaps. Historical broad inventories
  // of the exact selected occurrence do not create a new referent.
  let current_ids=pair.1["actualCurrentSourceConceptIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
  let active_other=retained.iter().any(|r|r["lastReferenceSource"]==pair.0["lastReferenceSource"]&&r["sourceSenseSelected"]!=true&&!(r["originalSource"]==pair.0["originalSource"]&&r["sourceTermWitness"]["sourceSpan"]==pair.0["sourceTermWitness"]["sourceSpan"])&&!concept_ids(r).is_disjoint(&current_ids));
  if !active_other{return Ok(Some(pair));}return Ok(None);
 }
 if !selected_matches.is_empty(){return Ok(None);}
 if owner_matches.len()==1&&matches.is_empty()&&partial.is_empty()&&eligible.len()==1{return Ok(owner_matches.into_values().next());}if owner_matches.is_empty()&&matches.len()==1&&eligible.len()==1{let (ids,mut rows)=matches.into_iter().next().unwrap();if partial.iter().all(|p|p==&ids)&&!rows.is_empty(){let (record,mut evidence)=rows.remove(0);evidence["actualEquivalentHistoricalTopicWitnesses"]=json!(rows.into_iter().map(|(_,v)|v).collect::<Vec<_>>());return Ok(Some((record,evidence)));}}
 if eligible.is_empty()&&w["deictic"]==true&&w["sourceMentions"].as_array().is_none_or(Vec::is_empty){let latest=prior_source.as_deref();let rows=retained.iter().filter(|r|latest.is_some()&&r["lastReferenceSource"].as_str()==latest).collect::<Vec<_>>();if let [r]=rows.as_slice(){return Ok(Some(((*r).clone(),json!({"actualOriginalDeicticOperation":w,"actualExactRecentConceptSource":r["originalSource"],"actualSourceSenseInventoryNotDisambiguated":r["sourceSenseSelected"]!=true,"actualEarlierExactOwnerSelectedSenseContext":r["actualOwnerSelectedOriginalSenseContext"],"actualExplicitSourceLocalConceptReferenceOnly":r["sourceSenseSelected"]==true}))));}}
 Ok(None)
}
fn requested_fields(operation:&str)->Vec<String>{
 match operation{"components"=>vec!["mero_part","mero_member","mero_substance"],"types"=>vec!["hypernym","instance_hypernym"],"mechanism"=>vec!["mero_part","mero_substance","entails","causes","attribute"],"consequences"=>vec!["entails","causes"],_=>vec!["hypernym","instance_hypernym","mero_part","mero_member","mero_substance","entails","causes","similar","attribute","domain_topic"]}.into_iter().map(str::to_owned).collect()
}
fn label(n:&Value)->String{n["originalMembers"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(" / ")}
fn target_label(lang:&str,n:&Value,id:&str,english:&mut control_language_structure::lexical_knowledge::Bank,inter:&mut control_language_structure::interlingual_bank::Bank,c:&AtomicBool)->Result<String,String>{
 if lang=="en"{return Ok(label(n));}
 if let Some(concept)=english.original_concept(id,c)?{if let Some(ili)=concept["originalSynset"]["ili"].as_str(){let rows=match inter.target_sense_candidates(lang,id,ili,None,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>vec![],Err(e)=>return Err(e)};let names=rows.iter().filter_map(|r|r["foreignSourceSurface"].as_str()).collect::<BTreeSet<_>>();if !names.is_empty(){return Ok(names.into_iter().collect::<Vec<_>>().join(" / "));}}}
 let source=label(n);Ok(match lang{"fr"=>format!("{source} (terme source anglais)"),"de"=>format!("{source} (englischer Originalbegriff)"),"ja"=>format!("{source}（英語の原語）"),_=>source})
}
fn original_gloss(lang:&str,definition:&str)->String{match lang{"fr"=>format!("définition originale en anglais : {definition}"),"de"=>format!("englische Originaldefinition: {definition}"),"ja"=>format!("原資料の英語定義：{definition}"),_=>definition.into()}}

fn relation_label(language:&str,rel:&str)->&'static str{match(language,rel){
 ("fr","mero_part")=>"composants",("fr","mero_member")=>"membres",("fr","mero_substance")=>"substances",("fr","causes")=>"conséquence lexicale",("fr","entails")=>"implication lexicale",("fr","hypernym"|"instance_hypernym")=>"catégorie plus générale",
 ("de","mero_part")=>"Bestandteile",("de","mero_member")=>"Mitglieder",("de","mero_substance")=>"Substanzen",("de","causes")=>"lexikalische Folge",("de","entails")=>"lexikalische Implikation",("de","hypernym"|"instance_hypernym")=>"übergeordnete Kategorie",
 ("ja","mero_part")=>"構成要素",("ja","mero_member")=>"構成員",("ja","mero_substance")=>"物質",("ja","causes")=>"語彙的な結果",("ja","entails")=>"語彙的含意",("ja","hypernym"|"instance_hypernym")=>"上位概念",
 (_,"mero_part")=>"component",(_,"mero_member")=>"member",(_,"mero_substance")=>"substance",(_,"causes")=>"lexically linked consequence",(_,"entails")=>"lexical entailment",(_,"hypernym"|"instance_hypernym")=>"broader category",(_,"attribute")=>"lexically linked attribute",(_,"similar")=>"similar sense",(_,"domain_topic")=>"source topic",_=>"source relation"}}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let retained=rows(s);if !turn_synthesis::live_expression_source(s,&s.source)||!s.meaning.is_null()||retained.is_empty(){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}
 let selection=automatic_language::candidates(s,grant)?;let lang=super::super::source_requested_operation::language_for_structure(s,grant)?;if !matches!(lang.as_str(),"en"|"fr"|"de"|"ja")||!selection.explicit&&selection.languages.len()>1&&selection.evidence["relativeSourceEvidenceQualified"]!=true{return Ok(false);}
 let model=if lang=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)}}else{let Some(pack)=control_language_structure::multilingual_pack::get(&lang,memory)?else{return Ok(false);}; &pack.model};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/2);let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/3);
 let Some(w)=witnessed_operation(s,&graph,model,&lang,&mut bank,&mut inter,cancel)?else{return Ok(false);};
 let scoped=retained.into_iter().filter(|r|scoped_record(s,r)).collect::<Vec<_>>();let Some((concept,alignment))=contextual_selection(s,&w,&graph,model,&scoped,&mut bank,&mut inter,memory,cancel)?else{return Ok(false);};let ids=concept_ids(&concept).into_iter().collect::<Vec<_>>();let op=w["operation"].as_str().unwrap_or("");
 let selected=concept["sourceSenseSelected"]==true;
 if selected{let [id]=ids.as_slice()else{return Ok(false);};let Some(node)=bank.original_concept(id,cancel)?else{return Ok(false);};let certificate=&concept["actualOwnerSelectedOriginalSenseContext"];
  if node["synset"]!=*id||node["sourceRoot"]!=certificate["actualOriginalLexicalSource"]["sourceRoot"]||node["originalSynsetFileSha256"]!=certificate["actualOriginalLexicalSource"]["originalSynsetFileSha256"]||!super::super::meaning_context::retained_frontier_choice_still_live(s,certificate){return Ok(false);}
 }
 if ids.is_empty(){
  let Some(owner)=source_lexeme_context::prior_definition(s,concept["sourceTerm"].as_str().unwrap_or(""))else{return Ok(false);};if owner!=concept["actualExactRetainedOwnerDefinition"]{return Ok(false);}let label=owner["lexicalLabel"].as_str().unwrap_or("");let body=owner["definitionBody"]["text"].as_str().unwrap_or("");if label.is_empty()||body.is_empty(){return Ok(false);}
  let intro=match lang.as_str(){"fr"=>"Dans ta terminologie, la définition précédente est","de"=>"In deiner Terminologie lautete die vorherige Definition","ja"=>"あなたの用語では、前の定義は","_"=>"In your terminology, the previous definition was"};
  let mut text=format!("{intro}: {label} — {body}.");let detail=op=="detail";if !detail{text.push_str(match lang.as_str(){"fr"=>" Cette définition ne suffit pas à établir les relations supplémentaires demandées.","de"=>"Diese Definition reicht nicht aus, um die zusätzlich erfragten Beziehungen zu belegen.","ja"=>"この定義だけでは、追加で尋ねられた関係は確定できません。",_=>" This definition does not establish the additional relationships requested."});}
  s.meaning=json!({"act":"source-conceptual-conversation","originalSource":s.source,"sourceObligationContract":w["originalSourceObligationContract"],"selectedSourceConcepts":[{"digest":concept["digest"],"source":concept["originalSource"]}],"sourceConceptOperation":op,"actualConceptContextAlignment":alignment});
  s.answers=json!({"status":"source-conceptual-context-answered","originalConcept":concept,"actualCurrentExactOwnerDefinition":owner,"actualConceptContextAlignment":alignment,"actualAllOriginalConceptRootsIncluded":true,"actualRelatedSourceSearchIncomplete":!detail,"actualOwnerDefinitionNotIndependentMechanismProof":true,"externalEffectsAuthorized":false,"worldFactsAsserted":false});s.responses.push(json!({"text":text,"basis":"exact-retained-owner-defined-concept-continuation"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;s.language=lang;return Ok(true)
 }
let fields=requested_fields(op);let budget=grant["work"].as_u64().unwrap_or(0);let node_budget=usize::try_from((memory/16384).min(budget/16)).unwrap_or(usize::MAX);if node_budget<ids.len()||node_budget==0{return Ok(false);}let relation_graph=bank.source_concept_graph(&ids,&fields,node_budget,1,cancel)?;
 let node_index=relation_graph["nodes"].as_array().into_iter().flatten().filter_map(|n|Some((n["synset"].as_str()?,n))).collect::<BTreeMap<_,_>>();
 let mut paragraphs=vec![];for id in &ids{let Some(node)=node_index.get(id.as_str())else{continue;};let definition=node["sourceDefinition"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(" ");
  let mut types=BTreeMap::<String,Vec<String>>::new();for e in relation_graph["edges"].as_array().into_iter().flatten().filter(|e|e["from"].as_str()==Some(id.as_str())){let Some(target_id)=e["to"].as_str()else{continue;};let Some(to)=node_index.get(target_id)else{continue;};let r=relation_label(&lang,e["relation"].as_str().unwrap_or(""));types.entry(r.into()).or_default().push(target_label(&lang,to,target_id,&mut bank,&mut inter,cancel)?);}
  let relations=types.into_iter().map(|(r,v)|format!("{r}: {}",v.join(", "))).collect::<Vec<_>>().join("; ");let name=target_label(&lang,node,id,&mut bank,&mut inter,cancel)?;let definition=original_gloss(&lang,&definition);
  paragraphs.push(if relations.is_empty(){format!("{name}: {definition}")}else{format!("{name}: {definition}\n{relations}.")});
 }
 let reverse=if op=="types"&&budget>0{bank.source_reverse_relations(&ids,"hypernym",usize::try_from((budget/128).min(64)).unwrap_or(64),usize::try_from((memory/16384).min(budget/64)).unwrap_or(usize::MAX),cancel)?}else{Value::Null};
 if reverse["matches"].as_array().is_some_and(|v|!v.is_empty()){let mut localized=Vec::new();for row in reverse["matches"].as_array().into_iter().flatten(){if let Some(id)=row["from"].as_str(){let name=target_label(&lang,row,id,&mut bank,&mut inter,cancel)?;if !name.is_empty(){localized.push(name);}}}let related=localized.join(", ");paragraphs.push(match lang.as_str(){"fr"=>format!("Sous-types attestés dans la source : {related}"),"de"=>format!("In der Quelle belegte Untertypen: {related}"),"ja"=>format!("原資料で確認できる下位概念：{related}"),_=>format!("Source-attested more specific concepts: {related}")});}
 if paragraphs.is_empty(){return Ok(false);}
 let complete_roots=ids.iter().all(|id|node_index.contains_key(id.as_str()));let limited=!complete_roots||relation_graph["truncated"]==true||(!selected&&concept["actualOriginalSenseInventoryComplete"]!=true)||op=="types"&&reverse["complete"]!=true;
 if limited{paragraphs.push(match lang.as_str(){"fr"=>"La recherche de toutes les relations ou lectures n’est pas achevée.","de"=>"Die Suche nach allen Beziehungen oder Lesarten ist noch nicht abgeschlossen.","ja"=>"すべての関係や語義の探索はまだ完了していません。",_=>"The search of all relations or senses is not complete."}.into());}
 let qualification=if selected{match lang.as_str(){"fr"=>"Ces relations concernent le sens que tu avais confirmé dans le contexte précédent. Elles proviennent du lexique, pas d'une preuve causale indépendante.","de"=>"Diese Beziehungen betreffen die Bedeutung, die du im früheren Kontext bestätigt hast. Sie stammen aus dem Lexikon, nicht aus einem unabhängigen Kausalnachweis.","ja"=>"以前の文脈で確認した語義についての語彙資料上の関係です。独立した因果の証明ではありません。",_=>"These lexical relationships concern the meaning you confirmed in the earlier context, not an independently established empirical or causal mechanism."}}else{match lang.as_str(){"fr"=>"Ce sont des relations conceptuelles de la source lexicale, pas une explication causale indépendante ni une preuve du sens voulu.","de"=>"Dies sind Begriffsbeziehungen der lexikalischen Quelle, keine unabhängige Kausalerklärung und kein Nachweis der beabsichtigten Lesart.","ja"=>"これは語彙資料の概念関係であり、独立した因果説明や意図された語義の証明ではありません。",_=>"These are relationships in the original lexical source, not a complete mechanism or independently verified causal explanation. The intended sense remains open if the source has alternatives."}};
 s.meaning=json!({"act":"source-conceptual-conversation","originalSource":s.source,"sourceObligationContract":w["originalSourceObligationContract"],"selectedSourceConcepts":[{"digest":concept["digest"],"source":concept["originalSource"]}],"sourceConceptOperation":w["operation"],"actualConceptContextAlignment":alignment});
 s.answers=json!({"status":"source-conceptual-context-answered","originalConcept":concept,"sourceOperationWitness":w,"actualConceptContextAlignment":alignment,"originalConceptRelationGraph":relation_graph,"originalReverseSourceRelations":reverse,"actualAllOriginalConceptRootsIncluded":complete_roots,"actualRelatedSourceSearchIncomplete":limited,"actualOriginalOwnerSelectedSenseReplayedForContextOnly":selected,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":format!("{}\n\n{qualification}",paragraphs.join("\n\n"))}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;s.language=lang;Ok(true)
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut o=BTreeSet::new();for r in rows(s){for key in ["originalSource","lastReferenceSource"]{if let Some(v)=r[key].as_str().filter(|v|super::super::meaning_context::contextual_owner_source(s,v)){o.insert(v.into());}}if let Some(v)=r["actualExactRetainedOwnerDefinition"]["originalSource"].as_str().filter(|v|registered_utterance(v)){o.insert(v.into());}o.extend(r["actualOwnerSelectedOriginalSenseContext"]["actualOriginalContextSenseSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}o}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{json!(s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|r["schema"]==SCHEMA&&r["actualEphemeralConceptContextOnly"]!=true&&r["digest"].as_str()==source_pin(r).ok().as_deref()).cloned().filter(|r|r["originalSource"].as_str().is_some_and(|v|registered_utterance(v)&&!removed.contains(v))&&r["actualExactRetainedOwnerDefinition"]["originalSource"].as_str().is_none_or(|v|!removed.contains(v))&&r["actualOwnerSelectedOriginalSenseContext"]["actualOriginalContextSenseSources"].as_array().is_none_or(|roots|roots.iter().filter_map(Value::as_str).all(|root|!removed.contains(root)))).map(|mut r|{if r["lastReferenceSource"].as_str().is_some_and(|v|removed.contains(v)){r["lastReferenceSource"]=r["originalSource"].clone();}seal(r.clone()).unwrap_or(r)}).collect::<Vec<_>>())}
