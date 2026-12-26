//! Select an actual original source frame pair around a goal-relevant native
//! event transition, preserving exact source pin correspondence. This selects
//! a bounded already authorized source observation, not an asserted cause.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
pub(super) struct Focus{pub first:u64,pub last:u64,pub first_pin:String,pub last_pin:String,pub receipt:Value}
fn terms(text:&str)->BTreeSet<String>{text.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|w|w.len()>2&&!matches!(*w,"the"|"and"|"why"|"what"|"how"|"cause"|"caused"|"event"|"happen"|"happened"|"source"|"frame"|"video"|"recording")).map(str::to_owned).collect()}
fn source_pin(v:&Value)->Option<&str>{v.as_str().filter(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))}
struct Candidate<'a>{epoch:Option<u64>,event:&'a Value,narrative:&'a Value,original_context:Option<&'a Value>,derived:bool}
fn contexts(v:&Value)->Vec<Candidate<'_>>{
 let mut out=Vec::new();
 if let Some(epochs)=v["nativeDerivedTrackingEpochs"].as_array(){for e in epochs{let id=e["epochId"].as_u64();let n=&e["derivedNativeTemporalNarrative"];for event in n["derivedTemporalEventHypotheses"].as_array().into_iter().flatten(){let context=v["actualOriginalHighResolutionOpenEventContexts"].as_array().into_iter().flatten().find(|r|r["derivedEpochId"].as_u64()==id&&r["derivedEventId"]==event["eventId"]).map(|r|&r["actualOriginalHighResolutionSourceContext"]);out.push(Candidate{epoch:id,event,narrative:n,original_context:context,derived:true});}}}
 else if let Some(epochs)=v["sourceIndependentDiscoveryEpochs"].as_array(){for e in epochs{let n=&e["actualTemporalNarrative"];for event in n["derivedTemporalEventHypotheses"].as_array().into_iter().flatten(){let context=n["openVocabularyEventContextHypotheses"].as_array().into_iter().flatten().find(|r|r["eventId"]==event["eventId"]).map(|r|&r["sourceContext"]);out.push(Candidate{epoch:e["epochId"].as_u64(),event,narrative:n,original_context:context,derived:false});}}}
 else{let n=&v["originalSourceTemporalNarrative"];for event in n["derivedTemporalEventHypotheses"].as_array().into_iter().flatten(){let context=n["openVocabularyEventContextHypotheses"].as_array().into_iter().flatten().find(|r|r["eventId"]==event["eventId"]).map(|r|&r["sourceContext"]);out.push(Candidate{epoch:None,event,narrative:n,original_context:context,derived:false});}}
 out
}
pub(super) fn select(temporal:&Value,frames:&[Value],objective:&str)->Option<Focus>{
 let actual=frames.iter().filter_map(|f|Some((f["ordinal"].as_u64()?,source_pin(&f["rgbSha256"])?))).collect::<BTreeMap<_,_>>();
 let requested=terms(objective);let mut best=None::<(f64,Focus)>;
 for candidate in contexts(temporal){let event=candidate.event;let n=candidate.narrative;if event["physicalWorldOrIntentEstablished"]!=false{continue;}let(Some(a),Some(b))=(event["sourceStartOrdinal"].as_u64(),event["sourceEndOrdinal"].as_u64())else{continue;};if a>=b{continue;}let(Some(&first),Some(&last))=(actual.get(&a),actual.get(&b))else{continue;};let mut original=Vec::new();
  if candidate.derived{for (o,p) in [(a,first),(b,last)]{let Some(r)=temporal["actualOriginalToDerivedSourceFrameProjections"].as_array().into_iter().flatten().find(|r|r["sourceOrdinal"].as_u64()==Some(o)&&r["actualOriginalHighResolutionRasterSha256"]==p)else{continue;};let Some(d)=source_pin(&r["derivedBoundedTrackingRasterSha256"])else{continue;};if !n["actualSourceFramePins"].as_array().into_iter().flatten().any(|r|r["ordinal"].as_u64()==Some(o)&&r["rasterSha256"]==d){continue;}original.push(r.clone());}}
  else{for(o,p)in [(a,first),(b,last)]{if let Some(r)=n["actualSourceFramePins"].as_array().into_iter().flatten().find(|r|r["ordinal"].as_u64()==Some(o)&&r["rasterSha256"]==p){original.push(r.clone());}}}
  if original.len()!=2{continue;}
  let mut labels=vec![event["kind"].as_str().unwrap_or("").to_owned()];
  for role in n["conditionalNativeRoleHypotheses"].as_array().into_iter().flatten(){if !event["conditionalNativeRegionIds"].as_array().into_iter().flatten().any(|id|id==&role["regionId"]){continue;}labels.extend(role["repeatedSourceClassHypotheses"].as_array().into_iter().flatten().filter_map(|r|r["originalClassLabel"].as_str().map(str::to_owned)).take(3));}
  if let Some(ctx)=candidate.original_context{labels.extend(ctx["inducedPhraseHypotheses"].as_array().into_iter().flatten().filter_map(|r|r["phraseHypothesis"].as_str().map(str::to_owned)).take(6));}
  let lexical=terms(&labels.join(" ")).intersection(&requested).count();
  let alignment=n["sourceObjectiveEvidenceRelevance"].as_array().into_iter().flatten().find(|r|r["eventId"]==event["eventId"]&&r["objective"].as_str()==Some(objective)).and_then(|r|r["meanUncalibratedObjectiveAlignment"].as_f64());
  let witness=event["sourceWitnesses"].as_array().map_or(0,Vec::len);let roles=event["conditionalNativeRegionIds"].as_array().map_or(0,Vec::len);
  let alternatives=event["unresolvedAlternativeExplanations"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|s|s.contains("camera")||s.contains("perspective")||s.contains("extent"));
  let score=lexical as f64*1.5+alignment.unwrap_or(0.).max(0.)*2.+(witness.min(6)as f64)*0.12+(roles.min(4)as f64)*0.1+if alternatives{0.4}else{0.};
  if best.as_ref().is_none_or(|(s,_)|score>*s){best=Some((score,Focus{first:a,last:b,first_pin:first.to_owned(),last_pin:last.to_owned(),receipt:json!({"actualNativeSourceEventId":event["eventId"],"conditionalSourceEventKind":event["kind"],"conditionalSourceEpochId":candidate.epoch,"derivedProxyGeometryOnly":candidate.derived,"actualOriginalEarlierOrdinal":a,"actualOriginalLaterOrdinal":b,"actualOriginalEarlierRasterSha256":first,"actualOriginalLaterRasterSha256":last,"actualEventToOriginalSourceFramePinReceipts":original,"actualOriginalObjectiveTermOverlap":lexical,"separateOwnedOriginalObjectiveImageAlignment":alignment,"actualNativeSourceEventWitnessCount":witness,"actualSourceEventHasCompetingPerspectiveOrExtentInterpretation":alternatives,"sourceFrameReinspectionDoesNotEstablishCauseOrPhysicalEvent":true})}));}
 }
 best.map(|r|r.1)
}
