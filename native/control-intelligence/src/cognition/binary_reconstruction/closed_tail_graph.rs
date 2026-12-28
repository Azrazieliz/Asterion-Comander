//! Reconstruct source-equivalent pure original scalar control across exact
//! declared function ranges. Direct tail transitions retain the original
//! register state and original caller return semantics. This is static
//! interpretation of admitted bytes, never execution or modification of an
//! original artifact. Ordinary calls, unsupported effects and ambiguous
//! external destinations remain explicitly unresolved.
use super::*;
use std::collections::VecDeque;

pub(crate) struct OriginalFunction<'a>{pub symbol:&'a str,pub virtual_address:u64,pub file_offset:usize,pub bytes:&'a [u8]}
#[derive(Clone)]
struct SourceVertex{address:u64,word:u32,function:usize,offset:usize,ins:Ins,targets:Vec<u64>}
fn target(address:u64,delta:i32)->Result<u64,String>{
 let n=(address as i128)+(delta as i128)*4;
 u64::try_from(n).map_err(|_|"E_SOURCE: original tail graph target address range".into())
}
fn extent(f:&OriginalFunction)->Option<u64>{f.virtual_address.checked_add(f.bytes.len() as u64)}
fn source_at(functions:&[OriginalFunction],address:u64)->Result<usize,String>{
 let mut matching=functions.iter().enumerate().filter(|(_,f)|extent(f).is_some_and(|end|address>=f.virtual_address&&address<end));
 let Some((i,first))=matching.next()else{return Err("E_SOURCE: reachable original instruction outside exact declared function ranges".into());};
 for(_,other)in matching{if first.virtual_address!=other.virtual_address||first.file_offset!=other.file_offset||first.bytes.len()!=other.bytes.len(){return Err("E_SOURCE: competing original function address ranges".into());}}
 Ok(i)
}
fn original_successors(f:&OriginalFunction,address:u64,ins:Ins)->Result<Vec<u64>,String>{
 let next=||address.checked_add(4).filter(|n|extent(f).is_some_and(|end|*n<end)).ok_or_else(||"E_SOURCE: original reachable fallthrough escapes function".to_owned());
 Ok(match ins{
  Ins::Return=>vec![],
  Ins::Branch(d)=>vec![target(address,d)?],
  Ins::Cond{i,cond}=>if cond==14{vec![target(address,i)?]}else{vec![target(address,i)?,next()?]},
  Ins::Zero{i,..}|Ins::Bit{i,..}=>vec![target(address,i)?,next()?],
  _=>vec![next()?],
 })
}
fn map_ins(v:&SourceVertex,positions:&BTreeMap<u64,usize>)->Result<Ins,String>{
 let here=*positions.get(&v.address).ok_or("E_INTEGRITY: original vertex position")?;
 let delta=|target:u64|->Result<i32,String>{let other=*positions.get(&target).ok_or("E_INTEGRITY: original graph target position")?;i32::try_from(other as i128-here as i128).map_err(|_|"E_RESOURCE: original graph position delta".into())};
 Ok(match v.ins{
  Ins::Branch(i)=>Ins::Branch(delta(target(v.address,i)?)?),
  Ins::Cond{i,cond}=>Ins::Cond{i:delta(target(v.address,i)?)?,cond},
  Ins::Zero{i,reg,nonzero}=>Ins::Zero{i:delta(target(v.address,i)?)?,reg,nonzero},
  Ins::Bit{i,reg,bit,nonzero}=>Ins::Bit{i:delta(target(v.address,i)?)?,reg,bit,nonzero},
  other=>other
 })
}
fn native_receipt(program:&Value,decoded:&[Ins],entry:usize,bound:u64,input:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let original=concrete_decoded_model(decoded.len(),entry,input,bound,c,|i|decoded.get(i).copied().ok_or("E_INTEGRITY: original mapped instruction missing".into()))?;
 let mut vm=grant.clone();if !vm.is_object(){vm=json!({});}
 for (k,v)in [("memoryBytes",64u64<<20),("steps",100_000),("primitiveWork",1_000_000)]{if vm[k].is_null(){vm[k]=json!(v);}}
 let actual=super::super::continuation::run(program,input,&vm,c)?;
 if actual["state"]!="completed"{return Err("E_RESOURCE: original closed source native replay unfinished".into());}
 if actual["result"].as_u64()!=Some(original as u64){return Err("E_INTEGRITY: closed original source graph differs from concrete native word model".into());}
 Ok(json!({"input":input,"independentConcreteDecodedInstructionSemantics":original,"nativeSourceEquivalentProgramResult":actual["result"],"matched":true,"originalBinaryExecuted":false}))
}
pub(crate) fn reconstruct(functions:&[OriginalFunction],entry:u64,artifact_sha:&str,authored:Option<&Value>,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut work=grant["work"].as_u64().unwrap_or(100_000);
 let entry_index=source_at(functions,entry)?;if functions[entry_index].virtual_address!=entry{return Err("E_SOURCE: exact original function entry required".into());}
 let mut vertices=BTreeMap::<u64,SourceVertex>::new();let mut queue=VecDeque::from([entry]);let mut included=BTreeSet::<usize>::new();let mut tails=Vec::new();
 while let Some(address)=queue.pop_front(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original closed source graph".into());}
  if vertices.contains_key(&address){continue;}
  if work==0||(vertices.len() as u64).saturating_mul(1024)>memory/4{return Err("E_RESOURCE: original closed source graph acquisition".into());}work-=1;
  let i=source_at(functions,address)?;let f=&functions[i];let off=usize::try_from(address-f.virtual_address).map_err(|_|"E_SOURCE: original vertex offset")?;
  if off%4!=0{return Err("E_SOURCE: original vertex is not aligned machine word".into());}
  let bytes=f.bytes.get(off..off+4).ok_or("E_SOURCE: original vertex source word outside exact range")?;
  let word=u32::from_le_bytes(bytes.try_into().map_err(|_|"E_SOURCE: original machine word width")?);
  let ins=decode(word).ok_or_else(||format!("E_SOURCE: original closed source unsupported word at {address}"))?;
  let targets=original_successors(f,address,ins)?;
  for &next in &targets{
   let j=source_at(functions,next)?;
   if j!=i{
    if !matches!(ins,Ins::Branch(_))||functions[j].virtual_address!=next{return Err("E_SOURCE: non-tail or ambiguous cross-function original transfer".into());}
    tails.push(json!({"actualOriginalTransferAddress":address,"actualOriginalTransferWord":word,"actualOriginalTransferFileOffset":f.file_offset+off,"originalSourceFunction":f.symbol,"actualOriginalTailTargetAddress":next,"actualOriginalTargetFunction":functions[j].symbol,"exactTargetRangeRevalidated":true,"originalCallerReturnRolePreserved":true}));
   }
   queue.push_back(next);
  }
  included.insert(i);vertices.insert(address,SourceVertex{address,word,function:i,offset:f.file_offset+off,ins,targets});
 }
 if included.len()<2||tails.is_empty(){return Err("E_SOURCE: no multi-function original tail-control closure established".into());}
 let positions=vertices.keys().enumerate().map(|(i,a)|(*a,i)).collect::<BTreeMap<_,_>>();
 let dense_entry=positions[&entry];let mut decoded=Vec::with_capacity(vertices.len());let mut witness=Vec::new();
 for v in vertices.values(){
  let idx=positions[&v.address];let ins=map_ins(v,&positions)?;
  // Dense ordering is a static graph representation. Any instruction
  // requiring implicit fallthrough must still point to the exact original
  // adjacent machine word; no gap can silently become an execution path.
  if !matches!(v.ins,Ins::Return|Ins::Branch(_)|Ins::Cond{cond:14,..})&&positions.get(&(v.address+4))!=Some(&(idx+1)){return Err("E_INTEGRITY: mapped original fallthrough differs".into());}
  decoded.push(ins);
  witness.push(json!({"actualOriginalVirtualAddress":v.address,"actualOriginalFileOffset":v.offset,"actualOriginalWord":v.word,"actualOriginalFunction":functions[v.function].symbol,"nativeGraphVertex":idx,"actualOriginalSuccessorAddresses":v.targets}));
 }
 let (body,reachable,has_loop,bound)=loop_machine::lift_decoded_cfg(decoded.len(),dense_entry,grant,c,|i|decoded.get(i).copied().ok_or("E_INTEGRITY: mapped original machine vertex".into()))?;
 let mut roles=BTreeSet::new();inputs(&body,&mut roles);let program=super::super::engineering::program(body,&BTreeMap::new());
 let mut observed=Vec::new();let mut unresolved=Vec::new();
 if !has_loop{
  let vals=[0u32,1,7,0x7fff_ffff,0x8000_0000,0xffff_ffff,1234567];
  for k in 0..vals.len(){
   let input=json!(roles.iter().enumerate().map(|(j,r)|(r.clone(),json!(vals[(k+j*3)%vals.len()]))).collect::<BTreeMap<_,_>>());
   match native_receipt(&program,&decoded,dense_entry,bound,&input,grant,c){Ok(r)=>observed.push(r),Err(e)if e.starts_with("E_RESOURCE")=>{unresolved.push(json!(e));break;},Err(e)=>return Err(e)}
  }
 }
 let mut held=Vec::new();
 if let Some(doc)=authored.filter(|v|!v.is_null()){
  let text=doc["text"].as_str().ok_or("E_SCOPE: independently authored original closed source cases")?;
  let sha=asterion_store::persistence::hash(text.as_bytes());if doc["sha256"]!=sha||sha==artifact_sha||doc["sourceRoot"].as_str().is_none_or(str::is_empty){return Err("E_PROVENANCE: independent original closed source cases changed".into());}
  if (text.len() as u64).saturating_mul(3)>memory/3{return Err("E_RESOURCE: independent behavior document extent".into());}
  let cases:Value=serde_json::from_str(text).map_err(|_|"E_SCOPE: exact source behavior cases JSON")?;
  if cases["schema"]!="asterion.control.independent-binary-scalar-cases/1"||cases["originalArtifactSha256"]!=artifact_sha||cases["symbol"]!=functions[entry_index].symbol{return Err("E_PROVENANCE: independent original closure objective identity".into());}
  let mut seen=BTreeSet::new();
  for row in cases["cases"].as_array().filter(|v|v.len()>=2).ok_or("E_EVIDENCE: independently authored distinct cases")?{
   let input=&row["input"];if input.as_object().is_none_or(|o|o.keys().cloned().collect::<BTreeSet<_>>()!=roles)||!seen.insert(input.to_string()){return Err("E_EVIDENCE: original closure exact inferred inputs".into());}
   let expected=row["expectedReturnRegisterUnsigned32"].as_u64().filter(|v|*v<=u32::MAX as u64).ok_or("E_TYPE: independent original returned word")?;
   match native_receipt(&program,&decoded,dense_entry,bound,input,grant,c){
    Ok(mut r)=>{r["independentExpectedReturnRegisterUnsigned32"]=json!(expected);r["independentMatched"]=json!(r["nativeSourceEquivalentProgramResult"].as_u64()==Some(expected));held.push(r);},
    Err(e) if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),
    Err(e)=>held.push(json!({"input":input,"independentExpectedReturnRegisterUnsigned32":expected,"independentMatched":false,"actualUnresolvedMachineCase":e})),
   }
  }
 }
 let qualified=!held.is_empty()&&held.iter().all(|r|r["independentMatched"]==true);
 let emission=match super::super::engineering::execute_cancelable(&json!({"operation":"cognition.engineering.mechanism.emit","program":program,"language":"python"}),c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>json!({"generatedFiles":[],"actualSourceLoweringBlocker":e})};
 let sources=included.iter().map(|i|{let f=&functions[*i];json!({"symbol":f.symbol,"actualOriginalFunctionAddress":f.virtual_address,"originalFileOffset":f.file_offset,"originalByteCount":f.bytes.len(),"exactOriginalFunctionSha256":asterion_store::persistence::hash(f.bytes)})}).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.original-closed-scalar-tail-source-reconstruction/1","state":if held.is_empty(){"native-original-closed-source-candidate-unqualified"}else if qualified{"native-original-closed-source-candidate-matches-independent-cases"}else{"native-original-closed-source-candidate-unresolved-or-fails-independent-cases"},"originalArtifactSha256":artifact_sha,"originalSymbol":functions[entry_index].symbol,"actualOriginalCrossFunctionSources":sources,"actualOriginalTailTransferWitnesses":tails,"actualOriginalMachineVertexWitnesses":witness,"actualReachableOriginalInstructionCount":reachable,"actualOriginalMachineExecutionBound":bound,"actualOriginalLoopControlFlowPreserved":has_loop,"inferredInputRegisterBitPatterns":roles,"callableProgramDigest":asterion_store::persistence::hash(program.to_string().as_bytes()),"program":program,"generatedFiles":emission["generatedFiles"],"actualSourceLoweringBlocker":emission["actualSourceLoweringBlocker"],"actualDecodedWordPathModelComparisons":observed,"actualUnresolvedComparisons":unresolved,"independentOriginalAssessment":held,"independentOriginalCasesMatched":qualified,"actualBinaryRuntimeEquivalenceEstablished":false,"originalSourceRecovered":false,"actualOriginalTargetExecuted":false,"externalEffectsAuthorized":false,"productionActivationAuthorized":false}))
}
