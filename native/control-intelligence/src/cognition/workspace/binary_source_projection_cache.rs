//! Exact in-process memo of verified immutable static source projections.
//! Re-admission and scope revocation remain in the canonical Evidence path;
//! a cached projection is not a world fact, new permission or durable memory.
use super::{BTreeSet,Projection};
use serde_json::Value;
use sha2::{Digest,Sha256};
use std::{collections::VecDeque,io::{self,Write},sync::{Mutex,OnceLock},time::{Duration,Instant}};
struct HashWriter(Sha256);
impl Write for HashWriter{fn write(&mut self,bytes:&[u8])->io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->io::Result<()>{Ok(())}}
pub(super) fn digest(v:&Value)->Result<String,String>{let mut writer=HashWriter(Sha256::new());serde_json::to_writer(&mut writer,v).map_err(|e|e.to_string())?;Ok(format!("{:x}",writer.0.finalize()))}
#[derive(Clone,PartialEq,Eq)]pub(super) struct Key{pub root:String,pub source:String,pub objective:String,pub retrieval:String,pub language:String,pub memory:u64,pub work:u64,pub build:&'static str}
struct Entry{key:Key,projection:Projection,extent:u64,seen:Instant}
struct Verified{root:String,revision:String,body:String,seen:Instant}
#[derive(Default)]struct Cache{entries:VecDeque<Entry>,verified:VecDeque<Verified>,bytes:u64}
static MEMO:OnceLock<Mutex<Cache>>=OnceLock::new();
fn memo()->&'static Mutex<Cache>{MEMO.get_or_init(||Mutex::new(Cache::default()))}
fn expire(m:&mut Cache){let mut i=0;while i<m.entries.len(){if m.entries[i].seen.elapsed()>Duration::from_secs(600){let x=m.entries.remove(i).unwrap();m.bytes=m.bytes.saturating_sub(x.extent);}else{i+=1;}}m.verified.retain(|v|v.seen.elapsed()<=Duration::from_secs(600));}
pub(super) fn revoke(removed:&BTreeSet<String>){if let Ok(mut m)=memo().lock(){let mut i=0;while i<m.entries.len(){if removed.contains(&m.entries[i].key.root){let x=m.entries.remove(i).unwrap();m.bytes=m.bytes.saturating_sub(x.extent);}else{i+=1;}}m.verified.retain(|v|!removed.contains(&v.root));}}
pub(super) fn verified(root:&str,revision:&str,body:&str)->bool{let Ok(mut m)=memo().lock()else{return false;};expire(&mut m);let Some(i)=m.verified.iter().position(|v|v.root==root&&v.revision==revision&&v.body==body)else{return false;};let Some(mut row)=m.verified.remove(i)else{return false;};row.seen=Instant::now();m.verified.push_back(row);true}
pub(super) fn remember_verified(root:&str,revision:&str,body:&str){if let Ok(mut m)=memo().lock(){expire(&mut m);m.verified.retain(|r|r.root!=root||r.revision!=revision||r.body!=body);while m.verified.iter().map(|r|r.root.len()+r.revision.len()+r.body.len()+80).sum::<usize>()>1<<20{m.verified.pop_front();}m.verified.push_back(Verified{root:root.into(),revision:revision.into(),body:body.into(),seen:Instant::now()});}}
pub(super) fn get(key:&Key)->Option<Projection>{let mut m=memo().lock().ok()?;expire(&mut m);let i=m.entries.iter().position(|x|&x.key==key&&x.extent<=key.memory/8)?;let mut row=m.entries.remove(i)?;let result=row.projection.clone();row.seen=Instant::now();m.entries.push_back(row);Some(result)}
pub(super) fn remember(key:Key,value:&Projection){let extent=super::super::super::engineering::resident_bytes(&value.original_goal).unwrap_or(u64::MAX).saturating_mul(4).saturating_add(1024);let allowance=key.memory/16;if extent>allowance{return;}if let Ok(mut m)=memo().lock(){expire(&mut m);if let Some(i)=m.entries.iter().position(|x|x.key==key){let x=m.entries.remove(i).unwrap();m.bytes=m.bytes.saturating_sub(x.extent);}while m.bytes.saturating_add(extent)>allowance{if let Some(x)=m.entries.pop_front(){m.bytes=m.bytes.saturating_sub(x.extent);}else{return;}}m.bytes+=extent;m.entries.push_back(Entry{key,projection:value.clone(),extent,seen:Instant::now()});}}
