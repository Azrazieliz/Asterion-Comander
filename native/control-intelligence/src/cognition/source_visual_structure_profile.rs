//! Source modality routing is a measured, local evidence profile rather than
//! an image class guessed from the objective. Native structured observers
//! corroborate original text/grid/connector/layout geometry; unresolved
//! complementary original regions remain available to image-language views.
use serde_json::{json,Value};
type Box4=[f64;4];
pub(super) struct Profile{pub receipt:Value,pub structured:bool,pub complementary:Vec<Box4>}
fn rect(v:&Value,w:usize,h:usize)->Option<Box4>{let b: [u64;4]=serde_json::from_value(v.clone()).ok()?;if b[0]>=b[2]||b[1]>=b[3]||b[2]>w as u64||b[3]>h as u64{return None;}Some([b[0]as f64/w as f64,b[1]as f64/h as f64,b[2]as f64/w as f64,b[3]as f64/h as f64])}
fn area(a:Box4)->f64{(a[2]-a[0])*(a[3]-a[1])}
fn inter(a:Box4,b:Box4)->f64{(a[2].min(b[2])-a[0].max(b[0])).max(0.)*(a[3].min(b[3])-a[1].max(b[1])).max(0.)}
fn envelope(rows:&[Box4])->Option<Box4>{rows.iter().copied().reduce(|a,b|[a[0].min(b[0]),a[1].min(b[1]),a[2].max(b[2]),a[3].max(b[3])])}
pub(super) fn text_geometry(preflight:&Value)->bool{let v=&preflight["actualOriginalLocalSourceStructureRoutingGeometry"];let sparse=&preflight["actualSparseOriginalSourceStructureGeometry"];v["actualOriginalSourceRawResolutionPreserved"]==true&&v["actualOriginalSourceRoutingWindows"].as_array().into_iter().flatten().map(|r|r["actualSourceLineGeometryCandidates"].as_array().map_or(0,Vec::len)).sum::<usize>()>=2||sparse["actualOriginalRawPixelScanComplete"]==true&&sparse["actualOriginalComparableGlyphGeometryGroupCount"].as_u64().unwrap_or(0)>=2}
/// Detect actual remaining original-pixel content within *mixed* windows.
/// A text line in a window does not consume all other pixels. Use a sampled
/// exact original raster mask of observed region bounds, and rank residual
/// original contrast/colour organization, rather than a whole-window class.
fn residual_regions(rgb:&[u8],w:usize,h:usize,pin:&str,covered:&[Box4],work:u64,memory:u64,c:&std::sync::atomic::AtomicBool)->Vec<(Box4,Value)>{
 use std::collections::BTreeMap;
 if w<2||h<2||rgb.len()!=w.saturating_mul(h).saturating_mul(3){return vec![];}
 let budget=work.saturating_mul(4).min(memory/24).min((w as u64).saturating_mul(h as u64));
 if budget<16{return vec![];}
 let stride=((w as f64*h as f64/budget as f64).sqrt().ceil() as usize).max(1);
 let cols=(w-1)/stride+1;let rows=(h-1)/stride+1;
 let pitch=cols+1;
 let Some(len)=pitch.checked_mul(rows+1)else{return vec![];};if (len as u64).saturating_mul(4)>memory/4{return vec![];}
 let mut mask=vec![0i32;len];
 for b in covered{
  let x0=((b[0]*w as f64/stride as f64).floor() as usize).min(cols);
  let y0=((b[1]*h as f64/stride as f64).floor() as usize).min(rows);
  let x1=((b[2]*w as f64/stride as f64).ceil() as usize).min(cols);
  let y1=((b[3]*h as f64/stride as f64).ceil() as usize).min(rows);
  if x0>=x1||y0>=y1{continue;}
  mask[y0*pitch+x0]+=1;mask[y0*pitch+x1]-=1;mask[y1*pitch+x0]-=1;mask[y1*pitch+x1]+=1;
 }
 for y in 0..rows{for x in 0..cols{
  let i=y*pitch+x;let l=if x>0{mask[i-1]}else{0};let u=if y>0{mask[i-pitch]}else{0};let d=if x>0&&y>0{mask[i-pitch-1]}else{0};mask[i]+=l+u-d;
 }}
 // The sampled view scale follows the actual source and available work.
 // Every coarse tile is further divided when structural labels occupy some,
 // but not all, of its source area. No classification or whole-image caption.
 let side=((cols as f64*rows as f64).sqrt()/5.).round().max(4.) as usize;
 let mut candidates=Vec::<(f64,Box4,Value)>::new();
 for y0 in (0..rows).step_by(side){if c.load(std::sync::atomic::Ordering::Acquire){return vec![];}for x0 in (0..cols).step_by(side){
  let x1=(x0+side).min(cols);let y1=(y0+side).min(rows);
  let mut count=0usize;let mut edge_samples=0usize;let mut gradient=0u64;let mut chroma=0usize;let mut color=BTreeMap::<u16,usize>::new();
  for y in y0..y1{for x in x0..x1{if mask[y*pitch+x]>0{continue;}
   let px=(x*stride).min(w-1);let py=(y*stride).min(h-1);let i=(py*w+px)*3;let p=&rgb[i..i+3];count+=1;
   let key=((p[0] as u16>>4)<<8)|((p[1] as u16>>4)<<4)|(p[2] as u16>>4);*color.entry(key).or_default()+=1;
   if p.iter().max().unwrap_or(&0).saturating_sub(*p.iter().min().unwrap_or(&0))>=16{chroma+=1;}
   for (nx,ny)in [(x+1,y),(x,y+1)]{if nx>=x1||ny>=y1||mask[ny*pitch+nx]>0{continue;}let k=((ny*stride).min(h-1)*w+(nx*stride).min(w-1))*3;
    let d=(0..3).map(|k2|(p[k2] as i32-rgb[k+k2] as i32).unsigned_abs() as u64).sum::<u64>();gradient=gradient.saturating_add(d);if d>=24{edge_samples+=1;}
   }
  }}
  let total=(x1-x0)*(y1-y0);if count<4||count.saturating_mul(4)<total||color.len()<2||edge_samples<2{continue;}
  let dominant=color.values().copied().max().unwrap_or(0);
  let diversity=1.-dominant as f64/count as f64;let gf=gradient as f64/(count as f64*2.*3.*255.);
  if diversity<0.015||gf<=1./255.{continue;}
  let (a,b,z,t)=(x0*stride,y0*stride,(x1*stride).min(w),(y1*stride).min(h));
  if a>=z||b>=t{continue;}
  let bounds=[a as f64/w as f64,b as f64/h as f64,z as f64/w as f64,t as f64/h as f64];
  let residual=count as f64/total as f64;let score=residual*(diversity+gf*4.+chroma as f64/count as f64);
  let mut pixels=Vec::with_capacity((z-a).saturating_mul(t-b).saturating_mul(3));
  for yy in b..t{pixels.extend_from_slice(&rgb[(yy*w+a)*3..(yy*w+z)*3]);}
  let evidence=json!({"actualOriginalComplementarySourceRegionBounds":bounds,"actualOriginalRasterSha256":pin,"actualOriginalWindowRgbSha256":asterion_store::persistence::hash(&pixels),"actualOriginalWindowPixelBounds":[a,b,z,t],"actualOriginalRawSamplingStride":stride,"actualOriginalWindowSampleCount":total,"actualOriginalUncoveredStructuredMaskSampleCount":count,"actualOriginalResidualContrastEdgeCount":edge_samples,"actualOriginalResidualMeanGradient":gf,"actualOriginalResidualColorBinCount":color.len(),"actualOriginalResidualColorDiversity":diversity,"actualOriginalResidualChromaticSamples":chroma,"actualOriginalStructuredRegionOverlapUpperEstimate":1.-residual,"actualComplementaryRegionNotNaturalImageClassProof":true});
  candidates.push((score,bounds,evidence));
 }}
 candidates.sort_by(|a,b|b.0.total_cmp(&a.0));
 candidates.into_iter().map(|(_,b,e)|(b,e)).collect()
}
pub(super) fn build(preflight:&Value,matrix:&Value,diagram:&Value,layout:&Value,text:&Value,w:usize,h:usize,pin:&str,rgb:Option<&[u8]>,work:u64,memory:u64,c:&std::sync::atomic::AtomicBool)->Profile{let mut evidence=vec![];let mut direct=vec![];let mut organizational=vec![];let mut families=vec![];let geometry=&preflight["actualOriginalLocalSourceStructureRoutingGeometry"];let raw=geometry["originalRasterSha256"]==pin&&geometry["actualOriginalSourceRawResolutionPreserved"]==true;let windows=if raw{geometry["actualOriginalSourceRoutingWindows"].as_array().map(Vec::as_slice).unwrap_or(&[])}else{&[]};let mut text_windows=0usize;let mut local_lines=vec![];for r in windows{let lines=r["actualSourceLineGeometryCandidates"].as_array().map(Vec::as_slice).unwrap_or(&[]);if !lines.is_empty(){text_windows+=1;}for line in lines{if let Some(b)=rect(&line["actualOriginalSourceLineGeometryBounds"],w,h){local_lines.push(b);}}}
 if matrix["originalRasterSha256"]==pin&&matrix["state"]=="conditional-repeated-row-column-source-grid"&&matrix["actualGridRowCount"].as_u64().unwrap_or(0)>=2&&matrix["actualGridColumnCount"].as_u64().unwrap_or(0)>=2{if let Some(b)=rect(&matrix["actualGridBounds"],w,h){direct.push(b);organizational.push(b);families.push("measured-repeated-row-column-source-organization");evidence.push(json!({"actualNativeSourceObserver":"native-original-pixel-relation-matrix","actualOriginalStructuredSourceBounds":b,"actualOriginalGridRows":matrix["actualGridRowCount"],"actualOriginalGridColumns":matrix["actualGridColumnCount"],"actualOriginalLongStrokeSupport":matrix["actualLongStrokeSupport"],"sourceSemanticMeaningNotEstablished":true}));}}
 if diagram["originalRasterSha256"]==pin&&diagram["state"]=="conditional-original-framed-labelled-source-topology"{let g=&diagram["actualSourceRasterGeometry"];let nodes=g["sourceFramedNodeCandidates"].as_array().into_iter().flatten().filter_map(|r|rect(&r["originalPixelBounds"],w,h)).collect::<Vec<_>>();let edges=g["sourceConnectionHypotheses"].as_array().map_or(0,Vec::len);let hierarchy=g["actualMeasuredOriginalNestedFrameHierarchy"].as_array().map_or(0,Vec::len);if nodes.len()>=2&&(edges>0||hierarchy>0){direct.extend(nodes.iter().copied());if let Some(b)=envelope(&nodes){organizational.push(b);}families.push("measured-framed-connector-source-organization");evidence.push(json!({"actualNativeSourceObserver":"native-original-pixel-labelled-diagram","actualOriginalFramedSourceNodeBounds":nodes,"actualOriginalSourceConnectionCandidateCount":edges,"actualOriginalMeasuredNestedFrameHierarchyCount":hierarchy,"actualSourceTopologyNotPhysicalCausalMeaning":true}));}}
 if layout["originalRasterSha256"]==pin{let labels=layout["actualObservedLabelRegions"].as_array().into_iter().flatten().filter_map(|r|rect(&r["actualBounds"],w,h)).collect::<Vec<_>>();let groups=layout["actualSourceLayoutGroups"].as_array().into_iter().flatten().filter(|r|r["memberOrdinals"].as_array().is_some_and(|x|x.len()>=2)).filter_map(|r|rect(&r["actualBounds"],w,h)).collect::<Vec<_>>();if labels.len()>=2&&!groups.is_empty(){direct.extend(labels.iter().copied());organizational.extend(groups.iter().copied());families.push("measured-original-glyph-and-layout-organization");evidence.push(json!({"actualNativeSourceObserver":"native-original-layout-conditional-affordance","actualOriginalLabelRegionBounds":labels,"actualOriginalGroupedSourceLayoutBounds":groups,"sourceInteractionOrDocumentIdentityEstablished":false}));}}
 if text["originalRasterSha256"]==pin{let labels=text["actualOriginalTextRegions"].as_array().into_iter().flatten().filter_map(|r|rect(&r["actualOriginalTextRegionBounds"],w,h)).collect::<Vec<_>>();let attempts=text["actualNativeSourceGlyphRegionAttempts"].as_array().into_iter().flatten().filter_map(|r|rect(&r["actualOriginalTextRegionBounds"],w,h)).collect::<Vec<_>>();if labels.len()+attempts.len()>=2&&(text_windows>=2||local_lines.len()>=3&&envelope(&local_lines).is_some_and(|b|area(b)>0.25)){direct.extend(labels.iter().copied());direct.extend(attempts.iter().copied());if let Some(b)=envelope(&labels){organizational.push(b);}families.push("measured-distributed-original-source-line-organization");evidence.push(json!({"actualNativeSourceObserver":"native-original-pixel-oriented-text-regions","actualOriginalInspectedGlyphRegionBounds":labels,"actualOriginalAttemptedGlyphRegionBounds":attempts,"textDecodingOrDocumentClassNotEstablished":true}));}}
 let sparse=&preflight["actualSparseOriginalSourceStructureGeometry"];if sparse["schema"]=="asterion.control.original-sparse-source-run-topology/1"&&sparse["actualOriginalRasterSha256"]==pin&&sparse["actualOriginalRawPixelScanComplete"]==true&&sparse["actualOriginalSparseOrganizationSupported"]==true{let bounds=sparse["actualOriginalIndependentSparseStructureRegionBounds"].as_array().into_iter().flatten().filter_map(|r|rect(r,w,h)).collect::<Vec<_>>();if !bounds.is_empty(){direct.extend(bounds.iter().copied());if let Some(b)=rect(&sparse["actualOriginalSparseStructureEnvelope"],w,h){organizational.push(b);}families.push("measured-sparse-original-foreground-and-role-geometry");evidence.push(json!({"actualNativeSourceObserver":"native-original-sparse-contrast-run-topology","actualOriginalForegroundRunSha256":sparse["actualOriginalContrastForegroundRunSha256"],"actualOriginalForegroundPixelFraction":sparse["actualOriginalForegroundPixelFraction"],"actualOriginalEnclosedBackgroundRegionCount":sparse["actualOriginalEnclosedBackgroundRegionCount"],"actualOriginalThinArbitraryOrientationComponentCount":sparse["actualOriginalThinArbitraryOrientationComponentCount"],"actualOriginalComparableGlyphGeometryGroupCount":sparse["actualOriginalComparableGlyphGeometryGroupCount"],"actualOriginalSparseIndependentSourceRoleBounds":bounds,"sourceSemanticMeaningNotEstablished":true}));}}
 let structured=!families.is_empty();let mut complementary=vec![];let mut other=vec![];if structured{for r in windows{if r["actualSourceLineGeometryCandidates"].as_array().is_some_and(|x|!x.is_empty()){continue;}let Some(b)=rect(&r["actualOriginalSourceWindowBounds"],w,h)else{continue};let pixels=r["actualOriginalSourceWindowPixelCount"].as_u64().unwrap_or(0);let edge=r["actualOriginalSourceContrastPixelFraction"].as_f64().unwrap_or(0.);let gradient=r["actualOriginalSourceMeanGradientContrast"].as_f64().unwrap_or(0.);let covered=direct.iter().map(|x|inter(*x,b)).sum::<f64>()/area(b).max(1e-12);if pixels==0||edge*(pixels as f64)<2.||gradient<=1./255.||covered>0.15{continue;}if complementary.iter().any(|a|inter(*a,b)/area(b).max(1e-12)>0.8){continue;}complementary.push(b);other.push(json!({"actualOriginalComplementarySourceRegionBounds":b,"actualOriginalWindowRgbSha256":r["actualOriginalWindowRgbSha256"],"actualOriginalLocalContrastFraction":edge,"actualOriginalLocalGradient":gradient,"actualOriginalStructuredRegionOverlapUpperEstimate":covered.min(1.),"actualComplementaryRegionNotNaturalImageClassProof":true}));}}
 // Inspect actual residual content even in windows that also contain
 // real qualifying line geometry. Coordinate masks preserve text evidence
 // and avoid equating distributed labels with a uniformly symbolic image.
 if structured{if let Some(rgb)=rgb{
  let mut mask=direct.clone();mask.extend(local_lines.iter().copied());
  for (b,e) in residual_regions(rgb,w,h,pin,&mask,work,memory,c){
   if complementary.iter().any(|a|inter(*a,b)/area(b).max(1e-12)>0.8){continue;}
   complementary.push(b);other.push(e);
  }
 }}
 let hypotheses=if structured&&complementary.is_empty(){vec!["structured-source-organization-supported","uninspected-natural-or-other-content-remains-unresolved"]}else if structured{vec!["structured-source-organization-supported","complementary-non-line-source-region-interpretation-open","mixed-source-organization-possible"]}else if !local_lines.is_empty(){vec!["local-original-line-like-geometry","whole-source-organization-unresolved"]}else{vec!["whole-source-organization-unresolved"]};let receipt=json!({"schema":"asterion.control.native-original-source-structure-modality-profile/1","actualOriginalRasterSha256":pin,"actualOriginalSourceRasterDimensions":[w,h],"actualNativeWholeSourceStructuredOrganizationSupported":structured,"actualNativeStructuredSourceObserverFamilies":families,"actualNativeOriginalStructureObserverEvidence":evidence,"actualOriginalStructuredDirectRegionBounds":direct,"actualOriginalStructuredContextEnvelopes":organizational,"actualOriginalSampledLineGeometryBounds":local_lines,"actualInspectedOriginalRoutingWindowCount":windows.len(),"actualLineGeometryRoutingWindowCount":text_windows,"actualConditionalSourceOrganizationAlternatives":hypotheses,"actualComplementaryOriginalSourceRegionEvidence":other,"actualWholeImageDomainCaptionNotRequiredWhenSourceStructureAlreadySupported":structured,"actualResidualOriginalPixelContentIndependentlyInspected":structured&&rgb.is_some(),"actualStructuredSourceClassOrNaturalImageAbsenceNotEstablished":true,"actualNoSourceIdentityOrExecutionAuthority":true});
 Profile{receipt,structured,complementary}}
