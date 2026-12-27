//! Compact only fully superseded adjacent source assertions/revisions.
//! An ordinary correction is a new owner-attributed state, not evidence
//! that the preceding answer was never made. Exact original receipts are
//! retained, including the complete reversible correction chain.
use super::*;
fn atom_set(v:&Value)->Option<BTreeSet<String>>{
 let rows=v.as_array()?;let mut out=BTreeSet::new();for row in rows{let a=decode::<Atom>(row,"actual source revision proposition").ok()?;a.validate(true).ok()?;out.insert(a.key());}if out.is_empty(){None}else{Some(out)}
}
fn prior_replacement(row:&Value,source:&str)->Option<(BTreeSet<String>,BTreeSet<String>)>{
 let receipt=&row["answerReceipt"]["actualMeaningRevisionCommunication"];let binding=&receipt["actualRevisionReceipt"];
 if row["answered"]!=true||receipt["priorPropositionsNotPresentedAsCurrent"]!=true||binding["replacementSource"]!=source{return None;}
 let before=atom_set(&receipt["actualOriginalPriorPropositions"])?;let after=atom_set(&binding["replacementAtoms"])?;
 // Retain every independent new statement; it must not be hidden by
 // focusing on the correction of another proposition.
 if binding["actualIndependentNewAssertionAtoms"].as_array().is_some_and(|v|!v.is_empty()){return None;}
 let native=receipt["actualCurrentReplacementRealizations"].as_array()?;
 let realized=native.iter().filter_map(|r|decode::<Atom>(&r["actualReplacement"],"original replacement surface").ok()).map(|a|a.key()).collect::<BTreeSet<_>>();
 if realized!=after{return None;}if before==after{return None;}Some((before,after))
}
fn final_current(s:&Interaction,row:&Value)->Result<bool,String>{
 let receipt=&row["answerReceipt"]["actualMeaningRevisionCommunication"];let Some(realized)=receipt["actualCurrentReplacementRealizations"].as_array()else{return Ok(false);};
 for r in realized{let a=decode::<Atom>(&r["actualReplacement"],"actual retained replacement")?;let proof=s.knowledge.query(&a,s.time)?;
  if proof["status"]!="supported"||proof["closureComplete"]!=true||!proof["positive"].as_array().into_iter().flatten().any(|w|w["belief"]==r["actualCurrentOwnerSourceWitness"]["belief"]&&w["sources"]==r["actualCurrentOwnerSourceWitness"]["sources"]){return Ok(false);}
 }Ok(!realized.is_empty())
}
pub(super) fn consecutive(s:&Interaction,rows:&[Value],start:usize,assertion:bool)->Result<Option<(usize,String,Value)>,String>{
 let first=&rows[start];let language=first["answerLanguage"].as_str().unwrap_or(&s.language);
 let(mut end,mut current)=if assertion{let original=atoms(&first["meaning"])?;if original.is_empty(){return Ok(None);}(start,original.iter().map(Atom::key).collect::<BTreeSet<_>>())}
 else{let Some((_,replacement))=prior_replacement(first,&s.source)else{return Ok(None);};(start,replacement)};
 let mut links=vec![];
 for i in start+1..rows.len(){let next=&rows[i];if next["answerLanguage"].as_str()!=Some(language){break;}let Some((prior,after))=prior_replacement(next,&s.source)else{break;};
  if prior!=current{break;}links.push(json!({"actualSupersededClauseOrdinal":end,"actualReplacementClauseOrdinal":i,"exactPriorPropositionKeys":prior,"exactReplacementPropositionKeys":after,"actualOriginalRevisionReceipt":next["answerReceipt"]["actualMeaningRevisionCommunication"]["actualRevisionReceipt"]}));current=after;end=i;
 }
 if end==start||!final_current(s,&rows[end])?{return Ok(None);}let Some(text)=rows[end]["answer"].as_str().filter(|v|!v.trim().is_empty())else{return Ok(None);};
 Ok(Some((end,text.to_owned(),json!({"actualOriginalSupersessionChain":links,"actualFinalCurrentRevisionCommunication":rows[end]["answerReceipt"]["actualMeaningRevisionCommunication"],"allOriginalSourceClausesAndHistoricalAnswersRetained":true,"actualPriorObsoleteAssertionsNotRepresentedAsCurrent":true,"newWorldTruthNotIndependentlyEstablished":true}))))
}

