//! Native acoustic analysis and bounded recording decoding for the recognition input path.
//! These algorithms do not map audio to language: an independently acquired, authorized
//! acoustic/phonological mechanism is still required. No prompt, transcript hint, service,
//! stock model, or prerecorded phrase lookup enters this module.
use super::input::AudioFrame;

#[derive(Clone, Debug)]
pub struct SpectralConfig {
    pub sample_rate: u32,
    pub frame_samples: usize,
    pub mel_bands: usize,
    pub low_hz: f64,
    pub high_hz: f64,
}
impl Default for SpectralConfig {
    fn default() -> Self {
        Self { sample_rate:16_000, frame_samples:320, mel_bands:24, low_hz:80.0, high_hz:7600.0 }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct AcousticFeatures {
    pub start_sample: u64,
    pub end_sample: u64,
    pub complete: bool,
    pub fft_size: usize,
    /// One-sided energy after DC removal and Hann window normalization.
    pub power: Vec<f64>,
    /// Natural log energy; floor is a numerical floor, not a speech observation.
    pub log_mel: Vec<f64>,
    pub dominant_hz: f64,
    pub spectral_flatness: f64,
}
/// Windows and filter coefficients are built once. Scratch buffers are bounded by
/// an admitted frame; call on the audio worker, never the Android UI thread.
pub struct SpectralFrontend {
    config: SpectralConfig,
    fft_size: usize,
    window: Vec<f64>,
    fft_plan:FftPlan,
    power_normalization:f64,
    filters: Vec<Vec<(usize,f64)>>,
}
impl SpectralFrontend {
    pub fn new(config: SpectralConfig) -> Result<Self,String> {
        if !(8000..=96_000).contains(&config.sample_rate) || !(16..=4096).contains(&config.frame_samples)
            || !(3..=128).contains(&config.mel_bands) || !config.low_hz.is_finite() || !config.high_hz.is_finite()
            || config.low_hz < 0.0 || config.high_hz <= config.low_hz
            || config.high_hz > config.sample_rate as f64 / 2.0 {
            return Err("E_ACOUSTIC_CONFIG: bounded sample clock, window and frequency range required".into());
        }
        let fft_size = config.frame_samples.next_power_of_two();
        let window: Vec<f64> = (0..config.frame_samples).map(|i|0.5-0.5*(2.0*std::f64::consts::PI*i as f64/(config.frame_samples-1)as f64).cos()).collect();
        let hz_to_mel=|hz:f64|2595.0*(1.0+hz/700.0).log10();
        let mel_to_hz=|mel:f64|700.0*(10.0_f64.powf(mel/2595.0)-1.0);
        let low=hz_to_mel(config.low_hz);let high=hz_to_mel(config.high_hz);
        let edges:Vec<f64>=(0..config.mel_bands+2).map(|i|mel_to_hz(low+(high-low)*i as f64/(config.mel_bands+1)as f64)).collect();
        let mut filters=Vec::with_capacity(config.mel_bands);
        for band in 0..config.mel_bands {
            let mut weights=Vec::new();
            for bin in 0..=fft_size/2 {
                let frequency=bin as f64*config.sample_rate as f64/fft_size as f64;
                let weight=if frequency>=edges[band]&&frequency<=edges[band+1]{
                    (frequency-edges[band])/(edges[band+1]-edges[band])
                }else if frequency>edges[band+1]&&frequency<=edges[band+2]{
                    (edges[band+2]-frequency)/(edges[band+2]-edges[band+1])
                }else{0.0};
                if weight>0.0 {weights.push((bin,weight));}
            }
            // A band with no resolvable bin would falsely imply zero evidence.
            if weights.is_empty(){return Err("E_ACOUSTIC_RESOLUTION: mel bands exceed actual frame frequency resolution".into());}
            filters.push(weights);
        }
        let power_normalization=window.iter().map(|x|x*x).sum::<f64>()*fft_size as f64;
        Ok(Self{config,fft_size,fft_plan:FftPlan::new(fft_size),window,power_normalization,filters})
    }
    pub fn extract(&self, frame:&AudioFrame) -> Result<AcousticFeatures,String> {
        if frame.samples.len()!=self.config.frame_samples || !frame.complete
            || frame.end_sample.checked_sub(frame.start_sample)!=Some(frame.samples.len()as u64)
            || frame.samples.iter().any(|x|!x.is_finite()||x.abs()>1.0) {
            return Err("E_ACOUSTIC_FRAME: one complete finite clock-matched PCM frame required".into());
        }
        let mean=frame.samples.iter().map(|x|*x as f64).sum::<f64>()/frame.samples.len()as f64;
        let mut real=vec![0.0;self.fft_size];let mut imaginary=vec![0.0;self.fft_size];
        for(i,sample)in frame.samples.iter().enumerate(){real[i]=(*sample as f64-mean)*self.window[i];}
        self.fft_plan.apply(&mut real,&mut imaginary);
        let norm=self.power_normalization;
        let power:Vec<f64>=(0..=self.fft_size/2).map(|i|{
            let multiplier=if i==0||i==self.fft_size/2{1.0}else{2.0};
            (real[i]*real[i]+imaginary[i]*imaginary[i])*multiplier/norm
        }).collect();
        let log_mel=self.filters.iter().map(|weights|weights.iter().map(|(i,w)|power[*i]*w).sum::<f64>().max(1e-20).ln()).collect();
        let dominant=power.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1)).map(|x|x.0).unwrap_or(0);
        let total=power.iter().sum::<f64>();
        let flatness=if total<=1e-20{0.0}else{
            (power.iter().map(|x|x.max(1e-20).ln()).sum::<f64>()/power.len()as f64).exp()/(total/power.len()as f64)
        };
        Ok(AcousticFeatures {start_sample:frame.start_sample,end_sample:frame.end_sample,complete:frame.complete,
            fft_size:self.fft_size,dominant_hz:if total<=1e-20{0.0}else{dominant as f64*self.config.sample_rate as f64/self.fft_size as f64},
            power,log_mel,spectral_flatness:flatness.clamp(0.0,1.0)})
    }
}
/// Reusable native radix-two transform schedule. The old front end derived
/// identical permutations and twiddle recurrences for every observed frame.
/// The plan stores precisely those operations, with the same multiplication
/// order and frame/window dimensions; no acoustic evidence is substituted.
struct FftPlan{swaps:Vec<(usize,usize)>,stages:Vec<Vec<(f64,f64)>>}
impl FftPlan{
 fn new(n:usize)->Self{
  let mut swaps=Vec::new();let mut j=0;
  for i in 1..n{let mut bit=n>>1;while j&bit!=0{j^=bit;bit>>=1;}j^=bit;if i<j{swaps.push((i,j));}}
  let mut stages=Vec::new();let mut width=2;
  while width<=n{
   let angle=-2.0*std::f64::consts::PI/width as f64;let(cos,sin)=(angle.cos(),angle.sin());
   let(mut wr,mut wi)=(1.0,0.0);let mut stage=Vec::with_capacity(width/2);
   for _ in 0..width/2{stage.push((wr,wi));let next=wr*cos-wi*sin;wi=wr*sin+wi*cos;wr=next;}
   stages.push(stage);width*=2;
  }
  Self{swaps,stages}
 }
 fn apply(&self,real:&mut[f64],imaginary:&mut[f64]){
  for &(i,j)in &self.swaps{real.swap(i,j);imaginary.swap(i,j);}
  for stage in &self.stages{
   let half=stage.len();let width=half*2;
   for (re,im) in real.chunks_exact_mut(width).zip(imaginary.chunks_exact_mut(width)){
    let (a,b)=re.split_at_mut(half);let (c,d)=im.split_at_mut(half);
    for (((x,y),(u,v)),&(wr,wi))in a.iter_mut().zip(b).zip(c.iter_mut().zip(d)).zip(stage){
     let tr=wr * *y-wi * *v;let ti=wr * *v+wi * *y;
     *y=*x-tr;*v=*u-ti;*x+=tr;*u+=ti;
    }
   }
  }
 }
}
#[cfg(test)]
fn fft(real:&mut[f64],imaginary:&mut[f64]){FftPlan::new(real.len()).apply(real,imaginary)}

