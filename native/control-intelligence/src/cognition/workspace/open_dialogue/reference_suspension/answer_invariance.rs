//! Supervaluational answers over genuine source-level ambiguity. Do not select
//! an identity from which conclusion is true. Ask when any interpretation is
//! unknown, conditional, conflicting, or differs. For a common answer verify
//! the original fact/rule closure before speaking and retain every witness.
use super::*;
pub(super) fn unanimous(proofs:&[(String,Value)])->Option<&'static str>{
 if !(2..=12).contains(&proofs.len()){return None;}
 let mut names=BTreeSet::new();let mut stance=None;
 for(name,p)in proofs{
  if !names.insert(name)||p["closureComplete"]!=true||p["absenceIsFalse"]!=false||p["conditional"].as_array()?.len()!=0{return None;}
  let (yes,no)=(p["positive"].as_array()?,p["negative"].as_array()?);
  let (v,rows)=match (p["status"].as_str(),yes.is_empty(),no.is_empty()){
   (Some("supported"),false,true)=>("supported",yes),
   (Some("refuted"),true,false)=>("refuted",no),_=>return None};
  if stance.is_some_and(|x|x!=v)||rows.iter().any(|r|!r["belief"].is_string()||r["sources"].as_array().is_none_or(|a|a.is_empty())||!r["bindings"].as_object().is_some_and(|v|v.is_empty())){return None;}stance=Some(v);
 }
 stance
}
/// Skeptical inference with an unbound question variable. The intersection
/// contains only values with independent affirmative support on EVERY reading.
/// Different additional bindings remain possible; this cannot establish a
/// complete real-world list. Opposing evidence invalidates that binding in
/// its reading, even if an affirmative source exists as well.
pub(super) fn common_bindings(proofs:&[(String,Value)])->Option<(Vec<String>,bool)>{
 if !(2..=12).contains(&proofs.len()){return None;}let mut names=BTreeSet::new();let mut sets=vec![];
 for(name,p)in proofs{
  if !names.insert(name)||p["status"]!="bindings"||p["closureComplete"]!=true||p["absenceIsFalse"]!=false{return None;}
  let extract=|field:&str|->Option<BTreeSet<String>>{let mut out=BTreeSet::new();for row in p[field].as_array()?{
   let b=row["bindings"].as_object()?;if b.len()!=1||!row["belief"].is_string()||row["sources"].as_array().is_none_or(|a|a.is_empty()){return None;}
   let label=b.get("answer")?.as_str()?;if label.is_empty()||label.len()>512{return None;}out.insert(label.to_owned());if out.len()>48{return None;}
  }Some(out)};
  let mut yes=extract("positive")?;let no=extract("negative")?;let conditional=extract("conditional")?;
  yes.retain(|v|!no.contains(v)&&!conditional.contains(v));if yes.is_empty(){return None;}sets.push(yes);
 }
 let all_equal=sets.windows(2).all(|p|p[0]==p[1]);let common=sets.iter().skip(1).fold(sets[0].clone(),|a,b|a.intersection(b).cloned().collect());
 if common.is_empty()||common.len()>12{None}else{Some((common.into_iter().collect(),all_equal))}
}
/// A useful grounded partial answer can precede a clarification. Losing
/// unanimity does not erase the actual differences. Do not equate lack of a
/// positive proof with negative evidence, or give all cases as known facts.
fn conditional_cases(s:&mut Interaction,proofs:&[(String,Value)],variable:bool)->Option<()>{
 if !(2..=4).contains(&proofs.len()){return None;}let mut lines=vec![];let mut labels=BTreeSet::new();let mut useful=false;
 for(n,r)in proofs{if r["closureComplete"]!=true||r["absenceIsFalse"]!=false{return None;}let positive=r["positive"].as_array()?;let negative=r["negative"].as_array()?;let cond=r["conditional"].as_array()?;
  let text=if !variable{match r["status"].as_str()?{
   "supported" if !positive.is_empty()&&negative.is_empty()&&cond.is_empty()=>{useful=true;"supported".into()},
   "refuted" if positive.is_empty()&&!negative.is_empty()&&cond.is_empty()=>{useful=true;"contradicted".into()},
   "inconsistent"=>"the sources conflict".into(),"conditional"=>"only conditional evidence".into(),"unknown"=>"not established".into(),_=>"not established without qualification".into()
  }}else{
   if r["status"]!="bindings"{return None;}
   let mut yes=BTreeSet::new();let mut excluded=BTreeSet::new();
   for (rows,admit)in [(positive,true),(negative,false),(cond,false)]{for row in rows{
    if row["sources"].as_array().is_none_or(|v|v.is_empty())||!row["belief"].is_string(){return None;}
    let v=row["bindings"].as_object()?.get("answer")?.as_str()?;if admit{yes.insert(v);}else{excluded.insert(v);}
   }}
   let allowed=yes.difference(&excluded).map(|v|dialogue::scoped_subject_label(s,v)).collect::<Vec<_>>();if allowed.len()>4{return None;}
   if allowed.is_empty(){if excluded.is_empty(){"no supported answer".into()}else{"no uncontested answer".into()}}else{useful=true;format!("supported: {}",allowed.join(", "))}
  };
  labels.insert(text.clone());lines.push(format!("{}: {text}",dialogue::scoped_subject_label(s,n)));
 }
 if labels.len()<2||!useful{return None;}
 s.answers=json!({"status":"conditional-on-unresolved-reference","conditionalSummary":lines.join("; "),"readingsAndProofs":proofs,"independentCurrentProofReplay":true,"referenceSelected":false,"definitiveCommonAnswer":false,"absenceIsFalse":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 Some(())
}
pub(super) fn try_answer(s:&mut Interaction,row:&Value,memory:u64,work:u64,cancel:&AtomicBool)->Result<bool,String>{
 let detail=&row["unresolvedReference"];let Some(options)=detail["options"].as_array()else{return Ok(false);};let Some(slot)=detail["slot"].as_u64().filter(|v|*v<2).map(|v|v as usize)else{return Ok(false);};
 if !s.knowledge.complete()||!(2..=12).contains(&options.len())||s.knowledge.beliefs.len().saturating_mul(options.len()+1)>work.min(32768)as usize||memory<16<<20{return Ok(false);}
 let query=atoms(&row["meaning"])?;let [template]=query.as_slice()else{return Ok(false);};if template.arguments.len()!=2||template.arguments[slot]!=json!({"var":format!("unresolved_reference_{slot}")}){return Ok(false);}
 let variable=template.arguments[1-slot]==json!({"var":"answer"});let(mut proofs,mut used)=(vec![],0usize);
 for option in options{if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: ambiguity reasoning".into());}let Some(name)=option.as_str()else{return Ok(false);};
  let mut q=template.clone();q.arguments[slot]=option.clone();if q.validate(!variable).is_err(){return Ok(false);}
  let proof=s.knowledge.query(&q,s.time)?;used=used.saturating_add(serde_json::to_vec(&proof).map_err(|e|e.to_string())?.len());if used.saturating_mul(16)>memory as usize/4{return Ok(false);}proofs.push((name.to_owned(),proof));
 }
 // This function is called only after the ordinary renewable verifier has
 // finished. No direct jump from ambiguity to a factual answer is possible.
 let names=proofs.iter().map(|(n,_)|dialogue::scoped_subject_label(s,n)).collect::<Vec<_>>();let brief=names.join(", ");
 let (common,shared,all_equal,text)=if variable{
  let Some((values,equal))=common_bindings(&proofs)else{conditional_cases(s,&proofs,true);return Ok(false);};let values_text=values.iter().map(|v|dialogue::scoped_subject_label(s,v)).collect::<Vec<_>>().join(", ");
  let tail=if equal{"This is what the available sources support, not necessarily every possible answer."}else{"Other supported answers differ depending on which reference you meant."};
  ("open-bindings",values,equal,format!("{values_text} is supported on every reading ({brief}). {tail}"))
 }else{let Some(v)=unanimous(&proofs)else{conditional_cases(s,&proofs,false);return Ok(false);};(v,vec![],true,format!("{} for each possible reference here ({brief}). I don’t need to assume which one you meant.",if v=="supported"{"The evidence supports that"}else{"The evidence contradicts that"}))};
 let source_roots=proofs.iter().flat_map(|(_,p)|p[if common=="refuted"{"negative"}else{"positive"}].as_array().into_iter().flatten()).filter(|r|!variable||r["bindings"]["answer"].as_str().is_some_and(|v|shared.iter().any(|a|a==v))).flat_map(|r|r["sources"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect::<BTreeSet<_>>();
 s.answers=json!({"status":"reference-independent-answer","commonSourceStatus":common,"sharedSupportedBindings":shared,"allCurrentSupportedSetsEqual":all_equal,"closedWorldCompletenessClaim":false,"independentCurrentProofReplay":true,"referenceSelected":false,"actualReferenceRemainsUnknown":true,"allSourceOptions":options,"readingsAndProofs":proofs,"originalSourceRoots":source_roots,"sourceTruthIndependentlyEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 s.meaning=json!({"act":"source-reference-invariant-query","originalQuestionSource":s.source,"originalQuestionRoleSpans":row["sourceRoles"],"originalLexicalEvidence":row["lexicalEvidence"],"unresolvedSourceTemplate":row["meaning"],"possibleReferences":options});
 s.responses.push(json!({"text":text}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;experience(s,"language.answer-invariant-under-unknown-reference",1,Some(true),Value::Null);Ok(true)
}

/// The original source candidate and discourse choices remain unasserted
/// through the normal reason -> verify -> answer lifecycle. This is separate
/// from the original question's truth value, which is not an identity cue.
pub(super) fn stage(s:&mut Interaction,row:&Value,detail:&Value)->Result<(),String>{
 s.meaning=json!({"act":"source-reference-under-inquiry","candidateFrame":row,"originalReferenceDetail":detail,"source":s.source,"textFingerprint":digest("control.open-reference-source",&json!(&s.text))?});
 s.phase="reason".into();s.pending=None;s.blocker=Value::Null;Ok(())
}
pub(crate) fn finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(10000);let meaning=s.meaning.clone();
 if s.phase!="answer"||meaning["act"]!="source-reference-under-inquiry"||meaning["source"]!=s.source||meaning["textFingerprint"]!=digest("control.open-reference-source",&json!(&s.text))?{return Err("E_REFERENCE: original ambiguity changed during verification".into());}
 let detail=meaning["originalReferenceDetail"].clone();
 if let (Some(original),Some(source))=(meaning["originalClarifiedText"].as_str(),meaning["originalClarifiedSource"].as_str()){
  if !registered_utterance(source)||detail["originalUnresolvedSourceFrame"]["textFingerprint"]!=digest("control.open-reference-source",&json!(original))?||detail["originalUnresolvedSourceFrame"]["originalSource"]!=source||meaning["narrowingObservation"]["replySource"]!=s.source{return Err("E_REFERENCE: narrowed original or reply source changed".into());}
  let reply=std::mem::replace(&mut s.text,original.to_owned());let reply_source=std::mem::replace(&mut s.source,source.to_owned());
  let result=(||->Result<(),String>{if try_answer(s,&meaning["candidateFrame"],memory,work,cancel)?{
    s.answers["clarificationObservation"]=meaning["narrowingObservation"].clone();s.answers["clarificationSources"]=meaning["referenceSources"].clone();
    s.answers["originalUnnarrowedOptions"]=detail["originalUnresolvedSourceFrame"]["allOriginallyParsedReferences"].clone();s.answers["distinctNamesRemainAfterObservation"]=json!(true);
   }else{s.meaning=Value::Null;dialogue::offer_open_reference(s,detail,memory,cancel)?;let mut roots=reference_sources(&s.discourse["clarification"]).map(str::to_owned).collect::<BTreeSet<_>>();roots.extend(reference_sources(&meaning).map(str::to_owned));s.discourse["clarification"]["referenceSources"]=json!(roots);}Ok(())})();
  s.source=reply_source;s.text=reply;return result;
 }
 if try_answer(s,&meaning["candidateFrame"],memory,work,cancel)?{return Ok(());}
 s.meaning=Value::Null;dialogue::offer_open_reference(s,detail,memory,cancel)
}
