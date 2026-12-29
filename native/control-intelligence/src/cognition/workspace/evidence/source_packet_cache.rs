//! Reuse of exact host-reviewed original source allocations, not answers.
//! A new turn still presents every currently authorized source in full.
//! A changed original packet, model root scope, source correction, or
//! removal must never acquire facts from an earlier authorization.
use super::{Source,OriginalVisualProofCache};
use serde_json::Value;
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};
use std::io::{self,Write};
use std::sync::{Arc,Mutex,OnceLock,atomic::{AtomicBool,Ordering}};
use std::time::{Duration,Instant};
type Sources=Arc<Vec<Arc<Source>>>;
struct HashWriter{hash:Sha256,bytes:u64}
impl Write for HashWriter{
 fn write(&mut self,bytes:&[u8])->io::Result<usize>{self.hash.update(bytes);self.bytes=self.bytes.checked_add(bytes.len()as u64).ok_or_else(||io::Error::other("native source packet byte extent"))?;Ok(bytes.len())}
 fn flush(&mut self)->io::Result<()>{Ok(())}
}
#[derive(Clone)]
struct SourcePin{digest:[u8;32],resident:u64}
pub(super) struct Identity{digest:[u8;32],model:[u8;32],resident:u64,items:Vec<SourcePin>,permit:Option<Arc<AtomicBool>>}
struct Entry{key:Identity,sources:Sources,proofs:Arc<OriginalVisualProofCache>,stored:Instant}
struct LeaseEntry{digest:[u8;32],model:[u8;32],resident:u64,items:Vec<(SourcePin,usize,Arc<Source>)>,packet:Option<Sources>,proofs:Arc<OriginalVisualProofCache>,stored:Instant}
struct ActiveLease{permit:Arc<AtomicBool>,generation:u64,revoked:BTreeSet<String>,revoked_bytes:u64}
#[derive(Default)]struct Cache{generic:Option<Entry>,leases:BTreeMap<String,LeaseEntry>,active:BTreeMap<String,ActiveLease>}
static PACKET:OnceLock<Mutex<Cache>>=OnceLock::new();
fn cache()->&'static Mutex<Cache>{PACKET.get_or_init(||Mutex::new(Cache::default()))}
pub(super) fn valid_scope(scope:&str)->bool{
 let Some(id)=scope.strip_prefix("elysium-screen:")else{return false;};
 id.len()==36&&id.bytes().enumerate().all(|(i,b)|if matches!(i,8|13|18|23){b==b'-'}else{b.is_ascii_hexdigit()})
}
pub(super) fn clear(){if let Ok(mut entry)=cache().lock(){entry.generic=None;}}
pub(super) fn open_scope(scope:&str)->bool{
 if !valid_scope(scope){return false;}let Ok(mut cache)=cache().lock()else{return false;};
 if cache.active.contains_key(scope){return false;}
 cache.active.insert(scope.into(),ActiveLease{permit:Arc::new(AtomicBool::new(false)),generation:1,revoked:BTreeSet::new(),revoked_bytes:0});true
}
pub(super) fn scope_generation(scope:&str)->Option<u64>{let c=cache().lock().ok()?;let a=c.active.get(scope)?;(!a.permit.load(Ordering::Acquire)).then_some(a.generation)}
pub(super) fn scope_current(scope:&str)->bool{scope_generation(scope).is_some()}
pub(super) fn generation_current(scope:&str,generation:u64)->bool{scope_generation(scope)==Some(generation)}
pub(super) fn revoked_roots(scope:&str)->BTreeSet<String>{cache().lock().ok().and_then(|c|c.active.get(scope).map(|a|a.revoked.clone())).unwrap_or_default()}
pub(super) fn source_allowed(scope:&str,generation:u64,root:&str)->bool{cache().lock().ok().is_some_and(|c|c.active.get(scope).is_some_and(|a|a.generation==generation&&!a.permit.load(Ordering::Acquire)&&!a.revoked.contains(root)))}
/// Revoke original source identities without retiring the foreground
/// conversation. Every pre-retraction packet permit is fenced; unaffected
/// immutable source allocations and sparse proof indexes can be remapped
/// for the next exact packet, not carried as previously acquired authority.
pub(super) fn retire_roots(scope:&str,expected:u64,removed:&BTreeSet<String>)->Option<u64>{
 if removed.is_empty()||removed.iter().any(|r|!r.starts_with("reviewed-")||r.len()>1024||r.chars().any(char::is_control)){return None;}
 let mut cache=cache().lock().ok()?;let generation={
  let a=cache.active.get_mut(scope)?;if a.generation!=expected||a.permit.load(Ordering::Acquire){return None;}
  let extra=removed.difference(&a.revoked).map(|r|r.len()as u64+64).sum::<u64>();if extra==0{return Some(a.generation);}
  // Tombstones cannot be forgotten while this lease is still alive. On
  // actual bounded memory exhaustion, the host safely retires the whole
  // lease rather than reopening an old removed observation.
  if a.revoked_bytes.saturating_add(extra)>1<<20{return None;}
  let next=a.generation.checked_add(1)?;a.permit.store(true,Ordering::Release);a.permit=Arc::new(AtomicBool::new(false));a.generation=next;a.revoked_bytes+=extra;a.revoked.extend(removed.iter().cloned());next
 };
 let mut empty=false;if let Some(e)=cache.leases.get_mut(scope){e.items.retain(|(_,_,s)|!removed.contains(&s.source_root)&&!s.grammar_sources.iter().any(|r|removed.contains(r)));e.resident=e.items.iter().map(|(p,_,_)|p.resident).fold(0,u64::saturating_add);e.packet=None;let surviving=e.items.iter().map(|(_,i,_)|(*i,*i)).collect::<BTreeMap<_,_>>();e.proofs=Arc::new(e.proofs.remapped(&surviving,e.proofs.budget.saturating_mul(32)));empty=e.items.is_empty();}if empty{cache.leases.remove(scope);}Some(generation)
}
pub(super) fn retire_scope(scope:&str)->bool{
 let retired={let Ok(mut entry)=cache().lock()else{return false;};let permit=entry.active.remove(scope);if let Some(token)=&permit{token.permit.store(true,Ordering::Release);}entry.leases.remove(scope);permit.is_some()};
 // Release the packet lock before retiring the exact structural source
 // cache: its insertion/reuse checks this same foreground lease permit.
 crate::cognition::source_live_observation_demand::retire_contract(scope);retired
}
pub(super) fn revoke(removed:&BTreeSet<String>){if let Ok(mut cache)=cache().lock(){
 let affected=|source:&Source|removed.contains(&source.source_root)||source.grammar_sources.iter().any(|r|removed.contains(r));
 if cache.generic.as_ref().is_some_and(|e|e.sources.iter().any(|source|affected(source))){cache.generic=None;}
 cache.leases.retain(|_,entry|!entry.items.iter().any(|(_,_,source)|affected(source)));
 }crate::cognition::source_live_observation_demand::revoke_contract_sources(removed);
}
pub(super) fn identity(packet:&Value,model_roots:&BTreeSet<&str>,grant:u64,enabled:bool,scope:Option<&str>)->Option<Identity>{
 if !enabled{return None;}let permit=if let Some(scope)=scope{let token=cache().lock().ok()?.active.get(scope)?.permit.clone();if token.load(Ordering::Acquire){return None;}Some(token)}else{None};let rows=packet.as_array()?;if rows.is_empty(){if let Some(scope)=scope{if let Ok(mut c)=cache().lock(){c.leases.remove(scope);}}else{clear();}return None;}
 // Preserve exact raw source bytes/facts and full ordered source list. Each
 // immutable item is hashed once, not the entire packet plus every source.
 let mut scope_hash=Sha256::new();scope_hash.update(b"control.native.source-packet-model-scope/2\0");
 for root in model_roots{scope_hash.update((root.len()as u64).to_le_bytes());scope_hash.update(root.as_bytes());}
 let model:[u8;32]=scope_hash.finalize().into();
 let mut packet_hash=Sha256::new();packet_hash.update(b"control.native.current-original-source-packet/2\0");packet_hash.update(model);packet_hash.update((rows.len()as u64).to_le_bytes());
 let mut items=Vec::with_capacity(rows.len());let mut resident=0u64;
 for source in rows{
  let mut writer=HashWriter{hash:Sha256::new(),bytes:0};writer.write_all(b"control.native.exact-current-reviewed-source/2\0").ok()?;serde_json::to_writer(&mut writer,source).ok()?;
  let digest:[u8;32]=writer.hash.finalize().into();
  // Materialization is shared through Arc with the active native turn.
  // Reserve actual per-source tree capacity; no cache entry is necessary
  // for computation if the usable memory is insufficient.
  let size=crate::cognition::engineering::resident_bytes(source).ok()?.saturating_add(writer.bytes.saturating_mul(2)).max(1);
  resident=resident.saturating_add(size);packet_hash.update(digest);items.push(SourcePin{digest,resident:size});
 }
 if scope.is_none()&&resident>grant/4{clear();return None;}
 Some(Identity{digest:packet_hash.finalize().into(),model,resident,items,permit})
}
fn live_permit(c:&Cache,key:&Identity,scope:&str)->bool{
 key.permit.as_ref().zip(c.active.get(scope)).is_some_and(|(a,b)|Arc::ptr_eq(a,&b.permit)&&!a.load(Ordering::Acquire))
}
pub(super) fn find(key:&Identity,current_utterance:&str,grant:u64,scope:Option<&str>)->Option<(Sources,Arc<OriginalVisualProofCache>)>{
 let mut cache=cache().lock().ok()?;
 if let Some(scope)=scope{
  if !live_permit(&cache,key,scope){return None;}
  let entry=cache.leases.get_mut(scope)?;
  let packet=entry.packet.as_ref()?;
  if entry.digest!=key.digest||entry.model!=key.model||entry.resident>grant/2||packet.iter().any(|s|s.source_root==current_utterance){return None;}
  entry.stored=Instant::now();if !entry.proofs.compatible_grant(grant){entry.proofs=Arc::new(OriginalVisualProofCache::new(grant));}
  return Some((packet.clone(),entry.proofs.clone()));
 }
 let valid=cache.generic.as_ref().is_some_and(|e|e.stored.elapsed()<=Duration::from_secs(300)&&e.key.digest==key.digest&&e.key.resident<=grant/4&&e.sources.iter().all(|s|s.source_root!=current_utterance));
 if valid{cache.generic.as_mut().map(|e|{e.stored=Instant::now();if !e.proofs.compatible_grant(grant){e.proofs=Arc::new(OriginalVisualProofCache::new(grant));}(e.sources.clone(),e.proofs.clone())})}else{cache.generic=None;None}
}
pub(super) struct Reuse{items:BTreeMap<[u8;32],(usize,Arc<Source>)>,proofs:Arc<OriginalVisualProofCache>}
impl Reuse{
 pub(super) fn source(&self,key:&Identity,index:usize)->Option<(usize,Arc<Source>)>{let digest=key.items.get(index)?.digest;self.items.get(&digest).map(|(i,s)|(*i,s.clone()))}
 pub(super) fn proofs(&self,old_to_new:&BTreeMap<usize,usize>,grant:u64)->Arc<OriginalVisualProofCache>{Arc::new(self.proofs.remapped(old_to_new,grant))}
}
pub(super) fn reuse(key:&Identity,scope:Option<&str>,grant:u64)->Option<Reuse>{
 let scope=scope?;let mut cache=cache().lock().ok()?;if !live_permit(&cache,key,scope){return None;}let entry=cache.leases.get_mut(scope)?;
 if entry.model!=key.model||entry.resident>grant/2{return None;}
 let wanted=key.items.iter().map(|p|p.digest).collect::<BTreeSet<_>>();
 let items=entry.items.iter().filter(|(p,_,_)|wanted.contains(&p.digest)).map(|(p,i,s)|(p.digest,(*i,s.clone()))).collect();entry.stored=Instant::now();
 Some(Reuse{items,proofs:entry.proofs.clone()})
}
pub(super) fn retain(key:Identity,sources:&Sources,proofs:&Arc<OriginalVisualProofCache>,scope:Option<&str>,grant:u64){
 let Ok(mut cache)=cache().lock()else{return;};
 if let Some(scope)=scope{
  if !valid_scope(scope)||!live_permit(&cache,&key,scope){return;}cache.leases.remove(scope);
  // One bounded physical cache across current foreground leases. Retaining
  // a reachable subset accelerates an oversized packet without losing any
  // currently selected source from the actual interaction.
  let capacity=grant/2;let mut resident=0u64;let mut items=vec![];
  for(index,(pin,source))in key.items.iter().zip(sources.iter()).enumerate(){if resident.saturating_add(pin.resident)>capacity{continue;}resident=resident.saturating_add(pin.resident);items.push((pin.clone(),index,source.clone()));}
  if items.is_empty(){return;}
  while cache.leases.values().map(|e|e.resident).fold(resident,u64::saturating_add)>capacity{
   let Some(old)=cache.leases.iter().min_by_key(|(_,e)|e.stored).map(|(k,_)|k.clone())else{break;};cache.leases.remove(&old);
  }
  let packet=(items.len()==sources.len()).then(||sources.clone());
  cache.leases.insert(scope.into(),LeaseEntry{digest:key.digest,model:key.model,resident,items,packet,proofs:proofs.clone(),stored:Instant::now()});
 }else{cache.generic=Some(Entry{key,sources:sources.clone(),proofs:proofs.clone(),stored:Instant::now()});}
}
