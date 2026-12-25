//! Control-owned aggregate admission around a locked WP09 interpreter whose
//! primitiveWork value bounds ONE indivisible primitive, not an entire resume.
use serde_json::{json,Value};use std::sync::atomic::{AtomicBool,Ordering};
pub(crate) trait Executor{fn execute(&mut self,source:&Value,input:&Value,limits:&Value,cancel:&AtomicBool)->Result<Value,String>;}
pub(crate) struct Immediate;
pub(crate) enum Slice{Finished(Value),Yield(Value),Blocked(String)}
fn n(v:&Value,k:&str)->Result<u64,String>{v[k].as_u64().ok_or_else(||format!("E_EVIDENCE: missing native {k}"))}
pub(crate) fn slice(source:&Value,input:&Value,cap:&Value,tick:u64,state:&mut Value,cancel:&AtomicBool)->Result<(Slice,u64),String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: source computation".into());}
 let used_s=state["steps"].as_u64().unwrap_or(0);let used_w=state["work"].as_u64().unwrap_or(0);
 let rs=n(cap,"steps")?.checked_sub(used_s).ok_or("E_RESOURCE: source step reservation")?;
 let rw=n(cap,"primitiveWork")?.checked_sub(used_w).ok_or("E_RESOURCE: source work reservation")?;
 if rs==0||rw==0{return Err("E_RESOURCE: aggregate native source execution allowance exhausted".into());}
 let learned=state["minimumPrimitive"].as_u64().unwrap_or(1).max(1);
 if learned>rw{return Err("E_RESOURCE: remaining aggregate native source allowance cannot admit the original indivisible primitive".into());}
 if tick<learned.saturating_add(1){return Ok((Slice::Yield(json!({"kind":"renewable-work","minimumWork":learned.saturating_add(1)})),0));}
 let primitive=512u64.max(learned).min(rw).min(tick-1);let slots=rs.min(rw/primitive).min(tick/(primitive+1)).min(256);
 if slots==0{return Ok((Slice::Yield(json!({"kind":"renewable-work","minimumWork":primitive+1})),0));}
 // Reserve slots*primitive BEFORE work. No multiplication of a total grant
 // by the number of enabled source steps. Timeout is not relabeled as VM work.
 let g=json!({"steps":slots,"primitiveWork":primitive,"memoryBytes":cap["memoryBytes"]});
 let r=if state["checkpoint"].is_object(){crate::cognition::continuation::resume(&state["checkpoint"],&g,cancel)?}else{crate::cognition::continuation::run(source,input,&g,cancel)?};
 let a=n(&r["receipt"],"stepsThisGrant")?;let w=n(&r["receipt"],"nativeWorkThisGrant")?;
 if a>slots||w>slots.saturating_mul(primitive){return Err("E_EVIDENCE: source primitive/step reservation exceeded".into());}
 let block=&r["blocker"];let kind=block["kind"].as_str().unwrap_or("");let completed=r["state"]=="completed";
 // Store receipts omit unsuccessful indivisible attempts. Charge one full
 // primitive reservation when an attempted step did not complete.
 let failed=!completed&&kind!="renewable-step-grant"&&a<slots;
 let cs=a+u64::from(failed);let cw=if failed{w.saturating_add(primitive)}else{w};
 if cs>slots||cw>slots.saturating_mul(primitive){return Err("E_EVIDENCE: unsuccessful-step reservation cannot be reconciled".into());}
 let charge=cs.checked_add(cw).ok_or("E_RESOURCE: source reservation overflow")?;
 *state=json!({"steps":used_s+cs,"work":used_w+cw,"checkpoint":r["checkpoint"],"minimumPrimitive":1});
 if completed||r["state"]=="blocked"&&kind=="program"{
  let mut receipt=r["receipt"].clone();receipt["controlChargedSteps"]=json!(used_s+cs);receipt["controlChargedNativeWork"]=json!(used_w+cw);
  return Ok((Slice::Finished(json!({"state":r["state"],"result":r["result"],"blocker":block,"receipt":receipt})),charge))
 }
 if kind=="primitive-grant"{
  if let Some(mem)=block["minimumMemoryBytes"].as_u64().or_else(||block["requestedMemoryBytes"].as_u64()).filter(|m|*m>cap["memoryBytes"].as_u64().unwrap_or(0)){return Ok((Slice::Blocked(format!("E_RESOURCE: source needs memory {mem}")),charge));}
  let next=block["requestedPrimitiveWork"].as_u64().or_else(||block["minimumPrimitiveWork"].as_u64()).unwrap_or(primitive.saturating_mul(2)).max(primitive+1);
  state["minimumPrimitive"]=json!(next);
  return Ok((Slice::Yield(json!({"kind":"renewable-work","minimumWork":next.saturating_add(1)})),charge))
 }
 if kind=="renewable-step-grant"{return Ok((Slice::Yield(json!({"kind":"renewable-work","minimumWork":2})),charge))}
 if kind=="interrupted"{return Ok((Slice::Blocked("E_CANCELLED: original source".into()),charge));}
 Ok((Slice::Blocked(format!("E_RESOURCE: native source continuation blocked ({kind})")),charge))
}
impl Executor for Immediate{
 fn execute(&mut self,source:&Value,input:&Value,limits:&Value,cancel:&AtomicBool)->Result<Value,String>{
  let mut state=Value::Null;loop{let (result,charged)=slice(source,input,limits,u64::MAX,&mut state,cancel)?;match result{Slice::Finished(v)=>return Ok(v),Slice::Blocked(e)=>return Err(e),Slice::Yield(_)if charged>0=>{},_=>return Err("E_RESOURCE: aggregate source allowance cannot progress".into())}}
 }
}
pub(crate) struct Meter{steps:u64,work:u64,used_steps:u64,used_work:u64,charged_steps:u64,charged_work:u64}
impl Meter{
 pub(crate) fn new(grant:&Value,fallback_steps:u64,fallback_work:u64)->Result<Self,String>{
  let limit=|key:&str,fallback:u64,cap:u64|->Result<u64,String>{if let Some(v)=grant.get(key){let n=v.as_u64().ok_or("E_TYPE: aggregate source execution grant")?;Ok(n.min(cap))}else{Ok(fallback.min(cap))}};
  Ok(Self{steps:limit("aggregateSteps",fallback_steps,64000000)?,work:limit("aggregatePrimitiveWork",fallback_work,2000000000)?,used_steps:0,used_work:0,charged_steps:0,charged_work:0})
 }
 pub(crate) fn remaining(&self)->(u64,u64){(self.steps-self.charged_steps,self.work-self.charged_work)}
 pub(crate) fn receipt(&self)->Value{json!({"actualNativeSteps":self.used_steps,"actualNativePrimitiveWork":self.used_work,"chargedNativeSteps":self.charged_steps,"chargedNativePrimitiveWork":self.charged_work,"aggregateStepLimit":self.steps,"aggregatePrimitiveWorkLimit":self.work,"scope":"all original continuation calls; failed indivisible attempts conservatively charged, compiler overhead not counted as VM steps"})}
 pub(crate) fn run(&mut self,source:&Value,input:&Value,per:&Value,cancel:&AtomicBool,executor:&mut dyn Executor)->Result<Value,String>{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: source execution".into());}
  let (s,w)=self.remaining();if s==0||w==0{return Err("E_RESOURCE: aggregate native source execution allowance exhausted".into());}
  let mut g=per.clone();g["steps"]=json!(s.min(n(per,"steps")?));g["primitiveWork"]=json!(w.min(n(per,"primitiveWork")?));
  let r=executor.execute(source,input,&g,cancel)?;let raw=&r["receipt"];let a=n(raw,"totalSteps")?;let b=n(raw,"totalNativeWork")?;let cs=n(raw,"controlChargedSteps")?;let cw=n(raw,"controlChargedNativeWork")?;
  if cs<a||cw<b||cs>n(&g,"steps")?||cw>n(&g,"primitiveWork")?{return Err("E_EVIDENCE: original computation outside issued aggregate grant".into());}
  self.used_steps+=a;self.used_work+=b;self.charged_steps+=cs;self.charged_work+=cw;Ok(r)
 }
}

