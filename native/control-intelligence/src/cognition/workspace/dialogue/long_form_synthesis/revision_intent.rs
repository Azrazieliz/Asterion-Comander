//! Reopen a prior synthesized original objective using acquired source
//! discourse structure, including another language. The prior objective and
//! topic identity remain unchanged; a new request is not silently discarded.
use super::*;
fn norm(v:&str)->String{v.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
pub(super) fn concepts(language:&str,word:&str,part:&str,bank:&mut control_language_structure::lexical_knowledge::Bank,inter:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<BTreeSet<String>,String>{
 if language=="en"{return Ok(bank.original_candidates(word,part,cancel)?.into_keys().collect());}
 let pos=match part{"v"=>"VERB","a"=>"ADJ","r"=>"ADV",_=>"NOUN"};
 Ok(inter.english_senses(language,word,Some(pos),cancel)?.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect())
}
fn reading(s:&Interaction,language:&str,model:&control_language_structure::StructureModel,graph:&Value,bank:&mut control_language_structure::lexical_knowledge::Bank,inter:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(None);};let Some(root)=nodes.iter().find(|r|r["head"]==0&&r["partOfSpeech"]=="VERB")else{return Ok(None);};
 let rid=root["id"].as_u64().unwrap_or(0);
 // Refuse to transform a separate subordinate content goal into a followup.
 if nodes.iter().any(|r|r["id"]!=root["id"]&&r["partOfSpeech"]=="VERB"&&matches!(r["relation"].as_str(),Some("ccomp"|"xcomp"|"advcl"|"conj"))){return Ok(None);}
 let mut anchors=BTreeMap::new();
 for (kind,words) in [("refresh",&["revise","reconsider","update","refresh","review"][..]),("expand",&["expand","elaborate","extend","amplify","develop"][..]),("explain",&["explain","clarify","explicate"][..])]{let mut ids=BTreeSet::new();for word in words{ids.extend(bank.original_candidates(word,"v",cancel)?.into_keys());}anchors.insert(kind,ids);}
 let raw=root["surface"].as_str().unwrap_or("");let mut forms=BTreeSet::from([raw.to_lowercase()]);if let Some(sp)=&model.semantic{forms.extend(sp.lemmas(raw));}
 let mut operations=BTreeMap::new();for f in forms{let senses=concepts(language,&f,"v",bank,inter,cancel)?;for(k,ids)in &anchors{let overlap=senses.intersection(ids).cloned().collect::<Vec<_>>();if !overlap.is_empty(){operations.insert(*k,json!({"sourceLemma":f,"sourceSpan":root["byteSpan"],"sharedOriginalSynsets":overlap}));}}}
 if operations.len()!=1{return Ok(None);}
 let mut genre_ids=BTreeSet::new();for term in ["analysis","report","explanation","summary","essay","discussion","document","argument","presentation","proposal","outline"]{genre_ids.extend(bank.original_candidates(term,"n",cancel)?.into_keys());}
 let mut mentions=vec![];let mut genre=vec![];let mut deictic=false;
 for n in nodes{
  let pos=n["partOfSpeech"].as_str().unwrap_or("");let raw=n["surface"].as_str().unwrap_or("");let tag=n["tag"].as_str().unwrap_or("");
  deictic|=tag.contains("PronType=Dem")||pos=="PRON"&&tag.contains("Person=3");
  if !matches!(pos,"NOUN"|"PROPN")||matches!(n["relation"].as_str(),Some("compound"|"flat"|"fixed")){continue;}
  let mut forms=BTreeSet::from([raw.to_lowercase()]);if let Some(sp)=&model.semantic{forms.extend(sp.lemmas(raw));}
  let mut ids=BTreeSet::new();if pos!="PROPN"{for f in &forms{ids.extend(concepts(language,f,"n",bank,inter,cancel)?);}}
  let shared=ids.intersection(&genre_ids).cloned().collect::<Vec<_>>();
  let row=json!({"sourceText":raw,"forms":forms,"originalSynsetIds":ids,"sourceSpan":n["byteSpan"],"originalRole":n["relation"]});
  if !shared.is_empty()&&(n["head"].as_u64()==Some(rid)||n["relation"]=="obj"){genre.push(row);}else{mentions.push(row);}
 }
 if genre.is_empty()&&!deictic{return Ok(None);}
 let (op,proof)=operations.into_iter().next().unwrap();
 Ok(Some(json!({"operation":op,"sourceLanguage":language,"actualSourceOperation":proof,"genericReportReference":genre,"topicMentions":mentions,"deicticReference":deictic,"originalSourceGraph":graph,"originalSourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,graph,&Value::Null).unwrap_or(Value::Null)})))
}
pub(super) fn acquire(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<(Value,Value)>,String>{
 let rows=reports(s);if rows.is_empty(){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}
 let language=if s.language=="auto"{automatic_language::candidates(s,grant)?.languages.first().cloned().unwrap_or_else(||"en".into())}else{s.language.clone()};
 if !matches!(language.as_str(),"en"|"fr"|"de"|"ja"){return Ok(None);}
 let pack=if language=="en"{None}else{control_language_structure::multilingual_pack::get(&language,memory)?};
 let model=if let Some(p)=pack{&p.model}else if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}}else{return Ok(None);};
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;
 let mut readings=BTreeMap::new();for g in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])){if let Some(w)=reading(s,&language,model,g,&mut bank,&mut inter,cancel)?{readings.entry(json!([w["operation"],w["topicMentions"].as_array().into_iter().flatten().map(|r|&r["sourceSpan"]).collect::<Vec<_>>()]).to_string()).or_insert(w);}}
 if readings.len()!=1{return Ok(None);}let w=readings.into_values().next().unwrap();let mentions=w["topicMentions"].as_array().cloned().unwrap_or_default();
 let mut candidates=vec![];
 for report in &rows{
  let topics=report["meaning"]["topics"].as_array().cloned().unwrap_or_default();let mut mappings=vec![];let mut valid=true;
  for m in &mentions{
   let ids=m["originalSynsetIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
   let forms=m["forms"].as_array().into_iter().flatten().filter_map(Value::as_str).map(norm).collect::<BTreeSet<_>>();
   let mut matches=vec![];
   for t in &topics{let label=t["entity"].as_str().unwrap_or("");let key=norm(label);let head=key.split_whitespace().last().unwrap_or("");let exact=forms.contains(&key)||forms.contains(head);
    let mut shared=BTreeSet::new();if !ids.is_empty(){for word in [key.as_str(),head]{shared.extend(bank.original_candidates(word,"n",cancel)?.into_keys().filter(|x|ids.contains(x.as_str())));}}
    if exact||!shared.is_empty(){matches.push(json!({"originalReportTopic":t,"sourceMention":m,"exactTopicTextOrHead":exact,"originalSharedLexicalSynsets":shared}));}
   }
   if matches.len()!=1{valid=false;break;}mappings.extend(matches);
  }
  if valid&&(!mentions.is_empty()||rows.len()==1){candidates.push((report.clone(),mappings));}
 }
 if candidates.len()!=1{return Ok(None);}let(report,mappings)=candidates.pop().unwrap();
 let mut witness=w;witness["actualPriorReportDigest"]=report["digest"].clone();witness["actualPriorObjectiveSource"]=report["originalSource"].clone();witness["sourceTopicAlignment"]=json!(mappings);witness["uniqueRetainedReport"]=json!(true);witness["originalObjectiveNotModified"]=json!(true);witness["sourceRoots"]=json!([s.source,report["originalSource"]]);witness["actualOriginalReportLanguage"]=report["meaning"]["actualOriginalReportLanguage"].clone();witness["actualCurrentRequestedResponseLanguage"]=json!(language);witness["originalReportSourceMeaningPreserved"]=json!(true);
 Ok(Some((report,witness)))
}
