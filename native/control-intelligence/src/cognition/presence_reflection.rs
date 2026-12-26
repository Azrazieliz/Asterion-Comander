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
fn significant_terms(s:&str)->BTreeSet<String>{let mut out=terms(s);for token in ["the","and","with","from","for","into","about","this","that","these","those","your","their","our","have","will","can","should","what","how","when","where","which","want","need","please","use","using","work","goal","original","project","source"]{out.remove(token);}out}
fn useful_epistemic(r:&Record)->bool{matches!(r.epistemic.as_str(),"observation"|"fact"|"inference"|"observed"|"asserted")}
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
 // The same reviewed source graph can also expose a useful relationship
 // to an active original objective, rather than only disputes. Compare
 // independently sourced records connected by an exact shared entity or
 // directed source-value/reference edge. Lexical goal relevance is retrieval
 // evidence only; it is not automatic proof of a new fact or causal relation.
 let mut relevant_goals=goals.iter().collect::<Vec<_>>();relevant_goals.sort_by(|a,b|b.priority.cmp(&a.priority).then(a.id.cmp(&b.id)));relevant_goals.truncate(24);
 for goal in relevant_goals{
  check(c)?;let goal_terms=significant_terms(&goal.text);if goal_terms.is_empty(){continue;}
  let mut scoped=records.iter().filter(|r|r.project==goal.project&&r.scope==goal.scope&&scal(&r.value)&&useful_epistemic(r)).filter_map(|r|{
    let mut t=significant_terms(&r.subject);t.extend(significant_terms(&r.predicate));if let Some(v)=r.value.as_str(){t.extend(significant_terms(v));}
    let overlap=t.intersection(&goal_terms).cloned().collect::<BTreeSet<_>>();(!overlap.is_empty()).then_some((r,overlap))
  }).collect::<Vec<_>>();scoped.sort_by(|(a,x),(b,y)|y.len().cmp(&x.len()).then(b.observed_ms.cmp(&a.observed_ms)).then(a.id.cmp(&b.id)));scoped.truncate(64);
  for (i,(a,left)) in scoped.iter().enumerate(){for (b,right) in scoped.iter().skip(i+1){
   check(c)?;if a.predicate==b.predicate&&a.subject==b.subject{continue;}
   let relation=if a.subject.eq_ignore_ascii_case(&b.subject){"same-original-subject-different-observed-predicates"}
      else if a.value.as_str().is_some_and(|s|s.eq_ignore_ascii_case(&b.subject)){"first-observed-value-matches-second-original-subject"}
      else if b.value.as_str().is_some_and(|s|s.eq_ignore_ascii_case(&a.subject)){"second-observed-value-matches-first-original-subject"}else{continue;};
   if !support(a).is_disjoint(&support(b)){continue;}
   let union=left.union(right).cloned().collect::<BTreeSet<_>>();if union.len()<2{continue;}
   let pair=if a.digest<b.digest{format!("{}:{}",a.digest,b.digest)}else{format!("{}:{}",b.digest,a.digest)};
   if dismissed.contains(pair.as_str()){continue;}
   let mut proof=vec![witness(a),witness(b)];proof.sort_by(|a,b|a["id"].as_str().cmp(&b["id"].as_str()));
   let proposal=json!({"kind":"review-goal-connected-source-observations","pairPin":pair,"project":goal.project,"scope":goal.scope,
    "subject":a.subject,"predicate":a.predicate,"witnesses":proof,"linkedGoal":{"id":goal.id,"digest":goal.digest,"sharedTerms":union.len()},
    "actualReferenceConnection":{"relation":relation,"firstSourceRecordId":a.id,"secondSourceRecordId":b.id,"firstOriginalGoalTerms":left,"secondOriginalGoalTerms":right,"sourceRelationDoesNotEstablishCausalityOrNewFact":true},
    "question":"These independently sourced observations connect to your current objective. Would examining their relationship help clarify the next step?","reviewOnly":true,"contradictionEstablished":false,"actualTimeDifferenceMs":a.observed_ms.abs_diff(b.observed_ms)});
   candidates.push((goal.priority,union.len()as u64*24+goal.priority.max(0).min(100)as u64,a.observed_ms.max(b.observed_ms),proposal));
  }}
 }
 candidates.sort_by(|a,b|b.0.cmp(&a.0).then(b.1.cmp(&a.1)).then(b.2.cmp(&a.2)).then(a.3.to_string().cmp(&b.3.to_string())));
 Ok(json!({"schema":"asterion.control.shared-presence-reflection/1","state":if candidates.is_empty(){"no-grounded-reflection"}else{"review-proposed"},"proposal":candidates.first().map(|r|&r.3),"competingReflectionCount":candidates.iter().filter_map(|r|r.3["pairPin"].as_str()).collect::<BTreeSet<_>>().len(),"originalScopePreserved":true,"externalEffectsAuthorized":false,"sourceFactsChanged":false,"externalModel":false}))
}
