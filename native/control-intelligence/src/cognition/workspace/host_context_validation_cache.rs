//! A volatile integrity memo for the exact typed knowledge tree emitted by
//! this native process. The host must still explicitly provide its entire
//! currently selected knowledge value. A digest hit permits reuse of the
//! previous native structural verification, not reuse of an absent source,
//! a prior permission, or a previous answer. No private content is cached.
use serde_json::Value;
use sha2::{Digest,Sha256};
use std::io::{self,Write};
use std::sync::{Mutex,OnceLock};
struct ExactWriter(Sha256);
impl Write for ExactWriter{fn write(&mut self,bytes:&[u8])->io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->io::Result<()>{Ok(())}}
fn exact(value:&Value)->Option<[u8;32]>{let mut writer=ExactWriter(Sha256::new());writer.write_all(b"control.native.host-owned-semantic-context/1\0").ok()?;serde_json::to_writer(&mut writer,value).ok()?;Some(writer.0.finalize().into())}
struct Prior{digest:[u8;32],request:String}
static PRIOR:OnceLock<Mutex<Option<Prior>>>=OnceLock::new();
fn cache()->&'static Mutex<Option<Prior>>{PRIOR.get_or_init(||Mutex::new(None))}
pub(super) fn clear(){if let Ok(mut memo)=cache().lock(){*memo=None;}}
pub(super) fn retire(request:&str){if let Ok(mut memo)=cache().lock(){if memo.as_ref().is_some_and(|p|p.request==request){*memo=None;}}}
pub(super) fn known(value:&Value,enabled:bool)->bool{
 if !enabled{clear();return false;}let Some(key)=exact(value)else{return false;};
 if let Ok(mut memo)=cache().lock(){let yes=memo.as_ref().is_some_and(|p|p.digest==key);if !yes{*memo=None;}yes}else{false}
}
pub(super) fn retain(value:&Value,request:&str,enabled:bool){if !enabled||request.is_empty(){clear();return;}let Some(digest)=exact(value)else{clear();return;};if let Ok(mut memo)=cache().lock(){*memo=Some(Prior{digest,request:request.into()});}}
