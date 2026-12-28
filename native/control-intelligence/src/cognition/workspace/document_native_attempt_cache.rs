//! Exact in-process memo of one completed native document assertion-reading
//! method, never a cache of world truth or a negative fact. Unresolved
//! deterministic attempts can be reused only at the same or a smaller
//! actual resource grant; a stronger method/changed model or original
//! source reopens acquisition. Independent alternative readers still run.
use super::*;
use sha2::{Digest,Sha256};
use std::collections::VecDeque;
use std::io::{self,Write};
use std::sync::{Mutex,OnceLock};
use std::time::{Duration,Instant};
struct HashWriter(Sha256);
impl Write for HashWriter{fn write(&mut self,bytes:&[u8])->io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->io::Result<()>{Ok(())}}
#[derive(Clone,PartialEq,Eq)]pub(super) struct Key{source:String,span:String,model:[u8;32],route:Option<String>}
struct Read{key:Key,attempt_memory:u64,extent:u64,completed:Instant,reading:Option<Value>}
#[derive(Default)]struct Cache{rows:VecDeque<Read>,bytes:u64}
static MEMO:OnceLock<Mutex<Cache>>=OnceLock::new();
fn memo()->&'static Mutex<Cache>{MEMO.get_or_init(||Mutex::new(Cache::default()))}
pub(super) fn key(text:&str,source:&str,model:&Value)->Option<Key>{key_with_route(text,source,model,None)}
pub(super) fn key_with_route(text:&str,source:&str,model:&Value,route:Option<&str>)->Option<Key>{let mut writer=HashWriter(Sha256::new());writer.write_all(env!("CONTROL_BUILD_INPUTS_SHA256").as_bytes()).ok()?;serde_json::to_writer(&mut writer,model).ok()?;Some(Key{source:source.into(),span:asterion_store::persistence::hash(text.as_bytes()),model:writer.0.finalize().into(),route:route.map(str::to_owned)})}
fn remove(m:&mut Cache,i:usize)->Option<Read>{let row=m.rows.remove(i)?;m.bytes=m.bytes.saturating_sub(row.extent);Some(row)}
fn expire(m:&mut Cache){let mut i=0;while i<m.rows.len(){if m.rows[i].completed.elapsed()>Duration::from_secs(600){remove(m,i);}else{i+=1;}}}
pub(super) fn revoke(removed:&BTreeSet<String>){if let Ok(mut m)=memo().lock(){let mut i=0;while i<m.rows.len(){if removed.contains(&m.rows[i].key.source){remove(&mut m,i);}else{i+=1;}}}}
pub(super) fn get(key:&Key,memory:u64)->Option<Option<Value>>{let mut m=memo().lock().ok()?;expire(&mut m);let i=m.rows.iter().position(|r|&r.key==key&&r.extent<=memory/8&&(r.reading.is_some()||r.attempt_memory>=memory))?;let mut r=remove(&mut m,i)?;let value=r.reading.clone();r.completed=Instant::now();m.bytes+=r.extent;m.rows.push_back(r);Some(value)}
pub(super) fn retain(key:Key,reading:&Option<Value>,memory:u64){let extent=reading.as_ref().and_then(|v|super::serialized_extent(v).ok()).unwrap_or(0).saturating_mul(4).saturating_add(1024+key.source.len()as u64);let allowance=memory/16;if extent>allowance{return;}if let Ok(mut m)=memo().lock(){expire(&mut m);if let Some(i)=m.rows.iter().position(|r|r.key==key){if m.rows[i].reading.is_some()&&reading.is_none()||m.rows[i].reading.is_none()&&reading.is_none()&&m.rows[i].attempt_memory>=memory{return;}remove(&mut m,i);}while m.bytes.saturating_add(extent)>allowance{if remove(&mut m,0).is_none(){return;}}m.bytes+=extent;m.rows.push_back(Read{key,attempt_memory:memory,extent,completed:Instant::now(),reading:reading.clone()});}}
