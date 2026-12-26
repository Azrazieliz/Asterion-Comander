//! Native conversational knowledge-change history. Earlier statements,
//! owner corrections and present verified beliefs are different scopes.
//! Revisions preserve exact source lineage across topics and languages.
use super::*;
const FIELD:&str="sourceKnowledgeRevisionDiscourse";
const SCHEMA:&str="asterion.control.source-knowledge-revision-discourse/1";
fn normal(v:&str)->String{v.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn atom(v:&Value)->Option<Atom>{decode::<Atom>(v,"original revised source proposition").ok().filter(|a|a.validate(true).is_ok())}
fn seal(mut v:Value)->Result<Value,String>{v.as_object_mut().map(|m|m.remove("digest"));v["digest"]=json!(digest("control.source-knowledge-revision-discourse",&v)?);Ok(v)}
fn valid(v:&Value)->bool{if v["schema"]!=SCHEMA||!v["revisionSource"].as_str().is_some_and(registered_utterance){return false;}seal(v.clone()).ok().is_some_and(|r|r["digest"]==v["digest"])}
fn rows(s:&Interaction)->Vec<Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(r)).take(48).cloned().collect()}
fn source_text(s:&Interaction,source:&str)->Option<String>{
 s.discourse["sourceConversationIntentGraph"].as_array().into_iter().flatten().find(|r|r["originalSource"]==source).and_then(|r|r["originalText"].as_str()).map(str::to_owned)
}
fn current(s:&Interaction,a:&Atom)->Result<Value,String>{if !s.knowledge.complete(){return Ok(Value::Null);}s.knowledge.query(a,s.time)}
pub(super) fn observe(s:&mut Interaction)->Result<(),String>{
 if s.phase!="done"||s.meaning["act"]!="assert"||s.answers["closureComplete"]!=true||!registered_utterance(&s.source){return Ok(());}
 let mut changes=vec![];let mut roots=BTreeSet::from([s.source.clone()]);
 if let Some(prior)=atom(&s.revision_receipt["priorAtom"]){let replacement=s.revision_receipt["replacementAtoms"].as_array().into_iter().flatten().filter_map(atom).collect::<Vec<_>>();
  let sources=s.revision_receipt["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();roots.extend(sources.iter().cloned());
  changes.push(json!({"priorFactId":s.revision_receipt.get("supersededFact").unwrap_or(&s.revision_receipt["historicalFactId"]),"historicalConditionalStatementPreserved":s.revision_receipt["historicalOwnerCorrection"]==true,"priorAtom":prior,"priorSources":sources,"replacementAtoms":replacement,"actualSourceRevisionReceipt":s.revision_receipt}));
 }else if let Some(batch)=s.revision_receipt["atomicCorrectionTargets"].as_array(){
  for row in batch{let(Some(prior),Some(replacement))=(atom(&row["priorAtom"]),atom(&row["replacementAtom"]))else{continue;};let sources=row["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();roots.extend(sources.iter().cloned());changes.push(json!({"priorFactId":row["factId"],"priorAtom":prior,"priorSources":sources,"replacementAtoms":[replacement],"actualAtomicSourceRevision":true}));}
 }else if s.revision_receipt["supersededEvent"].is_string(){
  for row in s.meaning["eventCorrection"]["priorFacts"].as_array().into_iter().flatten(){let Some(prior)=atom(&row["atom"])else{continue;};let sources=row["sources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();roots.extend(sources.iter().cloned());let replacement=atoms(&s.meaning).unwrap_or_default().into_iter().filter(|a|a.predicate==prior.predicate&&a.arguments.len()==prior.arguments.len()).collect::<Vec<_>>();changes.push(json!({"priorAtom":prior,"priorFactId":row["id"],"priorSources":sources,"replacementAtoms":replacement,"eventRoleRevision":true}));}
 }
 if changes.is_empty(){return Ok(());}
 roots.extend(s.meaning["historicalOwnerCorrection"]["historicalSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 let prior_text=roots.iter().filter(|id|*id!=&s.source).filter_map(|id|source_text(s,id).map(|t|json!({"source":id,"originalText":t}))).collect::<Vec<_>>();
 let record=seal(json!({"schema":SCHEMA,"revisionSource":s.source,"originalCorrectionText":s.meaning["crossContextCorrection"]["originalText"].as_str().or_else(||s.meaning["historicalOwnerCorrection"]["originalCurrentCorrectionText"].as_str()).unwrap_or(&s.text),"originalCorrectionLanguage":s.language,"originalPriorSourceTexts":prior_text,"changes":changes,"sourceRoots":roots,"actualRevisionTime":s.time,"historicalOwnerAttribution":s.meaning["historicalOwnerCorrection"],"historicalStatementsNotPresentFacts":true,"externalEffectsAuthorized":false}))?;
 let mut prior=rows(s);prior.retain(|v|v["revisionSource"]!=s.source||v["changes"]!=record["changes"]);prior.insert(0,record.clone());prior.truncate(48);
 if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FIELD]=json!(prior);
 s.answers["sourceRevisionConversationRecord"]=record;Ok(())
}
fn operation(s:&Interaction,grant:&Value,cancel:&AtomicBool,forced_question:bool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}
 let language=if matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){s.language.clone()}else{automatic_language::candidates(s,grant)?.languages.first().cloned().unwrap_or_else(||"en".into())};
 let model=if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}}else{let Some(p)=control_language_structure::multilingual_pack::get(&language,memory)?else{return Ok(None);}; &p.model};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let Some(nodes)=graph["tokens"].as_array()else{return Ok(None);};let Some(root)=nodes.iter().find(|n|n["head"]==0).and_then(|n|n["id"].as_u64())else{return Ok(None);};
 let question=forced_question||s.text.trim_end().ends_with(['?','？'])||nodes.iter().any(|n|n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int")));
 if !question{return Ok(None);}
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let mut anchors=BTreeSet::new();for(w,p)in [("change","v"),("change","n"),("revise","v"),("revision","n"),("correction","n"),("correct","v"),("difference","n"),("different","a"),("modify","v"),("update","v")]{anchors.extend(english.original_candidates(w,p,cancel)?.into_keys());}
 let mut witnesses=vec![];let mut references=vec![];let mut deictic=false;
 for n in nodes{
  let pos=n["partOfSpeech"].as_str().unwrap_or("");let tag=n["tag"].as_str().unwrap_or("");let raw=n["surface"].as_str().unwrap_or("");
  deictic|=tag.contains("PronType=Dem")||pos=="PRON"&&tag.contains("Person=3")||tag.contains("Poss=Yes")||matches!(raw.to_lowercase().as_str(),"our"|"my"|"now"|"it"|"this"|"that");
  let part=match pos{"VERB"=>"v","NOUN"=>"n","ADJ"=>"a","ADV"=>"r","PROPN"=>{references.push(json!({"surface":raw,"forms":[raw.to_lowercase()],"sourceSpan":n["byteSpan"],"synsets":[]}));continue;},_=>continue};
  let mut forms=BTreeSet::from([raw.to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(raw));if control_language_structure::morphology::required_bytes(space)<=memory/2{let m=control_language_structure::morphology::owned(space,cancel)?;let mut alternatives=m.infer_with_membership(raw,|_|true,cancel)?;alternatives.sort_by_key(|r|(std::cmp::Reverse(r.1),std::cmp::Reverse(r.2)));for(f,_,_)in alternatives.into_iter().take(6){forms.insert(f);}}}
  let mut senses=BTreeSet::new();
  for f in &forms{if language=="en"{for p in [part,"v","n"]{senses.extend(english.original_candidates(f,p,cancel)?.into_keys());}}else{senses.extend(foreign.english_senses(&language,f,Some(pos),cancel)?.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)));}}
  let overlap=senses.intersection(&anchors).cloned().collect::<Vec<_>>();let operator=!overlap.is_empty()&&(n["id"]==root||n["head"]==root&&matches!(n["relation"].as_str(),Some("obj"|"nsubj"|"advmod"|"amod")));
  if operator{witnesses.push(json!({"sourceSpan":n["byteSpan"],"originalSourceText":raw,"sourceChangeSynsets":overlap}));}
  else if matches!(pos,"NOUN"|"PROPN"|"VERB"|"ADJ"){references.push(json!({"surface":raw,"forms":forms,"sourceSpan":n["byteSpan"],"synsets":senses}));}
 }
 if witnesses.is_empty(){return Ok(None);}Ok(Some(json!({"language":language,"sourceChangeInquiryWitnesses":witnesses,"sourceReferences":references,"deictic":deictic,"originalSourceGraph":graph,"originalSourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,&graph,&Value::Null).unwrap_or(Value::Null)})))
}
fn targets(s:&Interaction,w:&Value,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let prior=rows(s);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut exact=vec![];let mut lexical=vec![];
 for r in &prior{
  let mut words=BTreeSet::new();let mut synsets=BTreeSet::new();
  for c in r["changes"].as_array().into_iter().flatten(){for a in std::iter::once(&c["priorAtom"]).chain(c["replacementAtoms"].as_array().into_iter().flatten()).filter_map(atom){
   words.insert(a.predicate.clone());for v in a.arguments.iter().filter_map(Value::as_str){words.extend(normal(v).split_whitespace().map(str::to_owned));}
   if !a.predicate.contains(':'){synsets.extend(bank.original_candidates(&a.predicate,"v",cancel)?.into_keys());}
  }}
  let mut matches=vec![];let mut semantic=vec![];
  for n in w["sourceReferences"].as_array().into_iter().flatten(){if n["forms"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|v|words.contains(v)){matches.push(n.clone());}
   else{let ids=n["synsets"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|synsets.contains(*v)).collect::<Vec<_>>();if !ids.is_empty(){semantic.push(json!({"sourceMention":n,"sharedOriginalSynsets":ids,"lexicalTopicProposalNotIdentity":true}));}}
  }
  let candidate=json!({"record":r,"exactOriginalRelationOrParticipantMentions":matches,"lexicalTopicProposals":semantic});
  if !matches.is_empty(){exact.push(candidate);}else if !semantic.is_empty(){lexical.push(candidate);}
 }
 if !exact.is_empty(){return Ok(exact);}if !lexical.is_empty(){return Ok(lexical);}
 if w["deictic"]==true&&prior.len()==1{return Ok(vec![json!({"record":prior[0],"uniqueRetainedRevisionContext":true})]);}
 Ok(vec![])
}
fn render(s:&Interaction,a:&Atom,grant:&Value,cancel:&AtomicBool)->Result<String,String>{
 if s.language=="en"{if let Some(t)=realize_scoped_leaf(s,&json!(a),grant,cancel)?{return Ok(t);}}
 else if let Some(t)=surface_graph::realize_multilingual(s,a,grant,cancel)?.and_then(|r|r["text"].as_str().map(str::to_owned)){return Ok(t);}
 Ok(format!("{}{}({})",if a.negative{"not "}else{""},a.predicate,a.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", ")))
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool,forced_question:bool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||rows(s).is_empty()||s.text.len()>1024{return Ok(false);}
 let Some(w)=operation(s,grant,cancel,forced_question)?else{return Ok(false);};let found=targets(s,&w,grant,cancel)?;if found.is_empty(){return Ok(false);}
 let language=w["language"].as_str().unwrap_or("en").to_owned();s.language=language.clone();
 // Multiple independent source revisions to the same explicitly named
 // relation are useful history, not ambiguity about changing a fact now.
 let mut reports=vec![];let mut text=vec![];let mut roots=BTreeSet::new();
 for c in found.iter().rev().take(8){let r=&c["record"];roots.extend(r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
  for change in r["changes"].as_array().into_iter().flatten(){let Some(prior)=atom(&change["priorAtom"])else{continue;};let old=render(s,&prior,grant,cancel)?;
   let mut new=vec![];let mut assessments=vec![];
   for a in change["replacementAtoms"].as_array().into_iter().flatten().filter_map(atom){let content=render(s,&a,grant,cancel)?;let proof=current(s,&a)?;let status=proof["status"].as_str().unwrap_or("unknown");new.push((content,status.to_owned()));assessments.push(json!({"replacementAtom":a,"currentProof":proof,"historicalReplacementNotAutomaticallyPresentFact":true}));}
   if new.is_empty(){continue;}
   let replacement=new.iter().map(|(v,status)|if status=="supported"{v.clone()}else{format!("{v} ({status})")}).collect::<Vec<_>>().join(" ");
   text.push(match language.as_str(){"fr"=>format!("Auparavant : {old} Après votre correction : {replacement}"),"de"=>format!("Zuvor: {old} Nach Ihrer Korrektur: {replacement}"),"ja"=>format!("訂正前：{old} 訂正後：{replacement}"),_=>format!("Earlier, you said: {old} Your correction changed that to: {replacement}")});
   reports.push(json!({"actualHistoricalRevision":r,"selectedChange":change,"currentReplacementProofs":assessments,"originalPriorClaimNotRepresentedAsCurrentFact":true,"originalSourceCorrectionReused":true}));
  }
 }
 if reports.is_empty(){return Ok(false);}
 s.meaning=json!({"act":"source-knowledge-change-review","originalSource":s.source,"sourceObligationContract":w["originalSourceObligationContract"],"selectedRevisionSources":found.iter().map(|r|r["record"]["revisionSource"].clone()).collect::<Vec<_>>(),"sourceRoots":roots,"readOnly":true});
 s.answers=json!({"status":"source-knowledge-change-reviewed","originalInquiryWitness":w,"actualRevisionHistory":reports,"currentKnowledgeRevision":s.knowledge.revision,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text.join("\n")}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(true)
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{rows(s).iter().flat_map(|r|r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{json!(rows(s).into_iter().filter(|r|r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).all(|s|!removed.contains(s))).collect::<Vec<_>>())}
