//! Bounded, non-executing ELF interpretation from exact caller-supplied bytes.
//! Relationships are justified by source byte ranges. A symbolic provider is a
//! candidate, never an assertion about a live loader, ABI version or behavior.
//! Layout reference: System V gABI 4.2, chapters 2, 3, 5, 6, 7 and 8:
//! https://gabi.xinuos.com/v42/elf/
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};

const SCHEMA:&str="asterion.control.elf-analysis/1";
const DOMAIN:&str="control.reasoning.elf-continuation";
const MAX_INPUT_BYTES:usize=64*1024*1024;
const MAX_OBJECTS:usize=128;
fn decode<T:serde::de::DeserializeOwned>(v:&Value,name:&str)->Result<T,String>{serde_json::from_value(v.clone()).map_err(|e|format!("E_TYPE: {name}: {e}"))}
fn digest(v:&Value)->Result<String,String>{asterion_store::operative::digest(DOMAIN,v).map_err(|e|e.to_string())}
fn cancelled(stop:&AtomicBool)->Result<(),String>{if stop.load(Ordering::Acquire){Err("E_CANCELLED: binary interpretation interrupted".into())}else{Ok(())}}
fn sha(bytes:&[u8],stop:&AtomicBool)->Result<String,String>{let mut hash=Sha256::new();for chunk in bytes.chunks(65536){cancelled(stop)?;hash.update(chunk);}Ok(format!("{:x}",hash.finalize()))}
fn add(a:u64,b:u64)->Result<u64,String>{a.checked_add(b).ok_or_else(||"E_FORMAT: ELF integer extent overflow".into())}
fn range(bytes:&[u8],offset:u64,size:u64)->Result<&[u8],String>{
    let end=add(offset,size)?;let start=usize::try_from(offset).map_err(|_|"E_FORMAT: ELF offset")?;let end=usize::try_from(end).map_err(|_|"E_FORMAT: ELF extent")?;
    bytes.get(start..end).ok_or_else(||"E_FORMAT: ELF range outside supplied bytes".into())
}
fn row(offset:u64,stride:u64,index:u64)->Result<u64,String>{add(offset,stride.checked_mul(index).ok_or("E_FORMAT: ELF table size overflow")?)}
fn table(bytes:&[u8],offset:u64,stride:u64,count:u64,min:u64)->Result<(),String>{
    if count==0{return Ok(());}if stride<min{return Err("E_FORMAT: ELF table entry smaller than its class layout".into());}
    range(bytes,offset,stride.checked_mul(count).ok_or("E_FORMAT: ELF table extent overflow")?)?;Ok(())
}
fn integer(bytes:&[u8],offset:u64,width:u64,little:bool)->Result<u64,String>{
    let data=range(bytes,offset,width)?;let mut result=0u64;
    if little{for (i,&byte)in data.iter().enumerate(){result|=(byte as u64)<<(8*i);}}else{for &byte in data{result=(result<<8)|byte as u64;}}Ok(result)
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase")]
struct Name{bytes:Vec<u8>,text:Option<String>}
impl Name{fn empty()->Self{Self{bytes:vec![],text:Some(String::new())}}}
fn name(bytes:&[u8],offset:u64,size:u64,index:u64,stop:&AtomicBool)->Result<Name,String>{
    if index>=size{return Err("E_FORMAT: ELF name offset outside its string table".into());}
    let data=range(bytes,add(offset,index)?,size-index)?;let mut end=None;
    for (i,&byte)in data.iter().enumerate(){if i%4096==0{cancelled(stop)?;}if byte==0{end=Some(i);break;}}
    let data=data.get(..end.ok_or("E_FORMAT: unterminated ELF string")?).ok_or("E_FORMAT: string extent")?;
    Ok(Name{bytes:data.to_vec(),text:std::str::from_utf8(data).ok().map(str::to_owned)})
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Input{id:String,source_root:String,expected_sha256:String,bytes:Vec<u8>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase")]
struct Header{bits:u8,little:bool,kind:u16,machine:u16,os_abi:u8,abi_version:u8,entry:u64,flags:u64,phoff:u64,phsize:u64,phcount:u64,shoff:u64,shsize:u64,shcount:u64,shnames:u64}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Segment{index:u64,kind:u64,flags:u64,offset:u64,address:u64,file_size:u64,memory_size:u64,alignment:u64,header_offset:u64}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Section{index:u64,name_offset:u64,name:Name,kind:u64,flags:u64,address:u64,offset:u64,size:u64,link:u64,info:u64,alignment:u64,entry_size:u64,header_offset:u64}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Symbol{id:String,table:u64,ordinal:u64,name:Name,value:u64,size:u64,binding:u8,kind:u8,visibility:u8,other:u8,section:u64,dynamic:bool,source_offset:u64}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Relocation{id:String,table:u64,ordinal:u64,offset:u64,kind:u64,symbol_index:u64,symbol:Option<String>,target_section:Option<u64>,addend:Option<i64>,source_offset:u64}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Dynamic{offset:u64,size:u64,stride:u64,section:Option<u64>,strings:Option<(u64,u64)>,entries:Vec<(i64,u64)>,terminated:bool,
    string_addresses:BTreeSet<u64>,string_sizes:BTreeSet<u64>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Dependency{table:usize,ordinal:usize,tag:i64,names:Vec<Name>,string_mappings:Vec<Value>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Report{header:Header,segments:Vec<Segment>,sections:Vec<Section>,symbols:Vec<Symbol>,relocations:Vec<Relocation>,dynamics:Vec<Dynamic>,dependencies:Vec<Dependency>,interpreters:Vec<Value>,diagnostics:Vec<Value>,
    symbol_index:BTreeMap<String,usize>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct State{schema:String,inputs:Vec<Input>,reports:Vec<Report>,object:usize,phase:String,cursor:u64,entry:u64,
    exports:BTreeMap<String,Vec<(usize,usize)>>,libraries:BTreeMap<String,Vec<usize>>,relations:Vec<Value>,
    link_object:usize,link_symbol:usize,link_candidate:usize,link_candidates:Vec<Value>,link_incompatible:Vec<Value>,
    dependency_object:usize,dependency_cursor:usize,work:u64,retained_estimate:u64}
fn symbol_key(table:u64,index:u64)->String{format!("{table}:{index}")}
fn name_key(name:&Name)->String{name.bytes.iter().map(|b|format!("{b:02x}")).collect()}
fn header(bytes:&[u8])->Result<Header,String>{
    if bytes.get(..4)!=Some(b"\x7fELF"){return Err("E_UNSUPPORTED: binary interpretation currently requires ELF object bytes".into());}
    let ident=range(bytes,0,16)?;let bits=match ident[4]{1=>32,2=>64,_=>return Err("E_FORMAT: unsupported ELF class".into())};
    let little=match ident[5]{1=>true,2=>false,_=>return Err("E_FORMAT: unsupported ELF byte order".into())};
    if ident[6]!=1{return Err("E_VERSION: ELF identification version".into());}
    let read=|offset,width|integer(bytes,offset,width,little);let is64=bits==64;let word=if is64{8}else{4};let minimum=if is64{64}else{52};
    range(bytes,0,minimum)?;if read(20,4)?!=1{return Err("E_VERSION: ELF header version".into());}
    let tail=if is64{52}else{40};if read(tail,2)?<minimum{return Err("E_FORMAT: truncated ELF declared header".into());}
    range(bytes,0,read(tail,2)?)?;
    let mut h=Header{bits,little,kind:read(16,2)?as u16,machine:read(18,2)?as u16,os_abi:ident[7],abi_version:ident[8],entry:read(24,word)?,flags:read(if is64{48}else{36},4)?,
        phoff:read(if is64{32}else{28},word)?,shoff:read(if is64{40}else{32},word)?,phsize:read(tail+2,2)?,phcount:read(tail+4,2)?,shsize:read(tail+6,2)?,shcount:read(tail+8,2)?,shnames:read(tail+10,2)?};
    if h.shoff!=0&&(h.shcount==0||h.shnames==0xffff||h.phcount==0xffff){
        table(bytes,h.shoff,h.shsize,1,if is64{64}else{40})?;
        if read(h.shoff+4,4)?!=0{return Err("E_FORMAT: ELF extended indexes need null section zero".into());}
        if h.shcount==0{h.shcount=read(h.shoff+if is64{32}else{20},word)?;}
        if h.shnames==0xffff{h.shnames=read(h.shoff+if is64{40}else{24},4)?;}
        if h.phcount==0xffff{h.phcount=read(h.shoff+if is64{44}else{28},4)?;}
    }else if h.phcount==0xffff||h.shnames==0xffff{return Err("E_FORMAT: missing ELF extended-index section".into());}
    if (h.shcount>0&&h.shoff==0)||(h.phcount>0&&h.phoff==0)||(h.shnames!=0&&h.shnames>=h.shcount){return Err("E_FORMAT: ELF table offset or name index".into());}
    table(bytes,h.phoff,h.phsize,h.phcount,if is64{56}else{32})?;table(bytes,h.shoff,h.shsize,h.shcount,if is64{64}else{40})?;Ok(h)
}
fn segment(bytes:&[u8],h:&Header,index:u64)->Result<Segment,String>{
    let at=row(h.phoff,h.phsize,index)?;let read=|pos,width|integer(bytes,add(at,pos)?,width,h.little);let is64=h.bits==64;
    let p=if is64{Segment{index,kind:read(0,4)?,flags:read(4,4)?,offset:read(8,8)?,address:read(16,8)?,file_size:read(32,8)?,memory_size:read(40,8)?,alignment:read(48,8)?,header_offset:at}}
        else{Segment{index,kind:read(0,4)?,offset:read(4,4)?,address:read(8,4)?,file_size:read(16,4)?,memory_size:read(20,4)?,flags:read(24,4)?,alignment:read(28,4)?,header_offset:at}};
    if p.kind!=0{range(bytes,p.offset,p.file_size)?;add(p.address,p.memory_size)?;}
    if p.kind==1{
        if p.file_size>p.memory_size{return Err("E_FORMAT: ELF load file extent exceeds memory extent".into());}
        if p.alignment>1&&(!p.alignment.is_power_of_two()||p.address%p.alignment!=p.offset%p.alignment){return Err("E_FORMAT: ELF load alignment mismatch".into());}
    }Ok(p)
}
fn section(bytes:&[u8],h:&Header,index:u64)->Result<Section,String>{
    let at=row(h.shoff,h.shsize,index)?;let read=|pos,width|integer(bytes,add(at,pos)?,width,h.little);let is64=h.bits==64;
    let s=if is64{Section{index,name_offset:read(0,4)?,name:Name::empty(),kind:read(4,4)?,flags:read(8,8)?,address:read(16,8)?,offset:read(24,8)?,size:read(32,8)?,link:read(40,4)?,info:read(44,4)?,alignment:read(48,8)?,entry_size:read(56,8)?,header_offset:at}}
        else{Section{index,name_offset:read(0,4)?,name:Name::empty(),kind:read(4,4)?,flags:read(8,4)?,address:read(12,4)?,offset:read(16,4)?,size:read(20,4)?,link:read(24,4)?,info:read(28,4)?,alignment:read(32,4)?,entry_size:read(36,4)?,header_offset:at}};
    if !matches!(s.kind,0|8){range(bytes,s.offset,s.size)?;}if s.kind!=0{add(s.address,s.size)?;
        if s.alignment>1&&!s.alignment.is_power_of_two(){return Err("E_FORMAT: ELF section alignment".into());}}
    Ok(s)
}
fn string_section(report:&Report,index:u64)->Result<&Section,String>{
    report.sections.get(usize::try_from(index).map_err(|_|"E_FORMAT: ELF string-section index")?).filter(|s|s.kind==3).ok_or_else(||"E_FORMAT: ELF linked string table is absent or has another section type".into())
}
fn section_count(section:&Section,min:u64)->Result<u64,String>{
    if section.entry_size<min||section.size%section.entry_size!=0{return Err("E_FORMAT: ELF structured section entry size".into());}Ok(section.size/section.entry_size)
}
fn symbol(bytes:&[u8],report:&Report,section:&Section,index:u64,object:&str,stop:&AtomicBool)->Result<Symbol,String>{
    let is64=report.header.bits==64;let min=if is64{24}else{16};let count=section_count(section,min)?;
    if index>=count{return Err("E_FORMAT: ELF symbol table index".into());}let at=row(section.offset,section.entry_size,index)?;
    let read=|pos,width|integer(bytes,add(at,pos)?,width,report.header.little);
    let (info,other,mut shndx,value,size)=if is64{(read(4,1)?as u8,read(5,1)?as u8,read(6,2)?,read(8,8)?,read(16,8)?)}else{(read(12,1)?as u8,read(13,1)?as u8,read(14,2)?,read(4,4)?,read(8,4)?)};
    if shndx==0xffff{
        let extensions=report.sections.iter().filter(|s|s.kind==18&&s.link==section.index).collect::<Vec<_>>();
        if extensions.len()!=1{return Err("E_FORMAT: ELF extended symbol section index needs one linked table".into());}
        let ext=extensions[0];let stride=if ext.entry_size==0{4}else{ext.entry_size};if stride<4||ext.size%stride!=0||ext.size/stride!=count{return Err("E_FORMAT: ELF extended symbol index cardinality".into());}
        shndx=integer(bytes,row(ext.offset,stride,index)?,4,report.header.little)?;
        if shndx>=report.header.shcount{return Err("E_FORMAT: extended ELF symbol points outside its section table".into());}
    }else if shndx>0&&shndx<0xff00&&shndx>=report.header.shcount{return Err("E_FORMAT: ELF symbol points outside its section table".into());}
    let strings=string_section(report,section.link)?;let name=name(bytes,strings.offset,strings.size,read(0,4)?,stop)?;
    Ok(Symbol{id:format!("{object}:symbol:{}:{index}",section.index),table:section.index,ordinal:index,name,value,size,binding:info>>4,kind:info&15,visibility:other&3,other,section:shndx,dynamic:section.kind==11,source_offset:at})
}
fn mappings(report:&Report,address:u64,size:u64)->Result<Vec<Value>,String>{
    let end=add(address,size)?;let mut out=Vec::new();
    for p in &report.segments{if p.kind!=1||address<p.address||end>add(p.address,p.memory_size)?{continue;}
        // A zero-size query still denotes a position, not an arbitrary
        // end-of-segment symbol extent. Preserve every overlapping mapping.
        if address==add(p.address,p.memory_size)?{continue;}let relative=address-p.address;
        let file_backed=relative<p.file_size&&size<=p.file_size-relative;
        out.push(json!({"segment":p.index,"address":address,"size":size,"fileOffset":if file_backed{Some(add(p.offset,relative)?)}else{None},
            "fileBacked":file_backed,"zeroFill":relative>=p.file_size,"read":p.flags&4!=0,"write":p.flags&2!=0,"execute":p.flags&1!=0,
            "evidence":{"programHeaderOffset":p.header_offset}}));
    }Ok(out)
}
fn relocation(bytes:&[u8],report:&Report,s:&Section,index:u64,object:&str)->Result<Relocation,String>{
    let is64=report.header.bits==64;let rela=s.kind==4;let width=if is64{8}else{4};let minimum=width*if rela{3}else{2};
    if index>=section_count(s,minimum)?{return Err("E_FORMAT: ELF relocation table index".into());}let at=row(s.offset,s.entry_size,index)?;
    let offset=integer(bytes,at,width,report.header.little)?;let info=integer(bytes,add(at,width)?,width,report.header.little)?;
    let symbol_index=if is64{info>>32}else{info>>8};let kind=if is64{info&0xffff_ffff}else{info&0xff};
    let symbols=report.sections.get(s.link as usize).filter(|s|matches!(s.kind,2|11)).ok_or("E_FORMAT: ELF relocation links to missing symbol table")?;
    if symbol_index>=section_count(symbols,if is64{24}else{16})?{return Err("E_FORMAT: ELF relocation symbol index is out of range".into());}
    let symbol=if symbol_index==0{None}else{Some(report.symbols[*report.symbol_index.get(&symbol_key(s.link,symbol_index)).ok_or("E_FORMAT: relocation symbol not parsed")?].id.clone())};
    let target_section=if s.info==0{None}else{if s.info>=report.header.shcount{return Err("E_FORMAT: ELF relocation target section".into());}Some(s.info)};
    if report.header.kind==1&&target_section.and_then(|i|report.sections.get(i as usize)).is_none(){return Err("E_FORMAT: relocatable ELF relocation has no target section".into());}
    let addend=if rela{let raw=integer(bytes,add(at,width*2)?,width,report.header.little)?;Some(if is64{raw as i64}else{raw as u32 as i32 as i64})}else{None};
    Ok(Relocation{id:format!("{object}:relocation:{}:{index}",s.index),table:s.index,ordinal:index,offset,kind,symbol_index,symbol,target_section,addend,source_offset:at})
}
fn empty_report(h:Header)->Report{Report{header:h,segments:vec![],sections:vec![],symbols:vec![],relocations:vec![],dynamics:vec![],dependencies:vec![],interpreters:vec![],diagnostics:vec![],symbol_index:BTreeMap::new()}}
fn retain<T:Serialize>(state:&mut State,value:&T)->Result<(),String>{
    let size=serde_json::to_vec(value).map_err(|e|e.to_string())?.len()as u64;
    state.retained_estimate=state.retained_estimate.saturating_add(size.saturating_mul(8).saturating_add(256));Ok(())
}
fn start(q:&Value,stop:&AtomicBool)->Result<State,String>{
    let inputs:Vec<Input>=decode(&q["objects"],"source-pinned binary objects")?;
    if inputs.is_empty()||inputs.len()>MAX_OBJECTS{return Err("E_RESOURCE: binary object count must be 1..128".into());}
    let mut ids=BTreeSet::new();let mut total=0usize;
    for input in &inputs{cancelled(stop)?;total=total.checked_add(input.bytes.len()).ok_or("E_RESOURCE: binary source size")?;
        if total>MAX_INPUT_BYTES{return Err("E_RESOURCE: binary interpretation admits at most 64 MiB total source bytes".into());}
        if input.id.is_empty()||input.source_root.is_empty()||!ids.insert(&input.id){return Err("E_PROVENANCE: distinct binary source IDs and explicit source roots required".into());}
        if sha(&input.bytes,stop)?!=input.expected_sha256{return Err("E_INTEGRITY: binary source SHA-256 mismatch".into());}
    }
    let retained_estimate=serde_json::to_vec(&inputs).map_err(|e|e.to_string())?.len()as u64*8;
    Ok(State{schema:SCHEMA.into(),inputs,reports:vec![],object:0,phase:"header".into(),cursor:0,entry:0,exports:BTreeMap::new(),libraries:BTreeMap::new(),relations:vec![],link_object:0,link_symbol:0,link_candidate:0,link_candidates:vec![],link_incompatible:vec![],dependency_object:0,dependency_cursor:0,work:0,retained_estimate})
}
fn seal(state:&State)->Result<Value,String>{let value=serde_json::to_value(state).map_err(|e|e.to_string())?;Ok(json!({"state":value,"digest":digest(&value)?}))}
fn open(value:&Value,stop:&AtomicBool)->Result<State,String>{
    if value["digest"]!=digest(&value["state"])?{return Err("E_INTEGRITY: binary continuation changed".into());}
    let s:State=decode(&value["state"],"binary continuation")?;
    if s.schema!=SCHEMA||s.object>s.inputs.len()||s.reports.len()>s.inputs.len()||s.link_object>s.reports.len()||s.dependency_object>s.reports.len()
        ||!matches!(s.phase.as_str(),"header"|"segments"|"sections"|"names"|"symbols"|"relocations"|"dynamic"|"dynamic-names"|"index"|"link"|"libraries"|"complete"){
        return Err("E_CONTINUATION: binary phase or object cursor".into());}
    let total=s.inputs.iter().try_fold(0usize,|size,i|size.checked_add(i.bytes.len()).ok_or("E_RESOURCE: retained binary source size"))?;
    if total>MAX_INPUT_BYTES||s.inputs.len()>MAX_OBJECTS{return Err("E_RESOURCE: retained binary input limit".into());}
    for (i,input)in s.inputs.iter().enumerate(){if sha(&input.bytes,stop)?!=input.expected_sha256{return Err("E_INTEGRITY: retained binary source".into());}
        if let Some(report)=s.reports.get(i){if report.header!=header(&input.bytes)?{return Err("E_CONTINUATION: binary header differs from original source".into());}}
    }Ok(s)
}

impl State{
    fn advance(&mut self,phase:&str){self.phase=phase.into();self.cursor=0;self.entry=0;}
    fn step(&mut self,stop:&AtomicBool)->Result<(),String>{
        cancelled(stop)?;
        match self.phase.as_str(){
            "header"=>{
                if self.object==self.inputs.len(){self.advance("index");return Ok(());}
                let h=header(&self.inputs[self.object].bytes)?;let report=empty_report(h);retain(self,&report)?;self.reports.push(report);self.advance("segments");
            },
            "segments"=>{
                let report=&self.reports[self.object];if self.cursor==report.header.phcount{self.advance("sections");return Ok(());}
                let input=&self.inputs[self.object];let p=segment(&input.bytes,&report.header,self.cursor)?;
                let interpreter=if p.kind==3{Some(json!({"programHeader":p.index,"offset":p.offset,"path":name(&input.bytes,p.offset,p.file_size,0,stop)?}))}else{None};
                let dynamic=if p.kind==2{let stride=if report.header.bits==64{16}else{8};if p.file_size%stride!=0{return Err("E_FORMAT: dynamic segment size is not a whole entry count".into());}
                    Some(Dynamic{offset:p.offset,size:p.file_size,stride,section:None,strings:None,entries:vec![],terminated:false,string_addresses:BTreeSet::new(),string_sizes:BTreeSet::new()})}else{None};
                retain(self,&p)?;let report=&mut self.reports[self.object];if let Some(value)=interpreter{report.interpreters.push(value);}if let Some(value)=dynamic{report.dynamics.push(value);}
                report.segments.push(p);self.cursor+=1;
            },
            "sections"=>{
                let report=&self.reports[self.object];if self.cursor==report.header.shcount{self.advance("names");return Ok(());}
                let section=section(&self.inputs[self.object].bytes,&report.header,self.cursor)?;retain(self,&section)?;self.reports[self.object].sections.push(section);self.cursor+=1;
            },
            "names"=>{
                let report=&self.reports[self.object];if self.cursor==report.sections.len()as u64{self.advance("symbols");return Ok(());}
                let bytes=&self.inputs[self.object].bytes;let s=&report.sections[self.cursor as usize];
                let section_name=if report.header.shnames==0{Name::empty()}else{let strings=string_section(report,report.header.shnames)?;name(bytes,strings.offset,strings.size,s.name_offset,stop)?};
                let dynamic=if s.kind==6{let stride=s.entry_size;section_count(s,if report.header.bits==64{16}else{8})?;let strings=string_section(report,s.link)?;
                    Some(Dynamic{offset:s.offset,size:s.size,stride,section:Some(s.index),strings:Some((strings.offset,strings.size)),entries:vec![],terminated:false,string_addresses:BTreeSet::new(),string_sizes:BTreeSet::new()})}else{None};
                retain(self,&section_name)?;let report=&mut self.reports[self.object];report.sections[self.cursor as usize].name=section_name;
                if let Some(dynamic)=dynamic{
                    if let Some(prior)=report.dynamics.iter_mut().find(|p|p.offset==dynamic.offset&&p.size==dynamic.size){*prior=dynamic;}else{report.dynamics.push(dynamic);}
                }self.cursor+=1;
            },
            "symbols"=>{
                let report=&self.reports[self.object];if self.cursor==report.sections.len()as u64{self.advance("relocations");return Ok(());}
                let s=&report.sections[self.cursor as usize];if !matches!(s.kind,2|11){self.cursor+=1;self.entry=0;return Ok(());}
                let count=section_count(s,if report.header.bits==64{24}else{16})?;
                if self.entry==count{self.cursor+=1;self.entry=0;return Ok(());}
                let symbol=symbol(&self.inputs[self.object].bytes,report,s,self.entry,&self.inputs[self.object].id,stop)?;
                if symbol.ordinal==0&&(symbol.value!=0||symbol.size!=0||symbol.binding!=0||symbol.kind!=0||symbol.section!=0||!symbol.name.bytes.is_empty()){
                    return Err("E_FORMAT: ELF undefined symbol zero is not null".into());}
                retain(self,&symbol)?;let report=&mut self.reports[self.object];report.symbol_index.insert(symbol_key(symbol.table,symbol.ordinal),report.symbols.len());report.symbols.push(symbol);self.entry+=1;
            },
            "relocations"=>{
                let report=&self.reports[self.object];if self.cursor==report.sections.len()as u64{self.advance("dynamic");return Ok(());}
                let s=&report.sections[self.cursor as usize];if !matches!(s.kind,4|9){self.cursor+=1;self.entry=0;return Ok(());}
                let width=if report.header.bits==64{8}else{4};let count=section_count(s,width*if s.kind==4{3}else{2})?;
                if self.entry==count{self.cursor+=1;self.entry=0;return Ok(());}
                let relocation=relocation(&self.inputs[self.object].bytes,report,s,self.entry,&self.inputs[self.object].id)?;
                retain(self,&relocation)?;self.reports[self.object].relocations.push(relocation);self.entry+=1;
            },
            "dynamic"=>{
                let report=&self.reports[self.object];if self.cursor==report.dynamics.len()as u64{self.advance("dynamic-names");return Ok(());}
                let dynamic=&report.dynamics[self.cursor as usize];if dynamic.terminated{self.cursor+=1;self.entry=0;return Ok(());}
                if self.entry>=dynamic.size/dynamic.stride{return Err("E_FORMAT: ELF dynamic table lacks DT_NULL termination".into());}
                let at=row(dynamic.offset,dynamic.stride,self.entry)?;let width=if report.header.bits==64{8}else{4};let bytes=&self.inputs[self.object].bytes;
                let tag=integer(bytes,at,width,report.header.little)?;let tag=if width==8{tag as i64}else{tag as u32 as i32 as i64};let value=integer(bytes,add(at,width)?,width,report.header.little)?;
                retain(self,&(tag,value))?;let dynamic=&mut self.reports[self.object].dynamics[self.cursor as usize];dynamic.entries.push((tag,value));dynamic.terminated=tag==0;
                if tag==5{dynamic.string_addresses.insert(value);}if tag==10{dynamic.string_sizes.insert(value);}self.entry+=1;
            },
            "dynamic-names"=>{
                let report=&self.reports[self.object];if self.cursor==report.dynamics.len()as u64{self.object+=1;self.advance("header");return Ok(());}
                let dynamic=&report.dynamics[self.cursor as usize];if self.entry==dynamic.entries.len()as u64{self.cursor+=1;self.entry=0;return Ok(());}
                let (tag,index)=dynamic.entries[self.entry as usize];if !matches!(tag,1|14|15|29){self.entry+=1;return Ok(());}
                let addresses=&dynamic.string_addresses;let sizes=&dynamic.string_sizes;
                let mut string_mappings=Vec::new();let mut names=Vec::new();let mut seen=BTreeSet::new();let bytes=&self.inputs[self.object].bytes;
                if !addresses.is_empty()&&!sizes.is_empty(){for &address in addresses{for &size in sizes{
                    for mut mapping in mappings(report,address,size)?{
                        if let Some(offset)=mapping["fileOffset"].as_u64(){
                            match name(bytes,offset,size,index,stop){Ok(value)=>{if seen.insert(value.bytes.clone()){names.push(value);}},Err(error) if !error.starts_with("E_CANCELLED")=>{mapping["error"]=json!(error);},Err(error)=>return Err(error)}
                        }else{mapping["error"]=json!("dynamic string table is not wholly file backed");}
                        mapping["basis"]=json!("DT_STRTAB-and-DT_STRSZ");string_mappings.push(mapping);
                    }
                }}}
                else if let Some((offset,size))=dynamic.strings{
                    names.push(name(bytes,offset,size,index,stop)?);string_mappings.push(json!({"fileOffset":offset,"size":size,"basis":"linked-string-section","runtimeStringAddressNotEstablished":true}));
                }
                let dependency=Dependency{table:self.cursor as usize,ordinal:self.entry as usize,tag,names,string_mappings};retain(self,&dependency)?;
                self.reports[self.object].dependencies.push(dependency);self.entry+=1;
            },
            "index"=>{
                if self.link_object==self.reports.len(){self.link_object=0;self.link_symbol=0;self.advance("link");return Ok(());}
                let report=&self.reports[self.link_object];
                if self.link_symbol<report.symbols.len(){let symbol=&report.symbols[self.link_symbol];
                    if eligible_export(report,symbol){let key=name_key(&symbol.name);self.retained_estimate=self.retained_estimate.saturating_add(key.len()as u64*4+128);
                        self.exports.entry(key).or_default().push((self.link_object,self.link_symbol));}
                    self.link_symbol+=1;
                }else{let index=self.link_symbol-report.symbols.len();
                    if let Some(dependency)=report.dependencies.get(index){if dependency.tag==14{for name in &dependency.names{
                        let key=name_key(name);self.retained_estimate=self.retained_estimate.saturating_add(key.len()as u64*4+128);
                        let entries=self.libraries.entry(key).or_default();if !entries.contains(&self.link_object){entries.push(self.link_object);}
                    }}self.link_symbol+=1;}else{self.link_object+=1;self.link_symbol=0;}
                }
            },
            "link"=>{
                if self.link_object==self.reports.len(){self.advance("libraries");return Ok(());}
                let report=&self.reports[self.link_object];if self.link_symbol==report.symbols.len(){self.link_object+=1;self.link_symbol=0;return Ok(());}
                let symbol=&report.symbols[self.link_symbol];if !eligible_import(report,symbol){self.link_symbol+=1;return Ok(());}
                let name_key=name_key(&symbol.name);let candidates=self.exports.get(&name_key).map(Vec::as_slice).unwrap_or(&[]);
                if let Some(&(object,index))=candidates.get(self.link_candidate){let provider=&self.reports[object];let definition=&provider.symbols[index];
                    let compatible=compatible(&report.header,&provider.header);let candidate=json!({"object":self.inputs[object].id,"sha256":self.inputs[object].expected_sha256,"symbol":definition.id,
                        "symbolTableOffset":definition.source_offset,"symbolTypeAgrees":symbol.kind==0||definition.kind==0||symbol.kind==definition.kind,
                        "binding":definition.binding,"visibility":definition.visibility,"abiCompatibleByClassOrderMachine":compatible,
                        "evidence":"exact-name-bytes-and-declared-symbol-definition","runtimeResolutionEstablished":false});
                    retain(self,&candidate)?;if compatible{self.link_candidates.push(candidate);}else{self.link_incompatible.push(candidate);}self.link_candidate+=1;
                }else{
                    let relation=json!({"kind":"symbol-requirement","object":self.inputs[self.link_object].id,"sha256":self.inputs[self.link_object].expected_sha256,"symbol":symbol.id,"name":symbol.name,
                        "status":if self.link_candidates.is_empty(){if symbol.binding==2{"unresolved-weak-may-use-zero"}else{"no-provider-among-supplied-objects"}}else if self.link_candidates.len()==1{"candidate-provider"}else{"ambiguous-providers"},
                        "candidates":self.link_candidates,"incompatibleCandidates":self.link_incompatible,
                        "requiredContext":["loader-search-scope-and-order","symbol-version-contracts","platform-ABI-and-interposition"],"runtimeResolutionEstablished":false});
                    retain(self,&relation)?;self.relations.push(relation);self.link_symbol+=1;self.link_candidate=0;self.link_candidates.clear();self.link_incompatible.clear();
                }
            },
            "libraries"=>{
                if self.dependency_object==self.reports.len(){self.advance("complete");return Ok(());}
                let report=&self.reports[self.dependency_object];if self.dependency_cursor==report.dependencies.len(){self.dependency_object+=1;self.dependency_cursor=0;return Ok(());}
                let dependency=&report.dependencies[self.dependency_cursor];if dependency.tag!=1{self.dependency_cursor+=1;return Ok(());}
                let mut objects=BTreeSet::new();for name in &dependency.names{for &object in self.libraries.get(&name_key(name)).map(Vec::as_slice).unwrap_or(&[]){objects.insert(object);}}
                let candidates=objects.into_iter().map(|object|json!({"object":self.inputs[object].id,"sha256":self.inputs[object].expected_sha256,
                    "abiCompatibleByClassOrderMachine":compatible(&report.header,&self.reports[object].header),"evidence":"DT_NEEDED-name-equals-DT_SONAME-bytes","runtimeResolutionEstablished":false})).collect::<Vec<_>>();
                let relation=json!({"kind":"shared-library-requirement","object":self.inputs[self.dependency_object].id,"table":dependency.table,"ordinal":dependency.ordinal,
                    "names":dependency.names,"candidates":candidates,"searchPathExecuted":false,"unresolvedName":dependency.names.is_empty(),"runtimeResolutionEstablished":false});
                retain(self,&relation)?;self.relations.push(relation);self.dependency_cursor+=1;
            },
            "complete"=>{},
            _=>return Err("E_CONTINUATION: binary phase".into()),
        }Ok(())
    }
}
fn compatible(a:&Header,b:&Header)->bool{a.bits==b.bits&&a.little==b.little&&a.machine==b.machine}
fn eligible_export(report:&Report,symbol:&Symbol)->bool{
    symbol.ordinal!=0&&!symbol.name.bytes.is_empty()&&symbol.section!=0&&symbol.binding!=0&&matches!(symbol.visibility,0|3)
        &&matches!(report.header.kind,1|2|3)&&(report.header.kind==1||symbol.dynamic)
}
fn eligible_import(report:&Report,symbol:&Symbol)->bool{
    symbol.ordinal!=0&&!symbol.name.bytes.is_empty()&&symbol.section==0&&symbol.binding!=0&&symbol.visibility==0
        &&matches!(report.header.kind,1|2|3)&&(report.header.kind==1||symbol.dynamic)
}
fn symbol_location(report:&Report,s:&Symbol)->Result<Value,String>{
    if s.section==0{return Ok(json!({"kind":"undefined","addressEstablished":false}));}
    if s.section==0xfff1{return Ok(json!({"kind":"absolute-value","value":s.value}));}
    if s.section==0xfff2{return Ok(json!({"kind":"common-unallocated","alignment":s.value,"size":s.size}));}
    if s.kind==6{return Ok(json!({"kind":"thread-local-offset","offset":s.value,"size":s.size,"ordinaryVirtualAddress":false}));}
    if s.section>=report.header.shcount&&s.section>=0xff00{return Ok(json!({"kind":"unresolved-reserved-section-value","value":s.value,"section":s.section,"size":s.size}));}
    if report.header.kind==1{if let Some(section)=report.sections.get(s.section as usize){
        let within=add(s.value,s.size)?<=section.size;let file_offset=if within&&section.kind!=8{Some(add(section.offset,s.value)?)}else{None};
        return Ok(json!({"kind":"section-relative","section":s.section,"offset":s.value,"size":s.size,"withinSection":within,"fileOffset":file_offset,"zeroFill":section.kind==8}));
    }}
    if matches!(report.header.kind,2|3){let within=match report.sections.get(s.section as usize){Some(section)=>Some(s.value>=section.address&&add(s.value,s.size)?<=add(section.address,section.size)?),None=>None};
        return Ok(json!({"kind":"link-time-virtual-address","address":s.value,"size":s.size,"withinDeclaredSection":within,
        "loadBiasRequired":report.header.kind==3,"mappings":mappings(report,s.value,s.size)?,"zeroSizeHasUnknownExtent":s.size==0}));}
    Ok(json!({"kind":"unresolved-processor-or-object-specific-value","value":s.value,"section":s.section,"size":s.size}))
}
fn output_report(input:&Input,report:&Report,stop:&AtomicBool)->Result<Value,String>{
    let mut symbols=Vec::with_capacity(report.symbols.len());for symbol in &report.symbols{cancelled(stop)?;let mut value=serde_json::to_value(symbol).map_err(|e|e.to_string())?;
        value["location"]=symbol_location(report,symbol)?;value["exportCandidate"]=json!(eligible_export(report,symbol));value["externalRequirement"]=json!(eligible_import(report,symbol));symbols.push(value);}
    let mut relocations=Vec::with_capacity(report.relocations.len());for relocation in &report.relocations{cancelled(stop)?;let mut value=serde_json::to_value(relocation).map_err(|e|e.to_string())?;
        value["target"]=if report.header.kind==1{let s=&report.sections[relocation.target_section.ok_or("E_CONTINUATION: relocation target")?as usize];
            json!({"section":s.index,"sectionOffset":relocation.offset,"withinTargetSection":relocation.offset<s.size,"fileOffset":if s.kind==8||relocation.offset>=s.size{None}else{Some(add(s.offset,relocation.offset)?)}})}
            else{json!({"address":relocation.offset,"mappings":mappings(report,relocation.offset,1)?})};
        value["semantics"]=json!({"symbolValueIsZero":relocation.symbol_index==0,"addend":if relocation.addend.is_some(){"explicit"}else{"implicit-at-relocation-site"},
            "processorRelocationFormulaKnown":false,"machine":report.header.machine,"writesPerformed":false});relocations.push(value);}
    let versioned=report.sections.iter().any(|s|matches!(s.kind,0x6fff_fffd..=0x6fff_ffff));
    Ok(json!({"id":input.id,"sourceRoot":input.source_root,"sha256":input.expected_sha256,"byteLength":input.bytes.len(),"sourceLabelsAreCallerSupplied":true,
        "header":report.header,"segments":report.segments,"sections":report.sections,"symbols":symbols,"relocations":relocations,"dynamicTables":report.dynamics,
        "dependencies":report.dependencies,"interpreters":report.interpreters,"diagnostics":report.diagnostics,"entryMappings":mappings(report,report.header.entry,1)?,
        "coverage":{"sectionTablesPresent":report.header.shcount!=0,"symbolTablesParsed":report.sections.iter().filter(|s|matches!(s.kind,2|11)).count(),
            "dynamicSymbolCountUnavailable":!report.dynamics.is_empty()&&!report.sections.iter().any(|s|s.kind==11),
            "symbolVersionConstraintsPresentButNotInterpreted":versioned,"machineInstructionsInterpreted":false,"runtimeBehaviorEstablished":false}}))
}
pub fn analyze(q:&Value,stop:&AtomicBool)->Result<Value,String>{
    // Parsing consumes only these supplied byte arrays. No filesystem path,
    // URI, process, library loader or device operation is opened here.
    let mut state=if let Some(checkpoint)=q.get("checkpoint"){
        if q.get("objects").is_some(){return Err("E_CONTINUATION: cannot replace source objects inside a binary continuation".into());}open(checkpoint,stop)?
    }else{start(q,stop)?};
    let grant=q.get("workGrant").map_or(Ok(4096),|value|value.as_u64().ok_or("E_TYPE: binary workGrant"))?;
    let memory=q.get("memoryBytes").map_or(Ok(64u64<<20),|value|value.as_u64().filter(|&n|n>0).ok_or("E_TYPE: binary memoryBytes"))?;
    let before=state.work;let mut reason="work-grant";
    while state.work-before<grant&&state.phase!="complete"{
        if stop.load(Ordering::Acquire){reason="cancelled";break;}if state.retained_estimate>memory{reason="memory-grant";break;}
        match state.step(stop){Ok(())=>{},Err(error)if error.starts_with("E_CANCELLED")=>{reason="cancelled";break;},Err(error)=>return Err(error)}
        state.work=state.work.checked_add(1).ok_or("E_RESOURCE: binary work counter")?;
    }
    let mut complete=state.phase=="complete";let mut objects=Vec::new();
    if complete{for (input,report)in state.inputs.iter().zip(&state.reports){match output_report(input,report,stop){
        Ok(report)=>objects.push(report),Err(error)if error.starts_with("E_CANCELLED")=>{complete=false;reason="cancelled";objects.clear();break;},Err(error)=>return Err(error)
    }}}
    Ok(json!({"schema":"asterion.control.binary-interpretation/1","state":if complete{"structural-analysis-complete"}else{"suspended"},"complete":complete,
        "reason":if complete{"supplied-source-structure-and-candidate-relationships-enumerated"}else{reason},"objects":objects,"relationships":state.relations,
        "progress":{"workThisGrant":state.work-before,"workTotal":state.work,"phase":state.phase,"previousTableRowsReplayed":0,"retainedMemoryEstimate":state.retained_estimate,
            "resumeIntegrityChecks":["source-bytes-sha256","header-binding","continuation-digest"]},
        "minimumMemoryBytes":if reason=="memory-grant"{Some(state.retained_estimate)}else{None},"checkpoint":seal(&state)?,
        "inputLimits":{"totalBytes":MAX_INPUT_BYTES,"objects":MAX_OBJECTS},"nativeConstructed":true,"executesInput":false,"loaderResolutionEstablished":false,
        "qualification":{"generalBinaryComprehension":false,"machineInstructionSemantics":false,"physicalAcceptance":false}}))
}

#[cfg(test)]mod tests{
    use super::*;
    fn put(bytes:&mut[u8],offset:usize,width:usize,value:u64,little:bool){for i in 0..width{let shift=if little{i}else{width-1-i};bytes[offset+i]=((value>>(shift*8))&255)as u8;}}
    fn append_string(bytes:&mut Vec<u8>,name:&[u8])->u64{let offset=bytes.len()as u64;bytes.extend_from_slice(name);bytes.push(0);offset}
    fn aligned(value:usize)->usize{(value+7)&!7}
    // Hand-built records exercise the class layouts independently of parsing.
    // No target executable is compiled or run, and fixtures contain no code.
    fn fixture(bits:u8,little:bool,defined:bool,visibility:u8,machine:u16,symbol_name:&[u8])->Vec<u8>{
        let is64=bits==64;let word=if is64{8}else{4};let eh=if is64{64}else{52};let ph=if is64{56}else{32};let sh=if is64{64}else{40};let sym=if is64{24}else{16};
        let base=0x10000u64;let payload=0x100usize;let mut strings=vec![0];let symbol_string=append_string(&mut strings,symbol_name);let library_string=append_string(&mut strings,b"libcomponent.so");
        let str_offset=payload+32;let sym_offset=aligned(str_offset+strings.len());let rel_offset=sym_offset+sym*2;let dynamic_offset=aligned(rel_offset+word*3);
        let dynamic=[(if defined{14}else{1},library_string),(5,base+str_offset as u64),(10,strings.len()as u64),(0,0)];
        let mut shstrings=vec![0];let mut names=vec![0];for value in [b".payload".as_slice(),b".dynstr",b".dynsym",b".rela.dyn",b".dynamic",b".shstrtab"]{names.push(append_string(&mut shstrings,value));}
        let shstr_offset=dynamic_offset+dynamic.len()*word*2;let sh_offset=aligned(shstr_offset+shstrings.len());let length=sh_offset+7*sh;let mut bytes=vec![0u8;length];
        bytes[..4].copy_from_slice(b"\x7fELF");bytes[4]=if is64{2}else{1};bytes[5]=if little{1}else{2};bytes[6]=1;
        let p=|bytes:&mut[u8],offset,width,value|put(bytes,offset,width,value,little);
        p(&mut bytes,16,2,3);p(&mut bytes,18,2,machine as u64);p(&mut bytes,20,4,1);p(&mut bytes,24,word,base+payload as u64);
        p(&mut bytes,if is64{32}else{28},word,eh as u64);p(&mut bytes,if is64{40}else{32},word,sh_offset as u64);
        let tail=if is64{52}else{40};for (n,value)in [eh,ph,1,sh,7,6].iter().enumerate(){p(&mut bytes,tail+n*2,2,*value as u64);}
        if is64{for (offset,width,value)in [(0,4,1),(4,4,5),(8,8,0),(16,8,base),(32,8,length as u64),(40,8,length as u64+64),(48,8,4096)]{p(&mut bytes,eh+offset,width,value);}}
        else{for (offset,value)in [(0,1),(4,0),(8,base),(16,length as u64),(20,length as u64+64),(24,5),(28,4096)]{p(&mut bytes,eh+offset,4,value);}}
        bytes[str_offset..str_offset+strings.len()].copy_from_slice(&strings);bytes[shstr_offset..shstr_offset+shstrings.len()].copy_from_slice(&shstrings);
        let s=sym_offset+sym;p(&mut bytes,s,4,symbol_string);
        if is64{p(&mut bytes,s+4,1,0x12);p(&mut bytes,s+5,1,visibility as u64);p(&mut bytes,s+6,2,u64::from(defined));p(&mut bytes,s+8,8,if defined{base+payload as u64}else{0});p(&mut bytes,s+16,8,if defined{16}else{0});}
        else{p(&mut bytes,s+4,4,if defined{base+payload as u64}else{0});p(&mut bytes,s+8,4,if defined{16}else{0});p(&mut bytes,s+12,1,0x12);p(&mut bytes,s+13,1,visibility as u64);p(&mut bytes,s+14,2,u64::from(defined));}
        p(&mut bytes,rel_offset,word,base+payload as u64+8);p(&mut bytes,rel_offset+word,word,if is64{(1u64<<32)|1}else{(1u64<<8)|1});p(&mut bytes,rel_offset+word*2,word,(-4i64)as u64);
        for (i,(tag,value))in dynamic.iter().enumerate(){p(&mut bytes,dynamic_offset+i*word*2,word,*tag);p(&mut bytes,dynamic_offset+i*word*2+word,word,*value);}
        let sections=[(0,0,0,0,0,0,0,0,0),(1,6,base+payload as u64,payload,32,0,0,8,0),(3,2,base+str_offset as u64,str_offset,strings.len(),0,0,1,0),
            (11,2,base+sym_offset as u64,sym_offset,sym*2,2,1,8,sym),(4,2,base+rel_offset as u64,rel_offset,word*3,3,1,8,word*3),
            (6,2,base+dynamic_offset as u64,dynamic_offset,dynamic.len()*word*2,2,0,8,word*2),(3,0,0,shstr_offset,shstrings.len(),0,0,1,0)];
        for (i,(kind,flags,address,offset,size,link,info,align,entry))in sections.iter().enumerate(){let at=sh_offset+i*sh;p(&mut bytes,at,4,names[i]);p(&mut bytes,at+4,4,*kind);
            if is64{for (relative,width,value)in [(8,8,*flags),(16,8,*address),(24,8,*offset as u64),(32,8,*size as u64),(40,4,*link),(44,4,*info),(48,8,*align),(56,8,*entry as u64)]{p(&mut bytes,at+relative,width,value);}}
            else{for (relative,value)in [(8,*flags),(12,*address),(16,*offset as u64),(20,*size as u64),(24,*link),(28,*info),(32,*align),(36,*entry as u64)]{p(&mut bytes,at+relative,4,value);}}
        }bytes
    }
    fn input(id:&str,bytes:Vec<u8>)->Value{json!({"id":id,"sourceRoot":format!("observed/{id}"),"expectedSha256":sha(&bytes,&AtomicBool::new(false)).unwrap(),"bytes":bytes})}
    fn finish(mut q:Value,work:u64)->Value{q["workGrant"]=json!(work);let stop=AtomicBool::new(false);for _ in 0..5000{let result=analyze(&q,&stop).unwrap();
        assert!(result["progress"]["workThisGrant"].as_u64().unwrap()<=work);if result["complete"]==true{return result;}
        q=json!({"checkpoint":result["checkpoint"],"workGrant":work});}panic!("fixture failed to finish");}
    #[test]fn both_classes_and_byte_orders_preserve_symbol_relocation_and_load_meaning(){
        for bits in [32,64]{for little in [true,false]{let bytes=fixture(bits,little,true,0,if bits==64{21}else{20},b"unanticipated_name");let result=finish(json!({"objects":[input("unit",bytes)]}),10000);
            let object=&result["objects"][0];assert_eq!(object["header"]["bits"],bits);assert_eq!(object["header"]["little"],little);
            let symbol=&object["symbols"][1];assert_eq!(symbol["name"]["text"],"unanticipated_name");assert_eq!(symbol["location"]["mappings"][0]["fileOffset"],256);assert_eq!(symbol["location"]["withinDeclaredSection"],true);
            let relocation=&object["relocations"][0];assert_eq!(relocation["symbol"],symbol["id"]);assert_eq!(relocation["addend"],-4);assert_eq!(relocation["target"]["mappings"][0]["fileOffset"],264);
            assert_eq!(relocation["semantics"]["processorRelocationFormulaKnown"],false);assert_eq!(object["dependencies"][0]["names"][0]["text"],"libcomponent.so");
        }}
    }
    #[test]fn exact_restart_preserves_all_eligible_providers_and_declares_abi_conflicts(){
        let objects=vec![input("consumer",fixture(64,true,false,0,62,b"compute")),input("first",fixture(64,true,true,0,62,b"compute")),input("second",fixture(64,true,true,3,62,b"compute")),
            input("hidden",fixture(64,true,true,2,62,b"compute")),input("another-architecture",fixture(64,true,true,0,183,b"compute"))];
        let q=json!({"objects":objects});let full=finish(q.clone(),10000);let resumed=finish(q,1);
        assert_eq!(full["objects"],resumed["objects"]);assert_eq!(full["relationships"],resumed["relationships"]);assert_eq!(full["progress"]["workTotal"],resumed["progress"]["workTotal"]);
        let requirement=full["relationships"].as_array().unwrap().iter().find(|r|r["kind"]=="symbol-requirement").unwrap();assert_eq!(requirement["status"],"ambiguous-providers");
        assert_eq!(requirement["candidates"].as_array().unwrap().len(),2);assert_eq!(requirement["incompatibleCandidates"].as_array().unwrap().len(),1);assert_eq!(requirement["runtimeResolutionEstablished"],false);
        let library=full["relationships"].as_array().unwrap().iter().find(|r|r["kind"]=="shared-library-requirement").unwrap();assert_eq!(library["names"][0]["text"],"libcomponent.so");assert_eq!(library["candidates"].as_array().unwrap().len(),4);
    }
    #[test]fn raw_name_bytes_remain_distinct_when_utf8_is_invalid(){
        let q=json!({"objects":[input("consumer",fixture(64,true,false,0,62,b"x\xff")),input("matching",fixture(64,true,true,0,62,b"x\xff")),input("different",fixture(64,true,true,0,62,b"x\xfe"))]});
        let result=finish(q,10000);let requirement=result["relationships"].as_array().unwrap().iter().find(|r|r["kind"]=="symbol-requirement").unwrap();
        assert_eq!(requirement["candidates"].as_array().unwrap().len(),1);assert_eq!(requirement["candidates"][0]["object"],"matching");assert!(requirement["name"]["text"].is_null());assert_eq!(requirement["name"]["bytes"],json!([120,255]));
    }
    #[test]fn memory_suspension_pin_integrity_and_malformed_ranges_never_report_success(){
        let bytes=fixture(64,true,true,0,62,b"compute");let stop=AtomicBool::new(false);let q=json!({"objects":[input("unit",bytes.clone())],"memoryBytes":1});
        let paused=analyze(&q,&stop).unwrap();assert_eq!(paused["state"],"suspended");assert_eq!(paused["reason"],"memory-grant");assert_eq!(paused["progress"]["workTotal"],0);
        assert_eq!(finish(json!({"checkpoint":paused["checkpoint"]}),1)["complete"],true);
        let mut corrupt=paused["checkpoint"].clone();corrupt["state"]["work"]=json!(99);assert!(analyze(&json!({"checkpoint":corrupt}),&stop).unwrap_err().contains("continuation changed"));
        let mut bad_pin=q.clone();bad_pin["objects"][0]["expectedSha256"]=json!("00");assert!(analyze(&bad_pin,&stop).unwrap_err().contains("SHA-256"));
        let mut range_error=bytes.clone();put(&mut range_error,40,8,u64::MAX-1,true);assert!(analyze(&json!({"objects":[input("unit",range_error)]}),&stop).unwrap_err().contains("ELF"));
        let mut truncated=bytes;truncated.truncate(70);assert!(analyze(&json!({"objects":[input("unit",truncated)]}),&stop).is_err());
        assert!(analyze(&json!({"checkpoint":paused["checkpoint"],"objects":[]}),&stop).unwrap_err().contains("replace"));
    }
    #[test]fn overlapping_load_mappings_and_zero_fill_are_preserved(){
        let bytes=fixture(64,true,true,0,62,b"compute");let h=header(&bytes).unwrap();let mut report=empty_report(h);let original=segment(&bytes,&report.header,0).unwrap();let base=original.address;let file_size=original.file_size;
        report.segments.push(original.clone());let mut alternative=original;alternative.index=1;alternative.offset=1;report.segments.push(alternative);
        let values=mappings(&report,base+8,4).unwrap();assert_eq!(values.len(),2);assert_eq!(values[0]["fileOffset"],8);assert_eq!(values[1]["fileOffset"],9);
        let zero=mappings(&report,base+file_size+8,4).unwrap();assert!(zero.iter().all(|m|m["zeroFill"]==true&&m["fileOffset"].is_null()));
        assert!(mappings(&report,u64::MAX,4).is_err());
    }
    #[test]fn sectionless_dynamic_dependencies_resolve_through_load_mapping_without_inventing_symbol_count(){
        let mut bytes=fixture(64,true,false,0,62,b"compute");let h=header(&bytes).unwrap();let dynamic=section(&bytes,&h,5).unwrap();
        put(&mut bytes,56,2,2,true);let at=64+56;
        for (relative,width,value)in [(0,4,2),(4,4,6),(8,8,dynamic.offset),(16,8,dynamic.address),(32,8,dynamic.size),(40,8,dynamic.size),(48,8,8)]{put(&mut bytes,at+relative,width,value,true);}
        put(&mut bytes,40,8,0,true);put(&mut bytes,60,2,0,true);put(&mut bytes,62,2,0,true);
        let result=finish(json!({"objects":[input("stripped",bytes)]}),1);let object=&result["objects"][0];
        assert_eq!(object["dependencies"][0]["names"][0]["text"],"libcomponent.so");assert_eq!(object["symbols"],json!([]));
        assert_eq!(object["coverage"]["dynamicSymbolCountUnavailable"],true);assert_eq!(object["coverage"]["sectionTablesPresent"],false);
    }
    #[test]fn public_continuation_is_rejected_and_authenticated_pinned_state_can_continue(){
        let fresh=crate::dispatch(json!({"operation":"reasoning.analyze_binary","objects":[input("unit",fixture(64,true,true,0,62,b"compute"))],"workGrant":1})).unwrap();
        assert_eq!(fresh["complete"],false);let resumed=json!({"operation":"reasoning.analyze_binary","checkpoint":fresh["checkpoint"],"workGrant":1});
        assert!(crate::dispatch(resumed.clone()).unwrap_err().starts_with("E_PERMISSION"));
        let authorized=crate::dispatch_host(resumed).unwrap();assert_eq!(authorized["progress"]["workTotal"],2);assert_eq!(authorized["progress"]["workThisGrant"],1);
    }
}