/// The byte decoder is intentionally strict: unsupported compressed/float WAVE,
/// missing channel frames and truncated RIFF data are never invented or padded.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct PcmRecording { pub sample_rate:u32,pub channels:u16,pub interleaved:Vec<i16> }
impl PcmRecording {pub fn frames(&self)->usize{self.interleaved.len()/self.channels as usize}}
pub fn decode_pcm16_wav(bytes:&[u8], maximum_interleaved_samples:usize)->Result<PcmRecording,String>{
    if maximum_interleaved_samples==0||maximum_interleaved_samples>96_000*2*600 {
        return Err("E_AUDIO_LIMIT: explicit recording bound up to ten minutes required".into());
    }
    if bytes.len()<12||&bytes[..4]!=b"RIFF"||&bytes[8..12]!=b"WAVE" {
        return Err("E_AUDIO_FORMAT: RIFF/WAVE PCM16 required".into());
    }
    let u32_at=|at:usize|u32::from_le_bytes(bytes[at..at+4].try_into().unwrap());
    let declared=(u32_at(4)as usize).checked_add(8).ok_or("E_AUDIO_LIMIT: RIFF length overflow")?;
    if declared!=bytes.len(){return Err("E_AUDIO_TRUNCATED: actual bytes differ from RIFF extent".into());}
    // Limit metadata scanning independently of the payload bound.
    if bytes.len()>maximum_interleaved_samples.saturating_mul(2).saturating_add(1024*1024){
        return Err("E_AUDIO_LIMIT: recording byte extent exceeds admitted payload and metadata".into());
    }
    let mut offset=12;let mut format=None;let mut data=None;let mut chunks=0;
    while offset<bytes.len(){
        chunks+=1;if chunks>4096||bytes.len()-offset<8{return Err("E_AUDIO_TRUNCATED: invalid or excessive RIFF chunks".into());}
        let length=u32_at(offset+4)as usize;let start=offset+8;
        let end=start.checked_add(length).ok_or("E_AUDIO_LIMIT: chunk length overflow")?;
        if end>bytes.len(){return Err("E_AUDIO_TRUNCATED: incomplete WAVE chunk".into());}
        match &bytes[offset..offset+4]{
            b"fmt "=>{
                if format.is_some()||length<16{return Err("E_AUDIO_FORMAT: one complete PCM format chunk required".into());}
                let u16_field=|at:usize|u16::from_le_bytes(bytes[start+at..start+at+2].try_into().unwrap());
                let encoding=u16_field(0);let channels=u16_field(2);let rate=u32_at(start+4);
                let byte_rate=u32_at(start+8);let align=u16_field(12);let bits=u16_field(14);
                if encoding!=1||bits!=16||!(1..=2).contains(&channels)||!(8000..=96_000).contains(&rate)
                    ||align!=channels*2||byte_rate!=rate*align as u32{
                    return Err("E_AUDIO_FORMAT: supported PCM16 mono/stereo clock required".into());
                }
                format=Some((rate,channels));
            },
            b"data"=>{if data.is_some(){return Err("E_AUDIO_FORMAT: ambiguous multiple WAVE data chunks".into());}data=Some((start,end));},
            _=>{},
        }
        offset=end.checked_add(length&1).ok_or("E_AUDIO_LIMIT: chunk padding overflow")?;
        if offset>bytes.len(){return Err("E_AUDIO_TRUNCATED: missing odd-chunk padding".into());}
    }
    let(sample_rate,channels)=format.ok_or("E_AUDIO_FORMAT: missing WAVE format")?;
    let(start,end)=data.ok_or("E_AUDIO_FORMAT: missing WAVE data")?;
    if (end-start)%(channels as usize*2)!=0{return Err("E_AUDIO_TRUNCATED: incomplete PCM channel frame".into());}
    if (end-start)/2>maximum_interleaved_samples{return Err("E_AUDIO_LIMIT: recording exceeds admitted sample bound".into());}
    let interleaved=bytes[start..end].chunks_exact(2).map(|s|i16::from_le_bytes([s[0],s[1]])).collect();
    Ok(PcmRecording{sample_rate,channels,interleaved})
}

#[cfg(test)]
mod fft_reference {
    use super::*;
    #[test]fn fft_agrees_with_independent_direct_dft(){
        for n in[16,32,64]{
            let source:Vec<f64>=(0..n).map(|i|((i*37%101)as f64-50.0)/53.0).collect();
            let mut real=source.clone();let mut imaginary=vec![0.0;n];fft(&mut real,&mut imaginary);
            for k in 0..n {
                let expected=source.iter().enumerate().fold((0.0,0.0),|(r,q),(i,x)|{
                    let angle=-2.0*std::f64::consts::PI*k as f64*i as f64/n as f64;
                    (r+x*angle.cos(),q+x*angle.sin())});
                assert!((real[k]-expected.0).abs()<1e-11);assert!((imaginary[k]-expected.1).abs()<1e-11);
            }
        }
    }
}
