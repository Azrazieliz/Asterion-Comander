//! Source-grounded structural understanding of ordinary AArch64 ELF functions.
//! Decodes only explicitly represented instruction classes. Symbolic values
//! describe observed straight-line paths, not recovered source, runtime effects,
//! resolved dynamic dispatch, or behavioral equivalence.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
#[path="binary_flow/fixed_point.rs"] mod fixed_point;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Abstract { Unknown, Entry(u8,i64), Literal(u64), Address(u64) }
impl Abstract{
 fn view(self)->Value{match self{Self::Unknown=>json!({"kind":"unresolved"}),Self::Entry(reg,offset)=>json!({"kind":"entry-register-plus-constant","register":reg,"offset":offset}),Self::Literal(v)=>json!({"kind":"literal","value":v}),Self::Address(v)=>json!({"kind":"pc-relative-address","virtualAddress":v})}}
 fn offset(self,delta:i64)->Self{match self{Self::Entry(r,n)=>n.checked_add(delta).map(|v|Self::Entry(r,v)).unwrap_or(Self::Unknown),Self::Literal(v)=>v.checked_add_signed(delta).map(Self::Literal).unwrap_or(Self::Unknown),Self::Address(v)=>v.checked_add_signed(delta).map(Self::Address).unwrap_or(Self::Unknown),Self::Unknown=>Self::Unknown}}
}
fn sign(v:u32,bits:u32)->i64{((v as i64)<<(64-bits))>>(64-bits)}
fn reset(regs:&mut[Abstract;32]){regs.fill(Abstract::Unknown)}
fn offset(pc:u64,delta:i64)->Option<u64>{pc.checked_add_signed(delta)}
fn is_direct(w:u32)->Option<(&'static str,i64,bool)>{
 if w&0xfc000000==0x94000000{Some(("call",sign(w&0x3ffffff,26)*4,true))}
 else if w&0xfc000000==0x14000000{Some(("branch",sign(w&0x3ffffff,26)*4,false))}
 else if w&0xff000010==0x54000000||w&0x7e000000==0x34000000{Some(("conditional",sign((w>>5)&0x7ffff,19)*4,true))}
 else if w&0x7e000000==0x36000000{Some(("conditional-bit",sign((w>>5)&0x3fff,14)*4,true))}
 else{None}
}
fn event(pc:u64,source:usize,w:u32,kind:&str)->Value{json!({"address":pc,"sourceOffset":source,"instructionWord":w,"kind":kind})}
pub(super) fn symbol_index(symbols:&[Value])->BTreeMap<u64,BTreeSet<String>>{
 let mut index=BTreeMap::<u64,BTreeSet<String>>::new();
 for s in symbols{if s["sectionIndex"].as_u64().unwrap_or(0)!=0{if let(Some(address),Some(name))=(s["virtualAddress"].as_u64(),s["name"].as_str()){index.entry(address).or_default().insert(name.to_owned());}}}index
}
fn unique_symbol(index:&BTreeMap<u64,BTreeSet<String>>,at:u64)->Value{
 if let Some(names)=index.get(&at){if names.len()==1{return json!(names.first());}return json!({"candidateSymbolNames":names,"uniqueSymbolEstablished":false});}Value::Null
}
pub(super) fn function(words:&[u32],address:u64,start:usize,symbols:&BTreeMap<u64,BTreeSet<String>>,event_budget:&mut usize,c:&AtomicBool)->Result<Value,String>{
 let n=words.len();let end=address.checked_add((n as u64)*4).ok_or("E_BINARY_FLOW: address overflow")?;
 let mut leaders=BTreeSet::from([address]);
 for(i,&w)in words.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: binary control projection".into());}let pc=address+(i as u64)*4;
  if let Some((kind,delta,_))=is_direct(w){
   if kind!="call"{if let Some(t)=offset(pc,delta).filter(|v|*v>=address&&*v<end){leaders.insert(t);}}
   if pc+4<end{leaders.insert(pc+4);}
  }else if matches!(w&0xfffffc1f,0xd61f0000|0xd63f0000|0xd65f0000)&&pc+4<end{leaders.insert(pc+4);}
 }
 let mut blocks=vec![];let starts=leaders.iter().copied().collect::<Vec<_>>();let block_limit=starts.len().min(*event_budget/2);
 for(i,&first)in starts.iter().enumerate(){
  let last=starts.get(i+1).copied().unwrap_or(end);if last<=first{continue;}
  let w=words[((last-address)/4-1)as usize];let pc=last-4;
  let mut successors=vec![];let mut external=Value::Null;
  if let Some((kind,d,fall))=is_direct(w){
   let target=offset(pc,d);
   if kind=="call"{external=json!({"kind":"direct-call","target":target,"symbol":target.map(|x|unique_symbol(symbols,x))});}
   else if let Some(t)=target{if leaders.contains(&t){successors.push(t);}else{external=json!({"kind":"branch-outside-declared-range","target":t});}}
   if fall&&last<end{successors.push(last);}
  }else{match w&0xfffffc1f{
   0xd61f0000=>external=json!({"kind":"indirect-branch","target":null}),
   0xd63f0000=>{external=json!({"kind":"indirect-call","target":null});if last<end{successors.push(last);}},
   0xd65f0000=>external=json!({"kind":"return"}),_=>{if last<end{successors.push(last);}}
  }}
  successors.sort_unstable();successors.dedup();
  if blocks.len()<block_limit{blocks.push(json!({"start":first,"endExclusive":last,"directSuccessors":successors,"unresolvedOrExternalTransfer":external}));*event_budget-=1;}
 }
 let mut regs=[Abstract::Unknown;32];for r in 0..8{regs[r]=Abstract::Entry(r as u8,0);}
 regs[31]=Abstract::Entry(31,0);
 let mut evidence=vec![];let mut unsupported=0usize;let mut supported=0usize;let mut reads=0usize;let mut writes=0usize;let mut calls=0usize;let mut loops=0usize;
 let initial_linear_budget=*event_budget/3;let mut linear_budget=initial_linear_budget;let push=|rows:&mut Vec<Value>,budget:&mut usize,v:Value|{if *budget>0{rows.push(v);*budget-=1;}};
 for (i,&w) in words.iter().enumerate(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: binary dataflow projection".into());}
  let pc=address+(i as u64)*4;let source=start+i*4;
  if i>0&&leaders.contains(&pc){reset(&mut regs);}
  let rd=(w&31)as usize;let rn=((w>>5)&31)as usize;
  // ADR/ADRP use exact signed PC-relative immediate. Do not treat the
  // resulting address as a dereferenced object or inferred string.
  if w&0x1f000000==0x10000000{
   let imm=sign(((w>>5)&0x7ffff)<<2|((w>>29)&3),21);
   let page=w&0x80000000!=0;
   let a=offset(if page{pc&!4095}else{pc},if page{imm*4096}else{imm});
   if rd<31{regs[rd]=a.map(Abstract::Address).unwrap_or(Abstract::Unknown);}
   let mut row=event(pc,source,w,"address-materialization");row["targetRegister"]=json!(rd);row["computedAddress"]=json!(a);push(&mut evidence,&mut linear_budget,row);supported+=1;continue;
  }
  // 64-bit ADD/SUB immediate, excluding flag-setting and SP/ZR ambiguity
  // at destination. A preserved entry register remains symbolic.
  if w&0x9f000000==0x91000000&&w&0x20000000==0{
   let mut delta=((w>>10)&0xfff)as i64;if w&0x00400000!=0{delta*=4096;}if w&0x40000000!=0{delta=-delta;}
   if rd<31{regs[rd]=regs[rn].offset(delta);}else{regs[31]=regs[rn].offset(delta);}
   let mut row=event(pc,source,w,"immediate-register-arithmetic");row["targetRegister"]=json!(rd);row["sourceRegister"]=json!(rn);row["constantDelta"]=json!(delta);row["straightLineValue"]=regs[rd].view();push(&mut evidence,&mut linear_budget,row);supported+=1;continue;
  }
  if w&0xff800000==0xd2800000||w&0xff800000==0xf2800000{
   let shift=((w>>21)&3)*16;let value=(((w>>5)&0xffff)as u64)<<shift;
   if rd<31{regs[rd]=if w&0xff800000==0xd2800000{Abstract::Literal(value)}else if let Abstract::Literal(prior)=regs[rd]{Abstract::Literal((prior&!(0xffffu64<<shift))|value)}else{Abstract::Unknown};}
   let mut row=event(pc,source,w,"wide-immediate-register");row["register"]=json!(rd);row["straightLineValue"]=regs[rd].view();push(&mut evidence,&mut linear_budget,row);supported+=1;continue;
  }
  if w&0xffe0ffe0==0xaa0003e0{
   let src=((w>>16)&31)as usize;if rd<31{regs[rd]=if src==31{Abstract::Literal(0)}else{regs[src]};}supported+=1;continue;
  }
  // Ordinary scalar unsigned-offset LDR/STR. Other encodings (SIMD,
  // atomics, pre/post-index and signed extension) are not inferred.
  if w&0x3b000000==0x39000000&&((w>>22)&3)<=1&&w&0x04000000==0{
   let bytes=1u64<<((w>>30)&3);let delta=(((w>>10)&0xfff)as u64*bytes)as i64;
   let reference=regs[rn].offset(delta);let load=w&0x00400000!=0;
   let mut row=event(pc,source,w,if load{"scalar-memory-read"}else{"scalar-memory-write"});row["baseRegister"]=json!(rn);row["register"]=json!(rd);row["widthBytes"]=json!(bytes);row["addressHypothesis"]=reference.view();
   if load{reads+=1;if rd<31{regs[rd]=Abstract::Unknown;}}else{writes+=1;row["storedValueHypothesis"]=regs[rd].view();}
   push(&mut evidence,&mut linear_budget,row);supported+=1;continue;
  }
  if let Some((kind,delta,fall))=is_direct(w){
   let target=offset(pc,delta);let mut row=event(pc,source,w,kind);row["targetAddress"]=json!(target);row["targetSymbol"]=target.map(|t|unique_symbol(symbols,t)).unwrap_or(Value::Null);row["fallthroughPossible"]=json!(fall);
   if kind=="call"{calls+=1;row["argumentHypotheses"]=json!((0..8).map(|r|regs[r].view()).collect::<Vec<_>>());}
   else if target.is_some_and(|t|t>=address&&t<=pc){loops+=1;}
   if w&0x7e000000==0x34000000||w&0x7e000000==0x36000000{row["testedRegisterHypothesis"]=regs[rd].view();}
   push(&mut evidence,&mut linear_budget,row);reset(&mut regs);supported+=1;continue;
  }
  if matches!(w&0xfffffc1f,0xd61f0000|0xd63f0000|0xd65f0000){
   let mut row=event(pc,source,w,if w&0xfffffc1f==0xd65f0000{"return"}else{"indirect-transfer"});
   row["targetRegisterHypothesis"]=regs[rn].view();
   if w&0xfffffc1f==0xd65f0000{row["returnRegisterHypothesis"]=regs[0].view();}
   push(&mut evidence,&mut linear_budget,row);reset(&mut regs);supported+=1;continue;
  }
  // Unknown instructions may alter any tracked value. Never carry an
  // invented decompilation across SIMD, flags, stack or unsupported opcodes.
  unsupported+=1;reset(&mut regs);
 }
 *event_budget=event_budget.saturating_sub(initial_linear_budget.saturating_sub(linear_budget));
 let mut wordbytes=Vec::with_capacity(n*4);for &word in words{wordbytes.extend(word.to_le_bytes());}
 let fixed=if !words.is_empty(){fixed_point::analyze(words,address,start,&blocks,starts.len()<=block_limit,event_budget,c)?}else{json!({"state":"single-block-scalar-source-path","additionalFixedPointRequired":false})};
 Ok(json!({"schema":"asterion.control.aarch64-source-structural-flow/1","originalInstructionWordSha256":crate::voice::scorer::sha256(&wordbytes),"declaredFunctionWordsVisited":n,
  "representedInstructions":supported,"unrepresentedInstructions":unsupported,"allStaticBlockBoundariesRepresented":starts.len()<=block_limit,"sourceEvidenceBudgetExhausted":*event_budget==0||linear_budget==0,"actualStructuredFlowResourceAllocation":{"admittedOriginalBlockCount":blocks.len(),"actualStraightLineEvidenceGrant":initial_linear_budget,"actualStraightLineEvidenceUsed":initial_linear_budget-linear_budget},
  "basicBlocks":blocks,"sourceLinkedEvidence":evidence,"observedScalarReads":reads,"observedScalarWrites":writes,"observedDirectCalls":calls,
  "observedBackwardBranches":loops,"actualWholeFunctionAbstractFixedPoint":fixed,"abstractValueScope":"exact decoded straight-line and conditional merged fixed-point path roles; unsupported effects unresolved",
  "dynamicExecutionEstablished":false,"decompiledSemanticsEstablished":false}))
}
