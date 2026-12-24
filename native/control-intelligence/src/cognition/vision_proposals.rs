//! Original raster object-region hypotheses without caller-supplied boxes.
//! Exact multiscale geometry competes with image-derived connected regions,
//! boundary evidence and spatial diversity, never with annotated labels.
//! The returned boxes are proposals, not established objects or scene facts.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
const N:usize=96;
const PIXELS:usize=N*N;
#[derive(Clone,Copy,Debug,Eq,PartialEq,Ord,PartialOrd)]
struct Rect{x0:usize,y0:usize,x1:usize,y1:usize}
impl Rect{
 fn width(self)->usize{self.x1-self.x0}
 fn height(self)->usize{self.y1-self.y0}
 fn area(self)->usize{self.width()*self.height()}
 fn expand(self,pad:usize)->Self{Self{x0:self.x0.saturating_sub(pad),y0:self.y0.saturating_sub(pad),x1:(self.x1+pad).min(N),y1:(self.y1+pad).min(N)}}
 fn shrink(self,pad:usize)->Self{let p=pad.min((self.width().min(self.height())-1)/2);Self{x0:self.x0+p,y0:self.y0+p,x1:self.x1-p,y1:self.y1-p}}
 fn normalized(self)->[f64;4]{[self.x0 as f64/N as f64,self.y0 as f64/N as f64,self.x1 as f64/N as f64,self.y1 as f64/N as f64]}
 fn iou(self,b:Self)->f64{
  let w=self.x1.min(b.x1).saturating_sub(self.x0.max(b.x0));let h=self.y1.min(b.y1).saturating_sub(self.y0.max(b.y0));
  let common=w*h;if common==0{0.}else{common as f64/(self.area()+b.area()-common)as f64}
 }
}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native original raster region proposals".into())}else{Ok(())}}
fn pixels_distance(rgb:&[u8],a:usize,b:usize)->f64{(0..3).map(|k|rgb[a*3+k].abs_diff(rgb[b*3+k])as f64).sum::<f64>()/3.}
fn positions(size:usize)->Vec<usize>{
 let max=N-size;let step=(size/3).max(4);let mut p=(0..=max).step_by(step).collect::<BTreeSet<_>>();
 p.insert(max);p.insert(max/2);p.into_iter().collect()
}
fn grid(c:&AtomicBool)->Result<BTreeSet<Rect>,String>{
 let mut out=BTreeSet::new();
 for w in [12,16,24,32,40,48,64,80,96]{for h in [12,16,24,32,40,48,64,80,96]{
  check(c)?;if w>3*h||h>3*w{continue}
  for x in positions(w){for y in positions(h){out.insert(Rect{x0:x,y0:y,x1:x+w,y1:y+h});}}
 }}Ok(out)
}
struct Union{parent:Vec<usize>,size:Vec<usize>}
impl Union{
 fn new()->Self{Self{parent:(0..PIXELS).collect(),size:vec![1;PIXELS]}}
 fn root(&mut self,mut x:usize)->usize{while self.parent[x]!=x{self.parent[x]=self.parent[self.parent[x]];x=self.parent[x]}x}
 fn join(&mut self,a:usize,b:usize){let mut a=self.root(a);let mut b=self.root(b);if a==b{return}if self.size[a]<self.size[b]{std::mem::swap(&mut a,&mut b)}self.parent[b]=a;self.size[a]+=self.size[b];}
}
fn segments(rgb:&[u8],c:&AtomicBool)->Result<BTreeSet<Rect>,String>{
 let mut result=BTreeSet::new();
 // Independent color-connectivity scales preserve small regions as well as
 // larger homogeneous structures. Components create candidate bounds only.
 for threshold in [12.,24.,40.]{
  let mut graph=Union::new();
  for y in 0..N{check(c)?;for x in 0..N{let p=y*N+x;
   if x+1<N&&pixels_distance(rgb,p,p+1)<=threshold{graph.join(p,p+1);}
   if y+1<N&&pixels_distance(rgb,p,p+N)<=threshold{graph.join(p,p+N);}
  }}
  let mut bounds=BTreeMap::<usize,(Rect,usize)>::new();
  for y in 0..N{check(c)?;for x in 0..N{
   let root=graph.root(y*N+x);let (r,count)=bounds.entry(root).or_insert((Rect{x0:x,y0:y,x1:x+1,y1:y+1},0));
   r.x0=r.x0.min(x);r.y0=r.y0.min(y);r.x1=r.x1.max(x+1);r.y1=r.y1.max(y+1);*count+=1;
  }}
  for (_, (r,n))in bounds{if n>=20&&r.width()>=6&&r.height()>=6&&r.area()>=64&&n*12>=r.area(){
   result.insert(r);result.insert(r.expand((r.width().min(r.height())/10).max(2)));
  }}
 }Ok(result)
}
struct Integral{sum:Vec<f64>}
impl Integral{
 fn from_plane(f:impl Fn(usize,usize)->f64)->Self{
  let stride=N+1;let mut sum=vec![0.;stride*stride];
  for y in 0..N{let mut row=0.;for x in 0..N{row+=f(x,y);sum[(y+1)*stride+x+1]=sum[y*stride+x+1]+row;}}
  Self{sum}
 }
 fn total(&self,r:Rect)->f64{let s=N+1;self.sum[r.y1*s+r.x1]-self.sum[r.y0*s+r.x1]-self.sum[r.y1*s+r.x0]+self.sum[r.y0*s+r.x0]}
}
struct RasterFeatures{color:[Integral;3],edge:Integral}
impl RasterFeatures{
 fn from_rgb(rgb:&[u8])->Self{
  let color=std::array::from_fn(|k|Integral::from_plane(|x,y|rgb[(y*N+x)*3+k]as f64/255.));
  let edge=Integral::from_plane(|x,y|{let p=y*N+x;let mut sum=0.;let mut n=0.;
   for q in [if x>0{Some(p-1)}else{None},if x+1<N{Some(p+1)}else{None},if y>0{Some(p-N)}else{None},if y+1<N{Some(p+N)}else{None}].into_iter().flatten(){sum+=pixels_distance(rgb,p,q)/255.;n+=1.;}sum/n
  });Self{color,edge}
 }
 fn quality(&self,r:Rect)->f64{
  let pad=(r.width().min(r.height())/9).max(1);let outer=r.expand(pad);let core=r.shrink(pad);
  let area=r.area()as f64;let outer_area=(outer.area()-r.area())as f64;let border_area=(r.area()-core.area())as f64;
  let contrast=if outer_area>0.{self.color.iter().map(|p|{let a=p.total(r);(a/area-(p.total(outer)-a)/outer_area).abs()}).sum::<f64>()/3.}else{0.};
  let core_edge=self.edge.total(core)/core.area()as f64;
  let border_edge=if border_area>0.{(self.edge.total(r)-self.edge.total(core))/border_area}else{core_edge};
  let contour=(border_edge-core_edge).max(0.);
  (0.55*contrast+0.30*contour+0.15*border_edge).max(0.)
 }
}
#[derive(Clone,Copy)]struct Candidate{rect:Rect,quality:f64,from_segment:bool}
fn ranked(candidates:&[Candidate],weight:f64,limit:usize,c:&AtomicBool)->Result<Vec<Value>,String>{
 if candidates.is_empty(){return Ok(vec![])}
 let full=Rect{x0:0,y0:0,x1:N,y1:N};let first=candidates.iter().position(|v|v.rect==full).ok_or("E_INVARIANT: whole source raster candidate")?;
 let maximum=candidates.iter().map(|v|v.quality).fold(0.,f64::max).max(f64::EPSILON);
 let mut chosen=vec![false;candidates.len()];let mut overlap=vec![0.0f64;candidates.len()];let mut result=vec![];
 let mut next=first;
 for _ in 0..limit.min(candidates.len()){
  check(c)?;let selected=candidates[next];chosen[next]=true;
  result.push(json!({"box":selected.rect.normalized(),"visualBoundaryScore":selected.quality,"imageConnectedRegionCandidate":selected.from_segment}));
  let mut best=None::<(usize,f64)>;
  for(i,candidate)in candidates.iter().enumerate(){if chosen[i]{continue;}
   overlap[i]=overlap[i].max(candidate.rect.iou(selected.rect));
   let novelty=1.-overlap[i];let scale=(candidate.rect.area()as f64/PIXELS as f64).sqrt();
   // Equal budget comparison: geometry-only diversification versus
   // original-pixel quality balanced by overlap and spatial coverage.
   let uniform=0.45+0.55*scale;
   let visual=0.05+candidate.quality/maximum;
   let utility=novelty*((1.-weight)*uniform+weight*visual);
   if best.is_none_or(|(j,score)|utility>score||(utility==score&&candidate.rect<candidates[j].rect)){best=Some((i,utility));}
  }
  let Some((i,_))=best else{break;};next=i;
 }Ok(result)
}
pub(super) fn query(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let rgb:Vec<u8>=serde_json::from_value(q["rgb96"].clone()).map_err(|_|"E_VISUAL_INPUT: original RGB raster")?;
 if rgb.len()!=PIXELS*3{return Err("E_VISUAL_INPUT: 96x96 original RGB raster required".into())}
 let weights=q["weights"].as_array().filter(|v|!v.is_empty()).ok_or("E_VISUAL_INPUT: region proposal ranking profiles")?.iter().map(|v|v.as_f64().filter(|w|w.is_finite()&&*w>=0.&&*w<=1.).ok_or("E_VISUAL_INPUT: profile weight in [0,1]")).collect::<Result<Vec<_>,_>>()?;
 let limit=q["limit"].as_u64().unwrap_or(128);let limit=usize::try_from(limit).map_err(|_|"E_RESOURCE: visual proposal presentation budget")?;
 if limit==0{return Err("E_VISUAL_INPUT: positive region proposal presentation budget".into())}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let held=super::engineering::resident_bytes(q)?.saturating_mul(2).saturating_add(4<<20);
 if held>memory{return Err(format!("E_RESOURCE: visual raster proposal admission requires {held} bytes"))}
 let grid=grid(c)?;let segmented=segments(&rgb,c)?;let features=RasterFeatures::from_rgb(&rgb);
 let all=grid.union(&segmented).copied().collect::<Vec<_>>();
 let need=held.saturating_add((all.len()as u64).saturating_mul(512)).saturating_add((weights.len()as u64).saturating_mul(limit.min(all.len())as u64).saturating_mul(512));
 if need>memory{return Err(format!("E_RESOURCE: complete visual source proposal ranking requires {need} bytes"))}
 let candidates=all.iter().map(|&r|Candidate{rect:r,quality:features.quality(r),from_segment:segmented.contains(&r)}).collect::<Vec<_>>();
 let geometry=candidates.iter().filter(|r|grid.contains(&r.rect)).copied().collect::<Vec<_>>();
 let mut profiles=vec![];
 for weight in weights{let set=if weight==0.{&geometry}else{&candidates};let regions=ranked(set,weight,limit,c)?;
  profiles.push(json!({"weight":weight,"allCandidateRegionsScored":set.len(),"returnedRegions":regions.len(),"regions":regions}));}
 Ok(json!({"schema":"asterion.control.original-raster-region-proposals/1","state":"ranked","rasterSha256":asterion_store::persistence::hash(&rgb),"allGridCandidates":grid.len(),"allImageCandidates":all.len(),"connectedRegionCandidates":segmented.len(),"profiles":profiles,"suppliedRegionBoxes":false,"objectDetectionEstablished":false,"verifiedSceneTruthEstablished":false,"generalVisualQualified":false,"externalModel":false}))
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn original_pixel_connected_regions_are_proposed_without_supplied_boxes(){
  let c=AtomicBool::new(false);let mut rgb=vec![10;PIXELS*3];
  for y in 21..61{for x in 13..44{let p=(y*N+x)*3;rgb[p]=220;rgb[p+1]=40;rgb[p+2]=20;}}
  let rect=Rect{x0:13,y0:21,x1:44,y1:61};assert!(segments(&rgb,&c).unwrap().contains(&rect));
  let result=query(&json!({"rgb96":rgb,"weights":[0.0,0.5],"limit":24,"grant":{"memoryBytes":32<<20}}),&c).unwrap();
  assert_eq!(result["profiles"].as_array().unwrap().len(),2);assert_eq!(result["profiles"][1]["returnedRegions"],24);assert_eq!(result["objectDetectionEstablished"],false);
 }
}
