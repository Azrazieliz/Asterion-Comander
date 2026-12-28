//! General original-raster connector recovery, independent of straight/axis
//! aligned Hough or run segments. The actual foreground graph is traced after
//! observed frame pixels are excluded. Only an unambiguous two-terminal ink
//! path with independently measured frame attachments and confined stroke
//! support can supply a connection. A crossed/branched or incomplete source
//! component stays unresolved rather than becoming an invented graph edge.
use super::source_terminal_direction;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet,HashMap,VecDeque},sync::atomic::{AtomicBool,Ordering}};

type R<T>=Result<T,String>; type Point=[usize;2]; type Rect=[usize;4];
fn check(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: original source pixel geodesic connector".into())}else{Ok(())}}
fn point(i:u32,w:usize)->Point{[i as usize%w,i as usize/w]}
fn index(p:Point,w:usize)->u32{(p[1]*w+p[0])as u32}
fn neighbors(i:u32,w:usize,h:usize)->impl Iterator<Item=u32>{
    let [x,y]=point(i,w);
    let mut out=[None;8]; let mut n=0;
    for dy in -1isize..=1{for dx in -1isize..=1{if dx==0&&dy==0{continue;}
        if let (Some(a),Some(b))=(x.checked_add_signed(dx),y.checked_add_signed(dy)){if a<w&&b<h{out[n]=Some(index([a,b],w));}}n+=1;
    }}out.into_iter().flatten()
}
fn distance(a:Point,b:Point)->f64{(a[0]as f64-b[0]as f64).hypot(a[1]as f64-b[1]as f64)}
fn rect_overlap(a:Rect,b:Rect)->bool{a[0]<=b[2]&&b[0]<=a[2]&&a[1]<=b[3]&&b[1]<=a[3]}
fn expanded(b:Rect,r:usize,w:usize,h:usize)->Rect{[b[0].saturating_sub(r),b[1].saturating_sub(r),(b[2]+r).min(w-1),(b[3]+r).min(h-1)]}
fn pin_path(points:&[u32],gray:&[u8])->String{let mut hash=Sha256::new();for &i in points{hash.update(i.to_le_bytes());hash.update([gray[i as usize]]);}format!("{:x}",hash.finalize())}
#[derive(Clone)]struct Attachment{pixel:u32,frame:Point,samples:Vec<u32>,distance:f64}
fn actual_bridge(p:Point,b:Rect,gray:&[u8],w:usize,threshold:u8)->Option<Attachment>{let q=[p[0].clamp(b[0],b[2]),p[1].clamp(b[1],b[3])];actual_bridge_to(p,q,gray,w,threshold)}
fn actual_bridge_to(p:Point,q:Point,gray:&[u8],w:usize,threshold:u8)->Option<Attachment>{
    if q==p{return None;}
    let dist=distance(p,q);let n=p[0].abs_diff(q[0]).max(p[1].abs_diff(q[1])).max(1);
    let mut samples=Vec::with_capacity(n+1);
    for k in 0..=n{let t=k as f64/n as f64;let a=[(p[0]as f64+(q[0]as f64-p[0]as f64)*t).round()as usize,(p[1]as f64+(q[1]as f64-p[1]as f64)*t).round()as usize];let i=index(a,w);if gray[i as usize]>threshold{return None;}samples.push(i);}
    Some(Attachment{pixel:index(p,w),frame:q,samples,distance:dist})
}
fn terminal_attachments(state:&[u8],gray:&[u8],w:usize,h:usize,threshold:u8,nodes:&[Rect],contours:&[Option<&super::source_enclosed_anchors::Contour>],bounds:Rect,tol:usize,c:&AtomicBool)->R<BTreeMap<usize,Vec<Attachment>>>{
    let mut out=BTreeMap::new();
    for (node,&b) in nodes.iter().enumerate(){check(c)?;let e=expanded(b,tol+2,w,h);if !rect_overlap(e,bounds){continue;}
        let mut choices=Vec::new();let mut min=f64::INFINITY;
        let y0=e[1].max(bounds[1]);let y1=e[3].min(bounds[3]);let x0=e[0].max(bounds[0]);let x1=e[2].min(bounds[2]);
        if let Some(contour)=contours.get(node).copied().flatten(){let r=tol+2;for y in y0..=y1{check(c)?;for x in x0..=x1{if state[y*w+x]!=3{continue;}let p=[x,y];let mut possible=Vec::new();for yy in y.saturating_sub(r)..=(y+r).min(h-1){for xx in x.saturating_sub(r)..=(x+r).min(w-1){let q=[xx,yy];if q==p||distance(p,q)>r as f64||contour.boundary.binary_search(&index(q,w)).is_err(){continue;}if let Some(a)=actual_bridge_to(p,q,gray,w,threshold){possible.push(a);}}}possible.sort_by(|a,b|a.distance.total_cmp(&b.distance).then(a.frame.cmp(&b.frame)));if let Some(best)=possible.first().map(|a|a.distance){min=min.min(best);choices.extend(possible.into_iter().take_while(|a|a.distance<=best+0.5));}}}}else{for y in y0..=y1 {
            // Scan only the actual expanded frame perimeter, not its interior.
            let runs=if y>=b[1]&&y<=b[3]{[(x0,b[0].saturating_sub(1).min(x1)),((b[2]+1).max(x0),x1)]}else{[(x0,x1),(1,0)]};
            for (l,r) in runs{if l>r{continue;}for x in l..=r{let p=[x,y];if state[y*w+x]!=3{continue;}if let Some(a)=actual_bridge(p,b,gray,w,threshold){min=min.min(a.distance);choices.push(a);}}}
        }}
        choices.retain(|a|a.distance<=min+1.0);choices.sort_by_key(|a|(a.pixel,a.frame));choices.dedup_by_key(|a|(a.pixel,a.frame));
        if !choices.is_empty(){out.insert(node,choices);}
    }Ok(out)
}
fn contact_unique(choices:&[Attachment],tol:usize)->bool{
    let mut b=[usize::MAX,usize::MAX,0,0];
    for a in choices{b=[b[0].min(a.frame[0]),b[1].min(a.frame[1]),b[2].max(a.frame[0]),b[3].max(a.frame[1])];}
    // Widely separated attachments at one frame are competing leads rather
    // than a unique terminal. Genuine multiple paths are not arbitrarily merged.
    distance([b[0],b[1]],[b[2],b[3]])<=(tol*3+12)as f64
}
fn contact_receipt(a:&Attachment,gray:&[u8],w:usize)->Value{json!({"actualOuterStrokePixel":point(a.pixel,w),"actualFrameBoundaryPixel":a.frame,"actualContinuousOriginalBridgePixels":a.samples.iter().map(|&i|point(i,w)).collect::<Vec<_>>(),"actualBridgePixelSequenceSha256":pin_path(&a.samples,gray),"actualOriginalPixelDistance":a.distance,"actualEveryBridgeSampleIsOriginalForeground":true})}
fn route(state:&[u8],w:usize,h:usize,from:&[Attachment],to:&[Attachment],c:&AtomicBool)->R<Option<Vec<u32>>>{
    let mut parent=HashMap::<u32,u32>::new();let mut queue=VecDeque::new();let targets=to.iter().map(|a|a.pixel).collect::<BTreeSet<_>>();
    for a in from{parent.insert(a.pixel,a.pixel);queue.push_back(a.pixel);}
    let mut found=None;let mut steps=0usize;
    while let Some(p)=queue.pop_front(){steps+=1;if steps%256==0{check(c)?;}if targets.contains(&p){found=Some(p);break;}
        for q in neighbors(p,w,h){if state[q as usize]==3&&!parent.contains_key(&q){parent.insert(q,p);queue.push_back(q);}}
    }
    let Some(mut end)=found else{return Ok(None)};let mut path=vec![end];while let Some(&p)=parent.get(&end){if p==end{break;}path.push(p);end=p;}path.reverse();Ok(Some(path))
}
fn sample_width(path:&[u32],gray:&[u8],w:usize,h:usize,threshold:u8)->usize{
    if path.len()<5{return 0;}
    let mut widths=Vec::new();let n=path.len();let stride=(n/64).max(1);let end=(n/8).max(2);let normal_sample_extent=(n/3).min(w.min(h)/6).max(16);
    for i in (end..n.saturating_sub(end)).step_by(stride){let a=point(path[i.saturating_sub(3)],w);let b=point(path[(i+3).min(n-1)],w);let p=point(path[i],w);let dx=b[0]as f64-a[0]as f64;let dy=b[1]as f64-a[1]as f64;let d=dx.hypot(dy);if d<1.0{continue;}let normal=[-dy/d,dx/d];let mut width=1;
        for s in [-1.,1.]{let mut previous=p;for k in 1..=normal_sample_extent{let x=(p[0]as f64+s*normal[0]*k as f64).round()as isize;let y=(p[1]as f64+s*normal[1]*k as f64).round()as isize;if x<0||y<0||x as usize>=w||y as usize>=h{break;}let q=[x as usize,y as usize];if gray[q[1]*w+q[0]]>threshold{break;}if q!=previous{width+=1;previous=q;}}}widths.push(width);
    }widths.sort_unstable();widths.get(widths.len()/2).copied().unwrap_or(0)
}
/// A geodesic through a broad dark region or a crossing with a long
/// unrepresented branch is not a two-terminal connector. Traverse the actual
/// component only within a source-width corridor of the path, allowing local
/// terminal arrow wings. A flood through the whole component is not evidence.
fn covered_ink(path:&[u32],state:&[u8],w:usize,h:usize,width:usize,c:&AtomicBool)->R<usize>{
    covered_ink_paths(&[(path,width)],state,w,h,c)
}
/// Joint width corridor for a genuine branching ink network. Shared trunk
/// pixels are counted once, and unrepresented foreground remains evidence
/// against the proposed network.
fn covered_ink_paths(paths:&[(&[u32],usize)],state:&[u8],w:usize,h:usize,c:&AtomicBool)->R<usize>{
    let mut remaining=HashMap::<u32,u32>::new();let mut queue=VecDeque::new();
    for &(path,width) in paths{let n=path.len();let end=(n/6).max(5).min(width.saturating_mul(3).saturating_add(12));let inner=width.saturating_add(2).min(w.min(h)) as u32;let outer=width.saturating_mul(3).saturating_add(6).min(w.min(h)) as u32;
     for (i,&p) in path.iter().enumerate(){let r=if i<end||n-1-i<end{outer}else{inner};if remaining.get(&p).is_none_or(|x|*x<r){remaining.insert(p,r);queue.push_back((p,r));}}}
    let mut steps=0usize;while let Some((p,r))=queue.pop_front(){steps+=1;if steps%512==0{check(c)?;}if r==0||remaining.get(&p).copied()!=Some(r){continue;}for q in neighbors(p,w,h){if state[q as usize]!=3||remaining.get(&q).is_some_and(|&old|old>=r-1){continue;}remaining.insert(q,r-1);queue.push_back((q,r-1));}}
    Ok(remaining.len())
}
fn path_directions(path:&[u32],w:usize)->Vec<[i32;3]>{let mut runs=Vec::<[i32;3]>::new();for v in path.windows(2){let a=point(v[0],w);let b=point(v[1],w);let(dx,dy)=(b[0]as i32-a[0]as i32,b[1]as i32-a[1]as i32);if let Some(r)=runs.last_mut().filter(|r|r[0]==dx&&r[1]==dy){r[2]+=1;}else{runs.push([dx,dy,1]);}}runs}
fn path_length(path:&[u32],w:usize)->f64{path.windows(2).map(|p|distance(point(p[0],w),point(p[1],w))).sum()}
fn tangent(path:&[u32],a:&Attachment,w:usize,first:bool)->Option<[f64;2]>{
    let n=path.len();let k=(n/8).clamp(3,10).min(n-1);let p=point(if first{path[0]}else{path[n-1]},w);let q=point(if first{path[k]}else{path[n-1-k]},w);
    let d=distance(p,q);if d<1.{return None;}let u=[(p[0]as f64-q[0]as f64)/d,(p[1]as f64-q[1]as f64)/d];
    let v=[a.frame[0]as f64-p[0]as f64,a.frame[1]as f64-p[1]as f64];let m=v[0].hypot(v[1]);
    (m>0. && (u[0]*v[0]+u[1]*v[1])/m>=0.35).then_some(u)
}
fn terminal_shape(gray:&[u8],w:usize,h:usize,threshold:u8,path:&[u32],a:&Attachment,first:bool,width:usize,tol:usize)->Option<Value>{
    let u=tangent(path,a,w,first)?;let p=point(a.pixel,w);source_terminal_direction::observe(gray,w,h,threshold,p,u,path_length(path,w).round()as usize,width,tol+2).map(|mut v|{v["actualOriginalGeodesicShaftTangent"] = json!(u);v})
}

#[derive(Clone)]
struct BranchPath { target:usize, path:Vec<u32>, root_contact:Attachment, target_contact:Attachment,
 width:usize, root_arrow:Option<Value>, target_arrow:Option<Value> }
#[derive(Clone,Copy,PartialEq,Eq)]enum TerminalReading{Arrow,NoObservedArrow,Ambiguous}
fn reading(v:&Option<Value>)->TerminalReading{match v{Some(v)if v["conditionalUniqueMeasuredTerminalArrowShape"]==true=>TerminalReading::Arrow,Some(_)=>TerminalReading::Ambiguous,None=>TerminalReading::NoObservedArrow}}
/// Choose a compact witness for a terminal's measured contact cluster. Starting
/// every route at the same actual source pixel gives a single reproducible
/// predecessor tree rather than an arbitrary union of independently seeded
/// shortest paths which could look like a false branch.
fn root_contact(choices:&[Attachment])->Option<Attachment>{
 let mut x=0u64;let mut y=0u64;for a in choices{x+=a.frame[0]as u64;y+=a.frame[1]as u64;}let n=choices.len()as f64;if n==0.{return None;}
 let center=[x as f64/n,y as f64/n];
 choices.iter().min_by(|a,b|{let dist=|v:&Attachment|(v.frame[0]as f64-center[0]).hypot(v.frame[1]as f64-center[1])+0.60*v.distance;dist(a).total_cmp(&dist(b)).then(a.pixel.cmp(&b.pixel))}).cloned()
}
/// One actual connected-ink predecessor search for every measured terminal.
/// Pixel identity and exact terminal attachments are retained, not an
/// approximated line or a hypothesized intersection.
fn branch_paths(state:&[u8],gray:&[u8],w:usize,h:usize,threshold:u8,tol:usize,terminals:&BTreeMap<usize,Vec<Attachment>>,root:usize,c:&AtomicBool)->R<Option<Vec<BranchPath>>>{
 let Some(start)=terminals.get(&root).and_then(|v|root_contact(v))else{return Ok(None);};
 let mut targets=BTreeMap::<u32,Vec<usize>>::new();for(&id,rows)in terminals{if id==root{continue;}for a in rows{targets.entry(a.pixel).or_default().push(id);}}
 let mut parent=HashMap::<u32,u32>::new();let mut q=VecDeque::from([start.pixel]);parent.insert(start.pixel,start.pixel);
 let mut found=BTreeMap::<usize,u32>::new();let mut steps=0usize;
 while let Some(p)=q.pop_front(){steps+=1;if steps%256==0{check(c)?;}for id in targets.get(&p).into_iter().flatten(){found.entry(*id).or_insert(p);}if found.len()+1==terminals.len(){break;}
  for v in neighbors(p,w,h){if state[v as usize]==3&&!parent.contains_key(&v){parent.insert(v,p);q.push_back(v);}}
 }if found.len()+1!=terminals.len(){return Ok(None);}
 let mut out=Vec::new();for (id,end) in found{check(c)?;let mut path=vec![end];let mut node=end;while node!=start.pixel{let Some(&p)=parent.get(&node)else{return Ok(None);};if p==node{return Ok(None);}node=p;path.push(node);}path.reverse();
  if path.len()<8{ return Ok(None); }let Some(target)=terminals[&id].iter().find(|a|a.pixel==end).cloned()else{return Ok(None);};
  if tangent(&path,&start,w,true).is_none()||tangent(&path,&target,w,false).is_none(){return Ok(None);}
  let width=sample_width(&path,gray,w,h,threshold);if width==0||path.len()<width.saturating_mul(3){return Ok(None);}
  let root_arrow=terminal_shape(gray,w,h,threshold,&path,&start,true,width,tol);let target_arrow=terminal_shape(gray,w,h,threshold,&path,&target,false,width,tol);
  out.push(BranchPath{target:id,path,root_contact:start.clone(),target_contact:target,width,root_arrow,target_arrow});
 }Ok(Some(out))
}
fn consistent_root(paths:&[BranchPath])->TerminalReading{let Some(initial)=paths.first().map(|p|reading(&p.root_arrow))else{return TerminalReading::Ambiguous;};if paths.iter().all(|p|reading(&p.root_arrow)==initial){initial}else{TerminalReading::Ambiguous}}
struct RecoveredBranch{edges:Vec<Value>,strokes:Vec<Value>,receipt:Value}
/// Interpret a multi-terminal network only when every actual branch/merge
/// path meets its measured contact, the common original foreground trunk
/// and degree-three junctions are observed, the joint path corridor explains
/// the original ink component, and terminal arrows distinguish one root
/// versus many endpoints. A crossing or competing terminal remains unresolved.
fn recover_branch(state:&[u8],gray:&[u8],w:usize,h:usize,threshold:u8,tol:usize,terminals:&BTreeMap<usize,Vec<Attachment>>,component:&[u32],first_stroke_id:usize,grant:usize,c:&AtomicBool)->R<Option<RecoveredBranch>>{
 if terminals.len()<3||terminals.len().saturating_mul(component.len())>grant.saturating_mul(4)||terminals.values().any(|a|!contact_unique(a,tol)){return Ok(None);}
 let initial=*terminals.keys().next().unwrap();let Some(initial_paths)=branch_paths(state,gray,w,h,threshold,tol,terminals,initial,c)?else{return Ok(None);};
 let mut terminal_readings=BTreeMap::from([(initial,consistent_root(&initial_paths))]);for p in &initial_paths{terminal_readings.insert(p.target,reading(&p.target_arrow));}
 if terminal_readings.values().any(|v|*v==TerminalReading::Ambiguous){return Ok(None);}
 let arrows=terminal_readings.iter().filter(|(_,r)|**r==TerminalReading::Arrow).map(|(i,_)|*i).collect::<Vec<_>>();
 let open=terminal_readings.iter().filter(|(_,r)|**r==TerminalReading::NoObservedArrow).map(|(i,_)|*i).collect::<Vec<_>>();
 let (root,kind,root_expected,target_expected)=if open.len()==1&&arrows.len()>1{(open[0],"observed-shared-source-directed-branch",TerminalReading::NoObservedArrow,TerminalReading::Arrow)}
 else if arrows.len()==1&&open.len()>1{(arrows[0],"observed-shared-target-directed-merge",TerminalReading::Arrow,TerminalReading::NoObservedArrow)}
 else{return Ok(None);};
 let paths=if root==initial{initial_paths}else{let Some(paths)=branch_paths(state,gray,w,h,threshold,tol,terminals,root,c)?else{return Ok(None);};paths};
 if consistent_root(&paths)!=root_expected||paths.iter().any(|p|reading(&p.target_arrow)!=target_expected){return Ok(None);}
 // All paths come from one predecessor tree. A proper degree-three junction
 // separates the actual terminal branches. Degree-four-or-higher intersections
 // are not inferred to be connected rather than a visual crossing.
 let mut adjacency=BTreeMap::<u32,BTreeSet<u32>>::new();let mut path_counts=BTreeMap::<(u32,u32),usize>::new();
 for p in &paths{for pair in p.path.windows(2){let a=pair[0];let b=pair[1];adjacency.entry(a).or_default().insert(b);adjacency.entry(b).or_default().insert(a);*path_counts.entry((a.min(b),a.max(b))).or_default()+=1;}}
 if adjacency.values().any(|v|v.len()>3){return Ok(None);}
 let branch_pixels=adjacency.iter().filter(|(_,v)|v.len()==3).map(|(p,_)|*p).collect::<Vec<_>>();
 let widest=paths.iter().map(|p|p.width).max().unwrap_or(1);let trunk_edges=path_counts.iter().filter(|(_,n)|**n>=2).map(|(pair,_)|*pair).collect::<Vec<_>>();
 let terminal_pixels=paths.iter().filter_map(|p|p.path.last().copied()).chain(paths.first().and_then(|p|p.path.first().copied())).collect::<BTreeSet<_>>();
 if branch_pixels.is_empty()||trunk_edges.len()<widest.saturating_mul(2).max(3)||branch_pixels.iter().any(|p|terminal_pixels.iter().any(|t|distance(point(*p,w),point(*t,w))<(widest.saturating_mul(2)+2)as f64)){return Ok(None);}
 let widths=paths.iter().map(|p|(p.path.as_slice(),p.width)).collect::<Vec<_>>();let covered=covered_ink_paths(&widths,state,w,h,c)?;let outside=component.len().saturating_sub(covered);
 if outside>widest.saturating_mul(2).max(2)&&outside.saturating_mul(100)>component.len().saturating_mul(3){return Ok(None);}
 let mut actual_branch_pixels=branch_pixels.clone();actual_branch_pixels.sort_unstable();let component_pin=pin_path(component,gray);
 let joint=json!({"actualOriginalConnectedInkComponentSha256":component_pin,"actualAllMeasuredOriginalTerminalIds":terminals.keys().copied().collect::<Vec<_>>(),"actualOriginalRootTerminalId":root,"actualOriginalNetworkBranchJunctionPixels":actual_branch_pixels.iter().map(|p|point(*p,w)).collect::<Vec<_>>(),"actualOriginalNetworkBranchJunctionPixelSha256":pin_path(&actual_branch_pixels,gray),"actualOriginalSharedTrunkPixelEdgeCount":trunk_edges.len(),"actualOriginalJointPathCorridorCoveragePixelCount":covered,"actualOriginalForegroundComponentPixelCount":component.len(),"actualUnexplainedOriginalForegroundPixels":outside,"actualOriginalDegreeFourCrossingAbsentFromRecoveredPathTree":true,"actualOriginalTerminalDirectionNetworkInterpretation":kind,"arrowShapeDirectionConditionalNotPhysicalOrSemanticCause":true});
 let mut edges=Vec::new();let mut strokes=Vec::new();for p in paths{check(c)?;let endpoints=[point(p.path[0],w),point(*p.path.last().unwrap(),w)];
  let id=first_stroke_id+strokes.len();let witness=json!({"strokeId":id,"pixelEndpoints":endpoints,"originalPixelEndpoints":endpoints,"darkSourcePixelSupport":p.path.len(),"sourceStrokeThickness":p.width,"actualSourceStrokeGeometry":"original-shared-network-pixel-geodesic","actualOriginalPixelGeodesicStart":endpoints[0],"actualOriginalEightConnectedStepRunSpans":path_directions(&p.path,w),"actualOriginalPixelGeodesicAndInkSha256":pin_path(&p.path,gray),"actualOriginalPixelGeodesicLength":path_length(&p.path,w),"actualOriginalConnectedInkComponentSha256":component_pin,"actualOriginalForegroundComponentPixelCount":component.len(),"actualOriginalGeodesicCorridorCoveragePixelCount":covered,"actualUnexplainedOriginalForegroundPixels":outside,"actualOriginalJointSourceBranchOrMergeWitness":joint,"actualOriginalFrameTerminalAttachments":[contact_receipt(&p.root_contact,gray,w),contact_receipt(&p.target_contact,gray,w)],"actualBothFrameTerminalsHaveContinuousOriginalInkBridge":true,"actualNonAxisAndCurvedPathsAdmitted":true,"physicalOrSemanticConnectivityEstablished":false});
  let (from,to,direction)=if root_expected==TerminalReading::Arrow{(p.target,root,"toward-first-terminal-shape-evidence")}else{(root,p.target,"toward-second-terminal-shape-evidence")};
  edges.push(json!({"candidateNodeIds":[root,p.target],"candidateFrom":from,"candidateTo":to,"terminal0ArrowShapeWitness":if root_expected==TerminalReading::Arrow{p.root_arrow.clone().unwrap_or(Value::Null)}else{Value::Null},"terminal1ArrowShapeWitness":if target_expected==TerminalReading::Arrow{p.target_arrow.clone().unwrap_or(Value::Null)}else{Value::Null},"actualTerminal0CompetingArrowShapeEvidence":p.root_arrow,"actualTerminal1CompetingArrowShapeEvidence":p.target_arrow,"actualConditionalTerminalDirection":direction,"originalStrokeWitnesses":[witness],"actualOriginalArbitraryPixelPathConnection":true,"actualOriginalSharedBranchOrMergeNetworkWitness":joint,"directionConditionalOnObservedArrowShape":true,"semanticDependencyOrCausalityEstablished":false}));strokes.push(witness);
 }Ok(Some(RecoveredBranch{edges,strokes,receipt:joint}))
}

pub(super) struct Recovery { pub edges:Vec<Value>, pub strokes:Vec<Value>, pub receipt:Value }
pub(super) fn recover(gray:&[u8],w:usize,h:usize,threshold:u8,tol:usize,nodes:&[Rect],contours:&[Option<&super::source_enclosed_anchors::Contour>],prior:&[Value],first_stroke_id:usize,memory:u64,c:&AtomicBool)->R<Recovery>{
    if gray.len()!=w.checked_mul(h).ok_or("E_RESOURCE: original source geodesic extent")?||gray.len()>u32::MAX as usize{return Err("E_INTEGRITY: original geodesic raster extent".into());}
    let mut result=Recovery{edges:vec![],strokes:vec![],receipt:Value::Null};
    if nodes.len()<2{return Ok(result);}
    let mut state=gray.iter().map(|&p|u8::from(p<=threshold)).collect::<Vec<_>>();
    // Remove only actual already observed framed region support. It may
    // otherwise join every incident connector through the same dark border.
    if contours.len()!=nodes.len(){return Err("E_INTEGRITY: original contour anchor inventory differs".into());}
    for (node,b) in nodes.iter().enumerate(){check(c)?;if let Some(contour)=contours[node]{for &i in &contour.inside{state[i as usize]=0;}for &i in &contour.boundary{state[i as usize]=0;for q in neighbors(i,w,h){if gray[q as usize]<=threshold{state[q as usize]=0;}}}continue;}
        let contains_child=nodes.iter().any(|q|q[0]>b[0]+tol&&q[1]>b[1]+tol&&q[2]+tol<b[2]&&q[3]+tol<b[3]);
        for y in b[1]..=b[3].min(h-1){let l=b[0].min(w-1);let r=b[2].min(w-1);if l>r{continue;}
            if !contains_child||y<=b[1]+1||y+1>=b[3]{state[y*w+l..=y*w+r].fill(0);}else{
                state[y*w+l..=y*w+(l+1).min(r)].fill(0);state[y*w+r.saturating_sub(1).max(l)..=y*w+r].fill(0);
            }
        }
    }
    let known=prior.iter().filter_map(|e|Some((e["candidateNodeIds"][0].as_u64()?as usize,e["candidateNodeIds"][1].as_u64()?as usize))).map(|(a,b)|(a.min(b),a.max(b))).collect::<BTreeSet<_>>();
    // An undirected prior connection does not answer terminal direction.
    // Re-observe the actual pixel path; retain it only if it contributes
    // independently qualified new direction rather than duplicate geometry.
    let informed=prior.iter().filter(|e|(!e["candidateFrom"].is_null()&&!e["candidateTo"].is_null())||e["actualConditionalTerminalDirection"]=="bidirectional-shape-evidence").filter_map(|e|Some((e["candidateNodeIds"][0].as_u64()?as usize,e["candidateNodeIds"][1].as_u64()?as usize))).map(|(a,b)|(a.min(b),a.max(b))).collect::<BTreeSet<_>>();
    let mut observed=0usize;let mut unqualified=0usize;let mut deferred=0usize;let mut witnesses=Vec::new();let mut receipt_bytes=0u64;let mut deferred_competing_receipts=0usize;
    // Sparse path/corridor maps are charged against the available source
    // working grant. Oversized components remain observed but unresolved.
    let component_grant=(memory.saturating_sub((gray.len()as u64).saturating_mul(7))/112).max(1)as usize;
    for start in 0..state.len(){if start%(w*16).max(1)==0{check(c)?;}if state[start]!=1{continue;}state[start]=3;let mut component=vec![start as u32];let mut cursor=0;let p=point(start as u32,w);let mut bounds=[p[0],p[1],p[0],p[1]];
        while cursor<component.len(){if cursor%1024==0{check(c)?;}let u=component[cursor];cursor+=1;let p=point(u,w);bounds=[bounds[0].min(p[0]),bounds[1].min(p[1]),bounds[2].max(p[0]),bounds[3].max(p[1])];for v in neighbors(u,w,h){if state[v as usize]==1{state[v as usize]=3;component.push(v);}}}
        let processed=(|| -> R<()> {
            if component.len()<8||distance([bounds[0],bounds[1]],[bounds[2],bounds[3]])<8.{return Ok(());}
            observed+=1;if component.len()>component_grant{deferred+=1;return Ok(());}
            let terminals=terminal_attachments(&state,gray,w,h,threshold,nodes,contours,bounds,tol,c)?;
            if terminals.len()<2{return Ok(());}
            if terminals.len()>2{
                if first_stroke_id.checked_add(result.strokes.len()).and_then(|n|n.checked_add(terminals.len()-1)).is_none(){deferred+=1;return Ok(());}
                if let Some(branch)=recover_branch(&state,gray,w,h,threshold,tol,&terminals,&component,first_stroke_id+result.strokes.len(),component_grant,c)?{
                    let cost=crate::resource::resident_bytes(&json!({"edges":branch.edges,"strokes":branch.strokes,"receipt":branch.receipt}))?.saturating_mul(2);
                    if receipt_bytes.saturating_add(cost)>memory/12{deferred+=1;return Ok(());}receipt_bytes+=cost;
                    // Independent directional witnesses for the whole network
                    // coexist with any prior pairwise observations; identical
                    // already-directed pairs needn't become a second edge.
                    for e in branch.edges{let a=e["candidateNodeIds"][0].as_u64().unwrap_or(0)as usize;let b=e["candidateNodeIds"][1].as_u64().unwrap_or(0)as usize;if !informed.contains(&(a.min(b),a.max(b))){result.edges.push(e);}}
                    result.strokes.extend(branch.strokes);witnesses.push(branch.receipt);return Ok(());
                }
                unqualified+=1;let witness=json!({"actualOriginalComponentPixelBounds":bounds,"actualOriginalForegroundComponentPixelCount":component.len(),"actualOriginalConnectedInkComponentSha256":pin_path(&component,gray),"actualCompetingMeasuredTerminalIds":terminals.keys().collect::<Vec<_>>(),"reason":"shared branch/merge direction not uniquely supported by complete original ink paths and measured terminal shapes; crossing remains unresolved"});let cost=crate::resource::resident_bytes(&witness)?.saturating_mul(2);if receipt_bytes.saturating_add(cost)<=memory/12{receipt_bytes+=cost;witnesses.push(witness);}else{deferred_competing_receipts+=1;}return Ok(());
            }
            if terminals.values().any(|a|!contact_unique(a,tol)){unqualified+=1;return Ok(());}
            let mut rows=terminals.iter();let (&a,aa)=rows.next().unwrap();let (&b,bb)=rows.next().unwrap();let key=(a.min(b),a.max(b));if informed.contains(&key){return Ok(());}
            if first_stroke_id.checked_add(result.strokes.len()).is_none(){deferred+=1;return Ok(());}
            let Some(path)=route(&state,w,h,aa,bb,c)? else {unqualified+=1;return Ok(());};
            if path.len()<8{unqualified+=1;return Ok(());}
            let Some(x)=aa.iter().find(|r|r.pixel==path[0])else{return Err("E_INTEGRITY: geodesic first actual attachment".into());};let Some(y)=bb.iter().find(|r|r.pixel==*path.last().unwrap())else{return Err("E_INTEGRITY: geodesic second actual attachment".into());};
            if tangent(&path,x,w,true).is_none()||tangent(&path,y,w,false).is_none(){unqualified+=1;return Ok(());}
            let width=sample_width(&path,gray,w,h,threshold);if width==0||path.len()<width.saturating_mul(3){unqualified+=1;return Ok(());}
            let covered=covered_ink(&path,&state,w,h,width,c)?;let outside=component.len().saturating_sub(covered);
            if outside>width.saturating_mul(2).max(2)&&outside.saturating_mul(100)>component.len().saturating_mul(3){unqualified+=1;let witness=json!({"actualOriginalComponentPixelBounds":bounds,"actualCompetingMeasuredTerminalIds":[a,b],"actualOriginalForegroundComponentPixelCount":component.len(),"actualOriginalGeodesicCorridorCoverage":covered,"actualUnexplainedForegroundPixelCount":outside,"reason":"geodesic does not account for original connected ink; loop, branch or crossing unresolved"});let cost=crate::resource::resident_bytes(&witness)?.saturating_mul(2);if receipt_bytes.saturating_add(cost)<=memory/12{receipt_bytes+=cost;witnesses.push(witness);}else{deferred_competing_receipts+=1;}return Ok(());}
            let arrow0=terminal_shape(gray,w,h,threshold,&path,x,true,width,tol);let arrow1=terminal_shape(gray,w,h,threshold,&path,y,false,width,tol);
            let h0=arrow0.as_ref().is_some_and(|v|v["conditionalUniqueMeasuredTerminalArrowShape"]==true);let h1=arrow1.as_ref().is_some_and(|v|v["conditionalUniqueMeasuredTerminalArrowShape"]==true);
            let (from,to,direction)=match(h0,h1,arrow0.is_none(),arrow1.is_none()){
                (true,false,_,true)=>(Some(b),Some(a),"toward-first-terminal-shape-evidence"),
                (false,true,true,_)=>(Some(a),Some(b),"toward-second-terminal-shape-evidence"),
                (true,true,_,_)=>(None,None,"bidirectional-shape-evidence"),
                (false,false,true,true)=>(None,None,"no-distinct-terminal-shape-direction-observed"),
                _=>(None,None,"ambiguous-terminal-shape-direction"),
            };
            if known.contains(&key)&&from.is_none()&&to.is_none()&&direction!="bidirectional-shape-evidence"{return Ok(());}
            let id=first_stroke_id+result.strokes.len();let endpoints=[point(path[0],w),point(*path.last().unwrap(),w)];
            let witness=json!({"strokeId":id,"pixelEndpoints":endpoints,"originalPixelEndpoints":endpoints,"darkSourcePixelSupport":path.len(),"sourceStrokeThickness":width,"actualSourceStrokeGeometry":"original-contiguous-pixel-geodesic-not-straight-line","actualOriginalPixelGeodesicStart":endpoints[0],"actualOriginalEightConnectedStepRunSpans":path_directions(&path,w),"actualOriginalPixelGeodesicAndInkSha256":pin_path(&path,gray),"actualOriginalPixelGeodesicLength":path_length(&path,w),"actualOriginalConnectedInkComponentSha256":pin_path(&component,gray),"actualOriginalForegroundComponentPixelCount":component.len(),"actualOriginalGeodesicCorridorCoveragePixelCount":covered,"actualUnexplainedOriginalForegroundPixels":outside,"actualOriginalFrameTerminalAttachments":[contact_receipt(x,gray,w),contact_receipt(y,gray,w)],"actualBothFrameTerminalsHaveContinuousOriginalInkBridge":true,"actualNonAxisAndCurvedPathsAdmitted":true,"physicalOrSemanticConnectivityEstablished":false});
            let cost=crate::resource::resident_bytes(&witness)?.saturating_mul(4).saturating_add(4096);if receipt_bytes.saturating_add(cost)>memory/12{deferred+=1;return Ok(());}receipt_bytes+=cost;result.strokes.push(witness.clone());
            result.edges.push(json!({"candidateNodeIds":[a,b],"candidateFrom":from,"candidateTo":to,"terminal0ArrowShapeWitness":if h0{arrow0.clone().unwrap_or(Value::Null)}else{Value::Null},"terminal1ArrowShapeWitness":if h1{arrow1.clone().unwrap_or(Value::Null)}else{Value::Null},"actualTerminal0CompetingArrowShapeEvidence":arrow0,"actualTerminal1CompetingArrowShapeEvidence":arrow1,"actualConditionalTerminalDirection":direction,"originalStrokeWitnesses":[witness],"actualOriginalArbitraryPixelPathConnection":true,"directionConditionalOnObservedArrowShape":true,"semanticDependencyOrCausalityEstablished":false}));
            Ok(())
        })();
        for &i in &component{state[i as usize]=2;}processed?;
    }
    result.receipt=json!({"schema":"asterion.control.original-pixel-geodesic-connector-recovery/1","actualSourceForegroundComponentCount":observed,"actualAdmittedOriginalGeodesicConnections":result.edges.len(),"actualUnqualifiedOriginalInkComponents":unqualified,"actualResourceDeferredOriginalInkComponents":deferred,"actualCompetingOriginalInkComponentEvidence":witnesses,"actualResourceDeferredCompetingOriginalInkReceipts":deferred_competing_receipts,"actualAxisAlignedRunRequirementRemoved":true,"actualNoSemanticOrPhysicalGraphTruthEstablished":true});
    Ok(result)
}
