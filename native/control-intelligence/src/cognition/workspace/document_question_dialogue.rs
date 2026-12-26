//! Practical answers grounded in exact original text when an owner asks
//! about the requirements or hypothetical consequences described in that
//! text. Distinguish reading a source from querying a live capability.
use super::*;
fn normative_question(text:&str)->bool{
 if !text.trim_end().ends_with(['?','？']){return false;}
 let terms=text.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_owned).collect::<BTreeSet<_>>();
 terms.iter().any(|w|matches!(w.as_str(),"must"|"should"|"would"|"ought"|"if"|"assuming"|"suppose"|"required"|"doit"|"devrait"|"faudrait"|"si"|"muss"|"sollte"|"würde"|"wenn"|"falls"))
}
pub(super) fn answer(s:&mut Interaction,grant:&Value,c:&AtomicBool,require_normative:bool)->Result<bool,String>{
 if !s.meaning.is_null()||!s.text.trim_end().ends_with(['?','？'])||require_normative&&!normative_question(&s.text){return Ok(false);}
 let documents=s.evidence.explanatory_documents()?;if documents.as_array().is_none_or(Vec::is_empty){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20);
 let mut excerpts=Vec::new();for doc in documents.as_array().into_iter().flatten().take(4){
    let Some(source)=doc["originalText"].as_str()else{continue;};
    if doc["sourceSha256"]!=asterion_store::persistence::hash(source.as_bytes())||doc["originalSourceSelected"]!=true||doc["externalEffectsAuthorized"]!=false{continue;}
    if let Some(reading)=language::focused_original_document_excerpts(source,&s.text,memory,c)?{
       for p in reading["actualOriginalPassages"].as_array().into_iter().flatten(){let mut p=p.clone();p["sourceRoot"]=doc["sourceId"].clone();p["sourceSha256"]=doc["sourceSha256"].clone();p["sourceScopeDigest"]=doc["sourceScopeDigest"].clone();excerpts.push(p);}
    }
 }
 if excerpts.is_empty(){return Ok(false);}
 excerpts.sort_by(|a,b|b["retrievalWitness"]["actualRetrievalScore"].as_f64().unwrap_or(0.).total_cmp(&a["retrievalWitness"]["actualRetrievalScore"].as_f64().unwrap_or(0.)));
 excerpts.truncate(3);let roots=excerpts.iter().filter_map(|r|r["sourceRoot"].as_str()).collect::<BTreeSet<_>>();
 let source_text=excerpts.iter().filter_map(|r|r["exactOriginalText"].as_str()).map(|v|format!("• {}",v)).collect::<Vec<_>>().join("\n");
 let reply=format!("The relevant passages in your selected source are:\n{}\nThese are the source's requirements or statements. I haven't established an independent implementation outcome from them.",source_text);
 s.meaning=json!({"act":"source-grounded-document-explanation","composition":"exact-relevant-original-document-passages/1","utteranceSource":s.source,"operandSources":roots,"sourceCoverageComplete":false,"externalEffectsAuthorized":false});
 s.answers=json!({"status":"source-grounded-original-document-excerpts","actualOriginalPassages":excerpts,"sourceTruthIndependentlyEstablished":false,"sourceCoverageComplete":false,"semanticProofEstablished":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":reply,"basis":"actual-original-source-passage-retrieval"}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;Ok(true)
}
