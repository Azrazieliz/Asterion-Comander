//! Joint assignment of actual source component implementations to original
//! requested languages. Greedy first-fitting selection can strand a required
//! target that only one later/earlier source component can actually lower to.
use super::*;
pub(super) struct Candidate{pub language:String,pub files:Vec<Value>,pub manifest:Value}
pub(super) struct Prepared{pub parameter:String,pub worker_digest:String,pub assigned:Option<String>,pub replays:Vec<Value>,pub representation:Vec<Value>,pub candidates:Vec<Candidate>,pub failures:Vec<Value>}
pub(super) fn select(domains:&[Prepared],required:&BTreeSet<String>,coordinator:&str,b:&mut Budget,c:&AtomicBool)->Result<(Vec<String>,Value),String>{
 let requirements=required.iter().cloned().collect::<Vec<_>>();let mut edges=Vec::with_capacity(requirements.len());
 // Each required language needs a distinct admitted component. Reuse the
 // same exact native correspondence mechanism as original perception and
 // document identity, rather than a second recursive greedy search. These
 // are compiler-admitted candidate implementations, not observed external
 // execution or an inferred exclusive real-world identity.
 for language in &requirements{
  let mut choices=Vec::new();for(i,row)in domains.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: joint original component target assignment".into());}b.spend(1,1)?;if row.candidates.iter().any(|r|&r.language==language){choices.push(i);}}
  choices.sort_by_key(|&i|(domains[i].assigned.as_ref()!=Some(language),i));edges.push(choices);
 }
 let original_grant=b.remaining_steps().min(b.remaining_primitive());let mut work=original_grant;
 let solved=control_perception_core::source_correspondence_assignment::forced_maximum(&edges,domains.len(),b.memory_limit()/4,&mut work,c);
 b.spend(original_grant.saturating_sub(work),original_grant.saturating_sub(work))?;let solved=solved?;
 if solved.assignments.cardinality!=requirements.len(){
  let missing=requirements.iter().enumerate().filter(|(i,_)|solved.assignments.left_to_right[*i].is_none()).map(|(_,l)|l).collect::<Vec<_>>();
  return Err(format!("E_SCOPE: original language set cannot be jointly assigned to distinct admitted source components; unmatched required roles: {}; exact source-role domains: {}",json!(missing),json!(domains.iter().map(|d|d.candidates.iter().map(|c|&c.language).collect::<Vec<_>>()).collect::<Vec<_>>())));
 }
 let matching=solved.assignments.left_to_right.iter().enumerate().filter_map(|(i,component)|component.map(|at|(at,requirements[i].clone()))).collect::<BTreeMap<_,_>>();
 let forced=solved.forced_left.iter().enumerate().filter_map(|(i,component)|component.map(|at|json!({"actualRequiredLanguage":requirements[i],"actualOriginalSourceComponentOrdinal":at}))).collect::<Vec<_>>();
 let mut used=BTreeSet::from([coordinator.to_owned()]);used.extend(matching.values().cloned());let mut selected=vec![];
 for(i,row)in domains.iter().enumerate(){let language=if let Some(language)=matching.get(&i){language.clone()}else{let mut choices=row.candidates.iter().map(|c|c.language.clone()).collect::<Vec<_>>();choices.sort_by_key(|l|(used.contains(l),row.assigned.as_ref()!=Some(l)));choices.into_iter().next().ok_or("E_SCOPE: original source component has no admitted target lowering")?};used.insert(language.clone());selected.push(language);}
 if used.len()<2{return Err("E_SCOPE: source component assignment does not establish a genuine multi-language architecture".into());}
 Ok((selected.clone(),json!({"actualRequiredOriginalWorkerLanguages":required,"actualDistinctRequiredLanguageSourceComponentMatching":matching,"actualForcedRequiredLanguageComponentAssignments":forced,"actualAllRequiredRolesMatchedBySharedNativeCorrespondence":true,"actualUnforcedCompatibleAssignmentsNotClaimedUnique":true,"actualSourceCompilerAdmittedLanguageDomains":domains.iter().map(|d|json!({"languages":d.candidates.iter().map(|c|&c.language).collect::<Vec<_>>(),"actualOtherTargetBlockers":d.failures,"actualOriginalExplicitRoleLanguage":d.assigned})).collect::<Vec<_>>(),"actualJointSelectedComponentLanguages":selected,"actualCoordinatorLanguage":coordinator,"actualHostCompilationEstablished":false})))
}
