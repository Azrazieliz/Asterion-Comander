//! Real local OCR candidate reading of selected original recording rasters,
//! temporal continuity of independently decoded samples, and comparison to
//! actual original speech/event clocks. Missing glyph detection is not source
//! text absence; matching sound/visual words is not verified subtitle identity.
use super::*;

struct Line<'a>{node:&'a Node,m:&'a Value,text:&'a str,b:[f64;4],ordinal:u64,pts:i64}
fn lines(g:&Graph)->BTreeMap<String,BTreeMap<u64,Vec<Line<'_>>>>{
 let mut out=BTreeMap::<String,BTreeMap<u64,Vec<Line>>>::new();
 for n in g.nodes.values(){for m in &n.measurements{
  if m["kind"]=="actual-original-recording-visual-text-frame"{if let Some(n0)=m["originalDecodedFrameOrdinal"].as_u64(){out.entry(n.source.clone()).or_default().entry(n0).or_default();}continue;}if m["kind"]!="actual-original-recording-visual-text-candidate"{continue;}
  let(Some(ordinal),Some(pts),Some(text))=(m["actualOriginalDecodedFrameOrdinal"].as_u64(),m["actualOriginalPresentationTimeUs"].as_i64(),m["actualOriginalVisualTextCandidate"]["actualLocalRecognizedTextCandidate"].as_str())else{continue;};
  let Ok(b)=serde_json::from_value::<[f64;4]>(m["actualOriginalVisualTextCandidate"]["actualNormalizedVisualTextCandidateBounds"].clone())else{continue;};
  out.entry(n.source.clone()).or_default().entry(ordinal).or_default().push(Line{node:n,m,text,b,ordinal,pts});
 }}out
}
fn overlap(a:[f64;4],b:[f64;4])->f64{let n=(a[2].min(b[2])-a[0].max(b[0])).max(0.)*(a[3].min(b[3])-a[1].max(b[1])).max(0.);let area=|v:[f64;4]|(v[2]-v[0])*(v[3]-v[1]);n/(area(a)+area(b)-n).max(1e-8)}
fn normalized(t:&str)->String{token(t).join(" ")}
fn textual(a:&str,b:&str)->f64{
 let x=normalized(a).chars().take(256).collect::<Vec<_>>();let y=normalized(b).chars().take(256).collect::<Vec<_>>();
 if x.is_empty()||y.is_empty(){return 0.;}
 let mut row=(0..=y.len()).collect::<Vec<_>>();for (i,&p) in x.iter().enumerate(){let mut next=vec![i+1;y.len()+1];for (j,&q) in y.iter().enumerate(){next[j+1]=(row[j+1]+1).min(next[j]+1).min(row[j]+usize::from(p!=q));}row=next;}
 1.-row[y.len()]as f64/x.len().max(y.len())as f64
}
fn witness(l:&Line)->Value{json!({"actualSourceRoot":l.node.source,"actualSourceVisualTextCandidateNode":l.node.id,"actualSourceRasterAndClockWitness":l.m,"actualCandidateSourceText":l.text,"actualSourceWitnessFactIds":l.node.witnesses,"physicalCaptionOrExactTextEstablished":false})}
fn recognition_support(v:&Value)->f64{let a=v["actualAdmittedGlyphCount"].as_u64().unwrap_or(0);let b=v["actualGlyphCandidateCount"].as_u64().unwrap_or(1);a as f64/b.max(1)as f64}
pub(super) fn analyze(g:&Graph,objective:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let mut out=Vec::new();let scopes=lines(g);let query=terms(objective);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 for (root,by_frame) in scopes.iter().take(4){stop(c)?;
  let timeline=root.strip_prefix("reviewed-recording:").unwrap_or("");
  let mut source_frames=Vec::new();for n in g.nodes.values().filter(|n|n.source==*root){for m in &n.measurements{if m["kind"]=="actual-original-recording-visual-text-frame"{source_frames.push(m.clone());}}}
  source_frames.sort_by_key(|r|r["originalDecodedFrameOrdinal"].as_u64().unwrap_or(u64::MAX));
  let mut temporal=Vec::new();
  for window in source_frames.windows(2){stop(c)?;let (Some(a),Some(b))=(window[0]["originalDecodedFrameOrdinal"].as_u64(),window[1]["originalDecodedFrameOrdinal"].as_u64())else{continue;};
   let(Some(first),Some(second))=(by_frame.get(&a),by_frame.get(&b))else{continue;};
   let mut candidates=Vec::new();
   for x in first{for y in second{
    let geom=overlap(x.b,y.b);let text=textual(x.text,y.text);if geom<0.20&&text<0.72{continue;}
    let xg=recognition_support(&x.m["actualOriginalVisualTextCandidate"]);let yg=recognition_support(&y.m["actualOriginalVisualTextCandidate"]);
    let status=if geom>=0.35&&text>=0.82{"similar-local-text-candidate-at-repeated-source-position"}else if geom>=0.45&&text<0.62&&xg>=0.5&&yg>=0.5{"different-local-reading-candidates-at-repeated-source-position"}else if text>=0.82{"similar-text-candidates-at-different-source-positions"}else{"competing-local-text-candidate-correspondences"};
    let rank=geom+text*0.8+xg.min(yg)*0.15;
    candidates.push((rank,json!({"earlierActualSourceVisualTextCandidate":witness(x),"laterActualSourceVisualTextCandidate":witness(y),"actualFrameOrdinalDifference":y.ordinal-x.ordinal,"actualSourcePresentationGapUs":y.pts.saturating_sub(x.pts),"conditionalReadingCharacterSimilarity":text,"actualNormalizedCandidateBoundsOverlap":geom,"conditionalSampledTextRelationship":status,"uninspectedInterveningDurationOrTextIdentityNotEstablished":true})));
   }}
   candidates.sort_by(|a,b|b.0.total_cmp(&a.0));if !candidates.is_empty(){temporal.push(json!({"earlierSourceFrame":window[0],"laterSourceFrame":window[1],"conditionalCompetingSourceTextContinuityCandidates":candidates.into_iter().take(5).map(|r|r.1).collect::<Vec<_>>() }));}
  }
  let mut prioritized=by_frame.values().flatten().collect::<Vec<_>>();prioritized.sort_by_key(|l|std::cmp::Reverse((terms(l.text).intersection(&query).count(),l.m["actualOriginalVisualTextCandidate"]["actualAdmittedGlyphCount"].as_u64().unwrap_or(0))));prioritized.truncate(12);
  let actual_readings=prioritized.iter().map(|l|witness(l)).collect::<Vec<_>>();let mut combined=Vec::new();
  for l in prioritized{stop(c)?;
   let mut speech=Vec::new();let mut events=Vec::new();
   for n in g.nodes.values(){
    for m in &n.measurements{
     if m["kind"]!="source-presentation-time-interval-us"||m["sourceTimelineReceiptSha256"]!=timeline{continue;}
     let(Some(start),Some(end))=(m["sourceStartUs"].as_i64(),m["sourceEndUs"].as_i64())else{continue;};
     let guard=m["sourceTimingGuardUs"].as_u64().unwrap_or(0).min(1_000_000)as i64;
     let direct=start<=l.pts&&l.pts<=end;
     if !direct&&!(start.saturating_sub(guard)<=l.pts&&l.pts<=end.saturating_add(guard)){continue;}
     if n.source==*root{if let Some(sp)=n.measurements.iter().find(|r|r["kind"]=="actual-original-recording-native-recognition-context"){
       if let Some(t)=sp["actualOriginalRecordingSpeechCandidate"]["actualNativeAcceptedRecognitionTextCandidate"].as_str(){speech.push((n,m,sp,t,direct));continue;}
     }}
     if events.len()<8{events.push(json!({"actualSourceEventRoot":n.source,"actualSourceEventNode":n.id,"actualSourceEventClockWitness":m,"actualConditionalSourceEventLabels":n.labels.iter().take(4).map(|l|&l.value).collect::<Vec<_>>(),"sourceSampleInsideActualEventInterval":direct,"samePhysicalEventMeaningOrCauseEstablished":false}));}
    }
   }
   speech.truncate(6);let desc=speech.iter().map(|r|r.3.to_owned()).collect::<Vec<_>>();let mut alignment=BTreeMap::new();
   if memory>=192<<20&&!desc.is_empty(){match control_perception_core::vision_narrative::source_goal_language_alignment(l.text,&desc,memory/2,c){Ok(v)=>for row in v["candidateAlignments"].as_array().into_iter().flatten(){if let(Some(i),Some(s))=(row["index"].as_u64(),row["uncalibratedSourceLanguageAlignment"].as_f64()){alignment.insert(i as usize,s);}},Err(e)if e.starts_with("E_CANCELLED:")=>return Err(e),Err(_)=>{} }}
   let mut speech_rows=Vec::new();for (i,(n,m,sp,t,direct)) in speech.into_iter().enumerate(){let similarity=textual(l.text,t);speech_rows.push(json!({"actualSourceSpeechCandidateNode":n.id,"actualSourceRoot":n.source,"actualNativeRecordingSpeechCandidateWitness":sp,"actualSourceSpeechClockWitness":m,"sourceVisualTextSampleWithinActualSpeechSpan":direct,"sourceConditionalVisualAndSpeechCharacterSimilarity":similarity,"separateNativeSemanticReadingAlignment":alignment.get(&i),"matchingSourceSamplesNotProofOfSubtitleOrSpeechIdentity":true}));}
   if !events.is_empty()||!speech_rows.is_empty(){combined.push(json!({"actualSourceVisualTextObservation":witness(l),"actualSameRecordingClockSpeechCandidateContext":speech_rows,"actualSameRecordingClockVisualEventCandidates":events,"semanticRelevanceConditionalAndNoCauseEstablished":true}));}
  }
  out.push(json!({"actualRecordingSourceRoot":root,"actualRecordingSourceClockSha256":timeline,"actualSubmittedLocalRecognitionFrameReceipts":source_frames,"actualPrioritizedOriginalVisualTextCandidateReadings":actual_readings,"conditionalSampledSourceTextContinuity":temporal,"actualSourceVisualTextSpeechAndEventContext":combined,"allFrameTextOrIdentityCoverageEstablished":false}));
 }
 Ok(json!({"schema":"asterion.control.original-recording-visual-text-temporal-context/1","originalObjective":objective,"actualRecordingVisualTextContextComparisons":out,"noTextBetweenSourceSamplesInvented":true,"physicalCaptionOrSpeechIdentityEstablished":false,"externalActionAuthorized":false}))
}

