//! Across-frame, source-grounded visual track graph. Edges require independent
//! distinctive-patch observations at the shared original frame. Ambiguity is
//! retained, rather than assigning a physical identity or event by guess.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
use crate::source_correspondence_assignment::{self as assignment,charge};
fn point(v:&Value)->Option<(i64,i64)>{{let x=v.get(0)?.as_i64()?;let y=v.get(1)?.as_i64()?;if (0..=112).contains(&x)&&(0..=112).contains(&y){Some((x,y))}else{None}}}
fn points(row:&Value,key:&str)->Vec<(i64,i64)>{
 row["actualPatchEvidence"].as_array().into_iter().flatten().filter_map(|p|point(&p[key])).collect()
}
fn box4(v:&Value)->Option<[f64;4]>{Some([v.get(0)?.as_f64()?,v.get(1)?.as_f64()?,v.get(2)?.as_f64()?,v.get(3)?.as_f64()?])}
fn overlap(a:[f64;4],b:[f64;4])->f64{
 let x=(a[2].min(b[2])-a[0].max(b[0])).max(0.);let y=(a[3].min(b[3])-a[1].max(b[1])).max(0.);
 let intersection=x*y;let smaller=((a[2]-a[0])*(a[3]-a[1])).min((b[2]-b[0])*(b[3]-b[1]));
 if smaller<=0.{0.}else{intersection/smaller}
}
fn distance(a:(i64,i64),b:(i64,i64))->i64{(a.0-b.0).abs()+(a.1-b.1).abs()}
fn support(a:&Value,b:&Value,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Option<(usize,f64,f64)>,String>{
 let left=points(a,"afterCenter").into_iter().collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
 let right=points(b,"beforeCenter").into_iter().collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
 let common=left.len().min(right.len());if common<2{return Ok(None);}
 let (Some(a),Some(b))=(box4(&a["afterCandidateBounds"]),box4(&b["beforeCandidateBounds"]))else{return Ok(None);};
 let area=overlap(a,b);if area<0.2{return Ok(None);}
 let mut edges=Vec::with_capacity(left.len());
 let mut extent=(left.len()as u64+right.len()as u64).saturating_mul(128);
 for p in &left{let mut choices=Vec::new();for(j,q)in right.iter().enumerate(){charge(work,c)?;let d=distance(*p,*q);if d<=6{choices.push((d,j));extent=extent.saturating_add(32);if extent>memory/2{return Err("E_RESOURCE: original same-raster patch correspondence extent".into());}}}
  choices.sort_unstable();edges.push(choices.into_iter().map(|(_,j)|j).collect());
 }
 let solved=assignment::maximum(&edges,right.len(),memory/2,work,c)?;
 let matched=solved.cardinality;let distance_sum=solved.left_to_right.iter().enumerate().filter_map(|(i,j)|j.map(|j|distance(left[i],right[j]))).sum::<i64>();
 let fraction=matched as f64/common as f64;
 Ok((matched>=2&&fraction>=0.5).then(||(matched,fraction,area-distance_sum as f64/(60.*matched as f64))))
}
pub(super) fn graph(pairs:&[Value],memory:u64,mut work:u64,cancel:&AtomicBool)->Result<Value,String>{
 let total_work=work;
 let mut tracks:Vec<Vec<Value>>=Vec::new();let mut previous=BTreeMap::<usize,usize>::new();let mut ambiguities=vec![];let mut links=vec![];let mut maximum_admitted=0usize;let mut balanced_components=0usize;
 for(i,pair)in pairs.iter().enumerate(){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native temporal continuity graph".into())}
  let local=pair["localMotionHypotheses"].as_array().ok_or("E_VISUAL_INPUT: temporal local evidence")?;
  let mut current=BTreeMap::new();let mut edges=Vec::<(usize,usize,usize,f64,f64)>::new();
  if i>0 {
   let before=&pairs[i-1];if before["secondRasterSha256"]!=pair["firstRasterSha256"]||before["secondOrdinal"]!=pair["firstOrdinal"]{return Err("E_VISUAL_INPUT: discontinuous original raster evidence".into());}
   if before["searchExhausted"]==false&&pair["searchExhausted"]==false{
    for(&j,_)in &previous{let old=&before["localMotionHypotheses"][j];for(k,new)in local.iter().enumerate(){charge(&mut work,cancel)?;if let Some((n,f,score))=support(old,new,memory/4,&mut work,cancel)?{edges.push((j,k,n,f,score));if (edges.len()as u64).saturating_mul(128)>memory/4{return Err("E_RESOURCE: original shared-raster region correspondence inventory".into());}}}}
   }
   let left_count=before["localMotionHypotheses"].as_array().map_or(0,Vec::len);
   let mut adj=vec![Vec::new();left_count];let mut right_degrees=vec![0usize;local.len()];
   for &(j,k,_,_,_)in &edges{adj[j].push(k);right_degrees[k]+=1;}
   let forced=assignment::forced_maximum(&adj,local.len(),memory/2,&mut work,cancel)?;maximum_admitted=maximum_admitted.saturating_add(forced.assignments.cardinality);balanced_components=balanced_components.saturating_add(forced.complete_balanced_components);
   for &(j,k,n,f,q)in &edges{
    let l=adj[j].len();let r=right_degrees[k];
    // A globally forced correspondence is still a visual hypothesis:
    // maximum-cardinality admitted shared-raster evidence, never physical
    // object identity or an invented bridge over an occluded interval.
    if forced.forced_left[j]==Some(k) {
     let id=previous[&j];current.insert(k,id);
     links.push(json!({"sharedFrameOrdinal":pair["firstOrdinal"],"sharedRasterSha256":pair["firstRasterSha256"],"previousCandidateIndex":j,"nextCandidateIndex":k,"matchedDistinctivePatchCenters":n,"sharedPatchFraction":f,"extentAndAppearanceSupport":q,"trackIndex":id,"actualForcedUnderCompleteSharedRasterCorrespondence":forced.balanced_left[j],"actualForcedUnderEveryMaximumSharedRasterCorrespondence":true,"actualLocalMutualUniqueness":l==1&&r==1,"physicalIdentityEstablished":false}));
    }else{ambiguities.push(json!({"sharedFrameOrdinal":pair["firstOrdinal"],"previousCandidateIndex":j,"nextCandidateIndex":k,"leftAlternatives":l,"rightAlternatives":r,"matchedDistinctivePatchCenters":n,"actualCorrespondenceNotForcedByCompleteAssignment":true,"actualCorrespondenceNotForcedByMaximumAssignment":true}));}
   }
  }
  for(k,region)in local.iter().enumerate(){
   let id=if let Some(id)=current.get(&k){*id}else{let id=tracks.len();tracks.push(vec![]);current.insert(k,id);id};
   tracks[id].push(json!({"firstOrdinal":pair["firstOrdinal"],"secondOrdinal":pair["secondOrdinal"],"firstRasterSha256":pair["firstRasterSha256"],"secondRasterSha256":pair["secondRasterSha256"],"candidateIndex":k,"beforeBounds":region["beforeCandidateBounds"],"afterBounds":region["afterCandidateBounds"],"normalizedResidualMovement":region["normalizedResidualMovement"],"distinctivePatchCount":region["actualDistinctivePatchCount"]}));
  }
  previous=current;
 }
 let output:Vec<_>=tracks.into_iter().enumerate().map(|(i,steps)|{
  let mut net=[0.;2];let mut path=0.;let mut reversals=0;let mut last:Option<[f64;2]>=None;
  for row in &steps{let d=[row["normalizedResidualMovement"][0].as_f64().unwrap_or(0.),row["normalizedResidualMovement"][1].as_f64().unwrap_or(0.)];net[0]+=d[0];net[1]+=d[1];path+=(d[0]*d[0]+d[1]*d[1]).sqrt();if let Some(p)=last{if d[0]*p[0]+d[1]*p[1]<0.{reversals+=1;}}last=Some(d);}
  let continuous=steps.len()>1;
  json!({"trackIndex":i,"firstOrdinal":steps.first().map(|x|&x["firstOrdinal"]),"lastOrdinal":steps.last().map(|x|&x["secondOrdinal"]),"sourcePairCount":steps.len(),"multiPairContinuitySupported":continuous,"normalizedResidualDisplacement":net,"normalizedResidualPathLength":path,"observedDirectionReversals":reversals,"segments":steps,"physicalIdentityEstablished":false,"actualTimeOrSpeedEstablished":false})
 }).collect();
 Ok(json!({"schema":"asterion.control.temporal-visual-continuity-graph/1","trackCount":output.len(),"multiPairTrackCount":output.iter().filter(|t|t["multiPairContinuitySupported"]==true).count(),"tracks":output,"sourceLinks":links,"unresolvedCompetingLinks":ambiguities,"actualTemporalAssociationWork":total_work.saturating_sub(work),"actualMaximumAdmittedAssociationCount":maximum_admitted,"actualCompleteBalancedCorrespondenceComponentCount":balanced_components,"actualCompleteOriginalAssociationSearch":true,"physicalIdentityEstablished":false,"semanticWorldEventEstablished":false}))
}
