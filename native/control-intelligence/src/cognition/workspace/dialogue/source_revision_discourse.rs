//! Native conversational knowledge-change history. Earlier statements,
//! owner corrections and present verified beliefs are different scopes.
//! Revisions preserve exact source lineage across topics and languages.
use super::*;
mod topic_scope;
const FIELD:&str="sourceKnowledgeRevisionDiscourse";
const SCHEMA:&str="asterion.control.source-knowledge-revision-discourse/1";
fn normal(v:&str)->String{v.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn atom(v:&Value)->Option<Atom>{decode::<Atom>(v,"original revised source proposition").ok().filter(|a|a.validate(true).is_ok())}
fn seal(mut v:Value)->Result<Value,String>{v.as_object_mut().map(|m|m.remove("digest"));v["digest"]=json!(digest("control.source-knowledge-revision-discourse",&v)?);Ok(v)}
fn valid(v:&Value)->bool{let source=v["revisionSource"].as_str().unwrap_or("");let historical=v["reviewedHistoricalCorrectionReplay"]["conditionalCorrectionOnly"]==true&&source.starts_with("reviewed-project:");if v["schema"]!=SCHEMA||!registered_utterance(source)&&!historical{return false;}seal(v.clone()).ok().is_some_and(|r|r["digest"]==v["digest"])}
fn rows(s:&Interaction)->Vec<Value>{let passages=s.evidence.historical_owner_passages().unwrap_or_default();s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(r)).filter(|r|{let h=&r["reviewedHistoricalCorrectionReplay"];h.is_null()||h["conditionalCorrectionOnly"]==true&&passages.iter().any(|p|p==&h["priorSource"])&&passages.iter().any(|p|p==&h["correctionSource"])}).cloned().collect()}
pub(super) fn observe_reviewed(s:&mut Interaction,records:&[Value])->Result<(),String>{if records.is_empty(){return Ok(());}let mut existing=rows(s);for h in records{if h["schema"]!="asterion.control.reviewed-historical-correction-replay/1"||h["conditionalCorrectionOnly"]!=true||h["allOriginalCorrectionClausesCovered"]!=true||h["externalEffectsAuthorized"]!=false{continue;}let root=&h["correctionSource"]["sourceRoot"];
 let record=seal(json!({"schema":SCHEMA,"revisionSource":root,"originalCorrectionText":h["correctionSource"]["originalText"],"originalCorrectionLanguage":h["correctionLanguage"],"originalPriorSourceTexts":[{"source":h["priorSource"]["sourceRoot"],"originalText":h["priorSource"]["originalText"]}],"changes":h["changes"],"sourceRoots":h["sourceRoots"],"actualRevisionTime":s.time,"reviewedHistoricalCorrectionReplay":h,"historicalStatementsNotPresentFacts":true,"externalEffectsAuthorized":false}))?;existing.retain(|r|r["revisionSource"]!=*root);existing.insert(0,record);}if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FIELD]=json!(existing);Ok(())}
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
 let local=s.meaning["actualOriginalUtteranceCorrections"].as_array().cloned().unwrap_or_default();let mut local_targets=vec![];
 for row in &local{let(Some(prior),Some(replacement))=(atom(&row["priorAtom"]),atom(&row["replacementAtom"]))else{continue;};if row["actualSourceLocalCorrection"]!=true||!s.knowledge.bases.iter().any(|f|f.atom==replacement&&f.sources.contains(&s.source)&&!f.epistemic.conditional()&&f.valid.contains(s.time)){continue;}let sources=row["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();roots.extend(sources.iter().cloned());changes.push(json!({"priorAtom":prior,"priorSources":sources,"replacementAtoms":[replacement],"actualOriginalUtteranceCorrection":true,"actualPriorSourceClauseNeverAsserted":true,"actualExactSourceLocalRevisionWitness":row}));local_targets.push(row.clone());}
 if changes.is_empty(){return Ok(());}
 roots.extend(s.meaning["clarifiedBy"]["referenceSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 roots.extend(s.meaning["crossContextCorrection"]["referenceSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 roots.extend(s.meaning["historicalOwnerCorrection"]["historicalSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 let prior_text=roots.iter().filter(|id|*id!=&s.source).filter_map(|id|source_text(s,id).map(|t|json!({"source":id,"originalText":t}))).collect::<Vec<_>>();
 let owner_role=if s.meaning["crossContextCorrection"].is_object(){let mut v=s.meaning["crossContextCorrection"].clone();if !local_targets.is_empty(){let mut targets=v["target"]["batchTargets"].as_array().cloned().unwrap_or_default();targets.extend(local_targets);v["target"]["batchTargets"]=json!(targets);}v}else if !local_targets.is_empty(){json!({"actualOriginalUtteranceRevisionOnly":true,"targetRevalidated":true,"priorWorldFactReplacedOnly":false,"target":{"batchTargets":local_targets},"ownerConfirmedReading":false,"actualOriginalSource":s.source})}else{Value::Null};
 let record=seal(json!({"schema":SCHEMA,"revisionSource":s.source,"originalCorrectionText":s.meaning["crossContextCorrection"]["originalText"].as_str().or_else(||s.meaning["historicalOwnerCorrection"]["originalCurrentCorrectionText"].as_str()).unwrap_or(&s.text),"originalCorrectionLanguage":s.language,"originalPriorSourceTexts":prior_text,"changes":changes,"sourceRoots":roots,"actualRevisionTime":s.time,"historicalOwnerAttribution":s.meaning["historicalOwnerCorrection"],"actualOwnerRoleCorrection":owner_role,"historicalStatementsNotPresentFacts":true,"externalEffectsAuthorized":false}))?;
 let mut prior=rows(s);prior.retain(|v|v["revisionSource"]!=s.source||v["changes"]!=record["changes"]);prior.insert(0,record.clone());
 if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FIELD]=json!(prior);
 s.answers["sourceRevisionConversationRecord"]=record;Ok(())
}
/// Retain the actual owner-selected local language-role correspondence.
/// Historical reviewed passages are only read-only lexical evidence; their
/// correction never becomes a current world fact through this lookup.
pub(super) fn applicable_role_corrections(s:&Interaction)->Vec<Value>{
 let mut result=vec![];for record in rows(s){let correction=&record["actualOwnerRoleCorrection"];let historical=&record["reviewedHistoricalCorrectionReplay"];
  if correction["targetRevalidated"]==true&&(correction["priorWorldFactReplacedOnly"]==true||correction["actualOriginalUtteranceRevisionOnly"]==true){let target=&correction["target"];let targets=target["batchTargets"].as_array().cloned().unwrap_or_else(||vec![target.clone()]);for t in targets{let mapping=&t["sourceLexicalMapping"];if mapping["originalForeignAtom"].is_object()&&(correction["ownerConfirmedReading"]==true||t["actualOwnerConfirmedCorrectionChoice"]==true||t["contextualExactRepair"].is_object()||t["sourceDisjointValidated"]==true){result.push(json!({"foreignAtom":mapping["originalForeignAtom"],"targetAtom":t["replacementAtom"],"originalRoleEvidence":t,"sourceRoots":record["sourceRoots"],"revisionSource":record["revisionSource"],"ownerConfirmedReading":correction["ownerConfirmedReading"]==true||t["actualOwnerConfirmedCorrectionChoice"]==true,"historicalConditionalOnly":false}));}}}
  if historical["actualAdjacentOriginalMessageIndexesRevalidated"]==true&&historical["conditionalCorrectionOnly"]==true{for change in historical["changes"].as_array().into_iter().flatten(){let t=&change["exactSourceRoleWitness"];if t["originalCurrentAtom"].is_object()&&t["replacementAtom"].is_object()&&t["onlyLocalMeaningAlignment"]==true&&t["uniqueRetainedReferentTuple"]==true{result.push(json!({"foreignAtom":t["originalCurrentAtom"],"targetAtom":t["replacementAtom"],"originalRoleEvidence":t,"sourceRoots":record["sourceRoots"],"revisionSource":record["revisionSource"],"historicalConditionalOnly":true}));}}}
 }result
}
/// Request-local lexical evidence cache shared by every competing source
/// dependency graph. Exact original concept candidates are unchanged.
struct RevisionLexicalIndex{forms:BTreeMap<String,BTreeSet<String>>,senses:BTreeMap<(String,String),BTreeSet<String>>,morphology:Option<std::sync::Arc<control_language_structure::morphology::Morphology>>}
impl RevisionLexicalIndex{
 fn new(model:&control_language_structure::StructureModel,memory:u64,cancel:&AtomicBool)->Result<Self,String>{let morphology=if let Some(space)=model.semantic.as_ref().filter(|v|control_language_structure::morphology::required_bytes(v)<=memory/2){Some(control_language_structure::morphology::owned(space,cancel)?)}else{None};Ok(Self{forms:BTreeMap::new(),senses:BTreeMap::new(),morphology})}
 fn forms(&mut self,model:&control_language_structure::StructureModel,raw:&str,cancel:&AtomicBool)->Result<BTreeSet<String>,String>{let key=raw.to_lowercase();if let Some(v)=self.forms.get(&key){return Ok(v.clone());}
  let mut forms=BTreeSet::from([key.clone()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(raw));}
  if let Some(m)=&self.morphology{let mut alternatives=m.infer_with_membership(raw,|_|true,cancel)?;alternatives.sort_by_key(|r|(std::cmp::Reverse(r.1),std::cmp::Reverse(r.2)));for(f,_,_)in alternatives.into_iter().take(6){forms.insert(f);}}
  self.forms.insert(key,forms.clone());Ok(forms)
 }
 fn senses(&mut self,language:&str,model:&control_language_structure::StructureModel,raw:&str,part:&str,english:&mut control_language_structure::lexical_knowledge::Bank,foreign:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<BTreeSet<String>,String>{
  let key=(raw.to_lowercase(),part.to_owned());if let Some(v)=self.senses.get(&key){return Ok(v.clone());}
  let forms=self.forms(model,raw,cancel)?;let mut result=BTreeSet::new();for f in &forms{if language=="en"{for p in [part,"v","n"]{result.extend(english.original_candidates(f,p,cancel)?.into_keys());}}else{result.extend(foreign.english_senses(language,f,Some(part),cancel)?.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)));}}
  self.senses.insert(key,result.clone());Ok(result)
 }
}
fn operation_graph(s:&Interaction,language:&str,model:&control_language_structure::StructureModel,graph:&Value,memory:u64,english:&mut control_language_structure::lexical_knowledge::Bank,foreign:&mut control_language_structure::interlingual_bank::Bank,anchors:&BTreeSet<String>,lexical:&mut RevisionLexicalIndex,cancel:&AtomicBool,forced_question:bool)->Result<Option<Value>,String>{
 let Some(nodes)=graph["tokens"].as_array()else{return Ok(None);};let Some(root)=nodes.iter().find(|n|n["head"]==0).and_then(|n|n["id"].as_u64())else{return Ok(None);};
 let question=forced_question||s.text.trim_end().ends_with(['?','？'])||nodes.iter().any(|n|n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int")));
 if !question{return Ok(None);}
 let mut witnesses=vec![];let mut references=vec![];let mut deictic=false;
 for n in nodes{
  let pos=n["partOfSpeech"].as_str().unwrap_or("");let tag=n["tag"].as_str().unwrap_or("");let raw=n["surface"].as_str().unwrap_or("");
  deictic|=tag.contains("PronType=Dem")||pos=="PRON"&&tag.contains("Person=3")||tag.contains("Poss=Yes")||matches!(raw.to_lowercase().as_str(),"our"|"my"|"now"|"it"|"this"|"that");
  let part=match pos{"VERB"=>"v","NOUN"=>"n","ADJ"=>"a","ADV"=>"r","PROPN"=>{references.push(json!({"surface":raw,"forms":[raw.to_lowercase()],"sourceSpan":n["byteSpan"],"originalPartOfSpeech":pos,"originalDependencyRole":n["relation"],"synsets":[]}));continue;},_=>continue};
  let forms=lexical.forms(model,raw,cancel)?;let senses=lexical.senses(language,model,raw,part,english,foreign,cancel)?;
  let overlap=senses.intersection(anchors).cloned().collect::<Vec<_>>();let operator=!overlap.is_empty()&&(n["id"]==root||n["head"]==root&&matches!(n["relation"].as_str(),Some("obj"|"nsubj"|"advmod"|"amod")));
  if operator{witnesses.push(json!({"sourceSpan":n["byteSpan"],"originalSourceText":raw,"sourceChangeSynsets":overlap}));}
  else if matches!(pos,"NOUN"|"PROPN"|"VERB"|"ADJ"){references.push(json!({"surface":raw,"forms":forms,"sourceSpan":n["byteSpan"],"originalPartOfSpeech":pos,"originalDependencyRole":n["relation"],"synsets":senses}));}
 }
 if witnesses.is_empty(){return Ok(None);}Ok(Some(json!({"language":language,"sourceChangeInquiryWitnesses":witnesses,"sourceReferences":references,"deictic":deictic,"originalSourceGraph":graph,"originalSourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,graph,&Value::Null).unwrap_or(Value::Null)})))
}
fn operation(s:&Interaction,grant:&Value,cancel:&AtomicBool,forced_question:bool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}
 let language=if matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){s.language.clone()}else{automatic_language::candidates(s,grant)?.languages.first().cloned().unwrap_or_else(||"en".into())};
 let model=if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}}else{let Some(p)=control_language_structure::multilingual_pack::get(&language,memory)?else{return Ok(None);}; &p.model};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let mut lexical=RevisionLexicalIndex::new(model,memory,cancel)?;let mut anchors=BTreeSet::new();for(w,p)in [("change","v"),("change","n"),("revise","v"),("revision","n"),("correction","n"),("correct","v"),("difference","n"),("different","a"),("modify","v"),("update","v")]{anchors.extend(english.original_candidates(w,p,cancel)?.into_keys());}
 if let Some(first)=operation_graph(s,&language,model,&graph,memory,&mut english,&mut foreign,&anchors,&mut lexical,cancel,forced_question)?{return Ok(Some(first));}
 // The lattice can change role/attachment, not the original exact source
 // lexical evidence. Look across all original content POS candidates
 // before paying for it; no positive candidate is narrowed here.
 let mut possible=false;for n in graph["tokens"].as_array().into_iter().flatten(){let Some(raw)=n["surface"].as_str().filter(|v|v.chars().any(char::is_alphabetic))else{continue;};for part in ["v","n","a","r"]{if !lexical.senses(&language,model,raw,part,&mut english,&mut foreign,cancel)?.is_disjoint(&anchors){possible=true;break;}}if possible{break;}}
 if !possible{return Ok(None);}
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;let mut candidates=BTreeMap::new();
 for row in lattice["hypotheses"].as_array().into_iter().flatten().take(6){if let Some(r)=operation_graph(s,&language,model,&row["graph"],memory,&mut english,&mut foreign,&anchors,&mut lexical,cancel,forced_question)?{
  let key=json!([r["sourceChangeInquiryWitnesses"].as_array().into_iter().flatten().map(|x|&x["sourceSpan"]).collect::<Vec<_>>(),r["sourceReferences"].as_array().into_iter().flatten().map(|x|&x["sourceSpan"]).collect::<Vec<_>>()]).to_string();candidates.entry(key).or_insert(r);
 }}
 if candidates.len()==1{Ok(candidates.into_values().next())}else{Ok(None)}
}
fn targets(s:&Interaction,w:&Value,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let prior=rows(s);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut exact=vec![];let mut lexical=vec![];let mut generic=vec![];
 for r in &prior{
  let row=topic_scope::qualify(s,r,w,&mut bank,cancel)?;
  if row["unmatchedSpecificReferences"].as_array().is_some_and(|v|!v.is_empty()){continue;}
  if row["exactOriginalRelationOrParticipantMentions"].as_array().is_some_and(|v|!v.is_empty()){exact.push(row);}
  else if row["lexicalTopicProposals"].as_array().is_some_and(|v|!v.is_empty()){lexical.push(row);}
  else{generic.push(row);}
 }
 if !exact.is_empty(){return Ok(exact);}if lexical.len()==1{return Ok(lexical);}
 if lexical.len()>1{return Ok(lexical);}
 if (w["deictic"]==true||w["sourceReferences"].as_array().is_none_or(Vec::is_empty)&&prior.first().is_some_and(|r|r["revisionSource"]==s.discourse["source"]))&&prior.len()==1&&generic.len()==1{let mut row=generic.pop().unwrap();row["uniqueRetainedRevisionContext"]=json!(true);return Ok(vec![row]);}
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
 // Lexical-only affinity can identify competing historical topics. Do not
 // collapse separate participants or operations into one revision history.
 let semantic_scopes=found.iter().flat_map(|r|r["record"]["changes"].as_array().into_iter().flatten()).filter_map(|v|atom(&v["priorAtom"])).map(|a|json!([a.predicate,a.arguments.first()]).to_string()).collect::<BTreeSet<_>>();
 if found.len()>1&&semantic_scopes.len()>1&&found.iter().all(|r|r["exactOriginalRelationOrParticipantMentions"].as_array().is_none_or(Vec::is_empty)){
  let choices=found.iter().map(|r|json!({"actualRevisionSource":r["record"]["revisionSource"],"originalCorrectionText":r["record"]["originalCorrectionText"],"sourceTopicQualification":r})).collect::<Vec<_>>();
  s.meaning=json!({"act":"source-conversation-clarification","originalSource":s.source,"revisionTopicAmbiguous":true,"readOnly":true});
  s.answers=json!({"status":"source-revision-topic-ambiguous","actualHistoricalRevisionCandidates":choices,"currentWorldFactsUnchanged":true,"externalEffectsAuthorized":false});
  s.responses.push(json!({"text":format!("More than one earlier revised topic could match your question. Which of these prior corrections do you mean?\n{}",choices.iter().filter_map(|r|r["originalCorrectionText"].as_str()).collect::<Vec<_>>().join("\n"))}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;return Ok(true);
 }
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
   reports.push(json!({"actualHistoricalRevision":r,"sourceTopicQualification":c,"selectedChange":change,"currentReplacementProofs":assessments,"originalPriorClaimNotRepresentedAsCurrentFact":true,"originalSourceCorrectionReused":true}));
  }
 }
 if reports.is_empty(){return Ok(false);}
 s.meaning=json!({"act":"source-knowledge-change-review","originalSource":s.source,"sourceObligationContract":w["originalSourceObligationContract"],"selectedRevisionSources":found.iter().map(|r|r["record"]["revisionSource"].clone()).collect::<Vec<_>>(),"sourceRoots":roots,"readOnly":true});
 s.answers=json!({"status":"source-knowledge-change-reviewed","originalInquiryWitness":w,"actualRevisionHistory":reports,"currentKnowledgeRevision":s.knowledge.revision,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text.join("\n")}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(true)
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{rows(s).iter().flat_map(|r|r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{json!(rows(s).into_iter().filter(|r|r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).all(|s|!removed.contains(s))).collect::<Vec<_>>())}
