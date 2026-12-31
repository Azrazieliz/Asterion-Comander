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

/// Phrase trajectory is derived from original punctuation, actual lexical
/// stress and sample extents. It is an articulatory hypothesis, not a
/// trained speaker, emotion classifier or measured intelligibility claim.
#[derive(Clone,Copy,Debug)]struct PhraseTrajectory{pitch:[f64;2],gain:[f64;2],air:[f64;2]}
fn phrase_trajectory(plan:&PronunciationPlan,extents:&[(u64,u64)])->Vec<PhraseTrajectory>{
    let neutral=PhraseTrajectory{pitch:[1.;2],gain:[1.;2],air:[0.015;2]};
    let mut out=vec![neutral;plan.units.len()];let mut first=0usize;
    while first<plan.units.len(){
        if plan.units[first].phone==Phone::Pause{first+=1;continue;}
        let mut last=first;
        while last+1<plan.units.len()&&(plan.units[last+1].phone!=Phone::Pause||plan.units[last+1].duration_ms<70){last+=1;}
        let start=extents[first].0;let end=extents[last].1;let duration=(end-start).max(1)as f64;
        let after=plan.units[last].source_end_byte;
        let following=plan.original_text.get(after..).unwrap_or("").trim_start().chars().next();
        let boundary=if matches!(following,Some('?'|'？')){1}else if matches!(following,Some('!'|'！')){2}else if matches!(following,Some(','|';'|':'|'、'|'，'|'；')){3}else{0};
        let shape=|at:u64|{let x=((at.saturating_sub(start))as f64/duration).clamp(0.,1.);let startup=(1.-(x*5.).min(1.))*0.045;
            let ending=((x-0.64)/0.36).clamp(0.,1.);let endcurve=ending*ending*(3.-2.*ending);
            let pitch=1.04-0.09*x+startup+match boundary{1=>0.17*endcurve,2=>0.07*endcurve,3=>0.045*endcurve,_=>-0.045*endcurve};
            let gain=(0.91+0.10*(PI*x).sin()-0.12*endcurve+(if boundary==2{0.06}else{0.0})).clamp(0.65,1.08);
            let air=0.015+0.024*endcurve; (pitch,gain,air)};
        for i in first..=last{let(a,b)=(shape(extents[i].0),shape(extents[i].1));out[i]=PhraseTrajectory{pitch:[a.0,b.0],gain:[a.1,b.1],air:[a.2,b.2]};}
        first=last+1;
    }out
}
fn interpolate(v:[f64;2],t:f64)->f64{v[0]*(1.-t)+v[1]*t}
/// A shared physical phone boundary has exactly one articulatory knot.
/// On either side, mix from the local trajectory toward the midpoint
/// with its neighbor, not all the way to that neighbor and then back.
/// This prevents the previous renderer's reversed double crossfade.
pub(super) fn adjacent_boundary_weight(proximity:f64)->f64{
 let x=proximity.clamp(0.,1.);0.5*x*x*(3.-2.*x)
}
fn adjacent_blend(current:f64,neighbor:f64,w:f64)->f64{current+(neighbor-current)*w}
fn nasal_amount(phone:Phone)->f64{use Phone::*;match phone{M|N|NY|NG=>0.84,AN|EN|ON|UN=>0.54,_=>0.0}}
fn stop_or_affricate(phone:Phone)->bool{use Phone::*;matches!(phone,P|T|K|B|D|G|CH|JH)}
/// Original band-limited, asymmetrical open/closing glottal excitation.
/// Recursive harmonics avoid a trigonometric call per partial. A
/// differentiated, spectrally tilted pulse has a quieter opening and a
/// stronger rapid closure rather than the old stationary sawtooth buzz.
pub(super) fn glottal_excitation_pair(phase:f64,pitch:f64,sr:f64,open:f64,source:Option<super::source_articulatory::ExcitationGains>)->(f64,f64){
    let harmonics=((sr*0.43/pitch).floor()as usize).min(64);
    let(step_s,step_c)=(2.*PI*phase).sin_cos();let(delay_s,delay_c)=(2.*PI*open).sin_cos();
    let(mut ss,mut cc)=(step_s,step_c);let(mut ds,mut dc)=(delay_s,delay_c);let mut sum=0.;let mut adjustment=0.;
    for h in 1..=harmonics {let f=h as f64;let frequency=f*pitch;
        // One new shared oscillator, not two waveform clocks or a replay.
        // The independently selected phase-free source operator changes
        // only measured relative harmonic amplitudes in the source branch.
        let open_wave=ss*dc-cc*ds;let tilt=(1.+(frequency/2900.).powi(2)).sqrt();
        let weight=1./(f*tilt);let contribution=(ss-0.42*open_wave)*weight;sum+=contribution;
        if let Some(gain)=source.as_ref().and_then(|g|g.get(h-1)){adjustment+=contribution*(*gain-1.);}
        (ss,cc)=(ss*step_c+cc*step_s,cc*step_c-ss*step_s);
        (ds,dc)=(ds*delay_c+dc*delay_s,dc*delay_c-ds*delay_s);
    }(sum*0.88,(sum+adjustment)*0.88)
}
#[derive(Debug)]
pub struct Synthesizer {
    plan:PronunciationPlan,
    options:SynthesisOptions,
    extents:Vec<(u64,u64)>,
    trajectories:Vec<PhraseTrajectory>,
    total_samples:u64,
    position:u64,
    unit_index:usize,
    phase:f64,
    noise:u64,
    noise_previous:f64,
    resonators:[Resonator;3],
    nasal_resonator:Resonator,
    upper_resonators:[Resonator;2],
    radiation_previous:f64,
    oral_previous:f64,
    voice_mix:f64,
    air_mix:f64,
    cancelled:bool,
    source_articulation:Option<super::source_articulatory::StreamingArticulation>,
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
        let trajectories=phrase_trajectory(&plan,&extents);
        Ok(Self{plan,options,extents,trajectories,total_samples,position:0,unit_index:0,phase:0.0,noise:0x9e3779b97f4a7c15,
            noise_previous:0.0,resonators:[Resonator{y1:0.0,y2:0.0};3],nasal_resonator:Resonator{y1:0.,y2:0.},
            upper_resonators:[Resonator{y1:0.,y2:0.};2],radiation_previous:0.,oral_previous:0.,voice_mix:0.,air_mix:0.,cancelled:false,source_articulation:None})
    }
    pub(super) fn with_source_prosody(plan:PronunciationPlan,options:SynthesisOptions,profile:&super::source_prosody_profile::ProsodyProfile,learn_pitch:bool,learn_gain:bool)->Result<(Self,bool,bool),String>{
        profile.validate()?;let mut synth=Self::with_options(plan,options)?;
        let(actual_pitch,actual_gain)=synth.apply_source_relative_contour(profile,learn_pitch,learn_gain,false)?;Ok((synth,actual_pitch,actual_gain))
    }
    /// Candidate contour transfer onto the same continuous phrase plan.
    /// The incumbent reference is regenerated from exact composed unit
    /// extents; preserve independent semantic/lexical emphasis residuals.
    pub(super) fn apply_source_relative_contour(&mut self,profile:&super::source_prosody_profile::ProsodyProfile,learn_pitch:bool,learn_gain:bool,preserve_semantic_residual:bool)->Result<(bool,bool),String>{
        profile.validate()?;let reference=phrase_trajectory(&self.plan,&self.extents);
        let(mut actual_pitch,mut actual_gain)=(false,false);let mut first=0usize;
        while first<self.plan.units.len(){
            if self.plan.units[first].phone==Phone::Pause{first+=1;continue;}
            let mut last=first;
            while last+1<self.plan.units.len()&&(self.plan.units[last+1].phone!=Phone::Pause||self.plan.units[last+1].duration_ms<70){last+=1;}
            let start=self.extents[first].0;let end=self.extents[last].1;let duration=(end-start).max(1)as f64;
            let after=self.plan.units[last].source_end_byte;let following=self.plan.original_text.get(after..).unwrap_or("").trim_start().chars().next();
            let neutral=!matches!(following,Some('?'|'？'|'!'|'！'|','|';'|':'|'、'|'，'|'；'));
            let median=|mut v:Vec<f64>|{v.sort_by(f64::total_cmp);v[v.len()/2]};
            let baseline_pitch=median(reference[first..=last].iter().flat_map(|t|t.pitch).collect());
            let baseline_gain=median(reference[first..=last].iter().flat_map(|t|t.gain).collect());
            for i in first..=last{
                let a=profile.contour((self.extents[i].0-start)as f64/duration);let b=profile.contour((self.extents[i].1-start)as f64/duration);
                let t=&mut self.trajectories[i];
                // The independent comparison is between relative contours,
                // not their product. Retain the incumbent absolute level
                // and lexical unit stress, replacing only the selected
                // relative trajectory. Neutral-source pitch evidence cannot
                // replace the incumbent explicit question/exclamation shape.
                if learn_pitch&&neutral{
                    let residual=if preserve_semantic_residual{[t.pitch[0]/reference[i].pitch[0].max(0.4),t.pitch[1]/reference[i].pitch[1].max(0.4)]}else{[1.,1.]};
                    t.pitch=[(baseline_pitch*a.0*residual[0]).clamp(0.7,1.4),(baseline_pitch*b.0*residual[1]).clamp(0.7,1.4)];actual_pitch=true;
                }
                if learn_gain{
                    let residual=if preserve_semantic_residual{[t.gain[0]/reference[i].gain[0].max(0.4),t.gain[1]/reference[i].gain[1].max(0.4)]}else{[1.,1.]};
                    t.gain=[(baseline_gain*a.1*residual[0]).clamp(0.45,1.25),(baseline_gain*b.1*residual[1]).clamp(0.45,1.25)];actual_gain=true;
                }
            }first=last+1;
        }
        if !actual_pitch&&!actual_gain{return Err("E_PROSODY_SOURCE: measured contour has no applicable phrase in this utterance".into());}
        if preserve_semantic_residual{self.smooth_connected_expression();}Ok((actual_pitch,actual_gain))
    }
    /// Preserve the source-language pronunciation and lexical stress,
    /// then apply exact semantic clause pacing and relative focus. The same
    /// synthesis sample clock remains continuous across all phrases.
    pub(super) fn with_dialogue_expression(mut plan:PronunciationPlan,rate:u32,expression:&super::source_dialogue_expression::ExpressionPlan)->Result<Self,String>{
        // Boundary silence belongs to an exact existing source pause, not
        // to lexical phonemes. A previous max(existing,target) made source
        // cadence unable to shorten the generic 240 ms punctuation pause;
        // repeated punctuation could impose several complete pauses. Allocate
        // one native phrase silence across the exact trailing punctuation
        // cluster while retaining each original token's source extent.
        let punctuation=plan.tokens.iter().filter(|t|t.punctuation).map(|t|(t.source_start_byte,t.source_end_byte)).collect::<std::collections::BTreeSet<_>>();
        for p in expression.phrases.iter().rev(){
            let at=p.b;let end=plan.units.partition_point(|u|u.source_start_byte<at);let mut first=end;
            while first>0{let u=&plan.units[first-1];if u.phone!=Phone::Pause||u.source_start_byte<p.a||u.source_end_byte>at||!punctuation.contains(&(u.source_start_byte,u.source_end_byte)){break;}first-=1;}
            if first<end{
                let last=plan.units[end-1].source_end_byte;if plan.original_text.get(last..at).is_none_or(|t|!t.chars().all(char::is_whitespace)){continue;}
                // Keep a minimum clear prosodic boundary. The original
                // punctuation extents and all lexical/word pauses survive;
                // only the punctuation-cluster silence is redistributed.
                let count=(end-first)as u32;let floor=if p.boundary=="continuation"{40}else{70};let total=p.pause.max(floor).max(count);
                for (i,u) in plan.units[first..end].iter_mut().enumerate(){u.duration_ms=if i+1==count as usize{1+total.saturating_sub(count)}else{1};}
                continue;
            }
            // Breath and paragraph boundaries without corresponding source
            // punctuation may insert silence only between actual source
            // tokens. Never split one language's lexical phone sequence.
            if !matches!(p.boundary.as_str(),"breath"|"paragraph")||end==0||end==plan.units.len(){continue;}
            if plan.units[end-1].source_end_byte>at||plan.units[end].source_start_byte<at{continue;}
            let language=plan.units[end-1].language;plan.units.insert(end,super::pronunciation::SpeechUnit{phone:Phone::Pause,duration_ms:p.pause,pitch_scale:1.,end_pitch_scale:1.,source_start_byte:at,source_end_byte:at,language});
        }
        for u in &mut plan.units{
            let a=u.source_start_byte;let b=u.source_end_byte;let mut emphasis=expression.accent(a,b);
            if let Some(p)=expression.at(a,b){
                // A proof anchor spanning almost an entire utterance is
                // discourse focus, not a reason to stress every phoneme.
                if let Some(index)=expression.accent_index(a,b){let q=&expression.accents[index];let ratio=(q.b-q.a)as f64/(p.b-p.a).max(1)as f64;emphasis*=1.-0.65*ratio.min(1.);}

                if u.phone!=Phone::Pause{u.duration_ms=((u.duration_ms as f64)*p.duration*(1.+emphasis*0.65)).round().clamp(1.,10000.)as u32;}
            }
        }
        let mut synth=Self::new(plan,rate)?;
        // A lexical token can contain many phones sharing one UTF-8 byte
        // span. Byte offsets therefore cannot express the internal spoken
        // time and previously reset the intonation repeatedly, especially
        // for inflected words and non-Latin scripts. Build phrase and focus
        // trajectories over actual composed sample extents instead.
        let mut phrases=vec![None::<(u64,u64)>;expression.phrases.len()];let mut accents=vec![None::<(u64,u64)>;expression.accents.len()];
        let merge=|extent:&mut Option<(u64,u64)>,sample:(u64,u64)|{*extent=Some((*extent).map_or(sample,|(a,b)|(a.min(sample.0),b.max(sample.1))));};
        for(i,u)in synth.plan.units.iter().enumerate(){if u.phone==Phone::Pause{continue;}
            if let Some(j)=expression.phrase_index(u.source_start_byte,u.source_end_byte){merge(&mut phrases[j],synth.extents[i]);}
            if let Some(j)=expression.accent_index(u.source_start_byte,u.source_end_byte){merge(&mut accents[j],synth.extents[i]);}
        }
        let phase=|sample:u64,(a,b):(u64,u64)|((sample.saturating_sub(a))as f64/(b-a).max(1)as f64).clamp(0.,1.);
        for i in 0..synth.plan.units.len(){
            let u=&synth.plan.units[i];if u.phone==Phone::Pause{continue;}
            let Some(j)=expression.phrase_index(u.source_start_byte,u.source_end_byte)else{continue;};let p=&expression.phrases[j];
            let Some(extent)=phrases[j]else{continue;};let sample=synth.extents[i];let x=phase(sample.0,extent);let y=phase(sample.1,extent);
            let contour=|t:f64|{let tail=((t-0.64)/0.36).clamp(0.,1.);let rise=tail*tail*(3.-2.*tail);match p.contour.as_str(){"held-conditional"=>0.045*rise,"contrast-reset"=>0.045*(1.-t)+0.04*(std::f64::consts::PI*t).sin(),"reorientation"=>0.03*(1.-t)+0.025*(std::f64::consts::PI*t).sin(),"continuing"=>0.035*rise,"open-question"=>0.045*rise,_=>-0.02*rise}};
            let(a,b)=if let Some(a)=expression.accent_index(u.source_start_byte,u.source_end_byte){
                if let Some(accent_extent)=accents[a]{
                    let coverage=(accent_extent.1-accent_extent.0)as f64/(extent.1-extent.0).max(1)as f64;
                    let level=expression.accents[a].emphasis*(1.-0.65*coverage.min(1.));
                    let envelope=|at:u64|{let t=phase(at,accent_extent);level*(0.16+0.84*(std::f64::consts::PI*t).sin().max(0.).powf(0.75))};
                    (envelope(sample.0),envelope(sample.1))
                }else{(0.,0.)}
            }else{(0.,0.)};
            let t=&mut synth.trajectories[i];
            let pitch=|base:f64,pos:f64,accent:f64|{let relative=1.+(base-1.)*p.pitch_range;let register=p.register[0]+(p.register[1]-p.register[0])*pos;(relative*register*(1.+p.pitch_range*(contour(pos)+accent))).clamp(0.70,1.42)};
            t.pitch[0]=pitch(t.pitch[0],x,a);t.pitch[1]=pitch(t.pitch[1],y,b);
            t.gain[0]=(t.gain[0]*p.gain_scale*(1.+a*0.65)).clamp(0.45,1.25);t.gain[1]=(t.gain[1]*p.gain_scale*(1.+b*0.65)).clamp(0.45,1.25);
            t.air[0]=(t.air[0]*p.air_scale).clamp(0.005,0.12);t.air[1]=(t.air[1]*p.air_scale).clamp(0.005,0.12);
        }synth.smooth_connected_expression();Ok(synth)
    }
    /// Jointly smooth adjacent relative expression trajectories at actual
    /// connected-source boundaries. Breath and punctuation retain their
    /// separate reset; lexical stress remains a separate multiplicative
    /// source-language control.
    fn smooth_connected_expression(&mut self){
        if self.trajectories.len()<2{return;}
        for i in 1..self.trajectories.len(){if self.plan.units[i-1].phone==Phone::Pause||self.plan.units[i].phone==Phone::Pause{continue;}
            let (left,right)=self.trajectories.split_at_mut(i);let a=&mut left[i-1];let b=&mut right[0];
            let pitch=(a.pitch[1]*b.pitch[0]).max(0.04).sqrt().clamp(0.70,1.42);let gain=(a.gain[1]*b.gain[0]).max(0.04).sqrt().clamp(0.45,1.25);let air=(a.air[1]+b.air[0])*0.5;
            a.pitch[1]=pitch;b.pitch[0]=pitch;a.gain[1]=gain;b.gain[0]=gain;a.air[1]=air;b.air[0]=air;
        }
    }
    pub(super) fn dialogue_expression_timing(&self,expression:&super::source_dialogue_expression::ExpressionPlan)->serde_json::Value{
        self.dialogue_expression_timing_at(expression,&self.extents,self.sample_rate(),self.total_samples())
    }
    fn dialogue_expression_timing_at(&self,expression:&super::source_dialogue_expression::ExpressionPlan,extents:&[(u64,u64)],output_rate:u32,output_total:u64)->serde_json::Value{
        let mut phrases=vec![None::<(u64,u64)>;expression.phrases.len()];let mut accents=vec![None::<(u64,u64)>;expression.accents.len()];let mut boundary_silence=vec![0u64;expression.phrases.len()];
        let punctuation=self.plan.tokens.iter().filter(|t|t.punctuation).map(|t|(t.source_start_byte,t.source_end_byte)).collect::<std::collections::BTreeSet<_>>();
        let merge=|extent:&mut Option<(u64,u64)>,sample:(u64,u64)|{*extent=Some((*extent).map_or(sample,|(a,b)|(a.min(sample.0),b.max(sample.1))));};
        for(i,u)in self.plan.units.iter().enumerate(){if u.phone==Phone::Pause{
            let a=u.source_start_byte;let b=u.source_end_byte;let frames=extents[i].1-extents[i].0;
            let j=if a==b{expression.phrases.iter().position(|p|p.b==a&&matches!(p.boundary.as_str(),"breath"|"paragraph"))}else if punctuation.contains(&(a,b)){expression.phrase_index(a,b)}else{None};
            if let Some(j)=j{let p=&expression.phrases[j];if a==b||self.plan.original_text.get(b..p.b).is_some_and(|t|t.chars().all(|c|c.is_whitespace()||!c.is_alphanumeric())){boundary_silence[j]=boundary_silence[j].saturating_add(frames);}}
            continue;}
            if let Some(j)=expression.phrase_index(u.source_start_byte,u.source_end_byte){merge(&mut phrases[j],extents[i]);}
            if let Some(j)=expression.accent_index(u.source_start_byte,u.source_end_byte){merge(&mut accents[j],extents[i]);}
        }
        let mut rows=Vec::new();let mut appraisal=0usize;let mut preference=0usize;
        for(i,(p,extent))in expression.phrases.iter().zip(phrases).enumerate(){if let Some((a,b))=extent{
            appraisal+=usize::from(p.appraisal_applied);preference+=usize::from(p.owner_speech_preference_applied);rows.push(serde_json::json!({"actualSourceStartByte":p.a,"actualSourceEndByte":p.b,"actualPlannedFirstPcmFrame":a,"actualPlannedEndExclusivePcmFrame":b,"conditionalSemanticPhraseContour":p.contour,"actualSourceCognitiveAppraisalApplied":p.appraisal_applied,"actualSourceDiscourseRegisterApplied":p.discourse_register_applied,"actualSourceDiscourseRegister":p.register,"actualSourceSpeechPreferenceApplied":p.owner_speech_preference_applied,"actualPlannedBoundarySilenceFrames":boundary_silence[i],"actualSemanticBoundarySilenceTargetMs":p.pause,"actualPlannedRelativeDurationScale":p.duration,"actualPlannedRelativeGainScale":p.gain_scale,"actualPlannedRelativePitchExcursionScale":p.pitch_range}));
        }}
        let mut focus=Vec::new();for(p,extent)in expression.accents.iter().zip(accents){if let Some((a,b))=extent{focus.push(serde_json::json!({"actualSourceStartByte":p.a,"actualSourceEndByte":p.b,"actualPlannedFirstPcmFrame":a,"actualPlannedEndExclusivePcmFrame":b}));}}
        serde_json::json!({"schema":"asterion.control.native-expression-phrase-clock/1","actualExpressionReceiptSha256":expression.receipt_sha,"actualSpeakableTextSha256":super::scorer::sha256(self.plan.original_text.as_bytes()),"actualOutputSampleRateHz":output_rate,"actualOutputTotalPcmFrames":output_total,"actualAppliedSemanticPhraseCount":rows.len(),"actualAppliedMeaningFocusCount":focus.len(),"actualSourceCognitiveAppraisalPhraseCount":appraisal,"actualSourceSpeechPreferenceAdjustedPhraseCount":preference,"actualPlannedPhrasePcmExtents":rows,"actualPlannedMeaningFocusPcmExtents":focus,"actualExpressionTrajectoryUsesSynthesizedSampleClock":true,"actualPlaybackOrSpeechComprehensionEstablished":false})
    }
    pub(super) fn apply_source_articulation(&mut self,model:&super::source_articulatory::Articulation,memory:u64)->Result<serde_json::Value,String>{
        if self.position!=0||self.sample_rate()!=16000{return Err("E_SOURCE_ARTICULATION: original 16kHz spectral coordinates and initial speech clock required".into());}
        let (stream,receipt)=model.stream(&self.plan,memory)?;self.source_articulation=Some(stream);Ok(receipt)
    }
    pub fn acoustic_mechanism_revision(&self)->&'static str{if self.source_articulation.as_ref().is_some_and(|stream|stream.has_excitation()){"native-source-acquired-articulatory-excitation-stream/3"}else if self.source_articulation.is_some(){"native-source-acquired-articulatory-stream/2"}else{"native-articulatory-source-filter-phrase-continuity/3"}}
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
        if let Some(stream)=&mut self.source_articulation{stream.retire();}
        for filter in &mut self.resonators{filter.reset();}
        for filter in &mut self.upper_resonators{filter.reset();}self.nasal_resonator.reset();
        self.phase=0.0;self.noise_previous=0.0;self.radiation_previous=0.;self.oral_previous=0.;self.voice_mix=0.;self.air_mix=0.;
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
            if let Some(stream)=&mut self.source_articulation{stream.retire();}
            // No residual ringing after pause admission. Stop flush happens in
            // the playback owner and does not rely on this envelope.
            for filter in &mut self.resonators{filter.reset();}
            for filter in &mut self.upper_resonators{filter.reset();}self.nasal_resonator.reset();
            self.noise_previous=0.0;self.radiation_previous=0.;self.oral_previous=0.;self.voice_mix=0.;self.air_mix=0.;return 0.0;
        }
        let t=offset as f64/count as f64;
        let sr=self.options.sample_rate as f64;
        let mut target=targets(phone,t);
        let trajectory=self.trajectories[index];
        let mut nasal=nasal_amount(phone);
        let mut pitch_factor=(unit.pitch_scale*(1.0-t)+unit.end_pitch_scale*t)*interpolate(trajectory.pitch,t);
        let mut emphasis=(unit.pitch_scale-0.99).clamp(-0.2,0.22);
        let mut phrase_gain=interpolate(trajectory.gain,t);
        let mut phrase_air=interpolate(trajectory.air,t);
        // Both rendered units approach the same original boundary knot.
        // Adjust the complete filter (not only formant center frequency)
        // and the independent pitch trajectory without smearing stop
        // bursts or erasing the individual phone's interior evidence.
        let transition=(sr*0.015).min(count as f64*0.25);
        if let Some(previous)=index.checked_sub(1).and_then(|i|self.plan.units.get(i)).filter(|u|u.phone!=Phone::Pause&&(offset as f64)<transition){
            let w=adjacent_boundary_weight(1.-offset as f64/transition);
            target.blend_neighbor(targets(previous.phone,1.),w);
            nasal=adjacent_blend(nasal,nasal_amount(previous.phone),w);
            pitch_factor=adjacent_blend(pitch_factor,previous.end_pitch_scale*self.trajectories[index-1].pitch[1],w);
            emphasis=adjacent_blend(emphasis,(previous.pitch_scale-0.99).clamp(-0.2,0.22),w);
            phrase_gain=adjacent_blend(phrase_gain,self.trajectories[index-1].gain[1],w);
            phrase_air=adjacent_blend(phrase_air,self.trajectories[index-1].air[1],w);
        }
        if let Some(next)=self.plan.units.get(index+1).filter(|u|u.phone!=Phone::Pause&&((count-offset)as f64)<transition){
            let w=adjacent_boundary_weight(1.-(count-offset)as f64/transition);
            target.blend_neighbor(targets(next.phone,0.),w);
            nasal=adjacent_blend(nasal,nasal_amount(next.phone),w);
            pitch_factor=adjacent_blend(pitch_factor,next.pitch_scale*self.trajectories[index+1].pitch[0],w);
            emphasis=adjacent_blend(emphasis,(next.pitch_scale-0.99).clamp(-0.2,0.22),w);
            phrase_gain=adjacent_blend(phrase_gain,self.trajectories[index+1].gain[0],w);
            phrase_air=adjacent_blend(phrase_air,self.trajectories[index+1].air[0],w);
        }
        let formants=target.formants;
        let pitch=(self.options.pitch_hz*pitch_factor).clamp(50.,360.);
        // Small deterministic cycle variation on the actual stream clock is
        // not random transcript or speaker inference.
        let cycle_variation=1.+0.002*(2.*PI*self.position as f64/sr*2.7).sin();
        self.phase=(self.phase+pitch*cycle_variation/sr).fract();

        let excitation_gains=self.source_articulation.as_ref().and_then(|stream|stream.excitation_gains(index,t));let(voiced,source_voiced)=glottal_excitation_pair(self.phase,pitch,sr,(0.62-0.20*emphasis).clamp(0.54,0.69),excitation_gains);
        self.noise^=self.noise<<13;self.noise^=self.noise>>7;self.noise^=self.noise<<17;
        let noise=(self.noise as u32 as f64/u32::MAX as f64)*2.0-1.0;
        let high_noise=noise-self.noise_previous;self.noise_previous=noise;
        let (voicing,friction,burst)=excitation(phone,t);
        // Connected-speech transitions preserve the glottal and noise state
        // instead of inserting a zero-amplitude gap at every phone boundary.
        let smoothing=(1.-(-1./(sr*0.007)).exp()).clamp(0.,1.);
        let airflow=friction+phrase_air*voicing;
        if stop_or_affricate(phone)&&voicing<0.2&&t<0.35{self.voice_mix*=1.-smoothing*2.;}
        self.voice_mix+=(voicing-self.voice_mix)*smoothing;
        self.air_mix+=(airflow-self.air_mix)*smoothing;
        let source=voiced*self.voice_mix+noise*self.air_mix;
        let mut oral=0.0;
        for k in 0..3 {
            let frequency=formants[k].min(sr*0.45);
            oral+=self.resonators[k].run(source,frequency,target.bandwidths[k],sr)*target.gains[k];
        }
        let upper_source=source*(0.8-0.55*nasal);
        let tract_color=(formants[2]-2500.)*0.15;
        let upper=self.upper_resonators[0].run(upper_source,(3550.+tract_color).min(sr*0.43),300.,sr)*0.14
            +self.upper_resonators[1].run(upper_source,(4650.+tract_color).min(sr*0.46),450.,sr)*0.075;
        let nasal_branch=self.nasal_resonator.run(source,(270.+nasal*30.).min(sr*0.4),85.+nasal*40.,sr);
        // A separate lossy nasal path and attenuated oral high-frequency path
        // distinguish nasal coupling from simply lowering every formant.
        let oral_tilt=oral-0.26*nasal*self.oral_previous;self.oral_previous=oral;
        let mixed=oral_tilt*(1.-0.45*nasal)+nasal_branch*nasal*0.44+upper;
        let radiation=mixed-0.19*self.radiation_previous;self.radiation_previous=mixed;
        let direct_noise=high_noise*(target.noise_gain*self.air_mix+burst);
        let ramp=(sr*0.009).min(count as f64/2.0).max(1.0);
        let onset=if index==0||self.plan.units[index-1].phone==Phone::Pause{(offset as f64/ramp).min(1.)}else{1.};
        let release=if index+1>=self.plan.units.len()||self.plan.units[index+1].phone==Phone::Pause{((count-offset)as f64/ramp).min(1.)}else{1.};
        let envelope=onset*release*phrase_gain*(1.+0.07*emphasis);
        // Soft limiting avoids discontinuous clipping when consonant bursts
        // overlap a decaying vowel formant.
        let neutral=((radiation*1.48+direct_noise)*self.options.amplitude*envelope).tanh();
        if let Some(stream)=&mut self.source_articulation{stream.sample(index,t,offset,source_voiced,noise,neutral,envelope*self.options.amplitude)}else{neutral}
    }
}

