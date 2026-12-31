//! Candidate language selection from original-source learned evidence, never
//! an unqualified language claim. Explicit owner source language wins. Short
//! open-set ambiguities are resolved only by independently complete native
//! source structural and lexical readings, not by guessing from accents.
use super::*;
#[derive(Clone)]pub(super) struct Selection{pub languages:Vec<String>,pub explicit:bool,pub evidence:Value}
fn parent_language_candidate(s:&Interaction)->Option<(String,Value)>{
 let row=&s.discourse["actualParentSentenceLanguageContext"];let parent=&row["actualParentSourceContext"];let language=parent["actualParentLanguageCandidate"].as_str().filter(|v|matches!(*v,"fr"|"de"|"ja"))?;
 if row["actualCandidateLanguageNotOwnerInstruction"]!=true||row["actualChildOriginalSource"]!=s.source||parent["actualOriginalParentSource"]!=s.source||row["actualChildTextSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||row["actualChildSourceSpan"]!=json!([s.source_text_origin_offset,s.source_text_origin_offset.saturating_add(s.text.len()as u64)]){return None;}
 if parent["actualParentExplicitLanguage"]!=true&&parent["actualParentNativeLanguageEvidence"]["relativeSourceEvidenceQualified"]!=true{return None;}
 Some((language.into(),row.clone()))
}
/// A fallback decoder must not reinterpret an explicitly selected source
/// language as another language merely because the latter can invent a
/// syntactically complete reading with unknown lexical operands. Preserve
/// exact parent-child source language authority across ordinary clauses.
pub(super) fn original_grammar_permitted(s:&Interaction,language:&str)->bool{
 if let Some((parent,receipt))=parent_language_candidate(s){if receipt["actualParentSourceContext"]["actualParentExplicitLanguage"]==true{return language==parent.as_str();}}
 let selected=s.language.split(['-','_']).next().unwrap_or("");
 !matches!(selected,"fr"|"de"|"ja")||selected==language
}
pub(super) fn candidates(s:&Interaction,grant:&Value)->Result<Selection,String>{
 let lang=s.language.split(['-','_']).next().unwrap_or("");
 if matches!(lang,"fr"|"de"|"ja"){return Ok(Selection{languages:vec![lang.into()],explicit:true,evidence:json!({"explicitOwnerLanguage":lang})});}
 if !matches!(lang,"en"|"auto"){return Ok(Selection{languages:vec![],explicit:true,evidence:Value::Null});}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let sha=asterion_store::persistence::hash(s.text.as_bytes());let cached=&s.discourse["actualNativeCurrentRequestLanguageSelection"];
 // Reuse the exact-current structural acquisition rather than pay for
 // language identification at every specialist entry.
 let evidence=if cached["actualOriginalRequestSha256"]==sha&&cached["actualOriginalRequestSource"]==s.source&&cached["actualNativeSourceLanguageEvidence"]["actualAllAcquiredLanguageFitMembershipCompared"]==true{cached["actualNativeSourceLanguageEvidence"].clone()}else{match control_language_structure::language_id_runtime::identify(&s.text,memory/4){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>Value::Null,Err(e)=>return Err(e)}};
 let best=evidence["bestCandidate"].as_str().unwrap_or("");let short=matches!(evidence["sourceCalibrationLengthClass"].as_str(),Some("short"|"very-short"));let uncertain=evidence["sourceEvidenceQualified"]!=true||short;
 let mut languages=Vec::new();let mut proposals=vec![];
 if matches!(best,"fr"|"de"|"ja")&&evidence["relativeSourceEvidenceQualified"]==true{languages.push(best.to_owned());}
 if uncertain{
  // Ambiguous short source text can have competing supported script /
  // lexical evidence in any acquired language. No hardcoded language
  // pairing, and no numerical hypothesis becomes semantic admission.
  for row in evidence["rankedLanguages"].as_array().into_iter().flatten(){let Some(language)=row["language"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja"))else{continue;};if row["actualIndependentSourceMembershipProposal"]!=true{continue;}proposals.push(row.clone());if language!="en"&&!languages.iter().any(|v|v==language){languages.push(language.to_owned());}}
 }
 let mut actual=if evidence.is_object(){evidence.clone()}else{json!({})};
 let hint=&s.discourse["actualCurrentSpeechSourceLanguageHint"];
 if (uncertain||evidence["relativeSourceEvidenceQualified"]!=true)&&hint["actualOriginalSource"]==s.source&&hint["actualOriginalTextSha256"]==sha&&hint["actualHostRecognitionLanguageNotOwnerInstruction"]==true{
    if let Some(language)=hint["actualRecognitionLocaleCandidate"].as_str().filter(|v|matches!(*v,"fr"|"de"|"ja")){
        if !languages.iter().any(|v|v==language){languages.push(language.into());}
        actual["actualHostRecognitionLocaleCandidate"]=hint.clone();actual["actualRecognitionLocaleRequiresIndependentOriginalMeaning"]=json!(true);
    }
 }
 if (uncertain||evidence["relativeSourceEvidenceQualified"]!=true)&&s.live_acoustic_source["actualOrdinaryAcousticSourceEphemeral"]==true&&s.live_acoustic_source["actualCurrentOriginalSource"]==s.source&&s.live_acoustic_source["actualFinalRecognitionCandidateSha256"]==sha{
    if let Some(language)=s.live_acoustic_source["actualRecognitionLocaleCandidate"].as_str().filter(|v|matches!(*v,"fr"|"de"|"ja")){
        if !languages.iter().any(|v|v==language){languages.push(language.into());}
        actual["actualCurrentVerifiedAcousticLocaleCandidate"]=json!(language);actual["actualAcousticLocaleRequiresIndependentOriginalMeaning"]=json!(true);
    }
 }
 actual["actualCompetingCurrentSourceLanguageProposals"]=json!(proposals);actual["actualLanguageCandidateRequiresIndependentCompleteOriginalMeaning"]=json!(true);
 if uncertain||evidence["relativeSourceEvidenceQualified"]!=true||best.is_empty(){if let Some((language,parent))=parent_language_candidate(s){if !languages.contains(&language){languages.push(language.clone());}actual["actualIndependentCurrentSourceLanguageEvidence"]=evidence.clone();actual["actualExactParentSentenceLanguageCandidate"]=parent;actual["actualAdditionalSourceLanguageCandidate"]=json!(language);actual["actualParentContextDoesNotEstablishChildLanguage"]=json!(true);}}
 Ok(Selection{languages,explicit:false,evidence:actual})
}
pub(super) fn lexical_witness(selection:&Selection,language:&str,lemma:&str,part:&str,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{if selection.explicit{return Ok(Some(json!({"explicitOwnerLanguage":language})));}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/4);let source=match bank.source_lemma_evidence(language,lemma,Some(part),cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};if source["originalSourceLemmaAttested"]!=true{return Ok(None);}Ok(Some(json!({"sourceCandidateIdentification":selection.evidence,"independentOriginalSourceLexicalMembership":source,"sourceLanguageCandidateIndependentlyStructurallyRead":true,"languageEvidenceNotContentFilter":true,"generalLanguageIdentificationQualified":false}))) }
pub(super) fn independently_read_english(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let knowledge=json!(s.knowledge);let ask=s.text.trim_end().ends_with('?');
 match document_open_reading(&s.text,&s.source,&s.model,Some(&knowledge),ask,memory/2,cancel){
  Ok(v)=>Ok(v.filter(|r|matches!(r["meaning"]["act"].as_str(),Some("assert"|"query"))&&r["meaning"]["atoms"].as_array().is_some_and(|atoms|!atoms.is_empty()&&atoms.iter().all(|atom|atom["predicate"].as_str().is_some_and(|p|!p.starts_with("owner-lexeme:")))))),
  Err(e)if e.starts_with("E_RESOURCE")=>Ok(None),Err(e)=>Err(e)
 }
}
pub(super) fn english_source_conflict(s:&Interaction,selection:&Selection,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{if selection.explicit{return Ok(false);}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if let Ok(meaning)=compose(s,&s.text,0){if matches!(meaning["act"].as_str(),Some("assert"|"query"|"rule"|"count-query"|"alternative-query"))&&meaning.get("supersedesFact").is_none(){return Ok(true);}}let knowledge=json!(s.knowledge);let ask=s.text.trim_end().ends_with('?');let row=match document_open_reading(&s.text,&s.source,&s.model,Some(&knowledge),ask,memory/2,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(true),Err(e)=>return Err(e)};Ok(row.is_some_and(|v|matches!(v["meaning"]["act"].as_str(),Some("assert"|"query"))&&v["meaning"]["atoms"].as_array().is_some_and(|atoms|!atoms.is_empty()&&atoms.iter().all(|atom|atom["predicate"].as_str().is_some_and(|p|!p.starts_with("owner-lexeme:"))))))}
