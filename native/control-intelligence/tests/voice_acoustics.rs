//! Independent mathematical/format references; never a human-speech accuracy claim.
#[path = "../src/voice/input.rs"] mod input;
#[path = "../src/voice/recognition.rs"] mod recognition;
use input::*;use recognition::*;

fn frame(hz:f64,offset:f64)->AudioFrame{
    let samples:Vec<f32>=(0..320).map(|i|(0.25*(2.0*std::f64::consts::PI*hz*i as f64/16000.0).sin()+offset)as f32).collect();
    let mut stream=PcmStream::new(InputConfig::default()).unwrap();stream.push_f32(0,&samples).unwrap().frames.remove(0)
}
fn wav(samples:&[i16],channels:u16,rate:u32)->Vec<u8>{
    let mut bytes=Vec::new();bytes.extend(b"RIFF");bytes.extend((36+samples.len()as u32*2).to_le_bytes());bytes.extend(b"WAVEfmt ");
    bytes.extend(16_u32.to_le_bytes());bytes.extend(1_u16.to_le_bytes());bytes.extend(channels.to_le_bytes());bytes.extend(rate.to_le_bytes());
    bytes.extend((rate*channels as u32*2).to_le_bytes());bytes.extend((channels*2).to_le_bytes());bytes.extend(16_u16.to_le_bytes());
    bytes.extend(b"data");bytes.extend((samples.len()as u32*2).to_le_bytes());for x in samples{bytes.extend(x.to_le_bytes());}bytes
}
#[test]fn known_tones_have_correct_frequency_energy_and_distinct_features(){
    let frontend=SpectralFrontend::new(SpectralConfig::default()).unwrap();
    for hz in[250.0,1000.0,2000.0,5000.0]{
        let out=frontend.extract(&frame(hz,0.0)).unwrap();
        assert!((out.dominant_hz-hz).abs()<=31.25);assert!((out.power.iter().sum::<f64>()-0.25_f64.powi(2)/2.0).abs()<0.0001);
        assert_eq!(out.fft_size,512);assert_eq!(out.log_mel.len(),24);assert!(out.spectral_flatness<0.01);
    }
    let low=frontend.extract(&frame(250.0,0.0)).unwrap();let high=frontend.extract(&frame(5000.0,0.0)).unwrap();
    let max_band=|f:&AcousticFeatures|f.log_mel.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1)).unwrap().0;
    assert!(max_band(&low)<max_band(&high));
}
#[test]fn dc_offset_does_not_change_spectrum(){
    let frontend=SpectralFrontend::new(SpectralConfig::default()).unwrap();
    let base=frontend.extract(&frame(1000.0,0.0)).unwrap();let offset=frontend.extract(&frame(1000.0,0.5)).unwrap();
    assert_eq!(base.dominant_hz,offset.dominant_hz);
    for(a,b)in base.power.iter().zip(&offset.power){assert!((a-b).abs()<1e-8);}
}
#[test]fn silence_has_no_frequency_or_energy_and_no_nonfinite_values(){
    let frontend=SpectralFrontend::new(SpectralConfig::default()).unwrap();let out=frontend.extract(&frame(0.0,0.0)).unwrap();
    assert!(out.power.iter().all(|p|*p==0.0));assert_eq!(out.dominant_hz,0.0);assert_eq!(out.spectral_flatness,0.0);
    assert!(out.log_mel.iter().all(|p|p.is_finite()&&(*p-1e-20_f64.ln()).abs()<1e-12));
}
#[test]fn partial_or_nonfinite_or_misclocked_frames_are_rejected(){
    let frontend=SpectralFrontend::new(SpectralConfig::default()).unwrap();
    let mut f=frame(200.0,0.0);f.complete=false;assert!(frontend.extract(&f).is_err());
    f.complete=true;f.end_sample=400;assert!(frontend.extract(&f).is_err());
    f.end_sample=320;f.samples[200]=f32::INFINITY;assert!(frontend.extract(&f).is_err());
}
#[test]fn impossible_spectral_resolution_and_invalid_config_fail(){
    assert!(SpectralFrontend::new(SpectralConfig{frame_samples:16,mel_bands:128,..SpectralConfig::default()}).is_err());
    for cfg in[SpectralConfig{high_hz:9000.0,..SpectralConfig::default()},SpectralConfig{low_hz:f64::NAN,..SpectralConfig::default()},
        SpectralConfig{frame_samples:usize::MAX,..SpectralConfig::default()},SpectralConfig{mel_bands:0,..SpectralConfig::default()}]{
        assert!(SpectralFrontend::new(cfg).is_err());
    }
}
#[test]fn pcm_wave_decode_preserves_signed_samples_channels_and_clock(){
    let source=[i16::MIN,-100,0,100,i16::MAX,12345];let bytes=wav(&source,2,44100);
    let out=decode_pcm16_wav(&bytes,source.len()).unwrap();assert_eq!(out.interleaved,source);assert_eq!(out.channels,2);
    assert_eq!(out.sample_rate,44100);assert_eq!(out.frames(),3);
}
#[test]fn empty_pcm_wave_is_real_empty_input(){
    let out=decode_pcm16_wav(&wav(&[],1,16000),1).unwrap();assert_eq!(out.frames(),0);
    let mut stream=PcmStream::new(InputConfig::default()).unwrap();assert!(stream.push_i16(0,&out.interleaved).unwrap().frames.is_empty());
}
#[test]fn wav_truncation_and_sample_limits_are_explicit(){
    let bytes=wav(&[1,2,3],1,16000);assert!(decode_pcm16_wav(&bytes,2).is_err());
    for count in[0,4,11,12,20,43,bytes.len()-1]{assert!(decode_pcm16_wav(&bytes[..count],10).is_err());}
    let mut shorter=bytes.clone();shorter[4..8].copy_from_slice(&36_u32.to_le_bytes());assert!(decode_pcm16_wav(&shorter,10).is_err());
}
#[test]fn wav_float_compressed_and_bad_alignment_do_not_become_pcm(){
    for offset in[20,32,34]{let mut bytes=wav(&[1,2],1,16000);bytes[offset]=7;assert!(decode_pcm16_wav(&bytes,10).is_err());}
    let mut odd=wav(&[1,2,3],2,16000);assert!(decode_pcm16_wav(&odd,10).is_err());
    odd[22..24].copy_from_slice(&0_u16.to_le_bytes());assert!(decode_pcm16_wav(&odd,10).is_err());
}
#[test]fn metadata_chunks_are_skipped_with_correct_padding(){
    let original=wav(&[1,-2,3],1,16000);let mut bytes=original[..12].to_vec();
    bytes.extend(b"JUNK");bytes.extend(3_u32.to_le_bytes());bytes.extend([1,2,3,0]);bytes.extend(&original[12..]);
    let length=bytes.len()as u32-8;bytes[4..8].copy_from_slice(&length.to_le_bytes());
    assert_eq!(decode_pcm16_wav(&bytes,10).unwrap().interleaved,vec![1,-2,3]);
}
#[test]fn duplicate_payload_and_format_chunks_are_rejected(){
    let original=wav(&[1,2],1,16000);
    for chunk in[original[12..36].to_vec(),original[36..].to_vec()]{
        let mut bytes=original.clone();bytes.extend(chunk);let length=bytes.len()as u32-8;bytes[4..8].copy_from_slice(&length.to_le_bytes());
        assert!(decode_pcm16_wav(&bytes,10).is_err());
    }
}
#[test]fn recorded_pcm_enters_same_stream_and_spectrum_as_live_chunks(){
    let samples:Vec<i16>=(0..1600).map(|i|(5000.0*(2.0*std::f64::consts::PI*500.0*i as f64/16000.0).sin())as i16).collect();
    let recording=decode_pcm16_wav(&wav(&samples,1,16000),1600).unwrap();
    let mut stream=PcmStream::new(InputConfig::default()).unwrap();let frontend=SpectralFrontend::new(SpectralConfig::default()).unwrap();
    let mut count=0;for(pos,chunk)in recording.interleaved.chunks(137).enumerate(){
        for f in stream.push_i16((pos*137)as u64,chunk).unwrap().frames{
            assert_eq!(frontend.extract(&f).unwrap().dominant_hz,500.0);count+=1;
        }
    }assert_eq!(count,5);assert!(stream.finish(false).unwrap().frames.is_empty());
}
