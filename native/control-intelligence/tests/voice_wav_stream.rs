use control_intelligence::voice::{wav_stream::*,recognition::decode_pcm16_wav};
use std::sync::atomic::{AtomicBool,Ordering};

// Independently authored RIFF/PCM vector: mono 8kHz, five signed 16-bit samples.
const REFERENCE:&[u8]=&[
    82,73,70,70,46,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,
    1,0,1,0,64,31,0,0,128,62,0,0,2,0,16,0,100,97,116,97,10,0,0,0,
    0,128,255,255,0,0,1,0,255,127,
];
const VALUES:[i16;5]=[-32768,-1,0,1,32767];
fn read(bytes:&[u8],chunk:usize)->Result<(Vec<i16>,WavReadReceipt),String>{
    let mut r=WavPcm16Reader::new(WavReadLimits::default())?;let mut out=Vec::new();let stop=AtomicBool::new(false);
    for (index,part)in bytes.chunks(chunk).enumerate(){
        let b=r.push((index*chunk)as u64,part,&stop)?;
        if !b.interleaved.is_empty(){assert_eq!(b.first_frame,out.len()as u64/b.format.unwrap().channels as u64);}
        out.extend(b.interleaved);assert!(r.pending_bytes()<=40);
    }
    let receipt=r.finish()?;assert_eq!(r.stats().emitted_frames,receipt.frames);Ok((out,receipt))
}
fn encode(format:Pcm16Format,values:&[i16],chunk_frames:usize)->Vec<u8>{
    let mut w=WavPcm16Writer::new(format,(values.len()/format.channels as usize)as u64,chunk_frames).unwrap();
    let mut bytes=w.header().to_vec();let stop=AtomicBool::new(false);let mut first=0;
    for part in values.chunks(chunk_frames*format.channels as usize){
        bytes.extend(w.push_i16(first,part,&stop).unwrap());first+=part.len()as u64/format.channels as u64;
    }
    let receipt=w.finish().unwrap();assert_eq!(receipt.encoded_bytes,bytes.len()as u64);bytes
}
fn riff(chunks:&[(&[u8;4],Vec<u8>)])->Vec<u8>{
    let mut body=b"WAVE".to_vec();
    for (id,payload)in chunks{body.extend_from_slice(*id);body.extend_from_slice(&(payload.len()as u32).to_le_bytes());
        body.extend_from_slice(payload);if payload.len()%2!=0{body.push(0xdd);}}
    let mut out=b"RIFF".to_vec();out.extend_from_slice(&(body.len()as u32).to_le_bytes());out.extend(body);out
}

#[test]
fn encoder_matches_independent_pcm_reference_and_reader_handles_every_split(){
    let encoded=encode(Pcm16Format::new(8000,1).unwrap(),&VALUES,2);assert_eq!(encoded,REFERENCE);
    for chunk in 1..=REFERENCE.len(){let (pcm,r)=read(REFERENCE,chunk).unwrap();assert_eq!(pcm,VALUES);
        assert_eq!(r.frames,5);assert_eq!(r.format.sample_rate,8000);assert!(r.complete);}
    let old=decode_pcm16_wav(&encoded,5).unwrap();assert_eq!(old.interleaved,VALUES);
}

#[test]
fn extensible_pcm_guid_and_channel_layout_roundtrip_exactly(){
    for (channels,mask)in [(1,0),(1,4),(2,0),(2,3)] {
        let format=Pcm16Format::extensible(48000,channels,mask).unwrap();
        let samples:Vec<_>=(0..128*channels as usize).map(|i|(i as i16-120)*64).collect();
        let encoded=encode(format,&samples,7);assert_eq!(&encoded[20..22],&0xfffeu16.to_le_bytes());
        assert_eq!(&encoded[44..60],&[1,0,0,0,0,0,16,0,128,0,0,170,0,56,155,113]);
        for chunk in [1,3,17,257]{let(pcm,receipt)=read(&encoded,chunk).unwrap();assert_eq!(pcm,samples);assert_eq!(receipt.format,format);}
    }
}

