//! Read actual source-attested grammatical forms from immutable native
//! language models. This is lexical projection of already acquired weights,
//! not a new training operation or a language-specific list of connectives.
use super::*;
use std::sync::{Arc,Mutex,OnceLock};
static CACHE:OnceLock<Mutex<BTreeMap<String,Arc<Vec<Value>>>>>=OnceLock::new();
/// The exact source word feature must independently favour a connective
/// class; actual combined-sentence role replay remains separately required.
pub fn forms(model:&StructureModel,c:&AtomicBool)->Result<Arc<Vec<Value>>>{
 let cache=CACHE.get_or_init(||Mutex::new(BTreeMap::new()));if let Ok(rows)=cache.lock(){if let Some(row)=rows.get(&model.revision){return Ok(row.clone());}}
 let Some(space)=model.semantic.as_ref()else{return Ok(Arc::new(vec![]));};let mut forms=Vec::new();
 for (form,observed) in &space.forms{cancelled(c)?;if form.is_empty()||form.chars().count()>32||!form.chars().any(char::is_alphabetic){continue;}
  let count=observed.iter().map(|(_,n)|u64::from(*n)).sum::<u64>();if count<2{continue;}
  let word=feature(&["p0","word",form]);let scores=model.tagger.scores(&[word]);let mut grouped=BTreeMap::<String,i64>::new();for(i,score)in scores.into_iter().enumerate(){let pos=model.tags[i].split('|').next().unwrap_or("");let n=grouped.entry(pos.into()).or_insert(i64::MIN);*n=(*n).max(score);}
  let mut rank=grouped.into_iter().collect::<Vec<_>>();rank.sort_by(|a,b|b.1.cmp(&a.1).then(a.0.cmp(&b.0)));let Some((pos,score))=rank.first()else{continue;};if !matches!(pos.as_str(),"CCONJ"|"SCONJ"|"ADV"|"ADP"|"PART")||*score<=0||rank.get(1).is_some_and(|r|r.1>=*score){continue;}
  forms.push(json!({"surface":form,"partOfSpeech":pos,"actualOriginalFormObservations":count,"actualSourceLemmaCounts":observed,"actualLexicalTagScore":score,"actualLexicalTagMargin":score.saturating_sub(rank.get(1).map_or(0,|r|r.1)),"sourceModelRevision":model.revision,"sourceSemanticInventoryRevision":space.revision,"semanticOperatorNotEstablished":true}));
 }
 forms.sort_by(|a,b|b["actualOriginalFormObservations"].as_u64().cmp(&a["actualOriginalFormObservations"].as_u64()).then(a["surface"].as_str().cmp(&b["surface"].as_str())));
 let result=Arc::new(forms);if let Ok(mut rows)=cache.lock(){if rows.len()>=8{rows.clear();}rows.insert(model.revision.clone(),result.clone());}Ok(result)
}
