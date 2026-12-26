//! Analogical scene structure across distinct actual source rasters. Search
//! one-to-one role mappings irrespective of label identity. A reserved set of
//! actual measured relations is not used to fit candidate mappings. Semantic
//! source descriptions remain conditional and separate from structural analogy.
use super::*;

struct Region<'a>{node:&'a Node,box_receipt:&'a Value,b:[f64;4],text:String}
fn bounds(v:&Value)->Option<[f64;4]>{let b:[f64;4]=serde_json::from_value(v.clone()).ok()?;if b.iter().any(|x|!x.is_finite()||*x<0.||*x>1.)||b[0]>=b[2]||b[1]>=b[3]{None}else{Some(b)}}
fn area(a:[f64;4])->f64{(a[2]-a[0])*(a[3]-a[1])}
fn inter(a:[f64;4],b:[f64;4])->f64{(a[2].min(b[2])-a[0].max(b[0])).max(0.)*(a[3].min(b[3])-a[1].max(b[1])).max(0.)}
fn iou(a:[f64;4],b:[f64;4])->f64{inter(a,b)/(area(a)+area(b)-inter(a,b)).max(1e-8)}
fn contains(a:[f64;4],b:[f64;4])->bool{area(a)>area(b)*1.25&&inter(a,b)>=area(b)*0.93}
fn center(a:[f64;4])->[f64;2]{[(a[0]+a[2])/2.,(a[1]+a[3])/2.]}
fn role_text(n:&Node)->String{let mut labels=BTreeSet::<String>::new();for l in &n.labels{if (l.kind.contains("hypothesis")||l.kind.contains("candidate")||l.kind.contains("source-lexical"))&&!l.kind.contains("user")&&!l.kind.contains("objective")&&l.value.len()>1&&l.value.len()<=96&&!l.value.contains("not verified"){labels.insert(l.value.clone());}}labels.into_iter().take(4).collect::<Vec<_>>().join("; ")}
fn topology(a:[f64;4],b:[f64;4])->[i8;4]{
 let ca=center(a);let cb=center(b);let dx=ca[0]-cb[0];let dy=ca[1]-cb[1];
 let overlap=inter(a,b)/area(a).min(area(b)).max(1e-8);
 let containment=if contains(a,b){1}else if contains(b,a){-1}else{0};
 let contact=if containment!=0{2}else if overlap>0.20{1}else if overlap>0.02{0}else{-1};
 let size=if area(a)>2.0*area(b){1}else if area(b)>2.0*area(a){-1}else{0};
 let axis=if dx.abs()>dy.abs()*1.5{1}else if dy.abs()>dx.abs()*1.5{2}else{0};
 [containment,contact,size,axis]
}
fn relation_witness(a:&Region,b:&Region)->Value{let [contain,overlap,size,axis]=topology(a.b,b.b);json!({"firstActualRegionNode":a.node.id,"secondActualRegionNode":b.node.id,"firstActualSourceBounds":a.box_receipt,"secondActualSourceBounds":b.box_receipt,"conditionalSourceTopology":[contain,overlap,size,axis],"relationEncoding":["containment-order","box-overlap-state","relative-box-area","dominant-center-axis"],"sourceBoxesNotPhysicalSurfaces":true})}
fn compare_relation(a:&Region,b:&Region,x:&Region,y:&Region)->(usize,usize){
 let p=topology(a.b,b.b);let q=topology(x.b,y.b);let mut same=0;let mut opposite=0;
 for i in 0..4{if p[i]==q[i]{same+=1;}else{opposite+=1;}}
 (same,opposite)
}
fn reserved(i:usize,j:usize)->bool{(i.min(j)*3+i.max(j)*5)%4==2}
fn witness(r:&Region)->Value{json!({"actualSourceRoot":r.node.source,"actualSourceRegionNode":r.node.id,"actualSourceRegionGeometry":r.box_receipt,"conditionalSourceDerivedLanguage":r.text,"actualSourceWitnessFactIds":r.node.witnesses,"physicalIdentityOrPurposeEstablished":false})}
#[derive(Clone)]struct State{mapping:Vec<(usize,usize)>,used:BTreeSet<usize>,same:usize,opposite:usize}
impl State{fn rank(&self)->i64{2*self.same as i64-3*self.opposite as i64+3*self.mapping.len()as i64}}
pub(super) fn analyze(g:&Graph,objective:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let mut scenes=BTreeMap::<String,Vec<Region>>::new();
 let objective_tokens=terms(objective);
 for n in g.nodes.values(){
  stop(c)?;
  if n.source.contains("document")||n.source.contains("preview")||n.source.contains("tracker")||!n.source.starts_with("reviewed-"){continue;}
  let text=role_text(n);if text.is_empty(){continue;}
  for m in &n.measurements{
   if m["kind"]!="source-relative-image-region-box"{continue;}
   let Some(b)=bounds(&m["normalizedBounds"])else{continue;};if area(b)>0.88||area(b)<0.001{continue;}
   let Some(pin)=m["actualOriginalRasterSha256"].as_str()else{continue;};
   let space=m["exactHostDecodedRasterCoordinateIdentity"].as_str().map(str::to_owned).or_else(||m["sourceCoordinateSpace"].as_str().map(|s|format!("{pin}:{s}")));let Some(space)=space else{continue;};
   let rows=scenes.entry(space).or_default();
   if rows.iter().any(|r|iou(r.b,b)>0.78){continue;}
   if rows.len()<48{rows.push(Region{node:n,box_receipt:m,b,text:text.clone()});}
  }
 }
 for rows in scenes.values_mut(){rows.sort_by_key(|r|std::cmp::Reverse((token(&r.text).iter().filter(|x|objective_tokens.contains(*x)).count(),(area(r.b)*1000.)as u64)));rows.truncate(8);}
 let scenes=scenes.into_iter().filter(|(_,r)|r.len()>=3).take(3).collect::<Vec<_>>();
 let mut out=Vec::new();let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 for i in 0..scenes.len(){for j in i+1..scenes.len(){stop(c)?;let (sa,a)=(&scenes[i].0,&scenes[i].1);let (sb,b)=(&scenes[j].0,&scenes[j].1);
  if a[0].box_receipt["actualOriginalRasterSha256"]==b[0].box_receipt["actualOriginalRasterSha256"]{continue;}
  let mut beam=vec![State{mapping:vec![],used:BTreeSet::new(),same:0,opposite:0}];
  for (p,ar) in a.iter().enumerate(){stop(c)?;let mut next=Vec::new();for state in &beam{next.push(state.clone());for (q,br) in b.iter().enumerate(){if state.used.contains(&q){continue;}let mut n=state.clone();for &(x,y) in &n.mapping{if !reserved(x,p){let (same,opp)=compare_relation(&a[x],ar,&b[y],br);n.same+=same;n.opposite+=opp;}}n.mapping.push((p,q));n.used.insert(q);next.push(n);}}
   next.sort_by(|x,y|y.rank().cmp(&x.rank()).then(y.mapping.len().cmp(&x.mapping.len())));next.truncate(72);beam=next;
  }
  let mut alternatives=Vec::new();let mut language_cache=BTreeMap::<usize,Value>::new();
  for s in beam.into_iter().filter(|s|s.mapping.len()>=3).take(3){stop(c)?;let mut fit=Vec::new();let mut held=Vec::new();
   let mut held_same=0;let mut held_opposite=0;for (k,&(p,q)) in s.mapping.iter().enumerate(){for &(x,y) in s.mapping.iter().skip(k+1){let (same,opp)=compare_relation(&a[p],&a[x],&b[q],&b[y]);let row=json!({"firstSourceActualRelation":relation_witness(&a[p],&a[x]),"secondSourceActualRelation":relation_witness(&b[q],&b[y]),"actualTopologyFieldAgreementCount":same,"actualTopologyFieldDisagreementCount":opp});if reserved(p,x){held_same+=same;held_opposite+=opp;held.push(row);}else{fit.push(row);}}}
   if held.is_empty()||fit.is_empty(){continue;}
   let mut mappings=Vec::new();for &(p,q) in &s.mapping{let lex=token(&a[p].text).into_iter().collect::<BTreeSet<_>>().intersection(&token(&b[q].text).into_iter().collect::<BTreeSet<_>>()).count();
    if memory>=192<<20&&!language_cache.contains_key(&p){let candidates=b.iter().map(|r|r.text.clone()).chain(std::iter::once(objective.to_owned())).collect::<Vec<_>>();let v=match control_perception_core::vision_narrative::source_goal_language_alignment(&a[p].text,&candidates,memory/3,c){Ok(v)=>v["candidateAlignments"].clone(),Err(e) if e.starts_with("E_CANCELLED:")=>return Err(e),Err(_)=>Value::Null};language_cache.insert(p,v);}let semantic=language_cache.get(&p).map(|v|v.as_array().into_iter().flatten().filter(|r|matches!(r["index"].as_u64(),Some(i) if i==q as u64||i==b.len()as u64)).cloned().collect::<Vec<_>>()).unwrap_or_default();
    mappings.push(json!({"firstActualSourceRoleCandidate":witness(&a[p]),"secondActualSourceRoleCandidate":witness(&b[q]),"actualConditionalSourceLabelTokenOverlap":lex,"separateNativeSemanticRoleAndObjectiveAlignment":semantic,"semanticEvidenceNotUsedToFitStructuralMapping":true}));
   }
   alternatives.push(json!({"conditionalSourceRoleMapping":mappings,"actualFittedRelationComparisons":fit,"actualReservedRelationComparisons":held,"actualFitAgreementCount":s.same,"actualFitDisagreementCount":s.opposite,"actualReservedAgreementCount":held_same,"actualReservedDisagreementCount":held_opposite,"reservedGeometryNotUsedToRankMappings":true,"physicalObjectPurposeIdentityOrFunctionalEquivalenceEstablished":false}));
  }
  if !alternatives.is_empty(){out.push(json!({"firstActualSourceCoordinateSpace":sa,"secondActualSourceCoordinateSpace":sb,"actualSourceRoots":a.iter().chain(b.iter()).map(|r|r.node.source.clone()).collect::<BTreeSet<_>>(),"conditionalSourceSpatialRoleAnalogyAlternatives":alternatives,"distinctActualRasterCoordinatesNotMerged":true,"structuralAnalogyNotSharedFunctionOrIdentity":true}));}
 }}
 Ok(json!({"schema":"asterion.control.cross-source-spatial-role-analogy/1","originalObjective":objective,"actualCrossSourceConditionalRoleComparisons":out,"actualReservedSourceGeometryRemainsSeparateFromMappingFit":true,"sourceLabelsAndModelAlignmentNotPhysicalFunctionVerification":true,"noAdditionalCaptureAuthorized":true}))
}
