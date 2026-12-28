//! Typed source-language exceptional completion. Only a source-owned explicit
//! raise or a domain failure from the isolated text-resource machine belongs
//! to this channel. Cancellation, budget exhaustion, malformed IR, integrity
//! failures and ambient provider errors are never caught by it.
use serde_json::{json,Value};
use std::fmt;
use crate::Result;
const PREFIX:&str="E_SOURCE_EXCEPTION:";
const DECLARED:&str="PYTHON_DECLARED_RAISE:";
#[derive(Debug)]
pub(crate) struct SourceException{pub descriptor:Value}
impl fmt::Display for SourceException{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{write!(f,"{PREFIX}{}",self.descriptor)}}
impl std::error::Error for SourceException{}
fn valid(v:&Value)->bool{
 v["constructor"].as_str().is_some_and(|s|!s.is_empty()&&s.chars().all(|c|c=='_'||c=='.'||c.is_alphanumeric()))&&
 v["arguments"].is_array()&&v["keywords"].is_object()
}
pub(crate) fn declared(v:Value)->Result<SourceException>{if !valid(&v){return Err("E_TYPE: malformed source exception descriptor".into());}Ok(SourceException{descriptor:v})}
pub(crate) fn domain(class:&str,message:&str)->SourceException{
 SourceException{descriptor:json!({"constructor":class,"arguments":[message],"keywords":{},"sourceDeclaredExceptionalExit":false,"actualIsolatedSourceResourceFailure":true,"ambientConstructorExecuted":false})}
}
pub(crate) fn as_domain_error(error:Box<dyn std::error::Error>)->Box<dyn std::error::Error>{
 if error.is::<SourceException>(){return error;}
 let text=error.to_string();
 if let Some((class,message))=text.strip_prefix("E_SOURCE_RESOURCE: ").and_then(|s|s.split_once(": ")){
  let error=domain(class,message);if valid(&error.descriptor){return Box::new(error);}
 }
 error
}
/// Continuation primitives cannot execute providers and their error boundary
/// transports strings. Recover only the interpreter's dedicated source
/// exceptional descriptors, never generic assertions or arbitrary errors.
pub(crate) fn from_continuation(error:&str)->Option<Value>{
 let raw=error.strip_prefix(PREFIX).or_else(||error.strip_prefix("E_PREDICATE: ").and_then(|s|s.strip_prefix(DECLARED)))?;
 let value:Value=serde_json::from_str(raw).ok()?;valid(&value).then_some(value)
}
pub(crate) fn from_declared_predicate(message:&str)->Option<Value>{
 let value:Value=serde_json::from_str(message.strip_prefix(DECLARED)?).ok()?;valid(&value).then_some(value)
}
fn ancestor(actual:&str,wanted:&str)->bool{
 if actual==wanted||wanted=="BaseException"{return true;}
 // Exact Python builtin hierarchy needed by ordinary text/JSON resource
 // workflows. Unknown user exception classes match only by identity, not
 // invented superclass ancestry.
 let mut current=actual;
 loop{
  current=match current{
   "FileNotFoundError"|"FileExistsError"|"IsADirectoryError"|"NotADirectoryError"|"PermissionError"|"InterruptedError"|"TimeoutError"|"BlockingIOError"|"ChildProcessError"|"ProcessLookupError"|"BrokenPipeError"|"ConnectionError"=>"OSError",
   "UnsupportedOperation"=>if wanted=="ValueError"{return true;}else{"OSError"},
   "ConnectionResetError"|"ConnectionAbortedError"|"ConnectionRefusedError"=>"ConnectionError",
   "JSONDecodeError"|"UnicodeError"=>"ValueError",
   "UnicodeDecodeError"|"UnicodeEncodeError"|"UnicodeTranslateError"=>"UnicodeError",
   "ZeroDivisionError"|"OverflowError"|"FloatingPointError"=>"ArithmeticError",
   "IndexError"|"KeyError"=>"LookupError",
   "ModuleNotFoundError"=>"ImportError",
   "UnboundLocalError"=>"NameError",
   "NotImplementedError"|"RecursionError"=>"RuntimeError",
   "IndentationError"=>"SyntaxError","TabError"=>"IndentationError",
   "OSError"|"ValueError"|"ArithmeticError"|"LookupError"|"ImportError"|"NameError"|"RuntimeError"|"TypeError"|"AssertionError"|"AttributeError"|"MemoryError"|"StopIteration"|"StopAsyncIteration"|"BufferError"|"ReferenceError"|"EOFError"|"SyntaxError"=>"Exception",
   "InvalidStateError"=>"Exception",
   "Exception"|"KeyboardInterrupt"|"SystemExit"|"GeneratorExit"|"CancelledError"=>"BaseException",
   _=>return false,
  };
  if current==wanted{return true;}
 }
}
pub(crate) fn matches(exception:&Value,classes:&Value)->Result<bool>{
 let actual=exception["constructor"].as_str().ok_or("E_TYPE: source exception class identity")?;
 let classes=classes.as_array().ok_or("E_TYPE: source exception handler identity set")?;
 for class in classes{
  let name=class.as_str().ok_or("E_TYPE: exact static exception handler type")?;
  if ancestor(actual,name)||exception["sourceExceptionAncestors"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|base|ancestor(base,name)){return Ok(true);}
 }
 Ok(false)
}
pub(crate) fn type_value(exception:&Value)->Result<Value>{
 if exception.is_null(){return Ok(Value::Null);}
 if !valid(exception){return Err("E_TYPE: source exception type descriptor".into());}
 Ok(json!({"$python-source-exception-type":exception["constructor"]}))
}
pub(crate) fn text_value(exception:&Value)->Result<Value>{
 if !valid(exception){return Err("E_TYPE: source exception value descriptor".into());}
 let args=exception["arguments"].as_array().unwrap();
 let text=match args.as_slice(){[]=>String::new(),[Value::String(s)]=>s.clone(),[Value::Bool(b)]=>if *b{"True".into()}else{"False".into()},[Value::Null]=>"None".into(),[Value::Number(n)]=>n.to_string(),_=>return Err("E_UNSUPPORTED: exact Python exception repr for compound arguments remains unresolved".into())};
 Ok(json!(text))
}
