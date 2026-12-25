//! Private continuation for an authorized retained-source interface request.
//! Deterministic construction control may be revisited. Completed original
//! application evaluations are not executed again; a still-running original
//! call resumes its exact native checkpoint. This is not a public skill grant.
use super::{digest,resident_bytes};use super::reachable_interface::metering::{Executor,Slice,slice};
use serde_json::{json,Value};use std::sync::atomic::{AtomicBool,Ordering};
const YIELD:&str="E_YIELD: retained source interface grant";
struct Journal{completed:Vec<Value>,cursor:usize,pending:Value,tick:u64,work:u64,replayed:usize,new_calls:usize,blocker:Value,memory:u64,log_bytes:u64}
impl Executor for Journal{
 fn execute(&mut self,src:&Value,input:&Value,limits:&Value,cancel:&AtomicBool)->Result<Value,String>{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: retained application".into());}
  let source=digest("control.target-source-program",src)?;
  let key=digest("control.interface.original-invocation",&json!({"source":source,"input":input,"limits":limits}))?;
  if let Some(record)=self.completed.get(self.cursor){
   if record["key"]!=key{return Err("E_INTEGRITY: original invocation sequence changed".into());}
   self.cursor+=1;self.replayed+=1;return Ok(record["outcome"].clone())
  }
  if self.pending.is_null(){self.pending=json!({"key":key,"current":null})}else if self.pending["key"]!=key{return Err("E_INTEGRITY: unfinished original invocation changed".into());}
  loop{let remaining=self.tick-self.work;if remaining<2{self.blocker=json!({"kind":"renewable-work","minimumWork":2});return Err(YIELD.into())}
   let source_memory=limits["memoryBytes"].as_u64().ok_or("E_RESOURCE: original source memory permission missing")?;let retained=self.log_bytes.saturating_add(resident_bytes(&self.pending)?).saturating_mul(2);if source_memory>self.memory.saturating_sub(retained){self.blocker=json!({"kind":"memory","minimumMemoryBytes":retained.saturating_add(source_memory)});return Err(YIELD.into())}
   let(result,charge)=slice(src,input,limits,remaining,&mut self.pending["current"],cancel)?;self.work=self.work.checked_add(charge).ok_or("E_RESOURCE: tick overflow")?;if self.work>self.tick{return Err("E_EVIDENCE: grant overspent".into());}
   match result{
    Slice::Blocked(e)=>return Err(e),
    Slice::Finished(v)=>{
     let row=json!({"key":key,"outcome":v});let bytes=resident_bytes(&row)?;
     if self.completed.len()>=4096||self.log_bytes.saturating_add(bytes)>self.memory/3{return Err("E_RESOURCE: retained source evaluation journal".into());}
     self.log_bytes+=bytes;self.completed.push(row);self.cursor+=1;self.new_calls+=1;self.pending=Value::Null;return Ok(v)
    }
    Slice::Yield(b)=>{let minimum=b["minimumWork"].as_u64().unwrap_or(2);if self.tick-self.work<minimum||charge==0{self.blocker=b;return Err(YIELD.into())}}
   }
  }
 }
}
pub(super) fn advance(request:&Value,journal:&Value,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: interface continuation".into());}
 let tick=grant["work"].as_u64().unwrap_or(20000).min(20000000);
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20).min(256<<20);
 let request_pin=digest("control.interface.conversation-request",request)?;
 if !journal.is_null()&&journal["requestDigest"]!=request_pin{return Err("E_INTEGRITY: retained interface request changed".into());}
 let saved=journal["completed"].as_array().cloned().unwrap_or_default();
 let retained=resident_bytes(journal)?.saturating_add(resident_bytes(request)?);if retained>memory/2{return Ok(json!({"state":"suspended","work":0,"journal":journal,"blocker":{"kind":"memory","minimumMemoryBytes":retained.saturating_mul(2)}}));}
 let mut j=Journal{log_bytes:resident_bytes(&json!(saved))?,completed:saved,cursor:0,pending:journal["pending"].clone(),tick,work:0,replayed:0,new_calls:0,blocker:Value::Null,memory};
 let result=super::reachable_interface_source::acquire_with(request,cancel,&mut j);
 let total=journal["totalChargedWork"].as_u64().unwrap_or(0).checked_add(j.work).ok_or("E_RESOURCE: total charged interface work overflow")?;
 let receipt=json!({"workThisGrant":j.work,"originalCompletedCallsReusedThisGrant":j.replayed,"newOriginalCallsCompletedThisGrant":j.new_calls,"uniqueCompletedOriginalCalls":j.completed.len(),"totalChargedWork":total,"requestDigest":request_pin});
 match result{
  Ok(v)=>{if j.cursor!=j.completed.len()||!j.pending.is_null(){return Err("E_INTEGRITY: original construction ended before its retained journal".into())}
   Ok(json!({"state":"completed","result":v,"work":j.work,"receipt":receipt,"blocker":null}))
  },
  Err(e) if e==YIELD=>{let checkpoint=json!({"schema":"asterion.control.interface-source-journal/1","requestDigest":request_pin,"totalChargedWork":total,"completed":j.completed,"pending":j.pending});
   let size=resident_bytes(&checkpoint)?;if size>memory/2{return Err("E_RESOURCE: interface continuation checkpoint extent".into());}
   Ok(json!({"state":"suspended","journal":checkpoint,"work":j.work,"receipt":receipt,"blocker":j.blocker}))
  },
  Err(e)=>Ok(json!({"state":"blocked","work":j.work,"receipt":receipt,"blocker":{"kind":"source-construction","detail":e}}))
 }
}