/// A finite *generated* utterance has known continuous silence outside
/// its planned clock. This is different from resampling microphone evidence:
/// here no unobserved source frames or voice samples are invented. Render
/// learned spectral coordinates at their actual 16 kHz rate, then present
/// the same generated duration on an arbitrary admitted output sample clock.
struct GeneratedRateConversion{
 output_rate:u32,source_rate:u32,output_total:u64,output_position:u64,
 history:std::collections::VecDeque<i16>,history_start:u64,
 phases:std::collections::BTreeMap<u32,Vec<f64>>,phase_order:std::collections::VecDeque<u32>,
 phase_cache_bytes:u64,phase_cache_budget:u64
}
impl GeneratedRateConversion{
 const RADIUS:i64=48;
 fn new(source_rate:u32,output_rate:u32,source_total:u64,memory:u64)->Result<Self,String>{
  if !(8000..=48_000).contains(&output_rate)||source_rate==0{return Err("E_AUDIO_FORMAT: generated voice output sample clock".into());}
  let output_total=Self::map_clock(source_total,source_rate,output_rate)?;
  Ok(Self{output_rate,source_rate,output_total,output_position:0,history:std::collections::VecDeque::with_capacity(2*Self::RADIUS as usize+260),history_start:0,phases:Default::default(),phase_order:Default::default(),phase_cache_bytes:0,phase_cache_budget:memory/32})
 }
 fn map_clock(at:u64,source:u32,output:u32)->Result<u64,String>{
  u64::try_from((at as u128*output as u128).div_ceil(source as u128)).map_err(|_|"E_AUDIO_CLOCK: generated output clock overflow".into())
 }
 fn coefficients(&self,phase:u32)->Vec<f64>{
  let fraction=phase as f64/self.output_rate as f64;let radius=Self::RADIUS as f64;
  let cutoff=0.45*(self.output_rate as f64/self.source_rate as f64).min(1.0);
  let mut weights=(-Self::RADIUS..=Self::RADIUS).map(|tap|{
   let distance=tap as f64-fraction;if distance.abs()>radius{return 0.;}
   let window=0.42+0.5*(PI*distance/radius).cos()+0.08*(2.*PI*distance/radius).cos();
   let angle=2.*PI*cutoff*distance;2.*cutoff*(if angle.abs()<1e-14{1.}else{angle.sin()/angle})*window
  }).collect::<Vec<_>>();
  let sum=weights.iter().sum::<f64>();for w in &mut weights{*w/=sum;}weights
 }
 fn convolve(&self,center:i64,source_total:u64,weights:&[f64])->Result<i16,String>{
  let mut output=0.;for(i,w)in weights.iter().enumerate(){let at=center+i as i64-Self::RADIUS;
   if at<0||at as u64>=source_total{continue;}let at=at as u64;
   let index=at.checked_sub(self.history_start).ok_or("E_AUDIO_CLOCK: generated source history retired too early")? as usize;
   let sample=*self.history.get(index).ok_or("E_AUDIO_CLOCK: generated source window incomplete")?;
   output+=*w*(sample as f64/32768.);
  }if !output.is_finite(){return Err("E_AUDIO: nonfinite generated output conversion".into());}
  Ok((output*32768.).round().clamp(i16::MIN as f64,i16::MAX as f64)as i16)
 }
 fn sample(&mut self,inner:&mut Synthesizer,stop:&AtomicBool)->Result<i16,String>{
  if stop.load(Ordering::Acquire){return Err("E_CANCELLED: generated voice output conversion".into());}
  let position=self.output_position as u128*self.source_rate as u128;let center=(position/self.output_rate as u128)as i64;let phase=(position%self.output_rate as u128)as u32;
  let total=inner.total_samples();let wanted=((center+Self::RADIUS+1)as u64).min(total);
  let left=(center-Self::RADIUS).max(0)as u64;
  while self.history_start<left&&!self.history.is_empty(){self.history.pop_front();self.history_start+=1;}
  while inner.generated_samples()<wanted{
   let source_position=inner.generated_samples();let remaining=(total-source_position)as usize;
   let count=remaining.min(((wanted-source_position)as usize).max(256)).min(inner.sample_rate()as usize/5);
   let chunk=inner.next_chunk(count,stop)?;
   if chunk.first_sample!=source_position||chunk.samples.is_empty(){return Err("E_AUDIO_CLOCK: native generated source conversion continuity".into());}
   if self.history.is_empty(){self.history_start=source_position;}
   if self.history_start.saturating_add(self.history.len()as u64)!=source_position{return Err("E_AUDIO_CLOCK: native generated source history discontinuity".into());}
   self.history.extend(chunk.samples);
  }
  let sample=if let Some(row)=self.phases.get(&phase){self.convolve(center,total,row)?}else{
   let row=self.coefficients(phase);let value=self.convolve(center,total,&row)?;
   let extent=(row.capacity()as u64).saturating_mul(8).saturating_add(128);
   if extent<=self.phase_cache_budget{
    while self.phase_cache_bytes.saturating_add(extent)>self.phase_cache_budget{let Some(old)=self.phase_order.pop_front()else{break;};if let Some(row)=self.phases.remove(&old){self.phase_cache_bytes=self.phase_cache_bytes.saturating_sub((row.capacity()as u64).saturating_mul(8).saturating_add(128));}}
    self.phase_cache_bytes=self.phase_cache_bytes.saturating_add(extent);self.phases.insert(phase,row);self.phase_order.push_back(phase);
   }
   value
  };
  self.output_position+=1;Ok(sample)
 }
 fn retire(&mut self){self.history.clear();self.phases.clear();self.phase_order.clear();self.phase_cache_bytes=0;}
}
/// Session-facing rendering keeps the same phoneme, cancellation and WAV
/// clock contract at the requested device rate. Identity-rate rendering
/// delegates bit-for-bit to the incumbent synthesizer.
pub(super) struct SessionSynthesis{inner:Synthesizer,conversion:Option<GeneratedRateConversion>,output_extents:Vec<(u64,u64)>}
impl SessionSynthesis{
 pub(super) fn new(inner:Synthesizer,output_rate:u32,memory:u64)->Result<Self,String>{
  let source_rate=inner.sample_rate();
  if source_rate==output_rate{return Ok(Self{inner,conversion:None,output_extents:Vec::new()});}
  let needed=(inner.extents.len()as u64).saturating_mul(16).saturating_add(8192);if needed>memory/2{return Err("E_RESOURCE: native voice output physical clock extent".into());}
  let extents=inner.extents.iter().map(|&(a,b)|Ok((GeneratedRateConversion::map_clock(a,source_rate,output_rate)?,GeneratedRateConversion::map_clock(b,source_rate,output_rate)?))).collect::<Result<Vec<_>,String>>()?;
  let conversion=GeneratedRateConversion::new(source_rate,output_rate,inner.total_samples(),memory)?;
  Ok(Self{inner,conversion:Some(conversion),output_extents:extents})
 }
 pub(super) fn sample_rate(&self)->u32{self.conversion.as_ref().map_or_else(||self.inner.sample_rate(),|c|c.output_rate)}
 pub(super) fn total_samples(&self)->u64{self.conversion.as_ref().map_or_else(||self.inner.total_samples(),|c|c.output_total)}
 pub(super) fn plan(&self)->&PronunciationPlan{self.inner.plan()}
 pub(super) fn acoustic_mechanism_revision(&self)->&'static str{self.inner.acoustic_mechanism_revision()}
 pub(super) fn dialogue_expression_timing(&self,expression:&super::source_dialogue_expression::ExpressionPlan)->serde_json::Value{
  if self.conversion.is_none(){self.inner.dialogue_expression_timing(expression)}else{self.inner.dialogue_expression_timing_at(expression,&self.output_extents,self.sample_rate(),self.total_samples())}
 }
 pub(super) fn conversion_receipt(&self)->serde_json::Value{
  self.conversion.as_ref().map_or(serde_json::Value::Null,|c|serde_json::json!({"actualOriginalSynthesisSampleRateHz":c.source_rate,"actualRequestedOutputSampleRateHz":c.output_rate,"actualOriginalGeneratedPcmFrames":self.inner.total_samples(),"actualOutputPcmFrames":c.output_total,"actualRationalOriginalClockMapping":true,"actualGeneratedOnlyBandlimitedConversion":true,"actualOriginalAudioReplayOrNewCaptureAuthorized":false}))
 }
 pub(super) fn next_chunk(&mut self,maximum_samples:usize,stop:&AtomicBool)->Result<AudioChunk,String>{
  if self.conversion.is_none(){return self.inner.next_chunk(maximum_samples,stop);}
  let c=self.conversion.as_mut().unwrap();
  if self.inner.cancelled()||stop.load(Ordering::Acquire){self.inner.cancel();c.retire();return Err("E_CANCELLED: generated voice output retired".into());}
  if maximum_samples==0||maximum_samples>c.output_rate as usize/5{return Err("E_LIMIT: synthesis chunk must contain 1..200ms of samples".into());}
  let first=c.output_position;let length=maximum_samples.min(c.output_total.saturating_sub(first)as usize);let mut samples=Vec::with_capacity(length);
  for _ in 0..length{match c.sample(&mut self.inner,stop){Ok(sample)=>samples.push(sample),Err(e)=>{self.inner.cancel();c.retire();return Err(e);}}}
  if stop.load(Ordering::Acquire){self.inner.cancel();c.retire();return Err("E_CANCELLED: generated voice output retired before publication".into());}
  let end=c.output_position;let mut phones=Vec::new();if end>first{let begin=self.output_extents.partition_point(|&(_,b)|b<=first);
   for (i,&(a,b))in self.output_extents.iter().enumerate().skip(begin).take_while(|(_,r)|r.0<end){let unit=&self.inner.plan.units[i];phones.push(PhonemeTiming{phone:unit.phone,first_sample:a,end_sample:b,source_start_byte:unit.source_start_byte,source_end_byte:unit.source_end_byte});}
  }
  let done=end==c.output_total;if done{c.retire();}
  Ok(AudioChunk{sample_rate:c.output_rate,first_sample:first,samples,finished:done,phonemes:phones})
 }
}

#[derive(Clone,Copy)]
struct Target{formants:[f64;3],bandwidths:[f64;3],gains:[f64;3],noise_gain:f64}
impl Target{
 fn blend_neighbor(&mut self,neighbor:Self,w:f64){
  for k in 0..3{self.formants[k]=adjacent_blend(self.formants[k],neighbor.formants[k],w);self.bandwidths[k]=adjacent_blend(self.bandwidths[k],neighbor.bandwidths[k],w);self.gains[k]=adjacent_blend(self.gains[k],neighbor.gains[k],w);}
  self.noise_gain=adjacent_blend(self.noise_gain,neighbor.noise_gain,w);
 }
}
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
