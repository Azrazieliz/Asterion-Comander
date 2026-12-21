//! Streaming original source/filter signal synthesis. No model, sample bank,
//! platform TTS, external service, or speaker recording is used. This is an
//! explicitly selected experimental generic voice, not Character fidelity or
//! independently established speech intelligibility.
use super::pronunciation::{Phone, PronunciationPlan};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;
use std::sync::atomic::{AtomicBool, Ordering};

pub const EXPERIMENTAL_VOICE_ID: &str = "asterion.experimental.formant";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SynthesisOptions {
    pub sample_rate: u32,
    pub pitch_hz: f64,
    pub rate: f64,
    pub amplitude: f64,
    pub maximum_duration_ms: u64,
}
impl Default for SynthesisOptions {
    fn default() -> Self {
        Self { sample_rate:16_000,pitch_hz:125.0,rate:1.0,amplitude:0.65,maximum_duration_ms:300_000 }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PhonemeTiming {
    pub phone: Phone,
    pub first_sample: u64,
    pub end_sample: u64,
    pub source_start_byte: usize,
    pub source_end_byte: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AudioChunk {
    pub sample_rate: u32,
    pub first_sample: u64,
    pub samples: Vec<i16>,
    pub finished: bool,
    /// Full unit extents that overlap this chunk; sample time, not UI time.
    pub phonemes: Vec<PhonemeTiming>,
}

#[derive(Clone, Copy, Debug)]
struct Resonator { y1:f64,y2:f64 }
impl Resonator {
    fn run(&mut self,source:f64,frequency:f64,bandwidth:f64,sample_rate:f64)->f64 {
        // Poles have radius <1 for every admitted bandwidth; gain is bounded
        // at resonance independently of the output chunk size.
        let r=(-PI*bandwidth/sample_rate).exp();
        let y=(1.0-r)*source+2.0*r*(2.0*PI*frequency/sample_rate).cos()*self.y1-r*r*self.y2;
        self.y2=self.y1;self.y1=y;y
    }
    fn reset(&mut self){self.y1=0.0;self.y2=0.0;}
}

#[derive(Debug)]
pub struct Synthesizer {
    plan:PronunciationPlan,
    options:SynthesisOptions,
    extents:Vec<(u64,u64)>,
    total_samples:u64,
    position:u64,
    unit_index:usize,
    phase:f64,
    noise:u64,
    noise_previous:f64,
    resonators:[Resonator;3],
    cancelled:bool,
}
impl Synthesizer {
    pub fn new(plan:PronunciationPlan,sample_rate:u32)->Result<Self,String>{
        Self::with_options(plan,SynthesisOptions{sample_rate,..SynthesisOptions::default()})
    }
    pub fn with_options(plan:PronunciationPlan,options:SynthesisOptions)->Result<Self,String>{
        if !(8000..=48_000).contains(&options.sample_rate) || !options.pitch_hz.is_finite() || !(60.0..=300.0).contains(&options.pitch_hz) ||
            !options.rate.is_finite() || !(0.5..=2.0).contains(&options.rate) || !options.amplitude.is_finite() ||
            !(0.0..=0.95).contains(&options.amplitude) || options.maximum_duration_ms==0 || options.maximum_duration_ms>3_600_000 {
            return Err("E_AUDIO_FORMAT: invalid source/filter synthesis options".into());
        }
        if plan.units.is_empty() || plan.units.len()>65_536 || plan.original_text.len()>65_536 {
            return Err("E_LIMIT: invalid pronunciation plan extent".into());
        }
        let mut extents=Vec::with_capacity(plan.units.len());let mut total_samples=0u64;
        let limit=options.maximum_duration_ms.checked_mul(options.sample_rate as u64).ok_or("E_LIMIT: synthesis duration overflow")?/1000;
        for unit in &plan.units {
            if unit.duration_ms==0 || unit.duration_ms>10_000 || !unit.pitch_scale.is_finite() || !unit.end_pitch_scale.is_finite() ||
                !(0.5..=2.0).contains(&unit.pitch_scale) || !(0.5..=2.0).contains(&unit.end_pitch_scale) ||
                unit.source_start_byte>unit.source_end_byte || unit.source_end_byte>plan.original_text.len() ||
                !plan.original_text.is_char_boundary(unit.source_start_byte) || !plan.original_text.is_char_boundary(unit.source_end_byte) {
                return Err("E_TYPE: invalid pronunciation unit or UTF-8 source span".into());
            }
            let count=(unit.duration_ms as f64*options.sample_rate as f64/(1000.0*options.rate)).round().max(1.0)as u64;
            let end=total_samples.checked_add(count).filter(|n|*n<=limit).ok_or("E_LIMIT: synthesis exceeds admitted audio duration")?;
            extents.push((total_samples,end));total_samples=end;
        }
        Ok(Self{plan,options,extents,total_samples,position:0,unit_index:0,phase:0.0,noise:0x9e3779b97f4a7c15,
            noise_previous:0.0,resonators:[Resonator{y1:0.0,y2:0.0};3],cancelled:false})
    }
    pub fn plan(&self)->&PronunciationPlan{&self.plan}
    pub fn total_samples(&self)->u64{self.total_samples}
    pub fn generated_samples(&self)->u64{self.position}
    pub fn sample_rate(&self)->u32{self.options.sample_rate}
    pub fn finished(&self)->bool{!self.cancelled&&self.position>=self.total_samples}
    pub fn cancelled(&self)->bool{self.cancelled}
    /// Cancellation is sticky. A caller resetting its external flag cannot
    /// resurrect an interrupted synthesis stream.
    pub fn cancel(&mut self){
        self.cancelled=true;
        for filter in &mut self.resonators{filter.reset();}
        self.phase=0.0;self.noise_previous=0.0;
    }
    pub fn next_chunk(&mut self,maximum_samples:usize,stop:&AtomicBool)->Result<AudioChunk,String>{
        if self.cancelled || stop.load(Ordering::Acquire) {self.cancel();return Err("E_CANCELLED: native synthesis retired".into());}
        if maximum_samples==0 || maximum_samples>self.options.sample_rate as usize/5 {
            return Err("E_LIMIT: synthesis chunk must contain 1..200ms of samples".into());
        }
        let first_sample=self.position;
        let length=maximum_samples.min((self.total_samples-self.position)as usize);
        let mut samples=Vec::with_capacity(length);let mut phonemes=Vec::new();
        for n in 0..length {
            if n%64==0&&stop.load(Ordering::Acquire){self.cancel();return Err("E_CANCELLED: native synthesis retired during generation".into());}
            while self.unit_index<self.extents.len()&&self.position>=self.extents[self.unit_index].1 {
                self.unit_index+=1;
            }
            let (start,end)=self.extents[self.unit_index];
            if self.position==first_sample||self.position==start {
                let unit=&self.plan.units[self.unit_index];
                phonemes.push(PhonemeTiming{phone:unit.phone,first_sample:start,end_sample:end,source_start_byte:unit.source_start_byte,source_end_byte:unit.source_end_byte});
            }
            let sample=self.sample(self.unit_index,self.position-start,end-start);
            // Finite arithmetic and saturating conversion form the last PCM
            // boundary; no NaN or amplitude wrap can enter playback.
            if !sample.is_finite(){self.cancel();return Err("E_AUDIO: nonfinite synthesis state".into());}
            samples.push((sample.clamp(-0.999,0.999)*32767.0).round()as i16);
            self.position+=1;
        }
        if stop.load(Ordering::Acquire){self.cancel();return Err("E_CANCELLED: native synthesis retired before publication".into());}
        Ok(AudioChunk{sample_rate:self.options.sample_rate,first_sample,samples,finished:self.finished(),phonemes})
    }
    fn sample(&mut self,index:usize,offset:u64,count:u64)->f64{
        let unit=&self.plan.units[index];let phone=unit.phone;
        if phone==Phone::Pause {
            // No residual ringing after pause admission. Stop flush happens in
            // the playback owner and does not rely on this envelope.
            for filter in &mut self.resonators{filter.reset();}
            self.noise_previous=0.0;return 0.0;
        }
        let t=offset as f64/count as f64;
        let sr=self.options.sample_rate as f64;
        let target=targets(phone,t);
        let mut formants=target.formants;
        // Short articulatory transitions are deterministic at the sample clock,
        // so chunking and backpressure cannot change pronunciation or pitch.
        let transition=(sr*0.015).min(count as f64*0.25);
        if index>0&&(offset as f64)<transition {
            let previous=targets(self.plan.units[index-1].phone,1.0);
            if self.plan.units[index-1].phone!=Phone::Pause {
                let a=offset as f64/transition;
                for k in 0..3{formants[k]=previous.formants[k]*(1.0-a)+formants[k]*a;}
            }
        }
        if index+1<self.plan.units.len()&&((count-offset)as f64)<transition {
            let next=targets(self.plan.units[index+1].phone,0.0);
            if self.plan.units[index+1].phone!=Phone::Pause {
                let a=1.0-(count-offset)as f64/transition;
                for k in 0..3{formants[k]=formants[k]*(1.0-a)+next.formants[k]*a;}
            }
        }
        let pitch=self.options.pitch_hz*(unit.pitch_scale*(1.0-t)+unit.end_pitch_scale*t);
        self.phase=(self.phase+pitch/sr).fract();
        // A band-limited harmonic source must excite the SECOND and THIRD
        // formants too: a few low harmonics alone produce a vowel-like buzz
        // with no energy at their actual resonances. Harmonics stay below 90%
        // of Nyquist; the bounded sum has no speaker recording or learned data.
        let harmonics=((sr*0.45/pitch).floor()as usize).min(64);
        let mut voiced=0.0;
        for harmonic in 1..=harmonics {voiced+=(2.0*PI*self.phase*harmonic as f64).sin()/harmonic as f64;}
        self.noise^=self.noise<<13;self.noise^=self.noise>>7;self.noise^=self.noise<<17;
        let noise=(self.noise as u32 as f64/u32::MAX as f64)*2.0-1.0;
        let high_noise=noise-self.noise_previous;self.noise_previous=noise;
        let (voicing,friction,burst)=excitation(phone,t);
        let source=voiced*voicing+noise*friction;
        let mut filtered=0.0;
        for k in 0..3 {
            let frequency=formants[k].min(sr*0.45);
            filtered+=self.resonators[k].run(source,frequency,target.bandwidths[k],sr)*target.gains[k];
        }
        let direct_noise=high_noise*(target.noise_gain*friction+burst);
        let ramp=(sr*0.004).min(count as f64/2.0).max(1.0);
        let envelope=(offset as f64/ramp).min((count-offset)as f64/ramp).min(1.0).max(0.0);
        // Soft limiting avoids discontinuous clipping when consonant bursts
        // overlap a decaying vowel formant.
        ((filtered*1.6+direct_noise)*self.options.amplitude*envelope).tanh()
    }
}

#[derive(Clone,Copy)]
struct Target{formants:[f64;3],bandwidths:[f64;3],gains:[f64;3],noise_gain:f64}
fn targets(phone:Phone,t:f64)->Target{
    use Phone::*;
    let (a,b)=match phone {
        IY=>([280.,2300.,3000.],None),IH=>([400.,2000.,2700.],None),EH=>([530.,1800.,2500.],None),
        AE=>([680.,1700.,2500.],None),AA=>([760.,1200.,2500.],None),AH=>([640.,1250.,2600.],None),
        AO=>([550.,850.,2500.],None),UH=>([400.,1050.,2400.],None),UW=>([300.,700.,2300.],None),
        ER=>([450.,1300.,1700.],None),AX=>([480.,1500.,2500.],None),
        EY=>([500.,1800.,2600.],Some([280.,2300.,3000.])),AY=>([730.,1200.,2500.],Some([350.,2200.,2800.])),
        OW=>([500.,900.,2400.],Some([300.,700.,2300.])),AW=>([730.,1200.,2500.],Some([350.,850.,2400.])),
        OY=>([560.,850.,2500.],Some([350.,2200.,2800.])),YF=>([300.,1800.,2500.],None),
        EU=>([400.,1500.,2300.],None),OE=>([550.,1500.,2400.],None),
        AN=>([700.,1150.,2500.],None),EN=>([600.,1650.,2500.],None),ON=>([500.,850.,2500.],None),UN=>([550.,1350.,2300.],None),
        M=>([250.,950.,2200.],None),N|NY|NG=>([280.,1700.,2500.],None),L=>([400.,1200.,2400.],None),
        R|RF=>([400.,1300.,1650.],None),W=>([300.,650.,2300.],None),Y=>([280.,2200.,2800.],None),
        S|Z=>([400.,3000.,3600.],None),SH|ZH|CH|JH=>([400.,1900.,3000.],None),
        F|V|TH|DH=>([400.,1400.,3000.],None),P|B=>([400.,800.,2200.],None),
        T|D=>([400.,2000.,3200.],None),K|G=>([400.,1650.,2600.],None),H|Pause=>([500.,1500.,2500.],None),
    };
    let mut formants=a;if let Some(b)=b{let p=((t-0.25)/0.6).clamp(0.0,1.0);for k in 0..3{formants[k]=a[k]*(1.0-p)+b[k]*p;}}
    let nasal=matches!(phone,M|N|NY|NG|AN|EN|ON|UN);
    Target{formants,bandwidths:if nasal{[70.,160.,220.]}else{[90.,120.,160.]},
        gains:if nasal{[1.4,0.25,0.15]}else{[1.0,0.65,0.4]},
        noise_gain:match phone{S|Z=>0.22,SH|ZH|CH|JH=>0.14,F|V|TH|DH=>0.08,H=>0.035,_=>0.0}}
}
fn excitation(phone:Phone,t:f64)->(f64,f64,f64){
    use Phone::*;
    match phone{
        P|T|K|B|D|G=>{
            let voiced=matches!(phone,B|D|G);
            if t<0.55{(if voiced{0.12}else{0.0},0.0,0.0)}
            else if t<0.73{(if voiced{0.25}else{0.0},0.8,(1.0-(t-0.55)/0.18)*0.45)}
            else{(if voiced{0.45}else{0.0},0.15,0.0)}
        },
        CH|JH=>if t<0.3{(if phone==JH{0.1}else{0.0},0.0,0.0)}else{(if phone==JH{0.3}else{0.0},0.9,0.0)},
        F|TH|S|SH=>(0.0,0.9,0.0),V|DH|Z|ZH=>(0.45,0.65,0.0),H=>(0.0,0.5,0.0),
        RF=>(0.75,0.18,0.0),M|N|NY|NG=>(0.6,0.0,0.0),Pause=>(0.0,0.0,0.0),_=>(1.0,0.0,0.0),
    }
}

#[cfg(test)]
mod acoustic_reference {
    use super::*;

    #[test]
    fn resonator_matches_high_precision_independent_impulse_reference(){
        // Independently calculated with 70-decimal mpmath arithmetic, fs=16000,
        // resonance=1000Hz, bandwidth=100Hz; this is DSP evidence only.
        let expected=[0.019443443853743046,0.0352282589244437,0.04513299679123026,
            0.0479017602888915,0.04339497743011318,0.03256730120690541,0.01728259994439853,0.0];
        let mut filter=Resonator{y1:0.0,y2:0.0};
        for (i,want)in expected.into_iter().enumerate(){
            let actual=filter.run(if i==0{1.0}else{0.0},1000.0,100.0,16000.0);
            assert!((actual-want).abs()<2e-15,"sample {i}: {actual} != {want}");
        }
        for _ in 0..8000{assert!(filter.run(0.0,1000.0,100.0,16000.0).is_finite());}
        assert!(filter.y1.abs()<1e-50&&filter.y2.abs()<1e-50,"stable poles must decay");
    }
    #[test]
    fn every_articulatory_filter_has_strictly_stable_poles(){
        use Phone::*;
        let phones=[IY,IH,EH,AE,AA,AH,AO,UH,UW,ER,AX,EY,AY,OW,AW,OY,YF,EU,OE,AN,EN,ON,UN,
            P,B,T,D,K,G,F,V,TH,DH,S,Z,SH,ZH,CH,JH,M,N,NG,NY,L,R,RF,W,Y,H,Pause];
        for sr in [8000.0,16000.0,48000.0] {for p in phones {for fraction in [0.0,0.5,1.0] {
            let target=targets(p,fraction);
            for bandwidth in target.bandwidths {let radius=(-PI*bandwidth/sr).exp();assert!(radius>0.0&&radius<1.0);}
            assert!(target.formants.iter().all(|f|f.is_finite()&&*f>0.0));
        }}}
    }
}
