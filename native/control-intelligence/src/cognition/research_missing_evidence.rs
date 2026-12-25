//! Abductive search under attributed source rules. A completed partial join
//! identifies a *question* to investigate, never an assertion. It ranks only
//! already-admissible observed links. No URL can be created or authorized here.
use crate::cognition::semantic::{Atom,Bindings,unify_atom,substitute_atom};use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
fn get<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_EVIDENCE: missing original source {k}"))}
fn tokens(s:&str)->BTreeSet<String>{let mut out=BTreeSet::new();for raw in s.split(|c:char|!c.is_alphanumeric()).filter(|w|w.chars().count()>1){let w=raw.to_lowercase();if matches!(w.as_str(),"the"|"an"|"of"|"is"|"be"|"and"|"or"|"to"|"for"|"does"|"research"|"source"|"sources"|"compare"|"find"|"show"){continue;}out.insert(w.clone());if w.len()>3&&w.is_ascii()&&w.ends_with('s'){out.insert(w[..w.len()-1].to_owned());}}out}
fn arg_tokens(a:&Atom)->BTreeSet<String>{a.arguments.iter().filter_map(Value::as_str).flat_map(tokens).collect()}
fn termset(a:&Atom)->BTreeSet<String>{let mut t=arg_tokens(a);t.extend(tokens(&a.predicate));t}
fn index(a:&Atom)->(String,bool,usize){(a.predicate.clone(),a.negative,a.arguments.len())}
fn witness(r:&Value)->Value{json!({"nativeLeaf":r["hypothesis"]["id"],"sourceRoot":r["sourceRoot"],"sourceSpan":r["sourceSpan"],"receiptSha256":r["receiptSha256"],"originalSpan":r["originalSpan"]})}
struct Budget{used:u64,cap:u64}
impl Budget{fn take(&mut self,c:&AtomicBool)->R<bool>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source gap search".into());}if self.used>=self.cap{return Ok(false);}self.used+=1;Ok(true)}}
pub(super) fn analyze(objective:&str,rows:&[Value],work:u64,cancel:&AtomicBool)->R<Value>{
 let topic=tokens(objective);let mut facts=BTreeMap::<(String,bool,usize),Vec<(Atom,&Value)>>::new();let mut rules=Vec::new();
 for r in rows{if r["hypothesis"]["epistemic"]!="hypothesis"{return Err("E_SCOPE: conditional original readings only".into());}match r["kind"].as_str(){Some("fact")=>{let a:Atom=serde_json::from_value(r["hypothesis"]["atom"].clone()).map_err(|e|e.to_string())?;a.validate(true)?;facts.entry(index(&a)).or_default().push((a,r));},Some("rule")=>rules.push(r),_=>return Err("E_EVIDENCE: unknown original premise source".into())}}
 let mut b=Budget{used:0,cap:work.min(32768)};let mut bounded=false;let mut gaps=BTreeMap::<String,Value>::new();
 'rule:for r in rules{if !b.take(cancel)?{bounded=true;break;}let h=&r["hypothesis"];let rid=get(h,"id")?;let ps:Vec<Atom>=serde_json::from_value(h["premises"].clone()).map_err(|e|e.to_string())?;let head:Atom=serde_json::from_value(h["conclusion"].clone()).map_err(|e|e.to_string())?;if ps.len()<2{continue;}if ps.len()>16{bounded=true;continue;}
  for missing in 0..ps.len(){let mut rest=(0..ps.len()).filter(|i|*i!=missing).collect::<Vec<_>>();rest.sort_by_key(|i|facts.get(&index(&ps[*i])).map_or(0,Vec::len));
   let mut partial=vec![(Bindings::new(),Vec::<&Value>::new())];
   for i in rest{let mut next=Vec::new();for (bind,support) in partial{for (fact,row) in facts.get(&index(&ps[i])).into_iter().flatten(){if !b.take(cancel)?{bounded=true;break 'rule;}let mut bind=bind.clone();if unify_atom(&ps[i],fact,&mut bind)?{let mut evidence=support.clone();evidence.push(*row);next.push((bind,evidence));if next.len()==128{bounded=true;break;}}}if next.len()==128{break;}}
    partial=next;if partial.is_empty(){break;}}
   for (bind,support) in partial{if !b.take(cancel)?{bounded=true;break 'rule;}let target=substitute_atom(&ps[missing],&bind)?;if target.validate(true).is_err(){continue;}let possible=substitute_atom(&head,&bind)?;let mut objective_terms=termset(&possible);objective_terms.extend(arg_tokens(&target));let matched=objective_terms.intersection(&topic).cloned().collect::<Vec<_>>();if matched.is_empty(){continue;}
    let mut present=false;let mut opposed=Vec::new();for sign in [false,true]{let a=if sign{target.opposite()}else{target.clone()};for (f,w) in facts.get(&index(&a)).into_iter().flatten(){if !b.take(cancel)?{bounded=true;break 'rule;}if *f==a{if sign{if opposed.len()<8{opposed.push(witness(w));}}else{present=true;break;}}}}
    if present{continue;}let key=serde_json::to_string(&(rid,&target,&possible)).map_err(|e|e.to_string())?;if gaps.contains_key(&key){continue;}if gaps.len()>=128{bounded=true;break 'rule;}
    gaps.insert(key,json!({"evidenceStatus":if opposed.is_empty(){"required-premise-not-observed-in-current-captures"}else{"opposing-premise-observed"},"requestedPremise":target,"possibleConclusionIfPremiseEstablished":possible,"matchedObjectiveTerms":matched,"originalRuleWitness":witness(r),"matchedOriginalPremiseWitnesses":support.into_iter().map(witness).collect::<Vec<_>>(),"opposedOriginalPremiseWitnesses":opposed,"absenceMeansFalse":false,"premiseEstablished":false,"possibleConclusionEstablished":false}));
   }
  }
 }
 Ok(json!({"schema":"asterion.control.conditional-research-gaps/1","originalObjective":objective,"missingPremises":gaps.into_values().collect::<Vec<_>>(),"actualComparisonSteps":b.used,"effectiveComparisonBudget":b.cap,"searchExhaustiveWithinObservedScope":!bounded,"sourceTruthEstablished":false,"additionalFetchAuthorized":false,"externalEffectsAuthorized":false}))
}
/// Existing frontier order wins ties; the collector's explicit owner seeds
/// always come first. URL alone cannot win: a source-grounded anchor must
/// name a bound argument and another discriminating term of the missing claim.
pub(super) fn rank(candidates:&mut [Value],gaps:&Value)->R<Value>{
 let rows=gaps["missingPremises"].as_array().ok_or("E_TYPE: actual acquired source inference gaps")?;let mut ordered=Vec::new();for (i,c) in candidates.iter_mut().enumerate(){let anchor=tokens(c["originalAnchor"].as_str().unwrap_or(""));let mut best=None::<(usize,Value)>;if c["explicitOwnerSeed"]!=true&&c["originalAnchorTextSpan"].is_array(){for g in rows{
  let a:Atom=serde_json::from_value(g["requestedPremise"].clone()).map_err(|e|e.to_string())?;let args=arg_tokens(&a);let terms=termset(&a);let matched_arguments=args.intersection(&anchor).cloned().collect::<Vec<_>>();let matched=terms.intersection(&anchor).cloned().collect::<Vec<_>>();let predicate_mentioned=!tokens(&a.predicate).is_disjoint(&anchor);let distinct_args=a.arguments.iter().filter_map(Value::as_str).filter(|v|!tokens(v).is_disjoint(&anchor)).collect::<BTreeSet<_>>().len();if matched_arguments.is_empty()||(!predicate_mentioned&&distinct_args<2){continue;}let score=matched.len()+matched_arguments.len();if best.as_ref().is_none_or(|(q,_)|score>*q){best=Some((score,json!({"target":a,"originalRuleWitness":g["originalRuleWitness"],"matchedOriginalPremiseWitnesses":g["matchedOriginalPremiseWitnesses"],"actualAnchorTerms":matched,"actualBoundArgumentTerms":matched_arguments,"anchorIsNotEvidenceThatMissingPremiseIsTrue":true})));}}}
  if let Some((score,why))=best{c["actualMissingPremisePriority"]=json!(score);c["actualMissingPremiseWitness"]=why;}else{c["actualMissingPremisePriority"]=json!(0);}
  ordered.push((c["explicitOwnerSeed"]==true,c["actualMissingPremisePriority"].as_u64().unwrap_or(0),i,c.clone()));}
 ordered.sort_by_key(|(seed,score,i,_)|(std::cmp::Reverse(*seed),std::cmp::Reverse(*score),*i));for (slot,(_,_,_,row)) in candidates.iter_mut().zip(ordered){*slot=row;}
 Ok(json!({"actualGroundedMissingPremises":gaps,"onlyPreviouslyAdmittedCandidatesRanked":true,"newAuthorityGranted":false}))
}
