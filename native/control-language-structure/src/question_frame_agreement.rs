//! Source-identifiability guard for pragmatic learning. A discriminative
//! score is not enough: across independently different situational domains,
//! the same short original question fragment must have elicited the SAME
//! kind of separately annotated answer in distinct conversations. Generic
//! greetings, underdetermined turns and new terminology can abstain.
use super::question_information::{words,Example};use serde::{Serialize,Deserialize};use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone,Serialize,Deserialize)]pub struct Witness{pub role:String,pub by_domain:BTreeMap<String,[u32;2]>,pub examples:BTreeMap<String,Vec<String>>}
fn fragments(text:&str)->BTreeSet<String>{let last=text.trim_end_matches('?').rsplit(['.','!',';']).next().unwrap_or(text);let v=words(last);let mut z=BTreeSet::new();for n in 1..=4{for w in v.windows(n){z.insert(w.join(" "));}}z}
fn lower(n:u32,t:u32)->f64{let t=t as f64;let p=n as f64/t;let z=1.96;(p+z*z/(2.*t)-z*(p*(1.-p)/t+z*z/(4.*t*t)).sqrt())/(1.+z*z/t)}
pub fn acquire(rows:&[&Example])->BTreeMap<String,Witness>{
 let mut totals=BTreeMap::<String,u32>::new();for r in rows{for key in fragments(&r.question){*totals.entry(key).or_default()+=1;}}
 let allowed=totals.into_iter().filter(|(_,n)|*n>=35).map(|p|p.0).collect::<BTreeSet<_>>();
 let mut stats=BTreeMap::<String,BTreeMap<String,BTreeMap<String,u32>>>::new();let mut seen=BTreeSet::<(String,String,String)>::new();
 for r in rows{for key in fragments(&r.question){if !allowed.contains(&key)||!seen.insert((r.episode.clone(),key.clone(),r.role.clone())){continue;}
 *stats.entry(key).or_default().entry(r.domain.clone()).or_default().entry(r.role.clone()).or_default()+=1;
 }}
 let mut out=BTreeMap::new();for(key,groups)in stats{let mut fixed=None;let mut evidence=BTreeMap::new();let mut rejected=false;for(domain,counts)in groups{
 let total=counts.values().sum::<u32>();let Some((role,high))=counts.iter().max_by_key(|(_,n)|*n)else{continue;};if total<6{continue;}
 // An independently observed contrary domain invalidates the frame even
 // when the majority domain is much larger.
 if counts.iter().filter(|(_,v)|*v==high).count()!=1||lower(*high,total)<0.70||fixed.as_ref().is_some_and(|r|r!=role){rejected=true;break;}
 fixed=Some(role.clone());if total>=12{evidence.insert(domain,[*high,total]);}
 }if !rejected&&evidence.len()>=2{if let Some(role)=fixed{out.insert(key,Witness{role,by_domain:evidence,examples:BTreeMap::new()});}}}
 for r in rows{for key in fragments(&r.question){if let Some(w)=out.get_mut(&key){if w.role!=r.role||!w.by_domain.contains_key(&r.domain){continue;}let ids=w.examples.entry(r.domain.clone()).or_default();if ids.len()<2{let id=format!("{}:{}",r.episode,r.turn);if !ids.contains(&id){ids.push(id);}}}}}out
}
pub fn evidence(frames:&BTreeMap<String,Witness>,text:&str,role:&str)->Option<Value>{
 let mut good=vec![];for f in fragments(text){if let Some(w)=frames.get(&f){if w.role!=role{return None;}good.push((f,w));}}
 if good.is_empty(){return None;}good.sort_by_key(|(f,w)|(std::cmp::Reverse(w.by_domain.len()),std::cmp::Reverse(f.split_whitespace().count()),f.clone()));
 Some(json!(good.into_iter().take(4).map(|(fragment,w)|json!({"sourceFragment":fragment,"sourceRole":w.role,"crossDomainOriginalEvidence":w.by_domain,"originalEpisodeTurnIds":w.examples})).collect::<Vec<_>>()))
}
