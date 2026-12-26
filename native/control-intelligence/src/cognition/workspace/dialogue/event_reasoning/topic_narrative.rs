//! Connected source-topic narrative from actual event observations, partial
//! chronology and explicitly reported relations. Presentation order is not
//! silently promoted into an actual temporal or causal relation.
use super::*;
const MAX_EVENTS:usize=24;
fn label(s:&Interaction,e:&Event,grant:&Value,cancel:&AtomicBool,budget:&mut usize)->Result<Value,String>{
 if *budget>0{*budget-=1;if let Some(replay)=surface_graph::realize_event(s,&e.event,grant,cancel)?{if let Some(text)=replay["text"].as_str(){return Ok(json!({"text":text,"actualNativeSurfaceReplay":replay}));}}}
 // This is an exact original attributed event sentence, not a generated
 // world assertion or a cross-language translation.
 let original=s.knowledge.bases.iter().find(|f|!f.epistemic.conditional()&&!f.atom.negative&&f.valid.contains(s.time)&&f.atom.predicate=="event_source_statement"&&f.atom.arguments.first().and_then(Value::as_str)==Some(e.event.as_str())).and_then(|f|f.atom.arguments.get(1)).and_then(Value::as_str);
 if let Some(text)=original{return Ok(json!({"text":text,"exactOriginalAttributedStatement":true}));}
 Ok(json!({"text":format!("{} {}",e.roles.get("subject").and_then(Value::as_str).unwrap_or(""),e.predicate),"symbolicParticipantLabel":true}))
}
pub(super) fn compose(s:&Interaction,topics:&BTreeSet<String>,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let ev=events(s);if ev.is_empty()||ev.len()>256||topics.is_empty(){return Ok(None);}
 let direct=ev.values().filter(|e|e.roles.values().any(|v|v.as_str().is_some_and(|x|topics.contains(x)))).map(|e|e.event.clone()).collect::<BTreeSet<_>>();
 if direct.is_empty(){return Ok(None);}
 let before=edges(s,&ev,"event_before",cancel);let causes=edges(s,&ev,"event_reported_cause",cancel);
 let others=["event_overlap","event_temporal_association","event_reported_contrast"].iter().flat_map(|p|edges(s,&ev,p,cancel)).collect::<Vec<_>>();
 let mut selected=direct.iter().take(MAX_EVENTS).cloned().collect::<BTreeSet<_>>();
 // Only actually retained relation links expand beyond an original topic.
 // Mere shared words or semantic resemblance is not sufficient.
 for e in before.iter().chain(&causes).chain(&others){
  if selected.len()>=MAX_EVENTS{break;}
  if direct.contains(&e.a)||direct.contains(&e.b){selected.insert(e.a.clone());if selected.len()<MAX_EVENTS{selected.insert(e.b.clone());}}
 }
 let mut groups=vec![];
 for f in &s.knowledge.bases{
  if cancel.load(Ordering::Acquire)||groups.len()>=12{break;}
  if f.epistemic.conditional()||f.atom.negative||!f.valid.contains(s.time)||f.atom.predicate!="event_reported_group_relation"||s.knowledge.bases.iter().any(|o|o.atom==f.atom.opposite()&&!o.epistemic.conditional()&&o.valid.contains(s.time)){continue;}
  let [kind,left,right]=f.atom.arguments.as_slice()else{continue;};let Some(a)=left.as_array().and_then(|r|r.iter().map(|x|x.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>())else{continue;};
  let Some(b)=right.as_array().and_then(|r|r.iter().map(|x|x.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>())else{continue;};
  if a.is_empty()||b.is_empty()||!a.iter().chain(&b).any(|id|direct.contains(id))||a.iter().chain(&b).any(|id|!ev.contains_key(id)){continue;}
  let union=a.iter().chain(&b).cloned().collect::<BTreeSet<_>>();
  if selected.union(&union).count()>MAX_EVENTS{continue;}selected.extend(union);
  groups.push(json!({"originalGroupRelation":kind,"left":a,"right":b,"actualFact":f.id,"sourceRoots":f.sources,"notExpandedIntoPairwiseRelations":true}));
 }
 // Construct an actual partial order between selected occurrences; paths
 // can pass through retained but unselected events. Detect contradictions
 // instead of inventing a linear chronology when an ordering is missing.
 let mut order=BTreeMap::<String,BTreeSet<String>>::new();let mut temporal_proofs=vec![];let mut conflicts=vec![];
 for a in &selected{for b in &selected{
  if a>=b||cancel.load(Ordering::Acquire){continue;}
  let ab=path(&before,a,b,true,cancel);let ba=path(&before,b,a,true,cancel);
  match(ab,ba){
   (Some(ab),Some(ba))=>conflicts.push(json!({"events":[a,b],"firstPath":path_receipt(&before,Some(ab)),"oppositePath":path_receipt(&before,Some(ba))})),
   (Some(ab),None)=>{order.entry(b.clone()).or_default().insert(a.clone());temporal_proofs.push(json!({"before":a,"after":b,"actualSourcePath":path_receipt(&before,Some(ab))}));},
   (None,Some(ba))=>{order.entry(a.clone()).or_default().insert(b.clone());temporal_proofs.push(json!({"before":b,"after":a,"actualSourcePath":path_receipt(&before,Some(ba))}));},
   _=>{}
  }
 }}
 let mut remaining=selected.clone();let mut levels=vec![];
 while !remaining.is_empty(){
  let nodes=remaining.iter().filter(|v|order.get(*v).is_none_or(|p|p.is_disjoint(&remaining))).cloned().collect::<Vec<_>>();
  if nodes.is_empty(){break;}for v in &nodes{remaining.remove(v);}levels.push(nodes);
 }
 let mut labels=BTreeMap::new();let mut source_rows=vec![];let mut budget=12;
 for level in &levels{for id in level{if let Some(e)=ev.get(id){let row=label(s,e,grant,cancel,&mut budget)?;labels.insert(id.clone(),row.clone());source_rows.push(json!({"actualEvent":describe(e),"sourceSurface":row,"directOriginalTopicParticipant":direct.contains(id)}));}}}
 let text_of=|id:&str|labels.get(id).and_then(|r|r["text"].as_str()).unwrap_or("unrendered retained occurrence").trim_end_matches(['.','。','!','?']).to_owned();
 let mut paragraphs=vec![];
 for level in &levels{
  let statements=level.iter().map(|id|text_of(id)).collect::<Vec<_>>();
  if statements.len()==1{paragraphs.push(format!("{}.",statements[0]));}
  else{paragraphs.push(format!("{}.",statements.join(". ")));}
 }
 // Only actual resolved chronology gets an explicit connective.
 let mut pair_text=vec![];
 for p in temporal_proofs.iter().take(6){let(Some(a),Some(b))=(p["before"].as_str(),p["after"].as_str())else{continue;};pair_text.push(format!("The retained chronology places “{}” before “{}”.",text_of(a),text_of(b)));}
 if !pair_text.is_empty(){paragraphs.push(pair_text.join(" "));}
 let mut relations=vec![];
 for (kind,all) in [("reported-cause",&causes),("association-or-contrast",&others)]{
  for e in all.iter().filter(|e|selected.contains(&e.a)&&selected.contains(&e.b)).take(12){
   let qualification=if kind=="reported-cause"{"The source attributes the latter occurrence to the former"}else{"The source records a relationship between the occurrences"};
   if relations.len()<12{paragraphs.push(format!("{}; {}. {qualification}.",text_of(&e.a),text_of(&e.b)));}
   relations.push(json!({"relationCategory":kind,"actualSourceWitness":e.fact,"leftEvent":e.a,"rightEvent":e.b,"sourceRoots":e.sources,"causalIdentificationEstablished":false}));
  }
 }
 for g in groups.iter().take(6){
  let a=g["left"].as_array().into_iter().flatten().filter_map(Value::as_str).map(&text_of).collect::<Vec<_>>();let b=g["right"].as_array().into_iter().flatten().filter_map(Value::as_str).map(&text_of).collect::<Vec<_>>();
  paragraphs.push(format!("The source connects these occurrences jointly: {}. With: {}. The reported relation is {}.",a.join("; "),b.join("; "),g["originalGroupRelation"].as_str().unwrap_or("").replace("event_","").replace('_'," ")));
 }
 if !conflicts.is_empty(){paragraphs.push("Some retained chronology paths contradict each other. The presentation does not resolve those contradictions.".into());}
 if levels.iter().any(|l|l.len()>1){paragraphs.push("Occurrences without an established relative order are presented together rather than assigned an invented chronology.".into());}
 if !causes.is_empty()||!groups.is_empty(){paragraphs.push("Reported explanations are distinct from demonstrated causal effects.".into());}
 Ok(Some(json!({"schema":"asterion.control.source-topic-event-narrative/1","originalTopicEntities":topics,"actualEventSources":source_rows,"partialChronologyLayers":levels,"actualTemporalPaths":temporal_proofs,"contradictoryChronology":conflicts,"unresolvedCycleMembers":remaining,"actualSourceRelations":relations,"actualJointSourceRelationships":groups,"paragraphs":paragraphs,"originalTopicCoverageBound":MAX_EVENTS,"directEventCount":direct.len(),"selectedEventCount":selected.len(),"unobservedRelationshipsNotInvented":true,"causalIdentificationEstablished":false,"externalEffectsAuthorized":false})))
}
