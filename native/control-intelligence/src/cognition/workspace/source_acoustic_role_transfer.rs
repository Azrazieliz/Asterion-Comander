//! Lease-local acquisition of conditional acoustic source-role associations
//! from actually independent owner-attributed recordings. This never fits
//! on an assistant's own labels, treats unannotated material as negative,
//! identifies a physical sound/person or promotes live data into Knowledge.
//! Sound descriptors and the existing shared owner-correction records are
//! re-opened each time their exact original source authority is available.
use super::*;
use super::super::source_signal_episode;
#[derive(Clone)]
struct Profile{root:String,id:String,pcm:String,contract:String,descriptor:String,coordinate:Vec<f64>,refs:Vec<SourceRef>}
#[derive(Clone)]struct Example{profile:Profile,claim:Value,role:String,negative:bool}
fn profile(scene:&Scene,s:&Interaction,id:&str,work:&mut u64,c:&AtomicBool)->Result<Option<Profile>,String>{
 let Some(o)=scene.occurrences.get(id)else{return Ok(None);};
 if o.observation_kind!="reviewed-accepted-original-pcm-span"||o.source_facts.is_empty(){return Ok(None);}
 let root=&o.source_root;let Some((_,facts))=s.evidence.original_voice_facts().chain(s.evidence.original_untranscribed_acoustic_facts()).find(|(r,_)|*r==root)else{return Ok(None);};
 let exact=|f:&&Fact|!f.atom.negative&&f.valid.contains(s.time)&&f.sources.as_slice()==[root.as_str()]&&f.atom.arguments.first()==Some(&json!(root))&&f.atom.arguments.len()==2;
 let Some(capture)=facts.iter().filter(exact).find(|f|f.epistemic==Epistemic::Observed&&matches!(f.atom.predicate.as_str(),"preview_reviewed_foreground_pcm_capture_receipt"|"elysium_actual_untranscribed_foreground_acoustic_observation"))else{return Ok(None);};
 let body=&capture.atom.arguments[1];let pcm=&body["actualForegroundPcmCaptureReceipt"];
 let (structure,fact)=if root.starts_with("reviewed-elysium-acoustic:"){
  let observation=&body["actualOriginalUntranscribedAcousticObservation"];
  if observation["schema"]!="asterion.control.native-untranscribed-acoustic-observation/1"||!crate::voice::source_acoustic_structure::valid(&observation["actualOriginalAcousticStructureReceipt"],pcm,&observation["actualFinalSourceIdentity"]){return Ok(None);}
  (&observation["actualOriginalAcousticStructureReceipt"],capture)
 }else{
  let Some(candidate)=facts.iter().filter(exact).find(|f|f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt"&&f.epistemic==Epistemic::Hypothesis)else{return Ok(None);};let rec=&candidate.atom.arguments[1];let revision=&rec["actualNativeAcousticPrefixRevision"];
  if !crate::cognition::workspace::source_native_voice_revision::validated(revision,pcm,rec){return Ok(None);}
  (&revision["actualOriginalAcousticStructureReceipt"],candidate)
 };
 if structure["schema"]!="asterion.control.native-original-pcm-acoustic-structure/1"{return Ok(None);}
 let(Some(sha),Some(rate),Some(frames),Some(window),Some(fft))=(pcm["actualPcm16LittleEndianSha256"].as_str(),pcm["actualSampleRateHz"].as_u64(),pcm["actualAcceptedPcmFrameCount"].as_u64(),structure["actualAnalysisWindowSourceFrames"].as_u64(),structure["actualSpectralFftSize"].as_u64())else{return Ok(None);};
 let Some(interval)=o.source_interval.as_ref()else{return Ok(None);};let Scope::Clock{units,clock}=&o.scope else{return Ok(None);};
 if units!="accepted-pcm-frame"||interval.start!=0||u64::try_from(interval.end).ok()!=Some(frames)||interval.guard!=0||clock!=&fingerprint(&("actual-accepted-pcm-relative-frame-domain/1",root,sha,rate,frames)){return Ok(None);}
 let edges=structure["actualOriginalFrequencyBandEdgesHz"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<Vec<_>>();if edges.len()<2||window==0||frames/window==0||structure["actualAnalyzedCompleteSourceFrames"]!=frames/window*window{return Ok(None);}
 let mut bands=vec![0u64;edges.len()-1];let(mut power,mut windows,mut flux,mut flux_n,mut mean,mut square)=(0u64,0u64,0u64,0u64,0.,0.);
 for row in structure["actualOriginalAcousticStructureSpans"].as_array().into_iter().flatten(){
  stop(c)?;if *work==0{return Ok(None);}*work-=1;
  let(Some(n),Some(rms),Some(f),Some(k))=(row["actualCompleteAnalysisWindowCount"].as_u64(),row["actualDcRemovedMeanSquareSumNanounits"].as_u64(),row["actualAdjacentSpectralDistributionDifferenceSumPpm"].as_u64(),row["actualAdjacentAnalysisComparisonCount"].as_u64())else{return Ok(None);};
  if n==0{return Ok(None);}let values=row["actualPerBandSpectralPowerSumNanounits"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<Vec<_>>();if values.len()!=bands.len(){return Ok(None);}
  for(i,v)in values.into_iter().enumerate(){bands[i]+=v;}power+=rms;windows+=n;flux+=f;flux_n+=k;
  let level=(1.+rms as f64/n as f64).ln()/1e9_f64.ln_1p();mean+=level*n as f64;square+=level*level*n as f64;
 }
 if windows!=frames/window||flux_n==0{return Ok(None);}let total=bands.iter().sum::<u64>();
 // No shape or role inference from absent signal power. This descriptor is
 // source-rate-calibrated spectral distribution and coarse time variation,
 // not raw waveform, phase, pitch trajectory, speaker or biometric model.
 if total==0||power==0{return Ok(None);}
 let log_power=(1.+total as f64/windows as f64).ln()/4e9_f64.ln_1p();let mut coordinate=bands.iter().map(|p|(*p as f64/total as f64).sqrt()*log_power).collect::<Vec<_>>();
 coordinate.push(mean/windows as f64);coordinate.push((square/windows as f64-(mean/windows as f64).powi(2)).max(0.).sqrt());
 coordinate.push(flux as f64/(flux_n as f64*2e6));
 // Recording durations and exact sample clocks are retained separately in
 // the source proof; do not identify sound classes by arbitrary recording
 // boundary duration or an audio-device clock origin.
 let contract=fingerprint(&json!(["native-conditional-acoustic-role-descriptor/1",rate,window,fft,edges,structure["actualDcRemovedChannelAverageHannSpectrum"]]));
 let mut refs=o.source_facts.clone();let lookup=Facts::new(s);refs.extend(lookup.refs([fact.id.clone()],&BTreeSet::from([root.clone()])));refs.sort();refs.dedup();if refs.is_empty(){return Ok(None);}
 Ok(Some(Profile{root:root.clone(),id:id.into(),pcm:sha.into(),contract,descriptor:fingerprint(structure),coordinate,refs}))
}
fn profile_receipt(p:&Profile)->Value{json!({"actualOriginalRecordingSourceRoot":p.root,"actualOriginalSourceOccurrenceId":p.id,"actualOriginalAcceptedPcmSha256":p.pcm,"actualOriginalAcousticStructureReceiptSha256":p.descriptor,"actualComparableNativeAcousticDescriptorContract":p.contract,"actualSourceCoordinateVector":p.coordinate,"actualOriginalSourceFactReferences":p.refs})}
fn claim_receipt(e:&Example)->Value{json!({"actualOwnerAttributedNativeRole":e.role,"actualNegativeOwnerAttribution":e.negative,"actualOriginalRoleCorrectionId":e.claim["actualSourceRoleCorrectionId"],"actualOriginalOwnerUtteranceSource":e.claim["actualOriginalOwnerUtteranceSource"],"actualOriginalOwnerUtteranceSha256":e.claim["actualOriginalOwnerUtteranceSha256"],"actualOriginalOwnerRoleWitness":e.claim["actualExactOriginalOwnerRoleWitness"],"actualAcousticSourceDescriptor":profile_receipt(&e.profile)})}
fn role_key(s:&Interaction,row:&Value,role:&str,work:&mut u64,memory:u64,c:&AtomicBool)->Result<String,String>{
 let ids=row["actualExactOriginalOwnerRoleWitness"]["actualExactSharedOriginalSourceConceptIds"].as_array().map(Vec::as_slice).unwrap_or(&[]);if ids.len()==1{if let Some(id)=ids[0].as_str(){return Ok(format!("native-original-lexical-concept:{id}"));}}
 if *work==0{return Ok(format!("exact-native-owner-role:{}",token(role).join(" ")));}*work-=1;stop(c)?;
 let language=row["actualOriginalOwnerRoleLanguage"].as_str().unwrap_or(&s.language);
 if matches!(language,"en"|"auto"){
  let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/8);
  match bank.original_candidates(role,"n",c){Ok(r)if r.len()==1=>return Ok(format!("native-original-lexical-concept:{}",r.keys().next().unwrap())),Err(e)if !e.starts_with("E_RESOURCE")=>return Err(e),_=>{}}
 }else if matches!(language,"fr"|"de"|"ja"){
  if let Some(raw)=row["actualExactOriginalOwnerRoleWitness"]["actualOriginalOwnerRoleSurface"].as_str(){
   let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/8);
   match foreign.english_senses(language,raw,Some("n"),c){Ok(r)=>{let ids=r.iter().filter(|v|v["exactSharedOriginalIli"]==true).filter_map(|v|v["englishSourceSynset"].as_str()).collect::<BTreeSet<_>>();if ids.len()==1{return Ok(format!("native-original-lexical-concept:{}",ids.iter().next().unwrap()));}},Err(e)if !e.starts_with("E_RESOURCE")&&!e.starts_with("E_SOURCE")=>return Err(e),_=>{}}
  }
 }
 Ok(format!("exact-native-owner-role:{}",token(role).join(" ")))
}
/// Only a source-disjoint positive/negative comparison from independently
/// stated same-role examples may propose a similar source association.
/// Positive leave-one-original-source-out radius and explicit-negative
/// separation are computed from the actual current valid examples.
fn candidate(target:&Profile,positive:&[&Example],negative:&[&Example],work:&mut u64,c:&AtomicBool)->Result<Option<Value>,String>{
 if positive.len()<2||negative.is_empty(){return Ok(None);}let owner_sources=positive.iter().chain(negative).filter_map(|e|e.claim["actualOriginalOwnerUtteranceSource"].as_str()).collect::<BTreeSet<_>>();if owner_sources.len()!=positive.len()+negative.len(){return Ok(None);}
 let mut radius=0f64;let mut negative_floor=f64::INFINITY;let mut held=Vec::new();
 for p in positive{
  let(mut similar,mut contrary)=(f64::INFINITY,f64::INFINITY);
  for q in positive.iter().filter(|q|q.profile.pcm!=p.profile.pcm){stop(c)?;if *work==0{return Ok(None);}*work-=1;let Some(d)=source_signal_episode::distance(&p.profile.coordinate,&q.profile.coordinate)else{return Ok(None);};similar=similar.min(d);}
  for q in negative{stop(c)?;if *work==0{return Ok(None);}*work-=1;let Some(d)=source_signal_episode::distance(&p.profile.coordinate,&q.profile.coordinate)else{return Ok(None);};contrary=contrary.min(d);}
  if !similar.is_finite()||!contrary.is_finite()||similar>=contrary{return Ok(None);}radius=radius.max(similar);negative_floor=negative_floor.min(contrary);
  held.push(json!({"actualIndependentlyAttributedPositiveOriginalRoot":p.profile.root,"actualLeaveOneSourceOutNearestOtherPositiveSquaredDistance":similar,"actualNearestExplicitNegativeSquaredDistance":contrary}));
 }
 if radius>=negative_floor{return Ok(None);}
 let(mut dpos,mut dneg)=(f64::INFINITY,f64::INFINITY);for p in positive{stop(c)?;if *work==0{return Ok(None);}*work-=1;let Some(d)=source_signal_episode::distance(&target.coordinate,&p.profile.coordinate)else{return Ok(None);};dpos=dpos.min(d);}
 for p in negative{stop(c)?;if *work==0{return Ok(None);}*work-=1;let Some(d)=source_signal_episode::distance(&target.coordinate,&p.profile.coordinate)else{return Ok(None);};dneg=dneg.min(d);}
 if dpos>radius||dneg<=dpos{return Ok(None);}
 let phrases=positive.iter().map(|p|p.role.clone()).collect::<BTreeSet<_>>();
 Ok(Some(json!({"schema":"asterion.control.native-lease-local-acoustic-role-pattern-transfer/1","actualCandidateOriginalAcousticSource":profile_receipt(target),"actualOwnerAttributedRolePhraseAlternatives":phrases,"actualIndependentPositiveOwnerAttributions":positive.iter().map(|r|claim_receipt(r)).collect::<Vec<_>>(),"actualIndependentExplicitNegativeOwnerAttributions":negative.iter().map(|r|claim_receipt(r)).collect::<Vec<_>>(),"actualLeaveOneOriginalSourceOutComparisons":held,"actualObservedPositiveSourceDisjointRadius":radius,"actualObservedExplicitNegativeSeparationFloor":negative_floor,"actualCandidateNearestPositiveSquaredDistance":dpos,"actualCandidateNearestExplicitNegativeSquaredDistance":dneg,"actualOriginalSourceEvidenceConditionalRoleAssociation":true,"physicalSoundClassOrSpeakerIdentityEstablished":false,"independentSemanticQualificationEstablished":false,"durableKnowledgeOrTrainingAuthorized":false,"newCaptureOrExternalExecutionAuthorized":false})))
}
pub(super) fn apply(scene:&mut Scene,s:&Interaction,goal:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let Some(lease)=crate::cognition::workspace::meaning_context::ephemeral_elysium_context(s)else{return Ok(Value::Null);};
 let claims=source_scene_owner_roles::ephemeral_acoustic_attributions(s);if claims.len()<3{return Ok(Value::Null);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut work=grant["work"].as_u64().unwrap_or(4096)/8;
 let mut profiles=BTreeMap::<String,Profile>::new();let mut role_keys=BTreeMap::<(String,String,String),String>::new();let mut cohorts=BTreeMap::<(String,String),Vec<Example>>::new();
 for claim in claims{stop(c)?;if work==0{break;}work-=1;let(Some(id),Some(role))=(claim["actualOriginalSourceOccurrenceId"].as_str(),claim["actualOwnerAttributedRolePhrase"].as_str())else{continue;};
  let Some(o)=scene.occurrences.get(id)else{continue;};if o.observation_kind!="reviewed-accepted-original-pcm-span"||claim["actualExactOriginalSourceOccurrenceDigest"]!=fingerprint(&json!([o.source_root,o.source_node,o.scope,o.source_facts,o.normalized_bounds,o.source_interval])){continue;}
  if !profiles.contains_key(id){if let Some(p)=profile(scene,s,id,&mut work,c)?{profiles.insert(id.into(),p);}}
  let Some(p)=profiles.get(id)else{continue;};let lookup=(claim["actualOriginalOwnerRoleLanguage"].as_str().unwrap_or(&s.language).to_owned(),role.to_owned(),claim["actualExactOriginalOwnerRoleWitness"]["actualExactSharedOriginalSourceConceptIds"].to_string());let key=if let Some(v)=role_keys.get(&lookup){v.clone()}else{let v=role_key(s,&claim,role,&mut work,memory,c)?;role_keys.insert(lookup,v.clone());v};cohorts.entry((p.contract.clone(),key)).or_default().push(Example{profile:p.clone(),role:role.to_owned(),negative:claim["actualOwnerAttributedRoleNegativePolarity"]==true,claim});
 }
 let selected=&goal["actualOriginalAcousticReadSourceSelections"];let mut roots=BTreeSet::<String>::new();
 if selected["schema"]=="asterion.control.native-original-audio-read-scope/2"&&selected["actualOriginalObjectiveSource"]==s.source&&selected["actualOriginalObjectiveSha256"]==asterion_store::persistence::hash(s.text.as_bytes()){
  for row in selected["actualOriginalAudioReadScopes"].as_array().into_iter().flatten(){let source=if row["actualOriginalAudioSourceSelection"].is_object(){&row["actualOriginalAudioSourceSelection"]}else{&row["actualConditionalOriginalAudioSourceSelection"]};if let Some(root)=source["actualSelectedOriginalVoiceSourceRoot"].as_str(){roots.insert(root.into());}}
 }
 // An unsolicited microphone transport utterance is never automatically
 // classified as an environmental sound. The latest actual untranscribed
 // source may have a conditional observation candidate in this same lease.
 if roots.is_empty(){if let Some((_,r))=s.evidence.original_untranscribed_acoustic_facts().filter_map(|(root,fs)|fs.iter().find(|f|f.epistemic==Epistemic::Observed&&f.atom.predicate=="elysium_actual_untranscribed_foreground_acoustic_observation").and_then(|f|f.atom.arguments.get(1)).and_then(|b|b["actualForegroundPcmCaptureReceipt"]["actualCaptureClosedElapsedMs"].as_u64()).map(|t|(t,root))).max(){roots.insert(r.into());}}
 let targets=scene.occurrences.values().filter(|o|o.observation_kind=="reviewed-accepted-original-pcm-span"&&roots.contains(&o.source_root)).map(|o|o.id.clone()).collect::<Vec<_>>();let mut output=Vec::new();let mut resident=0u64;
 for id in targets{stop(c)?;if work==0{break;}if !profiles.contains_key(&id){if let Some(p)=profile(scene,s,&id,&mut work,c)?{profiles.insert(id.clone(),p);}}
  let Some(target)=profiles.get(&id)else{continue;};
  for ((contract,role_key),examples)in &cohorts{if contract!=&target.contract||examples.iter().any(|e|e.profile.pcm==target.pcm){continue;}
   // Same PCM cannot count twice as independent supervision. Opposite
   // labels of the same original signal remain a conflict, not a vote.
   let mut distinct=BTreeMap::<String,Vec<&Example>>::new();for e in examples{distinct.entry(e.profile.pcm.clone()).or_default().push(e);}
   let mut positive=vec![];let mut negative=vec![];let mut conflicts=vec![];for (pin,es)in distinct{if es.iter().any(|e|e.negative)&&es.iter().any(|e|!e.negative){conflicts.push(pin);continue;}let e=es[0];if e.negative{negative.push(e);}else{positive.push(e);}}
   if !conflicts.is_empty(){continue;}
   let Some(mut proof)=candidate(target,&positive,&negative,&mut work,c)?else{continue;};proof["actualNativeRoleConceptIdentity"]=json!(role_key);proof["actualEphemeralElysiumSourcePacketLease"]=json!(lease);
   let size=crate::cognition::engineering::resident_bytes(&proof)?.saturating_mul(2);if resident.saturating_add(size)>memory/12{continue;}resident+=size;
   if let Some(o)=scene.occurrences.get_mut(&id){o.source_attributes.push(json!({"actualEphemeralAcousticRolePatternTransferCandidate":proof,"actualConditionalLearnedSourceAssociationNotPhysicalClass":true}));}
   // Do not install a durable concept or represent this proximity as
   // independently observed identity. The ordinary source meaning answer
   // consumes the complete conditional proof with its owner attributions.
   output.push(proof);
  }
 }
 Ok(json!({"schema":"asterion.control.native-ephemeral-acoustic-role-pattern-context/1","actualEphemeralElysiumSourcePacketLease":lease,"actualIndependentSourceRoleCohortCount":cohorts.len(),"actualConditionalSourceRoleAssociationCandidates":output,"durableKnowledgeOrTrainingAuthorized":false,"physicalSoundClassOrSpeakerIdentityEstablished":false,"newCaptureOrExternalExecutionAuthorized":false}))
}
