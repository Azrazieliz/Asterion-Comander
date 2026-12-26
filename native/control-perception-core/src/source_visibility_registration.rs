//! Robust original-source image-plane registration from independently
//! acquired reciprocal structure patch matches. Fit and reserved source patch
//! sets remain separate; 2D registration never establishes camera or world
//! motion, and local residuals retain competing visibility interpretations.
use super::*;

#[derive(Clone,Copy)]struct Model{family:&'static str,m:[f64;6]}
impl Model{fn point(self,p:Pt)->[f64;2]{let x=p[0]as f64;let y=p[1]as f64;[self.m[0]*x+self.m[1]*y+self.m[2],self.m[3]*x+self.m[4]*y+self.m[5]]}fn error(self,r:&Link)->f64{let p=self.point(r.old);((p[0]-r.new[0]as f64).powi(2)+(p[1]-r.new[1]as f64).powi(2)).sqrt()}}
fn median64(v:&mut[f64])->f64{v.sort_by(f64::total_cmp);v.get(v.len()/2).copied().unwrap_or(f64::INFINITY)}
fn grid(p:Pt,w:i32,h:i32)->(i32,i32){((p[0]*4./w as f32).floor()as i32,(p[1]*4./h as f32).floor()as i32)}
fn point_delta(a:Pt,b:Pt)->[f64;2]{[(b[0]-a[0])as f64,(b[1]-a[1])as f64]}
fn plausible(m:Model,w:i32,h:i32)->bool{
 if m.m.iter().any(|v|!v.is_finite()){return false;}let x=(m.m[0].powi(2)+m.m[3].powi(2)).sqrt();let y=(m.m[1].powi(2)+m.m[4].powi(2)).sqrt();let det=m.m[0]*m.m[4]-m.m[1]*m.m[3];
 if !(0.55..=1.8).contains(&x)||!(0.55..=1.8).contains(&y)||det<0.25||det>3.1{return false;}
 let center=m.point([w as f32/2.,h as f32/2.]);(center[0]-w as f64/2.).abs()<w as f64*0.40&&(center[1]-h as f64/2.).abs()<h as f64*0.40
}
fn translation(rows:&[Link],fit:&[usize])->Option<Model>{if fit.len()<3{return None;}let mut x=fit.iter().map(|&i|(rows[i].new[0]-rows[i].old[0])as f64).collect::<Vec<_>>();let mut y=fit.iter().map(|&i|(rows[i].new[1]-rows[i].old[1])as f64).collect::<Vec<_>>();Some(Model{family:"translation",m:[1.,0.,median64(&mut x),0.,1.,median64(&mut y)]})}
fn similarity(a:&Link,b:&Link,baseline:f64)->Option<Model>{let u=point_delta(a.old,b.old);let v=point_delta(a.new,b.new);let d=u[0]*u[0]+u[1]*u[1];if d<baseline*baseline{return None;}let scale=(u[0]*v[0]+u[1]*v[1])/d;let rot=(u[0]*v[1]-u[1]*v[0])/d;let x=a.old[0]as f64;let y=a.old[1]as f64;Some(Model{family:"similarity",m:[scale,-rot,a.new[0]as f64-scale*x+rot*y,rot,scale,a.new[1]as f64-rot*x-scale*y]})}
fn affine(a:&Link,b:&Link,c:&Link,baseline:f64)->Option<Model>{
 let u=point_delta(a.old,b.old);let v=point_delta(a.old,c.old);let p=point_delta(a.new,b.new);let q=point_delta(a.new,c.new);let det=u[0]*v[1]-u[1]*v[0];if det.abs()<baseline*baseline*0.6{return None;}
 let xx=(p[0]*v[1]-q[0]*u[1])/det;let xy=(q[0]*u[0]-p[0]*v[0])/det;let yx=(p[1]*v[1]-q[1]*u[1])/det;let yy=(q[1]*u[0]-p[1]*v[0])/det;let x=a.old[0]as f64;let y=a.old[1]as f64;
 Some(Model{family:"affine",m:[xx,xy,a.new[0]as f64-xx*x-xy*y,yx,yy,a.new[1]as f64-yx*x-yy*y]})
}
#[derive(Clone)]struct Score{model:Model,fit_count:usize,grid_count:usize,median:f64}
fn guard(row:&Link)->f64{(2.5+row.cycle as f64*0.9).clamp(2.5,6.0)}
fn measure(m:Model,rows:&[Link],indices:&[usize],w:i32,h:i32,work:&mut u64)->Option<(usize,usize,f64,Vec<(usize,f64,bool)>)>{
 if *work<indices.len()as u64{return None;}*work-=indices.len()as u64;let mut errors=Vec::new();let mut actual=Vec::new();let mut tiles=BTreeSet::new();let mut count=0;
 for &i in indices{let err=m.error(&rows[i]);let inlier=err<=guard(&rows[i]);if inlier{count+=1;tiles.insert(grid(rows[i].old,w,h));}errors.push(err);actual.push((i,err,inlier));}
 Some((count,tiles.len(),median64(&mut errors),actual))
}
fn compare_score(a:&Score,b:&Score)->std::cmp::Ordering{b.fit_count.cmp(&a.fit_count).then(b.grid_count.cmp(&a.grid_count)).then(a.median.total_cmp(&b.median))}
fn different(a:Model,b:Model,w:i32,h:i32)->bool{[[w as f32*0.25,h as f32*0.25],[w as f32*0.75,h as f32*0.25],[w as f32*0.25,h as f32*0.75],[w as f32*0.75,h as f32*0.75]].iter().map(|&p|{let a=a.point(p);let b=b.point(p);((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}).sum::<f64>()/4.>2.}
pub(super) fn analyze(rows:&[Link],w:i32,h:i32,work:&mut u64,c:&AtomicBool)->R<Value>{
 let mut fit=Vec::new();let mut held=Vec::new();for(i,row)in rows.iter().enumerate(){check(c)?;let (x,y)=grid(row.old,w,h);if (i*7+x.max(0)as usize*3+y.max(0)as usize)%5==0{held.push(i);}else{fit.push(i);}}
 let scope=|indices:&[usize]|indices.iter().map(|&i|grid(rows[i].old,w,h)).collect::<BTreeSet<_>>().len();
 if fit.len()<12||held.len()<6||scope(&fit)<4||scope(&held)<3{return Ok(json!({"schema":"asterion.control.original-source-independent-patch-image-plane-registration/1","state":"insufficient-spatially-distributed-original-source-fit-and-reserved-patch-evidence","actualFitSourcePatchWitnessIndices":fit,"actualReservedSourcePatchWitnessIndices":held,"actualFitSpatialTileCoverage":scope(&fit),"actualReservedSpatialTileCoverage":scope(&held),"actualConditionalImagePlaneRegistrationAlternatives":[],"actualNativeSourceRegistrationWorkConsumed":0,"physicalCameraMotionOrWorldStructureEstablished":false,"localUnexplainedResidualNotPhysicalObjectMotionProof":true}));}
 let baseline=w.min(h)as f64*0.20;let step=fit.len().div_ceil(28).max(1);let anchors=fit.iter().step_by(step).copied().collect::<Vec<_>>();let mut models=Vec::new();if let Some(m)=translation(rows,&fit){models.push(m);}
 for(i,&a)in anchors.iter().enumerate(){check(c)?;for &b in anchors.iter().skip(i+1){if let Some(m)=similarity(&rows[a],&rows[b],baseline){if plausible(m,w,h){models.push(m);}}}}
 let mut affine_count=0;for(i,&a)in anchors.iter().enumerate(){for(j,&b)in anchors.iter().enumerate().skip(i+1){for &d in anchors.iter().skip(j+1).step_by(2){if affine_count>=320{break;}if let Some(m)=affine(&rows[a],&rows[b],&rows[d],baseline){if plausible(m,w,h){models.push(m);affine_count+=1;}}}if affine_count>=320{break;}}if affine_count>=320{break;}}
 let initial=*work;let mut ranked=BTreeMap::<&'static str,Vec<Score>>::new();for model in models{check(c)?;if *work<fit.len()as u64+(held.len()as u64)*12{break;}let Some((count,grid,median,_))=measure(model,rows,&fit,w,h,work)else{break;};let candidates=ranked.entry(model.family).or_default();if let Some(existing)=candidates.iter_mut().find(|r|!different(r.model,model,w,h)){let value=Score{model,fit_count:count,grid_count:grid,median};if compare_score(&value,existing)==std::cmp::Ordering::Less{*existing=value;}}else{candidates.push(Score{model,fit_count:count,grid_count:grid,median});}candidates.sort_by(compare_score);candidates.truncate(3);}
 let mut evaluated=Vec::new();for (_,models)in ranked{for m in models{check(c)?;let Some((held_count,held_grid,held_median,actual_held))=measure(m.model,rows,&held,w,h,work)else{break;};let Some((_,_,_,actual_fit))=measure(m.model,rows,&fit,w,h,work)else{break;};let distributed=m.fit_count*100>=fit.len()*65&&held_count*100>=held.len()*60&&m.grid_count>=4&&held_grid>=3;
  let residual=actual_fit.iter().chain(actual_held.iter()).filter(|r|!r.2).take(16).map(|&(i,error,_)|json!({"actualReciprocalSourcePatchWitnessIndex":i,"actualEarlierSourcePixelCenter":rows[i].old,"actualLaterSourcePixelCenter":rows[i].new,"predictedSourcePixelCenterUnderConditionalRegistration":m.model.point(rows[i].old),"actualImagePlaneRegistrationResidualPixels":error,"localResidualNotConfirmedIndependentObjectMotion":true})).collect::<Vec<_>>();
  let held_witness=actual_held.iter().take(32).map(|&(i,error,inlier)|json!({"actualReciprocalSourcePatchWitnessIndex":i,"actualEarlierSourcePixelCenter":rows[i].old,"actualLaterSourcePixelCenter":rows[i].new,"predictedSourcePixelCenterUnderConditionalRegistration":m.model.point(rows[i].old),"actualReservedSourceRegistrationResidualPixels":error,"conditionalWithinReciprocalSourceResidualGuard":inlier})).collect::<Vec<_>>();
  evaluated.push(json!({"conditionalImagePlaneRegistrationModelFamily":m.model.family,"conditionalOriginalSourceAffinePixelMap":m.model.m,"actualFitPatchInlierCount":m.fit_count,"actualFitSpatialTileSupportCount":m.grid_count,"actualFitMedianResidualPixels":m.median,"actualReservedPatchInlierCount":held_count,"actualReservedSpatialTileSupportCount":held_grid,"actualReservedMedianResidualPixels":held_median,"actualReservedSourceRegistrationWitnesses":held_witness,"actualLocalizedResidualSourcePatchCandidates":residual,"conditionalDistributedImagePlaneRegistrationSupported":distributed,"reservedSourcePatchesNotUsedInModelFit":true,"physicalCameraMotionOrObjectMotionEstablished":false}));
 }}
 evaluated.sort_by(|a,b|b["conditionalDistributedImagePlaneRegistrationSupported"].as_bool().cmp(&a["conditionalDistributedImagePlaneRegistrationSupported"].as_bool()).then(b["actualReservedPatchInlierCount"].as_u64().cmp(&a["actualReservedPatchInlierCount"].as_u64())).then(a["actualReservedMedianResidualPixels"].as_f64().unwrap_or(f64::INFINITY).total_cmp(&b["actualReservedMedianResidualPixels"].as_f64().unwrap_or(f64::INFINITY))));
 let supported=evaluated.iter().any(|r|r["conditionalDistributedImagePlaneRegistrationSupported"]==true);
 Ok(json!({"schema":"asterion.control.original-source-independent-patch-image-plane-registration/1","state":if supported{"actual-distributed-original-source-image-plane-registration-supported"}else{"bounded-original-source-image-plane-registration-remains-unresolved"},"actualFitSourcePatchWitnessIndices":fit,"actualReservedSourcePatchWitnessIndices":held,"actualFitSpatialTileCoverage":scope(&fit),"actualReservedSpatialTileCoverage":scope(&held),"actualConditionalImagePlaneRegistrationAlternatives":evaluated,"actualNativeSourceRegistrationWorkConsumed":initial-*work,"physicalCameraMotionOrWorldStructureEstablished":false,"localUnexplainedResidualNotPhysicalObjectMotionProof":true}))
}
