//! Native source-linked visual design projection. It uses only current admitted
//! image/document facts; projected nodes are candidate visual components, not
//! newly asserted world entities. No raw image access or reconstruction.
use super::*;
use std::collections::{BTreeMap,BTreeSet};

fn rect(v:&Value)->Option<[f64;4]>{let a=v.as_array()?;if a.len()!=4{return None;}let b=[a[0].as_f64()?,a[1].as_f64()?,a[2].as_f64()?,a[3].as_f64()?];(b.iter().all(|n|n.is_finite()&&*n>=0.)&&b[0]<b[2]&&b[1]<b[3]).then_some(b)}
fn norm(b:[f64;4],w:f64,h:f64)->Option<[f64;4]>{if w<=0.||h<=0.||b[2]>w+0.001||b[3]>h+0.001{return None;}Some([b[0]/w,b[1]/h,b[2]/w,b[3]/h])}
fn identifier(root:&str,id:&str)->bool{id.strip_prefix(root).is_some_and(|s|s.starts_with(':'))}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: reviewed visual design projection".into())}else{Ok(())}}
fn source_node(id:&str,root:&str,group:&str,b:[f64;4],labels:Value,kind:&str,ids:Value,witness:Value)->Value{
 json!({"id":id,"sourceRoot":root,"sourceGroup":group,"normalizedSourceBounds":b,
  "originalLabels":labels,"componentKind":kind,"sourceFactIds":ids,"originalWitness":witness,
  "realWorldEntityEstablished":false})
}
fn edge(a:&str,b:&str,root:&str,directed:bool,label:&str,kind:&str,fact:&str,original:Value)->Value{
 json!({"from":a,"to":b,"sourceRoot":root,"conditionalDirection":directed,"originalRelationLabel":label,
  "relationKind":kind,"sourceFactIds":[fact],"originalWitness":original,"semanticDependencyEstablished":false})
}
fn words(v:&str)->Vec<String>{v.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_owned).collect()}
fn page_selector(query:&[String])->Option<u64>{query.windows(2).find_map(|p|if p[0]=="page"{p[1].parse().ok()}else{None})}


