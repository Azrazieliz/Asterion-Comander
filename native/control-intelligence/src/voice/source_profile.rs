//! Explicit source-to-analysis clock contracts for temporal recognition.
//! Conversion uses the existing bounded native rational filter. No padding,
//! invented gap silence, extrapolated endpoints or hidden quantization.
//! This is an input profile mechanism, not proof of recognition competence.
use super::{resample::{RationalResampler,ResampleConfig},scorer};
use serde::{Deserialize,Serialize};
use std::sync::atomic::{AtomicBool,Ordering};

pub const TARGET_RATE:u32=16_000;
pub const MAX_SOURCE_SECONDS:u64=30;
pub const MAX_CHUNK_SCALARS:usize=32768;
pub const ORIGINAL_ID:&str="pcm-s16le-mono-16000/1";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Serialize,Deserialize)]
pub enum Profile {
    #[default] #[serde(rename="pcm-s16le-mono-16000/1")] Original16k,
    #[serde(rename="pcm-s16le-stereo-16000-mean/1")] Stereo16k,
    #[serde(rename="pcm-s16le-mono-44100-rational16k/1")] Mono44100,
    #[serde(rename="pcm-s16le-stereo-44100-rational16k/1")] Stereo44100,
    #[serde(rename="pcm-s16le-mono-48000-rational16k/1")] Mono48000,
    #[serde(rename="pcm-s16le-stereo-48000-rational16k/1")] Stereo48000,
}
impl Profile{
    pub fn from_id(id:&str)->Result<Self,String>{
        [Self::Original16k,Self::Stereo16k,Self::Mono44100,Self::Stereo44100,Self::Mono48000,Self::Stereo48000]
            .into_iter().find(|p|p.id()==id).ok_or("E_AUDIO_PROFILE: unknown exact source transform".into())
    }
    pub fn id(&self)->&'static str{match self{
        Self::Original16k=>ORIGINAL_ID,Self::Stereo16k=>"pcm-s16le-stereo-16000-mean/1",
        Self::Mono44100=>"pcm-s16le-mono-44100-rational16k/1",Self::Stereo44100=>"pcm-s16le-stereo-44100-rational16k/1",
        Self::Mono48000=>"pcm-s16le-mono-48000-rational16k/1",Self::Stereo48000=>"pcm-s16le-stereo-48000-rational16k/1",
    }}
    pub fn source_rate(&self)->u32{match self{Self::Original16k|Self::Stereo16k=>16000,Self::Mono44100|Self::Stereo44100=>44100,_=>48000}}
    pub fn channels(&self)->u16{match self{Self::Original16k|Self::Mono44100|Self::Mono48000=>1,_=>2}}
    pub fn is_original(&self)->bool{*self==Self::Original16k}
    pub fn max_source_frames(&self)->u64{self.source_rate()as u64*MAX_SOURCE_SECONDS}
    pub fn max_scalar_samples(&self)->usize{self.max_source_frames()as usize*self.channels()as usize}
    pub fn contract(&self)->serde_json::Value{serde_json::json!({
        "id":self.id(),"sourceRate":self.source_rate(),"sourceChannels":self.channels(),"sourceEncoding":"signed PCM16 little endian",
        "analysisRate":TARGET_RATE,"analysisChannels":1,"analysisEncoding":"signed PCM16 little endian",
        "originalIdentity":self.is_original(),"downmix":"arithmetic mean of source channels before filtering",
        "filter":if self.source_rate()==TARGET_RATE{"identity rate"}else{"native Blackman-windowed sinc; radius 96 source frames; cutoff 0.45 * min(source,target)"},
        "outputQuantization":"converted f32 * 32768 rounded nearest with ties away from zero; refuse endpoint saturation",
        "unsupportedSourceBoundary":"omit and account for samples without full filter support; never synthesize or extend source",
        "clock":"analysis-local sample k maps to rational source center (firstAbsoluteTargetSample+k)*sourceRate/16000",
        "gapPolicy":"retire current source stream; no implicit repairs","maximumSeconds":MAX_SOURCE_SECONDS
    })}
}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct Clock {
    pub profile:Profile,pub source_rate:u32,pub source_channels:u16,pub observed_source_frames:u64,
    pub analysis_rate:u32,pub analysis_samples:u64,pub first_absolute_target_sample:Option<u64>,
    pub omitted_start_target_samples:u64,pub omitted_tail_target_samples:u64,
    pub filter_radius_source_frames:u64,pub complete:bool,pub truncated:bool,
}
impl Clock{
    /// Exact rational source clock boundaries for a half-open local analysis
    /// span. These are sample-clock positions, not independently gold phonetic
    /// timestamps. The full filter support is separately declared.
    pub fn map(&self,start:u64,end:u64)->Result<serde_json::Value,String>{
        if end<start||end>self.analysis_samples{return Err("E_AUDIO_CLOCK: span outside observed analysis extent".into());}
        let origin=self.first_absolute_target_sample.ok_or("E_AUDIO_CLOCK: no observed analysis sample")?;
        let a=(origin+start)*self.source_rate as u64;
        let b=(origin+end)*self.source_rate as u64;
        Ok(serde_json::json!({"startNumerator":a,"endNumerator":b,"denominator":TARGET_RATE,
            "sourceUnit":"per-channel frames","filterRadiusSourceFrames":self.filter_radius_source_frames,
            "interpretation":"analysis clock mapping, not independently observed phonetic boundary"}))
    }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
pub struct Receipt {
    pub schema:String,pub source_pcm_sha256:String,pub analysis_pcm_sha256:String,
    pub profile_contract_sha256:String,pub clock:Clock,
}
impl Receipt{
    pub fn digest(&self)->Result<String,String>{Ok(scorer::sha256(&serde_json::to_vec(self).map_err(|e|e.to_string())?))}
}
/// Observed source/analysis prefix mapping, not a finished conversion or
/// independently observed word clock. Pending filter tail is deliberately
/// not claimed to be an omitted final extent.
#[derive(Clone,Debug)]
pub(super) struct PrefixClock {pub profile:Profile,pub origin:u64,pub observed_source_frames:u64,pub analysis_samples:u64}
impl PrefixClock {
 pub(super) fn from_final(clock:&Clock)->Option<Self>{if !clock.complete||clock.truncated{return None;}Some(Self{profile:clock.profile,origin:clock.first_absolute_target_sample?,observed_source_frames:clock.observed_source_frames,analysis_samples:clock.analysis_samples})}
 pub fn map(&self,start:u64,end:u64)->Option<serde_json::Value>{
  if start>=end||end>self.analysis_samples{return None;}
  let rate=self.profile.source_rate()as u64;let a=self.origin.checked_add(start)?.checked_mul(rate)?;let b=self.origin.checked_add(end)?.checked_mul(rate)?;
  Some(serde_json::json!({"startNumerator":a,"endNumerator":b,"denominator":TARGET_RATE,"sourceUnit":"per-channel frames","filterRadiusSourceFrames":if rate==TARGET_RATE as u64{0}else{96},"actualObservedOriginalSourceFrames":self.observed_source_frames,"actualSourceRateHz":rate,"conditionalSourceClockMappingNotIndependentWordTiming":true}))
 }
}
pub struct AnalysisBatch{pub first_local_sample:u64,pub pcm:Vec<i16>}
pub struct Bridge{
    profile:Profile,resampler:Option<RationalResampler>,source_frames:u64,analysis_samples:u64,
    origin:Option<u64>,closed:bool,
}
impl Bridge{
    pub fn new(profile:Profile)->Result<Self,String>{
        let resampler=if profile.is_original(){None}else{Some(RationalResampler::new(ResampleConfig{
            source_rate:profile.source_rate(),target_rate:TARGET_RATE,channels:profile.channels(),
            maximum_chunk_samples:MAX_CHUNK_SCALARS,..ResampleConfig::default()})?)};
        Ok(Self{profile,resampler,source_frames:0,analysis_samples:0,origin:None,closed:false})
    }
    pub fn profile(&self)->Profile{self.profile}
    pub fn source_frames(&self)->u64{self.source_frames}
    pub fn analysis_samples(&self)->u64{self.analysis_samples}
    pub(super) fn live_prefix_clock(&self)->Option<PrefixClock>{(!self.closed).then_some(())?;Some(PrefixClock{profile:self.profile,origin:self.origin?,observed_source_frames:self.source_frames,analysis_samples:self.analysis_samples})}
    pub fn cancel(&mut self){self.closed=true;if let Some(r)=&mut self.resampler{r.cancel();}}
    pub fn push(&mut self,first:u64,source:&[i16],stop:&AtomicBool)->Result<AnalysisBatch,String>{
        if self.closed{return Err("E_AUDIO_CLOSED: source profile retired".into());}
        let result=self.push_checked(first,source,stop);
        if result.is_err(){self.cancel();}result
    }
    fn push_checked(&mut self,first:u64,source:&[i16],stop:&AtomicBool)->Result<AnalysisBatch,String>{
        let channels=self.profile.channels()as usize;
        if stop.load(Ordering::Acquire)||first!=self.source_frames||source.len()>MAX_CHUNK_SCALARS
            ||source.len()%channels!=0||source.iter().any(|v|*v==i16::MIN||*v==i16::MAX){
            return Err("E_AUDIO_PROFILE: cancelled, discontinuous, clipped or invalid source chunk".into());}
        let count=(source.len()/channels)as u64;
        let end=first.checked_add(count).filter(|v|*v<=self.profile.max_source_frames()).ok_or("E_AUDIO_LIMIT: source utterance exceeds profile budget")?;
        let (absolute,pcm)=if let Some(r)=&mut self.resampler{
            let batch=r.push_i16(first,source,stop)?;
            if batch.gap.is_some()||batch.clipped_samples>0{return Err("E_AUDIO_PROFILE: conversion gap or clipped output".into());}
            let mut pcm=Vec::with_capacity(batch.samples.len());
            for value in batch.samples{
                let q=(value as f64*32768.0).round();
                if !q.is_finite()||q<=i16::MIN as f64||q>=i16::MAX as f64{
                    return Err("E_AUDIO_PROFILE: converted PCM boundary saturation".into());
                }
                pcm.push(q as i16);
            }
            (batch.first_target_sample,pcm)
        }else{(first,source.to_vec())};
        if !pcm.is_empty(){
            let origin=*self.origin.get_or_insert(absolute);
            if absolute!=origin+self.analysis_samples{return Err("E_AUDIO_CLOCK: converted analysis gap".into());}
        }
        let first_local_sample=self.analysis_samples;
        self.analysis_samples=self.analysis_samples.checked_add(pcm.len()as u64).filter(|v|*v<=TARGET_RATE as u64*MAX_SOURCE_SECONDS)
            .ok_or("E_AUDIO_LIMIT: analysis utterance exceeds budget")?;
        self.source_frames=end;
        if stop.load(Ordering::Acquire){return Err("E_CANCELLED: converted output retired".into());}
        Ok(AnalysisBatch{first_local_sample,pcm})
    }
    pub fn finish(&mut self,truncated:bool)->Result<Clock,String>{
        if self.closed{return Err("E_AUDIO_CLOSED: source profile retired".into());}
        self.closed=true;
        let (start,tail,radius)=if let Some(r)=&mut self.resampler{
            let stats=r.finish(truncated)?;
            if stats.missing_source_samples!=0||stats.accepted_source_samples!=self.source_frames
                ||stats.emitted_target_samples!=self.analysis_samples||stats.clipped_output_samples!=0{
                return Err("E_AUDIO_CLOCK: source/analysis conversion accounting mismatch".into());
            }
            (stats.omitted_start_target_samples,stats.omitted_tail_target_samples,r.delay_source_samples()as u64)
        }else{(0,0,0)};
        let theoretical=(self.source_frames*TARGET_RATE as u64).div_ceil(self.profile.source_rate()as u64);
        if theoretical!=self.analysis_samples+start+tail{return Err("E_AUDIO_CLOCK: unaccounted source conversion extent".into());}
        if self.source_frames==0||self.analysis_samples==0{return Err("E_AUDIO_PROFILE: no supported observed analysis samples".into());}
        if self.origin!=Some(start){return Err("E_AUDIO_CLOCK: converted origin differs from omitted start".into());}
        Ok(Clock{profile:self.profile,source_rate:self.profile.source_rate(),source_channels:self.profile.channels(),
            observed_source_frames:self.source_frames,analysis_rate:TARGET_RATE,analysis_samples:self.analysis_samples,
            first_absolute_target_sample:self.origin,omitted_start_target_samples:start,omitted_tail_target_samples:tail,
            filter_radius_source_frames:radius,complete:!truncated,truncated})
    }
}
pub struct ConvertedAudio{pub pcm:Vec<i16>,pub receipt:Receipt}
/// Offline path shares the exact streaming converter and quantizer.
pub fn convert(profile:Profile,pcm:&[i16],chunk_frames:usize,truncated:bool)->Result<ConvertedAudio,String>{
    let channels=profile.channels()as usize;
    if pcm.is_empty()||pcm.len()>profile.max_scalar_samples()||pcm.len()%channels!=0||chunk_frames==0
        ||chunk_frames>MAX_CHUNK_SCALARS/channels{return Err("E_AUDIO_PROFILE: bounded source PCM and frame-aligned chunk size required".into());}
    let mut bridge=Bridge::new(profile)?;let mut analysis=Vec::new();let stop=AtomicBool::new(false);let mut first=0;
    for chunk in pcm.chunks(chunk_frames*channels){
        let batch=bridge.push(first,chunk,&stop)?;
        if batch.first_local_sample!=analysis.len()as u64{return Err("E_AUDIO_CLOCK: local analysis position changed".into());}
        analysis.extend_from_slice(&batch.pcm);first+=(chunk.len()/channels)as u64;
    }
    let clock=bridge.finish(truncated)?;
    let receipt=Receipt{schema:"asterion.control.source-clock-conversion/1".into(),source_pcm_sha256:scorer::pcm_sha256(pcm),
        analysis_pcm_sha256:scorer::pcm_sha256(&analysis),profile_contract_sha256:scorer::sha256(&serde_json::to_vec(&profile.contract()).map_err(|e|e.to_string())?),clock};
    Ok(ConvertedAudio{pcm:analysis,receipt})
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn source_profiles_preserve_clock_and_chunk_invariance(){
        for profile in [Profile::Original16k,Profile::Stereo16k,Profile::Mono44100,Profile::Stereo48000]{
            let frames=profile.source_rate()as usize/10+17;let channels=profile.channels()as usize;
            let source:Vec<i16>=(0..frames).flat_map(|i|{let v=((i as f64*0.13).sin()*12000.0)as i16;vec![v;channels]}).collect();
            let a=convert(profile,&source,777,false).unwrap();let b=convert(profile,&source,19,false).unwrap();
            assert_eq!(a.pcm,b.pcm);assert_eq!(a.receipt,b.receipt);
            let c=&a.receipt.clock;assert_eq!(c.observed_source_frames,frames as u64);
            assert_eq!(c.analysis_samples+c.omitted_start_target_samples+c.omitted_tail_target_samples,
                (frames as u64*TARGET_RATE as u64).div_ceil(profile.source_rate()as u64));
            assert_eq!(c.map(0,c.analysis_samples).unwrap()["denominator"],TARGET_RATE);
            if profile.is_original(){assert_eq!(a.pcm,source);}
        }
    }
    #[test]fn gaps_clipping_and_retired_source_are_not_repaired(){
        let stop=AtomicBool::new(false);let mut b=Bridge::new(Profile::Mono48000).unwrap();
        assert!(b.push(1,&[0;300],&stop).is_err());assert!(b.push(0,&[0;300],&stop).is_err());
        assert!(convert(Profile::Original16k,&[i16::MAX,0],2,false).is_err());
        assert!(convert(Profile::Stereo48000,&[0;17],4,false).is_err());
        assert!(convert(Profile::Mono48000,&[0;16],4,false).is_err());
    }
}
