//! Converted-source evidence has a distinct representation. The old exact
//! original-PCM evidence schema is retained byte-for-byte for original input.
use super::{sequence::{Evidence,Recording},source_profile::{self,Profile},scorer};
use serde::{Deserialize,Serialize};
fn hash(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct ConvertedEvidence {
    pub schema:String,
    /// Its PCM hash and extent describe derived analysis PCM, not raw source.
    /// The source SHA is still the exact admitted original file identity.
    pub analysis_evidence:Evidence,
    pub source_profile:Profile,
    pub source_pcm_sha256:String,
    pub source_frames:u64,
    pub source_provenance_sha256:String,
    pub conversion_receipt_sha256:String,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(untagged)]
pub enum TemporalEvidence{Original(Evidence),Converted(ConvertedEvidence)}
impl TemporalEvidence{
    pub fn analysis(&self)->&Evidence{match self{Self::Original(e)=>e,Self::Converted(e)=>&e.analysis_evidence}}
    pub fn source_pcm_sha256(&self)->&str{match self{Self::Original(e)=>&e.pcm_sha256,Self::Converted(e)=>&e.source_pcm_sha256}}
    pub fn validate(&self,profile:Profile)->Result<(),String>{
        self.analysis().validate("fit")?;
        match self{
            Self::Original(e) if profile.is_original()&&e.start_sample==0=>Ok(()),
            Self::Converted(e) if !profile.is_original()&&e.source_profile==profile
                &&e.schema=="asterion.control.temporal-converted-evidence/1"
                &&e.analysis_evidence.start_sample==0
                &&e.source_frames>0&&e.source_frames<=profile.max_source_frames()
                &&hash(&e.source_pcm_sha256)&&hash(&e.source_provenance_sha256)&&hash(&e.conversion_receipt_sha256)
                &&e.analysis_evidence.end_sample<=((e.source_frames*16000).div_ceil(profile.source_rate()as u64))=>Ok(()),
            _=>Err("E_CTC_EVIDENCE: exact original or separately declared converted profile required".into())
        }
    }
    pub fn prepare(&self,profile:Profile,pcm:Vec<i16>,transcript:&str)->Result<(Vec<i16>,Option<source_profile::Receipt>),String>{
        self.validate(profile)?;
        let base=self.analysis();
        if scorer::sha256(transcript.as_bytes())!=base.transcript_sha256{
            return Err("E_CTC_EVIDENCE: transcript pin mismatch".into());
        }
        match self{
            Self::Original(_)=>{
                if pcm.is_empty()||pcm.len()>profile.max_scalar_samples()||base.end_sample!=pcm.len()as u64||scorer::pcm_sha256(&pcm)!=base.pcm_sha256{
                    return Err("E_CTC_EVIDENCE: original PCM extent or hash mismatch".into());
                }
                Ok((pcm,None))
            },
            Self::Converted(e)=>{
                if pcm.len()!=e.source_frames as usize*profile.channels()as usize||scorer::pcm_sha256(&pcm)!=e.source_pcm_sha256{
                    return Err("E_CTC_EVIDENCE: decoded source PCM identity changed".into());
                }
                let converted=source_profile::convert(profile,&pcm,2048,false)?;
                if converted.receipt.digest()?!=e.conversion_receipt_sha256
                    ||converted.receipt.analysis_pcm_sha256!=base.pcm_sha256
                    ||converted.receipt.clock.analysis_samples!=base.end_sample
                    ||converted.receipt.clock.observed_source_frames!=e.source_frames{
                    return Err("E_CTC_EVIDENCE: native conversion receipt or derived analysis extent differs".into());
                }
                Ok((converted.pcm,Some(converted.receipt)))
            },
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct TemporalRecording{pub evidence:TemporalEvidence,pub pcm:Vec<i16>,pub transcript:String}
impl From<Recording> for TemporalRecording{
    fn from(row:Recording)->Self{Self{evidence:TemporalEvidence::Original(row.evidence),pcm:row.pcm,transcript:row.transcript}}
}
