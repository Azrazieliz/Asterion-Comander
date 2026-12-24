//! Context-preserving regional representation. A crop-only encoder loses
//! the object in relation to its setting, repeatedly re-encodes overlapping
//! pixels, and cannot share contextual evidence between competing regions.
//! Retain one learned dense visual field over the full raster, then derive
//! area-weighted region descriptors plus surrounding contrast and geometry.
//! This is source representation, not a qualified object or meaning detector.
use super::{engineering::{digest,resident_bytes},vision_narrative};
use serde_json::{json,Value};
use std::sync::atomic::{AtomicBool,Ordering};
const CHANNELS:usize=48;
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native spatial visual context".into())}else{Ok(())}}
fn box_read(v:&Value)->Result<[f64;4],String>{let b:[f64;4]=serde_json::from_value(v.clone()).map_err(|_|"E_VISUAL_INPUT: normalized context region")?;
 if b.iter().any(|v|!v.is_finite()||*v<0.||*v>1.)||b[0]>=b[2]||b[1]>=b[3]{return Err("E_VISUAL_INPUT: nonempty exact normalized region".into());}Ok(b)}
fn overlap(a:[f64;4],b:[f64;4])->f64{(a[2].min(b[2])-a[0].max(b[0])).max(0.)*(a[3].min(b[3])-a[1].max(b[1])).max(0.)}
struct Field{values:Vec<f32>,width:usize,height:usize}
impl Field{
 fn cell(&self,x:usize,y:usize)->[f64;4]{[x as f64/self.width as f64,y as f64/self.height as f64,(x+1)as f64/self.width as f64,(y+1)as f64/self.height as f64]}
 fn pool(&self,region:[f64;4],exclude:Option<[f64;4]>,c:&AtomicBool)->Result<(Vec<f32>,Vec<f32>,f64),String>{
  let mut mean=vec![0.;CHANNELS];let mut max=vec![0f32;CHANNELS];let mut total=0.;
  for y in 0..self.height{check(c)?;for x in 0..self.width{let cell=self.cell(x,y);let share=overlap(cell,region)-exclude.map_or(0.,|b|overlap(cell,b));if share<=0.{continue;}total+=share;
   let at=(y*self.width+x)*CHANNELS;for channel in 0..CHANNELS{let v=self.values[at+channel];mean[channel]+=f64::from(v)*share;max[channel]=max[channel].max(v);}
  }}
  Ok((mean.into_iter().map(|v|if total>0.{(v/total)as f32}else{0.}).collect(),max,total))
 }
 fn descriptor(&self,region:[f64;4],c:&AtomicBool)->Result<Value,String>{
  let (inside,max,area)=self.pool(region,None,c)?;let mut spatial=inside.clone();let mx=(region[0]+region[2])/2.;let my=(region[1]+region[3])/2.;
  for b in [[region[0],region[1],mx,my],[mx,region[1],region[2],my],[region[0],my,mx,region[3]],[mx,my,region[2],region[3]]]{spatial.extend(self.pool(b,None,c)?.0);}
  spatial.extend(max);let dx=region[2]-region[0];let dy=region[3]-region[1];
  let surrounding=[(region[0]-dx/2.).max(0.),(region[1]-dy/2.).max(0.),(region[2]+dx/2.).min(1.),(region[3]+dy/2.).min(1.)];
  let (context,_,context_area)=self.pool(surrounding,Some(region),c)?;let contrast=inside.iter().zip(&context).map(|(&a,&b)|a-b).collect::<Vec<_>>();
  Ok(json!({"box":region,"interiorSpatialFeatures":spatial,"surroundingContextFeatures":context,"interiorContextContrast":contrast,"normalizedInteriorSupport":area,"normalizedContextSupport":context_area,
  "normalizedCenter":[mx,my],"normalizedExtent":[dx,dy],"regionFeatureCellsShared":true,"contextRegion":surrounding}))
 }
}
fn dimensions(q:&Value)->Result<(usize,usize,Vec<u8>),String>{
 let width=q["width"].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v>0).ok_or("E_VISUAL_INPUT: original raster width")?;
 let height=q["height"].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v>0).ok_or("E_VISUAL_INPUT: original raster height")?;
 let rgb:Vec<u8>=serde_json::from_value(q["rgb"].clone()).map_err(|_|"E_VISUAL_INPUT: actual RGB source")?;
 if width.checked_mul(height).and_then(|n|n.checked_mul(3))!=Some(rgb.len()){return Err("E_VISUAL_INPUT: exact original source extent".into());}Ok((width,height,rgb))
}
pub(super) fn query(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let (w,h,rgb)=dimensions(q)?;let regions=q["regions"].as_array().ok_or("E_VISUAL_INPUT: candidate geometry required")?;
 let held=resident_bytes(q)?.saturating_mul(2).saturating_add((regions.len()as u64).saturating_mul(48<<10));let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
 let available=memory.checked_sub(held).ok_or("E_RESOURCE: original contextual representation grant")?;
 let (values,width,height)=vision_narrative::dense_grid(&rgb,w,h,available,c)?;
 let field=Field{values,width,height};let mut rows=vec![];
 for v in regions{check(c)?;let region=box_read(v)?;rows.push(field.descriptor(region,c)?);}
 let full=field.descriptor([0.,0.,1.,1.],c)?;let raster=asterion_store::persistence::hash(&rgb);
 let identity=digest("control.vision.spatial-context-field",&json!({"inputRasterSha256":raster,"width":w,"height":h,"fieldWidth":width,"fieldHeight":height,"actualFieldBits":field.values.iter().map(|v|v.to_bits()).collect::<Vec<_>>() }))?;
 Ok(json!({"schema":"asterion.control.native-dense-spatial-context/1","originalRasterSha256":raster,"featureFieldDigest":identity,"inputExtent":[w,h],"learnedSpatialFieldExtent":[width,height,CHANNELS],
 "fullRasterFeatureEncodingCount":1,"contextualRegionDescriptors":rows,"fullSceneDescriptor":full,"regionalTargetLabelsSupplied":false,"candidateGeometrySupplied":true,"regionClassifierQualified":false,"sceneMeaningEstablished":false,"candidateActivated":false,"externalModel":false}))
}

