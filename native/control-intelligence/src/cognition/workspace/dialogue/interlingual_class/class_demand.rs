//! Demand-driven original class reasoning is shared by ordinary, relational,
//! and quantified objectives. A class can matter through an existing rule's
//! prerequisite even when the owner never asks a direct class question.
//! This is an over-approximate dependency reachability inventory only: no
//! hypothetical premises or unexecuted rule conclusions become observations.
use super::*;
use std::collections::VecDeque;
type Class=(String,String,String);
type Relation=(String,usize,bool);
fn relation(a:&Atom)->Relation{(a.predicate.clone(),a.arguments.len(),a.negative)}
fn explicit_concept(a:&Atom,relative:bool)->Option<Class>{
 if a.predicate!="be"||a.arguments.len()!=2{return None;}
 let label=a.arguments[1].as_str()?;
 let(lexical_language,lemma)=source_concept(label).or_else(||{
  // Only an independently composed restrictive-relative nominal uses
  // the existing bare English class representation.
  relative.then(||super::super::taxonomy_learning::query_class(label,true)).flatten().map(|word|("en".into(),word))
 })?;
 Some((label.into(),lexical_language,lemma))
}
fn possible_source(a:&Atom)->Option<Class>{
 // A negative class assertion can qualify the lexical term too; only
 // exact term/property identity later admits a negative implication.
 // General ancestor implication remains positive-only.
 explicit_concept(a,false)
}
pub(super) fn lexical_only(r:&Rule)->bool{
 !r.sources.is_empty()&&r.sources.iter().all(|root|root==control_language_structure::lexical_knowledge::SOURCE_ROOT||root.starts_with("original-interlingual-source:"))
}
fn reserve(used:&mut u64,addition:u64,maximum:u64)->Result<(),String>{let required=used.saturating_add(addition);if required>maximum{return Err(format!("E_RESOURCE: shared original class demand graph requires {required} bytes"));}*used=required;Ok(())}
fn class_extent(v:&Class)->u64{(v.0.len()+v.1.len()+v.2.len())as u64*4+240}
fn class_insert(out:&mut BTreeSet<Class>,row:Class,used:&mut u64,memory:u64)->Result<(),String>{if !out.contains(&row){reserve(used,class_extent(&row),memory)?;out.insert(row);}Ok(())}
fn typed_scope_class(reading:&Value,atom:&Atom)->Option<Class>{
 if let Some(row)=explicit_concept(atom,false){return Some(row);}
 let label=atom.arguments.get(1)?.as_str()?;if reading["completeSourceCoverage"]!=true||atom.predicate!="be"||atom.arguments.len()!=2{return None;}
 // Bare labels are class-typed only where this exact original quantified
 // nominal or copular conclusion independently names that class label.
 let qualified=reading["sourceClassAndRelativeEvidence"].as_array().is_some_and(|rows|rows.iter().any(|r|{
  r["sourceClass"]==json!(atom)&&r["sourceNormalization"]["actualClassLabel"]==label||reading["conclusion"]==json!(atom)&&r["sourceClassConclusionNormalization"]["actualClassLabel"]==label
 }));
 if !qualified{return None;}let lemma=super::super::taxonomy_learning::query_class(label,true)?;Some((label.into(),"en".into(),lemma))
}
pub(super) fn inventory(s:&Interaction,rows:&[Atom],scoped:bool,memory:u64,cancel:&AtomicBool)->Result<(Vec<Class>,Vec<Class>,Value),String>{
 let relative=s.meaning["relativeConjunction"]==true;
 let mut used=0u64;let mut targets=BTreeSet::<Class>::new();for row in rows.iter().filter_map(|a|explicit_concept(a,relative)){class_insert(&mut targets,row,&mut used,memory)?;}
 // Build a backward relation graph over actual retained rule contracts.
 // Source-derived lexical rules are excluded: adding one during a
 // renewable acquisition must not change its own current scope.
 let mut reverse=BTreeMap::<Relation,Vec<&Rule>>::new();
 for r in &s.knowledge.rules{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original class demand graph".into());}
  if !lexical_only(r){let key=relation(&r.conclusion);reserve(&mut used,if reverse.contains_key(&key){24}else{key.0.len()as u64*4+200},memory)?;reverse.entry(key).or_default().push(r);}
 }
 let mut seen=BTreeSet::<Relation>::new();let mut queue=VecDeque::new();
 for row in rows{for key in [relation(row),relation(&row.opposite())]{if !seen.contains(&key){reserve(&mut used,key.0.len()as u64*8+280,memory)?;seen.insert(key.clone());queue.push_back(key);}}}
 let mut sources=BTreeSet::<Class>::new();let mut visited_rules=BTreeSet::<String>::new();
 while let Some(key)=queue.pop_front(){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original class prerequisite traversal".into());}
  for r in reverse.get(&key).into_iter().flatten(){
   if visited_rules.contains(&r.id){continue;}reserve(&mut used,r.id.len()as u64*4+160,memory)?;visited_rules.insert(r.id.clone());
   for p in &r.premises{if let Some(row)=explicit_concept(p,false){class_insert(&mut targets,row,&mut used,memory)?;}let need=relation(p);if !seen.contains(&need){reserve(&mut used,need.0.len()as u64*8+280,memory)?;seen.insert(need.clone());queue.push_back(need);}}
   if let Some(row)=possible_source(&r.conclusion){class_insert(&mut sources,row,&mut used,memory)?;}
  }
 }
 // Local quantified premises are potential class sources in independent
 // proof branches, never factual membership outside their own scopes.
 let mut local_scope_sources=BTreeSet::new();
 if scoped{for reading in s.meaning["readings"].as_array().into_iter().flatten(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original class scope inventory".into());}for value in reading["premises"].as_array().into_iter().flatten(){if let Ok(atom)=decode::<Atom>(value,"original quantified class premise"){if let Some(row)=typed_scope_class(reading,&atom){class_insert(&mut targets,row.clone(),&mut used,memory)?;class_insert(&mut local_scope_sources,row.clone(),&mut used,memory)?;class_insert(&mut sources,row,&mut used,memory)?;}}}if let Ok(conclusion)=decode::<Atom>(&reading["conclusion"],"original quantified class conclusion"){if let Some(row)=typed_scope_class(reading,&conclusion){class_insert(&mut targets,row,&mut used,memory)?;}}}}
 if targets.is_empty(){return Ok((vec![],vec![],Value::Null));}
 for f in &s.knowledge.bases{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original class evidence inventory".into());}if f.valid.contains(s.time)&&!f.epistemic.conditional(){if let Some(row)=possible_source(&f.atom){class_insert(&mut sources,row,&mut used,memory)?;}}}
 Ok((sources.into_iter().collect(),targets.into_iter().collect(),json!({"actualReachedNonLexicalRuleIds":visited_rules,"actualLocalClassRestrictionSources":local_scope_sources,"actualRelationDependencies":seen,"actualPotentialClassSourcesDoNotAssertMembership":true,"actualOrdinaryRelationObjectivesIncluded":true,"actualDemandGraphWorkingExtentBytes":used,"externalEffectsAuthorized":false})))
}
