//! An explicit current owner repair may refer to a reviewed earlier owner
//! passage in another conversation. The old passage remains historical
//! conditional source data. The current utterance is the only new assertion;
//! no earlier request becomes current permission.
use super::*;
fn source_rows(s:&Interaction)->Result<Vec<(&Fact,Value)>,String>{
 let passages=s.evidence.historical_owner_passages()?;
 let mut by_root=BTreeMap::<&str,Vec<&Value>>::new();
 for p in &passages{if let Some(root)=p["sourceRoot"].as_str(){by_root.entry(root).or_default().push(p);}}
 let mut rows=vec![];
 for f in &s.knowledge.bases{
  if f.epistemic!=Epistemic::Hypothesis||!f.valid.contains(s.time){continue;}
  for root in &f.sources{if let Some(entries)=by_root.get(root.as_str()){for p in entries{rows.push((f,(*p).clone()));}}}
 }
 Ok(rows)
}
fn witness(f:&Fact,p:&Value)->Value{json!({"historicalFactId":f.id,"priorAtom":f.atom,"priorSources":f.sources,"actualHistoricalPassage":p,"originalHistoricalClaimConditional":true})}
fn exact_candidates(rows:&[(&Fact,Value)],original:&Atom)->Vec<Value>{
 rows.iter().filter(|(f,_)|f.atom==original.opposite()).map(|(f,p)|json!({"replacementAtom":original,"historicalWitness":witness(f,p),"originalCurrentAtom":original,"exactNativeOppositePolarity":true,"referenceDependsOnHistoricalSource":false})).collect()
}
fn cross_candidates(s:&Interaction,rows:&[(&Fact,Value)],original:&Atom,record:&Value,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 if original.predicate=="be"{
  if record["foreignMeaning"]["originalForeignClassEvidence"]["completeSourceCoverage"]!=true{return Ok(vec![]);}
  let mut result=vec![];for (f,p) in rows.iter().filter(|(f,_)|f.atom.predicate=="be"&&f.atom.arguments.first()==original.arguments.first()&&f.atom.negative!=original.negative){
   if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: reviewed historical class concept identity".into());}
   let Some(mapping)=super::class_concept_mapping(original,&f.atom,grant,cancel)?else{continue;};if mapping["actualCompleteExactSourceConceptIdentity"]!=true{continue;}
   result.push(json!({"replacementAtom":f.atom.opposite(),"historicalWitness":witness(f,p),"originalCurrentAtom":original,"actualSourceClassConceptMapping":mapping,"exactNativeOppositePolarity":false,"uniqueRetainedReferentTuple":true,"referenceDependsOnHistoricalSource":true,"actualOriginalSourceConceptIdentityRevalidated":true,"historicalSourceNotCurrentWorldTruth":true}));
  }return Ok(result);
 }

 // The original relation may have been expressed in another language
 // than English. Retain the exact old source and use the same reciprocal
 // native role proof as live corrections, never automatic lexical identity.
 let mut reciprocal=vec![];for(f,mapping)in super::reciprocal_roles::candidates(s,original,rows.iter().map(|(f,_)|*f),grant,cancel)?{for(_,p)in rows.iter().filter(|(candidate,_)|candidate.id==f.id){reciprocal.push(json!({"replacementAtom":f.atom.opposite(),"historicalWitness":witness(f,p),"originalCurrentAtom":original,"actualReciprocalSourceRoleMapping":mapping,"requiresOwnerConfirmation":mapping["requiresOwnerConfirmation"],"exactNativeOppositePolarity":false,"uniqueRetainedReferentTuple":true,"referenceDependsOnHistoricalSource":true,"historicalSourceNotCurrentWorldTruth":true}));}}
 let Some((language,lemma))=original.predicate.split_once(':').filter(|(l,w)|matches!(*l,"fr"|"de")&&!w.contains(':'))else{return Ok(reciprocal);};let [a,b]=original.arguments.as_slice()else{return Ok(vec![]);};let(Some(a),Some(b))=(a.as_str(),b.as_str())else{return Ok(vec![]);};
 if record["foreignMeaning"]["foreignRoleShape"]["completeSourceCoverage"]!=true{return Ok(reciprocal);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Err("E_RESOURCE: historical correction lexical source verification".into());}
 let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/2);let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);
 let senses=inter.english_senses(language,lemma,Some("VERB"),cancel)?;let mut result=reciprocal;
 let mut role_cache=BTreeMap::<String,Vec<Value>>::new();let mut nominal_cache=BTreeMap::<(String,String),Option<Value>>::new();let mut work=grant["work"].as_u64().unwrap_or(0);
 fn nominal(language:&str,a:&str,b:&str,inter:&mut control_language_structure::interlingual_bank::Bank,english:&mut control_language_structure::lexical_knowledge::Bank,cancel:&AtomicBool,cache:&mut BTreeMap<(String,String),Option<Value>>,work:&mut u64)->Result<Option<Value>,String>{
  let key=(a.to_owned(),b.to_owned());if let Some(v)=cache.get(&key){return Ok(v.clone());}
  if *work==0{return Err("E_RESOURCE: historical nominal alternatives remain unresolved".into());}*work-=1;
  let v=nominal_equivalence(language,a,b,inter,english,cancel)?;cache.insert(key,v.clone());Ok(v)
 }
 for (f,p) in rows.iter().filter(|(f,_)|f.atom.arguments.len()==2&&f.atom.negative!=original.negative){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: historical role interpretation".into());}
  if f.atom.predicate.contains(':'){continue;}
  let [x,y]=f.atom.arguments.as_slice()else{continue;};let(Some(x),Some(y))=(x.as_str(),y.as_str())else{continue;};
  let predicate_witness=if let Some(v)=role_cache.get(&f.atom.predicate){v.clone()}else{
   if work==0{return Err("E_RESOURCE: historical predicate alternatives remain unresolved".into());}work-=1;
   let mut v=vec![];for sense in &senses{if let Some(role)=super::super::interlingual_dialogue::english_role_witness(&mut english,&f.atom.predicate,sense["englishSourceSynset"].as_str().unwrap_or(""),cancel)?{v.push(json!({"originalForeignSense":sense,"canonicalRoleWitness":role}));}}
   role_cache.insert(f.atom.predicate.clone(),v.clone());v
  };
  if predicate_witness.is_empty(){continue;}
  let Some(subject)=nominal(language,a,x,&mut inter,&mut english,cancel,&mut nominal_cache,&mut work)?else{continue;};let Some(object)=nominal(language,b,y,&mut inter,&mut english,cancel,&mut nominal_cache,&mut work)?else{continue;};
  if ![&subject,&object].iter().all(|r|r["exactSourceLabel"]==true||r["fullLexicalComponentCoverage"]==true&&r["uniqueComponentRoleAlignment"]==true){continue;}
  // Different referents that match the lexical head remain competitors,
  // even where only one carries opposite polarity in the historical data.
  let mut tuples=BTreeSet::new();
  let current=s.knowledge.bases.iter().filter(|r|owner_target(r,s)&&r.atom.predicate==f.atom.predicate&&r.atom.arguments.len()==2);
  let historical=rows.iter().map(|(r,_)|*r).filter(|r|r.atom.predicate==f.atom.predicate&&r.atom.arguments.len()==2);
  for other in historical.chain(current){
   if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: historical role interpretation".into());}
   let (Some(x),Some(y))=(other.atom.arguments[0].as_str(),other.atom.arguments[1].as_str())else{continue;};
   if nominal(language,a,x,&mut inter,&mut english,cancel,&mut nominal_cache,&mut work)?.as_ref().is_some_and(head_overlap)&&nominal(language,b,y,&mut inter,&mut english,cancel,&mut nominal_cache,&mut work)?.as_ref().is_some_and(head_overlap){tuples.insert(json!(other.atom.arguments).to_string());if tuples.len()>1{break;}}
  }
  if tuples.len()!=1||!tuples.contains(&json!(f.atom.arguments).to_string()){continue;}
  let additive=record["foreignMeaning"]["sourceAdditiveScope"]["actualSourceMarkers"].as_array().is_some_and(|v|!v.is_empty());
  let mut alternatives=vec![];
  if additive{
   for (other,q) in rows.iter().filter(|(r,q)|q["sourceRevision"]==p["sourceRevision"]&&r.atom.predicate==f.atom.predicate&&r.atom.negative==original.negative&&r.atom.arguments.len()==2&&r.atom.arguments[0]==f.atom.arguments[0]&&r.atom.arguments[1]!=f.atom.arguments[1]){
    alternatives.push(witness(other,q));
   }
   for other in s.knowledge.bases.iter().filter(|r|owner_target(r,s)&&r.atom.predicate==f.atom.predicate&&r.atom.negative==original.negative&&r.atom.arguments.len()==2&&r.atom.arguments[0]==f.atom.arguments[0]&&r.atom.arguments[1]!=f.atom.arguments[1]){
    if s.knowledge.query(&other.atom,s.time)?["status"]=="supported"{alternatives.push(json!({"actualCurrentOwnerFact":other.id,"atom":other.atom,"sources":other.sources}));}
   }
   if alternatives.is_empty(){continue;}
  }else{
   // A non-additive multilingual correction needs independent role
   // qualification in addition to lexical overlap. The original source
   // may identify one spelling but not one contextual sense/role.
   if independent_parallel_roles(language,lemma,&f.atom.predicate,memory/4)?.is_none()&&( !nominal_head_agreement(&subject)||!nominal_head_agreement(&object)){continue;}
  }
  result.push(json!({"replacementAtom":f.atom.opposite(),"historicalWitness":witness(f,p),"originalCurrentAtom":original,"exactNativeOppositePolarity":false,"actualOriginalForeignPredicateWitnesses":predicate_witness,"actualOriginalNominalRoleWitnesses":[subject,object],"uniqueRetainedReferentTuple":true,"actualAdditiveAlternativeEvidence":alternatives,"referenceDependsOnHistoricalSource":true,"onlyLocalMeaningAlignment":true,"universalBilingualRoleMappingNotEstablished":true}));
 }
 Ok(result)
}
pub(super) fn begin(s:&mut Interaction,record:&Value,originals:&[Atom],grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let rows=source_rows(s)?;if rows.is_empty(){return Ok(false);}
 let mut selected=vec![];let mut seen=BTreeSet::new();
 for original in originals{
  let exact=exact_candidates(&rows,original);let candidates=if exact.is_empty(){match cross_candidates(s,&rows,original,record,grant,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{
   s.meaning=json!({"act":"source-conversation-clarification","originalSource":s.source,"historicalCorrectionInterpretationDeferred":true,"readOnly":true});
   s.answers=json!({"status":"historical-owner-correction-resource-deferred","reason":e,"allRelevantHistoricalReferencesExamined":false,"noHistoricalOrCurrentFactsChanged":true,"externalEffectsAuthorized":false});
   s.responses.push(json!({"text":"I have not finished checking which earlier statement this correction refers to, so I have not changed the recorded facts."}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;return Ok(true);
  },Err(e)=>return Err(e)}}else{exact};
  let mut groups=BTreeMap::<String,Vec<Value>>::new();for row in candidates{groups.entry(row["replacementAtom"].to_string()).or_default().push(row);}
  if groups.is_empty(){return Ok(false);}
  if groups.len()!=1||groups.values().flatten().any(|r|r["requiresOwnerConfirmation"]==true){
   let ambiguous=groups.len()!=1;let options=groups.into_values().flatten().map(|r|json!({"possiblePriorHistoricalStatement":r["historicalWitness"],"possibleCurrentReplacement":r["replacementAtom"]})).collect::<Vec<_>>();
   s.meaning=json!({"act":"source-conversation-clarification","originalSource":s.source,"historicalCorrectionAmbiguous":true,"readOnly":true});
   s.answers=json!({"status":"historical-owner-correction-ambiguous","historicalTargetCandidates":options,"noHistoricalOrCurrentFactsChanged":true,"externalEffectsAuthorized":false});
   s.responses.push(json!({"text":if ambiguous{"I found more than one earlier proposition that could be the target of your correction. Please identify which earlier statement you mean; I have not changed the recorded facts."}else{"I found a possible earlier proposition but its meaning or role identity is not yet established. Please identify the exact statement you are correcting; I have not changed the recorded facts."}}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;return Ok(true);
  }
  let (key,group)=groups.into_iter().next().unwrap();if !seen.insert(key){return Ok(false);}
  let replacement=decode::<Atom>(&group[0]["replacementAtom"],"historical current replacement")?;
  // Do not bypass an actual current owner statement requiring ordinary
  // revision. Mixed current/historical batches remain on the existing
  // atomic correction dialogue, not partial changes.
  if targets(s,&replacement).iter().any(|r|r["priorAtom"]==json!(replacement.opposite())){return Ok(false);}
  selected.push(json!({"replacementAtom":replacement,"priorAtom":replacement.opposite(),"historicalCandidateWitnesses":group,"allCandidatesHaveSameOriginalProposition":true}));
 }
 if selected.len()!=originals.len(){return Ok(false);}
 let mut roots=BTreeSet::new();let mut reference=BTreeSet::new();
 for target in &selected{for r in target["historicalCandidateWitnesses"].as_array().into_iter().flatten(){
  if let Some(root)=r["historicalWitness"]["actualHistoricalPassage"]["sourceRoot"].as_str(){roots.insert(root.to_owned());if r["referenceDependsOnHistoricalSource"]==true{reference.insert(root.to_owned());}}
  for alt in r["actualAdditiveAlternativeEvidence"].as_array().into_iter().flatten(){if let Some(root)=alt["actualHistoricalPassage"]["sourceRoot"].as_str(){roots.insert(root.to_owned());reference.insert(root.to_owned());}for root in alt["sources"].as_array().into_iter().flatten().filter_map(Value::as_str){roots.insert(root.to_owned());reference.insert(root.to_owned());}}
 }}
 let mut meaning=record["foreignMeaning"].clone();meaning["atoms"]=json!(selected.iter().map(|r|r["replacementAtom"].clone()).collect::<Vec<_>>());
 meaning["historicalOwnerCorrection"]=json!({"schema":"asterion.control.historical-owner-correction/1","originalCurrentCorrectionSource":s.source,"originalCurrentCorrectionText":s.text,"originalCurrentCorrectionLanguage":record["language"],"originalRepairMarkerEvidence":record["markerEvidence"],"historicalCorrectionTargets":selected,"historicalSourceRoots":roots,"allOriginalCorrectionClausesCovered":true,"historicalStatementsNotRemovedOrReactivated":true,"currentAssertionAuthorityOnlyFromCurrentOwner":true,"externalEffectsAuthorized":false});
 meaning["clarifiedBy"]=json!({"kind":"current-owner-repair-of-reviewed-history","source":s.source,"referenceSources":reference});
 s.meaning=meaning;s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"historicalOwnerStatementAttributionOnly":true}]);s.language=record["language"].as_str().unwrap_or("en").into();s.phase="interpret".into();s.pending=None;s.blocker=Value::Null;
 experience(s,"language.historical-owner-correction",1,Some(true),Value::Null);Ok(true)
}

/// Reconstruct a reviewed historical correction only from complete adjacent
/// original owner statements and the same lexical/role resolver as the live
/// correction path. Never make a past statement a current owner assertion.
pub(super) fn project_recalled(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let passages=s.evidence.historical_owner_passages()?;if passages.len()<2{return Ok(vec![]);}
 let mut indexed=BTreeMap::<(String,u64),Vec<&Value>>::new();
 for p in &passages{if p["completeOriginalOwnerMessage"]!=true{continue;}if let(Some(c),Some(i))=(p["originalConversation"].as_str(),p["originalOwnerMessageIndex"].as_u64()){indexed.entry((c.to_owned(),i)).or_default().push(p);}}
 let mut pairs=vec![];
 for((c,i),newer)in &indexed{let Some(previous)=i.checked_sub(2)else{continue;};let Some(older)=indexed.get(&(c.clone(),previous))else{continue;};
  for a in older{for b in newer{pairs.push((*a,*b));}}
 }
 let binding=digest("control.reviewed-historical-correction-cursor",&json!([s.source,asterion_store::persistence::hash(s.text.as_bytes()),passages.iter().map(|p|json!([p["sourceRoot"],p["sourceRevision"],p["originalConversation"],p["originalOwnerMessageIndex"],p["completeOriginalOwnerMessage"],p["originalText"].as_str().map(|t|asterion_store::persistence::hash(t.as_bytes()))])).collect::<Vec<_>>()]))?;
 let prior_cursor=s.evidence.historical_replay_cursor().clone();
 let next=if prior_cursor.is_null(){0usize}else{
  if prior_cursor["sourceBinding"]!=binding||prior_cursor["knowledgeRevision"]!=s.knowledge.revision||prior_cursor["pairCount"].as_u64()!=Some(pairs.len()as u64){return Err("E_INTEGRITY: historical correction continuation source binding".into());}
  prior_cursor["nextPair"].as_u64().and_then(|n|usize::try_from(n).ok()).filter(|i|*i<=pairs.len()).ok_or("E_INTEGRITY: historical correction continuation index")?
 };
 let mut accepted_replacement_ids:BTreeMap<String,BTreeSet<String>>=if prior_cursor.is_null(){BTreeMap::new()}else{decode(&prior_cursor["acceptedConditionalReplacementIds"],"historical correction continuation targets")?};
 let mut work=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(0);let mut deferred=vec![];let pair_count=pairs.len();
 if next>=pair_count{s.evidence.set_historical_replay_cursor(Value::Null);return Ok(vec![]);}
 // One original adjacent pair per quantum. Exact progress is retained and
 // the outer interaction can continue under a fresh work/memory grant.
 let mut charged=1u64;
 let historical_roots=passages.iter().filter_map(|p|p["sourceRoot"].as_str()).collect::<BTreeSet<_>>();let mut receipts=vec![];
 for (older,newer) in pairs.into_iter().skip(next).take(1){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: reviewed historical correction interpretation".into());}let (Some(prior_root),Some(correction_root),Some(text))=(older["sourceRoot"].as_str(),newer["sourceRoot"].as_str(),newer["originalText"].as_str())else{continue;};let conflicting=|p:&Value|p["originalConversation"].as_str().zip(p["originalOwnerMessageIndex"].as_u64()).and_then(|(c,i)|indexed.get(&(c.to_owned(),i))).is_some_and(|v|v.iter().any(|candidate|candidate["originalText"]!=p["originalText"]));
  if conflicting(older)||conflicting(newer){receipts.push(json!({"schema":"asterion.control.reviewed-historical-correction-ambiguous-source/1","priorSourceRoot":prior_root,"correctionSourceRoot":correction_root,"competingCompleteOriginalMessageVersions":true,"noHistoricalOrCurrentFactsChanged":true,"externalEffectsAuthorized":false}));continue;}
  if prior_root==correction_root||!s.knowledge.bases.iter().any(|f|f.epistemic==Epistemic::Hypothesis&&f.sources.iter().any(|r|r==prior_root)){continue;}
  let estimate=(text.len()as u64).saturating_mul(16);let cost=(text.chars().count()as u64).saturating_add(1);
  if work==0||estimate>memory/8||memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{deferred.push(json!({"priorSourceRoot":prior_root,"correctionSourceRoot":correction_root,"reason":"current grant does not cover original source correction reading","sourceTextBytes":text.len()}));continue;}charged=cost.min(work).max(1);work=work.saturating_sub(charged);
  let mut local_grant=grant.clone();local_grant["work"]=json!(grant["work"].as_u64().unwrap_or(0).max(1));
  // Use only the historical original text as the correction being read;
  // restore the actual current request before reasoning or reporting.
  let original_text=std::mem::replace(&mut s.text,text.to_owned());let original_source=std::mem::replace(&mut s.source,correction_root.to_owned());let original_language=std::mem::replace(&mut s.language,"auto".into());let original_offset=std::mem::replace(&mut s.source_text_origin_offset,0);let original_discourse=std::mem::replace(&mut s.discourse,json!({}));
  let result=super::read_marker(s,&local_grant,cancel);s.text=original_text;s.source=original_source;s.language=original_language;s.source_text_origin_offset=original_offset;s.discourse=original_discourse;
  let Some(record)=(match result{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{deferred.push(json!({"priorSourceRoot":prior_root,"correctionSourceRoot":correction_root,"reason":e}));continue;},Err(e)=>return Err(e)})else{continue;};
  let Ok(originals)=atoms(&record["foreignMeaning"])else{continue;};if originals.is_empty(){continue;}if originals.len() as u64>grant["work"].as_u64().unwrap_or(0){deferred.push(json!({"priorSourceRoot":prior_root,"correctionSourceRoot":correction_root,"reason":"not all original correction clauses can be considered in current grant"}));continue;}
  let rows=source_rows(s)?.into_iter().filter(|(f,p)|p["sourceRoot"]==prior_root&&(f.sources.iter().filter(|r|historical_roots.contains(r.as_str())).all(|r|r==prior_root)||accepted_replacement_ids.get(prior_root).is_some_and(|ids|ids.contains(&f.id)))).collect::<Vec<_>>();if rows.is_empty(){continue;}
  let mut selected=vec![];let mut unique=BTreeSet::new();let mut complete=true;
  for original in &originals{work=work.saturating_sub(1);let exact=exact_candidates(&rows,original);let candidates=if exact.is_empty(){match cross_candidates(s,&rows,original,&record,&local_grant,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{deferred.push(json!({"priorSourceRoot":prior_root,"correctionSourceRoot":correction_root,"reason":e}));complete=false;break;},Err(e)=>return Err(e)}}else{exact};if candidates.iter().any(|r|r["requiresOwnerConfirmation"]==true){complete=false;break;}let keys=candidates.iter().map(|r|json!([r["replacementAtom"],r["historicalWitness"]["historicalFactId"]]).to_string()).collect::<BTreeSet<_>>();if keys.len()!=1{complete=false;break;}let Some(candidate)=candidates.into_iter().next()else{complete=false;break;};if candidate["actualAdditiveAlternativeEvidence"].as_array().is_some_and(|v|!v.is_empty()&&!v.iter().any(|r|r["actualHistoricalPassage"]["sourceRoot"]==prior_root)){complete=false;break;}let Some(id)=candidate["historicalWitness"]["historicalFactId"].as_str()else{complete=false;break;};if !unique.insert(id.to_owned()){complete=false;break;}selected.push(candidate);}
  if !complete||selected.len()!=originals.len(){continue;}
  let mut added=vec![];let mut changes=vec![];for candidate in &selected{let replacement=decode::<Atom>(&candidate["replacementAtom"],"recalled historical conditional replacement")?;let prior=decode::<Atom>(&candidate["historicalWitness"]["priorAtom"],"recalled historical prior atom")?;if replacement!=prior.opposite(){complete=false;break;}let mut roots=candidate["historicalWitness"]["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();roots.insert(prior_root.into());roots.insert(correction_root.into());let sources=roots.into_iter().collect::<Vec<_>>();let id=digest("control.reviewed-historical-correction",&json!([sources,replacement]))?;added.push(Fact{id:id.clone(),atom:replacement.clone(),epistemic:Epistemic::Hypothesis,sources,valid:Default::default()});changes.push(json!({"priorFactId":candidate["historicalWitness"]["historicalFactId"],"priorAtom":prior,"priorSources":candidate["historicalWitness"]["priorSources"],"replacementAtoms":[replacement],"conditionalReplacementFactId":id,"exactSourceRoleWitness":candidate,"priorHistoricalStatementPreservedAsOriginalSource":true,"replacementNotPresentFact":true}));}
  if !complete{continue;}let mut bases=s.knowledge.bases.iter().filter(|f|!unique.contains(&f.id)).cloned().collect::<Vec<_>>();for f in added{accepted_replacement_ids.entry(correction_root.to_owned()).or_default().insert(f.id.clone());if !bases.iter().any(|b|b.id==f.id){bases.push(f);}}s.knowledge=ReasonState::new(bases,s.knowledge.rules.clone())?;
  receipts.push(json!({"schema":"asterion.control.reviewed-historical-correction-replay/1","priorSource":older,"correctionSource":newer,"originalRepairMarkerEvidence":record["markerEvidence"],"correctionLanguage":record["language"],"changes":changes,"sourceRoots":[prior_root,correction_root],"allOriginalCorrectionClausesCovered":true,"actualAdjacentOriginalMessageIndexesRevalidated":true,"historicalSourceStatementsNotCurrentAuthority":true,"conditionalCorrectionOnly":true,"externalEffectsAuthorized":false}));
 }
 let complete=deferred.is_empty()&&next+1>=pair_count;
 if complete{s.evidence.set_historical_replay_cursor(Value::Null);s.blocker=Value::Null;}
 else{
  // An incomplete lexical competitor scan cannot license a correction.
  // Keep the exact pair pending rather than silently discarding it.
  s.evidence.set_historical_replay_cursor(json!({"schema":"asterion.control.reviewed-historical-correction-cursor/1","sourceBinding":binding,"knowledgeRevision":s.knowledge.revision,"nextPair":if deferred.is_empty(){next+1}else{next},"pairCount":pair_count,"acceptedConditionalReplacementIds":accepted_replacement_ids,"actualUnresolvedSourcePairAlternatives":deferred,"completeOriginalHistoryInterpretation":false}));
  s.blocker=if deferred.is_empty(){Value::Null}else{json!({"kind":"resource","actualHistoricalCorrectionCandidateDeferred":true,"actualUnresolvedSourcePairAlternatives":deferred,"allRelevantOriginalSourcesExamined":false})};
 }
 s.total_work=s.total_work.saturating_add(charged);
 Ok(receipts)
}
