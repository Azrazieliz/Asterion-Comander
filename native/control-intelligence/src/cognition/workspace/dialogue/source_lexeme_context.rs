//! Acquire unfamiliar words and phrases from actual owner source context.
//! An opaque verb is a source-attributed relational symbol, not a guessed
//! dictionary meaning. Explicit owner definitions retain scope and mapping
//! evidence; no definition creates new world facts by itself.
use super::*;
const FIELD:&str="sourceOwnerLexemes";
const SCHEMA:&str="asterion.control.source-owner-lexeme/1";
fn normal(v:&str)->String{v.trim_matches(|c:char|matches!(c,'"'|'“'|'”'|'\''|'‘'|'’')).split_whitespace().map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn pin(v:&Value)->Result<String,String>{let mut r=v.clone();r.as_object_mut().map(|m|m.remove("digest"));digest("control.source-owner-lexeme",&r)}
fn seal(mut v:Value)->Result<Value,String>{v["digest"]=json!(pin(&v)?);Ok(v)}
fn valid(v:&Value)->bool{v["schema"]==SCHEMA&&v["originalSource"].as_str().is_some_and(registered_utterance)&&v["digest"].as_str()==pin(v).ok().as_deref()&&v["worldFactsAssertedByLexicalDefinition"]==false}
fn rows(s:&Interaction)->Vec<Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|v|valid(v)).take(64).cloned().collect()}
fn source_forms(model:&control_language_structure::StructureModel,surface:&str,memory:u64,cancel:&AtomicBool)->Result<BTreeMap<String,Value>,String>{
 let raw=surface.to_lowercase();let mut forms=BTreeMap::from([(raw.clone(),json!({"basis":"exact original word surface"}))]);
 if let Some(space)=&model.semantic{for lemma in space.lemmas(surface){forms.entry(lemma).or_insert(json!({"basis":"original source-attested inflection","semanticRevision":space.revision}));}
  if control_language_structure::morphology::required_bytes(space)<=memory{
   let model=control_language_structure::morphology::owned(space,cancel)?;
   for (lemma,forms_count,count) in model.infer_with_membership(surface,|_|true,cancel)?{if lemma.chars().all(char::is_alphabetic){forms.entry(lemma).or_insert(json!({"basis":"independently acquired inflection edit","distinctOriginalSourceLemmas":forms_count,"originalSourceObservations":count}));}}
  }
 }
 Ok(forms)
}
fn opaque_name(label:&str)->String{format!("owner-lexeme:{}",asterion_store::persistence::hash(label.as_bytes()))}
/// Match an actual owner-acquired lexeme in novel wording using acquired
/// inflection edits. Only the exact retained owner sense symbol is supplied.
pub(super) fn verb_candidates(s:&Interaction,model:&control_language_structure::StructureModel,surface:&str,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let forms=source_forms(model,surface,memory,cancel)?;let mut result=BTreeMap::new();
 for r in rows(s).iter().filter(|r|r["partOfSpeech"]=="verb"){
  let Some(label)=r["lexicalLabel"].as_str()else{continue;};let Some(form)=forms.get(label)else{continue;};
  let Some(predicate)=r["semanticPredicate"].as_str()else{continue;};
  result.insert(predicate.to_owned(),json!({"lemma":predicate,"sourceAttestedVerb":true,"morphology":form,"ownerLexicalSource":r,"underlyingLexicalSenseEstablishedByOwner":r["explicitDefinition"]==true,"opaqueSourceRelationOnly":r["explicitDefinition"]!=true,"originalSourceRoots":[r["originalSource"].clone()]}));
 }
 Ok(result.into_values().collect())
}
/// A new source word can be retained as an opaque relation only when the
/// actual original dependency root has finite verbal morphology plus exact
/// subject/object coverage. No semantic meaning or synonym is inferred.
pub(super) fn propose_opaque(s:&Interaction,model:&control_language_structure::StructureModel,surface:&str,root:&Value,arity:usize,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if !registered_utterance(&s.source)||root["partOfSpeech"]!="VERB"||!root["tag"].as_str().is_some_and(|t|t.contains("VerbForm=Fin"))||arity!=2||!surface.chars().all(char::is_alphabetic){return Ok(None);}
 let forms=source_forms(model,surface,memory,cancel)?;let raw=surface.to_lowercase();let mut candidates=forms.iter().filter(|(k,v)|**k!=raw&&v["basis"]=="independently acquired inflection edit"&&v["distinctOriginalSourceLemmas"].as_u64().unwrap_or(0)>=3).map(|(k,v)|(v["originalSourceObservations"].as_u64().unwrap_or(0),k.clone())).collect::<Vec<_>>();
 candidates.sort_by_key(|r|std::cmp::Reverse(r.0));let label=if let [(_,label)] = candidates.as_slice(){label.clone()}else if candidates.len()>1&&candidates[0].0>candidates[1].0{candidates[0].1.clone()}else{raw.clone()};
 let record=json!({"lexicalLabel":label,"semanticPredicate":opaque_name(&label),"partOfSpeech":"verb","originalSurface":surface,"originalSource":s.source,"originalPredicateSpan":root["byteSpan"],"originalGrammaticalTag":root["tag"],"originalMorphologyAlternatives":forms,"explicitDefinition":false,"opaqueSourceRelationOnly":true,"worldFactsAssertedByLexicalDefinition":false});
 Ok(Some(json!({"lemma":record["semanticPredicate"],"sourceAttestedVerb":true,"morphology":forms.get(&label),"ownerLexicalSource":record,"opaqueSourceRelationOnly":true,"sourceLexicalMeaningUnknown":true,"sourceRoleSyntaxMustBeComplete":true})))
}
fn span(nodes:&[Value],root:u64,text:&str,excluded:&BTreeSet<u64>)->Option<Value>{
 let mut ids=BTreeSet::from([root]);for _ in 0..24{let old=ids.clone();ids.extend(nodes.iter().filter(|n|n["head"].as_u64().is_some_and(|h|old.contains(&h))&&n["id"].as_u64().is_some_and(|i|!excluded.contains(&i))&&n["partOfSpeech"]!="PUNCT").filter_map(|n|n["id"].as_u64()));if old==ids{break;}}
 let mut spans=nodes.iter().filter(|n|n["id"].as_u64().is_some_and(|i|ids.contains(&i))).map(|n|Some((n["byteSpan"][0].as_u64()?as usize,n["byteSpan"][1].as_u64()?as usize))).collect::<Option<Vec<_>>>()?;spans.sort();let a=spans.first()?.0;let b=spans.last()?.1;let raw=text.get(a..b)?;
 if spans.windows(2).any(|p|text.get(p[0].1..p[1].0).is_none_or(|v|!v.chars().all(char::is_whitespace))){return None;}Some(json!({"text":raw,"span":[a,b],"tokens":ids}))
}
fn reading(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,bank:&mut control_language_structure::lexical_knowledge::Bank,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(None);};let Some(root)=nodes.iter().find(|r|r["head"]==0&&r["partOfSpeech"]=="VERB")else{return Ok(None);};let Some(rid)=root["id"].as_u64()else{return Ok(None);};
 let surface=root["surface"].as_str().unwrap_or("");let mut anchors=BTreeSet::new();for a in ["define","mean","signify","denote","call","name"]{anchors.extend(bank.original_candidates(a,"v",cancel)?.into_keys());}
 let mut forms=BTreeSet::from([surface.to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(surface));}
 let mut lexical=vec![];for f in forms{let ids=bank.original_candidates(&f,"v",cancel)?.into_keys().filter(|v|anchors.contains(v)).collect::<Vec<_>>();if !ids.is_empty(){lexical.push(json!({"originalSourceLemma":f,"originalDefinitionOperatorSynsets":ids}));}}
 if lexical.is_empty(){return Ok(None);}
 let mut subject=None;let mut object=None;let mut complement=None;let mut other=BTreeSet::from([rid]);let mut negative=false;
 for n in nodes.iter().filter(|n|n["head"]==rid){let Some(i)=n["id"].as_u64()else{return Ok(None);};let rel=n["relation"].as_str().unwrap_or("");match rel{
 "nsubj" if subject.is_none()=>subject=Some(i),"obj" if object.is_none()=>object=Some(i),"obl"|"xcomp"|"ccomp" if complement.is_none()=>complement=Some(i),"punct"=>{other.insert(i);},"advmod"|"neg" if n["surface"].as_str().is_some_and(|v|matches!(v,"not"|"n't"))=>negative=true,_=>return Ok(None)}}
 if negative{return Ok(None);}
 let definition_direction=if complement.is_some()&&object.is_some(){"definition-object-and-complement"}else if object.is_some()&&subject.is_some(){"definition-subject-and-object"}else{return Ok(None);};
 let (label_id,body_id)=if definition_direction=="definition-object-and-complement"{(object.unwrap(),complement.unwrap())}else{(subject.unwrap(),object.unwrap())};
 let mut marker_ids=BTreeSet::new();for n in nodes.iter().filter(|n|n["head"]==body_id&&matches!(n["relation"].as_str(),Some("case"|"mark"))){if n["surface"].as_str().is_some_and(|v|matches!(v.to_lowercase().as_str(),"as"|"to")){if let Some(i)=n["id"].as_u64(){marker_ids.insert(i);}}}
 let Some(label)=span(nodes,label_id,&s.text,&BTreeSet::new())else{return Ok(None);};let Some(body)=span(nodes,body_id,&s.text,&marker_ids)else{return Ok(None);};
 // Distinguish an ordinary statement about an entity from a lexical
 // definition. An explicit definition operator or quoted lexical label is
 // required; colloquial "call someone" is not synonymous with defining.
 let definite_operator=lexical.iter().any(|r|matches!(r["originalSourceLemma"].as_str(),Some("define"|"mean"|"signify"|"denote")));
 let label_raw=label["text"].as_str().unwrap_or("");if !definite_operator&&marker_ids.is_empty()&&!label_raw.starts_with('"'){return Ok(None);}
 let mut covered=other;covered.extend(marker_ids.iter().copied());for x in [&label,&body]{covered.extend(x["tokens"].as_array().into_iter().flatten().filter_map(Value::as_u64));}
 if definition_direction=="definition-object-and-complement"{if let Some(subj)=subject{let Some(sr)=span(nodes,subj,&s.text,&BTreeSet::new())else{return Ok(None);};covered.extend(sr["tokens"].as_array().into_iter().flatten().filter_map(Value::as_u64));}}
 if nodes.iter().any(|n|n["id"].as_u64().is_none_or(|i|!covered.contains(&i))){return Ok(None);}
 let label_text=normal(label_raw).trim_start_matches("to ").to_owned();if label_text.is_empty()||label_text.split_whitespace().count()>5||matches!(label_text.as_str(),"i"|"you"|"we"|"it"){return Ok(None);}
 let verb_body=nodes.iter().find(|n|n["id"]==body_id).is_some_and(|n|n["partOfSpeech"]=="VERB");
 let verb_label=label_raw.to_lowercase().starts_with("to ")||verb_body&&marker_ids.iter().any(|i|nodes.iter().any(|n|n["id"]==*i&&n["surface"]=="to"));
 let part=if verb_label{"verb"}else{"nominal"};
 let body_verb=if verb_body{nodes.iter().find(|n|n["id"]==body_id).and_then(|n|n["surface"].as_str()).map(str::to_lowercase)}else{None};
 Ok(Some(json!({"lexicalLabel":label_text,"partOfSpeech":part,"labelSourceSpan":label,"definitionBody":body,"definitionBodyVerb":body_verb,"originalDefinitionOperator":lexical,"originalStructure":g,"originalSourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null),"allOriginalSourceTokensCovered":true,"explicitDefinition":true})))
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto")||s.text.trim_end().ends_with('?')||s.text.len()>1024{return Ok(false);}
 if !s.text.split(|c:char|!c.is_alphabetic()).any(|w|matches!(w.to_lowercase().as_str(),"define"|"defines"|"defined"|"mean"|"means"|"signifies"|"denotes"|"call"|"name")){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}
 let model=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/4);
 let mut candidates=BTreeMap::new();for g in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])){if let Some(r)=reading(s,model,g,&mut bank,cancel)?{candidates.entry(json!([r["lexicalLabel"],r["partOfSpeech"],r["definitionBody"]["text"]]).to_string()).or_insert(r);}}
 if candidates.len()!=1{return Ok(false);}let mut record=candidates.into_values().next().unwrap();let label=record["lexicalLabel"].as_str().unwrap_or("").to_owned();let mut previous=rows(s);
 if record["partOfSpeech"]=="nominal"&&previous.iter().any(|r|r["lexicalLabel"]==label&&r["partOfSpeech"]=="verb"){record["partOfSpeech"]=json!("verb");}
 let old=previous.iter().find(|r|r["lexicalLabel"]==label&&r["partOfSpeech"]==record["partOfSpeech"]).cloned();
 if record["partOfSpeech"]=="verb"{
  let body=record["definitionBody"]["text"].as_str().unwrap_or("");let words=body.split_whitespace().collect::<Vec<_>>();
  if words.len()==1{let f=source_forms(model,words[0],memory,cancel)?;let mut targets=vec![];for lemma in f.keys(){for (synset,_) in bank.original_candidates(lemma,"v",cancel)?{if let Some(role)=super::interlingual_dialogue::english_role_witness(&mut bank,lemma,&synset,cancel)?{targets.push(json!({"targetPredicate":lemma,"originalTargetSynset":synset,"originalRoleWitness":role,"arity":2}));}}}
   let names=targets.iter().filter_map(|r|r["targetPredicate"].as_str()).collect::<BTreeSet<_>>();
   if names.len()==1{record["definedTargetRelationCandidates"]=json!(targets);}
  }
 }
 record["schema"]=json!(SCHEMA);record["originalSource"]=json!(s.source);record["originalOwnerUtterance"]=json!(s.text);record["semanticPredicate"]=json!(old.as_ref().and_then(|r|r["semanticPredicate"].as_str()).map(str::to_owned).unwrap_or_else(||opaque_name(&label)));record["supersededOwnerLexicalSource"]=old.as_ref().map(|v|v["originalSource"].clone()).unwrap_or_default();record["worldFactsAssertedByLexicalDefinition"]=json!(false);
 let record=seal(record)?;previous.retain(|r|r["lexicalLabel"]!=label||r["partOfSpeech"]!=record["partOfSpeech"]);previous.insert(0,record.clone());previous.truncate(64);if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FIELD]=json!(previous);
 let body=record["definitionBody"]["text"].as_str().unwrap_or("");
 s.meaning=json!({"act":"source-owner-lexical-definition","originalSource":s.source,"sourceObligationContract":record["originalSourceObligationContract"],"ownerLexicalMeaning":record,"worldFactsAsserted":false});
 s.answers=json!({"status":"source-owner-lexical-definition-retained","ownerLexicalDefinition":record,"independentWorldFactsNotAsserted":true});
 s.responses.push(json!({"text":format!("Understood. In your terminology, {label} means {body}. I’ll preserve this definition when interpreting later wording.")}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;s.language="en".into();Ok(true)
}
pub(super) fn observe(s:&mut Interaction)->Result<(),String>{
 if s.phase!="done"||s.meaning["act"]!="assert"||s.answers["status"]!="supported"{return Ok(());}
 let mut previous=rows(s);let mut added=vec![];
 fn walk(v:&Value,out:&mut Vec<Value>,d:usize){if d>10||out.len()>24{return;}match v{Value::Object(m)=>for(k,v)in m{if k=="ownerLexicalSource"&&v["opaqueSourceRelationOnly"]==true{out.push(v.clone());}else{walk(v,out,d+1);}},Value::Array(a)=>for v in a.iter().take(64){walk(v,out,d+1);},_=>{}}}
 walk(&s.interpretations,&mut added,0);let mut retained=vec![];
 for mut r in added{if r["originalSource"]!=s.source||previous.iter().any(|v|v["semanticPredicate"]==r["semanticPredicate"]){continue;}r["schema"]=json!(SCHEMA);let row=seal(r)?;retained.push(row.clone());previous.insert(0,row);}
 if retained.is_empty(){return Ok(());}previous.truncate(64);s.discourse[FIELD]=json!(previous);s.answers["newOwnerOpaqueLexemes"]=json!(retained);
 let names=retained.iter().filter_map(|r|r["lexicalLabel"].as_str()).collect::<Vec<_>>().join(", ");
 s.responses.push(json!({"text":format!("I’ve retained your source use of {names} as an understood grammatical relationship. Its specific lexical meaning is still open; I won’t infer a definition from that one usage."),"basis":"source-owner-opaque-lexeme"}));Ok(())
}
pub(super) fn prior_definition(s:&Interaction,term:&str)->Option<Value>{let label=normal(term);let found=rows(s).into_iter().filter(|r|r["lexicalLabel"]==label&&r["explicitDefinition"]==true).collect::<Vec<_>>();if let [r]=found.as_slice(){Some(r.clone())}else{None}}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{rows(s).iter().filter_map(|r|r["originalSource"].as_str().map(str::to_owned)).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{json!(rows(s).into_iter().filter(|r|r["originalSource"].as_str().is_some_and(|v|!removed.contains(v))).collect::<Vec<_>>())}
pub(super) fn meaning_roots(v:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();if let Some(id)=v["sourceOwnerLexicalEvidence"]["originalSource"].as_str().filter(|v|registered_utterance(v)){out.insert(id.into());}out}
pub(super) fn surface_label(s:&Interaction,predicate:&str)->Option<Value>{
 let mut matching=rows(s).into_iter().filter(|r|r["semanticPredicate"]==predicate).collect::<Vec<_>>();
 if matching.is_empty()&&s.meaning["sourceOwnerLexicalEvidence"]["semanticPredicate"]==predicate{matching.push(s.meaning["sourceOwnerLexicalEvidence"].clone());}
 if matching.len()==1{matching.pop()}else{None}
}
/// A simple explicit owner definition can qualify a read-only relation
/// query over the native target predicate. Preserve the original unresolved
/// opaque relation and exact definition source, never project new facts.
pub(super) fn query(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if s.answers["status"]!="unknown"||s.answers["closureComplete"]!=true||!matches!(s.meaning["act"].as_str(),Some("query"|"count-query"|"alternative-query")){return Ok(false);}
 let original=atoms(&s.meaning)?;let mut translated=vec![];let mut evidence=vec![];
 for a in &original{if let Some(r)=surface_label(s,&a.predicate).filter(|r|r["explicitDefinition"]==true){
  let targets=r["definedTargetRelationCandidates"].as_array().into_iter().flatten().filter(|v|v["arity"].as_u64()==Some(a.arguments.len()as u64)).filter_map(|v|v["targetPredicate"].as_str()).collect::<BTreeSet<_>>();
  if targets.len()!=1{return Ok(false);}let p=targets.first().unwrap();let target=Atom{predicate:(*p).into(),arguments:a.arguments.clone(),negative:a.negative};translated.push(target.clone());evidence.push(json!({"originalOwnerLexicalAtom":a,"candidateDefinedTargetAtom":target,"actualOwnerDefinition":r,"originalArgumentOrderPreserved":true}));
 }else{translated.push(a.clone());}}
 if evidence.is_empty(){return Ok(false);}let mut local=grant.clone();let work=grant["work"].as_u64().unwrap_or(0).min(8192);if work<64{return Ok(false);}local["work"]=json!(work);
 let projection=match s.meaning["act"].as_str(){Some("count-query")=>query::Projection::DistinctCount,Some("alternative-query")=>query::Projection::GroundedAlternatives,_=>query::Projection::Bindings};
 let q=query::execute(&s.knowledge,&translated,s.time,None,&local,projection,s.meaning.get("excludedBinding"),cancel)?;
 if q["complete"]!=true||q["answer"]["closureComplete"]!=true||!matches!(q["answer"]["status"].as_str(),Some("supported"|"refuted"|"counted"|"alternatives")){return Ok(false);}
 let mut names=BTreeSet::new();for row in q["answer"]["solutions"].as_array().into_iter().flatten(){for v in row["bindings"].as_object().into_iter().flatten().map(|(_,v)|v){if let Some(name)=v.as_str(){names.insert(scoped_subject_label(s,name));}}}
 let content=if let Some(n)=q["answer"]["aggregate"]["count"].as_u64(){n.to_string()}else if names.is_empty(){q["answer"]["status"].as_str().unwrap_or("unknown").to_owned()}else{names.into_iter().collect::<Vec<_>>().join(", ")};
 s.answers["sourceOwnerDefinedRelationQuery"]=json!({"actualOwnerDefinitionWitnesses":evidence,"originalUnresolvedQuery":original,"actualTargetProof":q["answer"],"originalSemanticQueryNotReplaced":true,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":format!("Using your explicit definition for the term, the retained evidence gives: {content}."),"basis":"source-owner-defined-lexical-query"}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;experience(s,"language.source-owner-defined-relation",q["progress"]["workThisGrant"].as_u64().unwrap_or(0).max(1),Some(true),Value::Null);Ok(true)
}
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
