//! Shared immutable *reference asset* cache only. Entries contain complete
//! verified original bundled lexical shards, never user requests, learned
//! facts, inferred answers, or conversation-specific data. Local consumers
//! still admit the full conservative shard cost under their own grant.
use crate::{Result,cancelled};
use serde_json::Value;
use std::{cell::Cell,collections::{BTreeMap,BTreeSet,VecDeque},sync::{Arc,Mutex,OnceLock,atomic::AtomicBool}};
thread_local!{static METRICS:Cell<[u64;7]>=const{Cell::new([0;7])};}
fn bump(index:usize,amount:u64){METRICS.with(|m|{let mut rows=m.get();rows[index]=rows[index].saturating_add(amount);m.set(rows);});}
pub(crate) fn metrics()->[u64;7]{METRICS.with(Cell::get)}
// A root cognitive request can reserve an actual physical working set once.
// A nested lexical primitive's smaller local grant no longer evicts immutable
// indexes needed by sibling mechanisms. Its own exact decode and record
// admission remain unchanged; the root grant accounts for this reservation.
thread_local!{static ROOT_RAW_RESERVATION:Cell<Option<u64>>=const{Cell::new(None)};}
pub struct OriginalReferenceCacheScope{previous:Option<u64>,active:bool}
pub(crate) fn working_set_scope(reserved:u64)->OriginalReferenceCacheScope{
 let previous=ROOT_RAW_RESERVATION.with(|slot|slot.replace((reserved>0).then_some(reserved)));
 if reserved>0{if let Some(lock)=RAW_CACHE.get(){if let Ok(mut state)=lock.lock(){trim_raw(&mut state,reserved);}}}
 OriginalReferenceCacheScope{previous,active:reserved>0}
}
impl OriginalReferenceCacheScope{
 pub fn release(&mut self){if self.active{ROOT_RAW_RESERVATION.with(|slot|slot.set(Some(0)));if let Some(lock)=RAW_CACHE.get(){if let Ok(mut state)=lock.lock(){trim_raw(&mut state,0);}}self.active=false;}}
}
impl Drop for OriginalReferenceCacheScope{fn drop(&mut self){ROOT_RAW_RESERVATION.with(|slot|slot.set(self.previous));}}
fn raw_working_set_limit(local:u64)->u64{ROOT_RAW_RESERVATION.with(|slot|slot.get().unwrap_or(local/4))}

struct Entry{digest:String,decoded_bytes:usize,estimate:u64,value:Arc<Value>}
#[derive(Default)]struct State{rows:VecDeque<Entry>,resident:u64}
static CACHE:OnceLock<Mutex<State>>=OnceLock::new();
fn trim(state:&mut State,limit:u64){while state.resident>limit{if let Some(row)=state.rows.pop_front(){state.resident=state.resident.saturating_sub(row.estimate);}else{break;}}}
pub(crate) fn original_asset<F>(digest:&str,decoded_bytes:usize,estimate:u64,memory:u64,cancel:&AtomicBool,decode:F)->Result<Arc<Value>>
where F:FnOnce()->Result<Value>{
    cancelled(cancel)?;
    trim_all(memory);let limit=memory/8;
    let lock=CACHE.get_or_init(||Mutex::new(State::default()));
    if let Ok(mut state)=lock.lock(){
        trim(&mut state,limit);
        if estimate<=limit {
            if let Some(i)=state.rows.iter().position(|row|row.digest==digest&&row.decoded_bytes==decoded_bytes&&row.estimate==estimate){
                let row=state.rows.remove(i).unwrap();let value=row.value.clone();state.rows.push_back(row);bump(0,1);cancelled(cancel)?;return Ok(value);
            }
        }
    }
    bump(1,1);let decoded=Arc::new(decode()?);cancelled(cancel)?;
    if estimate<=limit{
        if let Ok(mut state)=lock.lock(){
            trim(&mut state,limit);
            if let Some(i)=state.rows.iter().position(|row|row.digest==digest&&row.decoded_bytes==decoded_bytes&&row.estimate==estimate){
                let row=state.rows.remove(i).unwrap();let value=row.value.clone();state.rows.push_back(row);return Ok(value);
            }
            trim(&mut state,limit.saturating_sub(estimate));
            state.resident+=estimate;state.rows.push_back(Entry{digest:digest.to_owned(),decoded_bytes,estimate,value:decoded.clone()});
            trim(&mut state,limit);
        }
    }
    Ok(decoded)
}

