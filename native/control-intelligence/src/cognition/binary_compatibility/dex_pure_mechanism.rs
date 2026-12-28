//! Reify an exact closed DEX int32 control graph into a native callable
//! program. No candidate execution, original binary execution, source
//! equivalence or exception behavior is inferred. Unsupported instructions
//! and unproved dynamic effects reject this reusable candidate route.
use super::*;
fn c(n:impl Into<Value>)->Value{json!({"op":"const","value":n.into()})}
fn v(r:u16)->Value{json!({"op":"var","name":format!("r{r}")})}
fn op(name:&str,a:Value,b:Value)->Value{json!({"op":"integer","operator":name,"args":[a,b]})}
fn cmp(name:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":name,"args":[a,b]})}
fn iff(cond:Value,a:Value,b:Value)->Value{json!({"op":"if","condition":cond,"then":a,"else":b})}
fn call(at:usize,args:Vec<Value>)->Value{json!({"op":"call","name":format!("dex_code_{at}"),"args":args})}
fn bind(name:&str,value:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":name,"value":value}],"body":body})}
fn wrap(n:Value)->Value{let raw=json!({"op":"var","name":"word32"});bind("word32",op("rem",n,c(1i64<<32)),iff(cmp("ge",raw.clone(),c(1i64<<31)),op("sub",raw.clone(),c(1i64<<32)),raw))}
fn width(n:Value,bits:u32,signed:bool)->Value{let raw=json!({"op":"var","name":"narrowed"});bind("narrowed",op("rem",n,c(1i64<<bits)),if signed{iff(cmp("ge",raw.clone(),c(1i64<<(bits-1))),op("sub",raw.clone(),c(1i64<<bits)),raw)}else{raw})}
fn read_set(r:impl IntoIterator<Item=u16>)->BTreeSet<u16>{r.into_iter().collect()}
enum Terminal{Next(usize),Branch(Value,usize,usize),Return(u16)}
struct Node{reads:BTreeSet<u16>,assignment:Option<(u16,Value)>,terminal:Terminal}
fn arithmetic(opcode:u8,a:Value,b:Value)->Option<Value>{Some(match opcode{
  0=>wrap(op("add",a,b)),1=>wrap(op("sub",a,b)),2=>wrap(op("mul",a,b)),
  // Division/remainder need independently represented exceptional ABI.
  3|4=>return None,
  5=>wrap(op("and",a,b)),6=>wrap(op("or",a,b)),7=>wrap(op("xor",a,b)),
  8=>wrap(op("shl",a,op("and",b,c(31)))),
  9=>wrap(op("shr",a,op("and",b,c(31)))),
  10=>{let unsigned=op("rem",a,c(1i64<<32));wrap(op("shr",unsigned,op("and",b,c(31))))},
  _=>return None,
})}
fn node(i:&Instruction,ins:&[u16],registers:usize)->Option<Node>{
 if i.unresolved||!i.exceptional.is_empty(){return None;}let p=i.at;let word=ins[p];let a=word>>8;let x=a&15;let y=a>>4;let tail=||*ins.get(p+1).unwrap_or(&0);
 let successor=||i.normal.first().copied().filter(|_|i.normal.len()==1);let mut reads=BTreeSet::new();let mut assign=None;
 let terminal=match i.op{
  0x00=>Terminal::Next(successor()?),
  0x0f=>{reads.insert(a);Terminal::Return(a)},
  0x01=>{reads.insert(y);assign=Some((x,v(y)));Terminal::Next(successor()?)},
  0x02=>{reads.insert(tail());assign=Some((a,v(tail())));Terminal::Next(successor()?)},
  0x03=>{let src=*ins.get(p+2)?;reads.insert(src);assign=Some((tail(),v(src)));Terminal::Next(successor()?)},
  0x12=>{assign=Some((x,c(((y as i8)<<4>>4)as i64)));Terminal::Next(successor()?)},
  0x13=>{assign=Some((a,c(tail()as i16 as i64)));Terminal::Next(successor()?)},
  0x14=>{assign=Some((a,c(signed32(tail(),*ins.get(p+2)?)as i64)));Terminal::Next(successor()?)},
  0x15=>{assign=Some((a,c(((tail()as i32)<<16)as i64)));Terminal::Next(successor()?)},
  0x28..=0x2a=>Terminal::Next(successor()?),
  0x32..=0x3d=>{let regreg=i.op<0x38;let lhs=if regreg{x}else{a};reads.insert(lhs);let rhs=if regreg{reads.insert(y);v(y)}else{c(0)};let compare=["eq","ne","lt","ge","gt","le"][(i.op-if regreg{0x32}else{0x38})as usize];let yes=dest(p,tail()as i16 as i64,ins.len())?;let no=p+i.width;if !i.normal.contains(&yes)||!i.normal.contains(&no){return None;}Terminal::Branch(cmp(compare,v(lhs),rhs),yes,no)},
  0x7b|0x7c|0x8d..=0x8f=>{reads.insert(y);let value=match i.op{0x7b=>wrap(op("sub",c(0),v(y))),0x7c=>wrap(op("xor",v(y),c(-1))),0x8d=>width(v(y),8,true),0x8e=>width(v(y),16,false),0x8f=>width(v(y),16,true),_=>unreachable!()};assign=Some((x,value));Terminal::Next(successor()?)},
  0x90..=0x9a=>{let lhs=tail()&255;let rhs=tail()>>8;reads=read_set([lhs,rhs]);assign=Some((a,arithmetic(i.op-0x90,v(lhs),v(rhs))?));Terminal::Next(successor()?)},
  0xb0..=0xba=>{reads=read_set([x,y]);assign=Some((x,arithmetic(i.op-0xb0,v(x),v(y))?));Terminal::Next(successor()?)},
  0xd0..=0xd7=>{reads.insert(y);let imm=c(tail()as i16 as i64);let value=if i.op==0xd1{wrap(op("sub",imm,v(y)))}else{arithmetic(i.op-0xd0,v(y),imm)?};assign=Some((x,value));Terminal::Next(successor()?)},
  0xd8..=0xe2=>{let src=tail()&255;reads.insert(src);let imm=c((tail()>>8)as u8 as i8 as i64);let value=if i.op==0xd9{wrap(op("sub",imm,v(src)))}else{arithmetic(i.op-0xd8,v(src),imm)?};assign=Some((a,value));Terminal::Next(successor()?)},
  _=>return None,
 };
 if reads.iter().any(|r|*r as usize>=registers)||assign.as_ref().is_some_and(|(r,_)|*r as usize>=registers){return None;}Some(Node{reads,assignment:assign,terminal})
}
pub(super) fn acquire(declared:&Value,code:&BTreeMap<usize,Instruction>,reachable:&BTreeMap<usize,Frame>,ins:&[u16],registers:usize,incoming:usize,grant:&mut Grant,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if declared["actualStaticDeclaration"]!=true||declared["prototype"]["return"]!="I"||declared["name"]=="<clinit>"{return Ok(None);}
 let Some(types)=declared["prototype"]["parameters"].as_array()else{return Ok(None);};if types.len()!=incoming||types.iter().any(|t|!matches!(t.as_str(),Some("I"|"B"|"S"|"C"|"Z"))){return Ok(None);}
 let mut nodes=BTreeMap::new();for at in reachable.keys(){check(cancel)?;if !grant.spend(2){return Ok(None);}let Some(i)=code.get(at)else{return Ok(None);};if i.normal.iter().any(|z|z<=at){return Ok(None);}let Some(n)=node(i,ins,registers)else{return Ok(None);};nodes.insert(*at,n);}
 // Exact per-location live registers retain the actual register semantics
 // without supplying arbitrary zero values or multiplying branch paths.
 let mut live=BTreeMap::<usize,BTreeSet<u16>>::new();for(at,n)in nodes.iter().rev(){let targets=match n.terminal{Terminal::Next(z)=>vec![z],Terminal::Branch(_,a,z)=>vec![a,z],Terminal::Return(_)=>vec![]};let mut set=n.reads.clone();for target in targets{let Some(after)=live.get(&target)else{return Ok(None);};for r in after{if n.assignment.as_ref().is_none_or(|(dest,_)|dest!=r){set.insert(*r);}}}live.insert(*at,set);}
 let Some(entry)=live.get(&0)else{return Ok(None);};if registers<incoming||entry.iter().any(|r|(*r as usize)<registers-incoming){return Ok(None);}
 let mut functions=BTreeMap::new();for(at,n)in nodes{check(cancel)?;let invoke=|target:usize|->Value{let args=live[&target].iter().map(|r|if n.assignment.as_ref().is_some_and(|(d,_)|d==r){json!({"op":"var","name":"assigned_value"})}else{v(*r)}).collect();call(target,args)};
  let body=match n.terminal{Terminal::Next(z)=>invoke(z),Terminal::Branch(ref condition,a,z)=>iff(condition.clone(),invoke(a),invoke(z)),Terminal::Return(r)=>v(r)};
  let body=if let Some((_,value))=n.assignment{bind("assigned_value",value,body)}else{body};functions.insert(format!("dex_code_{at}"),json!({"parameters":live[&at].iter().map(|r|format!("r{r}")).collect::<Vec<_>>(),"body":body}));
 }
 let mut input_fields=BTreeMap::new();let mut initial=BTreeMap::new();for(i,t)in types.iter().enumerate(){let key=format!("p{i}");let shape=match t.as_str().unwrap_or(""){"I"=>json!({"kind":"integer","minimum":i32::MIN,"maximum":i32::MAX}),"B"=>json!({"kind":"integer","minimum":i8::MIN,"maximum":i8::MAX}),"S"=>json!({"kind":"integer","minimum":i16::MIN,"maximum":i16::MAX}),"C"=>json!({"kind":"integer","minimum":0,"maximum":u16::MAX}),"Z"=>json!({"kind":"boolean"}),_=>return Ok(None)};let input=json!({"op":"input","path":format!("/{key}")});let value=if t=="Z"{iff(input,c(1),c(0))}else{input};input_fields.insert(key,shape);let Ok(reg)=u16::try_from(registers-incoming+i)else{return Ok(None);};initial.insert(reg,value);}
 let args=entry.iter().map(|r|initial[r].clone()).collect();let p=super::super::super::engineering::program(call(0,args),&functions);
 // Pure closure validation is static source admission, not execution.
 if super::super::super::engineering::validate_owned_execution(&p).is_err(){return Ok(None);}
 let receipt=json!({"schema":"asterion.control.dex-native-source-candidate/1","originalMethodIndex":declared["methodIndex"],"originalMethodOwner":declared["owner"],"originalMethodName":declared["name"],"originalDeclaredPrototype":declared["prototype"],"nativeProgram":p,"nativeProgramSha256":pin(p.to_string().as_bytes()),"actualOriginalPublicInputInterface":{"kind":"record","fields":input_fields,"additional":false},"actualOriginalPublicOutputInterface":{"kind":"integer","minimum":i32::MIN,"maximum":i32::MAX},"actualNativeSourceControlLocations":functions.len(),"actualOriginalFullyRepresentedClosedAcyclicWord32Subset":true,"actualOriginalBinaryExecuted":false,"actualNativeProgramExecuted":false,"actualIndependentBehaviorQualified":false,"actualOriginalRuntimeEquivalenceEstablished":false,"actualIndependentAssessmentRequired":true});
 if grant.retain(&receipt){Ok(Some(receipt))}else{Ok(None)}
}
