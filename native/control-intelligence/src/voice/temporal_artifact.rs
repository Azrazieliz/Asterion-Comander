//! Separate binary inference and optimizer artifacts. Exact content pins identify
//! bytes, not evaluator authority. Only the offline training host handles paths.
use super::{temporal::{self,Model,Spec,Trainer},temporal_evidence::TemporalEvidence,scorer::sha256,resource_admission as resources};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::{collections::BTreeMap,fs::{self,File,OpenOptions},io::{Read,Write},path::Path};
const MODEL_MAGIC:&[u8;8]=b"ASTCTC2\0";
const OPT_MAGIC:&[u8;8]=b"ASTOPT2\0";
/// Historical unobserved-host artifact envelope for callers which still
/// reference this constant. Actual native admission is renewable, not this
/// legacy value. Binary magic, scalar encoding and digests remain unchanged.
pub const MAX_MODEL:usize=1024*1024;
pub fn model_file_limit()->usize{resources::model_file_limit()}
fn optimizer_file_limit()->usize{resources::optimizer_file_limit()}
const MAX_EVIDENCE:usize=64*1024*1024;
const MAX_HEADER:usize=64*1024;
const MAX_MANIFEST:usize=64*1024;
fn hash(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn json_bytes<T:Serialize>(v:&T)->Result<Vec<u8>,String>{serde_json::to_vec(v).map_err(|e|e.to_string())}
fn contract_hash(spec:&Spec)->Result<String,String>{Ok(sha256(&json_bytes(&temporal::contract_for(spec))?))}
fn require_pin(bytes:&[u8],pin:&str)->Result<(),String>{if !hash(pin)||sha256(bytes)!=pin{Err("E_ACOUSTIC_HASH: exact artifact bytes required".into())}else{Ok(())}}
fn pack<T:Serialize>(magic:&[u8;8],header:&T,values:impl Iterator<Item=f64>,count:usize,limit:usize)->Result<Vec<u8>,String>{
    let header=json_bytes(header)?;
    if header.len()>MAX_HEADER{return Err("E_RESOURCE: acoustic header bound".into());}
    let length=12usize.checked_add(header.len()).and_then(|n|n.checked_add(count.checked_mul(8)?)).ok_or("E_RESOURCE: acoustic artifact extent overflow")?;
    if length>limit{return Err(format!("E_RESOURCE: exact acoustic artifact needs {length} bytes; current artifact admission {limit} bytes"));}
    let mut out=Vec::new();out.try_reserve_exact(length).map_err(|_|"E_RESOURCE: acoustic artifact allocation unavailable")?;
    out.extend_from_slice(magic);out.extend_from_slice(&(header.len()as u32).to_le_bytes());out.extend_from_slice(&header);
    for v in values{if !v.is_finite()||out.len().checked_add(8).is_none_or(|n|n>length){return Err("E_RESOURCE: exact finite acoustic parameters".into());}
        out.extend_from_slice(&v.to_le_bytes());}
    if out.len()!=length{return Err("E_ACOUSTIC_FORMAT: numeric tensor extent mismatch".into());}Ok(out)
}
fn unpack<'a,T:for<'de>Deserialize<'de>>(bytes:&'a[u8],magic:&[u8;8],limit:usize)->Result<(T,&'a[u8]),String>{
    if bytes.len()<12||&bytes[..8]!=magic{return Err("E_ACOUSTIC_FORMAT: incompatible artifact envelope".into());}
    if bytes.len()>limit{return Err("E_RESOURCE: acoustic artifact exceeds current memory admission".into());}
    let len=u32::from_le_bytes(bytes[8..12].try_into().unwrap())as usize;
    if len==0||len>MAX_HEADER||12+len>bytes.len()||(bytes.len()-12-len)%8!=0{return Err("E_ACOUSTIC_FORMAT: invalid artifact dimensions".into());}
    let header=serde_json::from_slice(&bytes[12..12+len]).map_err(|e|format!("E_ACOUSTIC_FORMAT: {e}"))?;
    Ok((header,&bytes[12+len..]))
}
fn values(bytes:&[u8],count:usize)->Result<Vec<f64>,String>{
    if count.checked_mul(8)!=Some(bytes.len()){return Err("E_ACOUSTIC_FORMAT: numeric tensor extent mismatch".into());}
    resources::require(resources::bytes(count,2)?,"decoded acoustic tensor coexistence")?;
    let mut values=Vec::new();values.try_reserve_exact(count).map_err(|_|"E_RESOURCE: acoustic tensor allocation unavailable")?;
    for p in bytes.chunks_exact(8){let v=f64::from_le_bytes(p.try_into().unwrap());if !v.is_finite(){return Err("E_ACOUSTIC_NUMERICS: nonfinite tensor".into());}values.push(v);}Ok(values)
}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
struct ModelHeader{schema:String,contract_sha256:String,spec:Spec,evidence_sha256:String,training_updates:u64,parameters:usize,
    #[serde(default,skip_serializing_if="Option::is_none")] source_profile_contract_sha256:Option<String>}
fn source_contract_pin(spec:&Spec)->Result<Option<String>,String>{
    if spec.audio_profile.is_original(){Ok(None)}else{Ok(Some(sha256(&json_bytes(&spec.audio_profile.contract())?)))}
}
pub fn inference_bytes(model:&Model)->Result<Vec<u8>,String>{
    model.validate()?;
    let header=ModelHeader{schema:temporal::SCHEMA.into(),contract_sha256:contract_hash(&model.spec)?,spec:model.spec.clone(),
        evidence_sha256:model.evidence_sha256.clone(),training_updates:model.training_updates,parameters:model.parameters().len(),source_profile_contract_sha256:source_contract_pin(&model.spec)?};
    pack(MODEL_MAGIC,&header,model.parameters().iter().copied(),model.parameters().len(),model_file_limit())
}
pub fn decode_model(bytes:&[u8],pin:&str)->Result<Model,String>{
    require_pin(bytes,pin)?;let (h,raw):(ModelHeader,_)=unpack(bytes,MODEL_MAGIC,model_file_limit())?;
    if h.schema!=temporal::SCHEMA||h.contract_sha256!=contract_hash(&h.spec)?||!hash(&h.evidence_sha256){
        return Err("E_ACOUSTIC_PROFILE: native temporal contract mismatch".into());
    }
    h.spec.validate()?;
    if Model::parameter_count(&h.spec)?!=h.parameters{return Err("E_ACOUSTIC_FORMAT: validated architecture tensor dimensions differ".into());}
    if h.source_profile_contract_sha256!=source_contract_pin(&h.spec)?{return Err("E_ACOUSTIC_PROFILE: source conversion contract changed".into());}
    Model::from_parameters(h.spec,h.evidence_sha256,h.training_updates,values(raw,h.parameters)?)
}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
struct OptimizerHeader{schema:String,inference_sha256:String,parameters:usize,updates:u64,visits:u64,plan_sha256:String,exclusions_sha256:String,evidence_sha256:String,
    #[serde(default)] output_birth:Vec<u64>,#[serde(default)] plan_start_updates:u64,#[serde(default)] plan_start_visits:u64}
fn optimizer_bytes(t:&Trainer,inference_sha256:&str)->Result<Vec<u8>,String>{
    let (a,b)=t.moments();let h=OptimizerHeader{schema:"asterion.control.temporal-adam/2".into(),inference_sha256:inference_sha256.into(),
        parameters:a.len(),updates:t.updates,visits:t.visits,plan_sha256:t.plan_sha256.clone(),exclusions_sha256:t.exclusions_sha256.clone(),
        evidence_sha256:t.model.evidence_sha256.clone(),output_birth:t.output_birth().to_vec(),plan_start_updates:t.plan_start_updates,plan_start_visits:t.plan_start_visits};
    pack(OPT_MAGIC,&h,a.iter().chain(b).copied(),a.len().checked_mul(2).ok_or("E_RESOURCE: optimizer dimensions")?,optimizer_file_limit())
}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct Manifest{
    pub schema:String,pub inference_sha256:String,pub optimizer_sha256:String,pub evidence_sha256:String,
    pub parent_manifest_sha256:Option<String>,pub plan_sha256:String,pub exclusions_sha256:String,
    pub updates:u64,pub visits:u64,pub build_revision:String,pub native_inputs_sha256:String,pub receipt_sha256:String,
    #[serde(default)] pub plan_start_updates:u64,#[serde(default)] pub plan_start_visits:u64,
}
/// Paths are accepted only from the offline CLI; never expose this loader to
/// untrusted request fields or ordinary live voice ingress.
pub fn read_bounded(path:&Path,max:usize)->Result<Vec<u8>,String>{
    let f=File::open(path).map_err(|e|format!("E_IO: {e}"))?;
    let meta=f.metadata().map_err(|e|e.to_string())?;
    if !meta.is_file()||meta.len()>max as u64{return Err("E_RESOURCE: bounded regular acoustic input required".into());}
    let extent=usize::try_from(meta.len()).map_err(|_|"E_RESOURCE: acoustic file extent")?;let mut bytes=Vec::new();bytes.try_reserve_exact(extent).map_err(|_|"E_RESOURCE: acoustic file allocation unavailable")?;f.take((max as u64).saturating_add(1)).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
    if bytes.len()>max||bytes.len()as u64!=meta.len(){return Err("E_IO: acoustic input extent changed".into());}Ok(bytes)
}
fn create_file(path:&Path,bytes:&[u8])->Result<(),String>{
    let mut f=OpenOptions::new().create_new(true).write(true).open(path).map_err(|e|e.to_string())?;
    f.write_all(bytes).and_then(|_|f.sync_all()).map_err(|e|e.to_string())
}
/// New-directory, manifest-last publication. Failed writes leave an incomplete
/// directory, which the reader will refuse. No prior checkpoint is overwritten.
pub fn save(dir:&Path,t:&Trainer,parent:Option<String>,receipt:&Value)->Result<Value,String>{
    t.validate()?;
    if parent.as_ref().is_some_and(|s|!hash(s)){return Err("E_ACOUSTIC_HASH: invalid parent manifest pin".into());}
    let inference=inference_bytes(&t.model)?;let inference_sha256=sha256(&inference);
    let optimizer=optimizer_bytes(t,&inference_sha256)?;
    let evidence=json_bytes(&t.evidence)?;let receipt=json_bytes(receipt)?;
    if evidence.len()>MAX_EVIDENCE||receipt.len()>MAX_MANIFEST*4||sha256(&evidence)!=t.model.evidence_sha256{
        return Err("E_RESOURCE: inconsistent or excessive checkpoint metadata".into());}
    let m=Manifest{schema:"asterion.control.temporal-checkpoint/2".into(),inference_sha256,
        optimizer_sha256:sha256(&optimizer),evidence_sha256:sha256(&evidence),parent_manifest_sha256:parent,
        plan_sha256:t.plan_sha256.clone(),exclusions_sha256:t.exclusions_sha256.clone(),updates:t.updates,visits:t.visits,
        build_revision:env!("CONTROL_BUILD_REVISION").into(),native_inputs_sha256:env!("CONTROL_BUILD_INPUTS_SHA256").into(),
        receipt_sha256:sha256(&receipt),plan_start_updates:t.plan_start_updates,plan_start_visits:t.plan_start_visits};
    let manifest=json_bytes(&m)?;
    fs::create_dir(dir).map_err(|e|format!("E_IO: new checkpoint directory required: {e}"))?;
    create_file(&dir.join("inference.bin"),&inference)?;
    create_file(&dir.join("optimizer.bin"),&optimizer)?;
    create_file(&dir.join("evidence.json"),&evidence)?;
    create_file(&dir.join("receipt.json"),&receipt)?;
    create_file(&dir.join(".manifest.pending"),&manifest)?;
    fs::rename(dir.join(".manifest.pending"),dir.join("manifest.json")).map_err(|e|e.to_string())?;
    #[cfg(unix)] { File::open(dir).and_then(|f|f.sync_all()).map_err(|e|e.to_string())?; }
    Ok(json!({"manifestSha256":sha256(&manifest),"manifest":m,"recognitionAcquired":false}))
}
pub fn load(dir:&Path,manifest_pin:&str)->Result<(Trainer,Manifest),String>{
    let bytes=read_bounded(&dir.join("manifest.json"),MAX_MANIFEST)?;require_pin(&bytes,manifest_pin)?;
    let m:Manifest=serde_json::from_slice(&bytes).map_err(|e|e.to_string())?;
    if !["asterion.control.temporal-checkpoint/1","asterion.control.temporal-checkpoint/2"].contains(&m.schema.as_str())||m.parent_manifest_sha256.as_ref().is_some_and(|s|!hash(s))
        ||!hash(&m.native_inputs_sha256)||!hash(&m.plan_sha256)||!hash(&m.exclusions_sha256){
        return Err("E_ACOUSTIC_FORMAT: checkpoint contract mismatch".into());}
    let inference=read_bounded(&dir.join("inference.bin"),model_file_limit())?;
    let model=decode_model(&inference,&m.inference_sha256)?;
    let evidence=read_bounded(&dir.join("evidence.json"),MAX_EVIDENCE)?;require_pin(&evidence,&m.evidence_sha256)?;
    let evidence:BTreeMap<String,TemporalEvidence>=serde_json::from_slice(&evidence).map_err(|e|e.to_string())?;
    let optimizer=read_bounded(&dir.join("optimizer.bin"),optimizer_file_limit())?;require_pin(&optimizer,&m.optimizer_sha256)?;
    let(h,raw):(OptimizerHeader,_)=unpack(&optimizer,OPT_MAGIC,optimizer_file_limit())?;
    let legacy=m.schema=="asterion.control.temporal-checkpoint/1";
    if (if legacy{h.schema!="asterion.control.temporal-adam/1"||!h.output_birth.is_empty()||h.plan_start_updates!=0||h.plan_start_visits!=0}else{h.schema!="asterion.control.temporal-adam/2"})||h.inference_sha256!=m.inference_sha256||h.evidence_sha256!=m.evidence_sha256
        ||h.evidence_sha256!=model.evidence_sha256||h.plan_sha256!=m.plan_sha256||h.exclusions_sha256!=m.exclusions_sha256
        ||h.updates!=m.updates||h.visits!=m.visits||h.parameters!=model.parameters().len()
        ||h.plan_start_updates!=m.plan_start_updates||h.plan_start_visits!=m.plan_start_visits{
        return Err("E_ACOUSTIC_HASH: optimizer, plan, lineage or inference mismatch".into());}
    let mut both=values(raw,h.parameters.checked_mul(2).ok_or("E_RESOURCE: optimizer dimensions")?)?;
    let second=both.split_off(h.parameters);
    let receipt=read_bounded(&dir.join("receipt.json"),MAX_MANIFEST*4)?;require_pin(&receipt,&m.receipt_sha256)?;
    let clocks=if legacy{vec![0;model.spec.vocabulary.len()]}else{h.output_birth};
    let trainer=Trainer::resume_history(model,evidence,h.updates,h.visits,h.plan_sha256,h.exclusions_sha256,both,second,clocks,h.plan_start_updates,h.plan_start_visits)?;
    Ok((trainer,m))
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn inference_optimizer_separate_and_tamper_refused(){
        let spec=Spec{language:"fr".into(),vocabulary:vec!["".into(),"é".into(),"a".into()],hidden:16,seed:1,beam_width:8,maximum_tokens:64,minimum_sequence_margin:1.0,encoder_profile:temporal::EncoderProfile::StaticLeakV1,audio_profile:super::super::source_profile::Profile::Original16k,confidence_gate:None,lexical_prior:std::collections::BTreeMap::new()};
        let mut conditioned=spec.clone();conditioned.encoder_profile=temporal::EncoderProfile::InputConditionedLeakV1;
        let candidate=Model::new(conditioned).unwrap();
        let blob=inference_bytes(&candidate).unwrap();let restored=decode_model(&blob,&sha256(&blob)).unwrap();
        assert_eq!(restored.spec,candidate.spec);assert_eq!(restored.parameters(),candidate.parameters());
        assert_ne!(contract_hash(&spec).unwrap(),contract_hash(&candidate.spec).unwrap());
        assert_eq!(contract_hash(&spec).unwrap(),sha256(&json_bytes(&temporal::contract()).unwrap()));
        let t=Trainer::new(spec,"a".repeat(64),"b".repeat(64)).unwrap();
        let base=tempfile::tempdir().unwrap();let dir=base.path().join("checkpoint");
        let p=save(&dir,&t,None,&json!({"state":"uninitialized"})).unwrap();
        let pin=p["manifestSha256"].as_str().unwrap();
        let (r,_)=load(&dir,pin).unwrap();assert_eq!(r.model.parameters(),t.model.parameters());
        assert_eq!(r.moments(),t.moments());assert!(save(&dir,&t,None,&Value::Null).is_err());
        let mut bytes=fs::read(dir.join("optimizer.bin")).unwrap();let i=bytes.len()-1;bytes[i]^=1;
        fs::write(dir.join("optimizer.bin"),bytes).unwrap();assert!(load(&dir,pin).is_err());
    }
}
