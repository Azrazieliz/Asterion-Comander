//! Requirement completion over a growing isolated owned-source architecture.
//! Earlier independently generated modules become ordinary source inputs for
//! later construction. Each continuation is qualified against the exact
//! current proposed source image; the original installed image remains the
//! sole activation predecessor. No prior candidate becomes learned truth.
use super::*;
fn edits_preserved(original:Option<&str>,current:&str,after:&str)->bool{
 // An added module may acquire new declarations, but this pass cannot
 // remove or replace its earlier generated source. For existing files,
 // track previous replacement bytes in the CURRENT coordinates.
 let new=hunks(current,after);
 let Some(original)=original else{return new.iter().all(|h|h.start==h.end);};
 let mut blocked=vec![];let mut delta=0i128;for h in hunks(original,current){let at=h.start as i128+delta;if at<0||at>current.len()as i128{return false;}let start=at as usize;let end=start.saturating_add(h.replacement.len());if end>current.len(){return false;}blocked.push((start,end));delta+=h.replacement.len()as i128-(h.end-h.start)as i128;}
 new.iter().all(|h|blocked.iter().all(|(a,z)|if h.start==h.end{h.start<=*a||h.start>=*z}else if a==z{h.end<=*a||h.start>=*a}else{h.end<=*a||h.start>=*z}))
}
fn extend(original:&Value,current:&Value,prior:&Value,proposal:&Value)->R<Option<(Value,Value)>>{
 let Ok((revised,stage))=compose(current,&[proposal.clone()])?else{return Ok(None);};
 // Exact before/after source for each stage is admitted by the same
 // existing transaction validator. Reject destructive rewriting of an
 // already selected original requirement's newly produced source.
 for row in stage["sourceEdits"].as_array().into_iter().flatten(){let path=nonempty(row,"path")?;let Some(old)=source_file(current,&path)else{continue;};let before=old["source"].as_str().ok_or("E_INTEGRITY: isolated source predecessor bytes")?;let after=row["afterSource"].as_str().ok_or("E_INTEGRITY: isolated source successor bytes")?;let orig=source_file(original,&path).and_then(|r|r["source"].as_str());if !edits_preserved(orig,before,after){return Ok(None);}}
 let original_manifest=manifest(original)?;let new_manifest=manifest(&revised)?;
 if original_manifest.keys().any(|k|!new_manifest.contains_key(k)){return Err("E_INTEGRITY: incremental candidate removed original source".into());}
 let mut changed=vec![];for(path,pin)in &new_manifest{if original_manifest.get(path)==Some(pin){continue;}let before=source_file(original,path);let after=source_file(&revised,path).ok_or("E_INTEGRITY: isolated source manifest successor missing")?;
 if !allowed(path)||before.is_some_and(|r|!preserves_authority_statements(r["source"].as_str().unwrap_or(""),after["source"].as_str().unwrap_or(""))){return Ok(None);}
 changed.push(json!({"path":path,"beforeSource":before.map(|r|r["source"].clone()),"beforeSha256":before.map(|r|r["sha256"].clone()),"afterSource":after["source"],"afterSha256":pin}));}
 let mut transaction=prior.clone();let history=transaction["actualSequentialSourceConstructionStages"].as_array().cloned().unwrap_or_default();let mut history=history;
 let stage_pin=digest("control.self-development.incremental-exact-stage",&stage)?;
 history.push(json!({"actualStageInputSourceRevision":current["revision"],"actualStageInputManifestDigest":digest("control.self-development.incremental-input",&json!(manifest(current)?))?,"actualStageOutputManifestDigest":digest("control.self-development.incremental-output",&json!(new_manifest))?,"actualStageTransactionDigest":stage_pin,"actualStageSourceCandidateProvenance":stage["actualSourceCandidateProvenance"],"actualStageChangedSourcePins":stage["sourceEdits"].as_array().into_iter().flatten().map(|r|json!({"path":r["path"],"beforeSha256":r["beforeSha256"],"afterSha256":r["afterSha256"]})).collect::<Vec<_>>(),"actualPreviouslyGeneratedSourcePreserved":true,"actualStageOwnerActivationAuthorized":false}));
 transaction["sourceEdits"]=json!(changed);transaction["candidateSourceManifest"]=json!(new_manifest);transaction["actualSequentialSourceConstructionStages"]=json!(history);
 let candidate=apply_transaction(original,&transaction)?;if manifest(&candidate)?!=manifest(&revised)?{return Err("E_INTEGRITY: incremental combined source transaction failed exact reconstruction".into());}Ok(Some((candidate,transaction)))
}
fn progress(state:&Value,why:&str)->Value{json!({"phase":"actual-native-incremental-original-requirement-architecture","actualPendingOriginalClauseSpans":state["remaining"],"actualCurrentClauseOffset":state["offset"],"actualCompletedSequentialSourceStages":state["transaction"]["actualSequentialSourceConstructionStages"].as_array().map_or(0,Vec::len),"actualCurrentStage":why,"productionActivationAuthorized":false})}
pub(super) fn initial(transaction:Value,original_index:Value,portfolio_summary:Value)->Value{
 let remaining=transaction["actualSourcePortfolioSelection"]["actualOriginalClauseConstructionUnresolved"].clone();
 json!({"phase":"incremental-architecture","transaction":transaction,"originalIndex":original_index,"portfolioSummary":portfolio_summary,"remaining":remaining,"offset":0,"roundProgress":false,"actualStageAttempts":[]})
}
pub(super) fn advance(q:&Value,objective:&str,root:&str,deficiency:&Value,identity:&Value,mut state:Value,memory:u64,work:u64,b:&mut Budget,c:&AtomicBool)->R<Value>{
 let original=&q["snapshot"];let original_index=state["originalIndex"].clone();repository::validate_completed_index(original,&original_index,c)?;
 let current=apply_transaction(original,&state["transaction"])?;
 let remaining:Vec<(usize,usize)>=serde_json::from_value(state["remaining"].clone()).map_err(|e|e.to_string())?;
 let offset=state["offset"].as_u64().ok_or("E_INTEGRITY: exact incremental source clause cursor")?as usize;
 if offset>=remaining.len(){
  if !remaining.is_empty()&&state["roundProgress"]==true{state["offset"]=json!(0);state["roundProgress"]=json!(false);let p=progress(&state,"new-source-may-enable-prior-unresolved-obligations");return suspend(identity,state,p,b);}
  // All original clauses have either produced exact source proposals or
  // exhausted the native routes on this source image. Reopen final source
  // once and carry unresolved scopes into explicit acceptance obligations.
  let mut transaction=state["transaction"].clone();transaction["actualIncrementalRequirementCompletion"]=json!({"actualRemainingOriginalClauseSpans":remaining,"actualSourceRevisionAttempts":state["actualStageAttempts"],"actualSourceConstructionCompleteForAllClauses":remaining.is_empty(),"actualFullOriginalMeaningEstablished":false});
  let candidate=apply_transaction(original,&transaction)?;let edited=transaction["sourceEdits"].as_array().into_iter().flatten().filter_map(|r|r["path"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
  let predecessor=source_link_witness(&original_index,&edited);let behavior_plan=behavior_review::plan(&original_index,&transaction)?;
  let index=repository::indexed_source_revision(original,&original_index,&candidate,memory,work,c)?;
  let next=json!({"phase":"candidate-index","transaction":transaction,"predecessorLinks":predecessor,"portfolioSummary":state["portfolioSummary"],"behaviorPlan":behavior_plan,"candidateIndexCheckpoint":index["checkpoint"]});
  if index["complete"]!=true{return suspend(identity,next,index["progress"].clone(),b);}return review_behavior(q,objective,identity,next,index,b,c);
 }
 let index=if state["currentIndex"].is_object(){state["currentIndex"].clone()}else if state["currentIndexCheckpoint"].is_object(){repository::index(&json!({"snapshot":current,"checkpoint":state["currentIndexCheckpoint"],"grant":{"memoryBytes":memory,"work":work}}),c)?}else{repository::indexed_source_revision(original,&original_index,&current,memory,work,c)?};
 if index["complete"]!=true{state["currentIndexCheckpoint"]=index["checkpoint"].clone();let p=progress(&state,"indexing-exact-isolated-source");return suspend(identity,state,p,b);}
 repository::validate_completed_index(&current,&index,c)?;state["currentIndex"]=index.clone();state["currentIndexCheckpoint"]=Value::Null;
 let(a,z)=remaining[offset];let clause=objective.get(a..z).ok_or("E_INTEGRITY: original incremental clause span")?;
 if state["actualStageAttempts"].as_array().into_iter().flatten().any(|r|r["actualOriginalClauseSpan"]==json!([a,z])&&r["actualStageOriginalSourceIdentity"]==current["revision"]){state["offset"]=json!(offset+1);let p=progress(&state,"unchanged-source-clause-already-examined");return suspend(identity,state,p,b);}
 let subroot=format!("{root}:incremental:{}:{a}:{z}",nonempty(&current,"revision")?);
 let mut child=q.clone();child["snapshot"]=current.clone();
 // Original behavior observations may describe the predecessor but have
 // not independently established behavior of any generated source. Keep
 // deficiency and original provenance; do not re-label old observation data.
 child.as_object_mut().unwrap().remove("sourceObservations");
 let result=owned_goal(&child,clause,&subroot,deficiency,&index,&state["activeGoalContinuation"],c)?;
 let found=candidates(&child,&result,Some((a,z)),b,c)?;
 if found.is_empty(){if let Some(pending)=pending_route(&result){let pin=digest("control.self-development.incremental-native-goal-pending",&pending)?;if state["activeGoalContinuationDigest"]!=pin{state["activeGoalContinuation"]=pending;state["activeGoalContinuationDigest"]=json!(pin);let p=progress(&state,"native-clause-mechanism-search-pending");return suspend(identity,state,p,b);}}}
 let mut alternatives=BTreeMap::<String,Value>::new();let mut destructive=0usize;for proposal in &found{if proposal["actualOriginalCandidateScopeAttachmentIntegrated"]==false{continue;}if let Some((_,tx))=extend(original,&current,&state["transaction"],proposal)?{let pin=digest("control.self-development.incremental-output-manifest",&tx["candidateSourceManifest"])?;alternatives.entry(pin).or_insert(tx);}else{destructive+=1;}}
 let count=alternatives.len();state["actualStageAttempts"].as_array_mut().ok_or("E_INTEGRITY: exact incremental attempt history")?.push(json!({"actualOriginalClauseSpan":[a,z],"actualStageOriginalSourceIdentity":current["revision"],"actualOriginalClauseRouteState":result["state"],"actualCandidateAlternativeCount":found.len(),"actualNondestructiveExactSourceAlternatives":alternatives.keys().collect::<Vec<_>>(),"actualConflictingPriorSourceProposals":destructive,"actualCandidateSelected":count==1,"actualIndependentBehaviorEstablished":false}));
 if count==1{state["transaction"]=alternatives.into_values().next().unwrap();let mut remaining=remaining;remaining.remove(offset);state["remaining"]=json!(remaining);state["roundProgress"]=json!(true);state["currentIndex"]=Value::Null;state["currentIndexCheckpoint"]=Value::Null;}else{state["offset"]=json!(offset+1);}
 state["activeGoalContinuation"]=Value::Null;state["activeGoalContinuationDigest"]=Value::Null;let p=progress(&state,"completed-original-clause-search-quantum");suspend(identity,state,p,b)
}
