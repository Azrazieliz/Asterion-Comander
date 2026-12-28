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
    let mut widths=Vec::new();let n=path.len();let stride=(n/64).max(1);let end=(n/8).max(2);
    for i in (end..n.saturating_sub(end)).step_by(stride){let a=point(path[i.saturating_sub(3)],w);let b=point(path[(i+3).min(n-1)],w);let p=point(path[i],w);let dx=b[0]as f64-a[0]as f64;let dy=b[1]as f64-a[1]as f64;let d=dx.hypot(dy);if d<1.0{continue;}let normal=[-dy/d,dx/d];let mut width=1;
        for s in [-1.,1.]{let mut previous=p;for k in 1..=16{let x=(p[0]as f64+s*normal[0]*k as f64).round()as isize;let y=(p[1]as f64+s*normal[1]*k as f64).round()as isize;if x<0||y<0||x as usize>=w||y as usize>=h{break;}let q=[x as usize,y as usize];if gray[q[1]*w+q[0]]>threshold{break;}if q!=previous{width+=1;previous=q;}}}widths.push(width);
    }widths.sort_unstable();widths.get(widths.len()/2).copied().unwrap_or(0)
}
/// A geodesic through a broad dark region or a crossing with a long
/// unrepresented branch is not a two-terminal connector. Traverse the actual
/// component only within a source-width corridor of the path, allowing local
/// terminal arrow wings. A flood through the whole component is not evidence.
fn covered_ink(path:&[u32],state:&[u8],w:usize,h:usize,width:usize,c:&AtomicBool)->R<usize>{
    let n=path.len();let end=(n/6).clamp(5,28);let inner=(width+2).min(16) as u8;let outer=(width*3+6).min(24) as u8;
    let mut remaining=HashMap::<u32,u8>::new();let mut queue=VecDeque::new();
    for (i,&p) in path.iter().enumerate(){let r=if i<end||n-1-i<end{outer}else{inner};remaining.insert(p,r);queue.push_back((p,r));}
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

pub(super) struct Recovery { pub edges:Vec<Value>, pub strokes:Vec<Value>, pub receipt:Value }
pub(super) fn recover(gray:&[u8],w:usize,h:usize,threshold:u8,tol:usize,nodes:&[Rect],contours:&[Option<&super::source_enclosed_anchors::Contour>],prior:&[Value],first_stroke_id:usize,memory:u64,c:&AtomicBool)->R<Recovery>{
    if gray.len()!=w.checked_mul(h).ok_or("E_RESOURCE: original source geodesic extent")?||gray.len()>u32::MAX as usize{return Err("E_INTEGRITY: original geodesic raster extent".into());}
    let mut result=Recovery{edges:vec![],strokes:vec![],receipt:Value::Null};
    if nodes.len()<2||first_stroke_id>=2048{return Ok(result);}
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
    let informed=prior.iter().filter_map(|e|Some((e["candidateNodeIds"][0].as_u64()?as usize,e["candidateNodeIds"][1].as_u64()?as usize))).map(|(a,b)|(a.min(b),a.max(b))).collect::<BTreeSet<_>>();
    let mut observed=0usize;let mut unqualified=0usize;let mut deferred=0usize;let mut witnesses=Vec::new();let mut receipt_bytes=0u64;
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
            if terminals.len()!=2||terminals.values().any(|a|!contact_unique(a,tol)){
                unqualified+=1;if witnesses.len()<64{witnesses.push(json!({"actualOriginalComponentPixelBounds":bounds,"actualOriginalForegroundComponentPixelCount":component.len(),"actualOriginalConnectedInkComponentSha256":pin_path(&component,gray),"actualCompetingMeasuredTerminalIds":terminals.keys().collect::<Vec<_>>(),"reason":"multiple terminals or separated competing attachments; crossing and branching remain unresolved"}));}return Ok(());
            }
            let mut rows=terminals.iter();let (&a,aa)=rows.next().unwrap();let (&b,bb)=rows.next().unwrap();let key=(a.min(b),a.max(b));if informed.contains(&key){return Ok(());}
            if first_stroke_id+result.strokes.len()>=2048{deferred+=1;return Ok(());}
            let Some(path)=route(&state,w,h,aa,bb,c)? else {unqualified+=1;return Ok(());};
            if path.len()<8{unqualified+=1;return Ok(());}
            let Some(x)=aa.iter().find(|r|r.pixel==path[0])else{return Err("E_INTEGRITY: geodesic first actual attachment".into());};let Some(y)=bb.iter().find(|r|r.pixel==*path.last().unwrap())else{return Err("E_INTEGRITY: geodesic second actual attachment".into());};
            if tangent(&path,x,w,true).is_none()||tangent(&path,y,w,false).is_none(){unqualified+=1;return Ok(());}
            let width=sample_width(&path,gray,w,h,threshold);if width==0||width>12||path.len()<width*3{unqualified+=1;return Ok(());}
            let covered=covered_ink(&path,&state,w,h,width,c)?;let outside=component.len().saturating_sub(covered);
            if outside>width.saturating_mul(2).max(2)&&outside.saturating_mul(100)>component.len().saturating_mul(3){unqualified+=1;if witnesses.len()<64{witnesses.push(json!({"actualOriginalComponentPixelBounds":bounds,"actualCompetingMeasuredTerminalIds":[a,b],"actualOriginalForegroundComponentPixelCount":component.len(),"actualOriginalGeodesicCorridorCoverage":covered,"actualUnexplainedForegroundPixelCount":outside,"reason":"geodesic does not account for original connected ink; loop, branch or crossing unresolved"}));}return Ok(());}
            let arrow0=terminal_shape(gray,w,h,threshold,&path,x,true,width,tol);let arrow1=terminal_shape(gray,w,h,threshold,&path,y,false,width,tol);
            let h0=arrow0.as_ref().is_some_and(|v|v["conditionalUniqueMeasuredTerminalArrowShape"]==true);let h1=arrow1.as_ref().is_some_and(|v|v["conditionalUniqueMeasuredTerminalArrowShape"]==true);
            let (from,to,direction)=match(h0,h1,arrow0.is_none(),arrow1.is_none()){
                (true,false,_,true)=>(Some(b),Some(a),"toward-first-terminal-shape-evidence"),
                (false,true,true,_)=>(Some(a),Some(b),"toward-second-terminal-shape-evidence"),
                (true,true,_,_)=>(None,None,"bidirectional-shape-evidence"),
                (false,false,true,true)=>(None,None,"no-distinct-terminal-shape-direction-observed"),
                _=>(None,None,"ambiguous-terminal-shape-direction"),
            };
            let id=first_stroke_id+result.strokes.len();let endpoints=[point(path[0],w),point(*path.last().unwrap(),w)];
            let witness=json!({"strokeId":id,"pixelEndpoints":endpoints,"originalPixelEndpoints":endpoints,"darkSourcePixelSupport":path.len(),"sourceStrokeThickness":width,"actualSourceStrokeGeometry":"original-contiguous-pixel-geodesic-not-straight-line","actualOriginalPixelGeodesicStart":endpoints[0],"actualOriginalEightConnectedStepRunSpans":path_directions(&path,w),"actualOriginalPixelGeodesicAndInkSha256":pin_path(&path,gray),"actualOriginalPixelGeodesicLength":path_length(&path,w),"actualOriginalConnectedInkComponentSha256":pin_path(&component,gray),"actualOriginalForegroundComponentPixelCount":component.len(),"actualOriginalGeodesicCorridorCoveragePixelCount":covered,"actualUnexplainedOriginalForegroundPixels":outside,"actualOriginalFrameTerminalAttachments":[contact_receipt(x,gray,w),contact_receipt(y,gray,w)],"actualBothFrameTerminalsHaveContinuousOriginalInkBridge":true,"actualNonAxisAndCurvedPathsAdmitted":true,"physicalOrSemanticConnectivityEstablished":false});
            let cost=crate::resource::resident_bytes(&witness)?.saturating_mul(4).saturating_add(4096);if receipt_bytes.saturating_add(cost)>memory/12{deferred+=1;return Ok(());}receipt_bytes+=cost;result.strokes.push(witness.clone());
            result.edges.push(json!({"candidateNodeIds":[a,b],"candidateFrom":from,"candidateTo":to,"terminal0ArrowShapeWitness":if h0{arrow0.clone().unwrap_or(Value::Null)}else{Value::Null},"terminal1ArrowShapeWitness":if h1{arrow1.clone().unwrap_or(Value::Null)}else{Value::Null},"actualTerminal0CompetingArrowShapeEvidence":arrow0,"actualTerminal1CompetingArrowShapeEvidence":arrow1,"actualConditionalTerminalDirection":direction,"originalStrokeWitnesses":[witness],"actualOriginalArbitraryPixelPathConnection":true,"directionConditionalOnObservedArrowShape":true,"semanticDependencyOrCausalityEstablished":false}));
            Ok(())
        })();
        for &i in &component{state[i as usize]=2;}processed?;
    }
    result.receipt=json!({"schema":"asterion.control.original-pixel-geodesic-connector-recovery/1","actualSourceForegroundComponentCount":observed,"actualAdmittedOriginalGeodesicConnections":result.edges.len(),"actualUnqualifiedOriginalInkComponents":unqualified,"actualResourceDeferredOriginalInkComponents":deferred,"actualCompetingOriginalInkComponentEvidence":witnesses,"actualAxisAlignedRunRequirementRemoved":true,"actualNoSemanticOrPhysicalGraphTruthEstablished":true});
    Ok(result)
}
