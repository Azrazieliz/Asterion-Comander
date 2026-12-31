//! Source-native temporal raster reasoning. Separate globally consistent
//! image translation from localized changed pixels and distinctive local
//! patch-motion hypotheses. Original frame identities remain explicit;
//! neither shared physical identity nor human intent is asserted.
use serde_json::{json,Value};use std::{collections::{BTreeSet,VecDeque},sync::atomic::{AtomicBool,Ordering}};
use super::engineering::resident_bytes;
#[path="vision_temporal_sequence.rs"] mod sequence;
#[path="vision_recording_stream.rs"] mod compact;
#[path="vision_raster_transform.rs"] mod raster_transform;
use raster_transform::{Transform,Correspondence};
pub fn stream_compact(q:&Value,c:&AtomicBool)->Result<Value,String>{compact::analyze(q,c)}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native temporal visual reasoning".into())}else{Ok(())}}
struct Frame{hash:String,w:usize,h:usize,rgb:Vec<[f64;3]>,lum:Vec<f64>,grad:Vec<[f64;2]>}
fn read(v:&Value,c:&AtomicBool)->Result<Frame,String>{
 let w=v["width"].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v>0).ok_or("E_VISUAL_INPUT: frame width")?;let h=v["height"].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v>0).ok_or("E_VISUAL_INPUT: frame height")?;
 let raw:Vec<u8>=serde_json::from_value(v["rgb"].clone()).map_err(|_|"E_VISUAL_INPUT: original temporal RGB")?;if w.checked_mul(h).and_then(|n|n.checked_mul(3))!=Some(raw.len()){return Err("E_VISUAL_INPUT: temporal frame extent".into());}
 let hash=asterion_store::persistence::hash(&raw);let factor=(112.0/w.max(h)as f64).min(1.);let gw=((w as f64*factor).round()as usize).max(1);let gh=((h as f64*factor).round()as usize).max(1);
 if gw<24||gh<24{return Err("E_VISUAL_INPUT: temporal aspect/extent too small".into());}
 let mut rgb=vec![[0.;3];gw*gh];for y in 0..gh{check(c)?;let t=y*h/gh;let b=((y+1)*h/gh).max(t+1).min(h);for x in 0..gw{let l=x*w/gw;let r=((x+1)*w/gw).max(l+1).min(w);let mut sum=[0.;3];let n=(b-t)*(r-l);for sy in t..b{for sx in l..r{for k in 0..3{sum[k]+=raw[(sy*w+sx)*3+k]as f64;}}}rgb[y*gw+x]=sum.map(|v|v/n as f64);}}
 let lum=rgb.iter().map(|x|0.299*x[0]+0.587*x[1]+0.114*x[2]).collect::<Vec<_>>();let mut grad=vec![[0.;2];gw*gh];
 for y in 1..gh-1{for x in 1..gw-1{let i=y*gw+x;grad[i]=[(lum[i+1]-lum[i-1])*0.5,(lum[i+gw]-lum[i-gw])*0.5];}}
 Ok(Frame{hash,w:gw,h:gh,rgb,lum,grad})
}
#[derive(Clone,Copy)]struct Patch{x:i32,y:i32,dx:i32,dy:i32,cost:f64,margin:f64,texture:f64}
fn median(mut v:Vec<f64>)->f64{if v.is_empty(){return 0.;}v.sort_by(f64::total_cmp);v[v.len()/2]}
fn idx(f:&Frame,x:i32,y:i32)->usize{y as usize*f.w+x as usize}
fn patch_cost(a:&Frame,b:&Frame,x:i32,y:i32,dx:i32,dy:i32)->f64{
 let mut delta=0.;let mut grad=0.;let mut count=0.;let mut lumas=[0.;25];let mut k=0usize;for oy in (-4..=4).step_by(2){for ox in (-4..=4).step_by(2){let i=idx(a,x+ox,y+oy);let j=idx(b,x+ox+dx,y+oy+dy);let d=a.lum[i]-b.lum[j];lumas[k]=d;k+=1;delta+=d;grad+=(a.grad[i][0]-b.grad[j][0]).abs()+(a.grad[i][1]-b.grad[j][1]).abs();count+=1.;}}
 let center=delta/count;let norm=lumas[..k].iter().map(|v|(v-center).abs()).sum::<f64>()/count;norm+0.65*grad/count
}
fn match_patches(a:&Frame,b:&Frame,radius:i32,work:&mut u64,max:u64,c:&AtomicBool)->Result<(Vec<Patch>,usize,bool),String>{
 let mut out=vec![];let mut ambiguous=0;let mut exhausted=false;let r=radius;
 'outer:for y in (5..a.h as i32-5).step_by(7){for x in (5..a.w as i32-5).step_by(7){check(c)?;
  let mut texture=0.;for oy in -4..=4{for ox in -4..=4{let g=a.grad[idx(a,x+ox,y+oy)];texture+=g[0].abs()+g[1].abs();}}texture/=81.;if texture<6.{continue;}
  let mut ranks=vec![];for dy in -r..=r{let sy=y+dy;if sy<5||sy>=b.h as i32-5{continue;}for dx in -r..=r{let sx=x+dx;if sx<5||sx>=b.w as i32-5{continue;}if *work>=max{exhausted=true;break 'outer;}*work+=1;ranks.push((patch_cost(a,b,x,y,dx,dy),dx,dy));}}
  ranks.sort_by(|a,b|a.0.total_cmp(&b.0).then((a.1.abs()+a.2.abs()).cmp(&(b.1.abs()+b.2.abs()))));let Some(&(cost,dx,dy))=ranks.first()else{continue;};
  let next=ranks.iter().find(|(_,xx,yy)|(xx-dx).abs()+(yy-dy).abs()>=3).map(|p|p.0).unwrap_or(cost);
  let margin=next-cost;if margin<1.6||cost>32.{ambiguous+=1;continue;}out.push(Patch{x,y,dx,dy,cost,margin,texture});
 }}
 Ok((out,ambiguous,exhausted))
}
fn norm_box(l:i32,t:i32,r:i32,b:i32,w:usize,h:usize)->[f64;4]{[(l as f64/w as f64).clamp(0.,1.),(t as f64/h as f64).clamp(0.,1.),(r as f64/w as f64).clamp(0.,1.),(b as f64/h as f64).clamp(0.,1.)]}
fn patch_global(matches:&[Patch])->Option<(i32,i32,usize)>{if matches.len()<4{return None;}let mut best=None;for p in matches{let group=matches.iter().filter(|q|(p.dx-q.dx).abs()<=1&&(p.dy-q.dy).abs()<=1).collect::<Vec<_>>();if best.is_none_or(|(_,_,n)|group.len()>n){let dx=median(group.iter().map(|q|q.dx as f64).collect()).round()as i32;let dy=median(group.iter().map(|q|q.dy as f64).collect()).round()as i32;best=Some((dx,dy,group.len()));}}
 best.filter(|(_,_,n)|*n>=4&&*n*100>=matches.len()*58)
}
fn components(a:&Frame,b:&Frame,transform:&Transform,c:&AtomicBool)->Result<(Vec<Value>,u64,u64,u64,f64,f64),String>{
 let mut residual=vec![None;a.w*a.h];let mut values=vec![];let mut overlap=0u64;for y in 0..a.h as i32{check(c)?;for x in 0..a.w as i32{let(sx,sy)=transform.target(x as f64,y as f64);if sx<0.||sy<0.||sx>(b.w-1)as f64||sy>(b.h-1)as f64{continue;}let i=idx(a,x,y);let x0=sx.floor()as usize;let y0=sy.floor()as usize;let x1=(x0+1).min(b.w-1);let y1=(y0+1).min(b.h-1);let fx=sx-x0 as f64;let fy=sy-y0 as f64;let d=(0..3).map(|k|{let actual=(b.rgb[y0*b.w+x0][k]*(1.-fx)+b.rgb[y0*b.w+x1][k]*fx)*(1.-fy)+(b.rgb[y1*b.w+x0][k]*(1.-fx)+b.rgb[y1*b.w+x1][k]*fx)*fy;(a.rgb[i][k]-actual).abs()}).sum::<f64>()/3.;values.push(d);residual[i]=Some(d);overlap+=1;}}
 let mid=median(values.clone());let mad=median(values.iter().map(|x|(x-mid).abs()).collect());let threshold=(mid+mad*5.0).max(18.);let mut marked=residual.iter().map(|d|d.is_some_and(|d|d>threshold)).collect::<Vec<_>>();let changed=marked.iter().filter(|v|**v).count()as u64;let mut comps=vec![];let mut omitted=0u64;
 for i in 0..marked.len(){check(c)?;if !marked[i]{continue;}marked[i]=false;let mut q=VecDeque::from([i]);let mut left=(i%a.w)as i32;let mut right=left+1;let mut top=(i/a.w)as i32;let mut bottom=top+1;let mut count=0usize;let mut total=0.;
  while let Some(p)=q.pop_front(){let x=(p%a.w)as i32;let y=(p/a.w)as i32;left=left.min(x);right=right.max(x+1);top=top.min(y);bottom=bottom.max(y+1);count+=1;total+=residual[p].unwrap_or(0.);for oy in -1..=1{for ox in -1..=1{let xx=x+ox;let yy=y+oy;if xx<0||yy<0||xx>=a.w as i32||yy>=a.h as i32{continue;}let j=idx(a,xx,yy);if marked[j]{marked[j]=false;q.push_back(j);}}}}
  if count<3{omitted+=count as u64;continue;}comps.push(json!({"beforeAlignedBounds":norm_box(left,top,right,bottom,a.w,a.h),"afterAlignedBounds":transform.after_bounds(left,top,right,bottom),"changedGridCells":count,"meanOriginalRgbDifference":total/count as f64,"relationshipExistsEstablished":false}));
 }
 comps.sort_by_key(|x|std::cmp::Reverse(x["changedGridCells"].as_u64().unwrap_or(0)));Ok((comps,changed,overlap,omitted,threshold,mid))
}
/// Re-observe changed source regions at denser spatial support after the
/// independent coarse global alignment. Small moving regions can otherwise
/// fall between sparse patch anchors. No target identity, expected direction,
/// target position or learned motion labels are supplied.
fn refine_local_patches(a:&Frame,b:&Frame,components:&[Value],coarse:&[Patch],global:&Transform,radius:i32,work:&mut u64,max:u64,c:&AtomicBool)->Result<(Vec<Patch>,bool),String>{
 let mut centers=BTreeSet::new();let extent=(a.w as f64,a.h as f64);
 for region in components{let v=region["beforeAlignedBounds"].as_array().ok_or("E_EVIDENCE: residual bounds")?;
  let Some(l)=v[0].as_f64()else{continue};let Some(t)=v[1].as_f64()else{continue};let Some(r)=v[2].as_f64()else{continue};let Some(bot)=v[3].as_f64()else{continue};
  let l=((l*extent.0).floor()as i32-2).max(5);let t=((t*extent.1).floor()as i32-2).max(5);
  let r=((r*extent.0).ceil()as i32+2).min(a.w as i32-5);let bot=((bot*extent.1).ceil()as i32+2).min(a.h as i32-5);
  for y in (t..bot).step_by(3){for x in (l..r).step_by(3){if !coarse.iter().any(|p|(p.x-x).abs()+(p.y-y).abs()<=2){centers.insert((x,y));}}}
 }
 let mut out=vec![];
 for(x,y)in centers{check(c)?;let mut texture=0.;for oy in -4..=4{for ox in -4..=4{let g=a.grad[idx(a,x+ox,y+oy)];texture+=g[0].abs()+g[1].abs();}}texture/=81.;if texture<4.5{continue;}
  let(gdx,gdy)=global.offset(x as f64,y as f64);let global=(gdx.round()as i32,gdy.round()as i32);let gx=x+global.0;let gy=y+global.1;if gx<5||gy<5||gx>=b.w as i32-5||gy>=b.h as i32-5{continue;}
  if *work>=max{return Ok((out,true));}*work+=1;let baseline=patch_cost(a,b,x,y,global.0,global.1);
  let mut ranks=vec![];for dy in -radius..=radius{let sy=y+dy;if sy<5||sy>=b.h as i32-5{continue;}for dx in -radius..=radius{let sx=x+dx;if sx<5||sx>=b.w as i32-5{continue;}if *work>=max{return Ok((out,true));}*work+=1;ranks.push((patch_cost(a,b,x,y,dx,dy),dx,dy));}}
  ranks.sort_by(|a,b|a.0.total_cmp(&b.0).then((a.1.abs()+a.2.abs()).cmp(&(b.1.abs()+b.2.abs()))));
  let Some(&(cost,dx,dy))=ranks.first()else{continue;};let next=ranks.iter().find(|(_,xx,yy)|(xx-dx).abs()+(yy-dy).abs()>=3).map(|p|p.0).unwrap_or(cost);
  let margin=next-cost;if margin<1.6||cost>32.||baseline-cost<2.5||(dx-global.0).abs()+(dy-global.1).abs()<3{continue;}
  out.push(Patch{x,y,dx,dy,cost,margin,texture});
 }
 Ok((out,false))
}
fn local_tracks(a:&Frame,b:&Frame,matches:&[Patch],global:&Transform,c:&AtomicBool)->Result<Vec<Value>,String>{let mut used=BTreeSet::new();let mut out=vec![];
 let residual=|p:&Patch|{let(dx,dy)=global.offset(p.x as f64,p.y as f64);(p.dx as f64-dx,p.dy as f64-dy)};
 for(i,p)in matches.iter().enumerate(){check(c)?;let(rx,ry)=residual(p);if used.contains(&i)||rx.abs()+ry.abs()<3.{continue;}let mut q=VecDeque::from([i]);let mut group=vec![];used.insert(i);
 while let Some(k)=q.pop_front(){let v=matches[k];group.push(v);for(j,u)in matches.iter().enumerate(){if used.contains(&j)||((u.x-v.x).abs()+(u.y-v.y).abs())>20||{let(a,b)=residual(u);let(c,d)=residual(&v);(a-c).abs()>1.5||(b-d).abs()>1.5}{continue;}used.insert(j);q.push_back(j);}}
 if group.len()<2||!group.iter().any(|p|group.iter().any(|q|(p.x-q.x).abs()+(p.y-q.y).abs()>=5)){continue;}let dx=median(group.iter().map(|p|residual(p).0).collect());let dy=median(group.iter().map(|p|residual(p).1).collect());let l=group.iter().map(|p|p.x-4).min().unwrap();let t=group.iter().map(|p|p.y-4).min().unwrap();let r=group.iter().map(|p|p.x+5).max().unwrap();let bot=group.iter().map(|p|p.y+5).max().unwrap();
 out.push(json!({"beforeCandidateBounds":norm_box(l,t,r,bot,a.w,a.h),"afterCandidateBounds":norm_box(group.iter().map(|p|p.x+p.dx-4).min().unwrap(),group.iter().map(|p|p.y+p.dy-4).min().unwrap(),group.iter().map(|p|p.x+p.dx+5).max().unwrap(),group.iter().map(|p|p.y+p.dy+5).max().unwrap(),b.w,b.h),"normalizedResidualMovement":[dx/a.w as f64,dy/a.h as f64],"actualDistinctivePatchCount":group.len(),"actualPatchEvidence":group.iter().map(|p|json!({"beforeCenter":[p.x,p.y],"afterCenter":[p.x+p.dx,p.y+p.dy],"observedAppearanceDifference":p.cost,"runnerUpMargin":p.margin,"sourceTexture":p.texture})).collect::<Vec<_>>(),"physicalObjectIdentityEstablished":false}));
 }
 Ok(out)
}
pub fn query(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);if resident_bytes(q)?.saturating_mul(2)>memory{return Err("E_RESOURCE: original temporal raster extent".into());}
 let rows=q["frames"].as_array().filter(|v|v.len()>=2&&v.len()<=8).ok_or("E_VISUAL_INPUT: two to eight explicitly ordered original frames")?;let radius=q["grant"]["patchSearchRadius"].as_u64().unwrap_or(12).clamp(3,18)as i32;let max=q["grant"]["patchComparisons"].as_u64().unwrap_or(600000).clamp(1000,3_000_000);let mut work=0u64;
 let frames=rows.iter().map(|v|read(v,c)).collect::<Result<Vec<_>,_>>()?;if frames.windows(2).any(|p|p[0].w!=p[1].w||p[0].h!=p[1].h){return Err("E_VISUAL_INPUT: common normalized frame extent required".into());}
 let mut results=vec![];let mut complete=true;for(i,p)in frames.windows(2).enumerate(){check(c)?;let(a,b)=(&p[0],&p[1]);if a.hash==b.hash{results.push(json!({"firstOrdinal":i,"secondOrdinal":i+1,"firstRasterSha256":a.hash,"secondRasterSha256":b.hash,"normalizedGridExtent":[a.w,a.h],"globalAlignmentEstablished":false,"globalRasterTranslationGrid":[0,0],"globalRasterAlignment":Value::Null,"translationSupportPatches":0,"distinctiveMatchedPatchCount":0,"ambiguousMatchedPatchCount":0,"regionRefinementDistinctiveMatches":0,"actualRegionRefinementComparisons":0,"alignmentConditionalOnObservedRasterTexture":true,"changedGridCells":0,"alignedComparableGridCells":a.w*a.h,"uncomparedBorderGridCells":0,"changeThreshold":0,"medianOriginalRgbDifference":0,"globalUniformColorChangeCandidate":false,"smallChangedGridCellsOmitted":0,"localizedChangeComponents":[],"localMotionHypotheses":[],"actualExactIdenticalSourceRasterBytes":true,"cameraMovementEstablished":false,"actualTimeOrSpeedEstablished":false,"physicalObjectIdentityEstablished":false,"searchExhausted":false}));continue;}let(matches,ambiguous,exhausted)=match_patches(a,b,radius,&mut work,max,c)?;let base=patch_global(&matches).map(|(x,y,n)|Transform::translation(x,y,n,a.w,a.h));let correspondences=matches.iter().map(|p|Correspondence{x:p.x as f64,y:p.y as f64,dx:p.dx as f64,dy:p.dy as f64,quality:p.margin*p.texture/(1.+p.cost)}).collect::<Vec<_>>();let(global,affine_work)=raster_transform::choose(&correspondences,base,a.w,a.h,c)?;let transform=global.unwrap_or_else(||Transform::translation(0,0,0,a.w,a.h));let(center_x,center_y)=transform.offset(a.w as f64/2.,a.h as f64/2.);let(dx,dy,n)=(center_x.round()as i32,center_y.round()as i32,transform.support);let(comps,changed,overlap,omitted,threshold,median_difference)=components(a,b,&transform,c)?;let coarse_work=work;let (extra,refine_exhausted)=if global.is_some()&&!exhausted{refine_local_patches(a,b,&comps,&matches,&transform,radius,&mut work,max,c)?}else{(vec![],false)};let extra_count=extra.len();let refined_work=work-coarse_work;let mut local=matches.clone();local.extend(extra);let tracks=if global.is_some(){local_tracks(a,b,&local,&transform,c)?}else{vec![]};let exhausted=exhausted||refine_exhausted;
 results.push(json!({"firstOrdinal":i,"secondOrdinal":i+1,"firstRasterSha256":a.hash,"secondRasterSha256":b.hash,"normalizedGridExtent":[a.w,a.h],"globalAlignmentEstablished":global.is_some(),"globalRasterTranslationGrid":[dx,dy],"globalRasterAlignment":global.map(|t|t.evidence(affine_work)),"translationSupportPatches":n,"distinctiveMatchedPatchCount":matches.len(),"ambiguousMatchedPatchCount":ambiguous,"regionRefinementDistinctiveMatches":extra_count,"actualRegionRefinementComparisons":refined_work,"alignmentConditionalOnObservedRasterTexture":true,"changedGridCells":changed,"alignedComparableGridCells":overlap,"uncomparedBorderGridCells":a.w*a.h-overlap as usize,"changeThreshold":threshold,"medianOriginalRgbDifference":median_difference,"globalUniformColorChangeCandidate":median_difference>=18.,"smallChangedGridCellsOmitted":omitted,"localizedChangeComponents":comps,"localMotionHypotheses":tracks,"cameraMovementEstablished":false,"actualTimeOrSpeedEstablished":false,"physicalObjectIdentityEstablished":false,"searchExhausted":exhausted}));if exhausted{complete=false;break;}}
 let association_work=q["grant"]["temporalAssociationWork"].as_u64().unwrap_or(max.saturating_mul(results.len().max(1)as u64));
 let continuity=match sequence::graph(&results,memory/4,association_work,c){Ok(value)=>value,Err(e)if e.starts_with("E_RESOURCE")=>json!({"schema":"asterion.control.temporal-visual-continuity-graph/1","state":"native-original-association-resource-deferred","tracks":[],"sourceLinks":[],"unresolvedCompetingLinks":[],"actualCompleteOriginalAssociationSearch":false,"actualResourceDetail":e,"physicalIdentityEstablished":false,"semanticWorldEventEstablished":false}),Err(e)=>return Err(e)};
 let mut answer=format!("I compared {} original preview frames in their supplied order.",frames.len());
 for row in &results{let pair=row["firstOrdinal"].as_u64().unwrap_or(0)+1;let next=row["secondOrdinal"].as_u64().unwrap_or(0)+1;answer.push_str(&format!("\n• Frames {pair} → {next}: {} of {} comparable raster cells changed above the measured threshold; {} localized change regions. ",row["changedGridCells"],row["alignedComparableGridCells"],row["localizedChangeComponents"].as_array().map(Vec::len).unwrap_or(0)));
  if row["globalAlignmentEstablished"]==true {answer.push_str(&format!("A consistent image alignment was supported by {} distinctive patches; {} remaining localized motion candidates. ",row["translationSupportPatches"],row["localMotionHypotheses"].as_array().map(Vec::len).unwrap_or(0)));}else{answer.push_str("No reliable global alignment was established; differences are same-coordinate raster measurements. ");}
  if row["globalUniformColorChangeCandidate"]==true{answer.push_str("A broad original-frame color change was detected. ");}
 }
 if continuity["multiPairTrackCount"].as_u64().unwrap_or(0)>0{answer.push_str(&format!("I followed {} visually supported local movement trajectories across multiple frame pairs. ",continuity["multiPairTrackCount"]));}
 if !complete{answer.push_str("The observation budget ended before every frame pair was compared. ");}
 if continuity["actualCompleteOriginalAssociationSearch"]!=true{answer.push_str("The available computation did not establish the complete cross-frame correspondence; the measured source comparisons remain available. ");}
 answer.push_str("These are source-pixel observations and candidate visual motion, not proof of camera motion, physical identity or real-world events.");
 Ok(json!({"schema":"asterion.control.original-temporal-visual-evidence/1","state":if complete&&continuity["actualCompleteOriginalAssociationSearch"]==true{"compared"}else{"bounded-incomplete"},"answer":answer,"sourceFrameCount":frames.len(),"sourceFrameHashes":frames.iter().map(|f|&f.hash).collect::<Vec<_>>(),"pairComparisons":results,"temporalContinuity":continuity,"actualPatchComparisonWork":work,"patchComparisonGrant":max,"allFramePairsCompared":complete,"semanticWorldEventEstablished":false,"externalModel":false,"externalEffectsAuthorized":false}))
}

