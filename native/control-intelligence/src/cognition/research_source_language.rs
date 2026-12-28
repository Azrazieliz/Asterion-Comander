//! Determine an original document's language independently of the owner's
//! question language. Only actually calibrated exact original source spans
//! support a route; no translation, new source claims or network authority.
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool,Ordering};
fn cut(text:&str,mut x:usize)->usize{x=x.min(text.len());while !text.is_char_boundary(x){x-=1;}x}
pub(super) fn route(source:&Value,fallback:&str,work:u64,memory:u64,c:&AtomicBool)->Result<(Value,u64),String>{
 let text=source["sourceText"].as_str().ok_or("E_SCOPE: original language routing source text")?;
 let pin=asterion_store::persistence::hash(text.as_bytes());if source["sourceSha256"]!=pin{return Err("E_INTEGRITY: original language route source bytes changed".into());}
 let fallback=if matches!(fallback,"en"|"fr"|"de"|"ja"){fallback}else{"en"};
 // The native language identifier's admitted input is at most 65,536
 // original bytes. Sample disjoint original windows within actual work,
 // with exact offsets and individual independent classification evidence.
 let extent=(work/16).min(65536).min(text.len()as u64)as usize;let mut spent=0u64;let mut rows=Vec::new();let mut qualified=BTreeSet::<String>::new();let mut deferred=false;let mut qualifying=0usize;
 if extent>=32{
  let windows=if text.len()<=extent{1}else{3};let width=(extent/windows).max(1);let mut spans=BTreeSet::new();
  for i in 0..windows{let start=if windows==1{0}else{(text.len().saturating_sub(width))*i/(windows-1)};let a=cut(text,start);let z=cut(text,start.saturating_add(width));if a<z{spans.insert((a,z));}}
  for (a,z) in spans{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original research language routing".into());}let part=&text[a..z];spent=spent.saturating_add(((z-a)as u64).saturating_mul(8));match control_language_structure::language_id_runtime::identify(part,memory){
   Ok(evidence)=>{if evidence["sourceEvidenceQualified"]==true&&evidence["relativeSourceEvidenceQualified"]==true{if let Some(language)=evidence["language"].as_str().filter(|n|matches!(*n,"en"|"fr"|"de"|"ja")){qualified.insert(language.to_owned());qualifying+=1;}}rows.push(json!({"exactOriginalByteSpan":[a,z],"originalSpanSha256":asterion_store::persistence::hash(part.as_bytes()),"actualCalibratedNativeLanguageEvidence":evidence}));},
   Err(e) if e.starts_with("E_RESOURCE")=>{deferred=true;break;},Err(_)=>{deferred=true;break;}
  }}
 }else{deferred=true;}
 let resolved=qualified.len()==1&&!deferred&&qualifying==rows.len()&&!rows.is_empty();let language=if resolved{qualified.iter().next().unwrap().as_str()}else{fallback};
 Ok((json!({"schema":"asterion.control.original-document-language-route/1","actualSourceRoot":source["sourceRoot"],"actualOriginalSourceSha256":pin,"actualSelectedSourceInterpreterLanguage":language,"actualQuestionLanguageFallback":fallback,"actualOriginalSampleLanguageEvidence":rows,"actualDistinctQualifiedOriginalLanguageAlternatives":qualified,"actualQualifiedOriginalSampleCount":qualifying,"actualNativeSourceRouteQualified":resolved,"actualLanguageAlternativesConflict":qualified.len()>1,"actualResourceDeferredLanguageRouting":deferred,"originalDocumentSingleLanguageEstablished":false,"translationOrSemanticEquivalenceEstablished":false}),spent))
}

/// Reopen an actual original routing receipt, preserving its exact source
/// spans and native classifier evidence. This does not re-read unrelated
/// original document claims or count a language prediction as translation.
pub(super) fn validate(source:&Value,route:&Value)->Result<(),String>{
 if route["schema"]!="asterion.control.original-document-language-route/1"||route["actualSourceRoot"]!=source["sourceRoot"]||route["actualOriginalSourceSha256"]!=source["sourceSha256"]{return Err("E_INTEGRITY: original document language routing scope changed".into());}
 let text=source["sourceText"].as_str().ok_or("E_SCOPE: original language routing source text")?;let samples=route["actualOriginalSampleLanguageEvidence"].as_array().ok_or("E_TYPE: original language routing sample evidence")?;let mut qualified=BTreeSet::<String>::new();let mut count=0usize;let mut last=0;
 let physical=control_language_structure::language_id_runtime::minimum_memory()?;for sample in samples{let span=sample["exactOriginalByteSpan"].as_array().filter(|v|v.len()==2).ok_or("E_TYPE: original language sample span")?;let a=span[0].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("E_TYPE: original language sample start")?;let z=span[1].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("E_TYPE: original language sample end")?;let part=text.get(a..z).filter(|s|!s.is_empty()).ok_or("E_INTEGRITY: original language sample bounds")?;if a<last||sample["originalSpanSha256"]!=asterion_store::persistence::hash(part.as_bytes()){return Err("E_INTEGRITY: original language sample changed".into());}last=z;
  let original=control_language_structure::language_id_runtime::identify(part,physical)?;if sample["actualCalibratedNativeLanguageEvidence"]!=original{return Err("E_INTEGRITY: original native source language evidence changed".into());}if original["sourceEvidenceQualified"]==true&&original["relativeSourceEvidenceQualified"]==true{if let Some(language)=original["language"].as_str().filter(|n|matches!(*n,"en"|"fr"|"de"|"ja")){qualified.insert(language.to_owned());count+=1;}}
 }
 let resolved=qualified.len()==1&&route["actualResourceDeferredLanguageRouting"]==false&&count==samples.len()&&!samples.is_empty();let fallback=route["actualQuestionLanguageFallback"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")).ok_or("E_TYPE: original source language fallback")?;let selected=if resolved{qualified.iter().next().unwrap().as_str()}else{fallback};
 if route["actualDistinctQualifiedOriginalLanguageAlternatives"]!=json!(qualified)||route["actualQualifiedOriginalSampleCount"]!=json!(count)||route["actualNativeSourceRouteQualified"]!=json!(resolved)||route["actualSelectedSourceInterpreterLanguage"]!=selected||route["translationOrSemanticEquivalenceEstablished"]!=false{return Err("E_INTEGRITY: original native document route qualification changed".into());}Ok(())
}
