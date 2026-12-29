//! Ordered direction-preserving arcs of exact original pixel membership.
//! The observed/nonmember boundary and unobserved observer exterior are
//! distinct. An arc ending at unknown coverage is never synthetically closed.
use super::*;
use std::collections::BTreeMap;
const SCHEMA:&str="asterion.control.original-mask-observed-directed-contours/1";
type P=[usize;2];
#[derive(Clone,Copy)]struct Edge{a:P,b:P,d:u8}
#[derive(Clone,Debug)]struct Arc{start:P,runs:Vec<[usize;2]>,length:usize,closed:bool}
fn deferred(state:&str,estimated:u64)->Value{json!({"schema":SCHEMA,"state":state,"actualCompleteObservedMaskBoundaryTraced":false,"actualEstimatedNativeContourWork":estimated,"unobservedBoundaryNotAbsenceOrClosure":true})}
fn delta(p:P,d:usize,n:usize)->Option<P>{match d{0=>Some([p[0].checked_add(n)?,p[1]]),1=>Some([p[0],p[1].checked_add(n)?]),2=>Some([p[0].checked_sub(n)?,p[1]]),3=>Some([p[0],p[1].checked_sub(n)?]),_=>None}}
fn edge(edges:&mut Vec<Edge>,p:P,d:u8)->R<()>{let b=delta(p,d as usize,1).ok_or("E_INTEGRITY: original contour edge direction")?;edges.push(Edge{a:p,b,d});Ok(())}
fn exposed(row:&[Span],other:&[Span],mut emit:impl FnMut(usize,usize)->R<()>)->R<()>{let mut j=0usize;for &(a,b)in row{while j<other.len()&&other[j].1<=a{j+=1;}let mut at=a;let mut k=j;while k<other.len()&&other[k].0<b{let(l,r)=other[k];if at<l{emit(at,b.min(l))?;}at=at.max(r);if at>=b{break;}k+=1;}if at<b{emit(at,b)?;}}Ok(())}
fn arc_receipt(a:&Arc)->Value{json!({"actualOriginalLocalBoundaryStart":a.start,"actualDirectedUnitPixelBoundaryRunDirectionsAndLengths":a.runs,"actualObservedBoundaryLengthPixels":a.length,"actualClosedObservedBoundaryCycle":a.closed,"actualOpenArcNotCompletedAcrossUnknownObserverCoverage":!a.closed})}
/// Trace right-hand directed foreground boundary edges, but never insert
/// artificial edges along the source observation window. Four-connected
/// foreground and its eight-connected complement disambiguate a complete
/// diagonal-touch vertex; incomplete forks remain separate arcs.
pub(super) fn observe(rows:&[Vec<Span>],extent:[usize;2],perimeter:usize,binding:&Value,budget:&mut u64,workspace:u64,c:&AtomicBool)->R<Value>{
 let [w,h]=extent;let work=(perimeter as u64).saturating_mul(28).saturating_add(rows.iter().map(|r|r.len()as u64).sum::<u64>().saturating_mul(4));let bytes=(perimeter as u64).saturating_mul(240).saturating_add(4096);
 if work>*budget||bytes>workspace{return Ok(deferred("resource-deferred-original-observed-boundary-contours",work));}*budget-=work;
 let mut edges=Vec::<Edge>::new();edges.try_reserve_exact(perimeter).map_err(|_|"E_RESOURCE: original contour edge inventory".to_owned())?;let mut unknown=0usize;
 for(y,row)in rows.iter().enumerate(){check(c)?;for &(l,r)in row{if l==0{unknown+=1;}else{edge(&mut edges,[l,y+1],3)?;}if r==w{unknown+=1;}else{edge(&mut edges,[r,y],1)?;}}
  if y==0{unknown+=row.iter().map(|(l,r)|r-l).sum::<usize>();}else{exposed(row,&rows[y-1],|l,r|{for x in l..r{edge(&mut edges,[x,y],0)?;}Ok(())})?;}
  if y+1==h{unknown+=row.iter().map(|(l,r)|r-l).sum::<usize>();}else{exposed(row,&rows[y+1],|l,r|{for x in l..r{edge(&mut edges,[x+1,y+1],2)?;}Ok(())})?;}
 }
 if edges.len().checked_add(unknown)!=Some(perimeter){return Err("E_INTEGRITY: exact original contour perimeter reconciliation".into());}
 let mut vertices=BTreeMap::<P,(Vec<usize>,Vec<usize>)>::new();for(i,e)in edges.iter().enumerate(){vertices.entry(e.a).or_default().1.push(i);vertices.entry(e.b).or_default().0.push(i);}
 let mut next=vec![None;edges.len()];let mut prev=vec![None;edges.len()];let mut incomplete=0usize;
 for(_, (incoming,outgoing))in vertices{check(c)?;if incoming.len()==1&&outgoing.len()==1{next[incoming[0]]=Some(outgoing[0]);prev[outgoing[0]]=Some(incoming[0]);}else if incoming.len()==2&&outgoing.len()==2{
  // Exactly one clockwise turn keeps the four-connected member on
  // the right at each diagonal-touch vertex. Do not select by labels.
  let proposed=incoming.iter().map(|&i|outgoing.iter().copied().find(|&j|edges[j].d==(edges[i].d+1)%4)).collect::<Vec<_>>();
  if let [Some(a),Some(b)]=proposed.as_slice(){if a!=b{next[incoming[0]]=Some(*a);prev[*a]=Some(incoming[0]);next[incoming[1]]=Some(*b);prev[*b]=Some(incoming[1]);continue;}}incomplete+=1;
 }else if !incoming.is_empty()||!outgoing.is_empty(){incomplete+=1;}}
 let mut seen=vec![false;edges.len()];let mut arcs=Vec::<Arc>::new();for start in (0..edges.len()).filter(|&i|prev[i].is_none()).chain(0..edges.len()){
  if seen[start]{continue;}check(c)?;let mut row=Arc{start:edges[start].a,runs:Vec::new(),length:0,closed:false};let mut at=start;
  loop{if seen[at]{return Err("E_INTEGRITY: original contour topology traversal".into());}seen[at]=true;let d=edges[at].d as usize;if let Some(last)=row.runs.last_mut().filter(|x|x[0]==d){last[1]+=1;}else{row.runs.push([d,1]);}row.length+=1;match next[at]{Some(i) if i==start=>{row.closed=true;break;},Some(i)=>{at=i;},None=>break}}
  arcs.push(row);
 }
 if arcs.iter().map(|r|r.length).sum::<usize>()!=edges.len(){return Err("E_INTEGRITY: original contour arc inventory".into());}
 let mut receipt=json!({"schema":SCHEMA,"state":"exact-original-observed-membership-boundary-arcs","actualCompleteObservedMaskBoundaryTraced":true,"actualOriginalMembershipDistanceBinding":binding,"actualOriginalObserverExtent":extent,"actualObservedOriginalBoundaryPixels":edges.len(),"actualUnknownObserverExteriorBoundaryEdges":unknown,"actualArtificialClosedWindowPerimeterEdges":perimeter,"actualUnresolvedBoundaryVertexTransitions":incomplete,"actualObservedDirectedContourArcs":arcs.iter().map(arc_receipt).collect::<Vec<_>>(),"actualForegroundFourConnectedComplementEightConnected":true,"unobservedBoundaryNotAbsenceOrClosure":true,"physicalObjectBoundaryOrIdentityEstablished":false});let digest=shared_receipt_digest(&receipt);receipt["actualOriginalObservedContourReceiptSha256"]=json!(digest);let resident=serde_json::to_vec(&receipt).map_err(|e|e.to_string())?.len()as u64;if resident.saturating_mul(2)>workspace{return Ok(deferred("resource-deferred-original-observed-boundary-receipt",work));}Ok(receipt)
}

