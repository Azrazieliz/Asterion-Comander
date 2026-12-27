//! Loop-preserving native source lifting. Compile each exact original
//! decoded word into a general finite-state transition in the owned native
//! program IR, with explicit register validity, flags, original CFG targets
//! and termination obligation. Unlike path expansion, backward branches
//! retain their control flow. This is not execution of an original binary.
use super::*;
use std::collections::VecDeque;
const FLAG:u8=32;
const MAX_STEPS:u64=256;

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
fn fields()->Vec<String>{
 let mut f=vec!["pc".into(),"done".into(),"flagsValid".into(),"n".into(),"z".into(),"c".into(),"v".into()];
 for r in 0..31{f.push(format!("w{r}"));f.push(format!("valid{r}"));}
 f
}
fn record(overrides:&BTreeMap<String,Value>)->Value{json!({"op":"record","fields":fields().into_iter().map(|name|{let v=overrides.get(&name).cloned().unwrap_or_else(||current(&name));(name,v)}).collect::<BTreeMap<_,_>>()})}
fn put(fields:&mut BTreeMap<String,Value>,dst:u8,v:Value){if dst<31{fields.insert(format!("w{dst}"),v);fields.insert(format!("valid{dst}"),constant(true));}}
fn transition(i:usize,ins:Ins,len:usize)->Result<Value,String>{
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
 Ok(record(&out))
}
fn dispatch(entries:&[(usize,Value)])->Result<Value,String>{if entries.is_empty(){return Err("E_SOURCE: no reachable original instruction".into());}if entries.len()==1{return Ok(check(cmp("eq",current("pc"),constant(entries[0].0 as u64)),entries[0].1.clone(),"E_ORIGINAL_MACHINE_PC"));}
 let middle=entries.len()/2;Ok(iff(cmp("lt",current("pc"),constant(entries[middle].0 as u64)),dispatch(&entries[..middle])?,dispatch(&entries[middle..])?))
}
pub(super) fn lift_loop(words:&[u32],cancel:&AtomicBool)->Result<(Value,usize),String>{
 if words.is_empty()||words.len()>64{return Err("E_RESOURCE: original machine source extent".into());}
 let mut decoded=BTreeMap::<usize,Ins>::new();let mut arcs=BTreeMap::<usize,Vec<usize>>::new();let mut agenda=VecDeque::from([0usize]);let mut has_loop=false;
 while let Some(i)=agenda.pop_front(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native machine graph lifting".into());}if decoded.contains_key(&i){continue;}let w=*words.get(i).ok_or("E_SOURCE: original word outside function")?;let ins=decode(w).ok_or_else(||format!("E_SOURCE: original machine instruction 0x{w:08x} unrepresented"))?;let next=successors(i,ins,words.len())?;has_loop|=next.iter().any(|&p|p<=i);agenda.extend(next.iter().copied());arcs.insert(i,next);decoded.insert(i,ins);}
 if !has_loop{return Err("E_SOURCE: no original backward-control path available for machine loop lifting".into());}
 if !decoded.values().any(|v|matches!(v,Ins::Return)){return Err("E_SOURCE: no explicit original return in reachable machine graph".into());}
 // Compute actual reachable register live-ins by ordinary CFG liveness;
 // no held behavior row or invented interface is used.
 let mut live=decoded.keys().map(|&i|(i,BTreeSet::<u8>::new())).collect::<BTreeMap<_,_>>();
 loop{let mut changed=false;for(&i,&ins)in decoded.iter().rev(){let(uses,defs)=roles(ins);let mut next=arcs[&i].iter().flat_map(|p|live[p].iter().copied()).collect::<BTreeSet<_>>();next.retain(|v|!defs.contains(v));next.extend(uses);if live[&i]!=next{live.insert(i,next);changed=true;}}if !changed{break;}}
 let initial_roles=&live[&0];if initial_roles.iter().any(|&r|r>=8){return Err("E_SOURCE: actual original live-in requires unsupported external register or flags".into());}
 let mut init=BTreeMap::new();for n in fields(){init.insert(n.clone(),if n.starts_with('w'){let r=n[1..].parse::<u8>().map_err(|_|"E_STATE: machine register")?;if initial_roles.contains(&r){check(and(cmp("ge",json!({"op":"input","path":format!("/w{r}")}),constant(0)),cmp("le",json!({"op":"input","path":format!("/w{r}")}),constant(MASK))),json!({"op":"input","path":format!("/w{r}")}),"E_ORIGINAL_REGISTER_RANGE")}else{constant(0)}}else if n.starts_with("valid"){let r=n[5..].parse::<u8>().map_err(|_|"E_STATE: machine register validity")?;constant(initial_roles.contains(&r))}else if n=="pc"{constant(0)}else{constant(false)});}
 let entries=decoded.iter().map(|(&i,&ins)|Ok((i,transition(i,ins,words.len())?))).collect::<Result<Vec<_>,String>>()?;
 let step=iff(current("done"),var("binary_current"),dispatch(&entries)?);
 let fold=json!({"op":"fold","value":{"op":"range","start":constant(0),"end":constant(MAX_STEPS)},"initial":{"op":"record","fields":init},"itemName":"binary_quantum","indexName":"binary_index","accumulatorName":"binary_current","body":step});
 let final_value=check(get(var("binary_final"),"done"),check(get(var("binary_final"),"valid0"),get(var("binary_final"),"w0"),"E_ORIGINAL_MACHINE_RETURN_UNBOUND"),"E_ORIGINAL_MACHINE_BOUNDED_TERMINATION_UNESTABLISHED");
 let body=json!({"op":"let","bindings":[{"name":"binary_final","value":fold}],"body":final_value});
 if body.to_string().len()>4*1024*1024{return Err("E_RESOURCE: original native machine transition program extent".into());}
 Ok((body,decoded.len()))
}
