//! Compatibility entry for the original English lexical class mechanism.
//! Ordinary reasoning now uses one renewable concept-demand acquisition for
//! every language. Historical source taxonomy receipts remain available for
//! exact old-rule attribution and recoverable migration; no assertion-time
//! speculative full-taxonomy prewarming or fixed-budget duplicate execution.
use super::*;
fn source_class(value:&str)->Option<String>{
 let lower=value.to_lowercase();let words=lower.split_whitespace().collect::<Vec<_>>();
 let [article,tail @ ..]=words.as_slice()else{return None;};if !matches!(*article,"a"|"an")||tail.is_empty(){return None;}
 if tail.iter().any(|w|!w.chars().all(|c|c.is_alphabetic()||c=='-')){return None;}Some(tail.join(" "))
}
pub(super) fn query_class(value:&str,relative:bool)->Option<String>{
 source_class(value).or_else(||if relative{
  let lower=value.to_lowercase();if !lower.is_empty()&&lower.chars().all(|c|c.is_alphabetic()||c.is_whitespace()||c=='-'){Some(lower.split_whitespace().collect::<Vec<_>>().join(" "))}else{None}
 }else{None})
}
/// Legacy receipt may be absent from older bounded caches. Exact prior rule
/// body and immutable lexical-only source are still retained by the common
/// supersession ledger, but a historical receipt is preserved when available.
pub(super) fn historical_proof(s:&Interaction,r:&Rule,source:&str,source_lemma:&str,target:&str,target_lemma:&str)->Option<Value>{
 let root=control_language_structure::lexical_knowledge::SOURCE_ROOT;
 if r.sources!=vec![root.to_owned()]||r.epistemic!=Epistemic::Acquired{return None;}
 let cache=&s.discourse["nativeClassTaxonomy"]["entries"][source_lemma];
 let proof=if source_lemma==target_lemma{json!({"basis":"exact lexical class identity with determiner normalization","normalizedClass":source_lemma,"sourceRoot":root})}
 else{cache["ancestors"].as_array()?.iter().find(|row|row["allOriginalSensesCovered"]==true&&row["members"].as_array().is_some_and(|members|members.iter().any(|m|m.as_str()==Some(target_lemma)))&&digest("control.original-lexical-class-entailment",&json!({"source":source,"target":target,"lexicalSourceRoot":root,"proof":row})).ok().as_deref()==Some(r.id.as_str()))?.clone()};
 let id=digest("control.original-lexical-class-entailment",&json!({"source":source,"target":target,"lexicalSourceRoot":root,"proof":proof})).ok()?;
 (id==r.id).then_some(proof)
}
pub(super) fn prepare(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{super::interlingual_class::prepare(s,grant,cancel)}