// A source-fitted classifier over context-preserving region vectors. The
// source groups and labels are attached only after raster encoding. No
// externally trained weights, curated application domain, or fixed labels.
const FEATURES:usize=384;
fn descriptor_features(d:&Value)->Result<Vec<f64>,String>{
 let mut all=vec![];
 for (field,extent) in [("interiorSpatialFeatures",288),("surroundingContextFeatures",48),("interiorContextContrast",48)]{
  let raw=d[field].as_array().filter(|v|v.len()==extent).ok_or("E_VISUAL_INPUT: exact learned spatial descriptor extent")?;
  let mut v=raw.iter().map(|x|x.as_f64().filter(|v|v.is_finite()).ok_or("E_VISUAL_INPUT: finite spatial feature")).collect::<Result<Vec<_>,_>>()?;
  let scale=v.iter().map(|x|x*x).sum::<f64>().sqrt();if scale>1e-12{for x in &mut v{*x/=scale;}}all.extend(v);
 }
 Ok(all)
}
struct Example{group:String,label:String,features:Vec<f64>}
fn examples(rows:&Value,c:&AtomicBool)->Result<Vec<Example>,String>{
 let mut seen=std::collections::BTreeSet::new();let mut result=vec![];
 for row in rows.as_array().ok_or("E_VISUAL_INPUT: source-attributed picture regions")?{check(c)?;
  let group=row["sourceGroup"].as_str().filter(|s|!s.is_empty()).ok_or("E_VISUAL_INPUT: original picture source group")?;
  let label=row["classId"].as_str().filter(|s|!s.is_empty()).ok_or("E_VISUAL_INPUT: original source class")?;
  let sha=row["originalRasterSha256"].as_str().filter(|s|s.len()==64&&s.bytes().all(|v|v.is_ascii_hexdigit())).ok_or("E_VISUAL_INPUT: original raster digest")?;
  let row_pin=digest("control.vision.context-source-example",&json!({"group":group,"raster":sha,"box":row["descriptor"]["box"],"label":label}))?;
  if !seen.insert(row_pin){return Err("E_VISUAL_INPUT: duplicated original region row".into());}
  result.push(Example{group:group.into(),label:label.into(),features:descriptor_features(&row["descriptor"])?});
 }if result.is_empty(){return Err("E_VISUAL_INPUT: no original contextual examples".into());}Ok(result)
}
fn probabilities(weights:&[f64],bias:&[f64],features:&[f64])->Vec<f64>{
 let mut scores=weights.chunks_exact(FEATURES).zip(bias).map(|(w,b)|w.iter().zip(features).map(|(a,b)|a*b).sum::<f64>()+b).collect::<Vec<_>>();
 let top=scores.iter().copied().fold(f64::NEG_INFINITY,f64::max);let z=scores.iter().map(|v|(v-top).exp()).sum::<f64>();for v in &mut scores{*v=(*v-top).exp()/z;}scores
}
pub(super) fn fit(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let budget=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);let held=resident_bytes(q)?.saturating_mul(3);if held>budget{return Err("E_RESOURCE: native contextual model original fitting rows".into());}
 let rows=examples(&q["fit"],c)?;let classes=rows.iter().map(|r|r.label.clone()).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>();
 let groups=rows.iter().map(|r|r.group.clone()).collect::<std::collections::BTreeSet<_>>();if classes.len()<2||groups.len()<2{return Err("E_VISUAL_INPUT: independently sourced labels required".into());}
 let epochs=q["grant"]["epochs"].as_u64().filter(|v|*v>0).ok_or("E_VISUAL_INPUT: positive contextual fitting grant")?;
 let rate=q["rate"].as_f64().filter(|v|v.is_finite()&&*v>0.&&*v<=1.).ok_or("E_VISUAL_INPUT: original fitting rate")?;
 let extent=classes.len().saturating_mul(FEATURES);let need=held.saturating_add((extent as u64).saturating_mul(24));if need>budget{return Err(format!("E_RESOURCE: contextual classifier needs {need} bytes"));}
 let mut weights=vec![0.;extent];let mut bias=vec![0.;classes.len()];let mut losses=vec![];
 for epoch in 0..epochs{check(c)?;let mut loss=0.;let mut correct=0usize;
  // Deterministic cycling through original source groups, no held examples
  // or label-specific feature adapters. Gradients update the same native head.
  for i in 0..rows.len(){check(c)?;let row=&rows[(i+epoch as usize%rows.len())%rows.len()];let target=classes.binary_search(&row.label).unwrap();let pred=probabilities(&weights,&bias,&row.features);loss-=pred[target].max(1e-15).ln();
   if pred.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1)).is_some_and(|(j,_)|j==target){correct+=1;}
   for (j,&probability) in pred.iter().enumerate(){let error=probability-if j==target{1.}else{0.};bias[j]-=rate*error;
    for (w,&x) in weights[j*FEATURES..(j+1)*FEATURES].iter_mut().zip(&row.features){*w-=rate*(error*x+0.0001**w);}}
  }losses.push(json!({"epoch":epoch+1,"actualFitRows":rows.len(),"onlineFitCorrect":correct,"meanLoss":loss/rows.len()as f64}));
 }
 let model=json!({"schema":"asterion.control.native-spatial-context-classifier/1","featureWidth":FEATURES,"classes":classes,"fitGroups":groups,"fitRows":rows.len(),"fitDigest":digest("control.vision.spatial-context-fit",&q["fit"])?,"weightBits":weights.iter().map(|v|v.to_bits()).collect::<Vec<_>>(),"biasBits":bias.iter().map(|v|v.to_bits()).collect::<Vec<_>>(),"epochs":epochs,"trainingRate":rate,"externalModel":false});
 let model_digest=digest("control.vision.spatial-context-classifier",&model)?;
 Ok(json!({"state":"source-fitted-contextual-candidate","model":model,"modelDigest":model_digest,"actualFitProgress":losses,"heldOpened":false,"candidateActivated":false,"objectDetectionEstablished":false,"sceneMeaningEstablished":false}))
}
pub(super) fn assess(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);if resident_bytes(q)?.saturating_mul(3)>memory{return Err("E_RESOURCE: native contextual assessment workspace".into());}
 let m=&q["model"];if m["schema"]!="asterion.control.native-spatial-context-classifier/1"||m["featureWidth"]!=FEATURES||q["modelDigest"]!=digest("control.vision.spatial-context-classifier",m)?{return Err("E_INTEGRITY: original frozen contextual classifier".into());}
 let classes:Vec<String>=serde_json::from_value(m["classes"].clone()).map_err(|_|"E_INTEGRITY: contextual class order")?;
 let fit_groups:std::collections::BTreeSet<String>=serde_json::from_value(m["fitGroups"].clone()).map_err(|_|"E_INTEGRITY: original fitting groups")?;
 let bits=|v:&Value|->Result<Vec<f64>,String>{let b:Vec<u64>=serde_json::from_value(v.clone()).map_err(|_|"E_INTEGRITY: frozen context classifier bytes")?;b.into_iter().map(|v|{let v=f64::from_bits(v);if v.is_finite(){Ok(v)}else{Err("E_INTEGRITY: nonfinite context classifier weight".into())}}).collect()};
 let weights=bits(&m["weightBits"])?;let bias=bits(&m["biasBits"])?;if weights.len()!=classes.len()*FEATURES||bias.len()!=classes.len()||classes.is_empty(){return Err("E_INTEGRITY: native context classifier extent".into());}
 let rows=examples(&q["evaluation"],c)?;let mut actual=vec![];let mut top1=0usize;let mut top5=0usize;
 for row in &rows{check(c)?;if fit_groups.contains(&row.group){return Err("E_EVIDENCE: original image group reused in assessment".into());}let mut scores=probabilities(&weights,&bias,&row.features).into_iter().enumerate().collect::<Vec<_>>();scores.sort_by(|a,b|b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
  let rank=scores.iter().position(|(i,_)|classes[*i]==row.label).map(|v|v+1);if rank==Some(1){top1+=1;}if rank.is_some_and(|v|v<=5){top5+=1;}
  actual.push(json!({"sourceGroup":row.group,"sourceLabel":row.label,"actualRank":rank,"topCandidates":scores.iter().take(5).map(|(i,s)|json!({"classId":classes[*i],"relativeProbability":s})).collect::<Vec<_>>() }));
 }
 Ok(json!({"state":"original-contextual-classifier-assessed","modelDigest":q["modelDigest"],"actualOriginalRegions":rows.len(),"top1":top1,"top5":top5,"rows":actual,"sourceGroupsDisjoint":true,"heldParametersUpdated":false,"candidateActivated":false,"objectDetectionEstablished":false,"sceneMeaningEstablished":false}))
}
