//! Compositional spatial representation of the owner's learned activation
//! field. The old 288 pooled channels discard which features co-occur, form
//! boundaries and repeat across separated source positions. Preserve these
//! actual local conjunctions at several distances in a deterministic shared
//! feature basis, without an extra model or image convolution. The feature
//! basis is not a class prediction and has not been independently qualified.
use serde_json::{json,Value};use std::sync::atomic::{AtomicBool,Ordering};
pub(super) const WIDTH:usize=512;
pub(super) const REVISION:&str="native-activation-composition-spatial-hash-v1";
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native spatial activation representation".into())}else{Ok(())}}
fn accum(f:&mut[f32],key:u64,value:f32){let mut k=key.wrapping_mul(0x9E3779B97F4A7C15);k^=k>>33;k=k.wrapping_mul(0xff51afd7ed558ccd);k^=k>>33;let index=(k as usize)%f.len();f[index]+=if k>>63==0{value}else{-value};}
fn normalize(v:&mut[f32]){let n=v.iter().map(|x|x*x).sum::<f32>().sqrt();if n>1e-8{for x in v{*x/=n;}}}
pub(super) fn represent(grid:&[f32],w:usize,h:usize,crop:&[u8],c:&AtomicBool)->Result<(Vec<f32>,Value),String>{
 let ch=48;let cells=w.checked_mul(h).ok_or("E_RESOURCE: native feature field dimensions")?;if cells==0||grid.len()!=cells*ch||grid.iter().any(|x|!x.is_finite()){return Err("E_INTEGRITY: actual dense learned source feature field".into());}
 // Exact neutral full-width/height stripes touching the derived crop
 // edge might be letterbox or actual uniform source. Do not treat them
 // as positively recognized parts; keep the distinction unresolved.
 if crop.len()!=96*96*3{return Err("E_INTEGRITY: native actual source crop extent".into());}let row_neutral=|y:usize|crop[y*96*3..(y+1)*96*3].iter().all(|&x|x==128);let col_neutral=|x:usize|(0..96).all(|y|crop[(y*96+x)*3..(y*96+x+1)*3].iter().all(|&x|x==128));let top=(0..96).take_while(|&y|row_neutral(y)).count();let bottom=(0..96).rev().take_while(|&y|row_neutral(y)).count();let left=(0..96).take_while(|&x|col_neutral(x)).count();let right=(0..96).rev().take_while(|&x|col_neutral(x)).count();let mut active=(0..cells).map(|i|{let x=(i%w)*96/w;let y=(i/w)*96/h;let x1=((i%w+1)*96/w).min(96);let y1=((i/w+1)*96/h).min(96);x1>left&&y1>top&&x<96usize.saturating_sub(right)&&y<96usize.saturating_sub(bottom)}).collect::<Vec<_>>();let uncertain=active.iter().filter(|&&v|!v).count();if active.iter().all(|&v|!v){active.fill(true);}let count=active.iter().filter(|&&v|v).count().max(1);
 let mut mean=vec![0.;ch];let mut rms=vec![0.;ch];for (i,x) in grid.chunks_exact(ch).enumerate(){if !active[i]{continue;}for(i,&v)in x.iter().enumerate(){mean[i]+=v;rms[i]+=v*v;}}for i in 0..ch{mean[i]/=count as f32;rms[i]=(rms[i]/count as f32-mean[i]*mean[i]).max(0.).sqrt();}
 let mut tokens=Vec::<Vec<(usize,f32)>>::with_capacity(cells);let mut salience=vec![0.;cells];for cell in 0..cells{stop(c)?;if !active[cell]{tokens.push(vec![]);continue;}let mut r=grid[cell*ch..(cell+1)*ch].iter().enumerate().map(|(i,&v)|{let z=(v-mean[i])/(rms[i]+0.05*mean[i].abs()+1e-6);(i,z.max(0.).min(5.))}).filter(|(_,v)|*v>0.5).collect::<Vec<_>>();r.sort_by(|a,b|b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));let mass=r.iter().map(|x|x.1).sum::<f32>();let mut sum=0.;let count=r.iter().take_while(|x|{let keep=sum<mass*0.72;sum+=x.1;keep}).count();r.truncate(count);salience[cell]=mass;tokens.push(r);}
 let mut local=vec![0.;WIDTH/4];let mut horizontal=vec![0.;WIDTH/4];let mut vertical=vec![0.;WIDTH/4];let mut structural=vec![0.;WIDTH/4];let mut pair_count=0u64;let mut actual_parts=vec![];
 for y in 0..h{stop(c)?;for x in 0..w{let i=y*w+x;if !active[i]{continue;}let t=&tokens[i];let zone=(x*3/w).min(2)+3*(y*3/h).min(2);
 for &(a,v)in t{accum(&mut local,10000+((zone*ch+a)as u64),v);for &(b,z)in t{if a<b{accum(&mut local,100000+(a*ch+b)as u64,v*z);}}}
 // Actual source-local feature conjunctions over increasing grid distances,
 // retaining orientation and repeated channel correspondence separately.
 let mut step=1usize;while step<w.max(h){for(dx,dy,axis)in [(step,0,0usize),(0,step,1usize),(step,step,2usize)]{if x+dx>=w||y+dy>=h{continue;}let j=(y+dy)*w+x+dx;if !active[j]{continue;}let q=&tokens[j];let f=if axis==0{&mut horizontal}else if axis==1{&mut vertical}else{&mut structural};for &(a,v)in t{for &(b,z)in q{let k=(a*ch+b)as u64;accum(f,(step as u64).wrapping_mul(100000)+k,v*z/(step as f32).sqrt());pair_count+=1;}}
 let common=t.iter().filter(|(a,_)|q.iter().any(|(b,_)|a==b)).count()as f32;let difference=(t.len()+q.len())as f32-2.*common;if common>0.{accum(&mut structural,2000000+axis as u64*1000+step as u64,common);}if difference>0.{accum(&mut structural,3000000+axis as u64*1000+step as u64,difference);}}
 step=step.saturating_mul(2);}
 // Retain genuine local maxima of the source feature activation novelty;
 // nearby equal peaks are preserved as alternatives, never named objects.
 if !t.is_empty(){let mut peak=true;for yy in y.saturating_sub(1)..=(y+1).min(h-1){for xx in x.saturating_sub(1)..=(x+1).min(w-1){if salience[yy*w+xx]>salience[i]{peak=false;}}}if peak{actual_parts.push(json!({"actualActivationGridCell":[x,y],"actualNormalizedDerivedCropCellBounds":[x as f64/w as f64,y as f64/h as f64,(x+1)as f64/w as f64,(y+1)as f64/h as f64],"actualRelativeSourceActivationMass":salience[i],"actualSourceDiscriminativeChannelActivations":t,"conditionalFeaturePartNotRecognizedObject":true}));}}
 }}
 for f in [&mut local,&mut horizontal,&mut vertical,&mut structural]{normalize(f);for x in f{*x*=0.5;}}local.extend(horizontal);local.extend(vertical);local.extend(structural);
 Ok((local,json!({"schema":"asterion.control.native-learned-source-spatial-composition/1","actualRepresentationRevision":REVISION,"actualSourceActivationGridExtent":[w,h,ch],"actualSourceFeatureConjunctionComparisonCount":pair_count,"actualDerivedCropUniformNeutralEdgeStripeWidths":[left,top,right,bottom],"actualUncertainNeutralEdgeCellCount":uncertain,"neutralEdgeMayBePaddingOrActualUniformSource":true,"activationCellBoundsNotPhysicalPartBounds":true,"actualSourceLocalActivationPartCandidates":actual_parts,"actualSourceLocalFeatureBasis":"within-cell channel conjunctions, directional multi-distance source activation pairs, repeated and changing feature topology","actualIndependentlyNamedSourcePartEstablished":false})))
}
