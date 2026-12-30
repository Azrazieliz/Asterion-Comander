//! Original page diagram topology from raster strokes and optional original
//! text geometry. This is intentionally a bounded geometric interpreter, not
//! OCR or a guarantee of document semantics. Direction requires arrowhead
//! witnesses; an unarrowed connection never invents dependency or causality.
use serde_json::{json, Value};
#[path="source_terminal_direction.rs"]mod source_terminal_direction;
#[path="source_raster_connector_assignment.rs"]mod source_raster_connector_assignment;
#[path="source_geodesic_connectors.rs"]mod source_geodesic_connectors;
#[path="source_enclosed_anchors.rs"]mod source_enclosed_anchors;
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet,VecDeque},sync::atomic::{AtomicBool,Ordering}};
type R<T>=Result<T,String>;type Rect=[usize;4];
fn hash(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn check(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: original diagram topology".into())}else{Ok(())}}
#[derive(Clone,Copy,Debug)] struct Segment{horizontal:bool,p:usize,a:usize,b:usize,support:usize,thickness:usize}
impl Segment{fn length(self)->usize{self.b-self.a+1}fn endpoints(self)->[[usize;2];2]{if self.horizontal{[[self.a,self.p],[self.b,self.p]]}else{[[self.p,self.a],[self.p,self.b]]}}}
#[derive(Clone)]struct Span{bounds:Rect,text:String,id:usize}
#[derive(Clone)]struct Node{bounds:Rect,lines:Vec<usize>,text:Vec<usize>,score:f32,contour:Option<source_enclosed_anchors::Contour>}
fn parse_hex(s:&str,n:usize)->R<Vec<u8>>{if s.len()!=2*n{return Err("E_INPUT: exact original grayscale raster extent".into());}fn nib(n:u8)->R<u8>{match n{b'0'..=b'9'=>Ok(n-b'0'),b'a'..=b'f'=>Ok(n-b'a'+10),_=>Err("E_INPUT: original raster byte".into())}}s.as_bytes().chunks_exact(2).map(|p|Ok(nib(p[0])?*16+nib(p[1])?)).collect()}
fn nearest(a:usize,b:usize)->usize{a.abs_diff(b)}
fn inside(p:[usize;2],b:Rect)->bool{p[0]>=b[0]&&p[0]<=b[2]&&p[1]>=b[1]&&p[1]<=b[3]}
fn center(b:Rect)->[usize;2]{[(b[0]+b[2])/2,(b[1]+b[3])/2]}
fn overlap(a:Rect,b:Rect)->f32{let i=a[2].min(b[2]).saturating_sub(a[0].max(b[0]))*a[3].min(b[3]).saturating_sub(a[1].max(b[1]));i as f32/(((a[2]-a[0])*(a[3]-a[1])+(b[2]-b[0])*(b[3]-b[1])-i).max(1)as f32)}
fn point_segment_dist(p:[usize;2],s:Segment)->usize{let(a,b)=if s.horizontal{(p[0],p[1])}else{(p[1],p[0])};nearest(b,s.p)+s.a.saturating_sub(a)+a.saturating_sub(s.b)}
fn border_distance(p:[usize;2],b:Rect)->usize{let x=p[0];let y=p[1];if inside(p,b){nearest(x,b[0]).min(nearest(x,b[2])).min(nearest(y,b[1])).min(nearest(y,b[3]))}else{b[0].saturating_sub(x)+x.saturating_sub(b[2])+b[1].saturating_sub(y)+y.saturating_sub(b[3])}}
fn connected(a:Segment,b:Segment,tol:usize)->bool{if a.horizontal==b.horizontal{nearest(a.p,b.p)<=tol&&a.a<=b.b+tol&&b.a<=a.b+tol}else{let(h,v)=if a.horizontal{(a,b)}else{(b,a)};v.p+tol>=h.a&&v.p<=h.b+tol&&h.p+tol>=v.a&&h.p<=v.b+tol}}
struct StrokeRecovery{segments:Vec<Segment>,receipt:Value}
fn source_runs(gray:&[u8],w:usize,h:usize,threshold:u8,horizontal:bool,memory:u64,c:&AtomicBool)->R<StrokeRecovery>{
 let(lines,extent)=if horizontal{(h,w)}else{(w,h)};let minimum=(extent/180).max(8);let pix=|p:usize,a:usize|if horizontal{gray[p*w+a]}else{gray[a*w+p]};
 let cap=(memory/16/(std::mem::size_of::<Segment>()as u64+64)).max(1).min(usize::MAX as u64)as usize;let mut all=Vec::<Segment>::new();let mut active=Vec::<usize>::new();let mut observed=0usize;let mut deferred=0usize;
 for p in 0..lines{if p%24==0{check(c)?;}active.retain(|&i|p<=all[i].p+all[i].thickness+1);let mut i=0;while i<extent{if pix(p,i)>threshold{i+=1;continue;}let a=i;let mut last=a;let mut support=0;let mut gap=0;while i<extent{if pix(p,i)<=threshold{last=i;support+=1;gap=0;}else{gap+=1;if gap>1{break;}}i+=1;}let b=last;if b+1-a<minimum||support*100<(b+1-a)*82{continue;}observed+=1;
 // Keep actual narrow parallel stroke evidence at all source positions.
 // A longest-1024 list drops the shorter edges of dense original diagrams.
 if let Some(j)=active.iter().copied().find(|&j|{let v=all[j];let q=(b.min(v.b)+1).saturating_sub(a.max(v.a));let larger=(b+1-a).max(v.length());q*100>=larger*84&&nearest(a,v.a)<=5&&nearest(b,v.b)<=5}){let v=&mut all[j];v.a=v.a.min(a);v.b=v.b.max(b);v.thickness+=1;v.support+=support;}
 else if all.len()<cap{let j=all.len();all.push(Segment{horizontal,p,a,b,support,thickness:1});active.push(j);}else{deferred+=1;}
 }}
 for s in &mut all{s.p+=s.thickness.saturating_sub(1)/2;}
 // Reject broad solid fills; line topology requires narrow edge strokes.
 // Dynamic source extent admission and original line support, not a fixed
 // top-N original stroke inventory.
 all.retain(|s|s.length()>=minimum&&s.thickness.saturating_mul(3)<s.length());all.sort_by_key(|s|(s.p,s.a,s.b));
 let receipt=json!({"actualOriginalAxisStrokeDirection":if horizontal{"horizontal"}else{"vertical"},"actualOriginalAcceptedPixelRunCount":observed,"actualAdmittedOriginalNarrowStrokeCount":all.len(),"actualResourceDeferredOriginalStrokeCandidates":deferred,"actualOriginalSourceStrokeCandidateMemoryCapacity":cap,"actualOriginalStrokeCoordinateOrderPreserved":true,"unadmittedOriginalStrokesNotNegativeEvidence":true});
 Ok(StrokeRecovery{segments:all,receipt})
}
struct FrameRecovery{nodes:Vec<Node>,receipt:Value}
fn rectangle_nodes(segments:&[Segment],spans:&[Span],w:usize,h:usize,tol:usize,memory:u64,c:&AtomicBool)->R<FrameRecovery>{
 let mut horizontal=BTreeMap::<usize,Vec<(usize,&Segment)>>::new();let mut vertical=BTreeMap::<usize,Vec<(usize,&Segment)>>::new();
 for(i,r)in segments.iter().enumerate(){if r.horizontal{horizontal.entry(r.p).or_default().push((i,r));}else{vertical.entry(r.p).or_default().push((i,r));}}
 let mut nodes=BTreeMap::<Rect,Node>::new();let mut compared=0usize;let mut deferred=0usize;let mut exhausted=false;
 let mut work=(memory/96).min((w as u64).saturating_mul(h as u64).saturating_mul(2)).max(1);
 let cap=(memory/16/512).max(1).min(usize::MAX as u64)as usize;
 'tops:for &(ti,t)in horizontal.values().flatten(){check(c)?;if work==0{exhausted=true;break;}
 let side=|v:&Segment|v.a<=t.p.saturating_add(tol)&&v.b>t.p.saturating_add(10);
 let side_candidates=|x:usize|vertical.range(x.saturating_sub(tol+3)..=x.saturating_add(tol+3)).flat_map(|(_,v)|v.iter().copied()).filter(|(_,v)|side(v)).collect::<Vec<_>>();
 let lefts=side_candidates(t.a);let rights=side_candidates(t.b);
 // Candidate endpoint indexing admits all actual compatible vertical
 // sides, not arbitrary first four or first three matching strokes.
 let mut right_bottom=BTreeMap::<usize,Vec<(usize,&Segment)>>::new();for(ri,r)in rights{right_bottom.entry(r.b).or_default().push((ri,r));}
 for (li,l) in lefts{check(c)?;for &(ri,r)in right_bottom.range(l.b.saturating_sub(tol+5)..=l.b.saturating_add(tol+5)).flat_map(|(_,v)|v.iter()){if work==0{exhausted=true;break 'tops;}work-=1;
 if l.p>=r.p||r.p-l.p<(w/150).max(10){continue;}let bottom=l.b.min(r.b);if bottom<=t.p.saturating_add(10){continue;}
 for &(bi,b)in horizontal.range(bottom.saturating_sub(tol+4)..=bottom.saturating_add(tol+4)).flat_map(|(_,v)|v.iter()){if work==0{exhausted=true;break 'tops;}work-=1;compared+=1;if b.p<=t.p.saturating_add(10)||nearest(b.a,l.p)>tol+4||nearest(b.b,r.p)>tol+4{continue;}
  let bounds=[l.p,t.p,r.p,b.p];let line_quality=[*t,*l,*r,*b].iter().map(|s|s.support as f32/(s.thickness*s.length()).max(1)as f32).sum::<f32>()/4.;
  let old=nodes.get(&bounds);if old.is_some_and(|v|v.score>=line_quality+if v.text.is_empty(){0.}else{0.35}){continue;}
  if old.is_none()&&nodes.len()>=cap{deferred+=1;continue;}let text=spans.iter().filter(|s|inside(center(s.bounds),bounds)&&s.bounds[0]>=bounds[0].saturating_sub(tol)&&s.bounds[2]<=bounds[2]+tol&&s.bounds[1]>=bounds[1].saturating_sub(tol)&&s.bounds[3]<=bounds[3]+tol).map(|s|s.id).collect::<Vec<_>>();
  let score=line_quality+if text.is_empty(){0.}else{0.35};nodes.insert(bounds,Node{bounds,lines:vec![ti,li,ri,bi],text,score,contour:None});
 }
 }}
 }
 // Distinct near-nested frames need not be the same observation. Collapse
 // only actual near-identical pixel projections sharing original stroke
 // support, not the previous broad IoU-based top-160 spatial suppression.
 let mut ranked=nodes.into_values().collect::<Vec<_>>();ranked.sort_by(|a,b|b.score.total_cmp(&a.score));let mut distinct=Vec::<Node>::new();let mut bins=BTreeMap::<(usize,usize),Vec<usize>>::new();let cell=(tol+2).max(2);
 for n in ranked{check(c)?;let key=(n.bounds[0]/cell,n.bounds[1]/cell);let duplicate=(key.0.saturating_sub(1)..=key.0.saturating_add(1)).any(|x|(key.1.saturating_sub(1)..=key.1.saturating_add(1)).any(|y|bins.get(&(x,y)).into_iter().flatten().any(|i|{let a=&distinct[*i];a.bounds.iter().zip(n.bounds).all(|(q,r)|q.abs_diff(r)<=tol)&&overlap(a.bounds,n.bounds)>0.96&&a.lines.iter().filter(|l|n.lines.contains(l)).count()>=2})));
  if duplicate{continue;}bins.entry(key).or_default().push(distinct.len());distinct.push(n);
 }
 let receipt=json!({"actualOriginalIndexedRectangleStrokeCombinationCount":compared,"actualOriginalDistinctMeasuredFrameCount":distinct.len(),"actualResourceDeferredOriginalFrameHypotheses":deferred,"actualFrameCombinationSearchResourceDeferred":exhausted,"actualFrameCandidateMemoryCapacity":cap,"actualFrameGeometryNotPhysicalIdentity":true,"unadmittedOriginalFramesNotNegativeEvidence":true});
 Ok(FrameRecovery{nodes:distinct,receipt})
}
/// Keep the independently measured contour interior and boundary. Existing
/// exact four-stroke frames retain their stronger axis witness. Distinct
/// arbitrary contours do not need fabricated rectangle stroke identities.
// Distinguish multiple measurements of one original stroke boundary from
// distinct nested shapes. A shared text label is never the identity key.
// Each admitted equivalence must reopen substantial support on *all* four
// exact original axis strokes, rather than relying on bounding-box overlap.
fn contour_side_support(contour:&source_enclosed_anchors::Contour,seg:Segment,w:usize)->usize{
 let radius=(seg.thickness+1)/2+1;
 let mut along=BTreeSet::new();
 for &pixel in &contour.boundary{let pixel=pixel as usize;let point=[pixel%w,pixel/w];
  let at=if seg.horizontal{point[0]}else{point[1]};
  if seg.a<=at&&at<=seg.b&&point_segment_dist(point,seg)<=radius{along.insert(at);}
 }
 along.len()
}
fn text_glyph_frame(bounds:Rect,spans:&[Span],tol:usize)->Option<usize>{
 spans.iter().find(|t|{
  let b=t.bounds;
  // A frame whose entire measured geometry is internal to one original
  // literal text run, and whose box does not enclose that run, is a glyph
  // hypothesis, not a separately established graph endpoint.
  bounds[0]>=b[0].saturating_sub(tol)&&bounds[1]>=b[1].saturating_sub(tol)&&
  bounds[2]<=b[2].saturating_add(tol)&&bounds[3]<=b[3].saturating_add(tol)&&
  !(bounds[0]<=b[0]&&bounds[1]<=b[1]&&b[2]<=bounds[2]&&b[3]<=bounds[3])
 }).map(|t|t.id)
}
fn filter_text_glyph_frames(nodes:&mut Vec<Node>,spans:&[Span],tol:usize)->Vec<Value>{
 let mut withheld=vec![];nodes.retain(|n|{
  if n.text.is_empty(){if let Some(id)=text_glyph_frame(n.bounds,spans,tol){
   withheld.push(json!({"originalPixelBounds":n.bounds,"originalTextLineIndex":id,"originalMeasuredStrokeIds":n.lines,"actualTextInternalFrameNotIndependentConnectorEndpoint":true}));
   return false;
  }}true
 });withheld
}
fn append_contour_nodes(gray:&[u8],w:usize,h:usize,threshold:u8,spans:&[Span],segments:&[Segment],tol:usize,nodes:&mut Vec<Node>,memory:u64,c:&AtomicBool)->R<Value>{
 let (mut contours,mut receipt)=source_enclosed_anchors::acquire(gray,w,h,threshold,memory/2,c)?;
 let (thick,thick_receipt)=source_enclosed_anchors::acquire_thick(gray,w,h,threshold,memory/2,c)?;
 receipt["actualIndependentThickForegroundAnchorRecovery"]=thick_receipt;contours.extend(thick);
 let mut admitted=0usize;let mut omitted=0usize;let mut duplicate_observations=vec![];let mut alternative_interior=vec![];
 for contour in contours{check(c)?;let bounds=contour.bounds;
  let text=spans.iter().filter(|s|inside(center(s.bounds),bounds)&&s.bounds[0]>=bounds[0]&&s.bounds[2]<=bounds[2]&&s.bounds[1]>=bounds[1]&&s.bounds[3]<=bounds[3]).map(|s|s.id).collect::<Vec<_>>();
  if text.is_empty(){if let Some(id)=text_glyph_frame(bounds,spans,tol){alternative_interior.push(json!({"originalPixelBounds":bounds,"originalTextLineIndex":id,"actualTextInternalContourNotIndependentConnectorEndpoint":true,"originalBoundaryPin":contour.witness["actualObservedContourPixelAndIntensitySha256"]}));continue;}}
  let mut matches=vec![];let mut adjacent=vec![];
  for (i,n) in nodes.iter().enumerate(){check(c)?;if n.lines.len()!=4{continue;}
   if n.bounds[0]>bounds[2].saturating_add(tol)||bounds[0]>n.bounds[2].saturating_add(tol)||n.bounds[1]>bounds[3].saturating_add(tol)||bounds[1]>n.bounds[3].saturating_add(tol){continue;}
   let support=n.lines.iter().filter_map(|&id|segments.get(id).copied().map(|seg|(id,contour_side_support(&contour,seg,w),seg.length()))).collect::<Vec<_>>();
   let same=overlap(n.bounds,bounds)>0.88&&support.len()==4&&support.iter().all(|(_,observed,length)|observed.saturating_mul(5)>=length.saturating_mul(3));
   if same{matches.push((i,support));continue;}
   let frame_inside=bounds[0]+tol<n.bounds[0]&&bounds[1]+tol<n.bounds[1]&&n.bounds[2]+tol<bounds[2]&&n.bounds[3]+tol<bounds[3];
   if !frame_inside&&support.iter().any(|(_,observed,length)|observed.saturating_mul(4)>=*length){adjacent.push((i,support));}
  }
  if let [(i,support)]=matches.as_slice(){duplicate_observations.push(json!({"actualCanonicalFrameNodeId":i,"originalContourBounds":bounds,"actualOriginalSharedAxisStrokeSupport":support,"actualOriginalContourBoundarySha256":contour.witness["actualObservedContourPixelAndIntensitySha256"],"actualSameMeasuredBoundaryNotTextIdentity":true}));continue;}
  // Enclosed background carved out by multiple separate node boundaries
  // is a possible connector-network interior, not another blocking node.
  // Retain its exact measured provenance as an alternative geometry.
  if text.is_empty()&&adjacent.len()>=2&&contour.witness["schema"]=="asterion.control.original-enclosed-contour-anchor/1"{
   alternative_interior.push(json!({"originalPixelBounds":bounds,"actualDistinctAdjacentOriginalFrameBoundarySupport":adjacent,
    "actualConnectorNetworkInteriorAlternative":true,"actualOriginalContourBoundarySha256":contour.witness["actualObservedContourPixelAndIntensitySha256"],"actualPhysicalNodeNotEstablished":true}));continue;
  }
  // Existing close independent contour projections without exact shared
  // axis support remain distinct observations unless the original pixels
  // themselves establish identical boundary identity.
  if nodes.iter().any(|n|n.contour.as_ref().is_some_and(|prior|prior.witness["actualObservedContourPixelAndIntensitySha256"]==contour.witness["actualObservedContourPixelAndIntensitySha256"]&&n.bounds==bounds)){continue;}
  if nodes.len()as u64>=memory/4096{omitted+=1;continue;}
  let score=contour.score;nodes.push(Node{bounds,lines:vec![],text,score,contour:Some(contour)});admitted+=1;
 }
 receipt["actualAdmittedNonRectangularOrIndependentContourAnchorCount"]=json!(admitted);receipt["actualDeferredContourNodeProjectionCount"]=json!(omitted);
 receipt["actualReconciledOriginalSameBoundaryContourObservations"]=json!(duplicate_observations);receipt["actualRetainedNonEndpointContourAlternatives"]=json!(alternative_interior);
 Ok(receipt)
}
/// Strict independently observed frame containment. Keep only the nearest
/// enclosing frame when every enclosing candidate forms one consistent chain.
/// Geometry alone is not an authored grouping, ownership or physical part.
pub(super) fn original_frame_hierarchy(bounds:&[Rect],tol:usize)->Vec<(usize,usize)>{
 let contains=|a:Rect,b:Rect|a[0]+tol<b[0]&&a[1]+tol<b[1]&&b[2]+tol<a[2]&&b[3]+tol<a[3];
 let area=|b:Rect|(b[2]-b[0]).saturating_mul(b[3]-b[1]);
 let mut rows=Vec::new();for(i,&b)in bounds.iter().enumerate(){let mut candidates=bounds.iter().enumerate().filter(|(j,a)|*j!=i&&contains(**a,b)).map(|(j,&a)|(j,a)).collect::<Vec<_>>();candidates.sort_by_key(|(j,a)|(area(*a),*j));let Some(&(p,pb))=candidates.first()else{continue;};if candidates.iter().skip(1).all(|(_,a)|contains(*a,pb)){rows.push((p,i));}}rows
}
fn frame_hierarchy_receipts(bounds:&[Rect],tol:usize)->Vec<Value>{original_frame_hierarchy(bounds,tol).into_iter().map(|(p,i)|json!({"actualOuterFrameNodeId":p,"actualInnerFrameNodeId":i,"actualOuterFrameBounds":bounds[p],"actualInnerFrameBounds":bounds[i],"actualMinimumMeasuredFrameSeparationPixels":tol+1,"actualNearestConsistentOriginalGeometricParent":true,"actualAuthoredHierarchyOrPhysicalPartNotEstablished":true})).collect()}
/// Exact text-layer spans in a descendant frame do not also become the
/// parent frame's own label. The original source text itself remains intact.
fn remove_nested_text_aliases(nodes:&mut[Node],tol:usize){let bounds=nodes.iter().map(|n|n.bounds).collect::<Vec<_>>();let links=original_frame_hierarchy(&bounds,tol);let mut removed=BTreeMap::<usize,BTreeSet<usize>>::new();for(p,i)in links{removed.entry(p).or_default().extend(nodes[i].text.iter().copied());}for(p,ids)in removed{nodes[p].text.retain(|i|!ids.contains(i));}}
/// Independent actual-pixel terminal shape search. Use the actual shaft
/// endpoint/tangent; allow filled or open wings and competing scales.
fn arrowhead(gray:&[u8],w:usize,h:usize,t:usize,point:[usize;2],s:Segment,threshold:u8)->Option<Value>{
 let es=s.endpoints();if point_segment_dist(point,s)>t{return None;}let first=nearest(point[0],es[0][0])+nearest(point[1],es[0][1])<=nearest(point[0],es[1][0])+nearest(point[1],es[1][1]);let terminal=if first{es[0]}else{es[1]};let sign=if first{-1.}else{1.};let outward=if s.horizontal{[sign,0.]}else{[0.,sign]};source_terminal_direction::observe(gray,w,h,threshold,terminal,outward,s.length(),s.thickness,t)
}
/// Recover original axis-stroke components through coordinate indexing. A
/// resource-deferred inventory never becomes an apparently complete component
/// or negative evidence. Arbitrary curved/diagonal ink is independently
/// interpreted by the geodesic observer below, including when this pass defers.
fn connector_graph(gray:&[u8],w:usize,h:usize,segments:&[Segment],nodes:&[Node],tol:usize,threshold:u8,memory:u64,c:&AtomicBool)->R<(Vec<Value>,Vec<Value>,Value)>{
 let borders=nodes.iter().flat_map(|n|n.lines.iter().copied()).collect::<BTreeSet<_>>();
 let mut work=(memory/32).min((w as u64).saturating_mul(h as u64).saturating_mul(8)).max(1);let mut compared=0u64;let mut connection_count=0u64;
 let mut horizontal=BTreeMap::<usize,Vec<usize>>::new();let mut vertical=BTreeMap::<usize,Vec<usize>>::new();let mut candidates=Vec::new();
 let deferred=|stage:&str,compared:u64,connections:u64,candidates:usize|json!({"schema":"asterion.control.original-indexed-axis-stroke-recovery/1","actualAxisStrokeSearchResourceDeferred":true,"actualDeferredStage":stage,"actualComparedCoordinateCompatibleStrokeOrFrameCandidates":compared,"actualIndexedOriginalStrokeCount":candidates,"actualPartialOriginalStrokeAdjacencyCount":connections,"unexaminedSourceConnectionsNotNegativeEvidence":true,"independentOriginalGeodesicRecoveryStillAvailable":true});
 for (i,s)in segments.iter().enumerate(){if i%32==0{check(c)?;}if borders.contains(&i){continue;}let p=s.endpoints();let mut contained=false;for n in nodes{if work==0{return Ok((vec![],vec![],deferred("frame-exclusion",compared,connection_count,candidates.len())));}work-=1;compared+=1;if inside(p[0],n.bounds)&&inside(p[1],n.bounds){contained=true;break;}}
  if !contained{candidates.push(i);if s.horizontal{horizontal.entry(s.p).or_default().push(i);}else{vertical.entry(s.p).or_default().push(i);}}
 }
 let mut adjacency=BTreeMap::<usize,Vec<usize>>::new();let mut adjacency_bytes=0u64;let adjacency_grant=memory/16;
 for (ordinal,&a)in candidates.iter().enumerate(){if ordinal%32==0{check(c)?;}let s=segments[a];let parallel=if s.horizontal{&horizontal}else{&vertical};let transverse=if s.horizontal{&vertical}else{&horizontal};
  // Parallel lines may overlap at only nearby original row/column coordinates.
  // Transverse incidence is possible only when the other original coordinate
  // lies within this stroke's extent. Every possible pair is examined once.
  let same=parallel.range(s.p.saturating_sub(tol)..=s.p.saturating_add(tol)).flat_map(|(_,v)|v.iter().copied()).filter(|&b|b>a);
  let cross=transverse.range(s.a.saturating_sub(tol)..=s.b.saturating_add(tol)).flat_map(|(_,v)|v.iter().copied()).filter(|&b|b>a);
  for b in same.chain(cross){if work==0{return Ok((vec![],vec![],deferred("coordinate-incidence",compared,connection_count,candidates.len())));}work-=1;compared+=1;if !connected(s,segments[b],tol){continue;}
   let cost=32u64+(if adjacency.contains_key(&a){0}else{128})+(if adjacency.contains_key(&b){0}else{128});if adjacency_bytes.saturating_add(cost)>adjacency_grant{return Ok((vec![],vec![],deferred("adjacency-residency",compared,connection_count,candidates.len())));}adjacency_bytes+=cost;connection_count+=1;adjacency.entry(a).or_default().push(b);adjacency.entry(b).or_default().push(a);
  }
 }
 let mut seen=BTreeSet::new();let mut edges=Vec::new();let mut uncertain=Vec::new();let mut receipt_bytes=0u64;let mut deferred_stage=None;
 'components:for &start in &candidates{check(c)?;if !seen.insert(start){continue;}let mut queue=VecDeque::from([start]);let mut path=vec![];while let Some(i)=queue.pop_front(){path.push(i);for &j in adjacency.get(&i).into_iter().flatten(){if seen.insert(j){queue.push_back(j);}}}
  let mut terminals=BTreeMap::<usize,Vec<(usize,[usize;2])>>::new();let mut terminal_bytes=0u64;for &i in &path{for p in segments[i].endpoints(){for (j,n)in nodes.iter().enumerate(){if work==0{deferred_stage=Some("complete-component-terminal-search");break 'components;}work-=1;compared+=1;if border_distance(p,n.bounds)<=tol+3{terminal_bytes=terminal_bytes.saturating_add(64);if terminal_bytes>memory/16{deferred_stage=Some("complete-component-terminal-residency");break 'components;}terminals.entry(j).or_default().push((i,p));}}}}
  if terminals.len()<2{continue;}let preliminary=(path.len()as u64).saturating_mul(512).saturating_add(terminal_bytes);if receipt_bytes.saturating_add(preliminary)>memory/12{deferred_stage=Some("complete-component-receipt-residency");break;}
  let paths=path.iter().map(|&i|{let s=segments[i];json!({"strokeId":i,"pixelEndpoints":s.endpoints(),"darkSourcePixelSupport":s.support,"sourceStrokeThickness":s.thickness})}).collect::<Vec<_>>();
  if terminals.len()!=2||path.iter().any(|i|adjacency.get(i).map_or(0,Vec::len)>2){let row=json!({"competingTerminalNodeIds":terminals.keys().collect::<Vec<_>>(),"originalStrokeWitnesses":paths,"reason":"branched, crossing or competing terminal connections"});let cost=crate::resource::resident_bytes(&row)?.saturating_mul(2);if receipt_bytes.saturating_add(cost)>memory/12{deferred_stage=Some("ambiguous-component-receipt-residency");break;}receipt_bytes+=cost;uncertain.push(row);continue;}
  let t=terminals.keys().copied().collect::<Vec<_>>();let heads=|j:usize|{let mut all=terminals[&j].iter().filter_map(|&(i,p)|arrowhead(gray,w,h,tol+3,p,segments[i],threshold).map(|mut v|{v["actualOriginalShaftStrokeId"]=json!(i);v})).collect::<Vec<_>>();all.sort_by(|a,b|b["actualLeadingTerminalGeometry"]["conditionalGeometricScore"].as_f64().unwrap_or(0.).total_cmp(&a["actualLeadingTerminalGeometry"]["conditionalGeometricScore"].as_f64().unwrap_or(0.)));let unique=all.first().is_some_and(|a|a["conditionalUniqueMeasuredTerminalArrowShape"]==true&&all.iter().skip(1).all(|b|{let score=a["actualLeadingTerminalGeometry"]["conditionalGeometricScore"].as_f64().unwrap_or(0.)-b["actualLeadingTerminalGeometry"]["conditionalGeometricScore"].as_f64().unwrap_or(0.);let tangent_same=a["actualSourceLocalOutwardTangent"]==b["actualSourceLocalOutwardTangent"];score>0.065||tangent_same}));(if unique{all.first().cloned()}else{None},all)};
  // Arrow alternatives are actual source evidence, not a first-six list.
  // Charge their complete observation before admitting the connection.
  let(a,aa)=heads(t[0]);let(b,bb)=heads(t[1]);let (from,to,state)=match(a.is_some(),b.is_some(),aa.is_empty(),bb.is_empty()){(true,false,_,true)=>(Some(t[1]),Some(t[0]),"toward-first-terminal-shape-evidence"),(false,true,true,_)=>(Some(t[0]),Some(t[1]),"toward-second-terminal-shape-evidence"),(true,true,_,_)=>(None,None,"bidirectional-shape-evidence"),(false,false,true,true)=>(None,None,"no-distinct-terminal-shape-direction-observed"),_=>(None,None,"ambiguous-terminal-shape-direction")};
  let row=json!({"candidateNodeIds":t,"candidateFrom":from,"candidateTo":to,"terminal0ArrowShapeWitness":a,"terminal1ArrowShapeWitness":b,"actualTerminal0CompetingArrowShapeEvidence":aa,"actualTerminal1CompetingArrowShapeEvidence":bb,"actualConditionalTerminalDirection":state,"originalStrokeWitnesses":paths,"directionConditionalOnObservedArrowShape":true,"semanticDependencyOrCausalityEstablished":false});let cost=crate::resource::resident_bytes(&row)?.saturating_mul(2);if receipt_bytes.saturating_add(cost)>memory/12{deferred_stage=Some("directed-component-receipt-residency");break;}receipt_bytes+=cost;edges.push(row);
 }
 if let Some(stage)=deferred_stage{return Ok((edges,uncertain,deferred(stage,compared,connection_count,candidates.len())));}
 let rects=nodes.iter().map(|n|n.bounds).collect::<Vec<_>>();let (recovered,assignment)=source_raster_connector_assignment::analyze(gray,w,h,threshold,tol,&rects,&uncertain,&edges,c)?;for row in recovered{if edges.iter().any(|e|e["candidateFrom"]==row["candidateFrom"]&&e["candidateTo"]==row["candidateTo"]&&!row["candidateFrom"].is_null()||e["candidateNodeIds"]==row["candidateNodeIds"]&&e["actualConditionalTerminalDirection"]=="bidirectional-shape-evidence"){continue;}let cost=crate::resource::resident_bytes(&row)?.saturating_mul(2);if receipt_bytes.saturating_add(cost)>memory/12{return Ok((edges,uncertain,deferred("global-assignment-receipt-residency",compared,connection_count,candidates.len())));}receipt_bytes+=cost;edges.push(row);}
 Ok((edges,uncertain,json!({"schema":"asterion.control.original-indexed-axis-stroke-recovery/1","actualAxisStrokeSearchResourceDeferred":false,"actualComparedCoordinateCompatibleStrokeOrFrameCandidates":compared,"actualOriginalIndexedStrokeCount":candidates.len(),"actualOriginalStrokeAdjacencyCount":connection_count,"actualCompleteAxisComponentRetainedReceiptBytes":receipt_bytes,"actualOriginalGlobalConnectorAssignment":assignment,"unexaminedSourceConnectionsNotNegativeEvidence":true})))
}
fn page(p:&Value,c:&AtomicBool,memory:u64)->R<Value>{let w=p["width"].as_u64().and_then(|v|usize::try_from(v).ok()).unwrap_or(0);let h=p["height"].as_u64().and_then(|v|usize::try_from(v).ok()).unwrap_or(0);if w<48||h<48||w.checked_mul(h).and_then(|n|n.checked_mul(14)).is_none_or(|n|n as u64>memory){return Err("E_RESOURCE: original diagram projection dimensions".into());}let gray=parse_hex(p["gray"].as_str().ok_or("E_INPUT: original page grayscale")?,w*h)?;let pin=hash(&gray);if p["graySha256"]!=pin{return Err("E_REVISION: original diagram raster pin".into());}
 let mut spans=Vec::new();let text=p["textLines"].as_array().ok_or("E_INPUT: original text layer geometry; may be empty")?;if text.len()>8000{return Err("E_RESOURCE: original text geometry".into());}for (id,t)in text.iter().enumerate(){let b:[usize;4]=serde_json::from_value(t["b"].clone()).map_err(|_|"E_INPUT: exact normalized text geometry")?;if b.iter().any(|&v|v>10000)||b[0]>=b[2]||b[1]>=b[3]{return Err("E_INPUT: text span geometry".into());}let s=t["text"].as_str().ok_or("E_INPUT: source text span")?;if s.len()>16384{return Err("E_RESOURCE: source text span".into());}spans.push(Span{bounds:[b[0]*w/10000,b[1]*h/10000,b[2]*w/10000,b[3]*h/10000],text:s.into(),id});}
 let threshold=160;let horizontal=source_runs(&gray,w,h,threshold,true,memory,c)?;let vertical=source_runs(&gray,w,h,threshold,false,memory,c)?;let stroke_receipts=json!([horizontal.receipt,vertical.receipt]);let mut segments=horizontal.segments;segments.extend(vertical.segments);let tol=(w.min(h)/250).clamp(2,7);let framed=rectangle_nodes(&segments,&spans,w,h,tol,memory,c)?;let mut frame_receipt=framed.receipt;let mut nodes=framed.nodes;let withheld=filter_text_glyph_frames(&mut nodes,&spans,tol);frame_receipt["actualTextInternalFrameHypothesesRetainedOutsideEndpoints"]=json!(withheld);let (mut edges,uncertain,assignment)=connector_graph(&gray,w,h,&segments,&nodes,tol,threshold,memory,c)?;let original_rects=nodes.iter().map(|n|n.bounds).collect::<Vec<_>>();let hierarchy=frame_hierarchy_receipts(&original_rects,tol);let contour_receipt=append_contour_nodes(&gray,w,h,threshold,&spans,&segments,tol,&mut nodes,memory,c)?;remove_nested_text_aliases(&mut nodes[..original_rects.len()],tol);let rects=nodes.iter().map(|n|n.bounds).collect::<Vec<_>>();let contours=nodes.iter().map(|n|n.contour.as_ref()).collect::<Vec<_>>();let recovery=source_geodesic_connectors::recover(&gray,w,h,threshold,tol,&rects,&contours,&edges,segments.len(),memory,c)?;edges.extend(recovery.edges);let rows=nodes.iter().enumerate().map(|(i,n)|{let labels=n.text.iter().map(|&j|json!({"originalTextLineIndex":spans[j].id,"exactText":spans[j].text,"originalPixelBounds":spans[j].bounds})).collect::<Vec<_>>();json!({"nodeId":i,"originalPixelBounds":n.bounds,"rasterFrameStrokeIds":n.lines,"actualOriginalClosedContourAnchor":n.contour.as_ref().map(|v|&v.witness),"strokeSupportScore":n.score,"sourceTextLayerLabels":labels,"diagramBoxOrTableCellUnverified":true})}).collect::<Vec<_>>();
 let mut strokes=segments.iter().enumerate().map(|(i,s)|json!({"strokeId":i,"originalPixelEndpoints":s.endpoints(),"darkSourcePixelSupport":s.support,"sourceStrokeThickness":s.thickness})).collect::<Vec<_>>();strokes.extend(recovery.strokes);let mut result=json!({"page":p["page"],"originalRasterSha256":pin,"originalTextGeometrySha256":hash(&serde_json::to_vec(text).map_err(|e|e.to_string())?),"originalExtent":[w,h],"sourceStrokeCandidates":strokes,"actualOriginalAxisStrokeRecovery":stroke_receipts,"actualOriginalIndexedFrameRecovery":frame_receipt,"sourceFramedNodeCandidates":rows,"sourceConnectionHypotheses":edges,"ambiguousConnectionNetworks":uncertain,"actualGlobalSourceConnectorAssignment":assignment,"actualOriginalPixelGeodesicConnectorRecovery":recovery.receipt,"actualMeasuredOriginalNestedFrameHierarchy":hierarchy,"actualIndependentEnclosedContourAnchorRecovery":contour_receipt,"ocrOrSemanticDiagramTruthEstablished":false});result["actualSourceDiagramBranchContext"]=super::source_diagram_branch_context::infer(&result,&gray,w,h,c)?;Ok(result)}
pub fn analyze(q:&Value,c:&AtomicBool)->R<Value>{let d=&q["document"];if d["format"]!="original-pdf-render-and-text-layer-v1"{return Err("E_INPUT: explicit original render and text-layer projection required".into());}let root=d["documentSha256"].as_str().filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("E_REVISION: original document identity")?;let pages=d["pages"].as_array().ok_or("E_INPUT: original pages")?;let total=d["pageCount"].as_u64().unwrap_or(0);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20).min(1<<30);if pages.is_empty()||pages.len()>24{return Err("E_RESOURCE: diagram page scope".into());}let mut seen=BTreeSet::new();let mut result=Vec::new();let mut remaining=memory;for p in pages{check(c)?;let pn=p["page"].as_u64().unwrap_or(0);if pn<1||pn>total||!seen.insert(pn){return Err("E_REVISION: original diagram page number".into());}let estimate=p["gray"].as_str().map_or(0,str::len)as u64*8+2*(1<<20);if estimate>remaining{return Err("E_RESOURCE: original diagram document working grant".into());}let v=page(p,c,remaining)?;remaining=remaining.checked_sub((serde_json::to_vec(&v).map_err(|e|e.to_string())?.len()as u64)*4).ok_or("E_RESOURCE: retained diagram receipts")?;result.push(v);}
 let body=json!({"schema":"asterion.control.original-document-diagram-topology/1","originalDocumentSha256":root,"actualPages":result,"sourceRasterAndTextGeometryOnly":true,"externalModel":false,"physicalOrSemanticGraphTruthEstablished":false,"documentInstructionOrExecutionAuthority":false});let text=serde_json::to_string(&body).map_err(|e|e.to_string())?;let pin=hash(text.as_bytes());let source=format!("reviewed-document-diagram:{pin}");let fact=json!({"id":format!("{source}:topology:fact"),"atom":{"predicate":"image_original_document_diagram_topology","arguments":[source,body],"negative":false},"epistemic":"hypothesis","sources":[source]});let projection=json!({"sourceRoot":source,"sourceRevision":pin,"sourceSha256":pin,"kind":"local-image-measurement","text":text,"facts":[fact]});let mut output=body;output["reviewedSourceProjection"]=projection;Ok(output)}

