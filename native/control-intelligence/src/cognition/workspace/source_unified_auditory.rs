//! Auditory scene admission into the existing canonical multimodal graph.
//! Exact PCM/source-clock scopes, nonverbal event structure, conditional
//! recurring textures and candidate speech reference are represented by the
//! same source occurrences and proof relationships as the visual scene.
use super::*;
fn interval(v:&Value)->Option<Interval>{let a=v[0].as_i64()?;let b=v[1].as_i64()?;(a<b).then_some(Interval{start:a,end:b,guard:0})}
fn obs(scene:&mut Scene,root:&str,node:&str,scope:Scope,i:Interval,kind:&str,refs:Vec<SourceRef>,attr:Value,cues:Vec<Cue>)->Option<String>{
 scene.observe(Occurrence{id:String::new(),source_root:root.into(),source_node:node.into(),scope,observation_kind:kind.into(),source_facts:refs,normalized_bounds:None,source_interval:Some(i),source_attributes:vec![attr],source_cues:cues});
 scene.by_node.get(node).and_then(|v|v.last()).cloned()
}
fn channel_agreement(e:&Value)->Vec<Value>{
 let a=&e["actualIndependentChannelFitSummary"];let b=&e["actualIndependentChannelHeldSummary"];let mut out=Vec::new();
 for x in a["actualChannelPairCorrelations"].as_array().into_iter().flatten(){let Some(y)=b["actualChannelPairCorrelations"].as_array().into_iter().flatten().find(|r|r["actualOriginalChannelIndices"]==x["actualOriginalChannelIndices"])else{continue;};
  let(Some(p),Some(q))=(x["actualSameClockCenteredCorrelation"].as_f64(),y["actualSameClockCenteredCorrelation"].as_f64())else{continue;};let pattern=if p>0.65&&q>0.65{"positive-same-clock-channel-covariation"}else if p< -0.65&&q< -0.65{"negative-same-clock-channel-covariation"}else if p.abs()<0.25&&q.abs()<0.25{"low-same-clock-channel-covariation"}else{"different-or-unresolved-channel-covariation"};
  out.push(json!({"actualOriginalChannelIndices":x["actualOriginalChannelIndices"],"actualFitAndHeldCenteredCorrelation":[p,q],"conditionalChannelEvidencePattern":pattern,"differentPhysicalSoundSourcesOrDirectionEstablished":false}));
 }out
}
pub(super) fn admit(scene:&mut Scene,s:&Interaction,c:&AtomicBool)->Result<Value,String>{
 let facts=Facts::new(s);let mut streams=Vec::new();let mut relation_ids=Vec::new();let mut cross_ids=Vec::new();
 for(root,fs)in s.evidence.original_visual_facts(){stop(c)?;if !root.starts_with("reviewed-audiovisual-source-context:"){continue;}
  let Some(f)=fs.iter().find(|f|!f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root&&f.atom.predicate=="recording_native_audiovisual_source_context"&&f.atom.arguments.len()==2&&f.atom.arguments[0]==root)else{continue;};let body=&f.atom.arguments[1];let a=&body["actualOriginalCoarseAcousticEvidence"];let aud=&a["actualNativeSourceAuditoryScene"];
  if aud.is_null()||!super::super::super::source_auditory_scene_admission::validated(a){continue;}
  let(Some(pin),Some(rate),Some(count))=(a["actualOriginalPcm16Sha256"].as_str(),a["originalSampleRateHz"].as_u64(),a["actualOriginalSampleFrameCount"].as_u64())else{continue;};
  let presentation=a["suppliedSourcePresentationStartUs"].as_i64();let clock=if presentation.is_some(){body["sourceTimelineReceiptSha256"].as_str().filter(|x|valid_pin(x)).map(str::to_owned)}else{Some(fingerprint(&("original-pcm-relative-presentation-clock",pin,rate,count)))};
  let Some(clock)=clock else{continue;};let scope=Scope::Clock{clock:clock.clone(),units:if presentation.is_some(){"presentation-us"}else{"original-pcm-relative-us"}.into()};
  let refs=facts.refs([f.id.clone()],&BTreeSet::from([root.to_owned()]));if refs.is_empty(){continue;}
  let mut episode_ids=BTreeMap::new();for e in aud["actualEpisodeObservations"].as_array().into_iter().flatten(){stop(c)?;let Some(i)=e["actualAuditoryEpisodeOrdinal"].as_u64()else{continue;};let Some(t)=interval(if presentation.is_some(){&e["actualSourcePresentationIntervalUs"]}else{&e["relativeSourcePresentationIntervalUs"]})else{continue;};
   let texture=e["conditionalMeasuredAcousticTexture"].as_str().unwrap_or("unresolved broad acoustic texture").replace('-'," ");let channel=channel_agreement(e);
   let attrs=json!({"actualOriginalPcmSha256":pin,"actualSourceTemporalCoordinateDigest":clock,"actualAuditorySourceEpisode":e,"actualOriginalRecordingSourceIdentity":body["originalSourceId"],"actualFitHeldChannelAgreement":channel,"acousticTextureOrChannelCovariationNotPhysicalIdentity":true});
   if let Some(id)=obs(scene,root,&format!("{root}:native-auditory-source-episode:{i}"),scope.clone(),t,"reviewed-original-audio-coarse-texture-episode",refs.clone(),attrs,vec![Cue{text:texture,authority:"actual-source-coarse-auditory-texture-hypothesis".into(),source_facts:refs.clone()}]){episode_ids.insert(i,id);}
  }
  for r in aud["actualSourceDisjointEpisodeRecurrenceComparisons"].as_array().into_iter().flatten(){let(Some(a),Some(b))=(r["actualQueryEpisodeOrdinal"].as_u64().and_then(|i|episode_ids.get(&i)),r["actualLeadingFitSelectedEpisodeOrdinal"].as_u64().and_then(|i|episode_ids.get(&i)))else{continue;};
   let name=if r["conditionalSourceTextureRecurrenceSupported"]==true{"conditional recurring coarse acoustic texture supported by fit-selected and separately held source intervals"}else{"competing coarse acoustic episode recurrence remains unresolved against distinct source intervals"};
   if let Some(id)=scene.relation(a,b,RelationKind::RoleRecurrence,name,Status::Conditional,refs.clone(),vec![]){if let Some(rel)=scene.relations.get_mut(&id){rel.source_attributes.push(r.clone());}relation_ids.push(id);}
  }
  for r in aud["actualOrderedEpisodeTransitions"].as_array().into_iter().flatten(){let(Some(a),Some(b))=(r["actualEarlierAndLaterEpisodeOrdinals"][0].as_u64().and_then(|i|episode_ids.get(&i)),r["actualEarlierAndLaterEpisodeOrdinals"][1].as_u64().and_then(|i|episode_ids.get(&i)))else{continue;};
   if let Some(id)=scene.relation(a,b,RelationKind::Other,"successive actual original acoustic-texture episode comparison, not a causal event",Status::Conditional,refs.clone(),vec![]){if let Some(rel)=scene.relations.get_mut(&id){rel.source_attributes.push(r.clone());}relation_ids.push(id);}
  }
  let mut speech_ids=Vec::new();
  // Same exact decoded PCM, sample count, rate and presentation origin
  // are required before attaching separately admitted native recognition.
  if let Some(start)=presentation{for(rroot,rs)in s.evidence.original_visual_facts(){stop(c)?;for rf in rs.iter().filter(|f|!f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==rroot&&f.atom.predicate=="recording_original_audio_speech_candidate_context"&&f.atom.arguments.len()==2){let rec=&rf.atom.arguments[1];if rec["actualOriginalAudioPcm16Sha256"]!=pin||rec["actualSourceAudioSampleFrameCount"]!=count||rec["actualSourceAudioSampleRateHz"]!=rate||rec["actualSourcePresentationStartUs"]!=start{continue;}
   let rfrefs=facts.refs([rf.id.clone()],&BTreeSet::from([rroot.to_owned()]));for(i,r)in rec["speechRecognitionCandidates"].as_array().into_iter().flatten().enumerate(){let(Some(t),Some(text))=(interval(&json!([r["actualOriginalSourcePresentationStartUs"],r["actualOriginalSourcePresentationEndUs"]])),r["actualNativeAcceptedRecognitionTextCandidate"].as_str())else{continue;};
    let mut both=refs.clone();both.extend(rfrefs.clone());if let Some(id)=obs(scene,rroot,&format!("{rroot}:same-original-auditory-clock-native-speech-candidate:{i}:{clock}"),scope.clone(),Interval{guard:rec["actualMaximumDecoderTimestampResidualUs"].as_u64().unwrap_or(0),..t},"conditional-original-audio-native-recognition-context",both.clone(),json!({"actualOriginalPcmSha256":pin,"actualSourceTemporalCoordinateDigest":clock,"actualOriginalAcceptedRecognitionCandidate":r,"verifiedSpeechOrSpeakerIdentityEstablished":false}),vec![Cue{text:text.chars().take(512).collect(),authority:"unverified-original-recording-native-recognition-candidate".into(),source_facts:rfrefs.clone()}]){
     speech_ids.push(id.clone());let si=scene.occurrences[&id].source_interval.clone().unwrap();for eid in episode_ids.values(){let et=scene.occurrences[eid].source_interval.as_ref().unwrap();let g=i64::try_from(si.guard).unwrap_or(i64::MAX);
      let relation=if et.end<si.start.saturating_sub(g){"acoustic texture before native speech candidate interval"}else if et.start>si.end.saturating_add(g){"acoustic texture after native speech candidate interval"}else if et.end>si.start.saturating_add(g)&&et.start<si.end.saturating_sub(g){"acoustic texture overlaps separately admitted native speech candidate interval under timing guard"}else{"acoustic texture and native speech candidate interval relation unresolved within timing guard"};
      if relation.contains("overlap")||relation.contains("unresolved"){if let Some(x)=scene.relation(eid,&id,RelationKind::EventParticipation,relation,Status::Conditional,both.clone(),vec![]){cross_ids.push(x);}}
     }
    }
   }
  }} }
  // Existing measured original visual events share the exact presentation
  // clock. Compare guarded intervals; coincident broad sound and visual
  // change are not an observed emitting object or physical cause.
  let visual=scene.occurrences.values().filter(|o|o.source_root==root&&o.scope==scope&&o.source_node.contains(":visual-epoch:")).map(|o|(o.id.clone(),o.source_interval.clone())).collect::<Vec<_>>();
  for eid in episode_ids.values(){let Some(at)=scene.occurrences[eid].source_interval.clone()else{continue;};for(vid,vt)in &visual{let Some(vt)=vt else{continue;};let g=i64::try_from(vt.guard).unwrap_or(i64::MAX);if at.end<=vt.start.saturating_sub(g)||at.start>=vt.end.saturating_add(g){continue;}
   let name=if at.end>vt.start.saturating_add(g)&&at.start<vt.end.saturating_sub(g){"actual broad acoustic texture and visual event interval overlap under source sampling guard"}else{"acoustic and visual interval association unresolved within sampling guard"};
   if let Some(id)=scene.relation(eid,vid,RelationKind::EventParticipation,name,Status::Conditional,refs.clone(),vec![]){cross_ids.push(id);}
  }}
  streams.push(json!({"actualSourceRoot":root,"actualOriginalPcmSha256":pin,"actualSourceTemporalCoordinateDigest":clock,"actualSourceAuditoryEpisodeOccurrenceIds":episode_ids.values().collect::<Vec<_>>(),"actualSameOriginalPcmNativeSpeechCandidateOccurrenceIds":speech_ids,"physicalSoundSourceIdentityOrCausalMeaningEstablished":false}));
 }
 // Cross-recording structural recurrence uses exact distinct original PCM
 // pins and source identities, a frozen fit ranking, then independent held
 // windows against genuinely distinct candidate episodes. No source label
 // or user objective participates in ranking.
 let mut cross_source=Vec::new();
 struct Row{occ:String,root:String,pin:String,origin:String,fit:[f64;7],held:[f64;7],refs:Vec<SourceRef>}
 let mut rows=Vec::new();for o in scene.occurrences.values().filter(|o|o.observation_kind=="reviewed-original-audio-coarse-texture-episode").take(96){
  let a=&o.source_attributes[0];let e=&a["actualAuditorySourceEpisode"];let(Some(pin),Some(origin),Ok(fit),Ok(held))=(a["actualOriginalPcmSha256"].as_str(),a["actualOriginalRecordingSourceIdentity"].as_str(),serde_json::from_value::<[f64;7]>(e["actualFitCoarseFeatureVector"].clone()),serde_json::from_value::<[f64;7]>(e["actualHeldCoarseFeatureVector"].clone()))else{continue;};
  if origin.is_empty(){continue;}rows.push(Row{occ:o.id.clone(),root:o.source_root.clone(),pin:pin.into(),origin:origin.into(),fit,held,refs:o.source_facts.clone()});
 }
 let dist=|a:[f64;7],b:[f64;7]|{let w=[0.6,0.9,1.3,1.3,1.3,0.9,0.8];(a.iter().zip(b).zip(w).map(|((&x,y),w)|(x-y).powi(2)*w).sum::<f64>()/7.).sqrt()};
 let distinct=|a:&Row,b:&Row|a.root!=b.root&&a.pin!=b.pin&&a.origin!=b.origin;
 for(i,a)in rows.iter().enumerate(){stop(c)?;let mut ranks=rows.iter().enumerate().filter(|(_,r)|distinct(a,r)).map(|(i,r)|(dist(a.fit,r.fit),i)).collect::<Vec<_>>();ranks.sort_by(|x,y|x.0.total_cmp(&y.0));if ranks.len()<2{continue;}
  let(d,j)=ranks[0];let b=&rows[j];let held=dist(a.held,b.held);let held_alt=ranks.iter().skip(1).map(|(_,i)|dist(a.held,rows[*i].held)).fold(f64::INFINITY,f64::min);let reciprocal=rows.iter().enumerate().filter(|(_,r)|distinct(b,r)).map(|(k,r)|(dist(b.fit,r.fit),k)).min_by(|x,y|x.0.total_cmp(&y.0)).is_some_and(|(_,k)|k==i);
  let supported=reciprocal&&d<0.24&&held<0.24&&ranks[1].0-d>0.025&&held_alt-held>0.025;
  let mut refs=a.refs.clone();refs.extend(b.refs.clone());for(_,k)in ranks.iter().skip(1).take(4){refs.extend(rows[*k].refs.clone());}let name=if supported{"conditional coarse auditory texture recurrence across exact distinct reviewed original source identities with held comparisons"}else{"competing cross-recording coarse auditory texture association unresolved against held source alternatives"};
  if let Some(id)=scene.relation(&a.occ,&b.occ,RelationKind::RoleRecurrence,name,Status::Conditional,refs,vec![]){if let Some(r)=scene.relations.get_mut(&id){r.source_attributes.push(json!({"actualDistinctOriginalSourceRoots":[a.root,b.root],"actualDistinctOriginalPcmPins":[a.pin,b.pin],"actualOriginalSourceIdentities":[a.origin,b.origin],"actualFitSelectedDistance":d,"actualFitCompetingDistance":ranks[1].0,"actualHeldFrozenLeadingDistance":held,"actualHeldDistinctAlternativeDistance":held_alt,"actualReciprocalFitLeadingAssociation":reciprocal,"actualCompetingOccurrenceIds":ranks.iter().skip(1).take(4).map(|(_,i)|&rows[*i].occ).collect::<Vec<_>>(),"conditionalSourceDistinctTextureRecurrenceSupported":supported,"physicalEmitterOrSoundTypeNotEstablished":true}));}cross_source.push(id);}
  if cross_source.len()>=12{break;}
 }
 if streams.is_empty(){return Ok(Value::Null);}Ok(json!({"schema":"asterion.control.native-unified-auditory-source-scene/1","actualOriginalAuditorySources":streams,"actualConditionalAcousticStructureRelationIds":relation_ids,"actualCrossRecordingAuditoryTextureRelationIds":cross_source,"actualConditionalAudioVisualAndRecognitionRelationIds":cross_ids,"sourceIdentityOrSpeechTruthEstablished":false,"newCaptureOrExecutionAuthorized":false}))
}
pub(super) fn statements(v:&Value)->Vec<String>{
 let context=&v["actualUnifiedAuditorySourceContext"];let mut out=Vec::new();
 for row in context["actualOriginalAuditorySources"].as_array().into_iter().flatten().take(2){let ids=row["actualSourceAuditoryEpisodeOccurrenceIds"].as_array().cloned().unwrap_or_default();let mut parts=Vec::new();for id in ids.iter().filter_map(Value::as_str).take(6){let o=&v["occurrences"][id];let a=&o["sourceAttributes"][0]["actualAuditorySourceEpisode"];let t=&a["relativeSourcePresentationIntervalUs"];let(Some(lo),Some(hi),Some(kind))=(t[0].as_i64(),t[1].as_i64(),a["conditionalMeasuredAcousticTexture"].as_str())else{continue;};parts.push(format!("{:.2}–{:.2} s: {}",lo as f64/1e6,hi as f64/1e6,kind.replace('-'," ")));}
  if !parts.is_empty(){out.push(format!("In the bounded original audio interval, the measured nonverbal acoustic structure includes {}. These are source texture observations, not identified sound emitters.",parts.join("; ")));}
 }
 let mut recur=0;let mut ambiguous=0;for id in context["actualConditionalAcousticStructureRelationIds"].as_array().into_iter().flatten().filter_map(Value::as_str){let r=&v["relations"][id];if r["relation"]!="roleRecurrence"{continue;}if r["sourceAttributes"][0]["conditionalSourceTextureRecurrenceSupported"]==true{recur+=1;}else{ambiguous+=1;}}
 if recur>0||ambiguous>0{out.push(format!("The original audio supports {recur} conditional recurring texture association(s) on separately held nonoverlapping source windows; {ambiguous} competing associations remain unresolved. Repetition does not identify a physical source."));}
 let cross_record=context["actualCrossRecordingAuditoryTextureRelationIds"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|id|v["relations"][*id]["sourceAttributes"][0]["conditionalSourceDistinctTextureRecurrenceSupported"]==true).count();if cross_record>0{out.push(format!("{cross_record} conditional recurring acoustic texture associations transferred across exact distinct reviewed source identities and their held windows; the emitting sound types remain unresolved."));}
 let cross=context["actualConditionalAudioVisualAndRecognitionRelationIds"].as_array().map_or(0,Vec::len);if cross>0{out.push(format!("{cross} candidate temporal associations connect these acoustic intervals to actual visual-event sampling or separately admitted native recognition spans, without identifying a speaker or cause."));}
 out
}
