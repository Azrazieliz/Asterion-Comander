//! Source-trained discourse punctuation-boundary component. Source
//! segmentation is still a hypothesis and never grants effect authority.
use crate::{boundary::{self,BoundaryModel},Result};
use std::sync::OnceLock;
pub const MODEL_REVISION:&str="7b6503130a032e618d024b396506d48458768d540951da138d3e8aaa13addf2e";
pub const RESIDENT_BYTES:u64=283920;
const DECODE_BYTES:u64=416810;
static MODEL:OnceLock<Result<BoundaryModel>>=OnceLock::new();
pub fn required_memory()->u64{if MODEL.get().is_some_and(|v|v.is_ok()){65536}else{(2<<20)+crate::DECODE_STREAM_BUFFER_BYTES as u64}}
pub fn model(memory:u64)->Result<&'static BoundaryModel>{
    if memory<required_memory(){return Err(format!("E_RESOURCE: native discourse boundary requires {} bytes",required_memory()));}
    MODEL.get_or_init(||{let result=boundary::read_gzip(&include_bytes!("../assets/discourse-boundary-model.json.gz")[..],DECODE_BYTES)?;
        if result.revision!=MODEL_REVISION{return Err("E_INTEGRITY: discourse boundary revision changed".into());}Ok(result)}).as_ref().map_err(Clone::clone)
}

pub fn resident_coefficients()->usize{MODEL.get().and_then(|v|v.as_ref().ok()).map(|m|m.coefficient_count()).unwrap_or(0)}
