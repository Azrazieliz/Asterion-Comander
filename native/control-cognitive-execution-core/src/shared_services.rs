//! One immutable root-supplied native operation, not a provider or tool.
use serde_json::Value;
use std::{collections::{BTreeMap,BTreeSet},sync::{OnceLock,atomic::AtomicBool}};
pub type DocumentReading=fn(&str,&str,&Value,Option<&Value>,bool,Option<&str>,u64,&AtomicBool)->Result<Option<Value>,String>;
pub type SemanticDispatch=fn(&Value,&AtomicBool)->Result<Value,String>;
pub type ConditionalQuery=fn(&control_semantic_core::ReasonState,&[control_semantic_core::Atom],Option<i64>,Option<&Value>,&Value,Option<&Value>,&AtomicBool)->Result<Value,String>;
pub struct NativeCognitiveServices{pub document_reading:DocumentReading,pub foreign_document_query:SemanticDispatch,pub semantic_dispatch:SemanticDispatch,pub conditional_query:ConditionalQuery,
 pub contains_kanji:fn(&str)->bool,
 pub supports_kana_reading:fn(&str)->bool,
 pub acquire_reading_candidate:fn(Vec<Value>,Value,&AtomicBool)->Result<Value,String>,
 pub project_reading_candidate:fn(&str,&Value)->Result<Value,String>,
 pub validate_reading_candidate:fn(&Value)->Result<(),String>,
 pub validate_reading_selection:fn(&Value,&[Value])->Result<(),String>,
 pub evaluate_reading_candidate:fn(&Value,&[Value],&AtomicBool)->Result<Value,String>,
 pub source_synthesis_work:SemanticDispatch,
 pub transported_role_names:fn(&Value)->Option<(BTreeMap<String,String>,String)>,
 pub scoped_priority:fn(&Value,&Value,&Value,&BTreeSet<String>)->Value,
 pub reopen_ordinary_goal:fn(&Value,&Value,&Value,&AtomicBool)->Result<Option<Value>,String>,
 pub canonicalize_work_source_scopes:fn(&mut Value)->Result<(),String>,
 pub curricula:fn(&Value,&Value)->Vec<Value>,
 pub reviewed_curriculum:fn(&Value)->Result<Value,String>,
 pub source_acoustic_structure_valid:fn(&Value,&Value,&Value)->bool,
}
static SERVICES:OnceLock<NativeCognitiveServices>=OnceLock::new();
pub fn install_services(services:NativeCognitiveServices){let _=SERVICES.set(services);}
pub(crate) fn get()->Result<&'static NativeCognitiveServices,String>{SERVICES.get().ok_or_else(||"E_INVARIANT: native cognitive services not initialized".into())}
pub(crate) fn document_open_reading_in_language(text:&str,source:&str,model:&Value,knowledge:Option<&Value>,want_query:bool,language_hint:Option<&str>,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let read=get()?.document_reading;
 read(text,source,model,knowledge,want_query,language_hint,memory,cancel)
}

pub(crate) fn document_open_reading(text:&str,source:&str,model:&Value,knowledge:Option<&Value>,want_query:bool,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{document_open_reading_in_language(text,source,model,knowledge,want_query,None,memory,cancel)}
pub(crate) fn original_foreign_document_query(q:&Value,c:&AtomicBool)->Result<Value,String>{(get()?.foreign_document_query)(q,c)}
pub(crate) fn semantic_dispatch(q:&Value,c:&AtomicBool)->Result<Value,String>{(get()?.semantic_dispatch)(q,c)}
pub(crate) fn conditional_query(k:&control_semantic_core::ReasonState,q:&[control_semantic_core::Atom],time:Option<i64>,cp:Option<&Value>,grant:&Value,excluded:Option<&Value>,c:&AtomicBool)->Result<Value,String>{(get()?.conditional_query)(k,q,time,cp,grant,excluded,c)}
