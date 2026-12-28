//! Persistent conceptual discourse using exact original lexical ontology.
//! Distinguish a class description, a type, a component, an example and
//! lexical entailment/cause. No lexical relation creates a world fact.
use super::*;
const FIELD:&str="sourceConceptConversation";
const SCHEMA:&str="asterion.control.source-concept-conversation/1";
fn normal(v:&str)->String{v.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn source_pin(v:&Value)->Result<String,String>{let mut r=v.clone();r.as_object_mut().map(|m|m.remove("digest"));digest("control.source-concept-discourse",&r)}
fn seal(mut v:Value)->Result<Value,String>{v["digest"]=json!(source_pin(&v)?);Ok(v)}
fn valid(v:&Value)->bool{v["schema"]==SCHEMA&&v["originalSource"].as_str().is_some_and(registered_utterance)&&v["digest"].as_str()==source_pin(v).ok().as_deref()&&v["sourceConceptsNotWorldFacts"]==true}
fn rows(s:&Interaction)->Vec<Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(r)).cloned().collect()}
fn source_ids(record:&Value)->Vec<String>{record["sourceSenseCandidates"].as_array().into_iter().flatten().filter_map(|r|r["sourceSense"]["lexicalSense"]["synset"].as_str()).map(str::to_owned).collect()}
pub(super) fn observe(s:&mut Interaction)->Result<(),String>{
 if s.phase!="done"{return Ok(());}
 let source=s.answers["conceptualConversation"].as_object().map(|_|&s.answers["conceptualConversation"]).or_else(||s.answers["conceptualFallback"].as_object().map(|_|&s.answers["conceptualFallback"]));
 let mut records=rows(s);let prior_count=records.len();
 if s.answers["status"]=="source-lexical-topic"&&s.meaning["topicReferenceEvidence"]["actualTopicIsLexicalConceptNotEntity"]==true&&s.meaning["actualNativeTopicInquiry"]["actualOriginalSource"]==s.source&&s.meaning["actualNativeTopicInquiry"]["actualOriginalSourceTextSha256"]==asterion_store::persistence::hash(s.text.as_bytes()){
  let evidence=&s.meaning["topicReferenceEvidence"];let candidates=evidence["actualWholeOriginalTopicLexicalConceptCandidates"].as_array().map(Vec::as_slice).unwrap_or(&[]);let ids=candidates.iter().filter(|r|r["actualSourceConceptNotEntityIdentity"]==true&&r["actualOriginalSourceConcept"]["sourceRoot"]==control_language_structure::lexical_knowledge::SOURCE_ROOT&&r["actualOriginalSourceConcept"]["originalSynsetFileSha256"].is_string()).filter_map(|r|r["actualOriginalSourceConcept"]["synset"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();if !ids.is_empty()&&ids.len()==candidates.len(){let concept=seal(json!({"schema":SCHEMA,"originalSource":s.source,"sourceTerm":s.meaning["topic"],"sourceTermWitness":s.meaning["actualNativeTopicInquiry"],"originalSenseIds":ids,"originalPartOfSpeech":"NOUN","sourceSenseSelected":false,"sourceConceptsNotWorldFacts":true,"actualOriginalLexicalTopicScopePreserved":true,"actualOriginalSenseInventoryComplete":evidence["actualOriginalSenseInventoryComplete"],"lastReferenceSource":s.source}))?;records.retain(|r|r["sourceTerm"]!=concept["sourceTerm"]||r["originalSource"]!=concept["originalSource"]);records.insert(0,concept);}
 }
 if let Some(record)=source{let mut concepts=vec![];for c in record["concepts"].as_array().into_iter().flatten(){let ids=source_ids(c);if ids.is_empty(){continue;}let term=c["originalTerm"]["nominalLookupText"].as_str().unwrap_or("");concepts.push(seal(json!({"schema":SCHEMA,"originalSource":s.source,"sourceTerm":term,"sourceTermWitness":c["originalTerm"],"originalSenseIds":ids,"originalPartOfSpeech":c["originalTerm"]["headPartOfSpeech"],"sourceSenseSelected":false,"sourceConceptsNotWorldFacts":true,"lastReferenceSource":s.source}))?);}
  for c in concepts{records.retain(|r|r["sourceTerm"]!=c["sourceTerm"]||r["originalSource"]!=c["originalSource"]);records.insert(0,c);}
 }
 if let Some(selected)=s.meaning["selectedSourceConcepts"].as_array(){let mut active=vec![];for id in selected{if let Some(mut r)=records.iter().find(|r|r["digest"]==id["digest"]).cloned(){records.retain(|v|v["digest"]!=r["digest"]);r["lastReferenceSource"]=json!(s.source);active.push(seal(r)?);}}active.append(&mut records);records=active;}
 // The source concept ledger is a contextual knowledge carrier, not a
 // rolling last-N example list. Keep old authorized senses if admitting
 // another would exceed the actual current semantic resource grant.
 let memory=s.meaning_memory_grant;let current=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8);let old=crate::cognition::workspace::serialized_extent(&s.discourse[FIELD])?.saturating_mul(8);let required=current.saturating_sub(old).saturating_add(crate::cognition::workspace::serialized_extent(&records)?.saturating_mul(8));if memory>0&&required>memory{s.answers["actualSourceConceptContextRetentionDeferred"]=json!({"actualRequiredMemoryBytes":required,"actualPriorConceptRowsPreserved":prior_count,"actualPriorConceptSerializedBytes":old/8,"actualSourceConceptNotWorldFact":true});return Ok(());}
 if !records.is_empty(){if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FIELD]=json!(records);}Ok(())
}
const OPS:[(&str,&[(&str,&str)]);5]=[
 ("components",&[("part","n"),("component","n"),("constituent","n"),("composition","n"),("consist","v"),("contain","v")]),
 ("types",&[("type","n"),("kind","n"),("category","n"),("subtype","n"),("example","n"),("instance","n"),("subclass","n")]),
 ("mechanism",&[("mechanism","n"),("process","n"),("function","n"),("operate","v"),("work","v"),("function","v"),("purpose","n")]),
 ("consequences",&[("cause","v"),("cause","n"),("effect","n"),("consequence","n"),("entail","v"),("result","n")]),
 ("detail",&[("explain","v"),("elaborate","v"),("detail","n"),("clarify","v"),("description","n"),("describe","v")])];
