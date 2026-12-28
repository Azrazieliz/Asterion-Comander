//! Static original DEX method semantics. Decode actual control flow,
//! propagate finite register provenance through joins/loops and retain reads,
//! writes, calls, exceptional paths and return relationships. This is a
//! partial semantic abstraction, not original code recovery or execution.
use super::*;
use std::collections::VecDeque;
#[path="dex_pure_mechanism.rs"] mod dex_pure_mechanism;
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
enum Origin{Receiver,Parameter(usize),Literal32(i32),Literal64(i64),StringReference(u32),TypeReference(u32),Allocation(usize),FieldRead(usize,u32),ArrayRead(usize),CallResult(usize,u32),Calculation(usize,u8),Exception(usize)}
impl Origin{fn row(&self)->Value{match self{
 Self::Receiver=>json!({"kind":"original-receiver"}),Self::Parameter(i)=>json!({"kind":"original-formal-parameter","parameterIndex":i}),Self::Literal32(v)=>json!({"kind":"exact-word32-pattern","signedInterpretation":v}),Self::Literal64(v)=>json!({"kind":"exact-word64-pattern","signedInterpretation":v}),Self::StringReference(i)=>json!({"kind":"original-string-table-reference","index":i}),Self::TypeReference(i)=>json!({"kind":"original-type-table-reference","index":i}),Self::Allocation(at)=>json!({"kind":"original-allocation-site","codeUnit":at}),Self::FieldRead(at,i)=>json!({"kind":"original-field-read-result","codeUnit":at,"fieldIndex":i}),Self::ArrayRead(at)=>json!({"kind":"original-array-read-result","codeUnit":at}),Self::CallResult(at,i)=>json!({"kind":"original-call-result","codeUnit":at,"methodIndex":i}),Self::Calculation(at,op)=>json!({"kind":"original-calculation","codeUnit":at,"opcode":op}),Self::Exception(at)=>json!({"kind":"original-exception-handler-value","codeUnit":at}),
 }}}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
