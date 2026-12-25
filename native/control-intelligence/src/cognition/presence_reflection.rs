//! Elysium's initiative over the same source-backed cognition graph used by
//! Control. Competing observed reports are suggestions to inspect, not newly
//! asserted truth, permissions, notifications or external actions.
use serde::Deserialize;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
#[derive(Deserialize)]#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Record{id:String,digest:String,project:String,scope:String,subject:String,predicate:String,epistemic:String,source_ids:Vec<String>,record_ids:Vec<String>,observed_ms:u64,value:Value}
#[derive(Deserialize)]#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Goal{id:String,digest:String,project:String,scope:String,priority:i64,text:String}
fn pin(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
fn valid(s:&str,n:usize)->bool{!s.is_empty()&&s.len()<=n&&!s.chars().any(char::is_control)}
fn terms(s:&str)->BTreeSet<String>{s.split(|c:char|!c.is_alphanumeric()).filter(|w|w.chars().count()>2).map(str::to_lowercase).collect()}
fn words(r:&Record)->BTreeSet<String>{let mut a=terms(&r.subject);a.extend(terms(&r.predicate));if let Some(v)=r.value.as_str(){if v.len()<500{a.extend(terms(v));}}a}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: current shared context reflection".into())}else{Ok(())}}
fn scal(v:&Value)->bool{v.is_number()||v.is_boolean()||v.as_str().is_some_and(|s|s.len()<=200)}
fn witness(r:&Record)->Value{json!({"id":r.id,"digest":r.digest,"project":r.project,"scope":r.scope,"sourceIds":r.source_ids,"recordIds":r.record_ids})}
fn support(r:&Record)->BTreeSet<&str>{r.source_ids.iter().chain(&r.record_ids).map(String::as_str).collect()}
pub(super) fn reflect(q:&Value,c:&AtomicBool)->Result<Value,String>{
 if q["quiet"]==true{return Ok(json!({"state":"quiet","proposal":null,"externalEffectsAuthorized":false}));}
 let now=q["observedAtMs"].as_u64().filter(|v|*v>0).ok_or("E_INPUT: current observed time")?;
 let records:Vec<Record>=serde_json::from_value(q["records"].clone()).map_err(|_|"E_INPUT: exact source-backed shared records")?;
 let goals:Vec<Goal>=serde_json::from_value(q["goals"].clone()).map_err(|_|"E_INPUT: exact local goal descriptors")?;
 if records.len()>256||goals.len()>64{return Err("E_RESOURCE: shared presence reflection extent".into());}
 let mut ids=BTreeSet::new();
 for r in &records{check(c)?;if !valid(&r.id,300)||!ids.insert(&r.id)||!pin(&r.digest)||!valid(&r.project,200)||!valid(&r.scope,300)||!valid(&r.subject,200)||!valid(&r.predicate,200)||!valid(&r.epistemic,100)||r.observed_ms==0||r.observed_ms>now||r.source_ids.len()+r.record_ids.len()>64||r.source_ids.is_empty()&&r.record_ids.is_empty()||support(r).iter().any(|id|!valid(id,300)){return Err("E_EVIDENCE: current scoped evidence descriptor invalid".into());}}
 let mut goal_ids=BTreeSet::new();
 for g in &goals{check(c)?;if !valid(&g.id,300)||!goal_ids.insert(&g.id)||!pin(&g.digest)||!valid(&g.project,200)||!valid(&g.scope,300)||!valid(&g.text,4096){return Err("E_INPUT: current scoped goal descriptor invalid".into());}}
 let dismissed=q["reviewedPairPins"].as_array().ok_or("E_INPUT: current review acknowledgments")?;
 if dismissed.len()>4096||dismissed.iter().any(|v|v.as_str().is_none_or(|x|x.len()!=129||x.split_once(':').is_none_or(|(a,b)|!pin(a)||!pin(b)))){return Err("E_INPUT: invalid source-pair acknowledgment".into());}
 let dismissed=dismissed.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let mut groups=BTreeMap::<(&str,&str,&str,&str),Vec<&Record>>::new();
 for r in &records{groups.entry((&r.project,&r.scope,&r.subject,&r.predicate)).or_default().push(r);}
 let mut candidates=vec![];
 for ((project,scope,subject,predicate),rows) in groups{
  check(c)?;if rows.len()>32{continue;}
  let related:Vec<_>=goals.iter().filter(|g|g.project==project&&g.scope==scope).map(|g|(g,terms(&g.text))).collect();
  for(i,a)in rows.iter().enumerate(){for b in rows.iter().skip(i+1){
   check(c)?;if !scal(&a.value)||!scal(&b.value)||a.value==b.value||!support(a).is_disjoint(&support(b)){continue;}
   if !matches!(a.epistemic.as_str(),"observation"|"fact"|"inference"|"observed"|"asserted")||!matches!(b.epistemic.as_str(),"observation"|"fact"|"inference"|"observed"|"asserted"){continue;}
   let mut concept=words(a);concept.extend(words(b));
   let mut links=related.iter().filter_map(|(g,t)|{let n=concept.intersection(t).count();(n>0).then_some((*g,n))}).collect::<Vec<_>>();
   links.sort_by(|(a,an),(b,bn)|b.priority.cmp(&a.priority).then(bn.cmp(an)).then(a.id.cmp(&b.id)));
   let recent=a.observed_ms.max(b.observed_ms);let priority=links.first().map_or(i64::MIN/2,|(g,_)|g.priority);
   let score=links.first().map_or(0,|(g,n)|(*n as u64)*64+g.priority.max(0).min(100)as u64);
   let pair=if a.digest<b.digest{format!("{}:{}",a.digest,b.digest)}else{format!("{}:{}",b.digest,a.digest)};
   if dismissed.contains(pair.as_str()){continue;}
   let mut proof=vec![witness(a),witness(b)];proof.sort_by(|a,b|a["id"].as_str().cmp(&b["id"].as_str()));
   let proposal=json!({"kind":"reconcile-source-observations","pairPin":pair,"project":project,"scope":scope,"subject":subject,"predicate":predicate,"witnesses":proof,"linkedGoal":links.first().map(|(g,n)|json!({"id":g.id,"digest":g.digest,"sharedTerms":n})),"question":"Do these two source observations describe a change over time, different contexts, or a genuine disagreement?","reviewOnly":true,"contradictionEstablished":false,"actualTimeDifferenceMs":a.observed_ms.abs_diff(b.observed_ms)});
   candidates.push((priority,score,recent,proposal));
  }}
 }
 candidates.sort_by(|a,b|b.0.cmp(&a.0).then(b.1.cmp(&a.1)).then(b.2.cmp(&a.2)).then(a.3.to_string().cmp(&b.3.to_string())));
 Ok(json!({"schema":"asterion.control.shared-presence-reflection/1","state":if candidates.is_empty(){"no-grounded-reflection"}else{"review-proposed"},"proposal":candidates.first().map(|r|&r.3),"competingReflectionCount":candidates.len(),"originalScopePreserved":true,"externalEffectsAuthorized":false,"sourceFactsChanged":false,"externalModel":false}))
}
