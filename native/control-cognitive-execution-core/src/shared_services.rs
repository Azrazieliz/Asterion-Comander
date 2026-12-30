//! One immutable root-supplied native operation, not a provider or tool.
use serde_json::Value;
use std::sync::{OnceLock,atomic::AtomicBool};
pub type DocumentReading=fn(&str,&str,&Value,Option<&Value>,bool,Option<&str>,u64,&AtomicBool)->Result<Option<Value>,String>;
pub type SemanticDispatch=fn(&Value,&AtomicBool)->Result<Value,String>;
pub type ConditionalQuery=fn(&control_semantic_core::ReasonState,&[control_semantic_core::Atom],Option<i64>,Option<&Value>,&Value,Option<&Value>,&AtomicBool)->Result<Value,String>;
pub struct NativeCognitiveServices{pub document_reading:DocumentReading,pub foreign_document_query:SemanticDispatch,pub semantic_dispatch:SemanticDispatch,pub conditional_query:ConditionalQuery}
static SERVICES:OnceLock<NativeCognitiveServices>=OnceLock::new();
pub fn install_services(services:NativeCognitiveServices){let _=SERVICES.set(services);}
fn get()->Result<&'static NativeCognitiveServices,String>{SERVICES.get().ok_or_else(||"E_INVARIANT: native cognitive services not initialized".into())}
pub(crate) fn document_open_reading_in_language(text:&str,source:&str,model:&Value,knowledge:Option<&Value>,want_query:bool,language_hint:Option<&str>,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let read=get()?.document_reading;
 read(text,source,model,knowledge,want_query,language_hint,memory,cancel)
}

pub(crate) fn document_open_reading(text:&str,source:&str,model:&Value,knowledge:Option<&Value>,want_query:bool,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{document_open_reading_in_language(text,source,model,knowledge,want_query,None,memory,cancel)}
pub(crate) fn original_foreign_document_query(q:&Value,c:&AtomicBool)->Result<Value,String>{(get()?.foreign_document_query)(q,c)}
pub(crate) fn semantic_dispatch(q:&Value,c:&AtomicBool)->Result<Value,String>{(get()?.semantic_dispatch)(q,c)}
pub(crate) fn conditional_query(k:&control_semantic_core::ReasonState,q:&[control_semantic_core::Atom],time:Option<i64>,cp:Option<&Value>,grant:&Value,excluded:Option<&Value>,c:&AtomicBool)->Result<Value,String>{(get()?.conditional_query)(k,q,time,cp,grant,excluded,c)}