/// Validate the complete retained source topology by actual occurrence IDs
/// and original coordinates. This is shared by raw-image and PDF admission;
/// changing the number of source strokes/nodes is not an integrity failure.
/// No receipt is allowed to reference a nonexistent or differently measured
/// stroke, or assign a directed endpoint outside its observed terminal pair.
pub fn valid_source_diagram_stroke_references(g:&Value)->bool{
 let Ok([w,h])=serde_json::from_value::<[u64;2]>(g["originalExtent"].clone())else{return false;};if w==0||h==0{return false;}
 let Some(strokes)=g["sourceStrokeCandidates"].as_array()else{return false;};let Some(nodes)=g["sourceFramedNodeCandidates"].as_array()else{return false;};
 let valid_endpoints=|v:&Value|serde_json::from_value::<[[u64;2];2]>(v.clone()).is_ok_and(|e|e[0]!=e[1]&&e.iter().all(|p|p[0]<w&&p[1]<h));
 for (i,s)in strokes.iter().enumerate(){if s["strokeId"].as_u64()!=Some(i as u64)||!valid_endpoints(&s["originalPixelEndpoints"])||s["darkSourcePixelSupport"].as_u64().is_none_or(|n|n==0)||s["sourceStrokeThickness"].as_u64().is_none_or(|n|n==0){return false;}}
 for (i,n)in nodes.iter().enumerate(){let Ok([l,t,r,b])=serde_json::from_value::<[u64;4]>(n["originalPixelBounds"].clone())else{return false;};if n["nodeId"].as_u64()!=Some(i as u64)||l>=r||t>=b||r>=w||b>=h||n["diagramBoxOrTableCellUnverified"]!=true{return false;}
  let Some(ids)=n["rasterFrameStrokeIds"].as_array()else{return false;};if ids.len()==4{let mut seen=BTreeSet::new();for id in ids{let Some(id)=id.as_u64().and_then(|v|usize::try_from(v).ok())else{return false;};if id>=strokes.len()||!seen.insert(id){return false;}}}else if !valid_source_contour_anchor(n,w as usize,h as usize){return false;}
 }
 let witness_ok=|v:&Value|{let Some(id)=v["strokeId"].as_u64().and_then(|x|usize::try_from(x).ok())else{return false;};let Some(s)=strokes.get(id)else{return false;};let e=v.get("pixelEndpoints").or_else(||v.get("originalPixelEndpoints"));e.is_some_and(|e|e==&s["originalPixelEndpoints"]&&valid_endpoints(e))&&v.get("sourceStrokeThickness").is_none_or(|x|x==&s["sourceStrokeThickness"])&&v.get("darkSourcePixelSupport").is_none_or(|x|x==&s["darkSourcePixelSupport"])};
 let terminal_set=|v:&Value,minimum:usize|v.as_array().is_some_and(|ids|ids.len()>=minimum&&ids.iter().all(|i|i.as_u64().is_some_and(|id|id<nodes.len()as u64))&&ids.iter().filter_map(Value::as_u64).collect::<BTreeSet<_>>().len()==ids.len());
 let Some(edges)=g["sourceConnectionHypotheses"].as_array()else{return false;};for e in edges{let pair=&e["candidateNodeIds"];if !terminal_set(pair,2)||pair.as_array().is_none_or(|x|x.len()!=2)||e["semanticDependencyOrCausalityEstablished"]!=false||e["directionConditionalOnObservedArrowShape"]!=true||e["originalStrokeWitnesses"].as_array().is_none_or(|ss|ss.is_empty()||!ss.iter().all(&witness_ok)){return false;}
  match (e["candidateFrom"].as_u64(),e["candidateTo"].as_u64()){
    (Some(from),Some(to))=>{if from==to||!pair.as_array().is_some_and(|v|v.contains(&json!(from))&&v.contains(&json!(to))){return false;}let target=if pair[0]==to{&e["terminal0ArrowShapeWitness"]}else{&e["terminal1ArrowShapeWitness"]};let other=if pair[0]==to{&e["terminal1ArrowShapeWitness"]}else{&e["terminal0ArrowShapeWitness"]};if target["conditionalUniqueMeasuredTerminalArrowShape"]!=true||!other.is_null(){return false;}},
    (None,None)=>{if !e["candidateFrom"].is_null()||!e["candidateTo"].is_null(){return false;}},_=>return false
  }
 }
 if let Some(networks)=g["ambiguousConnectionNetworks"].as_array(){for n in networks{if !terminal_set(&n["competingTerminalNodeIds"],2)||n["originalStrokeWitnesses"].as_array().is_none_or(|ss|ss.is_empty()||!ss.iter().all(&witness_ok)){return false;}}}else{return false;}
 true
}

