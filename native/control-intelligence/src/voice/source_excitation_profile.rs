//! Learn phase-free original residual spectral shaping, independently of
//! vocal-tract filtering and prosody. The same source-disjoint utterance
//! cohort as contextual articulation qualifies each new operator against
//! the actual generic excitation baseline. No waveform or speaker pitch
//! is retained; synthesis has its own new clock and phase.
use super::{coefficients,pin,HOP,ORDER,RATE,EXCITATION_HARMONICS};
use super::super::pronunciation::Phone;
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Sha256,Digest};
use std::collections::{BTreeMap,BTreeSet};
const HARMONICS:usize=EXCITATION_HARMONICS;
const MEASURE_LIMIT:f64=1.3862943611198906;
const CORRECTION_LIMIT:f64=0.6931471805599453;
pub(super) type Shape=[f64;HARMONICS];
pub(super) type Frame=(([f64;ORDER],f64,f64),Option<usize>);
#[derive(Clone,Debug,Default,Serialize,Deserialize)]
struct Moments{rows:u64,frames:u64,mean:Shape,mean_square:Shape,lineage:String,#[serde(default,skip_serializing_if="BTreeSet::is_empty")]source_pins:BTreeSet<String>,#[serde(default,skip_serializing_if="Vec::is_empty")]cohort_members:Vec<u64>,#[serde(default,skip_serializing_if="String::is_empty")]cohort_sha:String}
#[derive(Clone,Default,Serialize,Deserialize)]
struct Pair{fit:Moments,held:Moments}
#[derive(Clone,Serialize,Deserialize)]
struct Selected{fit_class:String,fit:Moments,held:Moments,correction:Shape,baseline:f64,improved:f64}
#[derive(Clone,Default,Serialize,Deserialize)]
pub(super) struct Bank{
 pending:BTreeMap<String,Pair>,qualified:BTreeMap<String,Selected>,consolidated:bool,
}
pub(super) fn group(p:Phone)->Option<&'static str>{
 use Phone::*;
 if !p.voiced(){return None;}
 Some(match p{AN|EN|ON|UN|M|N|NG|NY=>"nasal",L|R|RF|W|Y=>"approximant",B|D|G|V|DH|Z|ZH|JH=>"voiced-obstruent",_ if p.vowel()=>"oral-vowel",_=>return None})
}
fn valid_group(v:&str)->bool{matches!(v,"global"|"nasal"|"approximant"|"voiced-obstruent"|"oral-vowel")}
pub(super) fn baseline_amplitude(h:usize,pitch:f64,open:f64)->f64{
 let h=h as f64;let frequency=h*pitch;let delayed=2.*std::f64::consts::PI*h*open;
 ((1.+0.42f64.powi(2)-2.*0.42*delayed.cos()).max(1e-10)).sqrt()/(h*(1.+(frequency/2900.).powi(2)).sqrt())
}
fn centered_log(mut amplitude:Shape)->Shape{
 for a in &mut amplitude{*a=a.max(1e-8).ln();}
 let center=amplitude.iter().sum::<f64>()/HARMONICS as f64;
 amplitude.map(|a|a-center)
}
/// Original waveform is consumed only in the already authorized fitting
/// pass. Use the existing exact aligned frame, its stable tract estimate,
/// and its measured periodic-lag candidate. An uncertain or undersampled
/// period supplies no excitation-profile update.
fn measured(pcm:&[i16],center:usize,reflection:[f64;ORDER],period:usize)->Option<Shape>{
 if !(40..=192).contains(&period){return None;}
 let len=period.checked_mul(3)?;let start=center.checked_sub(len/2)?;let end=start.checked_add(len)?;
 if start<ORDER+1||end>pcm.len(){return None;}
 let a=coefficients(reflection);
 // Inverse filter the actual pre-emphasized signal using exactly the
 // same reflection representation used by the independent tract bank.
 let pre=|i:usize|(pcm[i] as f64-0.95*pcm[i-1] as f64)/32768.;
 let mut residual=[0.;192*3];let mut sum_power=0.;
 for i in start..end{
  let x=pre(i)-a.iter().enumerate().map(|(k,w)|w*pre(i-k-1)).sum::<f64>();
  let window=0.5-0.5*(2.*std::f64::consts::PI*(i-start)as f64/(len-1)as f64).cos();
  residual[i-start]=x*window;sum_power+=x*x;
 }
 if !sum_power.is_finite()||sum_power/(len as f64)<1e-9{return None;}
 let mut harmonic=[0.;HARMONICS];
 for h in 1..=HARMONICS{
  let(s,c)=(2.*std::f64::consts::PI*h as f64/period as f64).sin_cos();let(mut rs,mut rc)=(0.,1.);let(mut x,mut y)=(0.,0.);
  for v in &residual[..len]{x+=v*rc;y+=v*rs;(rs,rc)=(rs*c+rc*s,rc*c-rs*s);}
  harmonic[h-1]=(x*x+y*y).sqrt()/len as f64;
 }
 // Reject spectra with no reliable voiced harmonic structure rather than
 // amplify an unmeasurable harmonic in the generated sound.
 let peak=harmonic.iter().copied().fold(0.,f64::max);if !peak.is_finite()||peak<1e-5||harmonic.iter().filter(|v|**v>=peak/100.).count()<HARMONICS-2{return None;}
 let observed=centered_log(harmonic.map(|v|v.max(peak/100.)));
 let pitch=RATE as f64/period as f64;let baseline=centered_log(std::array::from_fn(|i|baseline_amplitude(i+1,pitch,0.62)));
 let mut diff=std::array::from_fn(|i|(observed[i]-baseline[i]).clamp(-MEASURE_LIMIT,MEASURE_LIMIT));
 let mean=diff.iter().sum::<f64>()/HARMONICS as f64;for v in &mut diff{*v-=mean;}Some(diff)
}
#[derive(Default)]struct Row{frames:u64,sum:Shape,square:Shape}
impl Row{
 fn add(&mut self,v:Shape){self.frames+=1;for i in 0..HARMONICS{self.sum[i]+=v[i];self.square[i]+=v[i]*v[i];}}
}
impl Moments{
 fn add(&mut self,row:&Row,source:&str){
  if row.frames==0||!self.source_pins.insert(source.to_owned()){return;}self.rows+=1;self.frames=self.frames.saturating_add(row.frames);let n=self.rows as f64;
  for i in 0..HARMONICS{self.mean[i]+=(row.sum[i]/row.frames as f64-self.mean[i])/n;self.mean_square[i]+=(row.square[i]/row.frames as f64-self.mean_square[i])/n;}
  let mut h=Sha256::new();h.update(b"asterion.control.source-excitation-cohort/1");h.update(self.lineage.as_bytes());h.update(source.as_bytes());h.update(row.frames.to_le_bytes());for x in row.sum.iter().chain(row.square.iter()){h.update(x.to_le_bytes());}self.lineage=format!("{:x}",h.finalize());
 }
 fn cohort_digest(cohort:&BTreeSet<String>)->String{let mut h=Sha256::new();h.update(b"asterion.control.source-excitation-exact-cohort/1");for row in cohort{h.update(row.as_bytes());}format!("{:x}",h.finalize())}
 fn consolidate_membership(&mut self,cohort:&BTreeSet<String>)->Result<(),String>{
  if self.rows==0{return Ok(());}if self.source_pins.len()as u64!=self.rows||!self.source_pins.is_subset(cohort){return Err("E_SOURCE_EXCITATION: exact original cohort membership changed".into());}
  // Keep the original source membership without duplicating long source
  // identities in every retained phone classification. The parent
  // articulation bank already retains the exact disjoint source rows.
  let mut mask=vec![0u64;cohort.len().div_ceil(64)];for(i,source)in cohort.iter().enumerate(){if self.source_pins.contains(source){mask[i/64]|=1u64<<(i%64);}}
  self.cohort_members=mask;self.cohort_sha=Self::cohort_digest(cohort);self.source_pins.clear();Ok(())
 }
 fn valid(&self,cohort:&BTreeSet<String>,consolidated:bool)->bool{
  if self.rows==0{return self.frames==0&&self.lineage.is_empty()&&self.source_pins.is_empty()&&self.cohort_members.is_empty()&&self.cohort_sha.is_empty()&&self.mean.iter().chain(self.mean_square.iter()).all(|v|*v==0.);}
  let membership=if consolidated{
   let trailing=cohort.len()%64;self.source_pins.is_empty()&&self.cohort_sha==Self::cohort_digest(cohort)&&self.cohort_members.len()==cohort.len().div_ceil(64)&&self.cohort_members.iter().map(|n|n.count_ones()as u64).sum::<u64>()==self.rows&&(trailing==0||self.cohort_members.last().is_some_and(|v|(*v>>trailing)==0))
  }else{self.cohort_members.is_empty()&&self.cohort_sha.is_empty()&&self.source_pins.len()as u64==self.rows&&self.source_pins.is_subset(cohort)};
  membership&&self.rows<=cohort.len()as u64&&self.frames>=self.rows&&pin(&self.lineage)&&self.mean.iter().zip(self.mean_square).all(|(m,q)|m.is_finite()&&m.abs()<=MEASURE_LIMIT*2.+1e-9&&q.is_finite()&&q>=0.&&q<=4.*MEASURE_LIMIT*MEASURE_LIMIT+1e-9&&q+1e-8>=m*m)
 }
}
fn correction(fit:&Moments)->Option<Shape>{
 if fit.rows<4||fit.frames<24{return None;}
 let confidence=fit.rows as f64/(fit.rows as f64+4.);
 let raw:Shape=std::array::from_fn(|i|{let variance=(fit.mean_square[i]-fit.mean[i]*fit.mean[i]).max(0.);let reliability=fit.mean[i]*fit.mean[i]/(fit.mean[i]*fit.mean[i]+variance/(fit.rows as f64)+0.01);fit.mean[i]*confidence*reliability});
 let center=raw.iter().sum::<f64>()/HARMONICS as f64;let max=raw.iter().map(|v|(v-center).abs()).fold(0.,f64::max);let scale=(CORRECTION_LIMIT/max.max(CORRECTION_LIMIT)).min(1.);Some(raw.map(|v|(v-center)*scale))
}
fn loss(held:&Moments,c:Shape)->f64{
 (0..HARMONICS).map(|i|(held.mean_square[i]-2.*c[i]*held.mean[i]+c[i]*c[i]).max(0.)).sum::<f64>()/HARMONICS as f64
}
fn select(fit:&Moments,held:&Moments,fit_class:&str)->Option<Selected>{
 if held.rows<2||held.frames<12||fit.lineage==held.lineage{return None;}let c=correction(fit)?;
 let baseline=loss(held,[0.;HARMONICS]);let improved=loss(held,c);
 // Only a measurable source-disjoint relative spectral proxy is accepted.
 // This is not a perceptual voice test or product/character qualification.
 if baseline<=1e-7||improved>=baseline*0.98||!improved.is_finite(){return None;}
 Some(Selected{fit_class:fit_class.into(),fit:fit.clone(),held:held.clone(),correction:c,baseline,improved})
}
impl Bank{
 pub(super) fn is_empty(&self)->bool{self.pending.is_empty()&&self.qualified.is_empty()}
 pub(super) fn has_qualified(&self)->bool{!self.qualified.is_empty()}
 pub(super) fn observe(&mut self,pcm:&[i16],labels:&[(Option<String>,usize)],frames:&[Option<Frame>],source:&str,held:bool){
  if self.consolidated||!pin(source){return;}
  let mut groups=BTreeMap::<String,Row>::new();let mut known=BTreeMap::<&str,Option<Phone>>::new();
  for(i,(label,_))in labels.iter().enumerate(){
   let Some(label)=label.as_deref()else{continue;};let Some(p)=*known.entry(label).or_insert_with(||serde_json::from_value::<Phone>(json!(label)).ok())else{continue;};let Some(class)=group(p)else{continue;};
   let Some(((reflection,periodicity,_),Some(period)))=frames.get(i).copied().flatten()else{continue;};if periodicity<0.63{continue;}
   let Some(center)=i.checked_mul(HOP).and_then(|v|v.checked_add(HOP/2))else{continue;};let Some(v)=measured(pcm,center,reflection,period)else{continue;};
   groups.entry(class.into()).or_default().add(v);groups.entry("global".into()).or_default().add(v);
  }
  for(k,row)in groups{let p=self.pending.entry(k).or_default();(if held{&mut p.held}else{&mut p.fit}).add(&row,source);}
 }
 pub(super) fn consolidate(&mut self,cohorts:(&BTreeSet<String>,&BTreeSet<String>))->Result<(),String>{
  if self.consolidated{return Ok(());}for p in self.pending.values_mut(){p.fit.consolidate_membership(cohorts.0)?;p.held.consolidate_membership(cohorts.1)?;}let mut qualified=BTreeMap::new();let global=self.pending.get("global");
  for(k,p)in &self.pending{
   let own=select(&p.fit,&p.held,k);let inherited=global.filter(|_|k!="global").and_then(|g|select(&g.fit,&p.held,"global"));
   let selected=match(own,inherited){(Some(a),Some(b))=>Some(if a.improved<=b.improved{a}else{b}),(a,None)=>a,(None,b)=>b};
   if let Some(q)=selected{qualified.insert(k.clone(),q);}
  }
  self.qualified=qualified;self.pending.clear();self.consolidated=true;Ok(())
 }
 pub(super) fn validate(&self,cohort:(&BTreeSet<String>,&BTreeSet<String>))->Result<(),String>{
  if self.consolidated&&!self.pending.is_empty()||!self.consolidated&&!self.qualified.is_empty(){return Err("E_SOURCE_EXCITATION: conflicting candidate state".into());}
  for(k,p)in &self.pending{if !valid_group(k)||!p.fit.valid(cohort.0,false)||!p.held.valid(cohort.1,false){return Err("E_SOURCE_EXCITATION: incomplete source moments".into());}}
  for(k,q)in &self.qualified{
   if !valid_group(k)||!(q.fit_class==*k||q.fit_class=="global")||!q.fit.valid(cohort.0,true)||!q.held.valid(cohort.1,true){return Err("E_SOURCE_EXCITATION: invalid source-conditioned qualification".into());}
   let Some(recomputed)=select(&q.fit,&q.held,&q.fit_class)else{return Err("E_SOURCE_EXCITATION: qualification not reproduced".into());};
   if q.correction.iter().zip(recomputed.correction).any(|(a,b)|!a.is_finite()||(*a-b).abs()>1e-8)||!q.baseline.is_finite()||!q.improved.is_finite()||(q.baseline-recomputed.baseline).abs()>1e-8||(q.improved-recomputed.improved).abs()>1e-8{return Err("E_SOURCE_EXCITATION: proxy evidence or correction changed".into());}
  }Ok(())
 }
 pub(super) fn for_phone(&self,phone:Phone)->Option<(Shape,Value)>{
  let key=group(phone)?;let selected=self.qualified.get(key)?;
  Some((selected.correction,json!({"actualSourceExcitationGroup":key,"actualFitExcitationGroup":selected.fit_class,"actualFitDistinctOriginalUtterances":selected.fit.rows,"actualHeldDistinctOriginalUtterances":selected.held.rows,"actualFitLineageSha256":selected.fit.lineage,"actualHeldLineageSha256":selected.held.lineage,"actualFitExactParentCohortSha256":selected.fit.cohort_sha,"actualHeldExactParentCohortSha256":selected.held.cohort_sha,"actualGenericExcitationLogSpectralProxyLoss":selected.baseline,"actualSourceExcitationLogSpectralProxyLoss":selected.improved,"actualPhaseFreeRelativeHarmonicShape":selected.correction,"actualSourceDisjointInternalSpectralProxyImproved":true,"actualSpeechIntelligibilityOrCharacterFidelityEstablished":false,"actualOriginalWaveformOrSpeakerPitchRetained":false})))
 }
 pub(super) fn summary(&self)->Value{json!({"actualFittingExcitationGroups":self.pending.len(),"actualRetainedSourceDisjointExcitationGroups":self.qualified.len(),"actualRawWaveformsRetained":false,"actualSpeakerPitchRetained":false,"actualSpeechIntelligibilityOrCharacterFidelityEstablished":false})}
}