#[derive(Clone,Debug)]pub struct ContourProfile{source:String,mask:String,receipt:String,arcs:Vec<Arc>,observed:usize,unknown:usize}
impl ContourProfile{
 /// Only exact original source membership can supply reusable directed
 /// contour geometry. The decoder preserves partial/open observations.
 pub fn from_appearance(a:&Value)->Option<Self>{
  if a["schema"]!="asterion.control.source-mask-member-appearance/1"||a["actualDerivedOverviewNotOriginalMembership"]!=false||a["actualExactOriginalMembershipNotConfirmedPhysicalObject"]!=true{return None;}
  let observer=&a["actualSourceMembershipObserver"];let s=&a["actualSourceMembershipShapeMeasurements"];let v=&s["actualOriginalObservedDirectedContourStructure"];let source=a["actualOriginalSourceRasterSha256"].as_str()?;let mask=observer["actualSourceMembershipMaskSha256"].as_str()?;let binding=&v["actualOriginalMembershipDistanceBinding"];
  if v["schema"]!=SCHEMA||v["actualCompleteObservedMaskBoundaryTraced"]!=true||v["unobservedBoundaryNotAbsenceOrClosure"]!=true||v["physicalObjectBoundaryOrIdentityEstablished"]!=false||v["actualForegroundFourConnectedComplementEightConnected"]!=true||observer["sourceMembershipAuthority"]!="exact-original-source-tile-membership"||observer["actualSourceMembershipObserverRasterSha256"]!=source||!pin(&a["actualOriginalSourceRasterSha256"])||!pin(&observer["actualSourceMembershipMaskSha256"])||binding["originalRasterSha256"]!=source||binding["exactMaskSha256"]!=mask||binding["originalCoordinateBounds"]!=observer["actualSourceMembershipOriginalCoordinateBounds"]||v["actualOriginalObserverExtent"]!=observer["actualSourceMembershipObserverExtent"]{return None;}
  let mut body=v.clone();let sha=body.as_object_mut()?.remove("actualOriginalObservedContourReceiptSha256")?;let receipt=sha.as_str()?.to_owned();if receipt!=shared_receipt_digest(&body){return None;}let extent:[usize;2]=serde_json::from_value(v["actualOriginalObserverExtent"].clone()).ok()?;let expected=s["actualObserverMembershipFourConnectedPerimeterPixels"].as_u64()? as usize;let observed=v["actualObservedOriginalBoundaryPixels"].as_u64()? as usize;let unknown=v["actualUnknownObserverExteriorBoundaryEdges"].as_u64()? as usize;if expected!=observed.checked_add(unknown)?||v["actualArtificialClosedWindowPerimeterEdges"].as_u64()!=Some(expected as u64){return None;}
  let mut arcs=Vec::new();let mut total=0usize;let mut coverage=BTreeMap::<(usize,usize),Vec<[usize;2]>>::new();for r in v["actualObservedDirectedContourArcs"].as_array()?{let start:P=serde_json::from_value(r["actualOriginalLocalBoundaryStart"].clone()).ok()?;let runs:Vec<[usize;2]>=serde_json::from_value(r["actualDirectedUnitPixelBoundaryRunDirectionsAndLengths"].clone()).ok()?;let closed=r["actualClosedObservedBoundaryCycle"].as_bool()?;let length=r["actualObservedBoundaryLengthPixels"].as_u64()? as usize;if length==0||runs.is_empty()||runs.windows(2).any(|p|p[0][0]==p[1][0])||r["actualOpenArcNotCompletedAcrossUnknownObserverCoverage"].as_bool()!=Some(!closed){return None;}
   let mut at=start;let mut count=0usize;for &[d,n]in &runs{if n==0||d>3||at[0]>extent[0]||at[1]>extent[1]||d%2==0&&(at[1]==0||at[1]==extent[1])||d%2==1&&(at[0]==0||at[0]==extent[0]){return None;}let p=at;at=delta(at,d,n)?;let axis=d%2;let lo=p[axis].min(at[axis]);let hi=p[axis].max(at[axis]);coverage.entry((axis,p[1-axis])).or_default().push([lo,hi]);count=count.checked_add(n)?;}if at[0]>extent[0]||at[1]>extent[1]||count!=length||closed&&at!=start{return None;}total=total.checked_add(length)?;arcs.push(Arc{start,runs,length,closed});
  }if total!=observed{return None;}for spans in coverage.values_mut(){spans.sort_unstable();if spans.windows(2).any(|p|p[0][1]>p[1][0]){return None;}}Some(Self{source:source.into(),mask:mask.into(),receipt,arcs,observed,unknown})
 }
 /// Partial source arc features are explicitly local observations, never
 /// whole-shape class or unobserved structure claims.
 pub fn features(&self)->BTreeMap<String,f64>{let mut out=BTreeMap::new();if self.observed==0{return out;}let n=self.observed as f64;let mut turns=[0usize;4];let mut closed=0usize;let mut longest=0usize;for a in &self.arcs{longest=longest.max(a.length);if a.closed{closed+=a.length;}for p in a.runs.windows(2){turns[(p[1][0]+4-p[0][0])%4]+=1;}if a.closed{turns[(a.runs[0][0]+4-a.runs.last().unwrap()[0])%4]+=1;}}
  for (k,v)in [("local-clockwise-turn-density",turns[1]as f64/n),("local-counter-clockwise-turn-density",turns[3]as f64/n),("local-direction-reversal-density",turns[2]as f64/n),("longest-observed-arc-fraction",longest as f64/n),("observed-closed-cycle-fraction",closed as f64/n)]{out.insert(format!("composition:original-mask-observed-contour:{k}"),v);}out
 }
}
struct ArcMetric{positions:Vec<[f64;2]>,stops:Vec<usize>,length:usize,closed:bool}
impl ArcMetric{
 fn new(a:&Arc)->Option<Self>{let mut positions=vec![[a.start[0]as f64,a.start[1]as f64]];let mut stops=vec![0usize];let mut point=a.start;let mut n=0usize;for &[d,len] in &a.runs{point=delta(point,d,len)?;n=n.checked_add(len)?;positions.push([point[0]as f64,point[1]as f64]);stops.push(n);}Some(Self{positions,stops,length:n,closed:a.closed})}
 fn point(&self,mut s:f64)->Option<[f64;2]>{if self.closed{s=s.rem_euclid(self.length as f64);}else if s<0.||s>self.length as f64{return None;}if s==self.length as f64{return self.positions.last().copied();}let i=self.stops.partition_point(|&x|(x as f64)<=s).checked_sub(1)?;let t=(s-self.stops[i]as f64)/(self.stops.get(i+1)?-self.stops[i])as f64;let a=self.positions[i];let b=self.positions[i+1];Some([a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t])}
}
#[derive(Clone)]struct Window{arc:usize,start:usize,length:usize,fit:[f64;13],held:[f64;13]}
/// Separate interleaved original arc-length samples. No inferred pixels or
/// model-filled gaps, and no fit-selected held points. Mirror alternatives
/// reverse directed run order while preserving member-side turn polarity.
fn signature(a:&ArcMetric,start:usize,len:usize,held:bool)->Option<[f64;13]>{let mut p=[[0.;2];6];for(i,v)in p.iter_mut().enumerate(){*v=a.point(start as f64+len as f64*(2*i+1+usize::from(held))as f64/14.)?;}let edges=std::array::from_fn::<_,5,_>(|i|[p[i+1][0]-p[i][0],p[i+1][1]-p[i][1]]);let norms=edges.map(|e|e[0].hypot(e[1]));let total=norms.iter().sum::<f64>();if total<=0.||norms.iter().any(|&v|v<1e-8){return None;}let mut out=[0.;13];for i in 0..5{out[i]=norms[i]/total;}for i in 0..4{let n=norms[i]*norms[i+1];out[5+2*i]=(edges[i][0]*edges[i+1][0]+edges[i][1]*edges[i+1][1])/n;out[6+2*i]=(edges[i][0]*edges[i+1][1]-edges[i][1]*edges[i+1][0])/n;}Some(out)}
fn windows(p:&ContourProfile,work:&mut u64,memory:u64,c:&AtomicBool)->R<(Vec<Window>,bool)>{let mut out=Vec::new();let mut complete=true;let mut resident=0u64;for(i,a)in p.arcs.iter().enumerate(){check(c)?;let metric_bytes=(a.runs.len()as u64).saturating_mul(32).saturating_add(64);if metric_bytes>memory.saturating_sub(resident){complete=false;continue;}let Some(m)=ArcMetric::new(a)else{continue;};let mut len=a.length;while len>=28{let stride=(len/2).max(1);let end=if a.closed{a.length.saturating_sub(1)}else{a.length-len};let mut start=0usize;loop{if *work<16||resident.saturating_add(metric_bytes).saturating_add(320)>memory{complete=false;break;}*work-=16;let f=signature(&m,start,len,false);let h=signature(&m,start,len,true);if let (Some(fit),Some(held))=(f,h){out.push(Window{arc:i,start,length:len,fit,held});resident+=320;}if start==end{break;}start=start.saturating_add(stride).min(end);}if !complete&&(*work<16||resident.saturating_add(metric_bytes).saturating_add(320)>memory){break;}let smaller=len/2;if smaller==len{break;}len=smaller;}}Ok((out,complete))}
fn distance(a:&[f64;13],b:&[f64;13],mirror:bool)->f64{
 let lengths=(0..5).map(|i|(a[i]-b[if mirror{4-i}else{i}]).abs()).sum::<f64>()/2.;
 let turns=(0..4).map(|i|{let j=if mirror{3-i}else{i};(a[5+2*i]-b[5+2*j]).hypot(a[6+2*i]-b[6+2*j])/2.}).sum::<f64>()/4.;
 0.35*lengths+0.65*turns
}
fn window_receipt(p:&ContourProfile,w:&Window)->Value{json!({"actualOriginalContourArcIndex":w.arc,"actualOriginalArcBoundaryStart":p.arcs[w.arc].start,"actualOriginalArcLengthPixels":p.arcs[w.arc].length,"actualObservedWindowArcLengthOffsetPixels":w.start,"actualObservedWindowLengthPixels":w.length,"actualOriginalArcIsClosed":p.arcs[w.arc].closed,"actualFitAndHeldInterleavedSampleCountAndFractionDenominator":[6,14],"actualObservedWindowFractionOfKnownBoundary":w.length as f64/p.observed.max(1)as f64})}
impl ContourProfile{
 /// Partial contour registration uses only two source-observed directed
 /// arcs, never synthetic completions. Candidate scale/phase/orientation
 /// is selected on fit observations, then separately measured on held
 /// arc-length positions. None is automatically a physical correspondence.
 pub fn partial_alignment(&self,other:&Self,work:&mut u64,memory:u64,c:&AtomicBool)->R<Value>{
  if self.receipt==other.receipt{return Ok(Value::Null);}
  let (a,complete_a)=windows(self,work,memory/3,c)?;let (b,complete_b)=windows(other,work,memory/3,c)?;if a.is_empty()||b.is_empty(){return Ok(json!({"schema":"asterion.control.original-partial-directed-contour-registration/1","actualScheduledOriginalContourCandidateSearchComplete":complete_a&&complete_b,"state":"insufficient-original-observed-boundary-samples","physicalIdentityOrCompleteShapeEstablished":false}));}
  let mut best=[None::<(f64,usize,usize)>;2];let mut second=[None::<(f64,usize,usize)>;2];let mut checked=0u64;let mut complete=complete_a&&complete_b;
  'rows:for(i,x)in a.iter().enumerate(){check(c)?;for(j,y)in b.iter().enumerate(){if *work<2{complete=false;break 'rows;}*work-=2;checked+=1;for k in 0..2{let score=distance(&x.fit,&y.fit,k==1);let row=(score,i,j);if best[k].is_none_or(|r|score<r.0){second[k]=best[k];best[k]=Some(row);}else if second[k].is_none_or(|r|score<r.0){second[k]=Some(row);}}}}
  let mut variants=Vec::new();for k in 0..2{if let Some((score,i,j))=best[k]{let x=&a[i];let y=&b[j];let held=distance(&x.held,&y.held,k==1);variants.push(json!({"conditionalOriginalContourOrientation":if k==0{"same-directed-boundary-order"}else{"reflected-reversed-boundary-order"},"actualFirstObservedArcWindow":window_receipt(self,x),"actualSecondObservedArcWindow":window_receipt(other,y),"actualFitOnlyGeometryDistance":score,"actualSeparatelyHeldGeometryDistance":held,"actualNextFitCandidateDistance":second[k].map(|r|r.0),"actualNextFitCandidateObservedWindows":second[k].map(|(_,i,j)|json!([window_receipt(self,&a[i]),window_receipt(other,&b[j])])),"heldSamplesNotUsedToSelectRegistration":true,"relativeScaleHypothesis":y.length as f64/x.length as f64}));}}
  Ok(json!({"schema":"asterion.control.original-partial-directed-contour-registration/1","actualFirstOriginalSourceRasterSha256":self.source,"actualSecondOriginalSourceRasterSha256":other.source,"actualFirstExactMembershipMaskSha256":self.mask,"actualSecondExactMembershipMaskSha256":other.mask,"actualFirstAndSecondOriginalContourReceiptDigests":[self.receipt.clone(),other.receipt.clone()],"actualFirstAndSecondKnownBoundaryCounts":[self.observed,other.observed],"actualFirstAndSecondUnknownObserverExteriorBoundaryCounts":[self.unknown,other.unknown],"actualFirstAndSecondSampledWindowCounts":[a.len(),b.len()],"actualComparedOriginalWindowPairs":checked,"actualScheduledOriginalContourCandidateSearchComplete":complete,"allPossibleUnsampledOrUnobservedAlignmentsNotResolved":true,"conditionalFitAndHeldPartialContourRegistrationAlternatives":variants,"independentArcSamplesNotIndependentSourceRootQualification":true,"unobservedBoundaryNotAbsenceOrClosure":true,"physicalIdentityOrCompleteShapeEstablished":false}))
 }
}


