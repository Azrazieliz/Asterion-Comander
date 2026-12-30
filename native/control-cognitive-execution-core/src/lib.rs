//! Owned compilation boundary for the same Control native language,
//! semantic inference, planning and static artifact understanding. The
//! authenticated root still owns the Interaction, cancellation and effects.
#![recursion_limit = "512"]
pub mod cognition;
mod voice {
 pub mod source_acoustic_structure{pub fn valid(v:&serde_json::Value,p:&serde_json::Value,s:&serde_json::Value)->bool{(crate::shared_services::get().expect("owning runtime acoustic evidence service not initialized").source_acoustic_structure_valid)(v,p,s)}}
 pub mod scorer{pub fn sha256(bytes:&[u8])->String{asterion_store::persistence::hash(bytes)}}
 pub mod pronunciation{
  use serde_json::Value;use std::sync::atomic::AtomicBool;use crate::shared_services::get;
  pub fn contains_kanji(value:&str)->bool{(get().expect("owning runtime pronunciation service not initialized").contains_kanji)(value)}
  pub fn supports_kana_reading(value:&str)->bool{(get().expect("owning runtime pronunciation service not initialized").supports_kana_reading)(value)}
  pub fn acquire_reading_candidate(observations:Vec<Value>,receipts:Value,c:&AtomicBool)->Result<Value,String>{(get()?.acquire_reading_candidate)(observations,receipts,c)}
  pub fn project_reading_candidate(text:&str,candidate:&Value)->Result<Value,String>{(get()?.project_reading_candidate)(text,candidate)}
  // Retain the exact source model bytes after native validation. The same
  // existing voice model validates selection before the document is read,
  // and evaluates later without introducing a second reading model.
  pub struct ReadingModel{candidate:Value}
  impl ReadingModel{
   pub fn parse(candidate:&Value)->Result<Self,String>{(get()?.validate_reading_candidate)(candidate)?;Ok(Self{candidate:candidate.clone()})}
   pub fn validate_selection_documents(&self,docs:&[Value])->Result<(),String>{(get()?.validate_reading_selection)(&self.candidate,docs)}
   pub fn evaluate(&self,observations:&[Value],c:&AtomicBool)->Result<Value,String>{(get()?.evaluate_reading_candidate)(&self.candidate,observations,c)}
  }
 }
}
pub mod foundation {pub const WP09_REVISION:&str="0fdb60ae13975f1c1f4b2d9d5e711a82123082fe";}
pub mod wire_extent;
pub mod shared_services;
pub mod source_activity_lifecycle;
