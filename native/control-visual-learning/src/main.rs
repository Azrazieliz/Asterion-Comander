//! Native supervised visual representation learned from original raw-photo
//! descriptors and source class annotations. No external model or teacher.
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},fs};
const POOL:usize=288;const LOCAL:usize=452;const CLASSES:usize=40;const WIDTH:usize=POOL+LOCAL+CLASSES;const H:usize=64;
fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
#[derive(Deserialize)]#[serde(rename_all="camelCase")]
struct Metadata{class_ids:Vec<String>,rows:Vec<String>,groups:Vec<String>,class_indices:Vec<usize>,packed_sha256:String,descriptor_source_sha256:String}
struct Data{meta:Metadata,features:Vec<f32>}
impl Data{
 fn read(prefix:&str)->Self{let meta:Metadata=serde_json::from_slice(&fs::read(format!("{prefix}.json")).unwrap()).unwrap();let raw=fs::read(format!("{prefix}.bin")).unwrap();
  assert_eq!(sha(&raw),meta.packed_sha256);assert_eq!(meta.class_ids.len(),CLASSES);assert_eq!(meta.rows.len(),meta.groups.len());assert_eq!(meta.rows.len(),meta.class_indices.len());assert_eq!(raw.len(),meta.rows.len()*WIDTH*4);assert_eq!(meta.rows.iter().collect::<BTreeSet<_>>().len(),meta.rows.len());
  assert!(meta.class_indices.iter().all(|&x|x<CLASSES));let features=raw.chunks_exact(4).map(|v|f32::from_le_bytes(v.try_into().unwrap())).collect::<Vec<_>>();assert!(features.iter().all(|v|v.is_finite()));Self{meta,features}}
 fn rows(&self)->usize{self.meta.rows.len()}fn row(&self,i:usize)->&[f32]{&self.features[i*WIDTH..(i+1)*WIDTH]}
}
struct Rng(u64);impl Rng{fn next(&mut self)->u64{self.0=self.0.wrapping_add(0x9e3779b97f4a7c15);let mut z=self.0;z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);z^(z>>31)}fn uniform(&mut self)->f32{((self.next()>>40)as f32/(1u32<<24)as f32)*2.-1.}}
#[derive(Clone,Serialize,Deserialize)]#[serde(rename_all="camelCase")]
struct Model{schema:String,profile:String,class_ids:Vec<String>,fit_groups:Vec<String>,fit_source_digest:String,selection_source_digest:String,width:usize,hidden:usize,selected_epoch:usize,mean_bits:Vec<u32>,inverse_std_bits:Vec<u32>,weight_bits:Vec<u32>}
#[derive(Clone)]struct Net{width:usize,means:Vec<f32>,inv:Vec<f32>,w:Vec<f32>}
impl Net{
 fn initialized(data:&Data,width:usize,seed:u64)->Self{
  let mut means=vec![0f64;width];let mut sum2=vec![0f64;width];for i in 0..data.rows(){for (k,&v)in data.row(i)[..width].iter().enumerate(){means[k]+=v as f64;sum2[k]+=(v as f64).powi(2);}}
  let n=data.rows()as f64;let inv=means.iter().zip(&sum2).map(|(sum,sq)|1./(sq/n-(sum/n).powi(2)).max(1e-6).sqrt()as f32).collect::<Vec<_>>();let means=means.into_iter().map(|v|(v/n)as f32).collect::<Vec<_>>();let mut rng=Rng(seed);
  let mut w=vec![0.;width*H+H+H*CLASSES+CLASSES];let s=(6./(width+H)as f32).sqrt();for v in &mut w[..width*H]{*v=rng.uniform()*s;}let s=(6./(H+CLASSES)as f32).sqrt();for v in &mut w[width*H+H..width*H+H+H*CLASSES]{*v=rng.uniform()*s;}Self{width,means,inv,w}
 }
 fn forward(&self,raw:&[f32])->(Vec<f32>,[f32;H],[f32;CLASSES]){
  let x=raw[..self.width].iter().enumerate().map(|(i,&v)|(v-self.means[i])*self.inv[i]).collect::<Vec<_>>();let mut hidden=[0.;H];let b1=self.width*H;let w2=b1+H;let b2=w2+H*CLASSES;
  for j in 0..H{let base=j*self.width;let mut s=self.w[b1+j];s+=self.w[base..base+self.width].iter().zip(&x).map(|(a,b)|a*b).sum::<f32>();hidden[j]=s.max(0.);}
  let mut p=[0.;CLASSES];for j in 0..CLASSES{let base=w2+j*H;let mut s=self.w[b2+j];s+=self.w[base..base+H].iter().zip(&hidden).map(|(a,b)|a*b).sum::<f32>();p[j]=s;}let max=p.iter().copied().fold(f32::NEG_INFINITY,f32::max);let z=p.iter().map(|v|(*v-max).exp()).sum::<f32>();for v in &mut p{*v=(*v-max).exp()/z;}(x,hidden,p)
 }
 fn train(&mut self,raw:&[f32],label:usize,rate:f32)->f32{
  let(x,h,p)=self.forward(raw);assert!(p.iter().all(|x|x.is_finite()));let mut d=p;d[label]-=1.;let mut dh=[0.;H];let b1=self.width*H;let w2=b1+H;let b2=w2+H*CLASSES;
  for j in 0..CLASSES{self.w[b2+j]-=rate*d[j];for k in 0..H{let i=w2+j*H+k;dh[k]+=self.w[i]*d[j];self.w[i]-=rate*d[j]*h[k];}}
  for j in 0..H{let t=if h[j]>0.{dh[j]}else{0.};self.w[b1+j]-=rate*t;for k in 0..self.width{let i=j*self.width+k;self.w[i]-=rate*t*x[k];}}-p[label].max(1e-20).ln()
 }
 fn model(&self,profile:&str,fit:&Data,selection:&Data,epoch:usize)->Model{Model{schema:"asterion.control.native-supervised-visual-model/1".into(),profile:profile.into(),class_ids:fit.meta.class_ids.clone(),fit_groups:fit.meta.groups.iter().cloned().collect::<BTreeSet<_>>().into_iter().collect(),fit_source_digest:fit.meta.packed_sha256.clone(),selection_source_digest:selection.meta.packed_sha256.clone(),width:self.width,hidden:H,selected_epoch:epoch,mean_bits:self.means.iter().map(|v|v.to_bits()).collect(),inverse_std_bits:self.inv.iter().map(|v|v.to_bits()).collect(),weight_bits:self.w.iter().map(|v|v.to_bits()).collect()}}
 fn load(m:&Model)->Self{assert_eq!(m.schema,"asterion.control.native-supervised-visual-model/1");assert_eq!(m.hidden,H);assert!(matches!(m.width,740|780));assert_eq!(m.mean_bits.len(),m.width);assert_eq!(m.inverse_std_bits.len(),m.width);assert_eq!(m.weight_bits.len(),m.width*H+H+H*CLASSES+CLASSES);Self{width:m.width,means:m.mean_bits.iter().map(|&v|f32::from_bits(v)).collect(),inv:m.inverse_std_bits.iter().map(|&v|f32::from_bits(v)).collect(),w:m.weight_bits.iter().map(|&v|f32::from_bits(v)).collect()}}
}
#[derive(Default)]struct Metric{rows:usize,top1:usize,top5:usize,classes:BTreeMap<usize,(usize,usize)>}
impl Metric{fn add(&mut self,p:&[f32],label:usize){let mut order=(0..CLASSES).collect::<Vec<_>>();order.sort_by(|&a,&b|p[b].total_cmp(&p[a]).then(a.cmp(&b)));self.rows+=1;let hit=order[0]==label;self.top1+=usize::from(hit);self.top5+=usize::from(order[..5].contains(&label));let x=self.classes.entry(label).or_default();x.0+=1;x.1+=usize::from(hit);}
fn report(&self)->Value{json!({"rows":self.rows,"top1":self.top1,"top5":self.top5,"macroTop1":self.classes.values().map(|(n,k)|*k as f64/(*n).max(1)as f64).sum::<f64>()/self.classes.len().max(1)as f64,"representedClasses":self.classes.len()})}}
fn assess(net:&Net,data:&Data)->Value{let mut native=Metric::default();let mut baseline=Metric::default();let mut loss=0.;for i in 0..data.rows(){let r=data.row(i);let p=net.forward(r).2;let label=data.meta.class_indices[i];native.add(&p,label);baseline.add(&r[POOL+LOCAL..],label);loss-=p[label].max(1e-20).ln()as f64;}json!({"native":native.report(),"originalBaseline":baseline.report(),"meanCrossEntropy":loss/data.rows()as f64})}
fn disjoint(a:&Data,b:&Data){let groups=a.meta.groups.iter().collect::<BTreeSet<_>>();assert!(b.meta.groups.iter().all(|x|!groups.contains(x)));assert_eq!(a.meta.class_ids,b.meta.class_ids);}
fn main(){
 let args=std::env::args().collect::<Vec<_>>();
 match args[1].as_str(){
 "fit"=>{
  let fit=Data::read(&args[2]);let selection=Data::read(&args[3]);disjoint(&fit,&selection);let epochs=args[5].parse::<usize>().unwrap();assert!(epochs>0);
  let mut counts=[0usize;CLASSES];for &label in &fit.meta.class_indices{counts[label]+=1;}assert!(counts.iter().all(|&n|n>0));let mut order=(0..fit.rows()).collect::<Vec<_>>();
  let mut trials=vec![];let mut best=None::<(f64,usize,Model)>;
  for(profile,width)in [("pooled-local",POOL+LOCAL),("pooled-local-original-head",WIDTH)]{
   let mut net=Net::initialized(&fit,width,0x6173746572696f6e);let mut rng=Rng(0x70686f746f6c6561);
   for epoch in 1..=epochs{for i in (1..order.len()).rev(){order.swap(i,(rng.next()%(i as u64+1))as usize);}let rate=0.004/(1.+0.25*(epoch-1)as f32);let mut loss=0.;
    for &i in &order{let label=fit.meta.class_indices[i];let balance=fit.rows()as f32/(CLASSES*counts[label])as f32;loss+=net.train(fit.row(i),label,rate*balance)as f64;}
    let observed=assess(&net,&selection);let macro_score=observed["native"]["macroTop1"].as_f64().unwrap();let total=observed["native"]["top1"].as_u64().unwrap()as usize;let row=json!({"profile":profile,"epoch":epoch,"actualTrainingRows":fit.rows(),"onlineMeanCrossEntropy":loss/fit.rows()as f64,"selection":observed});eprintln!("{row}");trials.push(row);
    if best.as_ref().is_none_or(|(m,t,_)|macro_score>*m||macro_score==*m&&total>*t){best=Some((macro_score,total,net.model(profile,&fit,&selection,epoch)));}
   }
  }
  let(_,_,model)=best.unwrap();let result=json!({"schema":"asterion.control.native-supervised-visual-fit/1","actualNativeFit":true,"fitRows":fit.rows(),"selectionRows":selection.rows(),"classCount":CLASSES,"originalFitDescriptorSourceSha256":fit.meta.descriptor_source_sha256,"originalSelectionDescriptorSourceSha256":selection.meta.descriptor_source_sha256,"nativeTrials":trials,"model":model,"fitSelectionGroupsDisjoint":true,"heldOpened":false,"heldParametersUpdated":false,"externalModel":false,"candidateActivated":false});fs::write(&args[4],serde_json::to_vec(&result).unwrap()).unwrap();println!("{}",json!({"selectedProfile":result["model"]["profile"],"selectedEpoch":result["model"]["selectedEpoch"],"fitRows":fit.rows(),"selectionRows":selection.rows()}));
 },
 "assess"=>{let raw=fs::read(&args[2]).unwrap();let f:Value=serde_json::from_slice(&raw).unwrap();let model:Model=serde_json::from_value(f["model"].clone()).unwrap();let net=Net::load(&model);let data=Data::read(&args[3]);let fit_groups=model.fit_groups.iter().collect::<BTreeSet<_>>();assert!(data.meta.groups.iter().all(|g|!fit_groups.contains(g)));assert_eq!(model.class_ids,data.meta.class_ids);let result=json!({"schema":"asterion.control.native-supervised-visual-assessment/1","actualNativeAssessment":true,"modelSha256":sha(&raw),"originalHeldPackedSha256":data.meta.packed_sha256,"actualHeldRows":data.rows(),"metrics":assess(&net,&data),"fitHeldGroupsDisjoint":true,"heldParametersUpdated":false,"generalVisualQualified":false,"objectDetectionEstablished":false,"candidateActivated":false,"externalModel":false});fs::write(&args[4],serde_json::to_vec_pretty(&result).unwrap()).unwrap();println!("{result}");},
 "predict"=>{let raw=fs::read(&args[2]).unwrap();let f:Value=serde_json::from_slice(&raw).unwrap();let model:Model=serde_json::from_value(f["model"].clone()).unwrap();let net=Net::load(&model);let data=Data::read(&args[3]);assert_eq!(model.class_ids,data.meta.class_ids);let rows=(0..data.rows()).map(|i|json!({"rowId":data.meta.rows[i],"sourceOrderScoreBits":net.forward(data.row(i)).2.iter().map(|v|v.to_bits()).collect::<Vec<_>>()})).collect::<Vec<_>>();fs::write(&args[4],serde_json::to_vec(&json!({"modelSha256":sha(&raw),"originalPackedSha256":data.meta.packed_sha256,"rows":rows})).unwrap()).unwrap();println!("actual native source descriptor score rows {}",rows.len());},
 _=>panic!("expected fit or assess"),
 }
}
