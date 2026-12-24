//! Ordinary explicit lexical translation can use genuinely acquired source
//! parallel lexical evidence when the independently replayable sentence
//! translator cannot establish a full semantic transfer. Distinguish the
//! source-language candidate from a proved universal translation.
use super::*;
fn language_label(code:&str)->&str{match code{"en"=>"English","fr"=>"French","de"=>"German","ja"=>"Japanese",_=>code}}
pub(super) fn translation_candidate(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if s.meaning["act"]!="translate"||cancel.load(Ordering::Acquire)||!registered_utterance(&s.source){return Ok(false);}
 let Some(word)=s.meaning["sourceText"].as_str().map(str::trim).filter(|v|!v.is_empty()&&v.chars().count()<=96&&v.chars().all(|c|c.is_alphabetic()||c=='-'||c=='\''||c=='’'))else{return Ok(false);};
 let Some(target)=s.meaning["targetLanguage"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja"))else{return Ok(false);};
 if grant["memoryBytes"].as_u64().unwrap_or(64<<20)<8<<20{return Ok(false);}
 let evidence=control_language_structure::parallel_lexical_bank::lookup("auto",target,word,None)?;
 let Some(candidates)=evidence["candidates"].as_array().filter(|v|!v.is_empty())else{return Ok(false);};let mut phrases=vec![];
 for row in candidates.iter().take(5){let (Some(lang),Some(to))=(row["sourceLanguage"].as_str(),row["targetLemma"].as_str())else{continue;};let path=row["sourceAlignmentPath"].as_array().map(Vec::len).unwrap_or(0);
  let fit=row["sourceAlignmentPath"][0]["fitSupport"].as_u64().unwrap_or(0);let held=row["sourceAlignmentPath"][0]["heldoutSupport"].as_u64().unwrap_or(0);
  phrases.push(if path==1{format!("{word} ({}) → {to} ({}), supported by {fit} original fit and {held} independently held-out aligned role occurrences",language_label(lang),language_label(target))}else{format!("{word} ({}) → {to} ({}) through two independently fitted original-language alignments sharing the same parallel source corpus",language_label(lang),language_label(target))});
 }
 if phrases.is_empty(){return Ok(false);}let text=format!("I found these source-acquired lexical correspondences: {}. They are context-dependent lexical candidates, not a fully verified translation of every possible sense.",phrases.join("; "));
 s.answers=json!({"status":"source-aligned-lexical-candidate","semanticTransfer":false,"generalTranslationQualified":false,"targetLanguage":target,"parallelLexicalEvidence":evidence,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":text,"basis":"source-native-parallel-role-acquisition"}));s.pending=None;s.blocker=Value::Null;s.phase="done".into();experience(s,"language.source-acquired-lexical-translation",1,Some(true),Value::Null);Ok(true)
}
