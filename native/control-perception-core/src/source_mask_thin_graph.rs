//! Exact digital membership topology reduction, not a physical object skeleton.
//! Local simple-point deletion preserves the foreground-four/background-eight
//! digital topology. The complete result is independently re-counted before
//! an observed branch-path graph can be admitted.
use super::*;
use std::collections::{BTreeSet,VecDeque};
use sha2::{Digest,Sha256};
const SCHEMA:&str="asterion.control.original-visible-membership-branch-graph/1";
fn digest(v:&Value)->String{format!("{:x}",Sha256::digest(serde_json::to_vec(v).unwrap_or_default()))}
fn deferred(state:&str)->Value{json!({"schema":SCHEMA,"state":state,"actualCompleteVisibleMembershipBranchGraphEstablished":false,"actualDeferredOrOpenGraphNotEmptyStructure":true,"physicalObjectSkeletonEstablished":false})}
fn alloc<T:Clone>(n:usize,v:T)->R<Vec<T>>{let mut a=Vec::new();a.try_reserve_exact(n).map_err(|_|"E_RESOURCE: original visible branch graph allocation".to_owned())?;a.resize(n,v);Ok(a)}
fn step(i:usize,d:usize,w:usize,h:usize)->Option<usize>{let(x,y)=(i%w,i/w);match d{0 if y>0=>Some(i-w),1 if x+1<w=>Some(i+1),2 if y+1<h=>Some(i+w),3 if x>0=>Some(i-1),_=>None}}
fn degree(mask:&[u8],i:usize,w:usize,h:usize)->usize{(0..4).filter(|&d|step(i,d,w,h).is_some_and(|j|mask[j]!=0)).count()}
fn charge(work:&mut u64,n:u64)->bool{if *work<n{false}else{*work-=n;true}}
fn ring(i:usize,w:usize)->[usize;8]{[i-w-1,i-w,i-w+1,i-1,i+1,i+w-1,i+w,i+w+1]}
fn adjacent(a:usize,b:usize,eight:bool)->bool{let positions=[(0i32,0i32),(1,0),(2,0),(0,1),(2,1),(0,2),(1,2),(2,2)];let d=(positions[a].0-positions[b].0).abs();let e=(positions[a].1-positions[b].1).abs();if eight{d.max(e)==1}else{d+e==1}}
fn ring_components(mask:[bool;8],eight:bool,cardinal_only:bool)->usize{
 let mut visited=[false;8];let mut result=0;
 for i in 0..8{if visited[i]||!mask[i]{continue;}let mut stack=[0usize;8];stack[0]=i;let mut n=1usize;let mut touches=false;visited[i]=true;while n>0{n-=1;let a=stack[n];touches|=matches!(a,1|3|4|6);for b in 0..8{if mask[b]&&!visited[b]&&adjacent(a,b,eight){visited[b]=true;stack[n]=b;n+=1;}}}if !cardinal_only||touches{result+=1;}}
 result
}
fn simple(mask:&[u8],i:usize,w:usize,h:usize)->bool{
 if mask[i]==0||i%w==0||i%w+1==w||i/w==0||i/w+1==h||degree(mask,i,w,h)<=1{return false;}
 let n=ring(i,w).map(|p|mask[p]!=0);
 // A central foreground point touches cardinal neighbours only. The
 // complement uses all eight neighbours. Never create a new closed hole.
 ring_components(n,false,true)==1&&ring_components(n.map(|v|!v),true,false)==1
}
fn topology(mask:&[u8],w:usize,h:usize,work:&mut u64,c:&AtomicBool)->R<Option<(u64,u64)>>{
 let mut seen=alloc(mask.len(),false)?;let mut q=VecDeque::new();q.try_reserve(mask.len()).map_err(|_|"E_RESOURCE: branch topology queue".to_owned())?;
 let mut foreground=0u64;let mut enclosed=0u64;
 for i in 0..mask.len(){if i%4096==0{check(c)?;}if seen[i]{continue;}let value=mask[i];seen[i]=true;q.push_back(i);let mut exterior=false;
  let mut traversed=0u64;while let Some(p)=q.pop_front(){traversed+=1;if traversed%4096==0{check(c)?;}if !charge(work,if value==0{8}else{4}){return Ok(None);}let(x,y)=(p%w,p/w);exterior|=x==0||y==0||x+1==w||y+1==h;
   for d in 0..4{if let Some(j)=step(p,d,w,h){if !seen[j]&&mask[j]==value{seen[j]=true;q.push_back(j);}}}
   if value==0{for(dx,dy)in [(-1isize,-1isize),(1,-1),(-1,1),(1,1)]{if let(Some(nx),Some(ny))=(x.checked_add_signed(dx),y.checked_add_signed(dy)){if nx<w&&ny<h{let j=ny*w+nx;if !seen[j]&&mask[j]==0{seen[j]=true;q.push_back(j);}}}}}
  }
  if value!=0{foreground+=1;}else if !exterior{enclosed+=1;}
 }Ok(Some((foreground,enclosed)))
}
fn path(mask:&[u8],used:&mut[u8],start:usize,initial:usize,w:usize,h:usize,work:&mut u64,c:&AtomicBool)->R<Option<Vec<usize>>>{
 let mut p=vec![start];let(mut at,mut d)=(start,initial);
 loop{if !charge(work,4){return Ok(None);}if p.len()%4096==0{check(c)?;}let Some(next)=step(at,d,w,h)else{return Err("E_INTEGRITY: observed path edge".into());};if mask[next]==0||used[at]&(1<<d)!=0{return Err("E_INTEGRITY: observed path repeated edge".into());}used[at]|=1<<d;used[next]|=1<<((d+2)%4);p.push(next);if next==start||degree(mask,next,w,h)!=2{break;}
  let Some(dir)=(0..4).find(|&dd|dd!=(d+2)%4&&step(next,dd,w,h).is_some_and(|j|mask[j]!=0))else{return Err("E_INTEGRITY: observed path interior".into());};at=next;d=dir;
 }Ok(Some(p))
}
pub(super) fn measure(rows:&[Vec<Span>],bbox:[usize;4],area:u64,components:u64,holes:u64,binding:&Value,work:&mut u64,memory:u64,c:&AtomicBool)->R<Value>{
 let w=bbox[2].checked_sub(bbox[0]).and_then(|v|v.checked_add(2)).ok_or("E_RESOURCE: branch width")?;let h=bbox[3].checked_sub(bbox[1]).and_then(|v|v.checked_add(2)).ok_or("E_RESOURCE: branch height")?;let n=w.checked_mul(h).ok_or("E_RESOURCE: branch extent")?;
 if (n as u64).saturating_mul(96)>memory||(n as u64).saturating_mul(18)>*work{return Ok(deferred("resource-deferred-visible-membership-graph"));}
 let mut mask=alloc(n,0u8)?;let mut original=0u64;
 for(y,row)in rows.iter().enumerate().take(bbox[3]).skip(bbox[1]){check(c)?;for &(l,r)in row{if l<bbox[0]||r>bbox[2]||l>=r{return Err("E_INTEGRITY: observed branch source membership span".into());}let at=(y-bbox[1]+1)*w+(l-bbox[0]+1);if mask[at..at+r-l].iter().any(|&v|v!=0){return Err("E_INTEGRITY: overlapping branch source membership".into());}mask[at..at+r-l].fill(1);original+=(r-l)as u64;}}
 if original!=area{return Err("E_INTEGRITY: original branch source area".into());}
 let mut distance=alloc(n,u32::MAX)?;let mut q=VecDeque::new();q.try_reserve(n).map_err(|_|"E_RESOURCE: observed branch boundary queue".to_owned())?;
 for i in 0..n{if i%4096==0{check(c)?;}if mask[i]==0{distance[i]=0;q.push_back(i);}}
 while let Some(i)=q.pop_front(){if !charge(work,4){return Ok(deferred("resource-deferred-visible-boundary-distance"));}for d in 0..4{if let Some(j)=step(i,d,w,h){if distance[j]==u32::MAX{distance[j]=distance[i].saturating_add(1);q.push_back(j);}}}}
 let mut queue=BTreeSet::<(u32,usize)>::new();for i in 0..n{if mask[i]!=0&&degree(&mask,i,w,h)<4{queue.insert((distance[i],i));}}
 let(mut removed,mut attempted)=(0u64,0u64);while let Some((_,i))=queue.pop_first(){attempted+=1;if !charge(work,72){return Ok(deferred("resource-deferred-visible-topology-reduction"));}if attempted%1024==0{check(c)?;}if !simple(&mask,i,w,h){continue;}mask[i]=0;removed+=1;for j in ring(i,w){if mask[j]!=0{queue.insert((distance[j],j));}}}
 // Independent observation of complete reduced foreground/complement.
 let Some((actual_components,actual_holes))=topology(&mask,w,h,work,c)?else{return Ok(deferred("resource-deferred-independent-visible-topology-check"));};if (actual_components,actual_holes)!=(components,holes){return Ok(deferred("unresolved-digital-topology-preservation"));}
 let mut vertices=Vec::<[u64;2]>::new();let mut paths=Vec::<Vec<usize>>::new();let mut used=alloc(n,0u8)?;let mut pixels=0u64;
 for i in 0..n{if mask[i]==0{continue;}if !charge(work,4){return Ok(deferred("resource-deferred-visible-path-inventory"));}let deg=degree(&mask,i,w,h);pixels+=1;if deg==2{continue;}vertices.push([i as u64,deg as u64]);for d in 0..4{if step(i,d,w,h).is_some_and(|j|mask[j]!=0)&&used[i]&(1<<d)==0{let Some(p)=path(&mask,&mut used,i,d,w,h,work,c)?else{return Ok(deferred("resource-deferred-visible-path-trace"));};paths.push(p);}}}
 // All-degree-two components are genuine graph cycles; choose a source
 // coordinate anchor, never pretend a physical junction was observed.
 for i in 0..n{if mask[i]==0{continue;}let deg=degree(&mask,i,w,h);if used[i].count_ones()as usize==deg{continue;}if deg!=2{return Err("E_INTEGRITY: untraced observed graph vertex edge".into());}vertices.push([i as u64,2]);for d in 0..4{if step(i,d,w,h).is_some_and(|j|mask[j]!=0)&&used[i]&(1<<d)==0{let Some(p)=path(&mask,&mut used,i,d,w,h,work,c)?else{return Ok(deferred("resource-deferred-visible-cycle-trace"));};paths.push(p);}}}
 if pixels.checked_add(removed)!=Some(area){return Err("E_INTEGRITY: visible graph member accounting".into());}
 vertices.sort_unstable();let edge_count=paths.iter().map(|p|p.len().saturating_sub(1)as u64).sum::<u64>();let mut receipt=json!({"schema":SCHEMA,"state":"source-qualified-digital-branch-graph","actualCompleteVisibleMembershipBranchGraphEstablished":true,"actualOriginalMembershipDistanceBinding":binding,"actualOriginalMembershipBounds":bbox,"actualVisibleBranchGraphPaddedGridExtent":[w,h],"actualOriginalForegroundFourConnectivity":true,"actualOriginalComplementEightConnectivity":true,"actualOriginalVisibleMemberCount":area,"actualRetainedVisibleMemberCount":pixels,"actualRemovedVisibleMemberCount":removed,"actualIndependentlyObservedReducedForegroundComponentCount":actual_components,"actualIndependentlyObservedReducedEnclosedComplementCount":actual_holes,"actualVisibleGraphVertices":vertices,"actualCompleteVisibleGraphPaths":paths,"actualObservedGraphCardinalEdgeCount":edge_count,"actualSourceBoundaryDistanceUsedOnlyForDeletionOrder":true,"actualGraphSourcePixelsNotAnInferredUnseenBoundary":true,"physicalObjectSkeletonEstablished":false});receipt["actualVisibleBranchGraphReceiptSha256"]=json!(digest(&receipt));Ok(receipt)
}
/// Structural receipt validation checks complete path adjacency, unique
/// source occurrences and every implied surviving cardinal edge. It does
/// not infer shape where a resource grant or open observation deferred it.
pub(super) fn features(v:&Value,bbox:&Value,binding:&Value,area:u64,components:u64,holes:u64)->Option<BTreeMap<String,f64>>{
 if v["schema"]!=SCHEMA||v["actualCompleteVisibleMembershipBranchGraphEstablished"]!=true||v["actualOriginalMembershipBounds"]!=*bbox||v["actualOriginalMembershipDistanceBinding"]!=*binding||v["actualOriginalVisibleMemberCount"]!=area||v["actualIndependentlyObservedReducedForegroundComponentCount"]!=components||v["actualIndependentlyObservedReducedEnclosedComplementCount"]!=holes||v["physicalObjectSkeletonEstablished"]!=false{return None;}
 let mut payload=v.clone();let sha=payload.as_object_mut()?.remove("actualVisibleBranchGraphReceiptSha256")?;if sha.as_str()!=Some(digest(&payload).as_str()){return None;}
 let b:[usize;4]=serde_json::from_value(bbox.clone()).ok()?;let [w,h]:[usize;2]=serde_json::from_value(v["actualVisibleBranchGraphPaddedGridExtent"].clone()).ok()?;if [w,h]!=[b[2].checked_sub(b[0])?.checked_add(2)?,b[3].checked_sub(b[1])?.checked_add(2)?]||w<3||h<3{return None;}
 let n=w.checked_mul(h)?;let inside=|i:usize|i<n&&i%w>0&&i%w+1<w&&i/w>0&&i/w+1<h;
 let vertices:Vec<[usize;2]>=serde_json::from_value(v["actualVisibleGraphVertices"].clone()).ok()?;let paths:Vec<Vec<usize>>=serde_json::from_value(v["actualCompleteVisibleGraphPaths"].clone()).ok()?;let mut members=BTreeSet::<usize>::new();let mut edges=BTreeSet::<(usize,usize)>::new();let mut nodes=BTreeMap::<usize,usize>::new();
 for [i,d] in vertices{if !inside(i)||d>4||nodes.insert(i,d).is_some(){return None;}members.insert(i);}
 for p in &paths{if p.len()<2||!nodes.contains_key(p.first()?)||!nodes.contains_key(p.last()?){return None;}for (k,&i)in p.iter().enumerate(){if !inside(i)||k>0&&k+1<p.len()&&nodes.contains_key(&i){return None;}members.insert(i);}for a in p.windows(2){if !(0..4).any(|d|step(a[0],d,w,h)==Some(a[1]))||!edges.insert((a[0].min(a[1]),a[0].max(a[1]))){return None;}}}
 let pixels=members.len()as u64;if v["actualRetainedVisibleMemberCount"]!=pixels||pixels.checked_add(v["actualRemovedVisibleMemberCount"].as_u64()?)?!=area||v["actualObservedGraphCardinalEdgeCount"]!=edges.len()as u64{return None;}
 for &i in &members{let mut adjacent=0usize;for d in 0..4{if let Some(j)=step(i,d,w,h).filter(|j|members.contains(j)){adjacent+=1;if !edges.contains(&(i.min(j),i.max(j))){return None;}}}if let Some(&degree)=nodes.get(&i){if degree!=adjacent{return None;}}else if adjacent!=2{return None;}}
 let endpoints=nodes.values().filter(|&&d|d==1).count()as u64;let junctions=nodes.values().filter(|&&d|d>2).count()as u64;let isolated=nodes.values().filter(|&&d|d==0).count()as u64;let mut visited=BTreeSet::<usize>::new();let mut found_components=0u64;for &start in &members{if !visited.insert(start){continue;}found_components+=1;let mut pending=vec![start];while let Some(i)=pending.pop(){for d in 0..4{if let Some(j)=step(i,d,w,h).filter(|j|members.contains(j)){if visited.insert(j){pending.push(j);}}}}}if found_components!=components{return None;}let mut closed_anchors=BTreeMap::<usize,usize>::new();for p in &paths{if p.first()==p.last(){*closed_anchors.entry(*p.first()?).or_default()+=1;}}for (&i,&d)in &nodes{if d==2&&closed_anchors.get(&i)!=Some(&1){return None;}}let cycles=(edges.len()as u64).checked_add(components)?.checked_sub(pixels)?;let enc=|x:u64|x as f64/(1.+x as f64);let norm=(area as f64).sqrt().max(1.);let mut out=BTreeMap::new();for(k,x)in [("endpoint-count",enc(endpoints)),("junction-count",enc(junctions)),("isolated-point-count",enc(isolated)),("cardinal-graph-cycle-rank",enc(cycles)),("path-count",enc(paths.len()as u64)),("branch-length",((edges.len()as f64)/norm).tanh()),("retained-member-fraction",pixels as f64/(area.max(1)as f64))]{out.insert(format!("composition:original-mask-visible-branch-graph:{k}"),x);}Some(out)
}
pub(super) fn unavailable()->Value{deferred("unresolved-open-original-observer-membership")}

