//! Engineering signals only. These tests establish score production and exact
//! admission/clock behavior, never human ASR or acquired speech competence.
use control_intelligence::voice::{self, scorer::*};
use serde_json::{json, Value};

fn signals(symbols:&[usize])->Vec<i16>{
    symbols.iter().enumerate().flat_map(|(frame,symbol)|(0..320).map(move|i| {
        if *symbol==0 {0} else {
            let frequency=match symbol{1=>500.0,2=>1500.0,3=>3000.0,_=>7000.0};
            let phase=(frame*320+i)as f64*frequency*std::f64::consts::TAU/16000.0;
            (phase.sin()*8000.0)as i16
        }
    })).collect()
}
fn fit_recording()->FitRecording{
    let labels=vec![0,0,1,1,1,0,0,2,2,2,0,0,3,3,3,0,0];
    let pcm=signals(&labels);let transcript="abé".to_owned();
    FitRecording{evidence:Evidence{id:"engineering-fit-1".into(),source_root:"authored-tone-fit".into(),
        source_sha256:sha256(b"original engineering signal specification"),pcm_sha256:pcm_sha256(&pcm),
        transcript_sha256:sha256(transcript.as_bytes()),alignment_sha256:sha256(&serde_json::to_vec(&labels).unwrap()),
        speaker_id:"synthetic-oscillator-fit".into(),source_group:"engineering-fit".into(),
        permission_id:"campaign-engineering-only".into(),permitted_use:"fit".into(),kind:"synthetic_engineering".into(),
        start_sample:0,end_sample:pcm.len()as u64},pcm,labels,transcript}
}
fn model()->Artifact{fit(None,"en",vec!["".into(),"a".into(),"b".into(),"é".into()],fit_recording()).unwrap()}
fn binding(model:&Artifact)->Value{let text=model.json().unwrap();json!({"artifactSha256":sha256(text.as_bytes()),
    "artifactJson":text,"purpose":"development_evaluation"})}
fn open(model:&Artifact)->Value{voice::execute(&json!({"operation":"voice.open","sampleRate":16000,
    "channels":1,"language":"en","recognitionCandidate":binding(model)}),true).unwrap()}
fn call(id:&Value,op:&str,mut q:Value)->Result<Value,String>{q["operation"]=json!(op);q["handle"]=id["handle"].clone();q["epoch"]=id["epoch"].clone();voice::execute(&q,true)}

