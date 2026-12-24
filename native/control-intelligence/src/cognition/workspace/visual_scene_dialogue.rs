//! Source-grounded conversation about a coherent automatic scene graph.
//! Every relation is an owned-model hypothesis, with explicit uncertainty.
use super::*;
fn words(s:&str)->Vec<String>{s.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).map(str::to_owned).collect()}
fn mentions(w:&[String],label:&str)->bool{let tokens=words(label);!tokens.is_empty()&&w.windows(tokens.len()).any(|x|x==tokens)}
pub(super) fn answer(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let query=words(&s.text);let has=|v:&str|query.iter().any(|t|t==v);
 if !["image","photo","photograph","picture","scene","objects","relationships","relations"].iter().any(|v|has(v)){return Ok(false);}
 let mut candidates=vec![];for(root,facts)in s.evidence.original_image_facts(){for fact in facts{if fact.epistemic==Epistemic::Hypothesis&&!fact.atom.negative&&fact.valid.contains(s.time)&&fact.sources.len()==1&&fact.sources[0]==root&&fact.atom.predicate=="image_consistent_scene_graph_hypothesis"&&fact.atom.arguments.first().and_then(Value::as_str)==Some(root){if let Some(g)=fact.atom.arguments.get(1){candidates.push((root.to_owned(),g.clone(),fact.id.clone()));}}}}
 if candidates.len()!=1{return Ok(false);}let(root,graph,witness)=candidates.pop().unwrap();
 if graph["exactGlobalDiscreteAssignment"]!=true||super::super::engineering::resident_bytes(&graph)?.saturating_mul(2)>grant["memoryBytes"].as_u64().unwrap_or(64<<20){return Ok(false);}
 if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: visual scene dialogue".into());}
 let Some(edges)=graph["edges"].as_array()else{return Ok(false);};let Some(nodes)=graph["nodes"].as_array()else{return Ok(false);};
 let named=nodes.iter().filter_map(|n|n["label"].as_str().filter(|v|mentions(&query,v))).map(str::to_owned).collect::<BTreeSet<_>>();
 let mut selected=edges.iter().filter(|e|e["relationshipExistsEstablished"]==false&&(named.is_empty()||e["subjectLabel"].as_str().is_some_and(|v|named.contains(v))||e["objectLabel"].as_str().is_some_and(|v|named.contains(v)))).collect::<Vec<_>>();
 // The source relation name can further disambiguate from the visual graph.
 if edges.iter().any(|e|e["relation"].as_str().is_some_and(|v|mentions(&query,v))){selected.retain(|e|e["relation"].as_str().is_some_and(|v|mentions(&query,v)));}
 selected.sort_by(|a,b|b["conditionalRelativeLogScore"].as_f64().unwrap_or(f64::NEG_INFINITY).total_cmp(&a["conditionalRelativeLogScore"].as_f64().unwrap_or(f64::NEG_INFINITY)));
 let selected=selected.into_iter().take(6).cloned().collect::<Vec<_>>();
 let mut reply=if selected.is_empty(){"I couldn't establish a relevant scene relationship hypothesis from this image.".to_owned()}else{let mut msg="The jointly consistent visual model suggests these possible relationships:".to_owned();for e in &selected{msg.push_str(&format!("\n• {} {} {} (regions {} and {})",e["subjectLabel"].as_str().unwrap_or("unidentified region"),e["relation"].as_str().unwrap_or("related to"),e["objectLabel"].as_str().unwrap_or("unidentified region"),e["subjectRegion"],e["objectRegion"]));}msg};
 reply.push_str("\nThese are candidate visual meanings, not confirmed object identities, actions or facts about the scene. The model's independent scene recognition is still limited.");
 s.meaning=json!({"act":"visual-scene-hypothesis-query","composition":"automatic-consistent-source-scene/1","utteranceSource":s.source,"operandSources":[root]});s.answers=json!({"schema":"asterion.control.visual-scene-hypothesis-query/1","status":"visual-scene-hypotheses-presented","sourceRoot":root,"sourceGraphWitness":witness,"sourceModelDigest":graph["sourceModelDigest"],"sampleRasterSha256":graph["sampleRasterSha256"],"relationHypotheses":selected,"exactGlobalDiscreteAssignment":true,"verifiedSceneTruthEstablished":false,"externalEffectsAuthorized":false});s.responses.push(json!({"text":reply}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;experience(s,"vision.coherent-scene-dialogue",1,Some(true),Value::Null);Ok(true)
}
