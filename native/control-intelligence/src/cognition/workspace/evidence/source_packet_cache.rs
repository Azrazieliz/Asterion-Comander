//! Optional same-process reuse of an already validated exact host source
//! packet. Each new interaction must independently present the SAME full
//! current authorized packet and unchanged model-source scope. This cache
//! grants no access to omitted sources, stores no durable state, and does
//! not bypass a new current owner authorization decision.
use super::{Source,OriginalVisualProofCache};
use serde_json::Value;
use sha2::{Digest,Sha256};
use std::collections::BTreeSet;
use std::io::{self,Write};
use std::sync::{Arc,Mutex,OnceLock};
use std::time::{Duration,Instant};
struct HashWriter{hash:Sha256,bytes:u64}
impl Write for HashWriter{
 fn write(&mut self,bytes:&[u8])->io::Result<usize>{self.hash.update(bytes);self.bytes=self.bytes.checked_add(bytes.len()as u64).ok_or_else(||io::Error::other("native source packet byte extent"))?;Ok(bytes.len())}
 fn flush(&mut self)->io::Result<()>{Ok(())}
}
pub(super) struct Identity{digest:[u8;32],resident:u64}
struct Entry{key:Identity,sources:Arc<Vec<Source>>,proofs:Arc<OriginalVisualProofCache>,stored:Instant}
static PACKET:OnceLock<Mutex<Option<Entry>>>=OnceLock::new();
fn cache()->&'static Mutex<Option<Entry>>{PACKET.get_or_init(||Mutex::new(None))}
pub(super) fn clear(){if let Ok(mut entry)=cache().lock(){*entry=None;}}
pub(super) fn revoke(removed:&BTreeSet<String>){if let Ok(mut cache)=cache().lock(){if cache.as_ref().is_some_and(|e|e.sources.iter().any(|source|removed.contains(&source.source_root)||source.grammar_sources.iter().any(|r|removed.contains(r)))){*cache=None;}}}
pub(super) fn identity(packet:&Value,model_roots:&BTreeSet<&str>,grant:u64,enabled:bool)->Option<Identity>{
 if !enabled{return None;}if packet.as_array().is_none_or(Vec::is_empty){clear();return None;}
 // Raw decoded JSON identity, not Unicode normalizing canonical identity:
 // exact source text bytes and original Fact/rule values must remain equal.
 let mut writer=HashWriter{hash:Sha256::new(),bytes:0};
 writer.write_all(b"control.native.explicit-current-source-packet/1\0").ok()?;
 writer.write_all(&(model_roots.len()as u64).to_le_bytes()).ok()?;
 for root in model_roots{writer.write_all(&(root.len()as u64).to_le_bytes()).ok()?;writer.write_all(root.as_bytes()).ok()?;}
 serde_json::to_writer(&mut writer,packet).ok()?;
 let resident=writer.bytes.saturating_mul(8);if resident>grant/4{clear();return None;}
 Some(Identity{digest:writer.hash.finalize().into(),resident})
}
pub(super) fn find(key:&Identity,current_utterance:&str,grant:u64)->Option<(Arc<Vec<Source>>,Arc<OriginalVisualProofCache>)>{
 let mut entry=cache().lock().ok()?;
 let valid=entry.as_ref().is_some_and(|e|e.stored.elapsed()<=Duration::from_secs(300)&&e.key.digest==key.digest&&e.key.resident<=grant/4&&e.sources.iter().all(|s|s.source_root!=current_utterance));
 if valid{entry.as_mut().map(|e|{e.stored=Instant::now();if !e.proofs.compatible_grant(grant){e.proofs=Arc::new(OriginalVisualProofCache::new(grant));}(Arc::clone(&e.sources),Arc::clone(&e.proofs))})}else{*entry=None;None}
}
pub(super) fn retain(key:Identity,sources:&Arc<Vec<Source>>,proofs:&Arc<OriginalVisualProofCache>){if let Ok(mut entry)=cache().lock(){*entry=Some(Entry{key,sources:Arc::clone(sources),proofs:Arc::clone(proofs),stored:Instant::now()});}}
