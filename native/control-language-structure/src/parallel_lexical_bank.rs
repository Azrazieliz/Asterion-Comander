//! Source-trained, independently replayed parallel-role lexical hypotheses.
//! Lookup exposes original document evidence and candidate status; it never
//! treats weak aligned lexical evidence as a proved all-senses translation.
use super::Result;use serde_json::{json,Value};use sha2::{Digest,Sha256};use std::{collections::BTreeSet,sync::OnceLock};
const MANIFEST:&str=include_str!("../assets/parallel-role-manifest.json");
const RAW:&[&str]=&[include_str!("../assets/parallel-en-fr-role-acquisition.json"),include_str!("../assets/parallel-en-de-role-acquisition.json"),include_str!("../assets/parallel-en-ja-role-acquisition.json")];
static BANK:OnceLock<Result<Vec<Value>>>=OnceLock::new();
fn hash(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn bank()->Result<&'static Vec<Value>>{BANK.get_or_init(||{
 let manifest:Value=serde_json::from_str(MANIFEST).map_err(|e|e.to_string())?;let mut result=vec![];let names=manifest["reports"].as_array().filter(|v|v.len()==RAW.len()).ok_or("E_INTEGRITY: embedded parallel report roster")?;
 for (i,raw) in RAW.iter().enumerate(){let row=&names[i];if row["sha256"]!=hash(raw.as_bytes())||row["bytes"]!=raw.len(){return Err("E_INTEGRITY: embedded parallel report digest".into());}let report:Value=serde_json::from_str(raw).map_err(|e|e.to_string())?;
  if report["sourceOriginalSha256"]!=row["sourceOriginalSha256"]||report["targetOriginalSha256"]!=row["targetOriginalSha256"]||report["sourceLanguage"]!=row["sourceLanguage"]||report["targetLanguage"]!=row["targetLanguage"]||report["manualLexicalPairsSupplied"]!=false||report["originalDocumentDisjoint"]!=true||report["heldoutParametersUpdated"]!=false||report["externalModel"]!=false{return Err("E_INTEGRITY: embedded parallel acquisition provenance".into());}
  result.push(report);
 }Ok(result)
}).as_ref().map_err(Clone::clone)}
fn direct(source:&str,target:&str,lemma:&str,pos:Option<&str>)->Result<Vec<Value>>{
 let mut rows=vec![];for report in bank()?{let a=report["sourceLanguage"].as_str().unwrap_or("");let b=report["targetLanguage"].as_str().unwrap_or("");let forward=source==a&&target==b;let reverse=source==b&&target==a;if !forward&&!reverse{continue;}
  for row in report["correspondences"].as_array().into_iter().flatten(){if row["status"]!="source-disjoint-structural-correspondence-hypothesis"||row["heldoutSupport"].as_u64().unwrap_or(0)==0{continue;}
   let fields=if forward{("sourceLemma","targetLemma","sourcePartOfSpeech","targetPartOfSpeech")}else{("targetLemma","sourceLemma","targetPartOfSpeech","sourcePartOfSpeech")};if row[fields.0]!=lemma||pos.is_some_and(|p|row[fields.2]!=p){continue;}
   rows.push(json!({"sourceLanguage":source,"targetLanguage":target,"sourceLemma":lemma,"targetLemma":row[fields.1],"sourcePartOfSpeech":row[fields.2],"targetPartOfSpeech":row[fields.3],"reverseSourceAlignment":reverse,"fitSupport":row["fitSupport"],"heldoutSupport":row["heldoutSupport"],"heldoutAlternativeSupport":row["heldoutAlternativeSupport"],"fitConditionalConfidence":if forward{row["fitConditionalConfidence"].clone()}else{row["inverseConditionalConfidence"].clone()},"heldoutStructuralAlignmentAgreement":row["heldoutConditionalAgreement"],"originalCorrespondence":row,"sourceOriginalSha256":report["sourceOriginalSha256"],"targetOriginalSha256":report["targetOriginalSha256"],"originalDocumentDisjoint":true,"semanticTruthQualified":false,"worldFactsAsserted":false}));
  }
 }Ok(rows)
}
pub fn lookup(source:&str,target:&str,lemma:&str,pos:Option<&str>)->Result<Value>{
 let lemma=lemma.trim().to_lowercase();if lemma.is_empty()||lemma.chars().count()>128||lemma.chars().any(|c|c.is_whitespace()||c.is_control())||!matches!(target,"en"|"fr"|"de"|"ja"){return Err("E_LANGUAGE: bounded single native lexical concept and acquired target required".into());}
 let languages=if source=="auto"{vec!["en","fr","de","ja"]}else if matches!(source,"en"|"fr"|"de"|"ja"){vec![source]}else{return Err("E_LANGUAGE: unknown acquired source language".into());};let mut results=vec![];
 for language in languages.into_iter().filter(|l|*l!=target){let matches=direct(language,target,&lemma,pos)?;for row in matches{results.push(json!({"sourceLanguage":language,"targetLanguage":target,"sourceLemma":lemma,"targetLemma":row["targetLemma"],"sourcePartOfSpeech":row["sourcePartOfSpeech"],"targetPartOfSpeech":row["targetPartOfSpeech"],"sourceAlignmentPath":[row],"semanticTruthQualified":false,"learnedFromOriginalParallelSources":true}));}
  if language!="en"&&target!="en"{for a in direct(language,"en",&lemma,pos)?{let Some(pivot)=a["targetLemma"].as_str()else{continue;};let p=a["targetPartOfSpeech"].as_str();for b in direct("en",target,pivot,p)?{results.push(json!({"sourceLanguage":language,"targetLanguage":target,"sourceLemma":lemma,"targetLemma":b["targetLemma"],"sourcePartOfSpeech":a["sourcePartOfSpeech"],"targetPartOfSpeech":b["targetPartOfSpeech"],"sourceAlignmentPath":[a,b],"sharedOriginalDocumentCorpus":true,"independentCrossPairValidationEstablished":false,"semanticTruthQualified":false,"learnedFromOriginalParallelSources":true}));}}}
 }
 results.sort_by(|a,b|a["sourceAlignmentPath"].as_array().map(Vec::len).cmp(&b["sourceAlignmentPath"].as_array().map(Vec::len)).then(a["targetLemma"].as_str().cmp(&b["targetLemma"].as_str())));let mut seen=BTreeSet::new();results.retain(|r|seen.insert(json!([r["sourceLanguage"],r["sourcePartOfSpeech"],r["targetLemma"],r["targetPartOfSpeech"]]).to_string()));
 Ok(json!({"schema":"asterion.control.source-parallel-lexical-lookup/1","sourceLanguage":source,"targetLanguage":target,"sourceLemma":lemma,"candidates":results,"generalTranslationQualified":false,"semanticTruthQualified":false,"worldFactsAsserted":false,"externalModel":false}))
}
