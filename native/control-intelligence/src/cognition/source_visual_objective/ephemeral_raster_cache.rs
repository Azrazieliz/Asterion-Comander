//! Transport reuse of one exact, owner-reviewed frozen screen source. The
//! original pixels are immutable authority, not a prior answer or inferred
//! scene. Exact pure source hierarchy computations may move between turns;
//! each new objective still runs the ordinary native perception path.
use super::{R,check};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::BTreeMap;
use std::sync::{Arc,Mutex,OnceLock,atomic::AtomicBool};
use std::time::Instant;

#[derive(Clone,PartialEq,Eq)]
struct Pin{source:String,raw:String,width:u64,height:u64}
impl Pin{
 fn receipt(&self)->Value{json!({"sourceId":self.source,"rgbSha256":self.raw,"width":self.width,"height":self.height,"ordinal":0,"presentationTimeUs":0})}
 fn from_reference(v:&Value)->R<Self>{
  let source=v["sourceId"].as_str().filter(|s|s.strip_prefix("reviewed-image:").is_some_and(pin)).ok_or("E_SCOPE: exact frozen raster source identity required")?;
  let raw=v["rgbSha256"].as_str().filter(|s|pin(s)).ok_or("E_SCOPE: exact frozen raster raw SHA")?;
  let width=v["width"].as_u64().filter(|w|(64..=2048).contains(w)).ok_or("E_SCOPE: original frozen width")?;
  let height=v["height"].as_u64().filter(|h|(64..=2048).contains(h)).ok_or("E_SCOPE: original frozen height")?;
  if v["ordinal"]!=0||v["presentationTimeUs"]!=0||v.as_object().is_none_or(|o|o.len()!=6){return Err("E_SCOPE: exact frozen raster clock required".into());}
  Ok(Self{source:source.into(),raw:raw.into(),width,height})
 }
}
fn pin(p:&str)->bool{p.len()==64&&p.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
type BoundaryCache=control_perception_core::original_scene_motion::SourceBoundaryCache;
struct Entry{identity:Pin,source:Arc<Value>,resident:u64,boundary:Option<BoundaryCache>,stored:Instant,generation:u64}
impl Entry{fn resident_total(&self)->u64{self.resident.saturating_add(self.boundary.as_ref().map_or(0,BoundaryCache::resident_bytes))}}
static CACHE:OnceLock<Mutex<BTreeMap<String,Entry>>>=OnceLock::new();
fn cache()->&'static Mutex<BTreeMap<String,Entry>>{CACHE.get_or_init(||Mutex::new(BTreeMap::new()))}
fn generation(scope:&str)->Option<u64>{super::super::workspace::source_packet_lease_generation(scope)}
fn current(scope:&str,g:u64,root:&str)->bool{super::super::workspace::source_packet_root_current(scope,g,root)}
pub(super) fn retire(scope:&str){if let Ok(mut c)=cache().lock(){c.remove(scope);}}
fn valid_scope(scope:&str)->bool{let Some(id)=scope.strip_prefix("elysium-screen:")else{return false;};id.len()==36&&id.bytes().enumerate().all(|(i,b)|if matches!(i,8|13|18|23){b==b'-'}else{b.is_ascii_hexdigit()})}
fn capacity(input:&Value)->u64{let memory=input["grant"]["memoryBytes"].as_u64().unwrap_or(0).min(1<<30);(memory/8).min(memory.saturating_sub(128<<20))}
fn validate_source(source:&Value,c:&AtomicBool)->R<(Pin,u64)>{
 let frames=source["frames"].as_array().filter(|f|f.len()==1).ok_or("E_SCOPE: one original frozen raster frame required")?;
 let frame=&frames[0];if source.as_object().is_none_or(|o|o.len()!=4)||frame.as_object().is_none_or(|o|o.len()!=4){return Err("E_SCOPE: frozen raster cache cannot retain another source type".into());}
 let identity=Pin::from_reference(&json!({"sourceId":source["sourceId"],"rgbSha256":frame["rgbSha256"],"width":source["width"],"height":source["height"],"ordinal":frame["ordinal"],"presentationTimeUs":frame["presentationTimeUs"]}))?;
 let samples=identity.width.checked_mul(identity.height).and_then(|v|v.checked_mul(3)).ok_or("E_RESOURCE: original frozen raster extent")?;
 let rgb=frame["rgb"].as_str().ok_or("E_TYPE: exact frozen RGB bytes required")?.as_bytes();
 if rgb.len()as u64!=samples.saturating_mul(2){return Err("E_INTEGRITY: exact frozen RGB extent changed".into());}
 // Validate both the raw byte hash and the shape-bound original reviewed
 // raster root with a small streaming buffer, never a speculative second
 // complete native RGB allocation.
 let mut raw=Sha256::new();let mut shaped=Sha256::new();shaped.update((identity.width as u32).to_be_bytes());shaped.update((identity.height as u32).to_be_bytes());
 let mut decoded=[0u8;4096];let nibble=|b:u8|match b{b'0'..=b'9'=>Some(b-b'0'),b'a'..=b'f'=>Some(b-b'a'+10),_=>None};
 for piece in rgb.chunks(decoded.len()*2){
  check(c)?;let count=piece.len()/2;for(i,pair)in piece.chunks_exact(2).enumerate(){decoded[i]=nibble(pair[0]).ok_or("E_INTEGRITY: frozen RGB hex")?<<4|nibble(pair[1]).ok_or("E_INTEGRITY: frozen RGB hex")?;}
  raw.update(&decoded[..count]);shaped.update(&decoded[..count]);
 }
 decoded.fill(0);
 let actual_raw=format!("{:x}",raw.finalize());let actual_shape=format!("{:x}",shaped.finalize());
 if actual_raw!=identity.raw||identity.source!=format!("reviewed-image:{actual_shape}"){return Err("E_INTEGRITY: original frozen raster source pin changed".into());}
 let resident=super::super::engineering::resident_bytes(source)?.saturating_mul(2);
 Ok((identity,resident))
}
pub(super) struct Selection{scope:String,identity:Pin,source:Option<Arc<Value>>,resident:u64,hit:bool,generation:u64}
impl Selection{
 pub(super) fn cached_source(&self)->Option<&Value>{self.source.as_deref()}
 /// Move one cache, rather than duplicate it. A concurrent request cannot
 /// borrow the same mutable cache; loss/revocation simply recomputes from
 /// original authorized pixels on the next admitted call.
 pub(super) fn take_boundary(&self)->Option<BoundaryCache>{
  if !self.hit||!current(&self.scope,self.generation,&self.identity.source){return None;}let mut entries=cache().lock().ok()?;let entry=entries.get_mut(&self.scope)?;
  if entry.generation!=self.generation||entry.identity!=self.identity||!self.source.as_ref().is_some_and(|s|Arc::ptr_eq(s,&entry.source)){return None;}entry.boundary.take()
 }
 pub(super) fn finish(self,input:&Value,source:&Value,mut boundary:BoundaryCache,c:&AtomicBool)->R<Value>{
  check(c)?;let extent=capacity(input);boundary.restrict_capacity(extent.saturating_sub(self.resident));let boundary_bytes=boundary.resident_bytes();let mut retained=if self.hit{cache().lock().ok().is_some_and(|c|c.get(&self.scope).is_some_and(|e|e.generation==self.generation&&e.identity==self.identity&&self.source.as_ref().is_some_and(|s|Arc::ptr_eq(s,&e.source))))}else{false};
  if self.hit&&retained&&current(&self.scope,self.generation,&self.identity.source){
   let mut entries=cache().lock().map_err(|_|"E_INTERNAL: original frozen hierarchy cache")?;
   if entries.get(&self.scope).is_some_and(|e|e.generation==self.generation&&e.identity==self.identity&&self.source.as_ref().is_some_and(|s|Arc::ptr_eq(s,&e.source))&&e.boundary.is_none()){
    while entries.values().fold(boundary_bytes,|total,e|total.saturating_add(e.resident_total()))>extent{
     let Some(key)=entries.iter().filter(|(k,_)|*k!=&self.scope).min_by_key(|(_,e)|e.stored).map(|(k,_)|k.clone())else{break;};entries.remove(&key);
    }
    if let Some(entry)=entries.get_mut(&self.scope){entry.boundary=Some(boundary);entry.stored=Instant::now();}
   }
  }else if !self.hit&&self.resident<=extent&&current(&self.scope,self.generation,&self.identity.source){
   // The input remains the exact original checked source. Keep a single
   // copy only inside the live host lease, and globally charge its actual
   // serialized/resident allocation with all other foreground raw caches.
   let original=Arc::new(source.clone());check(c)?;
   let mut cache=cache().lock().map_err(|_|"E_INTERNAL: original frozen raster transport cache")?;
   if current(&self.scope,self.generation,&self.identity.source){
    cache.remove(&self.scope);
    while cache.values().fold(self.resident.saturating_add(boundary_bytes),|total,e|total.saturating_add(e.resident_total()))>extent{
     let Some(key)=cache.iter().min_by_key(|(_,e)|e.stored).map(|(k,_)|k.clone())else{break;};cache.remove(&key);
    }
    cache.insert(self.scope.clone(),Entry{identity:self.identity.clone(),source:original,resident:self.resident,boundary:Some(boundary),stored:Instant::now(),generation:self.generation});retained=true;
   }
  }
  if !current(&self.scope,self.generation,&self.identity.source){if let Ok(mut c)=cache().lock(){if c.get(&self.scope).is_some_and(|e|e.generation==self.generation){c.remove(&self.scope);}}return Err("E_STALE: retired original frozen raster generation before delivery".into());}
  // Report only a still-resident exact current entry, not a local hierarchy
  // that another concurrent invocation superseded or retained separately.
  let actual=if retained{cache().lock().ok().and_then(|entries|entries.get(&self.scope).filter(|e|e.generation==self.generation&&e.identity==self.identity).map(|e|e.boundary.as_ref().map_or(0,BoundaryCache::resident_bytes)))}else{None};
  retained=actual.is_some();
  Ok(json!({"schema":"asterion.control.ephemeral-original-frozen-raster-transport/1","sourceVisualLease":self.scope,"actualSourcePacketGeneration":self.generation,"originalSourceReference":self.identity.receipt(),"actualOriginalRasterTransportReused":self.hit,"actualRetainedPureSourceHierarchyBytes":actual.unwrap_or(0),"actualPriorObjectiveAnswerRetained":false,"exactOriginalSourceRetainedInCurrentLease":retained,"newCaptureAuthorized":false,"newSourceOrExternalEffectAuthorized":false}))
 }
}
pub(super) fn select(input:&Value,c:&AtomicBool)->R<Option<Selection>>{
 let scope=input["sourceVisualLease"].as_str();let reference=input.get("sourceVisualReference");
 if scope.is_none()&&reference.is_none(){return Ok(None);}
 let scope=scope.filter(|s|valid_scope(s)).ok_or("E_SCOPE: current ephemeral frozen raster transport lease required")?;
 if let Some(reference)=reference{
  if input.get("source").is_some()||reference.get("rgb").is_some(){return Err("E_SCOPE: frozen raster reference cannot introduce a new source".into());}
  let requested=Pin::from_reference(reference)?;
  let gen=generation(scope).ok_or("E_SOURCE_CACHE_MISS: current frozen raster lease retired")?;
  let mut cache=cache().lock().map_err(|_|"E_INTERNAL: original frozen raster transport cache")?;
  if !current(scope,gen,&requested.source){return Err("E_SOURCE_CACHE_MISS: current frozen raster source retired".into());}
  let entry=cache.get_mut(scope).filter(|e|e.generation==gen).ok_or("E_SOURCE_CACHE_MISS: exact frozen raster cache evicted")?;
  if entry.identity!=requested{return Err("E_INTEGRITY: frozen raster cached original pin changed".into());}
  if entry.resident>capacity(input){cache.remove(scope);return Err("E_SOURCE_CACHE_MISS: original frozen raster no longer fits current grant".into());}
  entry.stored=Instant::now();let selected=Selection{scope:scope.into(),identity:requested,source:Some(entry.source.clone()),resident:entry.resident,hit:true,generation:gen};
  check(c)?;return Ok(Some(selected));
 }
 let source=input.get("source").ok_or("E_TYPE: exact original frozen source required")?;
 // Full original source remains directly usable when an optional cache
 // lease is unavailable. Nothing is retained without current authority.
 let Some(gen)=generation(scope)else{return Ok(None);};
 let (identity,resident)=validate_source(source,c)?;
 if !current(scope,gen,&identity.source){return Err("E_STALE: retired original frozen raster source generation".into());}
 if let Ok(cache)=cache().lock(){if cache.get(scope).is_some_and(|entry|entry.generation==gen&&entry.identity!=identity){return Err("E_INTEGRITY: immutable frozen raster differs within the same source lease".into());}}
 Ok(Some(Selection{scope:scope.into(),identity,source:None,resident,hit:false,generation:gen}))
}
