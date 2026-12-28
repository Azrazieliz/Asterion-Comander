//! Lossless shared native result transport. Repeated original source/proof
//! subtrees remain one exact JSON value on the wire instead of being copied
//! into several independent multi-megabyte sections. The host rehydrates
//! explicitly listed original JSON pointers only; arbitrary source contents
//! are never interpreted as reference markers. No meaning or authority changes.
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
const MIN:u64=16*1024; // transport break-even heuristic, never a capability bound
#[derive(Default)]struct Group{bytes:u64,paths:Vec<String>}
struct Scan{groups:BTreeMap<[u8;32],Group>,bytes:u64,memory:u64}
fn escape(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn overlaps(a:&str,b:&str)->bool{a==b||a.strip_prefix(b).is_some_and(|s|s.starts_with('/'))||b.strip_prefix(a).is_some_and(|s|s.starts_with('/'))}
fn string_cost(s:&str)->u64{s.bytes().map(|b|match b{0..=31=>6,34|92=>2,_=>1}).sum::<u64>().saturating_add(2)}
fn visit(v:&Value,path:&mut String,depth:usize,scan:&mut Scan,c:&AtomicBool)->Option<([u8;32],u64)>{
 if depth>512||c.load(Ordering::Acquire){return None;}let mut h=Sha256::new();let mut size=0u64;match v{
 Value::Null=>{h.update([0]);size=4;},Value::Bool(b)=>{h.update([1,u8::from(*b)]);size=if *b{4}else{5};},Value::Number(n)=>{h.update([2]);let s=n.to_string();h.update(s.as_bytes());size=s.len()as u64;},Value::String(s)=>{h.update([3]);h.update(s.as_bytes());size=string_cost(s);},
 Value::Array(values)=>{h.update([4]);h.update((values.len()as u64).to_le_bytes());size=2;for(i,child_value)in values.iter().enumerate(){let len=path.len();path.push('/');path.push_str(&i.to_string());let (key,n)=visit(child_value,path,depth+1,scan,c)?;path.truncate(len);h.update(key);size=size.saturating_add(n).saturating_add(u64::from(i>0));}},
 Value::Object(values)=>{h.update([5]);h.update((values.len()as u64).to_le_bytes());size=2;for(i,(key,value))in values.iter().enumerate(){let len=path.len();path.push('/');path.push_str(&escape(key));let (contents,n)=visit(value,path,depth+1,scan,c)?;path.truncate(len);h.update((key.len()as u64).to_le_bytes());h.update(key.as_bytes());h.update(contents);size=size.saturating_add(string_cost(key)).saturating_add(1).saturating_add(n).saturating_add(u64::from(i>0));}}
 }let key:[u8;32]=h.finalize().into();if size>=MIN&&!path.is_empty()&&path.as_str()!="/checkpoint"&&!path.starts_with("/exactSharedCheckpointTransport"){let cost=(path.len()as u64).saturating_add(144);if scan.bytes.saturating_add(cost)<=scan.memory{let group=scan.groups.entry(key).or_default();group.bytes=size;group.paths.push(path.clone());scan.bytes+=cost;}}
 Some((key,size))
}
/// Opt-in only. Each dictionary entry is an exact original subtree and each
/// relocation is one concrete original path. Native selection verifies actual
/// equality after hashing and never chooses overlapping paths; reconstruction
/// requires no repeated interpretation of untrusted original evidence values.
pub(super) fn compact(result:&mut Value,memory:u64,c:&AtomicBool){
 if result.get("exactInternedInteractionTransport").is_some(){return;}let Some(checkpoint)=result["checkpoint"]["digest"].as_str().map(str::to_owned)else{return;};let mut scan=Scan{groups:BTreeMap::new(),bytes:0,memory:memory/16};let Some((_,original))=visit(result,&mut String::new(),0,&mut scan,c)else{return;};
 let mut candidates=scan.groups.into_values().filter(|g|g.paths.len()>1).collect::<Vec<_>>();candidates.sort_by_key(|g|std::cmp::Reverse(g.bytes.saturating_mul((g.paths.len()-1)as u64)));let mut taken=BTreeSet::<String>::new();let mut chosen=Vec::<(Vec<String>,u64)>::new();
 for g in candidates{if c.load(Ordering::Acquire){return;}let paths=g.paths.into_iter().filter(|p|!taken.iter().any(|q|overlaps(p,q))).collect::<Vec<_>>();if paths.len()<2{continue;}let Some(first)=result.pointer(&paths[0])else{continue;};if !paths.iter().skip(1).all(|p|result.pointer(p)==Some(first)){continue;}for p in &paths{taken.insert(p.clone());}chosen.push((paths,g.bytes));}
 if chosen.is_empty(){return;}let mut values=Vec::new();let mut references=Vec::new();let mut savings=0u64;for (paths,bytes) in chosen{let slot=values.len();let value=result.pointer_mut(&paths[0]).expect("exact nonoverlapping interned source pointer was validated");values.push(value.take());for p in paths.iter().skip(1){*result.pointer_mut(p).expect("exact nonoverlapping interned source pointer was validated")=Value::Null;}savings=savings.saturating_add(bytes.saturating_mul((paths.len()-1)as u64));references.extend(paths.into_iter().map(|p|json!({"path":p,"slot":slot})));}
 result["exactInternedInteractionTransport"]=json!({"schema":"asterion.control.exact-interned-interaction-output/1","checkpointDigest":checkpoint,"values":values,"references":references,"actualOriginalEstimatedSerializedBytes":original,"actualRepeatedSubtreeEstimatedBytesAvoided":savings,"originalReviewAuthorityUnchanged":true});
}