#[derive(Clone,PartialEq,Eq,PartialOrd,Ord)]struct RecordKey{digest:String,key:String,source_decoded_bytes:usize}
struct RecordEntry{estimate:u64,age:u64,value:Arc<Value>}
#[derive(Default)]struct RecordState{rows:BTreeMap<RecordKey,RecordEntry>,lru:BTreeSet<(u64,RecordKey)>,resident:u64,age:u64}
static RECORD_CACHE:OnceLock<Mutex<RecordState>>=OnceLock::new();
fn trim_records(state:&mut RecordState,limit:u64){while state.resident>limit{let Some((age,key))=state.lru.pop_first()else{break;};if let Some(row)=state.rows.remove(&key){debug_assert_eq!(row.age,age);state.resident=state.resident.saturating_sub(row.estimate);}}}
/// Memoize exact individual *bundled immutable reference records* after the
/// complete source shard has been authenticated once. No user text, context
/// ranking, structure interpretation or generated answer enters this cache.
/// Local memory admission still enforces the original shard requirement.
pub(crate) fn original_record<F>(digest:&str,key:&str,decoded_bytes:usize,shard_estimate:u64,memory:u64,cancel:&AtomicBool,load:F)->Result<Value>
where F:FnOnce()->Result<Value>{
    cancelled(cancel)?;if shard_estimate>memory{return Err(format!("E_RESOURCE: original source shard requires {shard_estimate} bytes"));}
    trim_all(memory);let limit=memory/16;let lock=RECORD_CACHE.get_or_init(||Mutex::new(RecordState::default()));let identity=RecordKey{digest:digest.into(),key:key.into(),source_decoded_bytes:decoded_bytes};
    if let Ok(mut state)=lock.lock(){trim_records(&mut state,limit);if let Some(old)=state.rows.get(&identity){let value=old.value.clone();let age=old.age;state.lru.remove(&(age,identity.clone()));state.age=state.age.saturating_add(1);let current=state.age;state.rows.get_mut(&identity).unwrap().age=current;state.lru.insert((current,identity.clone()));drop(state);bump(2,1);cancelled(cancel)?;return Ok((*value).clone());}}
    bump(3,1);let value=load()?;cancelled(cancel)?;
    // An absent lookup key can be arbitrary owner text, not an original
    // reference asset. Never persist its spelling in this shared cache.
    if value.is_null(){return Ok(value);}
    let bytes=(serde_json::to_vec(&value).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8).saturating_add((digest.len()+key.len())as u64).saturating_add(384);
    if bytes<=limit{if let Ok(mut state)=lock.lock(){trim_records(&mut state,limit.saturating_sub(bytes));if !state.rows.contains_key(&identity){state.age=state.age.saturating_add(1);let age=state.age;state.resident=state.resident.saturating_add(bytes);state.lru.insert((age,identity.clone()));state.rows.insert(identity,RecordEntry{estimate:bytes,age,value:Arc::new(value.clone())});trim_records(&mut state,limit);}}}
    Ok(value)
}

