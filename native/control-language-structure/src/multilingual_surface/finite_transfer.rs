//! Source-owned finite morphological paradigm induction. Every grammatical
//! slot is learned from actual original observations, not a prescribed list
//! of tenses/moods or a lexical phrase table. Fit and held-out lemmas are
//! distinct; the requested lemma is excluded from both success and total
//! counts. Forward and inverse rules share the same qualification evidence.
use super::*;
use std::sync::{Arc,Mutex,OnceLock,atomic::{AtomicBool,Ordering}};
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub(super) struct Slot{person:String,number:String,tense:String,mood:String}
impl Slot{
 fn from_row(row:&Value)->Option<Self>{Some(Self{person:row["person"].as_str()?.into(),number:row["number"].as_str()?.into(),tense:row["tense"].as_str()?.into(),mood:row["mood"].as_str()?.into()})}
 fn explicit(person:&str,number:&str,tense:&str,mood:&str)->Self{Self{person:person.into(),number:number.into(),tense:tense.into(),mood:mood.into()}}
 fn compatible(&self,person:Option<&str>,number:Option<&str>,tense:Option<&str>,mood:Option<&str>)->bool{let overlap=|actual:&str,requested:Option<&str>|requested.is_none_or(|v|actual.split(',').any(|a|v.split(',').any(|b|a==b)));overlap(&self.person,person)&&overlap(&self.number,number)&&overlap(&self.tense,tense)&&overlap(&self.mood,mood)}
 fn observed(&self,row:&Value)->bool{Self::from_row(row).as_ref()==Some(self)&&row["observations"].as_u64().unwrap_or(0)>0}
}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct Rule{reverse:bool,lemma_tail:String,surface_tail:String,stem_end:String}
#[derive(Clone)]
struct Qualified{rule:Rule,fit:BTreeSet<usize>,held_correct:BTreeSet<usize>,held_observed:BTreeSet<usize>}
#[derive(Default)]
struct Trie{children:BTreeMap<char,usize>,rules:Vec<usize>}
struct Bank{lemmas:Vec<String>,rules:Vec<Qualified>,extent:u64,work:u64}
type CacheKey=(String,String,Slot);
struct CacheRow{bank:Arc<Bank>,age:u64}
#[derive(Default)]struct Cache{rows:BTreeMap<CacheKey,CacheRow>,extent:u64,age:u64}
static CACHE:OnceLock<Mutex<Cache>>=OnceLock::new();
const SCHEMA:&str="asterion.control.source-finite-inflection-transfer/2";
fn held(lemma:&str)->bool{let bytes=hash(lemma.as_bytes());u64::from_str_radix(&bytes[..8],16).unwrap_or(0)%5==0}
fn oriented(s:&str,reverse:bool)->String{if reverse{s.chars().rev().collect()}else{s.into()}}
fn edit(lemma:&str,surface:&str,reverse:bool)->Option<(String,String,Vec<char>)>{
 let l=oriented(lemma,reverse).chars().collect::<Vec<_>>();let s=oriented(surface,reverse).chars().collect::<Vec<_>>();let common=l.iter().zip(&s).take_while(|(a,b)|a==b).count();if common<2{return None;}
 // Identity, prefix, suffix and stem-changing affix transformations are
 // hypotheses supported only when held original paradigms establish them.
 Some((l[common..].iter().collect(),s[common..].iter().collect(),l[..common].to_vec()))
}
fn applies(lemma:&str,r:&Rule)->Option<String>{let source=oriented(lemma,r.reverse);let stem=source.strip_suffix(&r.lemma_tail)?;if stem.chars().count()<2||!stem.ends_with(&r.stem_end){return None;}Some(oriented(&format!("{stem}{}",r.surface_tail),r.reverse))}
fn invert(surface:&str,r:&Rule)->Option<String>{let source=oriented(surface,r.reverse);let stem=source.strip_suffix(&r.surface_tail)?;if stem.chars().count()<2||!stem.ends_with(&r.stem_end){return None;}let lemma=oriented(&format!("{stem}{}",r.lemma_tail),r.reverse);(applies(&lemma,r).as_deref()==Some(surface)).then_some(lemma)}
fn qualified_counts(correct:usize,total:usize)->bool{correct>=3&&(correct.saturating_mul(100)>=total.saturating_mul(90)||correct>=12&&correct.saturating_mul(100)>=total.saturating_mul(85))}
fn cancelled(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native source finite paradigm acquisition".into())}else{Ok(())}}
fn reserve(used:&mut u64,extra:u64,memory:u64)->Result<(),String>{*used=used.saturating_add(extra);if *used>memory{Err(format!("E_RESOURCE: native source finite paradigm requires {} bytes",*used))}else{Ok(())}}
fn build(profile:&Value,slot:&Slot,memory:u64,c:&AtomicBool)->Result<Bank,String>{
 let Some(forms)=profile["finiteVerbForms"].as_object()else{return Ok(Bank{lemmas:vec![],rules:vec![],extent:0,work:0});};let mut work=0u64;let mut resident=0u64;let mut fit=BTreeMap::<Rule,BTreeSet<usize>>::new();
 let mut lemmas=forms.keys().cloned().collect::<Vec<_>>();lemmas.sort();for lemma in &lemmas{reserve(&mut resident,40+lemma.len()as u64,memory)?;}
 for (i,lemma) in lemmas.iter().enumerate(){cancelled(c)?;work=work.saturating_add(1);if held(lemma){continue;}let rows=&forms[lemma];
  for row in rows.as_array().into_iter().flatten().filter(|r|slot.observed(r)){
   let Some(surface)=row["surface"].as_str()else{continue;};
   for reverse in [false,true]{let Some((lemma_tail,surface_tail,_))=edit(lemma,surface,reverse)else{continue;};if reverse&&lemma_tail.is_empty()&&surface_tail.is_empty(){continue;}
    let rule=Rule{reverse,lemma_tail,surface_tail,stem_end:String::new()};let key_extent=96+rule.lemma_tail.len()as u64+rule.surface_tail.len()as u64;
    if !fit.contains_key(&rule){reserve(&mut resident,key_extent,memory)?;}
    if fit.entry(rule).or_default().insert(i){reserve(&mut resident,24,memory)?;}
   }
  }
 }
 // Begin with actual recurring affix edits. Extend their stem contexts
 // only while at least four distinct original fit lemmas share that
 // context. This expands every productive context without allocating a
 // rule for each unique long word and without a fixed suffix-length bound.
 fit.retain(|_,r|r.len()>=4);resident=lemmas.iter().map(|l|40+l.len()as u64).sum::<u64>();for (rule,ids) in &fit{reserve(&mut resident,96+rule.lemma_tail.len()as u64+rule.surface_tail.len()as u64+ids.len()as u64*24,memory)?;}
 let mut candidates=vec![];
 for (base,ids) in fit{resident=resident.saturating_sub(96+base.lemma_tail.len()as u64+base.surface_tail.len()as u64+ids.len()as u64*24);
  let mut agenda=vec![(String::new(),ids.into_iter().collect::<Vec<_>>())];
  while let Some((context,ids))=agenda.pop(){cancelled(c)?;work=work.saturating_add(1);let mut sub=BTreeMap::<char,Vec<usize>>::new();let context_len=context.chars().count();
   for &i in &ids{cancelled(c)?;work=work.saturating_add(1);let source=oriented(&lemmas[i],base.reverse);let Some(stem)=source.strip_suffix(&base.lemma_tail)else{continue;};let chars=stem.chars().collect::<Vec<_>>();if chars.len()<=context_len.saturating_add(2){continue;}
    let before=chars[chars.len()-1-context_len];sub.entry(before).or_default().push(i);
   }
   let rule=Rule{stem_end:context.clone(),..base.clone()};reserve(&mut resident,128+context.len()as u64+ids.len()as u64*24,memory)?;
   candidates.push(Qualified{rule,fit:ids.into_iter().collect(),held_correct:BTreeSet::new(),held_observed:BTreeSet::new()});
   for(ch,group)in sub{if group.len()>=4{agenda.push((format!("{ch}{context}"),group));}}
  }
 }
 // In the old routine every candidate rescanned every held lemma. A
 // suffix trie per rewrite orientation now visits only actually applicable
 // source rules when replaying each held source paradigm, without dropping
 // competing proposals or counting absent grammatical slots as failures.
 let mut tries=[vec![Trie::default()],vec![Trie::default()]];
 for (i,q) in candidates.iter().enumerate(){cancelled(c)?;let trie=&mut tries[q.rule.reverse as usize];let suffix=format!("{}{}",q.rule.stem_end,q.rule.lemma_tail);let mut node=0usize;
  for ch in suffix.chars().rev(){work=work.saturating_add(1);let next=if let Some(&next)=trie[node].children.get(&ch){next}else{let next=trie.len();reserve(&mut resident,112,memory)?;trie.push(Trie::default());trie[node].children.insert(ch,next);next};node=next;}
  reserve(&mut resident,16,memory)?;trie[node].rules.push(i);
 }
 for (lemma_index,lemma) in lemmas.iter().enumerate(){cancelled(c)?;work=work.saturating_add(1);if !held(lemma){continue;}let rows=&forms[lemma];
  let observed=rows.as_array().into_iter().flatten().filter(|r|slot.observed(r)).filter_map(|r|r["surface"].as_str()).collect::<BTreeSet<_>>();if observed.is_empty(){continue;}
  for reverse in [false,true]{let source=oriented(lemma,reverse);let trie=&tries[reverse as usize];let mut node=0usize;let mut applicable=trie[0].rules.clone();
   for ch in source.chars().rev(){work=work.saturating_add(1);let Some(&next)=trie[node].children.get(&ch)else{break;};node=next;applicable.extend(&trie[node].rules);}
   for i in applicable{cancelled(c)?;work=work.saturating_add(1);let q=&mut candidates[i];let Some(predicted)=applies(lemma,&q.rule)else{continue;};
    if q.held_observed.insert(lemma_index){reserve(&mut resident,24,memory)?;}
    if observed.contains(predicted.as_str())&&q.held_correct.insert(lemma_index){reserve(&mut resident,24,memory)?;}
   }
  }
 }
 let mut rules=candidates.into_iter().filter(|q|qualified_counts(q.held_correct.len(),q.held_observed.len())).collect::<Vec<_>>();
 rules.sort_by(|a,b|b.held_observed.len().cmp(&a.held_observed.len()).then(b.fit.len().cmp(&a.fit.len())).then(a.rule.cmp(&b.rule)));
 let extent=rules.iter().fold(lemmas.iter().map(|l|40+l.len()as u64).sum::<u64>(),|sum,q|sum.saturating_add(160+q.rule.lemma_tail.len()as u64+q.rule.surface_tail.len()as u64+q.rule.stem_end.len()as u64+(q.fit.len()+q.held_correct.len()+q.held_observed.len())as u64*24));
 Ok(Bank{lemmas,rules,extent,work})
}
fn trim(cache:&mut Cache,limit:u64){while cache.extent>limit{let Some(key)=cache.rows.iter().min_by_key(|(_,r)|r.age).map(|(k,_)|k.clone())else{break;};if let Some(row)=cache.rows.remove(&key){cache.extent=cache.extent.saturating_sub(row.bank.extent);}}}
fn acquired(profile:&Value,slot:&Slot,memory:u64,c:&AtomicBool)->Result<(Arc<Bank>,bool),String>{
 let revision=profile["revision"].as_str().ok_or("E_SOURCE: finite source inventory revision")?;let source=profile["fitSha256"].as_str().unwrap_or("");let key=(revision.into(),source.into(),slot.clone());let cache=CACHE.get_or_init(||Mutex::new(Cache::default()));
 if let Ok(mut rows)=cache.lock(){trim(&mut rows,memory/4);rows.age=rows.age.saturating_add(1);let age=rows.age;if let Some(v)=rows.rows.get_mut(&key){v.age=age;return Ok((v.bank.clone(),true));}}
 let rules=Arc::new(build(profile,slot,memory/2,c)?);if rules.extent<=memory/4{if let Ok(mut rows)=cache.lock(){trim(&mut rows,(memory/4).saturating_sub(rules.extent));if let Some(old)=rows.rows.remove(&key){rows.extent=rows.extent.saturating_sub(old.bank.extent);}rows.age=rows.age.saturating_add(1);let age=rows.age;rows.extent=rows.extent.saturating_add(rules.extent);rows.rows.insert(key,CacheRow{bank:rules.clone(),age});}}Ok((rules,false))
}
fn evidence(profile:&Value,lemma:&str,slot:&Slot,q:&Qualified,bank:&Bank,cached:bool)->Option<Value>{
 let target=bank.lemmas.binary_search_by(|v|v.as_str().cmp(lemma)).ok();let fit=q.fit.len().saturating_sub(target.is_some_and(|id|q.fit.contains(&id))as usize);let held_correct=q.held_correct.len().saturating_sub(target.is_some_and(|id|q.held_correct.contains(&id))as usize);let held_total=q.held_observed.len().saturating_sub(target.is_some_and(|id|q.held_observed.contains(&id))as usize);
 if fit<4||!qualified_counts(held_correct,held_total){return None;}
 Some(json!({"schema":SCHEMA,"sourceInventoryRevision":profile["revision"],"sourceFitSha256":profile["fitSha256"],"sourceObservedLemma":lemma,"originalLemmaTail":q.rule.lemma_tail,"originalTargetFormTail":q.rule.surface_tail,"sourceStemContext":q.rule.stem_end,"sourceRewriteOrientation":if q.rule.reverse{"prefix-oriented"}else{"suffix-oriented"},"actualOriginalGrammaticalSlot":{"person":slot.person,"number":slot.number,"tense":slot.tense,"mood":slot.mood},"independentFitLemmaCount":fit,"independentHeldCorrectLemmaCount":held_correct,"independentHeldLemmaCount":held_total,"targetLemmaExcludedFromCounts":true,"formDirectlyAttested":false,"generalRoleMeaningEstablished":false,"actualQualifiedNativeSourceParadigmSlot":true,"actualSourceParadigmBankCompilationWork":bank.work,"actualImmutableSourceParadigmBankReused":cached}))
}
fn row(surface:String,slot:&Slot,receipt:Value)->Value{json!({"surface":surface,"person":slot.person,"number":slot.number,"tense":slot.tense,"mood":slot.mood,"observations":0,"sourceMorphologicalTransfer":receipt})}
pub(super) fn generate(profile:&Value,lemma:&str,person:&str,number:&str,tense:&str,mood:&str,memory:u64,c:&AtomicBool)->Result<Vec<Value>,String>{
 let slot=Slot::explicit(person,number,tense,mood);let Some(original)=profile["finiteVerbForms"][lemma].as_array()else{return Ok(vec![]);};let direct=original.iter().filter(|v|v["observations"].as_u64().unwrap_or(0)>0&&Slot::from_row(v).is_some_and(|observed|observed.compatible(Some(person),Some(number),Some(tense),Some(mood)))).cloned().collect::<Vec<_>>();if !direct.is_empty(){return Ok(direct);}
 let (bank,cached)=acquired(profile,&slot,memory,c)?;let mut out=BTreeMap::<String,Value>::new();
 for q in &bank.rules{cancelled(c)?;let Some(surface)=applies(lemma,&q.rule)else{continue;};let Some(receipt)=evidence(profile,lemma,&slot,q,&bank,cached)else{continue;};out.entry(surface.clone()).or_insert_with(||row(surface,&slot,receipt));}
 Ok(out.into_values().collect())
}
pub(super) fn inverse(profile:&Value,surface:&str,exact_lemmas:Option<&Vec<String>>,person:Option<&str>,number:Option<&str>,tense:Option<&str>,mood:Option<&str>,memory:u64,c:&AtomicBool)->Result<Vec<Value>,String>{
 let mut direct=vec![];for lemma in exact_lemmas.into_iter().flatten(){for observed in profile["finiteVerbForms"][lemma].as_array().into_iter().flatten().filter(|r|r["surface"]==surface&&r["observations"].as_u64().unwrap_or(0)>0){if Slot::from_row(observed).is_some_and(|slot|slot.compatible(person,number,tense,mood)){direct.push(json!({"lemma":lemma,"profile":observed}));}}}
 if !direct.is_empty(){return Ok(direct);}
 let mut slots=BTreeSet::<Slot>::new();if let (Some(p),Some(n),Some(t),Some(m))=(person.filter(|v|!v.contains(',')),number.filter(|v|!v.contains(',')),tense.filter(|v|!v.contains(',')),mood.filter(|v|!v.contains(','))){slots.insert(Slot::explicit(p,n,t,m));}else{
  for original in profile["finiteVerbForms"].as_object().into_iter().flat_map(|m|m.values()){cancelled(c)?;for row in original.as_array().into_iter().flatten(){if row["observations"].as_u64().unwrap_or(0)==0{continue;}if let Some(slot)=Slot::from_row(row).filter(|s|s.compatible(person,number,tense,mood)){slots.insert(slot);}}}
 }
 let mut candidates=BTreeMap::<String,Value>::new();let mut used=0u64;
 for slot in slots{cancelled(c)?;let (bank,cached)=acquired(profile,&slot,memory,c)?;
  for q in &bank.rules{cancelled(c)?;let Some(lemma)=invert(surface,&q.rule)else{continue;};let Some(original)=profile["finiteVerbForms"][&lemma].as_array()else{continue;};if original.iter().any(|r|slot.observed(r)){continue;}let Some(receipt)=evidence(profile,&lemma,&slot,q,&bank,cached)else{continue;};
   let key=json!([lemma,slot.person,slot.number,slot.tense,slot.mood]).to_string();let value=json!({"lemma":lemma,"profile":row(surface.into(),&slot,receipt)});if !candidates.contains_key(&key){let extent=serde_json::to_vec(&value).map_err(|e|e.to_string())?.len()as u64;reserve(&mut used,extent.saturating_mul(8),memory/4)?;candidates.insert(key,value);}
  }
 }
 // A large inventory is genuine ambiguity or a resource-deferred scope,
 // not a reason to erase all candidates above an arbitrary count.
 Ok(candidates.into_values().collect())
}
