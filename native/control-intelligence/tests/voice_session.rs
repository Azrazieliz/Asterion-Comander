//! Executes the exact native JSON boundary used by the host/JNI controller.
//! Synthetic signal vectors are intentionally NOT speech-recognition evidence.
use control_intelligence::{dispatch, invoke_voice_host_json};
use serde_json::{json, Value};

fn host(q:Value)->Result<Value,String>{
    let result:Value=serde_json::from_str(&invoke_voice_host_json(&q.to_string())).unwrap();
    if result["ok"]==true{Ok(result["result"].clone())}else{Err(result["error"].as_str().unwrap().into())}
}
fn open(language:&str)->Value{host(json!({"operation":"voice.open","language":language})).unwrap()}
fn request(s:&Value,op:&str)->Value{json!({"operation":op,"handle":s["handle"],"epoch":s["epoch"]})}
fn close(s:&Value){host(request(s,"voice.close")).unwrap();}

#[test]
fn voice_authority_is_separate_from_request_flags_and_continuations(){
    let inspect=dispatch(json!({"operation":"voice.inspect"})).unwrap();
    assert_eq!(inspect["recognitionAcquired"],false);
    assert!(dispatch(json!({"operation":"voice.open","trustedHost":true})).unwrap_err().starts_with("E_PERMISSION"));
    assert!(control_intelligence::dispatch_host(json!({"operation":"voice.open"})).is_err());
    assert!(host(json!({"operation":"foundation.evaluate","source":"7*6"})).unwrap_err().starts_with("E_PERMISSION"));
}

#[test]
fn actual_pcm_silence_empty_and_activity_do_not_invent_transcripts(){
    for (pcm,frames) in [(vec![],0),(vec![0i16;960],3),(vec![4000i16,-4000].repeat(480),3)]{
        let s=open("en");let mut q=request(&s,"voice.input");q["firstSample"]=json!(0);q["pcm"]=json!(pcm);
        let out=host(q).unwrap();assert_eq!(out["transcript"],Value::Null);
        assert_eq!(out["audio"]["frames"].as_array().unwrap().len(),frames);
        let ended=host(request(&s,"voice.finish")).unwrap();assert_eq!(ended["transcript"],Value::Null);
        assert_eq!(ended["recognitionAcquired"],false);close(&s);
    }
}

#[test]
fn failed_pcm_admission_does_not_consume_the_stream_clock(){
    let s=open("fr");let mut q=request(&s,"voice.input");q["firstSample"]=json!(0);q["pcm"]=json!([123,65536]);
    assert!(host(q.clone()).is_err());q["pcm"]=json!([0,0]);
    assert_eq!(host(q).unwrap()["input"]["acceptedSourceSamples"],2);close(&s);
}

#[test]
fn stop_is_terminal_reopen_uses_new_identity_and_old_epoch_cannot_affect_it(){
    let a=open("en");host(request(&a,"voice.stop")).unwrap();
    let mut q=request(&a,"voice.input");q["firstSample"]=json!(0);q["pcm"]=json!([1]);
    assert!(host(q).unwrap_err().starts_with("E_CANCELLED"));
    let b=open("fr");assert_ne!(a["handle"],b["handle"]);
    let mut stale=request(&b,"voice.stop");stale["epoch"]=a["epoch"].clone();
    assert!(host(stale).unwrap_err().starts_with("E_STALE"));
    assert_eq!(host(request(&b,"voice.status")).unwrap()["stopped"],false);
    close(&a);close(&b);assert!(host(request(&a,"voice.status")).is_err());
}

#[test]
fn character_voice_and_unknown_language_are_never_silently_substituted(){
    let s=open("fr");let mut q=request(&s,"voice.synthesis.start");
    q["text"]=json!("Bonjour.");q["language"]=json!("fr");q["voiceId"]=json!("character:some-identity");
    assert!(host(q.clone()).unwrap_err().starts_with("E_UNAVAILABLE"));
    q["voiceId"]=json!("asterion.experimental.formant");q["allowExperimental"]=json!(true);q["characterId"]=json!("CH1");
    assert!(host(q.clone()).unwrap_err().starts_with("E_PERMISSION"));q.as_object_mut().unwrap().remove("characterId");
    q["language"]=json!("und");assert!(host(q).unwrap_err().starts_with("E_UNAVAILABLE"));close(&s);
}

#[test]
fn synthesis_streams_bounded_chunks_and_stop_prevents_late_pcm(){
    let s=open("en");let mut q=request(&s,"voice.synthesis.start");
    q["text"]=json!("Seven plus five is twelve.");q["language"]=json!("en");
    q["voiceId"]=json!("asterion.experimental.formant");q["allowExperimental"]=json!(true);
    assert_eq!(host(q).unwrap()["characterVoice"],false);
    let mut read=request(&s,"voice.synthesis.read");read["maxSamples"]=json!(160);
    let first=host(read.clone()).unwrap();assert_eq!(first["firstSample"],0);assert_eq!(first["pcm"].as_array().unwrap().len(),160);
    let second=host(read.clone()).unwrap();assert_eq!(second["firstSample"],160);
    assert_eq!(first["playbackVerified"],false);
    host(request(&s,"voice.stop")).unwrap();assert!(host(read).unwrap_err().starts_with("E_CANCELLED"));close(&s);
}

