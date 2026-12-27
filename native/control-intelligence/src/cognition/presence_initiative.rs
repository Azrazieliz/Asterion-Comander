//! Shared native initiative deliberation for the Elysium manifestation.
//! Candidate Work outcomes are exact host-reviewed presentation proposals.
//! Explicit owner open/dismiss observations influence future prioritization
//! through source-revocable, project-scoped evidence; no fact, permission,
//! model acceptance, or external action derives from this policy.
use serde::Deserialize;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
#[derive(Deserialize)]#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Candidate{index:usize,id:String,result_digest:String,project:String,operation:String,status:String,priority:i64,created_ms:u64,updated_ms:u64}
#[derive(Deserialize)]#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Feedback{record_id:String,task_id:String,result_digest:String,project:String,operation:String,status:String,opened:bool,observed_ms:u64}
fn pin(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
fn text(s:&str,max:usize)->bool{!s.is_empty()&&s.len()<=max&&!s.chars().any(char::is_control)}
fn kind(s:&str)->bool{matches!(s,"completed"|"blocked")}
fn valid(c:&Candidate,now:u64)->bool{text(&c.id,200)&&pin(&c.result_digest)&&text(&c.project,200)&&text(&c.operation,200)&&c.operation.starts_with("cognition.")&&kind(&c.status)&&c.created_ms>0&&c.updated_ms>=c.created_ms&&c.updated_ms<=now}
fn valid_feedback(f:&Feedback,now:u64)->bool{text(&f.record_id,300)&&text(&f.task_id,200)&&pin(&f.result_digest)&&text(&f.project,200)&&text(&f.operation,200)&&f.operation.starts_with("cognition.")&&kind(&f.status)&&f.observed_ms>0&&f.observed_ms<=now}
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native presence initiative".into())}else{Ok(())}}
pub(super) fn select(q:&Value,c:&AtomicBool)->Result<Value,String>{
 if q["quiet"]==true{return Ok(json!({"state":"quiet","proposal":null,"externalEffectsAuthorized":false}));}
 let now=q["observedAtMs"].as_u64().filter(|n|*n>0).ok_or("E_INPUT: exact observed presence time")?;
 let candidates:Vec<Candidate>=serde_json::from_value(q["candidates"].clone()).map_err(|_|"E_INPUT: exact current reviewed outcome descriptors")?;
 let feedback:Vec<Feedback>=serde_json::from_value(q["feedback"].clone()).map_err(|_|"E_INPUT: exact active review observations")?;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);if super::engineering::resident_bytes(q)?.saturating_mul(4)>memory{return Err("E_RESOURCE: native initiative evidence resident extent".into());}
 let mut ids=BTreeSet::new();let mut row_indices=BTreeSet::new();
 for v in &candidates{stop(c)?;if !valid(v,now)||!ids.insert(&v.id)||!row_indices.insert(v.index){return Err("E_EVIDENCE: current presentation candidate identity".into());}}
 let mut records=BTreeSet::new();let mut outcome=BTreeSet::new();let mut by= BTreeMap::<(&str,&str),Vec<&Feedback>>::new();
 for f in &feedback{stop(c)?;if !valid_feedback(f,now)||!records.insert(&f.record_id)||!outcome.insert((&f.task_id,&f.result_digest)){return Err("E_EVIDENCE: repeated or invalid owner review observation".into());}by.entry((&f.project,&f.operation)).or_default().push(f);}
 let agenda=super::presence_agenda::Agenda::from_request(q)?;
 let mut ranked=vec![];
 for v in &candidates{
  stop(c)?;if outcome.contains(&(&v.id,&v.result_digest)){continue;}
  let mut opened=0.;let mut dismissed=0.;let mut exact=0u64;let mut related=0u64;let mut witness=vec![];
  for f in by.get(&(v.project.as_str(),v.operation.as_str())).into_iter().flatten(){
   stop(c)?;let same=f.status==v.status;let weight=if same{1.}else{0.25};
   let age=now-f.observed_ms;let time_weight=(-std::f64::consts::LN_2*age as f64/(7.*24.*3600.*1000.)).exp();
   let w=weight*time_weight;if f.opened{opened+=w;}else{dismissed+=w;}
   if same{exact+=1;}else{related+=1;}witness.push(&f.record_id);
  }
  let a=1.+opened;let b=1.+dismissed;let posterior=a/(a+b);let uncertainty=(a*b/((a+b)*(a+b)*(a+b+1.))).sqrt();
  let utility=posterior+0.30*uncertainty; // new outcome kinds remain explorable
  let impact=agenda.impact(&v.id,c)?;
  ranked.push((v,utility,posterior,uncertainty,exact,related,witness,impact));
 }
 ranked.sort_by(|a,b|b.0.priority.cmp(&a.0.priority).then(b.7.highest_priority.cmp(&a.7.highest_priority)).then(b.7.immediate_readiness_count.cmp(&a.7.immediate_readiness_count)).then(b.7.transitively_proposed_count.cmp(&a.7.transitively_proposed_count)).then(a.7.unresolved_prerequisite_count.cmp(&b.7.unresolved_prerequisite_count)).then(b.7.count.cmp(&a.7.count)).then(b.1.total_cmp(&a.1)).then(b.0.updated_ms.cmp(&a.0.updated_ms)).then(a.0.id.cmp(&b.0.id)));
 let show=|r:&(&Candidate,f64,f64,f64,u64,u64,Vec<&String>,super::presence_agenda::Impact)|json!({"index":r.0.index,"taskId":r.0.id,"resultDigest":r.0.result_digest,"ownerPriority":r.0.priority,"sourceProject":r.0.project,"operation":r.0.operation,"status":r.0.status,"posteriorOpenFrequency":r.2,"posteriorUncertainty":r.3,"ordinalInitiativeUtility":r.1,"exactOperationOutcomeObservations":r.4,"relatedOperationObservations":r.5,"actualFeedbackRecordIds":r.6,"proposalOnly":true,"unfinishedDependentObjectives":r.7.count,"highestPriorityLinkedObjective":r.7.witness,"dependencyCycleEncountered":r.7.unresolved_cycle,"directDependentTasksPotentiallyReady":r.7.immediate_readiness_count,"conditionallyReachableDownstreamTasks":r.7.transitively_proposed_count,"otherActualUnresolvedPrerequisiteCount":r.7.unresolved_prerequisite_count,"actualSourceDependencyReadinessReasoning":r.7.readiness_witness});
 Ok(json!({"schema":"asterion.control.native-presence-initiative-deliberation/1","state":if ranked.is_empty(){"no-current-proposal"}else{"proposed"},"proposal":ranked.first().map(show),"competingCurrentCandidates":ranked.iter().scan(0u64,|used,r|{let v=show(r);*used=used.saturating_add(super::engineering::resident_bytes(&v).unwrap_or(u64::MAX));(*used<=memory/8).then_some(v)}).collect::<Vec<_>>(),"actualAdmittedFeedbackCount":records.len(),"ownerPriorityPreserved":true,"ownerSatisfactionEstablished":false,"subjectiveConsciousnessClaimed":false,"externalEffectsAuthorized":false,"externalModel":false}))
}
