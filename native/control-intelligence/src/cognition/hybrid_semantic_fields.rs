//! Meaning-to-field selection over actual common typed paths. No field name
//! is invented. Activate semantic evidence only for a unique candidate after
//! direct identity matching failed, using the same local document objective
//! interpreter that selects other live Control capabilities.
use serde_json::{json,Value};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use super::{parts,pin,stop};
fn words(key:&str)->String{let mut out=String::new();let mut lower=false;for c in key.chars(){if c.is_alphanumeric(){if c.is_uppercase()&&lower{out.push(' ');}for lc in c.to_lowercase(){out.push(lc);}lower=c.is_lowercase()||c.is_numeric();}else{if !out.ends_with(' '){out.push(' ');}lower=false;}}out}
fn lexical_phrase_candidate(meaning:&str,common:&BTreeMap<String,Value>,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let reserve=memory/3;let minimum=control_language_structure::lexical_knowledge::minimum_verification_memory()?;if reserve<minimum{return Ok(None);}
 let original=words(meaning).split_whitespace().map(str::to_owned).collect::<Vec<_>>();if original.len()<2{return Ok(None);}
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(reserve);let mut hypotheses=Vec::new();
 for(path,_)in common{stop(cancel)?;let segments=parts(path)?;let Some(name)=segments.last()else{continue;};let candidate=words(name).split_whitespace().map(str::to_owned).collect::<Vec<_>>();
  if candidate.len()!=original.len(){continue;}let differences=original.iter().zip(&candidate).enumerate().filter(|(_,pair)|pair.0!=pair.1).collect::<Vec<_>>();
  if differences.len()!=1{continue;}let(index,(a,b))=differences[0];let left=bank.lookup(a,Some("NOUN"),meaning,cancel)?;let right=bank.lookup(b,Some("NOUN"),meaning,cancel)?;
  let mut matches=Vec::new();
  for l in left["senses"].as_array().into_iter().flatten(){let Some(ls)=l["lexicalSense"]["synset"].as_str()else{continue;};let lp=l["originalSynset"]["hypernym"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();
   for r in right["senses"].as_array().into_iter().flatten(){let Some(rs)=r["lexicalSense"]["synset"].as_str()else{continue;};let rp=r["originalSynset"]["hypernym"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();let(shared,rank,basis)=if ls==rs{(vec![ls],3u64,"same-original-noun-synset")}else if lp.contains(&rs)||rp.contains(&ls){(vec![],2,"original-direct-noun-ancestry")}else{let ancestors=lp.iter().copied().filter(|p|rp.contains(p)).collect::<Vec<_>>();if ancestors.is_empty(){continue;}(ancestors,1,"original-shared-immediate-noun-ancestor")};
    matches.push(json!({"rank":rank,"basis":basis,"leftSense":l["lexicalSense"],"rightSense":r["lexicalSense"],"leftOriginalSynsetSha256":l["originalSynsetFileSha256"],"rightOriginalSynsetSha256":r["originalSynsetFileSha256"],"leftDefinition":l["originalSynset"]["definition"],"rightDefinition":r["originalSynset"]["definition"],"actualSharedAncestor":shared,"originalLexicalSource":left["sourceRoot"],"lexicalEquivalenceEstablished":false}));
   }
  }
  let best=matches.iter().filter_map(|m|m["rank"].as_u64()).max().unwrap_or(0);if best==0{continue;}let witnesses=matches.into_iter().filter(|m|m["rank"]==best).collect::<Vec<_>>();
  // Weak immediate-ancestor evidence can retrieve a unique candidate
  // but cannot assert lexical equivalence. Retain all exact source senses.
  hypotheses.push((best,path.clone(),json!({"actualOriginalPhrase":original,"actualObservedFieldPhrase":candidate,"changedTermIndex":index,"unchangedTermCount":original.len()-1,"lexicalSourceWitnesses":witnesses,"basis":"exact shared phrase terms with original lexical graph proximity","candidateRetrievalOnly":true,"lexicalEquivalenceEstablished":false})));
 }
 hypotheses.sort_by(|a,b|b.0.cmp(&a.0));let Some((rank,path,evidence))=hypotheses.first()else{return Ok(None);};if hypotheses.get(1).is_some_and(|p|p.0==*rank){return Ok(None);}
 Ok(Some(json!({"path":path,"originalMeaning":meaning,"typedCandidateCount":common.len(),"nativeSemanticEvidence":evidence,"independentSemanticEquivalenceEstablished":false,"inputValueFromActualObservationOnly":true})))
}
pub(super) fn select(meaning:&str,common:&BTreeMap<String,Value>,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if common.is_empty()||meaning.trim().is_empty(){return Ok(None);}
 let mut candidates=Vec::new();let mut paths=BTreeMap::new();for(path,shape)in common{stop(cancel)?;let segments=parts(path)?;let Some(name)=segments.last()else{continue;};let id=pin("control.hybrid.semantic-field-path",&json!({"path":path,"shape":shape}))?;let title=words(name);let description=segments.iter().map(|k|words(k)).collect::<Vec<_>>().join(" ");
  paths.insert(id.clone(),path);candidates.push(json!({"id":id,"title":title,"description":format!("Actual observed record field {description}. Its typed value is {}.",shape["kind"].as_str().or_else(||shape["type"].as_str()).unwrap_or("an observed value")),"sourceKind":"actual-common-typed-field","inputFields":["objective"],"argumentContracts":[{"name":"objective","role":"original-user-meaning"}],"pure":true,"publicationAuthorized":false}));}
 if candidates.is_empty(){return Ok(None);}
 let model=control_language_structure::embedded::model(memory)?;let semantic=control_language_structure::embedded_semantic::model(model,memory)?;let boundary=control_language_structure::embedded_boundary::model(memory)?;
 let evidence=control_language_structure::objective::formulate_document(model,Some(semantic),Some(boundary),meaning,&candidates,memory,cancel)?;
 let mut scores=evidence["hypotheses"].as_array().cloned().unwrap_or_default();scores.retain(|v|v["primaryClauseCoverage"].as_u64().unwrap_or(0)>0&&v["score"].as_f64().unwrap_or(0.)>0.);scores.sort_by(|a,b|b["score"].as_f64().unwrap_or(0.).total_cmp(&a["score"].as_f64().unwrap_or(0.)));
 let Some(best)=scores.first()else{return lexical_phrase_candidate(meaning,common,memory,cancel);};let score=best["score"].as_f64().unwrap_or(0.);if scores.get(1).is_some_and(|b|(score-b["score"].as_f64().unwrap_or(0.)).abs()<0.1){return lexical_phrase_candidate(meaning,common,memory,cancel);}
 let Some(path)=best["capability"].as_str().and_then(|id|paths.get(id))else{return lexical_phrase_candidate(meaning,common,memory,cancel);};Ok(Some(json!({"path":path,"originalMeaning":meaning,"typedCandidateCount":candidates.len(),"nativeSemanticEvidence":best,"independentSemanticEquivalenceEstablished":false,"inputValueFromActualObservationOnly":true})))
}
