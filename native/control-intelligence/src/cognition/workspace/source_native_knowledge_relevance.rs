//! Argument-sensitive relevance over already acquired native rules and facts.
//! A predicate name alone does not establish that a background fact concerns
//! a present visual occurrence, concept or event. Forward source-dependent
//! patterns and backward premise demands jointly restrict the exact native
//! proof inventory, with an explicit conservative fallback on resource limits.
use super::*;
use crate::cognition::semantic::{Atom,Bindings,Fact,Rule,unify_atom,substitute_atom};
use std::collections::VecDeque;
const VERSION:&str="asterion.control.native-source-argument-sensitive-knowledge-relevance/1";
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
enum Direction{Forward,Backward}
struct Demand{direction:Direction,atom:Atom}
pub(super) struct Selection{pub rules:Vec<Rule>,pub bases:Vec<Fact>,pub receipt:Value}
fn rename_term(v:&Value,p:&str,m:&mut BTreeMap<String,String>,canonical:bool)->Value{if let Some(o)=v.as_object(){if o.len()==1{if let Some(name)=o.get("var").and_then(Value::as_str){let new=if canonical{let next=m.len();m.entry(name.into()).or_insert_with(||format!("{p}{next}")).clone()}else{format!("{p}{name}")};return json!({"var":new});}}Value::Object(o.iter().map(|(k,x)|(k.clone(),rename_term(x,p,m,canonical))).collect())}else if let Some(a)=v.as_array(){Value::Array(a.iter().map(|x|rename_term(x,p,m,canonical)).collect())}else{v.clone()}}
fn rename(a:&Atom,p:&str,canonical:bool)->Atom{let mut map=BTreeMap::new();Atom{predicate:a.predicate.clone(),negative:a.negative,arguments:a.arguments.iter().map(|v|rename_term(v,p,&mut map,canonical)).collect()}}
fn add(q:&mut VecDeque<Demand>,seen:&mut BTreeSet<(Direction,String)>,direction:Direction,a:Atom,resident:&mut u64,memory:u64)->Result<bool,String>{let a=rename(&a,"v",true);let key=a.key();if seen.contains(&(direction,key.clone())){return Ok(true);}let need=crate::cognition::engineering::resident_bytes(&json!(a))?.saturating_mul(2).saturating_add(key.len()as u64).saturating_add(128);if resident.saturating_add(need)>memory{return Ok(false);}*resident+=need;seen.insert((direction,key));q.push_back(Demand{direction,atom:a});Ok(true)}
fn relevant_atom(a:&Atom,b:&Atom)->Result<bool,String>{let mut bindings=Bindings::new();unify_atom(&rename(a,"p",false),&rename(b,"f",false),&mut bindings)}
fn propagate(rule:&Rule,against:&Atom,pattern:&Atom)->Result<Option<(Atom,Vec<Atom>)>,String>{let mut bindings=Bindings::new();if !unify_atom(&rename(against,"r",false),&rename(pattern,"p",false),&mut bindings)?{return Ok(None);}let head=substitute_atom(&rename(&rule.conclusion,"r",false),&bindings)?;let premises=rule.premises.iter().map(|p|substitute_atom(&rename(p,"r",false),&bindings)).collect::<Result<Vec<_>,_>>()?;Ok(Some((head,premises)))}
pub(super) fn select(seeds:&BTreeMap<String,(Fact,Value)>,rules:&[Rule],bases:&[Fact],time:Option<i64>,work:u64,memory:u64,c:&AtomicBool)->Result<Option<Selection>,String>{
 let estimated=(rules.len()as u64).saturating_add(rules.iter().map(|r|r.premises.len()as u64).sum()).saturating_add(bases.len()as u64).saturating_mul(128);if estimated>memory/2{return Ok(None);}let budget=memory.saturating_sub(estimated);
 let mut forward=BTreeMap::<String,Vec<(usize,usize)>>::new();let mut backward=BTreeMap::<String,Vec<usize>>::new();for(i,r)in rules.iter().enumerate(){stop(c)?;backward.entry(r.conclusion.index_key()).or_default().push(i);for(j,p)in r.premises.iter().enumerate(){forward.entry(p.index_key()).or_default().push((i,j));}}
 let mut base_index=BTreeMap::<String,Vec<usize>>::new();for(i,f)in bases.iter().enumerate(){if f.valid.contains(time){base_index.entry(f.atom.index_key()).or_default().push(i);}}
 let mut resident=0u64;let mut remaining=work;let mut agenda=VecDeque::new();let mut seen=BTreeSet::new();
 for(f,_)in seeds.values(){if !add(&mut agenda,&mut seen,Direction::Forward,f.atom.clone(),&mut resident,budget)?{return Ok(None);}}
 let mut selected_rules=BTreeSet::<usize>::new();let mut selected_bases=BTreeSet::<usize>::new();let mut source_triggered=BTreeSet::<usize>::new();let mut background_opposition=BTreeSet::<usize>::new();let mut source_fact_matches=BTreeSet::<usize>::new();let mut examined=0usize;
 while let Some(d)=agenda.pop_front(){stop(c)?;if remaining==0{return Ok(None);}remaining-=1;examined+=1;let key=d.atom.index_key();
  // Exact argument patterns admit only structurally unifiable, valid
  // authored/acquired facts; opponents remain distinct explicit polarity.
  for pattern in [d.atom.clone(),d.atom.opposite()]{for i in base_index.get(&pattern.index_key()).into_iter().flatten(){if remaining==0{return Ok(None);}remaining-=1;if relevant_atom(&pattern,&bases[*i].atom)?{selected_bases.insert(*i);if d.direction==Direction::Forward{if pattern.negative==d.atom.negative{source_fact_matches.insert(*i);}else{background_opposition.insert(*i);}}}}}
  match d.direction{Direction::Forward=>{if !add(&mut agenda,&mut seen,Direction::Backward,d.atom.clone(),&mut resident,budget)?||!add(&mut agenda,&mut seen,Direction::Backward,d.atom.opposite(),&mut resident,budget)?{return Ok(None);}for (i,j) in forward.get(&key).into_iter().flatten(){if remaining==0{return Ok(None);}remaining-=1;let rule=&rules[*i];let Some((head,premises))=propagate(rule,&rule.premises[*j],&d.atom)?else{continue};selected_rules.insert(*i);source_triggered.insert(*i);if !add(&mut agenda,&mut seen,Direction::Forward,head,&mut resident,budget)?{return Ok(None);}for p in premises{if !add(&mut agenda,&mut seen,Direction::Backward,p,&mut resident,budget)?{return Ok(None);}}}},
   Direction::Backward=>{for i in backward.get(&key).into_iter().flatten(){if remaining==0{return Ok(None);}remaining-=1;let rule=&rules[*i];let Some((_,premises))=propagate(rule,&rule.conclusion,&d.atom)?else{continue};selected_rules.insert(*i);for p in premises{if !add(&mut agenda,&mut seen,Direction::Backward,p,&mut resident,budget)?{return Ok(None);}}}}
  }
 }
 let rule_count=selected_rules.len();let base_count=selected_bases.len();let receipt=json!({"schema":VERSION,"actualArgumentSensitiveSourceKnowledgeSelectionComplete":true,"actualOriginalSourceSeedCount":seeds.len(),"actualNativeRuleInventoryCount":rules.len(),"actualNativeBackgroundFactInventoryCount":bases.len(),"actualCandidateRuleCount":rule_count,"actualRelevantAcquiredBackgroundFactCount":base_count,"actualSourcePatternActivatedNativeRuleCount":source_triggered.len(),"actualMatchingBackgroundFactCountForSourceConsequences":source_fact_matches.len(),"actualExplicitOpposingBackgroundFactCount":background_opposition.len(),"actualDistinctArgumentPatternsExamined":examined,"actualNativeUnificationWorkUsed":work.saturating_sub(remaining),"actualArgumentSensitiveRuleAndFactSelectionNotWorldTruth":true});
 Ok(Some(Selection{rules:selected_rules.into_iter().map(|i|rules[i].clone()).collect(),bases:selected_bases.into_iter().map(|i|bases[i].clone()).collect(),receipt}))
}