fn witnessed_operation(s:&Interaction,graph:&Value,model:&control_language_structure::StructureModel,language:&str,bank:&mut control_language_structure::lexical_knowledge::Bank,inter:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(None);};let Some(root)=nodes.iter().find(|n|n["head"]==0).and_then(|n|n["id"].as_u64())else{return Ok(None);};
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
fn requested_fields(operation:&str)->Vec<String>{
 match operation{"components"=>vec!["mero_part","mero_member","mero_substance"],"types"=>vec!["hypernym","instance_hypernym"],"mechanism"=>vec!["mero_part","mero_substance","entails","causes","attribute"],"consequences"=>vec!["entails","causes"],_=>vec!["hypernym","instance_hypernym","mero_part","mero_member","mero_substance","entails","causes","similar","attribute","domain_topic"]}.into_iter().map(str::to_owned).collect()
}
fn label(n:&Value)->String{n["originalMembers"].as_array().into_iter().flatten().filter_map(Value::as_str).take(2).collect::<Vec<_>>().join(" / ")}
fn relation_label(language:&str,rel:&str)->&'static str{match(language,rel){
 ("fr","mero_part")=>"composants",("fr","mero_member")=>"membres",("fr","mero_substance")=>"substances",("fr","causes")=>"conséquence lexicale",("fr","entails")=>"implication lexicale",("fr","hypernym"|"instance_hypernym")=>"catégorie plus générale",
 ("de","mero_part")=>"Bestandteile",("de","mero_member")=>"Mitglieder",("de","mero_substance")=>"Substanzen",("de","causes")=>"lexikalische Folge",("de","entails")=>"lexikalische Implikation",("de","hypernym"|"instance_hypernym")=>"übergeordnete Kategorie",
 ("ja","mero_part")=>"構成要素",("ja","mero_member")=>"構成員",("ja","mero_substance")=>"物質",("ja","causes")=>"語彙的な結果",("ja","entails")=>"語彙的含意",("ja","hypernym"|"instance_hypernym")=>"上位概念",
 (_,"mero_part")=>"component",(_,"mero_member")=>"member",(_,"mero_substance")=>"substance",(_,"causes")=>"lexically linked consequence",(_,"entails")=>"lexical entailment",(_,"hypernym"|"instance_hypernym")=>"broader category",(_,"attribute")=>"lexically linked attribute",(_,"similar")=>"similar sense",(_,"domain_topic")=>"source topic",_=>"source relation"}}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let retained=rows(s);if !registered_utterance(&s.source)||!s.meaning.is_null()||retained.is_empty()||s.text.len()>1024{return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}
 let lang=if matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){s.language.clone()}else{automatic_language::candidates(s,grant)?.languages.first().cloned().unwrap_or_else(||"en".into())};
 let model=if lang=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)}}else{let Some(pack)=control_language_structure::multilingual_pack::get(&lang,memory)?else{return Ok(false);}; &pack.model};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/2);let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/3);
 let Some(w)=witnessed_operation(s,&graph,model,&lang,&mut bank,&mut inter,cancel)?else{return Ok(false);};
 let mut candidates=retained.iter().filter(|r|{let term=normal(r["sourceTerm"].as_str().unwrap_or(""));let raw=normal(&s.text);!term.is_empty()&&format!(" {raw} ").contains(&format!(" {term} "))}).cloned().collect::<Vec<_>>();
 if candidates.is_empty()&&w["deictic"]==true&&w["sourceMentions"].as_array().is_none_or(Vec::is_empty){let latest=retained.first().and_then(|r|r["lastReferenceSource"].as_str());candidates=retained.iter().filter(|r|r["lastReferenceSource"].as_str()==latest).cloned().collect();}
 if candidates.len()!=1{return Ok(false);}let concept=candidates.remove(0);let ids=concept["originalSenseIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();if ids.is_empty(){return Ok(false);}
 let op=w["operation"].as_str().unwrap_or("");let fields=requested_fields(op);let relation_graph=bank.source_concept_graph(&ids,&fields,48,3,cancel)?;
 let node_index=relation_graph["nodes"].as_array().into_iter().flatten().filter_map(|n|Some((n["synset"].as_str()?,n))).collect::<BTreeMap<_,_>>();
 let mut paragraphs=vec![];for id in ids.iter().take(6){let Some(node)=node_index.get(id.as_str())else{continue;};let definition=node["sourceDefinition"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(" ");
  let mut types=BTreeMap::<String,Vec<String>>::new();for e in relation_graph["edges"].as_array().into_iter().flatten().filter(|e|e["from"].as_str()==Some(id.as_str())){let Some(to)=e["to"].as_str().and_then(|v|node_index.get(v))else{continue;};let r=relation_label(&lang,e["relation"].as_str().unwrap_or(""));types.entry(r.into()).or_default().push(label(to));}
  let relations=types.into_iter().map(|(r,v)|format!("{r}: {}",v.join(", "))).collect::<Vec<_>>().join("; ");let name=label(node);
  paragraphs.push(if relations.is_empty(){format!("{name}: {definition}")}else{format!("{name}: {definition}\n{relations}.")});
 }
 let reverse=if op=="types"&&grant["work"].as_u64().unwrap_or(0)>=8192{bank.source_reverse_relations(&ids,"hypernym",64,12,cancel)?}else{Value::Null};
 if reverse["matches"].as_array().is_some_and(|v|!v.is_empty()){let related=reverse["matches"].as_array().into_iter().flatten().map(label).filter(|v|!v.is_empty()).collect::<Vec<_>>().join(", ");paragraphs.push(match lang.as_str(){"fr"=>format!("Sous-types attestés dans la source : {related}"),"de"=>format!("In der Quelle belegte Untertypen: {related}"),"ja"=>format!("原資料で確認できる下位概念：{related}"),_=>format!("Source-attested more specific concepts: {related}")});}
 if paragraphs.is_empty(){return Ok(false);}
 let qualification=match lang.as_str(){"fr"=>"Ce sont des relations conceptuelles de la source lexicale, pas une explication causale indépendante ni une preuve du sens voulu.","de"=>"Dies sind Begriffsbeziehungen der lexikalischen Quelle, keine unabhängige Kausalerklärung und kein Nachweis der beabsichtigten Lesart.","ja"=>"これは語彙資料の概念関係であり、独立した因果説明や意図された語義の証明ではありません。",_=>"These are relationships in the original lexical source, not a complete mechanism or independently verified causal explanation. The intended sense remains open if the source has alternatives."};
 s.meaning=json!({"act":"source-conceptual-conversation","originalSource":s.source,"sourceObligationContract":w["originalSourceObligationContract"],"selectedSourceConcepts":[{"digest":concept["digest"],"source":concept["originalSource"]}],"sourceConceptOperation":w["operation"]});
 s.answers=json!({"status":"source-conceptual-context-answered","originalConcept":concept,"sourceOperationWitness":w,"originalConceptRelationGraph":relation_graph,"originalReverseSourceRelations":reverse,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":format!("{}\n\n{qualification}",paragraphs.join("\n\n"))}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;s.language=lang;Ok(true)
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut o=BTreeSet::new();for r in rows(s){for key in ["originalSource","lastReferenceSource"]{if let Some(v)=r[key].as_str().filter(|v|registered_utterance(v)){o.insert(v.into());}}}o}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{json!(rows(s).into_iter().filter(|r|r["originalSource"].as_str().is_some_and(|v|!removed.contains(v))).map(|mut r|{if r["lastReferenceSource"].as_str().is_some_and(|v|removed.contains(v)){r["lastReferenceSource"]=r["originalSource"].clone();}seal(r.clone()).unwrap_or(r)}).collect::<Vec<_>>())}
