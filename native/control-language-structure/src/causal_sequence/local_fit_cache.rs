//! Avoid re-parsing the same original corpus and re-materializing every
//! parameter between renewable mobile Work quanta. The durable packed prior
//! remains authoritative: reuse requires exact original source bytes, exact
//! configuration, request identity, previous binary fingerprint AND previous
//! packed transport fingerprint. The cache conveys no retention authority.
use super::*;
use std::sync::{Mutex,OnceLock};
use std::time::{Duration,Instant};
use sha2::{Digest,Sha256};
struct Retained{request:String,source:String,config:String,checkpoint:String,packed_text:String,session:LocalFitSession,memory:u64,updated:Instant}
fn registry()->&'static Mutex<Option<Retained>>{static CACHE:OnceLock<Mutex<Option<Retained>>>=OnceLock::new();CACHE.get_or_init(||Mutex::new(None))}
fn json_pin(v:&Value)->Result<String>{struct Sink(Sha256);impl std::io::Write for Sink{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}let mut sink=Sink(Sha256::new());serde_json::to_writer(&mut sink,v).map_err(|e|e.to_string())?;Ok(format!("{:x}",sink.0.finalize()))}
pub(super) fn release()->Result<()> {registry().lock().map_err(|_|"E_INTERNAL: native fit cache lock")?.take();Ok(())}
pub(super) fn retire_request(request:&str){if let Ok(mut cache)=registry().lock(){let id=hash(request.as_bytes());if cache.as_ref().is_some_and(|r|r.request==id){*cache=None;}}}
pub(super) fn retire_idle(){if let Ok(mut cache)=registry().lock(){if cache.as_ref().is_some_and(|r|r.updated.elapsed()>Duration::from_secs(120)){*cache=None;}}}
pub(super) fn run(q:&Value,mut work:u64,memory:u64,c:&AtomicBool)->Result<Value>{
 let request=q["requestId"].as_str().filter(|v|!v.is_empty()).ok_or("E_SCOPE: original renewable native fitting request identity")?;let request=hash(request.as_bytes());let supplied_source=if q["rows"].is_array(){Some(json_pin(&q["rows"])?)}else{None};let reference_source=q["nativeFitSourceRowsPin"].as_str();if supplied_source.as_deref().zip(reference_source).is_some_and(|(a,b)|a!=b){return Err("E_INTEGRITY: exact native source fit reference differs from original supplied corpus".into());}let source=supplied_source.clone().or_else(||reference_source.map(str::to_owned)).ok_or("E_INPUT: original source fitting corpus or exact host cache reference")?;let configuration=json!({"config":q["config"],"epochs":q["epochs"],"learningRate":q["learningRate"],"seed":q["seed"],"selectiveTargetProbability":q["selectiveTargetProbability"],"balanceOriginalLanguageContribution":q["balanceOriginalLanguageContribution"]});let config=json_pin(&configuration)?;let previous=q["checkpointSha256"].as_str();let previous_transport=q["checkpointPacked"].as_str();let supplied_packed_pin=previous_transport.map(|v|hash(v.as_bytes()));let reference_packed_pin=q["nativeFitTransportCachePin"].as_str();if supplied_packed_pin.as_deref().zip(reference_packed_pin).is_some_and(|(a,b)|a!=b){return Err("E_INTEGRITY: exact native packed fit reference differs from durable transport".into());}let packed_pin=supplied_packed_pin.or_else(||reference_packed_pin.map(str::to_owned));let charge=previous_transport.map_or(0,|v|v.len()as u64).saturating_add(q["rows"].as_array().map_or(0,|a|a.len()as u64*64));take_work(&mut work,charge)?;cancelled(c)?;
 // Only one resident optimization is retained across quanta. Other local
 // fits still execute from their own durable checkpoints; this is not a
 // capability restriction or a global source inventory.
 let cached=registry().lock().map_err(|_|"E_INTERNAL: native fit cache lock")?.take();let cached=cached.filter(|r|r.request==request&&r.source==source&&r.config==config&&previous==Some(r.checkpoint.as_str())&&packed_pin.as_deref()==Some(r.packed_text.as_str())&&r.memory==memory&&r.updated.elapsed()<=Duration::from_secs(120));let reused=cached.is_some();
 let mut session=if let Some(row)=cached{row.session}else{
  if supplied_source.is_none()||previous.is_some()&&previous_transport.is_none(){return Err("E_CURSOR_CACHE_MISS: exact native fitting state not resident; resume from authenticated durable source corpus and checkpoint".into());}
  let prior=if let Some(encoded)=previous_transport{let transport=encoded.len()as u64;if transport>memory/2{return Err("E_RESOURCE: native fit checkpoint transport exceeds current memory grant".into());}let(m,sha)=packed::read_checkpoint(packed::Decoder::new(encoded),memory.saturating_sub(transport),work,true,c)?;if previous!=Some(sha.as_str()){return Err("E_INTEGRITY: original renewable native packed checkpoint changed".into());}Some(m)}else{if previous.is_some(){return Err("E_INTEGRITY: native fitting predecessor requires exact durable packed bytes".into());}None};
  let rows=Vec::<Example>::deserialize(&q["rows"]).map_err(|_|"E_INPUT: original native source fitting rows")?;LocalFitSession::new(rows,configuration.clone(),prior,memory,work,c)?
 };
 let mut result=session.advance(work,c)?;let model=session.checkpoint()?;let (packed,sha)=pack_response(model,false,memory.saturating_sub(session.source_resident_bytes()),c)?;let packed_text=hash(packed.as_bytes());let complete=session.complete();
 result["checkpointPacked"]=Value::String(packed);result["checkpointSha256"]=json!(sha);result["nativeFitSourceRowsPin"]=json!(source);result["nativeFitTransportCachePin"]=json!(packed_text);result["checkpointFormat"]=json!("ASTSEQ01-f32");result["actualExactNativeFitStateReusedWithoutCheckpointDecodeOrSourceReparse"]=json!(reused);result["actualNativeFitStateCacheRetained"]=json!(!complete);result["actualDurableCheckpointRemainsAuthoritative"]=json!(true);
 if !complete{*registry().lock().map_err(|_|"E_INTERNAL: native fit cache lock")?=Some(Retained{request,source,config,checkpoint:sha,packed_text,session,memory,updated:Instant::now()});}Ok(result)
}
