//! Native complete-raster hierarchical region exploration. The original
//! full image and overlapping native-scale windows produce one common
//! global candidate geometry. No supplied object boxes or labels enter
//! inference; source annotations evaluate localization separately.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
#[derive(Clone,Copy,Debug,Eq,PartialEq,Ord,PartialOrd)]struct Rect(usize,usize,usize,usize);
impl Rect{
 fn area(self)->usize{(self.2-self.0)*(self.3-self.1)}
 fn iou(self,o:Self)->f64{let w=self.2.min(o.2).saturating_sub(self.0.max(o.0));let h=self.3.min(o.3).saturating_sub(self.1.max(o.1));let x=w*h;if x==0{0.}else{x as f64/(self.area()+o.area()-x)as f64}}
 fn normalized(self,w:usize,h:usize)->[f64;4]{[self.0 as f64/w as f64,self.1 as f64/h as f64,self.2 as f64/w as f64,self.3 as f64/h as f64]}
}
#[derive(Clone,Debug)]struct Candidate{rect:Rect,quality:f64,ordinal:usize,scale:usize,tile:Rect,connected:bool}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native hierarchical photographic proposal".into())}else{Ok(())}}
fn positions(full:usize,extent:usize)->Vec<usize>{let end=full-extent;let mut result=(0..=end).step_by((extent/2).max(1)).collect::<BTreeSet<_>>();result.insert(end);result.into_iter().collect()}
fn tiles(width:usize,height:usize)->Vec<(usize,Rect)>{
 let mut out=vec![(0,Rect(0,0,width,height))];let longest=width.max(height);if longest<=96{return out;}
 let mut size=(longest/2).max(96);let mut scale=1usize;
 loop{
  let tw=size.min(width);let th=size.min(height);
  for x in positions(width,tw){for y in positions(height,th){out.push((scale,Rect(x,y,x+tw,y+th)));}}
  if size==96{break;}size=(size/2).max(96);scale+=1;
 }out
}
fn candidates(rgb:&[u8],w:usize,h:usize,limit:usize,weight:f64,memory:u64,c:&AtomicBool)->Result<(Vec<Candidate>,usize,Vec<Value>),String>{
 if w==0||h==0||rgb.len()!=w.checked_mul(h).and_then(|n|n.checked_mul(3)).ok_or("E_RESOURCE: original raster extent overflow")?{return Err("E_VISUAL_INPUT: original full raster extent".into());}
 let tiles=tiles(w,h);let local_limit=(limit/6).max(4);let need=(rgb.len()as u64).saturating_mul(2).saturating_add((tiles.len()as u64).saturating_mul(local_limit.max(limit)as u64).saturating_mul(512)).saturating_add(16<<20);
 let available=memory.checked_sub(need).filter(|v|*v>0).ok_or_else(||format!("E_RESOURCE: native hierarchical source proposals require {need} bytes"))?;
 let mut pool=BTreeMap::<Rect,Candidate>::new();let mut original_global=vec![];
 for &(scale,tile)in &tiles{
  check(c)?;let tile_raster=super::vision::resize_scene_region(rgb,w,h,tile.normalized(w,h),c)?;
  let n=if scale==0{limit}else{local_limit};
  let result=super::vision_proposals::query(&json!({"rgb96":tile_raster,"weights":[weight],"limit":n,"grant":{"memoryBytes":available}}),c)?;
  if scale==0{original_global=result["profiles"][0]["regions"].as_array().ok_or("E_INTEGRITY: original global proposals")?.clone();}
  for(ordinal,row)in result["profiles"][0]["regions"].as_array().ok_or("E_INTEGRITY: native tile candidate positions")?.iter().enumerate(){
   let b:[f64;4]=serde_json::from_value(row["box"].clone()).map_err(|_|"E_VISUAL_INPUT: tile box")?;
   let tw=tile.2-tile.0;let th=tile.3-tile.1;
   let rect=Rect(tile.0+(b[0]*tw as f64).floor()as usize,tile.1+(b[1]*th as f64).floor()as usize,(tile.0+(b[2]*tw as f64).ceil()as usize).min(w),(tile.1+(b[3]*th as f64).ceil()as usize).min(h));
   if rect.0>=rect.2||rect.1>=rect.3{continue;}
   let candidate=Candidate{rect,quality:row["visualBoundaryScore"].as_f64().unwrap_or(0.),ordinal,scale,tile,connected:row["imageConnectedRegionCandidate"]==true};
   let replace=pool.get(&rect).is_none_or(|old|candidate.quality>old.quality||candidate.quality==old.quality&&candidate.ordinal<old.ordinal);
   if replace{pool.insert(rect,candidate);}
  }
 }
 Ok((pool.into_values().collect(),tiles.len(),original_global))
}
fn profiles()->Vec<Value>{let mut out=vec![];for tile in [0.5,1.0,2.0]{for boundary in [0.35,0.7]{for novelty in [1.0,2.0]{out.push(json!({"tileWeight":tile,"boundaryWeight":boundary,"noveltyPower":novelty}));}}}out}
fn rank(pool:&[Candidate],w:usize,h:usize,profile:&Value,limit:usize,c:&AtomicBool)->Result<Vec<Value>,String>{
 let tile_weight=profile["tileWeight"].as_f64().filter(|x|x.is_finite()&&*x>0.).ok_or("E_INPUT: hierarchical tile weight")?;let boundary=profile["boundaryWeight"].as_f64().filter(|x|x.is_finite()&&(0.0..=1.0).contains(x)).ok_or("E_INPUT: hierarchical boundary weight")?;let novelty=profile["noveltyPower"].as_f64().filter(|x|x.is_finite()&&*x>0.).ok_or("E_INPUT: hierarchical novelty exponent")?;
 let full=Rect(0,0,w,h);let first=pool.iter().position(|v|v.rect==full).ok_or("E_INTEGRITY: original whole raster candidate")?;
 let max=pool.iter().map(|x|x.quality).fold(0.,f64::max).max(f64::EPSILON);let mut chosen=vec![false;pool.len()];let mut overlap=vec![0.0f64;pool.len()];let mut result=vec![];let mut at=first;
 for _ in 0..limit.min(pool.len()){
  check(c)?;let current=&pool[at];chosen[at]=true;result.push(json!({"box":current.rect.normalized(w,h),"visualBoundaryScore":current.quality,"imageConnectedRegionCandidate":current.connected,"nativeTileScale":current.scale,"nativeTileBox":current.tile.normalized(w,h),"nativeTileCandidateOrdinal":current.ordinal}));
  let mut best=None::<(usize,f64)>;for(i,v)in pool.iter().enumerate(){if chosen[i]{continue;}overlap[i]=overlap[i].max(current.rect.iou(v.rect));let freshness=(1.-overlap[i]).powf(novelty);let ordinal=1./(v.ordinal as f64+1.);let factor=if v.scale==0{1.}else{tile_weight};let score=factor*freshness*(0.05+boundary*v.quality/max+(1.-boundary)*ordinal);
   if best.is_none_or(|(j,s)|score>s||score==s&&v.rect<pool[j].rect){best=Some((i,score));}}
  let Some((i,_))=best else{break;};at=i;
 }Ok(result)
}
pub fn query(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let rgb:Vec<u8>=serde_json::from_value(q["rgb"].clone()).map_err(|_|"E_VISUAL_INPUT: hierarchical original raster")?;
 let n=|k:&str|q[k].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or(format!("E_VISUAL_INPUT: {k}"));
 let w=n("width")?;let h=n("height")?;let limit=n("regionLimit")?;if limit==0{return Err("E_VISUAL_INPUT: positive region presentation budget".into());}
 let weight=q["proposalWeight"].as_f64().filter(|v|v.is_finite()&&(0.0..=1.).contains(v)).ok_or("E_VISUAL_INPUT: hierarchical original proposal profile")?;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);let held=super::engineering::resident_bytes(q)?.saturating_mul(2);let memory=memory.checked_sub(held).filter(|v|*v>0).ok_or("E_RESOURCE: original full raster input admission")?;
 let (pool,tiles,baseline)=candidates(&rgb,w,h,limit,weight,memory,c)?;
 let requested=q.get("profile").filter(|v|v.is_object()).map_or_else(profiles,|v|vec![v.clone()]);
 let mut rows=vec![];for profile in requested{rows.push(json!({"profile":profile,"regions":rank(&pool,w,h,&profile,limit,c)?}));}
 Ok(json!({"schema":"asterion.control.native-original-hierarchical-proposals/1","originalRasterSha256":asterion_store::persistence::hash(&rgb),"nativeSourceTiles":tiles,"distinctGlobalCandidates":pool.len(),"baselineGlobalRegions":baseline,"profiles":rows,"candidateLabelsSupplied":false,"verifiedNegativeBackgroundEstablished":false,"objectDetectionEstablished":false,"externalModel":false}))
}
pub fn selected(rgb:&[u8],w:usize,h:usize,limit:usize,weight:f64,profile:&Value,memory:u64,c:&AtomicBool)->Result<Vec<Value>,String>{
 if profile["sourceRelativeLocalization"]==true{return super::vision_localization_learning::selected(rgb,w,h,limit,weight,memory,c);}
 let (pool,_,_)=candidates(rgb,w,h,limit,weight,memory,c)?;rank(&pool,w,h,profile,limit,c)
}
/// Select from actual fit and independent original source selection
/// localization outcomes. These counts establish only annotated-target
/// overlap, never negative-background precision.
pub fn select(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let fit=q["fit"].as_array().ok_or("E_INPUT: original fit proposal assessments")?;let selection=q["selection"].as_array().ok_or("E_INPUT: original selection proposal assessments")?;
 let group_ids=|key:&str|->Result<BTreeSet<String>,String>{let rows=q[key].as_array().ok_or("E_INPUT: original localization groups")?;let out=rows.iter().map(|v|v.as_str().ok_or("E_INPUT: source image identity").map(str::to_owned)).collect::<Result<BTreeSet<_>,_>>()?;if out.len()!=rows.len(){return Err("E_REVISION: repeated original source group".into());}Ok(out)};
 let fg=group_ids("fitGroups")?;let sg=group_ids("selectionGroups")?;if !fg.is_disjoint(&sg)||fg.is_empty()||sg.is_empty(){return Err("E_EVIDENCE: original localization fit and selection overlap".into());}
 let expected=profiles();if fit.len()!=expected.len()||selection.len()!=expected.len(){return Err("E_INPUT: complete original hierarchical profile frontier".into());}
 let mut best=None::<(f64,f64,Value)>;
 for profile in expected{check(c)?;let f=fit.iter().find(|r|r["profile"]==profile).ok_or("E_INPUT: missing fit profile")?;let s=selection.iter().find(|r|r["profile"]==profile).ok_or("E_INPUT: missing selection profile")?;
  if f["actualPhotos"].as_u64()!=Some(fg.len()as u64)||s["actualPhotos"].as_u64()!=Some(sg.len()as u64){return Err("E_EVIDENCE: actual original localization photo count differs".into());}
  let recall=s["macroRecallAt48"].as_f64().filter(|v|v.is_finite()&&(0.0..=1.).contains(v)).ok_or("E_INPUT: measured selection macro recall")?;
  let iou=s["meanBestIouAt48"].as_f64().filter(|v|v.is_finite()&&(0.0..=1.).contains(v)).ok_or("E_INPUT: measured selection overlap")?;
  if best.as_ref().is_none_or(|(r,i,_)|recall>*r||recall==*r&&iou>*i){best=Some((recall,iou,profile));}
 }
 let(recall,iou,profile)=best.ok_or("E_EVIDENCE: original localization selection absent")?;Ok(json!({"schema":"asterion.control.native-hierarchical-localization-selection/1","selectedProfile":profile,"selectionMacroRecallAt48":recall,"selectionMeanBestIouAt48":iou,"fitGroupsDisjointFromSelection":true,"originalFitGroups":fg.len(),"originalSelectionGroups":sg.len(),"heldOpened":false,"heldParametersUpdated":false,"verifiedNegativeBackgroundEstablished":false,"candidateActivated":false}))
}
#[cfg(test)]mod tests{use super::*;#[test]fn adaptive_tiles_cover_original_extent(){let t=tiles(384,250);assert_eq!(t[0],(0,Rect(0,0,384,250)));assert!(t.iter().any(|(s,r)|*s==2&&r.2==384&&r.3==250));assert!(t.iter().all(|(_,r)|r.2<=384&&r.3<=250));}}

/// Exact source-generated proposal pool prior to any fitted ranking. An
/// annotation is not an input, and every candidate retains its original tile.
pub fn learning_pool(rgb:&[u8],w:usize,h:usize,limit:usize,weight:f64,memory:u64,c:&AtomicBool)->Result<(Vec<Value>,Vec<Value>,usize),String>{
 let (pool,tiles,_)=candidates(rgb,w,h,limit,weight,memory,c)?;
 let baseline=rank(&pool,w,h,&json!({"tileWeight":0.5,"boundaryWeight":0.35,"noveltyPower":1.0}),limit,c)?;
 let max=pool.iter().map(|x|x.quality).fold(0.,f64::max).max(f64::EPSILON);
 let rows=pool.into_iter().map(|v|json!({"box":v.rect.normalized(w,h),"normalizedBoundary":(v.quality/max).clamp(0.,1.),"connected":v.connected,"scale":v.scale,"ordinal":v.ordinal,"tile":v.tile.normalized(w,h)})).collect();
 Ok((rows,baseline,tiles))
}
