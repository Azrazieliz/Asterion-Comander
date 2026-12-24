//! Autonomous source-dictionary conceptual expansion. An observed explicit
//! noun class can acquire all-sense common ancestor paths from the original
//! lexical source bank. Relevant query classes instantiate owner-independent
//! lexical entailment rules, while actual entity memberships still require
//! their original source proofs. No similarity-only class inference.
use super::*;
const FIELD:&str="nativeClassTaxonomy";
const SCHEMA:&str="asterion.control.source-class-taxonomy/1";
fn source_class(value:&str)->Option<String>{
 let lower=value.to_lowercase();let words=lower.split_whitespace().collect::<Vec<_>>();
 let [article,tail @ ..]=words.as_slice()else{return None;};if !matches!(*article,"a"|"an")||tail.is_empty(){return None;}
 if tail.iter().any(|w|!w.chars().all(|c|c.is_alphabetic()||c=='-')){return None;}Some(tail.join(" "))
}
fn query_class(value:&str,relative:bool)->Option<String>{
 source_class(value).or_else(||if relative{
  let lower=value.to_lowercase();if !lower.is_empty()&&lower.chars().all(|c|c.is_alphabetic()||c.is_whitespace()||c=='-'){Some(lower.split_whitespace().collect::<Vec<_>>().join(" "))}else{None}
 }else{None})
}
fn lexical_rule(source:&str,target:&str,evidence:&Value)->Result<Rule,String>{
 let var=json!({"var":"entity"});let premise=Atom{predicate:"be".into(),arguments:vec![var.clone(),json!(source)],negative:false};let conclusion=Atom{predicate:"be".into(),arguments:vec![var,json!(target)],negative:false};
 let root=control_language_structure::lexical_knowledge::SOURCE_ROOT;
 let id=digest("control.original-lexical-class-entailment",&json!({"source":source,"target":target,"lexicalSourceRoot":root,"proof":evidence}))?;
 Ok(Rule{id,premises:vec![premise],conclusion,sources:vec![root.into()],epistemic:Epistemic::Acquired})
}
pub(super) fn prepare(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let act=s.meaning["act"].as_str().unwrap_or("");if s.language!="en"||!matches!(act,"assert"|"query"|"count-query"|"alternative-query"){return Ok(true);}
 let Ok(rows)=atoms(&s.meaning)else{return Ok(true);};let relative=s.meaning["relativeConjunction"]==true;
 let targets=if act=="assert"{BTreeMap::new()}else{rows.iter().filter(|a|a.predicate=="be"&&a.arguments.len()==2).filter_map(|a|{
  let label=a.arguments[1].as_str()?;Some((label.to_owned(),query_class(label,relative)?))
 }).collect::<BTreeMap<_,_>>()};
 let classes=if act=="assert"{
  rows.iter().filter(|a|a.predicate=="be"&&!a.negative&&a.arguments.len()==2).filter_map(|a|{let label=a.arguments[1].as_str()?;Some((label.to_owned(),source_class(label)?))}).collect::<BTreeMap<_,_>>()
 }else{
  if targets.is_empty(){return Ok(true);}
  s.knowledge.bases.iter().filter(|f|f.atom.predicate=="be"&&!f.atom.negative&&f.atom.arguments.len()==2&&f.valid.contains(s.time)&&!f.epistemic.conditional()).filter_map(|f|{let label=f.atom.arguments[1].as_str()?;Some((label.to_owned(),source_class(label)?))}).collect::<BTreeMap<_,_>>()
 };
 if classes.is_empty(){return Ok(true);}
 let signature=digest("control.lexical-taxonomy-preparation",&json!({"classes":classes,"targets":targets,"source":s.source}))?;
 if s.meaning["taxonomyPreparation"]["signature"]==signature&&s.meaning["taxonomyPreparation"]["complete"]==true{return Ok(true);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=usize::try_from(grant["work"].as_u64().unwrap_or(1)).unwrap_or(usize::MAX);
 let minimum=control_language_structure::lexical_knowledge::minimum_verification_memory()?;
 if memory/2<minimum||work<192{return Ok(true);} // exact class reasoning remains available without this optional lexical expansion.
 let mut cache=s.discourse[FIELD].clone();
 if cache["schema"]!=SCHEMA{cache=json!({"schema":SCHEMA,"entries":{},"sourceRoot":control_language_structure::lexical_knowledge::SOURCE_ROOT});}
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/2);
 let mut used=0usize;let mut evidence=s.meaning["taxonomyPreparation"]["evidence"].as_array().cloned().unwrap_or_default();
 let start=if s.meaning["taxonomyPreparation"]["signature"]==signature{s.meaning["taxonomyPreparation"]["nextClass"].as_u64().unwrap_or(0)as usize}else{0};
 let mut next=start;let mut rules=vec![];
 for (index,(source,label)) in classes.iter().enumerate().skip(start){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source taxonomy acquisition".into());}
  if used.saturating_add(192)>work{break;}
  let mut receipt=cache["entries"][label].clone();
  if receipt["schema"]!="asterion.control.original-concept-ancestry/1"||receipt["sourceRoot"]!=control_language_structure::lexical_knowledge::SOURCE_ROOT{
   let budget=(work-used).saturating_sub(96).min(2048).max(64);
   receipt=match bank.common_noun_ancestors(label,12,budget,96,cancel){
    Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{next=index+1;continue;},Err(e)=>return Err(e),
   };
   used=used.saturating_add(receipt["nodesTraversed"].as_u64().unwrap_or(1)as usize).saturating_add(receipt["ancestors"].as_array().map(Vec::len).unwrap_or(0)).min(work);
   cache["entries"][label]=receipt.clone();
  }else{used+=1;}
  if receipt["sourceSenseCount"].as_u64().unwrap_or(0)>0{
   for (target,target_lemma) in &targets{
    if source==target{continue;}
    let proof=if label==target_lemma{Some(json!({"basis":"exact lexical class identity with determiner normalization","normalizedClass":label,"sourceRoot":control_language_structure::lexical_knowledge::SOURCE_ROOT}))}
    else{receipt["ancestors"].as_array().into_iter().flatten().find(|row|row["allOriginalSensesCovered"]==true&&row["members"].as_array().into_iter().flatten().any(|m|m.as_str()==Some(target_lemma.as_str()))).cloned()};
    let Some(proof)=proof else{continue;};
    let rule=lexical_rule(source,target,&proof)?;
    if !s.knowledge.rules.iter().any(|r|r.id==rule.id)&&!rules.iter().any(|r:&Rule|r.id==rule.id){rules.push(rule.clone());}
    let row=json!({"ruleId":rule.id,"sourceClass":source,"targetClass":target,"originalLexicalEvidence":proof,"sourceRoot":control_language_structure::lexical_knowledge::SOURCE_ROOT,"allSourceSensesCovered":true,"entityMembershipStillRequiresActualPremise":true});
    if !evidence.contains(&row)&&evidence.len()<64{evidence.push(row);}
   }
  }
  next=index+1;
 }
 while (serde_json::to_vec(&cache).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4)>memory/8{let Some(entries)=cache["entries"].as_object_mut()else{break;};let Some(key)=entries.keys().next().cloned()else{break;};entries.remove(&key);}
 s.discourse[FIELD]=cache;
 if !rules.is_empty(){s.knowledge.revise(&BTreeSet::new(),&BTreeSet::new(),vec![],rules)?;}
 let complete=next>=classes.len();
 s.meaning["taxonomyPreparation"]=json!({"signature":signature,"nextClass":next,"complete":complete,"evidence":evidence,"lexicalSourceRoot":control_language_structure::lexical_knowledge::SOURCE_ROOT,"worldFactsAssertedByLexicon":false});
 experience(s,"semantic.source-class-taxonomy",used as u64,complete.then_some(true),Value::Null);
 if !complete{s.blocker=json!({"kind":"renewable-work-grant","detail":"Native lexical concept expansion can continue."});}
 Ok(complete)
}