#[test]
fn malformed_voice_json_is_contained_without_opening_a_session(){
    for input in ["no json","[]","null",r#"{"operation":"voice.input","handle":-1}"#]{
        let out:Value=serde_json::from_str(&invoke_voice_host_json(input)).unwrap();assert_eq!(out["ok"],false);
    }
}

#[test]
fn native_stop_can_cancel_a_concurrent_generator_without_waiting_for_the_utterance(){
    use std::{sync::mpsc,thread,time::{Duration,Instant}};
    let s=open("en");let mut start=request(&s,"voice.synthesis.start");
    start["text"]=json!("The total is 42. ".repeat(30));start["language"]=json!("en");
    start["voiceId"]=json!("asterion.experimental.formant");start["allowExperimental"]=json!(true);
    host(start).unwrap();
    let (ready_tx,ready_rx)=mpsc::channel();let(done_tx,done_rx)=mpsc::channel();
    let worker_session=s.clone();let worker=thread::spawn(move||{
        let mut read=request(&worker_session,"voice.synthesis.read");read["maxSamples"]=json!(320);
        let first=host(read.clone()).unwrap();assert_eq!(first["finished"],false);ready_tx.send(()).unwrap();
        loop { match host(read.clone()) {
            Ok(frame)=>assert_ne!(frame["finished"],true,"test source should be interrupted before its full duration"),
            Err(error)=>{assert!(error.starts_with("E_CANCELLED"));break;}
        }}done_tx.send(()).unwrap();
    });
    ready_rx.recv_timeout(Duration::from_secs(2)).unwrap();let at=Instant::now();
    let stopped=host(request(&s,"voice.stop")).unwrap();assert_eq!(stopped["stopped"],true);
    done_rx.recv_timeout(Duration::from_secs(2)).unwrap();worker.join().unwrap();
    assert!(at.elapsed()<Duration::from_secs(2));
    assert!(host(request(&s,"voice.synthesis.read")).unwrap_err().starts_with("E_CANCELLED"));close(&s);
}

#[test]
fn independent_public_domain_recording_is_processed_as_audio_without_text_hints(){
    use control_intelligence::voice::recognition::decode_pcm16_wav;
    let original=include_bytes!("fixtures/voice/en-us-hello-16000.wav");
    let recording=decode_pcm16_wav(original,16000).unwrap();
    let s=host(json!({"operation":"voice.open","language":"en","sampleRate":recording.sample_rate,
        "channels":recording.channels,"includeFeatures":true})).unwrap();
    let mut analyzed=0;let mut nonzero=0;
    for (index,chunk) in recording.interleaved.chunks(257).enumerate(){
        let mut q=request(&s,"voice.input");q["firstSample"]=json!(index*257);q["pcm"]=json!(chunk);
        let out=host(q).unwrap();assert!(out["transcript"].is_null());
        for frame in out["audio"]["frames"].as_array().unwrap(){
            analyzed+=1;if frame["rms"].as_f64().unwrap()>0.015 {nonzero+=1;}
            assert_eq!(frame["features"]["logMel"].as_array().unwrap().len(),24);
        }
    }
    let end=host(request(&s,"voice.finish")).unwrap();
    assert_eq!(end["input"]["acceptedSourceSamples"],recording.frames());assert!(analyzed>10&&nonzero>3);
    assert!(end["transcript"].is_null());assert_eq!(end["recognitionStatus"],"acoustic_scoring_not_acquired");close(&s);
}

#[test]
fn host_ingress_is_bounded_before_json_or_pcm_allocation(){
    let oversized=" ".repeat(1_048_577);
    let out:Value=serde_json::from_str(&invoke_voice_host_json(&oversized)).unwrap();
    assert!(out["error"].as_str().unwrap().starts_with("E_RESOURCE"));
    let deep=format!("{}0{}","[".repeat(200),"]".repeat(200));
    let out:Value=serde_json::from_str(&invoke_voice_host_json(&deep)).unwrap();assert_eq!(out["ok"],false);
    let s=open("en");let mut q=request(&s,"voice.input");q["firstSample"]=json!(0);q["pcm"]=json!(vec![0;32768]);
    assert_eq!(host(q).unwrap()["input"]["acceptedSourceSamples"],32768);close(&s);
}

