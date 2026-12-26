//! Contextual retrieval against the actual admitted repository vocabulary.
//! This produces source relevance hypotheses, not lexical equivalence,
//! source access, compiler binding, diagnosis or modification authority.
use super::{analyze,hash,StructureModel,Result,cancelled};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::AtomicBool};
struct Term{word:String,direct:u64,total:u64,lemmas:BTreeSet<String>,vector:Option<Vec<i16>>,squared_norm:f64}
fn squared_norm(v:&[i16])->f64{let mut n=0.;for &x in v{let x=f64::from(x);n+=x*x;}n}
fn cosine(a:&[i16],a_norm:f64,b:&[i16],b_norm:f64)->Option<f64>{
    if a.len()!=b.len()||a.is_empty()||a_norm<=0.||b_norm<=0.{return None;}
    let mut ab=0f64;for(&a,&b)in a.iter().zip(b){ab+=f64::from(a)*f64::from(b);}
    Some(ab/(a_norm*b_norm).sqrt())
}
fn subject_content(row:&Value)->bool{
    matches!(row["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"|"VERB"|"ADJ"|"ADV"|"NUM"|"X"))&&
        !matches!(row["relation"].as_str(),Some("root"|"aux"|"aux:pass"|"cop"|"punct"|"mark"|"cc"))&&
        !row["tag"].as_str().is_some_and(|tag|tag.contains("PronType=Int")||tag.contains("PronType=Rel"))
}
pub fn rank(model:&StructureModel,original:&str,vocabulary:&[Value],memory:u64,c:&AtomicBool)->Result<Value>{
    let semantic=model.semantic.as_ref().ok_or("E_SOURCE_RETRIEVAL: acquired contextual representation unavailable")?;
    let required=(vocabulary.len()as u64).saturating_mul(512+(semantic.dimensions as u64)*4).saturating_add((original.len()as u64).saturating_mul(64));
    if required>memory{return Err(format!("E_RESOURCE: source contextual vocabulary requires {required} bytes"));}
    let graph=analyze(model,original,memory,c)?;
    let tokens=graph["tokens"].as_array().ok_or("E_SOURCE_RETRIEVAL: original objective tokens")?;
    let mut terms=BTreeMap::<String,Term>::new();
    for row in vocabulary{cancelled(c)?;let word=row["term"].as_str().filter(|v|!v.is_empty()).ok_or("E_SOURCE_RETRIEVAL: original term")?.to_lowercase();
        let direct=row["directFrequency"].as_u64().ok_or("E_SOURCE_RETRIEVAL: declaration frequency")?;
        let total=row["frequency"].as_u64().filter(|v|*v>=direct&&*v>0).ok_or("E_SOURCE_RETRIEVAL: source frequency")?;
        if terms.contains_key(&word){return Err("E_SOURCE_RETRIEVAL: duplicate original source term".into());}
        let vector=semantic.representation(&word);let squared_norm=vector.as_deref().map(squared_norm).unwrap_or(0.);
        terms.insert(word.clone(),Term{lemmas:semantic.lemmas(&word).into_iter().collect(),vector,squared_norm,word,direct,total});
    }
    // Build an exact admission-local inverted index. Repeated objective
    // words no longer enumerate every source term and reconstruct lemma
    // intersections. The bounded fallback is the old complete scan.
    let postings_extent=terms.values().map(|t|t.lemmas.len()as u64).fold(0u64,u64::saturating_add).saturating_mul(96);
    let mut lemma_index:Option<BTreeMap<&str,Vec<&Term>>>=if postings_extent<=memory.saturating_sub(required).min(16<<20){Some(BTreeMap::new())}else{None};
    if let Some(index)=lemma_index.as_mut(){for term in terms.values(){cancelled(c)?;for lemma in &term.lemmas{index.entry(lemma.as_str()).or_default().push(term);}}}
    let mut results=vec![];
    for token in tokens.iter().filter(|row|subject_content(row)){cancelled(c)?;
        let word=token["surface"].as_str().ok_or("E_SOURCE_RETRIEVAL: original objective token")?.to_lowercase();
        if terms.contains_key(&word){continue;} // existing exact source matching owns this
        let lemmas=semantic.lemmas(&word).into_iter().collect::<BTreeSet<_>>();
        let mut exact=vec![];
        if let Some(index)=lemma_index.as_ref(){
            let mut candidates:BTreeMap<&str,(&Term,Vec<String>)>=BTreeMap::new();
            for lemma in &lemmas{cancelled(c)?;if let Some(postings)=index.get(lemma.as_str()){
                for &term in postings{candidates.entry(term.word.as_str()).or_insert_with(||(term,vec![])).1.push(lemma.clone());}
            }}
            for (_, (term,shared)) in candidates{exact.push(json!({"sourceTerm":term.word,"basis":"original-learned-lemma","sharedLemmas":shared,"directFrequency":term.direct,"frequency":term.total}));}
        }else{for term in terms.values(){cancelled(c)?;let shared=lemmas.intersection(&term.lemmas).cloned().collect::<Vec<_>>();if !shared.is_empty(){exact.push(json!({"sourceTerm":term.word,"basis":"original-learned-lemma","sharedLemmas":shared,"directFrequency":term.direct,"frequency":term.total}));}}}
        if !exact.is_empty(){results.push(json!({"objectiveSurface":token["surface"],"sourceSpan":token["byteSpan"],"dependencyRole":token["relation"],"alternatives":exact,"lexicalEquivalenceEstablished":false}));continue;}
        let Some(vector)=semantic.representation(&word)else{continue;};let norm=squared_norm(&vector);
        let mut scores=vec![];
        for term in terms.values(){cancelled(c)?;if let Some(score)=term.vector.as_ref().and_then(|v|cosine(&vector,norm,v,term.squared_norm)){scores.push((term,score));}}
        // A distributional neighbor is never accepted merely because it
        // is the best of a poor set. Its prominence is measured against
        // the complete actual admitted source vocabulary.
        if scores.len()<4{continue;}
        let mean=scores.iter().map(|(_,score)|score).sum::<f64>()/scores.len()as f64;
        let deviation=(scores.iter().map(|(_,score)|(score-mean).powi(2)).sum::<f64>()/scores.len()as f64).sqrt();
        if deviation<=f64::EPSILON{continue;}
        let top=scores.iter().map(|(_,score)|*score).max_by(f64::total_cmp).unwrap();let threshold=(mean+2.*deviation).max(top-0.25*deviation).max(0.);
        if top<threshold{continue;}
        scores.retain(|(_,score)|*score>=threshold);
        scores.sort_by(|(a,x),(b,y)|y.total_cmp(x).then(a.word.cmp(&b.word)));
        let alternatives=scores.into_iter().map(|(term,score)|json!({"sourceTerm":term.word,"basis":"source-vocabulary-relative-contextual-neighbor","similarity":score,"sourceVocabularyMean":mean,"sourceVocabularyDeviation":deviation,"directFrequency":term.direct,"frequency":term.total})).collect::<Vec<_>>();
        if !alternatives.is_empty(){results.push(json!({"objectiveSurface":token["surface"],"sourceSpan":token["byteSpan"],"dependencyRole":token["relation"],"alternatives":alternatives,"lexicalEquivalenceEstablished":false}));}
    }
    Ok(json!({"schema":"asterion.control.source-vocabulary-hypotheses/1","originalSha256":hash(original.as_bytes()),"structureRevision":model.revision,"semanticRevision":semantic.revision,
        "vocabularyCount":terms.len(),"exactAdmissionLocalLemmaIndex":lemma_index.is_some(),"sourceVocabularyRelativeRankingPreserved":true,"hypotheses":results,"sourceAccessAuthorized":false,"compilerBindingEstablished":false,"meaningEstablished":false,"externalEffectsAuthorized":false}))
}
