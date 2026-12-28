//! Loop-preserving native source lifting. Compile each exact original
//! decoded word into a general finite-state transition in the owned native
//! program IR, with explicit register validity, flags, original CFG targets
//! and termination obligation. Unlike path expansion, backward branches
//! retain their control flow. This is not execution of an original binary.
use super::*;
use std::collections::VecDeque;
const FLAG:u8=32;
const DEFAULT_VM_STEPS:u64=100_000;

pub(super) fn target(pc:usize,delta:i32,len:usize)->Result<usize,String>{
 let n=(pc as i64).checked_add(delta as i64).ok_or("E_SOURCE: original branch range")?;
 if n<0||n>=len as i64{return Err("E_SOURCE: original branch target outside declared function".into());}
 Ok(n as usize)
}
fn successors(i:usize,ins:Ins,len:usize)->Result<Vec<usize>,String>{
 let next=||if i+1<len{Ok(i+1)}else{Err("E_SOURCE: reachable original path has no explicit terminal".to_owned())};
 Ok(match ins{Ins::Return=>vec![],Ins::Branch(d)=>vec![target(i,d,len)?],Ins::Cond{i:d,cond}=>if cond==14{vec![target(i,d,len)?]}else{vec![target(i,d,len)?,next()?]},Ins::Zero{i:d,..}|Ins::Bit{i:d,..}=>vec![target(i,d,len)?,next()?],_=>vec![next()?]})
}
fn roles(ins:Ins)->(BTreeSet<u8>,BTreeSet<u8>){
 let mut uses=BTreeSet::new();let mut defs=BTreeSet::new();
 let mut read=|r:u8|{if r!=31{uses.insert(r);}};let mut write=|r:u8|{if r!=31{defs.insert(r);}};
 match ins{Ins::Return=>read(0),Ins::Calc{dst,lhs,rhs,flags,..}=>{read(lhs);if let Operand::Reg(r,..)=rhs{read(r);}write(dst);if flags{write(FLAG);}},Ins::Wide{dst,keep,..}=>{if keep{read(dst);}write(dst);},Ins::Select{dst,a,b,cond,..}=>{read(a);if cond!=14{read(b);read(FLAG);}write(dst);},Ins::Cond{cond,..}=>{if cond!=14{read(FLAG);}},Ins::Zero{reg,..}|Ins::Bit{reg,..}=>read(reg),_=>{}}
 (uses,defs)
}
fn var(n:&str)->Value{json!({"op":"var","name":n})}
fn get(state:Value,k:&str)->Value{json!({"op":"get","value":state,"path":format!("/{k}")})}
fn current(k:&str)->Value{get(var("binary_current"),k)}
fn check(condition:Value,value:Value,code:&str)->Value{json!({"op":"assert","condition":condition,"code":code,"value":value})}
fn read(r:u8)->Value{if r==31{constant(0)}else{check(current(&format!("valid{r}")),current(&format!("w{r}")),"E_ORIGINAL_MACHINE_REGISTER_UNBOUND")}}
fn condition(code:u8)->Result<Value,String>{if code==14{return Ok(constant(true));}
 let flags=Flags{n:current("n"),z:current("z"),c:current("c"),v:current("v")};let c=flags.cond(code).ok_or("E_SOURCE: unsupported original condition code")?;Ok(check(current("flagsValid"),c,"E_ORIGINAL_MACHINE_FLAGS_UNBOUND"))
}
fn fields(registers:&BTreeSet<u8>)->Vec<String>{
 let mut f=vec!["pc".into(),"done".into(),"flagsValid".into(),"n".into(),"z".into(),"c".into(),"v".into()];
 for r in registers{if *r<31{f.push(format!("w{r}"));f.push(format!("valid{r}"));}}
 f
}
fn record(overrides:&BTreeMap<String,Value>,fields:&[String])->Value{json!({"op":"record","fields":fields.iter().map(|name|{let v=overrides.get(name).cloned().unwrap_or_else(||current(name));(name.clone(),v)}).collect::<BTreeMap<_,_>>()})}
fn put(fields:&mut BTreeMap<String,Value>,dst:u8,v:Value){if dst<31{fields.insert(format!("w{dst}"),v);fields.insert(format!("valid{dst}"),constant(true));}}
fn transition(i:usize,ins:Ins,len:usize,state_fields:&[String])->Result<Value,String>{
 let mut out=BTreeMap::new();out.insert("pc".into(),constant((i+1)as u64));
 match ins{
  Ins::Return=>{out.insert("done".into(),constant(true));out.insert("pc".into(),constant(i as u64));}
  Ins::Nop=>{},
  Ins::Wide{dst,value,keep,mask}=>{let v=if keep{int("or",int("and",read(dst),constant((!mask)as i64)),constant(value as i64))}else{constant(value as i64)};put(&mut out,dst,v);}
  Ins::Calc{dst,lhs,rhs,op,flags}=>{let a=read(lhs);let b=match rhs{Operand::Imm(n)=>constant(n as i64),Operand::Reg(r,shift,n,invert)=>{let v=symbolic_shift(read(r),shift,n);if invert{int("xor",v,constant(MASK))}else{v}}};
   let raw=int(match op{Op::Add=>"add",Op::Sub=>"sub",Op::And=>"and",Op::Or=>"or",Op::Xor=>"xor"},a.clone(),b.clone());let value=wrap(raw.clone());
   if flags{let n=negative(value.clone());let z=cmp("eq",value.clone(),constant(0));let(carry,overflow)=match op{
    Op::Add=>(cmp("gt",raw,constant(MASK)),and(cmp("eq",negative(a.clone()),negative(b)),cmp("ne",negative(a),n.clone()))),
    Op::Sub=>(cmp("ge",a.clone(),b.clone()),and(cmp("ne",negative(a.clone()),negative(b)),cmp("ne",negative(a),n.clone()))),
    _=>(constant(false),constant(false))};
    for(k,v)in [("n",n),("z",z),("c",carry),("v",overflow),("flagsValid",constant(true))]{out.insert(k.into(),v);}
   }
   put(&mut out,dst,value);
  }
  Ins::Select{dst,a,b,cond,alternative}=>{let z=read(b);let z=match alternative{0=>z,1=>wrap(int("add",z,constant(1))),2=>int("xor",z,constant(MASK)),3=>wrap(int("sub",constant(0),z)),_=>return Err("E_SOURCE: unsupported original selection semantics".into())};put(&mut out,dst,iff(condition(cond)?,read(a),z));}
  Ins::Branch(d)=>{out.insert("pc".into(),constant(target(i,d,len)? as u64));}
  Ins::Cond{i:d,cond}=>{out.insert("pc".into(),iff(condition(cond)?,constant(target(i,d,len)? as u64),constant((i+1)as u64)));}
  Ins::Zero{i:d,reg,nonzero}=>{let test=cmp(if nonzero{"ne"}else{"eq"},read(reg),constant(0));out.insert("pc".into(),iff(test,constant(target(i,d,len)? as u64),constant((i+1)as u64)));}
  Ins::Bit{i:d,reg,bit,nonzero}=>{let test=cmp(if nonzero{"ne"}else{"eq"},int("and",read(reg),constant(1i64<<bit)),constant(0));out.insert("pc".into(),iff(test,constant(target(i,d,len)? as u64),constant((i+1)as u64)));}
 }
 Ok(record(&out,state_fields))
}
fn dispatch(entries:&[(usize,Value)])->Result<Value,String>{if entries.is_empty(){return Err("E_SOURCE: no reachable original instruction".into());}if entries.len()==1{return Ok(check(cmp("eq",current("pc"),constant(entries[0].0 as u64)),entries[0].1.clone(),"E_ORIGINAL_MACHINE_PC"));}
 let middle=entries.len()/2;Ok(iff(cmp("lt",current("pc"),constant(entries[middle].0 as u64)),dispatch(&entries[..middle])?,dispatch(&entries[middle..])?))
}
/// The finite-state lowering works for any exact reachable supported CFG,
/// whether a loop exists or path expansion would be exponential. Only
/// original live register storage is materialized in every transition.
pub(super) fn lift_cfg(words:&[u32],grant:&Value,cancel:&AtomicBool)->Result<(Value,usize,bool,u64),String>{
 lift_decoded_cfg(words.len(),0,grant,cancel,|i|{let w=*words.get(i).ok_or("E_SOURCE: original word outside function")?;decode(w).ok_or_else(||format!("E_SOURCE: original machine instruction 0x{w:08x} unrepresented"))})
}
/// Original-address mapped closure uses the identical live-register control
/// machine. A caller supplies only verified original decoded graph vertices;
/// explicit indices represent graph positions, not replacement machine code.
pub(super) fn lift_decoded_cfg(len:usize,entry:usize,grant:&Value,cancel:&AtomicBool,decode_at:impl Fn(usize)->Result<Ins,String>)->Result<(Value,usize,bool,u64),String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let mut work=grant["work"].as_u64().unwrap_or(100_000);
 if len==0||entry>=len||(len as u64).saturating_mul(16)>memory/4{return Err("E_RESOURCE: original machine source extent".into());}
 let mut decoded=BTreeMap::<usize,Ins>::new();let mut arcs=BTreeMap::<usize,Vec<usize>>::new();let mut agenda=VecDeque::from([entry]);let mut registers=BTreeSet::from([0u8]);
 while let Some(i)=agenda.pop_front(){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native machine graph lifting".into());}
  if decoded.contains_key(&i){continue;}if work==0{return Err("E_RESOURCE: original machine CFG acquisition grant".into());}work-=1;
  let ins=decode_at(i)?;
  let (uses,defs)=roles(ins);registers.extend(uses);registers.extend(defs);registers.remove(&FLAG);
  let next=successors(i,ins,len)?;agenda.extend(next.iter().copied());arcs.insert(i,next);decoded.insert(i,ins);
 }
 if !decoded.values().any(|v|matches!(v,Ins::Return)){return Err("E_SOURCE: no explicit original return in reachable machine graph".into());}
 // Address order alone does not establish a loop (a legitimate direct tail
 // transfer can jump backwards). Determine actual reachable CFG cycles and
 // an exact longest acyclic instruction-path bound from original successors.
 let mut indegree=decoded.keys().map(|&i|(i,0usize)).collect::<BTreeMap<_,_>>();
 for successors in arcs.values(){for p in successors{*indegree.get_mut(p).ok_or("E_INTEGRITY: original successor not decoded")?+=1;}}
 let mut ready=VecDeque::from_iter(indegree.iter().filter_map(|(&i,&n)|(n==0).then_some(i)));
 let mut longest=BTreeMap::<usize,u64>::from([(entry,1)]);
 let mut visited=0usize;
 while let Some(i)=ready.pop_front(){
  if work==0{return Err("E_RESOURCE: original machine cycle and path grant".into());}work-=1;visited+=1;
  let d=longest.get(&i).copied().unwrap_or(1);
  for p in &arcs[&i]{let n=indegree.get_mut(p).ok_or("E_INTEGRITY: original decoded successor")?;*n-=1;if *n==0{ready.push_back(*p);}let e=longest.entry(*p).or_default();*e=(*e).max(d.saturating_add(1));}
 }
 let has_loop=visited!=decoded.len();
 let acyclic_bound=longest.values().copied().max().unwrap_or(1);

 // Real fixed-point liveness, budgeted by evaluated transfer steps.
 let mut live=decoded.keys().map(|&i|(i,BTreeSet::<u8>::new())).collect::<BTreeMap<_,_>>();
 loop{let mut changed=false;for(&i,&ins)in decoded.iter().rev(){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native machine liveness".into());}
  if work==0{return Err("E_RESOURCE: original machine liveness grant".into());}work-=1;
  let(uses,defs)=roles(ins);let mut next=arcs[&i].iter().flat_map(|p|live[p].iter().copied()).collect::<BTreeSet<_>>();next.retain(|v|!defs.contains(v));next.extend(uses);
  if live[&i]!=next{live.insert(i,next);changed=true;}
 }if !changed{break;}}
 let initial_roles=&live[&entry];if initial_roles.iter().any(|&r|r>=8){return Err("E_SOURCE: actual original live-in requires unsupported external register or flags".into());}
 let state_fields=fields(&registers);let mut init=BTreeMap::new();for n in &state_fields{init.insert(n.clone(),if n.starts_with('w'){let r=n[1..].parse::<u8>().map_err(|_|"E_STATE: machine register")?;if initial_roles.contains(&r){check(and(cmp("ge",json!({"op":"input","path":format!("/w{r}")}),constant(0)),cmp("le",json!({"op":"input","path":format!("/w{r}")}),constant(MASK))),json!({"op":"input","path":format!("/w{r}")}),"E_ORIGINAL_REGISTER_RANGE")}else{constant(0)}}else if n.starts_with("valid"){let r=n[5..].parse::<u8>().map_err(|_|"E_STATE: machine register validity")?;constant(initial_roles.contains(&r))}else if n=="pc"{constant(entry as u64)}else{constant(false)});}
 let mut entries=Vec::new();let mut bytes=0u64;
 for (&i,&ins)in &decoded{
  if work==0{return Err("E_RESOURCE: native original transition construction grant".into());}work-=1;
  let t=transition(i,ins,len,&state_fields)?;
  bytes=bytes.saturating_add(super::super::workspace::serialized_extent(&t)?.saturating_mul(5));
  if bytes>memory/3{return Err("E_RESOURCE: original native transition program resident extent".into());}
  entries.push((i,t));
 }
 let step=iff(current("done"),var("binary_current"),dispatch(&entries)?);
 // Every acyclic reachable route terminates within its number of vertices.
 // Actual loops require a renewable execution grant, not a claim that the
 // machine always terminates. User-supplied additional physical steps can
 // increase that bound without changing the reconstructed original code.
 let vm_steps=grant["steps"].as_u64().unwrap_or(DEFAULT_VM_STEPS);
 let primitive=grant["primitiveWork"].as_u64().unwrap_or(1_000_000);
 let per_transition=(state_fields.len() as u64).saturating_mul(8).saturating_add(32);
 let affordable=vm_steps.min(primitive)/per_transition;
 let machine_bound=if has_loop{grant["machineSteps"].as_u64().unwrap_or(affordable).min(primitive)}else{acyclic_bound};
 if machine_bound==0{return Err("E_RESOURCE: actual original machine execution step grant".into());}
 let fold=json!({"op":"fold","value":{"op":"range","start":constant(0),"end":constant(machine_bound)},"initial":{"op":"record","fields":init},"itemName":"binary_quantum","indexName":"binary_index","accumulatorName":"binary_current","body":step});
 let final_value=check(get(var("binary_final"),"done"),check(get(var("binary_final"),"valid0"),get(var("binary_final"),"w0"),"E_ORIGINAL_MACHINE_RETURN_UNBOUND"),"E_ORIGINAL_MACHINE_BOUNDED_TERMINATION_UNESTABLISHED");
 let body=json!({"op":"let","bindings":[{"name":"binary_final","value":fold}],"body":final_value});
 if super::super::workspace::serialized_extent(&body)?.saturating_mul(4)>memory/2{return Err("E_RESOURCE: original native machine transition program extent".into());}
 Ok((body,decoded.len(),has_loop,machine_bound))
}
pub(super) fn lift_loop(words:&[u32],cancel:&AtomicBool)->Result<(Value,usize),String>{
 let (body,n,_,_)=lift_cfg(words,&json!({"memoryBytes":64<<20,"work":100_000,"steps":100_000,"primitiveWork":1_000_000,"machineSteps":256}),cancel)?;
 Ok((body,n))
}
