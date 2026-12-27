//! Native whole-function abstract semantics over exact original AArch64
//! words and measured direct control-flow boundaries. The same abstract
//! transfer operations are applied across every reachable block; joins
//! preserve only facts common to all admitted predecessor paths. This
//! recovers local frame dataflow and loop-stable roles without executing
//! unknown binaries or pretending to retrieve arbitrary external memory.
use super::{Abstract,is_direct,offset,sign};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};

const MAX_BLOCKS:usize=2048;
const MAX_FRAME_CELLS:usize=256;
const MAX_DISTANCE:i64=1<<20;
#[derive(Clone,Debug,PartialEq,Eq)]
struct State{regs:[Abstract;32],local:BTreeMap<(i64,u8),Abstract>,unrepresented:bool}
impl State{
 fn entry()->Self{let mut regs=[Abstract::Unknown;32];for i in 0..8{regs[i]=Abstract::Entry(i as u8,0);}regs[31]=Abstract::Entry(31,0);Self{regs,local:BTreeMap::new(),unrepresented:false}}
 fn join(&mut self,other:&Self)->bool{let mut changed=false;for i in 0..32{if self.regs[i]!=other.regs[i]&&self.regs[i]!=Abstract::Unknown{self.regs[i]=Abstract::Unknown;changed=true;}}
  let old=self.local.len();self.local.retain(|k,v|other.local.get(k)==Some(v));changed|=old!=self.local.len();if other.unrepresented&&!self.unrepresented{self.unrepresented=true;changed=true;}changed
 }
 fn data(&self,r:usize)->Abstract{if r==31{Abstract::Literal(0)}else{self.regs[r]}}
 fn write(&mut self,r:usize,value:Abstract){if r<31{self.regs[r]=value;}}
 fn clobber(&mut self){self.regs.fill(Abstract::Unknown);self.local.clear();self.unrepresented=true;}
 fn local_address(&self,base:Abstract,width:u8)->Option<i64>{
  let (Abstract::Entry(31,offset),Abstract::Entry(31,sp))=(base,self.regs[31])else{return None;};let end=offset.checked_add(width as i64)?;
  (sp<=offset&&end<=0&&offset>=-MAX_DISTANCE&&width>0&&offset.rem_euclid(width as i64)==0).then_some(offset)
 }
 fn store(&mut self,base:Abstract,width:u8,value:Abstract)->bool{
  let Some(at)=self.local_address(base,width)else{self.local.clear();return false;};
  let end=at+width as i64;self.local.retain(|(old,w),_|*old+*w as i64<=at||end<=*old);
  if self.local.len()>=MAX_FRAME_CELLS{self.local.clear();return false;}
  let value=truncate(value,width);if value!=Abstract::Unknown{self.local.insert((at,width),value);}true
 }
 fn load(&self,base:Abstract,width:u8)->(Abstract,bool){let Some(at)=self.local_address(base,width)else{return(Abstract::Unknown,false);};(self.local.get(&(at,width)).copied().unwrap_or(Abstract::Unknown),true)}
 fn adjust_base(&mut self,r:usize,value:Abstract){self.regs[r]=value;if r==31{if let Abstract::Entry(31,sp)=value{self.local.retain(|(at,w),_|sp<=*at&&*at+*w as i64<=0);}else{self.local.clear();}}}
}
fn truncate(v:Abstract,width:u8)->Abstract{if width>=8{return v;}match v{Abstract::Literal(n)=>Abstract::Literal(n&((1u64<<(width as u32*8))-1)),_=>Abstract::Unknown}}
fn view_regs(s:&State)->Vec<Value>{s.regs.iter().map(|r|r.view()).collect()}
fn event(pc:u64,source:usize,w:u32,kind:&str)->Value{json!({"address":pc,"sourceOffset":source,"instructionWord":w,"kind":kind})}
fn local_event(events:&mut Option<&mut Vec<Value>>,cap:usize,event:Value){if let Some(rows)=events.as_deref_mut(){if rows.len()<cap{rows.push(event);}}}
fn transfer(words:&[u32],address:u64,start:usize,first:u64,last:u64,mut state:State,events:Option<&mut Vec<Value>>,cap:usize,work:&mut usize,max_work:usize,c:&AtomicBool)->Result<Option<State>,String>{
 let mut events=events;
 for pc in (first..last).step_by(4){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native binary fixed-point semantics".into());}if *work>=max_work{return Ok(None);}*work+=1;
  let i=((pc-address)/4)as usize;let w=*words.get(i).ok_or("E_INTEGRITY: exact original block range")?;let source=start+i*4;let rd=(w&31)as usize;let rn=((w>>5)&31)as usize;
  if w==0xd503201f{continue;}
  // Exact named source calls may observe or change memory. A local
  // analysis has not proved their ABI compliance or body effect.
  if let Some((kind,delta,_))=is_direct(w){
   if kind=="call"{local_event(&mut events,cap,json!({"address":pc,"sourceOffset":source,"instructionWord":w,"kind":"direct-call-entry-role","targetAddress":offset(pc,delta),"argumentPreState":state.regs[..8].iter().map(|v|v.view()).collect::<Vec<_>>(),"sourceMemoryEffectUnresolved":true}));state.clobber();}
   continue;
  }
  if w&0xfffffc1f==0xd65f0000{local_event(&mut events,cap,json!({"address":pc,"sourceOffset":source,"instructionWord":w,"kind":"conditional-return-role","returnRegisterHypothesis":state.regs[0].view(),"localFrameRestored":state.regs[31]==Abstract::Entry(31,0),"unrepresentedPathEffects":state.unrepresented}));continue;}
  if matches!(w&0xfffffc1f,0xd61f0000|0xd63f0000){state.clobber();continue;}
  // PC-relative address materialization.
  if w&0x1f000000==0x10000000{let imm=sign(((w>>5)&0x7ffff)<<2|((w>>29)&3),21);let page=w&0x80000000!=0;let a=offset(if page{pc&!4095}else{pc},if page{imm*4096}else{imm});state.write(rd,a.map(Abstract::Address).unwrap_or(Abstract::Unknown));continue;}
  // 64-bit ADD/SUB immediate (including the original SP/frame move).
  if w&0x9f000000==0x91000000&&w&0x20000000==0{let mut d=((w>>10)&0xfff)as i64;if w&0x00400000!=0{d*=4096;}if w&0x40000000!=0{d=-d;}let value=state.regs[rn].offset(d);state.adjust_base(rd,value);continue;}
  // Exact 32-bit unsigned bit pattern arithmetic when both values are
  // actually determined; an unknown bound/literal remains unknown.
  if w&0x9f800000==0x11000000&&w&0x20000000==0{if rn==31||rd==31{state.clobber();continue;}let mut n=((w>>10)&0xfff)as u32;if w&0x00400000!=0{n <<=12;}let v=match state.regs[rn]{Abstract::Literal(x)=>Abstract::Literal((if w&0x40000000!=0{(x as u32).wrapping_sub(n)}else{(x as u32).wrapping_add(n)})as u64),_=>Abstract::Unknown};state.write(rd,v);continue;}
  // 64-bit move-wide literal and preserved bits.
  if w&0xff800000==0xd2800000||w&0xff800000==0xf2800000{let shift=((w>>21)&3)*16;let value=(((w>>5)&0xffff)as u64)<<shift;let v=if w&0xff800000==0xd2800000{Abstract::Literal(value)}else if let Abstract::Literal(prior)=state.data(rd){Abstract::Literal((prior&!(0xffffu64<<shift))|value)}else{Abstract::Unknown};state.write(rd,v);continue;}
  if w&0xffe0ffe0==0xaa0003e0{let src=((w>>16)&31)as usize;state.write(rd,state.data(src));continue;}
  // Exact 32-bit architectural move: keep known low bit patterns only.
  if w&0xffe0ffe0==0x2a0003e0{let src=((w>>16)&31)as usize;state.write(rd,truncate(state.data(src),4));continue;}
  // Unsigned scalar memory offset. Local frame cells are tracked only
  // when the actual effective address proves to be within the currently
  // allocated frame. Nonlocal memory is deliberately unresolved.
  if w&0x3b000000==0x39000000&&((w>>22)&3)<=1&&w&0x04000000==0{let width=1u8<<((w>>30)&3);let d=(((w>>10)&0xfff)as u64*width as u64)as i64;let base=state.regs[rn].offset(d);let load=w&0x00400000!=0;
   let(mut row,value,local)=if load{let (v,local)=state.load(base,width);state.write(rd,v);(event(pc,source,w,"scalar-memory-read"),v,local)}else{let v=state.data(rd);let local=state.store(base,width,v);(event(pc,source,w,"scalar-memory-write"),truncate(v,width),local)};
   row["actualLocalFrameAddressProved"]=json!(local);row["effectiveAddressHypothesis"]=base.view();row["conditionalValueRole"]=value.view();row["widthBytes"]=json!(width);local_event(&mut events,cap,row);continue;
  }
  // Scalar register pair offset/pre-index/post-index, including normal
  // original frame prologue/epilogue. Other SIMD, signed-extension and
  // non-temporal forms are not assumed.
  if w&0x3a000000==0x28000000&&w&0x04000000==0{let opc=(w>>30)&3;let mode=(w>>23)&3;if !matches!(opc,0|2)||mode==0{state.clobber();continue;}
   let width=if opc==2{8}else{4};let d=sign((w>>15)&127,7)*width as i64;let rt2=((w>>10)&31)as usize;let load=w&0x00400000!=0;
   if mode!=2&&rn!=31&&(rn==rd||rn==rt2){state.clobber();continue;}
   let before=state.regs[rn];let base=if mode==1{before}else{before.offset(d)};if mode==3{state.adjust_base(rn,base);}
   let next=base.offset(width as i64);let (a,b,local_a,local_b)=if load{let(a,la)=state.load(base,width);let(b,lb)=state.load(next,width);state.write(rd,a);state.write(rt2,b);(a,b,la,lb)}else{let a=state.data(rd);let b=state.data(rt2);let la=state.store(base,width,a);let lb=state.store(next,width,b);(truncate(a,width),truncate(b,width),la,lb)};
   if mode==1{state.adjust_base(rn,before.offset(d));}
   local_event(&mut events,cap,json!({"address":pc,"sourceOffset":source,"instructionWord":w,"kind":if load{"paired-memory-read"}else{"paired-memory-write"},"actualLocalFrameAddressesProved":[local_a,local_b],"effectiveAddressHypotheses":[base.view(),next.view()],"conditionalValueRoles":[a.view(),b.view()],"widthBytes":width}));continue;
  }
  // Unrepresented original instructions are not presumed harmless.
  // Widen the state instead of manufacturing continuity across them.
  state.clobber();
 }
 Ok(Some(state))
}
pub(super) fn analyze(words:&[u32],address:u64,start:usize,blocks:&[Value],all_blocks:bool,budget:&mut usize,c:&AtomicBool)->Result<Value,String>{
 if !all_blocks||blocks.is_empty()||blocks.len()>MAX_BLOCKS||*budget<16{return Ok(json!({"state":"source-flow-scope-unresolved","allOriginalBlocksAdmitted":all_blocks,"dynamicExecutionEstablished":false}));}
 let mut map=BTreeMap::<u64,usize>::new();for(i,b)in blocks.iter().enumerate(){let at=b["start"].as_u64().ok_or("E_INTEGRITY: original flow block start")?;map.insert(at,i);}
 let Some(&entry)=map.get(&address)else{return Err("E_INTEGRITY: declared original function entry block".into())};
 let max_work=words.len().saturating_mul(16).min((*budget).saturating_mul(32)).min(200000).max(words.len().min(4096));let mut work=0usize;let mut states=vec![None::<State>;blocks.len()];states[entry]=Some(State::entry());let mut pending=VecDeque::from([entry]);let mut queued=BTreeSet::from([entry]);let mut exits=BTreeMap::<usize,State>::new();let mut complete=true;let mut merges=0usize;
 while let Some(i)=pending.pop_front(){queued.remove(&i);let b=&blocks[i];let first=b["start"].as_u64().unwrap();let last=b["endExclusive"].as_u64().ok_or("E_INTEGRITY: block end")?;
  let Some(s)=transfer(words,address,start,first,last,states[i].as_ref().unwrap().clone(),None,0,&mut work,max_work,c)?else{complete=false;break;};exits.insert(i,s.clone());
  for next in b["directSuccessors"].as_array().into_iter().flatten().filter_map(Value::as_u64){let Some(&j)=map.get(&next)else{complete=false;continue;};let changed=if let Some(prior)=states[j].as_mut(){let v=prior.join(&s);if v{merges+=1;}v}else{states[j]=Some(s.clone());true};if changed&&queued.insert(j){pending.push_back(j);}}
 }
 let fixed_point_complete=complete;let mut observations=vec![];let mut entries=vec![];let mut returns=vec![];let mut control_unknown=false;let mut return_paths_exact=true;let mut terminal_unknown=false;
 // Summarize every reached terminal block from stabilized states, not
 // from the bounded reported observation sample. A path with an unknown
 // control target or unsupported effect cannot establish agreement.
 for(i,b)in blocks.iter().enumerate(){if states[i].is_none(){continue;}let kind=b["unresolvedOrExternalTransfer"]["kind"].as_str().unwrap_or("");let has_successors=b["directSuccessors"].as_array().is_some_and(|v|!v.is_empty());
  if matches!(kind,"indirect-branch"|"branch-outside-declared-range"|"indirect-call"){control_unknown=true;}
  if !has_successors&&kind!="return"{terminal_unknown=true;}
  if kind=="return"{if let Some(out)=exits.get(&i){returns.push(out.regs[0].view());return_paths_exact&=!out.unrepresented;}else{return_paths_exact=false;}}
 }
 let cap=(*budget).min(512);let evidence_work=max_work.saturating_add(words.len()).min(240000);
 // Report only stabilized incoming facts. A resource interruption keeps
 // the candidate partial and does not assert unresolved paths impossible.
 for(i,b) in blocks.iter().enumerate(){let Some(state)=states[i].as_ref()else{continue;};if entries.len()+observations.len()>=cap{break;}
  let first=b["start"].as_u64().unwrap();let last=b["endExclusive"].as_u64().unwrap();let kind=b["unresolvedOrExternalTransfer"]["kind"].as_str().unwrap_or("");
  if matches!(kind,"indirect-branch"|"branch-outside-declared-range"|"indirect-call"){control_unknown=true;}
  entries.push(json!({"originalBlockAddress":first,"actualIncomingAbstractRegisterRoles":view_regs(state),"localFrameCellCount":state.local.len(),"unrepresentedPredecessorEffects":state.unrepresented}));
  if fixed_point_complete&&transfer(words,address,start,first,last,state.clone(),Some(&mut observations),cap.saturating_sub(entries.len()),&mut work,evidence_work,c)?.is_none(){complete=false;break;}
 }
 let reached=states.iter().filter(|s|s.is_some()).count();let local_events=observations.iter().filter(|r|r["actualLocalFrameAddressProved"]==true||r["actualLocalFrameAddressesProved"].as_array().is_some_and(|a|a.iter().any(|v|*v==true))).count();
 let return_agreement=fixed_point_complete&&exits.len()==reached&&!control_unknown&&!terminal_unknown&&return_paths_exact&&!returns.is_empty()&&returns.iter().all(|v|v==&returns[0]&&v["kind"]!="unresolved");
 let consumed=(entries.len()+observations.len()).min(*budget);*budget-=consumed;
 Ok(json!({"schema":"asterion.control.native-binary-fixed-point-flow/1","state":if fixed_point_complete{"source-fixed-point-complete"}else{"source-bounded-partial"},"actualReachableOriginalBlocksAnalyzed":reached,"actualAbstractTransferSteps":work,"actualIncomingStateWidenings":merges,"actualLocalFrameEventWitnesses":local_events,"actualOriginalBlockPreStates":entries,"actualOriginalOperationEvidence":observations,"conditionalObservedReturnRoleAgreement":if return_agreement{Some(returns[0].clone())}else{None},"unresolvedControlTargets":control_unknown,"allOriginalBlockPathsRepresented":fixed_point_complete&&!control_unknown&&!terminal_unknown,"boundedObservationSampleComplete":complete&&entries.len()==reached,"returnAgreementDoesNotEstablishTermination":true,"dynamicExecutionEstablished":false,"decompiledSemanticsEstablished":false,"sourceHypothesesNotWorldObservation":true}))
}
