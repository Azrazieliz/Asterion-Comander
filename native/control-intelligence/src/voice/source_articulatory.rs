//! Neutral source-acquired articulatory candidate. Aggregate short-term
//! vocal-tract estimates across admitted original human recordings; no
//! waveform samples, individual speaker state, external model, or copied voice.
//! Alignment is a model hypothesis; rendering remains experimental.
use super::{source_phonetic_hmm::Model,pronunciation::{PronunciationPlan,Phone},scorer};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::BTreeMap;
#[path="source_contextual_articulation.rs"]mod contextual;
const ORDER:usize=16;
const HOP:usize=320;
const RATE:u32=16_000;
#[derive(Clone,Serialize,Deserialize)]
struct Phase{frames:u64,reflection:[f64;ORDER],periodicity:f64,relative_power:f64}
impl Default for Phase{fn default()->Self{Self{frames:0,reflection:[0.;ORDER],periodicity:0.,relative_power:0.}}}
#[derive(Clone,Serialize,Deserialize)]
struct PhoneAggregate{phases:[Phase;2],segments:u64}
impl Default for PhoneAggregate{fn default()->Self{Self{phases:[Phase::default(),Phase::default()],segments:0}}}
#[derive(Clone,Serialize,Deserialize)]
pub struct Articulation{schema:String,pub fit_plan_sha256:String,pub acoustic_model_sha256:String,pub original_source_rows:u64,pub observed_frames:u64,phones:BTreeMap<String,PhoneAggregate>,#[serde(default,skip_serializing_if="contextual::Bank::is_empty")]contexts:contextual::Bank}
fn pin(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
fn frame_stats(samples:&[i16],utterance_power:f64)->Option<([f64;ORDER],f64,f64)>{
 if samples.len()<ORDER*4{return None;}
 let mean=samples.iter().map(|v|*v as f64/32768.).sum::<f64>()/samples.len()as f64;
 let x=samples.iter().map(|v|*v as f64/32768.-mean).collect::<Vec<_>>();
 let power=x.iter().map(|v|v*v).sum::<f64>()/x.len()as f64;
 if !power.is_finite()||power<1e-8{return None;}
 let y=(0..x.len()).map(|i|{
  let window=0.54-0.46*(2.*std::f64::consts::PI*i as f64/(x.len()-1)as f64).cos();
  (x[i]-if i>0{0.95*x[i-1]}else{0.})*window
 }).collect::<Vec<_>>();
 let mut corr=[0.;ORDER+1];for k in 0..=ORDER{corr[k]=y[k..].iter().zip(&y[..y.len()-k]).map(|(a,b)|a*b).sum();}
 if corr[0]<1e-9{return None;}
 // Levinson-Durbin in reflection coordinates ensures stable individual
 // filters; averaging bounded coefficients preserves that stability.
 let mut a=[0.;ORDER];let mut kappa=[0.;ORDER];let mut residual=corr[0]*1.0001;
 for i in 0..ORDER{
  let k=((corr[i+1]-(0..i).map(|j|a[j]*corr[i-j]).sum::<f64>())/residual.max(1e-10)).clamp(-0.94,0.94);
  let old=a;for j in 0..i{a[j]=old[j]-k*old[i-j-1];}a[i]=k;kappa[i]=k;residual*=1.-k*k;
 }
 let mut periodic:f64=0.;for lag in 40..=192.min(x.len()/2){let pairs=x[lag..].iter().zip(&x[..x.len()-lag]);let (dot,a,b)=pairs.fold((0.,0.,0.),|(d,a,b),(x,y)|(d+x*y,a+x*x,b+y*y));periodic=periodic.max((dot/(a*b).sqrt().max(1e-10)).clamp(0.,1.));}
 Some((kappa,periodic,(power/utterance_power.max(1e-8)).clamp(0.01,12.)))
}
fn coefficients(reflection:[f64;ORDER])->[f64;ORDER]{let mut a=[0.;ORDER];for i in 0..ORDER{let k=reflection[i].clamp(-0.94,0.94);let old=a;for j in 0..i{a[j]=old[j]-k*old[i-j-1];}a[i]=k;}a}
impl Articulation{
 pub fn acquire(plan_pin:String,model_pin:String)->Result<Self,String>{
  if !pin(&plan_pin)||!pin(&model_pin){return Err("E_SOURCE_ARTICULATION: exact original plan and acoustic candidate required".into());}
  Ok(Self{schema:"asterion.control.source-articulation/1".into(),fit_plan_sha256:plan_pin,acoustic_model_sha256:model_pin,original_source_rows:0,observed_frames:0,phones:BTreeMap::new(),contexts:contextual::Bank::default()})
 }
 pub fn observe(&mut self,model:&Model,pcm:&[i16],text:&str)->Result<(),String>{
  if self.contexts.consolidated()||model.fit_plan_sha256!=self.fit_plan_sha256||pcm.is_empty(){return Err("E_SOURCE_ARTICULATION: changed original acoustic cohort".into());}
  let labels=model.articulation_alignment(pcm,text)?;
  if labels.len()!=pcm.len().div_ceil(HOP){return Err("E_SOURCE_ARTICULATION: changed observed frame extent".into());}
  let mean=pcm.iter().map(|v|*v as f64/32768.).sum::<f64>()/pcm.len()as f64;
  let power=pcm.iter().map(|v|(*v as f64/32768.-mean).powi(2)).sum::<f64>()/pcm.len()as f64;
  let stats=(0..labels.len()).map(|i|{let start=i*HOP;let end=(start+HOP).min(pcm.len());frame_stats(&pcm[start..end],power)}).collect::<Vec<_>>();self.contexts.observe(pcm,text,&labels,&stats);
  let mut previous:Option<(String,usize)>=None;
  for (i,(phone,phase)) in labels.into_iter().enumerate(){
   let Some(p)=phone else{previous=None;continue;};
   let row=self.phones.entry(p.clone()).or_default();
   if previous.as_ref().is_none_or(|(q,v)|q!=&p||*v==1&&phase==0){row.segments+=1;}
   previous=Some((p,phase));
   let Some((r,period,power))=stats[i] else{continue;};
   let agg=&mut row.phases[phase];agg.frames+=1;self.observed_frames+=1;
   let inv=1./agg.frames as f64;
   for j in 0..ORDER{agg.reflection[j]+=(r[j]-agg.reflection[j])*inv;}
   agg.periodicity+=(period-agg.periodicity)*inv;agg.relative_power+=(power-agg.relative_power)*inv;
  }
  self.original_source_rows+=1;Ok(())
 }
 pub fn consolidate_contexts(&mut self)->Result<(),String>{self.contexts.consolidate();self.validate()}
 pub fn validate(&self)->Result<(),String>{
  if self.schema!="asterion.control.source-articulation/1"||!pin(&self.fit_plan_sha256)||!pin(&self.acoustic_model_sha256)||self.phones.is_empty()||self.original_source_rows==0||self.observed_frames==0{return Err("E_SOURCE_ARTICULATION: exact nonempty source-articulation candidate required".into());}
  let mut total=0u64;for (phone,row) in &self.phones{if serde_json::from_value::<Phone>(json!(phone)).ok().is_none_or(|p|p==Phone::Pause)||row.segments==0{return Err("E_SOURCE_ARTICULATION: invalid phone aggregate".into());}
   for p in &row.phases{total=total.checked_add(p.frames).ok_or("E_RESOURCE: source-frame count overflow")?;if p.reflection.iter().any(|x|!x.is_finite()||x.abs()>0.940001)||!p.periodicity.is_finite()||!(0.0..=1.0).contains(&p.periodicity)||!p.relative_power.is_finite()||!(0.0..=12.0).contains(&p.relative_power){return Err("E_SOURCE_ARTICULATION: invalid aggregate".into());}}
  }if total!=self.observed_frames{return Err("E_SOURCE_ARTICULATION: incomplete original frame accounting".into());}self.contexts.validate()?;Ok(())
 }
 pub fn summary(&self)->Value{json!({"sourcePhonePhases":self.phones.values().map(|v|v.phases.iter().filter(|x|x.frames>0).count()).sum::<usize>(),"sourcePhoneInventory":self.phones.len(),"actualOriginalSourceRows":self.original_source_rows,"actualObservedAcousticFrames":self.observed_frames,"actualSourceContextualArticulatoryBank":self.contexts.summary(),"rawWaveformsRetained":false,"speakerIdentityAcquired":false,"goldTimingAvailable":false,"speechIntelligibilityEstablished":false,"activationAuthorized":false})}
 /// Render a new waveform from aggregate stable spectral envelopes. No
 /// original recording is available at rendering time. All phone spans
 /// use the original pronunciation plan's source positions.
 pub fn render(&self,plan:&PronunciationPlan,pitch_hz:f64)->Result<(Vec<i16>,Value),String>{
  self.validate()?;if plan.units.is_empty()||plan.units.len()>4096||!pitch_hz.is_finite()||!(80.0..=250.0).contains(&pitch_hz){return Err("E_SOURCE_ARTICULATION: bounded generic text plan and pitch required".into());}
  let mut result=vec![];let mut clock=0usize;let mut phase_clock=0f64;let mut rng=0x9e3779b97f4a7c15u64;
  let mut history=[0.;ORDER];let mut inverse_emphasis=0.;let mut manifest=vec![];
  for (unit_index,unit) in plan.units.iter().enumerate(){
   if unit.duration_ms==0||unit.duration_ms>10_000||!unit.pitch_scale.is_finite()||!unit.end_pitch_scale.is_finite()||!(0.5..=2.0).contains(&unit.pitch_scale)||!(0.5..=2.0).contains(&unit.end_pitch_scale){return Err("E_SOURCE_ARTICULATION: invalid source unit extent".into());}
   if unit.phone==Phone::Pause{let n=unit.duration_ms as usize*16;clock=clock.checked_add(n).filter(|v|*v<=RATE as usize*300).ok_or("E_RESOURCE: candidate audio duration")?;result.resize(clock,0);history.fill(0.);inverse_emphasis=0.;continue;}
   let key=format!("{:?}",unit.phone);
   let Some(row)=self.phones.get(&key)else{return Err(format!("E_SOURCE_ARTICULATION: original source has no admissible phase for {key}"));};
   if row.phases.iter().any(|v|v.frames<8){return Err(format!("E_SOURCE_ARTICULATION: insufficient original phase evidence for {key}"));}
   let left=unit_index.checked_sub(1).and_then(|i|plan.units.get(i)).filter(|u|u.phone!=Phone::Pause).map(|u|format!("{:?}",u.phone)).unwrap_or_else(||"boundary".into());let right=plan.units.get(unit_index+1).filter(|u|u.phone!=Phone::Pause).map(|u|format!("{:?}",u.phone)).unwrap_or_else(||"boundary".into());let context=self.contexts.select(&key,&left,&right);let observed=context.as_ref().map(|(p,_)|p.duration_ms()).unwrap_or_else(||(row.phases.iter().map(|p|p.frames).sum::<u64>()as f64/row.segments as f64*20.).clamp(25.,400.));
   // Retain original stress/punctuation plan but adapt duration by measured
   // population articulation. No speaker pitch statistics are imported.
   let ms=(0.65*observed+0.35*unit.duration_ms as f64).clamp(20.,400.);let n=(ms*16.).round()as usize;
   let start=clock;clock=clock.checked_add(n).filter(|v|*v<=RATE as usize*300).ok_or("E_RESOURCE: candidate audio duration")?;
   let ratio=(row.phases[0].frames as f64/row.phases.iter().map(|p|p.frames).sum::<u64>()as f64).clamp(0.15,0.85);
   let mut local=[0.;ORDER];
   for i in 0..n{
    let t=i as f64/n as f64;let(a,b,mix)=if let Some((profile,_))=&context{profile.interp(t)}else{(&row.phases[0],&row.phases[1],((t-ratio)*8.+0.5).clamp(0.,1.))};
    if i%64==0{let r=std::array::from_fn(|j|a.reflection[j]*(1.-mix)+b.reflection[j]*mix);local=coefficients(r);}
    let pitch=pitch_hz*(unit.pitch_scale*(1.-t)+unit.end_pitch_scale*t);
    phase_clock=(phase_clock+pitch/RATE as f64).fract();
    // Generic monotone pulse plus independently generated aperiodic energy,
    // voiced mixture estimated from population periodicity. Not original PCM.
    let periodic=(a.periodicity*(1.-mix)+b.periodicity*mix).clamp(0.02,0.98);
    rng^=rng<<13;rng^=rng>>7;rng^=rng<<17;let noise=(rng as u32 as f64/u32::MAX as f64)*2.-1.;
    let pulse=if phase_clock<0.44{(std::f64::consts::PI*phase_clock/0.44).sin()}else{0.};
    let gain=(a.relative_power*(1.-mix)+b.relative_power*mix).sqrt().clamp(0.1,2.4);
    let onset=if left=="boundary"{(i as f64/100.).min(1.)}else{1.};let release=if right=="boundary"{((n-i)as f64/100.).min(1.)}else{1.};let envelope=onset.min(release).max(0.);
    let excitation=(periodic*pulse+(1.-periodic)*noise)*gain*0.02*envelope;
    let predicted=excitation+local.iter().zip(history).map(|(a,b)|a*b).sum::<f64>();
    if !predicted.is_finite(){return Err("E_SOURCE_ARTICULATION: nonfinite time-varying filter".into());}
    let y=predicted.clamp(-2.,2.);history.rotate_right(1);history[0]=y;inverse_emphasis=(y+0.92*inverse_emphasis).clamp(-4.,4.);
    result.push((inverse_emphasis.tanh()*0.72*32767.).round()as i16);
   }
   manifest.push(json!({"phone":key,"sourceStartByte":unit.source_start_byte,"sourceEndByte":unit.source_end_byte,"nativeSampleStart":start,"nativeSampleEnd":clock,"aggregateOriginalPhaseFrames":[row.phases[0].frames,row.phases[1].frames],"estimatedOriginalDurationMs":observed,"actualIndependentlyQualifiedSourceContextualArticulation":context.as_ref().map(|(_,r)|r)}));
  }
  let bytes=result.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>();
  Ok((result,json!({"schema":"asterion.control.native-source-articulation-render/1","originalTextSha256":scorer::sha256(plan.original_text.as_bytes()),"pcmSha256":scorer::sha256(&bytes),"sampleRate":RATE,"actualNativeSamples":clock,"genericPitchHz":pitch_hz,"sourcePlanSha256":self.fit_plan_sha256,"alignmentModelSha256":self.acoustic_model_sha256,"phoneSourceReceipts":manifest,"originalAudioReplayed":false,"externalModel":false,"speechIntelligibilityEstablished":false,"characterVoiceAccepted":false,"activationAuthorized":false})))
 }
}

/// Explicit offline generic-candidate PCM rendering over the trusted native
/// audio-host boundary; no automatic capture, installation or playback.
pub(super) fn host_render(q:&Value)->Result<Value,String>{
 if q["voiceId"]!="asterion.experimental.source-articulation"||q.get("characterId").is_some()||q.get("speakerId").is_some(){return Err("E_PERMISSION: explicit generic experimental source-articulation candidate required".into());}
 let model_memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20)/8;let raw=q["artifactJson"].as_str().filter(|v|!v.is_empty()&&(v.len()as u64).saturating_mul(3)<=model_memory).ok_or("E_RESOURCE: original aggregate articulation model exceeds current physical grant")?;
 let calculated=scorer::sha256(raw.as_bytes());let pin=q["artifactSha256"].as_str().filter(|v|*v==calculated.as_str()).ok_or("E_SOURCE_ARTICULATION: exact aggregate model pin")?;
 let model:Articulation=serde_json::from_str(raw).map_err(|e|format!("E_SOURCE_ARTICULATION: {e}"))?;model.validate()?;
 let text=q["text"].as_str().filter(|t|!t.is_empty()&&t.len()<=512).ok_or("E_SOURCE_ARTICULATION: bounded original text")?;
 let pitch=q["genericPitchHz"].as_f64().ok_or("E_SOURCE_ARTICULATION: explicit generic pitch")?;
 let language=super::pronunciation::Language::parse(q["language"].as_str().unwrap_or("en"))?;let plan=super::pronunciation::plan(text,language)?;
 let(samples,mut evidence)=model.render(&plan,pitch)?;
 evidence["aggregateArtifactSha256"]=json!(pin);evidence["sourcePronunciations"]=json!(plan.source_pronunciations);
 evidence["candidatePcm"]=json!(samples);evidence["captureOrPlaybackAuthorized"]=json!(false);Ok(evidence)
}
