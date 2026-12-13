//! Independent DSP vectors and stream-accounting evidence, not ASR evidence.
use control_intelligence::voice::resample::{RationalResampler,ResampleConfig};
use std::sync::atomic::{AtomicBool,Ordering};

fn tone(rate:u32,frequency:f64,count:usize)->Vec<f32>{
    (0..count).map(|i|(0.6*(2.0*std::f64::consts::PI*frequency*i as f64/rate as f64).sin())as f32).collect()
}
fn run(source_rate:u32,target_rate:u32,pcm:&[f32],chunk:usize)->(Vec<f32>,u64,control_intelligence::voice::resample::ResampleStats){
    let mut resampler=RationalResampler::new(ResampleConfig{source_rate,target_rate,..Default::default()}).unwrap();
    let stop=AtomicBool::new(false);let mut out=Vec::new();let mut first=None;
    for (index,values)in pcm.chunks(chunk).enumerate(){
        let b=resampler.push_f32((index*chunk)as u64,values,&stop).unwrap();
        if !b.samples.is_empty(){let origin=*first.get_or_insert(b.first_target_sample);
            assert_eq!(b.first_target_sample,origin+out.len()as u64);out.extend(b.samples);}
        assert!(resampler.pending_source_samples()<=resampler.maximum_pending_source_samples());
    }
    let stats=resampler.finish(false).unwrap();assert_eq!(resampler.pending_source_samples(),0);
    (out,first.unwrap_or(0),stats)
}
fn rms(values:&[f32])->f64{(values.iter().map(|x|(*x as f64).powi(2)).sum::<f64>()/values.len()as f64).sqrt()}

#[test]
fn chunking_cannot_change_exact_rational_sample_clock_or_waveform(){
    for source_rate in [44_100,48_000] {
        let input=tone(source_rate,1234.0,source_rate as usize);
        let single=run(source_rate,16_000,&input,1);
        let uneven=run(source_rate,16_000,&input,257);
        let large=run(source_rate,16_000,&input,8192);
        assert_eq!(single,uneven);assert_eq!(single,large);
        assert_eq!(single.2.accepted_source_samples,source_rate as u64);
        assert_eq!(single.2.emitted_target_samples,single.0.len()as u64);
        assert_eq!(single.2.omitted_start_target_samples+single.2.emitted_target_samples+single.2.omitted_tail_target_samples,16_000);
    }
}

#[test]
fn independently_calculated_blackman_sinc_impulse_reference(){
    // 70-decimal mpmath reference for R=16, cutoff=0.15 cycles/source sample.
    // Impulse at source24; target centers 18,21,24,27,30 use distances 6,3,0,-3,-6.
    let expected=[-0.01730250346093988,0.028410592191535564,0.30005245528605295,
        0.028410592191535564,-0.01730250346093988];
    let mut pcm=vec![0.0;64];pcm[24]=1.0;
    let mut r=RationalResampler::new(ResampleConfig{half_taps:16,..Default::default()}).unwrap();
    let b=r.push_f32(0,&pcm,&AtomicBool::new(false)).unwrap();assert_eq!(b.first_target_sample,6);
    for (actual,expected)in b.samples.iter().zip(expected){assert!((*actual as f64-expected).abs()<2e-8);}
}

#[test]
fn dc_passband_and_global_phase_are_preserved(){
    for source_rate in [44_100,48_000] {
        let dc=run(source_rate,16_000,&vec![0.25;source_rate as usize/4],113);
        assert!(dc.0.iter().all(|x|(*x-0.25).abs()<2e-7));
        for frequency in [1000.0,3000.0,5000.0]{
            let (out,first,_)=run(source_rate,16_000,&tone(source_rate,frequency,source_rate as usize/2),997);
            let expected:Vec<f32>=(0..out.len()).map(|i|(0.6*(2.0*std::f64::consts::PI*frequency*(first+i as u64)as f64/16000.0).sin())as f32).collect();
            let error:Vec<_>=out.iter().zip(&expected).map(|(a,b)|a-b).collect();
            assert!(rms(&error)<0.0015,"{source_rate}->{frequency}: phase/passband error {}",rms(&error));
            assert!((rms(&out)/rms(&expected)-1.0).abs()<0.005);
        }
    }
}

#[test]
fn out_of_band_tones_are_rejected_instead_of_aliasing_into_speech_band(){
    for source_rate in [44_100,48_000] {for frequency in [10_000.0,12_000.0,18_000.0]{
        let input=tone(source_rate,frequency,source_rate as usize/2);
        let (output,_,_)=run(source_rate,16_000,&input,919);
        let attenuation_db=20.0*(rms(&output)/rms(&input)).log10();
        assert!(attenuation_db< -65.0,"{source_rate}Hz input {frequency}Hz attenuation {attenuation_db}dB");
    }}
}

#[test]
fn gaps_discard_old_filter_support_without_padding_or_leaking_audio(){
    let mut r=RationalResampler::new(ResampleConfig::default()).unwrap();let stop=AtomicBool::new(false);
    let a=r.push_f32(0,&tone(48_000,1000.0,1000),&stop).unwrap();
    let b=r.push_f32(2000,&vec![0.0;1000],&stop).unwrap();
    let gap=b.gap.unwrap();assert_eq!(gap.expected_source_sample,1000);assert_eq!(gap.actual_source_sample,2000);
    assert!(gap.discarded_history_samples>0);assert!(b.samples.iter().all(|x|*x==0.0));
    assert!(b.first_target_sample>a.first_target_sample+a.samples.len()as u64);
    let stats=r.finish(false).unwrap();assert_eq!(stats.accepted_source_samples,2000);assert_eq!(stats.missing_source_samples,1000);
    assert_eq!(stats.expected_source_sample,3000);assert_eq!(stats.emitted_target_samples,(a.samples.len()+b.samples.len())as u64);
    assert_eq!(stats.omitted_start_target_samples,64);assert_eq!(stats.omitted_tail_target_samples,64);
}

