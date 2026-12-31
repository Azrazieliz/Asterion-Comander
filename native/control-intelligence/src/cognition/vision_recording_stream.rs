//! Compact renewable analysis of arbitrarily long supplied recording streams.
//! Only the boundary raster identity, final pair and still-active trajectory
//! accumulators survive in the checkpoint. Each completed segment emits its
//! exact pair evidence and closed tracks for independently paged retention.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn hash(v:&Value)->Result<String,String>{Ok(asterion_store::persistence::hash(&serde_json::to_vec(v).map_err(|e|e.to_string())?))}
fn u(v:&Value,key:&str)->Result<u64,String>{v[key].as_u64().ok_or_else(||format!("E_EVIDENCE: exact recording {key} required"))}
fn vector(v:&Value)->Result<[f64;2],String>{let a=v.as_array().filter(|v|v.len()==2).ok_or("E_EVIDENCE: temporal vector")?;let x=a[0].as_f64().filter(|x|x.is_finite()).ok_or("E_EVIDENCE: temporal vector")?;let y=a[1].as_f64().filter(|x|x.is_finite()).ok_or("E_EVIDENCE: temporal vector")?;Ok([x,y])}
fn add(a:&mut Value,row:&Value)->Result<bool,String>{
 let d=vector(&row["normalizedResidualMovement"])?;let net=vector(&a["normalizedResidualDisplacement"])?;
 let pairs=u(a,"sourcePairCount")?;let second=u(row,"secondOrdinal")?;if u(row,"firstOrdinal")?!=u(a,"lastOrdinal")?{return Err("E_EVIDENCE: trajectory interval discontinuity".into())}
 let mut reversals=u(a,"observedDirectionReversals")?;
 if pairs>0{let previous=vector(&a["lastResidualMovement"])?;if previous[0]*d[0]+previous[1]*d[1]<0.{reversals+=1;}}
 a["sourcePairCount"]=json!(pairs.checked_add(1).ok_or("E_RESOURCE: trajectory count overflow")?);
 a["lastOrdinal"]=json!(second);a["lastRasterSha256"]=row["secondRasterSha256"].clone();a["normalizedResidualDisplacement"]=json!([net[0]+d[0],net[1]+d[1]]);
 a["lastResidualMovement"]=json!(d);a["normalizedResidualPathLength"]=json!(a["normalizedResidualPathLength"].as_f64().ok_or("E_EVIDENCE: trajectory path")?+(d[0]*d[0]+d[1]*d[1]).sqrt());a["observedDirectionReversals"]=json!(reversals);
 a["multiPairContinuitySupported"]=json!(pairs+1>=2);Ok(pairs==1)
}
fn new_track(id:u64,row:&Value)->Result<Value,String>{Ok(json!({"trackIndex":id,"firstOrdinal":u(row,"firstOrdinal")?,"lastOrdinal":u(row,"firstOrdinal")?,"firstRasterSha256":row["firstRasterSha256"],"lastRasterSha256":row["firstRasterSha256"],"sourcePairCount":0,"normalizedResidualDisplacement":[0.,0.],"normalizedResidualPathLength":0.,"lastResidualMovement":[0.,0.],"observedDirectionReversals":0,"multiPairContinuitySupported":false,"physicalIdentityEstablished":false,"actualTimeOrSpeedEstablished":false}))}
pub(super) fn analyze(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let root=q["recordingSourceRoot"].as_str().filter(|x|!x.is_empty()&&x.len()<=1024).ok_or("E_VISUAL_INPUT: recording source identity")?;
 let declared=q["declaredOriginalFrameCount"].as_u64();if declared.is_some_and(|x|x<2){return Err("E_VISUAL_INPUT: declared original frame extent".into())}
 let start=u(q,"firstOrdinal")?;let prior=&q["checkpoint"];let mut previous=Value::Null;let mut trace=String::new();let mut active=BTreeMap::<u64,Value>::new();let mut prior_index=BTreeMap::<u64,u64>::new();let mut next_id=0u64;let mut multi=0u64;let mut ambiguous=0u64;let mut reversals=0u64;
 if !prior.is_null(){
  let b=&prior["body"];if prior["digest"]!=hash(b)?||b["schema"]!="asterion.control.compact-temporal-recording-checkpoint/1"||b["recordingSourceRoot"]!=root||b["declaredOriginalFrameCount"]!=json!(declared)||b["complete"]==true||u(b,"comparedOriginalFrameCount")?!=start.checked_add(1).ok_or("E_RESOURCE: recording ordinal overflow")?{return Err("E_EVIDENCE: compact recording checkpoint changed".into())}
  previous=b["lastPair"].clone();if u(&previous,"secondOrdinal")?!=start{return Err("E_EVIDENCE: compact recording boundary".into())}
  trace=b["traceDigest"].as_str().filter(|x|x.len()==64&&x.bytes().all(|y|y.is_ascii_hexdigit())).ok_or("E_EVIDENCE: recording trace pin")?.into();next_id=u(b,"totalTrackCount")?;multi=u(b,"multiPairTrackCount")?;ambiguous=u(b,"ambiguousLinkCount")?;reversals=u(b,"directionReversalCount")?;
  for row in b["activeTracks"].as_array().ok_or("E_EVIDENCE: active trajectory state")?{let id=u(row,"trackIndex")?;let index=u(row,"lastCandidateIndex")?;if id>=next_id||u(row,"lastOrdinal")?!=start||active.insert(id,row.clone()).is_some()||prior_index.insert(index,id).is_some(){return Err("E_EVIDENCE: active trajectory identity".into())}}
 }else if start!=0{return Err("E_VISUAL_INPUT: recording must start at zero".into())}
 let actual=super::query(q,c)?;
 if actual["allFramePairsCompared"]!=true{return Ok(json!({"schema":"asterion.control.compact-temporal-recording-analysis/1","state":"renewable-resource-required","checkpoint":prior,"recordingSourceRoot":root,"consumedAdditionalFrames":0,"currentSegment":actual,"externalModel":false,"externalEffectsAuthorized":false}))}
 let hashes=actual["sourceFrameHashes"].as_array().ok_or("E_EVIDENCE: raster hashes")?;
 if !previous.is_null()&&previous["secondRasterSha256"]!=hashes[0]{return Err("E_EVIDENCE: compact recording overlap changed".into())}
 let final_ordinal=start.checked_add(hashes.len()as u64-1).ok_or("E_RESOURCE: recording ordinal overflow")?;
 if declared.is_some_and(|n|final_ordinal>=n){return Err("E_VISUAL_INPUT: recording exceeds declared extent".into())}
 let end=q["endOfDecodedRecording"]==true;let all=declared.is_some_and(|n|final_ordinal+1==n)||end;if end&&(q["actualDecodedFrameCount"].as_u64()!=final_ordinal.checked_add(1)||declared.is_some_and(|n|final_ordinal+1!=n)){return Err("E_EVIDENCE: decoded end extent changed".into())}
 let mut segment=actual["pairComparisons"].as_array().ok_or("E_EVIDENCE: segment evidence")?.clone();
 for row in &mut segment{row["firstOrdinal"]=json!(start+u(row,"firstOrdinal")?);row["secondOrdinal"]=json!(start+u(row,"secondOrdinal")?);}
 let mut joined=vec![];if !previous.is_null(){joined.push(previous.clone());}joined.extend(segment.iter().cloned());
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 let association_work=q["grant"]["temporalAssociationWork"].as_u64().unwrap_or_else(||q["grant"]["patchComparisons"].as_u64().unwrap_or(600000).saturating_mul(joined.len().max(1)as u64));
 let graph=match super::sequence::graph(&joined,memory/4,association_work,c){Ok(g)=>g,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(json!({"schema":"asterion.control.compact-temporal-recording-analysis/1","state":"renewable-resource-required","checkpoint":prior,"recordingSourceRoot":root,"consumedAdditionalFrames":0,"currentSegment":actual,"actualSourceAssociationDeferred":e,"externalModel":false,"externalEffectsAuthorized":false})),Err(e)=>return Err(e)};let mut still_active=BTreeMap::new();let mut closed=Vec::new();let mut visited=BTreeSet::new();let mut local_map=BTreeMap::new();let mut track_rows=Vec::new();
 for track in graph["tracks"].as_array().ok_or("E_EVIDENCE: continuity tracks")?{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: compact temporal recording".into())}
  let steps=track["segments"].as_array().filter(|x|!x.is_empty()).ok_or("E_EVIDENCE: continuity steps")?;
  let carried=u(&steps[0],"firstOrdinal")?<start;
  let id=if carried{let i=u(&steps[0],"candidateIndex")?;*prior_index.get(&i).ok_or("E_EVIDENCE: previous trajectory assignment")?}else{let id=next_id;next_id=next_id.checked_add(1).ok_or("E_RESOURCE: track count exhausted")?;id};
  if !visited.insert(id){return Err("E_EVIDENCE: duplicate continuity assignment".into())}
  let mut stat=if carried{active.remove(&id).ok_or("E_EVIDENCE: preserved trajectory")?}else{new_track(id,&steps[0])?};
  let pre_reversals=u(&stat,"observedDirectionReversals")?;
  for row in steps.iter().skip(usize::from(carried)){if add(&mut stat,row)?{multi+=1;}}
  reversals+=u(&stat,"observedDirectionReversals")?-pre_reversals;
  let last=steps.last().unwrap();let last_index=u(last,"candidateIndex")?;
  stat["lastCandidateIndex"]=json!(last_index);let local=u(track,"trackIndex")?;local_map.insert(local,id);
  if !all&&u(&stat,"lastOrdinal")?==final_ordinal{still_active.insert(id,stat.clone());}else{closed.push(stat.clone());}
  track_rows.push(json!({"trackIndex":id,"newSegments":steps.iter().skip(usize::from(carried)).cloned().collect::<Vec<_>>(),"carriedBoundary":carried}));
 }
 if !active.is_empty(){return Err("E_EVIDENCE: prior active trajectory was not accounted for".into())}
 let mut links=graph["sourceLinks"].as_array().ok_or("E_EVIDENCE: graph links")?.clone();
 for link in &mut links{let old=u(link,"trackIndex")?;link["trackIndex"]=json!(*local_map.get(&old).ok_or("E_EVIDENCE: link lineage")?);}
 let competing=graph["unresolvedCompetingLinks"].as_array().ok_or("E_EVIDENCE: competing links")?;
 ambiguous=ambiguous.checked_add(competing.len()as u64).ok_or("E_RESOURCE: ambiguity count exceeded")?;
 let receipt=json!({"schema":"asterion.control.temporal-recording-segment-receipt/1","recordingSourceRoot":root,"firstOrdinal":start,"lastOrdinal":final_ordinal,"originalFrameHashes":hashes,"pairEvidence":segment,"sourceLinks":links,"competingLinks":competing,"trackSegments":track_rows,"closedTracks":closed,"previousTraceDigest":trace});
 let segment_pin=hash(&receipt)?;let chain=hash(&json!({"prior":trace,"segment":segment_pin,"sourceRoot":root}))?;
 let body=json!({"schema":"asterion.control.compact-temporal-recording-checkpoint/1","recordingSourceRoot":root,"declaredOriginalFrameCount":declared,"comparedOriginalFrameCount":final_ordinal+1,"lastPair":joined.last().ok_or("E_EVIDENCE: final pair")?,"activeTracks":still_active.values().collect::<Vec<_>>(),"totalTrackCount":next_id,"multiPairTrackCount":multi,"ambiguousLinkCount":ambiguous,"directionReversalCount":reversals,"traceDigest":chain,"complete":all});
 let digest=hash(&body)?;
 Ok(json!({"schema":"asterion.control.compact-temporal-recording-analysis/1","state":if all{"compared-declared-recording"}else{"awaiting-next-original-segment"},"recordingSourceRoot":root,"comparedOriginalFrameCount":final_ordinal+1,"allDeclaredFramesCompared":all,"allDecodedOriginalRecordingFramesIndependentlyEstablished":false,"endOfDecodedRecordingReported":end,"segmentReceipt":receipt,"segmentReceiptSha256":segment_pin,"traceDigest":chain,"temporalSummary":{"trackCount":next_id,"multiPairTrackCount":multi,"ambiguousLinkCount":ambiguous,"directionReversalCount":reversals},"checkpoint":{"body":body,"digest":digest},"externalModel":false,"externalEffectsAuthorized":false}))
}
