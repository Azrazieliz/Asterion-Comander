//! Bounded rational-clock PCM conversion, using an original Blackman-windowed
//! sinc filter. Only source-supported samples are emitted: no initial or terminal
//! zero padding, no invented silence across transport gaps, no hidden retention.
//! This is signal processing, not evidence of speech recognition competence.
use std::collections::VecDeque;
use std::f64::consts::PI;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Debug)]
pub struct ResampleConfig {
    pub source_rate:u32,
    pub target_rate:u32,
    pub channels:u16,
    /// Radius of the finite source-support window; full width is 2R+1.
    pub half_taps:usize,
    /// Scalar interleaved samples per request, before downmixing.
    pub maximum_chunk_samples:usize,
    /// Atomically reject a request that would produce more target samples.
    pub maximum_output_samples:usize,
    pub maximum_phase_count:usize,
}
impl Default for ResampleConfig {
    fn default()->Self {Self{source_rate:48_000,target_rate:16_000,channels:1,half_taps:96,
        maximum_chunk_samples:32_768,maximum_output_samples:32_768,maximum_phase_count:2048}}
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResampleStats {
    pub expected_source_sample:u64,
    pub accepted_source_samples:u64,
    pub missing_source_samples:u64,
    pub emitted_target_samples:u64,
    /// Finalized per contiguous segment (on gap/finish/cancel).
    pub omitted_start_target_samples:u64,
    pub omitted_tail_target_samples:u64,
    pub clipped_output_samples:u64,
    pub discarded_cancelled_output_samples:u64,
    pub peak_pending_source_samples:usize,
    pub finished:bool,
    pub truncated:bool,
    pub cancelled:bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResampleGap {
    pub expected_source_sample:u64,
    pub actual_source_sample:u64,
    pub discarded_history_samples:usize,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResampleBatch {
    /// Absolute target-clock position, preserving time across source gaps.
    /// With no samples this is the next candidate, not an emitted source frame.
    pub first_target_sample:u64,
    pub samples:Vec<f32>,
    pub gap:Option<ResampleGap>,
    /// Explicit PCM-boundary saturation of filter overshoot; never wraps.
    pub clipped_samples:u64,
}

pub struct RationalResampler {
    config:ResampleConfig,
    common_divisor:u32,
    coefficients:Vec<Vec<f64>>,
    history:VecDeque<f32>,
    history_start:u64,
    segment_start:Option<u64>,
    segment_first_target:u64,
    next_target:u64,
    stats:ResampleStats,
}
fn gcd(mut a:u32,mut b:u32)->u32{while b!=0{let r=a%b;a=b;b=r;}a}
fn ceil_ratio(source:u64,numerator:u32,denominator:u32)->Result<u64,String>{
    let value=(source as u128*numerator as u128).div_ceil(denominator as u128);
    u64::try_from(value).map_err(|_|"E_AUDIO_CLOCK: resampled target clock overflow".into())
}
impl RationalResampler {
    pub fn new(config:ResampleConfig)->Result<Self,String>{
        if !(8000..=96_000).contains(&config.source_rate)||!(8000..=48_000).contains(&config.target_rate)||
            !(1..=2).contains(&config.channels)||!(16..=512).contains(&config.half_taps)||
            config.maximum_chunk_samples==0||config.maximum_chunk_samples>1_920_000||
            config.maximum_output_samples==0||config.maximum_output_samples>1_920_000||
            config.maximum_phase_count==0||config.maximum_phase_count>16_384 {
            return Err("E_AUDIO_FORMAT: invalid rational resampler rates, channels, filter or bounds".into());
        }
        let common_divisor=gcd(config.source_rate,config.target_rate);
        let phases=(config.target_rate/common_divisor)as usize;
        if phases>config.maximum_phase_count||phases.checked_mul(2*config.half_taps+1).is_none_or(|n|n>1_048_576){
            return Err("E_AUDIO_LIMIT: exact rational filter phase cache exceeds admitted memory".into());
        }
        let coefficients=if config.source_rate==config.target_rate{vec![vec![1.0]]}else{
            let cutoff=0.45*(config.target_rate as f64/config.source_rate as f64).min(1.0);
            let radius=config.half_taps as f64;
            let mut rows=Vec::with_capacity(phases);
            for phase in 0..phases {
                let fraction=phase as f64/phases as f64;
                let mut row=Vec::with_capacity(config.half_taps*2+1);
                for tap in -(config.half_taps as isize)..=config.half_taps as isize {
                    let distance=tap as f64-fraction;
                    let weight=if distance.abs()>radius{0.0}else{
                        let window=0.42+0.5*(PI*distance/radius).cos()+0.08*(2.0*PI*distance/radius).cos();
                        let angle=2.0*PI*cutoff*distance;
                        let sinc=if angle.abs()<1e-14{1.0}else{angle.sin()/angle};
                        2.0*cutoff*sinc*window
                    };
                    row.push(weight);
                }
                let dc: f64=row.iter().sum();
                if !dc.is_finite()||dc.abs()<1e-12{return Err("E_AUDIO: invalid resampler DC normalization".into());}
                for coefficient in &mut row{*coefficient/=dc;}
                rows.push(row);
            }
            rows
        };
        let capacity=2*config.half_taps+(config.source_rate as usize).div_ceil(config.target_rate as usize)+2;
        Ok(Self{config,common_divisor,coefficients,history:VecDeque::with_capacity(capacity),history_start:0,
            segment_start:None,segment_first_target:0,next_target:0,stats:ResampleStats::default()})
    }
    pub fn config(&self)->&ResampleConfig{&self.config}
    pub fn stats(&self)->ResampleStats{self.stats.clone()}
    pub fn pending_source_samples(&self)->usize{self.history.len()}
    pub fn maximum_pending_source_samples(&self)->usize{
        if self.identity(){0}else{2*self.config.half_taps+(self.config.source_rate as usize).div_ceil(self.config.target_rate as usize)+2}
    }
    pub fn phase_count(&self)->usize{self.coefficients.len()}
    pub fn delay_source_samples(&self)->usize{if self.identity(){0}else{self.config.half_taps}}
    /// Nominal low-pass design cutoff, or input Nyquist for exact passthrough.
    /// Stopband qualification belongs to a specific rate/radius, not this label.
    pub fn cutoff_hz(&self)->f64{if self.identity(){0.5*self.config.source_rate as f64}else{0.45*self.config.source_rate.min(self.config.target_rate)as f64}}
    fn identity(&self)->bool{self.config.source_rate==self.config.target_rate}
    fn first_target(&self,start:u64)->Result<u64,String>{
        let center=start.checked_add(self.delay_source_samples()as u64).ok_or("E_AUDIO_CLOCK: filter source extent overflow")?;
        ceil_ratio(center,self.config.target_rate,self.config.source_rate)
    }
    fn preflight(&self,first:u64,length:usize)->Result<(u64,usize),String>{
        if self.stats.cancelled{return Err("E_CANCELLED: resampler retired".into());}
        if self.stats.finished{return Err("E_AUDIO_CLOSED: resampler already finished".into());}
        if length>self.config.maximum_chunk_samples||length%self.config.channels as usize!=0{
            return Err("E_AUDIO_FRAME: resampler chunk exceeds bound or splits channel frame".into());
        }
        if first<self.stats.expected_source_sample||(length==0&&first!=self.stats.expected_source_sample){
            return Err("E_AUDIO_CLOCK: duplicate, reordered, or empty discontinuous resampler input".into());
        }
        let count=(length/self.config.channels as usize)as u64;
        let end=first.checked_add(count).ok_or("E_AUDIO_CLOCK: resampler source position overflow")?;
        end.checked_add((2*self.delay_source_samples()+(self.config.source_rate as usize).div_ceil(self.config.target_rate as usize))as u64)
            .ok_or("E_AUDIO_CLOCK: resampler filter frontier overflow")?;
        ceil_ratio(end,self.config.target_rate,self.config.source_rate)?;
        if count==0{return Ok((end,0));}
        let start=if self.segment_start.is_none()||first>self.stats.expected_source_sample{self.first_target(first)?}else{self.next_target};
        let last=if self.identity(){end}else{
            ceil_ratio(end.saturating_sub(self.config.half_taps as u64),self.config.target_rate,self.config.source_rate)?
        };
        let output=last.saturating_sub(start);
        if output>self.config.maximum_output_samples as u64{return Err("E_AUDIO_LIMIT: resampled output exceeds per-request bound; submit a smaller source chunk".into());}
        Ok((end,output as usize))
    }
    pub fn push_i16(&mut self,first_source_sample:u64,interleaved:&[i16],stop:&AtomicBool)->Result<ResampleBatch,String>{
        if stop.load(Ordering::Acquire){self.cancel();return Err("E_CANCELLED: resampling cancelled".into());}
        let (end,output)=self.preflight(first_source_sample,interleaved.len())?;
        let channels=self.config.channels as usize;
        let frames=interleaved.chunks_exact(channels).map(|row|row.iter().map(|x|*x as f64/32768.0).sum::<f64>()as f32/channels as f32);
        self.admit(first_source_sample,end,output,frames,stop)
    }
    pub fn push_f32(&mut self,first_source_sample:u64,interleaved:&[f32],stop:&AtomicBool)->Result<ResampleBatch,String>{
        if stop.load(Ordering::Acquire){self.cancel();return Err("E_CANCELLED: resampling cancelled".into());}
        let (end,output)=self.preflight(first_source_sample,interleaved.len())?;
        if interleaved.iter().any(|x|!x.is_finite()||!(-1.0..=1.0).contains(x)){
            return Err("E_AUDIO_SAMPLE: resampler requires finite normalized PCM in [-1,1]".into());
        }
        let channels=self.config.channels as usize;
        let frames=interleaved.chunks_exact(channels).map(|row|row.iter().map(|x|*x as f64).sum::<f64>()as f32/channels as f32);
        self.admit(first_source_sample,end,output,frames,stop)
    }
    fn admit(&mut self,first:u64,end:u64,output:usize,frames:impl Iterator<Item=f32>,stop:&AtomicBool)->Result<ResampleBatch,String>{
        let mut batch=ResampleBatch{first_target_sample:self.next_target,samples:Vec::with_capacity(output),gap:None,clipped_samples:0};
        if first==end{return Ok(batch);}
        if first>self.stats.expected_source_sample {
            batch.gap=Some(ResampleGap{expected_source_sample:self.stats.expected_source_sample,actual_source_sample:first,
                discarded_history_samples:self.history.len()});
            self.close_segment();
            self.stats.missing_source_samples+=first-self.stats.expected_source_sample;
        }
        if self.segment_start.is_none(){
            self.segment_start=Some(first);self.history_start=first;self.next_target=self.first_target(first)?;
            self.segment_first_target=self.next_target;
        }
        batch.first_target_sample=self.next_target;
        self.stats.expected_source_sample=first;
        for (index,sample)in frames.enumerate(){
            if index%64==0&&stop.load(Ordering::Acquire){return self.cancel_batch(batch);}
            self.stats.expected_source_sample+=1;self.stats.accepted_source_samples+=1;
            if self.identity(){batch.samples.push(sample);self.next_target+=1;continue;}
            self.history.push_back(sample);
            self.stats.peak_pending_source_samples=self.stats.peak_pending_source_samples.max(self.history.len());
            loop {
                let position=self.next_target as u128*self.config.source_rate as u128;
                let center=(position/self.config.target_rate as u128)as u64;
                let right=center+self.config.half_taps as u64;
                if right>=self.stats.expected_source_sample{break;}
                let left=center-self.config.half_taps as u64;
                let phase=((position%self.config.target_rate as u128)as u32/self.common_divisor)as usize;
                let offset=(left-self.history_start)as usize;
                let filtered=self.coefficients[phase].iter().enumerate().map(|(i,w)|*w*self.history[offset+i]as f64).sum::<f64>();
                if !(-1.0..=1.0).contains(&filtered){batch.clipped_samples+=1;}
                batch.samples.push(filtered.clamp(-1.0,1.0)as f32);
                self.next_target+=1;
                let next_center=(self.next_target as u128*self.config.source_rate as u128/self.config.target_rate as u128)as u64;
                let retain_from=next_center-self.config.half_taps as u64;
                while self.history_start<retain_from&&!self.history.is_empty(){self.history.pop_front();self.history_start+=1;}
            }
        }
        debug_assert_eq!(self.stats.expected_source_sample,end);
        debug_assert_eq!(batch.samples.len(),output);
        debug_assert!(self.history.len()<=self.maximum_pending_source_samples());
        if stop.load(Ordering::Acquire){return self.cancel_batch(batch);}
        self.stats.emitted_target_samples+=batch.samples.len()as u64;
        self.stats.clipped_output_samples+=batch.clipped_samples;
        Ok(batch)
    }
    fn cancel_batch(&mut self,batch:ResampleBatch)->Result<ResampleBatch,String>{
        self.stats.discarded_cancelled_output_samples+=batch.samples.len()as u64;
        self.cancel();Err("E_CANCELLED: resampling cancelled before output publication".into())
    }
    fn close_segment(&mut self){
        if let Some(start)=self.segment_start.take(){
            // These conversions were preflighted for every admitted endpoint.
            let target_start=ceil_ratio(start,self.config.target_rate,self.config.source_rate).expect("admitted source clock");
            let target_end=ceil_ratio(self.stats.expected_source_sample,self.config.target_rate,self.config.source_rate).expect("admitted source endpoint");
            self.stats.omitted_start_target_samples+=self.segment_first_target.min(target_end).saturating_sub(target_start);
            self.stats.omitted_tail_target_samples+=target_end.saturating_sub(self.next_target.max(self.segment_first_target));
        }
        for sample in &mut self.history{*sample=0.0;}
        self.history.clear();
    }
    /// No tail extrapolation is performed. Incomplete filter support is counted
    /// as omitted source-clock positions, separately from transport gaps.
    pub fn finish(&mut self,truncated:bool)->Result<ResampleStats,String>{
        if self.stats.cancelled{return Err("E_CANCELLED: resampler retired".into());}
        if self.stats.finished{return Err("E_AUDIO_CLOSED: resampler already finished".into());}
        self.close_segment();self.stats.finished=true;self.stats.truncated=truncated;Ok(self.stats())
    }
    pub fn cancel(&mut self){
        if self.stats.cancelled{return;}
        self.close_segment();self.stats.cancelled=true;
    }
}
