//! Static, source-pinned compatibility/reverse-engineering evidence for
//! owner-selected original artifacts. No code execution, filesystem access,
//! exploit generation, decryption, bypass or inferred credential authority.
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},io::{Cursor,Read},sync::atomic::{AtomicBool,Ordering}};
#[path="binary_compatibility/elf_interfaces.rs"] mod elf_interfaces;
#[path="binary_compatibility/interface_graph.rs"] mod interface_graph;
#[path="binary_compatibility/source_linkage.rs"] mod source_linkage;
#[path="binary_compatibility/dex_behavior.rs"] mod dex_behavior;
const MAX_BYTES:usize=32<<20;
const MAX_ENTRIES:usize=8192;
const MAX_NAMES:usize=32768;
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: static binary analysis".into())}else{Ok(())}}
fn span(b:&[u8],p:usize,n:usize)->Result<&[u8],String>{b.get(p..p.checked_add(n).ok_or("E_FORMAT: integer overflow")?).ok_or("E_FORMAT: original source span outside artifact".into())}
fn number(b:&[u8],p:usize,n:usize,le:bool)->Result<u64,String>{if ![1,2,4,8].contains(&n){return Err("E_FORMAT: integer width".into());}let mut x=0u64;for(i,v)in span(b,p,n)?.iter().enumerate(){x|=(*v as u64)<<(8*if le{i}else{n-i-1});}Ok(x)}
fn us(x:u64)->Result<usize,String>{usize::try_from(x).map_err(|_|"E_RESOURCE: source integer exceeds host extent".into())}
fn add(a:usize,b:usize)->Result<usize,String>{a.checked_add(b).ok_or("E_FORMAT: original offset overflow".into())}
fn mul(a:usize,b:usize)->Result<usize,String>{a.checked_mul(b).ok_or("E_FORMAT: original table extent overflow".into())}
fn text(b:&[u8],p:usize,limit:usize)->Result<String,String>{let x=b.get(p..).ok_or("E_FORMAT: string source offset")?;let end=x.iter().take(limit).position(|v|*v==0).ok_or("E_FORMAT: unbounded original string")?;Ok(String::from_utf8_lossy(&x[..end]).into_owned())}
fn pin(b:&[u8])->String{crate::voice::scorer::sha256(b)}
fn artifact(q:&Value)->Result<Vec<u8>,String>{
 let s=q["artifactHex"].as_str().ok_or("E_INPUT: exact original artifact bytes as hex")?;
 if s.len()%2!=0||s.is_empty()||s.len()/2>MAX_BYTES{return Err("E_RESOURCE: bounded static original artifact extent".into());}
 let nib=|c:u8|match c{b'0'..=b'9'=>Some(c-b'0'),b'a'..=b'f'=>Some(c-b'a'+10),b'A'..=b'F'=>Some(c-b'A'+10),_=>None};
 let mut b=Vec::with_capacity(s.len()/2);for x in s.as_bytes().chunks_exact(2){b.push(nib(x[0]).ok_or("E_INPUT: nonhex artifact byte")?<<4|nib(x[1]).ok_or("E_INPUT: nonhex artifact byte")?);}
 if q["artifactSha256"].as_str()!=Some(pin(&b).as_str()){return Err("E_EVIDENCE: exact reviewed artifact identity changed".into());}Ok(b)
}
#[derive(Clone)]struct Section{name:String,address:u64,offset:usize,size:usize,kind:u32,link:usize,entry_size:usize,flags:u64}
fn section_view(s:&Section)->Value{json!({"name":s.name,"virtualAddress":s.address,"sourceOffset":s.offset,"fileBytes":s.size,"kind":s.kind,"flags":s.flags})}
fn sign_extend(v:u32,bits:u32)->i64{((v as i64)<<(64-bits))>>(64-bits)}
fn aarch64_control(b:&[u8],sections:&[Section],symbols:&[Value],le:bool,c:&AtomicBool)->Result<Value,String>{
 let mut functions=vec![];let mut total=0usize;let mut flow_budget=32768usize;let symbol_index=super::binary_flow::symbol_index(symbols);
 for sym in symbols.iter().filter(|x|x["symbolType"]==2).take(4096){
  check(c)?;let index=us(sym["sectionIndex"].as_u64().unwrap_or(u64::MAX))?;let Some(section)=sections.get(index)else{continue;};
  let addr=sym["virtualAddress"].as_u64().unwrap_or(0);let n=us(sym["declaredBytes"].as_u64().unwrap_or(0))?;
  if section.flags&4==0||n==0||n%4!=0||n>4<<20||addr%4!=0{continue;}
  let Some(delta)=addr.checked_sub(section.address)else{continue;};let offset=us(delta)?;
  if offset.checked_add(n).is_none_or(|v|v>section.size){continue;}let start=add(section.offset,offset)?;span(b,start,n)?;
  if total.checked_add(n/4).is_none_or(|v|v>1_000_000){break;}total+=n/4;
  let mut edges=vec![];let mut leaders=BTreeSet::from([addr]);
  for j in (0..n).step_by(4){check(c)?;let pc=addr.checked_add(j as u64).ok_or("E_ELF: function address overflow")?;let w=number(b,start+j,4,le)?as u32;
   let direct=if w&0xfc000000==0x94000000{Some(("direct-call",sign_extend(w&0x3ffffff,26)*4,true))}
    else if w&0xfc000000==0x14000000{Some(("direct-branch",sign_extend(w&0x3ffffff,26)*4,false))}
    else if w&0xff000010==0x54000000||w&0x7e000000==0x34000000{Some(("conditional-branch",sign_extend((w>>5)&0x7ffff,19)*4,true))}
    else if w&0x7e000000==0x36000000{Some(("conditional-bit-branch",sign_extend((w>>5)&0x3fff,14)*4,true))}else{None};
   if let Some((kind,delta,fallthrough))=direct{
    let target=pc.checked_add_signed(delta);if let Some(t)=target{if t>=addr&&t-addr<n as u64{leaders.insert(t);}}
    if fallthrough&&j+4<n{leaders.insert(pc+4);}
    if edges.len()<MAX_NAMES{edges.push(json!({"sourceAddress":pc,"sourceOffset":start+j,"instructionWord":w,"kind":kind,"directTargetAddress":target,"possibleFallthrough":fallthrough}));}
   }else{
    let op=w&0xfffffc1f;let kind=match op{0xd61f0000=>Some("indirect-branch"),0xd63f0000=>Some("indirect-call"),0xd65f0000=>Some("return"),_=>None};
    if let Some(kind)=kind{if kind=="indirect-call"&&j+4<n{leaders.insert(pc+4);}if edges.len()<MAX_NAMES{edges.push(json!({"sourceAddress":pc,"sourceOffset":start+j,"instructionWord":w,"kind":kind,"directTargetAddress":null,"register":(w>>5)&31,"dynamicTargetEstablished":false}));}}
   }
  }
  let words=span(b,start,n)?.chunks_exact(4).map(|x|if le{u32::from_le_bytes(x.try_into().unwrap())}else{u32::from_be_bytes(x.try_into().unwrap())}).collect::<Vec<_>>();
  let structural_flow=super::binary_flow::function(&words,addr,start,&symbol_index,&mut flow_budget,c)?;
  functions.push(json!({"symbol":sym["name"],"originalFunctionAddress":addr,"sourceOffset":start,"declaredBytes":n,"candidateBasicBlockStarts":leaders,"observedControlTransferInstructions":edges,"allDeclaredInstructionWordsVisited":true,"dataInExecutableSectionRuledOut":false,"sourceStructuralFlow":structural_flow}));
 }
 Ok(json!({"architecture":"AArch64","actualFunctionSymbolRangesAnalyzed":functions.len(),"actualFixedWidthInstructionWordsVisited":total,"functionControlFlow":functions,"dynamicTargetsResolved":false,"decompiledSemanticsEstablished":false}))
}
fn elf(b:&[u8],c:&AtomicBool)->Result<Value,String>{
 let class=*span(b,4,1)?.first().unwrap();let le=match span(b,5,1)?[0]{1=>true,2=>false,_=>return Err("E_ELF: byte order".into())};
 if ![1,2].contains(&class)||span(b,6,1)?[0]!=1{return Err("E_ELF: unsupported original class/version".into());}
 let wide=class==2;let read=|p,n|number(b,p,n,le);let word=if wide{8}else{4};
 let machine=read(18,2)?;let kind=read(16,2)?;let entry=read(24,word)?;
 let phoff=us(read(if wide{32}else{28},word)?)?;let shoff=us(read(if wide{40}else{32},word)?)?;
 let phsize=us(read(if wide{54}else{42},2)?)?;let phnum=us(read(if wide{56}else{44},2)?)?;
 let shsize=us(read(if wide{58}else{46},2)?)?;let shnum=us(read(if wide{60}else{48},2)?)?;let shstr=us(read(if wide{62}else{50},2)?)?;
 if phnum>MAX_ENTRIES||shnum>MAX_ENTRIES||phnum>0&&phsize<if wide{56}else{32}||shnum>0&&shsize<if wide{64}else{40}{return Err("E_ELF: invalid original table extent".into());}
 let mut segments=vec![];
 for i in 0..phnum{check(c)?;let p=add(phoff,mul(i,phsize)?)?;span(b,p,phsize)?;
  let t=read(p,4)?;let(offset,address,files,mem,flags)=if wide{(read(p+8,8)?,read(p+16,8)?,read(p+32,8)?,read(p+40,8)?,read(p+4,4)?)}else{(read(p+4,4)?,read(p+8,4)?,read(p+16,4)?,read(p+20,4)?,read(p+24,4)?)};
  if files>0{span(b,us(offset)?,us(files)?)?;}segments.push(json!({"type":t,"sourceOffset":offset,"virtualAddress":address,"fileBytes":files,"memoryBytes":mem,"flags":flags}));
 }
 let mut names=vec![];let mut sections=vec![];
 for i in 0..shnum{check(c)?;let p=add(shoff,mul(i,shsize)?)?;span(b,p,shsize)?;
  let name=us(read(p,4)?)?;let kind=read(p+4,4)?as u32;
  let(flags,address,offset,size,link,entsize)=if wide{(read(p+8,8)?,read(p+16,8)?,read(p+24,8)?,read(p+32,8)?,read(p+40,4)?,read(p+56,8)?)}else{(read(p+8,4)?,read(p+12,4)?,read(p+16,4)?,read(p+20,4)?,read(p+24,4)?,read(p+36,4)?)};
  let(offset,size)=(us(offset)?,us(size)?);if kind!=8&&size>0{span(b,offset,size)?;}
  names.push(name);sections.push(Section{name:String::new(),address,offset,size,kind,link:us(link)?,entry_size:us(entsize)?,flags});
 }
 if let Some(strtab)=sections.get(shstr){let table=span(b,strtab.offset,strtab.size)?;for(i,s)in sections.iter_mut().enumerate(){s.name=text(table,names[i],4096).unwrap_or_else(|_|format!("<section-{i}>"));}}
 let mut symbols=vec![];let mut imports=BTreeSet::new();let mut exports=BTreeSet::new();let mut needed=BTreeSet::new();
 for s in &sections{
  if [2,11].contains(&s.kind){
   let Some(strings)=sections.get(s.link)else{continue;};let table=span(b,strings.offset,strings.size)?;
   let w=if wide{24}else{16};if s.entry_size<w||s.size%s.entry_size!=0{continue;}
   for i in 0..s.size/s.entry_size{check(c)?;if symbols.len()>=MAX_NAMES{break;}let p=add(s.offset,mul(i,s.entry_size)?)?;
    let name=us(read(p,4)?)?;if name==0{continue;}let text=match text(table,name,4096){Ok(v)if!v.is_empty()=>v,_=>continue};
    let (info,section,value,size)=if wide{(read(p+4,1)?,read(p+6,2)?,read(p+8,8)?,read(p+16,8)?)}else{(read(p+12,1)?,read(p+14,2)?,read(p+4,4)?,read(p+8,4)?)};
    if info>>4>0{if section==0{imports.insert(text.clone());}else if s.kind==11{exports.insert(text.clone());}}
    symbols.push(json!({"name":text,"table":s.name,"sourceOffset":p,"symbolType":info&15,"binding":info>>4,"sectionIndex":section,"virtualAddress":value,"declaredBytes":size}));
   }
  }else if s.kind==6{
   let Some(strings)=sections.get(s.link)else{continue;};let table=span(b,strings.offset,strings.size)?;
   let w=word*2;if s.entry_size<w||s.size%s.entry_size!=0{continue;}
   for i in 0..(s.size/s.entry_size).min(MAX_ENTRIES){check(c)?;let p=add(s.offset,mul(i,s.entry_size)?)?;if read(p,word)?==1{if let Ok(name)=text(table,us(read(p+word,word)?)?,4096){needed.insert(name);}}}
  }
 }
 let branch_graph=if machine==183{Some(aarch64_control(b,&sections,&symbols,le,c)?)}else{None};
 Ok(json!({"format":"ELF","classBits":word*8,"byteOrder":if le{"little"}else{"big"},"machineCode":machine,"fileType":kind,"entryVirtualAddress":entry,"segments":segments,"sections":sections.iter().map(section_view).collect::<Vec<_>>(),"symbols":symbols,"imports":imports,"exports":exports,"linkedLibraries":needed,"symbolIndexComplete":shnum>0,"sourceBoundControlTransferDecode":branch_graph,"disassemblyPerformed":machine==183,"sourceBehaviorEstablished":false}))
}
fn pe_rva(sections:&[Section],rva:u64,n:usize,b:&[u8])->Result<usize,String>{
 for s in sections{if let Some(delta)=rva.checked_sub(s.address){if delta<s.size as u64{let p=add(s.offset,us(delta)?)?;if us(delta)?.checked_add(n).is_some_and(|v|v<=s.size){span(b,p,n)?;return Ok(p);}}}}
 Err("E_PE: address not backed by original section bytes".into())
}
fn pe(b:&[u8],c:&AtomicBool)->Result<Value,String>{
 let r=|p,n|number(b,p,n,true);let pe=us(r(60,4)?)?;if span(b,pe,4)?!=b"PE\0\0"{return Err("E_PE: missing original signature".into());}
 let h=add(pe,4)?;let machine=r(h,2)?;let n=us(r(h+2,2)?)?;let optional=us(r(h+16,2)?)?;let o=add(h,20)?;span(b,o,optional)?;
 let magic=r(o,2)?;let wide=magic==0x20b;if !wide&&magic!=0x10b{return Err("E_PE: original optional header class".into());}
 let min=if wide{112}else{96};if n>MAX_ENTRIES||optional<min{return Err("E_PE: invalid original section/header extent".into());}
 let entry=r(o+16,4)?;let base=r(o+if wide{24}else{28},if wide{8}else{4})?;let subsystem=r(o+68,2)?;
 let dircount=us(r(o+if wide{108}else{92},4)?)?.min((optional-min)/8);let mut dirs=vec![];
 for i in 0..dircount{dirs.push((r(o+min+i*8,4)?,r(o+min+i*8+4,4)?));}
 let table=add(o,optional)?;let mut sections=vec![];
 for i in 0..n{check(c)?;let p=add(table,mul(i,40)?)?;let raw=span(b,p,8)?;let name=String::from_utf8_lossy(&raw[..raw.iter().position(|v|*v==0).unwrap_or(8)]).into_owned();
  let(address,size,offset)=(r(p+12,4)?,us(r(p+16,4)?)?,us(r(p+20,4)?)?);if size>0{span(b,offset,size)?;}
  sections.push(Section{name,address,offset,size,kind:0,link:0,entry_size:0,flags:r(p+36,4)?});}
 let mut deps=BTreeSet::new();let mut imports=vec![];let mut exports=vec![];
 if let Some(&(address,size))=dirs.get(1){if address>0&&size>=20{
  for i in 0..(size/20).min(MAX_ENTRIES as u64){check(c)?;let d=pe_rva(&sections,address+i*20,20,b)?;let thunk=r(d,4)?;let name=r(d+12,4)?;let first=r(d+16,4)?;if thunk==0&&name==0&&first==0{break;}
   let dll=text(b,pe_rva(&sections,name,1,b)?,4096)?;deps.insert(dll.clone());let start=if thunk>0{thunk}else{first};let w=if wide{8}else{4};let ordinal=1u64<<(w*8-1);
   for j in 0..MAX_ENTRIES{check(c)?;if imports.len()>=MAX_NAMES{break;}let t=pe_rva(&sections,start+j as u64*w as u64,w,b)?;let v=r(t,w)?;if v==0{break;}
    if v&ordinal!=0{imports.push(json!({"library":dll,"ordinal":v&0xffff,"sourceOffset":t}));}else{let p=pe_rva(&sections,v,3,b)?;imports.push(json!({"library":dll,"name":text(b,p+2,4096)?,"hint":r(p,2)?,"sourceOffset":t}));}
   }
  }
 }}
 if let Some(&(address,size))=dirs.first(){if address>0&&size>=40{
  let d=pe_rva(&sections,address,40,b)?;let base_ord=r(d+16,4)?;let count=r(d+24,4)?.min(MAX_NAMES as u64);let functions=r(d+28,4)?;let names=r(d+32,4)?;let ordinals=r(d+36,4)?;
  for i in 0..count{check(c)?;let p=pe_rva(&sections,names+i*4,4,b)?;let name=text(b,pe_rva(&sections,r(p,4)?,1,b)?,4096)?;let ordinal=r(pe_rva(&sections,ordinals+i*2,2,b)?,2)?;let target=r(pe_rva(&sections,functions+ordinal*4,4,b)?,4)?;let forwarder=if target>=address&&target<address.saturating_add(size){Some(text(b,pe_rva(&sections,target,1,b)?,4096)?)}else{None};exports.push(json!({"name":name,"ordinal":base_ord+ordinal,"relativeVirtualAddress":target,"actualOriginalForwardedExport":forwarder,"sourceOffset":p}));}
 }}
 let mut ranges=vec![];let mut unwind_unresolved=vec![];if let Some((at,size))=dirs.get(3).copied(){if at>0&&size>0{if machine==0x8664&&size%12==0{let count=(size/12).min(MAX_NAMES as u64);for i in 0..count{check(c)?;let p=pe_rva(&sections,at+i*12,12,b)?;let begin=r(p,4)?;let end=r(p+4,4)?;let unwind=r(p+8,4)?;let valid=end>begin&&sections.iter().any(|s|s.flags&0x20000000!=0&&begin>=s.address&&end.checked_sub(s.address).is_some_and(|d|d<=s.size as u64));if !valid{unwind_unresolved.push(json!({"originalFunctionRangeEntrySourceOffset":p,"originalBeginRva":begin,"originalEndRva":end,"actualFunctionRangeNotResolvedToExecutableSection":true}));continue;}let unwind_info=if unwind&1==0{pe_rva(&sections,unwind,4,b).ok().and_then(|u|Some(json!({"originalUnwindInfoSourceOffset":u,"actualVersion":r(u,1).ok()?&7,"actualUnwindFlags":r(u,1).ok()?>>3,"actualDeclaredPrologueBytes":r(u+1,1).ok()?,"actualDeclaredUnwindCodeCount":r(u+2,1).ok()?,"actualDeclaredFrameRegister":r(u+3,1).ok()?&15,"actualUnwindSemanticsFullyRecovered":false})))}else{None};let names=exports.iter().filter(|x|x["relativeVirtualAddress"]==begin&&x["actualOriginalForwardedExport"].is_null()).filter_map(|x|x["name"].as_str()).collect::<Vec<_>>();ranges.push(json!({"originalFunctionRangeEntrySourceSpan":[p,p+12],"originalBeginRelativeVirtualAddress":begin,"originalEndRelativeVirtualAddressExclusive":end,"actualOriginalUnwindDataRva":unwind,"actualOriginalUnwindMetadata":unwind_info,"observedExportNames":names,"observedExportName":if names.len()==1{Some(names[0])}else{None},"actualNativeFunctionBodySemanticsEstablished":false}));}if count<size/12{unwind_unresolved.push(json!({"actualOriginalUnwindRangeEntriesRemaining":size/12-count}));}}else{unwind_unresolved.push(json!({"actualOriginalMachine":machine,"originalExceptionDirectoryRva":at,"originalExceptionDirectoryBytes":size,"actualOriginalExceptionDirectoryEncodingUnresolved":true}));}}}
 // COFF symbol table entries retain declared type and exact source identity,
 // including auxiliary-entry extent. A missing table does not imply absence
 // of functions or source declarations.
 let mut coff_symbols=vec![];let symoff=us(r(h+8,4)?)?;let symcount=us(r(h+12,4)?)?;if symoff>0&&symcount>0{let extent=mul(symcount,18)?;span(b,symoff,extent)?;let strings=add(symoff,extent)?;let string_size=us(r(strings,4)?)?;if string_size<4{return Err("E_PE: COFF string table extent".into());}let string_table=span(b,strings,string_size)?;let mut i=0usize;while i<symcount&&coff_symbols.len()<MAX_NAMES{check(c)?;let p=add(symoff,mul(i,18)?)?;let raw=span(b,p,8)?;let name=if raw[..4]==[0,0,0,0]{text(string_table,us(r(p+4,4)?)?,4096)?}else{String::from_utf8_lossy(&raw[..raw.iter().position(|v|*v==0).unwrap_or(8)]).into_owned()};let aux=us(r(p+17,1)?)?;if i.checked_add(aux+1).is_none_or(|z|z>symcount){return Err("E_PE: original COFF auxiliary symbol extent".into());}coff_symbols.push(json!({"name":name,"originalCoffSymbolIndex":i,"originalCoffSymbolSourceSpan":[p,p+18],"originalSectionRelativeValue":r(p+8,4)?,"originalSectionNumber":r(p+12,2)?as u16 as i16,"actualOriginalCoffType":r(p+14,2)?,"actualOriginalStorageClass":r(p+16,1)?,"actualAuxiliaryRecordCount":aux,"actualOriginalFunctionSignatureEstablished":false}));i+=aux+1;}if i<symcount{unwind_unresolved.push(json!({"actualOriginalCoffSymbolEntriesRemaining":symcount-i}));}}
 Ok(json!({"format":"PE","classBits":if wide{64}else{32},"machineCode":machine,"imageBase":base,"entryRelativeVirtualAddress":entry,"subsystem":subsystem,"sections":sections.iter().map(section_view).collect::<Vec<_>>(),"imports":imports,"exports":exports,"linkedLibraries":deps,"actualOriginalPeFunctionRanges":ranges,"actualOriginalCoffSymbols":coff_symbols,"actualOriginalNativeMetadataUnresolved":unwind_unresolved,"disassemblyPerformed":false}))
}
fn uleb(b:&[u8],at:&mut usize)->Result<u32,String>{let mut n=0u32;for i in 0..5{let v=span(b,*at,1)?[0];*at=add(*at,1)?;if i==4&&v>15{return Err("E_DEX: oversized uleb128".into());}n|=((v&127)as u32)<<(i*7);if v&128==0{return Ok(n);}}Err("E_DEX: unterminated uleb128".into())}
fn dex_width(ins:&[u16],at:usize)->Option<usize>{let v=*ins.get(at)?;let op=v as u8;Some(match op{
 0=>match v>>8{0=>1,1=>4+2*(*ins.get(at+1)?as usize),2=>2+4*(*ins.get(at+1)?as usize),3=>{let width=*ins.get(at+1)?as usize;let n=*ins.get(at+2)?as usize|((*ins.get(at+3)?as usize)<<16);4+width.checked_mul(n)?.div_ceil(2)},_=>return None},
 1|4|7|0x0a..=0x12|0x1d|0x1e|0x21|0x27|0x28|0x7b..=0x8f|0xb0..=0xcf=>1,
 2|5|8|0x13|0x15|0x16|0x19|0x1a|0x1c|0x1f|0x20|0x22|0x23|0x29|0x2d..=0x3d|0x44..=0x6d|0x90..=0xaf|0xd0..=0xe2|0xfe|0xff=>2,
 3|6|9|0x14|0x17|0x1b|0x24..=0x26|0x2a..=0x2c|0x6e..=0x72|0x74..=0x78|0xfc|0xfd=>3,
 0x18=>5,0xfa|0xfb=>4,_=>return None})}
