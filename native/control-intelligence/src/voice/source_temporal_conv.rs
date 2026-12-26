//! Owned dual-objective temporal convolutional acoustic candidate. Every
//! output frame is tied to actual native input PCM. Numeric training can use
//! the exact exported fit-only feature bytes; native inference is independent.
//! No external weights, accepted recognition or runtime microphone authority.
use super::{temporal,phonetic_units,prefix_beam::PrefixBeam};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeSet,BTreeMap};
const D:usize=99;
const H:usize=96;
const DILATIONS:[usize;4]=[1,2,4,8];
const OFFSETS:[isize;4]=[-2,-1,0,1];
const SCHEMA:&str="asterion.control.original-dual-temporal-conv/1";
fn pin(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
pub fn features(pcm:&[i16])->Result<Vec<i8>,String>{
 let raw=temporal::features(pcm)?;let mut result=Vec::with_capacity(raw.len()*D);
 for row in raw{if row.len()!=D||row.iter().any(|x|!x.is_finite()){return Err("E_CONV_SOURCE: exact observed native feature dimensions".into());}
 result.extend(row.iter().map(|v|(v*32.).round().clamp(-127.,127.)as i8));}Ok(result)
}
pub fn label_phones(transcript:&str)->Result<String,String>{Ok(phonetic_units::encode(transcript)?.0)}
pub fn feature_contract()->Value{json!({"schema":"asterion.control.original-dual-temporal-conv-features/1","width":D,"observedHopSamples":320,"nativeClockRate":16000,"quantization":"signed round half away from zero, scale=32, saturating ±127; no fabricated frame","fitOnly":true,"externalModel":false})}
#[derive(Clone,Serialize,Deserialize)]
pub struct Model{
 schema:String,pub fit_plan_sha256:String,pub feature_manifest_sha256:String,pub actual_source_rows:usize,pub actual_source_visits:u64,pub optimizer_updates:u64,pub completed_epochs:u64,
 #[serde(default)] source_alignment_objective:Value,
 char_vocabulary:Vec<String>,phone_vocabulary:Vec<String>,parameters:Vec<f32>,
}
#[derive(Clone,Copy)]struct Layout{input:usize,blocks:[usize;4],chars:usize,phones:usize,n:usize}
impl Layout{fn new(c:usize,p:usize)->Self{let input=0;let start=D*H+H;let block=4*H+H*H+H;let blocks=std::array::from_fn(|i|start+i*block);let chars=start+4*block;let phones=chars+H*c+c;Self{input,blocks,chars,phones,n:phones+H*p+p}}}
fn vocab(v:&[String])->bool{(2..=96).contains(&v.len())&&v.first().is_some_and(String::is_empty)&&v.iter().skip(1).all(|s|s.chars().count()==1&&!s.chars().any(char::is_control))&&v.iter().collect::<BTreeSet<_>>().len()==v.len()}
fn linear(row:&[f32],w:&[f32],b:&[f32],o:&mut[f32]){
 o.copy_from_slice(b);let width=o.len();for(i,&x)in row.iter().enumerate(){for j in 0..width{o[j]+=x*w[i*width+j];}}
}
impl Model{
 pub fn validate(&self)->Result<(),String>{
  if !self.source_alignment_objective.is_null(){
   let a=&self.source_alignment_objective;
   if a["schema"]!="asterion.control.same-original-word-boundary-agreement/1"||a["weight"].as_f64().is_none_or(|v|!v.is_finite()||!(0.0..=0.5).contains(&v))||a["observedAlignedBoundaryVisits"].as_u64().is_none(){
    return Err("E_CONV_MODEL: invalid original boundary alignment receipt".into());
   }
  }

  if self.schema!=SCHEMA||!pin(&self.fit_plan_sha256)||!pin(&self.feature_manifest_sha256)||self.actual_source_rows==0||self.completed_epochs==0||(self.actual_source_rows as u64).checked_mul(self.completed_epochs)!=Some(self.actual_source_visits)||self.optimizer_updates==0||!vocab(&self.char_vocabulary)||!vocab(&self.phone_vocabulary)||self.parameters.len()!=Layout::new(self.char_vocabulary.len(),self.phone_vocabulary.len()).n||self.parameters.iter().any(|v|!v.is_finite()||v.abs()>1000.){return Err("E_CONV_MODEL: exact finite complete owned fitted model required".into());}Ok(())
 }
 pub fn logits(&self,f:&[i8])->Result<(Vec<Vec<f32>>,Vec<Vec<f32>>),String>{
  self.validate()?;if f.is_empty()||f.len()%D!=0||f.len()/D>temporal::MAX_FRAMES{return Err("E_CONV_INPUT: exact original frame clock required".into());}
  let l=Layout::new(self.char_vocabulary.len(),self.phone_vocabulary.len());let n=f.len()/D;let w=&self.parameters;
  let mut h=vec![vec![0f32;H];n];for t in 0..n{let x=f[t*D..(t+1)*D].iter().map(|v|*v as f32/32.).collect::<Vec<_>>();linear(&x,&w[l.input..D*H],&w[D*H..D*H+H],&mut h[t]);for v in &mut h[t]{*v=v.tanh();}}
  for (i,&d) in DILATIONS.iter().enumerate(){let pos=l.blocks[i];let dw=&w[pos..pos+4*H];let matrix=&w[pos+4*H..pos+4*H+H*H];let bias=&w[pos+4*H+H*H..pos+4*H+H*H+H];let mut next=vec![vec![0f32;H];n];
   for t in 0..n{let mut depth=[0f32;H];for(k,offset)in OFFSETS.iter().enumerate(){let at=t as isize+offset*d as isize;if at<0||at>=n as isize{continue;}for j in 0..H{depth[j]+=h[at as usize][j]*dw[k*H+j];}}linear(&depth,matrix,bias,&mut next[t]);for j in 0..H{next[t][j]=h[t][j]+0.5*next[t][j].tanh();}}h=next;
  }
  let c=self.char_vocabulary.len();let p=self.phone_vocabulary.len();let mut chars=vec![vec![0.;c];n];let mut phones=vec![vec![0.;p];n];
  for t in 0..n{linear(&h[t],&w[l.chars..l.chars+H*c],&w[l.chars+H*c..l.phones],&mut chars[t]);linear(&h[t],&w[l.phones..l.phones+H*p],&w[l.phones+H*p..],&mut phones[t]);}
  Ok((chars,phones))
 }
 /// Calibrate separately from raw phonetic/grapheme heads. Fit words are derived
 /// by the offline original recording evaluator, never from held-out labels.
 pub fn acquire_fit_language_prior(&self,sources:&[(String,String)])->Result<super::source_language_decoder::SourceLanguageModel,String>{
  self.validate()?;super::source_language_decoder::SourceLanguageModel::acquire(&self.char_vocabulary,sources)
 }
 pub fn decode_joint(&self,pcm:&[i16],fit_words:&BTreeMap<String,u64>)->Result<Value,String>{self.decode_joint_with_prior(pcm,fit_words,None)}
 pub fn decode_joint_with_prior(&self,pcm:&[i16],fit_words:&BTreeMap<String,u64>,prior:Option<&super::source_language_decoder::SourceLanguageModel>)->Result<Value,String>{
  let f=features(pcm)?;let (chars,phones)=self.logits(&f)?;
  let raw=self.decode_raw_rows(&chars,&phones,pcm.len())?;
  let mut result=super::source_cross_modal_decode::decode_with_prior(&chars,&phones,&self.char_vocabulary,&self.phone_vocabulary,pcm.len(),fit_words,prior)?;
  result["sourceAlignmentObjective"]=self.source_alignment_objective.clone();result["actualSourceFitRows"]=json!(self.actual_source_rows);result["actualSourceVisits"]=json!(self.actual_source_visits);
  // Raw baseline remains exact original eight-wide beam; inference reused.
  result["rawOriginalCandidate"]=raw;
  Ok(result)
 }
 pub fn decode(&self,pcm:&[i16])->Result<Value,String>{
  let f=features(pcm)?;let (chars,phones)=self.logits(&f)?;
  self.decode_raw_rows(&chars,&phones,pcm.len())
 }
 fn decode_raw_rows(&self,chars:&[Vec<f32>],phones:&[Vec<f32>],samples:usize)->Result<Value,String>{
 let decode=|rows:&[Vec<f32>],labels:&[String]|->Result<String,String>{
   let mut beam=PrefixBeam::new(labels.len(),8,1024,temporal::MAX_FRAMES as u64,0)?;
   for (i,row)in rows.iter().enumerate(){let start=i*320;let end=(start+320).min(samples);beam.advance(&row.iter().map(|x|*x as f64).collect::<Vec<_>>(),start as u64,end as u64,end-start<320)?;}
   let result=beam.finish()?;Ok(result.alternatives.first().map(|a|a.tokens.iter().map(|&i|labels[i].as_str()).collect::<String>()).unwrap_or_default())
  };
  Ok(json!({"schema":"asterion.control.original-dual-temporal-conv-candidate/1","bestHypothesis":decode(&chars,&self.char_vocabulary)?,"bestPhoneticSymbols":decode(&phones,&self.phone_vocabulary)?,"actualObservedFrames":chars.len(),"actualOriginalSamples":samples,"maximumFutureContextFrames":15,"actualSourceFitRows":self.actual_source_rows,"actualSourceVisits":self.actual_source_visits,"nativeInference":true,"activationAuthorized":false,"recognitionAcquired":false,"externalModel":false}))
 }
}

/// Exact source-frame streaming for the learned dual temporal convolution.
/// Each stage retains only its own receptive-field history and real lookahead;
/// no frame is emitted before its actual future-context obligation is met.
/// End-of-utterance flushing supplies computational zeros outside the observed
/// extent exactly as the original batch convolution, never source frame claims.
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool,Ordering};
type Hidden=[f32;H];
#[derive(Default)]
struct StreamStage{rows:VecDeque<Hidden>,base:usize,received:usize,next:usize}
impl StreamStage{
 fn push(&mut self,row:Hidden){self.rows.push_back(row);self.received+=1;}
 fn row(&self,i:usize)->Result<&Hidden,String>{
  self.rows.get(i.checked_sub(self.base).ok_or("E_CONV_STREAM: retained history missing")?).ok_or("E_CONV_STREAM: actual stage row missing".into())
 }
 fn drain(&mut self,dilation:usize,weights:&[f32],terminal:bool,stop:&AtomicBool)->Result<Vec<Hidden>,String>{
  let mut emitted=vec![];let dw=&weights[..4*H];let matrix=&weights[4*H..4*H+H*H];let bias=&weights[4*H+H*H..];
  while self.next<self.received&&(terminal||self.next+dilation<self.received){
   if stop.load(Ordering::Acquire){return Err("E_CANCELLED: native acoustic context retired".into());}
   let t=self.next;let mut depth=[0.;H];
   for(k,off)in OFFSETS.iter().enumerate(){
    let i=t as isize+off*dilation as isize;if i<0||i>=self.received as isize{continue;}
    let observed=self.row(i as usize)?;for j in 0..H{depth[j]+=observed[j]*dw[k*H+j];}
   }
   let mut row=[0.;H];linear(&depth,matrix,bias,&mut row);let original=self.row(t)?;
   for j in 0..H{row[j]=original[j]+0.5*row[j].tanh();}
   emitted.push(row);self.next+=1;
   let retain=self.next.saturating_sub(2*dilation);
   while self.base<retain&&!self.rows.is_empty(){self.rows.pop_front();self.base+=1;}
  }
  Ok(emitted)
 }
}
#[derive(Clone,Debug)]
pub struct EmittedFrame{pub first_sample:u64,pub end_sample:u64,pub char_logits:Vec<f32>,pub phone_logits:Vec<f32>}
/// Development candidate only; the owning accepted-model registry must
/// separately qualify and lease a model before any live dialogue dispatch.
pub struct StreamingEncoder<'a>{
 model:&'a Model,layout:Layout,stages:[StreamStage;4],frontend:temporal::Frontend,
 input:super::input::PcmStream,clock:VecDeque<(u64,u64)>,received_samples:u64,emitted_frames:usize,
 closed:bool,
}
impl<'a> StreamingEncoder<'a>{
 pub fn new(model:&'a Model)->Result<Self,String>{
  model.validate()?;Ok(Self{model,layout:Layout::new(model.char_vocabulary.len(),model.phone_vocabulary.len()),
   stages:std::array::from_fn(|_|StreamStage::default()),frontend:temporal::Frontend::new(0)?,
   input:super::input::PcmStream::new(super::input::InputConfig{maximum_chunk_samples:temporal::MAX_SAMPLES,..Default::default()})?,
   clock:VecDeque::new(),received_samples:0,emitted_frames:0,closed:false})
 }
 fn stage_drain(&mut self,i:usize,terminal:bool,stop:&AtomicBool)->Result<Vec<Hidden>,String>{
  let pos=self.layout.blocks[i];let extent=4*H+H*H+H;self.stages[i].drain(DILATIONS[i],&self.model.parameters[pos..pos+extent],terminal,stop)
 }
 fn emitted(&mut self,rows:Vec<Hidden>)->Result<Vec<EmittedFrame>,String>{
  let mut out=Vec::with_capacity(rows.len());let w=&self.model.parameters;let c=self.model.char_vocabulary.len();let p=self.model.phone_vocabulary.len();let l=self.layout;
  for row in rows{
   let (first_sample,end_sample)=self.clock.pop_front().ok_or("E_CONV_STREAM: missing actual source clock")?;
   let mut char_logits=vec![0.;c];let mut phone_logits=vec![0.;p];
   linear(&row,&w[l.chars..l.chars+H*c],&w[l.chars+H*c..l.phones],&mut char_logits);
   linear(&row,&w[l.phones..l.phones+H*p],&w[l.phones+H*p..],&mut phone_logits);
   if char_logits.iter().chain(&phone_logits).any(|x|!x.is_finite()){return Err("E_CONV_STREAM: nonfinite native acoustic emission".into());}
   out.push(EmittedFrame{first_sample,end_sample,char_logits,phone_logits});self.emitted_frames+=1;
  }
  Ok(out)
 }
 fn downstream(&mut self,mut rows:Vec<Hidden>,start:usize,stop:&AtomicBool)->Result<Vec<EmittedFrame>,String>{
  for i in start..4{
   for row in rows{self.stages[i].push(row);}rows=self.stage_drain(i,false,stop)?;
  }
  self.emitted(rows)
 }
 fn observe(&mut self,frame:&super::input::AudioFrame,stop:&AtomicBool)->Result<Vec<EmittedFrame>,String>{
  let f=self.frontend.observe(frame)?;let mut row=[0.;H];let x=f.iter().map(|v|((v*32.).round().clamp(-127.,127.)as i8)as f32/32.).collect::<Vec<_>>();
  let w=&self.model.parameters;linear(&x,&w[..D*H],&w[D*H..D*H+H],&mut row);for v in &mut row{*v=v.tanh();}
  self.clock.push_back((frame.start_sample,frame.end_sample));self.downstream(vec![row],0,stop)
 }
 pub fn push(&mut self,first:u64,pcm:&[i16],stop:&AtomicBool)->Result<Vec<EmittedFrame>,String>{
  if self.closed||stop.load(Ordering::Acquire){self.cancel();return Err("E_CANCELLED: candidate acoustic stream retired".into());}
  if first!=self.received_samples||pcm.is_empty()||first.checked_add(pcm.len()as u64).is_none_or(|v|v>temporal::MAX_SAMPLES as u64){self.cancel();return Err("E_CONV_STREAM: exact bounded original PCM clock required".into());}
  let result=(||{let batch=self.input.push_i16(first,pcm)?;let mut out=vec![];self.received_samples+=pcm.len()as u64;
   for frame in batch.frames{out.extend(self.observe(&frame,stop)?);}Ok(out)})();
  if result.is_err(){self.cancel();}result
 }
 pub fn finish(&mut self,stop:&AtomicBool)->Result<Vec<EmittedFrame>,String>{
  if self.closed||stop.load(Ordering::Acquire){self.cancel();return Err("E_CANCELLED: candidate acoustic stream retired".into());}
  let result=(||{let batch=self.input.finish(false)?;let mut out=vec![];
   for frame in batch.frames{out.extend(self.observe(&frame,stop)?);}
   for i in 0..4{let remaining=self.stage_drain(i,true,stop)?;out.extend(self.downstream(remaining,i+1,stop)?);}
   if !self.clock.is_empty()||self.emitted_frames!=self.received_samples.div_ceil(320)as usize{return Err("E_CONV_STREAM: terminal source clock not reconciled".into());}
   Ok(out)})();
  self.closed=true;if result.is_err(){self.cancel();}result
 }
 pub fn cancel(&mut self){self.closed=true;self.input.cancel();self.clock.clear();for stage in &mut self.stages{stage.rows.clear();}}
 pub fn emitted_frames(&self)->usize{self.emitted_frames}
 pub fn retained_hidden_frames(&self)->usize{self.stages.iter().map(|s|s.rows.len()).sum()}
}
impl Model{
 /// Verify delayed native emissions against the original batch numerical
 /// implementation on an actual admitted original input. No text or expected
 /// label is supplied to either acoustic path.
 pub fn verify_streaming_equivalence(&self,pcm:&[i16],stop:&AtomicBool)->Result<Value,String>{
  let observed=features(pcm)?;let (baseline_chars,baseline_phones)=self.logits(&observed)?;
  let mut stream=StreamingEncoder::new(self)?;let mut rows=vec![];let mut retained=0usize;
  for(i,chunk)in pcm.chunks(960).enumerate(){rows.extend(stream.push((i*960)as u64,chunk,stop)?);retained=retained.max(stream.retained_hidden_frames());}
  rows.extend(stream.finish(stop)?);
  if rows.len()!=baseline_chars.len()||rows.len()!=baseline_phones.len(){return Err("E_CONV_STREAM: batch and delayed observed frame counts differ".into());}
  let mut exact=true;let mut maximum=0f32;let mut cursor=0u64;
  for(i,row)in rows.iter().enumerate(){
   if row.first_sample!=cursor||row.end_sample<=cursor||row.end_sample-cursor>320{return Err("E_CONV_STREAM: source clock mismatch".into());}
   cursor=row.end_sample;
   for(a,b)in baseline_chars[i].iter().chain(&baseline_phones[i]).zip(row.char_logits.iter().chain(&row.phone_logits)){
    exact&=a.to_bits()==b.to_bits();maximum=maximum.max((a-b).abs());
   }
  }
  Ok(json!({"schema":"asterion.control.native-delayed-convolution-equivalence/1","actualOriginalSamples":pcm.len(),"actualOriginalFrames":rows.len(),
    "exactFinalSourceClock":cursor==pcm.len()as u64,"bitIdenticalBatchAndStreamingLogits":exact,"maximumAbsoluteLogitDifference":maximum,
    "maximumObservedHiddenFramesRetained":retained,"recognitionAcquired":false,"actualDeviceLatencyQualified":false}))
 }
 /// Complete joint candidate scoring through the exact bounded-lookahead
 /// source clock, reusable by a later independently accepted stream registry.
 pub fn decode_joint_streaming(&self,pcm:&[i16],fit_words:&BTreeMap<String,u64>,stop:&AtomicBool)->Result<Value,String>{self.decode_joint_streaming_with_prior(pcm,fit_words,None,stop)}
 pub fn decode_joint_streaming_with_prior(&self,pcm:&[i16],fit_words:&BTreeMap<String,u64>,prior:Option<&super::source_language_decoder::SourceLanguageModel>,stop:&AtomicBool)->Result<Value,String>{
  let mut stream=StreamingEncoder::new(self)?;let mut chars=vec![];let mut phones=vec![];let mut max_retained=0usize;
  for(i,chunk)in pcm.chunks(960).enumerate(){
   for frame in stream.push((i*960)as u64,chunk,stop)?{chars.push(frame.char_logits);phones.push(frame.phone_logits);}
   max_retained=max_retained.max(stream.retained_hidden_frames());
  }
  for frame in stream.finish(stop)?{chars.push(frame.char_logits);phones.push(frame.phone_logits);}
  let raw=self.decode_raw_rows(&chars,&phones,pcm.len())?;
  let mut result=super::source_cross_modal_decode::decode_with_prior(&chars,&phones,&self.char_vocabulary,&self.phone_vocabulary,pcm.len(),fit_words,prior)?;
  result["rawOriginalCandidate"]=raw;result["sourceAlignmentObjective"]=self.source_alignment_objective.clone();result["actualSourceFitRows"]=json!(self.actual_source_rows);result["actualSourceVisits"]=json!(self.actual_source_visits);result["nativeStreamingContext"]=json!({"actualEmittedFrames":stream.emitted_frames(),"maximumObservedHiddenFramesRetained":max_retained,"maximumFutureObservedHops":15,"runtimeActivationEstablished":false});
  Ok(result)
 }
}