/// Revalidate shape source receipts at every native scene admission. This
/// checks actual original run extents/counts and distinct proof identity,
/// not a user-provided rectangle or invented line ID.
pub fn valid_source_contour_anchor(n:&Value,w:usize,h:usize)->bool{let v=&n["actualOriginalClosedContourAnchor"];let enclosed=v["schema"]=="asterion.control.original-enclosed-contour-anchor/1"&&v["actualOriginalFourConnectedInteriorEnclosed"]==true;let thick=v["schema"]=="asterion.control.original-thick-foreground-anchor/1"&&v["actualThicknessPartitionNotExactAuthoredContour"]==true&&v["actualOriginalThickCorePixelCount"].as_u64().is_some_and(|x|x>0)&&v["actualThickOriginalCoreMinimumManhattanDistancePixels"].as_u64().is_some_and(|x|x>0);if !enclosed&&!thick||v["actualSourceRasterExtent"]!=json!([w,h])||v["actualOriginalPixelBounds"]!=n["originalPixelBounds"]||v["actualOriginalDarkBoundaryObserved"]!=true||v["actualPhysicalShapeOrAuthoredNodeEstablished"]!=false||n["rasterFrameStrokeIds"].as_array().is_none_or(|r|!r.is_empty()){return false;}let pin=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));let inner_pin=if enclosed{&v["actualEnclosedInteriorPixelAndIntensitySha256"]}else{&v["actualOriginalThickAnchorRegionPixelAndIntensitySha256"]};if !pin(inner_pin)||!pin(&v["actualObservedContourPixelAndIntensitySha256"]){return false;}let bounds=serde_json::from_value::<Rect>(n["originalPixelBounds"].clone());let Ok(b)=bounds else{return false;};if b[0]>=b[2]||b[1]>=b[3]||b[2]>=w||b[3]>=h{return false;}
 let run_count=|field:&str|->Option<u64>{let mut total=0u64;let mut prev=None;for row in v[field].as_array()?{let r:[usize;3]=serde_json::from_value(row.clone()).ok()?;if r[0]<b[1]||r[0]>b[3]||r[1]<b[0]||r[2]>b[2]||r[1]>r[2]||prev.is_some_and(|p:[usize;3]|r[0]<p[0]||r[0]==p[0]&&r[1]<=p[2]){return None;}prev=Some(r);total=total.checked_add((r[2]-r[1]+1)as u64)?;}Some(total)};
 run_count("actualOriginalAnchorInteriorRowRuns").is_some_and(|v0|v0>0&&v[if enclosed{"actualEnclosedInteriorPixelCount"}else{"actualOriginalThickAnchorRegionPixelCount"}].as_u64()==Some(v0))&&run_count("actualObservedContourBoundaryRowRuns").is_some_and(|v0|v0>0&&v["actualObservedContourBoundaryPixelCount"].as_u64()==Some(v0))}