#[cfg(test)] mod aggregate_admission {
 use super::*;
 #[test] fn primitive_allowance_is_not_multiplied_by_completed_steps(){
  let p=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":{"op":"map","value":{"op":"input","path":"/a"},"itemName":"v","body":{"op":"integer","operator":"add","args":[{"op":"var","name":"v"},{"op":"const","value":1}]}}});
  let input=json!({"a":(0..60).collect::<Vec<i64>>()});let cancel=AtomicBool::new(false);
  for limit in [128,6000]{
   let cap=json!({"steps":2000,"primitiveWork":limit,"memoryBytes":64u64<<20});let mut state=Value::Null;
   loop{match slice(&p,&input,&cap,20000,&mut state,&cancel){
    Ok((Slice::Finished(output),_))=>{assert_eq!(limit,6000);assert_eq!(output["result"],json!((1..61).collect::<Vec<i64>>()));assert_eq!(output["receipt"]["totalNativeWork"],2700);break;},
    Ok((Slice::Yield(_),charge))=>{assert!(charge>0);assert!(state["work"].as_u64().unwrap()<=limit);},
    Ok((Slice::Blocked(e),_))=>panic!("unexpected source blocker: {e}"),
    Err(e)=>{assert_eq!(limit,128);assert!(e.contains("aggregate"));assert_eq!(state["work"],128);break}
   }}
  }
 }
}
