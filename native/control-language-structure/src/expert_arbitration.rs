//! Native candidate arbitration: train a context-dependent mixture of
//! frozen learned representations; compare against static mixtures and
//! independent source-group selection before a new held assessment.
use crate::{neural_pair::{SourcePair,Example as PExample,Weights,NeuralModel,LABELS},neural_channel_alignment::{Example as CExample,Model as CModel,Network}};
use serde::{Deserialize,Serialize};use serde_json::{json,Value};use sha2::{Digest,Sha256};
use std::{fs,io::{BufRead,BufReader},collections::BTreeSet};
const F:usize=17;
pub fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
pub struct Experts{incumbent:Weights,pooling:Weights,channel:Network,pub pins:[String;3]}
impl Experts{
 pub fn load(paths:&[String])->Self{let raw=paths.iter().map(|p|fs::read(p).unwrap()).collect::<Vec<_>>();Self::load_raw([&raw[0],&raw[1],&raw[2]]).unwrap()}
 pub fn load_raw(raw:[&[u8];3])->Result<Self,String>{
  let f=raw.iter().map(|v|serde_json::from_slice::<Value>(v).map_err(|e|e.to_string())).collect::<Result<Vec<_>,_>>()?;
  let a:NeuralModel=serde_json::from_value(f[0]["model"].clone()).map_err(|e|e.to_string())?;
  let b:NeuralModel=serde_json::from_value(f[1]["model"].clone()).map_err(|e|e.to_string())?;
  let c:CModel=serde_json::from_value(f[2]["model"].clone()).map_err(|e|e.to_string())?;
  Ok(Self{incumbent:Weights::load(&a)?,pooling:Weights::load(&b)?,channel:Network::load(&c)?,pins:[sha(raw[0]),sha(raw[1]),sha(raw[2])]})
 }
 pub fn row(&self,r:SourcePair)->Row{
  let pe=PExample::from_source(&r).unwrap();let ce=CExample::from_source(&r).unwrap();let predictions=[self.incumbent.predict(&pe),self.pooling.predict(&pe),self.channel.predict(&ce)];assert!(predictions.iter().flatten().all(|v|v.is_finite()&&*v>=0.));
  let p=r.premise.split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).map(str::to_lowercase).collect::<BTreeSet<_>>();let h=r.hypothesis.split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).map(str::to_lowercase).collect::<BTreeSet<_>>();
  let mut x=[0.;F];for i in 0..3{for j in 0..3{x[i*3+j]=predictions[i][j];}x[9+i]=-predictions[i].iter().map(|v|v.max(1e-20)*v.max(1e-20).ln()).sum::<f32>();x[12+i]=predictions[i].iter().copied().fold(0.,f32::max);}
  x[15]=(p.len()as f32-h.len()as f32)/p.len().max(h.len()).max(1)as f32;x[16]=p.intersection(&h).count()as f32/p.union(&h).count().max(1)as f32;
  Row{group:r.group,predictions,x,label:LABELS.iter().position(|v|*v==r.label).unwrap()}
 }
}
#[derive(Clone)]pub struct Row{pub group:String,pub predictions:[[f32;3];3],x:[f32;F],label:usize}
#[derive(Clone,Deserialize,Serialize)]#[serde(tag="kind",rename_all="kebab-case")]
pub enum Candidate{Static{quarters:[u8;3]},Gate{weight_bits:Vec<u32>}}
fn softmax(x:&mut[f32;3]){let max=x.iter().copied().fold(f32::NEG_INFINITY,f32::max);let z=x.iter().map(|v|(*v-max).exp()).sum::<f32>();for v in x{*v=(*v-max).exp()/z;}}
fn gate(w:&[f32],r:&Row)->[f32;3]{let mut g=[0.;3];for i in 0..3{g[i]=w[i*(F+1)+F]+w[i*(F+1)..i*(F+1)+F].iter().zip(&r.x).map(|(a,b)|a*b).sum::<f32>();}softmax(&mut g);g}
fn mix(g:[f32;3],r:&Row)->[f32;3]{let mut out=[0.;3];for i in 0..3{for k in 0..3{out[k]+=g[i]*r.predictions[i][k];}}out}
impl Candidate{pub fn prediction(&self,r:&Row)->[f32;3]{match self{Self::Static{quarters}=>mix(quarters.map(|v|v as f32/4.),r),Self::Gate{weight_bits}=>mix(gate(&weight_bits.iter().map(|&v|f32::from_bits(v)).collect::<Vec<_>>(),r),r)}}}
pub fn assess(candidate:&Candidate,rows:&[Row])->Value{let mut matrix=[[0u64;3];3];let mut loss=0.;for r in rows{let p=candidate.prediction(r);let best=(0..3).max_by(|&a,&b|p[a].total_cmp(&p[b]).then_with(||b.cmp(&a))).unwrap();matrix[r.label][best]+=1;loss-=p[r.label].max(1e-20).ln()as f64;}let correct=(0..3).map(|i|matrix[i][i]).sum::<u64>();let macro_accuracy=(0..3).map(|i|matrix[i][i]as f64/matrix[i].iter().sum::<u64>().max(1)as f64).sum::<f64>()/3.;json!({"rows":rows.len(),"correct":correct,"macroAccuracy":macro_accuracy,"meanCrossEntropy":loss/rows.len()as f64,"matrix":matrix,"labels":LABELS})}
pub fn read(path:&str,experts:&Experts)->(Vec<Row>,String){let raw=fs::read(path).unwrap();let source=sha(&raw);let mut rows=vec![];for l in BufReader::new(raw.as_slice()).lines(){let r:SourcePair=serde_json::from_str(&l.unwrap()).unwrap();rows.push(experts.row(r));if rows.len()%5000==0{eprintln!("actual native expert evidence rows {}",rows.len());}}(rows,source)}
pub fn train_gate(rows:&[Row],epochs:u32)->Vec<Candidate>{
 let mut w=vec![0.;3*(F+1)];let mut versions=vec![];
 for epoch in 0..epochs{let rate=0.035/(1.+epoch as f32*0.4);for r in rows{
  let g=gate(&w,r);let p=mix(g,r)[r.label].max(1e-12);for i in 0..3{let d=g[i]*(1.-r.predictions[i][r.label]/p);let base=i*(F+1);for j in 0..F{w[base+j]-=rate*(d*r.x[j]+1e-4*w[base+j]);}w[base+F]-=rate*d;}
 }versions.push(Candidate::Gate{weight_bits:w.iter().map(|v|v.to_bits()).collect()});}versions
}
pub fn rank_frozen(experts:&Experts,frozen:&[u8],premise:&str,hypothesis:&str)->Result<Value,String>{
 let receipt:Value=serde_json::from_slice(frozen).map_err(|e|e.to_string())?;
 if receipt["schema"]!="asterion.control.native-frozen-expert-arbitration/1"||receipt["expertModelFileSha256"]!=json!(experts.pins)||receipt["candidateActivated"]!=false{return Err("E_REVISION: original expert arbitration receipt".into());}
 if !premise.chars().any(|c|c.is_alphanumeric())||!hypothesis.chars().any(|c|c.is_alphanumeric()){return Err("E_EVIDENCE: original nonempty pair".into());}
 let selected:Candidate=serde_json::from_value(receipt["selectedCandidate"].clone()).map_err(|e|e.to_string())?;
 match &selected{Candidate::Static{quarters} if quarters.iter().map(|&v|v as u32).sum::<u32>()==4=>{},Candidate::Gate{weight_bits} if weight_bits.len()==3*(F+1)&&weight_bits.iter().all(|&v|f32::from_bits(v).is_finite())=>{},_=>return Err("E_INTEGRITY: original native expert arbitration parameters".into())}
 let row=experts.row(SourcePair{id:"original-runtime-input".into(),group:sha(premise.as_bytes()),premise:premise.into(),hypothesis:hypothesis.into(),label:"neutral".into()});
 let p=selected.prediction(&row);if p.iter().any(|v|!v.is_finite()){return Err("E_INTEGRITY: original arbitration score numeric extent".into());}
 Ok(json!({"schema":"asterion.control.native-expert-arbitration-ranking/1","originalPremiseSha256":sha(premise.as_bytes()),"originalHypothesisSha256":sha(hypothesis.as_bytes()),"frozenArbitrationSha256":sha(frozen),"expertModelFileSha256":experts.pins,"selectedCandidate":selected,"relationLabels":LABELS,"relationScores":p,"relationScoreBits":p.map(f32::to_bits),"individualScoreBits":row.predictions.map(|x|x.map(f32::to_bits)),"candidateActivated":false,"meaningEstablished":false,"worldFactsAsserted":false,"externalModel":false}))
}
