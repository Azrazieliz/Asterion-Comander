//! On-demand source-trained language packs. Structural parameters, original
//! corpus surface inventories and independent assessments remain distinct.
//! Availability of a pack is not a general linguistic qualification.
use crate::{StructureModel,Result,read_gzip};
use serde_json::Value;use sha2::{Digest,Sha256};
use std::{io::Read,sync::OnceLock};
static FR_PARTS:&[&[u8]]=&[
 include_bytes!("../assets/multilingual-fr-structure-000.gzpart"),
 include_bytes!("../assets/multilingual-fr-structure-001.gzpart"),
 include_bytes!("../assets/multilingual-fr-structure-002.gzpart"),
 include_bytes!("../assets/multilingual-fr-structure-003.gzpart"),
 include_bytes!("../assets/multilingual-fr-structure-004.gzpart"),
 include_bytes!("../assets/multilingual-fr-structure-005.gzpart"),
 include_bytes!("../assets/multilingual-fr-structure-006.gzpart"),
 include_bytes!("../assets/multilingual-fr-structure-007.gzpart"),
];
const FR_MANIFEST:&str=include_str!("../assets/multilingual-fr-manifest.json");
const FR_RECEIPT:&str=include_str!("../assets/multilingual-fr-source-receipt.json");
const FR_SURFACE:&str=include_str!("../assets/multilingual-fr-surface-inventory.json");
static FR:OnceLock<Result<Pack>>=OnceLock::new();
pub struct Pack{pub model:StructureModel,pub surface:Value,pub receipt:Value,pub manifest:Value}
struct Shards{part:usize,offset:usize}
impl Read for Shards{fn read(&mut self,out:&mut[u8])->std::io::Result<usize>{if out.is_empty(){return Ok(0);}while let Some(part)=FR_PARTS.get(self.part){if self.offset>=part.len(){self.part+=1;self.offset=0;continue;}let size=out.len().min(part.len()-self.offset);out[..size].copy_from_slice(&part[self.offset..self.offset+size]);self.offset+=size;return Ok(size);}Ok(0)}}
pub fn available()->Vec<&'static str>{vec!["fr"]}
pub fn loaded(language:&str)->bool{language=="fr"&&FR.get().is_some_and(|v|v.is_ok())}
fn manifest()->Result<Value>{serde_json::from_str(FR_MANIFEST).map_err(|e|e.to_string())}
pub fn required_memory(language:&str)->Result<Option<u64>>{
 if language!="fr"{return Ok(None);}
 if loaded(language){return Ok(Some(2<<20));}
 let manifest=manifest()?;let decoded=manifest["decodedBytes"].as_u64().ok_or("E_INTEGRITY: multilingual decoded extent")?;let resident=manifest["residentBytes"].as_u64().ok_or("E_INTEGRITY: multilingual resident extent")?;
 Ok(Some(decoded.saturating_add(resident).saturating_add(crate::DECODE_STREAM_BUFFER_BYTES as u64).saturating_add(4<<20)))
}
pub fn get(language:&str,memory:u64)->Result<Option<&'static Pack>>{
 let language=language.split(['-','_']).next().unwrap_or(language).to_ascii_lowercase();
 if language!="fr"{return Ok(None);}
 let required=required_memory(&language)?.ok_or("E_LANGUAGE: missing multilingual pack")?;
 if memory<required{return Err(format!("E_RESOURCE: native multilingual structure pack requires {required} bytes"));}
 let pack=FR.get_or_init(||{
  let manifest=manifest()?;let receipt:Value=serde_json::from_str(FR_RECEIPT).map_err(|e|e.to_string())?;let surface:Value=serde_json::from_str(FR_SURFACE).map_err(|e|e.to_string())?;
  let mut surface_body=surface.clone();if let Some(row)=surface_body.as_object_mut(){row.remove("revision");}
  let surface_sha=format!("{:x}",Sha256::digest(serde_json::to_vec(&surface_body).map_err(|e|e.to_string())?));
  let mut h=Sha256::new();let mut size=0u64;for part in FR_PARTS{h.update(part);size=size.saturating_add(part.len()as u64);}
  let sha=format!("{:x}",h.finalize());let decoded=manifest["decodedBytes"].as_u64().ok_or("E_INTEGRITY: multilingual source extent")?;
  if manifest["language"]!="fr"||manifest["gzipSha256"]!=sha||manifest["gzipBytes"]!=size||receipt["candidateSha256"]!=sha||receipt["externalModelUsed"]!=false||
   manifest["fitSha256"]!=receipt["source"]["fitSha256"]||surface["fitSha256"]!=manifest["fitSha256"]||surface["revision"]!=manifest["surfaceRevision"]||surface["revision"]!=surface_sha||manifest["parts"].as_array().is_none_or(|v|v.len()!=FR_PARTS.len()){return Err("E_INTEGRITY: multilingual source/model/surface linkage".into());}
  let model=read_gzip(Shards{part:0,offset:0},decoded.saturating_add(1<<20))?;
  if model.revision!=manifest["revision"]||model.language!="fr"||model.training["fitSha256"]!=manifest["fitSha256"]{return Err("E_INTEGRITY: multilingual native structural model revision".into());}
  Ok(Pack{model,surface,receipt,manifest})
 });
 pack.as_ref().map(Some).map_err(Clone::clone)
}
