//! Offline native temporal speech acquisition. This operator only produces
//! unaccepted candidate checkpoints. It never opens a microphone, downloads
//! recordings, installs trust, reads evaluation audio, signs an acceptance
//! record or activates recognition.
use control_intelligence::voice::{scorer::sha256,temporal::Trainer,temporal_artifact::{self,read_bounded},offline_corpus::*};
use serde_json::json;
use std::{env,fs,path::Path};
fn run(plan_path:&Path,permission_path:&Path,output:&Path,batches:u64,resume:Option<(&Path,&str)>)->Result<()>{run_checkpointed(plan_path,permission_path,output,batches,resume,1)}
fn run_checkpointed(plan_path:&Path,permission_path:&Path,output:&Path,batches:u64,resume:Option<(&Path,&str)>,interval:u64)->Result<()>{
    require_clean_native_build()?;
    if batches==0||!(1..=256).contains(&interval){return Err("E_CTC_PLAN: positive renewable batch grant and checkpoint interval 1..256 required".into());}
    let plan_bytes=read_bounded(plan_path,MAX_PLAN)?;let plan_pin=sha256(&plan_bytes);
    let plan:Plan=parse(&plan_bytes)?;
    let permissions:Permissions=parse(&pinned(permission_path,&plan.permission_manifest_sha256,MAX_PLAN)?)?;
    plan.validate(&permissions)?;
    let exclusion_pin=plan.exclusions_pin()?;
    let base=plan_path.canonicalize().map_err(|e|e.to_string())?.parent().ok_or("E_CTC_PLAN: input directory required")?.to_owned();
    fs::create_dir_all(output).map_err(|e|e.to_string())?;
    let (mut trainer,mut parent)=if let Some((checkpoint,pin))=resume{
        let (trainer,manifest)=temporal_artifact::load(checkpoint,pin)?;
        if manifest.native_inputs_sha256!=env!("CONTROL_BUILD_INPUTS_SHA256"){
            return Err("E_CTC_RESUME: native training build changed; explicit compatible migration required".into());
        }
        plan.validate_resume(&trainer,&plan_pin,&exclusion_pin)?;
        (trainer,Some(pin.to_owned()))
    }else{(Trainer::new(plan.spec.clone(),plan_pin.clone(),exclusion_pin.clone())?,None)};
    let total=plan.visits_total()?;
    let mut since_checkpoint=0u64;let mut training_chain=String::new();
    for batch in 0..batches{
        if trainer.visits==total{break;}
        let (start,_)=plan.cursor(trainer.visits)?;
        let end=(start+plan.batch_size).min(plan.fit.len());
        let mut recordings=Vec::with_capacity(end-start);
        for row in &plan.fit[start..end]{recordings.push(plan.load_record(&base,row)?);}
        let report=trainer.fit_source_batch(recordings,plan.learning_rate)?;
        since_checkpoint+=1;
        if interval>1{
            let report_bytes=serde_json::to_vec(&report).map_err(|e|e.to_string())?;
            training_chain=sha256(&[training_chain.as_bytes(),sha256(&report_bytes).as_bytes()].concat());
        }
        // Every completed renewable grant and every final model has an exact
        // manifest-last checkpoint. Between durable save boundaries, the
        // deterministically repeatable isolated fit may advance in memory.
        if since_checkpoint<interval&&trainer.visits!=total&&batch+1!=batches{continue;}
        // Preserve incomplete manifest-last directories after interruption,
        // never overwrite a previous optimizer or recover by guessing.
        let nonce=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map_err(|e|e.to_string())?.as_nanos();
        let path=output.join(format!("checkpoint-{:012}-{}-{nonce}",trainer.updates,std::process::id()));
        let mut receipt=json!({"schema":"asterion.control.temporal-fit-batch/1","training":report,
            "permissionMetadataMatched":true,"sourceRightsIndependentlyVerified":false,
            "recognitionAcquired":false,"independentQualification":false});
        if interval>1{receipt["actualCheckpointInterval"]=json!(interval);receipt["batchesSincePreviousCheckpoint"]=json!(since_checkpoint);receipt["trainingReportChainSha256"]=json!(training_chain);}
        let saved=temporal_artifact::save(&path,&trainer,parent,&receipt)?;
        since_checkpoint=0;training_chain.clear();
        let pin=saved["manifestSha256"].as_str().ok_or("E_ACOUSTIC_FORMAT: manifest pin absent")?.to_owned();
        parent=Some(pin.clone());
        println!("{}",json!({"state":if trainer.visits==total{"candidate_fit_complete"}else{"checkpointed"},
            "checkpoint":path,"manifestSha256":pin,"updates":trainer.updates,"visits":trainer.visits,
            "planVisits":total,"recognitionAcquired":false,"independentQualification":false}));
    }
    println!("{}",json!({"state":if trainer.visits==total{"candidate_fit_complete"}else{"work_grant_exhausted"},
        "visits":trainer.visits,"planVisits":total,"manifestSha256":parent,"recognitionAcquired":false,
        "independentQualification":false,"activationAuthorized":false}));
    Ok(())
}
fn main(){
    let mut args=env::args().skip(1).collect::<Vec<_>>();
    let mut interval=Ok(1u64);if args.len()>=2&&args[args.len()-2]=="--checkpoint-interval"{interval=args.pop().unwrap().parse::<u64>();args.pop();}
    // The operator owns the source directory, permissions artifact and
    // checkpoint destination; no ordinary Chat/voice request exposes paths.
    let result=if args.len()==4||args.len()==6{
        match (args[3].parse::<u64>(),interval){
            (Ok(batches),Ok(checkpoint_interval))=>run_checkpointed(Path::new(&args[0]),Path::new(&args[1]),Path::new(&args[2]),batches,
                (args.len()==6).then(||(Path::new(&args[4]),args[5].as_str())),checkpoint_interval),
            _=>Err("E_CTC_PLAN: invalid renewable batch grant or checkpoint interval".into()),
        }
    }else{Err("usage: control-voice-fit PLAN.json PERMISSIONS.json OUTPUT_DIR BATCHES [RESUME_DIR MANIFEST_SHA256] [--checkpoint-interval 1..256]".into())};
    if let Err(error)=result{eprintln!("{}",json!({"state":"blocked","error":error,"recognitionAcquired":false}));std::process::exit(1);}
}

