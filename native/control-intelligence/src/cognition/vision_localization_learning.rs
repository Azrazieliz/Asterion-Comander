//! Learn category-independent, source-relative region ranking and geometry
//! correction from original annotated examples. Missing annotations are NOT
//! verified background negatives; rank supervision is target-relative IoU.
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool,Ordering};
type Box4=[f64;4];
const FEAT:usize=32;
const BINS:usize=16;
const VERSION:&str="asterion.control.native-source-localization-model/1";
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native source localization learning".into())}else{Ok(())}}
fn validated_box(v:&Value)->Result<Box4,String>{let b:Box4=serde_json::from_value(v.clone()).map_err(|_|"E_INPUT: extent")?;if b.iter().any(|x|!x.is_finite()||*x<0.||*x>1.)||b[0]>=b[2]||b[1]>=b[3]{return Err("E_INPUT: source-normalized box".into())}Ok(b)}
fn area(b:Box4)->f64{(b[2]-b[0])*(b[3]-b[1])}
fn iou(a:Box4,b:Box4)->f64{let x=(a[2].min(b[2])-a[0].max(b[0])).max(0.)*(a[3].min(b[3])-a[1].max(b[1])).max(0.);x/(area(a)+area(b)-x).max(f64::EPSILON)}
fn rgb(p:&[u8],w:usize,h:usize,x:f64,y:f64)->[f64;3]{let x=(x.clamp(0.,1.)*(w-1)as f64).round()as usize;let y=(y.clamp(0.,1.)*(h-1)as f64).round()as usize;let i=(y*w+x)*3;[p[i]as f64/255.,p[i+1]as f64/255.,p[i+2]as f64/255.]}
fn delta(a:[f64;3],b:[f64;3])->f64{(0..3).map(|i|(a[i]-b[i]).abs()).sum::<f64>()/3.}
fn feats(p:&[u8],w:usize,h:usize,row:&Value)->Result<[f64;FEAT],String>{
 let b=validated_box(&row["box"])?;let bw=b[2]-b[0];let bh=b[3]-b[1];let cx=(b[0]+b[2])*0.5;let cy=(b[1]+b[3])*0.5;
 let sx=(bw*0.06).max(1./w as f64);let sy=(bh*0.06).max(1./h as f64);
 let mut f=[0.;FEAT];f[..12].copy_from_slice(&[bw,bh,area(b).sqrt(),bw/(bw+bh),cx,cy,((cx-0.5).abs()+(cy-0.5).abs()),b[0].min(1.-b[2]),b[1].min(1.-b[3]),row["normalizedBoundary"].as_f64().unwrap_or(0.),if row["connected"]==true{1.}else{0.},1./(1.+row["ordinal"].as_u64().unwrap_or(0)as f64)]);
 let mut inner=[0.;3];let mut inner2=[0.;3];let mut outer=[0.;3];let mut edge=[0.;4];let mut internal_edge=[0.;4];let mut gradient=0.;let mut outcount=0.;
 for y in 0..8{for x in 0..8{let px=b[0]+bw*(x as f64+0.5)/8.;let py=b[1]+bh*(y as f64+0.5)/8.;let v=rgb(p,w,h,px,py);for j in 0..3{inner[j]+=v[j];inner2[j]+=v[j]*v[j];}gradient+=delta(rgb(p,w,h,px-sx,py),rgb(p,w,h,px+sx,py))+delta(rgb(p,w,h,px,py-sy),rgb(p,w,h,px,py+sy));}}
 for k in 0..12{let t=(k as f64+0.5)/12.;let x=b[0]+bw*t;let y=b[1]+bh*t;
  let points=[(b[0]+sx,y,b[0]-sx,y,b[0]+2.*sx,y),(b[2]-sx,y,b[2]+sx,y,b[2]-2.*sx,y),(x,b[1]+sy,x,b[1]-sy,x,b[1]+2.*sy),(x,b[3]-sy,x,b[3]+sy,x,b[3]-2.*sy)];
  for (j,(ix,iy,ox,oy,mx,my)) in points.into_iter().enumerate(){if !(0. ..=1.).contains(&ox)||!(0. ..=1.).contains(&oy){continue;}let vi=rgb(p,w,h,ix,iy);let vo=rgb(p,w,h,ox,oy);let vm=rgb(p,w,h,mx,my);edge[j]+=delta(vi,vo)/12.;internal_edge[j]+=delta(vi,vm)/12.;for a in 0..3{outer[a]+=vo[a];}outcount+=1.;}
 }
 for j in 0..3{inner[j]/=64.;inner2[j]=(inner2[j]/64.-inner[j]*inner[j]).max(0.).sqrt();outer[j]/=f64::max(outcount,1.);}
 f[12..15].copy_from_slice(&inner);f[15..18].copy_from_slice(&inner2);f[18]=delta(inner,outer);f[19]=gradient/128.;
 f[20..24].copy_from_slice(&edge);f[24..28].copy_from_slice(&internal_edge);
 f[28]=edge.iter().sum::<f64>()/4.;f[29]=edge.iter().copied().fold(1.,f64::min);f[30]=outcount/48.;f[31]=1./(1.+row["scale"].as_u64().unwrap_or(0)as f64);
 Ok(f.map(|x|x.clamp(0.,1.)))
}
#[derive(Clone,Deserialize,Serialize)]#[serde(rename_all="camelCase")]
struct FeatureRow{bbox:Box4,feature:[f64;FEAT]}
fn extract_core(q:&Value,c:&AtomicBool)->Result<(Vec<FeatureRow>,Vec<Value>,String,usize),String>{
 let p:Vec<u8>=serde_json::from_value(q["rgb"].clone()).map_err(|_|"E_INPUT: native source raster")?;
 let w=q["width"].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("E_INPUT: width")?;let h=q["height"].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("E_INPUT: height")?;
 if w<2||h<2||w.checked_mul(h).and_then(|n|n.checked_mul(3))!=Some(p.len()){return Err("E_INPUT: exact original raster extent".into())}
 let limit=q["regionLimit"].as_u64().filter(|n|(24..=128).contains(n)).ok_or("E_INPUT: source proposal budget")?as usize;
 let weight=q["proposalWeight"].as_f64().filter(|n|(0. ..=1.).contains(n)).ok_or("E_INPUT: proposal weight")?;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);let held=super::engineering::resident_bytes(q)?.saturating_mul(2);let memory=memory.checked_sub(held).filter(|n|*n>0).ok_or("E_RESOURCE: raster admission")?;
 let (pool,baseline,tiles)=super::vision_hierarchy::learning_pool(&p,w,h,limit,weight,memory,c)?;
 let mut rows=Vec::with_capacity(pool.len());for row in pool{stop(c)?;rows.push(FeatureRow{bbox:validated_box(&row["box"])?,feature:feats(&p,w,h,&row)?});}
 Ok((rows,baseline,asterion_store::persistence::hash(&p),tiles))
}
pub fn extract(q:&Value,c:&AtomicBool)->Result<Value,String>{let(rows,baseline,hash,tiles)=extract_core(q,c)?;Ok(json!({"schema":"asterion.control.native-localization-source-features/1","originalRasterSha256":hash,"sourceTiles":tiles,"featureRows":rows,"baseline":baseline,"targetAnnotationSupplied":false,"externalModel":false}))}
#[derive(Clone,Serialize,Deserialize)]struct Stump{feature:usize,threshold:usize,low:f64,high:f64}
#[derive(Clone,Serialize,Deserialize)]struct Regressor{base:f64,steps:Vec<Stump>}
fn bin(x:f64)->usize{((x*BINS as f64)as usize).min(BINS-1)}
impl Regressor{
 fn score(&self,x:&[f64;FEAT])->f64{self.base+self.steps.iter().map(|s|if bin(x[s.feature])<=s.threshold{s.low}else{s.high}).sum::<f64>()}
 fn valid(&self)->bool{self.base.is_finite()&&self.steps.len()<=128&&self.steps.iter().all(|s|s.feature<FEAT&&s.threshold<BINS-1&&s.low.is_finite()&&s.high.is_finite()&&s.low.abs()<=1.&&s.high.abs()<=1.)}
}
#[derive(Clone)]struct Training{feature:[f64;FEAT],target:f64,weight:f64}
fn train(rows:&[Training],steps:usize,c:&AtomicBool)->Result<Regressor,String>{
 if rows.is_empty(){return Err("E_EVIDENCE: no source learning rows".into())}
 let total=rows.iter().map(|r|r.weight).sum::<f64>();let base=rows.iter().map(|r|r.target*r.weight).sum::<f64>()/total;
 let mut residual=rows.iter().map(|r|r.target-base).collect::<Vec<_>>();let mut result=Regressor{base,steps:vec![]};
 let bins=rows.iter().map(|r|r.feature.map(bin)).collect::<Vec<_>>();
 for _ in 0..steps{
  stop(c)?;let mut best:Option<(f64,Stump)>=None;
  for j in 0..FEAT{let(mut s,mut w)=([0.;BINS],[0.;BINS]);for(i,r)in rows.iter().enumerate(){let k=bins[i][j];s[k]+=r.weight*residual[i];w[k]+=r.weight;}
   let st=s.iter().sum::<f64>();let wt=w.iter().sum::<f64>();let(mut sl,mut wl)=(0.,0.);
   for k in 0..BINS-1{sl+=s[k];wl+=w[k];let (sr,wr)=(st-sl,wt-wl);if wl<total*0.015||wr<total*0.015{continue;}let gain=sl*sl/(wl+0.02)+sr*sr/(wr+0.02);if best.as_ref().is_none_or(|(g,_)|gain>*g){best=Some((gain,Stump{feature:j,threshold:k,low:0.12*sl/(wl+0.02),high:0.12*sr/(wr+0.02)}));}}
  }
  let Some((gain,s))=best else{break;};if gain<1e-8{break;}for(i,r)in residual.iter_mut().enumerate(){*r-=if bins[i][s.feature]<=s.threshold{s.low}else{s.high};}result.steps.push(s);
 }Ok(result)
}
#[derive(Serialize,Deserialize)]struct Model{schema:String,source_groups:Vec<String>,rank:Regressor,offsets:[Regressor;4]}
fn model(v:&Value)->Result<Model,String>{let m:Model=serde_json::from_value(v.clone()).map_err(|_|"E_INPUT: source localization model")?;if m.schema!=VERSION||m.source_groups.is_empty()||!m.rank.valid()||m.offsets.iter().any(|r|!r.valid()){return Err("E_INPUT: bounded native localization model".into());}Ok(m)}
pub fn fit(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let groups=q["sourceGroups"].as_array().ok_or("E_INPUT: authorized annotation groups")?;
 if !(16..=2000).contains(&groups.len()){return Err("E_RESOURCE: bounded source group acquisition".into())}
 let estimated=super::engineering::resident_bytes(q)?.saturating_mul(3);if estimated>q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20){return Err("E_RESOURCE: source-localization fit admission".into())}
 let mut seen=BTreeSet::new();let mut rank=vec![];let mut geometry:[Vec<Training>;4]=std::array::from_fn(|_|vec![]);let mut original=0usize;
 for g in groups{
  stop(c)?;let hash=g["originalRasterSha256"].as_str().filter(|x|x.len()==64&&x.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("E_EVIDENCE: original raster identity")?;
  if !seen.insert(hash.to_owned()){return Err("E_EVIDENCE: repeated source raster fit group".into())}
  let target=validated_box(&g["annotatedTarget"])?;
  let candidates:Vec<FeatureRow>=serde_json::from_value(g["featureRows"].clone()).map_err(|_|"E_INPUT: native source features")?;
  if candidates.is_empty()||candidates.len()>4096{return Err("E_RESOURCE: source candidate count".into())}original+=candidates.len();
  let weight=1./candidates.len()as f64;
  let mut good=0usize;for r in &candidates{validated_box(&json!(r.bbox))?;if r.feature.iter().any(|v|!v.is_finite()||!(0. ..=1.).contains(v)){return Err("E_INPUT: native bounded features".into());}if iou(r.bbox,target)>=0.25{good+=1;}}
  for r in candidates{let overlap=iou(r.bbox,target);rank.push(Training{feature:r.feature,target:overlap.sqrt(),weight});
   if overlap>=0.25{let bw=r.bbox[2]-r.bbox[0];let bh=r.bbox[3]-r.bbox[1];for j in 0..4{let scale=if j%2==0{bw}else{bh};let shift=((target[j]-r.bbox[j])/scale).clamp(-0.75,0.75);geometry[j].push(Training{feature:r.feature,target:shift,weight:overlap/(good.max(1)as f64)});}}
  }
 }
 if geometry[0].len()<32{return Err("E_EVIDENCE: insufficient source-relative localization correction examples".into())}
 let rank=train(&rank,64,c)?;let mut offsets=vec![];for data in &geometry{offsets.push(train(data,48,c)?);}
 let m=Model{schema:VERSION.into(),source_groups:seen.into_iter().collect(),rank,offsets:offsets.try_into().map_err(|_|"E_INTEGRITY: geometry regressors")?};
 let m=serde_json::to_value(m).map_err(|e|e.to_string())?;
 Ok(json!({"model":m,"originalFitGroups":groups.len(),"actualCandidateExamples":original,"actualGeometryExamples":geometry[0].len(),"sourceTargetsAreOwnerSupplied":true,"verifiedNegativeBackgroundEstablished":false,"candidateActivated":false,"independentEvaluationEstablished":false}))
}
fn rank_rows(rows:&[FeatureRow],m:&Model,limit:usize,c:&AtomicBool)->Result<Vec<Value>,String>{
 let mut scored=vec![];for (i,r) in rows.iter().enumerate(){stop(c)?;let score=m.rank.score(&r.feature).clamp(0.,1.);let mut b=r.bbox;for j in 0..4{let scale=if j%2==0{r.bbox[2]-r.bbox[0]}else{r.bbox[3]-r.bbox[1]};b[j]=(b[j]+scale*m.offsets[j].score(&r.feature).clamp(-0.5,0.5)).clamp(0.,1.);}if b[2]-b[0]<0.003||b[3]-b[1]<0.003{b=r.bbox;}scored.push((i,score,b));}
 let mut picks=vec![];let mut used=vec![false;scored.len()];let mut novelty=vec![1.0f64;scored.len()];
 for _ in 0..limit.min(scored.len()){
  stop(c)?;let best=(0..scored.len()).filter(|i|!used[*i]).max_by(|a,b|((scored[*a].1+0.02)*novelty[*a]).total_cmp(&((scored[*b].1+0.02)*novelty[*b])).then_with(||b.cmp(a)));
  let Some(at)=best else{break;};used[at]=true;let (i,s,b)=scored[at];picks.push(json!({"originalBox":rows[i].bbox,"refinedBox":b,"sourceRelativeScore":s,"sourceCandidateOrdinal":i}));
  for(k,(_,_,v))in scored.iter().enumerate(){novelty[k]=novelty[k].min((1.-iou(b,*v)).max(0.05));}
 }Ok(picks)
}
const EMBEDDED_CANDIDATE:&str=include_str!("../../assets/visual/original-localization-learned-source-model.json");
const EMBEDDED_CANDIDATE_ASSESSMENT:&str=include_str!("../../assets/visual/original-localization-learned-source-assessment.json");
fn embedded_candidate()->Result<(Model,String),String>{
 let raw:Value=serde_json::from_str(EMBEDDED_CANDIDATE).map_err(|e|e.to_string())?;
 let assessment:Value=serde_json::from_str(EMBEDDED_CANDIDATE_ASSESSMENT).map_err(|e|e.to_string())?;
 let pin=asterion_store::persistence::hash(EMBEDDED_CANDIDATE.as_bytes());
 if assessment["sourceCandidateOriginalSha256"]!=pin||assessment["independentFreshHeld"]["fitChangedAfterSealing"]!=false||
    assessment["independentFreshHeld"]["targetAnnotationsNeverSentInference"]!=true||
    assessment["independentFreshHeld"]["actualFreshOriginalPhotos"].as_u64().unwrap_or(0)<100||
    assessment["independentFreshHeld"]["learnedRankingAndRefinement"]["recallAt24"].as_u64().unwrap_or(0)<=assessment["independentFreshHeld"]["baseline"]["recallAt24"].as_u64().unwrap_or(u64::MAX)||
    assessment["independentFreshHeld"]["learnedRankingAndRefinement"]["recallAt48"].as_u64().unwrap_or(0)<=assessment["independentFreshHeld"]["baseline"]["recallAt48"].as_u64().unwrap_or(u64::MAX)
 {return Err("E_EVIDENCE: owned source-relative localization candidate receipt".into())}
 Ok((model(&raw["model"])?,pin))
}
/// Source-qualified alternative to heuristic candidate ranking. The native
/// photographic proposal pool is fixed at the actual held-evaluation extent;
/// downstream object and scene hypotheses remain separate.
pub fn selected(rgb:&[u8],w:usize,h:usize,limit:usize,weight:f64,memory:u64,c:&AtomicBool)->Result<Vec<Value>,String>{
 let (m,pin)=embedded_candidate()?;
 let (pool,_,_)=super::vision_hierarchy::learning_pool(rgb,w,h,48,weight,memory,c)?;
 let mut rows=Vec::with_capacity(pool.len());for row in pool{stop(c)?;rows.push(FeatureRow{bbox:validated_box(&row["box"])?,feature:feats(rgb,w,h,&row)?});}
 let mut output=vec![json!({"box":[0.,0.,1.,1.],"source":"whole-raster-context","objectDetectionEstablished":false})];
 for mut ranked in rank_rows(&rows,&m,limit.saturating_sub(1),c)?{
  ranked["box"]=ranked["refinedBox"].clone();ranked["sourceRelativeProposalModelSha256"]=json!(pin);
  ranked["candidateOnly"]=json!(true);ranked["objectDetectionEstablished"]=json!(false);output.push(ranked);
 }Ok(output)
}
pub fn infer(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let (m,source_pin)=if q.get("model").is_none(){let(m,pin)=embedded_candidate()?;(m,Some(pin))}else{(model(&q["model"])?,None)};let (rows,baseline,hash,tiles)=extract_core(q,c)?;
 if m.source_groups.contains(&hash)&&q["allowFitReplay"]!=true{return Err("E_EVIDENCE: source raster belongs to acquisition fit, not independent evaluation".into())}
 let limit=q["regionLimit"].as_u64().unwrap_or(48)as usize;let proposed=rank_rows(&rows,&m,limit,c)?;
 Ok(json!({"schema":"asterion.control.native-source-relative-localization/1","originalRasterSha256":hash,"nativeSourceTiles":tiles,"actualProposalPool":rows.len(),"regions":proposed,"baseline":baseline,"modelFitSourceGroups":m.source_groups.len(),"embeddedSourceCandidateSha256":source_pin,"targetAnnotationSupplied":false,"verifiedNegativeBackgroundEstablished":false,"objectDetectionEstablished":false,"externalModel":false}))
}
