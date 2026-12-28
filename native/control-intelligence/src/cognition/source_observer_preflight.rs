//! Fast measured original-raster evidence for choosing expensive native
//! observers. These statistics describe contrast organization only; they
//! do not establish table, diagram, application, or physical class identity.
use super::{check,R};
#[path="source_sparse_structure_geometry.rs"]mod source_sparse_structure_geometry;
use serde_json::{json,Value};
use std::sync::atomic::AtomicBool;

fn luma(p:&[u8],w:usize,x:usize,y:usize)->f32{let i=(y*w+x)*3;(p[i]as f32*0.299+p[i+1]as f32*0.587+p[i+2]as f32*0.114)/255.}
fn top_lines(rows:&[f32],step:usize)->(Vec<(usize,f32)>,f32,f32){
 if rows.is_empty(){return(vec![],0.,0.);}
 let mean=rows.iter().sum::<f32>()/rows.len()as f32;
 let deviation=(rows.iter().map(|r|(r-mean).powi(2)).sum::<f32>()/rows.len()as f32).sqrt();
 // Relative peak evidence with a physical contrast floor; not a fixed
 // classification confidence or a declared source object count.
 let threshold=(mean+1.5*deviation).max(0.10);
 let mut peaks=Vec::<(usize,f32)>::new();let mut active:Option<(usize,f32)>=None;
 for(i,&v)in rows.iter().enumerate(){if v>=threshold{if active.is_none_or(|(_,old)|v>old){active=Some((i*step,v));}}else if let Some(p)=active.take(){peaks.push(p);}}
 if let Some(p)=active{peaks.push(p);}
 let intense=peaks.iter().map(|(_,v)|*v).fold(0.,f32::max);
 (peaks,mean,intense)
}
fn cadence(lines:&[(usize,f32)],step:usize)->Option<f32>{
 if lines.len()<3{return None;}
 let gaps=lines.windows(2).map(|p|p[1].0.saturating_sub(p[0].0)as f32).filter(|v|*v>step as f32).collect::<Vec<_>>();
 if gaps.len()<2{return None;}let mean=gaps.iter().sum::<f32>()/gaps.len()as f32;
 Some((1.-((gaps.iter().map(|g|(g-mean).powi(2)).sum::<f32>()/gaps.len()as f32).sqrt()/mean.max(1.))).clamp(0.,1.))
}
pub(super) fn analyze(rgb:&[u8],w:usize,h:usize,pin:&str,work:u64,memory:u64,c:&AtomicBool)->R<Value>{
 check(c)?;let pixels=w.checked_mul(h).ok_or("E_RESOURCE: native observer raster extent")?;
 if w<2||h<2||rgb.len()!=pixels.checked_mul(3).ok_or("E_RESOURCE: native observer raster bytes")?{return Err("E_INPUT: native observer preflight raster mismatch".into());}
 let sample_budget=work.saturating_mul(8).max(1).min(pixels as u64)as usize;
 let step=((pixels as f64/sample_budget as f64).sqrt().ceil()as usize).max(1);
 let cols=(w-1)/step+1;let rows=(h-1)/step+1;
 let mut h_score=vec![0f32;rows];let mut v_score=vec![0f32;cols];
 let mut total=0usize;let mut directions=[0f64;3];let mut edge_samples=0usize;let mut palette=source_sparse_structure_geometry::Palette::default();
 for(yi,y)in (0..h).step_by(step).enumerate(){check(c)?;
  for(xi,x)in (0..w).step_by(step).enumerate(){let i=(y*w+x)*3;palette.observe([rgb[i],rgb[i+1],rgb[i+2]],x<=step||y<=step||x.saturating_add(step)>=w-1||y.saturating_add(step)>=h-1);let l=luma(rgb,w,x,y);
   let a=(luma(rgb,w,(x+1).min(w-1),y)-l).abs();let b=(luma(rgb,w,x,(y+1).min(h-1))-l).abs();
   if a>0.08{v_score[xi]+=a;}if b>0.08{h_score[yi]+=b;}
   directions[0]+=a as f64;directions[1]+=b as f64;directions[2]+=a.min(b)as f64;edge_samples+=usize::from(a.max(b)>0.08);total+=1;
  }
 }
 for v in &mut h_score{*v/=cols.max(1)as f32;}for v in &mut v_score{*v/=rows.max(1)as f32;}
 let(horizontal,mean_h,max_h)=top_lines(&h_score,step);let(vertical,mean_v,max_v)=top_lines(&v_score,step);
 let h_cadence=cadence(&horizontal,step);let v_cadence=cadence(&vertical,step);
 let repeated_axes=h_cadence.zip(v_cadence).is_some_and(|(a,b)|a>0.64&&b>0.64)&&max_h>mean_h*1.6&&max_v>mean_v*1.6;
 let axis_organization=(max_h>mean_h*2.&&max_h>0.12&&max_v>mean_v*1.5&&max_v>0.08)||(max_v>mean_v*2.&&max_v>0.12&&max_h>mean_h*1.5&&max_h>0.08);
 let sparse=source_sparse_structure_geometry::analyze(rgb,w,h,pin,&palette,work,memory/3,c)?;let local_structure=control_perception_core::source_glyph_regions::routing_geometry_borrowed(rgb,w,h,memory/4,work/3,c)?;
 Ok(json!({"schema":"asterion.control.native-original-raster-observer-preflight/1","actualOriginalLocalSourceStructureRoutingGeometry":local_structure,"actualOriginalRasterSha256":pin,"actualOriginalRasterExtent":[w,h],"actualNativeSourceSampleStride":step,"actualOriginalSourcePixelSamples":total,"actualHorizontalContrastLinePeaks":horizontal,"actualVerticalContrastLinePeaks":vertical,"actualRelativeHorizontalLineCadence":h_cadence,"actualRelativeVerticalLineCadence":v_cadence,"actualDirectionalContrastSums":directions,"actualContrastSampleFraction":edge_samples as f64/total.max(1)as f64,"conditionalRepeatedTwoAxisOrganization":repeated_axes,"conditionalAxisStructuredOrganization":axis_organization,"conditionalSparseOriginalSourceOrganization":sparse["actualOriginalSparseOrganizationSupported"]==true,"actualSparseOriginalSourceStructureGeometry":sparse,"actualMatrixDiagramInterfaceOrPhysicalIdentityNotEstablished":true,"observerPriorityOnly":true,"newCaptureOrExecutionAuthorized":false}))
}
