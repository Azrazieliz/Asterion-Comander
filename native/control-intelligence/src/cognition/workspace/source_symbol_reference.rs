//! Open symbol/text-to-region interpretation on actual original source geometry.
//! A cue's printed meaning, its projected attachment, and the possible
//! physical referent are different things. Competing attachments are retained
//! instead of promoting nearest text or an OCR candidate into a class fact.
use super::*;
#[derive(Clone)]struct Candidate{id:String,geometry:Value,explicit:Vec<String>,measured:Vec<String>,known:Vec<String>,refs:Vec<SourceRef>,rank:(u8,u8,u8,u8),distance:f64,alias_ids:Vec<String>}
fn label(c:&Cue)->bool{matches!(c.authority.as_str(),"original-document-text-geometry"|"exact-selected-serialized-source-text"|"attributed-original-document-text")||c.authority.contains("ocr-hypothesis")||c.authority=="native-source-recording-visual-text-recognition-hypothesis"}
fn norm(s:&str)->String{token(s).join(" ")}
/// A source-independent lexical glyph reading is a *conditional source
/// text cue*, not a class-role name. Rejoin it to its original exact pixel
/// glyph sequence and concept receipt before admitting it as possible text
/// in the independent projected attachment search.
fn lexical_text_cues(scene:&Scene,o:&Occurrence)->Vec<Cue>{let mut out=Vec::new();for r in &o.source_attributes{
 if r["actualOriginalGlyphOccurrence"]!=o.id.as_str()||r["originalObjectiveVocabularyUsed"]!=false||r["actualPrintedTextIdentityEstablished"]!=false||r["actualPhysicalRoleOrClassEstablished"]!=false{continue;}
 let(Some(text),Some(digest))=(r["actualConditionalFullSourceLabel"].as_str().filter(|v|!v.trim().is_empty()),r["actualOriginalGlyphSourceDigest"].as_str().filter(|v|valid_pin(v)))else{continue;};
 if !o.source_attributes.iter().any(|a|{let e=&a["actualOriginalPixelGlyphSequenceEvidence"];e["schema"]=="asterion.control.owned-generic-source-glyph-sequence/1"&&e["actualOriginalTextIdentityEstablished"]==false&&fingerprint(e)==digest})||!r["actualOriginalGlyphWordReadings"].as_array().is_some_and(|x|!x.is_empty()&&x.iter().all(|w|w["actualCloseAlternativeSearchCompleted"]==true&&w["actualUniqueConditionalLexicalReading"]==true)){continue;}
 for c in scene.concepts.iter().filter(|c|c.occurrence==o.id&&c.authority=="conditional-native-original-source-lexical-glyph-reading"&&c.phrase==text&&!c.source_facts.is_empty()&&c.source_facts.iter().all(|f|o.source_facts.contains(f))){out.push(Cue{text:text.into(),authority:"conditional-native-original-source-lexical-glyph-reading".into(),source_facts:c.source_facts.clone()});}
 }out
}
fn area(b:[f64;4])->f64{(b[2]-b[0])*(b[3]-b[1])}
fn bounds(a:[f64;4],b:[f64;4])->(f64,f64,f64,f64){let inter=(a[2].min(b[2])-a[0].max(b[0])).max(0.)*(a[3].min(b[3])-a[1].max(b[1])).max(0.);let gap_x=(a[0].max(b[0])-a[2].min(b[2])).max(0.);let gap_y=(a[1].max(b[1])-a[3].min(b[3])).max(0.);let ac=[(a[0]+a[2])/2.,(a[1]+a[3])/2.];let bc=[(b[0]+b[2])/2.,(b[1]+b[3])/2.];(inter/area(a),gap_x.hypot(gap_y),(ac[0]-bc[0]).hypot(ac[1]-bc[1]),area(b)/area(a))}
fn point(o:&Occurrence)->Option<[f64;2]>{o.source_attributes.iter().find_map(|x|{if x["actualTextExtentNotMeasured"]!=true{return None;}let p=serde_json::from_value::<[f64;2]>(x["actualNormalizedTextAnchor"].clone()).ok()?;p.iter().all(|v|v.is_finite()&&*v>=0.&&*v<=1.).then_some(p)})}
fn explicit_attachment(r:&Relation)->bool{matches!(r.source_relation.as_str(),"source-text-candidate-region-association"|"source-candidate-caption-panel-association"|"conditional_partial_document_label_target")}
fn terminal(r:&Relation)->bool{matches!(r.source_relation.as_str(),"source-connector-first-candidate-terminal"|"source-connector-second-candidate-terminal"|"source-conditional-first-connector-terminal"|"source-conditional-second-connector-terminal")}
fn context(o:&Occurrence)->&'static str{match &o.scope{Scope::Artifact{..}=>"serialized-artifact-symbol-or-source-text",Scope::Raster{..}if o.source_root.starts_with("reviewed-preview:")||o.source_root.starts_with("reviewed-screen")=>"reviewed-screen-projection",Scope::Raster{..}if o.source_root.contains("document")=>"document-raster-projection",Scope::Raster{..}=>"original-raster-projection-physical-referent-unresolved",_=>"unknown-source-domain"}}
fn lexical_roles(scene:&Scene,id:&str,text:&str)->Vec<String>{let t=norm(text);scene.concepts.iter().filter(|x|x.occurrence==id&&x.qualified_prior_reference.is_some()&&norm(&x.phrase)==t).map(|x|x.id.clone()).collect()}
/// A frame and an independently measured glyph crop can be two exact
/// sub-witnesses inside **one** original raster fact. Source fact identity
/// is provenance, not operand identity. Demanding two fact IDs for this
/// within-source attachment rejects every actual diagram observer label.
fn original_frame(o:&Occurrence)->Option<&Value>{
 let Scope::Raster{pin,..}=&o.scope else{return None;};let bounds=o.normalized_bounds?;
 for a in &o.source_attributes{let n=&a["actualOriginalPixelDiagramFramedRegion"];
  let (Some(i),Some(w),Some(h))=(n["nodeId"].as_u64(),a["actualOriginalSourceRasterDimensions"][0].as_u64(),a["actualOriginalSourceRasterDimensions"][1].as_u64())else{continue;};
  if a["actualOriginalSourceRasterSha256"]!=pin.as_str()||w==0||h==0||o.source_node!=format!("{}:direct-pixel-diagram-node:{i}",o.source_root){continue;}
  let Ok(b)=serde_json::from_value::<[u64;4]>(n["originalPixelBounds"].clone())else{continue;};if json!(bounds)!=json!([b[0]as f64/w as f64,b[1]as f64/h as f64,b[2]as f64/w as f64,b[3]as f64/h as f64]){continue;}
  if n["rasterFrameStrokeIds"].as_array().is_none_or(|x|x.is_empty())&&!control_perception_core::document_diagram::valid_source_contour_anchor(n,w as usize,h as usize){continue;}
  return Some(n);
 }None
}
/// The exact original crop wrapper can share its independently immutable
/// glyph sequence with the canonical observation. Legacy full wrappers
/// remain valid; a compact wrapper is rejoined to the exact sequence and
/// original full-row digest before any source attachment is qualified.
fn glyph_region_digest(row:&Value,sequence:&Value)->String{
 let Some(fields)=row.as_object()else{return String::new();};
 let mut original=fields.iter().map(|(k,v)|(k.as_str(),v)).collect::<BTreeMap<_,_>>();
 if !original.contains_key("conditionalGlyphSequenceEvidence"){original.insert("conditionalGlyphSequenceEvidence",sequence);}
 asterion_store::persistence::hash(serde_json::to_string(&original).unwrap_or_default().as_bytes())
}
fn complete_original_glyph_region(row:&Value,sequence:&Value,attributes:&Value)->bool{
 if !row.is_object()||!sequence.is_object(){return false;}
 if row["conditionalGlyphSequenceEvidence"].is_object(){return row["conditionalGlyphSequenceEvidence"]==*sequence;}
 attributes["actualOriginalPixelGlyphObserverRegionSha256"].as_str().is_some_and(|p|valid_pin(p)&&p==glyph_region_digest(row,sequence))
}
fn original_frame_glyph_matches(original:&Value,projected:&Value,sequence:&Value)->bool{
 if original["conditionalGlyphSequenceEvidence"]!=*sequence{return false;}
 if original==projected{return true;}
 let(Some(a),Some(b))=(original.as_object(),projected.as_object())else{return false;};
 !b.contains_key("conditionalGlyphSequenceEvidence")&&a.len()==b.len()+1&&b.iter().all(|(k,v)|a.get(k)==Some(v))
}
fn original_glyph_crop(o:&Occurrence)->Option<(&Value,&Value)>{
 let Scope::Raster{pin,..}=&o.scope else{return None;};let bounds=o.normalized_bounds?;
 for a in &o.source_attributes{if a["actualOriginalSourceRasterSha256"]!=pin.as_str(){continue;}let r=&a["actualOriginalPixelGlyphObserverRegion"];let e=&a["actualOriginalPixelGlyphSequenceEvidence"];
  if e["schema"]!="asterion.control.owned-generic-source-glyph-sequence/1"||e["actualOriginalTextIdentityEstablished"]!=false||!complete_original_glyph_region(r,e,a){continue;}
  let Some(crop)=r["actualLabelCropInkSha256"].as_str().or_else(||r["actualOriginalResolutionCropInkSha256"].as_str()).filter(|p|valid_pin(p))else{continue;};
  if crop.is_empty(){continue;}let b=r.get("actualOriginalLabelPixelBounds").or_else(||r.get("actualOriginalTextRegionBounds"))?;
  let (Some(w),Some(h))=(a["actualOriginalSourceRasterDimensions"][0].as_u64(),a["actualOriginalSourceRasterDimensions"][1].as_u64())else{continue;};
  if w==0||h==0{continue;}let Ok(b)=serde_json::from_value::<[u64;4]>(b.clone())else{continue;};
  if json!(bounds)!=json!([b[0]as f64/w as f64,b[1]as f64/h as f64,b[2]as f64/w as f64,b[3]as f64/h as f64]){continue;}return Some((r,e));
 }None
}
fn exact_original_frame_attachment(o:&Occurrence,t:&Occurrence,r:&Relation)->Option<Value>{
 if o.source_root!=t.source_root||o.scope!=t.scope||!explicit_attachment(r)||r.from!=o.id||r.to!=t.id{return None;}
 let frame=original_frame(t)?;let (glyph,sequence)=original_glyph_crop(o)?;let i=frame["nodeId"].as_u64()?;
 let j=frame["conditionalSourceNodeLabelEvidence"].as_array()?.iter().position(|row|original_frame_glyph_matches(row,glyph,sequence))?;
 if o.source_node!=format!("{}:direct-pixel-diagram-node:{i}:label:{j}",o.source_root){return None;}
 if !r.source_attributes.iter().any(|a|a["actualOriginalFramedSourceLabelRegionId"].as_u64()==Some(i)&&complete_original_glyph_region(&a["actualOriginalPixelGlyphObserverRegion"],sequence,a)&&glyph_region_digest(&a["actualOriginalPixelGlyphObserverRegion"],sequence)==glyph_region_digest(glyph,sequence)&&a["actualOriginalPixelGlyphSequenceEvidence"]==*sequence&&a["actualOriginalSourceLabelAssemblyWitness"]==frame["actualSourceRegionLocalTextHierarchy"]){return None;}
 Some(json!({"actualOriginalFrameSourceOccurrence":t.id,"actualOriginalGlyphCropOccurrence":o.id,"actualOriginalFrameNodeId":i,"actualOriginalFrameGlyphReadingUnitIndex":j,"actualOriginalFrameBounds":frame["originalPixelBounds"],"actualOriginalFrameStrokeIds":frame["rasterFrameStrokeIds"],"actualOriginalFrameContourWitnessDigest":fingerprint(&frame["actualOriginalClosedContourAnchor"]),"actualOriginalGlyphCropInkSha256":glyph["actualLabelCropInkSha256"],"actualOriginalGlyphSequenceDigest":fingerprint(sequence),"actualOriginalFrameAndGlyphDistinctSubwitnessesInSameSourceFact":true,"actualOriginalFrameTextAssemblyNotPhysicalIdentity":true}))
}
/// Independently observed original frame and original glyph crop may also
/// come from different observer facts of the same original raster. Only
/// fully interior text, exact frame geometry and an actual crop qualify;
/// proximity alone does not establish a projected role attachment.
fn exact_projected_frame_geometry(o:&Occurrence,t:&Occurrence)->Option<Value>{
 if o.scope!=t.scope{return None;}let frame=original_frame(t)?;let (glyph,sequence)=original_glyph_crop(o)?;
 let a=o.normalized_bounds?;let b=t.normalized_bounds?;let(covered,_,_,ratio)=bounds(a,b);
 if covered<0.999||ratio<=1.15||a[0]<b[0]||a[1]<b[1]||a[2]>b[2]||a[3]>b[3]{return None;}
 // Bounding boxes of round/irregular anchors alone don't establish that
 // the glyph is in the enclosed support. Use measured closed-contour row
 // runs to require the glyph centre and corners to lie in its interior.
 if frame["rasterFrameStrokeIds"].as_array().is_none_or(|v|v.is_empty()){
  let contour=&frame["actualOriginalClosedContourAnchor"];let p=glyph.get("actualOriginalLabelPixelBounds").or_else(||glyph.get("actualOriginalTextRegionBounds"))?;
  let [x0,y0,x1,y1]=serde_json::from_value::<[u64;4]>(p.clone()).ok()?;let corners=[[x0,y0],[x1.saturating_sub(1),y0],[x0,y1.saturating_sub(1)],[x1.saturating_sub(1),y1.saturating_sub(1)],[(x0+x1)/2,(y0+y1)/2]];
  let runs=contour.get("actualOriginalAnchorInteriorRowRuns")?.as_array()?;
  if !corners.iter().all(|p|runs.iter().any(|r|r[0].as_u64()==Some(p[1])&&r[1].as_u64().is_some_and(|x|x<=p[0])&&r[2].as_u64().is_some_and(|x|x>=p[0]))){return None;}
 }
 Some(json!({"actualOriginalFrameSourceOccurrence":t.id,"actualOriginalGlyphCropOccurrence":o.id,"actualOriginalFrameBounds":frame["originalPixelBounds"],"actualOriginalFrameStrokeIds":frame["rasterFrameStrokeIds"],"actualOriginalGlyphCropRegion":glyph,"actualOriginalGlyphSequenceDigest":fingerprint(sequence),"actualIndependentSameRasterProjectedFrameAndGlyphWitnesses":true,"actualOriginalGlyphCoverFraction":covered,"actualOriginalFrameGeometryNotPhysicalIdentity":true}))
}
fn same_projected_target(a:&Occurrence,b:&Occurrence)->bool{
 if a.scope!=b.scope||a.normalized_bounds.is_none()||a.normalized_bounds!=b.normalized_bounds||!matches!(&a.scope,Scope::Raster{..}){return false;}
 // Keep aliases of *projection*, not physical identity. At least one exact
 // original frame witness is necessary; unrelated equal-sized semantic
 // regions elsewhere in a document do not become aliases.
 original_frame(a).is_some()||original_frame(b).is_some()
}
fn assess(scene:&Scene,o:&Occurrence,t:&Occurrence,cue:&Cue,index:&BTreeMap<String,Vec<String>>,text_occurrences:&BTreeMap<String,Vec<Cue>>)->Option<Candidate>{
 if o.id==t.id||o.scope!=t.scope||text_occurrences.contains_key(&t.id)&&original_frame(t).is_none(){return None;}let b=t.normalized_bounds?;let a=o.normalized_bounds;let anchor=if a.is_none(){Some(point(o)?)}else{None};let (cover,gap,center,ratio)=if let Some(a)=a{let(c,g,d,r)=bounds(a,b);if !c.is_finite()||!r.is_finite(){return None;}(Some(c),g,d,Some(r))}else{let p=anchor?;let dx=(b[0]-p[0]).max(p[0]-b[2]).max(0.);let dy=(b[1]-p[1]).max(p[1]-b[3]).max(0.);(None,dx.hypot(dy),(p[0]-(b[0]+b[2])/2.).hypot(p[1]-(b[1]+b[3])/2.),None)};
 let mut direct=Vec::new();let mut leading=false;let mut frame_attachment=None;let mut measured=Vec::new();let mut refs=cue.source_facts.clone();refs.extend(o.source_facts.clone());refs.extend(t.source_facts.clone());
 let mut terminals_a=BTreeMap::<String,Vec<String>>::new();for id in index.get(&o.id).into_iter().flatten(){let r=&scene.relations[id];let other=if r.from==o.id{&r.to}else{&r.from};if other==&t.id{if explicit_attachment(r){if let Some(w)=exact_original_frame_attachment(o,t,r){frame_attachment=Some(w);}leading|=r.source_attributes.iter().any(|a|a["conditionalLeadingAttachment"]==true);direct.push(id.clone());refs.extend(r.source_facts.clone());}if r.status==Status::Measured&&matches!(r.relation,RelationKind::Contains|RelationKind::Overlaps){measured.push(id.clone());refs.extend(r.source_facts.clone());}}else if terminal(r){terminals_a.entry(other.clone()).or_default().push(id.clone());}}
 // A traced connector terminal pair is a source-specific projected pointer
 // candidate only. No direction or physical relation follows from it.
 for id in index.get(&t.id).into_iter().flatten(){let r=&scene.relations[id];if !terminal(r){continue;}let other=if r.from==t.id{&r.to}else{&r.from};if let Some(arcs)=terminals_a.get(other){for a in arcs{if scene.relations[a].source_relation!=r.source_relation{direct.extend([a.clone(),id.clone()]);refs.extend(scene.relations[a].source_facts.clone());refs.extend(r.source_facts.clone());}}}}
 let known=lexical_roles(scene,&t.id,&cue.text);for id in &known{if let Some(r)=scene.concepts.iter().find(|r|&r.id==id){refs.extend(r.source_facts.clone());}}
 let local_scale=a.map(|a|(a[2]-a[0]).hypot(a[3]-a[1])).unwrap_or(0.).max((b[2]-b[0]).hypot(b[3]-b[1]));let close=gap<=local_scale*0.25;let inside=cover.zip(ratio).is_some_and(|(c,r)|c>=0.95&&r>1.15)||anchor.is_some_and(|p|p[0]>=b[0]&&p[0]<=b[2]&&p[1]>=b[1]&&p[1]<=b[3]);
 if direct.is_empty()&&!inside&&!close{return None;}
 // Distinct source fact evidence from the target is essential; text alone
 // does not generate an invented shape or projected target.
 let frame_geometry=exact_projected_frame_geometry(o,t);
 if !t.source_facts.iter().any(|r|!cue.source_facts.contains(r))&&frame_attachment.is_none()&&frame_geometry.is_none(){return None;}refs.sort();refs.dedup();direct.sort();direct.dedup();measured.sort();measured.dedup();
 let rank=(if frame_attachment.is_some(){4}else if leading{3}else if frame_geometry.is_some(){2}else{u8::from(!direct.is_empty())},u8::from(!known.is_empty()),u8::from(inside),u8::from(!measured.is_empty()));let geometry=json!({"actualLabelSourceBounds":a,"actualSerializedTextAnchor":anchor,"textAnchorDoesNotEstablishTextExtent":anchor.is_some(),"actualTargetSourceBounds":b,"actualProjectedTextCoverFraction":cover,"actualSourceNormalizedBoundaryGap":gap,"actualSourceNormalizedCenterDistance":center,"actualTargetToTextProjectedAreaRatio":ratio,"actualScaleRelativeGap":gap/local_scale,"candidateInsideProjectedTarget":inside,"actualIndependentTargetSourceWitnesses":t.source_facts,"actualExactOriginalFrameLocalGlyphAttachment":frame_attachment,"actualExactIndependentOriginalProjectedFrameGeometry":frame_geometry});
 Some(Candidate{id:t.id.clone(),geometry,explicit:direct,measured,known,refs,rank,distance:if inside{ratio.map(|r|r.ln().abs()).unwrap_or_else(||center/local_scale)}else{gap/local_scale},alias_ids:vec![]})
}
pub(super) fn analyze(scene:&mut Scene,s:&Interaction,objective:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let work=grant["work"].as_u64().unwrap_or(10000);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut remaining=work/7;let q=terms0(objective);let mut scopes=BTreeMap::<Scope,Vec<String>>::new();let mut labels=Vec::new();let mut text_occurrences=BTreeMap::<String,Vec<Cue>>::new();for o in scene.occurrences.values(){if (o.normalized_bounds.is_none()&&point(o).is_none())||!matches!(&o.scope,Scope::Raster{..}|Scope::Artifact{..}){continue;}scopes.entry(o.scope.clone()).or_default().push(o.id.clone());let mut cues=o.source_cues.iter().filter(|x|label(x)).cloned().collect::<Vec<_>>();for c in lexical_text_cues(scene,o){if !cues.iter().any(|v|norm(&v.text)==norm(&c.text)){cues.push(c);}}if !cues.is_empty()&&original_frame(o).is_none(){labels.push(o.id.clone());text_occurrences.insert(o.id.clone(),cues);}}
 labels.sort_by_key(|id|std::cmp::Reverse(text_occurrences[id].iter().flat_map(|x|terms0(&x.text)).filter(|x|q.contains(x)).count()));let mut index=BTreeMap::<String,Vec<String>>::new();for r in scene.relations.values(){index.entry(r.from.clone()).or_default().push(r.id.clone());index.entry(r.to.clone()).or_default().push(r.id.clone());}
 let mut result=Vec::new();let mut pending=Vec::new();let mut proposals=Vec::<(String,String,Candidate,bool)>::new();for oid in labels{stop(c)?;let o=&scene.occurrences[&oid];let ids=&scopes[&o.scope];for cue in &text_occurrences[&oid]{let text=norm(&cue.text);if text.is_empty(){continue;}let cue_id=fingerprint(&(&oid,&cue.source_facts,&text));let mut alternatives=Vec::new();let mut processed=0;for id in ids{if remaining==0{break;}remaining-=1;processed+=1;let t=&scene.occurrences[id];if let Some(a)=assess(scene,o,t,cue,&index,&text_occurrences){alternatives.push(a);}}
  alternatives.sort_by(|a,b|b.rank.cmp(&a.rank).then(a.distance.total_cmp(&b.distance)).then(a.id.cmp(&b.id)));
  // Exact projected coordinate aliases are not competing referents. Keep
  // their original IDs and receipts; compare distinct projected targets.
  let mut grouped=Vec::<Candidate>::new();let mut coordinates=BTreeMap::<String,usize>::new();for candidate in alternatives{let o=&scene.occurrences[&candidate.id];let key=fingerprint(&(&o.scope,o.normalized_bounds));let matched=coordinates.get(&key).copied().filter(|i|same_projected_target(&scene.occurrences[&grouped[*i].id],o));if let Some(i)=matched{let leading=&mut grouped[i];leading.alias_ids.push(candidate.id.clone());leading.refs.extend(candidate.refs.clone());leading.refs.sort();leading.refs.dedup();}else{coordinates.entry(key).or_insert(grouped.len());grouped.push(candidate);}}
  let alternatives=grouped;let complete=processed==ids.len();if !complete{pending.push(json!({"actualSourceTextOccurrence":oid,"actualOriginalTextCueDigest":cue_id,"actualUnexaminedSourceRegionCount":ids.len()-processed}));}
  // Match evidence families, not model confidence. Geometric closeness on
  // its own may prioritize review but cannot qualify a semantic role.
  let unique=complete&&alternatives.first().is_some_and(|a|a.rank.0>0&&(a.rank.0>=2||a.rank.1>0||a.rank.2>0||a.rank.3>0)&&alternatives.iter().skip(1).all(|b|{
   if a.rank>b.rank{return true;}
   // Distinct nested frames can both enclose an original glyph crop.
   // Where both have independently evidenced geometry, the strictly
   // nested smaller actual frame is the projected local label target;
   // an arbitrary nearest/equal-sized overlapping frame isn't selected.
   if a.rank.0<2||a.rank!=b.rank{return false;}let(Some(x),Some(y))=(scene.occurrences[&a.id].normalized_bounds,scene.occurrences[&b.id].normalized_bounds)else{return false;};
   x[0]>=y[0]&&x[1]>=y[1]&&x[2]<=y[2]&&x[3]<=y[3]&&area(x)<0.80*area(y)
  }));
  let hypotheses=alternatives.iter().map(|a|json!({"actualConditionalTargetOccurrence":a.id,"actualMeasuredProjectedGeometry":a.geometry,"actualExplicitSourceAttachmentWitnesses":a.explicit,"actualMeasuredSourceRelationWitnesses":a.measured,"actualIndependentPriorQualifiedRoleMatches":a.known,"actualOriginalSourceFactReferences":a.refs,"actualEvidenceFamilyRankNotConfidence":[a.rank.0,a.rank.1,a.rank.2,a.rank.3],"actualIdenticalProjectedCoordinateAliasOccurrences":a.alias_ids,"conditionalTargetContext":context(&scene.occurrences[&a.id]),"physicalReferentNotEstablished":true})).collect::<Vec<_>>();
  if !alternatives.is_empty(){let selected=if unique{alternatives.first().map(|a|a.id.clone())}else{None};for a in alternatives{let selected=selected.as_ref()==Some(&a.id);proposals.push((oid.clone(),cue.text.clone(),a,selected));}result.push(json!({"actualSourceTextOccurrence":oid,"actualOriginalTextCueDigest":cue_id,"conditionalOriginalSourceText":cue.text,"actualOriginalSourceTextCueAuthority":cue.authority,"actualOriginalSourceTextFactReferences":cue.source_facts,"actualConditionalCompetingTargetBindings":hypotheses,"actualCompleteSourceScopeComparison":complete,"actualUniqueStructurallyCorroboratedProjectedTarget":selected,"sourceTextContext":context(o),"textOrSymbolAttachmentNotPhysicalClassIdentity":true}));}
 }}
 let state=json!({"schema":"asterion.control.source-unified-symbol-reference-interpretation/1","actualSourceTextAndShapeReferenceAlternatives":result,"actualResourceDeferredSourceTextReferenceComparisons":pending,"actualNativeOwnerMeaningDigest":if s.meaning["act"].is_string(){json!(fingerprint(&s.meaning))}else{Value::Null},"physicalObjectIdentityOrSourceTextTruthEstablished":false,"newCaptureOrExecutionAuthorized":false});if crate::cognition::engineering::resident_bytes(&state)?.saturating_mul(2)>memory/8{return Ok(json!({"schema":"asterion.control.source-unified-symbol-reference-interpretation/1","state":"resource-deferred","newCaptureOrExecutionAuthorized":false}));}
 // The original frame observer supplies the reading order of its actual
 // text lines. Compose the complete primary label only from those exact
 // independently resolved glyph-to-frame readings. Do not select one
 // arbitrary line as the role name when a multi-line source unit exists.
 let mut assembly_inputs=BTreeMap::<String,BTreeMap<usize,Vec<(String,String,Vec<SourceRef>)>>>::new();
 for (origin,text,a,selected) in &proposals{if !*selected{continue;}let proof=&a.geometry["actualExactOriginalFrameLocalGlyphAttachment"];let Some(index)=proof["actualOriginalFrameGlyphReadingUnitIndex"].as_u64()else{continue;};
  assembly_inputs.entry(a.id.clone()).or_default().entry(index as usize).or_default().push((origin.clone(),text.clone(),a.refs.clone()));
 }
 let mut assemblies=BTreeMap::<String,(String,Vec<(String,String,Vec<SourceRef>)>,Vec<SourceRef>)>::new();
 for (target,inputs) in assembly_inputs{stop(c)?;let Some(frame)=scene.occurrences.get(&target).and_then(original_frame)else{continue;};let Some(order)=frame["actualSourceRegionLocalTextHierarchy"]["conditionalPrimaryReadingUnit"].as_array().filter(|x|x.len()>1)else{continue;};
  let mut parts=Vec::new();let mut complete=true;let mut unique=BTreeSet::<usize>::new();for row in order{let Some(i)=row.as_u64().map(|i|i as usize)else{complete=false;break;};if !unique.insert(i){complete=false;break;}let Some(values)=inputs.get(&i)else{complete=false;break;};let meanings=values.iter().map(|v|norm(&v.1)).collect::<BTreeSet<_>>();if meanings.len()!=1{complete=false;break;}let Some(v)=values.first()else{complete=false;break;};parts.push(v.clone());}
  if !complete||parts.len()!=order.len(){continue;}let meaning=parts.iter().map(|x|x.1.trim()).collect::<Vec<_>>().join(" ");if meaning.trim().is_empty(){continue;}
  let mut refs=parts.iter().flat_map(|x|x.2.iter().cloned()).collect::<Vec<_>>();refs.sort();refs.dedup();if refs.is_empty(){continue;}assemblies.insert(target,(meaning,parts,refs));
 }
 let mut completed_relations=BTreeMap::<(String,String,String),String>::new();
 for(origin,text,a,selected)in proposals{let Some(id)=scene.relation(&origin,&a.id,RelationKind::SemanticProposition,"conditional original source text or symbol and projected region attachment",Status::Conditional,a.refs.clone(),vec![])else{continue;};if let Some(r)=scene.relations.get_mut(&id){r.source_attributes.push(json!({"conditionalOriginalSourceText":text,"actualMeasuredProjectedGeometry":a.geometry,"actualExplicitSourceAttachmentWitnesses":a.explicit,"actualMeasuredSourceRelationWitnesses":a.measured,"actualIndependentPriorQualifiedRoleMatches":a.known,"actualIdenticalProjectedCoordinateAliasOccurrences":a.alias_ids,"conditionalUniqueStructurallyCorroboratedProjectedTarget":selected,"physicalReferenceEstablished":false}));}
  if selected{completed_relations.insert((origin.clone(),a.id.clone(),text.clone()),id.clone());
   if !assemblies.get(&a.id).is_some_and(|(_,parts,_)|parts.iter().any(|(o,t,_)|o==&origin&&norm(t)==norm(&text))){scene.concept(&a.id,&text,"conditional-source-symbol-attachment-role",a.refs,None);}
  }
 }
 for (target,(meaning,parts,refs)) in assemblies{stop(c)?;let mut witnesses=Vec::new();let mut complete=true;
  for (origin,text,source_facts) in parts{let Some(relation_id)=completed_relations.get(&(origin.clone(),target.clone(),text.clone()))else{complete=false;break;};witnesses.push(json!({"actualOriginalGlyphSourceOccurrence":origin,"actualConditionalOriginalGlyphReading":text,"actualOriginalUniqueProjectedAttachmentRelation":relation_id,"actualOriginalSourceFactReferences":source_facts}));}
  if !complete||witnesses.len()<2{continue;}
  let Some(frame)=scene.occurrences.get(&target).and_then(original_frame)else{continue;};let proof=json!({"actualOriginalCompositeFrameLabelTarget":target,"actualConditionalCompositeOriginalSourceLabel":meaning,"actualOriginalFrameReadingUnitOrder":frame["actualSourceRegionLocalTextHierarchy"]["conditionalPrimaryReadingUnit"],"actualOriginalOrderedGlyphAttachmentReadings":witnesses,"actualOriginalSourceFactReferences":refs,"completeOriginalPrimaryReadingUnit":true,"physicalRoleIdentityEstablished":false});
  if let Some(o)=scene.occurrences.get_mut(&target){o.source_attributes.push(proof);}
  scene.concept(&target,&meaning,"conditional-source-symbol-attachment-role",refs,None);
 }
 Ok(state)
}

