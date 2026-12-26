//! Candidate diagram hyperedge recovery from actual source strokes. A branch
//! is not a two-terminal path, and a crossing is not necessarily a branch.
//! Inspect original dark support at contact points and preserve explicit
//! alternative interpretations for undecorated crossed interior strokes.
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;type P=[usize;2];type Rect=[usize;4];
fn check(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: source diagram branch context".into())}else{Ok(())}}
fn pin(v:&[u8])->String{format!("{:x}",Sha256::digest(v))}
#[derive(Clone,Copy)]struct Stroke{id:u64,a:P,b:P,thick:usize}
impl Stroke{fn horizontal(self)->bool{self.a[1]==self.b[1]}fn range(self)->[usize;2]{let k=usize::from(!self.horizontal());[self.a[k].min(self.b[k]),self.a[k].max(self.b[k])]}fn line(self)->usize{self.a[usize::from(self.horizontal())]}fn axis(self)->usize{usize::from(!self.horizontal())}}
fn stroke(r:&Value,w:usize,h:usize)->Option<Stroke>{let [a,b]:[P;2]=serde_json::from_value(r["pixelEndpoints"].clone()).ok()?;let id=r["strokeId"].as_u64()?;let thick=r["sourceStrokeThickness"].as_u64()?as usize;if thick==0||thick>12||a[0]>=w||b[0]>=w||a[1]>=h||b[1]>=h||!(a[0]==b[0]||a[1]==b[1])||a==b{return None;}Some(Stroke{id,a,b,thick})}
fn dark(gray:&[u8],w:usize,h:usize,x:isize,y:isize)->bool{x>=0&&y>=0&&(x as usize)<w&&(y as usize)<h&&gray[y as usize*w+x as usize]<160}
fn contact_point(a:Stroke,b:Stroke,tol:usize)->Option<(P,bool,bool)>{
 if a.horizontal()==b.horizontal(){if a.line().abs_diff(b.line())>tol{return None;}let ar=a.range();let br=b.range();if ar[0]>br[1].saturating_add(tol)||br[0]>ar[1].saturating_add(tol){return None;}let along=(ar[0].max(br[0])+ar[1].min(br[1]))/2;let mut p=[0;2];p[a.axis()]=along;p[1-a.axis()]=(a.line()+b.line())/2;return Some((p,true,true));}
 let (h,v)=if a.horizontal(){(a,b)}else{(b,a)};let q=[v.line(),h.line()];let hr=h.range();let vr=v.range();
 if q[0].saturating_add(tol)<hr[0]||q[0]>hr[1].saturating_add(tol)||q[1].saturating_add(tol)<vr[0]||q[1]>vr[1].saturating_add(tol){return None;}
 let endpoint=|s:Stroke|{let r=s.range();let k=q[s.axis()];k.abs_diff(r[0]).min(k.abs_diff(r[1]))<=tol+1};
 Some((q,endpoint(a),endpoint(b)))
}
fn intersection_support(gray:&[u8],w:usize,h:usize,p:P,a:Stroke,b:Stroke)->(usize,usize,usize,usize){
 let radius=(a.thick.max(b.thick)+3).clamp(3,10)as isize;let arm=(a.thick.max(b.thick)/2+1).min(5)as isize;let mut dark_count=0;let mut total=0;let mut off_axis=0;let mut off_dark=0;
 for dy in -radius..=radius{for dx in -radius..=radius{if dx*dx+dy*dy>radius*radius{continue;}let x=p[0]as isize+dx;let y=p[1]as isize+dy;if x<0||y<0||x>=w as isize||y>=h as isize{continue;}total+=1;let hit=dark(gray,w,h,x,y);dark_count+=usize::from(hit);if dx.abs()>arm&&dy.abs()>arm{off_axis+=1;off_dark+=usize::from(hit);}}}(dark_count,total,off_dark,off_axis)
}
fn terminal_touch(s:Stroke,b:Rect,tol:usize)->bool{let dist=|p:P|{if p[0]>=b[0]&&p[0]<=b[2]&&p[1]>=b[1]&&p[1]<=b[3]{p[0].abs_diff(b[0]).min(p[0].abs_diff(b[2])).min(p[1].abs_diff(b[1])).min(p[1].abs_diff(b[3]))}else{b[0].saturating_sub(p[0])+p[0].saturating_sub(b[2])+b[1].saturating_sub(p[1])+p[1].saturating_sub(b[3])}};dist(s.a)<=tol||dist(s.b)<=tol}
fn components(n:usize,edges:&[(usize,usize)])->Vec<Vec<usize>>{let mut p=(0..n).collect::<Vec<_>>();fn root(p:&mut[usize],mut i:usize)->usize{while p[i]!=i{p[i]=p[p[i]];i=p[i];}i}for&(a,b)in edges{let a=root(&mut p,a);let b=root(&mut p,b);p[a]=b;}let mut groups=BTreeMap::<usize,Vec<usize>>::new();for i in 0..n{groups.entry(root(&mut p,i)).or_default().push(i);}groups.into_values().collect()}
fn terminal_groups(groups:&[Vec<usize>],strokes:&[Stroke],terminal:&BTreeMap<u64,Vec<usize>>)->Vec<Value>{let mut out=Vec::new();for ids in groups{let ts=terminal.iter().filter(|(_,r)|r.iter().any(|i|ids.contains(i))).map(|(&id,_)|id).collect::<Vec<_>>();if ts.len()>=2{out.push(json!({"conditionalConnectedTerminalNodeIds":ts,"actualSupportingStrokeIds":ids.iter().map(|&i|strokes[i].id).collect::<Vec<_>>(),"sourceDiagramSemanticOrPhysicalConnectionVerified":false}));}}out}
/// Re-evaluate only actual ambiguous networks already admitted by the
/// original diagram parser, under the same raster pin. The less-connected
/// interpretation treats undecorated X crossings as nonjunctions; the other
/// interpretation allows them to join. Actual marked junctions and T-contact
/// witnesses appear in both. This can recover genuine fan-in/fan-out topology
/// without copying labels from a template or asserting semantics.
pub fn infer(page:&Value,gray:&[u8],w:usize,h:usize,c:&AtomicBool)->R<Value>{
 if gray.len()!=w.checked_mul(h).ok_or("E_RESOURCE: diagram source extent")?||page["originalRasterSha256"]!=pin(gray){return Err("E_REVISION: original diagram branch raster".into());}
 let tol=(w.min(h)/250).clamp(2,7);let nodes=page["sourceFramedNodeCandidates"].as_array().cloned().unwrap_or_default();let mut result=Vec::new();
 for (index,network) in page["ambiguousConnectionNetworks"].as_array().into_iter().flatten().take(24).enumerate(){check(c)?;let mut strokes=Vec::new();for r in network["originalStrokeWitnesses"].as_array().into_iter().flatten().take(128){if let Some(s)=stroke(r,w,h){strokes.push(s);}}if strokes.len()<2{continue;}
 let mut terms=BTreeMap::<u64,Vec<usize>>::new();for id in network["competingTerminalNodeIds"].as_array().into_iter().flatten().filter_map(Value::as_u64){let Some(node)=nodes.iter().find(|r|r["nodeId"]==id)else{continue;};let Ok(b)=serde_json::from_value::<Rect>(node["originalPixelBounds"].clone())else{continue;};let attached=strokes.iter().enumerate().filter(|(_,s)|terminal_touch(**s,b,tol+3)).map(|(i,_)|i).collect::<Vec<_>>();if !attached.is_empty(){terms.insert(id,attached);}}
 if terms.len()<2{continue;}let mut certain=Vec::new();let mut possible=Vec::new();let mut junctions=Vec::new();
 for i in 0..strokes.len(){check(c)?;for j in i+1..strokes.len(){let(a,b)=(strokes[i],strokes[j]);let Some((p,ae,be))=contact_point(a,b,tol)else{continue;};let (n,t,off,off_total)=intersection_support(gray,w,h,p,a,b);if t==0||n*10<t{continue;}let center_dark=dark(gray,w,h,p[0]as isize,p[1]as isize);let marked=off_total>=4&&off*100>=off_total*58&&center_dark;let kind=if a.horizontal()==b.horizontal()&&a.line().abs_diff(b.line())<=1&&center_dark{"actual-collinear-source-stroke-contact"}else if a.horizontal()!=b.horizontal()&&(ae||be)&&center_dark{"actual-endpoint-to-source-stroke-contact"}else if a.horizontal()!=b.horizontal()&&marked{"actual-dark-marked-source-crossing-junction-candidate"}else{"ambiguous-source-stroke-crossing-or-nearby-contact"};possible.push((i,j));if !kind.starts_with("ambiguous"){certain.push((i,j));}
 if junctions.len()<192{junctions.push(json!({"actualContactPixel":p,"actualSourceStrokeIds":[a.id,b.id],"actualOriginalSourcePixelDarkCount":n,"actualOriginalSourceInspectedPixelCount":t,"actualOffAxisDarkPixelCount":off,"actualOffAxisInspectedPixelCount":off_total,"actualContactCenterDark":center_dark,"firstStrokeEndpointNearContact":ae,"secondStrokeEndpointNearContact":be,"conditionalJunctionKind":kind,"semanticConnectionEstablished":false}));}}}
 let conservative=terminal_groups(&components(strokes.len(),&certain),&strokes,&terms);let expansive=terminal_groups(&components(strokes.len(),&possible),&strokes,&terms);
 if conservative.is_empty()&&expansive.is_empty(){continue;}
 let labels=terms.iter().filter_map(|(&id,is)|{let node=nodes.iter().find(|r|r["nodeId"]==id)?;Some(json!({"actualTerminalNodeId":id,"originalTerminalTextLayerLabels":node["sourceTextLayerLabels"],"actualNodePixelBounds":node["originalPixelBounds"],"actualCandidateTerminalStrokeIds":is.iter().map(|&i|strokes[i].id).collect::<Vec<_>>()}))}).collect::<Vec<_>>();
 result.push(json!({"actualOriginalAmbiguousNetworkIndex":index,"actualOriginalRasterSha256":page["originalRasterSha256"],"actualOriginalCandidateTerminalReceipts":labels,"actualSourceContactAndCrossingPixelReceipts":junctions,"conditionalConservativeTerminalConnectivity":conservative,"conditionalAllCandidateCrossingsJoinedConnectivity":expansive,"actualDistinctConnectivityInterpretations":conservative!=expansive,"directionOrSemanticDependencyNotEstablished":true}));}
 Ok(json!({"schema":"asterion.control.original-source-diagram-branch-context/1","actualOriginalRasterSha256":page["originalRasterSha256"],"actualSourceBranchAndCrossingNetworkComparisons":result,"newSourceRasterOrLabelsInvented":false,"physicalOrSemanticConnectivityEstablished":false}))
}
