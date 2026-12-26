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