#[derive(Default)]
pub(super) struct TurnLineage{pub effects:BTreeMap<usize,Effect>,pub incoming:BTreeMap<usize,Vec<usize>>,pub complete:bool}
pub(super) struct Effect{pub changed:BTreeSet<String>,pub links:Vec<Value>,pub target:usize,pub fully_superseded:bool,pub inquiry:bool}
impl TurnLineage{
 pub(super) fn involved(&self,i:usize)->bool{self.effects.contains_key(&i)||self.incoming.contains_key(&i)}
 pub(super) fn suppressed(&self,i:usize)->bool{self.effects.get(&i).is_some_and(|e|e.fully_superseded)}
}
fn observed_assertions(s:&Interaction,row:&Value)->Result<BTreeMap<String,Atom>,String>{
 if row["answered"]!=true||row["meaning"]["act"]!="assert"{return Ok(BTreeMap::new());}let mut out=BTreeMap::new();for a in atoms(&row["meaning"])?{if a.validate(true).is_err(){continue;}
  let original=row["answerReceipt"]["solutions"].as_array().into_iter().flatten().flat_map(|r|r["evidence"].as_array().into_iter().flatten()).any(|w|w["atom"]==json!(a)&&w["sources"].as_array().is_some_and(|v|v.iter().any(|source|source.as_str()==Some(s.source.as_str()))));
  let revision=row["answerReceipt"]["actualMeaningRevisionCommunication"]["actualCurrentReplacementRealizations"].as_array().into_iter().flatten().any(|v|v["actualReplacement"]==json!(a)&&v["actualCurrentOwnerSourceWitness"]["sources"].as_array().is_some_and(|v|v.iter().any(|source|source.as_str()==Some(s.source.as_str()))));
  if original||revision{out.insert(a.key(),a);}
 }Ok(out)
}
fn exact_revision_targets(s:&Interaction,row:&Value)->Result<Vec<(Atom,Value)>,String>{
 let r=&row["answerReceipt"]["actualMeaningRevisionCommunication"];let binding=&r["actualRevisionReceipt"];
 if row["answered"]!=true||r["priorPropositionsNotPresentedAsCurrent"]!=true||binding["replacementSource"]!=s.source||binding["historicalOwnerCorrection"]==true{return Ok(vec![]);}
 let Some(current)=r["actualCurrentReplacementRealizations"].as_array()else{return Ok(vec![]);};let actual=current.iter().filter_map(|v|decode::<Atom>(&v["actualReplacement"],"source revision replacement").ok()).map(|a|a.key()).collect::<BTreeSet<_>>();
 let receipts=if let Some(rows)=binding["atomicCorrectionTargets"].as_array(){rows.clone()}else if binding["supersededFact"].is_string(){vec![json!({"factId":binding["supersededFact"],"priorAtom":binding["priorAtom"],"priorSources":binding["priorSources"],"replacementAtoms":binding["replacementAtoms"]})]}else{vec![]};let mut out=vec![];
 for v in receipts{let Ok(a)=decode::<Atom>(&v["priorAtom"],"actual original source revision target")else{continue;};if a.validate(true).is_err()||v["factId"].as_str()!=Some(owner_statement_id(&s.source,&a)?.as_str())||!v["priorSources"].as_array().is_some_and(|v|v.iter().any(|src|src.as_str()==Some(s.source.as_str()))){continue;}
  let replacements=if let Some(vals)=v["replacementAtoms"].as_array(){vals.clone()}else{vec![v["replacementAtom"].clone()]};if replacements.is_empty()||!replacements.iter().all(|v|decode::<Atom>(v,"actual source revision replacement").ok().is_some_and(|a|actual.contains(&a.key()))){continue;}
  out.push((a,json!({"actualExactOriginalRevisionTarget":v,"actualReplacementOwnerSource":s.source,"actualReplacementPropositions":replacements,"actualNativeRevisionReceipt":binding,"historicalOwnerSourceRetained":true})));
 }Ok(out)
}
/// Source-identity indexed whole-turn lineage. This does not impose a
/// chronological answer on an unrecognized clause. It only identifies
/// exact old source occurrences that a later admitted correction replaced.
pub(super) fn whole_turn(s:&Interaction,rows:&[Value],memory:u64,budget:&mut u64,c:&AtomicBool)->Result<TurnLineage,String>{
 if !rows.iter().any(|r|r["meaning"]["actualPragmaticQuestionRevision"].is_object()||r["answerReceipt"]["actualMeaningRevisionCommunication"].is_object()){return Ok(TurnLineage{complete:true,..Default::default()});}
 if crate::cognition::workspace::serialized_extent(&rows)?.saturating_mul(4)>memory{return Ok(TurnLineage::default());}
 let mut plan=TurnLineage::default();let mut original_atoms=BTreeMap::<usize,BTreeSet<String>>::new();let mut atom_index=BTreeMap::<String,Vec<usize>>::new();let mut span_index=BTreeMap::<[u64;2],usize>::new();let mut used=0u64;
 for(i,row)in rows.iter().enumerate(){if c.load(Ordering::Acquire)||*budget==0{return Ok(TurnLineage::default());}*budget-=1;
  if let Some(id)=row["meaning"]["actualPragmaticQuestionRevision"]["priorQueryIdentity"].as_str(){if let Some(prior)=discourse_purpose::query_identity(s,id){let span=&prior["actualAbsoluteOriginalSourceSpan"];if let Some(pair)=span[0].as_u64().zip(span[1].as_u64()).map(|(a,b)|[a,b]){if let Some(&j)=span_index.get(&pair){if let Some(link)=discourse_purpose::same_turn_inquiry_revision(s,&rows[j],row)?{used=used.saturating_add(crate::cognition::workspace::serialized_extent(&link)?.saturating_mul(8));plan.effects.insert(j,Effect{changed:BTreeSet::new(),links:vec![link],target:i,fully_superseded:true,inquiry:true});}}}}}
  for(a,link)in exact_revision_targets(s,row)?{let key=a.key();for &j in atom_index.get(&key).into_iter().flatten(){if *budget==0{return Ok(TurnLineage::default());}*budget-=1;let effect=plan.effects.entry(j).or_insert_with(||Effect{changed:BTreeSet::new(),links:vec![],target:i,fully_superseded:false,inquiry:false});if effect.changed.insert(key.clone()){used=used.saturating_add(crate::cognition::workspace::serialized_extent(&link)?.saturating_mul(8));effect.links.push(link.clone());effect.target=effect.target.max(i);}}}
  let atoms=observed_assertions(s,row)?;let mut keys=BTreeSet::new();for(key,_)in atoms{if *budget==0{return Ok(TurnLineage::default());}*budget-=1;keys.insert(key.clone());atom_index.entry(key).or_default().push(i);}if !keys.is_empty(){let all=super::atoms(&row["meaning"])?.iter().map(Atom::key).collect::<BTreeSet<_>>();original_atoms.insert(i,all);}
  if let Some((a,b))=row["sourceSpan"][0].as_u64().zip(row["sourceSpan"][1].as_u64()){if let Some((a,b))=s.source_text_origin_offset.checked_add(a).zip(s.source_text_origin_offset.checked_add(b)){span_index.insert([a,b],i);}}if used>memory/4{return Ok(TurnLineage::default());}
 }
 for(i,e)in &mut plan.effects{if !e.inquiry{e.fully_superseded=original_atoms.get(i).is_some_and(|keys|keys==&e.changed);}}
 for (&i,e) in &plan.effects{if !e.fully_superseded{continue;}let mut target=e.target;while let Some(next)=plan.effects.get(&target).filter(|v|v.fully_superseded){if next.target<=target{return Err("E_INTEGRITY: cyclic original turn revision lineage".into());}target=next.target;}plan.incoming.entry(target).or_default().push(i);}
 plan.complete=true;Ok(plan)
}
