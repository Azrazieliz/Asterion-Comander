//! An explicit current owner repair may refer to a reviewed earlier owner
//! passage in another conversation. The old passage remains historical
//! conditional source data. The current utterance is the only new assertion;
//! no earlier request becomes current permission.
use super::*;
fn source_rows(s:&Interaction)->Result<Vec<(&Fact,Value)>,String>{
 let passages=s.evidence.historical_owner_passages()?;
 let mut rows=vec![];
 for f in &s.knowledge.bases{
  if f.epistemic!=Epistemic::Hypothesis||!f.valid.contains(s.time){continue;}
  for p in &passages{let Some(root)=p["sourceRoot"].as_str()else{continue;};
   if f.sources.iter().any(|r|r==root){rows.push((f,p.clone()));}
  }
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

 let Some((language,lemma))=original.predicate.split_once(':').filter(|(l,w)|matches!(*l,"fr"|"de")&&!w.contains(':'))else{return Ok(vec![]);};let [a,b]=original.arguments.as_slice()else{return Ok(vec![]);};let(Some(a),Some(b))=(a.as_str(),b.as_str())else{return Ok(vec![]);};
 if record["foreignMeaning"]["foreignRoleShape"]["completeSourceCoverage"]!=true{return Ok(vec![]);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?||rows.len()>128{return Ok(vec![]);}
 let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/2);let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);
 let senses=inter.english_senses(language,lemma,Some("VERB"),cancel)?;let mut result=vec![];
 for (f,p) in rows.iter().filter(|(f,_)|f.atom.arguments.len()==2&&f.atom.negative!=original.negative){
  if cancel.load(Ordering::Acquire){return Ok(vec![]);}
  if f.atom.predicate.contains(':'){continue;}
  let [x,y]=f.atom.arguments.as_slice()else{continue;};let(Some(x),Some(y))=(x.as_str(),y.as_str())else{continue;};
  let mut predicate_witness=vec![];for sense in &senses{if let Some(role)=super::super::interlingual_dialogue::english_role_witness(&mut english,&f.atom.predicate,sense["englishSourceSynset"].as_str().unwrap_or(""),cancel)?{predicate_witness.push(json!({"originalForeignSense":sense,"canonicalRoleWitness":role}));}}
  if predicate_witness.is_empty(){continue;}
  let Some(subject)=nominal_equivalence(language,a,x,&mut inter,&mut english,cancel)?else{continue;};let Some(object)=nominal_equivalence(language,b,y,&mut inter,&mut english,cancel)?else{continue;};
  if !head_overlap(&subject)||!head_overlap(&object){continue;}
  // Different referents that match the lexical head remain competitors,
  // even where only one carries opposite polarity in the historical data.
  let mut tuples=BTreeSet::new();
  let current=s.knowledge.bases.iter().filter(|r|owner_target(r,s)&&r.atom.predicate==f.atom.predicate&&r.atom.arguments.len()==2);
  let historical=rows.iter().map(|(r,_)|*r).filter(|r|r.atom.predicate==f.atom.predicate&&r.atom.arguments.len()==2);
  for other in historical.chain(current).take(129){
   if cancel.load(Ordering::Acquire){return Ok(vec![]);}
   let (Some(x),Some(y))=(other.atom.arguments[0].as_str(),other.atom.arguments[1].as_str())else{continue;};
   if nominal_equivalence(language,a,x,&mut inter,&mut english,cancel)?.as_ref().is_some_and(head_overlap)&&nominal_equivalence(language,b,y,&mut inter,&mut english,cancel)?.as_ref().is_some_and(head_overlap){tuples.insert(json!(other.atom.arguments).to_string());}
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
  let exact=exact_candidates(&rows,original);let candidates=if exact.is_empty(){cross_candidates(s,&rows,original,record,grant,cancel)?}else{exact};
  let mut groups=BTreeMap::<String,Vec<Value>>::new();for row in candidates{groups.entry(row["replacementAtom"].to_string()).or_default().push(row);}
  if groups.is_empty(){return Ok(false);}
  if groups.len()!=1{
   let options=groups.into_values().flatten().map(|r|json!({"possiblePriorHistoricalStatement":r["historicalWitness"],"possibleCurrentReplacement":r["replacementAtom"]})).collect::<Vec<_>>();
   s.meaning=json!({"act":"source-conversation-clarification","originalSource":s.source,"historicalCorrectionAmbiguous":true,"readOnly":true});
   s.answers=json!({"status":"historical-owner-correction-ambiguous","historicalTargetCandidates":options,"noHistoricalOrCurrentFactsChanged":true,"externalEffectsAuthorized":false});
   s.responses.push(json!({"text":"I found more than one earlier proposition that could be the target of your correction. Please identify which earlier statement you mean; I have not changed the recorded facts."}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;return Ok(true);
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
 let passages=s.evidence.historical_owner_passages()?;if passages.len()<2||passages.len()>12{return Ok(vec![]);}
 let mut pairs=vec![];for newer in &passages{if newer["completeOriginalOwnerMessage"]!=true{continue;}let Some(index)=newer["originalOwnerMessageIndex"].as_u64()else{continue;};let Some(previous)=index.checked_sub(2)else{continue;};for older in &passages{if older["completeOriginalOwnerMessage"]==true&&older["originalConversation"]==newer["originalConversation"]&&older["originalOwnerMessageIndex"].as_u64()==Some(previous){pairs.push((older.clone(),newer.clone()));}}}
 pairs.sort_by_key(|(_,p)|(p["originalConversation"].as_str().unwrap_or("").to_owned(),p["originalOwnerMessageIndex"].as_u64().unwrap_or(0)));pairs.truncate(4);
 let historical_roots=passages.iter().filter_map(|p|p["sourceRoot"].as_str()).collect::<BTreeSet<_>>();let mut receipts=vec![];
 for (older,newer) in pairs{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: reviewed historical correction interpretation".into());}let (Some(prior_root),Some(correction_root),Some(text))=(older["sourceRoot"].as_str(),newer["sourceRoot"].as_str(),newer["originalText"].as_str())else{continue;};if prior_root==correction_root||text.len()>4096||!s.knowledge.bases.iter().any(|f|f.epistemic==Epistemic::Hypothesis&&f.sources.iter().any(|r|r==prior_root)){continue;}
  // Use only the historical original text as the correction being read;
  // restore the actual current request before reasoning or reporting.
  let original_text=std::mem::replace(&mut s.text,text.to_owned());let original_source=std::mem::replace(&mut s.source,correction_root.to_owned());let original_language=std::mem::replace(&mut s.language,"auto".into());
  let result=super::read_marker(s,grant,cancel);s.text=original_text;s.source=original_source;s.language=original_language;let Some(record)=result?else{continue;};
  let Ok(originals)=atoms(&record["foreignMeaning"])else{continue;};if originals.is_empty()||originals.len()>8{continue;}
  let rows=source_rows(s)?.into_iter().filter(|(f,p)|p["sourceRoot"]==prior_root&&f.sources.iter().filter(|r|historical_roots.contains(r.as_str())).all(|r|r==prior_root)).collect::<Vec<_>>();if rows.is_empty(){continue;}
  let mut selected=vec![];let mut unique=BTreeSet::new();let mut complete=true;
  for original in &originals{let exact=exact_candidates(&rows,original);let candidates=if exact.is_empty(){cross_candidates(s,&rows,original,&record,grant,cancel)?}else{exact};let keys=candidates.iter().map(|r|json!([r["replacementAtom"],r["historicalWitness"]["historicalFactId"]]).to_string()).collect::<BTreeSet<_>>();if keys.len()!=1{complete=false;break;}let Some(candidate)=candidates.into_iter().next()else{complete=false;break;};if candidate["actualAdditiveAlternativeEvidence"].as_array().is_some_and(|v|!v.is_empty()&&!v.iter().any(|r|r["actualHistoricalPassage"]["sourceRoot"]==prior_root)){complete=false;break;}let Some(id)=candidate["historicalWitness"]["historicalFactId"].as_str()else{complete=false;break;};if !unique.insert(id.to_owned()){complete=false;break;}selected.push(candidate);}
  if !complete||selected.len()!=originals.len(){continue;}
  let mut added=vec![];let mut changes=vec![];for candidate in &selected{let replacement=decode::<Atom>(&candidate["replacementAtom"],"recalled historical conditional replacement")?;let prior=decode::<Atom>(&candidate["historicalWitness"]["priorAtom"],"recalled historical prior atom")?;if replacement!=prior.opposite(){complete=false;break;}let mut roots=candidate["historicalWitness"]["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();roots.insert(prior_root.into());roots.insert(correction_root.into());let sources=roots.into_iter().collect::<Vec<_>>();let id=digest("control.reviewed-historical-correction",&json!([sources,replacement]))?;added.push(Fact{id:id.clone(),atom:replacement.clone(),epistemic:Epistemic::Hypothesis,sources,valid:Default::default()});changes.push(json!({"priorFactId":candidate["historicalWitness"]["historicalFactId"],"priorAtom":prior,"priorSources":candidate["historicalWitness"]["priorSources"],"replacementAtoms":[replacement],"conditionalReplacementFactId":id,"exactSourceRoleWitness":candidate,"priorHistoricalStatementPreservedAsOriginalSource":true,"replacementNotPresentFact":true}));}
  if !complete{continue;}let mut bases=s.knowledge.bases.iter().filter(|f|!unique.contains(&f.id)).cloned().collect::<Vec<_>>();for f in added{if !bases.iter().any(|b|b.id==f.id){bases.push(f);}}s.knowledge=ReasonState::new(bases,s.knowledge.rules.clone())?;
  receipts.push(json!({"schema":"asterion.control.reviewed-historical-correction-replay/1","priorSource":older,"correctionSource":newer,"originalRepairMarkerEvidence":record["markerEvidence"],"correctionLanguage":record["language"],"changes":changes,"sourceRoots":[prior_root,correction_root],"allOriginalCorrectionClausesCovered":true,"actualAdjacentOriginalMessageIndexesRevalidated":true,"historicalSourceStatementsNotCurrentAuthority":true,"conditionalCorrectionOnly":true,"externalEffectsAuthorized":false}));
 }
 Ok(receipts)
}
