//! Immutable source-trained contextual semantic hypotheses, separate from the
//! original structural component and from canonical accepted language models.
use crate::{StructureModel,Result,semantic_graph::{self,SemanticGraphModel}};
use std::{io::Read,sync::OnceLock};
static PARTS:&[&[u8]]=&[
    include_bytes!("../assets/contextual-semantic-000.gzpart"),
    include_bytes!("../assets/contextual-semantic-001.gzpart"),
    include_bytes!("../assets/contextual-semantic-002.gzpart"),
    include_bytes!("../assets/contextual-semantic-003.gzpart"),
    include_bytes!("../assets/contextual-semantic-004.gzpart"),
    include_bytes!("../assets/contextual-semantic-005.gzpart"),
    include_bytes!("../assets/contextual-semantic-006.gzpart")
];
pub const MODEL_REVISION:&str="0010e27af8cacfbb4312eadf223581bd0b900018b711e0f222863c9120efcb2b";
pub const RESIDENT_BYTES:u64=10396389;
pub const LOAD_MEMORY_BYTES:u64=48<<20;
const DECODE_BYTES:u64=20197363;
static MODEL:OnceLock<Result<SemanticGraphModel>>=OnceLock::new();
struct Shards{part:usize,offset:usize}
impl Read for Shards{fn read(&mut self,out:&mut[u8])->std::io::Result<usize>{if out.is_empty(){return Ok(0);}while let Some(part)=PARTS.get(self.part){if self.offset>=part.len(){self.part+=1;self.offset=0;continue;}let n=out.len().min(part.len()-self.offset);out[..n].copy_from_slice(&part[self.offset..self.offset+n]);self.offset+=n;return Ok(n);}Ok(0)}}
pub fn loaded()->bool{MODEL.get().is_some_and(|model|model.is_ok())}
pub fn required_memory()->u64{if loaded(){2<<20}else{LOAD_MEMORY_BYTES+crate::DECODE_STREAM_BUFFER_BYTES as u64}}
pub fn model(structure:&StructureModel,memory:u64)->Result<&'static SemanticGraphModel>{
    if memory<required_memory(){return Err(format!("E_RESOURCE: native contextual semantics requires {} bytes",required_memory()));}
    let result=MODEL.get_or_init(||{let result=semantic_graph::read_gzip_with_extra_memory(Shards{part:0,offset:0},structure,DECODE_BYTES,memory.saturating_sub(LOAD_MEMORY_BYTES+crate::DECODE_STREAM_BUFFER_BYTES as u64))?;
        if result.revision!=MODEL_REVISION{return Err("E_INTEGRITY: embedded contextual semantic revision changed".into());}Ok(result)});
    result.as_ref().map_err(Clone::clone)
}
/// Defer only for a physical memory grant; a damaged component remains an
/// explicit integrity error rather than silently dropping semantics.
pub fn optional_model(structure:&StructureModel,memory:u64)->Result<Option<&'static SemanticGraphModel>>{
    if memory<required_memory(){Ok(None)}else{model(structure,memory).map(Some)}
}

pub fn resident_coefficients()->usize{MODEL.get().and_then(|v|v.as_ref().ok()).map(|m|m.coefficient_count()).unwrap_or(0)}