#[test]
fn known_recording_stream_matches_existing_decoder_without_text_hints(){
    let original=include_bytes!("fixtures/voice/en-us-hello-16000.wav");
    let known=decode_pcm16_wav(original,16000).unwrap();let(pcm,receipt)=read(original,13).unwrap();
    assert_eq!(pcm,known.interleaved);assert_eq!(receipt.frames,known.frames()as u64);
    assert_eq!(receipt.format.sample_rate,known.sample_rate);assert_eq!(receipt.format.channels,known.channels);
    let encoded=encode(receipt.format,&pcm,113);assert_eq!(decode_pcm16_wav(&encoded,16000).unwrap(),known);
}

#[test]
fn metadata_is_skipped_with_odd_padding_and_constant_pending_storage(){
    let format=REFERENCE[20..36].to_vec();let data=REFERENCE[44..].to_vec();
    let source=riff(&[(b"JUNK",vec![7;100_001]),(b"fmt ",format),(b"LIST",vec![1,2,3]),(b"data",data),(b"JUNK",vec![])]);
    let(pcm,receipt)=read(&source,997).unwrap();assert_eq!(pcm,VALUES);assert_eq!(receipt.bytes,source.len()as u64);
    let mut bounded=WavPcm16Reader::new(WavReadLimits{maximum_metadata_bytes:100,..Default::default()}).unwrap();
    assert!(bounded.push(0,&source[..32],&AtomicBool::new(false)).unwrap_err().starts_with("E_AUDIO_LIMIT"));
}

#[test]
fn every_truncated_prefix_fails_finalization_and_incomplete_pcm_is_not_emitted(){
    for length in 0..REFERENCE.len(){assert!(read(&REFERENCE[..length],7).is_err(),"prefix {length} unexpectedly complete");}
    let mut r=WavPcm16Reader::new(WavReadLimits::default()).unwrap();let stop=AtomicBool::new(false);
    let prefix=r.push(0,&REFERENCE[..45],&stop).unwrap();assert!(prefix.interleaved.is_empty());assert_eq!(r.pending_bytes(),1);
    assert!(r.finish().unwrap_err().starts_with("E_AUDIO_TRUNCATED"));assert_eq!(r.pending_bytes(),0);assert!(r.stats().failed);
    assert!(r.push(45,&REFERENCE[45..],&stop).unwrap_err().starts_with("E_AUDIO_CLOSED"));
}

#[test]
fn unsupported_versions_codecs_extension_fields_and_clock_mismatches_fail_closed(){
    for signature in [b"RF64",b"BW64",b"RIFX"]{let mut b=REFERENCE.to_vec();b[..4].copy_from_slice(signature);
        assert!(read(&b,5).unwrap_err().starts_with("E_AUDIO_VERSION"));}
    for (offset,bytes)in [(20,3u16.to_le_bytes()),(32,4u16.to_le_bytes()),(34,8u16.to_le_bytes())]{
        let mut b=REFERENCE.to_vec();b[offset..offset+2].copy_from_slice(&bytes);assert!(read(&b,5).is_err());
    }
    let extended=encode(Pcm16Format::extensible(16000,1,4).unwrap(),&VALUES,5);
    for offset in [36,38,40,44,59]{let mut b=extended.clone();b[offset]^=1;assert!(read(&b,7).is_err(),"extensible field {offset}");}
    let mut changed_rate=REFERENCE.to_vec();changed_rate[28]^=1;assert!(read(&changed_rate,3).is_err());
}

#[test]
fn duplicate_order_padding_and_trailing_extent_errors_cannot_finalize(){
    let f=REFERENCE[20..36].to_vec();let d=REFERENCE[44..].to_vec();
    for source in [riff(&[(b"data",d.clone()),(b"fmt ",f.clone())]),
        riff(&[(b"fmt ",f.clone()),(b"fmt ",f.clone()),(b"data",d.clone())]),
        riff(&[(b"fmt ",f.clone()),(b"data",d.clone()),(b"data",vec![])]),
        riff(&[(b"fmt ",f),(b"data",vec![0,0,0])])]{assert!(read(&source,5).is_err());}
    let mut extra=REFERENCE.to_vec();extra.push(0);assert!(read(&extra,extra.len()).is_err());
    let mut missing_pad=riff(&[(b"fmt ",REFERENCE[20..36].to_vec()),(b"data",d),(b"JUNK",vec![1,2,3])]);
    missing_pad.pop();let n=(missing_pad.len()-8)as u32;missing_pad[4..8].copy_from_slice(&n.to_le_bytes());
    assert!(read(&missing_pad,3).is_err());
}

