//! Reconstruct competing connector chains from actual admitted stroke
//! endpoints through clutter. An interior crossing is never automatically a
//! junction. Measured local ink across a gap and tangent continuation govern
//! path qualification; unsupported/occluded gaps are candidate-only.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
use super::super::source_connector_assignment::{self,Candidate};
type P=[usize;2];type Rect=[usize;4];
#[derive(Clone,Copy)]struct Stroke{id:u64,ends:[P;2],thick:usize}
#[derive(Clone)]struct End{node:usize,score:f64,witness:Value,qualified:bool}
#[derive(Clone)]struct Join{to:usize,port:usize,support:f64,qualified:bool,witness:Value}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: global raster connector assignment".into())}else{Ok(())}}
fn distance(a:P,b:P)->f64{(a[0]as f64-b[0]as f64).hypot(a[1]as f64-b[1]as f64)}
fn outward(s:Stroke,p:usize)->[f64;2]{let a=s.ends[p];let b=s.ends[1-p];let d=distance(a,b).max(1.);[(a[0]as f64-b[0]as f64)/d,(a[1]as f64-b[1]as f64)/d]}
fn dark(gray:&[u8],w:usize,h:usize,p:[f64;2],threshold:u8,r:i32)->Option<P>{let x=p[0].round()as i32;let y=p[1].round()as i32;for d in 0..=r{for dy in -d..=d{for dx in -d..=d{let a=x+dx;let b=y+dy;if a>=0&&b>=0&&a<w as i32&&b<h as i32&&gray[b as usize*w+a as usize]<=threshold{return Some([a as usize,b as usize]);}}}}None}
fn nearest_boundary(p:P,b:Rect)->P{let q=[p[0].clamp(b[0],b[2]),p[1].clamp(b[1],b[3])];if p!=q{return q;}let candidates=[[b[0],p[1]],[b[2],p[1]],[p[0],b[1]],[p[0],b[3]]];*candidates.iter().min_by(|a,b|distance(p,**a).total_cmp(&distance(p,**b))).unwrap()}
fn segment_support(gray:&[u8],w:usize,h:usize,a:P,b:P,threshold:u8)->(f64,Vec<P>){let n=distance(a,b).ceil().max(1.)as usize;let mut points=vec![];for k in 0..=n{let t=k as f64/n as f64;let p=[a[0]as f64+(b[0]as f64-a[0]as f64)*t,a[1]as f64+(b[1]as f64-a[1]as f64)*t];if let Some(p)=dark(gray,w,h,p,threshold,1){points.push(p);}}(points.len()as f64/(n+1)as f64,points)}
// A measured stroke often penetrates the frame by its own ink width.
// For an interior endpoint, the direction is still the measured incoming
// shaft direction, not the vector from the endpoint back out of the box.
// Reopen a unique actual entry intersection on the finite source segment;
// the opposite endpoint must be exterior and the shaft cannot run along
// an edge or merely cross a corner.
fn entry_intersection(a:P,other:P,b:Rect)->Option<P>{
 if !(b[0]<=a[0]&&a[0]<=b[2]&&b[1]<=a[1]&&a[1]<=b[3]){return None;}
 if a[1]==other[1]&&b[1]<a[1]&&a[1]<b[3]{
  if other[0]<b[0]{Some([b[0],a[1]])}else if other[0]>b[2]{Some([b[2],a[1]])}else{None}
 }else if a[0]==other[0]&&b[0]<a[0]&&a[0]<b[2]{
  if other[1]<b[1]{Some([a[0],b[1]])}else if other[1]>b[3]{Some([a[0],b[3]])}else{None}
 }else{None}
}
fn terminal_bindings(gray:&[u8],w:usize,h:usize,threshold:u8,s:Stroke,p:usize,nodes:&[Rect],tol:usize)->Vec<End>{
 let a=s.ends[p];let u=outward(s,p);let mut out=vec![];
 for(i,&b)in nodes.iter().enumerate(){
  let entry=entry_intersection(a,s.ends[1-p],b);
  let q=entry.unwrap_or_else(||nearest_boundary(a,b));let d=distance(a,q);
  if d>(tol*3+3)as f64{continue;}
  let turn=if entry.is_some(){1.}else if d<=1.5{1.}else{(q[0]as f64-a[0]as f64)/d*u[0]+(q[1]as f64-a[1]as f64)/d*u[1]};
  if turn<0.30&&d>2.{continue;}
  let(support,pixels)=segment_support(gray,w,h,a,q,threshold);let score=(1.-d/(tol*3+4)as f64)*0.43+turn.max(0.)*0.25+support*0.32;
  let qualified=score>=0.68&&support>=0.70&&turn>=0.45;
  out.push(End{node:i,score,qualified,witness:json!({"actualOriginalTerminalStrokeId":s.id,"actualOriginalEndpoint":a,"actualSourceBoundaryPoint":q,"actualSourceBoundaryBounds":b,
   "actualSourceOutwardTangent":u,"actualOriginalLocalTangentAlignment":turn,"actualMeasuredEndpointToBoundaryInkSupport":support,"actualOriginalBoundaryApproachPixelWitnesses":pixels,
   "actualOriginalFiniteShaftEntryIntersection":entry,"actualOriginalOppositeShaftEndpoint":s.ends[1-p],"actualOriginalBoundaryIncidenceNotInvented":true,
   "conditionalEndpointAssignmentScore":score,"actualIndependentGeometryQualification":qualified})});
 }
 out.sort_by(|a,b|b.score.total_cmp(&a.score));
 if out.first().zip(out.get(4)).is_some_and(|(a,b)|a.score-b.score<0.10){for r in &mut out{r.qualified=false;r.witness["actualCompetingEndpointCandidateOmissionCouldAffectQualification"]=json!(true);}}
 out.truncate(4);out
}
// Two finite, perpendicular original strokes can overlap at their common
// terminal because aggregation retains several pixels beyond the bend.
// Treat the actual joint as a continuation only when both measured terminals
// lie near the intersection. A crossing deep inside either shaft remains
// unresolved and is never automatically a junction.
fn overlapping_terminal_intersection(a:Stroke,p:usize,b:Stroke,q:usize,tol:usize)->Option<P>{
 let ah=a.ends[0][1]==a.ends[1][1];let bh=b.ends[0][1]==b.ends[1][1];
 if ah==bh{return None;}let(h,v)=if ah{(a,b)}else{(b,a)};
 if h.ends[0][1]!=h.ends[1][1]||v.ends[0][0]!=v.ends[1][0]{return None;}
 let point=[v.ends[0][0],h.ends[0][1]];
 let in_x=h.ends[0][0].min(h.ends[1][0])<=point[0]&&point[0]<=h.ends[0][0].max(h.ends[1][0]);
 let in_y=v.ends[0][1].min(v.ends[1][1])<=point[1]&&point[1]<=v.ends[0][1].max(v.ends[1][1]);
 let cap=(tol+1).max(a.thick.max(b.thick))as f64;
 (in_x&&in_y&&distance(a.ends[p],point)<=cap&&distance(b.ends[q],point)<=cap).then_some(point)
}
fn joins(gray:&[u8],w:usize,h:usize,threshold:u8,strokes:&[Stroke],tol:usize)->Vec<[Vec<Join>;2]>{let mut graph=vec![[vec![],vec![]];strokes.len()];for(i,a)in strokes.iter().copied().enumerate(){for(j,b)in strokes.iter().copied().enumerate().skip(i+1){for p in 0..2{for q in 0..2{let x=a.ends[p];let y=b.ends[q];let d=distance(x,y);if d>(tol*2+2)as f64{continue;}let u=outward(a,p);let v=outward(b,q);let tangent=-(u[0]*v[0]+u[1]*v[1]);let intersection=overlapping_terminal_intersection(a,p,b,q,tol).filter(|point|dark(gray,w,h,[point[0]as f64,point[1]as f64],threshold,0).is_some());
let approach=if intersection.is_some()||d<1.5{1.}else{let z=[(y[0]as f64-x[0]as f64)/d,(y[1]as f64-x[1]as f64)/d];(u[0]*z[0]+u[1]*z[1]).min(-v[0]*z[0]-v[1]*z[1])};
if tangent< -0.15||approach< -0.10{continue;}
let(support,pixels)=if let Some(cross)=intersection{let(first,mut points)=segment_support(gray,w,h,x,cross,threshold);let(second,more)=segment_support(gray,w,h,cross,y,threshold);points.extend(more);(first.min(second),points)}else{segment_support(gray,w,h,x,y,threshold)};if support<0.33{continue;}let qualified=support>=0.78&&approach>=0.10&&(intersection.is_some()||tangent>=0.55||d<=(tol+1)as f64);let witness=json!({"actualOriginalStrokeTerminalIds":[a.id,b.id],"actualOriginalTerminalPixels":[x,y],"actualOriginalTerminalGapPixels":d,"actualTangentContinuationAgreement":tangent,"actualEndpointApproachAlignment":approach,"actualOriginalGapInkSupport":support,"actualOriginalFiniteTerminalInkIntersection":intersection,"actualOriginalGapPixelWitnesses":pixels,"actualIndependentGapQualification":qualified,"occludedOrUnmeasuredGapNotReconstructed":!qualified});graph[i][p].push(Join{to:j,port:q,support,qualified,witness:witness.clone()});graph[j][q].push(Join{to:i,port:p,support,qualified,witness});}}}}for row in &mut graph{for p in row{p.sort_by(|a,b|b.support.total_cmp(&a.support));if p.first().zip(p.get(6)).is_some_and(|(a,b)|a.support-b.support<0.10){for r in p.iter_mut(){r.qualified=false;r.witness["actualCompetingContinuationOmissionCouldAffectQualification"]=json!(true);}}p.truncate(6);}}graph}
#[derive(Clone)]struct Path{start:usize,start_port:usize,at:usize,port:usize,strokes:Vec<usize>,joins:Vec<Value>,min_support:f64,qualified:bool}
pub(super) fn analyze(gray:&[u8],w:usize,h:usize,threshold:u8,tol:usize,nodes:&[Rect],networks:&[Value],prior:&[Value],c:&AtomicBool)->Result<(Vec<Value>,Value),String>{let mut all=vec![];let mut route_by=BTreeMap::<String,Value>::new();let mut reserved=BTreeSet::new();for e in prior.iter().filter(|v|!v["candidateFrom"].is_null()&&!v["candidateTo"].is_null()||v["actualConditionalTerminalDirection"]=="bidirectional-shape-evidence"){for x in e["originalStrokeWitnesses"].as_array().into_iter().flatten().filter_map(|v|v["strokeId"].as_u64()){reserved.insert(format!("raster-stroke-{x}"));}}
 let mut truncated=networks.len()>32;for (network_id,network)in networks.iter().enumerate().take(32){check(c)?;if network["originalStrokeWitnesses"].as_array().is_some_and(|v|v.len()>128){truncated=true;}let mut strokes=vec![];for r in network["originalStrokeWitnesses"].as_array().into_iter().flatten().take(128){let(Some(id),Ok(ends),Some(thick))=(r["strokeId"].as_u64(),serde_json::from_value::<[P;2]>(r["pixelEndpoints"].clone()),r["sourceStrokeThickness"].as_u64())else{continue};if ends.iter().all(|p|p[0]<w&&p[1]<h)&&ends[0]!=ends[1]&&!reserved.contains(&format!("raster-stroke-{id}")){strokes.push(Stroke{id,ends,thick:thick as usize});}}if strokes.is_empty(){continue;}let graph=joins(gray,w,h,threshold,&strokes,tol);let terminals=strokes.iter().map(|&s|[terminal_bindings(gray,w,h,threshold,s,0,nodes,tol),terminal_bindings(gray,w,h,threshold,s,1,nodes,tol)]).collect::<Vec<_>>();let mut route_seen=BTreeSet::new();let mut head_cache=BTreeMap::<(usize,usize),Option<Value>>::new();
 for i in 0..strokes.len(){for p in 0..2{if terminals[i][p].is_empty(){continue;}let mut q=VecDeque::from([Path{start:i,start_port:p,at:i,port:1-p,strokes:vec![i],joins:vec![],min_support:1.,qualified:true}]);let mut states=0;while let Some(path)=q.pop_front(){states+=1;if states%128==0{check(c)?;}if states>1200{truncated=true;break;}for a in &terminals[path.start][path.start_port]{for b in &terminals[path.at][path.port]{if a.node==b.node{continue;}let mut resources=path.strokes.iter().map(|&j|format!("raster-stroke-{}",strokes[j].id)).collect::<BTreeSet<_>>();resources.insert(format!("raster-terminal-{}-{}",strokes[path.start].id,path.start_port));resources.insert(format!("raster-terminal-{}-{}",strokes[path.at].id,path.port));let key=(a.node.min(b.node),a.node.max(b.node),resources.clone());if !route_seen.insert(key){continue;}let score=(a.score+b.score)*0.68+path.min_support*0.36+(path.strokes.len()as f64).ln_1p()*0.02;let id=format!("raster-chain-{network_id}-{}",all.len());let actual_strokes=path.strokes.iter().map(|&j|json!({"strokeId":strokes[j].id,"pixelEndpoints":strokes[j].ends,"sourceStrokeThickness":strokes[j].thick})).collect::<Vec<_>>();let witness=json!({"actualOriginalAmbiguousNetworkOrdinal":network_id,"actualOriginalStrokePathWitnesses":actual_strokes,"actualSourceEndpointAssignmentWitnesses":[a.witness.clone(),b.witness.clone()],"actualOriginalPathContinuationWitnesses":path.joins,"actualMinimumPathGapInkSupport":path.min_support,"actualSourcePathGeometryQualified":path.qualified,"actualSourcePathNotNewlyPainted":true});let qualified=a.qualified&&b.qualified&&path.qualified;let mut head=|j:usize,p:usize|{head_cache.entry((j,p)).or_insert_with(||{let s=strokes[j];super::source_terminal_direction::observe(gray,w,h,threshold,s.ends[p],outward(s,p),distance(s.ends[0],s.ends[1]).round()as usize,s.thick,tol)}).clone()};let(first_raw,second_raw)=(head(path.start,path.start_port),head(path.at,path.port));let first=first_raw.as_ref().filter(|v|v["conditionalUniqueMeasuredTerminalArrowShape"]==true).cloned();let second=second_raw.as_ref().filter(|v|v["conditionalUniqueMeasuredTerminalArrowShape"]==true).cloned();let (from,to,state)=match(first.is_some(),second.is_some(),first_raw.is_none(),second_raw.is_none()){(true,false,_,true)=>(Some(b.node),Some(a.node),"toward-first-terminal-shape-evidence"),(false,true,true,_)=>(Some(a.node),Some(b.node),"toward-second-terminal-shape-evidence"),(true,true,_,_)=>(None,None,"bidirectional-shape-evidence"),(false,false,true,true)=>(None,None,"no-distinct-terminal-shape-direction-observed"),_=>(None,None,"ambiguous-terminal-shape-direction")};route_by.insert(id.clone(),json!({"candidateNodeIds":[a.node,b.node],"candidateFrom":from,"candidateTo":to,"terminal0ArrowShapeWitness":first,"terminal1ArrowShapeWitness":second,"actualTerminal0CompetingArrowShapeEvidence":first_raw,"actualTerminal1CompetingArrowShapeEvidence":second_raw,"actualConditionalTerminalDirection":state,"originalStrokeWitnesses":actual_strokes,"actualGlobalSourcePathAssignmentWitness":witness,"directionConditionalOnObservedArrowShape":true,"semanticDependencyOrCausalityEstablished":false}));all.push(Candidate{id,endpoint_regions:[a.node.to_string(),b.node.to_string()],exclusive_source_resources:resources,score:score.min(3.),independently_qualified:qualified,witness});if all.len()>=512{truncated=true;break;}}if all.len()>=512{break;}}if all.len()>=512{break;}for join in &graph[path.at][path.port]{if path.strokes.contains(&join.to){continue;}if q.len()>=180{truncated=true;continue;}let mut next=path.clone();next.at=join.to;next.port=1-join.port;next.strokes.push(join.to);next.joins.push(join.witness.clone());next.min_support=next.min_support.min(join.support);next.qualified&=join.qualified;q.push_back(next);}}if all.len()>=512{break;}}if all.len()>=512{break;}}if all.len()>=512{break;}}
 let election=source_connector_assignment::elect(&all,&reserved,Some(c))?;let recovered=if truncated{vec![]}else{election.accepted_ids.iter().filter_map(|id|route_by.remove(id)).filter(|r|!r["candidateFrom"].is_null()||r["actualConditionalTerminalDirection"]=="bidirectional-shape-evidence").collect::<Vec<_>>()};Ok((recovered,json!({"schema":"asterion.control.actual-raster-global-connector-assignment/1","actualOriginalPathSearchTruncated":truncated,"actualGlobalSourceAssignment":election.receipt,"acceptedPathRecoveryWithheldWhenSearchTruncated":truncated,"actualOriginalPixelSourceRequired":true,"physicalOrDomainRelationEstablished":false})))}
