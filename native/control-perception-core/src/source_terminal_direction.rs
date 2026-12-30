//! Local actual-raster arrow terminal evidence, independent of marker metadata.
//! Searches terminal offset, scale and wing angle, requiring actual bilateral
//! tapered source ink and an outer clear flank. Filled and open heads remain
//! competing interpretations; no absent observation establishes no arrow.
use serde_json::{json,Value};
type P=[f64;2];
fn unit(v:P)->Option<P>{let d=v[0].hypot(v[1]);(d>1e-8&&d.is_finite()).then(||[v[0]/d,v[1]/d])}
fn at(x:P,u:P,v:P,a:f64,b:f64)->P{[x[0]+u[0]*a+v[0]*b,x[1]+u[1]*a+v[1]*b]}
fn actual(gray:&[u8],w:usize,h:usize,p:P,threshold:u8,r:i32)->Option<([usize;2],u8)>{let x=p[0].round()as i32;let y=p[1].round()as i32;let mut best=None;for dy in -r..=r{for dx in -r..=r{let a=x+dx;let b=y+dy;if a<0||b<0||a>=w as i32||b>=h as i32{continue;}let z=gray[b as usize*w+a as usize];if z<=threshold&&best.is_none_or(|(_,old,old_d):([usize;2],u8,i32)|dx*dx+dy*dy<old_d||dx*dx+dy*dy==old_d&&z<old){best=Some(([a as usize,b as usize],z,dx*dx+dy*dy));}}}best.map(|(p,z,_)|(p,z))}
fn light(gray:&[u8],w:usize,h:usize,p:P,threshold:u8)->Option<bool>{let x=p[0].round()as i32;let y=p[1].round()as i32;if x<0||y<0||x>=w as i32||y>=h as i32{return None;}Some(gray[y as usize*w+x as usize]>threshold)}
#[derive(Clone)]struct Candidate{score:f64,tip:P,slope:f64,size:usize,positive:Vec<[usize;2]>,negative:Vec<[usize;2]>,positive_values:Vec<u8>,negative_values:Vec<u8>,outer_clear:usize,outer_count:usize,center_ink:usize,interior_ink:usize,source_tip:[usize;2]}
pub(super) fn observe(gray:&[u8],w:usize,h:usize,threshold:u8,terminal:[usize;2],outward:P,shaft_length:usize,shaft_thickness:usize,tol:usize)->Option<Value>{if gray.len()!=w.checked_mul(h)?||shaft_length<10{return None;}let u=unit(outward)?;let v=[-u[1],u[0]];let origin=[terminal[0]as f64,terminal[1]as f64];let scale=(w.min(h)/75).clamp(5,20);let max_size=(shaft_length/3).clamp(5,32).min(scale*2);let min_size=4usize.max(shaft_thickness*2);if min_size>max_size{return None;}let mut sizes=vec![min_size,scale.clamp(min_size,max_size),((scale*3)/2).clamp(min_size,max_size),max_size];sizes.sort_unstable();sizes.dedup();let mut candidates=vec![];let displacement=(tol+shaft_thickness).clamp(2,8)as i32;
 for shift in (-displacement..=displacement).step_by(2){let tip=at(origin,u,v,shift as f64,0.);let Some((source_tip,_))=actual(gray,w,h,tip,threshold,1)else{continue;};for &size in &sizes{for slope in [0.35f64,0.50,0.68,0.86,1.08,1.34]{let mut positive=vec![];let mut negative=vec![];let mut positive_values=vec![];let mut negative_values=vec![];let(mut outer_clear,mut outer_count,mut center_ink,mut interior_ink)=(0,0,0,0);let mut axial=0;let start=2usize.max(shaft_thickness/2+1);for k in start..=size{let d=k as f64;let side=(slope*d).max(1.);let arm_radius=if shaft_thickness>3{2}else{1};let pa=at(tip,u,v,-d,side);let pb=at(tip,u,v,-d,-side);let a=actual(gray,w,h,pa,threshold,arm_radius);let b=actual(gray,w,h,pb,threshold,arm_radius);if let Some((p,z))=a{if positive.last()!=Some(&p){positive.push(p);positive_values.push(z);}}if let Some((p,z))=b{if negative.last()!=Some(&p){negative.push(p);negative_values.push(z);}}if a.is_some()&&b.is_some(){axial+=1;}for side_sign in [-1.,1.]{let outer=at(tip,u,v,-d,side_sign*(side+2.5+shaft_thickness as f64*0.25));if let Some(clear)=light(gray,w,h,outer,threshold){outer_count+=1;if clear{outer_clear+=1;}}let inner=at(tip,u,v,-d,side_sign*side*0.52);if actual(gray,w,h,inner,threshold,0).is_some(){interior_ink+=1;}}if actual(gray,w,h,at(tip,u,v,-d,0.),threshold,1).is_some(){center_ink+=1;}}
 let n=size-start+1;if n<3||positive.len()<3||negative.len()<3||axial*4<n*3||positive.len().min(negative.len())*5<n*3||outer_count<n||outer_clear*5<outer_count*3{continue;}
 // Observed pixels must diverge beyond the measured shaft itself on
 // both sides. A tangent search whose two probes snap onto the two edges
 // of a thick straight stroke is not an arrow, even if its model slope
 // describes a triangle. Require far axial support and actual taper.
 let measured_wing=|pixels:&[[usize;2]],side:f64|->Option<(f64,usize)>{
  let minimum_lateral=(shaft_thickness as f64/2.0+1.0).max(1.5);
  let lateral=|p:[usize;2]|((p[0]as f64-tip[0])*v[0]+(p[1]as f64-tip[1])*v[1])*side;
  let axial_position=|p:[usize;2]|-((p[0]as f64-tip[0])*u[0]+(p[1]as f64-tip[1])*u[1]);
  let mut far=0usize;let mut max_far=0.0f64;let mut min_near=f64::INFINITY;
  for &p in pixels{
   let x=axial_position(p);let y=lateral(p);
   if x>=size as f64*0.45&&y>=minimum_lateral{far+=1;max_far=max_far.max(y);}
   if x>=0.0&&x<=size as f64*0.55{min_near=min_near.min(y);}
  }
  (far>=2&&min_near.is_finite()&&max_far-min_near>=1.0).then_some((max_far,far))
 };
 if measured_wing(&positive,1.).is_none()||measured_wing(&negative,-1.).is_none(){continue;}
 // A continuous tangent shaft must meet the proposed tip, or at least
 // the candidate base. A disconnected dark triangle is only a local mark.
 let tangent_support=(1..=usize::min(size,6)).filter(|&k|actual(gray,w,h,at(origin,u,v,-(k as f64),0.),threshold,1).is_some()).count();if tangent_support<usize::min(size,6)*2/3{continue;}
 let symmetry=positive.len().min(negative.len())as f64/positive.len().max(negative.len())as f64;let support=axial as f64/n as f64;let clear=outer_clear as f64/outer_count as f64;let score=0.46*support+0.20*symmetry+0.26*clear+0.08*(1.-shift.abs()as f64/(displacement as f64+1.));if score>=0.68{candidates.push(Candidate{score,tip,slope,size,positive,negative,positive_values,negative_values,outer_clear,outer_count,center_ink,interior_ink,source_tip});}
 }}}
 candidates.sort_by(|a,b|b.score.total_cmp(&a.score));let best=candidates.first()?;
 // Alternative tip positions or scales are often different measurements
 // of the very same filled or antialiased arrowhead. Distinguish an
 // unresolved exact tip from an unresolved original shape occurrence.
 // Both wings must retain actual common local source ink support.
 let same_wing=|a:&[[usize;2]],b:&[[usize;2]]|{
  let(small,large)=if a.len()<=b.len(){(a,b)}else{(b,a)};
  let radius=(shaft_thickness/2+1).max(1);
  let matched=small.iter().filter(|p|large.iter().any(|q|p[0].abs_diff(q[0])<=radius&&p[1].abs_diff(q[1])<=radius)).count();
  matched>=2&&matched*2>=small.len()
 };
 let same_occurrence=|r:&Candidate|{
  let distance=(r.tip[0]-best.tip[0]).hypot(r.tip[1]-best.tip[1]);
  distance<=(tol+shaft_thickness+2)as f64&&same_wing(&best.positive,&r.positive)&&same_wing(&best.negative,&r.negative)
 };
 let exact_tip_ambiguous=candidates.iter().skip(1).any(|r|(r.tip[0]-best.tip[0]).hypot(r.tip[1]-best.tip[1])>best.size.min(r.size)as f64*0.60&&best.score-r.score<0.045);
 let independent_occurrence_competing=candidates.iter().skip(1).any(|r|best.score-r.score<0.045&&(r.tip[0]-best.tip[0]).hypot(r.tip[1]-best.tip[1])>best.size.min(r.size)as f64*0.60&&!same_occurrence(r));
 let unique=!independent_occurrence_competing&&best.score>=0.76;
 let receipt=|r:&Candidate|json!({"actualTerminalTipCandidate":r.tip,"actualSourceTipPixel":r.source_tip,"conditionedWingSlope":r.slope,"actualAxialProbeExtent":r.size,"actualMeasuredShaftThickness":shaft_thickness,"actualBothObservedWingsDivergeBeyondOriginalShaft":true,"actualPositiveWingPixels":r.positive,"actualNegativeWingPixels":r.negative,"actualPositiveWingGrayValues":r.positive_values,"actualNegativeWingGrayValues":r.negative_values,"actualOutsideWingClearSamples":r.outer_clear,"actualOutsideWingSampleCount":r.outer_count,"actualShaftCenterInkSupport":r.center_ink,"actualHeadInteriorInkSupport":r.interior_ink,"conditionalGeometricScore":r.score});
 Some(json!({"terminalPixel":best.source_tip,"positiveWingObservedPixels":best.positive,"negativeWingObservedPixels":best.negative,"actualOriginalShaftTerminalPixel":terminal,"actualSourceLocalOutwardTangent":u,"conditionalUniqueMeasuredTerminalArrowShape":unique,"actualExactTipGeometryStillAmbiguous":exact_tip_ambiguous,"actualCompetingIndependentArrowOccurrence":independent_occurrence_competing,"actualOriginalCommonWingSupportUsedForOccurrenceIdentity":true,"actualCompetingTerminalGeometryAlternatives":candidates.iter().take(5).map(receipt).collect::<Vec<_>>(),"actualLeadingTerminalGeometry":receipt(best),"unverifiedArrowShapeInterpretation":true,"physicalOrSemanticDirectionEstablished":false}))}
