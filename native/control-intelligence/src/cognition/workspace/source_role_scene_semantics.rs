//! Ordinary scene meaning must account for source-supported roles that do not
//! participate in a selected pair-motion event. Preserve leading versus
//! competing native class candidates, actual role crop/geometry/appearance
//! witnesses and cross-observer source context without asserting identity.
use super::*;

fn box4(v:&Value)->Option<[f64;4]>{let b:[f64;4]=serde_json::from_value(v.clone()).ok()?;if b.iter().any(|v|!v.is_finite()||*v<0.||*v>1.)||b[0]>=b[2]||b[1]>=b[3]{None}else{Some(b)}}
fn area(a:[f64;4])->f64{(a[2]-a[0])*(a[3]-a[1])}
fn inter(a:[f64;4],b:[f64;4])->f64{(a[2].min(b[2])-a[0].max(b[0])).max(0.)*(a[3].min(b[3])-a[1].max(b[1])).max(0.)}
fn iou(a:[f64;4],b:[f64;4])->f64{inter(a,b)/(area(a)+area(b)-inter(a,b)).max(1e-8)}
fn tokens(s:&str)->BTreeSet<String>{s.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|w|w.len()>2&&!matches!(*w,"the"|"and"|"what"|"which"|"why"|"how"|"subject"|"subjects"|"main"|"equipment"|"identify"|"describe"|"explain"|"scene"|"video"|"happening"|"happened"|"source"|"original"|"actual"|"nearby"|"relationship"|"relationships"|"apparent"|"purpose"|"changes"|"stays"|"place"|"establishes")).map(str::to_owned).collect()}
fn num(v:&Value)->f64{v.as_f64().filter(|x|x.is_finite()).unwrap_or(0.)}
fn valid_box(v:&Value)->bool{box4(v).is_some()}
fn strongest_label(r:&Value)->Option<(&str,bool,usize,f64)>{
 let candidates=r["actualRoleSemanticRankAlternatives"].as_array().cloned().unwrap_or_default();
 let mut ranks=candidates.iter().filter_map(|x|{let label=x["conditionalSourceClassLabel"].as_str()?;let first=x["actualDistinctRoleCropLeadingRankCount"].as_u64().unwrap_or(0)as usize;let top=x["actualDistinctRoleCropTopThreeRankCount"].as_u64().unwrap_or(0)as usize;let margin=x["actualRoleCropLeadingRankMargins"].as_array().into_iter().flatten().filter_map(Value::as_f64).sum::<f64>()/(first.max(1)as f64);Some((label.to_owned(),first,top,margin))}).collect::<Vec<_>>();
 // Return a label reference from original source data, not the temporary
 // ranking. A recurrent top candidate remains uncalibrated source semantics.
 ranks.sort_by(|a,b|b.1.cmp(&a.1).then(b.2.cmp(&a.2)).then(b.3.total_cmp(&a.3)));
 if let Some((label,first,top,margin))=ranks.first(){let actual=r["actualRoleSemanticRankAlternatives"].as_array()?.iter().find(|x|x["conditionalSourceClassLabel"]==label.as_str())?["conditionalSourceClassLabel"].as_str()?;let rival=ranks.get(1).map(|x|x.1).unwrap_or(0);let distinct=*first>=2&&*first>rival&&*margin>0.04;return Some((actual,distinct,*top,*margin));}
 let alternatives=r["repeatedSourceClassHypotheses"].as_array()?;let first=alternatives.first()?;let label=first["originalClassLabel"].as_str()?;let views=first["topFiveOnDistinctSourceFrames"].as_u64().unwrap_or(0)as usize;let median=first["medianRelativeRank"].as_f64().unwrap_or(100.);let rival=alternatives.get(1).and_then(|v|v["medianRelativeRank"].as_f64()).unwrap_or(100.);
 Some((label,views>=2&&median<=1.5&&rival>median,views,0.))
}
pub(super) fn leading_conditional_role_label(r:&Value)->Option<&str>{
 let(label,distinct,_,_)=strongest_label(r)?;distinct.then_some(label)
}
pub(super) fn role_rows(n:&Value,root:&str,source_id:&str,epoch:u64,qualifier:&str,fact:&str)->Vec<Value>{
 let mut out=Vec::new();for r in n["conditionalNativeRoleHypotheses"].as_array().into_iter().flatten().take(16){
  let Some(id)=r["regionId"].as_u64()else{continue;};let label=strongest_label(r).map(|(label,distinct,support,margin)|json!({"conditionalLeadingNativeSourceRoleLabel":label,"actualRepeatedLeadingRankSeparationSupport":distinct,"actualRepeatTopRankOrTopThreeSupportCount":support,"actualMeanNativeLeadingRankMargin":margin,"physicalObjectIdentityEstablished":false}));
  let crops=r["actualOriginalRoleCropReceipts"].as_array().cloned().unwrap_or_default();let track=r["actualOriginalRoleTrackGeometryReceipts"].as_array().cloned().unwrap_or_default();let coverage=&r["actualRoleSourceGeometryCoverage"];let largest=crops.iter().filter_map(|v|box4(&v["actualOriginalRoleCropBox"]).map(|b|(area(b),v))).max_by(|a,b|a.0.total_cmp(&b.0)).map(|(_,v)|v.clone()).unwrap_or(Value::Null);
  let alternatives=r["actualRoleSemanticRankAlternatives"].as_array().cloned().unwrap_or_else(||r["repeatedSourceClassHypotheses"].as_array().cloned().unwrap_or_default());
  out.push(json!({"actualSourceRoot":root,"actualOriginalSourceId":source_id,"actualSourceEpoch":epoch,"actualNativeSourceRoleId":id,"actualSourceFactId":fact,"sourceObservationQualification":qualifier,"conditionalLeadingSourceRoleSemanticEvidence":label,"actualCompetingRoleSemanticCandidateEvidence":alternatives.into_iter().take(5).collect::<Vec<_>>(),"actualOriginalRoleCropReceipts":crops,"actualOriginalRoleTrackGeometryReceipts":track,"actualRoleSourceGeometryCoverage":coverage,"actualLargestInspectedRoleSourceCropReceipt":largest,"actualRepresentativeOriginalRoleAppearanceReceipt":r["actualRepresentativeOriginalRoleAppearanceReceipt"],"physicalObjectClassAndIdentityEstablished":false}));
 }out
}
/// Scene-wide class candidates from the prior verified-label head. The
/// historical held class metric is used only to select whether this model
/// has useful discrimination for the class; it is not confidence on the
/// current source. Distinct original samples remain correlated observations.
pub(super) fn whole_context_candidates(body:&Value)->Vec<Value>{
 let rows=body["actualWholeSourceVerifiedLabelContext"].as_array().cloned().unwrap_or_default();let mut grouped=BTreeMap::<String,Vec<Value>>::new();let sample_count=rows.iter().filter_map(|v|v["actualOriginalSourceRasterSha256"].as_str()).collect::<BTreeSet<_>>().len();
 for view in &rows{let r=&view["actualWholeSourceClassContext"];for candidate in r["actualAllVerifiedLabelClassScores"].as_array().into_iter().flatten().take(8){
  let Some(id)=candidate["sourceClassId"].as_str()else{continue;};let m=&candidate["originalIndependentPhotoClassDiscrimination"];if m["verifiedPositive"].as_u64().unwrap_or(0)<3||m["verifiedNegative"].as_u64().unwrap_or(0)<3||num(&m["rocAuc"])<0.60||num(&m["averagePrecision"])<=num(&m["constantPriorAveragePrecision"])||num(&candidate["actualVisualLogit"])<=0.{continue;}
  let entry=grouped.entry(id.to_owned()).or_default();if entry.iter().any(|v|v["actualOriginalSourceRasterSha256"]==view["actualOriginalSourceRasterSha256"]){continue;}
  entry.push(json!({"actualOriginalSourceRasterSha256":view["actualOriginalSourceRasterSha256"],"actualOriginalSourceOrdinal":view["actualSourceOrdinal"],"actualOriginalWholeSourceCropSha256":view["actualDerivedWholeSourceCropSha256"],"originalConceptHeadSha256":r["originalConceptHeadSha256"],"actualWholeSourceClassCandidateReceipt":candidate}));
 }}
 let mut out=grouped.into_iter().filter_map(|(id,mut witnesses)|{if witnesses.len()<sample_count.min(2).max(1){return None;}witnesses.sort_by_key(|r|r["actualOriginalSourceOrdinal"].as_u64());let mean=witnesses.iter().map(|r|num(&r["actualWholeSourceClassCandidateReceipt"]["actualVisualRelativeRank"])).sum::<f64>()/witnesses.len()as f64;let label=witnesses.first()?["actualWholeSourceClassCandidateReceipt"]["label"].clone();Some(json!({"sourceClassId":id,"conditionalWholeSourceClassLabel":label,"actualWholeSourceClassWitnesses":witnesses,"actualSupportingDistinctSourceRasterCount":witnesses.len(),"actualInspectedWholeSourceRasterCount":sample_count,"meanActualRelativeSourceClassRank":mean,"sceneContextNotLocalizedObjectOrCount":true}))}).collect::<Vec<_>>();
 out.sort_by(|a,b|b["actualSupportingDistinctSourceRasterCount"].as_u64().cmp(&a["actualSupportingDistinctSourceRasterCount"].as_u64()).then(num(&a["meanActualRelativeSourceClassRank"]).total_cmp(&num(&b["meanActualRelativeSourceClassRank"]))));out.truncate(8);out
}
pub(super) fn actual_whole_scene_context(s:&Interaction,objective:&str)->Vec<Value>{
 let relevant=tokens(objective);let mut out=Vec::new();for(root,facts)in s.evidence.original_visual_facts(){for f in facts{if f.atom.negative||!f.valid.contains(s.time)||f.sources.len()!=1||f.sources[0]!=root||f.atom.predicate!="image_open_source_visual_language_context"{continue;}let Some(body)=f.atom.arguments.get(1)else{continue;};for mut row in whole_context_candidates(body){let lexical=row["conditionalWholeSourceClassLabel"].as_str().map(tokens).map_or(0,|t|t.intersection(&relevant).count());row["actualSourceRoot"]=json!(root);row["actualSourceFactId"]=json!(f.id);row["actualObjectiveClassTermOverlap"]=json!(lexical);out.push(row);}}}
 out.sort_by(|a,b|b["actualObjectiveClassTermOverlap"].as_u64().cmp(&a["actualObjectiveClassTermOverlap"].as_u64()).then(b["actualSupportingDistinctSourceRasterCount"].as_u64().cmp(&a["actualSupportingDistinctSourceRasterCount"].as_u64())).then(num(&a["meanActualRelativeSourceClassRank"]).total_cmp(&num(&b["meanActualRelativeSourceClassRank"]))));out.truncate(6);out
}
fn role_whole_source_agreement(row:&Value,body:&Value,root:&str,fact:&str)->Vec<Value>{
 let crops=row["actualOriginalRoleCropReceipts"].as_array().cloned().unwrap_or_default();let alternatives=row["actualCompetingRoleSemanticCandidateEvidence"].as_array().cloned().unwrap_or_default();let mut out=Vec::new();
 for r in whole_context_candidates(body){let Some(cid)=r["sourceClassId"].as_str()else{continue;};let Some(local)=alternatives.iter().find(|r|r["sourceClassId"]==cid||r["classId"]==cid)else{continue;};let mut matches=Vec::new();
  for whole in r["actualWholeSourceClassWitnesses"].as_array().into_iter().flatten(){let Some(crop)=crops.iter().find(|v|v["actualOriginalSourceRasterSha256"]==whole["actualOriginalSourceRasterSha256"]&&v["actualOriginalSourceOrdinal"]==whole["actualOriginalSourceOrdinal"]&&v["actualLeadingNativeRoleClassRankReceipts"].as_array().is_some_and(|r|r.iter().any(|a|a["sourceClassId"]==cid&&a["actualNativeRelativeClassRank"].as_u64().is_some_and(|n|n<=3))))else{continue;};matches.push(json!({"actualLocalSourceRoleCrop":crop,"actualWholeSourceClassContext":whole}));}
  if !matches.is_empty(){out.push(json!({"actualOtherSourceRoot":root,"actualOtherSourceFactId":fact,"sourceClassId":cid,"conditionalRoleAndWholeSourceLabel":r["conditionalWholeSourceClassLabel"],"actualLocalRoleClassEvidence":local,"actualSameRasterLocalAndWholeSourceClassAgreement":matches,"sameRasterCorrelatedModelEvidenceNotIndependentPhysicalIdentity":true}));}
 }out
}
fn role_context_from_other_sources(row:&Value,s:&Interaction)->Vec<Value>{
 let labels=row["conditionalLeadingSourceRoleSemanticEvidence"]["conditionalLeadingNativeSourceRoleLabel"].as_str().map(tokens).unwrap_or_default();
 let crops=row["actualOriginalRoleCropReceipts"].as_array().cloned().unwrap_or_default();let mut result=Vec::new();if crops.is_empty(){return result;}
 for(root,facts)in s.evidence.original_visual_facts(){if root==row["actualSourceRoot"].as_str().unwrap_or(""){continue;}for f in facts{if f.atom.negative||!f.valid.contains(s.time)||f.sources.len()!=1||f.sources[0]!=root{continue;}let args=&f.atom.arguments;
  if f.atom.predicate=="image_open_source_visual_language_context"{let Some(body)=args.get(1)else{continue;};result.extend(role_whole_source_agreement(row,body,root,&f.id));let views=body["sourceViewReceipts"].as_array().cloned().unwrap_or_default();for phrase in body["inducedPhraseHypotheses"].as_array().into_iter().flatten(){let Some(text)=phrase["phraseHypothesis"].as_str()else{continue;};let overlap=labels.intersection(&tokens(text)).count();for w in phrase["actualSourceViewSupport"].as_array().into_iter().flatten(){let Some(i)=w["viewIndex"].as_u64().and_then(|i|views.get(i as usize))else{continue;};let Some(b)=box4(&i["normalizedSourceCropBox"])else{continue;};let Some(actual)=crops.iter().find(|r|r["actualOriginalSourceRasterSha256"]==i["originalSourceRasterSha256"]&&r["actualOriginalSourceOrdinal"]==i["sourceOrdinal"]&&box4(&r["actualOriginalRoleCropBox"]).is_some_and(|p|iou(p,b)>=0.35))else{continue;};
    if result.len()<12{result.push(json!({"actualOtherSourceRoot":root,"actualOtherSourceFactId":f.id,"actualRoleSourceCropReceipt":actual,"actualOverlappingOriginalSourceCropReceipt":i,"conditionalOtherNativePhraseCandidate":text,"actualConditionalPhraseAndRoleLabelTermOverlap":overlap,"actualOwnedSourcePhraseAlignmentWitness":w,"sameOriginalRasterObserverContextNotIndependentWorldIdentity":true}));}
  }}}
  if f.atom.predicate=="image_consistent_scene_graph_hypothesis"{let Some(body)=args.get(1)else{continue;};for n in body["nodes"].as_array().into_iter().flatten(){let Some(b)=box4(&n["box"])else{continue;};let Some(actual)=crops.iter().find(|r|r["actualOriginalSourceRasterSha256"]==body["originalRasterSha256"]&&box4(&r["actualOriginalRoleCropBox"]).is_some_and(|p|iou(p,b)>=0.35))else{continue;};let text=n["label"].as_str().or_else(||n["classLabel"].as_str()).or_else(||n["classAlternatives"].as_array().into_iter().flatten().find(|r|r["classId"]==n["classId"]).and_then(|r|r["label"].as_str())).unwrap_or("");let class_context=n["classAlternatives"].as_array().into_iter().flatten().take(3).cloned().collect::<Vec<_>>();if result.len()<12{result.push(json!({"actualOtherSourceRoot":root,"actualOtherSourceFactId":f.id,"actualRoleSourceCropReceipt":actual,"actualOverlappingOriginalSourceSceneRegion":n["box"],"conditionalOtherNativeSceneClassLabel":text,"actualOtherNativeSceneClassAlternatives":class_context,"sameOriginalRasterModelOverlapNotIndependentObjectIdentityProof":true}));}}
  }
 }}
 result
}
fn salience(r:&Value,objective:&str)->f64{
 let b=box4(&r["actualLargestInspectedRoleSourceCropReceipt"]["actualOriginalRoleCropBox"]);let size=b.map(area).unwrap_or(0.).sqrt();let motion=num(&r["actualRoleSourceGeometryCoverage"]["maximumActualProjectedRoleCenterDisplacementFromFirstSupportedSample"]).min(0.7);
 let label=&r["conditionalLeadingSourceRoleSemanticEvidence"];let distinct=label["actualRepeatedLeadingRankSeparationSupport"]==true;let support=label["actualRepeatTopRankOrTopThreeSupportCount"].as_u64().unwrap_or(0).min(4)as f64;let q=tokens(objective);let lexical=label["conditionalLeadingNativeSourceRoleLabel"].as_str().map(tokens).map_or(0,|t|t.intersection(&q).count());
 size*2.0+motion*1.1+support*0.15+if distinct{0.65}else{0.}+lexical as f64*1.4
}
pub(super) fn select(rows:&[Value],objective:&str,s:&Interaction)->Vec<Value>{
 let mut ranked=rows.iter().collect::<Vec<_>>();ranked.sort_by(|a,b|salience(b,objective).total_cmp(&salience(a,objective)));
 let mut chosen=Vec::<Value>::new();for row in ranked{
  let b=box4(&row["actualLargestInspectedRoleSourceCropReceipt"]["actualOriginalRoleCropBox"]);let pin=row["actualLargestInspectedRoleSourceCropReceipt"]["actualOriginalSourceRasterSha256"].as_str();
  if let(Some(b),Some(pin))=(b,pin){if chosen.iter().any(|r|r["actualLargestInspectedRoleSourceCropReceipt"]["actualOriginalSourceRasterSha256"]==pin&&box4(&r["actualLargestInspectedRoleSourceCropReceipt"]["actualOriginalRoleCropBox"]).is_some_and(|x|iou(b,x)>0.76)){continue;}}
  let mut copy=row.clone();copy["actualOtherObserverSameOriginalSourceRoleContext"]=json!(role_context_from_other_sources(row,s));copy["sourceRoleSalienceNotIdentityProbability"]=json!(salience(row,objective));chosen.push(copy);if chosen.len()>=6{break;}
 }chosen
}
pub(super) fn statements(rows:&[Value])->Vec<String>{
 let mut text=Vec::new();for row in rows.iter().take(4){
  let label=&row["conditionalLeadingSourceRoleSemanticEvidence"];let named=label["actualRepeatedLeadingRankSeparationSupport"]==true;let identity=label["conditionalLeadingNativeSourceRoleLabel"].as_str().unwrap_or("unidentified");let id=row["actualNativeSourceRoleId"].as_u64().unwrap_or(0);let source=row["actualLargestInspectedRoleSourceCropReceipt"]["actualOriginalRoleCropBox"].as_array().map(|b|b.iter().filter_map(Value::as_f64).collect::<Vec<_>>());
  let place=if let Some(b)=source.filter(|v|v.len()==4){let x=(b[0]+b[2])/2.;let y=(b[1]+b[3])/2.;format!("{} {}",if y<0.33{"upper"}else if y>0.67{"lower"}else{"middle"},if x<0.33{"left"}else if x>0.67{"right"}else{"central"})}else{"source region".to_owned()};
  let appearance=&row["actualRepresentativeOriginalRoleAppearanceReceipt"]["actualOriginalRectangularSourceAppearance"];let palette=appearance["actualOriginalSourceConditionalBasicColorDistribution"].as_array().into_iter().flatten().take(2).filter_map(|r|r["conditionalBasicPerceptualColorFamily"].as_str()).collect::<Vec<_>>().join(" and ");
  let coverage=&row["actualRoleSourceGeometryCoverage"];let count=coverage["actualSupportedRoleGeometrySampleCount"].as_u64().unwrap_or(0);let first=coverage["actualFirstSupportedRoleSourceOrdinal"].as_u64();let last=coverage["actualLastSupportedRoleSourceOrdinal"].as_u64();
  let corroborated=row["actualOtherObserverSameOriginalSourceRoleContext"].as_array().into_iter().flatten().find(|x|x["conditionalRoleAndWholeSourceLabel"]==identity).is_some();let desc=if named&&corroborated{format!("In the {place}, the local region and independently fitted whole-image context head both suggest ‘{identity}’ on the same original source. This remains a candidate identity.")}else if named{format!("In the {place}, a region has an uncorroborated local class candidate ‘{identity}’; its identity remains unresolved.")}else{format!("In the {place}, source role {id} remains semantically unidentified.")};
  let mut line=desc;if !palette.is_empty(){line.push_str(&format!(" Its actual sampled rectangle is predominantly {palette} in the original pixels."));}
  if let(Some(a),Some(b))=(first,last){if count>=2{line.push_str(&format!(" Actual projected role correspondence is supported in {count} samples spanning {a}–{b}."));if let Some(d)=coverage["actualProjectedRoleCenterChangeBetweenSupportedSamples"].as_array(){if d.len()==2{let(dx,dy)=(num(&d[0]),num(&d[1]));let movement=(dx*dx+dy*dy).sqrt();if movement>=0.05{line.push_str(&format!(" Its measured image-plane center shifts {}{}.",if dy.abs()>dx.abs(){if dy<0.{"upward"}else{"downward"}}else if dx<0.{"leftward"}else{"rightward"},if movement>=0.15{" substantially"}else{""}));}else{line.push_str(" Its measured projected center changes little across those supported samples.");}}}}}
  if coverage["actualOriginalSourceSampleCount"].as_u64().is_some_and(|n|n>count)&&count>0{line.push_str(" Unsupported later or intervening correspondence is unresolved, not proof the object disappeared.");}
  text.push(line);
 }text
}
