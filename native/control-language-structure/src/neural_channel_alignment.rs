//! Trainable channel-preserving global residual and bidirectional attention over original raw
//! sentence pairs. No external model or precomputed teacher predictions.
use crate::neural_pair::{SourcePair,LABELS};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool,Ordering};
const E:usize=24;const POOLS:usize=3;const D:usize=E*POOLS;const B:usize=8192;const VOCAB:usize=POOLS*B;const H:usize=128;const INPUT:usize=8*D+8;
const EMB:usize=VOCAB*E;const W1:usize=EMB;const B1:usize=W1+INPUT*H;const W2:usize=B1+H;const B2:usize=W2+H*3;const MATCH:usize=B2+3;const TOTAL:usize=MATCH+1;
type V=[f32;D];
#[derive(Clone)]struct Token{ids:Vec<usize>,identity:u64}
#[derive(Clone)]pub struct Example{p:Vec<Token>,h:Vec<Token>,stats:[f32;8],label:usize}
#[derive(Clone,Serialize,Deserialize)]pub struct Model{pub schema:String,pub training_source_digest:String,pub selection_digest:String,pub epochs:u32,pub selected_epoch:u32,pub training_rows:usize,pub selection_rows:usize,pub parameter_bits:Vec<u32>}
#[derive(Clone)]pub struct Network{weights:Vec<f32>}
struct Rng(u64);impl Rng{fn next(&mut self)->u64{self.0=self.0.wrapping_add(0x9e3779b97f4a7c15);let mut z=self.0;z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);z^(z>>31)}fn uniform(&mut self)->f32{((self.next()>>40)as f32/(1u32<<24)as f32)*2.-1.}}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native token alignment training".into())}else{Ok(())}}
fn tokenize(s:&str)->Vec<String>{s.split(|ch:char|!ch.is_alphanumeric()&&ch!='\'').filter(|w|!w.is_empty()).map(str::to_lowercase).collect()}
fn hash(parts:&[&str])->u64{let mut h=14695981039346656037u64;for part in parts{for b in (part.len()as u64).to_le_bytes().iter().chain(part.as_bytes()){h=(h^*b as u64).wrapping_mul(1099511628211);}}h}
fn bucket(pool:usize,parts:&[&str])->usize{pool*B+(hash(parts)as usize%B)}
fn tokens(words:&[String])->Vec<Token>{
 words.iter().enumerate().map(|(i,w)|{
  let left=if i==0{"^"}else{words[i-1].as_str()};let right=words.get(i+1).map(String::as_str).unwrap_or("$");
  let mut ids=vec![bucket(0,&[w]),bucket(1,&["left",left,w]),bucket(1,&["right",w,right])];
  let chars=std::iter::once('^').chain(w.chars()).chain(std::iter::once('$')).collect::<Vec<_>>();
  for span in chars.windows(3){let piece=span.iter().collect::<String>();ids.push(bucket(2,&[&piece]));}
  Token{ids,identity:hash(&[w])}
 }).collect()
}
impl Example{
 pub fn from_source(row:&SourcePair)->Result<Self,String>{
  let p=tokenize(&row.premise);let h=tokenize(&row.hypothesis);if p.is_empty()||h.is_empty(){return Err("E_EVIDENCE: original nonempty pair".into());}
  let label=LABELS.iter().position(|v|*v==row.label).ok_or("E_EVIDENCE: original relation label")?;
  let a=p.iter().collect::<BTreeSet<_>>();let b=h.iter().collect::<BTreeSet<_>>();let n=p.len().max(h.len())as f32;let inter=a.intersection(&b).count()as f32;
  let stats=[(p.len()as f32).ln_1p(),(h.len()as f32).ln_1p(),(p.len()as f32-h.len()as f32)/n,inter/a.union(&b).count().max(1)as f32,inter/a.len()as f32,inter/b.len()as f32,(p==h)as u8 as f32,p.iter().zip(&h).take_while(|(a,b)|a==b).count()as f32/n];
  Ok(Self{p:tokens(&p),h:tokens(&h),stats,label})
 }
 fn bytes(&self)->u64{self.p.iter().chain(&self.h).map(|t|64+(t.ids.capacity()*8)as u64).sum::<u64>()+256}
 fn workspace(&self)->u64{(self.p.len()as u64).saturating_mul(self.h.len()as u64).saturating_mul(16).saturating_add(((self.p.len()+self.h.len())as u64).saturating_mul(D as u64*24)).saturating_add(65536)}
}
fn dot(a:&V,b:&V)->f32{a.iter().zip(b).map(|(x,y)|x*y).sum()}
fn softmax(row:&mut[f32]){
 let max=row.iter().copied().fold(f32::NEG_INFINITY,f32::max);let z=row.iter().map(|v|(*v-max).exp()).sum::<f32>();for v in row{*v=(*v-max).exp()/z;}
}
struct Direction{weights:Vec<f32>,aligned:Vec<V>}
struct Forward{p:Vec<V>,h:Vec<V>,ph:Direction,hp:Direction,x:[f32;INPUT],hidden:[f32;H],prob:[f32;3]}
impl Network{
 pub fn new(seed:u64)->Self{
  let mut r=Rng(seed);let mut w=vec![0.;TOTAL];for v in &mut w[..EMB]{*v=r.uniform()*0.16;}
  let s=(6./(H+INPUT)as f32).sqrt();for v in &mut w[W1..B1]{*v=r.uniform()*s;}
  let s=(6./(H+3)as f32).sqrt();for v in &mut w[W2..B2]{*v=r.uniform()*s;}w[MATCH]=1.;Self{weights:w}
 }
 pub fn load(m:&Model)->Result<Self,String>{if m.schema!="asterion.control.owned-channel-alignment/1"||m.parameter_bits.len()!=TOTAL{return Err("E_INTEGRITY: native alignment model shape".into());}let w=m.parameter_bits.iter().map(|&b|f32::from_bits(b)).collect::<Vec<_>>();if w.iter().any(|v|!v.is_finite()){return Err("E_INTEGRITY: native alignment model numeric extent".into());}Ok(Self{weights:w})}
 fn encode(&self,tokens:&[Token])->Vec<V>{tokens.iter().map(|t|{
  let mut v=[0.;D];let mut counts=[0usize;POOLS];for &id in &t.ids{counts[id/B]+=1;}for &id in &t.ids{let pool=id/B;let base=id*E;let n=1./counts[pool]as f32;for k in 0..E{v[pool*E+k]+=self.weights[base+k]*n;}}v
 }).collect()}
 fn direction(&self,a:&[V],b:&[V],ta:&[Token],tb:&[Token])->Direction{
  let mut weights=vec![0.;a.len()*b.len()];let mut aligned=vec![[0.;D];a.len()];let scale=1./(D as f32).sqrt();
  for(i,u)in a.iter().enumerate(){let row=&mut weights[i*b.len()..(i+1)*b.len()];for(j,v)in b.iter().enumerate(){row[j]=scale*dot(u,v)+if ta[i].identity==tb[j].identity{self.weights[MATCH]}else{0.};}
   softmax(row);for(j,v)in b.iter().enumerate(){for k in 0..D{aligned[i][k]+=row[j]*v[k];}}
  }Direction{weights,aligned}
 }
 fn forward(&self,e:&Example)->Forward{
  let p=self.encode(&e.p);let h=self.encode(&e.h);let ph=self.direction(&p,&h,&e.p,&e.h);let hp=self.direction(&h,&p,&e.h,&e.p);let mut x=[0.;INPUT];
  for(i,v)in p.iter().enumerate(){let n=1./p.len()as f32;for k in 0..D{x[k]+=v[k]*n;let a=ph.aligned[i][k];x[2*D+k]+=(v[k]-a)*(v[k]-a)*n;x[3*D+k]+=v[k]*a*n;}}
  for(i,v)in h.iter().enumerate(){let n=1./h.len()as f32;for k in 0..D{x[D+k]+=v[k]*n;let a=hp.aligned[i][k];x[4*D+k]+=(v[k]-a)*(v[k]-a)*n;x[5*D+k]+=v[k]*a*n;}}
  for k in 0..D{x[6*D+k]=(x[k]-x[D+k]).abs();x[7*D+k]=x[k]*x[D+k];}x[8*D..].copy_from_slice(&e.stats);let mut hidden=[0.;H];for j in 0..H{let base=W1+j*INPUT;let mut s=self.weights[B1+j];for k in 0..INPUT{s+=self.weights[base+k]*x[k];}hidden[j]=s.max(0.);}
  let mut prob=[0.;3];for j in 0..3{let base=W2+j*H;let mut s=self.weights[B2+j];for k in 0..H{s+=self.weights[base+k]*hidden[k];}prob[j]=s;}softmax(&mut prob);
  Forward{p,h,ph,hp,x,hidden,prob}
 }
 fn reverse_alignment(a:&[V],b:&[V],ta:&[Token],tb:&[Token],dir:&Direction,g_difference:&[f32],g_product:&[f32],da:&mut[V],db:&mut[V])->f32{
  let n=1./a.len()as f32;let scale=1./(D as f32).sqrt();let mut bias=0.;
  for(i,u)in a.iter().enumerate(){let att=dir.aligned[i];let mut d_att=[0.;D];
   for k in 0..D{let diff=2.*(u[k]-att[k])*g_difference[k]*n;da[i][k]+=diff+att[k]*g_product[k]*n;d_att[k]=-diff+u[k]*g_product[k]*n;}
   for(j,v)in b.iter().enumerate(){let w=dir.weights[i*b.len()+j];let mut ds=0.;for k in 0..D{ds+=d_att[k]*(v[k]-att[k]);}ds*=w;
    for k in 0..D{db[j][k]+=w*d_att[k]+ds*scale*u[k];da[i][k]+=ds*scale*v[k];}
    if ta[i].identity==tb[j].identity{bias+=ds;}
   }
  }bias
 }
 pub fn predict(&self,e:&Example)->[f32;3]{self.forward(e).prob}
 fn train_one(&mut self,e:&Example,rate:f32)->Result<f32,String>{
  let f=self.forward(e);if f.prob.iter().any(|v|!v.is_finite()){return Err("E_INVARIANT: native alignment probability".into());}
  let mut dp=f.prob;dp[e.label]-=1.;let mut dh=[0.;H];let mut dx=[0.;INPUT];
  for j in 0..3{self.weights[B2+j]-=rate*dp[j];for k in 0..H{let idx=W2+j*H+k;dh[k]+=self.weights[idx]*dp[j];self.weights[idx]-=rate*dp[j]*f.hidden[k];}}
  for j in 0..H{let t=if f.hidden[j]>0.{dh[j]}else{0.};self.weights[B1+j]-=rate*t;for k in 0..INPUT{let idx=W1+j*INPUT+k;dx[k]+=self.weights[idx]*t;self.weights[idx]-=rate*t*f.x[k];}}
  let mut gp=vec![[0.;D];f.p.len()];let mut gh=vec![[0.;D];f.h.len()];
  for v in &mut gp{for k in 0..D{let u=f.x[k];let z=f.x[D+k];v[k]=(dx[k]+(u-z).signum()*dx[6*D+k]+z*dx[7*D+k])/f.p.len()as f32;}}
  for v in &mut gh{for k in 0..D{let u=f.x[k];let z=f.x[D+k];v[k]=(dx[D+k]-(u-z).signum()*dx[6*D+k]+u*dx[7*D+k])/f.h.len()as f32;}}
  let bias=Self::reverse_alignment(&f.p,&f.h,&e.p,&e.h,&f.ph,&dx[2*D..3*D],&dx[3*D..4*D],&mut gp,&mut gh)+Self::reverse_alignment(&f.h,&f.p,&e.h,&e.p,&f.hp,&dx[4*D..5*D],&dx[5*D..6*D],&mut gh,&mut gp);
  self.weights[MATCH]-=rate*bias;
  for (tokens,gradients)in [(&e.p,&gp),(&e.h,&gh)]{for(t,g)in tokens.iter().zip(gradients){let mut counts=[0usize;POOLS];for &id in &t.ids{counts[id/B]+=1;}for &id in &t.ids{let pool=id/B;let scale=rate/counts[pool]as f32;for k in 0..E{self.weights[id*E+k]-=scale*g[pool*E+k];}}}}
  Ok(-f.prob[e.label].max(1e-20).ln())
 }
}
pub fn assess(w:&Network,rows:&[Example],c:&AtomicBool)->Result<Value,String>{
 if rows.is_empty(){return Err("E_EVIDENCE: original alignment rows empty".into());}let mut matrix=[[0u64;3];3];let mut loss=0.;
 for r in rows{check(c)?;let p=w.forward(r).prob;if p.iter().any(|v|!v.is_finite()){return Err("E_INVARIANT: alignment score nonfinite".into());}let best=(0..3).max_by(|&a,&b|p[a].total_cmp(&p[b]).then_with(||b.cmp(&a))).unwrap();matrix[r.label][best]+=1;loss-=p[r.label].max(1e-20).ln()as f64;}
 let correct=(0..3).map(|i|matrix[i][i]).sum::<u64>();let macro_accuracy=(0..3).map(|i|matrix[i][i]as f64/matrix[i].iter().sum::<u64>().max(1)as f64).sum::<f64>()/3.;
 Ok(json!({"rows":rows.len(),"correct":correct,"accuracy":correct as f64/rows.len()as f64,"macroAccuracy":macro_accuracy,"meanCrossEntropy":loss/rows.len()as f64,"confusionMatrixOriginalRowsPredictedColumns":matrix,"labels":LABELS}))
}
pub fn fit(train:&[Example],selection:&[Example],source:&str,selection_digest:&str,epochs:u32,memory:u64,c:&AtomicBool,mut progress:impl FnMut(&Value))->Result<Value,String>{
 if train.is_empty()||selection.is_empty()||epochs==0{return Err("E_INPUT: original alignment fitting partitions".into());}
 let required=(TOTAL as u64).saturating_mul(12).saturating_add(train.iter().chain(selection).map(Example::bytes).sum::<u64>()).saturating_add(train.iter().chain(selection).map(Example::workspace).max().unwrap_or(0)).saturating_add(train.len()as u64*8).saturating_add(4<<20);
 if required>memory{return Err(format!("E_RESOURCE: native token alignment requires {required} bytes"));}
 let mut w=Network::new(0x6173746572696f6e);let mut rng=Rng(0x6269646972656374);let mut order=(0..train.len()).collect::<Vec<_>>();let mut selected=None::<(f64,u32,Network)>;let mut history=vec![];
 for epoch in 1..=epochs{check(c)?;for i in(1..order.len()).rev(){order.swap(i,(rng.next()%(i as u64+1))as usize);}let rate=0.035/(1.+0.5*(epoch-1)as f32);let mut loss=0.;
  for(i,&idx)in order.iter().enumerate(){check(c)?;loss+=w.train_one(&train[idx],rate)?as f64;if(i+1)%20000==0{progress(&json!({"epoch":epoch,"actualTrainingRows":i+1,"totalTrainingRows":train.len(),"runningMeanCrossEntropy":loss/(i+1)as f64}));}}
  let score=assess(&w,selection,c)?;let m=score["macroAccuracy"].as_f64().unwrap_or(0.);let row=json!({"epoch":epoch,"actualTrainingRows":train.len(),"onlineMeanCrossEntropy":loss/train.len()as f64,"selection":score,"matchBias":w.weights[MATCH]});progress(&row);history.push(row);
  if selected.as_ref().is_none_or(|(old,_,_)|m>*old){selected=Some((m,epoch,w.clone()));}
 }
 let(_,epoch,best)=selected.unwrap();let model=Model{schema:"asterion.control.owned-channel-alignment/1".into(),training_source_digest:source.into(),selection_digest:selection_digest.into(),epochs,selected_epoch:epoch,training_rows:train.len(),selection_rows:selection.len(),parameter_bits:best.weights.iter().map(|v|v.to_bits()).collect()};
 Ok(json!({"schema":"asterion.control.owned-channel-alignment-fit/1","actualNativeFit":true,"parameterCount":TOTAL,"architecture":"separate learned token, directional neighbor and character channels; global directional residual products and differences; two directed differentiable attention distributions and nonlinear relation classifier","nativeTrials":history,"model":model,"heldOpened":false,"heldParametersUpdated":false,"externalModel":false,"candidateActivated":false}))
}
#[cfg(test)]mod tests{use super::*;#[test]fn trainable_alignment_decreases_loss(){
 let row=|p:&str,h:&str,l:&str|Example::from_source(&SourcePair{id:"test".into(),group:"test".into(),premise:p.into(),hypothesis:h.into(),label:l.into()}).unwrap();
 let mut data=vec![];for _ in 0..80{data.extend([row("dog chases cat","dog chases cat","entailment"),row("dog chases cat","cat chases dog","neutral"),row("dog chases cat","dog is not chasing cat","contradiction")]);}
 let c=AtomicBool::new(false);let initial=assess(&Network::new(0x6173746572696f6e),&data,&c).unwrap();
 let r=fit(&data,&data,"training","selection",3,64<<20,&c,|_|{}).unwrap();let m:Model=serde_json::from_value(r["model"].clone()).unwrap();let end=assess(&Network::load(&m).unwrap(),&data,&c).unwrap();assert!(end["meanCrossEntropy"].as_f64().unwrap()<initial["meanCrossEntropy"].as_f64().unwrap());
}}