#[test]
fn french_and_explicitly_undetermined_mixed_recordings_share_the_pcm_engine(){
    use control_intelligence::voice::recognition::decode_pcm16_wav;
    let french=decode_pcm16_wav(include_bytes!("fixtures/voice/fr-bonjour-16000.wav"),32000).unwrap();
    let english=decode_pcm16_wav(include_bytes!("fixtures/voice/en-us-hello-16000.wav"),16000).unwrap();
    let mut mixed=english.interleaved.clone();mixed.extend(vec![0;4800]);mixed.extend(&french.interleaved);
    for (selected,pcm) in [("fr",french.interleaved),("und",mixed)]{
        let s=open(selected);
        let mut first=0;
        for chunk in pcm.chunks(1000){
            let mut q=request(&s,"voice.input");q["firstSample"]=json!(first);q["pcm"]=json!(chunk);
            let receipt=host(q).unwrap();assert_eq!(receipt["language"],selected);
            assert!(receipt["transcript"].is_null());first+=chunk.len();
        }
        let finished=host(request(&s,"voice.finish")).unwrap();assert_eq!(finished["language"],selected);
        assert_eq!(finished["recognitionAcquired"],false);assert!(finished["transcript"].is_null());
        assert_eq!(finished["input"]["acceptedSourceSamples"],pcm.len());close(&s);
    }
}

#[test]
fn native_rate_conversion_admits_real_recording_and_keeps_source_and_analysis_clocks_separate(){
    use control_intelligence::voice::recognition::decode_pcm16_wav;
    let original=decode_pcm16_wav(include_bytes!("fixtures/voice/en-us-hello-44100.wav"),44100).unwrap();
    assert_eq!(original.sample_rate,44100);
    let s=host(json!({"operation":"voice.open","sampleRate":44100,"targetSampleRate":16000,
        "language":"en","includeFeatures":true})).unwrap();
    assert_eq!(s["inputClock"],"resampled-mono-analysis-clock");
    for (index,chunk) in original.interleaved.chunks(257).enumerate(){
        let mut q=request(&s,"voice.input");q["firstSample"]=json!(index*257);q["pcm"]=json!(chunk);
        let r=host(q).unwrap();assert_eq!(r["sourceSampleRate"],44100);assert_eq!(r["analysisSampleRate"],16000);
        assert!(r["transcript"].is_null());
    }
    let done=host(request(&s,"voice.finish")).unwrap();let converted=&done["resampling"];
    assert_eq!(converted["acceptedSourceSamples"],original.frames());
    assert_eq!(converted["emittedTargetSamples"],done["input"]["acceptedSourceSamples"]);
    assert!(converted["omittedStartTargetSamples"].as_u64().unwrap()>0);
    assert!(converted["omittedTailTargetSamples"].as_u64().unwrap()>0);
    assert_eq!(converted["zeroPadding"],false);assert_eq!(done["recognitionAcquired"],false);close(&s);
}

#[test]
fn resample_gap_without_supported_output_still_retires_activity_and_stop_clears_filter(){
    let s=host(json!({"operation":"voice.open","sampleRate":48000,"targetSampleRate":16000,"language":"en"})).unwrap();
    let signal:Vec<i16>=(0..4800).map(|i|((i as f64*2.0*std::f64::consts::PI*300.0/48000.0).sin()*12000.0)as i16).collect();
    let mut q=request(&s,"voice.input");q["firstSample"]=json!(0);q["pcm"]=json!(signal);
    assert!(host(q.clone()).unwrap()["input"]["activitySegments"].as_u64().unwrap()>0);
    q["firstSample"]=json!(9600);q["pcm"]=json!([0]);let gap=host(q).unwrap();
    assert_eq!(gap["resampleGap"]["expectedSourceSample"],4800);
    assert!(gap["audio"]["events"].as_array().unwrap().iter().any(|e|e["kind"]=="activity_ended"&&e["reason"]=="gap"));
    let ended=host(request(&s,"voice.stop")).unwrap();assert_eq!(ended["resampling"]["cancelled"],true);close(&s);
}

#[test]
fn oversized_resampled_output_is_rejected_before_source_consumption(){
    let s=host(json!({"operation":"voice.open","sampleRate":8000,"targetSampleRate":48000,"language":"en"})).unwrap();
    let mut q=request(&s,"voice.input");q["firstSample"]=json!(0);q["pcm"]=json!(vec![0;10000]);
    assert!(host(q).unwrap_err().starts_with("E_AUDIO_LIMIT"));
    assert_eq!(host(request(&s,"voice.status")).unwrap()["resampling"]["acceptedSourceSamples"],0);close(&s);
}

#[test]
fn unfamiliar_prose_requires_explicit_approximation_on_its_own_turn(){
    let s=open("en");let mut q=request(&s,"voice.synthesis.start");
    q["text"]=json!("Newly selected folder.");q["language"]=json!("en");
    q["voiceId"]=json!("asterion.experimental.formant");q["allowExperimental"]=json!(true);
    assert!(host(q.clone()).unwrap_err().starts_with("E_PRONUNCIATION_UNACQUIRED"));
    q["allowApproximatePronunciation"]=json!("true");
    assert!(host(q.clone()).unwrap_err().starts_with("E_TYPE"));
    q["allowApproximatePronunciation"]=json!(true);let result=host(q).unwrap();
    assert_eq!(result["characterVoice"],false);
    let read=request(&s,"voice.synthesis.read");let chunk=host(read).unwrap();
    assert!(!chunk["pcm"].as_array().unwrap().is_empty());close(&s);
}