#[test]
fn empty_short_and_truncated_streams_do_not_invent_filter_context(){
    let stop=AtomicBool::new(false);let mut empty=RationalResampler::new(ResampleConfig::default()).unwrap();
    assert!(empty.push_i16(0,&[],&stop).unwrap().samples.is_empty());
    let stats=empty.finish(false).unwrap();assert_eq!(stats.accepted_source_samples,0);assert_eq!(stats.emitted_target_samples,0);
    let mut short=RationalResampler::new(ResampleConfig::default()).unwrap();
    assert!(short.push_i16(0,&[100;100],&stop).unwrap().samples.is_empty());
    let stats=short.finish(true).unwrap();assert!(stats.truncated);assert_eq!(stats.accepted_source_samples,100);
    assert_eq!(stats.omitted_start_target_samples+stats.omitted_tail_target_samples,34);
    assert_eq!(stats.emitted_target_samples,0);assert_eq!(short.pending_source_samples(),0);
    assert!(short.push_i16(100,&[0],&stop).unwrap_err().starts_with("E_AUDIO_CLOSED"));
}

#[test]
fn rejected_frames_and_output_bounds_do_not_consume_source(){
    let stop=AtomicBool::new(false);
    let mut r=RationalResampler::new(ResampleConfig{source_rate:8000,target_rate:48000,half_taps:16,maximum_output_samples:10,..Default::default()}).unwrap();
    let original=r.stats();assert!(r.push_f32(0,&[0.0;64],&stop).unwrap_err().starts_with("E_AUDIO_LIMIT"));assert_eq!(r.stats(),original);
    assert!(r.push_f32(0,&[0.0,f32::NAN],&stop).unwrap_err().starts_with("E_AUDIO_SAMPLE"));assert_eq!(r.stats(),original);
    r.push_f32(0,&[0.0;32],&stop).unwrap();let current=r.stats();
    assert!(r.push_f32(32,&[0.0;2],&stop).unwrap_err().starts_with("E_AUDIO_LIMIT"));assert_eq!(r.stats(),current);
    assert_eq!(r.push_f32(32,&[0.0],&stop).unwrap().samples.len(),6);
    assert!(r.push_f32(31,&[0.0],&stop).unwrap_err().starts_with("E_AUDIO_CLOCK"));
    assert!(r.push_f32(u64::MAX-4,&[0.0;1],&stop).unwrap_err().starts_with("E_AUDIO_CLOCK"));
}

#[test]
fn stereo_downmix_same_rate_is_exact_and_keeps_no_history(){
    let mut r=RationalResampler::new(ResampleConfig{source_rate:16000,target_rate:16000,channels:2,..Default::default()}).unwrap();
    let stop=AtomicBool::new(false);let start=r.stats();assert!(r.push_i16(0,&[1,2,3],&stop).is_err());assert_eq!(r.stats(),start);
    let b=r.push_i16(0,&[32767,-32768,16384,16384,-1000,1000],&stop).unwrap();
    assert_eq!(b.samples,vec![-1.0/65536.0,0.5,0.0]);assert_eq!(b.first_target_sample,0);
    assert_eq!(r.delay_source_samples(),0);assert_eq!(r.pending_source_samples(),0);
    let s=r.finish(false).unwrap();assert_eq!(s.accepted_source_samples,3);assert_eq!(s.emitted_target_samples,3);
    assert_eq!(s.omitted_start_target_samples,0);assert_eq!(s.omitted_tail_target_samples,0);
}

#[test]
fn cancelled_stream_is_terminal_and_reopening_has_a_clean_filter(){
    let stop=AtomicBool::new(false);let mut r=RationalResampler::new(ResampleConfig::default()).unwrap();
    r.push_i16(0,&[1000;300],&stop).unwrap();assert!(r.pending_source_samples()>0);
    stop.store(true,Ordering::Release);assert!(r.push_i16(300,&[1000;300],&stop).unwrap_err().starts_with("E_CANCELLED"));
    assert_eq!(r.pending_source_samples(),0);stop.store(false,Ordering::Release);
    assert!(r.push_i16(300,&[0;300],&stop).unwrap_err().starts_with("E_CANCELLED"));
    let mut fresh=RationalResampler::new(ResampleConfig::default()).unwrap();
    assert!(fresh.push_i16(0,&[0;300],&stop).unwrap().samples.iter().all(|x|*x==0.0));
}

#[test]
fn phase_cache_memory_and_filter_bounds_are_admitted_explicitly(){
    let r=RationalResampler::new(ResampleConfig{source_rate:44100,..Default::default()}).unwrap();assert_eq!(r.phase_count(),160);
    assert_eq!(r.delay_source_samples(),96);assert_eq!(r.cutoff_hz(),7200.0);
    assert!(RationalResampler::new(ResampleConfig{source_rate:44117,..Default::default()}).is_err());
    assert!(RationalResampler::new(ResampleConfig{half_taps:15,..Default::default()}).is_err());
    assert!(RationalResampler::new(ResampleConfig{half_taps:513,..Default::default()}).is_err());
}
