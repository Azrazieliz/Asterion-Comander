//! Admission for exact original pixel observer projections. The selected
//! host raster is checked independently by Android; the native boundary also
//! verifies the complete body and every measured crop scope.
use super::*;
fn pin(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))}
fn bounds(v:&Value,w:u64,h:u64)->bool{serde_json::from_value::<[u64;4]>(v.clone()).is_ok_and(|[a,b,c,d]|a<c&&b<d&&c<=w&&d<=h)}
fn glyph(v:&Value)->bool{
 v["schema"]=="asterion.control.owned-generic-source-glyph-sequence/1"&&
 v["actualOriginalTextIdentityEstablished"]==false&&v["dictionaryCompletionOrMissingGlyphReconstructionUsed"]==false&&v["externalModelUsed"]==false&&
 pin(&v["ownedClassifierBasisSha256"])&&v["actualPixelGlyphCandidates"].as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|g|g["sourceGlyphIdentityEstablished"]==false))
}
impl Source{
 pub(super) fn original_pixel_source_provenance(&self)->Result<(),String>{
  let text_prefix="reviewed-source-oriented-glyph:";let diagram_prefix="reviewed-source-labelled-diagram:";
  let text_predicate="image_original_pixel_oriented_glyph_regions";let diagram_predicate="image_original_pixel_labelled_diagram";
  let is_text=self.source_root.starts_with(text_prefix)||self.facts.iter().any(|f|f.atom.predicate==text_predicate);
  let is_diagram=self.source_root.starts_with(diagram_prefix)||self.facts.iter().any(|f|f.atom.predicate==diagram_predicate);
  if !is_text&&!is_diagram{return Ok(());}
  let invalid=||"E_EVIDENCE: exact original pixel glyph or diagram source receipt differs".to_owned();
  if is_text&&is_diagram||self.kind!="local-image-measurement"||self.facts.len()!=1||!self.rules.is_empty()||!self.grammar_sources.is_empty()||self.source_revision!=self.source_sha256||asterion_store::persistence::hash(self.text.as_bytes())!=self.source_revision{return Err(invalid());}
  let (prefix,predicate,dimension)=if is_text{(text_prefix,text_predicate,"actualOriginalRasterDimensions")}else{(diagram_prefix,diagram_predicate,"actualSourceRasterDimensions")};
  let body:Value=serde_json::from_str(&self.text).map_err(|_|invalid())?;
  let fact=&self.facts[0];
  if self.source_root!=format!("{prefix}{}",self.source_revision)||fact.id!=format!("{}:source:fact",self.source_root)||fact.atom.predicate!=predicate||fact.epistemic!=Epistemic::Hypothesis||fact.atom.negative||fact.atom.arguments!=vec![json!(self.source_root),body.clone()]||fact.sources!=vec![self.source_root.clone()]||!pin(&body["originalRasterSha256"])||body["externalModelUsed"]!=false{return Err(invalid());}
  let [w,h]:[u64;2]=serde_json::from_value(body[dimension].clone()).map_err(|_|invalid())?;if w==0||h==0{return Err(invalid());}
  if is_text{
   let rows=body["actualOriginalTextRegions"].as_array().ok_or_else(invalid)?;
   if body["schema"]!="asterion.control.original-pixel-oriented-text-region-context/1"||body["actualAbsenceOfSourceTextNotEstablished"]!=true||body["actualSourceLabelsOrTextLayerSupplied"]!=false||body["actualLineGeometryNotDocumentMeaningEstablished"]!=true||body["actualInspectedOriginalTextRegionCount"]!=rows.len(){return Err(invalid());}
   for a in body["actualNativeSourceGlyphRegionAttempts"].as_array().into_iter().flatten(){if !bounds(&a["actualOriginalTextRegionBounds"],w,h)||!pin(&a["actualOriginalCropInkSha256"]){return Err(invalid());}}
   for r in rows{if r["readableTextIdentityEstablished"]!=false||!bounds(&r["actualOriginalTextRegionBounds"],w,h)||!pin(&r["actualOriginalResolutionCropInkSha256"])||!glyph(&r["conditionalGlyphSequenceEvidence"]){return Err(invalid());}}
  }else{
   let geometry=&body["actualSourceRasterGeometry"];if !control_perception_core::document_diagram::valid_source_diagram_stroke_references(geometry){return Err(invalid());}let nodes=geometry["sourceFramedNodeCandidates"].as_array().ok_or_else(invalid)?;let edges=geometry["sourceConnectionHypotheses"].as_array().ok_or_else(invalid)?;
   if body["schema"]!="asterion.control.original-pixel-labelled-diagram/1"||!matches!(body["state"].as_str(),Some("conditional-original-framed-labelled-source-topology"|"insufficient-original-framed-source-connectivity"))||body["actualOriginalTextLayerSupplied"]!=false||body["actualDiagramMeaningOrCausalDependencyEstablished"]!=false||geometry["originalExtent"]!=json!([w,h])||geometry["ocrOrSemanticDiagramTruthEstablished"]!=false||nodes.is_empty(){return Err(invalid());}
   let topology=nodes.len()>=2&&(!edges.is_empty()||geometry["actualMeasuredOriginalNestedFrameHierarchy"].as_array().is_some_and(|v|!v.is_empty()));if body["state"]=="conditional-original-framed-labelled-source-topology"&&!topology{return Err(invalid());}
   if body["state"]=="insufficient-original-framed-source-connectivity"&&(body["actualSourceNodeCandidates"]!=nodes.len()||body["actualConditionalSourceConnectionCount"]!=edges.len()||topology){return Err(invalid());}
   for (i,n) in nodes.iter().enumerate(){if n["nodeId"]!=i||!bounds(&n["originalPixelBounds"],w,h)||n["diagramBoxOrTableCellUnverified"]!=true||n["rasterFrameStrokeIds"].as_array().is_none_or(|r|r.len()!=4)&&!control_perception_core::document_diagram::valid_source_contour_anchor(n,w as usize,h as usize){return Err(invalid());}
    for l in n["conditionalSourceNodeLabelEvidence"].as_array().into_iter().flatten(){if l["sourceLabelIdentityEstablished"]!=false||!bounds(&l["actualOriginalLabelPixelBounds"],w,h)||!pin(&l["actualLabelCropInkSha256"])||!glyph(&l["conditionalGlyphSequenceEvidence"]){return Err(invalid());}}
   }
  }Ok(())
 }
}
