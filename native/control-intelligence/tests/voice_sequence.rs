//! Original oscillator fixtures exercise sequence learning and boundaries only.
//! No human speech, pretrained intelligence, external alignment or ASR acceptance.
use control_intelligence::voice::{self,scorer,sequence::{self,Artifact,Evidence,Recording}};
use serde_json::{json,Value};
fn vocab()->Vec<String>{vec!["".into(),"a".into(),"b".into()]}
fn pcm(text:&str)->Vec<i16>{
    let mut out=vec![0;320*4];for ch in text.chars(){let hz=if ch=='a'{480.0}else{1200.0};
        out.extend((0..320*5).map(|i|(7000.0*(i as f64*hz*std::f64::consts::TAU/16000.0).sin())as i16));out.extend(vec![0;320*3]);}
    out.extend(vec![0;320*4]);out
}
fn row(text:&str,id:&str)->Recording{let samples=pcm(text);let hash=scorer::pcm_sha256(&samples);
    Recording{evidence:Evidence{id:id.into(),source_root:format!("authored-sequence:{id}"),source_sha256:hash.clone(),pcm_sha256:hash,
        transcript_sha256:scorer::sha256(text.as_bytes()),speaker_id:format!("synthetic:{id}"),source_group:format!("original:{id}"),
        permission_id:"authored-test-fixture-not-human-evidence".into(),permitted_use:"fit".into(),kind:"synthetic_engineering".into(),
        start_sample:0,end_sample:samples.len()as u64,label_kind:"utterance_text".into()},pcm:samples,transcript:text.into()}}
