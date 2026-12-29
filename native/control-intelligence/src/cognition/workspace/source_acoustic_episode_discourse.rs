//! Explain actual observed acoustic sequence structure in the same original
//! source obligation agenda. Source choice is supplied by independently
//! acquired original role/time semantics. Neither a source utterance nor a
//! physical sound class is inferred merely from a microphone measurement.
use super::*;

struct Span<'a>{id:&'a str,occ:&'a Value,attrs:&'a Value,row:&'a Value,start:u64,end:u64,rate:u64}
fn span_row<'a>(id:&'a str,o:&'a Value,root:&str,pin:&str,fact:&str,kind:&str)->Option<Span<'a>>{
 if !valid(o)||o["sourceRoot"]!=root||o["observationKind"]!=kind||o["scope"]["units"]!="accepted-pcm-frame"||!o["sourceFacts"].as_array().into_iter().flatten().any(|f|f["sourceRoot"]==root&&f["sourceFactId"]==fact){return None;}
 let attrs=o["sourceAttributes"].as_array()?.iter().find(|a|a["actualOriginalPcmSha256"]==pin&&a["actualOriginalAcousticStructureFactId"].is_string()&&a["actualOriginalNativeSignalDescriptorNotPhysicalSoundEventOrSpeakerIdentity"]==true)?;
 let observer=attrs["actualOriginalAcousticStructureFactId"].as_str()?;
 if !o["sourceFacts"].as_array().into_iter().flatten().any(|f|f["sourceRoot"]==root&&f["sourceFactId"]==observer){return None;}
 let row=&attrs["actualOriginalAcousticStructureSpan"];let a=o["sourceInterval"]["start"].as_u64()?;let b=o["sourceInterval"]["end"].as_u64()?;let rate=attrs["actualSampleRateHz"].as_u64()?;
 if a>=b||!(8000..=96000).contains(&rate)||row["actualFirstOriginalAcceptedPcmFrame"]!=a||row["actualEndExclusiveOriginalAcceptedPcmFrame"]!=b{return None;}
 Some(Span{id,occ:o,attrs,row,start:a,end:b,rate})
}
fn level(v:&Value)->Option<f64>{let n=v["actualCompleteAnalysisWindowCount"].as_u64().filter(|n|*n>0)?;Some((v["actualDcRemovedMeanSquareSumNanounits"].as_u64()? as f64/(n as f64*1e9)).sqrt())}
fn centroid(v:&Value)->Option<f64>{Some(v["actualSpectralCentroidMilliHz"].as_u64()? as f64/1000.)}
fn verified_episode<'a>(segment:&Span<'a>,original:&BTreeMap<&str,Span<'a>>,work:&mut u64,c:&AtomicBool)->Result<Option<BTreeSet<String>>,String>{
 let Some(ids)=segment.attrs["actualOriginalSignalRegimeMemberOccurrenceIds"].as_array()else{return Ok(None);};
 if ids.is_empty(){return Ok(None);}let mut rows=Vec::new();for id in ids.iter().filter_map(Value::as_str){if c.load(Ordering::Acquire){return Err("E_CANCELLED: acoustic segment evidence replay".into());}if *work==0{return Ok(None);}*work-=1;let Some(r)=original.get(id)else{return Ok(None);};if r.occ["scope"]!=segment.occ["scope"]||r.attrs["actualOriginalAcousticStructureReceiptSha256"]!=segment.attrs["actualOriginalAcousticStructureReceiptSha256"]||r.attrs["actualOriginalFrequencyBandEdgesHz"]!=segment.attrs["actualOriginalFrequencyBandEdgesHz"]{return Ok(None);}rows.push(r);}
 rows.sort_by_key(|r|r.start);if rows.len()!=ids.len()||rows.first().is_none_or(|r|r.start!=segment.start)||rows.last().is_none_or(|r|r.end!=segment.end)||rows.windows(2).any(|p|p[0].end!=p[1].start){return Ok(None);}
 let band_count=segment.attrs["actualOriginalFrequencyBandEdgesHz"].as_array().map_or(0,|a|a.len().saturating_sub(1));if band_count==0{return Ok(None);}
 let mut bands=vec![0u64;band_count];let(mut power,mut moment,mut n)=(0u64,0u128,0u64);let mut refs=BTreeSet::new();
 for r in rows{
  let Some(p)=r.row["actualPerBandSpectralPowerSumNanounits"].as_array()else{return Ok(None);};if p.len()!=band_count{return Ok(None);}
  for(i,v)in p.iter().enumerate(){let Some(v)=v.as_u64()else{return Ok(None);};bands[i]+=v;}let(Some(rms),Some(m),Some(count))=(r.row["actualDcRemovedMeanSquareSumNanounits"].as_u64(),r.row["actualSpectralPowerFrequencyMomentNanoMilliHz"].as_u64(),r.row["actualCompleteAnalysisWindowCount"].as_u64())else{return Ok(None);};power+=rms;moment+=m as u128;n+=count;refs.insert(r.id.to_owned());
 }
 let total=bands.iter().sum::<u64>();let row=segment.row;
 if row["actualPerBandSpectralPowerSumNanounits"]!=json!(bands)||row["actualTotalSpectralPowerSumNanounits"]!=total||row["actualExactSpectralPowerFrequencyMomentNanoMilliHz"]!=moment.to_string()||row["actualDcRemovedMeanSquareSumNanounits"]!=power||row["actualCompleteAnalysisWindowCount"]!=n||row["actualSpectralCentroidMilliHz"]!=json!((total>0).then(||(moment/total as u128)as u64)){return Ok(None);}
 Ok(Some(refs))
}
fn coverage(rows:&[&Span],frames:u64,rate:u64)->bool{let window=rate/25;window>0&&!rows.is_empty()&&rows.first().is_some_and(|r|r.start==0)&&rows.last().is_some_and(|r|r.end==frames/window*window)&&rows.iter().all(|r|r.rate==rate)&&rows.windows(2).all(|p|p[0].end==p[1].start)}
fn scope<'a>(scene:&'a Value,cl:&Clause)->Option<&'a Value>{
 let source=&scene["actualQualifiedOriginalAudioSourceBinding"];if source["schema"]!="asterion.control.native-original-audio-read-scope/2"{return None;}
 let rows=source["actualOriginalAudioReadScopes"].as_array()?.iter().filter(|r|r["actualOriginalAudioReadClauseSpan"]==json!([cl.start,cl.end])&&r["actualOriginalAudioReadClauseSha256"]==asterion_store::persistence::hash(cl.text.as_bytes())).collect::<Vec<_>>();(rows.len()==1).then(||rows[0])
}
pub(super) fn exclusive_audio_scope(scene:&Value,cl:&Clause)->bool{scope(scene,cl).is_some_and(|r|r["actualOriginalVisualSourceRoleWitnesses"].as_array().is_none_or(Vec::is_empty))}
pub(super) fn requested(scene:&Value,cl:&Clause)->bool{scope(scene,cl).is_some_and(|r|{
 let original=&r["actualOriginalReadOperationScope"];original["actualDurationQuantityRequested"]!=true||original["actualNativeReadOperationKinds"].as_array().into_iter().flatten().any(|k|k!="source-dimensional-measurement")
})}
pub(super) fn answer(scene:&Value,cl:&Clause,grant:&Value,c:&AtomicBool)->Result<Option<(Value,String)>,String>{
 if !requested(scene,cl)||cl.negative{return Ok(None);}let Some(role)=scope(scene,cl)else{return Ok(None);};
 let exact=&role["actualOriginalAudioSourceSelection"];
 let conditional=&role["actualConditionalOriginalAudioSourceSelection"];
 let selection=if exact.is_object(){exact}else{conditional};
 let original_ops=role["actualOriginalReadOperationScope"]["actualNativeReadOperationKinds"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let kind=if original_ops.len()==1{original_ops[0].as_str().unwrap_or("source-acoustic-structure-reading")}else{"source-acoustic-structure-reading"};
 let mut row=json!({"schema":"asterion.control.native-original-acoustic-scene-interpretation/1","actualOriginalObjectiveSpan":[cl.start,cl.end],"actualOriginalObjectiveClause":cl.text,"actualOriginalObjectiveClauseSha256":asterion_store::persistence::hash(cl.text.as_bytes()),"actualAcquiredObligationKind":kind,"actualNativeClauseMeaning":cl.native,"actualOriginalClauseStructuralEvidence":cl.structure,"actualIntentAdmissionQualification":"actual-native-original-acoustic-source-role-time-scope","actualOriginalAcousticSourceReadScope":role,"actualSourceObligationState":"unresolved","actualEvidenceQualification":"conditional-original-acoustic-signal-structure","actualSelectedSourceOccurrenceIds":[],"actualSelectedSourceRelationIds":[],"actualOriginalSourceWitnesses":[role],"physicalSoundCauseOrSpeakerIdentityEstablished":false,"newCaptureOrExecutionAuthorized":false});
 let(Some(root),Some(pin),Some(fact))=(selection["actualSelectedOriginalVoiceSourceRoot"].as_str(),selection["actualOriginalAcceptedPcmSha256"].as_str(),selection["actualOriginalPcmSourceWitnessFactId"].as_str())else{return Ok(Some((row,"The original acoustic source reference is unresolved. I cannot substitute the currently open microphone or a different recording.".into())));};
 let mut work=grant["work"].as_u64().unwrap_or(4096);let mut original=BTreeMap::new();let mut regimes=Vec::new();let mut recording=None;
 for(id,o)in scene["occurrences"].as_object().into_iter().flatten(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: source acoustic episode interpretation".into());}
  if o["sourceRoot"]!=root{continue;}if work==0{break;}work-=1;
  if let Some(span)=span_row(id,o,root,pin,fact,"reviewed-native-pcm-acoustic-structure-span"){original.insert(id.as_str(),span);}
  else if let Some(span)=span_row(id,o,root,pin,fact,"conditional-native-acoustic-regime-episode"){regimes.push(span);}
  else if valid(o)&&o["observationKind"]=="reviewed-accepted-original-pcm-span"&&o["sourceFacts"].as_array().into_iter().flatten().any(|f|f["sourceRoot"]==root&&f["sourceFactId"]==fact){if let Some(a)=o["sourceAttributes"].as_array().into_iter().flatten().find(|a|a["actualOriginalPcmSha256"]==pin&&a["actualWholeAcceptedPcmSourceExtent"]==true){if let(Some(rate),Some(frames))=(a["actualSampleRateHz"].as_u64(),a["actualAcceptedPcmFrameCount"].as_u64()){if super::super::super::visual_context_graph::source_interval_quantity::from_source(root,"reviewed-accepted-original-pcm-span",&o["scope"],&o["sourceInterval"],o["sourceAttributes"].as_array().map(Vec::as_slice).unwrap_or(&[])).is_none_or(|q|q.denominator!=Some(rate)||q.ticks!=frames||q.guard!=0){continue;}if recording.replace((id,rate,frames)).is_some(){return Ok(Some((row,"Competing original recording extents prevent a unique interpretation.".into())));}}}}
 }
 let Some((record,rate,frames))=recording else{return Ok(Some((row,"The referenced original microphone recording no longer has an independently admitted source extent.".into())));};
 let mut observed=original.values().collect::<Vec<_>>();observed.sort_by_key(|r|r.start);regimes.sort_by_key(|r|r.start);
 let complete_observation=coverage(&observed,frames,rate);let mut verified=Vec::new();let mut member_ids=BTreeSet::new();
 for r in &regimes{if let Some(ids)=verified_episode(r,&original,&mut work,c)?{member_ids.extend(ids);verified.push(r);}}
 let complete_partition=complete_observation&&coverage(&verified,frames,rate)&&verified.iter().all(|r|r.attrs["actualOriginalNativeSignalRegimePartition"]["actualDeferredOrDiscontinuousTrajectorySampleCount"].as_u64()==Some(0));
 let mut selected=BTreeSet::from([record.to_owned()]);let mut witnesses=vec![role.clone(),json!({"actualOriginalSourceOccurrenceId":record,"actualOriginalSourceFacts":scene["occurrences"][record]["sourceFacts"],"actualOriginalAcceptedPcmFrames":frames,"actualOriginalAcceptedPcmRate":rate})];let mut rels=BTreeSet::new();
 let mut text=if exact.is_object(){"For the referenced recording".to_owned()}else{"If you mean the previous microphone observation".to_owned()};text.push_str(&format!(", the accepted PCM lasted {:.2} seconds.",frames as f64/rate as f64));
 // A short-source trajectory is summarized from its actual extrema and
 // endpoint values, not an invented class-specific answer.
 let shape=if verified.is_empty(){&observed}else{&verified};
 if !shape.is_empty(){
  let mut lo=None::<(&Span,f64)>;let mut hi=None::<(&Span,f64)>;let mut flo=None::<(&Span,f64)>;let mut fhi=None::<(&Span,f64)>;
  for r in shape{if let Some(v)=level(r.row){if lo.is_none_or(|(_,x)|v<x){lo=Some((r,v));}if hi.is_none_or(|(_,x)|v>x){hi=Some((r,v));}}if let Some(v)=centroid(r.row){if flo.is_none_or(|(_,x)|v<x){flo=Some((r,v));}if fhi.is_none_or(|(_,x)|v>x){fhi=Some((r,v));}}}
  if !verified.is_empty(){text.push_str(&format!(" The native signal partition found {} candidate regime{} in the measured sequence.",verified.len(),if verified.len()==1{""}else{"s"}));}
  if let(Some((a,x)),Some((b,y)))=(lo,hi){selected.insert(a.id.into());selected.insert(b.id.into());text.push_str(&format!(" Across the reported signal groups, normalized RMS ranged from {x:.3} at {:.2}s to {y:.3} at {:.2}s.",a.start as f64/rate as f64,b.start as f64/rate as f64));}
  if let(Some((a,x)),Some((b,y)))=(flo,fhi){selected.insert(a.id.into());selected.insert(b.id.into());text.push_str(&format!(" Their measured center of spectral energy ranged from {x:.0} Hz to {y:.0} Hz; that is frequency distribution, not a confirmed pitch or sound identity."));}
  for r in shape{if work==0{break;}work-=1;selected.insert(r.id.into());witnesses.push(json!({"actualOriginalSourceOccurrenceId":r.id,"actualOriginalSourceMeasurementSpan":r.row,"actualOriginalSourceFacts":r.occ["sourceFacts"],"actualExactSourceClockExtent":[r.start,r.end],"actualOriginalSourceMeasurementNotPhysicalSoundIdentity":true}));}
  if !verified.is_empty(){
   selected.extend(member_ids);
   for (id,r)in scene["relations"].as_object().into_iter().flatten(){if work==0{break;}work-=1;let(Some(a),Some(b))=(r["from"].as_str(),r["to"].as_str())else{continue;};if !verified.iter().any(|v|v.id==a)||!verified.iter().any(|v|v.id==b){continue;}
    if let Some(proof)=r["sourceAttributes"].as_array().into_iter().flatten().find(|a|a["actualCompatibleSignalRegimeRecurrenceCandidate"]==true&&a["actualMatchingSignalDescriptorsNotPhysicalSoundIdentity"]==true){
     rels.insert(id.to_owned());witnesses.push(json!({"actualOriginalSourceRelationId":id,"actualOriginalSourceRelation":r,"actualConditionalAcousticRegimeRecurrence":proof}));break;
    }
   }
   if !rels.is_empty(){text.push_str(" A pair of successive or recurring signal regimes have similar measured feature distributions; they need not come from the same physical sound.");}
  }
 }else{text.push_str(" The actual spectral descriptor coverage is unavailable within this grant.");}
 if !complete_observation||!complete_partition{text.push_str(" The complete measured trajectory or its regime partition remains incompletely admitted.");}
 let explicitly_structure=role["actualOriginalSignalStructureRoleWitnesses"].as_array().is_some_and(|a|!a.is_empty())&&exclusive_audio_scope(scene,cl);
 let full=exact.is_object()&&explicitly_structure&&complete_observation&&complete_partition&&work>0&&cl.modifiers.is_empty()&&original_ops.len()==1&&matches!(kind,"source-overview"|"source-meaning-and-uncertainty");
 // Exact owner source-role attributions and source-disjoint conditional
 // acoustic association are genuine shared context, not verification of
 // the sound's physical identity. They do not complete a causal query.
 if !full{
  let mut labels=BTreeSet::<String>::new();let mut negatives=BTreeSet::<String>::new();let mut candidates=BTreeSet::<String>::new();let mut transfer_support=BTreeSet::<String>::new();
  for a in scene["occurrences"][record]["sourceAttributes"].as_array().into_iter().flatten(){
   if work==0{break;}work-=1;
   let correction=&a["actualOwnerAttributedSourceRoleCorrection"];
   if correction["actualOriginalSourceOccurrenceId"]==record.as_str()&&correction["actualOriginalSourceOccurrenceRoot"]==root&&correction["actualEphemeralSourceRoleAttributionOnly"]==true&&correction["actualOriginalSourceRoleAttributionNotPhysicalClassTruth"]==true{
    if let Some(role)=correction["actualOwnerAttributedRolePhrase"].as_str(){if correction["actualOwnerAttributedRoleNegativePolarity"]==true{negatives.insert(role.into());}else{labels.insert(role.into());}witnesses.push(json!({"actualOriginalSourceOccurrenceId":record,"actualExactOwnerAttributedAcousticRole":correction,"actualOwnerIdentificationNotObservedSoundClass":true}));}
   }
   let transfer=&a["actualEphemeralAcousticRolePatternTransferCandidate"];
   if transfer["schema"]=="asterion.control.native-lease-local-acoustic-role-pattern-transfer/1"&&transfer["actualCandidateOriginalAcousticSource"]["actualOriginalSourceOccurrenceId"]==record.as_str()&&transfer["actualCandidateOriginalAcousticSource"]["actualOriginalAcceptedPcmSha256"]==pin&&transfer["actualOriginalSourceEvidenceConditionalRoleAssociation"]==true&&transfer["physicalSoundClassOrSpeakerIdentityEstablished"]==false&&transfer["durableKnowledgeOrTrainingAuthorized"]==false{
    let support=transfer["actualIndependentPositiveOwnerAttributions"].as_array().into_iter().flatten().chain(transfer["actualIndependentExplicitNegativeOwnerAttributions"].as_array().into_iter().flatten()).filter_map(|e|e["actualAcousticSourceDescriptor"]["actualOriginalSourceOccurrenceId"].as_str()).collect::<BTreeSet<_>>();
    if support.is_empty()||support.iter().any(|id|!valid(&scene["occurrences"][*id])){continue;}
    transfer_support.extend(support.into_iter().map(str::to_owned));candidates.extend(transfer["actualOwnerAttributedRolePhraseAlternatives"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));witnesses.push(json!({"actualOriginalSourceOccurrenceId":record,"actualConditionalIndependentOwnerAttributedAcousticPatternAssociation":transfer,"actualPhysicalSoundIdentityNotEstablished":true}));
   }
  }
  if !labels.is_empty(){text.push_str(&format!(" Your earlier identification of this exact recording was {}.",labels.iter().map(|v|format!("‘{v}’")).collect::<Vec<_>>().join(" or ")));}
  if !negatives.is_empty(){text.push_str(&format!(" You also explicitly excluded {}.",negatives.iter().map(|v|format!("‘{v}’")).collect::<Vec<_>>().join(" or ")));}
  if !candidates.is_empty(){text.push_str(&format!(" From independently owner-labelled earlier recordings and explicit opposing examples, similar measured source patterns suggest {} as a possible association. This is not an independently verified sound classification.",candidates.iter().map(|v|format!("‘{v}’")).collect::<Vec<_>>().join(" or ")));}
  row["actualOwnerAttributedAcousticPatternTransferSupportOccurrenceIds"]=json!(transfer_support);selected.extend(transfer_support);
 }
 if !full{text.push_str(" These are actual signal observations. I cannot establish the physical sound cause, speaker, identity, or any unobserved event from them.");}
 row["actualSelectedSourceOccurrenceIds"]=json!(selected);row["actualSelectedSourceRelationIds"]=json!(rels);row["actualOriginalSourceWitnesses"]=json!(witnesses);row["actualCompleteOriginalAcousticDescriptorCoverage"]=json!(complete_observation);row["actualCompleteConditionalRegimePartitionEvidence"]=json!(complete_partition);row["actualSourceObligationState"]=json!(if full{"source-qualified"}else{"unresolved"});
 if full{if let Some((_,w))=cl.qualified.iter().find(|(n,_)|super::kind(**n)==kind){row["actualIntentAdmissionQualification"]=json!("source-structural-lexical-operation-candidate");row["actualOriginalOperationConceptEvidence"]=json!(w);}else{row["actualSourceObligationState"]=json!("unresolved");}}
 Ok(Some((row,text)))
}
