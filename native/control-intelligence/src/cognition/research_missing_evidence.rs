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
/// Explore original rules as a partial conjunctive join, not a fixed
/// one-missing-premise exercise. Every proposed research requirement keeps
/// the exact rule, currently supported premises and joint remaining scope.
/// Partial bindings and unobserved evidence are never asserted as facts.
pub(super) fn analyze(objective:&str,rows:&[Value],work:u64,cancel:&AtomicBool)->R<Value>{
 let topic=tokens(objective);let mut facts=BTreeMap::<(String,bool,usize),Vec<(Atom,&Value)>>::new();let mut rules=Vec::new();
 for r in rows{if r["hypothesis"]["epistemic"]!="hypothesis"{return Err("E_SCOPE: conditional original readings only".into());}match r["kind"].as_str(){Some("fact")=>{let a:Atom=serde_json::from_value(r["hypothesis"]["atom"].clone()).map_err(|e|e.to_string())?;a.validate(true)?;facts.entry(index(&a)).or_default().push((a,r));},Some("rule")=>rules.push(r),_=>return Err("E_EVIDENCE: unknown original premise source".into())}}
 let mut b=Budget{used:0,cap:work};let mut bounded=false;let mut gaps=BTreeMap::<String,Value>::new();let mut unresolved=0usize;
 'rule:for r in rules{
  if !b.take(cancel)?{bounded=true;break;}let h=&r["hypothesis"];let rid=get(h,"id")?;let ps:Vec<Atom>=serde_json::from_value(h["premises"].clone()).map_err(|e|e.to_string())?;let head:Atom=serde_json::from_value(h["conclusion"].clone()).map_err(|e|e.to_string())?;if ps.is_empty(){continue;}
  let mut order=(0..ps.len()).collect::<Vec<_>>();order.sort_by_key(|i|{let a=&ps[*i];let count=facts.get(&index(a)).map_or(0,Vec::len);(count==0,count,*i)});
  let mut frontier=vec![(0usize,Bindings::new(),Vec::<&Value>::new(),Vec::<usize>::new())];
  while let Some((at,bind,support,skip))=frontier.pop(){
   if !b.take(cancel)?{bounded=true;break 'rule;}
   if at<order.len(){
    let i=order[at];let premise=&ps[i];let mut matched=BTreeMap::<String,(Bindings,Vec<&Value>)>::new();
    for(fact,row)in facts.get(&index(premise)).into_iter().flatten(){
     if !b.take(cancel)?{bounded=true;break 'rule;}let mut next=bind.clone();if !unify_atom(premise,fact,&mut next)?{continue;}
     let key=serde_json::to_string(&next).map_err(|e|e.to_string())?;
     matched.entry(key).or_insert_with(||(next,Vec::new())).1.push(*row);
    }
    let grounded=substitute_atom(premise,&bind)?.validate(true).is_ok();
    if matched.is_empty()||!grounded{
     let cost=(support.len()+skip.len()+bind.len())as u64+1;if b.used.saturating_add(cost)>b.cap{bounded=true;break 'rule;}b.used+=cost;
     let mut branch=skip.clone();branch.push(i);frontier.push((at+1,bind.clone(),support.clone(),branch));
    }
    for(_, (next,witnesses))in matched{
      let cost=(support.len()+skip.len()+next.len()+witnesses.len())as u64+1;if b.used.saturating_add(cost)>b.cap{bounded=true;break 'rule;}b.used+=cost;
      let mut evidence=support.clone();evidence.extend(witnesses);frontier.push((at+1,next,evidence,skip.clone()));
    }
    continue;
   }
   if skip.is_empty(){continue;}
   let possible=substitute_atom(&head,&bind)?;let mut known=support;let mut missing=Vec::<(Atom,Vec<Value>)>::new();let mut unknown=Vec::<Atom>::new();
   for i in skip{
    let target=substitute_atom(&ps[i],&bind)?;
    if target.validate(true).is_err(){unknown.push(target);continue;}
    let mut present=None;let mut opposed=Vec::new();
    for sign in [false,true]{let a=if sign{target.opposite()}else{target.clone()};for(f,row)in facts.get(&index(&a)).into_iter().flatten(){if !b.take(cancel)?{bounded=true;break 'rule;}if *f==a{if sign{opposed.push(witness(row));}else{present=Some(*row);}}}}
    if let Some(row)=present{known.push(row);}else{missing.push((target,opposed));}
   }
   if !unknown.is_empty(){unresolved+=1;}if missing.is_empty()&&unknown.is_empty(){continue;}
   let mut objective_terms=termset(&possible);for(t,_)in &missing{objective_terms.extend(termset(t));}for t in &unknown{objective_terms.extend(termset(t));}let matched=objective_terms.intersection(&topic).cloned().collect::<Vec<_>>();if matched.is_empty(){continue;}
   let jointly_required=missing.iter().map(|(a,_)|a).collect::<Vec<_>>();let scope=serde_json::to_string(&(rid,&possible,&jointly_required,&unknown)).map_err(|e|e.to_string())?;let group=asterion_store::persistence::hash(scope.as_bytes());
   let known_witnesses=known.iter().map(|r|witness(r)).collect::<Vec<_>>();
   let mut demands=missing.clone();demands.extend(unknown.iter().cloned().map(|a|(a,Vec::new())));for(target,opposed)in &demands{
    if !b.take(cancel)?{bounded=true;break 'rule;}let key=serde_json::to_string(&(&group,target)).map_err(|e|e.to_string())?;if gaps.contains_key(&key){continue;}
    // Rank separate acquisition questions without treating a single answer
    // as sufficient for a conclusion requiring several original premises.
    let row=json!({"evidenceStatus":if target.validate(true).is_err(){"required-original-premise-role-unbound"}else if opposed.is_empty(){"required-premise-not-observed-in-current-captures"}else{"opposing-premise-observed"},"requestedPremise":target,"actualGroundPremiseRequired":target.validate(true).is_ok(),"possibleConclusionIfPremiseEstablished":if missing.len()==1&&unknown.is_empty(){json!(possible)}else{Value::Null},"possibleConclusionIfAllJointPremisesEstablished":possible,"actualJointOriginalPremiseDemandDigest":group,"actualJointRequiredGroundPremises":jointly_required,"actualUnboundOriginalPremiseRoles":unknown,"singlePremiseSufficient":missing.len()==1&&unknown.is_empty(),"matchedObjectiveTerms":matched,"originalRuleWitness":witness(r),"matchedOriginalPremiseWitnesses":known_witnesses,"opposedOriginalPremiseWitnesses":opposed,"absenceMeansFalse":false,"premiseEstablished":false,"possibleConclusionEstablished":false});
    let extent=serde_json::to_vec(&row).map_err(|e|e.to_string())?.len()as u64;let cost=extent/64+1;
    if b.used.saturating_add(cost)>b.cap{bounded=true;break 'rule;}b.used+=cost;gaps.insert(key,row);
   }
  }
 }
 Ok(json!({"schema":"asterion.control.conditional-research-gaps/1","originalObjective":objective,"missingPremises":gaps.into_values().collect::<Vec<_>>(),"actualComparisonSteps":b.used,"effectiveComparisonBudget":b.cap,"actualPartiallyUnboundOriginalRuleBranches":unresolved,"searchExhaustiveWithinObservedScope":!bounded,"sourceTruthEstablished":false,"additionalFetchAuthorized":false,"externalEffectsAuthorized":false}))
}
/// Existing frontier order wins ties; the collector's explicit owner seeds
/// always come first. URL alone cannot win: a source-grounded anchor must
/// name a bound argument and another discriminating term of the missing claim.
pub(super) fn rank(candidates:&mut [Value],gaps:&Value)->R<Value>{
 let rows=gaps["missingPremises"].as_array().ok_or("E_TYPE: actual acquired source inference gaps")?;
 let frontier=&gaps["actualSourceConceptAcquisitionFrontier"];let concept_need=frontier["schema"]=="asterion.control.source-concept-acquisition-frontier/1"&&(frontier["actualAdditionalIndependentSourceCohortsRequired"].as_u64().unwrap_or(0)>0||frontier["actualAdditionalIndependentAuthorRuleSourcesRequired"].as_u64().unwrap_or(0)>0);
 let role_terms=frontier["actualOriginalConditionalRoleNames"].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(tokens).collect::<BTreeSet<_>>();
 let objective_terms=tokens(gaps["originalObjective"].as_str().unwrap_or(""));
 // Build the source-conditioned demand inventory once. Joint original
 // antecedents support a research acquisition portfolio: a link mentioning
 // several jointly missing roles can advance more of one actual objective.
 let mut demands=Vec::new();
 for g in rows{
  let a:Atom=serde_json::from_value(g["requestedPremise"].clone()).map_err(|e|e.to_string())?;
  let args=arg_tokens(&a);let terms=termset(&a);let pred=tokens(&a.predicate);let group=g["actualJointOriginalPremiseDemandDigest"].as_str().map(str::to_owned).unwrap_or_else(||asterion_store::persistence::hash(serde_json::to_string(&a).unwrap_or_default().as_bytes()));
  demands.push((g,a,args,terms,pred,group));
 }
 let mut ordered=Vec::new();
 for(i,c)in candidates.iter_mut().enumerate(){
  let anchor=tokens(c["originalAnchor"].as_str().unwrap_or(""));let mut groups=BTreeMap::<String,Vec<(usize,Value)>>::new();
  if c["explicitOwnerSeed"]!=true&&c["originalAnchorTextSpan"].is_array(){
   for(g,a,args,terms,predicate,group)in &demands{
    let matched_arguments=args.intersection(&anchor).cloned().collect::<Vec<_>>();let matched=terms.intersection(&anchor).cloned().collect::<Vec<_>>();let predicate_mentioned=!predicate.is_disjoint(&anchor);
    let distinct_args=a.arguments.iter().filter_map(Value::as_str).filter(|v|!tokens(v).is_disjoint(&anchor)).collect::<BTreeSet<_>>().len();
    if (!predicate_mentioned&&distinct_args<2)||matched_arguments.is_empty()&&g["actualGroundPremiseRequired"]!=false{continue;}
    let score=matched.len()+matched_arguments.len()+(if g["evidenceStatus"]=="opposing-premise-observed"{4}else{0})+(if g["singlePremiseSufficient"]==true{3}else{0});
    groups.entry(group.clone()).or_default().push((score,json!({"target":a,"actualGroundPremiseRequired":g["actualGroundPremiseRequired"],"originalRuleWitness":g["originalRuleWitness"],"actualJointOriginalPremiseDemandDigest":group,"matchedOriginalPremiseWitnesses":g["matchedOriginalPremiseWitnesses"],"actualAnchorTerms":matched,"actualBoundArgumentTerms":matched_arguments,"anchorIsNotEvidenceThatMissingPremiseIsTrue":true})));
   }
  }
  let best=groups.into_iter().map(|(id,mut evidence)|{evidence.sort_by_key(|(score,_)|std::cmp::Reverse(*score));let score=evidence.iter().map(|r|r.0).sum::<usize>();(evidence.len(),score,id,evidence)}).max_by(|a,b|(a.0,a.1).cmp(&(b.0,b.1)).then_with(||b.2.cmp(&a.2)));
  let mut coverage=0usize;
  if let Some((count,score,group,evidence))=best{
   coverage=count;c["actualMissingPremisePriority"]=json!(score);
   c["actualMissingPremiseWitness"]=evidence.first().map(|r|r.1.clone()).unwrap_or_default();
   c["actualJointMissingPremiseAcquisitionCoverage"]=json!({"actualOriginalDemandDigest":group,"actualMatchedGroundPremiseCount":evidence.iter().filter(|(_,r)|r["actualGroundPremiseRequired"]==true).count(),"actualMatchedTypedPremiseCount":count,"actualMatchedOriginalAnchorWitnesses":evidence.into_iter().map(|r|r.1).collect::<Vec<_>>(),"sourceAnchorCoverageNotOriginalOutcomeProof":true,"newAuthorityGranted":false});
  }else{c["actualMissingPremisePriority"]=json!(0);}
  let concept_matches=if concept_need&&c["explicitOwnerSeed"]!=true&&c["originalAnchorTextSpan"].is_array(){let terms=if role_terms.is_empty(){&objective_terms}else{&role_terms};terms.intersection(&anchor).cloned().collect::<Vec<_>>()}else{vec![]};
  let concept_score=concept_matches.len();if concept_score>0{c["actualConceptSourceAcquisitionPriority"]=json!(concept_score);c["actualConceptSourceAcquisitionWitness"]=json!({"actualOriginalAnchorMatchedRoleTerms":concept_matches,"actualSourceConceptAcquisitionFrontier":frontier,"anchorNotProofOfRuleOrIndependentSource":true,"newAuthorityGranted":false});}
  let novel_anchor=if c["originalAnchorTextSpan"].is_array(){anchor.difference(&objective_terms).filter(|w|!role_terms.contains(*w)).count()}else{0};c["actualNovelOriginalAnchorVocabulary"]=json!(novel_anchor);ordered.push((c["explicitOwnerSeed"]==true,coverage,c["actualMissingPremisePriority"].as_u64().unwrap_or(0),concept_score,novel_anchor,i,c.clone()));
 }
 ordered.sort_by_key(|(seed,coverage,score,concept,novel,i,_)|(std::cmp::Reverse(*seed),std::cmp::Reverse(*coverage),std::cmp::Reverse(*score),std::cmp::Reverse(*concept),std::cmp::Reverse(*novel),*i));
 for(slot,(_,_,_,_,_,_,row))in candidates.iter_mut().zip(ordered){*slot=row;}
 Ok(json!({"actualGroundedMissingPremises":gaps,"onlyPreviouslyAdmittedCandidatesRanked":true,"newAuthorityGranted":false}))
}