#[test]
fn transport_rejections_are_atomic_but_malformed_containers_are_terminal(){
    let mut r=WavPcm16Reader::new(WavReadLimits{maximum_chunk_bytes:16,..Default::default()}).unwrap();let stop=AtomicBool::new(false);
    let original=r.stats();assert!(r.push(1,&[1],&stop).unwrap_err().starts_with("E_AUDIO_CLOCK"));assert_eq!(r.stats(),original);
    assert!(r.push(0,REFERENCE,&stop).unwrap_err().starts_with("E_AUDIO_LIMIT"));assert_eq!(r.stats(),original);
    r.push(0,&REFERENCE[..12],&stop).unwrap();let current=r.stats();assert!(r.push(11,&[0],&stop).is_err());assert_eq!(r.stats(),current);
    let mut broken=[0u8;8];broken[..4].copy_from_slice(b"data");broken[4..].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(r.push(12,&broken,&stop).is_err());assert!(r.stats().failed);
    assert!(r.push(20,&[],&stop).unwrap_err().starts_with("E_AUDIO_CLOSED"));
}

#[test]
fn stopping_discards_half_sample_and_writer_cannot_resume_after_cancel(){
    let stop=AtomicBool::new(false);let mut r=WavPcm16Reader::new(WavReadLimits::default()).unwrap();
    r.push(0,&REFERENCE[..45],&stop).unwrap();assert_eq!(r.pending_bytes(),1);
    stop.store(true,Ordering::Release);assert!(r.push(45,&[],&stop).unwrap_err().starts_with("E_CANCELLED"));assert_eq!(r.pending_bytes(),0);
    stop.store(false,Ordering::Release);assert!(r.push(45,&REFERENCE[45..],&stop).unwrap_err().starts_with("E_CANCELLED"));
    let mut w=WavPcm16Writer::new(Pcm16Format::new(8000,1).unwrap(),5,5).unwrap();
    w.push_i16(0,&VALUES[..2],&stop).unwrap();w.cancel();assert!(w.push_i16(2,&VALUES[2..],&stop).unwrap_err().starts_with("E_CANCELLED"));
    assert!(w.finish().unwrap_err().starts_with("E_CANCELLED"));assert_eq!(w.encoded_frames(),2);
    assert_eq!(read(REFERENCE,1).unwrap().0,VALUES);
}

#[test]
fn writer_frame_bounds_empty_audio_and_finalize_require_exact_extent(){
    let stop=AtomicBool::new(false);let mut w=WavPcm16Writer::new(Pcm16Format::new(8000,2).unwrap(),2,1).unwrap();
    assert!(w.push_i16(0,&[1],&stop).is_err());assert!(w.push_i16(0,&[1,2,3,4],&stop).is_err());assert_eq!(w.encoded_frames(),0);
    assert!(w.finish().is_err());w.push_i16(0,&[1,2],&stop).unwrap();assert!(w.push_i16(0,&[3,4],&stop).is_err());
    w.push_i16(1,&[3,4],&stop).unwrap();assert!(w.push_i16(2,&[5,6],&stop).is_err());assert!(w.finish().unwrap().complete);
    assert!(w.push_i16(2,&[],&stop).unwrap_err().starts_with("E_AUDIO_CLOSED"));
    let empty=encode(Pcm16Format::new(16000,1).unwrap(),&[],1);let(pcm,receipt)=read(&empty,1).unwrap();
    assert!(pcm.is_empty());assert_eq!(receipt.frames,0);
    assert!(WavPcm16Writer::new(Pcm16Format::new(96000,2).unwrap(),u32::MAX as u64,1).is_err());
}

#[test]
fn large_admitted_stream_header_does_not_allocate_its_declared_payload(){
    let frames=500_000_000;
    let writer=WavPcm16Writer::new(Pcm16Format::new(16000,1).unwrap(),frames,320).unwrap();
    let mut reader=WavPcm16Reader::new(WavReadLimits{maximum_frames:frames,..Default::default()}).unwrap();
    let header=reader.push(0,writer.header(),&AtomicBool::new(false)).unwrap();
    assert!(header.interleaved.is_empty());assert_eq!(reader.pending_bytes(),0);assert!(!header.reached_declared_end);
    assert_eq!(reader.stats().declared_bytes,Some(44+frames*2));
    assert!(reader.finish().unwrap_err().starts_with("E_AUDIO_TRUNCATED"));
}
