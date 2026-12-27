//! Project exact reviewed image target evidence into a local editable document.
//! The document still requires the owner-selected original raster and checks
//! its source pin before using any reviewed bounds or semantic candidates.
use super::*;
#[path="source_mask_scene_projection.rs"]mod source_mask_scene_projection;
use std::collections::BTreeMap;
fn rect(v:&Value)->Option<[f64;4]>{let a=v.as_array()?;if a.len()!=4{return None;}let b=[a[0].as_f64()?,a[1].as_f64()?,a[2].as_f64()?,a[3].as_f64()?];(b.iter().all(|n|n.is_finite()&&*n>=0.)&&b[0]<b[2]&&b[1]<b[3]).then_some(b)}
fn norm(b:[f64;4],w:f64,h:f64)->Option<[f64;4]>{if w<=0.||h<=0.||b[2]>w||b[3]>h{return None;}Some([b[0]/w,b[1]/h,b[2]/w,b[3]/h])}
fn exact(v:&Value,root:&str)->bool{v.as_str().is_some_and(|id|id==root||id.strip_prefix(root).is_some_and(|s|s.starts_with(':')))}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: visual edit evidence projection".into())}else{Ok(())}}

pub(super) fn project(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let images=s.evidence.original_image_facts().collect::<Vec<_>>();if images.is_empty(){return Ok(None);}
 if images.len()!=1{return Err("E_INPUT: choose one original reviewed image for the source-bound edit".into());}
 let(root,raw)=images[0];let scan=(raw.len()as u64).saturating_mul(8).saturating_add(32);
 if scan>grant["work"].as_u64().unwrap_or(10000){return Err("E_RESOURCE: reviewed visual edit witness scan".into());}
 let facts=raw.iter().filter(|f|!f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root&&matches!(f.epistemic,Epistemic::Observed|Epistemic::Hypothesis)).collect::<Vec<_>>();
 let mut regions=Vec::new();let mut pin=Value::Null;let mut dimensions=Value::Null;let mut source_type="";
 if let Some(digest)=root.strip_prefix("reviewed-image:").filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())){
  let mut ext=BTreeMap::new();let mut bounds=BTreeMap::<String,Value>::new();let mut texts=BTreeMap::<String,Value>::new();let mut supports=BTreeMap::<String,Value>::new();let mut labels=BTreeMap::<String,Value>::new();
  for f in &facts{check(c)?;if f.epistemic!=Epistemic::Observed{continue;}let a=&f.atom.arguments;
   if a.first().and_then(Value::as_str)==Some(root)&&matches!(f.atom.predicate.as_str(),"width"|"height"|"sample_width"|"sample_height"){if let Some(v)=a.get(1).and_then(Value::as_u64).filter(|v|*v>0){ext.insert(f.atom.predicate.as_str(),v);}continue;}
   let Some(id)=a.first().and_then(Value::as_str).filter(|v|exact(&json!(v),root)&&*v!=root)else{continue;};
   match f.atom.predicate.as_str(){
    "local_ocr_candidate_bounds"=>if a.len()>=5{if rect(&json!(&a[1..5])).is_some(){bounds.insert(id.into(),json!({"bounds":&a[1..5],"fact":f.id}));}},
    "local_ocr_candidate_text"=>if let Some(t)=a.get(1).and_then(Value::as_str).filter(|t|!t.trim().is_empty()&&t.len()<=256){texts.insert(id.into(),json!({"text":t,"fact":f.id}));},
    "local_ocr_candidate_support"=>if a.len()>=3{supports.insert(id.into(),json!({"admitted":a[1],"total":a[2],"fact":f.id}));},
    "region_label"=>if let Some(t)=a.get(1).and_then(Value::as_str){labels.insert(id.into(),json!({"text":t,"fact":f.id}));},_=>{}
   }
  }
  let (Some(ow),Some(oh),Some(w),Some(h))=(ext.get("width"),ext.get("height"),ext.get("sample_width"),ext.get("sample_height"))else{return Err("E_EVIDENCE: reviewed image size witnesses are unavailable".into());};
  pin=json!({"sha256":digest,"algorithm":"sha256-big-endian-width-height-then-rgb","sourceRasterResolution":[w,h]});dimensions=json!([ow,oh]);source_type="reviewed-image";
  for f in &facts{check(c)?;if f.epistemic!=Epistemic::Observed||f.atom.predicate!="sample_connected_color_region"{continue;}let a=&f.atom.arguments;if a.len()!=9||a[0]!=root{continue;}
   let (Some(seed),Some(count),Some(x0),Some(y0),Some(x1),Some(y1),Some(perimeter),Some(color))=(a[1].as_u64(),a[2].as_u64(),a[3].as_u64(),a[4].as_u64(),a[5].as_u64(),a[6].as_u64(),a[7].as_u64(),a[8].as_str())else{continue;};
   if x0>x1||y0>y1||x1>=*w||y1>=*h||seed>=w.saturating_mul(*h)||count==0||color.len()!=7{continue;}
   let id=format!("{root}:visual-edit-region:{seed}");let label=labels.iter().find(|(k,_)|k.ends_with(&format!(":{seed}"))).map(|(_,v)|v["text"].as_str().unwrap_or("")).unwrap_or("");
   let b=[x0 as f64/ *w as f64,y0 as f64/ *h as f64,(x1+1)as f64/ *w as f64,(y1+1)as f64/ *h as f64];
   regions.push(json!({"id":id,"kind":"observed-connected-color-region","sourceRoot":root,"normalizedBounds":b,"originalLabels":if label.is_empty(){json!([])}else{json!([label])},"color":color,"sampleSeedIndex":seed,"samplePixelCount":count,"samplePerimeter":perimeter,"sampleInclusiveBounds":[x0,y0,x1,y1],"sourceFactIds":[f.id],"objectIdentityEstablished":false}));
  }
  for(id,t)in texts{let(Some(b),Some(sp))=(bounds.get(&id),supports.get(&id))else{continue;};let text_fact=t["fact"].clone();let Some(t)=t["text"].as_str()else{continue;};if t.contains('�')||sp["admitted"].as_u64().is_none_or(|v|v==0||Some(v)!=sp["total"].as_u64()){continue;}
   let Some(n)=rect(&b["bounds"]).and_then(|b|norm(b,*w as f64,*h as f64))else{continue;};regions.push(json!({"id":id,"kind":"fully-admitted-source-ocr-bounds","sourceRoot":root,"normalizedBounds":n,"originalLabels":[t],"sourceFactIds":[text_fact,b["fact"],sp["fact"]],"objectIdentityEstablished":false}));
  }
  for f in &facts{if f.epistemic!=Epistemic::Hypothesis||f.atom.predicate!="image_consistent_scene_graph_hypothesis"||f.atom.arguments.first().and_then(Value::as_str)!=Some(root){continue;}
   let Some(g)=f.atom.arguments.get(1)else{continue;};if g["exactGlobalDiscreteAssignment"]!=true{continue;}for n in g["nodes"].as_array().into_iter().flatten(){let Some(i)=n["regionId"].as_u64()else{continue;};let Some(b)=rect(&n["box"]).and_then(|b|norm(b,1.,1.))else{continue;};let Some(label)=n["label"].as_str().filter(|t|!t.is_empty()&&t.len()<=180)else{continue;};
    regions.push(json!({"id":format!("{root}:scene-region:{i}"),"kind":"conditional-scene-region","sourceRoot":root,"normalizedBounds":b,"originalLabels":[label],"conditionalAlternatives":n["classAlternatives"].as_array().into_iter().flatten().take(3).filter_map(|a|a["label"].as_str()).collect::<Vec<_>>(),"sourceFactIds":[f.id],"objectIdentityEstablished":false}));
   }
  }
 }else{
  // Owned learned concept and source-memory projections retain original RGB
  // raster pins, unlike the Android sampled-frame dimension-bound hash.
  for f in &facts{check(c)?;if f.epistemic!=Epistemic::Hypothesis||f.atom.arguments.first().and_then(Value::as_str)!=Some(root){continue;}let Some(body)=f.atom.arguments.get(1)else{continue;};
   if f.atom.predicate=="image_open_visual_concept_ranking"&&body["physicalIdentityEstablished"]==false{
    let Some(d)=body["actualOriginalRasterSha256"].as_str()else{continue;};pin=json!({"sha256":d,"algorithm":"sha256-rgb","sourceRasterResolution":Value::Null});source_type="reviewed-open-concept";
    for(i,r)in body["currentSourceRegionHypotheses"].as_array().into_iter().flatten().enumerate(){let Some(b)=rect(&r["sourceBox"]).and_then(|b|norm(b,1.,1.))else{continue;};let rank=&r["openConceptRanking"];let Some(t)=rank["leadingSourceConceptLabelHypothesis"].as_str()else{continue;};regions.push(json!({"id":format!("{root}:open-concept-region:{i}"),"kind":"conditional-learned-concept-region","sourceRoot":root,"normalizedBounds":b,"originalLabels":[t],"qualifiedConditionalLabel":rank["fitOnlyAcceptanceAndSeparationSatisfied"],"actualOriginalCropSha256":r["actualCurrentOriginalCropSha256"],"sourceModelDigest":body["sourceModelDigest"],"sourceFactIds":[f.id],"objectIdentityEstablished":false}));}
   }else if matches!(f.atom.predicate.as_str(),"image_native_visual_source_memory"|"image_native_visual_memory_analogy"){
    let current=if f.atom.predicate=="image_native_visual_memory_analogy"{&body["currentSourceEvidence"]}else{body};if current["sourcePerceptualMemoryNotVerifiedIdentity"]!=true{continue;}let Some(d)=current["originalRasterSha256"].as_str()else{continue;};pin=json!({"sha256":d,"algorithm":"sha256-rgb","sourceRasterResolution":current["originalExtent"]});dimensions=current["originalExtent"].clone();source_type="reviewed-current-source-memory";
    for r in current["sourceRegionReceipts"].as_array().into_iter().flatten(){let Some(i)=r["regionId"].as_u64()else{continue;};let Some(b)=rect(&r["normalizedBox"]).and_then(|b|norm(b,1.,1.))else{continue;};regions.push(json!({"id":format!("{root}:actual-current-source:region:{i}"),"kind":"conditional-source-memory-region","sourceRoot":root,"normalizedBounds":b,"originalLabels":r["openSourceContextPhraseHypotheses"].as_array().into_iter().flatten().take(3).filter_map(|v|v["phraseHypothesis"].as_str()).collect::<Vec<_>>(),"actualOriginalCropSha256":r["actualOriginalCropSha256"],"nativeFeatureSha256":r["nativeFeatureSha256"],"sourceFactIds":[f.id],"objectIdentityEstablished":false}));}
   }
  }
 }
 if pin.is_null(){return Err("E_EVIDENCE: the selected original visual source is not an editable raster with a verifiable source pin".into());}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let candidate_budget=memory/2048;if regions.len()as u64>candidate_budget{return Ok(Some(json!({"schema":"asterion.control.reviewed-image-edit-source/1","sourceRoot":root,"sourceType":source_type,"originalDimensions":dimensions,"rasterPin":pin,"candidateRegions":[],"actualPendingOriginalRegionCandidateCount":regions.len(),"actualCurrentSourceRegionCapacity":candidate_budget,"actualSourceRegionGraphResourceContinuationRequired":true,"sourceScanWork":scan,"newImageRead":false,"originalSourceModified":false,"externalEffectsAuthorized":false,"targetIdentityEstablished":false})));}let source_scene=source_mask_scene_projection::project(s,root,&pin,&regions,&facts,grant,c)?;let scene_work=(source_scene["actualAdmittedSourceOccurrences"].as_array().map_or(0,Vec::len)+source_scene["actualAdmittedSourceRelations"].as_array().map_or(0,Vec::len))as u64*8;
 Ok(Some(json!({"schema":"asterion.control.reviewed-image-edit-source/1","sourceRoot":root,"sourceType":source_type,"originalDimensions":dimensions,"rasterPin":pin,"candidateRegions":regions,"actualNativeEditableSourceRasterScene":source_scene,"actualCurrentSourceRegionCapacity":candidate_budget,"sourceScanWork":scan.saturating_add(scene_work),"newImageRead":false,"originalSourceModified":false,"externalEffectsAuthorized":false,"targetIdentityEstablished":false})))
}