// A compact verified JSON object index. Unlike fully decoding each shard
// into Value trees, it retains only immutable source bytes and exact key
// spans; one requested record is decoded into a Value on demand.
struct RawObject{bytes:Vec<u8>,spans:std::collections::BTreeMap<String,(usize,usize)>,estimate:u64}
#[derive(Default)]struct RawState{rows:VecDeque<(String,Arc<RawObject>)>,resident:u64}
static RAW_CACHE:OnceLock<Mutex<RawState>>=OnceLock::new();
fn skip_ws(bytes:&[u8],at:&mut usize){while bytes.get(*at).is_some_and(|b|matches!(*b,b' '|b'\r'|b'\n'|b'\t')){*at+=1;}}
fn string_end(bytes:&[u8],start:usize)->Result<usize>{if bytes.get(start)!=Some(&b'"'){return Err("E_INTEGRITY: original JSON source key".into());}let mut i=start+1;while i<bytes.len(){match bytes[i]{b'"'=>return Ok(i+1),b'\\'=>i=i.saturating_add(2),_=>i+=1}}Err("E_INTEGRITY: unterminated original source string".into())}
fn value_end(bytes:&[u8],start:usize)->Result<usize>{
 let Some(first)=bytes.get(start).copied()else{return Err("E_INTEGRITY: original record missing value".into());};
 if first==b'"'{return string_end(bytes,start);}
 if matches!(first,b'{'|b'['){let mut pending=Vec::from([if first==b'{'{b'}'}else{b']'}]);let mut i=start+1;while i<bytes.len(){match bytes[i]{b'"'=>{i=string_end(bytes,i)?;continue;},b'{'=>pending.push(b'}'),b'['=>pending.push(b']'),b'}'|b']'=>{if pending.pop()!=Some(bytes[i]){return Err("E_INTEGRITY: original record nesting".into());}if pending.is_empty(){return Ok(i+1);}},_=>{}}if pending.len()>128{return Err("E_RESOURCE: original source JSON nesting".into());}i+=1;}return Err("E_INTEGRITY: unterminated original source record".into());}
 let mut i=start;while bytes.get(i).is_some_and(|b|!matches!(*b,b','|b'}'|b']'|b' '|b'\r'|b'\n'|b'\t')){i+=1;}if i==start{return Err("E_INTEGRITY: empty original source record".into());}Ok(i)
}
impl RawObject{
 fn from_bytes(bytes:Vec<u8>,keys:Option<usize>,cancel:&AtomicBool)->Result<Self>{let mut spans=std::collections::BTreeMap::new();let mut i=0;skip_ws(&bytes,&mut i);if bytes.get(i)!=Some(&b'{'){return Err("E_INTEGRITY: original source object".into());}i+=1;skip_ws(&bytes,&mut i);
  if bytes.get(i)==Some(&b'}'){i+=1;}else{loop{cancelled(cancel)?;let end=string_end(&bytes,i)?;let key:String=serde_json::from_slice(&bytes[i..end]).map_err(|e|format!("E_INTEGRITY: source record key {e}"))?;i=end;skip_ws(&bytes,&mut i);if bytes.get(i)!=Some(&b':'){return Err("E_INTEGRITY: source key separator".into());}i+=1;skip_ws(&bytes,&mut i);let start=i;let end=value_end(&bytes,start)?;
   // Validate every original row's JSON grammar without allocating its tree.
   serde_json::from_slice::<serde::de::IgnoredAny>(&bytes[start..end]).map_err(|e|format!("E_INTEGRITY: original source JSON record {e}"))?;
   if spans.insert(key,(start,end)).is_some(){return Err("E_INTEGRITY: duplicate original source key".into());}i=end;skip_ws(&bytes,&mut i);
   match bytes.get(i){Some(b',')=>{i+=1;skip_ws(&bytes,&mut i);},Some(b'}')=>{i+=1;break;},_=>return Err("E_INTEGRITY: original source record separator".into())}
  }}
  skip_ws(&bytes,&mut i);if i!=bytes.len()||keys.is_some_and(|n|n!=spans.len()){return Err("E_INTEGRITY: original source index extent".into());}
  let estimate=(bytes.capacity()as u64).saturating_add(spans.keys().map(|k|(k.capacity()as u64).saturating_add(128)).sum::<u64>()).saturating_mul(2).saturating_add(512<<10);
  Ok(Self{bytes,spans,estimate})
 }
 fn value(&self,key:&str,memory:u64)->Result<Value>{let Some((a,b))=self.spans.get(key).copied()else{return Ok(Value::Null);};let cost=((b-a)as u64).saturating_mul(8).saturating_add(256<<10);if self.estimate.saturating_add(cost)>memory{return Err("E_RESOURCE: exact original record decode exceeds lexical grant".into());}serde_json::from_slice(&self.bytes[a..b]).map_err(|e|format!("E_INTEGRITY: exact original record {e}"))}
}
fn trim_raw(s:&mut RawState,limit:u64){while s.resident>limit{if let Some((_,row))=s.rows.pop_front(){s.resident=s.resident.saturating_sub(row.estimate);}else{break;}}}
/// Shared immutable cache capacity follows the actual current lexical grant.
/// Reserve independent fractional working sets; a smaller later grant trims
/// all three caches without losing any original evidence. No fixed row/byte
/// ceiling silently forces re-authentication of already verified assets.
fn trim_all(memory:u64){
 if let Some(lock)=CACHE.get(){if let Ok(mut state)=lock.lock(){trim(&mut state,memory/8);}}
 if let Some(lock)=RECORD_CACHE.get(){if let Ok(mut state)=lock.lock(){trim_records(&mut state,memory/16);}}
 if let Some(lock)=RAW_CACHE.get(){if let Ok(mut state)=lock.lock(){trim_raw(&mut state,raw_working_set_limit(memory));}}
}
pub(crate) fn original_raw_record(digest:&str,key:&str,encoded:&[u8],decoded_bytes:usize,estimate:u64,keys:Option<usize>,memory:u64,cancel:&AtomicBool)->Result<Value>{
 use std::io::Read;use sha2::{Digest,Sha256};
 cancelled(cancel)?;if estimate>memory{return Err(format!("E_RESOURCE: original source shard requires {estimate} bytes"));}
 trim_all(memory);let limit=raw_working_set_limit(memory);let lock=RAW_CACHE.get_or_init(||Mutex::new(RawState::default()));
 if let Ok(mut state)=lock.lock(){trim_raw(&mut state,limit);if let Some(at)=state.rows.iter().position(|(id,row)|id==digest&&row.bytes.len()==decoded_bytes&&keys.is_none_or(|n|n==row.spans.len())){let row=state.rows.remove(at).unwrap();let value=row.1.clone();state.rows.push_back(row);drop(state);bump(4,1);cancelled(cancel)?;return value.value(key,memory);}}
 bump(5,1);if format!("{:x}",Sha256::digest(encoded))!=digest{return Err("E_INTEGRITY: original compressed record shard changed".into());}
 let mut bytes=Vec::with_capacity(decoded_bytes);flate2::read::GzDecoder::new(encoded).take(decoded_bytes as u64+1).read_to_end(&mut bytes).map_err(|e|format!("E_LEXICAL_SOURCE: {e}"))?;
 if bytes.len()!=decoded_bytes{return Err("E_INTEGRITY: original source decoded extent".into());}bump(6,decoded_bytes as u64);
 let row=Arc::new(RawObject::from_bytes(bytes,keys,cancel)?);cancelled(cancel)?;
 if row.estimate<=limit{if let Ok(mut state)=lock.lock(){trim_raw(&mut state,limit.saturating_sub(row.estimate));if !state.rows.iter().any(|(id,_)|id==digest){state.resident=state.resident.saturating_add(row.estimate);state.rows.push_back((digest.to_owned(),row.clone()));trim_raw(&mut state,limit);}}}
 row.value(key,memory)
}