struct Abstract{origins:BTreeSet<Origin>,dependencies:BTreeSet<Origin>,unknown:bool}
impl Abstract{
 fn unknown()->Self{Self{unknown:true,..Self::default()}}
 fn exact(o:Origin)->Self{Self{origins:BTreeSet::from([o.clone()]),dependencies:BTreeSet::from([o]),unknown:false}}
 fn derived(o:Origin,operands:&[Self])->Self{let mut result=Self::exact(o);result.dependencies.clear();for v in operands{result.dependencies.extend(v.dependencies.iter().cloned());result.unknown|=v.unknown;}result}
 fn join(&mut self,other:&Self){self.origins.extend(other.origins.iter().cloned());self.dependencies.extend(other.dependencies.iter().cloned());self.unknown|=other.unknown;}
 fn view(&self)->Value{json!({"actualOriginAlternatives":self.origins.iter().map(Origin::row).collect::<Vec<_>>(),"actualTransitiveDependencyAlternatives":self.dependencies.iter().map(Origin::row).collect::<Vec<_>>(),"containsUnknownAlternative":self.unknown,"exactRuntimeValueEstablished":false})}
 fn work(&self)->usize{self.origins.len()+self.dependencies.len()+1}
 fn identity(&self)->Option<Origin>{if self.unknown||self.origins.len()!=1{return None;}match self.origins.first()?{x@ (Origin::Receiver|Origin::Parameter(_)|Origin::Allocation(_))=>Some(x.clone()),_=>None}}
}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
enum Location{Static(u32),Instance(Origin,u32)}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
struct Frame{registers:BTreeMap<u16,Abstract>,known_fields:BTreeMap<Location,Abstract>,pending:Option<Abstract>,unknown_effect:bool}
impl Frame{
 fn get(&self,r:u16)->Abstract{self.registers.get(&r).cloned().unwrap_or_else(Abstract::unknown)}
 fn set(&mut self,r:u16,v:Abstract,wide:bool,registers:usize){if r as usize>=registers{return;}self.registers.insert(r,v.clone());if wide&&r.checked_add(1).is_some_and(|x|(x as usize)<registers){self.registers.insert(r+1,v);}}
 fn forget(&mut self){self.registers.clear();self.known_fields.clear();self.pending=None;self.unknown_effect=true;}
 fn join(&mut self,z:&Frame){let keys=self.registers.keys().chain(z.registers.keys()).copied().collect::<BTreeSet<_>>();for k in keys{let mut v=self.get(k);v.join(&z.get(k));self.registers.insert(k,v);}self.known_fields.retain(|k,v|{if let Some(other)=z.known_fields.get(k){v.join(other);true}else{false}});self.pending=match(&self.pending,&z.pending){(Some(a),Some(b))=>{let mut a=a.clone();a.join(b);Some(a)},_=>None};self.unknown_effect|=z.unknown_effect;}
 fn work(&self)->usize{self.registers.values().chain(self.known_fields.values()).map(Abstract::work).sum::<usize>().saturating_add(1)}
}
pub(super) struct Grant{work:usize,bytes:usize,methods:usize,omitted:usize}
impl Grant{pub(super) fn new(grant:&Value)->Self{Self{work:grant["work"].as_u64().and_then(|n|usize::try_from(n).ok()).unwrap_or(450_000),bytes:grant["memoryBytes"].as_u64().and_then(|n|usize::try_from(n/3).ok()).unwrap_or(12<<20),methods:0,omitted:0}}
 pub(super) fn available(&self)->bool{self.work>0&&self.bytes>0}
 pub(super) fn omit(&mut self){self.omitted+=1;}
 fn spend(&mut self,n:usize)->bool{if n>self.work{self.work=0;false}else{self.work-=n;true}}
 fn retain(&mut self,r:&Value)->bool{let bytes=r.to_string().len();if bytes>self.bytes{self.bytes=0;false}else{self.bytes-=bytes;true}}
 pub(super) fn report(&self)->Value{json!({"actualAnalyzedMethodCount":self.methods,"actualOmittedOrUnresolvedMethodCount":self.omitted,"remainingAbstractWork":self.work,"remainingRetainedEvidenceBytes":self.bytes,"actualMethodGraphCoverageCompleteWithinGrant":self.omitted==0})}
}
#[derive(Clone)]struct Instruction{at:usize,width:usize,op:u8,normal:Vec<usize>,exceptional:Vec<usize>,unresolved:bool}
fn signed32(lo:u16,hi:u16)->i32{(u32::from(lo)|(u32::from(hi)<<16))as i32}
fn dest(at:usize,d:i64,n:usize)->Option<usize>{at.checked_add_signed(isize::try_from(d).ok()?).filter(|v|*v<n)}
fn sleb(b:&[u8],p:&mut usize)->Result<i32,String>{let mut a=0u32;for i in 0..5{let v=span(b,*p,1)?[0];*p=add(*p,1)?;let shift=i*7;if i==4&&(v&0x70)!=0&&(v&0x70)!=0x70{return Err("E_DEX: oversized signed handler count".into());}a|=((v&127)as u32)<<shift;if v&128==0{let used=shift+7;if used<32&&v&64!=0{a|=u32::MAX<<used;}return Ok(a as i32);}}Err("E_DEX: unterminated signed handler count".into())}
fn exceptions(b:&[u8],off:usize,n:usize,tries:usize)->Result<Vec<(usize,usize,Vec<usize>)>,String>{
 if tries==0{return Ok(vec![]);}let start=add(off+16,mul(n+(n%2),2)?)?;let handler_start=add(start,mul(tries,8)?)?;let mut pos=handler_start;let count=uleb(b,&mut pos)? as usize;if count>MAX_NAMES{return Err("E_RESOURCE: original DEX catch handler extent".into());}
 let mut targets=BTreeMap::new();for _ in 0..count{let offset=pos-handler_start;let size=sleb(b,&mut pos)?;let k=size.unsigned_abs()as usize;if k>MAX_NAMES{return Err("E_RESOURCE: original DEX typed catch handler extent".into());}let mut list=vec![];for _ in 0..k{let _=uleb(b,&mut pos)?;let target=uleb(b,&mut pos)?as usize;if target>=n{return Err("E_DEX: handler outside original code".into());}list.push(target);}if size<=0{let target=uleb(b,&mut pos)?as usize;if target>=n{return Err("E_DEX: catch-all outside original code".into());}list.push(target);}list.sort_unstable();list.dedup();targets.insert(offset,list);}
 let mut result=vec![];for i in 0..tries{let p=start+i*8;let a=us(number(b,p,4,true)?)?;let z=add(a,us(number(b,p+4,2,true)?)?)?;let h=us(number(b,p+6,2,true)?)?;if a>=z||z>n{return Err("E_DEX: original protected region outside code".into());}let list=targets.get(&h).ok_or("E_DEX: unresolved original catch handler offset")?.clone();result.push((a,z,list));}Ok(result)
}
fn switch_targets(ins:&[u16],at:usize,op:u8)->Option<Vec<usize>>{
 let payload=dest(at,signed32(*ins.get(at+1)?,*ins.get(at+2)?)as i64,ins.len())?;let tag=*ins.get(payload)?;let n=*ins.get(payload+1)?as usize;if op==0x2b&&tag!=0x0100||op==0x2c&&tag!=0x0200{return None;}
 let begin=if op==0x2b{payload.checked_add(4)?}else{payload.checked_add(2+2*n)?};let mut targets=vec![];
 for i in 0..n{let p=begin.checked_add(i*2)?;targets.push(dest(at,signed32(*ins.get(p)?,*ins.get(p+1)?)as i64,ins.len())?);}
 Some(targets)
}
fn decode(ins:&[u16],regions:&[(usize,usize,Vec<usize>)],grant:&mut Grant,c:&AtomicBool)->Result<Option<BTreeMap<usize,Instruction>>,String>{
 let mut out=BTreeMap::new();let mut at=0;while at<ins.len(){check(c)?;if !grant.spend(1){return Ok(None);}let Some(width)=dex_width(ins,at)else{return Ok(None);};if width==0||at.checked_add(width).is_none_or(|x|x>ins.len()){return Ok(None);}let word=ins[at];let op=word as u8;let next=at+width;let mut normal=vec![];let mut unresolved=false;
  if op==0&&word!=0{at=next;continue;}
  let mut branch=|d:i64|{if let Some(t)=dest(at,d,ins.len()){normal.push(t);}else{unresolved=true;}};
  match op{0x0e..=0x11|0x27=>{},0x28=>branch((word>>8)as u8 as i8 as i64),0x29=>branch(ins[at+1]as i16 as i64),0x2a=>branch(signed32(ins[at+1],ins[at+2])as i64),
   0x32..=0x3d=>{branch(ins[at+1]as i16 as i64);if next<ins.len(){normal.push(next);}else{unresolved=true;}},
   0x2b|0x2c=>{if let Some(ts)=switch_targets(ins,at,op){normal.extend(ts);}else{unresolved=true;}if next<ins.len(){normal.push(next);}else{unresolved=true;}},
   _=>{if next<ins.len(){normal.push(next);}else{unresolved=true;}}}
  normal.sort_unstable();normal.dedup();let exceptional=regions.iter().filter(|(a,z,_)|at>=*a&&at<*z).flat_map(|(_,_,h)|h.iter().copied()).collect::<BTreeSet<_>>().into_iter().collect();out.insert(at,Instruction{at,width,op,normal,exceptional,unresolved});at=next;
 }
 let targets=out.keys().copied().collect::<BTreeSet<_>>();for i in out.values_mut(){if i.normal.iter().chain(&i.exceptional).any(|x|!targets.contains(x)){i.unresolved=true;i.normal.retain(|x|targets.contains(x));i.exceptional.retain(|x|targets.contains(x));}}Ok(Some(out))
}
fn event(i:&Instruction,off:usize,ins:&[u16],kind:&str)->Value{json!({"kind":kind,"originalCodeUnit":i.at,"originalOpcode":i.op,"originalSourceSpan":[off+16+i.at*2,off+16+(i.at+i.width)*2],"actualOriginalInstructionWords":&ins[i.at..i.at+i.width]})}
fn invoke_registers(ins:&[u16],i:&Instruction)->Option<Vec<u16>>{let p=i.at;let word=ins[p];if matches!(i.op,0x74..=0x78|0xfb|0xfd){let count=(word>>8)as u16;let start=ins[p+2];(0..count).map(|d|start.checked_add(d)).collect()}else{let count=(word>>12)as usize;if count>5{return None;}let args=ins[p+2];Some([args&15,(args>>4)&15,(args>>8)&15,args>>12,(word>>8)&15][..count].to_vec())}}
fn calculation(i:&Instruction,ins:&[u16],f:&mut Frame,registers:usize)->Option<Value>{
 let word=ins[i.at];let op=i.op;let(a,b,mut operands,wide) = match op{
  0x7b..=0x8f=>((word>>8)&15,(word>>12)&15,vec![f.get((word>>12)&15)],matches!(op,0x7d|0x7e|0x80|0x81|0x83|0x86|0x88|0x89|0x8b)),
  0x90..=0xaf=>{let x=ins[i.at+1];let b=x&255;let c=x>>8;(word>>8,b,vec![f.get(b),f.get(c)],matches!(op,0x9b..=0xa5|0xab..=0xaf))},
  0xb0..=0xcf=>{let a=(word>>8)&15;let b=(word>>12)&15;(a,b,vec![f.get(a),f.get(b)],matches!(op,0xbb..=0xc5|0xcb..=0xcf))},
  0xd0..=0xd7=>{let b=(word>>12)&15;((word>>8)&15,b,vec![f.get(b),Abstract::exact(Origin::Literal32(ins[i.at+1]as i16 as i32))],false)},
  0xd8..=0xe2=>{let x=ins[i.at+1];let b=x&255;(word>>8,b,vec![f.get(b),Abstract::exact(Origin::Literal32((x>>8)as u8 as i8 as i32))],false)},
  0x2d..=0x31=>{let x=ins[i.at+1];let b=x&255;(word>>8,b,vec![f.get(b),f.get(x>>8)],false)},_=>return None};
 if a as usize>=registers||b as usize>=registers{return None;}
 // Do not infer arithmetic values or types from opcode names. Exact
 // operands and dependency relation are useful even when value unresolved.
 let origin=Origin::Calculation(i.at,op);let result=Abstract::derived(origin,&operands);f.set(a,result.clone(),wide,registers);
 Some(json!({"destinationRegister":a,"operandOrigins":operands.drain(..).map(|v|v.view()).collect::<Vec<_>>(),"resultOrigin":result.view(),"actualExactNumericResultEstablished":false}))
}
fn transfer(i:&Instruction,ins:&[u16],frame:&Frame,off:usize,registers:usize)->(Frame,Option<Value>,bool){
 let mut f=frame.clone();let word=ins[i.at];let op=i.op;let a=word>>8;let nib_a=a&15;let nib_b=a>>4;let tail=||ins.get(i.at+1).copied().unwrap_or(0);let mut row=None;let mut represented=true;
 let incoming_pending=f.pending.take();match op{
  0x00=>{},0x01|0x04|0x07=>f.set(nib_a,f.get(nib_b),op==0x04,registers),
  0x02|0x05|0x08=>f.set(a,f.get(tail()),op==0x05,registers),
  0x03|0x06|0x09=>f.set(tail(),f.get(ins[i.at+2]),op==0x06,registers),
  0x0a..=0x0c=>f.set(a,incoming_pending.unwrap_or_else(Abstract::unknown),op==0x0b,registers),
  0x0d=>f.set(a,Abstract::exact(Origin::Exception(i.at)),false,registers),
  0x0e..=0x11=>{let mut r=event(i,off,ins,"return");r["actualReturnRegister"]=if op==0x0e{Value::Null}else{json!(a)};r["actualReturnValueOrigins"]=if op==0x0e{Value::Null}else{f.get(a).view()};row=Some(r);},
  0x12=>f.set(nib_a,Abstract::exact(Origin::Literal32(((nib_b as i8)<<4>>4)as i32)),false,registers),
  0x13=>f.set(a,Abstract::exact(Origin::Literal32(tail()as i16 as i32)),false,registers),
  0x14=>f.set(a,Abstract::exact(Origin::Literal32(signed32(tail(),ins[i.at+2]))),false,registers),
  0x15=>f.set(a,Abstract::exact(Origin::Literal32((tail()as i32)<<16)),false,registers),
  0x16=>f.set(a,Abstract::exact(Origin::Literal64(tail()as i16 as i64)),true,registers),
  0x17=>f.set(a,Abstract::exact(Origin::Literal64(signed32(tail(),ins[i.at+2])as i64)),true,registers),
  0x18=>{let bits=ins[i.at+1..i.at+5].iter().enumerate().fold(0u64,|v,(n,w)|v|(u64::from(*w)<<(16*n)));f.set(a,Abstract::exact(Origin::Literal64(bits as i64)),true,registers);},
  0x19=>f.set(a,Abstract::exact(Origin::Literal64((tail()as i64)<<48)),true,registers),
  0x1a|0x1b=>{let index=if op==0x1a{u32::from(tail())}else{signed32(tail(),ins[i.at+2])as u32};f.set(a,Abstract::exact(Origin::StringReference(index)),false,registers);},
  0x1c=>f.set(a,Abstract::exact(Origin::TypeReference(tail()as u32)),false,registers),
  0x1d|0x1e=>{let mut r=event(i,off,ins,"monitor-relation");r["actualMonitorObjectOrigins"]=f.get(a).view();row=Some(r);f.known_fields.clear();},
  0x1f=>{let mut r=event(i,off,ins,"checked-reference-type");r["actualReferenceOrigins"]=f.get(a).view();r["actualTypeIndex"]=json!(tail());row=Some(r);},
  0x20|0x21=>{let v=f.get(nib_b);f.set(nib_a,Abstract::derived(Origin::Calculation(i.at,op),&[v]),false,registers);},
  0x22|0x23=>{let register=if op==0x22{a}else{nib_a};let value=Abstract::exact(Origin::Allocation(i.at));f.set(register,value,false,registers);let mut r=event(i,off,ins,"allocation");r["actualDestinationRegister"]=json!(register);r["actualOriginalTypeIndex"]=json!(tail());if op==0x23{r["actualArrayLengthOrigins"]=frame.get(nib_b).view();}row=Some(r);},
  0x24|0x25=>{let regs=if op==0x24{let count=(word>>12)as usize;let raw=ins[i.at+2];if count<=5{Some([raw&15,(raw>>4)&15,(raw>>8)&15,raw>>12,(word>>8)&15][..count].to_vec())}else{None}}else{(0..(word>>8)).map(|d|ins[i.at+2].checked_add(d)).collect::<Option<Vec<_>>>()};let mut r=event(i,off,ins,"filled-array-allocation");r["actualOriginalTypeIndex"]=json!(tail());r["actualOriginalElementRegisters"]=json!(regs);r["actualOriginalElementOrigins"]=json!(regs.as_ref().map(|a|a.iter().map(|r|f.get(*r).view()).collect::<Vec<_>>()));f.pending=Some(Abstract::exact(Origin::Allocation(i.at)));row=Some(r);},
  0x26=>{let mut r=event(i,off,ins,"array-fill-data");r["actualArrayOrigins"]=f.get(a).view();r["actualOriginalPayloadCodeUnit"]=json!(dest(i.at,signed32(tail(),ins[i.at+2])as i64,ins.len()));f.known_fields.clear();row=Some(r);},
  0x27=>{let mut r=event(i,off,ins,"throw");r["actualThrownObjectOrigins"]=f.get(a).view();row=Some(r);},
  0x28..=0x2c|0x32..=0x3d=>{let mut r=event(i,off,ins,"original-control-branch");r["actualSuccessorCodeUnits"]=json!(i.normal);r["actualConditionRegisterOrigins"]=if matches!(op,0x32..=0x37){json!([f.get(nib_a).view(),f.get(nib_b).view()])}else if matches!(op,0x38..=0x3d|0x2b|0x2c){json!([f.get(a).view()])}else{json!([])};row=Some(r);},
  0x44..=0x51=>{let array=tail()&255;let index=tail()>>8;let load=op<=0x4a;let values=[f.get(array),f.get(index)];let mut r=event(i,off,ins,if load{"array-read"}else{"array-write"});r["actualArrayOrigins"]=values[0].view();r["actualIndexOrigins"]=values[1].view();if load{let origin=Origin::ArrayRead(i.at);let mut v=Abstract::derived(origin.clone(),&values);v.dependencies.insert(origin);f.set(a,v.clone(),op==0x45,registers);r["actualReadValueOrigins"]=v.view();}else{r["actualStoredValueOrigins"]=f.get(a).view();f.known_fields.clear();}row=Some(r);},
  0x52..=0x6d=>{let index=u32::from(tail());let is_static=op>=0x60;let load=matches!(op,0x52..=0x58|0x60..=0x66);let register=if is_static{a}else{nib_a};let receiver=if is_static{None}else{Some(f.get(nib_b))};let location=if is_static{Some(Location::Static(index))}else{receiver.as_ref().and_then(Abstract::identity).map(|id|Location::Instance(id,index))};let mut r=event(i,off,ins,if load{"field-read"}else{"field-write"});r["actualOriginalFieldIndex"]=json!(index);r["actualStaticFieldReference"]=json!(is_static);r["actualReceiverOrigins"]=receiver.as_ref().map(Abstract::view).unwrap_or(Value::Null);r["actualReceiverIdentityUnique"]=json!(location.is_some());
   if load{let stored=location.as_ref().and_then(|loc|f.known_fields.get(loc)).cloned();let v=stored.clone().unwrap_or_else(||{let origin=Origin::FieldRead(i.at,index);let mut v=Abstract::derived(origin.clone(),&receiver.clone().into_iter().collect::<Vec<_>>());v.dependencies.insert(origin);v});f.set(register,v.clone(),matches!(op,0x53|0x61),registers);r["actualReadValueOrigins"]=v.view();r["actualPriorSameLocationStoreForwarded"]=json!(stored.is_some());}
   else{let v=f.get(register);r["actualStoredValueOrigins"]=v.view(); // Distinct formal/receiver roles can alias; invalidate all possibly aliased field identities.
    f.known_fields.retain(|loc,_|match loc{Location::Static(k)=>!is_static||*k!=index,Location::Instance(_,k)=>is_static||*k!=index});
    if let Some(loc)=location{f.known_fields.insert(loc,v);}}
   row=Some(r);},
  0x6e..=0x72|0x74..=0x78|0xfa|0xfb|0xfc|0xfd=>{let index=u32::from(tail());let args=invoke_registers(ins,i);let mut r=event(i,off,ins,"original-call-reference");r["actualReferencedMethodIndex"]=if matches!(op,0xfc|0xfd){Value::Null}else{json!(index)};r["actualOriginalCallSiteIndex"]=if matches!(op,0xfc|0xfd){json!(index)}else{Value::Null};r["actualStaticOrDirectDispatch"]=json!(matches!(op,0x70|0x71|0x76|0x77));let operands=args.as_ref().map(|a|a.iter().map(|r|f.get(*r)).collect::<Vec<_>>()).unwrap_or_default();r["actualArgumentRegisters"]=json!(args);r["actualArgumentOrigins"]=json!(operands.iter().map(Abstract::view).collect::<Vec<_>>());r["actualRuntimeDispatchEstablished"]=json!(false);let origin=Origin::CallResult(i.at,index);let mut v=Abstract::derived(origin.clone(),&operands);v.dependencies.insert(origin);v.unknown=true;f.pending=Some(v);f.known_fields.clear();row=Some(r);},
  _=>if let Some(details)=calculation(i,ins,&mut f,registers){let mut r=event(i,off,ins,"numeric-or-conversion-dataflow");r["actualOriginalOperandFlow"]=details;row=Some(r);}else{f.forget();represented=false;let mut r=event(i,off,ins,"unresolved-instruction-semantics");r["registerAndHeapEffectsConservativelyInvalidated"]=json!(true);row=Some(r);},
 }(f,row,represented)
}
fn entry(declared:&Value,registers:usize,incoming:usize)->Option<Frame>{if registers<incoming{return None;}let mut at=registers-incoming;let mut frame=Frame::default();if declared["actualStaticDeclaration"]!=true{frame.set(u16::try_from(at).ok()?,Abstract::exact(Origin::Receiver),false,registers);at+=1;}for (i,p)in declared["prototype"]["parameters"].as_array()?.iter().enumerate(){let wide=matches!(p.as_str(),Some("J"|"D"));frame.set(u16::try_from(at).ok()?,Abstract::exact(Origin::Parameter(i)),wide,registers);at+=if wide{2}else{1};}if at!=registers{return None;}Some(frame)}
fn analyze_inner(b:&[u8],off:usize,ins:&[u16],declared:&Value,grant:&mut Grant,c:&AtomicBool)->Result<Option<Value>,String>{
 let registers=us(number(b,off,2,true)?)?;let incoming=us(number(b,off+2,2,true)?)?;let tries=us(number(b,off+6,2,true)?)?;let regions=exceptions(b,off,ins.len(),tries)?;let Some(code)=decode(ins,&regions,grant,c)?else{return Ok(None);};let Some(initial)=entry(declared,registers,incoming)else{return Ok(None);};if !code.contains_key(&0){return Ok(None);}
 let mut incoming_frames=BTreeMap::from([(0usize,initial)]);let mut queued=BTreeSet::from([0usize]);let mut frontier=VecDeque::from([0usize]);let mut complete=true;let mut work=0usize;
 while let Some(at)=frontier.pop_front(){check(c)?;queued.remove(&at);let frame=incoming_frames.get(&at).cloned().ok_or("E_INTEGRITY: original DEX frame frontier")?;let cost=frame.work().saturating_add(1);if !grant.spend(cost){complete=false;break;}work=work.saturating_add(cost);let i=&code[&at];let(out,_,_)=transfer(i,ins,&frame,off,registers);
  for (target,exceptional)in i.normal.iter().map(|x|(*x,false)).chain(i.exceptional.iter().map(|x|(*x,true))){let mut candidate=if exceptional{frame.clone()}else{out.clone()};if exceptional{candidate.pending=None;candidate.known_fields.clear();candidate.unknown_effect=true;}let cost=candidate.work();if !grant.spend(cost){complete=false;break;}let changed=if let Some(existing)=incoming_frames.get_mut(&target){let prior=existing.clone();existing.join(&candidate);*existing!=prior}else{incoming_frames.insert(target,candidate);true};if changed&&queued.insert(target){frontier.push_back(target);}}
  if !complete{break;}
 }
 let mut rows=vec![];let mut represented=0;let mut unresolved=0;let mut unknown_control=0;let mut reads=BTreeSet::new();let mut writes=BTreeSet::new();let mut calls=BTreeSet::new();let mut returns=vec![];let mut omitted_events=0;
 for (at,frame)in &incoming_frames{check(c)?;if !grant.spend(frame.work()){complete=false;break;}let i=&code[at];let(_,row,known)=transfer(i,ins,frame,off,registers);if known{represented+=1}else{unresolved+=1;}if i.unresolved{unknown_control+=1;}
  if let Some(r)=row{let kind=r["kind"].as_str().unwrap_or("");match kind{"field-read"=>{if let Some(f)=r["actualOriginalFieldIndex"].as_u64(){reads.insert(f);}},"field-write"=>{if let Some(f)=r["actualOriginalFieldIndex"].as_u64(){writes.insert(f);}},"original-call-reference"=>{if let Some(f)=r["actualReferencedMethodIndex"].as_u64(){calls.insert(f);}},"return"=>returns.push(r.clone()),_=>{}}
    if grant.retain(&r){rows.push(r);}else{omitted_events+=1;complete=false;break;}
  }
 }
 let flow=code.values().filter(|i|incoming_frames.contains_key(&i.at)&&(!i.exceptional.is_empty()||i.normal.len()!=1||i.normal.first()!=Some(&(i.at+i.width))||i.unresolved)).map(|i|json!({"originalCodeUnit":i.at,"actualNormalSuccessors":i.normal,"actualConservativeProtectedRegionExceptionHandlerSuccessors":i.exceptional,"unresolvedControlTransfer":i.unresolved})).collect::<Vec<_>>();
 let candidate=if complete&&frontier.is_empty()&&unresolved==0&&unknown_control==0{dex_pure_mechanism::acquire(declared,&code,&incoming_frames,ins,registers,incoming,grant,c)?}else{None};
 let r=json!({"schema":"asterion.control.dex-original-register-state-flow/1","originalMethodIndex":declared["methodIndex"],"originalMethodDescriptor":declared["prototype"],"originalMethodOwner":declared["owner"],"originalMethodName":declared["name"],"originalCodeItemOffset":off,"originalInstructionBytesSha256":pin(span(b,off+16,mul(ins.len(),2)?)?),"actualRegisterCount":registers,"actualOriginalIncomingRegisterWords":incoming,"actualOriginalProtectedRegions":regions,"actualExactDecodedInstructionCount":code.len(),"actualReachableOriginalCodeUnitCount":incoming_frames.len(),"actualUnrepresentedInstructionCount":unresolved,"actualRepresentedPartialSemanticsCount":represented,"actualUnresolvedControlTransferCount":unknown_control,"actualStaticAbstractFixpointComplete":complete&&frontier.is_empty(),"actualOriginalRegisterDependencyAlternatives":rows,"actualOriginalControlFlow":flow,"actualSourceFieldReads":reads,"actualSourceFieldWrites":writes,"actualOriginalMethodReferenceDependencies":calls,"actualOriginalStaticNativeCallableCandidate":candidate,"actualOriginalReturnOriginRelations":returns,"actualRetainedEventOmissionCount":omitted_events,"actualStaticWork":work,"actualRuntimeDispatchOrExceptionPathEstablished":false,"actualProgramBehaviorEquivalent":false,"actualOriginalBinaryExecuted":false});
 if grant.retain(&r){Ok(Some(r))}else{Ok(None)}
}
pub(super) fn analyze(b:&[u8],off:usize,ins:&[u16],declared:&Value,grant:&mut Grant,c:&AtomicBool)->Result<Option<Value>,String>{
 if grant.work==0||grant.bytes==0{grant.omitted+=1;return Ok(None);}
 match analyze_inner(b,off,ins,declared,grant,c){Ok(Some(row))=>{grant.methods+=1;if row["actualStaticAbstractFixpointComplete"]!=true{grant.omitted+=1;}Ok(Some(row))},Ok(None)=>{grant.omitted+=1;Ok(None)},Err(e)if e.starts_with("E_CANCELLED")=>Err(e),Err(e)=>{grant.omitted+=1;let row=json!({"schema":"asterion.control.dex-original-register-state-flow/1","originalMethodIndex":declared["methodIndex"],"actualOriginalMethodStaticAnalysisUnresolved":e,"actualOriginalBinaryExecuted":false});if grant.retain(&row){Ok(Some(row))}else{Ok(None)}}}
}
