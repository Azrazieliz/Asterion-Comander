//! Exact per-original-sample projection of already provenance-checked native
//! role-track and crop observations. Stable role node identities persist for
//! existing semantic/event binders, but each observed frame has its own
//! original raster pin, sample index, estimated bounds and witness. Repeated
//! raster bytes do not erase distinct sampled times. Guarded estimates never
//! become exact visual masks or confirmed object positions.
use super::*;

pub(in crate::cognition::workspace) struct FrameProjection<'a>{
 pub ordinal:u64,pub index:u64,pub role:u64,pub namespace:&'a str,pub pin:&'a str,pub fact:&'a str,pub geometry_digest:&'a str,pub tracked:bool,pub guard:Option<[f64;2]>,
}
fn valid_pin(v:&str)->bool{v.len()==64&&v.bytes().all(|c|c.is_ascii_hexdigit())}
fn digest(v:&Value)->Option<String>{serde_json::to_vec(v).ok().map(|b|asterion_store::persistence::hash(&b))}
fn bounds(v:&Value)->Option<[f64;4]>{let b=serde_json::from_value::<[f64;4]>(v.clone()).ok()?;(b.iter().all(|x|x.is_finite()&&*x>=0.&&*x<=1.)&&b[0]<b[2]&&b[1]<b[3]).then_some(b)}
pub(super) fn add(g:&mut Graph,id:&str,namespace:&str,r:&Value,narrative:&Value,proof:&str){
 let Some(root)=g.nodes.get(id).map(|n|n.source.clone())else{return};let Some(role)=r["regionId"].as_u64()else{return};
 if narrative["schema"]!="asterion.control.original-source-temporal-narrative/1"||narrative["physicalWorldOrIntentEstablished"]!=false||narrative["sourceGapsNotInterpolated"]!=true||id!=format!("{namespace}:native-region:{role}"){return;}
 let Some(frames)=narrative["actualSourceFramePins"].as_array()else{return};let mut catalog=BTreeMap::<u64,(usize,&str)>::new();for(i,row)in frames.iter().enumerate(){let(Some(ord),Some(pin))=(row["ordinal"].as_u64(),row["rasterSha256"].as_str().filter(|p|valid_pin(p)))else{return};if catalog.insert(ord,(i,pin)).is_some(){return;}}
 if frames.windows(2).any(|w|w[0]["ordinal"].as_u64()>=w[1]["ordinal"].as_u64()){return;}
 let mut tracks=BTreeMap::<u64,&Value>::new();let mut competing=BTreeSet::<u64>::new();for t in r["actualOriginalRoleTrackGeometryReceipts"].as_array().into_iter().flatten(){let Some(ord)=t["actualOriginalSourceOrdinal"].as_u64()else{continue};let Some((_,pin))=catalog.get(&ord)else{continue};if t["actualOriginalSourceRasterSha256"]!=*pin||t["actualSourceRegionCorrespondenceStatus"]!="current-source-correspondence-hypothesis"||t["actualTrackedSourceInlierCount"].as_u64().unwrap_or(0)<6||t["physicalObjectIdentityOrMotionEstablished"]!=false||bounds(&t["conditionalEstimatedOriginalRegionBox"]).is_none(){continue;}let a=&t["actualOriginalRoleJointPatchArbitration"];if !a.is_null()&&(a["actualSourceRoleCorrespondenceCommittedAfterArbitration"]!=true||a["actualAmbiguousSharedPatchDescriptorNotCommitted"]!=true||a["actualCurrentOriginalSourceRasterSha256"]!=*pin||a["actualOriginalSourceRoleId"]!=role){competing.insert(ord);continue;}if tracks.insert(ord,t).is_some(){competing.insert(ord);}}
 for t in r["actualOriginalRoleJointCompetitionUnresolvedObservations"].as_array().into_iter().flatten(){if t["actualAmbiguousSourceRoleCorrespondenceNotPhysicalAbsence"]==true{if let Some(ord)=t["actualOriginalSourceOrdinal"].as_u64(){competing.insert(ord);}}}
 let mut crops=BTreeMap::<u64,Vec<&Value>>::new();for v in r["actualOriginalRoleCropReceipts"].as_array().into_iter().flatten(){let Some(ord)=v["actualOriginalSourceOrdinal"].as_u64()else{continue};let Some((_,pin))=catalog.get(&ord)else{continue};if v["actualOriginalSourceRasterSha256"]==*pin&&v["actualOriginalDerivedRoleCropSha256"].as_str().is_some_and(valid_pin)&&v["sourceCropNotPhysicalObjectExtentEstablished"]==true&&bounds(&v["actualOriginalRoleCropBox"]).is_some(){crops.entry(ord).or_default().push(v);}}
 for (ord,(index,pin)) in catalog{let track=tracks.get(&ord).copied().filter(|_|!competing.contains(&ord));let crop=crops.get(&ord).filter(|v|v.len()==1).map(|v|v[0]);let (kind,b,source,tracked)=if let Some(t)=track{("native-current-source-track", &t["conditionalEstimatedOriginalRegionBox"],t,true)}else if let Some(v)=crop{("native-original-role-model-crop",&v["actualOriginalRoleCropBox"],v,false)}else{continue};
  let Some(witness)=digest(source)else{continue};let guard=if tracked{source["actualSourceCenterLocalizationGuardBandXY"].clone()}else{Value::Null};let guard=serde_json::from_value::<[f64;2]>(guard.clone()).ok().filter(|v|v.iter().all(|x|x.is_finite()&&*x>=0.&&*x<=1.)).map(|v|json!(v)).unwrap_or(Value::Null);
  let crop_cue=crop.filter(|_|!competing.contains(&ord)).map(|v|json!({"actualOriginalSourceOrdinal":ord,"actualOriginalSourceRasterSha256":pin,"actualExactNativeCropReceiptDigest":digest(v),"actualNativeOriginalModelCropBox":v["actualOriginalRoleCropBox"],"actualOriginalDerivedRoleCropSha256":v["actualOriginalDerivedRoleCropSha256"],"actualLeadingNativeRoleClassRankReceipts":v["actualLeadingNativeRoleClassRankReceipts"],"actualModelCropNotPhysicalIdentity":true})).unwrap_or(Value::Null);
  let ar=&source["actualOriginalRoleJointPatchArbitration"];let row=json!({"kind":"source-relative-image-region-box","actualOriginalRasterSha256":pin,"normalizedBounds":b,"sourceCoordinateSpace":format!("{namespace}:original-frame:{ord}"),"sourceWitnessFactId":proof,"physicalObjectExtentEstablished":false,"actualConditionalNativeOriginalRoleSampleProjection":{"actualSourceRoot":root,"actualSourceNode":id,"actualSourceNamespace":namespace,"actualSourceNativeRoleId":role,"actualOriginalSampleCatalogIndex":index,"actualOriginalSourceOrdinal":ord,"actualOriginalSourceRasterSha256":pin,"actualOriginalSourceFactId":proof,"actualExactOriginalRoleObservationReceiptDigest":witness,"actualNativeSourceGeometryAuthority":kind,"actualSourceCenterLocalizationGuardBandXY":guard,"actualTrackedSourceInlierCount":if tracked{source["actualTrackedSourceInlierCount"].clone()}else{Value::Null},"actualNativeSourceJointRoleArbitrationDigest":if tracked&&!ar.is_null(){digest(ar).map(Value::String).unwrap_or(Value::Null)}else{Value::Null},"actualSameSampleConditionalNativeRoleModelCrop":crop_cue,"actualSourceTrackCompetitionUnresolved":competing.contains(&ord),"actualCurrentOriginalSampleNeverInterpolated":true,"physicalObjectExtentIdentityOrMotionEstablished":false}});
  if let Some(node)=g.nodes.get_mut(id){if !node.measurements.contains(&row){node.measurements.push(row);}}
 }
}
/// Revalidate the compact marker against the exact admitted raw graph
/// geometry. Its fact id and digest continue to reference the immutable
/// original observation, not a new independent measurement.
pub(in crate::cognition::workspace) fn frame<'a>(g:&'a Value,root:&str,node:&str)->Option<FrameProjection<'a>>{
 let r=g.get("actualConditionalNativeOriginalRoleSampleProjection")?;let (namespace,pin,fact,digest)=(r["actualSourceNamespace"].as_str()?,r["actualOriginalSourceRasterSha256"].as_str()?,r["actualOriginalSourceFactId"].as_str()?,r["actualExactOriginalRoleObservationReceiptDigest"].as_str()?);
 let (ordinal,index,role)=(r["actualOriginalSourceOrdinal"].as_u64()?,r["actualOriginalSampleCatalogIndex"].as_u64()?,r["actualSourceNativeRoleId"].as_u64()?);
 if !valid_pin(pin)||!valid_pin(digest)||r["actualSourceRoot"]!=root||r["actualSourceNode"]!=node||node!=format!("{namespace}:native-region:{role}")||!(namespace==root||namespace.strip_prefix(root).is_some_and(|s|s.starts_with(':')))||g["actualOriginalRasterSha256"]!=pin||g["sourceWitnessFactId"]!=fact||g["sourceCoordinateSpace"]!=format!("{namespace}:original-frame:{ordinal}")||g["physicalObjectExtentEstablished"]!=false||r["actualCurrentOriginalSampleNeverInterpolated"]!=true||r["physicalObjectExtentIdentityOrMotionEstablished"]!=false||bounds(&g["normalizedBounds"]).is_none(){return None;}
 let tracked=match r["actualNativeSourceGeometryAuthority"].as_str()?{"native-current-source-track"=>{if r["actualSourceTrackCompetitionUnresolved"]!=false||r["actualTrackedSourceInlierCount"].as_u64().unwrap_or(0)<6{return None;}true},"native-original-role-model-crop"=>false,_=>return None};
 let guard=if tracked{serde_json::from_value::<[f64;2]>(r["actualSourceCenterLocalizationGuardBandXY"].clone()).ok().filter(|v|v.iter().all(|x|x.is_finite()&&*x>=0.&&*x<=1.))}else{None};
 Some(FrameProjection{ordinal,index,role,namespace,pin,fact,geometry_digest:digest,tracked,guard})
}
pub(in crate::cognition::workspace) fn leading_sample_name<'a>(g:&'a Value,root:&str,node:&str)->Option<&'a str>{
 let f=frame(g,root,node)?;let c=&g["actualConditionalNativeOriginalRoleSampleProjection"]["actualSameSampleConditionalNativeRoleModelCrop"];if c["actualOriginalSourceOrdinal"]!=f.ordinal||c["actualOriginalSourceRasterSha256"]!=f.pin||c["actualModelCropNotPhysicalIdentity"]!=true||!c["actualExactNativeCropReceiptDigest"].as_str().is_some_and(valid_pin)||!c["actualOriginalDerivedRoleCropSha256"].as_str().is_some_and(valid_pin)||bounds(&c["actualNativeOriginalModelCropBox"]).is_none(){return None;}
 let first=&c["actualLeadingNativeRoleClassRankReceipts"][0];if first["actualNativeRelativeClassRank"]!=1||first["conditionalSemanticLabelOnly"]!=true{return None;}first["sourceClassLabelIfRepeatedSourceCandidate"].as_str().filter(|x|!x.trim().is_empty())
}
/// Conservative order of estimated role centres under the independent
/// source-local localization guards. This does not infer a mask,
/// containment, contact, overlap, physical position or world motion.
pub(in crate::cognition::workspace) fn guarded_center(a:&Value,b:&Value,root:&str,an:&str,bn:&str,axis:usize)->Option<bool>{
 if axis>1||an==bn{return None;}let(x,y)=(frame(a,root,an)?,frame(b,root,bn)?);if !x.tracked||!y.tracked||x.pin!=y.pin||x.ordinal!=y.ordinal||x.index!=y.index||x.namespace!=y.namespace||x.role==y.role{return None;}
 let (u,v)=(bounds(&a["normalizedBounds"])?,bounds(&b["normalizedBounds"])?);let (ga,gb)=(x.guard?[axis],y.guard?[axis]);let (ca,cb)=((u[axis]+u[axis+2])*0.5,(v[axis]+v[axis+2])*0.5);if ca+ga<cb-gb{Some(false)}else if cb+gb<ca-ga{Some(true)}else{None}
}
pub(in crate::cognition::workspace) fn adjacent(a:&Value,b:&Value,root:&str,node:&str)->Option<Value>{
 let (x,y)=(frame(a,root,node)?,frame(b,root,node)?);if !x.tracked||!y.tracked||x.role!=y.role||x.namespace!=y.namespace||x.fact!=y.fact||x.ordinal>=y.ordinal||x.index.checked_add(1)!=Some(y.index){return None;}
 Some(json!({"actualConditionalNativeOriginalRoleTrackSampleRecurrence":true,"actualOriginalSourceRoleNode":node,"actualOriginalSourceRoleId":x.role,"actualOriginalSourceSampleCatalogIndices":[x.index,y.index],"actualEarlierAndLaterOriginalSourceOrdinals":[x.ordinal,y.ordinal],"actualEarlierAndLaterOriginalSourceRasterPins":[x.pin,y.pin],"actualOriginalRoleTrackEndpointReceiptDigests":[x.geometry_digest,y.geometry_digest],"actualExactOriginalRoleObservationFactId":x.fact,"actualMissingSourceSamplesNotInterpolated":true,"physicalObjectIdentityOrMotionEstablished":false}))
}
pub(in crate::cognition::workspace) fn center_receipt(a:&Value,b:&Value,root:&str,an:&str,bn:&str,axis:usize)->Option<Value>{
 if guarded_center(a,b,root,an,bn,axis)?{return None;}let(x,y)=(frame(a,root,an)?,frame(b,root,bn)?);
 Some(json!({"actualConditionalNativeOriginalGuardedProjectedRoleCenterOrder":true,"actualOriginalSourceRoleNodes":[an,bn],"actualOriginalSourceOrdinal":x.ordinal,"actualOriginalSourceRasterSha256":x.pin,"actualOriginalSourceSampleCatalogIndex":x.index,"actualOriginalNativeSourceRoleIds":[x.role,y.role],"actualOriginalRoleTrackEndpointReceiptDigests":[x.geometry_digest,y.geometry_digest],"actualSourceCenterLocalizationGuardBandXY":[x.guard?,y.guard?],"actualOriginalSourceEstimatedRoleNormalizedBoxes":[a["normalizedBounds"],b["normalizedBounds"]],"actualSourceCenterOrderAxis":axis,"actualRelationConditionalOnOriginalEstimatedCentersAndGuards":true,"physicalObjectExtentIdentityOrMotionEstablished":false}))
}
