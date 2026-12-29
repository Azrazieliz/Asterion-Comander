//! An interruption is a native event in the *same* dialogue and perception
//! state, including the period before a response exists. A canceled native
//! computation is not a completed interpretation, and a final accepted
//! acoustic input remains an independently admitted candidate, not an
//! asserted speech fact or a command to repeat.
use super::*;
const SCHEMA:&str="asterion.control.native-forming-response-transition/1";
const RETAINED:&str="nativeLiveInterruptedReadOnlyObjectives";
fn digest(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn exact(v:&str)->String{asterion_store::persistence::hash(v.as_bytes())}
fn stopped(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native forming-response transition".into())}else{Ok(())}}
fn row_live(f:&Fact,root:&str,s:&Interaction)->bool{!f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root&&f.atom.arguments.len()==2&&f.atom.arguments[0]==root}
fn reference(root:&str,f:&Fact)->Option<Value>{Some(json!({"sourceRoot":root,"sourceFactId":f.id,"sourceFactDigest":asterion_store::persistence::hash(&serde_json::to_vec(f).ok()?)}))}
/// The host projects only a selected, source-bound native meaning from its
/// already validated volatile checkpoint. Reopen all original dependencies
/// and the exact still-active source/model scope before treating this as a
/// conditional earlier meaning. No prior computation or answer is complete.
fn accepted_frontier(s:&Interaction,interruption:&Value,prior:&Value)->Option<Value>{
 let f=&interruption["actualInterruptedNativeSemanticFrontier"];if f["schema"]!="asterion.control.interrupted-native-semantic-frontier/1"||f["actualOriginalSource"]!=prior["actualNativeUtteranceSource"]||f["actualOriginalInputSha256"]!=prior["actualRecognitionCandidateTextSha256"]||f["actualOriginalNativeModelRevision"]!=s.model["revision"]||f["actualOriginalSourcePacketLease"].as_str()!=s.evidence.source_packet_lease()||f["actualNativeMeaningWitnessedInCheckpoint"]!=true||f["actualPriorAnswerCompletedOrAuthorized"]!=false||f["newCaptureOrExternalExecutionAuthorized"]!=false{return None;}
 let mut roots=meaning_context::roots(s);roots.extend(s.evidence.roots().map(str::to_owned));roots.insert(prior["actualNativeUtteranceSource"].as_str()?.into());
 let dependencies=f["actualOriginalSourceDependencies"].as_array()?;if dependencies.is_empty()||dependencies.iter().any(|r|r.as_str().is_none_or(|r|!roots.contains(r))){return None;}
 let meaning=&f["actualConditionalTypedNativeMeaning"];let atoms:Vec<Atom>=serde_json::from_value(meaning["atoms"].clone()).ok()?;if atoms.is_empty()||!meaning["act"].is_string()||atoms.iter().any(|a|a.validate(false).is_err()){return None;}
 Some(json!({"actualEarlierNativeCheckpointDigest":f["actualOriginalNativeCheckpointDigest"],"actualEarlierNativeSelectedMeaningSha256":f["actualSelectedNativeMeaningSha256"],"actualEarlierNativeSourceDependencies":dependencies,"actualEarlierNativeModelRevision":f["actualOriginalNativeModelRevision"],"actualConditionalTypedNativeMeaning":meaning,"actualCompleteEarlierReadOnlyObjectiveCandidate":f["actualCompleteEarlierReadOnlyObjectiveCandidate"],"actualHostProjectedPreviouslySelectedMeaningNotReparsedTranscript":true,"priorAnswerOrExecutionEstablished":false}))
}
/// Exact original accepted candidate pair and host clock, distinct from
/// the inferred meaning. The current recognition remains the only input
/// accepted for ordinary dispatch, and the previous candidate only context.
pub(super) fn current_context(s:&Interaction)->Value{
 let Ok(delivery)=meaning_context::current_voice_delivery(s)else{return Value::Null;};let interruption=&delivery["actualPriorReplyInterruption"];
 if interruption["actualNativeInterruptedHostStage"]!="forming-response"{return Value::Null;}
 let(Some(a),Some(b),Some(at))=(interruption["actualPreviousReviewedVoiceSourceRoot"].as_str(),delivery["actualVoiceSourceRoot"].as_str(),interruption["actualOwnerInterruptionElapsedMs"].as_u64())else{return Value::Null;};
 if a==b{return Value::Null;}
 let mut records=Vec::new();
 for root in [a,b]{
  let Some((_,facts))=s.evidence.original_visual_facts().find(|(k,_)|*k==root)else{return Value::Null;};
  let Some(p)=facts.iter().find(|f|row_live(f,root,s)&&f.epistemic==crate::cognition::semantic::Epistemic::Observed&&f.atom.predicate=="preview_reviewed_foreground_pcm_capture_receipt")else{return Value::Null;};
  let Some(r)=facts.iter().find(|f|row_live(f,root,s)&&f.epistemic==crate::cognition::semantic::Epistemic::Hypothesis&&f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt")else{return Value::Null;};
  let body=&p.atom.arguments[1];let pcm=&body["actualForegroundPcmCaptureReceipt"];let rec=&r.atom.arguments[1];
  let Some(text)=rec["actualRecognitionCandidateText"].as_str().filter(|v|!v.trim().is_empty())else{return Value::Null;};
  if rec["actualRecognitionCandidateTextSha256"]!=exact(text)||rec["speechRecognitionTruthOrGeneralCompetenceEstablished"]!=false||rec["speakerIdentityEstablished"]!=false||rec["actualAcceptedNativeRecognitionDispatch"]!=true{return Value::Null;}
  let(Some(pr),Some(rr))=(reference(root,p),reference(root,r))else{return Value::Null;};
  records.push((body,pcm,rec,pr,rr));
 }
 let (ap,ac,ar,arp,arr)=&records[0];let(bp,bc,br,brp,brr)=&records[1];
 if !["actualCaptureGeneration","reviewedFrozenOriginalRasterRoot","actualFrozenPreviewElapsedMs","actualNativeWidth","actualNativeHeight"].iter().all(|k|!ap[*k].is_null()&&ap[*k]==bp[*k])||
  ac["actualNativeVoiceTurnEpoch"]!=interruption["actualPreviousHostVoiceTurnEpoch"]||ar["actualRecognitionCandidateTextSha256"]!=interruption["actualInterruptedPriorCandidateInputSha256"]||
  ar["actualNativeUtteranceSource"]==s.source||br["actualNativeUtteranceSource"]!=s.source||br["actualRecognitionCandidateText"]!=s.text||
  ac["actualCaptureClosedElapsedMs"].as_u64().is_none_or(|t|t>at)||bc["actualCaptureOpenedElapsedMs"].as_u64().is_none_or(|t|t<at){return Value::Null;}
 // Only independently reviewed endpoint measurements within the
 // same exact host-source lease can revise the temporal visual context.
 // A changed pair proves sampled endpoints, not the instant/cause or
 // what either candidate speaker was referring to.
 let mut visual=Vec::new();let mut roots=BTreeSet::from([a.to_owned(),b.to_owned()]);
 let earlier_closed=ac["actualCaptureClosedElapsedMs"].as_u64().unwrap_or(at);let current_closed=bc["actualCaptureClosedElapsedMs"].as_u64().unwrap_or(at);
 for(root,fs)in s.evidence.original_visual_facts(){
  if !root.starts_with("reviewed-preview:"){continue;}
  let Some(f)=fs.iter().find(|f|row_live(f,root,s)&&f.epistemic==crate::cognition::semantic::Epistemic::Observed&&f.atom.predicate=="preview_original_same_lease_clock_receipt")else{continue;};
  let body=&f.atom.arguments[1];if !["actualCaptureGeneration","reviewedFrozenOriginalRasterRoot","actualFrozenPreviewElapsedMs","actualNativeWidth","actualNativeHeight"].iter().all(|k|body[*k]==ap[*k]){continue;}
  let(Some(lo),Some(hi),Some(x),Some(y))=(body["actualEarlierPreviewElapsedMs"].as_u64(),body["actualLaterPreviewElapsedMs"].as_u64(),body["actualEarlierSampledRgbSha256"].as_str(),body["actualLaterSampledRgbSha256"].as_str())else{continue;};
  if lo>=hi||hi<earlier_closed||lo>current_closed{continue;}
  let Some(r)=reference(root,f)else{continue;};roots.insert(root.to_owned());
  visual.push(json!({"actualReviewedVisualSourceRoot":root,"actualExactSameLeaseEndpointSourceReference":r,"actualOriginalEarlierAndLaterSampledRasterSha256":[x,y],"actualOriginalEndpointHostElapsedMs":[lo,hi],
   "actualEndpointRasterPinChanged":x!=y,"actualInterruptionWithinObservedEndpointInterval":lo<=at&&at<=hi,
   "physicalEventCauseIdentityOrChangeInstantEstablished":false}));
 }
 let native_frontier=accepted_frontier(s,interruption,ar);if let Some(f)=&native_frontier{roots.extend(f["actualEarlierNativeSourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
 let mut out=json!({"schema":SCHEMA,"actualOriginalInterruptedGoalSource":ar["actualNativeUtteranceSource"],"actualPreviousReviewedVoiceSourceRoot":a,"actualCurrentReviewedVoiceSourceRoot":b,
  "actualExactPreviousRecognitionCandidateSha256":ar["actualRecognitionCandidateTextSha256"],"actualExactCurrentRecognitionCandidateSha256":br["actualRecognitionCandidateTextSha256"],
  "actualCurrentForegroundInterruptionReceipt":interruption,"actualAuthenticatedInterruptedNativeSemanticFrontier":native_frontier,"actualOriginalSourceFactReferences":[arp,arr,brp,brr],
  "actualOriginalSourceRoots":roots,"actualRelevantReviewedVisualEndpointTransitions":visual,"actualOriginalSameLeaseHostEventOrderMs":[ac["actualCaptureClosedElapsedMs"],at,bc["actualCaptureOpenedElapsedMs"]],
  "actualInterruptedPriorInterpretationOrAnswerCompletionEstablished":false,"actualInterruptingPersonOrSpokenWordsEstablished":false,"newCaptureOrExternalExecutionAuthorized":false});
 out["actualInterruptedNativeSemanticFrontierDigest"]=json!(digest(&out));out
}
/// Retain only the prior *native-selected complete read-only* frontier, never
/// a guessed interpretation of a canceled input or a previous answer. This
/// permits an intervening independent conversation without turning the old
/// task into an automatic action. Every source fact is reopened on reuse.
fn retained_records(s:&Interaction)->Vec<Value>{
 let Some(lease)=s.evidence.source_packet_lease()else{return vec![];};if !s.source.starts_with("transient:"){return vec![];}
 let mut live=meaning_context::roots(s);live.extend(s.evidence.roots().map(str::to_owned));live.insert(s.source.clone());
 let mut records=vec![];
 for row in s.discourse[RETAINED].as_array().into_iter().flatten(){let body=&row["body"];let w=&body["context"];
  if row["digest"]!=digest(body)||body["actualLiveSourcePacketLease"]!=lease||body["actualProjectIdentity"]!=json!(meaning_context::project_identity(s))||body["actualOriginalNativeModelRevision"]!=s.model["revision"]||body["previousAnswerOrExecutionEstablished"]!=false||w["schema"]!=SCHEMA||w["actualAuthenticatedInterruptedNativeSemanticFrontier"]["actualCompleteEarlierReadOnlyObjectiveCandidate"]!=true||canonical(&w["actualAuthenticatedInterruptedNativeSemanticFrontier"]["actualConditionalTypedNativeMeaning"]).is_none(){continue;}
  let mut exact=w.clone();if let Some(o)=exact.as_object_mut(){o.remove("actualInterruptedNativeSemanticFrontierDigest");}if w["actualInterruptedNativeSemanticFrontierDigest"]!=digest(&exact){continue;}
  // Earlier interrupted input may never have reached the common graph;
  // only its actual independently accepted source receipt can supply that
  // source identity, not caller-provided historical text.
  let mut current_roots=live.clone();let Some(references)=w["actualOriginalSourceFactReferences"].as_array().filter(|v|v.len()==4)else{continue;};let mut valid=true;
  for r in references{let Some(root)=r["sourceRoot"].as_str()else{valid=false;break;};let Some((_,facts))=s.evidence.original_visual_facts().find(|(k,_)|*k==root)else{valid=false;break;};let Some(f)=facts.iter().find(|f|row_live(f,root,s)&&reference(root,f).as_ref()==Some(r))else{valid=false;break;};
   if f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt"{let rec=&f.atom.arguments[1];if let Some(source)=rec["actualNativeUtteranceSource"].as_str().filter(|v|v.starts_with("transient:")&&rec["actualAcceptedNativeRecognitionDispatch"]==true){current_roots.insert(source.to_owned());}}
  }
  if !valid||w["actualOriginalSourceRoots"].as_array().is_none_or(|v|v.is_empty()||v.iter().any(|r|r.as_str().is_none_or(|x|!current_roots.contains(x)))){continue;}
  records.push(row.clone());
 }
 records
}
fn store_retained(s:&mut Interaction,w:&Value,grant:&Value)->Result<(),String>{
 let Some(lease)=s.evidence.source_packet_lease().map(str::to_owned)else{return Ok(());};let frontier=&w["actualAuthenticatedInterruptedNativeSemanticFrontier"];
 if !s.source.starts_with("transient:")||frontier["actualCompleteEarlierReadOnlyObjectiveCandidate"]!=true||canonical(&frontier["actualConditionalTypedNativeMeaning"]).is_none(){return Ok(());}
 let mut rows=retained_records(s);rows.retain(|r|r["body"]["context"]["actualOriginalInterruptedGoalSource"]!=w["actualOriginalInterruptedGoalSource"]);
 let body=json!({"schema":"asterion.control.live-interrupted-read-only-objective/1","actualLiveSourcePacketLease":lease,"actualProjectIdentity":meaning_context::project_identity(s),"actualOriginalNativeModelRevision":s.model["revision"],"context":w,"previousAnswerOrExecutionEstablished":false});rows.push(json!({"digest":digest(&body),"body":body}));
 let budget=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/48;
 // Retain original existing records rather than silently erase another
 // outstanding objective to make this latest one appear unique.
 if crate::cognition::engineering::resident_bytes(&json!(rows))?.saturating_mul(2)<=budget{s.discourse[RETAINED]=json!(rows);}Ok(())
}
fn forget_retained(s:&mut Interaction,w:&Value){let mut rows=retained_records(s);rows.retain(|r|r["body"]["context"]["actualOriginalInterruptedGoalSource"]!=w["actualOriginalInterruptedGoalSource"]);s.discourse[RETAINED]=json!(rows);}
pub(super) fn surviving_after_retraction(s:&Interaction,removed:&BTreeSet<String>)->BTreeMap<String,Value>{let rows=retained_records(s).into_iter().filter(|r|super::super::source_presence_state::value_disjoint(r,removed)).collect::<Vec<_>>();let mut out=BTreeMap::new();if !rows.is_empty(){out.insert(RETAINED.into(),json!(rows));}out}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut out=BTreeSet::new();for row in retained_records(s){let w=&row["body"]["context"];out.extend(w["actualOriginalSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));if let Some(source)=w["actualOriginalInterruptedGoalSource"].as_str(){out.insert(source.into());}}out}
pub(super) fn pending_contexts(s:&Interaction)->Vec<Value>{retained_records(s).into_iter().map(|row|row["body"]["context"].clone()).collect()}
pub(super) fn context(s:&Interaction)->Value{
 let current=current_context(s);if current.is_object(){return current;}
 let rows=retained_records(s);if rows.len()==1{return rows[0]["body"]["context"].clone();}
 if rows.len()>1{let mut body=json!({"schema":"asterion.control.competing-live-interrupted-objectives/1","actualCompetingInterruptedReadOnlyObjectives":rows.iter().map(|r|&r["body"]["context"]).collect::<Vec<_>>(),"newCaptureOrExternalExecutionAuthorized":false});body["actualInterruptedNativeSemanticFrontierDigest"]=json!(digest(&body));return body;}
 Value::Null
}
fn prior_text<'a>(s:&'a Interaction,w:&Value)->Option<(&'a str,&'a str)>{
 let root=w["actualPreviousReviewedVoiceSourceRoot"].as_str()?;
 let(_,facts)=s.evidence.original_visual_facts().find(|(k,_)|*k==root)?;
 let f=facts.iter().find(|f|row_live(f,root,s)&&f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt")?;
 let body=&f.atom.arguments[1];let text=body["actualRecognitionCandidateText"].as_str()?;
 if w["actualExactPreviousRecognitionCandidateSha256"]!=exact(text){return None;}Some((text,body["actualRecognitionLanguage"].as_str().unwrap_or("auto")))
}
fn canonical(m:&Value)->Option<Value>{
 let act=m["act"].as_str()?;
 if !matches!(act,"query"|"count-query"|"alternative-query")||m["unresolvedReferences"].as_array().is_some_and(|v|!v.is_empty())||
 m["unresolvedReferences"].as_object().is_some_and(|v|!v.is_empty())||m["atoms"].as_array().is_none_or(|v|v.is_empty()){return None;}
 let atoms=serde_json::from_value::<Vec<Atom>>(m["atoms"].clone()).ok()?;
 if atoms.iter().any(|a|a.validate(false).is_err()){return None;}
 // Preserve every ordinary query-shaping field actually recognized by
 // this native grammar, never the source-local role spans of an earlier
 // candidate as if they were spans in the current request.
 let mut q=json!({"act":act,"atoms":atoms});for k in ["explain","excludedBinding","queryExcluded","queryProjection","aggregate","countVariable","countDistinct","alternatives","projection","requestedBindings","queryScope","scopedQuantifier","quantifier","choice"]{if let Some(v)=m.get(k).filter(|v|!v.is_null()){q[k]=v.clone();}}
 Some(q)
}
fn parse_prior(s:&Interaction,w:&Value,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 stopped(c)?;
 if let Some(meaning)=w["actualAuthenticatedInterruptedNativeSemanticFrontier"].get("actualConditionalTypedNativeMeaning").filter(|v|v.is_object()){return Ok(vec![meaning.clone()]);}
 // A formerly selected frontier that no longer has current original
 // dependencies must not silently degrade into a new grammar-selected
 // reading of only part of the old objective.
 if w["actualCurrentForegroundInterruptionReceipt"]["actualInterruptedNativeSemanticFrontier"].is_object(){return Ok(vec![]);}
 let Some((text,lang))=prior_text(s,w)else{return Ok(vec![]);};let work=grant["work"].as_u64().unwrap_or(0)/8;if work<512{return Ok(vec![]);}
 // Selective activation: exactly one earlier source implicated by the
 // actual interruption; no corpus scans or per-frame reparsing.
 let q=json!({"model":s.model,"text":text,"language":lang,"grant":{"work":work,"memoryBytes":grant["memoryBytes"]},"compoundComprehension":false});
 let r=match crate::cognition::language::parse(&q,c){Ok(r)=>r,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>return Ok(vec![])};
 if r["state"]!="understood"||r["completeSearch"]!=true{return Ok(vec![]);}
 let mut unique=BTreeMap::new();for row in r["interpretations"].as_array().into_iter().flatten(){let m=&row["meaning"];if m["act"].is_string()&&row["surfaceReplayed"]!=false{unique.entry(digest(m)).or_insert_with(||m.clone());}}
 Ok(unique.into_values().collect())
}
/// Native acquired continuation, after a forming answer was interrupted,
/// activates a uniquely decoded previous read-only goal on *current*
/** evidence. No cached answer, no prior factual assertion and no old task
 * authorization is transported. */
pub(super) fn resume(s:&mut Interaction,witness:&Value,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if witness["operation"]!="continue"||witness["acquiredOperationWitnesses"]["continue"].is_null()||!witness["conditional"].is_null()||
   !matches!(witness["temporalReferenceScope"].as_str(),Some("unspecified"|"current"))||
   witness["sourceNominalSpans"].as_array().into_iter().flatten().any(|v|v["genericContextReference"]!=true&&!v["actualNominalContentLabel"].as_str().unwrap_or("").is_empty()){return Ok(false);}
 let w=context(s);if w.is_null()||witness["actualInterruptedNativeSemanticDelivery"]["actualInterruptedNativeSemanticFrontierDigest"]!=w["actualInterruptedNativeSemanticFrontierDigest"]{return Ok(false);}
 if w["schema"]=="asterion.control.competing-live-interrupted-objectives/1"{
  let language=witness["sourceLanguage"].as_str().unwrap_or("en");let labels=w["actualCompetingInterruptedReadOnlyObjectives"].as_array().into_iter().flatten().filter_map(|row|prior_text(s,row).map(|(text,_)|text)).collect::<Vec<_>>();
  let intro=match language{"fr"=>"Plusieurs questions interrompues restent possibles. Laquelle souhaitez-vous reprendre ?","de"=>"Mehrere unterbrochene Fragen sind noch offen. Welche möchtest du fortsetzen?","ja"=>"中断された質問が複数あります。どの質問を再開しますか？",_=>"Several interrupted questions are still possible. Which would you like to continue?"};
  let text=if labels.is_empty(){intro.to_owned()}else{format!("{intro}\n{}",labels.iter().map(|text|format!("• {text}")).collect::<Vec<_>>().join("\n"))};
  s.language=language.into();s.meaning=json!({"act":"source-conversation-clarification","actualCompetingInterruptedObjectiveSources":w,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text}));reject(s,"live-interrupted-objective-ambiguous",json!({"actualCompetingOriginalSourceObjectivesPreserved":true}));return Ok(true);
 }
 if w["actualAuthenticatedInterruptedNativeSemanticFrontier"].is_object()&&w["actualAuthenticatedInterruptedNativeSemanticFrontier"]["actualCompleteEarlierReadOnlyObjectiveCandidate"]!=true{return Ok(false);}
 let meanings=parse_prior(s,&w,grant,c)?;if meanings.is_empty(){return Ok(false);}
 let mut candidates=BTreeMap::new();for m in &meanings{let Some(q)=canonical(m)else{return Ok(false);};candidates.entry(digest(&q)).or_insert(q);}
 if candidates.len()!=1{return Ok(false);}
 let Some(mut q)=candidates.into_values().next()else{return Ok(false);};
 let mut roots=w["actualOriginalSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 if let Some(prior)=w["actualOriginalInterruptedGoalSource"].as_str(){roots.insert(prior.into());}roots.insert(s.source.clone());
 let requested=witness["sourceLanguage"].as_str().unwrap_or("en").to_owned();
 // The ordinary native interpret phase derives proof using current
 // source/knowledge. The earlier hypothesis is identified as the target
 // of the current explicit continuation, not a verified transcript.
 q["sourceRoots"]=json!(roots);q["requestedResponseLanguage"]=json!(requested);q["contextualResumeWitness"]=witness.clone();
 let exact_query=q.clone();q["actualResumedInterruptedNativeSourceInput"]=json!({"actualOriginalInterruptedInputContext":w,"actualUniqueEarlierReadOnlyNativeCandidateQuery":exact_query,"actualCurrentContinuationSource":s.source,"actualCurrentContinuationRequestedNewInference":true,"earlierNativeRecognitionCandidateNotVerifiedTranscript":true,"actualEarlierNativeCheckpointMeaningReused":w["actualAuthenticatedInterruptedNativeSemanticFrontier"].is_object(),"newExternalExecutionAuthorized":false});
 s.language=requested;s.meaning=q;s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"retainedOriginalInterruptedCandidateGoalSource":w["actualOriginalInterruptedGoalSource"],"sourceMeaningReevaluated":true}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;Ok(true)
}
fn atoms(m:&Value)->Vec<Atom>{m["atoms"].as_array().into_iter().flatten().filter_map(|a|serde_json::from_value::<Atom>(a.clone()).ok()).collect()}
fn state_for(previous:&Atom,now:&[Atom])->(&'static str,Vec<Atom>){
 let matches=now.iter().filter(|a|a.predicate==previous.predicate&&a.arguments==previous.arguments).cloned().collect::<Vec<_>>();
 if matches.iter().any(|a|a.negative!=previous.negative)&&matches.iter().any(|a|a.negative==previous.negative){return("competing-current-polarity",matches);}
 if matches.iter().any(|a|a.negative!=previous.negative){return("opposite-current-candidate-proposition",matches);}
 if !matches.is_empty(){return("unchanged-current-candidate-proposition",matches);}
 // Predicate-only similarity doesn't prove same referent or changed role.
 ("earlier-candidate-not-carried-by-current-reading",vec![])
}
/// Current ordinary answer and initiative update. Compare signed native
/// propositions rather than word overlap. A changed source never replays
/// the canceled output, and unresolved earlier intent remains separate.
pub(super) fn revise(s:&mut Interaction,answer:&mut String,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let immediate=current_context(s);let resumed=s.meaning["actualResumedInterruptedNativeSourceInput"].clone();let w=if immediate.is_object(){immediate}else if resumed.is_object(){context(s)}else{return Ok(Value::Null);};if w.is_null()||w["schema"]!=SCHEMA{return Ok(Value::Null);}stopped(c)?;
 let mut out=w.clone();
 if resumed["actualOriginalInterruptedInputContext"]["actualInterruptedNativeSemanticFrontierDigest"]==w["actualInterruptedNativeSemanticFrontierDigest"]{
  out["actualCurrentNativeTransitionDisposition"]=json!("current-owner-continuation-reran-earlier-read-only-native-query");out["actualCurrentNativeReadOnlyResultStatus"]=s.answers["status"].clone();
  let settled=s.phase=="done"&&s.answers["closureComplete"]==true&&!objective_executive::actual_partial(&s.answers);if settled{forget_retained(s,&w);}else{store_retained(s,&w,grant)?;}out["actualInterruptedReadOnlyObjectiveRetiredAfterSettledProof"]=json!(settled);
  if !answer.trim().is_empty(){let prefix=match s.language.as_str(){"fr"=>"Je reprends la question interrompue telle que la reconnaissance locale l'a interprétée :","de"=>"Ich beantworte die unterbrochene Frage entsprechend der lokalen Erkennung neu:","ja"=>"中断された質問について、ローカル認識の候補に基づいて改めて答えます：",_=>"Continuing the interrupted question as the local recognition interpreted it:"};*answer=format!("{prefix} {answer}");}
  return Ok(out);
 }
 let earlier=parse_prior(s,&w,grant,c)?;
 let now=atoms(&s.meaning);let mut common=BTreeMap::<String,Atom>::new();
 if let Some(first)=earlier.first(){for a in atoms(first){common.insert(digest(&json!(a)),a);}}
 for m in earlier.iter().skip(1){let keys=atoms(m).iter().map(|a|digest(&json!(a))).collect::<BTreeSet<_>>();common.retain(|k,_|keys.contains(k));}
 let mut transitions=Vec::new();let mut unresolved=Vec::new();let mut work=grant["work"].as_u64().unwrap_or(0)/32;
 for a in common.into_values(){stopped(c)?;if work<now.len() as u64{unresolved.push(json!(a));continue;}work-=now.len() as u64;
  let (state,current)=state_for(&a,&now);
  if state=="earlier-candidate-not-carried-by-current-reading"||state=="competing-current-polarity"{unresolved.push(json!(a));}
  transitions.push(json!({"actualOriginalEarlierNativeCandidateProposition":a,"actualCurrentNativeCandidateCounterpartAlternatives":current,"actualCandidateTransition":state,"speakerIdentityOrVerifiedOwnerCorrectionEstablished":false}));
 }
 let any_opposite=transitions.iter().any(|r|r["actualCandidateTransition"]=="opposite-current-candidate-proposition");
 let any_retained=transitions.iter().any(|r|r["actualCandidateTransition"]=="unchanged-current-candidate-proposition");
 out["actualEarlierUnderstoodNativeCandidateReadings"]=json!(earlier.len());out["actualEarlierSelectedNativeCheckpointMeaningReused"]=json!(w["actualAuthenticatedInterruptedNativeSemanticFrontier"].is_object());out["actualSelectiveSignedNativePropositionTransitions"]=json!(transitions);out["actualEarlierUnsettledNativeCandidatePropositions"]=json!(unresolved);
 out["actualCurrentNativeTransitionDisposition"]=json!(if any_opposite{"current-candidate-opposes-earlier-candidate-no-canceled-output-replay"}else if any_retained{"current-candidate-retains-native-proposition"}else{"earlier-and-current-candidate-goals-remain-separate"});
 let same_settled=s.phase=="done"&&s.answers["closureComplete"]==true&&!objective_executive::actual_partial(&s.answers)&&canonical(&s.meaning).is_some_and(|q|earlier.iter().filter_map(canonical).any(|p|p==q));
 if same_settled{forget_retained(s,&w);}else{store_retained(s,&w,grant)?;}
 // A different polarity alone is not an explicit correction or cancellation
 // of the earlier objective. Both original scopes remain attributed.
 out["actualEarlierReadOnlyObjectiveRetainedForExplicitContinuation"]=json!(retained_records(s).iter().any(|r|r["body"]["context"]["actualOriginalInterruptedGoalSource"]==w["actualOriginalInterruptedGoalSource"]));
 // When a current response is otherwise blocked, communicate the exact
 // earlier decoded proposition via the same native realization grammar.
 // Never present it as a verified previous request or silently substitute.
 if s.phase=="blocked"&&!any_opposite&&out["actualEarlierUnsettledNativeCandidatePropositions"].as_array().is_some_and(|v|v.len()==1){
  let a=&out["actualEarlierUnsettledNativeCandidatePropositions"][0];
  if let Some(phrase)=dialogue::realize_document_conclusion(s,a,grant,c)?{
   let phrase=phrase.trim().trim_end_matches(['.','。','?','？']);if !phrase.is_empty()&&!answer.contains(phrase){
    let text=match s.language.as_str(){"fr"=>format!("La reconnaissance de l'entrée interrompue portait peut-être sur « {phrase} ». S'agit-il toujours de cette question ?"),"de"=>format!("Die Erkennung der unterbrochenen Eingabe betraf möglicherweise „{phrase}“. Ist das weiterhin die Frage?"),"ja"=>format!("中断された入力の認識候補は「{phrase}」です。その質問を続けますか？"),_=>format!("The interrupted input may have concerned ‘{phrase}’. Is that still the question?")};
    out["actualCurrentSourceGroundedClarificationText"]=json!(text);if !answer.is_empty(){answer.push(' ');}answer.push_str(&text);
   }
  }
 }
 Ok(out)
}
