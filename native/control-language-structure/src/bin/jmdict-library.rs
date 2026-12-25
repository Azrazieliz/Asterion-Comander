//! Explicit owner-provisioned source library, no network and no automatic
//! installation. The chosen package folder contains independently compressed
//! records and index buckets, not an unrestricted raw record store.
use control_language_structure::{jmdict_paged_records as pages,jmdict_source_index as index};
use std::io::{BufReader,BufWriter,Read,Write};use std::fs::{self,File};use std::path::Path;use std::sync::atomic::AtomicBool;use serde_json::{json,Value};use sha2::{Sha256,Digest};
fn sha(d:&[u8])->String{format!("{:x}",Sha256::digest(d))}
fn read_bound(path:&Path,n:u64)->std::io::Result<Vec<u8>>{let f=File::open(path)?;let mut bytes=Vec::new();f.take(n+1).read_to_end(&mut bytes)?;if bytes.len()as u64>n{return Err(std::io::Error::new(std::io::ErrorKind::InvalidData,"source library file oversized"));}Ok(bytes)}
fn main()->Result<(),Box<dyn std::error::Error>>{
 let a:Vec<_>=std::env::args().skip(1).collect();let cancel=AtomicBool::new(false);
 match a.iter().map(String::as_str).collect::<Vec<_>>().as_slice(){
 ["pack",records,receipt,license,docs,dir]=>{
 let dir=Path::new(dir);let meta:Value=serde_json::from_slice(&read_bound(Path::new(receipt),8<<20)?)?;
 let licence=read_bound(Path::new(license),1<<20)?;if meta["originalSource"]["license"]["sha256"]!=sha(&licence){return Err("source-licence hash mismatch".into());}
 let doc=read_bound(Path::new(docs),4<<20)?;if doc.is_empty(){return Err("original documentation missing".into());}
 if let Some(expected)=meta["originalSource"]["documentation"]["sha256"].as_str(){if expected!=sha(&doc){return Err("source-documentation hash mismatch".into());}}
 fs::create_dir(dir)?;fs::write(dir.join("LICENSE.html"),licence)?;fs::write(dir.join("DOCUMENTATION.html"),&doc)?;
 let raw=||File::open(records).map(BufReader::new);
 let mut writers=Vec::new();
 for i in 0..256{writers.push(flate2::write::GzEncoder::new(BufWriter::new(File::create(dir.join(format!("index-{i:03}.gz")))?),flate2::Compression::fast()));}
 let manifest=index::acquire(raw()?,&mut writers,&meta,512<<20,&cancel)?;
 for w in writers{w.finish()?.flush()?;}
 let record_pages=pages::pack(raw()?,&meta,|i,p|fs::write(dir.join(format!("records-{i:04}.gz")),p),&cancel)?;
 let mut package=json!({"schema":"asterion.control.jmdict-independent-source-library/1","sourceIndex":manifest,"recordPages":record_pages,"sourceLicence":"CC-BY-SA-4.0","attribution":"JMdict/EDICT Project; James William Breen and the Electronic Dictionary Research and Development Group","modifications":"Original entries and senses transformed to native JSON records; reversible indexed byte packaging.","documentationSha256":sha(&doc),"externalModel":false});
 package["revision"]=json!(sha(&serde_json::to_vec(&package)?));fs::write(dir.join("library.json"),serde_json::to_vec(&package)?)?;println!("{}",package["revision"]);
 }
 ["lookup",dir,pinned_revision,language,word]=>{
 let dir=Path::new(dir);let mut p:Value=serde_json::from_slice(&read_bound(&dir.join("library.json"),4<<20)?)?;
 let actual=p.as_object_mut().ok_or("invalid package")?.remove("revision").ok_or("missing package revision")?;
 if p["schema"]!="asterion.control.jmdict-independent-source-library/1"||actual.as_str()!=Some(*pinned_revision)||actual!=sha(&serde_json::to_vec(&p)?){return Err("indexed source library does not match pinned revision".into());}
 let m=&p["sourceIndex"];let bucket=index::selected_bucket(language,word)?;
 let gzip=flate2::read::GzDecoder::new(File::open(dir.join(format!("index-{bucket:03}.gz")))?);
 let records=pages::Records::new(&p["recordPages"],&m["originalRecordStreamSha256"],|i,n|read_bound(&dir.join(format!("records-{i:04}.gz")),n))?;
 let result=index::lookup(BufReader::new(gzip),records,m,language,word,64<<20,64,&cancel)?;println!("{}",serde_json::to_string(&result)?);
 }
 _=>return Err("usage: pack records.jsonl receipt.json LICENSE.html DOCUMENTATION.html NEW_DIRECTORY | lookup DIRECTORY PINNED_REVISION ja|en WORD".into()),
 }Ok(())
}
