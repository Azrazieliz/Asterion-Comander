//! Streaming source-clock acoustic structure, independent of any transcript
//! or accepted speech label. Only aggregate physical signal descriptors leave
//! the microphone session. No waveform, speaker signature, pitch identity or
//! environmental class is retained.
use super::{input::AudioFrame,recognition::{SpectralConfig,SpectralFrontend}};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::sync::atomic::{AtomicBool,Ordering};

const SCALE:f64=1_000_000_000.;
const UNIT_FRACTION:u64=1_000_000;
const GROUP:usize=5;
fn edges(rate:u32)->Vec<u32>{let nyquist=rate/2;let mut r=vec![0];r.extend([125,250,500,1000,2000,4000,8000,16000,32000].into_iter().filter(|x|*x<nyquist));r.push(nyquist);r}
fn scaled(x:f64)->u64{(x.max(0.)*SCALE).round()as u64}
fn fraction(part:u64,total:u64)->u64{if total==0{0}else{((part as u128*UNIT_FRACTION as u128+total as u128/2)/total as u128)as u64}}
#[derive(Default)]struct Window{
 begin:u64,end:u64,n:usize,bands:Vec<u64>,power:u64,moment:u64,minimum:u64,maximum:u64,flux:u64,flux_n:u64
}
pub(super) struct SourceStructure{
 rate:u32,channels:u16,analysis:usize,front:SpectralFrontend,edges:Vec<u32>,
 frames:u64,covered:u64,hash:Sha256,pending:Vec<f32>,previous:Option<Vec<u64>>,current:Window,rows:Vec<Value>,invalid:bool
}
impl SourceStructure{
 pub(super) fn new(rate:u32,channels:u16)->Option<Self>{
  if !(8000..=96000).contains(&rate)||!(1..=2).contains(&channels){return None;}
  let analysis=(rate/25)as usize;
  let front=SpectralFrontend::new(SpectralConfig{sample_rate:rate,frame_samples:analysis,mel_bands:8,low_hz:40.,high_hz:rate as f64/2.}).ok()?;
  Some(Self{rate,channels,analysis,front,edges:edges(rate),frames:0,covered:0,hash:Sha256::new(),pending:Vec::with_capacity(analysis),previous:None,current:Window::default(),rows:vec![],invalid:false})
 }
 /// Called only after the actual accepted native PCM producer has admitted
 /// the identical source chunk. The independent stream digest is checked
 /// against its final accepted-source hash before a descriptor is exposed.
 pub(super) fn push(&mut self,first:u64,pcm:&[i16],cancel:&AtomicBool){
  if self.invalid{return;}let channels=self.channels as usize;
  if first!=self.frames||pcm.len()%channels!=0||self.frames.saturating_add((pcm.len()/channels)as u64)>30*self.rate as u64{self.invalidate();return;}
  let mut scratch=[0u8;4096];for chunk in pcm.chunks(scratch.len()/2){let n=chunk.len()*2;for(i,x)in chunk.iter().enumerate(){scratch[2*i..2*i+2].copy_from_slice(&x.to_le_bytes());}self.hash.update(&scratch[..n]);scratch[..n].fill(0);}
  for row in pcm.chunks_exact(channels){
   self.frames+=1;let sum: i32=row.iter().map(|x|*x as i32).sum();self.pending.push(sum as f32/(32768.*channels as f32));
   if self.pending.len()==self.analysis{
    if cancel.load(Ordering::Acquire)||!self.observe_frame(){self.invalidate();return;}
   }
  }
 }
 fn invalidate(&mut self){self.pending.fill(0.);self.pending.clear();self.previous=None;self.current=Window::default();self.rows.clear();self.invalid=true;}
 fn observe_frame(&mut self)->bool{
  let start=self.frames-self.analysis as u64;
  let frame=AudioFrame{start_sample:start,end_sample:self.frames,samples:std::mem::replace(&mut self.pending,Vec::with_capacity(self.analysis)),rms:0.,peak:0.,zero_crossing_rate:0.,clipped_samples:0,complete:true,candidate_activity:false};
  let mut frame=frame;let mean=frame.samples.iter().map(|x|*x as f64).sum::<f64>()/self.analysis as f64;
  let rms2=scaled(frame.samples.iter().map(|x|(*x as f64-mean).powi(2)).sum::<f64>()/self.analysis as f64);
  let feat=self.front.extract(&frame);frame.samples.fill(0.);
  let Ok(mut feat)=feat else{return false;};
  let mut bands=vec![0u64;self.edges.len()-1];let mut moment=0u64;let mut total=0u64;
  for(i,p)in feat.power.iter().enumerate(){if !p.is_finite()||*p<0.{return false;}let hz_milli=(i as u64*self.rate as u64*1000)/feat.fft_size as u64;let hz=hz_milli/1000;let k=self.edges.partition_point(|v|(*v as u64)<=hz).saturating_sub(1).min(bands.len()-1);let n=scaled(*p);bands[k]=bands[k].saturating_add(n);total=total.saturating_add(n);moment=moment.saturating_add(n.saturating_mul(hz_milli));}
  feat.power.fill(0.);feat.log_mel.fill(0.);
  if total>4_000_000_000||rms2>1_000_000_001{return false;}
  let dist=bands.iter().map(|n|fraction(*n,total)).collect::<Vec<_>>();
  let flux=self.previous.as_ref().map(|prior|prior.iter().zip(&dist).map(|(a,b)|a.abs_diff(*b)).sum::<u64>());
  self.previous=Some(dist);
  let group=&mut self.current;
  if group.n==0{group.begin=start;group.minimum=rms2;group.bands=vec![0;bands.len()];}
  group.end=self.frames;group.n+=1;group.power+=rms2;group.moment+=moment;group.minimum=group.minimum.min(rms2);group.maximum=group.maximum.max(rms2);
  if let Some(flux)=flux{group.flux+=flux;group.flux_n+=1;}
  for(target,n)in group.bands.iter_mut().zip(bands){*target+=n;}
  self.covered=self.frames;
  if group.n==GROUP{self.flush();}true
 }
 fn flush(&mut self){
  let group=std::mem::take(&mut self.current);if group.n==0{return;}let total=group.bands.iter().sum::<u64>();
  let centroid=(total>0).then(||group.moment/total);
  let max=group.bands.iter().copied().max().unwrap_or(0);let dominant=(max>0).then(||group.bands.iter().enumerate().filter(|(_,n)|**n==max).map(|(i,_)|i).collect::<Vec<_>>()).unwrap_or_default();
  self.rows.push(json!({"actualFirstOriginalAcceptedPcmFrame":group.begin,"actualEndExclusiveOriginalAcceptedPcmFrame":group.end,"actualCompleteAnalysisWindowCount":group.n,"actualPerBandSpectralPowerSumNanounits":group.bands,"actualTotalSpectralPowerSumNanounits":total,"actualSpectralPowerFrequencyMomentNanoMilliHz":group.moment,"actualSpectralCentroidMilliHz":centroid,"actualStrongestMeasuredFrequencyBandIndices":dominant,"actualDcRemovedMeanSquareSumNanounits":group.power,"actualDcRemovedMeanSquareRangeNanounits":[group.minimum,group.maximum],"actualAdjacentSpectralDistributionDifferenceSumPpm":group.flux,"actualAdjacentAnalysisComparisonCount":group.flux_n}));
 }
 pub(super) fn finish(mut self,source:&Value,truncated:bool)->Value{
  if truncated||self.invalid||self.frames==0||self.covered==0||self.frames!=source["actualOriginalAcceptedPcmSourceFrames"].as_u64().unwrap_or(0)||source["actualOriginalAcceptedPcmSha256"]!=format!("{:x}",self.hash.clone().finalize()){return Value::Null;}
  self.flush();let tail=self.frames-self.covered;
  let rows=std::mem::take(&mut self.rows);
  json!({"schema":"asterion.control.native-original-pcm-acoustic-structure/1","actualOriginalAcceptedPcmSha256":source["actualOriginalAcceptedPcmSha256"],"actualOriginalAcceptedPcmSourceFrames":self.frames,"actualNativeSessionEpoch":source["actualNativeSessionEpoch"],"actualSourceSampleRateHz":self.rate,"actualOriginalInterleavedChannelCount":self.channels,"actualAnalysisWindowSourceFrames":self.analysis,"actualSpectralFftSize":self.analysis.next_power_of_two(),"actualOriginalFrequencyBandEdgesHz":self.edges,"actualAnalysisGroupCompleteWindows":GROUP,"actualAnalyzedCompleteSourceFrames":self.covered,"actualUnanalyzedTrailingSourceFrames":tail,"actualOriginalAcousticStructureSpans":rows,"actualDcRemovedChannelAverageHannSpectrum":true,"rawAudioOrSourceWaveformRetained":false,"speechOrSpeakerOrEnvironmentIdentityEstablished":false})
 }
}
impl Drop for SourceStructure{fn drop(&mut self){self.pending.fill(0.);}}
/// Validate the exact source identity, coverage, arithmetic, units and
/// quantization constraints. Raw audio is not retained and therefore this
/// revalidation is not independent waveform recomputation.
pub(crate) fn valid(v:&Value,p:&Value,source:&Value)->bool{
 if v["schema"]!="asterion.control.native-original-pcm-acoustic-structure/1"||v["actualOriginalAcceptedPcmSha256"]!=p["actualPcm16LittleEndianSha256"]||v["actualOriginalAcceptedPcmSha256"]!=source["actualOriginalAcceptedPcmSha256"]||v["actualNativeSessionEpoch"]!=source["actualNativeSessionEpoch"]||v["actualOriginalAcceptedPcmSourceFrames"]!=p["actualAcceptedPcmFrameCount"]||v["actualSourceSampleRateHz"]!=p["actualSampleRateHz"]||v["actualOriginalInterleavedChannelCount"]!=p["actualInterleavedChannelCount"]||v["actualDcRemovedChannelAverageHannSpectrum"]!=true||v["rawAudioOrSourceWaveformRetained"]!=false||v["speechOrSpeakerOrEnvironmentIdentityEstablished"]!=false{return false;}
 let(Some(rate),Some(frames),Some(window),Some(covered),Some(tail))=(p["actualSampleRateHz"].as_u64(),p["actualAcceptedPcmFrameCount"].as_u64(),v["actualAnalysisWindowSourceFrames"].as_u64(),v["actualAnalyzedCompleteSourceFrames"].as_u64(),v["actualUnanalyzedTrailingSourceFrames"].as_u64())else{return false;};
 if !(8000..=96000).contains(&rate)||window!=rate/25||covered==0||covered%window!=0||frames>30*rate||covered.checked_add(tail)!=Some(frames)||tail>=window||v["actualSpectralFftSize"]!=window.next_power_of_two()||v["actualAnalysisGroupCompleteWindows"]!=GROUP||v["actualOriginalFrequencyBandEdgesHz"]!=json!(edges(rate as u32)){return false;}
 let bands=edges(rate as u32).len()-1;let Some(rows)=v["actualOriginalAcousticStructureSpans"].as_array().filter(|r|!r.is_empty()&&r.len()<=151)else{return false;};
 let mut at=0u64;for(i,row)in rows.iter().enumerate(){
  let(Some(a),Some(b),Some(n),Some(total),Some(moment),Some(rms),Some(flux),Some(flux_n))=(row["actualFirstOriginalAcceptedPcmFrame"].as_u64(),row["actualEndExclusiveOriginalAcceptedPcmFrame"].as_u64(),row["actualCompleteAnalysisWindowCount"].as_u64(),row["actualTotalSpectralPowerSumNanounits"].as_u64(),row["actualSpectralPowerFrequencyMomentNanoMilliHz"].as_u64(),row["actualDcRemovedMeanSquareSumNanounits"].as_u64(),row["actualAdjacentSpectralDistributionDifferenceSumPpm"].as_u64(),row["actualAdjacentAnalysisComparisonCount"].as_u64())else{return false;};
  if a!=at||n==0||n>GROUP as u64||(i+1<rows.len()&&n!=GROUP as u64)||a.checked_add(n*window)!=Some(b)||b>covered||total>4_000_000_000*n||moment>total*(rate*500)||rms>1_000_000_001*n||flux_n!=n-u64::from(i==0)||flux>flux_n*(2*UNIT_FRACTION+bands as u64){return false;}
  let Ok(power)=serde_json::from_value::<Vec<u64>>(row["actualPerBandSpectralPowerSumNanounits"].clone())else{return false;};
  if power.len()!=bands||power.iter().any(|x|*x>total)||power.iter().sum::<u64>()!=total{return false;}
  let Ok([min,max])=serde_json::from_value::<[u64;2]>(row["actualDcRemovedMeanSquareRangeNanounits"].clone())else{return false;};
  if min>max||max>1_000_000_001||rms<min*n||rms>max*n{return false;}
  let best=power.iter().copied().max().unwrap_or(0);let expected=if best==0{vec![]}else{power.iter().enumerate().filter(|(_,n)|**n==best).map(|(j,_)|j).collect::<Vec<_>>()};
  if row["actualStrongestMeasuredFrequencyBandIndices"]!=json!(expected)||row["actualSpectralCentroidMilliHz"]!=json!((total>0).then(||moment/total)){return false;}at=b;
 }
 at==covered
}