/// Ordinary direct "what does the caption/text say?" path. A request to
/// transcribe speech alone is deliberately left to actual acoustic evidence.
pub(super) fn answer(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let q=token(&s.text);let has=|v:&str|q.iter().any(|w|w==v);
 let caption=["caption","captions","subtitle","subtitles"].iter().any(|v|has(v));
 let actual_text=["text","writing","sign","label","screen","words","read","ocr"].iter().any(|v|has(v));
 let source=["video","recording","frame","screen","clip","footage"].iter().any(|v|has(v));
 if !caption&&!(actual_text&&source){return Ok(false);}
 if ["design","create","generate","add","edit","translate"].iter().any(|v|has(v)){return Ok(false);}
 let Some(g)=build(s,grant,c)?else{return Ok(false);};let result=analyze(&g,&s.text,grant,c)?;
 let rows=result["actualRecordingVisualTextContextComparisons"].as_array().cloned().unwrap_or_default();if rows.is_empty(){return Ok(false);}
 let mut replies=Vec::new();let mut roots=BTreeSet::new();
 for row in rows.iter().take(2){
  if let Some(root)=row["actualRecordingSourceRoot"].as_str(){roots.insert(root.to_owned());}
  let count=row["actualSubmittedLocalRecognitionFrameReceipts"].as_array().map_or(0,Vec::len);
  let candidates=row["actualPrioritizedOriginalVisualTextCandidateReadings"].as_array().cloned().unwrap_or_default();
  if candidates.is_empty(){replies.push(format!("Local recognition examined {count} selected original video frame samples, but no text candidate was admitted. This is not evidence that the video contains no text."));continue;}
  let mut readings=candidates.into_iter().take(6).collect::<Vec<_>>();readings.sort_by_key(|r|r["actualSourceRasterAndClockWitness"]["actualOriginalPresentationTimeUs"].as_i64().unwrap_or(0));let mut used=BTreeSet::new();
  for r in readings{let Some(text)=r["actualCandidateSourceText"].as_str()else{continue;};let pts=r["actualSourceRasterAndClockWitness"]["actualOriginalPresentationTimeUs"].as_i64().unwrap_or(0);if !used.insert((pts,text.to_owned())){continue;}replies.push(format!("At source presentation time {:.2} s, local visual recognition suggests ‘{}’.",pts as f64/1e6,text));}
  for window in row["conditionalSampledSourceTextContinuity"].as_array().into_iter().flatten().take(2){if let Some(r)=window["conditionalCompetingSourceTextContinuityCandidates"].as_array().and_then(|v|v.first()){let state=r["conditionalSampledTextRelationship"].as_str().unwrap_or("").replace('-'," ");replies.push(format!("Across two independently inspected source samples, the leading visual-text relationship is {state}; their intervening text was not inspected."));}}
  if caption||["speech","audio","says","said","spoken"].iter().any(|v|has(v)){for r in row["actualSourceVisualTextSpeechAndEventContext"].as_array().into_iter().flatten().take(2){for a in r["actualSameRecordingClockSpeechCandidateContext"].as_array().into_iter().flatten().take(1){let spoken=a["actualNativeRecordingSpeechCandidateWitness"]["actualOriginalRecordingSpeechCandidate"]["actualNativeAcceptedRecognitionTextCandidate"].as_str().unwrap_or("");if !spoken.is_empty(){replies.push(format!("An actual overlapping original audio span independently produced recognition candidate ‘{spoken}’. The temporal and text comparison does not prove that the visual text is its subtitle."));}}}}
 }
 replies.push("These are source-pinned local recognition candidates, not a verified transcript or full recording coverage.".into());
 s.meaning=json!({"act":"original-recording-local-visual-text-query","utteranceSource":s.source,"operandSources":roots});
 s.answers=result;s.responses.push(json!({"text":replies.join("
")}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;experience(s,"vision.original-recording-local-visual-text-context",1,Some(true),Value::Null);Ok(true)
}
