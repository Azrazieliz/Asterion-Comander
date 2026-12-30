//! Immutable, locally trained general structure and contextual semantic component.
use crate::{StructureModel,Result,read_gzip_with_extra_memory};
use std::{io::Read,sync::OnceLock};
static PARTS:&[&[u8]]=&[
    include_bytes!("../assets/general-objective-model-000.gzpart"),
    include_bytes!("../assets/general-objective-model-001.gzpart"),
    include_bytes!("../assets/general-objective-model-002.gzpart"),
    include_bytes!("../assets/general-objective-model-003.gzpart"),
    include_bytes!("../assets/general-objective-model-004.gzpart"),
    include_bytes!("../assets/general-objective-model-005.gzpart"),
    include_bytes!("../assets/general-objective-model-006.gzpart"),
    include_bytes!("../assets/general-objective-model-007.gzpart"),
    include_bytes!("../assets/general-objective-model-008.gzpart"),
    include_bytes!("../assets/general-objective-model-009.gzpart"),
    include_bytes!("../assets/general-objective-model-010.gzpart"),
    include_bytes!("../assets/general-objective-model-011.gzpart"),
    include_bytes!("../assets/general-objective-model-012.gzpart"),
    include_bytes!("../assets/general-objective-model-013.gzpart"),
    include_bytes!("../assets/general-objective-model-014.gzpart"),
    include_bytes!("../assets/general-objective-model-015.gzpart"),
    include_bytes!("../assets/general-objective-model-016.gzpart"),
    include_bytes!("../assets/general-objective-model-017.gzpart"),
    include_bytes!("../assets/general-objective-model-018.gzpart"),
    include_bytes!("../assets/general-objective-model-019.gzpart"),
    include_bytes!("../assets/general-objective-model-020.gzpart"),
    include_bytes!("../assets/general-objective-model-021.gzpart"),
    include_bytes!("../assets/general-objective-model-022.gzpart"),
    include_bytes!("../assets/general-objective-model-023.gzpart"),
    include_bytes!("../assets/general-objective-model-024.gzpart"),
    include_bytes!("../assets/general-objective-model-025.gzpart")
];
pub const MODEL_REVISION:&str="0ea625a4887a9b8855ec37d744e16db44cb1f15ab4fe47e9bdbc77e21529ecde";
pub const RESIDENT_BYTES:u64=49968904;
pub const LOAD_MEMORY_BYTES:u64=108326416;
const DECODE_BYTES:u64=73888951;
static MODEL:OnceLock<Result<StructureModel>>=OnceLock::new();
struct Shards{part:usize,offset:usize}
impl Read for Shards{fn read(&mut self,out:&mut[u8])->std::io::Result<usize>{if out.is_empty(){return Ok(0);}while let Some(part)=PARTS.get(self.part){if self.offset>=part.len(){self.part+=1;self.offset=0;continue;}let n=out.len().min(part.len()-self.offset);out[..n].copy_from_slice(&part[self.offset..self.offset+n]);self.offset+=n;return Ok(n);}Ok(0)}}
pub fn loaded()->bool{MODEL.get().is_some_and(|model|model.is_ok())}
pub fn required_memory()->u64{if loaded(){2<<20}else{LOAD_MEMORY_BYTES+crate::DECODE_STREAM_BUFFER_BYTES as u64}}
pub fn model(memory:u64)->Result<&'static StructureModel>{if memory<required_memory(){return Err(format!("E_RESOURCE: native general structure requires {} bytes",required_memory()));}let result=MODEL.get_or_init(||{let model=read_gzip_with_extra_memory(Shards{part:0,offset:0},DECODE_BYTES,memory.saturating_sub(LOAD_MEMORY_BYTES+crate::DECODE_STREAM_BUFFER_BYTES as u64))?;if model.revision!=MODEL_REVISION{return Err("E_INTEGRITY: embedded learned structure revision changed".into());}Ok(model)});result.as_ref().map_err(Clone::clone)}

pub fn resident_coefficients()->usize{MODEL.get().and_then(|v|v.as_ref().ok()).map(crate::structure_coefficient_count).unwrap_or(0)}