fn fit_once()->Artifact{sequence::fit(None,"en",vocab(),row("aba","fit-a"),1,0.003).unwrap().0}
fn binding(a:&Artifact)->Value{let text=a.json().unwrap();json!({"artifactSha256":scorer::sha256(text.as_bytes()),"artifactJson":text,"purpose":"development_evaluation"})}
fn call(q:Value)->Value{voice::execute(&q,true).unwrap()}
#[test]fn real_utterance_objective_fits_without_any_frame_alignment(){
    let(mut model,first)=sequence::fit(None,"en",vocab(),row("aba","fit-a"),1,0.003).unwrap();
    let initial=first["lossBeforeEachUpdate"][0].as_f64().unwrap();
    for _ in 0..5{model=sequence::fit(Some(model),"en",vocab(),row("aba","fit-a"),16,0.003).unwrap().0;}
    assert!(model.last_loss<initial*0.25,"loss {} did not fall from {}",model.last_loss,initial);
    assert_eq!(model.evidence.len(),1);assert_eq!(model.updates,81);
    assert_eq!(first["alignmentPosterior"]["uniformFrameLabelsUsed"],false);
    assert_eq!(first["alignmentPosterior"]["goldTimingAvailable"],false);
    assert!(first["alignmentPosterior"]["maximumPosteriorMassResidual"].as_f64().unwrap()<1e-8);
    let encoded=binding(&model);let parsed=scorer::Binding{artifact_json:encoded["artifactJson"].as_str().unwrap().into(),
        artifact_sha256:encoded["artifactSha256"].as_str().unwrap().into(),purpose:"development_evaluation".into()};
    Artifact::from_binding(&parsed).unwrap();
}
#[test]fn evidence_replay_must_be_exact_and_fit_evaluation_sources_stay_separate(){
    let model=fit_once();let mut changed=row("aba","fit-a");changed.evidence.permission_id="changed-claim".into();
    assert!(sequence::fit(Some(model.clone()),"en",vocab(),changed,1,0.003).unwrap_err().contains("changed"));
    let mut duplicate=row("aba","fit-a");duplicate.evidence.id="different-id".into();
    assert!(sequence::fit(Some(model.clone()),"en",vocab(),duplicate,1,0.003).is_err());
    let mut e=row("bab","held-b").evidence;e.permitted_use="evaluation".into();model.ensure_independent(&e).unwrap();
    e.source_group=model.evidence[0].source_group.clone();assert!(model.ensure_independent(&e).is_err());
    let mut forbidden=row("aba","refused");forbidden.evidence.permitted_use="evaluation".into();
    assert!(sequence::fit(None,"en",vocab(),forbidden,1,0.003).is_err());
}
#[test]fn score_clock_and_artifact_admission_refuse_substitution(){
    let model=fit_once();let b=binding(&model);
    for q in [json!({"operation":"voice.open","language":"fr","recognitionCandidate":b}),
        json!({"operation":"voice.open","language":"en","frameMs":10,"recognitionCandidate":b}),
        json!({"operation":"voice.open","language":"en","sampleRate":48000,"targetSampleRate":16000,"recognitionCandidate":b})]{
        assert!(voice::execute(&q,true).is_err());}
    let mut forged=b.clone();forged["artifactSha256"]=json!("0".repeat(64));
    assert!(voice::execute(&json!({"operation":"voice.open","language":"en","recognitionCandidate":forged}),true).is_err());
    forged=b;forged["purpose"]=json!("production");
    assert!(voice::execute(&json!({"operation":"voice.open","language":"en","recognitionCandidate":forged}),true).is_err());
}
#[test]fn complete_silent_subframe_is_explicit_but_active_and_truncated_tails_refuse(){
    let mut silent=row("ab","silence-tail");silent.pcm.extend(vec![0;47]);silent.evidence.end_sample+=47;
    silent.evidence.pcm_sha256=scorer::pcm_sha256(&silent.pcm);
    let(model,receipt)=sequence::fit(None,"en",vocab(),silent,1,0.003).unwrap();
    assert_eq!(receipt["verifiedSilentTailSamples"],47);
    let mut active=row("ab","active-tail");active.pcm.extend(vec![6000;47]);active.evidence.end_sample+=47;
    active.evidence.pcm_sha256=scorer::pcm_sha256(&active.pcm);
    assert!(sequence::fit(None,"en",vocab(),active,1,0.003).unwrap_err().contains("TAIL"));
    for (tail,truncated,reason) in [(vec![0;47],false,None),(vec![6000;47],false,Some("unsupported_unscored_tail")),
        (vec![0;47],true,Some("truncated_input"))]{
        let opened=call(json!({"operation":"voice.open","language":"en","recognitionCandidate":binding(&model)}));
        let handle=opened["handle"].as_u64().unwrap();let epoch=opened["epoch"].as_u64().unwrap();
        let mut samples=pcm("ba");samples.extend(tail);
        call(json!({"operation":"voice.input","handle":handle,"epoch":epoch,"firstSample":0,"pcm":samples}));
        let out=call(json!({"operation":"voice.finish","handle":handle,"epoch":epoch,"truncated":truncated}));
        assert_eq!(out["recognitionAcquired"],false);assert!(out["transcript"].is_null());
        if let Some(reason)=reason{assert_eq!(out["recognitionCandidate"]["abstention"],reason);}
        else{assert_eq!(out["recognitionCandidate"]["verifiedSilentTailSamples"],47);}
        call(json!({"operation":"voice.close","handle":handle,"epoch":epoch}));
    }
}
#[test]fn repeated_targets_require_real_blank_frames_and_silence_never_becomes_speech(){
    assert!(sequence::ctc_loss_gradient(&vec![vec![0.0;3];2],&[1,1]).is_err());
    let(loss,_,proof)=sequence::ctc_loss_gradient(&vec![vec![0.0;3];3],&[1,1]).unwrap();
    assert!((loss-3.0*3.0_f64.ln()).abs()<1e-10);assert_eq!(proof["legalMinimumFrames"],3);
    let a=fit_once();let opened=call(json!({"operation":"voice.open","language":"en","recognitionCandidate":binding(&a)}));
    let(h,e)=(opened["handle"].as_u64().unwrap(),opened["epoch"].as_u64().unwrap());
    call(json!({"operation":"voice.input","handle":h,"epoch":e,"firstSample":0,"pcm":vec![0;320*10]}));
    let out=call(json!({"operation":"voice.finish","handle":h,"epoch":e}));
    assert_eq!(out["recognitionCandidate"]["abstention"],"no_acoustic_activity");
    call(json!({"operation":"voice.close","handle":h,"epoch":e}));
}
