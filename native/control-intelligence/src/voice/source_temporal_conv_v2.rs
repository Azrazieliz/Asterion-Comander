//! Gated, normalized multiscale acoustic representation. Learnable channel
//! gates and per-channel cross-scale readout precede independent CTC heads.
//! The same finite receptive field supports batch and exact source streaming.
use serde::{Deserialize,Serialize};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool,Ordering};
#[path="../../../control-language-structure/src/causal_sequence/numerics.rs"]
mod numerics;
const D:usize=99;
const OFFSETS:[isize;4]=[-2,-1,0,1];
pub const SCHEMA:&str="asterion.control.gated-multiscale-acoustic/1";
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
pub struct Architecture{pub schema:String,pub width:usize,pub dilations:Vec<usize>}
impl Architecture{
 pub fn validate(&self)->Result<(),String>{
  if self.schema!=SCHEMA||!(64..=512).contains(&self.width)||!(3..=12).contains(&self.dilations.len())||
    self.dilations.iter().any(|d|!(1..=16).contains(d))||self.dilations.iter().sum::<usize>()>32{return Err("E_CONV_ARCHITECTURE: bounded native gated multiscale architecture required".into());}Ok(())
 }
 pub fn future_hops(&self)->usize{self.dilations.iter().sum()}
 pub fn parameter_count(&self,c:usize,p:usize)->Result<usize,String>{self.validate()?;Ok(Layout::new(self,c,p).n)}
}
#[derive(Clone,Copy)]struct Block{depth:usize,gamma:usize,beta:usize,value:usize,value_bias:usize,gate:usize,gate_bias:usize}
struct Layout{h:usize,input_bias:usize,blocks:Vec<Block>,skip:usize,chars:usize,char_bias:usize,phones:usize,phone_bias:usize,n:usize}
impl Layout{fn new(spec:&Architecture,c:usize,p:usize)->Self{
 let h=spec.width;let input_bias=D*h;let mut pos=input_bias+h;let mut blocks=vec![];
 for _ in &spec.dilations{
  let depth=pos;let gamma=depth+4*h;let beta=gamma+h;let value=beta+h;let value_bias=value+h*h;let gate=value_bias+h;let gate_bias=gate+h*h;
  blocks.push(Block{depth,gamma,beta,value,value_bias,gate,gate_bias});pos=gate_bias+h;
 }
 let skip=pos;let chars=skip+(spec.dilations.len()+1)*h;let char_bias=chars+h*c;let phones=char_bias+c;let phone_bias=phones+h*p;
 Self{h,input_bias,blocks,skip,chars,char_bias,phones,phone_bias,n:phone_bias+p}
}}
#[derive(Clone)]struct Frame{hidden:Vec<f32>,mixed:Vec<f32>}
fn linear(x:&[f32],w:&[f32],b:&[f32])->Vec<f32>{
 let mut y=b.to_vec();let n=y.len();
 for(i,&v)in x.iter().enumerate(){numerics::axpy(&mut y,&w[i*n..(i+1)*n],v);}y
}
fn softmax_mix(spec:&Architecture,l:&Layout,w:&[f32])->Vec<Vec<f32>>{
 let h=spec.width;let n=spec.dilations.len()+1;let mut mix=vec![vec![0.;h];n];
 for j in 0..h{
  let max=(0..n).map(|k|w[l.skip+k*h+j]).fold(f32::NEG_INFINITY,f32::max);
  let mut z=0.;for k in 0..n{let e=(w[l.skip+k*h+j]-max).exp();mix[k][j]=e;z+=e;}
  for r in &mut mix{r[j]/=z;}
 }mix
}
fn initial(l:&Layout,w:&[f32],mix:&[Vec<f32>],x:&[f32])->Frame{
 let h=l.h;let mut hidden=linear(x,&w[..l.input_bias],&w[l.input_bias..l.input_bias+h]);
 for v in &mut hidden{*v=v.tanh();}
 let mixed=hidden.iter().zip(&mix[0]).map(|(x,m)|x*m).collect();Frame{hidden,mixed}
}
fn block<'a>(l:&Layout,w:&[f32],mix:&[Vec<f32>],i:usize,center:&Frame,neighbors:impl Iterator<Item=(usize,&'a Frame)>)->Frame{
 let h=l.h;let b=l.blocks[i];let mut dep=vec![0.;h];
 for(k,x)in neighbors{for j in 0..h{dep[j]+=x.hidden[j]*w[b.depth+k*h+j];}}
 let mean=dep.iter().sum::<f32>()/(h as f32);let variance=dep.iter().map(|x|(x-mean)*(x-mean)).sum::<f32>()/(h as f32);let inv=(variance+1e-5).sqrt().recip();
 let norm=dep.iter().enumerate().map(|(j,x)|(x-mean)*inv*w[b.gamma+j]+w[b.beta+j]).collect::<Vec<_>>();
 let value=linear(&norm,&w[b.value..b.value_bias],&w[b.value_bias..b.value_bias+h]);
 let gate=linear(&norm,&w[b.gate..b.gate_bias],&w[b.gate_bias..b.gate_bias+h]);
 let mut hidden=center.hidden.clone();let mut mixed=center.mixed.clone();
 for j in 0..h{let g=1./(1.+(-gate[j].clamp(-40.,40.)).exp());hidden[j]+=0.5*value[j].tanh()*g;mixed[j]+=hidden[j]*mix[i+1][j];}
 Frame{hidden,mixed}
}
fn output(l:&Layout,w:&[f32],f:&Frame,c:usize,p:usize)->(Vec<f32>,Vec<f32>){
 (linear(&f.mixed,&w[l.chars..l.char_bias],&w[l.char_bias..l.char_bias+c]),
  linear(&f.mixed,&w[l.phones..l.phone_bias],&w[l.phone_bias..l.phone_bias+p]))
}
pub(super) fn infer(spec:&Architecture,w:&[f32],c:usize,p:usize,features:&[i8])->Result<(Vec<Vec<f32>>,Vec<Vec<f32>>),String>{
 spec.validate()?;let l=Layout::new(spec,c,p);
 if w.len()!=l.n||features.is_empty()||features.len()%D!=0{return Err("E_CONV_ARCHITECTURE: exact numerical layout".into());}
 let mix=softmax_mix(spec,&l,w);let mut frames=features.chunks_exact(D).map(|f|initial(&l,w,&mix,&f.iter().map(|x|*x as f32/32.).collect::<Vec<_>>())).collect::<Vec<_>>();
 for(i,&d)in spec.dilations.iter().enumerate(){
  let next=(0..frames.len()).map(|t|{
   let neighbors=OFFSETS.iter().enumerate().filter_map(|(k,o)|{let a=t as isize+o*d as isize;if a<0{None}else{frames.get(a as usize).map(|f|(k,f))}});
   block(&l,w,&mix,i,&frames[t],neighbors)
  }).collect();frames=next;
 }
 let (chars,phones)=frames.iter().map(|f|output(&l,w,f,c,p)).unzip::<_,_,Vec<_>,Vec<_>>();
 if chars.iter().chain(&phones).flatten().any(|v|!v.is_finite()){return Err("E_CONV_ARCHITECTURE: nonfinite source emission".into());}
 Ok((chars,phones))
}
#[derive(Default)]struct Stage{rows:VecDeque<Frame>,base:usize,next:usize,received:usize}
impl Stage{
 fn feed(&mut self,rows:Vec<Frame>){self.received+=rows.len();self.rows.extend(rows);}
 fn row(&self,i:usize)->Option<&Frame>{i.checked_sub(self.base).and_then(|k|self.rows.get(k))}
 fn drain(&mut self,spec:&Architecture,l:&Layout,w:&[f32],mix:&[Vec<f32>],i:usize,terminal:bool,stop:&AtomicBool)->Result<Vec<Frame>,String>{
  let d=spec.dilations[i];let mut out=vec![];
  while self.next<self.received&&(terminal||self.next+d<self.received){
   if stop.load(Ordering::Acquire){return Err("E_CANCELLED: native acoustic context retired".into());}
   let t=self.next;let center=self.row(t).ok_or("E_CONV_STREAM: missing exact source center")?;
   let neighbors=OFFSETS.iter().enumerate().filter_map(|(k,o)|{let a=t as isize+o*d as isize;if a<0||a>=self.received as isize{None}else{self.row(a as usize).map(|x|(k,x))}});
   out.push(block(l,w,mix,i,center,neighbors));self.next+=1;
   let retain=self.next.saturating_sub(2*d);
   while self.base<retain&&!self.rows.is_empty(){self.rows.pop_front();self.base+=1;}
  }
  Ok(out)
 }
}
pub(super) struct Stream<'a>{spec:Architecture,layout:Layout,w:&'a[f32],mix:Vec<Vec<f32>>,stages:Vec<Stage>,c:usize,p:usize}
impl<'a> Stream<'a>{
 pub fn new(spec:&Architecture,w:&'a[f32],c:usize,p:usize)->Result<Self,String>{
  spec.validate()?;let layout=Layout::new(spec,c,p);if layout.n!=w.len(){return Err("E_CONV_ARCHITECTURE: exact streaming parameters".into());}
  let mix=softmax_mix(spec,&layout,w);Ok(Self{spec:spec.clone(),layout,w,mix,stages:(0..spec.dilations.len()).map(|_|Stage::default()).collect(),c,p})
 }
 fn drain_stage(&mut self,i:usize,terminal:bool,stop:&AtomicBool)->Result<Vec<Frame>,String>{
  self.stages[i].drain(&self.spec,&self.layout,self.w,&self.mix,i,terminal,stop)
 }
 fn downstream(&mut self,mut rows:Vec<Frame>,start:usize,stop:&AtomicBool)->Result<Vec<(Vec<f32>,Vec<f32>)>,String>{
  for i in start..self.stages.len(){self.stages[i].feed(rows);rows=self.drain_stage(i,false,stop)?;}
  let out=rows.iter().map(|f|output(&self.layout,self.w,f,self.c,self.p)).collect::<Vec<_>>();
  if out.iter().any(|(c,p)|c.iter().chain(p).any(|x|!x.is_finite())){return Err("E_CONV_STREAM: nonfinite gated multiscale emission".into());}
  Ok(out)
 }
 pub fn observe(&mut self,x:&[f32],stop:&AtomicBool)->Result<Vec<(Vec<f32>,Vec<f32>)>,String>{
  if x.len()!=D{return Err("E_CONV_STREAM: exact original frontend dimensions".into());}
  let row=initial(&self.layout,self.w,&self.mix,x);self.downstream(vec![row],0,stop)
 }
 pub fn finish(&mut self,stop:&AtomicBool)->Result<Vec<(Vec<f32>,Vec<f32>)>,String>{
  let mut out=vec![];for i in 0..self.stages.len(){let rows=self.drain_stage(i,true,stop)?;out.extend(self.downstream(rows,i+1,stop)?);}Ok(out)
 }
 pub fn retained(&self)->usize{self.stages.iter().map(|s|s.rows.len()).sum()}
 pub fn cancel(&mut self){for s in &mut self.stages{s.rows.clear();}}
}
