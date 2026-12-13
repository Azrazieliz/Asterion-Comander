//! Static PNG interoperability: noninterlaced 1/2/4-bit gray/indexed and 8-bit images.
//! Own PNG admission, filtering, palette/transparency expansion and deterministic
//! RGBA encoding; flate2 and crc32fast provide generic DEFLATE and CRC primitives.
//! Reference: W3C PNG 3, 2025-06-24, sections 5, 6, 9, 10 and 11.
use flate2::{Compression,Decompress,FlushDecompress,Status,write::ZlibEncoder};
use sha2::{Digest,Sha256};
use std::{io::Write,sync::atomic::{AtomicBool,Ordering}};

pub const MAX_FILE_BYTES:usize=2*1024*1024;
pub const MAX_PIXELS:usize=262_144;
pub const MAX_DIMENSION:u32=4096;
pub const MAX_METADATA_BYTES:usize=65_536;
const MAX_CHUNKS:usize=4096;
const SIGNATURE:&[u8;8]=b"\x89PNG\r\n\x1a\n";
type Result<T>=std::result::Result<T,String>;
fn require(ok:bool,message:&str)->Result<()>{if ok{Ok(())}else{Err(message.into())}}
fn check(cancel:&AtomicBool)->Result<()>{require(!cancel.load(Ordering::Acquire),"E_CANCELLED: artifact computation stopped")}
fn number(raw:&[u8])->u32{u32::from_be_bytes(raw.try_into().expect("validated u32 slice"))}
pub fn sha256(raw:&[u8])->String{format!("{:x}",Sha256::digest(raw))}
fn extent(width:u32,height:u32)->Result<usize>{
    require(width>0&&height>0&&width<=MAX_DIMENSION&&height<=MAX_DIMENSION,"E_RESOURCE: PNG dimension limit")?;
    let count=(width as usize).checked_mul(height as usize).ok_or("E_RESOURCE: PNG extent overflow")?;
    require(count<=MAX_PIXELS,"E_RESOURCE: PNG pixel limit")?;Ok(count)
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Metadata{pub kind:[u8;4],pub data:Vec<u8>,pub after_idat:bool}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Image{
    pub width:u32,pub height:u32,pub rgba:Vec<u8>,pub source_color_type:u8,pub source_bit_depth:u8,pub metadata:Vec<Metadata>,
}
impl Image{
    pub fn rgba(width:u32,height:u32,rgba:Vec<u8>)->Result<Self>{
        require(rgba.len()==extent(width,height)?*4,"E_TYPE: RGBA extent mismatch")?;
        Ok(Self{width,height,rgba,source_color_type:6,source_bit_depth:8,metadata:Vec::new()})
    }
    pub fn raster_sha256(&self)->String{
        let mut h=Sha256::new();h.update(b"asterion.control.rgba8/1\0");
        h.update(self.width.to_be_bytes());h.update(self.height.to_be_bytes());h.update(&self.rgba);
        format!("{:x}",h.finalize())
    }
}

fn metadata(kind:[u8;4],data:&[u8],after:bool,seen:&mut Vec<[u8;4]>)->Result<Metadata>{
    let text=kind==*b"tEXt";
    require(text||!seen.contains(&kind),"E_FORMAT: duplicate PNG metadata")?;
    match &kind{
        b"sRGB"=>require(!after&&data.len()==1&&data[0]<=3,"E_FORMAT: invalid sRGB")?,
        b"gAMA"=>require(!after&&data.len()==4&&number(data)>0,"E_FORMAT: invalid gAMA")?,
        b"cHRM"=>require(!after&&data.len()==32,"E_FORMAT: invalid cHRM")?,
        b"pHYs"=>require(!after&&data.len()==9&&data[8]<=1,"E_FORMAT: invalid pHYs")?,
        b"tEXt"=>{
            let split=data.iter().position(|v|*v==0).ok_or("E_FORMAT: missing text keyword delimiter")?;
            let keyword=&data[..split];
            require((1..=79).contains(&split)&&keyword.iter().all(|c|matches!(c,32..=126|161..=255))&&
                keyword[0]!=32&&keyword[split-1]!=32&&!keyword.windows(2).any(|p|p==b"  ")&&
                !data[split+1..].contains(&0),"E_FORMAT: invalid PNG text")?;
        },
        b"acTL"|b"fcTL"|b"fdAT"=>return Err("E_UNSUPPORTED: APNG animation must not become a static image".into()),
        b"iCCP"|b"sBIT"|b"cICP"|b"mDCV"|b"cLLI"=>return Err("E_UNSUPPORTED: PNG color profile or precision metadata".into()),
        _=>return Err("E_UNSUPPORTED: ancillary chunk outside preserved PNG profile".into()),
    }
    seen.push(kind);Ok(Metadata{kind,data:data.to_vec(),after_idat:after})
}

pub fn decode(raw:&[u8],cancel:&AtomicBool)->Result<Image>{
    check(cancel)?;
    require(raw.len()<=MAX_FILE_BYTES,"E_RESOURCE: PNG file limit")?;
    require(raw.starts_with(SIGNATURE),"E_FORMAT: PNG signature required")?;
    let mut at=8;let mut count=0;let mut header=None;let mut palette:Option<Vec<u8>>=None;
    let mut transparency:Option<Vec<u8>>=None;let mut idat=Vec::new();
    let mut started=false;let mut closed=false;let mut ended=false;let mut meta=Vec::new();
    let mut seen=Vec::new();let mut metadata_bytes=0;
    while at<raw.len(){
        check(cancel)?;count+=1;require(count<=MAX_CHUNKS,"E_RESOURCE: PNG chunk limit")?;
        require(raw.len()-at>=12,"E_TRUNCATED: PNG chunk header or CRC")?;
        let size=number(&raw[at..at+4]) as usize;
        require(size<=MAX_FILE_BYTES&&size<=raw.len()-at-12,"E_TRUNCATED: PNG chunk payload")?;
        let kind:[u8;4]=raw[at+4..at+8].try_into().unwrap();
        require(kind.iter().all(u8::is_ascii_alphabetic)&&kind[2].is_ascii_uppercase(),"E_FORMAT: invalid PNG chunk type")?;
        let data=&raw[at+8..at+8+size];
        require(crc32fast::hash(&raw[at+4..at+8+size])==number(&raw[at+8+size..at+12+size]),"E_INTEGRITY: PNG chunk CRC mismatch")?;
        require(header.is_some()||kind==*b"IHDR","E_FORMAT: IHDR must be first")?;
        if started&&kind!=*b"IDAT" {closed=true;}
        match &kind{
            b"IHDR"=>{
                require(header.is_none()&&count==1&&size==13,"E_FORMAT: invalid or repeated IHDR")?;
                let(width,height)=(number(&data[..4]),number(&data[4..8]));extent(width,height)?;
                let channels=match data[9]{0|3=>1,2=>3,4=>2,6=>4,_=>return Err("E_UNSUPPORTED: PNG color type".into())};
                require(data[8]==8||(matches!(data[9],0|3)&&matches!(data[8],1|2|4)),
                    "E_UNSUPPORTED: PNG sample depth; 16-bit samples must not be reduced silently")?;
                require(data[10]==0&&data[11]==0&&data[12]==0,"E_UNSUPPORTED: PNG compression, filter method or interlace")?;
                header=Some((width,height,data[9],channels,data[8]));
            },
            b"PLTE"=>{
                let color=header.unwrap().2;
                require(!started&&palette.is_none()&&transparency.is_none()&&color!=0&&color!=4&&
                    size>0&&size%3==0&&size<=768&&(color!=3||size/3<=1usize<<header.unwrap().4),
                    "E_FORMAT: invalid or out-of-order PLTE")?;
                palette=Some(data.to_vec());
            },
            b"tRNS"=>{
                require(!started&&transparency.is_none(),"E_FORMAT: repeated or late transparency")?;
                let color=header.unwrap().2;
                require(match color{
                    0=>size==2&&data[0]==0&&u16::from(data[1])<(1u16<<header.unwrap().4),
                    2=>size==6&&data.chunks_exact(2).all(|c|c[0]==0),
                    3=>palette.as_ref().is_some_and(|p|size>0&&size<=p.len()/3),
                    _=>false,
                },"E_FORMAT: invalid PNG transparency")?;
                transparency=Some(data.to_vec());
            },
            b"IDAT"=>{
                require(!closed,"E_FORMAT: IDAT chunks must be consecutive")?;
                require(header.unwrap().2!=3||palette.is_some(),"E_FORMAT: indexed PNG needs PLTE")?;
                started=true;idat.extend_from_slice(data);
            },
            b"IEND"=>{
                require(started&&size==0&&at+12==raw.len(),"E_FORMAT: invalid IEND or trailing bytes")?;
                ended=true;break;
            },
            _=>{
                require(kind[0].is_ascii_lowercase(),"E_UNSUPPORTED: unknown critical PNG chunk")?;
                metadata_bytes+=size;require(metadata_bytes<=MAX_METADATA_BYTES,"E_RESOURCE: PNG metadata limit")?;
                // Color-space chunks must precede PLTE as well as IDAT.
                require(!matches!(&kind,b"sRGB"|b"gAMA"|b"cHRM")||palette.is_none(),"E_FORMAT: color metadata after PLTE")?;
                meta.push(metadata(kind,data,started,&mut seen)?);
            },
        }
        at+=size+12;
    }
    require(ended,"E_TRUNCATED: PNG did not reach IEND")?;
    let(width,height,color,channels,depth)=header.ok_or("E_FORMAT: missing IHDR")?;
    let stride=(width as usize*channels*depth as usize).div_ceil(8);
    let filter_stride=(channels*depth as usize).div_ceil(8);
    let expected=(stride+1)*height as usize;
    // One sentinel byte detects a valid zlib stream that overproduces. No
    // attacker-controlled inflation can allocate beyond the admitted extent.
    let mut filtered=vec![0;expected+1];let mut stream=Decompress::new(true);
    let status=stream.decompress(&idat,&mut filtered,FlushDecompress::Finish)
        .map_err(|_|"E_FORMAT: invalid PNG zlib stream")?;
    require(status==Status::StreamEnd&&stream.total_in()==idat.len() as u64&&stream.total_out()==expected as u64,
        "E_FORMAT: PNG zlib extent, end marker or trailing compressed bytes")?;
    check(cancel)?;
    let mut previous=vec![0u8;stride];let mut row=vec![0u8;stride];
    let mut rgba=Vec::with_capacity(width as usize*height as usize*4);
    for scanline in filtered[..expected].chunks_exact(stride+1){
        check(cancel)?;let filter=scanline[0];require(filter<=4,"E_FORMAT: invalid PNG row filter")?;
        for i in 0..stride{
            let a=if i>=filter_stride{row[i-filter_stride]}else{0};let b=previous[i];
            let c=if i>=filter_stride{previous[i-filter_stride]}else{0};
            let predictor=match filter{0=>0,1=>a,2=>b,3=>((a as u16+b as u16)/2)as u8,_=>paeth(a,b,c)};
            row[i]=scanline[i+1].wrapping_add(predictor);
        }
        for x in 0..width as usize{
            let sample=if depth<8{
                let bit=x*depth as usize;
                (row[bit/8]>>(8-depth as usize-bit%8))&((1u8<<depth)-1)
            }else{row[x*channels]};
            let single=[sample];
            let p=if depth<8{single.as_slice()}else{&row[x*channels..(x+1)*channels]};
            match color{
                0=>{let alpha=if transparency.as_ref().is_some_and(|t|t[1]==sample){0}else{255};
                    let value=(u16::from(sample)*255/((1u16<<depth)-1))as u8;rgba.extend([value,value,value,alpha]);},
                2=>{let alpha=if transparency.as_ref().is_some_and(|t|[t[1],t[3],t[5]]==p){0}else{255};rgba.extend([p[0],p[1],p[2],alpha]);},
                3=>{let palette=palette.as_ref().unwrap();let index=p[0] as usize;
                    require(index<palette.len()/3,"E_FORMAT: PNG palette index out of range")?;
                    rgba.extend_from_slice(&palette[index*3..index*3+3]);
                    rgba.push(transparency.as_ref().and_then(|t|t.get(index)).copied().unwrap_or(255));},
                4=>rgba.extend([p[0],p[0],p[0],p[1]]),
                6=>rgba.extend_from_slice(p),_=>unreachable!(),
            }
        }
        std::mem::swap(&mut row,&mut previous);
    }
    Ok(Image{width,height,rgba,source_color_type:color,source_bit_depth:depth,metadata:meta})
}

fn paeth(a:u8,b:u8,c:u8)->u8{
    let p=a as i32+b as i32-c as i32;
    let(pa,pb,pc)=((p-a as i32).abs(),(p-b as i32).abs(),(p-c as i32).abs());
    if pa<=pb&&pa<=pc{a}else if pb<=pc{b}else{c}
}
fn chunk(output:&mut Vec<u8>,kind:&[u8;4],data:&[u8]){
    output.extend_from_slice(&(data.len()as u32).to_be_bytes());
    let start=output.len();output.extend_from_slice(kind);output.extend_from_slice(data);
    output.extend_from_slice(&crc32fast::hash(&output[start..]).to_be_bytes());
}
pub fn encode(image:&Image,cancel:&AtomicBool)->Result<Vec<u8>>{
    check(cancel)?;
    require(image.rgba.len()==extent(image.width,image.height)?*4,"E_TYPE: RGBA extent mismatch")?;
    require(image.metadata.len()<=MAX_CHUNKS-3,"E_RESOURCE: PNG metadata chunk limit")?;
    let mut seen=Vec::new();let mut size=0;
    for m in &image.metadata{
        size+=m.data.len();require(size<=MAX_METADATA_BYTES,"E_RESOURCE: PNG metadata limit")?;
        metadata(m.kind,&m.data,m.after_idat,&mut seen)?;
    }
    let mut output=SIGNATURE.to_vec();let mut header=Vec::new();
    header.extend_from_slice(&image.width.to_be_bytes());header.extend_from_slice(&image.height.to_be_bytes());
    header.extend_from_slice(&[8,6,0,0,0]);chunk(&mut output,b"IHDR",&header);
    for m in image.metadata.iter().filter(|m|!m.after_idat){chunk(&mut output,&m.kind,&m.data);}
    let mut compressor=ZlibEncoder::new(Vec::new(),Compression::default());
    for row in image.rgba.chunks_exact(image.width as usize*4){
        check(cancel)?;
        compressor.write_all(&[0]).and_then(|_|compressor.write_all(row)).map_err(|_|"E_INTERNAL: PNG compression failed")?;
    }
    let compressed=compressor.finish().map_err(|_|"E_INTERNAL: PNG compression failed")?;
    require(image.metadata.len()+compressed.len().div_ceil(32_768)+2<=MAX_CHUNKS,"E_RESOURCE: PNG encoded chunk limit")?;
    for data in compressed.chunks(32_768){check(cancel)?;chunk(&mut output,b"IDAT",data);}
    for m in image.metadata.iter().filter(|m|m.after_idat){chunk(&mut output,&m.kind,&m.data);}
    chunk(&mut output,b"IEND",&[]);
    require(output.len()<=MAX_FILE_BYTES,"E_RESOURCE: PNG encoded file limit")?;
    check(cancel)?;Ok(output)
}
