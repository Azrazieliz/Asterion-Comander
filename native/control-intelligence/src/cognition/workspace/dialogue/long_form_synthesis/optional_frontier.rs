//! Preserve productive optional inquiry search without making speculative
//! enumeration a prerequisite to the owner's already completed original
//! report. An explicit expansion may continue the exact same independent
//! source frontier; changed premises force fresh reasoning.
use super::*;

const SCHEMA:&str="asterion.control.renewable-source-report-inquiry-frontier/1";
fn original_scope(s:&Interaction)->Result<String,String>{digest("control.source-report-original-inquiry-scope",&json!([s.meaning["originalSource"],s.meaning["originalObjective"],s.meaning["topics"],s.meaning["explicitTargets"]]))}
fn claim_scope(c:&Cursor)->Result<String,String>{digest("control.source-report-current-exact-claim-cohort",&json!([c.claims,c.neighbors]))}
pub(super) fn required_target(row:&Value)->bool{
 row["actualOriginalOwnerRequiredReportTarget"]==true||row["origin"]=="original-proposition-content"||row["sourceSpan"].is_array()||
 row["actualAdditionalExactSourceInquiries"].as_array().is_some_and(|v|v.iter().any(|r|r["actualOriginalOwnerRequiredReportTarget"]==true||r["origin"]=="original-proposition-content"||r["sourceSpan"].is_array()))
}
pub(super) fn defer_target(c:&mut Cursor,blocker:Value){
 c.optional_pending_target_index=Some(c.target_index);c.optional_target_checkpoint=c.child.take();c.optional_gap=blocker;
 if let Some(row)=c.targets.get_mut(c.target_index){row["actualOptionalInquiryProofDeferred"]=json!(true);}
 c.stage="abduce".into();c.target_index=0;
}
pub(super) fn defer_abduction(c:&mut Cursor,blocker:Value){
 c.optional_abduction=json!({"actualOriginalAbductionStage":c.stage,"actualTargetIndex":c.target_index,"actualChildCheckpoint":c.child.take(),"actualCandidateRows":std::mem::take(&mut c.candidate_rows),"actualCandidateIndex":c.candidate_index,"actualOriginalWorkGap":blocker});
 c.stage="render".into();c.position=0;c.candidate_index=0;
}
pub(super) fn make(s:&Interaction,c:&Cursor)->Result<Value,String>{
 if c.source_agenda_complete&&c.optional_pending_target_index.is_none()&&c.optional_abduction.is_null(){return Ok(Value::Null);}
 let body=json!({"schema":SCHEMA,"actualOriginalInquiryScopeDigest":original_scope(s)?,"actualCurrentClaimCohortDigest":claim_scope(c)?,"actualKnowledgeRevision":s.knowledge.revision,"actualEvaluationTime":s.time,
  "actualOriginalObjectiveSource":s.meaning["originalSource"],"actualOriginalObjectiveSha256":s.meaning["originalObjective"].as_str().map(|text|asterion_store::persistence::hash(text.as_bytes())),
  "actualSourceAgenda":c.source_agenda,"actualSourceAgendaEnumerationComplete":c.source_agenda_complete,"actualIndependentTargetRows":c.targets,"actualRetainedConditionalHypotheses":c.hypotheses,
  "actualOptionalTargetPosition":c.optional_pending_target_index,"actualOptionalTargetCheckpoint":c.optional_target_checkpoint,"actualOptionalAbductionFrontier":c.optional_abduction,"actualOptionalDiscoveryGap":c.optional_gap,
  "actualNoRequiredOriginalQuestionDeferredByOptionalAllocation":true,"externalEffectsAuthorized":false});
 Ok(json!({"body":body,"digest":digest("control.source-report-optional-inquiry-frontier",&body)?}))
}
/// Restore only an explicit expansion of the exact selected previous
/// report under unchanged original scope, current knowledge and source
/// claim/role inventory. Old answers never silently become new truth after
/// a correction or withdrawn source.
pub(super) fn restore(s:&Interaction,c:&mut Cursor,memory:u64)->Result<bool,String>{
 if c.optional_restored{return Ok(false);}c.optional_restored=true;
 if s.meaning["revisionMode"]!="expanded-source-coverage"{return Ok(false);}
 let Some(prior_digest)=s.meaning["revisesReportDigest"].as_str()else{return Ok(false);};
 let Some(report)=s.discourse[CATALOG].as_array().into_iter().flatten().find(|r|r["digest"]==prior_digest&&valid(r))else{return Ok(false);};
 let record=&report["actualRenewableOptionalInquiryFrontier"];let b=&record["body"];
 if b["schema"]!=SCHEMA||record["digest"].as_str()!=digest("control.source-report-optional-inquiry-frontier",b).ok().as_deref()||b["actualOriginalInquiryScopeDigest"]!=original_scope(s)?||
  b["actualCurrentClaimCohortDigest"]!=claim_scope(c)?||b["actualKnowledgeRevision"]!=s.knowledge.revision||b["actualEvaluationTime"]!=json!(s.time)||
  b["actualOriginalObjectiveSource"]!=s.meaning["originalSource"]||b["externalEffectsAuthorized"]!=false||b["actualNoRequiredOriginalQuestionDeferredByOptionalAllocation"]!=true||
  crate::cognition::workspace::serialized_extent(record)?.saturating_mul(4)>memory{return Ok(false);}
 let agenda=decode::<source_agenda::Agenda>(&b["actualSourceAgenda"],"retained optional source report inquiry agenda")?;
 if !agenda.required_complete(){return Ok(false);}
 let targets=decode::<Vec<Value>>(&b["actualIndependentTargetRows"],"retained original report target rows")?;
 let hypotheses=decode::<Vec<Value>>(&b["actualRetainedConditionalHypotheses"],"retained source report conditional routes")?;
 let position=b["actualOptionalTargetPosition"].as_u64().and_then(|v|usize::try_from(v).ok());
 if position.is_some_and(|i|i>=targets.len()||required_target(&targets[i])){return Ok(false);}
 // Existing required original target proofs must have actual closure on
 // the same knowledge/time before an optional-only frontier can restore.
 if targets.iter().filter(|row|required_target(row)).any(|row|row["actualProof"]["closureComplete"]!=true){return Ok(false);}
 c.source_agenda=agenda;c.source_agenda_complete=b["actualSourceAgendaEnumerationComplete"]==true;c.targets=targets;c.hypotheses=hypotheses;c.optional_gap=b["actualOptionalDiscoveryGap"].clone();c.optional_abduction=b["actualOptionalAbductionFrontier"].clone();
 c.optional_pending_target_index=None;c.optional_target_checkpoint=None;
 if let Some(index)=position{c.target_index=index;c.child=b.get("actualOptionalTargetCheckpoint").filter(|v|!v.is_null()).cloned();c.stage="target-proof".into();}
 else{c.target_index=c.targets.len();c.child=None;c.stage=if c.source_agenda_complete{"target-proof"}else{"targets"}.into();}
 Ok(true)
}
pub(super) fn restore_abduction(c:&mut Cursor)->Result<bool,String>{
 if c.optional_abduction.is_null(){return Ok(false);}
 let b=std::mem::take(&mut c.optional_abduction);
 let Some(stage)=b["actualOriginalAbductionStage"].as_str().filter(|v|matches!(*v,"abduce"|"qualify"))else{return Err("E_CONTINUATION: optional source report abduction stage".into());};
 let Some(index)=b["actualTargetIndex"].as_u64().and_then(|i|usize::try_from(i).ok()).filter(|i|*i<c.targets.len())else{return Err("E_CONTINUATION: optional source report abduction target".into());};
 c.stage=stage.into();c.target_index=index;c.child=b.get("actualChildCheckpoint").filter(|v|!v.is_null()).cloned();
 c.candidate_rows=decode(&b["actualCandidateRows"],"retained optional independently proposed conditional routes")?;
 c.candidate_index=b["actualCandidateIndex"].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_CONTINUATION: optional source report conditional route position")?;
 if c.candidate_index>c.candidate_rows.len(){return Err("E_CONTINUATION: optional source report candidate frontier".into());}Ok(true)
}
