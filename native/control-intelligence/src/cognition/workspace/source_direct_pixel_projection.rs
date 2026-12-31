//! Exact original pixel glyph and labelled-diagram observer projection into
//! the shared native source graph. The original model's OCR lattice, pixel
//! contour, stroke and endpoint alternatives remain conditional; no objective
//! phrase is substituted for source text or inferred as a physical relation.
use super::*;
#[path="source_layout_affordance_projection.rs"] mod source_layout_affordance_projection;
#[path="source_glyph_visual_association_projection.rs"] mod source_glyph_visual_association_projection;
fn pin(v:&str)->bool{v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())}
fn normalized(v:&Value,w:u64,h:u64)->Option<[f64;4]>{let b=serde_json::from_value::<[u64;4]>(v.clone()).ok()?;if b[0]>=b[2]||b[1]>=b[3]||b[2]>w||b[3]>h{return None;}Some([b[0]as f64/w as f64,b[1]as f64/h as f64,b[2]as f64/w as f64,b[3]as f64/h as f64])}
fn text_candidate(e:&Value)->Option<&str>{if !control_perception_core::source_glyph_sequence::conditional_source_text_supported(e){return None;}e["conditionalSourceText"].as_str().filter(|v|!v.trim().is_empty())}
fn glyph_attr(base:&Value,w:&Value,e:&Value)->Value{let mut a=base.clone();let mut region=w.clone();if region["conditionalGlyphSequenceEvidence"]==*e&&e.is_object(){if let Some(row)=region.as_object_mut(){row.remove("conditionalGlyphSequenceEvidence");}a["actualOriginalPixelGlyphObserverRegionSha256"]=json!(asterion_store::persistence::hash(w.to_string().as_bytes()));}a["actualOriginalPixelGlyphObserverRegion"]=region;a["actualOriginalPixelGlyphSequenceEvidence"]=e.clone();a["actualConditionalOriginalPixelGlyphText"]=text_candidate(e).map(|t|json!(t)).unwrap_or(Value::Null);a["actualReadableSourceTextIdentityEstablished"]=json!(false);a}
/// The complete measured election is retained in the authenticated original
/// observer fact. Each projected relation needs only its own exact globally
/// accepted path row, not every unrelated path and conflicting component.
fn projected_connector_assignment(geom:&Value,e:&Value)->Value{
 let full=&geom["actualGlobalSourceConnectorAssignment"];let original=&full["actualOriginalGlobalConnectorAssignment"];let election=&original["actualGlobalSourceAssignment"];
 let path=&e["actualGlobalSourcePathAssignmentWitness"];
 if original["actualOriginalPathSearchTruncated"]!=false||!path.is_object(){return full.clone();}
 let Some(ids)=election["actualAcceptedQualifiedSourcePathCandidateIds"].as_array()else{return full.clone();};
 let matches=election["actualCandidateAssignmentEvidence"].as_array().into_iter().flatten().filter(|r|r["actualIndependentGeometryQualification"]==true&&r["actualSourceCandidatePathWitness"]==*path&&ids.contains(&r["actualCandidatePathId"])).collect::<Vec<_>>();
 let [row]=matches.as_slice()else{return full.clone();};
 json!({"schema":full["schema"],"actualAxisStrokeSearchResourceDeferred":full["actualAxisStrokeSearchResourceDeferred"],"actualOriginalCompleteGlobalConnectorAssignmentSha256":asterion_store::persistence::hash(full.to_string().as_bytes()),"actualOriginalGlobalConnectorAssignment":{"schema":original["schema"],"actualOriginalPathSearchTruncated":original["actualOriginalPathSearchTruncated"],"physicalOrDomainRelationEstablished":false,"actualGlobalSourceAssignment":{"schema":election["schema"],"actualAcceptedQualifiedSourcePathCandidateIds":[row["actualCandidatePathId"]],"actualCandidateAssignmentEvidence":[row],"actualOriginalFullCandidateCount":election["actualOriginalPathCandidateCount"],"actualExactOnlyThisRelationElectionWitness":true,"physicalOrDomainRelationEstablished":false}},"actualFullSourceElectionRetainedInOriginalObserverFact":true})
}
fn observation(rows:&mut Vec<Value>,root:&str,scope:&str,pin:&str,id:&str,fact:&str,kind:&str,b:[f64;4],attrs:Value){rows.push(json!({"sourceRoot":root,"sourceNode":id,"sourceScope":scope,"sourceRasterSha256":pin,"sourceFactIds":[fact],"observationKind":kind,"normalizedBounds":b,"originalText":Value::Null,"attributes":attrs}));}
fn relation(rows:&mut Vec<Value>,scope:&str,fact:&str,a:&str,b:&str,kind:&str,attrs:Value){if a!=b{rows.push(json!({"fromSourceNode":a,"toSourceNode":b,"sourceScope":scope,"relation":kind,"sourceFactIds":[fact],"status":"conditional","attributes":attrs}));}}
/// Both native graph and canonical artifact adapters consume one exact
/// observer projection. Its source identity is original RGB pin + extent,
/// not an objective-dependent label or arbitrary attachment point.
pub(super) fn project(root:&str,fact:&str,v:&Value)->Option<Value>{if v["schema"]=="asterion.control.original-source-layout-affordance/1"{return source_layout_affordance_projection::project(root,fact,v);}let (prefix,dimensions)=match v["schema"].as_str()?{"asterion.control.original-pixel-oriented-text-region-context/1"=>("reviewed-source-oriented-glyph:", &v["actualOriginalRasterDimensions"]),"asterion.control.original-pixel-labelled-diagram/1"=>("reviewed-source-labelled-diagram:",&v["actualSourceRasterDimensions"]),_=>return None};let stamp=root.strip_prefix(prefix)?;if !pin(stamp)||asterion_store::persistence::hash(&serde_json::to_vec(v).ok()?)!=stamp||fact!=format!("{root}:source:fact"){return None;}let raster=v["originalRasterSha256"].as_str().filter(|p|pin(p))?;let[w,h]=serde_json::from_value::<[u64;2]>(dimensions.clone()).ok()?;if w==0||h==0{return None;}let scope=format!("native-original-rgb:{raster}:{w}x{h}");let base=json!({"actualOriginalSourceFactId":fact,"actualOriginalSourceRasterSha256":raster,"actualOriginalSourceRasterDimensions":[w,h],"actualExactOriginalRasterCoordinateScope":scope,"originalSourceTextLayerNotSupplied":true,"objectClassTextIdentityOrCausalTruthEstablished":false});let mut observations=Vec::new();let mut relations=Vec::new();
 if prefix=="reviewed-source-oriented-glyph:"{if v["actualSourceLabelsOrTextLayerSupplied"]!=false||v["actualLineGeometryNotDocumentMeaningEstablished"]!=true{return None;}let mut selected=BTreeSet::new();for(i,r)in v["actualOriginalTextRegions"].as_array().into_iter().flatten().enumerate(){let bounds=normalized(&r["actualOriginalTextRegionBounds"],w,h);let Some(b)=bounds else{continue;};let Some(crop)=r["actualOriginalResolutionCropInkSha256"].as_str().filter(|x|pin(x))else{continue;};if r["readableTextIdentityEstablished"]!=false{continue;}selected.insert((r["actualOriginalTextRegionBounds"].to_string(),crop.to_owned()));let id=format!("{root}:direct-pixel-glyph-region:{i}");let attrs=glyph_attr(&base,r,&r["conditionalGlyphSequenceEvidence"]);observation(&mut observations,root,&scope,raster,&id,fact,"conditional-original-pixel-glyph-region",b,attrs);}for(i,r)in v["actualNativeSourceGlyphRegionAttempts"].as_array().into_iter().flatten().enumerate(){if r["actualNativeSequenceCandidateReturned"]==true{continue;}let Some(b)=normalized(&r["actualOriginalTextRegionBounds"],w,h)else{continue;};let Some(p)=r["actualOriginalCropInkSha256"].as_str().filter(|x|pin(x))else{continue;};if selected.contains(&(r["actualOriginalTextRegionBounds"].to_string(),p.into())){continue;}let id=format!("{root}:direct-pixel-unresolved-glyph-region:{i}");let mut attrs=base.clone();attrs["actualOriginalUnresolvedSourceGlyphRegionAttempt"]=r.clone();observation(&mut observations,root,&scope,raster,&id,fact,"actual-original-pixel-text-region-unresolved-glyphs",b,attrs);}source_glyph_visual_association_projection::project(root,fact,raster,&scope,w,h,&base,v,&mut observations,&mut relations);}
 else{if v["actualOriginalTextLayerSupplied"]!=false||v["actualDiagramMeaningOrCausalDependencyEstablished"]!=false{return None;}let geom=&v["actualSourceRasterGeometry"];if geom["schema"]!="asterion.control.original-image-raster-diagram-geometry/1"||geom["originalExtent"]!=json!([w,h])||geom["actualOriginalTextLayerSupplied"]!=false{return None;}let mut nodes=BTreeMap::new();
 // Retain original contour candidates in the source observer receipt, but
 // a closed letter contour inside an independently observed text run is
 // not a separate projected diagram node. A connector-assigned candidate
 // is never suppressed here, even if it overlaps text.
 let original_nodes=geom["sourceFramedNodeCandidates"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let assigned=geom["sourceConnectionHypotheses"].as_array().into_iter().flatten().flat_map(|r|r["candidateNodeIds"].as_array().into_iter().flatten().filter_map(Value::as_u64)).collect::<BTreeSet<_>>();
 let mut glyph_contours=BTreeSet::new();
 for n in original_nodes{let(Some(i),Some(b))=(n["nodeId"].as_u64(),normalized(&n["originalPixelBounds"],w,h))else{continue;};if assigned.contains(&i){continue;}
  if original_nodes.iter().any(|outer|{let Some(ob)=normalized(&outer["originalPixelBounds"],w,h)else{return false;};let oa=(ob[2]-ob[0])*(ob[3]-ob[1]);let a=(b[2]-b[0])*(b[3]-b[1]);if oa<=a||ob[0]>b[0]||ob[1]>b[1]||ob[2]<b[2]||ob[3]<b[3]{return false;}
   outer["conditionalSourceNodeLabelEvidence"].as_array().into_iter().flatten().any(|r|{let Some(tb)=normalized(&r["actualOriginalLabelPixelBounds"],w,h)else{return false;};if r["actualLabelCropInkSha256"].as_str().is_none_or(|v|!pin(v)){return false;}let intersection=(tb[2].min(b[2])-tb[0].max(b[0])).max(0.)*(tb[3].min(b[3])-tb[1].max(b[1])).max(0.);let glyph_height=tb[3]-tb[1];intersection>=a*0.85&&b[3]-b[1]<=glyph_height*1.15&&b[2]-b[0]<tb[2]-tb[0]})
  }){glyph_contours.insert(i);}
 }
 let connector_coverage=json!({"actualOriginalAxisSearchResourceDeferred":geom["actualGlobalSourceConnectorAssignment"]["actualAxisStrokeSearchResourceDeferred"],"actualOriginalGeodesicDeferredComponents":geom["actualOriginalPixelGeodesicConnectorRecovery"]["actualResourceDeferredOriginalInkComponents"],"actualOriginalGeodesicDeferredReceipts":geom["actualOriginalPixelGeodesicConnectorRecovery"]["actualResourceDeferredCompetingOriginalInkReceipts"],"actualOriginalCompetingAxisTerminalSets":geom["ambiguousConnectionNetworks"].as_array().into_iter().flatten().map(|r|&r["competingTerminalNodeIds"]).collect::<Vec<_>>(),"actualOriginalCompetingInkTerminalSets":geom["actualOriginalPixelGeodesicConnectorRecovery"]["actualCompetingOriginalInkComponentEvidence"].as_array().into_iter().flatten().map(|r|&r["actualCompetingMeasuredTerminalIds"]).collect::<Vec<_>>(),"actualNestedOriginalGlyphContourNodeCandidates":glyph_contours,"actualOriginalObserverRetainsAllContourAndConnectorWitnesses":true});
 for n in geom["sourceFramedNodeCandidates"].as_array().into_iter().flatten(){let(Some(i),Some(b))=(n["nodeId"].as_u64(),normalized(&n["originalPixelBounds"],w,h))else{continue;};if glyph_contours.contains(&i){continue;}if n["rasterFrameStrokeIds"].as_array().is_none_or(|x|x.is_empty())&&!control_perception_core::document_diagram::valid_source_contour_anchor(n,w as usize,h as usize){continue;}let id=format!("{root}:direct-pixel-diagram-node:{i}");nodes.insert(i,id.clone());let mut attrs=base.clone();attrs["actualOriginalPixelDiagramFramedRegion"]=n.clone();attrs["actualOriginalDiagramConnectorCoverage"]=connector_coverage.clone();attrs["actualOriginalSourceRegionLocalTextHierarchy"]=n["actualSourceRegionLocalTextHierarchy"].clone();let primary=n["actualSourceRegionLocalTextHierarchy"]["conditionalPrimaryReadingUnit"].as_array();let lines=n["conditionalSourceNodeLabelEvidence"].as_array().map(Vec::as_slice).unwrap_or(&[]);if let Some(primary)=primary{let parts=primary.iter().filter_map(|x|x.as_u64().and_then(|i|lines.get(i as usize)).and_then(|v|text_candidate(&v["conditionalGlyphSequenceEvidence"]))).collect::<Vec<_>>();if !parts.is_empty()&&parts.len()==primary.len(){attrs["actualConditionalOriginalPixelGlyphText"]=json!(parts.join(" "));attrs["actualConditionalOriginalNodeLabelFromExactGlyphReadingUnit"]=json!(true);}}observation(&mut observations,root,&scope,raster,&id,fact,"actual-original-pixel-diagram-framed-region",b,attrs);for(j,l)in lines.iter().enumerate(){let Some(b)=normalized(&l["actualOriginalLabelPixelBounds"],w,h)else{continue;};if l["sourceLabelIdentityEstablished"]!=false||l["actualLabelCropInkSha256"].as_str().is_none_or(|p|!pin(p)){continue;}let label=format!("{root}:direct-pixel-diagram-node:{i}:label:{j}");let attrs=glyph_attr(&base,l,&l["conditionalGlyphSequenceEvidence"]);observation(&mut observations,root,&scope,raster,&label,fact,"conditional-original-pixel-diagram-label-region",b,attrs.clone());let mut a=attrs;a["actualOriginalFramedSourceLabelRegionId"]=i.into();a["actualOriginalSourceLabelAssemblyWitness"]=n["actualSourceRegionLocalTextHierarchy"].clone();relation(&mut relations,&scope,fact,&label,&id,"source-text-candidate-region-association",a);}}
 for e in geom["sourceConnectionHypotheses"].as_array().into_iter().flatten(){if e["semanticDependencyOrCausalityEstablished"]!=false||e["originalStrokeWitnesses"].as_array().is_none_or(|x|x.is_empty()){continue;}let(Some(a),Some(b))=(e["candidateNodeIds"][0].as_u64(),e["candidateNodeIds"][1].as_u64())else{continue;};let(Some(x),Some(y))=(nodes.get(&a),nodes.get(&b))else{continue;};let mut attrs=base.clone();attrs["actualOriginalSourceConnectorWitness"]=e.clone();attrs["actualOriginalSourceConnectorAssignment"]=projected_connector_assignment(geom,e);attrs["actualSourceConnectorDirectionNotPhysicalCausalFlow"]=json!(true);
 if e["actualConditionalTerminalDirection"]=="bidirectional-shape-evidence"&&e["terminal0ArrowShapeWitness"]["conditionalUniqueMeasuredTerminalArrowShape"]==true&&e["terminal1ArrowShapeWitness"]["conditionalUniqueMeasuredTerminalArrowShape"]==true{relation(&mut relations,&scope,fact,x,y,"source-conditional-directed-connection",attrs.clone());relation(&mut relations,&scope,fact,y,x,"source-conditional-directed-connection",attrs);}
 else if let(Some(from),Some(to))=(e["candidateFrom"].as_u64(),e["candidateTo"].as_u64()){if [from,to].into_iter().collect::<BTreeSet<_>>()!=BTreeSet::from([a,b]){continue;}let(Some(from),Some(to))=(nodes.get(&from),nodes.get(&to))else{continue;};relation(&mut relations,&scope,fact,from,to,"source-conditional-directed-connection",attrs);}
 else{relation(&mut relations,&scope,fact,x,y,"source-conditional-undirected-connection",attrs);}}
 }
 if observations.is_empty(){return None;}Some(json!({"schema":"asterion.control.exact-original-direct-pixel-observer-scene-projection/1","actualOriginalSourceRoot":root,"actualOriginalSourceFactId":fact,"actualOriginalSourceRasterSha256":raster,"actualOriginalRasterExtent":[w,h],"actualOriginalSourceCoordinateScope":scope,"actualOriginalPixelSourceObservations":observations,"actualOriginalPixelSourceRelations":relations,"physicalIdentityOrCauseNotEstablished":true,"newCaptureOrExecutionAuthorized":false}))}
pub(super) fn append_graph(g:&mut Graph,root:&str,fact:&str,v:&Value){let Some(p)=project(root,fact,v)else{return;};for row in p["actualOriginalPixelSourceObservations"].as_array().into_iter().flatten(){let(Some(id),Some(scope),Some(kind))=(row["sourceNode"].as_str(),row["sourceScope"].as_str(),row["observationKind"].as_str())else{continue;};g.node(root,id,fact);if let Some(n)=g.nodes.get_mut(id){n.kind=kind.into();}g.box_measurement(id,fact,&row["sourceRasterSha256"],&row["normalizedBounds"],scope);if let Some(n)=g.nodes.get_mut(id){for m in n.measurements.iter_mut().filter(|m|m["kind"]=="source-relative-image-region-box"&&m["sourceWitnessFactId"]==fact){m["exactNativeOriginalSourceRasterCoordinateIdentity"]=json!(scope);m["actualNativeOriginalRasterExtent"]=p["actualOriginalRasterExtent"].clone();}n.measurements.push(json!({"kind":"actual-original-direct-pixel-observer-projection","sourceWitnessFactId":fact,"actualOriginalObserverAttributes":row["attributes"]}));}if let Some(t)=row["attributes"]["actualConditionalOriginalPixelGlyphText"].as_str(){g.label(id,t,fact,"native-source-original-pixel-ocr-hypothesis");}}
 for r in p["actualOriginalPixelSourceRelations"].as_array().into_iter().flatten(){let(Some(a),Some(b),Some(kind))=(r["fromSourceNode"].as_str(),r["toSourceNode"].as_str(),r["relation"].as_str())else{continue;};g.link(a,b,kind,vec![fact.into()],"conditional-original-direct-pixel-observer-relationship");}}
/// Revalidate the exact projected raw connector relation for later native
/// graph, discourse and role-significance inference. A conditional arrow
/// interpretation remains distinct from independent observed connectivity;
/// neither authorizes physical semantics, causation or a fabricated edge.
/// A document-page raster and its exact text geometry are one original
/// observation. Validate the same measured path as the pixel-only observer,
/// but retain the PDF page, text-layer identity and finite boundary incidence.
/// Connector-terminal incidence is not a connection between framed roles.
pub(super) fn original_document_connector_direction(relation:&Value,first:&Value,second:&Value)->Option<bool>{
 if relation["relation"]!="sourceConnection"||first["scope"]!=second["scope"]||first["sourceRoot"]!=second["sourceRoot"]||first["id"]!=relation["from"]||second["id"]!=relation["to"]||first["observationKind"]!="actual-original-document-framed-region-and-text"||second["observationKind"]!="actual-original-document-framed-region-and-text"{return None;}
 let raster=first["scope"]["pin"].as_str().filter(|v|pin(v))?;let root=first["sourceRoot"].as_str()?;
 let finite_pair=|p:&Value|p.as_array().is_some_and(|a|a.len()==2&&a.iter().all(|n|n.as_f64().is_some_and(f64::is_finite)));
 let first_attributes=first["sourceAttributes"].as_array()?;let second_attributes=second["sourceAttributes"].as_array()?;
 for w in relation["sourceAttributes"].as_array().into_iter().flatten(){
  let Some(doc)=w["actualOriginalDocumentSha256"].as_str().filter(|v|pin(v))else{continue};let Some(page)=w["actualOriginalPageOrdinal"].as_u64()else{continue};let Some(text)=w["actualOriginalTextGeometrySha256"].as_str().filter(|v|pin(v))else{continue};
  if w["actualOriginalPageRasterSha256"]!=raster||first["scope"]["coordinates"]!=format!("original-document:{doc}:page:{page}:text:{text}:raster:{raster}"){continue;}
  let Some(fact)=w["actualOriginalSourceFactId"].as_str()else{continue};
  let shares=|v:&Value|v["sourceFacts"].as_array().is_some_and(|a|a.iter().any(|r|r["sourceRoot"]==root&&r["sourceFactId"]==fact&&r["sourceFactDigest"].as_str().is_some_and(pin)));
  if !shares(first)||!shares(second)||!shares(relation){continue;}
  let matching=|a:&Value|a["actualOriginalDocumentSha256"]==doc&&a["actualOriginalPageOrdinal"]==page&&a["actualOriginalPageRasterSha256"]==raster&&a["actualOriginalTextGeometrySha256"]==text&&a["actualOriginalSourceFactId"]==fact;
  let Some(a)=first_attributes.iter().filter(|a|matching(a)).map(|a|&a["actualOriginalFramedNodeWitness"]).find(|n|n["nodeId"].as_u64().is_some())else{continue};
  let Some(b)=second_attributes.iter().filter(|a|matching(a)).map(|a|&a["actualOriginalFramedNodeWitness"]).find(|n|n["nodeId"].as_u64().is_some())else{continue};
  let (x,y)=(a["nodeId"].as_u64()?,b["nodeId"].as_u64()?);if x==y||first["sourceNode"]!=format!("{root}:native-doc:{page}:diagram-node:{x}")||second["sourceNode"]!=format!("{root}:native-doc:{page}:diagram-node:{y}"){continue;}
  let e=&w["actualOriginalMeasuredSourceConnector"];if e["semanticDependencyOrCausalityEstablished"]!=false||e["directionConditionalOnObservedArrowShape"]!=true{continue;}
  let Some(ids)=e["candidateNodeIds"].as_array().filter(|v|v.len()==2)else{continue};let (Some(i),Some(j))=(ids[0].as_u64(),ids[1].as_u64())else{continue};if i==j||BTreeSet::from([i,j])!=BTreeSet::from([x,y]){continue;}
  let path=&e["actualGlobalSourcePathAssignmentWitness"];if path["actualSourcePathGeometryQualified"]!=true||path["actualSourcePathNotNewlyPainted"]!=true||path["actualOriginalStrokePathWitnesses"]!=e["originalStrokeWitnesses"]{continue;}
  let Some(strokes)=e["originalStrokeWitnesses"].as_array().filter(|v|!v.is_empty())else{continue};
  if !strokes.iter().all(|r|r["strokeId"].as_u64().is_some()&&r["pixelEndpoints"].as_array().is_some_and(|v|v.len()==2&&v.iter().all(finite_pair))&&r["sourceStrokeThickness"].as_u64().is_some_and(|n|n>0)){continue;}
  let Some(endpoints)=path["actualSourceEndpointAssignmentWitnesses"].as_array().filter(|v|v.len()==2)else{continue};
  let bounds=|role:u64|if role==x{&a["originalPixelBounds"]}else{&b["originalPixelBounds"]};
  if !endpoints.iter().zip([i,j]).all(|(p,role)|p["actualIndependentGeometryQualification"]==true&&p["actualOriginalBoundaryIncidenceNotInvented"]==true&&p["actualSourceBoundaryBounds"]==*bounds(role)&&finite_pair(&p["actualOriginalFiniteShaftEntryIntersection"])&&p["actualOriginalBoundaryApproachPixelWitnesses"].as_array().is_some_and(|v|!v.is_empty())&&strokes.iter().any(|r|r["strokeId"]==p["actualOriginalTerminalStrokeId"])){continue;}
  if !path["actualOriginalPathContinuationWitnesses"].as_array().is_some_and(|v|v.len()+1==strokes.len()&&v.iter().all(|p|p["actualIndependentGapQualification"]==true&&p["occludedOrUnmeasuredGapNotReconstructed"]==false)){continue;}
  let shape=|i:usize|{let h=&e[if i==0{"terminal0ArrowShapeWitness"}else{"terminal1ArrowShapeWitness"}];h["conditionalUniqueMeasuredTerminalArrowShape"]==true&&h["physicalOrSemanticDirectionEstablished"]==false&&h["negativeWingObservedPixels"].as_array().is_some_and(|a|!a.is_empty())&&h["positiveWingObservedPixels"].as_array().is_some_and(|a|!a.is_empty())};
  let direction=e["actualConditionalTerminalDirection"].as_str()?;
  if relation["sourceRelation"]=="source-conditional-directed-connection"&&e["candidateFrom"]==x&&e["candidateTo"]==y{
   if direction=="toward-first-terminal-shape-evidence"&&i==y&&shape(0)||direction=="toward-second-terminal-shape-evidence"&&j==y&&shape(1)||direction=="bidirectional-shape-evidence"&&shape(0)&&shape(1){return Some(true);}
  }else if relation["sourceRelation"]=="source-conditional-undirected-connection"&&e["candidateFrom"].is_null()&&e["candidateTo"].is_null(){return Some(false);}
 }None
}
pub(super) fn original_connector_direction(relation:&Value,first:&Value,second:&Value)->Option<bool>{
 if let Some(result)=original_document_connector_direction(relation,first,second){return Some(result);}
 if relation["relation"]!="sourceConnection"||first["scope"]!=second["scope"]||first["sourceRoot"]!=second["sourceRoot"]||first["id"]!=relation["from"]||second["id"]!=relation["to"]{return None;}
 let pin=first["scope"]["pin"].as_str().filter(|v|pin(v))?;
 let frame_id=|o:&Value|o["sourceAttributes"].as_array().into_iter().flatten().find_map(|a|{
  if a["actualOriginalSourceRasterSha256"]!=pin{return None;}let n=&a["actualOriginalPixelDiagramFramedRegion"];let i=n["nodeId"].as_u64()?;
  if o["sourceNode"]!=format!("{}:direct-pixel-diagram-node:{i}",o["sourceRoot"].as_str()?){return None;}Some(i)
 });
 let a=frame_id(first)?;let b=frame_id(second)?;if a==b{return None;}
 for w in relation["sourceAttributes"].as_array().into_iter().flatten(){
  if w["actualOriginalSourceRasterSha256"]!=pin||w["actualSourceConnectorDirectionNotPhysicalCausalFlow"]!=true{continue;}let e=&w["actualOriginalSourceConnectorWitness"];
  if e["semanticDependencyOrCausalityEstablished"]!=false||e["directionConditionalOnObservedArrowShape"]!=true{continue;}
  let node_ids=e["candidateNodeIds"].as_array()?.iter().filter_map(Value::as_u64).collect::<Vec<_>>();if node_ids.len()!=2||node_ids.iter().copied().collect::<BTreeSet<_>>()!=BTreeSet::from([a,b]){continue;}
  let Some(strokes)=e["originalStrokeWitnesses"].as_array().filter(|v|!v.is_empty())else{continue;};
  let finite_pair=|p:&Value|p.as_array().is_some_and(|a|a.len()==2&&a.iter().all(|n|n.as_f64().is_some_and(f64::is_finite)));
  if !strokes.iter().all(|r|r["strokeId"].as_u64().is_some()&&r["pixelEndpoints"].as_array().is_some_and(|p|p.len()==2&&p.iter().all(finite_pair))&&r["sourceStrokeThickness"].as_u64().is_some_and(|n|n>0)){continue;}
  let directly_measured=strokes.iter().all(|r|r["darkSourcePixelSupport"].as_u64().is_some_and(|n|n>0));
  if !directly_measured{
   // A global accepted recovered path uses original finite shaft geometry,
   // measured ink continuation and terminal incidence rather than copying
   // the low-level stroke observer's darkSourcePixelSupport field. Reopen
   // its exact global election and both actual original frame boundaries;
   // missing raw support alone must neither reject nor authorize an edge.
   let path=&e["actualGlobalSourcePathAssignmentWitness"];
   let g=&w["actualOriginalSourceConnectorAssignment"]["actualOriginalGlobalConnectorAssignment"];
   let election=&g["actualGlobalSourceAssignment"];
   if g["actualOriginalPathSearchTruncated"]!=false||path["actualSourcePathGeometryQualified"]!=true||path["actualSourcePathNotNewlyPainted"]!=true||path["actualOriginalStrokePathWitnesses"]!=e["originalStrokeWitnesses"]{continue;}
   let expected=json!(node_ids.iter().map(u64::to_string).collect::<Vec<_>>());
   let accepted=election["actualCandidateAssignmentEvidence"].as_array().into_iter().flatten().filter(|r|r["actualIndependentGeometryQualification"]==true&&r["actualConditionalEndpointRegionIds"]==expected&&r["actualSourceCandidatePathWitness"]==*path&&election["actualAcceptedQualifiedSourcePathCandidateIds"].as_array().is_some_and(|ids|ids.contains(&r["actualCandidatePathId"]))).count();
   if accepted!=1{continue;}
   let original_bounds=|o:&Value,role:u64|o["sourceAttributes"].as_array().into_iter().flatten().find(|r|r["actualOriginalSourceRasterSha256"]==pin&&r["actualOriginalPixelDiagramFramedRegion"]["nodeId"].as_u64()==Some(role)).map(|r|r["actualOriginalPixelDiagramFramedRegion"]["originalPixelBounds"].clone());
   let Some(a_bounds)=original_bounds(first,a)else{continue;};let Some(b_bounds)=original_bounds(second,b)else{continue;};
   let Some(endpoints)=path["actualSourceEndpointAssignmentWitnesses"].as_array().filter(|v|v.len()==2)else{continue;};
   if !endpoints.iter().zip(node_ids.iter()).all(|(p,role)|p["actualIndependentGeometryQualification"]==true&&p["actualOriginalBoundaryIncidenceNotInvented"]==true&&&p["actualSourceBoundaryBounds"]==(if *role==a{&a_bounds}else{&b_bounds})&&finite_pair(&p["actualOriginalFiniteShaftEntryIntersection"])&&p["actualOriginalBoundaryApproachPixelWitnesses"].as_array().is_some_and(|v|!v.is_empty())&&strokes.iter().any(|r|r["strokeId"]==p["actualOriginalTerminalStrokeId"])){continue;}
   if !path["actualOriginalPathContinuationWitnesses"].as_array().is_some_and(|v|v.len()+1==strokes.len()&&v.iter().all(|p|p["actualIndependentGapQualification"]==true&&p["occludedOrUnmeasuredGapNotReconstructed"]==false&&p["actualOriginalGapPixelWitnesses"].as_array().is_some_and(|v|!v.is_empty()))){continue;}
  }
  let shape=|i:usize|{let h=&e[if i==0{"terminal0ArrowShapeWitness"}else{"terminal1ArrowShapeWitness"}];h["conditionalUniqueMeasuredTerminalArrowShape"]==true&&h["positiveWingObservedPixels"].as_array().is_some_and(|v|!v.is_empty())&&h["negativeWingObservedPixels"].as_array().is_some_and(|v|!v.is_empty())};
  let direction=e["actualConditionalTerminalDirection"].as_str()?;
  if direction=="bidirectional-shape-evidence"&&shape(0)&&shape(1)&&relation["sourceRelation"]=="source-conditional-directed-connection"{return Some(true);}
  if relation["sourceRelation"]=="source-conditional-directed-connection"&&e["candidateFrom"].as_u64()==Some(a)&&e["candidateTo"].as_u64()==Some(b){
   if direction=="toward-first-terminal-shape-evidence"&&node_ids[0]==b&&shape(0)||direction=="toward-second-terminal-shape-evidence"&&node_ids[1]==b&&shape(1){return Some(true);}
  }else if relation["sourceRelation"]=="source-conditional-undirected-connection"&&e["candidateFrom"].is_null()&&e["candidateTo"].is_null(){return Some(false);}
 }None
}
/// A native original utterance role can be a conditional reference to an
/// actual source glyph lattice, not a decoded/confirmed source label. Every
/// requested character must be supported by original observed alternatives.
pub(super) fn align_reference(attributes:&[Value],phrase:&str,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<Value>,bool),String>{
 let mut out=Vec::new();let mut seen=BTreeSet::new();let mut complete=true;
 for a in attributes{stop(c)?;let mut evidence=Vec::new();if a["actualOriginalPixelGlyphSequenceEvidence"].is_object(){evidence.push(&a["actualOriginalPixelGlyphSequenceEvidence"]);}for r in a["actualOriginalPixelDiagramFramedRegion"]["conditionalSourceNodeLabelEvidence"].as_array().into_iter().flatten(){if r["conditionalGlyphSequenceEvidence"].is_object(){evidence.push(&r["conditionalGlyphSequenceEvidence"]);}}
  for e in evidence{let chars=phrase.chars().filter(|x|x.is_alphanumeric()).count();if chars==0{continue;}
   let exact_digest=asterion_store::persistence::hash(e.to_string().as_bytes());if !seen.insert(exact_digest){continue;}
   for lattice in control_perception_core::source_lattice_alignment::from_text_evidence(e){stop(c)?;
    let Some(cost)=control_perception_core::source_lattice_alignment::alignment_work(&lattice,phrase)else{continue;};
    let Some(bytes)=control_perception_core::source_lattice_alignment::alignment_memory(&lattice,phrase,true)else{complete=false;continue;};if cost>*work||bytes>memory{complete=false;continue;}*work-=cost;
    if let Some(r)=control_perception_core::source_lattice_alignment::align_with_grant(&lattice,phrase,memory,cost){if r.unsupported!=0||r.supported!=chars||r.support_fraction<if chars==1{0.90}else{0.82}||r.score<0.72{continue;}
     out.push(json!({"actualOriginalNativeSourceReferencePhrase":phrase,"actualOriginalSourceGlyphSequenceEvidence":e,"actualOriginalPixelGlyphLatticeAlignment":control_perception_core::source_lattice_alignment::alignment_evidence(&r),"conditionalSourceRoleReferenceNotDecodedSourceLabel":true,"originalSourceTextNotReconstructed":true}));
    }
   }
  }
 }
 Ok((out,complete))
}
