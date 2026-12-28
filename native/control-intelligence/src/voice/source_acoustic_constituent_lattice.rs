//! Native conditional lexical composition from the actual surviving CTC
//! token paths and alignment traces. An emitted phone prefix is not a word
//! until its observed lexical delimiter (or final admitted segment) closes
//! it. No acoustic timings, predicted text, or pronunciation variants are
//! invented by the language layer.
use super::{phonetic_units,prefix_beam::Alternative,scorer,source_profile::Clock};
use serde_json::{json,Value};
use std::collections::BTreeMap;

fn delimiter(label:&str,phonetic:bool)->bool{
    if phonetic{label=="\u{e0ff}"}else{!label.is_empty()&&label.chars().all(char::is_whitespace)}
}
fn ranges(tokens:&[usize],vocab:&[String],phonetic:bool,finalized:bool)->Option<Vec<(usize,usize)>>{
    let mut result=vec![];let mut start=0;
    for(i,&token)in tokens.iter().enumerate(){
        let label=vocab.get(token)?;
        if token==0||label.is_empty(){return None;}
        if delimiter(label,phonetic){
            if start<i{result.push((start,i));}
            start=i+1;
        }
    }
    if finalized&&start<tokens.len(){result.push((start,tokens.len()));}
    Some(result)
}
fn word(tokens:&[usize],vocab:&[String],phonetic:bool,prior:&BTreeMap<String,u64>)->Option<(String,usize)>{
    let raw=tokens.iter().map(|&i|vocab.get(i).map(String::as_str)).collect::<Option<Vec<_>>>()?.join("");
    if raw.is_empty(){return None;}
    if !phonetic{return Some((raw,1));}
    phonetic_units::exact_segment(&raw,prior).ok().flatten()
}
/// The exact closed lexical prefix, not a guessed completion of a trailing
/// phonetic fragment. Lexical ambiguity is represented independently of
/// acoustic beam stability; unresolved homophones stop the contiguous
/// compositional prefix rather than silently deleting a constituent.
pub(super) fn completed_prefix(tokens:&[usize],vocab:&[String],phonetic:bool,prior:&BTreeMap<String,u64>)->(String,usize){
    let Some(segments)=ranges(tokens,vocab,phonetic,false)else{return(String::new(),0);};
    let mut words=vec![];let mut count=0usize;
    for(a,b)in segments{
        let Some((w,_))=word(&tokens[a..b],vocab,phonetic,prior)else{break;};
        words.push(w);count=b;
    }
    if words.is_empty(){return(String::new(),0);}
    // Preserve actual literal spacing for grapheme profiles, rather than
    // normalizing the source and breaking original semantic byte offsets.
    let text=if phonetic{words.join(" ")}else{tokens[..count].iter().filter_map(|&i|vocab.get(i)).map(String::as_str).collect::<String>().trim_end().to_owned()};
    (text,count)
}
/// Use the actual observed span extent belonging to each accepted lexical
/// constituent. For a phonetic profile, source pronunciation selection
/// must reconstruct precisely the candidate text; otherwise no alignment
/// can be presented. Best surviving path spans are conditional, not gold.
pub(super) fn final_projection(best:&Alternative,vocab:&[String],phonetic:bool,prior:&BTreeMap<String,u64>,text:&str)->Option<Value>{
    if best.tokens.is_empty()||best.tokens.len()!=best.spans.len()||
       best.tokens.iter().zip(&best.spans).any(|(t,s)|*t!=s.token||s.start_sample>=s.end_sample)||
       best.spans.windows(2).any(|p|p[0].end_sample>p[1].start_sample){return None;}
    let segments=ranges(&best.tokens,vocab,phonetic,true)?;
    let mut rendered=String::new();let mut rows=vec![];
    let mut byte_offsets=vec![0usize];
    for &i in &best.tokens{let n=byte_offsets.last()?.checked_add(vocab.get(i)?.len())?;byte_offsets.push(n);}
    for(a,b)in segments{
        let(w,alternatives)=word(&best.tokens[a..b],vocab,phonetic,prior)?;
        let lo=if phonetic{
            if !rendered.is_empty(){rendered.push(' ');}
            let start=rendered.len();rendered.push_str(&w);start
        }else{byte_offsets[a]};
        let hi=if phonetic{rendered.len()}else{byte_offsets[b]};
        if text.get(lo..hi)!=Some(w.as_str()){return None;}
        rows.push(json!({"actualFinalCandidateByteSpan":[lo,hi],
            "actualCandidateConstituentSha256":scorer::sha256(w.as_bytes()),
            "actualObservedAcousticTokenOrdinalRange":[a,b],
            "conditionalBestAcousticAlignmentAnalysisSampleRange":[best.spans[a].start_sample,best.spans[b-1].end_sample],
            "actualExactLexicalSourceAlternativeCount":alternatives,
            "conditionalAlignmentNotGoldWordTiming":true}));
    }
    if phonetic&&rendered!=text{return None;}
    if !phonetic{
        let raw=best.tokens.iter().map(|&i|vocab.get(i).map(String::as_str)).collect::<Option<Vec<_>>>()?.join("");
        if raw!=text{return None;}
    }
    if rows.is_empty(){return None;}
    Some(json!({"schema":"asterion.control.native-final-acoustic-constituent-projection/1",
        "actualFinalCandidateTextSha256":scorer::sha256(text.as_bytes()),
        "actualObservedAcousticTokenCount":best.tokens.len(),
        "actualConditionalLexicalConstituents":rows,
        "acousticAlignmentNotIndependentlyObservedWordTiming":true,
        "speechTruthOrAdditionalExecutionAuthorized":false}))
}
/// Preserve exact rational positions when the host-approved PCM profile
/// converts to the native analysis clock. No host timestamp is inferred.
pub(super) fn bind_source_clock(mut projection:Value,clock:&Clock)->Option<Value>{
    let rows=projection["actualConditionalLexicalConstituents"].as_array_mut()?;
    for row in rows{
        let a=row["conditionalBestAcousticAlignmentAnalysisSampleRange"][0].as_u64()?;
        let b=row["conditionalBestAcousticAlignmentAnalysisSampleRange"][1].as_u64()?;
        row["conditionalOriginalAcceptedPcmFrameClock"]=clock.map(a,b).ok()?;
    }
    projection["actualAcceptedSourceClock"]=json!(clock);
    Some(projection)
}
