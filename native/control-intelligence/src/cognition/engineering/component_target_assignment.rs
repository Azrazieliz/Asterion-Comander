//! Joint assignment of actual source component implementations to original
//! requested languages. Greedy first-fitting selection can strand a required
//! target that only one later/earlier source component can actually lower to.
use super::*;
pub(super) struct Candidate{pub language:String,pub files:Vec<Value>,pub manifest:Value}
pub(super) struct Prepared{pub parameter:String,pub worker_digest:String,pub assigned:Option<String>,pub replays:Vec<Value>,pub representation:Vec<Value>,pub candidates:Vec<Candidate>,pub failures:Vec<Value>}
fn augment(language:&str,domains:&[Prepared],assigned:&mut BTreeMap<usize,String>,visited:&mut BTreeSet<usize>)->bool{
 for(i,row)in domains.iter().enumerate(){if !row.candidates.iter().any(|c|c.language==language)||!visited.insert(i){continue;}
  let old=assigned.get(&i).cloned();if old.is_none()||augment(old.as_deref().unwrap(),domains,assigned,visited){assigned.insert(i,language.into());return true;}
 }false
}
pub(super) fn select(domains:&[Prepared],required:&BTreeSet<String>,coordinator:&str)->Result<(Vec<String>,Value),String>{
 let mut requirements=required.iter().cloned().collect::<Vec<_>>();requirements.sort_by_key(|l|domains.iter().filter(|d|d.candidates.iter().any(|c|&c.language==l)).count());let mut matching=BTreeMap::new();
 for l in &requirements{if !augment(l,domains,&mut matching,&mut BTreeSet::new()){return Err(format!("E_SCOPE: original language {l} cannot be jointly assigned to a distinct admitted source component; exact source-role domains: {}",json!(domains.iter().map(|d|d.candidates.iter().map(|c|&c.language).collect::<Vec<_>>()).collect::<Vec<_>>()))));}}
 let mut used=BTreeSet::from([coordinator.to_owned()]);used.extend(matching.values().cloned());let mut selected=vec![];
 for(i,row)in domains.iter().enumerate(){let language=if let Some(language)=matching.get(&i){language.clone()}else{let mut choices=row.candidates.iter().map(|c|c.language.clone()).collect::<Vec<_>>();choices.sort_by_key(|l|(used.contains(l),row.assigned.as_ref()!=Some(l)));choices.into_iter().next().ok_or("E_SCOPE: original source component has no admitted target lowering")?};used.insert(language.clone());selected.push(language);}
 if used.len()<2{return Err("E_SCOPE: source component assignment does not establish a genuine multi-language architecture".into());}
 Ok((selected.clone(),json!({"actualRequiredOriginalWorkerLanguages":required,"actualDistinctRequiredLanguageSourceComponentMatching":matching,"actualSourceCompilerAdmittedLanguageDomains":domains.iter().map(|d|json!({"languages":d.candidates.iter().map(|c|&c.language).collect::<Vec<_>>(),"actualOtherTargetBlockers":d.failures,"actualOriginalExplicitRoleLanguage":d.assigned})).collect::<Vec<_>>(),"actualJointSelectedComponentLanguages":selected,"actualCoordinatorLanguage":coordinator,"actualHostCompilationEstablished":false})))
}
