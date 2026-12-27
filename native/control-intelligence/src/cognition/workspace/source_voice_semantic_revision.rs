//! Semantic revision over one actual admitted native acoustic stream. Parse
//! candidate revisions with the same language machinery as ordinary dialogue;
//! never submit a partial candidate or treat acoustic decoding as owner intent.
//! Exact source facts and same-lease visual occurrences are the only anchors.
use super::*;

fn atoms(v:&Value,out:&mut BTreeMap<String,Atom>){
 if let Ok(a)=serde_json::from_value::<Atom>(v.clone()){if !a.predicate.is_empty(){out.insert(fingerprint(&a),a);return;}}
 match v{Value::Array(a)=>for w in a{atoms(w,out)},Value::Object(o)=>for w in o.values(){atoms(w,out)},_=>{}}
}
fn surface(v:&Value)->Option<String>{match v{Value::String(s)if !s.trim().is_empty()&&!s.starts_with('?')=>Some(s.clone()),_=>None}}
fn word_sequence(a:&str,b:&str)->bool{let a=token(a);let b=token(b);!b.is_empty()&&a.windows(b.len()).any(|x|x==b.as_slice())}
fn compatible_lease(a:&Value,b:&Value,gen:&str)->bool{
 ["reviewedFrozenOriginalRasterRoot","actualFrozenPreviewElapsedMs","actualNativeWidth","actualNativeHeight"].iter().all(|k|!a[*k].is_null()&&a[*k]==b[*k])&&a["actualCaptureGeneration"].as_u64().is_some()&&a["actualCaptureGeneration"]==b[gen]
}
fn decode(s:&Interaction,text:&str,grant:&Value,budget:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 if text==s.text&&s.meaning["act"].as_str().is_some(){return Ok(Some(s.meaning.clone()));}
 let mut local=json!({"model":s.model,"text":text,"grant":{"work":budget,"memoryBytes":grant["memoryBytes"]},"compoundComprehension":false});if s.language!="auto"{local["language"]=json!(s.language);}
 match crate::cognition::language::parse(&local,c){Ok(r)if r["state"]=="understood"&&r["interpretations"][0]["meaning"]["act"].is_string()=>Ok(Some(r["interpretations"][0]["meaning"].clone())),Ok(_)=>Ok(None),Err(e)if e.starts_with("E_CANCELLED:")=>Err(e),Err(_)=>Ok(None)}
}
/// Native semantic comparisons are independent of acoustic beam ordering;
/// preserving multiple parses is more honest than silently accepting a word
/// that happened to be present in two successive prefixes.
pub(super) fn analyze(scene:&mut Scene,s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let facts=Facts::new(s);let mut budget=grant["work"].as_u64().unwrap_or(10000)/6;let mem=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut rows=Vec::new();let mut pending=Vec::new();let mut related=Vec::new();
 for(root,fs)in s.evidence.original_visual_facts(){stop(c)?;if !root.starts_with("reviewed-elysium-voice:"){continue;}
  let eligible=|f:&&Fact|!f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root&&f.atom.arguments.len()==2&&f.atom.arguments[0]==root;
  let Some(p)=fs.iter().filter(eligible).find(|f|f.epistemic==Epistemic::Observed&&f.atom.predicate=="preview_reviewed_foreground_pcm_capture_receipt")else{continue;};
  let Some(r)=fs.iter().filter(eligible).find(|f|f.epistemic==Epistemic::Hypothesis&&f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt"&&f.atom.arguments[1]["actualNativeUtteranceSource"]==s.source&&f.atom.arguments[1]["actualRecognitionCandidateText"]==s.text)else{continue;};
  let capture=&p.atom.arguments[1];let pcm=&capture["actualForegroundPcmCaptureReceipt"];let rec=&r.atom.arguments[1];let rev=&rec["actualNativeAcousticPrefixRevision"];
  if !super::super::super::source_native_voice_revision::validated(rev,pcm,rec){continue;}
  let Some(voice)=scene.occurrences.values().find(|o|o.source_root==root&&o.observation_kind=="reviewed-foreground-accepted-audio-envelope").map(|o|o.id.clone())else{continue;};
  let refs=facts.refs([p.id.clone(),r.id.clone()],&BTreeSet::from([root.to_owned()]));if refs.len()!=2{continue;}
  let final_meaning=if s.meaning["act"].is_string(){Some(s.meaning.clone())}else if budget>=1000{let b=budget.min(6000);budget-=b;decode(s,&s.text,grant,b,c)?}else{None};
  let mut final_atoms=BTreeMap::new();if let Some(m)=&final_meaning{atoms(m,&mut final_atoms);}
  let mut cache=BTreeMap::<String,Option<Value>>::new();if let Some(m)=&final_meaning{cache.insert(s.text.clone(),Some(m.clone()));}
  let mut revisions=Vec::new();let mut candidate_bindings=Vec::new();let mut allowed=BTreeSet::new();if let Some(anchor)=capture["reviewedFrozenOriginalRasterRoot"].as_str(){allowed.insert(anchor.to_owned());}
  for(vroot,vfs)in s.evidence.original_visual_facts(){if !vroot.starts_with("reviewed-preview:"){continue;}if vfs.iter().any(|f|f.epistemic==Epistemic::Observed&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==vroot&&f.atom.predicate=="preview_original_same_lease_clock_receipt"&&f.atom.arguments.get(1).is_some_and(|v|compatible_lease(capture,v,"actualCaptureGeneration"))){allowed.insert(vroot.to_owned());}}
  let all=rev["actualObservedPrefixHypotheses"].as_array().into_iter().flatten().collect::<Vec<_>>();
  // Newest actual revision is most relevant to current turn. Older rows are
  // retained in the source receipt and explicitly left pending if resources
  // cannot support a semantic parse of every candidate.
  for (index,ob) in all.iter().enumerate().rev(){stop(c)?;let mut candidates=Vec::new();
   for (rank,a) in ob["actualRetainedBeamAlternatives"].as_array().into_iter().flatten().enumerate(){let Some(text)=a["conditionalPartialText"].as_str().filter(|x|!x.trim().is_empty())else{continue;};let key=fingerprint(&(root,ob["actualOriginalAcceptedPcmPrefixSha256"].clone(),rank,text));
    let meaning=if let Some(old)=cache.get(text){old.clone()}else if budget>=1000{let b=budget.min(6000);budget-=b;let m=decode(s,text,grant,b,c)?;cache.insert(text.into(),m.clone());m}else{pending.push(key);continue;};
    let Some(m)=meaning else{candidates.push(json!({"actualPrefixCandidateId":key,"actualBeamRank":rank,"state":"native-meaning-unresolved"}));continue;};let mut aa=BTreeMap::new();atoms(&m,&mut aa);let common=aa.keys().filter(|k|final_atoms.contains_key(*k)).cloned().collect::<Vec<_>>();let removed=aa.keys().filter(|k|!final_atoms.contains_key(*k)).cloned().collect::<Vec<_>>();let introduced=final_atoms.keys().filter(|k|!aa.contains_key(*k)).cloned().collect::<Vec<_>>();
    let contrary=aa.values().flat_map(|x| final_atoms.values().filter(move|y|x.predicate==y.predicate&&x.arguments==y.arguments&&x.negative!=y.negative).map(move|y|json!({"actualProvisionalAtom":x,"actualFinalCandidateAtom":y}))).collect::<Vec<_>>();
    candidates.push(json!({"actualPrefixCandidateId":key,"actualBeamRank":rank,"actualCandidateTextSha256":asterion_store::persistence::hash(text.as_bytes()),"conditionalNativeMeaningDigest":fingerprint(&m),"conditionalNativeSpeechAct":m["act"],"actualSurvivingExactAtomIds":common,"actualSupersededCandidateAtomIds":removed,"actualFinalOnlyAtomIds":introduced,"actualPolarityConflicts":contrary,"conditionalExactNativeMeaningAgreement":final_meaning.as_ref()==Some(&m),"finalMeaningComparisonAvailable":final_meaning.is_some()}));
   }
   revisions.push(json!({"actualSourceRevisionIndex":index,"actualOriginalAcceptedPcmPrefixSha256":ob["actualOriginalAcceptedPcmPrefixSha256"],"actualAcceptedPrefixFrameExtent":ob["actualOriginalAcceptedPcmSourceFrames"],"actualCandidateSemanticComparisons":candidates}));
  }
  revisions.reverse();
  // Bind final parsed argument roles, not superseded prefix terms, against
  // exact cue phrases in actual same-lease visual source. All possible source
  // referents survive; no lexical agreement establishes physical identity.
  for(atom_id,a)in &final_atoms{stop(c)?;for (position,arg)in a.arguments.iter().enumerate(){let Some(term)=surface(arg)else{continue;};if token(&term).is_empty(){continue;}let mut matches=BTreeMap::<String,Vec<SourceRef>>::new();
   for o in scene.occurrences.values().filter(|o|allowed.contains(&o.source_root)&&matches!(&o.scope,Scope::Raster{..})){for cue in &o.source_cues{if word_sequence(&cue.text,&term){matches.entry(o.id.clone()).or_default().extend(cue.source_facts.clone());}}for concept in scene.concepts.iter().filter(|x|x.occurrence==o.id){if word_sequence(&concept.phrase,&term){matches.entry(o.id.clone()).or_default().extend(concept.source_facts.clone());}}}
   let count=matches.len();for (id,mut evidence)in matches{evidence.extend(refs.clone());let Some(link)=scene.relation(&voice,&id,RelationKind::SemanticProposition,"conditional final native parsed argument role and exact same-lease source cue correspondence",Status::Conditional,evidence,vec![])else{continue;};
    let witness=json!({"actualConditionalFinalNativeAtomId":atom_id,"conditionalFinalNativeAtom":a,"actualArgumentIndex":position,"conditionalArgumentSourceText":term,"actualCompetingSourceOccurrenceCount":count,"actualSourceRecognitionCandidateFactId":r.id,"actualSourceOccurrenceId":id,"actualSourceRelationId":link,"partialCandidateNotAuthority":true,"physicalReferenceEstablished":false});
    if let Some(rel)=scene.relations.get_mut(&link){rel.source_attributes.push(witness.clone());}candidate_bindings.push(witness);related.push(link);
   }
  }}
  rows.push(json!({"actualOriginalVoiceSourceRoot":root,"actualVoiceSourceOccurrenceId":voice,"actualOriginalVoiceSourceFactReferences":refs,"actualOriginalPcmSha256":pcm["actualPcm16LittleEndianSha256"],"actualFinalRecognitionCandidateSha256":rec["actualRecognitionCandidateTextSha256"],"actualNativeMeaningModelRevision":s.model["revision"],"conditionalFinalNativeMeaningDigest":final_meaning.as_ref().map(fingerprint),"actualFinalNativeAtomCandidates":final_atoms,"actualSourceOrderedSemanticRevisions":revisions,"actualConditionalFinalArgumentVisualBindings":candidate_bindings,"actualAcceptedCaptureCompletionReason":pcm["actualCaptureCompletionReason"],"partialHypothesesNeverAdmittedAsOwnerMeaning":true}));
 }
 if rows.is_empty(){return Ok(Value::Null);}let result=json!({"schema":"asterion.control.source-scoped-acoustic-semantic-revision/1","actualSourceSemanticRevisionRows":rows,"actualConditionalFinalVisualRelationIds":related,"actualUnprocessedPrefixCandidateIds":pending,"sourceSpeechTruthOrWordTimingEstablished":false,"newCaptureOrExecutionAuthorized":false});
 if crate::cognition::engineering::resident_bytes(&result)?.saturating_mul(2)>mem/8{return Ok(json!({"schema":"asterion.control.source-scoped-acoustic-semantic-revision/1","state":"resource-deferred","actualConditionalFinalVisualRelationIds":related,"newCaptureOrExecutionAuthorized":false}));}Ok(result)
}