/// Renewable recording analysis: each invocation consumes explicitly submitted
/// consecutive source frames, overlapping the previous boundary by exactly one
/// original raster. Checkpoint evidence is self-consistency-pinned; authority
/// and provenance of a submitted recording remain the host's responsibility.
pub fn stream(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let root=q["recordingSourceRoot"].as_str().filter(|v|!v.is_empty()&&v.len()<=1024).ok_or("E_VISUAL_INPUT: recording source identity")?;
 let declared=q["declaredOriginalFrameCount"].as_u64();if declared.is_some_and(|x|x<2){return Err("E_VISUAL_INPUT: declared original frame extent".into())}let final_segment=q["endOfDecodedRecording"]==true;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 if resident_bytes(q)?.saturating_mul(2)>memory{return Err("E_RESOURCE: renewable recording evidence requires additional memory".into())}
 let start=q["firstOrdinal"].as_u64().ok_or("E_VISUAL_INPUT: original frame ordinal")?;
 let mut prior_pairs=Vec::new();let mut hashes=Vec::new();
 let prior=&q["checkpoint"];
 if !prior.is_null(){
  let body=&prior["body"];let pin=asterion_store::persistence::hash(&serde_json::to_vec(body).map_err(|e|e.to_string())?);
  if prior["digest"]!=pin||body["schema"]!="asterion.control.temporal-recording-checkpoint/1"||body["recordingSourceRoot"]!=root||body["declaredOriginalFrameCount"]!=json!(declared)||body["complete"]==true{return Err("E_EVIDENCE: recording checkpoint identity changed or completed".into())}
  prior_pairs=body["pairs"].as_array().ok_or("E_EVIDENCE: checkpoint pair evidence")?.clone();
  hashes=body["originalFrameHashes"].as_array().ok_or("E_EVIDENCE: checkpoint source hashes")?.clone();
  if hashes.len()!=prior_pairs.len()+1||start.checked_add(1)!=Some(hashes.len()as u64){return Err("E_EVIDENCE: recording ordinal continuity changed".into())}
  for(i,p)in prior_pairs.iter().enumerate(){if p["firstOrdinal"]!=i as u64||p["secondOrdinal"]!=i as u64+1||p["firstRasterSha256"]!=hashes[i]||p["secondRasterSha256"]!=hashes[i+1]||p["searchExhausted"]!=false{return Err("E_EVIDENCE: recording checkpoint source sequence changed".into())}}
 }else if start!=0{return Err("E_VISUAL_INPUT: recording must start at ordinal zero".into())}
 let result=query(q,c)?;
 if result["allFramePairsCompared"]!=true{return Ok(json!({"schema":"asterion.control.temporal-recording-analysis/1","state":"renewable-resource-required","checkpoint":prior,"currentSegment":result,"consumedAdditionalFrames":0,"allDeclaredFramesCompared":false,"externalModel":false,"externalEffectsAuthorized":false}))}
 let actual=result["sourceFrameHashes"].as_array().ok_or("E_EVIDENCE: original raster hash extent")?;
 if !hashes.is_empty()&&hashes.last()!=actual.first(){return Err("E_EVIDENCE: original recording overlap raster changed".into())}
 let new_last=start.checked_add(actual.len()as u64-1).ok_or("E_RESOURCE: recording ordinal overflow")?;
 if declared.is_some_and(|n|new_last>=n){return Err("E_VISUAL_INPUT: supplied frame extends beyond declared recording".into())}
 if hashes.is_empty(){hashes.extend(actual.iter().cloned());}else{hashes.extend(actual.iter().skip(1).cloned());}
 for mut row in result["pairComparisons"].as_array().ok_or("E_EVIDENCE: original recording pair evidence")?.clone(){
  row["firstOrdinal"]=json!(start+row["firstOrdinal"].as_u64().ok_or("E_EVIDENCE: pair ordinal")?);row["secondOrdinal"]=json!(start+row["secondOrdinal"].as_u64().ok_or("E_EVIDENCE: pair ordinal")?);prior_pairs.push(row);
 }
 let all=declared.is_some_and(|n|new_last+1==n)||final_segment;if final_segment&&q["actualDecodedFrameCount"].as_u64()!=new_last.checked_add(1){return Err("E_EVIDENCE: decoded end frame count differs from compared extent".into())}if final_segment&&declared.is_some_and(|n|new_last+1!=n){return Err("E_EVIDENCE: decoded end differs from declared extent".into())}
 let association_work=q["grant"]["temporalAssociationWork"].as_u64().unwrap_or_else(||q["grant"]["patchComparisons"].as_u64().unwrap_or(600000).saturating_mul(prior_pairs.len().max(1)as u64));
 let continuity=sequence::graph(&prior_pairs,memory/4,association_work,c)?;
 let body=json!({"schema":"asterion.control.temporal-recording-checkpoint/1","recordingSourceRoot":root,"declaredOriginalFrameCount":declared,"originalFrameHashes":hashes,"pairs":prior_pairs,"complete":all});
 if resident_bytes(&body)?.saturating_mul(3)>memory{return Err("E_RESOURCE: recording checkpoint requires additional memory".into())}
 let digest=asterion_store::persistence::hash(&serde_json::to_vec(&body).map_err(|e|e.to_string())?);
 Ok(json!({"schema":"asterion.control.temporal-recording-analysis/1","state":if all{"compared-declared-recording"}else{"awaiting-next-original-segment"},"recordingSourceRoot":root,"declaredOriginalFrameCount":declared,"comparedOriginalFrameCount":new_last+1,"nextFirstOrdinal":if all{Value::Null}else{json!(new_last)},"allDeclaredFramesCompared":all,"endOfDecodedRecordingReported":final_segment,"allDecodedOriginalRecordingFramesIndependentlyEstablished":false,"temporalContinuity":continuity,"currentSegmentPatchWork":result["actualPatchComparisonWork"],"checkpoint":{"body":body,"digest":digest},"externalModel":false,"externalEffectsAuthorized":false}))
}
