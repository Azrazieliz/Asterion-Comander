//! Demand-driven reading of the exact admitted source. Use the already
//! source-trained distributional lexeme model to locate relevant original
//! passages, preserving neighboring clauses and explicit coverage limits.
use super::*;
use std::collections::{BTreeMap,BTreeSet};
fn terms(text:&str,semantic:Option<&control_language_structure::semantic::SemanticSpace>)->BTreeSet<String>{
 let stop=["the","and","for","with","that","this","from","have","what","does","about","must","when","which","where","would","could","should","then","into","there","their","they","you","not","can","how","why","was","are","will","its","has","who"];
 let mut out=BTreeSet::new();for term in text.split(|c:char|!c.is_alphanumeric()).filter(|w|w.len()>2){let t=term.to_lowercase();if stop.contains(&t.as_str()){continue;}out.insert(t.clone());if let Some(space)=semantic{out.extend(space.lemmas(&t));}}
 out
}
pub(super) fn choose(source:&str,all:&[(usize,usize)],question:&str,memory:u64,c:&AtomicBool)->Result<Option<(Vec<(usize,usize)>,Value)>,String>{
 if source.len()<1500||all.len()<8||question.len()>2048||!question.trim_end().ends_with(['?','？']){return Ok(None);}
 let qwords=question.to_lowercase();let broad=qwords.split(|c:char|!c.is_alphanumeric()).any(|x|matches!(x,"all"|"entire"|"every"|"overall"|"summarize"|"summary"|"complete"|"comprehensive"|"everything"|"whole"));if broad{return Ok(None);}
 let structure=match control_language_structure::embedded::model(memory/2){Ok(m)=>Some(m),Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)};
 let semantic=structure.and_then(|m|m.semantic.as_ref());let query=terms(question,semantic);if query.len()<2{return Ok(None);}
 let mut rows=Vec::new();let mut frequencies=BTreeMap::<String,usize>::new();for &(a,b)in all{cancelled(c)?;let ts=terms(&source[a..b],semantic);for t in &ts{*frequencies.entry(t.clone()).or_default()+=1;}rows.push(ts);}
 let mut ranked=Vec::<(f64,usize,Vec<String>)>::new();for (i,ts)in rows.iter().enumerate(){cancelled(c)?;let shared=query.intersection(ts).cloned().collect::<Vec<_>>();if shared.is_empty(){continue;}
  let exact=shared.iter().map(|t|((all.len()as f64+1.0)/(frequencies.get(t).copied().unwrap_or(0)as f64+1.)).ln()+1.).sum::<f64>();
  let related=semantic.map(|space|query.iter().filter(|q|!ts.contains(*q)).map(|q|ts.iter().filter_map(|t|space.similarity(q,t)).filter(|sim|*sim>=0.62).fold(0.,f64::max)).sum::<f64>()).unwrap_or(0.);
  ranked.push((exact+related.min(exact*0.25),i,shared));
 }
 ranked.sort_by(|a,b|b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
 let Some(top)=ranked.first()else{return Ok(None);};if top.2.len()<2{return Ok(None);}
 // Retain every strongly matching passage (rather than only the winning
 // assertion), and both adjacent passages because conditions, negations and
 // exceptions commonly depend on neighboring original sentences.
 let mut selected=BTreeSet::new();let mut witnesses=Vec::new();
 for(score,i,shared)in ranked.iter().take(6){if *score<top.0*0.52&&shared.len()<2{break;}selected.insert(*i);if *i>0{selected.insert(i-1);}if i+1<all.len(){selected.insert(i+1);}witnesses.push(json!({"originalSpanIndex":i,"exactSharedSourceLexemes":shared,"actualRetrievalScore":score}));}
 if selected.is_empty()||selected.len()>=all.len()||selected.len()*4>all.len()*3{return Ok(None);}
 let spans=selected.iter().map(|i|all[*i]).collect::<Vec<_>>();
 let receipt=json!({"schema":"asterion.control.focused-original-document-reading/1","originalQuestionSha256":asterion_store::persistence::hash(question.as_bytes()),"originalDocumentSha256":asterion_store::persistence::hash(source.as_bytes()),"originalSourceSpanCount":all.len(),"selectedSourceSpanIndices":selected,"selectedExactOriginalSpans":spans,"sourceRetrievalWitnesses":witnesses,"neighboringContextRetained":true,"originalDocumentCoverageComplete":false,"unreadSegmentsNotEvidenceOfAbsence":true,"externalEffectsAuthorized":false});
 Ok(Some((spans,receipt)))
}
