//! General inductive relational mechanism acquisition from independently
//! supplied original source records. Discover connected multi-premise rule
//! structures from actual shared entities, not a predefined domain
//! vocabulary. Negative examples are explicit contrary original outcomes;
//! absence is never treated as a negative observation. The learned rule
//! remains conditional, even after independent held-source success.
use super::{Atom,Bindings,Rule,Epistemic,unify_atom,variables};
use serde::Deserialize;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};

const MAX_CASES:usize=256;
const MAX_INPUT_FACTS:usize=160;
const MAX_BODY:usize=6;
const MAX_CANDIDATES:usize=1024;
const MAX_SEEDS:usize=12;
const BEAM:usize=128;

#[derive(Clone,Deserialize)]
#[serde(deny_unknown_fields)]
struct OriginalRecord{id:String,facts:Vec<Atom>,outcome:Atom}
#[derive(Clone)]
struct Case{root:String,pin:String,id:String,facts:Vec<Atom>,outcome:Atom,expected:bool}
#[derive(Clone)]
struct Candidate{head:Atom,body:Vec<Atom>,seed_root:String}
struct Search<'a>{work:u64,requested:u64,cancel:&'a AtomicBool,exhausted:bool}
impl Search<'_>{fn take(&mut self,n:u64)->Result<bool,String>{if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native relational mechanism acquisition".into());}if self.requested.saturating_sub(self.work)<n{self.exhausted=true;return Ok(false);}self.work+=n;Ok(true)}}
fn pin(value:&Value)->Result<String,String>{asterion_store::operative::digest("control.inductive.relational.mechanism",value).map_err(|e|e.to_string())}
fn signature(a:&Atom)->(String,usize){(a.predicate.clone(),a.arguments.len())}
fn source_cases(q:&Value,memory:u64)->Result<(Vec<Case>,Vec<Case>),String>{
 let rows=q["relationalSources"].as_array().ok_or("E_INPUT: original relational acquisition sources")?;
 if rows.is_empty()||rows.len()>64{return Err("E_RESOURCE: original source inventory extent".into());}
 let mut bytes=0u64;let mut fit=vec![];let mut held=vec![];let mut root_partition=BTreeMap::<String,String>::new();let mut pin_partition=BTreeMap::<String,String>::new();let mut record_ids=BTreeSet::new();let mut record_pins=BTreeMap::<String,String>::new();
 for row in rows{
  let root=row["sourceRoot"].as_str().filter(|v|!v.is_empty()).ok_or("E_PROVENANCE: exact original source root")?;
  let partition=row["partition"].as_str().filter(|v|matches!(*v,"fit"|"held")).ok_or("E_EVALUATION: independent source partition")?;
  let text=row["originalText"].as_str().ok_or("E_INPUT: exact original relational source bytes")?;let sha=asterion_store::persistence::hash(text.as_bytes());
  if row["sourceSha256"].as_str()!=Some(sha.as_str()){return Err("E_INTEGRITY: original relational source digest".into());}
  bytes=bytes.saturating_add(text.len()as u64);if bytes>memory/12{return Err("E_RESOURCE: original relational source extent".into());}
  for (map,key) in [(&mut root_partition,root.to_owned()),(&mut pin_partition,sha.clone())]{if map.insert(key,partition.into()).is_some_and(|p|p!=partition){return Err("E_EVALUATION: fit and held source lineage overlap".into());}}
  let raw:Value=serde_json::from_str(text).map_err(|_|"E_TYPE: original relational evidence JSON")?;
  let pointers=row["recordPointers"].as_array().ok_or("E_INPUT: explicit original record pointers")?;
  if pointers.is_empty(){return Err("E_INPUT: no original source records".into());}
  for pointer in pointers{let pointer=pointer.as_str().ok_or("E_TYPE: original record pointer")?;let value=raw.pointer(pointer).ok_or("E_PROVENANCE: original record pointer unavailable")?;
   let original:OriginalRecord=serde_json::from_value(value.clone()).map_err(|_|"E_TYPE: exact original relational record")?;
   if original.id.is_empty()||!record_ids.insert((root.to_owned(),original.id.clone()))||original.facts.len()>MAX_INPUT_FACTS{return Err("E_PROVENANCE: distinct bounded original observation record".into());}
   original.outcome.validate(true)?;for a in &original.facts{a.validate(true)?;}
   let key=pin(value)?;if let Some(previous)=record_pins.insert(key,partition.into()){if previous!=partition{return Err("E_EVALUATION: exact held relational record already in fit".into());}continue;}
   let mut facts=original.facts;facts.sort_by_key(Atom::key);facts.dedup();
   // An outcome may not be furnished to the candidate as its own premise.
   if facts.iter().any(|a|a==&original.outcome||a==&original.outcome.opposite()){return Err("E_SCOPE: original outcome also occurs in candidate input facts".into());}
   let expected=!original.outcome.negative;let case=Case{root:root.into(),pin:sha.clone(),id:original.id,facts,outcome:original.outcome,expected};
   if partition=="fit"{fit.push(case);}else{held.push(case);}
   if fit.len()+held.len()>MAX_CASES{return Err("E_RESOURCE: original relational case count".into());}
  }
 }
 if fit.len()<3||held.len()<2||fit.iter().map(|c|&c.root).collect::<BTreeSet<_>>().len()<2||fit.iter().map(|c|&c.pin).collect::<BTreeSet<_>>().len()<2||held.iter().map(|c|&c.root).collect::<BTreeSet<_>>().is_empty(){return Err("E_EVALUATION: independent source groups required for relational transfer".into());}
 for cases in [&fit,&held]{if !cases.iter().any(|c|c.expected)||!cases.iter().any(|c|!c.expected){return Err("E_EVALUATION: independently observed positive and negative outcomes required in both partitions".into());}}
 let independent_fit_inputs=fit.iter().map(|c|pin(&json!(c.facts))).collect::<Result<BTreeSet<_>,_>>()?;for c in &held{if independent_fit_inputs.contains(&pin(&json!(c.facts))?){return Err("E_EVALUATION: held original input relation context overlaps fitting".into());}}
 let goal=signature(&fit[0].outcome);if fit.iter().chain(&held).any(|c|signature(&c.outcome)!=goal){return Err("E_INPUT: related original objective predicate and arity required".into());}
 Ok((fit,held))
}
fn variable_for(value:&Value,slots:&mut Vec<Value>)->Value{
 if let Some(i)=slots.iter().position(|v|v==value){return json!({"var":format!("v{i}")});}let i=slots.len();slots.push(value.clone());json!({"var":format!("v{i}")})
}
fn shared_constants(fit:&[Case])->BTreeMap<(String,usize,String),BTreeSet<String>>{
 let mut counts=BTreeMap::<(String,usize,String),BTreeSet<String>>::new();for c in fit.iter().filter(|c|c.expected){for atom in &c.facts{for(i,v)in atom.arguments.iter().enumerate(){if v.is_string()||v.is_boolean()||v.is_number(){if !c.outcome.arguments.contains(v){counts.entry((atom.index_key(),i,v.to_string())).or_default().insert(c.root.clone());}}}}}counts
}
fn structural_pattern(value:&Value,slots:&mut Vec<Value>,structured:bool,depth:usize)->Value{
 if slots.iter().any(|v|v==value)||!structured||depth>=8{return variable_for(value,slots);}
 match value{
  Value::Array(values)=>Value::Array(values.iter().map(|v|structural_pattern(v,slots,structured,depth+1)).collect()),
  Value::Object(map)=>Value::Object(map.iter().map(|(k,v)|(k.clone(),structural_pattern(v,slots,structured,depth+1))).collect()),
  _=>variable_for(value,slots)
 }
}
fn compile(seed:&Case,selected:&[usize],keep_constants:bool,structured:bool,constants:&BTreeMap<(String,usize,String),BTreeSet<String>>)->Option<Candidate>{
 let mut slots=vec![];let head=Atom{predicate:seed.outcome.predicate.clone(),arguments:seed.outcome.arguments.iter().map(|v|structural_pattern(v,&mut slots,structured,0)).collect(),negative:false};
 let mut order=selected.to_vec();order.sort_by_key(|&i|(seed.facts[i].index_key(),i));
 let mut body=vec![];for i in order{let fact=&seed.facts[i];let args=fact.arguments.iter().enumerate().map(|(i,v)|{
  if keep_constants&&!slots.contains(v)&&constants.get(&(fact.index_key(),i,v.to_string())).is_some_and(|roots|roots.len()>=2){v.clone()}else{structural_pattern(v,&mut slots,structured,0)}
 }).collect();body.push(Atom{predicate:fact.predicate.clone(),negative:fact.negative,arguments:args});}
 let bound=body.iter().flat_map(|a|a.arguments.iter().flat_map(variables)).collect::<BTreeSet<_>>();
 if !head.arguments.iter().flat_map(variables).all(|v|bound.contains(&v)){return None;}
 body.sort_by_key(Atom::key);body.dedup();if body.is_empty(){return None;}
 Some(Candidate{head,body,seed_root:seed.root.clone()})
}
fn nested_terms(values:&[Value])->Vec<Value>{
 let mut terms=vec![];let mut pending=values.iter().map(|v|(v,0usize)).collect::<Vec<_>>();while let Some((v,d))=pending.pop(){if terms.len()>=256{break;}if !terms.contains(v){terms.push(v.clone());}if d<8{match v{Value::Array(a)=>pending.extend(a.iter().map(|x|(x,d+1))),Value::Object(o)=>pending.extend(o.values().map(|x|(x,d+1))),_=>{}}}}
 terms
}
fn connected(seed:&Case,selected:&[usize])->Vec<Value>{
 let mut terms=nested_terms(&seed.outcome.arguments);for &i in selected{for v in nested_terms(&seed.facts[i].arguments){if !terms.contains(&v){terms.push(v);}}}terms
}
fn matches(candidate:&Candidate,case:&Case,search:&mut Search)->Result<Option<bool>,String>{
 let goal=Atom{negative:false,..case.outcome.clone()};let mut bindings=Bindings::new();
 if !unify_atom(&candidate.head,&goal,&mut bindings)?{return Ok(Some(false));}
 let mut index=BTreeMap::<String,Vec<&Atom>>::new();for a in &case.facts{index.entry(a.index_key()).or_default().push(a);}
 let mut stack=vec![(candidate.body.iter().enumerate().map(|(i,_)|i).collect::<Vec<_>>(),bindings)];
 while let Some((remaining,bindings))=stack.pop(){if !search.take(1)?{return Ok(None);}if remaining.is_empty(){return Ok(Some(true));}
  let choice=*remaining.iter().min_by_key(|&&i|index.get(&candidate.body[i].index_key()).map(Vec::len).unwrap_or(0)).ok_or("E_STATE: relational induction agenda")?;
  let mut later=remaining;later.retain(|&i|i!=choice);
  for fact in index.get(&candidate.body[choice].index_key()).into_iter().flatten(){if !search.take(1)?{return Ok(None);}let mut next=bindings.clone();if unify_atom(&candidate.body[choice],fact,&mut next)?{stack.push((later.clone(),next));}}
 }
 Ok(Some(false))
}
fn fits(candidate:&Candidate,cases:&[Case],search:&mut Search)->Result<Option<bool>,String>{
 for case in cases{let Some(actual)=matches(candidate,case,search)?else{return Ok(None);};if actual!=case.expected{return Ok(Some(false));}}Ok(Some(true))
}
pub(super) fn acquire(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let work=q["grant"]["work"].as_u64().unwrap_or(500000).min(20_000_000);
 if memory==0||work==0{return Err("E_RESOURCE: genuine relational acquisition grant required".into());}
 let(fit,held)=source_cases(q,memory)?;let mut search=Search{work:0,requested:work,cancel,exhausted:false};let constants=shared_constants(&fit);
 let mut positive_roots=BTreeSet::new();let mut positive_pins=BTreeSet::new();let seeds=fit.iter().filter(|c|c.expected&&positive_roots.insert(c.root.clone())&&positive_pins.insert(c.pin.clone())).take(MAX_SEEDS).collect::<Vec<_>>();
 if seeds.len()<2{return Err("E_EVALUATION: positive transfer across independent original sources required".into());}
 let mut seen=BTreeSet::new();let mut successful=Vec::<Candidate>::new();let mut candidate_count=0usize;let mut bounded=false;
 'seeds: for seed in seeds{
  let mut frontier=vec![Vec::<usize>::new()];
  for depth in 1..=MAX_BODY{
   let mut next=BTreeSet::<Vec<usize>>::new();
   for partial in &frontier{let terms=connected(seed,partial);
    for (i,fact) in seed.facts.iter().enumerate(){if !search.take(1)?{break 'seeds;}if partial.contains(&i)||(!seed.outcome.arguments.is_empty()&&!nested_terms(&fact.arguments).iter().any(|v|terms.contains(v))){continue;}let mut body=partial.clone();body.push(i);body.sort_unstable();next.insert(body);if next.len()>BEAM*4{bounded=true;break;}}
   }
   let mut ranked=next.into_iter().map(|row|{
    let connected=connected(seed,&row);
    let coverage=seed.outcome.arguments.iter().filter(|v|row.iter().any(|&i|nested_terms(&seed.facts[i].arguments).contains(v))).count();
    // Prefer original role coverage, then joint-node connections. General
    // names/values never determine a domain-specific algorithm family.
    let repetitions=row.iter().map(|&i|seed.facts[i].arguments.len()).sum::<usize>().saturating_sub(connected.len());
    (std::cmp::Reverse(coverage),std::cmp::Reverse(repetitions),row)
   }).collect::<Vec<_>>();ranked.sort();if ranked.len()>BEAM{bounded=true;ranked.truncate(BEAM);}
   frontier=ranked.into_iter().map(|(_,_,row)|row).collect();
   for body in &frontier{for (keep,structured) in [(false,false),(true,false),(false,true),(true,true)]{
    let Some(candidate)=compile(seed,body,keep,structured,&constants)else{continue;};let key=pin(&json!({"head":candidate.head,"body":candidate.body}))?;
    if !seen.insert(key){continue;}candidate_count+=1;if candidate_count>MAX_CANDIDATES{bounded=true;break 'seeds;}
    let Some(ok)=fits(&candidate,&fit,&mut search)?else{break 'seeds;};
    if ok{successful.push(candidate);}
   }}
   // An exact minimal source-fitting body exists at this depth. Longer
   // alternatives remain conceptually possible; no held outcome was used.
   if successful.iter().any(|c|c.body.len()<=depth){break;}
  }
 }
 if search.exhausted{return Ok(json!({"state":"source-search-resource-suspended","workUsed":search.work,"candidateCount":candidate_count,"generalizedRuleQualified":false,"heldEvaluationAccessed":false,"externalEffectsAuthorized":false}));}
 if successful.is_empty(){return Ok(json!({"state":"no-fit-qualified-rule-in-bounded-search","workUsed":search.work,"candidateCount":candidate_count,"searchBounded":bounded,"generalizedRuleQualified":false,"heldEvaluationAccessed":false,"externalEffectsAuthorized":false}));}
 let minimum=successful.iter().map(|c|c.body.len()).min().unwrap_or(0);successful.retain(|c|c.body.len()==minimum);
 // Freeze the complete source-fit-minimal hypothesis set before held
 // execution. Never use an independent held result to add a premise or
 // silently retune a rule. All alternatives must make the held outcome.
 let mut frozen=successful.into_iter().map(|c|Ok((pin(&json!({"head":c.head,"body":c.body}))?,c))).collect::<Result<Vec<_>,String>>()?;frozen.sort_by(|a,b|a.0.cmp(&b.0));if frozen.len()>64{bounded=true;frozen.truncate(64);}
 let manifest=pin(&json!(frozen.iter().map(|(id,_)|id).collect::<Vec<_>>()))?;
 let mut assessed=vec![];let mut qualified=vec![];let dep=fit.iter().chain(&held).map(|c|c.root.clone()).collect::<BTreeSet<_>>();
 for(id,candidate)in frozen{let Some(pass)=fits(&candidate,&held,&mut search)?else{return Ok(json!({"state":"independent-source-assessment-resource-suspended","workUsed":search.work,"frozenCandidateSetSha256":manifest,"generalizedRuleQualified":false,"heldEvaluationAccessed":true,"externalEffectsAuthorized":false}));};
  assessed.push(json!({"ruleDigest":id,"originalSeedRoot":candidate.seed_root,"allIndependentlyObservedHeldOutcomesMatched":pass}));
  if pass{let rule=Rule{id:format!("source-induced:{id}"),premises:candidate.body,conclusion:candidate.head,sources:dep.iter().cloned().collect(),epistemic:Epistemic::Hypothesis};super::reason::validate_rule(&rule)?;qualified.push(rule);}
 }
 let fit_pins=fit.iter().map(|c|(c.root.clone(),c.pin.clone())).collect::<BTreeSet<_>>();let held_pins=held.iter().map(|c|(c.root.clone(),c.pin.clone())).collect::<BTreeSet<_>>();let source_pins=fit_pins.union(&held_pins).cloned().collect::<BTreeSet<_>>();
 Ok(json!({"schema":"asterion.control.independently-qualified-relational-mechanism/1","state":if qualified.is_empty(){"candidate-rules-refuted"}else{"source-validated-conditional-mechanism-alternatives"},"frozenCandidateSetSha256":manifest,"fitOriginalRecordCount":fit.len(),"heldOriginalRecordCount":held.len(),"candidateCount":candidate_count,"workUsed":search.work,"searchBounded":bounded,"candidateRules":qualified,"independentAssessment":assessed,"originalSourcePins":source_pins,"originalFitSourcePins":fit_pins,"originalIndependentHeldSourcePins":held_pins,"originalFitSourceGroups":fit_pins.len(),"originalIndependentHeldSourceGroups":held_pins.len(),"exactFitHeldSourceAndInputDisjoint":true,"actualSourceRoots":dep,"generalizedRuleQualified":!qualified.is_empty(),"semanticTruthEstablished":false,"worldStateModified":false,"activationAuthorized":false,"externalEffectsAuthorized":false}))
}