/// Shared framed-node/connector geometry for an original still-image grayscale
/// projection. Unlike the document adapter, no PDF or original text layer is
/// asserted. Threshold and polarity are derived from that actual source by the
/// caller; all returned arrow directions remain conditional geometry.
pub fn observe_source_raster_geometry(gray:&[u8],w:usize,h:usize,threshold:u8,memory:u64,c:&AtomicBool)->R<Value>{
 if w<48||h<48||w.checked_mul(h)!=Some(gray.len())||w.checked_mul(h).and_then(|n|n.checked_mul(14)).is_none_or(|n|n as u64>memory){return Err("E_RESOURCE: original source diagram raster geometry".into());}
 let horizontal=source_runs(gray,w,h,threshold,true,memory,c)?;let vertical=source_runs(gray,w,h,threshold,false,memory,c)?;let stroke_receipts=json!([horizontal.receipt,vertical.receipt]);let mut segments=horizontal.segments;segments.extend(vertical.segments);let tol=(w.min(h)/250).clamp(2,7);let framed=rectangle_nodes(&segments,&[],w,h,tol,memory,c)?;let frame_receipt=framed.receipt;let mut nodes=framed.nodes;let(mut edges,uncertain,assignment)=connector_graph(gray,w,h,&segments,&nodes,tol,threshold,memory,c)?;let original_rects=nodes.iter().map(|n|n.bounds).collect::<Vec<_>>();let hierarchy=frame_hierarchy_receipts(&original_rects,tol);let contour_receipt=append_contour_nodes(gray,w,h,threshold,&[],&segments,tol,&mut nodes,memory,c)?;let rects=nodes.iter().map(|n|n.bounds).collect::<Vec<_>>();let contours=nodes.iter().map(|n|n.contour.as_ref()).collect::<Vec<_>>();let recovery=source_geodesic_connectors::recover(gray,w,h,threshold,tol,&rects,&contours,&edges,segments.len(),memory,c)?;edges.extend(recovery.edges);let mut strokes=segments.iter().enumerate().map(|(i,s)|json!({"strokeId":i,"originalPixelEndpoints":s.endpoints(),"darkSourcePixelSupport":s.support,"sourceStrokeThickness":s.thickness})).collect::<Vec<_>>();strokes.extend(recovery.strokes);
 let rows=nodes.iter().enumerate().map(|(i,n)|json!({"nodeId":i,"originalPixelBounds":n.bounds,"rasterFrameStrokeIds":n.lines,"actualOriginalClosedContourAnchor":n.contour.as_ref().map(|v|&v.witness),"strokeSupportScore":n.score,"diagramBoxOrTableCellUnverified":true})).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.original-image-raster-diagram-geometry/1","actualDerivedGrayscaleSha256":hash(gray),"originalExtent":[w,h],"actualSourceStrokeThreshold":threshold,"actualOriginalStrokeCandidateCount":strokes.len(),"sourceStrokeCandidates":strokes,"actualOriginalAxisStrokeRecovery":stroke_receipts,"actualOriginalIndexedFrameRecovery":frame_receipt,"sourceFramedNodeCandidates":rows,"sourceConnectionHypotheses":edges,"ambiguousConnectionNetworks":uncertain,"actualGlobalSourceConnectorAssignment":assignment,"actualOriginalPixelGeodesicConnectorRecovery":recovery.receipt,"actualMeasuredOriginalNestedFrameHierarchy":hierarchy,"actualIndependentEnclosedContourAnchorRecovery":contour_receipt,"actualOriginalTextLayerSupplied":false,"ocrOrSemanticDiagramTruthEstablished":false}))
}
