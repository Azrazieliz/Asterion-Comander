//! Request-local coordination of source discourse. A plan chooses which
//! independently admitted read-only handler gets the first opportunity;
//! it is neither a parse adjudication, evidence nor effect authority.
use super::*;
fn norm(text:&str)->Vec<String>{text.split(|ch:char|!ch.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect()}
pub(super) fn arm(s:&Interaction,grant:&Value,cancel:&AtomicBool,forced_question:bool)->Result<Value,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let lang=if s.language=="auto"{automatic_language::candidates(s,grant)?.languages.first().cloned().unwrap_or_else(||"en".into())}else{s.language.clone()};
 let pack=if lang=="en"{None}else{control_language_structure::multilingual_pack::get(&lang,memory)?};
 let model=if let Some(pack)=pack{&pack.model}else if lang=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(Value::Null),Err(e)=>return Err(e)}}else{return Ok(Value::Null);};
 let graph=match control_language_structure::analyze(model,&s.text,memory,cancel){Ok(g)=>g,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(Value::Null),Err(e)=>return Err(e)};
 let Some(tokens)=graph["tokens"].as_array()else{return Ok(Value::Null);};
 // Exact source byte coverage is required even for dispatch proposals.
 if tokens.iter().any(|n|n["byteSpan"][0].as_u64().zip(n["byteSpan"][1].as_u64()).and_then(|(a,b)|s.text.get(a as usize..b as usize)).is_none_or(|v|Some(v)!=n["surface"].as_str())){return Ok(Value::Null);}
 let mut references=vec![];let mut conditions=vec![];let mut modal=vec![];
 for n in tokens{
  let tag=n["tag"].as_str().unwrap_or("");let rel=n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("");
  if tag.contains("PronType=Dem")||tag.contains("PronType=Prs")&&tag.contains("Person=3")||tag.contains("Poss=Yes"){references.push(n["byteSpan"].clone());}
  // Subordinate markers are only possible scope, never assumed conditional.
  if matches!(rel,"advcl"|"mark"){conditions.push(n["byteSpan"].clone());}
  if tag.contains("VerbType=Mod")||matches!(rel,"aux"|"cop"){modal.push(n["byteSpan"].clone());}
 }
 let questions=forced_question||s.text.trim_end().ends_with(['?','？'])||tokens.iter().any(|n|n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int")));
 let current=norm(&s.text);let candidates=intent_context::planning_references(s);
 let mut matches=vec![];let mut active=0usize;
 for r in candidates{
  if r["active"]==true{active+=1;}
  let exact=r["entities"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|e|{let words=norm(e);!words.is_empty()&&current.windows(words.len()).any(|p|p==words.as_slice())}).collect::<Vec<_>>();
  if !exact.is_empty()||r["active"]==true&&!references.is_empty(){matches.push(json!({"identity":r["identity"],"kind":r["kind"],"originalSource":r["originalSource"],"sourceRoots":r["sourceRoots"],"exactCurrentMentionCandidates":exact,"currentActive":r["active"]}));}
 }
 let has_context=!matches.is_empty()||active>0&&!conditions.is_empty();
 Ok(json!({"schema":"asterion.control.source-discourse-dispatch-plan/1","originalUtteranceSource":s.source,"originalUtteranceByteOffset":s.source_text_origin_offset,"originalTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"sourceStructureRevision":model.revision,"sourceLanguageCandidate":lang,"independentQuestionForce":questions,"possibleReferenceSpans":references,"possibleConditionSpans":conditions,"possibleModalSpans":modal,"candidatePriorSourceIntents":matches,"tryContextFirst":questions&&has_context,"tryModalFirst":!questions&&!modal.is_empty(),"selectionIsNotMeaningAdmission":true,"externalEffectsAuthorized":false}))
}
