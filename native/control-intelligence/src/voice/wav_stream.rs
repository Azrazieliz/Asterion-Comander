//! Incremental RIFF/WAVE PCM16 interoperability for the native voice boundary.
//! Audio emitted before `finish` is provisional transport, not a valid complete
//! artifact or a final transcript. No unknown codec, missing byte, or partial
//! channel frame is guessed. No sample or metadata file is retained here.
use std::sync::atomic::{AtomicBool,Ordering};

const PCM_GUID:[u8;16]=[1,0,0,0,0,0,16,0,128,0,0,170,0,56,155,113];

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Pcm16Format {
    pub sample_rate:u32,
    pub channels:u16,
    pub extensible:bool,
    pub channel_mask:u32,
}
impl Pcm16Format {
    pub fn new(sample_rate:u32,channels:u16)->Result<Self,String>{
        let value=Self{sample_rate,channels,extensible:false,channel_mask:0};value.validate()?;Ok(value)
    }
    pub fn extensible(sample_rate:u32,channels:u16,channel_mask:u32)->Result<Self,String>{
        let value=Self{sample_rate,channels,extensible:true,channel_mask};value.validate()?;Ok(value)
    }
    pub fn block_align(self)->u16{self.channels*2}
    fn validate(self)->Result<(),String>{
        if !(8000..=96_000).contains(&self.sample_rate)||!(1..=2).contains(&self.channels)||
            (!self.extensible&&self.channel_mask!=0)||
            (self.extensible&&self.channel_mask!=0&&self.channel_mask!=if self.channels==1{4}else{3}){
            return Err("E_AUDIO_FORMAT: PCM16 mono/stereo 8–96kHz with compatible channel mask required".into());
        }Ok(())
    }
}
#[derive(Clone,Debug)]
pub struct WavReadLimits {
    pub maximum_frames:u64,
    pub maximum_chunk_bytes:usize,
    pub maximum_metadata_bytes:u64,
    pub maximum_chunks:u32,
}
impl Default for WavReadLimits {
    fn default()->Self{Self{maximum_frames:96_000*600,maximum_chunk_bytes:65_536,maximum_metadata_bytes:1<<20,maximum_chunks:4096}}
}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct WavReadStats {
    pub consumed_bytes:u64,
    pub emitted_frames:u64,
    pub declared_bytes:Option<u64>,
    pub metadata_bytes:u64,
    pub chunks:u32,
    pub discarded_cancelled_samples:u64,
    pub finished:bool,
    pub cancelled:bool,
    pub failed:bool,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct WavPcmBatch {
    pub format:Option<Pcm16Format>,
    pub first_frame:u64,
    pub interleaved:Vec<i16>,
    /// Exact declared RIFF boundary has been reached. `finish` must still be
    /// called at transport EOF; later bytes invalidate the container.
    pub reached_declared_end:bool,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct WavReadReceipt {
    pub format:Pcm16Format,
    pub frames:u64,
    pub bytes:u64,
    pub complete:bool,
}
#[derive(Clone,Copy,Debug)]
enum Phase { Header,ChunkHeader,Format{remaining:u32,length:u32},Data{remaining:u32},Skip{remaining:u32,pad:bool},Padding }
pub struct WavPcm16Reader {
    limits:WavReadLimits,
    stats:WavReadStats,
    phase:Phase,
    pending:Vec<u8>,
    format:Option<Pcm16Format>,
    data_seen:bool,
    declared_frames:u64,
    observed_frames:u64,
}
impl WavPcm16Reader {
    pub fn new(limits:WavReadLimits)->Result<Self,String>{
        // Streaming storage is constant. The configurable frame limit is
        // bounded by RIFF's PCM16 extent, not the whole-buffer decoder's RAM cap.
        if limits.maximum_frames==0||limits.maximum_frames>u32::MAX as u64/2||limits.maximum_chunk_bytes==0||
            limits.maximum_chunk_bytes>4<<20||limits.maximum_metadata_bytes<44||limits.maximum_metadata_bytes>16<<20||
            limits.maximum_chunks==0||limits.maximum_chunks>65_536 {
            return Err("E_AUDIO_LIMIT: invalid incremental WAVE bounds".into());
        }
        Ok(Self{limits,stats:WavReadStats::default(),phase:Phase::Header,pending:Vec::with_capacity(40),
            format:None,data_seen:false,declared_frames:0,observed_frames:0})
    }
    pub fn stats(&self)->WavReadStats{self.stats.clone()}
    pub fn format(&self)->Option<Pcm16Format>{self.format}
    pub fn pending_bytes(&self)->usize{self.pending.len()}
    fn live(&self)->Result<(),String>{
        if self.stats.cancelled{return Err("E_CANCELLED: WAVE reader retired".into());}
        if self.stats.failed{return Err("E_AUDIO_CLOSED: malformed WAVE reader retired".into());}
        if self.stats.finished{return Err("E_AUDIO_CLOSED: WAVE reader finalized".into());}Ok(())
    }
    pub fn push(&mut self,first_byte:u64,bytes:&[u8],stop:&AtomicBool)->Result<WavPcmBatch,String>{
        if stop.load(Ordering::Acquire){self.cancel();return Err("E_CANCELLED: WAVE reader cancelled".into());}
        self.live()?;
        if first_byte!=self.stats.consumed_bytes{return Err("E_AUDIO_CLOCK: WAVE bytes must be contiguous and ordered".into());}
        if bytes.len()>self.limits.maximum_chunk_bytes{return Err("E_AUDIO_LIMIT: WAVE byte chunk exceeds admitted bound".into());}
        let end=first_byte.checked_add(bytes.len()as u64).ok_or("E_AUDIO_CLOCK: WAVE byte position overflow")?;
        if self.stats.declared_bytes.is_some_and(|limit|end>limit){return self.fail("E_AUDIO_FORMAT: bytes exceed declared RIFF extent");}
        let first_frame=self.observed_frames;
        let mut pcm=Vec::with_capacity(bytes.len()/2+2);
        for (index,byte)in bytes.iter().copied().enumerate(){
            if index%1024==0&&stop.load(Ordering::Acquire){
                self.stats.discarded_cancelled_samples+=pcm.len()as u64;self.cancel();
                return Err("E_CANCELLED: WAVE reader cancelled before publication".into());
            }
            if self.stats.declared_bytes.is_some_and(|limit|self.stats.consumed_bytes>=limit){return self.fail("E_AUDIO_FORMAT: trailing bytes after RIFF extent");}
            self.stats.consumed_bytes+=1;
            if let Err(error)=self.byte(byte,&mut pcm){self.stats.failed=true;self.erase_pending();return Err(error);}
        }
        if stop.load(Ordering::Acquire){
            self.stats.discarded_cancelled_samples+=pcm.len()as u64;self.cancel();
            return Err("E_CANCELLED: WAVE reader cancelled before publication".into());
        }
        if let Some(format)=self.format{self.stats.emitted_frames+=pcm.len()as u64/format.channels as u64;}
        Ok(WavPcmBatch{format:self.format,first_frame,interleaved:pcm,reached_declared_end:self.reached_end()})
    }
    fn byte(&mut self,byte:u8,pcm:&mut Vec<i16>)->Result<(),String>{
        match self.phase {
            Phase::Header=>{
                self.pending.push(byte);
                if self.pending.len()==12 {
                    if &self.pending[..4]!=b"RIFF"||&self.pending[8..12]!=b"WAVE"{
                        return Err("E_AUDIO_VERSION: only little-endian RIFF/WAVE is supported; RF64/BW64/RIFX are explicit gaps".into());
                    }
                    let length=u32::from_le_bytes(self.pending[4..8].try_into().unwrap())as u64+8;
                    if length<12{return Err("E_AUDIO_TRUNCATED: invalid RIFF extent".into());}
                    if length>self.limits.maximum_frames*4+self.limits.maximum_metadata_bytes{
                        return Err("E_AUDIO_LIMIT: declared WAVE extent exceeds PCM and metadata bounds".into());
                    }
                    self.stats.declared_bytes=Some(length);self.stats.metadata_bytes=12;
                    self.pending.clear();self.phase=Phase::ChunkHeader;
                }
            },
            Phase::ChunkHeader=>{
                self.pending.push(byte);
                if self.pending.len()==8 {
                    let id:[u8;4]=self.pending[..4].try_into().unwrap();
                    let length=u32::from_le_bytes(self.pending[4..8].try_into().unwrap());
                    self.pending.clear();self.stats.chunks+=1;
                    if self.stats.chunks>self.limits.maximum_chunks{return Err("E_AUDIO_LIMIT: excessive RIFF chunks".into());}
                    let end=self.stats.consumed_bytes+length as u64+(length&1)as u64;
                    if end>self.stats.declared_bytes.unwrap(){return Err("E_AUDIO_TRUNCATED: chunk or padding exceeds declared RIFF extent".into());}
                    self.stats.metadata_bytes+=8;
                    if &id!=b"data"{self.stats.metadata_bytes+=length as u64+(length&1)as u64;}
                    if self.stats.metadata_bytes>self.limits.maximum_metadata_bytes{return Err("E_AUDIO_LIMIT: WAVE metadata exceeds admitted budget".into());}
                    self.phase=match &id {
                        b"fmt "=>{
                            if self.format.is_some(){return Err("E_AUDIO_FORMAT: duplicate WAVE format chunk".into());}
                            if ![16,18,40].contains(&length){return Err("E_AUDIO_VERSION: unsupported PCM format extension length".into());}
                            Phase::Format{remaining:length,length}
                        },
                        b"data"=>{
                            if self.data_seen{return Err("E_AUDIO_FORMAT: multiple WAVE data chunks are ambiguous".into());}
                            let format=self.format.ok_or("E_AUDIO_ORDER: bounded WAVE streaming requires fmt before data")?;
                            if length%format.block_align()as u32!=0{return Err("E_AUDIO_TRUNCATED: incomplete PCM16 channel frame".into());}
                            let frames=length as u64/format.block_align()as u64;
                            if frames>self.limits.maximum_frames{return Err("E_AUDIO_LIMIT: WAVE frame count exceeds admitted bound".into());}
                            self.data_seen=true;self.declared_frames=frames;
                            if length==0{Phase::ChunkHeader}else{Phase::Data{remaining:length}}
                        },
                        _=>if length==0{Phase::ChunkHeader}else{Phase::Skip{remaining:length,pad:length&1!=0}},
                    };
                }
            },
            Phase::Format{remaining,length}=>{
                self.pending.push(byte);
                if remaining==1 {
                    self.format=Some(parse_format(&self.pending,length)?);self.pending.clear();self.phase=Phase::ChunkHeader;
                }else{self.phase=Phase::Format{remaining:remaining-1,length};}
            },
            Phase::Data{remaining}=>{
                self.pending.push(byte);let align=self.format.unwrap().block_align()as usize;
                if self.pending.len()==align {
                    pcm.extend(self.pending.chunks_exact(2).map(|s|i16::from_le_bytes([s[0],s[1]])));
                    self.pending.fill(0);self.pending.clear();self.observed_frames+=1;
                }
                self.phase=if remaining==1{Phase::ChunkHeader}else{Phase::Data{remaining:remaining-1}};
            },
            Phase::Skip{remaining,pad}=>{
                self.phase=if remaining==1{if pad{Phase::Padding}else{Phase::ChunkHeader}}else{Phase::Skip{remaining:remaining-1,pad}};
            },
            Phase::Padding=>self.phase=Phase::ChunkHeader,
        }Ok(())
    }
    fn reached_end(&self)->bool{
        self.stats.declared_bytes==Some(self.stats.consumed_bytes)&&matches!(self.phase,Phase::ChunkHeader)&&
            self.pending.is_empty()&&self.data_seen&&self.format.is_some()&&self.observed_frames==self.declared_frames
    }
    fn fail<T>(&mut self,reason:&str)->Result<T,String>{self.stats.failed=true;self.erase_pending();Err(reason.into())}
    fn erase_pending(&mut self){self.pending.fill(0);self.pending.clear();}
    pub fn finish(&mut self)->Result<WavReadReceipt,String>{
        self.live()?;
        if !self.reached_end(){return self.fail("E_AUDIO_TRUNCATED: EOF before complete RIFF/WAVE container, format or channel frame");}
        self.stats.finished=true;
        Ok(WavReadReceipt{format:self.format.unwrap(),frames:self.observed_frames,bytes:self.stats.consumed_bytes,complete:true})
    }
    pub fn cancel(&mut self){self.stats.cancelled=true;self.erase_pending();}
}

fn parse_format(bytes:&[u8],length:u32)->Result<Pcm16Format,String>{
    let short=|at|u16::from_le_bytes(bytes[at..at+2].try_into().unwrap());
    let word=|at|u32::from_le_bytes(bytes[at..at+4].try_into().unwrap());
    let tag=short(0);let channels=short(2);let rate=word(4);let byte_rate=word(8);let align=short(12);let bits=short(14);
    let format=match(tag,length){
        (1,16)=>Pcm16Format::new(rate,channels)?,
        (1,18)if short(16)==0=>Pcm16Format::new(rate,channels)?,
        (0xfffe,40)if short(16)==22&&short(18)==16&&bytes[24..40]==PCM_GUID=>Pcm16Format::extensible(rate,channels,word(20))?,
        _=>return Err("E_AUDIO_VERSION: unknown WAVE codec or unsupported extensible PCM version/subformat".into()),
    };
    if bits!=16||align!=format.block_align()||byte_rate!=rate*align as u32{
        return Err("E_AUDIO_FORMAT: PCM16 bits, block alignment or byte rate disagree".into());
    }Ok(format)
}

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct WavWriteReceipt {
    pub format:Pcm16Format,
    pub encoded_frames:u64,
    pub encoded_bytes:u64,
    /// Describes returned encoding bytes, not a persisted or played file.
    pub complete:bool,
}
pub struct WavPcm16Writer {
    format:Pcm16Format,
    total_frames:u64,
    written_frames:u64,
    maximum_chunk_frames:usize,
    header:Vec<u8>,
    finished:bool,
    cancelled:bool,
}
impl WavPcm16Writer {
    pub fn new(format:Pcm16Format,total_frames:u64,maximum_chunk_frames:usize)->Result<Self,String>{
        format.validate()?;
        if maximum_chunk_frames==0||maximum_chunk_frames>1_920_000{return Err("E_AUDIO_LIMIT: invalid WAVE writer chunk bound".into());}
        let bytes=total_frames.checked_mul(format.block_align()as u64).ok_or("E_AUDIO_LIMIT: WAVE byte count overflow")?;
        let fmt_bytes=if format.extensible{40u32}else{16u32};
        let riff=bytes.checked_add(20+fmt_bytes as u64).filter(|n|*n<=u32::MAX as u64).ok_or("E_AUDIO_VERSION: PCM extent requires unsupported RF64" )?;
        let mut header=Vec::with_capacity(44+24);
        header.extend_from_slice(b"RIFF");header.extend_from_slice(&(riff as u32).to_le_bytes());header.extend_from_slice(b"WAVEfmt ");
        header.extend_from_slice(&fmt_bytes.to_le_bytes());header.extend_from_slice(&(if format.extensible{0xfffeu16}else{1u16}).to_le_bytes());
        header.extend_from_slice(&format.channels.to_le_bytes());header.extend_from_slice(&format.sample_rate.to_le_bytes());
        header.extend_from_slice(&(format.sample_rate*format.block_align()as u32).to_le_bytes());
        header.extend_from_slice(&format.block_align().to_le_bytes());header.extend_from_slice(&16u16.to_le_bytes());
        if format.extensible{header.extend_from_slice(&22u16.to_le_bytes());header.extend_from_slice(&16u16.to_le_bytes());
            header.extend_from_slice(&format.channel_mask.to_le_bytes());header.extend_from_slice(&PCM_GUID);}
        header.extend_from_slice(b"data");header.extend_from_slice(&(bytes as u32).to_le_bytes());
        Ok(Self{format,total_frames,written_frames:0,maximum_chunk_frames,header,finished:false,cancelled:false})
    }
    pub fn header(&self)->&[u8]{&self.header}
    pub fn encoded_frames(&self)->u64{self.written_frames}
    pub fn push_i16(&mut self,first_frame:u64,interleaved:&[i16],stop:&AtomicBool)->Result<Vec<u8>,String>{
        if self.cancelled||stop.load(Ordering::Acquire){self.cancel();return Err("E_CANCELLED: WAVE writer retired".into());}
        if self.finished{return Err("E_AUDIO_CLOSED: WAVE writer finalized".into());}
        if first_frame!=self.written_frames{return Err("E_AUDIO_CLOCK: WAVE encoding frame order changed".into());}
        if interleaved.len()%self.format.channels as usize!=0{return Err("E_AUDIO_FRAME: incomplete writer channel frame".into());}
        let frames=interleaved.len()/self.format.channels as usize;
        if frames>self.maximum_chunk_frames{return Err("E_AUDIO_LIMIT: WAVE writer chunk exceeds admitted bound".into());}
        let end=first_frame.checked_add(frames as u64).filter(|n|*n<=self.total_frames).ok_or("E_AUDIO_FRAME: PCM exceeds declared WAVE frame count")?;
        let mut bytes=Vec::with_capacity(interleaved.len()*2);
        for (index,sample)in interleaved.iter().enumerate(){
            if index%1024==0&&stop.load(Ordering::Acquire){bytes.fill(0);self.cancel();return Err("E_CANCELLED: WAVE writer interrupted before publication".into());}
            bytes.extend_from_slice(&sample.to_le_bytes());
        }
        if stop.load(Ordering::Acquire){bytes.fill(0);self.cancel();return Err("E_CANCELLED: WAVE writer interrupted before publication".into());}
        self.written_frames=end;Ok(bytes)
    }
    pub fn finish(&mut self)->Result<WavWriteReceipt,String>{
        if self.cancelled{return Err("E_CANCELLED: WAVE writer retired".into());}
        if self.finished{return Err("E_AUDIO_CLOSED: WAVE writer already finalized".into());}
        if self.written_frames!=self.total_frames{return Err("E_AUDIO_TRUNCATED: encoded PCM does not fill declared WAVE extent".into());}
        self.finished=true;Ok(WavWriteReceipt{format:self.format,encoded_frames:self.written_frames,
            encoded_bytes:self.header.len()as u64+self.written_frames*self.format.block_align()as u64,complete:true})
    }
    pub fn cancel(&mut self){self.cancelled=true;}
}