#[cfg(test)]
mod tests{
    use super::*;
    use control_intelligence::voice::{sequence::Evidence,source_profile::Profile,wav_stream::{Pcm16Format,WavPcm16Writer},
        temporal::Spec,temporal_evidence::TemporalEvidence,scorer};
    use std::sync::atomic::AtomicBool;
    fn spec()->Spec{
        Spec{language:"en".into(),vocabulary:vec!["".into(),"a".into(),"b".into()],hidden:16,seed:1,
            beam_width:4,maximum_tokens:64,minimum_sequence_margin:1.0,encoder_profile:control_intelligence::voice::temporal::EncoderProfile::StaticLeakV1,audio_profile:Profile::Original16k,confidence_gate:None,lexical_prior:std::collections::BTreeMap::new()}
    }
    fn evidence(id:&str,kind:&str)->Evidence{
        Evidence{id:id.into(),source_root:"owner-local-test".into(),source_sha256:"a".repeat(64),pcm_sha256:"b".repeat(64),
            transcript_sha256:"c".repeat(64),speaker_id:"fit-speaker".into(),source_group:"fit-work".into(),
            permission_id:"fixture-permission".into(),permitted_use:"fit".into(),kind:kind.into(),
            start_sample:0,end_sample:640,label_kind:"utterance_text".into()}
    }
    fn hold(partition:&str,mark:char)->Excluded{
        Excluded{partition:partition.into(),id:format!("{partition}-id"),source_sha256:mark.to_string().repeat(64),
            pcm_sha256:mark.to_string().repeat(64),source_pcm_sha256:mark.to_string().repeat(64),
            speaker_id:format!("{partition}-speaker"),source_group:format!("{partition}-work")}
    }
    fn plan(e:Evidence)->Plan{
        Plan{schema:"asterion.control.temporal-fit-plan/1".into(),permission_manifest_sha256:"f".repeat(64),
            spec:spec(),fit:vec![FitRow{audio_file:"audio.wav".into(),transcript_file:"text.txt".into(),evidence:TemporalEvidence::Original(e)}],
            excluded:vec![hold("calibration",'d'),hold("evaluation",'e')],learning_rate:0.001,batch_size:1,epochs:3}
    }
    fn permission(e:&Evidence)->Permissions{
        Permissions{schema:"asterion.control.acoustic-permissions/1".into(),authorized_sources:vec![Permission{
            permission_id:e.permission_id.clone(),source_root:e.source_root.clone(),source_sha256:e.source_sha256.clone(),permitted_use:"fit".into()}]}
    }
    #[test] fn exact_partition_and_permissions_admission(){
        // Only metadata fixtures; neither row is trained or accepted.
        let e=evidence("fit-id","human");let permissions=permission(&e);let mut p=plan(e.clone());
        p.validate(&permissions).unwrap();
        assert_eq!(p.cursor(0).unwrap(),(0,0));assert_eq!(p.cursor(3).unwrap(),(0,3));assert!(p.cursor(4).is_err());
        p.excluded[1].speaker_id=e.speaker_id.clone();
        assert!(p.validate(&permissions).unwrap_err().contains("overlaps"));
        p.excluded[1]=hold("evaluation",'e');
        p.excluded[1].source_group=p.excluded[0].source_group.clone();
        assert!(p.validate(&permissions).unwrap_err().contains("intersect"));
        p=plan(e.clone());let mut denied=permission(&e);denied.authorized_sources.clear();
        assert!(p.validate(&denied).is_err());
        let synthetic=evidence("synthetic","synthetic_engineering");let p=plan(synthetic.clone());
        assert!(p.validate(&permission(&synthetic)).is_err());
    }
    #[test] fn decoder_pins_exact_wav_and_reference_not_claimed_pcm(){
        // Deliberately synthetic sound used solely to test transport and pin
        // validation. It is rejected by production fit admission above.
        let temp=tempfile::tempdir().unwrap();
        let pcm=vec![42i16;640];let mut writer=WavPcm16Writer::new(Pcm16Format::new(16000,1).unwrap(),640,640).unwrap();
        let mut bytes=writer.header().to_vec();
        bytes.extend(writer.push_i16(0,&pcm,&AtomicBool::new(false)).unwrap());
        assert!(writer.finish().unwrap().complete);
        fs::write(temp.path().join("audio.wav"),&bytes).unwrap();
        fs::write(temp.path().join("text.txt"),b"a").unwrap();
        let mut e=evidence("synthetic-loader","synthetic_engineering");
        e.source_sha256=sha256(&bytes);e.pcm_sha256=scorer::pcm_sha256(&pcm);e.transcript_sha256=sha256(b"a");
        let p=plan(e);
        let recording=p.load_record(temp.path(),&p.fit[0]).unwrap();
        assert_eq!(recording.pcm,pcm);assert_eq!(recording.transcript,"a");
        fs::write(temp.path().join("text.txt"),b"b").unwrap();
        assert!(p.load_record(temp.path(),&p.fit[0]).is_err());
        assert!(allowed_path(temp.path(),Path::new("../private.wav")).is_err());
    }
}
