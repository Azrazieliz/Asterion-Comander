//! Typed source reads for Android AssetManager, host library, or local
//! resource grants. No request path, URL, socket, detector or world fact.
use crate::{jmdict_paged_records as pages,jmdict_source_index as index};
use serde_json::Value;use sha2::{Sha256,Digest};use std::io::{self,BufReader,Cursor};use std::sync::atomic::AtomicBool;
#[derive(Clone,Copy)]pub enum Piece{Manifest,Index(u8),Records(u16)}
pub fn lookup<F:FnMut(Piece,u64)->io::Result<Vec<u8>>>(mut read:F,revision:&str,lang:&str,word:&str,grant:u64,max_rows:usize,cancel:&AtomicBool)->Result<Value,String>{
 if !(24<<20..=256<<20).contains(&grant)||!(1..=64).contains(&max_rows){return Err("E_RESOURCE: original dictionary grant".into());}
 if revision.len()!=64||!revision.bytes().all(|c|c.is_ascii_hexdigit()){return Err("E_SOURCE: missing independent dictionary pin".into());}
 let b=index::selected_bucket(lang,word)?;let manifest=read(Piece::Manifest,2<<20).map_err(|e|e.to_string())?;if manifest.len()>2<<20{return Err("E_RESOURCE: dictionary manifest exceeds grant".into());}let mut p:Value=serde_json::from_slice(&manifest).map_err(|e|e.to_string())?;
 let actual=p.as_object_mut().ok_or("E_INTEGRITY: dictionary root")?.remove("revision").ok_or("E_INTEGRITY: dictionary revision absent")?;
 if p["schema"]!="asterion.control.jmdict-independent-source-library/1"||p["externalModel"]!=false||actual!=revision||actual!=format!("{:x}",Sha256::digest(serde_json::to_vec(&p).map_err(|e|e.to_string())?)){return Err("E_INTEGRITY: dictionary package differs from release pin".into());}
 let m=&p["sourceIndex"];let bucket_raw=m["buckets"][b]["decodedBytes"].as_u64().ok_or("E_INTEGRITY: source index bucket extent")?;
 if bucket_raw>8<<20{return Err("E_RESOURCE: original dictionary index shard size".into());}
 let packed=read(Piece::Index(b as u8),bucket_raw+4096).map_err(|e|e.to_string())?;if packed.len()as u64>bucket_raw+4096{return Err("E_INTEGRITY: original dictionary index stream oversized".into());}
 let decoder=flate2::read::GzDecoder::new(Cursor::new(packed));
 let records=pages::Records::new(&p["recordPages"],&m["originalRecordStreamSha256"],|i,n|{let i=u16::try_from(i).map_err(|_|io::Error::new(io::ErrorKind::InvalidData,"record page overflow"))?;read(Piece::Records(i),n)}).map_err(|e|e.to_string())?;
 let mut result=index::lookup(BufReader::new(decoder),records,m,lang,word,grant.saturating_sub(16<<20),max_rows,cancel)?;
 result["authorizedPackageRevision"]=Value::String(revision.to_owned());result["sourceAttribution"]=p["attribution"].clone();result["scope"]=Value::String("original source lexical evidence only; not a current-utterance meaning".into());Ok(result)
}
