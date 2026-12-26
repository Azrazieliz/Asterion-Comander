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
 pub fn decode_joint(&self,pcm:&[i16],fit_words:&BTreeMap<String,u64>)->Result<Value,String>{
  let f=features(pcm)?;let (chars,phones)=self.logits(&f)?;
  let raw=self.decode_raw_rows(&chars,&phones,pcm.len())?;
  let mut result=super::source_cross_modal_decode::decode(&chars,&phones,&self.char_vocabulary,&self.phone_vocabulary,pcm.len(),fit_words)?;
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
