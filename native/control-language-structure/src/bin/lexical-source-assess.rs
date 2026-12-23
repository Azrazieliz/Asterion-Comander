use control_language_structure::lexical_knowledge::Bank;
use serde_json::{json,Value};use std::sync::atomic::AtomicBool;
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let source:Vec<Value>=serde_json::from_slice(&std::fs::read(&args[1]).unwrap()).unwrap();
 let cancel=AtomicBool::new(false);let mut bank=Bank::new(512<<20);
 let(mut total,mut correct,mut unique,mut unique_correct,mut baseline,mut in_candidates,mut error)=(0,0,0,0,0,0,0);
 let mut errors=vec![];
 for row in &source{
    let (word,pos,sentence)=(row["lemma"].as_str().unwrap(),row["pos"].as_str().unwrap(),row["sentence"].as_str().unwrap());
    // Each original example is held separate from the packed gloss/member
    // ranking source. Only original gold synset IDs score the result.
    let result=match bank.lookup(word,Some(pos),sentence,&cancel){Ok(r)=>r,Err(e)=>{error+=1;if errors.len()<8{errors.push(e);}continue;}};
    let senses=result["senses"].as_array().unwrap();total+=1;
    if senses.iter().any(|r|r["lexicalSense"]["synset"]==row["synset"]){in_candidates+=1;}
    if senses.iter().min_by_key(|r|r["lexicalSense"]["originalSenseOrdinal"].as_u64().unwrap_or(u64::MAX)).is_some_and(|r|r["lexicalSense"]["synset"]==row["synset"]){baseline+=1;}
    let exact=senses.first().is_some_and(|r|r["lexicalSense"]["synset"]==row["synset"]);if exact{correct+=1;}
    if result["uniqueContextRank"]==true{unique+=1;if exact{unique_correct+=1;}}
    if total%500==0{eprintln!("assessed {total} / {}",source.len());}
 }
 println!("{}",json!({"originalHeldSentences":source.len(),"assessed":total,"candidateCoverage":in_candidates,"firstSenseBaselineCorrect":baseline,"contextRankingTop1Correct":correct,"uniquePositiveRank":unique,"uniquePositiveCorrect":unique_correct,"errors":error,"diagnostics":errors,"examplesUsedToRank":false,"externalModel":false,"generalUnderstandingQualified":false}));
}