pub(super) fn statements(v:&Value)->Vec<String>{let objective=v["actualSourceConditionedHigherOrderReasoning"]["actualOriginalObjective"].as_str().unwrap_or("");let q=terms0(objective);let selected=v["objectiveInterpretation"]["selectedOccurrenceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();let mut out=Vec::new();for row in v["actualUnifiedSymbolReferenceInterpretation"]["actualSourceTextAndShapeReferenceAlternatives"].as_array().into_iter().flatten(){let Some(text)=row["conditionalOriginalSourceText"].as_str()else{continue;};let relevant=!terms0(text).is_disjoint(&q)||row["actualSourceTextOccurrence"].as_str().is_some_and(|id|selected.contains(id));if !relevant{continue;}let count=row["actualConditionalCompetingTargetBindings"].as_array().map_or(0,Vec::len);if row["actualUniqueStructurallyCorroboratedProjectedTarget"].is_string(){out.push(format!("The original source text candidate ‘{text}’ has one structurally corroborated projected attachment among {count} examined candidate regions. That can identify a represented source role, not prove a physical object's class."));}else if count>0{out.push(format!("The source cue ‘{text}’ has {count} possible projected region attachments; its intended referent remains unresolved."));}}out}

/// Retrieve a locally qualified reference from the actual original
/// attachment, not the role name that the attachment may have produced.
/// Candidate-only proximity, arbitrary repeated OCR guesses and learned
/// class names cannot become an exact source identifier foundation.
pub(super) fn qualified_projected_reference(scene:&Scene,r:&Relation)->Option<(Cue,Vec<SourceRef>)>{
    if r.source_relation!="conditional original source text or symbol and projected region attachment"||r.relation!=RelationKind::SemanticProposition||r.status!=Status::Conditional{return None;}
    let (o,t)=(scene.occurrences.get(&r.from)?,scene.occurrences.get(&r.to)?);
    if o.scope!=t.scope||o.id==t.id||r.source_facts.is_empty(){return None;}
    let candidates=r.source_attributes.iter().filter(|a|a["conditionalUniqueStructurallyCorroboratedProjectedTarget"]==true&&a["physicalReferenceEstablished"]==false).collect::<Vec<_>>();
    let texts=candidates.iter().filter_map(|a|a["conditionalOriginalSourceText"].as_str()).collect::<BTreeSet<_>>();
    if texts.len()!=1{return None;}let a=*candidates.first()?;
    let text=a["conditionalOriginalSourceText"].as_str()?;
    // The projected attachment is structurally verified independently of
    // recognition. Reopen exact original frame/glyph evidence in preference
    // to the relation's own selected flag.
    let g=&a["actualMeasuredProjectedGeometry"];
    let explicit=a["actualExplicitSourceAttachmentWitnesses"].as_array().into_iter().flatten().filter_map(Value::as_str).filter_map(|id|scene.relations.get(id)).any(|e|e.source_facts.iter().all(|f|r.source_facts.contains(f))&&exact_original_frame_attachment(o,t,e).is_some_and(|x|x==g["actualExactOriginalFrameLocalGlyphAttachment"]));
    let measured=exact_projected_frame_geometry(o,t).is_some_and(|x|x==g["actualExactIndependentOriginalProjectedFrameGeometry"]);
    // Serialized glyph/text layout can carry an explicit exact original
    // text anchor and measured containment without raster frame strokes.
    let serialized_anchor=o.source_cues.iter().any(|q|q.text==text&&matches!(q.authority.as_str(),"exact-selected-serialized-source-text"|"attributed-original-document-text"|"original-document-text-geometry")&&q.source_facts.iter().all(|f|r.source_facts.contains(f)));
    let linked=serialized_anchor&&g["candidateInsideProjectedTarget"]==true&&a["actualExplicitSourceAttachmentWitnesses"].as_array().into_iter().flatten().filter_map(Value::as_str).filter_map(|id|scene.relations.get(id)).any(|e|explicit_attachment(e)&&((e.from==o.id&&e.to==t.id)||(e.from==t.id&&e.to==o.id))&&e.source_facts.iter().all(|f|r.source_facts.contains(f)));
    if !(explicit||measured||linked){return None;}
    let mut cues=o.source_cues.iter().filter(|q|q.text==text&&matches!(q.authority.as_str(),"exact-selected-serialized-source-text"|"attributed-original-document-text"|"original-document-text-geometry")&&source_role_identity::cue_can_name(o,q)).cloned().collect::<Vec<_>>();
    // A raw source glyph sequence can read arbitrary new designators
    // without a lexical dictionary or the document's own label as a
    // recognition template. Its actual selected glyph strings must
    // reconstruct the exact source reading, including case and separators.
    if original_glyph_crop(o).is_some_and(|(_,e)|e["conditionalSourceText"]==text&&control_perception_core::source_glyph_sequence::conditional_source_text_supported(e)){
        cues.extend(o.source_cues.iter().filter(|q|q.text==text&&q.authority=="native-source-original-pixel-ocr-hypothesis"&&q.source_facts.iter().all(|f|o.source_facts.contains(f))).cloned());
    }
    cues.extend(lexical_text_cues(scene,o).into_iter().filter(|q|q.text==text));
    let cue=cues.into_iter().find(|q|!q.source_facts.is_empty()&&q.source_facts.iter().all(|f|r.source_facts.contains(f)))?;
    if o.source_facts.iter().chain(&t.source_facts).any(|f|!r.source_facts.contains(f)){return None;}
    Some((cue,r.source_facts.clone()))
}

/// Rebuild a composed primary source label from its original frame reading
/// unit and each independently qualified local glyph/text attachment.
pub(super) fn qualified_composed_projected_reference(scene:&Scene,o:&Occurrence)->Option<(Cue,Vec<SourceRef>)>{
    let frame=original_frame(o)?;
    let order=frame["actualSourceRegionLocalTextHierarchy"]["conditionalPrimaryReadingUnit"].as_array().filter(|o|o.len()>1)?;
    let p=o.source_attributes.iter().find(|p|p["actualOriginalCompositeFrameLabelTarget"]==o.id&&p["actualOriginalFrameReadingUnitOrder"]==json!(order)&&p["completeOriginalPrimaryReadingUnit"]==true&&p["physicalRoleIdentityEstablished"]==false)?;
    let rows=p["actualOriginalOrderedGlyphAttachmentReadings"].as_array().filter(|r|r.len()==order.len())?;
    let mut parts=vec![];let mut refs=vec![];let mut exact_designator_glyphs=true;let mut seen=BTreeSet::new();
    for (i,w) in order.iter().zip(rows){
        let index=i.as_u64()?;if !seen.insert(index){return None;}let id=w["actualOriginalUniqueProjectedAttachmentRelation"].as_str()?;let r=scene.relations.get(id)?;
        if r.to!=o.id||w["actualOriginalGlyphSourceOccurrence"]!=r.from||!r.source_attributes.iter().any(|a|a["actualMeasuredProjectedGeometry"]["actualExactOriginalFrameLocalGlyphAttachment"]["actualOriginalFrameGlyphReadingUnitIndex"]==index){return None;}
        let (cue,proof)=qualified_projected_reference(scene,r)?;
        if w["actualConditionalOriginalGlyphReading"]!=cue.text||w["actualOriginalSourceFactReferences"]!=json!(proof){return None;}
        exact_designator_glyphs&=cue.authority!="conditional-native-original-source-lexical-glyph-reading";
        parts.push(cue.text);refs.extend(proof);
    }
    refs.sort();refs.dedup();let text=parts.iter().map(|t|t.trim()).collect::<Vec<_>>().join(" ");
    if p["actualConditionalCompositeOriginalSourceLabel"]!=text||p["actualOriginalSourceFactReferences"]!=json!(refs){return None;}
    Some((Cue{text,authority:if exact_designator_glyphs{"conditional-current-original-composed-source-designator-reading"}else{"conditional-native-original-source-lexical-glyph-reading"}.into(),source_facts:refs.clone()},refs))
}