// Bind goal-relevant semantic source observations to editable components by
// actual source identity or a same-raster localized measurement, never label
// similarity alone. A source component must remain represented even if it is
// not foregrounded for the requested explanation.
fn iou(a:[f64;4],b:[f64;4])->f64{
 let o=(a[2].min(b[2])-a[0].max(b[0])).max(0.)*(a[3].min(b[3])-a[1].max(b[1])).max(0.);
 let u=(a[2]-a[0])*(a[3]-a[1])+(b[2]-b[0])*(b[3]-b[1])-o;
 if u>0.{o/u}else{0.}
}
fn bind_geometry(component:&Value,graph:&Value)->Option<Value>{
 if component["sourceRoot"]!=graph["source"]{return None;}
 let shared=component["sourceFactIds"].as_array().into_iter().flatten().filter(|id|graph["witnesses"].as_array().is_some_and(|v|v.contains(id))).cloned().collect::<Vec<_>>();
 if component["id"]==graph["id"]&&!shared.is_empty(){return Some(json!({"kind":"exact-source-node-and-fact-identity","sharedFactIds":shared}));}
 let w=&component["originalWitness"];
 let raster=w["actualOriginalRasterSha256"].as_str().or_else(||w["originalRasterSha256"].as_str())?;
 let a=rect(&component["normalizedSourceBounds"])?;
 for m in graph["measurements"].as_array().into_iter().flatten(){
  if m["kind"]!="source-relative-image-region-box"||m["actualOriginalRasterSha256"]!=raster{continue;}
  let Some(b)=rect(&m["normalizedBounds"])else{continue;};
  let overlap=iou(a,b);
  if overlap>=0.78{return Some(json!({"kind":"same-original-raster-localized-source-binding","actualOriginalRasterSha256":raster,"componentSourceBounds":a,"independentSourceBoxWitness":m,"originalRegionOverlap":overlap,"sharedFactIds":shared,"conditionalSemanticCorrespondence":true}));}
 }
 None
}
fn semantic_design_basis(s:&Interaction,nodes:&[Value],edges:&[Value],grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let Some(graph)=super::visual_context_graph::goal_evidence(s,&s.text,grant,c)?else{return Ok(Value::Null);};
 let mut direct=vec![]; let mut candidate_map=BTreeMap::<String,Vec<(String,f64)>>::new();
 for row in graph["candidateVisualGoalGroundings"].as_array().into_iter().flatten(){check(c)?;let g=&row["sourceNode"];let Some(gid)=g["id"].as_str()else{continue;};
  let exact=row["exactObjectiveTermMatchScore"].as_u64().unwrap_or(0);
  let lexical=row["conditionalLexicalRelationMatches"].as_array().map(Vec::len).unwrap_or(0);
  let dense=row["separateOwnedVisualLanguageAlignment"].as_f64().filter(|v|v.is_finite()&&*v>0.10);
  if exact==0&&lexical==0&&dense.is_none(){continue;}
  let mut matches=vec![];
  for n in nodes{if let Some(proof)=bind_geometry(n,g){let Some(id)=n["id"].as_str()else{continue;};let quality=if proof["kind"]=="exact-source-node-and-fact-identity"{1.0}else{proof["originalRegionOverlap"].as_f64().unwrap_or(0.)};matches.push((id.to_owned(),quality,proof));}}
  matches.sort_by(|a,b|b.1.total_cmp(&a.1));
  let Some(best)=matches.first()else{continue;};
  let unique=matches.get(1).is_none_or(|v|best.1-v.1>=0.08);
  if !unique{direct.push(json!({"goalSourceNode":gid,"competingSourceComponentIds":matches.iter().take(4).map(|v|&v.0).collect::<Vec<_>>(),"sourceBindingQualified":false,"actualGoalSourceEvidence":row}));continue;}
  let score=(if exact>0{0.52+(exact.min(4)as f64)*0.07}else if lexical>0{0.39+(lexical.min(3)as f64)*0.06}else{0.22+dense.unwrap_or(0.).clamp(0.,1.)*0.25})*best.1;
  candidate_map.entry(best.0.clone()).or_default().push((gid.to_owned(),score));
  direct.push(json!({"sourceComponentId":best.0,"goalSourceNode":gid,"sourceBindingQualified":true,"actualOriginalSourceBinding":best.2,"actualGoalSourceEvidence":{"exactOriginalObjectiveTerms":row["exactObjectiveTermMatches"],"conditionalLexicalTerms":row["conditionalLexicalRelationMatches"],"conditionalOwnedLanguageAlignment":dense,"sourceDerivedLanguage":row["sourceDerivedLanguage"],"actualOriginalSourceWitnessIds":g["witnesses"]},"conditionalDesignRelevance":score,"sourceSemanticTruthEstablished":false}));
 }
 let mut hierarchy=Vec::new();
 for n in nodes{check(c)?;let id=n["id"].as_str().unwrap_or_default();
  let primary=candidate_map.get(id).into_iter().flatten().map(|v|v.1).fold(0.,f64::max);
  let mut context=vec![];
  for e in edges.iter().filter(|e|e["from"]==id||e["to"]==id){let peer=if e["from"]==id{e["to"].as_str()}else{e["from"].as_str()};let Some(peer)=peer else{continue;};
   let weight=candidate_map.get(peer).into_iter().flatten().map(|v|v.1).fold(0.,f64::max);
   if weight>0.{context.push(json!({"associatedSourceComponent":peer,"conditionalRelatedGoalRelevance":weight*0.56,"originalRelationWitness":e,"verifiedMeaningDependencyEstablished":false}));}
  }
  let related=context.iter().filter_map(|v|v["conditionalRelatedGoalRelevance"].as_f64()).fold(0.,f64::max);
  hierarchy.push(json!({"sourceComponentId":id,"directGoalRelevance":primary,"conditionalContextRelevance":related,"goalRelevance":primary.max(related),"contextualGoalRelationWitnesses":context,"allSourceContentMustRemainRepresented":true}));
 }
 Ok(json!({"schema":"asterion.control.source-bound-visual-design-meaning/1","originalDesignObjective":s.text,"goalSourceBindings":direct,"sourceComponentHierarchy":hierarchy,"unresolvedOriginalObjectiveTerms":graph["unresolvedObjectiveTerms"],"originalEvidenceQuestions":graph["independentOpenEvidenceQuestions"],"conditionalSourceMeaningNotVerifiedIdentity":true,"sourceTruthOrObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false}))
}
pub(super) fn source(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Option<(String,Value)>,String>{
 let q=words(&s.text);let has=|ws:&[&str]|q.iter().any(|w|ws.contains(&w.as_str()));
 let create=q.iter().take(3).any(|w|matches!(w.as_str(),"make"|"design"|"redesign"|"create"|"compose"|"recompose"|"draw"|"format"|"visualize"|"visualise"|"illustrate"));
 if !create||!has(&["visual","diagram","poster","layout","redesign","composition","editorial","infographic","illustration","map","interface","prototype","screen","screens","artwork","metaphor","storyboard","storyboards","narrative","sequence"])||
  !has(&["reviewed","selected","original","source","image","images","screenshot","diagram","document","scene","photo","picture"])||has(&["chart","bars","traces","trajectories"]){return Ok(None);}
 if !(has(&["reviewed","selected","original","source","this","these","my"])&&has(&["image","images","screenshot","diagram","document","scene","photo","picture","layout"])){return Ok(None);}
 // An explicit request to choose named original PNGs belongs to the source
 // selection route, not to whichever review happens to be retained.
 let literal=s.text.to_lowercase();if ["using my original images ","using the selected images ","using my selected images ","using original images named ","using my images named "].iter().any(|m|literal.contains(m)){return Ok(None);}
 let originals=s.evidence.original_image_facts().collect::<Vec<_>>();if originals.is_empty(){return Ok(None);}
 if originals.len()>3||originals.len()>1&&!has(&["images","sources","documents","diagrams","combine","compare","both","all"]){return Err("E_INPUT: choose one reviewed visual source, or explicitly request a combined design".into());}
 let mut nodes=Vec::<Value>::new();let mut edges=Vec::<Value>::new();let mut unresolved=Vec::<Value>::new();let mut roots=Vec::<String>::new();let mut scan=0u64;let mut groups=Vec::<Value>::new();
 let selected_page=page_selector(&q);let want_scene=has(&["scene","objects","photo","photograph","picture","spatial"])||has(&["relationships","relations","diagram"]);
 for(root,facts)in originals{
  check(c)?;scan=scan.saturating_add(facts.len()as u64*8+32);if scan>grant["work"].as_u64().unwrap_or(10000){return Err("E_RESOURCE: original visual design witness scan exceeds admitted work".into());}
  let facts=facts.iter().filter(|f|!f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root&&matches!(f.epistemic,Epistemic::Observed|Epistemic::Hypothesis)).collect::<Vec<_>>();
  let mut used=false;roots.push(root.to_owned());
  // Original document connector topology has measured raster paths and
  // separately recorded text-layer geometry. Its direction is still a hypothesis.
  for f in &facts{if f.epistemic!=Epistemic::Hypothesis||f.atom.predicate!="image_original_document_diagram_topology"||f.atom.arguments.first().and_then(Value::as_str)!=Some(root){continue;}
   let Some(body)=f.atom.arguments.get(1)else{continue;};if body["schema"]!="asterion.control.original-document-diagram-topology/1"||body["physicalOrSemanticGraphTruthEstablished"]!=false||body["documentInstructionOrExecutionAuthority"]!=false{continue;}
   for page in body["actualPages"].as_array().into_iter().flatten(){check(c)?;let Some(p)=page["page"].as_u64()else{continue;};if selected_page.is_some_and(|wanted|wanted!=p){continue;}
    let group=format!("{root}:page:{p}");let w=page["originalExtent"][0].as_f64().unwrap_or(0.);let h=page["originalExtent"][1].as_f64().unwrap_or(0.);let mut ids=BTreeMap::new();
    for n in page["sourceFramedNodeCandidates"].as_array().into_iter().flatten(){
     let Some(i)=n["nodeId"].as_u64()else{continue;};let Some(b)=rect(&n["originalPixelBounds"]).and_then(|b|norm(b,w,h))else{continue;};
     let id=format!("{group}:diagram-box:{i}");let mut labels=Vec::new();
     for label in n["sourceTextLayerLabels"].as_array().into_iter().flatten(){
      if let Some(t)=label["exactText"].as_str().filter(|t|!t.trim().is_empty()&&t.len()<=1024){labels.push(json!({"text":t,"epistemic":"original-document-text-geometry","originalTextLineIndex":label["originalTextLineIndex"],"originalPixelBounds":label["originalPixelBounds"]}));}
     }
     let witness=json!({"originalPage":p,"originalRasterSha256":page["originalRasterSha256"],"originalTextGeometrySha256":page["originalTextGeometrySha256"],"originalPixelBounds":n["originalPixelBounds"],"rasterFrameStrokeIds":n["rasterFrameStrokeIds"],"diagramBoxOrTableCellUnverified":true});
     nodes.push(source_node(&id,root,&group,b,json!(labels),"framed-source-region",json!([f.id]),witness));ids.insert(i,id);
    }
    for e in page["sourceConnectionHypotheses"].as_array().into_iter().flatten(){
     let Some(pair)=e["candidateNodeIds"].as_array().filter(|p|p.len()==2)else{continue;};let(Some(a),Some(b))=(pair[0].as_u64().and_then(|v|ids.get(&v)),pair[1].as_u64().and_then(|v|ids.get(&v)))else{continue;};
     if e["semanticDependencyOrCausalityEstablished"]!=false||e["directionConditionalOnObservedArrowShape"]!=true{continue;}
     let directed=e["candidateFrom"].as_u64().is_some()&&e["candidateTo"].as_u64().is_some();
     let(from,to)=if directed{let (Some(x),Some(y))=(e["candidateFrom"].as_u64().and_then(|v|ids.get(&v)),e["candidateTo"].as_u64().and_then(|v|ids.get(&v)))else{continue;};(x,y)}else{(a,b)};
     let original=json!({"originalPage":p,"candidateNodeIds":pair,"sourceStrokeIds":e["originalStrokeWitnesses"].as_array().into_iter().flatten().map(|v|v["strokeId"].clone()).collect::<Vec<_>>(),"terminal0ArrowShapeWitness":e["terminal0ArrowShapeWitness"],"terminal1ArrowShapeWitness":e["terminal1ArrowShapeWitness"]});
     edges.push(edge(from,to,root,directed,if directed{"Possible arrow"}else{"Direction unresolved"},"source-stroke-connection-hypothesis",&f.id,original));
    }
    for n in page["ambiguousConnectionNetworks"].as_array().into_iter().flatten(){
     unresolved.push(json!({"sourceRoot":root,"sourceFactId":f.id,"originalPage":p,"competingTerminalNodeIds":n["competingTerminalNodeIds"],"reason":n["reason"],"sourceStrokeIds":n["originalStrokeWitnesses"].as_array().into_iter().flatten().map(|v|v["strokeId"].clone()).collect::<Vec<_>>()}));
    }
    if !ids.is_empty(){groups.push(json!({"id":group,"sourceRoot":root,"sourcePage":p,"kind":"document-page","originalExtent":[w,h]}));used=true;}
   }
  }
  if used{continue;}
  // Current source-memory regions can supply exact observed geometry alongside
  // conditional learned language hypotheses. Prior-memory analogies are not
  // imported as observed current regions.
  for f in &facts{if f.epistemic!=Epistemic::Hypothesis||!matches!(f.atom.predicate.as_str(),"image_native_visual_source_memory"|"image_native_visual_memory_analogy")||f.atom.arguments.first().and_then(Value::as_str)!=Some(root){continue;}
   let Some(body)=f.atom.arguments.get(1)else{continue;};let current=if f.atom.predicate=="image_native_visual_memory_analogy"{&body["currentSourceEvidence"]}else{body};
   if current["schema"]!="asterion.control.source-visual-memory-evidence/1"||current["sourcePerceptualMemoryNotVerifiedIdentity"]!=true||current["externalModel"]!=false{continue;}
   let group=format!("{root}:actual-current-source");let mut count=0;
   for region in current["sourceRegionReceipts"].as_array().into_iter().flatten(){let Some(i)=region["regionId"].as_u64()else{continue;};let Some(b)=rect(&region["normalizedBox"]).and_then(|b|norm(b,1.,1.))else{continue;};
    let id=format!("{group}:region:{i}");let labels=region["openSourceContextPhraseHypotheses"].as_array().into_iter().flatten().take(3).filter_map(|v|v["phraseHypothesis"].as_str().filter(|v|!v.is_empty()&&v.len()<=256).map(|t|json!({"text":t,"epistemic":"conditional-class-hypothesis","sourceContextAnalogyNotObservation":true}))).collect::<Vec<_>>();
    let witness=json!({"actualOriginalRasterSha256":current["originalRasterSha256"],"actualOriginalCropSha256":region["actualOriginalCropSha256"],"nativeFeatureSha256":region["nativeFeatureSha256"],"sourceMemoryDigest":current["sourceMemoryDigest"],"actualCurrentNormalizedBox":region["normalizedBox"],"sourcePerceptualMemoryNotVerifiedIdentity":true});
    nodes.push(source_node(&id,root,&group,b,json!(labels),"conditional-source-memory-region",json!([f.id]),witness));count+=1;
   }
   if count>0{groups.push(json!({"id":group,"sourceRoot":root,"kind":"actual-current-source-memory","originalExtent":current["originalExtent"],"sourceMemoryDigest":current["sourceMemoryDigest"]}));used=true;}
  }
  if used{continue;}
  // New independently learned open visual concepts map exact original crop
  // and fit-exemplar witness pins into the same reusable design component
  // graph. A fit-supported label still remains a conditional concept reading.
  for f in &facts{if f.epistemic!=Epistemic::Hypothesis||f.atom.predicate!="image_open_visual_concept_ranking"||f.atom.arguments.first().and_then(Value::as_str)!=Some(root){continue;}
   let Some(body)=f.atom.arguments.get(1)else{continue;};if body["schema"]!="asterion.control.native-open-concept-source-ranking/1"||body["physicalIdentityEstablished"]!=false||body["externalModel"]!=false{continue;}
   let group=format!("{root}:learned-concept-design");let mut count=0;
   for(i,r)in body["currentSourceRegionHypotheses"].as_array().into_iter().flatten().enumerate(){check(c)?;let Some(b)=rect(&r["sourceBox"]).and_then(|b|norm(b,1.,1.))else{continue;};let rank=&r["openConceptRanking"];
    let Some(top)=rank["sourceConceptAlternatives"].as_array().and_then(|v|v.first())else{continue;};let Some(label)=top["sourceSuppliedConceptLabel"].as_str().filter(|v|!v.is_empty()&&v.len()<=128)else{continue;};
    let id=format!("{root}:open-concept-region:{i}");let qualified=rank["fitOnlyAcceptanceAndSeparationSatisfied"]==true;
    let labels=json!([{"text":label,"epistemic":"conditional-class-hypothesis","alternatives":rank["sourceConceptAlternatives"].as_array().into_iter().flatten().take(5).filter_map(|a|a["sourceSuppliedConceptLabel"].as_str()).collect::<Vec<_>>(),"fitOnlyAcceptanceAndSeparationSatisfied":qualified}]);
    let witness=json!({"actualOriginalRasterSha256":body["actualOriginalRasterSha256"],"actualCurrentOriginalCropSha256":r["actualCurrentOriginalCropSha256"],"sourceOpenConceptModelDigest":body["sourceModelDigest"],"sourceConceptAlternatives":rank["sourceConceptAlternatives"],"fitOnlyAcceptanceAndSeparationSatisfied":qualified,"physicalIdentityEstablished":false});
    nodes.push(source_node(&id,root,&group,b,labels,"conditional-learned-concept-region",json!([f.id]),witness));count+=1;
    if !qualified{unresolved.push(json!({"sourceRoot":root,"sourceRegion":id,"sourceFactIds":[f.id],"reason":"Original crop did not establish a fit-supported unique learned concept reading"}));}
   }
   if count>0{groups.push(json!({"id":group,"sourceRoot":root,"kind":"learned-concept-ranking","originalExtent":[1,1],"sourceModelDigest":body["sourceModelDigest"]}));used=true;}
  }
  if used{continue;}
  // Existing jointly consistent image-scene hypotheses may supply spatial
  // component anchors. Labels and relations are visibly conditional.
  if want_scene{for f in &facts{if f.epistemic!=Epistemic::Hypothesis||f.atom.predicate!="image_consistent_scene_graph_hypothesis"||f.atom.arguments.first().and_then(Value::as_str)!=Some(root){continue;}
   let Some(g)=f.atom.arguments.get(1)else{continue;};if g["exactGlobalDiscreteAssignment"]!=true{continue;}
   let group=format!("{root}:scene-design");let mut ids=BTreeMap::new();
   for n in g["nodes"].as_array().into_iter().flatten(){let Some(i)=n["regionId"].as_u64()else{continue;};let Some(b)=rect(&n["box"]).and_then(|b|norm(b,1.,1.))else{continue;};let Some(label)=n["label"].as_str().filter(|v|!v.is_empty()&&v.len()<=180)else{continue;};
    let id=format!("{root}:scene-region:{i}");let labels=json!([{"text":label,"epistemic":"conditional-class-hypothesis","alternatives":n["classAlternatives"].as_array().into_iter().flatten().take(3).filter_map(|a|a["label"].as_str()).collect::<Vec<_>>()}]);
    nodes.push(source_node(&id,root,&group,b,labels,"conditional-scene-region",json!([f.id]),json!({"regionId":i,"originalBox":n["box"],"rawCropSha256":n["rawCropSha256"],"objectExistenceEstablished":false})));ids.insert(i,id);
   }
   for e in g["edges"].as_array().into_iter().flatten(){let(Some(a),Some(b),Some(label))=(e["subjectRegion"].as_u64().and_then(|v|ids.get(&v)),e["objectRegion"].as_u64().and_then(|v|ids.get(&v)),e["relation"].as_str())else{continue;};
    if e["relationshipExistsEstablished"]!=false{continue;}edges.push(edge(a,b,root,true,label,"conditional-scene-relation",&f.id,json!({"subjectRegion":e["subjectRegion"],"objectRegion":e["objectRegion"],"conditionalRelativeLogScore":e["conditionalRelativeLogScore"],"relationshipExistsEstablished":false})));
   }
   if !ids.is_empty(){groups.push(json!({"id":group,"sourceRoot":root,"kind":"image-scene","originalExtent":[1,1]}));used=true;}
  }}
  // Fully admitted OCR lines form additional original text components; partial
  // OCR is recorded as unresolved and never supplied as display copy.
  let mut boxes=BTreeMap::<String,([f64;4],String)>::new();let mut text=BTreeMap::<String,(String,String)>::new();let mut support=BTreeMap::<String,(u64,u64,String)>::new();
  for f in &facts{if f.epistemic!=Epistemic::Observed{continue;}let a=&f.atom.arguments;let Some(id)=a.first().and_then(Value::as_str).filter(|v|identifier(root,v))else{continue;};
   match f.atom.predicate.as_str(){
    "local_ocr_candidate_bounds"=>if a.len()>=5{if let Some(b)=rect(&json!(&a[1..5])){boxes.insert(id.into(),(b,f.id.clone()));}},
    "local_ocr_candidate_text"=>if let Some(v)=a.get(1).and_then(Value::as_str).filter(|v|!v.trim().is_empty()&&v.len()<=1024){text.insert(id.into(),(v.into(),f.id.clone()));},
    "local_ocr_candidate_support"=>if let(Some(n),Some(m))=(a.get(1).and_then(Value::as_u64),a.get(2).and_then(Value::as_u64)){support.insert(id.into(),(n,m,f.id.clone()));},_=>{}
   }
  }
  let w=boxes.values().map(|v|v.0[2]).fold(0.,f64::max);let h=boxes.values().map(|v|v.0[3]).fold(0.,f64::max);let group=format!("{root}:ocr-design");let mut count=0;
  for(id,(t,tf))in text{let (Some((b,bf)),Some((a,total,sf)))=(boxes.get(&id),support.get(&id))else{continue;};let Some(bounds)=norm(*b,w,h)else{continue;};
   if *a==0||a!=total||t.contains('�'){unresolved.push(json!({"sourceRoot":root,"sourceRegion":id,"sourceFactIds":[tf,bf,sf],"admitted":a,"total":total,"reason":"Incomplete OCR; not used as original display text"}));continue;}
   nodes.push(source_node(&id,root,&group,bounds,json!([{"text":t,"epistemic":"fully-admitted-local-ocr"}]),"admitted-text-line",json!([tf,bf,sf]),json!({"originalPixelBounds":b,"extentBasis":"observed OCR bounding union, not the original image boundary","admittedGlyphs":a,"totalGlyphs":total})));count+=1;
  }
  if count>0{groups.push(json!({"id":group,"sourceRoot":root,"kind":"image-text","originalExtent":[w,h],"extentBasis":"observed OCR bounding union"}));used=true;}
  if !used{unresolved.push(json!({"sourceRoot":root,"reason":"No usable selected-page, text or scene component was established from this source"}));}
 }
 if nodes.is_empty(){return Err("E_EVIDENCE: selected visual sources contain no usable admitted text or candidate scene/diagram components".into());}
 if nodes.len()>48||edges.len()>120||groups.len()>12||unresolved.len()>256{return Err("E_RESOURCE: choose a narrower visual source/page for a bounded editable design".into());}
 let ids=nodes.iter().filter_map(|n|n["id"].as_str()).collect::<BTreeSet<_>>();if ids.len()!=nodes.len(){return Err("E_EVIDENCE: duplicate visual component identity".into());}
 scan=scan.saturating_add((nodes.len()as u64+edges.len()as u64)*32);
 if scan>grant["work"].as_u64().unwrap_or(10000){return Err("E_RESOURCE: reviewed visual component projection work".into());}
 let semantic_basis=semantic_design_basis(s,&nodes,&edges,grant,c)?;
 let title=s.text.split('"').nth(1).filter(|v|!v.trim().is_empty()&&v.len()<=180).unwrap_or("Reviewed visual redesign");
 Ok(Some((s.text.clone(),json!({"kind":"reviewed-visual-design","title":title,"sourceRoots":roots,"sourceGroups":groups,"sourceNodes":nodes,"sourceRelations":edges,"unresolvedSourceElements":unresolved,
  "sourceScanWork":scan,"sourceBoundDesignMeaning":semantic_basis,"newImageRead":false,"pixelReconstructionAuthorized":false,"worldTruthEstablished":false,"originalEvidenceModified":false,"externalEffectsAuthorized":false}))))
}
