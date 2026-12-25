//! Materialized original records need not be shipped uncompressed. This
//! reader exposes a virtual original byte stream over independently hashed
//! gzip pages. Seeking to an entry never inflates the entire dictionary.
use std::{io::{self,Read,Write,Seek,SeekFrom},sync::atomic::{AtomicBool,Ordering}};
use serde_json::{json,Value};use sha2::{Sha256,Digest};
pub const PAGE:usize=512*1024;
fn hash(d:&[u8])->String{format!("{:x}",Sha256::digest(d))}
fn invalid(m:&str)->io::Error{io::Error::new(io::ErrorKind::InvalidData,m)}
pub fn pack<R:Read,F:FnMut(usize,&[u8])->io::Result<()>>(mut original:R,receipt:&Value,mut emit:F,cancel:&AtomicBool)->Result<Value,String>{
 let mut source=Sha256::new();let mut total=0u64;let mut pages=Vec::new();
 loop{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original dictionary page packing".into());}
 let mut page=Vec::with_capacity(PAGE);original.by_ref().take(PAGE as u64).read_to_end(&mut page).map_err(|e|e.to_string())?;
 if page.is_empty(){break;}if total+page.len()as u64>512<<20{return Err("E_RESOURCE: dictionary source pages".into());}
 source.update(&page);let mut encoder=flate2::write::GzEncoder::new(Vec::new(),flate2::Compression::fast());encoder.write_all(&page).map_err(|e|e.to_string())?;let packed=encoder.finish().map_err(|e|e.to_string())?;
 emit(pages.len(),&packed).map_err(|e|e.to_string())?;
 pages.push(json!({"rawBytes":page.len(),"rawSha256":hash(&page),"packedBytes":packed.len(),"packedSha256":hash(&packed)}));total+=page.len()as u64;
 }
 let digest=format!("{:x}",source.finalize());if receipt["editableOriginalDerivedRecordStreamSha256"]!=digest{return Err("E_INTEGRITY: dictionary original record stream altered before paging".into());}
 Ok(json!({"schema":"asterion.control.jmdict-seekable-original-pages/1","pageBytes":PAGE,"originalBytes":total,"originalSha256":digest,"pages":pages}))
}
pub struct Records<F>{load:F,pages:Vec<Value>,length:u64,position:u64,current:Option<usize>,buffer:Vec<u8>}
impl<F:FnMut(usize,u64)->io::Result<Vec<u8>>> Records<F>{
 pub fn new(meta:&Value,expected_source_hash:&Value,load:F)->io::Result<Self>{
 let length=meta["originalBytes"].as_u64().ok_or_else(||invalid("missing original length"))?;
 let pages=meta["pages"].as_array().ok_or_else(||invalid("missing dictionary pages"))?;
 if meta["schema"]!="asterion.control.jmdict-seekable-original-pages/1"||meta["originalSha256"]!=*expected_source_hash||meta["pageBytes"]!=PAGE||length==0||length>512<<20||pages.len() as u64!=length.div_ceil(PAGE as u64){return Err(invalid("invalid original dictionary page manifest"));}
 for(i,p)in pages.iter().enumerate(){if p["rawBytes"].as_u64()!=Some((length-i as u64*PAGE as u64).min(PAGE as u64))||p["packedBytes"].as_u64().is_none_or(|v|v==0||v>PAGE as u64+4096){return Err(invalid("invalid page bound"));}}
 Ok(Self{load,pages:pages.clone(),length,position:0,current:None,buffer:vec![]})
 }
 fn load_at(&mut self,i:usize)->io::Result<()>{
 if self.current==Some(i){return Ok(());}let m=&self.pages[i];let n=m["packedBytes"].as_u64().ok_or_else(||invalid("missing page length"))?;
 let packed=(self.load)(i,n)?;if packed.len()as u64!=n||m["packedSha256"]!=hash(&packed){return Err(invalid("dictionary packed page mismatch"));}
 let mut page=vec![];flate2::read::GzDecoder::new(packed.as_slice()).take((PAGE+1)as u64).read_to_end(&mut page)?;
 if m["rawBytes"].as_u64()!=Some(page.len()as u64)||m["rawSha256"]!=hash(&page){return Err(invalid("dictionary decoded page mismatch"));}
 self.current=Some(i);self.buffer=page;Ok(())
 }
}
impl<F:FnMut(usize,u64)->io::Result<Vec<u8>>> Read for Records<F>{
 fn read(&mut self,dst:&mut[u8])->io::Result<usize>{if dst.is_empty()||self.position>=self.length{return Ok(0);}
 let i=self.position as usize/PAGE;let offset=self.position as usize%PAGE;self.load_at(i)?;let n=dst.len().min(self.buffer.len()-offset);dst[..n].copy_from_slice(&self.buffer[offset..offset+n]);self.position+=n as u64;Ok(n)}
}
impl<F> Seek for Records<F>{
 fn seek(&mut self,how:SeekFrom)->io::Result<u64>{let p=match how{SeekFrom::Start(n)=>n as i128,SeekFrom::End(n)=>self.length as i128+n as i128,SeekFrom::Current(n)=>self.position as i128+n as i128};if p<0||p>self.length as i128{return Err(io::Error::new(io::ErrorKind::InvalidInput,"seek outside original dictionary"));}self.position=p as u64;Ok(self.position)}
}
