//! Multilingual explicit repair authority on actual native semantic atoms.
//! Source-trained foreign grammatical roles and independently learned role
//! mappings can change an earlier owner-attributed statement without
//! requiring it to be the immediate conversation topic. Lexical-only
//! correspondences are proposals, never silent fact replacements.
use super::*;
mod historical;
const FIELD:&str="pendingCrossContextCorrection";
const SCHEMA:&str="asterion.control.cross-context-source-correction/1";
fn marker_members(sense:&Value)->Vec<String>{sense["englishOriginalConcept"]["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|w|w.to_lowercase().replace('_'," ")).collect()}
pub(super) fn marker(sense:&Value)->bool{marker_members(sense).iter().any(|w|matches!(w.as_str(),"correction"|"rectification"|"revision"|"actually"|"rather"|"no"|"in fact"))}
fn owner_target(f:&Fact,s:&Interaction)->bool{
 !f.epistemic.conditional()&&f.valid.contains(s.time)&&f.sources.first().is_some_and(|id|registered_utterance(id)&&owner_statement_id(id,&f.atom).is_ok_and(|hash|hash==f.id))
}
/// Disambiguate by actual atom identity, not recent conversational salience.
/// A negative correction must match the original arguments exactly; a
/// positive object correction may replace an old object only if unique.
fn targets(s:&Interaction,atom:&Atom)->Vec<Value>{
 if atom.arguments.len()!=2{return vec![];}
 let mut rows=s.knowledge.bases.iter().filter(|f|owner_target(f,s)&&f.atom.predicate==atom.predicate&&f.atom.arguments.len()==2&&f.atom.arguments[0]==atom.arguments[0]).collect::<Vec<_>>();
 if atom.negative||rows.iter().any(|f|f.atom.arguments==atom.arguments){
  rows.retain(|f|f.atom.arguments==atom.arguments&&f.atom.negative!=atom.negative);
 }else{rows.retain(|f|!f.atom.negative);}
 rows.into_iter().map(|f|{let alternative=atom.predicate=="be"&&f.atom.arguments!=atom.arguments;let mut row=json!({"priorFactId":f.id,"priorAtom":f.atom,"priorSources":f.sources,"replacementAtom":atom});if alternative{row["sourceLexicalMapping"]=json!({"actualDistinctClassOrPropertyNotExclusive":true,"requiresOwnerConfirmation":true,"originalForeignAtom":atom});}row}).collect()
}
fn mapping_roots(v:&Value)->BTreeSet<String>{
 let mut out=BTreeSet::new();for row in v.as_array().into_iter().flatten(){for key in ["fitSources","heldoutSources"]{out.extend(row[key].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|id|registered_utterance(id)).map(str::to_owned));}}
 out
}
fn label(v:&Value)->String{if let Some(text)=v["actualNativeCorrectionChoiceLabel"].as_str(){return text.to_owned();}if let Some(batch)=v["batchTargets"].as_array(){return batch.iter().map(label).collect::<Vec<_>>().join("; ");}let render=|a:&Value|format!("{}{}({})",if a["negative"]==true{"not "}else{""},a["predicate"].as_str().unwrap_or("?"),a["arguments"].as_array().into_iter().flatten().map(|v|v.as_str().unwrap_or("?")).collect::<Vec<_>>().join(", "));format!("{} → {}",render(&v["priorAtom"]),render(&v["replacementAtom"]))}
fn still_valid(s:&Interaction,row:&Value)->bool{
 if let Some(batch)=row["batchTargets"].as_array(){let ids=batch.iter().filter_map(|r|r["priorFactId"].as_str()).collect::<BTreeSet<_>>();return !batch.is_empty()&&ids.len()==batch.len()&&batch.iter().all(|r|still_valid(s,r));}
 let Ok(atom)=decode::<Atom>(&row["replacementAtom"],"cross-context repair replacement")else{return false;};
 if row["actualSourceClassConceptMapping"]==true{let revision=&row["sourceLexicalMapping"]["actualOriginalConceptIdentityEvidence"]["interlingualSourcePackRevision"];if control_language_structure::interlingual_bank::status().ok().is_none_or(|v|v["revision"]!=*revision){return false;}}
 targets(s,&atom).iter().any(|r|r["priorFactId"]==row["priorFactId"]&&r["priorAtom"]==row["priorAtom"]&&r["priorSources"]==row["priorSources"])
}
fn choose(s:&mut Interaction,record:&Value,row:&Value,confirmed:bool)->Result<bool,String>{
 if !referent_context::correction_references_live(s,&record["foreignMeaning"])||!still_valid(s,row){reject(s,"correction-target-changed",json!({"earlierFactPreserved":true}));return Ok(true);}
 let original=record["originalSource"].as_str().ok_or("E_CORRECTION: missing source")?;
 if !registered_utterance(original){return Err("E_CORRECTION: not an attributed repair".into());}
 let mut roots=mapping_roots(&row["mappingPath"]);roots.insert(original.to_owned());roots.extend(role_discourse::roots(&record["foreignMeaning"]));roots.extend(multilingual_references::roots(&record["foreignMeaning"]));roots.extend(row["contextualExactRepair"]["referenceSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 let mut meaning=record["foreignMeaning"].clone();
 if let Some(batch)=row["batchTargets"].as_array(){meaning["atoms"]=json!(batch.iter().map(|r|r["replacementAtom"].clone()).collect::<Vec<_>>());meaning["supersedesFacts"]=json!(batch);for r in batch{roots.extend(mapping_roots(&r["mappingPath"]));roots.extend(r["contextualExactRepair"]["referenceSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}}
 else{meaning["atoms"]=json!([row["replacementAtom"]]);meaning["supersedesFact"]=row["priorFactId"].clone();}
 meaning["crossContextCorrection"]=json!({"schema":SCHEMA,"originalText":record["originalText"],"originalSource":original,"language":record["language"],"originalMeaning":record["foreignMeaning"],"originalMarkerEvidence":record["markerEvidence"],"originalClauseSpan":record["clauseSpan"],"target":row,"ownerConfirmedReading":confirmed,"targetRevalidated":true,"referenceSources":roots,"priorWorldFactReplacedOnly":true,"externalEffectsAuthorized":false});
 meaning["clarifiedBy"]=json!({"kind":"cross-context-owner-repair","source":original,"referenceSources":roots});
 s.discourse.as_object_mut().map(|d|d.remove(FIELD));s.language=record["language"].as_str().unwrap_or("en").to_owned();
 s.meaning=meaning;s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":original,"acceptedRepairSource":s.source}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;
 experience(s,"language.cross-context-owner-correction",1,Some(true),Value::Null);Ok(true)
}
fn offer(s:&mut Interaction,mut record:Value,mut rows:Vec<Value>,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !s.discourse.is_object(){s.discourse=json!({});}let language=record["language"].as_str().unwrap_or("en").to_owned();let old=std::mem::replace(&mut s.language,language.clone());let prepared=(||{let mut budget=8usize;for row in &mut rows{let targets=row["batchTargets"].as_array().cloned().unwrap_or_else(||vec![row.clone()]);if targets.len().saturating_mul(2)>budget{continue;}let mut parts=vec![];for target in targets{let (Ok(a),Ok(b))=(decode::<Atom>(&target["priorAtom"],"original correction choice"),decode::<Atom>(&target["replacementAtom"],"replacement correction choice"))else{continue;};budget=budget.saturating_sub(2);let realize=|atom:&Atom|if language=="en"{realize_scoped_leaf(s,&json!(atom),grant,cancel)}else{surface_graph::realize_multilingual(s,atom,grant,cancel).map(|v|v.and_then(|r|r["text"].as_str().map(str::to_owned)))};if let (Some(a),Some(b))=(realize(&a)?,realize(&b)?){parts.push(match language.as_str(){"fr"=>format!("Remplacer : {a} Par : {b}"),"de"=>format!("Ersetzen: {a} Durch: {b}"),"ja"=>format!("訂正前：{a} 訂正後：{b}"),_=>format!("Replace: {a} With: {b}")});}}let count=row["batchTargets"].as_array().map(Vec::len).unwrap_or(1);if parts.len()==count{row["actualNativeCorrectionChoiceLabel"]=json!(parts.join(" "));}}Ok::<_,String>(())})();s.language=old;prepared?;
 let labels=rows.iter().map(label).collect::<Vec<_>>();record["choices"]=json!(rows);s.discourse[FIELD]=record;let intro=match language.as_str(){"fr"=>"Quelle déclaration précédente corrigez-vous ?","de"=>"Welche frühere Aussage korrigierst du?","ja"=>"どの以前の記述を訂正しますか？",_=>"Which earlier statement are you correcting?"};
 s.responses.push(json!({"text":format!("{intro}\n{}",labels.iter().enumerate().map(|(i,l)|format!("{}. {l}",i+1)).collect::<Vec<_>>().join("\n")),"state":"clarification"}));s.language=language;
 reject(s,"cross-context-correction-selection",json!({"options":labels,"earlierFactsPreserved":true}));Ok(true)
}
fn read_marker(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let raw=s.text.trim();let Some(delimiter)=raw.find([',',':','、','：'])else{return Ok(None);};
 let prefix=raw[..delimiter].trim();let delimiter_len=raw[delimiter..].chars().next().map(char::len_utf8).unwrap_or(1);let clause=raw[delimiter+delimiter_len..].trim();
 if prefix.is_empty()||prefix.chars().count()>40||prefix.split_whitespace().count()>4||clause.is_empty()||clause.ends_with(['?','？']){return Ok(None);}
 let selection=automatic_language::candidates(s,grant)?;
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let min=control_language_structure::lexical_knowledge::minimum_verification_memory()?;if memory/4<min{return Ok(None);}
 let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let mut candidates=vec![];
 if matches!(s.language.as_str(),"en"|"auto"){
  let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut anchors=BTreeSet::new();for (w,p) in [("correction","n"),("rectification","n"),("revision","n"),("actually","r"),("rather","r"),("in fact","r"),("no","r")]{anchors.extend(english.original_candidates(w,p,cancel)?.into_keys());}
  let mut evidence=vec![];for p in ["n","r"]{for id in english.original_candidates(&prefix.to_lowercase(),p,cancel)?.into_keys().filter(|v|anchors.contains(v)){if let Some(row)=english.original_concept(&id,cancel)?{evidence.push(row);}}}
  if !evidence.is_empty(){if let Some(row)=open_dialogue::repair_reading(s,clause,memory,cancel)?{
   let start=s.text.find(raw).unwrap_or(0)+raw[delimiter+delimiter_len..].find(clause).unwrap_or(0)+delimiter+delimiter_len;
   candidates.push(json!({"schema":SCHEMA,"originalSource":s.source,"originalText":s.text,"language":"en","foreignMeaning":row["meaning"],"markerEvidence":{"originalMarkerText":prefix,"originalSourceLexicalSenses":evidence,"delimitedRepairMarker":true,"sourceClauseRoleReceipt":row["sourceEvidence"]},"clauseSpan":[start,start+clause.len()]}));
  }}
 }
 for language in selection.languages.iter().filter(|v|matches!(v.as_str(),"fr"|"de"|"ja")){
  let senses=bank.english_senses(language,&prefix.to_lowercase(),None,cancel)?;
  let witnesses=senses.into_iter().filter(marker).collect::<Vec<_>>();if witnesses.is_empty(){continue;}
  let reading=if language=="ja"{japanese_roles::read(s,clause,grant,cancel)?}else{let ordinary=foreign_roles::repair_reading(s,clause,language,grant,cancel)?;if ordinary.is_some(){ordinary}else{interlingual_class::repair_reading(s,clause,language,grant,cancel)?}};
  let Some(row)=reading else{continue;};if row["meaning"]["act"]!="assert"||row["sourceEvidence"]["completeSourceCoverage"]!=true{continue;}
  let lemma=row["sourceEvidence"]["sourceLemma"].as_str().unwrap_or_default();
  let Some(language_evidence)=automatic_language::lexical_witness(&selection,language,lemma,row["sourceEvidence"]["sourceLexicalPart"].as_str().unwrap_or("VERB"),grant,cancel)?else{continue;};
  let start=s.text.find(raw).unwrap_or(0)+raw[delimiter+delimiter_len..].find(clause).unwrap_or(0)+delimiter+delimiter_len;
  candidates.push(json!({"schema":SCHEMA,"originalSource":s.source,"originalText":s.text,"language":language,"foreignMeaning":row["meaning"],"markerEvidence":{"originalMarkerText":prefix,"originalSourceLexicalSenses":witnesses,"delimitedRepairMarker":true,"languageEvidence":language_evidence,"sourceSenseIsNotRoleEquivalence":true},"clauseSpan":[start,start+clause.len()]}));
 }
 if candidates.len()==1{Ok(candidates.pop())}else{Ok(None)}
}
// Cross-lingual nominal identity is a source-backed *proposal*: lexical
// class overlap is not equality between real individuals. Restrict candidates
// to the actual roles of a prior owner statement, including exact polarity.
pub(super) fn nominal_equivalence(language:&str,foreign:&str,canonical:&str,inter:&mut control_language_structure::interlingual_bank::Bank,english:&mut control_language_structure::lexical_knowledge::Bank,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if foreign.eq_ignore_ascii_case(canonical){return Ok(Some(json!({"exactSourceLabel":true,"foreign":foreign,"canonical":canonical,"fullLexicalComponentCoverage":true,"uniqueComponentRoleAlignment":true})));}
 let foreign_words=foreign.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>();let canonical_words=canonical.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>();if foreign_words.len()>8||canonical_words.len()>8{return Ok(None);}
 // Retain original grammatical function-token evidence, rather than choosing
 // the last whitespace word as the head in every language. Lexical content
 // words can align in a different order when the original roles do.
 let foreign_pack=control_language_structure::multilingual_pack::get(language,8<<20).ok().flatten();let english_model=control_language_structure::embedded::model(8<<20).ok();
 let grammar=|model:Option<&control_language_structure::StructureModel>,phrase:&str|model.and_then(|m|control_language_structure::analyze(m,phrase,8<<20,cancel).ok()).map(|g|g["tokens"].as_array().into_iter().flatten().filter(|n|matches!(n["partOfSpeech"].as_str(),Some("DET"|"ADP"|"PART"|"PUNCT"))).filter_map(|n|n["surface"].as_str().map(str::to_lowercase)).collect::<BTreeSet<_>>()).unwrap_or_default();
 let fg=grammar(foreign_pack.as_ref().map(|p|&p.model),foreign);let eg=grammar(english_model,canonical);
 let forms=|word:&str,space:Option<&control_language_structure::semantic::SemanticSpace>|{let mut result=BTreeSet::from([word.to_owned()]);if let Some(sp)=space{result.extend(sp.lemmas(word));}if let Some(stem)=word.strip_suffix('s').filter(|v|v.len()>1){result.insert(stem.into());}result};
 let mut f_cache=BTreeMap::<String,Vec<Value>>::new();let mut e_cache=BTreeMap::<String,BTreeSet<String>>::new();let mut f_rows=vec![];let mut e_rows=vec![];
 for word in &foreign_words{let mut row=vec![];for form in forms(word,foreign_pack.as_ref().and_then(|p|p.model.semantic.as_ref())).into_iter().take(6){if !f_cache.contains_key(&form){f_cache.insert(form.clone(),inter.english_senses(language,&form,Some("NOUN"),cancel)?);}for sense in &f_cache[&form]{row.push((form.clone(),sense.clone()));}}f_rows.push(row);}
 for word in &canonical_words{let mut row=vec![];for form in forms(word,english_model.and_then(|m|m.semantic.as_ref())).into_iter().take(6){if !e_cache.contains_key(&form){e_cache.insert(form.clone(),english.original_candidates(&form,"n",cancel)?.into_keys().collect());}for sense in &e_cache[&form]{row.push((form.clone(),sense.clone()));}}e_rows.push(row);}
 let mut evidence=vec![];let mut edges=BTreeMap::<usize,BTreeSet<usize>>::new();
 for (i,fs) in f_rows.iter().enumerate(){for (j,es) in e_rows.iter().enumerate(){for (form,original) in fs{for (canonical_form,id) in es{if original["englishSourceSynset"].as_str()==Some(id.as_str()){edges.entry(i).or_default().insert(j);if evidence.len()<96{evidence.push(json!({"foreignSourceWord":form,"canonicalSourceWord":canonical_form,"foreignOriginalTokenIndex":i,"canonicalOriginalTokenIndex":j,"originalSharedIli":original,"roleLexicalEquivalenceNotReferentIdentity":true}));}}}}}
 }
 if evidence.is_empty(){return Ok(None);}
 let foreign_content=foreign_words.iter().enumerate().filter(|(_,w)|!fg.contains(*w)).map(|(i,_)|i).collect::<Vec<_>>();let canonical_content=canonical_words.iter().enumerate().filter(|(_,w)|!eg.contains(*w)).map(|(i,_)|i).collect::<BTreeSet<_>>();
 fn match_count(i:usize,required:&[usize],target:&BTreeSet<usize>,edges:&BTreeMap<usize,BTreeSet<usize>>,used:&mut BTreeSet<usize>,n:&mut usize){if *n>=2{return;}if i==required.len(){*n+=1;return;}if let Some(options)=edges.get(&required[i]){for &j in options{if target.contains(&j)&&used.insert(j){match_count(i+1,required,target,edges,used,n);used.remove(&j);}}}}
 let mut count=0;if !foreign_content.is_empty()&&foreign_content.len()==canonical_content.len(){match_count(0,&foreign_content,&canonical_content,&edges,&mut BTreeSet::new(),&mut count);}
 Ok(Some(json!({"foreign":foreign,"canonical":canonical,"actualOriginalLexicalOverlap":evidence,"foreignOriginalGrammaticalTokens":fg,"canonicalOriginalGrammaticalTokens":eg,"foreignContentTokenIndices":foreign_content,"canonicalContentTokenIndices":canonical_content,"fullLexicalComponentCoverage":count>0,"uniqueComponentRoleAlignment":count==1,"compoundConceptOrderMayDiffer":true,"componentCoverageNotUniversalReferentIdentity":true,"ownerConfirmationRequired":true})))
}

fn independent_parallel_roles(language:&str,lemma:&str,target:&str,memory:u64)->Result<Option<Value>,String>{
 let source=match control_language_structure::parallel_argument_runtime::lookup(language,lemma,target,memory){Ok(Some(v))=>v,Ok(None)=>return Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let mut documents=BTreeSet::new();let mut examples=vec![];
 for row in source["actualSourceExamples"]["shownEvents"].as_array().into_iter().flatten(){
  let Some(doc)=row["document"].as_str()else{continue;};let has=|role:&str|row["roles"].as_array().into_iter().flatten().any(|r|r["sourceRole"]==role&&r["targetRole"]==role&&(r["independentAnchor"].is_object()||r["independentIdentityWitness"].is_object()));
  if has("nsubj")&&has("obj")&&documents.insert(doc.to_owned()){examples.push(row.clone());}
 }
 if documents.len()<2{return Ok(None);}Ok(Some(json!({"independentActualParallelExamples":examples,"distinctOriginalDocuments":documents,"sameRoleAlignmentObservedAcrossIndependentSourceDocuments":true,"universalMeaningEquivalenceNotEstablished":true})))
}
fn nominal_head_agreement(v:&Value)->bool{
 if v["exactSourceLabel"]==true||v["uniqueComponentRoleAlignment"]==true{return true;}let last=|key:&str|v[key].as_str().unwrap_or("").split_whitespace().last().unwrap_or("").to_lowercase();
 let a=last("foreign");let b=last("canonical");let matches=|word:&str,form:&str|word==form||word.strip_suffix('s')==Some(form);
 let mut ids=BTreeSet::new();for row in v["actualOriginalLexicalOverlap"].as_array().into_iter().flatten(){let x=row["foreignSourceWord"].as_str().unwrap_or("");let y=row["canonicalSourceWord"].as_str().unwrap_or("");if matches(&a,x)&&matches(&b,y){if let Some(id)=row["originalSharedIli"]["englishSourceSynset"].as_str(){ids.insert(id);}}}
 ids.len()==1
}
fn cross_nominal_proposals(s:&Interaction,original:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let Some((language,lemma))=original.predicate.split_once(':').filter(|(l,w)|matches!(*l,"fr"|"de")&&!w.contains(':'))else{return Ok(vec![]);};let [a,b]=original.arguments.as_slice()else{return Ok(vec![]);};let(Some(a),Some(b))=(a.as_str(),b.as_str())else{return Ok(vec![]);};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(vec![]);}
 let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/2);let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let senses=inter.english_senses(language,lemma,Some("VERB"),cancel)?;
 let mut out=vec![];
 for fact in s.knowledge.bases.iter().filter(|f|owner_target(f,s)&&f.atom.negative!=original.negative&&f.atom.arguments.len()==2).take(128){
  let [x,y]=fact.atom.arguments.as_slice()else{continue;};let(Some(x),Some(y))=(x.as_str(),y.as_str())else{continue;};
  let mut predicates=vec![];for sense in &senses{if let Some(role)=super::interlingual_dialogue::english_role_witness(&mut english,&fact.atom.predicate,sense["englishSourceSynset"].as_str().unwrap_or(""),cancel)?{predicates.push(json!({"originalForeignSense":sense,"canonicalRoleWitness":role}));}}
  if predicates.is_empty(){continue;}
  let Some(subject)=nominal_equivalence(language,a,x,&mut inter,&mut english,cancel)?else{continue;};let Some(object)=nominal_equivalence(language,b,y,&mut inter,&mut english,cancel)?else{continue;};
  let independent=if nominal_head_agreement(&subject)&&nominal_head_agreement(&object){independent_parallel_roles(language,lemma,&fact.atom.predicate,memory/4)?}else{None};
  let qualified=independent.is_some();
  let replacement=fact.atom.opposite();out.push(json!({"priorFactId":fact.id,"priorAtom":fact.atom,"priorSources":fact.sources,"replacementAtom":replacement,"sourceLexicalMapping":{"originalForeignAtom":original,"predicateWitnesses":predicates,"nominalRoleWitnesses":[subject,object],"actualIndependentParallelRoleEvidence":independent,"independentRoleMappingEstablishedForCorrectionProposal":qualified,"universalIdentityNotAsserted":true,"requiresOwnerConfirmation":!qualified},"sourceDisjointValidated":qualified}));
 }
 Ok(out)
}
fn lexical_proposals(s:&Interaction,original:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let Some((language,lemma))=original.predicate.split_once(':').filter(|(l,w)|matches!(*l,"fr"|"de")&&!w.contains(':'))else{return Ok(vec![]);};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let min=control_language_structure::lexical_knowledge::minimum_verification_memory()?;if memory/4<min{return Ok(vec![]);}
 let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/2);let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);
 let senses=bank.english_senses(language,lemma,Some("VERB"),cancel)?;let mut candidates=BTreeMap::new();
 for sense in senses.iter().take(24){
  let synset=sense["englishSourceSynset"].as_str().unwrap_or_default();
  for member in marker_members(sense){
   let atom=Atom{predicate:member,arguments:original.arguments.clone(),negative:original.negative};
   let rows=targets(s,&atom);if rows.is_empty(){continue;}
   let Some(role)=super::interlingual_dialogue::english_role_witness(&mut english,&atom.predicate,synset,cancel)?else{continue;};
   for mut row in rows{
    row["sourceLexicalMapping"]=json!({"originalForeignAtom":original,"originalSense":sense,"targetNativeRoleWitness":role,"independentRoleMappingEstablished":false,"requiresOwnerConfirmation":true});
    row["sourceDisjointValidated"]=json!(false);candidates.entry(json!([row["priorFactId"],row["replacementAtom"]]).to_string()).or_insert(row);
   }
  }
 }
 Ok(candidates.into_values().take(12).collect())
}
/// Class/property correction is a concept-identity question, not ordinary
/// object replacement. Shared original ILI identity must be complete before
/// an automatic cross-language opposing statement can revise a prior fact.
pub(super) fn class_concept_mapping(original:&Atom,prior:&Atom,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if original.predicate!="be"||prior.predicate!="be"||original.arguments.len()!=2||prior.arguments.len()!=2||original.arguments[0]!=prior.arguments[0]||original.negative==prior.negative{return Ok(None);}
 let (Some(a),Some(b))=(original.arguments[1].as_str(),prior.arguments[1].as_str())else{return Ok(None);};let property=a.contains(":property:")&&b.contains(":property:");if a.contains(":property:")!=b.contains(":property:"){return Ok(None);}
 let(Some((al,av)),Some((bl,bv)))=(interlingual_class::source_concept(a),interlingual_class::source_concept(b))else{return Ok(None);};if al==bl&&av==bv{return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}
 let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let proof=if property{bank.exact_property_identity(&al,&av,&bl,&bv,c)?}else{bank.noun_entailment(&al,&av,&bl,&bv,1,1,c)?};
 let(source,target)=if property{(&proof["sourceOriginalPropertySenses"],&proof["targetOriginalPropertySenses"])}else{(&proof["sourceMappedNounSenses"],&proof["targetMappedNounSenses"])};
 let ids=|v:&Value|v.as_array().into_iter().flatten().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 let a_ids=ids(source);let b_ids=ids(target);let common=a_ids.intersection(&b_ids).cloned().collect::<BTreeSet<_>>();if common.is_empty(){return Ok(None);}
 let exact=if property{proof["exactSameOriginalPropertyIdentity"]==true}else{proof["exactSharedConceptIdentityFastPath"]==true&&proof["allOriginalSourceSensesCovered"]==true&&proof["targetOriginalSenseMappingComplete"]==true};
 Ok(Some(json!({"actualOriginalForeignAtom":original,"actualOriginalPriorAtom":prior,"actualOriginalCommonConceptIdentities":common,"actualCompleteExactSourceConceptIdentity":exact,"actualOriginalConceptIdentityEvidence":proof,"actualNoClassAncestryAsIdentity":true,"requiresOwnerConfirmation":!exact,"worldFactsAsserted":false})))
}
fn class_targets(s:&Interaction,original:&Atom,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 let direct=targets(s,original);let mut exact=direct.iter().filter(|r|decode::<Atom>(&r["priorAtom"],"source class correction prior").ok().is_some_and(|p|p.opposite()==*original)).cloned().collect::<Vec<_>>();let mut conditional=vec![];
 for fact in s.knowledge.bases.iter().filter(|f|owner_target(f,s)&&f.atom.predicate=="be"&&f.atom.arguments.first()==original.arguments.first()&&f.atom.negative!=original.negative&&f.atom.arguments!=original.arguments){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: source class correction concepts".into());}let Some(mapping)=class_concept_mapping(original,&fact.atom,grant,c)?else{continue;};let qualified=mapping["actualCompleteExactSourceConceptIdentity"]==true;
  let row=json!({"priorFactId":fact.id,"priorAtom":fact.atom,"priorSources":fact.sources,"replacementAtom":fact.atom.opposite(),"sourceLexicalMapping":mapping,"actualSourceClassConceptMapping":true,"sourceDisjointValidated":qualified});
  if qualified{exact.push(row);}else{conditional.push(row);}
 }
 if !exact.is_empty(){return Ok(exact);}if !conditional.is_empty(){return Ok(conditional);}Ok(direct)
}
fn candidate_targets(s:&Interaction,original:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 if original.predicate=="be"{return class_targets(s,original,grant,cancel);}
 let direct=targets(s,original);if direct.len()==1{return Ok(direct);}
 let mut rows=direct;
 for candidate in role_equivalence_learning::correction_candidates(s,original,cancel){let Ok(atom)=decode::<Atom>(&candidate["atom"],"validated correction mapping")else{continue;};for mut row in targets(s,&atom){row["mappingPath"]=candidate["mappingPath"].clone();row["sourceDisjointValidated"]=json!(true);rows.push(row);}}
 let mut seen=BTreeSet::new();rows.retain(|v|seen.insert(json!([v["priorFactId"],v["replacementAtom"]]).to_string()));
 if !rows.is_empty(){return Ok(rows);}
 let mut proposals=lexical_proposals(s,original,grant,cancel)?;proposals.extend(cross_nominal_proposals(s,original,grant,cancel)?);let mut seen=BTreeSet::new();proposals.retain(|v|seen.insert(json!([v["priorFactId"],v["replacementAtom"]]).to_string()));Ok(proposals)
}
// Lexical sense ambiguity need not imply referent ambiguity. A delimited
// owner repair can resolve one exact earlier conversational proposition by
// triangulating independent original role evidence, the actual currently
// retained answer binding, and (where asserted) additive alternatives.
// This admits only a local correction, not a learned universal translation.
fn head_overlap(v:&Value)->bool{
 if v["exactSourceLabel"]==true||v["fullLexicalComponentCoverage"]==true{return true;}let last=|key:&str|v[key].as_str().unwrap_or("").split_whitespace().last().unwrap_or("").to_lowercase();
 let a=last("foreign");let b=last("canonical");let matches=|word:&str,form:&str|word==form||word.strip_suffix('s')==Some(form);
 !a.is_empty()&&!b.is_empty()&&v["actualOriginalLexicalOverlap"].as_array().into_iter().flatten().any(|r|matches(&a,r["foreignSourceWord"].as_str().unwrap_or(""))&&matches(&b,r["canonicalSourceWord"].as_str().unwrap_or(""))&&r["originalSharedIli"]["exactSharedOriginalIli"]==true)
}
fn contextual_exact_repair(s:&Interaction,record:&Value,row:&Value,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let mapping=&row["sourceLexicalMapping"];if !mapping.is_object()||record["markerEvidence"]["delimitedRepairMarker"]!=true||record["foreignMeaning"]["foreignRoleShape"]["completeSourceCoverage"]!=true{return Ok(None);}
 let prior=decode::<Atom>(&row["priorAtom"],"actual local repair target")?;let replacement=decode::<Atom>(&row["replacementAtom"],"actual local repair replacement")?;
 if replacement!=prior.opposite()||prior.arguments.len()!=2||!still_valid(s,row)||s.knowledge.query(&prior,s.time)?["status"]!="supported"{return Ok(None);}
 let foreign=decode::<Atom>(&mapping["originalForeignAtom"],"original independently understood repair")?;
 if foreign.arguments.len()!=2||foreign.negative!=replacement.negative{return Ok(None);}
 let role_rows=mapping["nominalRoleWitnesses"].as_array().cloned().unwrap_or_default();
 if role_rows.len()!=2||!role_rows.iter().all(head_overlap)||mapping["predicateWitnesses"].as_array().is_none_or(Vec::is_empty){return Ok(None);}
 // Both exact prior role positions must have independently admitted source
 // witnesses; a prior atom alone and a dictionary overlap do not suffice.
 let mut roles=vec![];
 for (index,role) in ["subject","object"].iter().enumerate(){
  let match_row=s.discourse["sourceRoleDiscourse"].as_array().into_iter().flatten().find(|r|r["participant"]["role"].as_str()==Some(*role)&&r["participant"]["entity"]==prior.arguments[index]&&r["actualSourceRoleWitnesses"].as_array().into_iter().flatten().any(|w|w["factId"]==row["priorFactId"]&&w["atom"]==row["priorAtom"]&&w["sources"]==row["priorSources"]));
  let Some(w)=match_row else{return Ok(None);};roles.push(w.clone());
 }
 let mut purposes=vec![];
 for p in s.discourse["sourceDialoguePurposes"].as_array().into_iter().flatten(){
  if p["lastOutcome"]["status"]!="supported"||p["lastEvaluatedRevision"].as_str()!=Some(s.knowledge.revision.as_str()){continue;}
  let q=atoms(&p["query"]).unwrap_or_default();let [q]=q.as_slice()else{continue;};
  let Some(bindings)=p["lastOutcome"]["supportedBindings"].as_array()else{continue;};
  if bindings.iter().any(|b|decode::<Bindings>(b,"previous verified scoped query binding").ok().and_then(|b|semantic::substitute_atom(q,&b).ok()).as_ref()==Some(&prior)){
   let roots=p["proofRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
   if row["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).all(|r|roots.contains(r)){purposes.push(p.clone());}
  }
 }
 let additive=record["foreignMeaning"]["sourceAdditiveScope"]["actualSourceMarkers"].as_array().is_some_and(|r|!r.is_empty());
 let alternatives=s.knowledge.bases.iter().filter(|f|owner_target(f,s)&&f.atom.predicate==prior.predicate&&f.atom.negative==replacement.negative&&f.atom.arguments.len()==2&&f.atom.arguments[0]==prior.arguments[0]&&f.atom.arguments[1]!=prior.arguments[1]).filter(|f|s.knowledge.query(&f.atom,s.time).ok().is_some_and(|q|q["status"]=="supported")).take(12).map(|f|json!({"fact":f.id,"atom":f.atom,"sources":f.sources})).collect::<Vec<_>>();
 if additive&&alternatives.is_empty(){return Ok(None);}
 // Explicit additive repair can also be anchored by an independently
 // established positive sibling in the same original source statement,
 // even when a later unrelated topic has displaced the prior question.
 let prior_roots=row["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let same_original_contrast=additive&&alternatives.iter().any(|a|a["sources"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|r|prior_roots.contains(r)));
 let full_component_alignment=role_rows.iter().all(|r|r["exactSourceLabel"]==true||r["uniqueComponentRoleAlignment"]==true);if purposes.is_empty()&&!same_original_contrast&&!full_component_alignment{return Ok(None);}
 // Search actual current role candidates, including already positive facts.
 // Multiple different referents matching the same foreign nominal remain
 // ambiguous even if only one of them supplies an opposing proposition.
 let Some((language,_))=foreign.predicate.split_once(':')else{return Ok(None);};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/2);let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);
 let relevant=s.knowledge.bases.iter().filter(|f|owner_target(f,s)&&f.atom.predicate==prior.predicate&&f.atom.arguments.len()==2).collect::<Vec<_>>();
 if relevant.len()>128{return Ok(None);}
 let mut alignments=BTreeSet::new();
 for f in relevant{if cancel.load(Ordering::Acquire){return Ok(None);}
  let mut matches=true;for i in 0..2{let(Some(a),Some(b))=(foreign.arguments[i].as_str(),f.atom.arguments[i].as_str())else{matches=false;break;};if !nominal_equivalence(language,a,b,&mut inter,&mut english,cancel)?.as_ref().is_some_and(head_overlap){matches=false;break;}}
  if matches{alignments.insert(json!(f.atom.arguments).to_string());}
 }
 if alignments.len()!=1||!alignments.contains(&json!(prior.arguments).to_string()){return Ok(None);}
 let mut roots=BTreeSet::new();roots.extend(row["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 for p in &purposes{roots.extend(p["meaningRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|r|registered_utterance(r)).map(str::to_owned));}
 for a in &alternatives{roots.extend(a["sources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
 Ok(Some(json!({"localExactPriorProposition":prior,"localReplacement":replacement,"actualOriginalRoleWitnesses":roles,"actualPreviouslyVerifiedPurposeBindings":purposes,"sameOriginalSourceContrast":same_original_contrast,"allOriginalNominalComponentsUniquelyAligned":full_component_alignment,"actualAdditiveAlternativeFacts":alternatives,"originalAdditiveMarkerPresent":additive,"onlyOneRetainedReferentTuple":true,"lexicalSenseAlternativesDoNotChangeLocalTarget":true,"referenceSources":roots,"universalRoleEquivalenceNotLearned":true,"ownerRepairAuthorityFromOriginalUtterance":true})))
}
fn automatic(r:&Value)->bool{r["sourceLexicalMapping"].is_null()||r["sourceDisjointValidated"]==true||r["contextualExactRepair"].is_object()}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null(){return Ok(false);}
 if let Some(record)=s.discourse.get(FIELD).filter(|v|v["schema"]==SCHEMA).cloned(){
  let rows=record["choices"].as_array().cloned().unwrap_or_default();
  let labels=rows.iter().map(|r|json!(label(r))).collect::<Vec<_>>();
  let yes=rows.len()==1&&matches!(s.text.trim().trim_end_matches(['.','!']).to_lowercase().as_str(),"yes"|"oui"|"ja"|"はい");if let Some(i)=if yes{Some(0)}else{select_option(&s.text,&labels)}{if let Some(row)=rows.get(i){return choose(s,&record,row,true);}}
 }
 let Some(record)=read_marker(s,grant,cancel)?else{return Ok(false);};
 let atoms=decode::<Vec<Atom>>(&record["foreignMeaning"]["atoms"],"multilingual correction source")?;
 if atoms.is_empty()||atoms.len()>8{return Ok(false);}
 let mut combinations=vec![vec![]];
 for original in &atoms{let mut candidates=candidate_targets(s,original,grant,cancel)?;if record["foreignMeaning"]["sourceAdditiveScope"]["actualSourceMarkers"].as_array().is_some_and(|v|!v.is_empty()){candidates.retain(|r|decode::<Atom>(&r["priorAtom"],"actual additive prior").ok().zip(decode::<Atom>(&r["replacementAtom"],"actual additive replacement").ok()).is_some_and(|(a,b)|a.opposite()==b));}if candidates.is_empty(){combinations.clear();break;}
  let mut next=vec![];for prior in &combinations{for r in &candidates{if prior.iter().any(|p:&Value|p["priorFactId"]==r["priorFactId"]){continue;}let mut rows=prior.clone();rows.push(r.clone());next.push(rows);if next.len()>24{break;}}if next.len()>24{break;}}
  if next.len()>24{combinations.clear();break;}combinations=next;
 }
 let exact_current=combinations.iter().any(|batch|batch.iter().all(|r|decode::<Atom>(&r["priorAtom"],"actual current prior").ok().zip(decode::<Atom>(&r["replacementAtom"],"actual current revised meaning").ok()).is_some_and(|(a,b)|a.opposite()==b)));
 // An exact contradiction in reviewed historical owner context outranks
 // an implicit different-object replacement in the current conversation.
 if !exact_current&&historical::begin(s,&record,&atoms,grant,cancel)?{return Ok(true);}
 if let [batch]=combinations.as_mut_slice(){
  for row in batch.iter_mut(){if !automatic(row){if let Some(local)=contextual_exact_repair(s,&record,row,grant,cancel)?{row["contextualExactRepair"]=local;row["sourceLexicalMapping"]["requiresOwnerConfirmation"]=json!(false);row["sourceLexicalMapping"]["contextualOnly"]=json!(true);}}}
  if batch.iter().all(automatic){let target=if batch.len()==1{batch[0].clone()}else{json!({"batchTargets":batch,"allOriginalCorrectionClausesCovered":true,"atomicRevisionRequired":true})};return choose(s,&record,&target,false);}
 }
 if !combinations.is_empty(){let proposals=combinations.into_iter().map(|batch|if batch.len()==1{batch[0].clone()}else{json!({"batchTargets":batch,"allOriginalCorrectionClausesCovered":true,"atomicRevisionRequired":true})}).collect();return offer(s,record,proposals,grant,cancel);}
 // Do not let a recognized explicit repair become an unrelated new fact.
 s.responses.push(json!({"text":"I understood that you intended a correction, but could not uniquely connect it to an earlier attributed statement. I have kept the earlier information unchanged."}));
 reject(s,"cross-context-correction-target",json!({"originalSourceReading":record,"earlierFactsPreserved":true}));Ok(true)
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{
 let r=&s.discourse[FIELD];let mut roots=BTreeSet::new();roots.extend(role_discourse::roots(&r["foreignMeaning"]));roots.extend(multilingual_references::roots(&r["foreignMeaning"]));
 if let Some(id)=r["originalSource"].as_str().filter(|v|registered_utterance(v)){roots.insert(id.to_owned());}
 for row in r["choices"].as_array().into_iter().flatten(){
  for target in row["batchTargets"].as_array().into_iter().flatten(){roots.extend(mapping_roots(&target["mappingPath"]));roots.extend(target["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
  roots.extend(mapping_roots(&row["mappingPath"]));roots.extend(row["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 }roots
}

pub(super) fn reviewed_historical_corrections(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{historical::project_recalled(s,grant,cancel)}

/// Shared factor solver uses the same exact owner-fact identity and
/// independently qualified cross-language role mappings as ordinary repairs.
/// A lexical-only proposal remains an explicit choice, never automatic.
pub(super) fn factorized_targets(s:&Interaction,atom:&Atom,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{candidate_targets(s,atom,grant,c)}
pub(super) fn factorized_target_automatic(row:&Value)->bool{automatic(row)}
pub(super) fn factorized_marker(s:&Interaction,language:&str,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let raw=s.text.trim_start();let Some(delimiter)=raw.find([',',':','、','：'])else{return Ok(None);};let prefix=raw[..delimiter].trim();if prefix.is_empty(){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}let start=s.text.len()-raw.len();let end=start+delimiter;let mut evidence=vec![];
 if language=="en"{let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut anchors=BTreeSet::new();for(w,p)in[("correction","n"),("rectification","n"),("revision","n"),("actually","r"),("rather","r"),("in fact","r"),("no","r")]{anchors.extend(bank.original_candidates(w,p,c)?.into_keys());}for p in ["n","r"]{for id in bank.original_candidates(&prefix.to_lowercase(),p,c)?.into_keys().filter(|v|anchors.contains(v)){if let Some(row)=bank.original_concept(&id,c)?{evidence.push(row);}}}}
 else{let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/2);evidence=bank.english_senses(language,&prefix.to_lowercase(),None,c)?.into_iter().filter(marker).collect();}
 if evidence.is_empty(){return Ok(None);}let width=raw[delimiter..].chars().next().map(char::len_utf8).unwrap_or(1);Ok(Some(json!({"originalMarkerText":prefix,"originalMarkerSpan":[start,end],"originalDelimitedScopeStart":end+width,"actualSourceLexicalSenses":evidence,"actualOriginalRevisionIntent":true,"lexicalSenseNotRoleEquivalence":true})))
}

/// Transfer a correction to an independently acquired earlier clause of
/// the same original utterance. The earlier clause has not become a
/// world fact. Source-disjoint role paths qualify a reading; an original
/// bilingual lexical/role overlap alone remains an explicit owner choice.
pub(super) fn factorized_local_projections(s:&Interaction,original:&Atom,prior:&Atom,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 if original.predicate=="be"&&prior.predicate=="be"{
  if original.arguments.first()!=prior.arguments.first()||original==prior{return Ok(vec![]);}
  if prior.opposite()==*original{return Ok(vec![json!({"replacementAtom":original,"actualExactSameOriginalConcept":true,"sourceDisjointValidated":true})]);}
  if let Some(mapping)=class_concept_mapping(original,prior,grant,c)?{let qualified=mapping["actualCompleteExactSourceConceptIdentity"]==true;return Ok(vec![json!({"replacementAtom":prior.opposite(),"sourceLexicalMapping":mapping,"actualSourceClassConceptMapping":true,"sourceDisjointValidated":qualified})]);}
  if !original.negative&&!prior.negative&&original.arguments!=prior.arguments{return Ok(vec![json!({"replacementAtom":original,"sourceLexicalMapping":{"actualDistinctClassOrPropertyNotExclusive":true,"requiresOwnerConfirmation":true,"originalForeignAtom":original},"sourceDisjointValidated":false})]);}
  return Ok(vec![]);
 }

 let compatible=|a:&Atom|a.predicate==prior.predicate&&a.arguments.len()==prior.arguments.len()&&a.arguments.first()==prior.arguments.first()&&*a!=*prior&&if a.negative||a.arguments==prior.arguments{a.arguments==prior.arguments&&a.negative!=prior.negative}else{!prior.negative};
 let mut candidates=BTreeMap::<String,Value>::new();if compatible(original){candidates.insert(original.key(),json!({"replacementAtom":original,"actualExactSameOriginalPredicate":true,"sourceDisjointValidated":true}));}
 for row in role_equivalence_learning::correction_candidates(s,original,c){let Ok(a)=decode::<Atom>(&row["atom"],"source-local qualified role projection")else{continue;};if compatible(&a){candidates.entry(a.key()).or_insert_with(||json!({"replacementAtom":a,"mappingPath":row["mappingPath"],"sourceDisjointValidated":true}));}}
 if !candidates.is_empty(){return Ok(candidates.into_values().collect());}
 let Some((language,lemma))=original.predicate.split_once(':').filter(|(l,w)|matches!(*l,"fr"|"de")&&!w.contains(':'))else{return Ok(vec![]);};if prior.predicate.contains(':'){return Ok(vec![]);}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(vec![]);}
 let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/2);let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);
 for sense in inter.english_senses(language,lemma,Some("VERB"),c)?{if !marker_members(&sense).iter().any(|w|w==&prior.predicate){continue;}let synset=sense["englishSourceSynset"].as_str().unwrap_or("");let Some(role)=super::interlingual_dialogue::english_role_witness(&mut english,&prior.predicate,synset,c)?else{continue;};let candidate=Atom{predicate:prior.predicate.clone(),arguments:original.arguments.clone(),negative:original.negative};if compatible(&candidate){candidates.entry(candidate.key()).or_insert_with(||json!({"replacementAtom":candidate,"sourceLexicalMapping":{"originalForeignAtom":original,"originalSense":sense,"targetNativeRoleWitness":role,"independentRoleMappingEstablished":false,"requiresOwnerConfirmation":true},"sourceDisjointValidated":false}));}}
 Ok(candidates.into_values().collect())
}
