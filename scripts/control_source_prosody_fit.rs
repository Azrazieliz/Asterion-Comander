#[path="../native/control-intelligence/src/voice/source_prosody_profile.rs"]mod profile;
use std::io::{self,Read};
fn main()->Result<(),Box<dyn std::error::Error>>{
 let mut input=io::stdin().lock();let mut result=profile::ProsodyProfile::default();
 loop{
  let mut header=[0u8;4];match input.read(&mut header[..1])?{0=>break,1=>input.read_exact(&mut header[1..])?,_=>unreachable!()};
  let n=u32::from_le_bytes(header)as usize;if n<1024||n>16_000*180{return Err("invalid original PCM row extent".into());}
  let mut bytes=vec![0u8;n*2];input.read_exact(&mut bytes)?;
  let pcm=bytes.chunks_exact(2).map(|p|i16::from_le_bytes([p[0],p[1]])).collect::<Vec<_>>();
  result.observe(&pcm).map_err(|e|io::Error::other(e))?;
 }
 result.validate().map_err(|e|io::Error::other(e))?;
 println!("{}",result.numeric_json());Ok(())
}
