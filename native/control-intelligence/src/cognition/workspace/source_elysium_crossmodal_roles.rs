//! Shared original-source concept alternatives between an actual accepted
//! acoustic recognition candidate and separately sampled visual OCR spans.
//! Lexical identity is candidate meaning correspondence, not word alignment,
//! recognized physical object/control identity, or an observed event.
use super::*;
type Senses=BTreeMap<String,Value>;
#[derive(Clone)]
struct SpokenRole{token:Value,pos:String,senses:Senses}
pub(super) struct Matching{
 bank:control_language_structure::lexical_knowledge::Bank,
 foreign:control_language_structure::interlingual_bank::Bank,
 roles:Vec<SpokenRole>,cache:BTreeMap<(String,String,String),Senses>,
 language:String,recognition_sha:String,work:u64,memory:u64,used:u64,pub deferred:usize,
}
fn sha(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn exact(v:&str)->String{asterion_store::persistence::hash(v.as_bytes())}
fn candidate_spans(text:&str)->Vec<(usize,usize)>{
 let mut spans=Vec::new();let mut start=None;for(i,ch)in text.char_indices(){if ch.is_alphanumeric()||matches!(ch,'\''|'’'|'-'){if start.is_none(){start=Some(i);}}else if let Some(a)=start.take(){if text[a..i].chars().any(char::is_alphanumeric){spans.push((a,i));}}}if let Some(a)=start{if text[a..].chars().any(char::is_alphanumeric){spans.push((a,text.len()));}}spans
}
fn stopped(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native cross-modal original role correspondence".into())}else{Ok(())}}
fn token_rows(s:&Interaction,text:&str,lang:&str,recognition:&Value,memory:u64,c:&AtomicBool)->Result<Vec<Value>,String>{
 let selection=&s.discourse["actualNativeCurrentRequestLanguageSelection"];let current_locale=if selection["actualOriginalRequestSource"]==s.source&&selection["actualOriginalRequestSha256"]==exact(text){selection["actualCandidateSourceLanguage"].as_str()}else{Some(s.language.as_str())};
 if recognition["actualNativeUtteranceSource"]==s.source&&s.text==text&&current_locale==Some(lang){
  if let Some(contract)=super::super::source_requested_operation::cached_current_contract(s){
   if let Some(tokens)=contract["sourceTokens"].as_array(){return Ok(tokens.clone());}
  }
 }
 // Prior actual audio may have a different native language than the
 // current query. Never parse an old recognition candidate in the current
 // question language. Reopen its exact recorded source language only.
 let model=match lang{"en"=>control_language_structure::embedded::model(memory/2).ok(),_=>control_language_structure::multilingual_pack::get(lang,memory/2).ok().flatten().map(|p|&p.model)};
 let Some(model)=model else{return Ok(vec![]);};stopped(c)?;
 match control_language_structure::discourse::original_request_contract(model,text,memory/2,c){
  Ok(v)=>Ok(v["sourceTokens"].as_array().cloned().unwrap_or_default()),Err(e)if e.starts_with("E_RESOURCE")=>Ok(vec![]),Err(e)=>Err(e)
 }
}
impl Matching{
 pub(super) fn acquire(s:&Interaction,recognition:&Value,work:u64,memory:u64,c:&AtomicBool)->Result<Option<Self>,String>{
  if work==0||recognition["actualAcceptedNativeRecognitionDispatch"]!=true||recognition["speechRecognitionTruthOrGeneralCompetenceEstablished"]!=false{return Ok(None);}
  let Some(text)=recognition["actualRecognitionCandidateText"].as_str().filter(|v|!v.is_empty())else{return Ok(None);};let pin=exact(text);if recognition["actualRecognitionCandidateTextSha256"]!=pin{return Ok(None);}
  let Some(locale)=recognition["actualRecognitionLanguage"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja"))else{return Ok(None);};
  let tokens=token_rows(s,text,locale,recognition,memory,c)?;
  let mut m=Matching{bank:control_language_structure::lexical_knowledge::Bank::new(memory/8),foreign:control_language_structure::interlingual_bank::Bank::new(memory/8),roles:vec![],cache:BTreeMap::new(),language:locale.into(),recognition_sha:pin,work,memory:memory/16,used:0,deferred:0};
  for token in tokens{stopped(c)?;let Some(pos)=token["partOfSpeech"].as_str().filter(|p|matches!(*p,"NOUN"|"PROPN"|"ADJ"|"VERB")).and_then(super::native_pos)else{continue;};
   let(Some(a),Some(b),Some(raw))=(token["originalSpan"][0].as_u64().and_then(|v|usize::try_from(v).ok()),token["originalSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok()),token["originalText"].as_str())else{continue;};
   if a>=b||text.get(a..b)!=Some(raw)||token["dependentRole"].as_str().is_none_or(str::is_empty){continue;}
   let senses=m.lookup(locale,raw,pos,c)?;if senses.is_empty(){continue;}
   let cost=super::super::super::engineering::resident_bytes(&json!([token,senses]))?.saturating_mul(2);if m.used.saturating_add(cost)>m.memory{m.deferred+=1;continue;}m.used+=cost;m.roles.push(SpokenRole{token,pos:pos.into(),senses});
  }
  Ok(Some(m))
 }
 fn lookup(&mut self,locale:&str,raw:&str,pos:&str,c:&AtomicBool)->Result<Senses,String>{
  stopped(c)?;let key=(locale.into(),raw.into(),pos.into());if let Some(v)=self.cache.get(&key){return Ok(v.clone());}
  if self.work==0{self.deferred+=1;return Ok(BTreeMap::new());}self.work-=1;
  let full=match super::lexical_senses(&mut self.bank,&mut self.foreign,locale,raw,pos,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SOURCE: unsupported original foreign lexical language")=>{self.deferred+=1;return Ok(BTreeMap::new());},Err(e)=>return Err(e)};
  let mut result=BTreeMap::new();for(id,row)in full{
   let original=if locale=="en"{&row}else{&row["englishOriginalConcept"]};
   let Some(ili)=original["originalSynset"]["ili"].as_str().filter(|v|!v.is_empty())else{continue;};
   if locale!="en"&&(row["exactSharedOriginalIli"]!=true||row["ili"]!=ili||row["englishSourceSynset"]!=id){continue;}
   result.insert(id.clone(),json!({"actualOriginalEnglishSourceSynset":id,"actualExactSharedOriginalIli":ili,"actualOriginalCandidateLanguage":locale,"actualOriginalLexicalRecordDigest":sha(&row),"actualOriginalLexicalSourceRoot":original["sourceRoot"],"actualOriginalSynsetSourceFileSha256":original["originalSynsetFileSha256"],"actualExactOriginalLexicalSurface":raw,"actualOriginalCandidatePartOfSpeech":pos}));
  }
  let cost=super::super::super::engineering::resident_bytes(&json!(result))?.saturating_mul(2);if self.used.saturating_add(cost)<=self.memory{self.used+=cost;self.cache.insert(key,result.clone());}else{self.deferred+=1;}
  Ok(result)
 }
 pub(super) fn remaining_work(&self)->u64{self.work}
 pub(super) fn compare(&mut self,ocr:&str,c:&AtomicBool)->Result<Value,String>{
  if self.roles.is_empty(){return Ok(Value::Null);}
  let mut alternatives=Vec::new();let mut inventory=Vec::new();let mut seen=BTreeSet::new();let mut deferred=0usize;let mut evaluated=0usize;let mut bytes=0u64;let initial_deferred=self.deferred;let positions=self.roles.iter().map(|r|r.pos.clone()).collect::<BTreeSet<_>>();
  // No OCR language has yet been independently established. Search every
  // supported source lexical language for the exact measured candidate
  // token, preserving all matches and other candidate senses separately.
  for(a,b)in candidate_spans(ocr){stopped(c)?;if self.work==0{deferred+=1;break;}let raw=&ocr[a..b];let mut candidates=BTreeMap::<(String,String),Senses>::new();
   for locale in ["en","fr","de","ja"]{for pos in &positions{if self.work==0{deferred+=1;break;}let senses=self.lookup(locale,raw,pos,c)?;evaluated+=1;if !senses.is_empty(){candidates.insert((locale.into(),pos.clone()),senses);}}}
   let all=candidates.iter().map(|((locale,pos),senses)|json!({"actualCandidateOcrLanguage":locale,"actualCandidateOcrPartOfSpeech":pos,"actualOriginalCandidateLexicalSenseIds":senses.keys().collect::<Vec<_>>()})).collect::<Vec<_>>();
   let alternatives_id=sha(&json!([exact(ocr),a,b,all]));let inventory_row=json!({"actualOriginalOcrTokenAlternativeIdentity":alternatives_id,"actualOriginalSampledOcrTokenUtf8Span":[a,b],"actualOriginalSampledOcrToken":raw,"actualOriginalOcrLanguageAndSenseAlternatives":all,"actualOcrLanguageInterpretationNotEstablished":true});
   if all.is_empty(){continue;}
   let cost=super::super::super::engineering::resident_bytes(&inventory_row)?.saturating_mul(2);if bytes.saturating_add(cost)>self.memory/2{deferred+=1;continue;}bytes+=cost;inventory.push(inventory_row);
   for spoken in &self.roles{for((locale,pos),visual)in &candidates{stopped(c)?;if *pos!=spoken.pos{continue;}if self.work==0{deferred+=1;break;}self.work-=1;
    let shared=spoken.senses.iter().filter_map(|(id,origin)|{let observed=visual.get(id)?;if observed["actualExactSharedOriginalIli"]!=origin["actualExactSharedOriginalIli"]{return None;}Some(json!({"actualExactSharedOriginalLexicalConceptId":id,"actualExactSharedOriginalIli":origin["actualExactSharedOriginalIli"],"actualOriginalSpokenRoleLexicalWitness":origin,"actualOriginalSampledOcrRoleLexicalWitness":observed}))}).collect::<Vec<_>>();if shared.is_empty(){continue;}
    let identity=sha(&json!([spoken.token["originalSpan"],a,b,locale,pos,shared]));if !seen.insert(identity){continue;}
    let row=json!({"actualOriginalSpokenCandidateRoleToken":spoken.token,"actualOriginalSpokenCandidateLanguage":self.language,"actualOriginalSpokenRecognitionCandidateSha256":self.recognition_sha,"actualOriginalOcrCandidateSha256":exact(ocr),"actualOriginalSampledOcrTokenUtf8Span":[a,b],"actualOriginalSampledOcrToken":raw,"actualOriginalOcrTokenAlternativeIdentity":alternatives_id,"actualCandidateOcrLanguage":locale,"actualCandidateOcrPartOfSpeech":pos,"actualSharedOriginalConceptAlternatives":shared,"actualOriginalSpokenCompetingLexicalSenseIds":spoken.senses.keys().collect::<Vec<_>>(),"actualOriginalSampledOcrCompetingSenseIds":visual.keys().collect::<Vec<_>>(),"actualCrossModalCandidateSenseCorrespondenceNotRoleIdentity":true,"actualOriginalOcrLanguageAndRoleUnverified":true,"physicalReferentWordOrWorldEventIdentityEstablished":false});
    let cost=super::super::super::engineering::resident_bytes(&row)?.saturating_mul(2);if bytes.saturating_add(cost)>self.memory/2{deferred+=1;continue;}bytes+=cost;alternatives.push(row);
   }}
  }
  let local_deferred=self.deferred.saturating_sub(initial_deferred);self.deferred+=deferred;
  Ok(json!({"schema":"asterion.control.native-original-cross-modal-role-concept-correspondence/1","actualOriginalSpokenCandidateSha256":self.recognition_sha,"actualOriginalSampledOcrCandidateSha256":exact(ocr),"actualCandidateRoleConceptCorrespondences":alternatives,"actualOriginalOcrTokenCompetingLanguageAndSenseInventory":inventory,"actualExaminedOriginalOcrLexicalRoleCandidates":evaluated,"actualOriginalOcrLexicalAlternativeSearchCompleteForExaminedTokenSpans":deferred==0&&local_deferred==0,"actualDeferredOriginalRoleCorrespondenceWork":deferred.saturating_add(local_deferred),"actualOrdinaryAcquiredSpokenStructuralRolesNotGroundTruth":true,"actualNoCrossModalPhysicalReferentEstablished":true,"newCaptureOrExecutionAuthorized":false}))
 }
}

/// Native scene consumer revalidates the original acoustic and visual text
/// candidate bytes, exact token spans, acquired shared sense identity and
/// competing sense membership before admitting a conditional source link.
/// This is not evidence that either text candidate is physically correct.
pub(super) fn exact_receipt(r:&Value,recognition:&Value,ocr:&str)->bool{
 let Some(spoken)=recognition["actualRecognitionCandidateText"].as_str()else{return false;};let pin=exact(spoken);let ocr_pin=exact(ocr);
 if r["schema"]!="asterion.control.native-original-cross-modal-role-concept-correspondence/1"||recognition["actualRecognitionCandidateTextSha256"]!=pin||recognition["actualAcceptedNativeRecognitionDispatch"]!=true||recognition["speechRecognitionTruthOrGeneralCompetenceEstablished"]!=false||r["actualOriginalSpokenCandidateSha256"]!=pin||r["actualOriginalSampledOcrCandidateSha256"]!=ocr_pin||r["actualNoCrossModalPhysicalReferentEstablished"]!=true||r["newCaptureOrExecutionAuthorized"]!=false{return false;}
 let slice=|raw:&str,v:&Value|->Option<String>{let a=usize::try_from(v[0].as_u64()?).ok()?;let b=usize::try_from(v[1].as_u64()?).ok()?;(a<b).then(||raw.get(a..b).map(str::to_owned)).flatten()};
 let digest_shape=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));
 r["actualCandidateRoleConceptCorrespondences"].as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|row|{
  let t=&row["actualOriginalSpokenCandidateRoleToken"];
  if row["actualOriginalSpokenRecognitionCandidateSha256"]!=pin||row["actualOriginalOcrCandidateSha256"]!=ocr_pin||row["actualOriginalSpokenCandidateLanguage"]!=recognition["actualRecognitionLanguage"]||row["physicalReferentWordOrWorldEventIdentityEstablished"]!=false||!slice(spoken,&t["originalSpan"]).is_some_and(|v|t["originalText"]==v)||!slice(ocr,&row["actualOriginalSampledOcrTokenUtf8Span"]).is_some_and(|v|row["actualOriginalSampledOcrToken"]==v){return false;}
  let Some(pos)=t["partOfSpeech"].as_str().and_then(super::native_pos)else{return false;};if row["actualCandidateOcrPartOfSpeech"]!=pos||t["dependentRole"].as_str().is_none_or(str::is_empty){return false;}
  let Some(competing)=r["actualOriginalOcrTokenCompetingLanguageAndSenseInventory"].as_array().into_iter().flatten().find(|v|v["actualOriginalOcrTokenAlternativeIdentity"]==row["actualOriginalOcrTokenAlternativeIdentity"]&&v["actualOriginalSampledOcrTokenUtf8Span"]==row["actualOriginalSampledOcrTokenUtf8Span"]&&v["actualOriginalSampledOcrToken"]==row["actualOriginalSampledOcrToken"])else{return false;};
  let span=&competing["actualOriginalSampledOcrTokenUtf8Span"];if competing["actualOriginalOcrTokenAlternativeIdentity"]!=sha(&json!([ocr_pin,span[0],span[1],competing["actualOriginalOcrLanguageAndSenseAlternatives"]]))||competing["actualOcrLanguageInterpretationNotEstablished"]!=true||!competing["actualOriginalOcrLanguageAndSenseAlternatives"].as_array().is_some_and(|v|v.iter().any(|a|a["actualCandidateOcrLanguage"]==row["actualCandidateOcrLanguage"]&&a["actualCandidateOcrPartOfSpeech"]==pos&&a["actualOriginalCandidateLexicalSenseIds"]==row["actualOriginalSampledOcrCompetingSenseIds"])){return false;}
  row["actualSharedOriginalConceptAlternatives"].as_array().is_some_and(|matches|!matches.is_empty()&&matches.iter().all(|m|{
   let id=&m["actualExactSharedOriginalLexicalConceptId"];let ili=&m["actualExactSharedOriginalIli"];let a=&m["actualOriginalSpokenRoleLexicalWitness"];let b=&m["actualOriginalSampledOcrRoleLexicalWitness"];
   id.as_str().is_some_and(|v|!v.is_empty())&&ili.as_str().is_some_and(|v|!v.is_empty())&&[a,b].iter().all(|w|w["actualOriginalEnglishSourceSynset"]==*id&&w["actualExactSharedOriginalIli"]==*ili&&w["actualOriginalCandidatePartOfSpeech"]==pos&&digest_shape(&w["actualOriginalLexicalRecordDigest"])&&digest_shape(&w["actualOriginalSynsetSourceFileSha256"]))&&a["actualOriginalCandidateLanguage"]==row["actualOriginalSpokenCandidateLanguage"]&&b["actualOriginalCandidateLanguage"]==row["actualCandidateOcrLanguage"]&&a["actualExactOriginalLexicalSurface"]==t["originalText"]&&b["actualExactOriginalLexicalSurface"]==row["actualOriginalSampledOcrToken"]&&row["actualOriginalSpokenCompetingLexicalSenseIds"].as_array().is_some_and(|v|v.contains(id))&&row["actualOriginalSampledOcrCompetingSenseIds"].as_array().is_some_and(|v|v.contains(id))
  }))
 }))
}
