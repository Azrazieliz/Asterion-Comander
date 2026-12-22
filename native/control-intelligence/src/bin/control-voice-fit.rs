//! Offline native temporal speech acquisition. This operator only produces
//! unaccepted candidate checkpoints. It never opens a microphone, downloads
//! recordings, installs trust, reads evaluation audio, signs an acceptance
//! record or activates recognition.
use control_intelligence::voice::{scorer::{self,sha256},temporal::{self,Spec,Trainer},
    temporal_artifact::{self,read_bounded},temporal_evidence::{TemporalEvidence,TemporalRecording},
    wav_stream::{WavPcm16Reader,WavReadLimits}};
use serde::Deserialize;
use serde_json::json;
use std::{collections::{BTreeMap,BTreeSet},env,fs,path::{Path,PathBuf},sync::atomic::AtomicBool};

const MAX_PLAN:usize=64*1024*1024;
type Result<T>=std::result::Result<T,String>;
fn hash(value:&str)->bool{value.len()==64&&value.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn pinned(path:&Path,pin:&str,max:usize)->Result<Vec<u8>>{
    if !hash(pin){return Err("E_CTC_PLAN: exact artifact pin required".into());}
    let bytes=read_bounded(path,max)?;
    if sha256(&bytes)!=pin{return Err("E_CTC_PLAN: input digest changed".into());}Ok(bytes)
}
fn parse<T:for<'de>Deserialize<'de>>(bytes:&[u8])->Result<T>{
    serde_json::from_slice(bytes).map_err(|e|format!("E_CTC_PLAN: {e}"))
}
#[derive(Clone,Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
struct FitRow{audio_file:PathBuf,transcript_file:PathBuf,evidence:TemporalEvidence}
#[derive(Clone,serde::Serialize,Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
struct Excluded{
    partition:String,id:String,source_sha256:String,pcm_sha256:String,source_pcm_sha256:String,
    speaker_id:String,source_group:String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
struct Permission{permission_id:String,source_root:String,source_sha256:String,permitted_use:String}
#[derive(Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
struct Permissions{schema:String,authorized_sources:Vec<Permission>}
#[derive(Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
struct Plan{
    schema:String,permission_manifest_sha256:String,spec:Spec,fit:Vec<FitRow>,excluded:Vec<Excluded>,
    learning_rate:f64,batch_size:usize,epochs:u64,
}
fn identity(value:&TemporalEvidence)->Result<String>{Ok(sha256(&serde_json::to_vec(value).map_err(|e|e.to_string())?))}
fn allowed_path(base:&Path,relative:&Path)->Result<PathBuf>{
    if relative.is_absolute()||relative.components().any(|c|!matches!(c,std::path::Component::Normal(_))){
        return Err("E_CTC_PLAN: recording file must be a relative path below the plan directory".into());
    }
    let path=base.join(relative).canonicalize().map_err(|e|e.to_string())?;
    if !path.starts_with(base){return Err("E_CTC_PLAN: recording escaped its source directory".into());}Ok(path)
}
#[derive(Default)]
struct Identities{ids:BTreeSet<String>,sources:BTreeSet<String>,pcm:BTreeSet<String>,
    speakers:BTreeSet<String>,works:BTreeSet<String>}
impl Identities{
    fn contains(&self,id:&str,source:&str,pcm:&str,source_pcm:&str,speaker:&str,work:&str)->bool{
        self.ids.contains(id)||self.sources.contains(source)||self.pcm.contains(pcm)||
            self.pcm.contains(source_pcm)||self.speakers.contains(speaker)||self.works.contains(work)
    }
    fn add(&mut self,id:&str,source:&str,pcm:&str,source_pcm:&str,speaker:&str,work:&str){
        self.ids.insert(id.into());self.sources.insert(source.into());self.pcm.insert(pcm.into());self.pcm.insert(source_pcm.into());
        self.speakers.insert(speaker.into());self.works.insert(work.into());
    }
}
impl Plan{
    fn validate(&self,permissions:&Permissions)->Result<()> {
        self.spec.validate()?;
        if self.schema!="asterion.control.temporal-fit-plan/1"||permissions.schema!="asterion.control.acoustic-permissions/1"||
            self.spec.confidence_gate.is_some()||self.fit.is_empty()||self.fit.len()>temporal::MAX_EVIDENCE||self.epochs==0||
            self.batch_size==0||self.batch_size>temporal::MAX_BATCH||
            !self.learning_rate.is_finite()||!(0.00001..=0.03).contains(&self.learning_rate){
            return Err("E_CTC_PLAN: bounded native fit profile, explicit plan and separate permission manifest required".into());
        }
        let mut allowed=BTreeSet::new();
        for p in &permissions.authorized_sources{
            if p.permission_id.is_empty()||p.source_root.is_empty()||!hash(&p.source_sha256)||p.permitted_use!="fit"{
                return Err("E_CTC_PERMISSION: exact source and fit permission metadata required".into());
            }
            allowed.insert((p.permission_id.as_str(),p.source_root.as_str(),p.source_sha256.as_str()));
        }
        let mut held=BTreeMap::<String,Identities>::new();
        for e in &self.excluded {
            if !matches!(e.partition.as_str(),"calibration"|"evaluation")||e.id.is_empty()||
                e.speaker_id.is_empty()||e.source_group.is_empty()||
                ![&e.source_sha256,&e.pcm_sha256,&e.source_pcm_sha256].into_iter().all(|p|hash(p)){
                return Err("E_CTC_SPLIT: exact independent held-out identities required".into());
            }
            for (partition,seen) in &held{
                if partition==&e.partition&&(seen.ids.contains(&e.id)||seen.sources.contains(&e.source_sha256)||
                    seen.pcm.contains(&e.pcm_sha256)||seen.pcm.contains(&e.source_pcm_sha256)){
                    return Err("E_CTC_SPLIT: duplicate held-out recording".into());
                }
                if partition!=&e.partition&&seen.contains(&e.id,&e.source_sha256,&e.pcm_sha256,&e.source_pcm_sha256,&e.speaker_id,&e.source_group){
                    return Err("E_CTC_SPLIT: calibration and evaluation intersect".into());
                }
            }
            held.entry(e.partition.clone()).or_default().add(&e.id,&e.source_sha256,&e.pcm_sha256,&e.source_pcm_sha256,&e.speaker_id,&e.source_group);
        }
        if held.len()!=2{return Err("E_CTC_SPLIT: separately sealed calibration and evaluation partitions required".into());}
        let mut fit=Identities::default();
        for row in &self.fit{
            row.evidence.validate(self.spec.audio_profile)?;
            let e=row.evidence.analysis();let raw=row.evidence.source_pcm_sha256();
            // The production fitting operator accepts actual human recording
            // metadata only. Synthetic engine fixtures cannot qualify a voice.
            if e.kind!="human"||
                !allowed.contains(&(e.permission_id.as_str(),e.source_root.as_str(),e.source_sha256.as_str())){
                return Err("E_CTC_PERMISSION: fit-only human recording and matching permission required".into());
            }
            if held.values().any(|p|p.contains(&e.id,&e.source_sha256,&e.pcm_sha256,raw,&e.speaker_id,&e.source_group)){
                return Err("E_CTC_SPLIT: fit recording overlaps held-out source, PCM, speaker or work".into());
            }
            if fit.ids.contains(&e.id)||fit.sources.contains(&e.source_sha256)||fit.pcm.contains(&e.pcm_sha256)||fit.pcm.contains(raw){
                return Err("E_CTC_SPLIT: duplicate fit recording".into());
            }
            fit.add(&e.id,&e.source_sha256,&e.pcm_sha256,raw,&e.speaker_id,&e.source_group);
        }
        for batch in self.fit.chunks(self.batch_size){
            let mut frames=0u64;
            for row in batch{
                let e=row.evidence.analysis();
                frames=frames.checked_add((e.end_sample-e.start_sample).div_ceil(320)).ok_or("E_RESOURCE: batch extent overflow")?;
            }
            if frames>temporal::MAX_BATCH_FRAMES as u64{return Err("E_RESOURCE: plan batch exceeds the native frame admission; reduce batchSize".into());}
        }
        self.visits_total()?;Ok(())
    }
    fn visits_total(&self)->Result<u64>{(self.fit.len() as u64).checked_mul(self.epochs).ok_or("E_RESOURCE: plan visit clock overflow".into())}
    fn cursor(&self,visits:u64)->Result<(usize,u64)>{
        let n=self.fit.len()as u64;
        if n==0||visits>self.visits_total()?{return Err("E_CTC_RESUME: impossible visit cursor".into());}
        let epoch=visits/n;let at=visits%n;
        if at%self.batch_size as u64!=0{return Err("E_CTC_RESUME: cursor is not a committed batch boundary".into());}
        let updates=epoch.checked_mul(n.div_ceil(self.batch_size as u64))
            .and_then(|u|u.checked_add(at.div_ceil(self.batch_size as u64))).ok_or("E_RESOURCE: plan update clock overflow")?;
        Ok((at as usize,updates))
    }
    fn validate_resume(&self,trainer:&Trainer,plan_pin:&str,exclusion_pin:&str)->Result<()>{
        if trainer.plan_sha256!=plan_pin||trainer.exclusions_sha256!=exclusion_pin||trainer.model.spec!=self.spec||
            trainer.plan_start_updates!=0||trainer.plan_start_visits!=0||trainer.updates!=self.cursor(trainer.visits)?.1{
            return Err("E_CTC_RESUME: changed fit plan, model, evaluator or cursor".into());
        }
        let reached=(trainer.visits.min(self.fit.len()as u64))as usize;
        if trainer.evidence.len()!=reached{return Err("E_CTC_RESUME: evidence cursor mismatch".into());}
        for row in &self.fit[..reached]{
            let retained=trainer.evidence.get(&row.evidence.analysis().id).ok_or("E_CTC_RESUME: retained evidence missing")?;
            if identity(retained)?!=identity(&row.evidence)?{return Err("E_CTC_RESUME: retained evidence identity changed".into());}
        }
        Ok(())
    }
    fn load_record(&self,base:&Path,row:&FitRow)->Result<TemporalRecording>{
        // Read exact original PCM16 WAVE bytes and reference transcript. No
        // trust in a caller-supplied decoded PCM vector or implicit conversion.
        let profile=self.spec.audio_profile;let e=row.evidence.analysis();
        let limits=WavReadLimits{maximum_frames:profile.max_source_frames(),
            maximum_chunk_bytes:65_536,maximum_metadata_bytes:1<<20,maximum_chunks:4096};
        let max=profile.max_scalar_samples().checked_mul(2).and_then(|v|v.checked_add(limits.maximum_metadata_bytes as usize))
            .ok_or("E_RESOURCE: fit audio extent overflow")?;
        let audio=allowed_path(base,&row.audio_file)?;
        let bytes=pinned(&audio,&e.source_sha256,max)?;
        let mut reader=WavPcm16Reader::new(limits)?;let stop=AtomicBool::new(false);
        let mut pcm=Vec::new();let mut offset=0u64;
        for chunk in bytes.chunks(65_536){
            let batch=reader.push(offset,chunk,&stop)?;
            pcm.extend(batch.interleaved);offset+=chunk.len()as u64;
        }
        let receipt=reader.finish()?;
        if !receipt.complete||receipt.format.sample_rate!=profile.source_rate()||receipt.format.channels!=profile.channels()||
            receipt.frames!=pcm.len()as u64/profile.channels()as u64||
            scorer::pcm_sha256(&pcm)!=row.evidence.source_pcm_sha256(){
            return Err("E_CTC_EVIDENCE: original WAVE profile, sample extent or decoded PCM differs".into());
        }
        let transcript_file=allowed_path(base,&row.transcript_file)?;
        let transcript_bytes=pinned(&transcript_file,&e.transcript_sha256,temporal::MAX_FRAMES*4)?;
        let transcript=String::from_utf8(transcript_bytes).map_err(|_|"E_CTC_EVIDENCE: reference transcript must be exact UTF-8")?;
        if transcript.is_empty(){return Err("E_CTC_EVIDENCE: empty reference transcript".into());}
        Ok(TemporalRecording{evidence:row.evidence.clone(),pcm,transcript})
    }

}
fn run(plan_path:&Path,permission_path:&Path,output:&Path,batches:u64,resume:Option<(&Path,&str)>)->Result<()>{
    if batches==0{return Err("E_CTC_PLAN: positive renewable batch grant required".into());}
    let plan_bytes=read_bounded(plan_path,MAX_PLAN)?;let plan_pin=sha256(&plan_bytes);
    let plan:Plan=parse(&plan_bytes)?;
    let permissions:Permissions=parse(&pinned(permission_path,&plan.permission_manifest_sha256,MAX_PLAN)?)?;
    plan.validate(&permissions)?;
    let exclusion_pin=sha256(&serde_json::to_vec(&plan.excluded).map_err(|e|e.to_string())?);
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
    for _ in 0..batches{
        if trainer.visits==total{break;}
        let (start,_)=plan.cursor(trainer.visits)?;
        let end=(start+plan.batch_size).min(plan.fit.len());
        let mut recordings=Vec::with_capacity(end-start);
        for row in &plan.fit[start..end]{recordings.push(plan.load_record(&base,row)?);}
        let report=trainer.fit_source_batch(recordings,plan.learning_rate)?;
        // Preserve incomplete manifest-last directories after interruption,
        // never overwrite a previous optimizer or recover by guessing.
        let nonce=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map_err(|e|e.to_string())?.as_nanos();
        let path=output.join(format!("checkpoint-{:012}-{}-{nonce}",trainer.updates,std::process::id()));
        let receipt=json!({"schema":"asterion.control.temporal-fit-batch/1","training":report,
            "permissionMetadataMatched":true,"sourceRightsIndependentlyVerified":false,
            "recognitionAcquired":false,"independentQualification":false});
        let saved=temporal_artifact::save(&path,&trainer,parent,&receipt)?;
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
    let args=env::args().skip(1).collect::<Vec<_>>();
    // The operator owns the source directory, permissions artifact and
    // checkpoint destination; no ordinary Chat/voice request exposes paths.
    let result=if args.len()==4||args.len()==6{
        match args[3].parse::<u64>(){
            Ok(batches)=>run(Path::new(&args[0]),Path::new(&args[1]),Path::new(&args[2]),batches,
                (args.len()==6).then(||(Path::new(&args[4]),args[5].as_str()))),
            Err(_)=>Err("E_CTC_PLAN: invalid renewable batch grant".into()),
        }
    }else{Err("usage: control-voice-fit PLAN.json PERMISSIONS.json OUTPUT_DIR BATCHES [RESUME_DIR MANIFEST_SHA256]".into())};
    if let Err(error)=result{eprintln!("{}",json!({"state":"blocked","error":error,"recognitionAcquired":false}));std::process::exit(1);}
}

#[cfg(test)]
mod tests{
    use super::*;
    use control_intelligence::voice::{sequence::Evidence,source_profile::Profile,wav_stream::{Pcm16Format,WavPcm16Writer}};
    fn spec()->Spec{
        Spec{language:"en".into(),vocabulary:vec!["".into(),"a".into(),"b".into()],hidden:16,seed:1,
            beam_width:4,maximum_tokens:64,minimum_sequence_margin:1.0,audio_profile:Profile::Original16k,confidence_gate:None}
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
