//! Neutral source-acquired articulatory candidate. Aggregate short-term
//! vocal-tract estimates across admitted original human recordings; no
//! waveform samples, individual speaker state, external model, or copied voice.
//! Alignment is a model hypothesis; rendering remains experimental.
use super::{source_phonetic_hmm::Model,pronunciation::{PronunciationPlan,Phone},scorer};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::BTreeMap;
#[path="source_contextual_articulation.rs"]mod contextual;
#[path="source_excitation_profile.rs"]mod excitation;
pub(super) const EXCITATION_HARMONICS:usize=8;
pub(super) type ExcitationGains=[f64;EXCITATION_HARMONICS];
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
pub struct Articulation{schema:String,pub fit_plan_sha256:String,pub acoustic_model_sha256:String,pub original_source_rows:u64,pub observed_frames:u64,phones:BTreeMap<String,PhoneAggregate>,#[serde(default,skip_serializing_if="contextual::Bank::is_empty")]contexts:contextual::Bank,#[serde(default,skip_serializing_if="excitation::Bank::is_empty")]excitation:excitation::Bank}
fn pin(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
fn frame_stats(samples:&[i16],utterance_power:f64)->Option<excitation::Frame>{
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
 let mut periodic:f64=0.;let limit=192.min(x.len()/2);let mut lags=[0.;193];for lag in 40..=limit{let pairs=x[lag..].iter().zip(&x[..x.len()-lag]);let (dot,a,b)=pairs.fold((0.,0.,0.),|(d,a,b),(x,y)|(d+x*y,a+x*x,b+y*y));lags[lag]=(dot/(a*b).sqrt().max(1e-10)).clamp(0.,1.);periodic=periodic.max(lags[lag]);}
 // Reuse the already computed period evidence; a maximum at the edge,
 // or ambiguous weak periodicity, cannot establish an excitation sample.
 let period=if periodic>=0.63&&limit>41{(41..limit).find(|&lag|lags[lag]>=periodic*0.9&&lags[lag]>=lags[lag-1]&&lags[lag]>lags[lag+1])}else{None};
 Some(((kappa,periodic,(power/utterance_power.max(1e-8)).clamp(0.01,12.)),period))
}
fn coefficients(reflection:[f64;ORDER])->[f64;ORDER]{let mut a=[0.;ORDER];for i in 0..ORDER{let k=reflection[i].clamp(-0.94,0.94);let old=a;for j in 0..i{a[j]=old[j]-k*old[i-j-1];}a[i]=k;}a}
impl Articulation{
 pub fn acquire(plan_pin:String,model_pin:String)->Result<Self,String>{
  if !pin(&plan_pin)||!pin(&model_pin){return Err("E_SOURCE_ARTICULATION: exact original plan and acoustic candidate required".into());}
  Ok(Self{schema:"asterion.control.source-articulation/1".into(),fit_plan_sha256:plan_pin,acoustic_model_sha256:model_pin,original_source_rows:0,observed_frames:0,phones:BTreeMap::new(),contexts:contextual::Bank::default(),excitation:excitation::Bank::default()})
 }
 pub fn observe(&mut self,model:&Model,pcm:&[i16],text:&str)->Result<(),String>{
  if self.contexts.consolidated()||model.fit_plan_sha256!=self.fit_plan_sha256||pcm.is_empty(){return Err("E_SOURCE_ARTICULATION: changed original acoustic cohort".into());}
  let labels=model.articulation_alignment(pcm,text)?;
  if labels.len()!=pcm.len().div_ceil(HOP){return Err("E_SOURCE_ARTICULATION: changed observed frame extent".into());}
  let mean=pcm.iter().map(|v|*v as f64/32768.).sum::<f64>()/pcm.len()as f64;
  let power=pcm.iter().map(|v|(*v as f64/32768.-mean).powi(2)).sum::<f64>()/pcm.len()as f64;
  let frames=(0..labels.len()).map(|i|{let start=i*HOP;let end=(start+HOP).min(pcm.len());frame_stats(&pcm[start..end],power)}).collect::<Vec<_>>();let stats=frames.iter().map(|f|f.map(|(stats,_)|stats)).collect::<Vec<_>>();if let Some((source,held))=self.contexts.observe(pcm,text,&labels,&stats){self.excitation.observe(pcm,&labels,&frames,&source,held);}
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
 pub fn consolidate_contexts(&mut self)->Result<(),String>{self.contexts.consolidate();self.excitation.consolidate(self.contexts.cohorts())?;self.validate()}
 pub fn validate(&self)->Result<(),String>{
  if self.schema!="asterion.control.source-articulation/1"||!pin(&self.fit_plan_sha256)||!pin(&self.acoustic_model_sha256)||self.phones.is_empty()||self.original_source_rows==0||self.observed_frames==0{return Err("E_SOURCE_ARTICULATION: exact nonempty source-articulation candidate required".into());}
  let mut total=0u64;for (phone,row) in &self.phones{if serde_json::from_value::<Phone>(json!(phone)).ok().is_none_or(|p|p==Phone::Pause)||row.segments==0{return Err("E_SOURCE_ARTICULATION: invalid phone aggregate".into());}
   for p in &row.phases{total=total.checked_add(p.frames).ok_or("E_RESOURCE: source-frame count overflow")?;if p.reflection.iter().any(|x|!x.is_finite()||x.abs()>0.940001)||!p.periodicity.is_finite()||!(0.0..=1.0).contains(&p.periodicity)||!p.relative_power.is_finite()||!(0.0..=12.0).contains(&p.relative_power){return Err("E_SOURCE_ARTICULATION: invalid aggregate".into());}}
  }if total!=self.observed_frames{return Err("E_SOURCE_ARTICULATION: incomplete original frame accounting".into());}self.contexts.validate()?;self.excitation.validate(self.contexts.cohorts())?;Ok(())
 }
 pub fn summary(&self)->Value{json!({"sourcePhonePhases":self.phones.values().map(|v|v.phases.iter().filter(|x|x.frames>0).count()).sum::<usize>(),"sourcePhoneInventory":self.phones.len(),"actualOriginalSourceRows":self.original_source_rows,"actualObservedAcousticFrames":self.observed_frames,"actualSourceContextualArticulatoryBank":self.contexts.summary(),"actualPhaseFreeSourceExcitationBank":self.excitation.summary(),"rawWaveformsRetained":false,"speakerIdentityAcquired":false,"goldTimingAvailable":false,"speechIntelligibilityEstablished":false,"activationAuthorized":false})}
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
   let mut local=[0.;ORDER];let excitation_shape=self.excitation.for_phone(unit.phone);let excitation_gains=excitation_shape.as_ref().map(|(log,_)|log.map(f64::exp));
   for i in 0..n{
    let t=i as f64/n as f64;let(a,b,mix)=if let Some((profile,_))=&context{profile.interp(t)}else{(&row.phases[0],&row.phases[1],((t-ratio)*8.+0.5).clamp(0.,1.))};
    if i%64==0{let r=std::array::from_fn(|j|a.reflection[j]*(1.-mix)+b.reflection[j]*mix);local=coefficients(r);}
    let pitch=pitch_hz*(unit.pitch_scale*(1.-t)+unit.end_pitch_scale*t);
    phase_clock=(phase_clock+pitch/RATE as f64).fract();
    // Generic monotone pulse plus independently generated aperiodic energy,
    // voiced mixture estimated from population periodicity. Not original PCM.
    let periodic=(a.periodicity*(1.-mix)+b.periodicity*mix).clamp(0.02,0.98);
    rng^=rng<<13;rng^=rng>>7;rng^=rng<<17;let noise=(rng as u32 as f64/u32::MAX as f64)*2.-1.;
    let pulse=if excitation_gains.is_some(){super::synthesis::glottal_excitation_pair(phase_clock,pitch,RATE as f64,0.62,excitation_gains).1}else if phase_clock<0.44{(std::f64::consts::PI*phase_clock/0.44).sin()}else{0.};
    let gain=(a.relative_power*(1.-mix)+b.relative_power*mix).sqrt().clamp(0.1,2.4);
    let onset=if left=="boundary"{(i as f64/100.).min(1.)}else{1.};let release=if right=="boundary"{((n-i)as f64/100.).min(1.)}else{1.};let envelope=onset.min(release).max(0.);
    let excitation=(periodic*pulse+(1.-periodic)*noise)*gain*0.02*envelope;
    let predicted=excitation+local.iter().zip(history).map(|(a,b)|a*b).sum::<f64>();
    if !predicted.is_finite(){return Err("E_SOURCE_ARTICULATION: nonfinite time-varying filter".into());}
    let y=predicted.clamp(-2.,2.);history.rotate_right(1);history[0]=y;inverse_emphasis=(y+0.92*inverse_emphasis).clamp(-4.,4.);
    result.push((inverse_emphasis.tanh()*0.72*32767.).round()as i16);
   }
   manifest.push(json!({"phone":key,"sourceStartByte":unit.source_start_byte,"sourceEndByte":unit.source_end_byte,"nativeSampleStart":start,"nativeSampleEnd":clock,"aggregateOriginalPhaseFrames":[row.phases[0].frames,row.phases[1].frames],"estimatedOriginalDurationMs":observed,"actualIndependentlyQualifiedSourceContextualArticulation":context.as_ref().map(|(_,r)|r),"actualSourceExcitationSelection":excitation_shape.as_ref().map(|(_,receipt)|receipt)}));
  }
  let bytes=result.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>();
  Ok((result,json!({"schema":"asterion.control.native-source-articulation-render/1","actualRenderMechanism":"native-offline-source-articulation-reference/1","actualSameAsForegroundStreamingRenderer":false,"originalTextSha256":scorer::sha256(plan.original_text.as_bytes()),"pcmSha256":scorer::sha256(&bytes),"sampleRate":RATE,"actualNativeSamples":clock,"genericPitchHz":pitch_hz,"sourcePlanSha256":self.fit_plan_sha256,"alignmentModelSha256":self.acoustic_model_sha256,"phoneSourceReceipts":manifest,"originalAudioReplayed":false,"externalModel":false,"speechIntelligibilityEstablished":false,"characterVoiceAccepted":false,"activationAuthorized":false})))
 }
}

/// Source-acquired filter knots for the actual pronunciation sequence.
/// No waveform is retained. The renderer keeps only this compact sequence,
/// the generic excitation clock and a continuous time-varying filter state.
#[derive(Clone,Copy,Debug)]struct FilterKnot{reflection:[f64;ORDER],periodicity:f64,power:f64}
const KNOTS:usize=8;
#[derive(Debug)]struct UnitFilter{knots:[FilterKnot;KNOTS]}
#[derive(Debug)]pub(super) struct StreamingArticulation{
 units:Vec<Option<UnitFilter>>,excitation:Option<Vec<Option<ExcitationGains>>>,history:[f64;ORDER],inverse_emphasis:f64,coefficients:[f64;ORDER],
 last_unit:Option<usize>,mix:f64,level:f64,
}
impl StreamingArticulation{
 /// Phase-independent source residual weights on the current actual
 /// pronunciation phone. Blend only the qualified replacement with its
 /// neighboring supported or neutral excitations; no source waveform.
 pub(super) fn excitation_gains(&self,i:usize,t:f64)->Option<ExcitationGains>{
  let units=self.excitation.as_ref()?;let current=units.get(i).copied().flatten();let mut gains=current.unwrap_or([1.;EXCITATION_HARMONICS]);let edge=0.12;let mut observed=current.is_some();
  // Qualified-to-neutral edges also meet at the same shared half knot.
  // An uncovered phone's interior retains the native neutral excitation;
  // the measured neighbor contributes only at the physical boundary.
  let mut join=|neighbor:Option<ExcitationGains>,w:f64|{observed|=neighbor.is_some()&&w>0.;let neighbor=neighbor.unwrap_or([1.;EXCITATION_HARMONICS]);for k in 0..EXCITATION_HARMONICS{gains[k]+=(neighbor[k]-gains[k])*w;}};
  if t<edge{join(i.checked_sub(1).and_then(|j|units.get(j)).copied().flatten(),super::synthesis::adjacent_boundary_weight(1.-t/edge));}
  if t>1.-edge{join(units.get(i+1).copied().flatten(),super::synthesis::adjacent_boundary_weight((t-(1.-edge))/edge));}
  observed.then_some(gains)
 }
 pub(super) fn has_excitation(&self)->bool{self.excitation.as_ref().is_some_and(|units|units.iter().any(Option::is_some))}
 pub(super) fn retire(&mut self){self.history.fill(0.);self.inverse_emphasis=0.;self.coefficients.fill(0.);self.last_unit=None;self.mix=0.;self.level=0.;}
 pub(super) fn sample(&mut self,i:usize,t:f64,offset:u64,voiced:f64,noise:f64,neutral:f64,envelope:f64)->f64{
  let Some(Some(unit))=self.units.get(i)else{
   self.mix=(self.mix-1./96.).max(0.);if self.mix==0.{self.retire();return neutral;}
   // Fade a remaining resonant state rather than reuse the prior phone's
   // evidence for an uncovered source phone.
   self.inverse_emphasis*=0.96;self.history.iter_mut().for_each(|x|*x*=0.90);
   return neutral*(1.-self.mix)+self.inverse_emphasis.tanh()*self.mix*envelope*0.68;
  };
  let position=(t.clamp(0.,1.)*(KNOTS-1)as f64).max(0.);let a=position.floor()as usize;let b=(a+1).min(KNOTS-1);let f=position-a as f64;
  let blend=|a:f64,b:f64|a*(1.-f)+b*f;
  let mut reflection=std::array::from_fn(|j|blend(unit.knots[a].reflection[j],unit.knots[b].reflection[j]));
  let mut periodic=blend(unit.knots[a].periodicity,unit.knots[b].periodicity);
  let mut power=blend(unit.knots[a].power,unit.knots[b].power);
  // Source-qualified neighboring phones share exactly the same midpoint
  // in stable reflection, periodicity and power coordinates. Do not jump
  // back to the old phone at the first new-phone sample.
  let edge=0.12;
  let mut join=|neighbor:&FilterKnot,w:f64|{
   for(j,k)in reflection.iter_mut().enumerate(){*k+=(neighbor.reflection[j]-*k)*w;}
   periodic+=(neighbor.periodicity-periodic)*w;power+=(neighbor.power-power)*w;
  };
  if t<edge&&i>0{if let Some(Some(previous))=self.units.get(i-1){join(&previous.knots[KNOTS-1],super::synthesis::adjacent_boundary_weight(1.-t/edge));}}
  if t>1.-edge{if let Some(Some(next))=self.units.get(i+1){join(&next.knots[0],super::synthesis::adjacent_boundary_weight((t-(1.-edge))/edge));}}
  if self.last_unit!=Some(i)||offset%32==0||t<edge||t>1.-edge{self.coefficients=coefficients(reflection);self.last_unit=Some(i);}
  let periodic=periodic.clamp(0.,1.);
  let power=power.max(0.01).sqrt().clamp(0.1,2.4);
  // LPC coefficients estimate the tract, not the speaker. A generic
  // independent clock provides excitation. Normalize excitation residual
  // by the stable reflection energy so high-Q filters do not dominate.
  let residual=reflection.iter().map(|x|1.-x*x).product::<f64>().sqrt().clamp(0.015,1.);
  let excitation=(voiced*periodic.sqrt()+noise*(1.-periodic).sqrt()*0.32)*power*residual*0.11;
  let prediction=excitation+self.coefficients.iter().zip(self.history).map(|(a,b)|a*b).sum::<f64>();
  if !prediction.is_finite(){self.retire();return neutral;}
  let y=prediction.clamp(-2.,2.);self.history.rotate_right(1);self.history[0]=y;self.inverse_emphasis=(y+0.92*self.inverse_emphasis).clamp(-4.,4.);
  // Relative normalization is slow compared with a phone; articulation
  // and prosodic amplitude remain separate, not a per-sample hard limiter.
  self.level+=(self.inverse_emphasis*self.inverse_emphasis-self.level)*0.0007;
  let sample=(self.inverse_emphasis/(0.12+self.level.sqrt()).max(0.12)*0.21).tanh()*envelope;
  self.mix=(self.mix+1./96.).min(1.);neutral*(1.-self.mix)+sample*self.mix
 }
}
impl Articulation{
 /// Original source relative phone cadence from aggregate aligned segment
 /// durations, not copied speaker timing. Normalize across the actually
 /// covered phones in this pronunciation; retain lexical stress and the
 /// incumbent absolute rate. The evidence is conditional alignment, not an
 /// independent duration-quality calibration.
 pub(super) fn relative_timing(&self,plan:&mut PronunciationPlan,memory:u64)->Result<Value,String>{
  self.validate()?;
  if (plan.units.len()as u64).saturating_mul(512)>memory/8{return Ok(json!({"schema":"asterion.control.source-relative-phoneme-cadence/1","actualSourceRelativeTimingApplied":false,"actualResourceDeferred":true,"incumbentAbsoluteRateTargetAndLexicalStressRetained":true,"speakerTimingReconstructed":false,"independentDurationQualityQualified":false}));}
  let mut baseline=BTreeMap::<String,(f64,u64)>::new();
  for unit in &plan.units{if unit.phone!=Phone::Pause&&unit.duration_ms>0{let r=baseline.entry(format!("{:?}",unit.phone)).or_default();r.0+=(unit.duration_ms as f64).ln();r.1+=1;}}
  let mut ratios=BTreeMap::<String,(f64,f64,u64,u64)>::new();let(mut sum,mut weights)=(0.0,0.0);
  for(name,(log_duration,count))in baseline{
   let Some(row)=self.phones.get(&name)else{continue;};let frames=row.phases.iter().map(|p|p.frames).sum::<u64>();
   if row.segments<4||row.phases.iter().any(|p|p.frames<8)||frames<row.segments{continue;}
   let observed=frames as f64*HOP as f64*1000./RATE as f64/row.segments as f64;
   let incumbent=(log_duration/count as f64).exp();if !observed.is_finite()||observed<1.||!incumbent.is_finite(){continue;}
   // Uncertain sparse alignment statistics shrink towards no change.
   // Counts describe the actual aggregate source, not a measured speaker
   // voice or a held calibration result.
   let reliability=row.segments as f64/(row.segments as f64+24.0);
   let ratio=(observed/incumbent).ln();let w=reliability*count as f64;sum+=ratio*w;weights+=w;
   ratios.insert(name,(ratio,reliability,frames,row.segments));
  }
  if ratios.len()<2||weights<=0.{return Ok(json!({"schema":"asterion.control.source-relative-phoneme-cadence/1","actualSourceRelativeTimingApplied":false,"actualSourceCoveredPhoneTypes":ratios.len(),"incumbentAbsoluteRateTargetAndLexicalStressRetained":true,"speakerTimingReconstructed":false,"independentDurationQualityQualified":false}));}
  let center=sum/weights;let mut rows=Vec::new();let mut original=0u64;let mut weighted=0.0;
  let mut selected=Vec::<(usize,String,f64,f64,u64,u64)>::new();
  for(i,unit)in plan.units.iter().enumerate(){
   let name=format!("{:?}",unit.phone);let Some(&(ratio,reliability,frames,segments))=ratios.get(&name)else{continue;};
   let relative=((ratio-center)*reliability).exp().clamp(0.75,1.30);original+=unit.duration_ms as u64;weighted+=unit.duration_ms as f64*relative;
   selected.push((i,name,relative,reliability,frames,segments));
  }
  // Compensate the overall duration target over the source-covered units;
  // unsupported phones and pauses remain exactly incumbent. Record the
  // actual integer-duration result instead of claiming an exact rate.
  let compensate=if weighted>0.{original as f64/weighted}else{1.};let mut actual=0u64;
  for(i,name,relative,reliability,frames,segments)in selected{
   let unit=&mut plan.units[i];let prior=unit.duration_ms;
   let adjusted=(prior as f64*relative*compensate).round().clamp(1.0,10000.0)as u32;actual+=adjusted as u64;
   if adjusted==prior{continue;}unit.duration_ms=adjusted;rows.push(json!({"phone":name,"actualOriginalPronunciationSourceSpan":[unit.source_start_byte,unit.source_end_byte],"actualAlignedAggregateSourceFrames":frames,"actualAlignedAggregateSegments":segments,"originalIncumbentUnitMs":prior,"conditionalSourceRelativeUnitMs":adjusted,"sourceCountDerivedReliability":reliability}));
  }
  Ok(json!({"schema":"asterion.control.source-relative-phoneme-cadence/1","actualSourceRelativeTimingApplied":!rows.is_empty(),"actualSourceCoveredPhoneTypes":ratios.len(),"actualSourceRelativeAdjustments":rows,"actualAggregateFitPlanSha256":self.fit_plan_sha256,"actualOriginalAlignmentModelSha256":self.acoustic_model_sha256,"actualIncumbentSourceCoveredMs":original,"actualAdjustedSourceCoveredMs":actual,"actualOverallDurationCompensation":compensate,"incumbentAbsoluteRateTargetAndLexicalStressRetained":true,"speakerTimingReconstructed":false,"independentDurationQualityQualified":false}))
 }
 pub(super) fn stream(&self,plan:&PronunciationPlan,memory:u64)->Result<(StreamingArticulation,Value),String>{
  self.validate()?;let bytes=(plan.units.len()as u64).checked_mul((std::mem::size_of::<Option<UnitFilter>>()as u64).saturating_add(512)).ok_or("E_RESOURCE: source articulation stream size")?;
  if bytes>memory{return Err("E_RESOURCE: actual source articulation stream extent exceeds grant".into());}
  let mut units=Vec::with_capacity(plan.units.len());let mut receipts=Vec::new();let mut unsupported=Vec::new();let mut excitation_receipts=BTreeMap::<String,Value>::new();let mut excitation_units=self.excitation.has_qualified().then(||Vec::<Option<ExcitationGains>>::with_capacity(plan.units.len()));let mut excitation_cache=BTreeMap::<&str,Option<(ExcitationGains,Value)>>::new();
  for(i,u)in plan.units.iter().enumerate(){
   if u.phone==Phone::Pause{units.push(None);if let Some(v)=&mut excitation_units{v.push(None);}continue;}
   let key=format!("{:?}",u.phone);
   let Some(row)=self.phones.get(&key).filter(|r|r.phases.iter().all(|p|p.frames>=8))else{units.push(None);if let Some(v)=&mut excitation_units{v.push(None);}unsupported.push(json!({"phone":key,"sourceStartByte":u.source_start_byte,"sourceEndByte":u.source_end_byte}));continue;};
   let neighbor=|offset:Option<usize>|offset.and_then(|i|plan.units.get(i)).filter(|u|u.phone!=Phone::Pause).map(|u|format!("{:?}",u.phone)).unwrap_or_else(||"boundary".into());
   let left=neighbor(i.checked_sub(1));let right=neighbor(i.checked_add(1));let context=self.contexts.select(&key,&left,&right);
   let ratio=(row.phases[0].frames as f64/row.phases.iter().map(|p|p.frames).sum::<u64>()as f64).clamp(0.15,0.85);
   let knots=std::array::from_fn(|j|{
    let t=j as f64/(KNOTS-1)as f64;let(a,b,f)=if let Some((profile,_))=&context{profile.interp(t)}else{(&row.phases[0],&row.phases[1],((t-ratio)*8.+0.5).clamp(0.,1.))};
    FilterKnot{reflection:std::array::from_fn(|k|a.reflection[k]*(1.-f)+b.reflection[k]*f),periodicity:a.periodicity*(1.-f)+b.periodicity*f,power:a.relative_power*(1.-f)+b.relative_power*f}
   });
   let selected=if excitation_units.is_some(){excitation::group(u.phone).and_then(|group|excitation_cache.entry(group).or_insert_with(||self.excitation.for_phone(u.phone).map(|(log,r)|{let identity=scorer::sha256(r.to_string().as_bytes());excitation_receipts.entry(identity.clone()).or_insert(r);(log.map(f64::exp),json!({"actualSourceExcitationGroup":group,"actualSourceExcitationSelectionSha256":identity}))})).as_ref().cloned())}else{None};
   if let Some(v)=&mut excitation_units{v.push(selected.as_ref().map(|(gains,_)|*gains));}
   units.push(Some(UnitFilter{knots}));receipts.push(json!({"phone":key,"sourceStartByte":u.source_start_byte,"sourceEndByte":u.source_end_byte,"sourceAggregatePhaseFrames":[row.phases[0].frames,row.phases[1].frames],"actualIndependentContextCalibration":context.as_ref().map(|(_,r)|r),"actualSourceExcitationSelection":selected.as_ref().map(|(_,pin)|pin)}));
  }
  if receipts.is_empty(){return Err("E_SOURCE_ARTICULATION: no actual original phone profile applies to this pronunciation".into());}
  let mut receipt=json!({"schema":"asterion.control.native-streaming-source-articulation-candidate/1","originalTextSha256":scorer::sha256(plan.original_text.as_bytes()),"actualOriginalFitPlanSha256":self.fit_plan_sha256,"actualOriginalAlignmentModelSha256":self.acoustic_model_sha256,"actualSourceSupportedPhones":receipts,"actualUncoveredPhonesRetainGenericSynthesizer":unsupported,"actualSourceStreamResidentBytesEstimate":bytes,"actualSourceDisjointExcitationPhoneCount":receipts.iter().filter(|r|r["actualSourceExcitationSelection"].is_object()).count(),"actualSelectedPhaseFreeExcitationReceipts":excitation_receipts,"actualSourceAudioReplayed":false,"actualSpeechIntelligibilityEstablished":false,"characterVoiceAccepted":false,"productActivationAuthorized":false});
  if excitation_units.as_ref().is_some_and(|v|!v.iter().any(Option::is_some)){excitation_units=None;}
  if let Some(v)=&excitation_units{
   let extra=(v.len()as u64).saturating_mul(std::mem::size_of::<Option<ExcitationGains>>()as u64).saturating_add((receipt["actualSelectedPhaseFreeExcitationReceipts"].to_string().len()as u64).saturating_mul(2)).saturating_add((v.len()as u64).saturating_mul(160));
   if bytes.saturating_add(extra)>memory{excitation_units=None;receipt["actualSourceExcitationDeferredByCurrentResourceGrant"]=json!(true);receipt["actualSourceDisjointExcitationPhoneCount"]=json!(0);receipt["actualSelectedPhaseFreeExcitationReceipts"]=json!({});if let Some(rows)=receipt["actualSourceSupportedPhones"].as_array_mut(){for row in rows{row["actualSourceExcitationSelection"]=Value::Null;}}}
   else{receipt["actualSourceStreamResidentBytesEstimate"]=json!(bytes.saturating_add(extra));}
  }
  Ok((StreamingArticulation{units,excitation:excitation_units,history:[0.;ORDER],inverse_emphasis:0.,coefficients:[0.;ORDER],last_unit:None,mix:0.,level:0.},receipt))
 }
}
pub(super) fn streaming_admission(q:&Value)->Result<(Articulation,String,u64),String>{
 if q["explicitSourceArticulationCandidate"]!=true{return Err("E_PERMISSION: explicit source articulation candidate required".into());}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let raw=q["artifactJson"].as_str().filter(|v|!v.is_empty()&&(v.len()as u64).saturating_mul(4)<=memory/2).ok_or("E_RESOURCE: exact source articulation artifact exceeds grant")?;
 let digest=scorer::sha256(raw.as_bytes());if q["artifactSha256"].as_str()!=Some(digest.as_str()){return Err("E_SOURCE_ARTICULATION: exact aggregate artifact pin required".into());}
 let model:Articulation=serde_json::from_str(raw).map_err(|e|format!("E_SOURCE_ARTICULATION: {e}"))?;model.validate()?;Ok((model,digest,memory/2))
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
