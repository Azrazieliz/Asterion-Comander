//! Acquire unfamiliar words and phrases from actual owner source context.
//! An opaque verb is a source-attributed relational symbol, not a guessed
//! dictionary meaning. Explicit owner definitions retain scope and mapping
//! evidence; no definition creates new world facts by itself.
use super::*;
mod definition_program;
mod definition_closure;
mod evaluation;
const FIELD:&str="sourceOwnerLexemes";
const SCHEMA:&str="asterion.control.source-owner-lexeme/1";
fn normal(v:&str)->String{v.trim_matches(|c:char|matches!(c,'"'|'“'|'”'|'\''|'‘'|'’')).split_whitespace().map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn pin(v:&Value)->Result<String,String>{let mut r=v.clone();r.as_object_mut().map(|m|m.remove("digest"));digest("control.source-owner-lexeme",&r)}
fn seal(mut v:Value)->Result<Value,String>{v["digest"]=json!(pin(&v)?);Ok(v)}
fn valid(v:&Value)->bool{v["schema"]==SCHEMA&&v["originalSource"].as_str().is_some_and(registered_utterance)&&v["digest"].as_str()==pin(v).ok().as_deref()&&v["worldFactsAssertedByLexicalDefinition"]==false}
fn rows_all(s:&Interaction)->Vec<Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|v|valid(v)).cloned().collect()}
fn active_rows(s:&Interaction)->Vec<&Value>{let mut current=BTreeSet::new();s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(r)&&current.insert((lexical_language(r).to_owned(),r["lexicalLabel"].to_string(),r["partOfSpeech"].to_string()))).collect()}
fn rows(s:&Interaction)->Vec<Value>{active_rows(s).into_iter().cloned().collect()}
fn source_forms_matching(model:&control_language_structure::StructureModel,surface:&str,memory:u64,labels:Option<&BTreeSet<String>>,cancel:&AtomicBool)->Result<BTreeMap<String,Value>,String>{
 let raw=surface.to_lowercase();let mut forms=BTreeMap::new();if labels.is_none_or(|v|v.contains(&raw)){forms.insert(raw.clone(),json!({"basis":"exact original word surface"}));}
 if let Some(space)=&model.semantic{for lemma in space.lemmas(surface){if labels.is_some_and(|v|!v.contains(&lemma)){continue;}forms.entry(lemma).or_insert(json!({"basis":"original source-attested inflection","semanticRevision":space.revision}));}
  if control_language_structure::morphology::required_bytes(space)<=memory{
   let model=control_language_structure::morphology::owned(space,cancel)?;
   for (lemma,forms_count,count) in model.infer_with_membership(surface,|lemma|labels.is_none_or(|v|v.contains(lemma)),cancel)?{if lemma.chars().all(char::is_alphabetic){forms.entry(lemma).or_insert(json!({"basis":"independently acquired inflection edit","distinctOriginalSourceLemmas":forms_count,"originalSourceObservations":count}));}}
  }
 }
 Ok(forms)
}
fn source_forms(model:&control_language_structure::StructureModel,surface:&str,memory:u64,cancel:&AtomicBool)->Result<BTreeMap<String,Value>,String>{source_forms_matching(model,surface,memory,None,cancel)}
fn lexical_language(r:&Value)->&str{r["language"].as_str().unwrap_or("en")}
fn opaque_name(label:&str)->String{format!("owner-lexeme:{}",asterion_store::persistence::hash(label.as_bytes()))}
/// Match an actual owner-acquired lexeme in novel wording using acquired
/// inflection edits. Only the exact retained owner sense symbol is supplied.
pub(super) fn verb_candidates(s:&Interaction,model:&control_language_structure::StructureModel,surface:&str,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let relevant=active_rows(s).into_iter().filter(|r|r["partOfSpeech"]=="verb"&&lexical_language(r)==model.language).collect::<Vec<_>>();if relevant.is_empty(){return Ok(vec![]);}
 let labels=relevant.iter().filter_map(|r|r["lexicalLabel"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();let forms=source_forms_matching(model,surface,memory,Some(&labels),cancel)?;let mut result=BTreeMap::new();
 for r in &relevant{
  let Some(label)=r["lexicalLabel"].as_str()else{continue;};let Some(form)=forms.get(label)else{continue;};
  let Some(predicate)=r["semanticPredicate"].as_str()else{continue;};
  result.insert(predicate.to_owned(),json!({"lemma":predicate,"sourceAttestedVerb":true,"morphology":form,"ownerLexicalSource":r,"underlyingLexicalSenseEstablishedByOwner":r["explicitDefinition"]==true,"opaqueSourceRelationOnly":r["explicitDefinition"]!=true,"originalSourceRoots":[r["originalSource"].clone()]}));
 }
 Ok(result.into_values().collect())
}
pub(super) fn current_language_witness(s:&Interaction,candidate:&Value,language:&str)->Option<Value>{
 let record=&candidate["ownerLexicalSource"];if !valid(record)||lexical_language(record)!=language||record["explicitDefinition"]!=true||!rows(s).iter().any(|r|r["digest"]==record["digest"]){return None;}
 Some(json!({"actualRetainedOwnerLanguageLexicalEvidence":record,"actualCurrentSourceMorphology":candidate["morphology"],"sourceLanguageCandidateIndependentlyStructurallyRead":true,"originalSourceLanguage":language,"generalLanguageIdentificationQualified":false}))
}
/// A new source word can be retained as an opaque relation only when the
/// actual original dependency root has finite verbal morphology plus exact
/// subject/object coverage. No semantic meaning or synonym is inferred.
pub(super) fn propose_opaque(s:&Interaction,model:&control_language_structure::StructureModel,surface:&str,root:&Value,arity:usize,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if !registered_utterance(&s.source)||root["partOfSpeech"]!="VERB"||!root["tag"].as_str().is_some_and(|t|t.contains("VerbForm=Fin"))||arity!=2||!surface.chars().all(char::is_alphabetic){return Ok(None);}
 let forms=source_forms(model,surface,memory,cancel)?;let raw=surface.to_lowercase();let mut candidates=forms.iter().filter(|(k,v)|**k!=raw&&v["basis"]=="independently acquired inflection edit"&&v["distinctOriginalSourceLemmas"].as_u64().unwrap_or(0)>=3).map(|(k,v)|(v["originalSourceObservations"].as_u64().unwrap_or(0),k.clone())).collect::<Vec<_>>();
 candidates.sort_by_key(|r|std::cmp::Reverse(r.0));let label=if let [(_,label)] = candidates.as_slice(){label.clone()}else if candidates.len()>1&&candidates[0].0>candidates[1].0{candidates[0].1.clone()}else{raw.clone()};
 let record=json!({"lexicalLabel":label,"language":model.language,"semanticPredicate":opaque_name(&label),"partOfSpeech":"verb","originalSurface":surface,"originalSource":s.source,"originalPredicateSpan":root["byteSpan"],"originalGrammaticalTag":root["tag"],"originalMorphologyAlternatives":forms,"explicitDefinition":false,"opaqueSourceRelationOnly":true,"worldFactsAssertedByLexicalDefinition":false});
 Ok(Some(json!({"lemma":record["semanticPredicate"],"sourceAttestedVerb":true,"morphology":forms.get(&label),"ownerLexicalSource":record,"opaqueSourceRelationOnly":true,"sourceLexicalMeaningUnknown":true,"sourceRoleSyntaxMustBeComplete":true})))
}
fn span(nodes:&[Value],root:u64,text:&str,excluded:&BTreeSet<u64>)->Option<Value>{
 let mut ids=BTreeSet::from([root]);loop{let old=ids.clone();ids.extend(nodes.iter().filter(|n|n["head"].as_u64().is_some_and(|h|old.contains(&h))&&n["id"].as_u64().is_some_and(|i|!excluded.contains(&i))&&n["partOfSpeech"]!="PUNCT").filter_map(|n|n["id"].as_u64()));if old==ids{break;}}
 let mut spans=nodes.iter().filter(|n|n["id"].as_u64().is_some_and(|i|ids.contains(&i))).map(|n|Some((n["byteSpan"][0].as_u64()?as usize,n["byteSpan"][1].as_u64()?as usize))).collect::<Option<Vec<_>>>()?;spans.sort();let a=spans.first()?.0;let b=spans.last()?.1;let raw=text.get(a..b)?;
 if spans.windows(2).any(|p|text.get(p[0].1..p[1].0).is_none_or(|v|!v.chars().all(char::is_whitespace))){return None;}Some(json!({"text":raw,"span":[a,b],"tokens":ids}))
}
#[derive(Clone,Default)]
struct DefinitionAnchors{strong:BTreeSet<String>,lexical:BTreeSet<String>,naming:BTreeSet<String>}
static DEFINITION_ANCHORS:std::sync::OnceLock<DefinitionAnchors>=std::sync::OnceLock::new();
fn definition_anchors(english:&mut control_language_structure::lexical_knowledge::Bank,c:&AtomicBool)->Result<DefinitionAnchors,String>{
 if let Some(v)=DEFINITION_ANCHORS.get(){return Ok(v.clone());}
 let mut value=DefinitionAnchors::default();for a in ["define","denote"]{value.strong.extend(english.original_candidates(a,"v",c)?.into_keys());}for a in ["mean","signify"]{value.lexical.extend(english.original_candidates(a,"v",c)?.into_keys());}for a in ["call","name"]{value.naming.extend(english.original_candidates(a,"v",c)?.into_keys());}let _=DEFINITION_ANCHORS.set(value.clone());Ok(value)
}
static DEFINITION_VOCAB:std::sync::OnceLock<std::sync::Mutex<BTreeMap<String,BTreeSet<String>>>>=std::sync::OnceLock::new();
fn definition_vocabulary(language:&str,english:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,c:&AtomicBool)->Result<BTreeSet<String>,String>{
 let cache=DEFINITION_VOCAB.get_or_init(||std::sync::Mutex::new(BTreeMap::new()));if let Ok(rows)=cache.lock(){if let Some(row)=rows.get(language){return Ok(row.clone());}}
 let anchors=definition_anchors(english,c)?;let mut result=BTreeSet::new();
 for synset in anchors.strong.iter().chain(&anchors.lexical).chain(&anchors.naming){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native definition operator inventory".into());}let Some(concept)=english.original_concept(synset,c)?else{continue;};
  if language=="en"{result.extend(concept["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_lowercase));}
  else if let Some(ili)=concept["originalSynset"]["ili"].as_str(){for row in dictionary.target_sense_candidates(language,synset,ili,Some("VERB"),c)?{if let Some(form)=row["foreignLemma"].as_str(){result.insert(form.to_lowercase());}}}
 }
 if let Ok(mut rows)=cache.lock(){rows.insert(language.into(),result.clone());}Ok(result)
}
fn definition_operators(model:&control_language_structure::StructureModel,language:&str,surface:&str,english:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,c:&AtomicBool)->Result<Vec<Value>,String>{
 let anchors=definition_anchors(english,c)?;let forms=super::source_lexical_forms::surface_forms(model,surface,english.memory_budget().min(dictionary.memory_budget()))?;
 let mut witnesses=vec![];for (form,morphology) in forms{let ids=if language=="en"{english.original_candidates(&form,"v",c)?.into_keys().collect::<BTreeSet<_>>()}else{dictionary.english_senses(language,&form,Some("VERB"),c)?.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect()};
  let strong=ids.intersection(&anchors.strong).cloned().collect::<Vec<_>>();let definite=ids.intersection(&anchors.lexical).cloned().collect::<Vec<_>>();let related=ids.intersection(&anchors.naming).cloned().collect::<Vec<_>>();if !strong.is_empty()||!definite.is_empty()||!related.is_empty(){witnesses.push(json!({"originalSourceLemma":form,"actualOriginalSourceLemmaEvidence":morphology,"actualExplicitDefinitionConcept":!strong.is_empty()||!definite.is_empty(),"actualUnambiguouslyLexicalDefinitionOperator":!strong.is_empty(),"originalExplicitDefinitionOperatorSynsets":strong,"originalDefinitionOperatorSynsets":definite,"originalNamingOperatorSynsets":related,"sourceLanguage":language}));}
 }Ok(witnesses)
}
fn reading(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,bank:&mut control_language_structure::lexical_knowledge::Bank,dictionary:&mut control_language_structure::interlingual_bank::Bank,language:&str,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(None);};let Some(root)=nodes.iter().find(|r|r["head"]==0&&r["partOfSpeech"]=="VERB")else{return Ok(None);};let Some(rid)=root["id"].as_u64()else{return Ok(None);};
 let surface=root["surface"].as_str().unwrap_or("");let lexical=definition_operators(model,language,surface,bank,dictionary,cancel)?;
 if lexical.is_empty(){return Ok(None);}
 let mut subject=None;let mut object=None;let mut complement=None;let mut other=BTreeSet::from([rid]);let mut negative=false;
 for n in nodes.iter().filter(|n|n["head"]==rid){let Some(i)=n["id"].as_u64()else{return Ok(None);};let rel=n["relation"].as_str().unwrap_or("");match rel{
 "nsubj"|"csubj" if subject.is_none()=>subject=Some(i),"obj" if object.is_none()=>object=Some(i),"obl"|"xcomp"|"ccomp" if complement.is_none()=>complement=Some(i),"punct"=>{other.insert(i);},"advmod"|"neg" if n["tag"].as_str().is_some_and(|t|t.contains("Polarity=Neg"))||n["surface"].as_str().is_some_and(|v|matches!(v,"not"|"n't"))=>negative=true,_=>return Ok(None)}}
 if negative{return Ok(None);}
 let definition_direction=if complement.is_some()&&object.is_some(){"definition-object-and-complement"}else if subject.is_some()&&(object.is_some()||complement.is_some()){"definition-subject-and-object"}else{return Ok(None);};
 let (label_id,body_id)=if definition_direction=="definition-object-and-complement"{(object.unwrap(),complement.unwrap())}else{(subject.unwrap(),object.or(complement).unwrap())};
 let mut marker_ids=BTreeSet::new();for n in nodes.iter().filter(|n|n["head"]==body_id&&matches!(n["relation"].as_str(),Some("case"|"mark"))){if n["surface"].as_str().is_some_and(|v|matches!(v.to_lowercase().as_str(),"as"|"to"))||n["relation"]=="mark"&&nodes.iter().any(|r|r["id"]==body_id&&r["tag"].as_str().is_some_and(|t|t.contains("VerbForm=Inf"))){if let Some(i)=n["id"].as_u64(){marker_ids.insert(i);}}}
 let Some(label)=span(nodes,label_id,&s.text,&BTreeSet::new())else{return Ok(None);};let Some(body)=span(nodes,body_id,&s.text,&marker_ids)else{return Ok(None);};
 // Distinguish an ordinary statement about an entity from a lexical
 // definition. An explicit definition operator or quoted lexical label is
 // required; colloquial "call someone" is not synonymous with defining.
 let definite_operator=lexical.iter().any(|r|r["actualExplicitDefinitionConcept"]==true);
 let label_raw=label["text"].as_str().unwrap_or("");let bounds=label["span"][0].as_u64().zip(label["span"][1].as_u64());let quoted=bounds.is_some_and(|(a,b)|s.text.get(..a as usize).and_then(|v|v.trim_end().chars().last()).is_some_and(|c|matches!(c,'"'|'“'|'«'|'„'))&&s.text.get(b as usize..).and_then(|v|v.trim_start().chars().next()).is_some_and(|c|matches!(c,'"'|'”'|'»'|'“')));
 let old_lexeme=rows(s).iter().any(|r|lexical_language(r)==language&&r["lexicalLabel"]==normal(label_raw).trim_start_matches("to "));
 let label_node=nodes.iter().find(|r|r["id"]==label_id);let infinitive=label_node.is_some_and(|n|n["partOfSpeech"]=="VERB"&&n["tag"].as_str().is_some_and(|t|t.contains("VerbForm=Inf")))||label_raw.to_lowercase().starts_with("to ");
 let strong=lexical.iter().any(|r|r["actualUnambiguouslyLexicalDefinitionOperator"]==true);
 let unfamiliar=label_node.is_some_and(|n|n["partOfSpeech"]=="NOUN")&&label_raw.split_whitespace().count()==1&&if language=="en"{bank.original_candidates(&normal(label_raw),"n",cancel)?.is_empty()&&bank.original_candidates(&normal(label_raw),"v",cancel)?.is_empty()}else{dictionary.source_lemma_evidence(language,&normal(label_raw),None,cancel)?["originalSourceLemmaAttested"]!=true};
 if !definite_operator&&!quoted&&marker_ids.is_empty()||!(old_lexeme||quoted||infinitive||unfamiliar||strong&&definition_direction=="definition-object-and-complement"&&!marker_ids.is_empty()){return Ok(None);}
 let mut covered=other;covered.extend(marker_ids.iter().copied());for x in [&label,&body]{covered.extend(x["tokens"].as_array().into_iter().flatten().filter_map(Value::as_u64));}
 if definition_direction=="definition-object-and-complement"{if let Some(subj)=subject{let Some(sr)=span(nodes,subj,&s.text,&BTreeSet::new())else{return Ok(None);};covered.extend(sr["tokens"].as_array().into_iter().flatten().filter_map(Value::as_u64));}}
 for n in nodes.iter().filter(|n|n["partOfSpeech"]=="PUNCT"&&n["relation"]=="punct"){if n["head"].as_u64().is_some_and(|i|covered.contains(&i))&&n["surface"].as_str().is_some_and(|v|matches!(v,"\""|"“"|"”"|"«"|"»"|"„")){if let Some(i)=n["id"].as_u64(){covered.insert(i);}}}
 if nodes.iter().any(|n|n["id"].as_u64().is_none_or(|i|!covered.contains(&i))){return Ok(None);}
 let label_text=normal(label_raw).trim_start_matches("to ").to_owned();if label_text.is_empty()||nodes.iter().any(|n|n["id"]==label_id&&n["partOfSpeech"]=="PRON"&&n["tag"].as_str().is_some_and(|t|t.contains("PronType=Prs"))){return Ok(None);}
 let verb_body=nodes.iter().find(|n|n["id"]==body_id).is_some_and(|n|n["partOfSpeech"]=="VERB");
 let verb_label=label_raw.to_lowercase().starts_with("to ")||nodes.iter().any(|n|n["id"]==label_id&&n["partOfSpeech"]=="VERB")||verb_body&&nodes.iter().any(|n|n["id"]==body_id&&n["tag"].as_str().is_some_and(|t|t.contains("VerbForm=Inf")));
 let part=if verb_label{"verb"}else{"nominal"};
 let body_verb=if verb_body{nodes.iter().find(|n|n["id"]==body_id).and_then(|n|n["surface"].as_str()).map(str::to_lowercase)}else{None};
 Ok(Some(json!({"lexicalLabel":label_text,"language":language,"partOfSpeech":part,"labelSourceSpan":label,"definitionBody":body,"definitionBodyVerb":body_verb,"originalDefinitionOperator":lexical,"originalStructure":g,"originalSourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null),"allOriginalSourceTokensCovered":true,"explicitDefinition":true})))
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto"|"fr"|"de")||s.text.trim_end().ends_with(['?','？']){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}
 let language=super::super::source_requested_operation::language_for_structure(s,grant)?;if !matches!(language.as_str(),"en"|"fr"|"de"){return Ok(false);}let model=if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)}}else{match control_language_structure::multilingual_pack::get(&language,memory){Ok(Some(p))=>&p.model,Ok(None)=>return Ok(false),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)}};
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut dictionary=control_language_structure::interlingual_bank::Bank::new(memory/3);
 let inventory=definition_vocabulary(&language,&mut english,&mut dictionary,cancel)?;if !s.text.split(|c:char|!c.is_alphabetic()).filter(|w|!w.is_empty()).any(|w|inventory.contains(&w.to_lowercase())||super::source_lexical_forms::surface_forms(model,w,memory).ok().is_some_and(|forms|forms.keys().any(|v|inventory.contains(v)))){return Ok(false);}
 let contract=super::super::source_requested_operation::request_contract(s,model,memory,cancel)?;
 let mut possible=false;for node in contract["sourceTokens"].as_array().into_iter().flatten().filter(|n|n["partOfSpeech"]=="VERB"&&n["predictedParent"]==0){if !definition_operators(model,&language,node["originalText"].as_str().unwrap_or(""),&mut english,&mut dictionary,cancel)?.is_empty(){possible=true;break;}}
 if !possible{return Ok(false);}
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;
 let mut candidates=BTreeMap::<String,Vec<Value>>::new();for g in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])){if let Some(r)=reading(s,model,g,&mut english,&mut dictionary,&language,cancel)?{candidates.entry(json!([r["lexicalLabel"],r["partOfSpeech"],r["definitionBody"]["text"]]).to_string()).or_default().push(r);}}
 if candidates.len()!=1{return Ok(false);}let mut group=candidates.into_values().next().unwrap();let mut record=group[0].clone();let mut previous=rows_all(s);
 if record["partOfSpeech"]=="nominal"&&previous.iter().any(|r|r["lexicalLabel"]==record["lexicalLabel"]&&r["partOfSpeech"]=="verb"&&lexical_language(r)==language){record["partOfSpeech"]=json!("verb");}
 let mut programs=BTreeMap::<String,Vec<Value>>::new();let mut every=true;for row in &mut group{row["partOfSpeech"]=record["partOfSpeech"].clone();match definition_program::compile(s,row,model,&language,memory,&mut english,cancel)?{Some(program)=>{programs.entry(definition_program::semantic_key(&program).to_string()).or_default().push(program);},None=>{every=false;}}}
 // All independently source-complete alternatives must agree before the
 // definition becomes executable. The other readings remain source evidence.
 if every&&programs.len()==1{let witnesses=programs.into_values().next().unwrap();record["actualSourceDefinitionProgram"]=witnesses[0].clone();record["actualDefinitionProgramAlternatives"]=json!(witnesses);record["lexicalLabel"]=record["actualSourceDefinitionProgram"]["actualLexicalLabel"].clone();record["partOfSpeech"]=json!("verb");}
 else if !programs.is_empty(){record["actualCompetingDefinitionPrograms"]=json!(programs);record["actualDefinitionRoleScopeUnresolved"]=json!(true);}
 let label=record["lexicalLabel"].as_str().unwrap_or("").to_owned();let old=previous.iter().find(|r|r["lexicalLabel"]==label&&r["partOfSpeech"]==record["partOfSpeech"]&&lexical_language(r)==language).cloned();
 if record["partOfSpeech"]=="verb"&&language=="en"&&!record["actualDefinitionRoleScopeUnresolved"].as_bool().unwrap_or(false)&&record["actualSourceDefinitionProgram"].is_null(){
  let body=record["definitionBody"]["text"].as_str().unwrap_or("");let words=body.split_whitespace().collect::<Vec<_>>();if words.len()==1{let f=source_forms(model,words[0],memory,cancel)?;let mut targets=vec![];for lemma in f.keys(){for (synset,_) in english.original_candidates(lemma,"v",cancel)?{if let Some(role)=super::interlingual_dialogue::english_role_witness(&mut english,lemma,&synset,cancel)?{targets.push(json!({"targetPredicate":lemma,"originalTargetSynset":synset,"originalRoleWitness":role,"arity":2}));}}}let names=targets.iter().filter_map(|r|r["targetPredicate"].as_str()).collect::<BTreeSet<_>>();if names.len()==1{record["definedTargetRelationCandidates"]=json!(targets);}}
 }
 record["schema"]=json!(SCHEMA);record["language"]=json!(language);record["originalSource"]=json!(s.source);record["originalOwnerUtterance"]=json!(s.text);record["originalUtteranceByteSpan"]=json!([s.source_text_origin_offset,s.source_text_origin_offset.saturating_add(s.text.len()as u64)]);record["actualSourceProjectIdentity"]=json!(super::super::meaning_context::project_identity(s));record["semanticPredicate"]=json!(old.as_ref().and_then(|r|r["semanticPredicate"].as_str()).map(str::to_owned).unwrap_or_else(||opaque_name(&if language=="en"{label.clone()}else{format!("{language}:{label}")})));record["supersededOwnerLexicalSource"]=old.as_ref().map(|v|v["originalSource"].clone()).unwrap_or_default();record["supersededOwnerLexicalDigest"]=old.as_ref().map(|v|v["digest"].clone()).unwrap_or_default();record["worldFactsAssertedByLexicalDefinition"]=json!(false);
 let record=seal(record)?;previous.retain(|r|r["digest"]!=record["digest"]);previous.insert(0,record.clone());
 let extent=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8).saturating_add(crate::cognition::workspace::serialized_extent(&previous)?.saturating_mul(8));if extent>memory{s.blocker=json!({"kind":"memory","minimumMemoryBytes":extent,"actualOwnerDefinitionPreservedInOriginalUtterance":true});return Ok(true);}
 if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FIELD]=json!(previous);let body=record["definitionBody"]["text"].as_str().unwrap_or("");
 s.meaning=json!({"act":"source-owner-lexical-definition","originalSource":s.source,"sourceObligationContract":record["originalSourceObligationContract"],"ownerLexicalMeaning":record,"worldFactsAsserted":false});
 s.answers=json!({"status":"source-owner-lexical-definition-retained","ownerLexicalDefinition":record,"actualExecutableSourceRoleDefinition":record["actualSourceDefinitionProgram"].is_object(),"independentWorldFactsNotAsserted":true});
 let reply=match language.as_str(){"fr"=>format!("Je retiens votre définition : « {label} » signifie « {body} »."),"de"=>format!("Ich übernehme deine Definition: „{label}“ bedeutet „{body}“."),_=>format!("Understood. In your terminology, {label} means {body}.")};
 s.responses.push(json!({"text":reply,"basis":"exact-source-owner-lexical-definition"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;s.language=language;Ok(true)
}
pub(super) fn observe(s:&mut Interaction)->Result<(),String>{
 if s.phase!="done"||s.meaning["act"]!="assert"||s.answers["status"]!="supported"{return Ok(());}
 let mut previous=rows_all(s);let mut added=vec![];
 let mut agenda=vec![&s.interpretations];while let Some(v)=agenda.pop(){match v{Value::Object(m)=>for(k,v)in m{if k=="ownerLexicalSource"&&v["opaqueSourceRelationOnly"]==true{added.push(v.clone());}else{agenda.push(v);}},Value::Array(a)=>agenda.extend(a),_=>{}}}let mut retained=vec![];
 for mut r in added{if r["originalSource"]!=s.source||previous.iter().any(|v|v["semanticPredicate"]==r["semanticPredicate"]){continue;}r["schema"]=json!(SCHEMA);let row=seal(r)?;retained.push(row.clone());previous.insert(0,row);}
 if retained.is_empty(){return Ok(());}let memory=s.meaning_memory_grant;if memory>0&&crate::cognition::workspace::serialized_extent(s)?.saturating_add(crate::cognition::workspace::serialized_extent(&previous)?).saturating_mul(8)>memory{return Err("E_RESOURCE: owner lexical acquisition retained original assertion but additional definition storage requires memory".into());}s.discourse[FIELD]=json!(previous);s.answers["newOwnerOpaqueLexemes"]=json!(retained);
 let names=retained.iter().filter_map(|r|r["lexicalLabel"].as_str()).collect::<Vec<_>>().join(", ");
 s.responses.push(json!({"text":format!("I’ve retained your source use of {names} as an understood grammatical relationship. Its specific lexical meaning is still open; I won’t infer a definition from that one usage."),"basis":"source-owner-opaque-lexeme"}));Ok(())
}
pub(super) fn prior_definition(s:&Interaction,term:&str)->Option<Value>{let label=normal(term);let found=rows(s).into_iter().filter(|r|r["lexicalLabel"]==label&&r["explicitDefinition"]==true&&(s.language=="auto"||lexical_language(r)==s.language)).collect::<Vec<_>>();if let [r]=found.as_slice(){Some(r.clone())}else{None}}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{rows_all(s).iter().filter_map(|r|r["originalSource"].as_str().map(str::to_owned)).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{json!(rows_all(s).into_iter().filter(|r|r["originalSource"].as_str().is_some_and(|v|!removed.contains(v))).collect::<Vec<_>>())}
pub(super) fn meaning_roots(v:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();if let Some(id)=v["sourceOwnerLexicalEvidence"]["originalSource"].as_str().filter(|v|registered_utterance(v)){out.insert(id.into());}out}
pub(super) fn surface_label(s:&Interaction,predicate:&str)->Option<Value>{
 let mut matching=rows(s).into_iter().filter(|r|r["semanticPredicate"]==predicate||r["explicitDefinition"]==true&&r["partOfSpeech"]=="verb"&&((lexical_language(r)=="en"&&r["lexicalLabel"]==predicate)||predicate.split_once(':').is_some_and(|(l,w)|l==lexical_language(r)&&r["lexicalLabel"]==w))).collect::<Vec<_>>();
 if matching.is_empty()&&s.meaning["sourceOwnerLexicalEvidence"]["semanticPredicate"]==predicate{matching.push(s.meaning["sourceOwnerLexicalEvidence"].clone());}
 if matching.len()==1{matching.pop()}else{None}
}
/// A simple explicit owner definition can qualify a read-only relation
/// query over the native target predicate. Preserve the original unresolved
/// opaque relation and exact definition source, never project new facts.
pub(super) fn retained_definition_record(s:&Interaction,record:&Value)->bool{valid(record)&&record["explicitDefinition"]==true&&s.discourse[FIELD].as_array().into_iter().flatten().any(|r|r["digest"]==record["digest"]&&r["originalSource"]==record["originalSource"]&&valid(r))}
pub(super) fn original_definition_reference(s:&Interaction,reference:&Value)->Option<Value>{if reference["actualOriginalOwnerConceptReference"]!=true{return None;}s.discourse[FIELD].as_array().into_iter().flatten().find(|r|r["digest"]==reference["originalDefinitionDigest"]&&r["originalSource"]==reference["originalDefinitionSource"]&&r["semanticPredicate"]==reference["semanticPredicate"]&&r["explicitDefinition"]==true&&valid(r)).cloned()}
pub(super) fn validate_definition_closure(s:&Interaction,receipt:&Value)->Result<Option<(Vec<Atom>,Vec<Value>,Vec<Value>)>,String>{definition_closure::validate(s,receipt)}
pub(super) fn validated_definition(s:&Interaction,record:&Value)->bool{valid(record)&&record["explicitDefinition"]==true&&record["actualSourceDefinitionProgram"].is_object()&&active_rows(s).iter().any(|r|r["digest"]==record["digest"]&&r["originalSource"]==record["originalSource"])}
pub(super) fn definition_expansion(s:&Interaction,record:&Value,atom:&Atom)->Result<Option<Vec<Atom>>,String>{if !validated_definition(s,record){return Ok(None);}definition_program::expand(record,atom)}
pub(super) fn answer_roots(s:&Interaction)->BTreeSet<String>{let receipt=&s.answers["sourceOwnerDefinedRelationQuery"]["actualDefinitionClosureReceipt"]["body"];receipt["actualDefinitionSourceRecords"].as_object().into_iter().flatten().filter_map(|(_,r)|r["originalSource"].as_str().filter(|source|registered_utterance(source)).map(str::to_owned)).collect()}
pub(super) fn query(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{evaluation::begin(s,grant,cancel)}
pub(super) fn advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{evaluation::advance(s,grant,cancel)}
pub(super) fn reply(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<String>,String>{
 if !matches!(s.meaning["act"].as_str(),Some("assert"|"query"))||s.answers["closureComplete"]!=true||!matches!(s.answers["status"].as_str(),Some("supported"|"refuted")){return Ok(None);}
 let a=atoms(&s.meaning).unwrap_or_default();if a.is_empty()||a.iter().any(|a|!a.predicate.starts_with("owner-lexeme:")){return Ok(None);}
 let labels=a.iter().filter_map(|a|surface_label(s,&a.predicate)).collect::<Vec<_>>();if labels.is_empty(){return Ok(None);}
 if s.meaning["act"]=="assert"{return Ok(Some(format!("I recorded your statement: {}",s.text)));}
 let mut surface=vec![];for solution in s.answers["solutions"].as_array().into_iter().flatten(){for w in solution["evidence"].as_array().into_iter().flatten(){if let Ok(atom)=decode::<Atom>(&w["atom"],"source owner lexical answer"){if let Some(r)=surface_graph::realize_atom(s,&atom,grant,cancel)?{if let Some(t)=r["text"].as_str(){if !surface.contains(&t.to_owned()){surface.push(t.to_owned());}}}}}}
 let mut names=BTreeSet::new();for row in s.answers["solutions"].as_array().into_iter().flatten(){for v in row["bindings"].as_object().into_iter().flatten().map(|(_,v)|v){if let Some(v)=v.as_str(){names.insert(scoped_subject_label(s,v));}}}
 let text=if !surface.is_empty(){surface.join(" ")}else if !names.is_empty(){names.into_iter().collect::<Vec<_>>().join(", ")}else if s.answers["status"]=="refuted"{"Your retained source statements contradict that relationship.".into()}else{"Your retained source statements support that relationship.".into()};
 Ok(Some(if labels.iter().any(|v|v["explicitDefinition"]!=true){format!("{text} This uses your previously recorded lexical relation; its specific definition remains open.")}else{text}))
}
