//! Acquire generalized semantic role transformations from explicit paired
//! owner utterances, with original corpus lexical/context evidence and a
//! frozen source-disjoint held-out replay. A validated transform transfers
//! the learned wording over new participants and arbitrary shared query
//! variables; it does not install a phrase lookup or rewrite stored facts.
use super::*;
#[path="role_equivalence_learning/metalinguistic_pair.rs"] mod metalinguistic_pair;
#[path="role_equivalence_learning/context_sense_acquisition.rs"] mod context_sense_acquisition;
const SCHEMA:&str="asterion.control.native-role-equivalence-learning/1";
const FIELD:&str="roleEquivalenceLearning";
fn clause(s:&Interaction,span:&metalinguistic_pair::Span,grant:&Value,cancel:&AtomicBool)->Result<Option<(Atom,Value)>,String>{
 let text=&span.text;if s.text.get(span.start..span.end)!=Some(text.as_str()){return Ok(None);}
 let q=json!({"text":text,"sourceId":s.source,"sourceTextOriginOffset":s.source_text_origin_offset.saturating_add(span.start as u64),"projectIntentContinuity":s.project_intent_continuity,"language":"auto","model":s.model,"knowledge":s.knowledge,"discourse":s.discourse,"nativeLearning":s.learning,"objectiveAnalysisAuthorized":false});
 let mut child=open(&q,cancel)?;let selection=super::automatic_language::candidates(&child,grant)?;
 let mut readings=BTreeMap::<String,(Atom,Vec<Value>)>::new();
 let mut accept=|child:&Interaction,meaning:&Value,evidence:Value,language:&str|{
  if meaning["act"]!="assert"||meaning.get("supersedesFact").is_some(){return;}
  // A role equivalence does not strip an original temporal, modal,
  // quantifier, contextual-reference or supplemental clause qualification.
  if ["sourceCurrentTemporalScope","sourceAdditiveScope","sourceTypedAnswerConstraint","sourceTypedAnswerConstraints","sourcePragmaticRoleReferences","multilingualDiscourseReferences","sourceModalScope","actualSourceScopedPredication","isolatedConditionalScope","relativeConjunction"].iter().any(|k|match &meaning[*k]{Value::Null=>false,Value::Array(v)=>!v.is_empty(),Value::Object(v)=>!v.is_empty(),_=>true}){return;}
  let Ok(rows)=atoms(meaning)else{return;};let [atom]=rows.as_slice()else{return;};
  if atom.validate(true).is_err()||atom.arguments.len()<2||atom.arguments.iter().any(|v|!v.is_string()){return;}
  let mut owner=Value::Null;if atom.predicate.starts_with("owner-lexeme:"){
   let record=&meaning["sourceOwnerLexicalEvidence"];if record["semanticPredicate"]!=atom.predicate||record["language"]!=language||atom.arguments.len()!=2||meaning["sourceRoleParticipants"].as_array().is_none_or(|v|v.len()!=2){return;}
   let candidate=if meaning["foreignRoleShape"]["actualOwnerLexicalRoleEvidence"].is_object(){meaning["foreignRoleShape"]["actualOwnerLexicalRoleEvidence"].clone()}else{json!({"ownerLexicalSource":record,"morphology":record["originalMorphologyAlternatives"][record["lexicalLabel"].as_str().unwrap_or("")],"sourceRoleSyntaxMustBeComplete":true})};
   let Some(qualification)=super::source_lexeme_context::current_language_witness(child,&candidate,language,&selection)else{return;};owner=json!({"actualOriginalOwnerRoleRecord":record,"actualIndependentOwnerRoleLanguageWitness":qualification,"actualOriginalOwnerLexicalIdentityNotMeaning":true});
  }
  readings.entry(atom.key()).or_insert_with(||(atom.clone(),vec![])).1.push(json!({"nativeMeaning":meaning,"originalInterpretations":evidence,"actualSourceLanguage":language,"actualOwnerRoleOrigin":owner}));
 };
 for language in &selection.languages{if language=="ja"{if let Some(row)=super::japanese_roles::read_delimited_owner_clause(&child,text,grant,cancel)?{let lemma=row["sourceEvidence"]["sourceLemma"].as_str().unwrap_or("");if let Some(witness)=super::automatic_language::lexical_witness(&selection,"ja",lemma,"VERB",grant,cancel)?{accept(&child,&row["meaning"],json!({"actualNativeRoleReading":row,"actualIndependentLanguageWitness":witness}),"ja");}}continue;}if !matches!(language.as_str(),"fr"|"de"){continue;}if let Some(row)=super::foreign_roles::read(&child,text,language,grant,cancel)?{
  let lemma=row["meaning"]["atoms"][0]["predicate"].as_str().and_then(|p|p.strip_prefix(language.as_str()).and_then(|v|v.strip_prefix(':')));
  if row["meaning"]["atoms"][0]["predicate"].as_str().is_some_and(|p|p.starts_with("owner-lexeme:")){accept(&child,&row["meaning"],json!({"actualNativeRoleReading":row}),language);}
  else if let Some(lemma)=lemma{if let Some(witness)=super::automatic_language::lexical_witness(&selection,language,lemma,"VERB",grant,cancel)?{accept(&child,&row["meaning"],json!({"actualNativeRoleReading":row,"actualIndependentLanguageWitness":witness}),language);}}
 }}
 if !open_dialogue::structural_priority(&mut child,grant,cancel)?{
  if let Ok(meaning)=compose(&child,text,0){child.meaning=meaning;}
  else{let known=json!(s.knowledge);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if let Some(row)=document_open_reading(text,&s.source,&s.model,Some(&known),false,memory,cancel)?{child.meaning=row["meaning"].clone();child.interpretations=row["sourceRoleEvidence"].clone();}}
 }
 accept(&child,&child.meaning,child.interpretations.clone(),"en");
 if readings.len()!=1{return Ok(None);}let (_, (atom,evidence))=readings.into_iter().next().unwrap();
 Ok(Some((atom,json!({"actualIndependentNativeReadings":evidence,"actualSource":s.source,"actualOriginalContentSpan":[span.start,span.end],"actualAbsoluteOriginalContentSpan":[s.source_text_origin_offset.saturating_add(span.start as u64),s.source_text_origin_offset.saturating_add(span.end as u64)],"actualOriginalContentSha256":asterion_store::persistence::hash(text.as_bytes()),"actualOriginalContentText":text,"noFactAsserted":true}))))
}
fn lexical_lemma(atom:&Atom)->&str{if let Some(rest)=atom.predicate.strip_prefix("preposition:"){rest.split(':').next().unwrap_or(&atom.predicate)}else{&atom.predicate}}
fn original_foreign_lexeme(atom:&Atom)->Option<(&str,&str)>{let(language,rest)=atom.predicate.split_once(':')?;if !matches!(language,"fr"|"de"|"ja"){return None;}let lemma=if language=="ja"{rest.strip_prefix("unmarked:").unwrap_or(rest)}else{rest};(!lemma.is_empty()&&!lemma.contains(':')).then_some((language,lemma))}
fn japanese_contextual_inventory(atom:&Atom,text:&str,case_evidence:Option<&Value>,scope:Option<(&[Value],usize)>,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 let Some(lemma)=atom.predicate.strip_prefix("ja:unmarked:")else{return Ok(Value::Null);};if lemma.is_empty()||lemma.contains(':'){return Ok(Value::Null);}
 let profile=match control_language_structure::case_role_runtime::get(memory/4){Ok(p)=>p,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(Value::Null),Err(e)=>return Err(e)};let form=&profile["sourceUnmarkedTransitiveVerbForms"][lemma][lemma];if form["occurrences"].as_u64().unwrap_or(0)==0{return Ok(Value::Null);}
 let exact=|span:&Value|span[0].as_u64().zip(span[1].as_u64()).is_some_and(|(a,b)|text.get(a as usize..b as usize)==Some(lemma));
 let case=case_evidence.filter(|r|r["language"]=="ja"&&r["sourceLemma"]==lemma&&r["sourceObservedForm"]==lemma&&r["sourceCaseRoleProfileRevision"]==profile["revision"]&&r["sourceCaseRoleFitSha256"]==profile["sourceSha256"]&&r["sourceUnmarkedTransitiveFormEvidence"]==*form&&r["completeSourceCoverage"]==true&&r["canonicalUnmarkedSourceFormOnly"]==true&&r["sourceTemporalAndPolarityScopeQualified"]==false&&exact(&r["sourcePredicateSpan"]));
 let target=scope.and_then(|(nodes,index)|nodes.get(index)).filter(|n|n["partOfSpeech"]=="VERB"&&n["surface"]==lemma&&exact(&n["byteSpan"]));if case.is_none()&&target.is_none(){return Ok(Value::Null);}
 let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/3);let original=match bank.source_lemma_evidence("ja",lemma,Some("VERB"),cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(Value::Null),Err(e)=>return Err(e)};let mapped=original["mappedOriginalSourceSenseRows"].as_array().into_iter().flatten().flat_map(|r|r["englishSourceSynsets"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect::<BTreeSet<_>>();let independent=match bank.english_senses("ja",lemma,Some("VERB"),cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(Value::Null),Err(e)=>return Err(e)};let ids=independent.iter().filter_map(|r|r["englishSourceSynset"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 let qualified=ids==mapped&&ids.len()==1&&original["originalUnmappedSourceSenseRows"].as_array().is_some_and(Vec::is_empty);let mut receipt=json!({"language":"ja","lexicalLemma":lemma,"actualOriginalForeignSenseInventory":original,"actualOriginalUnmarkedCaseRoleEvidence":case,"actualOriginalExactFactorPredicateToken":target,"actualOriginalUnmarkedVerbAttestation":form,"actualOriginalCaseRoleProfileRevision":profile["revision"],"actualOriginalCaseRoleGrammarNotGeneralTenseOrPolarityEquivalence":true,"actualOriginalSourceMeaningNotEstablishedByLexicalInventory":true,"externalModel":false});if qualified{receipt["actualIndependentOriginalCanonicalSense"]=json!({"actualCompleteOriginalForeignSenseInventory":original,"actualOriginalInterlingualConceptReceipts":independent,"actualUniqueOriginalCanonicalConcept":ids.first(),"actualThematicRoleNotInferredFromLexicalIdentity":true});}Ok(receipt)
}
fn contextual(s:&Interaction,atom:&Atom,text:&str,native:&Value,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 if atom.predicate.starts_with("ja:unmarked:"){let readings=native["actualIndependentNativeReadings"].as_array().map(Vec::as_slice).unwrap_or(&[]);let matching=readings.iter().filter(|r|r["actualSourceLanguage"]=="ja"&&decode::<Vec<Atom>>(&r["nativeMeaning"]["atoms"],"exact independently interpreted source atoms").is_ok_and(|v|v==vec![atom.clone()])).map(|r|&r["nativeMeaning"]["foreignRoleShape"]).collect::<Vec<_>>();if let [source]=matching.as_slice(){return japanese_contextual_inventory(atom,text,Some(*source),None,memory,cancel);}return Ok(Value::Null);}
 contextual_with_scope(s,atom,text,None,memory,memory/2048,cancel)
}
fn contextual_with_scope(s:&Interaction,atom:&Atom,text:&str,scope:Option<(&[Value],usize)>,memory:u64,work:u64,cancel:&AtomicBool)->Result<Value,String>{
 if atom.predicate.starts_with("ja:unmarked:"){let shape=s.meaning["atoms"].as_array().is_some_and(|r|r.iter().any(|a|a==&json!(atom))).then_some(&s.meaning["foreignRoleShape"]);return japanese_contextual_inventory(atom,text,shape,scope,memory,cancel);}
 if atom.predicate.starts_with("owner-lexeme:"){return Ok(super::source_lexeme_context::visible_role_origin(s,&atom.predicate).map(|origin|json!({"actualOwnerSourceConceptIdentity":atom.predicate,"actualRetainedOriginalOwnerRoleOrigin":origin,"actualOriginalOwnerLexicalIdentityNotDefinition":true,"actualNoSemanticSenseInvented":true})).unwrap_or(Value::Null));}
 if let Some((language,lemma))=atom.predicate.split_once(':').filter(|(l,_)|matches!(*l,"fr"|"de"|"ja")){
  let mut receipt=super::foreign_roles::lexical_context_with_tokens(atom,text,scope,memory,work,cancel)?;
  if receipt.is_object()&&!lemma.contains(':'){let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/2);
   let qualified=(||->Result<Option<Value>,String>{let original=bank.source_lemma_evidence(language,lemma,Some("VERB"),cancel)?;receipt["actualOriginalForeignSenseInventory"]=original.clone();if original["originalUnmappedSourceSenseRows"].as_array().is_none_or(|v|!v.is_empty()){return Ok(None);}let mapped=original["mappedOriginalSourceSenseRows"].as_array().into_iter().flatten().flat_map(|r|r["englishSourceSynsets"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect::<BTreeSet<_>>();let independent=bank.english_senses(language,lemma,Some("VERB"),cancel)?;let ids=independent.iter().filter_map(|r|r["englishSourceSynset"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();if ids.len()!=1||ids!=mapped{return Ok(None);}Ok(Some(json!({"actualCompleteOriginalForeignSenseInventory":original,"actualOriginalInterlingualConceptReceipts":independent,"actualUniqueOriginalCanonicalConcept":ids.first(),"actualThematicRoleNotInferredFromLexicalIdentity":true})))})();
   match qualified{Ok(Some(v))=>receipt["actualIndependentOriginalCanonicalSense"]=v,Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{},Err(e)=>return Err(e)}
  }return Ok(receipt);
 }
 let lemma=lexical_lemma(atom);let model=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(Value::Null),Err(e)=>return Err(e)};
 let baseline=control_language_structure::analyze(model,text,memory,cancel)?;
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,text,6,8,memory/4,cancel)?;
 let mut contexts=BTreeMap::<String,(Vec<String>,usize,Value)>::new();
 for graph in std::iter::once(&baseline).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])){
  let Some(nodes)=graph["tokens"].as_array()else{continue;};
  let Some(target)=nodes.iter().position(|n|n["head"]==0&&n["partOfSpeech"]=="VERB"&&n["surface"].as_str().is_some_and(|v|v.eq_ignore_ascii_case(lemma)||model.semantic.as_ref().is_some_and(|sp|sp.lemmas(v).iter().any(|l|l==lemma))))else{continue;};
  let words=nodes.iter().filter_map(|r|r["surface"].as_str().map(str::to_owned)).collect::<Vec<_>>();
  if target>=words.len(){continue;}
  let span=nodes[target]["byteSpan"].clone();contexts.entry(span.to_string()).or_insert((words,target,span));
 }
 if contexts.len()!=1{return Ok(Value::Null);}
 let (_, (words,target,source_span))=contexts.into_iter().next().unwrap();
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/2);
 let senses=match bank.original_candidates(lemma,"v",cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(Value::Null),Err(e)=>return Err(e)};
 let ranked=match control_language_structure::contextual_sense::rank(lemma,"v",&words,target,memory/2,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>Value::Null,Err(e)=>return Err(e)};
 Ok(json!({"lemma":lemma,"sourcePredicateSpan":source_span,"originalSenseInventory":senses,"actualContextRanking":ranked,"corpusContextIsEvidenceNotEquivalenceProof":true}))
}
/// Recover an original semantic-role occurrence from the independently
/// interpreted owner clause. Canonical participant identity is a separate
/// field; source casing, morphology and grammatical role are retained from
/// actual original bytes, not invented by re-rendering the Atom term.
fn native_source_occurrence(native:&Value,text:&str,atom:&Atom,slot:usize,language:&str)->Result<Option<Value>,String>{
 let Some(entity)=atom.arguments.get(slot)else{return Err("E_SCOPE: source participant role position".into());};if native["actualOriginalContentSha256"]!=asterion_store::persistence::hash(text.as_bytes()){return Err("E_INTEGRITY: original participant clause bytes changed".into());}
 let mut sightings=BTreeMap::<String,Value>::new();for reading in native["actualIndependentNativeReadings"].as_array().into_iter().flatten(){if reading["actualSourceLanguage"]!=language||!decode::<Vec<Atom>>(&reading["nativeMeaning"]["atoms"],"source participant occurrence meaning").is_ok_and(|a|a==vec![atom.clone()]){continue;}
  for p in reading["nativeMeaning"]["sourceRoleParticipants"].as_array().into_iter().flatten(){if p["entity"]!=*entity{continue;}let explicit=["argumentIndex","rolePosition","sourceArgumentPosition","semanticRoleSlot"].into_iter().find_map(|k|p[k].as_u64()).and_then(|v|usize::try_from(v).ok());let role=p["role"].as_str().unwrap_or("");let same_argument=atom.arguments.iter().filter(|v|*v==entity).count()==1;
   if explicit.map(|i|i==slot).unwrap_or_else(||match slot{0=>role=="subject",1=>role=="object",_=>same_argument})==false{continue;}let Some((a,b))=p["originalSourceSpan"][0].as_u64().zip(p["originalSourceSpan"][1].as_u64())else{continue;};let Some(raw)=text.get(a as usize..b as usize).filter(|v|!v.is_empty())else{continue;};
   let key=json!([slot,a,b,raw,role]).to_string();let row=json!({"actualOriginalCanonicalParticipant":entity,"actualOriginalParticipantRolePosition":slot,"actualOriginalSourceParticipantSpan":[a,b],"actualOriginalSourceParticipantSurface":raw,"actualOriginalSourceParticipantSha256":asterion_store::persistence::hash(raw.as_bytes()),"actualOriginalSourceLanguage":language,"actualOriginalSourceClauseSha256":native["actualOriginalContentSha256"],"actualOriginalSemanticRole":role});sightings.entry(key).or_insert(row);
  }
 }
 if sightings.len()>1{return Err("E_SCOPE: competing original semantic-role participant occurrences".into());}Ok(sightings.into_values().next())
}
fn role_alignment(a:&Atom,b:&Atom,al:&str,bl:&str,memory:u64,c:&AtomicBool)->Result<Option<(Vec<usize>,Value)>,String>{role_alignment_with_sources(a,b,al,bl,None,None,memory,c)}
fn role_alignment_with_sources(a:&Atom,b:&Atom,al:&str,bl:&str,source_native:Option<(&str,&Value)>,target_native:Option<(&str,&Value)>,memory:u64,c:&AtomicBool)->Result<Option<(Vec<usize>,Value)>,String>{
 if a.arguments.len()!=b.arguments.len(){return Ok(None);}let n=a.arguments.len();
 let mut source_occurrences=Vec::new();let mut target_occurrences=Vec::new();for slot in 0..n{let left=source_native.map(|(text,native)|native_source_occurrence(native,text,a,slot,al)).transpose();let right=target_native.map(|(text,native)|native_source_occurrence(native,text,b,slot,bl)).transpose();let (Ok(left),Ok(right))=(left,right)else{return Ok(None);};source_occurrences.push(left.flatten());target_occurrences.push(right.flatten());}
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/3);
 let mut evidence=BTreeMap::<(usize,usize),Value>::new();let mut edges=vec![vec![];n];
 for (j,target) in b.arguments.iter().enumerate(){for(i,source)in a.arguments.iter().enumerate(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original role alignment".into());}let (Some(l),Some(r))=(source.as_str(),target.as_str())else{return Ok(None);};let raw_l=source_occurrences[i].as_ref().and_then(|p|p["actualOriginalSourceParticipantSurface"].as_str()).unwrap_or(l);let raw_r=target_occurrences[j].as_ref().and_then(|p|p["actualOriginalSourceParticipantSurface"].as_str()).unwrap_or(r);
  let proof=if source==target&&al==bl{Some(json!({"actualExactOriginalParticipantLabel":true,"actualSameOriginalSourceLanguage":true,"actualCanonicalTermNotSurfaceSpelling":true}))}else if (al!=bl||source_occurrences[i].is_some()&&target_occurrences[j].is_some())&&matches!(al,"en"|"fr"|"de"|"ja")&&matches!(bl,"en"|"fr"|"de"|"ja"){super::cross_context_correction::nominal_equivalence_between(al,bl,raw_l,raw_r,&mut inter,&mut english,c)?}else{None};
  if let Some(p)=proof.filter(|v|v["actualExactOriginalParticipantLabel"]==true||v["fullLexicalComponentCoverage"]==true&&v["uniqueComponentRoleAlignment"]==true&&v["actualSourceHeadsAligned"]==true){edges[j].push(i);evidence.insert((j,i),json!({"lexical":p,"sourceOccurrence":source_occurrences[i],"targetOccurrence":target_occurrences[j]}));}
 }}
 let Some(roles)=super::cross_context_correction::qualify_original_role_occurrence_bijection(&edges,memory,c)?else{return Ok(None);};
 let proof=roles.iter().enumerate().map(|(j,&i)|{let row=&evidence[&(j,i)];json!({"sourceRole":i,"targetRole":j,"originalSourceParticipant":a.arguments[i],"originalTargetParticipant":b.arguments[j],"actualOriginalSourceParticipantOccurrence":row["sourceOccurrence"],"actualOriginalTargetParticipantOccurrence":row["targetOccurrence"],"actualSourceParticipantLexicalEvidence":row["lexical"]})}).collect::<Vec<_>>();
 Ok(Some((roles,json!({"actualUniqueCompleteBipartiteRoleAlignment":true,"originalSourceLanguage":al,"originalTargetLanguage":bl,"actualParticipantRoleWitnesses":proof,"actualCanonicalIdentitySeparateFromOriginalOccurrence":true,"ownerExplicitPairNotGlobalEntityIdentity":true}))))
}
fn key(atom:&Atom)->String{json!([atom.predicate,atom.arguments.len()]).to_string()}
fn mapping(a:&Atom,b:&Atom,permutation:&[usize])->Value{json!({"sourcePredicate":a.predicate,"targetPredicate":b.predicate,"arity":a.arguments.len(),"targetRoleFromSource":permutation,"polarityFlip":a.negative!=b.negative})}
fn transformed(atom:&Atom,map:&Value)->Option<Atom>{
 let positions=map["targetRoleFromSource"].as_array()?;
 if map["arity"].as_u64()!=Some(atom.arguments.len()as u64)||map["sourcePredicate"]!=atom.predicate||positions.len()!=atom.arguments.len(){return None;}
 let role_indices=positions.iter().map(|v|v.as_u64().and_then(|n|usize::try_from(n).ok())).collect::<Option<Vec<_>>>()?;
 if role_indices.iter().copied().collect::<BTreeSet<_>>().len()!=role_indices.len(){return None;}
 let arguments=role_indices.into_iter().map(|i|atom.arguments.get(i).cloned()).collect::<Option<Vec<_>>>()?;
 let result=Atom{predicate:map["targetPredicate"].as_str()?.into(),arguments,negative:atom.negative^map["polarityFlip"].as_bool()?};result.validate(false).ok()?;Some(result)
}
fn inverse_mapping(map:&Value)->Option<Value>{
 let roles=map["targetRoleFromSource"].as_array()?;let mut inverse=vec![0usize;roles.len()];
 for (target,source) in roles.iter().enumerate(){let source=source.as_u64()?as usize;if source>=inverse.len(){return None;}inverse[source]=target;}
 Some(json!({"sourcePredicate":map["targetPredicate"],"targetPredicate":map["sourcePredicate"],"arity":roles.len(),"targetRoleFromSource":inverse,"polarityFlip":map["polarityFlip"]}))
}
fn reversed_pair(mut pair:Value)->Value{
 if let Some(obj)=pair.as_object_mut(){
  for (a,b) in [("sourceAtom","targetAtom"),("actualOriginalSourceAtom","actualOriginalTargetAtom"),("sourceSpan","targetSpan"),("nativeSourceEvidence","nativeTargetEvidence"),("sourceCorpusSenseEvidence","targetCorpusSenseEvidence")]{
   let left=obj.remove(a).unwrap_or(Value::Null);let right=obj.remove(b).unwrap_or(Value::Null);obj.insert(a.into(),right);obj.insert(b.into(),left);
  }
 }
 let source_language=pair["actualParticipantRoleAlignment"]["originalTargetLanguage"].clone();let target_language=pair["actualParticipantRoleAlignment"]["originalSourceLanguage"].clone(); if let (Ok(a),Ok(b))=(decode::<Atom>(&pair["actualOriginalSourceAtom"],"inverse original source"),decode::<Atom>(&pair["actualOriginalTargetAtom"],"inverse original target")){
  let old=pair["actualParticipantRoleAlignment"]["actualParticipantRoleWitnesses"].as_array().cloned().unwrap_or_default();let mut roles=vec![usize::MAX;a.arguments.len()];
  let mut witnesses=vec![];for row in old{let (Some(i),Some(j))=(row["sourceRole"].as_u64(),row["targetRole"].as_u64())else{continue;};if (i as usize)<roles.len(){roles[i as usize]=j as usize;witnesses.push(json!({"sourceRole":j,"targetRole":i,"originalSourceParticipant":row["originalTargetParticipant"],"originalTargetParticipant":row["originalSourceParticipant"],"actualOriginalSourceParticipantOccurrence":row["actualOriginalTargetParticipantOccurrence"],"actualOriginalTargetParticipantOccurrence":row["actualOriginalSourceParticipantOccurrence"],"actualSourceParticipantLexicalEvidence":row["actualSourceParticipantLexicalEvidence"]}));}}
  if let Some(projected)=transformed(&a,&mapping(&a,&b,&roles)){pair["sourceAtom"]=json!(a);pair["targetAtom"]=json!(projected);pair["actualParticipantRoleAlignment"]["actualParticipantRoleWitnesses"]=json!(witnesses);pair["actualParticipantRoleAlignment"]["originalSourceLanguage"]=source_language;pair["actualParticipantRoleAlignment"]["originalTargetLanguage"]=target_language;}
 }pair
}
/// Keep actual concept-pair identity distinct from the spelling and role
/// permutation. A polysemous source word can have more than one legitimate
/// mapping, and new evidence for a different source sense is not a
/// contradiction of a previously validated concept-specific transform.
fn pair_concept_scope(pair:&Value)->Option<Value>{
 let source=qualified_contextual_sense(&pair["sourceCorpusSenseEvidence"])?;let target=qualified_contextual_sense(&pair["targetCorpusSenseEvidence"])?;
 Some(json!({"source":source,"target":target}))
}
fn observed_concept_scope(entry:&Value)->Option<Value>{
 let mut scope=None::<Value>;for pair in ["fit","heldout"].into_iter().flat_map(|k|entry[k].as_array().into_iter().flatten()){let next=pair_concept_scope(pair)?;if scope.as_ref().is_some_and(|v|v!=&next){return None;}scope=Some(next);}scope
}
fn explicit_concept_scope(entry:&Value)->Option<Value>{
 let explicit=&entry["actualOriginalConceptScope"];if !explicit.is_object(){return None;}observed_concept_scope(entry).filter(|v|v==explicit)
}
fn scoped_variant(family:&Value,map:&Value,scope:Option<&Value>)->String{
 if let Some(variants)=family["variants"].as_object(){if let Some((id,_))=variants.iter().find(|(_,row)|row["mapping"]==*map&&observed_concept_scope(row).as_ref()==scope){return id.clone();}}
 let legacy=map.to_string();if scope.is_none()&&family["variants"].get(&legacy).is_none(){legacy}else{json!([map,scope]).to_string()}
}
fn install_inverse(catalog:&mut Value,entry_key:&str,variant_key:&str,entry:&Value){
 if entry["status"]!="source-disjoint-validated-role-equivalence"||entry["mapping"]["sourcePredicate"]==entry["mapping"]["targetPredicate"]{return;}
 let Some(map)=inverse_mapping(&entry["mapping"])else{return;};
 let inverse_key=json!([map["sourcePredicate"],map["arity"]]).to_string();let scope=explicit_concept_scope(entry).map(|p|json!({"source":p["target"],"target":p["source"]}));
 let mut family=catalog["entries"][&inverse_key].clone();if !family.is_object(){family=json!({"sourcePredicate":map["sourcePredicate"],"arity":map["arity"],"variants":{}});}
 let variant=scoped_variant(&family,&map,scope.as_ref());if family["variants"][&variant]["status"]=="source-disjoint-validated-role-equivalence"{
  if scope.is_some()&&family["variants"][&variant]["actualOriginalConceptScope"].is_null(){family["variants"][&variant]["actualOriginalConceptScope"]=json!(scope);catalog["entries"][&inverse_key]=family;}return;
 }
 let fit=entry["fit"].as_array().into_iter().flatten().cloned().map(reversed_pair).collect::<Vec<_>>();
 let heldout=entry["heldout"].as_array().into_iter().flatten().cloned().map(reversed_pair).collect::<Vec<_>>();
 family["variants"][&variant]=json!({"mapping":map,"fit":fit,"heldout":heldout,"contrary":[],"status":"source-disjoint-validated-role-equivalence","inverseOf":{"family":entry_key,"variant":variant_key},"explicitBidirectionalRoleReplay":true,"actualOriginalConceptScope":scope});
 catalog["entries"][&inverse_key]=family;
}
fn original_language(e:&Value)->Option<&str>{let langs=e["actualIndependentNativeReadings"].as_array()?.iter().filter_map(|r|r["actualSourceLanguage"].as_str()).collect::<BTreeSet<_>>();if langs.len()==1{langs.first().copied()}else{None}}
fn admit_original_role(s:&mut Interaction,a:&Atom,e:&Value,span:&metalinguistic_pair::Span,pair:&Value)->Result<bool,String>{
 if !a.predicate.starts_with("owner-lexeme:"){return Ok(true);}if super::source_lexeme_context::visible_role_origin(s,&a.predicate).is_some(){return Ok(true);}
 let mut records=BTreeMap::<String,Value>::new();for reading in e["actualIndependentNativeReadings"].as_array().into_iter().flatten(){let row=&reading["actualOwnerRoleOrigin"];if row["actualOriginalOwnerRoleRecord"]["semanticPredicate"]!=a.predicate{continue;}records.insert(row["actualOriginalOwnerRoleRecord"].to_string(),row.clone());}if records.len()!=1{return Ok(false);}let row=records.into_values().next().unwrap();
 Ok(super::source_lexeme_context::retain_metalinguistic_role(s,&row["actualOriginalOwnerRoleRecord"],[span.start,span.end],&row["actualIndependentOwnerRoleLanguageWitness"],pair)?.is_some())
}
pub(super) fn teach(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null(){return Ok(false);}
 let original=match metalinguistic_pair::acquire(s,grant,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SOURCE")=>None,Err(e)=>return Err(e)};let Some(original)=original else{return Ok(false);};
 let left=&original.left.text;let right=&original.right.text;
 let Some((a,ae))=clause(s,&original.left,grant,cancel)?else{return Ok(false);};
 let Some((original_target,be))=clause(s,&original.right,grant,cancel)?else{return Ok(false);};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let (Some(al),Some(bl))=(original_language(&ae),original_language(&be))else{return Ok(false);};let Some((roles,alignment))=role_alignment_with_sources(&a,&original_target,al,bl,Some((left,&ae)),Some((right,&be)),memory,cancel)?else{return Ok(false);};
 let map=mapping(&a,&original_target,&roles);let Some(b)=transformed(&a,&map)else{return Ok(false);};if a==b{return Ok(false);}let entry_key=key(&a);
 if !admit_original_role(s,&a,&ae,&original.left,&original.evidence)?||!admit_original_role(s,&original_target,&be,&original.right,&original.evidence)?{return Ok(false);}
 let mut catalog=s.discourse[FIELD].clone();
 if catalog["schema"]!=SCHEMA{catalog=json!({"schema":SCHEMA,"entries":{},"retained":true});}
 let mut family=catalog["entries"][&entry_key].clone();
 if !family.is_object(){family=json!({"sourcePredicate":a.predicate,"arity":a.arguments.len(),"variants":{}});}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let ac=contextual(s,&a,left,&ae,memory,cancel)?;let bc=contextual(s,&original_target,right,&be,memory,cancel)?;
 let pair=json!({"source":s.source,"actualOriginalSourceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"sourceAtom":a,"targetAtom":b,"actualOriginalSourceAtom":a,"actualOriginalTargetAtom":original_target,"actualParticipantRoleAlignment":alignment,"actualMetalinguisticSourceScope":original.evidence,"sourceSpan":[original.left.start,original.left.end],"targetSpan":[original.right.start,original.right.end],"nativeSourceEvidence":ae,"nativeTargetEvidence":be,"sourceCorpusSenseEvidence":ac,"targetCorpusSenseEvidence":bc,"ownerExplicitEquivalence":true});
 // Even a newly manufactured lexical receipt must replay against the
 // exact original owner clauses before it can enter any fit or heldout
 // evidence inventory. A failed replay is retained as unqualified source
 // context, never a successful learned transform or asserted fact.
 if !original_pair_replays(&pair,&map){if !s.answers.is_object(){s.answers=json!({});}s.answers["actualOriginalUnqualifiedOwnerRolePair"]=json!({"actualOriginalSourcePair":pair,"actualIndependentExactRoleReplayComplete":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false});return Ok(false);}
 let scope=pair_concept_scope(&pair);let variant_key=scoped_variant(&family,&map,scope.as_ref());let mut entry=family["variants"][&variant_key].clone();
 if !entry.is_object(){entry=json!({"mapping":map,"fit":[],"heldout":[],"contrary":[],"status":"fitting-owner-equivalence"});}
 if scope.is_some(){entry["actualOriginalConceptScope"]=json!(scope);}
 let mut fit=entry["fit"].as_array().cloned().unwrap_or_default();let mut heldout=entry["heldout"].as_array().cloned().unwrap_or_default();let mut contrary=entry["contrary"].as_array().cloned().unwrap_or_default();
 let distinct=!fit.iter().chain(&heldout).chain(&contrary).any(|p|p["source"]==s.source||p["actualOriginalSourceSha256"]==pair["actualOriginalSourceSha256"]||p["sourceAtom"]["arguments"]==json!(a.arguments));
 if entry["mapping"]!=map{
  if !contrary.iter().any(|p|p["source"]==s.source){contrary.push(pair.clone());}entry["status"]=json!("refuted-by-explicit-owner-equivalence");
 }else if distinct&&entry["status"]!="refuted-by-explicit-owner-equivalence"{
  if fit.len()<2{fit.push(pair.clone());entry["status"]=json!(if fit.len()==2{"frozen-awaiting-heldout-equivalence"}else{"fitting-owner-equivalence"});}
  else{
   // The existing frozen mapping alone predicts the withheld target.
   // No target-derived permutation is installed during evaluation.
   let expected=transformed(&a,&entry["mapping"]);
   if expected.as_ref()==Some(&b){heldout.push(pair.clone());entry["status"]=json!("source-disjoint-validated-role-equivalence");}
   else{contrary.push(pair.clone());entry["status"]=json!("refuted-by-explicit-owner-equivalence");}
  }
 }
 entry["fit"]=json!(fit);entry["heldout"]=json!(heldout);entry["contrary"]=json!(contrary);
 if entry["status"]=="source-disjoint-validated-role-equivalence"&&!fit.iter().chain(&heldout).all(|p|original_pair_replays(p,&entry["mapping"])){entry["status"]=json!("source-pair-requalification-required");entry["actualPriorOriginalSourceExamplesRetainedForRequalification"]=json!(true);}
 // Competing target vocabularies may both be legitimate; only an explicit
 // contradictory role permutation for the same target relation refutes a
 // previously generalized transform. Keep the new candidate independently.
 if let Some(variants)=family["variants"].as_object_mut(){
  for (candidate,other) in variants.iter_mut(){
   if candidate==&variant_key||other["mapping"]["targetPredicate"]!=map["targetPredicate"]||other["mapping"]==map{continue;}
   if transformed(&a,&other["mapping"]).as_ref().is_some_and(|prediction|prediction!=&b){
    let other_scope=explicit_concept_scope(other).or_else(||observed_concept_scope(other));
    if let (Some(a_scope),Some(b_scope))=(&scope,&other_scope){if a_scope!=b_scope{
     // If the previous lexical mapping did not record its now-known
     // original concept, narrow its activation instead of deleting its
     // independently demonstrated source pair competence.
     if other["actualOriginalConceptScope"].is_null(){other["actualOriginalConceptScope"]=b_scope.clone();}
     other["actualRetainedCompetingOriginalConceptScope"]=json!(true);entry["actualRetainedCompetingOriginalConceptScope"]=json!(true);continue;
    }}
    if scope.is_none()&&other_scope.is_some(){
     if other["actualOriginalConceptScope"].is_null(){other["actualOriginalConceptScope"]=json!(other_scope);}
     entry["status"]=json!("unqualified-lexical-scope-conflicts-with-earlier-concept");
     entry["actualCompetingQualifiedConceptScope"]=other["actualOriginalConceptScope"].clone();continue;
    }
    let mut negative=other["contrary"].as_array().cloned().unwrap_or_default();
    if !negative.iter().any(|r|r["source"]==s.source){negative.push(pair.clone());}
    other["contrary"]=json!(negative);other["status"]=json!("refuted-by-explicit-owner-equivalence");
   }
  }
 }
 family["variants"][&variant_key]=entry.clone();let qualified=family["variants"].as_object().into_iter().flat_map(|m|m.iter()).filter(|(_,r)|r["status"]=="source-disjoint-validated-role-equivalence").map(|(id,r)|(id.clone(),r.clone())).collect::<Vec<_>>();catalog["entries"][&entry_key]=family;for (id,row) in qualified{install_inverse(&mut catalog,&entry_key,&id,&row);}if crate::cognition::workspace::serialized_extent(&catalog)?.saturating_mul(8)>memory{return Ok(false);}s.discourse[FIELD]=catalog;
 // A changed mapping catalog cannot leave canonical derived knowledge from
 // its previous qualification active while a different task is running.
 invalidate_projection_rules(s)?;
 s.meaning=json!({"act":"role-equivalence-teaching","composition":SCHEMA,"mapping":map,"explicitOwnerEquivalence":true,"externalEffectsAuthorized":false});
 s.interpretations=json!([{"meaning":s.meaning,"sourcePair":pair}]);s.answers=json!({"status":"role-equivalence-learning","learningStatus":entry["status"],"fitCount":fit.len(),"heldoutCount":heldout.len(),"candidateMapping":entry["mapping"],"sourceDisjointValidation":true,"readOnlyTransfer":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 let reply=match entry["status"].as_str(){
  Some("source-disjoint-validated-role-equivalence")=>"I independently replayed your additional example with the frozen role mapping. I can now apply this learned wording to new read-only questions.",
  Some("refuted-by-explicit-owner-equivalence")=>"That equivalence conflicts with the earlier role mapping, so I have withdrawn that learned reading.",
  Some("frozen-awaiting-heldout-equivalence")=>"I have a stable candidate role mapping from two independent examples. One separate new example will let me validate its transfer.",
  _=>"I retained the original semantic-role correspondence as a learning example.",
 };
 let local=match (original.language.as_str(),entry["status"].as_str()){("fr",Some("source-disjoint-validated-role-equivalence"))=>"Ce nouvel exemple indépendant confirme la correspondance des rôles. Je peux maintenant la réutiliser dans de nouvelles questions.",("fr",Some("refuted-by-explicit-owner-equivalence"))=>"Cette équivalence contredit la correspondance précédente. Je retire cette interprétation.",("fr",_)=>"J’ai retenu la correspondance de sens entre les deux propositions. Sa généralisation reste à vérifier.",("de",Some("source-disjoint-validated-role-equivalence"))=>"Dieses unabhängige Beispiel bestätigt die Rollenzuordnung. Ich kann sie nun auf neue Fragen übertragen.",("de",Some("refuted-by-explicit-owner-equivalence"))=>"Diese Gleichsetzung widerspricht der bisherigen Rollenzuordnung. Ich ziehe diese Interpretation zurück.",("de",_)=>"Ich habe die Bedeutungszuordnung der beiden Aussagen übernommen. Ihre Verallgemeinerung muss noch bestätigt werden.",("ja",Some("source-disjoint-validated-role-equivalence"))=>"別の例でも独立した役割の対応を確認できました。この対応を新しい読み取り専用の質問に利用できます。",("ja",Some("refuted-by-explicit-owner-equivalence"))=>"今回の対応は以前の解釈と矛盾しているため、その解釈を撤回しました。",("ja",_)=>"元の二つの文の役割の対応を保持しました。新しい文に一般化できるかは、まだ確認が必要です。",_=>reply};s.responses.push(json!({"text":local}));s.pending=None;s.phase="done".into();s.blocker=Value::Null;experience(s,"language.learned-role-equivalence",1,Some(true),Value::Null);Ok(true)
}
fn contextual_top(evidence:&Value)->Option<&str>{
 let row=evidence["actualContextRanking"]["rankings"].as_array()?.first()?;
 if row["matchedContextFeatures"].as_u64().unwrap_or(0)==0{return None;}
 row["synset"].as_str()
}
/// A contextual ranking is a retrieval signal, not semantic sense
/// qualification. Filter a transfer edge only when the actual original
/// inventory establishes one sense or independently acquired context
/// explicitly qualifies it; otherwise retain competing source senses.
fn qualified_contextual_sense(evidence:&Value)->Option<&str>{
 if let Some(id)=evidence["actualOriginalOwnerCorrectionConcept"]["actualOriginalOwnerConfirmedLocalConcept"].as_str().filter(|_|evidence["actualOriginalOwnerCorrectionConcept"]["actualRoleOccurrenceNotUniversalEquivalence"]==true){return Some(id);}
 if let Some(id)=evidence["actualOwnerSourceConceptIdentity"].as_str().filter(|v|v.starts_with("owner-lexeme:")&&evidence["actualRetainedOriginalOwnerRoleOrigin"]["semanticPredicate"]==*v&&evidence["actualOriginalOwnerLexicalIdentityNotDefinition"]==true){return Some(id);}
 if let Some(id)=evidence["actualIndependentOriginalCanonicalSense"]["actualUniqueOriginalCanonicalConcept"].as_str(){return Some(id);}
 let inventory=evidence["originalSenseInventory"].as_object();if let Some(rows)=inventory.filter(|r|r.len()==1){return rows.keys().next().map(String::as_str);}
 if evidence["actualContextRanking"]["contextualMeaningEstablished"]==true{return contextual_top(evidence);}None
}
fn original_pair_replays(row:&Value,map:&Value)->bool{
 if row["actualMetalinguisticSourceScope"].is_null(){let Ok(a)=decode::<Atom>(&row["sourceAtom"],"historical exact source role example")else{return false;};return transformed(&a,map).is_some_and(|b|row["targetAtom"]==json!(b));}
 let scope=&row["actualMetalinguisticSourceScope"];if scope["ownerExplicitEquivalence"]!=true||row["actualParticipantRoleAlignment"]["actualUniqueCompleteBipartiteRoleAlignment"]!=true||row["ownerExplicitEquivalence"]==false{return false;}
 let (Ok(a),Ok(b))=(decode::<Atom>(&row["actualOriginalSourceAtom"],"original source clause"),decode::<Atom>(&row["actualOriginalTargetAtom"],"original target clause"))else{return false;};
 if row["sourceAtom"]!=json!(a)||a.arguments.len()!=b.arguments.len()||transformed(&a,map).is_none_or(|t|row["targetAtom"]!=json!(t)){return false;}let Some(positions)=map["targetRoleFromSource"].as_array()else{return false;};
 let Some(witnesses)=row["actualParticipantRoleAlignment"]["actualParticipantRoleWitnesses"].as_array()else{return false;};if witnesses.len()!=positions.len(){return false;}
 let alignment=&row["actualParticipantRoleAlignment"];let(Some(sl),Some(tl))=(alignment["originalSourceLanguage"].as_str(),alignment["originalTargetLanguage"].as_str())else{return false;};
 if map["sourcePredicate"]!=a.predicate||map["targetPredicate"]!=b.predicate||map["polarityFlip"]!=json!(a.negative!=b.negative)||positions.iter().filter_map(Value::as_u64).collect::<BTreeSet<_>>().len()!=positions.len(){return false;}
 // The exact original paired clauses were independently interpreted before
 // owner-specified correspondence learning. Inverse mappings swap these
 // same source spans and witnesses; no new participant text is generated.
 let original_clause=|key:&str,span:&str,atom:&Atom,language:&str|{let proof=&row[key];proof["actualSource"]==row["source"]&&proof["actualOriginalContentSpan"]==row[span]&&proof["actualOriginalContentSha256"].as_str().is_some_and(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit()))&&proof["noFactAsserted"]==true&&proof["actualIndependentNativeReadings"].as_array().is_some_and(|rs|!rs.is_empty()&&rs.iter().all(|r|r["actualSourceLanguage"]==language&&r["nativeMeaning"]["act"]=="assert"&&decode::<Vec<Atom>>(&r["nativeMeaning"]["atoms"],"exact independently interpreted source atoms").is_ok_and(|v|v==vec![atom.clone()])))&&proof["actualOriginalContentText"].as_str().is_none_or(|t|proof["actualOriginalContentSha256"]==asterion_store::persistence::hash(t.as_bytes()))&&scope["actualOriginalContentSpans"].as_array().is_some_and(|spans|spans.iter().any(|r|r==&row[span]))};
 if !original_clause("nativeSourceEvidence","sourceSpan",&a,sl)||!original_clause("nativeTargetEvidence","targetSpan",&b,tl){return false;}
 for(j,index)in positions.iter().enumerate(){let Some(i)=index.as_u64().map(|n|n as usize)else{return false;};if i>=a.arguments.len()||j>=b.arguments.len(){return false;}let Some(w)=witnesses.iter().find(|r|r["sourceRole"]==json!(i)&&r["targetRole"]==json!(j))else{return false;};
  let lexical=&w["actualSourceParticipantLexicalEvidence"];let(Some(x),Some(y))=(a.arguments[i].as_str(),b.arguments[j].as_str())else{return false;};if w["originalSourceParticipant"]!=a.arguments[i]||w["originalTargetParticipant"]!=b.arguments[j]{return false;}
  let reopen=|key:&str,native_key:&str,atom:&Atom,slot:usize,language:&str,fallback:&str|->Option<String>{let original=&w[key];if original.is_null(){return Some(fallback.to_owned());}let native=&row[native_key];let text=native["actualOriginalContentText"].as_str()?;let exact=native_source_occurrence(native,text,atom,slot,language).ok().flatten()?;if exact!=*original{return None;}Some(exact["actualOriginalSourceParticipantSurface"].as_str()?.to_owned())};let(Some(raw_l),Some(raw_r))=(reopen("actualOriginalSourceParticipantOccurrence","nativeSourceEvidence",&a,i,sl,x),reopen("actualOriginalTargetParticipantOccurrence","nativeTargetEvidence",&b,j,tl,y))else{return false;};
  if lexical["actualExactOriginalParticipantLabel"]==true{if a.arguments[i]!=b.arguments[j]||lexical["actualSameOriginalSourceLanguage"]==true&&sl!=tl{return false;}}
  else if !super::cross_context_correction::exact_nominal_alignment_receipt_live(lexical,&raw_l,&raw_r,sl,tl){return false;}
 }true
}
fn pair_origin_roots(pair:&Value)->BTreeSet<String>{["sourceCorpusSenseEvidence","targetCorpusSenseEvidence"].into_iter().filter_map(|k|pair[k]["actualRetainedOriginalOwnerRoleOrigin"]["originalSource"].as_str().filter(|v|registered_utterance(v)).map(str::to_owned)).collect()}
fn live_pair_origins(s:&Interaction,pair:&Value)->bool{
 [("sourceAtom","sourceCorpusSenseEvidence"),("targetAtom","targetCorpusSenseEvidence")].into_iter().all(|(a,e)|{let predicate=pair[a]["predicate"].as_str().unwrap_or("");if !predicate.starts_with("owner-lexeme:"){return true;}let origin=&pair[e]["actualRetainedOriginalOwnerRoleOrigin"];origin["semanticPredicate"]==predicate&&super::source_lexeme_context::retained_role_origin(s,origin)})
}
fn live_entry_origins(s:&Interaction,entry:&Value)->bool{["fit","heldout"].into_iter().flat_map(|key|entry[key].as_array().into_iter().flatten()).all(|pair|live_pair_origins(s,pair))}
fn exact_predicate_inventory(s:&Interaction,a:&Atom,english:&mut control_language_structure::lexical_knowledge::Bank,foreign:&mut control_language_structure::interlingual_bank::Bank,c:&AtomicBool)->Result<Option<(BTreeSet<String>,Value)>,String>{
 if let Some(owner)=original_owner_sense(s,a){let ids=BTreeSet::from([owner]);return Ok(Some((ids,json!({"actualRetainedSourceOwnerConcept":super::source_lexeme_context::visible_role_origin(s,&a.predicate)}))));}
 if let Some((language,lemma))=original_foreign_lexeme(a){
  if a.predicate.starts_with("ja:unmarked:"){let profile=match control_language_structure::case_role_runtime::get(english.memory_budget().min(foreign.memory_budget())){Ok(p)=>p,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};if profile["sourceUnmarkedTransitiveVerbForms"][lemma][lemma]["occurrences"].as_u64().unwrap_or(0)==0{return Ok(None);}}
  let inv=foreign.source_lemma_evidence(language,lemma,Some("VERB"),c)?;if inv["originalUnmappedSourceSenseRows"].as_array().is_none_or(|v|!v.is_empty()){return Ok(None);}
  let observed=inv["mappedOriginalSourceSenseRows"].as_array().into_iter().flatten().flat_map(|r|r["englishSourceSynsets"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect::<BTreeSet<_>>();
  let entries=foreign.english_senses(language,lemma,Some("VERB"),c)?;let ids=entries.iter().filter_map(|r|r["englishSourceSynset"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();if ids!=observed||ids.is_empty(){return Ok(None);}
  return Ok(Some((ids,json!({"actualCompleteOriginalForeignSenseInventory":inv,"actualOriginalInterlingualSenseReceipts":entries}))));
 }
 if a.predicate.contains(':'){return Ok(None);}let senses=english.original_candidates(&a.predicate,"v",c)?;if senses.is_empty(){return Ok(None);}Ok(Some((senses.keys().cloned().collect(),json!({"actualOriginalEnglishSenseInventory":senses}))))
}
/// Reopen one exact owner-confirmed correction concept independently of
/// the source-context hypothesis that might later predict it.
fn independent_correction_concept(s:&Interaction,a:&Atom,observation:&Value,source_inventory:&BTreeSet<String>,english:&mut control_language_structure::lexical_knowledge::Bank,foreign:&mut control_language_structure::interlingual_bank::Bank,memory:u64,c:&AtomicBool)->Result<Option<(String,Value)>,String>{
 let Ok(target)=decode::<Atom>(&observation["targetAtom"],"actual owner confirmed correction target")else{return Ok(None);};let Some((target_ids,target_receipt))=exact_predicate_inventory(s,&target,english,foreign,c)?else{return Ok(None);};let Some(concept)=target_ids.first().filter(|v|target_ids.len()==1&&source_inventory.contains(*v))else{return Ok(None);};
 let lexical=&observation["originalRoleEvidence"]["sourceLexicalMapping"];let roles=lexical["predicateWitnesses"].as_array().into_iter().flatten().filter(|w|w["originalForeignSense"]["englishSourceSynset"]==*concept&&w["canonicalRoleWitness"].is_object()).cloned().collect::<Vec<_>>();if roles.is_empty(){return Ok(None);}
 let Some((_,role_proof))=role_alignment(a,&target,a.predicate.split_once(':').map(|(l,_)|l).unwrap_or("en"),target.predicate.split_once(':').map(|(l,_)|l).unwrap_or("en"),memory,c)?else{return Ok(None);};
 Ok(Some((concept.clone(),json!({"actualOriginalOwnerCorrection":observation,"actualIndependentTargetSenseInventory":target_receipt,"actualOriginalPredicateRoleWitnesses":roles,"actualIndependentExactParticipantAlignment":role_proof}))))
}
/// Qualify recurring exact local meaning only from an independently
/// confirmed correction whose target has one original lexical concept,
/// whose source inventory contains that concept, and whose original
/// predicate-role witness agrees. Other possible senses remain unresolved.
fn correction_concept_witness(s:&Interaction,a:&Atom,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 if a.arguments.iter().any(|v|!v.is_string()){return Ok(None);}
 let observations=super::source_revision_discourse::retained_owner_role_concept_witnesses(s,a);if observations.is_empty(){return Ok(None);}
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/3);
 let Some((source_inventory,source_proof))=exact_predicate_inventory(s,a,&mut english,&mut foreign,c)?else{return Ok(None);};let mut scoped=BTreeMap::<String,Vec<Value>>::new();let mut unresolved=false;
 for observation in observations{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original owner correction concept evidence".into());}let Some((concept,proof))=independent_correction_concept(s,a,&observation,&source_inventory,&mut english,&mut foreign,memory,c)?else{unresolved=true;continue;};
  scoped.entry(concept).or_default().push(proof);
 }
 // A competing or unqualified local correction cannot silently select
 // the convenient concept. Require agreement in the complete retained
 // local correction set.
 if unresolved||scoped.len()!=1{return Ok(None);}let (sense,witnesses)=scoped.into_iter().next().unwrap();let roots=witnesses.iter().flat_map(|w|w["actualOriginalOwnerCorrection"]["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect::<BTreeSet<_>>();
 Ok(Some(json!({"actualOriginalOwnerConfirmedLocalConcept":sense,"actualQualifiedOriginalRoleTuple":a.arguments,"actualOriginalSourceSenseInventory":source_proof,"actualExactLocalCorrectionConceptWitnesses":witnesses,"actualOriginalContextSenseSources":roots,"actualRoleOccurrenceNotUniversalEquivalence":true,"worldFactsAsserted":false})))
}
/// A confirmed original lexical occurrence can constrain only the native
/// role transformation of that exact independently reopened source atom.
/// The caller has already checked the canonical source graph and span.
pub(super) fn frontier_read_mapping(s:&Interaction,atom:&Atom,certificate:&Value,role_source:&Value,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if certificate["schema"]!="asterion.control.owner-confirmed-exact-source-sense-replay/1"||certificate["actualChoiceSource"]!=s.source||certificate["actualRoleOccurrenceNotUniversalEquivalence"]!=true||certificate["externalEffectsAuthorized"]!=false||role_source["actualOriginalAtom"]!=json!(atom)||role_source["actualOriginalPredicateSpan"]!=certificate["actualOriginalPredicateSpan"]||role_source["actualOriginalSourceSha256"]!=certificate["actualOriginalSourceSha256"]||role_source["actualIndependentOriginalReadScopeComplete"]!=true{return Ok(None);}
 let Some(sense)=certificate["actualSelectedOriginalSense"].as_str()else{return Ok(None);};let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(0);if work<64{return Ok(None);}
 // An unmapped alternative in the inventory does not invalidate the
 // explicitly confirmed, exact independently mapped source concept. It
 // does not establish that the other senses are globally equivalent.
 let lexical=if let Some((language,lemma))=original_foreign_lexeme(atom){
  if atom.predicate.starts_with("ja:unmarked:"){let profile=match control_language_structure::case_role_runtime::get(memory/4){Ok(p)=>p,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};if profile["sourceUnmarkedTransitiveVerbForms"][lemma][lemma]["occurrences"].as_u64().unwrap_or(0)==0{return Ok(None);}}
  let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/3);let original=match bank.source_lemma_evidence(language,lemma,Some("VERB"),c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};let senses=match bank.english_senses(language,lemma,Some("VERB"),c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
  let matched=senses.into_iter().filter(|v|v["englishSourceSynset"]==sense&&v["exactSharedOriginalIli"]==true).collect::<Vec<_>>();if matched.is_empty(){if original["originalSourceLemmaAttested"]==true&&original["originalUnmappedSourceSenseRows"].as_array().is_some_and(Vec::is_empty)&&!original["mappedOriginalSourceSenseRows"].as_array().into_iter().flatten().any(|r|r["englishSourceSynsets"].as_array().is_some_and(|ids|ids.iter().any(|id|id==sense))){return Ok(Some(json!({"actualSourceConceptIndependentlyIncompatible":true,"actualExactExcludedOriginalForeignSenseInventory":original,"actualOriginalCandidateAtom":atom,"actualSelectedOriginalSense":sense})));}return Ok(None);}
  if matched.iter().any(|r|r["englishOriginalConcept"]["originalSynsetFileSha256"]!=certificate["actualOriginalLexicalSource"]["originalSynsetFileSha256"]){return Ok(None);}json!({"actualOriginalForeignLemmaInventory":original,"actualExactSharedSourceConcept":matched})
 }else{if atom.predicate.contains(':'){return Ok(None);}let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/3);let inv=match bank.original_candidates(&atom.predicate,"v",c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};if !inv.contains_key(sense){return Ok((!inv.is_empty()).then(||json!({"actualSourceConceptIndependentlyIncompatible":true,"actualExactExcludedOriginalEnglishSenseInventory":inv,"actualOriginalCandidateAtom":atom,"actualSelectedOriginalSense":sense})));}let Some(concept)=bank.original_concept(sense,c)?else{return Ok(None);};if concept["originalSynsetFileSha256"]!=certificate["actualOriginalLexicalSource"]["originalSynsetFileSha256"]{return Ok(None);}json!({"actualOriginalEnglishSenseInventory":inv,"actualOriginalExactSourceConcept":concept})};
 let (graph,extent)=closure::Graph::compile_reachable(s,atom,memory,c)?;if !graph.has(atom){return Ok(None);}let mut search=closure::Search::new(&graph,atom,Some(sense.into()));search.advance(&graph,work,memory.saturating_sub(extent),c)?;if !search.complete(){return Ok(Some(json!({"actualSourceConceptMappingIncomplete":true,"actualWorkConsumed":search.work(),"actualSelectedOriginalSourceConcept":sense,"actualOriginalCandidateAtom":atom})));}
 let rows=search.concept_candidates(&graph)?;let direct=rows.iter().filter(|r|r["actualPathLength"]==1).collect::<Vec<_>>();let [selected]=direct.as_slice()else{return Ok(None);};let target=decode::<Atom>(&selected["atom"],"actual original confirmed source role result")?;let mut path=selected["mappingPath"].clone();let Some(edges)=path.as_array_mut()else{return Ok(None);};if edges.is_empty()||edges.iter().any(|e|!e["actualIndependentlyPairedConceptTransition"].is_object()){return Ok(None);}
 // Every semantic transition is still source-disjoint independently
 // established; the owner confirmation only binds its original input
 // concept for this occurrence.
 let owner_roots=certificate["actualOriginalContextSenseSources"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|r|registered_utterance(r)).collect::<Vec<_>>();edges[0]["actualOriginalContextSenseSources"]=json!(owner_roots);edges[0]["actualOriginalFrontierSenseEvidence"]=certificate.clone();edges[0]["actualIndependentOriginalPredicateOccurrence"]=role_source.clone();
 Ok(Some(json!({"originalAtom":atom,"transformedAtom":target,"mappingPath":path,"mappingPathLength":selected["actualPathLength"],"actualOriginalConfirmedConcept":sense,"actualOriginalConfirmedConceptLexicalEvidence":lexical,"actualOriginalSourceSpecificPredicateWitness":role_source,"actualExactOwnerSourceChoice":certificate,"actualFiniteSemanticStateClosureComplete":true,"actualAllRoleAndPolarityTransitionsSourcePaired":true,"actualAllReachableQualifiedConceptCandidates":rows,"actualCandidateSelectionIndependentOfAnswerProof":true,"sourceDisjointValidated":true,"worldFactsAsserted":false,"actualNoGlobalLexicalRuleEstablished":true,"actualWorkConsumed":search.work()})))
}

pub(super) fn frontier_mapping_live(s:&Interaction,original:&Atom,target:&Atom,sense:&str,path:&Value)->Result<bool,String>{closure::frontier_concept_path_live(s,original,target,sense,path)}

fn independently_qualified_fact_context(s:&Interaction,f:&Fact,memory:u64,c:&AtomicBool)->Result<Value,String>{
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/3);
 if let Some((ids,proof))=exact_predicate_inventory(s,&f.atom,&mut english,&mut foreign,c)?{if ids.len()==1{return Ok(json!({"actualIndependentlyQualifiedFactConcept":ids.first(),"actualOriginalSourceLexicalInventory":proof,"actualOriginalFactConceptSourceRoots":f.sources}));}}
 // Do not impose a local role correction on a different occurrence of
 // the same words. Source-bound fact evidence must originate in the
 // actual correction evidence itself.
 if let Some(w)=correction_concept_witness(s,&f.atom,memory,c)?{let roots=w["actualOriginalContextSenseSources"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();if f.sources.iter().any(|v|roots.contains(v.as_str())){return Ok(json!({"actualIndependentlyQualifiedFactConcept":w["actualOriginalOwnerConfirmedLocalConcept"],"actualOriginalOwnerCorrectionConcept":w,"actualOriginalFactConceptSourceRoots":roots}));}}
 Ok(Value::Null)
}
fn original_owner_sense(s:&Interaction,a:&Atom)->Option<String>{a.predicate.starts_with("owner-lexeme:").then(||super::source_lexeme_context::visible_role_origin(s,&a.predicate)).flatten().map(|_|a.predicate.clone())}
fn validated_entry(catalog:&Value,entry:&Value)->bool{
 if entry["status"]!="source-disjoint-validated-role-equivalence"||entry["actualOriginalConceptScope"].is_object()&&explicit_concept_scope(entry).is_none(){return false;}
 if let Some(parent)=entry["inverseOf"].as_object(){let Some(f)=parent.get("family").and_then(Value::as_str)else{return false;};let Some(v)=parent.get("variant").and_then(Value::as_str)else{return false;};let original=&catalog["entries"][f]["variants"][v];if original["status"]!="source-disjoint-validated-role-equivalence"||inverse_mapping(&original["mapping"]).as_ref()!=Some(&entry["mapping"]){return false;}for key in ["fit","heldout"]{let roots=|r:&Value|r[key].as_array().into_iter().flatten().filter_map(|p|p["source"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();if roots(original).is_disjoint(&roots(entry)){return false;}}if let Some(scope)=explicit_concept_scope(original){if explicit_concept_scope(entry)!=Some(json!({"source":scope["target"],"target":scope["source"]})){return false;}}}
 let Some(fit)=entry["fit"].as_array().filter(|v|v.len()>=2)else{return false;};let Some(held)=entry["heldout"].as_array().filter(|v|!v.is_empty())else{return false;};if fit.iter().chain(held).all(|row|row["actualMetalinguisticSourceScope"].is_object())||["sourcePredicate","targetPredicate"].into_iter().any(|k|entry["mapping"][k].as_str().is_some_and(|p|p.starts_with("owner-lexeme:"))){let hashes=fit.iter().chain(held).filter_map(|row|row["actualOriginalSourceSha256"].as_str().filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit()))).collect::<BTreeSet<_>>();let tuples=fit.iter().chain(held).map(|row|row["sourceAtom"]["arguments"].to_string()).collect::<BTreeSet<_>>();if hashes.len()!=fit.len()+held.len()||tuples.len()!=fit.len()+held.len(){return false;}}let roots=fit.iter().chain(held).filter_map(|r|r["source"].as_str().filter(|v|registered_utterance(v))).collect::<BTreeSet<_>>();roots.len()==fit.len()+held.len()&&fit.iter().chain(held).all(|p|original_pair_replays(p,&entry["mapping"]))
}
/// Compose independently validated semantic-role mappings as a bounded graph.
/// Each edge must retain its own original fit/heldout proof; only actual
/// matching source facts justify the resulting read-only query projection.
pub(super) fn apply(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{query_transfer::prepare(s,grant,cancel)}
pub(super) fn choose_transfer(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{query_transfer::choose(s,grant,cancel)}

pub(super) fn roots(s:&Interaction)->BTreeSet<String>{
 let mut roots=context_sense_acquisition::roots(s);if let Some(entries)=s.discourse[FIELD]["entries"].as_object(){
  for family in entries.values(){for entry in family["variants"].as_object().into_iter().flat_map(|m|m.values()){for pair in ["fit","heldout","contrary"].into_iter().flat_map(|key|entry[key].as_array().into_iter().flatten()){
   if let Some(v)=pair["source"].as_str().filter(|v|registered_utterance(v)){roots.insert(v.to_owned());}roots.extend(pair_origin_roots(pair));
  }}}
 }
 roots
}

pub(super) fn reply(s:&Interaction)->Option<String>{
 if matches!(s.language.as_str(),"fr"|"de")||s.meaning["act"]!="query"||!s.meaning["roleEquivalenceTransfer"].is_array()||s.answers["closureComplete"]!=true{return None;}
 match s.answers["status"].as_str()?{
  "unknown"=>Some("I couldn't establish that relationship using the learned equivalent wording.".into()),
  "refuted"=>Some("The evidence contradicts that relationship under the learned equivalent wording.".into()),
  "supported"=>{let mut names=BTreeSet::new();for row in s.answers["solutions"].as_array().into_iter().flatten(){for v in row["bindings"].as_object().into_iter().flat_map(|m|m.values()){if let Some(name)=v.as_str(){names.insert(scoped_subject_label(s,name));}}}Some(if names.is_empty(){"Yes, using the validated equivalent wording.".into()}else{format!("{}.",names.into_iter().collect::<Vec<_>>().join(", "))})},_=>None
 }
}

/// Correction proposals require the same independently validated mappings as
/// queries, but a corrected target need not already be true: the affected
/// owner fact and replacement are separate objects. This search does not
/// mutate either object or assume a proposed target is supported.
/// Independent contextual role transfer needs the same finite qualified
/// source closure as ordinary query transfer, under renewable physical
/// work. Never select one target relation from a partially searched graph.
pub(super) fn has_original_role_mapping(s:&Interaction,predicate:&str,arity:usize)->bool{let key=json!([predicate,arity]).to_string();s.discourse[FIELD]["entries"][&key]["variants"].as_object().is_some_and(|v|v.values().any(|e|validated_entry(&s.discourse[FIELD],e)&&live_entry_origins(s,e)))}
/// Scheduling-only successors of an actual retained role relation.
/// Source-disjoint qualification and live origins are re-opened, but the
/// relation must still be independently proved in its original scope.
pub(super) fn condition_dependency_targets(s:&Interaction,predicate:&str,arity:usize)->BTreeSet<(String,usize)>{
 let catalog=&s.discourse[FIELD];let key=json!([predicate,arity]).to_string();let mut result=BTreeSet::new();
 for entry in catalog["entries"][&key]["variants"].as_object().into_iter().flat_map(|m|m.values()){
  if !validated_entry(catalog,entry)||!live_entry_origins(s,entry){continue;}let mapping=&entry["mapping"];
  if mapping["sourcePredicate"]!=predicate||mapping["arity"].as_u64()!=Some(arity as u64){continue;}
  if let Some(target)=mapping["targetPredicate"].as_str(){result.insert((target.to_owned(),arity));}
 }result
}
/// A read-only native scoped proposition can consume a source-disjoint
/// correction-derived map, without promoting it into the canonical
/// equivalence/fact-projection catalog or correction authority path.
pub(super) fn has_scoped_contextual_role_evidence(s:&Interaction,predicate:&str,arity:usize)->bool{
 has_original_role_mapping(s,predicate,arity)||super::source_revision_discourse::retained_owner_role_concept_observations(s).iter().any(|r|r["foreignAtom"]["predicate"]==predicate&&r["foreignAtom"]["arguments"].as_array().is_some_and(|v|v.len()==arity))
}
pub(super) fn contextual_projection(s:&Interaction,original:&Atom,language:&str,cursor:&mut Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{contextual_projection_with_sense(s,original,language,None,cursor,grant,c)}
pub(super) fn contextual_projection_with_sense(s:&Interaction,original:&Atom,language:&str,sense:Option<String>,cursor:&mut Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 contextual_projection_inner(s,original,language,sense,cursor,grant,c,false)
}
pub(super) fn scoped_readonly_projection_with_sense(s:&Interaction,original:&Atom,language:&str,sense:String,cursor:&mut Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 contextual_projection_inner(s,original,language,Some(sense),cursor,grant,c,true)
}
fn contextual_projection_inner(s:&Interaction,original:&Atom,language:&str,sense:Option<String>,cursor:&mut Value,grant:&Value,c:&AtomicBool,read_only_scoped:bool)->Result<Value,String>{
 const SCHEMA:&str="asterion.control.renewable-contextual-role-projection/1";
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(0);
 let source_correction_candidate=read_only_scoped&&super::source_revision_discourse::retained_owner_role_concept_observations(s).iter().any(|r|r["foreignAtom"]["predicate"]==original.predicate&&r["foreignAtom"]["arguments"].as_array().is_some_and(|v|v.len()==original.arguments.len()));
 let compiled=if source_correction_candidate{closure::Graph::compile_query(s,std::slice::from_ref(original),memory,c).and_then(|g|{let extent=g.actual_extent()?;if extent>memory/2{return Err(format!("E_RESOURCE: contextual correction role graph needs {} bytes",extent.saturating_mul(2)));}Ok((g,extent))})}else{closure::Graph::compile_reachable(s,original,memory,c)};
 let (graph,extent)=match compiled{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Ok(json!({"state":"suspended","workThisGrant":0,"blocker":{"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else{"native-concept-resource"},"detail":e,"actualQualifiedRoleCatalogRetained":true}})),Err(e)=>return Err(e)};
 if !graph.has(original){if !cursor.is_null(){return Err("E_CONTINUATION: original contextual role source qualification was withdrawn".into());}*cursor=Value::Null;return Ok(json!({"state":"complete","workThisGrant":0,"candidates":[],"actualCompleteSourceRoleStates":true}));}
 let binding=digest("control.contextual-source-role-projection",&json!([s.source,s.source_text_origin_offset,s.knowledge.revision,s.time,original,language,sense,graph.identity,read_only_scoped,super::super::meaning_context::project_identity(s)]))?;
 let mut search=if cursor.is_null(){closure::Search::new(&graph,original,sense.or_else(||original_owner_sense(s,original)))}else{if cursor["schema"]!=SCHEMA||cursor["binding"]!=binding||cursor["digest"]!=digest("control.contextual-role-search-cursor",&cursor["search"])?{return Err("E_CONTINUATION: original contextual role projection changed".into());}decode::<closure::Search>(&cursor["search"],"renewable contextual source role closure")?};
 let before=search.work();let blocker=search.advance(&graph,work,memory.saturating_sub(extent),c)?;let used=search.work().saturating_sub(before);if !search.complete(){let state=json!(search);*cursor=json!({"schema":SCHEMA,"binding":binding,"search":state,"digest":digest("control.contextual-role-search-cursor",&state)?});return Ok(json!({"state":"suspended","workThisGrant":used,"blocker":blocker}));}
 let candidates=search.candidates(&graph)?;let concepts=search.concept_candidates(&graph)?;*cursor=Value::Null;Ok(json!({"state":"complete","workThisGrant":used,"candidates":candidates,"actualSourceQualifiedConceptCandidates":concepts,"actualCompleteSourceRoleStates":true}))
}
pub(super) fn correction_candidates(s:&Interaction,original:&Atom,cancel:&AtomicBool)->Vec<Value>{closure::complete_candidates(s,original,cancel)}
/// Independently learned equivalence may reverse grammatical polarity or
/// reorder argument roles while preserving original semantic meaning.
fn unmarked_scope_crossing(path:&Value)->bool{path.as_array().into_iter().flatten().any(|edge|{let map=&edge["mapping"];let source=map["sourcePredicate"].as_str().is_some_and(|v|v.starts_with("ja:unmarked:"));let target=map["targetPredicate"].as_str().is_some_and(|v|v.starts_with("ja:unmarked:"));source!=target||(source||target)&&map["polarityFlip"]==true})}
pub(super) fn replays_mapping_path(original:&Atom,target:&Atom,path:&Value)->bool{
 let Some(rows)=path.as_array().filter(|v|!v.is_empty())else{return false;};let mut atom=original.clone();
 for edge in rows{if edge["sourceDisjointValidated"]!=true||edge["inputAtom"]!=json!(atom){return false;}let Some(next)=transformed(&atom,&edge["mapping"])else{return false;};if edge["outputAtom"]!=json!(next){return false;}atom=next;}atom==*target
}


const PROJECTION_PREFIX:&str="source-role-projection:";
const PROJECTION_STATE:&str="sourceRoleProjectionState";
pub(super) fn invalidate_projection_rules(s:&mut Interaction)->Result<(),String>{let stale=s.knowledge.rules.iter().filter(|r|r.id.starts_with(PROJECTION_PREFIX)).map(|r|r.id.clone()).collect::<BTreeSet<_>>();if !stale.is_empty(){s.knowledge.revise(&BTreeSet::new(),&stale,vec![],vec![])?;}s.discourse.as_object_mut().map(|m|m.remove(PROJECTION_STATE));clear_transfer_cursors(s);Ok(())}
fn mapping_path_still_admitted(s:&Interaction,path:&Value)->bool{
 let Some(rows)=path.as_array().filter(|v|!v.is_empty())else{return false;};rows.iter().all(|edge|{let map=&edge["mapping"];let(Some(predicate),Some(arity))=(map["sourcePredicate"].as_str(),map["arity"].as_u64())else{return false;};let key=json!([predicate,arity]).to_string();s.discourse[FIELD]["entries"][&key]["variants"].as_object().into_iter().flat_map(|m|m.values()).any(|entry|entry["mapping"]==*map&&validated_entry(&s.discourse[FIELD],entry)&&live_entry_origins(s,entry)&&explicit_concept_scope(entry).is_none_or(|scope|edge["actualSourceSenseConstraint"]==scope["source"]&&edge["actualTargetSenseConstraint"]==scope["target"])&&[("fitSources","fit"),("heldoutSources","heldout")].into_iter().all(|(from,to)|edge[from].as_array().is_some_and(|roots|!roots.is_empty()&&roots.iter().all(|r|entry[to].as_array().into_iter().flatten().any(|pair|pair["source"]==*r)))))})
}

/// Revalidate an exact source role permutation used by a proposed repair.
/// Both the algebraic path and every original independently admitted
/// mapping source must be live; a target label alone is insufficient.
pub(super) fn qualified_mapping_path_live(s:&Interaction,original:&Atom,target:&Atom,path:&Value)->bool{replays_mapping_path(original,target,path)&&mapping_path_still_admitted(s,path)}

pub(super) fn retained_query_mapping_live(s:&Interaction,row:&Value)->bool{
 if row["sourceDisjointValidated"]!=true||row["worldFactsAsserted"]!=false{return false;}let(Ok(original),Ok(target))=(decode::<Atom>(&row["originalAtom"],"retained original query role"),decode::<Atom>(&row["transformedAtom"],"retained mapped query role"))else{return false;};
 let validate=|path:&Value|{if let Some(sense)=row["actualOriginalConfirmedConcept"].as_str(){return frontier_mapping_live(s,&original,&target,sense,path).unwrap_or(false);}if path.as_array().into_iter().flatten().any(|e|e["actualOwnerConfirmedCorrectionTransferEvidence"].is_object()){return closure::retained_correction_role_path_live(s,&original,&target,path).unwrap_or(false);}qualified_mapping_path_live(s,&original,&target,path)};
 if !validate(&row["mappingPath"]){return false;}for branch in row["actualOriginalSourceSenseBranchProofs"].as_array().into_iter().flatten(){let path=&branch["actualExactSourceRoleMappingPath"];if let Some(sense)=row["actualOriginalConfirmedConcept"].as_str(){let Some(first)=path.as_array().and_then(|v|v.first())else{return false;};let Ok(source)=decode::<Atom>(&first["inputAtom"],"actual retained original lexical portfolio role")else{return false;};if branch["actualOriginalSourceSenseHypothesis"]!=sense||!frontier_mapping_live(s,&source,&target,sense,path).unwrap_or(false){return false;}}else if !validate(path){return false;}}true
}
/// Reuse the exact current question's independently admitted source role
/// meaning to realize its grounded answer in the original requested
/// language. The inverse presentation is scoped to the current obligation,
/// not a newly learned global synonym or a second answer-selection step.
pub(super) fn current_query_response_role(s:&Interaction,canonical:&Atom,requested_language:&str)->Result<Option<(Atom,Value)>,String>{
 if s.meaning["act"]!="query"||s.answers["closureComplete"]!=true||canonical.validate(true).is_err(){return Ok(None);}
 let original_meaning=&s.meaning["actualOriginalRoleQueryMeaning"];let Some(rows)=s.meaning["roleEquivalenceTransfer"].as_array()else{return Ok(None);};let Ok(original_queries)=decode::<Vec<Atom>>(&original_meaning["atoms"],"source-local original requested response meaning")else{return Ok(None);};let current_queries=atoms(&s.meaning)?;
 let mut candidates=BTreeMap::<String,(Atom,Vec<Value>)>::new();
 for row in rows{let(Ok(original),Ok(target))=(decode::<Atom>(&row["originalAtom"],"source-local original response proposition"),decode::<Atom>(&row["transformedAtom"],"source-local current canonical query"))else{continue;};if !original_queries.contains(&original)||!current_queries.contains(&target)||target.predicate!=canonical.predicate||target.arguments.len()!=canonical.arguments.len()||super::surface_graph::native_atom_language(&original)!=Some(requested_language){continue;}
  let opposite=target.negative!=canonical.negative;let grounded_pattern=if opposite{target.opposite()}else{target.clone()};let mut bindings=Bindings::new();if !semantic::unify_atom(&grounded_pattern,canonical,&mut bindings)?{continue;}if !retained_query_mapping_live(s,row){continue;}
  // Variable substitution must come from an actual current ground
  // answer witness. Grounded original scopes can also be presented as
  // unknown or explicitly refuted; wording alone never asserts them.
  let has_variables=target.arguments.iter().any(|v|!semantic::variables(v).is_empty());let mut witness=Value::Null;
  if has_variables{
   let mut seen=Vec::new();for result in s.answers["solutions"].as_array().into_iter().flatten(){seen.extend(result["evidence"].as_array().into_iter().flatten());}for result in s.answers["conjuncts"].as_array().into_iter().flatten(){if result["query"]==json!(target){for field in ["positive","negative"]{seen.extend(result[field].as_array().into_iter().flatten());}}}for result in s.answers["conflicts"].as_array().into_iter().flatten(){if result["query"]==json!(target){if result["positive"].is_object(){seen.push(&result["positive"]);}seen.extend(result["negative"].as_array().into_iter().flatten());}}
   let Some(known)=seen.into_iter().find(|r|r["atom"]==json!(canonical)&&r["belief"].as_str().is_some_and(|id|s.knowledge.live_relation_beliefs(&canonical.predicate,canonical.arguments.len(),s.time).any(|b|b.id==id&&b.atom==*canonical&&!b.epistemic.conditional()&&r["sources"]==json!(b.sources))))else{continue;};witness=known.clone();
  }
  let mut source=semantic::substitute_atom(&original,&bindings)?;if opposite{source=source.opposite();}if source.validate(true).is_err(){continue;}
  let mut replay=source.clone();let mut path=vec![];for edge in row["mappingPath"].as_array().into_iter().flatten(){let Some(next)=transformed(&replay,&edge["mapping"])else{path.clear();break;};path.push(json!({"actualOriginalReadOnlyMapping":edge["mapping"],"actualGroundedSourceRoleAtom":replay,"actualGroundedTargetRoleAtom":next,"actualOriginalMappingFitSources":edge["fitSources"],"actualOriginalMappingHeldoutSources":edge["heldoutSources"]}));replay=next;}
  if path.is_empty()||replay!=*canonical{continue;}let receipt=json!({"actualOriginalRequestedNativeQuery":original,"actualIndependentlySelectedCanonicalQuery":target,"actualOriginalRequestedGroundedProposition":source,"canonicalGroundedProposition":canonical,"actualGroundedQueryBindings":bindings,"actualCurrentOriginalAnswerWitness":witness,"actualExactSourceQueryRoleTransfer":row,"actualGroundedRolePathReplay":path,"actualCurrentOriginalSource":s.source,"actualCurrentOriginalSourceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualCurrentKnowledgeRevision":s.knowledge.revision,"actualOriginalQueryPolarityPreserved":!opposite,"actualExplicitCounterpartPolarityReplayed":opposite,"actualOriginalMeaningNotGloballyGeneralized":true,"actualSurfaceProjectionNotNewWorldFact":true,"externalEffectsAuthorized":false});candidates.entry(source.key()).or_insert_with(||(source,vec![])).1.push(receipt);
 }
 if candidates.len()>1{return Err("E_SCOPE: competing exact original current response roles".into());}if candidates.is_empty(){return Ok(None);}let(_, (source,proofs))=candidates.into_iter().next().unwrap();Ok(Some((source,json!({"localSourceScopeOnly":true,"globalRoleEquivalenceNotClaimed":true,"actualOriginalCurrentQuestionResponseRoleProjection":proofs,"actualOneOriginalGroundedRequestedLanguageProposition":true,"actualOriginalSemanticScopePreserved":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))))
}

/// Recover the actual original proposition used by a live learned
/// lexical-proof rule, never an association selected by answer text.
pub(super) fn live_equivalent_source_propositions(s:&Interaction,a:&Atom,belief_id:&str)->Vec<Atom>{
 let Some(b)=s.knowledge.live_relation_beliefs(&a.predicate,a.arguments.len(),s.time).find(|b|b.id==belief_id&&b.atom==*a&&!b.epistemic.conditional())else{return vec![];};let mut result=BTreeMap::new();
 for id in b.rules_used.iter().filter(|id|id.starts_with(PROJECTION_PREFIX)){
  if !s.knowledge.rules.iter().any(|r|&r.id==id){continue;}
  for receipt in s.discourse[PROJECTION_STATE]["receipts"].as_array().into_iter().flatten().filter(|r|r["ruleId"].as_str()==Some(id.as_str())&&r["canonicalAtom"]==json!(a)){
   let Ok(original)=decode::<Atom>(&receipt["originalAtom"],"actual original learned lexical proof source")else{continue;};if !replays_mapping_path(&original,a,&receipt["mappingPath"])||!mapping_path_still_admitted(s,&receipt["mappingPath"]){continue;}
   if !s.knowledge.bases.iter().any(|f|Some(f.id.as_str())==receipt["originalFactId"].as_str()&&f.atom==original&&f.valid.contains(s.time)&&!f.epistemic.conditional()){continue;}
   if original!=*a{result.insert(original.key(),original);}
  }
 }
 result.into_values().collect()
}
fn projected_belief(b:&semantic::Belief)->bool{b.rules_used.iter().any(|id|id.starts_with(PROJECTION_PREFIX))}
fn path_roots(path:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();for row in path.as_array().into_iter().flatten(){for key in ["fitSources","heldoutSources","actualOriginalLexicalOriginSources","actualOriginalContextSenseSources"]{out.extend(row[key].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|registered_utterance(v)).map(str::to_owned));}}out}
/// Make original, independently attributed foreign propositions available to
/// the shared native closure via grounded proof rules. This preserves the
/// original assertion and all mapping witnesses, never fabricates a base
/// fact, and transfers the proposition into ordinary rules, planning and
/// task conditions without requiring every caller to translate it again.
/// Only a unique independently validated canonical reading is admitted.
pub(super) fn synchronize_projections(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{projection::synchronize(s,grant,cancel)}

/// Source withdrawal affects just the mapping evidence that depended on it.
/// Unrelated equivalences and original objectives retain their identities.
pub(super) fn retained_after_retraction(s:&Interaction,removed:&BTreeSet<String>)->Value{
 let mut catalog=s.discourse[FIELD].clone();
 if catalog["schema"]!=SCHEMA{return Value::Null;}
 context_sense_acquisition::retire(&mut catalog,removed);
 if let Some(families)=catalog["entries"].as_object_mut(){for family in families.values_mut(){
  if let Some(variants)=family["variants"].as_object_mut(){for entry in variants.values_mut(){
   for name in ["fit","heldout","contrary"]{if let Some(rows)=entry[name].as_array_mut(){rows.retain(|r|r["source"].as_str().is_some_and(|id|!removed.contains(id))&&pair_origin_roots(r).is_disjoint(removed));}}
   let fits=entry["fit"].as_array().map(Vec::len).unwrap_or(0);let held=entry["heldout"].as_array().map(Vec::len).unwrap_or(0);let contrary=entry["contrary"].as_array().map(Vec::len).unwrap_or(0);
   if contrary>0{entry["status"]=json!("refuted-by-explicit-owner-equivalence");}
   else if fits<2{entry["status"]=json!("fitting-owner-equivalence");}
   else if held==0{entry["status"]=json!("frozen-awaiting-heldout-equivalence");}
   // Do not automatically restore a previously refuted mapping solely
   // because its contrary example is no longer available.
   else if entry["status"]!="source-disjoint-validated-role-equivalence"{entry["status"]=json!("source-withdrawal-requires-revalidation");}
  }}
 }}
 catalog
}

#[path="role_equivalence_learning/closure.rs"] mod closure;
#[path="role_equivalence_learning/correction_acquisition.rs"] mod correction_acquisition;
#[path="role_equivalence_learning/quantified_projection.rs"] pub(in crate::cognition::workspace::dialogue) mod quantified_projection;

#[path="role_equivalence_learning/query_transfer.rs"] mod query_transfer;
pub(super) fn transfer_cursor_roots(s:&Interaction)->BTreeSet<String>{query_transfer::roots(s)}

#[path="role_equivalence_learning/projection.rs"] mod projection;
pub(super) fn clear_transfer_cursors(s:&mut Interaction){query_transfer::clear_cursor(s);projection::clear(s);}
