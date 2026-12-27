//! Reusable original-pixel text-region and line segmentation. Local contrast,
//! connected component geometry, baseline consistency and rotation hypotheses
//! locate actual line crops independently of an OCR answer or PDF text layer.
//! The decoder is a conditional observer, not a document-truth authority.
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
use super::source_glyph_sequence;
type R<T>=Result<T,String>;type Rect=[usize;4];
fn check(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native source glyph regions".into())}else{Ok(())}}
fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn decode(s:&str,n:usize)->R<Vec<u8>>{if s.len()!=2*n{return Err("E_INPUT: exact original text-region RGB extent".into());}let f=|v:u8|match v{b'0'..=b'9'=>Some(v-b'0'),b'a'..=b'f'=>Some(v-b'a'+10),_=>None};s.as_bytes().chunks_exact(2).map(|p|Ok(f(p[0]).ok_or("E_INPUT: original RGB")?*16+f(p[1]).ok_or("E_INPUT: original RGB")?)).collect()}
fn area(b:Rect)->usize{(b[2]-b[0])*(b[3]-b[1])}fn union(a:Rect,b:Rect)->Rect{[a[0].min(b[0]),a[1].min(b[1]),a[2].max(b[2]),a[3].max(b[3])]}fn overlap(a:Rect,b:Rect)->usize{a[2].min(b[2]).saturating_sub(a[0].max(b[0]))*a[3].min(b[3]).saturating_sub(a[1].max(b[1]))}
fn median(mut v:Vec<usize>)->usize{v.sort_unstable();v.get(v.len()/2).copied().unwrap_or(0)}
fn luminance(rgb:&[u8])->f32{(rgb[0]as f32*0.299+rgb[1]as f32*0.587+rgb[2]as f32*0.114)}
fn rotate(p:&[u8],w:usize,h:usize,cw:bool)->Vec<u8>{let mut out=vec![0;p.len()];for y in 0..h{for x in 0..w{let(xx,yy)=if cw{(h-1-y,x)}else{(y,w-1-x)};out[yy*h+xx]=p[y*w+x];}}out}
fn crop(p:&[u8],w:usize,b:Rect)->Vec<u8>{let mut out=Vec::with_capacity(area(b));for y in b[1]..b[3]{out.extend_from_slice(&p[y*w+b[0]..y*w+b[2]]);}out}
fn bbox(p:&[u8],w:usize,h:usize,b:Rect)->Option<Rect>{if b[2]>w||b[3]>h{return None;}let(mut x0,mut y0,mut x1,mut y1)=(b[2],b[3],b[0],b[1]);for y in b[1]..b[3]{for x in b[0]..b[2]{if p[y*w+x]>=26{x0=x0.min(x);y0=y0.min(y);x1=x1.max(x+1);y1=y1.max(y+1);}}}if x0<x1&&y0<y1{Some([x0,y0,x1,y1])}else{None}}
#[derive(Clone,Debug)]pub struct LineBand{pub bounds:Rect,pub source_component_count:usize,pub actual_ink_pixels:usize,pub baseline_consistency:f64,pub median_component_height:usize,pub candidate_score:f64}
#[derive(Clone)]struct Component{b:Rect,pixels:usize}
struct ComponentGroup{rows:Vec<Component>,heights:BTreeMap<usize,usize>,centers:BTreeMap<usize,usize>,height_median:usize,center_median:usize}
fn histogram_median(counts:&BTreeMap<usize,usize>,len:usize)->usize{let mut offset=len/2;for (&k,&n) in counts{if offset<n{return k;}offset-=n;}0}
impl ComponentGroup{
 fn new(v:Component)->Self{let h=v.b[3]-v.b[1];let center=(v.b[1]+v.b[3])/2;Self{rows:vec![v],heights:BTreeMap::from([(h,1)]),centers:BTreeMap::from([(center,1)]),height_median:h,center_median:center}}
 fn insert(&mut self,v:Component){*self.heights.entry(v.b[3]-v.b[1]).or_default()+=1;*self.centers.entry((v.b[1]+v.b[3])/2).or_default()+=1;self.rows.push(v);self.height_median=histogram_median(&self.heights,self.rows.len());self.center_median=histogram_median(&self.centers,self.rows.len());}
}

fn components(p:&[u8],w:usize,h:usize,allocation:u64,c:&AtomicBool)->R<Vec<Component>>{let mut seen=vec![false;p.len()];let mut out=vec![];let max_h=(h/5).clamp(7,150);for y in 0..h{check(c)?;for x in 0..w{let a=y*w+x;if seen[a]||p[a]<26{continue;}seen[a]=true;let mut stack=vec![a];let(mut b,mut size)=([x,y,x+1,y+1],0);while let Some(v)=stack.pop(){size+=1;let xx=v%w;let yy=v/w;b=union(b,[xx,yy,xx+1,yy+1]);for ny in yy.saturating_sub(1)..=(yy+1).min(h-1){for nx in xx.saturating_sub(1)..=(xx+1).min(w-1){let j=ny*w+nx;if !seen[j]&&p[j]>=26{seen[j]=true;stack.push(j);}}}if size%1024==0{check(c)?;}}let(ww,hh)=(b[2]-b[0],b[3]-b[1]);if hh<=max_h&&ww<=max_h*12&&size>=2&&size<=18_000&&ww<=hh*12&&hh<=ww*8{out.push(Component{b,pixels:size});if out.len()>p.len()/2{return Err("E_INTEGRITY: source text component membership exceeds original pixel extent".into());}let retained=(out.len()as u64).saturating_mul(512).saturating_add((p.len()as u64).saturating_mul(16));if retained>allocation{return Err(format!("E_RESOURCE: native original source component grouping requires {retained} bytes of current allocation"));}}}}Ok(out)}
pub fn bands(p:&[u8],w:usize,h:usize,c:&AtomicBool)->R<Vec<LineBand>>{bands_with_budget(p,w,h,(p.len()as u64).saturating_mul(64).saturating_add(32<<20),c)}
fn bands_with_budget(p:&[u8],w:usize,h:usize,allocation:u64,c:&AtomicBool)->R<Vec<LineBand>>{if w<2||h<2||w.checked_mul(h)!=Some(p.len())||w*h>5_000_000{return Ok(vec![]);}let mut cs=components(p,w,h,allocation,c)?;cs.sort_by_key(|r|(r.b[1],r.b[0]));let mut groups:Vec<ComponentGroup>=vec![];let mut centers=BTreeMap::<usize,BTreeSet<usize>>::new();
 // A compatible group must have median height less than 3.2 times the
 // current component height, and center gap at most .48 of that scale.
 // The current actual geometry gives a complete candidate center range;
 // no scan across unrelated lines or repeated median sorting is needed.
 for v in cs{check(c)?;let vh=v.b[3]-v.b[1];let vc=(v.b[1]+v.b[3])as f64*0.5;let radius=(vh as f64*3.2*0.48).ceil()+1.;let lo=(vc-radius).max(0.).floor()as usize;let hi=(vc+radius).ceil()as usize;
  let mut candidates=centers.range(lo..=hi).flat_map(|(_,ids)|ids.iter().copied()).collect::<Vec<_>>();candidates.sort_unstable_by(|a,b|b.cmp(a));let mut best=None;
  for i in candidates{let g=&groups[i];let gh=g.height_median;let center=g.center_median as f64;let y_gap=(center-vc).abs();let compatible=vh.max(gh)as f64/(vh.min(gh).max(1)as f64)<3.2;if compatible&&y_gap<=gh.max(vh)as f64*0.48{let s=y_gap/(gh.max(vh)as f64);if best.as_ref().is_none_or(|(_,score)|s<*score){best=Some((i,s));}}}
  if let Some((i,_))=best{let old=groups[i].center_median;if let Some(bucket)=centers.get_mut(&old){bucket.remove(&i);if bucket.is_empty(){centers.remove(&old);}}groups[i].insert(v);centers.entry(groups[i].center_median).or_default().insert(i);}
  else{let i=groups.len();let g=ComponentGroup::new(v);centers.entry(g.center_median).or_default().insert(i);groups.push(g);}
 }
 let mut out=vec![];for mut group in groups{let mut g=std::mem::take(&mut group.rows);if g.len()<2{continue;}g.sort_by_key(|x|x.b[0]);let mh=median(g.iter().map(|x|x.b[3]-x.b[1]).collect()).max(2);let maxgap=(mh*4).max(14);let mut pieces:Vec<Vec<Component>>=vec![vec![]];let mut last=0;for v in g{if !pieces.last().unwrap().is_empty()&&v.b[0].saturating_sub(last)>maxgap{pieces.push(vec![]);}last=last.max(v.b[2]);pieces.last_mut().unwrap().push(v);}for g in pieces{if g.len()<2{continue;}let b=g.iter().map(|x|x.b).reduce(union).unwrap();let ink=g.iter().map(|x|x.pixels).sum::<usize>();let bw=b[2]-b[0];let bh=b[3]-b[1];if bw<bh*2||bh>150||ink*100>area(b)*88{continue;}let center=median(g.iter().map(|x|(x.b[1]+x.b[3])/2).collect());let dispersion=g.iter().map(|x|((x.b[1]+x.b[3])/2).abs_diff(center)as f64).sum::<f64>()/g.len()as f64/mh as f64;let consistency=(1.-dispersion).clamp(0.,1.);let score=g.len().min(36)as f64*0.05+consistency+((bw as f64/bh as f64).min(18.))*0.035;out.push(LineBand{bounds:b,source_component_count:g.len(),actual_ink_pixels:ink,baseline_consistency:consistency,median_component_height:mh,candidate_score:score});}}
 // Attach nearby short diacritics/ascenders only inside actual source
 // neighborhood; do not extend a line into a preceding unrelated fragment.
 for b in &mut out{let pad=(b.median_component_height/3).max(1);let expanded=[b.bounds[0],b.bounds[1].saturating_sub(pad),b.bounds[2],(b.bounds[3]+pad).min(h)];if let Some(found)=bbox(p,w,h,expanded){if found[3]-found[1] <= (b.bounds[3]-b.bounds[1])+pad*2{b.bounds=found;}}}
 out.sort_by(|a,b|b.candidate_score.total_cmp(&a.candidate_score));let mut keep:Vec<LineBand>=vec![];for v in out{if keep.iter().any(|b|overlap(b.bounds,v.bounds)*100>area(b.bounds).min(area(v.bounds))*75){continue;}keep.push(v);if keep.len()>=160{break;}}Ok(keep)
}
// Select the dominant actual line from a bounded source crop. If a contiguous
// neighboring fragment overlaps a PDF text-layer rectangle, its ink cannot
// silently become part of the target glyph sequence.
pub fn dominant_line(p:&[u8],w:usize,h:usize,c:&AtomicBool)->R<Option<(Rect,Vec<u8>)>>{let mut rows=bands(p,w,h,c)?;if rows.is_empty(){return Ok(None);}rows.sort_by(|a,b|{
 let a_score=a.actual_ink_pixels as f64*a.baseline_consistency.max(0.1)*((a.bounds[3]-a.bounds[1])as f64).sqrt();
 let b_score=b.actual_ink_pixels as f64*b.baseline_consistency.max(0.1)*((b.bounds[3]-b.bounds[1])as f64).sqrt();
 b_score.total_cmp(&a_score)
 });let b=rows[0].bounds;Ok(Some((b,crop(p,w,b))))}
fn local_polarity(rgb:&[u8],w:usize,h:usize,c:&AtomicBool)->R<(Vec<u8>,Vec<u8>)>{let l=rgb.chunks_exact(3).map(luminance).collect::<Vec<_>>();let stride=w+1;let mut summed=vec![0f64;stride*(h+1)];for y in 0..h{check(c)?;let mut run=0.;for x in 0..w{run+=l[y*w+x]as f64;summed[(y+1)*stride+x+1]=summed[y*stride+x+1]+run;}}let mut dark=vec![0;w*h];let mut light=vec![0;w*h];let radius=(w.min(h)/60).clamp(5,20);for y in 0..h{check(c)?;for x in 0..w{let(x0,y0,x1,y1)=(x.saturating_sub(radius),y.saturating_sub(radius),(x+radius+1).min(w),(y+radius+1).min(h));let mean=(summed[y1*stride+x1]-summed[y0*stride+x1]-summed[y1*stride+x0]+summed[y0*stride+x0])/((x1-x0)*(y1-y0))as f64;let delta=mean-l[y*w+x]as f64;if delta>=18.{dark[y*w+x]=(delta*2.7).clamp(0.,255.)as u8;}else if delta<=-18.{light[y*w+x]=(-delta*2.7).clamp(0.,255.)as u8;}}}Ok((dark,light))}
pub(crate) fn pixel_projection(mut body:Value,prefix:&str,predicate:&str,adequate:bool)->R<Value>{if !adequate{return Ok(body);}let text=serde_json::to_string(&body).map_err(|e|e.to_string())?;let hash=sha(text.as_bytes());let root=format!("{prefix}:{hash}");let fact=json!({"id":format!("{root}:source:fact"),"atom":{"predicate":predicate,"arguments":[root,body],"negative":false},"epistemic":"hypothesis","sources":[root]});body["reviewedSourceProjection"]=json!({"sourceRoot":root,"sourceRevision":hash,"sourceSha256":hash,"kind":"local-image-measurement","text":text,"facts":[fact]});Ok(body)}
pub fn analyze(q:&Value,c:&AtomicBool)->R<Value>{let w=q["width"].as_u64().unwrap_or(0)as usize;let h=q["height"].as_u64().unwrap_or(0)as usize;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);if !(48..=4096).contains(&w)||!(48..=4096).contains(&h)||w*h>5_000_000||w*h*30>memory as usize{return Err("E_RESOURCE: original source text-region extent".into());}let f=q.get("firstFrame").or_else(||q["frames"].as_array().and_then(|v|v.first())).ok_or("E_INPUT: source text-region RGB")?;let rgb=decode(f["rgb"].as_str().ok_or("E_INPUT: exact original source RGB")?,w*h*3)?;let pin=sha(&rgb);if f["rgbSha256"]!=pin{return Err("E_REVISION: original text-region RGB pin".into());}let(dark,light)=local_polarity(&rgb,w,h,c)?;let mut candidates=vec![];let mut masks=Vec::new();let work=q["grant"]["work"].as_u64().unwrap_or(10000);let discovery_limit=usize::try_from((memory/512).min(work.saturating_mul(4))).unwrap_or(usize::MAX);let mut actual_geometry_proposals=0usize;
 for(mask,polarity)in [(&dark,"dark-on-local-ground"),(&light,"light-on-local-ground")]{for(b,orientation)in [(mask.clone(),"upright".to_owned()),(rotate(mask,w,h,true),"rotated-clockwise".to_owned()),(rotate(mask,w,h,false),"rotated-counterclockwise".to_owned())]{
  let(dw,dh)=if orientation=="upright"{(w,h)}else{(h,w)};let mask_id=masks.len();let lines=bands_with_budget(&b,dw,dh,memory.saturating_sub((w*h)as u64*8),c)?;actual_geometry_proposals=actual_geometry_proposals.saturating_add(lines.len());
  for line in lines.into_iter().take(discovery_limit){let cb=line.bounds;let original=match orientation.as_str(){"rotated-clockwise"=>[cb[1],h-cb[2],cb[3],h-cb[0]],"rotated-counterclockwise"=>[w-cb[3],cb[0],w-cb[1],cb[2]],_=>cb};candidates.push((line,original,mask_id));}
  masks.push((b,dw,dh,orientation,polarity));
 }}
 candidates.sort_by(|a,b|b.0.candidate_score.total_cmp(&a.0.candidate_score));let count=actual_geometry_proposals;
 let limit=q["grant"]["sourceGlyphRegionLimit"].as_u64().and_then(|v|usize::try_from(v).ok()).unwrap_or(usize::MAX);
 let mut selected=vec![];let mut glyph_session=source_glyph_sequence::SourceGlyphSequenceSession::default();let mut boxes:Vec<(Rect,String)>=vec![];let mut attempts=Vec::<Value>::new();let mut work_used=0u64;let mut deferred=false;
 for(line,original,mask_id)in candidates{check(c)?;if attempts.len()>=limit{deferred=true;break;}let(pixels_source,dw,_,orientation,polarity)=&masks[mask_id];
  if boxes.iter().any(|(b,o)|o==orientation&&overlap(*b,original)*100>area(*b).min(area(original))*70){continue;}
  let cw=line.bounds[2]-line.bounds[0];let ch=line.bounds[3]-line.bounds[1];let estimated=(line.source_component_count as u64).saturating_mul(128).saturating_add((area(line.bounds)as u64)/64).saturating_add(256);
  if work_used.saturating_add(estimated)>work{deferred=true;break;}
  let pixels=crop(pixels_source,*dw,line.bounds);work_used+=estimated;
  let seq=source_glyph_sequence::recognize_line_with_session(&pixels,cw,ch,false,c,&mut glyph_session)?;
  attempts.push(json!({"actualOriginalTextRegionBounds":original,"actualOriginalRegionOrientationHypothesis":orientation,"actualOriginalCropInkSha256":sha(&pixels),"actualChargedSourceGlyphWork":estimated,"actualNativeSequenceCandidateReturned":seq.is_some()}));
  if let Some(v)=seq{let ev=source_glyph_sequence::evidence(&v)?;boxes.push((original,orientation.clone()));selected.push(json!({"actualOriginalTextRegionBounds":original,"actualOriginalRegionOrientationHypothesis":orientation,"actualLocalForegroundPolarity":polarity,"actualSourceComponentCount":line.source_component_count,"actualSourceRegionInkPixels":line.actual_ink_pixels,"actualMeasuredBaselineConsistency":line.baseline_consistency,"actualOriginalResolutionCropInkSha256":sha(&pixels),"conditionalGlyphSequenceEvidence":ev,"readableTextIdentityEstablished":false}));}
 }

 let adequate=!selected.is_empty()||!attempts.is_empty();pixel_projection(json!({"schema":"asterion.control.original-pixel-oriented-text-region-context/1","originalRasterSha256":pin,"actualOriginalRasterDimensions":[w,h],"actualSourceTextRegionProposals":count,"actualInspectedOriginalTextRegionCount":selected.len(),"actualOriginalTextRegions":selected,"actualSourceGlyphInferenceReuseReceipt":glyph_session.receipt(),"actualNativeSourceGlyphRegionAttempts":attempts,"actualChargedSourceGlyphWork":work_used,"actualSourceGlyphWorkDeferred":deferred,"uninspectedCandidateCount":count.saturating_sub(attempts.len()),"actualAbsenceOfSourceTextNotEstablished":true,"actualSourceLabelsOrTextLayerSupplied":false,"actualLineGeometryNotDocumentMeaningEstablished":true,"externalModelUsed":false}),"reviewed-source-oriented-glyph","image_original_pixel_oriented_glyph_regions",adequate)}