#[test] fn pcm_to_new_symbol_order_through_real_session_without_text(){
    let model=model();let id=open(&model);
    let pcm=signals(&[0,0,3,3,3,0,0,2,2,2,0,0,1,1,1,0,0]);
    for (i,chunk) in pcm.chunks(173).enumerate(){call(&id,"voice.input",json!({"firstSample":i*173,"pcm":chunk})).unwrap();}
    let result=call(&id,"voice.finish",json!({})).unwrap();
    assert_eq!(result["recognitionCandidate"]["finalHypothesis"],"éba");
    assert_eq!(result["recognitionCandidate"]["observedFrames"],17);
    assert_eq!(result["recognitionCandidate"]["spans"][0]["startSample"],640);
    assert_eq!(result["recognitionCandidate"]["evidenceKind"],"synthetic_engineering");
    assert_eq!(result["recognitionAcquired"],false);assert!(result["transcript"].is_null());
    call(&id,"voice.close",json!({})).unwrap();
}
#[test] fn artifact_and_contract_hashes_are_enforced(){
    let mut m=model();let text=m.json().unwrap();
    assert!(Artifact::from_json(&text,&"0".repeat(64)).unwrap_err().contains("HASH"));
    m.frontend["hopSamples"]=json!(160);m.frontend_sha256=sha256(&serde_json::to_vec(&m.frontend).unwrap());
    let text=m.json().unwrap();assert!(Artifact::from_json(&text,&sha256(text.as_bytes())).unwrap_err().contains("PROFILE"));
    let mut m=model();m.vocabulary.swap(1,2);assert!(m.validate().unwrap_err().contains("HASH"));
}
#[test] fn phone_inventory_and_unaligned_text_are_not_unicode_ctc_evidence(){
    assert!(fit(None,"en",vec!["".into(),"AH".into(),"b".into(),"é".into()],fit_recording()).unwrap_err().contains("VOCABULARY"));
    let mut row=fit_recording();row.transcript="wrong".into();row.evidence.transcript_sha256=sha256(b"wrong");
    assert!(fit(None,"en",model().vocabulary,row).unwrap_err().contains("ALIGNMENT"));
}
#[test] fn refused_without_fit_authority_and_actual_byte_alignment(){
    let mut row=fit_recording();row.evidence.permitted_use="input_verification".into();
    assert!(fit(None,"en",model().vocabulary,row).unwrap_err().contains("EVIDENCE"));
    let mut row=fit_recording();row.pcm[700]+=1;
    assert!(fit(None,"en",model().vocabulary,row).unwrap_err().contains("HASH"));
}
#[test] fn incremental_fit_refuses_replayed_or_overlapping_sources(){
    assert!(fit(Some(model()),"en",model().vocabulary,fit_recording()).unwrap_err().contains("EVIDENCE"));
}
#[test] fn evaluation_partitions_require_different_originals_sources_and_speakers(){
    let m=model();let mut e=fit_recording().evidence;e.permitted_use="evaluation".into();
    assert!(m.ensure_independent(&e).unwrap_err().contains("LEAKAGE"));
    e.source_sha256=sha256(b"fresh original");e.pcm_sha256=sha256(b"fresh pcm");e.source_root="independent-source".into();e.source_group="independent-group".into();
    assert!(m.ensure_independent(&e).unwrap_err().contains("LEAKAGE"));
    e.speaker_id="independent-oscillator".into();assert!(m.ensure_independent(&e).is_ok());
}
#[test] fn normal_dispatch_and_unqualified_enablement_are_rejected(){
    let q=json!({"operation":"voice.open","sampleRate":16000,"language":"en","recognitionCandidate":binding(&model())});
    assert!(voice::execute(&q,false).unwrap_err().contains("PERMISSION"));
    let mut q=q;q["recognitionCandidate"]["purpose"]=json!("production");
    assert!(voice::execute(&q,true).unwrap_err().contains("UNQUALIFIED"));
}
#[test] fn wrong_language_frame_clock_resampling_and_unknown_fields_refuse(){
    for (key,value) in [("language",json!("fr")),("sampleRate",json!(44100)),("frameMs",json!(10)),("channels",json!(2))]{
        let mut q=json!({"operation":"voice.open","sampleRate":16000,"channels":1,"language":"en","recognitionCandidate":binding(&model())});
        q[key]=value;assert!(voice::execute(&q,true).is_err(),"{key}");
    }
    let mut b=binding(&model());b["suppliedTranscript"]=json!("hello");
    assert!(voice::execute(&json!({"operation":"voice.open","language":"en","recognitionCandidate":b}),true).is_err());
}
#[test] fn silence_gap_truncation_and_stop_never_yield_final_candidate(){
    for mode in ["silence","gap","truncated","partial","stop"] {
        let id=open(&model());let mut pcm=if mode=="silence"{vec![0;320*4]}else{signals(&[1,1,1,0,0])};
        if mode=="partial"{pcm.push(100);}
        call(&id,"voice.input",json!({"firstSample":if mode=="gap"{320}else{0},"pcm":pcm})).unwrap();
        let result=if mode=="stop"{call(&id,"voice.stop",json!({})).unwrap()}else{
            call(&id,"voice.finish",json!({"truncated":mode=="truncated"})).unwrap()};
        assert!(result["recognitionCandidate"]["finalHypothesis"].is_null(),"{mode}");
        assert!(result["transcript"].is_null());call(&id,"voice.close",json!({})).unwrap();
    }
}
#[test] fn ambiguous_scores_abstain_without_inserting_silence(){
    let mut m=model();m.statistics[2]=m.statistics[1].clone();
    let id=open(&m);call(&id,"voice.input",json!({"firstSample":0,"pcm":signals(&[1,1,1])})).unwrap();
    let result=call(&id,"voice.finish",json!({})).unwrap();
    assert!(result["recognitionCandidate"]["finalHypothesis"].is_null());
    assert_eq!(result["recognitionCandidate"]["uncertainFrames"],3);
    call(&id,"voice.close",json!({})).unwrap();
}
#[test] fn default_native_session_still_has_no_model_or_transcript(){
    let id=voice::execute(&json!({"operation":"voice.open","language":"en"}),true).unwrap();
    assert_eq!(id["scoringAvailable"],false);assert_eq!(id["recognitionAcquired"],false);
    call(&id,"voice.close",json!({})).unwrap();
}
