//! Shared immutable *reference asset* cache only. Entries contain complete
//! verified original bundled lexical shards, never user requests, learned
//! facts, inferred answers, or conversation-specific data. Local consumers
//! still admit the full conservative shard cost under their own grant.
use crate::{Result,cancelled};
use serde_json::Value;
use std::{collections::VecDeque,sync::{Arc,Mutex,OnceLock,atomic::AtomicBool}};
struct Entry{digest:String,decoded_bytes:usize,estimate:u64,value:Arc<Value>}
#[derive(Default)]struct State{rows:VecDeque<Entry>,resident:u64}
static CACHE:OnceLock<Mutex<State>>=OnceLock::new();
fn trim(state:&mut State,limit:u64){while state.resident>limit||state.rows.len()>16{if let Some(row)=state.rows.pop_front(){state.resident=state.resident.saturating_sub(row.estimate);}else{break;}}}
pub(crate) fn original_asset<F>(digest:&str,decoded_bytes:usize,estimate:u64,memory:u64,cancel:&AtomicBool,decode:F)->Result<Arc<Value>>
where F:FnOnce()->Result<Value>{
    cancelled(cancel)?;
    let limit=(memory/8).min(16<<20);
    let lock=CACHE.get_or_init(||Mutex::new(State::default()));
    if let Ok(mut state)=lock.lock(){
        trim(&mut state,limit);
        if estimate<=limit {
            if let Some(i)=state.rows.iter().position(|row|row.digest==digest&&row.decoded_bytes==decoded_bytes&&row.estimate==estimate){
                let row=state.rows.remove(i).unwrap();let value=row.value.clone();state.rows.push_back(row);cancelled(cancel)?;return Ok(value);
            }
        }
    }
    let decoded=Arc::new(decode()?);cancelled(cancel)?;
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

struct RecordEntry{digest:String,key:String,source_decoded_bytes:usize,estimate:u64,value:Arc<Value>}
#[derive(Default)]struct RecordState{rows:VecDeque<RecordEntry>,resident:u64}
static RECORD_CACHE:OnceLock<Mutex<RecordState>>=OnceLock::new();
fn trim_records(state:&mut RecordState,limit:u64){while state.resident>limit||state.rows.len()>2048{if let Some(row)=state.rows.pop_front(){state.resident=state.resident.saturating_sub(row.estimate);}else{break;}}}
/// Memoize exact individual *bundled immutable reference records* after the
/// complete source shard has been authenticated once. No user text, context
/// ranking, structure interpretation or generated answer enters this cache.
/// Local memory admission still enforces the original shard requirement.
pub(crate) fn original_record<F>(digest:&str,key:&str,decoded_bytes:usize,shard_estimate:u64,memory:u64,cancel:&AtomicBool,load:F)->Result<Value>
where F:FnOnce()->Result<Value>{
    cancelled(cancel)?;if shard_estimate>memory{return Err(format!("E_RESOURCE: original source shard requires {shard_estimate} bytes"));}
    let limit=(memory/16).min(8<<20);let lock=RECORD_CACHE.get_or_init(||Mutex::new(RecordState::default()));
    if let Ok(mut state)=lock.lock(){trim_records(&mut state,limit);if let Some(i)=state.rows.iter().position(|r|r.digest==digest&&r.key==key&&r.source_decoded_bytes==decoded_bytes){let row=state.rows.remove(i).unwrap();let value=row.value.clone();state.rows.push_back(row);cancelled(cancel)?;return Ok((*value).clone());}}
    let value=load()?;cancelled(cancel)?;
    // An absent lookup key can be arbitrary owner text, not an original
    // reference asset. Never persist its spelling in this shared cache.
    if value.is_null(){return Ok(value);}
    // Estimate retained Value allocation without relying on compact sizes.
    let bytes=(serde_json::to_vec(&value).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8).saturating_add((digest.len()+key.len())as u64).saturating_add(384);
    if bytes<=limit&&bytes<=128<<10{if let Ok(mut state)=lock.lock(){trim_records(&mut state,limit.saturating_sub(bytes));
      if !state.rows.iter().any(|r|r.digest==digest&&r.key==key&&r.source_decoded_bytes==decoded_bytes){state.resident=state.resident.saturating_add(bytes);state.rows.push_back(RecordEntry{digest:digest.into(),key:key.into(),source_decoded_bytes:decoded_bytes,estimate:bytes,value:Arc::new(value.clone())});trim_records(&mut state,limit);}
    }}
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
fn trim_raw(s:&mut RawState,limit:u64){while s.resident>limit||s.rows.len()>64{if let Some((_,row))=s.rows.pop_front(){s.resident=s.resident.saturating_sub(row.estimate);}else{break;}}}
pub(crate) fn original_raw_record(digest:&str,key:&str,encoded:&[u8],decoded_bytes:usize,estimate:u64,keys:Option<usize>,memory:u64,cancel:&AtomicBool)->Result<Value>{
 use std::io::Read;use sha2::{Digest,Sha256};
 cancelled(cancel)?;if estimate>memory{return Err(format!("E_RESOURCE: original source shard requires {estimate} bytes"));}
 let limit=(memory/4).min(32<<20);let lock=RAW_CACHE.get_or_init(||Mutex::new(RawState::default()));
 if let Ok(mut state)=lock.lock(){trim_raw(&mut state,limit);if let Some(at)=state.rows.iter().position(|(id,row)|id==digest&&row.bytes.len()==decoded_bytes&&keys.is_none_or(|n|n==row.spans.len())){let row=state.rows.remove(at).unwrap();let value=row.1.clone();state.rows.push_back(row);drop(state);cancelled(cancel)?;return value.value(key,memory);}}
 if format!("{:x}",Sha256::digest(encoded))!=digest{return Err("E_INTEGRITY: original compressed record shard changed".into());}
 let mut bytes=Vec::with_capacity(decoded_bytes);flate2::read::GzDecoder::new(encoded).take(decoded_bytes as u64+1).read_to_end(&mut bytes).map_err(|e|format!("E_LEXICAL_SOURCE: {e}"))?;
 if bytes.len()!=decoded_bytes{return Err("E_INTEGRITY: original source decoded extent".into());}
 let row=Arc::new(RawObject::from_bytes(bytes,keys,cancel)?);cancelled(cancel)?;
 if row.estimate<=limit{if let Ok(mut state)=lock.lock(){trim_raw(&mut state,limit.saturating_sub(row.estimate));if !state.rows.iter().any(|(id,_)|id==digest){state.resident=state.resident.saturating_add(row.estimate);state.rows.push_back((digest.to_owned(),row.clone()));trim_raw(&mut state,limit);}}}
 row.value(key,memory)
}
