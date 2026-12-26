//! Optional host-local continuation acceleration. Durable sealed state remains
//! authoritative and is always returned; a cache miss runs no computation
//! and the authenticated host can supply that exact checkpoint instead.
use super::{Interaction,digest,serialized_extent};
use serde_json::{json,Value};
use std::collections::VecDeque;
use std::sync::{Mutex,OnceLock,atomic::{AtomicU64,Ordering}};
use std::time::{Duration,Instant};
const MAX_TOTAL:u64=64<<20;
const MAX_ENTRIES:usize=4;
const TTL:Duration=Duration::from_secs(60);
struct Entry{token:String,checkpoint_digest:String,request:String,source:String,objective:String,stored:Instant,bytes:u64,state:Interaction}
#[derive(Default)]struct Cache{entries:VecDeque<Entry>,bytes:u64}
static CACHE:OnceLock<Mutex<Cache>>=OnceLock::new();
static NONCE:AtomicU64=AtomicU64::new(1);
fn cache()->&'static Mutex<Cache>{CACHE.get_or_init(||Mutex::new(Cache::default()))}
fn prune(c:&mut Cache){
 let now=Instant::now();
 while c.entries.front().is_some_and(|x|now.saturating_duration_since(x.stored)>TTL){
  if let Some(e)=c.entries.pop_front(){c.bytes=c.bytes.saturating_sub(e.bytes);}
 }
}
fn remove_at(c:&mut Cache,i:usize)->Option<Entry>{
 let e=c.entries.remove(i)?;c.bytes=c.bytes.saturating_sub(e.bytes);Some(e)
}
pub(super) fn retire(request:&str){
 if let Ok(mut c)=cache().lock(){prune(&mut c);let mut i=0;
  while i<c.entries.len(){if c.entries[i].request==request{remove_at(&mut c,i);}else{i+=1;}}
 }
}
pub(super) fn retain(state:Interaction,q:&Value,checkpoint:&Value,grant:u64)->Option<Value>{
 if q["cacheContinuation"]!=true{return None;}
 let request=q["requestId"].as_str().filter(|x|!x.is_empty())?.to_owned();
 let source=state.source.clone();let objective=state.id.clone();
 if q["objectiveId"].as_str()!=Some(objective.as_str())||q["sourceId"].as_str()!=Some(source.as_str()){return None;}
 let checkpoint_digest=checkpoint["digest"].as_str()?.to_owned();
 let bytes=serialized_extent(&state).ok()?.saturating_mul(8);
 if bytes==0||bytes>MAX_TOTAL/2||bytes>grant/3{return None;}
 let nonce=NONCE.fetch_add(1,Ordering::Relaxed);
 let token=digest("control.interaction.local-cursor",&json!({"nativeCheckpointDigest":checkpoint_digest,"requestId":request,"sourceId":source,"objectiveId":objective,"nonce":nonce})).ok()?;
 let reference=json!({"schema":"asterion.control.host-local-interaction-reference/1","token":token,"checkpointDigest":checkpoint_digest,"requestId":request,"sourceId":source,"objectiveId":objective,"estimatedResidentBytes":bytes,"durableCheckpointRemainsAuthoritative":true});
 if let Ok(mut c)=cache().lock(){
  prune(&mut c);
  // Only the most recent checkpoint per exact host request stays resident.
  let mut i=0;while i<c.entries.len(){if c.entries[i].request==request{remove_at(&mut c,i);}else{i+=1;}}
  while c.entries.len()>=MAX_ENTRIES||c.bytes.saturating_add(bytes)>MAX_TOTAL{remove_at(&mut c,0)?;}
  c.bytes=c.bytes.saturating_add(bytes);c.entries.push_back(Entry{token,checkpoint_digest,request,source,objective,stored:Instant::now(),bytes,state});Some(reference)
 }else{None}
}
pub(super) fn take(q:&Value)->Result<Interaction,String>{
 let r=&q["checkpointReference"];
 if r["schema"]!="asterion.control.host-local-interaction-reference/1"||q["cacheContinuation"]!=true||q.get("checkpoint").is_some()||
  q.get("rebaseContext").is_some()||q.get("removeSources").is_some()||q.get("removeRules").is_some()||q.get("appendReviewedObservation").is_some(){return Err("E_REVISION: cached interaction scope requires exact unchanged host continuation".into());}
 let token=r["token"].as_str().ok_or("E_REVISION: missing exact native continuation token")?;
 let mut c=cache().lock().map_err(|_|"E_CURSOR_CACHE_MISS: host-local cursor cache unavailable")?;prune(&mut c);
 let i=c.entries.iter().position(|v|v.token==token).ok_or("E_CURSOR_CACHE_MISS: host-local cursor retired; use durable checkpoint")?;
 let entry=&c.entries[i];
 if r["checkpointDigest"].as_str()!=Some(entry.checkpoint_digest.as_str())||r["requestId"].as_str()!=Some(entry.request.as_str())||q["requestId"].as_str()!=Some(entry.request.as_str())||
  r["sourceId"].as_str()!=Some(entry.source.as_str())||q["sourceId"].as_str()!=Some(entry.source.as_str())||
  r["objectiveId"].as_str()!=Some(entry.objective.as_str())||q["objectiveId"].as_str()!=Some(entry.objective.as_str()){
   return Err("E_REVISION: host-local cursor original source or objective changed".into());
 }
 Ok(remove_at(&mut c,i).ok_or("E_CURSOR_CACHE_MISS: native cursor retired")?.state)
}
