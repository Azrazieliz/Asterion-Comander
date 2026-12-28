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
 let extent=(work/8).min(65536).min(text.len()as u64)as usize;let mut spent=0u64;let mut rows=Vec::new();let mut qualified=BTreeSet::<String>::new();let mut deferred=false;
 if extent>=32{
  let windows=if text.len()<=extent{1}else{3};let width=(extent/windows).max(1);let mut spans=BTreeSet::new();
  for i in 0..windows{let start=if windows==1{0}else{(text.len().saturating_sub(width))*i/(windows-1)};let a=cut(text,start);let z=cut(text,start.saturating_add(width));if a<z{spans.insert((a,z));}}
  for (a,z) in spans{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original research language routing".into());}let part=&text[a..z];spent=spent.saturating_add((z-a)as u64);match control_language_structure::language_id_runtime::identify(part,memory/4){
   Ok(evidence)=>{if evidence["sourceEvidenceQualified"]==true&&evidence["relativeSourceEvidenceQualified"]==true{if let Some(language)=evidence["language"].as_str().filter(|n|matches!(*n,"en"|"fr"|"de"|"ja")){qualified.insert(language.to_owned());}}rows.push(json!({"exactOriginalByteSpan":[a,z],"originalSpanSha256":asterion_store::persistence::hash(part.as_bytes()),"actualCalibratedNativeLanguageEvidence":evidence}));},
   Err(e) if e.starts_with("E_RESOURCE")=>{deferred=true;break;},Err(_)=>{deferred=true;break;}
  }}
 }else{deferred=true;}
 let resolved=qualified.len()==1&&!deferred;let language=if resolved{qualified.iter().next().unwrap().as_str()}else{fallback};
 Ok((json!({"schema":"asterion.control.original-document-language-route/1","actualSourceRoot":source["sourceRoot"],"actualOriginalSourceSha256":pin,"actualSelectedSourceInterpreterLanguage":language,"actualQuestionLanguageFallback":fallback,"actualOriginalSampleLanguageEvidence":rows,"actualDistinctQualifiedOriginalLanguageAlternatives":qualified,"actualNativeSourceRouteQualified":resolved,"actualLanguageAlternativesConflict":qualified.len()>1,"actualResourceDeferredLanguageRouting":deferred,"originalDocumentSingleLanguageEstablished":false,"translationOrSemanticEquivalenceEstablished":false}),spent))
}
