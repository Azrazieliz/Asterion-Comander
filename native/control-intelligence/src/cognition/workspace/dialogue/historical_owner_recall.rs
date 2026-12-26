//! Read-only recall of an actual current host-reviewed historical owner
//! passage. The past speech act is evidence about what was said, not an
//! authorization to perform the old request or an independently true fact.
use super::*;
const SCHEMA:&str="asterion.control.reviewed-historical-owner-recall/1";
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn rel(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
fn word(n:&Value)->&str{n["surface"].as_str().unwrap_or("")}
fn children(nodes:&[Value],root:u64)->impl Iterator<Item=&Value>{nodes.iter().filter(move|n|n["head"].as_u64()==Some(root))}
fn norm(v:&str)->String{v.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn concepts(language:&str,form:&str,part:&str,bank:&mut control_language_structure::lexical_knowledge::Bank,inter:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<BTreeSet<String>,String>{
 if language=="en"{return Ok(bank.original_candidates(form,part,cancel)?.into_keys().collect());}
 let pos=match part{"v"=>"VERB","a"=>"ADJ","r"=>"ADV",_=>"NOUN"};
 Ok(inter.english_senses(language,form,Some(pos),cancel)?.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect())
}
fn grammar_reading(s:&Interaction,language:&str,model:&control_language_structure::StructureModel,g:&Value,bank:&mut control_language_structure::lexical_knowledge::Bank,inter:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(None);};let Some(root)=nodes.iter().find(|r|r["head"]==0&&pos(r)=="VERB")else{return Ok(None);};let Some(rid)=id(root)else{return Ok(None);};
 if !s.text.trim_end().ends_with(['?','？'])&&!nodes.iter().any(|r|r["tag"].as_str().is_some_and(|t|t.contains("PronType=Int"))){return Ok(None);}
 let mut speech=BTreeSet::new();for a in ["say","tell","mention","state","ask","request","instruct","report","describe","write","express"]{speech.extend(bank.original_candidates(a,"v",cancel)?.into_keys());}
 let mut recall=BTreeSet::new();for a in ["remember","recall","recollect","retrieve"]{recall.extend(bank.original_candidates(a,"v",cancel)?.into_keys());}
 let verbs=nodes.iter().filter(|n|pos(n)=="VERB"&&(id(n)==Some(rid)||n["head"].as_u64()==Some(rid)&&matches!(rel(n),"ccomp"|"xcomp"|"acl"))).collect::<Vec<_>>();
 let mut root_recall=false;let mut claims=vec![];let mut embedded_roots=BTreeSet::new();
 for v in verbs{let Some(vid)=id(v)else{continue;};let raw=word(v);let mut forms=BTreeSet::from([raw.to_lowercase()]);if let Some(sp)=&model.semantic{forms.extend(sp.lemmas(raw));}
  let mut witnesses=vec![];for f in forms{let ids=concepts(language,&f,"v",bank,inter,cancel)?;if vid==rid&&!ids.is_disjoint(&recall){root_recall=true;}
   let shared=ids.intersection(&speech).cloned().collect::<Vec<_>>();if !shared.is_empty(){witnesses.push(json!({"sourceLemma":f,"originalSpeechActSynsets":shared}));}}
  if witnesses.is_empty(){continue;}
  let owners=children(nodes,vid).filter(|n|rel(n)=="nsubj"&&pos(n)=="PRON"&&(n["tag"].as_str().is_some_and(|t|t.contains("Person=1"))||language=="en"&&matches!(word(n).to_lowercase().as_str(),"i"|"we"))).collect::<Vec<_>>();
  if owners.len()!=1{continue;}embedded_roots.insert(vid);
  claims.push(json!({"speechPredicateRoot":vid,"actualSourcePredicateSpan":v["byteSpan"],"ownerSpeakerSourceSpan":owners[0]["byteSpan"],"originalSpeechLexicalWitnesses":witnesses,"pastSpeechActReferenceNotCurrentInstruction":true}));
 }
 if claims.is_empty()||!embedded_roots.contains(&rid)&&!root_recall{return Ok(None);}
 let mut generic=BTreeSet::new();for w in ["statement","request","message","question","conversation","instruction","discussion","thing","time","history","detail","information"]{generic.extend(bank.original_candidates(w,"n",cancel)?.into_keys());}
 let mut topics=vec![];
 for n in nodes.iter().filter(|n|matches!(pos(n),"NOUN"|"PROPN")&&!matches!(rel(n),"compound"|"flat"|"fixed")){
  let raw=word(n);let mut forms=BTreeSet::from([raw.to_lowercase()]);if let Some(sp)=&model.semantic{forms.extend(sp.lemmas(raw));}
  let mut senses=BTreeSet::new();if pos(n)!="PROPN"{for f in &forms{senses.extend(concepts(language,f,"n",bank,inter,cancel)?);}}
  if !senses.is_disjoint(&generic){continue;}topics.push(json!({"sourceText":raw,"forms":forms,"originalNominalSynsets":senses,"sourceSpan":n["byteSpan"]}));
 }
 Ok(Some(json!({"originalOwnerSpeechInquiry":claims,"rootRecallOperation":root_recall,"sourceTopics":topics,"sourceLanguage":language,"originalDependencyGraph":g,"originalSourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null)})))
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||s.text.len()>1024{return Ok(false);}
 let passages=s.evidence.historical_owner_passages()?;if passages.is_empty(){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}
 let language=if s.language=="auto"{automatic_language::candidates(s,grant)?.languages.first().cloned().unwrap_or_else(||"en".into())}else{s.language.clone()};
 if !matches!(language.as_str(),"en"|"fr"|"de"|"ja"){return Ok(false);}
 let pack=if language=="en"{None}else{control_language_structure::multilingual_pack::get(&language,memory)?};
 let model=if let Some(p)=pack{&p.model}else if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)}}else{return Ok(false);};
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;
 let mut readings=BTreeMap::new();for g in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])){if let Some(w)=grammar_reading(s,&language,model,g,&mut bank,&mut inter,cancel)?{readings.entry(json!([w["originalOwnerSpeechInquiry"].as_array().into_iter().flatten().map(|r|&r["actualSourcePredicateSpan"]).collect::<Vec<_>>(),w["sourceTopics"].as_array().into_iter().flatten().map(|r|&r["sourceSpan"]).collect::<Vec<_>>()]).to_string()).or_insert(w);}}
 if readings.len()!=1{return Ok(false);}let witness=readings.into_values().next().unwrap();
 let topics=witness["sourceTopics"].as_array().cloned().unwrap_or_default();let mut selected=vec![];
 for p in &passages{
  let text=p["originalText"].as_str().unwrap_or("");let words=norm(text).split_whitespace().map(str::to_owned).collect::<BTreeSet<_>>();let mut matched=vec![];
  for t in &topics{let forms=t["forms"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();let exact=forms.iter().any(|v|words.contains(*v));let mut lexical=vec![];
   if !exact{let ids=t["originalNominalSynsets"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();if !ids.is_empty(){for w in words.iter().filter(|w|w.len()>2).take(64){let shared=bank.original_candidates(w,"n",cancel)?.into_keys().filter(|id|ids.contains(id.as_str())).collect::<Vec<_>>();if !shared.is_empty(){lexical.push(json!({"actualPassageWord":w,"sourceSharedSynsets":shared}));}}}}
   if exact||!lexical.is_empty(){matched.push(json!({"originalTopic":t,"exactOriginalPassageToken":exact,"lexicalTopicAffinity":lexical}));}
  }
  if topics.is_empty()||!matched.is_empty(){selected.push(json!({"actualHistoricalPassage":p,"originalTopicMatches":matched,"allNamedTopicsCovered":matched.len()==topics.len()}));}
 }
 if selected.is_empty(){return Ok(false);}
 // Topic coverage selects exact passages, never a new inferred fact; retain
 // partial coverage if no passage covers all explicit named topics.
 let full=selected.iter().any(|r|r["allNamedTopicsCovered"]==true);if full{selected.retain(|r|r["allNamedTopicsCovered"]==true);}
 selected.truncate(6);let roots=selected.iter().filter_map(|r|r["actualHistoricalPassage"]["sourceRoot"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 let label=match language.as_str(){"fr"=>"Voici les passages antérieurs actuellement accessibles que j'ai retrouvés :","de"=>"Diese früheren Aussagen aus den aktuell verfügbaren Quellen habe ich gefunden:","ja"=>"現在参照できる過去の発言は次のとおりです：",_=>"I found these earlier statements in the currently available conversation history:"};
 let text=selected.iter().filter_map(|p|p["actualHistoricalPassage"]["originalText"].as_str()).map(|v|format!("“{v}”")).collect::<Vec<_>>().join("\n\n");
 let qualification=match language.as_str(){"fr"=>"Il s'agit de vos déclarations antérieures, pas d'une nouvelle autorisation ni d'une confirmation de leur exactitude actuelle.","de"=>"Das sind frühere Aussagen, keine neue Zustimmung oder Bestätigung ihrer heutigen Gültigkeit.","ja"=>"これは以前の発言であり、新たな許可や現在の事実の確認ではありません。",_=>"These are your earlier statements, not newly confirmed facts or current instructions."};
 s.meaning=json!({"act":"source-historical-owner-recall","composition":SCHEMA,"originalSource":s.source,"sourceRoots":roots,"originalSourceObligationContract":witness["originalSourceObligationContract"],"readOnly":true,"externalEffectsAuthorized":false});
 s.answers=json!({"status":"source-historical-owner-passages-recalled","actualOriginalPassages":selected,"sourceInquiryWitness":witness,"allNamedTopicsCovered":full,"currentWorldTruthNotEstablished":true,"historicalInstructionsNotExecutedOrReactivated":true,"currentHistoryScope":roots,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":format!("{label}\n\n{text}\n\n{qualification}"),"basis":"native-current-reviewed-historical-owner-recall"}));s.language=language;s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(true)
}
