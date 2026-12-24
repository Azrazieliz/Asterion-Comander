//! Owned trainable sentence-pair network. All token, adjacent-pair and
//! character-context embeddings and nonlinear classifier weights are learned
//! from original labeled sources; no pretrained model or external teacher.
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool,Ordering};
pub const LABELS:[&str;3]=["entailment","neutral","contradiction"];
const D:usize=24;
const H:usize=48;
const POOLS:usize=3;
const BUCKET:usize=8192;
const VOCAB:usize=POOLS*BUCKET;
const ENC:usize=D*POOLS;
const INPUT:usize=ENC*4+8;
const EMB:usize=VOCAB*D;
const W1:usize=EMB;
const B1:usize=W1+INPUT*H;
const W2:usize=B1+H;
const B2:usize=W2+H*3;
const TOTAL:usize=B2+3;
#[derive(Clone,Deserialize)]
pub struct SourcePair{pub id:String,pub group:String,pub premise:String,pub hypothesis:String,pub label:String}
#[derive(Clone,Serialize,Deserialize)]
pub struct NeuralModel{
 pub schema:String,pub source_digest:String,pub selection_digest:String,pub seed:u64,pub epochs:u32,pub selected_epoch:u32,pub training_rows:usize,pub selection_rows:usize,
 pub embedding_width:usize,pub hidden_width:usize,pub feature_buckets:usize,pub parameter_bits:Vec<u32>
}
#[derive(Clone)]
pub struct Example{p:[Vec<u32>;POOLS],h:[Vec<u32>;POOLS],structural:[f32;8],pub label:usize}
#[derive(Clone)]
pub struct Weights{w:Vec<f32>}
struct Rng(u64);
impl Rng{fn next(&mut self)->u64{self.0=self.0.wrapping_add(0x9e3779b97f4a7c15);let mut z=self.0;z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);z^(z>>31)}fn uniform(&mut self)->f32{((self.next()>>40)as f32/(1u32<<24)as f32)*2.-1.}}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: owned neural pair learning".into())}else{Ok(())}}
fn tokenize(text:&str)->Vec<String>{text.split(|ch:char|!ch.is_alphanumeric()&&ch!='\'').filter(|v|!v.is_empty()).map(str::to_lowercase).collect()}
fn bucket(parts:&[&str],pool:usize)->u32{
 let mut h=14695981039346656037u64;for part in parts{for b in (part.len()as u64).to_le_bytes().iter().chain(part.as_bytes()){h=(h^*b as u64).wrapping_mul(1099511628211);}}
 (pool*BUCKET+(h as usize%BUCKET))as u32
}
fn features(words:&[String])->[Vec<u32>;POOLS]{
 let mut f:[Vec<u32>;POOLS]=std::array::from_fn(|_|vec![]);
 for word in words{f[0].push(bucket(&[word],0));let chars=std::iter::once('^').chain(word.chars()).chain(std::iter::once('$')).collect::<Vec<_>>();
  for span in chars.windows(3){let piece=span.iter().collect::<String>();f[2].push(bucket(&[&piece],2));}
 }
 for pair in words.windows(2){f[1].push(bucket(&[&pair[0],&pair[1]],1));}
 f
}
fn example(premise:&str,hypothesis:&str,label:usize)->Result<Example,String>{
 let p=tokenize(premise);let h=tokenize(hypothesis);if p.is_empty()||h.is_empty(){return Err("E_EVIDENCE: original nonempty neural pair".into());}
 let a=p.iter().collect::<BTreeSet<_>>();let b=h.iter().collect::<BTreeSet<_>>();let inter=a.intersection(&b).count()as f32;let union=a.union(&b).count().max(1)as f32;let n=p.len().max(h.len())as f32;
 let structural=[(p.len()as f32).ln_1p(),(h.len()as f32).ln_1p(),(p.len()as f32-h.len()as f32)/n,inter/union,inter/a.len()as f32,inter/b.len()as f32,(p==h)as u8 as f32,p.iter().zip(&h).take_while(|(a,b)|a==b).count()as f32/n];
 Ok(Example{p:features(&p),h:features(&h),structural,label})
}
impl Example{
 pub fn from_source(row:&SourcePair)->Result<Self,String>{let label=LABELS.iter().position(|v|*v==row.label).ok_or("E_EVIDENCE: unknown original relation label")?;example(&row.premise,&row.hypothesis,label)}
 pub fn byte_estimate(&self)->u64{(std::mem::size_of::<Self>()as u64).saturating_add((self.p.iter().chain(&self.h).map(Vec::capacity).sum::<usize>()as u64).saturating_mul(4))}
}
impl Weights{
 pub fn initialized(seed:u64)->Self{
  let mut rng=Rng(seed);let mut w=vec![0.;TOTAL];
  for v in &mut w[..EMB]{*v=rng.uniform()*0.10;}
  let h=(6f32/(INPUT+H)as f32).sqrt();for v in &mut w[W1..B1]{*v=rng.uniform()*h;}
  let h=(6f32/(H+3)as f32).sqrt();for v in &mut w[W2..B2]{*v=rng.uniform()*h;}
  Self{w}
 }
 pub fn load(model:&NeuralModel)->Result<Self,String>{
  if model.schema!="asterion.control.owned-neural-pair/1"||model.embedding_width!=D||model.hidden_width!=H||model.feature_buckets!=VOCAB||model.parameter_bits.len()!=TOTAL||model.source_digest.is_empty(){return Err("E_INTEGRITY: original learned neural representation".into());}
  let w=model.parameter_bits.iter().map(|&v|f32::from_bits(v)).collect::<Vec<_>>();if w.iter().any(|v|!v.is_finite()){return Err("E_INTEGRITY: neural parameter is not finite".into());}Ok(Self{w})
 }
 fn encode(&self,p:&[Vec<u32>;POOLS])->[f32;ENC]{
  let mut out=[0.;ENC];for (pool,ids)in p.iter().enumerate(){if ids.is_empty(){continue;}
   let n=1./ids.len()as f32;let target=&mut out[pool*D..(pool+1)*D];
   for id in ids{let i=*id as usize*D;for (v,&w)in target.iter_mut().zip(&self.w[i..i+D]){*v+=w*n;}}
  }out
 }
 fn forward(&self,e:&Example)->([f32;ENC],[f32;ENC],[f32;INPUT],[f32;H],[f32;3]){
  let u=self.encode(&e.p);let v=self.encode(&e.h);let mut x=[0.;INPUT];
  for i in 0..ENC{x[i]=u[i];x[ENC+i]=v[i];x[ENC*2+i]=(u[i]-v[i]).abs();x[ENC*3+i]=u[i]*v[i];}
  x[ENC*4..].copy_from_slice(&e.structural);
  let mut h=[0.;H];for j in 0..H{let row=&self.w[W1+j*INPUT..W1+(j+1)*INPUT];let mut sum=self.w[B1+j];for(&a,&b)in row.iter().zip(&x){sum+=a*b;}h[j]=sum.max(0.);}
  let mut logits=[0.;3];for k in 0..3{let mut sum=self.w[B2+k];for(&a,&b)in self.w[W2+k*H..W2+(k+1)*H].iter().zip(&h){sum+=a*b;}logits[k]=sum;}
  let max=logits.iter().copied().fold(f32::NEG_INFINITY,f32::max);let z=logits.iter().map(|x|(*x-max).exp()).sum::<f32>();for v in &mut logits{*v=(*v-max).exp()/z;}
  (u,v,x,h,logits)
 }
 pub fn predict(&self,e:&Example)->[f32;3]{self.forward(e).4}
 pub fn classify(&self,premise:&str,hypothesis:&str)->Result<[f32;3],String>{Ok(self.predict(&example(premise,hypothesis,0)?))}
 fn train_one(&mut self,e:&Example,rate:f32)->Result<f32,String>{
  let(u,v,x,h,p)=self.forward(e);if p.iter().any(|v|!v.is_finite()){return Err("E_INVARIANT: neural score nonfinite".into());}
  let mut d=p;d[e.label]-=1.;let mut dh=[0.;H];let mut dx=[0.;INPUT];
  // Reverse derivatives use the original parameter value before updating
  // that weight. A shared encoder receives both directional sentence losses.
  for k in 0..3{let t=d[k];self.w[B2+k]-=rate*t;for j in 0..H{let i=W2+k*H+j;dh[j]+=self.w[i]*t;self.w[i]-=rate*t*h[j];}}
  for j in 0..H{let t=if h[j]>0.{dh[j]}else{0.};self.w[B1+j]-=rate*t;let base=W1+j*INPUT;for i in 0..INPUT{dx[i]+=self.w[base+i]*t;self.w[base+i]-=rate*t*x[i];}}
  let mut du=[0.;ENC];let mut dv=[0.;ENC];for i in 0..ENC{let sign=(u[i]-v[i]).signum();du[i]=dx[i]+sign*dx[ENC*2+i]+v[i]*dx[ENC*3+i];dv[i]=dx[ENC+i]-sign*dx[ENC*2+i]+u[i]*dx[ENC*3+i];}
  for (p,g)in [(&e.p,&du),(&e.h,&dv)]{for (pool,ids)in p.iter().enumerate(){if ids.is_empty(){continue;}let factor=rate/ids.len()as f32;let grad=&g[pool*D..(pool+1)*D];for id in ids{let base=*id as usize*D;for i in 0..D{self.w[base+i]-=factor*grad[i];}}}}
  Ok(-p[e.label].max(1e-20).ln())
 }
 pub fn freeze(&self,source_digest:String,selection_digest:String,seed:u64,epochs:u32,selected_epoch:u32,training_rows:usize,selection_rows:usize)->NeuralModel{
  NeuralModel{schema:"asterion.control.owned-neural-pair/1".into(),source_digest,selection_digest,seed,epochs,selected_epoch,training_rows,selection_rows,embedding_width:D,hidden_width:H,feature_buckets:VOCAB,parameter_bits:self.w.iter().map(|v|v.to_bits()).collect()}
 }
}
pub fn assess(w:&Weights,rows:&[Example],c:&AtomicBool)->Result<Value,String>{
 if rows.is_empty(){return Err("E_EVIDENCE: no original neural pair assessment rows".into());}
 let mut matrix=[[0u64;3];3];let mut loss=0f64;for row in rows{check(c)?;let p=w.predict(row);if p.iter().any(|v|!v.is_finite()){return Err("E_INVARIANT: native neural evaluation score".into());}
  let best=(0..3).max_by(|&a,&b|p[a].total_cmp(&p[b]).then_with(||b.cmp(&a))).unwrap();matrix[row.label][best]+=1;loss-=p[row.label].max(1e-20).ln()as f64;}
 let correct=(0..3).map(|i|matrix[i][i]).sum::<u64>();let macro_accuracy=(0..3).map(|i|matrix[i][i]as f64/matrix[i].iter().sum::<u64>().max(1)as f64).sum::<f64>()/3.;
 Ok(json!({"rows":rows.len(),"correct":correct,"accuracy":correct as f64/rows.len()as f64,"macroAccuracy":macro_accuracy,"meanCrossEntropy":loss/rows.len()as f64,"confusionMatrixOriginalRowsPredictedColumns":matrix,"labels":LABELS}))
}
pub fn fit(train:&[Example],selection:&[Example],source_digest:&str,selection_digest:&str,seed:u64,epochs:u32,grant:u64,c:&AtomicBool,mut progress:impl FnMut(&Value))->Result<Value,String>{
 if train.is_empty()||selection.is_empty()||epochs==0{return Err("E_INPUT: original training partitions and positive trial epochs".into());}
 let required=((TOTAL as u64).saturating_mul(12)).saturating_add(train.iter().chain(selection).map(Example::byte_estimate).sum::<u64>()).saturating_add((train.len()as u64).saturating_mul(8)).saturating_add(4<<20);
 if required>grant{return Err(format!("E_RESOURCE: native neural learning requires {required} bytes"));}
 let mut w=Weights::initialized(seed);let mut order=(0..train.len()).collect::<Vec<_>>();let mut rng=Rng(seed^0x7d74a4bc);let mut trials=vec![];let mut best=None::<(f64,u32,Weights)>;
 for e in 1..=epochs{check(c)?;for i in (1..order.len()).rev(){order.swap(i,(rng.next()%(i as u64+1))as usize);}
  let rate=0.035/(1.+0.5*(e-1)as f32);let mut loss=0f64;
  for (i,&at) in order.iter().enumerate(){check(c)?;loss+=w.train_one(&train[at],rate)?as f64;if(i+1)%20000==0{progress(&json!({"epoch":e,"observedTrainingRows":i+1,"totalTrainingRows":train.len(),"runningMeanCrossEntropy":loss/(i+1)as f64}));}}
  let evaluated=assess(&w,selection,c)?;let score=evaluated["macroAccuracy"].as_f64().unwrap_or(0.);let row=json!({"epoch":e,"actualNativeTrainingRows":train.len(),"learningRate":rate,"onlineMeanCrossEntropy":loss/train.len()as f64,"selection":evaluated});progress(&row);trials.push(row);
  if best.as_ref().is_none_or(|(old,_,_)|score>*old){best=Some((score,e,w.clone()));}
 }
 let(_,epoch,selected)=best.ok_or("E_INVARIANT: no original native neural candidate")?;
 let model=selected.freeze(source_digest.into(),selection_digest.into(),seed,epochs,epoch,train.len(),selection.len());
 Ok(json!({"schema":"asterion.control.owned-neural-pair-fit/1","actualNativeFit":true,"externalModel":false,"heldOpened":false,"heldParametersUpdated":false,"selectionCriterion":"macro original selection accuracy, first epoch on exact ties","trainingRows":train.len(),"selectionRows":selection.len(),"parameterCount":TOTAL,"physicalMemoryEstimate":required,"nativeEpochTrials":trials,"model":model,"activationAuthorized":false,"generalLanguageQualified":false}))
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn trainable_original_embeddings_and_classifier_improve_on_small_actual_source(){
  let c=AtomicBool::new(false);let mut rows=vec![];for _ in 0..100{for (p,h,k)in [("a red dog","a red dog",0),("a red dog","a green boat",2),("a green boat","a boat outside",1)]{rows.push(example(p,h,k).unwrap());}}
  let w=Weights::initialized(42);let initial=assess(&w,&rows,&c).unwrap();
  let r=fit(&rows,&rows,"training","selection",42,3,64<<20,&c,|_|{}).unwrap();let m:NeuralModel=serde_json::from_value(r["model"].clone()).unwrap();let learned=Weights::load(&m).unwrap();let final_=assess(&learned,&rows,&c).unwrap();
  assert!(final_["meanCrossEntropy"].as_f64().unwrap()<initial["meanCrossEntropy"].as_f64().unwrap());assert_eq!(final_["correct"],rows.len());assert!(m.parameter_bits.len()>100000);
 }
}
