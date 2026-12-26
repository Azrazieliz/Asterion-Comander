//! Source-acquired, speaker-neutral relative phrase contour. Original PCM
//! contributes only aggregate normalized pitch/energy observations; no sample,
//! individual pitch or speaker identity is retained.
pub const BINS:usize=10;
const MAX_WINDOWS:usize=64;
const SOURCE_RATE:f64=16_000.;
const DOWNSAMPLE:usize=4;
const WINDOW:usize=1024;
#[derive(Clone,Debug,Default)]
pub struct Bin{pub utterances:u64,pub voiced_utterances:u64,pub log_pitch:f64,pub log_gain:f64,pub voiced_fraction:f64}
#[derive(Clone,Debug)]
pub struct ProsodyProfile{pub observed_utterances:u64,pub accepted_voiced_utterances:u64,pub observed_windows:u64,pub bins:[Bin;BINS]}
impl Default for ProsodyProfile{
 fn default()->Self{Self{observed_utterances:0,accepted_voiced_utterances:0,observed_windows:0,bins:std::array::from_fn(|_|Bin::default())}}
}
#[derive(Clone,Copy)]struct WindowObservation{position:usize,energy:f64,pitch:Option<f64>}
fn observe_window(pcm:&[i16])->WindowObservation{
 let n=pcm.len()/DOWNSAMPLE;let mut x=Vec::with_capacity(n);
 for group in pcm.chunks_exact(DOWNSAMPLE){x.push(group.iter().map(|v|*v as f64).sum::<f64>()/(32768.*DOWNSAMPLE as f64));}
 let mean=x.iter().sum::<f64>()/n.max(1)as f64;for v in &mut x{*v-=mean;}
 let energy=(x.iter().map(|v|v*v).sum::<f64>()/n.max(1)as f64).sqrt();
 let mut pitch=None;
 if energy>1e-4{
  // Relative periodicity hypotheses within a plausible generic speech range;
  // no absolute population or individual speaker pitch is later retained.
  let lo=13;let hi=64.min(n/3);let mut corr=vec![0.;hi+1];
  for lag in lo..=hi{
   let(mut cross,mut a,mut b)=(0.,0.,0.);
   for i in lag..n{cross+=x[i]*x[i-lag];a+=x[i]*x[i];b+=x[i-lag]*x[i-lag];}
   corr[lag]=cross/(a*b).max(1e-24).sqrt();
  }
  let best=corr[lo..].iter().copied().fold(0.,f64::max);
  if best>=0.62{
   let peak=(lo+1..hi).find(|&i|corr[i]>=best*0.91&&corr[i]>=corr[i-1]&&corr[i]>=corr[i+1]);
   if let Some(i)=peak{pitch=Some((SOURCE_RATE/DOWNSAMPLE as f64)/i as f64);}
  }
 }
 WindowObservation{position:0,energy,pitch}
}
fn median(mut values:Vec<f64>)->Option<f64>{
 if values.is_empty(){return None;}values.sort_by(f64::total_cmp);Some(values[values.len()/2])
}
impl ProsodyProfile{
 pub fn observe(&mut self,pcm:&[i16])->Result<(),String>{
  if pcm.len()<WINDOW||pcm.len()>16_000*180{return Err("E_PROSODY_SOURCE: bounded original PCM extent required".into());}
  self.observed_utterances=self.observed_utterances.checked_add(1).ok_or("E_RESOURCE: source count overflow")?;
  let extent=pcm.len()-WINDOW;let count=(pcm.len()/WINDOW).max(1).min(MAX_WINDOWS);
  let mut windows=vec![];
  for i in 0..count{let position=if count>1{extent*i/(count-1)}else{extent/2};
   let mut row=observe_window(&pcm[position..position+WINDOW]);row.position=position+WINDOW/2;windows.push(row);
  }
  self.observed_windows+=windows.len()as u64;
  let peak=windows.iter().map(|v|v.energy).fold(0.,f64::max);
  if peak<1e-4{return Ok(());}
  let active=windows.iter().filter(|v|v.energy>=peak*0.08).copied().collect::<Vec<_>>();
  let Some(pitch_median)=median(active.iter().filter_map(|v|v.pitch).collect())else{return Ok(());};
  let Some(energy_median)=median(active.iter().map(|v|v.energy).collect())else{return Ok(());};
  if active.len()<3||active.iter().filter(|v|v.pitch.is_some()).count()<3{return Ok(());}
  self.accepted_voiced_utterances+=1;
  let first=active.first().unwrap().position;let last=active.last().unwrap().position;let extent=(last-first).max(1);
  let mut local:[Vec<WindowObservation>;BINS]=std::array::from_fn(|_|vec![]);
  for v in active{let i=((v.position-first)*BINS/extent).min(BINS-1);local[i].push(v);}
  for(i,rows)in local.iter().enumerate(){if rows.is_empty(){continue;}
   let b=&mut self.bins[i];b.utterances+=1;
   let gain=rows.iter().map(|v|(v.energy/energy_median).clamp(0.35,2.1).ln()).sum::<f64>()/rows.len()as f64;
   let voiced=rows.iter().filter_map(|v|v.pitch).collect::<Vec<_>>();
   b.log_gain+=(gain-b.log_gain)/b.utterances as f64;
   let fraction=voiced.len()as f64/rows.len()as f64;b.voiced_fraction+=(fraction-b.voiced_fraction)/b.utterances as f64;
   if !voiced.is_empty(){b.voiced_utterances+=1;let pitch=voiced.iter().map(|f|(*f/pitch_median).clamp(0.7,1.45).ln()).sum::<f64>()/voiced.len()as f64;
    b.log_pitch+=(pitch-b.log_pitch)/b.voiced_utterances as f64;}
  }
  Ok(())
 }
 pub fn validate(&self)->Result<(),String>{
  if self.observed_utterances<32||self.accepted_voiced_utterances<32||self.accepted_voiced_utterances>self.observed_utterances||self.observed_windows<self.accepted_voiced_utterances||
    self.bins.iter().any(|b|b.utterances>self.accepted_voiced_utterances||b.voiced_utterances>b.utterances||!b.log_pitch.is_finite()||b.log_pitch.abs()>0.5||!b.log_gain.is_finite()||b.log_gain.abs()>1.1||!b.voiced_fraction.is_finite()||!(0.0..=1.0).contains(&b.voiced_fraction)){
    return Err("E_PROSODY_SOURCE: insufficient or inconsistent aggregate source evidence".into());}
  Ok(())
 }
 pub fn contour(&self,fraction:f64)->(f64,f64){
  let x=(fraction.clamp(0.,1.)*(BINS-1)as f64).clamp(0.,(BINS-1)as f64);let a=x.floor()as usize;let b=(a+1).min(BINS-1);let t=x-a as f64;
  let at=|i:usize|{let row=&self.bins[i];(if row.voiced_utterances>=12{row.log_pitch}else{0.},if row.utterances>=12{row.log_gain}else{0.})};
  let p=at(a);let q=at(b);
  (((p.0*(1.-t)+q.0*t).exp()).clamp(0.8,1.25),((p.1*(1.-t)+q.1*t).exp()).clamp(0.65,1.25))
 }
 /// Numeric-only machine receipt. No arbitrary text or original source
 /// audio can be serialized by this function.
 pub fn numeric_json(&self)->String{
  let bins=self.bins.iter().map(|b|format!("{{\"utterances\":{},\"voicedUtterances\":{},\"logRelativePitch\":{},\"logRelativeGain\":{},\"voicedFraction\":{}}}",b.utterances,b.voiced_utterances,b.log_pitch,b.log_gain,b.voiced_fraction)).collect::<Vec<_>>().join(",");
  format!("{{\"observedUtterances\":{},\"acceptedVoicedUtterances\":{},\"observedWindows\":{},\"bins\":[{}]}}",self.observed_utterances,self.accepted_voiced_utterances,self.observed_windows,bins)
 }
}
