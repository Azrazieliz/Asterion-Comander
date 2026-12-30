//! An original repair marker qualifies the operation, not a language for
//! every subordinate proposition. Acquire each original span independently
//! using the same native language and structure mechanisms as conversation.
use super::*;

pub(super) fn candidates(text:&str,memory:u64,context:&[String])->Result<(Vec<String>,Value),String>{
 let evidence=match control_language_structure::language_id_runtime::identify(text,memory/4){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>Value::Null,Err(e)=>return Err(e)};
 let mut languages=BTreeSet::new();let best=evidence["bestCandidate"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja"));
 let strong=evidence["sourceEvidenceQualified"]==true&&evidence["relativeSourceEvidenceQualified"]==true&&!matches!(evidence["sourceCalibrationLengthClass"].as_str(),Some("short"|"very-short"));
 if strong{if let Some(language)=best{languages.insert(language.to_owned());}}else{
  for row in evidence["rankedLanguages"].as_array().into_iter().flatten(){if row["actualIndependentSourceMembershipProposal"]==true{if let Some(language)=row["language"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")){languages.insert(language.to_owned());}}}
 }
 // Context is a proposal only. Do not select the marker's language
 // instead of an independently qualified contrary subordinate source.
 if !strong||languages.is_empty(){languages.extend(context.iter().filter(|v|matches!(v.as_str(),"en"|"fr"|"de"|"ja")).cloned());}
 Ok((languages.into_iter().collect(),evidence))
}
fn japanese_local_roles(s:&Interaction,text:&str,meaning:&mut Value)->Result<(),String>{
 let offset=super::super::exact_source_slice_offset(s,text).ok_or("E_INTEGRITY: original Japanese repair clause occurrence")?;
 for role in meaning["sourceRoleParticipants"].as_array_mut().into_iter().flatten(){if role["actualOriginalCaseRoleWitness"]!=true||role["actualOriginalRoleSpanAbsolute"]==true{continue;}let Some((a,b))=role["originalSourceSpan"][0].as_u64().zip(role["originalSourceSpan"][1].as_u64())else{continue;};let Some((x,y))=offset.checked_add(a).zip(offset.checked_add(b))else{return Err("E_INTEGRITY: original Japanese role offset".into());};let raw=text.get(a as usize..b as usize).ok_or("E_INTEGRITY: original Japanese role span")?;if s.text.get(x as usize..y as usize)!=Some(raw){return Err("E_INTEGRITY: original Japanese role source changed".into());}role["actualOriginalChildLocalRoleSpan"]=role["originalSourceSpan"].clone();role["originalSourceSpan"]=json!([x,y]);}
 Ok(())
}
fn read(s:&Interaction,text:&str,language:&str,evidence:&Value,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let reading=match language{
  "en"=>open_dialogue::repair_reading(s,text,memory,c)?,
  "ja"=>japanese_roles::read(s,text,grant,c)?,
  _=>match foreign_roles::read(s,text,language,grant,c)?{Some(v)=>Some(v),None=>interlingual_class::repair_reading(s,text,language,grant,c)?}
 };let Some(mut row)=reading else{return Ok(None);};
 if row["meaning"]["act"]!="assert"{return Ok(None);}
 if language=="en"{if row["completeCorrectionContentCoverage"]!=true{return Ok(None);}row["sourceEvidence"]["completeSourceCoverage"]=json!(true);}
 else{if row["sourceEvidence"]["completeSourceCoverage"]!=true{return Ok(None);}if language=="ja"{japanese_local_roles(s,text,&mut row["meaning"])?;}}
 let witness=if language=="en"{json!({"actualIndependentlyCompleteNativeEnglishCorrectionContent":true,"actualOriginalSourceLanguageHypothesis":evidence})}else{
  let selection=automatic_language::Selection{languages:vec![language.into()],explicit:s.language.split(['-','_']).next()==Some(language),evidence:evidence.clone()};let lemma=row["sourceEvidence"]["sourceLemma"].as_str().unwrap_or_default();
  let Some(w)=automatic_language::lexical_witness(&selection,language,lemma,row["sourceEvidence"]["sourceLexicalPart"].as_str().unwrap_or("VERB"),grant,c)?else{return Ok(None);};w
 };
 if !referent_context::correction_references_live(s,&row["meaning"]){return Ok(None);}
 let offset=super::super::exact_source_slice_offset(s,text).ok_or("E_INTEGRITY: independently read original correction clause")?;
 row["sourceEvidence"]["language"]=json!(language);row["sourceEvidence"]["actualIndependentOriginalClauseLanguageEvidence"]=witness;row["sourceEvidence"]["actualOriginalClauseTextSha256"]=json!(asterion_store::persistence::hash(text.as_bytes()));row["sourceEvidence"]["actualOriginalFullSourceLocalSpan"]=json!([offset,offset.checked_add(text.len()as u64).ok_or("E_INTEGRITY: original clause source span overflow")?]);Ok(Some(row))
}
/// Return the exact independent source portfolio even when one clause
/// cannot be resolved. No meaning is selected by successful execution or
/// by availability of a prior correction target.
pub(super) fn acquire(s:&Interaction,text:&str,marker_languages:&[String],grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let Some(spans)=foreign_roles::independent_source_spans(text,memory,c)?else{return Ok(json!({"actualCompleteOriginalClauseSegmentation":false,"actualOriginalCorrectionClausePortfolios":[],"actualExactlyOneCompleteOriginalReading":false}));};
 let Some(offset)=super::super::exact_source_slice_offset(s,text)else{return Err("E_INTEGRITY: original correction scope occurrence".into());};
 let mut readings=vec![];let mut inventories=vec![];let mut unresolved=0usize;
 for(a,b)in spans{if c.load(std::sync::atomic::Ordering::Relaxed){return Err("E_CANCELLED: native original correction language acquisition".into());}let raw=text.get(a..b).ok_or("E_INTEGRITY: original correction clause bytes")?;
  let (languages,evidence)=candidates(raw,memory,marker_languages)?;let mut alternatives=vec![];let mut attempted=vec![];
  for language in languages{match read(s,raw,&language,&evidence,grant,c){
   Ok(Some(row))=>{attempted.push(json!({"language":language,"actualCompleteOriginalMeaning":true}));alternatives.push(row);},
   Ok(None)=>attempted.push(json!({"language":language,"actualCompleteOriginalMeaning":false})),
   Err(e)if e.starts_with("E_RESOURCE")=>attempted.push(json!({"language":language,"actualCompleteOriginalMeaning":false,"actualResourceDeferred":true,"detail":e})),
   Err(e)=>return Err(e)
  }}
  // Do not collapse independently different grammatical readings merely
  // because their present target atom is the same. Exact full read
  // identity suffices; otherwise keep competing native meanings.
  let resolved=alternatives.first().filter(|first|alternatives.iter().all(|row|row["meaning"]==first["meaning"])&&!attempted.iter().any(|r|r["actualResourceDeferred"]==true)).cloned();
  let qualified=resolved.is_some();if let Some(row)=resolved{readings.push((a,b,row));}else{unresolved+=1;}
  inventories.push(json!({"actualOriginalClauseSpan":[a,b],"actualOriginalFullSourceLocalSpan":[offset.checked_add(a as u64),offset.checked_add(b as u64)],"actualOriginalClauseText":raw,"actualOriginalClauseTextSha256":asterion_store::persistence::hash(raw.as_bytes()),"actualOriginalClauseLanguageEvidence":evidence,"actualIndependentLanguageAttempts":attempted,"actualCompleteCompetingClauseMeanings":alternatives,"actualClauseMeaningResolved":qualified}));
 }
 let result=if unresolved==0{foreign_roles::bundle_correction_occurrences(s,text,readings)?}else{None};let out=json!({"actualCompleteOriginalClauseSegmentation":true,"actualOriginalCorrectionClausePortfolios":inventories,"actualUnresolvedClauseCount":unresolved,"actualExactlyOneCompleteOriginalReading":result.is_some(),"actualCompleteOriginalCorrectionReading":result,"actualMarkerLanguageNotSubordinateLanguage":true});
 if crate::cognition::workspace::serialized_extent(&out)?.saturating_mul(8)>memory{return Err("E_RESOURCE: original multilingual correction source portfolio exceeds memory grant".into());}Ok(out)
}
