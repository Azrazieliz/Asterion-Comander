//! Original native photo-region representation and source-fitted metric
//! mixtures. Local gradients and spatial color preserve information absent
//! from global pooling. Class prototypes are learned from original crops,
//! never supplied by a domain generator or external model.
use super::{engineering::{digest,resident_bytes},vision_narrative};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
const SIDE:usize=96;const POOL:usize=288;const LOCAL:usize=452;
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native visual metric learning".into())}else{Ok(())}}
fn normalize(v:&mut [f32]){
 let norm=v.iter().map(|&x|(x as f64)*(x as f64)).sum::<f64>().sqrt();
 if norm>1e-12{for x in v{*x=(*x as f64/norm)as f32;}}
}
fn dot(a:&[f32],b:&[f32])->f64{a.iter().zip(b).map(|(&x,&y)|x as f64*y as f64).sum()}
fn local_features(rgb:&[u8],c:&AtomicBool)->Result<Vec<f32>,String>{
 if rgb.len()!=SIDE*SIDE*3{return Err("E_VISUAL_INPUT: original 96x96 crop".into());}
 let gray=rgb.chunks_exact(3).map(|p|(0.299*p[0]as f64+0.587*p[1]as f64+0.114*p[2]as f64)/255.).collect::<Vec<_>>();
 let mut hog=vec![0f32;6*6*9];let mut edge=vec![0f64;SIDE*SIDE];
 for y in 1..SIDE-1{check(c)?;for x in 1..SIDE-1{
  let i=y*SIDE+x;let dx=gray[i+1]-gray[i-1];let dy=gray[i+SIDE]-gray[i-SIDE];let strength=(dx*dx+dy*dy).sqrt();edge[i]=strength;
  let orientation=dy.atan2(dx).rem_euclid(std::f64::consts::PI)*9./std::f64::consts::PI;
  let bin=orientation.floor()as usize%9;let frac=orientation-orientation.floor();let at=((y/16)*6+x/16)*9;
  hog[at+bin]+=(strength*(1.-frac))as f32;hog[at+(bin+1)%9]+=(strength*frac)as f32;
 }}
 for cell in hog.chunks_exact_mut(9){normalize(cell);}normalize(&mut hog);
 let mut color=Vec::with_capacity(128);
 for y in 0..4{for x in 0..4{
  let mut sum=[0.;3];let mut squared=[0.;3];let mut saturation=0.;let mut texture=0.;
  for yy in y*24..(y+1)*24{for xx in x*24..(x+1)*24{
   let i=yy*SIDE+xx;let p=[rgb[i*3]as f64/255.,rgb[i*3+1]as f64/255.,rgb[i*3+2]as f64/255.];
   for k in 0..3{sum[k]+=p[k];squared[k]+=p[k]*p[k];}
   saturation+=p.iter().copied().fold(0.,f64::max)-p.iter().copied().fold(1.,f64::min);texture+=edge[i];
  }}
  let n=576.;for a in sum{color.push((a/n)as f32);}for k in 0..3{color.push((squared[k]/n-(sum[k]/n).powi(2)).max(0.).sqrt()as f32);}
  color.push((saturation/n)as f32);color.push((texture/n)as f32);
 }}
 normalize(&mut color);hog.extend(color);normalize(&mut hog);Ok(hog)
}
/// Reuse the exact original native crop descriptor for a newly learned
/// source-supervised discriminator without changing the prior validated ranker.
pub(crate) fn fresh_region_descriptor(rgb:&[u8],include_prior:bool,memory:u64,c:&AtomicBool)->Result<Vec<f32>,String>{let(mut pooled,baseline,ids,_)=vision_narrative::metric_region_source(rgb,memory,c)?;normalize(&mut pooled);let local=local_features(rgb,c)?;pooled.extend(local);if include_prior{let(prior,_)=super::vision::embedded_source_ranker()?;if ids!=prior.class_ids||baseline.len()!=40{return Err("E_INTEGRITY: exact inherited region prior vocabulary".into());}let all=pooled.iter().chain(&baseline).copied().collect::<Vec<_>>();pooled.extend(prior.score(&all)?);}Ok(pooled)}
pub fn descriptor(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let rgb:Vec<u8>=serde_json::from_value(q["rgb96"].clone()).map_err(|_|"E_VISUAL_INPUT: original RGB region")?;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let (mut pooled,baseline,ids,head)=vision_narrative::metric_region_source(&rgb,memory,c)?;
 if pooled.len()!=POOL{return Err("E_INTEGRITY: original region encoder extent".into());}
 normalize(&mut pooled);let local=local_features(&rgb,c)?;
 Ok(json!({"schema":"asterion.control.original-photo-metric-descriptor/1","rasterSha256":asterion_store::persistence::hash(&rgb),"pooled":pooled,"local":local,"baselineLogits":baseline,"baselineClassIds":ids,"baselineHeadSha256":head,"descriptorFamilies":["original-native-pooled-encoder","local-gradient-orientation-and-spatial-color"],"externalModel":false,"objectDetectionEstablished":false}))
}
#[derive(Clone,Deserialize)]#[serde(rename_all="camelCase")]
struct Row{row_id:String,source_group:String,class_id:String,raster_sha256:String,pooled:Vec<f32>,local:Vec<f32>,baseline_logits:Vec<f32>}
// Exact IEEE transport prevents JSON decimal reserialization from changing
// a fitted native bank identity between independent assessment processes.
mod exact_float_vec{
 use serde::{Deserialize,Serialize,Deserializer,Serializer};
 pub fn serialize<S:Serializer>(values:&[f32],s:S)->Result<S::Ok,S::Error>{values.iter().map(|v|v.to_bits()).collect::<Vec<_>>().serialize(s)}
 pub fn deserialize<'de,D:Deserializer<'de>>(d:D)->Result<Vec<f32>,D::Error>{Ok(Vec::<u32>::deserialize(d)?.into_iter().map(f32::from_bits).collect())}
}
#[derive(Clone,Serialize,Deserialize)]struct Center{#[serde(with="exact_float_vec")]pooled:Vec<f32>,#[serde(with="exact_float_vec")]local:Vec<f32>}
#[derive(Serialize,Deserialize)]#[serde(rename_all="camelCase")]
struct ClassBank{class_id:String,centers:BTreeMap<usize,Vec<Center>>}
#[derive(Serialize,Deserialize)]#[serde(rename_all="camelCase")]
struct Bank{schema:String,source_root:String,fit_digest:String,fit_groups:BTreeSet<String>,class_ids:Vec<String>,prototype_counts:Vec<usize>,classes:Vec<ClassBank>,fit_rows:usize}
fn memory(q:&Value)->Result<(),String>{
 let grant=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);let need=resident_bytes(q)?.saturating_mul(3).saturating_add(16<<20);
 if need>grant{return Err(format!("E_RESOURCE: native visual metric source requires {need} bytes"))}Ok(())
}
fn rows(raw:&Value,class_ids:&[String],c:&AtomicBool)->Result<Vec<Row>,String>{
 let mut data:Vec<Row>=serde_json::from_value(raw.clone()).map_err(|e|format!("E_INPUT: visual source metric rows: {e}"))?;let mut ids=BTreeSet::new();
 if data.is_empty(){return Err("E_INPUT: original crop metric rows required".into());}
 for row in &mut data{check(c)?;
  if row.row_id.is_empty()||row.source_group.is_empty()||row.raster_sha256.len()!=64||!row.raster_sha256.bytes().all(|b|b.is_ascii_hexdigit())||!ids.insert(row.row_id.clone())||!class_ids.contains(&row.class_id)||row.pooled.len()!=POOL||row.local.len()!=LOCAL||row.baseline_logits.len()!=class_ids.len()||row.pooled.iter().chain(&row.local).chain(&row.baseline_logits).any(|v|!v.is_finite()){return Err("E_INTEGRITY: original raster descriptor identity, class or extent".into());}
  normalize(&mut row.pooled);normalize(&mut row.local);
 }data.sort_by(|a,b|a.row_id.cmp(&b.row_id));Ok(data)
}
fn center(row:&Row)->Center{Center{pooled:row.pooled.clone(),local:row.local.clone()}}
fn similarity(row:&Row,c:&Center)->f64{0.5*(dot(&row.pooled,&c.pooled)+dot(&row.local,&c.local))}
fn cluster(points:&[&Row],count:usize,c:&AtomicBool)->Result<Vec<Center>,String>{
 let mut centers=vec![center(points.first().ok_or("E_SOURCE: class original crop examples absent")?)];
 while centers.len()<count.min(points.len()){
  check(c)?;let mut farthest=None::<(usize,f64)>;
  for(i,row)in points.iter().enumerate(){let near=centers.iter().map(|p|similarity(row,p)).fold(f64::NEG_INFINITY,f64::max);if farthest.is_none_or(|(_,score)|near<score){farthest=Some((i,near));}}
  let Some((i,nearest))=farthest else{break;};if nearest>=1.-1e-7{break;}centers.push(center(points[i]));
 }
 let mut previous=Vec::new();let mut best=centers.clone();let mut best_value=f64::NEG_INFINITY;
 loop{
  check(c)?;let mut assignment=vec![];let mut objective=0.;
  for row in points{check(c)?;let (i,value)=centers.iter().enumerate().map(|(i,p)|(i,similarity(row,p))).max_by(|a,b|a.1.total_cmp(&b.1).then_with(||b.0.cmp(&a.0))).unwrap();assignment.push(i);objective+=value;}
  if objective>best_value{let improvement=objective-best_value;best_value=objective;best=centers.clone();if improvement<=1e-9*(1.+objective.abs()){return Ok(best)}}else{return Ok(best)}
  if assignment==previous{return Ok(best);}
  previous=assignment.clone();
  let mut sums=centers.iter().map(|_|(vec![0f64;POOL],vec![0f64;LOCAL],0usize)).collect::<Vec<_>>();
  for(row,&i)in points.iter().zip(&assignment){let (pooled,local,n)=&mut sums[i];for (a,&b)in pooled.iter_mut().zip(&row.pooled){*a+=b as f64;}for(a,&b)in local.iter_mut().zip(&row.local){*a+=b as f64;}*n+=1;}
  for(i,(pooled,local,count))in sums.into_iter().enumerate(){if count==0{continue;}
   let mut new=Center{pooled:pooled.into_iter().map(|v|(v/count as f64)as f32).collect(),local:local.into_iter().map(|v|(v/count as f64)as f32).collect()};
   normalize(&mut new.pooled);normalize(&mut new.local);centers[i]=new;
  }
 }
}
pub fn fit(q:&Value,c:&AtomicBool)->Result<Value,String>{
 memory(q)?;let source=q["sourceRoot"].as_str().filter(|v|!v.is_empty()).ok_or("E_SOURCE: original crop feature source identity")?;
 let class_ids:Vec<String>=serde_json::from_value(q["classIds"].clone()).map_err(|_|"E_INPUT: source class identities")?;
 if class_ids.is_empty()||class_ids.iter().collect::<BTreeSet<_>>().len()!=class_ids.len(){return Err("E_INPUT: distinct original classes".into());}
 let data=rows(&q["rows"],&class_ids,c)?;
 let counts=q["prototypeCounts"].as_array().filter(|v|!v.is_empty()).ok_or("E_INPUT: candidate prototype counts")?.iter().map(|v|v.as_u64().filter(|n|*n>0).and_then(|n|usize::try_from(n).ok()).ok_or("E_INPUT: positive prototype count")).collect::<Result<BTreeSet<_>,_>>()?;
 let counts=counts.into_iter().collect::<Vec<_>>();
 let mut classes=vec![];
 for id in &class_ids{check(c)?;
  let points=data.iter().filter(|r|&r.class_id==id).collect::<Vec<_>>();if points.is_empty(){return Err("E_SOURCE: all enrolled classes require actual fit evidence".into());}
  let mut centers=BTreeMap::new();for &count in &counts{centers.insert(count,cluster(&points,count,c)?);}
  classes.push(ClassBank{class_id:id.clone(),centers});
 }
 let bank=Bank{schema:"asterion.control.original-photo-metric-bank/1".into(),source_root:source.into(),fit_digest:digest("control.visual.metric.fit", &q["rows"])?,fit_groups:data.iter().map(|r|r.source_group.clone()).collect(),class_ids,prototype_counts:counts,classes,fit_rows:data.len()};
 let value=serde_json::to_value(&bank).map_err(|e|e.to_string())?;let pin=digest("control.visual.metric.bank",&value)?;
 Ok(json!({"schema":"asterion.control.original-photo-metric-fit/1","state":"fit-complete","model":value,"modelDigest":pin,"fitRows":bank.fit_rows,"fitImageGroups":bank.fit_groups.len(),"classCount":bank.class_ids.len(),"candidatePrototypeCounts":bank.prototype_counts,"candidateActivated":false,"generalVisualQualified":false,"externalModel":false}))
}
#[derive(Clone,Copy)]struct Profile{count:usize,weight:f64}
#[derive(Default)]struct Metric{rows:usize,top1:usize,top3:usize,top5:usize,top10:usize,counts:BTreeMap<String,(usize,usize)>}
impl Metric{
 fn add(&mut self,label:&str,rank:usize){
  self.rows+=1;self.top1+=usize::from(rank==1);self.top3+=usize::from(rank<=3);self.top5+=usize::from(rank<=5);self.top10+=usize::from(rank<=10);
  let row=self.counts.entry(label.into()).or_default();row.0+=1;row.1+=usize::from(rank==1);
 }
 fn value(&self)->Value{
  let macro_top1=self.counts.values().map(|(n,k)|*k as f64/(*n).max(1)as f64).sum::<f64>()/self.counts.len().max(1)as f64;
  json!({"rows":self.rows,"top1":self.top1,"top3":self.top3,"top5":self.top5,"top10":self.top10,"macroTop1":macro_top1,"representedClasses":self.counts.len()})
 }
}
fn rank(scores:&[f64],classes:&[String],label:&str)->Result<usize,String>{
 let mut order=(0..scores.len()).collect::<Vec<_>>();order.sort_by(|&a,&b|scores[b].total_cmp(&scores[a]).then(classes[a].cmp(&classes[b])));
 order.iter().position(|&i|classes[i]==label).map(|i|i+1).ok_or("E_INTEGRITY: original metric class ranking target".into())
}
fn decode_bank(value:&Value,pin:&str)->Result<Bank,String>{
 let bank:Bank=serde_json::from_value(value.clone()).map_err(|e|format!("E_INPUT: original visual metric model: {e}"))?;
 if bank.schema!="asterion.control.original-photo-metric-bank/1"||pin!=digest("control.visual.metric.bank",value)?||bank.class_ids.len()!=bank.classes.len()||bank.fit_rows==0{return Err("E_REVISION: original visual metric bank identity".into());}
 for(id,class)in bank.class_ids.iter().zip(&bank.classes){if *id!=class.class_id||class.centers.values().flatten().any(|r|r.pooled.len()!=POOL||r.local.len()!=LOCAL||r.pooled.iter().chain(&r.local).any(|v|!v.is_finite())){return Err("E_INTEGRITY: original source class prototypes".into());}}
 Ok(bank)
}
pub fn assess(q:&Value,c:&AtomicBool)->Result<Value,String>{
 memory(q)?;let bank=decode_bank(&q["model"],q["modelDigest"].as_str().ok_or("E_INPUT: original visual metric bank digest")?)?;
 let data=rows(&q["rows"],&bank.class_ids,c)?;
 if data.iter().any(|r|bank.fit_groups.contains(&r.source_group)){return Err("E_SCOPE: original fit and assessment image groups overlap".into());}
 let profiles=q["profiles"].as_array().filter(|v|!v.is_empty()).ok_or("E_INPUT: original metric candidate profiles")?.iter().map(|p|{
  let count=p["prototypes"].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|bank.prototype_counts.contains(v)).ok_or("E_INPUT: original fitted prototype count")?;
  let weight=p["localWeight"].as_f64().filter(|v|v.is_finite()&&*v>=0.&&*v<=1.).ok_or("E_INPUT: local descriptor profile weight")?;
  Ok(Profile{count,weight})
 }).collect::<Result<Vec<_>,String>>()?;
 let counts=profiles.iter().map(|p|p.count).collect::<BTreeSet<_>>();let mut metrics=profiles.iter().map(|_|Metric::default()).collect::<Vec<_>>();let mut baseline=Metric::default();
 for row in &data{check(c)?;
  let old=row.baseline_logits.iter().map(|&v|v as f64).collect::<Vec<_>>();baseline.add(&row.class_id,rank(&old,&bank.class_ids,&row.class_id)?);
  let mut similarities=BTreeMap::<usize,Vec<Vec<(f64,f64)>>>::new();
  for &count in &counts{let all=bank.classes.iter().map(|class|class.centers.get(&count).ok_or("E_INTEGRITY: absent source prototype profile").map(|v|v.iter().map(|p|(dot(&row.pooled,&p.pooled),dot(&row.local,&p.local))).collect::<Vec<_>>())).collect::<Result<Vec<_>,_>>()?;
   if all.iter().any(Vec::is_empty){return Err("E_INTEGRITY: empty source prototype profile".into());}similarities.insert(count,all);
  }
  for(profile,metric)in profiles.iter().zip(metrics.iter_mut()){
   let scores=similarities[&profile.count].iter().map(|centers|centers.iter().map(|&(a,b)|(1.-profile.weight)*a+profile.weight*b).fold(f64::NEG_INFINITY,f64::max)).collect::<Vec<_>>();
   metric.add(&row.class_id,rank(&scores,&bank.class_ids,&row.class_id)?);
  }
 }
 let result=profiles.iter().zip(metrics).map(|(p,m)|{let mut v=m.value();v["prototypes"]=json!(p.count);v["localWeight"]=json!(p.weight);v}).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.original-photo-metric-assessment/1","state":"assessed","allEnrolledClassesScored":bank.class_ids.len(),"actualOriginalCropRows":data.len(),"actualImageGroups":data.iter().map(|r|&r.source_group).collect::<BTreeSet<_>>().len(),"baseline":baseline.value(),"profiles":result,"heldParametersUpdated":false,"candidateActivated":false,"objectDetectionEstablished":false,"generalVisualQualified":false,"externalModel":false}))
}
/// A reusable immutable candidate scorer. Loading once allows genuine
/// sequential or concurrent crop analysis without retransmitting an entire
/// fitted source bank for each region. It is not automatically activated.
pub trait RegionRanker {
 fn rank_rgb(&self,rgb:&[u8],memory:u64,c:&AtomicBool)->Result<Value,String>;
}
pub struct MetricRanker{bank:Bank,profile:Profile,pin:String}
impl MetricRanker{
 pub fn new(value:&Value,pin:&str,profile:&Value)->Result<Self,String>{
  let bank=decode_bank(value,pin)?;
  let count=profile["prototypes"].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|bank.prototype_counts.contains(v)).ok_or("E_INPUT: original fitted prototype count")?;
  let weight=profile["localWeight"].as_f64().filter(|v|v.is_finite()&&*v>=0.&&*v<=1.).ok_or("E_INPUT: local descriptor profile weight")?;
  Ok(Self{bank,profile:Profile{count,weight},pin:pin.into()})
 }
 fn score(&self,pool:&[f32],local:&[f32])->Result<Vec<f64>,String>{
  self.bank.classes.iter().map(|class|{
   let centers=class.centers.get(&self.profile.count).filter(|v|!v.is_empty()).ok_or("E_INTEGRITY: original source metric prototype profile")?;
   Ok(centers.iter().map(|p|(1.-self.profile.weight)*dot(pool,&p.pooled)+self.profile.weight*dot(local,&p.local)).fold(f64::NEG_INFINITY,f64::max))
  }).collect()
 }
 pub fn rank_rgb(&self,rgb:&[u8],memory:u64,c:&AtomicBool)->Result<Value,String>{
  check(c)?;let (mut pooled,baseline,ids,head)=vision_narrative::metric_region_source(rgb,memory,c)?;
  if ids!=self.bank.class_ids||pooled.len()!=POOL{return Err("E_REVISION: original visual descriptor class vocabulary changed".into());}
  // Same normalization as the exact independently assessed descriptor path:
  // native descriptor generation, then normalization on source-row import.
  normalize(&mut pooled);normalize(&mut pooled);let mut local=local_features(rgb,c)?;normalize(&mut local);
  let scores=self.score(&pooled,&local)?;let mut order=(0..scores.len()).collect::<Vec<_>>();
  order.sort_by(|&a,&b|scores[b].total_cmp(&scores[a]).then(ids[a].cmp(&ids[b])));
  let mut old=(0..baseline.len()).collect::<Vec<_>>();old.sort_by(|&a,&b|baseline[b].total_cmp(&baseline[a]).then(a.cmp(&b)));
  Ok(json!({"schema":"asterion.control.owned-original-photo-metric-ranking/1","state":"ranked","rasterSha256":asterion_store::persistence::hash(rgb),"modelDigest":self.pin,"prototypes":self.profile.count,"localWeight":self.profile.weight,"allEnrolledClassesScored":ids.len(),"rankedRegionHypotheses":order.iter().map(|&i|json!({"sourceClassId":ids[i],"relativeSimilarity":scores[i]})).collect::<Vec<_>>(),"baselineRankedSourceClasses":old.iter().map(|&i|ids[i].clone()).collect::<Vec<_>>(),"baselineHeadSha256":head,"candidateActivated":false,"objectDetectionEstablished":false,"verifiedSceneTruthEstablished":false,"generalVisualQualified":false,"externalModel":false}))
 }
}
impl RegionRanker for MetricRanker{fn rank_rgb(&self,rgb:&[u8],memory:u64,c:&AtomicBool)->Result<Value,String>{MetricRanker::rank_rgb(self,rgb,memory,c)}}
/// Exact runtime representation for the independently trained supervised
/// source candidate. No automatic activation or external model.
pub struct SupervisedRanker{class_ids:Vec<String>,width:usize,hidden:usize,means:Vec<f32>,inv:Vec<f32>,weights:Vec<f32>,pin:String}
impl SupervisedRanker{
 pub fn identity(model:&Value)->Result<String,String>{digest("control.visual.supervised.bank",model)}
 pub fn new(model:&Value,pin:&str)->Result<Self,String>{
  if model["schema"]!="asterion.control.native-supervised-visual-model/1"||Self::identity(model)?!=pin{return Err("E_REVISION: original supervised visual model identity".into());}
  let class_ids:Vec<String>=serde_json::from_value(model["classIds"].clone()).map_err(|_|"E_INPUT: original supervised classes")?;
  let width=model["width"].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|matches!(*v,740|780)).ok_or("E_INPUT: supervised descriptor extent")?;
  let hidden=model["hidden"].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v==64).ok_or("E_INPUT: source-trained projection extent")?;
  if class_ids.len()!=40||class_ids.iter().collect::<BTreeSet<_>>().len()!=40{return Err("E_INPUT: original distinct supervised classes".into());}
  let decode=|field:&str,len:usize|->Result<Vec<f32>,String>{let bits:Vec<u32>=serde_json::from_value(model[field].clone()).map_err(|_|"E_INPUT: original supervised parameter bits")?;if bits.len()!=len{return Err("E_INTEGRITY: original supervised shape".into());}let values=bits.into_iter().map(f32::from_bits).collect::<Vec<_>>();if values.iter().any(|v|!v.is_finite()){return Err("E_INTEGRITY: supervised numeric parameter".into());}Ok(values)};
  let means=decode("meanBits",width)?;let inv=decode("inverseStdBits",width)?;if inv.iter().any(|v|*v<=0.){return Err("E_INTEGRITY: supervised source normalization".into());}
  let weights=decode("weightBits",width*hidden+hidden+hidden*class_ids.len()+class_ids.len())?;
  Ok(Self{class_ids,width,hidden,means,inv,weights,pin:pin.into()})
 }
 fn score(&self,raw:&[f32])->Result<Vec<f32>,String>{
  if raw.len()!=POOL+LOCAL+40||raw.iter().any(|v|!v.is_finite()){return Err("E_INPUT: exact original supervised descriptor extent".into());}
  // Preserve the original native training arithmetic and operation order.
  let x=raw[..self.width].iter().enumerate().map(|(i,&v)|(v-self.means[i])*self.inv[i]).collect::<Vec<_>>();
  let mut h=vec![0.;self.hidden];let b1=self.width*self.hidden;let w2=b1+self.hidden;let b2=w2+self.hidden*40;
  for j in 0..self.hidden{let base=j*self.width;let mut s=self.weights[b1+j];s+=self.weights[base..base+self.width].iter().zip(&x).map(|(a,b)|a*b).sum::<f32>();h[j]=s.max(0.);}
  let mut p=vec![0.;40];for j in 0..40{let base=w2+j*self.hidden;let mut s=self.weights[b2+j];s+=self.weights[base..base+self.hidden].iter().zip(&h).map(|(a,b)|a*b).sum::<f32>();p[j]=s;}
  let max=p.iter().copied().fold(f32::NEG_INFINITY,f32::max);let z=p.iter().map(|v|(*v-max).exp()).sum::<f32>();for v in &mut p{*v=(*v-max).exp()/z;}
  if p.iter().any(|v|!v.is_finite()){return Err("E_INTEGRITY: supervised source score became nonfinite".into());}Ok(p)
 }
 pub fn rank_descriptor(&self,pooled:&[f32],local:&[f32],baseline:&[f32],ids:&[String],raster_sha:&str,head:&str)->Result<Value,String>{
  if ids!=self.class_ids||pooled.len()!=POOL||local.len()!=LOCAL||baseline.len()!=40{return Err("E_REVISION: exact original supervised visual vocabulary or descriptor shape changed".into());}
  let all=pooled.iter().chain(local).chain(baseline).copied().collect::<Vec<_>>();let scores=self.score(&all)?;
  let mut order=(0..scores.len()).collect::<Vec<_>>();order.sort_by(|&a,&b|scores[b].total_cmp(&scores[a]).then(a.cmp(&b)));
  let mut old=(0..baseline.len()).collect::<Vec<_>>();old.sort_by(|&a,&b|baseline[b].total_cmp(&baseline[a]).then(a.cmp(&b)));
  Ok(json!({"schema":"asterion.control.owned-supervised-photo-ranking/1","state":"ranked","rasterSha256":raster_sha,"modelDigest":self.pin,"allEnrolledClassesScored":ids.len(),"rankedRegionHypotheses":order.iter().map(|&i|json!({"sourceClassId":ids[i],"relativeSimilarity":scores[i]})).collect::<Vec<_>>(),"sourceOrderScoreBits":scores.iter().map(|v|v.to_bits()).collect::<Vec<_>>(),"baselineRankedSourceClasses":old.iter().map(|&i|ids[i].clone()).collect::<Vec<_>>(),"baselineHeadSha256":head,"candidateActivated":false,"objectDetectionEstablished":false,"generalVisualQualified":false,"externalModel":false}))
 }
}
impl RegionRanker for SupervisedRanker{
 fn rank_rgb(&self,rgb:&[u8],memory:u64,c:&AtomicBool)->Result<Value,String>{
  check(c)?;let (mut pooled,baseline,ids,head)=vision_narrative::metric_region_source(rgb,memory,c)?;normalize(&mut pooled);let local=local_features(rgb,c)?;
  self.rank_descriptor(&pooled,&local,&baseline,&ids,&asterion_store::persistence::hash(rgb),head.as_str().ok_or("E_INTEGRITY: original baseline head digest")?)
 }
}
pub fn supervised_rank_query(q:&Value,c:&AtomicBool)->Result<Value,String>{
 memory(q)?;let pin=SupervisedRanker::identity(&q["model"])?;if q.get("modelDigest").is_some_and(|v|v!=&json!(pin)){return Err("E_REVISION: supplied supervised model digest changed".into());}
 let ranker=SupervisedRanker::new(&q["model"],&pin)?;if q["rgb96"].is_array(){let rgb:Vec<u8>=serde_json::from_value(q["rgb96"].clone()).map_err(|_|"E_VISUAL_INPUT: original supplied region RGB")?;return ranker.rank_rgb(&rgb,q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20),c);}
 let pool:Vec<f32>=serde_json::from_value(q["pooled"].clone()).map_err(|_|"E_INPUT: original pooled descriptor")?;let local:Vec<f32>=serde_json::from_value(q["local"].clone()).map_err(|_|"E_INPUT: original local descriptor")?;let baseline:Vec<f32>=serde_json::from_value(q["baselineLogits"].clone()).map_err(|_|"E_INPUT: original source head logits")?;let ids:Vec<String>=serde_json::from_value(q["classIds"].clone()).map_err(|_|"E_INPUT: original class vocabulary")?;
 ranker.rank_descriptor(&pool,&local,&baseline,&ids,q["rasterSha256"].as_str().ok_or("E_SOURCE: original crop digest")?,q["baselineHeadSha256"].as_str().ok_or("E_SOURCE: original source head digest")?)
}
pub fn rank_query(q:&Value,c:&AtomicBool)->Result<Value,String>{
 memory(q)?;let ranker=MetricRanker::new(&q["model"],q["modelDigest"].as_str().ok_or("E_INPUT: original visual metric bank digest")?,&q["profile"])?;
 let rgb:Vec<u8>=serde_json::from_value(q["rgb96"].clone()).map_err(|_|"E_VISUAL_INPUT: original supplied region RGB")?;
 ranker.rank_rgb(&rgb,q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20),c)
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn native_local_gradient_and_color_representation_retains_spatial_structure(){
  let c=AtomicBool::new(false);let mut a=vec![128;SIDE*SIDE*3];let mut b=a.clone();
  for y in 12..36{for x in 8..28{a[(y*SIDE+x)*3]=240;b[(y*SIDE+(x+40))*3]=240;}}
  let m=local_features(&a,&c).unwrap();let n=local_features(&b,&c).unwrap();assert_eq!(m.len(),LOCAL);assert_eq!(n.len(),LOCAL);assert!(dot(&m,&n)<0.999);
 }
 #[test]fn native_source_prototypes_preserve_exact_bank_identity_and_reject_original_image_overlap(){
  let c=AtomicBool::new(false);
  let sample=|id:&str,group:&str,class:&str,k:usize|{
   let mut pooled=vec![0f32;POOL];let mut local=vec![0f32;LOCAL];pooled[k]=1.;local[k]=1.;
   json!({"rowId":id,"sourceGroup":group,"classId":class,"rasterSha256":"a".repeat(64),"pooled":pooled,"local":local,"baselineLogits":[0.,0.]})
  };
  let fitted=fit(&json!({"sourceRoot":"original","classIds":["a","b"],"rows":[sample("1","g1","a",0),sample("2","g2","a",0),sample("3","g3","b",1),sample("4","g4","b",1)],"prototypeCounts":[1,4],"grant":{"memoryBytes":64<<20}}),&c).unwrap();
  let q=json!({"model":fitted["model"],"modelDigest":fitted["modelDigest"],"rows":[sample("5","g5","b",1)],"profiles":[{"prototypes":1,"localWeight":0.5}],"grant":{"memoryBytes":64<<20}});
  let assessed=assess(&q,&c).unwrap();assert_eq!(assessed["profiles"][0]["top1"],1);assert_eq!(assessed["baseline"]["top1"],0);
  let mut leak=q.clone();leak["rows"][0]["sourceGroup"]=json!("g1");assert!(assess(&leak,&c).unwrap_err().starts_with("E_SCOPE"));
 }

}
