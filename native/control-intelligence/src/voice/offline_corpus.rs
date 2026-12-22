//! Shared offline acoustic source admission. No paths or training requests
//! are reachable from ordinary JNI voice ingress.
use super::{scorer::{self,sha256},temporal::{self,Spec,Trainer},temporal_artifact::read_bounded,
    temporal_evidence::{TemporalEvidence,TemporalRecording},source_profile::Profile,
    wav_stream::{WavPcm16Reader,WavReadLimits}};
use serde::{Deserialize,Serialize};
use std::{collections::{BTreeMap,BTreeSet},path::{Path,PathBuf},sync::atomic::AtomicBool};
pub const MAX_PLAN:usize=64*1024*1024;
pub type Result<T>=std::result::Result<T,String>;
/// Expensive acoustic work must bind actual committed native source inputs.
/// This is separate from the independent evaluator's signed acceptance.
pub fn require_clean_native_build()->Result<()>{
    if env!("CONTROL_BUILD_DIRTY")!="false"||env!("CONTROL_BUILD_EXPLICIT_PIN")!="true"{
        return Err("E_CTC_BUILD: build the committed isolated native source with scripts/with_control_native_identity.py before acoustic work".into());
    }
    Ok(())
}

pub fn hash(value:&str)->bool{value.len()==64&&value.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
pub fn pinned(path:&Path,pin:&str,max:usize)->Result<Vec<u8>>{
    if !hash(pin){return Err("E_CTC_PLAN: exact artifact pin required".into());}
    let bytes=read_bounded(path,max)?;
    if sha256(&bytes)!=pin{return Err("E_CTC_PLAN: input digest changed".into());}Ok(bytes)
}
pub fn parse<T:for<'de>Deserialize<'de>>(bytes:&[u8])->Result<T>{
    serde_json::from_slice(bytes).map_err(|e|format!("E_CTC_PLAN: {e}"))
}
#[derive(Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct FitRow{pub audio_file:PathBuf,pub transcript_file:PathBuf,pub evidence:TemporalEvidence}
#[derive(Clone,serde::Serialize,Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct Excluded{
    pub partition:String,pub id:String,pub source_sha256:String,pub pcm_sha256:String,pub source_pcm_sha256:String,
    pub speaker_id:String,pub source_group:String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct Permission{pub permission_id:String,pub source_root:String,pub source_sha256:String,pub permitted_use:String}
#[derive(Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct Permissions{pub schema:String,pub authorized_sources:Vec<Permission>}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct Plan{
    pub schema:String,pub permission_manifest_sha256:String,pub spec:Spec,pub fit:Vec<FitRow>,pub excluded:Vec<Excluded>,
    pub learning_rate:f64,pub batch_size:usize,pub epochs:u64,
}
pub fn identity(value:&TemporalEvidence)->Result<String>{Ok(sha256(&serde_json::to_vec(value).map_err(|e|e.to_string())?))}
pub fn allowed_path(base:&Path,relative:&Path)->Result<PathBuf>{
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
    pub fn validate(&self,permissions:&Permissions)->Result<()> {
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
            // Reject the complete plan before any batch can fit if a later
            // source intersects the immutable historical evaluation guard.
            temporal::permanent_exclusion(e)?;
            if raw!=e.pcm_sha256{let mut original=e.clone();original.pcm_sha256=raw.to_owned();temporal::permanent_exclusion(&original)?;}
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
    pub fn visits_total(&self)->Result<u64>{(self.fit.len() as u64).checked_mul(self.epochs).ok_or("E_RESOURCE: plan visit clock overflow".into())}
    pub fn cursor(&self,visits:u64)->Result<(usize,u64)>{
        let n=self.fit.len()as u64;
        if n==0||visits>self.visits_total()?{return Err("E_CTC_RESUME: impossible visit cursor".into());}
        let epoch=visits/n;let at=visits%n;
        if at%self.batch_size as u64!=0{return Err("E_CTC_RESUME: cursor is not a committed batch boundary".into());}
        let updates=epoch.checked_mul(n.div_ceil(self.batch_size as u64))
            .and_then(|u|u.checked_add(at.div_ceil(self.batch_size as u64))).ok_or("E_RESOURCE: plan update clock overflow")?;
        Ok((at as usize,updates))
    }
    pub fn validate_resume(&self,trainer:&Trainer,plan_pin:&str,exclusion_pin:&str)->Result<()>{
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
    pub fn exclusions_pin(&self)->Result<String>{Ok(sha256(&serde_json::to_vec(&self.excluded).map_err(|e|e.to_string())?))}
    pub fn load_record(&self,base:&Path,row:&FitRow)->Result<TemporalRecording>{
        let e=row.evidence.analysis();
        let (pcm,transcript)=load_original(base,&row.audio_file,&row.transcript_file,self.spec.audio_profile,
            &e.source_sha256,row.evidence.source_pcm_sha256(),&e.transcript_sha256)?;
        Ok(TemporalRecording{evidence:row.evidence.clone(),pcm,transcript})
    }

}


// Decode exact original source bytes with the same native WAVE transport
// parser used by voice. Never trust a submitted decoded PCM vector.
pub fn load_original(base:&Path,audio_file:&Path,transcript_file:&Path,profile:Profile,
    source_pin:&str,pcm_pin:&str,transcript_pin:&str)->Result<(Vec<i16>,String)>{
    let (pcm,text)=decode_original(base,audio_file,transcript_file,profile,source_pin,transcript_pin)?;
    if scorer::pcm_sha256(&pcm)!=pcm_pin{return Err("E_CTC_EVIDENCE: decoded PCM differs from admitted identity".into());}
    Ok((pcm,text))
}
/// Source preparation computes the PCM identity from exact admitted original
/// WAVE bytes. The fit and score operators then independently recheck that pin.
pub fn decode_original(base:&Path,audio_file:&Path,transcript_file:&Path,profile:Profile,
    source_pin:&str,transcript_pin:&str)->Result<(Vec<i16>,String)>{
    let limits=WavReadLimits{maximum_frames:profile.max_source_frames(),
        maximum_chunk_bytes:65_536,maximum_metadata_bytes:1<<20,maximum_chunks:4096};
    let max=profile.max_scalar_samples().checked_mul(2).and_then(|v|v.checked_add(limits.maximum_metadata_bytes as usize))
        .ok_or("E_RESOURCE: source audio extent overflow")?;
    let audio=allowed_path(base,audio_file)?;
    let bytes=pinned(&audio,source_pin,max)?;
    let mut reader=WavPcm16Reader::new(limits)?;let stop=AtomicBool::new(false);
    let mut pcm=Vec::new();let mut offset=0u64;
    for chunk in bytes.chunks(65_536){
        let batch=reader.push(offset,chunk,&stop)?;
        pcm.extend(batch.interleaved);offset+=chunk.len()as u64;
    }
    let receipt=reader.finish()?;
    if !receipt.complete||receipt.format.sample_rate!=profile.source_rate()||receipt.format.channels!=profile.channels()||
        receipt.frames!=pcm.len()as u64/profile.channels()as u64{
        return Err("E_CTC_EVIDENCE: original WAVE profile or sample extent differs".into());
    }
    let transcript_bytes=pinned(&allowed_path(base,transcript_file)?,transcript_pin,temporal::MAX_FRAMES*4)?;
    let transcript=String::from_utf8(transcript_bytes).map_err(|_|"E_CTC_EVIDENCE: reference transcript must be exact UTF-8")?;
    if transcript.is_empty(){return Err("E_CTC_EVIDENCE: empty reference transcript".into());}
    Ok((pcm,transcript))
}
