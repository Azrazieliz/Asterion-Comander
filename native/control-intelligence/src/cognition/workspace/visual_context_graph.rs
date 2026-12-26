//! Unified, source-qualified visual evidence graph. Different actual visual
//! observers contribute facts to the same graph rather than requiring a
//! dedicated dialogue template for every structure. Exact text matches across
//! images are correspondence candidates, never asserts of entity identity.
use super::*;
use super::super::vision_table::{self,Cell};
use std::collections::{VecDeque,BTreeMap,BTreeSet};
#[derive(Clone,Serialize)]
struct Label{value:String,witness:String,kind:String,lexical_evidence:Option<Value>}
#[derive(Clone,Serialize)]
struct Node{id:String,source:String,kind:String,labels:Vec<Label>,witnesses:BTreeSet<String>}
#[derive(Clone,Serialize)]
struct Link{from:String,to:String,relation:String,witnesses:Vec<String>,kind:String}
struct Graph{nodes:BTreeMap<String,Node>,links:Vec<Link>,source_roots:BTreeSet<String>,fact_count:usize}
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: visual evidence graph".into())}else{Ok(())}}
fn token(s:&str)->Vec<String>{s.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|x|!x.is_empty()).map(str::to_owned).collect()}
fn norm_objective(v:&str)->String{token(v).join(" ")}
fn meaningful(p:&str)->bool{(p.starts_with("image_")||p.starts_with("local_ocr_")||p.starts_with("local_visual_")||p.starts_with("recording_")||p.starts_with("preview_"))&&!["model_revision","synthetic_evaluation","resource_admitted","proposal_profile","network_score","source_sha","source_extent","calibration"].iter().any(|v|p.contains(v))}
fn category(id:&str,root:&str)->String{if id==root{return if root.starts_with("reviewed-recording:")||root.starts_with("reviewed-scene-continuity:"){"recording".into()}else if root.starts_with("reviewed-preview:"){"preview".into()}else if root.starts_with("reviewed-document-diagram:"){"document".into()}else{"image".into()};}id.strip_prefix(root).unwrap_or(id).trim_start_matches(':').split(':').filter(|v|v.parse::<usize>().is_err()).last().unwrap_or("region").into()}
impl Graph {
 fn node(&mut self,root:&str,id:&str,witness:&str){self.nodes.entry(id.into()).or_insert_with(||Node{id:id.into(),source:root.into(),kind:category(id,root),labels:vec![],witnesses:BTreeSet::new()}).witnesses.insert(witness.into());}
 fn label(&mut self,id:&str,value:&str,witness:&str,kind:&str){if let Some(n)=self.nodes.get_mut(id){if !value.trim().is_empty()&&value.len()<=256&&!n.labels.iter().any(|x|x.value==value&&x.witness==witness){n.labels.push(Label{value:value.into(),witness:witness.into(),kind:kind.into(),lexical_evidence:None});}}}
 fn lexical_label(&mut self,id:&str,value:&str,witness:&str,evidence:Value){if let Some(n)=self.nodes.get_mut(id){if !value.is_empty()&&!n.labels.iter().any(|x|x.value==value&&x.kind=="source-lexical-visual-hypothesis"){n.labels.push(Label{value:value.into(),witness:witness.into(),kind:"source-lexical-visual-hypothesis".into(),lexical_evidence:Some(evidence)});}}}
 fn link(&mut self,a:&str,b:&str,relation:&str,witnesses:Vec<String>,kind:&str){if a==b||!self.nodes.contains_key(a)||!self.nodes.contains_key(b){return;}if !self.links.iter().any(|e|e.from==a&&e.to==b&&e.relation==relation&&e.witnesses==witnesses){self.links.push(Link{from:a.into(),to:b.into(),relation:relation.into(),witnesses,kind:kind.into()});}}
}
fn exact_region(v:&Value,root:&str)->Option<String>{let s=v.as_str()?;(s==root||s.strip_prefix(root).is_some_and(|tail|tail.starts_with(':'))).then_some(s.into())}
fn number_label(v:&Value)->Option<String>{if v.is_number(){Some(v.to_string())}else{None}}
fn read_cells(root:&str,facts:&[&semantic::Fact])->Vec<Cell>{
 let mut boxes=BTreeMap::new();let mut texts=BTreeMap::new();let mut tentative=BTreeMap::new();let mut support=BTreeMap::new();
 for f in facts{if f.epistemic!=Epistemic::Observed{continue;}let a=&f.atom.arguments;let Some(id)=a.first().and_then(|v|exact_region(v,root))else{continue;};match f.atom.predicate.as_str(){
 "local_ocr_candidate_bounds"=>if let [_,l,t,r,b,..]=a.as_slice(){if let(Some(l),Some(t),Some(r),Some(b))=(l.as_f64(),t.as_f64(),r.as_f64(),b.as_f64()){boxes.insert(id,[l,t,r,b]);}},
 "local_ocr_candidate_text"=>if let Some(v)=a.get(1).and_then(Value::as_str){texts.insert(id,v.to_owned());},
 "local_ocr_tentative_text"=>if let Some(v)=a.get(1).and_then(Value::as_str){tentative.insert(id,v.to_owned());},
 "local_ocr_candidate_support"=>if let(Some(a),Some(b))=(a.get(1).and_then(Value::as_u64),a.get(2).and_then(Value::as_u64)){if a>0&&a<=b{support.insert(id,(a,b));}},
 _=>{}
 }}
 boxes.into_iter().filter_map(|(witness,bounds)|{let text=texts.remove(&witness)?;let tentative_text=tentative.remove(&witness)?;let(admitted,total)=support.remove(&witness)?;Some(Cell{witness,text,tentative_text,admitted,total,bounds})}).collect()
}
fn build(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Option<Graph>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(10000);let mut g=Graph{nodes:BTreeMap::new(),links:vec![],source_roots:BTreeSet::new(),fact_count:0};let mut correspondences:BTreeMap<String,Vec<(String,String,Vec<String>)>>=BTreeMap::new();let mut class_readings:BTreeMap<String,Vec<(String,String,Vec<String>)>>=BTreeMap::new();let mut lexical_bank=None;let mut lexical_processed=0u64;
 for(root,raw)in s.evidence.original_visual_facts(){let facts=raw.iter().filter(|f|!f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root&&matches!(f.epistemic,Epistemic::Observed|Epistemic::Hypothesis)).collect::<Vec<_>>();
  if (facts.len()as u64).saturating_mul(2048)>memory||g.fact_count.saturating_add(facts.len())as u64>work/2{return Ok(None);}g.source_roots.insert(root.to_owned());
  let mut temporal_intervals=Vec::<(String,u64,u64,String)>::new();
  for f in &facts{stop(c)?;let p=f.atom.predicate.as_str();if !meaningful(p){continue;}g.fact_count+=1;let args=&f.atom.arguments;let ids=args.iter().filter_map(|v|exact_region(v,root)).collect::<Vec<_>>();for id in &ids{g.node(root,id,&f.id);}
   let kind=if f.epistemic==Epistemic::Hypothesis{"image-derived-hypothesis"}else{"observed-candidate-receipt"};
   if ids.len()>=2{for b in ids.iter().skip(1){g.link(&ids[0],b,p,vec![f.id.clone()],kind);}}
   if let Some(id)=ids.first(){
    if p.contains("text")||p.contains("label")||p.contains("category_hypothesis")||p.contains("pattern_hypothesis")||p.contains("symbol_hypothesis"){
     for v in args.iter().filter(|v|exact_region(v,root).is_none()){if let Some(t)=v.as_str(){g.label(id,t,&f.id,kind);}else if let Some(t)=number_label(v){if p.contains("text"){g.label(id,&t,&f.id,kind);}}}
    }
   }
   if root.starts_with("reviewed-preview:"){
    if p=="preview_changed_comparable_cells"&&f.epistemic==Epistemic::Observed{
     if let (Some(changed),Some(compared))=(args.get(1).and_then(Value::as_u64),args.get(2).and_then(Value::as_u64)){if changed<=compared{g.label(root,&format!("{changed} of {compared} comparable preview raster cells changed"),&f.id,kind);}}
    }
    if p=="preview_raster_alignment_hypothesis"&&f.epistemic==Epistemic::Hypothesis{
     if let Some(alignment)=args.get(1).and_then(Value::as_str){g.label(root,&format!("Source raster alignment hypothesis: {alignment}; not physical camera motion"),&f.id,kind);}
    }
    if p=="preview_local_motion_hypothesis"&&f.epistemic==Epistemic::Hypothesis{
     if let(Some(id),Some(dx),Some(dy))=(args.get(1).and_then(|v|exact_region(v,root)),args.get(2).and_then(Value::as_f64),args.get(3).and_then(Value::as_f64)){
      if dx.is_finite()&&dy.is_finite(){let x=if dx>0.01{"rightward"}else if dx< -0.01{"leftward"}else{"little horizontal displacement"};let y=if dy>0.01{"downward"}else if dy< -0.01{"upward"}else{"little vertical displacement"};
       g.label(&id,&format!("Local visual movement candidate, {x} and {y} between previews"),&f.id,kind);}
     }
    }
   }
   if p=="recording_visual_trajectory_hypothesis"&&root.starts_with("reviewed-recording:")&&f.epistemic==Epistemic::Hypothesis{
    if let(Some(id),Some(first),Some(last),Some(pairs),Some(reversals),Some(dx),Some(dy))=(args.get(1).and_then(|v|exact_region(v,root)),args.get(2).and_then(Value::as_u64),args.get(3).and_then(Value::as_u64),args.get(4).and_then(Value::as_u64),args.get(5).and_then(Value::as_u64),args.get(6).and_then(Value::as_f64),args.get(7).and_then(Value::as_f64)){
     if first<last&&last<u64::MAX&&pairs==last-first&&dx.is_finite()&&dy.is_finite(){
      let horizontal=if dx>0.01{"rightward"}else if dx< -0.01{"leftward"}else{"little net horizontal displacement"};
      let vertical=if dy>0.01{"downward"}else if dy< -0.01{"upward"}else{"little net vertical displacement"};
      g.label(&id,&format!("Visual movement trajectory, frames {} to {}, {} and {}; {} direction reversals",first+1,last+1,horizontal,vertical,reversals),&f.id,kind);
      temporal_intervals.push((id,first,last,f.id.clone()));
     }
    }
   }
   if p=="recording_trajectory_presentation_interval"&&root.starts_with("reviewed-recording:")&&f.epistemic==Epistemic::Hypothesis{
    if let(Some(id),Some(first),Some(last))=(args.get(1).and_then(|v|exact_region(v,root)),args.get(2).and_then(Value::as_i64),args.get(3).and_then(Value::as_i64)){
     if last>=first{g.label(&id,&format!("Recording presentation interval {:.3} to {:.3} seconds (source track timestamps)",first as f64/1e6,last as f64/1e6),&f.id,kind);}
    }
   }
   if root.starts_with("reviewed-recording:")&&f.epistemic==Epistemic::Observed{
    if let Some(n)=args.get(1).and_then(Value::as_u64){if p=="recording_decoded_frame_count"{g.label(root,&format!("{n} decoded original recording frames"),&f.id,kind);}else if p=="recording_supported_continuity_count"{g.label(root,&format!("{n} visually supported multi-frame movement trajectories"),&f.id,kind);}}
   }
   if p=="recording_source_scene_continuity"&&root.starts_with("reviewed-scene-continuity:")&&f.epistemic==Epistemic::Hypothesis{if let Some(source)=args.get(1){let mut roles=BTreeMap::<(u64,u64),String>::new();let mut events=BTreeMap::<(u64,u64),String>::new();for epoch in source["sourceIndependentDiscoveryEpochs"].as_array().into_iter().flatten(){let Some(index)=epoch["epochId"].as_u64()else{continue;};let e_id=format!("{root}:source-epoch:{index}");g.node(root,&e_id,&f.id);g.label(&e_id,&format!("Separately discovered source window frames {} to {}",epoch["firstOrdinal"],epoch["lastOrdinal"]),&f.id,"native-source-window-hypothesis");g.link(root,&e_id,"independent_later_source_region_discovery",vec![f.id.clone()],kind);let n=&epoch["actualTemporalNarrative"];for r in n["conditionalNativeRoleHypotheses"].as_array().into_iter().flatten(){let Some(id)=r["regionId"].as_u64()else{continue;};let rid=format!("{e_id}:native-region:{id}");g.node(root,&rid,&f.id);g.link(&e_id,&rid,"conditional_source_window_region",vec![f.id.clone()],kind);for label in r["repeatedSourceClassHypotheses"].as_array().into_iter().flatten().take(3).filter_map(|x|x["originalClassLabel"].as_str()){g.label(&rid,label,&f.id,"native-source-conditional-class-hypothesis");let name=token(label).join(" ");if name.len()>=3{class_readings.entry(name).or_default().push((root.into(),rid.clone(),vec![f.id.clone()]));}}roles.insert((index,id),rid);}
      for event in n["derivedTemporalEventHypotheses"].as_array().into_iter().flatten(){let Some(id)=event["eventId"].as_u64()else{continue;};let eid=format!("{e_id}:native-event:{id}");g.node(root,&eid,&f.id);g.label(&eid,&format!("{} in source frames {} to {}",event["kind"].as_str().unwrap_or("conditional event").replace('-'," "),event["sourceStartOrdinal"],event["sourceEndOrdinal"]),&f.id,"native-temporal-geometry-hypothesis");g.link(&e_id,&eid,"source_window_event_hypothesis",vec![f.id.clone()],kind);for role in event["conditionalNativeRegionIds"].as_array().into_iter().flatten(){if let Some(r)=role.as_u64().and_then(|i|roles.get(&(index,i))){g.link(&eid,r,"conditional_event_role",vec![f.id.clone()],kind);}}events.insert((index,id),eid);}}
    for link in source["candidateCrossEpochContinuities"].as_array().into_iter().flatten(){let (Some(a),Some(b))=(link["firstEpoch"].as_u64(),link["secondEpoch"].as_u64())else{continue;};for r in link["conditionalOverlappingRegionCorrespondences"].as_array().into_iter().flatten().filter(|r|r["state"]=="leading-distinct-overlap-correspondence-hypothesis"){if let(Some(first),Some(second))=(r["firstEpochNativeRegionId"].as_u64().and_then(|i|roles.get(&(a,i))),r["secondEpochNativeRegionId"].as_u64().and_then(|i|roles.get(&(b,i)))){g.link(first,second,"overlapping_source_view_correspondence_not_physical_identity",vec![f.id.clone()],"source-epoch-conditional-correspondence");}}}
    for link in source["derivedCrossEpochTemporalRelationships"].as_array().into_iter().flatten(){let (Some(a),Some(b),Some(i),Some(j))=(link["firstEpoch"].as_u64(),link["secondEpoch"].as_u64(),link["firstEpochEventId"].as_u64(),link["secondEpochEventId"].as_u64())else{continue;};if let (Some(first),Some(second),Some(rel))=(events.get(&(a,i)),events.get(&(b,j)),link["relationship"].as_str()){g.link(first,second,rel,vec![f.id.clone()],"source-temporal-relation-not-causation");}}
   }}
   if p=="recording_semantic_scene_narrative"&&root.starts_with("reviewed-recording:")&&f.epistemic==Epistemic::Hypothesis{if let Some(narrative)=args.get(2){let mut roles=BTreeMap::new();for r in narrative["conditionalNativeRoleHypotheses"].as_array().into_iter().flatten(){let Some(index)=r["regionId"].as_u64()else{continue;};let id=format!("{root}:native-region:{index}");g.node(root,&id,&f.id);g.link(root,&id,"conditional_source_region_reference",vec![f.id.clone()],kind);for a in r["repeatedSourceClassHypotheses"].as_array().into_iter().flatten().take(3){if let Some(label)=a["originalClassLabel"].as_str(){g.label(&id,label,&f.id,"native-source-conditional-class-hypothesis");let name=token(label).join(" ");if name.len()>=3{class_readings.entry(name).or_default().push((root.into(),id.clone(),vec![f.id.clone()]));}}}roles.insert(index,id);}
    let mut event_ids=BTreeMap::new();for event in narrative["derivedTemporalEventHypotheses"].as_array().into_iter().flatten(){let Some(index)=event["eventId"].as_u64()else{continue;};let id=format!("{root}:native-event:{index}");g.node(root,&id,&f.id);let event_kind=event["kind"].as_str().unwrap_or("conditional source event").replace('-'," ");g.label(&id,&format!("{} in source frames {} to {}",event_kind,event["sourceStartOrdinal"],event["sourceEndOrdinal"]),&f.id,"native-temporal-geometry-hypothesis");g.link(root,&id,"derived_source_temporal_event",vec![f.id.clone()],kind);for r in event["conditionalNativeRegionIds"].as_array().into_iter().flatten(){if let Some(target)=r.as_u64().and_then(|n|roles.get(&n)){g.link(&id,target,"conditional_event_role",vec![f.id.clone()],kind);}}event_ids.insert(index,id);}
    for t in narrative["temporalAndRoleRelations"].as_array().into_iter().flatten(){if let (Some(a),Some(b),Some(relation))=(t["firstEventId"].as_u64().and_then(|n|event_ids.get(&n)),t["secondEventId"].as_u64().and_then(|n|event_ids.get(&n)),t["relation"].as_str()){g.link(a,b,relation,vec![f.id.clone()],"source-temporal-relation-not-causation");}}
    for row in narrative["openVocabularyEventContextHypotheses"].as_array().into_iter().flatten(){let Some(parent)=row["eventId"].as_u64().and_then(|i|event_ids.get(&i))else{continue;};for (n,phrase) in row["sourceContext"]["inducedPhraseHypotheses"].as_array().into_iter().flatten().take(8).enumerate(){if phrase["temporallyRecurrentAnalogueSupport"]!=true||phrase["sourceEvidenceParetoLayer"].as_u64().unwrap_or(99)>2{continue;}if let Some(t)=phrase["phraseHypothesis"].as_str(){let id=format!("{parent}:source-language:{n}");g.node(root,&id,&f.id);g.label(&id,t,&f.id,"source-analogue-context-phrase-not-observation");g.link(parent,&id,"recurring_source_analogue_language_context_not_event_verification",vec![f.id.clone()],kind);}}}
    for r in narrative["sourceObjectiveEvidenceRelevance"].as_array().into_iter().flatten(){if let (Some(id),Some(objective),Some(alignment))=(r["eventId"].as_u64().and_then(|n|event_ids.get(&n)),r["objective"].as_str(),r["meanUncalibratedObjectiveAlignment"].as_f64()){if norm_objective(objective)==norm_objective(&s.text){g.label(id,&format!("Source objective alignment {:.3}; not temporal action verification",alignment),&f.id,"native-image-text-conditional-relevance");}}}
   }}
   if p=="image_open_source_visual_language_context"&&root.starts_with("reviewed-visual-language:")&&f.epistemic==Epistemic::Hypothesis{if let Some(context)=args.get(1){for (i,phrase) in context["inducedPhraseHypotheses"].as_array().into_iter().flatten().take(12).enumerate(){if let Some(t)=phrase["phraseHypothesis"].as_str(){let id=format!("{root}:source-language-phrase:{i}");g.node(root,&id,&f.id);g.label(&id,t,&f.id,"source-analogue-context-phrase-not-observation");g.link(root,&id,"conditional_original_source_analogue_language_context",vec![f.id.clone()],kind);let name=token(t).join(" ");if name.len()>=3{class_readings.entry(name).or_default().push((root.into(),id.clone(),vec![f.id.clone()]));}}}}}
   if p=="image_original_document_diagram_topology"&&root.starts_with("reviewed-document-diagram:")&&f.epistemic==Epistemic::Hypothesis{if let Some(diagram)=args.get(1){for page in diagram["actualPages"].as_array().into_iter().flatten(){let Some(ordinal)=page["page"].as_u64()else{continue;};let page_id=format!("{root}:page:{ordinal}");g.node(root,&page_id,&f.id);g.label(&page_id,&format!("Original document page {ordinal} diagram stroke topology"),&f.id,"source-document-geometry-hypothesis");g.link(root,&page_id,"original_document_page",vec![f.id.clone()],kind);let mut ids=BTreeMap::new();for node in page["sourceFramedNodeCandidates"].as_array().into_iter().flatten(){let Some(n)=node["nodeId"].as_u64()else{continue;};let id=format!("{page_id}:diagram-box:{n}");g.node(root,&id,&f.id);g.link(&page_id,&id,"source_framed_box_or_table_cell",vec![f.id.clone()],kind);for label in node["sourceTextLayerLabels"].as_array().into_iter().flatten(){if let Some(v)=label["exactText"].as_str(){g.label(&id,v,&f.id,"original-document-text-geometry");let t=token(v).join(" ");if t.len()>=3&&t.len()<=256{correspondences.entry(t).or_default().push((root.into(),id.clone(),vec![f.id.clone()]));}}}ids.insert(n,id);}
    for edge in page["sourceConnectionHypotheses"].as_array().into_iter().flatten(){if let (Some(a),Some(b))=(edge["candidateFrom"].as_u64().and_then(|i|ids.get(&i)),edge["candidateTo"].as_u64().and_then(|i|ids.get(&i))){g.link(a,b,"observed_arrow_shape_connection_hypothesis_not_causality",vec![f.id.clone()],"source-diagram-conditional-direction");}else if let Some(ns)=edge["candidateNodeIds"].as_array(){if ns.len()==2{if let(Some(a),Some(b))=(ns[0].as_u64().and_then(|i|ids.get(&i)),ns[1].as_u64().and_then(|i|ids.get(&i))){g.link(a,b,"source_stroke_path_direction_unresolved",vec![f.id.clone()],kind);}}}}
   }}}
   if p=="image_consistent_scene_graph_hypothesis"{if let Some(scene)=args.get(1){let mut ids=BTreeMap::new();for n in scene["nodes"].as_array().into_iter().flatten(){let key=n["regionId"].to_string();if n["regionId"].as_u64().is_none(){continue;}let id=format!("{root}:scene-region:{key}");g.node(root,&id,&f.id);if let Some(v)=n["label"].as_str(){g.label(&id,v,&f.id,"image-derived-hypothesis");}for a in n["classAlternatives"].as_array().into_iter().flatten().take(3){if let Some(label)=a["label"].as_str(){g.label(&id,label,&f.id,"native-source-conditional-class-hypothesis");let name=token(label).join(" ");if name.len()>=3{class_readings.entry(name).or_default().push((root.into(),id.clone(),vec![f.id.clone()]));}}}ids.insert(key,id);}
     for e in scene["edges"].as_array().into_iter().flatten(){if let(Some(a),Some(b),Some(rel))=(ids.get(&e["subjectRegion"].to_string()),ids.get(&e["objectRegion"].to_string()),e["relation"].as_str()){g.link(a,b,rel,vec![f.id.clone()],"image-derived-hypothesis");}}
   }}
  }
  temporal_intervals.sort_by_key(|r|(r.1,r.2));
  if (temporal_intervals.len() as u64).saturating_mul(temporal_intervals.len()as u64)<=work/2 {
   for(i,(id,first,last,witness))in temporal_intervals.iter().enumerate(){for(other,start,end,proof)in temporal_intervals.iter().skip(i+1){stop(c)?;if start>=last{break;}if first.max(start)<last.min(end){g.link(id,other,"overlapping_source_frame_intervals_not_causation",vec![witness.clone(),proof.clone()],"temporal-context-hypothesis");}}}
  }
  let cells=read_cells(root,&facts);
  // Lexical evidence interprets actual glyph alternatives, without rewriting
  // any observed OCR receipt or allowing a cross-image identity match.
  let context=cells.iter().filter(|v|v.admitted==v.total).map(|v|v.text.as_str()).take(12).collect::<Vec<_>>().join(" ");
  let context=format!("{} {}",s.text,context);
  if memory>=96<<20{
   for f in &facts{if lexical_processed>=4{break;}if f.atom.predicate!="local_ocr_candidate_glyph_lattice"||f.epistemic!=Epistemic::Observed{continue;}
    let Some(id)=f.atom.arguments.first().and_then(|v|exact_region(v,root))else{continue;};let Some(lattice)=f.atom.arguments.get(1)else{continue;};
    let bank=lexical_bank.get_or_insert_with(||control_language_structure::lexical_knowledge::Bank::new(memory/3));
    let decoded=super::super::vision_ocr_lexical::decode(lattice,&context,bank,c);lexical_processed+=1;
    match decoded{Ok(v)=>for word in v["wordHypotheses"].as_array().into_iter().flatten(){for candidate in word["rankedWordCandidates"].as_array().into_iter().flatten().filter(|v|v["originalLexicalSupport"]==true).take(2){if let Some(value)=candidate["wordCandidate"].as_str(){g.lexical_label(&id,value,&f.id,candidate.clone());}}},Err(e) if e.starts_with("E_CANCELLED:")=>return Err(e),Err(_)=>{}}
   }
  }
  for cell in &cells{if cell.admitted==cell.total&&!cell.text.contains('�'){let t=token(&cell.text).join(" ");if t.len()>=3{let exact=facts.iter().filter(|f|f.atom.arguments.first().and_then(Value::as_str)==Some(cell.witness.as_str())&&matches!(f.atom.predicate.as_str(),"local_ocr_candidate_text"|"local_ocr_candidate_support"|"local_ocr_candidate_bounds")).map(|f|f.id.clone()).collect::<Vec<_>>();if exact.len()>=3{correspondences.entry(t).or_default().push((root.into(),cell.witness.clone(),exact));}}}}
  if cells.len()>5{let table=vision_table::reconstruct(&cells,c)?;if table["state"]=="reconstructed"{
   let id=format!("{root}:inferred-document-grid");g.node(root,&id,root);g.label(&id,"document grid",root,"inferred-layout");
   for col in table["columns"].as_array().into_iter().flatten(){let j=col["index"].as_u64().unwrap_or(0);let colid=format!("{id}:column:{}",j+1);g.node(root,&colid,root);if let Some(h)=col["headerCandidate"].as_str(){g.label(&colid,h,root,"inferred-layout-ocr-hypothesis");}g.link(&id,&colid,"inferred_grid_column",vec![],"inferred-layout");}
   for row in table["rows"].as_array().into_iter().flatten(){let rowid=format!("{id}:row:{}",row["sourceRowBand"]);g.node(root,&rowid,root);for (j,cell)in row["cells"].as_array().into_iter().flatten().enumerate(){if let Some(w)=cell["witness"].as_str(){let colid=format!("{id}:column:{}",j+1);let witness=facts.iter().filter(|f|f.atom.arguments.first().and_then(Value::as_str)==Some(w)&&matches!(f.atom.predicate.as_str(),"local_ocr_candidate_bounds"|"local_ocr_candidate_text"|"local_ocr_candidate_support")).map(|f|f.id.clone()).collect::<Vec<_>>();
       g.link(&rowid,w,"inferred_grid_row_cell",witness.clone(),"inferred-layout");g.link(&colid,w,"inferred_grid_column_cell",witness,"inferred-layout");}}}
  }}
 }
 // Class similarity can connect an uncertain visual role to an image role or
 // exact source text elsewhere, but never establishes shared object identity.
 for(group,rows)in &class_readings{if rows.len()>64{continue;}for(i,(a,ar,aw))in rows.iter().enumerate(){for(b,br,bw)in rows.iter().skip(i+1){stop(c)?;if a==b{continue;}g.link(ar,br,&format!("conditional_source_class_label_match:{group}"),aw.iter().chain(bw).cloned().collect(),"cross-media-conditional-class-not-identity");}if let Some(text)=correspondences.get(group){for(b,br,bw)in text.iter().take(16){stop(c)?;if a==b{continue;}g.link(ar,br,&format!("conditional_class_matches_source_reading:{group}"),aw.iter().chain(bw).cloned().collect(),"cross-media-conditional-class-not-identity");}}}}
 for(group,rows)in correspondences{if rows.len()>64{continue;}for(i,(a,ar,aw))in rows.iter().enumerate(){for(b,br,bw)in rows.iter().skip(i+1){stop(c)?;if a==b{continue;}g.link(ar,br,&format!("matching_reading:{group}"),aw.iter().chain(bw).cloned().collect(),"cross-image-text-correspondence-not-identity");}}}
 if g.nodes.len()<2||g.links.is_empty(){return Ok(None);}if super::super::engineering::resident_bytes(&json!({"nodes":g.nodes,"links":g.links}))?.saturating_mul(3)>memory{return Ok(None);}Ok(Some(g))
}
fn terms(text:&str)->BTreeSet<String>{token(text).into_iter().filter(|w|!["what","which","where","how","the","a","an","to","in","on","of","and","is","are","do","does","about","related","relevant","relationship","relationships","visual","image","images","picture","pictures","source","sources","evidence","show","me","these","compare","across","connect","connected","explain","meaning","context","document","diagram","chart","table"].contains(&w.as_str())).collect()}
fn score(n:&Node,t:&BTreeSet<String>)->u64{let mut result=0;for l in &n.labels{let words=token(&l.value).into_iter().collect::<BTreeSet<_>>();let common=words.intersection(t).count()as u64;if common==0{continue;}result=result.max(common*8+u64::from(words.is_subset(t))*5+u64::from(l.kind=="observed-candidate-receipt")*2);}result}
// A directly relevant measured source anchor must not disappear behind
// dozens of lexically similar hypothesis nodes. Preserve the observed
// source context first, while ranking inferred relations separately.
fn observed_anchor(n:&Node,t:&BTreeSet<String>,roots:&BTreeSet<String>)->bool{
 roots.contains(&n.id)&&n.labels.iter().any(|l|l.kind=="observed-candidate-receipt"&&token(&l.value).iter().any(|w|t.contains(w)))
}
fn display(n:&Node)->String{n.labels.iter().filter(|l|!l.value.contains('�')).max_by_key(|l|u64::from(l.kind=="observed-candidate-receipt")*100+l.value.len()as u64).map(|l|l.value.clone()).unwrap_or_else(||n.kind.replace('_'," "))}
pub(super) fn answer(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let q=token(&s.text);let has=|v:&str|q.iter().any(|a|a==v);
 // Higher-order questions delegate to unified evidence; existing numerical
 // and directional computations retain their dedicated exact proof paths.
 let recording_question=["recording","recordings","video","videos","screen","screens","preview","previews"].iter().any(|x|has(x))&&["analyze","analyse","movement","movements","moved","trajectory","trajectories","changes","changed","throughout","earlier","previous","since","describe","happening","happened","continuity","later"].iter().any(|x|has(x));
 if (!recording_question&&!["relevant","context","related","across","relationship","relationships","connected","evidence","meaning","compare"].iter().any(|x|has(x)))||!["image","images","visual","picture","pictures","diagram","chart","document","table","screenshot","screenshots","recording","recordings","video","videos","trajectory","trajectories","screen","screens","preview","previews"].iter().any(|x|has(x)){return Ok(false);}
 let Some(g)=build(s,grant,c)?else{return Ok(false);};let terms=terms(&s.text);if terms.is_empty(){return Ok(false);}
 let mut direct=g.nodes.values().filter_map(|n|{let v=score(n,&terms);(v>0).then_some((v,n.id.clone()))}).collect::<Vec<_>>();direct.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
 if direct.is_empty(){return Ok(false);}let mut adjacency:BTreeMap<&str,Vec<usize>>=BTreeMap::new();
 for(i,l)in g.links.iter().enumerate(){if g.source_roots.contains(&l.from)||g.source_roots.contains(&l.to){continue;}adjacency.entry(&l.from).or_default().push(i);adjacency.entry(&l.to).or_default().push(i);}
 let mut relevance:BTreeMap<String,(u64,Vec<usize>,String)>=BTreeMap::new();let mut todo=VecDeque::new();
 for(v,id)in direct.iter().take(32){relevance.insert(id.clone(),(*v*16,vec![],id.clone()));todo.push_back((id.clone(),*v*16,vec![],id.clone()));}
 while let Some((id,v,path,origin))=todo.pop_front(){stop(c)?;if path.len()>=3||v<=8{continue;}
  for &i in adjacency.get(id.as_str()).into_iter().flatten(){let l=&g.links[i];let next=if l.from==id{&l.to}else{&l.from};let gain=if l.kind=="cross-media-conditional-class-not-identity"{v/5}else{v/3};let mut next_path=path.clone();next_path.push(i);
   if relevance.get(next).is_some_and(|(old,_,_)|*old>=gain){continue;}relevance.insert(next.clone(),(gain,next_path.clone(),origin.clone()));todo.push_back((next.clone(),gain,next_path,origin.clone()));
  }
 }
 let mut ranked=relevance.into_iter().collect::<Vec<_>>();
 ranked.sort_by(|a,b|observed_anchor(&g.nodes[&b.0],&terms,&g.source_roots).cmp(&observed_anchor(&g.nodes[&a.0],&terms,&g.source_roots)).then(b.1.0.cmp(&a.1.0)).then(a.0.cmp(&b.0)));
 let mut witnesses=BTreeSet::new();let mut roots=BTreeSet::new();let mut cards=vec![];
 for(id,(value,path,origin))in ranked.into_iter().take(12){let n=&g.nodes[&id];roots.insert(n.source.clone());witnesses.extend(n.witnesses.iter().cloned());let edges=path.iter().map(|&i|{let l=&g.links[i];witnesses.extend(l.witnesses.iter().cloned());roots.insert(g.nodes[&l.from].source.clone());roots.insert(g.nodes[&l.to].source.clone());l.clone()}).collect::<Vec<_>>();cards.push(json!({"node":n,"relevanceScore":value,"directMatchedNode":origin,"evidencePath":edges,"directObservedSourceAnchor":observed_anchor(n,&terms,&g.source_roots),"candidateMeaningNotWorldTruth":true}));}
 let source_correspondences=g.links.iter().filter(|l|matches!(l.kind.as_str(),"cross-image-text-correspondence-not-identity"|"cross-media-conditional-class-not-identity")&&score(&g.nodes[&l.from],&terms)>0&&score(&g.nodes[&l.to],&terms)>0).take(16).cloned().collect::<Vec<_>>();
 let mut message=format!("I found relevant source evidence in {} reviewed visual source{}.",roots.len(),if roots.len()==1{""}else{"s"});let mut shown=BTreeSet::new();
 for row in cards.iter().take(8){let id=row["node"]["id"].as_str().unwrap_or("");let Some(n)=g.nodes.get(id)else{continue;};let label=display(n);let source=roots.iter().position(|v|v==&n.source).map(|n|n+1).unwrap_or(1);let mut line=format!("{} {source}: {label}",if n.source.starts_with("reviewed-recording:")||n.source.starts_with("reviewed-scene-continuity:"){"Recording"}else if n.source.starts_with("reviewed-preview:"){"Preview pair"}else if n.source.starts_with("reviewed-document-diagram:"){"Document"}else{"Image"});if let Some(last)=row["evidencePath"].as_array().and_then(|a|a.last()){let rel=last["relation"].as_str().unwrap_or("");line.push_str(&format!(" — {}",rel.trim_start_matches("image_").replace('_'," ")));}if shown.insert(line.clone()){message.push_str(&format!("\n• {line}"));}}
 if !source_correspondences.is_empty(){let text_count=source_correspondences.iter().filter(|l|l.kind=="cross-image-text-correspondence-not-identity").count();let class_count=source_correspondences.len()-text_count;message.push_str(&format!("\n{text_count} exact source-text matches and {class_count} conditional class-label similarities connect different reviewed visual sources; these do not establish that depicted things have the same identity."));}
 message.push_str("\nThese are attributed visual readings, structural inferences and hypotheses, not confirmed real-world meaning.");
 s.meaning=json!({"act":"visual-context-evidence-query","composition":"unified-source-visual-evidence-graph/1","utteranceSource":s.source,"operandSources":roots,"objectiveTerms":terms});
 s.answers=json!({"schema":"asterion.control.visual-context-evidence-query/1","status":"visual-context-evidence-answered","sourceRoots":roots,"matchedRegions":cards,"sourceCorrespondences":source_correspondences,"exactWitnesses":witnesses,"graphNodeCount":g.nodes.len(),"graphLinkCount":g.links.len(),"observedInputFactCount":g.fact_count,"worldTruthEstablished":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":message}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;experience(s,"vision.unified-visual-evidence-relevance",1,Some(true),Value::Null);Ok(true)
}
