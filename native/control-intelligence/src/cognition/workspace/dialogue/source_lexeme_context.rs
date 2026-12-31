//! Acquire unfamiliar words and phrases from actual owner source context.
//! An opaque verb is a source-attributed relational symbol, not a guessed
//! dictionary meaning. Explicit owner definitions retain scope and mapping
//! evidence; no definition creates new world facts by itself.
use super::*;
#[path="source_lexeme_context/definition_program.rs"] mod definition_program;
#[path="source_lexeme_context/definition_closure.rs"] mod definition_closure;
#[path="source_lexeme_context/evaluation.rs"] mod evaluation;
#[path="source_lexeme_context/scoped_evaluation.rs"] mod scoped_evaluation;
#[path="source_lexeme_context/result_validation.rs"] mod result_validation;
const FIELD:&str="sourceOwnerLexemes";
const SCHEMA:&str="asterion.control.source-owner-lexeme/1";
fn normal(v:&str)->String{v.trim_matches(|c:char|matches!(c,'"'|'“'|'”'|'\''|'‘'|'’')).split_whitespace().map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn pin(v:&Value)->Result<String,String>{let mut r=v.clone();r.as_object_mut().map(|m|m.remove("digest"));digest("control.source-owner-lexeme",&r)}
fn seal(mut v:Value)->Result<Value,String>{v["digest"]=json!(pin(&v)?);Ok(v)}
fn valid(v:&Value)->bool{v["schema"]==SCHEMA&&v["originalSource"].as_str().is_some_and(registered_utterance)&&v["digest"].as_str()==pin(v).ok().as_deref()&&v["worldFactsAssertedByLexicalDefinition"]==false}
fn rows_all(s:&Interaction)->Vec<Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|v|valid(v)).cloned().collect()}
fn record_scope(r:&Value)->Option<&str>{r["actualSourceProjectIdentity"].as_str()}
fn record_role_arity(r:&Value)->u64{r["actualSourceRoleArity"].as_u64().or_else(||r["actualSourceDefinitionProgram"]["arity"].as_u64()).unwrap_or(if r["partOfSpeech"]=="verb"{2}else{0})}
fn lexical_key(r:&Value)->(String,String,String,u64){(lexical_language(r).to_owned(),r["lexicalLabel"].to_string(),r["partOfSpeech"].to_string(),record_role_arity(r))}
fn all_active_rows(s:&Interaction)->Vec<&Value>{let mut current=BTreeSet::new();s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(r)&&current.insert((record_scope(r).map(str::to_owned),lexical_key(r)))).collect()}
fn scoped_symbol_unambiguous(s:&Interaction,r:&Value)->bool{s.discourse[FIELD].as_array().into_iter().flatten().filter(|v|v["semanticPredicate"]==r["semanticPredicate"]&&valid(v)).all(|v|lexical_key(v)==lexical_key(r)&&record_scope(v)==record_scope(r))}
fn carried_reference(s:&Interaction,r:&Value)->bool{let previous=&s.discourse["meaning"]["sourceOwnerLexicalEvidence"];s.discourse["source"].as_str().is_some_and(registered_utterance)&&previous["originalSource"]==r["originalSource"]&&previous["semanticPredicate"]==r["semanticPredicate"]&&lexical_key(previous)==lexical_key(r)&&record_scope(previous)==record_scope(r)&&(previous["digest"]==r["digest"]||previous["digest"].is_null()&&previous["actualOriginalSourceTextSha256"].is_string()&&previous["actualOriginalSourceTextSha256"]==r["actualOriginalSourceTextSha256"]&&r["actualAdmittedOriginalOwnerRelationUsage"]==true)}
/// A project-local lexical meaning can shadow a general source meaning
/// within that project's terminology, but never silently overwrite it.
/// Other admitted project senses require actual carried semantic reference,
/// not a spelling match or inferred authority.
fn active_rows(s:&Interaction)->Vec<&Value>{let project=super::super::meaning_context::project_identity(s);let all=all_active_rows(s);let scoped=all.iter().filter(|r|record_scope(r)==project.as_deref()&&project.is_some()).map(|r|lexical_key(r)).collect::<BTreeSet<_>>();all.into_iter().filter(|r|record_scope(r)==project.as_deref()||record_scope(r).is_none()&&!scoped.contains(&lexical_key(r))||carried_reference(s,r)).collect()}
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
fn opaque_name(label:&str,language:&str,project:Option<&str>,role:&str,arity:u64)->Result<String,String>{Ok(format!("owner-lexeme:{}",digest("control.owner-lexical-source-symbol",&json!([language,project,role,arity,label]))?))}
/// Match an actual owner-acquired lexeme in novel wording using acquired
/// inflection edits. Only the exact retained owner sense symbol is supplied.
pub(super) fn verb_candidates(s:&Interaction,model:&control_language_structure::StructureModel,surface:&str,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let relevant=active_rows(s).into_iter().filter(|r|r["partOfSpeech"]=="verb"&&lexical_language(r)==model.language&&record_role_arity(r)==2&&scoped_symbol_unambiguous(s,r)).collect::<Vec<_>>();if relevant.is_empty(){return Ok(vec![]);}
 let labels=relevant.iter().filter_map(|r|r["lexicalLabel"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();let forms=source_forms_matching(model,surface,memory,Some(&labels),cancel)?;let mut result=BTreeMap::new();
 for r in &relevant{
  let Some(label)=r["lexicalLabel"].as_str()else{continue;};let Some(form)=forms.get(label)else{continue;};
  let Some(predicate)=r["semanticPredicate"].as_str()else{continue;};
  result.insert(predicate.to_owned(),json!({"lemma":predicate,"sourceAttestedVerb":true,"morphology":form,"ownerLexicalSource":r,"underlyingLexicalSenseEstablishedByOwner":r["explicitDefinition"]==true,"opaqueSourceRelationOnly":r["explicitDefinition"]!=true,"originalSourceRoots":[r["originalSource"].clone()]}));
 }
 Ok(result.into_values().collect())
}
pub(super) fn current_language_witness(s:&Interaction,candidate:&Value,language:&str,selection:&super::automatic_language::Selection)->Option<Value>{
 let record=&candidate["ownerLexicalSource"];if lexical_language(record)!=language{return None;}
 if valid(record)&&scoped_symbol_unambiguous(s,record)&&active_rows(s).iter().any(|r|r["digest"]==record["digest"]){if record["explicitDefinition"]!=true&&record["actualAdmittedOriginalOwnerRelationUsage"]!=true{return None;}return Some(json!({"actualRetainedOwnerLanguageLexicalEvidence":record,"actualCurrentSourceMorphology":candidate["morphology"],"sourceLanguageCandidateIndependentlyStructurallyRead":true,"originalSourceLanguage":language,"actualSourceProjectScope":record["actualSourceProjectIdentity"],"specificLexicalMeaningEstablished":record["explicitDefinition"]==true,"generalLanguageQualified":false}));}
 // A genuinely new source term cannot attest its own language. Require
 // explicit language or independently qualified surrounding original
 // language evidence, as well as an actually complete finite source role.
 let qualified=selection.explicit&&selection.languages.iter().any(|v|v==language)||selection.evidence["bestCandidate"]==language&&selection.evidence["relativeSourceEvidenceQualified"]==true&&selection.evidence["sourceEvidenceQualified"]==true;
 if !qualified||record["opaqueSourceRelationOnly"]!=true||record["explicitDefinition"]!=false||record["originalSource"]!=s.source||record["actualOriginalSourceTextSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||record_scope(record)!=super::super::meaning_context::project_identity(s).as_deref()||candidate["sourceRoleSyntaxMustBeComplete"]!=true{return None;}
 Some(json!({"actualIndependentlyQualifiedSourceLanguage":selection.evidence,"actualNewOpaqueGrammarBoundRole":record,"originalSourceLanguage":language,"specificLexicalMeaningEstablished":false,"generalLanguageQualified":false,"newWordNotLanguageIdentityEvidence":true}))
}
/// A new source word can be retained as an opaque relation only when the
/// actual original dependency root has finite verbal morphology plus exact
/// subject/object coverage. No semantic meaning or synonym is inferred.
pub(super) fn propose_opaque(s:&Interaction,model:&control_language_structure::StructureModel,surface:&str,root:&Value,arity:usize,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if !registered_utterance(&s.source)||root["partOfSpeech"]!="VERB"||!root["tag"].as_str().is_some_and(|t|t.contains("VerbForm=Fin"))||arity!=2||!surface.chars().all(char::is_alphabetic){return Ok(None);}
 let forms=source_forms(model,surface,memory,cancel)?;let raw=surface.to_lowercase();let mut candidates=forms.iter().filter(|(k,v)|**k!=raw&&v["basis"]=="independently acquired inflection edit"&&v["distinctOriginalSourceLemmas"].as_u64().unwrap_or(0)>=3).map(|(k,v)|(v["originalSourceObservations"].as_u64().unwrap_or(0),k.clone())).collect::<Vec<_>>();
 candidates.sort_by_key(|r|std::cmp::Reverse(r.0));let label=if let [(_,label)] = candidates.as_slice(){label.clone()}else if candidates.len()>1&&candidates[0].0>candidates[1].0{candidates[0].1.clone()}else{raw.clone()};
 let project=super::super::meaning_context::project_identity(s);let symbol=opaque_name(&label,&model.language,project.as_deref(),"verb",arity as u64)?;let record=json!({"lexicalLabel":label,"language":model.language,"semanticPredicate":symbol,"actualSourceProjectIdentity":project,"actualSourceRoleArity":arity,"actualOriginalSourceTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"originalUtteranceByteSpan":[s.source_text_origin_offset,s.source_text_origin_offset.saturating_add(s.text.len()as u64)],"partOfSpeech":"verb","originalSurface":surface,"originalSource":s.source,"originalPredicateSpan":root["byteSpan"],"originalGrammaticalTag":root["tag"],"originalMorphologyAlternatives":forms,"explicitDefinition":false,"opaqueSourceRelationOnly":true,"worldFactsAssertedByLexicalDefinition":false});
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
 if record["partOfSpeech"]=="nominal"&&previous.iter().any(|r|r["lexicalLabel"]==record["lexicalLabel"]&&r["partOfSpeech"]=="verb"&&lexical_language(r)==language&&record_scope(r)==super::super::meaning_context::project_identity(s).as_deref()){record["partOfSpeech"]=json!("verb");}
 let mut programs=BTreeMap::<String,Vec<Value>>::new();let mut every=true;for row in &mut group{row["partOfSpeech"]=record["partOfSpeech"].clone();match definition_program::compile(s,row,model,&language,memory,&mut english,cancel)?{Some(program)=>{programs.entry(definition_program::semantic_key(&program).to_string()).or_default().push(program);},None=>{every=false;}}}
 // All independently source-complete alternatives must agree before the
 // definition becomes executable. The other readings remain source evidence.
 if every&&programs.len()==1{let witnesses=programs.into_values().next().unwrap();record["actualSourceDefinitionProgram"]=witnesses[0].clone();record["actualDefinitionProgramAlternatives"]=json!(witnesses);record["lexicalLabel"]=record["actualSourceDefinitionProgram"]["actualLexicalLabel"].clone();record["partOfSpeech"]=json!("verb");}
 else if !programs.is_empty(){record["actualCompetingDefinitionPrograms"]=json!(programs);record["actualDefinitionRoleScopeUnresolved"]=json!(true);}
 let label=record["lexicalLabel"].as_str().unwrap_or("").to_owned();let project=super::super::meaning_context::project_identity(s);let arity=record_role_arity(&record);let old=previous.iter().find(|r|r["lexicalLabel"]==label&&r["partOfSpeech"]==record["partOfSpeech"]&&lexical_language(r)==language&&record_scope(r)==project.as_deref()&&record_role_arity(r)==arity&&scoped_symbol_unambiguous(s,r)).cloned();
 if record["partOfSpeech"]=="verb"&&language=="en"&&!record["actualDefinitionRoleScopeUnresolved"].as_bool().unwrap_or(false)&&record["actualSourceDefinitionProgram"].is_null(){
  let body=record["definitionBody"]["text"].as_str().unwrap_or("");let words=body.split_whitespace().collect::<Vec<_>>();if words.len()==1{let f=source_forms(model,words[0],memory,cancel)?;let mut targets=vec![];for lemma in f.keys(){for (synset,_) in english.original_candidates(lemma,"v",cancel)?{if let Some(role)=super::interlingual_dialogue::english_role_witness(&mut english,lemma,&synset,cancel)?{targets.push(json!({"targetPredicate":lemma,"originalTargetSynset":synset,"originalRoleWitness":role,"arity":2}));}}}let names=targets.iter().filter_map(|r|r["targetPredicate"].as_str()).collect::<BTreeSet<_>>();if names.len()==1{record["definedTargetRelationCandidates"]=json!(targets);}}
 }
 record["schema"]=json!(SCHEMA);record["language"]=json!(language);record["originalSource"]=json!(s.source);record["originalOwnerUtterance"]=json!(s.text);record["originalUtteranceByteSpan"]=json!([s.source_text_origin_offset,s.source_text_origin_offset.saturating_add(s.text.len()as u64)]);record["actualSourceProjectIdentity"]=json!(project);record["actualSourceRoleArity"]=json!(arity);record["semanticPredicate"]=json!(if let Some(id)=old.as_ref().and_then(|r|r["semanticPredicate"].as_str()){id.to_owned()}else{opaque_name(&label,&language,project.as_deref(),record["partOfSpeech"].as_str().unwrap_or("nominal"),arity)?});record["supersededOwnerLexicalSource"]=old.as_ref().map(|v|v["originalSource"].clone()).unwrap_or_default();record["supersededOwnerLexicalDigest"]=old.as_ref().map(|v|v["digest"].clone()).unwrap_or_default();record["worldFactsAssertedByLexicalDefinition"]=json!(false);
 let record=seal(record)?;previous.retain(|r|r["digest"]!=record["digest"]);previous.insert(0,record.clone());
 let extent=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8).saturating_add(crate::cognition::workspace::serialized_extent(&previous)?.saturating_mul(8));if extent>memory{s.blocker=json!({"kind":"memory","minimumMemoryBytes":extent,"actualOwnerDefinitionPreservedInOriginalUtterance":true});return Ok(true);}
 if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FIELD]=json!(previous);super::role_equivalence_learning::invalidate_projection_rules(s)?;let body=record["definitionBody"]["text"].as_str().unwrap_or("");
 s.meaning=json!({"act":"source-owner-lexical-definition","originalSource":s.source,"sourceObligationContract":record["originalSourceObligationContract"],"ownerLexicalMeaning":record,"worldFactsAsserted":false});
 s.answers=json!({"status":"source-owner-lexical-definition-retained","ownerLexicalDefinition":record,"actualExecutableSourceRoleDefinition":record["actualSourceDefinitionProgram"].is_object(),"independentWorldFactsNotAsserted":true});
 let reply=match language.as_str(){"fr"=>format!("Je retiens votre définition : « {label} » signifie « {body} »."),"de"=>format!("Ich übernehme deine Definition: „{label}“ bedeutet „{body}“."),_=>format!("Understood. In your terminology, {label} means {body}.")};
 s.responses.push(json!({"text":reply,"basis":"exact-source-owner-lexical-definition"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;s.language=language;Ok(true)
}
pub(super) fn observe(s:&mut Interaction)->Result<(),String>{
 if s.phase!="done"||s.meaning["act"]!="assert"||s.answers["status"]!="supported"{return Ok(());}
 let mut previous=rows_all(s);let mut retained=vec![];let mut r=s.meaning["sourceOwnerLexicalEvidence"].clone();
 if r["opaqueSourceRelationOnly"]==true&&r["explicitDefinition"]==false&&r["originalSource"]==s.source&&r["actualOriginalSourceTextSha256"]==asterion_store::persistence::hash(s.text.as_bytes())&&record_scope(&r)==super::super::meaning_context::project_identity(s).as_deref()&&r["originalPredicateSpan"][0].as_u64().zip(r["originalPredicateSpan"][1].as_u64()).is_some_and(|(a,b)|s.text.get(a as usize..b as usize).is_some_and(|v|r["originalSurface"].as_str().is_some_and(|w|v.to_lowercase()==w.to_lowercase()))){
  let admitted=atoms(&s.meaning)?.into_iter().any(|a|a.predicate.as_str()==r["semanticPredicate"].as_str().unwrap_or("")&&a.arguments.len()as u64==record_role_arity(&r)&&a.validate(true).is_ok()&&s.knowledge.bases.iter().any(|f|f.atom==a&&f.sources.iter().any(|source|source==&s.source)&&!f.epistemic.conditional()));
  if admitted&&!previous.iter().any(|v|v["semanticPredicate"]==r["semanticPredicate"]&&lexical_key(v)==lexical_key(&r)&&record_scope(v)==record_scope(&r)){r["schema"]=json!(SCHEMA);r["actualAdmittedOriginalOwnerRelationUsage"]=json!(true);let row=seal(r)?;retained.push(row.clone());previous.insert(0,row);}
 }
 if retained.is_empty(){return Ok(());}let memory=s.meaning_memory_grant;if memory>0&&crate::cognition::workspace::serialized_extent(s)?.saturating_add(crate::cognition::workspace::serialized_extent(&previous)?).saturating_mul(8)>memory{return Err("E_RESOURCE: owner lexical acquisition retained original assertion but additional definition storage requires memory".into());}s.discourse[FIELD]=json!(previous);s.answers["newOwnerOpaqueLexemes"]=json!(retained);
 let names=retained.iter().filter_map(|r|r["lexicalLabel"].as_str()).collect::<Vec<_>>().join(", ");
 let text=match s.language.as_str(){"fr"=>format!("J’ai retenu votre emploi de « {names} » comme relation grammaticale. Son sens lexical précis reste à établir ; je ne déduis pas de définition de ce seul emploi."),"de"=>format!("Ich habe deine Verwendung von „{names}“ als grammatische Relation festgehalten. Die genaue Wortbedeutung bleibt offen; aus diesem einzelnen Gebrauch leite ich keine Definition ab."),"ja"=>format!("「{names}」の用法を文法的な関係として記録しました。具体的な語義はまだ確定していません。"),_=>format!("I’ve retained your source use of {names} as a grammatical relationship. Its specific lexical meaning is still open; I won’t infer a definition from that one usage.")};s.responses.push(json!({"text":text,"basis":"source-owner-opaque-lexeme"}));Ok(())
}
pub(super) fn prior_definition(s:&Interaction,term:&str)->Option<Value>{let label=normal(term);let found=rows(s).into_iter().filter(|r|r["lexicalLabel"]==label&&r["explicitDefinition"]==true&&(s.language=="auto"||lexical_language(r)==s.language)).collect::<Vec<_>>();if let [r]=found.as_slice(){Some(r.clone())}else{None}}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{rows_all(s).iter().filter_map(|r|r["originalSource"].as_str().map(str::to_owned)).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{json!(rows_all(s).into_iter().filter(|r|r["originalSource"].as_str().is_some_and(|v|!removed.contains(v))).collect::<Vec<_>>())}
pub(super) fn meaning_roots(v:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();if let Some(id)=v["sourceOwnerLexicalEvidence"]["originalSource"].as_str().filter(|v|registered_utterance(v)){out.insert(id.into());}out}
/// A novel lexical relation obtains a stable source-bound symbol before
/// its semantic meaning is known. Only the currently visible exact lexical
/// origin can participate in later independent concept-role learning.
pub(super) fn visible_role_origin(s:&Interaction,predicate:&str)->Option<Value>{
 let mut matching=active_rows(s).into_iter().filter(|r|r["semanticPredicate"]==predicate&&r["partOfSpeech"]=="verb"&&record_role_arity(r)==2&&scoped_symbol_unambiguous(s,r)&&(r["actualAdmittedOriginalOwnerRelationUsage"]==true||r["explicitDefinition"]==true)).cloned().collect::<Vec<_>>();if matching.len()==1{matching.pop()}else{None}
}
pub(super) fn retained_role_origin(s:&Interaction,record:&Value)->bool{
 valid(record)&&record["semanticPredicate"].as_str().and_then(|predicate|visible_role_origin(s,predicate)).is_some_and(|r|r["digest"]==record["digest"]&&r["originalSource"]==record["originalSource"])
}
/// Explicit owner metalinguistic equivalence is a source-attested use of
/// a novel relational word, not an ordinary factual assertion. Its
/// first usage can establish the opaque lexical identity. It cannot alone
/// establish the word's semantic definition.
pub(super) fn retain_metalinguistic_role(s:&mut Interaction,record:&Value,span:[usize;2],language_witness:&Value,pair:&Value)->Result<Option<Value>,String>{
 let Some(predicate)=record["semanticPredicate"].as_str()else{return Ok(None);};if let Some(row)=visible_role_origin(s,predicate){return Ok(Some(row));}
 if pair["ownerExplicitEquivalence"]!=true||!registered_utterance(&s.source)||record["originalSource"]!=s.source||record["opaqueSourceRelationOnly"]!=true||record["explicitDefinition"]!=false||record_role_arity(record)!=2||record_scope(record)!=super::super::meaning_context::project_identity(s).as_deref()||record["partOfSpeech"]!="verb"||language_witness["newWordNotLanguageIdentityEvidence"]!=true||language_witness["originalSourceLanguage"]!=record["language"]{return Ok(None);}
 let Some(original)=s.text.get(span[0]..span[1])else{return Ok(None);};let sha=asterion_store::persistence::hash(original.as_bytes());if record["actualOriginalSourceTextSha256"]!=sha||record["originalUtteranceByteSpan"]!=json!([s.source_text_origin_offset.saturating_add(span[0]as u64),s.source_text_origin_offset.saturating_add(span[1]as u64)]){return Ok(None);}
 let Some(label)=record["lexicalLabel"].as_str()else{return Ok(None);};let Some(lang)=record["language"].as_str()else{return Ok(None);};if predicate!=opaque_name(label,lang,record_scope(record),"verb",2)?{return Ok(None);}let Some(relative)=record["originalPredicateSpan"].as_array().filter(|v|v.len()==2)else{return Ok(None);};let(Some(start),Some(end))=(relative[0].as_u64().and_then(|n|usize::try_from(n).ok()),relative[1].as_u64().and_then(|n|usize::try_from(n).ok()))else{return Ok(None);};if original.get(start..end)!=record["originalSurface"].as_str()||record["originalGrammaticalTag"].as_str().is_none_or(|tag|!tag.contains("VerbForm=Fin")){return Ok(None);}
 let mut row=record.clone();row["schema"]=json!(SCHEMA);row["actualAdmittedOriginalOwnerRelationUsage"]=json!(true);row["actualOwnerMetalinguisticRoleUsage"]=json!({"actualOriginalOwnerUtteranceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalClauseSha256":sha,"actualOriginalOwnerClauseSpan":span,"actualIndependentSourceLanguageWitness":language_witness,"actualOwnerExplicitEquivalenceScope":pair,"actualNoWorldFactInstalled":true});let row=seal(row)?;
 let mut catalog=rows_all(s);catalog.insert(0,row.clone());let memory=s.meaning_memory_grant;if memory>0&&crate::cognition::workspace::serialized_extent(s)?.saturating_add(crate::cognition::workspace::serialized_extent(&catalog)?).saturating_mul(8)>memory{return Err("E_RESOURCE: novel owner concept source retention".into());}s.discourse[FIELD]=json!(catalog);Ok(Some(row))
}
pub(super) fn surface_label(s:&Interaction,predicate:&str)->Option<Value>{
 let mut matching=all_active_rows(s).into_iter().filter(|r|r["semanticPredicate"]==predicate&&scoped_symbol_unambiguous(s,r)).cloned().collect::<Vec<_>>();if matching.is_empty(){matching=rows(s).into_iter().filter(|r|r["explicitDefinition"]==true&&r["partOfSpeech"]=="verb"&&((lexical_language(r)=="en"&&r["lexicalLabel"]==predicate)||predicate.split_once(':').is_some_and(|(l,w)|l==lexical_language(r)&&r["lexicalLabel"]==w))).collect::<Vec<_>>();}
 if matching.is_empty()&&s.meaning["sourceOwnerLexicalEvidence"]["semanticPredicate"]==predicate{matching.push(s.meaning["sourceOwnerLexicalEvidence"].clone());}
 if matching.len()==1{matching.pop()}else{None}
}
/// A simple explicit owner definition can qualify a read-only relation
/// query over the native target predicate. Preserve the original unresolved
/// opaque relation and exact definition source, never project new facts.
pub(super) fn retained_definition_record(s:&Interaction,record:&Value)->bool{valid(record)&&record["explicitDefinition"]==true&&s.discourse[FIELD].as_array().into_iter().flatten().any(|r|r["digest"]==record["digest"]&&r["originalSource"]==record["originalSource"]&&valid(r))}
pub(super) fn original_definition_reference(s:&Interaction,reference:&Value)->Option<Value>{if reference["actualOriginalOwnerConceptReference"]!=true{return None;}s.discourse[FIELD].as_array().into_iter().flatten().find(|r|r["digest"]==reference["originalDefinitionDigest"]&&r["originalSource"]==reference["originalDefinitionSource"]&&r["semanticPredicate"]==reference["semanticPredicate"]&&r["explicitDefinition"]==true&&valid(r)).cloned()}
pub(super) fn validate_definition_closure(s:&Interaction,receipt:&Value)->Result<Option<(Vec<Atom>,Vec<Value>,Vec<Value>)>,String>{definition_closure::validate(s,receipt)}
pub(super) fn validated_definition(s:&Interaction,record:&Value)->bool{valid(record)&&record["explicitDefinition"]==true&&record["actualSourceDefinitionProgram"].is_object()&&scoped_symbol_unambiguous(s,record)&&all_active_rows(s).iter().any(|r|r["digest"]==record["digest"]&&r["originalSource"]==record["originalSource"])}
pub(super) fn definition_expansion(s:&Interaction,record:&Value,atom:&Atom)->Result<Option<Vec<Atom>>,String>{if !validated_definition(s,record){return Ok(None);}definition_program::expand(record,atom)}
pub(super) fn answer_roots(s:&Interaction)->BTreeSet<String>{let receipt=&s.answers["sourceOwnerDefinedRelationQuery"]["actualDefinitionClosureReceipt"]["body"];receipt["actualDefinitionSourceRecords"].as_object().into_iter().flatten().filter_map(|(_,r)|r["originalSource"].as_str().filter(|source|registered_utterance(source)).map(str::to_owned)).collect()}
pub(super) fn query(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{evaluation::begin(s,grant,cancel)}
pub(super) fn advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{evaluation::advance(s,grant,cancel)}
pub(super) fn reply(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<String>,String>{
 if !matches!(s.meaning["act"].as_str(),Some("assert"|"query"))||s.answers["closureComplete"]!=true||!matches!(s.answers["status"].as_str(),Some("supported"|"refuted")){return Ok(None);}
 let a=atoms(&s.meaning).unwrap_or_default();if a.is_empty()||a.iter().any(|a|!a.predicate.starts_with("owner-lexeme:")){return Ok(None);}
 let labels=a.iter().filter_map(|a|surface_label(s,&a.predicate)).collect::<Vec<_>>();if labels.is_empty(){return Ok(None);}
 if s.meaning["act"]=="assert"{return Ok(Some(format!("I recorded your statement: {}",s.text)));}
 let mut surface=vec![];let mut equivalent_surface=vec![];for solution in s.answers["solutions"].as_array().into_iter().flatten(){for w in solution["evidence"].as_array().into_iter().flatten(){if let Ok(atom)=decode::<Atom>(&w["atom"],"source owner lexical answer"){
   if let Some(id)=w["belief"].as_str(){for original in super::role_equivalence_learning::live_equivalent_source_propositions(s,&atom,id){let actual=if s.language=="en"{surface_graph::realize_atom(s,&original,grant,cancel)?}else{surface_graph::realize_multilingual(s,&original,grant,cancel)?};if let Some(text)=actual.as_ref().and_then(|r|r["text"].as_str()){if !equivalent_surface.contains(&text.to_owned()){equivalent_surface.push(text.to_owned());}}}}
   let actual=if s.language=="en"{surface_graph::realize_atom(s,&atom,grant,cancel)?}else{surface_graph::realize_multilingual(s,&atom,grant,cancel)?};if let Some(r)=actual{if let Some(t)=r["text"].as_str(){if !surface.contains(&t.to_owned()){surface.push(t.to_owned());}}}
 }}}
 let actual_equivalence_explained=!equivalent_surface.is_empty();if actual_equivalence_explained{for phrase in equivalent_surface{if !surface.contains(&phrase){surface.push(phrase);}}}
 let mut names=BTreeSet::new();for row in s.answers["solutions"].as_array().into_iter().flatten(){for v in row["bindings"].as_object().into_iter().flatten().map(|(_,v)|v){if let Some(v)=v.as_str(){names.insert(scoped_subject_label(s,v));}}}
 let text=if !surface.is_empty(){surface.join(" ")}else if !names.is_empty(){names.into_iter().collect::<Vec<_>>().join(", ")}else if s.answers["status"]=="refuted"{"Your retained source statements contradict that relationship.".into()}else{"Your retained source statements support that relationship.".into()};
 Ok(Some(if !actual_equivalence_explained&&labels.iter().any(|v|v["explicitDefinition"]!=true){let caveat=match s.language.as_str(){"fr"=>"Le sens lexical précis de cette relation reste à établir.","de"=>"Die genaue Wortbedeutung dieser Beziehung bleibt offen.","ja"=>"この関係の具体的な語義はまだ確定していません。",_=>"Its specific lexical meaning remains open."};format!("{text} {caveat}")}else{text}))
}

pub(super) fn validated_owner_definition_result(s:&Interaction)->Option<Value>{result_validation::validate_result(s).ok().flatten()}
