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

/// Exact role-path and dependent-frame correspondence from a currently
/// reviewed original parallel source. No report can create a world fact,
/// unconditional lexical identity, or a target relation. Each candidate
/// carries its own actual source-disjoint opposing-outcome counts.
pub fn contextual_lookup(reports:&[Value],source:&str,target:&str,lemma:&str,pos:&str,context:&Value)->Result<Vec<Value>>{
 let Some(path)=context["rolePath"].as_str()else{return Ok(vec![]);};let shape=context["dependentRoleShape"].as_array();let lemma=lemma.to_lowercase();let mut result=vec![];
 for report in reports{
  if report["schema"]!="asterion.control.reviewed-native-contextual-parallel-lexicon/1"||report["hostOriginalParallelCorpusBytesRevalidated"]!=true||report["fitFrozenBeforeHeldout"]!=true||report["originalDocumentDisjoint"]!=true||report["heldoutParametersUpdated"]!=false||report["semanticTruthQualified"]!=false||report["worldFactsAsserted"]!=false||report["externalEffectsAuthorized"]!=false{continue;}
  let first=report["sourceLanguage"].as_str().unwrap_or("");let second=report["targetLanguage"].as_str().unwrap_or("");let forward=first==source&&second==target;let reverse=first==target&&second==source;if !forward&&!reverse{continue;}
  let fit=report["fitDocuments"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();let held=report["heldoutDocuments"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
  if fit.len()<2||held.len()<2||!fit.is_disjoint(&held){return Err("E_INTEGRITY: original multilingual contextual source partitions".into());}
  for row in report["actualQualifiedContextualCorrespondences"].as_array().into_iter().flatten(){
   if row["status"]!="source-disjoint-contextual-structural-correspondence-hypothesis"||row["semanticTruthQualified"]!=false||row["worldFactsAsserted"]!=false{continue;}
   let(a,b,ap,bp,ac,bc)=if forward{("sourceLemma","targetLemma","sourcePartOfSpeech","targetPartOfSpeech","sourceContext","targetContext")}else{("targetLemma","sourceLemma","targetPartOfSpeech","sourcePartOfSpeech","targetContext","sourceContext")};
   if row[a]!=lemma||row[ap]!=pos||row[ac]["rolePath"]!=path{continue;}
   let granularity=row[ac]["contextGranularity"].as_str().unwrap_or("");
   if granularity=="dependency-frame"{if shape.is_none()||row[ac]["dependentRoleShape"].as_array()!=shape{continue;}}else if granularity!="dependency-path"||!row[ac]["dependentRoleShape"].is_null(){continue;}
   let fit_docs=row["fitDistinctDocuments"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();let held_docs=row["heldoutDistinctDocuments"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
   let count=|field:&str|row[field].as_u64().unwrap_or(0);let yes=count("heldoutSupport");let other=count("heldoutAlternativeSupport");let iy=count("inverseHeldoutSupport");let io=count("inverseHeldoutAlternativeSupport");
   if fit_docs.len()<2||held_docs.len()<2||!fit_docs.is_subset(&fit)||!held_docs.is_subset(&held)||!fit_docs.is_disjoint(&held_docs)||count("fitSupport")<3||count("fitSupport")<=count("fitAlternativeSupport")||count("inverseFitSupport")==0||yes<2||yes<=other||iy<2||iy<=io{return Err("E_INTEGRITY: original multilingual contextual correspondence measurement".into());}
   if row[b].as_str().is_none_or(str::is_empty)||row[bp].as_str().is_none_or(str::is_empty){continue;}
   result.push(json!({"sourceLanguage":source,"targetLanguage":target,"sourceLemma":lemma,"targetLemma":row[b],"sourcePartOfSpeech":row[ap],"targetPartOfSpeech":row[bp],"actualMatchedCurrentDependencyContext":row[ac],"actualOriginalTargetDependencyContext":row[bc],"actualOriginalCurrentGrammarContext":context,"actualOriginalSourceContextualCorrespondence":row,"actualReverseSourceDirection":reverse,"actualOriginalReviewedWorkSourceRoot":report["sourceRoot"],"actualOriginalReviewedWorkResultDigest":report["resultDigest"],"actualOriginalCorpusPins":[report["sourceOriginalSha256"],report["targetOriginalSha256"]],"actualIndependentlyObservedStructuralContextCorrespondence":true,"semanticTruthQualified":false,"worldFactsAsserted":false}));
  }
 }
 result.sort_by(|a,b|(b["actualMatchedCurrentDependencyContext"]["contextGranularity"]=="dependency-frame").cmp(&(a["actualMatchedCurrentDependencyContext"]["contextGranularity"]=="dependency-frame")).then(a["targetLemma"].as_str().cmp(&b["targetLemma"].as_str())).then(a["actualOriginalReviewedWorkSourceRoot"].as_str().cmp(&b["actualOriginalReviewedWorkSourceRoot"].as_str())));
 Ok(result)
}