fn dex(b:&[u8],c:&AtomicBool)->Result<Value,String>{dex_with_focus(b,c,"",&Value::Null,None)}
fn dex_with_focus(b:&[u8],c:&AtomicBool,objective:&str,grant:&Value,selected:Option<u64>)->Result<Value,String>{
 let r=|p,n|number(b,p,n,true);span(b,0,112)?;if &b[..4]!=b"dex\n"||b[7]!=0||r(40,4)?!=0x12345678||r(32,4)?!=b.len()as u64||r(36,4)?!=112{return Err("E_DEX: unsupported original DEX header".into());}
 let table=|at,w|->Result<(usize,usize),String>{let n=us(r(at,4)?)?;let p=us(r(at+4,4)?)?;if n>250_000{return Err("E_RESOURCE: native DEX ID table".into());}span(b,p,mul(n,w)?)?;Ok((n,p))};
 let(sn,sp)=table(56,4)?;let(tn,tp)=table(64,4)?;let(pn,pp)=table(72,12)?;let(fn_count,fp)=table(80,8)?;let(mn,mp)=table(88,8)?;let(cn,cp)=table(96,32)?;
 let mut strings=vec![];let mut string_bytes=0usize;for i in 0..sn{check(c)?;let mut p=us(r(sp+i*4,4)?)?;uleb(b,&mut p)?;let value=text(b,p,32768).unwrap_or_else(|_|"<unavailable-string>".into());string_bytes=string_bytes.saturating_add(value.len());if string_bytes>32<<20{return Err("E_RESOURCE: DEX original string projection exceeds budget".into());}strings.push(value);}
 let get=|i:usize|strings.get(i).map(String::as_str).unwrap_or("<invalid-string-index>");
 let types=(0..tn).map(|i|r(tp+i*4,4).map(|n|get(n as usize))).collect::<Result<Vec<_>,_>>()?;
 let ty=|i:usize|types.get(i).copied().unwrap_or("<invalid-type-index>");
 let prototype=|i:usize|->Result<Value,String>{if i>=pn{return Err("E_DEX: prototype index".into());}let p=pp+i*12;let ret=ty(r(p+4,4)?as usize);let at=us(r(p+8,4)?)?;let mut args=vec![];if at!=0{let n=us(r(at,4)?)?;if n>4096{return Err("E_DEX: parameter extent".into());}span(b,at+4,mul(n,2)?)?;for j in 0..n{args.push(ty(r(at+4+2*j,2)?as usize));}}Ok(json!({"return":ret,"parameters":args}))};
 let mut methods=vec![];let mut method_text_budget=0usize;
 for i in 0..mn.min(MAX_NAMES){check(c)?;let p=mp+i*8;let row=json!({"methodIndex":i,"owner":ty(r(p,2)?as usize),"name":get(r(p+4,4)?as usize),"prototype":prototype(r(p+2,2)?as usize)?,"sourceOffset":p});
  method_text_budget=method_text_budget.saturating_add(row.to_string().len());if method_text_budget>8<<20{break;}methods.push(row);}
 let mut fields=vec![];for i in 0..fn_count.min(MAX_NAMES){check(c)?;let p=fp+i*8;fields.push(json!({"fieldIndex":i,"owner":ty(r(p,2)?as usize),"declaredType":ty(r(p+2,2)?as usize),"name":get(r(p+4,4)?as usize),"originalFieldIdSourceOffset":p}));}let mut classes=vec![];let mut calls=vec![];let mut code=vec![];let mut method_definitions=vec![];let mut field_definitions=vec![];let mut native_declarations=vec![];let mut method_flow=vec![];let mut behavior_grant=dex_behavior::Grant::new(grant);
 for i in 0..cn.min(MAX_NAMES){check(c)?;let p=cp+i*32;let class=ty(r(p,4)?as usize);let supertype=r(p+8,4)?;let mut d=us(r(p+24,4)?)?;
  let mut interfaces=vec![];let at=us(r(p+12,4)?)?;if at!=0{let n=us(r(at,4)?)?;span(b,at+4,mul(n,2)?)?;for i in 0..n{check(c)?;interfaces.push(ty(r(at+4+i*2,2)?as usize));}}classes.push(json!({"name":class,"superclass":if supertype==u32::MAX as u64{None}else{Some(ty(supertype as usize))},"declaredInterfaces":interfaces,"actualClassAccessFlags":r(p+4,4)?,"sourceOffset":p}));
  if d==0{continue;}let sf=uleb(b,&mut d)?;let inf=uleb(b,&mut d)?;let direct=uleb(b,&mut d)?;let virt=uleb(b,&mut d)?;
  if sf as u64+inf as u64+direct as u64+virt as u64>MAX_NAMES as u64{return Err("E_DEX: per-class source member extent".into());}
  for(is_static,count)in [(true,sf),(false,inf)]{let mut fid=0u32;for _ in 0..count{let start=d;fid=fid.checked_add(uleb(b,&mut d)?).ok_or("E_DEX: field index overflow")?;let flags=uleb(b,&mut d)?;if fid as usize>=fn_count{return Err("E_DEX: field definition index outside original table".into());}if field_definitions.len()<MAX_NAMES{field_definitions.push(json!({"fieldIndex":fid,"owner":class,"actualStaticField":is_static,"actualOriginalAccessFlags":flags,"originalSourceSpan":[start,d]}));}}}
  for (direct_call,count) in [(true,direct),(false,virt)]{let mut mid=0u32;for _ in 0..count{check(c)?;let start=d;mid=mid.checked_add(uleb(b,&mut d)?).ok_or("E_DEX: method index overflow")?;let flags=uleb(b,&mut d)?;let off=uleb(b,&mut d)?as usize;if mid as usize>=mn{return Err("E_DEX: method index exceeds original table".into());}let method=mp+mid as usize*8;let declared=json!({"methodIndex":mid,"owner":ty(r(method,2)?as usize),"name":get(r(method+4,4)?as usize),"prototype":prototype(r(method+2,2)?as usize)?,"originalMethodIdSourceOffset":method,"originalDefinitionSourceSpan":[start,d],"actualOriginalAccessFlags":flags,"actualNativeDeclaration":flags&0x100!=0,"actualAbstractDeclaration":flags&0x400!=0,"actualStaticDeclaration":flags&8!=0,"actualDirectDeclaration":direct_call,"actualCodeItemPresent":off!=0});if declared["actualNativeDeclaration"]==true&&native_declarations.len()<MAX_NAMES{native_declarations.push(declared.clone());}if method_definitions.len()<MAX_NAMES{method_definitions.push(declared.clone());}if off==0{continue;}
   span(b,off,16)?;let n=us(r(off+12,4)?)?;if n>1_000_000{return Err("E_DEX: code item source extent".into());}span(b,off+16,mul(n,2)?)?;
   let ins=(0..n).map(|j|r(off+16+j*2,2).map(|v|v as u16)).collect::<Result<Vec<_>,_>>()?;
   let mut at=0;let mut complete=true;while at<n{check(c)?;let Some(w)=dex_width(&ins,at)else{complete=false;break;};if w==0||at.checked_add(w).is_none_or(|v|v>n){complete=false;break;}
    let op=ins[at]as u8;if matches!(op,0x6e..=0x72|0x74..=0x78|0xfa|0xfb)&&calls.len()<MAX_NAMES{let target=ins[at+1]as usize;if target<mn{calls.push(json!({"callerMethod":mid,"referencedMethod":target,"opcode":op,"sourceOffset":off+16+at*2,"edgeKind":"observed-static-invoke-reference-not-resolved-dispatch"}));}}at+=w;
   }
   if code.len()<MAX_NAMES{code.push(json!({"methodIndex":mid,"flags":flags,"codeSourceOffset":off,"declaredCodeUnits":n,"originalInstructionBytesSha256":pin(span(b,off+16,mul(n,2)?)?),"registerCount":r(off,2)?,"instructionBoundaryCoverageComplete":complete}));}
  }}
 }
 let declared=method_definitions.iter().filter_map(|row|Some((row["methodIndex"].as_u64()?,row))).collect::<BTreeMap<_,_>>();
 let terms=|s:&str|{let mut split=String::new();let mut lower=false;for ch in s.chars(){if !ch.is_alphanumeric(){split.push(' ');lower=false;}else{if lower&&ch.is_uppercase(){split.push(' ');}split.extend(ch.to_lowercase());lower=ch.is_lowercase();}}split.split_whitespace().map(str::to_owned).collect::<BTreeSet<_>>()};
 let wanted=terms(objective);let mut focus=code.iter().filter_map(|row|{let id=row["methodIndex"].as_u64()?;let d=*declared.get(&id)?;if selected.is_some_and(|x|x!=id){return None;}let words=terms(&format!("{} {}",d["owner"].as_str().unwrap_or(""),d["name"].as_str().unwrap_or("")));let score=words.intersection(&wanted).count()+usize::from(d["name"].as_str().is_some_and(|name|objective.split(|c:char|!c.is_alphanumeric()&&c!='_').any(|w|w==name)))*100;Some((std::cmp::Reverse(score),id,row,d))}).collect::<Vec<_>>();focus.sort_by_key(|r|(r.0,r.1));
 let focus_count=focus.len();for(_,_,row,d)in focus{check(c)?;if !behavior_grant.available(){behavior_grant.omit();continue;}let off=us(row["codeSourceOffset"].as_u64().ok_or("E_FORMAT: original DEX code offset")?)?;let n=us(row["declaredCodeUnits"].as_u64().ok_or("E_FORMAT: original DEX code extent")?)?;let bytes=span(b,off+16,mul(n,2)?)?;if row["originalInstructionBytesSha256"]!=pin(bytes){return Err("E_INTEGRITY: original DEX code identity changed".into());}let ins=bytes.chunks_exact(2).map(|w|u16::from_le_bytes([w[0],w[1]])).collect::<Vec<_>>();if let Some(row)=dex_behavior::analyze(b,off,&ins,d,&mut behavior_grant,c)?{method_flow.push(row);}}
 if selected.is_some()&&focus_count==0{return Err("E_SCOPE: exact selected managed method body unavailable".into());}
 Ok(json!({"format":"DEX","version":String::from_utf8_lossy(&b[4..7]),"classCount":cn,"methodReferenceCount":mn,"classes":classes,"reportedMethodReferenceCount":methods.len(),"methods":methods,"declaredFieldReferences":fields,"actualFieldDefinitions":field_definitions,"actualMethodDefinitions":method_definitions,"actualNativeMethodDeclarations":native_declarations,"actualNativeDeclarationCoverageComplete":cn<=MAX_NAMES&&method_definitions.len()<MAX_NAMES,"definedCodeItems":code,"staticInvokeReferences":calls,"actualOriginalManagedStateDataflow":method_flow,"actualManagedStateDataflowCoverage":behavior_grant.report(),"actualManagedStateDataflowFocusedMethodIndex":selected,"actualManagedStateDataflowCandidateMethodCount":focus_count,"dynamicDispatchResolved":false,"semanticBehaviorEstablished":false}))
}
fn analyze(b:&[u8],c:&AtomicBool)->Result<Value,String>{
 check(c)?;
 if b.starts_with(b"\x7fELF"){elf(b,c)}
 else if b.starts_with(b"MZ"){pe(b,c)}
 else if b.starts_with(b"dex\n"){dex(b,c)}
 else if b.starts_with(b"\0asm"){super::binary_wasm::analyze(b,c)}
 else if b.starts_with(b"PK\x03\x04"){archive(b,c)}
 else{Err("E_UNSUPPORTED: not a recognized observed ELF, PE, DEX, WebAssembly or ZIP/APK artifact".into())}
}
fn axml_len8(b:&[u8],i:&mut usize)->Result<usize,String>{let x=span(b,*i,1)?[0];*i=add(*i,1)?;if x&0x80==0{Ok(x as usize)}else{let y=span(b,*i,1)?[0];*i=add(*i,1)?;Ok(((x&0x7f)as usize)<<8|y as usize)}}
fn axml_len16(b:&[u8],i:&mut usize)->Result<usize,String>{let x=number(b,*i,2,true)?as usize;*i=add(*i,2)?;if x&0x8000==0{Ok(x)}else{let y=number(b,*i,2,true)?as usize;*i=add(*i,2)?;Ok((x&0x7fff)<<16|y)}}
fn manifest_axml(b:&[u8],c:&AtomicBool)->Result<Value,String>{
 let read=|p,n|number(b,p,n,true);if read(0,2)?!=3||read(4,4)?!=b.len()as u64{return Err("E_AXML: exact original Android XML root".into());}
 let mut at=us(read(2,2)?)?;let mut strings=vec![];let mut elements=vec![];let mut depth=0usize;
 while at<b.len(){check(c)?;let kind=read(at,2)?;let header=us(read(at+2,2)?)?;let size=us(read(at+4,4)?)?;if header<8||size<header{return Err("E_AXML: original XML chunk extent".into());}
  let chunk=span(b,at,size)?;
  if kind==1{
   if !strings.is_empty()||header<28{return Err("E_AXML: unexpected original XML string pool".into());}
   let count=us(number(chunk,8,4,true)?)?;let flags=number(chunk,16,4,true)?;let start=us(number(chunk,20,4,true)?)?;
   if count>MAX_NAMES{return Err("E_RESOURCE: manifest string extent".into());}span(chunk,header,mul(count,4)?)?;
   for j in 0..count{check(c)?;let offset=us(number(chunk,header+j*4,4,true)?)?;let mut p=add(start,offset)?;
    let value=if flags&0x100!=0{let _utf16=axml_len8(chunk,&mut p)?;let len=axml_len8(chunk,&mut p)?;if len>32768{return Err("E_RESOURCE: Android manifest UTF8 extent".into());}String::from_utf8_lossy(span(chunk,p,len)?).into_owned()}
     else{let len=axml_len16(chunk,&mut p)?;if len>32768{return Err("E_RESOURCE: Android manifest UTF16 extent".into());}let raw=span(chunk,p,mul(len,2)?)?;String::from_utf16_lossy(&raw.chunks_exact(2).map(|x|u16::from_le_bytes([x[0],x[1]])).collect::<Vec<_>>())};
    strings.push(value);
   }
  }else if kind==0x102{
   if header<16||strings.is_empty(){return Err("E_AXML: missing original node/string table".into());}let ext=header;let name=us(number(chunk,ext+4,4,true)?)?;let attr=us(number(chunk,ext+8,2,true)?)?;let width=us(number(chunk,ext+10,2,true)?)?;let count=us(number(chunk,ext+12,2,true)?)?;
   if width<20||count>4096{return Err("E_AXML: invalid attribute extent".into());}let start=add(ext,attr)?;span(chunk,start,mul(count,width)?)?;
   let tag=strings.get(name).ok_or("E_AXML: unknown tag string")?;
   if elements.len()>=MAX_ENTRIES{return Err("E_RESOURCE: Android manifest elements".into());}let mut attrs=vec![];
   for j in 0..count{let p=add(start,mul(j,width)?)?;let ns=number(chunk,p,4,true)?;let name=us(number(chunk,p+4,4,true)?)?;let raw=number(chunk,p+8,4,true)?;let ty=number(chunk,p+15,1,true)?;let data=number(chunk,p+16,4,true)?;
    let key=strings.get(name).ok_or("E_AXML: unknown attribute string")?;
    let value=if raw!=u32::MAX as u64{strings.get(us(raw)?).map(|v|json!(v)).unwrap_or(Value::Null)}else if ty==3{strings.get(us(data)?).map(|v|json!(v)).unwrap_or(Value::Null)}else if ty==0x12{json!(data!=0)}else{json!({"androidTypedValueCode":ty,"rawValue":data})};
    attrs.push(json!({"name":key,"namespace":if ns==u32::MAX as u64{None}else{strings.get(us(ns)?)}, "observedValue":value,"sourceOffset":at+p}));
   }
   elements.push(json!({"tag":tag,"depth":depth,"attributes":attrs,"sourceOffset":at}));depth+=1;
  }else if kind==0x103{depth=depth.checked_sub(1).ok_or("E_AXML: unmatched original end element")?;}
  at=add(at,size)?;
 }
 if depth!=0{return Err("E_AXML: incomplete original XML element structure".into());}
 Ok(json!({"format":"binary-Android-XML","observedElementCount":elements.len(),"elements":elements,"originalStringPoolCount":strings.len(),"manifestSemanticsFromSource":true,"resourcesResolved":false,"permissionsGranted":false}))
}
fn archive(b:&[u8],c:&AtomicBool)->Result<Value,String>{
 let mut zip=zip::ZipArchive::new(Cursor::new(b)).map_err(|e|format!("E_ARCHIVE: {e}"))?;if zip.len()>MAX_ENTRIES{return Err("E_RESOURCE: original archive entry extent".into());}
 let mut entries=vec![];let mut nested=vec![];let mut total=0usize;let mut android=false;
 for i in 0..zip.len(){check(c)?;let mut file=zip.by_index(i).map_err(|e|e.to_string())?;
  let name=file.name().to_owned();if name.len()>1024||file.enclosed_name().is_none(){return Err("E_ARCHIVE: nonlocal or unbounded original entry path".into());}
  android|=name=="AndroidManifest.xml";
  entries.push(json!({"name":name,"index":i,"declaredBytes":file.size(),"compressedBytes":file.compressed_size(),"crc32":file.crc32()}));
  let selected=(name.starts_with("classes")&&name.ends_with(".dex"))||(name.starts_with("lib/")&&name.ends_with(".so"))||name=="AndroidManifest.xml"||name.ends_with(".wasm");
  if !selected||file.size()>MAX_BYTES as u64||total.checked_add(file.size()as usize).is_none_or(|n|n>MAX_BYTES){continue;}
  let mut raw=vec![];(&mut file).take(MAX_BYTES as u64+1).read_to_end(&mut raw).map_err(|e|e.to_string())?;
  if raw.len()as u64!=file.size(){return Err("E_ARCHIVE: changed declared original entry extent".into());}total+=raw.len();
  let analysis=if name=="AndroidManifest.xml"{match String::from_utf8(raw.clone()){Ok(text)if text.trim_start().starts_with('<')=>json!({"format":"plain-XML","originalUtf8":text}),_=>match manifest_axml(&raw,c){Ok(v)=>v,Err(e)=>json!({"format":"binary-Android-XML","originalBytes":raw.len(),"semanticManifestDecodeEstablished":false,"reason":e})}}}else{match analyze(&raw,c){Ok(v)=>v,Err(e)=>json!({"state":"unresolved","reason":e})}};
  nested.push(json!({"name":name,"originalEntrySha256":pin(&raw),"analysis":analysis}));
 }
 Ok(json!({"format":if android{"APK"}else{"ZIP"},"entryCount":entries.len(),"entries":entries,"boundedNestedAnalysis":nested,"originalDecompressedBytesRead":total,"signatureVerified":false,"installedOrExecuted":false}))
}
fn compare(a:&Value,b:&Value)->Value{
 fn names(v:&Value,key:&str)->BTreeSet<String>{v[key].as_array().into_iter().flatten().filter_map(|x|x.as_str().or_else(||x["name"].as_str())).map(str::to_owned).collect()}
 fn signatures(v:&Value)->BTreeMap<String,BTreeSet<String>>{
  let mut out=BTreeMap::<String,BTreeSet<String>>::new();
  for f in v["sourceBoundControlTransferDecode"]["functionControlFlow"].as_array().into_iter().flatten(){
   if let(Some(name),Some(hash))=(f["symbol"].as_str(),f["sourceStructuralFlow"]["originalInstructionWordSha256"].as_str()){
    out.entry(name.into()).or_default().insert(hash.into());}
  }
  for function in v["wasmFunctions"].as_array().into_iter().flatten(){if let Some(hash)=function["originalInstructionBytesSha256"].as_str(){for name in function["observedExportNames"].as_array().into_iter().flatten().filter_map(Value::as_str){out.entry(name.into()).or_default().insert(hash.into());}}}
  let methods=v["methods"].as_array().into_iter().flatten().filter_map(|m|m["methodIndex"].as_u64().map(|i|(i,json!([m["owner"],m["name"],m["prototype"]]).to_string()))).collect::<BTreeMap<_,_>>();
  for code in v["definedCodeItems"].as_array().into_iter().flatten(){if let(Some(name),Some(hash))=(code["methodIndex"].as_u64().and_then(|i|methods.get(&i)),code["originalInstructionBytesSha256"].as_str()){
   out.entry(name.clone()).or_default().insert(hash.into());}}
  out
 }
 let mut delta=BTreeMap::new();for key in ["imports","exports","linkedLibraries","sections","classes"]{let x=names(a,key);let y=names(b,key);delta.insert(key,json!({"removedOriginalNames":x.difference(&y).collect::<Vec<_>>(),"addedOriginalNames":y.difference(&x).collect::<Vec<_>>()}));}
 let x=signatures(a);let y=signatures(b);let mut removed=vec![];let mut added=vec![];let mut changed=vec![];let mut equal=0usize;
 for(name,old)in &x{if let Some(new)=y.get(name){if old!=new{changed.push(json!({"sharedObservedName":name,"originalWordOrCodeHashes":old,"candidateWordOrCodeHashes":new,"ambiguousMultipleDefinitions":old.len()>1||new.len()>1}));}else{equal+=1;}}else{removed.push(name);}}
 for name in y.keys(){if !x.contains_key(name){added.push(name);}}
 let nested_index=|v:&Value|->BTreeMap<String,Value>{v["boundedNestedAnalysis"].as_array().into_iter().flatten().filter_map(|r|r["name"].as_str().map(|n|(n.to_owned(),r.clone()))).collect()};
 let old=nested_index(a);let new=nested_index(b);let mut nested=vec![];
 for (n,x) in &old{if let Some(y)=new.get(n){if x["originalEntrySha256"]!=y["originalEntrySha256"]{nested.push(json!({"name":n,"originalEntrySha256":x["originalEntrySha256"],"candidateEntrySha256":y["originalEntrySha256"],"nestedObservedChanges":compare(&x["analysis"],&y["analysis"])}));}}else{nested.push(json!({"name":n,"state":"not-observed-in-candidate-bounded-analysis"}));}}
 for n in new.keys(){if !old.contains_key(n){nested.push(json!({"name":n,"state":"not-observed-in-original-bounded-analysis"}));}}
 let mut wasm_abi=vec![];
 if a["format"]=="WASM"&&b["format"]=="WASM"{
  let interfaces=|v:&Value|->BTreeMap<(String,String),Value>{let mut out=BTreeMap::new();for group in ["imports","exports"]{for r in v[group].as_array().into_iter().flatten(){if let Some(n)=r["name"].as_str(){out.insert((group.into(),n.into()),json!({"kind":r.get("kind").or_else(||r["interface"].get("kind")),"declaredSignature":r["declaredSignature"],"declaredInterface":r["interface"].get("declaredType")}));}}}out};
  let before=interfaces(a);let after=interfaces(b);let keys=before.keys().chain(after.keys()).cloned().collect::<BTreeSet<_>>();
  for (group,name)in keys{let key=(group.clone(),name.clone());let x=before.get(&key);let y=after.get(&key);if x!=y{wasm_abi.push(json!({"interfaceGroup":group,"originalName":name,"originalObservedSignature":x,"candidateObservedSignature":y,"runtimeCompatibilityEstablished":false}));}}
 }
 json!({"formatChanged":a["format"]!=b["format"],"machineCodeChanged":a["machineCode"]!=b["machineCode"],"observedInterfaceChanges":delta,
  "sourceBoundCodeChanges":{"originalNamedFunctionsOrMethodsObserved":x.len(),"candidateNamedFunctionsOrMethodsObserved":y.len(),"sameObservedInstructionFingerprints":equal,"removedObservedNames":removed,"addedObservedNames":added,"changedObservedInstructionFingerprints":changed},
  "boundedNestedArtifactChanges":nested,"observedWebAssemblyInterfaceSignatureChanges":wasm_abi,"sameFingerprintEstablishesRuntimeBehavior":false,"behavioralCompatibilityEstablished":false})
}
fn reconstruct_symbol(a:&[u8],original:&Value,symbol:&str,sha:&str,authored:Option<&Value>,grant:Option<&Value>,c:&AtomicBool)->Result<Value,String>{
 if original["format"]!="ELF"||original["machineCode"]!=183||original["byteOrder"]!="little"{return Err("E_SCOPE: source-equivalent candidate currently admits little-endian AArch64 ELF scalar functions only".into());}
 let functions=original["sourceBoundControlTransferDecode"]["functionControlFlow"].as_array().ok_or("E_SCOPE: actual original function ranges")?;let mut selected=functions.iter().filter(|r|r["symbol"]==symbol).collect::<Vec<_>>();selected.sort_by_key(|r|(r["sourceOffset"].as_u64(),r["declaredBytes"].as_u64(),r["originalFunctionAddress"].as_u64()));selected.dedup_by_key(|r|(r["sourceOffset"].as_u64(),r["declaredBytes"].as_u64(),r["originalFunctionAddress"].as_u64()));let [row]=selected.as_slice()else{return Err("E_SCOPE: exact original selected function range missing or ambiguous".into());};let start=us(row["sourceOffset"].as_u64().ok_or("E_SCOPE: actual function byte offset")?)?;let n=us(row["declaredBytes"].as_u64().ok_or("E_SCOPE: actual function byte extent")?)?;if start%4!=0||n==0||n%4!=0{return Err("E_SCOPE: original scalar instruction range is not exactly word aligned".into());}let bytes=span(a,start,n)?;let words=bytes.chunks_exact(4).map(|p|u32::from_le_bytes(p.try_into().unwrap())).collect::<Vec<_>>();let default_grant=json!({"memoryBytes":64<<20,"work":100_000,"steps":100_000,"primitiveWork":1_000_000,"machineSteps":256});
 let physical_grant=grant.unwrap_or(&default_grant);
 let mut result=super::binary_reconstruction::reconstruct_with_grant(&words,symbol,sha,start,authored,physical_grant,c)?;
 if result["state"]=="original-scalar-instruction-semantics-unresolved"&&matches!(original["fileType"].as_u64(),Some(2|3)){
  let Some(entry)=row["originalFunctionAddress"].as_u64()else{return Ok(result);};
  let mut ranges=Vec::new();let mut known=BTreeSet::new();
  for f in functions{
   let (Some(name),Some(address),Some(off),Some(size))=(f["symbol"].as_str(),f["originalFunctionAddress"].as_u64(),f["sourceOffset"].as_u64().and_then(|v|usize::try_from(v).ok()),f["declaredBytes"].as_u64().and_then(|v|usize::try_from(v).ok()))else{continue;};
   if size==0||size%4!=0||off%4!=0||address%4!=0||!known.insert((address,off,size)){continue;}
   let Ok(bytes)=span(a,off,size)else{continue;};
   ranges.push(super::binary_reconstruction::closed_tail_graph::OriginalFunction{symbol:if address==entry&&off==start&&size==n{symbol}else{name},virtual_address:address,file_offset:off,bytes});
  }
  match super::binary_reconstruction::closed_tail_graph::reconstruct(&ranges,entry,sha,authored,physical_grant,c){
   Ok(v)=>return Ok(v),Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")=>return Err(e),
   Err(e)=>result["actualOriginalClosedTailGraphBlocker"]=json!(e)
  }
 }
 Ok(result)
}
pub(crate) fn execute_original(a:&[u8],expected:&str,other:Option<(&[u8],&str)>,objective:&str,c:&AtomicBool)->Result<Value,String>{
 if a.is_empty()||a.len()>MAX_BYTES{return Err("E_RESOURCE: bounded static original artifact extent".into());}
 let pa=pin(a);if pa!=expected{return Err("E_EVIDENCE: original artifact identity changed".into());}
 if objective.len()>16384{return Err("E_RESOURCE: original artifact objective extent".into());}
 let mut result=analyze(a,c)?;if result["format"]=="ELF"{result["actualNativeElfInterfaceEvidence"]=elf_interfaces::inspect(a,&json!({"work":4096,"memoryBytes":16<<20}),&Value::Null,c)?;}let goal=super::binary_objective::evidence_with_grant(&result,&pa,objective,&super::binary_objective::static_goal_grant(),false,c)?;let interfaces=interface_graph::build(&result,&pa,objective,&json!({"work":50000,"memoryBytes":32<<20}),c)?;check(c)?;
 if let Some((b,expected))=other{
  if b.is_empty()||b.len()>MAX_BYTES{return Err("E_RESOURCE: bounded static candidate extent".into());}
  let pb=pin(b);if pb!=expected{return Err("E_EVIDENCE: candidate artifact identity changed".into());}
  let mut second=analyze(b,c)?;if second["format"]=="ELF"{second["actualNativeElfInterfaceEvidence"]=elf_interfaces::inspect(b,&json!({"work":4096,"memoryBytes":16<<20}),&Value::Null,c)?;}
  Ok(json!({"schema":"asterion.control.static-artifact-compatibility/1","originalSha256":pa,"candidateSha256":pb,"original":result,"candidate":second,"observedCompatibility":compare(&result,&second),"originalGoalEvidence":goal,"actualOriginalCrossLanguageInterfaceGraph":interfaces,"actualCandidateCrossLanguageInterfaceGraph":interface_graph::build(&second,&pb,objective,&json!({"work":50000,"memoryBytes":32<<20}),c)?,"candidateGoalEvidence":super::binary_objective::evidence(&second,&pb,objective),"executed":false,"externalEffectsAuthorized":false}))
 }else{let mut inspection=json!({"schema":"asterion.control.static-artifact-analysis/1","originalSha256":pa,"originalBytes":a.len(),"analysis":result,"goalEvidence":goal,"actualCrossLanguageInterfaceGraph":interfaces,"observedFromOriginalBytes":true,"executed":false,"externalEffectsAuthorized":false});let lower=objective.to_ascii_lowercase();if lower.contains("reconstruct")||lower.contains("source equivalent")||lower.contains("source-equivalent"){
  let names=inspection["analysis"]["sourceBoundControlTransferDecode"]["functionControlFlow"].as_array().into_iter().flatten().filter_map(|r|r["symbol"].as_str()).filter(|name|!name.is_empty()&&objective.match_indices(name).any(|(i,m)|objective[..i].chars().next_back().is_none_or(|x|!x.is_alphanumeric()&&x!='_')&&objective[i+m.len()..].chars().next().is_none_or(|x|!x.is_alphanumeric()&&x!='_'))).collect::<BTreeSet<_>>();
  if names.len()==1{let symbol=names.first().unwrap();let reconstructed=match reconstruct_symbol(a,&inspection["analysis"],symbol,&pa,None,None,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>json!({"state":"original-scalar-source-reconstruction-unresolved","originalSymbol":symbol,"reason":e})};inspection["sourceEquivalentCandidate"]=reconstructed;}else{inspection["sourceEquivalentCandidate"]=json!({"state":"exact-original-function-selection-unresolved","candidateOriginalSymbols":names,"requiresExplicitOriginalSymbol":true});}}
  Ok(inspection)}
}
fn selected_dex_member(b:&[u8],q:&Value,c:&AtomicBool)->Result<Vec<u8>,String>{
 let name=q["managedArtifactEntryName"].as_str().filter(|s|!s.is_empty()).ok_or("E_SCOPE: exact selected managed archive entry")?;let expected=q["managedArtifactEntrySha256"].as_str().filter(|s|!s.is_empty()).ok_or("E_PROVENANCE: exact reviewed managed entry bytes identity")?;
 let mut archive=zip::ZipArchive::new(Cursor::new(b)).map_err(|e|format!("E_ARCHIVE: {e}"))?;if archive.len()>MAX_ENTRIES{return Err("E_RESOURCE: original archive entry extent".into());}let mut selected=None;
 for i in 0..archive.len(){check(c)?;let mut f=archive.by_index(i).map_err(|e|e.to_string())?;if f.name()!=name{continue;}if selected.is_some()||f.enclosed_name().is_none()||f.size()>MAX_BYTES as u64{return Err("E_SCOPE: ambiguous or unsupported original managed archive member".into());}let mut raw=vec![];(&mut f).take(MAX_BYTES as u64+1).read_to_end(&mut raw).map_err(|e|e.to_string())?;if raw.len()as u64!=f.size()||!raw.starts_with(b"dex\n")||pin(&raw)!=expected{return Err("E_PROVENANCE: exact reviewed DEX member identity changed".into());}selected=Some(raw);}
 selected.ok_or("E_SCOPE: exact selected original DEX member unavailable".into())
}
fn reconstruct_dex(b:&[u8],q:&Value,root:&str,c:&AtomicBool)->Result<Value,String>{
 let symbol=q["symbol"].as_str().filter(|x|!x.is_empty()).unwrap_or("");let selected=q["managedMethodIndex"].as_u64();if symbol.is_empty()&&selected.is_none(){return Err("E_SCOPE: exact owner-selected original managed method index or symbol required".into());}
 let original=dex_with_focus(b,c,symbol,&q["grant"],selected)?;let candidates=original["actualMethodDefinitions"].as_array().into_iter().flatten().filter(|r|{let own=format!("{}::{}",r["owner"].as_str().unwrap_or(""),r["name"].as_str().unwrap_or(""));(symbol.is_empty()||r["name"]==symbol||own==symbol)&&selected.is_none_or(|id|r["methodIndex"]==id)&&r["actualCodeItemPresent"]==true}).collect::<Vec<_>>();
 let mut report=json!({"schema":"asterion.control.dex-static-source-candidate-reconstruction/1","originalArtifactSha256":root,"originalDexArtifactSha256":pin(b),"originalManagedArchiveEntryName":q["managedArtifactEntryName"],"actualOriginalMethodSelectionCandidates":candidates,"actualOriginalBinaryExecuted":false,"actualOriginalSourceRecovered":false,"actualNativeProgramExecuted":false,"actualIndependentBehaviorQualified":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false});
 let [method]=candidates.as_slice()else{report["state"]=json!("exact-original-managed-method-selection-unresolved");return Ok(report);};let flow=original["actualOriginalManagedStateDataflow"].as_array().into_iter().flatten().find(|r|r["originalMethodIndex"]==method["methodIndex"]);
 report["actualOriginalManagedMethodIdentity"]=(*method).clone();report["actualOriginalPartialStateDataflow"]=flow.cloned().unwrap_or(Value::Null);report["actualOriginalManagedAnalysisCoverage"]=original["actualManagedStateDataflowCoverage"].clone();
 let Some(candidate)=flow.and_then(|r|r["actualOriginalStaticNativeCallableCandidate"].as_object().map(|_|&r["actualOriginalStaticNativeCallableCandidate"]))else{report["state"]=json!("original-managed-native-callable-reconstruction-unresolved");return Ok(report);};
 let emitted=match super::engineering::execute_cancelable(&json!({"operation":"cognition.engineering.mechanism.emit","program":candidate["nativeProgram"],"language":q["targetLanguage"].as_str().unwrap_or("python")}),c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>json!({"generatedFiles":[],"actualSourceLoweringBlocker":e})};
 report["state"]=json!("native-original-managed-source-candidate-unqualified");report["actualOriginalNativeSourceCandidate"]=candidate.clone();report["program"]=candidate["nativeProgram"].clone();report["actualOriginalNativeCandidateProgramSha256"]=candidate["nativeProgramSha256"].clone();report["inferredPublicInputInterface"]=candidate["actualOriginalPublicInputInterface"].clone();report["inferredPublicOutputInterface"]=candidate["actualOriginalPublicOutputInterface"].clone();report["generatedFiles"]=emitted["generatedFiles"].clone();report["actualSourceLoweringBlocker"]=emitted["actualSourceLoweringBlocker"].clone();report["actualIndependentOriginalAssessmentDeferred"]=json!(true);Ok(report)
}
pub(super) fn execute(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let a=artifact(q)?;
 if q["operation"]=="cognition.reverse.inspect"&&(q.get("binaryInterfaceCheckpoint").is_some()||q.get("grant").is_some()||q.get("reviewedSourceSnapshot").is_some()||q.get("managedMethodIndex").is_some()||q.get("managedArtifactEntryName").is_some()){let sha=q["artifactSha256"].as_str().unwrap_or("");let objective=q["objective"].as_str().unwrap_or("");let renewal=q["binaryInterfaceCheckpoint"].is_object();let mut original=if renewal{if !a.starts_with(b"\x7fELF"){return Err("E_FORMAT: original ELF interface continuation requires exact ELF bytes".into());}json!({"format":"ELF","actualOriginalBaseInspectionRepeated":false,"actualOriginalBaseInspectionRequiredForFullGraph":true})}else if a.starts_with(b"dex\n"){dex_with_focus(&a,c,objective,&q["grant"],q["managedMethodIndex"].as_u64())?}else if q["managedArtifactEntryName"].is_string(){let raw=selected_dex_member(&a,q,c)?;json!({"format":"APK-or-ZIP","actualOriginalSelectedMemberInspectionOnly":true,"boundedNestedAnalysis":[{"name":q["managedArtifactEntryName"],"originalEntrySha256":pin(&raw),"analysis":dex_with_focus(&raw,c,objective,&q["grant"],q["managedMethodIndex"].as_u64())?}]})}else{analyze(&a,c)?};if original["format"]=="ELF"{original["actualNativeElfInterfaceEvidence"]=elf_interfaces::inspect(&a,&q["grant"],&q["binaryInterfaceCheckpoint"],c)?;}let graph=interface_graph::build(&original,sha,objective,&q["grant"],c)?;let linked=source_linkage::analyze(q,sha,objective,&graph,c)?;return Ok(json!({"schema":"asterion.control.static-artifact-semantic-interface-inspection/1","originalSha256":sha,"originalObjective":objective,"analysis":original,"actualCrossLanguageInterfaceGraph":graph,"actualSourceBinaryCorrespondence":linked,"actualOriginalBinaryExecuted":false,"actualOriginalBehaviorEstablished":false,"externalEffectsAuthorized":false}));}
 if q["operation"]=="cognition.reverse.reconstruct"{
  if a.starts_with(b"dex\n"){return reconstruct_dex(&a,q,q["artifactSha256"].as_str().unwrap(),c);}if q["managedArtifactEntryName"].is_string(){let raw=selected_dex_member(&a,q,c)?;return reconstruct_dex(&raw,q,q["artifactSha256"].as_str().unwrap(),c);}
  let original=analyze(&a,c)?;let symbol=q["symbol"].as_str().filter(|s|!s.is_empty()).ok_or("E_SCOPE: exact owner-selected original function symbol required")?;return reconstruct_symbol(&a,&original,symbol,q["artifactSha256"].as_str().unwrap(),q.get("independentEvaluationDocument"),q.get("grant"),c);
 }
 if q["operation"]=="cognition.reverse.compare"{
  let other=q.get("candidate").ok_or("E_INPUT: exact candidate artifact descriptor")?;let b=artifact(other)?;
  execute_original(&a,q["artifactSha256"].as_str().unwrap_or(""),Some((&b,other["artifactSha256"].as_str().unwrap_or(""))),q["objective"].as_str().unwrap_or(""),c)
 }else{execute_original(&a,q["artifactSha256"].as_str().unwrap_or(""),None,q["objective"].as_str().unwrap_or(""),c)}
}
