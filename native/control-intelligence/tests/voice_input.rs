//! These are PCM/activity mechanism tests. None claim speech recognition.
#[path = "../src/voice/input.rs"]
mod input;
use input::*;

fn tone(samples:usize)->Vec<i16>{(0..samples).map(|i|if i%16<8{10_000}else{-10_000}).collect()}
fn config()->InputConfig{InputConfig{start_frames:2,end_silence_frames:2,..InputConfig::default()}}

#[test] fn arbitrary_chunks_keep_exact_pcm_and_clock(){
    let source=tone(3200);let mut whole=PcmStream::new(config()).unwrap();
    let expected=whole.push_i16(0,&source).unwrap();
    let mut split=PcmStream::new(config()).unwrap();let mut frames=Vec::new();let mut events=Vec::new();
    let mut at=0;for size in [1,319,17,5,300,129,700,1,700,10000]{
        let end=(at+size).min(source.len());let out=split.push_i16(at as u64,&source[at..end]).unwrap();
        frames.extend(out.frames);events.extend(out.events);at=end;if at==source.len(){break;}
    }
    assert_eq!(frames,expected.frames);assert_eq!(events,expected.events);assert_eq!(split.stats(),whole.stats());
}
#[test] fn silence_and_dc_offset_are_not_activity(){
    for value in [0_i16,2000,-10_000,i16::MAX]{
        let mut stream=PcmStream::new(config()).unwrap();let batch=stream.push_i16(0,&vec![value;3200]).unwrap();
        assert!(batch.events.is_empty());assert!(batch.frames.iter().all(|f|!f.candidate_activity&&f.rms==0.0));
        assert!(stream.finish(false).unwrap().events.is_empty());
    }
}
#[test] fn one_transient_does_not_open_an_utterance(){
    let mut stream=PcmStream::new(config()).unwrap();assert!(stream.push_i16(0,&tone(320)).unwrap().events.is_empty());
    assert!(stream.push_i16(320,&vec![0;960]).unwrap().events.is_empty());assert_eq!(stream.stats().activity_segments,0);
}
#[test] fn onset_and_silence_report_actual_signal_extent(){
    let mut stream=PcmStream::new(config()).unwrap();let started=stream.push_i16(0,&tone(960)).unwrap();
    assert_eq!(started.events,vec![EndpointEvent::Started{start_sample:0}]);
    assert!(stream.push_i16(960,&vec![0;320]).unwrap().events.is_empty());
    assert_eq!(stream.push_i16(1280,&vec![0;320]).unwrap().events,
        vec![EndpointEvent::Ended{start_sample:0,end_sample:960,reason:EndpointReason::Silence}]);
    assert_eq!(stream.push_i16(1600,&tone(640)).unwrap().events,vec![EndpointEvent::Started{start_sample:1600}]);
}
#[test] fn gaps_end_activity_and_do_not_join_or_fill_missing_samples(){
    let mut stream=PcmStream::new(config()).unwrap();stream.push_i16(0,&tone(700)).unwrap();
    let batch=stream.push_i16(1000,&tone(320)).unwrap();
    assert_eq!(batch.events,vec![EndpointEvent::Ended{start_sample:0,end_sample:640,reason:EndpointReason::Gap},
        EndpointEvent::Gap{expected_sample:700,actual_sample:1000,discarded_samples:60}]);
    assert_eq!(batch.frames[0].start_sample,1000);assert_eq!(stream.stats().missing_source_samples,300);
    assert_eq!(stream.stats().discarded_samples,60);assert_eq!(stream.pending_samples(),0);
}
#[test] fn duplicate_chunks_and_invalid_suffixes_are_atomic(){
    let mut stream=PcmStream::new(config()).unwrap();stream.push_i16(0,&tone(100)).unwrap();let before=stream.stats();
    assert!(stream.push_i16(0,&tone(100)).is_err());
    let mut invalid=vec![0.1;320];invalid[319]=f32::NAN;assert!(stream.push_f32(100,&invalid).is_err());
    invalid[319]=1.01;assert!(stream.push_f32(100,&invalid).is_err());
    assert_eq!(stream.stats(),before);assert_eq!(stream.pending_samples(),100);
}
#[test] fn stereo_normalization_preserves_scale_and_detects_clipping(){
    let mut stream=PcmStream::new(InputConfig{channels:2,..config()}).unwrap();
    let mut stereo=Vec::new();for i in 0..320{stereo.extend(if i%2==0{[i16::MIN,0]}else{[i16::MAX,0]});}
    let batch=stream.push_i16(0,&stereo).unwrap();let f=&batch.frames[0];
    assert_eq!(f.samples[0],-0.5);assert_eq!(f.samples[1],32767.0/65536.0);assert_eq!(f.clipped_samples,320);
    assert_eq!(f.end_sample,320);assert_eq!(stream.stats().accepted_source_samples,320);
}
#[test] fn opposite_phase_stereo_is_silence_not_fabricated_activity(){
    let mut stream=PcmStream::new(InputConfig{channels:2,..config()}).unwrap();
    let interleaved:Vec<i16>=tone(640).iter().flat_map(|x|[*x,-*x]).collect();let out=stream.push_i16(0,&interleaved).unwrap();
    assert!(out.events.is_empty());assert!(out.frames.iter().all(|f|f.rms==0.0));
}
#[test] fn malformed_channel_boundary_and_oversize_chunks_do_not_advance(){
    let mut stream=PcmStream::new(InputConfig{channels:2,maximum_chunk_samples:640,..config()}).unwrap();
    assert!(stream.push_i16(0,&[1,2,3]).is_err());assert!(stream.push_i16(0,&vec![0;642]).is_err());
    assert_eq!(stream.stats(),InputStats::default());
}
#[test] fn cancellation_drops_pending_pcm_and_cannot_restart(){
    let mut stream=PcmStream::new(config()).unwrap();stream.push_i16(0,&tone(650)).unwrap();
    let out=stream.cancel();assert!(out.frames.is_empty());assert_eq!(stream.pending_samples(),0);
    assert_eq!(out.events,vec![EndpointEvent::Ended{start_sample:0,end_sample:640,reason:EndpointReason::Cancelled}]);
    assert!(stream.push_i16(650,&tone(320)).is_err());assert!(stream.finish(false).is_err());
    assert!(stream.cancel().events.is_empty());assert_eq!(stream.stats().discarded_samples,10);
    let mut replacement=PcmStream::new(config()).unwrap();assert!(replacement.push_i16(0,&tone(640)).is_ok());
}
#[test] fn finish_emits_only_real_tail_without_padding_or_false_onset(){
    let mut stream=PcmStream::new(config()).unwrap();stream.push_i16(0,&tone(330)).unwrap();let out=stream.finish(false).unwrap();
    assert_eq!(out.frames.len(),1);assert_eq!(out.frames[0].samples.len(),10);assert!(!out.frames[0].complete);
    assert!(!out.frames[0].candidate_activity);assert!(out.events.is_empty());assert!(stream.finish(false).is_err());
}
#[test] fn truncated_stream_is_not_a_complete_utterance(){
    let mut stream=PcmStream::new(config()).unwrap();stream.push_i16(0,&tone(640)).unwrap();
    assert_eq!(stream.finish(true).unwrap().events,vec![EndpointEvent::Ended{start_sample:0,end_sample:640,reason:EndpointReason::Truncated}]);
}
#[test] fn resource_endpoints_bound_continuous_activity(){
    let mut stream=PcmStream::new(InputConfig{maximum_utterance_frames:3,..config()}).unwrap();
    let out=stream.push_i16(0,&tone(320*6)).unwrap();
    assert_eq!(out.events,vec![EndpointEvent::Started{start_sample:0},
        EndpointEvent::Ended{start_sample:0,end_sample:960,reason:EndpointReason::Limit},
        EndpointEvent::Started{start_sample:960},
        EndpointEvent::Ended{start_sample:960,end_sample:1920,reason:EndpointReason::Limit}]);
}
#[test] fn empty_stream_is_empty_and_clock_overflow_is_rejected(){
    let mut stream=PcmStream::new(config()).unwrap();assert_eq!(stream.push_i16(0,&[]).unwrap(),InputBatch::default());
    assert!(stream.push_i16(1,&[]).is_err());assert!(stream.push_i16(u64::MAX,&[1]).is_err());
    assert_eq!(stream.finish(false).unwrap(),InputBatch::default());assert_eq!(stream.stats().accepted_source_samples,0);
}
#[test] fn invalid_configuration_is_rejected_before_allocation(){
    for cfg in [InputConfig{sample_rate:0,..config()},InputConfig{channels:3,..config()},
        InputConfig{frame_ms:17,..config()},InputConfig{minimum_rms:f32::NAN,..config()},
        InputConfig{start_frames:0,..config()},InputConfig{maximum_chunk_samples:usize::MAX,..config()},
        InputConfig{maximum_utterance_frames:1,..config()}]{assert!(PcmStream::new(cfg).is_err());}
}
#[test] fn integral_supported_rates_preserve_real_clock(){
    for rate in [8000,16000,22050,24000,44100,48000,96000]{
        let cfg=InputConfig{sample_rate:rate,..config()};let size=(rate/50)as usize;
        let mut stream=PcmStream::new(cfg).unwrap();assert_eq!(stream.config().sample_rate,rate);
        let out=stream.push_i16(0,&tone(size)).unwrap();assert_eq!(out.frames[0].end_sample,size as u64);
    }
}
