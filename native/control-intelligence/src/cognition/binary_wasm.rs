//! Static original WebAssembly core-module interface and control-flow evidence.
//! Parsed instructions, index spaces and source-offset ranges are observed;
//! dynamic table dispatch, host imports, execution and equivalence remain
//! unresolved. Never instantiate the module or invoke an imported function.
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
use wasmparser::{Encoding,ExternalKind,Operator,Parser,Payload,TypeRef};
const MAX_ITEMS:usize=8192;
const MAX_OPERATORS:usize=131072;
const MAX_EVENTS:usize=32768;
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: static WebAssembly evidence".into())}else{Ok(())}}
fn err(e:wasmparser::BinaryReaderError)->String{format!("E_WASM: original bytes at {}: {}",e.offset(),e.message())}
fn cap(n:usize)->Result<(),String>{if n>MAX_ITEMS{Err("E_RESOURCE: original WebAssembly table extent".into())}else{Ok(())}}
fn signature(t:&wasmparser::FuncType)->Value{json!({"parameters":t.params().iter().map(|x|format!("{x:?}")).collect::<Vec<_>>(),"results":t.results().iter().map(|x|format!("{x:?}")).collect::<Vec<_>>()})}
fn import_type(ty:TypeRef)->Value{match ty{
 TypeRef::Func(i)=>json!({"kind":"function","typeIndex":i}),
 TypeRef::Table(t)=>json!({"kind":"table","declaredType":format!("{t:?}")}),
 TypeRef::Memory(t)=>json!({"kind":"memory","declaredType":format!("{t:?}")}),
 TypeRef::Global(t)=>json!({"kind":"global","declaredType":format!("{t:?}")}),
 TypeRef::Tag(t)=>json!({"kind":"tag","declaredType":format!("{t:?}")}),
}}
fn kind(k:ExternalKind)->&'static str{match k{ExternalKind::Func=>"function",ExternalKind::Table=>"table",ExternalKind::Memory=>"memory",ExternalKind::Global=>"global",ExternalKind::Tag=>"tag"}}
fn digest(b:&[u8])->String{crate::voice::scorer::sha256(b)}
#[derive(Clone,Copy)]struct Frame{start:usize,kind:&'static str}
fn target(stack:&[Frame],depth:u32)->Value{
 if let Some(frame)=stack.len().checked_sub(depth as usize+1).and_then(|i|stack.get(i)){
   json!({"relativeDepth":depth,"lexicalControlOpenerSourceOffset":frame.start,"lexicalControlKind":frame.kind,"targetPosition":if frame.kind=="loop"{"loop-header"}else{"block-exit"}})
 }else{json!({"relativeDepth":depth,"lexicalTargetUnresolved":true})}
}
fn reachability(functions:&[Value],edges:&[Value],imports:&BTreeMap<u64,Value>,exports:&[Value],start:&Option<Value>,cancel:&AtomicBool)->Result<Value,String>{
 let mut adjacency=BTreeMap::<u64,Vec<&Value>>::new();for edge in edges{if let Some(source)=edge["callerFunctionIndex"].as_u64(){adjacency.entry(source).or_default().push(edge);}}
 let by_index=functions.iter().filter_map(|f|f["functionIndex"].as_u64().map(|i|(i,f))).collect::<BTreeMap<_,_>>();
 let mut entrypoints=BTreeMap::<u64,Vec<Value>>::new();for row in exports.iter().filter(|r|r["kind"]=="function"){if let Some(id)=row["index"].as_u64(){entrypoints.entry(id).or_default().push(json!({"exportName":row["name"],"originalExportSourceOffset":row["sourceOffset"]}));}}
 if let Some(row)=start{if let Some(id)=row["functionIndex"].as_u64(){entrypoints.entry(id).or_default().push(json!({"moduleStart":true,"originalSourceSpan":row["sourceSpan"]}));}}
 let mut results=vec![];let mut total_visits=0usize;let root_count=entrypoints.len();
 for (root,names) in entrypoints.into_iter().take(256){check(cancel)?;let mut queue=std::collections::VecDeque::from([root]);let mut seen=BTreeSet::new();let mut imported=BTreeSet::new();let mut effects=BTreeMap::<String,Value>::new();let mut parent=BTreeMap::<u64,(u64,u64)>::new();let mut dynamic=0usize;let mut complete=true;let mut direct_edge_count=0usize;
   while let Some(node)=queue.pop_front(){check(cancel)?;if total_visits>=262144||seen.len()>=MAX_ITEMS{complete=false;break;}if !seen.insert(node){continue;}total_visits+=1;
    if let Some(label)=imports.get(&node){imported.insert(node);effects.entry("imported-function-dependency".into()).or_insert_with(||json!({"actualFunctionIndex":node,"actualImportedName":label}));continue;}
    let Some(f)=by_index.get(&node)else{complete=false;continue;};if f["boundedInstructionDecodeComplete"]!=true{complete=false;}
    for event in f["structuralEvents"].as_array().into_iter().flatten(){let Some(kind)=event["kind"].as_str()else{continue;};
     if matches!(kind,"dynamic-table-call"|"dynamic-reference-call"){dynamic+=1;}
     if matches!(kind,"global-read"|"global-write"|"linear-memory-read"|"linear-memory-write"|"linear-memory-init"|"linear-memory-copy"|"linear-memory-fill"|"memory-growth-request"|"memory-size-query"|"dynamic-table-call"|"dynamic-reference-call"){effects.entry(kind.to_owned()).or_insert_with(||json!({"actualFunctionIndex":node,"exactOriginalInstructionSpan":event["sourceSpan"],"actualStaticInstructionKind":kind}));}
    }
    for edge in adjacency.get(&node).into_iter().flatten(){direct_edge_count+=1;if let Some(to)=edge["targetFunctionIndex"].as_u64(){if to!=root&&!parent.contains_key(&to)&&!seen.contains(&to){parent.insert(to,(node,edge["sourceOffset"].as_u64().unwrap_or(0)));}if !seen.contains(&to){queue.push_back(to);}}}
   }
   let mut imported_witnesses=vec![];for node in imported.iter().take(64){let mut chain=vec![];let mut at=*node;for _ in 0..MAX_ITEMS{if at==root{break;}if let Some(&(from,offset))=parent.get(&at){chain.push(json!({"sourceFunctionIndex":from,"targetFunctionIndex":at,"exactOriginalCallSourceOffset":offset}));at=from;}else{break;}}
     chain.reverse();imported_witnesses.push(json!({"actualOriginalImportedFunctionIndex":node,"actualOriginalImportedName":imports.get(node),"actualStaticCallPathWitness":chain,"pathFromEntryEstablished":at==root}));
   }
   results.push(json!({"entryFunctionIndex":root,"actualOriginalEntryNames":names,"actualReachableFunctionIndexes":seen,"actualStaticCallEdgeCount":direct_edge_count,"actualPotentialImportedFunctionDependencies":imported_witnesses,"omittedImportedDependencyWitnessCount":imported.len().saturating_sub(64),"actualPotentialSourceOperationClasses":effects,"runtimeIndirectCallFrontiersObserved":dynamic,"boundedStaticGraphClosureComplete":complete,"runtimeInvocationOrSideEffectEstablished":false,"actualProgramSemanticsRecovered":false}));
 }
 Ok(json!({"actualEntryScopeReachability":results,"actualObservedEntryScopeCount":root_count,"totalBoundedFunctionVisits":total_visits,"completeExportEntrypointCoverage":root_count<=256&&total_visits<262144,"dynamicDispatchResolved":false}))
}
pub(super) fn analyze(bytes:&[u8],cancel:&AtomicBool)->Result<Value,String>{
 let mut types=vec![];let mut type_coverage=true;let mut imports=vec![];let mut exports=vec![];
 let mut imported_function_types=vec![];let mut defined_types=vec![];let mut functions=vec![];let mut custom=vec![];
 let mut direct_edges=vec![];let mut unresolved=0usize;let mut operators=0usize;let mut events=0usize;
 let mut start=None;let mut declared_code=None;let mut memory=vec![];let mut table=vec![];let mut global=vec![];let mut code_complete=true;let mut observed_core=false;
 for section in Parser::new(0).parse_all(bytes){check(cancel)?;match section.map_err(err)?{
  Payload::Version{num,encoding,..}=>{if encoding!=Encoding::Module||num!=1{return Err("E_UNSUPPORTED: WebAssembly component or unsupported core version".into());}observed_core=true;},
  Payload::TypeSection(reader)=>{cap(reader.count()as usize)?;for row in reader.into_iter_err_on_gc_types(){check(cancel)?;match row{Ok(t)=>types.push(signature(&t)),Err(_)=>{type_coverage=false;types.clear();break;}}}},
  Payload::ImportSection(reader)=>{cap(reader.count()as usize)?;for row in reader.into_iter_with_offsets(){check(cancel)?;let (offset,import)=row.map_err(err)?;if import.name.len()>4096||import.module.len()>4096{return Err("E_RESOURCE: original WebAssembly import name extent".into());}
    let mut entry=json!({"name":format!("{}::{}",import.module,import.name),"module":import.module,"field":import.name,"sourceOffset":offset,"interface":import_type(import.ty)});
    if let TypeRef::Func(i)=import.ty{entry["functionIndex"]=json!(imported_function_types.len());entry["typeIndex"]=json!(i);imported_function_types.push(i);}
    imports.push(entry);
  }},
  Payload::FunctionSection(reader)=>{cap(reader.count()as usize)?;for row in reader{defined_types.push(row.map_err(err)?);}},
  Payload::ExportSection(reader)=>{cap(reader.count()as usize)?;for row in reader.into_iter_with_offsets(){let (offset,e)=row.map_err(err)?;if e.name.len()>4096{return Err("E_RESOURCE: original WebAssembly export name extent".into());}exports.push(json!({"name":e.name,"kind":kind(e.kind),"index":e.index,"sourceOffset":offset}));}},
  Payload::MemorySection(reader)=>{cap(reader.count()as usize)?;for row in reader.into_iter_with_offsets(){let (offset,t)=row.map_err(err)?;memory.push(json!({"sourceOffset":offset,"declaredType":format!("{t:?}")}));}},
  Payload::TableSection(reader)=>{cap(reader.count()as usize)?;for row in reader.into_iter_with_offsets(){let (offset,t)=row.map_err(err)?;table.push(json!({"sourceOffset":offset,"declaredType":format!("{:?}",t.ty)}));}},
  Payload::GlobalSection(reader)=>{cap(reader.count()as usize)?;for row in reader.into_iter_with_offsets(){let (offset,t)=row.map_err(err)?;global.push(json!({"sourceOffset":offset,"declaredType":format!("{:?}",t.ty)}));}},
  Payload::StartSection{func,range}=>start=Some(json!({"functionIndex":func,"sourceSpan":[range.start,range.end],"actualExecutionEstablished":false})),
  Payload::CodeSectionStart{count,..}=>{cap(count as usize)?;declared_code=Some(count);},
  Payload::CodeSectionEntry(body)=>{
   let idx=imported_function_types.len()+functions.len();cap(functions.len()+1)?;
   let range=body.range();let raw=bytes.get(range.clone()).ok_or("E_WASM: original function body outside input")?;let mut reader=body.get_operators_reader().map_err(err)?;
   let entry=reader.original_position();let mut stack=vec![Frame{start:entry,kind:"function"}];let mut flow=vec![];let mut complete=true;let mut local_count=0usize;
   while !reader.eof(){check(cancel)?;if operators>=MAX_OPERATORS||events>=MAX_EVENTS{complete=false;code_complete=false;break;}let (op,at)=reader.read_with_offset().map_err(err)?;operators+=1;local_count+=1;let end=reader.original_position();
    let mut event=match op{
     Operator::Block{..}=>{stack.push(Frame{start:at,kind:"block"});Some(json!({"kind":"block-enter"}))},
     Operator::Loop{..}=>{stack.push(Frame{start:at,kind:"loop"});Some(json!({"kind":"loop-enter"}))},
     Operator::If{..}=>{stack.push(Frame{start:at,kind:"if"});Some(json!({"kind":"conditional-enter"}))},
     Operator::TryTable{..}|Operator::Try{..}=>{stack.push(Frame{start:at,kind:"exception-block"});Some(json!({"kind":"exception-control-enter","exceptionHandlersNotFullyModeled":true}))},
     Operator::Catch{tag_index}=>Some(json!({"kind":"exception-catch","tagIndex":tag_index,"lexicalControlOpenerSourceOffset":stack.last().map(|f|f.start)})),
     Operator::CatchAll=>Some(json!({"kind":"exception-catch-all","lexicalControlOpenerSourceOffset":stack.last().map(|f|f.start)})),
     Operator::Delegate{relative_depth}=>{let opener=stack.pop();Some(json!({"kind":"exception-delegate","relativeDepth":relative_depth,"openerSourceOffset":opener.map(|f|f.start),"runtimeTargetUnresolved":true}))},
     Operator::Else=>Some(json!({"kind":"conditional-else","lexicalControlOpenerSourceOffset":stack.last().map(|f|f.start)})),
     Operator::End=>{let opener=stack.pop();Some(json!({"kind":"lexical-end","openerSourceOffset":opener.map(|f|f.start)}))},
     Operator::Br{relative_depth}=>Some(json!({"kind":"direct-lexical-branch","target":target(&stack,relative_depth)})),
     Operator::BrIf{relative_depth}=>Some(json!({"kind":"conditional-lexical-branch","target":target(&stack,relative_depth)})),
     Operator::BrTable{targets}=>{let mut choices=vec![];for t in targets.targets().take(MAX_ITEMS){choices.push(target(&stack,t.map_err(err)?));}Some(json!({"kind":"indexed-lexical-branch","targets":choices,"default":target(&stack,targets.default()),"completeTargetTable":targets.len()as usize<=MAX_ITEMS}))},
     Operator::Call{function_index}|Operator::ReturnCall{function_index}=>{direct_edges.push(json!({"callerFunctionIndex":idx,"targetFunctionIndex":function_index,"sourceOffset":at}));Some(json!({"kind":"direct-indexed-call","targetFunctionIndex":function_index}))},
     Operator::CallIndirect{type_index,table_index}|Operator::ReturnCallIndirect{type_index,table_index}=>{unresolved+=1;Some(json!({"kind":"dynamic-table-call","typeIndex":type_index,"tableIndex":table_index,"runtimeTargetUnresolved":true}))},
     Operator::CallRef{type_index}|Operator::ReturnCallRef{type_index}=>{unresolved+=1;Some(json!({"kind":"dynamic-reference-call","typeIndex":type_index,"runtimeTargetUnresolved":true}))},
     Operator::GlobalGet{global_index}=>Some(json!({"kind":"global-read","globalIndex":global_index})),
     Operator::GlobalSet{global_index}=>Some(json!({"kind":"global-write","globalIndex":global_index})),
     Operator::I32Load{memarg}|Operator::I64Load{memarg}|Operator::F32Load{memarg}|Operator::F64Load{memarg}|Operator::I32Load8S{memarg}|Operator::I32Load8U{memarg}|Operator::I32Load16S{memarg}|Operator::I32Load16U{memarg}|Operator::I64Load8S{memarg}|Operator::I64Load8U{memarg}|Operator::I64Load16S{memarg}|Operator::I64Load16U{memarg}|Operator::I64Load32S{memarg}|Operator::I64Load32U{memarg}=>Some(json!({"kind":"linear-memory-read","memoryIndex":memarg.memory,"staticByteOffset":memarg.offset,"alignmentExponent":memarg.align,"runtimeAddressUnresolved":true})),
     Operator::I32Store{memarg}|Operator::I64Store{memarg}|Operator::F32Store{memarg}|Operator::F64Store{memarg}|Operator::I32Store8{memarg}|Operator::I32Store16{memarg}|Operator::I64Store8{memarg}|Operator::I64Store16{memarg}|Operator::I64Store32{memarg}=>Some(json!({"kind":"linear-memory-write","memoryIndex":memarg.memory,"staticByteOffset":memarg.offset,"alignmentExponent":memarg.align,"runtimeAddressUnresolved":true})),
     Operator::MemoryInit{data_index,mem}=>Some(json!({"kind":"linear-memory-init","memoryIndex":mem,"dataSegmentIndex":data_index,"runtimeAddressUnresolved":true})),
     Operator::MemoryCopy{dst_mem,src_mem}=>Some(json!({"kind":"linear-memory-copy","sourceMemoryIndex":src_mem,"destinationMemoryIndex":dst_mem,"runtimeAddressUnresolved":true})),
     Operator::MemoryFill{mem}=>Some(json!({"kind":"linear-memory-fill","memoryIndex":mem,"runtimeAddressUnresolved":true})),
     Operator::MemoryGrow{mem}=>Some(json!({"kind":"memory-growth-request","memoryIndex":mem})),
     Operator::MemorySize{mem}=>Some(json!({"kind":"memory-size-query","memoryIndex":mem})),
     Operator::Return=>Some(json!({"kind":"explicit-return"})),
     Operator::Unreachable=>Some(json!({"kind":"declared-unreachable-instruction"})),
     _=>None,
    };
    if let Some(ref mut e)=event{e["sourceSpan"]=json!([at,end]);flow.push(e.clone());events+=1;}
   }
   if complete&&!stack.is_empty(){code_complete=false;complete=false;}
   functions.push(json!({"functionIndex":idx,"typeIndex":defined_types.get(idx-imported_function_types.len()),"originalBodySourceSpan":[range.start,range.end],"originalInstructionBytesSha256":digest(raw),"actualInstructionBoundariesVisited":local_count,"boundedInstructionDecodeComplete":complete,"structuralEvents":flow}));
  },
  Payload::CustomSection(section)=>{if custom.len()<256&&section.name().len()<=4096{let r=section.range();custom.push(json!({"name":section.name(),"sourceSpan":[r.start,r.end],"originalSectionSha256":digest(bytes.get(r).ok_or("E_WASM: original custom section extent")?)}));}},
  _=>{}
 }}
 if !observed_core||declared_code.unwrap_or(0)as usize!=defined_types.len()||functions.len()!=defined_types.len(){return Err("E_WASM: original function/code index-space extent mismatch".into());}
 let mut type_indexes=imported_function_types.clone();type_indexes.extend_from_slice(&defined_types);
 if type_coverage&&type_indexes.iter().any(|&i|i as usize>=types.len()){return Err("E_WASM: original function type index out of bounds".into());}
 let mut imported_names=BTreeMap::new();for row in &mut imports{if let Some(i)=row["functionIndex"].as_u64(){imported_names.insert(i,row["name"].clone());if let Some(t)=row["typeIndex"].as_u64().and_then(|n|types.get(n as usize)){row["declaredSignature"]=t.clone();}}}
 let mut exported_names=BTreeMap::<u64,BTreeSet<String>>::new();for row in &mut exports{if row["kind"]=="function"{let i=row["index"].as_u64().unwrap();let ty=*type_indexes.get(i as usize).ok_or("E_WASM: function export index")?;row["declaredSignature"]=types.get(ty as usize).cloned().unwrap_or(Value::Null);exported_names.entry(i).or_default().insert(row["name"].as_str().unwrap_or("").to_owned());}}
 for function in &mut functions{let i=function["functionIndex"].as_u64().unwrap();function["observedExportNames"]=json!(exported_names.get(&i));if let Some(t)=function["typeIndex"].as_u64().and_then(|n|types.get(n as usize)){function["declaredSignature"]=t.clone();}}
 for edge in &mut direct_edges{let to=edge["targetFunctionIndex"].as_u64().unwrap();if to as usize>=type_indexes.len(){return Err("E_WASM: direct call index out of bounds".into());}edge["actualImportedTargetName"]=imported_names.get(&to).cloned().unwrap_or(Value::Null);edge["actualExportedTargetNames"]=json!(exported_names.get(&to));edge["runtimeInvocationEstablished"]=json!(false);}
 let static_entry_graph=reachability(&functions,&direct_edges,&imported_names,&exports,&start,cancel)?;
 Ok(json!({"format":"WASM","architecture":"WebAssembly-core","machineCode":"wasm-indexed-bytecode","originalArtifactSha256":digest(bytes),"declaredFunctionTypes":types,"completeClassicFunctionTypeCoverage":type_coverage,"imports":imports,"exports":exports,"definedMemory":memory,"definedTables":table,"definedGlobals":global,"startFunction":start,"customSections":custom,"wasmFunctions":functions,"actualDirectCallGraph":direct_edges,"sourceBoundStaticEntryReachability":static_entry_graph,"unresolvedIndirectOrReferenceCallsObserved":unresolved,"actualInstructionBoundariesVisited":operators,"boundedInstructionBoundaryObservationComplete":code_complete,"allControlProposalsModeled":false,"wasmModuleValidationEstablished":false,"decompiledSemanticsEstablished":false,"dynamicTargetsResolved":false,"externalEffectsAuthorized":false,"executed":false,"behavioralCompatibilityEstablished":false}))
}
