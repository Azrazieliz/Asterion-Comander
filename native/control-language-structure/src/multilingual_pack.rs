//! On-demand source-trained language packs. Structural parameters, original
//! corpus surface inventories, raw spelling segmenters and independent
//! assessments remain distinct. Pack availability is not universal language
//! qualification. Each original source artifact is checked before admission.
use crate::{StructureModel,Result,read_gzip};
use serde_json::Value;use sha2::{Digest,Sha256};
use std::{io::Read,sync::OnceLock};
static FR_PARTS:&[&[u8]]=&[
 include_bytes!("../assets/multilingual-fr-structure-000.gzpart"),include_bytes!("../assets/multilingual-fr-structure-001.gzpart"),
 include_bytes!("../assets/multilingual-fr-structure-002.gzpart"),include_bytes!("../assets/multilingual-fr-structure-003.gzpart"),
 include_bytes!("../assets/multilingual-fr-structure-004.gzpart"),include_bytes!("../assets/multilingual-fr-structure-005.gzpart"),
 include_bytes!("../assets/multilingual-fr-structure-006.gzpart"),include_bytes!("../assets/multilingual-fr-structure-007.gzpart"),
];
static JA_PARTS:&[&[u8]]=&[
 include_bytes!("../assets/multilingual-ja-structure-000.gzpart"),include_bytes!("../assets/multilingual-ja-structure-001.gzpart"),
 include_bytes!("../assets/multilingual-ja-structure-002.gzpart"),include_bytes!("../assets/multilingual-ja-structure-003.gzpart"),
 include_bytes!("../assets/multilingual-ja-structure-004.gzpart"),include_bytes!("../assets/multilingual-ja-structure-005.gzpart"),
 include_bytes!("../assets/multilingual-ja-structure-006.gzpart"),
];
static DE_PARTS:&[&[u8]]=&[
 include_bytes!("../assets/multilingual-de-structure-000.gzpart"),include_bytes!("../assets/multilingual-de-structure-001.gzpart"),
 include_bytes!("../assets/multilingual-de-structure-002.gzpart"),include_bytes!("../assets/multilingual-de-structure-003.gzpart"),
 include_bytes!("../assets/multilingual-de-structure-004.gzpart"),include_bytes!("../assets/multilingual-de-structure-005.gzpart"),
];
static FR:OnceLock<Result<Pack>>=OnceLock::new();static JA:OnceLock<Result<Pack>>=OnceLock::new();static DE:OnceLock<Result<Pack>>=OnceLock::new();
struct Source{language:&'static str,parts:&'static[&'static[u8]],manifest:&'static str,receipt:&'static str,surface:&'static str,segmentation:Option<(&'static str,&'static str)>,cell:&'static OnceLock<Result<Pack>>}
fn source(language:&str)->Option<Source>{match language{
 "fr"=>Some(Source{language:"fr",parts:FR_PARTS,manifest:include_str!("../assets/multilingual-fr-manifest.json"),receipt:include_str!("../assets/multilingual-fr-source-receipt.json"),surface:include_str!("../assets/multilingual-fr-surface-inventory.json"),segmentation:None,cell:&FR}),
 "de"=>Some(Source{language:"de",parts:DE_PARTS,manifest:include_str!("../assets/multilingual-de-manifest.json"),receipt:include_str!("../assets/multilingual-de-source-receipt.json"),surface:include_str!("../assets/multilingual-de-surface-inventory.json"),segmentation:None,cell:&DE}),
 "ja"=>Some(Source{language:"ja",parts:JA_PARTS,manifest:include_str!("../assets/multilingual-ja-manifest.json"),receipt:include_str!("../assets/multilingual-ja-source-receipt.json"),surface:include_str!("../assets/multilingual-ja-surface-inventory.json"),segmentation:Some((include_str!("../assets/multilingual-ja-segmentation.json"),include_str!("../assets/multilingual-ja-segmentation-receipt.json"))),cell:&JA}),_=>None}}
pub struct Pack{pub model:StructureModel,pub surface:Value,pub receipt:Value,pub manifest:Value}
struct Shards{parts:&'static[&'static[u8]],part:usize,offset:usize}
impl Read for Shards{fn read(&mut self,out:&mut[u8])->std::io::Result<usize>{if out.is_empty(){return Ok(0);}while let Some(part)=self.parts.get(self.part){if self.offset>=part.len(){self.part+=1;self.offset=0;continue;}let size=out.len().min(part.len()-self.offset);out[..size].copy_from_slice(&part[self.offset..self.offset+size]);self.offset+=size;return Ok(size);}Ok(0)}}
fn hash(data:&[u8])->String{format!("{:x}",Sha256::digest(data))}
fn decode(text:&str)->Result<Value>{serde_json::from_str(text).map_err(|e|e.to_string())}
pub fn available()->Vec<&'static str>{vec!["fr","ja","de"]}
pub fn loaded(language:&str)->bool{source(language).is_some_and(|s|s.cell.get().is_some_and(|v|v.is_ok()))}
pub fn resident_loaded()->u64{available().into_iter().filter_map(|l|source(l)).filter_map(|s|s.cell.get().and_then(|v|v.as_ref().ok())).map(|p|crate::resident_bytes(&p.model)).sum()}
pub fn required_memory(language:&str)->Result<Option<u64>>{
 let Some(s)=source(language)else{return Ok(None);};if loaded(language){return Ok(Some(2<<20));}
 let manifest=decode(s.manifest)?;let decoded=manifest["decodedBytes"].as_u64().ok_or("E_INTEGRITY: multilingual decoded extent")?;let resident=manifest["residentBytes"].as_u64().ok_or("E_INTEGRITY: multilingual resident extent")?;
 let profile=manifest["segmentationBytes"].as_u64().unwrap_or(0);
 Ok(Some(decoded.saturating_add(resident).saturating_add(profile).saturating_add(crate::DECODE_STREAM_BUFFER_BYTES as u64).saturating_add(4<<20)))
}
pub fn status()->Result<Value>{let mut rows=vec![];for language in available(){let s=source(language).ok_or("E_LANGUAGE: missing embedded source descriptor")?;let manifest=decode(s.manifest)?;rows.push(serde_json::json!({"language":language,"loaded":loaded(language),"candidateStructureRevision":manifest["revision"],"rawSegmentationAcquired":s.segmentation.is_some(),"minimumLoadMemoryBytes":required_memory(language)?,"estimatedResidentBytes":manifest["residentBytes"],"heldoutStructuralMetrics":decode(s.receipt)?["heldoutMetrics"],"rawDependencyPipelineMetrics":manifest["rawDependencyPipelineMetrics"],"generalLanguageQualified":false}));}Ok(serde_json::json!({"packs":rows,"residentLoadedBytes":resident_loaded(),"externalModel":false}))}
pub fn get(language:&str,memory:u64)->Result<Option<&'static Pack>>{
 let language=language.split(['-','_']).next().unwrap_or(language).to_ascii_lowercase();let Some(s)=source(&language)else{return Ok(None);};
 let required=required_memory(&language)?.ok_or("E_LANGUAGE: missing multilingual pack")?;
 if memory<required{return Err(format!("E_RESOURCE: native multilingual structure pack requires {required} bytes"));}
 let pack=s.cell.get_or_init(||{
  let manifest=decode(s.manifest)?;let receipt=decode(s.receipt)?;let surface=decode(s.surface)?;
  let mut surface_body=surface.clone();if let Some(row)=surface_body.as_object_mut(){row.remove("revision");}
  let surface_sha=hash(&serde_json::to_vec(&surface_body).map_err(|e|e.to_string())?);
  let mut h=Sha256::new();let mut size=0u64;for part in s.parts{h.update(part);size=size.saturating_add(part.len()as u64);}
  let sha=format!("{:x}",h.finalize());let decoded=manifest["decodedBytes"].as_u64().ok_or("E_INTEGRITY: multilingual source extent")?;
  if manifest["language"]!=s.language||manifest["gzipSha256"]!=sha||manifest["gzipBytes"]!=size||receipt["candidateSha256"]!=sha||receipt["externalModelUsed"]!=false||
   manifest["fitSha256"]!=receipt["source"]["fitSha256"]||surface["fitSha256"]!=manifest["fitSha256"]||surface["revision"]!=manifest["surfaceRevision"]||surface["revision"]!=surface_sha||manifest["parts"].as_array().is_none_or(|v|v.len()!=s.parts.len()){return Err("E_INTEGRITY: multilingual source/model/surface linkage".into());}
  let mut model=read_gzip(Shards{parts:s.parts,part:0,offset:0},decoded.saturating_add(1<<20))?;
  if model.revision!=manifest["revision"]||model.language!=s.language||model.training["fitSha256"]!=manifest["fitSha256"]{return Err("E_INTEGRITY: multilingual native structural model revision".into());}
  if let Some((profile,proof))=s.segmentation{
   let profile_hash=hash(profile.as_bytes());let segmentation_receipt=decode(proof)?;
   if manifest["segmentationSha256"]!=profile_hash||manifest["segmentationReceiptSha256"]!=hash(proof.as_bytes())||segmentation_receipt["profileSha256"]!=profile_hash||segmentation_receipt["externalModel"]!=false||segmentation_receipt["goldBoundariesProvidedAtInference"]!=false{return Err("E_INTEGRITY: native multilingual segmentation source linkage".into());}
   crate::attach_source_segmentation(&mut model,decode(profile)?,segmentation_receipt)?;
   if crate::resident_bytes(&model)>manifest["residentBytes"].as_u64().unwrap_or(0).saturating_add(4<<20){return Err("E_RESOURCE: native multilingual segmentation resident extent".into());}
  }
  Ok(Pack{model,surface,receipt,manifest})
 });
 pack.as_ref().map(Some).map_err(Clone::clone)
}

/// Find candidate acquired languages using original source-attested lexical
/// forms, before loading a large dependency model. This is only a lexical
/// proposal; the later full native structural interpretation still qualifies
/// each clause and ambiguous multilingual proposals stay unresolved.
pub fn lexical_language_candidates(text:&str)->Vec<&'static str>{
 let words=text.split(|c:char|!c.is_alphabetic()&&c!='\''&&c!='’').filter(|w|!w.is_empty()).map(str::to_lowercase).collect::<std::collections::BTreeSet<_>>();
 available().into_iter().filter(|language|source(language).and_then(|s|decode(s.surface).ok()).is_some_and(|profile|profile["finiteVerbForms"].as_object().into_iter().flat_map(|m|m.values()).flat_map(|rows|rows.as_array().into_iter().flatten()).any(|r|r["surface"].as_str().is_some_and(|form|words.contains(form))))).collect()
}
