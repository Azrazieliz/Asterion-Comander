//! A project correction is a typed source-scope delta proposal. Existing
//! objective bytes, independent clauses, modifiers and desired conditions
//! survive unless the owner actually supplies an unambiguous replacement
//! for that source role. No proposal changes or executes host Work.
use super::*;
fn span(v:&Value,text:&str)->Option<(usize,usize)>{let a=v[0].as_u64()?as usize;let b=v[1].as_u64()?as usize;if a>=b{return None;}text.get(a..b)?;Some((a,b))}
fn model(language:&str,memory:u64)->Result<Option<&'static control_language_structure::StructureModel>,String>{if language=="en"{Ok(Some(control_language_structure::embedded::model(memory)?))}else{Ok(control_language_structure::multilingual_pack::get(language,memory)?.map(|p|&p.model))}}
fn language_candidates(text:&str,correction_language:&str,memory:u64)->Result<(Vec<String>,Value),String>{
 let evidence=match control_language_structure::language_id_runtime::identify(text,memory/4){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>Value::Null,Err(e)=>return Err(e)};
 let mut languages=vec![];if let Some(language)=evidence["bestCandidate"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")&&evidence["relativeSourceEvidenceQualified"]==true){languages.push(language.to_owned());}
 if languages.is_empty(){languages.push("en".into());if matches!(correction_language,"fr"|"de"|"ja"){languages.push(correction_language.into());}}
 Ok((languages,evidence))
}
fn explicit_marker(s:&Interaction,w:&Value,correction:&str)->Option<Value>{
 let mut marker=w["actualOriginalOwnerRepairOperator"].clone();if marker["actualOriginalRevisionIntent"]!=true{return None;}
 let owner=w["originalOwnerSource"].as_str().filter(|v|registered_utterance(v))?;if owner!=s.source&&!conversation_graph::entries(s).into_iter().any(|r|r["originalSource"]==owner&&r["originalText"]==correction){return None;}
 let (a,b)=span(&marker["originalMarkerSpan"],correction)?;let original=correction.get(a..b)?.trim();if marker["originalMarkerText"]!=original||marker["originalDelimitedScopeStart"].as_u64().is_none_or(|v|v<b as u64||v>=correction.len()as u64){return None;}
 marker["actualOriginalOwnerCorrectionSource"]=json!(owner);marker["actualOriginalOwnerCorrectionTextSha256"]=json!(asterion_store::persistence::hash(correction.as_bytes()));Some(marker)
}
fn actual_edits(typed:&Value,original:&str,correction:&str)->Option<Vec<(usize,usize,String,Value)>>{
 if typed["actualCompleteUniqueTypedObjectiveRevision"]!=true||typed["actualSameLanguageSurfaceSplicePermitted"]!=true{return None;}
 let mut edits=vec![];for row in typed["actualSourceQualifiedClauseDeltas"].as_array()?{
  let d=&row["actualSourceSemanticDelta"];let (a,b)=span(&d["actualChangedOldSourceSpan"],original)?;let(u,v)=span(&d["actualChangedNewSourceSpan"],correction)?;
  if d["actualOldSourceText"]!=original.get(a..b)?||d["actualReplacementSourceText"]!=correction.get(u..v)?{return None;}
  edits.push((a,b,correction[u..v].to_owned(),json!({"actualOriginalSpan":[a,b],"actualOriginalSourceBytes":&original[a..b],"actualCurrentCorrectionSpan":[u,v],"actualReplacementSourceBytes":&correction[u..v],"actualSemanticDelta":d})));
 }
 edits.sort_by_key(|(a,_,_,_)|*a);if edits.is_empty()||edits.windows(2).any(|p|p[0].1>p[1].0){None}else{Some(edits)}
}
fn map_span(a:usize,b:usize,edits:&[(usize,usize,String,Value)])->Option<(usize,usize)>{if edits.iter().any(|(x,y,_,_)|a<*y&&b>*x){return None;}let mut shift=0i64;for(x,y,text,_)in edits{if *y<=a{shift=shift.saturating_add(text.len()as i64-(*y-*x)as i64);}else{break;}}Some((usize::try_from(a as i64+shift).ok()?,usize::try_from(b as i64+shift).ok()?))}
fn untouched_roles(prior:&Value,replay:&Value,original:&str,candidate:&str,edits:&[(usize,usize,String,Value)])->Value{
 let mut map=BTreeMap::<u64,u64>::new();let mut rows=vec![];let mut gaps=vec![];
 for token in prior["sourceTokens"].as_array().into_iter().flatten(){let Some((a,b))=span(&token["originalSpan"],original)else{continue;};let Some((x,y))=map_span(a,b,edits)else{continue;};
  let found=replay["sourceTokens"].as_array().into_iter().flatten().filter(|r|r["originalSpan"]==json!([x,y])&&candidate.get(x..y)==original.get(a..b)&&r["originalText"]==token["originalText"]).collect::<Vec<_>>();
  let [other]=found.as_slice()else{gaps.push(json!({"actualOriginalUntouchedToken":token,"actualMappedCandidateSpan":[x,y],"reason":"candidate-source-token-not-uniquely-replayed"}));continue;};
  if let Some((i,j))=token["tokenId"].as_u64().zip(other["tokenId"].as_u64()){map.insert(i,j);}
  rows.push(json!({"actualOriginalUntouchedSourceToken":token,"actualReplayedCandidateToken":other,"literalTextPreserved":true}));
 }
 for row in &rows{let a=&row["actualOriginalUntouchedSourceToken"];let b=&row["actualReplayedCandidateToken"];let parent=a["predictedParent"].as_u64().unwrap_or(0);
  let attached=if parent==0{b["predictedParent"]==0}else{map.get(&parent).is_none_or(|p|b["predictedParent"].as_u64()==Some(*p))};
  if a["partOfSpeech"]!=b["partOfSpeech"]||a["dependentRole"]!=b["dependentRole"]||!attached{gaps.push(json!({"actualOriginalUntouchedToken":a,"actualReplayedCandidateToken":b,"reason":"untouched-source-role-or-attachment-changed"}));}
 }
 json!({"actualUntouchedOriginalSourceRoleReplays":rows,"actualUntouchedSourceRoleReplayGaps":gaps,"actualAllUntouchedRoleAttachmentsPreserved":gaps.is_empty()})
}
pub(super) fn construct(s:&Interaction,original:&str,w:&Value,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let correction=w["originalOwnerText"].as_str().unwrap_or(&s.text);let language=w["language"].as_str().unwrap_or("en");let next=&w["sourceObligationContract"];let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let (languages,language_evidence)=language_candidates(original,language,memory)?;
 let marker=explicit_marker(s,w,correction);
 let mut readings=vec![];let mut prior_contracts=vec![];
 for prior_language in languages{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: source objective correction".into());}
  let source_model=match model(&prior_language,memory){Ok(Some(v))=>v,Ok(None)=>continue,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};
  let graph=control_language_structure::analyze(source_model,original,memory,cancel)?;let prior=control_language_structure::objective::source_contract_from_graph(source_model,original,&graph,&Value::Null)?;
  if let Some(marker)=&marker{if next["originalObjective"]==correction&&next["originalSha256"]==asterion_store::persistence::hash(correction.as_bytes()){
   let typed=match super::proposition_alignment::revision_delta(s,&prior,&prior_language,next,language,marker,grant,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>Some(json!({"actualSourceSemanticRevisionDeferredByGrant":true,"detail":e,"actualOriginalObjectiveRetained":true,"actualOriginalCorrectionRetained":true})),Err(e)=>return Err(e)};
   if let Some(typed)=typed{readings.push((prior_language.clone(),typed));}
  }}
  prior_contracts.push((prior_language,prior));
 }
 let valid=readings.iter().filter(|(_,r)|r["actualCompleteUniqueTypedObjectiveRevision"]==true).collect::<Vec<_>>();
 let selected=if let [one]=valid.as_slice(){Some(*one)}else{None};
 let typed=selected.map(|(_,v)|v.clone()).unwrap_or_else(||json!({"actualCompleteUniqueTypedObjectiveRevision":false,"actualCompetingOrIncompleteSourceRevisionReadings":readings}));
 let prior_language=selected.map(|(language,_)|language.as_str()).or_else(||prior_contracts.first().map(|(language,_)|language.as_str())).unwrap_or("en");
 let prior=prior_contracts.iter().find(|(language,_)|language==prior_language).map(|(_,v)|v).cloned().unwrap_or(Value::Null);
 let edits=actual_edits(&typed,original,correction);
 let mut kind="additive-unresolved-amendment";let mut candidate=format!("{original}\n\nOwner correction to reconcile: {correction}");let mut untouched=Value::Null;let mut replay=Value::Null;
 if typed["actualCompleteUniqueTypedObjectiveRevision"]==true&&typed["actualSameLanguageSurfaceSplicePermitted"]!=true{kind="source-qualified-cross-language-semantic-delta";}
 if let Some(edits)=edits.as_ref(){candidate=original.to_owned();for(a,b,text,_)in edits.iter().rev(){candidate.replace_range(*a..*b,text);}
  kind="exact-source-role-substitution-proposal";
  if let Some(source_model)=model(prior_language,memory)?{let g=control_language_structure::analyze(source_model,&candidate,memory,cancel)?;replay=control_language_structure::objective::source_contract_from_graph(source_model,&candidate,&g,&Value::Null)?;untouched=untouched_roles(&prior,&replay,original,&candidate,edits);}
 }
 Ok(json!({"kind":kind,"originalObjectiveSha256":asterion_store::persistence::hash(original.as_bytes()),"originalStructureRevision":prior["sourceStructureRevision"],"originalObligationCount":prior["candidateObligations"].as_array().map(Vec::len),"actualIndependentOriginalObjectiveLanguageEvidence":language_evidence,"actualPriorSourceLanguage":prior_language,"actualCorrectionSourceLanguage":language,"candidateObjective":candidate,"candidateObjectiveSha256":asterion_store::persistence::hash(candidate.as_bytes()),"actualSourceQualifiedTypedObjectiveRevision":typed,"sourceEditAlternatives":edits.as_ref().map(|v|v.iter().map(|r|&r.3).collect::<Vec<_>>()).unwrap_or_default(),"actualOriginalUntouchedRoleReplay":untouched,"candidateStructuralReplay":replay,"originalBytesOutsideProposedEditPreserved":true,"wholeObjectiveSemanticallyReconciled":false,"requiresOwnerConfirmation":true,"externalEffectsAuthorized":false,"actualHostObjectiveChanged":false}))
}
